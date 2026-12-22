#!/usr/bin/env python3
"""Generate the machine-component content files (slices 42-44).

Slice 42: the basic machine hull -- a block and its item -- and the tin,
electrum and aluminum cables (items) from the jar. The hull is the machine
casing every ported machine model already draws; the jar also ships it as a
placeable block, so it is registered as one.

Slice 43 adds the next batch of the mod's own machine components the
assembler census ranks highest:
- three machine-part blocks (turbo machine hull, advanced machine hull,
  steel machine casing), the same cube-all shape as the basic hull;
- three machine-part items (analog circuit, motor, electronic circuit), flat
  generated items over the jar's own item textures;
- the 17 fluid pipe items of the jar's #modern_industrialization:fluid_pipes
  tag. Their jar item models are a `modern_industrialization:delegate` to
  `block/pipe`, which a content item model cannot express, so they render
  flat over the jar's fluid pipe texture -- a recorded deviation (the color
  variants are tinted in Java code upstream, which content cannot do).

Slice 44 registers the next census batch: the highly advanced machine hull
and the bronze machine casing (blocks), the advanced pump, large motor,
large pump, processing unit and robot arm (items), and the annealed copper
cable. The cables are listed here (again) so this generator reproduces every
cable it ever wrote: their jar item models delegate to `block/pipe`, so they
render flat over the jar's electricity pipe texture.

Slice 45 registers the next census batch: the quantum machine hull (a block),
the advanced motor, digital circuit, pump, quantum circuit and blastproof
alloy curved plate (items), the superconductor cable, and the 17 item pipe
items of the jar's #modern_industrialization:item_pipes tag (flat over the
jar's item pipe texture, the fluid pipe precedent).

Slice 46 registers the next census batch: fire clay bricks (a cube-all block)
and the steel tank (a block whose jar block model is plain JSON, carried with
its base/tank parent, while its jar item model is `minecraft:builtin/entity` --
a block-entity renderer content cannot express, so the item model parents the
block model: a recorded deviation), plus the conveyor, diode, large advanced
pump, resistor and analog circuit board items (flat generated items over the
jar's own item textures).

Slice 47 registers the next census batch: the bronze tank and the aluminum
tank (the steel tank's shape: jar blockstate and block model carried verbatim
over the already-carried base/tank parent, item model parenting the block model
because the jar's is `minecraft:builtin/entity`), plus the electronic circuit
board, electrum fine wire, large advanced motor, transistor and cadmium
battery items (flat generated items over the jar's own item textures).

Slice 48 registers the next census batch, seven items (flat generated items
over the jar's own item textures): the digital circuit board, inductor, invar
rotary blade, op amp, piston, plutonium battery and processing unit board.

Slice 49 registers the next census batch: the titanium tank (the tank shape:
jar blockstate and block model carried verbatim over base/tank, item model
parenting the block model because the jar's is `minecraft:builtin/entity`), the
superconductor coil (a cube_column block like the hand-carried cupronickel and
kanthal coils: jar blockstate and block model verbatim, item model parenting
it), and the redstone battery, silicon battery, small heat exchanger, and gate
and arithmetic logic unit items (flat generated items over the jar's own item
textures).

Slice 50 registers the next census batch: the clean stainless steel and
plasma handling iridium machine casings (the hull shape: cube-all blocks) and
the stainless steel tank (the tank shape), plus the capacitor, cooling cell,
not gate, or gate, quantum circuit board, rubber sheet, singularity and sodium
battery items and the cupronickel and kanthal cables (flat generated items
over the jar's own item textures; the cables over the electricity pipe
texture, the fluid pipe precedent). The singularity's texture is animated, so
its `.mcmeta` frame descriptor is carried with it.

Slice 51 registers the next census batch: the advanced, highly advanced, quantum
and turbo machine casings (the hull shape: cube-all blocks), the copper, platinum
and silver cables, and the basic, advanced, highly advanced, turbo and quantum
upgrade items, the memory management unit, the qubit, the cadmium control rod and
the large heat exchanger (flat generated items over the jar's own item textures).

Slice 52 registers the next census batch: the fusion chamber, frostproof,
heatproof, nuclear and solid titanium machine casings and the stainless steel
and titanium machine casing pipes (the hull shape: cube-all blocks), the
titanium barrel (the tank shape), the forge hammer (a plain-JSON block model
carried verbatim), the nuclear alloy large plate, air intake and aluminum drill
items, and the advanced, turbo and highly advanced item and fluid input
hatches (a casing cube with the jar's hatch side overlay, as the bronze and
energy hatches are drawn).

Slice 53 registers the seven machine-loader machines whose jar models are the
`modern_industrialization:machine` loader: the bronze boiler, the three large
steam boilers, the HV steam turbine, the HV diesel generator and the steam
quarry. As for the macerators and hatches, the port authors each model by hand
-- a casing cube with the jar's front overlay (and the diesel generator's top
overlay) -- because a content pack cannot run a custom model loader. Their
block declarations, self-drop loot tables, tags, tab entries and lang keys
follow the same shape as the other machine blocks.

Slice 54 registers the next machine-loader batch and the single-file machine
components the assembler census names: the steel boiler (a bricked-steel casing
whose jar casing is a cube_bottom_top -- fire clay bricks under, bricked steel
on the sides, steel machine casing on top -- with the boiler's front overlay)
and the high pressure advanced large steam boiler (clean stainless steel
casing, large boiler front); the ten steel and output item/fluid hatches; the
seven MV/LV..superconductor/EV transformers (side and top overlays); the four
storage units (side overlay) and the portable storage unit item; the iron and
quantum tanks and the large and configurable tanks; the bronze, steel,
aluminum, stainless steel, quantum and iron barrels; the six drills, the
nuclear alloy plate and the sixteen coloured ME wires. Every machine-loader
block is modelled by hand the same way: a casing cube plus the jar's thin
outer overlay quads. The ME wires' jar item models delegate to `block/pipe`
like the cables', so they render flat over the jar's ME pipe texture.

Slice 58 registers the nuclear components: the nuclear alloy machine casing
pipe (the hull shape: a cube-all block), the nuclear item and fluid input
hatches (a casing cube over nuclear_casing with the jar's hatch side overlay,
as the other hatches are drawn), and the five fuel rods (uranium, LE uranium,
HE uranium, LE MOX, HE MOX: flat generated items over the jar's own item
textures).

Slice 59 registers the machine casing pipes (bronze, steel: the hull shape,
cube-all blocks), the blastproof casing (the same cube-all shape) and the
blastproof alloy plate (a flat generated item over the jar's own item texture;
the c:plates/blastproof_alloy tag's one member).

Slice 60 registers the iridium machine casing pipe (the last casing pipe: the
hull shape, a cube-all block) and the steel block (the same shape), and the
copper and platinum fine wires, the blastproof alloy large plate and the
ultradense metal ball (flat generated items over the jar's own item textures).

Slice 62 registers the last machine components the assembler census still
names: the overdrive and redstone control module and the steel upgrade
items, the implosion compressor and large tank hatch (machine-loader
blocks), and the two explosive blocks industrial TNT and the nuke (the jar's
plain cube_bottom_top models over vanilla's TNT top and bottom and the mod's
own side textures).

    python3 tools/gen_machine_components.py            # write
    python3 tools/gen_machine_components.py --check    # exit 1 if anything differs
"""

