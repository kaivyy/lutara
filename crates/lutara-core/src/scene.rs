/// Integer pixel coordinates at scale 1, with exclusive right and bottom edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            left: x,
            top: y,
            right: x.saturating_add(if width > 0 { width } else { 0 }),
            bottom: y.saturating_add(if height > 0 { height } else { 0 }),
        }
    }

    /// Left, top, exclusive right, and exclusive bottom in scene coordinates.
    pub const fn edges(self) -> [i32; 4] {
        [self.left, self.top, self.right, self.bottom]
    }

    pub fn intersect(self, other: Self) -> Option<Self> {
        let result = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (result.left < result.right && result.top < result.bottom).then_some(result)
    }

    pub fn contains(self, x: i32, y: i32) -> bool {
        self.left <= x && x < self.right && self.top <= y && y < self.bottom
    }

    pub(crate) fn inset(self, padding: i32) -> Self {
        Self {
            left: self.left.saturating_add(padding),
            top: self.top.saturating_add(padding),
            right: self.right.saturating_sub(padding),
            bottom: self.bottom.saturating_sub(padding),
        }
    }
}

/// Straight-alpha RGBA in the screenshot's 8-bit color space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl Color {
    pub fn opacity(self, amount: u8) -> Self {
        Self(
            self.0,
            self.1,
            self.2,
            ((u16::from(self.3) * u16::from(amount) + 127) / 255) as u8,
        )
    }

    /// Straight RGBA interpolation in screenshot space. 255 reaches the target.
    pub fn mix(self, to: Self, amount: u8) -> Self {
        let t = u16::from(amount);
        let mix = |a: u8, b: u8| ((u16::from(a) * (255 - t) + u16::from(b) * t + 127) / 255) as u8;
        Self(
            mix(self.0, to.0),
            mix(self.1, to.1),
            mix(self.2, to.2),
            mix(self.3, to.3),
        )
    }
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b, 255)
    }

    /// Relative WCAG 2.x luminance for the sRGB channels in `0.0..=1.0`.
    pub fn luminance(self) -> f32 {
        let lin = |c: u8| {
            let s = f32::from(c) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.0) + 0.7152 * lin(self.1) + 0.0722 * lin(self.2)
    }

    /// WCAG 2.x contrast ratio in `1.0..=21.0` between two opaque colors.
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// Decode sRGB 8-bit RGB channels to linear-light `[0.0..=1.0]`.
    pub fn to_linear_rgb(self) -> [f32; 3] {
        let decode = |c: u8| {
            let s = f32::from(c) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        [decode(self.0), decode(self.1), decode(self.2)]
    }

    /// Encode linear-light `[0.0..=1.0]` RGB channels to 8-bit sRGB with given alpha.
    pub fn from_linear_rgb(rgb: [f32; 3], alpha: u8) -> Self {
        let encode = |v: f32| {
            let c = if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let s = if c <= 0.0031308 {
                c * 12.92
            } else {
                1.055 * c.powf(1.0 / 2.4) - 0.055
            };
            (s * 255.0).round().clamp(0.0, 255.0) as u8
        };
        Self(encode(rgb[0]), encode(rgb[1]), encode(rgb[2]), alpha)
    }

    pub const TRANSPARENT: Self = Self(0, 0, 0, 0);
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    pub const RED: Self = Self::rgb(255, 0, 0);
    pub const ORANGE: Self = Self::rgb(255, 165, 0);
    pub const AMBER: Self = Self::rgb(245, 158, 11);
    pub const YELLOW: Self = Self::rgb(255, 255, 0);
    pub const LIME: Self = Self::rgb(0, 255, 0);
    pub const GREEN: Self = Self::rgb(0, 128, 0);
    pub const EMERALD: Self = Self::rgb(16, 185, 129);
    pub const TEAL: Self = Self::rgb(0, 128, 128);
    pub const CYAN: Self = Self::rgb(0, 255, 255);
    pub const AQUA: Self = Self::rgb(0, 255, 255);
    pub const SKY: Self = Self::rgb(14, 165, 233);
    pub const BLUE: Self = Self::rgb(0, 0, 255);
    pub const INDIGO: Self = Self::rgb(75, 0, 130);
    pub const VIOLET: Self = Self::rgb(238, 130, 238);
    pub const PURPLE: Self = Self::rgb(128, 0, 128);
    pub const FUCHSIA: Self = Self::rgb(255, 0, 255);
    pub const MAGENTA: Self = Self::rgb(255, 0, 255);
    pub const PINK: Self = Self::rgb(255, 192, 203);
    pub const ROSE: Self = Self::rgb(244, 63, 94);
    pub const GRAY: Self = Self::rgb(128, 128, 128);
    pub const SLATE: Self = Self::rgb(100, 116, 139);
    pub const ZINC: Self = Self::rgb(113, 113, 122);
    pub const NEUTRAL: Self = Self::rgb(115, 115, 115);
    pub const STONE: Self = Self::rgb(120, 113, 108);
    pub const SILVER: Self = Self::rgb(192, 192, 192);
    pub const GOLD: Self = Self::rgb(255, 215, 0);
    pub const CORAL: Self = Self::rgb(255, 127, 80);
    pub const CRIMSON: Self = Self::rgb(220, 20, 60);
    pub const NAVY: Self = Self::rgb(0, 0, 128);
    pub const OLIVE: Self = Self::rgb(128, 128, 0);
    pub const MAROON: Self = Self::rgb(128, 0, 0);

    /// Construct an opaque color from a `0xRRGGBB` hex integer at compile time.
    pub const fn from_rgb_hex(hex: u32) -> Self {
        Self(
            ((hex >> 16) & 0xFF) as u8,
            ((hex >> 8) & 0xFF) as u8,
            (hex & 0xFF) as u8,
            255,
        )
    }

    /// Construct a color with alpha from a `0xRRGGBBAA` hex integer at compile time.
    pub const fn from_rgba_hex(hex: u32) -> Self {
        Self(
            ((hex >> 24) & 0xFF) as u8,
            ((hex >> 16) & 0xFF) as u8,
            ((hex >> 8) & 0xFF) as u8,
            (hex & 0xFF) as u8,
        )
    }

    /// Parse a CSS hex string (`#RGB`, `#RGBA` such as `#0000`, `#RRGGBB`, or `#RRGGBBAA`,
    /// with or without a leading `#`). Evaluable at compile time with zero heap allocation.
    pub const fn hex(input: &str) -> Option<Self> {
        const fn nibble(b: u8) -> Option<u8> {
            match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                b'A'..=b'F' => Some(b - b'A' + 10),
                _ => None,
            }
        }
        const fn byte2(hi: u8, lo: u8) -> Option<u8> {
            match (nibble(hi), nibble(lo)) {
                (Some(h), Some(l)) => Some((h << 4) | l),
                _ => None,
            }
        }
        let b = input.as_bytes();
        let (mut lo, mut hi) = (0usize, b.len());
        while lo < hi && b[lo].is_ascii_whitespace() {
            lo += 1;
        }
        while hi > lo && b[hi - 1].is_ascii_whitespace() {
            hi -= 1;
        }
        if lo < hi && b[lo] == b'#' {
            lo += 1;
        }
        let len = hi - lo;
        match len {
            3 => match (nibble(b[lo]), nibble(b[lo + 1]), nibble(b[lo + 2])) {
                (Some(r), Some(g), Some(bl)) => Some(Self(r * 17, g * 17, bl * 17, 255)),
                _ => None,
            },
            4 => match (
                nibble(b[lo]),
                nibble(b[lo + 1]),
                nibble(b[lo + 2]),
                nibble(b[lo + 3]),
            ) {
                (Some(r), Some(g), Some(bl), Some(a)) => {
                    Some(Self(r * 17, g * 17, bl * 17, a * 17))
                }
                _ => None,
            },
            6 => match (
                byte2(b[lo], b[lo + 1]),
                byte2(b[lo + 2], b[lo + 3]),
                byte2(b[lo + 4], b[lo + 5]),
            ) {
                (Some(r), Some(g), Some(bl)) => Some(Self(r, g, bl, 255)),
                _ => None,
            },
            8 => match (
                byte2(b[lo], b[lo + 1]),
                byte2(b[lo + 2], b[lo + 3]),
                byte2(b[lo + 4], b[lo + 5]),
                byte2(b[lo + 6], b[lo + 7]),
            ) {
                (Some(r), Some(g), Some(bl), Some(a)) => Some(Self(r, g, bl, a)),
                _ => None,
            },
            _ => None,
        }
    }

    /// Look up a standard CSS or Tailwind color name (ASCII case-insensitive, e.g. `"red"`,
    /// `"blue"`, `"transparent"`, `"emerald"`, `"amber"`, `"rose"`, `"gold"`, `"crimson"`).
    /// Evaluable at compile time with zero heap allocation.
    pub const fn named(input: &str) -> Option<Self> {
        const fn eq_icase(slice: &[u8], lo: usize, hi: usize, pat: &[u8]) -> bool {
            if hi - lo != pat.len() {
                return false;
            }
            let mut i = 0;
            while i < pat.len() {
                if slice[lo + i].to_ascii_lowercase() != pat[i] {
                    return false;
                }
                i += 1;
            }
            true
        }
        const TABLE: &[(&[u8], Color)] = &[
            (b"transparent", Color::TRANSPARENT),
            (b"black", Color::BLACK),
            (b"white", Color::WHITE),
            (b"red", Color::RED),
            (b"orange", Color::ORANGE),
            (b"amber", Color::AMBER),
            (b"yellow", Color::YELLOW),
            (b"lime", Color::LIME),
            (b"green", Color::GREEN),
            (b"emerald", Color::EMERALD),
            (b"teal", Color::TEAL),
            (b"cyan", Color::CYAN),
            (b"aqua", Color::AQUA),
            (b"sky", Color::SKY),
            (b"blue", Color::BLUE),
            (b"indigo", Color::INDIGO),
            (b"violet", Color::VIOLET),
            (b"purple", Color::PURPLE),
            (b"rebeccapurple", Color::rgb(102, 51, 153)),
            (b"fuchsia", Color::FUCHSIA),
            (b"magenta", Color::MAGENTA),
            (b"pink", Color::PINK),
            (b"rose", Color::ROSE),
            (b"gray", Color::GRAY),
            (b"grey", Color::GRAY),
            (b"slate", Color::SLATE),
            (b"zinc", Color::ZINC),
            (b"neutral", Color::NEUTRAL),
            (b"stone", Color::STONE),
            (b"silver", Color::SILVER),
            (b"gold", Color::GOLD),
            (b"coral", Color::CORAL),
            (b"crimson", Color::CRIMSON),
            (b"navy", Color::NAVY),
            (b"olive", Color::OLIVE),
            (b"maroon", Color::MAROON),
            (b"brown", Color::rgb(165, 42, 42)),
            (b"ivory", Color::rgb(255, 255, 240)),
            (b"beige", Color::rgb(245, 245, 220)),
            (b"turquoise", Color::rgb(64, 224, 208)),
            (b"salmon", Color::rgb(250, 128, 114)),
            (b"tomato", Color::rgb(255, 99, 71)),
            (b"plum", Color::rgb(221, 160, 221)),
            (b"orchid", Color::rgb(218, 112, 214)),
            (b"khaki", Color::rgb(240, 230, 140)),
            (b"lavender", Color::rgb(230, 230, 250)),
            (b"mint", Color::rgb(16, 185, 129)),
            (b"charcoal", Color::rgb(24, 24, 27)),
        ];
        let b = input.as_bytes();
        let (mut lo, mut hi) = (0usize, b.len());
        while lo < hi && b[lo].is_ascii_whitespace() {
            lo += 1;
        }
        while hi > lo && b[hi - 1].is_ascii_whitespace() {
            hi -= 1;
        }
        let mut idx = 0;
        while idx < TABLE.len() {
            let (name, col) = TABLE[idx];
            if eq_icase(b, lo, hi, name) {
                return Some(col);
            }
            idx += 1;
        }
        None
    }

    /// Compile-time parser accepting hex strings (`#000`, `#0000`, `#ff3b30`, `#3b82f680`)
    /// and standard CSS/Tailwind color names (`"red"`, `"blue"`, `"transparent"`, etc.).
    /// Powers the zero-cost [`crate::color!`] macro.
    pub const fn parse_const(input: &str) -> Option<Self> {
        if let Some(c) = Self::named(input) {
            return Some(c);
        }
        Self::hex(input)
    }

    /// Parse any CSS-style color string without panicking: named colors (`"red"`, `"transparent"`),
    /// hex (`"#000"`, `"#0000"`, `"#3b82f6"`, `"#3b82f680"`), `rgb(r, g, b)`, or
    /// `rgba(r, g, b, a)` (where `a` accepts either `0.0..=1.0` float or `0..=255` integer).
    pub fn parse(input: &str) -> Option<Self> {
        if let Some(c) = Self::parse_const(input) {
            return Some(c);
        }
        let s = input.trim();
        let (is_rgba, body) = if let Some(inner) = s
            .strip_prefix("rgba(")
            .or_else(|| s.strip_prefix("RGBA("))
            .and_then(|t| t.strip_suffix(')'))
        {
            (true, inner)
        } else {
            let inner = s
                .strip_prefix("rgb(")
                .or_else(|| s.strip_prefix("RGB("))
                .and_then(|t| t.strip_suffix(')'))?;
            (false, inner)
        };
        let mut parts = body.split(',').map(str::trim);
        let r: u8 = parts.next()?.parse().ok()?;
        let g: u8 = parts.next()?.parse().ok()?;
        let b: u8 = parts.next()?.parse().ok()?;
        let a = if is_rgba {
            let raw = parts.next()?;
            if raw.contains('.') {
                let f: f32 = raw.parse().ok()?;
                if !f.is_finite() || !(0.0..=1.0).contains(&f) {
                    return None;
                }
                (f * 255.0).round() as u8
            } else {
                raw.parse::<u8>().ok()?
            }
        } else {
            255
        };
        if parts.next().is_some() {
            return None;
        }
        Some(Self(r, g, b, a))
    }

    /// Parse a color string, returning `fallback` if invalid (never panics).
    pub fn parse_or(input: &str, fallback: Self) -> Self {
        Self::parse(input).unwrap_or(fallback)
    }
}

