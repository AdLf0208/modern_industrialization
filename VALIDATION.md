# Validation — the SDK ladder (slice 17 2026-12-11 at pin 11cd443; slices 1–16 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.16** (slice 17: the jar's 10 plain
`<mat>_wire` items and the 7 further `<mat>_tiny_dust` items their rows output are registered, and
their 10 macerator wire rows carried — 217 macerator rows, 219 jar rows with the coke oven's two):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **94 passed; 0 failed** (92 slices 1–16 + 2 slice 17) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean (after a `cargo fmt` write; the first check was a failing diff over the generated wire rows) |
| source check | `cargo horizon-mod check` | exit 0, 376 API items, `Made for 11cd443` |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **593,351 B**, SHA-256 `cf75276ae38138d36383b5e599ba55cdc6b9181dd00e5e280bda7ece008ffd37`, **1425 entries**, `0.2.16 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 94 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py --check`; `tools/carry_recipes.py` (199 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) |
| in-game (modded) | `launcher-game.sh build modern_industrialization` (`native-11cd443-751f5c589cd5`, `Compiling modern_industrialization (1 of 1)`, 0.2.16), then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-wires-default.log`) |
| fail-capability (slice 17's) | `SELFTEST=material` leg (inverts the AH aluminum-wire assertion first) | **FAIL** + `EXIT:1` (`e2e-wires-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-wires.log`, `sdk-test.log`,
`sdk-test-red-wires.log`, `sdk-clippy-wires.log`, `sdk-fmt-write-wires.log`,
`sdk-fmt-check-wires.log`, `sdk-check-src-wires.log`, `sdk-build-wires.log`,
`sdk-build2-wires.log`, `sdk-check-wires.log`, `sdk-fits-wires.log`,
`sdk-verify-wires.log`, `gen-materials-wires.log`, `wires-gen-check.log`,
`launcher-build-wires.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-wires-default.log`,
`e2e-wires-selftest.log`).

**Slice 17's red proof**: `sdk-test-red-wires.log` — the two new wire tests and the 217-row count
with nothing implemented, exit **101** (91 passed, 3 failed: bench `None` vs `Some(50)`, missing
wire row, count 207 vs 217).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–16 and adds slice 17's leg AH: every new wire and
tiny dust give-accepted, and one `aluminum_wire` at 10,000 FE runs to exactly 4
`aluminum_tiny_dust` for 400 EU (readout `6000/32000 FE`, wire consumed) inside the 60-tick wait;
smelting legs V/AZ/X still pass in the same run. `SELFTEST=material` inverts the AH assertion
(`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no visual claim is made.