from __future__ import annotations

import json
import sys
import zipfile
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
ASSETS = PORT / "assets/modern_industrialization"
DATA = PORT / "data/modern_industrialization"
JAR = PORT.parent / "_shared/licence-cache/Modern-Industrialization-2.5.12.jar"
NS = "modern_industrialization"

# The machine-part blocks: (block id, lang label). Each is a cube-all casing
# whose texture the port carries from the jar.
MACHINE_BLOCKS = [
    ("basic_machine_hull", "Basic Machine Hull"),
    ("turbo_machine_hull", "Turbo Machine Hull"),
    ("advanced_machine_hull", "Advanced Machine Hull"),
    ("steel_machine_casing", "Steel Machine Casing"),
    ("highly_advanced_machine_hull", "Highly Advanced Machine Hull"),
    ("bronze_machine_casing", "Bronze Machine Casing"),
    ("quantum_machine_hull", "Quantum Machine Hull"),
    ("fire_clay_bricks", "Fire Clay Bricks"),
    ("clean_stainless_steel_machine_casing", "Clean Stainless Steel Machine Casing"),
    ("plasma_handling_iridium_machine_casing", "Plasma Handling Iridium Machine Casing"),
    ("advanced_machine_casing", "Advanced Machine Casing"),
    ("highly_advanced_machine_casing", "Highly Advanced Machine Casing"),
    ("quantum_machine_casing", "Quantum Machine Casing"),
    ("turbo_machine_casing", "Turbo Machine Casing"),
    ("fusion_chamber", "Fusion Chamber"),
    ("frostproof_machine_casing", "Frostproof Machine Casing"),
    ("heatproof_machine_casing", "Heatproof Machine Casing"),
    ("nuclear_casing", "Nuclear Casing"),
    ("solid_titanium_machine_casing", "Solid Titanium Machine Casing"),
    ("stainless_steel_machine_casing_pipe", "Stainless Steel Machine Casing Pipe"),
    ("titanium_machine_casing_pipe", "Titanium Machine Casing Pipe"),
    ("trash_can", "Trash Can"),
    # Slice 58: the nuclear alloy casing pipe, the same cube-all shape.
    ("nuclear_alloy_machine_casing_pipe", "Nuclear Alloy Machine Casing Pipe"),
    # Slice 59: the bronze and steel casing pipes and the blastproof casing.
    ("bronze_machine_casing_pipe", "Bronze Machine Casing Pipe"),
    ("steel_machine_casing_pipe", "Steel Machine Casing Pipe"),
    ("blastproof_casing", "Blastproof Casing"),
    # Slice 60: the iridium casing pipe and the steel block.
    ("iridium_machine_casing_pipe", "Iridium Machine Casing Pipe"),
    ("steel_block", "Steel Block"),
]

# The tank blocks: their jar block model is plain JSON (carried verbatim with
# its parent) but their jar item model is `minecraft:builtin/entity` (a
# block-entity renderer), which content cannot express -- the item model
# parents the block model instead, a recorded deviation.
TANK_BLOCKS = [
    ("steel_tank", "Steel Tank"),
    ("bronze_tank", "Bronze Tank"),
    ("aluminum_tank", "Aluminum Tank"),
    ("titanium_tank", "Titanium Tank"),
    ("stainless_steel_tank", "Stainless Steel Tank"),
    ("iron_tank", "Iron Tank"),
    ("quantum_tank", "Quantum Tank"),
]

# The barrel blocks: a cube_column like the jar's, with an end and a side texture,
# so -- unlike the tanks -- their model is carried verbatim and both textures with it.
BARREL_BLOCKS = [
    ("titanium_barrel", "Titanium Barrel"),
    ("bronze_barrel", "Bronze Barrel"),
    ("steel_barrel", "Steel Barrel"),
    ("aluminum_barrel", "Aluminum Barrel"),
    ("stainless_steel_barrel", "Stainless Steel Barrel"),
    ("quantum_barrel", "Quantum Barrel"),
    ("iron_barrel", "Iron Barrel"),
]

# The coil blocks: cube_column models with a side and an end texture, like the
# hand-carried cupronickel and kanthal coils. Their jar blockstate, block model
# and item model are plain JSON, carried verbatim.
COIL_BLOCKS = [
    ("superconductor_coil", "Superconductor Coil"),
]

# The one plain-JSON block whose jar blockstate, block model and item model are
# carried verbatim (not a cube_all or a cube_column parent): the forge hammer,
# a four-element workbench model over its own texture.
VERBATIM_BLOCKS = [
    ("forge_hammer", "Forge Hammer"),
]

# The two explosive blocks: their jar block models are plain JSON over
# minecraft:block/cube_bottom_top (vanilla's TNT top and bottom, the mod's own
# side texture). (block id, lang label, side texture).
EXPLOSIVE_BLOCKS = [
    ("industrial_tnt", "Industrial TNT", "itnt"),
    ("nuke", "Nuke", "nuke"),
]

