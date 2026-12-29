//! Application-owned documents. Offsets refer to UTF-8 extended grapheme boundaries.
use super::forms::{Kind, valid_draft};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
pub(super) fn boundary(s: &str, offset: usize) -> usize {
    if offset >= s.len() {
        s.len()
    } else {
        s.grapheme_indices(true)
            .take_while(|(i, _)| *i <= offset)
            .last()
            .map_or(0, |(i, _)| i)
    }
}
#[derive(Clone, Copy)]
pub(super) struct Stop {
    pub byte: usize,
    pub x: i32,
    pub y: i32,
    pub upstream: bool,
}

/// Active IME preedit composition state exposed through semantics (never for PasswordInput).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreeditState<'a> {
    pub text: &'a str,
    pub cursor: Option<(usize, usize)>,
}

use super::{ElementId, Key, Label, TextStyle, Ui};
use crate::core::{RectExt, TextStyleExt};
use crate::{Color, Rect};

const LABEL_GAP: i32 = 4;
const FIELD_PADDING: i32 = 8;

/// A labelled, single-line field. The application owns the committed value.
pub struct TextInput {
    pub(super) label: Label,
    pub(super) field: Field,
    pub(super) disabled: bool,
}

impl TextInput {
    /// Set the label and committed value. Line separators and control
    /// characters are removed from the field's snapshot.
    pub fn new(key: &'static str, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: Label::themed(key, label),
            field: Field {
                kind: Kind::Line,
                stops: vec![],
                value: one_line(value.into()),
                placeholder: String::new(),
                focus_color: None,
                surface: crate::SurfaceStyle::new(),
                accents: None,
                decor: None,
            },
            disabled: false,
        }
    }

    /// Display a leading inline prefix (e.g. `"X"`, `"$"`, `"Search"`).
    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.field.decor.get_or_insert_with(Default::default).prefix = Some(one_line(text.into()));
        self
    }

    /// Display a trailing inline unit suffix (e.g. `"px"`, `"%"`, `"Hz"`, `"°"`).
    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.field.decor.get_or_insert_with(Default::default).suffix = Some(one_line(text.into()));
        self
    }

    /// Attach a validation error message and highlight the input frame with the danger token.
    pub fn error(mut self, message: impl Into<String>) -> Self {
        let msg = one_line(message.into());
        if !msg.is_empty() {
            self.field.decor.get_or_insert_with(Default::default).error = Some(msg);
        }
        self
    }

    /// Attach a positive validation state (message is retained for semantic/form pairing)
    /// and highlight the input frame with the success token unless an error is set.
    pub fn success(mut self, message: impl Into<String>) -> Self {
        let msg = one_line(message.into());
        let decor = self.field.decor.get_or_insert_with(Default::default);
        decor.success = Some(msg);
        self
    }

    /// Mark the input read-only (focusable and selectable, while rejecting edits).
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.field
            .decor
            .get_or_insert_with(Default::default)
            .read_only = read_only;
        self
    }

    /// Display a hint while the committed value is empty.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.field.placeholder = one_line(text.into());
        self
    }

    /// Disable editing and remove the field from keyboard traversal.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Override the theme's focus ring and caret color for this field.
    pub fn focus_color(mut self, color: Color) -> Self {
        self.field.focus_color = Some(color);
        self
    }

    /// Apply shared [`crate::SurfaceStyle`] overrides to the input frame.
    pub fn surface(mut self, surface: crate::SurfaceStyle) -> Self {
        self.field.surface = surface;
        if let Some(focus) = surface.focus {
            self.field.focus_color = Some(focus);
        }
        self
    }

    /// Layer up to four local accents on this input frame. Zero allocation when unused.
    pub fn accent(mut self, layer: impl Into<lutara_core::Accent>) -> Self {
        self.field
            .accents
            .get_or_insert_with(Default::default)
            .push(layer.into());
        self
    }

    /// Opt in to a spring intensity lift on hover/press for attached input accents.
    pub fn spring(mut self, spring: super::Spring) -> Self {
        self.field
            .accents
            .get_or_insert_with(Default::default)
            .set_spring(spring);
        self
    }

    /// Hide the visual label row above the input frame while keeping the accessible
    /// label intact in [`Ui::semantics`] and assistive technology bridges (ideal for OTP cells
    /// and compact inline fields).
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.field
            .decor
            .get_or_insert_with(Default::default)
            .hide_label = hide;
        self
    }

    /// Control horizontal text alignment inside single-line input frames (`Start`, `Center`, `End`).
    pub fn text_align(mut self, align: crate::TextAlign) -> Self {
        self.field.decor.get_or_insert_with(Default::default).align = align;
        self
    }

    /// Render this input box with a plain frosted [`crate::BackdropBlur`] surface.
    pub fn backdrop(mut self, blur: crate::BackdropBlur) -> Self {
        self.field
            .accents
            .get_or_insert_with(Default::default)
            .set_backdrop(blur);
        self
    }

    /// Render this input box as a real optical [`crate::LiquidGlass`] surface.
    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.field
            .accents
            .get_or_insert_with(Default::default)
            .set_glass(glass);
        self
    }

    /// Override the font family, size, weight, or ink on this text input.
    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.label = self.label.text_style(style);
        self
    }
}

