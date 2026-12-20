//! Catalog-only authoring experiment (#70). A reader never calls this.
//! Reuse the versioned YAML grammar, including duplicate-key rejection,
//! and retain a source line for every generated line.
mod fences;
mod flow;

use super::{layouts, read, Definition, Format};
use fences::Block;
use newtui::interface::{documents::Error, Bound};
use std::collections::BTreeSet;

#[derive(Default)]
struct Source {
    yaml: String,
    lines: Vec<usize>,
}

impl Source {
    fn add(&mut self, line: usize, text: &str) {
        self.yaml.push_str(text);
        self.yaml.push('\n');
        self.lines.push(line);
    }

    fn document(block: &Block) -> Self {
        let mut doc = Self::default();
        for (i, text) in block.text.lines().enumerate() {
            doc.add(block.line + i + 1, text);
        }
        doc
    }

    fn frame(root: &str, line: usize) -> Self {
        let mut doc = Self::default();
        for row in [
            "version: 1",
            "root:",
            &format!("  id: {root}"),
            "  kind: frame",
            "  children:",
        ] {
            doc.add(line, row);
        }
        doc
    }

    fn component(&mut self, block: &Block, part: bool) -> Result<(), String> {
        if block.text.trim().is_empty() {
            return Err(format!("line {} empty component declaration", block.line));
        }
        for (i, text) in block.text.lines().enumerate() {
            let indent = match (part, i) {
                (true, 0) => "    - ",
                (true, _) => "      ",
                (false, _) => "    ",
            };
            self.add(block.line + i + 1, &format!("{indent}{text}"));
        }
        Ok(())
    }

    fn line(&self, path: &str, duplicate: Option<&str>) -> usize {
        let mut rows = self.yaml.lines().enumerate().peekable();
        if let Some((_, rest)) = path.split_once("children[") {
            let index = rest
                .split(']')
                .next()
                .and_then(|i| i.parse::<usize>().ok())
                .unwrap_or(0);
            let mut count = 0;
            while let Some(&(_, s)) = rows.peek() {
                if s.trim_start().starts_with("- ") {
                    if index == count {
                        break;
                    }
                    count += 1;
                }
                rows.next();
            }
        }
        let start = rows.peek().map_or(0, |(i, _)| *i);
        let key = format!(
            "{}:",
            duplicate.unwrap_or_else(|| path.rsplit('.').next().unwrap_or_default())
        );
        let i = rows
            .take_while(|(i, s)| *i == start || !s.trim_start().starts_with("- "))
            .filter(|(_, s)| s.contains(&key))
            .nth(usize::from(duplicate.is_some()))
            .map_or(start, |(i, _)| i);
        self.lines.get(i).copied().unwrap_or(1)
    }

    fn bind(&self) -> Result<Bound, String> {
        read(&self.yaml, Format::Yaml, &layouts::bindings()).map_err(|e| match e {
            Error::Invalid(invalid) => format!("line {} {invalid}", self.line(&invalid.path, None)),
            Error::Syntax {
                path,
                message,
                location,
            } => {
                // Serde points duplicate fields at the start of the mapping.
                // In a multiline declaration point at the second key.
                let duplicate = message
                    .split_once("duplicate field `")
                    .and_then(|(_, s)| s.split_once('`'))
                    .map(|(name, _)| name);
                let line = match (duplicate, location) {
                    (None, Some((n, _))) => self
                        .lines
                        .get(n.saturating_sub(1))
                        .or(self.lines.last())
                        .copied()
                        .unwrap_or(1),
                    _ => self.line(&path, duplicate),
                };
                let reason = message
                    .rsplit_once(" at line ")
                    .map_or(message.as_str(), |(s, _)| s);
                let reason = reason.strip_prefix(&format!("{path}: ")).unwrap_or(reason);
                format!("line {line} {path} {reason}")
            }
        })
    }
}

impl Definition {
    /// Load explicitly marked top-level blocks. Ordinary examples, quotes,
    /// nested fences and unmarked diagrams remain content.
    pub fn runbook(source: &str) -> Result<Self, String> {
        let blocks = fences::blocks(source)?;
        let mut parts = BTreeSet::new();
        let mut graph = None;
        let mut document = None;
        let mut frame = None;
        for block in &blocks {
            let line = block.line;
            let info: Vec<_> = block.info.split_whitespace().collect();
            let conflict = || format!("line {line} expected one layout authoring form");
            match info.as_slice() {
                ["newtui"] => {
                    if document.is_some() || graph.is_some() {
                        return Err(conflict());
                    }
                    document = Some(Source::document(block));
                }
                ["mermaid"] => {
                    if graph.replace(block).is_some() {
                        return Err(conflict());
                    }
                }
                [kind @ ("newtui-map" | "newtui-part"), root] if flow::identifier(root) => {
                    let part = *kind == "newtui-part";
                    if document.is_some() && (!part || parts.is_empty() || frame != Some(*root)) {
                        return Err(conflict());
                    }
                    if part {
                        let heading = block
                            .heading
                            .ok_or_else(|| format!("line {line} expected a level-two heading"))?;
                        if !parts.insert(heading) {
                            return Err(format!("line {line} use one component per heading"));
                        }
                    }
                    frame = Some(*root);
                    document
                        .get_or_insert_with(|| Source::frame(root, line))
                        .component(block, part)?;
                }
                _ => {
                    return Err(format!(
                        "line {line} unsupported layout marker {}",
                        block.info
                    ))
                }
            }
        }
        let first = blocks.first().map_or(1, |b| b.line);
        let document =
            document.ok_or_else(|| format!("line {first} no marked layout declarations"))?;
        let mapped = frame.is_some() && parts.is_empty();
        if mapped != graph.is_some() {
            return Err(format!(
                "line {first} pair one marked Mermaid diagram with one newtui-map"
            ));
        }
        let mut bound = document.bind()?;
        if let Some(diagram) = graph {
            flow::apply(&mut bound, diagram)?;
        }
        Self::accept(bound).map_err(|e| format!("line {first} {e}"))
    }

    pub fn read_runbook(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path} {e}"))?;
        Self::runbook(&text).map_err(|e| format!("{path} {e}"))
    }
}
