//! Application-owned vector icon geometry, styling, pure-Rust SVG path-data
//! parsing, and external icon provider contracts.
//!
//! Lutara deliberately does not bundle thousands of icons or external SVG/XML
//! decoder dependencies. Applications supply vector paths directly (including
//! standard SVG `d` path strings from Lucide, Phosphor, Tabler, Heroicons, or
//! bespoke artwork) or implement [`IconProvider`] to resolve named icons.
use std::collections::HashMap;
use std::sync::Arc;

use crate::Color;

/// Maximum vector operations permitted in a single [`VectorIcon`] to bound
/// CPU rasterization work and memory usage.
pub const MAX_VECTOR_OPS: usize = 256;

/// Maximum byte length accepted by [`VectorIcon::from_svg_path`] to bound
/// parser scanning time on malformed or adversarial path inputs.
pub const MAX_SVG_PATH_BYTES: usize = 32 * 1024;

/// Drawing primitive inside a [`VectorIcon`] in view-box coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VectorOp {
    MoveTo([f32; 2]),
    LineTo([f32; 2]),
    QuadTo {
        ctrl: [f32; 2],
        to: [f32; 2],
    },
    CubicTo {
        c1: [f32; 2],
        c2: [f32; 2],
        to: [f32; 2],
    },
    ArcTo {
        rx: f32,
        ry: f32,
        x_rot_deg: f32,
        large_arc: bool,
        sweep: bool,
        to: [f32; 2],
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
    },
    RoundedRect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
    },
    Close,
}

/// Fill winding rule for closed vector subpaths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FillRule {
    #[default]
    NonZero,
    EvenOdd,
}

/// Stroke endpoint cap style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineCap {
    #[default]
    Round,
    Butt,
    Square,
}

/// How a [`VectorIcon`] is rasterized into an alpha mask.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VectorPaint {
    Stroke {
        width: f32,
        cap: LineCap,
    },
    Fill(FillRule),
    FillAndStroke {
        rule: FillRule,
        width: f32,
        cap: LineCap,
    },
}

impl Default for VectorPaint {
    fn default() -> Self {
        Self::Stroke {
            width: 2.0,
            cap: LineCap::Round,
        }
    }
}

/// Backend-independent vector icon definition owned by the application.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorIcon {
    view_box: [f32; 4],
    ops: Vec<VectorOp>,
    paint: VectorPaint,
    hash: u64,
}

impl VectorIcon {
    /// Start an empty vector icon with view-box `[0, 0, width, height]` and
    /// default 2.0px round stroke.
    pub fn new(width: f32, height: f32) -> Self {
        let w = if width.is_finite() && width > 0.0 {
            width
        } else {
            24.0
        };
        let h = if height.is_finite() && height > 0.0 {
            height
        } else {
            24.0
        };
        let mut icon = Self {
            view_box: [0.0, 0.0, w, h],
            ops: Vec::new(),
            paint: VectorPaint::default(),
            hash: 0,
        };
        icon.rehash();
        icon
    }

    /// Override the `[min_x, min_y, width, height]` coordinate view-box.
    pub fn view_box(mut self, min_x: f32, min_y: f32, width: f32, height: f32) -> Self {
        if min_x.is_finite()
            && min_y.is_finite()
            && width.is_finite()
            && height.is_finite()
            && width > 0.0
            && height > 0.0
        {
            self.view_box = [min_x, min_y, width, height];
            self.rehash();
        }
        self
    }

    /// Render as an outlined stroke with rounded caps.
    pub fn stroke(mut self, width: f32) -> Self {
        let width = sanitize_width(width);
        self.paint = VectorPaint::Stroke {
            width,
            cap: LineCap::Round,
        };
        self.rehash();
        self
    }

    /// Render as an outlined stroke with an explicit cap style.
    pub fn stroke_cap(mut self, width: f32, cap: LineCap) -> Self {
        let width = sanitize_width(width);
        self.paint = VectorPaint::Stroke { width, cap };
        self.rehash();
        self
    }