#[derive(Default)]
#[cfg_attr(not(feature = "text"), allow(dead_code))]
pub(super) struct FieldDecor {
    pub(super) rich: Option<super::rich_text::Attributes>,
    pub(super) prefix: Option<String>,
    pub(super) suffix: Option<String>,
    pub(super) error: Option<String>,
    pub(super) success: Option<String>,
    pub(super) read_only: bool,
    pub(super) hide_label: bool,
    pub(super) align: crate::TextAlign,
}

pub(super) struct Field {
    pub kind: Kind,
    pub stops: Vec<Stop>,
    pub(super) value: String,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(super) placeholder: String,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(super) focus_color: Option<Color>,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    pub(super) surface: crate::SurfaceStyle,
    pub(super) accents: Option<Box<super::accents::Accents>>,
    pub(super) decor: Option<Box<FieldDecor>>,
}

impl Field {
    #[cfg(feature = "text")]
    pub(super) fn runs(&self) -> &[super::TextRun] {
        self.decor
            .as_ref()
            .and_then(|d| d.rich.as_ref())
            .map_or(&[], |a| &a.runs)
    }

    pub(super) fn hides_label(&self) -> bool {
        self.decor.as_deref().is_some_and(|d| d.hide_label)
    }

    #[cfg(feature = "text")]
    pub(super) fn text_align(&self) -> crate::TextAlign {
        self.decor
            .as_deref()
            .map_or(crate::TextAlign::Start, |d| d.align)
    }

    pub(super) fn height_for(&self, style: TextStyle) -> i32 {
        let base = if self.hides_label() {
            style.line_height() + FIELD_PADDING * 2
        } else {
            style.line_height() * 2 + LABEL_GAP + FIELD_PADDING * 2
        };
        base + self.kind.extra_lines() * style.line_height()
    }

    pub(super) fn frame_for(&self, bounds: Rect, style: TextStyle) -> Rect {
        if self.hides_label() {
            bounds
        } else {
            let top = bounds.top().saturating_add(style.line_height() + LABEL_GAP);
            Rect::new(
                bounds.left(),
                top,
                bounds.right().saturating_sub(bounds.left()),
                bounds.bottom().saturating_sub(top),
            )
        }
    }

    #[cfg(feature = "text")]
    pub(super) fn wrap_width(&self, bounds: Rect, style: TextStyle) -> i32 {
        let content = self.content_for(bounds, style);
        content.right().saturating_sub(content.left()).max(1)
    }

    pub(super) fn content_for(&self, bounds: Rect, style: TextStyle) -> Rect {
        let frame = self.frame_for(bounds, style);
        if matches!(self.kind, Kind::Area(_)) {
            frame.inset(FIELD_PADDING)
        } else {
            let fh = frame.bottom().saturating_sub(frame.top());
            let lh = style.line_height();
            let top = frame.top().saturating_add((fh - lh) / 2);
            let pad_x = if self.hides_label() { 4 } else { FIELD_PADDING };
            let left = frame.left().saturating_add(pad_x);
            let w = frame
                .right()
                .saturating_sub(frame.left())
                .saturating_sub(pad_x * 2)
                .max(1);
            Rect::new(left, top, w, lh.max(1))
        }
    }
}

/// An edit returned by the dispatcher for the application to accept.
#[derive(PartialEq, Eq)]
pub struct TextChange {
    pub id: ElementId,
    pub value: String,
}

