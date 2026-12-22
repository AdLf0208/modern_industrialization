#!/usr/bin/env bash
# In-game check for Modern Industrialization slice 2: the coke oven multiblock, plus
# slice 1's electric macerator as the regression.
#
# Since the SDK migration (2026-11-18) the mod is one flat `.hmod` that the launcher
# compiles into the game, so this script needs a game the launcher built with it:
#
#   ports/tools/gh-slice.sh prepare (hosted) modern_industrialization
#   eval "$(ports/tools/hosted workflow env (gh-slice.sh) modern_industrialization)"
#   build-slot.sh run --job W1-modern_industrialization --port ports/modern_industrialization \
#       --step e2e -- bash ports/modern_industrialization/tools/e2e.sh
#
# The blocks, their block entities, the recipe tables, the shell and the commands are
# inside the same package; there is no `--dev-mod` leg and no `.horizon-cache`. The
# control is the *same Nightly* without the package (`GAME=$CONTROL_GAME`, everything
# else identical), where `modern_industrialization:coke_oven` is an unknown block and
# the first `setblock` assertion fails.
#
# The coke oven is upstream's shape, block for block: `ShapeTemplate.Builder(BRICKS)
# .add3by3Levels(-1, 1, bricks, hatches).build()` is 25 `minecraft:bricks` in a 3x3x3
# box whose front-centre of the middle layer is the controller, with the interior
# (0,0,1) hollow and the controller's own position removed. Its recipe is the jar's
# `materials/coke_oven/coke.json`: 2 EU/t for 600 ticks (1,200 EU = 12,000 FE at the
# mod's own 1 EU = 10 FE), one coal in, one coke out.
#
# Legs (Overworld, stone floor at y=99, the oven's controller at 8,101,0):
#  A  the controller alone is `formed false, missing 25` and exposes its two slots;
#  B  control — an unformed oven runs nothing and burns nothing over 620 ticks, and
#     keeps the coal in its input slot;
#  C  a 3x3x3 shell of 22 bricks and three bronze hatches (item in, item out, fluid
#     in) forms it: `formed true, missing 0, hatches 3`, and each hatch exposes its
#     own storage (one slot each, no item slots in the fluid hatch);
#  D  one coal put into the ITEM INPUT HATCH (not the controller) is pumped into the
#     run, and one coke appears in the ITEM OUTPUT HATCH after exactly 12,000 FE in
#     600 ticks; the coal dust run does the same for coke dust;
#  E  breaking one brick flips `formed` to false and freezes the run (no energy, no
#     progress, no product over 120 ticks); a coil standing in the gap does not re-form
#     it (the shell is block-specific); a brick put back re-forms it and the paused run
#     finishes, still for exactly 12,000 FE in all;
#  F  a hatch in a middle-ring position (HatchFlags.NO_HATCH) does not form the oven;
#  G  `/modern_industrialization recipes` reads the coke oven recipe kind back through
#     `recipes_of_type`: 2 recipes, their ids and the file's `duration: 600`;
#  H  the add-on companions and the matcher's 3x3x4 harness check: 17 bronze-plated
#     bricks + 16 coil positions (two holding a hatch) around a controller form, one
#     coil broken is `missing 1`, and a brick where a coil belongs is still unformed;
#  I..O the macerator: the 32,000 FE buffer, the four outputs, the LV overclock, and a
#     half-finished run surviving save + quit + relaunch;
#  P..T the energy hatch family (slice 4): the five cable tiers with their own caps
#     (LV 192,000 / MV 768,000 / HV 6,144,000 / EV 49,152,000 / SV i32::MAX FE, each
#     clamping an over-fill), an LV energy input hatch holding a shell position
#     (`formed true, missing 0, hatches 3`, named by the readout) while a middle-ring
#     position still refuses one; exactly the 5,000 FE put into the hatch arriving in
#     the controller's buffer; a whole 600-tick coke run paying exactly 12,000 FE out
#     of the hatch and an 11,980 FE fill stalling 2 EU short (then 20 more FE finish
#     it); an LV energy output hatch draining the controller's buffer (1,000 FE); the
#     add-on's 3x3x4 shell taking an HV energy hatch, named by its readout; and the
#     control refusing a bronze hatch, which holds no buffer.
#
# SELFTEST=1 runs only the coke oven legs A/B with the unformed assertion inverted (B
# must FAIL), so the fail-capability is the multiblock's, not the machine's.
# NEGATIVE=1 runs only the energy hatch leg R with the 11,980 FE assertion inverted
# (the stalled run must be seen to have made its coke), so this slice's counterfactual
# is its own run.
#  U..V the steam pair (slice 5): the bronze macerator and the bronze furnace on
#     a 2,000 mB steam slot at the bronze tier's 2 EU/t -- a steam-less control
#     that runs nothing, an over-fill that clamps at the slot, one stone to one
#     cobblestone for exactly 200 mB, and the furnace's cobblestone-to-stone and
#     raw-iron-to-ingot smelting rows for exactly 400 mB each.
# SELFTEST=steam runs only leg U with its steam-less control assertion inverted
# (the steam-less macerator must be seen to have run, so it FAILs), so this
# slice's counterfactual is its own run at the bronze rate.
#  FA..FA2 (slice 64) the furnace's tag/list-ingredient smelting rows: the
#     loaded recipe's first ingredient is a tag (#minecraft:logs_that_burn)
#     or a list (the nugget-from-tools rows), and the furnace runs one row
#     per member the game resolved -- oak_log to charcoal, iron_pickaxe to
#     iron_nugget, each for exactly 400 mB at the bronze rate.
# SELFTEST=furnace runs only the FA/FA2 legs with FA's tag-member assertion
# inverted (the smelt must be seen to have happened, so it FAILs).
#  W..X the material chains (slice 6): the jar's iron chain is ore -> raw iron
#     -> iron dust -> (bronze furnace) iron ingot -- the jar registers no
#     crushed-iron item, so leg W runs its raw-metal row (eu 2 x 100 ticks =
#     200 EU) in the electric macerator and leg X smelts the dust in the
#     bronze furnace for exactly 400 mB; leg W2 runs a crushed-dust row the
#     jar does register (coal_crushed_dust -> coal dust, 100 EU).
#  Y (slice 7) completes the jar's twelve crushed dusts: every new crushed
#     dust is give-accepted, and bauxite crushed -> >=1 bauxite dust runs for
#     exactly 100 EU; chromium/manganese have no jar macerator row (their
#     crushed dusts are chemical-reactor inputs), so they are give-only.
#  Z (slice 8) registers the MI ore blocks the c:ores/<mat> tags name
#     (bauxite, lignite coal, monazite, salt stone+deepslate, quartz stone):
#     each places and reads back, and bauxite_ore runs to exactly 3
#     bauxite_crushed_dust for exactly 200 EU (2,000 FE).
#  BU..BU4 (slices 42-44) register the machine components the assembler's
#     blocked files read: the basic machine hull (block and item) and the
#     tin/electrum/aluminum cables. The hull places and reads back, the
#     four items are give-accepted, the aluminum cable row (3 wires +
#     30 mB synthetic rubber to 3 cables) and the LV energy input hatch
#     row (hull + tin cable to 1 hatch) each cost exactly their jar EU and
#     take nothing before their rubber/cable arrives, and a fed but empty
#     assembler is the control. Slice 44 adds the highly advanced hull and
#     the bronze machine casing (blocks), the advanced pump, large motor,
#     large pump, processing unit and robot arm items and the annealed
#     copper cable; BU7 proves the EV energy input hatch row (highly
#     advanced hull + annealed copper cable) and BU8 the bronze casing row.
#     Slice 45 adds the quantum machine hull, five items, the
#     superconductor cable and the item pipes (BU9-BU11); slice 46 adds fire
#     clay bricks and the steel tank (blocks) and five items, and BU12/BU13
#     prove the bronze furnace row (its bricks required) and the assembler
#     row; slice 47 adds the bronze and aluminum tanks (blocks) and five
#     items, and BU14-BU16 prove the bronze fluid hatch row (its tank
#     required), the large advanced motor row and the transistor row;
#     slice 48 adds seven items, and BU17-BU19 prove the inductor, op amp
#     and piston rows; slice 49 adds the titanium tank and superconductor
#     coil (blocks) and five items, and BU20-BU22 prove the redstone battery
#     row, the LV machine hull row (its redstone batteries required) and the
#     superconductor coil row; slice 50 adds two machine casings and a tank
#     (blocks) and ten items, and BU23-BU25 prove the capacitor row, the not
#     gate row and the cupronickel cable row (its rubber required); slice 51
#     adds four machine casings (blocks) and twelve items, and BU26-BU28
#     prove the advanced machine casing row, the basic upgrade row and the
#     copper cable row (its rubber required); slice 52 adds seven machine
#     casings, a barrel, the forge hammer and six input hatches (blocks) and
#     five items, and BU29-BU31 prove the frostproof machine casing row, the
#     forge hammer row and the advanced item input hatch row (its hull
#     required); slice 53 adds the seven machine-loader machines (the bronze,
#     large steam, advanced large steam and high pressure large steam
#     boilers, the HV steam turbine, the HV diesel generator and the steam
#     quarry) as blocks, and BU32 proves the bronze boiler row -- it runs
#     first in the chain so the SELFTEST entry point inverts this slice's own
#     assertion. Slice 54 adds the steel boiler and high pressure advanced
#     large steam boiler, ten steel/output hatches, seven transformers, four
#     storage units, the iron and quantum tanks, the large and configurable
#     tanks, six barrels and the portable storage unit block, and six drills,
#     the nuclear alloy plate and the seventeen ME wires as items; BU33 (first
#     in the chain) proves the steel boiler row, BU34 the high pressure
#     advanced large steam boiler row and BU35 the steel item input hatch row.
#     Slice 55 adds the remaining machine-loader machines (steel furnace, water
#     pumps, electric quarry, distillation tower, heat exchanger, vacuum
#     freezer, blast furnace, fusion reactor, turbines, generators, pressurizer,
#     nuclear reactor, oil drilling rig, polarizer, replicator, configurable
#     chest, trash can, transformers and storage units) as blocks; BU36 (first
#     in the chain) proves the steel furnace row. Slice 56 resolves the
#     c:dyes/<colour> convention tags (each the vanilla dye) so the sixteen
#     coloured item pipe rows carry; BU37 (first in the chain) proves the
#     black one is carried but shadowed: the first-match scan runs the plain
#     item pipe row for the same six bronze curved plates and two steel gears
#     and keeps the black dye (upstream refuses an overlapping pair and locks
#     the choice through its GUI recipe lock; this port has no menu).
#     Slice 57 adds the harness recipe lock: `/modern_industrialization lock
#     <recipe-id> <x> <y> <z>` pins one assembler row, and BU38 (first in the
#     chain) proves the locked black dyed row runs instead: 16 black item
#     pipes and every input consumed.
#     Slice 58 registers the nuclear components (the nuclear alloy machine
#     casing pipe and the nuclear item and fluid hatches as blocks, the five
#     fuel rods as items) and the c:plates/nuclear_alloy tag; BU39 (first in
#     the chain) proves the nuclear item hatch row: 8 nuclear alloy plates +
#     1 highly advanced item input hatch make exactly 1 nuclear item hatch.
#     Slice 59 registers the bronze and steel machine casing pipes and the
#     blastproof casing as blocks and the blastproof alloy plate as an item
#     (plus the c:plates/blastproof_alloy tag); BU40 (first in the chain)
#     proves the bronze casing pipe row: 1 bronze machine casing + 6 bronze
#     curved plates make exactly 2 bronze machine casing pipes.
#     Slice 60 registers the iridium machine casing pipe and the steel block
#     as blocks and the copper and platinum fine wires, the blastproof alloy
#     large plate and the ultradense metal ball as items; BU41 (first in the
#     chain) proves the iridium casing pipe row: 1 plasma handling iridium
#     machine casing + 6 iridium curved plates + 2 large advanced pumps make
#     exactly 2 iridium machine casing pipes.
#     Slice 61 resolves the remaining convention tags (c:stripped_logs,
#     c:stripped_woods, c:glass_blocks, c:barrels/wooden); BU42 (first in the
#     chain) proves the iron tank row: 8 iron plates + 1 red stained glass
#     (a c:glass_blocks member, not plain glass) make exactly 1 iron tank.
#     Slice 62 registers the last machine components (the overdrive and
#     redstone control modules and the steel upgrade as items, the implosion
#     compressor and large tank hatch as machine-loader blocks, the explosive
#     industrial TNT and nuke blocks) and resolves c:dusts/diamond,
#     c:glass_panes and minecraft:wooden_slabs; BU43 (first in the chain)
#     proves the barrel row: 6 oak planks + 2 cherry slabs (a wooden_slabs
#     member, not the first) make exactly 2 barrels.
# SELFTEST=assembler runs only the machine-component assembler legs
# (slices 43-62) with the first leg's assertion inverted (BU43's barrel
# leg since slice 62): material mode stops at its own first
# inversion (AU), so the newest legs get their own entry point.
# The default run ends with one offscreen frame of the superconductor coil and
# the titanium tank (slice 49, owner ruling 2026-12-19: an in-game slice captures
# screenshots in the same default leg; the gameplay legs stay --headless).
# SELFTEST=material runs the material legs with the AU mixer
# cyan-dye assertion inverted first (slice 27), then AR coke-gem
# (slice 26), then AS lignite-gem, AT
# tag-input rows, AP ink-sac dye (slice 25), then AQ lilac-dye, AO aluminum-rotor
# (slice 24), AN aluminum-blade, then AM aluminum-drill-head,
# AL aluminum-large-plate,
# AK aluminum-curved-plate, AJ aluminum-nugget, AI
# aluminum-ring, AH aluminum-wire, AZ loaded-smelting and aluminum rod
# assertions (slices 7-21 earlier legs).
#  AR (slice 26) carries the first of the jar's 6 remaining
#     non-compat macerator files: materials/coke/macerator/gem.json
#     (eu 2 x 100t = 200 EU), one coke to exactly 1 coke_dust
#     (readout 8000/32000 FE); every new input and output item is
#     give-accepted first.
#  AS (slice 26) the lignite gem row: one lignite_coal to exactly
#     1 lignite_coal_dust for the same 200 EU.
#  AT (slice 26) the four tag-input remnant files: every
#     minecraft:terracotta (17), minecraft:logs (48) and
#     minecraft:wool (16) member from the 26.3 prepared tags is
#     give-accepted, and one named member of each tag runs: one
#     oak_log to exactly 12 wood_pulp, one white_terracotta to
#     exactly 4 brick_dust, one white_wool to exactly 4 string and
#     one lapis_dust (the c:dusts/lapis member) to exactly 1
#     blue_dye, each for 200 EU (readout 8000/32000 FE).
#  AU (slice 27) registers the electric mixer (4 item inputs,
#     2 item outputs, 2x16,000 mB fluid tanks at the LV buffer)
#     with the jar's 13 mixer-type dye rows (eu 2 x 100t = 200 EU):
#     every dye input and output is give-accepted, one green_dye
#     and one blue_dye make exactly 2 cyan_dye for 200 EU (readout
#     8000/32000 FE) with both inputs consumed.
#  AV (slice 27) the fluid row: vanilla_recipes/mixer/dye/
#     black_dye.json, one coal_dust and 50 mB of water (the fluid
#     harness control fills the first input tank; the readout
#     shows water 50/16000 mB before the run) make exactly 1
#     black_dye for the same 200 EU, coal dust and water consumed.
#  AW (slice 27) the three-input row: magenta_dye5.json, one
#     blue_dye, one red_dye and one pink_dye make exactly 3
#     magenta_dye for the same 200 EU, every input consumed.
#  AX (slice 28) the bronze steam mixer: the mixer row's bronze tier
#     (2-bucket steam slot, fixed 2 EU/t) runs cyan_dye.json -- one
#     green_dye and one blue_dye to exactly 2 cyan_dye for exactly
#     200 mB of steam (readout 18000/20000 FE, 1800/2000 mB steam,
#     120-tick wait), inputs consumed; AX2 the steel tier (4-bucket
#     slot, fixed 4 EU/t) runs the same row to the same product for
#     the same 200 mB (readout 38000/40000 FE).
#  AY (slice 28) the bronze steam mixer's fluid row: black_dye.json,
#     one coal_dust and 50 mB of water to exactly 1 black_dye for
#     exactly 200 mB of steam, coal dust and water consumed.
#  BA (slice 29) registers the electric compressor (1 item input,
#     1 item output, no fluid slots, LV 32,000 FE buffer) with the
#     jar's 83 gated-carried compressor rows (eu 2, except
#     coal_block_to_diamond eu 4 and tungsten_tiny_dust_to_ingot
#     eu 32); materials/aluminum/compressor/main.json -- one
#     aluminum_ingot to exactly 1 aluminum_plate for 400 EU (readout
#     6000/32000 FE), input consumed. BB the bronze steam compressor
#     runs the same row on its 2,000 mB steam slot at 2 EU/t to
#     exactly 400 mB spent (16000/20000 FE, 1600/2000 mB steam);
#     BC the steel tier runs it at 4 EU/t on its 4,000 mB slot to
#     the same 400 mB (36000/40000 FE, 3600/4000 mB steam). The 5
#     compat/create rows, the 3 blastproof_alloy rows and the
#     glass_bottle row (c:glass_blocks unresolved) stay blocked.
#  AP (slice 25) carries the jar's 21 macerator-type dye rows
#     (vanilla_recipes/mixer/dye/, eu 2 x 100t = 200 EU): every
#     vanilla input is give-accepted, and one ink_sac runs to
#     exactly 1 black_dye for 200 EU (readout 8000/32000 FE).
#  AQ (slice 25) the x2-output dye row: one lilac runs to
#     exactly 2 magenta_dye for the same 200 EU.
#  AO (slice 24) registers the jar's 6 plain <mat>_rotor items
#     whose macerator row exists: every rotor is give-accepted,
#     and aluminum_rotor runs to exactly 3 aluminum_dust
#     for 400 EU (readout 6000/32000 FE). All 6 dust outputs
#     were already registered from slice 9.
#  AN (slice 23) registers the jar's 6 plain <mat>_blade items
#     whose macerator row exists: every blade is give-accepted,
#     and aluminum_blade runs to exactly 5 aluminum_tiny_dust
#     for 400 EU (readout 6000/32000 FE). All 6 tiny-dust outputs
#     were already registered from slice 14.
#  AM (slice 22) registers the jar's 7 plain <mat>_drill_head items
#     whose macerator row exists: every drill head is give-accepted,
#     and aluminum_drill_head runs to exactly 67 aluminum_tiny_dust
#     (the jar's two certain output entries, 64 + 3) for 400 EU
#     (readout 6000/32000 FE). All 7 tiny-dust outputs were already
#     registered from slice 14.
#  AL (slice 21) registers the jar's 9 plain <mat>_large_plate items
#     whose macerator row exists: every large plate is give-accepted,
#     and aluminum_large_plate runs to exactly 4 aluminum_dust for
#     400 EU (readout 6000/32000 FE). The jar's other two large-plate
#     items, blastproof_alloy_large_plate and nuclear_alloy_large_plate,
#     have no macerator row, so they stay unregistered here. All 9 dust
#     outputs were already registered (carbon slice 12, rest slices 6/9).
#  AK (slice 20) registers the jar's 10 plain <mat>_curved_plate items
#     whose macerator row exists: every curved plate is give-accepted,
#     and aluminum_curved_plate runs to exactly 1 aluminum_dust for
#     400 EU (readout 6000/32000 FE). The jar's 11th curved-plate item,
#     blastproof_alloy_curved_plate, has no macerator row and no dust,
#     so it stays unregistered here. All 10 dust outputs were already
#     registered from slice 9.
#  AJ (slice 19) registers the jar's 32 MI <mat>_nugget items and the
#     12 additional <mat>_tiny_dust items their rows output
#     (antimony, battery_alloy, beryllium, chromium, iridium, lead,
#     nickel, plutonium, silicon, tungsten, uranium_235,
#     uranium_238): every new nugget and tiny dust is give-accepted,
#     and aluminum_nugget runs to exactly 1 aluminum_tiny_dust for
#     400 EU (readout 6000/32000 FE). Iron/gold nuggets are vanilla
#     items (no MI item in the jar) and stay unregistered here.
#  AI (slice 18) registers the jar's 10 plain <mat>_ring items: every
#     new ring is give-accepted, and aluminum_ring runs to exactly 4
#     aluminum_tiny_dust for 400 EU (readout 6000/32000 FE). All 10
#     tiny-dust outputs were already registered from slice 14.
#  AH (slice 17) registers the jar's 10 plain <mat>_wire items and the
#     7 additional <mat>_tiny_dust items their rows output
#     (annealed_copper, cupronickel, electrum, kanthal, platinum,
#     silver, superconductor): every new wire and tiny dust is
#     give-accepted, and aluminum_wire runs to exactly 4
#     aluminum_tiny_dust for 400 EU (readout 6000/32000 FE). The jar's
#     *_me_wire / *_fine_wire items have no macerator row and stay out.
#  AZ (slice 16) reads vanilla smelting at runtime: the bronze furnace
#     smelts cobblestone (runtime-loaded row) for exactly 400 mB, and the
#     shipped furnace table/package carry no vanilla-conversion block
#     (leg V0 greps both: 0 vanilla rows, 3 jar dust rows).
#  AG (slice 15) registers the jar's 16 plain <mat>_rod items and the
#     6 additional <mat>_tiny_dust items their rows output (cadmium,
#     he_mox, he_uranium, le_mox, le_uranium, uranium): every new rod
#     and tiny dust is give-accepted, and aluminum_rod runs to exactly
#     4 aluminum_tiny_dust for 400 EU (readout 6000/32000 FE).
#  AF (slice 14) registers the jar's 10 plain <mat>_bolt items and the
#     10 <mat>_tiny_dust items their rows output: every new bolt and
#     tiny dust is give-accepted, and aluminum_bolt runs to exactly 2
#     aluminum_tiny_dust for 400 EU (readout 6000/32000 FE).
#  AE (slice 13) registers the jar's 10 plain <mat>_gear items: every new
#     gear is give-accepted, and aluminum_gear runs to exactly 2
#     aluminum_dust for 400 EU (readout 6000/32000 FE).
#  AD (slice 12) registers the jar's 29 plain <mat>_plate items that have a
#     dust (plus carbon_dust, the carbon row's output): every new plate is
#     give-accepted, and aluminum_plate runs to exactly 1 aluminum_dust for
#     400 EU (readout 6000/32000 FE). blastproof_alloy/nuclear_alloy plates
#     have no jar dust or macerator row, so they are not registered.
#  AC (slice 11) registers the jar's 25 <mat>_double_ingot items: every
#     new one is give-accepted, and aluminum_double_ingot runs to exactly
#     2 aluminum_dust for 400 EU (readout 6000/32000 FE).
#  AB (slice 10) registers the MI ore blocks the c:ores/<mat> tags name for
#     the nine ore -> raw materials (antimony, lead, nickel, tin, tungsten,
#     uranium stone+deepslate; iridium, platinum, titanium stone only):
#     each places and reads back, raw_platinum/raw_titanium are
#     give-accepted, and tin_ore runs to exactly 3 raw_tin for 200 EU.
#  AA (slice 9) registers the material ingots the jar's ingot -> dust and
#     raw-metal -> dust rows read: the 32 MI ingots (iron/copper/gold are
#     vanilla), their dusts and the eight raw metals with a raw row; every
#     new ingot is give-accepted, tin ingot runs to >=1 tin_dust for exactly
#     200 EU (readout 8000/32000 FE) and raw tin for exactly 100 EU.
#  BL..BM (slice 35) the polarizer (electric only, 2 item inputs, 1 item
#     output): cupronickel_wire -> cupronickel_wire_magnetic for exactly
#     1,600 EU (readout 4000/32000 FE), and the two-input stainless row
#     (stainless_steel_rod + neodymium_dust -> stainless_steel_rod_magnetic,
#     6,400 EU) run over two full LV buffers, stalling at 500 permille.
#  BN (slice 36) the electric furnace (1 item input, 1 item output): a
#     runtime-loaded cobblestone smelting row and the carried iron dust
#     row, each for exactly 400 EU (readout 6000/32000 FE), and a
#     fed-but-empty control that runs nothing.
#  BP (slice 37) the electrolyzer (1 item input, 4 item outputs, 1 fluid
#     input, 4 fluid outputs): the salt row (2 salt dust -> exactly 1
#     sodium_dust and 125 mB chlorine) for exactly 3,200 EU -- the whole
#     LV buffer -- the water row (3,000 mB water -> exactly 2,000 mB
#     hydrogen and 1,000 mB oxygen) for exactly 4,800 EU over two
#     buffers, stalling at 666 permille after the first, and a
#     fed-but-empty control that runs nothing.
set -Eeuo pipefail
export LC_ALL=C
[ -z "${MI_DEBUG:-}" ] || set -x

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
PIN_BIN=$CLONE/ports/_shared/bin/horizon-7ec3f5b
CTL=${CTL:-$PIN_BIN/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
# `/tmp` is a 7.5 GB tmpfs that has been 100 % full; `hosted workflow env (gh-slice.sh)`
# exports E2E_TMP under `~/.cache/horizon-e2e/scratch`, and `SOCK` follows it.
E2E_TMP=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$E2E_TMP/modern_industrialization-e2e.sock}
# Where the visual leg writes its PNGs: the hosted workflow passes e2e-shots/
# and `gh-slice.sh mirror` downloads the e2e-shots-<runid> artifact; the agent
# read-opens each PNG, records the verdict and sha256, then deletes it.
SHOT_DIR=${SHOT_DIR:-$E2E_TMP/modern_industrialization-shots}
SELFTEST=${SELFTEST:-0}
NEGATIVE=${NEGATIVE:-0}
KEEP=${KEEP:-0}
WORLD=ModernIndustrializationE2E

# The macerator's numbers (Modern Industrialization 2.5.12's own).
CAPACITY=32000        # MachineTier.LV.getMaxStoredEu() 3200 EU x 10 FE
RATE=80               # 8 EU/t x 10
OVERCLOCK_RATE=320    # 32 EU/t x 10
STONE_FE=2000         # 2 EU/t x 100 ticks = 200 EU
IRON_ORE_FE=4000      # 2 EU/t x 200 ticks = 400 EU
OVERCLOCK_TICKS=72    # the efficiency at which 200 EU reaches 32 EU/t
DIAMOND_FE=16000      # 2 EU/t x 800 ticks = 1600 EU
DEBRIS_FE=16000       # 2 EU/t x 800 ticks = 1600 EU (50 ticks at 32 EU/t)

# The coke oven's numbers.
OVEN_CAPACITY=32000   # the same LV buffer, 3,200 EU x 10
OVEN_RATE=20          # the steam tier: 2 EU/t x 10
OVEN_FE=12000         # 2 EU/t x 600 ticks = 1,200 EU
OVEN_SHELL=25         # 9 + 7 + 9 members: 22 bricks and 3 bronze hatches
COKE_OVEN_AT="8 101 0"
# The three hatch positions: the floor's -x corner, the roof's +x/+z corner and the
# floor's centre. All are end-layer positions, which is where the jar's HatchFlags
# allow a hatch; the middle ring is brick-only.
HATCH_IN="7 100 0"          # item input hatch, offset [-1,-1,0]
HATCH_OUT="9 102 2"         # item output hatch, offset [1,1,2]
HATCH_FLUID="8 100 0"       # fluid input hatch, offset [0,-1,0]
# The matcher's 3x3x4 harness shape (the add-on's pyrolyse shell), at 20,101,0.
SHAPE_AT="20 101 0"
# The second coke oven (slice 4): its floor holds the LV energy input hatch, so the
# energy that runs it comes from a hatch and not from the controller's own buffer.
ECO_AT="14 101 0"
E_ITEM_IN="13 100 0"        # bronze item input hatch, offset [-1,-1,0]
E_ITEM_OUT="15 102 2"       # bronze item output hatch, offset [1,1,2]
E_HATCH_IN="15 100 0"       # lv energy input hatch, offset [1,-1,0]
# The energy family's numbers (`EnergyHatch`: 30 * 20 * tier.eu EU, 1 EU = 10 FE).
E_SV_CAP=2147483647         # 768,000,000,000 FE clamped to the 32-bit buffer
# The steam pair's numbers (slice 5): `MachineTier.BRONZE` is base=max=2 EU/t,
# the bronze steam slot is two buckets locked to steam (2,000 mB = 2,000 EU,
# stored as 20,000 FE), and `SteamHelper` takes 1 mB per EU.
STEAM_CAPACITY=20000        # 2,000 mB x 10 FE
STEAM_CAPACITY_MB=2000
STEAM_RATE=20               # 2 EU/t x 10
STEAM_STONE_MB=200          # the macerator's stone row: 2 EU/t x 100 ticks
STEAM_FURNACE_MB=400        # a smelting row: 2 EU/t x 200 ticks
# The material chains' numbers (slice 6, the jar's own rows).
RAW_IRON_FE=2000            # iron raw metal -> dust: 2 EU/t x 100 ticks = 200 EU
CRUSHED_COAL_FE=1000        # coal crushed -> dust: 2 EU/t x 50 ticks = 100 EU
# Slice 7's other six pairs: materials/bauxite/macerator/crushed_dust.json is
# 2 EU/t x 50 ticks = 100 EU; the jar registers no macerator crushed-to-dust
# row for chromium or manganese, so those legs are give-only.
CRUSHED_BAUXITE_FE=1000
# Slice 8's MI ores: materials/bauxite/macerator/ore_to_crushed.json is
# 2 EU/t x 100 ticks = 200 EU, one ore block to three crushed dust.
ORE_FE=2000
# Slice 9's material ingots: materials/tin/macerator/ingot.json is 2 EU/t x
# 100 ticks = 200 EU (one tin_dust certain); raw_metal.json is 2 EU/t x 50
# ticks = 100 EU (one certain, one at 50%).
TIN_FE=2000
RAW_TIN_FE=1000
# Slice 10's MI ores -> raw: materials/tin/macerator/ore_to_raw.json is
# 2 EU/t x 100 ticks = 200 EU, one tin_ore block to three raw_tin.
ORE_RAW_FE=2000
# Slice 11's double ingots: materials/aluminum/macerator/double_ingot.json
# is 2 EU/t x 200 ticks = 400 EU, one aluminum_double_ingot to two
# aluminum_dust certain (readout 6000/32000 FE from 10000 FE).
DOUBLE_ALUMINUM_FE=4000
# Slice 12's plates: materials/aluminum/macerator/plate.json is 2 EU/t x
# 200 ticks = 400 EU, one aluminum_plate to one aluminum_dust certain
# (readout 6000/32000 FE from 10000 FE).
PLATE_ALUMINUM_FE=4000
# Slice 14's bolts: materials/aluminum/macerator/bolt.json is 2 EU/t x
# 200 ticks = 400 EU, one aluminum_bolt to two aluminum_tiny_dust
# certain (readout 6000/32000 FE from 10000 FE).
BOLT_ALUMINUM_FE=4000
# Slice 13's gears: materials/aluminum/macerator/gear.json is 2 EU/t x
# 200 ticks = 400 EU, one aluminum_gear to two aluminum_dust certain
# (readout 6000/32000 FE from 10000 FE).
GEAR_ALUMINUM_FE=4000
# Slice 15's rods: materials/aluminum/macerator/rod.json is 2 EU/t x
# 200 ticks = 400 EU, one aluminum_rod to four aluminum_tiny_dust
# certain (readout 6000/32000 FE from 10000 FE).
ROD_ALUMINUM_FE=4000
# Slice 17's wires: materials/aluminum/macerator/wire.json is 2 EU/t x
# 200 ticks = 400 EU, one aluminum_wire to four aluminum_tiny_dust
# certain (readout 6000/32000 FE from 10000 FE).
WIRE_ALUMINUM_FE=4000
# Slice 18's rings: materials/aluminum/macerator/ring.json is 2 EU/t x
# 200 ticks = 400 EU, one aluminum_ring to four aluminum_tiny_dust
# certain (readout 6000/32000 FE from 10000 FE).
RING_ALUMINUM_FE=4000
# Slice 19's nuggets: materials/aluminum/macerator/nugget.json is
# 2 EU/t x 200 ticks = 400 EU, one aluminum_nugget to one
# aluminum_tiny_dust certain (readout 6000/32000 FE from 10000 FE).
NUGGET_ALUMINUM_FE=4000
# Slice 20's curved plates: materials/aluminum/macerator/curved_plate.json
# is 2 EU/t x 200 ticks = 400 EU, one aluminum_curved_plate to one
# aluminum_dust certain (readout 6000/32000 FE from 10000 FE).
CURVED_ALUMINUM_FE=4000
# Slice 21's large plates: materials/aluminum/macerator/large_plate.json
# is 2 EU/t x 200 ticks = 400 EU, one aluminum_large_plate to four
# aluminum_dust certain (readout 6000/32000 FE from 10000 FE).
LARGE_ALUMINUM_FE=4000
# Slice 22's drill heads: materials/aluminum/macerator/drill_head.json
# is 2 EU/t x 200 ticks = 400 EU, one aluminum_drill_head to 64 + 3 = 67
# aluminum_tiny_dust certain (readout 6000/32000 FE from 10000 FE).
DRILL_ALUMINUM_FE=4000
# Slice 23's blades: materials/aluminum/macerator/blade.json
# is 2 EU/t x 200 ticks = 400 EU, one aluminum_blade to 5
# aluminum_tiny_dust certain (readout 6000/32000 FE from 10000 FE).
BLADE_ALUMINUM_FE=4000
# Slice 24's rotors: materials/aluminum/macerator/rotor.json
# is 2 EU/t x 200 ticks = 400 EU, one aluminum_rotor to 3
# aluminum_dust certain (readout 6000/32000 FE from 10000 FE).
ROTOR_ALUMINUM_FE=4000
# Slice 25's dyes: vanilla_recipes/mixer/dye/black_dye2.json
# is 2 EU/t x 100 ticks = 200 EU, one ink_sac to 1 black_dye
# certain (readout 8000/32000 FE from 10000 FE); lilac makes
# 2 magenta_dye for the same 200 EU.
DYE_FE=2000
# Slice 26's remnants: materials/coke/macerator/gem.json and the
# other five non-compat remnant files are each 2 EU/t x 100 ticks
# = 200 EU (readout 8000/32000 FE from 10000 FE): coke to 1
# coke_dust, lignite_coal to 1 lignite_coal_dust, any
# minecraft:terracotta to 4 brick_dust, any minecraft:logs member
# to 12 wood_pulp, lapis_dust to 1 blue_dye and any
# minecraft:wool member to 4 string.
REMNANT_FE=2000
# Slice 27's mixer dyes: vanilla_recipes/mixer/dye/{cyan_dye,
# black_dye,magenta_dye5}.json are each 2 EU/t x 100 ticks =
# 200 EU at the mixer's LV tier (readout 8000/32000 FE from
# 10000 FE); black_dye also takes its 50 mB of water.
MIXER_FE=2000
MIXER_WATER_MB=50
# Slice 28's steam mixers: the same 200 EU dye rows at the tiers'
# fixed rates on their steam slots (bronze 2 EU/t on 2,000 mB =
# 20,000 FE, 100 ticks; steel 4 EU/t on 4,000 mB = 40,000 FE, 50
# ticks). Each run spends exactly 200 mB of steam (2,000 FE).
STEAM_MIXER_FE=2000
STEEL_STEAM_CAPACITY=40000
STEEL_STEAM_MB=4000
# Slice 29's compressors: materials/aluminum/compressor/main.json is
# 2 EU/t x 200 ticks = 400 EU (one aluminum_ingot to one
# aluminum_plate). The electric tier runs it at its LV base rate
# (max(8, 2) EU/t, 50 ticks: 10,000 FE in reads 6,000 FE); the bronze
# steam tier at its fixed 2 EU/t (200 ticks, 400 mB of steam: a full
# 20,000 FE slot reads 16,000 FE / 1,600 mB); the steel tier at 4 EU/t
# (100 ticks, the same 400 mB: a full 40,000 FE slot reads 36,000 FE
# / 3,600 mB).
COMPRESSOR_FE=4000
COMPRESSOR_MB=400
WIREMILL_FE=4000
WIREMILL_MB=400
CUTTING_FE=2000
CUTTING_MB=200
PACKER_FE=4000
PACKER_MB=400
UNPACKER_FE=4000
UNPACKER_MB=400
# Slice 35's polarizer: materials/cupronickel/polarizer/wire_magnetic.json is
# eu 8 x 200 ticks = 1,600 EU (one wire to one magnetic wire). At the LV base
# rate (8 EU/t) that is 200 ticks: 20,000 FE in reads 4,000 FE.
POLARIZER_FE=16000
# electric_age/component/polarizer/stainless_steel_rod_magnetic.json: eu 16
# x 400 ticks = 6,400 EU = 64,000 FE, more than one LV buffer (3,200 EU)
# holds: two full buffers finish the row.
POLARIZER_TWO_INPUT_FE=64000
# Slice 36's electric furnace: the smelting rows (the runtime-loaded
# cobblestone one and the jar's iron dust one) are each eu 2 x 200 ticks =
# 400 EU at the furnace's LV tier. At the LV base rate (max(8, 2) = 8 EU/t)
# that is 50 ticks: 10,000 FE in reads 6,000 FE. All smelting rows are eu 2,
# so there is no higher-eu furnace row to pin by duration.
ELECTRIC_FURNACE_FE=4000
# Slice 37's electrolyzer: materials/electrolyzer/salt_electrolysis.json is
# eu 8 x 400 ticks = 3,200 EU (two salt dust to one sodium dust and 125 mB
# chlorine) -- exactly the LV buffer, so a full 32,000 FE runs dry.
ELECTROLYZER_SALT_FE=32000
# materials/electrolyzer/water.json: eu 8 x 600 ticks = 4,800 EU
# (3,000 mB water to 2,000 mB hydrogen and 1,000 mB oxygen) = 48,000 FE,
# one and a half LV buffers.
ELECTROLYZER_WATER_FE=48000
# materials/centrifuge/flint.json: eu 8 x 300 ticks = 2,400 EU (one
# gravel to two flint) = 24,000 FE; a full LV buffer reads 8,000 FE after.
CENTRIFUGE_FLINT_FE=24000
# materials/centrifuge/wax.json: eu 8 x 200 ticks = 1,600 EU (200 mB
# naphtha to 150 mB lubricant and one wax) = 16,000 FE, half the buffer.
CENTRIFUGE_WAX_FE=16000
# Slice 39's distillery: oil/distillation/ethanol_from_sugar.json is
# eu 8 x 800 ticks = 6,400 EU (1,000 mB sugar solution to 10 mB ethanol):
# exactly two LV buffers (3,200 EU each), so the first buffer stalls at
# 500 permille and the second finishes it at 0 FE.
DISTILLERY_ETHANOL_FE=64000
# Slice 40's chemical reactor: materials/chemical_reactor/sulfuric_acid.json
# is eu 16 x 200 ticks = 3,200 EU (one sulfur dust plus 200 mB oxygen and
# 200 mB water to 500 mB sulfuric acid): exactly one LV buffer, so a full
# 32,000 FE runs to 0.
CHEMICAL_REACTOR_SULFURIC_FE=32000
# electric_age/component/chemical_reactor/random_acces_memory.json is
# eu 12 x 400 ticks = 4,800 EU (a silicon wafer plus antimony dust and
# aluminum dust, 250 mB argon and 500 mB styrene butadiene rubber, to two
# random access memory) = 48,000 FE: one and a half buffers, so one full
# buffer stalls at 666 permille and 16,000 FE finish it.
CHEMICAL_REACTOR_RAM_FE=48000
# Slice 41's assembler: materials/aluminum/assembler/gear.json is
# eu 2 x 200 ticks = 400 EU (four aluminum plates and one aluminum ring plus
# 100 mB soldering alloy to two aluminum gears): 4,000 FE, run at the LV
# 8 EU/t base rate in 50 ticks, so a full buffer reads 28,000 FE after.
ASSEMBLER_GEAR_FE=4000
# assembler_generated/vanilla_recipes/blast_furnace.json is
# eu 8 x 200 ticks = 1,600 EU (a furnace, five steel plates and three smooth
# stone to two blast furnaces): 16,000 FE, half the buffer.
ASSEMBLER_BLAST_FURNACE_FE=16000
# Slice 42's machine components: materials/aluminum/assembler/
# cable_synthetic_rubber.json is eu 2 x 200 ticks = 400 EU (three aluminum
# wires and 30 mB of synthetic rubber to three aluminum cables): 4,000 FE,
# run at the LV 8 EU/t base rate in 50 ticks.
ASSEMBLER_CABLE_FE=4000
# hatches/basic/assembler/energy_input_hatch.json is eu 8 x 200 ticks =
# 1,600 EU (a basic machine hull and a tin cable to one LV energy input
# hatch): 16,000 FE, half the buffer.
ASSEMBLER_HATCH_FE=16000
# Slice 43's machine components: hatches/advanced/assembler/
# energy_input_hatch.json is eu 8 x 200 ticks = 1,600 EU (an advanced machine
# hull and an electrum cable to one MV energy input hatch): 16,000 FE.
ASSEMBLER_MV_HATCH_FE=16000
# assembler_generated/electric_age/component/craft/motor.json is
# eu 8 x 200 ticks = 1,600 EU (a magnetic steel rod, two steel rods, two tin
# cables and four copper wires to one motor): 16,000 FE.
ASSEMBLER_MOTOR_FE=16000
# Slice 44's machine components: hatches/highly_advanced/assembler/
# energy_input_hatch.json is eu 8 x 200 ticks = 1,600 EU (a highly advanced
# machine hull and an annealed copper cable to one EV energy input hatch):
# 16,000 FE.
ASSEMBLER_EV_HATCH_FE=16000
# assembler_generated/steam_age/bronze/machine_casing.json is
# eu 8 x 200 ticks = 1,600 EU (eight bronze plates and one bronze gear to one
# bronze machine casing): 16,000 FE.
ASSEMBLER_BRONZE_CASING_FE=16000
# Slice 45's machine components: hatches/quantum/assembler/
# energy_input_hatch.json is eu 8 x 200 ticks = 1,600 EU (a quantum machine
# hull and a superconductor cable to one superconductor energy input hatch):
# 16,000 FE.
ASSEMBLER_SUPERCONDUCTOR_HATCH_FE=16000
# assembler_generated/electric_age/component/craft/advanced_motor.json is
# eu 8 x 200 ticks = 1,600 EU (a magnetic stainless steel rod, two stainless
# steel rods, two aluminum cables and four annealed copper wires to one
# advanced motor): 16,000 FE.
ASSEMBLER_ADVANCED_MOTOR_FE=16000
# assembler_generated/steam_age/item_pipe.json is eu 8 x 200 ticks = 1,600 EU
# (six bronze curved plates and two steel gears to sixteen item pipes):
# 16,000 FE.
ASSEMBLER_ITEM_PIPE_FE=16000
# Slice 46's machine components: assembler_generated/steam_age/bronze/furnace.json
# is eu 8 x 200 ticks = 1,600 EU (five bronze plates, one furnace and three fire
# clay bricks to one bronze furnace): 16,000 FE.
ASSEMBLER_BRONZE_FURNACE_FE=16000
# assembler_generated/electric_age/machine/assembler.json is eu 8 x 200 ticks
# = 1,600 EU (four robot arms, two analog circuits, two conveyors and one basic
# machine hull to one assembler): 16,000 FE.
ASSEMBLER_ASSEMBLER_FE=16000
# Slice 47's machine components: hatches/bronze/assembler/fluid_input_hatch.json
# is eu 8 x 200 ticks = 1,600 EU (a bronze tank and a bronze machine casing to
# one bronze fluid input hatch): 16,000 FE.
ASSEMBLER_BRONZE_FLUID_HATCH_FE=16000
# assembler_generated/electric_age/component/craft/large_advanced_motor.json is
# eu 8 x 200 ticks = 1,600 EU (a processing unit, two titanium rods and six
# advanced motors to one large advanced motor): 16,000 FE.
ASSEMBLER_LARGE_ADVANCED_MOTOR_FE=16000
# assembler_generated/electric_age/component/craft/transistor.json is
# eu 8 x 200 ticks = 1,600 EU (three silicon plates, one electrum fine wire and
# three steel plates to two transistors): 16,000 FE.
ASSEMBLER_TRANSISTOR_FE=16000
# Slice 48's machine components: electric_age/component/assembler/inductor.json
# is eu 8 x 200 ticks = 1,600 EU (eight copper wires and one steel rod to four
# inductors): 16,000 FE.
ASSEMBLER_INDUCTOR_FE=16000
# assembler_generated/electric_age/component/craft/op_amp.json is eu 8 x 200
# ticks = 1,600 EU (four resistors, four transistors and one diode to one op
# amp): 16,000 FE.
ASSEMBLER_OP_AMP_FE=16000
# assembler_generated/electric_age/component/craft/piston.json is eu 8 x 200
# ticks = 1,600 EU (a motor, two steel rods, two tin cables, three steel plates
# and a steel gear to one piston): 16,000 FE.
ASSEMBLER_PISTON_FE=16000
# Slice 49's machine components: assembler_generated/electric_age/battery/
# lv_battery.json is eu 8 x 200 ticks = 1,600 EU (a battery alloy plate, two tin
# cables, four battery alloy curved plates and two redstone to one redstone
# battery): 16,000 FE.
ASSEMBLER_LV_BATTERY_FE=16000
# assembler_generated/electric_age/hull/lv_machine_hull.json is eu 8 x 200
# ticks = 1,600 EU (an analog circuit, three tin cables, two redstone batteries
# and one steel machine casing to one basic machine hull): 16,000 FE.
ASSEMBLER_LV_HULL_FE=16000
# materials/superconductor/assembler/coil.json is eu 8 x 200 ticks = 1,600 EU
# (eight superconductor cables to one superconductor coil): 16,000 FE.
ASSEMBLER_SUPERCONDUCTOR_COIL_FE=16000
# Slice 50's machine components: electric_age/component/assembler/capacitor.json
# is eu 8 x 200 ticks = 1,600 EU (two gold plates, two copper wires and one
# rubber sheet to four capacitors): 16,000 FE.
ASSEMBLER_CAPACITOR_FE=16000
# assembler_generated/electric_age/component/craft/not_gate.json is eu 8 x 200
# ticks = 1,600 EU (a resistor, an op amp and an aluminum wire to one not
# gate): 16,000 FE.
ASSEMBLER_NOT_GATE_FE=16000
# materials/cupronickel/assembler/cable_synthetic_rubber.json is eu 2 x 100
# ticks = 200 EU (three cupronickel wires and 30 mB synthetic rubber to three
# cupronickel cables): 2,000 FE.
ASSEMBLER_CUPRONICKEL_CABLE_FE=2000
# Slice 51's machine components: assembler_generated/electric_age/casing/
# advanced_machine_casing.json is eu 8 x 200 ticks = 1,600 EU (eight aluminum
# plates and a basic machine hull to one advanced machine casing): 16,000 FE.
ASSEMBLER_ADVANCED_CASING_FE=16000
# electric_age/upgrades/basic.json is eu 8 x 200 ticks = 1,600 EU (two
# conveyors, four motors, two robot arms and an analog circuit board to four
# basic upgrades): 16,000 FE.
ASSEMBLER_BASIC_UPGRADE_FE=16000
# materials/copper/assembler/cable_synthetic_rubber.json is eu 2 x 100 ticks
# = 200 EU (three copper wires and 30 mB synthetic rubber to three copper
# cables): 2,000 FE.
ASSEMBLER_COPPER_CABLE_FE=2000
# Slice 52's machine components: assembler_generated/electric_age/casing/
# frostproof_machine_casing.json is eu 8 x 200 ticks = 1,600 EU (eight aluminum
# plates and an aluminum gear to one frostproof machine casing): 16,000 FE.
ASSEMBLER_FROSTPROOF_CASING_FE=16000
# assembler_generated/vanilla_recipes/steel_forge_hammer.json is eu 8 x 200
# ticks = 1,600 EU (three steel plates and four steel ingots to two forge
# hammers): 16,000 FE.
ASSEMBLER_FORGE_HAMMER_FE=16000
# hatches/advanced/assembler/item_input_hatch.json is eu 8 x 200 ticks =
# 1,600 EU (a hopper and an advanced machine hull to one advanced item input
# hatch): 16,000 FE.
ASSEMBLER_ADVANCED_ITEM_HATCH_FE=16000
# Slice 53's machine-loader machines: assembler_generated/steam_age/bronze/
# boiler.json is eu 8 x 200 ticks = 1,600 EU (4 bronze plates + a bronze tank +
# 3 fire clay bricks + a furnace to one bronze boiler): 16,000 FE.
ASSEMBLER_BRONZE_BOILER_FE=16000
# Slice 54's machine components: assembler_generated/steam_age/steel/boiler.json
# is eu 8 x 200 ticks = 1,600 EU (four steel plates, a steel tank, three fire
# clay bricks and a furnace to one steel boiler): 16,000 FE, half the buffer.
ASSEMBLER_STEEL_BOILER_FE=16000
# assembler_generated/electric_age/machine/high_pressure_advanced_large_steam_boiler.json
# is eu 8 x 200 ticks = 1,600 EU (four large pumps, two processing units, a
# high pressure large steam boiler and two large advanced pumps): 16,000 FE.
ASSEMBLER_HP_ADVANCED_BOILER_FE=16000
# hatches/steel/assembler/item_input_hatch.json is eu 8 x 200 ticks =
# 1,600 EU (a hopper and a steel machine casing to one steel item input
# hatch): 16,000 FE.
ASSEMBLER_STEEL_HATCH_FE=16000
# Slice 55's machine-loader machines: assembler_generated/steam_age/steel/
# furnace.json is eu 8 x 200 ticks = 1,600 EU (five steel plates, a furnace and
# three fire clay bricks to one steel furnace): 16,000 FE, half the buffer.
ASSEMBLER_STEEL_FURNACE_FE=16000
# Slice 56's coloured item pipes: dyes/black/assembler/item_pipe_direct.json
# is eu 8 x 200 ticks = 1,600 EU (six bronze curved plates, a black dye and
# two steel gears to sixteen black item pipes) -- but the plain item pipe row
# (the same plates and gears, no dye) is earlier in the table and wins the
# first-match scan, so 16,000 FE is what that run costs.
ASSEMBLER_DYE_PIPE_FE=16000
ASSEMBLER_NUCLEAR_HATCH_FE=16000
ASSEMBLER_CASING_PIPE_FE=16000
# Slice 60's iridium casing pipe: assembler_generated/electric_age/casing/
# iridium_machine_casing_pipe.json is eu 8 x 200 ticks = 1,600 EU (a plasma
# handling iridium machine casing, six iridium curved plates and two large
# advanced pumps to two iridium machine casing pipes): 16,000 FE, half the
# buffer.
ASSEMBLER_IRIDIUM_PIPE_FE=16000
# Slice 61's iron tank: materials/iron/assembler/tank.json is eu 8 x 200 ticks
# = 1,600 EU (eight iron plates and one c:glass_blocks member to one iron
# tank): 16,000 FE, half the buffer.
ASSEMBLER_TANK_GLASS_FE=16000
# Slice 62's barrel: vanilla_recipes/assembler/barrel.json is eu 8 x 200 ticks =
# 1,600 EU (six minecraft:planks and two minecraft:wooden_slabs members to two
# barrels): 16,000 FE, half the buffer.
ASSEMBLER_BARREL_SLAB_FE=16000

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || {
    echo "GAME is unset: the SDK package is compiled into the game by the launcher." >&2
    echo "  ports/tools/gh-slice.sh prepare (hosted) modern_industrialization" >&2
    echo "  eval \"\$(ports/tools/hosted workflow env (gh-slice.sh) modern_industrialization)\"" >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

mkdir -p "$E2E_TMP" "$SHOT_DIR"
SCRATCH=$(mktemp -d "$E2E_TMP/modern_industrialization-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
fail() { ctl logs --lines 60 >&2 || true; echo "FAIL: $*" >&2; exit 1; }
on_error() { echo "FAIL: line $1: '$2' exited $?" >&2; ctl logs --lines 40 >&2 || true; }
trap 'on_error "$LINENO" "$BASH_COMMAND"' ERR

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch [WORLD] [--offscreen]
    local world=${1:-$WORLD}
    shift || true
    local mode=--headless
    if [ "${1:-}" = --offscreen ]; then mode=--offscreen; shift; fi
    rm -f "$SOCK"
    cd "$SCRATCH"
    echo "  launch: the launcher-built game carries the package; no --dev-mod ($mode)" >&2
    "$CTL" --socket "$SOCK" launch --game "$GAME" --world "$world" --seed 20261105 --creative \
        "$mode" --wait --resources "$RES" "$@" >/dev/null
    ctl wait-ready 120
    ctl wait 40
}

stop_game() { ctl quit >/dev/null 2>&1 || true; sleep 2; }

block_name() { ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty'; }

# A stone floor at y=99 with clear air above, in the Overworld, and the player
# standing on it at (0.5, 100, 3.5).
arena() {
    ctl tp 0.5 101 3.5 >/dev/null
    ctl wait 20
    ctl command "fill -8 99 -8 24 99 24 minecraft:stone" >/dev/null
    ctl command "fill -8 100 -8 24 110 24 minecraft:air" >/dev/null
    ctl command "kill @e[type=!player]" >/dev/null
    ctl tp 0.5 100 3.5 >/dev/null
    ctl wait 20
    local y feet floor
    y=$(ctl state | jq -r '.player.position[1] // 0')
    feet=$(block_name 0 100 3)
    floor=$(block_name 0 99 3)
    echo "  arena: y=$y floor(0,99,3)=$floor feet(0,100,3)=$feet"
    awk -v y="$y" 'BEGIN { exit !(y >= 99.9) }' || fail "the player is not on the arena floor (y=$y)"
    [ "$feet" = "minecraft:air" ] || fail "the arena volume is not clear ($feet at 0,100,3)"
    [ "$floor" = "minecraft:stone" ] || fail "the arena floor is missing ($floor at 0,99,3)"
}

place() { # place X Y Z ID
    ctl command "setblock $1 $2 $3 $4" >/dev/null
    ctl wait 4
    local got
    got=$(block_name "$1" "$2" "$3")
    echo "  block($1,$2,$3) = $got"
    [ "$got" = "$4" ] || fail "expected $4 at $1,$2,$3, got '$got'"
}

# The non-null slots of the container at a position, as JSON.
slots() { ctl container "$1" "$2" "$3" | jq -c '[.slots[] | select(. != null)]'; }

# How many item slots the block entity at a position exposes to the engine.
slot_count() { ctl container "$1" "$2" "$3" | jq -r '.slots | length'; }

# expect_slots X Y Z COUNT: the block entity exposes exactly COUNT item slots.
# The declared `ModContainer` is not enough: the engine sizes a mod block
# entity's own `items` to it only on a tick that answers `Changed`, so a fresh
# or reloaded machine whose ticks answer `Unchanged` exposes none.
expect_slots() { # X Y Z COUNT
    local got
    got=$(slot_count "$1" "$2" "$3")
    echo "  slots($1,$2,$3) = $got"
    [ "$got" = "$4" ] \
        || fail "the block entity at $1,$2,$3 exposes $got item slots, expected $4: $(ctl container "$1" "$2" "$3" | jq -c '.')"
}

# has X Y Z ITEM COUNT: the container holds exactly COUNT of ITEM.
has() {
    local got
    got=$(slots "$1" "$2" "$3")
    jq -e --arg item "$4" --argjson count "$5" \
        '[.[] | select(.item == $item) | .count] | add // 0 | . == $count' <<<"$got" >/dev/null \
        || fail "expected $5 x $4 at $1,$2,$3; got $got"
    echo "  has($1,$2,$3) $4 x$5: ok"
}

# info X Y Z: this machine's status line, after a fresh reply arrives (the t=
# field makes each reply unique).
info() { # info X Y Z
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E " at $1,$2,$3:" | head -1 || true)
    say "modern_industrialization info $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E " at $1,$2,$3:|No block entity" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-INFO $(jq -c '{chat,action_bar}' <<<"$out")"
}

# set_energy X Y Z AMOUNT [EXPECTED_REPLY]: the harness control
# `/modern_industrialization energy`. A buffer clamps what it cannot hold, so the
# reply names the amount that landed (an energy hatch clamps at its own tier's
# capacity); EXPECTED_REPLY is what the control must answer. The reply carries the
# position, so an earlier leg's line can never mask a refusal (slice 39's trap).
set_energy() { # X Y Z AMOUNT [EXPECTED_REPLY]
    local want=$4 expect=${5:-$4} out
    say "modern_industrialization energy $want $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 40 | jq -r '.chat[]' || true)
        if grep -qF "Energy set to $expect FE at $1,$2,$3." <<<"$out"; then
            echo "  set_energy($1,$2,$3) = $expect FE"
            return
        fi
    done
    fail "could not set $1,$2,$3 to $want FE (expected the reply '$expect')"
}

# lock_recipe X Y Z RECIPE: the harness control
# `/modern_industrialization lock`, the port's stand-in for upstream's GUI
# recipe lock. The reply carries the recipe and the position, so an old line
# cannot mask a refusal.
lock_recipe() { # X Y Z RECIPE
    local out
    say "modern_industrialization lock $4 $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 40 | jq -r '.chat[]' || true)
        if grep -qF "Locked recipe $4 at $1,$2,$3." <<<"$out"; then
            echo "  lock_recipe($1,$2,$3) = $4"
            return
        fi
    done
    fail "could not lock $4 at $1,$2,$3"
}

# expect_energy_refused X Y Z: the control refuses a block entity that is not a
# machine of this port (a bronze item hatch holds no buffer).
expect_energy_refused() { # X Y Z
    local out
    say "modern_industrialization energy 100 $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 20 | jq -r '.chat[]' || true)
        if grep -q "not one of this port's machines; nothing was changed" <<<"$out"; then
            echo "  energy($1,$2,$3) refused, as it should be"
            return
        fi
    done
    fail "the energy control did not refuse $1,$2,$3: $(ctl messages 10 | jq -c .chat)"
}

# set_efficiency X Y Z TICKS: the harness control that warms the macerator.
# The reply carries the position, so an old line cannot mask a refusal.
set_efficiency() { # X Y Z TICKS
    local want=$4 out
    say "modern_industrialization efficiency $want $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 20 | jq -r '.chat[]' || true)
        if grep -qF "Efficiency set to $want ticks at $1,$2,$3." <<<"$out"; then
            echo "  set_efficiency($1,$2,$3) = $want"
            return
        fi
    done
    fail "could not set the efficiency of $1,$2,$3 to $want"
}

# set_fluid X Y Z AMOUNT [TANK] [FLUID]: the harness control
# `/modern_industrialization fluid`, which fills one input tank of the
# machine -- the mixer and electrolyzer with water, the cutting machine with
# lubricant, the centrifuge with naphtha, the distillery with sugar solution,
# the chemical reactor with the named fluid in the named tank -- clamped at
# the tank's size. The reply carries the tank and the position, so an old
# line cannot mask a refusal.
set_fluid() { # X Y Z AMOUNT [TANK] [FLUID]
    local want=$4 tank=${5:-0} fluid=${6:-} out usage
    usage="modern_industrialization fluid $want $1 $2 $3 $tank"
    [ -n "$fluid" ] && usage="$usage $fluid"
    say "$usage"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 40 | jq -r '.chat[]' || true)
        if grep -qE "Fluid set to $want mB .* in tank $tank at $1,$2,$3\." <<<"$out"; then
            echo "  set_fluid($1,$2,$3) = $want mB (fluid machine input)"
            return
        fi
    done
    fail "could not set the fluid tank at $1,$2,$3 to $want mB"
}

energy_of() { sed -nE 's/.* at [-0-9]+,[-0-9]+,[-0-9]+: ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
capacity_of() { sed -nE 's/.* at [-0-9]+,[-0-9]+,[-0-9]+: [0-9]+\/([0-9]+) FE.*/\1/p' <<<"$1"; }
progress_of() { sed -nE 's/.*progress ([0-9]+)\/1000.*/\1/p' <<<"$1"; }
rate_of() { sed -nE 's/.*, ([0-9]+) FE\/t,.*/\1/p' <<<"$1"; }
efficiency_of() { sed -nE 's/.*efficiency ([0-9]+)\/[0-9]+.*/\1/p' <<<"$1"; }
active_of() { sed -nE 's/.*active ([^,]*), t=.*/\1/p' <<<"$1"; }
formed_of() { sed -nE 's/.*formed (true|false).*/\1/p' <<<"$1"; }
missing_of() { sed -nE 's/.*, missing ([0-9]+),.*/\1/p' <<<"$1"; }
hatches_of() { sed -nE 's/.*hatches ([0-9]+).*/\1/p' <<<"$1"; }
steam_of() { sed -nE 's/.*\([0-9]+ EU, ([0-9]+)\/[0-9]+ mB steam\).*/\1/p' <<<"$1"; }
water_of() { sed -nE 's/.*water ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
lubricant_of() { sed -nE 's/.*lubricant ([0-9]+)\/[0-9]+ mB.*/\1/p' <<<"$1"; }
tank_of() { sed -nE "s/.*${1} ([0-9]+)\/[0-9]+ mB.*/\1/p" <<<"$2"; }

expect_info() { # expect_info X Y Z FIELD WANT
    local line got
    line=$(info "$1" "$2" "$3")
    echo "  info($1,$2,$3): $line"
    case "$4" in
        energy) got=$(energy_of "$line") ;;
        progress) got=$(progress_of "$line") ;;
        rate) got=$(rate_of "$line") ;;
        efficiency) got=$(efficiency_of "$line") ;;
        active) got=$(active_of "$line") ;;
        formed) got=$(formed_of "$line") ;;
        missing) got=$(missing_of "$line") ;;
        *) fail "unknown field $4" ;;
    esac
    [ "$got" = "$5" ] || fail "expected $4 = $5 at $1,$2,$3, got '$got' ($line)"
}

# expect_oven X Y Z FORMED MISSING [HATCHES]: the controller's shell answer, parsed.
expect_oven() { # X Y Z FORMED(true|false) MISSING [HATCHES]
    local line got_formed got_missing got_hatches
    line=$(info "$1" "$2" "$3")
    echo "  oven($1,$2,$3): $line"
    got_formed=$(formed_of "$line")
    got_missing=$(missing_of "$line")
    [ "$got_formed" = "$4" ] || fail "expected formed $4 at $1,$2,$3, got '$got_formed' ($line)"
    [ "$got_missing" = "$5" ] || fail "expected missing $5 at $1,$2,$3, got '$got_missing' ($line)"
    if [ $# -ge 6 ]; then
        got_hatches=$(hatches_of "$line")
        [ "$got_hatches" = "$6" ] || fail "expected hatches $6 at $1,$2,$3, got '$got_hatches' ($line)"
    fi
}

# build_shell X Y Z [ITEM_IN ID ITEM_OUT ID ENERGY_IN ID]: upstream's coke oven
# shape around a controller at X,Y,Z — 25 members (skipping the controller and the
# hollow interior (0,0,1)): 22 bricks and three hatches at the positions given, by
# default the three bronze hatches this script names below.
build_shell() { # X Y Z [P1 ID1 P2 ID2 P3 ID3]
    local x=$1 y=$2 z=$3 built=0 hatches=0 dx dy dz id px py pz
    local p1=${4:-$HATCH_IN} i1=${5:-modern_industrialization:bronze_item_input_hatch}
    local p2=${6:-$HATCH_OUT} i2=${7:-modern_industrialization:bronze_item_output_hatch}
    local p3=${8:-$HATCH_FLUID} i3=${9:-modern_industrialization:bronze_fluid_input_hatch}
    for dy in -1 0 1; do
        for dx in -1 0 1; do
            for dz in 0 1 2; do
                if [ "$dx" = 0 ] && [ "$dy" = 0 ] && [ "$dz" != 2 ]; then
                    continue   # the controller (0,0,0) and the interior (0,0,1)
                fi
                px=$((x + dx)); py=$((y + dy)); pz=$((z + dz))
                id=minecraft:bricks
                if [ "$px $py $pz" = "$p1" ]; then
                    id=$i1; hatches=$((hatches + 1))
                elif [ "$px $py $pz" = "$p2" ]; then
                    id=$i2; hatches=$((hatches + 1))
                elif [ "$px $py $pz" = "$p3" ]; then
                    id=$i3; hatches=$((hatches + 1))
                fi
                ctl command "setblock $px $py $pz $id" >/dev/null
                built=$((built + 1))
            done
        done
    done
    ctl wait 4
    echo "  shell($x,$y,$z) = $((built - hatches)) bricks + $hatches hatches"
    [ "$built" = "$OVEN_SHELL" ] || fail "the shape built $built members, expected $OVEN_SHELL"
    [ "$hatches" = 3 ] || fail "the shape placed $hatches hatches, expected 3"
}

# ---------------------------------------------------------------------------
# The coke oven multiblock (slice 2)
# ---------------------------------------------------------------------------

# reset_hatch X Y Z ID: empty a hatch by breaking it and putting it back. A
# block entity's contents are lost with the block, and the whole shell still
# standing re-forms the oven at once. The player stands in front of the shell.
reset_hatch() { # X Y Z ID
    ctl command "execute in minecraft:overworld run tp @s 8.5 101 -1.5" >/dev/null
    ctl wait 4
    ctl command "setblock $1 $2 $3 minecraft:air" >/dev/null
    ctl wait 4
    place "$1" "$2" "$3" "$4"
    ctl wait 6
    expect_oven $COKE_OVEN_AT true 0
}

expect_hatch_storage() { # X Y Z SLOTS
    local got
    got=$(slot_count "$1" "$2" "$3")
    echo "  hatch slots($1,$2,$3) = $got"
    [ "$got" = "$4" ] || fail "the hatch at $1,$2,$3 exposes $got item slots, expected $4"
}

oven_legs() {
    echo "== A: the coke oven controller alone is unformed and names the 25 missing members =="
    place $COKE_OVEN_AT modern_industrialization:coke_oven
    # The controller keeps its own two slots as the run's internal buffer; the
    # hatches the shell adds are what automation reaches (D).
    expect_slots $COKE_OVEN_AT 2
    expect_oven $COKE_OVEN_AT false "$OVEN_SHELL" 0

    echo "== B: control — an unformed coke oven runs nothing and burns nothing over 620 ticks =="
    set_energy $COKE_OVEN_AT 20000
    ctl container $COKE_OVEN_AT minecraft:coal 1 >/dev/null
    ctl wait 620
    line=$(info $COKE_OVEN_AT)
    echo "  $line"
    if [ "$SELFTEST" = 1 ]; then
        echo "  SELFTEST: expecting the unformed oven to have burned its coal and made coke (selftest, must fail)"
        if [ "$(energy_of "$line")" = 20000 ] && [ "$(progress_of "$line")" = 0 ]; then
            fail "SELFTEST flipped: the unformed oven ran nothing and burned nothing, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = 20000 ] || fail "an unformed oven burned energy: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "an unformed oven has progress: $line"
    [ "$(active_of "$line")" = none ] || fail "an unformed oven started a run: $line"
    has $COKE_OVEN_AT minecraft:coal 1
    has $COKE_OVEN_AT modern_industrialization:coke 0

    echo "== C: a 3x3x3 shell of 22 bricks and three bronze hatches forms it =="
    # B put a coal in the controller's own slot; empty it so the hatch is the only
    # way in (a block entity's contents go with the block, and the shell re-forms).
    ctl command "execute in minecraft:overworld run tp @s 8.5 101 -1.5" >/dev/null
    ctl wait 4
    ctl break 8 101 0 >/dev/null
    ctl wait 6
    place $COKE_OVEN_AT modern_industrialization:coke_oven
    build_shell $COKE_OVEN_AT
    expect_oven $COKE_OVEN_AT true 0 3
    [ "$(block_name $HATCH_IN)" = "modern_industrialization:bronze_item_input_hatch" ] \
        || fail "the input hatch is not at $HATCH_IN: $(block_name $HATCH_IN)"
    [ "$(block_name $HATCH_OUT)" = "modern_industrialization:bronze_item_output_hatch" ] \
        || fail "the output hatch is not at $HATCH_OUT: $(block_name $HATCH_OUT)"
    [ "$(block_name $HATCH_FLUID)" = "modern_industrialization:bronze_fluid_input_hatch" ] \
        || fail "the fluid hatch is not at $HATCH_FLUID: $(block_name $HATCH_FLUID)"
    expect_hatch_storage $HATCH_IN 1
    expect_hatch_storage $HATCH_OUT 1
    expect_hatch_storage $HATCH_FLUID 0   # a fluid hatch has a tank, not an item slot
    expect_slots $COKE_OVEN_AT 2          # the controller's internal run buffer

    echo "== D: one coal in the ITEM INPUT HATCH becomes one coke in the ITEM OUTPUT HATCH =="
    set_energy $COKE_OVEN_AT 20000
    ctl container $HATCH_IN minecraft:coal 1 >/dev/null
    ctl wait 30
    line=$(info $COKE_OVEN_AT)
    echo "  running: $line"
    [ "$(active_of "$line")" = modern_industrialization:coke_oven_coal_to_coke ] \
        || fail "the hatch's coal did not start the jar's coke recipe: $line"
    [ "$(rate_of "$line")" = "$OVEN_RATE" ] \
        || fail "the steam tier does not report $OVEN_RATE FE/t: $line"
    [ "$(progress_of "$line")" -gt 0 ] || fail "the formed oven has no progress: $line"
    [ "$(progress_of "$line")" -lt 1000 ] || fail "the formed oven finished in 30 ticks: $line"
    has $HATCH_IN minecraft:coal 0     # the pump moved it into the run
    ctl wait 620
    line=$(info $COKE_OVEN_AT)
    echo "  $line"
    [ "$(energy_of "$line")" = $((20000 - OVEN_FE)) ] \
        || fail "the coke run did not cost exactly $OVEN_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the coke run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the coke run did not end: $line"
    has $HATCH_OUT modern_industrialization:coke 1   # the pump moved it out
    has $COKE_OVEN_AT modern_industrialization:coke 0

    echo "== D2: the jar's second coke oven recipe (coal dust), through the hatch =="
    reset_hatch $HATCH_OUT modern_industrialization:bronze_item_output_hatch
    set_energy $COKE_OVEN_AT 20000
    ctl container $HATCH_IN modern_industrialization:coal_dust 1 >/dev/null
    ctl wait 620
    line=$(info $COKE_OVEN_AT)
    echo "  $line"
    [ "$(energy_of "$line")" = $((20000 - OVEN_FE)) ] \
        || fail "the coal-dust run did not cost exactly $OVEN_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the coal-dust run did not finish: $line"
    has $HATCH_OUT modern_industrialization:coke_dust 1

    echo "== D3: the items the package ships and an unknown id =="
    known=$(ctl give modern_industrialization:coke_dust 1)
    echo "  give(coke_dust) = $known"
    jq -e '.ok == true' <<<"$known" >/dev/null || fail "give coke_dust failed: $known"
    unknown=$(ctl give modern_industrialization:no_such_item 1 || true)
    echo "  give(no_such_item) = $unknown"
    if jq -e '.ok == true' <<<"$unknown" >/dev/null 2>&1; then
        fail "an unknown item id was accepted: $unknown"
    fi

    echo "== E: breaking one brick unforms the oven and freezes the run =="
    reset_hatch $HATCH_OUT modern_industrialization:bronze_item_output_hatch
    set_energy $COKE_OVEN_AT 20000
    ctl container $HATCH_IN minecraft:coal 1 >/dev/null
    ctl wait 60
    running=$(info $COKE_OVEN_AT)
    echo "  before the break: $running"
    [ "$(progress_of "$running")" -gt 0 ] || fail "the second run did not start: $running"
    [ "$(progress_of "$running")" -lt 1000 ] || fail "the second run finished too early: $running"
    # A real player break (not `/setblock air`) from behind the shell: the shell must
    # unform on the same `Level.setBlock` the block_changed hook hears.
    ctl command "execute in minecraft:overworld run tp @s 8.5 101 4.5" >/dev/null
    ctl wait 4
    ctl break 7 102 2 >/dev/null
    ctl wait 6
    [ "$(block_name 7 102 2)" = "minecraft:air" ] \
        || fail "the player break did not remove the brick at 7,102,2: $(block_name 7 102 2)"
    expect_oven $COKE_OVEN_AT false 1
    frozen=$(info $COKE_OVEN_AT)
    frozen_energy=$(energy_of "$frozen")
    frozen_progress=$(progress_of "$frozen")
    ctl wait 120
    line=$(info $COKE_OVEN_AT)
    echo "  after 120 unformed ticks: $line"
    [ "$(energy_of "$line")" = "$frozen_energy" ] \
        || fail "an unformed oven kept burning energy: $line"
    [ "$(progress_of "$line")" = "$frozen_progress" ] \
        || fail "an unformed oven kept making progress: $line"
    has $HATCH_OUT modern_industrialization:coke 0
    echo "  a coil in the gap does not re-form it (the shell is block-specific)"
    place 7 102 2 modern_industrialization:cupronickel_coil
    ctl wait 6
    expect_oven $COKE_OVEN_AT false 1
    echo "  a brick put back re-forms it and the paused run finishes"
    place 7 102 2 minecraft:bricks
    ctl wait 6
    expect_oven $COKE_OVEN_AT true 0 3
    ctl wait 620
    line=$(info $COKE_OVEN_AT)
    echo "  resumed: $line"
    [ "$(energy_of "$line")" = $((20000 - OVEN_FE)) ] \
        || fail "the paused ticks cost nothing, so the whole run is $OVEN_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the resumed run did not finish: $line"
    has $HATCH_OUT modern_industrialization:coke 1

    echo "== F: a hatch in a middle-ring position (HatchFlags.NO_HATCH) does not form it =="
    place 9 101 2 modern_industrialization:bronze_item_input_hatch
    ctl wait 6
    expect_oven $COKE_OVEN_AT false 1
    place 9 101 2 minecraft:bricks
    ctl wait 6
    expect_oven $COKE_OVEN_AT true 0 3
}

# ---------------------------------------------------------------------------
# The mod-readable coke recipe kind (slice 3)
# ---------------------------------------------------------------------------

recipes_legs() {
    echo "== G: /modern_industrialization recipes reads the coke oven kind back =="
    local out lines
    out=$(ctl messages 40)
    say "modern_industrialization recipes"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 60)
        if jq -r '.chat[]' <<<"$out" | grep -x "modern_industrialization:coke_oven: 2 recipes" >/dev/null; then
            break
        fi
    done
    lines=$(jq -r '.chat[]' <<<"$out" | grep -E "^modern_industrialization:coke_oven/coke(_dust)? ")
    echo "$lines" | sed 's/^/  /'
    jq -r '.chat[]' <<<"$out" | grep -x "modern_industrialization:coke_oven: 2 recipes" >/dev/null \
        || fail "the recipe kind did not list its 2 recipes: $(jq -c .chat <<<"$out")"
    grep -q '"duration":600' <<<"$lines" || fail "the recipe data's duration is not readable: $lines"
    grep -q '"item":"minecraft:coal"' <<<"$lines" || fail "the coke recipe's input is not readable: $lines"
    grep -q '"item":"modern_industrialization:coke"' <<<"$lines" || fail "the coke recipe's output is not readable: $lines"
    grep -q '"item":"modern_industrialization:coke_dust"' <<<"$lines" || fail "the coal-dust recipe is missing: $lines"
}

# ---------------------------------------------------------------------------
# The add-on companions and the matcher's 3x3x4 harness check (slice 3)
# ---------------------------------------------------------------------------

# build_shape_fixture X Y Z: the 3x3x4 shell `/modern_industrialization shape`
# matches — 33 members (the controller and two interior blocks are not members):
# 17 bronze-plated bricks, then 16 coil positions, the two roof corners holding
# hatches. Same order as `runtime::pyrolyse_shape_fixture`.
build_shape_fixture() { # X Y Z
    local x=$1 y=$2 z=$3 index=0 built=0 dx dy dz px py pz id
    for dy in 0 1 2 3; do
        for dz in 0 1 2; do
            for dx in -1 0 1; do
                case "$dx $dy $dz" in
                    "0 0 0"|"0 0 1"|"0 0 2") continue ;;
                esac
                px=$((x + dx)); py=$((y + dy)); pz=$((z + dz))
                id=modern_industrialization:cupronickel_coil
                [ "$index" -lt 17 ] && id=modern_industrialization:bronze_plated_bricks
                [ "$dx $dy $dz" = "-1 3 0" ] && id=modern_industrialization:bronze_item_input_hatch
                [ "$dx $dy $dz" = "1 3 2" ] && id=modern_industrialization:bronze_fluid_input_hatch
                ctl command "setblock $px $py $pz $id" >/dev/null
                index=$((index + 1)); built=$((built + 1))
            done
        done
    done
    ctl wait 6
    echo "  shape fixture($x,$y,$z) = $built members"
    [ "$built" = 33 ] || fail "the 3x3x4 fixture built $built members, expected 33"
}

shape_at() { # X Y Z -> the reply line
    local before out line
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "^pyrolyse shape at $1,$2,$3:" | head -1 || true)
    say "modern_industrialization shape $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 30)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "^pyrolyse shape at $1,$2,$3:" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then
            echo "$line"
            return
        fi
    done
    echo "NO-SHAPE $(jq -c . <<<"$out")"
}

expect_shape() { # X Y Z FORMED MISSING HATCHES
    local read_line got_formed got_missing got_hatches
    read_line=$(shape_at "$1" "$2" "$3")
    echo "  shape($1,$2,$3): $read_line"
    got_formed=$(formed_of "$read_line")
    got_missing=$(missing_of "$read_line")
    got_hatches=$(hatches_of "$read_line")
    [ "$got_formed" = "$4" ] || fail "expected the 3x3x4 shape formed $4, got '$got_formed' ($read_line)"
    [ "$got_missing" = "$5" ] || fail "expected the 3x3x4 shape missing $5, got '$got_missing' ($read_line)"
    [ "$got_hatches" = "$6" ] || fail "expected the 3x3x4 shape hatches $6, got '$got_hatches' ($read_line)"
}

shape_legs() {
    local sx sy sz
    read -r sx sy sz <<<"$SHAPE_AT"
    echo "== H: the add-on companions and the 3x3x4 matcher check =="
    echo "  the companion blocks are this package's and readable"
    place 20 100 6 modern_industrialization:bronze_plated_bricks
    place 20 100 7 modern_industrialization:cupronickel_coil
    place 20 100 8 modern_industrialization:kanthal_coil
    build_shape_fixture $SHAPE_AT
    expect_shape $SHAPE_AT true 0 2
    echo "  one coil broken is missing 1"
    ctl command "setblock $((sx + 1)) $((sy + 2)) $((sz + 0)) minecraft:air" >/dev/null
    ctl wait 6
    expect_shape $SHAPE_AT false 1 2
    echo "  a brick where a coil belongs is still unformed"
    ctl command "setblock $((sx + 1)) $((sy + 2)) $((sz + 0)) modern_industrialization:bronze_plated_bricks" >/dev/null
    ctl wait 6
    expect_shape $SHAPE_AT false 1 2
    echo "  the coil back re-forms it"
    ctl command "setblock $((sx + 1)) $((sy + 2)) $((sz + 0)) modern_industrialization:cupronickel_coil" >/dev/null
    ctl wait 6
    expect_shape $SHAPE_AT true 0 2
}

# ---------------------------------------------------------------------------
# The energy hatch family (slice 4)
# ---------------------------------------------------------------------------

# empty_block X Y Z ID: a block's contents go with the block, and the whole shell
# still standing re-forms the oven on the placement.
empty_block() { # X Y Z ID
    ctl command "setblock $1 $2 $3 minecraft:air" >/dev/null
    ctl wait 4
    place "$1" "$2" "$3" "$4"
    ctl wait 6
}

energy_legs() {
    local line i tier id want sx sy sz

    echo "== P: the energy hatch family — five tiers with their own caps =="
    # `EnergyHatch`'s buffer is `30 * 20 * tier.eu` EU; at this mod's 1 EU = 10 FE
    # that is 6,000 FE per tier EU: LV 192,000, MV 768,000, HV 6,144,000, EV
    # 49,152,000, and the superconductor tier's 768,000,000,000 FE past the pin's
    # 32-bit buffer (i32::MAX FE stands in, `notes.md`).
    i=0
    for spec in "lv 192000" "mv 768000" "hv 6144000" "ev 49152000"; do
        set -- $spec; tier=$1; want=$2
        id=modern_industrialization:${tier}_energy_input_hatch
        place 0 $((100 + i)) 8 "$id"
        line=$(info 0 $((100 + i)) 8)
        echo "  $line"
        [ "$(capacity_of "$line")" = "$want" ] \
            || fail "the $tier hatch's capacity is not $want FE: $line"
        [ "$(energy_of "$line")" = 0 ] || fail "a fresh $tier hatch is not empty: $line"
        # Over-fill it: the tier's own cap is what lands, not the amount asked for.
        set_energy 0 $((100 + i)) 8 $((want * 2)) "$want"
        line=$(info 0 $((100 + i)) 8)
        echo "  $line"
        [ "$(energy_of "$line")" = "$want" ] \
            || fail "the $tier hatch did not clamp at $want FE: $line"
        i=$((i + 1))
    done
    place 0 104 8 modern_industrialization:superconductor_energy_input_hatch
    line=$(info 0 104 8)
    echo "  $line"
    [ "$(capacity_of "$line")" = "$E_SV_CAP" ] \
        || fail "the superconductor hatch's capacity is not i32::MAX FE: $line"
    # i32::MAX FE is the largest the pin's buffer holds, so this fill is exact
    # rather than clamped: nothing larger fits the control's own integer argument.
    set_energy 0 104 8 "$E_SV_CAP" "$E_SV_CAP"
    line=$(info 0 104 8)
    echo "  $line"
    [ "$(energy_of "$line")" = "$E_SV_CAP" ] \
        || fail "the superconductor hatch did not take i32::MAX FE: $line"
    echo "  an output hatch has the same tier cap"
    place 4 104 8 modern_industrialization:lv_energy_output_hatch
    line=$(info 4 104 8)
    echo "  $line"
    [ "$(capacity_of "$line")" = 192000 ] \
        || fail "the LV output hatch's capacity is not 192,000 FE: $line"

    echo "== P2: an LV energy input hatch holds a shell position, and the readout names it =="
    place $ECO_AT modern_industrialization:coke_oven
    build_shell $ECO_AT \
        "$E_ITEM_IN" modern_industrialization:bronze_item_input_hatch \
        "$E_ITEM_OUT" modern_industrialization:bronze_item_output_hatch \
        "$E_HATCH_IN" modern_industrialization:lv_energy_input_hatch
    expect_oven $ECO_AT true 0 3
    line=$(info $ECO_AT)
    echo "  oven($ECO_AT): $line"
    grep -q "lv_energy_input_hatch" <<<"$line" \
        || fail "the shell readout does not name the energy hatch: $line"
    echo "  a middle-ring position still refuses one (the jar gives it no hatch flags)"
    place 15 101 0 modern_industrialization:hv_energy_input_hatch
    ctl wait 6
    expect_oven $ECO_AT false 1 3
    place 15 101 0 minecraft:bricks
    ctl wait 6
    expect_oven $ECO_AT true 0 3

    echo "== Q: exactly what goes into the hatch arrives in the controller's buffer =="
    set_energy $ECO_AT 0
    ctl wait 4
    set_energy $E_HATCH_IN 5000
    ctl wait 10
    expect_oven $ECO_AT true 0 3
    expect_info $ECO_AT energy 5000
    line=$(info $E_HATCH_IN)
    echo "  $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the hatch kept what the controller took: $line"

    echo "== R: 12,000 FE from the hatch pays for one coke run; 11,980 FE does not =="
    set_energy $ECO_AT 0
    set_energy $E_HATCH_IN 12000
    ctl container $E_ITEM_IN minecraft:coal 1 >/dev/null
    ctl wait 640
    line=$(info $ECO_AT)
    echo "  $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the coke run did not spend the hatch's 12,000 FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the coke run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the coke run did not end: $line"
    has $E_ITEM_OUT modern_industrialization:coke 1
    has $ECO_AT modern_industrialization:coke 0
    line=$(info $E_HATCH_IN)
    echo "  $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the hatch still holds energy after the run: $line"

    echo "  the last 20 FE are what finish it: an 11,980 FE fill stalls 2 EU short"
    empty_block $E_ITEM_OUT modern_industrialization:bronze_item_output_hatch
    expect_oven $ECO_AT true 0 3
    set_energy $ECO_AT 0
    set_energy $E_HATCH_IN 11980
    ctl container $E_ITEM_IN minecraft:coal 1 >/dev/null
    ctl wait 640
    line=$(info $ECO_AT)
    echo "  $line"
    if [ "$NEGATIVE" = 1 ]; then
        echo "  NEGATIVE: expecting the 11,980 FE run to have made its coke (this must fail)"
        if [ "$(energy_of "$line")" = 0 ] && [ "$(progress_of "$line")" = 998 ]; then
            fail "NEGATIVE flipped: the 11,980 FE run made no coke, as it should not"
        fi
    fi
    [ "$(energy_of "$line")" = 0 ] || fail "the short run left energy in the controller: $line"
    [ "$(progress_of "$line")" = 998 ] || fail "the short run is not 2 EU from its end: $line"
    [ "$(active_of "$line")" = modern_industrialization:coke_oven_coal_to_coke ] \
        || fail "the short run is not stalled on its recipe: $line"
    has $E_ITEM_OUT modern_industrialization:coke 0
    has $E_ITEM_IN minecraft:coal 0
    echo "  20 more FE finish the same run"
    set_energy $E_HATCH_IN 20
    ctl wait 20
    line=$(info $ECO_AT)
    echo "  $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the finished run left energy behind: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the stalled run did not finish: $line"
    has $E_ITEM_OUT modern_industrialization:coke 1

    echo "== S: an energy OUTPUT hatch drains the controller's buffer =="
    empty_block $E_HATCH_IN modern_industrialization:lv_energy_output_hatch
    ctl wait 6
    expect_oven $ECO_AT true 0 3
    line=$(info $ECO_AT)
    echo "  oven($ECO_AT): $line"
    grep -q "lv_energy_output_hatch" <<<"$line" \
        || fail "the shell readout does not name the output hatch: $line"
    set_energy $ECO_AT 1000
    ctl wait 10
    line=$(info $E_HATCH_IN)
    echo "  $line"
    [ "$(energy_of "$line")" = 1000 ] \
        || fail "the output hatch did not take the controller's buffer: $line"
    expect_info $ECO_AT energy 0

    echo "== T: the add-on's 3x3x4 shell takes an energy hatch, named by its readout =="
    read -r sx sy sz <<<"$SHAPE_AT"
    place $((sx - 1)) $((sy + 3)) $sz modern_industrialization:hv_energy_input_hatch
    ctl wait 6
    line=$(shape_at $SHAPE_AT)
    echo "  shape($SHAPE_AT): $line"
    [ "$(formed_of "$line")" = true ] \
        || fail "the 3x3x4 shell with an energy hatch does not form: $line"
    grep -q "hv_energy_input_hatch" <<<"$line" \
        || fail "the shape readout does not name the energy hatch: $line"
    echo "  the control refuses a hatch that holds no buffer"
    expect_energy_refused $HATCH_IN
}

# ---------------------------------------------------------------------------
# The electric macerator (slice 1, the regression)
# ---------------------------------------------------------------------------

macerator_legs() {
    echo "== E: a fresh machine is empty and idle =="
    place 0 100 0 modern_industrialization:electric_macerator
    # The declared container (one input, four outputs) must be visible to the
    # engine on the very first tick, not only once something has changed.
    expect_slots 0 100 0 5
    line=$(info 0 100 0)
    echo "  $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a fresh machine stored FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "a fresh machine has progress: $line"
    [ "$(rate_of "$line")" = 0 ] || fail "a fresh machine reports a rate: $line"
    [ "$(efficiency_of "$line")" = 0 ] || fail "a fresh machine is warm: $line"
    [ "$(active_of "$line")" = none ] || fail "a fresh machine has a recipe: $line"
    case "$line" in
        *"/$CAPACITY FE"*) ;;
        *) fail "the buffer is not $CAPACITY FE: $line" ;;
    esac

    echo "== F: control — input, no energy, nothing happens =="
    place 0 100 4 modern_industrialization:electric_macerator
    ctl container 0 100 4 minecraft:stone 1 >/dev/null
    ctl wait 40
    line=$(info 0 100 4)
    echo "  $line"
    [ "$(active_of "$line")" = none ] || fail "a machine with no energy started a run: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "a machine with no energy has progress: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a machine with no energy stored FE: $line"
    has 0 100 4 minecraft:stone 1

    echo "== G: control — energy, no input, nothing happens =="
    place 4 100 0 modern_industrialization:electric_macerator
    set_energy 4 100 0 10000
    ctl wait 40
    expect_info 4 100 0 energy 10000
    expect_info 4 100 0 active none

    echo "== H: one stone becomes one cobblestone for exactly $STONE_FE FE =="
    set_energy 0 100 0 10000
    ctl container 0 100 0 minecraft:stone 1 >/dev/null
    ctl wait 40
    line=$(info 0 100 0)
    echo "  $line"
    [ "$(energy_of "$line")" = $((10000 - STONE_FE)) ] \
        || fail "the stone run did not cost exactly $STONE_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the stone run did not finish: $line"
    has 0 100 0 minecraft:cobblestone 1

    echo "== I: one iron ore becomes three raw iron for exactly $IRON_ORE_FE FE =="
    ctl container 0 100 0 minecraft:iron_ore 1 >/dev/null
    ctl wait 70
    line=$(info 0 100 0)
    echo "  $line"
    [ "$(energy_of "$line")" = $((10000 - STONE_FE - IRON_ORE_FE)) ] \
        || fail "the iron-ore run did not cost exactly $IRON_ORE_FE FE: $line"
    has 0 100 0 minecraft:raw_iron 3
    has 0 100 0 minecraft:cobblestone 1

    echo "== J: at efficiency $OVERCLOCK_TICKS the machine runs at $OVERCLOCK_RATE FE/t =="
    # An ancient debris is 800 ticks at 2 EU/t (1600 EU = 16,000 FE), so it is still
    # running when the rate is read, and 1600 EU at 32 EU/t is 50 ticks.
    set_efficiency 0 100 0 $OVERCLOCK_TICKS
    expect_info 0 100 0 efficiency $OVERCLOCK_TICKS
    set_energy 0 100 0 20000
    ctl container 0 100 0 minecraft:ancient_debris 1 >/dev/null
    ctl wait 3
    line=$(info 0 100 0)
    echo "  $line"
    [ "$(rate_of "$line")" = $OVERCLOCK_RATE ] \
        || fail "the overclocked machine does not report $OVERCLOCK_RATE FE/t: $line"
    [ "$(progress_of "$line")" -gt 0 ] || fail "the overclocked run did not start: $line"
    ctl wait 70
    line=$(info 0 100 0)
    echo "  $line"
    [ "$(energy_of "$line")" = $((20000 - DEBRIS_FE)) ] \
        || fail "the overclocked run did not cost exactly $DEBRIS_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the overclocked run did not finish: $line"
    has 0 100 0 minecraft:netherite_scrap 2

    echo "== K: a run in progress survives save, quit and relaunch =="
    # A diamond is 800 ticks of recipe time at 2 EU/t (1600 EU = 16,000 FE), long
    # enough that the save and the relaunch cannot finish it.
    set_efficiency 0 100 0 0
    set_energy 0 100 0 20000
    ctl container 0 100 0 minecraft:diamond 1 >/dev/null
    ctl wait 20
    before=$(info 0 100 0)
    echo "  before save: $before"
    before_progress=$(progress_of "$before")
    before_energy=$(energy_of "$before")
    [ "${before_progress:-0}" -gt 0 ] || fail "the run did not start: $before"
    [ "${before_progress:-0}" -lt 1000 ] || fail "the run finished before the save: $before"
    [ "${before_energy:-0}" -lt 20000 ] || fail "the run spent no energy: $before"
    ctl save | sed 's/^/  /'
    stop_game
    launch "$WORLD"
    ctl command "execute in minecraft:overworld run tp @s 0.5 100 3.5" >/dev/null
    ctl wait 40 >/dev/null
    # A reloaded machine gets its five slots back too (the saved list keeps only
    # the occupied ones, so the first tick after the load has to grow it again).
    expect_slots 0 100 0 5
    after=$(info 0 100 0)
    echo "  after relaunch: $after"
    [ "$(progress_of "$after")" -lt 1000 ] || fail "the saved run finished during the relaunch: $after"
    if [ "$(active_of "$after")" = "modern_industrialization:diamond_to_diamond_dust" ]; then
        [ "$(progress_of "$after")" -gt 0 ] || fail "the saved run was lost: $after"
    else
        # A slow relaunch can finish this 800-tick run: the saved state is then
        # proven by the exact final numbers (the run spent exactly its cost and
        # gave its output) instead of by a half-finished one.
        [ "$(energy_of "$after")" = $((20000 - DIAMOND_FE)) ] \
            || fail "the saved run was lost: $after"
    fi
    ctl wait 850
    final=$(info 0 100 0)
    echo "  resumed to: $final"
    [ "$(energy_of "$final")" = $((20000 - DIAMOND_FE)) ] \
        || fail "the resumed run did not cost exactly $DIAMOND_FE FE: $final"
    [ "$(progress_of "$final")" = 0 ] || fail "the resumed run did not finish: $final"
    has 0 100 0 modern_industrialization:diamond_dust 1
}

# ---------------------------------------------------------------------------
# The steam pair (slice 5): the bronze macerator and the bronze furnace
# ---------------------------------------------------------------------------

steam_legs() {
    echo "== U: control — a bronze macerator with no steam runs nothing =="
    place -4 100 -4 modern_industrialization:bronze_macerator
    expect_slots -4 100 -4 5
    ctl container -4 100 -4 minecraft:stone 1 >/dev/null
    ctl wait 120
    line=$(info -4 100 -4)
    echo "  $line"
    if [ "$SELFTEST" = steam ]; then
        echo "  SELFTEST: expecting the steam-less macerator to have processed its stone (selftest: must fail)"
        if [ "$(energy_of "$line")" = 0 ] && [ "$(progress_of "$line")" = 0 ] \
            && [ "$(active_of "$line")" = none ]; then
            fail "SELFTEST flipped: the steam-less bronze macerator made nothing, as it should"
        fi
    fi
    [ "$(active_of "$line")" = none ] || fail "a macerator with no steam started a run: $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a macerator with no steam stored FE: $line"
    has -4 100 -4 minecraft:stone 1
    has -4 100 -4 minecraft:cobblestone 0

    echo "== U2: the bronze macerator on steam — one stone to one cobblestone for exactly $STEAM_STONE_MB mB =="
    place -4 100 0 modern_industrialization:bronze_macerator
    expect_slots -4 100 0 5
    line=$(info -4 100 0)
    echo "  $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a fresh bronze macerator stored FE: $line"
    [ "$(steam_of "$line")" = 0 ] || fail "a fresh bronze macerator holds steam: $line"
    [ "$(active_of "$line")" = none ] || fail "a fresh bronze macerator has a recipe: $line"
    case "$line" in
        *"/$STEAM_CAPACITY FE"*) ;;
        *) fail "the steam slot is not $STEAM_CAPACITY FE: $line" ;;
    esac
    set_energy -4 100 0 99999 $STEAM_CAPACITY
    expect_info -4 100 0 energy $STEAM_CAPACITY
    line=$(info -4 100 0)
    [ "$(steam_of "$line")" = $STEAM_CAPACITY_MB ] \
        || fail "an over-filled steam slot did not clamp at $STEAM_CAPACITY_MB mB: $line"
    echo "  steam clamped: $line"
    ctl container -4 100 0 minecraft:stone 1 >/dev/null
    ctl wait 5
    line=$(info -4 100 0)
    echo "  running: $line"
    [ "$(rate_of "$line")" = $STEAM_RATE ] \
        || fail "the bronze macerator does not report $STEAM_RATE FE/t: $line"
    [ "$(progress_of "$line")" -gt 0 ] || fail "the steam run did not start: $line"
    ctl wait 120
    line=$(info -4 100 0)
    echo "  $line"
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_STONE_MB * 10)) ] \
        || fail "the stone run did not cost exactly $STEAM_STONE_MB mB of steam: $line"
    [ "$(steam_of "$line")" = $((STEAM_CAPACITY_MB - STEAM_STONE_MB)) ] \
        || fail "the steam buffer did not fall by $STEAM_STONE_MB mB: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the steam run did not finish: $line"
    has -4 100 0 minecraft:cobblestone 1
    has -4 100 0 minecraft:stone 0

    echo "== V0: the shipped furnace table carries no vanilla-conversion block =="
    # Slice 16: the 67 vanilla smelting-conversion rows that shipped until
    # 0.2.14 are Mojang data and must not ship; the carried table is the
    # jar's own 3 dust-to-ingot rows, and vanilla smelting is read at
    # runtime from the player's loaded game data (leg V/AZ below).
    vanilla_rows=$(grep -c '// minecraft/recipe/' "$PORT/src/furnace_recipes.rs" || true)
    jar_rows=$(grep -c '// jar materials/' "$PORT/src/furnace_recipes.rs" || true)
    echo "  src/furnace_recipes.rs: vanilla-conversion rows=$vanilla_rows jar dust rows=$jar_rows"
    [ "$vanilla_rows" = 0 ] || fail "furnace_recipes.rs still ships $vanilla_rows vanilla-conversion rows"
    [ "$jar_rows" = 3 ] || fail "furnace_recipes.rs does not carry the jar's 3 dust rows"
    pkg_vanilla=$(unzip -p "$PORT/modern_industrialization.hmod" src/furnace_recipes.rs | grep -c '// minecraft/recipe/' || true)
    pkg_jar=$(unzip -p "$PORT/modern_industrialization.hmod" src/furnace_recipes.rs | grep -c '// jar materials/' || true)
    echo "  modern_industrialization.hmod src/furnace_recipes.rs: vanilla-conversion rows=$pkg_vanilla jar dust rows=$pkg_jar"
    [ "$pkg_vanilla" = 0 ] || fail "the package still ships $pkg_vanilla vanilla-conversion rows"
    [ "$pkg_jar" = 3 ] || fail "the package does not carry the jar's 3 dust rows"

    echo "== V: the bronze furnace on steam — two runtime-loaded smelting rows, $STEAM_FURNACE_MB mB each =="
    place -4 100 4 modern_industrialization:bronze_furnace
    expect_slots -4 100 4 2
    line=$(info -4 100 4)
    echo "  $line"
    [ "$(energy_of "$line")" = 0 ] || fail "a fresh bronze furnace stored FE: $line"
    set_energy -4 100 4 $STEAM_CAPACITY
    ctl container -4 100 4 minecraft:cobblestone 1 >/dev/null
    ctl wait 220
    line=$(info -4 100 4)
    echo "  $line"
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_FURNACE_MB * 10)) ] \
        || fail "the cobblestone smelt did not cost exactly $STEAM_FURNACE_MB mB: $line"
    [ "$(steam_of "$line")" = $((STEAM_CAPACITY_MB - STEAM_FURNACE_MB)) ] \
        || fail "the furnace steam buffer did not fall by $STEAM_FURNACE_MB mB: $line"
    has -4 100 4 minecraft:stone 1
    has -4 100 4 minecraft:cobblestone 0
    # The stone in the one output slot leaves no room for a different product
    # (upstream's start check, correctly), so the second smelt runs on a second,
    # fresh furnace at -4,100,-8.
    place -4 100 -8 modern_industrialization:bronze_furnace
    expect_slots -4 100 -8 2
    set_energy -4 100 -8 $STEAM_CAPACITY
    ctl container -4 100 -8 minecraft:raw_iron 1 >/dev/null
    ctl wait 220
    line=$(info -4 100 -8)
    echo "  $line"
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_FURNACE_MB * 10)) ] \
        || fail "the raw iron smelt did not cost exactly $STEAM_FURNACE_MB mB: $line"
    has -4 100 -8 minecraft:iron_ingot 1
    has -4 100 -8 minecraft:stone 0

    echo "== V2: control — steam in the furnace, no input, nothing happens =="
    place 4 100 -4 modern_industrialization:bronze_furnace
    expect_slots 4 100 -4 2
    set_energy 4 100 -4 5000
    ctl wait 40
    expect_info 4 100 -4 energy 5000
    expect_info 4 100 -4 active none
}

# ---------------------------------------------------------------------------
# The tag/list-ingredient smelting rows (slice 64): the loaded recipe's first
# ingredient is a tag or a list, and the furnace runs one row per member.
# ---------------------------------------------------------------------------

furnace_tag_legs() {
    echo "== FA: a tag-ingredient smelting row runs from a tag member (oak_log -> charcoal) =="
    # #minecraft:logs_that_burn is a tag: before this slice the furnace's
    # exact-item table had no row for any member, so nothing started.
    place -8 100 -4 modern_industrialization:bronze_furnace
    expect_slots -8 100 -4 2
    set_energy -8 100 -4 $STEAM_CAPACITY
    ctl container -8 100 -4 minecraft:oak_log 1 >/dev/null
    ctl wait 220
    line=$(info -8 100 -4)
    echo "  $line"
    if [ "$SELFTEST" = furnace ]; then
        echo "  SELFTEST: expecting the tag member to have smelted into charcoal (selftest: must fail)"
        if [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_FURNACE_MB * 10)) ] \
            && [ "$(progress_of "$line")" = 0 ]; then
            fail "SELFTEST flipped: the bronze furnace smelted the tag member for exactly $STEAM_FURNACE_MB mB, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_FURNACE_MB * 10)) ] \
        || fail "the tag-member smelt did not cost exactly $STEAM_FURNACE_MB mB: $line"
    [ "$(steam_of "$line")" = $((STEAM_CAPACITY_MB - STEAM_FURNACE_MB)) ] \
        || fail "the tag-member steam buffer did not fall by $STEAM_FURNACE_MB mB: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the tag-member smelt did not finish: $line"
    has -8 100 -4 minecraft:charcoal 1
    has -8 100 -4 minecraft:oak_log 0

    echo "== FA2: a list-ingredient row runs from one listed tool (iron_pickaxe -> iron_nugget) =="
    place -8 100 0 modern_industrialization:bronze_furnace
    expect_slots -8 100 0 2
    set_energy -8 100 0 $STEAM_CAPACITY
    ctl container -8 100 0 minecraft:iron_pickaxe 1 >/dev/null
    ctl wait 220
    line=$(info -8 100 0)
    echo "  $line"
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_FURNACE_MB * 10)) ] \
        || fail "the tool smelt did not cost exactly $STEAM_FURNACE_MB mB: $line"
    has -8 100 0 minecraft:iron_nugget 1
    has -8 100 0 minecraft:iron_pickaxe 0
}

# ---------------------------------------------------------------------------
# The material chains (slice 6): crushed dusts and the iron dust row
# ---------------------------------------------------------------------------

# Slice 43: the machine-component assembler legs, shared by the default run and
# the SELFTEST=assembler inverted run (material mode stops at its first inversion).
machine_component_legs() {
echo "== BU43: slice 62's barrel row runs from a wooden slab member, and 6 oak planks + 2 cherry slabs make exactly 2 barrels for exactly $ASSEMBLER_BARREL_SLAB_FE FE =="
# vanilla_recipes/assembler/barrel.json (eu 8 x 200 ticks = 1,600 EU -- 16,000
# FE, half a buffer): minecraft:wooden_slabs resolves to the 13 vanilla wooden
# slabs, so the row exists once per member; cherry is the twelfth, not the
# first (oak). Every input must be consumed. It is the chain's first leg so the
# SELFTEST=assembler run inverts this slice's own assertion.
place 44 101 76 modern_industrialization:assembler
expect_slots 44 101 76 12
set_energy 44 101 76 32000
for assembler_input in "minecraft:oak_planks 6" "minecraft:cherry_slab 2"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 44 101 76 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 44 101 76)
echo "  $line"
barrel_count=$(slots 44 101 76 | jq '[.[] | select(.item == "minecraft:barrel") | .count] | add // 0')
echo "  barrel count = $barrel_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the planks and the slab to have made no barrels (selftest: must fail)"
    if [ "$barrel_count" = 2 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BARREL_SLAB_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 2 barrels from its two inputs for exactly $ASSEMBLER_BARREL_SLAB_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BARREL_SLAB_FE)) ] \
    || fail "the barrel row did not cost exactly $ASSEMBLER_BARREL_SLAB_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the barrel row did not finish: $line"
[ "$barrel_count" = 2 ] || fail "the barrel row did not make exactly 2 barrels: $line"
has 44 101 76 minecraft:oak_planks 0
has 44 101 76 minecraft:cherry_slab 0

echo "== BU42: slice 61's iron tank row runs, and 8 iron plates + 1 red stained glass make exactly 1 iron tank for exactly $ASSEMBLER_TANK_GLASS_FE FE =="
# materials/iron/assembler/tank.json (eu 8 x 200 ticks = 1,600 EU -- 16,000
# FE, half a buffer): c:glass_blocks resolves to the 18 vanilla glass blocks,
# so the row starts from a stained member, not only plain glass. Every input
# must be consumed. It is the chain's first leg so the SELFTEST=assembler run
# inverts this slice's own assertion.
place 44 101 72 modern_industrialization:assembler
expect_slots 44 101 72 12
set_energy 44 101 72 32000
for assembler_input in "modern_industrialization:iron_plate 8" "minecraft:red_stained_glass 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 44 101 72 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 44 101 72)
echo "  $line"
tank_count=$(slots 44 101 72 | jq '[.[] | select(.item == "modern_industrialization:iron_tank") | .count] | add // 0')
echo "  iron_tank count = $tank_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates and the glass to have made no iron tank (selftest: must fail)"
    if [ "$tank_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_TANK_GLASS_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 iron_tank from its two inputs for exactly $ASSEMBLER_TANK_GLASS_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_TANK_GLASS_FE)) ] \
    || fail "the iron tank row did not cost exactly $ASSEMBLER_TANK_GLASS_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the iron tank row did not finish: $line"
[ "$tank_count" = 1 ] || fail "the iron tank row did not make exactly 1 iron_tank: $line"
has 44 101 72 modern_industrialization:iron_plate 0
has 44 101 72 minecraft:red_stained_glass 0

echo "== BU41: slice 60's iridium casing pipe row runs, and 1 plasma handling iridium machine casing + 6 iridium curved plates + 2 large advanced pumps make exactly 2 iridium machine casing pipes for exactly $ASSEMBLER_IRIDIUM_PIPE_FE FE =="
# assembler_generated/electric_age/casing/iridium_machine_casing_pipe.json
# (eu 8 x 200 ticks = 1,600 EU -- 16,000 FE, half a buffer): the plasma
# handling iridium machine casing, the iridium curved plates and the large
# advanced pumps are all registered, and so is the pipe the row makes, so the
# row starts. Every input must be consumed. It is the chain's first leg so the
# SELFTEST=assembler run inverts this slice's own assertion.
place 44 101 68 modern_industrialization:assembler
expect_slots 44 101 68 12
set_energy 44 101 68 32000
for assembler_input in "modern_industrialization:plasma_handling_iridium_machine_casing 1" "modern_industrialization:iridium_curved_plate 6" "modern_industrialization:large_advanced_pump 2"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 44 101 68 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 44 101 68)
echo "  $line"
iridium_pipe_count=$(slots 44 101 68 | jq '[.[] | select(.item == "modern_industrialization:iridium_machine_casing_pipe") | .count] | add // 0')
echo "  iridium_machine_casing_pipe count = $iridium_pipe_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the casing, the plates and the pumps to have made no iridium machine casing pipe (selftest: must fail)"
    if [ "$iridium_pipe_count" = 2 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_IRIDIUM_PIPE_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 2 iridium_machine_casing_pipe from its three inputs for exactly $ASSEMBLER_IRIDIUM_PIPE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_IRIDIUM_PIPE_FE)) ] \
    || fail "the iridium casing pipe row did not cost exactly $ASSEMBLER_IRIDIUM_PIPE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the iridium casing pipe row did not finish: $line"
[ "$iridium_pipe_count" = 2 ] || fail "the iridium casing pipe row did not make exactly 2 iridium_machine_casing_pipe: $line"
has 44 101 68 modern_industrialization:plasma_handling_iridium_machine_casing 0
has 44 101 68 modern_industrialization:iridium_curved_plate 0
has 44 101 68 modern_industrialization:large_advanced_pump 0

echo "== BU40: slice 59's bronze casing pipe row runs, and 1 bronze machine casing + 6 bronze curved plates make exactly 2 bronze machine casing pipes for exactly $ASSEMBLER_CASING_PIPE_FE FE =="
# assembler_generated/steam_age/bronze/casing_pipe.json (eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer): the bronze machine casing and the
# bronze curved plates are both registered, and so is the pipe the row makes,
# so the row starts. Every input must be consumed. It is the chain's first leg
# so the SELFTEST=assembler run inverts this slice's own assertion. The position
# sits in the assembler chain's proven loaded range (z=208 read back air on a
# fresh SELFTEST world, run 50709158486: the chunk was outside the reliable
# loaded radius).
place 44 101 64 modern_industrialization:assembler
expect_slots 44 101 64 12
set_energy 44 101 64 32000
for assembler_input in "modern_industrialization:bronze_machine_casing 1" "modern_industrialization:bronze_curved_plate 6"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 44 101 64 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 44 101 64)
echo "  $line"
casing_pipe_count=$(slots 44 101 64 | jq '[.[] | select(.item == "modern_industrialization:bronze_machine_casing_pipe") | .count] | add // 0')
echo "  bronze_machine_casing_pipe count = $casing_pipe_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the casing and the plates to have made no bronze machine casing pipe (selftest: must fail)"
    if [ "$casing_pipe_count" = 2 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_CASING_PIPE_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 2 bronze_machine_casing_pipe from its two inputs for exactly $ASSEMBLER_CASING_PIPE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_CASING_PIPE_FE)) ] \
    || fail "the bronze casing pipe row did not cost exactly $ASSEMBLER_CASING_PIPE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the bronze casing pipe row did not finish: $line"
[ "$casing_pipe_count" = 2 ] || fail "the bronze casing pipe row did not make exactly 2 bronze_machine_casing_pipe: $line"
has 44 101 64 modern_industrialization:bronze_machine_casing 0
has 44 101 64 modern_industrialization:bronze_curved_plate 0

echo "== BU39: slice 58's nuclear item hatch row runs, and 8 nuclear alloy plates + 1 highly advanced item input hatch make exactly 1 nuclear item hatch for exactly $ASSEMBLER_NUCLEAR_HATCH_FE FE =="
# assembler_generated/electric_age/casing/nuclear_item_hatch.json (eu 8 x 200
# ticks = 1,600 EU -- 16,000 FE, half a buffer): the c:plates/nuclear_alloy
# tag's one member (the nuclear alloy plate) and the highly advanced item
# input hatch are both registered now, so the row starts. Every input must be
# consumed. It is the chain's first leg so the SELFTEST=assembler run
# inverts this slice's own assertion.
place 28 101 188 modern_industrialization:assembler
expect_slots 28 101 188 12
set_energy 28 101 188 32000
for assembler_input in "modern_industrialization:nuclear_alloy_plate 8" "modern_industrialization:highly_advanced_item_input_hatch 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 188 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 188)
echo "  $line"
nuclear_hatch_count=$(slots 28 101 188 | jq '[.[] | select(.item == "modern_industrialization:nuclear_item_hatch") | .count] | add // 0')
echo "  nuclear_item_hatch count = $nuclear_hatch_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates and the hatch to have made no nuclear item hatch (selftest: must fail)"
    if [ "$nuclear_hatch_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_NUCLEAR_HATCH_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 nuclear_item_hatch from its two inputs for exactly $ASSEMBLER_NUCLEAR_HATCH_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_NUCLEAR_HATCH_FE)) ] \
    || fail "the nuclear item hatch row did not cost exactly $ASSEMBLER_NUCLEAR_HATCH_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the nuclear item hatch row did not finish: $line"
[ "$nuclear_hatch_count" = 1 ] || fail "the nuclear item hatch row did not make exactly 1 nuclear_item_hatch: $line"
has 28 101 188 modern_industrialization:nuclear_alloy_plate 0
has 28 101 188 modern_industrialization:highly_advanced_item_input_hatch 0

echo "== BU38: slice 57's lock command pins the black item pipe row, and 6 bronze curved plates + 1 black dye + 2 steel gears make exactly 16 black item pipes for exactly $ASSEMBLER_DYE_PIPE_FE FE =="
# dyes/black/assembler/item_pipe_direct.json (eu 8 x 200 ticks) is the second
# startable row for these inputs: slice 56's BU37 proves the earlier plain
# item pipe row wins unlocked. `/modern_industrialization lock` is the port's
# stand-in for upstream's GUI recipe lock (the pin has no menu), so with the
# lock set only the dyed row starts: 16 black item pipes, no plain pipe, and
# every input consumed. It is the chain's first leg so the SELFTEST=assembler
# run inverts this slice's own assertion.
place 44 101 60 modern_industrialization:assembler
expect_slots 44 101 60 12
lock_recipe 44 101 60 modern_industrialization:dyes_black_assembler_item_pipe_direct
set_energy 44 101 60 32000
for assembler_input in "modern_industrialization:bronze_curved_plate 6" "minecraft:black_dye 1" "modern_industrialization:steel_gear 2"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 44 101 60 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 44 101 60)
echo "  $line"
plain_item_pipe_count=$(slots 44 101 60 | jq '[.[] | select(.item == "modern_industrialization:item_pipe") | .count] | add // 0')
black_item_pipe_count=$(slots 44 101 60 | jq '[.[] | select(.item == "modern_industrialization:black_item_pipe") | .count] | add // 0')
echo "  item_pipe count = $plain_item_pipe_count, black_item_pipe count = $black_item_pipe_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the locked row to have made no black item pipes (selftest: must fail)"
    if [ "$black_item_pipe_count" = 16 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_DYE_PIPE_FE)) ]; then
        fail "SELFTEST flipped: the locked assembler made 16 black item pipes from the dyed row for exactly $ASSEMBLER_DYE_PIPE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_DYE_PIPE_FE)) ] \
    || fail "the locked dyed row did not cost exactly $ASSEMBLER_DYE_PIPE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the locked dyed row did not finish: $line"
[ "$black_item_pipe_count" = 16 ] || fail "the locked dyed row did not make exactly 16 black item pipes: $line"
[ "$plain_item_pipe_count" = 0 ] || fail "the plain item pipe row ran although the dyed row is locked: $line"
has 44 101 60 minecraft:black_dye 0
has 44 101 60 modern_industrialization:bronze_curved_plate 0
has 44 101 60 modern_industrialization:steel_gear 0

echo "== BU37: slice 56's black item pipe row is carried, and the first-match scan runs the plain item pipe row instead: 6 bronze curved plates + 2 steel gears make 16 item pipes and the black dye is kept =="
# dyes/black/assembler/item_pipe_direct.json (eu 8 x 200 ticks) needs the
# same six bronze curved plates and two steel gears as
# assembler_generated/steam_age/item_pipe.json, which is earlier in the
# table: the plain row runs and the dye stays. Upstream starts nothing when
# two startable recipes overlap and locks the choice through its GUI recipe
# lock; this port has no menu. It is the chain's first leg so the
# SELFTEST=assembler run inverts this slice's own assertion.
place 28 101 124 modern_industrialization:assembler
expect_slots 28 101 124 12
set_energy 28 101 124 32000
for assembler_input in "modern_industrialization:bronze_curved_plate 6" "minecraft:black_dye 1" "modern_industrialization:steel_gear 2"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 124 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 124)
echo "  $line"
plain_item_pipe_count=$(slots 28 101 124 | jq '[.[] | select(.item == "modern_industrialization:item_pipe") | .count] | add // 0')
black_item_pipe_count=$(slots 28 101 124 | jq '[.[] | select(.item == "modern_industrialization:black_item_pipe") | .count] | add // 0')
echo "  item_pipe count = $plain_item_pipe_count, black_item_pipe count = $black_item_pipe_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates, dye and gears to have made 16 black item pipes instead of the plain row (selftest: must fail)"
    if [ "$plain_item_pipe_count" = 16 ] && [ "$black_item_pipe_count" = 0 ]; then
        fail "SELFTEST flipped: the assembler ran the plain item pipe row and kept the black dye, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_DYE_PIPE_FE)) ] \
    || fail "the plain item pipe row did not cost exactly $ASSEMBLER_DYE_PIPE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the plain item pipe row did not finish: $line"
[ "$plain_item_pipe_count" = 16 ] || fail "the plain item pipe row did not make exactly 16 item pipes: $line"
[ "$black_item_pipe_count" = 0 ] || fail "the black item pipe row ran although the plain row shadows it: $line"
has 28 101 124 minecraft:black_dye 1
has 28 101 124 modern_industrialization:bronze_curved_plate 0
has 28 101 124 modern_industrialization:steel_gear 0

echo "== BU36: slice 55's steel furnace row runs, and 5 steel plates + 1 furnace + 3 fire clay bricks make exactly 1 steel furnace for exactly $ASSEMBLER_STEEL_FURNACE_FE FE =="
# assembler_generated/steam_age/steel/furnace.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. Every input must be consumed. It is
# the chain's first leg so the SELFTEST=assembler run inverts this slice's
# own assertion.
place 40 101 60 modern_industrialization:assembler
expect_slots 40 101 60 12
set_energy 40 101 60 32000
for assembler_input in "modern_industrialization:steel_plate 5" "minecraft:furnace 1" "modern_industrialization:fire_clay_bricks 3"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 40 101 60 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 40 101 60)
echo "  $line"
steel_furnace_count=$(slots 40 101 60 | jq '[.[] | select(.item == "modern_industrialization:steel_furnace") | .count] | add // 0')
echo "  steel_furnace count = $steel_furnace_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates, furnace and bricks to have made no steel furnace (selftest: must fail)"
    if [ "$steel_furnace_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_STEEL_FURNACE_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 steel_furnace from its three inputs for exactly $ASSEMBLER_STEEL_FURNACE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_STEEL_FURNACE_FE)) ] \
    || fail "the steel furnace row did not cost exactly $ASSEMBLER_STEEL_FURNACE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the steel furnace row did not finish: $line"
[ "$steel_furnace_count" = 1 ] || fail "the steel furnace row did not make exactly 1 steel_furnace: $line"
has 40 101 60 modern_industrialization:steel_plate 0
has 40 101 60 minecraft:furnace 0
has 40 101 60 modern_industrialization:fire_clay_bricks 0

echo "== BU33: slice 54's steel boiler row runs, and 4 steel plates + 1 steel tank + 3 fire clay bricks + 1 furnace make exactly 1 steel boiler for exactly $ASSEMBLER_STEEL_BOILER_FE FE =="
# assembler_generated/steam_age/steel/boiler.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. Every input must be consumed. It is
# the chain's first leg so the SELFTEST=assembler run inverts this slice's
# own assertion.
place 28 101 152 modern_industrialization:assembler
expect_slots 28 101 152 12
set_energy 28 101 152 32000
for assembler_input in "modern_industrialization:steel_plate 4" "modern_industrialization:steel_tank 1" "modern_industrialization:fire_clay_bricks 3" "minecraft:furnace 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 152 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 152)
echo "  $line"
steel_boiler_count=$(slots 28 101 152 | jq '[.[] | select(.item == "modern_industrialization:steel_boiler") | .count] | add // 0')
echo "  steel_boiler count = $steel_boiler_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates, tank, bricks and furnace to have made no steel boiler (selftest: must fail)"
    if [ "$steel_boiler_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_STEEL_BOILER_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 steel_boiler from its four inputs for exactly $ASSEMBLER_STEEL_BOILER_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_STEEL_BOILER_FE)) ] \
    || fail "the steel boiler row did not cost exactly $ASSEMBLER_STEEL_BOILER_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the steel boiler row did not finish: $line"
[ "$steel_boiler_count" = 1 ] || fail "the steel boiler row did not make exactly 1 steel_boiler: $line"
has 28 101 152 modern_industrialization:steel_plate 0
has 28 101 152 modern_industrialization:steel_tank 0
has 28 101 152 modern_industrialization:fire_clay_bricks 0
has 28 101 152 minecraft:furnace 0

echo "== BU34: slice 54's high pressure advanced large steam boiler row runs, and 4 large pumps + 2 processing units + 1 high pressure large steam boiler + 2 large advanced pumps make exactly 1 high pressure advanced large steam boiler for exactly $ASSEMBLER_HP_ADVANCED_BOILER_FE FE =="
# assembler_generated/electric_age/machine/high_pressure_advanced_large_steam_boiler.json:
# eu 8 x 200 ticks = 1,600 EU -- 16,000 FE.
place 32 101 168 modern_industrialization:assembler
expect_slots 32 101 168 12
set_energy 32 101 168 32000
for assembler_input in "modern_industrialization:large_pump 4" "modern_industrialization:processing_unit 2" "modern_industrialization:high_pressure_large_steam_boiler 1" "modern_industrialization:large_advanced_pump 2"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 32 101 168 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 32 101 168)
echo "  $line"
hp_boiler_count=$(slots 32 101 168 | jq '[.[] | select(.item == "modern_industrialization:high_pressure_advanced_large_steam_boiler") | .count] | add // 0')
echo "  high_pressure_advanced_large_steam_boiler count = $hp_boiler_count"
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_HP_ADVANCED_BOILER_FE)) ] \
    || fail "the high pressure advanced large steam boiler row did not cost exactly $ASSEMBLER_HP_ADVANCED_BOILER_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the high pressure advanced large steam boiler row did not finish: $line"
[ "$hp_boiler_count" = 1 ] || fail "the row did not make exactly 1 high_pressure_advanced_large_steam_boiler: $line"
has 32 101 168 modern_industrialization:large_pump 0
has 32 101 168 modern_industrialization:processing_unit 0
has 32 101 168 modern_industrialization:high_pressure_large_steam_boiler 0
has 32 101 168 modern_industrialization:large_advanced_pump 0

echo "== BU35: slice 54's steel item input hatch row runs, and 1 hopper + 1 steel machine casing make exactly 1 steel item input hatch for exactly $ASSEMBLER_STEEL_HATCH_FE FE =="
# hatches/steel/assembler/item_input_hatch.json: eu 8 x 200 ticks = 1,600 EU
# -- 16,000 FE.
place 32 101 172 modern_industrialization:assembler
expect_slots 32 101 172 12
set_energy 32 101 172 32000
ctl container 32 101 172 minecraft:hopper 1 >/dev/null
ctl container 32 101 172 modern_industrialization:steel_machine_casing 1 >/dev/null
ctl wait 220
line=$(info 32 101 172)
echo "  $line"
steel_hatch_count=$(slots 32 101 172 | jq '[.[] | select(.item == "modern_industrialization:steel_item_input_hatch") | .count] | add // 0')
echo "  steel_item_input_hatch count = $steel_hatch_count"
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_STEEL_HATCH_FE)) ] \
    || fail "the steel item input hatch row did not cost exactly $ASSEMBLER_STEEL_HATCH_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the steel item input hatch row did not finish: $line"
[ "$steel_hatch_count" = 1 ] || fail "the row did not make exactly 1 steel_item_input_hatch: $line"
has 32 101 172 minecraft:hopper 0
has 32 101 172 modern_industrialization:steel_machine_casing 0

echo "== BU32: slice 53's bronze boiler row runs, and 4 bronze plates + 1 bronze tank + 3 fire clay bricks + 1 furnace make exactly 1 bronze boiler for exactly $ASSEMBLER_BRONZE_BOILER_FE FE =="
# assembler_generated/steam_age/bronze/boiler.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. Every input must be consumed. It is
# the chain's first leg so the SELFTEST=assembler run inverts this slice's
# own assertion. The assembler sits at z=156, inside the arena's loaded chunk
# radius: the SELFTEST run reaches this leg before any other placement, and a
# setblock at z=208 was lost there (measured on run 50596188382: read back air).
place 28 101 156 modern_industrialization:assembler
expect_slots 28 101 156 12
set_energy 28 101 156 32000
for assembler_input in "modern_industrialization:bronze_plate 4" "modern_industrialization:bronze_tank 1" "modern_industrialization:fire_clay_bricks 3" "minecraft:furnace 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 156 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 156)
echo "  $line"
bronze_boiler_count=$(slots 28 101 156 | jq '[.[] | select(.item == "modern_industrialization:bronze_boiler") | .count] | add // 0')
echo "  bronze_boiler count = $bronze_boiler_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates, tank, bricks and furnace to have made no bronze boiler (selftest: must fail)"
    if [ "$bronze_boiler_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BRONZE_BOILER_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 bronze_boiler from its four inputs for exactly $ASSEMBLER_BRONZE_BOILER_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BRONZE_BOILER_FE)) ] \
    || fail "the bronze boiler row did not cost exactly $ASSEMBLER_BRONZE_BOILER_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the bronze boiler row did not finish: $line"
[ "$bronze_boiler_count" = 1 ] || fail "the bronze boiler row did not make exactly 1 bronze_boiler: $line"
has 28 101 156 modern_industrialization:bronze_plate 0
has 28 101 156 modern_industrialization:bronze_tank 0
has 28 101 156 modern_industrialization:fire_clay_bricks 0
has 28 101 156 minecraft:furnace 0

echo "== BU20: slice 49's redstone battery row runs, and 1 battery alloy plate + 2 tin cables + 4 battery alloy curved plates + 2 redstone make exactly 1 redstone battery for exactly $ASSEMBLER_LV_BATTERY_FE FE =="
# assembler_generated/electric_age/battery/lv_battery.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. Every input must be consumed.
place 28 101 160 modern_industrialization:assembler
expect_slots 28 101 160 12
set_energy 28 101 160 32000
for assembler_input in "modern_industrialization:battery_alloy_plate 1" "modern_industrialization:tin_cable 2" "modern_industrialization:battery_alloy_curved_plate 4" "minecraft:redstone 2"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 160 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 160)
echo "  $line"
redstone_battery_count=$(slots 28 101 160 | jq '[.[] | select(.item == "modern_industrialization:redstone_battery") | .count] | add // 0')
echo "  redstone_battery count = $redstone_battery_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the battery components to have made no redstone battery (selftest: must fail)"
    if [ "$redstone_battery_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_LV_BATTERY_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 redstone_battery from its four inputs for exactly $ASSEMBLER_LV_BATTERY_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_LV_BATTERY_FE)) ] \
    || fail "the redstone battery row did not cost exactly $ASSEMBLER_LV_BATTERY_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the redstone battery row did not finish: $line"
[ "$redstone_battery_count" = 1 ] || fail "the redstone battery row did not make exactly 1 redstone_battery: $line"
has 28 101 160 modern_industrialization:battery_alloy_plate 0
has 28 101 160 modern_industrialization:tin_cable 0
has 28 101 160 modern_industrialization:battery_alloy_curved_plate 0
has 28 101 160 minecraft:redstone 0

echo "== BU21: slice 49's LV machine hull row runs, and 1 analog circuit + 3 tin cables + 2 redstone batteries + 1 steel machine casing make exactly 1 basic machine hull for exactly $ASSEMBLER_LV_HULL_FE FE =="
# assembler_generated/electric_age/hull/lv_machine_hull.json: eu 8 x 200
# ticks = 1,600 EU -- 16,000 FE, half a buffer. The redstone batteries are
# required: the first wait runs without them and must take nothing.
place 28 101 164 modern_industrialization:assembler
expect_slots 28 101 164 12
set_energy 28 101 164 32000
ctl container 28 101 164 modern_industrialization:analog_circuit 1 >/dev/null
ctl container 28 101 164 modern_industrialization:tin_cable 3 >/dev/null
ctl container 28 101 164 modern_industrialization:steel_machine_casing 1 >/dev/null
ctl wait 220
line=$(info 28 101 164)
echo "  $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the LV machine hull row started without its redstone batteries: $line"
has 28 101 164 modern_industrialization:analog_circuit 1
ctl container 28 101 164 modern_industrialization:redstone_battery 2 >/dev/null
ctl wait 220
line=$(info 28 101 164)
echo "  $line"
lv_hull_count=$(slots 28 101 164 | jq '[.[] | select(.item == "modern_industrialization:basic_machine_hull") | .count] | add // 0')
echo "  basic_machine_hull count = $lv_hull_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the components to have made no basic machine hull (selftest: must fail)"
    if [ "$lv_hull_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_LV_HULL_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 basic_machine_hull from its four inputs for exactly $ASSEMBLER_LV_HULL_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_LV_HULL_FE)) ] \
    || fail "the LV machine hull row did not cost exactly $ASSEMBLER_LV_HULL_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the LV machine hull row did not finish: $line"
[ "$lv_hull_count" = 1 ] || fail "the LV machine hull row did not make exactly 1 basic_machine_hull: $line"
has 28 101 164 modern_industrialization:analog_circuit 0
has 28 101 164 modern_industrialization:tin_cable 0
has 28 101 164 modern_industrialization:redstone_battery 0
has 28 101 164 modern_industrialization:steel_machine_casing 0

echo "== BU22: slice 49's superconductor coil row runs, and 8 superconductor cables make exactly 1 superconductor coil for exactly $ASSEMBLER_SUPERCONDUCTOR_COIL_FE FE =="
# materials/superconductor/assembler/coil.json: eu 8 x 200 ticks = 1,600 EU --
# 16,000 FE. The cable must be consumed.
place 28 101 168 modern_industrialization:assembler
expect_slots 28 101 168 12
set_energy 28 101 168 32000
ctl container 28 101 168 modern_industrialization:superconductor_cable 8 >/dev/null
ctl wait 220
line=$(info 28 101 168)
echo "  $line"
superconductor_coil_count=$(slots 28 101 168 | jq '[.[] | select(.item == "modern_industrialization:superconductor_coil") | .count] | add // 0')
echo "  superconductor_coil count = $superconductor_coil_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the cables to have made no superconductor coil (selftest: must fail)"
    if [ "$superconductor_coil_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_SUPERCONDUCTOR_COIL_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 superconductor_coil from 8 cables for exactly $ASSEMBLER_SUPERCONDUCTOR_COIL_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_SUPERCONDUCTOR_COIL_FE)) ] \
    || fail "the superconductor coil row did not cost exactly $ASSEMBLER_SUPERCONDUCTOR_COIL_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the superconductor coil row did not finish: $line"
[ "$superconductor_coil_count" = 1 ] || fail "the superconductor coil row did not make exactly 1 superconductor_coil: $line"
has 28 101 168 modern_industrialization:superconductor_cable 0

echo "== BU23: slice 50's capacitor row runs, and 2 gold plates + 2 copper wires + 1 rubber sheet make exactly 4 capacitors for exactly $ASSEMBLER_CAPACITOR_FE FE =="
# electric_age/component/assembler/capacitor.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. Every input must be consumed.
place 28 101 172 modern_industrialization:assembler
expect_slots 28 101 172 12
set_energy 28 101 172 32000
for assembler_input in "modern_industrialization:gold_plate 2" "modern_industrialization:copper_wire 2" "modern_industrialization:rubber_sheet 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 172 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 172)
echo "  $line"
capacitor_count=$(slots 28 101 172 | jq '[.[] | select(.item == "modern_industrialization:capacitor") | .count] | add // 0')
echo "  capacitor count = $capacitor_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the capacitor components to have made no capacitor (selftest: must fail)"
    if [ "$capacitor_count" = 4 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_CAPACITOR_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 4 capacitors from gold plates, copper wires and a rubber sheet for exactly $ASSEMBLER_CAPACITOR_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_CAPACITOR_FE)) ] \
    || fail "the capacitor row did not cost exactly $ASSEMBLER_CAPACITOR_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the capacitor row did not finish: $line"
[ "$capacitor_count" = 4 ] || fail "the capacitor row did not make exactly 4 capacitors: $line"
has 28 101 172 modern_industrialization:gold_plate 0
has 28 101 172 modern_industrialization:copper_wire 0
has 28 101 172 modern_industrialization:rubber_sheet 0

echo "== BU24: slice 50's not gate row runs, and 1 resistor + 1 op amp + 1 aluminum wire make exactly 1 not gate for exactly $ASSEMBLER_NOT_GATE_FE FE =="
# assembler_generated/electric_age/component/craft/not_gate.json: eu 8 x
# 200 ticks = 1,600 EU -- 16,000 FE. Every input must be consumed.
place 28 101 176 modern_industrialization:assembler
expect_slots 28 101 176 12
set_energy 28 101 176 32000
for assembler_input in "modern_industrialization:resistor 1" "modern_industrialization:op_amp 1" "modern_industrialization:aluminum_wire 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 176 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 176)
echo "  $line"
not_gate_count=$(slots 28 101 176 | jq '[.[] | select(.item == "modern_industrialization:not_gate") | .count] | add // 0')
echo "  not_gate count = $not_gate_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the components to have made no not gate (selftest: must fail)"
    if [ "$not_gate_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_NOT_GATE_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 not_gate from a resistor, an op amp and an aluminum wire for exactly $ASSEMBLER_NOT_GATE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_NOT_GATE_FE)) ] \
    || fail "the not gate row did not cost exactly $ASSEMBLER_NOT_GATE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the not gate row did not finish: $line"
[ "$not_gate_count" = 1 ] || fail "the not gate row did not make exactly 1 not gate: $line"
has 28 101 176 modern_industrialization:resistor 0
has 28 101 176 modern_industrialization:op_amp 0
has 28 101 176 modern_industrialization:aluminum_wire 0

echo "== BU25: slice 50's cupronickel cable row runs, and 3 cupronickel wires + 30 mB synthetic rubber make exactly 3 cupronickel cables for exactly $ASSEMBLER_CUPRONICKEL_CABLE_FE FE =="
# materials/cupronickel/assembler/cable_synthetic_rubber.json: eu 2 x 100
# ticks = 200 EU -- 2,000 FE at the LV 8 EU/t base rate (25 ticks). The
# rubber is required: the first wait runs without it and must take nothing.
place 28 101 180 modern_industrialization:assembler
expect_slots 28 101 180 12
set_energy 28 101 180 32000
ctl container 28 101 180 modern_industrialization:cupronickel_wire 3 >/dev/null
ctl wait 40
line=$(info 28 101 180)
echo "  $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the cupronickel cable row started without its rubber: $line"
has 28 101 180 modern_industrialization:cupronickel_wire 3
set_fluid 28 101 180 30 0 modern_industrialization:synthetic_rubber
ctl wait 60
line=$(info 28 101 180)
echo "  $line"
cupronickel_cable_count=$(slots 28 101 180 | jq '[.[] | select(.item == "modern_industrialization:cupronickel_cable") | .count] | add // 0')
echo "  cupronickel_cable count = $cupronickel_cable_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the wires to have made no cupronickel cable (selftest: must fail)"
    if [ "$cupronickel_cable_count" = 3 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_CUPRONICKEL_CABLE_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 3 cupronickel_cable from 3 wires and 30 mB of rubber for exactly $ASSEMBLER_CUPRONICKEL_CABLE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_CUPRONICKEL_CABLE_FE)) ] \
    || fail "the cupronickel cable row did not cost exactly $ASSEMBLER_CUPRONICKEL_CABLE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the cupronickel cable row did not finish: $line"
[ "$cupronickel_cable_count" = 3 ] || fail "the cupronickel cable row did not make exactly 3 cupronickel cables: $line"
has 28 101 180 modern_industrialization:cupronickel_wire 0
[ -z "$(tank_of modern_industrialization:synthetic_rubber "$line")" ] \
    || fail "the synthetic rubber input was not consumed: $line"

echo "== BU26: slice 51's advanced machine casing row runs, and 8 aluminum plates + 1 basic machine hull make exactly 1 advanced machine casing for exactly $ASSEMBLER_ADVANCED_CASING_FE FE =="
# assembler_generated/electric_age/casing/advanced_machine_casing.json: eu 8
# x 200 ticks = 1,600 EU -- 16,000 FE, half a buffer. Every input must be
# consumed.
place 28 101 184 modern_industrialization:assembler
expect_slots 28 101 184 12
set_energy 28 101 184 32000
ctl container 28 101 184 modern_industrialization:aluminum_plate 8 >/dev/null
ctl container 28 101 184 modern_industrialization:basic_machine_hull 1 >/dev/null
ctl wait 220
line=$(info 28 101 184)
echo "  $line"
advanced_casing_count=$(slots 28 101 184 | jq '[.[] | select(.item == "modern_industrialization:advanced_machine_casing") | .count] | add // 0')
echo "  advanced_machine_casing count = $advanced_casing_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates and hull to have made no advanced machine casing (selftest: must fail)"
    if [ "$advanced_casing_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ADVANCED_CASING_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 advanced_machine_casing from 8 plates and a hull for exactly $ASSEMBLER_ADVANCED_CASING_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ADVANCED_CASING_FE)) ] \
    || fail "the advanced machine casing row did not cost exactly $ASSEMBLER_ADVANCED_CASING_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the advanced machine casing row did not finish: $line"
[ "$advanced_casing_count" = 1 ] || fail "the advanced machine casing row did not make exactly 1 advanced_machine_casing: $line"
has 28 101 184 modern_industrialization:aluminum_plate 0
has 28 101 184 modern_industrialization:basic_machine_hull 0

echo "== BU27: slice 51's basic upgrade row runs, and 2 conveyors + 4 motors + 2 robot arms + 1 analog circuit board make exactly 4 basic upgrades for exactly $ASSEMBLER_BASIC_UPGRADE_FE FE =="
# electric_age/upgrades/basic.json: eu 8 x 200 ticks = 1,600 EU -- 16,000 FE.
place 28 101 188 modern_industrialization:assembler
expect_slots 28 101 188 12
set_energy 28 101 188 32000
ctl container 28 101 188 modern_industrialization:conveyor 2 >/dev/null
ctl container 28 101 188 modern_industrialization:motor 4 >/dev/null
ctl container 28 101 188 modern_industrialization:robot_arm 2 >/dev/null
ctl container 28 101 188 modern_industrialization:analog_circuit_board 1 >/dev/null
ctl wait 220
line=$(info 28 101 188)
echo "  $line"
basic_upgrade_count=$(slots 28 101 188 | jq '[.[] | select(.item == "modern_industrialization:basic_upgrade") | .count] | add // 0')
echo "  basic_upgrade count = $basic_upgrade_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the components to have made no basic upgrade (selftest: must fail)"
    if [ "$basic_upgrade_count" = 4 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BASIC_UPGRADE_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 4 basic_upgrade from its four inputs for exactly $ASSEMBLER_BASIC_UPGRADE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BASIC_UPGRADE_FE)) ] \
    || fail "the basic upgrade row did not cost exactly $ASSEMBLER_BASIC_UPGRADE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the basic upgrade row did not finish: $line"
[ "$basic_upgrade_count" = 4 ] || fail "the basic upgrade row did not make exactly 4 basic_upgrade: $line"
for basic_upgrade_input in modern_industrialization:conveyor modern_industrialization:motor modern_industrialization:robot_arm modern_industrialization:analog_circuit_board; do
    has 28 101 188 "$basic_upgrade_input" 0
done

echo "== BU28: slice 51's copper cable row runs, and 3 copper wires + 30 mB synthetic rubber make exactly 3 copper cables for exactly $ASSEMBLER_COPPER_CABLE_FE FE =="
# materials/copper/assembler/cable_synthetic_rubber.json: eu 2 x 100 ticks
# = 200 EU -- 2,000 FE at the LV 8 EU/t base rate (25 ticks). The rubber is
# required: the first wait runs without it and must take nothing.
place 28 101 192 modern_industrialization:assembler
expect_slots 28 101 192 12
set_energy 28 101 192 32000
ctl container 28 101 192 modern_industrialization:copper_wire 3 >/dev/null
ctl wait 40
line=$(info 28 101 192)
echo "  $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the copper cable row started without its rubber: $line"
has 28 101 192 modern_industrialization:copper_wire 3
set_fluid 28 101 192 30 0 modern_industrialization:synthetic_rubber
ctl wait 60
line=$(info 28 101 192)
echo "  $line"
copper_cable_count=$(slots 28 101 192 | jq '[.[] | select(.item == "modern_industrialization:copper_cable") | .count] | add // 0')
echo "  copper_cable count = $copper_cable_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the wires to have made no copper cable (selftest: must fail)"
    if [ "$copper_cable_count" = 3 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_COPPER_CABLE_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 3 copper_cable from 3 wires and 30 mB of rubber for exactly $ASSEMBLER_COPPER_CABLE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_COPPER_CABLE_FE)) ] \
    || fail "the copper cable row did not cost exactly $ASSEMBLER_COPPER_CABLE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the copper cable row did not finish: $line"
[ "$copper_cable_count" = 3 ] || fail "the copper cable row did not make exactly 3 copper cables: $line"
has 28 101 192 modern_industrialization:copper_wire 0
[ -z "$(tank_of modern_industrialization:synthetic_rubber "$line")" ] \
    || fail "the synthetic rubber input was not consumed: $line"

echo "== BU29: slice 52's frostproof machine casing row runs, and 8 aluminum plates + 1 aluminum gear make exactly 1 frostproof machine casing for exactly $ASSEMBLER_FROSTPROOF_CASING_FE FE =="
# assembler_generated/electric_age/casing/frostproof_machine_casing.json: eu 8
# x 200 ticks = 1,600 EU -- 16,000 FE, half a buffer. Every input must be
# consumed.
place 28 101 196 modern_industrialization:assembler
expect_slots 28 101 196 12
set_energy 28 101 196 32000
ctl container 28 101 196 modern_industrialization:aluminum_plate 8 >/dev/null
ctl container 28 101 196 modern_industrialization:aluminum_gear 1 >/dev/null
ctl wait 220
line=$(info 28 101 196)
echo "  $line"
frostproof_casing_count=$(slots 28 101 196 | jq '[.[] | select(.item == "modern_industrialization:frostproof_machine_casing") | .count] | add // 0')
echo "  frostproof_machine_casing count = $frostproof_casing_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates and gear to have made no frostproof machine casing (selftest: must fail)"
    if [ "$frostproof_casing_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_FROSTPROOF_CASING_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 frostproof_machine_casing from 8 plates and a gear for exactly $ASSEMBLER_FROSTPROOF_CASING_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_FROSTPROOF_CASING_FE)) ] \
    || fail "the frostproof machine casing row did not cost exactly $ASSEMBLER_FROSTPROOF_CASING_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the frostproof machine casing row did not finish: $line"
[ "$frostproof_casing_count" = 1 ] || fail "the frostproof machine casing row did not make exactly 1 frostproof_machine_casing: $line"
has 28 101 196 modern_industrialization:aluminum_plate 0
has 28 101 196 modern_industrialization:aluminum_gear 0

echo "== BU30: slice 52's forge hammer row runs, and 3 steel plates + 4 steel ingots make exactly 2 forge hammers for exactly $ASSEMBLER_FORGE_HAMMER_FE FE =="
# assembler_generated/vanilla_recipes/steel_forge_hammer.json: eu 8 x 200
# ticks = 1,600 EU -- 16,000 FE. Every input must be consumed.
place 28 101 200 modern_industrialization:assembler
expect_slots 28 101 200 12
set_energy 28 101 200 32000
ctl container 28 101 200 modern_industrialization:steel_plate 3 >/dev/null
ctl container 28 101 200 modern_industrialization:steel_ingot 4 >/dev/null
ctl wait 220
line=$(info 28 101 200)
echo "  $line"
forge_hammer_count=$(slots 28 101 200 | jq '[.[] | select(.item == "modern_industrialization:forge_hammer") | .count] | add // 0')
echo "  forge_hammer count = $forge_hammer_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates and ingots to have made no forge hammer (selftest: must fail)"
    if [ "$forge_hammer_count" = 2 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_FORGE_HAMMER_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 2 forge_hammer from 3 plates and 4 ingots for exactly $ASSEMBLER_FORGE_HAMMER_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_FORGE_HAMMER_FE)) ] \
    || fail "the forge hammer row did not cost exactly $ASSEMBLER_FORGE_HAMMER_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the forge hammer row did not finish: $line"
[ "$forge_hammer_count" = 2 ] || fail "the forge hammer row did not make exactly 2 forge hammers: $line"
has 28 101 200 modern_industrialization:steel_plate 0
has 28 101 200 modern_industrialization:steel_ingot 0

echo "== BU31: slice 52's advanced item input hatch row runs, and 1 hopper + 1 advanced machine hull make exactly 1 advanced item input hatch for exactly $ASSEMBLER_ADVANCED_ITEM_HATCH_FE FE =="
# hatches/advanced/assembler/item_input_hatch.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. The hull is required: the first wait
# runs with the hopper alone and must take nothing.
place 28 101 204 modern_industrialization:assembler
expect_slots 28 101 204 12
set_energy 28 101 204 32000
ctl container 28 101 204 minecraft:hopper 1 >/dev/null
ctl wait 220
line=$(info 28 101 204)
echo "  $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the advanced item input hatch row started without its hull: $line"
has 28 101 204 minecraft:hopper 1
ctl container 28 101 204 modern_industrialization:advanced_machine_hull 1 >/dev/null
ctl wait 220
line=$(info 28 101 204)
echo "  $line"
advanced_item_hatch_count=$(slots 28 101 204 | jq '[.[] | select(.item == "modern_industrialization:advanced_item_input_hatch") | .count] | add // 0')
echo "  advanced_item_input_hatch count = $advanced_item_hatch_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the hopper and hull to have made no advanced item input hatch (selftest: must fail)"
    if [ "$advanced_item_hatch_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ADVANCED_ITEM_HATCH_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 advanced_item_input_hatch from a hopper and a hull for exactly $ASSEMBLER_ADVANCED_ITEM_HATCH_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ADVANCED_ITEM_HATCH_FE)) ] \
    || fail "the advanced item input hatch row did not cost exactly $ASSEMBLER_ADVANCED_ITEM_HATCH_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the advanced item input hatch row did not finish: $line"
[ "$advanced_item_hatch_count" = 1 ] || fail "the advanced item input hatch row did not make exactly 1 advanced_item_input_hatch: $line"
has 28 101 204 minecraft:hopper 0
has 28 101 204 modern_industrialization:advanced_machine_hull 0

echo "== BU14: slice 47's bronze fluid input hatch row runs, and 1 bronze tank + 1 bronze machine casing make exactly 1 bronze fluid input hatch for exactly $ASSEMBLER_BRONZE_FLUID_HATCH_FE FE =="
# hatches/bronze/assembler/fluid_input_hatch.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. The tank is required: the first
# wait runs without it and must take nothing.
place 28 101 136 modern_industrialization:assembler
expect_slots 28 101 136 12
set_energy 28 101 136 32000
ctl container 28 101 136 modern_industrialization:bronze_machine_casing 1 >/dev/null
ctl wait 220
line=$(info 28 101 136)
echo "  $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the bronze fluid hatch row started without its bronze tank: $line"
ctl container 28 101 136 modern_industrialization:bronze_tank 1 >/dev/null
ctl wait 220
line=$(info 28 101 136)
echo "  $line"
bronze_fluid_hatch_count=$(slots 28 101 136 | jq '[.[] | select(.item == "modern_industrialization:bronze_fluid_input_hatch") | .count] | add // 0')
echo "  bronze_fluid_input_hatch count = $bronze_fluid_hatch_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the tank and casing to have made no bronze fluid input hatch (selftest: must fail)"
    if [ "$bronze_fluid_hatch_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BRONZE_FLUID_HATCH_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 bronze_fluid_input_hatch from a tank and a casing for exactly $ASSEMBLER_BRONZE_FLUID_HATCH_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BRONZE_FLUID_HATCH_FE)) ] \
    || fail "the bronze fluid hatch row did not cost exactly $ASSEMBLER_BRONZE_FLUID_HATCH_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the bronze fluid hatch row did not finish: $line"
[ "$bronze_fluid_hatch_count" = 1 ] || fail "the bronze fluid hatch row did not make exactly 1 bronze_fluid_input_hatch: $line"
has 28 101 136 modern_industrialization:bronze_tank 0
has 28 101 136 modern_industrialization:bronze_machine_casing 0

echo "== BU15: slice 47's large advanced motor row runs, and 1 processing unit + 2 titanium rods + 6 advanced motors make exactly 1 large advanced motor for exactly $ASSEMBLER_LARGE_ADVANCED_MOTOR_FE FE =="
# assembler_generated/electric_age/component/craft/large_advanced_motor.json:
# eu 8 x 200 ticks = 1,600 EU -- 16,000 FE. Every input must be consumed.
place 28 101 140 modern_industrialization:assembler
expect_slots 28 101 140 12
set_energy 28 101 140 32000
for assembler_input in "modern_industrialization:processing_unit 1" "modern_industrialization:titanium_rod 2" "modern_industrialization:advanced_motor 6"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 140 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 140)
echo "  $line"
large_advanced_motor_count=$(slots 28 101 140 | jq '[.[] | select(.item == "modern_industrialization:large_advanced_motor") | .count] | add // 0')
echo "  large_advanced_motor count = $large_advanced_motor_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the components to have made no large advanced motor (selftest: must fail)"
    if [ "$large_advanced_motor_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_LARGE_ADVANCED_MOTOR_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 large_advanced_motor from its three inputs for exactly $ASSEMBLER_LARGE_ADVANCED_MOTOR_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_LARGE_ADVANCED_MOTOR_FE)) ] \
    || fail "the large advanced motor row did not cost exactly $ASSEMBLER_LARGE_ADVANCED_MOTOR_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the large advanced motor row did not finish: $line"
[ "$large_advanced_motor_count" = 1 ] || fail "the large advanced motor row did not make exactly 1 large_advanced_motor: $line"
has 28 101 140 modern_industrialization:processing_unit 0
has 28 101 140 modern_industrialization:titanium_rod 0
has 28 101 140 modern_industrialization:advanced_motor 0

echo "== BU16: slice 47's transistor row runs, and 3 silicon plates + 1 electrum fine wire + 3 steel plates make exactly 2 transistors for exactly $ASSEMBLER_TRANSISTOR_FE FE =="
# assembler_generated/electric_age/component/craft/transistor.json:
# eu 8 x 200 ticks = 1,600 EU -- 16,000 FE. Every input must be consumed.
place 28 101 144 modern_industrialization:assembler
expect_slots 28 101 144 12
set_energy 28 101 144 32000
for assembler_input in "modern_industrialization:silicon_plate 3" "modern_industrialization:electrum_fine_wire 1" "modern_industrialization:steel_plate 3"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 144 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 144)
echo "  $line"
transistor_count=$(slots 28 101 144 | jq '[.[] | select(.item == "modern_industrialization:transistor") | .count] | add // 0')
echo "  transistor count = $transistor_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the components to have made no transistor (selftest: must fail)"
    if [ "$transistor_count" = 2 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_TRANSISTOR_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 2 transistor from its three inputs for exactly $ASSEMBLER_TRANSISTOR_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_TRANSISTOR_FE)) ] \
    || fail "the transistor row did not cost exactly $ASSEMBLER_TRANSISTOR_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the transistor row did not finish: $line"
[ "$transistor_count" = 2 ] || fail "the transistor row did not make exactly 2 transistor: $line"
has 28 101 144 modern_industrialization:silicon_plate 0
has 28 101 144 modern_industrialization:electrum_fine_wire 0
has 28 101 144 modern_industrialization:steel_plate 0

echo "== BU17: slice 48's inductor row runs, and 8 copper wires + 1 steel rod make exactly 4 inductors for exactly $ASSEMBLER_INDUCTOR_FE FE =="
# electric_age/component/assembler/inductor.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. Every input must be consumed.
place 28 101 148 modern_industrialization:assembler
expect_slots 28 101 148 12
set_energy 28 101 148 32000
for assembler_input in "modern_industrialization:copper_wire 8" "modern_industrialization:steel_rod 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 148 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 148)
echo "  $line"
inductor_count=$(slots 28 101 148 | jq '[.[] | select(.item == "modern_industrialization:inductor") | .count] | add // 0')
echo "  inductor count = $inductor_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the components to have made no inductor (selftest: must fail)"
    if [ "$inductor_count" = 4 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_INDUCTOR_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 4 inductor from 8 copper wires and a steel rod for exactly $ASSEMBLER_INDUCTOR_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_INDUCTOR_FE)) ] \
    || fail "the inductor row did not cost exactly $ASSEMBLER_INDUCTOR_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the inductor row did not finish: $line"
[ "$inductor_count" = 4 ] || fail "the inductor row did not make exactly 4 inductor: $line"
has 28 101 148 modern_industrialization:copper_wire 0
has 28 101 148 modern_industrialization:steel_rod 0

echo "== BU18: slice 48's op amp row runs, and 4 resistors + 4 transistors + 1 diode make exactly 1 op amp for exactly $ASSEMBLER_OP_AMP_FE FE =="
# assembler_generated/electric_age/component/craft/op_amp.json: eu 8 x 200
# ticks = 1,600 EU -- 16,000 FE. Every input must be consumed.
place 28 101 152 modern_industrialization:assembler
expect_slots 28 101 152 12
set_energy 28 101 152 32000
for assembler_input in "modern_industrialization:resistor 4" "modern_industrialization:transistor 4" "modern_industrialization:diode 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 152 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 152)
echo "  $line"
op_amp_count=$(slots 28 101 152 | jq '[.[] | select(.item == "modern_industrialization:op_amp") | .count] | add // 0')
echo "  op_amp count = $op_amp_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the components to have made no op amp (selftest: must fail)"
    if [ "$op_amp_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_OP_AMP_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 op_amp from its three inputs for exactly $ASSEMBLER_OP_AMP_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_OP_AMP_FE)) ] \
    || fail "the op amp row did not cost exactly $ASSEMBLER_OP_AMP_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the op amp row did not finish: $line"
[ "$op_amp_count" = 1 ] || fail "the op amp row did not make exactly 1 op_amp: $line"
has 28 101 152 modern_industrialization:resistor 0
has 28 101 152 modern_industrialization:transistor 0
has 28 101 152 modern_industrialization:diode 0

echo "== BU19: slice 48's piston row runs, and 1 motor + 2 steel rods + 2 tin cables + 3 steel plates + 1 steel gear make exactly 1 piston for exactly $ASSEMBLER_PISTON_FE FE =="
# assembler_generated/electric_age/component/craft/piston.json: eu 8 x 200
# ticks = 1,600 EU -- 16,000 FE. Every input must be consumed.
place 28 101 156 modern_industrialization:assembler
expect_slots 28 101 156 12
set_energy 28 101 156 32000
for assembler_input in "modern_industrialization:motor 1" "modern_industrialization:steel_rod 2" "modern_industrialization:tin_cable 2" "modern_industrialization:steel_plate 3" "modern_industrialization:steel_gear 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 156 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 156)
echo "  $line"
piston_count=$(slots 28 101 156 | jq '[.[] | select(.item == "modern_industrialization:piston") | .count] | add // 0')
echo "  piston count = $piston_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the components to have made no piston (selftest: must fail)"
    if [ "$piston_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_PISTON_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 piston from its five inputs for exactly $ASSEMBLER_PISTON_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_PISTON_FE)) ] \
    || fail "the piston row did not cost exactly $ASSEMBLER_PISTON_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the piston row did not finish: $line"
[ "$piston_count" = 1 ] || fail "the piston row did not make exactly 1 piston: $line"
has 28 101 156 modern_industrialization:motor 0
has 28 101 156 modern_industrialization:steel_rod 0
has 28 101 156 modern_industrialization:tin_cable 0
has 28 101 156 modern_industrialization:steel_plate 0
has 28 101 156 modern_industrialization:steel_gear 0

echo "== BU12: slice 46's bronze furnace row runs, and 5 bronze plates + 1 furnace + 3 fire clay bricks make exactly 1 bronze furnace for exactly $ASSEMBLER_BRONZE_FURNACE_FE FE =="
# assembler_generated/steam_age/bronze/furnace.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. The fire clay bricks are required:
# the first wait runs without them and must take nothing.
place 28 101 128 modern_industrialization:assembler
expect_slots 28 101 128 12
set_energy 28 101 128 32000
ctl container 28 101 128 modern_industrialization:bronze_plate 5 >/dev/null
ctl container 28 101 128 minecraft:furnace 1 >/dev/null
ctl wait 220
line=$(info 28 101 128)
echo "  $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the bronze furnace row started without its fire clay bricks: $line"
has 28 101 128 modern_industrialization:bronze_plate 5
ctl container 28 101 128 modern_industrialization:fire_clay_bricks 3 >/dev/null
ctl wait 220
line=$(info 28 101 128)
echo "  $line"
bronze_furnace_count=$(slots 28 101 128 | jq '[.[] | select(.item == "modern_industrialization:bronze_furnace") | .count] | add // 0')
echo "  bronze_furnace count = $bronze_furnace_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates, furnace and fire clay bricks to have made no bronze furnace (selftest: must fail)"
    if [ "$bronze_furnace_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BRONZE_FURNACE_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 bronze_furnace from five plates, a furnace and three fire clay bricks for exactly $ASSEMBLER_BRONZE_FURNACE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BRONZE_FURNACE_FE)) ] \
    || fail "the bronze furnace row did not cost exactly $ASSEMBLER_BRONZE_FURNACE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the bronze furnace row did not finish: $line"
[ "$bronze_furnace_count" = 1 ] || fail "the bronze furnace row did not make exactly 1 bronze_furnace: $line"
has 28 101 128 modern_industrialization:bronze_plate 0
has 28 101 128 minecraft:furnace 0
has 28 101 128 modern_industrialization:fire_clay_bricks 0

echo "== BU13: slice 46's assembler row runs, and 4 robot arms + 2 analog circuits + 2 conveyors + 1 basic machine hull make exactly 1 assembler for exactly $ASSEMBLER_ASSEMBLER_FE FE =="
# assembler_generated/electric_age/machine/assembler.json: eu 8 x 200 ticks
# = 1,600 EU -- 16,000 FE. Every input must be consumed.
place 28 101 132 modern_industrialization:assembler
expect_slots 28 101 132 12
set_energy 28 101 132 32000
for assembler_input in "modern_industrialization:robot_arm 4" "modern_industrialization:analog_circuit 2" "modern_industrialization:conveyor 2" "modern_industrialization:basic_machine_hull 1"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 101 132 $assembler_input >/dev/null
done
ctl wait 220
line=$(info 28 101 132)
echo "  $line"
assembler_count=$(slots 28 101 132 | jq '[.[] | select(.item == "modern_industrialization:assembler") | .count] | add // 0')
echo "  assembler count = $assembler_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the four components to have made no assembler (selftest: must fail)"
    if [ "$assembler_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ASSEMBLER_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 assembler from a robot arm set for exactly $ASSEMBLER_ASSEMBLER_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ASSEMBLER_FE)) ] \
    || fail "the assembler row did not cost exactly $ASSEMBLER_ASSEMBLER_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the assembler row did not finish: $line"
[ "$assembler_count" = 1 ] || fail "the assembler row did not make exactly 1 assembler: $line"
has 28 101 132 modern_industrialization:robot_arm 0
has 28 101 132 modern_industrialization:analog_circuit 0
has 28 101 132 modern_industrialization:conveyor 0
has 28 101 132 modern_industrialization:basic_machine_hull 0

echo "== BU9: slice 45's superconductor energy input hatch row runs, and 1 quantum machine hull + 1 superconductor cable make exactly 1 superconductor_energy_input_hatch for exactly $ASSEMBLER_SUPERCONDUCTOR_HATCH_FE FE =="
# hatches/quantum/assembler/energy_input_hatch.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. The cable is required: the first
# wait runs with the hull alone and must take nothing.
place 28 100 112 modern_industrialization:assembler
expect_slots 28 100 112 12
set_energy 28 100 112 32000
ctl container 28 100 112 modern_industrialization:quantum_machine_hull 1 >/dev/null
ctl wait 220
line=$(info 28 100 112)
echo "  $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the superconductor hatch row started without its superconductor cable: $line"
has 28 100 112 modern_industrialization:quantum_machine_hull 1
ctl container 28 100 112 modern_industrialization:superconductor_cable 1 >/dev/null
ctl wait 220
line=$(info 28 100 112)
echo "  $line"
superconductor_hatch_count=$(slots 28 100 112 | jq '[.[] | select(.item == "modern_industrialization:superconductor_energy_input_hatch") | .count] | add // 0')
echo "  superconductor_energy_input_hatch count = $superconductor_hatch_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the quantum hull and superconductor cable to have made no superconductor energy input hatch (selftest: must fail)"
    if [ "$superconductor_hatch_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_SUPERCONDUCTOR_HATCH_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 superconductor_energy_input_hatch from a quantum hull and a superconductor cable for exactly $ASSEMBLER_SUPERCONDUCTOR_HATCH_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_SUPERCONDUCTOR_HATCH_FE)) ] \
    || fail "the superconductor hatch row did not cost exactly $ASSEMBLER_SUPERCONDUCTOR_HATCH_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the superconductor hatch row did not finish: $line"
[ "$superconductor_hatch_count" = 1 ] || fail "the superconductor hatch row did not make exactly 1 superconductor_energy_input_hatch: $line"
has 28 100 112 modern_industrialization:quantum_machine_hull 0
has 28 100 112 modern_industrialization:superconductor_cable 0

echo "== BU10: slice 45's advanced motor row runs, and 1 magnetic stainless steel rod + 2 stainless steel rods + 2 aluminum cables + 4 annealed copper wires make exactly 1 advanced_motor for exactly $ASSEMBLER_ADVANCED_MOTOR_FE FE =="
# assembler_generated/electric_age/component/craft/advanced_motor.json:
# eu 8 x 200 ticks = 1,600 EU -- 16,000 FE. The advanced motor is this
# slice's newly registered machine component; every input must be consumed.
place 28 100 116 modern_industrialization:assembler
expect_slots 28 100 116 12
set_energy 28 100 116 32000
for advanced_motor_input in "modern_industrialization:stainless_steel_rod_magnetic 1" "modern_industrialization:stainless_steel_rod 2" "modern_industrialization:aluminum_cable 2" "modern_industrialization:annealed_copper_wire 4"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 100 116 $advanced_motor_input >/dev/null
done
ctl wait 220
line=$(info 28 100 116)
echo "  $line"
advanced_motor_count=$(slots 28 100 116 | jq '[.[] | select(.item == "modern_industrialization:advanced_motor") | .count] | add // 0')
echo "  advanced_motor count = $advanced_motor_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the advanced motor row to have made no advanced motor (selftest: must fail)"
    if [ "$advanced_motor_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ADVANCED_MOTOR_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 advanced_motor from its four inputs for exactly $ASSEMBLER_ADVANCED_MOTOR_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ADVANCED_MOTOR_FE)) ] \
    || fail "the advanced motor row did not cost exactly $ASSEMBLER_ADVANCED_MOTOR_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the advanced motor row did not finish: $line"
[ "$advanced_motor_count" = 1 ] || fail "the advanced motor row did not make exactly 1 advanced_motor: $line"
for advanced_motor_input in modern_industrialization:stainless_steel_rod_magnetic modern_industrialization:stainless_steel_rod modern_industrialization:aluminum_cable modern_industrialization:annealed_copper_wire; do
    has 28 100 116 "$advanced_motor_input" 0
done

echo "== BU11: slice 45's item pipe row runs, and 6 bronze curved plates + 2 steel gears make exactly 16 item_pipe for exactly $ASSEMBLER_ITEM_PIPE_FE FE =="
# assembler_generated/steam_age/item_pipe.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE. The steel gear is the jar's c:gears/steel tag,
# expanded to this port's registered member.
place 28 100 120 modern_industrialization:assembler
expect_slots 28 100 120 12
set_energy 28 100 120 32000
ctl container 28 100 120 modern_industrialization:bronze_curved_plate 6 >/dev/null
ctl container 28 100 120 modern_industrialization:steel_gear 2 >/dev/null
ctl wait 220
line=$(info 28 100 120)
echo "  $line"
item_pipe_count=$(slots 28 100 120 | jq '[.[] | select(.item == "modern_industrialization:item_pipe") | .count] | add // 0')
echo "  item_pipe count = $item_pipe_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the curved plates and gears to have made no item pipe (selftest: must fail)"
    if [ "$item_pipe_count" = 16 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ITEM_PIPE_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 16 item_pipe from 6 curved plates and 2 gears for exactly $ASSEMBLER_ITEM_PIPE_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_ITEM_PIPE_FE)) ] \
    || fail "the item pipe row did not cost exactly $ASSEMBLER_ITEM_PIPE_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the item pipe row did not finish: $line"
[ "$item_pipe_count" = 16 ] || fail "the item pipe row did not make exactly 16 item_pipe: $line"
has 28 100 120 modern_industrialization:bronze_curved_plate 0
has 28 100 120 modern_industrialization:steel_gear 0

echo "== BU7: slice 44's EV energy input hatch row runs, and 1 highly advanced machine hull + 1 annealed copper cable make exactly 1 ev_energy_input_hatch for exactly $ASSEMBLER_EV_HATCH_FE FE =="
# hatches/highly_advanced/assembler/energy_input_hatch.json: eu 8 x 200
# ticks = 1,600 EU -- 16,000 FE, half a buffer. The cable is required: the
# first wait runs with the hull alone and must take nothing.
place 28 100 104 modern_industrialization:assembler
expect_slots 28 100 104 12
set_energy 28 100 104 32000
ctl container 28 100 104 modern_industrialization:highly_advanced_machine_hull 1 >/dev/null
ctl wait 220
line=$(info 28 100 104)
echo "  $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the EV hatch row started without its annealed copper cable: $line"
has 28 100 104 modern_industrialization:highly_advanced_machine_hull 1
ctl container 28 100 104 modern_industrialization:annealed_copper_cable 1 >/dev/null
ctl wait 220
line=$(info 28 100 104)
echo "  $line"
ev_hatch_count=$(slots 28 100 104 | jq '[.[] | select(.item == "modern_industrialization:ev_energy_input_hatch") | .count] | add // 0')
echo "  ev_energy_input_hatch count = $ev_hatch_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the highly advanced hull and annealed copper cable to have made no EV energy input hatch (selftest: must fail)"
    if [ "$ev_hatch_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_EV_HATCH_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 ev_energy_input_hatch from a highly advanced hull and an annealed copper cable for exactly $ASSEMBLER_EV_HATCH_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_EV_HATCH_FE)) ] \
    || fail "the EV hatch row did not cost exactly $ASSEMBLER_EV_HATCH_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the EV hatch row did not finish: $line"
[ "$ev_hatch_count" = 1 ] || fail "the EV hatch row did not make exactly 1 ev_energy_input_hatch: $line"
has 28 100 104 modern_industrialization:highly_advanced_machine_hull 0
has 28 100 104 modern_industrialization:annealed_copper_cable 0

echo "== BU8: slice 44's bronze machine casing row runs, and 8 bronze plates + 1 bronze gear make exactly 1 bronze_machine_casing for exactly $ASSEMBLER_BRONZE_CASING_FE FE =="
# assembler_generated/steam_age/bronze/machine_casing.json: eu 8 x 200
# ticks = 1,600 EU -- 16,000 FE, half a buffer.
place 28 100 108 modern_industrialization:assembler
expect_slots 28 100 108 12
set_energy 28 100 108 32000
ctl container 28 100 108 modern_industrialization:bronze_plate 8 >/dev/null
ctl container 28 100 108 modern_industrialization:bronze_gear 1 >/dev/null
ctl wait 220
line=$(info 28 100 108)
echo "  $line"
bronze_casing_count=$(slots 28 100 108 | jq '[.[] | select(.item == "modern_industrialization:bronze_machine_casing") | .count] | add // 0')
echo "  bronze_machine_casing count = $bronze_casing_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the plates and gear to have made no bronze machine casing (selftest: must fail)"
    if [ "$bronze_casing_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BRONZE_CASING_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 bronze_machine_casing from 8 plates and a gear for exactly $ASSEMBLER_BRONZE_CASING_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BRONZE_CASING_FE)) ] \
    || fail "the bronze casing row did not cost exactly $ASSEMBLER_BRONZE_CASING_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the bronze casing row did not finish: $line"
[ "$bronze_casing_count" = 1 ] || fail "the bronze casing row did not make exactly 1 bronze_machine_casing: $line"
has 28 100 108 modern_industrialization:bronze_plate 0
has 28 100 108 modern_industrialization:bronze_gear 0

echo "== BU5: slice 43's MV energy input hatch row runs, and 1 advanced machine hull + 1 electrum cable make exactly 1 mv_energy_input_hatch for exactly $ASSEMBLER_MV_HATCH_FE FE =="
# hatches/advanced/assembler/energy_input_hatch.json: eu 8 x 200 ticks =
# 1,600 EU -- 16,000 FE, half a buffer. The cable is required: the first
# wait runs with the hull alone and must take nothing.
place 28 100 88 modern_industrialization:assembler
expect_slots 28 100 88 12
set_energy 28 100 88 32000
ctl container 28 100 88 modern_industrialization:advanced_machine_hull 1 >/dev/null
ctl wait 220
line=$(info 28 100 88)
echo "  $line"
[ "$(energy_of "$line")" = 32000 ] || fail "the MV hatch row started without its electrum cable: $line"
has 28 100 88 modern_industrialization:advanced_machine_hull 1
ctl container 28 100 88 modern_industrialization:electrum_cable 1 >/dev/null
ctl wait 220
line=$(info 28 100 88)
echo "  $line"
mv_hatch_count=$(slots 28 100 88 | jq '[.[] | select(.item == "modern_industrialization:mv_energy_input_hatch") | .count] | add // 0')
echo "  mv_energy_input_hatch count = $mv_hatch_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the advanced hull and electrum cable to have made no MV energy input hatch (selftest: must fail)"
    if [ "$mv_hatch_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_MV_HATCH_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 mv_energy_input_hatch from an advanced hull and an electrum cable for exactly $ASSEMBLER_MV_HATCH_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_MV_HATCH_FE)) ] \
    || fail "the MV hatch row did not cost exactly $ASSEMBLER_MV_HATCH_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the MV hatch row did not finish: $line"
[ "$mv_hatch_count" = 1 ] || fail "the MV hatch row did not make exactly 1 mv_energy_input_hatch: $line"
has 28 100 88 modern_industrialization:advanced_machine_hull 0
has 28 100 88 modern_industrialization:electrum_cable 0

echo "== BU6: slice 43's motor row runs, and 1 magnetic steel rod + 2 steel rods + 2 tin cables + 4 copper wires make exactly 1 motor for exactly $ASSEMBLER_MOTOR_FE FE =="
# assembler_generated/electric_age/component/craft/motor.json: eu 8 x
# 200 ticks = 1,600 EU -- 16,000 FE. The motor is this slice's newly
# registered machine component; every input must be consumed.
place 28 100 92 modern_industrialization:assembler
expect_slots 28 100 92 12
set_energy 28 100 92 32000
for motor_input in "modern_industrialization:steel_rod_magnetic 1" "modern_industrialization:steel_rod 2" "modern_industrialization:tin_cable 2" "modern_industrialization:copper_wire 4"; do
    # shellcheck disable=SC2086 # the pair is "<item> <count>"
    ctl container 28 100 92 $motor_input >/dev/null
done
ctl wait 220
line=$(info 28 100 92)
echo "  $line"
motor_count=$(slots 28 100 92 | jq '[.[] | select(.item == "modern_industrialization:motor") | .count] | add // 0')
echo "  motor count = $motor_count"
if [ "$SELFTEST" = material ] || [ "$SELFTEST" = assembler ]; then
    echo "  SELFTEST: expecting the motor row to have made no motor (selftest: must fail)"
    if [ "$motor_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_MOTOR_FE)) ]; then
        fail "SELFTEST flipped: the assembler made 1 motor from its four inputs for exactly $ASSEMBLER_MOTOR_FE FE, as it should"
    fi
fi
[ "$(energy_of "$line")" = $((32000 - ASSEMBLER_MOTOR_FE)) ] \
    || fail "the motor row did not cost exactly $ASSEMBLER_MOTOR_FE FE: $line"
[ "$(progress_of "$line")" = 0 ] || fail "the motor row did not finish: $line"
[ "$motor_count" = 1 ] || fail "the motor row did not make exactly 1 motor: $line"
for motor_input in modern_industrialization:steel_rod_magnetic modern_industrialization:steel_rod modern_industrialization:tin_cable modern_industrialization:copper_wire; do
    has 28 100 92 "$motor_input" 0
done
}

material_legs() {
    echo "== AU: slice 27's electric mixer runs its fluid-free dye row, and green and blue make exactly 2 cyan_dye for exactly $MIXER_FE FE =="
    # The jar's 13 mixer-type dye files (all eu 2, 100 ticks, one
    # certain output entry) ride on the new electric mixer: every
    # input and output the rows read is give-accepted first, the
    # mixer block itself included.
    for mixer_item in modern_industrialization:electric_mixer modern_industrialization:bronze_mixer modern_industrialization:steel_mixer modern_industrialization:coal_dust minecraft:black_dye minecraft:blue_dye minecraft:brown_dye minecraft:cyan_dye minecraft:gray_dye minecraft:green_dye minecraft:light_blue_dye minecraft:light_gray_dye minecraft:lime_dye minecraft:magenta_dye minecraft:orange_dye minecraft:pink_dye minecraft:purple_dye minecraft:red_dye minecraft:white_dye minecraft:yellow_dye; do
        given=$(ctl give "$mixer_item" 1)
        echo "  give(${mixer_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${mixer_item} failed: $given"
    done
    # vanilla_recipes/mixer/dye/cyan_dye.json: eu 2, 100 ticks, one
    # green_dye and one blue_dye to 2 certain cyan_dye -- exactly
    # 200 EU at the mixer's LV tier, so 10,000 FE in reads 8,000 FE
    # after the run (25 ticks, inside the 60-tick wait).
    place 24 100 104 modern_industrialization:electric_mixer
    expect_slots 24 100 104 6
    set_energy 24 100 104 10000
    ctl container 24 100 104 minecraft:green_dye 1 >/dev/null
    ctl container 24 100 104 minecraft:blue_dye 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 104)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - MIXER_FE)))"
    cyan_count=$(slots 24 100 104 | jq '[.[] | select(.item == "minecraft:cyan_dye") | .count] | add // 0')
    echo "  cyan_dye count = $cyan_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the mixer to have made no cyan dye (selftest: must fail)"
        if [ "$cyan_count" = 2 ] && [ "$(energy_of "$line")" = $((10000 - MIXER_FE)) ]; then
            fail "SELFTEST flipped: the mixer made 2 cyan_dye from green and blue for exactly $MIXER_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - MIXER_FE)) ] \
        || fail "the mixer cyan dye run did not cost exactly $MIXER_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the mixer cyan dye run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the mixer cyan dye run did not end: $line"
    [ "$cyan_count" = 2 ] || fail "the mixer cyan dye run did not make exactly 2 cyan_dye: $line"
    has 24 100 104 minecraft:green_dye 0
    has 24 100 104 minecraft:blue_dye 0

    echo "== AV: slice 27's fluid mixer row runs, and coal dust plus $MIXER_WATER_MB mB of water make exactly 1 black_dye for exactly $MIXER_FE FE =="
    # vanilla_recipes/mixer/dye/black_dye.json: eu 2, 100 ticks, one
    # coal_dust and a 50 mB minecraft:water fluid input to 1 certain
    # black_dye. The fluid harness control fills the mixer's first
    # input tank (the readout shows it before the run); the run
    # takes both inputs at its start, so the water reads 0 after.
    place 24 100 108 modern_industrialization:electric_mixer
    expect_slots 24 100 108 6
    set_energy 24 100 108 10000
    set_fluid 24 100 108 $MIXER_WATER_MB
    line=$(info 24 100 108)
    echo "  $line"
    [ "$(water_of "$line")" = "$MIXER_WATER_MB" ] \
        || fail "the mixer tank does not hold $MIXER_WATER_MB mB of water before the run: $line"
    ctl container 24 100 108 modern_industrialization:coal_dust 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 108)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - MIXER_FE)))"
    black_count=$(slots 24 100 108 | jq '[.[] | select(.item == "minecraft:black_dye") | .count] | add // 0')
    echo "  black_dye count = $black_count"
    [ "$(energy_of "$line")" = $((10000 - MIXER_FE)) ] \
        || fail "the mixer black dye run did not cost exactly $MIXER_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the mixer black dye run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the mixer black dye run did not end: $line"
    [ "$black_count" = 1 ] || fail "the mixer black dye run did not make exactly 1 black_dye: $line"
    has 24 100 108 modern_industrialization:coal_dust 0
    [ "$(water_of "$line")" = 0 ] \
        || fail "the mixer black dye run did not consume its $MIXER_WATER_MB mB of water: $line"

    echo "== AW: slice 27's three-input mixer row runs, and blue, red and pink make exactly 3 magenta_dye for exactly $MIXER_FE FE =="
    # vanilla_recipes/mixer/dye/magenta_dye5.json: eu 2, 100 ticks,
    # one blue_dye, one red_dye and one pink_dye to 3 certain
    # magenta_dye -- the same 200 EU, so 10,000 FE in reads 8,000 FE.
    # (The dye4 row's blue, two red and white inputs also satisfy
    # light_blue_dye2's blue and white, so dye5 is the three-input
    # row whose inputs no earlier row claims. Insert order matters
    # the same way it does upstream: first-match resolution starts
    # a run the tick its inputs complete, so pink and red go in
    # first -- no row reads pink+red alone -- and blue lands last,
    # completing magenta_dye5 and purple_dye together with
    # magenta_dye5 first in the table.)
    place 24 100 112 modern_industrialization:electric_mixer
    expect_slots 24 100 112 6
    set_energy 24 100 112 10000
    ctl container 24 100 112 minecraft:pink_dye 1 >/dev/null
    ctl container 24 100 112 minecraft:red_dye 1 >/dev/null
    ctl container 24 100 112 minecraft:blue_dye 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 112)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - MIXER_FE)))"
    echo "  slots(24,100,112) = $(slots 24 100 112)"
    magenta_count=$(slots 24 100 112 | jq '[.[] | select(.item == "minecraft:magenta_dye") | .count] | add // 0')
    echo "  magenta_dye count = $magenta_count"
    [ "$(energy_of "$line")" = $((10000 - MIXER_FE)) ] \
        || fail "the mixer magenta dye run did not cost exactly $MIXER_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the mixer magenta dye run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the mixer magenta dye run did not end: $line"
    [ "$magenta_count" = 3 ] || fail "the mixer magenta dye run did not make exactly 3 magenta_dye: $line"
    has 24 100 112 minecraft:blue_dye 0
    has 24 100 112 minecraft:red_dye 0
    has 24 100 112 minecraft:pink_dye 0

    echo "== AX: slice 28's bronze steam mixer runs its dye row on steam, and green and blue make exactly 2 cyan_dye for exactly $STEAM_MIXER_FE FE ($STEAM_CAPACITY_MB mB slot) =="
    # The mixer row's bronze tier: a locked 2-bucket steam slot ahead
    # of the same 4/2 item and 2/2 fluid layout, at the bronze tier's
    # fixed 2 EU/t. cyan_dye.json is eu 2 x 100 ticks = 200 EU, so a
    # full slot reads 18,000/20,000 FE (1,800/2,000 mB steam) after
    # 100 ticks, inside the 120-tick wait.
    place 24 100 116 modern_industrialization:bronze_mixer
    expect_slots 24 100 116 6
    set_energy 24 100 116 $STEAM_CAPACITY
    line=$(info 24 100 116)
    echo "  $line"
    [ "$(capacity_of "$line")" = "$STEAM_CAPACITY" ] \
        || fail "the bronze steam slot is not $STEAM_CAPACITY FE: $line"
    [ "$(steam_of "$line")" = "$STEAM_CAPACITY_MB" ] \
        || fail "the bronze steam slot does not hold $STEAM_CAPACITY_MB mB: $line"
    ctl container 24 100 116 minecraft:green_dye 1 >/dev/null
    ctl container 24 100 116 minecraft:blue_dye 1 >/dev/null
    ctl wait 120
    line=$(info 24 100 116)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((STEAM_CAPACITY - STEAM_MIXER_FE))), steam = $(steam_of "$line") mB (expected $((STEAM_CAPACITY_MB - 200)))"
    cyan_count=$(slots 24 100 116 | jq '[.[] | select(.item == "minecraft:cyan_dye") | .count] | add // 0')
    echo "  cyan_dye count = $cyan_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the bronze steam mixer to have made no cyan dye (selftest: must fail)"
        if [ "$cyan_count" = 2 ] && [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_MIXER_FE)) ]; then
            fail "SELFTEST flipped: the bronze steam mixer made 2 cyan_dye from green and blue for exactly $STEAM_MIXER_FE FE of steam, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_MIXER_FE)) ] \
        || fail "the bronze steam mixer cyan run did not cost exactly $STEAM_MIXER_FE FE: $line"
    [ "$(steam_of "$line")" = $((STEAM_CAPACITY_MB - 200)) ] \
        || fail "the bronze steam mixer did not spend exactly 200 mB of steam: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the bronze steam mixer cyan run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the bronze steam mixer cyan run did not end: $line"
    [ "$cyan_count" = 2 ] || fail "the bronze steam mixer cyan run did not make exactly 2 cyan_dye: $line"
    has 24 100 116 minecraft:green_dye 0
    has 24 100 116 minecraft:blue_dye 0

    echo "== AX2: slice 28's steel steam mixer runs its dye row on steam, and green and blue make exactly 2 cyan_dye for exactly $STEAM_MIXER_FE FE ($STEEL_STEAM_MB mB slot) =="
    # The mixer row's steel tier: a locked 4-bucket steam slot at the
    # steel tier's fixed 4 EU/t, so the same 200 EU row finishes in
    # 50 ticks and a full slot reads 38,000/40,000 FE (3,800/4,000 mB).
    place 24 100 124 modern_industrialization:steel_mixer
    expect_slots 24 100 124 6
    set_energy 24 100 124 $STEEL_STEAM_CAPACITY
    line=$(info 24 100 124)
    echo "  $line"
    [ "$(capacity_of "$line")" = "$STEEL_STEAM_CAPACITY" ] \
        || fail "the steel steam slot is not $STEEL_STEAM_CAPACITY FE: $line"
    [ "$(steam_of "$line")" = "$STEEL_STEAM_MB" ] \
        || fail "the steel steam slot does not hold $STEEL_STEAM_MB mB: $line"
    ctl container 24 100 124 minecraft:green_dye 1 >/dev/null
    ctl container 24 100 124 minecraft:blue_dye 1 >/dev/null
    ctl wait 80
    line=$(info 24 100 124)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((STEEL_STEAM_CAPACITY - STEAM_MIXER_FE))), steam = $(steam_of "$line") mB (expected $((STEEL_STEAM_MB - 200)))"
    cyan_count=$(slots 24 100 124 | jq '[.[] | select(.item == "minecraft:cyan_dye") | .count] | add // 0')
    echo "  cyan_dye count = $cyan_count"
    [ "$(energy_of "$line")" = $((STEEL_STEAM_CAPACITY - STEAM_MIXER_FE)) ] \
        || fail "the steel steam mixer cyan run did not cost exactly $STEAM_MIXER_FE FE: $line"
    [ "$(steam_of "$line")" = $((STEEL_STEAM_MB - 200)) ] \
        || fail "the steel steam mixer did not spend exactly 200 mB of steam: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the steel steam mixer cyan run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the steel steam mixer cyan run did not end: $line"
    [ "$cyan_count" = 2 ] || fail "the steel steam mixer cyan run did not make exactly 2 cyan_dye: $line"
    has 24 100 124 minecraft:green_dye 0
    has 24 100 124 minecraft:blue_dye 0

    echo "== AY: slice 28's bronze steam mixer runs its fluid row on steam, and coal dust plus $MIXER_WATER_MB mB of water make exactly 1 black_dye for exactly $STEAM_MIXER_FE FE =="
    # black_dye.json on the bronze tier: the water tank is slice 27's
    # saved fluids store, the steam slot pays the run's 200 EU at
    # 2 EU/t, so a full slot again reads 18,000 FE with the water at 0.
    place 24 100 120 modern_industrialization:bronze_mixer
    expect_slots 24 100 120 6
    set_energy 24 100 120 $STEAM_CAPACITY
    set_fluid 24 100 120 $MIXER_WATER_MB
    line=$(info 24 100 120)
    echo "  $line"
    [ "$(water_of "$line")" = "$MIXER_WATER_MB" ] \
        || fail "the bronze steam mixer tank does not hold $MIXER_WATER_MB mB of water before the run: $line"
    ctl container 24 100 120 modern_industrialization:coal_dust 1 >/dev/null
    ctl wait 120
    line=$(info 24 100 120)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((STEAM_CAPACITY - STEAM_MIXER_FE))), steam = $(steam_of "$line") mB (expected $((STEAM_CAPACITY_MB - 200)))"
    black_count=$(slots 24 100 120 | jq '[.[] | select(.item == "minecraft:black_dye") | .count] | add // 0')
    echo "  black_dye count = $black_count"
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_MIXER_FE)) ] \
        || fail "the bronze steam mixer black dye run did not cost exactly $STEAM_MIXER_FE FE: $line"
    [ "$(steam_of "$line")" = $((STEAM_CAPACITY_MB - 200)) ] \
        || fail "the bronze steam mixer did not spend exactly 200 mB of steam: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the bronze steam mixer black dye run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the bronze steam mixer black dye run did not end: $line"
    [ "$black_count" = 1 ] || fail "the bronze steam mixer black dye run did not make exactly 1 black_dye: $line"
    has 24 100 120 modern_industrialization:coal_dust 0
    [ "$(water_of "$line")" = 0 ] \
        || fail "the bronze steam mixer black dye run did not consume its $MIXER_WATER_MB mB of water: $line"

    echo "== BA: slice 29's electric compressor runs its aluminum row, and one aluminum_ingot makes exactly 1 aluminum_plate for exactly $COMPRESSOR_FE FE =="
    # materials/aluminum/compressor/main.json: eu 2, 200 ticks, one
    # aluminum_ingot (c:ingots/aluminum) to 1 certain aluminum_plate
    # -- exactly 400 EU. At the LV tier's base rate (max(8, 2) EU/t)
    # that is 50 ticks, so 10,000 FE in reads 6,000 FE after the run,
    # inside the 60-tick wait. The three compressor blocks and the
    # row's input/output items are give-accepted first.
    for compressor_item in modern_industrialization:electric_compressor modern_industrialization:bronze_compressor modern_industrialization:steel_compressor modern_industrialization:aluminum_ingot modern_industrialization:aluminum_plate; do
        given=$(ctl give "$compressor_item" 1)
        echo "  give(${compressor_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${compressor_item} failed: $given"
    done
    place 24 100 128 modern_industrialization:electric_compressor
    expect_slots 24 100 128 2
    set_energy 24 100 128 10000
    ctl container 24 100 128 modern_industrialization:aluminum_ingot 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 128)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - COMPRESSOR_FE)))"
    plate_count=$(slots 24 100 128 | jq '[.[] | select(.item == "modern_industrialization:aluminum_plate") | .count] | add // 0')
    echo "  aluminum_plate count = $plate_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the electric compressor to have made no aluminum plate (selftest: must fail)"
        if [ "$plate_count" = 1 ] && [ "$(energy_of "$line")" = $((10000 - COMPRESSOR_FE)) ]; then
            fail "SELFTEST flipped: the electric compressor made 1 aluminum_plate from aluminum_ingot for exactly $COMPRESSOR_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - COMPRESSOR_FE)) ] \
        || fail "the electric compressor run did not cost exactly $COMPRESSOR_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the electric compressor run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the electric compressor run did not end: $line"
    [ "$plate_count" = 1 ] || fail "the electric compressor run did not make exactly 1 aluminum_plate: $line"
    has 24 100 128 modern_industrialization:aluminum_ingot 0

    echo "== BB: slice 29's bronze steam compressor runs the same row on steam, and one aluminum_ingot makes exactly 1 aluminum_plate for exactly $COMPRESSOR_MB mB of steam =="
    # The compressor row's bronze tier: a locked 2-bucket steam slot
    # ahead of the 1-in/1-out layout, at the bronze tier's fixed
    # 2 EU/t. The same 400 EU row therefore finishes in 200 ticks
    # and spends exactly 400 mB of steam (1 mB = 1 EU): a full slot
    # reads 16,000/20,000 FE (1,600/2,000 mB steam) after the run,
    # inside the 220-tick wait.
    place 24 100 132 modern_industrialization:bronze_compressor
    expect_slots 24 100 132 2
    set_energy 24 100 132 $STEAM_CAPACITY
    line=$(info 24 100 132)
    echo "  $line"
    [ "$(capacity_of "$line")" = "$STEAM_CAPACITY" ] \
        || fail "the bronze compressor steam slot is not $STEAM_CAPACITY FE: $line"
    [ "$(steam_of "$line")" = "$STEAM_CAPACITY_MB" ] \
        || fail "the bronze compressor steam slot does not hold $STEAM_CAPACITY_MB mB: $line"
    ctl container 24 100 132 modern_industrialization:aluminum_ingot 1 >/dev/null
    ctl wait 220
    line=$(info 24 100 132)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((STEAM_CAPACITY - COMPRESSOR_FE))), steam = $(steam_of "$line") mB (expected $((STEAM_CAPACITY_MB - COMPRESSOR_MB)))"
    plate_count=$(slots 24 100 132 | jq '[.[] | select(.item == "modern_industrialization:aluminum_plate") | .count] | add // 0')
    echo "  aluminum_plate count = $plate_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the bronze steam compressor to have made no aluminum plate (selftest: must fail)"
        if [ "$plate_count" = 1 ] && [ "$(energy_of "$line")" = $((STEAM_CAPACITY - COMPRESSOR_FE)) ]; then
            fail "SELFTEST flipped: the bronze steam compressor made 1 aluminum_plate from aluminum_ingot for exactly $COMPRESSOR_MB mB of steam, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - COMPRESSOR_FE)) ] \
        || fail "the bronze steam compressor run did not cost exactly $COMPRESSOR_FE FE: $line"
    [ "$(steam_of "$line")" = $((STEAM_CAPACITY_MB - COMPRESSOR_MB)) ] \
        || fail "the bronze steam compressor did not spend exactly $COMPRESSOR_MB mB of steam: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the bronze steam compressor run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the bronze steam compressor run did not end: $line"
    [ "$plate_count" = 1 ] || fail "the bronze steam compressor run did not make exactly 1 aluminum_plate: $line"
    has 24 100 132 modern_industrialization:aluminum_ingot 0

    echo "== BC: slice 29's steel steam compressor runs the same row on steam, and one aluminum_ingot makes exactly 1 aluminum_plate for exactly $COMPRESSOR_MB mB of steam =="
    # The compressor row's steel tier: a locked 4-bucket steam slot
    # at the steel tier's fixed 4 EU/t, so the same 400 EU row
    # finishes in 100 ticks and a full slot reads 36,000/40,000 FE
    # (3,600/4,000 mB steam), inside the 120-tick wait.
    place 24 100 136 modern_industrialization:steel_compressor
    expect_slots 24 100 136 2
    set_energy 24 100 136 $STEEL_STEAM_CAPACITY
    line=$(info 24 100 136)
    echo "  $line"
    [ "$(capacity_of "$line")" = "$STEEL_STEAM_CAPACITY" ] \
        || fail "the steel compressor steam slot is not $STEEL_STEAM_CAPACITY FE: $line"
    [ "$(steam_of "$line")" = "$STEEL_STEAM_MB" ] \
        || fail "the steel compressor steam slot does not hold $STEEL_STEAM_MB mB: $line"
    ctl container 24 100 136 modern_industrialization:aluminum_ingot 1 >/dev/null
    ctl wait 120
    line=$(info 24 100 136)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((STEEL_STEAM_CAPACITY - COMPRESSOR_FE))), steam = $(steam_of "$line") mB (expected $((STEEL_STEAM_MB - COMPRESSOR_MB)))"
    plate_count=$(slots 24 100 136 | jq '[.[] | select(.item == "modern_industrialization:aluminum_plate") | .count] | add // 0')
    echo "  aluminum_plate count = $plate_count"
    [ "$(energy_of "$line")" = $((STEEL_STEAM_CAPACITY - COMPRESSOR_FE)) ] \
        || fail "the steel steam compressor run did not cost exactly $COMPRESSOR_FE FE: $line"
    [ "$(steam_of "$line")" = $((STEEL_STEAM_MB - COMPRESSOR_MB)) ] \
        || fail "the steel steam compressor did not spend exactly $COMPRESSOR_MB mB of steam: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the steel steam compressor run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the steel steam compressor run did not end: $line"
    [ "$plate_count" = 1 ] || fail "the steel steam compressor run did not make exactly 1 aluminum_plate: $line"
    has 24 100 136 modern_industrialization:aluminum_ingot 0

    echo "== BD: slice 31's electric wiremill runs its aluminum row, and one aluminum_plate makes exactly 2 aluminum_wire for exactly $WIREMILL_FE FE =="
    # materials/aluminum/wiremill/wire.json: eu 2, 200 ticks, one
    # aluminum_plate (c:plates/aluminum) to exactly 2 certain
    # aluminum_wire -- exactly 400 EU. At the LV tier's base rate
    # (max(8, 2) EU/t) that is 50 ticks, so 10,000 FE in reads
    # 6,000 FE after the run, inside the 60-tick wait.
    for wiremill_item in modern_industrialization:electric_wiremill modern_industrialization:steel_wiremill modern_industrialization:aluminum_plate modern_industrialization:aluminum_wire; do
        given=$(ctl give "$wiremill_item" 1)
        echo "  give(${wiremill_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${wiremill_item} failed: $given"
    done
    place 24 100 140 modern_industrialization:electric_wiremill
    expect_slots 24 100 140 2
    set_energy 24 100 140 10000
    ctl container 24 100 140 modern_industrialization:aluminum_plate 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 140)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - WIREMILL_FE)))"
    wire_count=$(slots 24 100 140 | jq '[.[] | select(.item == "modern_industrialization:aluminum_wire") | .count] | add // 0')
    echo "  aluminum_wire count = $wire_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the electric wiremill to have made no aluminum wire (selftest: must fail)"
        if [ "$wire_count" = 2 ] && [ "$(energy_of "$line")" = $((10000 - WIREMILL_FE)) ]; then
            fail "SELFTEST flipped: the electric wiremill made 2 aluminum_wire from aluminum_plate for exactly $WIREMILL_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - WIREMILL_FE)) ] \
        || fail "the electric wiremill run did not cost exactly $WIREMILL_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the electric wiremill run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the electric wiremill run did not end: $line"
    [ "$wire_count" = 2 ] || fail "the electric wiremill run did not make exactly 2 aluminum_wire: $line"
    has 24 100 140 modern_industrialization:aluminum_plate 0

    echo "== BE: slice 31's steel steam wiremill runs the same row on steam, and one aluminum_plate makes exactly 2 aluminum_wire for exactly $WIREMILL_MB mB of steam =="
    # The wiremill row's steel tier: a locked 4-bucket steam slot at
    # the steel tier's fixed 4 EU/t, so the same 400 EU row finishes
    # in 100 ticks and a full slot reads 36,000/40,000 FE
    # (3,600/4,000 mB steam), inside the 120-tick wait.
    place 24 100 144 modern_industrialization:steel_wiremill
    expect_slots 24 100 144 2
    set_energy 24 100 144 $STEEL_STEAM_CAPACITY
    line=$(info 24 100 144)
    echo "  $line"
    [ "$(capacity_of "$line")" = "$STEEL_STEAM_CAPACITY" ] \
        || fail "the steel wiremill steam slot is not $STEEL_STEAM_CAPACITY FE: $line"
    [ "$(steam_of "$line")" = "$STEEL_STEAM_MB" ] \
        || fail "the steel wiremill steam slot does not hold $STEEL_STEAM_MB mB: $line"
    ctl container 24 100 144 modern_industrialization:aluminum_plate 1 >/dev/null
    ctl wait 120
    line=$(info 24 100 144)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((STEEL_STEAM_CAPACITY - WIREMILL_FE))), steam = $(steam_of "$line") mB (expected $((STEEL_STEAM_MB - WIREMILL_MB)))"
    wire_count=$(slots 24 100 144 | jq '[.[] | select(.item == "modern_industrialization:aluminum_wire") | .count] | add // 0')
    echo "  aluminum_wire count = $wire_count"
    [ "$(energy_of "$line")" = $((STEEL_STEAM_CAPACITY - WIREMILL_FE)) ] \
        || fail "the steel steam wiremill run did not cost exactly $WIREMILL_FE FE: $line"
    [ "$(steam_of "$line")" = $((STEEL_STEAM_MB - WIREMILL_MB)) ] \
        || fail "the steel steam wiremill did not spend exactly $WIREMILL_MB mB of steam: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the steel steam wiremill run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the steel steam wiremill run did not end: $line"
    [ "$wire_count" = 2 ] || fail "the steel steam wiremill run did not make exactly 2 aluminum_wire: $line"
    has 24 100 144 modern_industrialization:aluminum_plate 0

    echo "== BF: slice 32's electric cutting machine runs its oak row, and one oak_log plus 1 mB of lubricant make exactly 6 oak_planks for exactly $CUTTING_FE FE =="
    # cutting_machine/planks/oak.json: eu 2, 100 ticks, one
    # minecraft:oak_log (tag minecraft:oak_logs) in, 6 certain
    # oak_planks out, 1 mB lubricant in -- exactly 200 EU. At the LV
    # base rate (8 EU/t) that is 25 ticks, so 10,000 FE in reads
    # 8,000 FE and 10 mB of lubricant reads 9 mB after the run.
    for cutting_item in modern_industrialization:electric_cutting_machine modern_industrialization:bronze_cutting_machine modern_industrialization:steel_cutting_machine minecraft:oak_log minecraft:oak_planks; do
        given=$(ctl give "$cutting_item" 1)
        echo "  give(${cutting_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${cutting_item} failed: $given"
    done
    place 24 100 148 modern_industrialization:electric_cutting_machine
    expect_slots 24 100 148 2
    set_energy 24 100 148 10000
    set_fluid 24 100 148 10
    ctl container 24 100 148 minecraft:oak_log 1 >/dev/null
    ctl wait 40
    line=$(info 24 100 148)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - CUTTING_FE))), lubricant = $(lubricant_of "$line") mB (expected 9)"
    plank_count=$(slots 24 100 148 | jq '[.[] | select(.item == "minecraft:oak_planks") | .count] | add // 0')
    echo "  oak_planks count = $plank_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the electric cutting machine to have made no oak planks (selftest: must fail)"
        if [ "$plank_count" = 6 ] && [ "$(energy_of "$line")" = $((10000 - CUTTING_FE)) ]; then
            fail "SELFTEST flipped: the electric cutting machine made 6 oak_planks from oak_log for exactly $CUTTING_FE FE and 1 mB of lubricant, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - CUTTING_FE)) ] \
        || fail "the electric cutting machine run did not cost exactly $CUTTING_FE FE: $line"
    [ "$(lubricant_of "$line")" = 9 ] \
        || fail "the electric cutting machine run did not spend exactly 1 mB of lubricant: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the electric cutting machine run did not finish: $line"
    [ "$plank_count" = 6 ] || fail "the electric cutting machine run did not make exactly 6 oak_planks: $line"
    has 24 100 148 minecraft:oak_log 0

    echo "== BG: slice 32's steel steam cutting machine runs the same row on steam, and one oak_log plus 1 mB of lubricant make exactly 6 oak_planks for exactly $CUTTING_MB mB of steam =="
    # The cutting-machine row's steel tier: a locked 4-bucket steam
    # slot at the steel tier's fixed 4 EU/t, so the same 200 EU row
    # finishes in 50 ticks and a full slot reads 38,000/40,000 FE
    # (3,800/4,000 mB steam), inside the 60-tick wait.
    place 24 100 152 modern_industrialization:steel_cutting_machine
    expect_slots 24 100 152 2
    set_energy 24 100 152 $STEEL_STEAM_CAPACITY
    set_fluid 24 100 152 10
    ctl container 24 100 152 minecraft:oak_log 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 152)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((STEEL_STEAM_CAPACITY - CUTTING_FE))), steam = $(steam_of "$line") mB (expected $((STEEL_STEAM_MB - CUTTING_MB))), lubricant = $(lubricant_of "$line") mB (expected 9)"
    plank_count=$(slots 24 100 152 | jq '[.[] | select(.item == "minecraft:oak_planks") | .count] | add // 0')
    echo "  oak_planks count = $plank_count"
    [ "$(energy_of "$line")" = $((STEEL_STEAM_CAPACITY - CUTTING_FE)) ] \
        || fail "the steel steam cutting machine run did not cost exactly $CUTTING_FE FE: $line"
    [ "$(steam_of "$line")" = $((STEEL_STEAM_MB - CUTTING_MB)) ] \
        || fail "the steel steam cutting machine did not spend exactly $CUTTING_MB mB of steam: $line"
    [ "$(lubricant_of "$line")" = 9 ] \
        || fail "the steel steam cutting machine run did not spend exactly 1 mB of lubricant: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the steel steam cutting machine run did not finish: $line"
    [ "$plank_count" = 6 ] || fail "the steel steam cutting machine run did not make exactly 6 oak_planks: $line"
    has 24 100 152 minecraft:oak_log 0

    echo "== BH: slice 33's electric packer runs its iron block row, and 9 iron ingots plus an unconsumed packer_block_template make exactly 1 iron_block for exactly $PACKER_FE FE =="
    # materials/iron/packer/block.json: eu 2, 200 ticks, 9
    # minecraft:iron_ingot (c:ingots/iron) in plus one
    # packer_block_template catalyst (probability 0.0: present,
    # never consumed), one iron_block out -- exactly 400 EU. At the
    # LV base rate (8 EU/t) that is 50 ticks, so 10,000 FE in reads
    # 6,000 FE after the run, inside the 60-tick wait.
    for packer_item in modern_industrialization:electric_packer modern_industrialization:steel_packer modern_industrialization:packer_block_template minecraft:iron_ingot minecraft:iron_block; do
        given=$(ctl give "$packer_item" 1)
        echo "  give(${packer_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${packer_item} failed: $given"
    done
    place 24 100 156 modern_industrialization:electric_packer
    expect_slots 24 100 156 4
    set_energy 24 100 156 10000
    ctl container 24 100 156 minecraft:iron_ingot 9 >/dev/null
    ctl container 24 100 156 modern_industrialization:packer_block_template 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 156)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - PACKER_FE)))"
    block_count=$(slots 24 100 156 | jq '[.[] | select(.item == "minecraft:iron_block") | .count] | add // 0')
    echo "  iron_block count = $block_count"
    template_count=$(slots 24 100 156 | jq '[.[] | select(.item == "modern_industrialization:packer_block_template") | .count] | add // 0')
    echo "  packer_block_template count = $template_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the electric packer to have made no iron block (selftest: must fail)"
        if [ "$block_count" = 1 ] && [ "$(energy_of "$line")" = $((10000 - PACKER_FE)) ]; then
            fail "SELFTEST flipped: the electric packer made 1 iron_block from 9 iron_ingot for exactly $PACKER_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - PACKER_FE)) ] \
        || fail "the electric packer run did not cost exactly $PACKER_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the electric packer run did not finish: $line"
    [ "$block_count" = 1 ] || fail "the electric packer run did not make exactly 1 iron_block: $line"
    [ "$template_count" = 1 ] || fail "the electric packer run consumed its catalyst template: $line"
    has 24 100 156 minecraft:iron_ingot 0

    echo "== BI: slice 33's steel steam packer runs the same row on steam, and 9 iron ingots plus the template make exactly 1 iron_block for exactly $PACKER_MB mB of steam =="
    # The packer row's steel tier: a locked 4-bucket steam slot at
    # the steel tier's fixed 4 EU/t, so the same 400 EU row finishes
    # in 100 ticks and a full slot reads 36,000/40,000 FE
    # (3,600/4,000 mB steam), inside the 120-tick wait.
    place 24 100 160 modern_industrialization:steel_packer
    expect_slots 24 100 160 4
    set_energy 24 100 160 $STEEL_STEAM_CAPACITY
    ctl container 24 100 160 minecraft:iron_ingot 9 >/dev/null
    ctl container 24 100 160 modern_industrialization:packer_block_template 1 >/dev/null
    ctl wait 120
    line=$(info 24 100 160)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((STEEL_STEAM_CAPACITY - PACKER_FE))), steam = $(steam_of "$line") mB (expected $((STEEL_STEAM_MB - PACKER_MB)))"
    block_count=$(slots 24 100 160 | jq '[.[] | select(.item == "minecraft:iron_block") | .count] | add // 0')
    echo "  iron_block count = $block_count"
    template_count=$(slots 24 100 160 | jq '[.[] | select(.item == "modern_industrialization:packer_block_template") | .count] | add // 0')
    echo "  packer_block_template count = $template_count"
    [ "$(energy_of "$line")" = $((STEEL_STEAM_CAPACITY - PACKER_FE)) ] \
        || fail "the steel steam packer run did not cost exactly $PACKER_FE FE: $line"
    [ "$(steam_of "$line")" = $((STEEL_STEAM_MB - PACKER_MB)) ] \
        || fail "the steel steam packer did not spend exactly $PACKER_MB mB of steam: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the steel steam packer run did not finish: $line"
    [ "$block_count" = 1 ] || fail "the steel steam packer run did not make exactly 1 iron_block: $line"
    [ "$template_count" = 1 ] || fail "the steel steam packer run consumed its catalyst template: $line"
    has 24 100 160 minecraft:iron_ingot 0

    echo "== BJ: slice 34's electric unpacker runs its iron ingot row, and 1 iron_block makes exactly 9 iron_ingot for exactly $UNPACKER_FE FE =="
    # materials/iron/unpacker/ingot.json: eu 2, 200 ticks, 1
    # minecraft:iron_block (c:storage_blocks/iron) in, 9
    # minecraft:iron_ingot out -- exactly 400 EU. At the LV base
    # rate (8 EU/t) that is 50 ticks, so 10,000 FE in reads 6,000
    # FE after the run, inside the 60-tick wait.
    for unpacker_item in modern_industrialization:electric_unpacker modern_industrialization:steel_unpacker minecraft:iron_block minecraft:iron_ingot; do
        given=$(ctl give "$unpacker_item" 1)
        echo "  give(${unpacker_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${unpacker_item} failed: $given"
    done
    place 24 100 164 modern_industrialization:electric_unpacker
    expect_slots 24 100 164 3
    set_energy 24 100 164 10000
    ctl container 24 100 164 minecraft:iron_block 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 164)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - UNPACKER_FE)))"
    ingot_count=$(slots 24 100 164 | jq '[.[] | select(.item == "minecraft:iron_ingot") | .count] | add // 0')
    echo "  iron_ingot count = $ingot_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the electric unpacker to have made no iron ingot (selftest: must fail)"
        if [ "$ingot_count" = 9 ] && [ "$(energy_of "$line")" = $((10000 - UNPACKER_FE)) ]; then
            fail "SELFTEST flipped: the electric unpacker made 9 iron_ingot from 1 iron_block for exactly $UNPACKER_FE FE (observed readout $(energy_of "$line") FE, iron_ingot count $ingot_count), as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - UNPACKER_FE)) ] \
        || fail "the electric unpacker run did not cost exactly $UNPACKER_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the electric unpacker run did not finish: $line"
    [ "$ingot_count" = 9 ] || fail "the electric unpacker run did not make exactly 9 iron_ingot: $line"
    has 24 100 164 minecraft:iron_block 0

    echo "== BK: slice 34's steel steam unpacker runs the same row on steam, and 1 iron_block makes exactly 9 iron_ingot for exactly $UNPACKER_MB mB of steam =="
    # The unpacker row's steel tier: a locked 4-bucket steam slot at
    # the steel tier's fixed 4 EU/t, so the same 400 EU row finishes
    # in 100 ticks and a full slot reads 36,000/40,000 FE
    # (3,600/4,000 mB steam), inside the 120-tick wait.
    place 24 100 168 modern_industrialization:steel_unpacker
    expect_slots 24 100 168 3
    set_energy 24 100 168 $STEEL_STEAM_CAPACITY
    ctl container 24 100 168 minecraft:iron_block 1 >/dev/null
    ctl wait 120
    line=$(info 24 100 168)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((STEEL_STEAM_CAPACITY - UNPACKER_FE))), steam = $(steam_of "$line") mB (expected $((STEEL_STEAM_MB - UNPACKER_MB)))"
    ingot_count=$(slots 24 100 168 | jq '[.[] | select(.item == "minecraft:iron_ingot") | .count] | add // 0')
    echo "  iron_ingot count = $ingot_count"
    [ "$(energy_of "$line")" = $((STEEL_STEAM_CAPACITY - UNPACKER_FE)) ] \
        || fail "the steel steam unpacker run did not cost exactly $UNPACKER_FE FE: $line"
    [ "$(steam_of "$line")" = $((STEEL_STEAM_MB - UNPACKER_MB)) ] \
        || fail "the steel steam unpacker did not spend exactly $UNPACKER_MB mB of steam: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the steel steam unpacker run did not finish: $line"
    [ "$ingot_count" = 9 ] || fail "the steel steam unpacker run did not make exactly 9 iron_ingot: $line"
    has 24 100 168 minecraft:iron_block 0

    echo "== BL: slice 35's electric polarizer runs its cupronickel wire row, and 1 cupronickel_wire makes exactly 1 cupronickel_wire_magnetic for exactly $POLARIZER_FE FE =="
    # materials/cupronickel/polarizer/wire_magnetic.json: eu 8, 200
    # ticks, one cupronickel_wire to one certain
    # cupronickel_wire_magnetic -- exactly 1,600 EU. At the LV base
    # rate (8 EU/t) that is 200 ticks, so 20,000 FE in reads 4,000
    # FE after the run, inside the 260-tick wait.
    for polarizer_item in modern_industrialization:electric_polarizer modern_industrialization:cupronickel_wire modern_industrialization:cupronickel_wire_magnetic; do
        given=$(ctl give "$polarizer_item" 1)
        echo "  give(${polarizer_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${polarizer_item} failed: $given"
    done
    place 24 100 172 modern_industrialization:electric_polarizer
    expect_slots 24 100 172 3
    set_energy 24 100 172 20000
    ctl container 24 100 172 modern_industrialization:cupronickel_wire 1 >/dev/null
    ctl wait 260
    line=$(info 24 100 172)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((20000 - POLARIZER_FE)))"
    magnetic_count=$(slots 24 100 172 | jq '[.[] | select(.item == "modern_industrialization:cupronickel_wire_magnetic") | .count] | add // 0')
    echo "  cupronickel_wire_magnetic count = $magnetic_count"
    [ "$(energy_of "$line")" = $((20000 - POLARIZER_FE)) ] \
        || fail "the electric polarizer run did not cost exactly $POLARIZER_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the electric polarizer run did not finish: $line"
    [ "$magnetic_count" = 1 ] || fail "the electric polarizer run did not make exactly 1 cupronickel_wire_magnetic: $line"
    has 24 100 172 modern_industrialization:cupronickel_wire 0

    echo "== BM: slice 35's electric polarizer runs its two-input stainless row, and 1 stainless_steel_rod + 1 neodymium_dust make exactly 1 stainless_steel_rod_magnetic for exactly $POLARIZER_TWO_INPUT_FE FE over two buffers =="
    # electric_age/component/polarizer/stainless_steel_rod_magnetic.json:
    # eu 16, 400 ticks, one stainless_steel_rod and one neodymium_dust
    # to one certain stainless_steel_rod_magnetic -- 6,400 EU, twice the
    # LV buffer. One full buffer runs 200 ticks (progress 500 permille)
    # and stalls; the second full buffer finishes it, both inputs gone.
    for polarizer_item in modern_industrialization:stainless_steel_rod modern_industrialization:neodymium_dust modern_industrialization:stainless_steel_rod_magnetic; do
        given=$(ctl give "$polarizer_item" 1)
        echo "  give(${polarizer_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${polarizer_item} failed: $given"
    done
    place 24 100 176 modern_industrialization:electric_polarizer
    expect_slots 24 100 176 3
    set_energy 24 100 176 32000
    ctl container 24 100 176 modern_industrialization:stainless_steel_rod 1 >/dev/null
    ctl container 24 100 176 modern_industrialization:neodymium_dust 1 >/dev/null
    ctl wait 240
    line=$(info 24 100 176)
    echo "  $line"
    echo "  after one buffer: readout FE = $(energy_of "$line") (expected 0), progress = $(progress_of "$line") (expected 500)"
    [ "$(energy_of "$line")" = 0 ] \
        || fail "the two-input polarizer row did not drain one full buffer: $line"
    [ "$(progress_of "$line")" = 500 ] \
        || fail "the two-input polarizer row did not reach half progress on one buffer: $line"
    set_energy 24 100 176 32000
    ctl wait 240
    line=$(info 24 100 176)
    echo "  $line"
    rod_count=$(slots 24 100 176 | jq '[.[] | select(.item == "modern_industrialization:stainless_steel_rod_magnetic") | .count] | add // 0')
    echo "  stainless_steel_rod_magnetic count = $rod_count"
    [ "$(energy_of "$line")" = 0 ] \
        || fail "the two-input polarizer row did not cost exactly $POLARIZER_TWO_INPUT_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the two-input polarizer run did not finish: $line"
    [ "$rod_count" = 1 ] || fail "the two-input polarizer run did not make exactly 1 stainless_steel_rod_magnetic: $line"
    has 24 100 176 modern_industrialization:stainless_steel_rod 0
    has 24 100 176 modern_industrialization:neodymium_dust 0

    echo "== BN: slice 36's electric furnace smelts a runtime-loaded vanilla row and the carried iron dust row, each for exactly $ELECTRIC_FURNACE_FE FE =="
    # The merged furnace table (src/lib.rs furnace_table): the jar's 3 dust
    # rows under the vanilla smelting rows loaded at runtime. Both rows are
    # eu 2 x 200 ticks = 400 EU, run at the LV base rate (8 EU/t): 50 ticks,
    # so 10,000 FE in reads 6,000 FE after each run.
    given=$(ctl give modern_industrialization:electric_furnace 1)
    echo "  give(electric_furnace) = $given"
    jq -e '.ok == true' <<<"$given" >/dev/null || fail "give electric_furnace failed: $given"
    place 24 100 180 modern_industrialization:electric_furnace
    expect_slots 24 100 180 2
    set_energy 24 100 180 10000
    ctl container 24 100 180 minecraft:cobblestone 1 >/dev/null
    ctl wait 120
    line=$(info 24 100 180)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - ELECTRIC_FURNACE_FE)))"
    stone_count=$(slots 24 100 180 | jq '[.[] | select(.item == "minecraft:stone") | .count] | add // 0')
    echo "  stone count = $stone_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the loaded cobblestone smelt to have made no stone (selftest: must fail)"
        if [ "$stone_count" = 1 ] && [ "$(energy_of "$line")" = $((10000 - ELECTRIC_FURNACE_FE)) ]; then
            fail "SELFTEST flipped: the electric furnace smelted cobblestone to stone from the runtime-loaded row for exactly $ELECTRIC_FURNACE_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - ELECTRIC_FURNACE_FE)) ] \
        || fail "the electric furnace loaded smelt did not cost exactly $ELECTRIC_FURNACE_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the electric furnace loaded smelt did not finish: $line"
    [ "$stone_count" = 1 ] || fail "the electric furnace loaded smelt did not make exactly 1 stone: $line"
    has 24 100 180 minecraft:cobblestone 0

    place 24 100 184 modern_industrialization:electric_furnace
    expect_slots 24 100 184 2
    set_energy 24 100 184 10000
    ctl container 24 100 184 modern_industrialization:iron_dust 1 >/dev/null
    ctl wait 120
    line=$(info 24 100 184)
    echo "  $line"
    ingot_count=$(slots 24 100 184 | jq '[.[] | select(.item == "minecraft:iron_ingot") | .count] | add // 0')
    echo "  iron_ingot count = $ingot_count"
    [ "$(energy_of "$line")" = $((10000 - ELECTRIC_FURNACE_FE)) ] \
        || fail "the electric furnace dust smelt did not cost exactly $ELECTRIC_FURNACE_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the electric furnace dust smelt did not finish: $line"
    [ "$ingot_count" = 1 ] || fail "the electric furnace dust smelt did not make exactly 1 iron_ingot: $line"
    has 24 100 184 modern_industrialization:iron_dust 0

    echo "== BN2: control — energy in the electric furnace, no input, nothing happens =="
    place 24 100 188 modern_industrialization:electric_furnace
    expect_slots 24 100 188 2
    set_energy 24 100 188 5000
    ctl wait 40
    expect_info 24 100 188 energy 5000
    expect_info 24 100 188 active none

    echo "== BP: slice 37's electrolyzer runs its salt row, and 2 salt dust make exactly 1 sodium_dust and 125 mB chlorine for exactly $ELECTROLYZER_SALT_FE FE =="
    # materials/electrolyzer/salt_electrolysis.json: eu 8, 400 ticks,
    # two salt dust to one certain sodium_dust and a certain 125 mB
    # chlorine fluid output, no fluid input -- exactly 3,200 EU, the
    # whole LV buffer, so a full 32,000 FE runs dry as it completes.
    for electrolyzer_item in modern_industrialization:electrolyzer modern_industrialization:salt_dust modern_industrialization:sodium_dust; do
        given=$(ctl give "$electrolyzer_item" 1)
        echo "  give(${electrolyzer_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${electrolyzer_item} failed: $given"
    done
    place 28 100 16 modern_industrialization:electrolyzer
    expect_slots 28 100 16 5
    set_energy 28 100 16 32000
    ctl container 28 100 16 modern_industrialization:salt_dust 2 >/dev/null
    ctl wait 440
    line=$(info 28 100 16)
    echo "  $line"
    sodium_count=$(slots 28 100 16 | jq '[.[] | select(.item == "modern_industrialization:sodium_dust") | .count] | add // 0')
    chlorine_mb=$(tank_of modern_industrialization:chlorine "$line")
    echo "  sodium_dust count = $sodium_count, chlorine = $chlorine_mb mB"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the salt to have made no sodium dust (selftest: must fail)"
        if [ "$sodium_count" = 1 ] && [ "$(energy_of "$line")" = 0 ]; then
            fail "SELFTEST flipped: the electrolyzer made 1 sodium_dust from 2 salt dust for exactly $ELECTROLYZER_SALT_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = 0 ] \
        || fail "the salt electrolysis did not cost exactly $ELECTROLYZER_SALT_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the salt electrolysis did not finish: $line"
    [ "$sodium_count" = 1 ] || fail "the salt electrolysis did not make exactly 1 sodium_dust: $line"
    [ "$chlorine_mb" = 125 ] || fail "the salt electrolysis did not make exactly 125 mB chlorine: $line"
    has 28 100 16 modern_industrialization:salt_dust 0

    echo "== BP2: slice 37's electrolyzer runs its water row, and 3,000 mB water make exactly 2,000 mB hydrogen and 1,000 mB oxygen for exactly $ELECTROLYZER_WATER_FE FE over two buffers =="
    # materials/electrolyzer/water.json: eu 8, 600 ticks, 3,000 mB
    # water to 2,000 mB hydrogen and 1,000 mB oxygen -- 4,800 EU
    # (48,000 FE), one and a half LV buffers. One full buffer runs 400
    # ticks (progress 666 permille) and stalls; the 16,000 FE refill
    # finishes it.
    place 28 100 20 modern_industrialization:electrolyzer
    expect_slots 28 100 20 5
    set_fluid 28 100 20 3000
    set_energy 28 100 20 32000
    ctl wait 440
    line=$(info 28 100 20)
    echo "  $line"
    echo "  after one buffer: readout FE = $(energy_of "$line") (expected 0), progress = $(progress_of "$line") (expected 666)"
    [ "$(energy_of "$line")" = 0 ] \
        || fail "the water row did not drain one full buffer: $line"
    [ "$(progress_of "$line")" = 666 ] \
        || fail "the water row did not reach 666 permille on one buffer: $line"
    set_energy 28 100 20 16000
    ctl wait 240
    line=$(info 28 100 20)
    echo "  $line"
    hydrogen_mb=$(tank_of modern_industrialization:hydrogen "$line")
    oxygen_mb=$(tank_of modern_industrialization:oxygen "$line")
    echo "  hydrogen = $hydrogen_mb mB, oxygen = $oxygen_mb mB"
    [ "$(energy_of "$line")" = 0 ] \
        || fail "the water row did not cost exactly $ELECTROLYZER_WATER_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the water row did not finish: $line"
    [ -z "$(tank_of minecraft:water "$line")" ] || fail "the water input was not consumed: $line"
    [ "$hydrogen_mb" = 2000 ] || fail "the water row did not make exactly 2,000 mB hydrogen: $line"
    [ "$oxygen_mb" = 1000 ] || fail "the water row did not make exactly 1,000 mB oxygen: $line"

    echo "== BP3: control — energy in the electrolyzer, no input, nothing happens =="
    place 28 100 24 modern_industrialization:electrolyzer
    expect_slots 28 100 24 5
    set_energy 28 100 24 5000
    ctl wait 40
    expect_info 28 100 24 energy 5000
    expect_info 28 100 24 active none

    echo "== BQ: slice 38's centrifuge runs its flint row, and 1 gravel makes exactly 2 flint for exactly $CENTRIFUGE_FLINT_FE FE =="
    # materials/centrifuge/flint.json: eu 8, 300 ticks, one gravel to two
    # certain flint -- exactly 2,400 EU; a full 32,000 FE buffer reads
    # 8,000 FE after the run.
    for centrifuge_item in modern_industrialization:centrifuge minecraft:gravel minecraft:flint modern_industrialization:ruby_dust modern_industrialization:neodymium_tiny_dust modern_industrialization:yttrium_dust modern_industrialization:yttrium_tiny_dust modern_industrialization:monazite_tiny_dust modern_industrialization:wax; do
        given=$(ctl give "$centrifuge_item" 1)
        echo "  give(${centrifuge_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${centrifuge_item} failed: $given"
    done
    place 28 100 28 modern_industrialization:centrifuge
    expect_slots 28 100 28 5
    set_energy 28 100 28 32000
    ctl container 28 100 28 minecraft:gravel 1 >/dev/null
    ctl wait 340
    line=$(info 28 100 28)
    echo "  $line"
    flint_count=$(slots 28 100 28 | jq '[.[] | select(.item == "minecraft:flint") | .count] | add // 0')
    echo "  flint count = $flint_count, readout FE = $(energy_of "$line") (expected $((32000 - CENTRIFUGE_FLINT_FE)))"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the gravel to have made no flint (selftest: must fail)"
        if [ "$flint_count" = 2 ] && [ "$(energy_of "$line")" = $((32000 - CENTRIFUGE_FLINT_FE)) ]; then
            fail "SELFTEST flipped: the centrifuge made 2 flint from gravel for exactly $CENTRIFUGE_FLINT_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((32000 - CENTRIFUGE_FLINT_FE)) ] \
        || fail "the flint row did not cost exactly $CENTRIFUGE_FLINT_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the flint row did not finish: $line"
    [ "$flint_count" = 2 ] || fail "the flint row did not make exactly 2 flint: $line"
    has 28 100 28 minecraft:gravel 0

    echo "== BQ2: slice 38's centrifuge runs its wax row, and 200 mB naphtha make exactly 1 wax and 150 mB lubricant for exactly $CENTRIFUGE_WAX_FE FE =="
    # materials/centrifuge/wax.json: eu 8, 200 ticks, 200 mB naphtha to
    # 150 mB lubricant and one certain wax -- 1,600 EU, half the buffer.
    place 28 100 32 modern_industrialization:centrifuge
    expect_slots 28 100 32 5
    set_fluid 28 100 32 200
    set_energy 28 100 32 32000
    ctl wait 240
    line=$(info 28 100 32)
    echo "  $line"
    wax_count=$(slots 28 100 32 | jq '[.[] | select(.item == "modern_industrialization:wax") | .count] | add // 0')
    lubricant_mb=$(tank_of modern_industrialization:lubricant "$line")
    echo "  wax count = $wax_count, lubricant = $lubricant_mb mB"
    [ "$(energy_of "$line")" = $((32000 - CENTRIFUGE_WAX_FE)) ] \
        || fail "the wax row did not cost exactly $CENTRIFUGE_WAX_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the wax row did not finish: $line"
    [ "$wax_count" = 1 ] || fail "the wax row did not make exactly 1 wax: $line"
    [ "$lubricant_mb" = 150 ] || fail "the wax row did not make exactly 150 mB lubricant: $line"
    [ -z "$(tank_of modern_industrialization:naphtha "$line")" ] || fail "the naphtha input was not consumed: $line"

    echo "== BQ3: control — energy in the centrifuge, no input, nothing happens =="
    place 28 100 36 modern_industrialization:centrifuge
    expect_slots 28 100 36 5
    set_energy 28 100 36 5000
    ctl wait 40
    expect_info 28 100 36 energy 5000
    expect_info 28 100 36 active none

    echo "== BR: slice 39's distillery runs its ethanol row over two buffers, and 1,000 mB sugar solution make exactly 10 mB ethanol for exactly $DISTILLERY_ETHANOL_FE FE =="
    # oil/distillation/ethanol_from_sugar.json: eu 8, 800 ticks, 1,000 mB
    # sugar solution to 10 mB ethanol -- exactly 6,400 EU, two full
    # 32,000 FE buffers. One buffer is 3,200 EU = 500 permille of the row.
    place 28 100 40 modern_industrialization:distillery
    set_fluid 28 100 40 1000
    set_energy 28 100 40 32000
    ctl wait 450
    line=$(info 28 100 40)
    echo "  $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the first buffer was not spent: $line"
    [ "$(progress_of "$line")" = 500 ] || fail "the ethanol row did not stall at 500 permille after one buffer: $line"
    set_energy 28 100 40 32000
    ctl wait 450
    line=$(info 28 100 40)
    echo "  $line"
    ethanol_mb=$(tank_of modern_industrialization:ethanol "$line")
    echo "  ethanol = $ethanol_mb mB"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the sugar solution to have made no ethanol (selftest: must fail)"
        if [ "$ethanol_mb" = 10 ] && [ "$(energy_of "$line")" = 0 ]; then
            fail "SELFTEST flipped: the distillery made 10 mB ethanol from sugar solution for exactly $DISTILLERY_ETHANOL_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = 0 ] || fail "the ethanol row did not cost exactly $DISTILLERY_ETHANOL_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the ethanol row did not finish: $line"
    [ "$ethanol_mb" = 10 ] || fail "the ethanol row did not make exactly 10 mB ethanol: $line"
    [ -z "$(tank_of modern_industrialization:sugar_solution "$line")" ] || fail "the sugar solution input was not consumed: $line"

    echo "== BR2: control — energy in the distillery, no input, nothing happens =="
    place 28 100 44 modern_industrialization:distillery
    set_energy 28 100 44 5000
    ctl wait 40
    expect_info 28 100 44 energy 5000
    expect_info 28 100 44 active none

    echo "== BS: slice 40's chemical reactor runs its sulfuric acid row on one full buffer, and sulfur dust + 200 mB oxygen + 200 mB water make exactly 500 mB sulfuric acid for exactly $CHEMICAL_REACTOR_SULFURIC_FE FE =="
    # materials/chemical_reactor/sulfuric_acid.json: eu 16, 200 ticks,
    # one sulfur dust, 200 mB oxygen and 200 mB water in, 500 mB sulfuric
    # acid out -- exactly 3,200 EU, one full 32,000 FE buffer at 16 EU/t.
    given=$(ctl give modern_industrialization:sulfur_dust 1)
    echo "  give(sulfur_dust) = $given"
    jq -e '.ok == true' <<<"$given" >/dev/null || fail "give sulfur_dust failed: $given"
    place 28 100 48 modern_industrialization:chemical_reactor
    expect_slots 28 100 48 6
    set_fluid 28 100 48 200 0 modern_industrialization:oxygen
    set_fluid 28 100 48 200 1 minecraft:water
    set_energy 28 100 48 32000
    ctl container 28 100 48 modern_industrialization:sulfur_dust 1 >/dev/null
    ctl wait 220
    line=$(info 28 100 48)
    echo "  $line"
    sulfuric_mb=$(tank_of modern_industrialization:sulfuric_acid "$line")
    echo "  sulfuric acid = $sulfuric_mb mB"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the sulfur dust to have made no sulfuric acid (selftest: must fail)"
        if [ "$sulfuric_mb" = 500 ] && [ "$(energy_of "$line")" = 0 ]; then
            fail "SELFTEST flipped: the chemical reactor made 500 mB sulfuric acid from sulfur dust for exactly $CHEMICAL_REACTOR_SULFURIC_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = 0 ] \
        || fail "the sulfuric acid row did not cost exactly $CHEMICAL_REACTOR_SULFURIC_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the sulfuric acid row did not finish: $line"
    [ "$sulfuric_mb" = 500 ] || fail "the sulfuric acid row did not make exactly 500 mB sulfuric acid: $line"
    [ -z "$(tank_of modern_industrialization:oxygen "$line")" ] || fail "the oxygen input was not consumed: $line"
    [ -z "$(tank_of minecraft:water "$line")" ] || fail "the water input was not consumed: $line"
    has 28 100 48 modern_industrialization:sulfur_dust 0

    echo "== BS2: slice 40's chemical reactor runs its random access memory row over two buffers, and 3 item + 2 fluid inputs make exactly 2 random_access_memory for exactly $CHEMICAL_REACTOR_RAM_FE FE =="
    # electric_age/component/chemical_reactor/random_acces_memory.json:
    # eu 12, 400 ticks, 4,800 EU -- one and a half buffers, so one full
    # buffer stalls at 666 permille and 16,000 FE finish it.
    for ram_item in modern_industrialization:silicon_wafer modern_industrialization:antimony_dust modern_industrialization:aluminum_dust modern_industrialization:random_access_memory; do
        given=$(ctl give "$ram_item" 1)
        echo "  give(${ram_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${ram_item} failed: $given"
    done
    place 28 100 52 modern_industrialization:chemical_reactor
    expect_slots 28 100 52 6
    set_fluid 28 100 52 250 0 modern_industrialization:argon
    set_fluid 28 100 52 500 1 modern_industrialization:styrene_butadiene_rubber
    set_energy 28 100 52 32000
    ctl container 28 100 52 modern_industrialization:silicon_wafer 1 >/dev/null
    ctl container 28 100 52 modern_industrialization:antimony_dust 1 >/dev/null
    ctl container 28 100 52 modern_industrialization:aluminum_dust 1 >/dev/null
    ctl wait 300
    line=$(info 28 100 52)
    echo "  $line"
    [ "$(energy_of "$line")" = 0 ] || fail "the first buffer was not spent: $line"
    [ "$(progress_of "$line")" = 666 ] \
        || fail "the random access memory row did not stall at 666 permille after one buffer: $line"
    set_energy 28 100 52 16000
    ctl wait 160
    line=$(info 28 100 52)
    echo "  $line"
    ram_count=$(slots 28 100 52 | jq '[.[] | select(.item == "modern_industrialization:random_access_memory") | .count] | add // 0')
    echo "  random_access_memory count = $ram_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the wafer row to have made no random access memory (selftest: must fail)"
        if [ "$ram_count" = 2 ] && [ "$(energy_of "$line")" = 0 ]; then
            fail "SELFTEST flipped: the chemical reactor made 2 random_access_memory from 3 item and 2 fluid inputs for exactly $CHEMICAL_REACTOR_RAM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = 0 ] \
        || fail "the random access memory row did not cost exactly $CHEMICAL_REACTOR_RAM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the random access memory row did not finish: $line"
    [ "$ram_count" = 2 ] || fail "the random access memory row did not make exactly 2 random_access_memory: $line"
    has 28 100 52 modern_industrialization:silicon_wafer 0
    has 28 100 52 modern_industrialization:antimony_dust 0
    has 28 100 52 modern_industrialization:aluminum_dust 0

    echo "== BS3: control — energy in the chemical reactor, no input, nothing happens =="
    place 28 100 56 modern_industrialization:chemical_reactor
    expect_slots 28 100 56 6
    set_energy 28 100 56 5000
    ctl wait 40
    expect_info 28 100 56 energy 5000
    expect_info 28 100 56 active none

    echo "== BT: slice 41's assembler runs its aluminum gear row, and 4 aluminum plates + 1 aluminum ring + 100 mB soldering alloy make exactly 2 aluminum_gear for exactly $ASSEMBLER_GEAR_FE FE =="
    # materials/aluminum/assembler/gear.json: eu 2, 200 ticks, 400 EU --
    # 4,000 FE at the LV 8 EU/t base rate (50 ticks). The fluid input is
    # required: the first wait runs without it and must take nothing.
    for assembler_item in modern_industrialization:aluminum_plate modern_industrialization:aluminum_ring modern_industrialization:aluminum_gear; do
        given=$(ctl give "$assembler_item" 1)
        echo "  give(${assembler_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${assembler_item} failed: $given"
    done
    place 28 100 60 modern_industrialization:assembler
    expect_slots 28 100 60 12
    set_energy 28 100 60 32000
    ctl container 28 100 60 modern_industrialization:aluminum_plate 4 >/dev/null
    ctl container 28 100 60 modern_industrialization:aluminum_ring 1 >/dev/null
    ctl wait 60
    line=$(info 28 100 60)
    echo "  $line"
    [ "$(energy_of "$line")" = 32000 ] || fail "the gear row started without its soldering alloy: $line"
    has 28 100 60 modern_industrialization:aluminum_plate 4
    set_fluid 28 100 60 100 0 modern_industrialization:soldering_alloy
    ctl wait 80
    line=$(info 28 100 60)
    echo "  $line"
    gear_count=$(slots 28 100 60 | jq '[.[] | select(.item == "modern_industrialization:aluminum_gear") | .count] | add // 0')
    echo "  aluminum_gear count = $gear_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the plates to have made no aluminum gear (selftest: must fail)"
        if [ "$gear_count" = 2 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_GEAR_FE)) ]; then
            fail "SELFTEST flipped: the assembler made 2 aluminum_gear from 4 plates and a ring for exactly $ASSEMBLER_GEAR_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_GEAR_FE)) ] \
        || fail "the gear row did not cost exactly $ASSEMBLER_GEAR_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the gear row did not finish: $line"
    [ "$gear_count" = 2 ] || fail "the gear row did not make exactly 2 aluminum_gear: $line"
    has 28 100 60 modern_industrialization:aluminum_plate 0
    has 28 100 60 modern_industrialization:aluminum_ring 0
    [ -z "$(tank_of modern_industrialization:soldering_alloy "$line")" ] \
        || fail "the soldering alloy input was not consumed: $line"

    echo "== BT2: slice 41's assembler runs its vanilla blast furnace row, and 1 furnace + 5 steel plates + 3 smooth stone make exactly 2 blast_furnace for exactly $ASSEMBLER_BLAST_FURNACE_FE FE =="
    # assembler_generated/vanilla_recipes/blast_furnace.json: eu 8, 200
    # ticks, 1,600 EU -- 16,000 FE, half a buffer.
    place 28 100 64 modern_industrialization:assembler
    expect_slots 28 100 64 12
    set_energy 28 100 64 32000
    ctl container 28 100 64 minecraft:furnace 1 >/dev/null
    ctl container 28 100 64 modern_industrialization:steel_plate 5 >/dev/null
    ctl container 28 100 64 minecraft:smooth_stone 3 >/dev/null
    ctl wait 220
    line=$(info 28 100 64)
    echo "  $line"
    blast_furnace_count=$(slots 28 100 64 | jq '[.[] | select(.item == "minecraft:blast_furnace") | .count] | add // 0')
    echo "  blast_furnace count = $blast_furnace_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the inputs to have made no blast furnace (selftest: must fail)"
        if [ "$blast_furnace_count" = 2 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BLAST_FURNACE_FE)) ]; then
            fail "SELFTEST flipped: the assembler made 2 blast_furnace from a furnace, plates and stone for exactly $ASSEMBLER_BLAST_FURNACE_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_BLAST_FURNACE_FE)) ] \
        || fail "the blast furnace row did not cost exactly $ASSEMBLER_BLAST_FURNACE_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the blast furnace row did not finish: $line"
    [ "$blast_furnace_count" = 2 ] || fail "the blast furnace row did not make exactly 2 blast_furnace: $line"
    has 28 100 64 minecraft:furnace 0
    has 28 100 64 modern_industrialization:steel_plate 0
    has 28 100 64 minecraft:smooth_stone 0

    echo "== BT3: control — energy in the assembler, no input, nothing happens =="
    place 28 100 68 modern_industrialization:assembler
    expect_slots 28 100 68 12
    set_energy 28 100 68 5000
    ctl wait 40
    expect_info 28 100 68 energy 5000
    expect_info 28 100 68 active none

    echo "== BU: slices 42-51's machine components are give-accepted and the new blocks place and read back =="
    for component_item in modern_industrialization:basic_machine_hull modern_industrialization:tin_cable modern_industrialization:electrum_cable modern_industrialization:aluminum_cable modern_industrialization:analog_circuit modern_industrialization:motor modern_industrialization:electronic_circuit modern_industrialization:fluid_pipe modern_industrialization:white_fluid_pipe modern_industrialization:turbo_machine_hull modern_industrialization:advanced_machine_hull modern_industrialization:steel_machine_casing modern_industrialization:highly_advanced_machine_hull modern_industrialization:bronze_machine_casing modern_industrialization:advanced_pump modern_industrialization:annealed_copper_cable modern_industrialization:large_motor modern_industrialization:large_pump modern_industrialization:processing_unit modern_industrialization:robot_arm modern_industrialization:advanced_motor modern_industrialization:digital_circuit modern_industrialization:pump modern_industrialization:superconductor_cable modern_industrialization:quantum_circuit modern_industrialization:blastproof_alloy_curved_plate modern_industrialization:item_pipe modern_industrialization:white_item_pipe modern_industrialization:conveyor modern_industrialization:diode modern_industrialization:large_advanced_pump modern_industrialization:resistor modern_industrialization:analog_circuit_board modern_industrialization:electronic_circuit_board modern_industrialization:electrum_fine_wire modern_industrialization:large_advanced_motor modern_industrialization:transistor modern_industrialization:cadmium_battery modern_industrialization:digital_circuit_board modern_industrialization:inductor modern_industrialization:invar_rotary_blade modern_industrialization:op_amp modern_industrialization:piston modern_industrialization:plutonium_battery modern_industrialization:processing_unit_board modern_industrialization:redstone_battery modern_industrialization:silicon_battery modern_industrialization:small_heat_exchanger modern_industrialization:and_gate modern_industrialization:arithmetic_logic_unit modern_industrialization:superconductor_coil modern_industrialization:titanium_tank modern_industrialization:capacitor modern_industrialization:cooling_cell modern_industrialization:not_gate modern_industrialization:or_gate modern_industrialization:quantum_circuit_board modern_industrialization:rubber_sheet modern_industrialization:singularity modern_industrialization:sodium_battery modern_industrialization:cupronickel_cable modern_industrialization:kanthal_cable modern_industrialization:basic_upgrade modern_industrialization:advanced_upgrade modern_industrialization:highly_advanced_upgrade modern_industrialization:turbo_upgrade modern_industrialization:quantum_upgrade modern_industrialization:memory_management_unit modern_industrialization:qubit modern_industrialization:cadmium_control_rod modern_industrialization:large_heat_exchanger modern_industrialization:copper_cable modern_industrialization:platinum_cable modern_industrialization:silver_cable modern_industrialization:nuclear_alloy_large_plate modern_industrialization:air_intake modern_industrialization:aluminum_drill modern_industrialization:forge_hammer modern_industrialization:advanced_item_input_hatch modern_industrialization:advanced_fluid_input_hatch modern_industrialization:turbo_item_input_hatch modern_industrialization:turbo_fluid_input_hatch modern_industrialization:highly_advanced_item_input_hatch modern_industrialization:highly_advanced_fluid_input_hatch modern_industrialization:bronze_boiler modern_industrialization:large_steam_boiler modern_industrialization:advanced_large_steam_boiler modern_industrialization:high_pressure_large_steam_boiler modern_industrialization:hv_steam_turbine modern_industrialization:hv_diesel_generator modern_industrialization:steam_quarry modern_industrialization:nuclear_alloy_plate modern_industrialization:portable_storage_unit modern_industrialization:bronze_drill modern_industrialization:steel_drill modern_industrialization:copper_drill modern_industrialization:gold_drill modern_industrialization:titanium_drill modern_industrialization:stainless_steel_drill modern_industrialization:me_wire modern_industrialization:white_me_wire modern_industrialization:light_gray_me_wire modern_industrialization:gray_me_wire modern_industrialization:black_me_wire modern_industrialization:brown_me_wire modern_industrialization:red_me_wire modern_industrialization:orange_me_wire modern_industrialization:yellow_me_wire modern_industrialization:lime_me_wire modern_industrialization:green_me_wire modern_industrialization:cyan_me_wire modern_industrialization:light_blue_me_wire modern_industrialization:blue_me_wire modern_industrialization:purple_me_wire modern_industrialization:magenta_me_wire modern_industrialization:pink_me_wire modern_industrialization:steel_furnace modern_industrialization:bronze_water_pump modern_industrialization:electric_water_pump modern_industrialization:electric_quarry modern_industrialization:distillation_tower modern_industrialization:heat_exchanger modern_industrialization:vacuum_freezer modern_industrialization:electric_blast_furnace modern_industrialization:fusion_reactor modern_industrialization:large_steam_turbine modern_industrialization:large_diesel_generator modern_industrialization:plasma_turbine modern_industrialization:pressurizer modern_industrialization:nuclear_reactor modern_industrialization:oil_drilling_rig modern_industrialization:polarizer modern_industrialization:replicator modern_industrialization:configurable_chest modern_industrialization:trash_can modern_industrialization:lv_steam_turbine modern_industrialization:mv_steam_turbine modern_industrialization:lv_diesel_generator modern_industrialization:mv_diesel_generator modern_industrialization:lv_mv_transformer modern_industrialization:lv_storage_unit modern_industrialization:uranium_fuel_rod modern_industrialization:le_uranium_fuel_rod modern_industrialization:he_uranium_fuel_rod modern_industrialization:le_mox_fuel_rod modern_industrialization:he_mox_fuel_rod modern_industrialization:blastproof_alloy_plate modern_industrialization:copper_fine_wire modern_industrialization:platinum_fine_wire modern_industrialization:blastproof_alloy_large_plate modern_industrialization:ultradense_metal_ball modern_industrialization:overdrive_module modern_industrialization:redstone_control_module modern_industrialization:steel_upgrade; do
        given=$(ctl give "$component_item" 1)
        echo "  give(${component_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${component_item} failed: $given"
    done
    place 28 100 72 modern_industrialization:basic_machine_hull
    place 28 100 60 modern_industrialization:turbo_machine_hull
    place 28 100 64 modern_industrialization:advanced_machine_hull
    place 28 100 68 modern_industrialization:steel_machine_casing
    place 28 100 96 modern_industrialization:highly_advanced_machine_hull
    place 28 100 100 modern_industrialization:bronze_machine_casing
    place 28 100 124 modern_industrialization:quantum_machine_hull
    place 28 100 128 modern_industrialization:fire_clay_bricks
    place 28 100 132 modern_industrialization:steel_tank
    place 28 100 136 modern_industrialization:bronze_tank
    place 28 100 140 modern_industrialization:aluminum_tank
    place 28 100 144 modern_industrialization:superconductor_coil
    place 28 100 148 modern_industrialization:titanium_tank
    place 28 100 152 modern_industrialization:clean_stainless_steel_machine_casing
    place 28 100 156 modern_industrialization:plasma_handling_iridium_machine_casing
    place 28 100 160 modern_industrialization:stainless_steel_tank
    place 28 100 164 modern_industrialization:advanced_machine_casing
    place 28 100 168 modern_industrialization:highly_advanced_machine_casing
    place 28 100 172 modern_industrialization:quantum_machine_casing
    place 28 100 176 modern_industrialization:turbo_machine_casing
    # Inside the loaded chunk radius: the arena's player sits at (0.5, 100, 3.5)
    # with render distance 12, so a z past ~220 is in an unloaded chunk and the
    # setblock write is lost (measured: z=224 read back air, z=220 held).
    place 36 100 60 modern_industrialization:fusion_chamber
    place 36 100 64 modern_industrialization:frostproof_machine_casing
    place 36 100 68 modern_industrialization:heatproof_machine_casing
    place 36 100 72 modern_industrialization:nuclear_casing
    place 36 100 76 modern_industrialization:solid_titanium_machine_casing
    place 36 100 80 modern_industrialization:stainless_steel_machine_casing_pipe
    place 36 100 84 modern_industrialization:titanium_machine_casing_pipe
    place 36 100 88 modern_industrialization:titanium_barrel
    place 36 100 92 modern_industrialization:forge_hammer
    place 36 100 96 modern_industrialization:advanced_item_input_hatch
    place 36 100 100 modern_industrialization:advanced_fluid_input_hatch
    place 36 100 104 modern_industrialization:turbo_item_input_hatch
    place 36 100 108 modern_industrialization:turbo_fluid_input_hatch
    place 36 100 112 modern_industrialization:highly_advanced_item_input_hatch
    place 36 100 116 modern_industrialization:highly_advanced_fluid_input_hatch
    place 36 100 120 modern_industrialization:bronze_boiler
    place 36 100 124 modern_industrialization:large_steam_boiler
    place 36 100 128 modern_industrialization:advanced_large_steam_boiler
    place 36 100 132 modern_industrialization:high_pressure_large_steam_boiler
    place 36 100 136 modern_industrialization:hv_steam_turbine
    place 36 100 140 modern_industrialization:hv_diesel_generator
    place 36 100 144 modern_industrialization:steam_quarry
    place 36 100 148 modern_industrialization:nuclear_alloy_machine_casing_pipe
    place 36 100 152 modern_industrialization:nuclear_item_hatch
    place 36 100 156 modern_industrialization:nuclear_fluid_hatch
    # Slice 54's blocks, the same read-back check on a second row.
    place 32 100 60 modern_industrialization:steel_boiler
    place 32 100 64 modern_industrialization:high_pressure_advanced_large_steam_boiler
    place 32 100 68 modern_industrialization:steel_item_input_hatch
    place 32 100 72 modern_industrialization:steel_fluid_input_hatch
    place 32 100 76 modern_industrialization:steel_item_output_hatch
    place 32 100 80 modern_industrialization:steel_fluid_output_hatch
    place 32 100 84 modern_industrialization:advanced_item_output_hatch
    place 32 100 88 modern_industrialization:advanced_fluid_output_hatch
    place 32 100 92 modern_industrialization:turbo_item_output_hatch
    place 32 100 96 modern_industrialization:turbo_fluid_output_hatch
    place 32 100 100 modern_industrialization:highly_advanced_item_output_hatch
    place 32 100 104 modern_industrialization:highly_advanced_fluid_output_hatch
    place 32 100 108 modern_industrialization:mv_lv_transformer
    place 32 100 112 modern_industrialization:mv_hv_transformer
    place 32 100 116 modern_industrialization:hv_mv_transformer
    place 32 100 120 modern_industrialization:hv_ev_transformer
    place 32 100 124 modern_industrialization:ev_hv_transformer
    place 32 100 128 modern_industrialization:ev_superconductor_transformer
    place 32 100 132 modern_industrialization:superconductor_ev_transformer
    place 32 100 136 modern_industrialization:mv_storage_unit
    place 32 100 140 modern_industrialization:hv_storage_unit
    place 32 100 144 modern_industrialization:ev_storage_unit
    place 32 100 148 modern_industrialization:superconductor_storage_unit
    place 32 100 152 modern_industrialization:iron_tank
    place 32 100 156 modern_industrialization:quantum_tank
    place 32 100 160 modern_industrialization:large_tank
    place 32 100 164 modern_industrialization:configurable_tank
    place 32 100 168 modern_industrialization:bronze_barrel
    place 32 100 172 modern_industrialization:steel_barrel
    place 32 100 176 modern_industrialization:aluminum_barrel
    place 32 100 180 modern_industrialization:stainless_steel_barrel
    place 32 100 184 modern_industrialization:quantum_barrel
    place 32 100 188 modern_industrialization:iron_barrel
    # Slice 55's machine-loader machines, the same read-back check on a third row.
    place 40 100 60 modern_industrialization:steel_furnace
    place 40 100 64 modern_industrialization:bronze_water_pump
    place 40 100 68 modern_industrialization:electric_water_pump
    place 40 100 72 modern_industrialization:electric_quarry
    place 40 100 76 modern_industrialization:distillation_tower
    place 40 100 80 modern_industrialization:heat_exchanger
    place 40 100 84 modern_industrialization:vacuum_freezer
    place 40 100 88 modern_industrialization:electric_blast_furnace
    place 40 100 92 modern_industrialization:fusion_reactor
    place 40 100 96 modern_industrialization:large_steam_turbine
    place 40 100 100 modern_industrialization:large_diesel_generator
    place 40 100 104 modern_industrialization:plasma_turbine
    place 40 100 108 modern_industrialization:pressurizer
    place 40 100 112 modern_industrialization:nuclear_reactor
    place 40 100 116 modern_industrialization:oil_drilling_rig
    place 40 100 120 modern_industrialization:polarizer
    place 40 100 124 modern_industrialization:replicator
    place 40 100 128 modern_industrialization:configurable_chest
    place 40 100 132 modern_industrialization:trash_can
    place 40 100 136 modern_industrialization:lv_steam_turbine
    place 40 100 140 modern_industrialization:mv_steam_turbine
    place 40 100 144 modern_industrialization:lv_diesel_generator
    place 40 100 148 modern_industrialization:mv_diesel_generator
    place 40 100 152 modern_industrialization:lv_mv_transformer
    place 40 100 156 modern_industrialization:lv_storage_unit
    # Slice 59's blocks, the same read-back check on the same row.
    place 40 100 160 modern_industrialization:bronze_machine_casing_pipe
    place 40 100 164 modern_industrialization:steel_machine_casing_pipe
    place 40 100 168 modern_industrialization:blastproof_casing
    # Slice 60's blocks, the same read-back check on the same row.
    place 40 100 172 modern_industrialization:iridium_machine_casing_pipe
    place 40 100 176 modern_industrialization:steel_block
    # Slice 62's blocks, the same read-back check on the same row.
    place 40 100 180 modern_industrialization:implosion_compressor
    place 40 100 184 modern_industrialization:large_tank_hatch
    place 40 100 188 modern_industrialization:industrial_tnt
    place 40 100 192 modern_industrialization:nuke

    echo "== BU2: slice 42's aluminum cable row runs, and 3 aluminum wires + 30 mB synthetic rubber make exactly 3 aluminum cables for exactly $ASSEMBLER_CABLE_FE FE =="
    # materials/aluminum/assembler/cable_synthetic_rubber.json: eu 2 x 200
    # ticks = 400 EU -- 4,000 FE at the LV 8 EU/t base rate (50 ticks). The
    # rubber is required: the first wait runs without it and must take nothing.
    place 28 100 76 modern_industrialization:assembler
    expect_slots 28 100 76 12
    set_energy 28 100 76 32000
    ctl container 28 100 76 modern_industrialization:aluminum_wire 3 >/dev/null
    ctl wait 60
    line=$(info 28 100 76)
    echo "  $line"
    [ "$(energy_of "$line")" = 32000 ] || fail "the cable row started without its rubber: $line"
    has 28 100 76 modern_industrialization:aluminum_wire 3
    set_fluid 28 100 76 30 0 modern_industrialization:synthetic_rubber
    ctl wait 80
    line=$(info 28 100 76)
    echo "  $line"
    cable_count=$(slots 28 100 76 | jq '[.[] | select(.item == "modern_industrialization:aluminum_cable") | .count] | add // 0')
    echo "  aluminum_cable count = $cable_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the wires to have made no aluminum cable (selftest: must fail)"
        if [ "$cable_count" = 3 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_CABLE_FE)) ]; then
            fail "SELFTEST flipped: the assembler made 3 aluminum_cable from 3 wires and 30 mB of rubber for exactly $ASSEMBLER_CABLE_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_CABLE_FE)) ] \
        || fail "the cable row did not cost exactly $ASSEMBLER_CABLE_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the cable row did not finish: $line"
    [ "$cable_count" = 3 ] || fail "the cable row did not make exactly 3 aluminum_cable: $line"
    has 28 100 76 modern_industrialization:aluminum_wire 0
    [ -z "$(tank_of modern_industrialization:synthetic_rubber "$line")" ] \
        || fail "the synthetic rubber input was not consumed: $line"

    echo "== BU3: slice 42's LV energy input hatch row runs, and 1 basic machine hull + 1 tin cable make exactly 1 lv_energy_input_hatch for exactly $ASSEMBLER_HATCH_FE FE =="
    # hatches/basic/assembler/energy_input_hatch.json: eu 8 x 200 ticks =
    # 1,600 EU -- 16,000 FE, half a buffer. The cable is required: the first
    # wait runs with the hull alone and must take nothing.
    place 28 100 80 modern_industrialization:assembler
    expect_slots 28 100 80 12
    set_energy 28 100 80 32000
    ctl container 28 100 80 modern_industrialization:basic_machine_hull 1 >/dev/null
    ctl wait 220
    line=$(info 28 100 80)
    echo "  $line"
    [ "$(energy_of "$line")" = 32000 ] || fail "the hatch row started without its tin cable: $line"
    has 28 100 80 modern_industrialization:basic_machine_hull 1
    ctl container 28 100 80 modern_industrialization:tin_cable 1 >/dev/null
    ctl wait 220
    line=$(info 28 100 80)
    echo "  $line"
    hatch_count=$(slots 28 100 80 | jq '[.[] | select(.item == "modern_industrialization:lv_energy_input_hatch") | .count] | add // 0')
    echo "  lv_energy_input_hatch count = $hatch_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the hull and cable to have made no LV energy input hatch (selftest: must fail)"
        if [ "$hatch_count" = 1 ] && [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_HATCH_FE)) ]; then
            fail "SELFTEST flipped: the assembler made 1 lv_energy_input_hatch from a hull and a tin cable for exactly $ASSEMBLER_HATCH_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((32000 - ASSEMBLER_HATCH_FE)) ] \
        || fail "the hatch row did not cost exactly $ASSEMBLER_HATCH_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the hatch row did not finish: $line"
    [ "$hatch_count" = 1 ] || fail "the hatch row did not make exactly 1 lv_energy_input_hatch: $line"
    has 28 100 80 modern_industrialization:basic_machine_hull 0
    has 28 100 80 modern_industrialization:tin_cable 0

    echo "== BU4: control — energy in the assembler, no input, nothing happens =="
    place 28 100 84 modern_industrialization:assembler
    expect_slots 28 100 84 12
    set_energy 28 100 84 5000
    ctl wait 40
    expect_info 28 100 84 energy 5000
    expect_info 28 100 84 active none

    machine_component_legs

    echo "== AR: slice 26's coke gem row runs, and coke makes exactly 1 coke_dust for exactly $REMNANT_FE FE =="
    # The jar's 6 remaining non-compat macerator files (all eu 2,
    # 100 ticks, one certain output entry): the coke and lignite
    # gem rows read the MI gem items, the other four read tags.
    # Every new input and output item must be give-accepted; the
    # tag members are give-accepted in leg AT below.
    for remnant_item in modern_industrialization:coke modern_industrialization:coke_dust modern_industrialization:lignite_coal modern_industrialization:lignite_coal_dust modern_industrialization:brick_dust modern_industrialization:wood_pulp modern_industrialization:lapis_dust minecraft:blue_dye minecraft:string; do
        given=$(ctl give "$remnant_item" 1)
        echo "  give(${remnant_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${remnant_item} failed: $given"
    done
    # materials/coke/macerator/gem.json: eu 2, 100 ticks, one coke
    # to one certain coke_dust -- exactly 200 EU, so 10,000 FE in
    # reads 8,000 FE after the run (200 EU at the LV tier's 8 EU/t
    # is 25 ticks, inside the 60-tick wait).
    place 24 100 80 modern_industrialization:electric_macerator
    expect_slots 24 100 80 5
    set_energy 24 100 80 10000
    ctl container 24 100 80 modern_industrialization:coke 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 80)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - REMNANT_FE)))"
    coke_dust_count=$(slots 24 100 80 | jq '[.[] | select(.item == "modern_industrialization:coke_dust") | .count] | add // 0')
    echo "  coke_dust count = $coke_dust_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the coke to have made no coke dust (selftest: must fail)"
        if [ "$coke_dust_count" = 1 ] && [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 1 coke_dust from coke for exactly $REMNANT_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ] \
        || fail "the coke gem run did not cost exactly $REMNANT_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the coke gem run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the coke gem run did not end: $line"
    [ "$coke_dust_count" = 1 ] || fail "the coke gem run did not make exactly 1 coke_dust: $line"
    has 24 100 80 modern_industrialization:coke 0

    echo "== AS: slice 26's lignite gem row runs, and lignite coal makes exactly 1 lignite_coal_dust for exactly $REMNANT_FE FE =="
    # materials/lignite_coal/macerator/gem.json: eu 2, 100 ticks,
    # one lignite_coal to one certain lignite_coal_dust -- the same
    # 200 EU, so 10,000 FE in reads 8,000 FE after the run.
    place 24 100 84 modern_industrialization:electric_macerator
    expect_slots 24 100 84 5
    set_energy 24 100 84 10000
    ctl container 24 100 84 modern_industrialization:lignite_coal 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 84)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - REMNANT_FE)))"
    lignite_dust_count=$(slots 24 100 84 | jq '[.[] | select(.item == "modern_industrialization:lignite_coal_dust") | .count] | add // 0')
    echo "  lignite_coal_dust count = $lignite_dust_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the lignite coal to have made no lignite coal dust (selftest: must fail)"
        if [ "$lignite_dust_count" = 1 ] && [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 1 lignite_coal_dust from lignite coal for exactly $REMNANT_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ] \
        || fail "the lignite gem run did not cost exactly $REMNANT_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the lignite gem run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the lignite gem run did not end: $line"
    [ "$lignite_dust_count" = 1 ] || fail "the lignite gem run did not make exactly 1 lignite_coal_dust: $line"
    has 24 100 84 modern_industrialization:lignite_coal 0

    echo "== AT: slice 26's tag-input rows run, one named member of each tag, each for exactly $REMNANT_FE FE =="
    # materials/macerator/brick_dust_from_terracotta.json reads
    # #minecraft:terracotta (17 members in the 26.3 prepared tag),
    # materials/macerator/wood_pulp.json reads #minecraft:logs (48
    # members resolved through logs_that_burn, crimson_stems and
    # warped_stems in the prepared tag),
    # vanilla_recipes/macerator/blue_dye1.json reads #c:dusts/lapis
    # (this port's lapis_dust alone, as the jar's tag) and
    # vanilla_recipes/macerator/strings.json reads
    # #minecraft:wool (16 members). Every member is give-accepted,
    # then one named member of each tag runs.
    for tag_item in terracotta white_terracotta orange_terracotta magenta_terracotta light_blue_terracotta yellow_terracotta lime_terracotta pink_terracotta gray_terracotta light_gray_terracotta cyan_terracotta purple_terracotta blue_terracotta brown_terracotta green_terracotta red_terracotta black_terracotta; do
        given=$(ctl give "minecraft:${tag_item}" 1)
        echo "  give(${tag_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${tag_item} failed: $given"
    done
    for tag_item in oak_log dark_oak_log dark_oak_wood stripped_dark_oak_log stripped_dark_oak_wood pale_oak_log pale_oak_wood stripped_pale_oak_log stripped_pale_oak_wood oak_wood stripped_oak_log stripped_oak_wood acacia_log acacia_wood stripped_acacia_log stripped_acacia_wood birch_log birch_wood stripped_birch_log stripped_birch_wood jungle_log jungle_wood stripped_jungle_log stripped_jungle_wood spruce_log spruce_wood stripped_spruce_log stripped_spruce_wood mangrove_log mangrove_wood stripped_mangrove_log stripped_mangrove_wood cherry_log cherry_wood stripped_cherry_log stripped_cherry_wood poplar_log poplar_wood stripped_poplar_log stripped_poplar_wood crimson_stem stripped_crimson_stem crimson_hyphae stripped_crimson_hyphae warped_stem stripped_warped_stem warped_hyphae stripped_warped_hyphae; do
        given=$(ctl give "minecraft:${tag_item}" 1)
        echo "  give(${tag_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${tag_item} failed: $given"
    done
    for tag_item in white_wool orange_wool magenta_wool light_blue_wool yellow_wool lime_wool pink_wool gray_wool light_gray_wool cyan_wool purple_wool blue_wool brown_wool green_wool red_wool black_wool; do
        given=$(ctl give "minecraft:${tag_item}" 1)
        echo "  give(${tag_item}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${tag_item} failed: $given"
    done
    # materials/macerator/wood_pulp.json: #minecraft:logs (oak_log
    # here), eu 2, 100 ticks, one log to 12 certain wood_pulp.
    place 24 100 88 modern_industrialization:electric_macerator
    expect_slots 24 100 88 5
    set_energy 24 100 88 10000
    ctl container 24 100 88 minecraft:oak_log 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 88)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - REMNANT_FE)))"
    wood_pulp_count=$(slots 24 100 88 | jq '[.[] | select(.item == "modern_industrialization:wood_pulp") | .count] | add // 0')
    echo "  wood_pulp count = $wood_pulp_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the oak log to have made no wood pulp (selftest: must fail)"
        if [ "$wood_pulp_count" = 12 ] && [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 12 wood_pulp from oak_log for exactly $REMNANT_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ] \
        || fail "the oak log wood pulp run did not cost exactly $REMNANT_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the oak log wood pulp run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the oak log wood pulp run did not end: $line"
    [ "$wood_pulp_count" = 12 ] || fail "the oak log wood pulp run did not make exactly 12 wood_pulp: $line"
    has 24 100 88 minecraft:oak_log 0
    # materials/macerator/brick_dust_from_terracotta.json:
    # #minecraft:terracotta (white_terracotta here), eu 2, 100
    # ticks, one block to 4 certain brick_dust.
    place 24 100 92 modern_industrialization:electric_macerator
    expect_slots 24 100 92 5
    set_energy 24 100 92 10000
    ctl container 24 100 92 minecraft:white_terracotta 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 92)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - REMNANT_FE)))"
    brick_dust_count=$(slots 24 100 92 | jq '[.[] | select(.item == "modern_industrialization:brick_dust") | .count] | add // 0')
    echo "  brick_dust count = $brick_dust_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the white terracotta to have made no brick dust (selftest: must fail)"
        if [ "$brick_dust_count" = 4 ] && [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 4 brick_dust from white_terracotta for exactly $REMNANT_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ] \
        || fail "the white terracotta brick dust run did not cost exactly $REMNANT_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the white terracotta brick dust run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the white terracotta brick dust run did not end: $line"
    [ "$brick_dust_count" = 4 ] || fail "the white terracotta brick dust run did not make exactly 4 brick_dust: $line"
    has 24 100 92 minecraft:white_terracotta 0
    # vanilla_recipes/macerator/strings.json: #minecraft:wool
    # (white_wool here), eu 2, 100 ticks, one block to 4 string.
    place 24 100 96 modern_industrialization:electric_macerator
    expect_slots 24 100 96 5
    set_energy 24 100 96 10000
    ctl container 24 100 96 minecraft:white_wool 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 96)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - REMNANT_FE)))"
    string_count=$(slots 24 100 96 | jq '[.[] | select(.item == "minecraft:string") | .count] | add // 0')
    echo "  string count = $string_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the white wool to have made no string (selftest: must fail)"
        if [ "$string_count" = 4 ] && [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 4 string from white_wool for exactly $REMNANT_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ] \
        || fail "the white wool string run did not cost exactly $REMNANT_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the white wool string run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the white wool string run did not end: $line"
    [ "$string_count" = 4 ] || fail "the white wool string run did not make exactly 4 string: $line"
    has 24 100 96 minecraft:white_wool 0
    # vanilla_recipes/macerator/blue_dye1.json: #c:dusts/lapis
    # (lapis_dust here), eu 2, 100 ticks, one dust to 1 blue_dye.
    place 24 100 100 modern_industrialization:electric_macerator
    expect_slots 24 100 100 5
    set_energy 24 100 100 10000
    ctl container 24 100 100 modern_industrialization:lapis_dust 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 100)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - REMNANT_FE)))"
    blue_dye_count=$(slots 24 100 100 | jq '[.[] | select(.item == "minecraft:blue_dye") | .count] | add // 0')
    echo "  blue_dye count = $blue_dye_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the lapis dust to have made no blue dye (selftest: must fail)"
        if [ "$blue_dye_count" = 1 ] && [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 1 blue_dye from lapis_dust for exactly $REMNANT_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - REMNANT_FE)) ] \
        || fail "the lapis dust blue dye run did not cost exactly $REMNANT_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the lapis dust blue dye run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the lapis dust blue dye run did not end: $line"
    [ "$blue_dye_count" = 1 ] || fail "the lapis dust blue dye run did not make exactly 1 blue_dye: $line"
    has 24 100 100 modern_industrialization:lapis_dust 0

    echo "== AP: slice 25's dye rows run, and ink sac makes exactly 1 black_dye for exactly $DYE_FE FE =="
    # The jar registers 21 macerator-type dye files under
    # vanilla_recipes/mixer/dye/ (eu 2, 100 ticks, one vanilla
    # item in, one certain dye out; lilac, peony, rose_bush and
    # sunflower make 2). Every input and output is vanilla, so
    # no new item needs registering; every input must still be
    # give-accepted by the game.
    for dye_input in ink_sac wither_rose cornflower cocoa_beans blue_orchid azure_bluet oxeye_daisy white_tulip allium lilac orange_tulip peony pink_tulip beetroot poppy rose_bush red_tulip bone_meal lily_of_the_valley sunflower dandelion; do
        given=$(ctl give "minecraft:${dye_input}" 1)
        echo "  give(${dye_input}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${dye_input} failed: $given"
    done
    # vanilla_recipes/mixer/dye/black_dye2.json: eu 2, 100 ticks,
    # one ink_sac to one certain black_dye -- exactly 200 EU, so
    # 10,000 FE in reads 8,000 FE after the run (200 EU at the LV
    # tier's 8 EU/t is 25 ticks, inside the 60-tick wait).
    place 24 100 72 modern_industrialization:electric_macerator
    expect_slots 24 100 72 5
    set_energy 24 100 72 10000
    ctl container 24 100 72 minecraft:ink_sac 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 72)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - DYE_FE)))"
    black_dye=$(slots 24 100 72 | jq '[.[] | select(.item == "minecraft:black_dye") | .count] | add // 0')
    echo "  black_dye count = $black_dye"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the ink sac to have made no black dye (selftest: must fail)"
        if [ "$black_dye" = 1 ] && [ "$(energy_of "$line")" = $((10000 - DYE_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 1 black_dye from ink sac for exactly $DYE_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - DYE_FE)) ] \
        || fail "the ink sac dye run did not cost exactly $DYE_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the ink sac dye run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the ink sac dye run did not end: $line"
    [ "$black_dye" = 1 ] || fail "the ink sac dye run did not make exactly 1 black_dye: $line"
    has 24 100 72 minecraft:ink_sac 0

    echo "== AQ: slice 25's x2 dye row, and lilac makes exactly 2 magenta_dye for exactly $DYE_FE FE =="
    # vanilla_recipes/mixer/dye/magenta_dye2.json: eu 2, 100 ticks,
    # one lilac to two certain magenta_dye -- the same 200 EU, so
    # 10,000 FE in reads 8,000 FE after the run.
    place 24 100 76 modern_industrialization:electric_macerator
    expect_slots 24 100 76 5
    set_energy 24 100 76 10000
    ctl container 24 100 76 minecraft:lilac 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 76)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - DYE_FE)))"
    magenta_dye=$(slots 24 100 76 | jq '[.[] | select(.item == "minecraft:magenta_dye") | .count] | add // 0')
    echo "  magenta_dye count = $magenta_dye"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the lilac to have made no magenta dye (selftest: must fail)"
        if [ "$magenta_dye" = 2 ] && [ "$(energy_of "$line")" = $((10000 - DYE_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 2 magenta_dye from lilac for exactly $DYE_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - DYE_FE)) ] \
        || fail "the lilac dye run did not cost exactly $DYE_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the lilac dye run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the lilac dye run did not end: $line"
    [ "$magenta_dye" = 2 ] || fail "the lilac dye run did not make exactly 2 magenta_dye: $line"
    has 24 100 76 minecraft:lilac 0

    echo "== AO: slice 24's rotors are accepted, and aluminum rotor runs for exactly $ROTOR_ALUMINUM_FE FE =="
    # The jar registers 6 <mat>_rotor items (model/texture/lang
    # each), and all 6 carry a materials/<mat>/macerator/
    # rotor.json row. Every row's <mat>_dust output was
    # already registered from slice 9.
    # Every registered rotor must be give-accepted.
    for new_rotor in aluminum bronze copper stainless_steel tin titanium; do
        given=$(ctl give "modern_industrialization:${new_rotor}_rotor" 1)
        echo "  give(${new_rotor}_rotor) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_rotor}_rotor failed: $given"
    done
    # materials/aluminum/macerator/rotor.json: eu 2, 200 ticks,
    # one aluminum_rotor to three certain aluminum_dust --
    # exactly 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 68 modern_industrialization:electric_macerator
    expect_slots 24 100 68 5
    set_energy 24 100 68 10000
    ctl container 24 100 68 modern_industrialization:aluminum_rotor 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 68)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - ROTOR_ALUMINUM_FE)))"
    rotor_dust=$(slots 24 100 68 | jq '[.[] | select(.item == "modern_industrialization:aluminum_dust") | .count] | add // 0')
    echo "  aluminum_dust count = $rotor_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum rotor to have made no aluminum dust (selftest: must fail)"
        if [ "$rotor_dust" = 3 ] && [ "$(energy_of "$line")" = $((10000 - ROTOR_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 3 aluminum_dust from aluminum rotor for exactly $ROTOR_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - ROTOR_ALUMINUM_FE)) ] \
        || fail "the aluminum rotor run did not cost exactly $ROTOR_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum rotor run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum rotor run did not end: $line"
    [ "$rotor_dust" = 3 ] || fail "the aluminum rotor run did not make exactly 3 aluminum_dust: $line"
    has 24 100 68 modern_industrialization:aluminum_rotor 0

    echo "== AN: slice 23's blades are accepted, and aluminum blade runs for exactly $BLADE_ALUMINUM_FE FE =="
    # The jar registers 6 <mat>_blade items (model/texture/lang
    # each), and all 6 carry a materials/<mat>/macerator/
    # blade.json row. Every row's <mat>_tiny_dust output was
    # already registered from slice 14's bolt set.
    # Every registered blade must be give-accepted.
    for new_blade in aluminum bronze copper stainless_steel tin titanium; do
        given=$(ctl give "modern_industrialization:${new_blade}_blade" 1)
        echo "  give(${new_blade}_blade) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_blade}_blade failed: $given"
    done
    # materials/aluminum/macerator/blade.json: eu 2, 200 ticks,
    # one aluminum_blade to five certain aluminum_tiny_dust --
    # exactly 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 64 modern_industrialization:electric_macerator
    expect_slots 24 100 64 5
    set_energy 24 100 64 10000
    ctl container 24 100 64 modern_industrialization:aluminum_blade 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 64)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - BLADE_ALUMINUM_FE)))"
    blade_dust=$(slots 24 100 64 | jq '[.[] | select(.item == "modern_industrialization:aluminum_tiny_dust") | .count] | add // 0')
    echo "  aluminum_tiny_dust count = $blade_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum blade to have made no aluminum tiny dust (selftest: must fail)"
        if [ "$blade_dust" = 5 ] && [ "$(energy_of "$line")" = $((10000 - BLADE_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 5 aluminum_tiny_dust from aluminum blade for exactly $BLADE_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - BLADE_ALUMINUM_FE)) ] \
        || fail "the aluminum blade run did not cost exactly $BLADE_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum blade run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum blade run did not end: $line"
    [ "$blade_dust" = 5 ] || fail "the aluminum blade run did not make exactly 5 aluminum_tiny_dust: $line"
    has 24 100 64 modern_industrialization:aluminum_blade 0

    echo "== AM: slice 22's drill heads are accepted, and aluminum drill head runs for exactly $DRILL_ALUMINUM_FE FE =="
    # The jar registers 7 <mat>_drill_head items (model/texture/lang
    # each), and all 7 carry a materials/<mat>/macerator/
    # drill_head.json row. Every row's <mat>_tiny_dust output was
    # already registered from slice 14's bolt set.
    # Every registered drill head must be give-accepted.
    for new_drill in aluminum bronze copper gold stainless_steel steel titanium; do
        given=$(ctl give "modern_industrialization:${new_drill}_drill_head" 1)
        echo "  give(${new_drill}_drill_head) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_drill}_drill_head failed: $given"
    done
    # materials/aluminum/macerator/drill_head.json: eu 2, 200 ticks,
    # one aluminum_drill_head to two certain aluminum_tiny_dust
    # entries of 64 and 3 (67 in all) --
    # exactly 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 60 modern_industrialization:electric_macerator
    expect_slots 24 100 60 5
    set_energy 24 100 60 10000
    ctl container 24 100 60 modern_industrialization:aluminum_drill_head 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 60)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - DRILL_ALUMINUM_FE)))"
    drill_dust=$(slots 24 100 60 | jq '[.[] | select(.item == "modern_industrialization:aluminum_tiny_dust") | .count] | add // 0')
    echo "  aluminum_tiny_dust count = $drill_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum drill head to have made no aluminum tiny dust (selftest: must fail)"
        if [ "$drill_dust" = 67 ] && [ "$(energy_of "$line")" = $((10000 - DRILL_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 67 aluminum_tiny_dust from aluminum drill head for exactly $DRILL_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - DRILL_ALUMINUM_FE)) ] \
        || fail "the aluminum drill head run did not cost exactly $DRILL_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum drill head run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum drill head run did not end: $line"
    [ "$drill_dust" = 67 ] || fail "the aluminum drill head run did not make exactly 67 aluminum_tiny_dust: $line"
    has 24 100 60 modern_industrialization:aluminum_drill_head 0

    echo "== AL: slice 21's large plates are accepted, and aluminum large plate runs for exactly $LARGE_ALUMINUM_FE FE =="
    # The jar registers 11 <mat>_large_plate items (model/texture/lang
    # each), but only 9 carry a materials/<mat>/macerator/
    # large_plate.json row: blastproof_alloy_large_plate and
    # nuclear_alloy_large_plate have no macerator row, so they stay out.
    # Every row's <mat>_dust output was already registered (carbon_dust
    # from slice 12, the rest from slices 6/9).
    # Every registered large plate must be give-accepted.
    for new_large in aluminum carbon diamond invar iron \
                     stainless_steel steel titanium tungsten; do
        given=$(ctl give "modern_industrialization:${new_large}_large_plate" 1)
        echo "  give(${new_large}_large_plate) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_large}_large_plate failed: $given"
    done
    # materials/aluminum/macerator/large_plate.json: eu 2, 200 ticks,
    # one aluminum_large_plate to four aluminum_dust certain --
    # exactly 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 56 modern_industrialization:electric_macerator
    expect_slots 24 100 56 5
    set_energy 24 100 56 10000
    ctl container 24 100 56 modern_industrialization:aluminum_large_plate 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 56)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - LARGE_ALUMINUM_FE)))"
    large_dust=$(slots 24 100 56 | jq '[.[] | select(.item == "modern_industrialization:aluminum_dust") | .count] | add // 0')
    echo "  aluminum_dust count = $large_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum large plate to have made no aluminum dust (selftest: must fail)"
        if [ "$large_dust" = 4 ] && [ "$(energy_of "$line")" = $((10000 - LARGE_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 4 aluminum_dust from aluminum large plate for exactly $LARGE_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - LARGE_ALUMINUM_FE)) ] \
        || fail "the aluminum large plate run did not cost exactly $LARGE_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum large plate run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum large plate run did not end: $line"
    [ "$large_dust" = 4 ] || fail "the aluminum large plate run did not make exactly 4 aluminum_dust: $line"
    has 24 100 56 modern_industrialization:aluminum_large_plate 0

    echo "== AK: slice 20's curved plates are accepted, and aluminum curved plate runs for exactly $CURVED_ALUMINUM_FE FE =="
    # The jar registers 11 <mat>_curved_plate items (model/texture/lang
    # each), but only 10 carry a materials/<mat>/macerator/
    # curved_plate.json row: blastproof_alloy_curved_plate has no
    # macerator row and no blastproof_alloy_dust, so it stays out.
    # Every row's <mat>_dust output was already registered in slice 9.
    # Every registered curved plate must be give-accepted.
    for new_curved in aluminum battery_alloy bronze copper gold iridium \
                     stainless_steel steel tin titanium; do
        given=$(ctl give "modern_industrialization:${new_curved}_curved_plate" 1)
        echo "  give(${new_curved}_curved_plate) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_curved}_curved_plate failed: $given"
    done
    # materials/aluminum/macerator/curved_plate.json: eu 2, 200 ticks,
    # one aluminum_curved_plate to one aluminum_dust certain --
    # exactly 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 52 modern_industrialization:electric_macerator
    expect_slots 24 100 52 5
    set_energy 24 100 52 10000
    ctl container 24 100 52 modern_industrialization:aluminum_curved_plate 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 52)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - CURVED_ALUMINUM_FE)))"
    curved_dust=$(slots 24 100 52 | jq '[.[] | select(.item == "modern_industrialization:aluminum_dust") | .count] | add // 0')
    echo "  aluminum_dust count = $curved_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum curved plate to have made no aluminum dust (selftest: must fail)"
        if [ "$curved_dust" = 1 ] && [ "$(energy_of "$line")" = $((10000 - CURVED_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 1 aluminum_dust from aluminum curved plate for exactly $CURVED_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - CURVED_ALUMINUM_FE)) ] \
        || fail "the aluminum curved plate run did not cost exactly $CURVED_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum curved plate run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum curved plate run did not end: $line"
    [ "$curved_dust" = 1 ] || fail "the aluminum curved plate run did not make exactly 1 aluminum_dust: $line"
    has 24 100 52 modern_industrialization:aluminum_curved_plate 0

    echo "== AJ: slice 19's nuggets and new tiny dusts are accepted, and aluminum nugget runs for exactly $NUGGET_ALUMINUM_FE FE =="
    # The jar registers 32 MI <mat>_nugget items (model/texture/lang
    # each, c:nuggets/<mat> naming each alone; iron and gold have no
    # MI nugget item in the jar, so their rows take the vanilla
    # nuggets) and the 12 additional <mat>_tiny_dust items their rows
    # output. Every new nugget and tiny dust must be give-accepted.
    for new_nugget in aluminum annealed_copper antimony battery_alloy \
                      beryllium bronze chromium copper cupronickel \
                      electrum he_mox he_uranium invar iridium kanthal \
                      le_mox le_uranium lead nickel platinum plutonium \
                      silicon silver stainless_steel steel superconductor \
                      tin titanium tungsten uranium uranium_235 uranium_238; do
        given=$(ctl give "modern_industrialization:${new_nugget}_nugget" 1)
        echo "  give(${new_nugget}_nugget) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_nugget}_nugget failed: $given"
    done
    for new_tiny in antimony battery_alloy beryllium chromium iridium \
                    lead nickel plutonium silicon tungsten uranium_235 \
                    uranium_238; do
        given=$(ctl give "modern_industrialization:${new_tiny}_tiny_dust" 1)
        echo "  give(${new_tiny}_tiny_dust) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_tiny}_tiny_dust failed: $given"
    done
    # materials/aluminum/macerator/nugget.json: eu 2, 200 ticks, one
    # c:nuggets/aluminum nugget to one aluminum_tiny_dust certain --
    # exactly 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 48 modern_industrialization:electric_macerator
    expect_slots 24 100 48 5
    set_energy 24 100 48 10000
    ctl container 24 100 48 modern_industrialization:aluminum_nugget 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 48)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - NUGGET_ALUMINUM_FE)))"
    nugget_dust=$(slots 24 100 48 | jq '[.[] | select(.item == "modern_industrialization:aluminum_tiny_dust") | .count] | add // 0')
    echo "  aluminum_tiny_dust count = $nugget_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum nugget to have made no aluminum tiny dust (selftest: must fail)"
        if [ "$nugget_dust" = 1 ] && [ "$(energy_of "$line")" = $((10000 - NUGGET_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 1 aluminum_tiny_dust from aluminum nugget for exactly $NUGGET_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - NUGGET_ALUMINUM_FE)) ] \
        || fail "the aluminum nugget run did not cost exactly $NUGGET_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum nugget run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum nugget run did not end: $line"
    [ "$nugget_dust" = 1 ] || fail "the aluminum nugget run did not make exactly 1 aluminum_tiny_dust: $line"
    has 24 100 48 modern_industrialization:aluminum_nugget 0

    echo "== AI: slice 18's rings are accepted, and aluminum ring runs for exactly $RING_ALUMINUM_FE FE =="
    # The jar registers 10 plain <mat>_ring items (model/texture/lang
    # each); every ring's tiny-dust output was already registered
    # from slice 14's bolt set. Every new ring must be give-accepted.
    for new_ring in aluminum bronze copper gold invar iron \
                    stainless_steel steel tin titanium; do
        given=$(ctl give "modern_industrialization:${new_ring}_ring" 1)
        echo "  give(${new_ring}_ring) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_ring}_ring failed: $given"
    done
    # materials/aluminum/macerator/ring.json: eu 2, 200 ticks, one
    # aluminum_ring to four aluminum_tiny_dust certain -- exactly
    # 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 44 modern_industrialization:electric_macerator
    expect_slots 24 100 44 5
    set_energy 24 100 44 10000
    ctl container 24 100 44 modern_industrialization:aluminum_ring 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 44)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - RING_ALUMINUM_FE)))"
    ring_dust=$(slots 24 100 44 | jq '[.[] | select(.item == "modern_industrialization:aluminum_tiny_dust") | .count] | add // 0')
    echo "  aluminum_tiny_dust count = $ring_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum ring to have made no aluminum tiny dust (selftest: must fail)"
        if [ "$ring_dust" = 4 ] && [ "$(energy_of "$line")" = $((10000 - RING_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 4 aluminum_tiny_dust from aluminum ring for exactly $RING_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - RING_ALUMINUM_FE)) ] \
        || fail "the aluminum ring run did not cost exactly $RING_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum ring run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum ring run did not end: $line"
    [ "$ring_dust" = 4 ] || fail "the aluminum ring run did not make exactly 4 aluminum_tiny_dust: $line"
    has 24 100 44 modern_industrialization:aluminum_ring 0

    echo "== AH: slice 17's wires and new tiny dusts are accepted, and aluminum wire runs for exactly $WIRE_ALUMINUM_FE FE =="
    # The jar registers 10 plain <mat>_wire items (model/texture/lang
    # each; the *_me_wire / *_fine_wire items and plain me_wire have
    # no macerator row and stay out) and the 7 additional
    # <mat>_tiny_dust items their rows output. Every new wire and
    # tiny dust must be give-accepted.
    for new_wire in aluminum annealed_copper copper cupronickel electrum \
                    kanthal platinum silver superconductor tin; do
        given=$(ctl give "modern_industrialization:${new_wire}_wire" 1)
        echo "  give(${new_wire}_wire) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_wire}_wire failed: $given"
    done
    for new_tiny in annealed_copper cupronickel electrum kanthal platinum silver superconductor; do
        given=$(ctl give "modern_industrialization:${new_tiny}_tiny_dust" 1)
        echo "  give(${new_tiny}_tiny_dust) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_tiny}_tiny_dust failed: $given"
    done
    # materials/aluminum/macerator/wire.json: eu 2, 200 ticks, one
    # aluminum_wire to four aluminum_tiny_dust certain -- exactly
    # 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 40 modern_industrialization:electric_macerator
    expect_slots 24 100 40 5
    set_energy 24 100 40 10000
    ctl container 24 100 40 modern_industrialization:aluminum_wire 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 40)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - WIRE_ALUMINUM_FE)))"
    wire_dust=$(slots 24 100 40 | jq '[.[] | select(.item == "modern_industrialization:aluminum_tiny_dust") | .count] | add // 0')
    echo "  aluminum_tiny_dust count = $wire_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum wire to have made no aluminum tiny dust (selftest: must fail)"
        if [ "$wire_dust" = 4 ] && [ "$(energy_of "$line")" = $((10000 - WIRE_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 4 aluminum_tiny_dust from aluminum wire for exactly $WIRE_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - WIRE_ALUMINUM_FE)) ] \
        || fail "the aluminum wire run did not cost exactly $WIRE_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum wire run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum wire run did not end: $line"
    [ "$wire_dust" = 4 ] || fail "the aluminum wire run did not make exactly 4 aluminum_tiny_dust: $line"
    has 24 100 40 modern_industrialization:aluminum_wire 0

    echo "== AZ: the bronze furnace smelts a runtime-loaded vanilla row — one cobblestone to one stone for exactly $STEAM_FURNACE_MB mB =="
    # Slice 16: vanilla smelting rows are read at runtime from the player's
    # loaded game data (`recipes_of_type("minecraft:smelting")`), merged
    # under the carried MI dust rows. (Slice 21's AL leg runs before
    # this one in material_legs, so under SELFTEST=material the AL
    # aluminum-large-plate assertion is the one that must FAIL first.)
    place 24 100 36 modern_industrialization:bronze_furnace
    expect_slots 24 100 36 2
    set_energy 24 100 36 $STEAM_CAPACITY
    ctl container 24 100 36 minecraft:cobblestone 1 >/dev/null
    ctl wait 220
    line=$(info 24 100 36)
    echo "  $line"
    stone_count=$(slots 24 100 36 | jq '[.[] | select(.item == "minecraft:stone") | .count] | add // 0')
    echo "  stone count = $stone_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the loaded cobblestone smelt to have made no stone (selftest: must fail)"
        if [ "$stone_count" = 1 ] && [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_FURNACE_MB * 10)) ]; then
            fail "SELFTEST flipped: the bronze furnace smelted cobblestone to stone from the runtime-loaded row for exactly $STEAM_FURNACE_MB mB, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_FURNACE_MB * 10)) ] \
        || fail "the loaded cobblestone smelt did not cost exactly $STEAM_FURNACE_MB mB: $line"
    [ "$(steam_of "$line")" = $((STEAM_CAPACITY_MB - STEAM_FURNACE_MB)) ] \
        || fail "the loaded cobblestone smelt did not spend exactly $STEAM_FURNACE_MB mB of steam: $line"
    [ "$stone_count" = 1 ] || fail "the loaded cobblestone smelt made no stone: $line"
    has 24 100 36 minecraft:cobblestone 0

    echo "== AG: slice 15's rods and new tiny dusts are accepted, and aluminum rod runs for exactly $ROD_ALUMINUM_FE FE =="
    # The jar registers 16 plain <mat>_rod items (model/texture/lang
    # each, c:rods/<mat> naming each alone; the *_fuel_rod /
    # cadmium_control_rod items stay out) and the 6 additional
    # <mat>_tiny_dust items their rows output. Every new rod and tiny
    # dust must be give-accepted.
    for new_rod in aluminum bronze cadmium copper gold he_mox he_uranium invar iron \
                   le_mox le_uranium stainless_steel steel tin titanium uranium; do
        given=$(ctl give "modern_industrialization:${new_rod}_rod" 1)
        echo "  give(${new_rod}_rod) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_rod}_rod failed: $given"
    done
    for new_tiny in cadmium he_mox he_uranium le_mox le_uranium uranium; do
        given=$(ctl give "modern_industrialization:${new_tiny}_tiny_dust" 1)
        echo "  give(${new_tiny}_tiny_dust) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_tiny}_tiny_dust failed: $given"
    done
    # materials/aluminum/macerator/rod.json: eu 2, 200 ticks, one
    # c:rods/aluminum rod to four aluminum_tiny_dust certain -- exactly
    # 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 32 modern_industrialization:electric_macerator
    expect_slots 24 100 32 5
    set_energy 24 100 32 10000
    ctl container 24 100 32 modern_industrialization:aluminum_rod 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 32)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - ROD_ALUMINUM_FE)))"
    rod_dust=$(slots 24 100 32 | jq '[.[] | select(.item == "modern_industrialization:aluminum_tiny_dust") | .count] | add // 0')
    echo "  aluminum_tiny_dust count = $rod_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum rod to have made no aluminum tiny dust (selftest: must fail)"
        if [ "$rod_dust" = 4 ] && [ "$(energy_of "$line")" = $((10000 - ROD_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 4 aluminum_tiny_dust from aluminum rod for exactly $ROD_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - ROD_ALUMINUM_FE)) ] \
        || fail "the aluminum rod run did not cost exactly $ROD_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum rod run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum rod run did not end: $line"
    [ "$rod_dust" = 4 ] || fail "the aluminum rod run did not make exactly 4 aluminum_tiny_dust: $line"
    has 24 100 32 modern_industrialization:aluminum_rod 0

    echo "== AF: slice 14's bolts and tiny dusts are accepted, and aluminum bolt runs for exactly $BOLT_ALUMINUM_FE FE =="
    # The jar registers 10 plain <mat>_bolt items (model/texture/lang
    # each; no c:bolts tag) and the 10 <mat>_tiny_dust items their
    # macerator rows output (c:tiny_dusts/<mat> naming each alone).
    # Every new bolt and tiny dust must be give-accepted.
    for new_bolt in aluminum bronze copper gold invar iron stainless_steel steel tin titanium; do
        given=$(ctl give "modern_industrialization:${new_bolt}_bolt" 1)
        echo "  give(${new_bolt}_bolt) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_bolt}_bolt failed: $given"
        given=$(ctl give "modern_industrialization:${new_bolt}_tiny_dust" 1)
        echo "  give(${new_bolt}_tiny_dust) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_bolt}_tiny_dust failed: $given"
    done
    # materials/aluminum/macerator/bolt.json: eu 2, 200 ticks, one
    # aluminum_bolt to two aluminum_tiny_dust certain -- exactly
    # 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 28 modern_industrialization:electric_macerator
    expect_slots 24 100 28 5
    set_energy 24 100 28 10000
    ctl container 24 100 28 modern_industrialization:aluminum_bolt 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 28)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - BOLT_ALUMINUM_FE)))"
    bolt_dust=$(slots 24 100 28 | jq '[.[] | select(.item == "modern_industrialization:aluminum_tiny_dust") | .count] | add // 0')
    echo "  aluminum_tiny_dust count = $bolt_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum bolt to have made no aluminum tiny dust (selftest: must fail)"
        if [ "$bolt_dust" = 2 ] && [ "$(energy_of "$line")" = $((10000 - BOLT_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 2 aluminum_tiny_dust from aluminum bolt for exactly $BOLT_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - BOLT_ALUMINUM_FE)) ] \
        || fail "the aluminum bolt run did not cost exactly $BOLT_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum bolt run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum bolt run did not end: $line"
    [ "$bolt_dust" = 2 ] || fail "the aluminum bolt run did not make exactly 2 aluminum_tiny_dust: $line"
    has 24 100 28 modern_industrialization:aluminum_bolt 0

    echo "== AE: slice 13's gears are accepted, and aluminum gear runs for exactly $GEAR_ALUMINUM_FE FE =="
    # The jar registers 10 plain <mat>_gear items (model/texture/lang
    # each, c:gears/<mat> naming the gear alone), each with a macerator
    # gear row whose dust this port already registers. Each new gear
    # must be give-accepted.
    for new_gear in aluminum bronze copper gold invar iron stainless_steel steel tin titanium; do
        given=$(ctl give "modern_industrialization:${new_gear}_gear" 1)
        echo "  give(${new_gear}_gear) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_gear}_gear failed: $given"
    done
    # materials/aluminum/macerator/gear.json: eu 2, 200 ticks, one
    # c:gears/aluminum gear to two aluminum_dust certain -- exactly
    # 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 24 modern_industrialization:electric_macerator
    expect_slots 24 100 24 5
    set_energy 24 100 24 10000
    ctl container 24 100 24 modern_industrialization:aluminum_gear 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 24)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - GEAR_ALUMINUM_FE)))"
    gear_dust=$(slots 24 100 24 | jq '[.[] | select(.item == "modern_industrialization:aluminum_dust") | .count] | add // 0')
    echo "  aluminum_dust count = $gear_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum gear to have made no aluminum dust (selftest: must fail)"
        if [ "$gear_dust" = 2 ] && [ "$(energy_of "$line")" = $((10000 - GEAR_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 2 aluminum_dust from aluminum gear for exactly $GEAR_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - GEAR_ALUMINUM_FE)) ] \
        || fail "the aluminum gear run did not cost exactly $GEAR_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum gear run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum gear run did not end: $line"
    [ "$gear_dust" = 2 ] || fail "the aluminum gear run did not make exactly 2 aluminum_dust: $line"
    has 24 100 24 modern_industrialization:aluminum_gear 0

    echo "== AD: slice 12's plates are accepted, and aluminum plate runs for exactly $PLATE_ALUMINUM_FE FE =="
    # The jar registers 31 plain <mat>_plate items (model/texture/lang
    # each); 29 have a dust (and a macerator plate row). blastproof_alloy
    # and nuclear_alloy have no dust item and no plate row in the jar, so
    # they are not registered; carbon_dust is registered with its plate.
    # Each new plate (and carbon_dust) must be give-accepted.
    for new_plate in aluminum annealed_copper battery_alloy beryllium bronze cadmium \
                     carbon chromium copper cupronickel diamond electrum emerald gold \
                     invar iridium iron kanthal lead nickel platinum silicon silver \
                     stainless_steel steel superconductor tin titanium tungsten; do
        given=$(ctl give "modern_industrialization:${new_plate}_plate" 1)
        echo "  give(${new_plate}_plate) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_plate}_plate failed: $given"
    done
    given=$(ctl give modern_industrialization:carbon_dust 1)
    echo "  give(carbon_dust) = $given"
    jq -e '.ok == true' <<<"$given" >/dev/null || fail "give carbon_dust failed: $given"
    # materials/aluminum/macerator/plate.json: eu 2, 200 ticks, one
    # c:plates/aluminum plate to one aluminum_dust certain -- exactly
    # 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 20 modern_industrialization:electric_macerator
    expect_slots 24 100 20 5
    set_energy 24 100 20 10000
    ctl container 24 100 20 modern_industrialization:aluminum_plate 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 20)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - PLATE_ALUMINUM_FE)))"
    plate_dust=$(slots 24 100 20 | jq '[.[] | select(.item == "modern_industrialization:aluminum_dust") | .count] | add // 0')
    echo "  aluminum_dust count = $plate_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum plate to have made no aluminum dust (selftest: must fail)"
        if [ "$plate_dust" = 1 ] && [ "$(energy_of "$line")" = $((10000 - PLATE_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 1 aluminum_dust from aluminum plate for exactly $PLATE_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - PLATE_ALUMINUM_FE)) ] \
        || fail "the aluminum plate run did not cost exactly $PLATE_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum plate run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum plate run did not end: $line"
    [ "$plate_dust" = 1 ] || fail "the aluminum plate run did not make exactly 1 aluminum_dust: $line"
    has 24 100 20 modern_industrialization:aluminum_plate 0

    echo "== AC: slice 11's double ingots are accepted, and aluminum double ingot runs for exactly $DOUBLE_ALUMINUM_FE FE =="
    # The jar registers 25 <mat>_double_ingot items (model/texture/lang
    # each); each new one must be give-accepted.
    for new_double in aluminum annealed_copper battery_alloy beryllium bronze cadmium \
                      chromium copper cupronickel electrum gold invar iron kanthal lead \
                      nickel platinum silicon silver stainless_steel steel superconductor \
                      tin titanium tungsten; do
        given=$(ctl give "modern_industrialization:${new_double}_double_ingot" 1)
        echo "  give(${new_double}_double_ingot) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_double}_double_ingot failed: $given"
    done
    # materials/aluminum/macerator/double_ingot.json: eu 2, 200 ticks, one
    # aluminum_double_ingot to two aluminum_dust certain -- exactly
    # 400 EU, so 10,000 FE in reads 6,000 FE after the run.
    place 24 100 16 modern_industrialization:electric_macerator
    expect_slots 24 100 16 5
    set_energy 24 100 16 10000
    ctl container 24 100 16 modern_industrialization:aluminum_double_ingot 1 >/dev/null
    ctl wait 60
    line=$(info 24 100 16)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - DOUBLE_ALUMINUM_FE)))"
    aluminum_dust=$(slots 24 100 16 | jq '[.[] | select(.item == "modern_industrialization:aluminum_dust") | .count] | add // 0')
    echo "  aluminum_dust count = $aluminum_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the aluminum double ingot to have made no aluminum dust (selftest: must fail)"
        if [ "$aluminum_dust" = 2 ] && [ "$(energy_of "$line")" = $((10000 - DOUBLE_ALUMINUM_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 2 aluminum_dust from aluminum double ingot for exactly $DOUBLE_ALUMINUM_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - DOUBLE_ALUMINUM_FE)) ] \
        || fail "the aluminum double-ingot run did not cost exactly $DOUBLE_ALUMINUM_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the aluminum double-ingot run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the aluminum double-ingot run did not end: $line"
    [ "$aluminum_dust" = 2 ] || fail "the aluminum double-ingot run did not make exactly 2 aluminum_dust: $line"
    has 24 100 16 modern_industrialization:aluminum_double_ingot 0

    echo "== AB: slice 10's MI ore blocks place and read back, and tin ore runs for exactly $ORE_RAW_FE FE =="
    # The jar's c:ores/<mat> tags name these fifteen blocks (antimony, lead,
    # nickel, tin, tungsten and uranium in stone and deepslate; iridium,
    # platinum and titanium in stone only). Each is placed by setblock and
    # read back by id; the macerator row over the same tag is proven on
    # tin_ore below (the other fourteen rows are unit-pinned in runtime.rs).
    oi=0
    for ore in antimony_ore deepslate_antimony_ore iridium_ore lead_ore deepslate_lead_ore \
               nickel_ore deepslate_nickel_ore tin_ore deepslate_tin_ore tungsten_ore \
               deepslate_tungsten_ore uranium_ore deepslate_uranium_ore platinum_ore \
               titanium_ore; do
        place $((-8 + oi * 2)) 105 20 "modern_industrialization:$ore"
        oi=$((oi + 1))
    done
    for new_raw in platinum titanium; do
        given=$(ctl give "modern_industrialization:raw_${new_raw}" 1)
        echo "  give(raw_${new_raw}) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give raw_${new_raw} failed: $given"
    done
    # materials/tin/macerator/ore_to_raw.json: eu 2, 100 ticks, one
    # c:ores/tin block to three raw_tin -- exactly 200 EU.
    place 24 100 12 modern_industrialization:electric_macerator
    expect_slots 24 100 12 5
    set_energy 24 100 12 10000
    ctl container 24 100 12 modern_industrialization:tin_ore 1 >/dev/null
    ctl wait 40
    line=$(info 24 100 12)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - ORE_RAW_FE)))"
    raw_tin_count=$(slots 24 100 12 | jq '[.[] | select(.item == "modern_industrialization:raw_tin") | .count] | add // 0')
    echo "  raw_tin count = $raw_tin_count"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the tin ore to have made no raw tin (selftest: must fail)"
        if [ "$raw_tin_count" = 3 ] && [ "$(energy_of "$line")" = $((10000 - ORE_RAW_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 3 raw_tin from tin ore for exactly $ORE_RAW_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - ORE_RAW_FE)) ] \
        || fail "the tin ore run did not cost exactly $ORE_RAW_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the tin ore run did not finish: $line"
    [ "$raw_tin_count" = 3 ] || fail "the tin ore run did not make exactly 3 raw_tin: $line"
    has 24 100 12 modern_industrialization:tin_ore 0

    echo "== AA: slice 9's material ingots are accepted, and tin ingot runs for exactly $TIN_FE FE =="
    # The jar's c:ingots/<mat> tags name the 32 ingots whose ingot is the
    # mod's own (iron/copper/gold smelt to the vanilla ingots, whose rows
    # were carried earlier). Each new ingot must be give-accepted.
    for new_ingot in aluminum annealed_copper antimony battery_alloy beryllium bronze cadmium \
                     chromium cupronickel electrum he_mox he_uranium invar iridium kanthal \
                     le_mox le_uranium lead nickel platinum plutonium silicon silver \
                     stainless_steel steel superconductor tin titanium tungsten uranium \
                     uranium_235 uranium_238; do
        given=$(ctl give "modern_industrialization:${new_ingot}_ingot" 1)
        echo "  give(${new_ingot}_ingot) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_ingot}_ingot failed: $given"
    done
    # materials/tin/macerator/ingot.json: eu 2, 100 ticks, one tin_dust
    # certain and no chance output -- exactly 200 EU, so 10,000 FE in reads
    # 8,000 FE after the run and exactly one tin_dust (>=1 asserted).
    place 24 100 8 modern_industrialization:electric_macerator
    expect_slots 24 100 8 5
    set_energy 24 100 8 10000
    ctl container 24 100 8 modern_industrialization:tin_ingot 1 >/dev/null
    ctl wait 40
    line=$(info 24 100 8)
    echo "  $line"
    echo "  readout FE = $(energy_of "$line") (expected $((10000 - TIN_FE)))"
    tin_dust=$(slots 24 100 8 | jq '[.[] | select(.item == "modern_industrialization:tin_dust") | .count] | add // 0')
    echo "  tin_dust count = $tin_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the tin ingot to have made no tin dust (selftest: must fail)"
        if [ "$tin_dust" -ge 1 ] && [ "$(energy_of "$line")" = $((10000 - TIN_FE)) ]; then
            fail "SELFTEST flipped: the macerator made its tin dust from tin ingot for exactly $TIN_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - TIN_FE)) ] \
        || fail "the tin ingot run did not cost exactly $TIN_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the tin ingot run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the tin ingot run did not end: $line"
    [ "$tin_dust" -ge 1 ] || fail "the tin ingot run made no tin dust: $line"
    has 24 100 8 modern_industrialization:tin_ingot 0

    echo "== AA2: raw tin runs for exactly $RAW_TIN_FE FE =="
    # materials/tin/macerator/raw_metal.json: eu 2, 50 ticks, one tin_dust
    # certain and a second at 50% -- so >=1 asserted, FE exact.
    place 24 100 4 modern_industrialization:electric_macerator
    expect_slots 24 100 4 5
    set_energy 24 100 4 10000
    ctl container 24 100 4 modern_industrialization:raw_tin 1 >/dev/null
    ctl wait 40
    line=$(info 24 100 4)
    echo "  $line"
    raw_tin_dust=$(slots 24 100 4 | jq '[.[] | select(.item == "modern_industrialization:tin_dust") | .count] | add // 0')
    echo "  tin_dust count = $raw_tin_dust"
    [ "$(energy_of "$line")" = $((10000 - RAW_TIN_FE)) ] \
        || fail "the raw tin run did not cost exactly $RAW_TIN_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the raw tin run did not finish: $line"
    [ "$raw_tin_dust" -ge 1 ] || fail "the raw tin run made no tin dust: $line"
    has 24 100 4 modern_industrialization:raw_tin 0

    echo "== Z: slice 8's MI ore blocks place and read back, and bauxite ore runs for exactly $ORE_FE FE =="
    # The jar's c:ores/<mat> tags name these nine blocks (bauxite, lignite
    # coal, monazite and salt in stone and deepslate; quartz in stone only).
    # Each is placed by setblock and read back by id; the macerator row over
    # the same tag is proven on bauxite_ore below (the other eight rows are
    # unit-pinned in runtime.rs).
    oi=0
    for ore in bauxite_ore deepslate_bauxite_ore lignite_coal_ore deepslate_lignite_coal_ore \
               monazite_ore deepslate_monazite_ore salt_ore deepslate_salt_ore quartz_ore; do
        place $((-8 + oi * 2)) 105 -8 "modern_industrialization:$ore"
        oi=$((oi + 1))
    done
    # materials/bauxite/macerator/ore_to_crushed.json: eu 2, 100 ticks, one
    # c:ores/bauxite block to three bauxite_crushed_dust -- exactly 200 EU.
    place 16 100 8 modern_industrialization:electric_macerator
    expect_slots 16 100 8 5
    set_energy 16 100 8 10000
    ctl container 16 100 8 modern_industrialization:bauxite_ore 1 >/dev/null
    ctl wait 40
    line=$(info 16 100 8)
    echo "  $line"
    crushed=$(slots 16 100 8 | jq '[.[] | select(.item == "modern_industrialization:bauxite_crushed_dust") | .count] | add // 0')
    echo "  bauxite_crushed_dust count = $crushed"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the bauxite ore to have made no crushed dust (selftest: must fail)"
        if [ "$crushed" = 3 ] && [ "$(energy_of "$line")" = $((10000 - ORE_FE)) ]; then
            fail "SELFTEST flipped: the macerator made 3 bauxite crushed dust from bauxite ore for exactly $ORE_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - ORE_FE)) ] \
        || fail "the bauxite ore run did not cost exactly $ORE_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the bauxite ore run did not finish: $line"
    [ "$crushed" = 3 ] || fail "the bauxite ore run did not make exactly 3 crushed dust: $line"
    has 16 100 8 modern_industrialization:bauxite_ore 0

    echo "== Y: slice 7's six new crushed dusts are accepted, and bauxite crushed runs for exactly $CRUSHED_BAUXITE_FE FE =="
    # The jar registers all twelve <mat>_crushed_dust items; slice 7 adds the
    # other six pairs (and sulfur_dust). Chromium and manganese crushed dusts
    # have no macerator row in the jar (centrifuge-made chemical-reactor
    # inputs), so for those two the acceptance leg is the give -- a row is
    # never invented for them.
    for new_crushed in bauxite chromium lignite_coal manganese monazite salt; do
        given=$(ctl give "modern_industrialization:${new_crushed}_crushed_dust" 1)
        echo "  give(${new_crushed}_crushed_dust) = $given"
        jq -e '.ok == true' <<<"$given" >/dev/null || fail "give ${new_crushed}_crushed_dust failed: $given"
    done
    given=$(ctl give modern_industrialization:sulfur_dust 1)
    echo "  give(sulfur_dust) = $given"
    jq -e '.ok == true' <<<"$given" >/dev/null || fail "give sulfur_dust failed: $given"
    # materials/bauxite/macerator/crushed_dust.json: eu 2, 50 ticks, one
    # bauxite dust certain and a second at 50% -- so >=1 asserted, FE exact.
    place 12 100 8 modern_industrialization:electric_macerator
    expect_slots 12 100 8 5
    set_energy 12 100 8 10000
    ctl container 12 100 8 modern_industrialization:bauxite_crushed_dust 1 >/dev/null
    ctl wait 40
    line=$(info 12 100 8)
    echo "  $line"
    bauxite_dust=$(slots 12 100 8 | jq '[.[] | select(.item == "modern_industrialization:bauxite_dust") | .count] | add // 0')
    echo "  bauxite_dust count = $bauxite_dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the bauxite crushed dust to have made no bauxite dust (selftest: must fail)"
        if [ "$bauxite_dust" -ge 1 ] && [ "$(energy_of "$line")" = $((10000 - CRUSHED_BAUXITE_FE)) ]; then
            fail "SELFTEST flipped: the macerator made its bauxite dust for exactly $CRUSHED_BAUXITE_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - CRUSHED_BAUXITE_FE)) ] \
        || fail "the bauxite crushed run did not cost exactly $CRUSHED_BAUXITE_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the bauxite crushed run did not finish: $line"
    [ "$bauxite_dust" -ge 1 ] || fail "the bauxite crushed run made no bauxite dust: $line"
    has 12 100 8 modern_industrialization:bauxite_crushed_dust 0

    echo "== W: the jar's iron chain — raw iron to iron dust for exactly $RAW_IRON_FE FE =="
    # The jar registers no crushed-iron item: materials/iron/macerator/
    # raw_metal.json (eu 2, 100 ticks) is the ore-processing row that makes
    # the dust, one certain and a second at 50%, so the count asserted is
    # "at least one" and the FE is exact.
    place 12 100 -4 modern_industrialization:electric_macerator
    expect_slots 12 100 -4 5
    set_energy 12 100 -4 10000
    ctl container 12 100 -4 minecraft:raw_iron 1 >/dev/null
    ctl wait 40
    line=$(info 12 100 -4)
    echo "  $line"
    dust=$(slots 12 100 -4 | jq '[.[] | select(.item == "modern_industrialization:iron_dust") | .count] | add // 0')
    echo "  iron_dust count = $dust"
    if [ "$SELFTEST" = material ]; then
        echo "  SELFTEST: expecting the raw iron to have made no iron dust (selftest: must fail)"
        if [ "$dust" -ge 1 ] && [ "$(energy_of "$line")" = $((10000 - RAW_IRON_FE)) ]; then
            fail "SELFTEST flipped: the macerator made its iron dust for exactly $RAW_IRON_FE FE, as it should"
        fi
    fi
    [ "$(energy_of "$line")" = $((10000 - RAW_IRON_FE)) ] \
        || fail "the raw-iron run did not cost exactly $RAW_IRON_FE FE: $line"
    [ "$(progress_of "$line")" = 0 ] || fail "the raw-iron run did not finish: $line"
    [ "$(active_of "$line")" = none ] || fail "the raw-iron run did not end: $line"
    [ "$dust" -ge 1 ] || fail "the raw-iron run made no iron dust: $line"
    has 12 100 -4 minecraft:raw_iron 0

    echo "== W2: a crushed dust the jar registers — coal crushed to coal dust for exactly $CRUSHED_COAL_FE FE =="
    given=$(ctl give modern_industrialization:coal_crushed_dust 1)
    echo "  give(coal_crushed_dust) = $given"
    jq -e '.ok == true' <<<"$given" >/dev/null || fail "give coal_crushed_dust failed: $given"
    place 12 100 4 modern_industrialization:electric_macerator
    expect_slots 12 100 4 5
    set_energy 12 100 4 10000
    ctl container 12 100 4 modern_industrialization:coal_crushed_dust 1 >/dev/null
    ctl wait 40
    line=$(info 12 100 4)
    echo "  $line"
    [ "$(energy_of "$line")" = $((10000 - CRUSHED_COAL_FE)) ] \
        || fail "the crushed-coal run did not cost exactly $CRUSHED_COAL_FE FE: $line"
    coal_dust=$(slots 12 100 4 | jq '[.[] | select(.item == "modern_industrialization:coal_dust") | .count] | add // 0')
    echo "  coal_dust count = $coal_dust"
    [ "$coal_dust" -ge 1 ] || fail "the crushed-coal run made no coal dust: $line"
    has 12 100 4 modern_industrialization:coal_crushed_dust 0

    echo "== X: the bronze furnace smelts iron dust to an iron ingot for exactly $STEAM_FURNACE_MB mB =="
    place 16 100 -4 modern_industrialization:bronze_furnace
    expect_slots 16 100 -4 2
    set_energy 16 100 -4 $STEAM_CAPACITY
    ctl container 16 100 -4 modern_industrialization:iron_dust 1 >/dev/null
    ctl wait 220
    line=$(info 16 100 -4)
    echo "  $line"
    [ "$(energy_of "$line")" = $((STEAM_CAPACITY - STEAM_FURNACE_MB * 10)) ] \
        || fail "the iron dust smelt did not cost exactly $STEAM_FURNACE_MB mB: $line"
    [ "$(steam_of "$line")" = $((STEAM_CAPACITY_MB - STEAM_FURNACE_MB)) ] \
        || fail "the furnace steam buffer did not fall by $STEAM_FURNACE_MB mB: $line"
    has 16 100 -4 minecraft:iron_ingot 1
    has 16 100 -4 modern_industrialization:iron_dust 0
}

echo "== launch (Overworld arena at y=100, the launcher-built game carrying the package) =="
launch
arena

if [ "$SELFTEST" = steam ]; then
    echo "== SELFTEST=steam: only the steam legs run, with the steam-less control inverted =="
    steam_legs
    echo "SELFTEST finished without failing (this is a bug in the test)"
    exit 1
elif [ "$SELFTEST" = assembler ]; then
    echo "== SELFTEST=assembler: only the machine-component assembler legs run, with the BU42 iron tank assertion inverted first =="
    machine_component_legs
    echo "SELFTEST finished without failing (this is a bug in the test)"
    exit 1
elif [ "$SELFTEST" = furnace ]; then
    echo "== SELFTEST=furnace: only the tag-ingredient furnace legs run, with the tag-member assertion inverted =="
    furnace_tag_legs
    echo "SELFTEST finished without failing (this is a bug in the test)"
    exit 1
elif [ "$SELFTEST" = material ]; then
    echo "== SELFTEST=material: only the material legs run, with the AU mixer cyan-dye assertion inverted first =="
    material_legs
    echo "SELFTEST finished without failing (this is a bug in the test)"
    exit 1
elif [ "$SELFTEST" = 1 ]; then
    echo "== SELFTEST: the macerator legs are skipped; the coke oven's unformed assertion runs inverted =="
elif [ "$NEGATIVE" = 1 ]; then
    echo "== NEGATIVE: the energy hatch legs only, with the 11,980 FE assertion inverted =="
    shape_legs
    energy_legs
    echo "NEGATIVE finished without failing (this is a bug in the test)"
    exit 1
else
    macerator_legs
fi
if [ "$NEGATIVE" != 1 ] && [ "$SELFTEST" != steam ] && [ "$SELFTEST" != material ]; then
    oven_legs
fi
if [ "$SELFTEST" = 0 ] && [ "$NEGATIVE" = 0 ]; then
    recipes_legs
    shape_legs
    energy_legs
    steam_legs
    furnace_tag_legs
    material_legs
fi

if [ "$SELFTEST" = 1 ]; then
    echo "SELFTEST finished without failing (this is a bug in the test)"
    exit 1
fi
# Slice 49: the visual leg (owner ruling 2026-12-19). The gameplay legs above
# run --headless (no renderer, no frames); this last leg of the same default run
# relaunches the saved world --offscreen (renders without showing a window;
# screenshots still work) and captures one frame of the two blocks this slice
# registers, which the agent read-opens against the parsed assertions and then
# deletes.
if [ "$SELFTEST" = 0 ] && [ "$NEGATIVE" = 0 ]; then
    echo "== VISUAL: one offscreen frame of the superconductor coil and the titanium tank =="
    stop_game
    launch "$WORLD" --offscreen
    arena
    ctl command "setblock 0 101 1 modern_industrialization:superconductor_coil" >/dev/null
    ctl command "setblock 1 101 1 modern_industrialization:titanium_tank" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 3.5 >/dev/null
    ctl look-at-block 0 101 1 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/superconductor-coil-and-titanium-tank.png"
    [ -s "$SHOT_DIR/superconductor-coil-and-titanium-tank.png" ] \
        || fail "the offscreen screenshot was not written"
    echo "  screenshot: superconductor-coil-and-titanium-tank.png (read-open by the agent, never committed)"
    # Slice 50: the three blocks this slice registers, in one more frame of the
    # same offscreen leg, one block in front of the player and centred.
    ctl command "setblock -1 101 2 modern_industrialization:clean_stainless_steel_machine_casing" >/dev/null
    ctl command "setblock 0 101 2 modern_industrialization:plasma_handling_iridium_machine_casing" >/dev/null
    ctl command "setblock 1 101 2 modern_industrialization:stainless_steel_tank" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 5.5 >/dev/null
    ctl look-at-block 0 101 2 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/stainless-steel-casings-and-tank.png"
    [ -s "$SHOT_DIR/stainless-steel-casings-and-tank.png" ] \
        || fail "the offscreen screenshot of the slice-50 blocks was not written"
    echo "  screenshot: stainless-steel-casings-and-tank.png (read-open by the agent, never committed)"
    # Slice 51: the four machine casings this slice registers, in one more frame
    # of the same offscreen leg, away from the earlier frames' rows.
    ctl command "setblock -6 101 1 modern_industrialization:advanced_machine_casing" >/dev/null
    ctl command "setblock -5 101 1 modern_industrialization:highly_advanced_machine_casing" >/dev/null
    ctl command "setblock -4 101 1 modern_industrialization:quantum_machine_casing" >/dev/null
    ctl command "setblock -3 101 1 modern_industrialization:turbo_machine_casing" >/dev/null
    ctl wait 10
    ctl tp -4.5 100 3.5 >/dev/null
    ctl look-at-block -4 101 1 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/machine-casings.png"
    [ -s "$SHOT_DIR/machine-casings.png" ] \
        || fail "the offscreen screenshot of the slice-51 casings was not written"
    echo "  screenshot: machine-casings.png (read-open by the agent, never committed)"
    # Slice 52: the new casing/barrel/forge-hammer blocks, in one more frame of
    # the same offscreen leg.
    ctl command "setblock -1 101 4 modern_industrialization:fusion_chamber" >/dev/null
    ctl command "setblock 0 101 4 modern_industrialization:frostproof_machine_casing" >/dev/null
    ctl command "setblock 1 101 4 modern_industrialization:nuclear_casing" >/dev/null
    ctl command "setblock 2 101 4 modern_industrialization:titanium_barrel" >/dev/null
    ctl command "setblock 3 101 4 modern_industrialization:forge_hammer" >/dev/null
    ctl wait 10
    ctl tp 1.0 100 7.5 >/dev/null
    ctl look-at-block 1 101 4 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/slice-52-blocks.png"
    [ -s "$SHOT_DIR/slice-52-blocks.png" ] \
        || fail "the offscreen screenshot of the slice-52 blocks was not written"
    echo "  screenshot: slice-52-blocks.png (read-open by the agent, never committed)"
    # Slice 52: the hatch blocks, one more frame of the same offscreen leg.
    ctl command "setblock -1 101 5 modern_industrialization:advanced_item_input_hatch" >/dev/null
    ctl command "setblock 0 101 5 modern_industrialization:highly_advanced_item_input_hatch" >/dev/null
    ctl command "setblock 1 101 5 modern_industrialization:turbo_fluid_input_hatch" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 8.5 >/dev/null
    ctl look-at-block 0 101 5 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/slice-52-hatches.png"
    [ -s "$SHOT_DIR/slice-52-hatches.png" ] \
        || fail "the offscreen screenshot of the slice-52 hatches was not written"
    echo "  screenshot: slice-52-hatches.png (read-open by the agent, never committed)"
    # Slice 53: the seven machine-loader machines, one more frame of the same
    # offscreen leg (their casing cubes with the front/top overlays). One row
    # only: a second row in front would hide the target face and look-at-block
    # fails when no face is visible (measured on run 50588595838).
    ctl command "setblock -3 101 6 modern_industrialization:bronze_boiler" >/dev/null
    ctl command "setblock -2 101 6 modern_industrialization:large_steam_boiler" >/dev/null
    ctl command "setblock -1 101 6 modern_industrialization:advanced_large_steam_boiler" >/dev/null
    ctl command "setblock 0 101 6 modern_industrialization:high_pressure_large_steam_boiler" >/dev/null
    ctl command "setblock 1 101 6 modern_industrialization:hv_steam_turbine" >/dev/null
    ctl command "setblock 2 101 6 modern_industrialization:hv_diesel_generator" >/dev/null
    ctl command "setblock 3 101 6 modern_industrialization:steam_quarry" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 10.5 >/dev/null
    ctl look-at-block 0 101 6 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/slice-53-machines.png"
    [ -s "$SHOT_DIR/slice-53-machines.png" ] \
        || fail "the offscreen screenshot of the slice-53 machines was not written"
    echo "  screenshot: slice-53-machines.png (read-open by the agent, never committed)"
    # Slice 54: the new machine-loader blocks (the steel boiler, a steel hatch,
    # a transformer and a storage unit), one more frame of the same offscreen leg.
    ctl command "setblock -2 101 8 modern_industrialization:steel_boiler" >/dev/null
    ctl command "setblock -1 101 8 modern_industrialization:steel_item_input_hatch" >/dev/null
    ctl command "setblock 0 101 8 modern_industrialization:mv_lv_transformer" >/dev/null
    ctl command "setblock 1 101 8 modern_industrialization:mv_storage_unit" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 12.5 >/dev/null
    ctl look-at-block 0 101 8 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/slice-54-machines.png"
    [ -s "$SHOT_DIR/slice-54-machines.png" ] \
        || fail "the offscreen screenshot of the slice-54 machines was not written"
    echo "  screenshot: slice-54-machines.png (read-open by the agent, never committed)"
    # Slice 55: the new machine-loader machines (the steel furnace, the fusion
    # reactor, an LV storage unit and the trash can), one more frame of the same
    # offscreen leg.
    ctl command "setblock -1 101 10 modern_industrialization:fusion_reactor" >/dev/null
    ctl command "setblock 0 101 10 modern_industrialization:steel_furnace" >/dev/null
    ctl command "setblock 1 101 10 modern_industrialization:lv_storage_unit" >/dev/null
    ctl command "setblock 2 101 10 modern_industrialization:trash_can" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 14.5 >/dev/null
    ctl look-at-block 0 101 10 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/slice-55-machines.png"
    [ -s "$SHOT_DIR/slice-55-machines.png" ] \
        || fail "the offscreen screenshot of the slice-55 machines was not written"
    echo "  screenshot: slice-55-machines.png (read-open by the agent, never committed)"
    # Slice 58: the nuclear components (the casing pipe and the two hatches),
    # one more frame of the same offscreen leg.
    ctl command "setblock -1 101 12 modern_industrialization:nuclear_alloy_machine_casing_pipe" >/dev/null
    ctl command "setblock 0 101 12 modern_industrialization:nuclear_item_hatch" >/dev/null
    ctl command "setblock 1 101 12 modern_industrialization:nuclear_fluid_hatch" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 16.5 >/dev/null
    ctl look-at-block 0 101 12 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/slice-58-nuclear.png"
    [ -s "$SHOT_DIR/slice-58-nuclear.png" ] \
        || fail "the offscreen screenshot of the slice-58 nuclear blocks was not written"
    echo "  screenshot: slice-58-nuclear.png (read-open by the agent, never committed)"
    # Slice 59: the two casing pipes and the blastproof casing, one more frame
    # of the same offscreen leg.
    ctl command "setblock -1 101 14 modern_industrialization:bronze_machine_casing_pipe" >/dev/null
    ctl command "setblock 0 101 14 modern_industrialization:steel_machine_casing_pipe" >/dev/null
    ctl command "setblock 1 101 14 modern_industrialization:blastproof_casing" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 18.5 >/dev/null
    ctl look-at-block 0 101 14 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/slice-59-casings.png"
    [ -s "$SHOT_DIR/slice-59-casings.png" ] \
        || fail "the offscreen screenshot of the slice-59 blocks was not written"
    echo "  screenshot: slice-59-casings.png (read-open by the agent, never committed)"
    # Slice 60: the iridium casing pipe and the steel block, one more frame of
    # the same offscreen leg.
    ctl command "setblock -1 101 16 modern_industrialization:iridium_machine_casing_pipe" >/dev/null
    ctl command "setblock 0 101 16 modern_industrialization:steel_block" >/dev/null
    ctl command "setblock 1 101 16 modern_industrialization:plasma_handling_iridium_machine_casing" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 20.5 >/dev/null
    ctl look-at-block 0 101 16 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/slice-60-components.png"
    [ -s "$SHOT_DIR/slice-60-components.png" ] \
        || fail "the offscreen screenshot of the slice-60 blocks was not written"
    echo "  screenshot: slice-60-components.png (read-open by the agent, never committed)"
    # Slice 62: the four new blocks, one more frame of the same offscreen leg.
    ctl command "setblock -1 101 18 modern_industrialization:implosion_compressor" >/dev/null
    ctl command "setblock 0 101 18 modern_industrialization:large_tank_hatch" >/dev/null
    ctl command "setblock 1 101 18 modern_industrialization:industrial_tnt" >/dev/null
    ctl command "setblock 2 101 18 modern_industrialization:nuke" >/dev/null
    ctl wait 10
    ctl tp 0.5 100 22.5 >/dev/null
    ctl look-at-block 0 101 18 >/dev/null
    ctl wait 10
    ctl screenshot "$SHOT_DIR/slice-62-components.png"
    [ -s "$SHOT_DIR/slice-62-components.png" ] \
        || fail "the offscreen screenshot of the slice-62 blocks was not written"
    echo "  screenshot: slice-62-components.png (read-open by the agent, never committed)"
    stop_game
fi

echo "PASS: the coke oven's 3x3x3 shell of 22 bricks and three bronze hatches forms around its controller (formed true, missing 0, hatches 3): the input hatch feeds the run and the output hatch gives one coke for exactly 12,000 FE, the coal-dust recipe does the same, breaking one brick flips formed to false and freezes the run, a coil in the gap does not re-form it, a brick put back resumes the run, a hatch in a middle-ring position is refused, and /modern_industrialization recipes reads the coke oven kind's 2 data recipes back; the add-on's 3x3x4 shell of 17 bronze-plated bricks and 16 coil positions (two holding hatches) matches, one coil broken is missing 1 and a brick where a coil belongs is unformed; the energy hatch family's five tiers each hold their own buffer (LV 192,000, MV 768,000, HV 6,144,000, EV 49,152,000, SV i32::MAX FE) and clamp an over-fill, an LV energy input hatch holds a shell position while the middle ring refuses one, exactly 5,000 FE put into the hatch arrives in the controller's buffer, one 600-tick coke run pays exactly 12,000 FE out of the hatch while an 11,980 FE fill stalls 2 EU short and 20 more FE finish it, an LV energy output hatch drains the controller's buffer, the add-on's 3x3x4 shell takes an HV energy hatch and its readout names it, and the electric macerator still holds 32,000 FE (3,200 EU), runs a stone at $RATE FE/t for exactly $STONE_FE FE into one cobblestone, an iron ore for $IRON_ORE_FE FE into three raw iron, reaches $OVERCLOCK_RATE FE/t at efficiency $OVERCLOCK_TICKS while an ancient debris still costs 1600 EU (16,000 FE), makes nothing without energy and burns nothing without an input, and a half-finished run survives save and relaunch; the steam pair — a bronze macerator that makes nothing without steam and turns one stone into one cobblestone at $STEAM_RATE FE/t for exactly $STEAM_STONE_MB mB of its clamped $STEAM_CAPACITY_MB mB slot, and a bronze furnace that smelts cobblestone to stone and raw iron to an iron ingot for exactly $STEAM_FURNACE_MB mB each from smelting rows loaded at runtime from the game's own recipes (no vanilla-conversion block ships in the package; the carried table is the jar's 3 dust rows) while a fed but empty furnace burns nothing; the material chains — raw iron to at least one iron dust for exactly $RAW_IRON_FE FE in the electric macerator, coal crushed dust to at least one coal dust for exactly $CRUSHED_COAL_FE FE, bauxite crushed dust to at least one bauxite dust for exactly $CRUSHED_BAUXITE_FE FE with every new crushed dust (bauxite, chromium, lignite coal, manganese, monazite, salt) give-accepted, and iron dust to one iron ingot for exactly $STEAM_FURNACE_MB mB in the bronze furnace; the nine MI ore blocks (bauxite, lignite coal, monazite, salt and quartz) each place and read back and one bauxite ore makes exactly 3 bauxite crushed dust for exactly $ORE_FE FE; the 32 material ingots are each give-accepted and one tin ingot makes at least one tin dust for exactly $TIN_FE FE (readout 8000/32000 FE) while raw tin makes at least one tin dust for exactly $RAW_TIN_FE FE; the fifteen MI ore blocks for the nine ore -> raw materials each place and read back and one tin ore makes exactly 3 raw_tin for exactly $ORE_RAW_FE FE (readout 8000/32000 FE); the 25 double ingots are each give-accepted and one aluminum double ingot makes exactly 2 aluminum_dust for exactly $DOUBLE_ALUMINUM_FE FE (readout 6000/32000 FE); the 29 plates are each give-accepted and one aluminum plate makes exactly 1 aluminum_dust for exactly $PLATE_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 gears are each give-accepted and one aluminum gear makes exactly 2 aluminum_dust for exactly $GEAR_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 bolts and 10 tiny dusts are each give-accepted and one aluminum bolt makes exactly 2 aluminum_tiny_dust for exactly $BOLT_ALUMINUM_FE FE (readout 6000/32000 FE); the 16 rods and 6 new tiny dusts are each give-accepted and one aluminum rod makes exactly 4 aluminum_tiny_dust for exactly $ROD_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 wires and 7 new tiny dusts are each give-accepted and one aluminum wire makes exactly 4 aluminum_tiny_dust for exactly $WIRE_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 rings are each give-accepted and one aluminum ring makes exactly 4 aluminum_tiny_dust for exactly $RING_ALUMINUM_FE FE (readout 6000/32000 FE); the 32 MI nuggets and 12 new tiny dusts are each give-accepted and one aluminum nugget makes exactly 1 aluminum_tiny_dust for exactly $NUGGET_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 curved plates are each give-accepted and one aluminum curved plate makes exactly 1 aluminum_dust for exactly $CURVED_ALUMINUM_FE FE (readout 6000/32000 FE); the 9 large plates are each give-accepted and one aluminum large plate makes exactly 4 aluminum_dust for exactly $LARGE_ALUMINUM_FE FE (readout 6000/32000 FE); the 7 drill heads are each give-accepted and one aluminum drill head makes exactly 67 aluminum_tiny_dust for exactly $DRILL_ALUMINUM_FE FE (readout 6000/32000 FE); the 6 blades are each give-accepted and one aluminum blade makes exactly 5 aluminum_tiny_dust for exactly $BLADE_ALUMINUM_FE FE (readout 6000/32000 FE); the 6 rotors are each give-accepted and one aluminum rotor makes exactly 3 aluminum_dust for exactly $ROTOR_ALUMINUM_FE FE (readout 6000/32000 FE); the 21 dye rows run over vanilla inputs (every input give-accepted) and one ink sac makes exactly 1 black_dye and one lilac exactly 2 magenta_dye, each for exactly $DYE_FE FE (readout 8000/32000 FE); the 6 remnant rows run (every new input, output and tag member give-accepted, one coke makes exactly 1 coke_dust, one lignite coal exactly 1 lignite_coal_dust, one oak_log 12 wood_pulp, one white_terracotta 4 brick_dust, one white_wool 4 string and one lapis_dust 1 blue_dye, each for exactly $REMNANT_FE FE, readout 8000/32000 FE); the wiremill family — an electric wiremill at 10,000 FE makes exactly 2 aluminum_wire from one aluminum_plate for exactly $WIREMILL_FE FE (readout 6000/32000 FE) and the steel steam wiremill spends exactly $WIREMILL_MB mB of steam on the same row (readout 36000/40000 FE, 3600/4000 mB steam); the cutting machine family — an electric cutting machine at 10,000 FE makes exactly 6 oak_planks from one oak_log for exactly $CUTTING_FE FE and 1 mB of lubricant (readouts 8000/32000 FE, lubricant 9/16000 mB) and the steel steam cutting machine spends exactly $CUTTING_MB mB of steam on the same row (readout 38000/40000 FE, 3800/4000 mB steam, lubricant 9/16000 mB); the packer family — an electric packer at 10,000 FE makes exactly 1 iron_block from 9 iron_ingot plus an unconsumed packer_block_template for exactly $PACKER_FE FE (readout 6000/32000 FE) and the steel steam packer spends exactly $PACKER_MB mB of steam on the same row (readout 36000/40000 FE, 3600/4000 mB steam); the unpacker family — an electric unpacker at 10,000 FE makes exactly 9 iron_ingot from 1 iron_block for exactly $UNPACKER_FE FE (readout 6000/32000 FE) and the steel steam unpacker spends exactly $UNPACKER_MB mB of steam on the same row (readout 36000/40000 FE, 3600/4000 mB steam); the polarizer family — an electric polarizer at 20,000 FE makes exactly 1 cupronickel_wire_magnetic from one cupronickel_wire for exactly $POLARIZER_FE FE (readout 4000/32000 FE) and its two-input stainless row (one stainless_steel_rod and one neodymium_dust) costs exactly $POLARIZER_TWO_INPUT_FE FE over two buffers, stalling at 500 permille after the first, with both inputs consumed; the electric furnace smelts a runtime-loaded cobblestone row to exactly 1 stone and the carried iron dust row to exactly 1 iron_ingot, each for exactly $ELECTRIC_FURNACE_FE FE (readout 6000/32000 FE, input consumed) while a fed but empty furnace runs nothing; the electrolyzer family — an electrolyzer at a full 32,000 FE makes exactly 1 sodium_dust and 125 mB chlorine from 2 salt dust for exactly $ELECTROLYZER_SALT_FE FE (readout 0/32000 FE), 3,000 mB water make exactly 2,000 mB hydrogen and 1,000 mB oxygen for exactly $ELECTROLYZER_WATER_FE FE over two buffers (stalling at 666 permille after the first), and a fed but empty electrolyzer runs nothing; the centrifuge family — a centrifuge at a full 32,000 FE makes exactly 2 flint from 1 gravel for exactly $CENTRIFUGE_FLINT_FE FE (readout 8000/32000 FE), 200 mB naphtha make exactly 1 wax and 150 mB lubricant for exactly $CENTRIFUGE_WAX_FE FE (readout 16000/32000 FE), and a fed but empty centrifuge runs nothing; the distillery family — a distillery at a full 32,000 FE stalls at 500 permille after exactly one buffer then finishes its ethanol row for exactly $DISTILLERY_ETHANOL_FE FE over two buffers (readout 0/32000 FE, exactly 10 mB ethanol, sugar solution consumed), and a fed but empty distillery runs nothing; the chemical reactor family — a chemical reactor at a full 32,000 FE runs its sulfuric acid row to 0 FE (readout 0/32000 FE, exactly 500 mB sulfuric acid, sulfur dust + 200 mB oxygen + 200 mB water consumed), 3 item + 2 fluid inputs stall the random access memory row at 666 permille after one buffer then finish it for exactly $CHEMICAL_REACTOR_RAM_FE FE with exactly 2 random_access_memory, and a fed but empty chemical reactor runs nothing; the assembler family — an assembler at a full 32,000 FE runs its aluminum gear row (4 aluminum plates + 1 aluminum ring + 100 mB soldering alloy to exactly 2 aluminum_gear) for exactly $ASSEMBLER_GEAR_FE FE and takes nothing before its soldering alloy arrives, its vanilla blast furnace row (a furnace + 5 steel plates + 3 smooth stone to exactly 2 blast_furnace) costs exactly $ASSEMBLER_BLAST_FURNACE_FE FE with every input consumed, and a fed but empty assembler runs nothing; the machine components — the basic machine hull places and reads back, the tin, electrum and aluminum cables are give-accepted, the aluminum cable row (3 wires + 30 mB synthetic rubber to exactly 3 aluminum cables) costs exactly $ASSEMBLER_CABLE_FE FE with its rubber required, and the LV energy input hatch row (a hull + a tin cable to exactly 1 hatch) costs exactly $ASSEMBLER_HATCH_FE FE with its cable required, the turbo and advanced hulls and the steel casing place and read back, the analog and electronic circuits, the motor and the fluid pipes are give-accepted, the MV energy input hatch row (an advanced hull + an electrum cable to exactly 1 hatch) costs exactly $ASSEMBLER_MV_HATCH_FE FE with its cable required, the motor row (a magnetic steel rod + 2 steel rods + 2 tin cables + 4 copper wires to exactly 1 motor) costs exactly $ASSEMBLER_MOTOR_FE FE with every input consumed, the EV energy input hatch row (a highly advanced hull + an annealed copper cable to exactly 1 hatch) costs exactly $ASSEMBLER_EV_HATCH_FE FE with its cable required, and the bronze machine casing row (8 bronze plates + a bronze gear to exactly 1 bronze_machine_casing) costs exactly $ASSEMBLER_BRONZE_CASING_FE FE with every input consumed, the slice-45 superconductor hatch, advanced motor and item pipe rows each cost exactly their 16,000 FE with every input consumed, the fire clay bricks and steel tank place and read back while the conveyor, diode, large advanced pump, resistor and analog circuit board are give-accepted, the bronze furnace row (5 bronze plates + a furnace + 3 fire clay bricks to exactly 1 bronze_furnace) costs exactly $ASSEMBLER_BRONZE_FURNACE_FE FE with its bricks required, the assembler row (4 robot arms + 2 analog circuits + 2 conveyors + a hull to exactly 1 assembler) costs exactly $ASSEMBLER_ASSEMBLER_FE FE with every input consumed, the bronze and aluminum tanks place and read back while the electronic circuit board, electrum fine wire, large advanced motor, transistor and cadmium battery are give-accepted, the bronze fluid hatch row (a tank + a casing to exactly 1 bronze_fluid_input_hatch) costs exactly $ASSEMBLER_BRONZE_FLUID_HATCH_FE FE with its tank required, the large advanced motor row costs exactly $ASSEMBLER_LARGE_ADVANCED_MOTOR_FE FE with every input consumed, the transistor row makes exactly 2 transistors for exactly $ASSEMBLER_TRANSISTOR_FE FE, the digital circuit board, inductor, invar rotary blade, op amp, piston, plutonium battery and processing unit board are give-accepted, and the inductor row makes exactly 4 inductors, the op amp row exactly 1 op amp and the piston row exactly 1 piston, each for exactly $ASSEMBLER_INDUCTOR_FE FE with every input consumed, the titanium tank and superconductor coil place and read back while the redstone battery, silicon battery, small heat exchanger, and gate and arithmetic logic unit are give-accepted, and the redstone battery row makes exactly 1 redstone battery for exactly $ASSEMBLER_LV_BATTERY_FE FE, the LV machine hull row exactly 1 basic machine hull for exactly $ASSEMBLER_LV_HULL_FE FE with its redstone batteries required, and the superconductor coil row exactly 1 superconductor coil for exactly $ASSEMBLER_SUPERCONDUCTOR_COIL_FE FE, every input consumed; the clean stainless steel and plasma handling iridium machine casings and the stainless steel tank place and read back while the capacitor, cooling cell, not gate, or gate, quantum circuit board, rubber sheet, singularity, sodium battery, cupronickel cable and kanthal cable are give-accepted, and the capacitor row makes exactly 4 capacitors, the not gate row exactly 1 not gate and the cupronickel cable row exactly 3 cupronickel cables with its rubber required, each for exactly $ASSEMBLER_CAPACITOR_FE FE, $ASSEMBLER_NOT_GATE_FE FE and $ASSEMBLER_CUPRONICKEL_CABLE_FE FE, every input consumed; the advanced, highly advanced, quantum and turbo machine casings place and read back while the five upgrades, the memory management unit, the qubit, the cadmium control rod, the large heat exchanger, the copper cable, the platinum cable and the silver cable are give-accepted, and the advanced machine casing row makes exactly 1 advanced machine casing, the basic upgrade row exactly 4 basic upgrades and the copper cable row exactly 3 copper cables with its rubber required, each for exactly $ASSEMBLER_ADVANCED_CASING_FE FE, $ASSEMBLER_BASIC_UPGRADE_FE FE and $ASSEMBLER_COPPER_CABLE_FE FE, every input consumed; the fusion chamber, frostproof, heatproof, nuclear, solid titanium, stainless steel pipe and titanium pipe machine casings, the titanium barrel and the forge hammer place and read back while the nuclear alloy large plate, the air intake, the aluminum drill and the advanced, turbo and highly advanced item and fluid input hatches are give-accepted, and the frostproof machine casing row makes exactly 1 frostproof machine casing, the forge hammer row exactly 2 forge hammers and the advanced item input hatch row exactly 1 advanced item input hatch with its hull required, each for exactly $ASSEMBLER_FROSTPROOF_CASING_FE FE, $ASSEMBLER_FORGE_HAMMER_FE FE and $ASSEMBLER_ADVANCED_ITEM_HATCH_FE FE, every input consumed; the bronze, large steam, advanced large steam and high pressure large steam boilers, the HV steam turbine, the HV diesel generator and the steam quarry place and read back, and the bronze boiler row (4 bronze plates + a bronze tank + 3 fire clay bricks + a furnace to exactly 1 bronze boiler) costs exactly $ASSEMBLER_BRONZE_BOILER_FE FE with every input consumed; the slice-55 machine-loader machines (steel furnace, water pumps, quarry, tower, exchanger, freezer, blast furnace, fusion reactor, turbines, generators, pressurizer, reactor, rig, polarizer, replicator, chest, trash can, transformer and storage unit) place and read back and the steel furnace row (5 steel plates + a furnace + 3 fire clay bricks to exactly 1 steel furnace) costs exactly $ASSEMBLER_STEEL_FURNACE_FE FE with every input consumed; the assembler lock pins the black item pipe row so it runs: 6 bronze curved plates + a black dye + 2 steel gears make exactly 16 black item pipes for exactly $ASSEMBLER_DYE_PIPE_FE FE with every input consumed, while unlocked the black item pipe row is carried and the first-match scan runs the plain item pipe row instead for the same six bronze curved plates and two steel gears (16 item pipes for the same FE), keeping the black dye; the nuclear components (the nuclear alloy casing pipe and the two nuclear hatches) place and read back while the five fuel rods are give-accepted, and the nuclear item hatch row (8 nuclear alloy plates + a highly advanced item input hatch to exactly 1 nuclear item hatch) costs exactly $ASSEMBLER_NUCLEAR_HATCH_FE FE with every input consumed; the casing pipes and the blastproof casing place and read back while the blastproof alloy plate is give-accepted, and the bronze casing pipe row (1 bronze machine casing + 6 bronze curved plates to exactly 2 bronze machine casing pipes) costs exactly $ASSEMBLER_CASING_PIPE_FE FE with every input consumed; the iridium casing pipe and the steel block place and read back while the copper and platinum fine wires, the blastproof alloy large plate and the ultradense metal ball are give-accepted, and the iridium casing pipe row (a plasma handling iridium machine casing + 6 iridium curved plates + 2 large advanced pumps to exactly 2 iridium machine casing pipes) costs exactly $ASSEMBLER_IRIDIUM_PIPE_FE FE with every input consumed; the iron tank row (8 iron plates + a red stained glass member of c:glass_blocks to exactly 1 iron tank) costs exactly $ASSEMBLER_TANK_GLASS_FE FE with every input consumed; the barrel row (6 oak planks + a cherry slab member of wooden_slabs to exactly 2 barrels) costs exactly $ASSEMBLER_BARREL_SLAB_FE FE with every input consumed; the implosion compressor, large tank hatch, industrial TNT and nuke place and read back while the overdrive and redstone control modules and the steel upgrade are give-accepted; the bronze furnace smelts a tag member (oak log) into charcoal and a listed tool (iron pickaxe) into an iron nugget, each for exactly $STEAM_FURNACE_MB mB; one .hmod carries the blocks, the data and the behaviour"