    /// Render as a solid filled shape using the non-zero winding rule.
    pub fn filled(mut self) -> Self {
        self.paint = VectorPaint::Fill(FillRule::NonZero);
        self.rehash();
        self
    }

    /// Render as a solid filled shape using the even-odd rule (supports holes/cutouts).
    pub fn filled_even_odd(mut self) -> Self {
        self.paint = VectorPaint::Fill(FillRule::EvenOdd);
        self.rehash();
        self
    }

    /// Render both the filled interior and an outer stroke.
    pub fn fill_and_stroke(mut self, width: f32) -> Self {
        let width = sanitize_width(width);
        self.paint = VectorPaint::FillAndStroke {
            rule: FillRule::NonZero,
            width,
            cap: LineCap::Round,
        };
        self.rehash();
        self
    }

    pub fn push(mut self, op: VectorOp) -> Self {
        if self.ops.len() < MAX_VECTOR_OPS && op_is_finite(op) {
            self.ops.push(op);
            self.rehash();
        }
        self
    }

    pub fn move_to(self, x: f32, y: f32) -> Self {
        self.push(VectorOp::MoveTo([x, y]))
    }

    pub fn line_to(self, x: f32, y: f32) -> Self {
        self.push(VectorOp::LineTo([x, y]))
    }

    pub fn quad_to(self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        self.push(VectorOp::QuadTo {
            ctrl: [cx, cy],
            to: [x, y],
        })
    }

    pub fn cubic_to(self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) -> Self {
        self.push(VectorOp::CubicTo {
            c1: [c1x, c1y],
            c2: [c2x, c2y],
            to: [x, y],
        })
    }

    #[allow(clippy::too_many_arguments)] // Preserves SVG arc command signature.
    pub fn arc_to(
        self,
        rx: f32,
        ry: f32,
        x_rot_deg: f32,
        large_arc: bool,
        sweep: bool,
        x: f32,
        y: f32,
    ) -> Self {
        self.push(VectorOp::ArcTo {
            rx,
            ry,
            x_rot_deg,
            large_arc,
            sweep,
            to: [x, y],
        })
    }

    pub fn circle(self, cx: f32, cy: f32, r: f32) -> Self {
        if r.is_finite() && r > 0.0 {
            self.push(VectorOp::Circle { cx, cy, r })
        } else {
            self
        }
    }

    pub fn rounded_rect(self, x: f32, y: f32, w: f32, h: f32, r: f32) -> Self {
        if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 {
            self.push(VectorOp::RoundedRect {
                x,
                y,
                w,
                h,
                r: if r.is_finite() { r.max(0.0) } else { 0.0 },
            })
        } else {
            self
        }
    }

    pub fn close(self) -> Self {
        self.push(VectorOp::Close)
    }

    /// Parse standard SVG path data (`d` attribute: `M/m L/l H/h V/v Q/q T/t C/c S/s A/a Z/z`)
    /// into a bounded [`VectorIcon`] without any external SVG or XML crate.
    ///
    /// Note: This parses vector path geometry only, not full SVG XML documents,
    /// CSS stylesheets, gradients, filters, or embedded images.
    pub fn from_svg_path(view_size: f32, path_data: &str) -> Result<Self, &'static str> {
        if path_data.len() > MAX_SVG_PATH_BYTES {
            return Err("vector path exceeds MAX_SVG_PATH_BYTES");
        }
        let mut icon = Self::new(view_size, view_size);
        let mut parser = PathParser::new(path_data);
        let mut cur = [0.0_f32, 0.0_f32];
        let mut start = [0.0_f32, 0.0_f32];
        let mut last_cubic_ctrl: Option<[f32; 2]> = None;
        let mut last_quad_ctrl: Option<[f32; 2]> = None;
        let mut cmd: Option<u8> = None;