impl std::str::FromStr for Color {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or("invalid color literal")
    }
}

/// Compile-time validated color literal supporting named colors (`"red"`, `"blue"`,
/// `"transparent"`, `"emerald"`, ...) and CSS hex strings (`"#000"`, `"#0000"`, `"#ff3b30"`,
/// `"#3b82f680"`). Evaluates to a `const Color` with zero runtime overhead and turns typos
/// into immediate compile errors.
#[macro_export]
macro_rules! color {
    ($s:literal) => {{
        const __LUTARA_COLOR: $crate::Color = match $crate::Color::parse_const($s) {
            Some(c) => c,
            None => panic!(
                "invalid Lutara color literal (expected CSS/Tailwind name like \"red\" or hex like \"#0000\", \"#fff\", \"#3b82f6\", \"#3b82f680\")"
            ),
        };
        __LUTARA_COLOR
    }};
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gradient {
    Horizontal(Color, Color),
    Vertical(Color, Color),
    /// From the center to the inscribed ellipse.
    Radial(Color, Color),
}

/// Category of bounded framework effect limit encountered during scene or UI assembly.
/// Contains no user text or sensitive values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectLimit {
    CardAccentLayers,
    SceneAccents,
    SceneImages,
    ForegroundBlurNesting,
    ForegroundBlurBudget,
    BackdropBudget,
    AccentInvalid,
    CustomShaderBudget,
    CustomShaderInvalid,
    ExternalSurfaceBudget,
}

