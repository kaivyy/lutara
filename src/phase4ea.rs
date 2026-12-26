//! Phase 4E-A native-resolution (1280x800) visual qualification and workload
//! benchmarks across CPU, Intel UHD 630 Vulkan, and Lavapipe Vulkan.
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Instant;

use super::*;

const W: u32 = 1280;
const H: u32 = 800;
const FRAME: Rect = Rect::new(0, 0, W as i32, H as i32);

fn font() -> std::io::Result<TextEngine> {
    TextEngine::new(
        include_bytes!("../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"),
        "IBM Plex Sans",
    )
}

struct TelemetryGridSource {
    rows: usize,
    cols: usize,
    industrial: bool,
    cell_calls: AtomicUsize,
}

impl TelemetryGridSource {
    fn new(rows: usize, cols: usize, industrial: bool) -> Arc<Self> {
        Arc::new(Self {
            rows,
            cols,
            industrial,
            cell_calls: AtomicUsize::new(0),
        })
    }
}

impl DataGridSource for TelemetryGridSource {
    fn row_count(&self) -> usize {
        self.rows
    }

    fn col_count(&self) -> usize {
        self.cols
    }

    fn column(&self, col: usize) -> GridColumn {
        if self.industrial {
            return match col {
                0 => GridColumn::new("RPM", 86)
                    .align(CellAlign::Right)
                    .sortable()
                    .sort(SortDirection::Ascending),
                1 => GridColumn::new("Channel", 132).sortable().editable(),
                2 => GridColumn::new("State", 94).align(CellAlign::Center),
                3 => GridColumn::new("Duty %", 108).align(CellAlign::Right),
                _ => GridColumn::new(format!("{} kPa", 20 + (col - 3) * 15), 92)
                    .align(CellAlign::Right)
                    .editable(),
            };
        }
        match col {
            0 => GridColumn::new("ID", 116)
                .align(CellAlign::Right)
                .sortable()
                .sort(SortDirection::Ascending),
            1 => GridColumn::new("Service / Node", 184).sortable().editable(),
            2 => GridColumn::new("Status", 104).align(CellAlign::Center),
            3 => GridColumn::new("Utilization", 142).align(CellAlign::Right),
            4 => GridColumn::new("Latency ms", 118)
                .align(CellAlign::Right)
                .sortable(),
            5 => GridColumn::new("Throughput", 132).align(CellAlign::Right),
            6 => GridColumn::new("Region", 116).editable(),
            _ => GridColumn::new(format!("Metric {}", col - 6), 112)
                .align(CellAlign::Right)
                .editable(),
        }
    }

