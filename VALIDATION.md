# Validation — the SDK ladder (slice 15 2026-12-11 at pin 11cd443; slices 1–14 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.14** (slice 15, the jar's 16 plain rod
items, the 6 further tiny dusts their rows output, and their macerator rows):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **90 passed; 0 failed** (88 slices 1–14 + 2 slice 15) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| source check | `cargo horizon-mod check` | exit 0, 358 API items, `Made for 11cd443` |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **562,189 B**, SHA-256 `4fd7444b26b0d63a5404f73006910874423e9b9d54c04d6c6f5ef56f206cdb7a`, **1350 entries**, `0.2.14 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 90 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py`; `--check`; `tools/carry_recipes.py` (189 jar files selected) | exit 0 (112 of 1148 files written) |
| in-game (modded) | `launcher-game.sh build modern_industrialization` (`native-11cd443-5a2ecefbd1e3`, `Compiling modern_industrialization (1 of 1)`, 0.2.14), then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-rods-default.log`) |
| fail-capability (slice 15's) | `SELFTEST=material` leg (inverts the aluminum rod assertion) | **FAIL** + `EXIT:1` (`e2e-rods-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-rods.log`, `sdk-test.log`,
`sdk-test-red-rods.log`, `sdk-clippy-rods.log`, `sdk-fmt-check-rods.log`, `sdk-fmt-write-rods.log`,
`sdk-check-src-rods.log`, `sdk-build-rods.log`,
`sdk-build2-rods.log`, `sdk-check-rods.log`, `sdk-fits-rods.log`,
`sdk-verify-rods.log`, `launcher-build-rods.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-rods-default.log`,
`e2e-rods-selftest.log`).

**Slice 15's red proof**: `sdk-test-red-rods.log` — the two new tests with the rows
unimplemented, **87 passed, 3 failed**, exit 101 (aluminum bench `None` vs `Some(50)`, the row-table
test, and the 191≠207 count).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–14 (the electric macerator, the coke oven and its
hatches, the recipe kind and the 3×3×4 matcher, the energy hatch family, the steam pair, slices
6–14's material chains) and adds slice 15's leg AG: all 16 new rod items and 6 new tiny dusts
give-accepted (`{"given":1,"ok":true}` each), and one `aluminum_rod` at 10,000 FE → exactly 4
`aluminum_tiny_dust` for exactly 4,000 FE (the jar's eu 2 × 200 ticks) in the electric macerator after
60 ticks, readout `6000/32000 FE`, input consumed. `SELFTEST=material` inverts the aluminum
rod assertion (`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no
visual claim is made.