/// Deterministic handling applied when an effect hits a resource or validity limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectOutcome {
    Rejected,
    Omitted,
    Fallback,
}

/// Lightweight, allocation-free-by-default diagnostic record for bounded effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectDiagnostic {
    pub limit: EffectLimit,
    pub outcome: EffectOutcome,
    pub requested: u32,
    pub capacity: u32,
}

pub enum Effect {
    Accent(Box<crate::accent::Field>),
    Gradient(Gradient),
    Shadow(u8),
    Border(u8),
    Ramp(crate::MultiGradient),
    Backdrop(crate::BackdropBlur, Option<crate::fx::BackdropOptics>),
    LayerBegin(u8),
    LayerEnd,
    CustomShader(Box<crate::shader::CustomMaterial>),
    ExternalSurface(Box<crate::interop::ExternalSurface>),
}

pub enum Paint {
    Effect {
        bounds: Rect,
        visible: Rect,
        radius: u8,
        color: Color,
        effect: Effect,
    },
    Image {
        bounds: Rect,
        visible: Rect,
        image: crate::RgbaImage,
    },
    Solid(Rect, Color),
    Rounded {
        bounds: Rect,
        visible: Rect,
        radius: u8,
        color: Color,
    },
    Mask {
        bounds: Rect,
        clip: Rect,
        scale: f32,
        color: Color,
        coverage: std::sync::Arc<[u8]>,
    },
}