        while !parser.eof() {
            parser.skip_ws_comma();
            if parser.eof() {
                break;
            }
            if let Some(c) = parser.peek_cmd() {
                parser.advance();
                cmd = Some(c);
            }
            let Some(active) = cmd else {
                return Err("expected SVG path command");
            };
            let push_op = |ops: &mut Vec<VectorOp>, op: VectorOp| -> Result<(), &'static str> {
                if ops.len() >= MAX_VECTOR_OPS {
                    return Err("vector path exceeds MAX_VECTOR_OPS");
                }
                if !op_is_finite(op) {
                    return Err("non-finite coordinate in SVG path");
                }
                ops.push(op);
                Ok(())
            };
            match active {
                b'M' | b'm' => {
                    let x = parser.next_number()?;
                    let y = parser.next_number()?;
                    let to = if active == b'm' {
                        [cur[0] + x, cur[1] + y]
                    } else {
                        [x, y]
                    };
                    cur = to;
                    start = to;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                    push_op(&mut icon.ops, VectorOp::MoveTo(to))?;
                    // Subsequent coordinate pairs after M/m are implicit L/l.
                    cmd = Some(if active == b'm' { b'l' } else { b'L' });
                }
                b'L' | b'l' => {
                    let x = parser.next_number()?;
                    let y = parser.next_number()?;
                    let to = if active == b'l' {
                        [cur[0] + x, cur[1] + y]
                    } else {
                        [x, y]
                    };
                    cur = to;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                    push_op(&mut icon.ops, VectorOp::LineTo(to))?;
                }
                b'H' | b'h' => {
                    let x = parser.next_number()?;
                    let to = [if active == b'h' { cur[0] + x } else { x }, cur[1]];
                    cur = to;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                    push_op(&mut icon.ops, VectorOp::LineTo(to))?;
                }
                b'V' | b'v' => {
                    let y = parser.next_number()?;
                    let to = [cur[0], if active == b'v' { cur[1] + y } else { y }];
                    cur = to;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                    push_op(&mut icon.ops, VectorOp::LineTo(to))?;
                }
                b'Q' | b'q' => {
                    let cx = parser.next_number()?;
                    let cy = parser.next_number()?;
                    let x = parser.next_number()?;
                    let y = parser.next_number()?;
                    let (ctrl, to) = if active == b'q' {
                        ([cur[0] + cx, cur[1] + cy], [cur[0] + x, cur[1] + y])
                    } else {
                        ([cx, cy], [x, y])
                    };
                    cur = to;
                    last_quad_ctrl = Some(ctrl);
                    last_cubic_ctrl = None;
                    push_op(&mut icon.ops, VectorOp::QuadTo { ctrl, to })?;
                }
                b'T' | b't' => {
                    let x = parser.next_number()?;
                    let y = parser.next_number()?;
                    let ctrl = last_quad_ctrl
                        .map_or(cur, |prev| [2.0 * cur[0] - prev[0], 2.0 * cur[1] - prev[1]]);
                    let to = if active == b't' {
                        [cur[0] + x, cur[1] + y]
                    } else {
                        [x, y]
                    };
                    cur = to;
                    last_quad_ctrl = Some(ctrl);
                    last_cubic_ctrl = None;
                    push_op(&mut icon.ops, VectorOp::QuadTo { ctrl, to })?;
                }
                b'C' | b'c' => {
                    let x1 = parser.next_number()?;
                    let y1 = parser.next_number()?;
                    let x2 = parser.next_number()?;
                    let y2 = parser.next_number()?;
                    let x = parser.next_number()?;
                    let y = parser.next_number()?;
                    let (c1, c2, to) = if active == b'c' {
                        (
                            [cur[0] + x1, cur[1] + y1],
                            [cur[0] + x2, cur[1] + y2],
                            [cur[0] + x, cur[1] + y],
                        )
                    } else {
                        ([x1, y1], [x2, y2], [x, y])
                    };
                    cur = to;
                    last_cubic_ctrl = Some(c2);
                    last_quad_ctrl = None;
                    push_op(&mut icon.ops, VectorOp::CubicTo { c1, c2, to })?;
                }
                b'S' | b's' => {
                    let x2 = parser.next_number()?;
                    let y2 = parser.next_number()?;
                    let x = parser.next_number()?;
                    let y = parser.next_number()?;
                    let c1 = last_cubic_ctrl
                        .map_or(cur, |prev| [2.0 * cur[0] - prev[0], 2.0 * cur[1] - prev[1]]);
                    let (c2, to) = if active == b's' {
                        ([cur[0] + x2, cur[1] + y2], [cur[0] + x, cur[1] + y])
                    } else {
                        ([x2, y2], [x, y])
                    };
                    cur = to;
                    last_cubic_ctrl = Some(c2);
                    last_quad_ctrl = None;
                    push_op(&mut icon.ops, VectorOp::CubicTo { c1, c2, to })?;
                }
                b'A' | b'a' => {
                    let rx = parser.next_number()?.abs();
                    let ry = parser.next_number()?.abs();
                    let x_rot_deg = parser.next_number()?;
                    let large_arc = parser.next_flag()?;
                    let sweep = parser.next_flag()?;
                    let x = parser.next_number()?;
                    let y = parser.next_number()?;
                    let to = if active == b'a' {
                        [cur[0] + x, cur[1] + y]
                    } else {
                        [x, y]
                    };
                    cur = to;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                    push_op(
                        &mut icon.ops,
                        VectorOp::ArcTo {
                            rx,
                            ry,
                            x_rot_deg,
                            large_arc,
                            sweep,
                            to,
                        },
                    )?;
                }
                b'Z' | b'z' => {
                    cur = start;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                    push_op(&mut icon.ops, VectorOp::Close)?;
                    cmd = None;
                }
                _ => return Err("unsupported SVG path command"),
            }
        }
        if icon.ops.is_empty() {
            return Err("empty SVG path");
        }
        icon.rehash();
        Ok(icon)
    }

    pub fn view_box_rect(&self) -> [f32; 4] {
        self.view_box
    }

    pub fn ops(&self) -> &[VectorOp] {
        &self.ops
    }

    pub fn paint_mode(&self) -> VectorPaint {
        self.paint
    }

    /// Deterministic 64-bit content hash used for bounded raster mask reuse.
    pub fn content_hash(&self) -> u64 {
        self.hash
    }

    fn rehash(&mut self) {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |bytes: &[u8]| {
            for &b in bytes {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for f in self.view_box {
            mix(&f.to_bits().to_le_bytes());
        }
        match self.paint {
            VectorPaint::Stroke { width, cap } => {
                mix(&[1, cap as u8]);
                mix(&width.to_bits().to_le_bytes());
            }
            VectorPaint::Fill(rule) => mix(&[2, rule as u8]),
            VectorPaint::FillAndStroke { rule, width, cap } => {
                mix(&[3, rule as u8, cap as u8]);
                mix(&width.to_bits().to_le_bytes());
            }
        }
        for op in &self.ops {
            match *op {
                VectorOp::MoveTo([x, y]) => {
                    mix(&[10]);
                    mix(&x.to_bits().to_le_bytes());
                    mix(&y.to_bits().to_le_bytes());
                }
                VectorOp::LineTo([x, y]) => {
                    mix(&[11]);
                    mix(&x.to_bits().to_le_bytes());
                    mix(&y.to_bits().to_le_bytes());
                }
                VectorOp::QuadTo { ctrl, to } => {
                    mix(&[12]);
                    for f in [ctrl[0], ctrl[1], to[0], to[1]] {
                        mix(&f.to_bits().to_le_bytes());
                    }
                }
                VectorOp::CubicTo { c1, c2, to } => {
                    mix(&[13]);
                    for f in [c1[0], c1[1], c2[0], c2[1], to[0], to[1]] {
                        mix(&f.to_bits().to_le_bytes());
                    }
                }
                VectorOp::ArcTo {
                    rx,
                    ry,
                    x_rot_deg,
                    large_arc,
                    sweep,
                    to,
                } => {
                    mix(&[14, u8::from(large_arc), u8::from(sweep)]);
                    for f in [rx, ry, x_rot_deg, to[0], to[1]] {
                        mix(&f.to_bits().to_le_bytes());
                    }
                }
                VectorOp::Circle { cx, cy, r } => {
                    mix(&[15]);
                    for f in [cx, cy, r] {
                        mix(&f.to_bits().to_le_bytes());
                    }
                }
                VectorOp::RoundedRect { x, y, w, h, r } => {
                    mix(&[16]);
                    for f in [x, y, w, h, r] {
                        mix(&f.to_bits().to_le_bytes());
                    }
                }
                VectorOp::Close => mix(&[17]),
            }
        }
        self.hash = h;
    }
}

/// Optional hover/focus micro-motion preset for button icons. Zero cost at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconMotion {
    #[default]
    None,
    NudgeRight,
    NudgeLeft,
    NudgeUp,
    NudgeDown,
    Spin90,
    Tilt,
    Pop,
    Ring,
}

