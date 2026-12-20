use crate::Key;

/// A small, ordered set of host-owned bindings. A key has one action. The
/// first key for an action is its primary shortcut, followed by any aliases.
///
/// Use separate maps for different focus targets. `K` can be a terminal
/// library's own key type, including modifiers outside [`Key`].
///
/// ```
/// use newtui::{Key, Keymap, components::accordion::Command};
///
/// let mut history = Command::bindings();
/// history.replace(Command::Previous, [Key::Char('k'), Key::Up]);
/// history.replace(Command::Toggle, [Key::Char('o')]);
/// assert_eq!(history.get(&Key::Enter), None);
/// assert_eq!(history.keys_for(&Command::Previous).next(), Some(&Key::Char('k')));
///
/// let mut host = Keymap::new();
/// host.bind("Alt+H", "inspect");
/// assert_eq!(host.get(&"Alt+H"), Some(&"inspect"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keymap<K = Key, A = Key> {
    entries: Vec<(K, A)>,
}

impl<K, A> Default for Keymap<K, A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, A> Keymap<K, A> {
    /// Start with no shortcuts.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Iterate over the keys to display in help, in binding order.
    pub fn keys_for<'a>(&'a self, action: &'a A) -> impl Iterator<Item = &'a K>
    where
        A: PartialEq,
    {
        self.entries
            .iter()
            .filter_map(move |(key, a)| (a == action).then_some(key))
    }
}

impl<K: PartialEq, A> Keymap<K, A> {
    /// Resolve an input for this focus target. Unknown keys have no fallback.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&A> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, a)| a)
    }

    /// Add a shortcut, returning the action displaced by the same key.
    pub fn bind(&mut self, key: K, action: A) -> Option<A> {
        let previous = self.unbind(&key);
        self.entries.push((key, action));
        previous
    }

    /// Release just this key, retaining other aliases.
    pub fn unbind(&mut self, key: &K) -> Option<A> {
        let i = self.entries.iter().position(|(k, _)| k == key)?;
        Some(self.entries.remove(i).1)
    }

    /// Replace every shortcut for this action. Pass `[]` to disable it.
    /// Keys that previously served other actions move to this one.
    pub fn replace(&mut self, action: A, keys: impl IntoIterator<Item = K>)
    where
        A: PartialEq + Clone,
    {
        self.entries.retain(|(_, a)| *a != action);
        let mut keys = keys.into_iter();
        let Some(mut last) = keys.next() else { return };
        for key in keys {
            self.bind(last, action.clone());
            last = key;
        }
        self.bind(last, action);
    }
}

impl<K: PartialEq, A, const N: usize> From<[(K, A); N]> for Keymap<K, A> {
    fn from(bindings: [(K, A); N]) -> Self {
        let mut map = Self::new();
        for (key, action) in bindings {
            map.bind(key, action);
        }
        map
    }
}