    fn cell(&self, row: usize, col: usize, out: &mut CellContent<'_>) {
        self.cell_calls.fetch_add(1, Ordering::Relaxed);
        if self.industrial {
            match col {
                0 => {
                    out.set_fmt(format_args!("{}", 800 + row * 250));
                    out.tone(CellTone::Muted);
                }
                1 => {
                    const CH: [&str; 6] = [
                        "IGN_ADV_A",
                        "VE_MAIN",
                        "AFR_TGT",
                        "BOOST_DC",
                        "KNOCK_LIM",
                        "VVT_IN",
                    ];
                    out.set_fmt(format_args!("{}_{:02}", CH[row % CH.len()], row % 32));
                }
                2 => {
                    let mode = row % 5;
                    let (txt, v) = match mode {
                        0..=2 => ("NOMINAL", BadgeVariant::Success),
                        3 => ("TRIM", BadgeVariant::Warning),
                        _ => ("CLAMP", BadgeVariant::Danger),
                    };
                    out.set_text(txt);
                    out.badge(v);
                }
                3 => {
                    let pct = ((row * 19 + 28) % 98) as u8;
                    out.set_fmt(format_args!("{pct}%"));
                    out.progress(pct);
                }
                _ => {
                    let v = 10.2 + ((row * 7 + col * 11) % 340) as f32 * 0.1;
                    out.set_fmt(format_args!("{v:.1}"));
                    if v > 36.0 {
                        out.tone(CellTone::Danger);
                    } else if v > 27.0 {
                        out.tone(CellTone::Warning);
                    } else if v < 15.0 {
                        out.tone(CellTone::Success);
                    }
                }
            }
            return;
        }
        match col {
            0 => {
                out.set_fmt(format_args!("ROW-{row:06}"));
                out.tone(CellTone::Muted);
            }
            1 => {
                const NAMES: [&str; 6] = [
                    "render-pipeline",
                    "layout-solver",
                    "glyph-atlas",
                    "event-router",
                    "scene-batcher",
                    "telemetry-bus",
                ];
                out.set_fmt(format_args!(
                    "{}-{:03}",
                    NAMES[row % NAMES.len()],
                    row % 512
                ));
            }
            2 => {
                let (txt, v) = match row % 6 {
                    0..=3 => ("Healthy", BadgeVariant::Success),
                    4 => ("Degraded", BadgeVariant::Warning),
                    _ => ("Alert", BadgeVariant::Danger),
                };
                out.set_text(txt);
                out.badge(v);
            }
            3 => {
                let pct = ((row * 23 + 19) % 100) as u8;
                out.set_fmt(format_args!("{pct}%"));
                out.progress(pct);
            }
            4 => {
                let ms = 0.42 + ((row * 17) % 185) as f32 * 0.08;
                out.set_fmt(format_args!("{ms:.2} ms"));
                if ms > 12.0 {
                    out.tone(CellTone::Warning);
                }
            }
            5 => {
                let mb = 120 + (row * 37) % 1840;
                out.set_fmt(format_args!("{mb} MB/s"));
                out.tone(CellTone::Accent);
            }
            6 => {
                const REG: [&str; 4] = ["id-jkt-1", "sg-sin-2", "jp-tyo-1", "de-fra-3"];
                out.set_text(REG[row % REG.len()]);
            }
            _ => {
                let n = ((row * 31 + col * 13) % 9999) as f32 * 0.01;
                out.set_fmt(format_args!("{n:.2}"));
            }
        }
    }
}

struct LazyFirmwareSource {
    len: u64,
    read_calls: AtomicUsize,
    last_read_bytes: AtomicUsize,
}

impl LazyFirmwareSource {
    fn new(len: u64) -> Arc<Self> {
        Arc::new(Self {
            len,
            read_calls: AtomicUsize::new(0),
            last_read_bytes: AtomicUsize::new(0),
        })
    }
}

impl HexSource for LazyFirmwareSource {
    fn len(&self) -> u64 {
        self.len
    }

    fn read_range(&self, offset: u64, out: &mut [u8]) -> usize {
        self.read_calls.fetch_add(1, Ordering::Relaxed);
        if offset >= self.len {
            self.last_read_bytes.store(0, Ordering::Relaxed);
            return 0;
        }
        let n = (self.len - offset).min(out.len() as u64) as usize;
        const BANNER: &[u8] = b"LUTARA_FW_v0.1.0\x00\x00CALIB_TABLE_A\x00\xFF\xFE";
        for (i, slot) in out[..n].iter_mut().enumerate() {
            let addr = offset + i as u64;
            let row_off = (addr & 0x1F) as usize;
            *slot = if (addr & 0xFF) < BANNER.len() as u64 {
                BANNER[(addr & 0xFF) as usize]
            } else if (24..30).contains(&row_off) {
                b'A' + ((addr / 16 + i as u64) % 26) as u8
            } else {
                ((addr.wrapping_mul(37) ^ (addr >> 9)) & 0xFF) as u8
            };
        }
        self.last_read_bytes.store(n, Ordering::Relaxed);
        n
    }

    fn highlight(&self, offset: u64) -> HexHighlight {
        let low = offset & 0xFF;
        if low < 16 {
            HexHighlight::Accent
        } else if (0x44..0x4C).contains(&low) {
            HexHighlight::Modified
        } else if (0x90..0x94).contains(&low) {
            HexHighlight::Warning
        } else if low == 0xB8 || low == 0xB9 {
            HexHighlight::Danger
        } else {
            HexHighlight::None
        }
    }
}

