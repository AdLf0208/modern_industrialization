# Modern Industrialization for Horizon — the electric macerator, the coke oven and its hatches

A port of [Modern Industrialization](https://github.com/AztechMC/Modern-Industrialization) 2.5.12
(MIT): the first machine of its electric age and the first of its multiblocks.

`modern_industrialization:electric_macerator`:

- a **32,000 FE buffer** (upstream's 3,200 EU at the mod's own 1 EU = 10 FE), filled from any face,
  drained by nothing (`EnergyComponent.buildInsertable` is insert-only);
- **one item input** slot and **four item output** slots, reachable by hoppers and pipes;
- upstream's `CrafterComponent` tick: a run costs `eu * duration` EU, runs at the LV tier's
  `max(8, eu)` EU/t, and an earned overclock tick adds `totalEu / 600` EU/t up to 32 EU/t, so an
  overclocked run is faster, never cheaper;
- **33 of the jar's own macerator recipes** (the `vanilla_recipes/macerator/` set and the material
  recipes over vanilla items) — `src/runtime.rs`'s `RECIPES` table, generated from the pack jar by
  `tools/carry_recipes.py`.

`modern_industrialization:coke_oven`, upstream's first multiblock:

- a **3×3×3 shell of 25 bricks around the controller**, exactly the shape the mod builds
  (`ShapeTemplate.Builder(BRICKS).add3by3Levels(-1, 1, bricks, hatches).build()`: a full 3×3 floor,
  a middle ring with a hollow interior, a full 3×3 roof, and the controller's own position removed);
  the shell is matched on block changes and the controller reports `formed` and how many members
  are missing;
- the jar's own coke recipe: **1 coal → 1 coke at 2 EU/t for 600 ticks** (1,200 EU = 12,000 FE) —
  and it only runs while the shell is whole. Break one brick and the run pauses, exactly where it
  was and without burning anything; put the brick back and it resumes;
- the **four bronze hatches** — `bronze_item_input_hatch`, `bronze_item_output_hatch`,
  `bronze_fluid_input_hatch`, `bronze_fluid_output_hatch` — each a block a shell position may hold
  where the jar's `HatchFlags` allow it (the floor and roof layers; the middle ring is brick-only).
  An item hatch holds one slot, a fluid hatch a 4,000 mB tank;
- the **controller aggregates the hatches**: a run's input is pumped from the item input hatch into
  the controller and its product is pumped out into the item output hatch, so a hopper or a pipe
  feeds and drains the multiblock through the shell. The controller keeps the two internal slots as
  its run buffer (upstream has none there; `notes.md` records the deviation) and models the steam's
  1 mB = 1 EU as FE at the mod's 10:1 ratio;
- the block, its blockstate, a port-authored model (bricks casing + the jar's front overlay), the
  **coke** and **coke dust** items, the lang keys, the self-drop loot table and the same
  `mineable/pickaxe` + `needs_stone_tool` tags, all in this package's `assets/` and `data/`.

The multiblock companions an add-on builds with are registered too: `bronze_plated_bricks`, the
`cupronickel_coil` and the `kanthal_coil` (each placed, read back and self-dropping), and the coke
oven's recipes are a **data recipe kind** (`modern_industrialization:coke_oven`) under
`data/modern_industrialization/recipe/coke_oven/`, which another mod reads with the SDK's
`recipes_of_type` rather than from a compiled table.

The **energy hatch family** — `lv`/`mv`/`hv`/`ev`/`superconductor` `_energy_input_hatch` and
`_energy_output_hatch`, ten blocks — may also hold a shell position where the hatch flags allow one.
Each holds its cable tier's buffer (upstream's `EnergyHatch`: `30 * 20 * tier.eu` EU, i.e. 192,000
FE for LV, 768,000 MV, 6,144,000 HV, 49,152,000 EV and — clamped to the pin's 32-bit buffer —
2,147,483,647 FE for the superconductor tier). An input hatch is fillable from a cable and drained by
the controller: the controller aggregates it into its own buffer and the run draws from there. An
output hatch drains the controller. The superconductor tier's upstream 768,000,000,000 FE do not fit a
32-bit buffer; `notes.md` records the clamp.

`/modern_industrialization info <pos>` reports a machine's buffer, progress, rate, efficiency, and
for the multiblock its shell (`formed true|false, missing N, hatches N [kinds]`, naming each hatch);
for an energy hatch it reports that hatch's own buffer and its tier's capacity. `recipes` lists the
coke oven kind's recipes as another mod reads them; `shape <pos>` matches the matcher's 3×3×4 harness
fixture (the add-on's shell: 17 bronze-plated bricks and 16 coil positions, two holding hatches, also
named); `energy` (which fills a machine's or a hatch's buffer), `efficiency` and
`lock <recipe-id> <pos>` are the harness controls. The lock pins one assembler row (upstream's GUI
recipe lock, which the pin has no menu for), so rows that overlap on their inputs -- the sixteen
dyed item pipes against the plain item pipe row -- run when their row is locked, and the machine
starts nothing else while the lock is set.

The polarizer is registered too: the **electric polarizer** only (upstream registers no steam
polarizer), **two item inputs and one item output** at the LV 32,000 FE buffer, over the jar's
**3 polarizer rows** (2 eu-8 one-input rows at 200 ticks and one eu-16 two-input stainless row at
400 ticks). It registers the items those rows read: the magnetic cupronickel wire, the magnetic
steel rod, the magnetic stainless steel rod and neodymium dust.

The **electric furnace** is registered too: the furnace row's electric tier, **one item input
and one item output** at the LV 32,000 FE buffer, running the same merged table as the bronze
furnace — the jar's carried dust rows under the vanilla smelting rows loaded at runtime from the
player's own game data.

The **electrolyzer** is registered too (`modern_industrialization:electrolyzer`, the jar's own id;
electric LV only, as upstream has no steam electrolyzer): **one item input and four item outputs
with one fluid input and four fluid output tanks** of 16,000 mB each at the LV 32,000 FE buffer,
over the jar's **10 carried electrolyzer rows**. Item and fluid inputs are taken when a run starts
and item and fluid outputs are given when it ends, each row for its `eu × duration` (the two rows
the port does not carry are the ae2 compat one and uu_matter, blocked on their items). It registers
the two items its rows read that were missing (sodium dust and manganese tiny dust) and the four
`c:dusts/*` tags its rows name.

The **centrifuge** is registered too (`modern_industrialization:centrifuge`, the jar's own id;
electric LV only, as upstream has no steam centrifuge): **one item input and four item outputs
with one fluid input and four fluid output tanks** of 16,000 mB each at the LV 32,000 FE buffer,
over the jar's **15 carried centrifuge rows**. Item and fluid inputs are taken when a run starts
and item and fluid outputs are given when it ends, each row for its `eu × duration`. Five
nuclear-recycling rows are blocked on their depleted fuel rods (items of the unported reactor) and
the uranium row is not carried because its eu 64 is above the LV ceiling of 32. It registers the
six items its rows read or make that were missing (ruby dust, neodymium tiny dust, yttrium dust,
yttrium tiny dust, monazite tiny dust and wax).

The **distillery** is registered too (`modern_industrialization:distillery`, the jar's own id;
electric LV only, as upstream has no steam distillery): **no item slots, one fluid input and one
fluid output tank** of 16,000 mB each at the LV 32,000 FE buffer, over the jar's **24 distillery
rows** (every one of its distillery-type files: one MI fluid in, one MI fluid out), each row for
its `eu × duration`.

The **chemical reactor** is registered too (`modern_industrialization:chemical_reactor`, the
jar's own id; electric LV only, as upstream has no steam chemical reactor): **three item inputs
and three item outputs with three fluid inputs and three fluid outputs** of 24,000 mB each at the
LV 32,000 FE buffer, over the jar's **146 carried chemical reactor rows** (144 of its 146
chemical-reactor-type files; the two create compat rows stay blocked on create's items), each row
for its `eu × duration`. Item inputs are consumed when a run starts (a probability-0 catalyst is
required but kept) and item and fluid outputs are given when it ends. It registers the four jar
items its rows read or make that were missing (silicon wafer, random access memory, and the n- and
p-doped silicon plates).

The **assembler** is registered too (`modern_industrialization:assembler`, the jar's own id;
electric LV only, as upstream has no steam assembler): **nine item inputs and three item
outputs with two fluid input tanks and no fluid outputs** of 16,000 mB each at the LV
32,000 FE buffer, over the jar's **3,614 carried assembler rows** (300 of its 331
assembler-type files, 3,614 rows after tag expansion), each row for its `eu × duration`. Item
inputs are consumed when a run starts (a probability-0 catalyst is required but kept),
fluid inputs are taken from the two input tanks, and item outputs are given when it ends.
The **basic machine hull** is a registered block (and its item) and the **tin, electrum and
aluminum cables** are registered items, with the two rubber fluids their rows name declared;
they unlock the assembler's two basic energy hatch rows (a hull and a tin cable make an LV
energy hatch) and its six cable rows (three wires and rubber make three cables).
The **turbo and advanced machine hulls** and the **steel machine casing** are registered
blocks (and items), the **analog and electronic circuits** and the **motor** are registered
items, and the 17 members of the jar's `#modern_industrialization:fluid_pipes` item tag are
registered too; they unlock the assembler's advanced and turbo energy hatch rows, its motor
and hopper rows and its pipe rows.
The **highly advanced machine hull** and the **bronze machine casing** are registered blocks
(and items), the **advanced pump**, **large motor**, **large pump**, **processing unit** and
**robot arm** are registered items, and so is the **annealed copper cable**; they unlock the
assembler's EV energy hatch row, its bronze machine casing row and its bronze macerator rows.
The **quantum machine hull** is a registered block (and item), the **advanced motor**,
**digital circuit**, **pump**, **quantum circuit** and **blastproof alloy curved plate** are
registered items, the **superconductor cable** is registered, and so are the 17 members of
the jar's `#modern_industrialization:item_pipes` item tag; they unlock the assembler's
superconductor energy hatch rows, its advanced motor and pump rows, its item pipe row and the
steel packer and unpacker rows (which expand over both pipe tags).
The **fire clay bricks** and the **steel tank** are registered blocks (and items), and the
**conveyor**, **diode**, **large advanced pump**, **resistor** and **analog circuit board**
are registered items; they unlock the assembler's bronze furnace and assembler rows.
The **bronze tank** and the **aluminum tank** are registered blocks (and items), and the
**electronic circuit board**, **electrum fine wire**, **large advanced motor**,
**transistor** and **cadmium battery** are registered items; they unlock the assembler's
bronze fluid hatch, large advanced motor and pump, electronic circuit, transistor and
cadmium battery rows.
The **digital circuit board**, **inductor**, **invar rotary blade**, **op amp**,
**piston**, **plutonium battery** and **processing unit board** are registered items; they
unlock the assembler's inductor, op amp, piston, robot arm, electric compressor, electric
macerator and plutonium battery rows, and the processing unit board row.
The **titanium tank** and the **superconductor coil** are registered blocks (and items),
and the **redstone battery**, **silicon battery**, **small heat exchanger**, **and gate**
and **arithmetic logic unit** are registered items; they unlock the assembler's LV
battery, electronic circuit board, LV machine hull, silicon battery and digital circuit
board rows.
The **clean stainless steel machine casing** and the **plasma handling iridium machine
casing** are registered blocks (and items), the **stainless steel tank** is a registered
block (and item), and the **capacitor**, **cooling cell**, **not gate**, **or gate**,
**quantum circuit board**, **rubber sheet**, **singularity** and **sodium battery** are
registered items, as are the **cupronickel cable** and the **kanthal cable**; they unlock
the assembler's capacitor, LV circuit, not gate, or gate, digital circuit, arithmetic
logic unit, conveyor, LV circuit board, sodium battery, cupronickel coil and kanthal coil
rows.
The **advanced**, **highly advanced**, **quantum** and **turbo machine casings** are
registered blocks (and items), and the **basic**, **advanced**, **highly advanced**,
**turbo** and **quantum upgrades**, the **memory management unit**, the **qubit**, the
**cadmium control rod** and the **large heat exchanger** are registered items, as are the
**copper cable**, the **platinum cable** and the **silver cable**; they unlock the
assembler's casing, hull, upgrade, processing unit, quantum circuit and cable rows.
The **fusion chamber**, **frostproof**, **heatproof**, **nuclear** and **solid titanium machine
casings**, the **stainless steel** and **titanium machine casing pipes**, the **titanium barrel**
and the **forge hammer** are registered blocks (and items), the **nuclear alloy large plate**,
**air intake** and **aluminum drill** are registered items, and the **advanced**, **turbo** and
**highly advanced item and fluid input hatches** are registered blocks (and items); they unlock
the assembler's casing, hatch, compressor and quarry rows.
The **bronze boiler**, the **large**, **advanced large** and **high pressure large steam
boilers**, the **HV steam turbine**, the **HV diesel generator** and the **steam quarry**
are registered blocks (and items), each drawn as a casing cube with the jar's front
overlay (the diesel generator also with its top overlay); they unlock the assembler's
boiler, turbine, generator and quarry rows.
The **steel boiler** and the **high pressure advanced large steam boiler** are registered
blocks (and items), the ten **steel and output item and fluid hatches**, the seven
**transformers**, the four **storage units**, the **iron and quantum tanks**, the **large and
configurable tanks** and the six **barrels** are registered blocks too, and the **portable
storage unit**, the six **drills**, the **nuclear alloy plate** and the seventeen **ME wires**
are registered items; they unlock the assembler's steel boiler, transformer, storage and
drill rows.
The remaining **machine-loader machines** are registered blocks (and items) too: the **steel
furnace**, the **bronze** and **electric water pumps**, the **electric quarry**, the
**distillation tower**, the **heat exchanger**, the **vacuum freezer**, the **electric blast
furnace**, the **fusion reactor**, the **large steam turbine**, the **large diesel generator**,
the **plasma turbine**, the **pressurizer**, the **nuclear reactor**, the **oil drilling rig**,
the **polarizer**, the **replicator**, the **configurable chest**, the **trash can**, the **LV
and MV steam turbines**, the **LV and MV diesel generators**, the **LV to MV transformer** and
the **LV storage unit**; each is drawn as its casing cube with the jar's front overlay (and
top overlay where the jar declares one), and each unlocks one more assembler row file.
The sixteen **`c:dyes/<colour>` convention tags** resolve to the vanilla dyes (the jar
ships no `c:dyes` tag file), so the sixteen coloured item pipe rows are carried too: six
bronze curved plates, one dye and two steel gears make sixteen coloured item pipes, and
the `lock` command runs a named row even when an earlier row overlaps it.
The **nuclear components** are registered too: the **nuclear alloy machine casing pipe**
and the **nuclear item and fluid hatches** are blocks (and items), the five **fuel rods**
(uranium, LE/HE uranium, LE/HE MOX) are items, and the **`c:plates/nuclear_alloy`** tag
names the already carried nuclear alloy plate; they unlock the assembler's nuclear casing,
nuclear hatch and fuel rod rows.
The **machine casing pipes** and the **blastproof casing** are registered too: the bronze
and steel casing pipes and the blastproof casing are blocks (and items), the **blastproof
alloy plate** is an item, and the **`c:plates/blastproof_alloy`** tag names it; they unlock
the assembler's two casing pipe rows and its blastproof casing row.
The **iridium machine casing pipe** (the last casing pipe) and the **steel block** are
registered too, as blocks (and items), and the **copper and platinum fine wires**, the
**blastproof alloy large plate** and the **ultradense metal ball** as items; they unlock
the assembler's iridium casing pipe row, its steel anvil row, its resistor row, its memory
management unit row and its ultradense metal ball row.
The **c:glass_blocks, c:barrels/wooden, c:stripped_logs and c:stripped_woods** convention
tags are resolved too (the 18 vanilla glass blocks, the vanilla barrel, and the 12 stripped
logs / 12 stripped woods the prepared game names), so the assembler's tank, barrel, diode and
machine rows over them run.
The remaining 40 assembler files are blocked on unregistered items (the mod's own machine
components such as the other hulls, cables, circuits, motors and pumps, plus create and ae2
items), tags this port does not carry, or on `neoforge:conditions`; `notes.md` reports the census.

