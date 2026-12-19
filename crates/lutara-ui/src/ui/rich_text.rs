//! Bounded, application-owned attributed text. The ordinary field owns interaction.
use super::{ElementId, TextArea, Ui, text_input};
use crate::Color;
use std::{collections::VecDeque, ops::Range, sync::Arc};
use unicode_segmentation::UnicodeSegmentation;

const HISTORY: usize = 16;
const MAX_RUNS: usize = 256;
pub(super) const MAX_BYTES: usize = 16 * 1024;

/// Per-run overrides. Missing attributes inherit the editor's typography.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct RunStyle {
    pub color: Option<Color>,
    pub weight: Option<u16>,
    pub italic: Option<bool>,
}

/// A nonempty, grapheme-aligned UTF-8 range in the committed document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextRun {
    pub range: Range<usize>,
    pub style: RunStyle,
}

#[derive(Clone, Default)]
struct Snapshot {
    text: String,
    runs: Arc<[TextRun]>,
}

/// Form-sized LF text, at most 16 KiB, 256 runs and 16 reversible changes.
#[derive(Default)]
pub struct RichDocument {
    current: Snapshot,
    undo: VecDeque<Snapshot>,
    redo: Vec<Snapshot>,
    revision: Arc<()>,
}

/// A proposal belongs to one snapshot. Undo and redo also invalidate old proposals.
pub struct RichChange {
    revision: Arc<()>,
    next: Snapshot,
}

#[derive(Clone)]
pub(super) struct Attributes {
    revision: Arc<()>,
    pub runs: Arc<[TextRun]>,
}

impl RichDocument {
    /// Reject oversized input, control characters and non-LF line separators.
    pub fn new(text: &str) -> Option<Self> {
        if text.len() > MAX_BYTES
            || !text
                .chars()
                .all(|c| c == '\n' || text_input::single_line_char(c))
        {
            return None;
        }
        let mut doc = Self::default();
        doc.current.text = text.into();
        if !text.is_empty() {
            doc.current.runs = Arc::from([TextRun {
                range: 0..text.len(),
                style: RunStyle::default(),
            }]);
        }
        Some(doc)
    }

    pub fn text(&self) -> &str {
        &self.current.text
    }
    pub fn runs(&self) -> &[TextRun] {
        &self.current.runs
    }

    /// Replace the attributes of whole graphemes. Invalid or unchanged edits return false.
    pub fn format(&mut self, range: Range<usize>, style: RunStyle) -> bool {
        if range.is_empty()
            || range.end > self.text().len()
            || style.weight.is_some_and(|w| !(1..=1000).contains(&w))
            || [range.start, range.end]
                .iter()
                .any(|&i| text_input::boundary(self.text(), i) != i)
        {
            return false;
        }
        let Some(runs) = restyle(self.runs(), self.text(), range.clone(), range.len(), style)
        else {
            return false;
        };
        if runs == self.runs() {
            return false;
        }
        self.commit(Snapshot {
            text: self.text().into(),
            runs: runs.into(),
        });
        true
    }

    /// Accept only proposals from the current document revision.
    pub fn apply(&mut self, change: RichChange) -> bool {
        if !Arc::ptr_eq(&self.revision, &change.revision) {
            return false;
        }
        self.commit(change.next);
        true
    }

    fn commit(&mut self, next: Snapshot) {
        self.redo.clear();
        if self.undo.len() == HISTORY {
            self.undo.pop_front();
        }
        self.undo
            .push_back(std::mem::replace(&mut self.current, next));
        self.revision = Arc::new(());
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo.pop_back() else {
            return false;
        };
        self.redo.push(std::mem::replace(&mut self.current, prev));
        self.revision = Arc::new(());
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo
            .push_back(std::mem::replace(&mut self.current, next));
        self.revision = Arc::new(());
        true
    }
}

// Map grapheme starts back to the original document. Inserting combining marks or
// joining emoji can change segmentation on either side of the edit.
fn restyle(
    old: &[TextRun],
    next: &str,
    replaced: Range<usize>,
    inserted: usize,
    style: RunStyle,
) -> Option<Vec<TextRun>> {
    let mut runs: Vec<TextRun> = Vec::new();
    let mut source = old.iter().peekable();
    for (i, g) in next.grapheme_indices(true) {
        let current = if (replaced.start..replaced.start + inserted).contains(&i) {
            style
        } else {
            let index = if i < replaced.start {
                i
            } else {
                i - inserted + replaced.len()
            };
            while source.peek()?.range.end <= index {
                source.next();
            }
            source.peek()?.style
        };
        if let Some(last) = runs.last_mut()
            && last.style == current
        {
            last.range.end += g.len();
        } else {
            if runs.len() == MAX_RUNS {
                return None;
            }
            runs.push(TextRun {
                range: i..i + g.len(),
                style: current,
            });
        }
    }
    Some(runs)
}

impl Attributes {
    pub(super) fn edited(
        &self,
        next: &str,
        range: Range<usize>,
        inserted: usize,
    ) -> Option<Vec<TextRun>> {
        // Replace with the selection's first style. At an insertion inherit from the left.
        let pos = if range.is_empty() {
            range.start.saturating_sub(1)
        } else {
            range.start
        };
        let style = self
            .runs
            .iter()
            .find(|run| run.range.contains(&pos))
            .map_or(RunStyle::default(), |r| r.style);
        restyle(&self.runs, next, range, inserted, style)
    }
}

/// Attributed multiline field with shared selection, IME and plain-text clipboard behavior.
pub struct RichTextEditor(pub(super) TextArea);
impl RichTextEditor {
    /// Snapshot a document. Commit an accepted edit and rebuild the view before the next input.
    pub fn new(key: &'static str, label: impl Into<String>, doc: &RichDocument, rows: u8) -> Self {
        let mut area = TextArea::new(key, label, doc.text(), rows);
        area.0.field.decor.get_or_insert_with(Default::default).rich = Some(Attributes {
            revision: doc.revision.clone(),
            runs: doc.current.runs.clone(),
        });
        Self(area)
    }
    pub fn read_only(mut self, value: bool) -> Self {
        self.0 = self.0.read_only(value);
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.0 = self.0.disabled(value);
        self
    }
    pub fn surface(mut self, style: crate::SurfaceStyle) -> Self {
        self.0 = self.0.surface(style);
        self
    }
    pub fn text_style(mut self, style: crate::TextStyle) -> Self {
        self.0.0 = self.0.0.text_style(style);
        self
    }
}

impl Ui {
    /// Consume the same dispatch proposal as take_text_change, retaining run information.
    pub fn take_rich_change(&mut self, id: ElementId) -> Option<RichChange> {
        let attrs = self.field(id)?.decor.as_ref()?.rich.as_ref()?.clone();
        let text = self.take_text_change(id)?.value;
        let runs = self.editor.proposed_runs.take()?;
        Some(RichChange {
            revision: attrs.revision,
            next: Snapshot { text, runs },
        })
    }
}
