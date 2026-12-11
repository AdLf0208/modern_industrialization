# Validation — the SDK ladder (slice 21 2026-12-11 at pin 11cd443; slices 1–20 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.20** (slice 21: the jar's 9 plain
`<mat>_large_plate` items that have a macerator row are registered and their 9 macerator
large-plate rows carried — 280 macerator rows, 282 jar rows with the coke oven's two;
`blastproof_alloy_large_plate` and `nuclear_alloy_large_plate` have no jar macerator row and no
dust, so they stay unregistered):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **102 passed; 0 failed** (100 slices 1–20 + 2 slice 21) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0 (predecessor); check clean (`sdk-fmt-check-largeplates.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443`, 376 API items (`sdk-build-largeplates.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-largeplates.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **706,470 B**, SHA-256 `9a601ffd6551af749f336ccac21550fcf0e3e1d73fe79acf6e38cf67828753e8`, **1761 entries**, `0.2.20 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 102 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py` (38 files written) + `--check`; `tools/carry_recipes.py` (262 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-largeplates-default.log`) |
| fail-capability (slice 21's) | `SELFTEST=material` leg (inverts the AL aluminum-large-plate assertion first) | **FAIL** + `EXIT:1` (`e2e-largeplates-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-largeplates.log`, `sdk-test.log`,
`sdk-test-red-largeplates.log`, `sdk-clippy-largeplates.log`, `sdk-fmt-check-largeplates.log`,
`sdk-build-largeplates.log`, `sdk-check-largeplates.log`,
`sdk-fits-largeplates.log`, `sdk-verify-largeplates.log`, `gen-materials-largeplates.log`,
`largeplates-gen-check.log`, `launcher-build-largeplates.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-largeplates-default.log`,
`e2e-largeplates-selftest.log`).

**Slice 21's red proof**: `sdk-test-red-largeplates.log` — the two new large-plate tests and
the 280-row count with nothing implemented, exit **101** (99 passed, 3 failed: bench `None` vs
`Some(50)`, missing large-plate row, count mismatch).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–20 and adds slice 21's leg AL: every new large
plate give-accepted, and one `aluminum_large_plate` at 10,000 FE runs to exactly 4
`aluminum_dust` for 400 EU (readout `6000/32000 FE`, plate consumed) inside the 60-tick wait;
smelting legs V/AZ/X still pass in the same run. `SELFTEST=material` inverts the AL assertion
(`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no visual claim is made.
