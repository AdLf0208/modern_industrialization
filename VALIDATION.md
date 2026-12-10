# Validation — the SDK ladder (slice 11 2026-12-10 at pin 11cd443; slices 1–10 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.10** (slice 11, the jar's 25 double-ingot
items and their macerator rows):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **82 passed; 0 failed** (80 slices 1–10 + 2 slice 11) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| source check | `cargo horizon-mod check` | exit 0, 358 API items, `Made for 11cd443` |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **422,801 B**, SHA-256 `2efe9e4f748ed610234d928acc4e2db37cae0302d6b4dab2c3e7da347795055b`, **950 entries**, `0.2.10 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` | **1/1** (tests read 82 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py`; `--check`; `tools/carry_recipes.py` (124 jar files selected) | exit 0 (102 of 748 files written) |
| in-game (modded) | `launcher-game.sh build modern_industrialization` (`native-11cd443-ce4b2391d969`, `Compiling modern_industrialization (1 of 1)`, 0.2.10), then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-double-ingots-default.log`) |
| fail-capability (slice 11's) | `SELFTEST=material` leg (inverts the aluminum double-ingot assertion) | **FAIL** + `EXIT:1` (`e2e-double-ingots-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi-double-ingots`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step). `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-double-ingots.log`, `sdk-test.log`,
`sdk-test-red-double-ingots.log`, `sdk-clippy-double-ingots.log`, `sdk-fmt-check-double-ingots.log`,
`sdk-fmt-double-ingots.log`, `sdk-check-src-double-ingots.log`, `sdk-build-double-ingots.log`,
`sdk-build2-double-ingots.log`, `sdk-check-double-ingots.log`, `sdk-fits-double-ingots.log`,
`sdk-verify-double-ingots.log`, `launcher-build-double-ingots.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-double-ingots-default.log`,
`e2e-double-ingots-selftest.log`).

**Slice 11's red proof**: `sdk-test-red-double-ingots.log` — the two new tests with the rows
unimplemented, **79 passed, 3 failed**, exit 101 (aluminum bench `None` vs `Some(50)`, the row-table
test, and the 117≠142 count).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–10 (the electric macerator, the coke oven and its
hatches, the recipe kind and the 3×3×4 matcher, the energy hatch family, the steam pair, slices
6–10's material chains) and adds slice 11's leg AC: all 25 new double-ingot items give-accepted
(`{"given":1,"ok":true}` each), and one `aluminum_double_ingot` at 10,000 FE → exactly 2
`aluminum_dust` for exactly 4,000 FE (the jar's eu 2 × 200 ticks) in the electric macerator after
60 ticks, readout `6000/32000 FE`, input consumed. `SELFTEST=material` inverts the aluminum
double-ingot assertion (`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no
visual claim is made.
