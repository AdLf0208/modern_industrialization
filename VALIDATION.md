# Validation — the SDK ladder (slice 9 2026-12-10 at pin 11cd443; slices 1–8 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.8** (slice 9, the material ingots):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **78 passed; 0 failed** (75 slices 1–8 + 3 slice 9) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| source check | `cargo horizon-mod check` | exit 0, 358 API items, `Made for 11cd443` |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **332,478 B**, SHA-256 `3c02c1859c5c44a08236ab58e4e60aa9f8e0547d20a45a65caa85e97f8ea1b5a`, **717 entries**, `0.2.8 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` | **1/1** |
| generators | `tools/gen_materials.py --check`; `tools/carry_recipes.py` (90 jar files selected) | exit 0 |
| in-game (modded) | `launcher-game.sh build modern_industrialization` (`native-11cd443-b4d5390efdb4`, `Compiling modern_industrialization (1 of 1)`, 0.2.8), then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-ingots-default.log`) |
| fail-capability (slice 9's) | `SELFTEST=material` leg (inverts the tin ingot assertion) | **FAIL** + `EXIT:1` (`e2e-ingots-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step). `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-ingots.log`, `sdk-test.log`,
`sdk-test-red-ingots.log`, `sdk-clippy-ingots.log`, `sdk-fmt-check-ingots.log`, `sdk-check-src-ingots.log`,
`sdk-build-ingots.log`, `sdk-build2-ingots.log`, `sdk-check-ingots.log`, `sdk-fits-ingots.log`,
`sdk-verify-ingots.log`, `launcher-build-ingots.log`) and
`ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-ingots-default.log`,
`e2e-ingots-selftest.log`).

**Slice 9's red proof**: `sdk-test-red-ingots.log` — the three new tests with the rows
unimplemented, **74 passed, 4 failed**, exit 101 (`tin_ingot_to_tin_dust is carried` via
`a_tin_ingot_makes_tin_dust_for_exactly_200_eu` left `None` vs `Some(25)`, the two row-table
tests, and the 62≠102 count).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–8 (the electric macerator, the coke oven and its
hatches, the recipe kind and the 3×3×4 matcher, the energy hatch family, the steam pair, slice 6's
material chains, slices 7–8's crushed dusts and MI ores) and adds slice 9's legs AA–AA2: every new
ingot (all 32) give-accepted, one `tin_ingot` → 1 `tin_dust` for exactly 2,000 FE (the jar's
eu 2 × 100 ticks) in the electric macerator, readout `8000/32000 FE`, count 1, ingot consumed; and
one `raw_tin` → ≥1 `tin_dust` for exactly 1,000 FE (eu 2 × 50). `SELFTEST=material` inverts the tin
assertion (`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no visual claim
is made.
