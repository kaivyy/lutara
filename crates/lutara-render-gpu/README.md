# lutara-render-gpu

Linux Vulkan (`wgpu`) instanced quad, optical glass, local accent, custom WGSL material, and optional embedded 3D viewport renderer for the [Lutara](https://github.com/kaivyy/lutara) GUI framework by KaivyLabs.

Linux Vulkan and Windows DX12 have offscreen coverage. Virtual X11, physical desktop presentation and Metal have separate qualification gates. Most applications should enable `desktop-gpu` on the [`lutara`](https://github.com/kaivyy/lutara) facade crate.

Status: development preview (`0.1.0-dev.10`). Dual-licensed under `MIT OR Apache-2.0`.
