//! The fixed texts adm ships inside the binary: the working rules, the guides, and the block that
//! `adm init` keeps in `AGENTS.md` (`spec/04` 1.5). They travel with the binary, so an agent always
//! reads the rules of the adm it runs.

use std::path::{Path, PathBuf};

/// The working rules: `adm brief --with-rules` prints them before the brief.
pub const RULES: &str = include_str!("../guide/rules.md");

/// One guide: `adm guide <name>`, or `adm guide <parent> <name>` for a part.
pub struct Guide {
    pub name: &'static str,
    pub summary: &'static str,
    pub text: &'static str,
    pub parts: &'static [Guide],
}

pub const GUIDES: &[Guide] = &[
    Guide { name: "rules", summary: "the working rules (`adm brief --with-rules` prints them with the brief)", text: RULES, parts: &[] },
    Guide {
        name: "modeling",
        summary: "designing, evolving and scripting a model: start here",
        text: include_str!("../guide/modeling.md"),
        parts: &[
            Guide {
                name: "judgment",
                summary: "concepts, boundaries, fields, rules and placement: read before proposing",
                text: include_str!("../guide/modeling/judgment.md"),
                parts: &[],
            },
            Guide {
                name: "syntax",
                summary: "`.adm` syntax, instance formats and `adm check` errors",
                text: include_str!("../guide/modeling/syntax.md"),
                parts: &[],
            },
            Guide {
                name: "evolution",
                summary: "starting a model, refactoring, media switches, splitting and upstream models",
                text: include_str!("../guide/modeling/evolution.md"),
                parts: &[],
            },
            Guide {
                name: "scripts",
                summary: "`run` scripts, Skill helper scripts and instance helper scripts",
                text: include_str!("../guide/modeling/scripts.md"),
                parts: &[],
            },
        ],
    },
    Guide {
        name: "upgrade",
        summary: "upgrading an existing model to a newer adm version (meaning-preserving vs meaning-changing tracks)",
        text: include_str!("../guide/upgrade.md"),
        parts: &[],
    },
];

/// The guide at `topic` (and `part`), or `None` when there is none.
pub fn find(topic: &str, part: Option<&str>) -> Option<&'static Guide> {
    let g = GUIDES.iter().find(|g| g.name == topic)?;
    match part {
        None => Some(g),
        Some(p) => g.parts.iter().find(|x| x.name == p),
    }
}

/// `adm guide` with no topic: every guide and how to open it.
pub fn list() -> String {
    let mut s = String::from("# adm guides\n");
    for g in GUIDES {
        s.push_str(&format!("- `adm guide {}` {}\n", g.name, g.summary));
        for p in g.parts {
            s.push_str(&format!("  - `adm guide {} {}` {}\n", g.name, p.name, p.summary));
        }
    }
    s
}

/// Revision of the `AGENTS.md` block's wording. It moves only when the wording does, apart from the
/// adm version, so `adm brief` can tell a folder that its block is behind (`spec/04` 1.5).
pub const AGENTS_BLOCK_REVISION: u32 = 1;
const AGENTS_BLOCK_BODY: &str = include_str!("../guide/agents-block.md");
const BEGIN: &str = "<!-- adm:begin r";
const END: &str = "<!-- adm:end -->";
pub const AGENTS_FILE: &str = "AGENTS.md";

/// The whole block with its markers, as `adm init` writes it.
pub fn agents_block() -> String {
    format!("{BEGIN}{AGENTS_BLOCK_REVISION} -->\n{AGENTS_BLOCK_BODY}{END}\n")
}

/// Where the block sits in a file: byte range over whole lines, and the revision it was written at.
#[derive(Debug, PartialEq, Eq)]
pub struct FoundBlock {
    pub start: usize,
    pub end: usize,
    pub revision: u32,
}

/// The adm block in an instruction file. A begin marker without its end, a second block, or a marker
/// whose revision cannot be read is an error: rewriting around it could eat the user's text.
pub fn find_block(text: &str) -> Result<Option<FoundBlock>, String> {
    let mut found: Option<FoundBlock> = None;
    let mut open: Option<(usize, u32)> = None;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let t = line.trim_end();
        if let Some(rest) = t.strip_prefix(BEGIN) {
            let rev = rest.strip_suffix(" -->").and_then(|r| r.parse::<u32>().ok());
            let Some(rev) = rev else { return Err(format!("cannot read the adm block marker `{t}`")) };
            if open.is_some() || found.is_some() {
                return Err("more than one adm block".into());
            }
            open = Some((at, rev));
        } else if t == END {
            let Some((start, revision)) = open.take() else { return Err(format!("`{END}` without a begin marker")) };
            found = Some(FoundBlock { start, end: at + line.len(), revision });
        }
        at += line.len();
    }
    if open.is_some() {
        return Err(format!("the adm block has no `{END}` line"));
    }
    Ok(found)
}

