# Validation — the SDK ladder (slice 7 2026-12-10 at pin 11cd443; slices 1–6 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.6** (slice 7, the other six dusts):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **73 passed; 0 failed** (71 slices 1–6 + 2 slice 7) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| source check | `cargo horizon-mod check` | exit 0, 358 API items, `Made for 11cd443` |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **182,984 B**, SHA-256 `1f8b0d90adfaedd99f4823784beaf8abda3798bbdefbfbd21648ac007cc06d27`, **282 entries**, `0.2.6 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py modern_industrialization` | **1/1** |
| generators | `tools/gen_materials.py --check`; `tools/carry_recipes.py` (45 jar files selected) | exit 0 |
| in-game (modded) | `launcher-game.sh build modern_industrialization` (`native-11cd443-611a047e6dad`, `Compiling modern_industrialization (1 of 1)`, 0.2.6), then `tools/e2e.sh` through the slot runner | **PASS** + `EXIT:0` (`evidence/modern_industrialization-e2e/e2e-dusts2-default.log`) |
| fail-capability (slice 7's) | `SELFTEST=material` leg (inverts the bauxite dust assertion) | **FAIL** + `EXIT:1` (`e2e-dusts2-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step). `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/` (`sdk-test-dusts2.log`, `sdk-test.log`,
`sdk-test-red-dusts2.log`, `sdk-clippy-dusts2.log`, `sdk-fmt-check-dusts2.log`, `sdk-check-src-dusts2.log`,
`sdk-build-dusts2.log`, `sdk-build2-dusts2.log`, `sdk-check-dusts2.log`, `sdk-fits-dusts2.log`,
`sdk-verify-dusts2.log`, `launcher-build-dusts2.log`) and
`ports/_shared/evidence/modern_industrialization-e2e/` (`e2e-dusts2-default.log`,
`e2e-dusts2-default-red.log` — the first run, lost to a harness SIGPIPE race in leg G, kept as the
record — `e2e-dusts2-selftest.log`).

**Slice 7's red proofs**: `sdk-test-red-dusts2.log` — the two new tests with the rows unimplemented,
**70 passed, 3 failed**, exit 101 (`bauxite_crushed_dust_to_bauxite_dust is carried`, the 49≠53 count,
the bench run crafting nothing); and `e2e-dusts2-default-red.log`, the first in-game run, which
failed only at the old leg-G `grep -qx` check (a `pipefail` SIGPIPE race, since fixed harness-side
to `grep -x … >/dev/null`, assertion strength unchanged).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–6 (the electric macerator, the coke oven and its
hatches, the recipe kind and the 3×3×4 matcher, the energy hatch family, the steam pair, slice 6's
material chains) and adds slice 7's leg Y: every new crushed dust (bauxite, chromium, lignite coal,
manganese, monazite, salt) and `sulfur_dust` give-accepted, and one `bauxite_crushed_dust` → at least
one `bauxite_dust` for exactly 1,000 FE (the jar's eu 2 × 50 ticks) in the electric macerator,
readout `9000/32000 FE`, count 1. The jar registers no macerator crushed-to-dust row for chromium or
manganese (centrifuge/chemical-reactor route), so those two are registration-only legs — no row was
invented. `SELFTEST=material` inverts the bauxite assertion (`EXIT:1`). The leg is headless;
this port has no screenshot oracle, so no visual claim is made.
