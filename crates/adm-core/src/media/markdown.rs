//! Markdown: `---` frontmatter and `## <key>` body sections (`spec/02` 3.2).

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

/// A document split at its frontmatter.
#[derive(Debug, Clone, PartialEq)]
pub struct Split<'a> {
    /// YAML between the `---` lines, if there is a frontmatter block.
    pub frontmatter: Option<&'a str>,
    /// Line number (1-based) of the line before the YAML text (the opening `---`).
    pub frontmatter_line: u32,
    /// Everything after the frontmatter.
    pub body: &'a str,
    /// Line number (1-based) where the body starts.
    pub body_line: u32,
}

/// Split off a frontmatter block that starts on the first line.
pub fn split(src: &str) -> Result<Split<'_>, (u32, String)> {
    let first_end = src.find('\n').unwrap_or(src.len());
    if src[..first_end].trim_end() != "---" {
        return Ok(Split { frontmatter: None, frontmatter_line: 0, body: src, body_line: 1 });
    }
    let mut pos = (first_end + 1).min(src.len());
    let yaml_start = pos;
    let mut line = 2u32;
    while pos < src.len() {
        let end = src[pos..].find('\n').map_or(src.len(), |e| pos + e);
        if src[pos..end].trim_end() == "---" {
            let body_start = (end + 1).min(src.len());
            return Ok(Split {
                frontmatter: Some(&src[yaml_start..pos]),
                frontmatter_line: 1,
                body: &src[body_start..],
                body_line: line + 1,
            });
        }
        pos = end + 1;
        line += 1;
    }
    Err((1, "frontmatter is not closed: add a line with ---".into()))
}

/// One `## <key>` section of the body.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub key: String,
    /// Line of the `##` heading (1-based, in the whole file).
    pub line: u32,
    /// Text of the section with leading and trailing blank lines removed.
    pub text: String,
}

/// A problem in the body structure.
#[derive(Debug, Clone, PartialEq)]
pub struct StructureError {
    pub line: u32,
    pub message: String,
}

