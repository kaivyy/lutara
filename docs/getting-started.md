# Getting Started with Lutara

For an exact preview pin use `lutara = "=0.1.0-dev.10"`. For Linux accessibility, also [review your application lock](../SECURITY.md#linux-accessibility-dependency-check).

Lutara is an experimental development preview (`0.1.0-dev.10`) native Rust GUI framework and 2D rendering engine dual-licensed under `MIT OR Apache-2.0`.
Ordinary UI code stays identical across logic-only tests, CPU headless rendering, Linux native CPU windows (`desktop-cpu`), and Linux Vulkan GPU windows (`desktop-gpu`).

## Prerequisites

- **Rust toolchain:** Rust Edition `2024` (verified with `rustc 1.100.1` and `cargo 1.100.1`).
- **Headless / Logic profiles (`--no-default-features` or `cpu-headless`):** Pure Rust crate builds with zero system windowing or GPU runtime requirements.
- **Linux desktop profiles (`desktop-gpu`, `desktop-cpu`, `native-clipboard`, `accessibility`):** Dynamically discover/load standard Linux desktop client libraries (Vulkan loader + ICD for `desktop-gpu`; X11 or Wayland runtime libraries for `desktop-cpu`, `desktop-gpu`, and `native-clipboard`; D-Bus/AT-SPI runtime for `accessibility`).

## Execution Profiles

| Profile | Command flag | Purpose |
| --- | --- | --- |
| Logic-only | `--no-default-features` | Layout, dispatch, focus, text editing, overlays, and semantics with `2` external crates (`2` internal: `core`, `ui`). |
| CPU headless | `--no-default-features --features cpu-headless` | Pixel rendering via `tiny-skia` + `cosmic-text` (`47` external / `3` internal crates, no GPU or display server needed). |
| Linux Desktop CPU | `--no-default-features --features desktop-cpu` | Native Linux X11/Wayland window via `winit` + `softbuffer` reusing `CpuSurface` (`103` external / `4` internal crates, `0` GPU crates). |
| Linux Desktop GPU | `--no-default-features --features desktop-gpu` | Native Linux window via `winit` + `wgpu` Vulkan (`140` external / `4` internal crates). |
| Optional services | Combine `native-clipboard`, `accessibility` | Adds lazy X11 clipboard (`arboard`) and strictly opt-in AT-SPI accessibility (`accesskit_unix`) via `lutara-platform`. |

## Your First Lutara UI

Applications own their state, inspect proposals returned from `Ui::dispatch` (or semantic `Ui::perform`), and rebuild a lightweight typed view description via `Ui::set_view`:

```rust
use lutara::{Button, Checkbox, Column, Label, Rect, Row, Theme, Ui};

fn preferences_view(updates: bool, bounds: Rect) -> Column {
    Column::new("preferences", bounds)
        .theme(Theme::light())
        .spacing(16, 12)
        .label(Label::themed("title", "Preferences"))
        .row(
            Row::new("actions")
                .checkbox(Checkbox::new("updates", "Product updates", updates))
                .button(Button::themed("save", "Save")),
        )
}

fn main() {
    let mut ui = Ui::default();
    let mut updates = false;
    ui.set_view(preferences_view(updates, Rect::new(0, 0, 400, 240)));

    // Inspect semantic state without initializing any renderer or GPU device.
    let tree = ui.export_hierarchy();
    assert!(tree.node_count() >= 3);
    println!("{}", tree.to_text());
}
```

### Key Rules for Beginners

1. **Scoped identity:** Give every `Column`/`Row` group a unique `&'static str` scope and each leaf inside that group a unique key (`"save"`, `"updates"`). For dynamic lists or tables, attach `.keyed(record_id)` using a stable `u64` from your data.
2. **App-owned values:** Components propose changes (`ui.checkbox_change(id)`, `ui.take_text_change(id)`, `ui.slider_change(id)`, `ui.menu_change(id)`, `ui.scroll_change(id)`). Store the accepted value in your app and call `ui.set_view(...)`.
3. **Proportional text measurement:** Logic-only mode uses a deterministic cell estimate. When rendering pixels, create one `TextEngine` (`TextEngine::new(...)` or `TextEngine::with_fallbacks(...)`) and pass it to `ui.set_measured_view(view, &mut text)` so pointer hit-testing, line wrapping, and caret affinity match pixel layout.
4. **Password safety:** Use `PasswordInput` for sensitive tokens; Lutara masks rendered glyphs and redacts cleartext values from `Ui::semantics()`, `Ui::export_hierarchy()`, IME candidate areas, and clipboard copy/cut operations.

## Running Included Examples

With the verified offline cache active (or online crates.io fetch if on a clean developer environment):

```sh
# Format and renderer-free logic tests (fastest development loop)
cargo fmt --all -- --check
cargo test --locked -p lutara-core -p lutara-ui -p lutara --no-default-features --lib
cargo run --locked -p lutara --no-default-features --example text_input
cargo run --locked -p lutara --no-default-features --example customize
cargo run --locked -p lutara --no-default-features --example data_grid
cargo run --locked -p lutara --no-default-features --example hex_editor
cargo run --locked -p lutara --no-default-features --example collection
cargo run --locked -p lutara --no-default-features --example semantics
cargo run --locked -p lutara --no-default-features --example overlays

# CPU headless pixel tests and captures
cargo test --locked -p lutara --no-default-features --features cpu-headless --all-targets
cargo run --locked -p lutara --no-default-features --features cpu-headless --example cpu_counter
cargo run --locked -p lutara --no-default-features --features cpu-headless --example cpu_gallery

# Native Linux desktop windows (requires X11 or Wayland display; GPU requires Vulkan)
cargo run --locked -p lutara --no-default-features --features desktop-cpu --release --example cpu_window_gallery -- --trace
cargo run --locked -p lutara --no-default-features --features desktop-gpu --release --example native_gallery -- --trace
```

Use `--offline` alongside `--locked` whenever `CARGO_HOME` points to a pre-staged offline registry cache, and `-j 1` on constrained hosts. Pass `--features desktop-cpu,native-clipboard` or `--features desktop-gpu,native-clipboard,accessibility` to test optional native services.

## Light up a card

Run the [radiance example](../examples/radiance.rs). In a window, Listen starts the animated line and Pause stops it. This example demonstrates visual feedback only. Use a fresh filename for the optional CPU capture.

```sh
cargo run --locked --offline -j 1 --example radiance
cargo run --locked --offline -j 1 --example radiance --features cpu-headless -- radiance.ppm
cargo run --locked --offline -j 1 --release --example radiance --features desktop-gpu -- --trace
cargo run --locked --offline -j 1 --release --example radiance --features desktop-cpu -- --trace
```

Start with `Card::new("Soundscape", content).accent(Electric::charged())`. Add `.animate(2.4)` to the border only while active. The [complete view](../examples/shared/radiance.rs) also demonstrates a local pointer light, a spring and a seeded background. Keep a margin around the card for the halo. [Parameters and limits](architecture.md#defaults-and-limits)

## Customize themes, components, and materials

Lutara supports progressive customization without writing CSS or shader code. See [examples/customize.rs](../examples/customize.rs) for a complete runnable 3-level example:

```rust
use lutara::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonStyle, ButtonVariant, Card, CardStyle, Color,
    Column, Electric, FlutedGlass, Label, LabelTone, LiquidGlass, Material, Rect, Row, Theme,
};

let brand = Theme::zinc_dark()
    .accent(Color::rgb(56, 189, 248))
    .radii(10, 16, 14);

let view = Column::new("studio", Rect::new(0, 0, 640, 400))
    .theme(brand)
    .spacing(16, 12)
    .label(Label::themed("title", "Studio Controls").tone(LabelTone::Subheading))
    .row(
        Row::new("actions")
            .button(Button::themed("save", "Save").size(ButtonSize::Large))
            .button(
                Button::themed("pill", "Custom")
                    .variant(ButtonVariant::Outline)
                    .style(ButtonStyle::new().radius(24).padding(18, 8)),
            )
            .button(
                Button::themed("glass_btn", "Liquid Action")
                    .variant(ButtonVariant::Ghost)
                    .liquid_glass(LiquidGlass::capsule().tint(Color(37, 99, 235, 110))),
            )
            .badge(Badge::new("ok", "Ready").variant(BadgeVariant::Success))
            .badge(Badge::new("fx", "Glass").liquid_glass(LiquidGlass::capsule())),
    )
    .card(
        Card::new("Glass", Column::nested("g").label(Label::themed("l", "Optics")))
            .liquid_glass(LiquidGlass::frosted())
            .accent(Electric::calm())
            .style(CardStyle::new().radius(18).padding(16)),
    )
    .card(
        Card::new("Metal", Column::nested("m").label(Label::themed("ml", "Chrome")))
            .accent(Material::chrome()),
    );
```

For HiDPI headless rendering, set the physical scale on `TextEngine::set_scale(scale)` before appending the UI and render with `CpuSurface::render_scaled(&scene, scale)` (desktop `SoftPresenter` and `SceneRenderer` forward the window's scale factor automatically). Inspect skipped or over-budget effects on demand through `ui.effect_diagnostics()` or `scene.effect_diagnostics()`.

## Styling a workspace

Use the default theme first. For a smaller control panel, set the density
once on its parent. [The complete example](../examples/customize.rs) runs
with `cargo run --locked --offline --no-default-features --example customize`.

```rust
use lutara::{Button, Color, Column, Rect, Theme, Ui};

let mut ui = Ui::default();
ui.set_view(Column::new("panel", Rect::new(0, 0, 320, 120))
    .theme(Theme::light().compact())
    .button(Button::themed("save", "Save").state_fills(
        Color::rgb(13, 99, 91), Color::rgb(9, 78, 72))));
```

For a different brand, customize the parent palette before overriding
individual controls. Give text on glass a contrasting tint and inspect
the brightest expected backdrop. Use a plain panel where the backdrop
is unknown. See [composition and limits](architecture.md#defaults-and-limits).

## Drawing and professional workspaces

Run these examples from the checkout. The first writes a binary PPM file.
The others need a Linux desktop. The last requires an approved Vulkan device.

```sh
cargo run --locked --offline -j 1 --features editor --example editor_toolkit
cargo run --locked --offline -j 1 --features desktop-cpu --example custom_chrome -- --trace
cargo run --locked --offline -j 1 --features visualization,cpu-headless --example visualization > chart.ppm
cargo run --locked --offline -j 1 --features visualization,desktop-cpu --example node_graph
cargo run --locked --offline -j 1 --features desktop-cpu --example workspace_windows
cargo run --locked --offline -j 1 --features desktop-gpu --example gpu_windows
cargo run --locked --offline -j 1 --features visualization,desktop-cpu --example docking
cargo run --locked --offline -j 1 --features viewport-3d --example viewport_3d
```

Start with `use lutara::prelude::*;` and `Theme::studio()` (or `light()`, `dark()`, `obsidian()`, `slate()`, `studio_light()`). For unrestricted customization without forking Lutara, compose arbitrary components with `Custom`/`CustomPaint`, `Stack`, and `CustomLayout`, supply SVG path icons through `VectorIcon::from_svg_path` and `IconRegistry`, load application fonts via `TextEngine::load_font`, style per-state buttons/scrollbars with `ButtonStyle`/`ScrollbarStyle`, and run borderless/custom-chrome desktop windows with [custom_chrome](../examples/custom_chrome.rs) (`WindowDecorations::Custom(WindowChrome::new(...))` + `run_cpu_window_with_chrome` / `run_window_with_chrome`). For professional editor workflows, run [editor_toolkit](../examples/editor_toolkit.rs) (logic-only, zero GPU crates) or open two Vulkan windows sharing one GPU device with [gpu_windows](../examples/gpu_windows.rs). Start visualization with [two traces, a heatmap and a timeline](../examples/visualization.rs).
Build a `Chart` from a plot rectangle and two axes. Call
`plot.trace(&mut pen, &stream, Trace::line(color))` once per visible channel.
Use `Chart::inspect` on original samples to format a tooltip. For editor work,
[drag a node or connect ports](../examples/node_graph.rs), or open the
[second CPU window](../examples/workspace_windows.rs). In [docking](../examples/docking.rs), drag a panel label across the divider to move
the selected channel. Drag the divider itself to preview a resize. Supply a
unique tab scope for each group. On a row, call `.width()` **after** adding the
child whose width you want to set. The [3D example](../examples/viewport_3d.rs)
changes camera yaw without regenerating geometry. Surface colors, labels and
data ranges belong to the application. See [limits and invalidation](architecture.md#visualization-and-embedded-viewports).
