use super::{CompoundPicker, CompoundResult, Control};
use crate::components::picker::PickerAction;
use crate::{Flow, Key};

/// Valid actions, independent of the terminal renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompoundAction {
    /// Tab.
    Next,
    /// Shift+Tab.
    Previous,
    /// Enter an inline group.
    OpenGroup,
    /// A menu edit, never a child acceptance or cancellation.
    Browse(PickerAction),
    /// Step left on the active dial.
    Left,
    /// Step right on the active dial.
    Right,
    /// Select an enabled one-based dial position.
    Digit(char),
    /// Collapse the open menu.
    Collapse,
    /// Return to the containing group's summary.
    LeaveGroup,
    /// Discard the entire draft.
    Cancel,
    /// Confirm every active leaf.
    Apply,
    /// Enter moves to the first unresolved leaf.
    ShowError,
}

impl CompoundPicker {
    pub(super) fn open_group(&self, group: usize) -> bool {
        let mut parent = self.focus.and_then(|i| self.plan.nodes[i].parent);
        while let Some(i) = parent {
            if i == group {
                return true;
            }
            parent = self.plan.nodes[i].parent;
        }
        false
    }

    pub(super) fn visible(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        self.plan.nodes.iter().enumerate().filter_map(|(i, n)| {
            (self.states[i].active && n.parent.is_none_or(|p| self.open_group(p))).then_some(i)
        })
    }

    pub(super) fn next(&self, back: bool) -> Option<usize> {
        if back {
            self.visible()
                .rev()
                .find(|&i| Some(i) < self.focus)
                .or_else(|| self.visible().next_back())
        } else {
            self.visible()
                .find(|&i| Some(i) > self.focus)
                .or_else(|| self.visible().next())
        }
    }

    pub(super) fn move_to(&mut self, next: Option<usize>) {
        if let Some(i) = self.focus {
            self.states[i].focus(false);
        }
        self.focus = next;
        if let Some(i) = next {
            self.states[i].focus(true);
        }
    }

    pub(super) fn escape(&self) -> CompoundAction {
        if let Some(i) = self.focus {
            if matches!(&self.states[i].control, Control::Picker(p) if p.expanded()) {
                return CompoundAction::Collapse;
            }
            if self.plan.nodes[i].parent.is_some() {
                return CompoundAction::LeaveGroup;
            }
        }
        CompoundAction::Cancel
    }

    /// The edits, traversal and root decisions available at the current focus.
    #[must_use]
    pub fn actions(&self) -> Vec<CompoundAction> {
        use CompoundAction::{
            Apply, Browse, Digit, Left, Next, OpenGroup, Previous, Right, ShowError,
        };
        if self.result.is_some() {
            return vec![];
        }
        let mut actions = vec![self.escape()];
        let Some(i) = self.focus else { return actions };
        actions.extend([Next, Previous]);
        match &self.states[i].control {
            Control::Group => {
                actions.push(OpenGroup);
                return actions;
            }
            Control::Picker(p) => {
                actions.extend(
                    p.actions()
                        .into_iter()
                        .filter(|a| {
                            !matches!(
                                a,
                                PickerAction::Accept
                                    | PickerAction::Cancel
                                    | PickerAction::Collapse
                            )
                        })
                        .map(Browse),
                );
            }
            Control::Dialer(d) => {
                if d.can_left() {
                    actions.push(Left);
                }
                if d.can_right() {
                    actions.push(Right);
                }
                if d.spec().digits {
                    for (c, stop) in ('1'..='9').zip(d.stops()) {
                        if stop.disabled.is_none() {
                            actions.push(Digit(c));
                        }
                    }
                }
            }
        }
        actions.push(if self.valid() { Apply } else { ShowError });
        actions
    }

    fn confirm(&mut self) -> Flow {
        let Some(i) = self.focus else {
            return Flow::Stay;
        };
        if matches!(self.states[i].control, Control::Group) {
            let child = self
                .plan
                .nodes
                .iter()
                .enumerate()
                .position(|(j, node)| node.parent == Some(i) && self.states[j].active);
            self.move_to(child);
        } else if let Some(bad) = self.invalid() {
            self.move_to(Some(bad));
        } else {
            self.result = Some(CompoundResult::Accepted(self.draft()));
            self.states[i].focus(false);
            return Flow::Close(true);
        }
        Flow::Stay
    }

    pub(super) fn input(&mut self, key: Key) -> Flow {
        if self.result.is_some() {
            return Flow::Stay;
        }
        match key {
            Key::Tab | Key::BackTab => self.move_to(self.next(key == Key::BackTab)),
            Key::Enter => return self.confirm(),
            Key::Esc => {
                if let Some(i) = self.focus {
                    if let Control::Picker(p) = &mut self.states[i].control {
                        if p.expanded() {
                            p.collapse();
                            return Flow::Stay;
                        }
                    }
                    if let Some(parent) = self.plan.nodes[i].parent {
                        self.move_to(Some(parent));
                        return Flow::Stay;
                    }
                }
                self.reset();
                if let Some(i) = self.focus {
                    self.states[i].focus(false);
                }
                self.result = Some(CompoundResult::Cancelled);
                return Flow::Close(false);
            }
            _ => {
                let Some(i) = self.focus else {
                    return Flow::Stay;
                };
                let edited = match &mut self.states[i].control {
                    Control::Picker(p) => p.browse(key),
                    Control::Dialer(d) => d.step(key),
                    Control::Group => false,
                };
                if edited {
                    self.reconcile(None);
                }
            }
        }
        Flow::Stay
    }
}