fn fill_bg(scene: &mut Scene, color: Color) {
    scene.rect(FRAME, FRAME, color);
}

#[allow(clippy::too_many_arguments)] // Internal visual qualification scene builder.
fn grid_workspace_scene(
    text: &mut TextEngine,
    dark: bool,
    rows: usize,
    cols: usize,
    frozen: (usize, usize),
    scroll: (u64, u64),
    title: &str,
    badge: &str,
) -> std::io::Result<(Scene, Arc<TelemetryGridSource>)> {
    let theme = if dark { Theme::dark() } else { Theme::light() };
    let src = TelemetryGridSource::new(rows, cols, false);
    let mut ui = Ui::default();
    ui.set_measured_view(
        Column::new("root", FRAME)
            .theme(theme)
            .spacing(20, 14)
            .row(
                Row::new("hdr")
                    .align(Align::Center)
                    .label(Label::themed("title", title).tone(LabelTone::Heading))
                    .width(Width::flex(1))
                    .badge(Badge::new("meta", badge).variant(BadgeVariant::Success))
                    .width(Width::Content)
                    .button(
                        Button::themed("export", "Export TSV")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Compact),
                    )
                    .width(Width::Content),
            )
            .data_grid(
                DataGrid::new("grid", title, src.clone())
                    .height(696)
                    .row_height(30)
                    .header_height(34)
                    .frozen(frozen.0, frozen.1)
                    .row_numbers(true)
                    .scroll(scroll.0, scroll.1),
            ),
        text,
    );
    let mut scene = Scene::default();
    fill_bg(&mut scene, theme.colors.background);
    text.append_ui_sync(&mut scene, &mut ui)?;
    Ok((scene, src))
}

fn grid_selection_edit_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let theme = Theme::light();
    let src = TelemetryGridSource::new(250, 12, false);
    let mut ui = Ui::default();
    let grid_id = ElementId::data_grid("root", "grid");
    ui.set_measured_view(
        Column::new("root", FRAME)
            .theme(theme)
            .spacing(20, 14)
            .row(
                Row::new("hdr")
                    .align(Align::Center)
                    .label(
                        Label::themed("title", "DataGrid: Range Selection & Inline Edit")
                            .tone(LabelTone::Heading),
                    )
                    .width(Width::flex(1))
                    .badge(Badge::new("edit", "Editing R4:C1").variant(BadgeVariant::Warning))
                    .width(Width::Content),
            )
            .data_grid(
                DataGrid::new("grid", "Editable Grid", src)
                    .height(696)
                    .row_height(30)
                    .header_height(34)
                    .frozen(1, 1)
                    .row_numbers(true),
            ),
        text,
    );
    let target = ui.semantics().find(|n| n.id == grid_id).unwrap().target;
    ui.perform(
        target,
        Action::SelectRange {
            start_row: 7,
            start_col: 4,
            end_row: 4,
            end_col: 1,
        },
    );
    assert_eq!(ui.perform(target, Action::StartEdit), Some(grid_id));
    ui.dispatch(Input::Key(Key::End, KeyState::Down));
    ui.dispatch(Input::Text("_tuned"));

    let mut scene = Scene::default();
    fill_bg(&mut scene, theme.colors.background);
    text.append_ui_sync(&mut scene, &mut ui)?;
    Ok(scene)
}