# The seven machine-loader machines: (block id, lang label, the casing texture
# its model draws, the jar overlay folder, whether the jar model has a top
# overlay). Their jar models are the `modern_industrialization:machine` loader,
# which composites the casing with the front/top overlays; a content pack cannot
# run a custom model loader, so -- like the macerators and hatches -- the port
# authors a plain casing cube with the jar's static front overlay (and the top
# one where the jar declares it). The `_active` variants are not carried: the
# blocks are inert content, with no active state to switch to.
MACHINE_LOADER_BLOCKS = [
    ("bronze_boiler", "Bronze Boiler", "casings/bricked_bronze", "boiler", False),
    ("large_steam_boiler", "Large Steam Boiler", "bronze_plated_bricks", "large_boiler", False),
    ("advanced_large_steam_boiler", "Advanced Large Steam Boiler", "bronze_plated_bricks", "large_boiler", False),
    ("high_pressure_large_steam_boiler", "High Pressure Large Steam Boiler", "clean_stainless_steel_machine_casing", "large_boiler", False),
    ("hv_steam_turbine", "HV Steam Turbine", "turbo_machine_hull", "steam_turbine", False),
    ("hv_diesel_generator", "HV Diesel Generator", "turbo_machine_hull", "diesel_generator", True),
    ("steam_quarry", "Steam Quarry", "steel_machine_casing", "steam_quarry", False),
    ("high_pressure_advanced_large_steam_boiler", "High Pressure Advanced Large Steam Boiler",
     "clean_stainless_steel_machine_casing", "large_boiler", False),
    ("large_tank", "Large Tank", "steel_machine_casing", "large_tank", False),
    # Slice 55: the remaining machine-loader machines. Their jar models are the
    # same `modern_industrialization:machine` loader; the casing column is the
    # texture its `casing` key resolves to (a block texture, or the hull), the
    # overlay column the folder of its front (and top) overlay, read from the
    # jar's models/block/<id>.json.
    ("steel_furnace", "Steel Furnace", "steel_machine_casing", "furnace", False),
    ("bronze_water_pump", "Bronze Water Pump", "bronze_machine_casing", "water_pump", True),
    ("electric_water_pump", "Electric Water Pump", "basic_machine_hull", "water_pump", True),
    ("electric_quarry", "Electric Quarry", "steel_machine_casing", "electric_quarry", False),
    ("distillation_tower", "Distillation Tower", "clean_stainless_steel_machine_casing", "distillation_tower", False),
    ("heat_exchanger", "Heat Exchanger", "stainless_steel_machine_casing_pipe", "heat_exchanger", False),
    ("vacuum_freezer", "Vacuum Freezer", "frostproof_machine_casing", "vacuum_freezer", False),
    ("electric_blast_furnace", "Electric Blast Furnace", "heatproof_machine_casing", "electric_blast_furnace", False),
    ("fusion_reactor", "Fusion Reactor", "highly_advanced_machine_hull", "fusion_reactor", False),
    ("large_steam_turbine", "Large Steam Turbine", "clean_stainless_steel_machine_casing", "steam_turbine", False),
    ("large_diesel_generator", "Large Diesel Generator", "solid_titanium_machine_casing", "diesel_generator", False),
    ("plasma_turbine", "Plasma Turbine", "plasma_handling_iridium_machine_casing", "steam_turbine", False),
    ("pressurizer", "Pressurizer", "titanium_machine_casing_pipe", "pressurizer", False),
    ("nuclear_reactor", "Nuclear Reactor", "nuclear_casing", "nuclear_reactor", False),
    ("oil_drilling_rig", "Oil Drilling Rig", "steel_machine_casing", "oil_drilling_rig", False),
    ("polarizer", "Polarizer", "basic_machine_hull", "polarizer", True),
    ("replicator", "Replicator", "quantum_machine_hull", "replicator", False),
    ("lv_steam_turbine", "LV Steam Turbine", "basic_machine_hull", "steam_turbine", False),
    ("mv_steam_turbine", "MV Steam Turbine", "advanced_machine_hull", "steam_turbine", False),
    ("lv_diesel_generator", "LV Diesel Generator", "basic_machine_hull", "diesel_generator", True),
    ("mv_diesel_generator", "MV Diesel Generator", "advanced_machine_hull", "diesel_generator", True),
    # Slice 62: the implosion compressor, the same front-overlay shape.
    ("implosion_compressor", "Implosion Compressor", "solid_titanium_machine_casing", "compressor", False),
]

# The steel boiler: its jar casing is a cube_bottom_top (fire clay bricks under,
# bricked steel on the sides, steel machine casing on top) instead of one
# texture, so it gets its own entry: (block id, lang label, the front overlay
# folder) and the three casing textures above.
STEEL_BOILER = ("steel_boiler", "Steel Boiler", "boiler")

# The machine-loader block with no overlay of its own: a plain casing cube
# whose jar model names no front texture, only the automatic-IO overlays this
# port does not draw. (block id, lang label, casing texture).
CASING_ONLY_BLOCKS = [
    ("configurable_tank", "Configurable Tank", "casings/configurable_tank"),
    ("configurable_chest", "Configurable Chest", "casings/steel_crate"),
]

# The item/fluid input hatches of the higher tiers: (block id, lang label, the
# casing texture its model draws, and the jar overlay folder). Their jar models
# are the `modern_industrialization:machine` loader, so -- like the energy
# hatches -- the port authors a plain casing cube with the jar's side overlay.
HATCH_BLOCKS = [
    ("advanced_item_input_hatch", "Advanced Item Input Hatch", "advanced_machine_casing", "hatch_item"),
    ("advanced_fluid_input_hatch", "Advanced Fluid Input Hatch", "advanced_machine_casing", "hatch_fluid"),
    ("turbo_item_input_hatch", "Turbo Item Input Hatch", "turbo_machine_casing", "hatch_item"),
    ("turbo_fluid_input_hatch", "Turbo Fluid Input Hatch", "turbo_machine_casing", "hatch_fluid"),
    ("highly_advanced_item_input_hatch", "Highly Advanced Item Input Hatch", "highly_advanced_machine_casing", "hatch_item"),
    ("highly_advanced_fluid_input_hatch", "Highly Advanced Fluid Input Hatch", "highly_advanced_machine_casing", "hatch_fluid"),
    ("steel_item_input_hatch", "Steel Item Input Hatch", "steel_machine_casing", "hatch_item"),
    ("steel_fluid_input_hatch", "Steel Fluid Input Hatch", "steel_machine_casing", "hatch_fluid"),
    ("steel_item_output_hatch", "Steel Item Output Hatch", "steel_machine_casing", "hatch_item"),
    ("steel_fluid_output_hatch", "Steel Fluid Output Hatch", "steel_machine_casing", "hatch_fluid"),
    ("advanced_item_output_hatch", "Advanced Item Output Hatch", "advanced_machine_casing", "hatch_item"),
    ("advanced_fluid_output_hatch", "Advanced Fluid Output Hatch", "advanced_machine_casing", "hatch_fluid"),
    ("turbo_item_output_hatch", "Turbo Item Output Hatch", "turbo_machine_casing", "hatch_item"),
    ("turbo_fluid_output_hatch", "Turbo Fluid Output Hatch", "turbo_machine_casing", "hatch_fluid"),
    ("highly_advanced_item_output_hatch", "Highly Advanced Item Output Hatch", "highly_advanced_machine_casing", "hatch_item"),
    ("highly_advanced_fluid_output_hatch", "Highly Advanced Fluid Output Hatch", "highly_advanced_machine_casing", "hatch_fluid"),
    # Slice 58: the nuclear input hatches over the nuclear casing.
    ("nuclear_item_hatch", "Nuclear Item Input Hatch", "nuclear_casing", "hatch_item"),
    ("nuclear_fluid_hatch", "Nuclear Fluid Input Hatch", "nuclear_casing", "hatch_fluid"),
    # Slice 62: the large tank hatch, the jar's hatch side overlay over steel.
    ("large_tank_hatch", "Large Tank Hatch", "steel_machine_casing", "hatch_fluid"),
]

# The transformers and storage units: machine-loader blocks whose jar models draw
# a side (and, for a transformer, a top) overlay over the tier's hull instead of a
# front one. (block id, lang label, casing texture, the jar overlay folder).
TRANSFORMER_BLOCKS = [
    ("mv_lv_transformer", "MV → LV Transformer", "advanced_machine_hull", "transformer"),
    ("mv_hv_transformer", "MV → HV Transformer", "advanced_machine_hull", "transformer"),
    ("hv_mv_transformer", "HV → MV Transformer", "turbo_machine_hull", "transformer"),
    ("hv_ev_transformer", "HV → EV Transformer", "turbo_machine_hull", "transformer"),
    ("ev_hv_transformer", "EV → HV Transformer", "highly_advanced_machine_hull", "transformer"),
    ("ev_superconductor_transformer", "EV → Superconductor Transformer", "highly_advanced_machine_hull", "transformer"),
    ("superconductor_ev_transformer", "Superconductor → EV Transformer", "quantum_machine_hull", "transformer"),
    ("lv_mv_transformer", "LV → MV Transformer", "advanced_machine_hull", "transformer"),
]
STORAGE_BLOCKS = [
    ("lv_storage_unit", "LV Storage Unit", "basic_machine_hull"),
    ("mv_storage_unit", "MV Storage Unit", "advanced_machine_hull"),
    ("hv_storage_unit", "HV Storage Unit", "turbo_machine_hull"),
    ("ev_storage_unit", "EV Storage Unit", "highly_advanced_machine_hull"),
    ("superconductor_storage_unit", "Superconductor Storage Unit", "quantum_machine_hull"),
]

