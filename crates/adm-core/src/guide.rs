//! The fixed texts adm ships inside the binary: the working rules, the guides, and the block that
//! `adm init` keeps in `AGENTS.md` (`spec/04` 1.5). They travel with the binary, so an agent always
//! reads the rules of the adm it runs.

use crate::command::CmdError;
use schemars::JsonSchema;
use serde::Serialize;
use std::cmp::Ordering;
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

/// Impact of upgrading an existing model across a version range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UpgradeImpact {
    /// No model-affecting milestones in the range; hosts and plugins can skip orchestration.
    None,
    /// Only meaning-preserving cleanup milestones (Track 1) in the range.
    MeaningPreserving,
    /// At least one meaning-changing or structural milestone (Track 2) in the range.
    MeaningChanging,
}

/// Classification of one model-affecting milestone (`adm guide upgrade`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UpgradeTrack {
    /// Track 1: meaning-preserving syntax or deprecation cleanup.
    MeaningPreserving,
    /// Track 2: meaning-changing or structural revision requiring user agreement.
    MeaningChanging,
}

impl UpgradeTrack {
    fn impact(self) -> UpgradeImpact {
        match self {
            UpgradeTrack::MeaningPreserving => UpgradeImpact::MeaningPreserving,
            UpgradeTrack::MeaningChanging => UpgradeImpact::MeaningChanging,
        }
    }

    fn label(self) -> &'static str {
        match self {
            UpgradeTrack::MeaningPreserving => "Track 1: meaning-preserving",
            UpgradeTrack::MeaningChanging => "Track 2: meaning-changing",
        }
    }
}

/// Static single source of truth for one model-affecting version transition.
///
/// Both the JSON `milestones` array and the transition entries rendered into `adm guide upgrade`
/// derive from this table so machine signals and agent prose never drift apart.
pub struct MilestoneSpec {
    pub version: &'static str,
    pub track: UpgradeTrack,
    pub summary: &'static str,
    pub diagnostic_codes: &'static [&'static str],
    pub details: &'static str,
}

/// Model-affecting transitions introduced after the `0.1.0` baseline, in release order.
/// Routine bug fixes, runtime rule improvements, and non-breaking additions do not appear here.
pub const UPGRADE_MILESTONES: &[MilestoneSpec] = &[];

/// One model-affecting version transition reported in JSON (`adm guide upgrade --json`, `adm serve` `guide`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UpgradeMilestone {
    /// SemVer release in which this transition was introduced.
    pub version: String,
    pub track: UpgradeTrack,
    /// Short one-line summary for host UI, notifications, or task descriptions.
    pub summary: String,
    /// `adm check` diagnostic codes (e.g. `deprecated-*`) that mechanically identify affected models.
    /// Empty means the change is semantic and cannot be filtered by `adm check` alone.
    pub diagnostic_codes: Vec<String>,
}

/// Machine-readable upgrade impact for `guide upgrade` (`adm guide upgrade [--from <ver>] --json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct UpgradeInfo {
    /// Baseline `adm` version passed via `--from` / `from`, when given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Highest impact among milestones in `(from, adm_version]` (or all recorded milestones when `from` is omitted).
    pub impact: UpgradeImpact,
    /// Model-affecting milestones in the queried range, in release order.
    pub milestones: Vec<UpgradeMilestone>,
}

/// Summary of one sub-guide (`adm guide <topic> <part>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct GuidePartEntry {
    pub name: String,
    pub summary: String,
}

/// Summary of one top-level guide (`adm guide`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct GuideEntry {
    pub name: String,
    pub summary: String,
    pub parts: Vec<GuidePartEntry>,
}

/// Report returned by `adm guide --json` and `adm serve` `guide`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GuideReport {
    /// List of embedded guides (`adm guide` with no topic).
    List { adm_version: String, guides: Vec<GuideEntry> },
    /// Content of one embedded guide (`adm guide <topic> [part]`).
    Guide {
        adm_version: String,
        topic: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        part: Option<String>,
        summary: String,
        text: String,
        /// Structured transition metadata, present only for `topic == "upgrade"`.
        #[serde(skip_serializing_if = "Option::is_none")]
        upgrade: Option<UpgradeInfo>,
    },
}

