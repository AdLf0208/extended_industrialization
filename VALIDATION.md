# Validation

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
| in-game | `tools/e2e.sh` on the launcher-built game | `PASS` + `EXIT:0` — `evidence/extended_industrialization-e2e/e2e-launcher.log` |
| counterfactual | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST: the filling recipe gave minecraft:potion(minecraft:water) x1, so the assertion is alive` + `EXIT:1` — `e2e-launcher-selftest.log` |
| control | the same script with `GAME=$CONTROL_GAME` (the same Nightly, no package) | `FAIL: expected extended_industrialization:electric_canning_machine at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py extended_industrialization-e2e --strict` | `logs=3 ok=3 missing-exit=0 bad-exit=0` |

Every log prints the package's sha256 and size it was run against (and `sdk-test.log` the three
source hashes). The launcher build used for the in-game legs is
`native-0a875da-94e62dee31b3`, exported to `~/.cache/horizon-e2e/0a875da/extended_industrialization/`;
its `horizon-native-mods/extended_industrialization/` tree is **byte-identical** to the port's
`src/`, `assets/`, `data/`, `horizon-mod.toml` and `Cargo.toml`.

No historical version exists: this is the port's first package, so there is no patch version to
bump from.
