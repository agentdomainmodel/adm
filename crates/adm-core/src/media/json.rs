//! JSON → raw value tree with positions and duplicate-key detection (for `jsonl` lines and `get` output).

use crate::value::raw::{At, Raw};

#[derive(Debug, Clone, PartialEq)]
pub struct JsonError {
    pub at: At,
    pub message: String,
    pub duplicate_key: bool,
}

/// Parse one JSON value spanning the whole text. `line` is the line number to report.
pub fn parse(src: &str, line: u32) -> Result<Raw, JsonError> {
    let mut p = P { s: src.as_bytes(), src, i: 0, line, depth: 0, mark: std::cell::Cell::new((0, line, 1)) };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.i < p.s.len() {
        return Err(p.err("unexpected text after the JSON value"));
    }
    Ok(v)
}

struct P<'a> {
    s: &'a [u8],
    src: &'a str,
    i: usize,
    line: u32,
    depth: usize,
    /// The last position worked out: `(byte, line, column)`. Positions only move forward, so each is
    /// found from the last one, in linear time over the whole text.
    mark: std::cell::Cell<(usize, u32, u32)>,
}

impl<'a> P<'a> {
    fn at(&self) -> At {
        let target = self.i.min(self.src.len());
        let (mut from, mut line, mut col) = self.mark.get();
        if target < from {
            (from, line, col) = (0, self.line, 1);
        }
        for c in self.src[from..target].chars() {
            if c == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        self.mark.set((target, line, col));
        At { line, col }
    }

    fn err(&self, m: &str) -> JsonError {
        JsonError { at: self.at(), message: m.to_string(), duplicate_key: false }
    }

    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }

    fn value(&mut self) -> Result<Raw, JsonError> {
        if matches!(self.s.get(self.i), Some(b'{' | b'[')) {
            if self.depth >= crate::limits::MAX_DEPTH {
                return Err(self.err(&crate::limits::too_deep()));
            }
            self.depth += 1;
            let v = self.nested();
            self.depth -= 1;
            return v;
        }
        self.nested()
    }

