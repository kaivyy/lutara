//! Beginner-friendly virtualized HexView example (logic-only, GPU-free).
//! Demonstrates: concrete byte editing, 1 GiB pull-based lazy HexSource,
//! nibble-preserving hex + ASCII editing, and agent-friendly semantics.
use std::sync::Arc;

use lutara::{
    Action, BytesHexSource, Column, ElementId, HexEvent, HexHighlight, HexPane, HexSource,
    HexStyle, HexView, Input, Key, KeyState, Label, LabelTone, Rect, Theme, Ui,
};

struct LazyRomImage {
    len: u64,
}

impl HexSource for LazyRomImage {
    fn len(&self) -> u64 {
        self.len
    }

    fn read_range(&self, offset: u64, out: &mut [u8]) -> usize {
        if offset >= self.len {
            return 0;
        }
        let n = (self.len - offset).min(out.len() as u64) as usize;
        for (i, slot) in out[..n].iter_mut().enumerate() {
            let addr = offset + i as u64;
            *slot = ((addr.wrapping_mul(17) ^ (addr >> 12)) & 0xFF) as u8;
        }
        n
    }

    fn highlight(&self, offset: u64) -> HexHighlight {
        if offset.is_multiple_of(64) {
            HexHighlight::Accent
        } else {
            HexHighlight::None
        }
    }
}

fn main() {
    // 1. Concrete editable buffer (application owns the bytes and commits proposed edits)
    let rom = Arc::new(BytesHexSource::new(
        b"LUTARA\x00\x01\xAB\xCD\xEF\x10\x20\x7E\x7F\xFF".to_vec(),
    ));
    // 2. 1 GiB lazy binary source (zero 1 GiB allocation)
    let large = Arc::new(LazyRomImage { len: 1_073_741_824 });

    let mut ui = Ui::default();
    ui.set_view(
        Column::new("root", Rect::new(0, 0, 1280, 800))
            .theme(Theme::dark())
            .spacing(16, 12)
            .label(Label::themed("title", "Lutara Virtualized HexView").tone(LabelTone::Heading))
            .hex_view(
                HexView::new("patch", "Editable Header", rom)
                    .height(140)
                    .bytes_per_row(16)
                    .editable(true)
                    .style(HexStyle::new().compact()),
            )
            .hex_view(
                HexView::new("image", "1 GiB Lazy Image", large)
                    .height(480)
                    .bytes_per_row(16)
                    .editable(false),
            ),
    );

    let patch_id = ElementId::hex_view("root", "patch");
    let image_id = ElementId::hex_view("root", "image");

    // Jump to 512 MiB offset inside the 1 GiB lazy image via semantic action
    let img_target = ui
        .semantics()
        .find(|n| n.id == image_id)
        .expect("image node")
        .target;
    ui.perform(img_target, Action::RevealOffset(0x2000_1000));
    let img_sem = ui
        .semantics()
        .find(|n| n.id == image_id)
        .unwrap()
        .hex
        .unwrap();
    assert_eq!(img_sem.total_bytes, 1_073_741_824);
    assert_eq!(img_sem.caret_offset, 0x2000_1000);

    // Edit byte 8 (0xAB -> 0x3B preserving untouched low nibble via single nibble + Enter)
    let patch_target = ui
        .semantics()
        .find(|n| n.id == patch_id)
        .expect("patch node")
        .target;
    ui.perform(patch_target, Action::RevealOffset(8));
    ui.dispatch(Input::Text("3"));
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));

    // Toggle to ASCII pane and edit byte 8 -> 'K'
    ui.dispatch(Input::Key(Key::Enter, KeyState::Down));
    assert_eq!(
        ui.semantics()
            .find(|n| n.id == patch_id)
            .unwrap()
            .hex
            .unwrap()
            .pane,
        HexPane::Ascii
    );
    ui.dispatch(Input::Text("K"));

    let events = ui.take_hex_events(patch_id);
    assert!(events.iter().any(|e| matches!(
        e,
        HexEvent::ByteEdited {
            offset: 8,
            old: 0xAB,
            new: 0x3B
        }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        HexEvent::ByteEdited {
            offset: 8,
            new: b'K',
            ..
        }
    )));

    println!(
        "hex_editor example passed: 1GiB caret=0x{:X}, patch_events={}",
        img_sem.caret_offset,
        events.len()
    );
}