fn grid_custom_industrial_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let theme = Theme::dark()
        .compact()
        .radii(6, 10, 8)
        .surfaces(
            Color::rgb(11, 17, 22),
            Color::rgb(18, 27, 35),
            Color::rgb(26, 39, 50),
        )
        .accent(Color::rgb(52, 211, 153), Color::rgb(9, 26, 22));
    let src = TelemetryGridSource::new(64, 16, true);
    let grid_surface = SurfaceStyle::new()
        .fill(Color::rgb(15, 23, 30))
        .border(Color::rgb(45, 72, 92))
        .focus(Color::rgb(52, 211, 153))
        .radius(10)
        .elevation(10);
    let input_surface = SurfaceStyle::new()
        .fill(Color::rgb(19, 30, 39))
        .border(Color::rgb(54, 84, 106))
        .focus(Color::rgb(52, 211, 153))
        .radius(8);
    let btn_surface = SurfaceStyle::new()
        .fill(Color::rgb(20, 128, 96))
        .border(Color::rgb(52, 211, 153))
        .radius(8);

    let mut ui = Ui::default();
    let grid_id = ElementId::data_grid("root", "cal");
    ui.set_measured_view(
        Column::new("root", FRAME)
            .theme(theme)
            .spacing(20, 12)
            .row(
                Row::new("top")
                    .align(Align::Center)
                    .spacing(0, 10)
                    .label(
                        Label::themed("title", "Calibration Matrix: Custom Industrial Theme")
                            .tone(LabelTone::Heading),
                    )
                    .width(Width::flex(1))
                    .text_input(
                        TextInput::new("filter", "Filter", "rpm >= 1800 && load > 40")
                            .surface(input_surface),
                    )
                    .width(Width::Fixed(280))
                    .button(
                        Button::themed("commit", "Apply Map")
                            .surface(btn_surface)
                            .accent(Glow::soft()),
                    )
                    .width(Width::Content),
            )
            .data_grid(
                DataGrid::new("cal", "Calibration Matrix", src)
                    .height(680)
                    .row_height(26)
                    .header_height(30)
                    .frozen(1, 2)
                    .row_numbers(true)
                    .style(
                        GridStyle::new()
                            .compact()
                            .surface(grid_surface)
                            .header(Color::rgb(22, 34, 44), Color::rgb(190, 224, 214))
                            .zebra(Color::rgb(19, 29, 38))
                            .gridlines(Color::rgb(34, 52, 66), Color::rgb(52, 211, 153)),
                    )
                    .accent(Light::rim(-0.5, -0.8).color(Color::rgb(120, 240, 200))),
            ),
        text,
    );
    let target = ui.semantics().find(|n| n.id == grid_id).unwrap().target;
    ui.perform(
        target,
        Action::SelectRange {
            start_row: 3,
            start_col: 4,
            end_row: 8,
            end_col: 7,
        },
    );

    let mut scene = Scene::default();
    fill_bg(&mut scene, theme.colors.background);
    text.append_ui_sync(&mut scene, &mut ui)?;
    Ok(scene)
}

fn hex_viewer_dark_scene(
    text: &mut TextEngine,
) -> std::io::Result<(Scene, Arc<LazyFirmwareSource>)> {
    let theme = Theme::dark();
    let one_gib: u64 = 1_073_741_824;
    let src = LazyFirmwareSource::new(one_gib);
    let mut ui = Ui::default();
    let id = ElementId::hex_view("root", "hex");
    ui.set_measured_view(
        Column::new("root", FRAME)
            .theme(theme)
            .spacing(20, 14)
            .row(
                Row::new("hdr")
                    .align(Align::Center)
                    .label(
                        Label::themed("title", "HexView: 1 GiB Lazy Binary Inspector (Dark)")
                            .tone(LabelTone::Heading),
                    )
                    .width(Width::flex(1))
                    .badge(Badge::new("sz", "1 GiB RO").variant(BadgeVariant::Success))
                    .width(Width::Content),
            )
            .hex_view(
                HexView::new("hex", "1 GiB Image", src.clone())
                    .height(696)
                    .row_height(24)
                    .bytes_per_row(16)
                    .editable(false)
                    .scroll_row(0x2000_1000 / 16)
                    .caret(0x2000_1044),
            ),
        text,
    );
    let target = ui.semantics().find(|n| n.id == id).unwrap().target;
    ui.perform(
        target,
        Action::SelectByteRange {
            start: 0x2000_1044,
            end: 0x2000_104B,
        },
    );
    let mut scene = Scene::default();
    fill_bg(&mut scene, theme.colors.background);
    text.append_ui_sync(&mut scene, &mut ui)?;
    Ok((scene, src))
}

