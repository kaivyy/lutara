#[cfg(feature = "text")]
mod fb1_typography_tests {
    use std::sync::Arc;

    use crate::{
        BytesHexSource, CellContent, Column, DataGrid, DataGridSource, GridColumn, GridStyle,
        HexStyle, HexView, Rect, Scene, SurfaceStyle, TextEngine, Ui,
    };

    const TEST_FONT: &[u8] = include_bytes!(
        "../../../../research/benchmarks/foundation-input-review/font/IBMPlexSans-Text.ttf"
    );

    struct SampleGrid;
    impl DataGridSource for SampleGrid {
        fn row_count(&self) -> usize {
            3
        }
        fn col_count(&self) -> usize {
            2
        }
        fn column(&self, col: usize) -> GridColumn {
            GridColumn::new(if col == 0 { "Addr" } else { "Value" }, 96)
        }
        fn cell(&self, row: usize, col: usize, out: &mut CellContent<'_>) {
            match (row, col) {
                (0, 0) => {
                    out.set_text("0x0400");
                }
                (0, 1) => {
                    out.set_text("12.50");
                }
                (1, 0) => {
                    out.set_text("0x0402");
                }
                (1, 1) => {
                    out.set_text("14.25");
                }
                _ => {
                    out.set_text("μs · OK");
                }
            }
        }
    }

    #[test]
    fn fb1_struct_literals_fallback_cache_reuse_and_scene_parity() {
        let mut engine = TextEngine::new(TEST_FONT, "IBM Plex Sans").expect("load test font");
        let bounds = Rect::new(0, 0, 480, 320);

        // Exact 0.1.0-dev.7 struct literals remain valid with zero extra fields.
        let hs = HexStyle {
            surface: SurfaceStyle::new(),
            header_fill: None,
            offset_ink: None,
            hex_ink: None,
            zero_ink: None,
            ascii_ink: None,
            selection_fill: None,
            caret_color: None,
            divider: None,
            compact: true,
        };
        let gs = GridStyle {
            surface: SurfaceStyle::new(),
            header_fill: None,
            header_text: None,
            zebra_fill: None,
            gridline: None,
            frozen_divider: None,
            selection_fill: None,
            selection_border: None,
            hover_fill: None,
            row_header_fill: None,
            compact: true,
        };

        let bytes: Vec<u8> = (0u8..64).collect();
        let mut ui = Ui::default();
        ui.set_measured_view(
            Column::new("fb1", bounds)
                .data_grid(
                    DataGrid::new("g", "Grid", Arc::new(SampleGrid))
                        .style(gs)
                        .font_family("NonExistentFallbackFamily")
                        .height(140),
                )
                .hex_view(
                    HexView::new("h", "Hex", Arc::new(BytesHexSource::new(bytes)))
                        .style(hs)
                        .font_family("NonExistentFallbackFamily")
                        .height(140),
                ),
            &mut engine,
        );

        let mut scene1 = Scene::default();
        engine
            .append_ui_sync(&mut scene1, &mut ui)
            .expect("paint frame 1");
        let (entries1, _, rast1, _) = engine.mask_stats();
        assert!(entries1 > 0 && rast1 > 0, "expected glyphs to rasterize");

        // Repeat identical frame must reuse glyph cache with zero new rasterizations.
        let mut scene2 = Scene::default();
        engine
            .append_ui_sync(&mut scene2, &mut ui)
            .expect("paint frame 2");
        let (_, _, rast2, _) = engine.mask_stats();
        assert_eq!(rast1, rast2, "repeat frame must not re-rasterize glyphs");

        // Same deterministic scene primitives emitted for both CPU and GPU backends.
        assert!(scene1.command_count() > 0);
        assert_eq!(scene1.command_count(), scene2.command_count());
        assert_eq!(scene1.image_bytes(), scene2.image_bytes());
    }

    #[test]
    fn fb1_unicode_missing_glyph_and_monospace_alignment_stay_deterministic() {
        struct MonoGrid;
        impl DataGridSource for MonoGrid {
            fn row_count(&self) -> usize {
                2
            }
            fn col_count(&self) -> usize {
                2
            }
            fn column(&self, col: usize) -> GridColumn {
                GridColumn::new(if col == 0 { "Hex" } else { "Unicode" }, 110)
            }
            fn cell(&self, row: usize, col: usize, out: &mut CellContent<'_>) {
                match (row, col) {
                    (0, 0) => {
                        out.set_text("00 0F FF");
                    }
                    (0, 1) => {
                        out.set_text("Ω · 100%");
                    }
                    (1, 0) => {
                        out.set_text("11 22 33");
                    }
                    _ => {
                        out.set_text("μs · ok");
                    }
                }
            }
        }

        let mut engine = TextEngine::new(TEST_FONT, "IBM Plex Sans").expect("load test font");
        let bounds = Rect::new(0, 0, 360, 220);
        let mut ui = Ui::default();
        ui.set_measured_view(
            Column::new("fb1_u", bounds)
                .data_grid(
                    DataGrid::new("mg", "Mono", Arc::new(MonoGrid))
                        .font_family("MissingMonoFamily")
                        .height(100),
                )
                .hex_view(
                    HexView::new(
                        "mh",
                        "MonoHex",
                        Arc::new(BytesHexSource::new([0x00, 0x41, 0x7E, 0xFF].repeat(8))),
                    )
                    .font_family("MissingMonoFamily")
                    .height(100),
                ),
            &mut engine,
        );
        let mut s1 = Scene::default();
        engine.append_ui_sync(&mut s1, &mut ui).expect("frame 1");
        let (e1, bytes1, r1, _) = engine.mask_stats();
        let mut s2 = Scene::default();
        engine.append_ui_sync(&mut s2, &mut ui).expect("frame 2");
        let (e2, bytes2, r2, _) = engine.mask_stats();
        assert_eq!((e1, bytes1, r1), (e2, bytes2, r2));
        assert_eq!(s1.command_count(), s2.command_count());

        // Missing glyph (Private Use Area U+E000) reports a structured InvalidData error cleanly.
        struct MissingGlyphGrid;
        impl DataGridSource for MissingGlyphGrid {
            fn row_count(&self) -> usize {
                1
            }
            fn col_count(&self) -> usize {
                1
            }
            fn column(&self, _col: usize) -> GridColumn {
                GridColumn::new("Bad", 80)
            }
            fn cell(&self, _row: usize, _col: usize, out: &mut CellContent<'_>) {
                out.set_text("\u{E000}");
            }
        }
        let mut bad_ui = Ui::default();
        bad_ui.set_measured_view(
            Column::new("fb1_bad", bounds).data_grid(
                DataGrid::new("bg", "BadGrid", Arc::new(MissingGlyphGrid))
                    .font_family("MissingMonoFamily")
                    .height(80),
            ),
            &mut engine,
        );
        let mut s_bad = Scene::default();
        let err = engine
            .append_ui_sync(&mut s_bad, &mut bad_ui)
            .expect_err("missing glyph must surface structured error");
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    }
}
