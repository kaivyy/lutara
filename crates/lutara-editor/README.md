# lutara-editor

Optional professional editor toolkit primitives (multitrack timeline, node graph, property inspector, scene hierarchy, command registry, transform gizmos, thumbnail cache, and linked sessions) for the [Lutara](https://github.com/kaivyy/lutara) GUI framework by KaivyLabs.

Adds zero external dependencies beyond `lutara-core` and `lutara-ui`. Most applications should enable the `editor` feature on the [`lutara`](https://github.com/kaivyy/lutara) facade crate.

Status: development preview (`0.1.0-dev.10`). Dual-licensed under `MIT OR Apache-2.0`.

## Component conventions

The development tree adds diff_view for aligned records and gradient_editor for one selected ramp stop. Both use ordinary UI controls.
