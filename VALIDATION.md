# Validation — the SDK ladder (slice 10 2026-12-10 at pin 11cd443; slices 1–9 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.9** (slice 10, the MI ore blocks for the
nine ore → raw materials):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **80 passed; 0 failed** (78 slices 1–9 + 2 slice 10) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| source check | `cargo horizon-mod check` | exit 0, 358 API items, `Made for 11cd443` |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **384,535 B**, SHA-256 `a1722ae69a1ed505b239616f98c85fabd316a85f8fea9f2ce4349817620e57f8`, **850 entries**, `0.2.9 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` | **1/1** (tests read 80 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py`; `--check`; `tools/carry_recipes.py` (99 jar files selected) | exit 0 (139 files written) |
| in-game (modded) | `launcher-game.sh build modern_industrialization` (`native-11cd443-d77595007f1d`, `Compiling modern_industrialization (1 of 1)`, 0.2.9), then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-ore-raw-default.log`) |
| fail-capability (slice 10's) | `SELFTEST=material` leg (inverts the tin ore assertion) | **FAIL** + `EXIT:1` (`e2e-ore-raw-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi-ore-raw`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step). `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-ore-raw.log`, `sdk-test.log`,
`sdk-test-red-ore-raw.log`, `sdk-clippy-ore-raw.log`, `sdk-fmt-check-ore-raw.log`,
`sdk-fmt-ore-raw.log`, `sdk-check-src-ore-raw.log`, `sdk-build-ore-raw.log`, `sdk-build2-ore-raw.log`,
`sdk-check-ore-raw.log`, `sdk-fits-ore-raw.log`, `sdk-verify-ore-raw.log`, `launcher-build-ore-raw.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-ore-raw-default.log`,
`e2e-ore-raw-selftest.log`).

**Slice 10's red proof**: `sdk-test-red-ore-raw.log` — the two new tests with the rows
unimplemented, **77 passed, 3 failed**, exit 101 (`tin_ore_to_raw_tin is carried` via
`a_tin_ore_makes_three_raw_tin_for_exactly_200_eu` left `None` vs `Some(25)`, the row-table
test, and the 102≠117 count).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–9 (the electric macerator, the coke oven and its
hatches, the recipe kind and the 3×3×4 matcher, the energy hatch family, the steam pair, slices
6–9's material chains) and adds slice 10's leg AB: all fifteen new ore blocks (antimony, lead,
nickel, tin, tungsten, uranium in stone and deepslate; iridium, platinum, titanium in stone only)
placed and read back by id, `raw_platinum`/`raw_titanium` give-accepted, and one `tin_ore` → exactly
3 `raw_tin` for exactly 2,000 FE (the jar's eu 2 × 100 ticks) in the electric macerator, readout
`8000/32000 FE`, count 3, ore consumed. `SELFTEST=material` inverts the tin ore assertion
(`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no visual claim is made.
Loot drops are carried in the jar's shape but not asserted in game (no ore block is broken) —
recorded in `notes.md`.