/// Per-instance drawing overrides for a vector icon (size, color, stroke, rotation, scale).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconStyle {
    /// Logical icon size in pixels (`0` inherits the container's default icon size).
    pub size: u16,
    /// Optional color override (inherits component ink when `None`).
    pub color: Option<Color>,
    /// Optional stroke-width override in view-box units.
    pub stroke_width: Option<f32>,
    /// Clockwise rotation around the icon center in degrees.
    pub rotation_deg: f32,
    /// Uniform scale around the icon center (`0.25..=2.0`, default `1.0`).
    pub scale: f32,
}

impl Default for IconStyle {
    fn default() -> Self {
        Self::new()
    }
}

impl IconStyle {
    pub const fn new() -> Self {
        Self {
            size: 0,
            color: None,
            stroke_width: None,
            rotation_deg: 0.0,
            scale: 1.0,
        }
    }

    pub const fn size(mut self, pixels: u16) -> Self {
        self.size = pixels;
        self
    }

    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = Some(sanitize_width(width));
        self
    }

    pub fn rotation(mut self, degrees: f32) -> Self {
        self.rotation_deg = if degrees.is_finite() {
            degrees.rem_euclid(360.0)
        } else {
            0.0
        };
        self
    }

    pub fn scale(mut self, factor: f32) -> Self {
        self.scale = if factor.is_finite() {
            factor.clamp(0.25, 2.0)
        } else {
            1.0
        };
        self
    }
}

