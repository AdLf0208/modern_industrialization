# Validation — the SDK ladder (slice 19 2026-12-11 at pin 11cd443; slices 1–18 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.18** (slice 19: the jar's 32 MI
`<mat>_nugget` items and the 12 further `<mat>_tiny_dust` items their rows output are registered
and their 34 macerator nugget rows carried — 261 macerator rows, 263 jar rows with the coke
oven's two; iron/gold nuggets are vanilla items and stay unregistered; 35 of the jar's 54 tiny
dusts are now registered):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **98 passed; 0 failed** (96 slices 1–18 + 2 slice 19) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-fmt-nuggets.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443` (API items in `sdk-build-nuggets.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-nuggets.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **674,309 B**, SHA-256 `8bd16a9df91ee96c81092c12d6a59cd851fd688376aac233a33121279dd8f617`, **1685 entries**, `0.2.18 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 98 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py` (222 files written) + `--check`; `tools/carry_recipes.py` (243 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-nuggets-default.log`) |
| fail-capability (slice 19's) | `SELFTEST=material` leg (inverts the AJ aluminum-nugget assertion first) | **FAIL** + `EXIT:1` (`e2e-nuggets-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-nuggets.log`, `sdk-test.log`,
`sdk-test-red-nuggets.log`, `sdk-clippy-nuggets.log`, `sdk-fmt-nuggets.log`, `sdk-build-nuggets.log`,
`sdk-check-nuggets.log`, `sdk-fits-nuggets.log`, `sdk-verify-nuggets.log`, `gen-materials-nuggets.log`,
`nuggets-gen-check.log`, `launcher-build-nuggets.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-nuggets-default.log`,
`e2e-nuggets-selftest.log`).

**Slice 19's red proof**: `sdk-test-red-nuggets.log` — the two new nugget tests and the 261-row count
with nothing implemented, exit **101** (95 passed, 3 failed: bench `None` vs `Some(50)`, missing
nugget row, count 227 vs 261).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–18 and adds slice 19's leg AJ: every new nugget and
tiny dust give-accepted, and one `aluminum_nugget` at 10,000 FE runs to exactly 1
`aluminum_tiny_dust` for 400 EU (readout `6000/32000 FE`, nugget consumed) inside the 60-tick wait;
smelting legs V/AZ/X still pass in the same run. `SELFTEST=material` inverts the AJ assertion
(`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no visual claim is made.
