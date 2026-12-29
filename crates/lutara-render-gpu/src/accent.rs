//! Extra data shares the existing bounded storage stream. No backdrop or FX textures.
use super::{Color, MAX_UPLOAD, w};
use lutara_core::internal::Field;

pub(super) struct Pipeline {
    pub pipeline: w::RenderPipeline,
    pub bind: w::BindGroup,
}

fn dynamic(f: &Field) -> [u32; 5] {
    [
        f.strength.to_bits(),
        f.progress.to_bits(),
        f.points[0][0].to_bits(),
        f.points[0][1].to_bits(),
        f.seed,
    ]
}

const HEADER: usize = 24;
pub(super) fn pack(
    bytes: &mut Vec<u8>,
    f: &Field,
    scale: f32,
    cx: f32,
    cy: f32,
) -> Result<[u32; 3], String> {
    if bytes.len() + 4 * (HEADER + f.samples().len()) > MAX_UPLOAD {
        return Err("accent exceeds combined 4 MiB scene storage".into());
    }
    let offset = (bytes.len() / 4) as u32;
    // 0–4 mutable controls (strength, progress, p0.x, p0.y, seed),
    // 5–9 scalars (scale, radius, width, param_a, param_b),
    // 10–12 colors[1..=3], 13–14 points[1], 15 steps/count, 16–17 physical center,
    // 18 packed_flags, 19–20 colors[4..=5], 21–22 param_c/param_d, 23 tail_len.
    for w in dynamic(f) {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
    for x in [scale, f.radius, f.width, f.param_a, f.param_b] {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    for &Color(r, g, b, a) in &f.colors[1..=3] {
        bytes.extend_from_slice(&[r, g, b, a]);
    }
    for x in f.points[1] {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    bytes.extend_from_slice(&f.steps.to_le_bytes());
    bytes.extend_from_slice(&cx.to_le_bytes());
    bytes.extend_from_slice(&cy.to_le_bytes());
    bytes.extend_from_slice(&f.packed_flags().to_le_bytes());
    for &Color(r, g, b, a) in &f.colors[4..=5] {
        bytes.extend_from_slice(&[r, g, b, a]);
    }
    bytes.extend_from_slice(&f.param_c.to_le_bytes());
    bytes.extend_from_slice(&f.param_d.to_le_bytes());
    bytes.extend_from_slice(&(f.samples().len() as u32).to_le_bytes());
    for x in f.samples() {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    Ok([offset, 0, f.kind as u32])
}

/// Write only changed controls and the changed span of the sample tail.
pub(super) fn patch(
    queue: &w::Queue,
    buffer: &w::Buffer,
    data: &mut [u8],
    prev: &mut [u8],
    base: usize,
    f: &Field,
) -> usize {
    let mirror_prev = prev.len() == data.len();
    let mut uploaded = 0;
    let dyn_words = dynamic(f);
    let mut first = usize::MAX;
    let mut end = 0;
    for (i, w) in dyn_words.iter().enumerate() {
        let offset = base + 4 * i;
        let word = w.to_le_bytes();
        if data[offset..offset + 4] != word {
            data[offset..offset + 4].copy_from_slice(&word);
            first = first.min(offset);
            end = offset + 4;
        }
    }
    if first < end {
        queue.write_buffer(buffer, first as u64, &data[first..end]);
        if mirror_prev {
            prev[first..end].copy_from_slice(&data[first..end]);
        }
        uploaded += end - first;
    }

    let tail_start = base + HEADER * 4;
    first = usize::MAX;
    end = 0;
    for (i, x) in f.samples().iter().enumerate() {
        let offset = tail_start + 4 * i;
        let word = x.to_le_bytes();
        if data[offset..offset + 4] != word {
            data[offset..offset + 4].copy_from_slice(&word);
            first = first.min(offset);
            end = offset + 4;
        }
    }
    if first < end {
        queue.write_buffer(buffer, first as u64, &data[first..end]);
        if mirror_prev {
            prev[first..end].copy_from_slice(&data[first..end]);
        }
        uploaded += end - first;
    }
    uploaded
}