# The machine-part items: (item id, lang label). The jar draws each with a
# plain generated item model over its own item texture.
COMPONENT_ITEMS = [
    ("analog_circuit", "Analog Circuit"),
    ("motor", "Motor"),
    ("electronic_circuit", "Electronic Circuit"),
    ("advanced_pump", "Advanced Pump"),
    ("large_motor", "Large Motor"),
    ("large_pump", "Large Pump"),
    ("processing_unit", "Processing Unit"),
    ("robot_arm", "Robot Arm"),
    ("advanced_motor", "Advanced Motor"),
    ("digital_circuit", "Digital Circuit"),
    ("pump", "Pump"),
    ("quantum_circuit", "Quantum Circuit"),
    ("blastproof_alloy_curved_plate", "Blastproof Alloy Curved Plate"),
    ("conveyor", "Conveyor"),
    ("diode", "Diode"),
    ("large_advanced_pump", "Large Advanced Pump"),
    ("resistor", "Resistor"),
    ("analog_circuit_board", "Analog Circuit Board"),
    ("electronic_circuit_board", "Electronic Circuit Board"),
    ("electrum_fine_wire", "Electrum Fine Wire"),
    ("large_advanced_motor", "Large Advanced Motor"),
    ("transistor", "Transistor"),
    ("cadmium_battery", "Cadmium Battery"),
    ("digital_circuit_board", "Digital Circuit Board"),
    ("inductor", "Inductor"),
    ("invar_rotary_blade", "Invar Rotary Blade"),
    ("op_amp", "Op Amp"),
    ("piston", "Piston"),
    ("plutonium_battery", "Plutonium Battery"),
    ("processing_unit_board", "Processing Unit Board"),
    ("redstone_battery", "Redstone Battery"),
    ("silicon_battery", "Silicon Battery"),
    ("small_heat_exchanger", "Small Heat Exchanger"),
    ("and_gate", "And Gate"),
    ("arithmetic_logic_unit", "Arithmetic Logic Unit"),
    ("capacitor", "Capacitor"),
    ("cooling_cell", "Cooling Cell"),
    ("not_gate", "Not Gate"),
    ("or_gate", "Or Gate"),
    ("quantum_circuit_board", "Quantum Circuit Board"),
    ("rubber_sheet", "Rubber Sheet"),
    ("singularity", "Singularity"),
    ("sodium_battery", "Sodium Battery"),
    ("basic_upgrade", "Basic Upgrade"),
    ("advanced_upgrade", "Advanced Upgrade"),
    ("highly_advanced_upgrade", "Highly Advanced Upgrade"),
    ("turbo_upgrade", "Turbo Upgrade"),
    ("quantum_upgrade", "Quantum Upgrade"),
    ("memory_management_unit", "Memory Management Unit"),
    ("qubit", "Qubit"),
    ("cadmium_control_rod", "Cadmium Control Rod"),
    ("large_heat_exchanger", "Large Heat Exchanger"),
    ("nuclear_alloy_large_plate", "Nuclear Alloy Large Plate"),
    ("air_intake", "Air Intake"),
    ("aluminum_drill", "Aluminum Drill"),
    ("nuclear_alloy_plate", "Nuclear Alloy Plate"),
    ("portable_storage_unit", "Portable Storage Unit"),
    ("bronze_drill", "Bronze Drill"),
    ("steel_drill", "Steel Drill"),
    ("copper_drill", "Copper Drill"),
    ("gold_drill", "Gold Drill"),
    ("titanium_drill", "Titanium Drill"),
    ("stainless_steel_drill", "Stainless Steel Drill"),
    # Slice 58: the five nuclear fuel rods.
    ("uranium_fuel_rod", "Uranium Fuel Rod"),
    ("le_uranium_fuel_rod", "LE Uranium Fuel Rod"),
    ("he_uranium_fuel_rod", "HE Uranium Fuel Rod"),
    ("le_mox_fuel_rod", "LE MOX Fuel Rod"),
    ("he_mox_fuel_rod", "HE MOX Fuel Rod"),
    # Slice 59: the blastproof alloy plate (the c:plates/blastproof_alloy tag member).
    ("blastproof_alloy_plate", "Blastproof Alloy Plate"),
    # Slice 60: the two fine wires, the blastproof large plate and the ultradense ball.
    ("copper_fine_wire", "Copper Fine Wire"),
    ("platinum_fine_wire", "Platinum Fine Wire"),
    ("blastproof_alloy_large_plate", "Blastproof Alloy Large Plate"),
    ("ultradense_metal_ball", "Ultradense Metal Ball"),
    # Slice 62: the last three machine components.
    ("overdrive_module", "Overdrive Module"),
    ("redstone_control_module", "Redstone Control Module"),
    ("steel_upgrade", "Steel Upgrade"),
]

# The item texture of a component whose jar item model does not read
# `item/<id>`: the redstone control module's model layers the "high" texture
# and switches to a "low" one through a predicate override, which a content
# item model cannot express -- the high texture is carried, a recorded
# deviation.
COMPONENT_TEXTURES = {
    "redstone_control_module": "item/redstone_control_module_high",
}

# The cables: (item id, lang label). Their jar item models delegate to
# `block/pipe` (a Java model loader), so each renders flat over the jar's
# electricity pipe texture -- a recorded deviation.
CABLES = [
    ("tin_cable", "Tin Cable"),
    ("electrum_cable", "Electrum Cable"),
    ("aluminum_cable", "Aluminum Cable"),
    ("annealed_copper_cable", "Annealed Copper Cable"),
    ("superconductor_cable", "Superconductor Cable"),
    ("cupronickel_cable", "Cupronickel Cable"),
    ("kanthal_cable", "Kanthal Cable"),
    ("copper_cable", "Copper Cable"),
    ("platinum_cable", "Platinum Cable"),
    ("silver_cable", "Silver Cable"),
]

# The 17 items of the jar's #modern_industrialization:fluid_pipes tag, in the
# tag's own order. The tag is the assembler's fluid pipe input.
FLUID_PIPES = [
    "fluid_pipe",
    "white_fluid_pipe",
    "light_gray_fluid_pipe",
    "gray_fluid_pipe",
    "black_fluid_pipe",
    "brown_fluid_pipe",
    "red_fluid_pipe",
    "orange_fluid_pipe",
    "yellow_fluid_pipe",
    "lime_fluid_pipe",
    "green_fluid_pipe",
    "cyan_fluid_pipe",
    "light_blue_fluid_pipe",
    "blue_fluid_pipe",
    "purple_fluid_pipe",
    "magenta_fluid_pipe",
    "pink_fluid_pipe",
]