Everything else in the mod (the other machine families, the blast furnace and the rest of the
multiblocks, the item/fluid hatches' other tiers, the other cable tiers, the generators, the
pipe mechanics, the material part system, the tools and the GuideME book) is not ported;
`notes.md` has the complete gap list.

## The package

One flat `.hmod`, built by the pinned SDK's tool:

```text
modern_industrialization.hmod
  horizon-mod.toml   the only manifest: id, api = "0.2", [native] pinned to 7ec3f5b/e59da90
  Cargo.toml         horizon-mod-api from .horizon/sdk/ (fetched, never packed in the sources)
  src/lib.rs         the one #[mod_api::horizon_mod] impl Hooks: the two block entity types and
                     their Parts, the shape match (block_changed + level_tick_post), the
                     container and energy declarations, and the commands
  src/runtime.rs     the port's pure logic, the shell template, the hatch flags and its tests
  assets/ data/      the carried content (blocks, items, models, textures, lang, loot, tags)
  LICENSE, LICENSE-NOTICE.md, data/modern_industrialization/license/
```

## Build and check

```sh
cargo horizon-mod check                 # compiles native and wasm against the pinned SDK
cargo horizon-mod build                 # target/horizon-mod/modern_industrialization.hmod
cargo horizon-mod check <file>.hmod     # the package's shape, size and sha256
cargo horizon-mod fits <file>.hmod      # whether another build can still load it
cargo test --offline                    # the pure core's tests
```

Compile steps in this campaign run on the GitHub-hosted pipeline (Tier G primary,
`ports/tools/gh-slice.sh` on the port's `test/github-actions-*` branch, see the campaign's
`AGENTS.md`); local and remote build slots are fallback only. The in-game leg is `tools/e2e.sh`
against the launcher-built game.

**Local-only** until the maintainer approves publishing (ARCHITECTURE.md §8). The original mod is
MIT (rank 0); this port is MIT, © 2026 the Horizon port authors. `LICENSE-NOTICE.md` carries the
provenance, and it travels inside the package.