/// Application-owned icon resolver enabling arbitrary external icon packs
/// (Lucide, Phosphor, Tabler, Heroicons, FontAwesome, bespoke vectors)
/// without bundling icon packs into Lutara.
pub trait IconProvider {
    fn resolve(&self, name: &str) -> Option<Arc<VectorIcon>>;
}

/// Simple application-owned registry mapping icon names to [`VectorIcon`] definitions.
#[derive(Clone, Debug, Default)]
pub struct IconRegistry {
    icons: HashMap<String, Arc<VectorIcon>>,
}

impl IconRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(
        &mut self,
        name: impl Into<String>,
        icon: impl Into<Arc<VectorIcon>>,
    ) -> &mut Self {
        self.icons.insert(name.into(), icon.into());
        self
    }

    pub fn insert_svg_path(
        &mut self,
        name: impl Into<String>,
        view_size: f32,
        path_data: &str,
    ) -> Result<&mut Self, &'static str> {
        let icon = VectorIcon::from_svg_path(view_size, path_data)?;
        self.icons.insert(name.into(), Arc::new(icon));
        Ok(self)
    }

    pub fn len(&self) -> usize {
        self.icons.len()
    }

    pub fn is_empty(&self) -> bool {
        self.icons.is_empty()
    }
}

impl IconProvider for IconRegistry {
    fn resolve(&self, name: &str) -> Option<Arc<VectorIcon>> {
        self.icons.get(name).cloned()
    }
}

fn sanitize_width(width: f32) -> f32 {
    if width.is_finite() {
        width.clamp(0.25, 12.0)
    } else {
        2.0
    }
}

