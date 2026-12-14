//! Pointer proposals for a workspace snapshot. No retained panel content.
use super::*;

/// Keep the start snapshot unchanged during a preview. On release commit
/// only a valid proposal for the current application revision.
#[derive(Clone, Copy, Debug)]
pub struct DockDrag {
    revision: u64,
    bounds: Rect,
    grab: Grab,
}
#[derive(Clone, Copy, Debug)]
enum Grab {
    Panel(u64),
    Split {
        id: u64,
        vertical: bool,
        start: i32,
        first: i32,
    },
}
impl DockDrag {
    /// Start from an actual tab hit supplied by the application, or from
    /// the divider under a pointer. The tab must belong to the hit group.
    pub fn start(
        d: &Dock,
        bounds: Rect,
        revision: u64,
        [x, y]: [i32; 2],
        panel: Option<u64>,
    ) -> Option<Self> {
        let regions = d.regions(bounds)?;
        let &(region, _) = regions.iter().find(|(_, rect)| rect.contains(x, y))?;
        let grab = match (region, panel) {
            (Region::Group { group, .. }, Some(panel)) => {
                let Dock::Tabs { panels, .. } = d.group(group)? else {
                    return None;
                };
                if !panels.contains(&panel) {
                    return None;
                }
                Grab::Panel(panel)
            }
            (
                Region::Divider {
                    split,
                    vertical,
                    first,
                },
                None,
            ) => Grab::Split {
                id: split,
                vertical,
                start: [x, y][usize::from(vertical)],
                first: i32::from(first),
            },
            _ => return None,
        };
        Some(Self {
            revision,
            bounds,
            grab,
        })
    }
    pub fn preview(self, d: &Dock, revision: u64, [x, y]: [i32; 2]) -> Option<(DockAction, Rect)> {
        if revision != self.revision {
            return None;
        }
        match self.grab {
            Grab::Panel(id) => d.dock_at(self.bounds, id, x, y),
            Grab::Split {
                id,
                vertical,
                start,
                first,
            } => {
                let delta = [x, y][usize::from(vertical)].saturating_sub(start);
                let first = first.saturating_add(delta).clamp(1, 65535) as u16;
                let action = DockAction::Resize { split: id, first };
                let (_, rect) = d
                    .layout(self.bounds, Some((id, first)))?
                    .into_iter()
                    .find(|(r, _)| matches!(r,Region::Divider{split,..} if *split==id))?;
                Some((action, rect))
            }
        }
    }
}
/// Drag a numeric value by total logical displacement from press. The
/// application still validates and commits the returned draft.
pub fn scrub(
    value: i32,
    delta: f64,
    units_per_pixel: f64,
    limits: std::ops::RangeInclusive<i32>,
) -> Option<i32> {
    let change = delta * units_per_pixel;
    if !change.is_finite() || limits.is_empty() {
        return None;
    }
    Some(((value as f64 + change.round()) as i32).clamp(*limits.start(), *limits.end()))
}

#[test]
fn preview_is_transactional() {
    let mut d = Dock::split(
        0,
        false,
        15,
        [
            Dock::tabs(1, vec![3]),
            Dock::split(
                2,
                true,
                100,
                [Dock::tabs(4, vec![7, 8]), Dock::tabs(5, vec![])],
            ),
        ],
    );
    let b = Rect::new(20, 50, 700, 400);
    let s = DockDrag::start(&d, b, 6, [201, 152], None).unwrap();
    let now = std::time::Instant::now();
    for y in 0..1000 {
        let (_, p) = s.preview(&d, 6, [201, y]).unwrap();
        assert_eq!(p.edges()[1], (y - 2).clamp(98, 396));
    }
    eprintln!("1000 splitter previews {:?}", now.elapsed());
    let t = DockDrag::start(&d, b, 6, [201, 95], Some(7)).unwrap();
    assert!(t.preview(&d, 7, [211, 311]).is_none());
    let (request, _) = t.preview(&d, 6, [211, 311]).unwrap();
    assert!(d.apply(request));
    assert!(matches!(
        d.group(5),
        Some(Dock::Tabs {
            active: Some(7),
            ..
        })
    ));
    assert_eq!(scrub(42, 6., 0.5, 0..=200), Some(45));
    assert_eq!(scrub(0, f64::NAN, 1., 0..=200), None);
}
