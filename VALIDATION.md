# Validation — the SDK ladder (slice 29 2026-12-12 at pin 11cd443; slices 1–28 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.28** (slice 29: the compressor family
is registered — `bronze_compressor` and `steel_compressor` steam tiers at their fixed 2 / 4 EU/t
on 2,000 mB (20,000 FE) and 4,000 mB (40,000 FE) steam slots held as FE per slice 5, and the
`electric_compressor` at the LV tier (32,000 FE buffer, 8 EU/t base, 32 EU/t ceiling), each with
1 item input, 1 item output and no fluid slots — running the jar's 83 gate-carried
compressor-type rows of its 92 (eu 2, except `coal_block_to_diamond` eu 4 x 6000 and
`tungsten_tiny_dust_to_ingot` eu 32 x 2400; the 5 compat/create files, the 3 blastproof_alloy
rows and the `glass_bottle` row (`c:glass_blocks` unresolved) stay blocked per row), so
502 jar rows are carried in all (404 macerator rows from 308 of the jar's 324 macerator-type
files, the coke oven's two, the mixer's 13 of its 407 mixer-type files, and the compressor's
83 of its 92); the 16 compat macerator files remain the only macerator files left — see
notes.md slice 29):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **128 passed; 0 failed** (122 slices 1–28 + 6 slice 29) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-ladder-compressors.log`) |
| generators | `tools/gen_materials.py --check`; `tools/gen_mixer.py --check`; `tools/gen_steam_mixers.py --check`; `tools/gen_compressors.py --check`; `tools/gen_steam_pair.py --check`; `tools/carry_recipes.py` (308 jar files selected); `tools/carry_recipes.py --mixer` (13 jar mixer files selected); `tools/carry_recipes.py --compressor --check` (83 jar compressor files selected, table matches); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) (`sdk-ladder-compressors.log`, `sdk-build-compressors.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443`, 381 API items (`sdk-build-compressors.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-compressors.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **774,428 B**, SHA-256 `d8061a7e2fad7c9d718adaed0089d6d07ad51a25f6b58d791e6b86421ffe1740`, **1882 entries**, `0.2.28 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 (`sdk-fits-compressors.log`) |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 128 passed from the canonical `sdk-test.log`) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-compressors-default.log`) |
| fail-capability (slice 29's) | `SELFTEST=material` leg (inverts the AU mixer cyan assertion first; the BA/BB compressor inversions sit after AY) | **FAIL** + `EXIT:1` (`e2e-compressors-selftest.log`) |

Every cargo, launcher and e2e SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`,
`BUILD_LOCAL=1` with `HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for
check/fits/build/launcher: the second box has no SDK, no `wasm32-unknown-unknown` target and not
the SDK toolchain — this port's `AGENTS.md` makes `BUILD_LOCAL=1` the scoped exception for every
step), invoked from the port directory so `cargo` runs in the port. The materials generator's
write itself ran as a plain python file generation (no cargo, no slot cache touched); its
`--check` ran inside the ladder lease. `CARGO_INCREMENTAL=0`, no `--target-dir`, no private slot
directory, `rm -f Cargo.lock` before every build (the port ships none; a test run's lock is
removed before packaging). Logs: `ports/_shared/evidence/modern_industrialization/`
(`sdk-ladder-compressors.log`, canonical `sdk-test.log`,
`sdk-test-red-compressors.log`, `sdk-build-compressors.log`, `sdk-fmt-compressors.log`,
`sdk-verify-compressors.log`, `compressor-census-gate.log`, `launcher-build-compressors.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-compressors-default.log`,
`e2e-compressors-selftest.log`); copies of the slice's logs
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

**Slice 28's red proof**: `sdk-test-red-steammixers.log` — the five new steam-mixer tests with
nothing implemented, exit **101** (38 compile errors: `SteamMixer`, `SteamMixerTier` and the
tier constants missing). The first default e2e run passed every leg, AX/AX2/AY included.

**Slice 29's red proof**: `sdk-test-red-compressors.log` — the six new compressor tests with
nothing implemented, exit **101** (47 compile errors: `Compressor`, `SteamCompressor`,
`SteamCompressorTier`, `COMPRESSOR_RECIPES`, `compressor_recipe` and the tier ids missing).
The first default e2e run passed every leg, BA/BB/BC included.

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package
(`native-11cd443-3fd6862a00db`, 0.2.28); the scenario in `tools/e2e.sh` keeps slices 1–28 and adds
slice 29's compressor legs BA/BB/BC in `material_legs` after AY: the `electric_compressor`,
`bronze_compressor` and `steel_compressor` give-accepted beside the row's items, each exposing
2 slots; one aluminum_ingot at 10,000 FE on the electric tier runs in the 60-tick wait to exactly
1 `aluminum_plate` (readout `6000/32000 FE`, input consumed), the same row on a full bronze
steam slot (20,000 FE = 2,000 mB) in the 220-tick wait to exactly 1 `aluminum_plate` (readout
`16000/20000 FE`, `1600/2000 mB steam`), and on a full steel slot (40,000 FE = 4,000 mB) in the
120-tick wait to exactly 1 `aluminum_plate` (readout `36000/40000 FE`, `3600/4000 mB steam`);
steam-mixer legs AX/AX2/AY, remnant legs AR/AS/AT, dye legs AP/AQ, rotor leg AO and smelting
legs V/AZ/X still pass in the same run.
`SELFTEST=material` inverts the AU mixer cyan assertion first, with the BA/BB compressor
inversions after AY (`EXIT:1`). The leg is headless;
this port has no screenshot oracle, so no visual claim is made.
