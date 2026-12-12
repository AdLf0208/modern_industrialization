# Validation — the SDK ladder (slice 27 2026-12-12 at pin 11cd443; slices 1–26 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.26** (slice 27: the electric mixer
is registered — 4 item inputs, 2 item outputs, 2×16,000 mB fluid inputs and 2 fluid outputs at
the LV tier's 32,000 FE buffer — carrying the jar's 13 mixer-type dye files (eu 2 x 100t = 200 EU
each; twelve fluid-free dye mixes, `black_dye` with one coal dust and a 50 mB water fluid input
taken from the saved `fluids` tank list), so 419 jar rows are carried in all (404 macerator rows
from 308 of the jar's 324 macerator-type files, the coke oven's two, and the mixer's 13 of its
407 mixer-type files); the 16 compat files (AE2/Create/Mekanism, behind `neoforge:mod_loaded`
conditions, outputting foreign items) remain the only macerator files left — see notes.md
slice 27):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **117 passed; 0 failed** (112 slices 1–26 + 5 slice 27) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-ladder-mixer.log`) |
| generators | `tools/gen_materials.py --check`; `tools/gen_mixer.py --check`; `tools/carry_recipes.py` (308 jar files selected); `tools/carry_recipes.py --mixer` (13 jar mixer files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) (`sdk-ladder-mixer.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443`, 381 API items (`sdk-build-mixer.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-mixer.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **751,885 B**, SHA-256 `9f0fa08ecf68a71c8347599941fcf9e6724eea58ef3067b5ac6cf3ff8584eb2c`, **1849 entries**, `0.2.26 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 117 passed from the canonical `sdk-test.log`) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-mixer-default.log`) |
| fail-capability (slice 27's) | `SELFTEST=material` leg (inverts the AU mixer cyan assertion first) | **FAIL** + `EXIT:1` (`e2e-mixer-selftest.log`) |

Every cargo, launcher and e2e SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`,
`BUILD_LOCAL=1` with `HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for
check/fits/build/launcher: the second box has no SDK, no `wasm32-unknown-unknown` target and not
the SDK toolchain — this port's `AGENTS.md` makes `BUILD_LOCAL=1` the scoped exception for every
step), invoked from the port directory so `cargo` runs in the port. The materials generator's
write itself ran as a plain python file generation (no cargo, no slot cache touched); its
`--check` ran inside the ladder lease. `CARGO_INCREMENTAL=0`, no `--target-dir`, no private slot
directory, `rm -f Cargo.lock` before every build (the port ships none; a test run's lock is
removed before packaging). Logs: `ports/_shared/evidence/modern_industrialization/`
(`sdk-ladder-mixer.log`, `sdk-test-mixer.log`, canonical `sdk-test.log`,
`sdk-test-red-mixer.log`, `sdk-build-mixer.log`, `sdk-check-mixer.log`,
`sdk-fits-mixer.log`, `sdk-verify-mixer.log`, `launcher-build-mixer.log`) and
`ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-mixer-default.log`,
`e2e-mixer-selftest.log`, `e2e-mixer-aw-red.log` — the first default run's AW
insert-order failure, kept as the red proof for leg AW); copies of the slice's logs
also sit in `ports/_shared/evidence/modern_industrialization/repin-11cd443/`.

**Slice 26's red proof**: `sdk-test-red-remnants.log` — the two new remnant tests and the 404-row
count with nothing implemented, exit **101** (109 passed, 3 failed: bench `None` vs `Some(25)`,
missing coke row, count mismatch 320 vs 404).

**Slice 27's red proofs**: `sdk-test-red-mixer.log` — the five new mixer tests with nothing
implemented, exit **101** (7 compile errors: `Mixer`, `Fluids`, `MIXER_RECIPES`, `mixer_recipe`
missing); the first green attempt's magenta_dye4 bench failure (its inputs also satisfy the
earlier `light_blue_dye2` row, so first-match crafted 0 magenta — the isolated row became
`magenta_dye5`); and `e2e-mixer-aw-red.log` — the first default run's AW leg (blue+red inserted
before pink let `purple_dye` start first-match, 2,000 FE spent, 0 magenta), fixed by inserting
pink/red/blue.

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package
(`native-11cd443-9afebc5f5c09`, 0.2.26); the scenario in `tools/e2e.sh` keeps slices 1–26 and adds
slice 27's mixer legs AU/AV/AW at the head of `material_legs`: the `electric_mixer` and every
dye input/output give-accepted, the mixer exposes 6 slots, one green_dye + one blue_dye at
10,000 FE run to exactly 2 `cyan_dye` (readout `8000/32000 FE`, both consumed), one coal_dust
with the tank filled to 50 mB water (readout `water 50/16000 mB` before the run) runs to exactly
1 `black_dye` for the same 2,000 FE with the water drained to 0, and one blue + one red + one
pink run to exactly 3 `magenta_dye` for the same 2,000 FE with every input consumed; remnant
legs AR/AS/AT, dye legs AP/AQ, rotor leg AO and smelting legs V/AZ/X still pass in the same run.
`SELFTEST=material` inverts the AU mixer cyan assertion first (`EXIT:1`). The leg is headless;
this port has no screenshot oracle, so no visual claim is made.