/// Maximum number of bounded GPU/CPU spatial translation groups per scene (`EXP-3`).
/// Slot `0` is reserved for the unshifted root identity group.
pub const MAX_SPATIAL_GROUPS: usize = 64;

/// Bounded spatial translation and optional logical clip rectangle for `O(1)` scrolling (`EXP-3`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpatialGroup {
    /// Logical translation offset `(dx, dy)` applied to commands belonging to this group.
    pub offset: [i32; 2],
    /// Optional logical clip rectangle in viewport coordinates.
    pub clip: Option<Rect>,
}

/// Commands are composited in insertion order. Glass filters prior pixels before tinting.
#[derive(Default)]
pub struct Scene {
    #[cfg(feature = "viewport-3d")]
    pub(crate) viewports: Vec<crate::viewport::Placement>,
    pub(crate) accents: u8,
    pub(crate) custom_shaders: u8,
    pub(crate) external_surfaces: u8,
    pub(crate) active_spatial: u8,
    pub(crate) motion: Vec<(usize, usize, Option<u8>)>,
    image_bytes: usize,
    blur_layer_open: bool,
    diagnostics: Option<Vec<EffectDiagnostic>>,
    spatial_groups: Option<Vec<SpatialGroup>>,
    paint_spatial: Option<Vec<u8>>,
    pub(crate) paint: Vec<Paint>,
}

impl Scene {
    /// Maximum number of local analytic accents admitted per scene.
    pub const MAX_ACCENTS: usize = 64;