impl std::fmt::Debug for TextChange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextChange")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}
/// Editable state available through ordinary semantic inspection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditableText<'a> {
    pub value: &'a str,
    /// UTF-8 byte offset in the committed value, present while focused.
    pub caret: Option<usize>,
}

#[derive(Default)]
pub(super) struct Editor {
    pub(super) proposed_runs: Option<std::sync::Arc<[super::TextRun]>>,
    pub anchor: Option<usize>,
    pub clipboard: Option<String>,
    pub preedit: String,
    pub preedit_cursor: Option<(usize, usize)>,
    pub number: Option<(ElementId, i32)>,
    pub(super) caret: usize,
    pub(super) affinity: bool,
    pub(super) preferred_x: Option<i32>,
    pub(super) scroll_y: i32,
    pub(super) proposed_caret: Option<usize>,
    pub(super) change: Option<TextChange>,
}

impl Ui {
    /// Take the proposed value for the just-dispatched ID. Store the value in
    /// application state and call `set_view` to commit it before the next input.
    /// Ignoring the proposal leaves the committed value unchanged.
    pub fn take_text_change(&mut self, id: ElementId) -> Option<TextChange> {
        if self
            .editor
            .change
            .as_ref()
            .is_some_and(|change| change.id == id)
        {
            self.editor.change.take()
        } else {
            None
        }
    }

    pub(super) fn text_value(&self, id: ElementId) -> Option<&str> {
        self.layout
            .nodes
            .iter()
            .find(|node| node.leaf.id == id)?
            .leaf
            .field()
            .map(|field| field.value.as_str())
    }

    pub fn numeric_change(&self, id: ElementId) -> Option<i32> {
        self.editor
            .number
            .filter(|(target, _)| *target == id)
            .map(|(_, n)| n)
    }
    /// Clipboard output from a Copy or Cut command. Password fields never write.
    pub fn take_copy(&mut self) -> Option<String> {
        self.editor.clipboard.take()
    }
    pub(super) fn selection(&self) -> Range<usize> {
        let c = self.editor.caret;
        let a = self.editor.anchor.unwrap_or(c);
        a.min(c)..a.max(c)
    }
    pub(super) fn preedit(&mut self, s: &str) {
        self.preedit_range(s, None);
    }

    pub(super) fn preedit_range(&mut self, s: &str, cursor: Option<(usize, usize)>) {
        if self
            .focus
            .is_some_and(|id| id.role == super::Role::PasswordInput)
            || !s.chars().all(single_line_char)
        {
            return;
        }
        if !s.is_empty()
            && let Some(field) = self.focus.and_then(|id| self.field(id))
            && let Some(decor) = &field.decor
            && (decor.read_only
                || (decor.rich.is_some()
                    && s.len() > super::rich_text::MAX_BYTES - field.value.len()))
        {
            return;
        }
        let cursor = if s.is_empty() {
            None
        } else {
            cursor.map(|(a, b)| {
                let a = boundary(s, a.min(s.len()));
                let b = boundary(s, b.min(s.len()));
                (a.min(b), a.max(b))
            })
        };
        if s != self.editor.preedit || cursor != self.editor.preedit_cursor {
            self.editor.preedit.clear();
            self.editor.preedit.push_str(s);
            self.editor.preedit_cursor = cursor;
            self.invalidate();
        }
    }

