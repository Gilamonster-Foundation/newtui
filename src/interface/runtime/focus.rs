use super::{Address, Control, Node, Runtime};
use crate::components::accordion::Command;

impl Runtime {
    /// The instance that receives keyboard input, including when it owns a
    /// nested table. Use [`focus_path`](Self::focus_path) to address the table.
    #[must_use]
    pub fn focused(&self) -> Option<&str> {
        self.trail.last().map(String::as_str)
    }

    /// The route through enclosing frames, ending at the current recipient.
    #[must_use]
    pub fn focus_path(&self) -> Vec<Address> {
        let mut path = Vec::new();
        if let Some(id) = self.focused() {
            visit(&self.layout.definition().root, id, &mut path);
            if let Some(child) = self.lists.get(id).and_then(super::Accordion::focused_child) {
                path.push(Address::node(id).occurrence(child));
            }
        }
        path
    }

    fn available(&self, id: &str) -> bool {
        self.region(id).is_some()
            && self.layout.node(id).is_some_and(|n| {
                matches!(
                    n.control,
                    Control::Input { .. } | Control::Accordion { .. } | Control::Host { .. }
                )
            })
    }

    pub(super) fn repair_focus(&mut self) {
        let prev = std::mem::take(&mut self.trail);
        self.trail = prev.into_iter().filter(|id| self.available(id)).collect();
        if self.trail.is_empty() {
            if self.available(&self.fallback) {
                self.trail.push(self.fallback.clone());
            } else if let Some(node) = self.layout.nodes().find(|node| self.available(&node.id)) {
                self.trail.push(node.id.clone());
            }
        }
    }

    /// Enter a visible control, remembering the current recipient for Escape.
    /// Re-entering an ancestor unwinds to it, keeping the path bounded.
    pub fn enter(&mut self, id: &str) -> bool {
        self.move_to(id, true)
    }

    /// Visit a sibling with the same return destination.
    pub fn visit(&mut self, id: &str) -> bool {
        self.move_to(id, false)
    }

    fn move_to(&mut self, id: &str, remember: bool) -> bool {
        if !self.available(id) {
            return false;
        }
        if let Some(index) = self.trail.iter().position(|current| current == id) {
            self.trail.truncate(index + 1);
        } else {
            if !remember && self.trail.len() > 1 {
                self.trail.pop();
            }
            self.trail.push(id.into());
        }
        true
    }

    /// Leave one child or one region. A false result returns control to the host.
    pub fn back(&mut self) -> bool {
        if let Some(list) = self.trail.last().and_then(|id| self.lists.get_mut(id)) {
            if list.focused_child().is_some() {
                list.command(Command::Back);
                return true;
            }
        }
        if self.trail.len() > 1 {
            self.trail.pop();
            true
        } else if self.focused() != Some(&self.fallback) && self.available(&self.fallback) {
            self.trail = vec![self.fallback.clone()];
            true
        } else {
            false
        }
    }
}

fn visit(node: &Node, id: &str, path: &mut Vec<Address>) -> bool {
    path.push(node.address());
    if node.id == id || node.children().iter().any(|n| visit(n, id, path)) {
        return true;
    }
    path.pop();
    false
}
