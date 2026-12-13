# Framework source audit

Record checkout path, exact Git HEAD, tracked worktree status, and inspection limits. Link the inventory and reuse its workspace map. State whether anything was built or measured.

## Findings

Cover lifecycle and architecture, reactive state and events, layout and invalidation, GPU and CPU rendering, primitives and batching, textures and glyph caches, typography and accessibility, memory and resource ownership, idle scheduling, build and feature costs, headless testing, visualization and 3D, and licensing and provenance.

For each significant finding record:

| Field | Evidence to record |
| --- | --- |
| Classification | VERIFIED, INFERRED, UNVERIFIED, or MEASURED |
| Revision | Exact commit, directly or through a report-wide pinned revision |
| Source | Checkout-relative path, symbol, and inclusive line range |
| Mechanism | What the source shows and which features or targets apply |
| Benefits and trade-offs | Expected effects, with assumptions identified |
| Lutara relevance | What to learn, avoid, or benchmark |

VERIFIED means directly supported by inspected source at the pinned revision. INFERRED means a consequence or interpretation supported by source but awaiting validation. UNVERIFIED means evidence is missing within the audit scope. MEASURED requires a reproducible command or procedure, workload, hardware, OS, compiler, features, revision, and results.

## Decisions and follow-up

Summarize practices worth studying, approaches to avoid or defer, and hypotheses to benchmark under equivalent workloads. Record source and asset exclusions, untraced paths, platform uncertainty, and license questions separately. Update the research index and project checklist once the audit deliverable is verified.
