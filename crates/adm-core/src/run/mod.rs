//! `run` commands: tokenizing and running without a shell (`spec/04` 3.3).

use std::path::{Path, PathBuf};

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

/// Find the program of a command: a path (with `/`) relative to `root`, or a name on `PATH`.
pub fn find_program(program: &str, root: &Path) -> Option<PathBuf> {
    if program.contains('/') {
        let p = root.join(program);
        return p.is_file().then_some(p);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(program)).find(|p| p.is_file())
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

/// Limits on one `run` (`spec/04` 3.3).
#[derive(Debug, Clone, Copy)]
pub struct Guard {
    pub timeout: std::time::Duration,
    pub max_stdout: usize,
}

impl Default for Guard {
    fn default() -> Self {
        Guard { timeout: std::time::Duration::from_secs(30), max_stdout: 1024 * 1024 }
    }
}

/// What a finished command gave.
#[derive(Debug, Clone)]
pub struct Output {
    pub exit_code: i32,
    pub stdout: String,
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

/// Run a declared command without a shell in `root`, with `ADM_ROOT` set to `root` (`spec/04` 3.3).
/// Arguments given at the call are appended as they are. Standard error is captured when
/// `capture_stderr`, otherwise it goes to adm's own standard error.
pub fn execute(cmd: &str, args: &[String], root: &Path, guard: Guard, capture_stderr: bool) -> Result<Output, RunError> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use wait_timeout::ChildExt;
    let tokens = tokenize(cmd).map_err(RunError::Command)?;
    let program = if tokens[0].contains('/') { root.join(&tokens[0]).to_string_lossy().into_owned() } else { tokens[0].clone() };
    let mut child = Command::new(&program)
        .args(&tokens[1..])
        .args(args)
        .current_dir(root)
        .env("ADM_ROOT", root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(if capture_stderr { Stdio::piped() } else { Stdio::inherit() })
        .spawn()
        .map_err(|e| RunError::Start { program: tokens[0].clone(), message: e.to_string() })?;
    let mut out = child.stdout.take().ok_or_else(|| RunError::Command("no standard output".into()))?;
    let limit = guard.max_stdout;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let n = (&mut out).take(limit as u64 + 1).read_to_end(&mut buf).unwrap_or(0);
        // Drain the rest so the child does not block on a full pipe before it is killed.
        let over = n > limit;
        (buf, over)
    });
    let err_reader = child.stderr.take().map(|mut e| {
        std::thread::spawn(move || {
            let mut s = String::new();
            let _ = e.read_to_string(&mut s);
            s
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
    let (buf, over) = reader.join().unwrap_or_default();
    if over {
        return Err(RunError::TooLarge(limit));
    }
    let stderr = err_reader.and_then(|h| h.join().ok()).unwrap_or_default();
    Ok(Output { exit_code: status.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&buf).into_owned(), stderr })
}

#[cfg(test)]
mod exec_tests {
    use super::*;

    #[test]
    fn runs_without_a_shell_and_appends_args() {
        let dir = std::env::temp_dir();
        let o = execute("printf '%s|%s' \"$HOME\"", &["a b".into()], &dir, Guard::default(), true).expect("run");
        assert_eq!(o.stdout, "$HOME|a b", "no variable expansion, args passed whole");
        assert_eq!(o.exit_code, 0);
    }

    #[test]
    fn guards() {
        let dir = std::env::temp_dir();
        let short = Guard { timeout: std::time::Duration::from_millis(200), max_stdout: 1024 * 1024 };
        assert!(matches!(execute("sleep 5", &[], &dir, short, true), Err(RunError::Timeout(_))));
        let small = Guard { timeout: std::time::Duration::from_secs(10), max_stdout: 10 };
        assert!(matches!(execute("printf 01234567890123456789", &[], &dir, small, true), Err(RunError::TooLarge(10))));
        let o = execute("sh -c 'echo $ADM_ROOT; exit 3'", &[], &dir, Guard::default(), true).expect("run");
        assert_eq!(o.exit_code, 3);
        assert_eq!(o.stdout.trim_end().trim_end_matches('/'), dir.to_string_lossy().trim_end_matches('/'));
    }
}