/// Split a body into `##` sections. H1 and text outside sections are errors.
pub fn sections(body: &str, body_line: u32) -> (Vec<Section>, Vec<StructureError>) {
    let line_of = |off: usize| body_line + body[..off].matches('\n').count() as u32;
    let mut heads: Vec<(usize, usize, String)> = Vec::new(); // start, end of heading, key
    let mut h1_ranges: Vec<std::ops::Range<usize>> = Vec::new();
    let mut errors = Vec::new();
    let mut depth = 0usize;
    let mut first_block: Option<usize> = None;
    let mut parser = Parser::new(body).into_offset_iter().peekable();
    while let Some((ev, range)) = parser.next() {
        match ev {
            Event::Start(Tag::Heading { level, .. }) if depth == 0 => {
                for (inner, _) in parser.by_ref() {
                    if matches!(inner, Event::End(TagEnd::Heading(_))) {
                        break;
                    }
                }
                match level {
                    HeadingLevel::H1 => {
                        h1_ranges.push(range.clone());
                        errors.push(StructureError {
                            line: line_of(range.start),
                            message: "a markdown instance has no H1: start body sections with ##".into(),
                        });
                    }
                    HeadingLevel::H2 => {
                        let key = heading_key(&body[range.start..range.end]);
                        heads.push((range.start, range.end, key));
                    }
                    _ => {
                        if heads.is_empty() {
                            first_block.get_or_insert(range.start);
                        }
                    }
                }
            }
            Event::Start(_) => {
                if depth == 0 && heads.is_empty() {
                    first_block.get_or_insert(range.start);
                }
                depth += 1;
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Rule | Event::Html(_) | Event::Text(_) if depth == 0 && heads.is_empty() => {
                first_block.get_or_insert(range.start);
            }
            _ => {}
        }
    }
    let prefix_end = heads.first().map_or(body.len(), |h| h.0);
    if let Some(off) = first_non_ws_outside(&body[..prefix_end], &h1_ranges) {
        first_block = Some(first_block.map_or(off, |prev| prev.min(off)));
    }
    if let Some(off) = first_block
        && heads.first().is_none_or(|h| off < h.0)
    {
        errors.push(StructureError { line: line_of(off), message: "text outside any ## section".into() });
    }
    let mut out = Vec::new();
    for (i, (start, end, key)) in heads.iter().enumerate() {
        let next = heads.get(i + 1).map_or(body.len(), |h| h.0);
        let raw = &body[*end..next];
        out.push(Section { key: key.clone(), line: line_of(*start), text: trim_blank_lines(raw) });
    }
    (out, errors)
}

/// Extract the section key from an H2 heading without silently stripping inline markup, escapes,
/// or character references.
fn heading_key(raw: &str) -> String {
    let trimmed = raw.trim_end_matches(['\r', '\n']);
    let after_indent = trimmed.trim_start_matches(' ');
    if !trimmed.contains('\n')
        && let Some(rest) = after_indent.strip_prefix("##")
        && (rest.is_empty() || rest.starts_with([' ', '\t']))
    {
        // ATX `## <key>`: strip optional closing `#` sequence preceded by space/tab.
        let mut inner = rest.trim_matches([' ', '\t']);
        let without_hashes = inner.trim_end_matches('#');
        if without_hashes.len() < inner.len() && (without_hashes.is_empty() || without_hashes.ends_with([' ', '\t'])) {
            inner = without_hashes.trim_end_matches([' ', '\t']);
        }
        return inner.to_string();
    }
    // Setext H2: keep the raw line(s) above the underline verbatim.
    let lines: Vec<&str> = trimmed.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    if lines.len() >= 2 {
        return lines[..lines.len() - 1].join("\n").trim().to_string();
    }
    trimmed.trim().to_string()
}

/// First non-whitespace byte offset in `prefix` that is not covered by any excluded range (e.g. H1).
fn first_non_ws_outside(prefix: &str, excluded: &[std::ops::Range<usize>]) -> Option<usize> {
    prefix.char_indices().find_map(
        |(idx, ch)| {
            if ch.is_whitespace() || excluded.iter().any(|r| r.contains(&idx)) { None } else { Some(idx) }
        },
    )
}

fn trim_blank_lines(s: &str) -> String {
    let lines: Vec<&str> = s.split('\n').collect();
    let first = lines.iter().position(|l| !l.trim().is_empty());
    let last = lines.iter().rposition(|l| !l.trim().is_empty());
    match (first, last) {
        (Some(a), Some(b)) => lines[a..=b].iter().map(|l| l.trim_end_matches('\r')).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_frontmatter() {
        let s = split("---\na: 1\n---\n## x\ntext\n").expect("ok");
        assert_eq!(s.frontmatter, Some("a: 1\n"));
        assert_eq!(s.body_line, 4);
        assert_eq!(s.body, "## x\ntext\n");
        assert!(split("---\na: 1\n").is_err());
        assert_eq!(split("## x\n").expect("ok").frontmatter, None);
    }

    #[test]
    fn sections_and_errors() {
        let body = "orphan\n\n## background\n\nSome text\n\n```\n## not a heading\n```\n\n### sub\nmore\n\n## decision\nfinal\n# H1\n";
        let (secs, errs) = sections(body, 1);
        assert_eq!(secs.len(), 2);
        assert_eq!(secs[0].key, "background");
        assert_eq!(secs[0].text, "Some text\n\n```\n## not a heading\n```\n\n### sub\nmore");
        assert_eq!(secs[1].text, "final\n# H1");
        assert_eq!(errs.len(), 2);
        assert_eq!(errs[0].line, 16);
        assert_eq!(errs[1].line, 1);
    }

    #[test]
    fn heading_inline_markup_and_leading_link_def_are_not_lost() {
        let body = "## **a** 단, 환불 불가\ntext\n## **a**\nmore\n## [a](https://example.com)\nlink\n## a\\_b\nesc\n";
        let (secs, errs) = sections(body, 1);
        assert!(errs.is_empty());
        assert_eq!(
            secs.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(),
            vec!["**a** 단, 환불 불가", "**a**", "[a](https://example.com)", "a\\_b"]
        );

        let body_with_link_def = "[ref]: https://example.com\n\n## note\nhello [ref]\n";
        let (secs, errs) = sections(body_with_link_def, 5);
        assert_eq!(secs.len(), 1);
        assert_eq!(secs[0].key, "note");
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].line, 5);
        assert_eq!(errs[0].message, "text outside any ## section");

        // Link reference definitions inside a section are preserved verbatim.
        let body_inside = "## note\nhello [x][ref]\n\n[ref]: https://example.com\n";
        let (secs, errs) = sections(body_inside, 1);
        assert!(errs.is_empty());
        assert_eq!(secs.len(), 1);
        assert!(secs[0].text.contains("[ref]: https://example.com"));

        // H1 before first H2 produces only the H1 error, not a duplicate orphan-text error.
        let body_h1 = "# Title\n\n## note\nhi\n";
        let (_, errs) = sections(body_h1, 1);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].message.contains("no H1"));

        // Setext H2 preserves escapes, character references, and leading `##` without space;
        // ATX closing `#` sequence is stripped only when preceded by whitespace.
        let body_setext = "a\\_b\n---\n1\n\nn&#111;te\n---\n2\n\n##note\n---\n3\n\n## note ###\n4\n";
        let (secs, errs) = sections(body_setext, 1);
        assert!(errs.is_empty());
        assert_eq!(secs.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(), vec!["a\\_b", "n&#111;te", "##note", "note"]);
    }
}