fn hex_edit_light_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let theme = Theme::light();
    let mut buf = Vec::with_capacity(512);
    buf.extend_from_slice(b"LUTARA_BIN_HDR\x00\x01");
    for i in 16..512usize {
        buf.push(((i * 29 + 7) & 0xFF) as u8);
    }
    let src = Arc::new(BytesHexSource::new(buf));
    let mut ui = Ui::default();
    let id = ElementId::hex_view("root", "hex");
    ui.set_measured_view(
        Column::new("root", FRAME)
            .theme(theme)
            .spacing(20, 14)
            .row(
                Row::new("hdr")
                    .align(Align::Center)
                    .label(
                        Label::themed(
                            "title",
                            "HexView: Interactive Nibble & ASCII Editor (Light)",
                        )
                        .tone(LabelTone::Heading),
                    )
                    .width(Width::flex(1))
                    .badge(Badge::new("mode", "Editable").variant(BadgeVariant::Warning))
                    .width(Width::Content),
            )
            .hex_view(
                HexView::new("hex", "Patch Buffer", src)
                    .height(696)
                    .row_height(24)
                    .bytes_per_row(16)
                    .editable(true),
            ),
        text,
    );
    let target = ui.semantics().find(|n| n.id == id).unwrap().target;
    ui.perform(
        target,
        Action::SelectByteRange {
            start: 0x0000_0024,
            end: 0x0000_002F,
        },
    );
    // Enter pending high nibble at the active caret (0x2F) while preserving multi-byte selection
    ui.dispatch(Input::Text("A"));

    let mut scene = Scene::default();
    fill_bg(&mut scene, theme.colors.background);
    text.append_ui_sync(&mut scene, &mut ui)?;
    Ok(scene)
}

