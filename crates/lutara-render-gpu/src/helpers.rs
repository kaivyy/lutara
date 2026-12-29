use super::*;

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn quad_pipeline(
    device: &w::Device,
    target: w::TextureFormat,
    source: &'static str,
    fragment: &str,
) -> w::RenderPipeline {
    let shader = device.create_shader_module(w::ShaderModuleDescriptor {
        label: Some("Lutara quads"),
        source: w::ShaderSource::Wgsl(source.into()),
    });
    let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
        label: Some("Lutara ordered scene"),
        layout: None,
        vertex: w::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(w::VertexBufferLayout {
                array_stride: QUAD_BYTES as u64,
                step_mode: w::VertexStepMode::Instance,
                attributes: &ATTRIBUTES,
            })],
        },
        fragment: Some(w::FragmentState {
            module: &shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(w::ColorTargetState {
                format: target,
                blend: Some(w::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: w::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    drop(shader);
    pipeline
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn glyph_pipeline(device: &w::Device, target: w::TextureFormat) -> w::RenderPipeline {
    let shader = device.create_shader_module(w::ShaderModuleDescriptor {
        label: Some("Lutara compact glyphs"),
        source: w::ShaderSource::Wgsl(include_str!("glyph.wgsl").into()),
    });
    let pipeline = device.create_render_pipeline(&w::RenderPipelineDescriptor {
        label: Some("Lutara compact glyph scene"),
        layout: None,
        vertex: w::VertexState {
            module: &shader,
            entry_point: Some("glyph_vs"),
            compilation_options: Default::default(),
            buffers: &[Some(w::VertexBufferLayout {
                array_stride: COMPACT_GLYPH_BYTES as u64,
                step_mode: w::VertexStepMode::Instance,
                attributes: &COMPACT_GLYPH_ATTRIBUTES,
            })],
        },
        fragment: Some(w::FragmentState {
            module: &shader,
            entry_point: Some("glyph_fs"),
            compilation_options: Default::default(),
            targets: &[Some(w::ColorTargetState {
                format: target,
                blend: Some(w::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: w::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    drop(shader);
    pipeline
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn bind(
    device: &w::Device,
    pipeline: &w::RenderPipeline,
    storage: &w::Buffer,
    spatial: &w::Buffer,
) -> w::BindGroup {
    device.create_bind_group(&w::BindGroupDescriptor {
        label: Some("Lutara coverage"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            w::BindGroupEntry {
                binding: 0,
                resource: storage.as_entire_binding(),
            },
            w::BindGroupEntry {
                binding: 2,
                resource: spatial.as_entire_binding(),
            },
        ],
    })
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn bind_glyphs(
    device: &w::Device,
    pipeline: &w::RenderPipeline,
    storage: &w::Buffer,
    styles: &w::Buffer,
    spatial: &w::Buffer,
) -> w::BindGroup {
    device.create_bind_group(&w::BindGroupDescriptor {
        label: Some("Lutara compact glyphs"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            w::BindGroupEntry {
                binding: 0,
                resource: storage.as_entire_binding(),
            },
            w::BindGroupEntry {
                binding: 1,
                resource: styles.as_entire_binding(),
            },
            w::BindGroupEntry {
                binding: 2,
                resource: spatial.as_entire_binding(),
            },
        ],
    })
}
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn begin_pass<'a>(
    encoder: &'a mut w::CommandEncoder,
    view: &w::TextureView,
    load: w::LoadOp<w::Color>,
) -> w::RenderPass<'a> {
    encoder.begin_render_pass(&w::RenderPassDescriptor {
        color_attachments: &[Some(w::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: w::Operations {
                load,
                store: w::StoreOp::Store,
            },
        })],
        ..Default::default()
    })
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn target_backend() -> w::Backends {
    #[cfg(target_os = "windows")]
    {
        w::Backends::DX12
    }
    #[cfg(target_os = "macos")]
    {
        w::Backends::METAL
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        w::Backends::VULKAN
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn gpu_instance() -> w::Instance {
    let mut descriptor = w::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = target_backend();
    #[cfg(target_os = "windows")]
    {
        // System d3dcompiler_47.dll (FXC) is standard on Windows; optional DXC DLLs are not required.
        descriptor.backend_options.dx12.shader_compiler = w::Dx12Compiler::Fxc;
    }
    w::Instance::new(descriptor)
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
pub(crate) fn sanitized_scale(scale: f64) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale as f32
    } else {
        1.0
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(feature = "window"), allow(dead_code))]
pub(crate) fn surface_adapter_diagnostic(instance: &w::Instance, surface_err: &str) -> String {
    match select_adapter(instance, None) {
        Ok(offscreen) => {
            let info = offscreen.get_info();
            format!(
                "{surface_err}; offscreen adapter {:?} ({:?}, {:?}) cannot present to this surface",
                info.name, info.device_type, info.backend
            )
        }
        Err(_) => surface_err.to_string(),
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn is_warp_adapter(info: &w::AdapterInfo) -> bool {
    info.device_type == w::DeviceType::Cpu || (info.vendor == 0x1414 && info.device == 0x008c)
}

#[cfg(target_os = "windows")]
pub(crate) fn deduplicated_dx12_adapters(instance: &w::Instance) -> Vec<w::AdapterInfo> {
    let mut seen = Vec::<w::AdapterInfo>::new();
    let Ok(adapters) = wait_for(instance.enumerate_adapters(w::Backends::DX12)) else {
        return seen;
    };
    for adapter in adapters {
        let info = adapter.get_info();
        if !seen
            .iter()
            .any(|s| s.vendor == info.vendor && s.device == info.device && s.name == info.name)
        {
            seen.push(info);
        }
    }
    seen
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn select_adapter(
    instance: &w::Instance,
    surface: Option<&w::Surface<'_>>,
) -> Result<w::Adapter, String> {
    let adapter = wait_for(instance.request_adapter(&w::RequestAdapterOptions {
        compatible_surface: surface,
        power_preference: w::PowerPreference::LowPower,
        ..Default::default()
    }))?
    .map_err(|e| format!("no compatible {BACKEND_NAME} adapter: {e}"))?;
    #[cfg(target_os = "windows")]
    {
        let info = adapter.get_info();
        if is_warp_adapter(&info) {
            let avail: Vec<String> = deduplicated_dx12_adapters(instance)
                .into_iter()
                .map(|a| {
                    format!(
                        "{:?} ({:#06x}:{:#06x}, {:?})",
                        a.name, a.vendor, a.device, a.device_type
                    )
                })
                .collect();
            return Err(format!(
                "refusing Microsoft Basic Render Driver / WARP software DX12 adapter {:?}; detected_dx12={avail:?}",
                info.name
            ));
        }
    }
    Ok(adapter)
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
pub(crate) fn drawable_size(width: u32, height: u32) -> bool {
    width != 0 && height != 0
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SurfaceRepair {
    Recreate,
    Reconfigure,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
pub(crate) fn surface_repair(frame: &w::CurrentSurfaceTexture) -> Option<SurfaceRepair> {
    match frame {
        w::CurrentSurfaceTexture::Lost => Some(SurfaceRepair::Recreate),
        w::CurrentSurfaceTexture::Outdated => Some(SurfaceRepair::Reconfigure),
        _ => None,
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(any(feature = "window", test)), allow(dead_code))]
pub(crate) fn device_loss_diagnostic(reason: w::DeviceLostReason, detail: &str) -> Option<String> {
    (reason != w::DeviceLostReason::Destroyed)
        .then(|| format!("{BACKEND_NAME} device lost: {detail}"))
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[cfg_attr(not(feature = "viewport-3d"), allow(dead_code))]
pub(crate) fn upload(
    device: &w::Device,
    queue: &w::Queue,
    slot: &mut Option<w::Buffer>,
    data: &[u8],
    usage: w::BufferUsages,
    skip: usize,
) -> bool {
    let bytes = data.len() as u64;
    let grow = slot.as_ref().is_none_or(|buffer| buffer.size() < bytes);
    if grow {
        *slot = Some(device.create_buffer(&w::BufferDescriptor {
            label: Some("Lutara frame data"),
            size: bytes.next_power_of_two(),
            usage: usage | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }));
    }
    queue.write_buffer(
        slot.as_ref().expect("allocated frame buffer"),
        skip as u64,
        &data[skip..],
    );
    grow
}

/// Upload only the minimal 4-byte-aligned changed byte span `[lo..hi]` when the GPU
/// buffer capacity already fits `data`, falling back to full upload on buffer growth.
#[cfg(any(target_os = "linux", target_os = "windows"))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn upload_partial_with_prefix(
    device: &w::Device,
    queue: &w::Queue,
    slot: &mut Option<w::Buffer>,
    data: &[u8],
    prev: &mut Vec<u8>,
    usage: w::BufferUsages,
    reusable_prefix: usize,
    shrink: Option<&mut lutara_core::StagedShrink>,
) -> (bool, usize, usize) {
    let bytes = data.len() as u64;
    let target_cap = bytes.max(4).next_power_of_two();
    let cur_cap = slot.as_ref().map_or(0, w::Buffer::size);
    let action = shrink.map_or(lutara_core::ShrinkAction::Keep, |s| {
        if cur_cap == 0 {
            s.reset();
            lutara_core::ShrinkAction::Grow
        } else {
            s.evaluate(cur_cap as usize, target_cap as usize)
        }
    });
    let reallocate = slot.is_none()
        || cur_cap < bytes
        || (action == lutara_core::ShrinkAction::Shrink && target_cap < cur_cap);
    if reallocate {
        *slot = Some(device.create_buffer(&w::BufferDescriptor {
            label: Some("Lutara frame data"),
            size: target_cap,
            usage: usage | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }));
        queue.write_buffer(slot.as_ref().expect("allocated frame buffer"), 0, data);
        prev.clear();
        prev.extend_from_slice(data);
        if target_cap < cur_cap && prev.capacity() > target_cap as usize * 2 {
            prev.shrink_to(target_cap as usize);
        }
        return (true, data.len(), 0);
    }
    let skip = reusable_prefix.min(prev.len()).min(data.len()) & !3;
    let (rel_lo, rel_hi) = diff_aligned_range(&prev[skip..], &data[skip..]);
    let lo = skip + rel_lo;
    let hi = skip + rel_hi;
    if lo < hi {
        queue.write_buffer(
            slot.as_ref().expect("allocated frame buffer"),
            lo as u64,
            &data[lo..hi],
        );
        if prev.len() == data.len() {
            prev[lo..hi].copy_from_slice(&data[lo..hi]);
        } else {
            prev.truncate(lo);
            prev.extend_from_slice(&data[lo..]);
        }
    } else if prev.len() != data.len() {
        prev.truncate(data.len());
    }
    (false, hi.saturating_sub(lo), lo)
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn diff_aligned_range(prev: &[u8], next: &[u8]) -> (usize, usize) {
    if prev.is_empty() {
        return (0, next.len());
    }
    let common = prev.len().min(next.len());
    let mut lo = 0usize;
    let p_chunks = prev[..common].as_chunks::<8>().0;
    let n_chunks = next[..common].as_chunks::<8>().0;
    for (pc, nc) in p_chunks.iter().zip(n_chunks.iter()) {
        if pc != nc {
            break;
        }
        lo += 8;
    }
    while lo < common && prev[lo] == next[lo] {
        lo += 1;
    }
    if prev.len() == next.len() {
        if lo == next.len() {
            return (next.len(), next.len());
        }
        let mut hi = next.len();
        while hi - lo >= 8 && prev[hi - 8..hi] == next[hi - 8..hi] {
            hi -= 8;
        }
        while hi > lo && prev[hi - 1] == next[hi - 1] {
            hi -= 1;
        }
        let aligned_lo = lo & !3;
        let aligned_hi = hi.next_multiple_of(4).min(next.len());
        (aligned_lo, aligned_hi)
    } else {
        let aligned_lo = lo & !3;
        (aligned_lo, next.len())
    }
}

/// Note: On Linux, `/proc/self/fdinfo/*` DRM residency is **process-wide** across open DRM
/// clients; run GPU benchmarks isolated or with `--test-threads=1` for single-device attribution.
/// Duplicate file descriptors referencing the same `drm-client-id` are deduplicated.
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn sample_os_memory_domains() -> (Option<u64>, Option<u64>, Option<u64>) {
    #[cfg(target_os = "linux")]
    {
        let mut rss = None;
        let mut priv_bytes = None;
        if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
            for line in status.lines() {
                if let Some(rest) = line.strip_prefix("VmRSS:") {
                    if let Some(kb) = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<u64>().ok())
                    {
                        rss = Some(kb * 1024);
                    }
                } else if let Some(rest) = line.strip_prefix("RssAnon:")
                    && let Some(kb) = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<u64>().ok())
                {
                    priv_bytes = Some(kb * 1024);
                }
            }
        }
        if let Ok(smaps) = std::fs::read_to_string("/proc/self/smaps_rollup") {
            for line in smaps.lines() {
                if let Some(rest) = line.strip_prefix("Pss:")
                    && let Some(kb) = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<u64>().ok())
                {
                    priv_bytes = Some(kb * 1024);
                    break;
                }
            }
        }
        let mut drm_resident: Option<u64> = None;
        if let Ok(entries) = std::fs::read_dir("/proc/self/fdinfo") {
            let mut sum = 0u64;
            let mut found = false;
            let mut seen_clients: Vec<u64> = Vec::new();
            for entry in entries.flatten() {
                if let Ok(text) = std::fs::read_to_string(entry.path()) {
                    let mut client_id: Option<u64> = None;
                    let mut fd_resident = 0u64;
                    let mut fd_found = false;
                    for line in text.lines() {
                        if let Some(rhs) = line.strip_prefix("drm-client-id:") {
                            client_id = rhs.trim().parse::<u64>().ok();
                        } else if line.starts_with("drm-resident-")
                            && let Some((_, rhs)) = line.split_once(':')
                        {
                            let mut parts = rhs.split_whitespace();
                            if let Some(num) = parts.next().and_then(|s| s.parse::<u64>().ok()) {
                                let mult = match parts.next() {
                                    Some("KiB") => 1024,
                                    Some("MiB") => 1024 * 1024,
                                    Some("GiB") => 1024 * 1024 * 1024,
                                    _ => 1,
                                };
                                fd_resident = fd_resident.saturating_add(num.saturating_mul(mult));
                                fd_found = true;
                            }
                        }
                    }
                    if fd_found {
                        if let Some(id) = client_id {
                            if seen_clients.contains(&id) {
                                continue;
                            }
                            seen_clients.push(id);
                        }
                        sum = sum.saturating_add(fd_resident);
                        found = true;
                    }
                }
            }
            if found {
                drm_resident = Some(sum);
            }
        }
        (priv_bytes, rss, drm_resident)
    }
    #[cfg(not(target_os = "linux"))]
    {
        (None, None, None)
    }
}

#[cfg(test)]
mod tests {
    use super::diff_aligned_range;
    use lutara_core::{ShrinkAction, StagedShrink};

    #[test]
    fn diff_aligned_range_detects_trailing_bytes_and_length_changes() {
        // Identical slice returns empty span.
        let same = vec![0xAAu8; 19];
        assert_eq!(diff_aligned_range(&same, &same), (19, 19));

        // Differing at each of the last 1..=7 trailing bytes (non-8-byte aligned tail).
        for tail in 1..=7 {
            let len = 16 + tail;
            let prev = vec![0x11u8; len];
            let mut next = prev.clone();
            next[len - 1] = 0x22;
            let (lo, hi) = diff_aligned_range(&prev, &next);
            assert!(lo < len && hi == len, "tail={tail} got ({lo}, {hi})");
            assert_eq!(lo % 4, 0);
            assert_eq!(hi, hi.next_multiple_of(4).min(len));
        }

        // Grow and shrink preserve changed tail span with 4-byte aligned start.
        let short = vec![1u8; 13];
        let mut long = vec![1u8; 19];
        long[17] = 9;
        let (glo, ghi) = diff_aligned_range(&short, &long);
        assert!(glo <= 13 && ghi == 19, "grow got ({glo}, {ghi})");
        assert_eq!(glo % 4, 0);

        let (slo, shi) = diff_aligned_range(&long, &short);
        assert!(slo <= 13 && shi == 13, "shrink got ({slo}, {shi})");
        assert_eq!(slo % 4, 0);
    }

    #[test]
    fn staged_shrink_with_po2_target_cap_avoids_alternating_thrash() {
        let mut shrink = StagedShrink::default();
        let cur_cap = 4096usize;
        // Raw 2040 bytes has 4096 > 2040 * 2 (would thrash with raw size), but its Po2
        // target_cap is 2048 (4096 == 2048 * 2), so passing target_cap prevents thrashing.
        let raw_small = 2040usize;
        assert!(cur_cap > raw_small * 2);
        let target_cap_small = raw_small.next_power_of_two();
        assert_eq!(target_cap_small, 2048);
        for _ in 0..32 {
            assert_eq!(
                shrink.evaluate(cur_cap, target_cap_small),
                ShrinkAction::Keep
            );
            assert_eq!(shrink.evaluate(cur_cap, 4096), ShrinkAction::Keep);
        }
        // Strictly smaller Po2 target (1024 vs 4096 -> 4096 > 2048) shrinks after sparse_streak.
        let small_cap = 513usize.next_power_of_two();
        assert_eq!(small_cap, 1024);
        let mut saw_shrink = false;
        for _ in 0..16 {
            if shrink.evaluate(cur_cap, small_cap) == ShrinkAction::Shrink {
                saw_shrink = true;
                break;
            }
        }
        assert!(
            saw_shrink,
            "sustained smaller Po2 target (1024 vs 4096) should shrink"
        );
    }
}
