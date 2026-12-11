# Validation — the SDK ladder (slice 22 2026-12-12 at pin 11cd443; slices 1–21 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.21** (slice 22: the jar's 7 plain
`<mat>_drill_head` items are registered and their 7 macerator drill-head rows carried — 287
macerator rows, 289 jar rows with the coke oven's two; every row outputs 64 + 3 = 67
`<mat>_tiny_dust` certain, as the jar's two output entries declare):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **104 passed; 0 failed** (102 slices 1–21 + 2 slice 22) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-fmt-check-drillheads.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443`, 376 API items (`sdk-build-drillheads.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-drillheads.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **717,481 B**, SHA-256 `b5eed3c8e4e00ed4735cbac8e4552ddb16610a07c5ccfc63c2032528237059a6`, **1789 entries**, `0.2.21 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 104 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py` (30 files written) + `--check`; `tools/carry_recipes.py` (269 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-drillheads-default.log`) |
| fail-capability (slice 22's) | `SELFTEST=material` leg (inverts the AM aluminum-drill-head assertion first) | **FAIL** + `EXIT:1` (`e2e-drillheads-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-drillheads.log`, `sdk-test.log`,
`sdk-test-red-drillheads.log`, `sdk-clippy-drillheads.log`, `sdk-fmt-check-drillheads.log`,
`sdk-build-drillheads.log`, `sdk-check-drillheads.log`,
`sdk-fits-drillheads.log`, `sdk-verify-drillheads.log`, `gen-materials-drillheads.log`,
`drillheads-gen-check.log`, `launcher-build-drillheads.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-drillheads-default.log`,
`e2e-drillheads-selftest.log`).

**Slice 22's red proof**: `sdk-test-red-drillheads.log` — the two new drill-head tests and
the 287-row count with nothing implemented, exit **101** (101 passed, 3 failed: bench `None` vs
`Some(50)`, missing drill-head row, count mismatch).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–21 and adds slice 22's leg AM: every new drill
head give-accepted, and one `aluminum_drill_head` at 10,000 FE runs to exactly 67
`aluminum_tiny_dust` (the jar's 64 + 3 output entries) for 400 EU (readout `6000/32000 FE`, drill
head consumed) inside the 60-tick wait; smelting legs V/AZ/X still pass in the same run.
`SELFTEST=material` inverts the AM assertion (`EXIT:1`). The leg is headless; this port has no
screenshot oracle, so no visual claim is made.
