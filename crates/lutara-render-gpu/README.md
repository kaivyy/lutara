# lutara-render-gpu

Linux Vulkan (`wgpu`) instanced quad, optical glass, local accent, custom WGSL material, and optional embedded 3D viewport renderer for the [Lutara](https://github.com/kaivyy/lutara) GUI framework by KaivyLabs.

Currently approved and qualified for Linux Vulkan offscreen and virtual X11 targets only; Windows DX12 and macOS Metal remain gated. Most applications should enable `desktop-gpu` on the [`lutara`](https://github.com/kaivyy/lutara) facade crate.

Status: development preview (`0.1.0-dev.2`). Dual-licensed under `MIT OR Apache-2.0`.
