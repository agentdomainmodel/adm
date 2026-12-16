//! Medium adapters: file text → raw tree with positions (`spec/02` 3).

pub mod json;
pub mod markdown;
pub mod yaml;

use crate::value::raw::At;

/// The text of a file that must be UTF-8 (`.adm` files and the three media): a leading byte order mark is
/// read past; bytes that are not UTF-8 give the place of the first one (`spec/01` 8.1, `spec/02` 3, `D117`).
pub fn decode(bytes: Vec<u8>) -> Result<String, (At, String)> {
    let mut s = String::from_utf8(bytes).map_err(|e| {
        let ok = &e.as_bytes()[..e.utf8_error().valid_up_to()];
        let ok = std::str::from_utf8(ok).unwrap_or_default();
        let line = ok.matches('\n').count() as u32 + 1;
        let col = ok.rsplit('\n').next().map_or(0, |l| l.chars().count()) as u32 + 1;
        (At { line, col }, "the file is not UTF-8".to_string())
    })?;
    if s.starts_with('\u{feff}') {
        s.drain(..'\u{feff}'.len_utf8());
    }
    Ok(s)
}
