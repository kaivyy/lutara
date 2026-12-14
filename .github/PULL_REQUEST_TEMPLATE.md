## Summary

- What changed and why?
- Which milestone or issue does this address?

## Verification Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `python3 tools/check-ci-isolation.py` passes (no unapproved dependency drift, no profile leakage, `#![forbid(unsafe_code)]` preserved)
- [ ] Relevant logic / CPU / GPU tests pass (`--locked`)
- [ ] No third-party backend types (`winit`, `wgpu`, `tiny-skia`, `taffy`, `arboard`, `accesskit`) leak into ordinary public UI APIs
- [ ] No secrets, personal paths, or copied reference-framework code/assets are included
- [ ] Documentation (`README.md`, `CHANGELOG.md`, `docs/*`) updated where public behavior or capabilities changed
