# Validation — the SDK ladder (slice 23 2026-12-12 at pin 11cd443; slices 1–22 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.22** (slice 23: the jar's 6 plain
`<mat>_blade` items are registered and their 6 macerator blade rows carried — 293
macerator rows, 295 jar rows with the coke oven's two; every row outputs 5
`<mat>_tiny_dust` certain, as the jar's single output entry declares):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **106 passed; 0 failed** (104 slices 1–22 + 2 slice 23) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt` (write) then `cargo fmt --check` | write exit 0; check clean (`sdk-fmt-check-blades.log`) |
| source check | `cargo horizon-mod check` | exit 0, `Made for 11cd443`, 376 API items (`sdk-build-blades.log`) |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` (`sdk-build-blades.log`) |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **726,457 B**, SHA-256 `e021f02749bd4a89c15814102def4f677fb1bf0ffcc6d8d044d674dfabcb1df5`, **1813 entries**, `0.2.22 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` (from the campaign root) | **1/1** (tests read 106 passed from the canonical `sdk-test.log`) |
| generators | `tools/gen_materials.py` (26 files written) + `--check`; `tools/carry_recipes.py` (275 jar files selected); `tools/carry_furnace_recipes.py --check` | exit 0 (`matches (3 rows)` for the furnace) |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-drillheads-default.log`) |
| fail-capability (slice 22's) | `SELFTEST=material` leg (inverts the AN aluminum-blade assertion first) | **FAIL** + `EXIT:1` (`e2e-blades-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build/launcher: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step), invoked from the port directory so `cargo`
runs in the port. `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-blades.log`, `sdk-test.log`,
`sdk-test-red-blades.log`, `sdk-clippy-blades.log`, `sdk-fmt-check-blades.log`,
`sdk-build-blades.log`, `sdk-check-blades.log`,
`sdk-fits-blades.log`, `sdk-ladder-blades.log`, `sdk-verify-blades.log`, `gen-materials-blades.log`,
`blades-gen-check.log`, `launcher-build-blades.log`)
and `ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-blades-default.log`,
`e2e-blades-selftest.log`).

**Slice 23's red proof**: `sdk-test-red-blades.log` — the two new blade tests and
the 293-row count with nothing implemented, exit **101** (103 passed, 3 failed: bench `None` vs
`Some(50)`, missing blade row, count mismatch).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–22 and adds slice 23's leg AN: every new blade
give-accepted, and one `aluminum_blade` at 10,000 FE runs to exactly 5
`aluminum_tiny_dust` (the jar's single certain output entry) for 400 EU (readout `6000/32000 FE`, blade
consumed) inside the 60-tick wait; smelting legs V/AZ/X still pass in the same run.
`SELFTEST=material` inverts the AN assertion (`EXIT:1`). The leg is headless; this port has no
screenshot oracle, so no visual claim is made.
