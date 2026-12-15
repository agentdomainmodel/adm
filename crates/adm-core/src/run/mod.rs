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
        assert_eq!(
            tokenize("python3 .adm/x.py thread").expect("ok"),
            ["python3", ".adm/x.py", "thread"]
        );
        assert_eq!(tokenize("sh -c 'a b' \"c d\" ''").expect("ok"), ["sh", "-c", "a b", "c d", ""]);
        assert!(tokenize("a 'b").is_err());
    }
}