fn universal_surface_fx_scene(text: &mut TextEngine) -> std::io::Result<Scene> {
    let theme = Theme::dark();
    let accent_btn = SurfaceStyle::new()
        .fill(Color::rgb(37, 99, 235))
        .border(Color::rgb(147, 197, 253))
        .radius(10);
    let input_surf = SurfaceStyle::new()
        .fill(Color::rgb(20, 26, 38))
        .border(Color::rgb(71, 85, 105))
        .focus(Color::rgb(56, 189, 248))
        .radius(10);
    let glass_src = Arc::new(SimpleGridSource::new(
        vec![
            GridColumn::new("Surface", 170),
            GridColumn::new("Style API", 170),
            GridColumn::new("Reusable Effects", 230),
            GridColumn::new("Budget & Fallback", 360),
            GridColumn::new("Idle Cost", 160).align(CellAlign::Right),
        ],
        vec![
            vec![
                "Button / Tab".into(),
                "SurfaceStyle".into(),
                "Glow, Electric, Spring".into(),
                "Shared 64-slot scene cap via append_ui_sync".into(),
                "0 B / 0 Hz".into(),
            ],
            vec![
                "TextInput / Area".into(),
                "SurfaceStyle".into(),
                "Rim Light, Focus Ring".into(),
                "Zero heap allocation when accents omitted".into(),
                "0 B / 0 Hz".into(),
            ],
            vec![
                "Card".into(),
                "LiquidGlass / CardStyle".into(),
                "Refraction, Fluted, Blur".into(),
                "Lazy <= 16 MiB GPU pool / <= 4 MiB CPU fallback".into(),
                "0 B / 0 Hz".into(),
            ],
            vec![
                "DataGrid".into(),
                "GridStyle + SurfaceStyle".into(),
                "Outer container frame".into(),
                "100k x 128 cells pull-based; never per-cell FX".into(),
                "0 B / 0 Hz".into(),
            ],
            vec![
                "HexView".into(),
                "HexStyle + SurfaceStyle".into(),
                "Outer container frame".into(),
                "1 GiB lazy source; 1 bounded read per viewport".into(),
                "0 B / 0 Hz".into(),
            ],
            vec![
                "NavigationItem".into(),
                "SurfaceStyle".into(),
                "Hover Glow, Spring".into(),
                "Shared ButtonAppearance::Themed surface path".into(),
                "0 B / 0 Hz".into(),
            ],
            vec![
                "Material Card".into(),
                "Material::gold()".into(),
                "Anodized + Cyclic Aura".into(),
                "Analytic single-pass fragment; no extra target".into(),
                "0 B / 0 Hz".into(),
            ],
        ],
    ));

    let mut ui = Ui::default();
    ui.set_measured_view(
        Column::new("root", FRAME)
            .theme(theme)
            .spacing(24, 16)
            .row(
                Row::new("top")
                    .align(Align::Center)
                    .spacing(0, 12)
                    .label(
                        Label::themed("title", "Universal Surface Styling & Multi-Surface Effects")
                            .tone(LabelTone::Heading),
                    )
                    .width(Width::flex(1))
                    .button(
                        Button::themed("act1", "Primary Glow")
                            .style(ButtonStyle::new().foreground(Color::rgb(255, 255, 255)))
                            .surface(accent_btn)
                            .accent(Glow::soft()),
                    )
                    .width(Width::Content)
                    .button(
                        Button::themed("act2", "Electric Edge")
                            .variant(ButtonVariant::Outline)
                            .accent(Electric::border()),
                    )
                    .width(Width::Content),
            )
            .row(
                Row::new("cards")
                    .spacing(0, 18)
                    .card(
                        Card::new(
                            "Optical Liquid Glass",
                            Column::nested("glass_body")
                                .spacing(10, 10)
                                .label(
                                    Label::themed("g_h", "Refractive Surface")
                                        .tone(LabelTone::Subheading),
                                )
                                .label(
                                    Label::themed(
                                        "g_d",
                                        "Real GPU refraction + dispersion with graceful CPU fallback.",
                                    )
                                    .tone(LabelTone::Body)
                                    .wrap(),
                                )
                                .text_input(
                                    TextInput::new(
                                        "search",
                                        "Universal Input",
                                        "Filter surface tokens...",
                                    )
                                    .surface(input_surf)
                                    .accent(
                                        Light::rim(-0.5, -0.7).color(Color::rgb(160, 220, 255)),
                                    ),
                                ),
                        )
                        .liquid_glass(
                            LiquidGlass::clear()
                                .tint(Color(12, 18, 32, 138))
                                .dispersion(12)
                                .magnification(106),
                        )
                        .accent(Light::rim(-0.6, -0.8).color(Color::rgb(220, 245, 255))),
                    )
                    .width(Width::flex(1))
                    .card(
                        Card::new(
                            "Anodized Material",
                            Column::nested("mat_body")
                                .spacing(10, 10)
                                .label(
                                    Label::themed("m_h", "Shared Token Budget")
                                        .tone(LabelTone::Subheading),
                                )
                                .label(
                                    Label::themed(
                                        "m_d",
                                        "append_ui_sync reconciles manual scene prefixes automatically.",
                                    )
                                    .tone(LabelTone::Body)
                                    .wrap(),
                                )
                                .row(
                                    Row::new("mb")
                                        .spacing(0, 8)
                                        .badge(
                                            Badge::new("b1", "64-slot cap")
                                                .variant(BadgeVariant::Success),
                                        )
                                        .badge(
                                            Badge::new("b2", "Zero idle")
                                                .variant(BadgeVariant::Neutral),
                                        ),
                                ),
                        )
                        .accent(Material::gold().border(3.0).iridescence(0.25))
                        .accent(
                            Glow::aura(Color::rgb(245, 158, 11)).third(Color::rgb(56, 189, 248)),
                        ),
                    )
                    .width(Width::flex(1)),
            )
            .data_grid(
                DataGrid::new("summary", "Capability Matrix", glass_src)
                    .height(312)
                    .row_height(38)
                    .header_height(38)
                    .row_numbers(true)
                    .surface(
                        SurfaceStyle::new()
                            .fill(Color::rgb(15, 21, 32))
                            .border(Color::rgb(62, 82, 114))
                            .radius(12)
                            .elevation(10),
                    ),
            ),
        text,
    );

    let mut scene = Scene::default();
    // Rich backdrop behind optical liquid glass card so refraction is unmistakable
    let mesh = Mesh::points(&[
        ([0.08, 0.14], Color::rgb(15, 23, 54)),
        ([0.92, 0.16], Color::rgb(37, 99, 235)),
        ([0.20, 0.85], Color::rgb(13, 148, 136)),
        ([0.85, 0.82], Color::rgb(168, 56, 132)),
        ([0.48, 0.44], Color::rgb(245, 158, 11)),
    ])
    .unwrap()
    .warp(0.32)
    .grain(0.014, 1.0, 7);
    scene.accent(FRAME, FRAME, 0, mesh);
    for i in 0..9 {
        scene.rounded_rect(
            Rect::new(40 + i * 144, 30, 26, 740),
            FRAME,
            13,
            Color(255, 255, 255, 36),
        );
    }
    scene.rounded_rect(
        Rect::new(120, 140, 180, 180),
        FRAME,
        90,
        Color::rgb(251, 191, 36),
    );
    scene.rounded_rect(
        Rect::new(420, 220, 170, 170),
        FRAME,
        85,
        Color::rgb(56, 189, 248),
    );
    text.append_ui_sync(&mut scene, &mut ui)?;
    Ok(scene)
}

