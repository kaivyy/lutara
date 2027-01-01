# lutara-render-cpu

Software `tiny-skia` 2D rasterizer, optional 2D canvas, and non-refractive backdrop glass fallback renderer for the [Lutara](https://github.com/kaivyy/lutara) GUI framework by KaivyLabs.

Most applications should enable the `cpu-headless` or `desktop-cpu` feature on the [`lutara`](https://github.com/kaivyy/lutara) facade crate.

Status: development preview (`0.1.0-dev.10`). Dual-licensed under `MIT OR Apache-2.0`.

For opaque capture, `CpuSurface::write_ppm` checks alpha before writing and
reuses one RGB row within the call. Measure export separately from rasterization.
