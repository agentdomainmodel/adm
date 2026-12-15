//! The raw tree every medium produces before types are applied (`spec/02` 3).

use crate::media::yaml;

/// A position in a file (1-based line and column).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord, Hash)]
pub struct At {
    pub line: u32,
    pub col: u32,
}

/// A written value: what YAML, JSON or a markdown section said, without type coercion.
#[derive(Debug, Clone, PartialEq)]
pub enum Raw {
    /// No value: unquoted `null`·`~`, nothing, or JSON `null`.
    Null(At),
    /// Text as written. `plain` is an unquoted YAML scalar (numbers are written plain).
    Str {
        text: String,
        plain: bool,
        at: At,
    },
    /// A JSON number literal.
    Num {
        text: String,
        at: At,
    },
    /// A JSON boolean (no declared type takes it).
    Bool {
        v: bool,
        at: At,
    },
    Seq {
        items: Vec<Raw>,
        at: At,
    },
    Map {
        entries: Vec<(String, At, Raw)>,
        at: At,
    },
}

impl Raw {
    pub fn at(&self) -> At {
        match self {
            Raw::Null(at)
            | Raw::Str { at, .. }
            | Raw::Num { at, .. }
            | Raw::Bool { at, .. }
            | Raw::Seq { at, .. }
            | Raw::Map { at, .. } => *at,
        }
    }

    pub fn describe(&self) -> &'static str {
        match self {
            Raw::Null(_) => "nothing",
            Raw::Str { .. } => "text",
            Raw::Num { .. } => "a number",
            Raw::Bool { .. } => "a boolean",
            Raw::Seq { .. } => "a list",
            Raw::Map { .. } => "a map",
        }
    }
}

impl From<yaml::Node> for Raw {
    fn from(n: yaml::Node) -> Self {
        match n {
            ref s @ yaml::Node::Scalar { at, .. } if s.is_null() => Raw::Null(at),
            yaml::Node::Scalar { text, style, at } => Raw::Str { text, plain: style == yaml::Style::Plain, at },
            yaml::Node::Seq { items, at } => Raw::Seq { items: items.into_iter().map(Raw::from).collect(), at },
            yaml::Node::Map { entries, at } => {
                Raw::Map { entries: entries.into_iter().map(|(k, a, v)| (k, a, Raw::from(v))).collect(), at }
            }
        }
    }
}