    /// Logical candidate-window anchor rectangle for the focused text field.
    /// Returns None when not editing or when a PasswordInput is focused.
    pub fn ime_cursor_area(&self) -> Option<Rect> {
        let id = self.focus?;
        if id.role == super::Role::DataGrid {
            let (_, node, grid) = self.grid_node(id)?;
            let clip = node.visible?;
            let st = self.grids.get(id)?;
            let ed = st.edit.as_ref()?;
            let g = grid.geometry(node.bounds, st.scroll_x, st.scroll_y);
            return grid.cell_rect(&g, ed.coord)?.intersect(clip);
        }
        if !id.editing() || id.role == super::Role::PasswordInput {
            return None;
        }
        let node = self.layout.nodes.iter().find(|n| n.leaf.id == id)?;
        let clip = node.visible?;
        let field = node.leaf.field()?;
        let style = node.leaf.text_style;
        let content = field.content_for(node.bounds, style);
        let vis = clip.intersect(content)?;
        let line = style.line_height();
        let (rx, ry) = if let Some(stop) = field.caret_stop(self.editor.caret, self.editor.affinity)
        {
            let (dx, dy) = field.scroll_with(
                self.editor.caret,
                self.editor.affinity,
                self.editor.scroll_y,
                content,
                clip,
                line,
            );
            (stop.x.saturating_sub(dx), stop.y.saturating_sub(dy))
        } else {
            let advance = (i32::from(style.size) / 2).max(1);
            let before = &field.value[..self.editor.caret.min(field.value.len())];
            let row = if matches!(field.kind, Kind::Area(_)) {
                before.bytes().filter(|&b| b == b'\n').count() as i32
            } else {
                0
            };
            let line_start = before.rfind('\n').map_or(0, |i| i + 1);
            let cols = before[line_start..].graphemes(true).count() as i32
                + self.editor.preedit.graphemes(true).count() as i32;
            let raw_x = cols.saturating_mul(advance);
            let raw_y = row.saturating_mul(line);
            let w = vis.right().saturating_sub(vis.left()).max(1);
            let h = vis.bottom().saturating_sub(vis.top()).max(line);
            let dx = raw_x.saturating_sub(w.saturating_sub(1)).max(0);
            let dy = if raw_y < self.editor.scroll_y {
                raw_y
            } else if raw_y + line > self.editor.scroll_y + h {
                raw_y + line - h
            } else {
                self.editor.scroll_y
            }
            .max(0);
            (raw_x.saturating_sub(dx), raw_y.saturating_sub(dy))
        };
        let x = content
            .left()
            .saturating_add(rx)
            .clamp(vis.left(), vis.right().saturating_sub(1).max(vis.left()));
        let y = content
            .top()
            .saturating_add(ry)
            .clamp(vis.top(), vis.bottom().saturating_sub(line).max(vis.top()));
        Some(Rect::new(x, y, 1, line))
    }

