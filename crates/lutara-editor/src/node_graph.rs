//! Virtualized node graph editor with typed nodes/ports, cubic Bézier wiring,
//! validation callbacks, groups, marquee multi-selection, minimap, and keyboard nav.
use lutara_core::{Color, Rect};
use lutara_ui::{Drawing, Key, Subject};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PortId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ConnectionId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GroupId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortDir {
    Input,
    Output,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortShape {
    Circle,
    Diamond,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortType {
    Float,
    Vec,
    Color,
    Image,
    Audio,
    Signal,
    Custom(u16),
}

impl PortType {
    pub const fn color(self) -> Color {
        match self {
            Self::Float => Color::rgb(96, 168, 250),
            Self::Vec => Color::rgb(167, 139, 250),
            Self::Color => Color::rgb(251, 191, 36),
            Self::Image => Color::rgb(52, 211, 153),
            Self::Audio => Color::rgb(249, 115, 22),
            Self::Signal => Color::rgb(56, 189, 248),
            Self::Custom(_) => Color::rgb(226, 232, 240),
        }
    }

    pub const fn shape(self) -> PortShape {
        match self {
            Self::Float | Self::Signal => PortShape::Circle,
            Self::Vec | Self::Color => PortShape::Diamond,
            Self::Image | Self::Audio | Self::Custom(_) => PortShape::Square,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortSpec {
    pub id: PortId,
    pub label: String,
    pub dir: PortDir,
    pub port_type: PortType,
    pub value_hint: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeSpec {
    pub id: NodeId,
    pub title: String,
    pub category: String,
    pub accent: Color,
    pub rect: Rect,
    pub ports: Vec<PortSpec>,
    pub group: Option<GroupId>,
    pub collapsed: bool,
}

impl NodeSpec {
    pub const HEADER_HEIGHT: i32 = 28;
    pub const PORT_ROW_HEIGHT: i32 = 24;

    /// Compute the exact world-space center of `port_id` on this node.
    pub fn port_position(&self, port_id: PortId) -> Option<[f64; 2]> {
        let [l, t, r, _] = self.rect.edges();
        let mut in_row = 0;
        let mut out_row = 0;
        for port in &self.ports {
            let (x, row) = match port.dir {
                PortDir::Input => {
                    let row = in_row;
                    in_row += 1;
                    (l as f64, row)
                }
                PortDir::Output => {
                    let row = out_row;
                    out_row += 1;
                    (r as f64, row)
                }
            };
            if port.id == port_id {
                let y = if self.collapsed {
                    t as f64 + Self::HEADER_HEIGHT as f64 * 0.5
                } else {
                    t as f64
                        + Self::HEADER_HEIGHT as f64
                        + 14.0
                        + row as f64 * Self::PORT_ROW_HEIGHT as f64
                };
                return Some([x, y]);
            }
        }
        None
    }

    pub fn port(&self, id: PortId) -> Option<&PortSpec> {
        self.ports.iter().find(|p| p.id == id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectionSpec {
    pub id: ConnectionId,
    pub from_node: NodeId,
    pub from_port: PortId,
    pub to_node: NodeId,
    pub to_port: PortId,
    pub color: Color,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeGroupSpec {
    pub id: GroupId,
    pub title: String,
    pub rect: Rect,
    pub color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MinimapRect {
    pub bounds: Rect,
    pub world_bounds: Rect,
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeGraphAction {
    SelectNodes(Vec<NodeId>),
    MoveNodes {
        ids: Vec<NodeId>,
        dx: i32,
        dy: i32,
    },
    ProposeConnect {
        from_node: NodeId,
        from_port: PortId,
        to_node: NodeId,
        to_port: PortId,
    },
    DeleteSelected,
    OpenContextMenu {
        world_pos: [f64; 2],
        target: Option<NodeId>,
    },
    ActivateNode(NodeId),
}

#[derive(Clone, Debug)]
pub struct NodeGraphState {
    pub revision: u64,
    pub pan: [f64; 2],
    pub zoom: f64,
    pub grid_snap: i32,
    pub selected_nodes: Vec<NodeId>,
    pub selected_connections: Vec<ConnectionId>,
    pub focused_node: Option<NodeId>,
    pub marquee: Option<Rect>,
    pub active_wire: Option<(NodeId, PortId, [f64; 2])>,
}

impl Default for NodeGraphState {
    fn default() -> Self {
        Self {
            revision: 1,
            pan: [0.0, 0.0],
            zoom: 1.0,
            grid_snap: 8,
            selected_nodes: Vec::new(),
            selected_connections: Vec::new(),
            focused_node: None,
            marquee: None,
            active_wire: None,
        }
    }
}

impl NodeGraphState {
    pub fn world_to_view(&self, viewport: Rect, p: [f64; 2]) -> [f64; 2] {
        let [l, t, _, _] = viewport.edges();
        [
            l as f64 + (p[0] + self.pan[0]) * self.zoom,
            t as f64 + (p[1] + self.pan[1]) * self.zoom,
        ]
    }

    pub fn view_to_world(&self, viewport: Rect, p: [f64; 2]) -> [f64; 2] {
        let [l, t, _, _] = viewport.edges();
        let z = self.zoom.max(0.05);
        [
            (p[0] - l as f64) / z - self.pan[0],
            (p[1] - t as f64) / z - self.pan[1],
        ]
    }

    pub fn visible_world_rect(&self, viewport: Rect) -> Rect {
        let [l, t, r, b] = viewport.edges();
        let tl = self.view_to_world(viewport, [l as f64, t as f64]);
        let br = self.view_to_world(viewport, [r as f64, b as f64]);
        let x0 = tl[0].floor() as i32;
        let y0 = tl[1].floor() as i32;
        let x1 = br[0].ceil() as i32;
        let y1 = br[1].ceil() as i32;
        Rect::new(
            x0,
            y0,
            x1.saturating_sub(x0).max(1),
            y1.saturating_sub(y0).max(1),
        )
    }

    /// Query only nodes intersecting the visible viewport (bounded O(visible) rendering & hit testing).
    pub fn visible_nodes<'a>(&self, viewport: Rect, nodes: &'a [NodeSpec]) -> Vec<&'a NodeSpec> {
        let vis = self.visible_world_rect(viewport);
        nodes
            .iter()
            .filter(|n| n.rect.intersect(vis).is_some())
            .collect()
    }

    /// Bounded hit test over visible nodes and their ports (in reverse painter order).
    pub fn hit_test(
        &self,
        viewport: Rect,
        nodes: &[NodeSpec],
        view_pos: [f64; 2],
    ) -> Option<Subject> {
        let world = self.view_to_world(viewport, view_pos);
        let vis = self.visible_world_rect(viewport);
        let port_radius = 9.0 / self.zoom.max(0.25);
        for node in nodes.iter().rev() {
            if node.rect.intersect(vis).is_none() {
                continue;
            }
            for port in &node.ports {
                if let Some(pp) = node.port_position(port.id)
                    && (world[0] - pp[0]).hypot(world[1] - pp[1]) <= port_radius
                {
                    return Some(Subject::Port {
                        node: node.id.0,
                        output: port.dir == PortDir::Output,
                    });
                }
            }
            if node
                .rect
                .contains(world[0].floor() as i32, world[1].floor() as i32)
            {
                return Some(Subject::Node(node.id.0));
            }
        }
        None
    }

    /// Validate a connection proposal using port direction, non-self-loop, and caller callback.
    pub fn validate_connection(
        nodes: &[NodeSpec],
        from_node: NodeId,
        from_port: PortId,
        to_node: NodeId,
        to_port: PortId,
        mut allow: impl FnMut(&NodeSpec, &PortSpec, &NodeSpec, &PortSpec) -> bool,
    ) -> bool {
        if from_node == to_node {
            return false;
        }
        let (Some(a), Some(b)) = (
            nodes.iter().find(|n| n.id == from_node),
            nodes.iter().find(|n| n.id == to_node),
        ) else {
            return false;
        };
        let (Some(pa), Some(pb)) = (a.port(from_port), b.port(to_port)) else {
            return false;
        };
        pa.dir == PortDir::Output && pb.dir == PortDir::Input && allow(a, pa, b, pb)
    }

    /// Compute nodes selected by a world-space marquee rectangle.
    pub fn marquee_select(nodes: &[NodeSpec], marquee_world: Rect) -> Vec<NodeId> {
        nodes
            .iter()
            .filter(|n| n.rect.intersect(marquee_world).is_some())
            .map(|n| n.id)
            .collect()
    }

    /// Compute cubic Bézier control points `[p0, c1, c2, p3]` for a smooth wire.
    pub fn wire_bezier(from: [f64; 2], to: [f64; 2]) -> [[f64; 2]; 4] {
        let bend = ((to[0] - from[0]).abs() * 0.48).clamp(36.0, 240.0);
        [from, [from[0] + bend, from[1]], [to[0] - bend, to[1]], to]
    }

    /// Keyboard navigation across visible nodes (Tab/Arrows/Enter/Delete/Escape).
    pub fn handle_key(
        &mut self,
        viewport: Rect,
        nodes: &[NodeSpec],
        key: Key,
    ) -> Option<NodeGraphAction> {
        let vis = self.visible_nodes(viewport, nodes);
        if vis.is_empty() {
            return None;
        }
        match key {
            Key::Tab | Key::ArrowRight | Key::ArrowDown => {
                let next = self
                    .focused_node
                    .and_then(|id| vis.iter().position(|n| n.id == id))
                    .map(|i| (i + 1) % vis.len())
                    .unwrap_or(0);
                let id = vis[next].id;
                self.focused_node = Some(id);
                self.selected_nodes = vec![id];
                Some(NodeGraphAction::SelectNodes(vec![id]))
            }
            Key::BackTab | Key::ArrowLeft | Key::ArrowUp => {
                let prev = self
                    .focused_node
                    .and_then(|id| vis.iter().position(|n| n.id == id))
                    .map(|i| (i + vis.len() - 1) % vis.len())
                    .unwrap_or(vis.len() - 1);
                let id = vis[prev].id;
                self.focused_node = Some(id);
                self.selected_nodes = vec![id];
                Some(NodeGraphAction::SelectNodes(vec![id]))
            }
            Key::Enter => self.focused_node.map(NodeGraphAction::ActivateNode),
            Key::Delete | Key::Backspace => {
                (!self.selected_nodes.is_empty()).then_some(NodeGraphAction::DeleteSelected)
            }
            Key::Escape => {
                self.active_wire = None;
                self.marquee = None;
                None
            }
            _ => None,
        }
    }

    /// Compute the bounding rectangle of the entire graph for a bounded corner minimap.
    pub fn minimap_bounds(nodes: &[NodeSpec], minimap_rect: Rect) -> Option<MinimapRect> {
        let first = nodes.first()?;
        let [mut l, mut t, mut r, mut b] = first.rect.edges();
        for n in &nodes[1..] {
            let [nl, nt, nr, nb] = n.rect.edges();
            l = l.min(nl);
            t = t.min(nt);
            r = r.max(nr);
            b = b.max(nb);
        }
        let pad = 64;
        Some(MinimapRect {
            bounds: minimap_rect,
            world_bounds: Rect::new(
                l - pad,
                t - pad,
                (r - l + pad * 2).max(1),
                (b - t + pad * 2).max(1),
            ),
        })
    }

    /// Register visible nodes into Lutara's bounded semantic [`Drawing`].
    pub fn register_semantics(&self, drawing: &mut Drawing, viewport: Rect, nodes: &[NodeSpec]) {
        for n in self.visible_nodes(viewport, nodes) {
            let [nl, nt, nr, nb] = n.rect.edges();
            let a = self.world_to_view(viewport, [nl as f64, nt as f64]);
            let b = self.world_to_view(viewport, [nr as f64, nb as f64]);
            let r = Rect::new(
                a[0].round() as i32,
                a[1].round() as i32,
                (b[0] - a[0]).round().max(1.0) as i32,
                (b[1] - a[1]).round().max(1.0) as i32,
            );
            let _ = drawing.add(
                Subject::Node(n.id.0),
                r,
                self.selected_nodes.contains(&n.id),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_graph_culling_validation_marquee_and_keyboard() {
        let nodes = vec![
            NodeSpec {
                id: NodeId(1),
                title: "Oscillator".into(),
                category: "Source".into(),
                accent: PortType::Signal.color(),
                rect: Rect::new(40, 60, 180, 100),
                ports: vec![PortSpec {
                    id: PortId(10),
                    label: "Out".into(),
                    dir: PortDir::Output,
                    port_type: PortType::Signal,
                    value_hint: "440 Hz".into(),
                }],
                group: None,
                collapsed: false,
            },
            NodeSpec {
                id: NodeId(2),
                title: "Filter".into(),
                category: "DSP".into(),
                accent: PortType::Float.color(),
                rect: Rect::new(320, 80, 180, 100),
                ports: vec![
                    PortSpec {
                        id: PortId(20),
                        label: "In".into(),
                        dir: PortDir::Input,
                        port_type: PortType::Signal,
                        value_hint: "".into(),
                    },
                    PortSpec {
                        id: PortId(21),
                        label: "Out".into(),
                        dir: PortDir::Output,
                        port_type: PortType::Signal,
                        value_hint: "".into(),
                    },
                ],
                group: None,
                collapsed: false,
            },
            NodeSpec {
                id: NodeId(3),
                title: "Offscreen".into(),
                category: "Hidden".into(),
                accent: PortType::Image.color(),
                rect: Rect::new(5000, 5000, 180, 100),
                ports: vec![],
                group: None,
                collapsed: false,
            },
        ];
        let mut g = NodeGraphState::default();
        let vp = Rect::new(0, 0, 800, 600);
        assert_eq!(g.visible_nodes(vp, &nodes).len(), 2);
        assert!(NodeGraphState::validate_connection(
            &nodes,
            NodeId(1),
            PortId(10),
            NodeId(2),
            PortId(20),
            |_, pa, _, pb| pa.port_type == pb.port_type,
        ));
        assert!(!NodeGraphState::validate_connection(
            &nodes,
            NodeId(1),
            PortId(10),
            NodeId(1),
            PortId(10),
            |_, _, _, _| true,
        ));
        assert_eq!(
            NodeGraphState::marquee_select(&nodes, Rect::new(0, 0, 520, 220)),
            vec![NodeId(1), NodeId(2)]
        );
        assert_eq!(
            g.handle_key(vp, &nodes, Key::Tab),
            Some(NodeGraphAction::SelectNodes(vec![NodeId(1)]))
        );
        assert_eq!(
            g.handle_key(vp, &nodes, Key::Tab),
            Some(NodeGraphAction::SelectNodes(vec![NodeId(2)]))
        );
    }
}
