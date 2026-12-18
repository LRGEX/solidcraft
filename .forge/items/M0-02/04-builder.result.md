Committed `docs/cloud/windows-baseline.md` only (`d26cba0896`), recording:

- Pinned scratch archive of `dbdaf90bae72c43232a34de54225f803f116dc90` (tree `19369fcdc40b99cfafea40ff90b0b5240d3d9bf0`), with current dev `ac08cb909a83e9554571e2b2eb8ff13992852aaa` noted separately.
- Preflight hardware/toolchain, no competing builds, free-space figures, and isolated fresh target `E:\solidcraft-m0-02-target-cold`.
- Cold build command with 16 bounded jobs and release incremental disabled; measured 52+ minutes before still linking the final `solidcraft` binary, peak working set 20,798,083,072 bytes and peak private 27,173,244,928 bytes, isolated target 12,309,710,050 bytes in 7,349 files.
- Explicit blockers: cold build did not complete within the builder session, so no `solidcraft.exe` was available; launch/save/reopen verification and warm-cache rebuild remain unmeasured. No smoke scripts were run, no caches or repository `target` were touched, and the build processes started for this run were stopped before finishing.

DONE d26cba0896