    /// Clear all recorded commands while retaining allocated capacity for warm-frame reuse.
    pub fn clear(&mut self) {
        #[cfg(feature = "viewport-3d")]
        self.viewports.clear();
        self.accents = 0;
        self.custom_shaders = 0;
        self.external_surfaces = 0;
        self.active_spatial = 0;
        self.motion.clear();
        self.image_bytes = 0;
        self.blur_layer_open = false;
        if let Some(d) = &mut self.diagnostics {
            d.clear();
        }
        if let Some(g) = &mut self.spatial_groups {
            g.clear();
        }
        if let Some(ids) = &mut self.paint_spatial {
            ids.clear();
        }
        self.paint.clear();
    }

    /// Release excess retained capacity after transient scene spikes.
    pub fn trim_to_fit(&mut self) {
        #[cfg(feature = "viewport-3d")]
        self.viewports.shrink_to_fit();
        self.motion.shrink_to_fit();
        if let Some(d) = &mut self.diagnostics {
            if d.is_empty() {
                self.diagnostics = None;
            } else {
                d.shrink_to_fit();
            }
        }
        if let Some(g) = &mut self.spatial_groups {
            if g.is_empty() {
                self.spatial_groups = None;
            } else {
                g.shrink_to_fit();
            }
        }
        if let Some(ids) = &mut self.paint_spatial {
            if ids.is_empty() {
                self.paint_spatial = None;
            } else {
                ids.shrink_to_fit();
            }
        }
        self.paint.shrink_to_fit();
    }

    pub(crate) fn push_paint(&mut self, cmd: Paint) {
        if self.active_spatial != 0 {
            let ids = self
                .paint_spatial
                .get_or_insert_with(|| vec![0u8; self.paint.len()]);
            if ids.len() < self.paint.len() {
                ids.resize(self.paint.len(), 0);
            }
            ids.push(self.active_spatial);
        } else if let Some(ids) = &mut self.paint_spatial
            && !ids.is_empty()
        {
            if ids.len() < self.paint.len() {
                ids.resize(self.paint.len(), 0);
            }
            ids.push(0);
        }
        self.paint.push(cmd);
    }

    /// Begin a bounded spatial translation group (`1..MAX_SPATIAL_GROUPS`) so translation-only
    /// scrolling updates only a compact 32-byte GPU node instead of re-uploading scene geometry.
    /// Returns the assigned group slot (`1..64`), or `None` when the 63 non-root slots are full.
    pub fn begin_spatial_group(&mut self, dx: i32, dy: i32, clip: Option<Rect>) -> Option<u8> {
        let groups = self
            .spatial_groups
            .get_or_insert_with(|| vec![SpatialGroup::default()]);
        if groups.is_empty() {
            groups.push(SpatialGroup::default());
        }
        if groups.len() >= MAX_SPATIAL_GROUPS {
            // Reset active_spatial so overflowed primitives fall back to the root group.
            self.active_spatial = 0;
            return None;
        }
        let id = groups.len() as u8;
        groups.push(SpatialGroup {
            offset: [dx, dy],
            clip,
        });
        self.active_spatial = id;
        Some(id)
    }

    /// Return subsequent scene commands to the root unshifted spatial group (`0`).
    pub fn end_spatial_group(&mut self) {
        self.active_spatial = 0;
    }

    /// Update the logical translation `(dx, dy)` of an existing spatial group in place without
    /// rebuilding the scene's paint commands (`EXP-3`).
    pub fn set_spatial_offset(&mut self, group: u8, dx: i32, dy: i32) -> bool {
        if group == 0 {
            return false;
        }
        if let Some(groups) = &mut self.spatial_groups
            && let Some(slot) = groups.get_mut(usize::from(group))
        {
            slot.offset = [dx, dy];
            return true;
        }
        false
    }

    /// Registered spatial groups (`&[]` with zero allocation when unused).
    pub fn spatial_groups(&self) -> &[SpatialGroup] {
        self.spatial_groups.as_deref().unwrap_or(&[])
    }

    /// Per-command spatial group IDs (`&[]` when no spatial groups were opened).
    pub(crate) fn paint_spatial_ids(&self) -> &[u8] {
        self.paint_spatial.as_deref().unwrap_or(&[])
    }

    /// Number of local accents currently emitted in this scene.
    pub fn accent_count(&self) -> usize {
        usize::from(self.accents)
    }

    /// Remaining local accent capacity in this scene.
    pub fn remaining_accents(&self) -> usize {
        Self::MAX_ACCENTS.saturating_sub(usize::from(self.accents))
    }

    /// Number of bounded custom shader materials admitted in this scene.
    pub fn custom_shader_count(&self) -> usize {
        usize::from(self.custom_shaders)
    }

    /// Number of external interop surfaces admitted in this scene.
    pub fn external_surface_count(&self) -> usize {
        usize::from(self.external_surfaces)
    }

