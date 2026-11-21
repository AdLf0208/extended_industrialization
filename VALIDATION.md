# Validation

**0.1.1 (2026-11-21, pin `0a875da`)** — slice 2: the LV/MV/HV solar panels and the photovoltaic
cells. The 0.1.0 record follows for the canning machine.

| Check | Command | Result |
|---|---|---|
| the slice's tests (RED) | `cargo test --offline` with the fifteen solar tests and a tick that does nothing | **11 failed / 35 passed** (`left: 0.0, right: 1.0` the sun's efficiency, `left: 0, right: 320` the rate, `left: None, right: Some(1)` the wear) — `evidence/extended_industrialization/sdk-test-red.log` |
| tests | `cargo clean -p extended_industrialization && cargo test --offline` | **55 passed / 0 failed** (`runtime::` 39, `support::` 16) — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings, `Checking extended_industrialization v0.1.1` — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **66,675 B**, `cmp` identical, sha256 `62ddf14a…a9e4`, **62 entries, no `Cargo.lock`** in either archive (the licence and notice travel inside) — `sdk-build.log`, `sdk-build-second.log`, `package.log` |
| check | `cargo horizon-mod check extended_industrialization.hmod` | exit 0 (`extended_industrialization 0.1.1 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, `66675 bytes, SHA-256 62ddf14a…`) — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, exit 0 — `sdk-fits.log` (a tautology) |
| fits (different build) | `BUILD_LOCAL=1 cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, exit 0 — `sdk-fits-other.log` |
| carried-data dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | `4 recipe/loot file(s), every one in the 26.3 dialect (and every requires_tool block has a mineable tag)` |
| gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1** |
| in-game | `tools/e2e.sh` on the launcher-built game | `PASS` + `EXIT:0` — `evidence/extended_industrialization-e2e/e2e-launcher.log` |
| counterfactual (solar) | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST: the LV panel's buffer rose from 2560 to 18240 FE in the sun, so the assertion is alive` + `EXIT:1` — `e2e-launcher-selftest.log` |
| counterfactual (slice 1) | `SELFTEST=filling tools/e2e.sh` | `FAIL: SELFTEST: the filling recipe gave minecraft:potion(minecraft:water) x1, so the assertion is alive` + `EXIT:1` — `e2e-launcher-selftest-filling.log` |
| control | `GAME=$CONTROL_GAME tools/e2e.sh` (the same Nightly, no package) | `FAIL: expected extended_industrialization:electric_canning_machine at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py extended_industrialization-e2e --strict` | `logs=4 ok=4 missing-exit=0 bad-exit=0` |

Every log prints the package's sha256 and size it was run against (`62ddf14a…a9e4`, 66,675 B; the
unit logs also the three source hashes). The launcher build used for the in-game legs is
`native-0a875da-b2fb5f3bcd58`, exported to `~/.cache/horizon-e2e/0a875da/extended_industrialization/`;
its `horizon-native-mods/extended_industrialization/` tree is **byte-identical** to the port's
`src/`, `assets/`, `data/`, `horizon-mod.toml` and `Cargo.toml`. The three 0.1.0 logs are kept under
`evidence/extended_industrialization-e2e/v0.1.0/`.

---

**0.1.0 (2026-11-21, pin `0a875da`)** — slice 1: the electric canning machine.

| Check | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **31 passed / 0 failed** (`runtime::` 24, `support::` 7) — `evidence/extended_industrialization/sdk-test.log`; the red run first (`sdk-test-red.log`) was **10 failed / 11 passed** |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **37,336 B**, `cmp` identical, sha256 `f5f04d87…949c`, **24 entries, no `Cargo.lock`** (the licence and notice travel inside) — `sdk-build.log`, `sdk-build-second.log`, `package.log` |
| check | `cargo horizon-mod check extended_industrialization.hmod` | exit 0 (`… native-mod, format native-1/0a875da…/e59da90…, for 26.3`) — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, exit 0 — `sdk-fits.log` (a tautology) |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, exit 0 — `sdk-fits-other.log` |
| carried-data dialect | `python3 ports/tools/check_261_dialect.py extended_industrialization.hmod` | `every one in the 26.3 dialect` |
| gate | `python3 ports/tools/verify-sdk-package.py extended_industrialization` | **1/1** |
| in-game | `tools/e2e.sh` on the launcher-built game | `PASS` + `EXIT:0` — `evidence/extended_industrialization-e2e/v0.1.0/e2e-launcher.log` |
| counterfactual | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST: the filling recipe gave minecraft:potion(minecraft:water) x1, so the assertion is alive` + `EXIT:1` — `v0.1.0/e2e-launcher-selftest.log` |
| control | the same script with `GAME=$CONTROL_GAME` (the same Nightly, no package) | `FAIL: expected extended_industrialization:electric_canning_machine at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `v0.1.0/e2e-launcher-control.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py extended_industrialization-e2e --strict` | `logs=3 ok=3 missing-exit=0 bad-exit=0` |
