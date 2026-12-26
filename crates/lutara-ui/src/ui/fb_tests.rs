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
}
