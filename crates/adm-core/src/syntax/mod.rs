//! `.adm` parser: a hand-written line parser that follows exactly.

pub mod ast;

use crate::diag::{Diagnostic, codes};
use ast::*;

/// A parsed declaration file and the warnings the parser noticed.
#[derive(Debug, Clone)]
pub struct Parsed {
    pub file: File,
    pub warnings: Vec<Diagnostic>,
}

/// Parse a declaration file. A syntax error stops the parse.
/// A declaration file with nothing declared yet: only blank and comment lines. `adm init` leaves one,
/// and it is the state before the first model is designed, not a syntax error.
pub fn is_blank(src: &str) -> bool {
    src.lines().all(|l| {
        let t = l.trim_matches(is_ws);
        t.is_empty() || t.starts_with('#')
    })
}

pub fn parse(src: &str, file_label: &str) -> Result<Parsed, Diagnostic> {
    let lines: Vec<&str> = src.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let mut p = Parser { lines, i: 0, file: file_label.to_string(), warnings: Vec::new(), removed: Vec::new(), depth: 0 };
    let file = p.file()?;
    Ok(Parsed { file, warnings: p.warnings })
}

pub fn is_name(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn is_qname(s: &str) -> bool {
    match s.split_once('.') {
        Some((a, b)) => is_name(a) && is_name(b),
        None => is_name(s),
    }
}

pub fn is_path(s: &str) -> bool {
    s.split('.').all(is_name)
}

fn is_ws(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// A cursor over one line. Tracks both byte offset and 1-based char column in O(1).
struct Cur<'a> {
    s: &'a str,
    pos: usize,
    col: u32,
    line: u32,
}

impl<'a> Cur<'a> {
    fn new(s: &'a str, line: u32) -> Self {
        Cur { s, pos: 0, col: 1, line }
    }

    fn rest(&self) -> &'a str {
        &self.s[self.pos..]
    }

    fn here(&self) -> Pos {
        Pos { line: self.line, col: self.col }
    }

    fn mark(&self) -> (usize, u32) {
        (self.pos, self.col)
    }

    fn restore(&mut self, m: (usize, u32)) {
        self.pos = m.0;
        self.col = m.1;
    }

    fn advance_ascii(&mut self, n: usize) {
        self.pos += n;
        self.col += n as u32;
    }

    /// Skip spaces and tabs; return how many were skipped.
    fn ws(&mut self) -> usize {
        let n = self.rest().bytes().take_while(|&b| b == b' ' || b == b'\t').count();
        self.advance_ascii(n); // spaces and tabs are one byte and one char each
        n
    }

    fn at_end(&self) -> bool {
        self.rest().bytes().all(|b| b == b' ' || b == b'\t')
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// Read a word: up to whitespace, `(` or `|` or the end.
    fn word(&mut self) -> Word {
        let pos = self.here();
        let mut len = 0usize;
        let mut chars = 0u32;
        for c in self.rest().chars() {
            if is_ws(c) || c == '(' || c == '|' {
                break;
            }
            len += c.len_utf8();
            chars += 1;
        }
        let value = self.rest()[..len].to_string();
        self.pos += len;
        self.col += chars;
        Word { value, pos }
    }

    /// Read `( … )` with balanced parentheses inside.
    fn title(&mut self) -> Result<Word, String> {
        let pos = self.here();
        if self.peek() != Some('(') {
            return Err("expected (title)".into());
        }
        let mut depth = 0usize;
        let mut chars = 0u32;
        for (i, c) in self.rest().char_indices() {
            chars += 1;
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        let inner = &self.rest()[1..i];
                        let value = inner.trim().to_string();
                        self.pos += i + 1;
                        self.col += chars;
                        if value.is_empty() {
                            return Err("empty (title)".into());
                        }
                        return Ok(Word { value, pos });
                    }
                }
                _ => {}
            }
        }
        Err("unclosed (title)".into())
    }

    /// The rest of the line with trailing whitespace removed.
    fn rest_trimmed(&mut self) -> Word {
        let pos = self.here();
        let rest = self.rest();
        let value = rest.trim_end_matches(is_ws).to_string();
        self.col += rest.chars().count() as u32;
        self.pos = self.s.len();
        Word { value, pos }
    }
}

