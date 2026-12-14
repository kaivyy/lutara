//! Typed, application-owned docking snapshot. Leaf content uses ordinary UI builders.
use crate::{Button, Color, Column, List, Rect, ScrollArea, Slider};
use std::collections::HashSet;
mod drag;
pub use drag::{DockDrag, scrub};
#[derive(Clone, Debug, PartialEq)]
pub enum Dock {
    Tabs {
        group: u64,
        panels: Vec<u64>,
        active: Option<u64>,
    },
    /// Split the first child from the left or from the top.
    Split {
        id: u64,
        vertical: bool,
        first: u16,
        min: [u16; 2],
        max: [u16; 2],
        children: Box<[Dock; 2]>,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockAction {
    Activate(u64),
    Close(u64),
    Collapse(u64),
    Move {
        panel: u64,
        group: u64,
        index: usize,
    },
    Resize {
        split: u64,
        first: u16,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Group {
        group: u64,
        active: Option<u64>,
    },
    Divider {
        split: u64,
        vertical: bool,
        first: u16,
    },
}
impl Dock {
    pub fn tabs(group: u64, panels: Vec<u64>) -> Self {
        Self::Tabs {
            group,
            active: panels.first().copied(),
            panels,
        }
    }
    pub fn split(id: u64, vertical: bool, first: u16, children: [Dock; 2]) -> Self {
        Self::Split {
            id,
            vertical,
            first,
            min: [48; 2],
            max: [u16::MAX; 2],
            children: Box::new(children),
        }
    }
    pub fn valid(&self) -> bool {
        fn check(d: &Dock, depth: u8, ids: &mut HashSet<u64>, keys: &mut HashSet<u64>) -> bool {
            if depth > 12 || ids.len() >= 127 {
                return false;
            }
            match d {
                Dock::Tabs {
                    group,
                    panels,
                    active,
                } => {
                    ids.insert(*group)
                        && keys.len() + panels.len() <= 256
                        && panels.iter().all(|p| keys.insert(*p))
                        && active.is_none_or(|p| panels.contains(&p))
                }
                Dock::Split {
                    id,
                    min,
                    max,
                    children,
                    ..
                } => {
                    ids.insert(*id)
                        && (0..2)
                            .all(|i| min[i] <= max[i] && check(&children[i], depth + 1, ids, keys))
                }
            }
        }
        check(self, 0, &mut HashSet::new(), &mut HashSet::new())
    }
    /// Reject impossible constraints as a unit, before the application mounts content.
    pub fn regions(&self, rect: Rect) -> Option<Vec<(Region, Rect)>> {
        self.layout(rect, None)
    }
    fn layout(&self, rect: Rect, preview: Option<(u64, u16)>) -> Option<Vec<(Region, Rect)>> {
        fn place(
            d: &Dock,
            b: Rect,
            preview: Option<(u64, u16)>,
            out: &mut Vec<(Region, Rect)>,
        ) -> Option<()> {
            b.intersect(b)?;
            match d {
                Dock::Tabs { group, active, .. } => out.push((
                    Region::Group {
                        group: *group,
                        active: *active,
                    },
                    b,
                )),
                Dock::Split {
                    id,
                    vertical,
                    first,
                    min,
                    max,
                    children,
                } => {
                    let [x, y, r, b] = b.edges();
                    let w = r.checked_sub(x)?;
                    let h = b.checked_sub(y)?;
                    let available = if *vertical { h } else { w } - 6;
                    let lo = i32::from(min[0]).max(available - i32::from(max[1])).max(1);
                    let hi = i32::from(max[0]).min(available - i32::from(min[1]).max(1));
                    if lo > hi {
                        return None;
                    }
                    let requested = preview.filter(|p| p.0 == *id).map_or(*first, |p| p.1);
                    let n = i32::from(requested).clamp(lo, hi);
                    let part = |offset, size| {
                        if *vertical {
                            Rect::new(x, y + offset, w, size)
                        } else {
                            Rect::new(x + offset, y, size, h)
                        }
                    };
                    place(&children[0], part(0, n), preview, out)?;
                    out.push((
                        Region::Divider {
                            split: *id,
                            first: n as u16,
                            vertical: *vertical,
                        },
                        part(n, 6),
                    ));
                    place(&children[1], part(n + 6, available - n), preview, out)?;
                }
            }
            Some(())
        }
        if !self.valid() {
            return None;
        }
        let mut out = Vec::new();
        place(self, rect, preview, &mut out)?;
        Some(out)
    }
    fn find(&mut self, id: u64, by_panel: bool) -> Option<&mut Dock> {
        match self {
            Self::Tabs { group, panels, .. } => {
                if if by_panel {
                    panels.contains(&id)
                } else {
                    *group == id
                } {
                    Some(self)
                } else {
                    None
                }
            }
            Self::Split { id: key, .. } if !by_panel && *key == id => Some(self),
            Self::Split { children, .. } => children.iter_mut().find_map(|d| d.find(id, by_panel)),
        }
    }
    /// Commit an accepted request. Validate both ends before detaching a panel.
    pub fn apply(&mut self, request: DockAction) -> bool {
        if !self.valid() {
            return false;
        }
        use DockAction::*;
        match request {
            Resize { split, first } => {
                if let Some(Self::Split { first: value, .. }) = self.find(split, false) {
                    *value = first;
                    true
                } else {
                    false
                }
            }
            Collapse(id) => {
                if let Some(Self::Tabs { active, .. }) = self.find(id, false) {
                    *active = None;
                    true
                } else {
                    false
                }
            }
            Activate(p) => {
                if let Some(Self::Tabs { active, .. }) = self.find(p, true) {
                    *active = Some(p);
                    true
                } else {
                    false
                }
            }
            Close(p) => {
                if let Some(Self::Tabs { active, panels, .. }) = self.find(p, true) {
                    panels.retain(|&id| id != p);
                    if *active == Some(p) {
                        *active = panels.first().copied()
                    }
                    true
                } else {
                    false
                }
            }
            Move {
                panel,
                group,
                index,
            } => {
                if !matches!(self.find(group,false),Some(Self::Tabs{panels,..}) if index<=panels.len())
                    || !self.apply(Close(panel))
                {
                    return false;
                }
                let Some(Self::Tabs { panels, active, .. }) = self.find(group, false) else {
                    unreachable!()
                };
                panels.insert(index.min(panels.len()), panel);
                *active = Some(panel);
                true
            }
        }
    }
}

pub struct TreeRow {
    pub key: u64,
    pub level: u8,
    pub label: String,
    pub expanded: Option<bool>,
}
/// Supply visible rows of a flattened expansion index. The model decides which
/// children exist. Activation proposes toggling the row's stable key.
pub fn tree_view(
    scope: &'static str,
    height: u16,
    count: usize,
    offset: i32,
    selected: Option<u64>,
    mut row: impl FnMut(usize) -> TreeRow,
) -> ScrollArea {
    List::new(scope, "Hierarchy", height, count, 32, offset)
        .selected(selected)
        .items(|i| {
            let item = row(i);
            let marker = match item.expanded {
                Some(true) => "− ",
                Some(false) => "+ ",
                None => "",
            };
            let text = format!(
                "{}{marker}{}",
                "   ".repeat(item.level.min(16) as usize),
                item.label
            );
            Column::nested("branch")
                .keyed(item.key)
                .spacing(0, 0)
                .button(Button::themed("item", text).variant(crate::ButtonVariant::Ghost))
        })
}

/// Integer RGBA channels share the ordinary Slider proposals and focus traversal.
pub fn color_editor(scope: &'static str, c: Color) -> Column {
    let mut col = Column::nested(scope);
    for (name, value) in [("Red", c.0), ("Green", c.1), ("Blue", c.2), ("Alpha", c.3)] {
        col = col.slider(Slider::new(name, name, value.into(), 0..=255, 1))
    }
    col
}
pub fn hsv(h: f32, s: f32, v: f32, alpha: u8) -> Option<Color> {
    if !h.is_finite() || ![s, v].into_iter().all(|x| (0.0..=1.).contains(&x)) {
        return None;
    }
    let channel = |offset: f32| {
        let k = (h.rem_euclid(360.) / 60. + offset) % 6.;
        (255. * v * (1. - s * k.min(4. - k).clamp(0., 1.))).round() as u8
    };
    Some(Color(channel(5.), channel(3.), channel(1.), alpha))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_docking() {
        let mut d = Dock::split(
            0,
            false,
            210,
            [
                Dock::tabs(1, vec![12, 13]),
                Dock::split(
                    2,
                    true,
                    170,
                    [Dock::tabs(3, vec![20]), Dock::tabs(4, vec![])],
                ),
            ],
        );
        assert!(d.regions(Rect::new(0, 0, 40, 40)).is_none());
        assert!(matches!(
            d.dock_at(Rect::new(0, 0, 600, 500), 12, 540, 439),
            Some((DockAction::Move { group: 4, .. }, _))
        ));
        assert!(d.dock_at(Rect::new(0, 0, 600, 500), 77, 540, 439).is_none());
        let before = d.clone();
        assert!(!d.apply(DockAction::Move {
            panel: 12,
            group: 9,
            index: 0
        }));
        assert_eq!(d, before);
        assert!(d.apply(DockAction::Move {
            panel: 12,
            group: 4,
            index: 0
        }));
        for first in 0..1000 {
            assert!(d.apply(DockAction::Resize { split: 0, first }));
            assert_eq!(d.regions(Rect::new(0, 0, 600, 500)).unwrap().len(), 5)
        }
        assert!(d.apply(DockAction::Close(12)));
        assert!(!d.apply(DockAction::Activate(12)));
        assert!(!Dock::tabs(1, vec![3, 3]).valid());
    }
    #[test]
    fn color_and_visible_tree() {
        assert_eq!(hsv(480., 1., 1., 40), Some(Color(0, 255, 0, 40)));
        assert!(hsv(f32::NAN, 0., 0., 0).is_none());
        let mut ui = crate::Ui::default();
        ui.set_view(
            Column::new("tools", Rect::new(0, 0, 300, 550))
                .column(
                    command_palette("palette", "ip", &[("copy", "Copy"), ("flip", "Flip")])
                        .unwrap(),
                )
                .column(color_editor("rgb", Color::rgb(1, 2, 3))),
        );
        assert!(ui.semantics().any(|n| n.label == "Flip"));
        assert!(!ui.semantics().any(|n| n.label == "Copy"));
        assert_eq!(
            ui.semantics()
                .filter(|n| n.role == crate::Role::Slider)
                .count(),
            4
        );
        let mut calls = 0;
        let _ = tree_view("layers", 160, 1_000_000, 320, None, |i| {
            calls += 1;
            TreeRow {
                key: i as u64,
                level: 1,
                label: i.to_string(),
                expanded: None,
            }
        });
        assert_eq!(calls, 5)
    }
}

/// Filter a small command registry. Rebuild from the accepted search draft.
/// The field and hits use ordinary text and button actions. Larger catalogs
/// should search an application index and pass its top matches.
pub fn command_palette(
    scope: &'static str,
    query: &str,
    commands: &[(&'static str, &str)],
) -> Option<Column> {
    if commands.len() > 512 || query.len() > 256 || commands.iter().any(|(_, s)| s.len() > 256) {
        return None;
    }
    let mut col =
        Column::nested(scope).text_input(crate::TextInput::new("search", "Find a command", query));
    let q = query.to_lowercase();
    let mut keys = HashSet::new();
    for &(id, name) in commands
        .iter()
        .filter(|(_, name)| name.to_lowercase().contains(&q))
        .take(12)
    {
        if !keys.insert(id) {
            return None;
        }
        col = col.button(Button::themed(id, name).variant(crate::ButtonVariant::Ghost));
    }
    Some(col)
}

/// Keyed tab headers for the active group. Reuse ordinary tab keyboard navigation.
/// The app supplies stable string keys and handles close separately.
pub fn panel_tabs(
    scope: &'static str,
    group: &Dock,
    caption: impl Fn(u64) -> (&'static str, String),
) -> Option<crate::Row> {
    let Dock::Tabs {
        active: Some(active),
        panels,
        ..
    } = group
    else {
        return None;
    };
    if !group.valid() {
        return None;
    }
    let current = caption(*active).0;
    Some(crate::Row::tabs(
        scope,
        "Panels",
        current,
        panels.iter().map(|&id| {
            let (key, name) = caption(id);
            Button::themed(key, name)
        }),
    ))
}
impl Dock {
    /// Use the returned region for the drag preview. Apply the same move on release.
    pub fn dock_at(&self, bounds: Rect, panel: u64, x: i32, y: i32) -> Option<(DockAction, Rect)> {
        let mut found = false;
        let mut target = None;
        for (region, rect) in self.regions(bounds)? {
            if let Region::Group { group, .. } = region {
                let Some(Self::Tabs { panels, .. }) = self.group(group) else {
                    continue;
                };
                found |= panels.contains(&panel);
                if rect.contains(x, y) {
                    target = Some((
                        DockAction::Move {
                            panel,
                            group,
                            index: panels.len(),
                        },
                        rect,
                    ))
                }
            }
        }
        if found { target } else { None }
    }
    fn group(&self, id: u64) -> Option<&Self> {
        match self {
            Self::Tabs { group, .. } => (*group == id).then_some(self),
            Self::Split { children, .. } => children.iter().find_map(|d| d.group(id)),
        }
    }
}

/// Compose a two to four dimensional integer property in an inspector.
/// Each field emits ordinary NumericInput drafts and commit requests.
pub fn vector_editor(
    scope: &'static str,
    values: &[(i32, std::ops::RangeInclusive<i32>)],
) -> Option<crate::Row> {
    if !(2..=4).contains(&values.len()) || values.iter().any(|(_, r)| r.is_empty()) {
        return None;
    }
    let mut row = crate::Row::new(scope);
    for ((value, range), (key, name)) in
        values
            .iter()
            .zip([("x", "X"), ("y", "Y"), ("z", "Z"), ("w", "W")])
    {
        row = row.numeric_input(crate::NumericInput::new(key, name, *value, range.clone()));
    }
    Some(row)
}

/// Preserve hue independently of RGB for achromatic selections. The caller
/// stores degrees, saturation percent, value percent and alpha (0..=255).
pub fn hsv_editor(scope: &'static str, [h, s, v, a]: [i32; 4]) -> Option<Column> {
    let mut col = Column::nested(scope);
    for (id, val, hi) in [
        ("Hue", h, 359),
        ("Saturation", s, 100),
        ("Value", v, 100),
        ("Alpha", a, 255),
    ] {
        if !(0..=hi).contains(&val) {
            return None;
        }
        col = col.slider(Slider::new(id, id, val, 0..=hi, 1))
    }
    Some(col)
}

#[test]
fn inspector_bounds() {
    assert!(vector_editor("location", &[]).is_none());
    assert!(vector_editor("location", &[(5, 0..=10), (2, -10..=10)]).is_some());
    assert!(hsv_editor("paint", [359, 100, 20, 255]).is_some());
    assert!(hsv_editor("paint", [360, 100, 20, 255]).is_none());
}
