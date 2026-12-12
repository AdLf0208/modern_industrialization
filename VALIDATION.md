# Validation — the SDK ladder (slice 24 2026-12-12 at pin 11cd443; slices 1–23 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.23** (slice 24: the jar's 6 plain
`<mat>_rotor` items are registered and their 6 macerator rotor rows carried — 299
macerator rows, 301 jar rows with the coke oven's two; every row outputs 3
`<mat>_dust` certain, as the jar's single output entry declares):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **108 passed; 0 failed** (106 slices 1–23 + 2 slice 24) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-ladder-rotors.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443`, 376 API items (`sdk-build-rotors.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-rotors.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **735,735 B**, SHA-256 `fb815f914a84c0d87334dc2a0c08eb2f7efaa5b2bc50da473d6f5a6a2c45d0ff`, **1837 entries**, `0.2.23 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 108 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py` (26 files written) + `--check`; `tools/carry_recipes.py` (281 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-rotors-default.log`) |
| fail-capability (slice 24's) | `SELFTEST=material` leg (inverts the AO aluminum-rotor assertion first) | **FAIL** + `EXIT:1` (`e2e-rotors-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-rotors.log`, `sdk-test.log`,
`sdk-test-red-rotors.log`, `sdk-clippy-rotors.log`,
`sdk-build-rotors.log`, `sdk-check-rotors.log`,
`sdk-fits-rotors.log`, `sdk-ladder-rotors.log`, `sdk-verify-rotors.log`, `gen-materials-rotors.log`,
`launcher-build-rotors.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-rotors-default.log`,
`e2e-rotors-selftest.log`).

**Slice 24's red proof**: `sdk-test-red-rotors.log` — the two new rotor tests and
the 299-row count with nothing implemented, exit **101** (105 passed, 3 failed: bench `None` vs
`Some(50)`, missing rotor row, count mismatch).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–23 and adds slice 24's leg AO: every new rotor
give-accepted, and one `aluminum_rotor` at 10,000 FE runs to exactly 3
`aluminum_dust` (the jar's single certain output entry) for 400 EU (readout `6000/32000 FE`, rotor
consumed) inside the 60-tick wait; smelting legs V/AZ/X still pass in the same run.
`SELFTEST=material` inverts the AO assertion (`EXIT:1`). The leg is headless; this port has no
screenshot oracle, so no visual claim is made.
