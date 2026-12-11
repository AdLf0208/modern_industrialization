# Validation — the SDK ladder (slice 20 2026-12-11 at pin 11cd443; slices 1–19 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.19** (slice 20: the jar's 10 plain
`<mat>_curved_plate` items are registered and their 10 macerator curved-plate rows carried —
271 macerator rows, 273 jar rows with the coke oven's two; `blastproof_alloy_curved_plate`
has no jar macerator row and no dust, so it stays unregistered):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **100 passed; 0 failed** (98 slices 1–19 + 2 slice 20) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-fmt-curvedplates.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443` (API items in `sdk-build-curvedplates.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-curvedplates.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **691,275 B**, SHA-256 `07896b69e251349aa37f17f937a8ebcc27afc1c165e0fb7ef90055288f07e0be`, **1725 entries**, `0.2.19 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 100 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py` (42 files written) + `--check`; `tools/carry_recipes.py` (253 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-curvedplates-default.log`) |
| fail-capability (slice 20's) | `SELFTEST=material` leg (inverts the AK aluminum-curved-plate assertion first) | **FAIL** + `EXIT:1` (`e2e-curvedplates-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-curvedplates.log`, `sdk-test.log`,
`sdk-test-red-curvedplates.log`, `sdk-clippy-curvedplates.log`, `sdk-fmt-curvedplates.log`,
`sdk-build-curvedplates.log`, `sdk-check-curvedplates.log`, `sdk-fits-curvedplates.log`,
`sdk-verify-curvedplates.log`, `gen-materials-curvedplates.log`,
`curvedplates-gen-check.log`, `launcher-build-curvedplates.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-curvedplates-default.log`,
`e2e-curvedplates-selftest.log`).

**Slice 20's red proof**: `sdk-test-red-curvedplates.log` — the two new curved-plate tests and
the 271-row count with nothing implemented, exit **101** (97 passed, 3 failed: bench `None` vs
`Some(50)`, missing curved-plate row, count mismatch).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–19 and adds slice 20's leg AK: every new curved
plate give-accepted, and one `aluminum_curved_plate` at 10,000 FE runs to exactly 1
`aluminum_dust` for 400 EU (readout `6000/32000 FE`, plate consumed) inside the 60-tick wait;
smelting legs V/AZ/X still pass in the same run. `SELFTEST=material` inverts the AK assertion
(`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no visual claim is made.