/// Strict SemVer 2.0.0 version for upgrade range comparisons (major.minor.patch[-pre][+build]).
#[derive(Debug, Clone, PartialEq, Eq)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<PreId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PreId {
    Num(u64),
    Alpha(String),
}

impl SemVer {
    fn parse(raw: &str) -> Option<Self> {
        let (without_build, build) = match raw.split_once('+') {
            Some((a, b)) => (a, Some(b)),
            None => (raw, None),
        };
        if let Some(b) = build
            && (b.is_empty() || !b.split('.').all(is_valid_ident))
        {
            return None;
        }
        let (core, pre_str) = match without_build.split_once('-') {
            Some((a, b)) => (a, Some(b)),
            None => (without_build, None),
        };
        let mut nums = core.split('.');
        let major = parse_num(nums.next()?)?;
        let minor = parse_num(nums.next()?)?;
        let patch = parse_num(nums.next()?)?;
        if nums.next().is_some() {
            return None;
        }
        let mut pre = Vec::new();
        if let Some(p) = pre_str {
            if p.is_empty() {
                return None;
            }
            for seg in p.split('.') {
                if !is_valid_ident(seg) {
                    return None;
                }
                if seg.bytes().all(|b| b.is_ascii_digit()) {
                    pre.push(PreId::Num(parse_num(seg)?));
                } else {
                    pre.push(PreId::Alpha(seg.to_string()));
                }
            }
        }
        Some(SemVer { major, minor, patch, pre })
    }
}