fn build_all_4ea_scenes(mut emit: impl FnMut(&str, &Scene, bool)) {
    let mut text = font().unwrap();
    let (s1, src_small) = grid_workspace_scene(
        &mut text,
        false,
        50,
        8,
        (0, 0),
        (0, 0),
        "DataGrid: Default Light Theme (50 x 8)",
        "50 rows / 0 FX",
    )
    .unwrap();
    eprintln!(
        "bench_prep workload=grid_50x8 cell_calls={}",
        src_small.cell_calls.load(Ordering::Relaxed)
    );
    emit("grid-light", &s1, false);

    let (s2, _) = grid_workspace_scene(
        &mut text,
        true,
        50,
        8,
        (0, 0),
        (0, 0),
        "DataGrid: Default Dark Theme (50 x 8)",
        "50 rows / 0 FX",
    )
    .unwrap();
    emit("grid-dark", &s2, false);

    let t0 = Instant::now();
    let (s3, src_large) = grid_workspace_scene(
        &mut text,
        true,
        100_000,
        128,
        (2, 2),
        (1_240, 1_440_000),
        "DataGrid: 100,000 x 128 Frozen (2,2) Scrolled Deep",
        "12.8M cells",
    )
    .unwrap();
    eprintln!(
        "bench_prep workload=grid_100kx128 prep_us={} cell_calls={}",
        t0.elapsed().as_micros(),
        src_large.cell_calls.load(Ordering::Relaxed)
    );
    emit("grid-frozen-scrolled", &s3, false);

    let s4 = grid_selection_edit_scene(&mut text).unwrap();
    emit("grid-selection-edit", &s4, false);

    let s5 = grid_custom_industrial_scene(&mut text).unwrap();
    emit("grid-custom-industrial", &s5, true);

    let t1 = Instant::now();
    let (s6, hex_large) = hex_viewer_dark_scene(&mut text).unwrap();
    eprintln!(
        "bench_prep workload=hex_1gib prep_us={} read_calls={} read_bytes={}",
        t1.elapsed().as_micros(),
        hex_large.read_calls.load(Ordering::Relaxed),
        hex_large.last_read_bytes.load(Ordering::Relaxed)
    );
    emit("hex-viewer-dark", &s6, false);

    let s7 = hex_edit_light_scene(&mut text).unwrap();
    emit("hex-edit-light", &s7, false);

    let s8 = universal_surface_fx_scene(&mut text).unwrap();
    emit("universal-surface-fx", &s8, true);
}