    /// Emit a bounded custom fragment-shader material in painter order with explicit CPU fallback.
    pub fn custom_material(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        material: crate::shader::CustomMaterial,
    ) -> bool {
        let Some(visible) = bounds.intersect(clip) else {
            return false;
        };
        if usize::from(self.custom_shaders) >= crate::shader::MAX_CUSTOM_SHADERS_PER_SCENE {
            self.record_diagnostic(EffectDiagnostic {
                limit: EffectLimit::CustomShaderBudget,
                outcome: EffectOutcome::Fallback,
                requested: u32::from(self.custom_shaders) + 1,
                capacity: crate::shader::MAX_CUSTOM_SHADERS_PER_SCENE as u32,
            });
            if let Some(grad) = material.fallback_gradient {
                self.gradient(bounds, clip, radius, grad);
            } else {
                self.rounded_rect(bounds, clip, radius, material.fallback);
            }
            return false;
        }
        self.custom_shaders += 1;
        let fallback = material.fallback;
        self.push_paint(Paint::Effect {
            bounds,
            visible,
            radius,
            color: fallback,
            effect: Effect::CustomShader(Box::new(material)),
        });
        true
    }

    /// Emit a capability-checked external engine surface placement in painter order.
    pub fn external_surface(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        surface: crate::interop::ExternalSurface,
    ) -> bool {
        let Some(visible) = bounds.intersect(clip) else {
            return false;
        };
        if usize::from(self.external_surfaces) >= crate::interop::MAX_EXTERNAL_SURFACES {
            self.record_diagnostic(EffectDiagnostic {
                limit: EffectLimit::ExternalSurfaceBudget,
                outcome: EffectOutcome::Rejected,
                requested: u32::from(self.external_surfaces) + 1,
                capacity: crate::interop::MAX_EXTERNAL_SURFACES as u32,
            });
            return false;
        }
        self.external_surfaces += 1;
        self.push_paint(Paint::Effect {
            bounds,
            visible,
            radius,
            color: Color::rgb(18, 22, 28),
            effect: Effect::ExternalSurface(Box::new(surface)),
        });
        true
    }

    /// Demand-driven bounded diagnostics for rejected, omitted, or fallback effects.
    /// Empty (with zero heap allocation) when all effects fit within limits.
    pub fn effect_diagnostics(&self) -> &[EffectDiagnostic] {
        self.diagnostics.as_deref().unwrap_or(&[])
    }

    /// Total number of ordered paint commands queued for CPU or GPU rasterization.
    pub fn command_count(&self) -> usize {
        self.paint.len()
    }

    pub(crate) fn record_diagnostic(&mut self, diagnostic: EffectDiagnostic) {
        let log = self.diagnostics.get_or_insert_with(Vec::new);
        if log.len() < 32 {
            log.push(diagnostic);
        }
    }

    /// Begin an isolated foreground blur layer around subsequent commands until
    /// [`Self::end_foreground_blur`]. Nested layers are rejected deterministically.
    pub fn begin_foreground_blur(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        blur: u8,
    ) -> bool {
        let blur = blur.min(32);
        if blur == 0 {
            return false;
        }
        if self.blur_layer_open {
            self.record_diagnostic(EffectDiagnostic {
                limit: EffectLimit::ForegroundBlurNesting,
                outcome: EffectOutcome::Fallback,
                requested: 2,
                capacity: 1,
            });
            return false;
        }
        let Some(visible) = bounds.intersect(clip) else {
            return false;
        };
        self.blur_layer_open = true;
        self.push_paint(Paint::Effect {
            bounds,
            visible,
            radius,
            color: Color(0, 0, 0, 0),
            effect: Effect::LayerBegin(blur),
        });
        true
    }