    pub(super) fn text_wheel(&mut self, x: i32, y: i32, delta: i32) -> bool {
        let Some(id) = self.focus.filter(|id| id.role == super::Role::TextArea) else {
            return false;
        };
        let Some(node) = self.layout.nodes.iter().find(|n| n.leaf.id == id) else {
            return false;
        };
        let Some(vis) = node.visible.filter(|b| b.contains(x, y)) else {
            return false;
        };
        let Some(field) = node.leaf.field() else {
            return false;
        };
        let style = node.leaf.text_style;
        let line = style.line_height();
        let content = field.content_for(node.bounds, style);
        let vis_h = vis
            .bottom()
            .min(content.bottom())
            .saturating_sub(content.top())
            .max(line);
        let max_y = field.max_scroll_y(vis_h, line);
        let next = self.editor.scroll_y.saturating_add(delta).clamp(0, max_y);
        if next != self.editor.scroll_y {
            self.editor.scroll_y = next;
            self.invalidate();
            true
        } else {
            false
        }
    }
    pub(super) fn field(&self, id: ElementId) -> Option<&Field> {
        self.layout
            .nodes
            .iter()
            .find(|n| n.leaf.id == id)?
            .leaf
            .field()
    }
    pub(super) fn edit_key(&mut self, key: Key, extend: bool) -> Option<ElementId> {
        let id = self.focus?;
        if key == Key::Escape && !self.editor.preedit.is_empty() {
            self.preedit("");
            return None;
        }
        let field = self.field(id)?;
        let value = &field.value;
        let caret = self.editor.caret;
        let selection = self.selection();
        let prev = || {
            value[..caret]
                .grapheme_indices(true)
                .next_back()
                .map_or(caret, |(i, _)| i)
        };
        let next = || caret + value[caret..].graphemes(true).next().map_or(0, str::len);
        let stops = &field.stops;
        let stop = field.caret_stop_index(caret, self.editor.affinity);
        let style = self
            .layout
            .nodes
            .iter()
            .find(|n| n.leaf.id == id)
            .map(|n| n.leaf.text_style);
        let line_h = style.map_or(24, TextStyle::line_height);
        let page_h = match field.kind {
            Kind::Area(rows) => i32::from(rows).saturating_mul(line_h).max(line_h),
            _ => line_h,
        };
        let mut next_affinity = false;
        let mut next_preferred_x = None;
        let pos = match key {
            Key::SelectAll => {
                let end = value.len();
                self.editor.preferred_x = None;
                self.move_caret_with(0, false, false);
                self.move_caret_with(end, true, false);
                return None;
            }
            Key::Copy | Key::Cut => {
                if field.kind == Kind::Password || selection.is_empty() {
                    return None;
                }
                self.editor.clipboard = Some(value[selection.clone()].to_owned());
                if key == Key::Cut {
                    return self.replace_text(id, selection.start, selection.end, "");
                }
                return None;
            }
            Key::ArrowLeft | Key::ArrowRight => {
                let left = key == Key::ArrowLeft;
                if !extend && !selection.is_empty() {
                    if left { selection.start } else { selection.end }
                } else if let Some(index) = stop {
                    let target = if left {
                        index.saturating_sub(1)
                    } else {
                        (index + 1).min(stops.len() - 1)
                    };
                    next_affinity = stops[target].upstream;
                    stops[target].byte
                } else if left {
                    prev()
                } else {
                    next()
                }
            }
            Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown => {
                if !matches!(field.kind, Kind::Area(_)) {
                    return None;
                }
                let up = matches!(key, Key::ArrowUp | Key::PageUp);
                let paged = matches!(key, Key::PageUp | Key::PageDown);
                if let Some(i) = stop {
                    let current = stops[i];
                    let goal_x = self.editor.preferred_x.unwrap_or(current.x);
                    next_preferred_x = Some(goal_x);
                    let target_stop = if paged {
                        let goal_y = if up {
                            current.y.saturating_sub(page_h)
                        } else {
                            current.y.saturating_add(page_h)
                        };
                        stops
                            .iter()
                            .filter(|p| {
                                if up {
                                    p.y <= current.y
                                } else {
                                    p.y >= current.y
                                }
                            })
                            .min_by_key(|p| (p.y.abs_diff(goal_y), p.x.abs_diff(goal_x)))
                    } else {
                        stops
                            .iter()
                            .filter(|p| if up { p.y < current.y } else { p.y > current.y })
                            .min_by_key(|p| (p.y.abs_diff(current.y), p.x.abs_diff(goal_x)))
                    };
                    if let Some(p) = target_stop {
                        next_affinity = p.upstream;
                        p.byte
                    } else {
                        next_affinity = current.upstream;
                        caret
                    }
                } else {
                    let lines_step = if paged {
                        match field.kind {
                            Kind::Area(r) => usize::from(r).max(1),
                            _ => 1,
                        }
                    } else {
                        1
                    };
                    let mut cur = caret;
                    let start0 = value[..cur].rfind('\n').map_or(0, |i| i + 1);
                    let col = value[start0..cur].graphemes(true).count();
                    for _ in 0..lines_step {
                        let start = value[..cur].rfind('\n').map_or(0, |i| i + 1);
                        let target = if up {
                            if start == 0 {
                                break;
                            }
                            value[..start - 1].rfind('\n').map_or(0, |i| i + 1)
                        } else if let Some(rel) = value[cur..].find('\n') {
                            cur + rel + 1
                        } else {
                            break;
                        };
                        cur = target
                            + value[target..]
                                .split('\n')
                                .next()
                                .unwrap_or("")
                                .graphemes(true)
                                .take(col)
                                .map(str::len)
                                .sum::<usize>();
                    }
                    cur
                }
            }
            Key::Home => {
                if let Some(i) = stop {
                    let y = stops[i].y;
                    let first = stops
                        .iter()
                        .filter(|p| p.y == y)
                        .min_by_key(|p| p.byte)
                        .unwrap();
                    next_affinity = first.upstream;
                    first.byte
                } else {
                    value[..caret].rfind('\n').map_or(0, |i| i + 1)
                }
            }
            Key::End => {
                if let Some(i) = stop {
                    let y = stops[i].y;
                    let last = stops
                        .iter()
                        .filter(|p| p.y == y)
                        .max_by_key(|p| p.byte)
                        .unwrap();
                    next_affinity = last.upstream;
                    last.byte
                } else {
                    caret + value[caret..].find('\n').unwrap_or(value.len() - caret)
                }
            }
            Key::Backspace | Key::Delete => {
                let range = if !selection.is_empty() {
                    selection
                } else if key == Key::Delete {
                    caret..next()
                } else {
                    prev()..caret
                };
                return self.replace_text(id, range.start, range.end, "");
            }
            Key::Space => return self.insert_text(" "),
            Key::Enter | Key::Escape => {
                if let Kind::Number {
                    value: original,
                    min,
                    max,
                } = field.kind
                {
                    let n = if key == Key::Escape {
                        original
                    } else {
                        value.parse::<i32>().ok()?.clamp(min, max)
                    };
                    let canonical = n.to_string();
                    let changed = value != &canonical;
                    let end = value.len();
                    if key == Key::Enter && original != n {
                        self.editor.number = Some((id, n))
                    }
                    if changed {
                        return self.replace_text(id, 0, end, &canonical);
                    }
                    return self.editor.number.map(|_| id);
                }
                if key == Key::Enter {
                    return self.insert_text("\n");
                }
                caret
            }
            _ => return None,
        };
        self.editor.preferred_x = next_preferred_x;
        self.move_caret_with(pos, extend, next_affinity);
        self.reveal_caret_scroll(id);
        None
    }

