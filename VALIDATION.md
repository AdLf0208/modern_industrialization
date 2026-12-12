# Validation — the SDK ladder (slice 25 2026-12-12 at pin 11cd443; slices 1–24 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.24** (slice 25: the jar's 21 remaining
single-input macerator dye rows are carried — 320 macerator rows, 322 jar rows with the coke
oven's two; every row eu 2 x 100t = 200 EU, one vanilla item to one dye certain, lilac/peony/
rose_bush/sunflower to two; the 13 mixer-type dye files stay uncarried, including `black_dye.json`,
a mixer recipe the rotors slice wrongly called already-carried — see notes.md slice 25):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **110 passed; 0 failed** (108 slices 1–24 + 2 slice 25) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-fmt-dyes.log`) |
| generators | `tools/gen_materials.py --check`; `tools/carry_recipes.py` (302 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) (`gen-dyes.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443`, 376 API items (`sdk-build-dyes.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-dyes.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **737,207 B**, SHA-256 `bb36b34b79c77dd9156be614aa92e0f1537f27d41af49052efef1dc44106b2db`, **1837 entries**, `0.2.24 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 110 passed from the canonical `sdk-test.log`) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-dyes-default.log`) |
| fail-capability (slice 25's) | `SELFTEST=material` leg (inverts the AP ink-sac assertion first) | **FAIL** + `EXIT:1` (`e2e-dyes-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-dyes.log`, `sdk-test.log`,
`sdk-test-red-dyes.log`, `sdk-clippy-dyes.log`, `sdk-fmt-dyes.log`,
`sdk-build-dyes.log`, `sdk-check-dyes.log`,
`sdk-fits-dyes.log`, `sdk-ladder-dyes.log`, `sdk-build-dyes-ladder.log`, `sdk-verify-dyes.log`, `gen-dyes.log`,
`launcher-build-dyes.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-dyes-default.log`,
`e2e-dyes-selftest.log`); the repin-11cd443 copies sit in
`ports/_shared/evidence/modern_industrialization/repin-11cd443/`.

**Slice 25's red proof**: `sdk-test-red-dyes.log` — the two new dye tests and
the 320-row count with nothing implemented, exit **101** (107 passed, 3 failed: bench `None` vs
`Some(25)`, missing dye row, count mismatch). A first red attempt stopped at a compile error in
the new test table itself (`amount` typed `i32` against the row's `u32`), fixed to `u32` and
re-run; the kept log is the honest red.

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package
(`native-11cd443-7b2be2fde0f0`, 0.2.24); the scenario in `tools/e2e.sh` keeps slices 1–24 and adds
slice 25's legs AP/AQ: every one of the 21 vanilla dye inputs give-accepted, one `ink_sac` at
10,000 FE runs to exactly 1 `black_dye` (readout `8000/32000 FE`, ink sac consumed) and one
`lilac` to exactly 2 `magenta_dye` for the same 2,000 FE, inside the 60-tick waits; rotor leg AO
and smelting legs V/AZ/X still pass in the same run. `SELFTEST=material` inverts the AP assertion
(`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no visual claim is made.
