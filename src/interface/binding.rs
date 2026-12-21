//! Validation has no dependency on a renderer, a file format or live values.
use super::{Control, Definition, Node, Slot};
use std::collections::{BTreeMap, BTreeSet};

/// A name's meaning, independent of its current value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Status and optional banner.
    Status,
    /// Ordered occurrences, including an empty list.
    Entries,
    /// A host-owned editable buffer.
    Editor,
    /// Readiness or visibility.
    Flag,
    /// Custom host control.
    Host,
}

/// Host-declared source names and types.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Bindings(BTreeMap<String, Source>);

impl<const N: usize> From<[(&str, Source); N]> for Bindings {
    fn from(entries: [(&str, Source); N]) -> Self {
        Self(entries.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }
}

impl Bindings {
    /// Declare a source, returning the former declaration if it existed.
    pub fn insert(&mut self, name: impl Into<String>, kind: Source) -> Option<Source> {
        self.0.insert(name.into(), kind)
    }

    pub(super) fn check(
        &self,
        name: &str,
        expected: Source,
        path: &str,
        field: &str,
    ) -> Result<(), Invalid> {
        let problem = match self.0.get(name) {
            Some(kind) if *kind == expected && !name.trim().is_empty() => return Ok(()),
            Some(_) if name.trim().is_empty() => "empty binding name".to_owned(),
            Some(kind) => format!("{name:?} has type {kind:?}, expected {expected:?}"),
            None => format!("missing {expected:?} binding {name:?}"),
        };
        Err(Invalid::new(path, field, problem))
    }
}

/// A path into the supplied definition and the violated constraint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid {
    /// Example path: `root.children[2].source`.
    pub path: String,
    /// Explanation for the application author.
    pub reason: String,
}

impl Invalid {
    fn new(path: &str, field: &str, reason: impl Into<String>) -> Self {
        Self {
            path: format!("{path}.{field}"),
            reason: reason.into(),
        }
    }
}

impl std::fmt::Display for Invalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path, self.reason)
    }
}
impl std::error::Error for Invalid {}

/// An immutable definition whose structure and bindings passed validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound(Definition);

impl Definition {
    /// Validate before instantiating any component.
    ///
    /// # Errors
    /// Returns the first structural or binding error in declaration order.
    pub fn bind(self, bindings: &Bindings) -> Result<Bound, Invalid> {
        if self.version != 1 {
            return Err(Invalid {
                path: "version".into(),
                reason: format!("unsupported version {}", self.version),
            });
        }
        if self.root.slot.is_some() {
            return Err(Invalid::new("root", "slot", "the root has no parent slot"));
        }
        validate(&self.root, "root", bindings, &mut BTreeSet::new())?;
        Ok(Bound(self))
    }
}

impl Bound {
    /// Inspect or clone the validated description.
    #[must_use]
    pub fn definition(&self) -> &Definition {
        &self.0
    }

    /// Walk the tree in declaration order, starting with its root.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        let mut pending = vec![&self.0.root];
        std::iter::from_fn(move || {
            let next = pending.pop()?;
            pending.extend(next.children().iter().rev());
            Some(next)
        })
    }

    /// Look up an instance independently of source, placement and display name.
    #[must_use]
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes().find(|n| n.id == id)
    }

    /// Swap the whole layout only after the candidate passes validation.
    ///
    /// # Errors
    /// On any validation failure the current definition remains intact.
    pub fn replace(&mut self, next: Definition, bindings: &Bindings) -> Result<(), Invalid> {
        *self = next.bind(bindings)?;
        Ok(())
    }
}

fn validate<'a>(
    node: &'a Node,
    path: &str,
    bindings: &Bindings,
    ids: &mut BTreeSet<&'a str>,
) -> Result<(), Invalid> {
    if node.id.trim().is_empty() {
        return Err(Invalid::new(path, "id", "empty instance ID"));
    }
    if !ids.insert(&node.id) {
        return Err(Invalid::new(
            path,
            "id",
            format!("duplicate ID {:?}", node.id),
        ));
    }
    if let Some(name) = &node.visible {
        bindings.check(name, Source::Flag, path, "visible")?;
    }
    if let Some(spec) = node.dialog.as_deref() {
        if spec.placement == super::dialog::Placement::Parent
            && matches!(node.control, Control::Frame(_))
        {
            return Err(Invalid::new(
                path,
                "dialog.placement",
                "use a visible leaf or the screen",
            ));
        }
        spec.validate(bindings, path)?;
    }
    let check = |name: &str, expected| bindings.check(name, expected, path, "source");
    match &node.control {
        Control::Frame(children) => {
            let mut slots = BTreeSet::new();
            for (i, child) in children.iter().enumerate() {
                let child_path = format!("{path}.children[{i}]");
                let slot = child
                    .slot
                    .ok_or_else(|| Invalid::new(&child_path, "slot", "missing frame slot"))?;
                if !slots.insert(slot) {
                    return Err(Invalid::new(
                        &child_path,
                        "slot",
                        format!("{slot:?} is already occupied"),
                    ));
                }
                match (&child.control, slot) {
                    (Control::Host { .. }, _)
                    | (Control::Status { .. }, Slot::Header)
                    | (Control::Input { .. }, Slot::Footer)
                    | (_, Slot::Body | Slot::AboveInput) => {}
                    (_, Slot::Header) => {
                        return Err(Invalid::new(
                            &child_path,
                            "slot",
                            "header requires status or host",
                        ))
                    }
                    (_, Slot::Footer) => {
                        return Err(Invalid::new(
                            &child_path,
                            "slot",
                            "footer requires input or host",
                        ))
                    }
                }
                validate(child, &child_path, bindings, ids)?;
            }
            Ok(())
        }
        Control::Status { source, .. } => check(source, Source::Status),
        Control::Host { source } => check(source, Source::Host),
        Control::Accordion { source, policy } => {
            if !(1..=100).contains(&policy.window_percent) {
                return Err(Invalid::new(path, "window_percent", "expected 1..=100"));
            }
            check(source, Source::Entries)
        }
        Control::Input {
            source,
            enabled,
            max_rows,
        } => {
            if *max_rows == 0 {
                return Err(Invalid::new(path, "max_rows", "expected a positive height"));
            }
            if let Some(name) = enabled {
                bindings.check(name, Source::Flag, path, "enabled")?;
            }
            check(source, Source::Editor)
        }
    }
}