    fn nested(&mut self) -> Result<Raw, JsonError> {
        let at = self.at();
        match self.s.get(self.i) {
            Some(b'{') => {
                self.i += 1;
                let mut entries: Vec<(String, At, Raw)> = Vec::new();
                self.ws();
                if self.s.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Raw::Map { entries, at });
                }
                loop {
                    self.ws();
                    let kat = self.at();
                    if self.s.get(self.i) != Some(&b'"') {
                        return Err(self.err("expected a string key"));
                    }
                    let k = self.string()?;
                    if entries.iter().any(|(e, _, _)| *e == k) {
                        return Err(JsonError { at: kat, message: format!("duplicate key `{k}`"), duplicate_key: true });
                    }
                    self.ws();
                    if self.s.get(self.i) != Some(&b':') {
                        return Err(self.err("expected `:`"));
                    }
                    self.i += 1;
                    self.ws();
                    let v = self.value()?;
                    entries.push((k, kat, v));
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(Raw::Map { entries, at });
                        }
                        _ => return Err(self.err("expected `,` or `}`")),
                    }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.s.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Raw::Seq { items, at });
                }
                loop {
                    self.ws();
                    items.push(self.value()?);
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(Raw::Seq { items, at });
                        }
                        _ => return Err(self.err("expected `,` or `]`")),
                    }
                }
            }
            Some(b'"') => {
                let text = self.string()?;
                Ok(Raw::Str { text, plain: false, at })
            }
            Some(b't') => self.word("true", Raw::Bool { v: true, at }),
            Some(b'f') => self.word("false", Raw::Bool { v: false, at }),
            Some(b'n') => self.word("null", Raw::Null(at)),
            Some(c) if *c == b'-' || c.is_ascii_digit() => {
                let start = self.i;
                while self.i < self.s.len() && matches!(self.s[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                    self.i += 1;
                }
                let text = &self.src[start..self.i];
                if crate::value::scalar::parse_number(text).is_none() {
                    return Err(JsonError { at, message: format!("invalid number `{text}`"), duplicate_key: false });
                }
                Ok(Raw::Num { text: text.to_string(), at })
            }
            Some(_) => Err(self.err("expected a JSON value")),
            None => Err(self.err("unexpected end of the line")),
        }
    }

    fn word(&mut self, w: &str, v: Raw) -> Result<Raw, JsonError> {
        if self.src[self.i..].starts_with(w) {
            self.i += w.len();
            Ok(v)
        } else {
            Err(self.err("expected a JSON value"))
        }
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.i += 1; // opening quote
        let mut out = String::new();
        loop {
            let Some(&c) = self.s.get(self.i) else {
                return Err(self.err("unterminated string"));
            };
            match c {
                b'"' => {
                    self.i += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.i += 1;
                    let Some(&e) = self.s.get(self.i) else {
                        return Err(self.err("unterminated string"));
                    };
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex4()?;
                            let cp = if (0xD800..0xDC00).contains(&hi) {
                                if !self.src[self.i..].starts_with("\\u") {
                                    return Err(self.err("invalid surrogate pair"));
                                }
                                self.i += 2;
                                let lo = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return Err(self.err("invalid surrogate pair"));
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else {
                                hi
                            };
                            out.push(char::from_u32(cp).ok_or_else(|| self.err("invalid unicode escape"))?);
                        }
                        _ => return Err(self.err("invalid escape")),
                    }
                }
                c if c < 0x20 => return Err(self.err("control character in a string")),
                _ => {
                    let rest = &self.src[self.i..];
                    let ch = rest.chars().next().unwrap_or('\u{fffd}');
                    out.push(ch);
                    self.i += ch.len_utf8();
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, JsonError> {
        let h = self.src.get(self.i..self.i + 4).ok_or_else(|| self.err("invalid unicode escape"))?;
        if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(self.err("invalid unicode escape: \\u takes four hex digits"));
        }
        let v = u32::from_str_radix(h, 16).map_err(|_| self.err("invalid unicode escape"))?;
        self.i += 4;
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_and_positions() {
        let v = parse(r#"{"id":"a","n":12.5,"t":"한글 \"q\" é","l":[1,null,true],"m":{}}"#, 3).expect("ok");
        let Raw::Map { entries, .. } = v else { panic!() };
        assert_eq!(entries[0].1, At { line: 3, col: 2 });
        assert!(matches!(&entries[1].2, Raw::Num { text, .. } if text == "12.5"));
        assert!(matches!(&entries[2].2, Raw::Str { text, .. } if text == "한글 \"q\" é"));
        assert_eq!(entries[3].1.col, 37);
    }

    #[test]
    fn positions_across_lines() {
        // A multi-line document (an `op get` output) reports the line and column of each value.
        let v = parse("{\n  \"a\": 1,\n  \"b\": [\n    \"x\"\n  ]\n}", 1).expect("ok");
        let Raw::Map { entries, .. } = v else { panic!() };
        assert_eq!(entries[0].1, At { line: 2, col: 3 });
        assert_eq!(entries[1].1, At { line: 3, col: 3 });
        let Raw::Seq { items, .. } = &entries[1].2 else { panic!() };
        assert_eq!(items[0].at(), At { line: 4, col: 5 });
        let e = parse("{\n  \"a\": tru\n}", 1).expect_err("bad");
        assert_eq!(e.at.line, 2);
    }

    #[test]
    fn unicode_escapes_are_strict() {
        assert!(parse(r#""\ud800\u0041""#, 1).is_err(), "a high surrogate needs a low one");
        assert!(parse(r#""\ud800A""#, 1).is_err());
        assert!(parse(r#""\udc00""#, 1).is_err(), "a lone low surrogate");
        assert!(parse(r#""\u+041""#, 1).is_err(), "four hex digits");
        assert!(parse(r#""\u-041""#, 1).is_err());
        assert!(matches!(parse(r#""\ud83d\ude00""#, 1), Ok(Raw::Str { text, .. }) if text == "😀"));
    }

    #[test]
    fn errors() {
        assert!(parse(r#"{"a":1,"a":2}"#, 1).expect_err("dup").duplicate_key);
        assert!(parse(r#"{"a":01}"#, 1).is_err());
        assert!(parse(r#"{"a":1} x"#, 1).is_err());
        assert!(parse(r#"{"a":"#, 1).is_err());
    }
}
