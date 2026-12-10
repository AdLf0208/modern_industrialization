# Validation — the SDK ladder (slice 5 2026-12-10 at pin 11cd443; slices 1–4 at their pins in notes.md)

The `.hnmod` ladder this file used to describe (staged `horizon.py check`/`test`/`build`, the
shared `horizon-ctl`, `SELFTEST=1`) applied to pin `1d63e0a5` and is kept in `notes.md` as the
behaviour contract of slice 1. What this port is validated with now is the SDK's own ladder at the
campaign pin, nightly `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, package **0.2.4** (re-cut from `0a875da` for slice 5):

| Step | Command | Result |
|---|---|---|
| pure core | `cargo test --offline` | **68 passed; 0 failed** (59 slices 1–4 + 9 slice 5) |
| lints | `cargo clippy --offline --all-targets -- -D warnings` | exit 0, 0 warnings |
| format | `cargo fmt --check` | clean |
| source check | `cargo horizon-mod check` | exit 0, 358 API items, `Made for 11cd443` |
| package build | `cargo horizon-mod build` (twice, `rm -f Cargo.lock` before each) | byte-identical (`cmp`), no packed `Cargo.lock` |
| package shape | `cargo horizon-mod check modern_industrialization.hmod` | exit 0, **150,067 B**, SHA-256 `d9d84f45c80881e61e2244e70ad2721776cf2d7dbe7a2694bba8c5bbc39f6e50`, **206 entries**, `0.2.4 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| forward fit | `cargo horizon-mod fits modern_industrialization.hmod --build 11cd4438…` | `11cd443  made for`, exit 0 |
| in-game (modded) | `launcher-game.sh build modern_industrialization` (`native-11cd443-903207687369`, `Compiling modern_industrialization (1 of 1)`), then `launcher-game.sh run modern_industrialization` | **PASS** + `EXIT:0` (`evidence/modern_industrialization/repin-11cd443/e2e-steam-default.log`) |
| fail-capability (slice 5's) | `SELFTEST=steam launcher-game.sh run modern_industrialization` (inverts the steam-less control) | **FAIL** + `EXIT:1` (`e2e-steam-selftest.log`) |
| red harness runs | the same default leg before the harness fixes | **FAIL** + `EXIT:1` ×2 (`e2e-steam-default-red.log`, `e2e-steam-default-red2.log`) |

Every SDK step ran through `ports/tools/build-slot.sh` (`--job sdk-mi`, `BUILD_LOCAL=1` with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits: the second box has no SDK, no
`wasm32-unknown-unknown` target and not the SDK toolchain). `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot directory, `rm -f Cargo.lock` before every build (the port ships
none; a test run's lock is removed before packaging). Logs:
`ports/_shared/evidence/modern_industrialization/repin-11cd443/` (`sdk-test.log`,
`sdk-test-red-steam.log`, `sdk-clippy.log`, `sdk-fmtclippy.log`, `sdk-check-src.log`,
`sdk-build.log`, `sdk-build-2.log`, `sdk-check.log`, `launcher-build.log`, `e2e-steam-*.log`).

**Slice 5's red proof** is `sdk-test-red-steam.log`: the nine new tests with nothing implemented,
**43 errors**, exit 101 (`cannot find type 'SteamMachine'`, `cannot find value
'STEAM_CAPACITY_FE'`, …).

**The in-game leg is fail-capable**: the launcher builds a game at `11cd443` carrying the package;
the scenario in `tools/e2e.sh` keeps slices 1–4 (the electric macerator, the coke oven and its
hatches, the recipe kind and the 3×3×4 matcher, the energy hatch family) and adds the steam pair:
a steam-less bronze macerator that runs nothing, a bronze macerator that clamps an over-fill at
2,000 mB and turns one stone into one cobblestone at 20 FE/t for exactly 200 mB, a bronze furnace
that smelts cobblestone→stone and raw iron→iron ingot for exactly 400 mB each, and a fed-but-empty
furnace control. `SELFTEST=steam` inverts the steam-less control (`EXIT:1`). The leg is headless;
this port has no screenshot oracle, so no visual claim is made.

The two red default runs are harness faults, kept as evidence: the second smelt was blocked by the
stone in the one output slot (upstream's start check, correctly refusing), and `setblock` over the
same block kept the old block entity. The fix is in `tools/e2e.sh` only (a second fresh furnace);
nothing in `src/` changed between the red and green legs.
