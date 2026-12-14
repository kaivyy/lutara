//! Renderer-free Professional Editor Toolkit example using `lutara::prelude::*`.
//! Demonstrates Timeline, Node Graph, Inspector, Hierarchy, Command Registry,
//! Undo/Redo HistoryStack, and cross-panel LinkedInteraction without a GPU.
use lutara::editor::{
    ClipId, ClipSpec, CommandId, CommandRegistry, CommandSpec, CurveEasing, HierarchyAction,
    HierarchyNode, HierarchyState, HistoryStack, InspectorGroup, InspectorProposal, InspectorRow,
    InspectorState, KeyframeId, KeyframeSpec, LinkedInteraction, Modifiers, NodeGraphState, NodeId,
    NodeSpec, PortDir, PortId, PortSpec, PortType, PropertyId, PropertyValue, Shortcut,
    TimelineProposal, TimelineState, TrackId, TrackSpec, format_timecode,
};
use lutara::prelude::*;

fn main() {
    let mut ui = Ui::default();
    ui.set_view(
        Column::new("studio", Rect::new(0, 0, 1280, 800))
            .theme(Theme::studio())
            .card(Card::new("Timeline", Column::nested("tl").height(220)))
            .card(Card::new("NodeGraph", Column::nested("ng").height(240)))
            .button(
                Button::themed("inspector", "Inspector")
                    .icon(IconKind::Sliders)
                    .align(TextAlign::Start),
            ),
    );

    let mut tl = TimelineState::default();
    let tracks = vec![TrackSpec {
        id: TrackId(1),
        parent: None,
        depth: 0,
        name: "Camera Rig".into(),
        color: Color::rgb(96, 168, 250),
        collapsed: false,
        muted: false,
        solo: false,
        locked: false,
    }];
    let clips = vec![ClipSpec {
        id: ClipId(10),
        track: TrackId(1),
        start: 500,
        end: 3500,
        label: "Hero Dolly".into(),
        color: Color::rgb(96, 168, 250),
        has_waveform: false,
    }];
    let keys = vec![KeyframeSpec {
        id: KeyframeId(100),
        track: TrackId(1),
        time: 1200,
        value: 0.75,
        in_tangent: [-0.2, 0.0],
        out_tangent: [0.25, 0.1],
        easing: CurveEasing::Bezier,
    }];
    assert_eq!(
        tl.handle_key(Key::Space, false),
        Some(TimelineProposal::TogglePlayback)
    );
    tl.playhead = 1200;
    assert_eq!(
        format_timecode(tl.playhead, tl.ticks_per_second),
        "00:01.200"
    );

    let nodes = vec![
        NodeSpec {
            id: NodeId(1),
            title: "Albedo Texture".into(),
            category: "Input".into(),
            accent: PortType::Image.color(),
            rect: Rect::new(40, 40, 200, 110),
            ports: vec![PortSpec {
                id: PortId(1),
                label: "Color".into(),
                dir: PortDir::Output,
                port_type: PortType::Image,
                value_hint: "2K".into(),
            }],
            group: None,
            collapsed: false,
        },
        NodeSpec {
            id: NodeId(2),
            title: "Color Grade".into(),
            category: "Color".into(),
            accent: PortType::Color.color(),
            rect: Rect::new(320, 60, 210, 110),
            ports: vec![PortSpec {
                id: PortId(2),
                label: "Source".into(),
                dir: PortDir::Input,
                port_type: PortType::Image,
                value_hint: "".into(),
            }],
            group: None,
            collapsed: false,
        },
    ];
    assert!(NodeGraphState::validate_connection(
        &nodes,
        NodeId(1),
        PortId(1),
        NodeId(2),
        PortId(2),
        |_, a, _, b| a.port_type == b.port_type
    ));

    let groups = vec![InspectorGroup {
        id: 1,
        title: "Camera".into(),
        collapsed: false,
        rows: vec![InspectorRow::new(
            PropertyId(1),
            "Focal Length",
            PropertyValue::Number {
                value: 35.0,
                min: 14.0,
                max: 200.0,
                step: 1.0,
                unit: "mm",
            },
        )],
    }];
    let mut insp = InspectorState::default();
    insp.handle_key(&groups, Key::ArrowDown);
    assert_eq!(
        insp.handle_key(&groups, Key::ArrowRight),
        Some(InspectorProposal::SetNumber(PropertyId(1), 36.0))
    );

    let hierarchy = vec![HierarchyNode {
        id: 1,
        parent: None,
        depth: 0,
        label: "Main Scene".into(),
        kind: IconKind::Layers,
        has_children: false,
        expanded: false,
        visible: true,
        locked: false,
        badge: None,
    }];
    let mut hstate = HierarchyState::default();
    assert_eq!(
        hstate.handle_key(&hierarchy, Key::ArrowDown, false),
        Some(HierarchyAction::Select(vec![1]))
    );

    let mut reg = CommandRegistry::default();
    reg.register(CommandSpec {
        id: CommandId("timeline.play"),
        label: "Toggle Playback".into(),
        category: "Timeline",
        shortcut: Some(Shortcut {
            modifiers: Modifiers::default(),
            key: Key::Space,
            label: "Space",
        }),
        enabled: true,
    });
    assert!(reg.detect_conflicts().is_empty());

    let mut hist = HistoryStack::new(16);
    assert!(hist.begin(1, "Scrub", 0i64));
    assert!(hist.commit(1, 1200i64));
    assert_eq!(hist.undo(), Some(0));

    let mut linked = LinkedInteraction::default();
    assert!(linked.select_series(1, 1, true));
    let _ = (tracks, clips, keys);
    println!(
        "editor_toolkit ok: nodes={} tracks=1 playhead={} linked_rev={}",
        nodes.len(),
        format_timecode(tl.playhead, tl.ticks_per_second),
        linked.revision
    );
}