fn parse_num(s: &str) -> Option<u64> {
    if s.is_empty() || (s.len() > 1 && s.starts_with('0')) || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn is_valid_ident(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

impl Ord for PreId {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (PreId::Num(a), PreId::Num(b)) => a.cmp(b),
            (PreId::Num(_), PreId::Alpha(_)) => Ordering::Less,
            (PreId::Alpha(_), PreId::Num(_)) => Ordering::Greater,
            (PreId::Alpha(a), PreId::Alpha(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for PreId {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch)).then_with(|| {
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            }
        })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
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

/// Build a structured guide report (list, single guide, or upgrade guide with transition metadata).
pub fn report(topic: Option<&str>, part: Option<&str>, from: Option<&str>) -> Result<GuideReport, CmdError> {
    report_for_version(topic, part, from, crate::VERSION, UPGRADE_MILESTONES)
}

fn report_for_version(
    topic: Option<&str>,
    part: Option<&str>,
    from: Option<&str>,
    current_version: &str,
    milestones: &[MilestoneSpec],
) -> Result<GuideReport, CmdError> {
    if part.is_some() && topic.is_none() {
        return Err(CmdError::cannot_run("invalid-argument", "`part` requires `topic`"));
    }
    if from.is_some() && (topic != Some("upgrade") || part.is_some()) {
        return Err(CmdError::cannot_run("invalid-argument", "`from` is only valid for `guide upgrade`"));
    }
    let Some(topic) = topic else {
        let guides = GUIDES
            .iter()
            .map(|g| GuideEntry {
                name: g.name.to_string(),
                summary: g.summary.to_string(),
                parts: g.parts.iter().map(|p| GuidePartEntry { name: p.name.to_string(), summary: p.summary.to_string() }).collect(),
            })
            .collect();
        return Ok(GuideReport::List { adm_version: current_version.to_string(), guides });
    };
    let Some(g) = find(topic, part) else {
        let name = part.map_or_else(|| topic.to_string(), |p| format!("{topic} {p}"));
        return Err(CmdError::result("not-found", format!("no guide {name} · adm guide")));
    };
    let (text, upgrade) = if topic == "upgrade" && part.is_none() {
        let current = SemVer::parse(current_version)
            .ok_or_else(|| CmdError::failed("internal", format!("invalid adm version `{current_version}`")))?;
        let from_ver = match from {
            Some(raw) => {
                let parsed = SemVer::parse(raw).ok_or_else(|| {
                    CmdError::cannot_run(
                        "invalid-argument",
                        format!("`from` `{raw}` is not a valid SemVer version (expected e.g. `0.1.0`)"),
                    )
                })?;
                if parsed > current {
                    return Err(CmdError::cannot_run(
                        "invalid-argument",
                        format!("`from` version `{raw}` is newer than this adm ({current_version}): downgrades are not supported"),
                    ));
                }
                Some(parsed)
            }
            None => None,
        };
        let mut matched: Vec<&MilestoneSpec> = Vec::new();
        for m in milestones {
            let mv = SemVer::parse(m.version)
                .ok_or_else(|| CmdError::failed("internal", format!("invalid milestone version `{}`", m.version)))?;
            if mv > current {
                continue;
            }
            if let Some(ref f) = from_ver
                && mv <= *f
            {
                continue;
            }
            matched.push(m);
        }
        let impact = matched.iter().map(|m| m.track.impact()).max().unwrap_or(UpgradeImpact::None);
        let text = render_upgrade_text(g.text, &matched, from, current_version);
        let upgrade = UpgradeInfo {
            from: from.map(str::to_string),
            impact,
            milestones: matched
                .into_iter()
                .map(|m| UpgradeMilestone {
                    version: m.version.to_string(),
                    track: m.track,
                    summary: m.summary.to_string(),
                    diagnostic_codes: m.diagnostic_codes.iter().map(|c| (*c).to_string()).collect(),
                })
                .collect(),
        };
        (text, Some(upgrade))
    } else {
        (g.text.to_string(), None)
    };
    Ok(GuideReport::Guide {
        adm_version: current_version.to_string(),
        topic: topic.to_string(),
        part: part.map(str::to_string),
        summary: g.summary.to_string(),
        text,
        upgrade,
    })
}

fn render_upgrade_text(base: &str, matched: &[&MilestoneSpec], from: Option<&str>, current_version: &str) -> String {
    let mut out = base.to_string();
    if matched.is_empty() {
        if let Some(f) = from {
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(&format!("\n→ no model-affecting transitions between `{f}` and `{current_version}`.\n"));
        }
        return out;
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    if let Some(f) = from {
        out.push_str(&format!("\n→ showing model-affecting transitions between `{f}` and `{current_version}`:\n"));
    }
    for m in matched {
        out.push_str(&format!("\n### `{}` ({})\n\n- **Summary**: {}\n", m.version, m.track.label(), m.summary));
        if !m.diagnostic_codes.is_empty() {
            let codes = m.diagnostic_codes.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(", ");
            out.push_str(&format!("- **Mechanical detection (`adm check`)**: {codes}\n"));
        }
        if !m.details.is_empty() {
            out.push_str(&format!("\n{}\n", m.details.trim_end()));
        }
    }
    out
}

/// Render a `GuideReport` as human/agent-readable markdown text.
pub fn render_text(report: &GuideReport) -> String {
    match report {
        GuideReport::List { .. } => list(),
        GuideReport::Guide { text, .. } => text.clone(),
    }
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

    #[test]
    fn semver_parsing_and_ordering() {
        let p = |s: &str| SemVer::parse(s).unwrap_or_else(|| panic!("valid semver: {s}"));
        assert!(p("0.1.0") < p("0.1.1"));
        assert!(p("0.1.9") < p("0.2.0"));
        assert!(p("0.2.0-alpha.1") < p("0.2.0-beta.1"));
        assert!(p("0.2.0-rc.2") < p("0.2.0-rc.10"));
        assert!(p("0.2.0-rc.1") < p("0.2.0"));
        assert_eq!(p("0.2.0+build.1"), p("0.2.0+build.2"));
        for bad in ["", "0.1", "v0.1.0", "01.0.0", "0.1.0-", "0.1.0+", "0.1.0-01", "1.2.3.4", "a.b.c"] {
            assert!(SemVer::parse(bad).is_none(), "should reject `{bad}`");
        }
    }

    #[test]
    fn upgrade_milestones_table_is_valid_and_ordered() {
        let current = SemVer::parse(crate::VERSION).expect("valid crate version");
        let mut prev: Option<SemVer> = None;
        for m in UPGRADE_MILESTONES {
            let v = SemVer::parse(m.version).unwrap_or_else(|| panic!("bad milestone version {}", m.version));
            assert!(v <= current, "milestone {} is newer than crate version {}", m.version, crate::VERSION);
            if let Some(ref p) = prev {
                assert!(v >= *p, "milestones out of order: {} after {:?}", m.version, p);
            }
            assert!(!m.summary.trim().is_empty(), "empty summary in milestone {}", m.version);
            prev = Some(v);
        }
    }

    #[test]
    fn upgrade_report_filters_ranges_and_renders_from_single_source() {
        const SAMPLE: &[MilestoneSpec] = &[
            MilestoneSpec {
                version: "0.2.0",
                track: UpgradeTrack::MeaningPreserving,
                summary: "Replace deprecated slot spelling",
                diagnostic_codes: &["deprecated-old-slot"],
                details: "Rename `old_slot` to `new_slot` when existing meaning stays identical.",
            },
            MilestoneSpec {
                version: "0.3.0",
                track: UpgradeTrack::MeaningChanging,
                summary: "Split policy scope boundary",
                diagnostic_codes: &[],
                details: "Agree with the user on which policies stay model-wide.",
            },
        ];

        // Patch jump with no milestones -> impact none.
        let r = report_for_version(Some("upgrade"), None, Some("0.1.0"), "0.1.1", SAMPLE).expect("patch");
        let GuideReport::Guide { upgrade: Some(u), text, .. } = r else { panic!("expected upgrade guide") };
        assert_eq!(u.impact, UpgradeImpact::None);
        assert!(u.milestones.is_empty());
        assert!(text.contains("no model-affecting transitions between `0.1.0` and `0.1.1`"));

        // Track 1 only -> meaning_preserving with diagnostic_codes.
        let r = report_for_version(Some("upgrade"), None, Some("0.1.0"), "0.2.0", SAMPLE).expect("track1");
        let GuideReport::Guide { upgrade: Some(u), text, .. } = r else { panic!("expected upgrade guide") };
        assert_eq!(u.impact, UpgradeImpact::MeaningPreserving);
        assert_eq!(u.milestones.len(), 1);
        assert_eq!(u.milestones[0].diagnostic_codes, vec!["deprecated-old-slot"]);
        assert!(text.contains("### `0.2.0` (Track 1: meaning-preserving)"));
        assert!(text.contains("`deprecated-old-slot`"));

        // Multi-version jump (0.1.0 -> 0.3.0) -> highest impact meaning_changing and both milestones.
        let r = report_for_version(Some("upgrade"), None, Some("0.1.0"), "0.3.0", SAMPLE).expect("jump");
        let GuideReport::Guide { upgrade: Some(u), text, .. } = r else { panic!("expected upgrade guide") };
        assert_eq!(u.impact, UpgradeImpact::MeaningChanging);
        assert_eq!(u.milestones.len(), 2);
        assert!(text.contains("### `0.2.0`"));
        assert!(text.contains("### `0.3.0` (Track 2: meaning-changing)"));

        // Partial range (0.2.0 -> 0.3.0) excludes 0.2.0.
        let r = report_for_version(Some("upgrade"), None, Some("0.2.0"), "0.3.0", SAMPLE).expect("partial");
        let GuideReport::Guide { upgrade: Some(u), .. } = r else { panic!("expected upgrade guide") };
        assert_eq!(u.milestones.len(), 1);
        assert_eq!(u.milestones[0].version, "0.3.0");

        // Downgrade and bad inputs are explicit invalid-argument errors.
        let err = report_for_version(Some("upgrade"), None, Some("0.4.0"), "0.3.0", SAMPLE).expect_err("downgrade error");
        assert_eq!(err.code, "invalid-argument");
        let err = report_for_version(Some("upgrade"), None, Some("not-a-ver"), "0.3.0", SAMPLE).expect_err("invalid semver");
        assert_eq!(err.code, "invalid-argument");
        let err = report_for_version(Some("rules"), None, Some("0.1.0"), "0.3.0", SAMPLE).expect_err("from on non-upgrade");
        assert_eq!(err.code, "invalid-argument");
        let err = report_for_version(None, Some("judgment"), None, "0.3.0", SAMPLE).expect_err("part without topic");
        assert_eq!(err.code, "invalid-argument");
    }
}