    pub(super) fn insert_text(&mut self, text: &str) -> Option<ElementId> {
        let id = self.focus?;
        if text.is_empty()
            || !text
                .chars()
                .all(|c| single_line_char(c) || (id.role == super::Role::TextArea && c == '\n'))
        {
            return None;
        }
        let r = self.selection();
        self.replace_text(id, r.start, r.end, text)
    }
    fn replace_text(
        &mut self,
        id: ElementId,
        start: usize,
        end: usize,
        text: &str,
    ) -> Option<ElementId> {
        if self
            .field(id)?
            .decor
            .as_deref()
            .is_some_and(|d| d.read_only)
        {
            return None;
        }
        let value = self.text_value(id)?;
        if value[start..end] == *text {
            return None;
        }
        let rich = self.field(id)?.decor.as_ref().and_then(|d| d.rich.as_ref());
        let len = (value.len() - (end - start)).checked_add(text.len())?;
        if rich.is_some() && len > super::rich_text::MAX_BYTES {
            return None;
        }
        let mut next = String::with_capacity(len);
        next.push_str(&value[..start]);
        next.push_str(text);
        next.push_str(&value[end..]);
        if id.role == super::Role::NumericInput && !valid_draft(&next) {
            return None;
        }
        if let Some(attrs) = rich {
            self.editor.proposed_runs = Some(attrs.edited(&next, start..end, text.len())?.into());
        }
        self.editor.proposed_caret = Some(boundary(&next, start + text.len()));
        self.editor.change = Some(TextChange { id, value: next });
        Some(id)
    }

    fn move_caret_with(&mut self, caret: usize, extend: bool, affinity: bool) {
        let anchor = extend.then_some(self.editor.anchor.unwrap_or(self.editor.caret));
        if self.editor.caret != caret
            || self.editor.affinity != affinity
            || (self.editor.anchor.is_some() && !extend)
        {
            self.editor.anchor = anchor;
            self.editor.caret = caret;
            self.editor.affinity = affinity;
            self.invalidate();
        }
    }

    pub(super) fn reveal_caret_scroll(&mut self, id: ElementId) {
        let Some(node) = self.layout.nodes.iter().find(|n| n.leaf.id == id) else {
            return;
        };
        let Some(vis) = node.visible else { return };
        let Some(field) = node.leaf.field() else {
            return;
        };
        if !matches!(field.kind, Kind::Area(_)) {
            self.editor.scroll_y = 0;
            return;
        }
        let style = node.leaf.text_style;
        let line = style.line_height();
        let content = field.content_for(node.bounds, style);
        let (_, sy) = field.scroll_with(
            self.editor.caret,
            self.editor.affinity,
            self.editor.scroll_y,
            content,
            vis,
            line,
        );
        if sy != self.editor.scroll_y {
            self.editor.scroll_y = sy;
            self.invalidate();
        }
    }

