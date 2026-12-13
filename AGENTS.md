# Hand Motion

- Read README.md for implemented behavior, docs/design.ja.md for the broader goal, and tests/physics.rs for numerical checks. Keep proposed work separate from observed evidence.
- Consult the latest official release of rebuildup/aude-skills for design, naming, engineering decisions and quality. Version evidence is recorded in results/verification.md.
- Keep physics and geometry in the Rust crate shared between native and Wasm. Camera, materials and video encoding belong to tools. No forced pen pose or hidden impulses.
- Use offline Cargo with the supplied vendor tree. For local changes run the affected tests. For a changed bake compare the two targets with tools/check.mjs. Record unresolved visual or physical failures explicitly.
- Use release-driven integration when a GitHub remote is established. Do not merge a release into main without the owner's explicit approval in the current thread.