# The 17 items of the jar's #modern_industrialization:item_pipes tag, in the
# tag's own order. The tag is the assembler's item pipe input.
ITEM_PIPES = [
    "item_pipe",
    "white_item_pipe",
    "light_gray_item_pipe",
    "gray_item_pipe",
    "black_item_pipe",
    "brown_item_pipe",
    "red_item_pipe",
    "orange_item_pipe",
    "yellow_item_pipe",
    "lime_item_pipe",
    "green_item_pipe",
    "cyan_item_pipe",
    "light_blue_item_pipe",
    "blue_item_pipe",
    "purple_item_pipe",
    "magenta_item_pipe",
    "pink_item_pipe",
]

# The 16 coloured ME wires. Their jar item models delegate to `block/pipe`, so
# each renders flat over the jar's ME pipe texture (the cables' precedent).
ME_WIRES = [
    "me_wire",
    "white_me_wire",
    "light_gray_me_wire",
    "gray_me_wire",
    "black_me_wire",
    "brown_me_wire",
    "red_me_wire",
    "orange_me_wire",
    "yellow_me_wire",
    "lime_me_wire",
    "green_me_wire",
    "cyan_me_wire",
    "light_blue_me_wire",
    "blue_me_wire",
    "purple_me_wire",
    "magenta_me_wire",
    "pink_me_wire",
]

# The one texture the fluid pipe item models use, as the jar ships it.
PIPE_TEXTURE = "assets/modern_industrialization/textures/block/pipes/fluid.png"
# The one texture the item pipe item models use, as the jar ships it.
ITEM_PIPE_TEXTURE = "assets/modern_industrialization/textures/block/pipes/item.png"
# The one texture the cable item models use, as the jar ships it.
CABLE_TEXTURE = "assets/modern_industrialization/textures/block/pipes/electricity.png"
# The one texture the ME wire item models use, as the jar ships it.
ME_WIRE_TEXTURE = "assets/modern_industrialization/textures/block/pipes/me.png"


def dump(value: object) -> str:
    return json.dumps(value, indent=2) + "\n"


def block_files(name: str) -> dict[Path, str]:
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = dump(
        {"variants": {"": {"model": f"{NS}:block/{name}"}}}
    )
    files[ASSETS / f"models/block/{name}.json"] = dump(
        {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/{name}"}}
    )
    files[ASSETS / f"models/item/{name}.json"] = dump({"parent": f"{NS}:block/{name}"})
    files[ASSETS / f"items/{name}.json"] = dump(
        {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}}
    )
    # The assembler's machine-block declaration shape (MachineRegistrationHelper):
    # an iron-block-like casing that needs the right tool and stone sounds.
    files[DATA / f"horizon/block/{name}.json"] = dump(
        {
            "template": "minecraft:iron_block",
            "properties": {
                "hardness": 4.0,
                "explosion_resistance": 6.0,
                "requires_tool": True,
                "sounds": "minecraft:stone",
            },
            "item": True,
        }
    )
    files[DATA / f"loot_table/blocks/{name}.json"] = dump(
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                    "condition": {"type": "minecraft:survives_explosion"},
                }
            ],
            "random_sequence": f"{NS}:blocks/{name}",
        }
    )
    return files


def explosive_block_files(name: str, side: str) -> dict[Path, str]:
    """An explosive block: the jar's cube_bottom_top model (vanilla's TNT top
    and bottom, the mod's own side texture) with the machine-block tail."""
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = dump(
        {"variants": {"": {"model": f"{NS}:block/{name}"}}}
    )
    files[ASSETS / f"models/block/{name}.json"] = dump(
        {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "top": "minecraft:block/tnt_top",
                "bottom": "minecraft:block/tnt_bottom",
                "side": f"{NS}:block/{side}",
            },
        }
    )
    return files | machine_block_tail(name)


def item_files(name: str, texture: str) -> dict[Path, str]:    return {
        ASSETS / f"items/{name}.json": dump(
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{name}"}}
        ),
        ASSETS / f"models/item/{name}.json": dump(
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:{texture}"},
            }
        ),
        DATA / f"horizon/item/{name}.json": dump({"template": "minecraft:paper"}),
    }


def jar_text(path: str) -> str:
    """One jar entry, decoded as text."""
    with zipfile.ZipFile(JAR) as jar:
        return jar.read(path).decode()


def tank_files(name: str) -> dict[Path, str]:
    """A tank block: the jar's blockstate and block model carried verbatim
    (plain JSON, with its base/tank parent), the item model parenting the block
    model because the jar's is `minecraft:builtin/entity` (a block-entity
    renderer content cannot express -- a recorded deviation)."""
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = jar_text(f"assets/{NS}/blockstates/{name}.json")
    files[ASSETS / f"models/block/{name}.json"] = jar_text(f"assets/{NS}/models/block/{name}.json")
    files[ASSETS / "models/base/tank.json"] = jar_text(f"assets/{NS}/models/base/tank.json")
    files[ASSETS / f"models/item/{name}.json"] = dump({"parent": f"{NS}:block/{name}"})
    files[ASSETS / f"items/{name}.json"] = dump(
        {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}}
    )
    # The same machine-block declaration shape as the hulls; no block entity.
    files[DATA / f"horizon/block/{name}.json"] = dump(
        {
            "template": "minecraft:iron_block",
            "properties": {
                "hardness": 4.0,
                "explosion_resistance": 6.0,
                "requires_tool": True,
                "sounds": "minecraft:stone",
            },
            "item": True,
        }
    )
    # The jar registers the tank in code, so it ships no loot table: a self-drop.
    files[DATA / f"loot_table/blocks/{name}.json"] = dump(
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                    "condition": {"type": "minecraft:survives_explosion"},
                }
            ],
            "random_sequence": f"{NS}:blocks/{name}",
        }
    )
    return files


def coil_files(name: str) -> dict[Path, str]:
    """A coil block: the jar's blockstate, block model and item model carried
    verbatim (a cube_column with a side and an end texture, like the
    cupronickel and kanthal coils already in the port). Its declaration is the
    existing coils' shape and its loot table a self-drop."""
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = jar_text(f"assets/{NS}/blockstates/{name}.json")
    files[ASSETS / f"models/block/{name}.json"] = jar_text(f"assets/{NS}/models/block/{name}.json")
    files[ASSETS / f"models/item/{name}.json"] = jar_text(f"assets/{NS}/models/item/{name}.json")
    files[ASSETS / f"items/{name}.json"] = dump(
        {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}}
    )
    files[DATA / f"horizon/block/{name}.json"] = dump(
        {
            "template": "minecraft:iron_block",
            "properties": {
                "hardness": 5.0,
                "explosion_resistance": 6.0,
                "requires_tool": True,
                "sounds": "minecraft:stone",
            },
            "item": True,
        }
    )
    files[DATA / f"loot_table/blocks/{name}.json"] = dump(
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                    "condition": {"type": "minecraft:survives_explosion"},
                }
            ],
            "random_sequence": f"{NS}:blocks/{name}",
        }
    )
    return files