    pub(super) fn point_caret(&mut self, id: ElementId, x: i32, y: i32, extend: bool) {
        let Some(node) = self.layout.nodes.iter().find(|n| n.leaf.id == id) else {
            return;
        };
        let Some(field) = node.leaf.field() else {
            return;
        };
        let style = node.leaf.text_style;
        if y < field.frame_for(node.bounds, style).top() && !extend {
            return;
        }
        let content = field.content_for(node.bounds, style);
        let line = style.line_height();
        let (position, affinity) = if field.stops.is_empty() {
            let advance = (i32::from(style.size) / 2).max(1);
            let width = content.right().saturating_sub(content.left()).max(0) / advance;
            let hidden = field.value[..self.editor.caret]
                .graphemes(true)
                .count()
                .saturating_sub(width as usize);
            let clicked = (x
                .saturating_sub(content.left())
                .max(0)
                .saturating_add(advance / 2)
                / advance) as usize;
            let row = if matches!(field.kind, Kind::Area(_)) {
                (y.saturating_sub(content.top())
                    .saturating_add(self.editor.scroll_y)
                    .max(0)
                    / line) as usize
            } else {
                0
            };
            let mut lines = field.value.split('\n');
            let start = lines
                .by_ref()
                .take(row)
                .map(|s| s.len() + 1)
                .sum::<usize>()
                .min(field.value.len());
            let text = lines.next().unwrap_or("");
            let count = if matches!(field.kind, Kind::Area(_)) {
                clicked
            } else {
                hidden + clicked
            };
            (
                start
                    + text
                        .graphemes(true)
                        .take(count)
                        .map(str::len)
                        .sum::<usize>(),
                false,
            )
        } else {
            let Some(visible) = node.visible else {
                return;
            };
            let (dx, dy) = field.scroll_with(
                self.editor.caret,
                self.editor.affinity,
                self.editor.scroll_y,
                content,
                visible,
                line,
            );
            let row = (y.saturating_sub(content.top()).saturating_add(dy).max(0) / line) * line;
            let px = x.saturating_sub(content.left()).saturating_add(dx);
            let picked = field
                .stops
                .iter()
                .min_by_key(|p| (p.y.abs_diff(row), p.x.abs_diff(px)))
                .unwrap();
            (picked.byte, picked.upstream)
        };
        self.editor.preferred_x = None;
        self.move_caret_with(position, extend, affinity);
        self.reveal_caret_scroll(id);
    }
}
impl Field {
    #[cfg(feature = "text")]
    pub fn display(&self) -> std::borrow::Cow<'_, str> {
        const MASK_STARS: &str = "********************************************************************************************************************************";
        if self.kind == Kind::Password {
            let n = self.value.graphemes(true).count();
            if n <= MASK_STARS.len() {
                MASK_STARS[..n].into()
            } else {
                "*".repeat(n).into()
            }
        } else {
            self.value.as_str().into()
        }
    }

    pub(super) fn caret_stop_index(&self, caret: usize, upstream: bool) -> Option<usize> {
        self.stops
            .iter()
            .position(|p| p.byte == caret && p.upstream == upstream)
            .or_else(|| self.stops.iter().position(|p| p.byte == caret))
    }

    pub(super) fn caret_stop(&self, caret: usize, upstream: bool) -> Option<Stop> {
        self.caret_stop_index(caret, upstream)
            .map(|i| self.stops[i])
    }

    pub(super) fn max_scroll_y(&self, vis_height: i32, line: i32) -> i32 {
        let total_h = if let Some(max_y) = self.stops.iter().map(|s| s.y).max() {
            max_y.saturating_add(line)
        } else {
            let lines = self.value.bytes().filter(|&b| b == b'\n').count() as i32 + 1;
            lines.saturating_mul(line)
        };
        total_h.saturating_sub(vis_height.max(line)).max(0)
    }

    pub fn scroll_with(
        &self,
        caret: usize,
        upstream: bool,
        current_y: i32,
        content: Rect,
        clip: Rect,
        line: i32,
    ) -> (i32, i32) {
        let width = clip
            .right()
            .min(content.right())
            .saturating_sub(content.left())
            .max(1);
        let height = clip
            .bottom()
            .min(content.bottom())
            .saturating_sub(content.top())
            .max(line);
        let max_y = self.max_scroll_y(height, line);
        let mut sy = current_y.clamp(0, max_y);
        let Some(p) = self.caret_stop(caret, upstream) else {
            return (0, sy);
        };
        if p.y < sy {
            sy = p.y;
        } else if p.y + line > sy + height {
            sy = p.y + line - height;
        }
        ((p.x - width + 1).max(0), sy.clamp(0, max_y))
    }
}
pub(super) fn single_line_char(character: char) -> bool {
    !character.is_control() && !matches!(character, '\u{2028}' | '\u{2029}')
}

fn one_line(mut text: String) -> String {
    text.retain(single_line_char);
    text
}
