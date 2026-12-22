//! Professional editor toolkit primitives for Lutara (Phase 4E-D + 4E-B/C closure).
//!
//! Application-owned models, bounded viewport work, zero external dependencies
//! beyond Lutara's own core/UI crates, and `#![forbid(unsafe_code)]`.
#![forbid(unsafe_code)]

pub mod assets;
pub mod commands;
mod diff;
pub use diff::{DiffRow, diff_view};
pub mod gizmo;
mod gradient;
pub use gradient::gradient_editor;
pub mod hierarchy;
pub mod inspector;
pub mod linked;
pub mod node_graph;
pub mod timeline;

pub use assets::{AssetBrowserState, AssetKind, AssetMeta, AssetProvider, ThumbnailCache};
pub use commands::{
    CommandId, CommandPaletteState, CommandRegistry, CommandSpec, HistoryStack, HistoryTransaction,
    Modifiers, Shortcut, ShortcutConflict,
};
pub use gizmo::{
    AlignmentGuide, GizmoAxis, GizmoMode, GizmoState, MarqueeSelection, PenSample, PenStrokeMod,
    SnapGuides, TransformGizmo2D,
};
pub use hierarchy::{
    DropPosition, HierarchyAction, HierarchyNode, HierarchyState, LayerDropProposal,
};
pub use inspector::{
    InspectorGroup, InspectorProposal, InspectorRow, InspectorState, PropertyId, PropertyValue,
    ScrubPrecision, parse_scrub_expression,
};
pub use linked::{LinkedFocus, LinkedInteraction};
pub use node_graph::{
    ConnectionId, ConnectionSpec, GroupId, MinimapRect, NodeGraphAction, NodeGraphState, NodeId,
    NodeSpec, PortDir, PortId, PortShape, PortSpec, PortType,
};
pub use timeline::{
    ClipId, ClipSpec, CurveEasing, KeyframeId, KeyframeSpec, MarkerId, TimelineMarker,
    TimelineProposal, TimelineState, TrackId, TrackSpec, format_timecode,
};
