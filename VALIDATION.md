# Validation — the SDK ladder (slice 18 2026-12-11 at pin 11cd443; slices 1–17 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.17** (slice 18: the jar's 10 plain
`<mat>_ring` items are registered and their 10 macerator ring rows carried — 227 macerator
rows, 229 jar rows with the coke oven's two; all 10 tiny-dust outputs already registered
from slice 14):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **96 passed; 0 failed** (94 slices 1–17 + 2 slice 18) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-fmt-rings.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443` (API items in `sdk-build-rings.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-rings.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **606,632 B**, SHA-256 `c28d0c7ead25ab970939d8bf52dd4f45774e6e3b1a2971cc13595e1044008f7e`, **1465 entries**, `0.2.17 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 96 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py` (42 files written) + `--check`; `tools/carry_recipes.py` (209 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-rings-default.log`) |
| fail-capability (slice 18's) | `SELFTEST=material` leg (inverts the AI aluminum-ring assertion first) | **FAIL** + `EXIT:1` (`e2e-rings-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-rings.log`, `sdk-test.log`,
`sdk-test-red-rings.log`, `sdk-clippy-rings.log`, `sdk-fmt-rings.log`, `sdk-build-rings.log`,
`sdk-check-rings.log`, `sdk-fits-rings.log`, `sdk-verify-rings.log`, `gen-materials-rings.log`,
`rings-gen-check.log`, `launcher-build-rings.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-rings-default.log`,
`e2e-rings-selftest.log`).

**Slice 18's red proof**: `sdk-test-red-rings.log` — the two new ring tests and the 227-row count
with nothing implemented, exit **101** (93 passed, 3 failed: bench `None` vs `Some(50)`, missing
ring row, count 217 vs 227).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–17 and adds slice 18's leg AI: every new ring
give-accepted, and one `aluminum_ring` at 10,000 FE runs to exactly 4
`aluminum_tiny_dust` for 400 EU (readout `6000/32000 FE`, ring consumed) inside the 60-tick wait;
smelting legs V/AZ/X still pass in the same run. `SELFTEST=material` inverts the AI assertion
(`EXIT:1`). The leg is headless; this port has no screenshot oracle, so no visual claim is made.
