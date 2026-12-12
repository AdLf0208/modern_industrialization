#!/usr/bin/env bash
# In-game check for Modern Industrialization slice 2: the coke oven multiblock, plus
# slice 1's electric macerator as the regression.
#
# Since the SDK migration (2026-11-18) the mod is one flat `.hmod` that the launcher
# compiles into the game, so this script needs a game the launcher built with it:
#
#   ports/tools/launcher-game.sh build modern_industrialization
#   eval "$(ports/tools/launcher-game.sh env modern_industrialization)"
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
set -Eeuo pipefail
export LC_ALL=C
[ -z "${MI_DEBUG:-}" ] || set -x

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/modern_industrialization
PIN_BIN=$CLONE/ports/_shared/bin/horizon-11cd443
CTL=${CTL:-$PIN_BIN/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
# `/tmp` is a 7.5 GB tmpfs that has been 100 % full; `launcher-game.sh env`
# exports E2E_TMP under `~/.cache/horizon-e2e/scratch`, and `SOCK` follows it.
E2E_TMP=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$E2E_TMP/modern_industrialization-e2e.sock}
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

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || {
    echo "GAME is unset: the SDK package is compiled into the game by the launcher." >&2
    echo "  ports/tools/launcher-game.sh build modern_industrialization" >&2
    echo "  eval \"\$(ports/tools/launcher-game.sh env modern_industrialization)\"" >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

mkdir -p "$E2E_TMP"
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

launch() { # launch [WORLD]
    local world=${1:-$WORLD}
    rm -f "$SOCK"
    cd "$SCRATCH"
    echo "  launch: the launcher-built game carries the package; no --dev-mod" >&2
    "$CTL" --socket "$SOCK" launch --game "$GAME" --world "$world" --seed 20261105 --creative \
        --headless --wait --resources "$RES" >/dev/null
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
# capacity); EXPECTED_REPLY is what the control must answer.
set_energy() { # X Y Z AMOUNT [EXPECTED_REPLY]
    local want=$4 expect=${5:-$4} out
    say "modern_industrialization energy $want $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 20 | jq -r '.chat[]' || true)
        if grep -q "Energy set to $expect FE." <<<"$out"; then
            echo "  set_energy($1,$2,$3) = $expect FE"
            return
        fi
    done
    fail "could not set $1,$2,$3 to $want FE (expected the reply '$expect')"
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
set_efficiency() { # X Y Z TICKS
    local want=$4 out
    say "modern_industrialization efficiency $want $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 20 | jq -r '.chat[]' || true)
        if grep -q "Efficiency set to $want ticks." <<<"$out"; then
            echo "  set_efficiency($1,$2,$3) = $want"
            return
        fi
    done
    fail "could not set the efficiency of $1,$2,$3 to $want"
}

# set_fluid X Y Z AMOUNT: the harness control
# `/modern_industrialization fluid`, which fills the mixer's first
# input tank with water (clamped at the tank's 16,000 mB).
set_fluid() { # X Y Z AMOUNT
    local want=$4 out
    say "modern_industrialization fluid $want $1 $2 $3"
    for _ in $(seq 1 20); do
        ctl wait 2 >/dev/null
        out=$(ctl messages 20 | jq -r '.chat[]' || true)
        if grep -q "Fluid set to $want mB water." <<<"$out"; then
            echo "  set_fluid($1,$2,$3) = $want mB water"
            return
        fi
    done
    fail "could not set the fluid tank at $1,$2,$3 to $want mB water"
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
        echo "  SELFTEST: expecting the unformed oven to have burned its coal and made coke (this must fail)"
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
    [ "$(progress_of "$after")" -gt 0 ] || fail "the saved run was lost: $after"
    [ "$(progress_of "$after")" -lt 1000 ] || fail "the saved run finished during the relaunch: $after"
    [ "$(active_of "$after")" = "modern_industrialization:diamond_to_diamond_dust" ] \
        || fail "the saved recipe was lost: $after"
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
        echo "  SELFTEST: expecting the steam-less macerator to have processed its stone (this must fail)"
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
# The material chains (slice 6): crushed dusts and the iron dust row
# ---------------------------------------------------------------------------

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
        echo "  SELFTEST: expecting the mixer to have made no cyan dye (this must fail)"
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
        echo "  SELFTEST: expecting the bronze steam mixer to have made no cyan dye (this must fail)"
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
        echo "  SELFTEST: expecting the electric compressor to have made no aluminum plate (this must fail)"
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
        echo "  SELFTEST: expecting the bronze steam compressor to have made no aluminum plate (this must fail)"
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
        echo "  SELFTEST: expecting the coke to have made no coke dust (this must fail)"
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
        echo "  SELFTEST: expecting the lignite coal to have made no lignite coal dust (this must fail)"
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
        echo "  SELFTEST: expecting the oak log to have made no wood pulp (this must fail)"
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
        echo "  SELFTEST: expecting the white terracotta to have made no brick dust (this must fail)"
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
        echo "  SELFTEST: expecting the white wool to have made no string (this must fail)"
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
        echo "  SELFTEST: expecting the lapis dust to have made no blue dye (this must fail)"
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
        echo "  SELFTEST: expecting the ink sac to have made no black dye (this must fail)"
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
        echo "  SELFTEST: expecting the lilac to have made no magenta dye (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum rotor to have made no aluminum dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum blade to have made no aluminum tiny dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum drill head to have made no aluminum tiny dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum large plate to have made no aluminum dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum curved plate to have made no aluminum dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum nugget to have made no aluminum tiny dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum ring to have made no aluminum tiny dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum wire to have made no aluminum tiny dust (this must fail)"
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
        echo "  SELFTEST: expecting the loaded cobblestone smelt to have made no stone (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum rod to have made no aluminum tiny dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum bolt to have made no aluminum tiny dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum gear to have made no aluminum dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum plate to have made no aluminum dust (this must fail)"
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
        echo "  SELFTEST: expecting the aluminum double ingot to have made no aluminum dust (this must fail)"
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
        echo "  SELFTEST: expecting the tin ore to have made no raw tin (this must fail)"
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
        echo "  SELFTEST: expecting the tin ingot to have made no tin dust (this must fail)"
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
        echo "  SELFTEST: expecting the bauxite ore to have made no crushed dust (this must fail)"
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
        echo "  SELFTEST: expecting the bauxite crushed dust to have made no bauxite dust (this must fail)"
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
        echo "  SELFTEST: expecting the raw iron to have made no iron dust (this must fail)"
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
    material_legs
fi

if [ "$SELFTEST" = 1 ]; then
    echo "SELFTEST finished without failing (this is a bug in the test)"
    exit 1
fi
echo "PASS: the coke oven's 3x3x3 shell of 22 bricks and three bronze hatches forms around its controller (formed true, missing 0, hatches 3): the input hatch feeds the run and the output hatch gives one coke for exactly 12,000 FE, the coal-dust recipe does the same, breaking one brick flips formed to false and freezes the run, a coil in the gap does not re-form it, a brick put back resumes the run, a hatch in a middle-ring position is refused, and /modern_industrialization recipes reads the coke oven kind's 2 data recipes back; the add-on's 3x3x4 shell of 17 bronze-plated bricks and 16 coil positions (two holding hatches) matches, one coil broken is missing 1 and a brick where a coil belongs is unformed; the energy hatch family's five tiers each hold their own buffer (LV 192,000, MV 768,000, HV 6,144,000, EV 49,152,000, SV i32::MAX FE) and clamp an over-fill, an LV energy input hatch holds a shell position while the middle ring refuses one, exactly 5,000 FE put into the hatch arrives in the controller's buffer, one 600-tick coke run pays exactly 12,000 FE out of the hatch while an 11,980 FE fill stalls 2 EU short and 20 more FE finish it, an LV energy output hatch drains the controller's buffer, the add-on's 3x3x4 shell takes an HV energy hatch and its readout names it, and the electric macerator still holds 32,000 FE (3,200 EU), runs a stone at $RATE FE/t for exactly $STONE_FE FE into one cobblestone, an iron ore for $IRON_ORE_FE FE into three raw iron, reaches $OVERCLOCK_RATE FE/t at efficiency $OVERCLOCK_TICKS while an ancient debris still costs 1600 EU (16,000 FE), makes nothing without energy and burns nothing without an input, and a half-finished run survives save and relaunch; the steam pair — a bronze macerator that makes nothing without steam and turns one stone into one cobblestone at $STEAM_RATE FE/t for exactly $STEAM_STONE_MB mB of its clamped $STEAM_CAPACITY_MB mB slot, and a bronze furnace that smelts cobblestone to stone and raw iron to an iron ingot for exactly $STEAM_FURNACE_MB mB each from smelting rows loaded at runtime from the game's own recipes (no vanilla-conversion block ships in the package; the carried table is the jar's 3 dust rows) while a fed but empty furnace burns nothing; the material chains — raw iron to at least one iron dust for exactly $RAW_IRON_FE FE in the electric macerator, coal crushed dust to at least one coal dust for exactly $CRUSHED_COAL_FE FE, bauxite crushed dust to at least one bauxite dust for exactly $CRUSHED_BAUXITE_FE FE with every new crushed dust (bauxite, chromium, lignite coal, manganese, monazite, salt) give-accepted, and iron dust to one iron ingot for exactly $STEAM_FURNACE_MB mB in the bronze furnace; the nine MI ore blocks (bauxite, lignite coal, monazite, salt and quartz) each place and read back and one bauxite ore makes exactly 3 bauxite crushed dust for exactly $ORE_FE FE; the 32 material ingots are each give-accepted and one tin ingot makes at least one tin dust for exactly $TIN_FE FE (readout 8000/32000 FE) while raw tin makes at least one tin dust for exactly $RAW_TIN_FE FE; the fifteen MI ore blocks for the nine ore -> raw materials each place and read back and one tin ore makes exactly 3 raw_tin for exactly $ORE_RAW_FE FE (readout 8000/32000 FE); the 25 double ingots are each give-accepted and one aluminum double ingot makes exactly 2 aluminum_dust for exactly $DOUBLE_ALUMINUM_FE FE (readout 6000/32000 FE); the 29 plates are each give-accepted and one aluminum plate makes exactly 1 aluminum_dust for exactly $PLATE_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 gears are each give-accepted and one aluminum gear makes exactly 2 aluminum_dust for exactly $GEAR_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 bolts and 10 tiny dusts are each give-accepted and one aluminum bolt makes exactly 2 aluminum_tiny_dust for exactly $BOLT_ALUMINUM_FE FE (readout 6000/32000 FE); the 16 rods and 6 new tiny dusts are each give-accepted and one aluminum rod makes exactly 4 aluminum_tiny_dust for exactly $ROD_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 wires and 7 new tiny dusts are each give-accepted and one aluminum wire makes exactly 4 aluminum_tiny_dust for exactly $WIRE_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 rings are each give-accepted and one aluminum ring makes exactly 4 aluminum_tiny_dust for exactly $RING_ALUMINUM_FE FE (readout 6000/32000 FE); the 32 MI nuggets and 12 new tiny dusts are each give-accepted and one aluminum nugget makes exactly 1 aluminum_tiny_dust for exactly $NUGGET_ALUMINUM_FE FE (readout 6000/32000 FE); the 10 curved plates are each give-accepted and one aluminum curved plate makes exactly 1 aluminum_dust for exactly $CURVED_ALUMINUM_FE FE (readout 6000/32000 FE); the 9 large plates are each give-accepted and one aluminum large plate makes exactly 4 aluminum_dust for exactly $LARGE_ALUMINUM_FE FE (readout 6000/32000 FE); the 7 drill heads are each give-accepted and one aluminum drill head makes exactly 67 aluminum_tiny_dust for exactly $DRILL_ALUMINUM_FE FE (readout 6000/32000 FE); the 6 blades are each give-accepted and one aluminum blade makes exactly 5 aluminum_tiny_dust for exactly $BLADE_ALUMINUM_FE FE (readout 6000/32000 FE); the 6 rotors are each give-accepted and one aluminum rotor makes exactly 3 aluminum_dust for exactly $ROTOR_ALUMINUM_FE FE (readout 6000/32000 FE); the 21 dye rows run over vanilla inputs (every input give-accepted) and one ink sac makes exactly 1 black_dye and one lilac exactly 2 magenta_dye, each for exactly $DYE_FE FE (readout 8000/32000 FE); the 6 remnant rows run (every new input, output and tag member give-accepted, one coke makes exactly 1 coke_dust, one lignite coal exactly 1 lignite_coal_dust, one oak_log 12 wood_pulp, one white_terracotta 4 brick_dust, one white_wool 4 string and one lapis_dust 1 blue_dye, each for exactly $REMNANT_FE FE, readout 8000/32000 FE); one .hmod carries the blocks, the data and the behaviour"