fn op_is_finite(op: VectorOp) -> bool {
    match op {
        VectorOp::MoveTo(p) | VectorOp::LineTo(p) => p[0].is_finite() && p[1].is_finite(),
        VectorOp::QuadTo { ctrl, to } => {
            ctrl[0].is_finite() && ctrl[1].is_finite() && to[0].is_finite() && to[1].is_finite()
        }
        VectorOp::CubicTo { c1, c2, to } => {
            c1[0].is_finite()
                && c1[1].is_finite()
                && c2[0].is_finite()
                && c2[1].is_finite()
                && to[0].is_finite()
                && to[1].is_finite()
        }
        VectorOp::ArcTo {
            rx,
            ry,
            x_rot_deg,
            to,
            ..
        } => {
            rx.is_finite()
                && ry.is_finite()
                && x_rot_deg.is_finite()
                && to[0].is_finite()
                && to[1].is_finite()
        }
        VectorOp::Circle { cx, cy, r } => cx.is_finite() && cy.is_finite() && r.is_finite(),
        VectorOp::RoundedRect { x, y, w, h, r } => {
            x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite() && r.is_finite()
        }
        VectorOp::Close => true,
    }
}

struct PathParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> PathParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    fn eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn skip_ws_comma(&mut self) {
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_whitespace() || b == b',' {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek_cmd(&self) -> Option<u8> {
        let b = *self.bytes.get(self.pos)?;
        if matches!(
            b,
            b'M' | b'm'
                | b'L'
                | b'l'
                | b'H'
                | b'h'
                | b'V'
                | b'v'
                | b'Q'
                | b'q'
                | b'T'
                | b't'
                | b'C'
                | b'c'
                | b'S'
                | b's'
                | b'A'
                | b'a'
                | b'Z'
                | b'z'
        ) {
            Some(b)
        } else {
            None
        }
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn next_flag(&mut self) -> Result<bool, &'static str> {
        self.skip_ws_comma();
        let b = *self
            .bytes
            .get(self.pos)
            .ok_or("unexpected end in SVG arc flag")?;
        self.pos += 1;
        match b {
            b'0' => Ok(false),
            b'1' => Ok(true),
            _ => Err("invalid SVG arc flag"),
        }
    }

    fn next_number(&mut self) -> Result<f32, &'static str> {
        self.skip_ws_comma();
        let start = self.pos;
        if self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'+' | b'-') {
            self.pos += 1;
        }
        let mut has_digit = false;
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
            has_digit = true;
            self.pos += 1;
        }
        if self.pos < self.bytes.len() && self.bytes[self.pos] == b'.' {
            self.pos += 1;
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                has_digit = true;
                self.pos += 1;
            }
        }
        if !has_digit {
            return Err("expected coordinate number in SVG path");
        }
        if self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'e' | b'E') {
            let exp_pos = self.pos;
            self.pos += 1;
            if self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'+' | b'-') {
                self.pos += 1;
            }
            let mut exp_digits = false;
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                exp_digits = true;
                self.pos += 1;
            }
            if !exp_digits {
                self.pos = exp_pos;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid UTF-8 in SVG path")?;
        let v: f32 = s.parse().map_err(|_| "invalid float in SVG path")?;
        if v.is_finite() {
            Ok(v)
        } else {
            Err("non-finite float in SVG path")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_path_parser_handles_standard_commands_and_registry() {
        // Lucide-style home icon path data
        let home = VectorIcon::from_svg_path(
            24.0,
            "M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1z",
        )
        .unwrap();
        assert!(home.ops().len() >= 10);
        assert_ne!(home.content_hash(), 0);

        // Smooth cubic + quadratic + compact negative coordinates
        let wave = VectorIcon::from_svg_path(24.0, "M2 12c2-6 6-6 8 0s6 6 8 0Q20 8 22 12T24 12")
            .unwrap()
            .stroke_cap(1.75, LineCap::Butt);
        assert_eq!(wave.ops().len(), 5);

        let mut reg = IconRegistry::new();
        reg.insert("home", home.clone());
        reg.insert_svg_path("bolt", 24.0, "M13 2L3 14h7l-1 8 10-12h-7z")
            .unwrap();
        assert_eq!(reg.len(), 2);
        assert!(reg.resolve("home").is_some());
        assert!(reg.resolve("bolt").is_some());
        assert!(reg.resolve("missing").is_none());

        // Reject invalid / empty input deterministically
        assert!(VectorIcon::from_svg_path(24.0, "").is_err());
        assert!(VectorIcon::from_svg_path(24.0, "X 1 2").is_err());
    }
}