/// Head of a field line: `NAME TITLE type {many|required} [OPEN]`.
struct FieldHead {
    key: Word,
    title: Word,
    ty: TypeExpr,
    many: u32,
    required: u32,
    open: bool,
}

/// Head of a choice option line: `NAME TITLE [OPEN]`.
struct OptionHead {
    key: Word,
    title: Word,
    open: bool,
}

fn parse_field_head(line: &str, line_no: u32) -> Result<FieldHead, (Pos, String)> {
    let mut c = Cur::new(line, line_no);
    c.ws();
    let key = c.word();
    if !is_name(&key.value) {
        return Err((key.pos, format!("invalid field key `{}`", key.value)));
    }
    if c.ws() == 0 {
        return Err((c.here(), "expected a space before (title)".into()));
    }
    let title = c.title().map_err(|e| (c.here(), e))?;
    if c.ws() == 0 && !c.at_end() {
        return Err((c.here(), "expected a space after (title)".into()));
    }
    if c.at_end() {
        return Err((c.here(), format!("field `{}` needs a type", key.value)));
    }
    let tpos = c.here();
    let tw = c.word();
    let ty = match tw.value.as_str() {
        "text" => TypeExpr::Text,
        "number" => TypeExpr::Number,
        "date" => TypeExpr::Date,
        "choice" => TypeExpr::Choice,
        "group" => TypeExpr::Group,
        "ref" => {
            let mut targets = Vec::new();
            if c.ws() == 0 {
                return Err((c.here(), "expected an Entity after ref".into()));
            }
            loop {
                let t = c.word();
                if !is_qname(&t.value) {
                    return Err((t.pos, format!("invalid ref target `{}`", t.value)));
                }
                targets.push(t);
                let save = c.mark();
                c.ws();
                if c.peek() == Some('|') {
                    c.advance_ascii(1);
                    c.ws();
                    continue;
                }
                c.restore(save);
                break;
            }
            TypeExpr::Ref(targets)
        }
        "" => return Err((tpos, format!("field `{}` needs a type", key.value))),
        other => return Err((tpos, format!("unknown type `{other}`"))),
    };
    let mut many = 0;
    let mut required = 0;
    let mut open = false;
    loop {
        let n = c.ws();
        if c.at_end() {
            break;
        }
        if n == 0 {
            return Err((c.here(), "expected a space".into()));
        }
        if c.rest().trim_end_matches(is_ws) == "{" {
            open = true;
            break;
        }
        let m = c.word();
        match m.value.as_str() {
            "many" => many += 1,
            "required" => required += 1,
            "" => return Err((m.pos, "unexpected text after the field type".into())),
            other => return Err((m.pos, format!("unexpected `{other}` after the field type"))),
        }
    }
    Ok(FieldHead { key, title, ty, many, required, open })
}

fn parse_option_head(line: &str, line_no: u32) -> Result<OptionHead, (Pos, String)> {
    let mut c = Cur::new(line, line_no);
    c.ws();
    let key = c.word();
    if !is_name(&key.value) {
        return Err((key.pos, format!("invalid option key `{}`", key.value)));
    }
    if c.ws() == 0 {
        return Err((c.here(), "expected a space before (title)".into()));
    }
    let title = c.title().map_err(|e| (c.here(), e))?;
    let n = c.ws();
    if c.at_end() {
        return Ok(OptionHead { key, title, open: false });
    }
    if n > 0 && c.rest().trim_end_matches(is_ws) == "{" {
        return Ok(OptionHead { key, title, open: true });
    }
    Err((c.here(), "unexpected text after an option's (title)".into()))
}

/// Blocks that may hold fields or options.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ItemCtx {
    Entity,
    Group,
    Choice,
    Option,
}

impl ItemCtx {
    fn text_slots(self) -> &'static [&'static str] {
        match self {
            ItemCtx::Entity => &["summary", "identity", "invariant"],
            _ => &["description"],
        }
    }
}

struct Parser<'a> {
    lines: Vec<&'a str>,
    i: usize,
    file: String,
    warnings: Vec<Diagnostic>,
    removed: Vec<Removed>,
    /// Blocks open around the current line (input limit).
    depth: usize,
}

type R<T> = Result<T, Diagnostic>;

