//! Extra data shares the existing bounded storage stream. No backdrop or FX textures.
use super::{Color, MAX_UPLOAD, w};
use lutara_core::internal::Field;

pub(super) struct Pipeline {
    pub pipeline: w::RenderPipeline,
    pub bind: w::BindGroup,
}

fn dynamic(f: &Field) -> [f32; 4] {
    [f.strength, f.progress, f.points[0][0], f.points[0][1]]
}

const HEADER: usize = 18;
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
    // 0–3 mutable controls, 4–9 scalar style and seed, 10–12 extra colors,
    // 13–17 endpoint, segment count and physical center. Knots follow directly.
    for x in dynamic(f)
        .into_iter()
        .chain([scale, f.radius, f.width, f.grain, f.inner])
    {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    bytes.extend_from_slice(&f.seed.to_le_bytes());
    for &Color(r, g, b, a) in &f.colors[1..] {
        bytes.extend_from_slice(&[r, g, b, a])
    }
    for x in f.points[1] {
        bytes.extend_from_slice(&x.to_le_bytes())
    }
    bytes.extend_from_slice(&(f.samples().len().saturating_sub(1) as u32).to_le_bytes());
    for x in [cx, cy].iter().chain(f.samples()) {
        bytes.extend_from_slice(&x.to_le_bytes())
    }
    Ok([offset, 0, f.kind as u32])
}

/// Write only changed controls and the changed span of the displacement table.
pub(super) fn patch(
    queue: &w::Queue,
    buffer: &w::Buffer,
    data: &mut [u8],
    base: usize,
    f: &Field,
) -> usize {
    let mut uploaded = 0;
    for (start, values) in [
        (base, dynamic(f).as_slice()),
        (base + HEADER * 4, f.samples()),
    ] {
        let mut first = usize::MAX;
        let mut end = 0;
        for (i, x) in values.iter().enumerate() {
            let offset = start + 4 * i;
            let word = x.to_le_bytes();
            if data[offset..offset + 4] != word {
                data[offset..offset + 4].copy_from_slice(&word);
                first = first.min(offset);
                end = offset + 4;
            }
        }
        if first < end {
            queue.write_buffer(buffer, first as u64, &data[first..end]);
            uploaded += end - first;
        }
    }
    uploaded
}