def barrel_files(name: str) -> dict[Path, str]:
    """A barrel block: the jar's blockstate, cube_column block model and item
    model carried verbatim (the item model parents the block model because the
    jar's is `minecraft:builtin/entity`, the tanks' recorded deviation), the
    tanks' declaration shape and a self-drop loot table (the jar registers it
    in code)."""
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = jar_text(f"assets/{NS}/blockstates/{name}.json")
    files[ASSETS / f"models/block/{name}.json"] = jar_text(f"assets/{NS}/models/block/{name}.json")
    files[ASSETS / f"models/item/{name}.json"] = dump({"parent": f"{NS}:block/{name}"})
    files[ASSETS / f"items/{name}.json"] = dump(
        {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}}
    )
    files[DATA / f"horizon/block/{name}.json"] = dump(
        {
            "template": "minecraft:iron_block",
            "properties": {
                "hardness": 4.0,
                "explosion_resistance": 6.0,
                "requires_tool": True,
                "sounds": "minecraft:stone",
            },
            "item": True,
        }
    )
    files[DATA / f"loot_table/blocks/{name}.json"] = dump(
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                    "condition": {"type": "minecraft:survives_explosion"},
                }
            ],
            "random_sequence": f"{NS}:blocks/{name}",
        }
    )
    return files


def verbatim_block_files(name: str) -> dict[Path, str]:
    """A plain-JSON block: the jar's blockstate, block model and item model
    carried verbatim, the hulls' declaration shape and a self-drop loot table."""
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = jar_text(f"assets/{NS}/blockstates/{name}.json")
    files[ASSETS / f"models/block/{name}.json"] = jar_text(f"assets/{NS}/models/block/{name}.json")
    files[ASSETS / f"models/item/{name}.json"] = jar_text(f"assets/{NS}/models/item/{name}.json")
    files[ASSETS / f"items/{name}.json"] = dump(
        {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}}
    )
    files[DATA / f"horizon/block/{name}.json"] = dump(
        {
            "template": "minecraft:iron_block",
            "properties": {
                "hardness": 4.0,
                "explosion_resistance": 6.0,
                "requires_tool": True,
                "sounds": "minecraft:stone",
            },
            "item": True,
        }
    )
    files[DATA / f"loot_table/blocks/{name}.json"] = dump(
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                    "condition": {"type": "minecraft:survives_explosion"},
                }
            ],
            "random_sequence": f"{NS}:blocks/{name}",
        }
    )
    return files


# The casing cube and the thin side overlay the energy hatch generator draws.
HATCH_CUBE = {
    "from": [0, 0, 0],
    "to": [16, 16, 16],
    "faces": {
        side: {"uv": [0, 0, 16, 16], "texture": "#casing", "cullface": side}
        for side in ("north", "east", "south", "west", "up", "down")
    },
}
HATCH_SIDE_OVERLAY = {
    "name": "side_overlay",
    "from": [-0.06, -0.02, -0.06],
    "to": [16.06, 16.02, 16.06],
    "faces": {
        side: {"uv": [0, 0, 16, 16], "texture": "#side"}
        for side in ("north", "south", "east", "west")
    },
}


def hatch_files(name: str, casing: str, overlay: str) -> dict[Path, str]:
    """An input hatch: the bronze hatches' seven files, with the tier's casing
    texture and the jar's item/fluid hatch side overlay."""
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = dump(
        {"variants": {"": {"model": f"{NS}:block/{name}"}}}
    )
    files[ASSETS / f"models/block/{name}.json"] = dump(
        {
            "textures": {
                "particle": f"{NS}:block/{casing}",
                "casing": f"{NS}:block/{casing}",
                "side": f"{NS}:block/machines/{overlay}/overlay_side",
            },
            "render_type": "minecraft:cutout",
            "elements": [dict(HATCH_CUBE), dict(HATCH_SIDE_OVERLAY)],
        }
    )
    files[ASSETS / f"models/item/{name}.json"] = dump({"parent": f"{NS}:block/{name}"})
    files[ASSETS / f"items/{name}.json"] = dump(
        {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}}
    )
    files[DATA / f"horizon/block/{name}.json"] = dump(
        {
            "template": "minecraft:iron_block",
            "properties": {
                "hardness": 4.0,
                "explosion_resistance": 6.0,
                "requires_tool": True,
                "sounds": "minecraft:stone",
            },
            "item": True,
        }
    )
    files[DATA / f"loot_table/blocks/{name}.json"] = dump(
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                    "condition": {"type": "minecraft:survives_explosion"},
                }
            ],
            "random_sequence": f"{NS}:blocks/{name}",
        }
    )
    return files


# The thin outer quads a machine-loader model draws over its casing cube:
# the front face and, where the jar declares one, the top face (the same
# element shape as the hand-authored macerator models).
FRONT_OVERLAY = {
    "name": "front_overlay",
    "from": [0, 0, -0.05],
    "to": [16, 16, 0],
    "faces": {"north": {"uv": [0, 0, 16, 16], "texture": "#front"}},
}
TOP_OVERLAY = {
    "name": "top_overlay",
    "from": [0, 16, 0],
    "to": [16, 16.05, 16],
    "faces": {"up": {"uv": [0, 0, 16, 16], "texture": "#top"}},
}


def machine_loader_files(name: str, casing: str, overlay: str, has_top: bool) -> dict[Path, str]:
    """A machine-loader machine: the port-authored plain model (a casing cube
    with the jar's static front overlay, and its top overlay where the jar
    declares one), its blockstate, item model, item dispatch, machine-block
    declaration and self-drop loot table."""
    files: dict[Path, str] = {}
    textures = {
        "particle": f"{NS}:block/{casing}",
        "casing": f"{NS}:block/{casing}",
        "front": f"{NS}:block/machines/{overlay}/overlay_front",
    }
    elements = [dict(HATCH_CUBE), dict(FRONT_OVERLAY)]
    if has_top:
        textures["top"] = f"{NS}:block/machines/{overlay}/overlay_top"
        elements.append(dict(TOP_OVERLAY))
    files[ASSETS / f"blockstates/{name}.json"] = dump(
        {"variants": {"": {"model": f"{NS}:block/{name}"}}}
    )
    files[ASSETS / f"models/block/{name}.json"] = dump(
        {
            "textures": textures,
            "render_type": "minecraft:cutout",
            "elements": elements,
        }
    )
    return files | machine_block_tail(name)


def machine_block_tail(name: str) -> dict[Path, str]:
    """The item model, item dispatch, machine-block declaration and self-drop
    loot table every port-authored machine block shares."""
    files: dict[Path, str] = {}
    files[ASSETS / f"models/item/{name}.json"] = dump({"parent": f"{NS}:block/{name}"})
    files[ASSETS / f"items/{name}.json"] = dump(
        {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}}
    )
    files[DATA / f"horizon/block/{name}.json"] = dump(
        {
            "template": "minecraft:iron_block",
            "properties": {
                "hardness": 4.0,
                "explosion_resistance": 6.0,
                "requires_tool": True,
                "sounds": "minecraft:stone",
            },
            "item": True,
        }
    )
    files[DATA / f"loot_table/blocks/{name}.json"] = dump(
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                    "condition": {"type": "minecraft:survives_explosion"},
                }
            ],
            "random_sequence": f"{NS}:blocks/{name}",
        }
    )
    return files


