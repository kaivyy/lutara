//! Compact, demand-driven subtargets for application-painted card content,
//! integrated with [`Ui::export_hierarchy`], [`Ui::perform`], and AccessKit.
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

impl Subject {
    pub fn default_label(self) -> String {
        match self {
            Self::Object(id) => format!("Object #{id}"),
            Self::Series(id) => format!("Series #{id}"),
            Self::Sample { series, index } => format!("Series #{series} sample {index}"),
            Self::Cell(r, c) => format!("Cell R{r}:C{c}"),
            Self::Clip(id) => format!("Clip #{id}"),
            Self::Track(id) => format!("Track #{id}"),
            Self::Keyframe(id) => format!("Keyframe #{id}"),
            Self::Playhead => String::from("Playhead"),
            Self::Node(id) => format!("Node #{id}"),
            Self::Port { node, output } => {
                format!("Node #{node} {}", if output { "output" } else { "input" })
            }
            Self::Panel(id) => format!("Panel #{id}"),
            Self::Camera => String::from("Camera"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingTarget {
    owner: Target,
    revision: u64,
    subject: Subject,
}

impl DrawingTarget {
    pub fn owner(self) -> Target {
        self.owner
    }
    pub fn revision(self) -> u64 {
        self.revision
    }
    pub fn subject(self) -> Subject {
        self.subject
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingItem {
    pub subject: Subject,
    pub selected: bool,
    pub bounds: Rect,
    pub target: DrawingTarget,
    pub label: Option<&'static str>,
}

/// The application supplies its current document revision and visible entities.
/// Only selectable entities belong here (capped at 512). No document payloads are retained.
#[derive(Clone, Debug)]
pub struct Drawing {
    owner: Target,
    revision: u64,
    bounds: Rect,
    items: Vec<DrawingItem>,
}

impl Drawing {
    pub fn owner(&self) -> Target {
        self.owner
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn bounds(&self) -> Rect {
        self.bounds
    }
    pub fn add(
        &mut self,
        subject: Subject,
        bounds: Rect,
        selected: bool,
    ) -> Result<(), &'static str> {
        self.add_labelled(subject, bounds, selected, None)
    }
    pub fn add_labelled(
        &mut self,
        subject: Subject,
        bounds: Rect,
        selected: bool,
        label: Option<&'static str>,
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
            label,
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
    /// Deterministic keyboard stepping across visible items (`step = +1` next, `-1` prev).
    pub fn step_subject(&self, current: Option<Subject>, step: isize) -> Option<DrawingTarget> {
        if self.items.is_empty() {
            return None;
        }
        let idx = current
            .and_then(|s| self.items.iter().position(|i| i.subject == s))
            .map(|i| {
                let len = self.items.len() as isize;
                ((i as isize + step).rem_euclid(len)) as usize
            })
            .unwrap_or(0);
        Some(self.items[idx].target)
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
    /// Attach a bounded visible [`Drawing`] to the current UI revision so
    /// [`Ui::export_hierarchy`], AccessKit, and [`Ui::perform`] expose its subjects.
    /// Automatically cleared on `set_view` / `set_measured_view` to prevent stale subtargets.
    pub fn attach_drawing(&mut self, drawing: Drawing) -> bool {
        if self.drawing_bounds(drawing.owner) != Some(drawing.bounds) {
            return false;
        }
        if let Some(slot) = self.drawings.iter_mut().find(|d| d.owner == drawing.owner) {
            *slot = drawing;
        } else if self.drawings.len() < 16 {
            self.drawings.push(drawing);
        } else {
            return false;
        }
        true
    }
    pub fn attached_drawing(&self, owner: Target) -> Option<&Drawing> {
        self.drawings.iter().find(|d| d.owner == owner)
    }
    /// Take the latest agent/accessibility drawing action dispatched via [`Ui::perform`].
    /// Returns `(owner_target, subject, activated)`.
    pub fn take_drawing_action(&mut self) -> Option<(Target, Subject, bool)> {
        self.drawing_action.take()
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
    use crate::{Action, Card, Column};

    #[test]
    fn stale_drawing_targets_and_semantic_perform() {
        let build = || {
            Column::new("root", Rect::new(0, 0, 500, 500))
                .card(Card::new("Trace", Column::nested("plot").height(180)))
        };
        let mut ui = Ui::default();
        ui.set_view(build());
        let (target, bounds) = {
            let n = ui.semantics().find(|n| n.role == Role::Card).unwrap();
            (n.target, n.bounds)
        };
        let mut d = ui.drawing(target, 1).unwrap();
        d.add_labelled(Subject::Series(12), bounds, true, Some("Downstream"))
            .unwrap();
        let item = d.items()[0];
        let [x, y, _, _] = bounds.edges();
        assert_eq!(
            ui.select_drawing(&d, 1, d.hit(x, y).unwrap()),
            Some(item.subject)
        );
        assert_eq!(ui.select_drawing(&d, 2, item.target), None);
        assert!(ui.attach_drawing(d.clone()));
        let tree = ui.export_hierarchy();
        let card_node = tree
            .roots
            .iter()
            .find(|r| r.role == Role::Card)
            .expect("card in tree");
        assert_eq!(card_node.drawing_items.len(), 1);
        assert_eq!(card_node.drawing_items[0].label, Some("Downstream"));
        assert!(
            ui.perform(target, Action::SelectSubject(Subject::Series(12)))
                .is_some()
        );
        assert_eq!(
            ui.take_drawing_action(),
            Some((target, Subject::Series(12), false))
        );
        // Invalid subject is rejected.
        assert!(
            ui.perform(target, Action::SelectSubject(Subject::Series(99)))
                .is_none()
        );
        let mut other = Ui::default();
        other.set_view(build());
        assert_eq!(other.select_drawing(&d, 1, item.target), None);
        ui.set_view(build());
        assert_eq!(ui.select_drawing(&d, 1, item.target), None);
        assert!(ui.attached_drawing(target).is_none());
    }
}
