# Validation — the SDK ladder (slice 16 2026-12-11 at pin 11cd443; slices 1–15 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.15** (slice 16: the 67 vanilla
smelting-conversion rows no longer ship — the bronze furnace loads `minecraft:smelting` rows at
runtime from the player's game data and merges them under the jar's 3 carried dust-to-ingot rows):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **92 passed; 0 failed** (90 slices 1–15 + net 2 slice 16) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| source check | `cargo horizon-mod check` | exit 0, 376 API items, `Made for 11cd443` |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **565,327 B**, SHA-256 `308a060dd92b044cfbbb215bed1a7a5053a3538247a5d79edd6a9d40e497995f`, **1350 entries**, `0.2.15 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 92 passed from the canonical `sdk-test.log`) |
| generators | `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)`) |
| in-game (modded) | `launcher-game.sh build modern_industrialization` (`native-11cd443-a0b29c6dd62e`, `Compiling modern_industrialization (1 of 1)`, 0.2.15), then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-smelting-default.log`) |
| fail-capability (slice 16's) | `SELFTEST=material` leg (inverts the AZ loaded-smelting assertion first) | **FAIL** + `EXIT:1` (`e2e-smelting-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-smelting.log`, `sdk-test.log`,
`sdk-test-red-smelting.log`, `sdk-clippy-smelting.log`, `sdk-fmt-check-smelting.log`,
`sdk-fmt-write-smelting.log`, `sdk-check-src-smelting.log`, `sdk-build-smelting.log`,
`sdk-build2-smelting.log`, `sdk-check-smelting.log`, `sdk-fits-smelting.log`,
`sdk-verify-smelting.log`, `smelting-provenance.log`, `smelting-grep.log`,
`launcher-build-smelting.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-smelting-default.log`,
`e2e-smelting-selftest.log`).

**Slice 16's red proof**: `sdk-test-red-smelting.log` — the new runtime tests with
`LoadedSmelting`/`SMELTING_KIND`/`furnace_rows_to_add` unimplemented, exit **101** (16 errors).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–15 and adds slice 16's legs: V0 greps source and
package (vanilla-conversion rows=0, jar dust rows=3), V/AZ smelt cobblestone→stone and V raw
iron→iron ingot from runtime-loaded rows for exactly 400 mB each, X smelts iron dust→iron ingot
from the carried MI row. `SELFTEST=material` inverts the AZ assertion (`EXIT:1`). The leg is
headless; this port has no screenshot oracle, so no visual claim is made.