impl<'a> Parser<'a> {
    fn err<T>(&self, pos: Pos, msg: impl Into<String>) -> R<T> {
        Err(Diagnostic::error(codes::SYNTAX_ERROR, self.file.clone(), pos.line, Some(pos.col), msg.into()))
    }

    /// Skip blank and comment lines; return the index of the next item line.
    fn next_line(&mut self) -> Option<usize> {
        while self.i < self.lines.len() {
            let t = self.lines[self.i].trim_start_matches(is_ws);
            if t.trim_end_matches(is_ws).is_empty() || t.starts_with('#') {
                self.i += 1;
                continue;
            }
            return Some(self.i);
        }
        None
    }

    fn is_close(&self, i: usize) -> bool {
        self.lines[i].trim_matches(is_ws) == "}"
    }

    fn cur(&self, i: usize) -> Cur<'a> {
        let mut c = Cur::new(self.lines[i], i as u32 + 1);
        c.ws();
        c
    }

    /// Run `item` for each line of a block until its closing line; return the closing line number.
    fn block(&mut self, open: Pos, item: impl FnMut(&mut Self, usize) -> R<()>) -> R<u32> {
        if self.depth >= crate::limits::MAX_DEPTH {
            return self.err(open, format!("blocks are {}", crate::limits::too_deep()));
        }
        self.depth += 1;
        let end = self.block_items(open, item);
        self.depth -= 1;
        end
    }

    fn block_items(&mut self, open: Pos, mut item: impl FnMut(&mut Self, usize) -> R<()>) -> R<u32> {
        loop {
            let Some(i) = self.next_line() else {
                return self.err(open, "block is not closed: add a line with `}`");
            };
            if self.is_close(i) {
                self.i = i + 1;
                return Ok(i as u32 + 1);
            }
            self.i = i + 1;
            item(self, i)?;
        }
    }

    /// Expect `{` (after at least one space) and the end of the line.
    fn expect_open(&self, c: &mut Cur) -> R<()> {
        let n = c.ws();
        if n > 0 && c.rest().trim_end_matches(is_ws) == "{" {
            return Ok(());
        }
        self.err(c.here(), "expected ` {` at the end of the line")
    }

    /// `{` at the end of the line or nothing.
    fn optional_open(&self, c: &mut Cur) -> R<bool> {
        let n = c.ws();
        if c.at_end() {
            return Ok(false);
        }
        if n > 0 && c.rest().trim_end_matches(is_ws) == "{" {
            return Ok(true);
        }
        self.err(c.here(), "unexpected text at the end of the line")
    }

    fn name(&self, c: &mut Cur, what: &str) -> R<Word> {
        if c.ws() == 0 && c.pos > 0 {
            return self.err(c.here(), format!("expected a space before the {what}"));
        }
        let w = c.word();
        if w.value.is_empty() {
            return self.err(w.pos, format!("expected a {what}"));
        }
        if !is_name(&w.value) {
            return self.err(w.pos, format!("invalid {what} `{}`: use letters, digits, `_` and `-`", w.value));
        }
        Ok(w)
    }

    /// Skip a balanced `{ ... }` block of a removed v0.1 construct so layer 1 can report all removed
    /// constructs in one pass without cascading syntax errors.
    fn skip_block(&mut self, open: Pos) -> R<u32> {
        self.block(open, |p, j| {
            let mut c = p.cur(j);
            let kw = c.word();
            c.ws();
            let tail = c.rest().trim_end_matches(is_ws);
            if tail == "\"\"\"" {
                let start = p.i;
                let Some(end) = p.lines[start..].iter().position(|l| l.trim_matches(is_ws) == "\"\"\"").map(|k| start + k) else {
                    return p.err(Pos { line: j as u32 + 1, col: 1 }, "multi-line text is not closed: add a line with \"\"\"");
                };
                p.i = end + 1;
                return Ok(());
            }
            let text_or_leaf =
                matches!(kw.value.as_str(), "summary" | "rule" | "rationale" | "description" | "criteria" | "run" | "skill" | "use");
            if !text_or_leaf && (tail == "{" || tail.ends_with(" {") || tail.ends_with("\t{")) {
                p.skip_block(Pos { line: j as u32 + 1, col: 1 })?;
            }
            Ok(())
        })
    }

    fn record_removed(&mut self, kind: RemovedKind, pos: Pos, c: &mut Cur<'a>) -> R<()> {
        let opens = matches!(kind, RemovedKind::SharedPolicy | RemovedKind::TopUse) && c.rest().trim_end_matches(is_ws).ends_with('{');
        self.removed.push(Removed { kind, pos });
        if opens {
            self.skip_block(pos)?;
        }
        Ok(())
    }

    fn title(&self, c: &mut Cur) -> R<Word> {
        if c.ws() == 0 {
            return self.err(c.here(), "expected a space before (title)");
        }
        let at = c.here();
        c.title().or_else(|e| self.err(at, e))
    }

    /// `REST`: the rest of the line after at least one space.
    fn rest(&self, c: &mut Cur, what: &str) -> R<Word> {
        if c.ws() == 0 {
            return self.err(c.here(), format!("expected a space before the {what}"));
        }
        let w = c.rest_trimmed();
        if w.value.is_empty() {
            return self.err(w.pos, format!("expected a {what}"));
        }
        Ok(w)
    }

    /// `TEXT` after a slot keyword: the rest of the line, or a `"""` multi-line text.
    fn text(&mut self, c: &mut Cur, slot: &str, one_line: bool) -> R<Text> {
        if c.ws() == 0 {
            if c.at_end() {
                return self.err(c.here(), format!("`{slot}` needs text"));
            }
            return self.err(c.here(), format!("expected a space after `{slot}`"));
        }
        let w = c.rest_trimmed();
        if w.value.is_empty() {
            return self.err(w.pos, format!("`{slot}` needs text"));
        }
        if w.value == "\"\"\"" {
            if one_line {
                return self.err(w.pos, format!("this `{slot}` is one line: write it without \"\"\""));
            }
            return self.multiline(w.pos, slot);
        }
        if w.value.starts_with('"') || w.value.starts_with(':') {
            self.warnings.push(Diagnostic::warning(
                codes::TEXT_LEADING_QUOTE,
                self.file.clone(),
                w.pos.line,
                Some(w.pos.col),
                format!("`{slot}` text starts with `{}`: text needs no quotes or colons", &w.value[..1]),
            ));
        }
        Ok(Text { value: w.value, pos: w.pos, multiline: false, line_count: 1 })
    }

    fn multiline(&mut self, open: Pos, slot: &str) -> R<Text> {
        let start = self.i;
        let end = self.lines[start..].iter().position(|l| l.trim_matches(is_ws) == "\"\"\"").map(|k| start + k);
        let Some(end) = end else {
            return self.err(open, "multi-line text is not closed: add a line with \"\"\"");
        };
        let close = self.lines[end];
        let indent = &close[..close.len() - close.trim_start_matches(is_ws).len()];
        let mut out: Vec<&str> = Vec::new();
        for j in start..end {
            let l = self.lines[j];
            if l.trim_matches(is_ws).is_empty() {
                out.push("");
                continue;
            }
            match l.strip_prefix(indent) {
                Some(s) => out.push(s),
                None => {
                    return self.err(Pos { line: j as u32 + 1, col: 1 }, "multi-line text line is indented less than its closing \"\"\"");
                }
            }
        }
        self.i = end + 1;
        let value = out.join("\n");
        if value.trim().is_empty() {
            return self.err(open, format!("`{slot}` needs text"));
        }
        Ok(Text { value, pos: Pos { line: start as u32 + 1, col: 1 }, multiline: true, line_count: (end - start) as u32 })
    }

    // ---- file and model ----

    fn file(&mut self) -> R<File> {
        let Some(i) = self.next_line() else {
            return self.err(Pos { line: 1, col: 1 }, "the file is empty: start with a `model` block");
        };
        let mut c = self.cur(i);
        let kw = c.word();
        if kw.value != "model" {
            return self.err(kw.pos, "the file starts with a `model` block");
        }
        self.i = i + 1;
        let model = self.model_block(i, c)?;
        let mut items = Vec::new();
        while let Some(i) = self.next_line() {
            self.i = i + 1;
            let mut c = self.cur(i);
            if self.is_close(i) {
                return self.err(c.here(), "unexpected `}`");
            }
            let kw = c.word();
            match kw.value.as_str() {
                "entity" => items.push(TopItem::Entity(self.entity_block(i, c)?)),
                "service" => items.push(TopItem::Service(self.activity(i, c, "service")?)),
                "policy" => self.record_removed(RemovedKind::SharedPolicy, kw.pos, &mut c)?,
                "use" => self.record_removed(RemovedKind::TopUse, kw.pos, &mut c)?,
                "model" => return self.err(kw.pos, "only one `model` block is allowed"),
                other => {
                    return self.err(kw.pos, format!("unexpected `{other}` at the top level: expected entity or service"));
                }
            }
        }
        let removed = std::mem::take(&mut self.removed);
        Ok(File { model, items, removed })
    }

    fn model_block(&mut self, i: usize, mut c: Cur<'a>) -> R<ModelBlock> {
        let name = self.name(&mut c, "model name")?;
        let title = self.title(&mut c)?;
        self.expect_open(&mut c)?;
        let open = name.pos;
        let mut m = ModelBlock { name, title, summary: vec![], policies: vec![], lines: Lines { start: i as u32 + 1, end: 0 } };
        let end = self.block(open, |p, j| {
            let mut c = p.cur(j);
            let kw = c.word();
            match kw.value.as_str() {
                "summary" => {
                    let t = p.text(&mut c, "summary", true)?;
                    m.summary.push(t);
                }
                "upstream" => {
                    p.record_removed(RemovedKind::Upstream, kw.pos, &mut c)?;
                }
                "policy" => {
                    let pb = p.policy_block(j, c)?;
                    m.policies.push(pb);
                }
                other => {
                    return p.err(kw.pos, format!("unexpected `{other}` in a model block: expected summary or policy"));
                }
            }
            Ok(())
        })?;
        m.lines.end = end;
        Ok(m)
    }

    // ---- entity ----

    fn entity_block(&mut self, i: usize, mut c: Cur<'a>) -> R<EntityBlock> {
        let name = self.name(&mut c, "Entity name")?;
        let title = self.title(&mut c)?;
        self.expect_open(&mut c)?;
        let open = name.pos;
        let mut e = EntityBlock {
            name,
            title,
            summary: vec![],
            identity: vec![],
            repositories: vec![],
            fields: vec![],
            invariants: vec![],
            policies: vec![],
            specs: vec![],
            methods: vec![],
            entities: vec![],
            lines: Lines { start: i as u32 + 1, end: 0 },
        };
        let end = self.block(open, |p, j| {
            match p.classify(j, ItemCtx::Entity)? {
                Line::Field(h) => {
                    let f = p.field(j, h)?;
                    e.fields.push(f);
                }
                Line::Option(_) => unreachable_option(),
                Line::Keyword(kw, mut c) => match kw.value.as_str() {
                    "summary" => {
                        let t = p.text(&mut c, "summary", true)?;
                        e.summary.push(t);
                    }
                    "identity" => {
                        let t = p.text(&mut c, "identity", false)?;
                        e.identity.push(t);
                    }
                    "invariant" => {
                        let t = p.text(&mut c, "invariant", false)?;
                        e.invariants.push(t);
                    }
                    "repository" => {
                        let r = p.repository(j, c)?;
                        e.repositories.push(r);
                    }
                    "use" => {
                        p.record_removed(RemovedKind::EntityUse, kw.pos, &mut c)?;
                    }
                    "policy" => {
                        let pb = p.policy_block(j, c)?;
                        e.policies.push(pb);
                    }
                    "spec" => {
                        let s = p.spec_block(j, c)?;
                        e.specs.push(s);
                    }
                    "method" => {
                        let m = p.activity(j, c, "method")?;
                        e.methods.push(m);
                    }
                    "entity" => {
                        let ch = p.entity_block(j, c)?;
                        e.entities.push(ch);
                    }
                    other => {
                        return p.err(
                            kw.pos,
                            format!(
                                "unexpected `{other}` in an entity block: expected a field `<key> (<title>) <type>` or summary, identity, repository, invariant, policy, spec, method, entity"
                            ),
                        );
                    }
                },
            }
            Ok(())
        })?;
        e.lines.end = end;
        Ok(e)
    }

    /// Decide what an item line is in a block that may hold fields or options.
    fn classify(&self, j: usize, ctx: ItemCtx) -> R<Line<'a>> {
        let line = self.lines[j];
        let mut c = self.cur(j);
        let kw = c.word();
        let save = c.mark();
        c.ws();
        let paren = c.peek() == Some('(');
        c.restore(save);
        let line_no = j as u32 + 1;
        if ctx.text_slots().contains(&kw.value.as_str()) {
            if paren {
                if ctx == ItemCtx::Choice {
                    if let Ok(h) = parse_option_head(line, line_no) {
                        return Ok(Line::Option(h));
                    }
                } else if let Ok(h) = parse_field_head(line, line_no) {
                    return Ok(Line::Field(h));
                }
            }
            return Ok(Line::Keyword(kw, c));
        }
        if paren {
            if ctx == ItemCtx::Choice {
                return match parse_option_head(line, line_no) {
                    Ok(h) => Ok(Line::Option(h)),
                    Err(_) if parse_field_head(line, line_no).is_ok() => {
                        self.err(kw.pos, "a choice block holds options `<key> (<title>)`: put sub-fields inside an option block")
                    }
                    Err((pos, msg)) => self.err(pos, msg),
                };
            }
            return match parse_field_head(line, line_no) {
                Ok(h) => Ok(Line::Field(h)),
                Err((pos, msg)) => self.err(pos, msg),
            };
        }
        if ctx == ItemCtx::Entity {
            return Ok(Line::Keyword(kw, c));
        }
        let expected = match ctx {
            ItemCtx::Choice => "options `<key> (<title>)` and description",
            _ => "fields `<key> (<title>) <type>` and description",
        };
        self.err(kw.pos, format!("unexpected `{}` here: this block holds {expected}", kw.value))
    }

    fn field(&mut self, j: usize, h: FieldHead) -> R<Field> {
        let l = j as u32 + 1;
        let mut f = Field {
            key: h.key,
            title: h.title,
            ty: h.ty,
            many: h.many,
            required: h.required,
            has_block: h.open,
            descriptions: vec![],
            fields: vec![],
            options: vec![],
            lines: Lines { start: l, end: l },
        };
        if !h.open {
            return Ok(f);
        }
        let open = f.key.pos;
        let ctx = match f.ty {
            TypeExpr::Group => Some(ItemCtx::Group),
            TypeExpr::Choice => Some(ItemCtx::Choice),
            _ => None,
        };
        let end = self.block(open, |p, k| {
            let Some(ctx) = ctx else {
                let mut c = p.cur(k);
                let kw = c.word();
                if kw.value == "description" {
                    let t = p.text(&mut c, "description", false)?;
                    f.descriptions.push(t);
                    return Ok(());
                }
                return p.err(kw.pos, format!("unexpected `{}` here: a {} field block holds only description", kw.value, f.ty.kind()));
            };
            match p.classify(k, ctx)? {
                Line::Field(h) => {
                    let sub = p.field(k, h)?;
                    f.fields.push(sub);
                }
                Line::Option(h) => {
                    let o = p.option(k, h)?;
                    f.options.push(o);
                }
                Line::Keyword(kw, mut c) => {
                    // classify only returns keywords that are text slots here
                    let t = p.text(&mut c, &kw.value, false)?;
                    f.descriptions.push(t);
                }
            }
            Ok(())
        })?;
        f.lines.end = end;
        Ok(f)
    }

    fn option(&mut self, j: usize, h: OptionHead) -> R<ChoiceOption> {
        let l = j as u32 + 1;
        let mut o = ChoiceOption { key: h.key, title: h.title, descriptions: vec![], fields: vec![], lines: Lines { start: l, end: l } };
        if !h.open {
            return Ok(o);
        }
        let open = o.key.pos;
        let end = self.block(open, |p, k| {
            match p.classify(k, ItemCtx::Option)? {
                Line::Field(h) => {
                    let sub = p.field(k, h)?;
                    o.fields.push(sub);
                }
                Line::Option(_) => unreachable_option(),
                Line::Keyword(kw, mut c) => {
                    let t = p.text(&mut c, &kw.value, false)?;
                    o.descriptions.push(t);
                }
            }
            Ok(())
        })?;
        o.lines.end = end;
        Ok(o)
    }

    // ---- policy, spec, method, service ----

    fn policy_block(&mut self, i: usize, mut c: Cur<'a>) -> R<PolicyBlock> {
        let name = self.name(&mut c, "Policy name")?;
        let title = self.title(&mut c)?;
        self.expect_open(&mut c)?;
        let open = name.pos;
        let mut pb =
            PolicyBlock { name, title, summary: vec![], rule: vec![], rationale: vec![], lines: Lines { start: i as u32 + 1, end: 0 } };
        let end = self.block(open, |p, j| {
            let mut c = p.cur(j);
            let kw = c.word();
            match kw.value.as_str() {
                "summary" => {
                    let t = p.text(&mut c, "summary", true)?;
                    pb.summary.push(t);
                }
                "rule" => {
                    let t = p.text(&mut c, "rule", false)?;
                    pb.rule.push(t);
                }
                "rationale" => {
                    let t = p.text(&mut c, "rationale", false)?;
                    pb.rationale.push(t);
                }
                other => {
                    return p.err(kw.pos, format!("unexpected `{other}` in a policy block: expected summary, rule or rationale"));
                }
            }
            Ok(())
        })?;
        pb.lines.end = end;
        Ok(pb)
    }

    fn spec_block(&mut self, i: usize, mut c: Cur<'a>) -> R<SpecBlock> {
        let name = self.name(&mut c, "Specification name")?;
        let title = self.title(&mut c)?;
        self.expect_open(&mut c)?;
        let open = name.pos;
        let mut s = SpecBlock { name, title, criteria: vec![], wheres: vec![], lines: Lines { start: i as u32 + 1, end: 0 } };
        let end = self.block(open, |p, j| {
            let mut c = p.cur(j);
            let kw = c.word();
            match kw.value.as_str() {
                "criteria" => {
                    let t = p.text(&mut c, "criteria", false)?;
                    s.criteria.push(t);
                }
                "where" => {
                    p.expect_open(&mut c)?;
                    let w = p.where_block(j, kw.pos)?;
                    s.wheres.push(w);
                }
                other => {
                    return p.err(kw.pos, format!("unexpected `{other}` in a spec block: expected criteria or where"));
                }
            }
            Ok(())
        })?;
        s.lines.end = end;
        Ok(s)
    }

    fn where_block(&mut self, i: usize, open: Pos) -> R<WhereBlock> {
        let mut w = WhereBlock { conditions: vec![], lines: Lines { start: i as u32 + 1, end: 0 } };
        let end = self.block(open, |p, j| {
            let cond = parse_condition(p.lines[j], j as u32 + 1).or_else(|(pos, msg)| p.err(pos, msg))?;
            w.conditions.push(cond);
            Ok(())
        })?;
        w.lines.end = end;
        Ok(w)
    }

    fn activity(&mut self, i: usize, mut c: Cur<'a>, kind: &str) -> R<Activity> {
        let label = match kind {
            "op" => "op name",
            "method" => "method name",
            "service" => "Service name",
            _ => "name",
        };
        let name = self.name(&mut c, label)?;
        let title = self.title(&mut c)?;
        self.expect_open(&mut c)?;
        let open = name.pos;
        let mut a =
            Activity { name, title, runs: vec![], skills: vec![], descriptions: vec![], lines: Lines { start: i as u32 + 1, end: 0 } };
        let end = self.block(open, |p, j| {
            let mut c = p.cur(j);
            let kw = c.word();
            match kw.value.as_str() {
                "description" => {
                    let t = p.text(&mut c, "description", false)?;
                    if t.line_count > 10 {
                        p.warnings.push(Diagnostic::warning(
                            codes::ACTIVITY_DESCRIPTION_LONG,
                            p.file.clone(),
                            kw.pos.line,
                            Some(kw.pos.col),
                            format!("{kind} description is {} lines: move it into a Skill package", t.line_count),
                        ));
                    }
                    a.descriptions.push(t);
                }
                "run" => {
                    let cmd = p.rest(&mut c, "command")?;
                    a.runs.push(cmd);
                }
                "skill" => {
                    let path = p.rest(&mut c, "Skill path")?;
                    a.skills.push(path);
                }
                other => {
                    let article = if kind == "op" { "an" } else { "a" };
                    return p.err(kw.pos, format!("unexpected `{other}` in {article} {kind} block: expected description, run or skill"));
                }
            }
            Ok(())
        })?;
        a.lines.end = end;
        Ok(a)
    }

    // ---- repository ----

    fn repository(&mut self, i: usize, mut c: Cur<'a>) -> R<Repository> {
        if c.ws() == 0 {
            return self.err(c.here(), "expected a medium: yaml, markdown, jsonl or external");
        }
        let mw = c.word();
        let medium = match mw.value.as_str() {
            "yaml" => Medium::Yaml,
            "markdown" => Medium::Markdown,
            "jsonl" => Medium::Jsonl,
            "external" => Medium::External,
            other => {
                return self.err(mw.pos, format!("unknown medium `{other}`: expected yaml, markdown, jsonl or external"));
            }
        };
        let open = self.optional_open(&mut c)?;
        let l = i as u32 + 1;
        let mut r = Repository {
            medium,
            medium_pos: mw.pos,
            paths: vec![],
            bodies: vec![],
            ids: vec![],
            ops: vec![],
            lines: Lines { start: l, end: l },
        };
        if !open {
            return Ok(r);
        }
        let end = self.block(mw.pos, |p, j| {
            let mut c = p.cur(j);
            let kw = c.word();
            let allowed: &[&str] = match medium {
                Medium::Yaml | Medium::Jsonl => &["path", "op"],
                Medium::Markdown => &["path", "body", "op"],
                Medium::External => &["id", "op"],
            };
            if !allowed.contains(&kw.value.as_str()) {
                return p.err(
                    kw.pos,
                    format!("unexpected `{}` in a `repository {}` block: expected {}", kw.value, medium.as_str(), allowed.join(" or ")),
                );
            }
            match kw.value.as_str() {
                "path" => {
                    let w = p.rest(&mut c, "path")?;
                    r.paths.push(w);
                }
                "body" => {
                    let mut names = Vec::new();
                    loop {
                        if c.at_end() {
                            break;
                        }
                        let n = p.name(&mut c, "field key")?;
                        names.push(n);
                    }
                    if names.is_empty() {
                        return p.err(c.here(), "`body` needs one or more field keys");
                    }
                    r.bodies.push(names);
                }
                "id" => {
                    let t = p.text(&mut c, "id", false)?;
                    r.ids.push(t);
                }
                _ => {
                    let op = p.activity(j, c, "op")?;
                    r.ops.push(op);
                }
            }
            Ok(())
        })?;
        r.lines.end = end;
        Ok(r)
    }
}