def steel_boiler_files() -> dict[Path, str]:
    """The steel boiler: its jar casing is a cube_bottom_top (fire clay bricks
    under, bricked steel on the sides, steel machine casing on top) and its
    front overlay the boiler's, so its casing cube carries three textures."""
    name, _label, overlay = STEEL_BOILER
    cube = {
        "from": [0, 0, 0],
        "to": [16, 16, 16],
        "faces": {
            **{
                side: {"uv": [0, 0, 16, 16], "texture": "#side", "cullface": side}
                for side in ("north", "east", "south", "west")
            },
            "up": {"uv": [0, 0, 16, 16], "texture": "#top", "cullface": "up"},
            "down": {"uv": [0, 0, 16, 16], "texture": "#bottom", "cullface": "down"},
        },
    }
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = dump(
        {"variants": {"": {"model": f"{NS}:block/{name}"}}}
    )
    files[ASSETS / f"models/block/{name}.json"] = dump(
        {
            "textures": {
                "particle": f"{NS}:block/casings/bricked_steel",
                "side": f"{NS}:block/casings/bricked_steel",
                "top": f"{NS}:block/steel_machine_casing",
                "bottom": f"{NS}:block/fire_clay_bricks",
                "front": f"{NS}:block/machines/{overlay}/overlay_front",
            },
            "render_type": "minecraft:cutout",
            "elements": [cube, dict(FRONT_OVERLAY)],
        }
    )
    return files | machine_block_tail(name)


def transformer_files(name: str, casing: str) -> dict[Path, str]:
    """A transformer: the tier hull's casing cube with the jar's side overlay on
    its four horizontal faces and its top overlay on the up face."""
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = dump(
        {"variants": {"": {"model": f"{NS}:block/{name}"}}}
    )
    files[ASSETS / f"models/block/{name}.json"] = dump(
        {
            "textures": {
                "particle": f"{NS}:block/{casing}",
                "casing": f"{NS}:block/{casing}",
                "side": f"{NS}:block/machines/transformer/overlay_side",
                "top": f"{NS}:block/machines/transformer/overlay_top",
            },
            "render_type": "minecraft:cutout",
            "elements": [dict(HATCH_CUBE), dict(HATCH_SIDE_OVERLAY), dict(TOP_OVERLAY)],
        }
    )
    return files | machine_block_tail(name)


def storage_files(name: str, casing: str) -> dict[Path, str]:
    """A storage unit: the tier hull's casing cube with the jar's side overlay
    on its four horizontal faces."""
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = dump(
        {"variants": {"": {"model": f"{NS}:block/{name}"}}}
    )
    files[ASSETS / f"models/block/{name}.json"] = dump(
        {
            "textures": {
                "particle": f"{NS}:block/{casing}",
                "casing": f"{NS}:block/{casing}",
                "side": f"{NS}:block/machines/electric_storage/overlay_side",
            },
            "render_type": "minecraft:cutout",
            "elements": [dict(HATCH_CUBE), dict(HATCH_SIDE_OVERLAY)],
        }
    )
    return files | machine_block_tail(name)


def casing_only_files(name: str, casing: str) -> dict[Path, str]:
    """A machine-loader block whose model has no overlay to draw: one casing
    texture on every face."""
    files: dict[Path, str] = {}
    files[ASSETS / f"blockstates/{name}.json"] = dump(
        {"variants": {"": {"model": f"{NS}:block/{name}"}}}
    )
    files[ASSETS / f"models/block/{name}.json"] = dump(
        {
            "textures": {"particle": f"{NS}:block/{casing}", "casing": f"{NS}:block/{casing}"},
            "elements": [dict(HATCH_CUBE)],
        }
    )
    return files | machine_block_tail(name)


def jar_textures() -> dict[Path, bytes]:
    """The textures the new models use, as the jar ships them."""
    wanted = {
        f"assets/modern_industrialization/textures/block/{name}.png":
            ASSETS / f"textures/block/{name}.png"
        for name, _label in MACHINE_BLOCKS + TANK_BLOCKS
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/{name}_{part}.png":
            ASSETS / f"textures/block/{name}_{part}.png"
        for name, _label in COIL_BLOCKS
        for part in ("side", "top")
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/{name}_{part}.png":
            ASSETS / f"textures/block/{name}_{part}.png"
        for name, _label in BARREL_BLOCKS
        for part in ("side", "top")
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/{name}.png":
            ASSETS / f"textures/block/{name}.png"
        for name, _label in VERBATIM_BLOCKS
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/machines/{overlay}/overlay_side.png":
            ASSETS / f"textures/block/machines/{overlay}/overlay_side.png"
        for _name, _label, _casing, overlay in HATCH_BLOCKS
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/{casing}.png":
            ASSETS / f"textures/block/{casing}.png"
        for _name, _label, casing, _overlay, _top in MACHINE_LOADER_BLOCKS
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/{casing}.png":
            ASSETS / f"textures/block/{casing}.png"
        for _name, _label, casing in CASING_ONLY_BLOCKS
    }
    # The steel boiler's three casing textures (its jar casing is a cube_bottom_top)
    # and its front overlay.
    wanted |= {
        f"assets/modern_industrialization/textures/block/{casing}.png":
            ASSETS / f"textures/block/{casing}.png"
        for casing in ("casings/bricked_steel", "steel_machine_casing", "fire_clay_bricks",
                       f"machines/{STEEL_BOILER[2]}/overlay_front")
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/machines/{overlay}/overlay_front.png":
            ASSETS / f"textures/block/machines/{overlay}/overlay_front.png"
        for _name, _label, _casing, overlay, _top in MACHINE_LOADER_BLOCKS
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/machines/transformer/{part}.png":
            ASSETS / f"textures/block/machines/transformer/{part}.png"
        for part in ("overlay_side", "overlay_top")
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/machines/electric_storage/overlay_side.png":
            ASSETS / "textures/block/machines/electric_storage/overlay_side.png",
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/{casing}.png":
            ASSETS / f"textures/block/{casing}.png"
        for _name, _label, casing, _overlay in TRANSFORMER_BLOCKS
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/{casing}.png":
            ASSETS / f"textures/block/{casing}.png"
        for _name, _label, casing in STORAGE_BLOCKS
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/machines/{overlay}/overlay_top.png":
            ASSETS / f"textures/block/machines/{overlay}/overlay_top.png"
        for _name, _label, _casing, overlay, has_top in MACHINE_LOADER_BLOCKS if has_top
    }
    wanted |= {
        f"assets/modern_industrialization/textures/{texture}.png":
            ASSETS / f"textures/{texture}.png"
        for texture in (COMPONENT_TEXTURES.get(name, f"item/{name}")
                        for name, _label in COMPONENT_ITEMS)
    }
    wanted |= {
        f"assets/modern_industrialization/textures/block/{side}.png":
            ASSETS / f"textures/block/{side}.png"
        for _name, _label, side in EXPLOSIVE_BLOCKS
    }
    wanted[PIPE_TEXTURE] = ASSETS / "textures/block/pipes/fluid.png"
    wanted[ITEM_PIPE_TEXTURE] = ASSETS / "textures/block/pipes/item.png"
    wanted[CABLE_TEXTURE] = ASSETS / "textures/block/pipes/electricity.png"
    wanted[ME_WIRE_TEXTURE] = ASSETS / "textures/block/pipes/me.png"
    out: dict[Path, bytes] = {}
    with zipfile.ZipFile(JAR) as jar:
        names = set(jar.namelist())
        for source, target in wanted.items():
            out[target] = jar.read(source)
            # An animated texture's frame descriptor travels with it.
            if source + ".mcmeta" in names:
                out[target.with_name(target.name + ".mcmeta")] = jar.read(source + ".mcmeta")
    return out


