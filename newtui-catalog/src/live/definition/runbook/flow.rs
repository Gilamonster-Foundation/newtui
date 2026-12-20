//! A deliberately small containment language. No renderer coordinates,
//! commands or callbacks are accepted. Diagram labels are for readers.
use super::{layouts, Block};
use newtui::interface::{Bound, Control};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn identifier(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

fn endpoint(text: &str) -> Option<&str> {
    let text = text.trim();
    let name = if let Some((id, label)) = text.split_once("[\"") {
        let label = label.strip_suffix("\"]")?;
        if label.is_empty()
            || !label
                .chars()
                .all(|c| c.is_alphanumeric() || " -_".contains(c))
        {
            return None;
        }
        id
    } else {
        text
    };
    identifier(name).then_some(name)
}

/// Only the fixture frame may own controls. Validate the complete parent
/// relation first, so a bad edge points to its source in the diagram.
pub(super) fn apply(bound: &mut Bound, block: &Block) -> Result<(), String> {
    let mut lines = block.text.lines().enumerate().skip(1);
    if lines.next().map(|(_, s)| s.trim()) != Some("flowchart TB") {
        return Err(format!("line {} expected flowchart TB", block.line + 2));
    }
    let root = &bound.definition().root;
    let mut parents = BTreeMap::new();
    let mut order = Vec::new();
    for (index, source) in lines {
        if source.trim().is_empty() {
            continue;
        }
        let line = block.line + index + 1;
        let invalid = || format!("line {line} expected exactly one parent --> child edge");
        let (from, to) = source.split_once("-->").ok_or_else(invalid)?;
        let parent = endpoint(from).ok_or_else(invalid)?;
        let child = endpoint(to).ok_or_else(invalid)?;
        for id in [parent, child] {
            if bound.node(id).is_none() {
                return Err(format!("line {line} undeclared component {id}"));
            }
        }
        if let Some((old, _)) = parents.insert(child, (parent, line)) {
            let reason = if old == parent {
                "ambiguous order for"
            } else {
                "multiple parents for"
            };
            return Err(format!("line {line} {reason} {child}"));
        }
        let mut seen = BTreeSet::new();
        let mut cursor = child;
        while let Some(&(next, _)) = parents.get(cursor) {
            if !seen.insert(cursor) {
                return Err(format!("line {line} cycle through {cursor}"));
            }
            cursor = next;
        }
        order.push(child);
    }
    for (&child, &(parent, line)) in &parents {
        if parent != root.id || child == root.id {
            return Err(format!(
                "line {line} only frame {} may contain controls",
                root.id
            ));
        }
    }
    for node in root.children() {
        if !parents.contains_key(node.id.as_str()) {
            return Err(format!(
                "line {} missing edge for {}",
                block.line + 2,
                node.id
            ));
        }
    }
    let mut ordered = bound.definition().clone();
    if let Control::Frame(children) = &mut ordered.root.control {
        children.sort_by_key(|n| order.iter().position(|&id| id == n.id));
    }
    bound
        .replace(ordered, &layouts::bindings())
        .map_err(|e| format!("line {} {e}", block.line))
}
