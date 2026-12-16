//! Command registry, shortcut conflict detection, scored command palette,
//! and application-owned undo/redo transaction boundaries.
use lutara_ui::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CommandId(pub &'static str);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Modifiers {
    pub const fn ctrl() -> Self {
        Self {
            ctrl: true,
            shift: false,
            alt: false,
        }
    }
    pub const fn ctrl_shift() -> Self {
        Self {
            ctrl: true,
            shift: true,
            alt: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Shortcut {
    pub modifiers: Modifiers,
    pub key: Key,
    pub label: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    pub id: CommandId,
    pub label: String,
    pub category: &'static str,
    pub shortcut: Option<Shortcut>,
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutConflict {
    pub first: CommandId,
    pub second: CommandId,
    pub shortcut: Shortcut,
}

/// Bounded command catalog with context-aware enablement and shortcut conflict checks.
#[derive(Clone, Debug, Default)]
pub struct CommandRegistry {
    commands: Vec<CommandSpec>,
}

impl CommandRegistry {
    pub const MAX_COMMANDS: usize = 512;

    pub fn register(&mut self, spec: CommandSpec) -> bool {
        if self.commands.len() >= Self::MAX_COMMANDS
            || self.commands.iter().any(|c| c.id == spec.id)
        {
            return false;
        }
        self.commands.push(spec);
        true
    }

    pub fn set_enabled(&mut self, id: CommandId, enabled: bool) {
        if let Some(c) = self.commands.iter_mut().find(|c| c.id == id) {
            c.enabled = enabled;
        }
    }

    pub fn commands(&self) -> &[CommandSpec] {
        &self.commands
    }

    /// Detect any duplicate shortcut bindings across registered commands.
    pub fn detect_conflicts(&self) -> Vec<ShortcutConflict> {
        let mut out = Vec::new();
        for (i, a) in self.commands.iter().enumerate() {
            let Some(sa) = a.shortcut else { continue };
            for b in &self.commands[i + 1..] {
                if let Some(sb) = b.shortcut
                    && sa.modifiers == sb.modifiers
                    && sa.key == sb.key
                {
                    out.push(ShortcutConflict {
                        first: a.id,
                        second: b.id,
                        shortcut: sa,
                    });
                }
            }
        }
        out
    }

    /// Resolve a live keyboard shortcut against currently enabled commands.
    pub fn resolve_shortcut(&self, modifiers: Modifiers, key: Key) -> Option<CommandId> {
        self.commands
            .iter()
            .find(|c| {
                c.enabled
                    && c.shortcut
                        .is_some_and(|s| s.modifiers == modifiers && s.key == key)
            })
            .map(|c| c.id)
    }

    /// Score and filter up to `max_results` commands (`<= 12`) matching `query`.
    pub fn search(&self, query: &str, max_results: usize) -> Vec<&CommandSpec> {
        let q = query.trim().to_lowercase();
        let cap = max_results.clamp(1, 12);
        let mut scored: Vec<(i32, &CommandSpec)> = Vec::with_capacity(cap);
        for entry in self.commands.iter().filter_map(|cmd| {
            if q.is_empty() {
                return Some((if cmd.enabled { 10 } else { 0 }, cmd));
            }
            let hay = format!("{} {}", cmd.category, cmd.label).to_lowercase();
            let score = if cmd.label.to_lowercase().starts_with(&q) {
                100
            } else if hay.contains(&q) {
                60
            } else {
                // Subsequence fuzzy match
                let mut qi = q.chars().peekable();
                for ch in hay.chars() {
                    if qi.peek() == Some(&ch) {
                        qi.next();
                    }
                }
                if qi.peek().is_none() { 25 } else { return None }
            };
            Some((score + if cmd.enabled { 10 } else { -20 }, cmd))
        }) {
            let pos = scored.partition_point(|e| e.0 >= entry.0);
            if pos < cap {
                if scored.len() == cap {
                    scored.pop();
                }
                scored.insert(pos, entry);
            }
        }
        scored.into_iter().map(|(_, c)| c).collect()
    }
}

#[derive(Clone, Debug, Default)]
pub struct CommandPaletteState {
    pub open: bool,
    pub query: String,
    pub active_index: usize,
}

impl CommandPaletteState {
    pub fn handle_key(&mut self, registry: &CommandRegistry, key: Key) -> Option<CommandId> {
        if !self.open {
            return None;
        }
        let matches = registry.search(&self.query, 10);
        match key {
            Key::Escape => {
                self.open = false;
                None
            }
            Key::ArrowDown => {
                if !matches.is_empty() {
                    self.active_index = (self.active_index + 1) % matches.len();
                }
                None
            }
            Key::ArrowUp => {
                if !matches.is_empty() {
                    self.active_index = (self.active_index + matches.len() - 1) % matches.len();
                }
                None
            }
            Key::Enter => {
                let hit = matches
                    .get(self.active_index)
                    .filter(|c| c.enabled)
                    .map(|c| c.id);
                if hit.is_some() {
                    self.open = false;
                }
                hit
            }
            _ => None,
        }
    }
}

/// Application-owned transactional undo/redo entry carrying a document revision guard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryTransaction<T> {
    pub label: String,
    pub base_revision: u64,
    pub before: T,
    pub after: T,
}

/// Optional bounded history stack (`<= max_entries`) that rejects stale-revision commits.
/// Lutara never forces applications to use this stack; document state stays app-owned.
#[derive(Clone, Debug)]
pub struct HistoryStack<T> {
    undo: Vec<HistoryTransaction<T>>,
    redo: Vec<HistoryTransaction<T>>,
    pending: Option<(String, u64, T)>,
    max_entries: usize,
}

impl<T: Clone> HistoryStack<T> {
    pub fn new(max_entries: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            pending: None,
            max_entries: max_entries.clamp(1, 1024),
        }
    }

    pub fn begin(&mut self, revision: u64, label: impl Into<String>, before: T) -> bool {
        if self.pending.is_some() {
            return false;
        }
        self.pending = Some((label.into(), revision, before));
        true
    }

    pub fn cancel(&mut self) -> Option<T> {
        self.pending.take().map(|(_, _, before)| before)
    }

    /// Commit only when `current_revision` matches the transaction's starting revision.
    pub fn commit(&mut self, current_revision: u64, after: T) -> bool {
        let Some((label, base_revision, before)) = self.pending.take() else {
            return false;
        };
        if current_revision != base_revision {
            return false;
        }
        if self.undo.len() == self.max_entries {
            self.undo.remove(0);
        }
        self.undo.push(HistoryTransaction {
            label,
            base_revision,
            before,
            after,
        });
        self.redo.clear();
        true
    }

    pub fn undo(&mut self) -> Option<T> {
        let tx = self.undo.pop()?;
        let val = tx.before.clone();
        self.redo.push(tx);
        Some(val)
    }

    pub fn redo(&mut self) -> Option<T> {
        let tx = self.redo.pop()?;
        let val = tx.after.clone();
        self.undo.push(tx);
        Some(val)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_conflicts_palette_and_stale_history() {
        let mut reg = CommandRegistry::default();
        let sc = Shortcut {
            modifiers: Modifiers::ctrl(),
            key: Key::SelectAll,
            label: "Ctrl+A",
        };
        assert!(reg.register(CommandSpec {
            id: CommandId("select.all"),
            label: "Select All Layers".into(),
            category: "Edit",
            shortcut: Some(sc),
            enabled: true,
        }));
        assert!(reg.register(CommandSpec {
            id: CommandId("select.conflict"),
            label: "Select Active".into(),
            category: "Edit",
            shortcut: Some(sc),
            enabled: false,
        }));
        assert_eq!(reg.detect_conflicts().len(), 1);
        assert_eq!(
            reg.resolve_shortcut(Modifiers::ctrl(), Key::SelectAll),
            Some(CommandId("select.all"))
        );

        let mut pal = CommandPaletteState {
            open: true,
            query: "sal".into(),
            active_index: 0,
        };
        assert_eq!(
            pal.handle_key(&reg, Key::Enter),
            Some(CommandId("select.all"))
        );

        let mut hist = HistoryStack::new(32);
        assert!(hist.begin(5, "Move clip", 100i32));
        // Stale revision rejected!
        assert!(!hist.commit(6, 150));
        assert!(!hist.can_undo());
        assert!(hist.begin(6, "Move clip", 100i32));
        assert!(hist.commit(6, 150));
        assert_eq!(hist.undo(), Some(100));
        assert_eq!(hist.redo(), Some(150));
    }
}