def merge_lists() -> dict[Path, str]:
    """The shared files that gain the ids: the block tags, lang and the tab."""
    files: dict[Path, str] = {}
    block_ids = [
        f"{NS}:{name}"
        for name, *_ in MACHINE_BLOCKS + TANK_BLOCKS + BARREL_BLOCKS + COIL_BLOCKS + VERBATIM_BLOCKS + HATCH_BLOCKS + MACHINE_LOADER_BLOCKS
    ] + [
        f"{NS}:{name}"
        for name, *_ in [STEEL_BOILER] + CASING_ONLY_BLOCKS + TRANSFORMER_BLOCKS + STORAGE_BLOCKS
    ]
    for tag in ("mineable/pickaxe", "needs_stone_tool"):
        path = PORT / f"data/minecraft/tags/block/{tag}.json"
        data = json.loads(path.read_text())
        data["values"] = list(data["values"]) + [i for i in block_ids if i not in data["values"]]
        files[path] = dump(data)
    tab = DATA / "horizon/creative_tab/machines.json"
    data = json.loads(tab.read_text())
    ids = (
        block_ids
        + [f"{NS}:{name}" for name, _label in COMPONENT_ITEMS]
        + [f"{NS}:{name}" for name, _label in CABLES]
        + [f"{NS}:{name}" for name in FLUID_PIPES]
        + [f"{NS}:{name}" for name in ITEM_PIPES]
        + [f"{NS}:{name}" for name in ME_WIRES]
    )
    data["items"] = list(data["items"]) + [i for i in ids if i not in data["items"]]
    files[tab] = dump(data)
    lang = ASSETS / "lang/en_us.json"
    data = json.loads(lang.read_text())
    for name, label in MACHINE_BLOCKS + TANK_BLOCKS + BARREL_BLOCKS + VERBATIM_BLOCKS:
        data[f"block.{NS}.{name}"] = label
    for name, label, _casing, _overlay, _top in MACHINE_LOADER_BLOCKS:
        data[f"block.{NS}.{name}"] = label
    for name, label, _casing, _overlay in HATCH_BLOCKS:
        data[f"block.{NS}.{name}"] = label
    for name, label in COIL_BLOCKS:
        # The existing coils carry both names (the block and its item).
        data[f"block.{NS}.{name}"] = label
        data[f"item.{NS}.{name}"] = label
    for name, label in COMPONENT_ITEMS:
        data[f"item.{NS}.{name}"] = label
    for name, label in CABLES:
        data[f"item.{NS}.{name}"] = label
    data[f"tag.{NS}.fluid_pipes"] = "Fluid Pipes"
    for name in FLUID_PIPES:
        color = name.removesuffix("_fluid_pipe").replace("_", " ").title()
        data[f"item.{NS}.{name}"] = f"{color} Fluid Pipe" if color else "Fluid Pipe"
    data[f"tag.{NS}.item_pipes"] = "Item Pipes"
    for name in ITEM_PIPES:
        color = name.removesuffix("_item_pipe").replace("_", " ").title()
        data[f"item.{NS}.{name}"] = f"{color} Item Pipe" if color else "Item Pipe"
    data[f"block.{NS}.{STEEL_BOILER[0]}"] = STEEL_BOILER[1]
    for name, label, _casing in CASING_ONLY_BLOCKS:
        data[f"block.{NS}.{name}"] = label
    for name, label, _casing, _overlay in TRANSFORMER_BLOCKS:
        data[f"block.{NS}.{name}"] = label
    for name, label, _casing in STORAGE_BLOCKS:
        data[f"block.{NS}.{name}"] = label
    for name in ME_WIRES:
        color = name.removesuffix("_me_wire").replace("_", " ").title()
        data[f"item.{NS}.{name}"] = f"{color} ME Wire" if color else "ME Wire"
    files[lang] = dump(dict(sorted(data.items())))
    return files


def main() -> int:
    check = "--check" in sys.argv[1:]
    files: dict[Path, str] = {}
    for name, _label in MACHINE_BLOCKS:
        files |= block_files(name)
    for name, _label in TANK_BLOCKS:
        files |= tank_files(name)
    for name, _label in BARREL_BLOCKS:
        files |= barrel_files(name)
    for name, _label in COIL_BLOCKS:
        files |= coil_files(name)
    for name, _label in VERBATIM_BLOCKS:
        files |= verbatim_block_files(name)
    for name, _label, side in EXPLOSIVE_BLOCKS:
        files |= explosive_block_files(name, side)
    for name, _label, casing, overlay in HATCH_BLOCKS:
        files |= hatch_files(name, casing, overlay)
    for name, _label, casing, overlay, has_top in MACHINE_LOADER_BLOCKS:
        files |= machine_loader_files(name, casing, overlay, has_top)
    files |= steel_boiler_files()
    for name, _label, casing in CASING_ONLY_BLOCKS:
        files |= casing_only_files(name, casing)
    for name, _label, casing, _overlay in TRANSFORMER_BLOCKS:
        files |= transformer_files(name, casing)
    for name, _label, casing in STORAGE_BLOCKS:
        files |= storage_files(name, casing)
    for name, _label in COMPONENT_ITEMS:
        files |= item_files(name, COMPONENT_TEXTURES.get(name, f"item/{name}"))
    for name, _label in CABLES:
        files |= item_files(name, "block/pipes/electricity")
    for name in FLUID_PIPES:
        files |= item_files(name, "block/pipes/fluid")
    for name in ITEM_PIPES:
        files |= item_files(name, "block/pipes/item")
    for name in ME_WIRES:
        files |= item_files(name, "block/pipes/me")
    files |= merge_lists()
    dirty = []
    for path, text in sorted(files.items()):
        current = path.read_text() if path.exists() else None
        if current == text:
            continue
        dirty.append(path)
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    textures = jar_textures()
    for path, data in sorted(textures.items()):
        if path.exists() and path.read_bytes() == data:
            continue
        dirty.append(path)
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    if check:
        for path in dirty:
            print(f"differs: {path.relative_to(PORT)}", file=sys.stderr)
        return 1 if dirty else 0
    print(f"wrote {len(dirty)} of {len(files) + len(textures)} files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
