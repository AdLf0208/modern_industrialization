# Validation — the SDK ladder (slice 26 2026-12-12 at pin 11cd443; slices 1–25 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.25** (slice 26: the jar's 6 remaining
non-compat macerator files are carried — 404 macerator rows from 308 of the jar's 324
macerator-type files, 406 jar rows with the coke oven's two; 84 new expanded rows (coke and
lignite gems, the 17 `minecraft:terracotta` members to 4 brick dust, the 48 `minecraft:logs`
members to 12 wood pulp, `c:dusts/lapis` to 1 blue dye, the 16 `minecraft:wool` members to 4
string), every row eu 2 x 100t = 200 EU with one certain output entry; the `wood_pulp` item is
registered with this slice, and the 16 compat files (AE2/Create/Mekanism, behind
`neoforge:mod_loaded` conditions, outputting foreign items) are the only macerator files left —
see notes.md slice 26):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **112 passed; 0 failed** (110 slices 1–25 + 2 slice 26) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-ladder-remnants.log`) |
| generators | `tools/gen_materials.py --check`; `tools/carry_recipes.py` (308 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) (`sdk-ladder-remnants.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443`, 379 API items (`sdk-build-remnants.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-remnants.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **741,464 B**, SHA-256 `32e408525cb5f0974cb58465b7c94813cbdc5ea1fcdcbebb4717b9f51be86532`, **1841 entries**, `0.2.25 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 112 passed from the canonical `sdk-test.log`) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-remnants-default.log`) |
| fail-capability (slice 26's) | `SELFTEST=material` leg (inverts the AR coke assertion first) | **FAIL** + `EXIT:1` (`e2e-remnants-selftest.log`) |

Every cargo, launcher and e2e SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`,
`BUILD_LOCAL=1` with `HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for
check/fits/build/launcher: the second box has no SDK, no `wasm32-unknown-unknown` target and not
the SDK toolchain — this port's `AGENTS.md` makes `BUILD_LOCAL=1` the scoped exception for every
step), invoked from the port directory so `cargo` runs in the port. The materials generator's
write itself ran as a plain python file generation (no cargo, no slot cache touched); its
`--check` ran inside the ladder lease. `CARGO_INCREMENTAL=0`, no `--target-dir`, no private slot
directory, `rm -f Cargo.lock` before every build (the port ships none; a test run's lock is
removed before packaging). Logs: `ports/_shared/evidence/modern_industrialization/`
(`sdk-ladder-remnants.log`, `sdk-test-remnants.log`, canonical `sdk-test.log`,
`sdk-clippy-remnants.log`, `sdk-test-red-remnants.log`, `sdk-build-remnants.log`,
`sdk-check-remnants.log`, `sdk-fits-remnants.log`, `launcher-build-remnants.log`) and
`ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-remnants-default.log`,
`e2e-remnants-selftest.log`); copies of the slice's logs also sit in
`ports/_shared/evidence/modern_industrialization/repin-11cd443/`.

**Slice 26's red proof**: `sdk-test-red-remnants.log` — the two new remnant tests and the 404-row
count with nothing implemented, exit **101** (109 passed, 3 failed: bench `None` vs `Some(25)`,
missing coke row, count mismatch 320 vs 404).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package
(`native-11cd443-0e597a0cd16d`, 0.2.25); the scenario in `tools/e2e.sh` keeps slices 1–25 and adds
slice 26's legs AR/AS/AT: every new input, output and tag member give-accepted (9 remnant items,
17 terracotta, 48 logs, 16 wool), one `coke` at 10,000 FE runs to exactly 1 `coke_dust` (readout
`8000/32000 FE`, coke consumed), one `lignite_coal` to exactly 1 `lignite_coal_dust`, and one
named member of each tag — `oak_log` to exactly 12 `wood_pulp`, `white_terracotta` to exactly 4
`brick_dust`, `white_wool` to exactly 4 `string`, `lapis_dust` to exactly 1 `blue_dye` — each for
exactly 2,000 FE inside the 60-tick waits; dye legs AP/AQ, rotor leg AO and smelting legs V/AZ/X
still pass in the same run. `SELFTEST=material` inverts the AR coke assertion (`EXIT:1`). The leg
is headless; this port has no screenshot oracle, so no visual claim is made.
