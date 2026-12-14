//! Bounded, backend-neutral custom fragment shader material contracts.
//!
//! Custom materials never expose backend graphics handles (`wgpu`, Vulkan, Metal,
//! or DirectX types) to ordinary UI code. Renderers validate WGSL lazily with
//! explicit resource caps and render the declared CPU fallback when software
//! rasterization is active or when a shader fails validation.
use crate::{Color, Gradient};
use std::sync::Arc;

/// Maximum UTF-8 byte length of a caller-supplied WGSL fragment snippet (16 KiB).
pub const MAX_SHADER_SOURCE_BYTES: usize = 16 * 1024;
/// Maximum scalar uniform slots (`16 * vec4<f32>` = 64 floats = 256 bytes).
pub const MAX_SHADER_UNIFORM_FLOATS: usize = 64;
/// Maximum admitted custom shader draws in a single scene.
pub const MAX_CUSTOM_SHADERS_PER_SCENE: usize = 8;

fn fnv1a64(parts: &[&[u8]]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for part in parts {
        for &byte in *part {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn valid_ident(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && name.len() <= 64
}

/// Content-addressed WGSL fragment shader specification.
///
/// The WGSL snippet receives Lutara's fixed custom-material prelude (`LutaraCustom`
/// uniform binding at `@group(0) @binding(0)` with `rect`, `size_scale_time`, and
/// `user: array<vec4<f32>, 16>`) and implements a fragment entry point returning
/// premultiplied RGBA (`vec4<f32>`).
#[derive(Clone, Debug)]
pub struct ShaderSpec {
    source: Arc<str>,
    entry_point: Arc<str>,
    hash: u64,
}

impl ShaderSpec {
    /// Construct a validated custom WGSL fragment specification using entry point `"fs_main"`.
    pub fn new(source: impl Into<Arc<str>>) -> Option<Self> {
        Self::with_entry_point(source, "fs_main")
    }

    /// Construct a validated custom WGSL fragment specification with an explicit entry point.
    pub fn with_entry_point(
        source: impl Into<Arc<str>>,
        entry_point: impl Into<Arc<str>>,
    ) -> Option<Self> {
        let source: Arc<str> = source.into();
        let entry_point: Arc<str> = entry_point.into();
        if source.trim().is_empty()
            || source.len() > MAX_SHADER_SOURCE_BYTES
            || !valid_ident(&entry_point)
        {
            return None;
        }
        let hash = fnv1a64(&[source.as_bytes(), entry_point.as_bytes()]);
        Some(Self {
            source,
            entry_point,
            hash,
        })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn entry_point(&self) -> &str {
        &self.entry_point
    }

    pub fn content_hash(&self) -> u64 {
        self.hash
    }
}

impl PartialEq for ShaderSpec {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
            && self.entry_point == other.entry_point
            && self.source == other.source
    }
}

impl Eq for ShaderSpec {}

/// Bounded 256-byte uniform parameter block (`16 x vec4<f32>`) for a custom material.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderUniforms {
    slots: [[f32; 4]; 16],
}

impl Default for ShaderUniforms {
    fn default() -> Self {
        Self {
            slots: [[0.0; 4]; 16],
        }
    }
}

impl ShaderUniforms {
    pub const fn new() -> Self {
        Self {
            slots: [[0.0; 4]; 16],
        }
    }

    /// Set one `vec4<f32>` slot (`0..16`). Non-finite scalars clamp to `0.0`.
    pub fn vec4(mut self, slot: usize, value: [f32; 4]) -> Self {
        if slot < 16 {
            self.slots[slot] = value.map(|v| if v.is_finite() { v } else { 0.0 });
        }
        self
    }

    /// Set one scalar float (`0..64`). Non-finite scalars clamp to `0.0`.
    pub fn scalar(mut self, index: usize, value: f32) -> Self {
        if index < MAX_SHADER_UNIFORM_FLOATS {
            self.slots[index / 4][index % 4] = if value.is_finite() { value } else { 0.0 };
        }
        self
    }

    /// Encode an `sRGB` color as normalized `0..=1` RGBA in a `vec4<f32>` slot.
    pub fn color(self, slot: usize, color: Color) -> Self {
        self.vec4(
            slot,
            [
                f32::from(color.0) / 255.0,
                f32::from(color.1) / 255.0,
                f32::from(color.2) / 255.0,
                f32::from(color.3) / 255.0,
            ],
        )
    }

    pub fn slots(&self) -> &[[f32; 4]; 16] {
        &self.slots
    }
}

/// Complete custom material draw specification with explicit CPU fallback.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomMaterial {
    pub spec: ShaderSpec,
    pub uniforms: ShaderUniforms,
    pub fallback: Color,
    pub fallback_gradient: Option<Gradient>,
    pub time: f32,
}

impl CustomMaterial {
    pub fn new(spec: ShaderSpec, fallback: Color) -> Self {
        Self {
            spec,
            uniforms: ShaderUniforms::new(),
            fallback,
            fallback_gradient: None,
            time: 0.0,
        }
    }

    pub fn uniforms(mut self, uniforms: ShaderUniforms) -> Self {
        self.uniforms = uniforms;
        self
    }

    /// Provide a deterministic two-stop gradient fallback for CPU rendering or invalid GPU WGSL.
    pub fn fallback_gradient(mut self, gradient: Gradient) -> Self {
        self.fallback_gradient = Some(gradient);
        self
    }

    /// Explicit application-controlled shader time parameter in seconds (static by default).
    pub fn time(mut self, seconds: f32) -> Self {
        self.time = if seconds.is_finite() {
            seconds.clamp(0.0, 1.0e6)
        } else {
            0.0
        };
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shader_spec_validates_bounds_and_hashes() {
        let values = ShaderUniforms::new()
            .vec4(15, [f32::NAN, f32::INFINITY, 1., 2.])
            .scalar(64, 7.)
            .scalar(63, f32::NEG_INFINITY);
        assert_eq!(values.slots()[15], [0., 0., 1., 0.]);
        assert!(ShaderSpec::new("").is_none());
        assert!(ShaderSpec::new("   ").is_none());
        assert!(ShaderSpec::with_entry_point("fn x() {}", "123bad").is_none());
        assert!(ShaderSpec::new("a".repeat(MAX_SHADER_SOURCE_BYTES + 1)).is_none());
        let a =
            ShaderSpec::new("@fragment fn fs_main() -> @location(0) vec4f { return vec4f(1.0); }")
                .unwrap();
        let b =
            ShaderSpec::new("@fragment fn fs_main() -> @location(0) vec4f { return vec4f(1.0); }")
                .unwrap();
        assert_eq!(a, b);
        assert_eq!(a.content_hash(), b.content_hash());
        let u = ShaderUniforms::new()
            .scalar(0, f32::NAN)
            .scalar(1, 0.5)
            .color(2, Color::rgb(255, 128, 0));
        assert_eq!(u.slots()[0][0], 0.0);
        assert_eq!(u.slots()[0][1], 0.5);
        assert_eq!(u.slots()[2][0], 1.0);
    }
}