    /// Close the active foreground blur layer opened by [`Self::begin_foreground_blur`].
    pub fn end_foreground_blur(&mut self) {
        if !self.blur_layer_open {
            return;
        }
        self.blur_layer_open = false;
        self.push_paint(Paint::Effect {
            bounds: Rect::new(0, 0, 0, 0),
            visible: Rect::new(0, 0, 0, 0),
            radius: 0,
            color: Color(0, 0, 0, 0),
            effect: Effect::LayerEnd,
        });
    }
    pub fn multi_gradient(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        fill: crate::MultiGradient,
    ) {
        self.effect(bounds, clip, radius, fill.stops()[0].1, Effect::Ramp(fill));
    }
    pub fn backdrop(&mut self, bounds: Rect, clip: Rect, radius: u8, blur: crate::BackdropBlur) {
        if blur.radius == 0 && blur.contrast == 100 && blur.saturation == 100 {
            if blur.tint.3 != 0 {
                self.rounded_rect(bounds, clip, radius, blur.tint);
            }
            return;
        }
        self.effect(
            bounds,
            clip,
            radius,
            blur.tint,
            Effect::Backdrop(blur, None),
        );
    }
    pub fn liquid_glass(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        glass: crate::LiquidGlass,
    ) {
        let effect = Effect::Backdrop(
            glass.frost,
            Some(crate::fx::BackdropOptics::Liquid(glass.optics)),
        );
        if glass.optics.tail_blend > 0 && bounds.intersect(bounds).is_some() {
            let cx = bounds.left.saturating_add(bounds.right) / 2;
            let cy = bounds.top.saturating_add(bounds.bottom) / 2;
            let half_min =
                ((bounds.right - bounds.left).min(bounds.bottom - bounds.top) / 2).max(1);
            let r_ext = half_min.saturating_add(i32::from(glass.optics.tail_blend) / 2 + 2);
            let tx = cx.saturating_add(i32::from(glass.optics.tail_x));
            let ty = cy.saturating_add(i32::from(glass.optics.tail_y));
            let outer = Rect {
                left: bounds.left.min(tx.saturating_sub(r_ext)),
                top: bounds.top.min(ty.saturating_sub(r_ext)),
                right: bounds.right.max(tx.saturating_add(r_ext)),
                bottom: bounds.bottom.max(ty.saturating_add(r_ext)),
            };
            if let Some(visible) = outer.intersect(clip) {
                self.push_paint(Paint::Effect {
                    bounds,
                    visible,
                    radius,
                    color: glass.frost.tint,
                    effect,
                });
            }
            return;
        }
        self.effect(bounds, clip, radius, glass.frost.tint, effect);
    }
    pub fn fluted_glass(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        glass: crate::FlutedGlass,
    ) {
        self.effect(
            bounds,
            clip,
            radius,
            glass.frost.tint,
            Effect::Backdrop(
                glass.frost,
                Some(crate::fx::BackdropOptics::Fluted(glass.optics)),
            ),
        );
    }
    fn effect(&mut self, bounds: Rect, clip: Rect, radius: u8, color: Color, effect: Effect) {
        if let Some(visible) = bounds.intersect(clip) {
            self.push_paint(Paint::Effect {
                bounds,
                visible,
                radius,
                color,
                effect,
            });
        }
    }
    pub fn gradient(&mut self, bounds: Rect, clip: Rect, radius: u8, gradient: Gradient) {
        let color = match gradient {
            Gradient::Horizontal(c, _) | Gradient::Vertical(c, _) | Gradient::Radial(c, _) => c,
        };
        self.effect(bounds, clip, radius, color, Effect::Gradient(gradient));
    }

    /// Soft edge falloff around a rounded silhouette, in logical pixels.
    pub fn shadow(&mut self, bounds: Rect, clip: Rect, radius: u8, softness: u8, color: Color) {
        if softness == 0 || color.3 == 0 || bounds.intersect(bounds).is_none() {
            return;
        }
        let blur = i32::from(softness);
        let outer = Rect {
            left: bounds.left.saturating_sub(blur),
            top: bounds.top.saturating_sub(blur),
            right: bounds.right.saturating_add(blur),
            bottom: bounds.bottom.saturating_add(blur),
        };
        if let Some(visible) = outer.intersect(clip) {
            self.push_paint(Paint::Effect {
                bounds,
                visible,
                radius,
                color,
                effect: Effect::Shadow(softness),
            });
        }
    }
    /// Hollow anti-aliased rounded border stroke in logical pixels (`width` clamped to `1..=8`).
    /// Composites cleanly over transparent surfaces, `BackdropBlur`, `LiquidGlass`, or solid fills
    /// without obscuring the backdrop behind the interior.
    pub fn rounded_border(
        &mut self,
        bounds: Rect,
        clip: Rect,
        radius: u8,
        width: u8,
        color: Color,
    ) {
        if width == 0 || color.3 == 0 {
            return;
        }
        self.effect(bounds, clip, radius, color, Effect::Border(width.min(8)));
    }

    pub fn rect(&mut self, bounds: Rect, clip: Rect, color: Color) {
        if let Some(visible) = bounds.intersect(clip) {
            self.push_paint(Paint::Solid(visible, color));
        }
    }

    /// Composite a rounded rectangle using pixel-center coverage, a one-device-
    /// pixel transition and an axis-aligned clip. Clipping leaves the corners
    /// anchored to the original rectangle.
    pub fn rounded_rect(&mut self, bounds: Rect, clip: Rect, radius: u8, color: Color) {
        if radius == 0 {
            self.rect(bounds, clip, color);
        } else if let Some(visible) = bounds.intersect(clip) {
            self.push_paint(Paint::Rounded {
                bounds,
                visible,
                radius,
                color,
            });
        }
    }

