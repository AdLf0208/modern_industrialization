# Modern Industrialization → Horizon, slice 1 (the electric macerator)

Ported from **Modern Industrialization 2.5.12** (`AztechMC/Modern-Industrialization`,
**MIT**), the exact ATM10 jar `Modern-Industrialization-2.5.12.jar` (SHA-1
`20be5747c0c7f175f691f77de6df055be86d1a7a` = the pack's `modrinthHash`; SHA-256
`56f59a5a…5262`; kept at `ports/_shared/licence-cache/`, provenance in
`ports/_shared/carry-work/modern_industrialization/SOURCE.md`). Upstream
behaviour was read from tag `2.5.12` (commit `a02b76f4…8b57`), analysis only: the
port is a clean-room Rust rewrite. What was read and the numbers extracted:
[`FINDINGS.md`](FINDINGS.md).

**LOCAL-ONLY** until the maintainer approves publishing (ARCHITECTURE.md §8). MIT
is licence rank 0 (permissive); the approval is still required.

Status: **slices 1–7 implemented and verified in-game** — the electric macerator
(a 32,000 FE buffer, one input, four outputs, the LV overclock, 33 jar recipes),
the coke oven (a 3×3×3 brick shell with `formed`/`missing`, the jar's two coke
recipes), at slice 3 the four bronze hatches (item and fluid, in and out) a
shell position may hold, the controller's item pump through them, the
`bronze_plated_bricks`/coil companions and the coke oven's mod-readable recipe
kind, and at slice 4 the **energy hatch family** (`lv`/`mv`/`hv`/`ev`/
`superconductor` `_energy_input_hatch` and `_energy_output_hatch`, ten blocks)
with the controller aggregating an input hatch's buffer into its own run, and at
slice 5 the **steam pair** (`bronze_macerator` and `bronze_furnace`) on a 2,000 mB
steam slot at the bronze tier's 2 EU/t, and at slice 6 the **material chains**:
six crushed-dust items with their ore → crushed → dust macerator rows and the
jar's iron/copper/gold dust-to-ingot smelting rows in the bronze furnace, and
at slice 7 the remaining six crushed-dust/dust pairs (bauxite, chromium, lignite
coal, manganese, monazite, salt, plus the jar's `sulfur_dust` by-product) with the
four crushed → dust macerator rows the jar registers for them.
Everything else in the mod (the other machine families, the blast furnace and
the rest of the multiblocks, the cable tiers, the generators, the pipes, the
290-odd material recipes) is a planned gap (below).

> **Format (2026-11-18):** the port is now **one flat SDK `.hmod`** (mod API `0.2`, pin
> `0b14f8a`). The record of that migration — file map, helper→hook table, gaps, traps and the
> verification actually run — is [§Migration to the SDK format](#migration-to-the-sdk-format-2026-11-18)
> at the end of this file. Every `mixins/`, `.hnmod`, `content_root` and `horizon.py` paragraph
> above and below it is the history of the retired container; it is kept because it is the
> behaviour contract this slice must still honour, not because those files exist.


## Class + tier, approach, licence

- **Class `content`, tier `deep`** (`ports/ledger.csv`, from
  `ports/_shared/source-map/atm10-sources.csv`); it is **core** (not an add-on)
  and P0. Its declared dependencies are libraries: `grandpower` and `guideme`
  (required), `ae2`/`kuebjs`/`jei` (optional) — the first two map to Horizon
  APIs, not to ports (ARCHITECTURE.md §8, libraries are mapped).
- The **slice shape is machines**, not the mod's whole deep tier: a block entity,
  its state in NBT, a container, its own FE capability, a recipe tick and harness
  commands (`horizon/docs/modpacks.md`: a machines feature needs exactly that).
  The deep parts (custom renderers, the multiblock controllers, the generator
  networks) are deferred.
- Queue position: licence **rank 0**, mechanics, **core**, and the first machine a
  player meets in the pack's ore chain — its recipes are what turn ore into raw
  metal and ingots into dusts.
- **Licence: MIT → rank 0** (read from the jar's `neoforge.mods.toml` and its
  `LICENSE`). Local-only until the maintainer approves publishing.

## What the slice is

`modern_industrialization:electric_macerator`, one block:

- a **32,000 FE buffer** (`native_block_entity_energy`, API 142; the int `energy`
  in the saved compound) that any face may fill and nothing may drain
  (upstream's `EnergyComponent.buildInsertable` is insert-only). The mod's own
  default is **1 EU = 10 FE**, so 3,200 EU = 32,000 FE;
- **one item input slot** and **four item output slots** (`ModContainer`):
  hoppers insert into slot 0 and pull from slots 1..=4;
- **`CrafterComponent`'s tick** in the pure runtime: a run starts when the buffer
  holds at least 1 EU, takes its inputs at the start, consumes
  `min(recipeMaxEu, recipeEnergy - usedEnergy)` EU a tick, and gives its outputs
  when `usedEnergy == eu * duration`;
- the **LV tier's numbers**: base rate `max(8, eu)` EU/t, ceiling 32 EU/t, and the
  efficiency-tick overclock `base + efficiency * totalEu / 600` — 72 ticks for a
  200-EU recipe, 9 for a 1,600-EU one; one finished run adds a tick, a tick that
  used less than the maximum removes one, and a warm machine stays locked to its
  recipe until the ticks reach zero;
- **33 recipes** from the jar (`tools/carry_recipes.py` prints them from the
  package, so every number is the jar's): the `vanilla_recipes/macerator/` set and
  the material recipes over vanilla items;
- `/modern_industrialization info <x> <y> <z>` — the readout the check asserts —
  plus `energy` and `efficiency`, the harness controls (precedent: `/powah set`,
  `/mekanismgenerators energy`).

## Behaviour (upstream → this port)

| | Upstream | This port |
|---|---|---|
| buffer | `EnergyComponent` over `casing::getEuCapacity`, 3,200 EU for LV | 32,000 FE at 1 EU = 10 FE, in the block's `Capabilities.Energy.BLOCK` store |
| insert | `insertEu(max)` = `min(max, capacity - stored)`, every face | `max_insert = capacity`, every `insert_face`; `max_extract = 0` |
| start | `usedEnergy == 0`, `consumeEu(1, SIMULATE) == 1`, `canStartRecipe` | same, plus a start-time output-room check |
| inputs | taken at the start (`takeItemInputs`) | same |
| rate | `min(totalEu, min(max(baseEu, eu) + eff*total/600, maxEu))` | same, unit-tested |
| progress | `usedEnergy` grows by the EU consumed; `getProgress = used/receiptEnergy` | same; the info line prints it in thousandths |
| finish | outputs put at the end, `probability` rolled per output | same (a seeded roll per tick and position) |
| overclock | `getRecipeMaxEfficiencyTicks` per recipe; +1 on a finished run, -1 on a starved tick; clamped on a recipe change | same, unit-tested (72 and 9) |
| warm lock | while `efficiency > 0`, only the active recipe is considered | same |
| block | `destroyTime 4.0`, `requiresCorrectToolForDrops`, `mapColor METAL`, `mineable/pickaxe` + `needs_stone_tool`, no spawns, not a redstone conductor | iron-block template, hardness 4.0, resistance 6.0, stone sounds, requires the right tool, both tags; spawns/redstone conduction are the template's |
| model | a custom `modern_industrialization:machine` loader: casing + front/top overlays composited, `active` variants | a plain model: the `basic_machine_hull` casing with the macerator's front and top overlays as thin outer quads, no `active` state |
| GUI | progress bar, energy bar, efficiency bar, slot panel, auto-extract, side configuration | none: the container is the automation path and the command is the readout |
| loot | self-drop with its contents in components | self-drop; the buffer and inventory are lost |

## Hooks

| Hook (API) | Helper | What it does |
|---|---|---|
| `block_entity` (15) | `block_entity.rs` | The block gets a block entity. |
| `block_entity_ticks` (15) | `ticks.rs` | It ticks on the server. |
| `block_entity_container` (16) | `container.rs` | One input slot, four output slots. |
| `block_entity_energy` (142) | `energy.rs` | The 32,000 FE buffer (`energy` in the saved compound). |
| `block_entity_tick` (17) | `tick.rs` | One tick of the machine. |
| `register_commands` (8) | `register.rs` | `/modern_industrialization info\|energy\|efficiency`. |
| `perform_command` (8) | `perform.rs` | The command bodies. |
| `content_root` (AE2 pattern) | `embedded_content.rs` | Writes the embedded `.hmod` to `.horizon-cache/` and appends it to the dev list. |

**8 injections: 7 stamped hooks + the `content_root` target; 0 unstamped hooks,
no guessed API.** The buffer is a real `Capabilities.Energy.BLOCK` store: another
mod's cable or cell can fill it with `native_energy_insert`/`native_move_energy`
(API 142), which is the interop the pack's `powah` cable and
`mekanismgenerators` generator speak.

## Commands (harness additions)

```
/modern_industrialization info <x> <y> <z>
modern_industrialization:electric_macerator at 0,100,0: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=340
/modern_industrialization energy <amount> <x> <y> <z>        (operator level 2)
Energy set to 10000 FE.
/modern_industrialization efficiency <ticks> <x> <y> <z>     (operator level 2)
Efficiency set to 72 ticks.
```

`t=` is the world game time, so the in-game check can tell a fresh reply from a
stale one. `energy` and `efficiency` are harness controls, not upstream gameplay
(upstream has no such command), recorded as additions.

## Content (`.hmod`)

`content/` is checked in assembled; `content/README.md` lists every file and
where it came from. The package declares the block, the nine dust items, a
creative tab, the blockstate, a port-authored block model, 10 item models and
their textures, the lang keys, the 26.3 self-drop loot table (the **singular
typed** condition), and the `mineable/pickaxe` + `needs_stone_tool` tags.
**No crafting recipe is carried**: the machine's own recipe needs six MI
components (invar rotary blade, motors, pistons, a basic machine hull, a tin
cable, analog circuits) that this slice does not register, so carrying it would
drop it at load. The block is obtainable from its creative tab.

## Deviations and gaps (slice 1)

1. **No crafting recipe** for the machine or the dusts (see above); the creative
   tab is the entry point.
2. **33 of the jar's 324 macerator recipes.** The other 290-odd need MI's own
   ingots, plates, gears, rods and wires, which this slice does not register;
   tag inputs (`c:ores/iron`…) were resolved to the vanilla items the tags hold,
   which is why three jar rows became four rows for the ore variants.
3. **No data-driven recipe type.** The pin offers no machine-recipe registry for
   a native mod, so the table is a `const` in `runtime.rs`; adding a recipe is a
   code change. Recorded as the issue shape "a data-driven machine recipe type".
4. **No menu/GUI.** `ModContainer` has no per-slot `may_place` for a player's menu
   at this pin (a hopper menu would let a player fill the output slots), so the
   container has `menu: None`; automation and the command are the interfaces.
5. **No side configuration, no auto-extract, no upgrades/casing/overdrive** — the
   LV tier's own overclock is the only speed mechanism.
6. **No `active` block state**, so the idle model always shows, and there is no
   light, no particles, no hum. The front/top overlays stay as carried.
7. **No orientation**: upstream's facing is block-entity model data; the port's
   model is fixed, front to the north.
8. **Output slots are not machine-locked** during a run: the start check keeps the
   run from beginning without room, and a player who fills an output slot
   mid-run makes the finished output overflow and be lost (upstream loses it too,
   after locking the slot at the start).
9. **Breaking the machine loses its FE and its inventory** (upstream carries them
   in block-item components).
10. **The rest of the mod**: the other machine families (mixer, assembler, packer,
    cutting machine, chemical reactor, electrolyzer, centrifuge, blast furnace,
    distillery, wiremill, polarizer, water pump, quarry…), the multiblocks (coke
    oven, blast furnace, distillation tower, heat exchanger, vacuum freezer,
    implosion compressor, fusion reactor), the steam machines and boilers, the
    generators and the nuclear chain, pipes/cables/hatches/storage units, the
    material part system, the tools/armor/quantum gear, the GuideME book, the
    recycling/replicator chain and the config are **not ported**.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Verification

Pin **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`**, mixins
**`5a64af938ec86b00d53d16a408aabc0038fb3e57`** (schema 6); checkouts
`ports/_shared/pins/horizon-1d63e0a` and `.../horizon-mixins-5a64af9`. Every
build, test and e2e ran through `ports/tools/build-slot.sh` (never a bare
`cargo`, `CARGO_INCREMENTAL=0`, no `--target-dir`); compile steps ran on the
second box through the same runner, the game legs locally (slot `e2e`; the
runner forwards them when the script is portable). The e2e used the pin-matched
shared `horizon-ctl` (`ports/_shared/bin/horizon-1d63e0a5/horizon-ctl`) and the
port's own fast game.

### Ladder

| Step | Command | Result |
|---|---|---|
| runtime tests (RED) | `cargo test --offline` with the tests and no implementation | **cargo_exit 101**, `65 previous errors` (`cannot find function 'recipe_max_eu'`, `'apply_outputs'`, the type's methods) — the API the tests demand did not exist |
| runtime tests | `cargo test --offline` in the port | **26 passed**, 0 failed |
| format | `cargo fmt --check` | clean |
| runtime lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** |
| stage | `tools/horizon.py check` (stages first) | 8 injections, 2 modules |
| check | `tools/horizon.py check` | `cargo_exit: 0`, **0 warnings** (`horizon-check.log`) |
| embedded test | `tools/horizon.py test` | `test result: ok. 26 passed; 0 failed; 1240 filtered out`, `cargo_exit: 0` (`horizon-test.log`) |
| fast build | `tools/horizon.py build` | `cargo_exit: 0`, **0 warnings** (`horizon-build.log`) |
| e2e | `build-slot.sh e2e -- … -- tools/e2e.sh` | **PASS, `EXIT:0`**, 0 `FAIL:` lines (`e2e-default.log`) |
| fail-capable run | `SELFTEST=1 tools/e2e.sh` | **FAIL as required, `EXIT:1`** (`e2e-selftest.log`) |
| content `.hmod` | `cargo-horizon-mod build` + `check` | **18,106 B**, SHA-256 `d6c75d1f…7558`, **50 entries**, API 0.2, `no code: content only` |
| native `.hnmod` | `python3 tools/package.py` | **28,136 B**, SHA-256 `20767db7…1833`, **13 entries** (the embedded `.hmod` is byte-identical to `content/`) |
| load-check | `tools/hmod-load.sh` (shared game) | **PASS with `--dev-mod`**, unknown without it (`hmod-load.log`) |
| e2e log checker | `python3 ports/tools/check-e2e-logs.py modern_industrialization --strict` | `logs=2 ok=2 missing-exit=0 bad-exit=0`, exit 0 |

Evidence: `ports/_shared/evidence/modern_industrialization/`
(`horizon-check.log`, `horizon-test.log`, `horizon-build.log`, `e2e-default.log`,
`e2e-selftest.log`, `hmod-load.log`).

Two behaviour tests were added **after** the first in-game run found the gap they
pin: a machine whose efficiency was set but which had no run (the harness
control's state) did nothing, because the start phase only considered the active
recipe. The e2e's `F` leg failed with `the overclocked machine does not report
320 FE/t: … 10000/32000 FE, progress 0/1000, active none`, the fallback and the
upstream clamp (`efficiency = min(efficiency, maxEfficiencyTicks)`) went in, and
the two tests now hold both.

### The in-game check (quoted from `e2e-default.log`)

Overworld arena at y=100; the test machine at `0,100,0`, the "no energy" control
at `0,100,4`, the "no input" control at `4,100,0`. Quoted verbatim (the `{}`
lines are `ctl` replies):

```
== control: the same binary without its embedded content ==
  without the embedded content, block(0,100,0) = 'minecraft:air'
== A: a fresh machine is empty and idle ==
  modern_industrialization:electric_macerator at 0,100,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=148
== B: control — input, no energy, nothing happens ==
  modern_industrialization:electric_macerator at 0,100,4: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=215
  has(0,100,4) minecraft:stone x1: ok
== C: control — energy, no input, nothing happens ==
  info(4,100,0): modern_industrialization:electric_macerator at 4,100,0: 10000/32000 FE (1000 EU), progress 0/1000, 0 FE/t, efficiency 0/0, active none, t=285
== D: one stone becomes one cobblestone for exactly 2000 FE ==
  modern_industrialization:electric_macerator at 0,100,0: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=340
  has(0,100,0) minecraft:cobblestone x1: ok
== E: one iron ore becomes three raw iron for exactly 4000 FE ==
  modern_industrialization:electric_macerator at 0,100,0: 4000/32000 FE (400 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=421
  has(0,100,0) minecraft:raw_iron x3: ok
== F: at efficiency 72 the machine runs at 320 FE/t ==
  modern_industrialization:electric_macerator at 0,100,0: 18080/32000 FE (1808 EU), progress 120/1000, 320 FE/t, efficiency 9/9, active modern_industrialization:ancient_debris_to_netherite_scrap, t=454
  modern_industrialization:electric_macerator at 0,100,0: 4000/32000 FE (400 EU), progress 0/1000, 0 FE/t, efficiency 0/9, active none, t=534
  has(0,100,0) minecraft:netherite_scrap x2: ok
== G: a run in progress survives save, quit and relaunch ==
  before save: modern_industrialization:electric_macerator at 0,100,0: 18080/32000 FE (1808 EU), progress 120/1000, 80 FE/t, efficiency 0/9, active modern_industrialization:diamond_to_diamond_dust, t=576
  after relaunch: modern_industrialization:electric_macerator at 0,100,0: 8800/32000 FE (880 EU), progress 700/1000, 80 FE/t, efficiency 0/9, active modern_industrialization:diamond_to_diamond_dust, t=693
  resumed to: modern_industrialization:electric_macerator at 0,100,0: 4000/32000 FE (400 EU), progress 0/1000, 0 FE/t, efficiency 0/9, active none, t=1552
  has(0,100,0) modern_industrialization:diamond_dust x1: ok
  embedded content: 18106 B, byte-identical to content/modern_industrialization.hmod
PASS: … one .hnmod installs both the block and the behaviour
EXIT:0
```

What the numbers prove:

- a machine with **no energy** leaves its stone in the input for 40 ticks and
  stores nothing; a machine with **energy and no input** keeps its 10,000 FE for
  40 ticks — the two controls the scenario is built around;
- a stone costs **exactly 2,000 FE** (200 EU at 8 EU/t: 25 ticks) and gives one
  cobblestone; the buffer reads 8,000 of 10,000 afterwards and the machine is
  idle;
- an iron ore costs **exactly 4,000 FE** (400 EU, a 200-tick recipe at 2 EU/t) and
  gives **three** raw iron — the duration is honoured, not a fixed 25 ticks;
- at efficiency 72 the machine runs at **320 FE/t** (32 EU/t) and an ancient
  debris still costs **exactly 16,000 FE** (1,600 EU) — the overclock is faster,
  not cheaper. The info shows `efficiency 9/9` because upstream clamps the 72
  earned ticks to the *recipe's* own maximum (9 for a 1,600-EU recipe) when the
  recipe changes; the rate is the same 32 EU/t either way;
- a half-finished diamond run (progress 120‰ before the save) is **still the same
  run** after `save`, `quit` and relaunch (progress 700‰, same recipe, same
  rate), then finishes at exactly 20,000 − 16,000 = **4,000 FE** with one
  diamond dust;
- the embedded content file the bundle wrote is **byte-identical** to
  `content/modern_industrialization.hmod`, and the same binary with
  `.horizon-cache` made unusable cannot register the block at all — so the "one
  `.hnmod` installs both halves" claim is not vacuous.

### Fail-capable check (evidence `e2e-selftest.log`)

`SELFTEST=1` flips B's "no energy, no output" assertion; the run then fails as
required:

```
  SELFTEST: expecting a machine with no energy to have processed its input (this must fail)
FAIL: SELFTEST flipped: the machine with no energy made nothing, as it should
EXIT:1
```

### Content load check (evidence `hmod-load.log`)

The shared unmodded `1d63e0a5` game with
`--dev-mod content/modern_industrialization.hmod` registers the block
(`block 0,64,0 = modern_industrialization:electric_macerator`) and gives its item;
the **same world without `--dev-mod`** answers
`Unknown block type 'modern_industrialization:electric_macerator'` and the block
stays air, so the check cannot pass vacuously. `PASS`, `EXIT:0`.

## Pin findings for the next slice

- `block_entity_energy` (API 142) is a real `Capabilities.Energy.BLOCK` store: the
  amount is the int `energy` in the saved compound, and the capability is
  insert/extract/move (`native_energy_insert`, `native_energy_extract`,
  `native_move_energy`). This slice writes `energy` from its own tick and the
  engine's capability path reads the same key — a cable from another port can
  fill the buffer without any change here.
- `ModContainer` has `slots`, `faces`, `inputs`, `outputs` and `menu`; hoppers
  insert only into `inputs` and pull only from `outputs`, and `faces` decides
  which slots a side reaches. There is **no per-slot player rule** for a mod menu
  (`native_menu_slot_rules` reaches only content menu types), so a machine's GUI
  cannot keep a player out of its output slots today.
- A block entity's writes inside its own tick persist here (the run's progress,
  efficiency and buffer all survived save + relaunch), and `mark_modified` is
  still called for the chunk.
- `horizon.py check` requires the embedded `.hmod` to exist at
  `mixins/<id>/data/<id>-content.hmod` **before** it runs: `native_data!` is an
  `include_bytes!` of `native-data/<id>/<file>` in the staged tree, so a fresh
  clone must build the content package first (`tools/package.sh` does both).
- The `.hnmod` bytes are reproducible **on one box** (two local builds gave
  `20767db7…`): the two build machines differ only in Python's zlib
  (3.14.9 + zlib-ng vs 3.14.4 + zlib), whose deflate output differs, so the same
  contents hash differently across boxes (verified entry-by-entry equal).

## Slice 2 — the coke oven multiblock (2026-11-21)

**Pin** `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` + mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`
(the campaign pin; `.horizon/sdk` was deleted so the SDK refetched, and `cargo horizon-mod check`
reports `Made for 0a875da`). Package version **0.2.1**.

**The gap it closes.** "Next slices" #6 below (the multiblocks: controllers, hatches and shape
matching), which is also the add-on `industrialization_overdrive`'s most blocking parent gap: its
`tools/parent_surface.py` run names `modern_industrialization:coke_oven` and "multiblock shell
(ShapeTemplate / SimpleMember / HatchFlags)" ABSENT
(`ports/_shared/evidence/industrialization_overdrive/parent-surface-matrix.log`). Class `content`,
tier `deep`; shape `machines`, as `horizon/docs/modpacks.md` asks of a multiblock (a controller
block entity, its saved state, its container, its energy and a recipe tick).

### The shape and the numbers, read from tag 2.5.12

`MultiblockMachines.cokeOven`:

```java
SimpleMember bricks = SimpleMember.forBlock(() -> Blocks.BRICKS);
ShapeTemplate cokeOvenShape = new ShapeTemplate.Builder(MachineCasings.BRICKS)
        .add3by3Levels(-1, 1, bricks, cokeOvenHatches).build();
```

- `add3by3Levels(-1, 1, …)` writes the full 3×3 at y=-1, the 3×3 at y=0 with `(0,0,1)` hollow, and
  the full 3×3 at y=1; `build()` removes `(0,0,0)`. That is **25 members, all `minecraft:bricks`**
  (9 + 7 + 9): a 3×3×3 box whose front-centre of the middle layer is the controller and which
  extends two blocks to +z. **The shell is vanilla bricks** because that is the block upstream's own
  `SimpleMember` names; the mod's own block in this multiblock is the controller. (A 3×3 shell of the
  mod's *own* machine blocks is the steam blast furnace's shape — `fire_clay_bricks` over 3×3×4 —
  not the coke oven's. The artefact wins over the brief's wording here, and the e2e still uses one
  of the mod's own blocks in the shell: the macerator in a gap must *not* form it.)
- `SteamCraftingMultiblockBlockEntity.getBaseRecipeEu` is `getRecipeEu(steelHatches ? 4 : 2)` and
  `getMaxRecipeEu` returns the same, so **2 EU/t with no overclock**; `SteamHelper.consumeSteamEu`
  takes 1 mB of steam per EU.
- the jar's two recipes under `materials/coke_oven/`: `coke.json` (1 coal → 1 coke, 2 EU/t, 600
  ticks) and `coke_dust.json` (1 `#c:dusts/coal` → 1 coke dust, the same). Each also names a fluid
  output — 500 mB of `modern_industrialization:creosote` at 50%, which this slice does not model.
- `AbstractCraftingMultiblockBlockEntity`: while the shape does not match (`NOT_MATCHED`) the crafter
  is **not ticked at all**, and a re-match goes to `TRYING_TO_RESUME` and continues the run — so a
  broken shell pauses a run and rebuilding resumes it, exactly as this port does.

### What was built

| piece | where |
|---|---|
| the shell template (`ShellMember`, `COKE_OVEN_SHELL`'s 25 rows) and `match_shell` | `src/runtime.rs` |
| `shell_relevant`: only a member's or the controller's block can change a match | `src/runtime.rs` |
| `CokeOven` (buffer, run, `formed`, `missing`) at the steam tier's fixed 2 EU/t | `src/runtime.rs` |
| `COKE_RECIPES` (2 rows) and `coke_recipe` | `src/runtime.rs` |
| `MachineRecipe` — `MaceratorRecipe` renamed to upstream's own class name, now that two machines have tables | `src/runtime.rs`, `tools/carry_recipes.py` |
| the controller's Part (saved data, ticks, one tick, its two slots) | `src/lib.rs` |
| the match: `block_changed` reads the shell, `level_tick_post` writes `formed`/`shellMissing` | `src/lib.rs` |
| `info`/`energy` learn the coke oven; `info` prints `formed true|false, missing N` | `src/lib.rs` |
| the block, the `coke` and `coke_dust` items, models, textures, loot, tags, lang, creative tab | `assets/`, `data/` |

**Two new hooks, both stamped and both present at the previous pin: `block_changed` (v1) and
`level_tick_post` (v1)** — 10 hooks in all. The match cannot run in a block-entity tick:
`BlockEntityTickEvent` carries `pos` and the entity and **no level** (slice 1's gap 2). So
`block_changed` does the reads through a read-only `LevelHost` and `level_tick_post`, which has the
`ServerHost`, writes the answer with `merge_data`. The cadence is upstream's too — on block updates,
not every tick.

### The red proof (verbatim, `evidence/modern_industrialization/sdk-test-red-slice2.log`)

`cargo test --offline` with the 14 new tests written and nothing implemented:

```
error[E0425]: cannot find value `COKE_OVEN_SHELL` in this scope
error[E0405]: cannot find trait `Shell` in this scope
error[E0422]: cannot find struct, variant or union type `CokeOven` in this scope
error[E0425]: cannot find function `shell_relevant` in this scope
error: could not compile `modern_industrialization` (lib test) due to 37 previous errors
```

37 errors, exit 101.

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test.log` | **41 passed**, 0 failed (27 + 14 new) |
| lints | `sdk-clippy.log` | exit 0, **0 warnings** |
| format | `sdk-fmt.log` | `rustfmt --edition 2024 --check` exit 0 |
| build 1 + 2 | `sdk-build.log`, `sdk-build-2.log` | **byte-identical**, `7308bcf2…` |
| package | — | **62,560 B**, SHA-256 `7308bcf29c29cabca7def755bb99837a8617ffdb3813c10d4e658fd22dcd5289`, **75 entries**, no packed `Cargo.lock` |
| check | `sdk-check.log` | exit 0, `modern_industrialization 0.2.1 (native-mod, format native-1/0a875da…/e59da909…, for 26.3)` |
| fits (the pin) | `sdk-fits.log` | `0a875da  made for`, exit 0 |
| fits (another build) | `sdk-fits-next.log` | `0b14f8a  fits`, exit 0 |
| gate | `verify-sdk-package.py` | **1/1** |
| in game | `evidence/modern_industrialization-e2e/e2e-launcher.log` | **PASS** + `EXIT:0` |
| control | `e2e-launcher-control.log` | **FAIL** + `EXIT:1` (`expected …electric_macerator at 0,100,0, got 'minecraft:air'`) |
| fail-capability | `e2e-launcher-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the unformed oven ran nothing and burned nothing, as it should`) |
| log gate | `check-e2e-logs.py modern_industrialization-e2e --strict` | logs=4 ok=4 |

One `fits` run failed transiently (`fits`: GitHub API `Connection reset by peer`, exit 2) and was
re-run; the green log is the re-run. The launcher rebuilt the game for this version
(`Compiling modern_industrialization (1 of 1)`, `native-0a875da-60718813c863`), and that export is
what the three legs above ran against.

### The in-game leg (quoted from `e2e-launcher.log`, Overworld, controller at 8,101,0)

```
== A: the coke oven controller alone is unformed and names the 25 missing members ==
  block(8,101,0) = modern_industrialization:coke_oven
  slots(8,101,0) = 2
  oven(8,101,0): modern_industrialization:coke_oven at 8,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed false, missing 25, active none, t=1550
== B: control — an unformed coke oven runs nothing and burns nothing over 620 ticks ==
  set_energy(8,101,0) = 20000 FE
  modern_industrialization:coke_oven at 8,101,0: 20000/32000 FE (2000 EU), progress 0/1000, 0 FE/t, formed false, missing 25, active none, t=2187
  has(8,101,0) minecraft:coal x1: ok
  has(8,101,0) modern_industrialization:coke x0: ok
== C: a 3x3x3 shell of 25 bricks forms it; one coal becomes one coke for exactly 12000 FE ==
  shell(8,101,0) = 25 bricks
  oven(8,101,0): modern_industrialization:coke_oven at 8,101,0: 19880/32000 FE (1988 EU), progress 10/1000, 20 FE/t, formed true, missing 0, active modern_industrialization:coke_oven_coal_to_coke, t=2249
  running: modern_industrialization:coke_oven at 8,101,0: 19100/32000 FE (1910 EU), progress 75/1000, 20 FE/t, formed true, missing 0, active modern_industrialization:coke_oven_coal_to_coke, t=2288
  has(8,101,0) minecraft:coal x0: ok
  modern_industrialization:coke_oven at 8,101,0: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, formed true, missing 0, active none, t=2920
  has(8,101,0) modern_industrialization:coke x1: ok
== C2: the jar's second coke oven recipe (coal dust), and the items the package ships ==
  block(8,101,0) = modern_industrialization:coke_oven
  oven(8,101,0): modern_industrialization:coke_oven at 8,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, active none, t=2973
  slots(8,101,0) = 2
  set_energy(8,101,0) = 20000 FE
  modern_industrialization:coke_oven at 8,101,0: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, formed true, missing 0, active none, t=3609
  has(8,101,0) modern_industrialization:coke_dust x1: ok
  give(coke_dust) = {"given":1,"ok":true}
  give(no_such_item) = {"error":"unknown item modern_industrialization:no_such_item"}
== D: breaking one brick unforms the oven and freezes the run ==
  before the break: modern_industrialization:coke_oven at 8,101,0: 18740/32000 FE (1874 EU), progress 105/1000, 20 FE/t, formed true, missing 0, active modern_industrialization:coke_oven_coal_to_coke, t=3747
  oven(8,101,0): modern_industrialization:coke_oven at 8,101,0: 18420/32000 FE (1842 EU), progress 131/1000, 20 FE/t, formed false, missing 1, active modern_industrialization:coke_oven_coal_to_coke, t=3776
  after 120 unformed ticks: modern_industrialization:coke_oven at 8,101,0: 18420/32000 FE (1842 EU), progress 131/1000, 20 FE/t, formed false, missing 1, active modern_industrialization:coke_oven_coal_to_coke, t=3912
  has(8,101,0) modern_industrialization:coke x0: ok
  a wrong block in the gap does not re-form it (the shell is block-specific)
  block(9,102,2) = modern_industrialization:electric_macerator
  oven(8,101,0): modern_industrialization:coke_oven at 8,101,0: 18420/32000 FE (1842 EU), progress 131/1000, 20 FE/t, formed false, missing 1, active modern_industrialization:coke_oven_coal_to_coke, t=3936
  a brick put back re-forms it and the paused run finishes
  block(9,102,2) = minecraft:bricks
  oven(8,101,0): modern_industrialization:coke_oven at 8,101,0: 18140/32000 FE (1814 EU), progress 155/1000, 20 FE/t, formed true, missing 0, active modern_industrialization:coke_oven_coal_to_coke, t=3958
  resumed: modern_industrialization:coke_oven at 8,101,0: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, formed true, missing 0, active none, t=4588
  has(8,101,0) modern_industrialization:coke x1: ok
PASS: …
EXIT:0
```

What the numbers prove: the shell is matched member by member (25 → 0, and one brick short is
`missing 1`); the unformed controller burns nothing over the recipe's whole 620 ticks; the formed
one runs at exactly 20 FE/t (2 EU/t) and one coal costs exactly 12,000 FE (1,200 EU over 600 ticks)
into one coke; a **player break** of one member flips `formed` to false within the tick the level
commits it, and the run sits at 131‰ for 120 ticks without spending a FE; a *different* block in the
gap (this port's own macerator) does not form it, so the template is block-specific; the brick back
re-forms it and the same run finishes for the recipe's total, 8,000 FE left of 20,000.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the multiblock shell, `formed` and the missing-block readout | **tested** — A (controller alone: `formed false, missing 25`), C (25 bricks: `formed true, missing 0`), C2 (a controller re-placed on a standing shell re-forms it), D (a player break: `formed false, missing 1`; a macerator in the gap: still `missing 1`; the brick back: `formed true, missing 0`) |
| the jar's coke recipe (1 coal → 1 coke, 2 EU/t, 600 ticks) | **tested** — C: exactly 12,000 FE, 1 coke, the coal consumed; the unit test pins 998‰ at tick 599 |
| the jar's coke-dust recipe (`#c:dusts/coal` → 1 coke dust) | **tested** — C2: exactly 12,000 FE, 1 coke dust |
| the unformed controller (the counterfactual) | **tested** — B: 20,000 FE and the coal unchanged over 620 ticks, no product, no progress; `SELFTEST=1` inverts it |
| pause and resume on a broken/rebuilt shell | **tested** — D: frozen at 131‰ for 120 ticks with no energy, then the same run finishes for the recipe's total |
| the controller block | **tested** — placed, read back by id, and broken by a player (the self-drop loot table is carried; the drop itself is not asserted) |
| the `coke` and `coke_dust` items | **tested** — made by the recipes and read back; `ctl give` gives them; an unknown id is refused with `{"error":"unknown item …"}` |
| the creosote fluid output (500 mB at 50%) | **not ported** — a mod fluid cannot live in a block-entity tank at this pin (`enderstorage`'s measured gap); the item half is carried and the fluid half is dropped, as upstream drops a chance output that has nowhere to go |
| hatches (item/fluid input/output and the 18 hatchable positions) | **not ported** — the shell is 25 bricks and the controller carries one input and one output slot |
| the `active` model state, the GUI, the orientation | **not ported** — as slice 1 (no custom loader, no menu, no facing) |

### Deviations this slice introduces

1. **Steam is modelled as FE.** Upstream's steam multiblock stores steam (1 mB = 1 EU) in fluid
   hatches; this slice stores the same energy as FE at the mod's own 1 EU = 10 FE (32,000 FE for the
   3,200 EU an LV-equivalent buffer holds). A steam tank is the gap above, not a preference.
2. **The controller carries the item slots** (one in, one out) instead of hatches, so a run whose
   product differs from what the output slot holds waits until the slot is empty — the e2e empties
   it by breaking and re-placing the controller, which a full port would do with a hopper or a
   second output hatch.
3. **No orientation:** upstream rotates the shape with the controller's facing; this shape is fixed
   (the box extends two blocks to +z) because the port has no facing state (slice 1, gap 7).
4. **No overclock:** the coke oven's only overclock source is steel hatches (4 EU/t), not ported; the
   rate is the bronze tier's 2 EU/t, as `getBaseRecipeEu` has it.
5. **`/modern_industrialization info`'s refusal** now reads "That block entity is not one of this
   port's machines." (it covers two machines); `energy` fills either buffer and `efficiency` stays
   the macerator's.

### Pin findings for the next slice

- **`BlockEntityTickEvent` still has no level** (slice 1's gap 2). Anything in a block-entity tick
  that reads the world needs the two-hook split this slice uses: `block_changed` gives
  `&dyn LevelHost` + `BlockChangedEvent { dimension, pos, old, new }` (reads), `level_tick_post`
  gives `HostSide::Server(&mut dyn ServerHost)` + `LevelRef` (writes). `LevelHost` has no write at
  all. `LevelDimension::key().id()` is the dimension key the queue is keyed by.
- **`block_changed` hears both `/setblock` and a player's `destroyBlock`** (legs A/C/D), so a shape
  match needs no `break_block` listener.
- **A block-entity tick's write-back needs a *payload* difference, not just a resized `items`
  vector.** Slice 1's `data` marker is what makes the reply real: keying materialisation on
  `items.len()` alone left `ctl container` answering `{"slots":[]}` while the tick left the reply
  `Changed`. The oven now sets the marker and also checks the length, so a `merge_data` reload that
  shrinks the vector re-materialises it.
- **A machine inside its own shell is unreachable by a click** (the same fact `rftoolsbuilder`
  learned): the e2e breaks the controller from in front of its face (z=-1.5) because from behind the
  shell's own back wall is what the ray hits, and `ctl break` exits 1 when the ray finds nothing.
- **`uses.json` records `type:BlockPos built: full`** at the `block_pos` command helper (and `cargo
  horizon-mod check` prints the same advisory), because the scan
  resolves the `CommandArgumentValue::BlockPos` *variant* to the SDK type of the same name, while the
  variant carries `[i32; 3]`. It is the `Recipe` false entry's class (§"Registry fit-gate repair")
  and harmless here — `BlockPos` is constructible with the same three fields at `0b14f8a`, and
  `fits --build 0b14f8a` is green.
- **Upstream observation, not a defect fix:** the guidebook says the coke oven needs a *steam* fluid
  input hatch to start, while both jar recipes declare no fluid input at all. The port runs the
  recipes as the data declares them; the guidebook's sentence is upstream's prose, not a rule its
  data implements.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 3 — the hatches, the multiblock companions and the recipe kind (2026-11-21)

**Pin** `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.2**.

**The gap it closes.** `notes.md` 6a ("the hatches: a block per hatch type that a shell position
may hold, its own one-slot container/tank, and the controller aggregating them"), plus the two
parent-surface rows `industrialization_overdrive`'s own `tools/parent_surface.py` names as blocking
after the shape: `bronze_plated_bricks` (its pyrolyse oven's shell and casing) and
`cupronickel_coil`/`kanthal_coil` (its `pyrolyse_oven_tier` data map), and "a mod-registered
*machine* recipe kind" / `MachineRecipeType` (its pyrolyse oven proxies the parent's coke recipes).
Class `content`, tier `deep`; shape `machines`, as `horizon/docs/modpacks.md` asks of a multiblock's
inventory and its shell.

### The numbers, read from tag 2.5.12

| Where | What it says |
|---|---|
| `MultiblockMachines.cokeOven` | `cokeOvenHatches = new HatchFlags.Builder().with(ITEM_INPUT).with(ITEM_OUTPUT).with(FLUID_INPUT).with(FLUID_OUTPUT).build()` on both end layers (`add3by3Levels(-1, 1, bricks, cokeOvenHatches)`) |
| `ShapeTemplate.hatchFlags` | a `Map<BlockPos, HatchFlags>`: the middle ring keeps `HatchFlags.NO_HATCH`, so a hatch there cannot form the oven |
| `MultiblockHatches.registerItemHatches("Bronze", "bronze", …, 1, 1, …)` | `bronze_item_input_hatch` / `bronze_item_output_hatch`, **one** item slot each |
| `MultiblockHatches.registerFluidHatches("Bronze", "bronze", …, 4)` | `bronze_fluid_input_hatch` / `bronze_fluid_output_hatch`, **4,000 mB** each (four buckets) |
| `HatchType`/`HatchTypes` | the `HatchType` values `item_input`, `item_output`, `fluid_input`, `fluid_output`, plus the energy/nuclear/large-tank kinds this slice does not port |
| `MultiblockHatches` energy hatches | `lv_energy_input_hatch` etc. are a **different, tiered** family; the add-on's fifth hatch kind is one of them, a later slice |
| `HatchBlockEntity`/`ItemHatch`/`FluidHatch` | `appendItemInputs`/`appendItemOutputs`/`appendFluidInputs`/`appendFluidOutputs` put the hatch's own storage into the multiblock's aggregated inventory |
| `MIParts.COIL` (`asColumnBlock`) and `MACHINE_CASING_SPECIAL` | the coils are column blocks, destroy time 5.0; `bronze_plated_bricks` is a casing block, the same |

### What was built

| piece | where |
|---|---|
| `HatchKind` (4 kinds), `HatchKind::from_block`/`code`/`from_code`, `is_hatch` | `src/runtime.rs` |
| `ShellMember.hatches: &'static [HatchKind]` — upstream's `HatchFlags` per position — and `ShellMember::brick`/`hatchable` | `src/runtime.rs` |
| `match_shell(shell, origin, members)`: a member holds its block **or** an allowed hatch, and the match records each hatch's `HatchKind` (the per-position `Option<HatchKind>`) | `src/runtime.rs` |
| `pyrolyse_shape_fixture`: the add-on's 3×3×4 shell (17 bronze-plated bricks, 16 coil positions, two roof corners hatchable), a matcher fixture only | `src/runtime.rs` |
| `merge_count`: the pump's pure arithmetic (whole stack into empty, free room into same item, nothing into another item) | `src/runtime.rs` |
| `COKE_RECIPE_KIND` + `COKE_RECIPE_FILES` (`include_str!` of the shipped data) | `src/runtime.rs` |
| four hatch block entity types, one-slot/tank declarations, `HatchPart` (materialises storage once) | `src/lib.rs` |
| the shell match saves `hatchKinds` (IntArray, `-1` = no hatch) beside `formed`/`shellMissing` | `src/lib.rs` |
| `pump_hatches`/`pump_item`: every formed controller's item input/output hatches move one stack a tick, in a `transaction`; a loaded controller rejoins the list through `block_entity_on_load` | `src/lib.rs` |
| `register_recipe_type("modern_industrialization:coke_oven")` + `register_raw_recipe_serializer(…)`, the two recipe files under `data/…/recipe/coke_oven/` | `src/lib.rs`, `data/` |
| `/modern_industrialization recipes` (reads `Host::recipes_of_type`) and `shape <pos>` (matches the 3×3×4 fixture), both read-only harness additions | `src/lib.rs` |
| the 7 blocks, their blockstates/models/items/textures/loot/lang/tags/creative tab | `assets/`, `data/` |

**Hooks:** the slice adds **11 API items** (352 vs 342 at `check`): `block_entity_on_load` (v1) joined
the ten already used. The rest is data/declarations, not new hooks.

### The red proof (verbatim)

`sdk-test-prelog.log` — the 9 new runtime tests existed and nothing implemented the new shell API;
the crate did not compile, which is the TDD red for the family:

```
error[E0053]: method `block_at` has an incompatible type for trait
    --> src/lib.rs:719:42
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
    --> src/lib.rs:227:27
error: could not compile `modern_industrialization` (lib) due to 2 previous errors
```

The first run of the new tests then failed on `the_three_by_three_by_four_add_on_shell_matches`
(`assertion failed: !matched.formed` at an offset the fixture made a brick, not a coil); choosing the
actual first coil offset fixed the test, and the test now pins the add-on's 17+16 counts.

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test.log` | **50 passed**, 0 failed (41 + 9 new) |
| lints | `sdk-clippy-slice3.log` | exit 0, **0 warnings** |
| format | `cargo fmt --check` | clean |
| build 1 + 2 | `sdk-build.log`, `sdk-build-2.log` | **byte-identical**, `d2d388ce…` |
| package | — | **103,597 B**, SHA-256 `d2d388ce1932fbd94afeb75c2d804951692f992d0786c0596e41fddf22276ae7`, **129 entries**, no packed `Cargo.lock` |
| check | `sdk-check.log` | exit 0, `modern_industrialization 0.2.2 (native-mod, format native-1/0a875da…/e59da909…, for 26.3)` |
| fits (the pin) | `sdk-fits.log` | `0a875da  made for`, exit 0 |
| fits (another build) | `sdk-fits-next.log` | `0b14f8a  fits`, exit 0 |
| gate | `verify-sdk-package.py` | **1/1** |
| in game | `evidence/modern_industrialization-e2e/e2e-launcher.log` | **PASS** + `EXIT:0` |
| control | `e2e-launcher-control.log` | **FAIL** + `EXIT:1` (`expected …electric_macerator at 0,100,0, got 'minecraft:air'`) |
| fail-capability | `e2e-launcher-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the unformed oven ran nothing and burned nothing, as it should`) |
| log gate | `check-e2e-logs.py modern_industrialization-e2e --strict` | logs=5 ok=5 |

The launcher rebuilt the game for this version (`native-0a875da-7f4050165798`); all three legs ran
against that export.

### The in-game leg (quoted from `e2e-launcher.log`)

Controller at `8,101,0`; item input hatch at `7,100,0`, item output hatch at `9,102,2`, fluid input
hatch at `8,100,0`; the matcher's 3×3×4 fixture at `20,101,0`.

```
== C: a 3x3x3 shell of 22 bricks and three bronze hatches forms it ==
  shell(8,101,0) = 22 bricks + 3 hatches
  oven(8,101,0): modern_industrialization:coke_oven at 8,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3, active none, t=2272
  hatch slots(7,100,0) = 1
  hatch slots(9,102,2) = 1
  hatch slots(8,100,0) = 0
== D: one coal in the ITEM INPUT HATCH becomes one coke in the ITEM OUTPUT HATCH ==
  running: modern_industrialization:coke_oven at 8,101,0: 19320/32000 FE (1932 EU), progress 56/1000, 20 FE/t, formed true, missing 0, hatches 3, active modern_industrialization:coke_oven_coal_to_coke, t=2326
  has(7,100,0) minecraft:coal x0: ok
  modern_industrialization:coke_oven at 8,101,0: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3, active none, t=2962
  has(9,102,2) modern_industrialization:coke x1: ok
  has(8,101,0) modern_industrialization:coke x0: ok
== D2: the jar's second coke oven recipe (coal dust), through the hatch ==
  has(9,102,2) modern_industrialization:coke_dust x1: ok
== E: breaking one brick unforms the oven and freezes the run ==
  oven(8,101,0): … formed false, missing 1, hatches 3, active modern_industrialization:coke_oven_coal_to_coke, t=3796
  after 120 unformed ticks: … 18280/32000 FE, progress 143/1000, formed false, missing 1, hatches 3 …
  a coil in the gap does not re-form it (the shell is block-specific)
  a brick put back re-forms it and the paused run finishes
  resumed: … 8000/32000 FE (800 EU), progress 0/1000, formed true, missing 0, hatches 3 …
  has(9,102,2) modern_industrialization:coke x1: ok
== F: a hatch in a middle-ring position (HatchFlags.NO_HATCH) does not form it ==
  oven(8,101,0): … formed false, missing 1 …
== G: /modern_industrialization recipes reads the coke oven kind back ==
  modern_industrialization:coke_oven/coke [modern_industrialization:coke_oven] {"duration":600,"eu":2,…,"item_inputs":{"amount":1,"item":"minecraft:coal"},"item_outputs":{"amount":1,"item":"modern_industrialization:coke"},"type":"modern_industrialization:coke_oven"}
== H: the add-on companions and the 3x3x4 matcher check ==
  block(20,100,6) = modern_industrialization:bronze_plated_bricks
  block(20,100,7) = modern_industrialization:cupronickel_coil
  block(20,100,8) = modern_industrialization:kanthal_coil
  shape fixture(20,101,0) = 33 members
  shape(20,101,0): pyrolyse shape at 20,101,0: formed true, missing 0, hatches 2 (33 members), t=4747
  shape(20,101,0): pyrolyse shape at 20,101,0: formed false, missing 1, hatches 2 (33 members), t=4763
  shape(20,101,0): pyrolyse shape at 20,101,0: formed false, missing 1, hatches 2 (33 members), t=4779
  shape(20,101,0): pyrolyse shape at 20,101,0: formed true, missing 0, hatches 2 (33 members), t=4795
PASS: …
EXIT:0
```

What the numbers prove: the shell accepts a hatch exactly where the jar's `HatchFlags` do (22 bricks +
3 hatches forms; the same hatch in the middle ring is `missing 1`); an item hatch exposes one slot
and a fluid hatch none; **the controller's run is fed through the input hatch and its product leaves
by the output hatch** (the coal is gone from the hatch and the controller's own output is empty when
the coke sits in the output hatch — a missing pump cannot produce that); both jar recipes cost exactly
12,000 FE through hatches; a player break still freezes the run at 143‰ for 120 ticks; the 3×3×4
fixture matches with 17 bronze bricks and 16 coil positions and two hatches, and unforms on one broken
coil or a brick where a coil belongs; `/modern_industrialization recipes` shows the 2 recipes the
add-on reads by type, with `duration: 600` and the item ids in the files.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the four bronze hatches as shell members | **tested** — C (22 bricks + 3 hatches: `formed true, missing 0, hatches 3`), F (a hatch in the middle ring: `formed false, missing 1`), the unit tests for the allowed kinds and the brick-only ring |
| hatch storage | **tested** — C: item hatches expose 1 slot, the fluid hatch 0 (`ctl container`), the controller keeps its 2 internal slots |
| the controller ↔ item hatch pump (in and out) | **tested** — D/D2: the coal/coal dust enters through the input hatch (`has … x0` after the pump), the coke/coke dust leaves into the output hatch while the controller's own output is empty |
| the fluid hatch's 4,000 mB tank | **not ported (contents)** — the block forms the shell and is read back, but the harness has no fluid command and a mod fluid cannot live in a BE tank via `fluid_insert` (`enderstorage`'s measured gap); the tank is declared, the coke recipes take no fluid input, and the creosote output stays dropped (`notes.md` 6c) |
| the energy hatch family | **not ported** — a different, tiered family (`lv/mv/hv/ev/superconductor`); the add-on's fifth hatch kind; a later slice |
| the multiblock companions `bronze_plated_bricks`, `cupronickel_coil`, `kanthal_coil` | **tested** — H: placed and read back; the coils are also the 16-member half of the 3×3×4 fixture; all self-drop and are in the tags/creative tab |
| the coke oven recipe kind another mod reads | **tested** — G: `recipes_of_type("modern_industrialization:coke_oven")` answers 2 recipes with their ids and file JSON; the unit test pins the shipped files to `COKE_RECIPES` |
| the 3×3×4 shell matcher (the add-on's shape) | **tested** — H: formed true/missing 0/hatches 2, one coil broken missing 1, a brick where a coil belongs still missing 1; the unit test also pins 17 bricks + 16 coil positions |
| the coke oven itself and the macerator (regression) | **tested** — C–F and the unchanged macerator legs |

### Deviations this slice introduces

1. **The controller keeps its two item slots** as the run buffer, and the pump feeds/drains them. Upstream's
   controller has no inventory: the hatches are the inventory. Keeping the slots means a player or a
   hopper can still feed the controller directly (the slice-2 deviation); the hatch path is the one the
   e2e proves, and `notes.md` records the extra route.
2. **Steam is still modelled as FE**, as slice 2; the fluid hatches hold a declared tank but the machine
   takes no fluid, because neither jar recipe has a fluid input.
3. **The creosote fluid output is still dropped** (500 mB at 50%) — the fluid-tank gap (6c), not a choice.
4. **The hatches do not auto-insert/auto-extract** (`tickTransfer`): a hopper or pipe uses the container
   capability, which is the visible behaviour; the GUI's auto-extract toggle is part of the unported GUI.
5. **The hatches' models** are port-authored plain models (bronze casing + the jar's side/output
   overlays) because the jar's `modern_industrialization:machine` model loader is a client mod feature;
   the textures are the jar's.
6. **`shape` is a harness command**, not a game object: it matches the add-on's 3×3×4 template without a
   pyrolyse-oven controller (which the add-on owns and this port must not build). It is the parent's
   matcher proof at 3×3×4, and it is recorded as an addition like `energy`/`efficiency`.
7. **The machine's table is still `COKE_RECIPES`** (a constant): the *kind* is data and another mod reads
   it, but the oven itself does not re-read the files at runtime. The unit test
   `the_shipped_coke_recipe_data_is_the_kind_another_mod_reads` pins the two together, so they cannot
   drift; a future slice can make the tick read the data through the same `recipes_of_type` call.
8. **An oven saved by 0.2.1 has no `hatchKinds`**, so its hatches start pumping on the first shell
   change (or after re-placing the controller), not immediately on load. Nothing is lost: the saved
   run, buffer and `formed` are read as before; only the new layout is missing until a rematch.

### Pin findings for the next slice

- **Another mod can read a machine recipe kind at this pin.** `Registrar::register_recipe_type(id)` +
  `register_raw_recipe_serializer(serializer, id)` (or `register_read_only_recipe_serializer` for an
  independently declared type), then `Host::recipes_of_type(id) -> Arc<[Recipe]>` gives each recipe's
  `id`, `kind` and the file's `serde_json::Value` (its `Display` is compact JSON). The recipe files
  load from the package's own `data/<ns>/recipe/` even though the package is native. This closes the
  "no mod-readable machine recipe kind" half of slice 1's gap 3; the machine-side table is still code.
- **`item_slot` / `set_item_slot` work across block entities** inside
  `ServerHost::transaction_open()` … `transaction_close(&seal, true)`: a controller can read and write a
  hatch's slot in the same tick. `set_item_slot` is silent, so `set_changed` is what dirties the chunk;
  `item_slot` returns `Ok(None)` for an empty slot and `Err(Stale)` for a removed/reloaded entity.
- **`block_entity_on_load` (v1)** gives `HostSide` + `BlockEntityOnLoadEvent { id, entity }`, so a
  controller can rejoin a session list after a world reload; without it the pump would only start on
  the next shell change. `entity.level(host)` + `level.dimension().id(host)` give the key.
- **A length-less `level_tick_post` stays the right place for per-tick world work**: the block-entity
  tick still has no level (slice 1's gap 2), so the pump and the shape write both live in
  `level_tick_post`; the Part's tick only reads the saved layout.
- **The harness cannot fill a fluid tank** (`ctl` has no fluid command), and `enderstorage`'s gap stands:
  a mod fluid's amount in a BE tank is not written by `fluid_insert`. The fluid hatch's contents are
  therefore unasserted, and the creosote output waits for the tank slice.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 4 — the energy hatch family (2026-11-21)

**Pin** `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.3**.

**The gap it closes.** `notes.md` 6a's remaining line — *"What is left for
`industrialization_overdrive`: the **energy hatch family** (`lv_energy_input_hatch` etc.) — its fifth
hatch kind"* — which is also the add-on's own parent-surface row (`hatches (HatchTypes /
HatchBlockEntity) in the parent`, `ports/_shared/evidence/industrialization_overdrive/
parent-surface-matrix.log`). Class `content`, tier `deep`; shape `machines` (a block per hatch, its
own FE buffer, the controller's aggregation), which is what `horizon/docs/modpacks.md` asks of a
multiblock's inventory.

### The numbers, read from tag 2.5.12 (`a02b76f4`)

| Where | What it says |
|---|---|
| `MultiblockHatches.registerEnergyHatches(CableTier)` | one input and one output hatch per tier: `lv`, `mv`, `hv`, `ev`, `superconductor` → `<tier>_energy_{input,output}_hatch`, **ten blocks** |
| `EnergyHatch`'s constructor | `new EnergyComponent(this, 30 * 20 * tier.getEu())` — the buffer is **600 × tier EU**, and `insertable`/`extractable` accept only that tier's own cable |
| `CableTier` | `eu` = 32 (LV), 128 (MV), 1,024 (HV), 8,192 (EV), 128,000,000 (superconductor) |
| `EnergyHatch.appendEnergyInputs/Outputs` | an input hatch hands its `EnergyComponent` to the multiblock; `AbstractElectricCraftingMultiblockBlockEntity.consumeEu` drains those components in order — the aggregation |
| `MultiblockMachines.cokeOven` | its `HatchFlags` name `ITEM_INPUT`, `ITEM_OUTPUT`, `FLUID_INPUT`, `FLUID_OUTPUT` — **no** `ENERGY_INPUT` (it is a steam machine) |
| the add-on's pyrolyse shell (`FINDINGS.md:52`) | its hatch positions are `…, ENERGY_INPUT` — the surface this slice exists for |
| `HatchRecipesProvider` | each energy hatch's craft recipe is its tier's **cable** + its tier's **machine hull** (shaped), plus assembler/unpacker variants |

At this mod's own 1 EU = 10 FE the five buffers are **192,000 / 768,000 / 6,144,000 / 49,152,000**
FE, and the superconductor tier's 76,800,000,000 EU (768,000,000,000 FE) do not fit the pin's 32-bit
FE buffer (`ModEnergyBuffer::capacity` is an `i32`), so it keeps `i32::MAX` FE (214,748,364 EU, 0.28 %
of upstream's). That is the closest supported API with the difference stated, not a silent fake.

### What was built

| piece | where |
|---|---|
| `HatchTier` (five tiers, `prefix`/`eu`/`capacity_fe`/`from_prefix`) | `src/runtime.rs` |
| `HatchKind::EnergyHatch { tier, input }`, `HatchKind::ENERGY` (10), `every()`, `is_energy`, `capacity_fe`, the block ids and the saved codes 4–13 | `src/runtime.rs` |
| `COKE_OVEN_HATCHES` = the four jar kinds **+** the ten energy ones | `src/runtime.rs` |
| `move_energy_count(from, to, to_capacity, max)` — the pump's pure arithmetic | `src/runtime.rs` |
| ten block entity types + the `EnergyHatchPart`, ten `block_energy` declarations (tier capacity; input = fillable only, output = drainable only) | `src/lib.rs` |
| `pump_energy`: the formed controller's input hatches fill its buffer, its output hatches drain it, through the saved `energy` key, in `level_tick_post` beside the item pump | `src/lib.rs` |
| `/modern_industrialization info` learns an energy hatch (`{energy}/{capacity} FE`) and names the shell's hatch kinds (`hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, …]`); `shape` names its kinds too; `energy` fills a hatch and clamps at its tier | `src/lib.rs` |
| the ten blocks' blockstates/models/items/`horizon` declarations/loot/lang, the jar's `hatch_energy/overlay_side`, `overlays/output_energy` and `quantum_machine_hull` textures, the tags and the creative tab | `assets/`, `data/` (written by `tools/gen_energy_hatches.py`, `--check` green) |

**Hooks:** none added — the family is declarations (block entity types, `block_energy`) plus the
existing `level_tick_post` pump. `cargo horizon-mod check` counts **358 API items** (was 352).

### The red proof (verbatim)

Two reds, in order. First the family's number, with only the expectation changed
(`evidence/modern_industrialization/sdk-test-red-slice4-assert.log`, `cargo test --offline`):

```
---- runtime::tests::the_coke_ovens_hatch_flags_are_upstreams_two_end_layers stdout ----
thread 'runtime::tests::the_coke_ovens_hatch_flags_are_upstreams_two_end_layers' panicked at src/runtime.rs:2498:9:
assertion `left == right` failed
  left: 4
 right: 14
test result: FAILED. 49 passed; 1 failed
```

Then the nine new tests with nothing implemented
(`sdk-test-red-slice4.log`, exit 101, **36 previous errors**), e.g.:

```
error[E0433]: cannot find type `HatchTier` in this scope
error[E0599]: no variant named `EnergyHatch` found for enum `runtime::HatchKind`
error[E0599]: no method named `capacity_fe` found for enum `runtime::HatchKind`
error: could not compile `modern_industrialization` (lib test) due to 36 previous errors
```

One test bug was fixed on the way (the id the test expected was `lv_input_hatch`, the jar's is
`lv_energy_input_hatch` — `left: "modern_industrialization:lv_energy_input_hatch" right:
"modern_industrialization:lv_input_hatch"`).

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test.log` | **59 passed**, 0 failed (50 + 9 new) |
| lints | `sdk-clippy.log` | exit 0, **0 warnings** |
| format | `sdk-fmt.log` | `cargo fmt --check` exit 0 |
| build 1 + 2 | — (`rm -f Cargo.lock` before each) | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check.log` | **139,293 B**, SHA-256 `f665aa0bf7cb298fea4a2a730aaee4ae97837815a68ee2764a0d5264fa2c8691`, **192 entries**, `modern_industrialization 0.2.3 (native-mod, format native-1/0a875da…/e59da909…, for 26.3)` |
| fits (the pin) | `sdk-fits.log` | `0a875da  made for`, exit 0 — sha256 `f665aa0b…` |
| fits (another build) | `sdk-fits-next.log` | `0b14f8a  fits`, exit 0 — sha256 `f665aa0b…` |
| gate | `verify-sdk-package.py` | **1/1** |
| in game | `evidence/modern_industrialization-e2e/e2e-launcher-slice4.log` | **PASS** + `EXIT:0` |
| control | `e2e-launcher-slice4-control.log` | **FAIL** + `EXIT:1` (`expected …electric_macerator at 0,100,0, got 'minecraft:air'`) |
| fail-capability (slice 2's) | `e2e-launcher-slice4-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the unformed oven ran nothing and burned nothing, as it should`) |
| fail-capability (this slice's) | `e2e-launcher-slice4-negative.log` | **FAIL** + `EXIT:1` (`NEGATIVE flipped: the 11,980 FE run made no coke, as it should not`) |
| log gate | `check-e2e-logs.py modern_industrialization-e2e --strict` | logs=10 ok=10, 0 missing-exit, 0 bad-exit |

The launcher rebuilt the game for this version (`Compiling modern_industrialization (1 of 1)`,
`native-0a875da-463a09e88e81`); all four legs ran against that export. The first in-game run failed
in the new leg T on a harness bug (`shape_at` called with one quoted argument, `$2: unbound
variable`) — that run is kept as `e2e-launcher-slice4-red.log` (`FAIL` + `EXIT:1`); the fix is one
word in `tools/e2e.sh` and nothing in `src/`.

### The in-game leg (quoted from `e2e-launcher-slice4.log`)

Legs P–T; the second coke oven's controller at `14,101,0`, its item input hatch at `13,100,0`, its
item output hatch at `15,102,2` and its LV energy input hatch at `15,100,0` (offset `[1,-1,0]`,
the floor).

```
== P: the energy hatch family — five tiers with their own caps ==
  block(0,100,8) = modern_industrialization:lv_energy_input_hatch
  modern_industrialization:lv_energy_input_hatch at 0,100,8: 0/192000 FE (0 EU), t=4832
  set_energy(0,100,8) = 192000 FE
  modern_industrialization:lv_energy_input_hatch at 0,100,8: 192000/192000 FE (19200 EU), t=4845
  block(0,101,8) = modern_industrialization:mv_energy_input_hatch
  modern_industrialization:mv_energy_input_hatch at 0,101,8: 0/768000 FE (0 EU), t=4860
  set_energy(0,101,8) = 768000 FE
  modern_industrialization:mv_energy_input_hatch at 0,101,8: 768000/768000 FE (76800 EU), t=4873
  block(0,102,8) = modern_industrialization:hv_energy_input_hatch
  modern_industrialization:hv_energy_input_hatch at 0,102,8: 0/6144000 FE (0 EU), t=4888
  set_energy(0,102,8) = 6144000 FE
  modern_industrialization:hv_energy_input_hatch at 0,102,8: 6144000/6144000 FE (614400 EU), t=4901
  block(0,103,8) = modern_industrialization:ev_energy_input_hatch
  modern_industrialization:ev_energy_input_hatch at 0,103,8: 0/49152000 FE (0 EU), t=4918
  set_energy(0,103,8) = 49152000 FE
  modern_industrialization:ev_energy_input_hatch at 0,103,8: 49152000/49152000 FE (4915200 EU), t=4931
  block(0,104,8) = modern_industrialization:superconductor_energy_input_hatch
  modern_industrialization:superconductor_energy_input_hatch at 0,104,8: 0/2147483647 FE (0 EU), t=4948
  set_energy(0,104,8) = 2147483647 FE
  modern_industrialization:superconductor_energy_input_hatch at 0,104,8: 2147483647/2147483647 FE (214748364 EU), t=4969
  an output hatch has the same tier cap
  block(4,104,8) = modern_industrialization:lv_energy_output_hatch
  modern_industrialization:lv_energy_output_hatch at 4,104,8: 0/192000 FE (0 EU), t=4991
== P2: an LV energy input hatch holds a shell position, and the readout names it ==
  block(14,101,0) = modern_industrialization:coke_oven
  shell(14,101,0) = 22 bricks + 3 hatches
  oven(14,101,0): modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active none, t=5040
  oven(14 101 0): modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active none, t=5048
  a middle-ring position still refuses one (the jar gives it no hatch flags)
  block(15,101,0) = modern_industrialization:hv_energy_input_hatch
  oven(14,101,0): modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed false, missing 1, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active none, t=5070
  block(15,101,0) = minecraft:bricks
  oven(14,101,0): modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active none, t=5093
== Q: exactly what goes into the hatch arrives in the controller's buffer ==
  set_energy(14,101,0) = 0 FE
  set_energy(15,100,0) = 5000 FE
  oven(14,101,0): modern_industrialization:coke_oven at 14,101,0: 5000/32000 FE (500 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active none, t=5127
  info(14,101,0): modern_industrialization:coke_oven at 14,101,0: 5000/32000 FE (500 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active none, t=5135
  modern_industrialization:lv_energy_input_hatch at 15,100,0: 0/192000 FE (0 EU), t=5143
== R: 12,000 FE from the hatch pays for one coke run; 11,980 FE does not ==
  set_energy(14,101,0) = 0 FE
  set_energy(15,100,0) = 12000 FE
  modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active none, t=5804
  has(15,102,2) modern_industrialization:coke x1: ok
  has(14,101,0) modern_industrialization:coke x0: ok
  modern_industrialization:lv_energy_input_hatch at 15,100,0: 0/192000 FE (0 EU), t=5816
  the last 20 FE are what finish it: an 11,980 FE fill stalls 2 EU short
  block(15,102,2) = modern_industrialization:bronze_item_output_hatch
  oven(14,101,0): modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active none, t=5846
  set_energy(14,101,0) = 0 FE
  set_energy(15,100,0) = 11980 FE
  modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 998/1000, 20 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active modern_industrialization:coke_oven_coal_to_coke, t=6508
  has(15,102,2) modern_industrialization:coke x0: ok
  has(13,100,0) minecraft:coal x0: ok
  20 more FE finish the same run
  set_energy(15,100,0) = 20 FE
  modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_input_hatch, bronze_item_output_hatch], active none, t=6556
  has(15,102,2) modern_industrialization:coke x1: ok
== S: an energy OUTPUT hatch drains the controller's buffer ==
  block(15,100,0) = modern_industrialization:lv_energy_output_hatch
  oven(14,101,0): modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_output_hatch, bronze_item_output_hatch], active none, t=6594
  oven(14 101 0): modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_output_hatch, bronze_item_output_hatch], active none, t=6602
  set_energy(14,101,0) = 1000 FE
  modern_industrialization:lv_energy_output_hatch at 15,100,0: 1000/192000 FE (100 EU), t=6626
  info(14,101,0): modern_industrialization:coke_oven at 14,101,0: 0/32000 FE (0 EU), progress 0/1000, 0 FE/t, formed true, missing 0, hatches 3 [bronze_item_input_hatch, lv_energy_output_hatch, bronze_item_output_hatch], active none, t=6635
== T: the add-on's 3x3x4 shell takes an energy hatch, named by its readout ==
  block(19,104,0) = modern_industrialization:hv_energy_input_hatch
  shape(20 101 0): pyrolyse shape at 20,101,0: formed true, missing 0, hatches 2 [hv_energy_input_hatch, bronze_fluid_input_hatch] (33 members), t=6657
  the control refuses a hatch that holds no buffer
  energy(7,100,0) refused, as it should be
PASS: …
EXIT:0
```

What the numbers prove: each tier's buffer is its own (192,000 / 768,000 / 6,144,000 / 49,152,000 /
`i32::MAX` FE) and an **over-fill clamps** to it; an LV energy hatch holds a floor position
(`formed true, missing 0, hatches 3`, the readout naming it) while the same hatch in the middle ring
is `missing 1`; exactly the **5,000 FE** put into the hatch is what the controller's own buffer then
holds (and the hatch is empty); a **12,000 FE** fill runs a whole 600-tick coke recipe that leaves the
controller, the hatch and the run at 0 with one coke in the output hatch, while **11,980 FE** stalls
the same run at 998‰, 2 EU short, with no coke and the coal already consumed — the **last 20 FE**
finish it; an *output* hatch takes the controller's 1,000 FE into itself; the add-on's 3×3×4 shell
forms with an HV energy hatch in a hatch position and its readout names it; and the control refuses
a bronze hatch, which holds no buffer.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the ten energy hatch blocks (`lv`…`superconductor`, in and out) | **tested** — P: each placed and read back by id, its capacity in `info`; the unit tests pin the ids, the codes 4–13 and the ten-block table |
| each tier's buffer and its clamp | **tested** — P: an over-fill of 2× the cap lands at the cap for LV/MV/HV/EV; the superconductor tier's `i32::MAX` FE is exact (nothing larger fits the control's integer argument) |
| an energy hatch as a shell member | **tested** — P2: `formed true, missing 0, hatches 3` with the LV input hatch named; the middle ring `missing 1`; the unit tests pin `allows` for all ten and the recorded kind |
| the controller aggregating an input hatch's energy | **tested** — Q (exactly 5,000 FE in the buffer, hatch empty), R (12,000 FE pays a whole run) |
| the run drawing its 20 FE/t from the hatch, not from nowhere | **tested** — R's differential: 12,000 FE completes, 11,980 FE stalls at 998‰ with no coke, +20 FE completes; `NEGATIVE=1` inverts the stall and fails |
| an energy output hatch | **tested** — S: the controller's 1,000 FE ends up in the hatch; the declaration is extract-only |
| the add-on's 3×3×4 shell with an energy hatch | **tested** — T: `formed true, hatches 2 [hv_energy_input_hatch, bronze_fluid_input_hatch]` |
| the readouts naming the hatch kinds | **tested** — P2/S name theirs in `info`; T in `shape`; G still reads the recipe kind back |
| the hatches' shrug-off of a non-hatch control | **tested** — T: `/energy` on a bronze item hatch is refused |
| the energy hatches' **craft recipes** (tier cable + tier machine hull) | **not ported** — neither the cables nor the machine hulls are registered in this slice, so the recipe's ingredients do not exist; the blocks are obtainable from the creative tab, as every other block of this port |
| the cable tiers as blocks/items and the cable network | **not ported** — the tier table is carried as the hatch's buffer only; MI's `CableTier` gating (a hatch takes only its own tier's cable) is unenforced, see deviations |
| a fluid hatch with a mod fluid, the creosote output | **not ported** — unchanged from slice 2 (the tank gap, notes 6c) |
| the steel/advanced/turbo/highly-advanced item and fluid hatch tiers | **not ported** — slice 3's bronze four only; the energy family is the tiered family this slice adds |
| the nuclear and large-tank hatches | **not ported** — they belong to the nuclear/reactor chain, not to this slice |

### Deviations this slice introduces

1. **The coke oven's shell accepts an energy hatch, which upstream's does not.** `cokeOvenHatches`
   in the jar names only the four item/fluid kinds: a position taking `ENERGY_INPUT` belongs to an
   *electric* multiblock, and this port has none yet. The energy family's aggregation is proven on
   the one controller the port owns, so a player can build a coke oven with an energy hatch where
   upstream would refuse the shape. Every other behaviour of the hatch is upstream's.
2. **The aggregation is a pump into the controller's buffer**, not upstream's shared
   `EnergyComponent` list: upstream's crafter drains the hatches directly, this port moves the same
   energy into its own buffer once a tick (a hatch → buffer move takes one tick), limited by the
   buffer's 32,000 FE. Energy is conserved either way and the run's cost is unchanged.
3. **A hatch is filled/drained by the harness control too** (`/energy`), and its buffer is clamped to
   its tier's capacity there — a control, not gameplay, as `energy`/`efficiency` always were.
4. **The superconductor tier is clamped to `i32::MAX` FE** (0.28 % of upstream's 76,800,000,000 EU)
   because the pin's `ModEnergyBuffer::capacity` is an `i32`. The tier keeps its own block and its
   own (largest possible) buffer, so a shell and a cable see the same block as upstream's.
5. **No cable-tier gating on insert/extract**: upstream's hatch accepts only its own tier's cable
   (`tier2 == tier`), and this port has no cable tiers, so any energy source may fill an input hatch
   and any drain may empty an output hatch.
6. **No auto-output and no facing** on an energy hatch (upstream's `tickTransfer` pushes an output
   hatch's energy out by its orientation): the port has no orientation state (slice 1's gap), so an
   output hatch's buffer is what a cable or the pump reaches.

### Pin findings for the next slice

- **`merge_data` is the way one block entity writes another's energy.** There is no
  `BlockEntityRef::set_energy`; the `block_energy` capability's store is the int `energy` key, so the
  pump reads both compounds and merges `{"energy": Int}` into each. It works inside
  `transaction_open()`/`transaction_close(&seal, true)` — the commit keeps both writes.
- **`Registrar::block_energy`'s limits are what encode direction**: `max_insert`/`max_extract` plus
  `insert_faces`/`extract_faces` decide whether the world may fill or drain a block, which is
  exactly upstream's `insertable`/`extractable` split with no API gap.
- **A new family can be entirely declarations + one existing hook**: the ten hatches needed no new
  hook (`level_tick_post` pumps, `block_energy` declares), and the API-item count moved 352 → 358.
- **`uses.json` records `method:EnergyHandler::*` and `capability:horizon:energy` for a name-shaped
  harvest** (this source never names `EnergyHandler`): the scan resolves identifiers, so a `capacity`
  or `insert` in the source can appear as the SDK's method. Harmless here — `fits --build 0b14f8a`
  is green — but a renamed local type is still the first thing to check when `fits` goes red.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 5 — the steam pair: bronze macerator and bronze furnace (2026-12-10)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (the 2026-12-09 campaign pin; the manifest was
re-cut from the retired `0a875da` to `11cd443` and bumped 0.2.3 → **0.2.4** for this slice).
Package version **0.2.4**.

**The gap it closes.** `## Next slices` item 1: *"a steam input slot and the
`SteamCraftingMachineBlockEntity` numbers, so the bronze age plays before electricity."*
Class `content`, tier `deep`; shape `machines` (a block entity, its steam slot, its container,
its recipe tick), which is what `horizon/docs/modpacks.md` asks of a single-block machine.

### The numbers, read from tag 2.5.12 (`a02b76f4`) and the jar

| Where | What it says |
|---|---|
| `MachineTier.BRONZE("bronze", true, 2, 2)` | `baseEu = maxEu = 2`: the steam tier's rate is fixed at 2 EU/t, with no overclock headroom |
| `SteamCraftingMachineBlockEntity` | `getBaseRecipeEu`/`getMaxRecipeEu` answer `tier.getBaseEu()`/`getMaxEu()` through the overclock component; `consumeEu` is `SteamHelper.consumeSteamEu(getInventory().getFluidStacks(), …)` |
| `SteamHelper.consumeSteamEu` | sums the steam stacks, takes `min(maxEu, amount)` mB: **1 mB of steam is 1 EU** |
| `SingleBlockCraftingMachines.registerMachineTiers` (bronze tier, `steamBuckets = 2`) | the steam slot is a locked fluid input of `1000L * 2` mB of steam; Macerator is 1 item in / 4 out, Furnace is 1 in / 1 out, both 0 recipe fluid slots |
| `MIMachineRecipeTypes.FURNACE` + `FurnaceMachineRecipeType` + `RecipeConversions.ofSmelting` | the furnace's list is its own machine recipes (none in the jar) plus **every vanilla smelting recipe** converted at `eu = 2`, `duration` = the smelting cooking time, one in and the smelting result out |
| `CrafterComponent` (the shared tick) | a recipe with `eu > getMaxRecipeEu()` never starts, so at the bronze tier only eu ≤ 2 rows run — all 33 carried macerator rows (eu 2), not the jar's four eu-8 macerator rows |

### What was built

| piece | where |
|---|---|
| `SteamMachine` (steam store, run, `steam_mb`), `SteamSaved`/`SteamStatus`, `STEAM_EU` = 2, `STEAM_CAPACITY_MB` = 2,000, `STEAM_CAPACITY_FE` = 20,000, `is_bronze_macerator`/`is_bronze_furnace` | `src/runtime.rs` |
| `FURNACE_RECIPES` (67 rows) generated by `tools/carry_furnace_recipes.py` from the prepared 26.3 smelting recipes — every row with a plain item ingredient, at eu 2 / 200 ticks; `--check` green | `src/furnace_recipes.rs` (included), generator in `tools/` |
| two block entity types + `SteamPart` (one tick over the machine's own table), five slots for the macerator and two for the furnace, the insert-only steam buffer at 20,000 FE | `src/lib.rs` (`register`, `SteamPart`) |
| `/modern_industrialization info` learns both (`{energy}/{cap} FE ({eu} EU, {steam}/2000 mB steam)`); `energy` fills either steam slot and clamps; `efficiency` refuses both | `src/lib.rs` (`report`, `set`) |
| the two blocks: blockstates, models (bronze casing + the jar's front/top overlays), items, declarations, loot, lang, tags, creative tab, the jar's furnace overlay texture | `assets/`, `data/` (written by `tools/gen_steam_pair.py`, `--check` green) |

**Hooks:** none added — the pair is declarations (block entity types, containers, `block_energy`)
plus the existing Part tick, as slice 4's hatches were. `cargo horizon-mod check` counts the same
**358 API items** and reports `Made for 11cd443`.

### The red proof (verbatim, `evidence/modern_industrialization/repin-11cd443/sdk-test-red-steam.log`)

The nine new runtime tests with nothing implemented (`cargo test --offline`, exit **101**:
`error: could not compile … due to 43 previous errors`, e.g. `cannot find value
'STEAM_CAPACITY_FE'`, `cannot find type 'SteamMachine'`, `cannot find value 'FURNACE_RECIPES'`).

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test.log` | **68 passed**, 0 failed (59 + 9 new) |
| lints | `sdk-clippy.log`, `sdk-fmtclippy.log` | exit 0, **0 warnings**; `cargo fmt --check` clean |
| check (source) | `sdk-check-src.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build.log`, `sdk-build-2.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check.log` | **150,067 B**, SHA-256 `d9d84f45c80881e61e2244e70ad2721776cf2d7dbe7a2694bba8c5bbc39f6e50`, **206 entries**, `0.2.4 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-check.log` | `11cd443  made for`, exit 0 |
| in game | `e2e-steam-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-903207687369`, `Compiling modern_industrialization (1 of 1)`) |
| fail-capability | `e2e-steam-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the steam-less bronze macerator made nothing, as it should`) |
| red harness runs | `e2e-steam-default-red.log`, `e2e-steam-default-red2.log` | **FAIL** + `EXIT:1` each — the second smelt blocked by the stone in the one output slot, then by `setblock` keeping the old block entity; both harness faults, fixed in `tools/e2e.sh` only |

### The in-game leg (quoted from `e2e-steam-default.log`, legs U–V2)

```
== U: control — a bronze macerator with no steam runs nothing ==
  block(-4,100,-4) = modern_industrialization:bronze_macerator
  slots(-4,100,-4) = 5
  modern_industrialization:bronze_macerator at -4,100,-4: 0/20000 FE (0 EU, 0/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=6844
  has(-4,100,-4) minecraft:stone x1: ok
  has(-4,100,-4) minecraft:cobblestone x0: ok
== U2: the bronze macerator on steam — one stone to one cobblestone for exactly 200 mB ==
  block(-4,100,0) = modern_industrialization:bronze_macerator
  slots(-4,100,0) = 5
  modern_industrialization:bronze_macerator at -4,100,0: 0/20000 FE (0 EU, 0/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=6862
  set_energy(-4,100,0) = 20000 FE
  steam clamped: modern_industrialization:bronze_macerator at -4,100,0: 20000/20000 FE (2000 EU, 2000/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=6883
  running: modern_industrialization:bronze_macerator at -4,100,0: 19840/20000 FE (1984 EU, 1984/2000 mB steam), progress 80/1000, 20 FE/t, active modern_industrialization:stone_to_cobblestone, t=6898
  modern_industrialization:bronze_macerator at -4,100,0: 18000/20000 FE (1800 EU, 1800/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=7027
  has(-4,100,0) minecraft:cobblestone x1: ok
== V: the bronze furnace on steam — two smelting rows, 400 mB each ==
  block(-4,100,4) = modern_industrialization:bronze_furnace
  slots(-4,100,4) = 2
  modern_industrialization:bronze_furnace at -4,100,4: 16000/20000 FE (1600 EU, 1600/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=7284
  has(-4,100,4) minecraft:stone x1: ok
  block(-4,100,-8) = modern_industrialization:bronze_furnace
  modern_industrialization:bronze_furnace at -4,100,-8: 16000/20000 FE (1600 EU, 1600/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=7535
  has(-4,100,-8) minecraft:iron_ingot x1: ok
== V2: control — steam in the furnace, no input, nothing happens ==
  info(4,100,-4): modern_industrialization:bronze_furnace at 4,100,-4: 5000/20000 FE (500 EU, 500/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=7603
PASS: …
EXIT:0
```

What the numbers prove: a steam-less bronze macerator keeps its stone for 120 ticks (past the
100-tick recipe); an over-fill of 99,999 lands at exactly **20,000 FE = 2,000 mB**; the stone run
reports **20 FE/t** (2 EU/t) mid-run and finishes one cobblestone for exactly **200 mB** (18,000 FE
and 1,800 mB left); the furnace smelts cobblestone→stone and raw iron→iron ingot for exactly
**400 mB** each (16,000 FE left of 20,000); a fed furnace with no input burns nothing. The scene is
headless (`--headless`, no screenshot oracle in this port's harness), so no visual claim is made.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the bronze macerator block, its five slots and its steam slot | **tested** — U/U2: placed and read back, `slots = 5`, the clamp at 2,000 mB, the readout's FE/EU/mB |
| the bronze macerator's steam run (the jar's stone row, eu 2 × 100 ticks) | **tested** — U2: exactly 200 mB, one cobblestone, the stone consumed; the unit tests pin the 100-tick finish and the no-steam / no-input controls |
| the bronze furnace block, its two slots and its steam slot | **tested** — V/V2: `slots = 2`, both smelts, the fed-but-empty control |
| the furnace's smelting rows | **tested (2 of 67 in game)** — V crafts cobblestone→stone and raw iron→iron ingot at exactly 400 mB each; the other 65 rows are the same shape (eu 2, 200 ticks, one in, one out) and are unit-pinned by `every_furnace_recipe_is_a_vanilla_smelting_row_at_the_bronze_rate`, as the macerator's 33 rows are |
| the tag-ingredient smelting rows (6: charcoal, glass, leaf litter, the three nugget-from-tools rows) | **not ported** — `SteamMachine` matches exact item ids; the tags' members are a later slice |
| the jar's own MI-item smelting recipes | **not ported** — their inputs/outputs are MI items this port does not register |
| the gunpowder overclock catalyst (×2 for 2,400 ticks, `OverclockComponent.getDefaultCatalysts`) | **not ported** — it is a use-item interaction on the machine; the bronze rate without it is what is proved |
| the steel steam tier | **not ported** — a later slice on the same `SteamMachine` (4 EU/t, 4,000 mB) |
| the GUI, the `active` model state, orientation, side configuration | **not ported** — as every slice before (no menu, plain models, fixed facing) |

### Deviations this slice introduces

1. **Steam is modelled as FE**, as slice 2: the locked 2,000 mB steam slot is the insert-only
   20,000 FE buffer (1 mB = 1 EU = 10 FE), because the pin keeps no mod fluid in a block-entity
   tank (gap 6c). The readout prints both units, so the steam arithmetic is auditable in game.
2. **No gunpowder catalyst.** Upstream's steam overclock is gunpowder fed to the machine (×2 the
   tier rate for 120 s); this port has no use-item path into the Part, so the rate is always the
   tier's 2 EU/t. A player notices only that gunpowder does nothing.
3. **The furnace's recipe ids** are this port's `modern_industrialization:furnace_<smelting file>`
   rather than upstream's `RecipeConversions` id (`<ns>:/<path>_exported_mi_furnace`): the saved
   `activeRecipe` string is ours either way, and nothing else reads it.
4. **The steel tier is not built**: `bronze_*` only, as the slice's gap line names.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port


## Slice 6 — the material chains: crushed dusts and the iron dust row (2026-12-10)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.5**.

**The gap it closes.** `## Next slices` item 2: *"register the dust→ingot and
ore→crushed chains (`c:ores/*`, `c:dusts/*`) with the MI items they need, which
grows the macerator's table back toward the jar's 324 and makes the dusts
useful."* Class `content`, tier `deep`; shape `machines` (content registrations
plus generated table rows), as `horizon/docs/modpacks.md` asks.

### The jar inventory, and one correction to the brief

Read from `Modern-Industrialization-2.5.12.jar` (9256 entries) directly:

| family | jar | this port before slice 6 |
|---|---|---|
| crushed items | 12 `<mat>_crushed_dust` items (`assets/.../models/item/*_crushed_dust.json`): bauxite, chromium, coal, diamond, emerald, lapis, lignite_coal, manganese, monazite, quartz, redstone, salt | none registered |
| dusts | `modern_industrialization:<mat>_dust` per material; `data/c/tags/item/dusts/iron.json` names `iron_dust` alone | 9 dusts already registered (brick, coal, copper, diamond, emerald, gold, iron, lapis, quartz) plus coke/coke dust |
| ingots | MI ingot items for its own materials, but iron/copper/gold smelt to the **vanilla** ingots (`materials/{iron,copper,gold}/smelting/dust_to_ingot_smelting.json`: MI dust in, `minecraft:<mat>_ingot` out) | no MI iron ingot (correctly — the jar has none) |

**Correction (artefact wins over the brief).** The slice-5 next-slice proposal
named a `modern_industrialization:crushed_iron_ore` item and an MI `iron_ingot`.
The jar has neither: zero `crushed_iron`/`iron_crushed` entries, no such lang
key, and no iron crushed-dust model. Iron's chain in the jar is
ore → **raw iron** (`materials/iron/macerator/ore_to_raw.json`, eu 2 × 200,
already carried) → **iron dust** (`materials/iron/macerator/raw_metal.json`,
eu 2 × 100, one dust certain and a second at 50%, already carried) → **vanilla
iron ingot** (`materials/iron/smelting/dust_to_ingot_smelting.json`, 200 ticks,
the row this slice adds). No item was invented for iron; the crushed chain the
jar does register is what slice 6 registers.

### What was built

| piece | where |
|---|---|
| six crushed-dust items — `coal`, `diamond`, `emerald`, `lapis`, `quartz`, `redstone` `_crushed_dust` (the jar's twelve whose dust output this port registers or is vanilla) | `assets/`, `data/` (written by `tools/gen_materials.py`, `--check` green; textures are the jar's, MIT) |
| 16 new macerator rows (33 → **49**): ore → crushed for coal/diamond/emerald (×3, eu 2, 100/800/800 ticks), lapis (×16, 100) and redstone (×6, 100) — the lapis/redstone amounts mirror the vanilla ore drops — each ore tag resolved to its two vanilla ore items; crushed → dust for all six (1 certain + 1 at 50%, eu 2, 50 ticks except diamond/emerald at 400) | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`/`TAG_ITEMS`) |
| 3 new bronze-furnace rows (67 → **70**): the jar's `materials/{iron,copper,gold}/smelting/dust_to_ingot_smelting.json` at eu 2 × 200 ticks = **400 mB** each | `src/furnace_recipes.rs`, generated by `tools/carry_furnace_recipes.py` (extended with the jar rows) |

**Counted honestly against the 324:** the jar holds 300 macerator-recipe JSON
files on disk (the 324 in earlier notes counts the generated set); this port
carries 49 macerator rows, so **275 rows remain by the notes' denominator**,
nearly all gated on MI material items this port does not register (its own
ingots, plates, gears, the non-vanilla ores and their dusts).

**Hooks:** none added — registrations plus generated rows, as slice 5;
`cargo horizon-mod check` still counts **358 API items**, `Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-materials.log`)

The three new tests with nothing implemented (`cargo test --offline`, exit
**101**: 69 passed, 2 failed — the raw-iron test already passes on the carried
row, which is the point: that row existed but was never pinned or proven):

```
---- runtime::tests::a_bronze_furnace_makes_an_iron_ingot_from_iron_dust_for_four_hundred_mb stdout ----
the jar's dust smelting row is carried
---- runtime::tests::the_crushed_dust_rows_are_the_jars_rows stdout ----
modern_industrialization:coal_ore_to_coal_crushed_dust is carried
test result: FAILED. 69 passed; 2 failed; 0 ignored
```

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test.log` | **71 passed**, 0 failed (68 + 3 new) |
| lints | `sdk-clippy.log`, `sdk-fmt.log` | exit 0, 0 warnings; `cargo fmt --check` clean |
| check (source) | `sdk-check-src.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build.log`, `sdk-build-2.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check.log` | **161,819 B**, SHA-256 `ef75ac91a2626c18e7c37edae2806bec673a7940cc8138715237d662809228df`, **230 entries**, `0.2.5 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-check.log` | `11cd443  made for`, exit 0 |
| in game | `e2e-material-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-a84fd659cd2d`, `Compiling modern_industrialization (1 of 1)`) |
| fail-capability | `e2e-material-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the macerator made its iron dust for exactly 2000 FE, as it should`) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` (this
port's `AGENTS.md`: the SDK path needs the local `.horizon/sdk`, the wasm target
and the SDK toolchain the second box lacks — the scoped exception the brief
allows, applied to every step as slice 5 did) and
`HORIZON_SDK_BASE=…/sdk/11cd443/channel` for check/fits/build.
`CARGO_INCREMENTAL=0`, no `--target-dir`, `rm -f Cargo.lock` before each build.
The first launcher build attempts were refused by the launcher's own build lock
(another agent's native build, exit 10); the retry built cleanly.

### The in-game leg (quoted from `e2e-material-default.log`, legs W–X)

```
== W: the jar's iron chain — raw iron to iron dust for exactly 2000 FE ==
  block(12,100,-4) = modern_industrialization:electric_macerator
  set_energy(12,100,-4) = 10000 FE
  modern_industrialization:electric_macerator at 12,100,-4: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=7605
  iron_dust count = 2
  has(12,100,-4) minecraft:raw_iron x0: ok
== W2: a crushed dust the jar registers — coal crushed to coal dust for exactly 1000 FE ==
  give(coal_crushed_dust) = {"given":1,"ok":true}
  modern_industrialization:electric_macerator at 12,100,4: 9000/32000 FE (900 EU), progress 0/1000, 0 FE/t, efficiency 0/144, active none, t=7671
  coal_dust count = 1
  has(12,100,4) modern_industrialization:coal_crushed_dust x0: ok
== X: the bronze furnace smelts iron dust to an iron ingot for exactly 400 mB ==
  block(16,100,-4) = modern_industrialization:bronze_furnace
  set_energy(16,100,-4) = 20000 FE
  modern_industrialization:bronze_furnace at 16,100,-4: 16000/20000 FE (1600 EU, 1600/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=7917
  has(16,100,-4) minecraft:iron_ingot x1: ok
  has(16,100,-4) modern_industrialization:iron_dust x0: ok
```

What the numbers prove: the raw-iron run costs **exactly 2,000 FE** (200 EU,
eu 2 × 100 ticks) and yields at least the certain iron dust (2 this run — the
50% second roll hit; the assertion is ≥1 because the jar's row is
probabilistic, and the FE is exact either way); a **freshly registered**
crushed dust (`ctl give` accepts `coal_crushed_dust`, which no earlier package
knew) runs to coal dust for exactly **1,000 FE** (100 EU); and the iron dust
smelts in the bronze furnace to one `minecraft:iron_ingot` for exactly
**400 mB** (16,000 FE left of 20,000). Slices 1–5 legs run in the same pass
(PASS). The scene is headless; no visual claim is made.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the six crushed-dust items | **tested** — W2 gives and runs `coal_crushed_dust`; all six are registered with item model/texture/lang/creative-tab entries and unit-pinned as row inputs/outputs |
| macerator ore → crushed rows (10 variants) | **unit-pinned** — `the_crushed_dust_rows_are_the_jars_rows` pins eu, duration, amounts (3/3/3/16/6) and both ore variants per tag; not each crafted in game (same shape, one row per material proven by W2's pair) |
| macerator crushed → dust rows (6) | **tested (1 of 6 in game)** — W2: coal crushed → ≥1 coal dust for exactly 1,000 FE; the other five are the same shape (1 certain + 50%) and unit-pinned |
| the iron chain ore → raw → dust → ingot | **tested** — W (raw → dust, exactly 2,000 FE) and X (dust → ingot, exactly 400 mB); ore → raw is slice 1's leg I |
| the jar's copper/gold dust smelting rows | **unit-pinned** — carried in the furnace table at eu 2 × 200 like iron's; iron's is the one crafted in game (X) |
| the other six crushed dusts (bauxite, chromium, lignite_coal, manganese, monazite, salt) and their dusts | **not ported** — neither the crushed items nor their dusts were registered before this slice; registering them (and the MI ores their ore-rows read) is the next material slice |
| quartz ore → crushed | **not ported** — the jar's `c:ores/quartz` tag names only the mod's own quartz ore blocks, which this port does not register; the crushed → dust row is carried |
| the remaining ~275 macerator rows | **not ported** — they need MI ingots/plates/gears/rods/wires and the non-vanilla ores |
| steam pair, macerator, coke oven, hatches (regression) | **tested** — the full default leg PASSes in the same run |

### Deviations this slice introduces

1. **No crushed-iron item and no MI iron ingot** — the brief's premise, corrected
   against the jar (above). The proven chain is the jar's: raw iron → iron dust
   → `minecraft:iron_ingot`. A player notices nothing; the ids are upstream's.
2. **Quartz's ore row is skipped** (its tag's members are unregistered MI ore
   blocks); quartz crushed dust is obtainable from the creative tab like every
   other item here.
3. **Probabilistic outputs are asserted as floors.** The jar's raw-metal and
   crushed rows give a second dust at 50%; the in-game assertions require at
   least the certain output and the exact FE, which are the deterministic
   halves. The 50% roll itself is unit-tested (`a_probability_output_is_rolled`).
4. **Copper/gold dust smelting is unit-pinned, not crafted in game** — same
   generated shape as iron's, which leg X crafts. Recorded rather than claimed.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 7 — the other six crushed dusts and their dusts (2026-12-10)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.6**.

**The gap it closes.** Slice 6's coverage row: *"the other six crushed dusts
(bauxite, chromium, lignite_coal, manganese, monazite, salt) and their dusts —
not ported"*, and `## Next slices` item 2's remainder. Class `content`, tier
`deep`; shape `machines` (content registrations plus generated table rows), as
`horizon/docs/modpacks.md` asks.

### The jar inventory, and a second correction to the brief

Read from `Modern-Industrialization-2.5.12.jar` directly. All six pairs exist
as items — `assets/modern_industrialization/models/item/<mat>_crushed_dust.json`
and `<mat>_dust.json`, their textures, lang keys (`Bauxite Dust`, `Lignite Coal
Crushed Dust`, …) and `data/c/tags/item/dusts/<mat>.json` (each naming its own
dust) — so all twelve items are registered. But the crushed → dust macerator
rows exist for only four of the six:

| pair | jar crushed → dust macerator row | this port |
|---|---|---|
| bauxite | `materials/bauxite/macerator/crushed_dust.json`: eu 2 × 50 ticks, 1 `bauxite_dust` certain + 1 at 50% | **carried** |
| lignite coal | `materials/macerator/lignite_coal_crushed_to_dust.json`: eu 2 × 100 ticks, 1 lignite dust certain + 1 at 50% + 1 `sulfur_dust` at 50% | **carried** (and `sulfur_dust` registered, its jar texture/model/lang) |
| monazite | `materials/monazite/macerator/crushed_dust.json`: eu 2 × 50, 1 + 1 at 50% | **carried** |
| salt | `materials/salt/macerator/crushed_dust.json`: eu 2 × 50, 1 + 1 at 50% | **carried** |
| chromium | **none** — `materials/centrifuge/chromium_crushed_dust.json` makes it (6 ruby dust → 1 chromium crushed + 2 aluminium dust, eu 16 × 2400) and `materials/chemical_reactor/chromium_hydrochloric_solution.json` consumes it | items registered, **no row invented** |
| manganese | **none** — `materials/centrifuge/manganese_crushed_dust.json` makes it (6 raw iron → 8 iron dust + 1 manganese crushed, eu 8 × 1200) and `materials/chemical_reactor/manganese_sulfuric_solution.json` consumes it | items registered, **no row invented** |

The four ore → crushed rows the jar registers (`materials/<mat>/macerator/
ore_to_crushed.json`, eu 2 × 100 → 3 crushed, input tag `c:ores/<mat>`) name
only the mod's own ore blocks (`data/c/tags/item/ores/<mat>.json`:
`modern_industrialization:<mat>_ore` + `deepslate_<mat>_ore`), which this port
does not register — the same shape as quartz's skipped ore row in slice 6, so
they stay uncarried until those ores exist. Chromium and manganese have no ore
tag and no ore row at all.

**Counted honestly:** the jar holds 300 macerator-recipe JSON files; this port
carries 53 macerator rows (from 45 selected jar files, tag-expanded), so **271
rows remain by the notes' 324 denominator** (324 − 53), nearly all gated on MI
material items and the MI ores this port does not register.

### What was built

| piece | where |
|---|---|
| thirteen items — the six `<mat>_crushed_dust` and six `<mat>_dust` (bauxite, chromium, lignite_coal, manganese, monazite, salt) plus `sulfur_dust` | `assets/`, `data/` (written by `tools/gen_materials.py` extended, `--check` green; textures are the jar's, MIT) |
| 4 new macerator rows (49 → **53**): crushed → dust for bauxite/monazite/salt (eu 2, 50 ticks, 1 certain + 1 at 50%) and lignite coal (eu 2, 100 ticks, 1 certain + 1 at 50% + sulfur dust at 50%) | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`) |

**Hooks:** none added — registrations plus generated rows, as slices 5–6;
`cargo horizon-mod check` still counts **358 API items**, `Made for 11cd443`.

### The red proofs (verbatim)

Unit (`sdk-test-red-dusts2.log`, exit **101**: 70 passed, 3 failed):

```
---- runtime::tests::a_bauxite_crushed_dust_makes_bauxite_dust_for_exactly_100_eu stdout ----
assertion `left == right` failed: 100 EU at the LV tier's 8 EU/t
  left: None
---- runtime::tests::the_other_six_crushed_dust_rows_are_the_jars_rows stdout ----
modern_industrialization:bauxite_crushed_dust_to_bauxite_dust is carried
test result: FAILED. 70 passed; 3 failed
```

In game, the first default run also exposed a harness defect (not a port
defect): leg G's `grep -qx` whole-line check died by SIGPIPE under `pipefail`
(`grep -q` exits on the header line, the producing `jq` is killed, the pipeline
reports 141 though the line matched — reproduced standalone: q-form exit 141,
full-consume form exit 0). The check now uses `grep -x … >/dev/null`, which
reads all input; the assertion is unchanged in strength. The failed run is kept
as `e2e-dusts2-default-red.log`.

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-dusts2.log` | **73 passed**, 0 failed (71 + 2 new) |
| lints | `sdk-clippy-dusts2.log`, `sdk-fmt-check-dusts2.log` | exit 0, 0 warnings; `cargo fmt --check` clean |
| check (source) | `sdk-check-src-dusts2.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build-dusts2.log`, `sdk-build2-dusts2.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check-dusts2.log` | **182,984 B**, SHA-256 `1f8b0d90adfaedd99f4823784beaf8abda3798bbdefbfbd21648ac007cc06d27`, **282 entries**, `0.2.6 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-dusts2.log` | `11cd443  made for`, exit 0 |
| gate | `verify-sdk-package.py` | **1/1** |
| generators | `gen_materials.py --check` | exit 0 (54 files written first run) |
| in game | `e2e-dusts2-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-611a047e6dad`, `Compiling modern_industrialization (1 of 1)`, version 0.2.6) |
| fail-capability | `e2e-dusts2-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the macerator made its bauxite dust for exactly 1000 FE, as it should`) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` — all
steps, not only check/fits (this port's `AGENTS.md`: the SDK path needs the
local `.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks; the scoped exception the brief allows, as slices 5–6 did) — with
`HORIZON_SDK_BASE=…/sdk/11cd443/channel` for check/fits/build,
`CARGO_INCREMENTAL=0`, no `--target-dir`, `rm -f Cargo.lock` before each build.
The scene is headless; no visual claim is made.

### The in-game leg (quoted from `e2e-dusts2-default.log`, leg Y)

```
== Y: slice 7's six new crushed dusts are accepted, and bauxite crushed runs for exactly 1000 FE ==
  give(bauxite_crushed_dust) = {"given":1,"ok":true}
  give(chromium_crushed_dust) = {"given":1,"ok":true}
  give(lignite_coal_crushed_dust) = {"given":1,"ok":true}
  give(manganese_crushed_dust) = {"given":1,"ok":true}
  give(monazite_crushed_dust) = {"given":1,"ok":true}
  give(salt_crushed_dust) = {"given":1,"ok":true}
  give(sulfur_dust) = {"given":1,"ok":true}
  modern_industrialization:electric_macerator at 12,100,8: 9000/32000 FE (900 EU), progress 0/1000, 0 FE/t, efficiency 0/144, active none, t=7681
  bauxite_dust count = 1
  has(12,100,8) modern_industrialization:bauxite_crushed_dust x0: ok
```

What the numbers prove: all six new crushed dusts (and the sulfur by-product)
are registered — `ctl give` accepts each, which 0.2.5 refused; one
`bauxite_crushed_dust` runs to ≥1 `bauxite_dust` (1 this run; the jar's row is
1 certain + 1 at 50%) for **exactly 1,000 FE** (100 EU, eu 2 × 50 ticks), the
crushed input consumed. Slices 1–6 legs (macerator, coke oven, hatches, energy
family, steam pair, slice-6 material chains) run green in the same pass.
`SELFTEST=material` now inverts leg Y's bauxite assertion (leg Y runs first in
`material_legs`) and fails `EXIT:1` as required.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the six new crushed-dust items + the six dusts + `sulfur_dust` | **tested** — Y gives all six crushed dusts and `sulfur_dust` (`{"given":1,"ok":true}` each); all thirteen are registered with item model/texture/lang/creative-tab entries |
| macerator crushed → dust rows (bauxite, monazite, salt, lignite coal) | **tested (1 of 4 in game)** — Y: bauxite crushed → ≥1 bauxite dust for exactly 1,000 FE; the other three are unit-pinned (`the_other_six_crushed_dust_rows_are_the_jars_rows`: eu, duration, the 50% rolls, lignite's sulfur third output) |
| chromium/manganese crushed dusts | **tested (registration only)** — give-accepted in Y; **no row ported and none invented**: the jar's only rows for them are the centrifuge (making them) and the chemical reactor (consuming them), both machines this port does not have |
| the four ore → crushed rows (bauxite, lignite coal, monazite, salt) | **not ported** — their `c:ores/<mat>` tags name only the mod's own ore blocks, not yet registered (same recorded reason as quartz's ore row in slice 6) |
| the remaining ~271 macerator rows | **not ported** — they need MI ingots/plates/gears/rods/wires, the MI ores and the other machine families |
| slices 1–6 (regression) | **tested** — the full default leg PASSes in the same run, steam and slice-6 material legs included |

### Deviations this slice introduces

1. **No macerator row for chromium or manganese crushed dust** — the brief's
   premise, corrected against the jar (above), as slice 6 corrected iron's.
   The items are registered and give-accepted; a macerator run of either does
   nothing, because no such jar row exists to run. A player notices only that
   the chemical route is not ported yet.
2. **`sulfur_dust` is registered** although it was not one of the six pairs:
   the jar's lignite row outputs it at 50%, so carrying the row faithfully
   needs the item. It is a jar item (model/texture/lang/tag all in the jar),
   not an invention.
3. **The four ore → crushed rows stay uncarried** (MI ore blocks unregistered),
   so the new crushed dusts are obtainable from the creative tab and `ctl give`
   only — the same recorded state as quartz crushed dust since slice 6.
4. **Harness repair in leg G** (`grep -qx` → `grep -x … >/dev/null`): a
   `pipefail` SIGPIPE race in the e2e script, found by the first run of this
   slice; assertion strength unchanged (whole-line match retained).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 8 — the MI ore blocks and their ore → crushed rows (2026-12-10)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.7**.

**The gap it closes.** Slice 7's coverage row: *"the four ore → crushed rows
(bauxite, lignite coal, monazite, salt) — not ported: their `c:ores/<mat>` tags
name only the mod's own ore blocks, not yet registered"*, plus quartz's ore row
(skipped in slice 6 for the same reason). Class `content`, tier `deep`; shape
`machines` (content registrations plus generated table rows), as
`horizon/docs/modpacks.md` asks.

### The jar inventory (2.5.12, read from the jar)

| material | ore blocks in `c:ores/<mat>` (block + item tags identical) | drop (loot table, non-silk-touch) | ore → crushed macerator row |
|---|---|---|---|
| bauxite | `bauxite_ore`, `deepslate_bauxite_ore` | `bauxite_dust` (fortune `ore_drops`) | `materials/bauxite/macerator/ore_to_crushed.json`: eu 2 × 100, tag in → **3** `bauxite_crushed_dust` |
| lignite_coal | `lignite_coal_ore`, `deepslate_lignite_coal_ore` | `lignite_coal` (the gem item) | `materials/lignite_coal/macerator/ore_to_crushed.json`: eu 2 × 100 → **3** `lignite_coal_crushed_dust` |
| monazite | `monazite_ore`, `deepslate_monazite_ore` | `monazite_dust` | `materials/monazite/macerator/ore_to_crushed.json`: eu 2 × 100 → **3** `monazite_crushed_dust` |
| salt | `salt_ore`, `deepslate_salt_ore` | `salt_dust` | `materials/salt/macerator/ore_to_crushed.json`: eu 2 × 100 → **3** `salt_crushed_dust` |
| quartz | `quartz_ore` only (no deepslate variant anywhere in the jar) | `minecraft:quartz` | `materials/macerator/quartz_ore_to_crushed.json`: eu 2 × 100 → **4** `quartz_crushed_dust` |

Nine blocks, five jar row files → nine carried rows (53 → **62** macerator
rows; 50 jar files selected). Chromium and manganese have no ore tag and no
ore row in the jar — their crushed dusts stay centrifuge/chemical-reactor
blocked (slice 7) and no row is invented. None of the nine blocks was
registered before this slice. Models are the jar's `cube_all` with its
texture; upstream `OrePart` copies the host block (stone destroy time 1.5 /
deepslate 3.0) plus 1.5 and requires the correct tool, hence hardness
**3.0 / 4.5**, explosion resistance 6.0, stone/deepslate sounds, in the
`mineable/pickaxe` + `needs_stone_tool` tags. The aggregated `c:ores` tag
(block and item) references the five carried sub-tags, as the jar's does over
its fourteen.

**Counted honestly:** 62 macerator rows carried of the notes' 324 denominator
— **262 rows remain**, nearly all gated on MI material items (ingots, plates,
gears, rods, wires) and the other machine families. Ore *world generation*
(the jar's configured/placed features and biome modifiers) is **not** carried
— worldgen is its own later family; the blocks are obtainable from the
creative tab, `ctl give` and `/setblock`, which is what the e2e proves.

### What was built

| piece | where |
|---|---|
| nine ore blocks: `horizon/block` declaration (stone/deepslate template), blockstate, block + item models, item definition, jar texture, 26.3 ore loot table (silk-touch → block, else drop with fortune `ore_drops` + explosion decay), lang (`block.*` + `item.*`), creative-tab entries, `c:ores/<mat>` (block + item) and aggregated `c:ores` tags, pickaxe/needs-stone tags | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`ORE_BLOCKS`), `--check` green |
| the `lignite_coal` gem item (the lignite ores' drop; jar item/model/texture/lang) | `tools/gen_materials.py` `ITEMS` |
| 9 new macerator rows (53 → **62**): eu 2 × 100 to 3 crushed dust (quartz: 4), one row per tag block | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED` + `TAG_ITEMS`) |

**Hooks:** none added — registrations plus generated rows, as slices 5–7.

`<!-- SLICE8_EVIDENCE -->`

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the nine ore blocks | **tested** — Z places all nine by setblock and reads each back by id; all registered with model/texture/lang/loot/tags/creative-tab entries |
| bauxite ore → 3 crushed dust for exactly 200 EU (2,000 FE) | **tested** — Z: readout 8000/32000 FE after the run, 3 `bauxite_crushed_dust` counted, ore consumed; unit-pinned for all nine rows (`the_mi_ore_to_crushed_rows_are_the_jars_rows`, quartz's 4 included) and the bauxite bench run |
| the other eight ore → crushed rows in game | **not ported in game (unit-pinned)** — same recorded shape as slice 7's 1-of-4: the rows are one generated shape, bauxite proves it in game with the exact FE |
| each ore block's loot drop | **not ported in game** — loot tables carried in the jar's alternatives shape (silk touch → block, else drop); the e2e breaks no ore block, so no drop is claimed |
| chromium/manganese ore rows | **blocked(centrifuge/chemical-reactor)** — the jar registers no ore tag or ore row for them; the unit test asserts no chromium/manganese ore input exists in the table |
| ore world generation | **not ported** — placed/configured features deferred with the worldgen family |
| slices 1–7 (regression) | **tested** — the full default leg PASSes in the same run, material legs included |

### Deviations this slice introduces

1. **The `lignite_coal` gem item is registered** although no carried recipe
   consumes it yet: the jar's lignite ore loot drops it, so the loot table
   needs the item to exist. It is a jar item, not an invention.
2. **No ore world generation** (above) — the blocks exist and process, but do
   not spawn in terrain.
3. **Eight of the nine ore rows are unit-pinned, not crafted in game** — the
   bauxite row carries the in-game proof for the generated shape, quartz's
   distinct amount (4) included in the unit pin.

## Slice 9 — the material ingots and their ingot/raw → dust rows (2026-12-10)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.8**.

**The gap it closes.** Slice 8's `## Next slice`: *"register the MI material
ingots the jar's ingot → dust and raw-metal → dust macerator rows read (tin,
lead, nickel, silver, aluminum and their siblings — verify each from the
jar), then carry those rows."* Class `content`, tier `deep`; shape
`machines` (item registrations plus generated rows), as
`horizon/docs/modpacks.md` asks.

### The jar inventory (2.5.12, read from the jar)

`data/modern_industrialization/recipe/materials/<mat>/macerator/ingot.json`
exists for 35 materials: eu 2, durations 100–800 ticks, input tag
`c:ingots/<mat>`, one `<mat>_dust` certain and **no chance output**. For
iron, copper and gold the tag holds the **vanilla** ingot (`data/c/tags/
item/ingots/<mat>.json` in the jar names only the MI ingot for the other 32;
iron/copper/gold have no MI ingot item — 0 `<mat>_ingot` models under the MI
namespace), and those three rows were already carried. The 32 MI ingots are:
aluminum, annealed_copper, antimony, battery_alloy, beryllium, bronze,
cadmium, chromium, cupronickel, electrum, he_mox, he_uranium, invar,
iridium, kanthal, le_mox, le_uranium, lead, nickel, platinum, plutonium,
silicon, silver, stainless_steel, steel, superconductor, tin, titanium,
tungsten, uranium, uranium_235, uranium_238 (each: item model + texture +
lang key `item.modern_industrialization.<mat>_ingot` in the jar, and a
matching `<mat>_dust`).

`raw_metal.json` (eu 2, input `c:raw_materials/<mat>`, one dust certain + one
at 50%) exists for antimony (50t), iridium (400t), nickel (100t), silver
(50t), tin (50t), tungsten (400t), uranium (100t) with MI raw items, plus
vanilla iron/copper/gold (already carried). Lead's raw row is
`materials/macerator/lead_crushed_to_dust.json` (eu 2 × 100, `raw_lead` →
1 lead_dust certain, 1 `raw_silver` at 50%, 1 lead_dust at 50%). Platinum
and titanium have raw items and ore → raw rows in the jar but **no**
raw-metal → dust row, so no row was invented for them.

**Correction to the slice-8 proposal (artefact wins):** it described tin's
ingot row as "1 certain + 1 at 50%". The jar's tin *ingot* row is one
certain payout only; the 1 + 50% shape is tin's *raw-metal* row. The
in-game assertion is unchanged (≥1 tin_dust, exact FE).

**Counted honestly:** 40 new rows (62 → **102** macerator rows; 90 jar files
selected by `carry_recipes.py`), so **222 rows remain** by the notes' 324
denominator (324 − 102), gated on the MI ore blocks this slice's raw items
come from, the double ingots, plates/gears/rods/wires and the other machine
families.

### What was built

| piece | where |
|---|---|
| 71 items: the 32 `<mat>_ingot`, 31 new `<mat>_dust` (chromium_dust was slice 7's) and 8 `raw_<mat>` (antimony, iridium, lead, nickel, silver, tin, tungsten, uranium) — item definition, generated item model, `horizon/item` declaration, jar texture, lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended, `--check` green; textures are the jar's (MIT) |
| 72 per-material tag files the jar ships: `c:ingots/<mat>`, `c:dusts/<mat>` (incl. chromium), `c:raw_materials/<mat>` | `data/c/tags/item/…`, same generator |
| 40 new macerator rows (62 → **102**): 32 ingot → dust (eu 2, one certain dust) and 8 raw-metal → dust (eu 2, 1 certain + 1 at 50%; lead's third output is `raw_silver` at 50%) | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED` + `TAG_ITEMS`; 90 jar files selected) |

**Silver note (read-only observation, ironfurnaces not edited):**
`modern_industrialization:silver_ingot` now lands, give-accepted in game,
with `data/c/tags/item/ingots/silver.json` naming it — the `c:ingots/silver`
surface `ports/ironfurnaces/notes.md` recorded as absent (`blocked(no-
parent-surface)`). Whether its silver recipes now resolve in a combined
game is that port's check to make; nothing here edits it.

**Hooks:** none added — registrations plus generated rows, as slices 5–8;
`cargo horizon-mod check` still counts **358 API items**, `Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-ingots.log`, exit **101**)

The three new tests plus the 102-row count, with nothing implemented:
**74 passed, 4 failed** — `a_tin_ingot_makes_tin_dust_for_exactly_200_eu`
(`left: None, right: Some(25)`), `the_material_ingot_to_dust_rows_are_the_jars_rows`
(`aluminum_ingot_to_aluminum_dust is carried`), `the_raw_metal_to_dust_rows_are_the_jars_rows`
(`raw_antimony_to_antimony_dust is carried`), and the count
(`left: 62, right: 102`).

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-ingots.log` | **78 passed**, 0 failed (75 + 3 new) |
| lints | `sdk-clippy-ingots.log`, `sdk-fmt-check-ingots.log` | exit 0, 0 warnings; `cargo fmt --check` clean |
| generators | `gen_materials.py --check` (358 files written first run); `carry_recipes.py` (90 jar files selected) | exit 0 |
| check (source) | `sdk-check-src-ingots.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build-ingots.log`, `sdk-build2-ingots.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check-ingots.log` | **332,478 B**, SHA-256 `3c02c1859c5c44a08236ab58e4e60aa9f8e0547d20a45a65caa85e97f8ea1b5a`, **717 entries**, `0.2.8 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-ingots.log` | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-ingots.log` (`verify-sdk-package.py`) | **1/1** |
| in game | `e2e-ingots-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-b4d5390efdb4`, `Compiling modern_industrialization (1 of 1)`, version 0.2.8) |
| fail-capability | `e2e-ingots-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the macerator made its tin dust from tin ingot for exactly 2000 FE, as it should`) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` —
all steps (this port's `AGENTS.md` scoped exception: the SDK path needs the
local `.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for check/fits/build,
`CARGO_INCREMENTAL=0`, no `--target-dir`, `rm -f Cargo.lock` before each
build. The scene is headless (`--headless`, no screenshot oracle in this
port's harness), so no visual claim is made.

### The in-game leg (quoted from `e2e-ingots-default.log`, legs AA–AA2)

```
== AA: slice 9's material ingots are accepted, and tin ingot runs for exactly 2000 FE ==
  give(aluminum_ingot) = {"given":1,"ok":true}
  … (all 32 ingots give-accepted, each {"given":1,"ok":true}) …
  give(silver_ingot) = {"given":1,"ok":true}
  give(tin_ingot) = {"given":1,"ok":true}
  give(uranium_238_ingot) = {"given":1,"ok":true}
  modern_industrialization:electric_macerator at 24,100,8: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=7715
  readout FE = 8000 (expected 8000)
  tin_dust count = 1
  has(24,100,8) modern_industrialization:tin_ingot x0: ok
== AA2: raw tin runs for exactly 1000 FE ==
  modern_industrialization:electric_macerator at 24,100,4: 9000/32000 FE (900 EU), progress 0/1000, 0 FE/t, efficiency 0/144, active none, t=7786
  tin_dust count = 2
  has(24,100,4) modern_industrialization:raw_tin x0: ok
```

What the numbers prove: all 32 new ingots are registered (`ctl give`
accepts each, which 0.2.7 refused); one `tin_ingot` at 10,000 FE finishes
inside 40 ticks at exactly **8,000/32,000 FE** (200 EU = eu 2 × 100 at the LV
tier's 8 EU/t = 25 ticks), yields the one certain `tin_dust`, and is
consumed; one `raw_tin` costs exactly **1,000 FE** (100 EU) for ≥1 tin dust
(2 this run — the 50% roll hit). Slices 1–8 legs run green in the same pass.
`SELFTEST=material` now inverts leg AA's tin assertion (leg AA runs first in
`material_legs`) and fails `EXIT:1` as required.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 32 MI ingot items | **tested** — AA gives all 32 (`{"given":1,"ok":true}` each); all registered with model/texture/lang/creative-tab entries and per-material `c:ingots` tags |
| ingot → dust rows (32) | **tested (1 of 32 in game)** — AA: tin ingot → 1 tin dust for exactly 2,000 FE; the other 31 are unit-pinned (`the_material_ingot_to_dust_rows_are_the_jars_rows`: eu, duration, one certain output) |
| the 31 new dust items | **tested (tin_dust in game)** — AA/AA2 read `tin_dust` back from the machine's output slots; the rest are row outputs pinned by the unit tests |
| raw-metal → dust rows (8) | **tested (1 of 8 in game)** — AA2: raw tin → ≥1 tin dust for exactly 1,000 FE; the other seven unit-pinned (incl. lead's `raw_silver` by-product) |
| the 8 raw items | **tested (raw_tin in game)** — inserted into the macerator and consumed; the other seven are unit-pinned row inputs |
| double-ingot → dust rows (`materials/<mat>/macerator/double_ingot.json`) | **not ported** — the double ingots are separate jar items and a separate row family; registering them is a later material slice |
| ore → raw rows for these materials | **not ported** — their `c:ores/<mat>` tags name MI ore blocks this port does not register (the next-slice family below); `raw_platinum`/`raw_titanium`, which only those rows output, are not registered either |
| slices 1–8 (regression) | **tested** — the full default leg PASSes in the same run, material legs included |

### Deviations this slice introduces

1. **The tin ingot row is asserted at its jar shape** (one certain dust), not
   the slice-8 proposal's "1 certain + 1 at 50%" — that shape is the jar's
   raw-tin row, proved separately in AA2. The FE readout (8,000) is the same
   either way.
2. **Tags are per-material only.** The jar's aggregated `c:ingots` /
   `c:dusts` / `c:raw_materials` tags are not carried (they would reference
   sub-tags this port does not ship, e.g. vanilla iron/copper/gold);
   `c:ingots/<mat>` etc. name the MI item directly, as the jar's do.
3. **31 of the 32 ingot rows and 7 of the 8 raw rows are unit-pinned, not
   crafted in game** — one generated shape each, tin proves it in game with
   the exact FE (the same recorded shape as slices 6–8).
4. **No double ingots and no ore blocks**: the new ingots/dusts/raws are
   obtainable from the creative tab and `ctl give` only, until the ore and
   double-ingot families land.

## Next slice

From the coverage table above — *"ore → raw rows for these materials — not
ported: their `c:ores/<mat>` tags name MI ore blocks this port does not
register"*:

- **Family:** register the MI ore blocks for the nine materials with an
  ore → raw row whose raw item slice 9 now registers (antimony, iridium,
  lead, nickel, tin, tungsten, uranium in stone + deepslate; platinum and
  titanium in stone only, per their jar `c:ores` tags — `raw_platinum` and
  `raw_titanium` register with them), then carry those nine ore → raw rows.
- **Why it fits the tier:** same `machines` shape as slices 8–9 — block
  registrations plus generated rows, no new hook; it is the input side the
  slice-9 raw items gate on.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `tin_ore`, wait 40 ticks, assert readout **8,000 FE** (eu 2 × 100 = 200 EU)
  and **3** `raw_tin` in the outputs, ore consumed; `SELFTEST=material`
  (extended) inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slice

From the coverage table above — *"262 rows remain, nearly all gated on MI
material items (ingots, plates, gears, rods, wires)"*:

- **Family:** register the MI material ingots the jar's ingot → dust and
  raw-metal → dust macerator rows read (tin, lead, nickel, silver, aluminum
  and their siblings — verify each from the jar), then carry those rows.
- **Why it fits the tier:** same `machines` shape as slices 6–8 — item
  registrations plus generated rows, no new hook; it is the input side the
  remaining ~262 rows gate on.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `tin_ingot`, wait 40 ticks, assert readout **8,000 FE** (eu 2 × 100 = 200 EU)
  and ≥1 `tin_dust` in the outputs (1 certain + 1 at 50% in the jar row),
  ingot consumed; `SELFTEST=material` (extended) inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 10 — the MI ore blocks for the ore → raw materials (2026-12-10)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.9**.

**The gap it closes.** Slice 9's coverage row: *"ore → raw rows for these
materials — not ported: their `c:ores/<mat>` tags name MI ore blocks this
port does not register"*, and slice 9's `## Next slice`. Class `content`,
tier `deep`; shape `machines` (block/item registrations plus generated
rows), as `horizon/docs/modpacks.md` asks.

### The jar inventory (2.5.12, read from the jar)

| material | ore blocks in `c:ores/<mat>` (block + item tags identical) | drop (loot table, non-silk-touch) | ore → raw macerator row (`materials/<mat>/macerator/ore_to_raw.json`, eu 2) |
|---|---|---|---|
| antimony | `antimony_ore`, `deepslate_antimony_ore` | `raw_antimony` | 100 ticks → **3** `raw_antimony` |
| iridium | `iridium_ore` **only** | `raw_iridium` | 800 ticks → **3** `raw_iridium` |
| lead | `lead_ore`, `deepslate_lead_ore` | `raw_lead` | 200 ticks → **3** `raw_lead` |
| nickel | `nickel_ore`, `deepslate_nickel_ore` | `raw_nickel` | 200 ticks → **3** `raw_nickel` |
| tin | `tin_ore`, `deepslate_tin_ore` | `raw_tin` | 100 ticks → **3** `raw_tin` |
| tungsten | `tungsten_ore`, `deepslate_tungsten_ore` | `raw_tungsten` | 800 ticks → **3** `raw_tungsten` |
| uranium | `uranium_ore`, `deepslate_uranium_ore` | `raw_uranium` | 200 ticks → **3** `raw_uranium` |
| platinum | `platinum_ore` **only** | `raw_platinum` | 200 ticks → **3** `raw_platinum` |
| titanium | `titanium_ore` **only** | `raw_titanium` | 400 ticks → **3** `raw_titanium` |

Fifteen blocks, nine jar row files → fifteen carried rows (102 → **117**
macerator rows; 99 jar files selected). None of the fifteen was registered
before this slice (slice 8's nine are bauxite, lignite coal, monazite,
salt and quartz).

**Correction to the slice-9 proposal (artefact wins):** it grouped iridium
with the stone+deepslate materials. The jar's `c:ores/iridium` (block and
item) holds `iridium_ore` alone — no deepslate model, texture, blockstate
or loot table exists for it — so iridium is stone only, like platinum and
titanium. No deepslate iridium block or row was invented; the unit test
asserts its absence.

Models/textures/lang are the jar's (each block: blockstate, block + item
model, texture, `block.*`/`item.*` lang keys; `raw_platinum`/`raw_titanium`
item model/texture/lang likewise). Platinum and titanium have raw items
and ore → raw rows but **no** raw-metal → dust row in the jar (no
`materials/<mat>/macerator/raw_metal.json`), so none was invented for
them — the unit test asserts both absences.

**Counted honestly:** 117 macerator rows carried of the notes' 324
denominator — **207 rows remain**, gated on the double ingots, plates,
gears, rods, wires and the other machine families. The jar's fourteen
`c:ores` block tags are now all registered. Ore *world generation* is
still **not** carried (slice 8's recorded gap): the blocks are obtainable
from the creative tab, `ctl give` and `/setblock`.

### What was built

| piece | where |
|---|---|
| fifteen ore blocks: `horizon/block` declaration (stone/deepslate template, hardness 3.0/4.5, explosion resistance 6.0, requires tool — slice 8's OrePart numbers), blockstate, block + item models, item definition, jar texture, 26.3 ore loot table (silk-touch → block, else `raw_<mat>` with fortune `ore_drops` + explosion decay), lang (`block.*` + `item.*`), creative-tab entries, `c:ores/<mat>` (block + item) and the aggregated `c:ores` tags extended over the nine materials, pickaxe/needs-stone tags | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`ORE_BLOCKS`, `ORE_MATERIALS`), `--check` green |
| the `raw_platinum` and `raw_titanium` items (the platinum/titanium ores' drops and ore → raw outputs; jar item/model/texture/lang) plus their `c:raw_materials/<mat>` tag files | `tools/gen_materials.py` `ITEMS`/`RAW_MATERIALS` |
| 15 new macerator rows (102 → **117**): eu 2 to 3 raw metal, one row per tag block, durations 100–800 per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED` + `TAG_ITEMS`; 99 jar files selected) |

**Hooks:** none added — registrations plus generated rows, as slices 5–9;
`cargo horizon-mod check` still counts **358 API items**, `Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-ore-raw.log`, exit **101**)

The two new tests plus the 117-row count, with nothing implemented:
**77 passed, 3 failed** — `a_tin_ore_makes_three_raw_tin_for_exactly_200_eu`
(`left: None, right: Some(25)`), `the_mi_ore_to_raw_rows_are_the_jars_rows`
(`antimony_ore_to_raw_antimony is carried`), and the count
(`left: 102, right: 117`).

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-ore-raw.log` (also canonical `sdk-test.log`) | **80 passed**, 0 failed (78 + 2 new) |
| lints | `sdk-clippy-ore-raw.log`, `sdk-fmt-check-ore-raw.log` | exit 0, 0 warnings; `cargo fmt --check` clean |
| generators | `gen_materials.py` (139 files written), `--check` green; `carry_recipes.py` (99 jar files selected) | exit 0 |
| check (source) | `sdk-check-src-ore-raw.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build-ore-raw.log`, `sdk-build2-ore-raw.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check-ore-raw.log` | **384,535 B**, SHA-256 `a1722ae69a1ed505b239616f98c85fabd316a85f8fea9f2ce4349817620e57f8`, **850 entries**, `0.2.9 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-ore-raw.log` | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-ore-raw.log` (`verify-sdk-package.py`) | **1/1**, tests now read 80 passed |
| in game | `e2e-ore-raw-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-d77595007f1d`, `Compiling modern_industrialization (1 of 1)`, version 0.2.9) |
| fail-capability | `e2e-ore-raw-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the macerator made 3 raw_tin from tin ore for exactly 2000 FE, as it should`) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` —
all steps (this port's `AGENTS.md` scoped exception: the SDK path needs
the local `.horizon/sdk`, the wasm target and the SDK toolchain the
second box lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build, `CARGO_INCREMENTAL=0`, no `--target-dir`, `rm -f
Cargo.lock` before each build. The scene is headless; no visual claim.

### The in-game leg (quoted from `e2e-ore-raw-default.log`, leg AB)

```
== AB: slice 10's MI ore blocks place and read back, and tin ore runs for exactly 2000 FE ==
  block(-8,105,20) = modern_industrialization:antimony_ore
  block(-6,105,20) = modern_industrialization:deepslate_antimony_ore
  block(-4,105,20) = modern_industrialization:iridium_ore
  block(-2,105,20) = modern_industrialization:lead_ore
  block(0,105,20) = modern_industrialization:deepslate_lead_ore
  block(2,105,20) = modern_industrialization:nickel_ore
  block(4,105,20) = modern_industrialization:deepslate_nickel_ore
  block(6,105,20) = modern_industrialization:tin_ore
  block(8,105,20) = modern_industrialization:deepslate_tin_ore
  block(10,105,20) = modern_industrialization:tungsten_ore
  block(12,105,20) = modern_industrialization:deepslate_tungsten_ore
  block(14,105,20) = modern_industrialization:uranium_ore
  block(16,105,20) = modern_industrialization:deepslate_uranium_ore
  block(18,105,20) = modern_industrialization:platinum_ore
  block(20,105,20) = modern_industrialization:titanium_ore
  give(raw_platinum) = {"given":1,"ok":true}
  give(raw_titanium) = {"given":1,"ok":true}
  block(24,100,12) = modern_industrialization:electric_macerator
  slots(24,100,12) = 5
  set_energy(24,100,12) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,12: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=7763
  readout FE = 8000 (expected 8000)
  raw_tin count = 3
  has(24,100,12) modern_industrialization:tin_ore x0: ok
```

What the numbers prove: all fifteen new ore blocks are registered
(each placed by setblock and read back by id, which 0.2.8 refused);
`raw_platinum`/`raw_titanium` are give-accepted (new items); one
`tin_ore` at 10,000 FE finishes inside 40 ticks at exactly
**8,000/32,000 FE** (200 EU = eu 2 × 100 at the LV tier's 8 EU/t = 25
ticks), yields exactly **3** `raw_tin`, and is consumed. Slices 1–9
legs run green in the same pass. `SELFTEST=material` now inverts leg
AB's tin-ore assertion (leg AB runs first in `material_legs`) and
fails `EXIT:1` as required.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the fifteen ore blocks | **tested** — AB places all fifteen and reads each back by id; all registered with model/texture/lang/loot/tags/creative-tab entries |
| ore → raw rows (15) | **tested (1 of 15 in game)** — AB: tin ore → exactly 3 raw_tin for exactly 2,000 FE; the other fourteen are unit-pinned (`the_mi_ore_to_raw_rows_are_the_jars_rows`: eu, per-material duration, 3 certain raw out, per-block inputs) |
| `raw_platinum`/`raw_titanium` items | **tested (registration)** — give-accepted in AB; row outputs pinned by the unit tests |
| each ore block's loot drop (`raw_<mat>`, fortune) | **not ported in game** — loot tables carried in the jar's alternatives shape (silk touch → block, else raw metal); the e2e breaks no ore block, so no drop is claimed (slice-8 precedent) |
| deepslate iridium/platinum/titanium | **not registered — correctly absent** — the jar registers no such blocks; the unit test asserts no such row exists |
| raw platinum/titanium → dust rows | **not ported — correctly absent** — the jar registers no such macerator row; none invented |
| ore world generation for all fourteen `c:ores` materials | **not ported** — placed/configured features deferred with the worldgen family (slice 8) |
| slices 1–9 (regression) | **tested** — the full default leg PASSes in the same run, material legs included |

### Deviations this slice introduces

1. **Iridium is stone only**, correcting the slice-9 proposal's
   stone+deepslate grouping against the jar (above). A player looking
   for deepslate iridium finds none, as in upstream.
2. **Fourteen of the fifteen ore rows are unit-pinned, not crafted in
   game** — one generated shape, tin proves it in game with the exact
   FE (the same recorded shape as slices 6–9).
3. **No loot drop is claimed in game** — the tables are carried in the
   jar's shape; the leg places and processes the blocks but breaks
   none. Recorded rather than claimed.
4. **No ore world generation** — the blocks exist and process, but do
   not spawn in terrain.

## Next slice

From the coverage table above — *"207 rows remain, gated on the double
ingots, plates, gears, rods and wires"*:

- **Family:** register the jar's 25 `<mat>_double_ingot` items (item
  model/texture/lang each in the jar) and carry the 25
  `materials/<mat>/macerator/double_ingot.json` rows (eu 2, one double
  ingot → 2 `<mat>_dust`; aluminum's is eu 2 × 200 ticks).
- **Why it fits the tier:** same `machines` shape as slices 6–10 —
  item registrations plus generated rows, no new hook; the dust outputs
  already exist.
- **In-game assertion:** electric macerator set to 10,000 FE, insert
  one `aluminum_double_ingot`, wait 60 ticks, assert readout **6,000
  FE** (eu 2 × 200 = 400 EU) and **2** `aluminum_dust`, double ingot
  consumed; `SELFTEST=material` (extended) inverts it to
  `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 11 — the double ingots and their macerator rows (2026-12-10)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.10**.

**The gap it closes.** Slice 10's coverage row: *"207 rows remain, gated on
the double ingots, plates, gears, rods and wires"*, and slice 10's
`## Next slice`. Class `content`, tier `deep`; shape `machines` (item
registrations plus generated rows), as `horizon/docs/modpacks.md` asks.

### The jar inventory (2.5.12, read from the jar directly)

Measured, not assumed: **25** `<mat>_double_ingot` items — 25 item models
(`assets/modern_industrialization/models/item/<mat>_double_ingot.json`),
25 textures and 25 lang keys — matching the slice-10 proposal's count
exactly, and **25** `materials/<mat>/macerator/double_ingot.json` rows:
eu 2, one `<mat>_double_ingot` in, **2** `<mat>_dust` certain out. Durations:
100 ticks (annealed_copper, battery_alloy, bronze, cadmium, copper,
cupronickel, electrum, gold, silicon, silver, tin); 200 (aluminum,
chromium, invar, iron, lead, nickel, platinum, steel); 400 (beryllium,
kanthal, stainless_steel, superconductor, titanium); 800 (tungsten).
None was registered before this slice (grep of the port: 0 hits).

**One exclusion, artefact wins:** the jar's 26th double-ingot lang key is
`packer_double_ingot_template` — the packer's catalyst template item
(consumed at probability 0 in the jar's `materials/<mat>/packer/
double_ingot.json` rows), not a material double ingot and with no macerator
row. It is not registered and no row is invented for it; the unit test
asserts no such macerator row exists.

**Counted honestly:** 25 new rows (117 → **142** macerator rows; 124 jar
files selected by `carry_recipes.py`), so **182 rows remain** by the notes'
324 denominator, gated on plates, gears, rods, wires, tiny dusts and the
other machine families.

### What was built

| piece | where |
|---|---|
| 25 `<mat>_double_ingot` items: item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`ITEMS`), `--check` green |
| 25 new macerator rows (117 → **142**): eu 2, one double ingot to two dust certain, durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 124 jar files selected) |

**Hooks:** none added — registrations plus generated rows, as slices 5–10;
`cargo horizon-mod check` still counts **358 API items**, `Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-double-ingots.log`, exit **101**)

The two new tests plus the 142-row count, with nothing implemented:
**79 passed, 3 failed** — `an_aluminum_double_ingot_makes_two_aluminum_dust_for_exactly_400_eu`
(`left: None, right: Some(50)`), `the_double_ingot_rows_are_the_jars_rows`
(`aluminum_double_ingot_to_aluminum_dust is carried`), and the count
(`left: 117, right: 142` in `the_crushed_dust_rows_are_the_jars_rows`).

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-double-ingots.log` (also canonical `sdk-test.log`) | **82 passed**, 0 failed (80 + 2 new) |
| lints | `sdk-clippy-double-ingots.log`, `sdk-fmt-check-double-ingots.log` | exit 0, 0 warnings; `cargo fmt --check` clean |
| generators | `gen_materials.py` (102 of 748 files written), `--check` green; `carry_recipes.py` (124 jar files selected) | exit 0 |
| check (source) | `sdk-check-src-double-ingots.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build-double-ingots.log`, `sdk-build2-double-ingots.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check-double-ingots.log` | **422,801 B**, SHA-256 `2efe9e4f748ed610234d928acc4e2db37cae0302d6b4dab2c3e7da347795055b`, **950 entries**, `0.2.10 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-double-ingots.log` | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-double-ingots.log` (`verify-sdk-package.py`) | **1/1**, tests read 82 passed |
| in game | `e2e-double-ingots-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-ce4b2391d969`, `Compiling modern_industrialization (1 of 1)`, version 0.2.10) |
| fail-capability | `e2e-double-ingots-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the macerator made 2 aluminum_dust from aluminum double ingot for exactly 4000 FE, as it should`) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` —
all steps (this port's `AGENTS.md` scoped exception: the SDK path needs
the local `.horizon/sdk`, the wasm target and the SDK toolchain the
second box lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build, `CARGO_INCREMENTAL=0`, no `--target-dir`, `rm -f
Cargo.lock` before each build. The scene is headless; no visual claim.

### The in-game leg (quoted from `e2e-double-ingots-default.log`, leg AC)

```
== AC: slice 11's double ingots are accepted, and aluminum double ingot runs for exactly 4000 FE ==
  give(aluminum_double_ingot) = {"given":1,"ok":true}
  … (all 25 double ingots give-accepted, each {"given":1,"ok":true}) …
  give(tungsten_double_ingot) = {"given":1,"ok":true}
  block(24,100,16) = modern_industrialization:electric_macerator
  slots(24,100,16) = 5
  set_energy(24,100,16) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,16: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7661
  readout FE = 6000 (expected 6000)
  aluminum_dust count = 2
  has(24,100,16) modern_industrialization:aluminum_double_ingot x0: ok
```

What the numbers prove: all 25 new double ingots are registered (`ctl give`
accepts each, which 0.2.9 refused); one `aluminum_double_ingot` at
10,000 FE finishes inside 60 ticks at exactly **6,000/32,000 FE**
(400 EU = eu 2 × 200 at the LV tier's 8 EU/t = 50 ticks), yields exactly
**2** `aluminum_dust`, and is consumed. Slices 1–10 legs run green in the
same pass. `SELFTEST=material` now inverts leg AC's aluminum assertion
(leg AC runs first in `material_legs`) and fails `EXIT:1` as required.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 25 `<mat>_double_ingot` items | **tested** — AC gives all 25 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries and unit-pinned as row inputs |
| double-ingot → dust rows (25) | **tested (1 of 25 in game)** — AC: aluminum double ingot → exactly 2 aluminum_dust for exactly 4,000 FE; the other 24 are unit-pinned (`the_double_ingot_rows_are_the_jars_rows`: eu, per-material duration, 2 certain dust out) |
| `packer_double_ingot_template` | **not registered — correctly absent** — a packer template item with no macerator row (above); none invented |
| the jar's other double-ingot rows (compressor → 2 plate, cutting machine → 4 rod, packer 2 ingot → double ingot, forge hammer) | **not ported** — those machines do not exist in this port yet; the double-ingot items themselves are registered and give-accepted, so the inputs those rows read now exist |
| slices 1–10 (regression) | **tested** — the full default leg PASSes in the same run, material legs included |

### Deviations this slice introduces

1. **Twenty-four of the 25 rows are unit-pinned, not crafted in game** —
   one generated shape, aluminum proves it in game with the exact FE
   (the same recorded shape as slices 6–10).
2. **No packer template item** (above) — registering it without the packer
   would ship a dead item; it lands with the packer family if that machine
   is ever ported.

## Next slice

From the coverage table above — *"182 rows remain, gated on plates, gears,
rods, wires, tiny dusts and the other machine families"*:

- **Family:** register the jar's plain `<mat>_plate` items (verify the ids
  and count from the jar — the jar's `materials/<mat>/macerator/plate.json`
  rows read the `c:plates/<mat>` tag) and carry the plate → dust macerator
  rows (eu 2, one plate → 1 `<mat>_dust` certain; aluminum's is eu 2 × 200).
- **Why it fits the tier:** same `machines` shape as slices 6–11 — item
  registrations plus generated rows, no new hook; the dust outputs already
  exist.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_plate`, wait 60 ticks, assert readout **6,000 FE** (eu 2 × 200
  = 400 EU) and **1** `aluminum_dust`, plate consumed; `SELFTEST=material`
  (extended) inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 12 — the plain plates and their plate → dust rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.11**.

**The gap it closes.** Slice 11's `## Next slice`: *"register the jar's plain
`<mat>_plate` items … and carry the plate → dust macerator rows"*. Class
`content`, tier `deep`; shape `machines` (item registrations plus generated
rows), as `horizon/docs/modpacks.md` asks.

### The jar inventory (Modern-Industrialization-2.5.12.jar, read directly)

- **55 plate-family item models/textures** (`assets/modern_industrialization/
  models/item/*_plate.json` and `textures/item/*_plate.png`): the 31 plain
  plates named by the jar's `data/c/tags/item/plates/<mat>.json` tags
  (aluminum, annealed_copper, battery_alloy, beryllium, blastproof_alloy,
  bronze, cadmium, carbon, chromium, copper, cupronickel, diamond, electrum,
  emerald, gold, invar, iridium, iron, kanthal, lead, nickel, nuclear_alloy,
  platinum, silicon, silver, stainless_steel, steel, superconductor, tin,
  titanium, tungsten — each tag names its `<mat>_plate` alone, each with a
  lang key `item.modern_industrialization.<mat>_plate`), plus 24
  curved/large/doped variants (`*_curved_plate`, `*_large_plate`,
  `silicon_n_doped_plate`, `silicon_p_doped_plate`) with no macerator row.
- **29 `materials/<mat>/macerator/plate.json` rows**, each eu 2, one
  `c:plates/<mat>` in, one `<mat>_dust` certain out, no chance output:
  100t annealed_copper, battery_alloy, bronze, cadmium, carbon, copper,
  cupronickel, electrum, gold, silicon, silver, tin; 200t aluminum,
  chromium, invar, iron, lead, nickel, platinum, steel; 400t beryllium,
  kanthal, stainless_steel, superconductor, titanium; 800t diamond,
  emerald, iridium, tungsten.
- **Two exclusions (artefact wins):** `blastproof_alloy_plate` and
  `nuclear_alloy_plate` are plain jar plates with a `c:plates` tag but **no
  dust item in the jar** (no `<mat>_dust` model/lang/`c:dusts` tag) and **no
  macerator plate row**, so neither plate nor row is registered here; the
  unit test asserts both rows absent. None of the 31 plain plates was
  registered before this slice (port grep: 0 hits for `<mat>_plate`).
- **Carbon:** `carbon_dust` exists in the jar (model/texture/lang/
  `c:dusts/carbon`) but was not yet registered in this port, so it is
  registered with its plate (the slice-9 pattern: register the row's dust
  output with its input family). Every other plate row's dust already
  existed in the port.

**Counted honestly:** 29 new rows (142 → **171** macerator rows; 153 jar
files selected by `carry_recipes.py`), so **153 rows remain** by the notes'
324 denominator, gated on gears, rods, wires, tiny dusts and the other
machine families.

### What was built

| piece | where |
|---|---|
| 30 items: the 29 `<mat>_plate` items above plus `carbon_dust` — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`ITEMS`), `--check` green (152 of 898 files written first run) |
| 29 `c:plates/<mat>` tag files naming each plate, and `c:dusts/carbon.json` naming `carbon_dust` (the jar's per-material tags) | `data/c/tags/item/…`, same generator (`PLATE_MATERIALS`, `DUST_TAG_MATERIALS`) |
| 29 new macerator rows (142 → **171**): eu 2, one plate to one dust certain, durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED` + `TAG_ITEMS`; 153 jar files selected) |

**Hooks:** none added — registrations plus generated rows, as slices 5–11;
`cargo horizon-mod check` still counts **358 API items**, `Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-plates.log`, exit **101**)

The two new tests plus the 171-row count, with nothing implemented:
**81 passed, 3 failed** — `an_aluminum_plate_makes_one_aluminum_dust_for_exactly_400_eu`
(`left: None, right: Some(50)`), `the_plate_rows_are_the_jars_rows`
(`aluminum_plate_to_aluminum_dust is carried`), and the count
(`left: 142, right: 171` in `the_crushed_dust_rows_are_the_jars_rows`).

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-plates.log` (also canonical `sdk-test.log`) | **84 passed**, 0 failed (82 + 2 new) |
| lints | `sdk-clippy-plates.log`, `sdk-fmt-check-plates.log` | exit 0, 0 warnings; `cargo fmt --check` clean |
| generators | `gen_materials.py` (152 of 898 files written), `--check` green; `carry_recipes.py` (153 jar files selected) | exit 0 |
| check (source) | `sdk-check-src-plates.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build-plates.log`, `sdk-build2-plates.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check-plates.log` | **479,886 B**, SHA-256 `34737d6a3f960a21504bcc0f16e59cf4ebe8e1a6e5de71a91f505d147ed06ae6`, **1100 entries**, `0.2.11 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-plates.log` | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-plates.log` (`verify-sdk-package.py`) | **1/1**, tests read 84 passed |
| in game | `e2e-plates-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-51f40504b1c7`, `Compiling modern_industrialization (1 of 1)`, version 0.2.11) |
| fail-capability | `e2e-plates-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the macerator made 1 aluminum_dust from aluminum plate for exactly 4000 FE, as it should`) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` —
all steps (this port's `AGENTS.md` scoped exception: the SDK path needs
the local `.horizon/sdk`, the wasm target and the SDK toolchain the
second box lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build, `CARGO_INCREMENTAL=0`, no `--target-dir`, `rm -f
Cargo.lock` before each build. The scene is headless; no visual claim.

### The in-game leg (quoted from `e2e-plates-default.log`, leg AD)

```
== AD: slice 12's plates are accepted, and aluminum plate runs for exactly 4000 FE ==
  give(aluminum_plate) = {"given":1,"ok":true}
  … (all 29 plates give-accepted, each {"given":1,"ok":true}) …
  give(carbon_dust) = {"given":1,"ok":true}
  block(24,100,20) = modern_industrialization:electric_macerator
  slots(24,100,20) = 5
  set_energy(24,100,20) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,20: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7674
  readout FE = 6000 (expected 6000)
  aluminum_dust count = 1
  has(24,100,20) modern_industrialization:aluminum_plate x0: ok
```

What the numbers prove: all 29 new plates (and `carbon_dust`) are
registered (`ctl give` accepts each, which 0.2.10 refused); one
`aluminum_plate` at 10,000 FE finishes inside 60 ticks at exactly
**6,000/32,000 FE** (400 EU = eu 2 × 200 at the LV tier's 8 EU/t = 50
ticks), yields exactly **1** `aluminum_dust`, and is consumed. Slices 1–11
legs run green in the same pass. `SELFTEST=material` now inverts leg AD's
aluminum assertion (leg AD runs first in `material_legs`) and fails
`EXIT:1` as required.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 29 `<mat>_plate` items | **tested** — AD gives all 29 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, `c:plates/<mat>` tags, and unit-pinned as row inputs |
| `carbon_dust` | **tested** — AD gives it (`{"given":1,"ok":true}`); registered with its plate as the carbon row's output, with its `c:dusts/carbon` tag |
| plate → dust rows (29) | **tested (1 of 29 in game)** — AD: aluminum plate → exactly 1 aluminum_dust for exactly 4,000 FE; the other 28 are unit-pinned (`the_plate_rows_are_the_jars_rows`: eu, per-material duration, 1 certain dust out) |
| `blastproof_alloy_plate`, `nuclear_alloy_plate` | **not registered — correctly absent** — plain jar plates with no dust item and no macerator row in the jar (above); none invented, unit-asserted absent |
| curved/large/doped plate variants (24) | **not ported** — jar items with no macerator plate row; they land with the families that consume them if those are ever ported |
| slices 1–11 (regression) | **tested** — the full default leg PASSes in the same run, material legs included |

### Deviations this slice introduces

1. **Twenty-eight of the 29 rows are unit-pinned, not crafted in game** —
   one generated shape, aluminum proves it in game with the exact FE
   (the same recorded shape as slices 6–11).
2. **`carbon_dust` is registered here** (one extra item beyond the plates)
   so the carbon plate row's output exists in the port, as slice 9
   registered its dusts with its ingots; no other plate needed a new dust.

## Next slice

From the coverage table above — *"153 rows remain, gated on gears, rods,
wires, tiny dusts and the other machine families"*:

- **Family:** register the jar's 10 plain `<mat>_gear` items (aluminum,
  bronze, copper, gold, invar, iron, stainless_steel, steel, tin, titanium
  — each with a model/texture/lang key and a `materials/<mat>/macerator/
  gear.json` row reading the `c:gears/<mat>` tag, which names the gear
  alone) and carry the gear → dust macerator rows (eu 2, one gear → 2
  `<mat>_dust` certain; aluminum's is eu 2 × 200, bronze/copper/gold/tin
  100t, invar/iron/steel 200t, stainless_steel/titanium 400t). All ten
  dust outputs already exist in this port.
- **Why it fits the tier:** same `machines` shape as slices 6–12 — item
  registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_gear`, wait 60 ticks, assert readout **6,000 FE** (eu 2 × 200
  = 400 EU) and **2** `aluminum_dust`, gear consumed; every new gear
  give-accepted; `SELFTEST=material` (extended) inverts it to
  `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 13 — the plain gears and their gear → dust rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.12**.

**The gap it closes.** Slice 12's `## Next slice`: *"register the jar's 10
plain `<mat>_gear` items … and carry the gear → dust macerator rows"*. Class
`content`, tier `deep`; shape `machines` (item registrations plus generated
rows), as `horizon/docs/modpacks.md` asks.

### The jar inventory (Modern-Industrialization-2.5.12.jar, read directly)

- **10 plain `<mat>_gear` items** (`assets/modern_industrialization/models/
  item/<mat>_gear.json` and `textures/item/<mat>_gear.png` each, lang key
  `item.modern_industrialization.<mat>_gear` each; the jar ships no other
  `_gear` item): aluminum, bronze, copper, gold, invar, iron,
  stainless_steel, steel, tin, titanium. Each `data/c/tags/item/gears/
  <mat>.json` names its gear alone.
- **10 `materials/<mat>/macerator/gear.json` rows**, each eu 2, one
  `c:gears/<mat>` in, two `<mat>_dust` certain out, no chance output:
  200t aluminum, invar, iron, steel; 100t bronze, copper, gold, tin; 400t
  stainless_steel, titanium.
- None of the 10 gears was registered before this slice (port grep: 0 hits
  for `<mat>_gear` outside prose). Every gear row's dust output already
  existed in this port (all ten `<mat>_dust` items registered in slices
  1–9), so no companion item was needed.

**Counted honestly:** 10 new rows (171 → **181** macerator rows; 163 jar
files selected by `carry_recipes.py`), so **143 rows remain** by the notes'
324 denominator, gated on rods, wires, bolts, rings, tiny dusts, nuggets
and the other machine families.

### What was built

| piece | where |
|---|---|
| 10 items: the `<mat>_gear` items above — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`ITEMS`), `--check` green (52 of 948 files written first run) |
| 10 `c:gears/<mat>` tag files naming each gear | `data/c/tags/item/gears/…`, same generator (`GEAR_MATERIALS`) |
| 10 new macerator rows (171 → **181**): eu 2, one gear to two dust certain, durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED` + `TAG_ITEMS`; 163 jar files selected) |

**Hooks:** none added — registrations plus generated rows, as slices 5–12;
`cargo horizon-mod check` still counts **358 API items**, `Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-gears.log`, exit **101**)

The two new tests plus the 181-row count, with nothing implemented:
**83 passed, 3 failed** — `an_aluminum_gear_makes_two_aluminum_dust_for_exactly_400_eu`
(`left: None, right: Some(50)`), `the_gear_rows_are_the_jars_rows`
(`aluminum_gear_to_aluminum_dust is carried`), and the count
(`left: 171, right: 181` in `the_crushed_dust_rows_are_the_jars_rows`).
(The first red attempt by the previous agent ran from the campaign root and
only proved `could not find Cargo.toml`; it was replaced by this run.)

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-gears.log` (also canonical `sdk-test.log`) | **86 passed**, 0 failed (84 + 2 new) |
| lints | `sdk-clippy-gears.log`, `sdk-fmt-check-gears.log` | exit 0, 0 warnings; `cargo fmt --check` clean |
| generators | `gen_materials.py` (52 of 948 files written), `--check` green; `carry_recipes.py` (163 jar files selected) | exit 0 |
| check (source) | `sdk-check-src-gears.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build-gears.log`, `sdk-build2-gears.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check-gears.log` | **499,563 B**, SHA-256 `c65223bda19e40947c476e2254bb49d78861bca2ca418659d0d2349ec39e6c10`, **1150 entries**, `0.2.12 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-gears.log` | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-gears.log` (`verify-sdk-package.py`) | **1/1**, tests read 86 passed |
| in game | `e2e-gears-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-e2f8cc6f21f7`, `Compiling modern_industrialization (1 of 1)`, version 0.2.12) |
| fail-capability | `e2e-gears-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the macerator made 2 aluminum_dust from aluminum gear for exactly 4000 FE, as it should`) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` —
all steps (this port's `AGENTS.md` scoped exception: the SDK path needs
the local `.horizon/sdk`, the wasm target and the SDK toolchain the
second box lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build, `CARGO_INCREMENTAL=0`, no `--target-dir`, `rm -f
Cargo.lock` before each build. The scene is headless; no visual claim.

### The in-game leg (quoted from `e2e-gears-default.log`, leg AE)

```
== AE: slice 13's gears are accepted, and aluminum gear runs for exactly 4000 FE ==
  give(aluminum_gear) = {"given":1,"ok":true}
  … (all 10 gears give-accepted, each {"given":1,"ok":true}) …
  block(24,100,24) = modern_industrialization:electric_macerator
  slots(24,100,24) = 5
  set_energy(24,100,24) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,24: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7617
  readout FE = 6000 (expected 6000)
  aluminum_dust count = 2
  has(24,100,24) modern_industrialization:aluminum_gear x0: ok
```

What the numbers prove: all 10 new gears are registered (`ctl give`
accepts each, which 0.2.11 refused); one `aluminum_gear` at 10,000 FE
finishes inside 60 ticks at exactly **6,000/32,000 FE** (400 EU = eu 2 ×
200 at the LV tier's 8 EU/t = 50 ticks), yields exactly **2**
`aluminum_dust`, and is consumed. Slices 1–12 legs run green in the same
pass. `SELFTEST=material` now inverts leg AE's aluminum assertion (leg AE
runs first in `material_legs`) and fails `EXIT:1` as required.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 10 `<mat>_gear` items | **tested** — AE gives all 10 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, `c:gears/<mat>` tags, and unit-pinned as row inputs |
| gear → dust rows (10) | **tested (1 of 10 in game)** — AE: aluminum gear → exactly 2 aluminum_dust for exactly 4,000 FE; the other 9 are unit-pinned (`the_gear_rows_are_the_jars_rows`: eu, per-material duration, 2 certain dust out) |
| slices 1–12 (regression) | **tested** — the full default leg PASSes in the same run, material legs AD–W included |

### Deviations this slice introduces

1. **Nine of the 10 rows are unit-pinned, not crafted in game** — one
   generated shape, aluminum proves it in game with the exact FE (the same
   recorded shape as slices 6–12).

## Next slice

From the coverage table above — *"143 rows remain, gated on rods, wires,
tiny dusts, nuggets, bolts, rings and the other machine families"* (jar
`materials/<mat>/macerator/` family counts read directly: nugget 34, rod
16, bolt 10, ring 10, wire 10, curved_plate 10, large_plate 9, all of them
outputting `<mat>_tiny_dust`, which this port does not register yet):

- **Family:** register the jar's 10 plain `<mat>_bolt` items (aluminum,
  bronze, copper, gold, invar, iron, stainless_steel, steel, tin, titanium
  — the same ten materials as the gears, each with a model/texture/lang
  key) **and** the 10 `<mat>_tiny_dust` items those rows output (each
  likewise model/texture/lang in the jar), and carry the bolt → tiny-dust
  macerator rows (eu 2, one bolt → 2 `<mat>_tiny_dust` certain; aluminum,
  invar, iron, steel 200t, bronze/copper/gold/tin 100t,
  stainless_steel/titanium 400t). Registering the tiny dusts with their
  bolts follows the slice-9/12 pattern (a row's output is registered with
  its input family) and unblocks the rod/wire/ring/nugget rows that read
  the same outputs.
- **Why it fits the tier:** same `machines` shape as slices 6–13 — item
  registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_bolt`, wait 60 ticks, assert readout **6,000 FE** (eu 2 × 200
  = 400 EU) and **2** `aluminum_tiny_dust`, bolt consumed; every new bolt
  and tiny dust give-accepted; `SELFTEST=material` (extended) inverts it
  to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 14 — the plain bolts, their tiny dusts and the bolt → tiny-dust rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.13**.

**The gap it closes.** Slice 13's `## Next slice`: *"register the jar's 10
plain `<mat>_bolt` items … and the 10 `<mat>_tiny_dust` items their rows
output, and carry the bolt → tiny-dust rows"*. Class `content`, tier
`deep`; shape `machines` (item registrations plus generated rows), as
`horizon/docs/modpacks.md` asks.

### The jar inventory (Modern-Industrialization-2.5.12.jar, read directly)

- **10 plain `<mat>_bolt` items** (`assets/modern_industrialization/models/
  item/<mat>_bolt.json` and `textures/item/<mat>_bolt.png` each, lang key
  `item.modern_industrialization.<mat>_bolt` each; no other `_bolt` item,
  and the jar ships **no** `c:bolts` tag): aluminum, bronze, copper, gold,
  invar, iron, stainless_steel, steel, tin, titanium.
- **10 `materials/<mat>/macerator/bolt.json` rows**, each eu 2, one
  `<mat>_bolt` in, two `<mat>_tiny_dust` certain out, no chance output:
  200t aluminum, invar, iron, steel; 100t bronze, copper, gold, tin; 400t
  stainless_steel, titanium.
- The jar registers 54 `<mat>_tiny_dust` items in all; **only the 10 the
  bolt rows output are registered here** (aluminum, bronze, copper, gold,
  invar, iron, stainless_steel, steel, tin, titanium — each model/texture/
  lang in the jar, each `data/c/tags/item/tiny_dusts/<mat>.json` naming
  its tiny dust alone). The other 44 wait for the rows that produce them;
  no row in this slice outputs an unregistered item.
- None of the 20 items was registered before this slice (port grep: 0 hits
  for `_bolt`/`_tiny_dust` outside this prose).

**Counted honestly:** 10 new rows (181 → **191** macerator rows; 173 jar
files selected by `carry_recipes.py`), so **133 rows remain** by the notes'
324 denominator, gated on rods, wires, rings, nuggets and the other
machine families.

### What was built

| piece | where |
|---|---|
| 20 items: the 10 `<mat>_bolt` and 10 `<mat>_tiny_dust` items above — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`ITEMS`), `--check` green (92 of 1038 files written first run) |
| 10 `c:tiny_dusts/<mat>` tag files naming each tiny dust | `data/c/tags/item/tiny_dusts/…`, same generator (`TINY_DUST_MATERIALS`) |
| 10 new macerator rows (181 → **191**): eu 2, one bolt to two tiny dust certain, durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 173 jar files selected) |

**Hooks:** none added — registrations plus generated rows, as slices 5–13;
`cargo horizon-mod check` still counts **358 API items**, `Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-bolts.log`, exit **101**)

The two new tests plus the 191-row count, with nothing implemented:
**85 passed, 3 failed** — `an_aluminum_bolt_makes_two_aluminum_tiny_dust_for_exactly_400_eu`
(`left: None, right: Some(50)`), `the_bolt_rows_are_the_jars_rows`
(`aluminum_bolt_to_aluminum_tiny_dust is carried`), and the count
(`left: 181, right: 191` in `the_crushed_dust_rows_are_the_jars_rows`).

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-bolts.log` (also canonical `sdk-test.log`) | **88 passed**, 0 failed (86 + 2 new) |
| lints | `sdk-clippy-bolts.log`, `sdk-fmt-check-bolts.log` | exit 0, 0 warnings; `cargo fmt --check` clean |
| generators | `gen_materials.py` (92 of 1038 files written), `--check` green; `carry_recipes.py` (173 jar files selected) | exit 0 |
| check (source) | `sdk-check-src-bolts.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build-bolts.log`, `sdk-build2-bolts.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check-bolts.log` | **528,069 B**, SHA-256 `f953076183619e15afd2a8be3fc53d39fcd29593aeac7d87a292b4a76918247d`, **1240 entries**, `0.2.13 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-bolts.log` | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-bolts.log` (`verify-sdk-package.py`) | **1/1**, tests read 88 passed |
| in game | `e2e-bolts-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-707e0012be03`, `Compiling modern_industrialization (1 of 1)`, 0.2.13) |
| fail-capability | `e2e-bolts-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the macerator made 2 aluminum_tiny_dust from aluminum bolt for exactly 4000 FE, as it should`) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` —
all steps (this port's `AGENTS.md` scoped exception: the SDK path needs
the local `.horizon/sdk`, the wasm target and the SDK toolchain the
second box lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build, `CARGO_INCREMENTAL=0`, no `--target-dir`, `rm -f
Cargo.lock` before each build. The scene is headless; no visual claim.

### The in-game leg (quoted from `e2e-bolts-default.log`, leg AF)

```
== AF: slice 14's bolts and tiny dusts are accepted, and aluminum bolt runs for exactly 4000 FE ==
  give(aluminum_bolt) = {"given":1,"ok":true}
  give(aluminum_tiny_dust) = {"given":1,"ok":true}
  … (all 10 bolts and 10 tiny dusts give-accepted, each {"given":1,"ok":true}) …
  block(24,100,28) = modern_industrialization:electric_macerator
  slots(24,100,28) = 5
  set_energy(24,100,28) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,28: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7618
  readout FE = 6000 (expected 6000)
  aluminum_tiny_dust count = 2
  has(24,100,28) modern_industrialization:aluminum_bolt x0: ok
```

What the numbers prove: all 20 new items are registered (`ctl give`
accepts each, which 0.2.12 refused); one `aluminum_bolt` at 10,000 FE
finishes inside 60 ticks at exactly **6,000/32,000 FE** (400 EU = eu 2 ×
200 at the LV tier's 8 EU/t = 50 ticks), yields exactly **2**
`aluminum_tiny_dust`, and is consumed. Slices 1–13 legs run green in the
same pass. `SELFTEST=material` now inverts leg AF's aluminum assertion
(leg AF runs first in `material_legs`) and fails `EXIT:1` as required.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 10 `<mat>_bolt` items | **tested** — AF gives all 10 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, and unit-pinned as row inputs |
| the 10 `<mat>_tiny_dust` items | **tested** — AF gives all 10; registered with model/texture/lang/creative-tab entries and `c:tiny_dusts/<mat>` tags, and unit-pinned as row outputs; the jar's other 44 tiny dusts are **not ported** (no carried row outputs them yet) |
| bolt → tiny-dust rows (10) | **tested (1 of 10 in game)** — AF: aluminum bolt → exactly 2 aluminum_tiny_dust for exactly 4,000 FE; the other 9 are unit-pinned (`the_bolt_rows_are_the_jars_rows`: eu, per-material duration, 2 certain tiny dust out) |
| slices 1–13 (regression) | **tested** — the full default leg PASSes in the same run, material legs AE–W included |

### Deviations this slice introduces

1. **Nine of the 10 rows are unit-pinned, not crafted in game** — one
   generated shape, aluminum proves it in game with the exact FE (the same
   recorded shape as slices 6–13).
2. **Only 10 of the jar's 54 tiny dusts are registered** — exactly the
   outputs of the carried bolt rows; registering the rest now would ship
   items no row produces (they arrive with the rod/wire/ring/nugget rows).

## Next slice

From the coverage table above — *"133 rows remain, gated on rods, wires,
rings, nuggets and the other machine families"* (jar
`materials/<mat>/macerator/` family counts read directly: nugget 34, rod
16, ring 10, wire 10, curved_plate 10, large_plate 9, all of them
outputting `<mat>_tiny_dust`):

- **Family:** register the jar's 16 plain `<mat>_rod` items (aluminum,
  bronze, cadmium, copper, gold, he_mox, he_uranium, invar, iron, le_mox,
  le_uranium, stainless_steel, steel, tin, titanium, uranium — model/
  texture/lang each; the jar's `*_fuel_rod`/`cadmium_control_rod` items
  are not macerator inputs and stay out) **and** the 6 `<mat>_tiny_dust`
  items their rows additionally output (cadmium, he_mox, he_uranium,
  le_mox, le_uranium, uranium; the other ten exist from slice 14), and
  carry the `materials/<mat>/macerator/rod.json` rows (eu 2, one
  `c:rods/<mat>` rod → 4 `<mat>_tiny_dust` certain; aluminum/invar/iron/
  steel/uranium 200t, bronze/cadmium/copper/gold/tin 100t,
  stainless_steel/titanium 400t, he_mox/he_uranium/le_mox/le_uranium
  800t). Registering a row's output with its input family follows the
  slice-9/12/14 pattern.
- **Why it fits the tier:** same `machines` shape as slices 6–14 — item
  registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_rod`, wait 60 ticks, assert readout **6,000 FE** (eu 2 × 200
  = 400 EU) and **4** `aluminum_tiny_dust`, rod consumed; every new rod
  and tiny dust give-accepted; `SELFTEST=material` (extended) inverts it
  to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 15 — the plain rods, the six further tiny dusts and the rod → tiny-dust rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.14**.

**The gap it closes.** Slice 14's `## Next slice`: *"register the jar's 16
plain `<mat>_rod` items … and the 6 `<mat>_tiny_dust` items their rows
additionally output, and carry the rod → tiny-dust macerator rows"*. Class
`content`, tier `deep`; shape `machines` (item registrations plus generated
rows), as `horizon/docs/modpacks.md` asks.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **22 rod-family item models** (`assets/modern_industrialization/models/
  item/*_rod.json`, texture and lang key each): the **16 plain `<mat>_rod`**
  (aluminum, bronze, cadmium, copper, gold, he_mox, he_uranium, invar, iron,
  le_mox, le_uranium, stainless_steel, steel, tin, titanium, uranium — each
  `data/c/tags/item/rods/<mat>.json` naming its rod alone) and **6 excluded**:
  `he_mox_fuel_rod`, `he_uranium_fuel_rod`, `le_mox_fuel_rod`,
  `le_uranium_fuel_rod`, `uranium_fuel_rod` and `cadmium_control_rod`. The
  excluded six have no `materials/<mat>/macerator/rod.json` row (their rows
  are assembler/packer/centrifuge nuclear-recycling rows); the unit test
  asserts no carried row names a `*_fuel_rod`/`*_control_rod` input or id.
- **16 `materials/<mat>/macerator/rod.json` rows**, each eu 2, one
  `c:rods/<mat>` in, four `<mat>_tiny_dust` certain out, no chance output:
  200t aluminum, invar, iron, steel, uranium; 100t bronze, cadmium, copper,
  gold, tin; 400t stainless_steel, titanium; 800t he_mox, he_uranium,
  le_mox, le_uranium.
- The jar registers **54** `<mat>_tiny_dust` items in all; slice 14
  registered the 10 the bolt rows output. This slice registers the **6
  further tiny dusts the rod rows output** (cadmium, he_mox, he_uranium,
  le_mox, le_uranium, uranium — model/texture/lang and
  `data/c/tags/item/tiny_dusts/<mat>.json` naming each alone), so **16 of
  54** tiny dusts are now registered and **no carried row outputs an
  unregistered item**. The other 38 wait for the rows that produce them
  (wires, rings, nuggets, curved/large plates).
- None of the 22 new items was registered before this slice.

**Counted honestly:** 16 new rows (191 → **207** macerator rows; 189 jar
files selected by `carry_recipes.py`), so **117 rows remain** by the notes'
324 denominator (324 − 207; the jar holds 300 macerator-recipe JSON files
on disk by slice 6's count), gated on wires, rings, nuggets, curved/large
plates and the other machine families.

### What was built

| piece | where |
|---|---|
| 22 items: the 16 `<mat>_rod` and 6 `<mat>_tiny_dust` items above — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`ITEMS`), `--check` green (112 of 1148 files written first run) |
| 16 `c:rods/<mat>` and 6 further `c:tiny_dusts/<mat>` tag files naming each item | `data/c/tags/item/rods/…`, `data/c/tags/item/tiny_dusts/…`, same generator (`ROD_MATERIALS`, extended `TINY_DUST_MATERIALS`) |
| 16 new macerator rows (191 → **207**): eu 2, one rod to four tiny dust certain, durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED` + `TAG_ITEMS`; 189 jar files selected) |

**Hooks:** none added — registrations plus generated rows, as slices 5–14;
`cargo horizon-mod check` still counts **358 API items**, `Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-rods.log`, exit **101**)

The two new tests plus the 207-row count, with nothing implemented:
**87 passed, 3 failed** — `an_aluminum_rod_makes_four_aluminum_tiny_dust_for_exactly_400_eu`
(`left: None, right: Some(50)`), `the_rod_rows_are_the_jars_rows`
(`aluminum_rod_to_aluminum_tiny_dust is carried`), and the count
(`left: 191, right: 207` in `the_crushed_dust_rows_are_the_jars_rows`).
(The first red attempt ran the slot runner from the campaign root and only
proved `could not find Cargo.toml`; it was replaced by this run, and the
log was overwritten with the corrected invocation from the port dir.)

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-rods.log` (also canonical `sdk-test.log`) | **90 passed**, 0 failed (88 + 2 new) |
| lints | `sdk-clippy-rods.log`, `sdk-fmt-check-rods.log` | exit 0, 0 warnings; `cargo fmt --check` clean |
| generators | `gen_materials.py` (112 of 1148 files written), `--check` green; `carry_recipes.py` (189 jar files selected) | exit 0 |
| check (source) | `sdk-check-src-rods.log` | exit 0, `Made for 11cd443`, 358 API items |
| build 1 + 2 | `sdk-build-rods.log`, `sdk-build2-rods.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` |
| package | `sdk-check-rods.log` | **562,189 B**, SHA-256 `4fd7444b26b0d63a5404f73006910874423e9b9d54c04d6c6f5ef56f206cdb7a`, **1350 entries**, `0.2.14 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-rods.log` | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-rods.log` (`verify-sdk-package.py`, run from the campaign root) | **1/1**, tests read 90 passed |
| in game | `e2e-rods-default.log` | **PASS** + `EXIT:0` (launcher build `native-11cd443-5a2ecefbd1e3`, `Compiling modern_industrialization (1 of 1)`, version 0.2.14) |
| fail-capability | `e2e-rods-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the macerator made 4 aluminum_tiny_dust from aluminum rod for exactly 4000 FE, as it should`) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` —
all steps (this port's `AGENTS.md` scoped exception: the SDK path needs
the local `.horizon/sdk`, the wasm target and the SDK toolchain the
second box lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no `--target-dir`,
`rm -f Cargo.lock` before each build. The slot steps ran from the port
directory (`../tools/build-slot.sh run … --port ports/modern_industrialization`),
which is what puts `cargo` in the port. The scene is headless; no visual
claim is made.

### The in-game leg (quoted from `e2e-rods-default.log`, leg AG)

```
== AG: slice 15's rods and new tiny dusts are accepted, and aluminum rod runs for exactly 4000 FE ==
  give(aluminum_rod) = {"given":1,"ok":true}
  give(bronze_rod) = {"given":1,"ok":true}
  … (all 16 rods and the 6 new tiny dusts give-accepted, each {"given":1,"ok":true}) …
  give(uranium_tiny_dust) = {"given":1,"ok":true}
  block(24,100,32) = modern_industrialization:electric_macerator
  slots(24,100,32) = 5
  set_energy(24,100,32) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,32: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7691
  readout FE = 6000 (expected 6000)
  aluminum_tiny_dust count = 4
  has(24,100,32) modern_industrialization:aluminum_rod x0: ok
```

What the numbers prove: all 22 new items are registered (`ctl give`
accepts each, which 0.2.13 refused); one `aluminum_rod` at 10,000 FE
finishes inside 60 ticks at exactly **6,000/32,000 FE** (400 EU = eu 2 ×
200 at the LV tier's 8 EU/t = 50 ticks), yields exactly **4**
`aluminum_tiny_dust`, and is consumed. Slices 1–14 legs run green in the
same pass. `SELFTEST=material` now inverts leg AG's aluminum assertion
(leg AG runs first in `material_legs`) and fails `EXIT:1` as required.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 16 `<mat>_rod` items | **tested** — AG gives all 16 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, `c:rods/<mat>` tags, and unit-pinned as row inputs |
| the 6 new `<mat>_tiny_dust` items | **tested** — AG gives all 6; registered with model/texture/lang/creative-tab entries and `c:tiny_dusts/<mat>` tags, and unit-pinned as row outputs; 38 of the jar's 54 tiny dusts are **not ported** (no carried row outputs them yet) |
| rod → tiny-dust rows (16) | **tested (1 of 16 in game)** — AG: aluminum rod → exactly 4 aluminum_tiny_dust for exactly 4,000 FE; the other 15 are unit-pinned (`the_rod_rows_are_the_jars_rows`: eu, per-material duration, 4 certain tiny dust out) |
| `*_fuel_rod` (5) and `cadmium_control_rod` | **not registered — correctly absent** — jar items with no macerator rod row (assembler/packer/centrifuge nuclear rows instead); unit-asserted absent from every carried row's inputs and id |
| slices 1–14 (regression) | **tested** — the full default leg PASSes in the same run, material legs AF–W included |

### Deviations this slice introduces

1. **Fifteen of the 16 rows are unit-pinned, not crafted in game** — one
   generated shape, aluminum proves it in game with the exact FE (the same
   recorded shape as slices 6–14).
2. **Only 16 of the jar's 54 tiny dusts are registered** — exactly the
   outputs of the carried bolt and rod rows; registering the rest now
   would ship items no row produces (they arrive with the
   wire/ring/nugget/curved-plate/large-plate rows).
3. **Changelog 0.2.14:** the 16 plain rods and 6 further tiny dusts are
   registered (with `c:rods`/`c:tiny_dusts` tags) and their 16 macerator
   rows carried (207 macerator rows, 209 jar rows with the coke oven's
   two); package description updated to match.

## Next slice

From the coverage table above — *"117 rows remain, gated on wires, rings,
nuggets, curved/large plates and the other machine families"* (jar
`materials/<mat>/macerator/` family counts read directly: nugget 34,
ring 10, wire 10, curved_plate 10, large_plate 9, all of them outputting
`<mat>_tiny_dust`):

- **Family:** register the jar's 10 plain `<mat>_wire` items that have a
  macerator wire row (aluminum, annealed_copper, copper, cupronickel,
  electrum, kanthal, platinum, silver, superconductor, tin — model/
  texture/lang each; the jar's `*_me_wire`, `*_fine_wire` and `me_wire`
  items have no macerator wire row and stay out) **and** the 7
  `<mat>_tiny_dust` items their rows additionally output (annealed_copper,
  cupronickel, electrum, kanthal, platinum, silver, superconductor; the
  aluminum, copper and tin tiny dusts exist from slices 14–15), and carry
  the `materials/<mat>/macerator/wire.json` rows (eu 2, one `<mat>_wire`
  → 4 `<mat>_tiny_dust` certain; aluminum/platinum 200t,
  annealed_copper/copper/cupronickel/electrum/silver/tin 100t,
  kanthal/superconductor 400t). The wire rows take the wire item directly
  (no tag input in the jar), unlike the rod rows' `c:rods/<mat>` tags.
- **Why it fits the tier:** same `machines` shape as slices 6–15 — item
  registrations plus generated rows, no new hook; registering a row's
  output with its input family follows the slice-9/12/14/15 pattern.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_wire`, wait 60 ticks, assert readout **6,000 FE** (eu 2 × 200
  = 400 EU) and **4** `aluminum_tiny_dust`, wire consumed; every new wire
  and tiny dust give-accepted; `SELFTEST=material` (extended) inverts it
  to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 16 — no vanilla smelting table ships: runtime-loaded smelting rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.15**.

**The finding (CodeRabbit major on PR #1929, quoted):** *"Remove the
Minecraft smelting table from this release. The archive carries 67
smelting-conversion rows with cooking times (cobblestone to stone, raw
iron to iron ingot are vanilla results). MOD-POLICY treats recipe tables
copied from Minecraft as Mojang data… Read the recipes at runtime from
the player's own files. Then publish and stage a new archive."*

**Verification verdict — the finding is correct.** The provenance
inventory (`smelting-provenance.log`, read from the pre-fix table) counted
**70** `MachineRecipe` rows in `src/furnace_recipes.rs`: **67**
vanilla-converted rows (`// minecraft/recipe/…`, every row duration 200)
and **3** jar rows (`// jar materials/{iron,copper,gold}/smelting/
dust_to_ingot_smelting.json`). The bot's 67 is exact. Runtime access at
this pin is present: `Host::recipes_of_type(SMELTING_KIND)` with
`SMELTING_KIND = "minecraft:smelting"` (`src/runtime.rs:4851`,
`src/lib.rs:1016`), the typed `Recipe` result/cooking-time fields, and
the plain ingredient read from the loaded recipe file and cross-checked
against the typed ingredient's candidates — the same pattern
`smithingtemplateviewer` proved at this pin. No `blocked(...)` was
needed.

### What changed

| piece | where |
|---|---|
| Generator no longer converts vanilla files: it emits only the jar's 3 MI dust-to-ingot rows and says so in its header; `--check` green (`matches (3 rows)`) | `tools/carry_furnace_recipes.py`, `src/furnace_recipes.rs` (70 → **3** rows; `grep -c 'minecraft:smelting'` = 0, `grep -c '// minecraft/recipe/'` = 0, `grep -c '// jar materials/'` = 3, in source and in the package — `smelting-grep.log` and e2e leg V0) |
| Pure conversion of loaded records: a record converts only as a `minecraft:smelting` row with a plain item ingredient, a non-empty counted result and a positive cooking time, at upstream's eu 2 for the loaded ticks. **Precedence:** a carried row wins over a loaded row for the same input (a datapack row for `iron_dust` never shadows the jar's dust row); among loaded rows the first per input wins | `runtime::furnace_rows_to_add`, `runtime::LoadedSmelting` |
| Glue loads `recipes_of_type("minecraft:smelting")` once on first in-world use and merges the converted rows under the carried table in a leaked `'static` table (the tick takes `&'static [MachineRecipe]`); an empty load is not cached, so the first in-world use loads the real table | `src/lib.rs` `furnace_table` / `loaded_smelting` |

**Deviation:** a datapack `/reload` that changes smelting recipes is
picked up only on restart (the merged table is cached for the session);
upstream reads its live recipe manager. Tag/list/predicate ingredients
still do not convert, exactly as the shipped table never carried them.

### Red proof

`sdk-test-red-smelting.log` (exit **101**): the new runtime tests with
`LoadedSmelting`/`SMELTING_KIND`/`furnace_rows_to_add` unimplemented —
16 `E0425`/`E0422` errors. (An intermediate glue compile,
`sdk-test-smelting2.log`, failed on two missing `&` at the
`be_recipe_with` call sites and was fixed before the green run.)

### Green (final tree; respawn recount)

The prior agent died after unit-green. Inspection before redoing
anything: the fmt/clippy/source-check/build logs (04:57–05:00) postdate
the final code (04:50) and were kept — the rebuild below reproduced the
05:00 package byte-for-byte, confirming them; the unit log (04:44)
predated the 04:50 fmt pass and was **rerun**; build 2, package check,
fits, verify, launcher and both e2e legs were missing and were run.

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-smelting.log` (also canonical `sdk-test.log`) | **92 passed**, 0 failed (90 + net 2: three new smelting tests — `the_carried_furnace_table_holds_only_the_jars_dust_rows`, `a_loaded_row_runs_for_its_loaded_cooking_time_not_a_carried_one`, `furnace_rows_to_add_admits_only_plain_smelting_rows_the_carried_table_lacks` — minus slice 5's vanilla-table test) |
| lints / format | `sdk-clippy-smelting.log`, `sdk-fmt-check-smelting.log` | exit 0, 0 warnings; clean (kept from the prior agent, postdating the final code) |
| generator | `carry_furnace_recipes.py --check` | `matches (3 rows)`, exit 0 |
| check (source) | `sdk-check-src-smelting.log` | exit 0, `Made for 11cd443`, 376 API items (kept, as above) |
| build 1 + 2 | `sdk-build-smelting.log`, `sdk-build2-smelting.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-smelting.log` | **565,327 B**, SHA-256 `308a060dd92b044cfbbb215bed1a7a5053a3538247a5d79edd6a9d40e497995f`, **1350 entries**, `0.2.15 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-smelting.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-smelting.log` | **1/1** (tests read 92 passed) |
| launcher | `launcher-build-smelting.log` | `native-11cd443-a0b29c6dd62e`, `Compiling modern_industrialization (1 of 1)`, 0.2.15 |
| in game | `e2e-smelting-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-smelting-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1`
— **all** steps (test, fmt, clippy, check, build, fits, launcher, e2e:
this port's `AGENTS.md` scoped exception, the SDK path needs the local
`.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no `--target-dir`.
The scene is headless; no visual claim is made.

### In game (quoted from `e2e-smelting-default.log`)

```
== V0: the shipped furnace table carries no vanilla-conversion block ==
  src/furnace_recipes.rs: vanilla-conversion rows=0 jar dust rows=3
  modern_industrialization.hmod src/furnace_recipes.rs: vanilla-conversion rows=0 jar dust rows=3
== V: the bronze furnace on steam — two runtime-loaded smelting rows, 400 mB each ==
  modern_industrialization:bronze_furnace at -4,100,4: 16000/20000 FE (1600 EU, 1600/2000 mB steam), …
  has(-4,100,4) minecraft:stone x1: ok
  has(-4,100,4) minecraft:cobblestone x0: ok
  modern_industrialization:bronze_furnace at -4,100,-8: 16000/20000 FE (1600 EU, 1600/2000 mB steam), …
  has(-4,100,-8) minecraft:iron_ingot x1: ok
== AZ: the bronze furnace smelts a runtime-loaded vanilla row — one cobblestone to one stone for exactly 400 mB ==
  stone count = 1
== X: the bronze furnace smelts iron dust to an iron ingot for exactly 400 mB ==
  has(16,100,-4) minecraft:iron_ingot x1: ok
  has(16,100,-4) modern_industrialization:iron_dust x0: ok
```

Cobblestone→stone and raw iron→iron ingot both run on **runtime-loaded**
rows at exactly 400 mB (200 ticks × eu 2, the loaded cooking times);
the MI dust→ingot row (X) still runs from the carried table; slices
1–15 legs (macerator legs AF/AG included) pass in the same run.
`SELFTEST=material` now inverts the AZ loaded-smelting assertion first:

```
== SELFTEST=material: only the material legs run, with the AZ loaded-smelting assertion inverted first ==
FAIL: SELFTEST flipped: the bronze furnace smelted cobblestone to stone from the runtime-loaded row for exactly 400 mB, as it should
EXIT:1
```

### Coverage

| family | state |
|---|---|
| vanilla smelting conversion (was 67 shipped rows) | **removed from the package; tested at runtime** — 0 shipped rows (V0 grep, source and package); cobblestone→stone (V, AZ) and raw iron→iron ingot (V) crafted from loaded rows at the loaded 200 ticks / exactly 400 mB; conversion rules unit-pinned (plain-only, kind, positive ticks, carried-wins and first-loaded precedence) |
| MI dust→ingot rows (3 carried) | **tested** — iron in game (X, exactly 400 mB); copper/gold unit-pinned by the carried-table test |
| tag-ingredient smelting rows | **not ported** — unchanged from slices 5/6: loaded records with a tag/list ingredient have no plain item and do not convert |

**Changelog 0.2.15:** no vanilla smelting table ships any more — the 67
Mojang-data conversion rows are gone from the package; the bronze
furnace reads the player's own `minecraft:smelting` recipes at runtime
and merges them under the jar's three carried dust-to-ingot rows.

## Next slice

From slice 15's `## Next slice` (the recorded queue behind this fix) —
*"117 rows remain, gated on wires, rings, nuggets, curved/large plates
and the other machine families"* (jar `materials/<mat>/macerator/`
family counts: nugget 34, ring 10, wire 10, curved_plate 10,
large_plate 9, all outputting `<mat>_tiny_dust`):

- **Family:** register the jar's 10 plain `<mat>_wire` items that have a
  macerator wire row (aluminum, annealed_copper, copper, cupronickel,
  electrum, kanthal, platinum, silver, superconductor, tin) **and** the
  7 `<mat>_tiny_dust` items their rows additionally output
  (annealed_copper, cupronickel, electrum, kanthal, platinum, silver,
  superconductor), and carry the `materials/<mat>/macerator/wire.json`
  rows (eu 2, one `<mat>_wire` → 4 `<mat>_tiny_dust` certain;
  aluminum/platinum 200t, annealed_copper/copper/cupronickel/electrum/
  silver/tin 100t, kanthal/superconductor 400t). The wire rows take the
  wire item directly (no tag input in the jar), unlike the rod rows'
  `c:rods/<mat>` tags.
- **Why it fits the tier:** same `machines` shape as slices 6–15 — item
  registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_wire`, wait 60 ticks, assert readout **6,000 FE** (eu 2 ×
  200 = 400 EU) and **4** `aluminum_tiny_dust`, wire consumed; every new
  wire and tiny dust give-accepted; `SELFTEST=material` (extended)
  inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 17 — the plain wires, the seven further tiny dusts and the wire → tiny-dust rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.16**.

**The gap it closes.** Slice 16's `## Next slice` (slice 15's queued gap):
*"register the jar's 10 plain `<mat>_wire` items … and the 7
`<mat>_tiny_dust` items their rows additionally output, and carry the
`materials/<mat>/macerator/wire.json` rows"*. Class `content`, tier
`deep`; shape `machines` (item registrations plus generated rows), as
`horizon/docs/modpacks.md` asks.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly, respawn-verified)

- **10 `materials/<mat>/macerator/wire.json` rows**, each eu 2, one
  `<mat>_wire` in (the item itself, no tag), four `<mat>_tiny_dust`
  certain out, no chance output: 200t aluminum, platinum; 100t
  annealed_copper, copper, cupronickel, electrum, silver, tin; 400t
  kanthal, superconductor.
- **10 plain `<mat>_wire` items** (item model/texture/lang each):
  aluminum, annealed_copper, copper, cupronickel, electrum, kanthal,
  platinum, silver, superconductor, tin. The jar's other wire-named
  item models stay out: the 16 coloured `*_me_wire` plus plain
  `me_wire`, the 3 `*_fine_wire` (copper, electrum, platinum),
  `cupronickel_wire_magnetic` and the two wiremill blocks — none has a
  macerator wire row; the unit test asserts no carried row names a
  `*_me_wire`/`me_wire`/`*_fine_wire` input or id.
- The jar registers **54** `<mat>_tiny_dust` items; slices 14–15
  registered 16. This slice registers the **7 further tiny dusts the
  wire rows output** (annealed_copper, cupronickel, electrum, kanthal,
  platinum, silver, superconductor — model/texture/lang and
  `data/c/tags/item/tiny_dusts/<mat>.json` naming each alone), so
  **23 of 54** tiny dusts are registered and **no carried row outputs
  an unregistered item**. The other 31 wait for the rows that produce
  them (nuggets, curved/large plates and the rest).
- None of the 17 new items was registered before this slice.

**Counted honestly:** 10 new rows (207 → **217** macerator rows; 199
jar files selected by `carry_recipes.py`; 219 jar rows with the coke
oven's two), so **107 rows remain** by the notes' 324 denominator
(324 − 217), gated on rings, nuggets, curved/large plates and the
other machine families.

### What was built

| piece | where |
|---|---|
| 17 items: the 10 `<mat>_wire` and 7 `<mat>_tiny_dust` items above — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`WIRE_ITEMS`, extended `TINY_DUST_MATERIALS`; 77 of 1223 files written first run, `--check` green) |
| 7 further `c:tiny_dusts/<mat>` tag files naming each new tiny dust | `data/c/tags/item/tiny_dusts/…`, same generator |
| 10 new macerator rows (207 → **217**): eu 2, one wire to four tiny dust certain, durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 199 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

**Hooks:** none added — registrations plus generated rows, as slices
5–16; `cargo horizon-mod check` still counts **376 API items**,
`Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-wires.log`, exit **101**)

The two new wire tests plus the 217-row count, with nothing
implemented: **91 passed, 3 failed** —
`an_aluminum_wire_makes_four_aluminum_tiny_dust_for_exactly_400_eu`
(`assertion left == right failed: 400 EU at the LV tier's 8 EU/t,
left: None, right: Some(50)`), `the_wire_rows_are_the_jars_rows`
(`aluminum_wire_to_aluminum_tiny_dust is carried`), and the count
(`left: 207, right: 217` in `the_crushed_dust_rows_are_the_jars_rows`).

### Green (final tree; respawn recount)

The prior agent died after unit-green but before packaging: the
manifest already said 0.2.16 while the delivered `.hmod` was still
the published 0.2.15 bytes (`565327 B`, `308a060d…`), and
`sdk-fmt-check-wires.log` (06:27) was a failing diff (exit 1) over
the generated wire rows. Inspection kept the valid red/gen/test/
clippy logs; this session ran `cargo fmt` (write), then reran test,
clippy and fmt-check on the formatted tree (the 06:21/06:22 logs
predated the format pass), and ran every later leg. The first
launcher attempt exited 10 (`A native build or cache cleanup is
running` — another agent's native-build held the launcher lock);
the retry below is green.

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-wires.log` (also canonical `sdk-test.log`) | **94 passed**, 0 failed (92 + 2 new) |
| lints / format | `sdk-clippy-wires.log`, `sdk-fmt-write-wires.log`, `sdk-fmt-check-wires.log` | exit 0, 0 warnings; fmt-check clean after the write |
| generators | `gen-materials-wires.log` (77 of 1223 files written), `wires-gen-check.log` (`gen_materials.py --check` exit 0; `carry_recipes.py` 199 jar files selected, 10 wire rows; `carry_furnace_recipes.py --check` `matches (3 rows)`) | exit 0 |
| check (source) | `sdk-check-src-wires.log` | exit 0, `Made for 11cd443`, 376 API items |
| build 1 + 2 | `sdk-build-wires.log`, `sdk-build2-wires.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-wires.log` | **593,351 B**, SHA-256 `cf75276ae38138d36383b5e599ba55cdc6b9181dd00e5e280bda7ece008ffd37`, **1425 entries**, `0.2.16 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-wires.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-wires.log` (`verify-sdk-package.py`, run from the campaign root) | **1/1**, tests read 94 passed |
| launcher | `launcher-build-wires.log` | `native-11cd443-751f5c589cd5`, `Compiling modern_industrialization (1 of 1)`, 0.2.16 |
| in game | `e2e-wires-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-wires-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every build/test/check/e2e step ran through
`ports/tools/build-slot.sh` with `BUILD_LOCAL=1` — **all** steps
(test, fmt, clippy, check, build, fits, launcher, e2e: this port's
`AGENTS.md` scoped exception, the SDK path needs the local
`.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no
`--target-dir`. The delivered `.hmod` in the port root is the
byte-identical build output above. The scene is headless; no visual
claim is made.

### The in-game leg (quoted from `e2e-wires-default.log`, leg AH)

```
== AH: slice 17's wires and new tiny dusts are accepted, and aluminum wire runs for exactly 4000 FE ==
  give(aluminum_wire) = {"given":1,"ok":true}
  give(annealed_copper_wire) = {"given":1,"ok":true}
  … (all 10 wires and the 7 new tiny dusts give-accepted, each {"given":1,"ok":true}) …
  give(superconductor_tiny_dust) = {"given":1,"ok":true}
  block(24,100,40) = modern_industrialization:electric_macerator
  slots(24,100,40) = 5
  set_energy(24,100,40) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,40: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7753
  readout FE = 6000 (expected 6000)
  aluminum_tiny_dust count = 4
  has(24,100,40) modern_industrialization:aluminum_wire x0: ok
```

What the numbers prove: all 17 new items are registered (`ctl give`
accepts each, which 0.2.15 refused); one `aluminum_wire` at
10,000 FE finishes inside the 60-tick wait at exactly
**6,000/32,000 FE** (400 EU = eu 2 × 200 at the LV tier's 8 EU/t =
50 ticks), yields exactly **4** `aluminum_tiny_dust`, and is
consumed. Slices 1–16 legs run green in the same pass, smelting legs
V/AZ/X included (V0: `vanilla-conversion rows=0 jar dust rows=3` in
source and package; AZ cobblestone→stone and X iron dust→ingot at
exactly 400 mB). `SELFTEST=material` now inverts leg AH's aluminum
assertion first (leg AH runs first in `material_legs`) and fails
`EXIT:1` as required:

```
== SELFTEST=material: only the material legs run, with the AH aluminum-wire assertion inverted first ==
  SELFTEST: expecting the aluminum wire to have made no aluminum tiny dust (this must fail)
FAIL: SELFTEST flipped: the macerator made 4 aluminum_tiny_dust from aluminum wire for exactly 4000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 10 `<mat>_wire` items | **tested** — AH gives all 10 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, and unit-pinned as row inputs |
| the 7 new `<mat>_tiny_dust` items | **tested** — AH gives all 7; registered with model/texture/lang/creative-tab entries and `c:tiny_dusts/<mat>` tags, and unit-pinned as row outputs; 31 of the jar's 54 tiny dusts are **not ported** (no carried row outputs them yet) |
| wire → tiny-dust rows (10) | **tested (1 of 10 in game)** — AH: aluminum wire → exactly 4 aluminum_tiny_dust for exactly 4,000 FE, wire consumed; the other 9 are unit-pinned (`the_wire_rows_are_the_jars_rows`: eu, per-material duration, 4 certain tiny dust out) |
| `*_me_wire` (16 coloured + plain), `*_fine_wire` (3), `cupronickel_wire_magnetic`, the wiremills | **not registered — correctly absent** — jar items/blocks with no macerator wire row (AE2/me and wiremill routes instead); unit-asserted absent from every carried row's inputs and id |
| slices 1–16 (regression) | **tested** — the full default leg PASSes in the same run, material legs AH–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **Nine of the 10 rows are unit-pinned, not crafted in game** —
   one generated shape, aluminum proves it in game with the exact FE
   (the same recorded shape as slices 6–16).
2. **Only 23 of the jar's 54 tiny dusts are registered** — exactly
   the outputs of the carried bolt, rod and wire rows; registering
   the rest now would ship items no row produces (they arrive with
   the nugget/curved-plate/large-plate rows).
3. **Changelog 0.2.16:** the 10 plain wires and 7 further tiny dusts
   are registered (with `c:tiny_dusts` tags) and their 10 macerator
   rows carried (217 macerator rows, 219 jar rows with the coke
   oven's two); package description updated to match.

## Next slice

From the coverage table above — *"107 rows remain, gated on rings,
nuggets, curved/large plates and the other machine families"* (jar
`materials/<mat>/macerator/` family counts read directly: nugget 34,
ring 10, curved_plate 10, large_plate 9, all of them outputting
`<mat>_tiny_dust` or `<mat>_dust`):

- **Family:** register the jar's 10 plain `<mat>_ring` items
  (aluminum, bronze, copper, gold, invar, iron, stainless_steel,
  steel, tin, titanium — model/texture/lang each) and carry the
  `materials/<mat>/macerator/ring.json` rows (eu 2, one `<mat>_ring`
  → 4 `<mat>_tiny_dust` certain; aluminum/invar/iron/steel 200t,
  bronze/copper/gold/tin 100t, stainless_steel/titanium 400t). The
  ring rows take the ring item directly (no tag input in the jar),
  and all 10 outputs are already registered from slice 14's bolt
  set, so no new tiny dusts land with this slice.
- **Why it fits the tier:** same `machines` shape as slices 6–17 —
  item registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert
  one `aluminum_ring`, wait 60 ticks, assert readout **6,000 FE**
  (eu 2 × 200 = 400 EU) and **4** `aluminum_tiny_dust`, ring
  consumed; every new ring give-accepted; `SELFTEST=material`
  (extended, ring leg first in `material_legs`) inverts it to
  `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 18 — the plain rings and the ring → tiny-dust rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.17**.

**The gap it closes.** Slice 17's `## Next slice`:
*"Register the jar's 10 plain `<mat>_ring` items … and carry the
`materials/<mat>/macerator/ring.json` rows"*. Class `content`, tier
`deep`; shape `machines` (item registrations plus generated rows), as
`horizon/docs/modpacks.md` asks.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **10 `materials/<mat>/macerator/ring.json` rows**, each eu 2, one
  `<mat>_ring` in (the item itself, no tag), four `<mat>_tiny_dust`
  certain out, no chance output: 200t aluminum, invar, iron, steel;
  100t bronze, copper, gold, tin; 400t stainless_steel, titanium.
  Verified myself against the brief's list — the jar's list is exactly
  these 10 (artifact wins; no discrepancy found).
- **10 plain `<mat>_ring` items** (aluminum, bronze, copper, gold,
  invar, iron, stainless_steel, steel, tin, titanium; item
  model/texture/lang each in the jar). These are **all** the jar's
  ring-like item ids — no other `*_ring` item exists to exclude (the
  compressor/craft/forge-hammer `ring.json` files are recipes that
  *produce* these same items, not new items).
- All 10 tiny-dust outputs were **already registered from slice 14**
  (aluminum, bronze, copper, gold, invar, iron, stainless_steel,
  steel, tin, titanium — each with its `c:tiny_dusts/<mat>` tag), so
  no new tiny dust lands with this slice and no carried row outputs
  an unregistered item. The jar registers 54 tiny dusts; 23 of 54
  remain registered. The jar ships no `c:rings` tag.
- None of the 10 ring items was registered before this slice.

**Counted honestly:** 10 new rows (217 → **227** macerator rows; 209
jar files selected by `carry_recipes.py`; 229 jar rows with the coke
oven's two), so **97 rows remain** by the notes' 324 denominator
(324 − 227), gated on nuggets (34), curved plates (10), large plates
(9) and the other machine families.

### What was built

| piece | where |
|---|---|
| 10 items: the 10 `<mat>_ring` items above — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`RING_ITEMS` entries in `ITEMS`; 42 of 1263 files written first run, `--check` green) |
| 10 new macerator rows (217 → **227**): eu 2, one ring to four tiny dust certain, durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 209 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

**Hooks:** none added — registrations plus generated rows, as slices
6–17.

### The red proof (verbatim, `sdk-test-red-rings.log`, exit **101**)

The two new ring tests plus the 227-row count, with nothing
implemented: **93 passed, 3 failed** —
`an_aluminum_ring_makes_four_aluminum_tiny_dust_for_exactly_400_eu`
(`assertion left == right failed: 400 EU at the LV tier's 8 EU/t,
left: None, right: Some(50)`), `the_ring_rows_are_the_jars_rows`
(`aluminum_ring_to_aluminum_tiny_dust is carried`), and the count
(`left: 217, right: 227` in `the_crushed_dust_rows_are_the_jars_rows`).
(One earlier invocation from the campaign root exited 101 with
`could not find Cargo.toml` — wrong working directory, overwritten by
the proper red run from the port directory.)

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-rings.log` (also canonical `sdk-test.log`) | **96 passed**, 0 failed (94 + 2 new) |
| lints / format | `sdk-clippy-rings.log`, `sdk-fmt-rings.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `gen-materials-rings.log` (42 of 1263 files written), `rings-gen-check.log` (`gen_materials.py --check` exit 0; `carry_recipes.py` 209 jar files selected, 10 ring rows; `carry_furnace_recipes.py --check` `matches (3 rows)`) | exit 0 |
| check (source) | `sdk-build-rings.log` | exit 0, `Made for 11cd443`, 376 API items |
| build 1 + 2 | `sdk-build-rings.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-rings.log` | **606,632 B**, SHA-256 `c28d0c7ead25ab970939d8bf52dd4f45774e6e3b1a2971cc13595e1044008f7e`, **1465 entries**, `0.2.17 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-rings.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-rings.log` (`verify-sdk-package.py`, run from the campaign root) | **1/1**, tests read 96 passed |
| launcher | `launcher-build-rings.log` | `native-11cd443-5bbdf9a406c4`, `Compiling modern_industrialization (1 of 1)`, 0.2.17 |
| in game | `e2e-rings-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-rings-selftest.log` | **FAIL** + `EXIT:1` |

Every build/test/check/e2e step ran through
`ports/tools/build-slot.sh` with `BUILD_LOCAL=1` — **all** steps
(test, fmt, clippy, check, build, fits, launcher, e2e: this port's
`AGENTS.md` scoped exception, the SDK path needs the local
`.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no
`--target-dir`, invoked from the port directory for cargo steps so
cargo runs in the port. The delivered `.hmod` in the port root is the
byte-identical build output above. The scene is headless; no visual
claim is made.

### The in-game leg (quoted from `e2e-rings-default.log`, leg AI)

```
== AI: slice 18's rings are accepted, and aluminum ring runs for exactly 4000 FE ==
  give(aluminum_ring) = {"given":1,"ok":true}
  give(bronze_ring) = {"given":1,"ok":true}
  … (all 10 rings give-accepted, each {"given":1,"ok":true}) …
  give(titanium_ring) = {"given":1,"ok":true}
  block(24,100,44) = modern_industrialization:electric_macerator
  slots(24,100,44) = 5
  set_energy(24,100,44) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,44: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7679
  readout FE = 6000 (expected 6000)
  aluminum_tiny_dust count = 4
  has(24,100,44) modern_industrialization:aluminum_ring x0: ok
```

What the numbers prove: all 10 new items are registered (`ctl give`
accepts each, which 0.2.16 refused); one `aluminum_ring` at
10,000 FE finishes inside the 60-tick wait at exactly
**6,000/32,000 FE** (400 EU = eu 2 × 200 at the LV tier's 8 EU/t =
50 ticks), yields exactly **4** `aluminum_tiny_dust`, and is
consumed. Slices 1–17 legs run green in the same pass, smelting legs
V/AZ/X included (V0: `vanilla-conversion rows=0 jar dust rows=3` in
source and package; AZ cobblestone→stone and X iron dust→ingot at
exactly 400 mB). `SELFTEST=material` now inverts leg AI's aluminum
assertion first (leg AI runs first in `material_legs`) and fails
`EXIT:1` as required:

```
== SELFTEST=material: only the material legs run, with the AI aluminum-ring assertion inverted first ==
  SELFTEST: expecting the aluminum ring to have made no aluminum tiny dust (this must fail)
FAIL: SELFTEST flipped: the macerator made 4 aluminum_tiny_dust from aluminum ring for exactly 4000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 10 `<mat>_ring` items | **tested** — AI gives all 10 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, and unit-pinned as row inputs |
| ring → tiny-dust rows (10) | **tested (1 of 10 in game)** — AI: aluminum ring → exactly 4 aluminum_tiny_dust for exactly 4,000 FE, ring consumed; the other 9 are unit-pinned (`the_ring_rows_are_the_jars_rows`: eu, per-material duration, 4 certain tiny dust out) |
| other ring-like ids | **none to exclude** — verified: the jar's ring-like item ids are exactly these 10; the compressor/craft/forge-hammer `ring.json` recipes produce the same items and are not macerator rows |
| slices 1–17 (regression) | **tested** — the full default leg PASSes in the same run, material legs AI–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **Nine of the 10 rows are unit-pinned, not crafted in game** —
   one generated shape, aluminum proves it in game with the exact FE
   (the same recorded shape as slices 6–17).
2. **No new tiny dusts** — all 10 ring outputs already existed from
   slice 14; registering the jar's other 31 tiny dusts now would
   ship items no carried row produces (they arrive with the nugget
   rows).
3. **Changelog 0.2.17:** the 10 plain rings are registered and their
   10 macerator rows carried (227 macerator rows, 229 jar rows with
   the coke oven's two); package description updated to match.

## Next slice

From the coverage table above — *"97 rows remain, gated on nuggets,
curved/large plates and the other machine families"* (jar
`materials/<mat>/macerator/` family counts read directly: nugget 34,
curved_plate 10, large_plate 9):

- **Family:** register the jar's nugget items and carry the 34
  `materials/<mat>/macerator/nugget.json` rows (eu 2, one
  `c:nuggets/<mat>` → 1 `<mat>_tiny_dust` certain; durations
  aluminum/iron/steel/uranium/chromium/lead/nickel/platinum 200t,
  annealed_copper/antimony/battery_alloy/bronze/copper/cupronickel/
  electrum/gold/silicon/silver/tin/uranium_238 100t, beryllium/
  kanthal/stainless_steel/superconductor/titanium 400t, he_mox/
  he_uranium/iridium/le_mox/le_uranium/plutonium/tungsten/
  uranium_235 800t — re-verify from the jar). The nugget rows take
  the `c:nuggets/<mat>` tag (each jar tag names the MI nugget alone;
  the iron/gold tag contents must be verified — vanilla nuggets are
  the likely members). 12 of their tiny-dust outputs are not yet
  registered (antimony, battery_alloy, beryllium, chromium, iridium,
  lead, nickel, plutonium, silicon, tungsten, uranium_235,
  uranium_238) and land with this slice (23 → 35 of 54 tiny dusts).
- **Why it fits the tier:** same `machines` shape as slices 6–18 —
  item registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert
  one aluminum nugget (`c:nuggets/aluminum`), wait 60 ticks, assert
  readout **6,000 FE** (eu 2 × 200 = 400 EU) and **1**
  `aluminum_tiny_dust`, nugget consumed; every new nugget and tiny
  dust give-accepted; `SELFTEST=material` (extended, nugget leg
  first in `material_legs`) inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 19 — the nuggets, the twelve further tiny dusts and the nugget → tiny-dust rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.18**.

**The gap it closes.** Slice 18's `## Next slice`:
*"Register the jar's nugget items and carry the 34
`materials/<mat>/macerator/nugget.json` rows … iron/gold tag contents
to verify … 12 tiny-dust outputs are not yet registered … (23 → 35 of
54)"*. Class `content`, tier `deep`; shape `machines` (item
registrations plus generated rows), as
`horizon/docs/modpacks.md` asks.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **34 `materials/<mat>/macerator/nugget.json` rows**, each eu 2, one
  `c:nuggets/<mat>` in, one `<mat>_tiny_dust` certain out, no chance
  output: 200t aluminum, chromium, invar, iron, lead, nickel,
  platinum, steel, uranium; 100t annealed_copper, antimony,
  battery_alloy, bronze, copper, cupronickel, electrum, gold,
  silicon, silver, tin, uranium_238; 400t beryllium, kanthal,
  stainless_steel, superconductor, titanium; 800t he_mox,
  he_uranium, iridium, le_mox, le_uranium, plutonium, tungsten,
  uranium_235. Verified myself against the brief's list — the jar's
  list is exactly these 34 (artifact wins; no discrepancy found).
- **32 MI `<mat>_nugget` items** (aluminum, annealed_copper,
  antimony, battery_alloy, beryllium, bronze, chromium, copper,
  cupronickel, electrum, he_mox, he_uranium, invar, iridium, kanthal,
  le_mox, le_uranium, lead, nickel, platinum, plutonium, silicon,
  silver, stainless_steel, steel, superconductor, tin, titanium,
  tungsten, uranium, uranium_235, uranium_238; item model, texture
  and lang key each in the jar). The jar's
  `data/c/tags/item/nuggets/<mat>.json` names each MI nugget alone
  (32 files), and its aggregate `c:nuggets.json` lists those 32
  sub-tags.
- **Iron/gold verdict (measured):** the jar registers **no** MI
  `iron_nugget` or `gold_nugget` — no item model, texture or lang
  key — and ships **no** `c:nuggets/iron` or `c:nuggets/gold` tag, nor
  either in the aggregate. The vanilla 26.3 prepared resources'
  `data/minecraft/tags/item/metal_nuggets.json` lists exactly
  `minecraft:copper_nugget`, `minecraft:iron_nugget` and
  `minecraft:gold_nugget`. So the iron and gold nugget rows take the
  **vanilla** nuggets and no MI iron/gold nugget is registered. The
  copper row takes the MI `copper_nugget`: the jar registers that
  item and its `c:nuggets/copper` tag names it alone (the vanilla
  copper nugget that 26.3 has is not in the jar's tag).
- **12 new tiny dusts**, registered with their first consuming
  (nugget) row: antimony, battery_alloy, beryllium, chromium,
  iridium, lead, nickel, plutonium, silicon, tungsten, uranium_235,
  uranium_238 (item model, texture and lang key each in the jar).
  The other 22 nugget-row tiny-dust outputs were already registered
  (slices 14/15/17), so **35 of the jar's 54** tiny dusts are now
  registered (the 35th beyond the nugget outputs is cadmium, from
  slice 15, which has no nugget row) and no carried row outputs an
  unregistered item.

**Counted honestly:** 34 new rows (227 → **261** macerator rows; 243
jar files selected by `carry_recipes.py`; 263 jar rows with the coke
oven's two), so **63 rows remain** by the notes' 324 denominator
(324 − 261), gated on curved plates (10), large plates (9), drill
heads (7), blades (6), rotors (6) and the other machine families
(jar `materials/<mat>/macerator/` family counts read directly).

### What was built

| piece | where |
|---|---|
| 44 items: the 32 `<mat>_nugget` items and the 12 new `<mat>_tiny_dust` items above — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`NUGGET_MATERIALS` tags; 222 of 1483 files written first run, `--check` green) |
| 44 tags: `c:nuggets/<mat>` for the 32 MI nuggets and `c:tiny_dusts/<mat>` for the 12 new tiny dusts (the aggregate `c:nuggets.json` is not generated, as for the plate/gear/rod/tiny-dust families) | `data/c/tags/item/…` — written by `tools/gen_materials.py` |
| 34 new macerator rows (227 → **261**): eu 2, one nugget to one tiny dust certain, durations per material above; iron/gold inputs are the vanilla `minecraft:iron_nugget`/`minecraft:gold_nugget` | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED` + `TAG_ITEMS`; 243 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

**Hooks:** none added — registrations plus generated rows, as slices
6–18.

### The red proof (verbatim, `sdk-test-red-nuggets.log`, exit **101**)

The two new nugget tests plus the 261-row count, with nothing
implemented: **95 passed, 3 failed** —
`an_aluminum_nugget_makes_one_aluminum_tiny_dust_for_exactly_400_eu`
(`assertion left == right failed: 400 EU at the LV tier's 8 EU/t,
left: None, right: Some(50)`),
`the_nugget_rows_are_the_jars_rows`
(`modern_industrialization:aluminum_nugget_to_aluminum_tiny_dust is
carried`), and the count (`left: 227, right: 261` in
`the_crushed_dust_rows_are_the_jars_rows`). 98 tests in all (96
through slice 18 + 2 new).

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-nuggets.log` (also canonical `sdk-test.log`) | **98 passed**, 0 failed (96 + 2 new) |
| lints / format | `sdk-clippy-nuggets.log`, `sdk-fmt-nuggets.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `gen-materials-nuggets.log` (222 of 1483 files written), `nuggets-gen-check.log` (`gen_materials.py --check` exit 0; `carry_recipes.py` 243 jar files selected, 34 nugget rows; `carry_furnace_recipes.py --check` `matches (3 rows)`) | exit 0 |
| check (source) | `sdk-build-nuggets.log` | exit 0, `Made for 11cd443`, 376 API items |
| build 1 + 2 | `sdk-build-nuggets.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-nuggets.log` | **674,309 B**, SHA-256 `8bd16a9df91ee96c81092c12d6a59cd851fd688376aac233a33121279dd8f617`, **1685 entries**, `0.2.18 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-nuggets.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-nuggets.log` (`verify-sdk-package.py`, run from the campaign root) | **1/1**, tests read 98 passed |
| launcher | `launcher-build-nuggets.log` | `native-11cd443-401a784cd000`, `Compiling modern_industrialization (1 of 1)`, 0.2.18 |
| in game | `e2e-nuggets-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-nuggets-selftest.log` | **FAIL** + `EXIT:1` |

Every build/test/check/e2e step ran through
`ports/tools/build-slot.sh` with `BUILD_LOCAL=1` — **all** steps
(fmt, test, clippy, check, build, fits, launcher, e2e: this port's
`AGENTS.md` scoped exception, the SDK path needs the local
`.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no
`--target-dir`, invoked from the port directory for cargo steps so
cargo runs in the port. (The first clippy invocation compiled clean
inside its slot — `released slot 1 (exit 0)` — and then exited 2 on a
transient syntax error in the concurrently edited runner script; the
rerun above is clean. The scene is headless; no visual claim is
made.)

### The in-game leg (quoted from `e2e-nuggets-default.log`, leg AJ)

```
== AJ: slice 19's nuggets and new tiny dusts are accepted, and aluminum nugget runs for exactly 4000 FE ==
  give(aluminum_nugget) = {"given":1,"ok":true}
  give(annealed_copper_nugget) = {"given":1,"ok":true}
  … (all 32 MI nuggets and all 12 new tiny dusts give-accepted, each {"given":1,"ok":true}) …
  give(uranium_238_tiny_dust) = {"given":1,"ok":true}
  block(24,100,48) = modern_industrialization:electric_macerator
  slots(24,100,48) = 5
  set_energy(24,100,48) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,48: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7862
  readout FE = 6000 (expected 6000)
  aluminum_tiny_dust count = 1
  has(24,100,48) modern_industrialization:aluminum_nugget x0: ok
```

What the numbers prove: all 44 new items are registered (`ctl give`
accepts each, which 0.2.17 refused); one `aluminum_nugget` at
10,000 FE finishes inside the 60-tick wait at exactly
**6,000/32,000 FE** (400 EU = eu 2 × 200 at the LV tier's 8 EU/t =
50 ticks), yields exactly **1** `aluminum_tiny_dust`, and is
consumed. Slices 1–18 legs run green in the same pass, smelting legs
V/AZ/X included (V0: `vanilla-conversion rows=0 jar dust rows=3` in
source and package; AZ cobblestone→stone and X iron dust→iron ingot
at exactly 400 mB). `SELFTEST=material` now inverts leg AJ's
aluminum assertion first (leg AJ runs first in `material_legs`) and
fails `EXIT:1` as required:

```
== SELFTEST=material: only the material legs run, with the AJ aluminum-nugget assertion inverted first ==
  SELFTEST: expecting the aluminum nugget to have made no aluminum tiny dust (this must fail)
FAIL: SELFTEST flipped: the macerator made 1 aluminum_tiny_dust from aluminum nugget for exactly 4000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 32 MI `<mat>_nugget` items | **tested** — AJ gives all 32 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries and `c:nuggets/<mat>` tags, and unit-pinned as row inputs |
| nugget → tiny-dust rows (34) | **tested (1 of 34 in game)** — AJ: aluminum nugget → exactly 1 aluminum_tiny_dust for exactly 4,000 FE, nugget consumed; the other 33 are unit-pinned (`the_nugget_rows_are_the_jars_rows`: eu, per-material duration, 1 certain tiny dust out) |
| iron/gold nugget rows | **tested (unit-pinned)** — no MI iron/gold nugget exists in the jar to register; their rows take `minecraft:iron_nugget`/`minecraft:gold_nugget` and are pinned as such, with an assertion that no carried row names an MI iron/gold nugget |
| the 12 new `<mat>_tiny_dust` items | **tested** — AJ gives all 12; each is the output of its nugget row, registered with its first consuming row |
| the jar's other 19 tiny dusts (54 − 35) | **not ported** — no carried row outputs them yet; they arrive with the rows that produce them |
| slices 1–18 (regression) | **tested** — the full default leg PASSes in the same run, material legs AJ–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **33 of the 34 rows are unit-pinned, not crafted in game** —
   one generated shape, aluminum proves it in game with the exact FE
   (the same recorded shape as slices 6–18).
2. **Copper follows the jar tag.** 26.3 has a vanilla
   `minecraft:copper_nugget`, but the jar's `c:nuggets/copper` tag
   names only the MI `copper_nugget` (measured above), so the copper
   row takes the MI item alone; adding the vanilla nugget as a
   second variant would be an invention beyond the jar's row.
3. **No aggregate `c:nuggets.json`** — the per-material tags are
   generated, as for the plate/gear/rod/tiny-dust families; the
   jar's aggregate is a list of those sub-tags.
4. **Changelog 0.2.18:** the 32 MI nuggets and the 12 tiny dusts
   their rows output are registered and their 34 macerator rows
   carried (261 macerator rows, 263 jar rows with the coke oven's
   two); package description updated to match.

## Next slice

From the coverage table above — *"63 rows remain, gated on curved
plates, large plates, drill heads, blades, rotors and the other
machine families"* (jar `materials/<mat>/macerator/` family counts
read directly: curved_plate 10, large_plate 9, drill_head 7, blade
6, rotor 6):

- **Family:** register the jar's 10 plain `<mat>_curved_plate` items
  (aluminum, battery_alloy, bronze, copper, gold, iridium,
  stainless_steel, steel, tin, titanium — item model, texture and
  lang key each in the jar; re-verify from the jar) and carry the 10
  `materials/<mat>/macerator/curved_plate.json` rows (eu 2, one
  `<mat>_curved_plate` → 1 `<mat>_dust` certain; aluminum/steel
  200t, battery_alloy/bronze/copper/gold/tin 100t,
  stainless_steel/titanium 400t, iridium 800t — re-verify from the
  jar). Every curved-plate dust output is already registered (all
  ten dusts exist from slice 9), so no new dust lands here.
- **Why it fits the tier:** same `machines` shape as slices 6–19 —
  item registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert
  one `aluminum_curved_plate`, wait 60 ticks, assert readout
  **6,000 FE** (eu 2 × 200 = 400 EU), **1** `aluminum_dust`, plate
  consumed; every curved plate give-accepted; `SELFTEST=material`
  (extended, curved-plate leg first in `material_legs`) inverts it
  to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 20 — the curved plates and the curved-plate → dust rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.19**.

**The gap it closes.** Slice 19's `## Next slice`: *"Curved plates: register the jar's 10
`<mat>_curved_plate` items … and carry the 10 `materials/<mat>/macerator/curved_plate.json`
rows"*. Class `content`, tier `deep`; shape `machines` (item registrations plus generated
rows, no new hook), as slices 6–19.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **10 `materials/<mat>/macerator/curved_plate.json` rows**, each eu 2, one
  `<mat>_curved_plate` in, one `<mat>_dust` certain out, no chance output; durations:
  aluminum 200, battery_alloy 100, bronze 100, copper 100, gold 100, iridium 800,
  stainless_steel 400, steel 200, tin 100, titanium 400 ticks (re-read from the jar at
  recording time; identical to the brief's pointer).
- **10 plain `<mat>_curved_plate` items** for exactly those materials.
- **The 11th curved-plate item, `blastproof_alloy_curved_plate`, stays out**: it has an
  item model/texture/lang key but no macerator row and no `blastproof_alloy_dust`, so no
  row is invented for it (the slice-11/12 pattern for row-less items).
- **Every dust output already exists** (all ten dusts from slice 9), so no new dust lands here.

### What was built

| piece | where |
|---|---|
| 10 `<mat>_curved_plate` items — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`CURVED_PLATE_MATERIALS`; 42 of 1523 files written) |
| 10 new macerator rows (261 → **271**): eu 2, one curved plate to one dust certain, durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 253 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

### The red proof (verbatim, `sdk-test-red-curvedplates.log`, exit **101**)

```
assertion `left == right` failed: 400 EU at the LV tier's 8 EU/t
  left: None
 right: Some(50)
test result: FAILED. 97 passed; 3 failed
```

Failures: `an_aluminum_curved_plate_makes_one_aluminum_dust_for_exactly_400_eu`,
`the_curved_plate_rows_are_the_jars_rows` (and the count pin
`the_crushed_dust_rows_are_the_jars_rows`). The bench `None` vs `Some(50)` is the TDD red
for the family.

### Green

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-curvedplates.log` (also canonical `sdk-test.log`) | **100 passed**, 0 failed (98 + 2 new) |
| lints / format | `sdk-clippy-curvedplates.log`, `sdk-fmt-curvedplates.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `gen-materials-curvedplates.log` (42 of 1523 files written), `curvedplates-gen-check.log` (`gen_materials.py --check` exit 0, 10 curved plates; `carry_recipes.py` 253 jar files selected; `carry_furnace_recipes.py --check` `matches (3 rows)`) | exit 0 |
| check (source) | `sdk-build-curvedplates.log` | exit 0, `Made for 11cd443`, 376 API items |
| build 1 + 2 | `sdk-build-curvedplates.log` | **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-curvedplates.log` | **691,275 B**, SHA-256 `07896b69e251349aa37f17f937a8ebcc27afc1c165e0fb7ef90055288f07e0be`, **1725 entries**, `0.2.19 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-curvedplates.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-curvedplates.log` (`verify-sdk-package.py`, run from the campaign root) | **1/1**, tests read 100 passed |
| launcher | `launcher-build-curvedplates.log` | `native-11cd443-5895db3a94a3`, `Compiling modern_industrialization (1 of 1)`, 0.2.19 |
| in game | `e2e-curvedplates-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-curvedplates-selftest.log` | **FAIL** + `EXIT:1` |

Every SDK step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` (this port's
`AGENTS.md` scoped exception: the SDK path needs `.horizon/sdk`, the
`wasm32-unknown-unknown` target and the SDK toolchain, which the second box does not have).
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` for check/fits. `CARGO_INCREMENTAL=0`,
no `--target-dir`, no private slot directory.

**Respawn note (2026-12-11).** The predecessor died on a provider error after the ladder,
package (17:40) and launcher build (17:54, exit 0) and left
`e2e-curvedplates-default.log` ending `EXIT:127`. Diagnosed from the log tail: line 13 is
`_: line 10: /home/adlf/Desktop/all_the_mods_10_rust_rewrite/tools/e2e.sh: No such file or
directory` — the attempt passed the bare relative `tools/e2e.sh`, which the guard resolved
at the campaign root, where no such file exists. The working invocation (as in slice 19's
leg, whose log line 3 reads `bash ports/modern_industrialization/tools/e2e.sh`) is
`bash ports/modern_industrialization/tools/e2e.sh` from the campaign root, under
`build-slot.sh e2e --job sdk-mi --port ports/modern_industrialization` with the
launcher-game env exported. No source, package or launcher rebuild was needed (tree
sources all predate the 17:40 package; the launcher game at 17:54 already carries 0.2.19),
so the verified ladder was not redone; only the two game legs were re-run. The leg is
headless; this port has no screenshot oracle, so no visual claim is made.

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 10 plain `<mat>_curved_plate` items | **tested** — AK gives all 10 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, and unit-pinned as row inputs |
| curved-plate → dust rows (10) | **tested (1 of 10 in game)** — AK: aluminum curved plate → exactly 1 aluminum_dust for exactly 4,000 FE, plate consumed; the other 9 are unit-pinned (`the_curved_plate_rows_are_the_jars_rows`: eu, per-material duration, 1 certain dust out) |
| `blastproof_alloy_curved_plate` | **not ported** — no jar macerator row and no dust exists; unit-pinned as absent from every carried row's inputs |
| slices 1–19 (regression) | **tested** — the full default leg PASSes in the same run, material legs AK–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **9 of the 10 rows are unit-pinned, not crafted in game** — one generated shape,
   aluminum proves it in game with the exact FE (the same recorded shape as slices 6–19).
2. **Changelog 0.2.19:** the 10 curved plates are registered and their 10 macerator rows
   carried (271 macerator rows, 273 jar rows with the coke oven's two; 53 of the jar's 324
   macerator rows remain); package description updated to match.

## Next slice

From the coverage table above — *"53 rows remain, gated on large plates, drill heads,
blades, rotors and the other machine families"* (jar `materials/<mat>/macerator/` family
counts read directly at recording time: large_plate 9, drill_head 7, blade 6, rotor 6):

- **Family:** register the jar's 9 plain `<mat>_large_plate` items that have a macerator
  row (aluminum, carbon, diamond, invar, iron, stainless_steel, steel, titanium,
  tungsten — re-verify from the jar) and carry the 9 `materials/<mat>/macerator/large_plate.json`
  rows (eu 2, one `<mat>_large_plate` → **4** `<mat>_dust` certain; aluminum/invar/iron/
  steel 200t, carbon 100t, stainless_steel/titanium 400t, diamond/tungsten 800t — read
  directly from jar 2.5.12 at recording time). The jar's 11 large-plate item files include
  `blastproof_alloy_large_plate` and `nuclear_alloy_large_plate`, which have no macerator
  row and stay out. Every large-plate dust output is already registered (`carbon_dust`
  from slice 12, the rest from slices 6/9), so no new dust lands here.
- **Why it fits the tier:** same `machines` shape as slices 6–20 — item registrations
  plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_large_plate`, wait 60 ticks, assert readout **6,000 FE** (eu 2 × 200 = 400 EU),
  **4** `aluminum_dust`, plate consumed; every large plate give-accepted;
  `SELFTEST=material` (extended, large-plate leg first in `material_legs`) inverts it to
  `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 21 — the large plates and the large-plate → dust rows (2026-12-11)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.20**.

**The gap it closes.** Slice 20's `## Next slice`: *"register the jar's 9 plain
`<mat>_large_plate` items with a macerator row … and carry the 9
`materials/<mat>/macerator/large_plate.json` rows"*. Class `content`, tier
`deep`; shape `machines` (item registrations plus generated rows, no new
hook), as slices 6–20.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **9 `materials/<mat>/macerator/large_plate.json` rows**, each eu 2, one
  `<mat>_large_plate` in (the item itself, no tag), four `<mat>_dust`
  certain out, no chance output; durations: aluminum 200, carbon 100,
  diamond 800, invar 200, iron 200, stainless_steel 400, steel 200,
  titanium 400, tungsten 800 ticks (read from the jar JSON directly;
  identical to the brief's pointer — artifact wins, no discrepancy).
- **11 `<mat>_large_plate` item models** in the jar; the 9 above are
  registered. **`blastproof_alloy_large_plate` and
  `nuclear_alloy_large_plate` stay out**: each has a model/texture/lang key
  but no macerator row and no `<mat>_dust` item in the jar (no dust model),
  so no row is invented for them; the unit test asserts no carried row
  names either as an input.
- **Every dust output already exists in this port** (`carbon_dust` from
  slice 12, the rest from slices 6/9), so no new dust lands here and no
  carried row outputs an unregistered item.

**Counted honestly:** 9 new rows (271 → **280 macerator rows**; 262 jar
files selected by `carry_recipes.py`; 282 jar rows with the coke oven's
two), so **44 rows remain** by the notes' 324 denominator (324 − 280),
gated on drill heads (7), blades (6), rotors (6) and the other machine
families.

### What was built

| piece | where |
|---|---|
| 9 `<mat>_large_plate` items — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (38 of 1559 files written first run; `--check` green on the final tree) |
| 9 new macerator rows (271 → **280**): eu 2, one large plate to four dust certain, durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 262 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

**Hooks:** none added — registrations plus generated rows, as slices
6–20; `cargo horizon-mod check` still counts **376 API items**,
`Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-largeplates.log`, exit **101**)

The two new large-plate tests plus the 280-row count, with nothing
implemented: **99 passed, 3 failed** —
`an_aluminum_large_plate_makes_four_aluminum_dust_for_exactly_400_eu`
(`assertion left == right failed: 400 EU at the LV tier's 8 EU/t,
left: None, right: Some(50)`),
`the_large_plate_rows_are_the_jars_rows`
(`modern_industrialization:aluminum_large_plate_to_aluminum_dust is
carried`), and the count (`left: 271, right: 280` in
`the_crushed_dust_rows_are_the_jars_rows`). 102 tests in all (100 through
slice 20 + 2 new).

### Green (final tree; respawn recount)

The predecessor died after the unit/clippy/build ladder and the 0.2.19
package, before the package check, fits, verify, launcher and e2e legs,
and before recording Cargo's version. Inspection kept its red proof,
generator writes and generated rows (all verified against the jar above);
this session bumped `Cargo.toml` to 0.2.20 (the slice-20 pattern: the
manifest is the identity, Cargo tracks it) and reran test, clippy,
fmt-check, source check, both builds, package check, fits, verify,
launcher and both game legs on the final tree. The first two launcher
attempts exited 10 (`A native build or cache cleanup is running` —
another port's native build held the launcher's `.build.lock`; the retry
after it released is green). The game legs ran from the campaign root as
`bash ports/modern_industrialization/tools/e2e.sh` under
`build-slot.sh e2e` with the `launcher-game.sh env` exports — the bare
relative path is the slice-20 `EXIT:127` lesson.

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-largeplates.log` (also canonical `sdk-test.log`) | **102 passed**, 0 failed (100 + 2 new) |
| lints / format | `sdk-clippy-largeplates.log`, `sdk-fmt-check-largeplates.log` | exit 0, 0 warnings; fmt-check clean |
| generators | `gen-materials-largeplates.log` (38 of 1559 files written), `largeplates-gen-check.log` (`gen_materials.py --check` exit 0; `carry_recipes.py` 262 jar files selected; `carry_furnace_recipes.py --check` `matches (3 rows)`) | exit 0 |
| check (source) + build 1 + 2 | `sdk-build-largeplates.log` | exit 0, `Made for 11cd443`, 376 API items; builds **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-largeplates.log` | **706,470 B**, SHA-256 `9a601ffd6551af749f336ccac21550fcf0e3e1d73fe79acf6e38cf67828753e8`, **1761 entries**, `0.2.20 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-largeplates.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-largeplates.log` (`verify-sdk-package.py`, run from the campaign root) | **1/1**, tests read 102 passed |
| launcher | `launcher-build-largeplates.log` | `native-11cd443-8cf8be7ee24e`, `Compiling modern_industrialization (1 of 1)`, 0.2.20 |
| in game | `e2e-largeplates-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-largeplates-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1`
— **all** steps (test, fmt, clippy, check, build, fits, launcher, e2e:
this port's `AGENTS.md` scoped exception, the SDK path needs the local
`.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no `--target-dir`,
invoked from the port directory for cargo steps so cargo runs in the
port. The delivered `.hmod` in the port root is the byte-identical build
output above. The scene is headless; no visual claim is made.

### The in-game leg (quoted from `e2e-largeplates-default.log`, leg AL)

```
== AL: slice 21's large plates are accepted, and aluminum large plate runs for exactly 4000 FE ==
  give(aluminum_large_plate) = {"given":1,"ok":true}
  … (all 9 large plates give-accepted, each {"given":1,"ok":true}) …
  give(tungsten_large_plate) = {"given":1,"ok":true}
  block(24,100,56) = modern_industrialization:electric_macerator
  slots(24,100,56) = 5
  set_energy(24,100,56) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,56: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7582
  readout FE = 6000 (expected 6000)
  aluminum_dust count = 4
  has(24,100,56) modern_industrialization:aluminum_large_plate x0: ok
```

What the numbers prove: all 9 new items are registered (`ctl give`
accepts each, which 0.2.19 refused); one `aluminum_large_plate` at
10,000 FE finishes inside the 60-tick wait at exactly
**6,000/32,000 FE** (400 EU = eu 2 × 200 at the LV tier's 8 EU/t =
50 ticks), yields exactly **4** `aluminum_dust`, and is consumed.
Slices 1–20 legs run green in the same pass, smelting legs V/AZ/X
included (V0: `vanilla-conversion rows=0 jar dust rows=3` in source and
package; AZ cobblestone→stone and X iron dust→iron ingot at exactly
400 mB). `SELFTEST=material` now inverts leg AL's aluminum assertion
first (leg AL runs first in `material_legs`) and fails `EXIT:1` as
required:

```
== SELFTEST=material: only the material legs run, with the AL aluminum-large-plate assertion inverted first ==
  SELFTEST: expecting the aluminum large plate to have made no aluminum dust (this must fail)
FAIL: SELFTEST flipped: the macerator made 4 aluminum_dust from aluminum large plate for exactly 4000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 9 `<mat>_large_plate` items | **tested** — AL gives all 9 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, and unit-pinned as row inputs |
| large-plate → dust rows (9) | **tested (1 of 9 in game)** — AL: aluminum large plate → exactly 4 aluminum_dust for exactly 4,000 FE, plate consumed; the other 8 are unit-pinned (`the_large_plate_rows_are_the_jars_rows`: eu, per-material duration, 4 certain dust out) |
| `blastproof_alloy_large_plate`, `nuclear_alloy_large_plate` | **not registered — correctly absent** — jar items with a model/texture/lang key but no macerator row and no dust item in the jar; unit-asserted absent from every carried row's inputs |
| slices 1–20 (regression) | **tested** — the full default leg PASSes in the same run, material legs AL–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **Eight of the 9 rows are unit-pinned, not crafted in game** — one
   generated shape, aluminum proves it in game with the exact FE (the
   same recorded shape as slices 6–20).
2. **Changelog 0.2.20:** the 9 large plates are registered and their 9
   macerator rows carried (280 macerator rows, 282 jar rows with the
   coke oven's two); package description updated to match.

## Next slice

From the coverage table above — *"44 rows remain, gated on drill heads,
blades, rotors and the other machine families"* (jar
`materials/<mat>/macerator/` family counts read directly: drill_head 7,
blade 6, rotor 6):

- **Family:** register the jar's 7 plain `<mat>_drill_head` items
  (aluminum, bronze, copper, gold, stainless_steel, steel, titanium —
  item model, texture and lang key each in the jar; re-verify from the
  jar) and carry the 7 `materials/<mat>/macerator/drill_head.json` rows
  (eu 2, one `<mat>_drill_head` → 64 + 3 = 67 `<mat>_tiny_dust` certain,
  declared in the jar as two certain output entries of 64 and 3;
  aluminum/steel 200t, bronze/copper/gold 100t, stainless_steel/
  titanium 400t — read directly from jar 2.5.12). Every tiny-dust output
  is already registered (all seven from slice 14's bolt set), so no new
  dust lands here.
- **Why it fits the tier:** same `machines` shape as slices 6–21 — item
  registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_drill_head`, wait 60 ticks, assert readout **6,000 FE**
  (eu 2 × 200 = 400 EU), **67** `aluminum_tiny_dust`, drill head
  consumed; every drill head give-accepted; `SELFTEST=material`
  (extended, drill-head leg first in `material_legs`) inverts it to
  `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 22 — the drill heads and the drill-head → tiny dust rows (2026-12-12)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.21**.

**The gap it closes.** Slice 21's `## Next slice`: *"register the jar's 7
plain `<mat>_drill_head` items … and carry the 7
`materials/<mat>/macerator/drill_head.json` rows"*. Class `content`, tier
`deep`; shape `machines` (item registrations plus generated rows, no new
hook), as slices 6–21.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **7 `materials/<mat>/macerator/drill_head.json` rows**, each eu 2, one
  `<mat>_drill_head` in (the item itself, no tag), and **two certain output
  entries of the same item: 64 and 3 `<mat>_tiny_dust`** (67 in all, read
  directly from each row's output spec — the artefacts' 64 + 3 shape, not a
  trusted sum), no chance output; durations: aluminum 200, bronze 100,
  copper 100, gold 100, stainless_steel 400, steel 200, titanium 400 ticks
  (identical to the brief's pointer — artifact wins, no discrepancy).
- **7 `<mat>_drill_head` item models** in the jar, each with its texture
  and lang key; all 7 are registered. The jar ships **no `c:drill_heads`
  tag** (no tag file names any drill head), so none is declared here.
- **Every tiny-dust output already exists in this port** (all seven from
  slice 14's bolt set), so no new tiny dust lands here and no carried row
  outputs an unregistered item.

**Counted honestly:** 7 new rows (280 → **287 macerator rows**; 269 jar
files selected by `carry_recipes.py`; 289 jar rows with the coke oven's
two). Against the jar's **324** macerator-type files (read directly:
`type == modern_industrialization:macerator` over every recipe file,
compat and mixer files included), **269 files are selected and 55 files
remain** (blade 6, rotor 6, compat AE2/Create/Mekanism 16, coke and
lignite gems 2, terracotta brick dust and wood pulp 2, vanilla blue dye
and strings 2, mixer dyes 21). The earlier slices' "44 remain" subtracted
the *expanded carried rows* (280, tag variants counted per item) from the
324 *files* — two measures; both are now stated: 287 expanded rows carried
from 269 of the jar's 324 files.

### What was built

| piece | where |
|---|---|
| 7 `<mat>_drill_head` items — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (30 of 1587 files written first run; `--check` green on the final tree) |
| 7 new macerator rows (280 → **287**): eu 2, one drill head to 64 + 3 tiny dust certain (two output entries, as the jar declares), durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 269 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

**Hooks:** none added — registrations plus generated rows, as slices
6–21; `cargo horizon-mod check` still counts **376 API items**,
`Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-drillheads.log`, exit **101**)

The two new drill-head tests plus the 287-row count, with nothing
implemented: **101 passed, 3 failed** —
`an_aluminum_drill_head_makes_sixty_seven_tiny_dust_for_exactly_400_eu`
(`assertion left == right failed: 400 EU at the LV tier's 8 EU/t,
left: None, right: Some(50)`),
`the_drill_head_rows_are_the_jars_rows`
(`modern_industrialization:aluminum_drill_head_to_aluminum_tiny_dust is
carried`), and the count (`left: 280, right: 287` in
`the_crushed_dust_rows_are_the_jars_rows`). 104 tests in all (102 through
slice 21 + 2 new).

### Green (final tree)

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-drillheads.log` (also canonical `sdk-test.log`) | **104 passed**, 0 failed (102 + 2 new) |
| lints / format | `sdk-clippy-drillheads.log`, `sdk-fmt-check-drillheads.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `gen-materials-drillheads.log` (30 of 1587 files written), `drillheads-gen-check.log` (`gen_materials.py --check` exit 0; `carry_recipes.py` 269 jar files selected; `carry_furnace_recipes.py --check` `matches (3 rows)`) | exit 0 |
| check (source) + build 1 + 2 | `sdk-build-drillheads.log` | exit 0, `Made for 11cd443`, 376 API items; builds **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-drillheads.log` | **717,481 B**, SHA-256 `b5eed3c8e4e00ed4735cbac8e4552ddb16610a07c5ccfc63c2032528237059a6`, **1789 entries**, `0.2.21 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-drillheads.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| gate | `sdk-verify-drillheads.log` (`verify-sdk-package.py`, run from the campaign root) | **1/1**, tests read 104 passed |
| launcher | `launcher-build-drillheads.log` | `native-11cd443-603e2bca635b`, `Compiling modern_industrialization (1 of 1)`, 0.2.21 |
| in game | `e2e-drillheads-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-drillheads-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1`
— **all** steps (test, fmt, clippy, check, build, fits, launcher, e2e:
this port's `AGENTS.md` scoped exception, the SDK path needs the local
`.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no `--target-dir`,
invoked from the port directory for cargo steps so cargo runs in the
port. The delivered `.hmod` in the port root is the byte-identical build
output above. The game legs ran from the campaign root as
`bash ports/modern_industrialization/tools/e2e.sh` under
`build-slot.sh e2e` with the `launcher-game.sh env` exports — the bare
relative path is the slice-20 `EXIT:127` lesson. The scene is headless;
no visual claim is made.

### The in-game leg (quoted from `e2e-drillheads-default.log`, leg AM)

```
== AM: slice 22's drill heads are accepted, and aluminum drill head runs for exactly 4000 FE ==
  give(aluminum_drill_head) = {"given":1,"ok":true}
  … (all 7 drill heads give-accepted, each {"given":1,"ok":true}) …
  give(titanium_drill_head) = {"given":1,"ok":true}
  block(24,100,60) = modern_industrialization:electric_macerator
  slots(24,100,60) = 5
  set_energy(24,100,60) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,60: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7637
  readout FE = 6000 (expected 6000)
  aluminum_tiny_dust count = 67
  has(24,100,60) modern_industrialization:aluminum_drill_head x0: ok
```

What the numbers prove: all 7 new items are registered (`ctl give`
accepts each, which 0.2.20 refused); one `aluminum_drill_head` at
10,000 FE finishes inside the 60-tick wait at exactly
**6,000/32,000 FE** (400 EU = eu 2 × 200 at the LV tier's 8 EU/t =
50 ticks), yields exactly **67** `aluminum_tiny_dust` (the 64 entry
fills one output slot, the 3 entry the next — the summed count is
parsed, not assumed), and is consumed. Slices 1–21 legs run green in
the same pass, smelting legs V/AZ/X included. `SELFTEST=material` now
inverts leg AM's aluminum assertion first (leg AM runs first in
`material_legs`) and fails `EXIT:1` as required:

```
== SELFTEST=material: only the material legs run, with the AM aluminum-drill-head assertion inverted first ==
  SELFTEST: expecting the aluminum drill head to have made no aluminum tiny dust (this must fail)
FAIL: SELFTEST flipped: the macerator made 67 aluminum_tiny_dust from aluminum drill head for exactly 4000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 7 `<mat>_drill_head` items | **tested** — AM gives all 7 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, and unit-pinned as row inputs |
| drill-head → tiny dust rows (7) | **tested (1 of 7 in game)** — AM: aluminum drill head → exactly 67 aluminum_tiny_dust (64 + 3) for exactly 4,000 FE, drill head consumed; the other 6 are unit-pinned (`the_drill_head_rows_are_the_jars_rows`: eu, per-material duration, both output entries 64 and 3 certain) |
| slices 1–21 (regression) | **tested** — the full default leg PASSes in the same run, material legs AM–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **Six of the 7 rows are unit-pinned, not crafted in game** — one
   generated shape, aluminum proves it in game with the exact FE (the
   same recorded shape as slices 6–21).
2. **Changelog 0.2.21:** the 7 drill heads are registered and their 7
   macerator rows carried (287 macerator rows, 289 jar rows with the
   coke oven's two; 269 of the jar's 324 macerator files selected);
   package description updated to match.

## Next slice

From the coverage table above — *"55 jar files remain: blade 6, rotor 6,
compat 16, gems/wood/terracotta/vanilla 6, mixer dyes 21"* (jar
`materials/<mat>/macerator/` family counts read directly: blade 6,
rotor 6):

- **Family:** register the jar's 6 plain `<mat>_blade` items (aluminum,
  bronze, copper, stainless_steel, tin, titanium — each with item
  model, texture and lang key in the jar; re-verify from the jar) and
  carry the 6 `materials/<mat>/macerator/blade.json` rows (eu 2, one
  `<mat>_blade` → **5** `<mat>_tiny_dust` certain, one output entry;
  aluminum 200t, bronze/copper/tin 100t, stainless_steel/titanium 400t
  — read directly from jar 2.5.12). Every tiny-dust output already
  exists in this port (all six from slice 14), so no new dust lands
  here. `invar_rotary_blade` is a different jar item with no
  `<mat>_blade` macerator row and stays out.
- **Why it fits the tier:** same `machines` shape as slices 6–22 — item
  registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_blade`, wait 60 ticks, assert readout **6,000 FE**
  (eu 2 × 200 = 400 EU), **5** `aluminum_tiny_dust`, blade consumed;
  every blade give-accepted; `SELFTEST=material` (extended, blade leg
  first in `material_legs`) inverts it to `FAIL`/`EXIT:1`.

## Slice 23 — the blades and the blade → tiny dust rows (2026-12-12)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.22**.

**The gap it closes.** Slice 22's `## Next slice`: *"register the jar's 6
plain `<mat>_blade` items … and carry the 6
`materials/<mat>/macerator/blade.json` rows"*. Class `content`, tier
`deep`; shape `machines` (item registrations plus generated rows, no new
hook), as slices 6–22.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **6 `materials/<mat>/macerator/blade.json` rows**, each eu 2, one
  `<mat>_blade` in (the item itself, no tag), and **one certain output
  entry of 5 `<mat>_tiny_dust`**, no chance output; durations: aluminum
  200, bronze 100, copper 100, stainless_steel 400, tin 100, titanium
  400 ticks (identical to the brief's pointer — artifact wins, no
  discrepancy).
- **6 `<mat>_blade` item models** in the jar, each with its texture
  and lang key; all 6 are registered. The jar ships **no `c:blades`
  tag** (no tag file names any blade), so none is declared here.
  `invar_rotary_blade` is a different jar item with no blade macerator
  row and stays out (a unit test pins the absence).
- **Every tiny-dust output already exists in this port** (all six from
  slice 14's bolt set), so no new tiny dust lands here and no carried
  row outputs an unregistered item.

**Counted honestly:** 6 new rows (287 → **293 macerator rows**; 275 jar
files selected by `carry_recipes.py`; 295 jar rows with the coke oven's
two). Against the jar's **324** macerator-type files (read directly:
`type == modern_industrialization:macerator` over every recipe file,
compat and mixer files included), **275 files are selected and 49 files
remain** (rotor 6, compat AE2/Create/Mekanism 16, coke and lignite gems
2, terracotta brick dust and wood pulp 2, vanilla blue dye and strings
2, mixer dyes 21). Both measures are stated: 293 expanded rows carried
from 275 of the jar's 324 files.

### What was built

| piece | where |
|---|---|
| 6 `<mat>_blade` items — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (26 of 1611 files written first run; `--check` green on the final tree) |
| 6 new macerator rows (287 → **293**): eu 2, one blade to 5 tiny dust certain (one output entry, as the jar declares), durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 275 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

**Hooks:** none added — registrations plus generated rows, as slices
6–22; `cargo horizon-mod check` still counts **376 API items**,
`Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-blades.log`, exit **101**)

The two new blade tests plus the 293-row count, with nothing
implemented: **103 passed, 3 failed** —
`an_aluminum_blade_makes_five_tiny_dust_for_exactly_400_eu`
(`assertion left == right failed: 400 EU at the LV tier's 8 EU/t,
left: None, right: Some(50)`),
`the_blade_rows_are_the_jars_rows`
(`modern_industrialization:aluminum_blade_to_aluminum_tiny_dust is
carried`), and the count (`left: 287, right: 293` in
`the_crushed_dust_rows_are_the_jars_rows`). 106 tests in all (104
through slice 22 + 2 new).

### Green (final tree)

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-blades.log` (also canonical `sdk-test.log`) | **106 passed**, 0 failed (104 + 2 new) |
| lints / format | `sdk-clippy-blades.log`, `sdk-fmt-check-blades.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `gen-materials-blades.log` (26 of 1611 files written), `gen_materials.py --check` exit 0; `carry_recipes.py` 275 jar files selected; `carry_furnace_recipes.py --check` `matches (3 rows)` | exit 0 |
| check (source) + build 1 + 2 | `sdk-build-blades.log` | exit 0, `Made for 11cd443`, 376 API items; builds **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-blades.log` | **726,457 B**, SHA-256 `e021f02749bd4a89c15814102def4f677fb1bf0ffcc6d8d044d674dfabcb1df5`, **1813 entries**, `0.2.22 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-blades.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| launcher | `launcher-build-blades.log` | `native-11cd443-87d048279fff`, `Compiling modern_industrialization (1 of 1)`, 0.2.22 (one refusal first: another agent's native-build held the launcher lock; re-ran clean) |
| in game | `e2e-blades-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-blades-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1`
— **all** steps (test, fmt, clippy, check, build, fits, launcher, e2e:
this port's `AGENTS.md` scoped exception, the SDK path needs the local
`.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no `--target-dir`,
invoked from the port directory for cargo steps so cargo runs in the
port. The delivered `.hmod` in the port root is the byte-identical build
output above. The game legs ran from the campaign root as
`bash ports/modern_industrialization/tools/e2e.sh` under
`build-slot.sh e2e` with the `launcher-game.sh env` exports — the bare
relative path is the slice-20 `EXIT:127` lesson. The scene is headless;
no visual claim is made.

### The in-game leg (quoted from `e2e-blades-default.log`, leg AN)

```
== AN: slice 23's blades are accepted, and aluminum blade runs for exactly 4000 FE ==
  give(aluminum_blade) = {"given":1,"ok":true}
  … (all 6 blades give-accepted, each {"given":1,"ok":true}) …
  give(titanium_blade) = {"given":1,"ok":true}
  block(24,100,64) = modern_industrialization:electric_macerator
  slots(24,100,64) = 5
  set_energy(24,100,64) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,64: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7705
  readout FE = 6000 (expected 6000)
  aluminum_tiny_dust count = 5
  has(24,100,64) modern_industrialization:aluminum_blade x0: ok
```

What the numbers prove: all 6 new items are registered (`ctl give`
accepts each, which 0.2.21 refused); one `aluminum_blade` at 10,000 FE
finishes inside the 60-tick wait at exactly **6,000/32,000 FE**
(400 EU = eu 2 × 200, the jar's duration × eu, at the LV tier's 8 EU/t =
50 ticks), yields exactly **5** `aluminum_tiny_dust` (the jar's single
certain output entry), and is consumed. Slices 1–22 legs run green in
the same pass, smelting legs V/AZ/X included. `SELFTEST=material` now
inverts leg AN's aluminum assertion first (leg AN runs first in
`material_legs`) and fails `EXIT:1` as required:

```
== SELFTEST=material: only the material legs run, with the AN aluminum-blade assertion inverted first ==
  SELFTEST: expecting the aluminum blade to have made no aluminum tiny dust (this must fail)
FAIL: SELFTEST flipped: the macerator made 5 aluminum_tiny_dust from aluminum blade for exactly 4000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 6 `<mat>_blade` items | **tested** — AN gives all 6 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, and unit-pinned as row inputs |
| blade → tiny dust rows (6) | **tested (1 of 6 in game)** — AN: aluminum blade → exactly 5 aluminum_tiny_dust for exactly 4,000 FE, blade consumed; the other 5 are unit-pinned (`the_blade_rows_are_the_jars_rows`: eu, per-material duration, the single certain output entry of 5) |
| slices 1–22 (regression) | **tested** — the full default leg PASSes in the same run, material legs AN–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **Five of the 6 rows are unit-pinned, not crafted in game** — one
   generated shape, aluminum proves it in game with the exact FE (the
   same recorded shape as slices 6–22).
2. **Changelog 0.2.22:** the 6 blades are registered and their 6
   macerator rows carried (293 macerator rows, 295 jar rows with the
   coke oven's two; 275 of the jar's 324 macerator files selected);
   package description updated to match.

## Next slice

From the coverage table above — *"49 jar files remain: rotor 6, compat
16, gems/wood/terracotta/vanilla 6, mixer dyes 21"* (jar
`materials/<mat>/macerator/` family counts read directly: rotor 6,
verified from jar 2.5.12 for this proposal):

- **Family:** register the jar's 6 plain `<mat>_rotor` items (aluminum,
  bronze, copper, stainless_steel, tin, titanium — each with item
  model, texture and lang key in the jar; re-verify from the jar) and
  carry the 6 `materials/<mat>/macerator/rotor.json` rows (eu 2, one
  `<mat>_rotor` → **3** `<mat>_dust` certain, one output entry;
  aluminum 200t, bronze/copper/tin 100t, stainless_steel/titanium
  400t — read directly from jar 2.5.12 for this proposal). Every dust
  output already exists in this port (all six from slice 9), so no new
  dust lands here.
- **Why it fits the tier:** same `machines` shape as slices 6–23 — item
  registrations plus generated rows, no new hook.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `aluminum_rotor`, wait 60 ticks, assert readout **6,000 FE**
  (eu 2 × 200 = 400 EU), **3** `aluminum_dust`, rotor consumed; every
  rotor give-accepted; `SELFTEST=material` (extended, rotor leg first
  in `material_legs`) inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 24 — the rotors and the rotor → dust rows (2026-12-12)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.23**.

**The gap it closes.** Slice 23's `## Next slice`: *"register the jar's 6
plain `<mat>_rotor` items … and carry the 6
`materials/<mat>/macerator/rotor.json` rows"*. Class `content`, tier
`deep`; shape `machines` (item registrations plus generated rows, no new
hook), as slices 6–23.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **6 `materials/<mat>/macerator/rotor.json` rows**, each eu 2, one
  `<mat>_rotor` in (the item itself, no tag), and **one certain output
  entry of 3 `<mat>_dust`**, no chance output; durations: aluminum
  200, bronze 100, copper 100, stainless_steel 400, tin 100, titanium
  400 ticks (identical to the brief's pointer — artifact wins, no
  discrepancy).
- **6 `<mat>_rotor` item models** in the jar, each with its texture
  and lang key; all 6 are registered. The jar ships **no `c:rotors`
  tag** (no tag file names any rotor), so none is declared here.
- **Every dust output already exists in this port** (all six from
  slice 9), so no new dust lands here and no carried
  row outputs an unregistered item.

**Counted honestly:** 6 new rows (293 → **299 macerator rows**; 281 jar
files selected by `carry_recipes.py`; 301 jar rows with the coke oven's
two). Against the jar's **324** macerator-type files (read directly:
`type == modern_industrialization:macerator` over every recipe file,
compat and mixer files included), **281 files are selected and 43 files
remain** (compat AE2/Create/Mekanism 16, coke and lignite gems
2, terracotta brick dust and wood pulp 2, vanilla blue dye and strings
2, mixer dyes 21). Both measures are stated: 299 expanded rows carried
from 281 of the jar's 324 files.

### What was built

| piece | where |
|---|---|
| 6 `<mat>_rotor` items — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (26 of 1635 files written first run; `--check` green on the final tree) |
| 6 new macerator rows (293 → **299**): eu 2, one rotor to 3 dust certain (one output entry, as the jar declares), durations per material above | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 281 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

**Hooks:** none added — registrations plus generated rows, as slices
6–23; `cargo horizon-mod check` still counts **376 API items**,
`Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-rotors.log`, exit **101**)

The two new rotor tests plus the 299-row count, with nothing
implemented: **105 passed, 3 failed** —
`an_aluminum_rotor_makes_three_dust_for_exactly_400_eu`
(`assertion left == right failed: 400 EU at the LV tier's 8 EU/t,
left: None, right: Some(50)`),
`the_rotor_rows_are_the_jars_rows`
(`modern_industrialization:aluminum_rotor_to_aluminum_dust is
carried`), and the count (`left: 293, right: 299` in
`the_crushed_dust_rows_are_the_jars_rows`). 108 tests in all (106
through slice 23 + 2 new).

### Green (final tree)

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-rotors.log` (also canonical `sdk-test.log`) | **108 passed**, 0 failed (106 + 2 new) |
| lints / format | `sdk-clippy-rotors.log`, `sdk-ladder-rotors.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `gen-materials-rotors.log` (26 of 1635 files written), `gen_materials.py --check` exit 0; `carry_recipes.py` 281 jar files selected; `carry_furnace_recipes.py --check` `matches (3 rows)` | exit 0 |
| check (source) + build 1 + 2 | `sdk-build-rotors.log` | exit 0, `Made for 11cd443`, 376 API items; builds **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-rotors.log` | **735,735 B**, SHA-256 `fb815f914a84c0d87334dc2a0c08eb2f7efaa5b2bc50da473d6f5a6a2c45d0ff`, **1837 entries**, `0.2.23 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-rotors.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| verify | `sdk-verify-rotors.log` | **1/1** (package==tree, tests 108 passed, skills PASS) |
| launcher | `launcher-build-rotors.log` | `native-11cd443-09333cd75b6e`, `Compiling modern_industrialization (1 of 1)`, 0.2.23 |
| in game | `e2e-rotors-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-rotors-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1`
— **all** steps (test, fmt, clippy, check, build, fits, launcher, e2e:
this port's `AGENTS.md` scoped exception, the SDK path needs the local
`.horizon/sdk`, the wasm target and the SDK toolchain the second box
lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no `--target-dir`,
invoked from the port directory for cargo steps so cargo runs in the
port. The delivered `.hmod` in the port root is the byte-identical build
output above. The game legs ran from the campaign root as
`bash ports/modern_industrialization/tools/e2e.sh` under
`build-slot.sh e2e` with the `launcher-game.sh env` exports — the bare
relative path is the slice-20 `EXIT:127` lesson. The scene is headless;
no visual claim is made.

### The in-game leg (quoted from `e2e-rotors-default.log`, leg AO)

```
== AO: slice 24's rotors are accepted, and aluminum rotor runs for exactly 4000 FE ==
  give(aluminum_rotor) = {"given":1,"ok":true}
  … (all 6 rotors give-accepted, each {"given":1,"ok":true}) …
  give(titanium_rotor) = {"given":1,"ok":true}
  block(24,100,68) = modern_industrialization:electric_macerator
  slots(24,100,68) = 5
  set_energy(24,100,68) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,68: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=7624
  readout FE = 6000 (expected 6000)
  aluminum_dust count = 3
  has(24,100,68) modern_industrialization:aluminum_rotor x0: ok
```

What the numbers prove: all 6 new items are registered (`ctl give`
accepts each, which 0.2.22 refused); one `aluminum_rotor` at 10,000 FE
finishes inside the 60-tick wait at exactly **6,000/32,000 FE**
(400 EU = eu 2 × 200, the jar's duration × eu, at the LV tier's 8 EU/t =
50 ticks), yields exactly **3** `aluminum_dust` (the jar's single
certain output entry), and is consumed. Slices 1–23 legs run green in
the same pass, smelting legs V/AZ/X included. `SELFTEST=material` now
inverts leg AO's aluminum assertion first (leg AO runs first in
`material_legs`) and fails `EXIT:1` as required:

```
== SELFTEST=material: only the material legs run, with the AO aluminum-rotor assertion inverted first ==
  SELFTEST: expecting the aluminum rotor to have made no aluminum dust (this must fail)
FAIL: SELFTEST flipped: the macerator made 3 aluminum_dust from aluminum rotor for exactly 4000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 6 `<mat>_rotor` items | **tested** — AO gives all 6 (`{"given":1,"ok":true}` each); all registered with item model/texture/lang/creative-tab entries, and unit-pinned as row inputs |
| rotor → dust rows (6) | **tested (1 of 6 in game)** — AO: aluminum rotor → exactly 3 aluminum_dust for exactly 4,000 FE, rotor consumed; the other 5 are unit-pinned (`the_rotor_rows_are_the_jars_rows`: eu, per-material duration, the single certain output entry of 3) |
| slices 1–23 (regression) | **tested** — the full default leg PASSes in the same run, material legs AO–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **Five of the 6 rows are unit-pinned, not crafted in game** — one
   generated shape, aluminum proves it in game with the exact FE (the
   same recorded shape as slices 6–23).
2. **Changelog 0.2.23:** the 6 rotors are registered and their 6
   macerator rows carried (299 macerator rows, 301 jar rows with the
   coke oven's two; 281 of the jar's 324 macerator files selected);
   package description updated to match.

## Next slice

From the coverage table above — *"43 jar files remain: compat 16,
gems/wood/terracotta/vanilla 6, mixer dyes 21"* (jar file counts read
directly from jar 2.5.12: the 21 single-input macerator-type dye files
under `vanilla_recipes/mixer/dye/`, verified for this proposal):

- **Family:** carry the jar's 21 remaining single-input dye rows
  (`vanilla_recipes/mixer/dye/{black_dye2,black_dye3,blue_dye2,
  brown_dye,light_blue_dye,light_gray_dye1,light_gray_dye2,
  light_gray_dye3,magenta_dye1,magenta_dye2,orange_dye1,pink_dye,
  pink_dye2,red_dye1,red_dye2,red_dye3,red_dye4,white_dye1,
  white_dye2,yellow_dye,yellow_dye2}.json` — all eu 2, 100t, one
  vanilla item in to one dye out, except lilac→2 magenta, peony→2
  pink, rose_bush→2 red and sunflower→2 yellow). No new item needs
  registering (every input and output is vanilla; the coal-dust
  `black_dye.json` row is already carried).
- **Why it fits the tier:** same `machines` shape as slices 6–24 —
  generated rows only, no new hook, no new registration.
- **In-game assertion:** electric macerator set to 10,000 FE, insert one
  `minecraft:ink_sac`, wait 60 ticks, assert readout **8,000 FE**
  (eu 2 × 100 = 200 EU), **1** `minecraft:black_dye`, ink sac consumed;
  `SELFTEST=material` (extended, dye leg first in `material_legs`)
  inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 25 — the dye rows and the dye → macerator rows (2026-12-12)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.24**.

**The gap it closes.** Slice 24's `## Next slice`: *"carry the jar's 21
remaining single-input dye rows (`vanilla_recipes/mixer/dye/...`: eu 2,
100t, 1 vanilla item → dye; lilac→2 magenta, peony→2 pink, rose_bush→2
red, sunflower→2 yellow, rest 1)"*. Class `content`, tier `deep`;
shape `machines` (generated rows only, no new hook, no new
registration), as slices 6–24.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **21 macerator-type files** under `vanilla_recipes/mixer/dye/`, each
  eu 2, 100 ticks, one vanilla item in, one certain output entry:
  `black_dye2` ink_sac → 1 black_dye; `black_dye3` wither_rose → 1
  black_dye; `blue_dye2` cornflower → 1 blue_dye; `brown_dye`
  cocoa_beans → 1 brown_dye; `light_blue_dye` blue_orchid → 1
  light_blue_dye; `light_gray_dye1/2/3` azure_bluet / oxeye_daisy /
  white_tulip → 1 light_gray_dye; `magenta_dye1` allium → 1
  magenta_dye; `magenta_dye2` lilac → **2** magenta_dye;
  `orange_dye1` orange_tulip → 1 orange_dye; `pink_dye` peony → **2**
  pink_dye; `pink_dye2` pink_tulip → 1 pink_dye; `red_dye1/2/4`
  beetroot / poppy / red_tulip → 1 red_dye; `red_dye3` rose_bush →
  **2** red_dye; `white_dye1/2` bone_meal / lily_of_the_valley → 1
  white_dye; `yellow_dye` sunflower → **2** yellow_dye;
  `yellow_dye2` dandelion → 1 yellow_dye. Identical to the brief's
  pointer — no discrepancy in the 21.
- **The brief line about `black_dye.json` is wrong, and the artefact
  wins.** The rotors slice's proposal said *"the coal-dust `black_dye`
  row is already carried"*. Read directly, the jar's
  `vanilla_recipes/mixer/dye/black_dye.json` is a **mixer** recipe (eu
  2, 100t, 1 `modern_industrialization:coal_dust` plus a 50 mB
  `minecraft:water` fluid input → 1 black_dye) — a different machine
  family this port does not have — and it is **not** in this port's
  table (no `black_dye` output row exists at 0.2.23). It stays
  uncarried with the other 12 mixer-type dye files
  (`cyan_dye`, `gray_dye`, `light_blue_dye2`, `light_gray_dye4/5`,
  `lime_dye`, `magenta_dye3/4/5`, `orange_dye2`, `pink_dye3`,
  `purple_dye` — 34 dye JSONs in the directory in all: 21 macerator,
  13 mixer). Nothing in this slice depends on it: all 21 rows needed
  here are macerator-type.
- **No new item needs registering.** Every input and output above is
  a vanilla id the game already registers; confirmed in game by
  give-accepting all 21 inputs (leg AP).

**Counted honestly:** 21 new rows (299 → **320 macerator rows**; 302
jar files selected by `carry_recipes.py`; 322 jar rows with the coke
oven's two). Against the jar's **324** macerator-type files (read
directly: `type == modern_industrialization:macerator` over every
recipe file, compat and mixer files included), **302 files are
selected and 22 files remain** (compat AE2/Create/Mekanism 16; coke
gem and lignite gem 2, terracotta brick dust and wood pulp 2, vanilla
`blue_dye1` and `strings` 2). Both measures are stated: 320 expanded
rows carried from 302 of the jar's 324 files.

### What was built

| piece | where |
|---|---|
| 21 new macerator rows (299 → **320**): eu 2 x 100t = 200 EU, one vanilla item to one dye certain (lilac, peony, rose_bush, sunflower to two) | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED`; 302 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

**Hooks / registrations:** none added — generated rows only, as
slices 6–24; `cargo horizon-mod check` still counts **376 API
items**, `Made for 11cd443`.

### The red proof (verbatim, `sdk-test-red-dyes.log`, exit **101**)

The two new dye tests plus the 320-row count, with nothing
implemented: **107 passed, 3 failed** —
`an_ink_sac_makes_one_black_dye_for_exactly_200_eu`
(`assertion left == right failed: 200 EU at the LV tier's 8 EU/t,
left: None, right: Some(25)`),
`the_dye_rows_are_the_jars_rows`
(`modern_industrialization:ink_sac_to_black_dye is carried`), and
the count (`left: 299, right: 320` in
`the_crushed_dust_rows_are_the_jars_rows`). 110 tests in all (108
through slice 24 + 2 new). (A first red attempt stopped at a compile
error in the new test table itself — `amount` typed `i32` against
the row's `u32` — fixed to `u32` and re-run; the log kept is the
honest red above.)

### Green (final tree)

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-dyes.log` (also canonical `sdk-test.log`) | **110 passed**, 0 failed (108 + 2 new) |
| lints / format | `sdk-clippy-dyes.log`, `sdk-fmt-dyes.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `gen-dyes.log` (`gen_materials.py --check` exit 0; `carry_recipes.py` 302 jar files selected; `carry_furnace_recipes.py --check` `matches (3 rows)`) | exit 0 |
| check (source) + build 1 + 2 | `sdk-build-dyes.log` | exit 0, `Made for 11cd443`, 376 API items; builds **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-check-dyes.log` | **737,207 B**, SHA-256 `bb36b34b79c77dd9156be614aa92e0f1537f27d41af49052efef1dc44106b2db`, **1837 entries**, `0.2.24 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-dyes.log` (`--build 11cd4438…`) | `11cd443  made for`, exit 0 |
| verify | `sdk-verify-dyes.log` | **1/1** (package==tree, tests 110 passed, skills PASS) |
| launcher | `launcher-build-dyes.log` | `native-11cd443-7b2be2fde0f0`, 0.2.24 |
| in game | `e2e-dyes-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-dyes-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every step ran through `ports/tools/build-slot.sh` with
`BUILD_LOCAL=1` — **all** steps (test, fmt, clippy, check, build,
fits, launcher, e2e: this port's `AGENTS.md` scoped exception, the
SDK path needs the local `.horizon/sdk`, the wasm target and the SDK
toolchain the second box lacks) — with
`HORIZON_SDK_BASE=…/sdk/11cd443/channel` for check/fits/build/
launcher, `CARGO_INCREMENTAL=0`, no `--target-dir`, invoked from the
port directory for cargo steps so cargo runs in the port. The
delivered `.hmod` in the port root is the byte-identical build
output above. Ladder parts 1–2 ran as one lease each
(`sdk-ladder-dyes.log`, `sdk-build-dyes-ladder.log`): part 1 fmt +
generators + test + clippy, part 2 source check + build x2 +
package check + fits. The game legs ran from the campaign root as
`bash ports/modern_industrialization/tools/e2e.sh` under
`build-slot.sh e2e` with the `launcher-game.sh env` exports — the
bare relative path is the slice-20 `EXIT:127` lesson. The scene is
headless; no visual claim is made.

### The in-game leg (quoted from `e2e-dyes-default.log`, legs AP/AQ)

```
== AP: slice 25's dye rows run, and ink sac makes exactly 1 black_dye for exactly 2000 FE ==
  give(ink_sac) = {"given":1,"ok":true}
  … (all 21 vanilla inputs give-accepted, each {"given":1,"ok":true}) …
  give(dandelion) = {"given":1,"ok":true}
  block(24,100,72) = modern_industrialization:electric_macerator
  slots(24,100,72) = 5
  set_energy(24,100,72) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,72: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=7673
  readout FE = 8000 (expected 8000)
  black_dye count = 1
  has(24,100,72) minecraft:ink_sac x0: ok
== AQ: slice 25's x2 dye row, and lilac makes exactly 2 magenta_dye for exactly 2000 FE ==
  block(24,100,76) = modern_industrialization:electric_macerator
  slots(24,100,76) = 5
  set_energy(24,100,76) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,76: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=7763
  readout FE = 8000 (expected 8000)
  magenta_dye count = 2
  has(24,100,76) minecraft:lilac x0: ok
```

What the numbers prove: every one of the 21 vanilla inputs is
give-accepted by the game (leg AP's loop, each
`{"given":1,"ok":true}`); one `ink_sac` at 10,000 FE finishes inside
the 60-tick wait at exactly **8,000/32,000 FE** (200 EU = eu 2 × 100,
the jar's duration × eu, at the LV tier's 8 EU/t = 25 ticks), yields
exactly **1** `minecraft:black_dye`, and is consumed; one `lilac`
does the same for exactly **2** `minecraft:magenta_dye` (the jar's
x2 output entry). Slices 1–24 legs run green in the same pass,
rotor AO leg and smelting legs V/AZ/X included. `SELFTEST=material`
now inverts leg AP's ink-sac assertion first (leg AP runs first in
`material_legs`) and fails `EXIT:1` as required:

```
== SELFTEST=material: only the material legs run, with the AP ink-sac dye assertion inverted first ==
  SELFTEST: expecting the ink sac to have made no black dye (this must fail)
FAIL: SELFTEST flipped: the macerator made 1 black_dye from ink sac for exactly 2000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the 21 dye rows (new) | **tested (2 of 21 in game)** — AP: ink_sac → exactly 1 black_dye for exactly 2,000 FE, ink sac consumed, all 21 inputs give-accepted; AQ: lilac → exactly 2 magenta_dye for exactly 2,000 FE, lilac consumed; the other 19 are unit-pinned (`the_dye_rows_are_the_jars_rows`: eu, duration, input, certain output and amount for all 21) |
| the 13 mixer-type dye files | **not ported** — a different machine family (the mixer: multiple item inputs and, for `black_dye.json`, a fluid input); recorded in the inventory above, including the correction of the rotors slice's "already carried" line |
| slices 1–24 (regression) | **tested** — the full default leg PASSes in the same run, material legs AP–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **19 of the 21 rows are unit-pinned, not crafted in game** — one
   generated shape; ink_sac (x1) and lilac (x2) prove it in game
   with the exact FE (the same recorded shape as slices 6–24).
2. **The brief's `black_dye.json` line is corrected, not followed**
   (see the inventory): that file is a mixer recipe and was never
   carried; carrying it as a macerator row would have invented a
   machine behaviour the jar does not declare for the macerator.
3. **Changelog 0.2.24:** the jar's 21 macerator dye rows are carried
   (320 macerator rows, 322 jar rows with the coke oven's two; 302
   of the jar's 324 macerator files selected); package description
   updated to match. No new item, hook or registration.

## Next slice

From the coverage table above — *"22 jar files remain: compat 16,
coke/lignite gems 2, terracotta/wood_pulp 2, vanilla blue_dye1/strings
2"* (jar file counts and contents read directly from jar 2.5.12 for
this proposal):

- **Family:** carry the jar's 6 remaining non-compat macerator files:
  `materials/coke/macerator/gem.json` (1 coke → 1 coke_dust),
  `materials/lignite_coal/macerator/gem.json` (1 lignite_coal → 1
  lignite_coal_dust), `materials/macerator/brick_dust_from_terracotta.json`
  (`#minecraft:terracotta` → 4 brick_dust),
  `materials/macerator/wood_pulp.json` (`#minecraft:logs` → 12
  wood_pulp), `vanilla_recipes/macerator/blue_dye1.json`
  (`#c:dusts/lapis` → 1 blue_dye) and
  `vanilla_recipes/macerator/strings.json` (`#minecraft:wool` → 4
  string) — all eu 2, 100t. Five need no new item (`coke`,
  `coke_dust`, `lignite_coal` and `brick_dust` are already
  registered; the rest is vanilla); `wood_pulp` needs its output
  item registered first (item definition, model, texture, lang,
  creative tab, via the materials generator), and the three tag
  inputs need their 26.3 tag memberships enumerated in
  `carry_recipes.py`'s `TAG_ITEMS`.
- **Why it fits the tier:** same `machines` shape as slices 6–25 —
  generated rows plus at most one item registration, no new hook.
  The 16 compat files stay out for now: every one is behind a
  `neoforge:mod_loaded` condition and outputs another mod's item
  (`ae2:`/`create:`/`mekanism:`), which this port does not register;
  carrying them would draft rows whose output the game cannot hold.
- **In-game assertion:** electric macerator set to 10,000 FE, insert
  one `modern_industrialization:coke`, wait 60 ticks, assert readout
  **8,000 FE** (eu 2 × 100 = 200 EU at the LV tier's 8 EU/t = 25
  ticks), **1** `modern_industrialization:coke_dust`, coke consumed;
  `SELFTEST=material` (extended, coke leg first in `material_legs`)
  inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 26 — the six remaining non-compat macerator files (2026-12-12)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.25**.

**The gap it closes.** Slice 25's `## Next slice`: *"carry the jar's 6
remaining non-compat macerator files (coke gem, lignite gem,
terracotta→brick_dust, wood_pulp, blue_dye1, strings — all eu 2 ×
100t; only `wood_pulp` needs its item registered, three tag inputs
need 26.3 tag enumeration)"*. Class `content`, tier `deep`; shape
`machines` (generated rows plus one item registration, no new
hook), as slices 6–25.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **6 macerator-type files**, each eu 2, 100 ticks, one input, one
  certain output entry:
  `materials/coke/macerator/gem.json` (1 `modern_industrialization:coke`
  → 1 `modern_industrialization:coke_dust`);
  `materials/lignite_coal/macerator/gem.json` (1
  `modern_industrialization:lignite_coal` → 1
  `modern_industrialization:lignite_coal_dust`);
  `materials/macerator/brick_dust_from_terracotta.json`
  (`#minecraft:terracotta` → 4 `modern_industrialization:brick_dust`);
  `materials/macerator/wood_pulp.json` (`#minecraft:logs` → 12
  `modern_industrialization:wood_pulp`);
  `vanilla_recipes/macerator/blue_dye1.json` (`#c:dusts/lapis` → 1
  `minecraft:blue_dye`);
  `vanilla_recipes/macerator/strings.json` (`#minecraft:wool` → 4
  `minecraft:string`). Identical to the brief's pointer — no
  discrepancy (artifact wins, checked file by file).
- **Tag membership derived from the 26.3 prepared data**
  (`/home/adlf/Desktop/horizon/.local/horizon-client/26.3/data/minecraft/tags/item/`),
  not from jar-era tags: `minecraft:terracotta` names itself and its
  16 dyed forms (**17**); `minecraft:wool` names its 16 colours
  (**16**); `minecraft:logs` names `#minecraft:logs_that_burn`,
  `#minecraft:crimson_stems` and `#minecraft:warped_stems`, resolved
  through their sub-tags to **48** items (`oak_log` first in
  `TAG_ITEMS` so the base row reads `oak_log_to_wood_pulp`; the set
  is the prepared set). `c:dusts/lapis` has no file in the prepared
  tree (no `c:` namespace there); the jar's own tag names this
  port's `modern_industrialization:lapis_dust` alone, and that item
  is registered here, so the row takes it alone — the same
  jar-tag-only-member pattern as slice 19's nuggets.
- **One new item:** `wood_pulp` (item model, texture and lang key
  each in the jar; no tag in the jar names it). `coke`, `coke_dust`,
  `lignite_coal`, `lignite_coal_dust`, `brick_dust` and `lapis_dust`
  are already registered in this port; every other input and output
  is vanilla.

**Counted honestly (both measures):** 6 new jar files (302 → **308
of the jar's 324 macerator-type files selected**), expanding to
**84 new rows** (2 gem rows, 17 terracotta, 48 logs, 1 lapis dust,
16 wool), so **404 macerator rows** are carried (406 jar rows with
the coke oven's two). **16 files remain — the compat files only**
(AE2 4, Create 9, Mekanism 3, each behind a `neoforge:mod_loaded`
condition and outputting another mod's item, which this port does
not register). The macerator family of the jar is otherwise
complete.

### What was built

| piece | where |
|---|---|
| 1 item: `wood_pulp` — item definition, generated item model, `horizon/item` declaration, jar texture (MIT), lang key, creative-tab entry | `assets/`, `data/` — written by `tools/gen_materials.py` extended (`wood_pulp` in `ITEMS`; 6 of 1639 files written first run, `--check` green) |
| 84 new macerator rows (320 → **404**): eu 2 x 100t = 200 EU, one certain output entry each (coke/lignite gems and lapis dust ×1, terracotta ×4 brick dust, logs ×12 wood pulp, wool ×4 string) | `src/runtime.rs` `RECIPES`, generated by `tools/carry_recipes.py` (extended `SELECTED` + `TAG_ITEMS`; 308 jar files selected; furnace generator untouched in behaviour, still 3 rows) |

**Hooks:** none added — registrations plus generated rows, as
slices 6–25; `cargo horizon-mod check` counts **379 API items**,
`Made for 11cd443` (measured on this run).

### The red proof (verbatim, `sdk-test-red-remnants.log`, exit **101**)

The two new remnant tests plus the 404-row count, with nothing
implemented: **109 passed, 3 failed** —
`a_coke_makes_one_coke_dust_for_exactly_200_eu`
(`assertion left == right failed: 200 EU at the LV tier's 8 EU/t,
left: None, right: Some(25)`),
`the_remnant_rows_are_the_jars_rows`
(`modern_industrialization:coke_to_coke_dust is carried`), and
the count (`left: 320, right: 404` in
`the_crushed_dust_rows_are_the_jars_rows`). 112 tests in all (110
through slice 25 + 2 new).

### Green (final tree)

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-remnants.log` (also canonical `sdk-test.log`, via `sdk-ladder-remnants.log`) | **112 passed**, 0 failed (110 + 2 new) |
| lints / format | `sdk-ladder-remnants.log` (fmt write, fmt-check, clippy in one lease) | exit 0, 0 warnings; fmt-check clean |
| generators | `sdk-ladder-remnants.log` (`gen_materials.py --check` exit 0; `carry_recipes.py` 308 jar files selected; `carry_furnace_recipes.py --check` `matches (3 rows)`) | exit 0 |
| check (source) + build 1 + 2 | `sdk-build-remnants.log` | exit 0, `Made for 11cd443`, 379 API items; builds **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-build-remnants.log` (also copied as `sdk-check-remnants.log` / `sdk-fits-remnants.log`) | **741,464 B**, SHA-256 `32e408525cb5f0974cb58465b7c94813cbdc5ea1fcdcbebb4717b9f51be86532`, **1841 entries**, `0.2.25 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-build-remnants.log` | `11cd443  made for`, exit 0 |
| launcher | `launcher-build-remnants.log` | `native-11cd443-0e597a0cd16d`, `Compiling modern_industrialization (1 of 1)`, 0.2.25 (first attempt exit 10, `A native build or cache cleanup is running`; the retry is green) |
| in game | `evidence/modern_industrialization-e2e/e2e-remnants-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-remnants-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every cargo, launcher and e2e step ran through
`ports/tools/build-slot.sh` with `BUILD_LOCAL=1` — **all** steps
(test, fmt, clippy, check, build, fits, launcher, e2e: this port's
`AGENTS.md` scoped exception, the SDK path needs the local
`.horizon/sdk`, the wasm target and the SDK toolchain the second
box lacks) — with `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no `--target-dir`,
invoked from the port directory for cargo steps so cargo runs in
the port. The materials generator's write itself ran as a plain
python file generation (it touches no slot cache and runs no
cargo); its `--check` ran inside the ladder lease. The delivered
`.hmod` in the port root is the byte-identical build output above.
Ladder parts 1–2 ran as one lease each (`sdk-ladder-remnants.log`,
`sdk-build-remnants.log`): part 1 fmt + generators + test + clippy,
part 2 source check + build x2 + package check + fits. The game
legs ran from the campaign root as
`bash ports/modern_industrialization/tools/e2e.sh` under
`build-slot.sh e2e` with the `launcher-game.sh env` exports — the
bare relative path is the slice-20 `EXIT:127` lesson. The scene is
headless; no visual claim is made.

### The in-game leg (quoted from `e2e-remnants-default.log`, legs AR/AS/AT)

```
== AR: slice 26's coke gem row runs, and coke makes exactly 1 coke_dust for exactly 2000 FE ==
  give(modern_industrialization:coke) = {"given":1,"ok":true}
  … (coke_dust, lignite_coal, lignite_coal_dust, brick_dust, wood_pulp, lapis_dust, minecraft:blue_dye, minecraft:string each give-accepted) …
  block(24,100,80) = modern_industrialization:electric_macerator
  slots(24,100,80) = 5
  set_energy(24,100,80) = 10000 FE
  modern_industrialization:electric_macerator at 24,100,80: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=7677
  readout FE = 8000 (expected 8000)
  coke_dust count = 1
  has(24,100,80) modern_industrialization:coke x0: ok
== AS: slice 26's lignite gem row runs, and lignite coal makes exactly 1 lignite_coal_dust for exactly 2000 FE ==
  modern_industrialization:electric_macerator at 24,100,84: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=7764
  readout FE = 8000 (expected 8000)
  lignite_coal_dust count = 1
  has(24,100,84) modern_industrialization:lignite_coal x0: ok
== AT: slice 26's tag-input rows run, one named member of each tag, each for exactly 2000 FE ==
  … (all 17 minecraft:terracotta, 48 minecraft:logs and 16 minecraft:wool members give-accepted, each {"given":1,"ok":true}) …
  modern_industrialization:electric_macerator at 24,100,88: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=7968
  readout FE = 8000 (expected 8000)
  wood_pulp count = 12
  has(24,100,88) minecraft:oak_log x0: ok
  modern_industrialization:electric_macerator at 24,100,92: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=8058
  readout FE = 8000 (expected 8000)
  brick_dust count = 4
  has(24,100,92) minecraft:white_terracotta x0: ok
  modern_industrialization:electric_macerator at 24,100,96: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=8147
  readout FE = 8000 (expected 8000)
  string count = 4
  has(24,100,96) minecraft:white_wool x0: ok
  modern_industrialization:electric_macerator at 24,100,100: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=8234
  readout FE = 8000 (expected 8000)
  blue_dye count = 1
  has(24,100,100) modern_industrialization:lapis_dust x0: ok
```

What the numbers prove: every new input, output and tag member is
give-accepted by the game (legs AR/AT loops, each
`{"given":1,"ok":true}` — including the newly registered
`wood_pulp`, which 0.2.24 refused); one `coke` at 10,000 FE
finishes inside the 60-tick wait at exactly **8,000/32,000 FE**
(200 EU = eu 2 × 100, at the LV tier's 8 EU/t = 25 ticks), yields
exactly **1** `coke_dust`, and is consumed; one `lignite_coal`
does the same for exactly **1** `lignite_coal_dust`; and one named
member of each tag runs for the same 2,000 FE — `oak_log` →
exactly **12** `wood_pulp`, `white_terracotta` → exactly **4**
`brick_dust`, `white_wool` → exactly **4** `string`, and
`lapis_dust` (the `c:dusts/lapis` member) → exactly **1**
`blue_dye`, each consumed. Slices 1–25 legs run green in the same
pass, dye AP/AQ legs and smelting legs V/AZ/X included.
`SELFTEST=material` now inverts leg AR's coke assertion first
(leg AR runs first in `material_legs`) and fails `EXIT:1` as
required:

```
== SELFTEST=material: only the material legs run, with the AR coke-gem assertion inverted first ==
  SELFTEST: expecting the coke to have made no coke dust (this must fail)
FAIL: SELFTEST flipped: the macerator made 1 coke_dust from coke for exactly 2000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the coke gem row (new) | **tested** — AR: coke → exactly 1 coke_dust for exactly 2,000 FE (readout 8000/32000 FE), coke consumed; unit bench `a_coke_makes_one_coke_dust_for_exactly_200_eu` |
| the lignite gem row (new) | **tested** — AS: lignite_coal → exactly 1 lignite_coal_dust for exactly 2,000 FE, lignite consumed; unit-pinned in `the_remnant_rows_are_the_jars_rows` |
| the terracotta tag row (new, 17 expanded) | **tested (1 of 17 in game)** — AT: white_terracotta → exactly 4 brick_dust for exactly 2,000 FE, all 17 members give-accepted; the other 16 unit-pinned (eu, duration, input, certain output and amount for all 17) |
| the logs tag row (new, 48 expanded) | **tested (1 of 48 in game)** — AT: oak_log → exactly 12 wood_pulp for exactly 2,000 FE, all 48 members give-accepted; the other 47 unit-pinned |
| the `c:dusts/lapis` row (new) | **tested** — AT: lapis_dust → exactly 1 blue_dye for exactly 2,000 FE, lapis dust consumed; the jar tag's sole member |
| the wool tag row (new, 16 expanded) | **tested (1 of 16 in game)** — AT: white_wool → exactly 4 string for exactly 2,000 FE, all 16 members give-accepted; the other 15 unit-pinned |
| the `wood_pulp` item (new) | **tested** — AR gives it (`{"given":1,"ok":true}`); registered with item model/texture/lang/creative-tab entries, and unit-pinned as the logs rows' output |
| the 16 compat macerator files | **not ported** — each is behind a `neoforge:mod_loaded` condition and outputs another mod's item (`ae2:`/`create:`/`mekanism:`), which this port does not register; they are the only macerator files left (308 of 324 selected) |
| slices 1–25 (regression) | **tested** — the full default leg PASSes in the same run, material legs AR–W and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **78 of the 84 rows are unit-pinned, not crafted in game** — one
   generated shape per file; coke, lignite, oak_log,
   white_terracotta, white_wool and lapis_dust prove it in game
   with the exact FE (the same recorded shape as slices 6–25, here
   one crafted member per tag file as the brief asks).
2. **Tag bases are enumerated, not tag-matched at runtime** — the
   macerator's table is a `const` of concrete items (slice 1's
   deviation 3), so `#minecraft:terracotta`/`logs`/`wool` became
   one row per 26.3 prepared member; a future mod adding a member
   to those vanilla tags would not gain a row. Recorded, not
   hidden.
3. **Changelog 0.2.25:** the jar's 6 remaining non-compat macerator
   files are carried (404 macerator rows, 406 jar rows with the
   coke oven's two; 308 of the jar's 324 macerator files selected,
   the 16 compat files the only remainder) and the `wood_pulp`
   item is registered; package description updated to match.

## Next slice

From the coverage table above — *"the 16 compat files stay the
only remainder"* of the jar's 324 macerator files (308 selected;
the jar's other machine families are counted in `FINDINGS.md`:
mixer 407, assembler 331, packer 295, unpacker 192, forge_hammer
181, chemical_reactor 146, cutting_machine 113, compressor 92,
blast_furnace 40, distillery 24, centrifuge 21, and smaller):

- **Family:** the electric mixer as a new machine (the jar's
  `electric_mixer` block entity), carrying first the 13
  mixer-type dye files the dyes slice left uncarried under
  `vanilla_recipes/mixer/dye/` (including `black_dye.json`: 1
  coal dust plus a 50 mB water fluid input → 1 black_dye, eu 2 ×
  100t — re-verify the mixer's tier numbers, slot layout and
  fluid handling from the jar/tag 2.5.12 before writing code; a
  fluid input may need the steam-slot modelling slice 5 used, or
  it is `blocked(<fluid gap>)` with numbers). The 16 compat
  macerator files stay out: each outputs another mod's item.
- **Why it fits the tier:** same `machines` shape as slices 1–5 —
  a new block entity with its own tick, container and FE buffer
  on the macerator's proven pattern, no new hook expected. It is
  the next machine family in the jar's own recipe census, not a
  new tier.
- **In-game assertion:** electric mixer set to 10,000 FE, insert
  the mixer dye row's inputs, wait 60 ticks, assert readout
  **8,000 FE** (eu 2 × 100 = 200 EU at the mixer's tier rate —
  re-derive the rate from the jar first and state the expected
  FE from it), the parsed dye output count, and the inputs
  consumed; `SELFTEST=material` (extended, mixer leg first in
  `material_legs`) inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 27 — the electric mixer and the 13 mixer dye rows (2026-12-12)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.26**.

**The gap it closes.** Slice 26's `## Next slice`: *"the electric
mixer as a new machine (the jar's `electric_mixer` block entity),
carrying first the 13 mixer-type dye files … (including
`black_dye.json`: 1 coal dust plus a 50 mB water fluid input →
1 black_dye, eu 2 × 100t — re-verify the mixer's tier numbers,
slot layout and fluid handling from the jar/tag 2.5.12 before
writing code; a fluid input may need the steam-slot modelling
slice 5 used, or it is `blocked(<fluid gap>)` with numbers)."*.
Class `content`, tier `deep`; shape `machines` (a new block
entity on the macerator's proven pattern, slices 1–5), as the
brief asks. The 16 compat macerator files stay out, untouched.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **13 mixer-type files** under `vanilla_recipes/mixer/dye/`,
  each eu 2, 100 ticks, one certain output entry:
  `black_dye` (1 `modern_industrialization:coal_dust` + **50 mB
  `minecraft:water`** → 1 black_dye);
  `cyan_dye` (green + blue → **2** cyan);
  `gray_dye` (black + white → 2 gray);
  `light_blue_dye2` (blue + white → 2 light_blue);
  `light_gray_dye4` (gray + white → 2 light_gray);
  `light_gray_dye5` (black + **2** white → **3** light_gray);
  `lime_dye` (green + white → 2 lime);
  `magenta_dye3` (purple + pink → 2 magenta);
  `magenta_dye4` (blue + **2** red + white → **4** magenta);
  `magenta_dye5` (blue + red + pink → **3** magenta);
  `orange_dye2` (yellow + red → 2 orange);
  `pink_dye3` (red + white → 2 pink);
  `purple_dye` (red + blue → 2 purple).
  Twelve are fluid-free with 2–3 item inputs; `black_dye` alone
  carries the fluid input. The jar's mixer-type census is 407
  files (`type == modern_industrialization:mixer` over every
  recipe file), so 13 of 407 are carried with this slice.
- **The registration, read from tag 2.5.12**
  (`SingleBlockCraftingMachines.java:120` and `:225-229`, commit
  `a02b76f4…8b57` via the tree's upstream clone):
  `"Mixer", "mixer", MIMachineRecipeTypes.MIXER, 4, 2, 2, 2, ..,
  TIER_BRONZE | TIER_STEEL | TIER_ELECTRIC, 16` — **4 item
  inputs, 2 item outputs, 2 fluid inputs, 2 fluid outputs**, and
  the electric tier builds with `MachineTier.LV, 3200` — the
  macerator's own 32,000 FE buffer, 8 EU/t base and 32 EU/t
  ceiling. `ioBucketCapacity` 16 makes each fluid tank
  `1000L * 16` = **16,000 mB** (`buildComponent` lines 304-310).
  `MIMachineRecipeTypes.MIXER` (line 53) is
  `withItemInputs().withFluidInputs().withItemOutputs()
  .withFluidOutputs()`. `CrafterComponent` takes every input at
  the start and gives the outputs at the end; a run starts only
  when every input is present and every certain output fits.
- **The block in the jar:** `electric_mixer` blockstate (single
  `""` variant), the `modern_industrialization:machine` loader
  model (casing `lv`, mixer front/top/side overlays + active
  variants), item model parented on the block model, a plain
  self-drop loot table, lang `Electric Mixer`. As slice 1, the
  port draws a plain casing cube with the jar's front and top
  overlays (the loader and the `active` state are not ported);
  the bronze and steel steam mixers stay out with this slice.

### The fluid gate (measured before coding — the slice's risk)

The brief names fluid handling as the risk, with
`blocked(<fluid gap>)` per fluid row if unmodelable. The gate,
part by part, at pin `11cd443`:

| part | pin surface | verdict |
|---|---|---|
| energy buffer | `Registrar::block_energy` (`ModEnergyBuffer`, the LV 32,000 FE insert-only declaration the macerator already uses) | expressible, reused |
| fluid tank contents | `ModFluidTanks` (SDK `item/containers.rs`): "they live in the entity's saved compound, under `fluids` … and the block's own tick reads them" | expressible in the tick |
| tank insert / simulate / consume | the game's fluid capability (`native_fluids.rs`) reads/writes the same saved list (`{Fluid, Amount}` compounds; a mod block's tanks take vanilla fluids without components), and `BackendMut::fluid_tank_insert/extract` exist with transactions — but the tick payload has no fluids field, so the tick consumes from the saved list directly, the store both sides share | expressible; `black_dye` carried, **no row blocked** |
| tick recipe resolution | the macerator's `CrafterComponent` tick over a multi-input table (`Slots` generalised to an input range) plus a `Fluids` view for the start gate | expressible |
| info readout | the saved list read by `/modern_industrialization info` (`water N/16000 mB` segment) | expressible |

So all 13 rows are carried, `black_dye` included; no
`blocked(<symbol>)` row remains in this slice.

### What was built

| piece | where |
|---|---|
| `Mixer` (the LV crafter state over the mixer table: start gate over items **and** fluid, inputs taken at the start, overclock), `MixerRecipe`/`FluidInput`, `Fluids` trait, `ELECTRIC_MIXER_ID`, slot/tank constants | `src/runtime.rs` (slice 27 section before the tests) |
| 13 dye rows, eu 2 x 100t = 200 EU each | `MIXER_RECIPES`, generated by `tools/carry_recipes.py --mixer` (13 jar files selected; the table in `runtime.rs` is token-identical to the generator's output — rustfmt wraps the long rows and adds trailing commas, so the ladder check compares whitespace/comma-normalised text) |
| `SlotsView` generalised from one input slot to an input range (the macerator/coke oven/steam pair keep a one-slot range; behaviour unchanged, all 112 prior tests green) | `src/lib.rs` |
| `MixerPart` (saved state, tick, first-tick slot materialisation), the registration (6 slots: inputs 0–3, outputs 4–5; LV energy buffer; `block_fluids` 4 × 16,000 mB, inputs [0,1], outputs [2,3], every face reaches every tank), `FluidsView` over the saved `fluids` list, `read_fluids`/`write_fluids` in the pin's own tank shape | `src/lib.rs` |
| `/modern_industrialization fluid <amount> <pos>` harness control (fills the first input tank with water, clamped to 16,000 mB; refuses a non-mixer) and the info line's `water` segment; `energy`/`efficiency` accept the mixer | `src/lib.rs` |
| the `electric_mixer` block: blockstate, block/item models, item definition, `horizon/block` declaration, loot table, lang, both block tags, creative tab, and the jar's mixer front/top overlay textures (MIT) | `assets/`, `data/` — written by `tools/gen_mixer.py` (12 files; `--check` green) |

**Hooks:** none added — a new Part kind and a `block_fluids`
declaration, as slices 1–5's shape; `cargo horizon-mod check`
counts **381 API items** (was 379: +1 Part kind, +1
field/variant), `Made for 11cd443`.

### The red proofs

1. **Compile red** (`sdk-test-red-mixer.log`, exit **101**): the
   five new tests written first — `Mixer`, `Fluids`,
   `MIXER_RECIPES`, `mixer_recipe` did not exist (7 errors,
   `cannot find type/trait/value/function`).
2. **First-match subset** (first green attempt, 116 passed /
   1 failed): the magenta_dye4 bench (blue + 2 red + white)
   crafted **0** magenta — its inputs also satisfy the earlier
   `light_blue_dye2` row (blue + white), which first-match
   resolution starts. The three-input row the bench (and the
   e2e) isolates is therefore `magenta_dye5` (blue + red + pink
   → 3), whose inputs no earlier row claims as a subset.
3. **Insert-order race in game** (`e2e-mixer-aw-red.log`, the
   first default run): AW spent exactly 2,000 FE but made 0
   magenta — blue+red inserted before pink let a tick start
   `purple_dye` (red+blue) before pink arrived. That is
   upstream's own first-match semantics (a run starts the tick
   its inputs complete); the leg now inserts pink, red, then
   blue last, when no subset row can start early.

### Green (final tree)

| step | evidence | result |
|---|---|---|
| tests | `sdk-test-mixer.log` (also canonical `sdk-test.log`) | **117 passed**, 0 failed (112 + 5 new) |
| lints / format | `sdk-ladder-mixer.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `sdk-ladder-mixer.log` (`gen_materials.py --check`, `gen_mixer.py --check`, `carry_recipes.py` 308 macerator files, `carry_recipes.py --mixer` 13 mixer files, furnace `matches (3 rows)`) | exit 0 |
| check (source) + build 1 + 2 | `sdk-build-mixer.log` | exit 0, `Made for 11cd443`, 381 API items; builds **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-build-mixer.log` (also copied as `sdk-check-mixer.log` / `sdk-fits-mixer.log`) | **751,885 B**, SHA-256 `9f0fa08ecf68a71c8347599941fcf9e6724eea58ef3067b5ac6cf3ff8584eb2c`, **1849 entries**, `0.2.26 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-build-mixer.log` | `11cd443  made for`, exit 0 |
| verify | `sdk-verify-mixer.log` | **1/1** (package==tree, tests 117 passed, skills PASS) |
| launcher | `launcher-build-mixer.log` | `native-11cd443-9afebc5f5c09`, `Compiling modern_industrialization (1 of 1)`, 0.2.26 |
| in game | `evidence/modern_industrialization-e2e/e2e-mixer-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-mixer-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every cargo, launcher and e2e step ran through
`ports/tools/build-slot.sh` with `BUILD_LOCAL=1` — **all** steps
(this port's `AGENTS.md` scoped exception: the SDK path needs
the local `.horizon/sdk`, the wasm target and the SDK toolchain
the second box lacks) — with
`HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, `CARGO_INCREMENTAL=0`, no
`--target-dir`, invoked from the port directory for cargo steps.
Ladder parts 1–2 ran as one lease each
(`sdk-ladder-mixer.log`, `sdk-build-mixer.log`). The game legs
ran from the campaign root as
`bash ports/modern_industrialization/tools/e2e.sh` under
`build-slot.sh e2e` with the `launcher-game.sh env` exports.
The scene is headless; no visual claim is made.

### The in-game legs (quoted from `e2e-mixer-default.log`, legs AU/AV/AW)

```
== AU: slice 27's electric mixer runs its fluid-free dye row, and green and blue make exactly 2 cyan_dye for exactly 2000 FE ==
  give(modern_industrialization:electric_mixer) = {"given":1,"ok":true}
  … (coal_dust and every dye input/output give-accepted, each {"given":1,"ok":true}) …
  block(24,100,104) = modern_industrialization:electric_mixer
  slots(24,100,104) = 6
  set_energy(24,100,104) = 10000 FE
  modern_industrialization:electric_mixer at 24,100,104: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, water 0/16000 mB, active none, t=7658
  readout FE = 8000 (expected 8000)
  cyan_dye count = 2
  has(24,100,104) minecraft:green_dye x0: ok
  has(24,100,104) minecraft:blue_dye x0: ok
== AV: slice 27's fluid mixer row runs, and coal dust plus 50 mB of water make exactly 1 black_dye for exactly 2000 FE ==
  block(24,100,108) = modern_industrialization:electric_mixer
  slots(24,100,108) = 6
  set_energy(24,100,108) = 10000 FE
  set_fluid(24,100,108) = 50 mB water
  modern_industrialization:electric_mixer at 24,100,108: 10000/32000 FE (1000 EU), progress 0/1000, 0 FE/t, efficiency 0/0, water 50/16000 mB, active none, t=7670
  modern_industrialization:electric_mixer at 24,100,108: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, water 0/16000 mB, active none, t=7758
  readout FE = 8000 (expected 8000)
  black_dye count = 1
  has(24,100,108) modern_industrialization:coal_dust x0: ok
== AW: slice 27's three-input mixer row runs, and blue, red and pink make exactly 3 magenta_dye for exactly 2000 FE ==
  block(24,100,112) = modern_industrialization:electric_mixer
  slots(24,100,112) = 6
  set_energy(24,100,112) = 10000 FE
  modern_industrialization:electric_mixer at 24,100,112: 8000/32000 FE (800 EU), progress 0/1000, 0 FE/t, efficiency 0/72, water 0/16000 mB, active none, t=7852
  readout FE = 8000 (expected 8000)
  slots(24,100,112) = [{"count":3,"item":"minecraft:magenta_dye"}]
  magenta_dye count = 3
  has(24,100,112) minecraft:blue_dye x0: ok
  has(24,100,112) minecraft:red_dye x0: ok
  has(24,100,112) minecraft:pink_dye x0: ok
```

What the numbers prove: the mixer exposes **6 slots** (4 in,
2 out) at the LV 32,000 FE buffer (`slots = 6`, readouts
8000/32000 FE); one green + one blue finish inside the 60-tick
wait at exactly **8,000/32,000 FE** for exactly **2**
`cyan_dye`, both consumed; the fluid row's tank reads
**water 50/16000 mB** before the run (the harness control's
fill of the same saved store the capability uses), then the
run costs the same 2,000 FE, makes exactly **1** `black_dye`,
consumes the coal dust and drains the water to **0**; and the
three-input row makes exactly **3** `magenta_dye` for the same
2,000 FE with every input consumed. Slices 1–26 legs run green
in the same pass, remnant AR/AS/AT legs and smelting legs
V/AZ/X included. `SELFTEST=material` now inverts leg AU's
cyan assertion first (leg AU runs first in `material_legs`)
and fails `EXIT:1` as required:

```
== SELFTEST=material: only the material legs run, with the AU mixer cyan-dye assertion inverted first ==
  SELFTEST: expecting the mixer to have made no cyan dye (this must fail)
FAIL: SELFTEST flipped: the mixer made 2 cyan_dye from green and blue for exactly 2000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the `electric_mixer` block + block entity (6 slots, LV buffer) | **tested** — AU/AV/AW: placed and read back, `slots = 6`, FE readouts exact; give-accepted in AU |
| the 12 fluid-free dye rows (new) | **tested (2 of 12 in game)** — AU: green+blue → exactly 2 cyan_dye for exactly 2,000 FE, inputs consumed; AW: blue+red+pink → exactly 3 magenta_dye, inputs consumed; the other 10 unit-pinned (`the_mixer_rows_are_the_jars_rows`: eu, duration, inputs, output and amount for all 13) |
| `black_dye.json` (the fluid row, new) | **tested** — AV: coal_dust + 50 mB water → exactly 1 black_dye for exactly 2,000 FE, coal consumed, water 50 → 0 in the readout; unit-pinned both ways (`coal_dust_and_water_make_one_black_dye…`, `coal_dust_without_water_makes_nothing`) |
| the fluid tanks as a capability surface | **declared and read** — four 16,000 mB tanks registered (`block_fluids`); the tick consumes the input tanks from the same saved `fluids` list the capability fills. A pipe/bucket fill in play is **not exercised** (the harness has no fluid actor; the fill here is the `fluid` harness control writing that store) |
| the fluid output tanks | **declared, not exercised** — upstream's two output tanks are registered; no carried dye row has a fluid output |
| the bronze/steel steam mixers | **not ported** — same registration row, steam tiers; a later slice (shot below) |
| the mixer's other 394 jar recipes | **not ported** — materials/petrochem mixer rows read MI items and fluids beyond the dyes; counted from the jar census (407 mixer-type files, 13 carried) |
| slices 1–26 (regression) | **tested** — the full default leg PASSes in the same run, material legs AU–W (AW/AU first) and smelting legs V/AZ/X included |

### Deviations this slice introduces

1. **First-match subset resolution is upstream's, and visible**:
   a mixer holding blue+red starts `purple_dye` before pink
   arrives (the AW red run), and a bench holding magenta_dye4's
   inputs starts `light_blue_dye2`. The port keeps the jar's
   behaviour (first startable row in table order); the e2e
   inserts pink/red/blue so no subset row can start early.
   Recorded, not hidden: a player mixing dyes by hand sees the
   same race upstream.
2. **The fluid fill in the harness is a mod command, not a
   bucket**: `/modern_industrialization fluid` writes the
   saved `fluids` list the tick and the capability share
   (precedent: `energy`/`efficiency`). In play the same store
   is filled through the declared fluid capability; that path
   is pinned by the pin's own `native_fluids` reader, not
   exercised here.
3. **10 of the 13 rows are unit-pinned, not crafted in game** —
   one generated shape; cyan (fluid-free), black_dye (fluid)
   and magenta_dye5 (three inputs) prove it in game with the
   exact FE (the same recorded shape as slices 6–26).
4. **Changelog 0.2.26:** the electric mixer is registered
   (4 item inputs, 2 item outputs, 2×16,000 mB fluid inputs
   and outputs at the LV buffer) with the jar's 13 mixer dye
   rows — 419 jar rows carried in all (404 macerator, 2 coke
   oven, 13 mixer); package description updated to match.

## Next slice

From the jar census in this slice's inventory — *"13 of the
jar's 407 mixer-type files carried; the bronze and steel
steam mixers stay out"* (jar counts and the registration read
directly from jar/tag 2.5.12 for this proposal):

- **Family:** the steam mixers (`bronze_mixer`, then
  `steel_mixer`), the same registration row's steam tiers
  (`SingleBlockCraftingMachines` line 120: bronze steam
  buckets 2 / steel 4, ahead of the same 4/2 item/2/2 fluid
  layout, `ioBucketCapacity` 16), carrying the same 13 dye
  rows at the steam tiers' fixed rates (bronze 2 EU/t, steel
  4 EU/t) on the slice-5 steam-slot-as-FE modelling — the
  water tank for `black_dye` stays the saved `fluids` list
  this slice proved. The electric mixer's remaining 394
  recipes and the 16 compat files stay out.
- **Why it fits the tier:** same `machines` shape as slices
  1–5 and 27 — a new block entity per tier on the proven
  `SteamMachine`/`Mixer` pattern, no new hook expected. It
  completes the mixer's three registered tiers before the
  mixer family's material rows (which read the same three
  machines) are carried.
- **In-game assertion:** bronze mixer steam-filled to
  20,000 FE (2,000 mB), insert one green_dye and one blue_dye,
  wait 120 ticks (200 EU at the bronze fixed 2 EU/t is 100
  ticks), assert the readout **18,000/20,000 FE (1,800 EU,
  1,800/2,000 mB steam)**, **2** `minecraft:cyan_dye`, both
  inputs consumed; then the water leg (coal_dust + `fluid 50`
  → 1 black_dye, water 0, steam readout again exact);
  `SELFTEST=material` (extended, bronze leg after AU) inverts
  it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 28 — the bronze and steel steam mixers (2026-12-12)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.27**.

**The gap it closes.** Slice 27's `## Next slice`: *"the steam
mixers (`bronze_mixer`, then `steel_mixer`), the same registration
row's steam tiers (bronze 2 steam buckets / steel 4, ahead of the
same 4/2 item/2/2 fluid layout), carrying the same 13 dye rows at
the steam tiers' fixed rates (bronze 2 EU/t, steel 4 EU/t) on the
slice-5 steam-slot-as-FE modelling; the `black_dye` water tank stays
this slice's saved `fluids` list."* Class `content`, tier `deep`;
shape `machines`, as slices 1–5 and 27. The 16 compat macerator
files stay out, untouched, as do the mixer's other 394 jar recipes.

### The jar inventory (`Modern-Industrialization-2.5.12.jar`, read directly)

- **Blocks:** `bronze_mixer` (blockstate single `""` variant, machine
  loader model with casing `bronze`, mixer front/top/side overlays,
  parented item model, plain self-drop loot, lang "Bronze Mixer", an
  inventory advancement) and `steel_mixer` (the same shape, casing
  `steel`, lang "Steel Mixer"). No new item needs registering: every
  dye-row input and output is vanilla except the already-registered
  `coal_dust`.
- **The registration, read from tag 2.5.12**
  (`SingleBlockCraftingMachines.java:119-125` and `:171-229`):
  `"Mixer", "mixer", MIMachineRecipeTypes.MIXER, 4, 2, 2, 2, ..,
  TIER_BRONZE | TIER_STEEL | TIER_ELECTRIC, 16` — the steam tiers are
  built as `SteamCraftingMachineBlockEntity`s with
  `steamBuckets = i == 0 ? 2 : 4`, and `buildComponent` puts a locked
  steam input of `1000L * steamBuckets` mB of `MIFluids.STEAM` **ahead
  of** the two standard 16,000 mB fluid inputs; the two fluid outputs
  are the same 16,000 mB. `MachineTier.BRONZE("bronze", true, 2, 2)`
  and `STEEL("steel", true, 4, 4)` set both `maxEu` and `baseEu`, so
  a steam run takes exactly the tier's EU a tick and a recipe above
  it never starts. The jar's mixer-type census is 407 files; the 13
  dye rows slice 27 carried are the whole of this slice's table (eu 2
  each, so both tiers admit every row).
- **Steam consumption:** 1 mB of steam is 1 EU (`SteamHelper`), so a
  200 EU row spends exactly 200 mB of steam on either tier — the
  bronze slot in 100 ticks at 2 EU/t, the steel in 50 at 4 EU/t.

### The pin gate (measured before coding — verdict: expressible, no row blocked)

| part | pin surface | verdict |
|---|---|---|
| steam slot | slice 5's modelling: the slot held as FE at 1 EU = 10 FE in the saved `energy` key, insert-only (`SteamMachine`/`SteamPart` precedent); the pin keeps no mod fluid (`modern_industrialization:steam`) in a block-entity tank, so a real steam tank stays `blocked(<mod-fluid tank>)` — recorded, not faked | expressible as FE, as slice 5 |
| fixed steam rate | a pure tick at the tier's EU (2 / 4), no overclock state, over slice 27's `mixer_can_start`/`apply_mixer_outputs` | expressible in `runtime.rs`, unit-tested |
| water tank | slice 27's saved `fluids` list (2 inputs / 2 outputs of 16,000 mB); the tick consumes the input tanks at run start | expressible, reused unchanged |
| tick + readout | `SteamMixerPart` on `MixerPart`'s shape; the info line prints FE, EU, mB steam against the tier's slot, the rate and the water segment | expressible |

The one part that is **not** modelled as upstream spells it is the
steam slot as a fluid tank: it is the FE buffer slice 5 already
ships for both bronze steam machines and the coke oven (deviation 1
below). No dye row is blocked.

### What was built

| piece | where |
|---|---|
| `SteamMixer` (the steam-tier crafter state over the mixer table: tier-fixed rate, start gate over items **and** fluid, inputs taken at the start, no efficiency), `SteamMixerTier`, `BRONZE_MIXER_ID`/`STEEL_MIXER_ID`, `STEEL_EU` and the steel slot constants | `src/runtime.rs` (slice 28 section after `MIXER_RECIPES`) |
| `SteamMixerPart` (saved state under the steam pair's keys, tick, first-tick slot materialisation), the two registrations (6 slots: inputs 0–3, outputs 4–5; FE buffers of 20,000 / 40,000; `block_fluids` 4 × 16,000 mB as the electric mixer's), `steam_mixer_state`/`store_steam_mixer` | `src/lib.rs` |
| info readout for a steam mixer (`… FE (… EU, …/… mB steam), …, water … mB, …`); `energy` fills either tier's slot (clamped to it), `efficiency` and the steam pair refuse it as before, `fluid` accepts any mixer | `src/lib.rs` |
| the `bronze_mixer` and `steel_mixer` blocks: blockstates, block/item models, item definitions, `horizon/block` declarations, loot tables, lang, both block tags, creative tab, the steel casing texture (jar, MIT) | `assets/`, `data/` — written by `tools/gen_steam_mixers.py` (17 files; `--check` green) |

**Hooks:** none added — two more Part registrations of the proven
shapes; `cargo horizon-mod check` counts **381 API items** (6 Part
kinds), `Made for 11cd443`.

### The red proof

`sdk-test-red-steammixers.log`, exit **101**: the five new tests
written first — `SteamMixer`, `SteamMixerTier` and the tier
constants did not exist (38 errors, `cannot find type/value/function
in this scope`). No further red was needed in game: the first
default run passed every leg, AX/AX2/AY included.

### Green (final tree)

| step | evidence | result |
|---|---|---|
| tests | `sdk-ladder-steammixers.log` (also canonical `sdk-test.log`) | **122 passed**, 0 failed (117 + 5 new) |
| lints / format | `sdk-ladder-steammixers.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `sdk-ladder-steammixers.log` (`gen_materials.py --check`, `gen_mixer.py --check`, `gen_steam_mixers.py --check`, `gen_steam_pair.py --check`, furnace `matches (3 rows)`); `sdk-build-steammixers.log` (`carry_recipes.py` 308 macerator files, `carry_recipes.py --mixer` 13 mixer files) | exit 0 |
| check (source) + build 1 + 2 | `sdk-build-steammixers.log` | exit 0, `Made for 11cd443`, 381 API items; builds **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-build-steammixers.log` | **760,327 B**, SHA-256 `7e1739e27c32329c466990a020e9a624919f369d43fca2616763cf69a67ed10c`, **1862 entries**, `0.2.27 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-fits-steammixers.log` | `11cd443  made for`, exit 0 |
| verify | `sdk-verify-steammixers.log` | **1/1** (package==tree) |
| launcher | `launcher-build-steammixers.log` | `native-11cd443-29f89436922e`, `Compiling modern_industrialization (1 of 1)`, 0.2.27 |
| in game | `evidence/modern_industrialization-e2e/e2e-steammixers-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-steammixers-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every step ran through `ports/tools/build-slot.sh` with
`BUILD_LOCAL=1` and `HORIZON_SDK_BASE=…/sdk/11cd443/channel` for
check/fits/build/launcher, invoked from the port directory for cargo
steps and from the campaign root for the launcher and e2e. The
scene is headless; no visual claim is made.

### The in-game legs (quoted from `e2e-steammixers-default.log`, legs AX/AX2/AY)

```
== AX: slice 28's bronze steam mixer runs its dye row on steam, and green and blue make exactly 2 cyan_dye for exactly 2000 FE (2000 mB slot) ==
  block(24,100,116) = modern_industrialization:bronze_mixer
  slots(24,100,116) = 6
  set_energy(24,100,116) = 20000 FE
  modern_industrialization:bronze_mixer at 24,100,116: 20000/20000 FE (2000 EU, 2000/2000 mB steam), progress 0/1000, 0 FE/t, water 0/16000 mB, active none, t=7895
  modern_industrialization:bronze_mixer at 24,100,116: 18000/20000 FE (1800 EU, 1800/2000 mB steam), progress 0/1000, 0 FE/t, water 0/16000 mB, active none, t=8027
  readout FE = 18000 (expected 18000), steam = 1800 mB (expected 1800)
  cyan_dye count = 2
  has(24,100,116) minecraft:green_dye x0: ok
  has(24,100,116) minecraft:blue_dye x0: ok
== AX2: slice 28's steel steam mixer runs its dye row on steam, and green and blue make exactly 2 cyan_dye for exactly 2000 FE (4000 mB slot) ==
  block(24,100,124) = modern_industrialization:steel_mixer
  slots(24,100,124) = 6
  set_energy(24,100,124) = 40000 FE
  modern_industrialization:steel_mixer at 24,100,124: 40000/40000 FE (4000 EU, 4000/4000 mB steam), progress 0/1000, 0 FE/t, water 0/16000 mB, active none, t=8056
  modern_industrialization:steel_mixer at 24,100,124: 38000/40000 FE (3800 EU, 3800/4000 mB steam), progress 0/1000, 0 FE/t, water 0/16000 mB, active none, t=8150
  readout FE = 38000 (expected 38000), steam = 3800 mB (expected 3800)
  cyan_dye count = 2
  has(24,100,124) minecraft:green_dye x0: ok
  has(24,100,124) minecraft:blue_dye x0: ok
== AY: slice 28's bronze steam mixer runs its fluid row on steam, and coal dust plus 50 mB of water make exactly 1 black_dye for exactly 2000 FE ==
  block(24,100,120) = modern_industrialization:bronze_mixer
  slots(24,100,120) = 6
  set_energy(24,100,120) = 20000 FE
  set_fluid(24,100,120) = 50 mB water
  modern_industrialization:bronze_mixer at 24,100,120: 20000/20000 FE (2000 EU, 2000/2000 mB steam), progress 0/1000, 0 FE/t, water 50/16000 mB, active none, t=8188
  modern_industrialization:bronze_mixer at 24,100,120: 18000/20000 FE (1800 EU, 1800/2000 mB steam), progress 0/1000, 0 FE/t, water 0/16000 mB, active none, t=8318
  readout FE = 18000 (expected 18000), steam = 1800 mB (expected 1800)
  black_dye count = 1
  has(24,100,120) modern_industrialization:coal_dust x0: ok
```

What the numbers prove: both steam tiers expose **6 slots** and
their own slots (**20,000 FE / 2,000 mB** bronze, **40,000 FE /
4,000 mB** steel, capacity segments parsed from the readout); the
bronze tier runs the 200 EU row in its 120-tick wait to exactly
**18,000/20,000 FE (1,800/2,000 mB steam)** with exactly **2**
`cyan_dye` and both inputs consumed; the steel tier runs the same
row to exactly **38,000/40,000 FE (3,800/4,000 mB)** — the same
200 mB of steam, in half the ticks at its fixed 4 EU/t; and the
bronze fluid row runs coal dust + 50 mB of water (the tank reading
**water 50/16000 mB** before the run) to exactly **1** `black_dye`
for the same 200 mB, coal consumed, water drained to **0**. Slices
1–27 legs run green in the same pass, AU/AV/AW included.
`SELFTEST=material` inverts the AU mixer cyan assertion first (the
AX bronze inversion sits after it, as the brief asked, and fires
when reached) and fails `EXIT:1` as required:

```
== SELFTEST=material: only the material legs run, with the AU mixer cyan-dye assertion inverted first ==
  SELFTEST: expecting the mixer to have made no cyan dye (this must fail)
FAIL: SELFTEST flipped: the mixer made 2 cyan_dye from green and blue for exactly 2000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the `bronze_mixer` block + block entity (6 slots, 2,000 mB steam slot) | **tested** — AX/AY: placed and read back, `slots = 6`, capacity/steam segments parsed, FE readouts exact; give-accepted in AU |
| the `steel_mixer` block + block entity (6 slots, 4,000 mB steam slot) | **tested** — AX2: placed and read back, `slots = 6`, 38,000/40,000 FE exact; give-accepted in AU |
| the 12 fluid-free dye rows on the steam tiers | **tested (1 of 12 per tier in game)** — AX (bronze) and AX2 (steel): green+blue → exactly 2 cyan_dye for exactly 200 mB of steam, inputs consumed; the other 11 unit-pinned through the shared table (`the_mixer_rows_are_the_jars_rows`), which both tiers tick over |
| `black_dye.json` (the fluid row) on a steam tier | **tested** — AY: coal_dust + 50 mB water → exactly 1 black_dye for exactly 200 mB of steam, coal consumed, water 50 → 0; unit-pinned both ways (`a_bronze_steam_mixer_makes_one_black_dye…`, `a_steam_mixer_without_steam_or_water_starts_nothing`) |
| steam-less and water-less controls | **tested (unit)** — no steam starts nothing and spends nothing; coal dust without its water starts nothing on a steam tier |
| the fluid tanks as a capability surface | **declared and read** — four 16,000 mB tanks registered on both tiers; the tick consumes the input tanks from the same saved `fluids` list. A pipe/bucket fill in play is **not exercised** (the harness fill is the `fluid` control, as slice 27) |
| the steam slot as a real fluid tank | **not ported** — held as FE per slice 5; a `modern_industrialization:steam` tank is the recorded mod-fluid gap |
| the mixer's other 394 jar recipes | **not ported** — materials/petrochem rows read MI items and fluids beyond the dyes; counted from the jar census (407 mixer-type files, 13 carried) |
| slices 1–27 (regression) | **tested** — the full default leg PASSes in the same run, steam legs U/V, material legs AU–W and smelting legs included |

### Deviations this slice introduces

1. **Steam is modelled as FE**, as slice 5's steam pair and the coke
   oven already are: upstream's locked steam slot is a fluid input
   of `MIFluids.STEAM`; the pin keeps no mod fluid in a block-entity
   tank, so the same energy is stored as FE at the mod's own
   1 EU = 10 FE (20,000 / 40,000 FE). A steam pipe filling the slot
   through the fluid capability is therefore not modelled; the
   `energy` harness control fills the same store, as it does for
   the steam pair.
2. **11 of the 13 rows are unit-pinned on the steam tiers, not
   crafted there in game** — one generated shape; cyan (fluid-free,
   both tiers) and black_dye (fluid, bronze) prove it in game with
   the exact steam (the same recorded shape as slices 6–27).
3. **Changelog 0.2.27:** the bronze and steel steam mixers are
   registered over the same layout as the electric mixer (4 item
   inputs, 2 item outputs, 2×16,000 mB fluid inputs and outputs),
   running the jar's 13 mixer dye rows at their tiers' fixed rates
   on 2,000 mB (bronze, 2 EU/t) and 4,000 mB (steel, 4 EU/t) steam
   slots; package description updated to match. The carried jar-row
   count is unchanged at 419 (the steam mixers run the same 13 rows
   on two more machines, they add none).

## Next slice

From the jar census and the registration rows — the mixer family is
complete at all three tiers (407 mixer-type files counted, 13 dye
rows carried on bronze/steel/electric; the remaining 394 read
material and petrochem items and fluids):

- **Family:** the compressor (`bronze_compressor`, `steel_compressor`,
  `electric_compressor`) — the next `## Next slices` #5 machine of
  the same shape: `registerMachineTiers("Compressor", "compressor",
  COMPRESSOR, 1, 1, 0, 0, .., TIER_BRONZE | TIER_STEEL |
  TIER_ELECTRIC, 16)` (tag 2.5.12, lines 77–83), one item in, one
  item out, no fluid slots, so it needs a new `MachineRecipe`-shaped
  table over the jar's 92 compressor-type files (minus its compat
  files) — many over items this port already registers (ingots,
  plates, gems). Jar-first: re-verify the per-file eu/duration and
  which rows read only registered items before writing code; a row
  reading an unregistered item is `blocked(<item>)` per row.
- **Why it fits the tier:** same `machines` shape as slices 1–5 and
  27–28 — a new block entity per tier on the `SteamMachine`/`Mixer`
  pattern, no new hook expected, and it exercises the steam/FE
  modelling a third time.
- **In-game assertion:** electric compressor at 10,000 FE, insert
  one input of a carried non-compat row whose eu × duration the jar
  citation pins, wait its ticks, assert the readout falls by exactly
  eu × duration × 10 FE, exactly the row's output count, and the
  input consumed — then the same row on the bronze steam tier at
  20,000 FE steam (readout exact in mB) where the row's eu admits
  it; `SELFTEST=material` (extended, compressor leg after AU)
  inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 29 — the compressor family (2026-12-12)

**Pin** `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Package version **0.2.28**.

**The gap it closes.** Slice 28's `## Next slice`: *"The compressor family
(`bronze_compressor`, `steel_compressor`, `electric_compressor`) — ...
`registerMachineTiers("Compressor", "compressor", COMPRESSOR, 1, 1, 0, 0,
.., TIER_BRONZE | TIER_STEEL | TIER_ELECTRIC, 16)` ..., one item in, one
item out, no fluid slots, over the jar's 92 compressor-type files (minus
compat) ... Jar-first: re-verify eu/duration per file and which rows read
only registered items; a row reading an unregistered item is
`blocked(<item>)` per row."* Class `content`, tier `deep`; shape
`machines`, as slices 1–5 and 27–28. The 16 compat macerator files stay
out, untouched.

### The jar census and the gate (measured first, before any code)

Read directly from `Modern-Industrialization-2.5.12.jar` (9,256 entries;
evidence `compressor-census-gate.log`):

- **92 files** have `type == modern_industrialization:compressor`
  (`materials` 82, `compat` 5, `vanilla_recipes` 5) — the brief's 92,
  recounted, not trusted. A substring count gives 102 because the 10
  `modern_industrialization:implosion_compressor`-type files (a different
  multiblock machine) also match; they are not this slice's table.
- **Registration, read from tag 2.5.12**
  (`SingleBlockCraftingMachines.java` compressor row, lines 77–83):
  `"Compressor", "compressor", MIMachineRecipeTypes.COMPRESSOR, 1, 1, 0, 0,
  .., TIER_BRONZE | TIER_STEEL | TIER_ELECTRIC, 16` — one item input, one
  item output, **no fluid slots**. `registerMachineTiers` builds the steam
  tiers with `steamBuckets` 2 (bronze) / 4 (steel) ahead of that layout
  and the electric tier with `MachineTier.LV, 3200` (the macerator's
  32,000 FE buffer, base 8 EU/t, ceiling 32 EU/t); `MachineTier.BRONZE`
  is (2, 2) and `STEEL` is (4, 4). Steam is 1 mB = 1 EU
  (`SteamHelper`), so each row spends `eu x duration` mB of steam.
- **Per-row gate** against the current package (369 registered MI
  items by `horizon/item` + `horizon/block` basenames, plus vanilla):
  **83 files carry** (all eu 2 except `coal_block_to_diamond` eu 4 x
  6000 and `tungsten_tiny_dust_to_ingot` eu 32 x 2400; durations
  100/200/400/800 by material; every tag input here is a singleton in
  this port, so 83 files are 83 expanded rows), and **9 stay blocked per
  row**: the 5 compat/create files (`blocked(create:brass_sheet)`,
  `blocked(create:cardboard)`/`blocked(create:cardboard_block)`,
  `blocked(create:pulp)`, `blocked(create:belt_connector)` x2, one also
  `blocked(modern_industrialization:rubber_sheet)`); the 3
  blastproof_alloy rows (`blocked(modern_industrialization:blastproof_alloy_ingot)`
  in / `blocked(...:blastproof_alloy_plate)` out for `main`,
  `blocked(...:blastproof_alloy_plate)` in /
  `blocked(...:blastproof_alloy_curved_plate)` out for `plate`, and
  eu 32 x 600 `blocked(...:mixed_ingot_blastproof)` in /
  `blocked(...:blastproof_alloy_plate)` out for the compressor file);
  and `glass_bottle` (`blocked(c:glass_blocks)` — the tag resolves in
  neither the jar's shipped tags nor the 26.3 prepared tags, so no
  member is guessed). No new material item is registered by this slice:
  the gate runs against the package as slice 28 left it.
- **Steam admissibility:** bronze (max 2 EU/t) admits the 81 eu-2
  carried rows; steel (max 4) admits those plus eu-4
  `coal_block_to_diamond`; the eu-32 tungsten row starts on no steam
  tier. All 83 are in the electric machine's table (`eu <= 32`).

### The pin gate (measured before coding — verdict: expressible)

| part | pin surface | verdict |
|---|---|---|
| electric buffer/tick | the macerator's LV `block_energy` + `CrafterComponent` tick shape (`Compressor` over `COMPRESSOR_RECIPES`, one output slot) | expressible, reused |
| steam slots | slice 5/28 modelling: held as FE at 1 EU = 10 FE, insert-only (20,000 FE bronze / 40,000 FE steel); the pin keeps no mod fluid (`modern_industrialization:steam`) in a block-entity tank | expressible as FE, as slice 5 |
| fixed steam rate | a pure tick at the tier's EU (2 / 4), no overclock, over `can_start`/`apply_outputs` | expressible in `runtime.rs`, unit-tested |
| fluid slots | none upstream (`0, 0` in the registration), so no `block_fluids` declaration | nothing to model |

### What was built

| piece | where |
|---|---|
| `Compressor` (the LV crafter state over the compressor table: efficiency overclock, inputs taken at the start), `COMPRESSOR_RECIPES` (83 rows), `compressor_recipe` | `src/runtime.rs` (slice 29 section after `SteamMixer`) |
| `SteamCompressor` + `SteamCompressorTier` (fixed 2 / 4 EU/t, 2,000 / 4,000 mB slots held as FE), the three block ids and predicates | `src/runtime.rs` |
| `CompressorPart` / `SteamCompressorPart` (saved state, tick, first-tick slot materialisation), the three registrations (2 slots: input 0, output 1; LV / 20,000 FE / 40,000 FE buffers, insert-only; no fluid tanks), `compressor_state`/`store_compressor`, `steam_compressor_state`/`store_steam_compressor` | `src/lib.rs` |
| info readouts for all three tiers (electric: FE/EU + efficiency; steam: FE/EU/mB-steam); `energy` fills any tier clamped to its slot, `efficiency` accepts the electric compressor only, `fluid` refuses all three | `src/lib.rs` (`report`, `set`) |
| the `bronze_compressor`, `steel_compressor` and `electric_compressor` blocks: blockstates, models (tier casing + the jar's compressor front/top overlays), items, declarations, loot, lang, both block tags, creative tab, the jar's overlay textures (MIT) | `assets/`, `data/` — written by `tools/gen_compressors.py`, `--check` green |

**Hooks:** none added — three more Part registrations of the proven
shapes; `cargo horizon-mod check` counts **381 API items**, `Made for
11cd443`.

### The red proof

`sdk-test-red-compressors.log`, exit **101**: the six new tests written
first — `Compressor`, `SteamCompressor`, `SteamCompressorTier`,
`COMPRESSOR_RECIPES`, `compressor_recipe` and the tier ids did not exist
(47 errors, `cannot find type/value/function in this scope`).

### Green (final tree)

| step | evidence | result |
|---|---|---|
| tests | `sdk-ladder-compressors.log` (also canonical `sdk-test.log`) | **128 passed**, 0 failed (122 + 6 new) |
| lints / format | `sdk-ladder-compressors.log`, `sdk-fmt-compressors.log` | exit 0, 0 warnings; fmt write then fmt-check clean |
| generators | `sdk-ladder-compressors.log` (`gen_materials.py --check`, `gen_mixer.py --check`, `gen_steam_mixers.py --check`, `gen_compressors.py --check`, `gen_steam_pair.py --check`, `carry_recipes.py --compressor --check` matches (83 rows), `--mixer` and default counts, furnace `matches (3 rows)`) | exit 0 |
| check (source) + build 1 + 2 | `sdk-build-compressors.log` | exit 0, `Made for 11cd443`, 381 API items; builds **byte-identical** (`cmp`), no packed `Cargo.lock` (`rm -f Cargo.lock` before each) |
| package | `sdk-build-compressors.log` | **774,428 B**, SHA-256 `d8061a7e2fad7c9d718adaed0089d6d07ad51a25f6b58d791e6b86421ffe1740`, **1882 entries**, `0.2.28 (native-mod, format native-1/11cd443…/e59da909…, for 26.3)` |
| fits | `sdk-build-compressors.log` (copied as `sdk-fits-compressors.log`) | `11cd443  made for`, exit 0 |
| verify | `sdk-verify-compressors.log` | **1/1** (package==tree, tests 128 passed, skills PASS) |
| launcher | `launcher-build-compressors.log` | `native-11cd443-3fd6862a00db`, `Compiling modern_industrialization (1 of 1)`, 0.2.28 |
| in game | `evidence/modern_industrialization-e2e/e2e-compressors-default.log` | **PASS** + `EXIT:0` |
| fail-capability | `e2e-compressors-selftest.log` | **FAIL** + `EXIT:1` (below) |

Every cargo, launcher and e2e step ran through
`ports/tools/build-slot.sh` with `BUILD_LOCAL=1` and
`HORIZON_SDK_BASE=…/sdk/11cd443/channel` for check/fits/build/launcher,
invoked from the port directory for cargo steps and from the campaign
root for the launcher and e2e. The content generator's write ran as
plain python file generation; its `--check` ran inside the ladder
lease. The delivered `.hmod` in the port root is the byte-identical
build output above. The scene is headless; no visual claim is made.

### The in-game legs (quoted from `e2e-compressors-default.log`, legs BA/BB/BC)

```
== BA: slice 29's electric compressor runs its aluminum row, and one aluminum_ingot makes exactly 1 aluminum_plate for exactly 4000 FE ==
  give(modern_industrialization:electric_compressor) = {"given":1,"ok":true}
  … (bronze_compressor, steel_compressor, aluminum_ingot and aluminum_plate each give-accepted) …
  block(24,100,128) = modern_industrialization:electric_compressor
  slots(24,100,128) = 2
  set_energy(24,100,128) = 10000 FE
  modern_industrialization:electric_compressor at 24,100,128: 6000/32000 FE (600 EU), progress 0/1000, 0 FE/t, efficiency 0/36, active none, t=8509
  readout FE = 6000 (expected 6000)
  aluminum_plate count = 1
  has(24,100,128) modern_industrialization:aluminum_ingot x0: ok
== BB: slice 29's bronze steam compressor runs the same row on steam, and one aluminum_ingot makes exactly 1 aluminum_plate for exactly 400 mB of steam ==
  block(24,100,132) = modern_industrialization:bronze_compressor
  slots(24,100,132) = 2
  set_energy(24,100,132) = 20000 FE
  modern_industrialization:bronze_compressor at 24,100,132: 20000/20000 FE (2000 EU, 2000/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=8542
  modern_industrialization:bronze_compressor at 24,100,132: 16000/20000 FE (1600 EU, 1600/2000 mB steam), progress 0/1000, 0 FE/t, active none, t=8777
  readout FE = 16000 (expected 16000), steam = 1600 mB (expected 1600)
  aluminum_plate count = 1
  has(24,100,132) modern_industrialization:aluminum_ingot x0: ok
== BC: slice 29's steel steam compressor runs the same row on steam, and one aluminum_ingot makes exactly 1 aluminum_plate for exactly 400 mB of steam ==
  block(24,100,136) = modern_industrialization:steel_compressor
  slots(24,100,136) = 2
  set_energy(24,100,136) = 40000 FE
  modern_industrialization:steel_compressor at 24,100,136: 40000/40000 FE (4000 EU, 4000/4000 mB steam), progress 0/1000, 0 FE/t, active none, t=8804
  modern_industrialization:steel_compressor at 24,100,136: 36000/40000 FE (3600 EU, 3600/4000 mB steam), progress 0/1000, 0 FE/t, active none, t=8935
  readout FE = 36000 (expected 36000), steam = 3600 mB (expected 3600)
  aluminum_plate count = 1
  has(24,100,136) modern_industrialization:aluminum_ingot x0: ok
```

What the numbers prove: all three tiers expose **2 slots** at their
own buffers (32,000 FE electric, 20,000 FE / 2,000 mB bronze,
40,000 FE / 4,000 mB steel, capacity segments parsed from the
readout); the electric tier runs the 400 EU row in its 60-tick wait
to exactly **6,000/32,000 FE** for exactly **1** `aluminum_plate`,
input consumed; the bronze tier runs the same row to exactly
**16,000/20,000 FE (1,600/2,000 mB steam)** — 400 mB spent at its
fixed 2 EU/t; the steel tier runs it to exactly
**36,000/40,000 FE (3,600/4,000 mB steam)** — the same 400 mB at
4 EU/t. Slices 1–28 legs run green in the same pass, AU/AV/AW and
AX/AX2/AY included. `SELFTEST=material` inverts the AU mixer cyan
assertion first (the BA/BB compressor inversions sit after AY, as
the brief asked, and fire when reached) and fails `EXIT:1` as
required:

```
== SELFTEST=material: only the material legs run, with the AU mixer cyan-dye assertion inverted first ==
  SELFTEST: expecting the mixer to have made no cyan dye (this must fail)
FAIL: SELFTEST flipped: the mixer made 2 cyan_dye from green and blue for exactly 2000 FE, as it should
EXIT:1
```

### Coverage (every family this slice ships)

| family | state |
|---|---|
| the `electric_compressor` block + block entity (2 slots, LV buffer) | **tested** — BA: placed and read back, `slots = 2`, readout 6000/32000 FE exact; give-accepted in BA |
| the `bronze_compressor` block + block entity (2 slots, 2,000 mB steam slot) | **tested** — BB: placed and read back, `slots = 2`, capacity/steam segments parsed, 16000/20000 FE exact; give-accepted in BA |
| the `steel_compressor` block + block entity (2 slots, 4,000 mB steam slot) | **tested** — BC: placed and read back, `slots = 2`, 36000/40000 FE exact; give-accepted in BA |
| the carried compressor rows at the electric tier (83) | **tested (1 of 83 in game)** — BA: aluminum ingot → exactly 1 aluminum_plate for exactly 4,000 FE, input consumed; the other 82 unit-pinned (`the_compressor_rows_are_the_jars_rows`: count, unique ids, single certain in/out, eu/duration per pinned row across every family — ingot, double ingot, plate→curved, rod→ring, dust→gem/plate, vanilla) |
| the same rows at the steam tiers | **tested (1 eu-2 row per tier in game)** — BB (bronze) and BC (steel): the aluminum row for exactly 400 mB of steam, inputs consumed; eu admissibility unit-pinned (bronze admits eu ≤ 2, steel eu ≤ 4, neither admits the eu-32 tungsten row, which starts nothing and burns nothing on either) |
| steam-less control | **tested (unit)** — no steam starts nothing and spends nothing |
| the 5 compat/create compressor files | **blocked(create:brass_sheet / create:cardboard / create:pulp / create:belt_connector)** — foreign outputs this port does not register; unit-asserted absent from every carried row |
| the 3 blastproof_alloy compressor files | **blocked(modern_industrialization:blastproof_alloy_ingot)**, **blocked(...:blastproof_alloy_plate)**, **blocked(...:blastproof_alloy_curved_plate)**, **blocked(...:mixed_ingot_blastproof)** — none of the four items is registered here; unit-asserted absent |
| `vanilla_recipes/compressor/glass_bottle.json` | **blocked(c:glass_blocks)** — the tag resolves in neither the jar's shipped tags nor the 26.3 prepared tags; no member guessed, unit-asserted absent (`minecraft:glass_bottle` is no carried row's output) |
| `coal_block_to_diamond` (eu 4 x 6000) and `tungsten_tiny_dust_to_ingot` (eu 32 x 2400) | **unit-pinned only** — totals (24,000 / 76,800 EU) exceed every buffer, so neither finishes in game without mid-run refills; eu/duration/amounts pinned in `the_compressor_rows_are_the_jars_rows`, steam refusal pinned in `a_steam_compressor_starts_nothing_without_steam_or_above_its_tier` |
| the steam slot as a real fluid tank | **not ported** — held as FE per slice 5; a `modern_industrialization:steam` tank is the recorded mod-fluid gap |
| slices 1–28 (regression) | **tested** — the full default leg PASSes in the same run, material legs AU–W and smelting legs included |

### Deviations this slice introduces

1. **Steam is modelled as FE**, as slice 5's steam pair, the coke
   oven and slice 28's steam mixers already are: upstream's locked
   steam slot is a fluid input of `MIFluids.STEAM`; the pin keeps no
   mod fluid in a block-entity tank, so the same energy is stored as
   FE at the mod's own 1 EU = 10 FE (20,000 / 40,000 FE). A steam
   pipe filling the slot through the fluid capability is therefore
   not modelled; the `energy` harness control fills the same store,
   as it does for the steam pair.
2. **Nine of the 92 jar files are blocked per row** (the gate above):
   5 compat/create, 3 blastproof_alloy and `glass_bottle`
   (`c:glass_blocks` unresolved). No row was invented and no member
   guessed; when those items/tags land, the rows join the table by
   extending `COMPRESSOR_SELECTED` in the generator.
3. **`coal_block_to_diamond` (eu 4 x 6000 = 24,000 EU) and
   `tungsten_tiny_dust_to_ingot` (eu 32 x 2400 = 76,800 EU) are
   unit-pinned only**: each total exceeds any single buffer (32,000 FE
   electric, 20,000/40,000 FE steam), so neither can finish in game
   without refills mid-run; both are carried in the table at their jar
   eu/duration and start (electric) or refuse (steam, eu above the
   tier) exactly as upstream's tick decides.
4. **Changelog 0.2.28:** the compressor family is registered
   (bronze/steel/electric, 1 item in / 1 out, no fluid slots) with the
   jar's 83 gated-carried compressor rows — 502 jar rows carried in
   all (404 macerator, 2 coke oven, 13 mixer, 83 compressor); package
   description updated to match.

## Next slice

From the jar census and the registration rows — the compressor family
is complete at its gate (92 compressor-type files counted directly,
83 carried on bronze/steel/electric, 9 blocked per row above):

- **Family:** the wiremill (`steel_wiremill`, `electric_wiremill`) —
  `## Next slices` #5's next same-shape machine:
  `registerMachineTiers("Wiremill", "wiremill", WIREMILL, 1, 1, 0, 0,
  .., TIER_STEEL | TIER_ELECTRIC, 16)` (tag 2.5.12, lines 141–146), one
  item in, one item out, no fluid slots, over the jar's 13
  wiremill-type files (counted directly at this slice's recording:
  10 plate→wire rows eu 2 — aluminum 200t, platinum 200t, kanthal/
  superconductor 400t, the rest 100t — whose wire outputs slice 17
  already registers, and 3 fine-wire rows whose outputs
  `copper_fine_wire`/`electrum_fine_wire`/`platinum_fine_wire` this
  port does not register). Jar-first gate as this slice: carry the
  10, `blocked(<fine_wire item>)` per fine-wire row.
- **Why it fits the tier:** same `machines` shape as slices 1–5 and
  27–29 — a new block entity per tier (steel steam at 4 EU/t on a
  4,000 mB slot, electric LV) on the `SteamCompressor`/`Compressor`
  pattern, no new hook expected.
- **In-game assertion:** electric wiremill at 10,000 FE, insert one
  `aluminum_plate`, wait its 50 ticks (eu 2 x 200 = 400 EU at the LV
  base rate), assert the readout falls to exactly **6,000/32,000 FE**,
  exactly **2** `aluminum_wire`, plate consumed — then the same row
  on the steel steam tier at a full 40,000 FE slot, readout exactly
  **36,000/40,000 FE (3,600/4,000 mB steam)**; `SELFTEST=material`
  (extended, wiremill leg after AU) inverts it to `FAIL`/`EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Next slices (in dependency order)

1. ~~**The steam pair** (`bronze_macerator`, `bronze_furnace`) on the same tick: a
   steam input slot and the `SteamCraftingMachineBlockEntity` numbers, so the
   bronze age plays before electricity.~~ **Done (slice 5):** both bronze steam machines on
   the 2,000 mB slot at 2 EU/t, the furnace over vanilla's smelting rows.
2. ~~**The material recipes**: register the dust→ingot and ore→crushed chains
   (`c:ores/*`, `c:dusts/*`) with the MI items they need, which grows the
   macerator's table back toward the jar's 324 and makes the dusts useful.~~
   **Partly done (slice 6):** the six crushed dusts whose output exists are
   registered with their ore → crushed → dust rows (macerator 33 → 49 rows)
   and the jar's iron/copper/gold dust-to-ingot rows ride in the bronze
   furnace (67 → 70). **All twelve crushed dusts and their dusts are now
   registered (slice 7, 0.2.6)** with the four further crushed → dust rows the
   jar registers (macerator 49 → 53); chromium/manganese crushed dusts have no
   macerator row in the jar (centrifuge/chemical-reactor route).
   **Done (slice 8, 0.2.7):** the nine MI ore blocks (bauxite, lignite coal,
   monazite, salt stone+deepslate, quartz stone) are registered with their
   `c:ores` tags and drops, and their nine ore → crushed rows carried
   (macerator 53 → 62). **Done (slice 9, 0.2.8):** the 32 MI material ingots
   with their dusts (and the eight raw metals with a raw-metal → dust row)
   registered with their `c:ingots`/`c:dusts`/`c:raw_materials` tags, and
   their 40 ingot/raw → dust rows carried (macerator 62 → 102). What is
   **Done (slice 10, 0.2.9):** the fifteen MI ore blocks for the nine
   ore → raw materials (antimony, lead, nickel, tin, tungsten, uranium
   stone+deepslate; iridium, platinum, titanium stone only — the jar
   corrects slice 9's grouping for iridium) with `raw_platinum`/
   `raw_titanium`, and their fifteen ore → raw rows carried (macerator
   102 → 117; 207 rows remain by the 324 denominator). **Done (slice 11,
   0.2.10):** the jar's 25 `<mat>_double_ingot` items registered with their
   25 double-ingot → dust rows carried (macerator 117 → 142; 182 rows
   remain by the 324 denominator). **Done (slice 12,
   0.2.11):** the jar's 29 plain `<mat>_plate` items whose dust exists
   (plus `carbon_dust`) registered with their 29 plate → dust rows carried
   (macerator 142 → 171; 153 rows remain by the 324 denominator; the jar's
   `blastproof_alloy_plate`/`nuclear_alloy_plate` have no dust or plate row
   and stay unregistered). What is left:
   the ~153 rows gated on gears, rods, wires and tiny dusts.
3. **A data-driven recipe type** — **half done (slice 3):** the coke oven's kind is registered, shipped
   as data and readable by another mod (`Host::recipes_of_type`); the oven's own table is still a
   constant. What is left: make the tick read the data (then both jar recipes stop being code).
4. **The item/fluid pipes and the LV cable**: MI energy is its own cable tier;
   with API 142's move helper a cable slice can wire machines together.
5. **The electric machines that are the same shape** (furnace, compressor,
   cutting machine, mixer, packer, unpacker, wiremill) — each adds its recipe
   type and slots to the same runtime.
6. ~~**The multiblocks** (coke oven, blast furnace, distillation tower): controllers,
   hatches and shape matching, a slice of their own.~~ **Partly done (slice 2):** the shell
   template, the controller, `formed` and the coke oven. What is left, in order:
   6a. ~~**The hatches** (`bronze_item_input_hatch`, `bronze_item_output_hatch`,
       `bronze_fluid_input_hatch`, `bronze_fluid_output_hatch`): a block per hatch type, its own
       one-slot container/tank, the controller aggregating them.~~ **Done (slice 3):** the four
       bronze hatches, the per-position `HatchFlags`, the item pump through the shell, the
       `bronze_plated_bricks`/coil companions and the readable coke recipe kind are in.
       ~~**The energy hatch family** (`lv_energy_input_hatch` etc.) — the add-on's fifth hatch
       kind.~~ **Done (slice 4):** the ten energy hatches (five cable tiers, in and out), their
       tier buffers, the shell accepting them where a hatch may go and the controller aggregating
       an input hatch's energy into its run. What is left for `industrialization_overdrive`: its
       own **controller** (a `deep` block with its own 3×3×4 shape, which the port's own matcher
       already proves), its **pyrolyse oven recipe type** (the SDK has no data-driven machine recipe
       type yet, notes §Migration gap 1 — its recipes proxy the coke oven kind, which slice 3
       registered) and **creosote** (6c).
   6b. **The steam blast furnace** (`steam_blast_furnace`, the mod's own `fire_clay_bricks`
       over 3×3×4) on the same machinery, plus `fire_clay_bricks` and its recipe.
   6c. **A fluid tank for a mod's own fluid** (`modern_industrialization:steam`, `creosote`) —
       the recorded gap (`Registrar::block_fluids` exists; the harness cannot fill it, a mod fluid's
       `fluid_insert` does not land in a BE tank, and the coke oven's creosote output is the first
       thing it would carry).
   6d. **The distillation tower, heat exchanger, vacuum freezer, implosion compressor, fusion
       reactor** — each a `ShapeTemplate` with pipes and tier data maps (data maps are the tier
       surface the ledger notes as not yet used by any port).

## Reviewer repairs (2026-11-11) — PR review items and what changed


Each item below is quoted from `ports/_shared/horizon-mods/reviews/pr-*-modern_industrialization.md` (the review is the specification), with what this repair did about it.

- **Reviewer:** `support.rs` erased other mods' energy declarations
  **Repair:** Fixed: `on_block_entity_energy` returns for any block it does not own instead of assigning `None`. Tests: `the_energy_hook_declares_the_macerators_buffer` and `the_energy_hook_leaves_another_mods_declaration_alone`.
- **Reviewer:** mutation commands accept any block entity at the position
  **Repair:** Fixed: both commands check `runtime::is_macerator(entity.id)` before reading or storing macerator state and answer "That block entity is not an electric macerator; nothing was changed." Test: `the_mutation_commands_only_touch_this_slices_machine`.
- **Reviewer:** licence notice
  **Repair:** `LICENSE` + `LICENSE-NOTICE.md` in the `.hnmod`; `data/modern_industrialization/license/` in the carried `.hmod`; copyright `2020 Azercoco & Technici4n`.
- **Reviewer:** truncated description
  **Repair:** Rewritten: the run description, the 34/324 recipe count and the recipe-table limitation are complete sentences.
- **Reviewer:** registry artifact delivery
  **Repair:** **Staging (orchestrator, not ours)**: the artifact is not in registry release/staging as `<sha256>.<ext>`; the orchestrator answers it with `horizon-mods#686` (no write access to the registry's releases). Every repackaged artifact below has a fresh sha256 for that re-push, and the author release must be re-uploaded from the port repository.

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Repair verification (2026-11-11/12)

- Staged `check`: check exit 0 (`ports/_shared/evidence/repair-2026-11-11/modern_industrialization-check.log`)
- Embedded tests: embedded **27 passed; 0 failed** (`ports/_shared/evidence/repair-2026-11-11/modern_industrialization-test.log`, the three new hook/command tests included)
- In-game: e2e **PASS** + `EXIT:0` (`ports/_shared/evidence/repair-2026-11-11/modern_industrialization-e2e.log`): buffer, recipes, overclock, save/relaunch
- `cargo test` (standalone lib), `cargo clippy --all-targets -- -D warnings` and
  `cargo fmt --check` are clean in the port; the artifacts were built twice and
  hash identically (`registry.toml` carries the sha256 above).
- Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices,rust-port


## Migration to the SDK format (2026-11-18)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`; the registry closed PR
**#838** with that reason. This port is now **one flat `.hmod`** — code and content in the same
package — built by `cargo horizon-mod build` against the pinned SDK:

- SDK nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (2026-11-18), mixins
  **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher 0.2.78, rust 1.99.1,
  `content_api 0.2`, package format 6.
- `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]` (the block and the nine dusts are
  declarations under `data/`), `[native] game = "26.3"`, `horizon`/`mixins` at the commits above.
- **Class `content`, tier `deep`; slice shape `machines`** (unchanged): a block entity type, its
  Part, an item container, an FE capability, a recipe tick and a command.

### File map (old → new)

| Old (retired `.hnmod`) | New (flat SDK package) |
|---|---|
| `Cargo.toml` (`[lib] path = "mixins/…/runtime.rs"`) | `Cargo.toml` — the crate is `src/lib.rs`; `horizon-mod-api` comes from `.horizon/sdk/` (fetched, never packed in the sources) |
| `mixins/<id>/horizon-mixin.toml` (the plan) | `horizon-mod.toml` — the only manifest, and the only identity |
| `mixins/<id>/runtime.rs` | `src/runtime.rs` — **byte-identical**, SHA-256 `0f3b451a2371ec6ddbcb28fe3b07af3a2d358d843d0960a3ad0bef5f05a28c7b`, its **27 tests green** |
| `mixins/<id>/support.rs` | folded into `src/lib.rs` (register + Part + commands); no support module and no per-hook helper files exist any more |
| `mixins/<id>/{block_entity,ticks,container,energy,tick,register,perform}.rs` | methods of `impl mod_api::Hooks` / `impl BlockEntityPart` in `src/lib.rs` |
| `mixins/<id>/embedded_content.rs` + the `content_root` target injection | **gone**: the package carries `assets/` and `data/` itself, so nothing is written to `.horizon-cache/` and no dev list is appended |
| `mixins/<id>/data/<id>-content.hmod`, `content/…hmod`, `<id>.hnmod` | one `modern_industrialization.hmod` (48,563 B, SHA-256 `e78721b80ec26c55bae5c3cd90d157cae1663932d438bc4559bb6385753ba5ca`, 60 entries) |
| `compatibility.json`, `rust-toolchain.toml`, `native-hooks.json` | removed: `[native]` in the manifest is the pin, and the SDK toolchain is the SDK's |
| `tools/{horizon.py,package.py,package.sh,stamp_license.py,hmod-load.sh}` | removed; `cargo horizon-mod build|check|fits` replace them. `tools/carry_recipes.py` stays (it generates the recipe table), `tools/e2e.sh` is kept **retired** (see gaps) |

### Helper → hook table (7 mapped, 0 hooks lost, 1 retired target, 2 API gaps)

| Old helper (`.hnmod`) | Old hook / target | New SDK construct | State |
|---|---|---|---|
| `block_entity.rs` → `on_block_entity` | `block_entity` v1 (15) | `Registrar::block_entity_type("electric_macerator").blocks(&["electric_macerator"]).build()` declares the type, and `BlockEntityPart::block_entity` answers the initial saved data (`Some(Compound::new())`) — the machine starts empty, as `EnergyComponent`/`CrafterComponent` do | **kept** |
| `ticks.rs` → `on_block_entity_ticks` | `block_entity_ticks` v1 (15) | `BlockEntityPart::block_entity_ticks` sets `event.ticks = true`; the part is attached to the type and the game asks it **by block** (`a_block_entity_part_answers_by_block_and_by_entity_type`, SDK test) | **kept** |
| `container.rs` → `on_block_entity_container` | `block_entity_container` v1 (16) | `Registrar::block_container(&block, ModContainer{ slots: 5, faces: all six faces reach every slot, inputs: [0], outputs: 1..=4, menu: none })` — the game's own `horizon:items` provider, so hoppers/pipes reach it without a hook | **kept** (declaration, not a hook) |
| `energy.rs` → `on_block_entity_energy` | `block_entity_energy` v1 (142) | `Registrar::block_energy(&block, ModEnergyBuffer{ capacity: 32_000, max_insert: 32_000, max_extract: 0, insert both })` — the amount is the int `energy` in the saved compound, which the tick writes and the capability reads | **kept** (declaration, not a hook) |
| `tick.rs` → `on_block_entity_tick` | `block_entity_tick` v1 (17) | `BlockEntityPart::block_entity_tick(host, event)`: `event.pos`, `event.entity` (Deref → `nbt`/`items`/`data`), `*event.reply = Unchanged` when nothing ran (no chunk dirty) | **kept** |
| `register.rs` → `on_register_commands` | `register_commands` v1 (8) | `Hooks::register_commands` pushing `Command::new` / `Command::op(…, 2)` into `event.commands` | **kept** |
| `perform.rs` → `on_perform_command` | `perform_command` v1 (8) | `Hooks::run_mod_command` returning `Flow::Cancel`; the raw line became a parsed `CommandInvocation` (`literals`, `BlockPos`/`Integer` arguments, execution dimension), and feedback is `host.commands().feedback(Text::literal(…))` | **kept** (typed in, so no `split_whitespace` and no word-index parsing) |
| `embedded_content.rs` | `content_root` target (AE2 pattern) | the flat package's own `assets/` + `data/` with `capabilities = ["registries"]` | **retired** — the container split it worked around is gone |

Host calls the new glue uses, per old call it replaces:

| Old game call | New |
|---|---|
| `game.native_with_mod_block_entity(pos, …)` | `host.block_entity(level, pos)` → `BlockEntityRef`, then `entity.data(host)` / `entity.kind(host)` |
| writing a block entity's keys from a command | `entity.merge_data(host, Compound)` (as `/data merge block`: reload, `setChanged`, client update) |
| `entity.nbt` read/write inside the tick | `event.entity.nbt` (`ModBlockEntityFields`), kept by the default `BlockEntityTickReply::Changed` |
| `game.world.modified.insert(…)` (`mark_modified`) | the reply: `Changed` dirties the chunk and notifies comparators, `Unchanged` does neither |
| `game.res.items().get(id).max_stack` | `host.item_key(&Identifier)` + `host.max_stack_size(key)` |
| `game.native_feedback(Text::literal(…))` | `host.commands().feedback(Text::literal(…))` |
| `game.world.game_time` (`t=` in the info line) | `entity.level(host)` → `level.game_time(host)` |

### Gaps recorded by this migration (not faked)

1. **No machine-recipe registry.** The SDK still has no data-driven machine recipe type: the
   package can declare *crafting* recipe serializers (`CraftingRecipeHandler`), not a machine's own
   processing recipe. The 33-row table therefore stays a `const` in `src/runtime.rs`, and adding a
   recipe is a code change. Issue shape: "a mod-registered, data-driven machine recipe type" (same
   gap as slice 1; the migration did not close it).
2. **No level in the block entity tick event.** `BlockEntityTickEvent` carries `pos` and the
   entity, not its level, so the chance-output roll cannot be seeded from the world's game time as
   the `.hnmod` glue did. It is seeded from the position and the buffer the machine holds instead
   (`roll_seed`). Every carried recipe is certain (`permille = 10_000`), so nothing observable
   depends on it today; a future chance recipe would roll the same at the same position and buffer.
   Issue shape: "the owning level in `block_entity_tick`, or a game-time read that needs no level".
3. **No in-game run at this pin — the honest limit of this slice.** The SDK pin `0b14f8a` has no
   game binary on this machine: `cargo horizon-mod run` needs a `horizon-client` built from the
   same SDK, and the campaign's binaries are `1d63e0a5`/`41f822b6` (a `.hnmod` game cannot load an
   SDK package). `tools/e2e.sh` is kept retired as the scenario specification. What is verified
   today: the SDK compiles the mod for native **and** wasm (`cargo horizon-mod check`, exit 0, 261
   API items), the package passes `check` and `fits` at `0b14f8a`, `cargo test` runs the pure core's
   **27 tests**, and `clippy -D warnings`/`fmt --check` are clean. The in-game claims of slice 1
   (buffer, recipes, overclock, save/relaunch) were verified at pin `1d63e0a5` and are **not**
   re-verified here; the next slice with a game binary must re-run `tools/e2e.sh`.
4. **`block_entity_ticks` by block, not by type.** The ticker question is asked per *block* (SDK
   test `a_block_entity_part_answers_by_block_and_by_entity_type`) and the Part is attached to the
   *type*; the registrar files a type's part under each of the type's blocks, which is what makes
   `event.ticks = true` reach `modern_industrialization:electric_macerator`. If a later port sees a
   machine that never ticks, check the type's `blocks(…)` list first — that is the one wiring the
   compile cannot prove.
5. **`ModContainer` has no per-slot player rule at this pin either** — but `menu_slot_rules` now
   documents "registered vanilla and mod menus", so the GUI that slice 1 deferred (and the
   output-slot protection it needs) is a *slice* gap with a plausible route, not a hard API hole.
   Still no menu, no `active` block state, no orientation, no side configuration.

### Deviations this migration introduced

- `/modern_industrialization info` now answers `That block entity is not an electric macerator.`
  for another mod's block entity instead of printing a zeroed machine readout; the two mutation
  usages refuse it as they already did. A user notices only a clearer message.
- The mutation usages merge **only** the keys they change (`energy`, `efficiencyTicks`,
  `maxEfficiencyTicks`) instead of rewriting the whole saved compound, so another mod's keys on the
  same block entity survive a harness control. Upstream has no such command; this is harness-only.
- `ModEnergyBuffer` is built field by field although `cargo horizon-mod check` advises ending it
  with `..Default::default()`; `clippy::needless_update` refuses that today (all five fields are
  named). A field added to the struct in a later build makes the line fail to compile, which the
  check reports — the safe failure.
- `Cargo.toml`'s `[lib]` section is gone: the crate is `src/lib.rs` with `pub mod runtime`, which is
  the SDK layout, so `cargo test` builds the SDK once and then runs the same 27 tests.

### Build, check and package (commands, and what they printed)

All compile steps ran through the campaign slot registry; `BUILD_LOCAL=1` because the second box
has neither the SDK, the `wasm32-unknown-unknown` target nor the SDK's toolchain, so forwarding
cannot work for this package.

```sh
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-mi --port ports/modern_industrialization \
    --step check -- cargo horizon-mod check
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-mi --port ports/modern_industrialization \
    --step build -- cargo horizon-mod build
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-mi --port ports/modern_industrialization \
    --step check -- cargo horizon-mod check modern_industrialization.hmod
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-mi --port ports/modern_industrialization \
    --step check -- cargo horizon-mod fits modern_industrialization.hmod
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-mi --port ports/modern_industrialization \
    --step test -- cargo test --offline
```

| Step | Result |
|---|---|
| `cargo horizon-mod check` | exit 0; `Modern Industrialization uses 261 items of the API (4 Part kinds, 1 capability, 59 fields or variants, 8 hooks, 12 hook arguments, 2 macros, 82 methods, 19 traits, 74 types). Made for 0b14f8a.` |
| `cargo horizon-mod build` | exit 0; `Built ./target/horizon-mod/modern_industrialization.hmod`; two builds byte-identical (`e78721b8…`) |
| `cargo horizon-mod check <hmod>` | exit 0; `modern_industrialization 0.2.0 (native-mod, format native-1/0b14f8ac…/e59da909…, for 26.3)`, **48,563 bytes**, SHA-256 `e78721b80ec26c55bae5c3cd90d157cae1663932d438bc4559bb6385753ba5ca`, unsigned |
| `cargo horizon-mod fits <hmod>` | exit 0; `Modern Industrialization: 0b14f8a made for` |
| `cargo test --offline` | **27 passed; 0 failed** (the byte-identical `runtime.rs`) |
| `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings |
| `cargo fmt --check` | clean |

Evidence: `ports/_shared/evidence/modern_industrialization/sdk-{check,check-package,build,test,clippy,fits}.log`.

### Traps for the next SDK port

- `cargo horizon-mod check` refuses **any** folder path it does not know (`error: unexpected
  package path: mixins/…`), so the retired layout has to be deleted before the first check, not
  after.
- The check compiles for **wasm32 as well as native**: a machine without
  `rustup target add wasm32-unknown-unknown` fails with `can't find crate for core`. It is a
  one-time, per-machine install.
- `cargo horizon-mod check` prints advisories (field-by-field struct literals, unknown-path notes)
  with exit 0; `clippy -D warnings` can then refuse the `..Default::default()` the same tool
  suggested (`needless_update`). Prefer explicit fields when every field is named.
- A *content* `cargo horizon-mod build` refuses a folder with a `Cargo.toml`; the **native** build
  accepts it and packs `horizon-mod.toml`, `Cargo.lock`, `Cargo.toml`, `LICENSE`,
  `LICENSE-NOTICE.md`, `README.md`, `src/`, `uses.json` and `assets/`+`data/`. Whatever lands in
  the package root is shipped, so a root README is a **user-facing** document here.
- The `.hmod` is written to `target/horizon-mod/`; it must be copied to the port root, because
  `target/` is disposable.
- The `data/**/horizon/*.json` declarations are the same shape a pure content `.hmod` uses; the
  native package needs no `native_blocks`/`native_items` and no embedded `.hmod`, because the
  package *is* content and code at once.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Migration verification (2026-11-18)

Everything in the table above was re-read from the logs in
`ports/_shared/evidence/modern_industrialization/` before this line was written: `sdk-check.log`
(exit 0, 261 API items), `sdk-build.log` (two builds, one sha256), `sdk-check-package.log`
(48,563 B, `e78721b8…`), `sdk-fits.log` (`0b14f8a made for`), `sdk-test.log`
(`27 passed; 0 failed`), `sdk-clippy.log` (exit 0).

## Packaging gate and in-game leg (2026-11-20)

The package carried a packed `Cargo.lock` (60 entries): `cargo test` writes one into the port
directory and `cargo horizon-mod build` packs the directory's file list. Rebuilt with
`rm -f Cargo.lock` before **each** build — twice, byte-identical — and nothing else changed:

| step | command | result |
|---|---|---|
| lock | `rm -f Cargo.lock` before every build | absent before both builds and after them |
| tests | `cargo test --offline` | **27 passed**, 0 failed, exit 0 (`evidence/modern_industrialization/sdk-test.log`) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** (`sdk-clippy.log`) |
| format | `rustfmt --edition 2024 --check src/*.rs` | exit 0 (`sdk-fmt.log`) |
| build 1 + 2 | `cargo horizon-mod build`, `cmp` | **byte-identical** (`sdk-build.log`, `sdk-build-2.log`) |
| package | `unzip -l modern_industrialization.hmod` | **46,217 B**, SHA-256 `759795e7a99304cceb3f7d28ed00382cf8f5f4dbe00144912d7c06a3f620eca0`, **59 entries**, `no packed Cargo.lock` |
| package check | `cargo horizon-mod check modern_industrialization.hmod` | exit 0 (`sdk-check.log`) |
| fits | `cargo horizon-mod fits modern_industrialization.hmod --build 0b14f8a` | exit 0, *"0b14f8a made for"* (`sdk-fits.log`) |
| gate | `python3 ports/tools/verify-sdk-package.py modern_industrialization` | **1/1** |
| in-game (modded) | `launcher-game.sh build … --rebuild` then the leg | **FAIL** + `EXIT:1` (`evidence/modern_industrialization-e2e/e2e-launcher.log`) |

`tools/e2e.sh` was re-pointed from the retired `.hnmod` ladder (`.horizon-cache`, `--dev-mod`,
`content/…hmod`) at the launcher-built game; the control is the same Nightly without the package
(`GAME=$CONTROL_GAME`). The leg passes A (the block, its block entity and the `/… info` readout are
there) and fails at B's first item insertion:

```
== B: control — input, no energy, nothing happens ==
  block(0,100,4) = modern_industrialization:electric_macerator
ctl container 0 100 4 minecraft:stone 1 -> {"error":"container is full"}
```

`ctl container 0 100 4` alone answers `{"slots":[]}`: the placed macerator's block entity exposes
**no item slots** to the engine, although `r.block_container` is called with a 5-slot
`ModContainer` and the same shape works for `charginggadgets` at this pin (its leg's
`ctl container` inserts and burns a coal). Reproduced with both placement paths (`setblock` and
`ctl place --item`). That pass changed nothing in `src/`; the fix is the next section.

## The declared container the game could not see (2026-11-20)

**Defect.** A freshly placed macerator answered `ctl container 0 100 0` with `{"slots":[]}` and
refused an insert with `{"error":"container is full"}`, although `register` declares a five-slot
`ModContainer` for the block. The block, the block entity and `/modern_industrialization info` were
all there — only the item slots were missing.

**Root cause (the difference from `charginggadgets`).** A mod block entity is created with
**empty** `items` (`block_entity_for_block` → `ModBlockEntityFields { nbt: initial, ..Default }`,
`horizon-client/src/game/native_hooks/shared.rs:1949`), and the engine sizes that vector to the
declared container only in the `Changed` branch of the tick write-back
(`api_block_entity_tick`, `horizon-client/src/game/modding/block_entity_tick_reply.rs`:
`if changed { if entity.items.len() < slots { entity.items.resize(slots, None); } … }`). An
`Unchanged` reply "discards this Part's payload edits: no reply snapshot is encoded, decoded or
applied", so an idle tick throws the normalisation away. A save keeps only the occupied slots
(`save/block_entity_encode.rs` writes `Items` only when a slot is occupied; the decoder pops the
trailing empty ones), so a **reloaded** machine starts empty again and needs the same first
`Changed` tick.

`charginggadgets` never meets the trap because its first tick answers `Changed` for another
reason: it has a menu, and `event.entity.data` (`data_slots()`, four values) differs from the fresh
entity's empty `data`, so `data_changed` forces the write-back that materialises its two slots.
This port has no menu and no `data`, so its idle tick answered `Unchanged` on the very first tick
and the machine never got any slots — nothing could be inserted, so nothing ever changed, so it
never would.

**Fix.** The tick now writes its payload back once per entity lifetime, which is the tick the
engine sizes the slots on:

```rust
let slots_ready = !fields.data.is_empty();
if !slots_ready {
    fields.data = vec![SLOTS_READY];
}
…
if tick.active || tick.crafted.is_some() || state != before {
    store(&mut fields.nbt, &state);
} else if slots_ready {
    *event.reply = BlockEntityTickReply::Unchanged;
}
```

`data` is the one payload field nothing saves (its own documentation says "which the mod sets and
nothing saves"), so it is empty exactly on a fresh entity *and* after every reload — the two
moments the slots have to be materialised. After that tick the idle path keeps its
`Unchanged` reply, so a machine that is doing nothing still does not dirty its chunk, advance its
revision or notify comparators. The alternative — always answering `Changed` — would also work and
is one line shorter, but it dirties the chunk every tick for the machine's whole life.

**Is this the port's defect or the engine's?** The API's contract for `block_entity_tick` says the
payload's `items` must keep "their count: as many as its container has", which the snapshot already
does — the entity's *own* vector is what only a `Changed` tick grows, and no API call can grow it
(`BlockEntityRef::set_item_slot` returns early when the slot already reads empty). So the port
cannot materialise the slots except through a write-back, and a write-back is what it now makes.
An engine that sized `items` to the declared container when it created the entity (as
`open_mod_menu` already does when a menu opens) would make the flag unnecessary; that is worth an
upstream note, not a blocker. No upstream report filed.

**Test that pins it.** `tools/e2e.sh` gained `expect_slots X Y Z COUNT` and asserts **5** in A (a
fresh machine) and again in G, right after the save → quit → relaunch. Watched red on the unfixed
package (`evidence/modern_industrialization-e2e/e2e-red-slots.log`:
`slots(0,100,0) = 0` / `FAIL: … exposes 0 item slots, expected 5: {"slots":[]}`) and green after the
fix (`slots(0,100,0) = 5` both times, with the whole run reaching `PASS` + `EXIT:0`).

**Version.** Stays `0.2.0`: the fixed package has never been published, so no consumer holds an
older `0.2.0`.

### Verification after the fix (2026-11-20)

All steps through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1` (the SDK path needs the fetched
`.horizon/sdk`), `rm -f Cargo.lock` before every build, `CARGO_INCREMENTAL=0`, no `--target-dir`.

| step | command | evidence | result |
|---|---|---|---|
| tests | `cargo test --offline` | `evidence/modern_industrialization/sdk-test.log` | **27 passed**, 0 failed, exit 0 |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `sdk-clippy.log` | exit 0, 0 warnings |
| format | `rustfmt --edition 2024 --check src/*.rs` | `sdk-fmt.log` | exit 0 |
| build 1 + 2 | `cargo horizon-mod build`, `cmp` | `sdk-build.log`, `sdk-build-2.log` | **byte-identical**, `db21a20b…4873` |
| package | `unzip -l modern_industrialization.hmod` | — | **46,651 B**, SHA-256 `db21a20b6c16790ac097831a9d936b803d2c69849b357f7aa2d2105031dc4873`, **59 entries**, no packed `Cargo.lock` |
| package check | `cargo horizon-mod check modern_industrialization.hmod` | `sdk-check.log` | exit 0 |
| fits | `cargo horizon-mod fits modern_industrialization.hmod --build 0b14f8a` | `sdk-fits.log` | exit 0, *"0b14f8a made for"* |
| gate | `python3 ports/tools/verify-sdk-package.py modern_industrialization` | — | **1/1** |
| in-game (modded) | `launcher-game.sh build modern_industrialization`, then the leg | `evidence/modern_industrialization-e2e/e2e-launcher.log` | **PASS** + `EXIT:0`; A `slots(0,100,0) = 5`, G after relaunch `slots(0,100,0) = 5` |
| in-game (control) | `GAME=$CONTROL_GAME`, same command | `e2e-launcher-control.log` | **FAIL** + `EXIT:1` (`expected modern_industrialization:electric_macerator at 0,100,0, got 'minecraft:air'`) |
| fail-capability | `SELFTEST=1` | `e2e-launcher-selftest.log` | **FAIL** + `EXIT:1` (`SELFTEST flipped: the machine with no energy made nothing, as it should`) |
| logs gate | `python3 ports/tools/check-e2e-logs.py modern_industrialization-e2e --strict` | — | **4 ok, 0 missing-exit, 0 bad-exit** |

### Registry fit-gate repair (2026-11-20) — `uses.json` named a local type as an SDK type

The reviewer's finding (`levzzz5154`): the generated `uses.json` mapped the port's **local**
`Recipe` (`src/runtime.rs:89`) to the SDK's `type:Recipe`, so `fits` refused the package against
any build other than the one it was made for:

```
f00125f  does not fit: 1 item changed
    the type `Recipe` can no longer be built with a literal, and `src/runtime.rs:437` builds it
```

Root cause: `uses.json` is a **source-text scan** (`cargo horizon-mod check --uses`). It resolves
a name against the SDK surface by name, so the local `Recipe` literal at `RECIPES[0]` was recorded
as the SDK type with `"built": "full"`, the SDK type's field list and `built_at:
src/runtime.rs:437`. `fits` refuses a `built: full` entry when the target type is not
constructible (`constructible: false`; the SDK type is `#[non_exhaustive]`). The scan is
regenerated by every build, so rebuilding at the same pin produces the same false entry; the
honest fix is to rename the local type so the table is true. `uses.json` was not hand-edited.

Fix: `Recipe` → `MaceratorRecipe` in `src/runtime.rs` and in the generator
`tools/carry_recipes.py` (which emits the table); no row, number or behaviour changed. The scan
now records no `type:Recipe` at all (this package never names the SDK type), so the false
`built: full` entry is gone.

| step | command | evidence | result |
|---|---|---|---|
| tests | `cargo test --offline` | `sdk-test.log` | **27 passed**, 0 failed, exit 0 |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `sdk-clippy.log` | exit 0, 0 warnings |
| format | `cargo fmt --check` | `sdk-fmt.log` | exit 0 |
| build 1 + 2 | `cargo horizon-mod build` twice, `cmp` | — | **byte-identical** |
| package | `sha256sum; stat -c%s` | — | **46,145 B**, SHA-256 `e495ddae3a5d63d81555b209a85dd5e9617267566fa3015f35397da6922f8a14`, 59 entries, no packed `Cargo.lock` |
| package check | `cargo horizon-mod check modern_industrialization.hmod` | `sdk-check.log` | exit 0 |
| fits (pin) | `cargo horizon-mod fits modern_industrialization.hmod --build 0b14f8a` | `sdk-fits.log` | `0b14f8a  made for`, exit 0 |
| fits (the refusal build) | `cargo horizon-mod fits modern_industrialization.hmod --build f00125f` | `sdk-fits-next.log` | **`f00125f  fits`, exit 0** |
| gate | `python3 ports/tools/verify-sdk-package.py modern_industrialization` | — | **1/1** |
| in game (modded) | `launcher-game.sh run modern_industrialization` | `e2e-default-0.2.0.log` | **PASS** + `EXIT:0` |
| in game (control) | `GAME=$CONTROL_GAME`, same command | `e2e-control-nopackage.log` | **FAIL** + `EXIT:1` (unknown block) |
| fail-capability | `SELFTEST=1` | `e2e-selftest-0.2.0.log` | **FAIL** + `EXIT:1` |
| log gate | `python3 ports/tools/check-e2e-logs.py modern_industrialization --strict` | — | 6 ok, 0 missing-exit, 0 bad-exit |

`src/runtime.rs` is no longer byte-identical to the retired bundle (SHA-256 `c39edc7a…ed7a`):
only the type's name changed, not its fields, values or tests.

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices
