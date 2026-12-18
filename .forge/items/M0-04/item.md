ITEM: M0-04 — Add permanent desktop cloud integration boundaries and isolate OneDrive behind a Rust interface
TIER: 2
KIND: code
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
TEST-CMD: cargo xtask ci
NEW-CODE: true
SYMPTOM: The desktop needs a permanent integration boundary independent of provider types.

Use the reviewed hook map. Keep a small Rust boundary with provider-neutral IDs, capability reporting and a fake for tests. Wire desktop unconditionally. Preserve offline account-free local use and wasm builds. No removable cloud switch, network login, placeholder UI or extra providers. Verify dependency direction and local save behavior.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.