/// What `adm init` did to the instruction file.
#[derive(Debug, PartialEq, Eq)]
pub enum InitAction {
    Created,
    /// Put at the top of a file that had no block.
    Added,
    Updated {
        from: u32,
    },
    Unchanged,
}

/// Why `adm init` could not write.
#[derive(Debug)]
pub enum InitError {
    Io(String),
    /// The file's block is broken; the user fixes it by hand.
    Block(String),
}

/// Keep the adm block in `<dir>/AGENTS.md`: create the file, put the block at its top, or replace the
/// block where it stands (the user may have moved it). Text outside the block is never touched.
pub fn init(dir: &Path) -> Result<(PathBuf, InitAction), InitError> {
    let path = dir.join(AGENTS_FILE);
    let block = agents_block();
    let old = match std::fs::read_to_string(&path) {
        Ok(t) => Some(t),
        Err(e) if crate::layout::absent(&e) => None,
        Err(e) => return Err(InitError::Io(format!("{}: {e}", path.display()))),
    };
    let (text, action) = match old {
        None => (block, InitAction::Created),
        Some(old) => match find_block(&old).map_err(|e| InitError::Block(format!("{}: {e}", path.display())))? {
            None => (format!("{block}\n{old}"), InitAction::Added),
            Some(f) if old[f.start..f.end] == block => return Ok((path, InitAction::Unchanged)),
            Some(f) => (format!("{}{block}{}", &old[..f.start], &old[f.end..]), InitAction::Updated { from: f.revision }),
        },
    };
    std::fs::write(&path, text).map_err(|e| InitError::Io(format!("{}: {e}", path.display())))?;
    Ok((path, action))
}

/// What `adm init` found or left in `<dir>/.adm/model.adm`.
#[derive(Debug, PartialEq, Eq)]
pub enum ModelFile {
    /// Created empty: the first model is designed with the user, so no header is made up.
    Created,
    /// There and still empty.
    Undeclared,
    /// There with declarations; left alone.
    Declared,
}

/// Make `<dir>/.adm/model.adm` empty when it is missing, so the folder is a model root from the
/// first session on. An existing file is never touched.
pub fn init_model(dir: &Path) -> Result<ModelFile, InitError> {
    let path = dir.join(crate::model::MODEL_FILE);
    match std::fs::read_to_string(&path) {
        Ok(t) if crate::syntax::is_blank(&t) => Ok(ModelFile::Undeclared),
        Ok(_) => Ok(ModelFile::Declared),
        Err(e) if crate::layout::absent(&e) => {
            let io = |e: std::io::Error| InitError::Io(format!("{}: {e}", path.display()));
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(io)?;
            }
            std::fs::write(&path, "").map_err(io)?;
            Ok(ModelFile::Created)
        }
        // Not UTF-8 or another reading problem: a declaration that exists, for `adm check` to report.
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => Ok(ModelFile::Declared),
        Err(e) => Err(InitError::Io(format!("{}: {e}", path.display()))),
    }
}

/// The revision of the block in `<root>/AGENTS.md`, when there is a readable one.
pub fn block_revision(root: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(root.join(AGENTS_FILE)).ok()?;
    find_block(&text).ok().flatten().map(|f| f.revision)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The block's wording is pinned to its revision: changing the words without moving
    /// `AGENTS_BLOCK_REVISION` would leave folders on the old wording with no notice.
    #[test]
    fn the_block_wording_moves_with_its_revision() {
        let pinned = (1, "d0ad50fd89b6d6ed36b6c54681bf9459bec9a34e9a71fb580a62de0110e6ca61");
        let hash = blake3::hash(AGENTS_BLOCK_BODY.as_bytes()).to_hex().to_string();
        assert_eq!(
            (AGENTS_BLOCK_REVISION, hash.as_str()),
            pinned,
            "the AGENTS.md block changed: raise AGENTS_BLOCK_REVISION and pin the new hash"
        );
    }

    #[test]
    fn every_guide_opens() {
        for g in GUIDES {
            assert!(find(g.name, None).is_some());
            for p in g.parts {
                assert!(find(g.name, Some(p.name)).is_some());
            }
        }
        assert!(find("nosuch", None).is_none());
        assert!(find("modeling", Some("nosuch")).is_none());
    }

    #[test]
    fn the_block_is_found_over_whole_lines() {
        let text = format!("# Mine\n\n{}\nmore\n", agents_block());
        let f = find_block(&text).expect("readable").expect("a block");
        assert_eq!(f.revision, AGENTS_BLOCK_REVISION);
        assert_eq!(&text[f.start..f.end], agents_block());
    }

    #[test]
    fn a_broken_block_is_an_error() {
        assert!(find_block("<!-- adm:begin r1 -->\nno end\n").is_err());
        assert!(find_block("<!-- adm:end -->\n").is_err());
        assert!(find_block("<!-- adm:begin rx -->\n<!-- adm:end -->\n").is_err());
        let two = format!("{}{}", agents_block(), agents_block());
        assert!(find_block(&two).is_err());
        assert_eq!(find_block("plain\n").expect("readable"), None);
    }
}
