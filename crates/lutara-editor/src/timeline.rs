//! Virtualized multitrack timeline, keyframe editor, and Bézier curve graph state.
//!
//! Uses `i64` tick timestamps with local subtraction so multi-hour timelines stay
//! exact. Playback engines and document mutations remain application-owned.
use lutara_core::{Color, Rect};
use lutara_ui::{Drawing, Key, Subject};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TrackId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClipId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyframeId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MarkerId(pub u64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurveEasing {
    Linear,
    #[default]
    Bezier,
    Hold,
    EaseIn,
    EaseOut,
    EaseInOut,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackSpec {
    pub id: TrackId,
    pub parent: Option<TrackId>,
    pub depth: u8,
    pub name: String,
    pub color: Color,
    pub collapsed: bool,
    pub muted: bool,
    pub solo: bool,
    pub locked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipSpec {
    pub id: ClipId,
    pub track: TrackId,
    pub start: i64,
    pub end: i64,
    pub label: String,
    pub color: Color,
    pub has_waveform: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyframeSpec {
    pub id: KeyframeId,
    pub track: TrackId,
    pub time: i64,
    pub value: f64,
    pub in_tangent: [f64; 2],
    pub out_tangent: [f64; 2],
    pub easing: CurveEasing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineMarker {
    pub id: MarkerId,
    pub time: i64,
    pub label: String,
    pub color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimelineProposal {
    ScrubPlayhead(i64),
    TogglePlayback,
    StepFrame(i64),
    MoveClip {
        id: ClipId,
        delta_ticks: i64,
    },
    TrimClipStart {
        id: ClipId,
        new_start: i64,
    },
    TrimClipEnd {
        id: ClipId,
        new_end: i64,
    },
    MoveKeyframe {
        id: KeyframeId,
        time: i64,
        value: f64,
    },
    AdjustTangent {
        id: KeyframeId,
        outgoing: bool,
        tangent: [f64; 2],
    },
    SelectRange(Option<[i64; 2]>),
    ToggleMute(TrackId),
    ToggleSolo(TrackId),
    ToggleLock(TrackId),
    ToggleCollapse(TrackId),
    DeleteSelected,
    Undo,
    Redo,
}

/// Format an `i64` tick timestamp at `ticks_per_second` as `MM:SS.mmm` (or `HH:MM:SS:FF` for frame rates).
pub fn format_timecode(ticks: i64, ticks_per_second: u32) -> String {
    let tps = i64::from(ticks_per_second.max(1));
    let neg = ticks < 0;
    let abs = ticks.unsigned_abs();
    let total_secs = abs / tps as u64;
    let rem = abs % tps as u64;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    let ms = (rem * 1000) / tps as u64;
    if neg {
        format!("-{mins:02}:{secs:02}.{ms:03}")
    } else {
        format!("{mins:02}:{secs:02}.{ms:03}")
    }
}

/// Viewport and selection state for a multitrack timeline + curve editor.
#[derive(Clone, Debug)]
pub struct TimelineState {
    pub revision: u64,
    pub first_tick: i64,
    pub ticks_per_second: u32,
    pub fps: u16,
    pub pixels_per_tick: f64,
    pub row_height: i32,
    pub first_track: usize,
    pub playhead: i64,
    pub playing: bool,
    pub snap_ticks: u32,
    pub snap_enabled: bool,
    pub loop_range: Option<[i64; 2]>,
    pub selection_range: Option<[i64; 2]>,
    pub selected_clips: Vec<ClipId>,
    pub selected_keyframes: Vec<KeyframeId>,
}

impl Default for TimelineState {
    fn default() -> Self {
        Self {
            revision: 1,
            first_tick: 0,
            ticks_per_second: 1000,
            fps: 60,
            pixels_per_tick: 0.12,
            row_height: 36,
            first_track: 0,
            playhead: 0,
            playing: false,
            snap_ticks: 100,
            snap_enabled: true,
            loop_range: None,
            selection_range: None,
            selected_clips: Vec::new(),
            selected_keyframes: Vec::new(),
        }
    }
}

impl TimelineState {
    pub fn tick_to_x(&self, track_area: Rect, tick: i64) -> f64 {
        let [l, _, _, _] = track_area.edges();
        l as f64 + tick.saturating_sub(self.first_tick) as f64 * self.pixels_per_tick
    }

    pub fn x_to_tick(&self, track_area: Rect, x: f64) -> Option<i64> {
        if !x.is_finite() || !self.pixels_per_tick.is_finite() || self.pixels_per_tick <= 0.0 {
            return None;
        }
        let [l, _, _, _] = track_area.edges();
        let raw = self
            .first_tick
            .checked_add(((x - l as f64) / self.pixels_per_tick).round() as i64)?;
        if !self.snap_enabled || self.snap_ticks <= 1 {
            return Some(raw);
        }
        let step = i64::from(self.snap_ticks);
        let rem = raw.rem_euclid(step);
        raw.checked_add(if rem * 2 >= step { step - rem } else { -rem })
    }

    pub fn visible_ticks(&self, track_area: Rect) -> std::ops::RangeInclusive<i64> {
        let [l, _, r, _] = track_area.edges();
        let w = (r - l).max(1) as f64;
        let span = (w / self.pixels_per_tick.max(1e-8)).ceil() as i64;
        self.first_tick..=self.first_tick.saturating_add(span)
    }

    pub fn visible_tracks(&self, track_area: Rect, total_tracks: usize) -> std::ops::Range<usize> {
        let [_, t, _, b] = track_area.edges();
        let h = b.saturating_sub(t).max(0) as usize;
        let visible = h.div_ceil(self.row_height.max(4) as usize);
        let start = self.first_track.min(total_tracks);
        start..start.saturating_add(visible).min(total_tracks)
    }

    pub fn zoom_around(&mut self, track_area: Rect, anchor_x: f64, factor: f64) -> bool {
        if !anchor_x.is_finite()
            || !self.pixels_per_tick.is_finite()
            || self.pixels_per_tick <= 0.
            || !factor.is_finite()
            || factor <= 0.0
        {
            return false;
        }
        let [l, _, _, _] = track_area.edges();
        let dx = anchor_x - l as f64;
        let next_scale = (self.pixels_per_tick * factor).clamp(1e-4, 4.0);
        if (next_scale - self.pixels_per_tick).abs() < 1e-12 {
            return false;
        }
        let delta_ticks = (dx / self.pixels_per_tick - dx / next_scale).round() as i64;
        self.pixels_per_tick = next_scale;
        self.first_tick = self.first_tick.saturating_add(delta_ticks);
        true
    }

    pub fn pan_pixels(&mut self, dx: f64) {
        if dx.is_finite() && self.pixels_per_tick > 0.0 {
            let dt = (dx / self.pixels_per_tick).round() as i64;
            self.first_tick = self.first_tick.saturating_sub(dt);
        }
    }

    /// Snap `candidate` to nearby markers, playhead, or clip boundaries within `threshold_px`.
    pub fn best_snap(
        &self,
        candidate: i64,
        markers: &[TimelineMarker],
        clips: &[ClipSpec],
        threshold_px: f64,
    ) -> i64 {
        if !self.snap_enabled {
            return candidate;
        }
        let max_dt = (threshold_px / self.pixels_per_tick.max(1e-8)).ceil() as i64;
        let mut best = candidate;
        let mut best_dist = max_dt.saturating_add(1);
        let mut consider = |target: i64| {
            let d = candidate.abs_diff(target) as i64;
            if d < best_dist {
                best_dist = d;
                best = target;
            }
        };
        consider(self.playhead);
        for m in markers {
            consider(m.time);
        }
        for c in clips {
            consider(c.start);
            consider(c.end);
        }
        if best_dist <= max_dt {
            best
        } else if self.snap_ticks > 1 {
            let step = i64::from(self.snap_ticks);
            let rem = candidate.rem_euclid(step);
            candidate.saturating_add(if rem * 2 >= step { step - rem } else { -rem })
        } else {
            candidate
        }
    }

    /// Translate standard timeline keyboard shortcuts into explicit application proposals.
    pub fn handle_key(&self, key: Key, shift: bool) -> Option<TimelineProposal> {
        let frame = (i64::from(self.ticks_per_second) / i64::from(self.fps.max(1))).max(1);
        let step = if shift { frame * 10 } else { frame };
        match key {
            Key::Space => Some(TimelineProposal::TogglePlayback),
            Key::ArrowLeft => Some(TimelineProposal::StepFrame(-step)),
            Key::ArrowRight => Some(TimelineProposal::StepFrame(step)),
            Key::Home => Some(TimelineProposal::ScrubPlayhead(0)),
            Key::End => Some(TimelineProposal::ScrubPlayhead(
                self.loop_range.map_or(self.first_tick, |r| r[1]),
            )),
            Key::Delete | Key::Backspace => Some(TimelineProposal::DeleteSelected),
            _ => None,
        }
    }

    /// Evaluate a cubic Bézier curve segment between two keyframes at `t` in `0.0..=1.0`.
    pub fn eval_curve(a: KeyframeSpec, b: KeyframeSpec, t: f64) -> f64 {
        let u = t.clamp(0.0, 1.0);
        match a.easing {
            CurveEasing::Hold => a.value,
            CurveEasing::Linear => a.value + (b.value - a.value) * u,
            CurveEasing::EaseIn => a.value + (b.value - a.value) * (u * u * u),
            CurveEasing::EaseOut => {
                let inv = 1.0 - u;
                a.value + (b.value - a.value) * (1.0 - inv * inv * inv)
            }
            CurveEasing::EaseInOut => a.value + (b.value - a.value) * (u * u * (3.0 - 2.0 * u)),
            CurveEasing::Bezier => {
                let p0 = a.value;
                let p1 = a.value + a.out_tangent[1];
                let p2 = b.value + b.in_tangent[1];
                let p3 = b.value;
                let inv = 1.0 - u;
                inv * inv * inv * p0
                    + 3.0 * inv * inv * u * p1
                    + 3.0 * inv * u * u * p2
                    + u * u * u * p3
            }
        }
    }

    /// Populate bounded visible semantic targets (`Track`, `Clip`, `Keyframe`, `Playhead`) into [`Drawing`].
    pub fn register_semantics(
        &self,
        drawing: &mut Drawing,
        track_area: Rect,
        tracks: &[TrackSpec],
        clips: &[ClipSpec],
        keyframes: &[KeyframeSpec],
    ) {
        let [l, top, r, bot] = track_area.edges();
        let px = self.tick_to_x(track_area, self.playhead).round() as i32;
        if px >= l && px < r {
            let _ = drawing.add_labelled(
                Subject::Playhead,
                Rect::new((px - 4).max(l), top, 9, (bot - top).max(1)),
                false,
                Some("Playhead"),
            );
        }
        let vis_tracks = self.visible_tracks(track_area, tracks.len());
        let vis_ticks = self.visible_ticks(track_area);
        for row_idx in vis_tracks {
            let tr = &tracks[row_idx];
            let ry = top + (row_idx - self.first_track) as i32 * self.row_height;
            let _ = drawing.add(
                Subject::Track(tr.id.0),
                Rect::new(l, ry, (r - l).max(1), self.row_height),
                false,
            );
            for c in clips.iter().filter(|c| {
                c.track == tr.id && c.end >= *vis_ticks.start() && c.start <= *vis_ticks.end()
            }) {
                let cx0 = (self.tick_to_x(track_area, c.start).floor() as i32).max(l);
                let cx1 = (self.tick_to_x(track_area, c.end).ceil() as i32).min(r);
                if cx1 > cx0 {
                    let _ = drawing.add(
                        Subject::Clip(c.id.0),
                        Rect::new(cx0, ry + 3, cx1 - cx0, (self.row_height - 6).max(4)),
                        self.selected_clips.contains(&c.id),
                    );
                }
            }
            for k in keyframes
                .iter()
                .filter(|k| k.track == tr.id && vis_ticks.contains(&k.time))
            {
                let kx = self.tick_to_x(track_area, k.time).round() as i32;
                let _ = drawing.add(
                    Subject::Keyframe(k.id.0),
                    Rect::new(kx - 5, ry + self.row_height / 2 - 5, 11, 11),
                    self.selected_keyframes.contains(&k.id),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_precision_snap_virtualization_and_curves() {
        let mut tl = TimelineState {
            first_tick: 1_i64 << 55,
            pixels_per_tick: 0.5,
            snap_ticks: 1,
            ..Default::default()
        };
        let area = Rect::new(200, 100, 800, 144);
        let t = (1_i64 << 55) + 250;
        let x = tl.tick_to_x(area, t);
        assert_eq!(tl.x_to_tick(area, x), Some(t));
        tl.snap_ticks = 50;
        assert_eq!(tl.x_to_tick(area, x).unwrap().rem_euclid(50), 0);
        assert_eq!(tl.visible_tracks(area, 100_000), 0..4);
        assert_eq!(format_timecode(125_450, 1000), "02:05.450");

        let marker = TimelineMarker {
            id: MarkerId(1),
            time: t + 4,
            label: "Beat".into(),
            color: Color::rgb(250, 200, 80),
        };
        assert_eq!(tl.best_snap(t, &[marker], &[], 10.0), t + 4);
        assert!(!tl.zoom_around(area, f64::NAN, 2.));
        assert!(tl.zoom_around(area, 400.0, 2.0));
        assert_eq!(
            tl.handle_key(Key::Space, false),
            Some(TimelineProposal::TogglePlayback)
        );
        assert_eq!(
            tl.handle_key(Key::ArrowRight, true),
            Some(TimelineProposal::StepFrame(160))
        );

        let k0 = KeyframeSpec {
            id: KeyframeId(1),
            track: TrackId(1),
            time: 0,
            value: 0.0,
            in_tangent: [0.0, 0.0],
            out_tangent: [0.3, 0.5],
            easing: CurveEasing::Bezier,
        };
        let k1 = KeyframeSpec {
            id: KeyframeId(2),
            track: TrackId(1),
            time: 1000,
            value: 1.0,
            in_tangent: [-0.3, -0.2],
            out_tangent: [0.0, 0.0],
            easing: CurveEasing::Bezier,
        };
        let mid = TimelineState::eval_curve(k0, k1, 0.5);
        assert!(mid > 0.4 && mid < 0.8);
    }
}