enum Line<'a> {
    Field(FieldHead),
    Option(OptionHead),
    Keyword(Word, Cur<'a>),
}

fn unreachable_option() {
    // `classify` returns options only for choice blocks.
}

/// `PATH op VALUE` or `PATH exists|absent`.
pub fn parse_condition(line: &str, line_no: u32) -> Result<Condition, (Pos, String)> {
    let mut c = Cur::new(line, line_no);
    c.ws();
    let pos = c.here();
    let path = c.word();
    if !is_path(&path.value) {
        if let Some(i) = path.value.find(['=', '!', '<', '>'])
            && is_path(&path.value[..i])
        {
            return Err((
                path.pos,
                format!("invalid field path `{}`: put spaces around the operator (e.g. `{} = value`)", path.value, &path.value[..i]),
            ));
        }
        return Err((path.pos, format!("invalid field path `{}`", path.value)));
    }
    if c.ws() == 0 {
        return Err((c.here(), "expected a space and an operator after the field path".into()));
    }
    let opw = c.word();
    let op = match opw.value.as_str() {
        "=" => CmpOp::Eq,
        "!=" => CmpOp::Ne,
        ">" => CmpOp::Gt,
        ">=" => CmpOp::Ge,
        "<" => CmpOp::Lt,
        "<=" => CmpOp::Le,
        "exists" => CmpOp::Exists,
        "absent" => CmpOp::Absent,
        other => {
            return Err((opw.pos, format!("unknown operator `{other}`: use = != > >= < <= exists absent, with spaces around")));
        }
    };
    if matches!(op, CmpOp::Exists | CmpOp::Absent) {
        if !c.at_end() {
            return Err((c.here(), format!("`{}` takes no value", op.as_str())));
        }
        return Ok(Condition { path, op, value: None, pos });
    }
    if c.ws() == 0 {
        return Err((c.here(), "expected a space after the operator".into()));
    }
    let v = c.rest_trimmed();
    if v.value.is_empty() {
        return Err((v.pos, "expected a value after the operator".into()));
    }
    Ok(Condition { path, op, value: Some(v.value), pos })
}

#[cfg(test)]
mod tests;
