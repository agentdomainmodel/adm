//! YAML → raw value tree with positions, no type coercion (`spec/02` 3.1).
//!
//! Every scalar keeps the exact written text and whether it was quoted, so the
//! declared type decides what it means. Duplicate keys are found here.

use saphyr_parser::{Event, Parser, ScalarStyle};
use std::collections::HashMap;

/// A position in a file (1-based line and column).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct At {
    pub line: u32,
    pub col: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Plain,
    Quoted,
    Block,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Scalar { text: String, style: Style, at: At },
    Seq { items: Vec<Node>, at: At },
    Map { entries: Vec<(String, At, Node)>, at: At },
}

impl Node {
    pub fn at(&self) -> At {
        match self {
            Node::Scalar { at, .. } | Node::Seq { at, .. } | Node::Map { at, .. } => *at,
        }
    }

    /// Unquoted `null`, `~` or nothing: no value in every type (`spec/02` 3.1).
    pub fn is_null(&self) -> bool {
        matches!(self, Node::Scalar { text, style: Style::Plain, .. } if text.is_empty() || text == "null" || text == "~")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct YamlError {
    pub at: At,
    pub message: String,
    pub duplicate_key: bool,
}

fn at_of(m: &saphyr_parser::Marker, line_offset: u32) -> At {
    At {
        line: m.line() as u32 + line_offset,
        col: m.col() as u32 + 1,
    }
}

/// Parse one YAML document. An empty document is an empty map.
/// `line_offset` shifts reported lines (frontmatter starts after `---`).
pub fn parse(src: &str, line_offset: u32) -> Result<Node, YamlError> {
    let mut b = Builder {
        stack: Vec::new(),
        anchors: HashMap::new(),
        root: None,
        docs: 0,
        line_offset,
    };
    for ev in Parser::new_from_str(src) {
        let (ev, span) = ev.map_err(|e| YamlError {
            at: at_of(e.marker(), line_offset),
            message: e.info().to_string(),
            duplicate_key: false,
        })?;
        b.event(ev, at_of(&span.start, line_offset))?;
    }
    Ok(b.root.unwrap_or(Node::Map {
        entries: vec![],
        at: At {
            line: 1 + line_offset,
            col: 1,
        },
    }))
}

enum Frame {
    Seq {
        items: Vec<Node>,
        at: At,
        anchor: usize,
    },
    Map {
        entries: Vec<(String, At, Node)>,
        pending: Option<(String, At)>,
        at: At,
        anchor: usize,
    },
}

struct Builder {
    stack: Vec<Frame>,
    anchors: HashMap<usize, Node>,
    root: Option<Node>,
    docs: u32,
    line_offset: u32,
}

impl Builder {
    fn event(&mut self, ev: Event, at: At) -> Result<(), YamlError> {
        match ev {
            Event::DocumentStart(_) => {
                self.docs += 1;
                if self.docs > 1 {
                    return Err(YamlError {
                        at,
                        message: "only one YAML document is allowed".into(),
                        duplicate_key: false,
                    });
                }
            }
            Event::Scalar(text, style, anchor, _) => {
                let style = match style {
                    ScalarStyle::Plain => Style::Plain,
                    ScalarStyle::SingleQuoted | ScalarStyle::DoubleQuoted => Style::Quoted,
                    ScalarStyle::Literal | ScalarStyle::Folded => Style::Block,
                };
                let node = Node::Scalar {
                    text: text.into_owned(),
                    style,
                    at,
                };
                if anchor > 0 {
                    self.anchors.insert(anchor, node.clone());
                }
                self.push(node)?;
            }
            Event::Alias(id) => {
                let node = self.anchors.get(&id).cloned().ok_or(YamlError {
                    at,
                    message: "unknown alias".into(),
                    duplicate_key: false,
                })?;
                self.push(node)?;
            }
            Event::SequenceStart(anchor, _) => self.stack.push(Frame::Seq { items: vec![], at, anchor }),
            Event::MappingStart(anchor, _) => self.stack.push(Frame::Map {
                entries: vec![],
                pending: None,
                at,
                anchor,
            }),
            Event::SequenceEnd | Event::MappingEnd => {
                let node = match self.stack.pop() {
                    Some(Frame::Seq { items, at, anchor }) => {
                        let n = Node::Seq { items, at };
                        if anchor > 0 {
                            self.anchors.insert(anchor, n.clone());
                        }
                        n
                    }
                    Some(Frame::Map { entries, at, anchor, .. }) => {
                        let n = Node::Map { entries, at };
                        if anchor > 0 {
                            self.anchors.insert(anchor, n.clone());
                        }
                        n
                    }
                    None => return Ok(()),
                };
                self.push(node)?;
            }
            _ => {}
        }
        let _ = self.line_offset;
        Ok(())
    }

    fn push(&mut self, node: Node) -> Result<(), YamlError> {
        match self.stack.last_mut() {
            None => {
                self.root = Some(node);
            }
            Some(Frame::Seq { items, .. }) => items.push(node),
            Some(Frame::Map { entries, pending, .. }) => match pending.take() {
                None => {
                    let (key, at) = match node {
                        Node::Scalar { text, at, .. } => (text, at),
                        other => {
                            return Err(YamlError {
                                at: other.at(),
                                message: "a map key must be plain text".into(),
                                duplicate_key: false,
                            });
                        }
                    };
                    if let Some((_, prev, _)) = entries.iter().find(|(k, _, _)| *k == key) {
                        return Err(YamlError {
                            at,
                            message: format!("duplicate key `{key}` (first at line {})", prev.line),
                            duplicate_key: true,
                        });
                    }
                    *pending = Some((key, at));
                }
                Some((key, at)) => entries.push((key, at, node)),
            },
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(src: &str) -> Vec<(String, Node)> {
        match parse(src, 0) {
            Ok(Node::Map { entries, .. }) => entries.into_iter().map(|(k, _, n)| (k, n)).collect(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn keeps_written_text_and_style() {
        let m = map("a: null\nb: ~\nc: \"null\"\nd: 001234\ne: yes\nf:\ng: |\n  x\n  y\n");
        assert!(m[0].1.is_null());
        assert!(m[1].1.is_null());
        assert!(!m[2].1.is_null());
        assert!(matches!(&m[3].1, Node::Scalar { text, .. } if text == "001234"));
        assert!(matches!(&m[4].1, Node::Scalar { text, .. } if text == "yes"));
        assert!(m[5].1.is_null());
        assert!(matches!(&m[6].1, Node::Scalar { text, style: Style::Block, .. } if text == "x\ny\n"));
    }

    #[test]
    fn duplicate_key() {
        let e = parse("a: 1\nb: 2\na: 3\n", 0).expect_err("dup");
        assert!(e.duplicate_key);
        assert_eq!(e.at, At { line: 3, col: 1 });
    }

    #[test]
    fn positions_with_offset() {
        let m = parse("a:\n  b: x\n", 1).expect("ok");
        let Node::Map { entries, .. } = m else { panic!() };
        let Node::Map { entries: inner, .. } = &entries[0].2 else {
            panic!()
        };
        assert_eq!(inner[0].1, At { line: 3, col: 3 });
    }

    #[test]
    fn empty_is_empty_map() {
        assert!(matches!(parse("", 0), Ok(Node::Map { entries, .. }) if entries.is_empty()));
    }
}