    pub(crate) fn mask(
        &mut self,
        bounds: Rect,
        clip: Rect,
        color: Color,
        coverage: std::sync::Arc<[u8]>,
    ) {
        if bounds.intersect(clip).is_some() {
            self.push_paint(Paint::Mask {
                bounds,
                clip,
                scale: 1.0,
                color,
                coverage,
            });
        }
    }

    pub(crate) fn scaled_mask(
        &mut self,
        bounds: Rect,
        clip: Rect,
        scale: f32,
        color: Color,
        coverage: std::sync::Arc<[u8]>,
    ) {
        let s = if scale.is_finite() && scale > 0.0 {
            scale.clamp(0.5, 4.0)
        } else {
            1.0
        };
        if (s - 1.0).abs() <= f32::EPSILON {
            self.mask(bounds, clip, color, coverage);
            return;
        }
        let phys_clip = Rect {
            left: (clip.left as f32 * s).round() as i32,
            top: (clip.top as f32 * s).round() as i32,
            right: (clip.right as f32 * s).round() as i32,
            bottom: (clip.bottom as f32 * s).round() as i32,
        };
        if bounds.intersect(phys_clip).is_some() {
            self.push_paint(Paint::Mask {
                bounds,
                clip,
                scale: s,
                color,
                coverage,
            });
        }
    }
}

impl Scene {
    /// Draw at one logical unit per pixel, with source-over alpha. Visible
    /// placements together may reference up to 2 MiB per scene, including repeats.
    pub fn image(
        &mut self,
        x: i32,
        y: i32,
        clip: Rect,
        image: &crate::RgbaImage,
    ) -> std::io::Result<()> {
        let bounds = Rect::new(x, y, image.width as i32, image.height as i32);
        if let Some(visible) = bounds.intersect(clip) {
            let bytes = self.image_bytes + image.byte_len();
            if bytes > 2 * 1024 * 1024 {
                self.record_diagnostic(EffectDiagnostic {
                    limit: EffectLimit::SceneImages,
                    outcome: EffectOutcome::Rejected,
                    requested: bytes.min(u32::MAX as usize) as u32,
                    capacity: 2 * 1024 * 1024,
                });
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "scene exceeds 2 MiB image budget",
                ));
            }
            self.push_paint(Paint::Image {
                bounds,
                visible,
                image: image.clone(),
            });
            self.image_bytes = bytes;
        }
        Ok(())
    }

    pub fn image_bytes(&self) -> usize {
        self.image_bytes
    }
}

#[cfg(test)]
mod color_tests {
    use super::Color;

    #[test]
    fn hex_named_rgb_and_compile_time_color_macro_work() {
        const C_RED: Color = crate::color!("red");
        const C_CLEAR: Color = crate::color!("#0000");
        const C_SHORT: Color = crate::color!("#0f8");
        const C_HEX6: Color = crate::color!("#3b82f6");
        const C_HEX8: Color = crate::color!("#10b98180");

        assert_eq!(C_RED, Color::RED);
        assert_eq!(C_RED, Color(255, 0, 0, 255));
        assert_eq!(C_CLEAR, Color::TRANSPARENT);
        assert_eq!(C_CLEAR, Color(0, 0, 0, 0));
        assert_eq!(C_SHORT, Color(0, 255, 136, 255));
        assert_eq!(C_HEX6, Color(59, 130, 246, 255));
        assert_eq!(C_HEX8, Color(16, 185, 129, 128));

        assert_eq!(Color::parse("  RED "), Some(Color::RED));
        assert_eq!(Color::parse("Transparent"), Some(Color::TRANSPARENT));
        assert_eq!(Color::parse("#000"), Some(Color::BLACK));
        assert_eq!(Color::parse("#0000"), Some(Color::TRANSPARENT));
        assert_eq!(Color::parse("ff3b30"), Some(Color(255, 59, 48, 255)));
        assert_eq!(
            Color::parse("rgb(16, 185, 129)"),
            Some(Color(16, 185, 129, 255))
        );
        assert_eq!(
            Color::parse("rgba(255, 0, 0, 0.5)"),
            Some(Color(255, 0, 0, 128))
        );
        assert_eq!(
            Color::parse("rgba(255, 0, 0, 64)"),
            Some(Color(255, 0, 0, 64))
        );
        assert_eq!("emerald".parse::<Color>(), Ok(Color::EMERALD));
        assert_eq!(Color::parse("#zzzz"), None);
        assert_eq!(Color::parse("rgba(255, 0, 0, 1.5)"), None);
        assert_eq!(Color::parse_or("nope", Color::BLUE), Color::BLUE);
        assert_eq!(Color::from_rgb_hex(0x3B82F6), C_HEX6);
        assert_eq!(Color::from_rgba_hex(0x10B98180), C_HEX8);
    }
}
