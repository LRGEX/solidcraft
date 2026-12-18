APPROVE — Use a scratch archive for both measurements.

- Archive the pinned release baseline `dbdaf90bae72c43232a34de54225f803f116dc90` explicitly. Record `ac08cb909a83` separately as the current dev revision.
- Measure the untouched cold build first, then apply a comment-only edit to a compiled Rust file in the scratch copy. Reuse the isolated target and confirm Cargo recompiles the affected crate. Label this a warm-cache rebuild and record whether compiler incremental compilation is enabled.
- Wait for competing builds to finish. Preserve all user caches, isolate application state, and keep launch tokens out of logs.
- Compare sample bodies and features before saving and after reopening. Record missing evidence as a blocker.
- Verify the documentation-only change with `git status --short`, which includes untracked files. No new regression test is required.
