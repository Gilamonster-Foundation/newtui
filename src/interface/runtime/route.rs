//! Each input has one receiver. The host decides what an edit or submit does.
use super::{Accordion, Address, Control, Runtime};
use crate::{
    components::accordion::{Action, Command},
    Key, Keymap,
};

/// Result of one keyboard or pointer event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intent {
    /// Targeted instance and, when applicable, its local occurrence.
    /// Absent when nothing is focused or the click missed.
    pub target: Option<Address>,
    /// One immediate outcome.
    pub effect: Effect,
}

/// No variant performs a host effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// No local binding. The event has not gone to another control.
    Unhandled,
    /// The input is disabled. Do not queue the key.
    Blocked,
    /// Return from one level of inspection.
    Returned,
    /// Escape at the outermost destination.
    Leave,
    /// A key for the enabled editor.
    Edit(Key),
    /// Request submission. Acceptance and clearing belong to the host.
    Submit,
    /// A local list transition.
    List(Action),
    /// Route to the interactive body named by the target.
    Child(Key),
    /// Route to a host control.
    Host(Key),
    /// A click in a host control or enabled editor.
    Pointer {
        /// Column relative to the region.
        column: u16,
        /// Source row.
        row: usize,
    },
}

impl Intent {
    fn unhandled() -> Self {
        Self {
            target: None,
            effect: Effect::Unhandled,
        }
    }

    fn list(node: &str, id: Option<&str>, action: Action) -> Self {
        let target = Some(Address {
            node: node.into(),
            occurrence: id.map(str::to_owned),
        });
        let effect = match action {
            Action::Ignored => Effect::Unhandled,
            Action::Child { key, .. } => Effect::Child(key),
            _ => Effect::List(action),
        };
        Self { target, effect }
    }
}

impl Runtime {
    /// Route a key after the host has handled its own shortcuts and modals.
    pub fn dispatch(&mut self, key: Key) -> Intent {
        self.list_input(|list| list.dispatch(key))
            .unwrap_or_else(|| self.other_input(key))
    }

    /// Route a key with custom list controls. Other regions, especially
    /// text inputs, keep their own keyboard handling.
    pub fn dispatch_with(&mut self, key: Key, keys: &Keymap<Key, Command>) -> Intent {
        self.list_input(|list| list.dispatch_with(key, keys))
            .unwrap_or_else(|| self.other_input(key))
    }

    /// Send a logical command only if an accordion has focus.
    pub fn list_command(&mut self, command: Command) -> Intent {
        self.list_input(|list| list.command(command))
            .unwrap_or_else(Intent::unhandled)
    }

    fn list_input(&mut self, apply: impl FnOnce(&mut Accordion) -> Action) -> Option<Intent> {
        let id = self.trail.last()?;
        let list = self.lists.get_mut(id)?;
        let child = list.focused_child().map(str::to_owned);
        let action = apply(list);
        let intent = match action {
            Action::Returned => Intent {
                target: Some(Address {
                    node: id.clone(),
                    occurrence: child,
                }),
                effect: Effect::Returned,
            },
            Action::Leave => Intent {
                target: Some(Address::node(id)),
                effect: if self.back() {
                    Effect::Returned
                } else {
                    Effect::Leave
                },
            },
            _ => Intent::list(id, list.selected_id(), action),
        };
        self.arrange();
        Some(intent)
    }

    fn other_input(&mut self, key: Key) -> Intent {
        let target = self.focus_path().pop();
        if key == Key::Esc {
            return Intent {
                target,
                effect: if self.back() {
                    Effect::Returned
                } else {
                    Effect::Leave
                },
            };
        }
        let Some(id) = self.trail.last() else {
            return Intent::unhandled();
        };
        let effect = match self.layout.node(id).map(|n| &n.control) {
            Some(Control::Input { .. }) if !self.region(id).is_some_and(|p| p.enabled) => {
                Effect::Blocked
            }
            Some(Control::Input { .. }) if key == Key::Enter => Effect::Submit,
            Some(Control::Input { .. }) => Effect::Edit(key),
            Some(Control::Host { .. }) => Effect::Host(key),
            _ => Effect::Unhandled,
        };
        Intent { target, effect }
    }

    /// Hit-test the current assignments. Padding, ordinary body text and
    /// non-interactive status rows neither move focus nor toggle a header.
    pub fn click(&mut self, x: u16, y: u16) -> Intent {
        let Some((place, row)) = self
            .placements
            .iter()
            .find_map(|p| p.region.row_at(x, y).map(|row| (p, row)))
        else {
            return Intent::unhandled();
        };
        let id = place.address.node.clone();
        let result = if let Some(list) = self.lists.get_mut(&id) {
            let action = list.click(row - place.region.rows.start);
            if action == Action::Ignored {
                return Intent::unhandled();
            }
            Intent::list(&id, list.selected_id(), action)
        } else if !place.enabled {
            return Intent {
                target: Some(place.address.clone()),
                effect: Effect::Blocked,
            };
        } else {
            Intent {
                target: Some(place.address.clone()),
                effect: Effect::Pointer {
                    column: x - place.region.area.x,
                    row,
                },
            }
        };
        if !self.enter(&id) {
            return Intent::unhandled();
        }
        self.arrange();
        result
    }
}
