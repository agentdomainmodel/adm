//! `run` commands: tokenizing and running without a shell.

use std::path::Path;

/// Split a command on spaces; `'…'` and `"…"` group words. No expansion of any kind.
pub fn tokenize(cmd: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut has = false;
    let mut quote: Option<char> = None;
    for c in cmd.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => cur.push(c),
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                has = true;
            }
            None if c == ' ' || c == '\t' => {
                if has {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            None => {
                cur.push(c);
                has = true;
            }
        }
    }
    if quote.is_some() {
        return Err("unclosed quote in the command".into());
    }
    if has {
        out.push(cur);
    }
    if out.is_empty() {
        return Err("the command is empty".into());
    }
    Ok(out)
}

/// Whether the program of a command is there: a path (with `/`) relative to `root`, or a name on the
/// given `PATH` (the caller's; the core never reads the environment). Without a `PATH`, a bare name is
/// taken as found: it cannot be judged.
/// `Err` when a candidate could not be looked at.
pub fn program_found(program: &str, root: &Path, path: Option<&std::ffi::OsStr>) -> Result<bool, String> {
    let is_file = |p: &Path| match std::fs::metadata(p) {
        Ok(md) => Ok(md.is_file()),
        Err(e) if crate::layout::absent(&e) => Ok(false),
        Err(e) => Err(format!("{}: {e}", p.display())),
    };
    if program.contains('/') {
        return is_file(&root.join(program));
    }
    let Some(path) = path else { return Ok(true) };
    let mut failed = None;
    for d in std::env::split_paths(path) {
        match is_file(&d.join(program)) {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(e) => failed = failed.or(Some(e)),
        }
    }
    failed.map_or(Ok(false), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens() {
        assert_eq!(tokenize("python3 .adm/x.py thread").expect("ok"), ["python3", ".adm/x.py", "thread"]);
        assert_eq!(tokenize("sh -c 'a b' \"c d\" ''").expect("ok"), ["sh", "-c", "a b", "c d", ""]);
        assert!(tokenize("a 'b").is_err());
    }
}

/// Limits on one `run`.
#[derive(Debug, Clone, Copy)]
pub struct Guard {
    pub timeout: std::time::Duration,
    pub max_stdout: usize,
    pub max_stderr: usize,
}

impl Default for Guard {
    fn default() -> Self {
        Guard { timeout: std::time::Duration::from_secs(30), max_stdout: 1024 * 1024, max_stderr: 1024 * 1024 }
    }
}

/// What a finished command gave.
#[derive(Debug, Clone)]
pub struct Output {
    pub exit_code: i32,
    /// Standard output as the command wrote it, byte for byte.
    pub stdout: Vec<u8>,
    /// Captured standard error (empty when it went straight to adm's standard error).
    pub stderr: String,
}

/// Why a command could not give an answer.
#[derive(Debug, Clone, thiserror::Error)]
pub enum RunError {
    #[error("{0}")]
    Command(String),
    #[error("`{program}` cannot be started: {message}")]
    Start { program: String, message: String },
    #[error("stopped after {0} s (time limit)")]
    Timeout(u64),
    #[error("stopped: standard output passed {0} bytes (output limit)")]
    TooLarge(usize),
}

/// Run a declared command without a shell in `root`, with `ADM_ROOT` set to `root`.
/// Arguments given at the call are appended as they are. Standard error is captured when
/// `capture_stderr`, otherwise it goes to adm's own standard error.
///
/// The command runs in a process group of its own: the time limit stops the whole group, and once the
/// command has ended adm takes what is in the pipes and does not wait for descendants that still hold them.
pub fn execute(cmd: &str, args: &[String], root: &Path, guard: Guard, capture_stderr: bool) -> Result<Output, RunError> {
    use std::process::{Command, Stdio};
    let tokens = tokenize(cmd).map_err(RunError::Command)?;
    let program = if tokens[0].contains('/') { root.join(&tokens[0]).to_string_lossy().into_owned() } else { tokens[0].clone() };
    let mut command = Command::new(&program);
    command
        .args(&tokens[1..])
        .args(args)
        .current_dir(root)
        .env("ADM_ROOT", root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(if capture_stderr { Stdio::piped() } else { Stdio::inherit() });
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let child = command.spawn().map_err(|e| RunError::Start { program: tokens[0].clone(), message: e.to_string() })?;
    let (status, stdout, stderr) = collect(child, guard)?;
    Ok(Output { exit_code: status.code().unwrap_or(-1), stdout, stderr })
}

/// Run a declared command directly on the CLI: no shell, working directory and `ADM_ROOT` set to
/// `root`, inheriting stdio with no timeout or output cap.
pub fn execute_streaming(cmd: &str, args: &[String], root: &Path) -> Result<i32, RunError> {
    use std::process::{Command, Stdio};
    let tokens = tokenize(cmd).map_err(RunError::Command)?;
    let program = if tokens[0].contains('/') { root.join(&tokens[0]).to_string_lossy().into_owned() } else { tokens[0].clone() };
    let mut command = Command::new(&program);
    command
        .args(&tokens[1..])
        .args(args)
        .current_dir(root)
        .env("ADM_ROOT", root)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    let mut child = command.spawn().map_err(|e| RunError::Start { program: tokens[0].clone(), message: e.to_string() })?;
    let status = child.wait().map_err(|e| RunError::Command(e.to_string()))?;
    Ok(status.code().unwrap_or(1))
}

type Collected = (std::process::ExitStatus, Vec<u8>, String);

/// Read what a non-blocking pipe holds now, up to `cap` bytes past which reading stops; `true` at its end.
#[cfg(unix)]
fn drain(pipe: &mut impl std::io::Read, buf: &mut Vec<u8>, cap: usize) -> std::io::Result<bool> {
    let mut chunk = [0u8; 16 * 1024];
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => return Ok(true),
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > cap {
                    return Ok(false);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(false),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// Read what a non-blocking pipe holds now (bounded per call so continuous stderr cannot starve
/// `stdout` or bypass `guard.timeout`), keeping at most `cap` bytes in `buf` and discarding the
/// rest so the child cannot block on a full pipe. Sets `truncated` if any byte was discarded and
/// returns `true` on EOF.
#[cfg(unix)]
fn drain_capped(pipe: &mut impl std::io::Read, buf: &mut Vec<u8>, cap: usize, truncated: &mut bool) -> std::io::Result<bool> {
    const MAX_DRAIN_PER_CALL: usize = 256 * 1024;
    let mut chunk = [0u8; 16 * 1024];
    let mut read_total = 0usize;
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => return Ok(true),
            Ok(n) => {
                if buf.len() < cap {
                    let take = n.min(cap - buf.len());
                    buf.extend_from_slice(&chunk[..take]);
                    if take < n {
                        *truncated = true;
                    }
                } else {
                    *truncated = true;
                }
                read_total += n;
                if read_total >= MAX_DRAIN_PER_CALL {
                    return Ok(false);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(false),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

fn trim_incomplete_utf8(bytes: &[u8]) -> &[u8] {
    let mut offset = 0usize;
    while offset < bytes.len() {
        match std::str::from_utf8(&bytes[offset..]) {
            Ok(_) => return bytes,
            Err(e) if e.error_len().is_none() => return &bytes[..offset + e.valid_up_to()],
            Err(e) => {
                // Keep any earlier invalid bytes as-is (handled by from_utf8_lossy) and inspect the tail.
                offset += e.valid_up_to() + e.error_len().unwrap_or(1);
            }
        }
    }
    bytes
}

fn format_stderr(buf: &[u8], truncated: bool, cap: usize) -> String {
    let slice = if truncated { trim_incomplete_utf8(buf) } else { buf };
    let mut s = String::from_utf8_lossy(slice).into_owned();
    if truncated {
        if !s.is_empty() && !s.ends_with('\n') {
            s.push('\n');
        }
        s.push_str(&format!("… (stderr truncated at {cap} bytes)"));
    }
    s
}

#[cfg(unix)]
fn collect(mut child: std::process::Child, guard: Guard) -> Result<Collected, RunError> {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    use std::time::{Duration, Instant};
    let deadline = Instant::now() + guard.timeout;
    let group = rustix::process::Pid::from_child(&child);
    let stop = |child: &mut std::process::Child| {
        let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
        let _ = child.kill();
        let _ = child.wait();
    };
    let io = |e: std::io::Error| RunError::Command(e.to_string());
    let errno = |e: rustix::io::Errno| RunError::Command(e.to_string());
    let mut out = child.stdout.take().ok_or_else(|| RunError::Command("no standard output".into()))?;
    let mut err = child.stderr.take();
    rustix::io::ioctl_fionbio(&out, true).map_err(errno)?;
    if let Some(e) = &err {
        rustix::io::ioctl_fionbio(e, true).map_err(errno)?;
    }
    let (mut out_buf, mut err_buf) = (Vec::new(), Vec::new());
    let (mut out_eof, mut err_eof) = (false, err.is_none());
    let mut err_truncated = false;
    let mut exited = None;
    loop {
        if !out_eof {
            out_eof = drain(&mut out, &mut out_buf, guard.max_stdout).map_err(io)?;
        }
        if out_buf.len() > guard.max_stdout {
            stop(&mut child);
            return Err(RunError::TooLarge(guard.max_stdout));
        }
        if let (false, Some(e)) = (err_eof, err.as_mut()) {
            err_eof = drain_capped(e, &mut err_buf, guard.max_stderr, &mut err_truncated).map_err(io)?;
        }
        if let Some(status) = exited {
            // The command has ended and its pipes were read once more: descendants are not waited for.
            return Ok((status, out_buf, format_stderr(&err_buf, err_truncated, guard.max_stderr)));
        }
        exited = child.try_wait().map_err(io)?;
        if exited.is_some() {
            continue;
        }
        let now = Instant::now();
        if now >= deadline {
            stop(&mut child);
            return Err(RunError::Timeout(guard.timeout.as_secs()));
        }
        // Wake on output, or every few milliseconds to see whether the command has ended.
        let slice = (deadline - now).min(Duration::from_millis(if out_eof && err_eof { 2 } else { 20 }));
        let ts = Timespec { tv_sec: slice.as_secs() as i64, tv_nsec: i64::from(slice.subsec_nanos()) };
        let mut fds = Vec::new();
        if !out_eof {
            fds.push(PollFd::new(&out, PollFlags::IN));
        }
        if let (false, Some(e)) = (err_eof, err.as_ref()) {
            fds.push(PollFd::new(e, PollFlags::IN));
        }
        if fds.is_empty() {
            std::thread::sleep(slice);
        } else {
            match poll(&mut fds, Some(&ts)) {
                Ok(_) | Err(rustix::io::Errno::INTR) => {}
                Err(e) => return Err(errno(e)),
            }
        }
    }
}

#[cfg(not(unix))]
fn collect(mut child: std::process::Child, guard: Guard) -> Result<Collected, RunError> {
    use std::io::Read;
    use wait_timeout::ChildExt;
    let mut out = child.stdout.take().ok_or_else(|| RunError::Command("no standard output".into()))?;
    let limit = guard.max_stdout;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let n = (&mut out).take(limit as u64 + 1).read_to_end(&mut buf);
        (buf, n.map(|n| n > limit))
    });
    let err_cap = guard.max_stderr;
    let err_reader = child.stderr.take().map(|mut e| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let mut truncated = false;
            let mut chunk = [0u8; 16 * 1024];
            loop {
                match e.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => {
                        if buf.len() < err_cap {
                            let take = n.min(err_cap - buf.len());
                            buf.extend_from_slice(&chunk[..take]);
                            if take < n {
                                truncated = true;
                            }
                        } else {
                            truncated = true;
                        }
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
            format_stderr(&buf, truncated, err_cap)
        })
    });
    let status = match child.wait_timeout(guard.timeout) {
        Ok(Some(s)) => s,
        Ok(None) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(RunError::Timeout(guard.timeout.as_secs()));
        }
        Err(e) => return Err(RunError::Command(e.to_string())),
    };
    let (buf, over) = reader.join().map_err(|_| RunError::Command("the output reader stopped".into()))?;
    let over = over.map_err(|e| RunError::Command(format!("standard output: {e}")))?;
    if over {
        return Err(RunError::TooLarge(limit));
    }
    let stderr = err_reader.and_then(|h| h.join().ok()).unwrap_or_default();
    Ok((status, buf, stderr))
}

#[cfg(test)]
mod exec_tests {
    use super::*;

    #[test]
    fn runs_without_a_shell_and_appends_args() {
        let dir = std::env::temp_dir();
        let o = execute("printf '%s|%s' \"$HOME\"", &["a b".into()], &dir, Guard::default(), true).expect("run");
        assert_eq!(o.stdout, b"$HOME|a b", "no variable expansion, args passed whole");
        assert_eq!(o.exit_code, 0);
    }

    #[test]
    fn guards() {
        let dir = std::env::temp_dir();
        let short = Guard { timeout: std::time::Duration::from_millis(200), ..Guard::default() };
        assert!(matches!(execute("sleep 5", &[], &dir, short, true), Err(RunError::Timeout(_))));
        let small = Guard { timeout: std::time::Duration::from_secs(10), max_stdout: 10, max_stderr: 1024 };
        assert!(matches!(execute("printf 01234567890123456789", &[], &dir, small, true), Err(RunError::TooLarge(10))));
        let small_err = Guard { timeout: std::time::Duration::from_secs(10), max_stdout: 1024, max_stderr: 16 };
        let o = execute("sh -c 'printf 0123456789abcdefghijklmnopqrstuvwxyz >&2; echo ok'", &[], &dir, small_err, true).expect("run");
        assert_eq!(o.exit_code, 0);
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "ok");
        assert!(o.stderr.starts_with("0123456789abcdef"), "stderr: {}", o.stderr);
        assert!(o.stderr.contains("stderr truncated at 16 bytes"), "stderr: {}", o.stderr);
        // Continuous stderr flood still obeys timeout (does not starve the poll loop).
        let flood_guard = Guard { timeout: std::time::Duration::from_millis(250), max_stdout: 1024, max_stderr: 64 };
        assert!(matches!(execute("sh -c 'yes >&2'", &[], &dir, flood_guard, true), Err(RunError::Timeout(_))));
        // Truncating mid-UTF-8 codepoint does not leave a stray replacement char.
        let utf8_err = Guard { timeout: std::time::Duration::from_secs(10), max_stdout: 1024, max_stderr: 4 };
        let o = execute("sh -c 'printf 가나다 >&2'", &[], &dir, utf8_err, true).expect("run");
        assert!(!o.stderr.contains('\u{FFFD}'), "stray replacement char: {:?}", o.stderr);
        assert!(o.stderr.starts_with("가\n… (stderr truncated at 4 bytes)"), "stderr: {:?}", o.stderr);
        let o = execute("sh -c 'echo $ADM_ROOT; exit 3'", &[], &dir, Guard::default(), true).expect("run");
        assert_eq!(o.exit_code, 3);
        let text = String::from_utf8_lossy(&o.stdout);
        assert_eq!(text.trim_end().trim_end_matches('/'), dir.to_string_lossy().trim_end_matches('/'));
    }

    #[test]
    fn descendants_holding_the_pipe_are_not_waited_for() {
        // Once the command ends, a background child that keeps the output pipe open is not waited for.
        let dir = std::env::temp_dir();
        let t = std::time::Instant::now();
        let o = execute("sh -c 'sleep 30 & echo {}'", &[], &dir, Guard::default(), true).expect("run");
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "{}");
        assert!(t.elapsed() < std::time::Duration::from_secs(5), "waited {:?}", t.elapsed());
    }

    #[test]
    fn the_time_limit_stops_the_whole_process_group() {
        let dir = std::env::temp_dir();
        let short = Guard { timeout: std::time::Duration::from_millis(300), ..Guard::default() };
        let marker = dir.join(format!("adm-run-group-{}", std::process::id()));
        let _ = std::fs::remove_file(&marker);
        let cmd = format!("sh -c '(sleep 1; touch {}) & sleep 30'", marker.display());
        let t = std::time::Instant::now();
        let r = execute(&cmd, &[], &dir, short, true);
        assert!(matches!(r, Err(RunError::Timeout(_))), "{r:?}");
        assert!(t.elapsed() < std::time::Duration::from_secs(5), "waited {:?}", t.elapsed());
        std::thread::sleep(std::time::Duration::from_millis(1500));
        assert!(!marker.exists(), "a descendant outlived the time limit");
    }
}