#[test]
#[cfg(feature = "cpu-headless")]
fn cpu_phase4ea_visuals_and_sizes() {
    eprintln!(
        "struct_sizes theme={} surface_style={} grid_style={} hex_style={} cell_coord={} cell_range={} hex_sel={} ui={}",
        std::mem::size_of::<Theme>(),
        std::mem::size_of::<SurfaceStyle>(),
        std::mem::size_of::<GridStyle>(),
        std::mem::size_of::<HexStyle>(),
        std::mem::size_of::<CellCoord>(),
        std::mem::size_of::<CellRange>(),
        std::mem::size_of::<HexSelection>(),
        std::mem::size_of::<Ui>(),
    );
    let dir =
        crate::capture_isolation::isolated_capture_dir("LUTARA_4EA_CPU_DIR", "cpu", "phase4ea")
            .unwrap();
    build_all_4ea_scenes(|name, scene, uses_fx| {
        let mut surface = CpuSurface::new(W, H).unwrap();
        let t0 = Instant::now();
        surface.render(scene);
        let first_us = t0.elapsed().as_micros();
        let mut ppm = Vec::new();
        surface.write_ppm(&mut ppm).unwrap();
        let t1 = Instant::now();
        surface.render(scene);
        let repeat_us = t1.elapsed().as_micros();
        let mut second = Vec::new();
        surface.write_ppm(&mut second).unwrap();
        assert_eq!(ppm, second, "CPU 4E-A frame not deterministic: {name}");
        assert!(surface.blur_scratch_bytes() <= 4 * 1024 * 1024);
        if !uses_fx {
            assert_eq!(surface.blur_scratch_bytes(), 0);
        }
        if let Some(d) = &dir {
            std::fs::write(d.join(format!("{name}.ppm")), &ppm).unwrap();
        }
        eprintln!(
            "cpu_4ea scene={name} size={W}x{H} first_us={first_us} repeat_us={repeat_us} scratch={}",
            surface.blur_scratch_bytes()
        );
    });
    if let Some(d) = &dir {
        crate::capture_isolation::write_capture_manifest(d).unwrap();
    }
}

#[test]
#[cfg(feature = "desktop-gpu")]
#[ignore = "explicit Vulkan 4E-A visual qualification; set LUTARA_CAPTURE_DIR"]
fn gpu_phase4ea_visuals() {
    use lutara_render_gpu::offscreen::{
        OffscreenRenderer, process_cpu_ticks, report_process_usage,
    };
    let slug = crate::capture_isolation::gpu_adapter_slug();
    let dir =
        crate::capture_isolation::require_capture_dir("LUTARA_CAPTURE_DIR", &slug, "phase4ea")
            .unwrap();
    let ticks = process_cpu_ticks().unwrap();
    let mut renderer = OffscreenRenderer::qualification().unwrap();
    build_all_4ea_scenes(|name, scene, uses_fx| {
        let mut cap = renderer.capture(W, H);
        renderer.invalidate_scene();
        let path = dir.join(format!("{name}.ppm"));
        let t0 = Instant::now();
        let mut first = Vec::new();
        cap.write_ppm_vec(&mut renderer, scene, &path, &mut first)
            .unwrap();
        let first_us = t0.elapsed().as_micros();
        std::fs::write(&path, &first).unwrap();
        let mut repeat = Vec::new();
        cap.write_ppm_vec(&mut renderer, scene, &path, &mut repeat)
            .unwrap();
        assert_eq!(first, repeat, "GPU 4E-A frame not deterministic: {name}");
        let fx_bytes = renderer.fx_bytes().unwrap_or(0);
        assert!(fx_bytes <= 16 * 1024 * 1024);
        if !uses_fx {
            assert_eq!(
                fx_bytes, 0,
                "ordinary scene {name} must allocate 0 GPU FX bytes"
            );
        }
        eprintln!("gpu_4ea scene={name} size={W}x{H} first_us={first_us} fx_bytes={fx_bytes}");
    });
    crate::capture_isolation::write_capture_manifest(&dir).unwrap();
    drop(renderer);
    report_process_usage(ticks).unwrap();
}
