# Validation — the SDK ladder (slice 6 2026-12-10 at pin 11cd443; slices 1–5 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.5** (slice 6, the material chains):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **71 passed; 0 failed** (68 slices 1–5 + 3 slice 6) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| source check | `cargo horizon-mod check` | exit 0, 358 API items, `Made for 11cd443` |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **161,819 B**, SHA-256 `ef75ac91a2626c18e7c37edae2806bec673a7940cc8138715237d662809228df`, **230 entries**, `0.2.5 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| in-game (modded) | `launcher-game.sh build modern_industrialization` (`native-11cd443-a84fd659cd2d`, `Compiling modern_industrialization (1 of 1)`), then `launcher-game.sh run modern_industrialization` | **PASS** + `EXIT:0` (`evidence/modern_industrialization/repin-11cd443/e2e-material-default.log`) |
| fail-capability (slice 6's) | `SELFTEST=material launcher-game.sh run modern_industrialization` (inverts the iron-dust assertion) | **FAIL** + `EXIT:1` (`e2e-material-selftest.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits/build: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain — this port's `AGENTS.md` makes
`BUILD_LOCAL=1` the scoped exception for every step). `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/repin-11cd443/` (`sdk-test.log`,
`sdk-test-red-materials.log`, `sdk-clippy.log`, `sdk-fmt.log`, `sdk-check-src.log`,
`sdk-build.log`, `sdk-build-2.log`, `sdk-check.log`, `launcher-build.log`, `e2e-material-*.log`).

**Slice 6's red proof** is `sdk-test-red-materials.log`: the three new tests with the rows
unimplemented, **69 passed, 2 failed**, exit 101 (`coal_ore_to_coal_crushed_dust is carried`,
`the jar's dust smelting row is carried`). The third new test (raw iron → iron dust) already
passed on the carried row — it pins a row that existed but was never pinned or proven in game.

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–5 (the electric macerator, the coke oven and its
hatches, the recipe kind and the 3×3×4 matcher, the energy hatch family, the steam pair) and adds
the material chains (legs W–X): raw iron → at least one iron dust for exactly 2,000 FE in the
electric macerator (the jar's raw-metal row — the jar registers no crushed-iron item, see notes.md
slice 6), a freshly registered `coal_crushed_dust` → at least one coal dust for exactly 1,000 FE,
and iron dust → one `minecraft:iron_ingot` for exactly 400 mB in the bronze furnace.
`SELFTEST=material` inverts the iron-dust assertion (`EXIT:1`). The leg is headless;
this port has no screenshot oracle, so no visual claim is made.
