//! Compact, demand-driven subtargets for application-painted card content.
use super::{Role, Target, Ui};
use crate::Rect;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Subject {
    Object(u64),
    Series(u64),
    Sample { series: u64, index: u64 },
    Cell(usize, usize),
    Clip(u64),
    Track(u64),
    Keyframe(u64),
    Playhead,
    Node(u64),
    Port { node: u64, output: bool },
    Panel(u64),
    Camera,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingTarget {
    owner: Target,
    revision: u64,
    subject: Subject,
}
#[derive(Clone, Copy, Debug)]
pub struct DrawingItem {
    pub subject: Subject,
    pub selected: bool,
    pub bounds: Rect,
    pub target: DrawingTarget,
}
/// The application supplies its current document revision and visible entities.
/// Only selectable entities belong here. No labels or document payloads are retained.
pub struct Drawing {
    owner: Target,
    revision: u64,
    bounds: Rect,
    items: Vec<DrawingItem>,
}
impl Drawing {
    pub fn add(
        &mut self,
        subject: Subject,
        bounds: Rect,
        selected: bool,
    ) -> Result<(), &'static str> {
        let Some(bounds) = self.bounds.intersect(bounds) else {
            return Ok(());
        };
        if self.items.len() >= 512 {
            return Err("drawing selection exceeds 512 visible targets");
        }
        if self.items.iter().any(|i| i.subject == subject) {
            return Err("duplicate drawing subject");
        }
        self.items.push(DrawingItem {
            subject,
            selected,
            bounds,
            target: DrawingTarget {
                owner: self.owner,
                revision: self.revision,
                subject,
            },
        });
        Ok(())
    }
    pub fn items(&self) -> &[DrawingItem] {
        &self.items
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<DrawingTarget> {
        self.items
            .iter()
            .rev()
            .find(|i| i.bounds.contains(x, y))
            .map(|i| i.target)
    }
}
impl Ui {
    fn drawing_bounds(&self, owner: Target) -> Option<Rect> {
        if self.blocking_overlay().is_some() {
            return None;
        }
        self.semantics()
            .find(|n| n.target == owner && !n.disabled && n.role == Role::Card)
            .map(|n| n.bounds)
    }
    pub fn drawing(&self, owner: Target, revision: u64) -> Option<Drawing> {
        Some(Drawing {
            owner,
            revision,
            bounds: self.drawing_bounds(owner)?,
            items: Vec::new(),
        })
    }
    /// Use the same proposal for a pointer hit or an inspected subtarget.
    /// Rebuild the drawing when the document revision changes.
    pub fn select_drawing(
        &self,
        drawing: &Drawing,
        current_revision: u64,
        target: DrawingTarget,
    ) -> Option<Subject> {
        let b = self.drawing_bounds(target.owner)?;
        (current_revision == target.revision
            && drawing.bounds == b
            && drawing.items.iter().any(|i| i.target == target))
        .then_some(target.subject)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Card, Column};
    #[test]
    fn stale_drawing_targets() {
        let build = || {
            Column::new("root", Rect::new(0, 0, 500, 500))
                .card(Card::new("Trace", Column::nested("plot").height(180)))
        };
        let mut ui = Ui::default();
        ui.set_view(build());
        let n = ui.semantics().find(|n| n.role == Role::Card).unwrap();
        let mut d = ui.drawing(n.target, 1).unwrap();
        d.add(Subject::Series(12), n.bounds, true).unwrap();
        let item = d.items()[0];
        let [x, y, _, _] = n.bounds.edges();
        assert_eq!(
            ui.select_drawing(&d, 1, d.hit(x, y).unwrap()),
            Some(item.subject)
        );
        assert_eq!(ui.select_drawing(&d, 2, item.target), None);
        let mut other = Ui::default();
        other.set_view(build());
        assert_eq!(other.select_drawing(&d, 1, item.target), None);
        ui.set_view(build());
        assert_eq!(ui.select_drawing(&d, 1, item.target), None)
    }
}
