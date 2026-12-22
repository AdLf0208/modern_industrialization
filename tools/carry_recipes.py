#!/usr/bin/env python3
"""Print the Rust recipe table from the pack jar, so every number is the jar's.

The electric macerator's recipe type is `modern_industrialization:macerator`:
`eu` (EU/t), `duration` (ticks), `item_inputs` and `item_outputs` (with an
optional `probability`). This slice carries the recipes whose inputs and outputs
both exist in the pack without the mod's own materials (the `vanilla_recipes/`
set and the material recipes over vanilla items), so nothing is dropped when the
content loads. Tag inputs (`#c:ingots/iron`) are resolved to the vanilla items
the tag holds in this pack; the tag is recorded in the row's comment.

Usage: python3 tools/carry_recipes.py [--jar PATH] [--mixer | --compressor | --assembler [--check]]

The default output is the macerator table (`RECIPES`). `--mixer` prints the
electric mixer's dye table (`MIXER_RECIPES`, slice 27) instead, from the
13 mixer-type files under `vanilla_recipes/mixer/dye/`; `black_dye.json`
alone carries a fluid input (50 mB of water). `--compressor` prints the
compressor table (`COMPRESSOR_RECIPES`, slice 29) from the 83 carried
compressor-type files; `--compressor --check` instead compares that output
(whitespace/comma-normalised, as rustfmt rewraps the rows) with the table
in `src/runtime.rs` and exits 1 on any difference.
"""
import argparse
import json
from pathlib import Path
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_JAR = ROOT.parent / "_shared/licence-cache/Modern-Industrialization-2.5.12.jar"
RECIPES = "data/modern_industrialization/recipe/"

# (jar path under recipe/, optional input item override for a tag, id)
SELECTED = [
    ("vanilla_recipes/macerator/stone_to_cobblestone.json", None, "stone_to_cobblestone"),
    ("vanilla_recipes/macerator/gravel.json", None, "cobblestone_to_gravel"),
    ("vanilla_recipes/macerator/sand.json", None, "gravel_to_sand"),
    ("vanilla_recipes/macerator/sandstone_to_sand.json", None, "sandstone_to_sand"),
    ("vanilla_recipes/macerator/red_sandstone_to_sand.json", None, "red_sandstone_to_red_sand"),
    ("vanilla_recipes/macerator/cobbled_deepslate.json", None, "deepslate_to_cobbled_deepslate"),
    ("vanilla_recipes/macerator/glowstone_dust.json", None, "glowstone_to_glowstone_dust"),
    ("vanilla_recipes/macerator/bone_meal_from_block.json", None, "bone_block_to_bone_meal"),
    ("vanilla_recipes/macerator/bone_meal_from_bone.json", None, "bone_to_bone_meal"),
    ("vanilla_recipes/macerator/blaze_dust.json", None, "blaze_rod_to_blaze_powder"),
    ("vanilla_recipes/macerator/clay_ball.json", None, "clay_to_clay_ball"),
    ("vanilla_recipes/macerator/sugar.json", None, "sugar_cane_to_sugar"),
    ("vanilla_recipes/macerator/gilded_blackstone.json", None, "gilded_blackstone_to_gold_nugget"),
    ("vanilla_recipes/macerator/netherite_scrap.json", None, "ancient_debris_to_netherite_scrap"),
    ("materials/macerator/brick_dust_from_block.json", None, "bricks_to_brick_dust"),
    ("materials/macerator/copper_ore_to_raw.json", "c:ores/copper",
     "copper_ore_to_raw_copper"),
    ("materials/coal/macerator/gem.json", None, "coal_to_coal_dust"),
    ("materials/brick/macerator/ingot.json", None, "brick_to_brick_dust"),
    ("materials/diamond/macerator/gem.json", None, "diamond_to_diamond_dust"),
    ("materials/emerald/macerator/gem.json", None, "emerald_to_emerald_dust"),
    ("materials/lapis/macerator/gem.json", None, "lapis_lazuli_to_lapis_dust"),
    ("materials/quartz/macerator/gem.json", None, "quartz_to_quartz_dust"),
    ("materials/iron/macerator/ingot.json", "c:ingots/iron", "iron_ingot_to_iron_dust"),
    ("materials/copper/macerator/ingot.json", "c:ingots/copper", "copper_ingot_to_copper_dust"),
    ("materials/gold/macerator/ingot.json", "c:ingots/gold", "gold_ingot_to_gold_dust"),
    ("materials/iron/macerator/raw_metal.json", "c:raw_materials/iron", "raw_iron_to_iron_dust"),
    ("materials/copper/macerator/raw_metal.json", "c:raw_materials/copper",
     "raw_copper_to_copper_dust"),
    ("materials/gold/macerator/raw_metal.json", "c:raw_materials/gold", "raw_gold_to_gold_dust"),
    ("materials/iron/macerator/ore_to_raw.json", "c:ores/iron", "iron_ore_to_raw_iron"),
    ("materials/gold/macerator/ore_to_raw.json", "c:ores/gold", "gold_ore_to_raw_gold"),
    # Slice 6: the crushed-dust chain. The jar registers twelve
    # `<mat>_crushed_dust` items; these six are the ones whose dust output this
    # port already registers (coal, diamond, emerald, lapis, quartz) or is
    # vanilla (redstone). Iron has no crushed item in the jar -- its chain is
    # ore -> raw iron -> iron dust, both rows above -- so no iron row is
    # invented here. Quartz's ore row was not carried then (its ore block was
    # unregistered); slice 8 registers it with the other MI ores below.
    ("materials/coal/macerator/ore_to_crushed.json", "c:ores/coal",
     "coal_ore_to_coal_crushed_dust"),
    ("materials/coal/macerator/crushed_dust.json", None, "coal_crushed_dust_to_coal_dust"),
    ("materials/diamond/macerator/ore_to_crushed.json", "c:ores/diamond",
     "diamond_ore_to_diamond_crushed_dust"),
    ("materials/diamond/macerator/crushed_dust.json", None,
     "diamond_crushed_dust_to_diamond_dust"),
    ("materials/emerald/macerator/ore_to_crushed.json", "c:ores/emerald",
     "emerald_ore_to_emerald_crushed_dust"),
    ("materials/emerald/macerator/crushed_dust.json", None,
     "emerald_crushed_dust_to_emerald_dust"),
    ("materials/macerator/lapis_ore_to_crushed.json", "c:ores/lapis",
     "lapis_ore_to_lapis_crushed_dust"),
    ("materials/lapis/macerator/crushed_dust.json", None,
     "lapis_crushed_dust_to_lapis_dust"),
    ("materials/quartz/macerator/crushed_dust.json", None,
     "quartz_crushed_dust_to_quartz_dust"),
    ("materials/macerator/redstone_ore_to_crushed.json", "c:ores/redstone",
     "redstone_ore_to_redstone_crushed_dust"),
    ("materials/redstone/macerator/crushed_dust.json", None,
     "redstone_crushed_dust_to_redstone"),
    # Slice 7: the other six crushed-dust pairs. Only four of them have a
    # crushed -> dust macerator row in the jar (bauxite, lignite coal,
    # monazite, salt); chromium and manganese crushed dusts are made by the
    # centrifuge and consumed by the chemical reactor, so no row is carried
    # for them. The four ore -> crushed rows name only the mod's own ore
    # blocks (c:ores/<mat>), like quartz's in slice 6, so they stay uncarried
    # until those ores are registered; only the crushed -> dust rows are.
    ("materials/bauxite/macerator/crushed_dust.json", None,
     "bauxite_crushed_dust_to_bauxite_dust"),
    ("materials/macerator/lignite_coal_crushed_to_dust.json", None,
     "lignite_coal_crushed_dust_to_lignite_coal_dust"),
    ("materials/monazite/macerator/crushed_dust.json", None,
     "monazite_crushed_dust_to_monazite_dust"),
    ("materials/salt/macerator/crushed_dust.json", None,
     "salt_crushed_dust_to_salt_dust"),
    # Slice 8: the MI ore blocks are registered (gen_materials.py), so the
    # ore -> crushed rows the jar registers over c:ores/<mat> can be carried.
    # Each tag holds the stone and deepslate ore blocks (quartz: stone only,
    # and its row makes 4 crushed dust, eu 2 x 100 like the others).
    # Chromium and manganese have no ore tag or ore row in the jar.
    ("materials/bauxite/macerator/ore_to_crushed.json", "c:ores/bauxite",
     "bauxite_ore_to_bauxite_crushed_dust"),
    ("materials/lignite_coal/macerator/ore_to_crushed.json", "c:ores/lignite_coal",
     "lignite_coal_ore_to_lignite_coal_crushed_dust"),
    ("materials/monazite/macerator/ore_to_crushed.json", "c:ores/monazite",
     "monazite_ore_to_monazite_crushed_dust"),
    ("materials/salt/macerator/ore_to_crushed.json", "c:ores/salt",
     "salt_ore_to_salt_crushed_dust"),
    ("materials/macerator/quartz_ore_to_crushed.json", "c:ores/quartz",
     "quartz_ore_to_quartz_crushed_dust"),
    # Slice 9: the jar's material ingot->dust rows (32 MI ingots; the
    # iron/copper/gold rows above already resolve to the vanilla ingots)
    # and raw-metal->dust rows (8 MI raw items). Double-ingot rows and
    # ore->raw rows for these materials are not carried here.
    ("materials/aluminum/macerator/ingot.json", "c:ingots/aluminum",
     "aluminum_ingot_to_aluminum_dust"),
    ("materials/annealed_copper/macerator/ingot.json", "c:ingots/annealed_copper",
     "annealed_copper_ingot_to_annealed_copper_dust"),
    ("materials/antimony/macerator/ingot.json", "c:ingots/antimony",
     "antimony_ingot_to_antimony_dust"),
    ("materials/battery_alloy/macerator/ingot.json", "c:ingots/battery_alloy",
     "battery_alloy_ingot_to_battery_alloy_dust"),
    ("materials/beryllium/macerator/ingot.json", "c:ingots/beryllium",
     "beryllium_ingot_to_beryllium_dust"),
    ("materials/bronze/macerator/ingot.json", "c:ingots/bronze",
     "bronze_ingot_to_bronze_dust"),
    ("materials/cadmium/macerator/ingot.json", "c:ingots/cadmium",
     "cadmium_ingot_to_cadmium_dust"),
    ("materials/chromium/macerator/ingot.json", "c:ingots/chromium",
     "chromium_ingot_to_chromium_dust"),
    ("materials/cupronickel/macerator/ingot.json", "c:ingots/cupronickel",
     "cupronickel_ingot_to_cupronickel_dust"),
    ("materials/electrum/macerator/ingot.json", "c:ingots/electrum",
     "electrum_ingot_to_electrum_dust"),
    ("materials/he_mox/macerator/ingot.json", "c:ingots/he_mox",
     "he_mox_ingot_to_he_mox_dust"),
    ("materials/he_uranium/macerator/ingot.json", "c:ingots/he_uranium",
     "he_uranium_ingot_to_he_uranium_dust"),
    ("materials/invar/macerator/ingot.json", "c:ingots/invar",
     "invar_ingot_to_invar_dust"),
    ("materials/iridium/macerator/ingot.json", "c:ingots/iridium",
     "iridium_ingot_to_iridium_dust"),
    ("materials/kanthal/macerator/ingot.json", "c:ingots/kanthal",
     "kanthal_ingot_to_kanthal_dust"),
    ("materials/le_mox/macerator/ingot.json", "c:ingots/le_mox",
     "le_mox_ingot_to_le_mox_dust"),
    ("materials/le_uranium/macerator/ingot.json", "c:ingots/le_uranium",
     "le_uranium_ingot_to_le_uranium_dust"),
    ("materials/lead/macerator/ingot.json", "c:ingots/lead",
     "lead_ingot_to_lead_dust"),
    ("materials/nickel/macerator/ingot.json", "c:ingots/nickel",
     "nickel_ingot_to_nickel_dust"),
    ("materials/platinum/macerator/ingot.json", "c:ingots/platinum",
     "platinum_ingot_to_platinum_dust"),
    ("materials/plutonium/macerator/ingot.json", "c:ingots/plutonium",
     "plutonium_ingot_to_plutonium_dust"),
    ("materials/silicon/macerator/ingot.json", "c:ingots/silicon",
     "silicon_ingot_to_silicon_dust"),
    ("materials/silver/macerator/ingot.json", "c:ingots/silver",
     "silver_ingot_to_silver_dust"),
    ("materials/stainless_steel/macerator/ingot.json", "c:ingots/stainless_steel",
     "stainless_steel_ingot_to_stainless_steel_dust"),
    ("materials/steel/macerator/ingot.json", "c:ingots/steel",
     "steel_ingot_to_steel_dust"),
    ("materials/superconductor/macerator/ingot.json", "c:ingots/superconductor",
     "superconductor_ingot_to_superconductor_dust"),
    ("materials/tin/macerator/ingot.json", "c:ingots/tin",
     "tin_ingot_to_tin_dust"),
    ("materials/titanium/macerator/ingot.json", "c:ingots/titanium",
     "titanium_ingot_to_titanium_dust"),
    ("materials/tungsten/macerator/ingot.json", "c:ingots/tungsten",
     "tungsten_ingot_to_tungsten_dust"),
    ("materials/uranium/macerator/ingot.json", "c:ingots/uranium",
     "uranium_ingot_to_uranium_dust"),
    ("materials/uranium_235/macerator/ingot.json", "c:ingots/uranium_235",
     "uranium_235_ingot_to_uranium_235_dust"),
    ("materials/uranium_238/macerator/ingot.json", "c:ingots/uranium_238",
     "uranium_238_ingot_to_uranium_238_dust"),
    ("materials/antimony/macerator/raw_metal.json", "c:raw_materials/antimony",
     "raw_antimony_to_antimony_dust"),
    ("materials/iridium/macerator/raw_metal.json", "c:raw_materials/iridium",
     "raw_iridium_to_iridium_dust"),
    ("materials/macerator/lead_crushed_to_dust.json", "c:raw_materials/lead",
     "raw_lead_to_lead_dust"),
    ("materials/nickel/macerator/raw_metal.json", "c:raw_materials/nickel",
     "raw_nickel_to_nickel_dust"),
    ("materials/silver/macerator/raw_metal.json", "c:raw_materials/silver",
     "raw_silver_to_silver_dust"),
    ("materials/tin/macerator/raw_metal.json", "c:raw_materials/tin",
     "raw_tin_to_tin_dust"),
    ("materials/tungsten/macerator/raw_metal.json", "c:raw_materials/tungsten",
     "raw_tungsten_to_tungsten_dust"),
    ("materials/uranium/macerator/raw_metal.json", "c:raw_materials/uranium",
     "raw_uranium_to_uranium_dust"),
    # Slice 10: the jar's ore -> raw rows for these nine materials
    # (materials/<mat>/macerator/ore_to_raw.json, eu 2, 3 raw_<mat> out).
    # Antimony, lead, nickel, tin, tungsten and uranium tags hold stone +
    # deepslate ore blocks; iridium, platinum and titanium stone only.
    ("materials/antimony/macerator/ore_to_raw.json", "c:ores/antimony",
     "antimony_ore_to_raw_antimony"),
    ("materials/iridium/macerator/ore_to_raw.json", "c:ores/iridium",
     "iridium_ore_to_raw_iridium"),
    ("materials/lead/macerator/ore_to_raw.json", "c:ores/lead",
     "lead_ore_to_raw_lead"),
    ("materials/nickel/macerator/ore_to_raw.json", "c:ores/nickel",
     "nickel_ore_to_raw_nickel"),
    ("materials/tin/macerator/ore_to_raw.json", "c:ores/tin",
     "tin_ore_to_raw_tin"),
    ("materials/tungsten/macerator/ore_to_raw.json", "c:ores/tungsten",
     "tungsten_ore_to_raw_tungsten"),
    ("materials/uranium/macerator/ore_to_raw.json", "c:ores/uranium",
     "uranium_ore_to_raw_uranium"),
    ("materials/platinum/macerator/ore_to_raw.json", "c:ores/platinum",
     "platinum_ore_to_raw_platinum"),
    ("materials/titanium/macerator/ore_to_raw.json", "c:ores/titanium",
     "titanium_ore_to_raw_titanium"),
    # Slice 11: the jar's 25 materials/<mat>/macerator/double_ingot.json
    # rows (eu 2, one <mat>_double_ingot in, two <mat>_dust certain out;
    # durations 100-800 per material, aluminum 200). Inputs are the MI
    # double-ingot items themselves, not a tag.
    ("materials/aluminum/macerator/double_ingot.json", None,
     "aluminum_double_ingot_to_aluminum_dust"),
    ("materials/annealed_copper/macerator/double_ingot.json", None,
     "annealed_copper_double_ingot_to_annealed_copper_dust"),
    ("materials/battery_alloy/macerator/double_ingot.json", None,
     "battery_alloy_double_ingot_to_battery_alloy_dust"),
    ("materials/beryllium/macerator/double_ingot.json", None,
     "beryllium_double_ingot_to_beryllium_dust"),
    ("materials/bronze/macerator/double_ingot.json", None,
     "bronze_double_ingot_to_bronze_dust"),
    ("materials/cadmium/macerator/double_ingot.json", None,
     "cadmium_double_ingot_to_cadmium_dust"),
    ("materials/chromium/macerator/double_ingot.json", None,
     "chromium_double_ingot_to_chromium_dust"),
    ("materials/copper/macerator/double_ingot.json", None,
     "copper_double_ingot_to_copper_dust"),
    ("materials/cupronickel/macerator/double_ingot.json", None,
     "cupronickel_double_ingot_to_cupronickel_dust"),
    ("materials/electrum/macerator/double_ingot.json", None,
     "electrum_double_ingot_to_electrum_dust"),
    ("materials/gold/macerator/double_ingot.json", None,
     "gold_double_ingot_to_gold_dust"),
    ("materials/invar/macerator/double_ingot.json", None,
     "invar_double_ingot_to_invar_dust"),
    ("materials/iron/macerator/double_ingot.json", None,
     "iron_double_ingot_to_iron_dust"),
    ("materials/kanthal/macerator/double_ingot.json", None,
     "kanthal_double_ingot_to_kanthal_dust"),
    ("materials/lead/macerator/double_ingot.json", None,
     "lead_double_ingot_to_lead_dust"),
    ("materials/nickel/macerator/double_ingot.json", None,
     "nickel_double_ingot_to_nickel_dust"),
    ("materials/platinum/macerator/double_ingot.json", None,
     "platinum_double_ingot_to_platinum_dust"),
    ("materials/silicon/macerator/double_ingot.json", None,
     "silicon_double_ingot_to_silicon_dust"),
    ("materials/silver/macerator/double_ingot.json", None,
     "silver_double_ingot_to_silver_dust"),
    ("materials/stainless_steel/macerator/double_ingot.json", None,
     "stainless_steel_double_ingot_to_stainless_steel_dust"),
    ("materials/steel/macerator/double_ingot.json", None,
     "steel_double_ingot_to_steel_dust"),
    ("materials/superconductor/macerator/double_ingot.json", None,
     "superconductor_double_ingot_to_superconductor_dust"),
    ("materials/tin/macerator/double_ingot.json", None,
     "tin_double_ingot_to_tin_dust"),
    ("materials/titanium/macerator/double_ingot.json", None,
     "titanium_double_ingot_to_titanium_dust"),
    ("materials/tungsten/macerator/double_ingot.json", None,
     "tungsten_double_ingot_to_tungsten_dust"),
    # Slice 12: the jar's 29 materials/<mat>/macerator/plate.json rows
    # (eu 2, one c:plates/<mat> in, one <mat>_dust certain out; durations
    # 100-800 per material, aluminum 200). Each tag holds this port's
    # <mat>_plate item alone; carbon_dust is registered with its plate.
    # blastproof_alloy and nuclear_alloy have no plate row in the jar.
    ("materials/aluminum/macerator/plate.json", "c:plates/aluminum",
     "aluminum_plate_to_aluminum_dust"),
    ("materials/annealed_copper/macerator/plate.json", "c:plates/annealed_copper",
     "annealed_copper_plate_to_annealed_copper_dust"),
    ("materials/battery_alloy/macerator/plate.json", "c:plates/battery_alloy",
     "battery_alloy_plate_to_battery_alloy_dust"),
    ("materials/beryllium/macerator/plate.json", "c:plates/beryllium",
     "beryllium_plate_to_beryllium_dust"),
    ("materials/bronze/macerator/plate.json", "c:plates/bronze",
     "bronze_plate_to_bronze_dust"),
    ("materials/cadmium/macerator/plate.json", "c:plates/cadmium",
     "cadmium_plate_to_cadmium_dust"),
    ("materials/carbon/macerator/plate.json", "c:plates/carbon",
     "carbon_plate_to_carbon_dust"),
    ("materials/chromium/macerator/plate.json", "c:plates/chromium",
     "chromium_plate_to_chromium_dust"),
    ("materials/copper/macerator/plate.json", "c:plates/copper",
     "copper_plate_to_copper_dust"),
    ("materials/cupronickel/macerator/plate.json", "c:plates/cupronickel",
     "cupronickel_plate_to_cupronickel_dust"),
    ("materials/diamond/macerator/plate.json", "c:plates/diamond",
     "diamond_plate_to_diamond_dust"),
    ("materials/electrum/macerator/plate.json", "c:plates/electrum",
     "electrum_plate_to_electrum_dust"),
    ("materials/emerald/macerator/plate.json", "c:plates/emerald",
     "emerald_plate_to_emerald_dust"),
    ("materials/gold/macerator/plate.json", "c:plates/gold",
     "gold_plate_to_gold_dust"),
    ("materials/invar/macerator/plate.json", "c:plates/invar",
     "invar_plate_to_invar_dust"),
    ("materials/iridium/macerator/plate.json", "c:plates/iridium",
     "iridium_plate_to_iridium_dust"),
    ("materials/iron/macerator/plate.json", "c:plates/iron",
     "iron_plate_to_iron_dust"),
    ("materials/kanthal/macerator/plate.json", "c:plates/kanthal",
     "kanthal_plate_to_kanthal_dust"),
    ("materials/lead/macerator/plate.json", "c:plates/lead",
     "lead_plate_to_lead_dust"),
    ("materials/nickel/macerator/plate.json", "c:plates/nickel",
     "nickel_plate_to_nickel_dust"),
    ("materials/platinum/macerator/plate.json", "c:plates/platinum",
     "platinum_plate_to_platinum_dust"),
    ("materials/silicon/macerator/plate.json", "c:plates/silicon",
     "silicon_plate_to_silicon_dust"),
    ("materials/silver/macerator/plate.json", "c:plates/silver",
     "silver_plate_to_silver_dust"),
    ("materials/stainless_steel/macerator/plate.json", "c:plates/stainless_steel",
     "stainless_steel_plate_to_stainless_steel_dust"),
    ("materials/steel/macerator/plate.json", "c:plates/steel",
     "steel_plate_to_steel_dust"),
    ("materials/superconductor/macerator/plate.json", "c:plates/superconductor",
     "superconductor_plate_to_superconductor_dust"),
    ("materials/tin/macerator/plate.json", "c:plates/tin",
     "tin_plate_to_tin_dust"),
    ("materials/titanium/macerator/plate.json", "c:plates/titanium",
     "titanium_plate_to_titanium_dust"),
    ("materials/tungsten/macerator/plate.json", "c:plates/tungsten",
     "tungsten_plate_to_tungsten_dust"),
    # Slice 13: the jar's 10 materials/<mat>/macerator/gear.json rows
    # (eu 2, one c:gears/<mat> in, two <mat>_dust certain out; durations
    # 100-400 per material, aluminum 200). Each tag holds this port's
    # <mat>_gear item alone; every gear's dust already exists here.
    ("materials/aluminum/macerator/gear.json", "c:gears/aluminum",
     "aluminum_gear_to_aluminum_dust"),
    ("materials/bronze/macerator/gear.json", "c:gears/bronze",
     "bronze_gear_to_bronze_dust"),
    ("materials/copper/macerator/gear.json", "c:gears/copper",
     "copper_gear_to_copper_dust"),
    ("materials/gold/macerator/gear.json", "c:gears/gold",
     "gold_gear_to_gold_dust"),
    ("materials/invar/macerator/gear.json", "c:gears/invar",
     "invar_gear_to_invar_dust"),
    ("materials/iron/macerator/gear.json", "c:gears/iron",
     "iron_gear_to_iron_dust"),
    ("materials/stainless_steel/macerator/gear.json", "c:gears/stainless_steel",
     "stainless_steel_gear_to_stainless_steel_dust"),
    ("materials/steel/macerator/gear.json", "c:gears/steel",
     "steel_gear_to_steel_dust"),
    ("materials/tin/macerator/gear.json", "c:gears/tin",
     "tin_gear_to_tin_dust"),
    ("materials/titanium/macerator/gear.json", "c:gears/titanium",
     "titanium_gear_to_titanium_dust"),
    # Slice 14: the jar's 10 materials/<mat>/macerator/bolt.json rows
    # (eu 2, one <mat>_bolt in, two <mat>_tiny_dust certain out; the
    # bolt items and their tiny-dust outputs are registered in
    # gen_materials.py with this slice).
    ("materials/aluminum/macerator/bolt.json", None,
     "aluminum_bolt_to_aluminum_tiny_dust"),
    ("materials/bronze/macerator/bolt.json", None,
     "bronze_bolt_to_bronze_tiny_dust"),
    ("materials/copper/macerator/bolt.json", None,
     "copper_bolt_to_copper_tiny_dust"),
    ("materials/gold/macerator/bolt.json", None,
     "gold_bolt_to_gold_tiny_dust"),
    ("materials/invar/macerator/bolt.json", None,
     "invar_bolt_to_invar_tiny_dust"),
    ("materials/iron/macerator/bolt.json", None,
     "iron_bolt_to_iron_tiny_dust"),
    ("materials/stainless_steel/macerator/bolt.json", None,
     "stainless_steel_bolt_to_stainless_steel_tiny_dust"),
    ("materials/steel/macerator/bolt.json", None,
     "steel_bolt_to_steel_tiny_dust"),
    ("materials/tin/macerator/bolt.json", None,
     "tin_bolt_to_tin_tiny_dust"),
    ("materials/titanium/macerator/bolt.json", None,
     "titanium_bolt_to_titanium_tiny_dust"),
    # Slice 15: the jar's 16 materials/<mat>/macerator/rod.json rows
    # (eu 2, one c:rods/<mat> rod in, four <mat>_tiny_dust certain out;
    # durations 100-800 per material, aluminum 200). Each tag holds this
    # port's <mat>_rod item alone; the six new tiny-dust outputs are
    # registered in gen_materials.py with this slice. The jar's
    # *_fuel_rod / cadmium_control_rod items have no macerator row and
    # stay out.
    ("materials/aluminum/macerator/rod.json", "c:rods/aluminum",
     "aluminum_rod_to_aluminum_tiny_dust"),
    ("materials/bronze/macerator/rod.json", "c:rods/bronze",
     "bronze_rod_to_bronze_tiny_dust"),
    ("materials/cadmium/macerator/rod.json", "c:rods/cadmium",
     "cadmium_rod_to_cadmium_tiny_dust"),
    ("materials/copper/macerator/rod.json", "c:rods/copper",
     "copper_rod_to_copper_tiny_dust"),
    ("materials/gold/macerator/rod.json", "c:rods/gold",
     "gold_rod_to_gold_tiny_dust"),
    ("materials/he_mox/macerator/rod.json", "c:rods/he_mox",
     "he_mox_rod_to_he_mox_tiny_dust"),
    ("materials/he_uranium/macerator/rod.json", "c:rods/he_uranium",
     "he_uranium_rod_to_he_uranium_tiny_dust"),
    ("materials/invar/macerator/rod.json", "c:rods/invar",
     "invar_rod_to_invar_tiny_dust"),
    ("materials/iron/macerator/rod.json", "c:rods/iron",
     "iron_rod_to_iron_tiny_dust"),
    ("materials/le_mox/macerator/rod.json", "c:rods/le_mox",
     "le_mox_rod_to_le_mox_tiny_dust"),
    ("materials/le_uranium/macerator/rod.json", "c:rods/le_uranium",
     "le_uranium_rod_to_le_uranium_tiny_dust"),
    ("materials/stainless_steel/macerator/rod.json", "c:rods/stainless_steel",
     "stainless_steel_rod_to_stainless_steel_tiny_dust"),
    ("materials/steel/macerator/rod.json", "c:rods/steel",
     "steel_rod_to_steel_tiny_dust"),
    ("materials/tin/macerator/rod.json", "c:rods/tin",
     "tin_rod_to_tin_tiny_dust"),
    ("materials/titanium/macerator/rod.json", "c:rods/titanium",
     "titanium_rod_to_titanium_tiny_dust"),
    ("materials/uranium/macerator/rod.json", "c:rods/uranium",
     "uranium_rod_to_uranium_tiny_dust"),
    # Slice 17: the jar's 10 materials/<mat>/macerator/wire.json rows
    # (eu 2, one <mat>_wire in, four <mat>_tiny_dust certain out;
    # durations 100-400 per material, aluminum 200). Inputs are the MI
    # wire items themselves, not a tag; the seven new tiny-dust outputs
    # are registered in gen_materials.py with this slice. The jar's
    # *_me_wire / *_fine_wire items have no macerator row and stay out.
    ("materials/aluminum/macerator/wire.json", None,
     "aluminum_wire_to_aluminum_tiny_dust"),
    ("materials/annealed_copper/macerator/wire.json", None,
     "annealed_copper_wire_to_annealed_copper_tiny_dust"),
    ("materials/copper/macerator/wire.json", None,
     "copper_wire_to_copper_tiny_dust"),
    ("materials/cupronickel/macerator/wire.json", None,
     "cupronickel_wire_to_cupronickel_tiny_dust"),
    ("materials/electrum/macerator/wire.json", None,
     "electrum_wire_to_electrum_tiny_dust"),
    ("materials/kanthal/macerator/wire.json", None,
     "kanthal_wire_to_kanthal_tiny_dust"),
    ("materials/platinum/macerator/wire.json", None,
     "platinum_wire_to_platinum_tiny_dust"),
    ("materials/silver/macerator/wire.json", None,
     "silver_wire_to_silver_tiny_dust"),
    ("materials/superconductor/macerator/wire.json", None,
     "superconductor_wire_to_superconductor_tiny_dust"),
    ("materials/tin/macerator/wire.json", None,
     "tin_wire_to_tin_tiny_dust"),
    # Slice 18: the jar's 10 materials/<mat>/macerator/ring.json rows
    # (eu 2, one <mat>_ring in, four <mat>_tiny_dust certain out;
    # durations 100-400 per material, aluminum 200). Inputs are the MI
    # ring items themselves, not a tag; every tiny-dust output was
    # already registered from slice 14, so no new tiny dust lands here.
    ("materials/aluminum/macerator/ring.json", None,
     "aluminum_ring_to_aluminum_tiny_dust"),
    ("materials/bronze/macerator/ring.json", None,
     "bronze_ring_to_bronze_tiny_dust"),
    ("materials/copper/macerator/ring.json", None,
     "copper_ring_to_copper_tiny_dust"),
    ("materials/gold/macerator/ring.json", None,
     "gold_ring_to_gold_tiny_dust"),
    ("materials/invar/macerator/ring.json", None,
     "invar_ring_to_invar_tiny_dust"),
    ("materials/iron/macerator/ring.json", None,
     "iron_ring_to_iron_tiny_dust"),
    ("materials/stainless_steel/macerator/ring.json", None,
     "stainless_steel_ring_to_stainless_steel_tiny_dust"),
    ("materials/steel/macerator/ring.json", None,
     "steel_ring_to_steel_tiny_dust"),
    ("materials/tin/macerator/ring.json", None,
     "tin_ring_to_tin_tiny_dust"),
    ("materials/titanium/macerator/ring.json", None,
     "titanium_ring_to_titanium_tiny_dust"),
    # Slice 19: the jar's 34 materials/<mat>/macerator/nugget.json rows
    # (eu 2, one c:nuggets/<mat> in, one <mat>_tiny_dust certain out;
    # durations 100-800 per material, aluminum 200). Each jar
    # c:nuggets/<mat> tag names the MI <mat>_nugget alone, except iron
    # and gold, which ship no MI nugget and no jar tag: their rows take
    # the vanilla nuggets (TAG_ITEMS below). The 12 new tiny-dust
    # outputs are registered in gen_materials.py with this slice.
    ("materials/aluminum/macerator/nugget.json", "c:nuggets/aluminum",
     "aluminum_nugget_to_aluminum_tiny_dust"),
    ("materials/annealed_copper/macerator/nugget.json", "c:nuggets/annealed_copper",
     "annealed_copper_nugget_to_annealed_copper_tiny_dust"),
    ("materials/antimony/macerator/nugget.json", "c:nuggets/antimony",
     "antimony_nugget_to_antimony_tiny_dust"),
    ("materials/battery_alloy/macerator/nugget.json", "c:nuggets/battery_alloy",
     "battery_alloy_nugget_to_battery_alloy_tiny_dust"),
    ("materials/beryllium/macerator/nugget.json", "c:nuggets/beryllium",
     "beryllium_nugget_to_beryllium_tiny_dust"),
    ("materials/bronze/macerator/nugget.json", "c:nuggets/bronze",
     "bronze_nugget_to_bronze_tiny_dust"),
    ("materials/chromium/macerator/nugget.json", "c:nuggets/chromium",
     "chromium_nugget_to_chromium_tiny_dust"),
    ("materials/copper/macerator/nugget.json", "c:nuggets/copper",
     "copper_nugget_to_copper_tiny_dust"),
    ("materials/cupronickel/macerator/nugget.json", "c:nuggets/cupronickel",
     "cupronickel_nugget_to_cupronickel_tiny_dust"),
    ("materials/electrum/macerator/nugget.json", "c:nuggets/electrum",
     "electrum_nugget_to_electrum_tiny_dust"),
    ("materials/gold/macerator/nugget.json", "c:nuggets/gold",
     "gold_nugget_to_gold_tiny_dust"),
    ("materials/he_mox/macerator/nugget.json", "c:nuggets/he_mox",
     "he_mox_nugget_to_he_mox_tiny_dust"),
    ("materials/he_uranium/macerator/nugget.json", "c:nuggets/he_uranium",
     "he_uranium_nugget_to_he_uranium_tiny_dust"),
    ("materials/invar/macerator/nugget.json", "c:nuggets/invar",
     "invar_nugget_to_invar_tiny_dust"),
    ("materials/iridium/macerator/nugget.json", "c:nuggets/iridium",
     "iridium_nugget_to_iridium_tiny_dust"),
    ("materials/iron/macerator/nugget.json", "c:nuggets/iron",
     "iron_nugget_to_iron_tiny_dust"),
    ("materials/kanthal/macerator/nugget.json", "c:nuggets/kanthal",
     "kanthal_nugget_to_kanthal_tiny_dust"),
    ("materials/le_mox/macerator/nugget.json", "c:nuggets/le_mox",
     "le_mox_nugget_to_le_mox_tiny_dust"),
    ("materials/le_uranium/macerator/nugget.json", "c:nuggets/le_uranium",
     "le_uranium_nugget_to_le_uranium_tiny_dust"),
    ("materials/lead/macerator/nugget.json", "c:nuggets/lead",
     "lead_nugget_to_lead_tiny_dust"),
    ("materials/nickel/macerator/nugget.json", "c:nuggets/nickel",
     "nickel_nugget_to_nickel_tiny_dust"),
    ("materials/platinum/macerator/nugget.json", "c:nuggets/platinum",
     "platinum_nugget_to_platinum_tiny_dust"),
    ("materials/plutonium/macerator/nugget.json", "c:nuggets/plutonium",
     "plutonium_nugget_to_plutonium_tiny_dust"),
    ("materials/silicon/macerator/nugget.json", "c:nuggets/silicon",
     "silicon_nugget_to_silicon_tiny_dust"),
    ("materials/silver/macerator/nugget.json", "c:nuggets/silver",
     "silver_nugget_to_silver_tiny_dust"),
    ("materials/stainless_steel/macerator/nugget.json", "c:nuggets/stainless_steel",
     "stainless_steel_nugget_to_stainless_steel_tiny_dust"),
    ("materials/steel/macerator/nugget.json", "c:nuggets/steel",
     "steel_nugget_to_steel_tiny_dust"),
    ("materials/superconductor/macerator/nugget.json", "c:nuggets/superconductor",
     "superconductor_nugget_to_superconductor_tiny_dust"),
    ("materials/tin/macerator/nugget.json", "c:nuggets/tin",
     "tin_nugget_to_tin_tiny_dust"),
    ("materials/titanium/macerator/nugget.json", "c:nuggets/titanium",
     "titanium_nugget_to_titanium_tiny_dust"),
    ("materials/tungsten/macerator/nugget.json", "c:nuggets/tungsten",
     "tungsten_nugget_to_tungsten_tiny_dust"),
    ("materials/uranium/macerator/nugget.json", "c:nuggets/uranium",
     "uranium_nugget_to_uranium_tiny_dust"),
    ("materials/uranium_235/macerator/nugget.json", "c:nuggets/uranium_235",
     "uranium_235_nugget_to_uranium_235_tiny_dust"),
    ("materials/uranium_238/macerator/nugget.json", "c:nuggets/uranium_238",
     "uranium_238_nugget_to_uranium_238_tiny_dust"),
    # Slice 20: the jar's 10 materials/<mat>/macerator/curved_plate.json
    # rows (eu 2, one <mat>_curved_plate in, one <mat>_dust certain out;
    # durations 100-800 per material, aluminum/steel 200). Every dust
    # output already exists in this port (slice 9). The jar's 11th
    # curved-plate item, blastproof_alloy_curved_plate, has no
    # macerator row (and no blastproof_alloy_dust), so no row is
    # invented for it.
    ("materials/aluminum/macerator/curved_plate.json", None,
     "aluminum_curved_plate_to_aluminum_dust"),
    ("materials/battery_alloy/macerator/curved_plate.json", None,
     "battery_alloy_curved_plate_to_battery_alloy_dust"),
    ("materials/bronze/macerator/curved_plate.json", None,
     "bronze_curved_plate_to_bronze_dust"),
    ("materials/copper/macerator/curved_plate.json", None,
     "copper_curved_plate_to_copper_dust"),
    ("materials/gold/macerator/curved_plate.json", None,
     "gold_curved_plate_to_gold_dust"),
    ("materials/iridium/macerator/curved_plate.json", None,
     "iridium_curved_plate_to_iridium_dust"),
    ("materials/stainless_steel/macerator/curved_plate.json", None,
     "stainless_steel_curved_plate_to_stainless_steel_dust"),
    ("materials/steel/macerator/curved_plate.json", None,
     "steel_curved_plate_to_steel_dust"),
    ("materials/tin/macerator/curved_plate.json", None,
     "tin_curved_plate_to_tin_dust"),
    ("materials/titanium/macerator/curved_plate.json", None,
     "titanium_curved_plate_to_titanium_dust"),
    # Slice 21: the jar's 9 materials/<mat>/macerator/large_plate.json
    # rows (eu 2, one <mat>_large_plate in, four <mat>_dust certain out;
    # aluminum/invar/iron/steel 200t, carbon 100t,
    # stainless_steel/titanium 400t, diamond/tungsten 800t). Every dust
    # output already exists in this port. The jar's other two large-plate
    # items, blastproof_alloy_large_plate and nuclear_alloy_large_plate,
    # have no macerator row, so no row is invented for them.
    ("materials/aluminum/macerator/large_plate.json", None,
     "aluminum_large_plate_to_aluminum_dust"),
    ("materials/carbon/macerator/large_plate.json", None,
     "carbon_large_plate_to_carbon_dust"),
    ("materials/diamond/macerator/large_plate.json", None,
     "diamond_large_plate_to_diamond_dust"),
    ("materials/invar/macerator/large_plate.json", None,
     "invar_large_plate_to_invar_dust"),
    ("materials/iron/macerator/large_plate.json", None,
     "iron_large_plate_to_iron_dust"),
    ("materials/stainless_steel/macerator/large_plate.json", None,
     "stainless_steel_large_plate_to_stainless_steel_dust"),
    ("materials/steel/macerator/large_plate.json", None,
     "steel_large_plate_to_steel_dust"),
    ("materials/titanium/macerator/large_plate.json", None,
     "titanium_large_plate_to_titanium_dust"),
    ("materials/tungsten/macerator/large_plate.json", None,
     "tungsten_large_plate_to_tungsten_dust"),
    # Slice 22: the jar's 7 materials/<mat>/macerator/drill_head.json
    # rows (eu 2, one <mat>_drill_head in, two certain output entries
    # of <mat>_tiny_dust: 64 and 3, totalling 67; aluminum/steel 200t,
    # bronze/copper/gold 100t, stainless_steel/titanium 400t). Every
    # tiny-dust output already exists in this port (slice 14).
    ("materials/aluminum/macerator/drill_head.json", None,
     "aluminum_drill_head_to_aluminum_tiny_dust"),
    ("materials/bronze/macerator/drill_head.json", None,
     "bronze_drill_head_to_bronze_tiny_dust"),
    ("materials/copper/macerator/drill_head.json", None,
     "copper_drill_head_to_copper_tiny_dust"),
    ("materials/gold/macerator/drill_head.json", None,
     "gold_drill_head_to_gold_tiny_dust"),
    ("materials/stainless_steel/macerator/drill_head.json", None,
     "stainless_steel_drill_head_to_stainless_steel_tiny_dust"),
    ("materials/steel/macerator/drill_head.json", None,
     "steel_drill_head_to_steel_tiny_dust"),
    ("materials/titanium/macerator/drill_head.json", None,
     "titanium_drill_head_to_titanium_tiny_dust"),
    # Slice 23: the jar's 6 materials/<mat>/macerator/blade.json
    # rows (eu 2, one <mat>_blade in, one certain output entry of
    # 5 <mat>_tiny_dust; aluminum 200t, bronze/copper/tin 100t,
    # stainless_steel/titanium 400t). Every tiny-dust output already
    # exists in this port (slice 14). invar_rotary_blade has no
    # blade row.
    ("materials/aluminum/macerator/blade.json", None,
     "aluminum_blade_to_aluminum_tiny_dust"),
    ("materials/bronze/macerator/blade.json", None,
     "bronze_blade_to_bronze_tiny_dust"),
    ("materials/copper/macerator/blade.json", None,
     "copper_blade_to_copper_tiny_dust"),
    ("materials/stainless_steel/macerator/blade.json", None,
     "stainless_steel_blade_to_stainless_steel_tiny_dust"),
    ("materials/tin/macerator/blade.json", None,
     "tin_blade_to_tin_tiny_dust"),
    ("materials/titanium/macerator/blade.json", None,
     "titanium_blade_to_titanium_tiny_dust"),
    # Slice 24: the jar's 6 materials/<mat>/macerator/rotor.json
    # rows (eu 2, one <mat>_rotor in, one certain output entry of
    # 3 <mat>_dust; aluminum 200t, bronze/copper/tin 100t,
    # stainless_steel/titanium 400t). Every dust output already
    # exists in this port (slice 9).
    ("materials/aluminum/macerator/rotor.json", None,
     "aluminum_rotor_to_aluminum_dust"),
    ("materials/bronze/macerator/rotor.json", None,
     "bronze_rotor_to_bronze_dust"),
    ("materials/copper/macerator/rotor.json", None,
     "copper_rotor_to_copper_dust"),
    ("materials/stainless_steel/macerator/rotor.json", None,
     "stainless_steel_rotor_to_stainless_steel_dust"),
    ("materials/tin/macerator/rotor.json", None,
     "tin_rotor_to_tin_dust"),
    ("materials/titanium/macerator/rotor.json", None,
     "titanium_rotor_to_titanium_dust"),
    # Slice 25: the jar's 21 macerator-type files under
    # vanilla_recipes/mixer/dye/ (eu 2, 100t, one vanilla item in,
    # one certain output entry; lilac, peony, rose_bush and
    # sunflower make 2). Every input and output is vanilla, so
    # no new item needs registering. The 13 mixer-type dye files
    # in the same directory (including black_dye.json: coal dust
    # plus a 50 mB water fluid input) are a different machine
    # family and stay uncarried.
    ("vanilla_recipes/mixer/dye/black_dye2.json", None,
     "ink_sac_to_black_dye"),
    ("vanilla_recipes/mixer/dye/black_dye3.json", None,
     "wither_rose_to_black_dye"),
    ("vanilla_recipes/mixer/dye/blue_dye2.json", None,
     "cornflower_to_blue_dye"),
    ("vanilla_recipes/mixer/dye/brown_dye.json", None,
     "cocoa_beans_to_brown_dye"),
    ("vanilla_recipes/mixer/dye/light_blue_dye.json", None,
     "blue_orchid_to_light_blue_dye"),
    ("vanilla_recipes/mixer/dye/light_gray_dye1.json", None,
     "azure_bluet_to_light_gray_dye"),
    ("vanilla_recipes/mixer/dye/light_gray_dye2.json", None,
     "oxeye_daisy_to_light_gray_dye"),
    ("vanilla_recipes/mixer/dye/light_gray_dye3.json", None,
     "white_tulip_to_light_gray_dye"),
    ("vanilla_recipes/mixer/dye/magenta_dye1.json", None,
     "allium_to_magenta_dye"),
    ("vanilla_recipes/mixer/dye/magenta_dye2.json", None,
     "lilac_to_magenta_dye"),
    ("vanilla_recipes/mixer/dye/orange_dye1.json", None,
     "orange_tulip_to_orange_dye"),
    ("vanilla_recipes/mixer/dye/pink_dye.json", None,
     "peony_to_pink_dye"),
    ("vanilla_recipes/mixer/dye/pink_dye2.json", None,
     "pink_tulip_to_pink_dye"),
    ("vanilla_recipes/mixer/dye/red_dye1.json", None,
     "beetroot_to_red_dye"),
    ("vanilla_recipes/mixer/dye/red_dye2.json", None,
     "poppy_to_red_dye"),
    ("vanilla_recipes/mixer/dye/red_dye3.json", None,
     "rose_bush_to_red_dye"),
    ("vanilla_recipes/mixer/dye/red_dye4.json", None,
     "red_tulip_to_red_dye"),
    ("vanilla_recipes/mixer/dye/white_dye1.json", None,
     "bone_meal_to_white_dye"),
    ("vanilla_recipes/mixer/dye/white_dye2.json", None,
     "lily_of_the_valley_to_white_dye"),
    ("vanilla_recipes/mixer/dye/yellow_dye.json", None,
     "sunflower_to_yellow_dye"),
    ("vanilla_recipes/mixer/dye/yellow_dye2.json", None,
     "dandelion_to_yellow_dye"),
    # Slice 26: the jar's 6 remaining non-compat macerator files (all
    # eu 2, 100 ticks, one certain output entry). The coke and
    # lignite gem rows read the MI gem items themselves; the other
    # four read tags. `minecraft:terracotta`, `minecraft:logs` and
    # `minecraft:wool` are the 26.3 prepared tags (logs resolved
    # through its sub-tags: 17, 48 and 16 members, TAG_ITEMS below,
    # with oak_log first so the wood_pulp base row reads naturally);
    # `c:dusts/lapis` names this port's lapis_dust alone, as the
    # jar's tag does. `wood_pulp` is registered with this slice
    # (gen_materials.py); every other input and output already
    # exists here or is vanilla. The 16 compat files stay out (each
    # behind a neoforge:mod_loaded condition, outputting another
    # mod's item).
    ("materials/coke/macerator/gem.json", None, "coke_to_coke_dust"),
    ("materials/lignite_coal/macerator/gem.json", None,
     "lignite_coal_to_lignite_coal_dust"),
    ("materials/macerator/brick_dust_from_terracotta.json",
     "minecraft:terracotta", "terracotta_to_brick_dust"),
    ("materials/macerator/wood_pulp.json", "minecraft:logs",
     "oak_log_to_wood_pulp"),
    ("vanilla_recipes/macerator/blue_dye1.json", "c:dusts/lapis",
     "lapis_dust_to_blue_dye"),
    ("vanilla_recipes/macerator/strings.json", "minecraft:wool",
     "white_wool_to_string"),
]

# Slice 27: the jar's 13 mixer-type files under
# vanilla_recipes/mixer/dye/ (eu 2, 100 ticks, one certain output
# entry each). Twelve mix two or three vanilla dyes; black_dye.json
# also takes 50 mB of minecraft:water as a fluid input. Every input
# and output already exists in this port or is vanilla (the coal
# dust slice 6 registers), so no new item needs registering. The
# mixer's other 394 jar recipes stay out (the electric mixer itself
# is this slice; the bronze and steel steam mixers are later ones).
MIXER_SELECTED = [
    ("vanilla_recipes/mixer/dye/black_dye.json",
     "coal_dust_and_water_to_black_dye"),
    ("vanilla_recipes/mixer/dye/cyan_dye.json",
     "green_and_blue_dye_to_cyan_dye"),
    ("vanilla_recipes/mixer/dye/gray_dye.json",
     "black_and_white_dye_to_gray_dye"),
    ("vanilla_recipes/mixer/dye/light_blue_dye2.json",
     "blue_and_white_dye_to_light_blue_dye"),
    ("vanilla_recipes/mixer/dye/light_gray_dye4.json",
     "gray_and_white_dye_to_light_gray_dye"),
    ("vanilla_recipes/mixer/dye/light_gray_dye5.json",
     "black_and_two_white_dye_to_light_gray_dye"),
    ("vanilla_recipes/mixer/dye/lime_dye.json",
     "green_and_white_dye_to_lime_dye"),
    ("vanilla_recipes/mixer/dye/magenta_dye3.json",
     "purple_and_pink_dye_to_magenta_dye"),
    ("vanilla_recipes/mixer/dye/magenta_dye4.json",
     "blue_two_red_and_white_dye_to_magenta_dye"),
    ("vanilla_recipes/mixer/dye/magenta_dye5.json",
     "blue_red_and_pink_dye_to_magenta_dye"),
    ("vanilla_recipes/mixer/dye/orange_dye2.json",
     "yellow_and_red_dye_to_orange_dye"),
    ("vanilla_recipes/mixer/dye/pink_dye3.json",
     "red_and_white_dye_to_pink_dye"),
    ("vanilla_recipes/mixer/dye/purple_dye.json",
     "red_and_blue_dye_to_purple_dye"),
]

# Slice 29: the jar's compressor-type files (`type ==
# modern_industrialization:compressor`, 92 files counted directly from the
# jar at this slice's start; the 10 `implosion_compressor`-type files are a
# different multiblock machine and stay out). Gate first, per file: a row is
# selected only when every input (tag-expanded through TAG_ITEMS) and every
# output is registered in this port or vanilla. 83 files pass. The 9 that do
# not, and stay blocked per row, are: the 5 compat/create files (outputs are
# create:* items this port does not register, plus rubber_sheet in one);
# materials/blastproof_alloy/compressor/main.json (blocked(
# modern_industrialization:blastproof_alloy_ingot) and its plate output
# blocked(modern_industrialization:blastproof_alloy_plate));
# materials/blastproof_alloy/compressor/plate.json (blocked(
# modern_industrialization:blastproof_alloy_plate) in,
# blocked(modern_industrialization:blastproof_alloy_curved_plate) out);
# materials/compressor/blastproof_alloy_plate.json (blocked(
# modern_industrialization:mixed_ingot_blastproof) in, eu 32 x 600);
# and vanilla_recipes/compressor/glass_bottle.json (blocked(c:glass_blocks)
# -- the tag resolves in neither the jar's shipped tags nor the 26.3
# prepared tags, so no member is guessed). Every carried row is one item
# input entry to one certain item output entry, eu 2 except
# coal_block_to_diamond (eu 4 x 6000) and tungsten_tiny_dust_to_ingot
# (eu 32 x 2400); durations are the jar file's (100/200/400/800 by material).
COMPRESSOR_SELECTED = [
    ("materials/aluminum/compressor/double_ingot.json", "aluminum_double_ingot_to_aluminum_plate"),
    ("materials/aluminum/compressor/main.json", "aluminum_ingot_to_aluminum_plate"),
    ("materials/aluminum/compressor/plate.json", "aluminum_plate_to_aluminum_curved_plate"),
    ("materials/aluminum/compressor/ring.json", "aluminum_rod_to_aluminum_ring"),
    ("materials/annealed_copper/compressor/double_ingot.json", "annealed_copper_double_ingot_to_annealed_copper_plate"),
    ("materials/annealed_copper/compressor/main.json", "annealed_copper_ingot_to_annealed_copper_plate"),
    ("materials/battery_alloy/compressor/double_ingot.json", "battery_alloy_double_ingot_to_battery_alloy_plate"),
    ("materials/battery_alloy/compressor/main.json", "battery_alloy_ingot_to_battery_alloy_plate"),
    ("materials/battery_alloy/compressor/plate.json", "battery_alloy_plate_to_battery_alloy_curved_plate"),
    ("materials/beryllium/compressor/double_ingot.json", "beryllium_double_ingot_to_beryllium_plate"),
    ("materials/beryllium/compressor/main.json", "beryllium_ingot_to_beryllium_plate"),
    ("materials/bronze/compressor/double_ingot.json", "bronze_double_ingot_to_bronze_plate"),
    ("materials/bronze/compressor/main.json", "bronze_ingot_to_bronze_plate"),
    ("materials/bronze/compressor/plate.json", "bronze_plate_to_bronze_curved_plate"),
    ("materials/bronze/compressor/ring.json", "bronze_rod_to_bronze_ring"),
    ("materials/cadmium/compressor/double_ingot.json", "cadmium_double_ingot_to_cadmium_plate"),
    ("materials/cadmium/compressor/main.json", "cadmium_ingot_to_cadmium_plate"),
    ("materials/carbon/compressor/dust.json", "carbon_dust_to_carbon_plate"),
    ("materials/chromium/compressor/double_ingot.json", "chromium_double_ingot_to_chromium_plate"),
    ("materials/chromium/compressor/main.json", "chromium_ingot_to_chromium_plate"),
    ("materials/coal/compressor/coal.json", "coal_dust_to_coal"),
    ("materials/coke/compressor/dust.json", "coke_dust_to_coke"),
    ("materials/compressor/tungsten_tiny_dust_to_ingot.json", "tungsten_tiny_dust_to_tungsten_nugget"),
    ("materials/copper/compressor/double_ingot.json", "copper_double_ingot_to_copper_plate"),
    ("materials/copper/compressor/main.json", "copper_ingot_to_copper_plate"),
    ("materials/copper/compressor/plate.json", "copper_plate_to_copper_curved_plate"),
    ("materials/copper/compressor/ring.json", "copper_rod_to_copper_ring"),
    ("materials/cupronickel/compressor/double_ingot.json", "cupronickel_double_ingot_to_cupronickel_plate"),
    ("materials/cupronickel/compressor/main.json", "cupronickel_ingot_to_cupronickel_plate"),
    ("materials/diamond/compressor/main.json", "diamond_to_diamond_plate"),
    ("materials/electrum/compressor/double_ingot.json", "electrum_double_ingot_to_electrum_plate"),
    ("materials/electrum/compressor/main.json", "electrum_ingot_to_electrum_plate"),
    ("materials/emerald/compressor/main.json", "emerald_to_emerald_plate"),
    ("materials/gold/compressor/double_ingot.json", "gold_double_ingot_to_gold_plate"),
    ("materials/gold/compressor/main.json", "gold_ingot_to_gold_plate"),
    ("materials/gold/compressor/plate.json", "gold_plate_to_gold_curved_plate"),
    ("materials/gold/compressor/ring.json", "gold_rod_to_gold_ring"),
    ("materials/invar/compressor/double_ingot.json", "invar_double_ingot_to_invar_plate"),
    ("materials/invar/compressor/main.json", "invar_ingot_to_invar_plate"),
    ("materials/invar/compressor/ring.json", "invar_rod_to_invar_ring"),
    ("materials/iridium/compressor/plate.json", "iridium_plate_to_iridium_curved_plate"),
    ("materials/iron/compressor/double_ingot.json", "iron_double_ingot_to_iron_plate"),
    ("materials/iron/compressor/main.json", "iron_ingot_to_iron_plate"),
    ("materials/iron/compressor/ring.json", "iron_rod_to_iron_ring"),
    ("materials/kanthal/compressor/double_ingot.json", "kanthal_double_ingot_to_kanthal_plate"),
    ("materials/kanthal/compressor/main.json", "kanthal_ingot_to_kanthal_plate"),
    ("materials/lapis/compressor/lapis.json", "lapis_dust_to_lapis_lazuli"),
    ("materials/lead/compressor/double_ingot.json", "lead_double_ingot_to_lead_plate"),
    ("materials/lead/compressor/main.json", "lead_ingot_to_lead_plate"),
    ("materials/lignite_coal/compressor/lignite_coal.json", "lignite_coal_dust_to_lignite_coal"),
    ("materials/nickel/compressor/double_ingot.json", "nickel_double_ingot_to_nickel_plate"),
    ("materials/nickel/compressor/main.json", "nickel_ingot_to_nickel_plate"),
    ("materials/platinum/compressor/double_ingot.json", "platinum_double_ingot_to_platinum_plate"),
    ("materials/platinum/compressor/main.json", "platinum_ingot_to_platinum_plate"),
    ("materials/quartz/compressor/quartz.json", "quartz_dust_to_quartz"),
    ("materials/silicon/compressor/double_ingot.json", "silicon_double_ingot_to_silicon_plate"),
    ("materials/silicon/compressor/main.json", "silicon_ingot_to_silicon_plate"),
    ("materials/silver/compressor/double_ingot.json", "silver_double_ingot_to_silver_plate"),
    ("materials/silver/compressor/main.json", "silver_ingot_to_silver_plate"),
    ("materials/stainless_steel/compressor/double_ingot.json", "stainless_steel_double_ingot_to_stainless_steel_plate"),
    ("materials/stainless_steel/compressor/main.json", "stainless_steel_ingot_to_stainless_steel_plate"),
    ("materials/stainless_steel/compressor/plate.json", "stainless_steel_plate_to_stainless_steel_curved_plate"),
    ("materials/stainless_steel/compressor/ring.json", "stainless_steel_rod_to_stainless_steel_ring"),
    ("materials/steel/compressor/double_ingot.json", "steel_double_ingot_to_steel_plate"),
    ("materials/steel/compressor/main.json", "steel_ingot_to_steel_plate"),
    ("materials/steel/compressor/plate.json", "steel_plate_to_steel_curved_plate"),
    ("materials/steel/compressor/ring.json", "steel_rod_to_steel_ring"),
    ("materials/superconductor/compressor/double_ingot.json", "superconductor_double_ingot_to_superconductor_plate"),
    ("materials/superconductor/compressor/main.json", "superconductor_ingot_to_superconductor_plate"),
    ("materials/tin/compressor/double_ingot.json", "tin_double_ingot_to_tin_plate"),
    ("materials/tin/compressor/main.json", "tin_ingot_to_tin_plate"),
    ("materials/tin/compressor/plate.json", "tin_plate_to_tin_curved_plate"),
    ("materials/tin/compressor/ring.json", "tin_rod_to_tin_ring"),
    ("materials/titanium/compressor/double_ingot.json", "titanium_double_ingot_to_titanium_plate"),
    ("materials/titanium/compressor/main.json", "titanium_ingot_to_titanium_plate"),
    ("materials/titanium/compressor/plate.json", "titanium_plate_to_titanium_curved_plate"),
    ("materials/titanium/compressor/ring.json", "titanium_rod_to_titanium_ring"),
    ("materials/tungsten/compressor/double_ingot.json", "tungsten_double_ingot_to_tungsten_plate"),
    ("materials/tungsten/compressor/main.json", "tungsten_ingot_to_tungsten_plate"),
    ("vanilla_recipes/compressor/diamond_from_coal.json", "coal_block_to_diamond"),
    ("vanilla_recipes/compressor/packed_mud.json", "mud_to_packed_mud"),
    ("vanilla_recipes/compressor/paper_with_sugarcane.json", "sugar_cane_to_paper"),
    ("vanilla_recipes/compressor/string_to_wool.json", "string_to_wool"),
]


# Slice 31: the jar's wiremill-type files (`type ==
# modern_industrialization:wiremill`, 13 files counted directly from the
# jar). 10 carry: one c:plates/<mat> in, exactly 2 <mat>_wire certain out,
# eu 2 with the jar durations (100/200/400). The 3 fine-wire files stay
# blocked per item (outputs not registered): copper_fine_wire (copper
# wiremill/fine_wire.json), electrum_fine_wire (electrum
# wiremill/fine_wire.json), platinum_fine_wire (platinum
# wiremill/fine_wire.json).
WIREMILL_SELECTED = [
    ("materials/aluminum/wiremill/wire.json", "aluminum_plate_to_aluminum_wire"),
    ("materials/annealed_copper/wiremill/wire.json", "annealed_copper_plate_to_annealed_copper_wire"),
    ("materials/copper/wiremill/wire.json", "copper_plate_to_copper_wire"),
    ("materials/cupronickel/wiremill/wire.json", "cupronickel_plate_to_cupronickel_wire"),
    ("materials/electrum/wiremill/wire.json", "electrum_plate_to_electrum_wire"),
    ("materials/kanthal/wiremill/wire.json", "kanthal_plate_to_kanthal_wire"),
    ("materials/platinum/wiremill/wire.json", "platinum_plate_to_platinum_wire"),
    ("materials/silver/wiremill/wire.json", "silver_plate_to_silver_wire"),
    ("materials/superconductor/wiremill/wire.json", "superconductor_plate_to_superconductor_wire"),
    ("materials/tin/wiremill/wire.json", "tin_plate_to_tin_wire"),
]


# Slice 32: the jar's cutting-machine-type files (`type ==
# modern_industrialization:cutting_machine`, 113 files counted directly
# from the jar; every file is 1 item in / 1 item out / 1 mB lubricant in).
# 111 carry (gate in notes.md slice 32); the create compat row and the
# silicon wafer row stay blocked per item. Recipe ids derive from the
# concrete input item to the output item, tag-expanded per member.
CUTTING_SELECTED = [
    "cutting_machine/planks/acacia.json",
    "cutting_machine/planks/birch.json",
    "cutting_machine/planks/cherry.json",
    "cutting_machine/planks/crimson.json",
    "cutting_machine/planks/dark_oak.json",
    "cutting_machine/planks/jungle.json",
    "cutting_machine/planks/mangrove.json",
    "cutting_machine/planks/oak.json",
    "cutting_machine/planks/spruce.json",
    "cutting_machine/planks/warped.json",
    "cutting_machine/slabs/acacia.json",
    "cutting_machine/slabs/birch.json",
    "cutting_machine/slabs/cherry.json",
    "cutting_machine/slabs/crimson.json",
    "cutting_machine/slabs/dark_oak.json",
    "cutting_machine/slabs/jungle.json",
    "cutting_machine/slabs/mangrove.json",
    "cutting_machine/slabs/oak.json",
    "cutting_machine/slabs/spruce.json",
    "cutting_machine/slabs/warped.json",
    "cutting_machine/stripped/acacia.json",
    "cutting_machine/stripped/birch.json",
    "cutting_machine/stripped/cherry.json",
    "cutting_machine/stripped/crimson.json",
    "cutting_machine/stripped/dark_oak.json",
    "cutting_machine/stripped/jungle.json",
    "cutting_machine/stripped/mangrove.json",
    "cutting_machine/stripped/oak.json",
    "cutting_machine/stripped/spruce.json",
    "cutting_machine/stripped/warped.json",
    "cutting_machine/stripped_wood/acacia.json",
    "cutting_machine/stripped_wood/birch.json",
    "cutting_machine/stripped_wood/cherry.json",
    "cutting_machine/stripped_wood/crimson.json",
    "cutting_machine/stripped_wood/dark_oak.json",
    "cutting_machine/stripped_wood/jungle.json",
    "cutting_machine/stripped_wood/mangrove.json",
    "cutting_machine/stripped_wood/oak.json",
    "cutting_machine/stripped_wood/spruce.json",
    "cutting_machine/stripped_wood/warped.json",
    "dyes/black/cutting_machine/carpet.json",
    "dyes/black/cutting_machine/glass_pane.json",
    "dyes/blue/cutting_machine/carpet.json",
    "dyes/blue/cutting_machine/glass_pane.json",
    "dyes/brown/cutting_machine/carpet.json",
    "dyes/brown/cutting_machine/glass_pane.json",
    "dyes/cyan/cutting_machine/carpet.json",
    "dyes/cyan/cutting_machine/glass_pane.json",
    "dyes/gray/cutting_machine/carpet.json",
    "dyes/gray/cutting_machine/glass_pane.json",
    "dyes/green/cutting_machine/carpet.json",
    "dyes/green/cutting_machine/glass_pane.json",
    "dyes/light_blue/cutting_machine/carpet.json",
    "dyes/light_blue/cutting_machine/glass_pane.json",
    "dyes/light_gray/cutting_machine/carpet.json",
    "dyes/light_gray/cutting_machine/glass_pane.json",
    "dyes/lime/cutting_machine/carpet.json",
    "dyes/lime/cutting_machine/glass_pane.json",
    "dyes/magenta/cutting_machine/carpet.json",
    "dyes/magenta/cutting_machine/glass_pane.json",
    "dyes/orange/cutting_machine/carpet.json",
    "dyes/orange/cutting_machine/glass_pane.json",
    "dyes/pink/cutting_machine/carpet.json",
    "dyes/pink/cutting_machine/glass_pane.json",
    "dyes/purple/cutting_machine/carpet.json",
    "dyes/purple/cutting_machine/glass_pane.json",
    "dyes/red/cutting_machine/carpet.json",
    "dyes/red/cutting_machine/glass_pane.json",
    "dyes/white/cutting_machine/carpet.json",
    "dyes/white/cutting_machine/glass_pane.json",
    "dyes/yellow/cutting_machine/carpet.json",
    "dyes/yellow/cutting_machine/glass_pane.json",
    "materials/aluminum/cutting_machine/double_ingot.json",
    "materials/aluminum/cutting_machine/main.json",
    "materials/aluminum/cutting_machine/rod.json",
    "materials/bronze/cutting_machine/double_ingot.json",
    "materials/bronze/cutting_machine/main.json",
    "materials/bronze/cutting_machine/rod.json",
    "materials/cadmium/cutting_machine/double_ingot.json",
    "materials/cadmium/cutting_machine/main.json",
    "materials/copper/cutting_machine/double_ingot.json",
    "materials/copper/cutting_machine/main.json",
    "materials/copper/cutting_machine/rod.json",
    "materials/gold/cutting_machine/double_ingot.json",
    "materials/gold/cutting_machine/main.json",
    "materials/gold/cutting_machine/rod.json",
    "materials/he_mox/cutting_machine/main.json",
    "materials/he_uranium/cutting_machine/main.json",
    "materials/invar/cutting_machine/double_ingot.json",
    "materials/invar/cutting_machine/main.json",
    "materials/invar/cutting_machine/rod.json",
    "materials/iron/cutting_machine/double_ingot.json",
    "materials/iron/cutting_machine/main.json",
    "materials/iron/cutting_machine/rod.json",
    "materials/le_mox/cutting_machine/main.json",
    "materials/le_uranium/cutting_machine/main.json",
    "materials/stainless_steel/cutting_machine/double_ingot.json",
    "materials/stainless_steel/cutting_machine/main.json",
    "materials/stainless_steel/cutting_machine/rod.json",
    "materials/steel/cutting_machine/double_ingot.json",
    "materials/steel/cutting_machine/main.json",
    "materials/steel/cutting_machine/rod.json",
    "materials/tin/cutting_machine/double_ingot.json",
    "materials/tin/cutting_machine/main.json",
    "materials/tin/cutting_machine/rod.json",
    "materials/titanium/cutting_machine/double_ingot.json",
    "materials/titanium/cutting_machine/main.json",
    "materials/titanium/cutting_machine/rod.json",
    "materials/uranium/cutting_machine/main.json",
    "vanilla_recipes/cutting_machine/glass_panes.json",
    "vanilla_recipes/cutting_machine/sticks.json",
]


# Slice 33: the jar's packer-type files (`type ==
# modern_industrialization:packer`, 290 files counted directly from the
# jar — FINDINGS/brief cited 295, an overcount of 5). Selected rows
# have every input concrete-or-tag-resolved to a registered item
# (the two packer template catalysts are registered by
# gen_packers.py), a registered output, eu 2 and no conditions;
# inputs expand over tag members (cartesian). Blocked families stay
# blocked per item: create compat rows, the eu-1000000 quantum
# upgrades, <mat>_block and MI cable outputs, fuel rods,
# steel_upgrade rows, wheat/wax and blastproof_alloy rows.
PACKER_SELECTED = [
    "materials/aluminum/packer/blade.json",
    "materials/aluminum/packer/double_ingot.json",
    "materials/aluminum/packer/dust.json",
    "materials/aluminum/packer/ingot.json",
    "materials/aluminum/packer/large_plate.json",
    "materials/annealed_copper/packer/double_ingot.json",
    "materials/annealed_copper/packer/dust.json",
    "materials/annealed_copper/packer/ingot.json",
    "materials/antimony/packer/dust.json",
    "materials/antimony/packer/ingot.json",
    "materials/battery_alloy/packer/double_ingot.json",
    "materials/battery_alloy/packer/dust.json",
    "materials/battery_alloy/packer/ingot.json",
    "materials/beryllium/packer/double_ingot.json",
    "materials/beryllium/packer/dust.json",
    "materials/beryllium/packer/ingot.json",
    "materials/bronze/packer/blade.json",
    "materials/bronze/packer/double_ingot.json",
    "materials/bronze/packer/dust.json",
    "materials/bronze/packer/ingot.json",
    "materials/cadmium/packer/double_ingot.json",
    "materials/cadmium/packer/dust.json",
    "materials/carbon/packer/large_plate.json",
    "materials/chromium/packer/double_ingot.json",
    "materials/chromium/packer/dust.json",
    "materials/chromium/packer/ingot.json",
    "materials/coal/packer/block.json",
    "materials/copper/packer/blade.json",
    "materials/copper/packer/block.json",
    "materials/copper/packer/double_ingot.json",
    "materials/copper/packer/dust.json",
    "materials/copper/packer/ingot.json",
    "materials/copper/packer/raw_metal_block.json",
    "materials/cupronickel/packer/double_ingot.json",
    "materials/cupronickel/packer/dust.json",
    "materials/cupronickel/packer/ingot.json",
    "materials/diamond/packer/block.json",
    "materials/diamond/packer/large_plate.json",
    "materials/electrum/packer/double_ingot.json",
    "materials/electrum/packer/dust.json",
    "materials/electrum/packer/ingot.json",
    "materials/emerald/packer/block.json",
    "materials/gold/packer/block.json",
    "materials/gold/packer/double_ingot.json",
    "materials/gold/packer/dust.json",
    "materials/gold/packer/ingot.json",
    "materials/gold/packer/raw_metal_block.json",
    "materials/he_mox/packer/dust.json",
    "materials/he_mox/packer/ingot.json",
    "materials/he_uranium/packer/dust.json",
    "materials/he_uranium/packer/ingot.json",
    "materials/invar/packer/double_ingot.json",
    "materials/invar/packer/dust.json",
    "materials/invar/packer/ingot.json",
    "materials/invar/packer/large_plate.json",
    "materials/iridium/packer/dust.json",
    "materials/iridium/packer/ingot.json",
    "materials/iron/packer/block.json",
    "materials/iron/packer/double_ingot.json",
    "materials/iron/packer/dust.json",
    "materials/iron/packer/ingot.json",
    "materials/iron/packer/large_plate.json",
    "materials/iron/packer/raw_metal_block.json",
    "materials/kanthal/packer/double_ingot.json",
    "materials/kanthal/packer/dust.json",
    "materials/kanthal/packer/ingot.json",
    "materials/lapis/packer/block.json",
    "materials/le_mox/packer/dust.json",
    "materials/le_mox/packer/ingot.json",
    "materials/le_uranium/packer/dust.json",
    "materials/le_uranium/packer/ingot.json",
    "materials/lead/packer/double_ingot.json",
    "materials/lead/packer/dust.json",
    "materials/lead/packer/ingot.json",
    "materials/nickel/packer/double_ingot.json",
    "materials/nickel/packer/dust.json",
    "materials/nickel/packer/ingot.json",
    "materials/platinum/packer/double_ingot.json",
    "materials/platinum/packer/dust.json",
    "materials/platinum/packer/ingot.json",
    "materials/plutonium/packer/dust.json",
    "materials/plutonium/packer/ingot.json",
    "materials/redstone/packer/block.json",
    "materials/silicon/packer/double_ingot.json",
    "materials/silicon/packer/dust.json",
    "materials/silicon/packer/ingot.json",
    "materials/silver/packer/double_ingot.json",
    "materials/silver/packer/dust.json",
    "materials/silver/packer/ingot.json",
    "materials/stainless_steel/packer/blade.json",
    "materials/stainless_steel/packer/double_ingot.json",
    "materials/stainless_steel/packer/dust.json",
    "materials/stainless_steel/packer/ingot.json",
    "materials/stainless_steel/packer/large_plate.json",
    "materials/steel/packer/double_ingot.json",
    "materials/steel/packer/dust.json",
    "materials/steel/packer/ingot.json",
    "materials/steel/packer/large_plate.json",
    "materials/superconductor/packer/double_ingot.json",
    "materials/superconductor/packer/dust.json",
    "materials/superconductor/packer/ingot.json",
    "materials/tin/packer/blade.json",
    "materials/tin/packer/double_ingot.json",
    "materials/tin/packer/dust.json",
    "materials/tin/packer/ingot.json",
    "materials/titanium/packer/blade.json",
    "materials/titanium/packer/double_ingot.json",
    "materials/titanium/packer/dust.json",
    "materials/titanium/packer/ingot.json",
    "materials/titanium/packer/large_plate.json",
    "materials/tungsten/packer/double_ingot.json",
    "materials/tungsten/packer/dust.json",
    "materials/tungsten/packer/ingot.json",
    "materials/tungsten/packer/large_plate.json",
    "materials/uranium/packer/dust.json",
    "materials/uranium/packer/ingot.json",
    "materials/uranium_235/packer/dust.json",
    "materials/uranium_235/packer/ingot.json",
    "materials/uranium_238/packer/dust.json",
    "materials/uranium_238/packer/ingot.json",
    "packer/stripped_wood/acacia.json",
    "packer/stripped_wood/birch.json",
    "packer/stripped_wood/cherry.json",
    "packer/stripped_wood/crimson.json",
    "packer/stripped_wood/dark_oak.json",
    "packer/stripped_wood/jungle.json",
    "packer/stripped_wood/mangrove.json",
    "packer/stripped_wood/oak.json",
    "packer/stripped_wood/spruce.json",
    "packer/stripped_wood/warped.json",
    "packer/wood/acacia.json",
    "packer/wood/birch.json",
    "packer/wood/cherry.json",
    "packer/wood/crimson.json",
    "packer/wood/dark_oak.json",
    "packer/wood/jungle.json",
    "packer/wood/mangrove.json",
    "packer/wood/oak.json",
    "packer/wood/spruce.json",
    "packer/wood/warped.json",
    "vanilla_recipes/packer/activator_rail.json",
    "vanilla_recipes/packer/amethyst_block.json",
    "vanilla_recipes/packer/blue_ice.json",
    "vanilla_recipes/packer/bone_block.json",
    "vanilla_recipes/packer/bricks.json",
    "vanilla_recipes/packer/bucket.json",
    "vanilla_recipes/packer/chains.json",
    "vanilla_recipes/packer/chest_minecart.json",
    "vanilla_recipes/packer/detector_rail.json",
    "vanilla_recipes/packer/dried_kelp.json",
    "vanilla_recipes/packer/dripstone.json",
    "vanilla_recipes/packer/furnace.json",
    "vanilla_recipes/packer/furnace_minecart.json",
    "vanilla_recipes/packer/glistering_melon_slice.json",
    "vanilla_recipes/packer/glowstone_block.json",
    "vanilla_recipes/packer/golden_carrot.json",
    "vanilla_recipes/packer/hayblock.json",
    "vanilla_recipes/packer/honeycomb.json",
    "vanilla_recipes/packer/hopper_minecart.json",
    "vanilla_recipes/packer/magma_block.json",
    "vanilla_recipes/packer/magma_cream.json",
    "vanilla_recipes/packer/melon.json",
    "vanilla_recipes/packer/minecart.json",
    "vanilla_recipes/packer/mud_bricks.json",
    "vanilla_recipes/packer/nether_bricks.json",
    "vanilla_recipes/packer/nether_warts.json",
    "vanilla_recipes/packer/netherite.json",
    "vanilla_recipes/packer/packed_ice.json",
    "vanilla_recipes/packer/prismarine.json",
    "vanilla_recipes/packer/prismarine_bricks.json",
    "vanilla_recipes/packer/purpur.json",
    "vanilla_recipes/packer/quartz_block.json",
    "vanilla_recipes/packer/red_sandstone.json",
    "vanilla_recipes/packer/sandstone.json",
    "vanilla_recipes/packer/slimeblock.json",
    "vanilla_recipes/packer/snowblock.json",
    "vanilla_recipes/packer/tnt_minecart.json",
]


# Slice 34: the jar's unpacker-type files (`type ==
# modern_industrialization:unpacker`, 192 files counted directly from
# the jar -- FINDINGS/brief cited 192, exact). Selected rows have
# every input concrete-or-tag-resolved to a registered item, every
# output registered, eu 2 and no conditions; inputs expand over tag
# members (cartesian). Blocked families stay blocked per item: the
# create compat rows, <mat>_block MI inputs, MI cable/hull/casing/
# tank outputs, the steel-upgrade rows, the coil-to-cable rows and
# the tiny-dust rows whose output item is not registered. All
# thirty-five two-entry jar files are among the blocked: every
# carried row has one output entry (the machine still declares two
# output slots, upstream's 1, 2, 0, 0).
UNPACKER_SELECTED = [
    "materials/aluminum/unpacker/nugget.json",
    "materials/aluminum/unpacker/tiny_dust.json",
    "materials/annealed_copper/unpacker/nugget.json",
    "materials/annealed_copper/unpacker/tiny_dust.json",
    "materials/antimony/unpacker/nugget.json",
    "materials/antimony/unpacker/tiny_dust.json",
    "materials/battery_alloy/unpacker/nugget.json",
    "materials/battery_alloy/unpacker/tiny_dust.json",
    "materials/beryllium/unpacker/nugget.json",
    "materials/beryllium/unpacker/tiny_dust.json",
    "materials/bronze/unpacker/nugget.json",
    "materials/bronze/unpacker/tiny_dust.json",
    "materials/cadmium/unpacker/tiny_dust.json",
    "materials/chromium/unpacker/nugget.json",
    "materials/chromium/unpacker/tiny_dust.json",
    "materials/coal/unpacker/gem.json",
    "materials/copper/unpacker/ingot.json",
    "materials/copper/unpacker/nugget.json",
    "materials/copper/unpacker/raw_metal.json",
    "materials/copper/unpacker/tiny_dust.json",
    "materials/cupronickel/unpacker/nugget.json",
    "materials/cupronickel/unpacker/tiny_dust.json",
    "materials/diamond/unpacker/gem.json",
    "materials/electrum/unpacker/nugget.json",
    "materials/electrum/unpacker/tiny_dust.json",
    "materials/emerald/unpacker/gem.json",
    "materials/gold/unpacker/ingot.json",
    "materials/gold/unpacker/nugget.json",
    "materials/gold/unpacker/raw_metal.json",
    "materials/gold/unpacker/tiny_dust.json",
    "materials/he_mox/unpacker/nugget.json",
    "materials/he_mox/unpacker/tiny_dust.json",
    "materials/he_uranium/unpacker/nugget.json",
    "materials/he_uranium/unpacker/tiny_dust.json",
    "materials/invar/unpacker/nugget.json",
    "materials/invar/unpacker/tiny_dust.json",
    "materials/iridium/unpacker/nugget.json",
    "materials/iridium/unpacker/tiny_dust.json",
    "materials/iron/unpacker/ingot.json",
    "materials/iron/unpacker/nugget.json",
    "materials/iron/unpacker/raw_metal.json",
    "materials/iron/unpacker/tiny_dust.json",
    "materials/kanthal/unpacker/nugget.json",
    "materials/kanthal/unpacker/tiny_dust.json",
    "materials/lapis/unpacker/gem.json",
    "materials/le_mox/unpacker/nugget.json",
    "materials/le_mox/unpacker/tiny_dust.json",
    "materials/le_uranium/unpacker/nugget.json",
    "materials/le_uranium/unpacker/tiny_dust.json",
    "materials/lead/unpacker/nugget.json",
    "materials/lead/unpacker/tiny_dust.json",
    "materials/nickel/unpacker/nugget.json",
    "materials/nickel/unpacker/tiny_dust.json",
    "materials/platinum/unpacker/nugget.json",
    "materials/platinum/unpacker/tiny_dust.json",
    "materials/plutonium/unpacker/nugget.json",
    "materials/plutonium/unpacker/tiny_dust.json",
    "materials/redstone/unpacker/dust.json",
    "materials/silicon/unpacker/nugget.json",
    "materials/silicon/unpacker/tiny_dust.json",
    "materials/silver/unpacker/nugget.json",
    "materials/silver/unpacker/tiny_dust.json",
    "materials/stainless_steel/unpacker/nugget.json",
    "materials/stainless_steel/unpacker/tiny_dust.json",
    "materials/steel/unpacker/nugget.json",
    "materials/steel/unpacker/tiny_dust.json",
    "materials/superconductor/unpacker/nugget.json",
    "materials/superconductor/unpacker/tiny_dust.json",
    "materials/tin/unpacker/nugget.json",
    "materials/tin/unpacker/tiny_dust.json",
    "materials/titanium/unpacker/nugget.json",
    "materials/titanium/unpacker/tiny_dust.json",
    "materials/tungsten/unpacker/nugget.json",
    "materials/tungsten/unpacker/tiny_dust.json",
    "materials/uranium/unpacker/nugget.json",
    "materials/uranium/unpacker/tiny_dust.json",
    "materials/uranium_235/unpacker/nugget.json",
    "materials/uranium_235/unpacker/tiny_dust.json",
    "materials/uranium_238/unpacker/nugget.json",
    "materials/uranium_238/unpacker/tiny_dust.json",
]

# Slice 35: the jar's polarizer-type files. All 3 carry once the four items
# they read are registered (the three magnetic items and neodymium_dust);
# the two tag inputs expand through TAG_ITEMS.
POLARIZER_SELECTED = [
    "electric_age/component/polarizer/stainless_steel_rod_magnetic.json",
    "materials/cupronickel/polarizer/wire_magnetic.json",
    "materials/steel/polarizer/rod_magnetic.json",
]

# The vanilla items a `#c:` tag holds in this pack. The tag is what the jar
# names; these are the concrete ids the port matches on (a second recipe per
# variant, as the tag would give the machine).
TAG_ITEMS = {
    "c:ores/copper": ["minecraft:copper_ore", "minecraft:deepslate_copper_ore"],
    "c:ores/iron": ["minecraft:iron_ore", "minecraft:deepslate_iron_ore"],
    "c:ores/gold": ["minecraft:gold_ore", "minecraft:deepslate_gold_ore"],
    "c:ingots/iron": ["minecraft:iron_ingot"],
    "c:ingots/copper": ["minecraft:copper_ingot"],
    "c:ingots/gold": ["minecraft:gold_ingot"],
    "c:raw_materials/iron": ["minecraft:raw_iron"],
    "c:raw_materials/copper": ["minecraft:raw_copper"],
    "c:raw_materials/gold": ["minecraft:raw_gold"],
    "c:ores/coal": ["minecraft:coal_ore", "minecraft:deepslate_coal_ore"],
    "c:ores/diamond": ["minecraft:diamond_ore", "minecraft:deepslate_diamond_ore"],
    "c:ores/emerald": ["minecraft:emerald_ore", "minecraft:deepslate_emerald_ore"],
    "c:ores/lapis": ["minecraft:lapis_ore", "minecraft:deepslate_lapis_ore"],
    "c:ores/redstone": ["minecraft:redstone_ore", "minecraft:deepslate_redstone_ore"],
    "c:ores/bauxite": [
        "modern_industrialization:bauxite_ore",
        "modern_industrialization:deepslate_bauxite_ore",
    ],
    "c:ores/lignite_coal": [
        "modern_industrialization:lignite_coal_ore",
        "modern_industrialization:deepslate_lignite_coal_ore",
    ],
    "c:ores/monazite": [
        "modern_industrialization:monazite_ore",
        "modern_industrialization:deepslate_monazite_ore",
    ],
    "c:ores/salt": [
        "modern_industrialization:salt_ore",
        "modern_industrialization:deepslate_salt_ore",
    ],
    "c:ores/quartz": ["modern_industrialization:quartz_ore"],
    "c:ingots/aluminum": ["modern_industrialization:aluminum_ingot"],
    "c:dusts/bauxite": ["modern_industrialization:bauxite_dust"],
    "c:dusts/emerald": ["modern_industrialization:emerald_dust"],
    "c:dusts/monazite": ["modern_industrialization:monazite_dust"],
    "c:dusts/salt": ["modern_industrialization:salt_dust"],
    "c:dusts/sulfur": ["modern_industrialization:sulfur_dust"],
    # Slice 38: the centrifuge's tag inputs, each the jar's single member.
    "c:dusts/ruby": ["modern_industrialization:ruby_dust"],
    "c:tiny_dusts/monazite": ["modern_industrialization:monazite_tiny_dust"],
    "c:raw_materials/platinum": ["modern_industrialization:raw_platinum"],
    "c:raw_materials/titanium": ["modern_industrialization:raw_titanium"],
    "c:tiny_dusts/aluminum": ["modern_industrialization:aluminum_tiny_dust"],
    "c:tiny_dusts/annealed_copper": ["modern_industrialization:annealed_copper_tiny_dust"],
    "c:tiny_dusts/antimony": ["modern_industrialization:antimony_tiny_dust"],
    "c:tiny_dusts/battery_alloy": ["modern_industrialization:battery_alloy_tiny_dust"],
    "c:tiny_dusts/beryllium": ["modern_industrialization:beryllium_tiny_dust"],
    "c:tiny_dusts/bronze": ["modern_industrialization:bronze_tiny_dust"],
    "c:tiny_dusts/cadmium": ["modern_industrialization:cadmium_tiny_dust"],
    "c:tiny_dusts/chromium": ["modern_industrialization:chromium_tiny_dust"],
    "c:tiny_dusts/copper": ["modern_industrialization:copper_tiny_dust"],
    "c:tiny_dusts/cupronickel": ["modern_industrialization:cupronickel_tiny_dust"],
    "c:tiny_dusts/electrum": ["modern_industrialization:electrum_tiny_dust"],
    "c:tiny_dusts/gold": ["modern_industrialization:gold_tiny_dust"],
    "c:tiny_dusts/he_mox": ["modern_industrialization:he_mox_tiny_dust"],
    "c:tiny_dusts/he_uranium": ["modern_industrialization:he_uranium_tiny_dust"],
    "c:tiny_dusts/invar": ["modern_industrialization:invar_tiny_dust"],
    "c:tiny_dusts/iridium": ["modern_industrialization:iridium_tiny_dust"],
    "c:tiny_dusts/iron": ["modern_industrialization:iron_tiny_dust"],
    "c:tiny_dusts/kanthal": ["modern_industrialization:kanthal_tiny_dust"],
    "c:tiny_dusts/le_mox": ["modern_industrialization:le_mox_tiny_dust"],
    "c:tiny_dusts/le_uranium": ["modern_industrialization:le_uranium_tiny_dust"],
    "c:tiny_dusts/lead": ["modern_industrialization:lead_tiny_dust"],
    "c:tiny_dusts/nickel": ["modern_industrialization:nickel_tiny_dust"],
    "c:tiny_dusts/platinum": ["modern_industrialization:platinum_tiny_dust"],
    "c:tiny_dusts/plutonium": ["modern_industrialization:plutonium_tiny_dust"],
    "c:tiny_dusts/silicon": ["modern_industrialization:silicon_tiny_dust"],
    "c:tiny_dusts/silver": ["modern_industrialization:silver_tiny_dust"],
    "c:tiny_dusts/stainless_steel": ["modern_industrialization:stainless_steel_tiny_dust"],
    "c:tiny_dusts/steel": ["modern_industrialization:steel_tiny_dust"],
    "c:tiny_dusts/superconductor": ["modern_industrialization:superconductor_tiny_dust"],
    "c:tiny_dusts/tin": ["modern_industrialization:tin_tiny_dust"],
    "c:tiny_dusts/titanium": ["modern_industrialization:titanium_tiny_dust"],
    "c:tiny_dusts/uranium": ["modern_industrialization:uranium_tiny_dust"],
    "c:tiny_dusts/uranium_235": ["modern_industrialization:uranium_235_tiny_dust"],
    "c:tiny_dusts/uranium_238": ["modern_industrialization:uranium_238_tiny_dust"],
    # Slice 43: the assembler's fluid pipe input, the jar's own tag with all
    # 17 members registered from the jar (gen_machine_components.py).
    "modern_industrialization:fluid_pipes": [
        "modern_industrialization:fluid_pipe",
        "modern_industrialization:white_fluid_pipe",
        "modern_industrialization:light_gray_fluid_pipe",
        "modern_industrialization:gray_fluid_pipe",
        "modern_industrialization:black_fluid_pipe",
        "modern_industrialization:brown_fluid_pipe",
        "modern_industrialization:red_fluid_pipe",
        "modern_industrialization:orange_fluid_pipe",
        "modern_industrialization:yellow_fluid_pipe",
        "modern_industrialization:lime_fluid_pipe",
        "modern_industrialization:green_fluid_pipe",
        "modern_industrialization:cyan_fluid_pipe",
        "modern_industrialization:light_blue_fluid_pipe",
        "modern_industrialization:blue_fluid_pipe",
        "modern_industrialization:purple_fluid_pipe",
        "modern_industrialization:magenta_fluid_pipe",
        "modern_industrialization:pink_fluid_pipe",
    ],
    # Slice 45: the assembler's item pipe input, the jar's own tag with all
    # 17 members registered from the jar (gen_machine_components.py).
    "modern_industrialization:item_pipes": [
        "modern_industrialization:item_pipe",
        "modern_industrialization:white_item_pipe",
        "modern_industrialization:light_gray_item_pipe",
        "modern_industrialization:gray_item_pipe",
        "modern_industrialization:black_item_pipe",
        "modern_industrialization:brown_item_pipe",
        "modern_industrialization:red_item_pipe",
        "modern_industrialization:orange_item_pipe",
        "modern_industrialization:yellow_item_pipe",
        "modern_industrialization:lime_item_pipe",
        "modern_industrialization:green_item_pipe",
        "modern_industrialization:cyan_item_pipe",
        "modern_industrialization:light_blue_item_pipe",
        "modern_industrialization:blue_item_pipe",
        "modern_industrialization:purple_item_pipe",
        "modern_industrialization:magenta_item_pipe",
        "modern_industrialization:pink_item_pipe",
    ],
    # Slice 56: the assembler's coloured item pipe rows. The jar reads
    # NeoForge's convention tag c:dyes/<colour>; the jar ships no c:dyes tag
    # file, and the convention's member is the vanilla dye.
    "c:dyes/white": ["minecraft:white_dye"],
    "c:dyes/orange": ["minecraft:orange_dye"],
    "c:dyes/magenta": ["minecraft:magenta_dye"],
    "c:dyes/light_blue": ["minecraft:light_blue_dye"],
    "c:dyes/yellow": ["minecraft:yellow_dye"],
    "c:dyes/lime": ["minecraft:lime_dye"],
    "c:dyes/pink": ["minecraft:pink_dye"],
    "c:dyes/gray": ["minecraft:gray_dye"],
    "c:dyes/light_gray": ["minecraft:light_gray_dye"],
    "c:dyes/cyan": ["minecraft:cyan_dye"],
    "c:dyes/purple": ["minecraft:purple_dye"],
    "c:dyes/blue": ["minecraft:blue_dye"],
    "c:dyes/brown": ["minecraft:brown_dye"],
    "c:dyes/green": ["minecraft:green_dye"],
    "c:dyes/red": ["minecraft:red_dye"],
    "c:dyes/black": ["minecraft:black_dye"],
    "minecraft:stone_crafting_materials": ["minecraft:cobblestone", "minecraft:blackstone", "minecraft:cobbled_deepslate"],
    "minecraft:oak_logs": ["minecraft:oak_log", "minecraft:oak_wood", "minecraft:stripped_oak_log", "minecraft:stripped_oak_wood"],
    "minecraft:acacia_logs": ["minecraft:acacia_log", "minecraft:acacia_wood", "minecraft:stripped_acacia_log", "minecraft:stripped_acacia_wood"],
    "minecraft:birch_logs": ["minecraft:birch_log", "minecraft:birch_wood", "minecraft:stripped_birch_log", "minecraft:stripped_birch_wood"],
    "minecraft:cherry_logs": ["minecraft:cherry_log", "minecraft:cherry_wood", "minecraft:stripped_cherry_log", "minecraft:stripped_cherry_wood"],
    "minecraft:crimson_stems": ["minecraft:crimson_stem", "minecraft:stripped_crimson_stem", "minecraft:crimson_hyphae", "minecraft:stripped_crimson_hyphae"],
    "minecraft:dark_oak_logs": ["minecraft:dark_oak_log", "minecraft:dark_oak_wood", "minecraft:stripped_dark_oak_log", "minecraft:stripped_dark_oak_wood"],
    "minecraft:jungle_logs": ["minecraft:jungle_log", "minecraft:jungle_wood", "minecraft:stripped_jungle_log", "minecraft:stripped_jungle_wood"],
    "minecraft:mangrove_logs": ["minecraft:mangrove_log", "minecraft:mangrove_wood", "minecraft:stripped_mangrove_log", "minecraft:stripped_mangrove_wood"],
    "minecraft:spruce_logs": ["minecraft:spruce_log", "minecraft:spruce_wood", "minecraft:stripped_spruce_log", "minecraft:stripped_spruce_wood"],
    "minecraft:warped_stems": ["minecraft:warped_stem", "minecraft:stripped_warped_stem", "minecraft:warped_hyphae", "minecraft:stripped_warped_hyphae"],
    "minecraft:planks": ["minecraft:oak_planks", "minecraft:spruce_planks", "minecraft:birch_planks", "minecraft:jungle_planks", "minecraft:acacia_planks", "minecraft:dark_oak_planks", "minecraft:pale_oak_planks", "minecraft:crimson_planks", "minecraft:warped_planks", "minecraft:mangrove_planks", "minecraft:bamboo_planks", "minecraft:cherry_planks", "minecraft:poplar_planks"],
    "c:ingots/annealed_copper": ["modern_industrialization:annealed_copper_ingot"],
    "c:ingots/antimony": ["modern_industrialization:antimony_ingot"],
    "c:ingots/battery_alloy": ["modern_industrialization:battery_alloy_ingot"],
    "c:ingots/beryllium": ["modern_industrialization:beryllium_ingot"],
    "c:ingots/bronze": ["modern_industrialization:bronze_ingot"],
    "c:ingots/cadmium": ["modern_industrialization:cadmium_ingot"],
    "c:ingots/chromium": ["modern_industrialization:chromium_ingot"],
    "c:ingots/cupronickel": ["modern_industrialization:cupronickel_ingot"],
    "c:ingots/electrum": ["modern_industrialization:electrum_ingot"],
    "c:ingots/he_mox": ["modern_industrialization:he_mox_ingot"],
    "c:ingots/he_uranium": ["modern_industrialization:he_uranium_ingot"],
    "c:ingots/invar": ["modern_industrialization:invar_ingot"],
    "c:ingots/iridium": ["modern_industrialization:iridium_ingot"],
    "c:ingots/kanthal": ["modern_industrialization:kanthal_ingot"],
    "c:ingots/le_mox": ["modern_industrialization:le_mox_ingot"],
    "c:ingots/le_uranium": ["modern_industrialization:le_uranium_ingot"],
    "c:ingots/lead": ["modern_industrialization:lead_ingot"],
    "c:ingots/nickel": ["modern_industrialization:nickel_ingot"],
    "c:ingots/platinum": ["modern_industrialization:platinum_ingot"],
    "c:ingots/plutonium": ["modern_industrialization:plutonium_ingot"],
    "c:ingots/silicon": ["modern_industrialization:silicon_ingot"],
    "c:ingots/silver": ["modern_industrialization:silver_ingot"],
    "c:ingots/stainless_steel": ["modern_industrialization:stainless_steel_ingot"],
    "c:ingots/steel": ["modern_industrialization:steel_ingot"],
    "c:ingots/superconductor": ["modern_industrialization:superconductor_ingot"],
    "c:ingots/tin": ["modern_industrialization:tin_ingot"],
    "c:ingots/titanium": ["modern_industrialization:titanium_ingot"],
    "c:ingots/tungsten": ["modern_industrialization:tungsten_ingot"],
    "c:ingots/uranium": ["modern_industrialization:uranium_ingot"],
    "c:ingots/uranium_235": ["modern_industrialization:uranium_235_ingot"],
    "c:ingots/uranium_238": ["modern_industrialization:uranium_238_ingot"],
    "c:raw_materials/antimony": ["modern_industrialization:raw_antimony"],
    "c:raw_materials/iridium": ["modern_industrialization:raw_iridium"],
    "c:raw_materials/lead": ["modern_industrialization:raw_lead"],
    "c:raw_materials/nickel": ["modern_industrialization:raw_nickel"],
    "c:raw_materials/silver": ["modern_industrialization:raw_silver"],
    "c:raw_materials/tin": ["modern_industrialization:raw_tin"],
    "c:raw_materials/tungsten": ["modern_industrialization:raw_tungsten"],
    "c:raw_materials/uranium": ["modern_industrialization:raw_uranium"],
    "c:ores/antimony": [
        "modern_industrialization:antimony_ore",
        "modern_industrialization:deepslate_antimony_ore",
    ],
    "c:ores/iridium": ["modern_industrialization:iridium_ore"],
    "c:ores/lead": [
        "modern_industrialization:lead_ore",
        "modern_industrialization:deepslate_lead_ore",
    ],
    "c:ores/nickel": [
        "modern_industrialization:nickel_ore",
        "modern_industrialization:deepslate_nickel_ore",
    ],
    "c:ores/tin": [
        "modern_industrialization:tin_ore",
        "modern_industrialization:deepslate_tin_ore",
    ],
    "c:ores/tungsten": [
        "modern_industrialization:tungsten_ore",
        "modern_industrialization:deepslate_tungsten_ore",
    ],
    "c:ores/uranium": [
        "modern_industrialization:uranium_ore",
        "modern_industrialization:deepslate_uranium_ore",
    ],
    "c:ores/platinum": ["modern_industrialization:platinum_ore"],
    "c:ores/titanium": ["modern_industrialization:titanium_ore"],
    "c:plates/aluminum": ["modern_industrialization:aluminum_plate"],
    "c:plates/annealed_copper": ["modern_industrialization:annealed_copper_plate"],
    "c:plates/battery_alloy": ["modern_industrialization:battery_alloy_plate"],
    "c:plates/beryllium": ["modern_industrialization:beryllium_plate"],
    "c:plates/bronze": ["modern_industrialization:bronze_plate"],
    "c:plates/cadmium": ["modern_industrialization:cadmium_plate"],
    "c:plates/carbon": ["modern_industrialization:carbon_plate"],
    "c:plates/chromium": ["modern_industrialization:chromium_plate"],
    "c:plates/copper": ["modern_industrialization:copper_plate"],
    "c:plates/cupronickel": ["modern_industrialization:cupronickel_plate"],
    "c:plates/diamond": ["modern_industrialization:diamond_plate"],
    "c:plates/electrum": ["modern_industrialization:electrum_plate"],
    "c:plates/emerald": ["modern_industrialization:emerald_plate"],
    "c:plates/gold": ["modern_industrialization:gold_plate"],
    "c:plates/invar": ["modern_industrialization:invar_plate"],
    "c:plates/iridium": ["modern_industrialization:iridium_plate"],
    "c:plates/iron": ["modern_industrialization:iron_plate"],
    "c:plates/kanthal": ["modern_industrialization:kanthal_plate"],
    "c:plates/lead": ["modern_industrialization:lead_plate"],
    "c:plates/nickel": ["modern_industrialization:nickel_plate"],
    # Slice 58: the jar's c:plates/nuclear_alloy tag names the one MI plate,
    # which the port already registered (slice 54); its tag file is carried.
    "c:plates/nuclear_alloy": ["modern_industrialization:nuclear_alloy_plate"],
    # Slice 59: the jar's c:plates/blastproof_alloy tag names the one MI plate,
    # whose item this slice registers.
    "c:plates/blastproof_alloy": ["modern_industrialization:blastproof_alloy_plate"],
    "c:plates/platinum": ["modern_industrialization:platinum_plate"],
    "c:plates/silicon": ["modern_industrialization:silicon_plate"],
    "c:plates/silver": ["modern_industrialization:silver_plate"],
    "c:plates/stainless_steel": ["modern_industrialization:stainless_steel_plate"],
    "c:plates/steel": ["modern_industrialization:steel_plate"],
    "c:plates/superconductor": ["modern_industrialization:superconductor_plate"],
    "c:plates/tin": ["modern_industrialization:tin_plate"],
    "c:plates/titanium": ["modern_industrialization:titanium_plate"],
    "c:plates/tungsten": ["modern_industrialization:tungsten_plate"],
    "c:gears/aluminum": ["modern_industrialization:aluminum_gear"],
    "c:gears/bronze": ["modern_industrialization:bronze_gear"],
    "c:gears/copper": ["modern_industrialization:copper_gear"],
    "c:gears/gold": ["modern_industrialization:gold_gear"],
    "c:gears/invar": ["modern_industrialization:invar_gear"],
    "c:gears/iron": ["modern_industrialization:iron_gear"],
    "c:gears/stainless_steel": ["modern_industrialization:stainless_steel_gear"],
    "c:gears/steel": ["modern_industrialization:steel_gear"],
    "c:gears/tin": ["modern_industrialization:tin_gear"],
    "c:gears/titanium": ["modern_industrialization:titanium_gear"],
    "c:rods/aluminum": ["modern_industrialization:aluminum_rod"],
    "c:rods/bronze": ["modern_industrialization:bronze_rod"],
    "c:rods/cadmium": ["modern_industrialization:cadmium_rod"],
    "c:rods/copper": ["modern_industrialization:copper_rod"],
    "c:rods/gold": ["modern_industrialization:gold_rod"],
    "c:rods/he_mox": ["modern_industrialization:he_mox_rod"],
    "c:rods/he_uranium": ["modern_industrialization:he_uranium_rod"],
    "c:rods/invar": ["modern_industrialization:invar_rod"],
    "c:rods/iron": ["modern_industrialization:iron_rod"],
    "c:rods/le_mox": ["modern_industrialization:le_mox_rod"],
    "c:rods/le_uranium": ["modern_industrialization:le_uranium_rod"],
    "c:rods/stainless_steel": ["modern_industrialization:stainless_steel_rod"],
    "c:rods/steel": ["modern_industrialization:steel_rod"],
    "c:rods/tin": ["modern_industrialization:tin_rod"],
    "c:rods/titanium": ["modern_industrialization:titanium_rod"],
    "c:rods/uranium": ["modern_industrialization:uranium_rod"],
    # Slice 19: the jar's c:nuggets/<mat> tags name the MI nugget alone
    # for 32 materials. Iron and gold ship no MI nugget and no jar tag;
    # their rows take the vanilla nuggets (26.3 prepared
    # minecraft/tags/item/metal_nuggets.json lists exactly the vanilla
    # copper/iron/gold nuggets, and the jar's copper tag names only the
    # MI copper_nugget).
    "c:nuggets/aluminum": ["modern_industrialization:aluminum_nugget"],
    "c:nuggets/annealed_copper": ["modern_industrialization:annealed_copper_nugget"],
    "c:nuggets/antimony": ["modern_industrialization:antimony_nugget"],
    "c:nuggets/battery_alloy": ["modern_industrialization:battery_alloy_nugget"],
    "c:nuggets/beryllium": ["modern_industrialization:beryllium_nugget"],
    "c:nuggets/bronze": ["modern_industrialization:bronze_nugget"],
    "c:nuggets/chromium": ["modern_industrialization:chromium_nugget"],
    "c:nuggets/copper": ["modern_industrialization:copper_nugget"],
    "c:nuggets/cupronickel": ["modern_industrialization:cupronickel_nugget"],
    "c:nuggets/electrum": ["modern_industrialization:electrum_nugget"],
    "c:nuggets/gold": ["minecraft:gold_nugget"],
    "c:nuggets/he_mox": ["modern_industrialization:he_mox_nugget"],
    "c:nuggets/he_uranium": ["modern_industrialization:he_uranium_nugget"],
    "c:nuggets/invar": ["modern_industrialization:invar_nugget"],
    "c:nuggets/iridium": ["modern_industrialization:iridium_nugget"],
    "c:nuggets/iron": ["minecraft:iron_nugget"],
    "c:nuggets/kanthal": ["modern_industrialization:kanthal_nugget"],
    "c:nuggets/le_mox": ["modern_industrialization:le_mox_nugget"],
    "c:nuggets/le_uranium": ["modern_industrialization:le_uranium_nugget"],
    "c:nuggets/lead": ["modern_industrialization:lead_nugget"],
    "c:nuggets/nickel": ["modern_industrialization:nickel_nugget"],
    "c:nuggets/platinum": ["modern_industrialization:platinum_nugget"],
    "c:nuggets/plutonium": ["modern_industrialization:plutonium_nugget"],
    "c:nuggets/silicon": ["modern_industrialization:silicon_nugget"],
    "c:nuggets/silver": ["modern_industrialization:silver_nugget"],
    "c:nuggets/stainless_steel": ["modern_industrialization:stainless_steel_nugget"],
    "c:nuggets/steel": ["modern_industrialization:steel_nugget"],
    "c:nuggets/superconductor": ["modern_industrialization:superconductor_nugget"],
    "c:nuggets/tin": ["modern_industrialization:tin_nugget"],
    "c:nuggets/titanium": ["modern_industrialization:titanium_nugget"],
    "c:nuggets/tungsten": ["modern_industrialization:tungsten_nugget"],
    "c:nuggets/uranium": ["modern_industrialization:uranium_nugget"],
    "c:nuggets/uranium_235": ["modern_industrialization:uranium_235_nugget"],
    "c:nuggets/uranium_238": ["modern_industrialization:uranium_238_nugget"],
    # Slice 26: the 26.3 prepared tags resolved in
    # /home/adlf/Desktop/horizon/.local/horizon-client/26.3/data/
    # minecraft/tags/item/: terracotta names itself and its 16 dyed
    # forms (17); wool names its 16 colours; logs names
    # #minecraft:logs_that_burn, #minecraft:crimson_stems and
    # #minecraft:warped_stems, resolved through their sub-tags to 48
    # items (oak_log first for the base row id, the rest in prepared
    # order). The jar's c:dusts/lapis tag names the MI lapis_dust
    # alone, and this port registers that item, so it is the one
    # member here; the prepared tree has no c: namespace tag.
    "minecraft:terracotta": [
        "minecraft:terracotta", "minecraft:white_terracotta",
        "minecraft:orange_terracotta", "minecraft:magenta_terracotta",
        "minecraft:light_blue_terracotta", "minecraft:yellow_terracotta",
        "minecraft:lime_terracotta", "minecraft:pink_terracotta",
        "minecraft:gray_terracotta", "minecraft:light_gray_terracotta",
        "minecraft:cyan_terracotta", "minecraft:purple_terracotta",
        "minecraft:blue_terracotta", "minecraft:brown_terracotta",
        "minecraft:green_terracotta", "minecraft:red_terracotta",
        "minecraft:black_terracotta",
    ],
    "minecraft:logs": [
        "minecraft:oak_log",
        "minecraft:dark_oak_log", "minecraft:dark_oak_wood",
        "minecraft:stripped_dark_oak_log", "minecraft:stripped_dark_oak_wood",
        "minecraft:pale_oak_log", "minecraft:pale_oak_wood",
        "minecraft:stripped_pale_oak_log", "minecraft:stripped_pale_oak_wood",
        "minecraft:oak_wood",
        "minecraft:stripped_oak_log", "minecraft:stripped_oak_wood",
        "minecraft:acacia_log", "minecraft:acacia_wood",
        "minecraft:stripped_acacia_log", "minecraft:stripped_acacia_wood",
        "minecraft:birch_log", "minecraft:birch_wood",
        "minecraft:stripped_birch_log", "minecraft:stripped_birch_wood",
        "minecraft:jungle_log", "minecraft:jungle_wood",
        "minecraft:stripped_jungle_log", "minecraft:stripped_jungle_wood",
        "minecraft:spruce_log", "minecraft:spruce_wood",
        "minecraft:stripped_spruce_log", "minecraft:stripped_spruce_wood",
        "minecraft:mangrove_log", "minecraft:mangrove_wood",
        "minecraft:stripped_mangrove_log", "minecraft:stripped_mangrove_wood",
        "minecraft:cherry_log", "minecraft:cherry_wood",
        "minecraft:stripped_cherry_log", "minecraft:stripped_cherry_wood",
        "minecraft:poplar_log", "minecraft:poplar_wood",
        "minecraft:stripped_poplar_log", "minecraft:stripped_poplar_wood",
        "minecraft:crimson_stem", "minecraft:stripped_crimson_stem",
        "minecraft:crimson_hyphae", "minecraft:stripped_crimson_hyphae",
        "minecraft:warped_stem", "minecraft:stripped_warped_stem",
        "minecraft:warped_hyphae", "minecraft:stripped_warped_hyphae",
    ],
    "c:dusts/lapis": ["modern_industrialization:lapis_dust"],
    "minecraft:wool": [
        "minecraft:white_wool", "minecraft:orange_wool",
        "minecraft:magenta_wool", "minecraft:light_blue_wool",
        "minecraft:yellow_wool", "minecraft:lime_wool",
        "minecraft:pink_wool", "minecraft:gray_wool",
        "minecraft:light_gray_wool", "minecraft:cyan_wool",
        "minecraft:purple_wool", "minecraft:blue_wool",
        "minecraft:brown_wool", "minecraft:green_wool",
        "minecraft:red_wool", "minecraft:black_wool",
    ],
    # Slice 29: the compressor dust rows' tags. Each jar tag names this
    # port's MI dust alone (read from the jar's data/c/tags/item/dusts/
    # and tiny_dusts/ files at this slice's census), so each is the one
    # member here, as c:dusts/lapis above.
    "c:dusts/carbon": ["modern_industrialization:carbon_dust"],
    "c:dusts/coal": ["modern_industrialization:coal_dust"],
    "c:dusts/coke": ["modern_industrialization:coke_dust"],
    "c:dusts/lignite_coal": ["modern_industrialization:lignite_coal_dust"],
    "c:dusts/quartz": ["modern_industrialization:quartz_dust"],
    "c:tiny_dusts/tungsten": ["modern_industrialization:tungsten_tiny_dust"],
    # Slice 34 (unpacker): the vanilla storage-block members and the
    # MI dust members the carried unpacker rows read. The MI
    # `<mat>_block` members stay unresolved: those items are not
    # registered, so those jar files stay blocked(<mat>_block).
    "c:storage_blocks/coal": ["minecraft:coal_block"],
    "c:storage_blocks/copper": ["minecraft:copper_block"],
    "c:storage_blocks/diamond": ["minecraft:diamond_block"],
    "c:storage_blocks/emerald": ["minecraft:emerald_block"],
    "c:storage_blocks/gold": ["minecraft:gold_block"],
    "c:storage_blocks/iron": ["minecraft:iron_block"],
    "c:storage_blocks/lapis": ["minecraft:lapis_block"],
    "c:storage_blocks/redstone": ["minecraft:redstone_block"],
    "c:storage_blocks/raw_copper": ["minecraft:raw_copper_block"],
    "c:storage_blocks/raw_gold": ["minecraft:raw_gold_block"],
    "c:storage_blocks/raw_iron": ["minecraft:raw_iron_block"],
    "c:dusts/aluminum": ["modern_industrialization:aluminum_dust"],
    "c:dusts/annealed_copper": ["modern_industrialization:annealed_copper_dust"],
    "c:dusts/antimony": ["modern_industrialization:antimony_dust"],
    "c:dusts/battery_alloy": ["modern_industrialization:battery_alloy_dust"],
    "c:dusts/beryllium": ["modern_industrialization:beryllium_dust"],
    "c:dusts/bronze": ["modern_industrialization:bronze_dust"],
    "c:dusts/cadmium": ["modern_industrialization:cadmium_dust"],
    "c:dusts/chromium": ["modern_industrialization:chromium_dust"],
    "c:dusts/copper": ["modern_industrialization:copper_dust"],
    "c:dusts/cupronickel": ["modern_industrialization:cupronickel_dust"],
    "c:dusts/electrum": ["modern_industrialization:electrum_dust"],
    "c:dusts/gold": ["modern_industrialization:gold_dust"],
    "c:dusts/he_mox": ["modern_industrialization:he_mox_dust"],
    "c:dusts/he_uranium": ["modern_industrialization:he_uranium_dust"],
    "c:dusts/invar": ["modern_industrialization:invar_dust"],
    "c:dusts/iridium": ["modern_industrialization:iridium_dust"],
    "c:dusts/iron": ["modern_industrialization:iron_dust"],
    "c:dusts/kanthal": ["modern_industrialization:kanthal_dust"],
    "c:dusts/le_mox": ["modern_industrialization:le_mox_dust"],
    "c:dusts/le_uranium": ["modern_industrialization:le_uranium_dust"],
    "c:dusts/lead": ["modern_industrialization:lead_dust"],
    "c:dusts/nickel": ["modern_industrialization:nickel_dust"],
    "c:dusts/platinum": ["modern_industrialization:platinum_dust"],
    "c:dusts/plutonium": ["modern_industrialization:plutonium_dust"],
    "c:dusts/silicon": ["modern_industrialization:silicon_dust"],
    "c:dusts/silver": ["modern_industrialization:silver_dust"],
    "c:dusts/stainless_steel": ["modern_industrialization:stainless_steel_dust"],
    "c:dusts/steel": ["modern_industrialization:steel_dust"],
    "c:dusts/superconductor": ["modern_industrialization:superconductor_dust"],
    "c:dusts/tin": ["modern_industrialization:tin_dust"],
    "c:dusts/titanium": ["modern_industrialization:titanium_dust"],
    "c:dusts/tungsten": ["modern_industrialization:tungsten_dust"],
    "c:dusts/uranium": ["modern_industrialization:uranium_dust"],
    "c:dusts/uranium_235": ["modern_industrialization:uranium_235_dust"],
    "c:dusts/uranium_238": ["modern_industrialization:uranium_238_dust"],
    # Slice 40: the chemical reactor's tag inputs. c:dusts/sodium names this
    # port's sodium_dust (registered at the electrolyzer's salt row).
    "c:dusts/sodium": ["modern_industrialization:sodium_dust"],
    # c:mushrooms: the jar ships no such tag file; the 26.3 prepared game has
    # minecraft:tags/item/mushrooms.json = [brown_mushroom, red_mushroom,
    # shelf_mushroom], so the common tag is resolved to those vanilla members
    # (the mycelium row's catalyst).
    "c:mushrooms": [
        "minecraft:brown_mushroom",
        "minecraft:red_mushroom",
        "minecraft:shelf_mushroom",
    ],
    # Slice 61: the remaining blocked assembler files' convention tags. The
    # prepared 26.3 tree ships no c: namespace, so each is resolved by hand
    # from the same evidence the earlier slices used:
    # c:stripped_logs and c:stripped_woods are the stripped members of the
    # prepared minecraft:logs sub-tags (12 each: the ten overworld wood sets
    # plus crimson and warped), which is what the port already reads for
    # #minecraft:logs in leg AT;
    # c:glass_blocks is NeoForge's reading recorded by the actuallyadditions
    # port (glass, the 16 stained glass blocks and tinted glass; panes are
    # c:glass_panes), matching the 18 glass block items the prepared 26.3
    # game registers;
    # c:barrels/wooden is the vanilla barrel -- the only wooden barrel this
    # port registers (the jar's own barrels are metal and live in its
    # modern_industrialization:barrels tag, not this convention one).
    "c:stripped_logs": [
        "minecraft:stripped_oak_log",
        "minecraft:stripped_dark_oak_log",
        "minecraft:stripped_pale_oak_log",
        "minecraft:stripped_acacia_log",
        "minecraft:stripped_birch_log",
        "minecraft:stripped_jungle_log",
        "minecraft:stripped_spruce_log",
        "minecraft:stripped_mangrove_log",
        "minecraft:stripped_cherry_log",
        "minecraft:stripped_poplar_log",
        "minecraft:stripped_crimson_stem",
        "minecraft:stripped_warped_stem",
    ],
    "c:stripped_woods": [
        "minecraft:stripped_oak_wood",
        "minecraft:stripped_dark_oak_wood",
        "minecraft:stripped_pale_oak_wood",
        "minecraft:stripped_acacia_wood",
        "minecraft:stripped_birch_wood",
        "minecraft:stripped_jungle_wood",
        "minecraft:stripped_spruce_wood",
        "minecraft:stripped_mangrove_wood",
        "minecraft:stripped_cherry_wood",
        "minecraft:stripped_poplar_wood",
        "minecraft:stripped_crimson_hyphae",
        "minecraft:stripped_warped_hyphae",
    ],
    "c:glass_blocks": [
        "minecraft:glass",
        "minecraft:white_stained_glass",
        "minecraft:orange_stained_glass",
        "minecraft:magenta_stained_glass",
        "minecraft:light_blue_stained_glass",
        "minecraft:yellow_stained_glass",
        "minecraft:lime_stained_glass",
        "minecraft:pink_stained_glass",
        "minecraft:gray_stained_glass",
        "minecraft:light_gray_stained_glass",
        "minecraft:cyan_stained_glass",
        "minecraft:purple_stained_glass",
        "minecraft:blue_stained_glass",
        "minecraft:brown_stained_glass",
        "minecraft:green_stained_glass",
        "minecraft:red_stained_glass",
        "minecraft:black_stained_glass",
        "minecraft:tinted_glass",
    ],
    "c:barrels/wooden": ["minecraft:barrel"],
    # Slice 62: the last three tags the blocked assembler files read.
    # c:dusts/diamond is the jar's own tag file (one member, this port's
    # diamond_dust, carried byte-identically by gen_materials.py); the other
    # two are vanilla tags resolved by hand, as the slice-61 tags were:
    # c:glass_panes is the panes half of the c:glass_blocks reading above
    # (glass pane plus the 16 stained panes, in the same colour order);
    # minecraft:wooden_slabs is the prepared 26.3 tag's 13 members in its own
    # order (read from data/minecraft/tags/item/wooden_slabs.json).
    "c:dusts/diamond": ["modern_industrialization:diamond_dust"],
    "c:glass_panes": [
        "minecraft:glass_pane",
        "minecraft:white_stained_glass_pane",
        "minecraft:orange_stained_glass_pane",
        "minecraft:magenta_stained_glass_pane",
        "minecraft:light_blue_stained_glass_pane",
        "minecraft:yellow_stained_glass_pane",
        "minecraft:lime_stained_glass_pane",
        "minecraft:pink_stained_glass_pane",
        "minecraft:gray_stained_glass_pane",
        "minecraft:light_gray_stained_glass_pane",
        "minecraft:cyan_stained_glass_pane",
        "minecraft:purple_stained_glass_pane",
        "minecraft:blue_stained_glass_pane",
        "minecraft:brown_stained_glass_pane",
        "minecraft:green_stained_glass_pane",
        "minecraft:red_stained_glass_pane",
        "minecraft:black_stained_glass_pane",
    ],
    "minecraft:wooden_slabs": [
        "minecraft:oak_slab",
        "minecraft:spruce_slab",
        "minecraft:birch_slab",
        "minecraft:jungle_slab",
        "minecraft:acacia_slab",
        "minecraft:dark_oak_slab",
        "minecraft:pale_oak_slab",
        "minecraft:crimson_slab",
        "minecraft:warped_slab",
        "minecraft:mangrove_slab",
        "minecraft:bamboo_slab",
        "minecraft:cherry_slab",
        "minecraft:poplar_slab",
    ],
}


def rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path, tag, recipe_id in SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:macerator", path
            inputs = data["item_inputs"]
            inputs = inputs if isinstance(inputs, list) else [inputs]
            outputs = data["item_outputs"]
            outputs = outputs if isinstance(outputs, list) else [outputs]
            items = [item for entry in outputs for item in _output(entry)]
            yield path, tag, recipe_id, data, inputs, outputs, items


def _output(entry):
    return [(entry["item"], entry["amount"], entry.get("probability", 1))]


def rust(jar):
    lines = []
    for path, tag, recipe_id, data, inputs, outputs, _ in rows(jar):
        assert len(inputs) == 1, path
        entry = inputs[0]
        if "item" in entry:
            variants = [(entry["item"], entry["amount"])]
        else:
            variants = [(item, entry["amount"]) for item in TAG_ITEMS[entry["tag"]]]
        outs = ", ".join(
            "Output { item: \"%s\", amount: %d, permille: %d }"
            % (entry["item"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in outputs
        )
        for position, (item, amount) in enumerate(variants):
            lines.append(
                "    MachineRecipe {\n"
                "        // %s\n"
                "        id: \"%s\",\n"
                "        inputs: &[Input { item: \"%s\", amount: %d }],\n"
                "        outputs: &[%s],\n"
                "        eu: %d,\n"
                "        duration: %d,\n"
                "    },"
                % (
                    path + (" (tag %s)" % tag if tag else ""),
                    "modern_industrialization:"
                    + (recipe_id if position == 0 else recipe_id + "_from_" + item.split(":")[1]),
                    item,
                    amount,
                    outs,
                    data["eu"],
                    data["duration"],
                )
            )
    return "\n".join(lines)


def mixer_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path, recipe_id in MIXER_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:mixer", path
            assert "fluid_outputs" not in data, path
            inputs = data["item_inputs"]
            inputs = inputs if isinstance(inputs, list) else [inputs]
            outputs = data["item_outputs"]
            outputs = outputs if isinstance(outputs, list) else [outputs]
            yield path, recipe_id, data, inputs, outputs


def rust_mixer(jar):
    lines = []
    for path, recipe_id, data, inputs, outputs in mixer_rows(jar):
        assert all("item" in entry for entry in inputs), path
        ins = ", ".join(
            "Input { item: \"%s\", amount: %d }" % (entry["item"], entry["amount"])
            for entry in inputs
        )
        fluid = data.get("fluid_inputs")
        if fluid is None:
            fluid_rust = "None"
        else:
            fluid_rust = "Some(FluidInput { fluid: \"%s\", amount: %d })" % (
                fluid["fluid"],
                fluid["amount"],
            )
        outs = ", ".join(
            "Output { item: \"%s\", amount: %d, permille: %d }"
            % (entry["item"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in outputs
        )
        lines.append(
            "    MixerRecipe {\n"
            "        // %s\n"
            "        id: \"%s\",\n"
            "        inputs: &[%s],\n"
            "        fluid_input: %s,\n"
            "        outputs: &[%s],\n"
            "        eu: %d,\n"
            "        duration: %d,\n"
            "    },"
            % (
                path,
                "modern_industrialization:" + recipe_id,
                ins,
                fluid_rust,
                outs,
                data["eu"],
                data["duration"],
            )
        )
    return "\n".join(lines)


def compressor_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path, recipe_id in COMPRESSOR_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:compressor", path
            assert "fluid_inputs" not in data and "fluid_outputs" not in data, path
            assert "neoforge:conditions" not in data, path
            inputs = data["item_inputs"]
            inputs = inputs if isinstance(inputs, list) else [inputs]
            outputs = data["item_outputs"]
            outputs = outputs if isinstance(outputs, list) else [outputs]
            assert len(inputs) == 1 and len(outputs) == 1, path
            assert outputs[0].get("probability", 1) == 1, path
            yield path, recipe_id, data, inputs, outputs


def rust_compressor(jar):
    lines = []
    for path, recipe_id, data, inputs, outputs in compressor_rows(jar):
        entry = inputs[0]
        if "item" in entry:
            variants = [(entry["item"], entry["amount"])]
        else:
            variants = [(item, entry["amount"]) for item in TAG_ITEMS[entry["tag"]]]
        outs = ", ".join(
            "Output { item: \"%s\", amount: %d, permille: %d }"
            % (entry["item"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in outputs
        )
        for position, (item, amount) in enumerate(variants):
            lines.append(
                "    MachineRecipe {\n"
                "        // %s\n"
                "        id: \"%s\",\n"
                "        inputs: &[Input { item: \"%s\", amount: %d }],\n"
                "        outputs: &[%s],\n"
                "        eu: %d,\n"
                "        duration: %d,\n"
                "    },"
                % (
                    path,
                    "modern_industrialization:"
                    + (recipe_id if position == 0 else recipe_id + "_from_" + item.split(":")[1]),
                    item,
                    amount,
                    outs,
                    data["eu"],
                    data["duration"],
                )
            )
    return "\n".join(lines)


def _normalised(text):
    return "".join(ch for ch in text if not ch.isspace() and ch != ",")


def check_compressor(jar):
    """Compare the generated compressor rows with runtime.rs's table.

    rustfmt rewraps the rows the generator prints, so the comparison is
    whitespace/comma-normalised (the slice-27 mixer precedent); every id,
    item, amount, eu and duration must still match exactly.
    """
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const COMPRESSOR_RECIPES")
    rows_start = runtime.index("    MachineRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_compressor(jar)
    if _normalised(shipped) != _normalised(generated):
        print("COMPRESSOR_RECIPES in runtime.rs differs from the jar selection", file=__import__("sys").stderr)
        return 1
    count = sum(1 for _ in compressor_rows(jar))
    print(f"COMPRESSOR_RECIPES matches ({count} jar compressor files selected)", file=__import__("sys").stderr)
    return 0


def wiremill_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path, recipe_id in WIREMILL_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:wiremill", path
            assert "fluid_inputs" not in data and "fluid_outputs" not in data, path
            assert "neoforge:conditions" not in data, path
            inputs = data["item_inputs"]
            inputs = inputs if isinstance(inputs, list) else [inputs]
            outputs = data["item_outputs"]
            outputs = outputs if isinstance(outputs, list) else [outputs]
            assert len(inputs) == 1 and len(outputs) == 1, path
            assert outputs[0].get("probability", 1) == 1, path
            yield path, recipe_id, data, inputs, outputs


def rust_wiremill(jar):
    lines = []
    for path, recipe_id, data, inputs, outputs in wiremill_rows(jar):
        entry = inputs[0]
        if "item" in entry:
            variants = [(entry["item"], entry["amount"])]
        else:
            variants = [(item, entry["amount"]) for item in TAG_ITEMS[entry["tag"]]]
        outs = ", ".join(
            "Output { item: \"%s\", amount: %d, permille: %d }"
            % (entry["item"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in outputs
        )
        for position, (item, amount) in enumerate(variants):
            lines.append(
                "    MachineRecipe {\n"
                "        // %s\n"
                "        id: \"%s\",\n"
                "        inputs: &[Input { item: \"%s\", amount: %d }],\n"
                "        outputs: &[%s],\n"
                "        eu: %d,\n"
                "        duration: %d,\n"
                "    },"
                % (
                    path,
                    "modern_industrialization:"
                    + (recipe_id if position == 0 else recipe_id + "_from_" + item.split(":")[1]),
                    item,
                    amount,
                    outs,
                    data["eu"],
                    data["duration"],
                )
            )
    return "\n".join(lines)


def check_wiremill(jar):
    """Compare the generated wiremill rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const WIREMILL_RECIPES")
    rows_start = runtime.index("    MachineRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_wiremill(jar)
    if _normalised(shipped) != _normalised(generated):
        print("WIREMILL_RECIPES in runtime.rs differs from the jar selection", file=__import__("sys").stderr)
        return 1
    count = sum(1 for _ in wiremill_rows(jar))
    print(f"WIREMILL_RECIPES matches ({count} jar wiremill files selected)", file=__import__("sys").stderr)
    return 0

def cutting_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path in CUTTING_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:cutting_machine", path
            assert "neoforge:conditions" not in data, path
            inputs = data["item_inputs"]
            inputs = inputs if isinstance(inputs, list) else [inputs]
            outputs = data["item_outputs"]
            outputs = outputs if isinstance(outputs, list) else [outputs]
            fluids = data["fluid_inputs"]
            fluids = fluids if isinstance(fluids, list) else [fluids]
            assert len(inputs) == 1 and len(outputs) == 1, path
            assert len(fluids) == 1 and fluids[0]["fluid"] == "modern_industrialization:lubricant", path
            assert "fluid_outputs" not in data, path
            assert outputs[0].get("probability", 1) == 1, path
            yield path, data, inputs, outputs, fluids


def rust_cutting(jar):
    lines = []
    for path, data, inputs, outputs, fluids in cutting_rows(jar):
        entry = inputs[0]
        if "item" in entry:
            variants = [(entry["item"], entry["amount"])]
        else:
            variants = [(item, entry["amount"]) for item in TAG_ITEMS[entry["tag"]]]
        outs = ", ".join(
            "Output { item: \"%s\", amount: %d, permille: %d }"
            % (entry["item"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in outputs
        )
        for item, amount in variants:
            recipe_id = "modern_industrialization:%s_to_%s" % (
                item.split(":")[1],
                outputs[0]["item"].split(":")[1],
            )
            lines.append(
                "    CuttingRecipe {\n"
                "        // %s\n"
                "        base: MachineRecipe {\n"
                "            id: \"%s\",\n"
                "            eu: %d,\n"
                "            duration: %d,\n"
                "            inputs: &[Input { item: \"%s\", amount: %d }],\n"
                "            outputs: &[%s],\n"
                "        },\n"
                "        fluid_mb: %d,\n"
                "    },"
                % (
                    path,
                    recipe_id,
                    data["eu"],
                    data["duration"],
                    item,
                    amount,
                    outs,
                    fluids[0]["amount"],
                )
            )
    return "\n".join(lines)


def check_cutting(jar):
    """Compare the generated cutting rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const CUTTING_RECIPES")
    rows_start = runtime.index("    CuttingRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_cutting(jar)
    if _normalised(shipped) != _normalised(generated):
        print("CUTTING_RECIPES in runtime.rs differs from the jar selection", file=__import__("sys").stderr)
        return 1
    files = sum(1 for _ in cutting_rows(jar))
    print(f"CUTTING_RECIPES matches ({files} jar cutting-machine files selected)", file=__import__("sys").stderr)
    return 0

def packer_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path in PACKER_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:packer", path
            assert "neoforge:conditions" not in data, path
            assert "fluid_inputs" not in data and "fluid_outputs" not in data, path
            inputs = data["item_inputs"]
            inputs = inputs if isinstance(inputs, list) else [inputs]
            outputs = data["item_outputs"]
            outputs = outputs if isinstance(outputs, list) else [outputs]
            assert len(outputs) == 1, path
            assert outputs[0].get("probability", 1) == 1, path
            yield path, data, inputs, outputs


def rust_packer(jar):
    import itertools

    lines = []
    seen_ids = {}
    for path, data, inputs, outputs in packer_rows(jar):
        per_input = []
        for entry in inputs:
            permille = round(entry.get("probability", 1) * 10_000)
            assert permille in (0, 10_000), path
            if "item" in entry:
                variants = [(entry["item"], entry["amount"], permille)]
            else:
                variants = [(item, entry["amount"], permille) for item in TAG_ITEMS[entry["tag"]]]
            per_input.append(variants)
        out = outputs[0]
        outs = "Output { item: \"%s\", amount: %d, permille: %d }" % (
            out["item"],
            out["amount"],
            round(out.get("probability", 1) * 10_000),
        )
        base_id = "modern_industrialization:%s_packer_row" % out["item"].split(":")[1]
        for combo in itertools.product(*per_input):
            recipe_id = base_id
            if recipe_id in seen_ids:
                seen_ids[recipe_id] += 1
                recipe_id = "%s_%d" % (base_id, seen_ids[recipe_id])
            else:
                seen_ids[recipe_id] = 1
            ins = ", ".join(
                "PackerInput { item: \"%s\", amount: %d, permille: %d }" % (item, amount, permille)
                for item, amount, permille in combo
            )
            lines.append(
                "    PackerRecipe {\n"
                "        // %s\n"
                "        id: \"%s\",\n"
                "        inputs: &[%s],\n"
                "        output: %s,\n"
                "        eu: %d,\n"
                "        duration: %d,\n"
                "    },"
                % (path, recipe_id, ins, outs, data["eu"], data["duration"])
            )
    return "\n".join(lines)


def check_packer(jar):
    """Compare the generated packer rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const PACKER_RECIPES")
    rows_start = runtime.index("    PackerRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_packer(jar)
    if _normalised(shipped) != _normalised(generated):
        print("PACKER_RECIPES in runtime.rs differs from the jar selection", file=__import__("sys").stderr)
        return 1
    files = sum(1 for _ in packer_rows(jar))
    print(f"PACKER_RECIPES matches ({files} jar packer files selected)", file=__import__("sys").stderr)
    return 0


def unpacker_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path in UNPACKER_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:unpacker", path
            assert "neoforge:conditions" not in data, path
            assert "fluid_inputs" not in data and "fluid_outputs" not in data, path
            inputs = data["item_inputs"]
            inputs = inputs if isinstance(inputs, list) else [inputs]
            outputs = data["item_outputs"]
            outputs = outputs if isinstance(outputs, list) else [outputs]
            assert len(inputs) == 1, path
            assert 1 <= len(outputs) <= 2, path
            for entry in inputs + outputs:
                assert entry.get("probability", 1) == 1, path
            yield path, data, inputs, outputs


def rust_unpacker(jar):
    import itertools

    lines = []
    seen_ids = {}
    for path, data, inputs, outputs in unpacker_rows(jar):
        per_input = []
        for entry in inputs:
            if "item" in entry:
                variants = [(entry["item"], entry["amount"])]
            else:
                variants = [(item, entry["amount"]) for item in TAG_ITEMS[entry["tag"]]]
            per_input.append(variants)
        outs = ", ".join(
            "Output { item: \"%s\", amount: %d, permille: %d }"
            % (entry["item"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in outputs
        )
        for combo in itertools.product(*per_input):
            (in_item, in_amount), = combo
            base_id = "modern_industrialization:%s_to_%s" % (
                in_item.split(":")[1],
                "_and_".join(entry["item"].split(":")[1] for entry in outputs),
            )
            recipe_id = base_id
            if recipe_id in seen_ids:
                seen_ids[recipe_id] += 1
                recipe_id = "%s_%d" % (base_id, seen_ids[recipe_id])
            else:
                seen_ids[recipe_id] = 1
            ins = "Input { item: \"%s\", amount: %d }" % (in_item, in_amount)
            lines.append(
                "    MachineRecipe {\n"
                "        // %s\n"
                "        id: \"%s\",\n"
                "        inputs: &[%s],\n"
                "        outputs: &[%s],\n"
                "        eu: %d,\n"
                "        duration: %d,\n"
                "    },"
                % (path, recipe_id, ins, outs, data["eu"], data["duration"])
            )
    return "\n".join(lines)


def check_unpacker(jar):
    """Compare the generated unpacker rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const UNPACKER_RECIPES")
    rows_start = runtime.index("    MachineRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_unpacker(jar)
    if _normalised(shipped) != _normalised(generated):
        print("UNPACKER_RECIPES in runtime.rs differs from the jar selection", file=__import__("sys").stderr)
        return 1
    files = sum(1 for _ in unpacker_rows(jar))
    print(f"UNPACKER_RECIPES matches ({files} jar unpacker files selected)", file=__import__("sys").stderr)
    return 0


def polarizer_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path in POLARIZER_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:polarizer", path
            assert "neoforge:conditions" not in data, path
            assert "fluid_inputs" not in data and "fluid_outputs" not in data, path
            inputs = data["item_inputs"]
            inputs = inputs if isinstance(inputs, list) else [inputs]
            outputs = data["item_outputs"]
            outputs = outputs if isinstance(outputs, list) else [outputs]
            assert 1 <= len(inputs) <= 2, path
            assert len(outputs) == 1, path
            for entry in inputs + outputs:
                assert entry.get("probability", 1) == 1, path
            yield path, data, inputs, outputs


def rust_polarizer(jar):
    import itertools

    lines = []
    seen_ids = {}
    for path, data, inputs, outputs in polarizer_rows(jar):
        per_input = []
        for entry in inputs:
            if "item" in entry:
                variants = [(entry["item"], entry["amount"])]
            else:
                variants = [(item, entry["amount"]) for item in TAG_ITEMS[entry["tag"]]]
            per_input.append(variants)
        outs = ", ".join(
            "Output { item: \"%s\", amount: %d, permille: %d }"
            % (entry["item"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in outputs
        )
        for combo in itertools.product(*per_input):
            base_id = "modern_industrialization:%s_to_%s" % (
                "_and_".join(item.split(":")[1] for item, _amount in combo),
                "_and_".join(entry["item"].split(":")[1] for entry in outputs),
            )
            recipe_id = base_id
            if recipe_id in seen_ids:
                seen_ids[recipe_id] += 1
                recipe_id = "%s_%d" % (base_id, seen_ids[recipe_id])
            else:
                seen_ids[recipe_id] = 1
            ins = ", ".join(
                "Input { item: \"%s\", amount: %d }" % (item, amount)
                for item, amount in combo
            )
            lines.append(
                "    MachineRecipe {\n"
                "        // %s\n"
                "        id: \"%s\",\n"
                "        inputs: &[%s],\n"
                "        outputs: &[%s],\n"
                "        eu: %d,\n"
                "        duration: %d,\n"
                "    },"
                % (path, recipe_id, ins, outs, data["eu"], data["duration"])
            )
    return "\n".join(lines)


def check_polarizer(jar):
    """Compare the generated polarizer rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const POLARIZER_RECIPES")
    rows_start = runtime.index("    MachineRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_polarizer(jar)
    if _normalised(shipped) != _normalised(generated):
        print("POLARIZER_RECIPES in runtime.rs differs from the jar selection", file=__import__("sys").stderr)
        return 1
    files = sum(1 for _ in polarizer_rows(jar))
    print(f"POLARIZER_RECIPES matches ({files} jar polarizer files selected)", file=__import__("sys").stderr)
    return 0


# Slice 37: the electrolyzer. The jar's 12 electrolyzer-type files; the two
# blocked ones are recorded, not carried:
#   compat/ae2/electrolyzer/ae2_certus_quartz_crystal_to_ae2_charged_certus_quartz_crystal.json
#       -- blocked(ae2:certus_quartz_crystal, ae2:charged_certus_quartz_crystal)
#   materials/electrolyzer/uu_matter.json
#       -- blocked(modern_industrialization:singularity); it is also eu 40,
#          above the LV tier's max EU of 32, so it can never start here.
ELECTROLYZER_SELECTED = [
    "materials/electrolyzer/bauxite.json",
    "materials/electrolyzer/beryllium_dust.json",
    "materials/electrolyzer/chromium_tiny_dust.json",
    "materials/electrolyzer/heavy_water.json",
    "materials/electrolyzer/lapis.json",
    "materials/electrolyzer/manganese_tiny_dust.json",
    "materials/electrolyzer/platinum_tiny_dust.json",
    "materials/electrolyzer/salt_electrolysis.json",
    "materials/electrolyzer/sulfuric_acid.json",
    "materials/electrolyzer/water.json",
]


def electrolyzer_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path in ELECTROLYZER_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:electrolyzer", path
            assert "neoforge:conditions" not in data, path
            entries = {}
            for key in ("item_inputs", "fluid_inputs", "item_outputs", "fluid_outputs"):
                value = data.get(key, [])
                value = value if isinstance(value, list) else [value]
                entries[key] = value
            assert len(entries["fluid_inputs"]) <= 1, path
            yield path, data, entries


def rust_electrolyzer(jar):
    import itertools

    lines = []
    seen_ids = {}
    for path, data, entries in electrolyzer_rows(jar):
        per_input = []
        for entry in entries["item_inputs"]:
            if "item" in entry:
                variants = [(entry["item"], entry["amount"])]
            else:
                variants = [(item, entry["amount"]) for item in TAG_ITEMS[entry["tag"]]]
            per_input.append(variants)
        fluid_input = "None"
        if entries["fluid_inputs"]:
            fluid = entries["fluid_inputs"][0]
            fluid_input = 'Some(FluidInput { fluid: "%s", amount: %d })' % (
                fluid["fluid"],
                fluid["amount"],
            )
        outs = ", ".join(
            'Output { item: "%s", amount: %d, permille: %d }'
            % (entry["item"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in entries["item_outputs"]
        )
        fouts = ", ".join(
            'FluidOutput { fluid: "%s", amount: %d, permille: %d }'
            % (entry["fluid"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in entries["fluid_outputs"]
        )
        stem = Path(path).stem
        base = stem if stem.endswith("_electrolysis") else stem + "_electrolysis"
        for combo in itertools.product(*per_input):
            recipe_id = "modern_industrialization:" + base
            if recipe_id in seen_ids:
                seen_ids[recipe_id] += 1
                recipe_id = "%s_%d" % (recipe_id, seen_ids[recipe_id])
            else:
                seen_ids[recipe_id] = 1
            ins = ", ".join(
                'Input { item: "%s", amount: %d }' % (item, amount)
                for item, amount in combo
            )
            lines.append(
                "    ElectrolyzerRecipe {\n"
                "        // %s\n"
                '        id: "%s",\n'
                "        inputs: &[%s],\n"
                "        fluid_input: %s,\n"
                "        outputs: &[%s],\n"
                "        fluid_outputs: &[%s],\n"
                "        eu: %d,\n"
                "        duration: %d,\n"
                "    },"
                % (
                    path,
                    recipe_id,
                    ins,
                    fluid_input,
                    outs,
                    fouts,
                    data["eu"],
                    data["duration"],
                )
            )
    return "\n".join(lines)


def check_electrolyzer(jar):
    """Compare the generated electrolyzer rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const ELECTROLYZER_RECIPES")
    rows_start = runtime.index("    ElectrolyzerRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_electrolyzer(jar)
    if _normalised(shipped) != _normalised(generated):
        print("ELECTROLYZER_RECIPES in runtime.rs differs from the jar selection", file=__import__("sys").stderr)
        return 1
    files = sum(1 for _ in electrolyzer_rows(jar))
    print(f"ELECTROLYZER_RECIPES matches ({files} jar electrolyzer files selected)", file=__import__("sys").stderr)
    return 0


# Slice 38: the centrifuge. The jar's 21 centrifuge-type files; the ones not
# carried are recorded, not selected:
#   materials/centrifuge/nuclear_recycling/{he_mox,he_uranium,le_mox,le_uranium,uranium}_fuel_rod.json
#       -- blocked(modern_industrialization:<rod>_fuel_rod_depleted): the
#          depleted rods are items of the unported reactor
#   materials/centrifuge/uranium.json
#       -- eu 64 is above the LV ceiling 32, so it can never start at the only
#          centrifuge tier (electric LV)
CENTRIFUGE_SELECTED = [
    "materials/centrifuge/carbon.json",
    "materials/centrifuge/chromium_crushed_dust.json",
    "materials/centrifuge/deuterium.json",
    "materials/centrifuge/flint.json",
    "materials/centrifuge/heavy_water.json",
    "materials/centrifuge/helium_3.json",
    "materials/centrifuge/lignite_coal.json",
    "materials/centrifuge/liquid_air.json",
    "materials/centrifuge/manganese_crushed_dust.json",
    "materials/centrifuge/mozanite_dust.json",
    "materials/centrifuge/mozanite_tiny_dust.json",
    "materials/centrifuge/purified_platinum_sulfuric_solution.json",
    "materials/centrifuge/ruby_dust.json",
    "materials/centrifuge/wax.json",
    "vanilla_recipes/centrifuge/lava.json",
]


def centrifuge_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path in CENTRIFUGE_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:centrifuge", path
            assert "neoforge:conditions" not in data, path
            entries = {}
            for key in ("item_inputs", "fluid_inputs", "item_outputs", "fluid_outputs"):
                value = data.get(key, [])
                value = value if isinstance(value, list) else [value]
                entries[key] = value
            assert len(entries["item_inputs"]) <= 1, path
            assert len(entries["fluid_inputs"]) <= 1, path
            assert len(entries["item_outputs"]) <= 4, path
            assert len(entries["fluid_outputs"]) <= 4, path
            yield path, data, entries


def rust_centrifuge(jar):
    lines = []
    for path, data, entries in centrifuge_rows(jar):
        ins = []
        for entry in entries["item_inputs"]:
            if "item" in entry:
                variants = [(entry["item"], entry["amount"])]
            else:
                variants = [(item, entry["amount"]) for item in TAG_ITEMS[entry["tag"]]]
            ins.extend(
                'Input { item: "%s", amount: %d }' % (item, amount) for item, amount in variants
            )
        fluid_input = "None"
        if entries["fluid_inputs"]:
            fluid = entries["fluid_inputs"][0]
            fluid_input = 'Some(FluidInput { fluid: "%s", amount: %d })' % (
                fluid["fluid"],
                fluid["amount"],
            )
        outs = ", ".join(
            'Output { item: "%s", amount: %d, permille: %d }'
            % (entry["item"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in entries["item_outputs"]
        )
        fouts = ", ".join(
            'FluidOutput { fluid: "%s", amount: %d, permille: %d }'
            % (entry["fluid"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in entries["fluid_outputs"]
        )
        stem = Path(path).stem
        lines.append(
            "    CentrifugeRecipe {\n"
            "        // %s\n"
            '        id: "modern_industrialization:%s_centrifuge",\n'
            "        inputs: &[%s],\n"
            "        fluid_input: %s,\n"
            "        outputs: &[%s],\n"
            "        fluid_outputs: &[%s],\n"
            "        eu: %d,\n"
            "        duration: %d,\n"
            "    },"
            % (path, stem, ", ".join(ins), fluid_input, outs, fouts, data["eu"], data["duration"])
        )
    return "\n".join(lines)


def check_centrifuge(jar):
    """Compare the generated centrifuge rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const CENTRIFUGE_RECIPES")
    rows_start = runtime.index("    CentrifugeRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_centrifuge(jar)
    if _normalised(shipped) != _normalised(generated):
        print("CENTRIFUGE_RECIPES in runtime.rs differs from the jar selection", file=__import__("sys").stderr)
        return 1
    files = sum(1 for _ in centrifuge_rows(jar))
    print(f"CENTRIFUGE_RECIPES matches ({files} jar centrifuge files selected)", file=__import__("sys").stderr)
    return 0


# Slice 39: the distillery. The jar's 24 distillery-type files, all carried:
# every row is one MI fluid input (1,000 mB) to one certain MI fluid output,
# no row names an item, and no eu is above the LV ceiling 32.
DISTILLERY_SELECTED = [
    "oil/distillation/ethanol_from_sugar.json",
    "petrochem/distillation/crude_oil_0.json",
    "petrochem/distillation/crude_oil_1.json",
    "petrochem/distillation/crude_oil_2.json",
    "petrochem/distillation/shale_oil_0.json",
    "petrochem/distillation/shale_oil_1.json",
    "petrochem/distillation/shale_oil_2.json",
    "petrochem/distillation/steam_cracked_heavy_fuel_0.json",
    "petrochem/distillation/steam_cracked_heavy_fuel_1.json",
    "petrochem/distillation/steam_cracked_heavy_fuel_2.json",
    "petrochem/distillation/steam_cracked_heavy_fuel_3.json",
    "petrochem/distillation/steam_cracked_light_fuel_0.json",
    "petrochem/distillation/steam_cracked_light_fuel_1.json",
    "petrochem/distillation/steam_cracked_light_fuel_2.json",
    "petrochem/distillation/steam_cracked_light_fuel_3.json",
    "petrochem/distillation/steam_cracked_light_fuel_4.json",
    "petrochem/distillation/steam_cracked_naphtha_0.json",
    "petrochem/distillation/steam_cracked_naphtha_1.json",
    "petrochem/distillation/steam_cracked_naphtha_2.json",
    "petrochem/distillation/steam_cracked_naphtha_3.json",
    "petrochem/distillation/steam_cracked_naphtha_4.json",
    "petrochem/distillation/steam_cracked_naphtha_5.json",
    "petrochem/distillation/steam_cracked_naphtha_6.json",
    "petrochem/distillation/steam_cracked_naphtha_7.json",
]


def distillery_rows(jar):
    with zipfile.ZipFile(jar) as archive:
        for path in DISTILLERY_SELECTED:
            data = json.loads(archive.read(RECIPES + path))
            assert data["type"] == "modern_industrialization:distillery", path
            assert "neoforge:conditions" not in data, path
            assert "item_inputs" not in data and "item_outputs" not in data, path
            inputs = data.get("fluid_inputs", [])
            outputs = data.get("fluid_outputs", [])
            assert len(inputs) == 1 and len(outputs) == 1, path
            yield path, data, inputs[0], outputs[0]


def rust_distillery(jar):
    lines = []
    for path, data, fluid_in, fluid_out in distillery_rows(jar):
        stem = Path(path).stem
        lines.append(
            "    DistilleryRecipe {\n"
            "        // %s\n"
            '        id: "modern_industrialization:%s_distillery",\n'
            '        fluid_input: FluidInput { fluid: "%s", amount: %d },\n'
            '        fluid_output: FluidOutput { fluid: "%s", amount: %d, permille: %d },\n'
            "        eu: %d,\n"
            "        duration: %d,\n"
            "    },"
            % (
                path,
                stem,
                fluid_in["fluid"],
                fluid_in["amount"],
                fluid_out["fluid"],
                fluid_out["amount"],
                round(fluid_out.get("probability", 1) * 10_000),
                data["eu"],
                data["duration"],
            )
        )
    return "\n".join(lines)


def check_distillery(jar):
    """Compare the generated distillery rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const DISTILLERY_RECIPES")
    rows_start = runtime.index("    DistilleryRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_distillery(jar)
    if _normalised(shipped) != _normalised(generated):
        print("DISTILLERY_RECIPES in runtime.rs differs from the jar selection", file=__import__("sys").stderr)
        return 1
    files = sum(1 for _ in distillery_rows(jar))
    print(f"DISTILLERY_RECIPES matches ({files} jar distillery files selected)", file=__import__("sys").stderr)
    return 0


# Slice 40: the chemical reactor. The jar's 146 chemical_reactor-type files.
# The per-file gate carries a file when every item input/output (tag-expanded
# through TAG_ITEMS to this port's registered members) exists here or is
# vanilla and it has no neoforge:conditions; the only files it leaves out are
# the create compat pair, recorded here with their reason.
CHEMICAL_REACTOR_BLOCKED = {
    "compat/create/chemical_reactor/polished_rose_quartz.json":
        "blocked(create:polished_rose_quartz, create:rose_quartz)",
    "compat/create/chemical_reactor/rose_quartz.json":
        "blocked(create:rose_quartz)",
}


def registered_items():
    """The item ids this port declares (horizon/item plus every block's item)."""
    items = set()
    for folder in ("item", "block"):
        for path in (ROOT / "data/modern_industrialization/horizon" / folder).glob("*.json"):
            items.add("modern_industrialization:" + path.stem)
    return items


def _entry_items(entry):
    """The item ids one recipe entry resolves to, or None when its tag is unknown."""
    if "item" in entry:
        return [entry["item"]]
    members = TAG_ITEMS.get(entry["tag"])
    return None if members is None else list(members)


def _entry_problem(entry, registered):
    items = _entry_items(entry)
    if items is None:
        # A tag the port's TAG_ITEMS does not know cannot be expanded to
        # concrete items at run time: it is a problem, not a carry.
        return entry.get("tag", "unknown tag")
    for item in items:
        if not item.startswith("minecraft:") and item not in registered:
            return item
    return None


def _entries(data, key):
    value = data.get(key, [])
    return value if isinstance(value, list) else [value]


def chemical_reactor_rows(jar):
    """Every carried chemical_reactor-type file, with its resolved entries."""
    registered = registered_items()
    with zipfile.ZipFile(jar) as archive:
        paths = sorted(
            name[len(RECIPES):]
            for name in archive.namelist()
            if name.startswith(RECIPES) and name.endswith(".json")
            and json.loads(archive.read(name)).get("type") == "modern_industrialization:chemical_reactor"
        )
        for path in paths:
            data = json.loads(archive.read(RECIPES + path))
            entries = {key: _entries(data, key)
                       for key in ("item_inputs", "item_outputs", "fluid_inputs", "fluid_outputs")}
            assert len(entries["item_inputs"]) <= 3, path
            assert len(entries["item_outputs"]) <= 3, path
            assert len(entries["fluid_inputs"]) <= 3, path
            assert len(entries["fluid_outputs"]) <= 3, path
            problems = [p for key in ("item_inputs", "item_outputs")
                        for entry in entries[key]
                        if (p := _entry_problem(entry, registered)) is not None]
            if data.get("neoforge:conditions") or data.get("conditions"):
                problems.append("conditions")
            if path in CHEMICAL_REACTOR_BLOCKED:
                assert problems, f"{path} is recorded blocked but resolves cleanly"
                continue
            assert not problems, f"{path} is not carried: {problems}"
            yield path, data, entries


def _item_out(entry):
    return 'Output { item: "%s", amount: %d, permille: %d }' % (
        entry["item"], entry.get("amount", 1), round(entry.get("probability", 1) * 10_000))


def rust_chemical_reactor(jar):
    import itertools

    lines = []
    seen_ids = {}
    for path, data, entries in chemical_reactor_rows(jar):
        per_input = []
        for entry in entries["item_inputs"]:
            permille = round(entry.get("probability", 1) * 10_000)
            per_input.append(
                [(item, entry.get("amount", 1), permille) for item in _entry_items(entry)])
        fins = ", ".join(
            'FluidInput { fluid: "%s", amount: %d }' % (entry["fluid"], entry["amount"])
            for entry in entries["fluid_inputs"])
        outs = ", ".join(_item_out(entry) for entry in entries["item_outputs"])
        fouts = ", ".join(
            'FluidOutput { fluid: "%s", amount: %d, permille: %d }'
            % (entry["fluid"], entry["amount"], round(entry.get("probability", 1) * 10_000))
            for entry in entries["fluid_outputs"])
        base = "modern_industrialization:" + Path(path).stem + "_chemical_reactor"
        for combo in itertools.product(*per_input) if per_input else [()]:
            recipe_id = base
            if recipe_id in seen_ids:
                seen_ids[recipe_id] += 1
                recipe_id = "%s_%d" % (base, seen_ids[recipe_id])
            else:
                seen_ids[base] = 1
            ins = ", ".join(
                'ReactorInput { item: "%s", amount: %d, permille: %d }' % variant
                for variant in combo)
            lines.append(
                "    ChemicalReactorRecipe {\n"
                "        // %s\n"
                '        id: "%s",\n'
                "        inputs: &[%s],\n"
                "        fluid_inputs: &[%s],\n"
                "        outputs: &[%s],\n"
                "        fluid_outputs: &[%s],\n"
                "        eu: %d,\n"
                "        duration: %d,\n"
                "    },"
                % (path, recipe_id, ins, fins, outs, fouts,
                   data["eu"], data["duration"]))
    return "\n".join(lines)


def check_chemical_reactor(jar):
    """Compare the generated chemical reactor rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const CHEMICAL_REACTOR_RECIPES")
    rows_start = runtime.index("    ChemicalReactorRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_chemical_reactor(jar)
    if _normalised(shipped) != _normalised(generated):
        print("CHEMICAL_REACTOR_RECIPES in runtime.rs differs from the jar selection",
              file=__import__("sys").stderr)
        return 1
    files = sum(1 for _ in chemical_reactor_rows(jar))
    rows = rust_chemical_reactor(jar).count("    ChemicalReactorRecipe {")
    print(f"CHEMICAL_REACTOR_RECIPES matches ({files} jar chemical reactor files, {rows} rows)",
          file=__import__("sys").stderr)
    return 0


# Slice 41: the assembler. The jar's 331 assembler-type files. Upstream
# (SingleBlockCraftingMachines, tag 2.5.12): registerMachineTiers("Assembler",
# "assembler", ASSEMBLER, 9, 3, 2, 0, ..., TIER_ELECTRIC, 16) -- nine item
# inputs, three item outputs, two fluid inputs, no fluid outputs of 16 buckets,
# electric LV only.
#
# The per-file gate carries a file when every item input/output (tag-expanded
# through TAG_ITEMS to this port's registered members) exists here or is
# vanilla, every fluid input resolves (a fluid tag through the jar's own c:
# tag file), and it has no neoforge:conditions. Everything else is blocked per
# symbol and counted -- the MI machine components (hulls, cables, circuits,
# motors, pumps) are this port's unported machine-part items, not a handful.
# Slice 42 registered the basic machine hull and the tin/electrum/aluminum
# cables (gen_machine_components.py): 37 files carry (49 rows), the two basic
# energy hatches and the six cable rows among them, and 294 stay blocked.
# Slice 43 registered the next batch of the mod's own machine components (the
# turbo/advanced machine hulls and steel machine casing blocks, the analog and
# electronic circuits, the motor and the 17 fluid pipes): 64 files carry
# (92 rows) and 267 stay blocked.
# Slice 44 registered the highly advanced machine hull and the bronze machine
# casing (blocks), the advanced pump, large motor, large pump, processing unit
# and robot arm items and the annealed copper cable: 75 files carry (119 rows)
# and 256 stay blocked. Re-derived one family at a time: the hull and the
# advanced pump moved no file; the annealed copper cable 64->68 files
# (92->96 rows); the large motor 68->69 (96->97); the bronze machine casing
# 69->73 (97->117, the bronze macerator rows over the fluid-pipe tag);
# the large pump 73->75 (117->119); the processing unit and the robot arm
# moved no file (their rows need more components).
# Slice 45 registered the quantum machine hull (a block), the advanced motor,
# digital circuit, pump, quantum circuit and blastproof alloy curved plate
# (items), the superconductor cable and the 17 items of the item pipes tag:
# 84 files carry (736 rows) and 247 stay blocked. Re-derived one family at a
# time: the advanced motor 75->77 files (119->137 rows); the digital circuit
# moved nothing; the item pipes 77->80 (137->716: the steel packer and
# unpacker rows expand over both pipe tags, 17 x 17 each); the pump 80->82
# (716->734); the quantum machine hull moved nothing; the superconductor
# cable 82->84 (734->736); the quantum circuit and the blastproof alloy
# curved plate moved nothing (their rows need more components).
# Slice 46 registered fire clay bricks and the steel tank (blocks) and the
# conveyor, diode, large advanced pump, resistor and analog circuit board
# (items): 89 files carry (741 rows) and 242 stay blocked. Re-derived one
# family at a time: the conveyor 84->87 files (736->739 rows); the diode
# moved nothing; the fire clay bricks 87->89 (739->741); the large advanced
# pump, the resistor, the steel tank and the analog circuit board moved
# nothing (their rows need more components).
# Slice 47 registered the bronze and aluminum tanks (blocks) and the
# electronic circuit board, electrum fine wire, large advanced motor,
# transistor and cadmium battery (items): 97 files carry (749 rows) and 234
# stay blocked. Re-derived one family at a time: the bronze tank 89->91 files
# (741->743 rows, the two bronze fluid hatches); the electronic circuit board
# moved nothing; the electrum fine wire moved nothing; the large advanced
# motor 91->93 (743->745); the transistor 93->96 (745->748); the aluminum tank
# moved nothing; the cadmium battery 96->97 (748->749).
# Slice 48 registered seven items -- the digital circuit board, inductor,
# invar rotary blade, op amp, piston, plutonium battery and processing unit
# board: 105 files carry (757 rows) and 226 stay blocked. Re-derived one
# family at a time: the digital circuit board moved nothing; the inductor
# 97->98 files (749->750 rows); the invar rotary blade moved nothing; the op
# amp 98->99 (750->751); the piston 99->103 (751->755, the piston, robot arm,
# electric compressor and electric macerator rows); the plutonium battery
# 103->104 (755->756); the processing unit board 104->105 (756->757).
# Slice 49 registered the titanium tank and superconductor coil (blocks) and
# the redstone battery, silicon battery, small heat exchanger, and gate and
# arithmetic logic unit (items): 113 files carry (765 rows) and 218 stay
# blocked. Re-derived one family at a time: the redstone battery 105->108
# files (757->760, the LV battery, electronic circuit board and LV machine
# hull rows); the silicon battery 108->110 (760->762); the small heat
# exchanger 110->111 (762->763); the superconductor coil 111->112
# (763->764); the titanium tank moved nothing; the and gate 112->113
# (764->765); the arithmetic logic unit moved nothing.
# Slice 50 registered the clean stainless steel and plasma handling iridium
# machine casings and the stainless steel tank (blocks) and the capacitor,
# cooling cell, not gate, or gate, quantum circuit board, rubber sheet,
# singularity and sodium battery items plus the cupronickel and kanthal
# cables: 133 files carry (801 rows) and 198 stay blocked. Re-derived one
# family at a time: the capacitor 113->114 files (765->766, the LV circuit
# row); the clean stainless steel machine casing 114->115 (766->767); the
# cooling cell 115->117 (767->785, the cooling cell and superconductor cable
# rows); the cupronickel cable 117->120 (785->788, its two cable rows and the
# cupronickel coil row); the kanthal cable 120->123 (788->791, the same
# three); the not gate 123->124 (791->792); the or gate 124->127 (792->795,
# the digital circuit, arithmetic logic unit and or gate rows); the plasma
# handling iridium machine casing 127->128 (795->796); the quantum circuit
# board 128->129 (796->797); the rubber sheet 129->132 (797->800, the LV
# circuit board, conveyor and capacitor rows); the singularity moved
# nothing; the sodium battery 132->133 (800->801); the stainless steel tank
# moved nothing.
# Slice 52 registered the fusion chamber, frostproof, heatproof and nuclear
# machine casings, the solid titanium machine casing and the stainless steel
# and titanium machine casing pipes (blocks), the titanium barrel and the
# forge hammer (blocks), the nuclear alloy large plate, the air intake and the
# aluminum drill (items) and the advanced, turbo and highly advanced item and
# fluid input hatches (blocks): 172 files carry (872 rows) and 159 stay
# blocked. Re-derived one family at a time: the frostproof machine casing
# 156->157 files (824->825 rows); the heatproof machine casing 157->158; the
# solid titanium machine casing 158->159; the stainless steel casing pipe
# 159->160; the titanium casing pipe 160->161; the forge hammer 161->163
# (829->847: the bronze compressor row expands over the 17 fluid pipes and the
# steel forge hammer row); the nuclear alloy large plate 163->164; the highly
# advanced item and fluid input hatches 164->165->166; the advanced item and
# fluid input hatches 166->167->168; the turbo item and fluid input hatches
# 168->169->170; the air intake 170->171; the aluminum drill 171->172
# (855->872, its quarry rows over the 17 drill heads). The fusion chamber, the
# nuclear casing and the titanium barrel moved nothing (their rows need more
# components).
# Slice 53 registered the seven machine-loader machines (the bronze boiler, the
# large steam, advanced large steam and high pressure large steam boilers, the
# HV steam turbine, the HV diesel generator and the steam quarry): 179 files
# carry (911 rows) and 152 stay blocked. Re-derived one family at a time from
# the slice-52 base: the bronze boiler 172->173 files (872->873 rows); the
# large steam, advanced large steam and high pressure large steam boilers
# moved nothing alone (each row needs the previous boiler); the HV steam
# turbine 172->173 files but 873->889 rows (its fluid pipe inputs expand over
# the 17 pipes); the HV diesel generator 172->173 (873 rows); the steam quarry
# 172->173 files but 873->889 rows (its item pipe input expands over the 17
# pipes). Registered together they unblock exactly their seven own recipe
# files (39 rows).
# Slice 54 registered the steel boiler and the high pressure advanced large
# steam boiler (machine blocks), ten steel/output hatches, seven transformers,
# four storage units plus the portable storage unit item, the iron and quantum
# tanks, the large and configurable tanks, six barrels, the six drills, the
# nuclear alloy plate and the seventeen ME wires: 213 files carry (1,857 rows)
# and 118 stay blocked. Re-derived one family at a time from the slice-53
# base: the two boilers, the ten hatches, the seven transformers, the five
# storage units and the six drills unblocked one file each (their own row; the
# drills expand over the 17 item pipes x 17 fluid pipes: 289 rows for a drill
# naming both tags, 17 for one); quantum_barrel, quantum_tank, large_tank and
# configurable_tank unblocked one each; the other five barrels, iron_tank, the
# nuclear alloy plate and every ME wire moved nothing (their rows need more
# components).
# Slice 55 registered the remaining machine-loader machines -- the steel
# furnace, the bronze and electric water pumps, the electric quarry, the
# distillation tower, the heat exchanger, the vacuum freezer, the electric
# blast furnace, the fusion reactor, the large steam turbine, the large diesel
# generator, the plasma turbine, the pressurizer, the nuclear reactor, the oil
# drilling rig, the polarizer, the replicator, the configurable chest, the trash
# can, the LV and MV steam turbines and diesel generators, the LV to MV
# transformer and the LV storage unit -- 213 -> 238 files (1,857 -> 1,962 rows)
# and 118 -> 93 blocked. Re-derived one family at a time from the slice-54 base,
# every one unblocked exactly one file: steel_furnace 213->214 (1,857->1,858);
# bronze_water_pump 214->215 (1,858->1,875); electric_water_pump 215->216
# (1,875->1,892); electric_quarry 216->217 (1,892->1,893); distillation_tower
# 217->218; heat_exchanger 218->219; vacuum_freezer 219->220; electric_blast_
# furnace 220->221; fusion_reactor 221->222; large_steam_turbine 222->223;
# large_diesel_generator 223->224; plasma_turbine 224->225; pressurizer
# 225->226; nuclear_reactor 226->227; oil_drilling_rig 227->228 (1,903->1,920);
# polarizer 228->229; replicator 229->230; configurable_chest 230->231;
# trash_can 231->232; lv_steam_turbine 232->233 (1,924->1,941); mv_steam_turbine
# 233->234 (1,941->1,958); lv_diesel_generator 234->235; mv_diesel_generator
# 235->236; lv_mv_transformer 236->237; lv_storage_unit 237->238. The four
# +17 jumps are the fluid-pipe/item-pipe tag expansions of a pump's or
# turbine's row, as the slice-53 turbines did.
# Slice 56 resolved the sixteen c:dyes/<colour> convention tags in TAG_ITEMS
# (each is the vanilla <colour>_dye; the jar ships no c:dyes tag file): 238 ->
# 254 files (1,962 -> 1,978 rows) and 93 -> 77 blocked. Each of the sixteen
# dyes/<colour>/assembler/item_pipe_direct.json files is one carried row
# (six bronze curved plates + one dye + two steel gears -> sixteen coloured
# item pipes).
# Slice 58 registered the nuclear components -- the nuclear alloy machine
# casing pipe (a block), the nuclear item and fluid input hatches (blocks) and
# the five fuel rods (uranium, LE uranium, HE uranium, LE MOX, HE MOX: items)
# -- and the jar's c:plates/nuclear_alloy tag in TAG_ITEMS (one member, the
# already registered nuclear alloy plate; its tag file is carried): 254 -> 263
# files (1,978 -> 1,987 rows) and 77 -> 68 blocked. Re-derived one family at a
# time from the slice-57 base: the nuclear alloy machine casing pipe 254->255
# files (1,978->1,979; its pipe casing row); the nuclear item hatch and the
# nuclear fluid hatch moved nothing alone (their rows also need the plate
# tag); the five fuel rods one file each, 255->256->257->258->259->260
# (1,979->1,984, one row each); the c:plates/nuclear_alloy tag 260->263
# (1,984->1,987: the nuclear casing, nuclear item hatch and nuclear fluid
# hatch rows).
# Slice 59 registered the machine casing pipes (bronze, steel: blocks), the
# blastproof casing (a block) and the blastproof alloy plate (an item), and
# the jar's c:plates/blastproof_alloy tag in TAG_ITEMS (one member, that
# plate; its tag file is carried): 263 -> 266 files (1,987 -> 1,990 rows) and
# 68 -> 65 blocked. Re-derived one family at a time from the slice-58 base:
# the bronze casing pipe 263->264 files (1,987->1,988); the steel casing pipe
# is the same step from the base (263->264; the two rows are independent); the
# blastproof casing and the blastproof alloy plate moved nothing alone (the
# casing row also needs the plate tag); the four items together 263->265
# (1,987->1,989); the c:plates/blastproof_alloy tag 265->266 (1,989->1,990:
# the blastproof casing row).
# Slice 60 registered the iridium machine casing pipe and the steel block
# (blocks) and the copper and platinum fine wires, the blastproof alloy large
# plate and the ultradense metal ball (items): 266 -> 271 files (1,990 ->
# 1,995 rows) and 65 -> 60 blocked. Re-derived one family at a time from the
# slice-59 base: the iridium casing pipe 266->267 files (1,990->1,991; its
# casing pipe row); the steel block 266->267 (the steel anvil row); the copper
# fine wire 266->267 (the resistor row); the platinum fine wire 266->267 (the
# memory management unit row); the ultradense metal ball 266->267 (its own
# row); the blastproof alloy large plate moved nothing (its row needs more
# components).
# Slice 61 resolved the remaining convention tags in TAG_ITEMS: 271 -> 291
# files (1,995 -> 3,405 rows) and 60 -> 40 blocked. Re-derived one tag at a
# time from the slice-60 base: c:stripped_logs and c:stripped_woods moved no
# file (the six compat/create files that read them stay blocked by
# neoforge:conditions and create's own items; the symbols leave the census);
# c:glass_blocks (18 members) 271->285 files (1,995->3,399 rows; the six tank
# rows, the diode rows and the machine rows with one or two glass inputs, whose
# tag expansion is why the row count jumps); c:barrels/wooden (the vanilla
# barrel) 285->291 (3,399->3,405: the six material barrel rows).
# Slice 62 registered the last machine components the blocked assembler files
# name -- the overdrive and redstone control modules and the steel upgrade
# (items), the implosion compressor and large tank hatch (machine-loader
# blocks) and the explosive blocks industrial TNT and the nuke -- and resolved
# the last three tags in TAG_ITEMS (c:dusts/diamond from the jar's own tag file,
# c:glass_panes and minecraft:wooden_slabs from the vanilla member sets):
# 291 -> 300 files (3,405 -> 3,614 rows) and 40 -> 31 blocked. The row growth is
# the tag expansion, measured from the table diff: the barrel 169 (13 planks x
# 13 slabs), the qubit 17 (17 panes) and the steel upgrade 17 (17 fluid pipes);
# the other six files carry one row each. Every one of the 31 still-blocked
# files carries `neoforge:conditions` (create 10, ae2 3, MI's own
# ae_compat_loaded 18) AND names the conditioned mod's items, so no condition
# evaluation alone can carry one -- the reason line stays `conditions`. For the
# record: the pin's content loader does evaluate `neoforge:conditions` in data
# files (`horizon-client/src/game/modding/load_conditions.rs`), but this port's
# recipes are the Rust table, not data files, and the conditioned mods' items
# are absent anyway.
ASSEMBLER_TYPE = "modern_industrialization:assembler"


def _fluid_tags(jar):
    """The jar's c: fluid tags, each as its member list."""
    with zipfile.ZipFile(jar) as archive:
        return {
            "c:" + name[len("data/c/tags/fluid/"):-len(".json")]:
                json.loads(archive.read(name))["values"]
            for name in archive.namelist()
            if name.startswith("data/c/tags/fluid/") and name.endswith(".json")
        }


def _fluid_id(entry, fluid_tags):
    """The fluid id one fluid entry resolves to (a tag through its jar members)."""
    if "fluid" in entry:
        return entry["fluid"]
    members = fluid_tags.get(entry["tag"])
    if members is None:
        raise SystemExit(f"fluid tag {entry['tag']} has no jar tag file")
    if len(members) != 1:
        raise SystemExit(f"fluid tag {entry['tag']} has {len(members)} members, expected one")
    return members[0]


def assembler_files(jar):
    """Split the jar's assembler files: (carried, blocked).

    `carried` is [(path, data, entries)] for every file that resolves cleanly;
    `blocked` is {path: [problem, ...]} for every file the gate leaves out.
    """
    registered = registered_items()
    fluid_tags = _fluid_tags(jar)
    carried = []
    blocked = {}
    with zipfile.ZipFile(jar) as archive:
        paths = sorted(
            name[len(RECIPES):]
            for name in archive.namelist()
            if name.startswith(RECIPES) and name.endswith(".json")
            and json.loads(archive.read(name)).get("type") == ASSEMBLER_TYPE
        )
        for path in paths:
            data = json.loads(archive.read(RECIPES + path))
            entries = {key: _entries(data, key)
                       for key in ("item_inputs", "item_outputs", "fluid_inputs", "fluid_outputs")}
            assert len(entries["item_inputs"]) <= 9, path
            assert len(entries["item_outputs"]) <= 3, path
            assert len(entries["fluid_inputs"]) <= 2, path
            assert not entries["fluid_outputs"], path
            problems = [p for key in ("item_inputs", "item_outputs")
                        for entry in entries[key]
                        if (p := _entry_problem(entry, registered)) is not None]
            for entry in entries["fluid_inputs"]:
                if "tag" in entry:
                    try:
                        _fluid_id(entry, fluid_tags)
                    except SystemExit as error:
                        problems.append(str(error))
            if data.get("neoforge:conditions") or data.get("conditions"):
                problems.append("conditions")
            if problems:
                blocked[path] = sorted(set(problems))
            else:
                carried.append((path, data, entries))
    return carried, blocked


def rust_assembler(jar):
    import itertools

    fluid_tags = _fluid_tags(jar)
    carried, _ = assembler_files(jar)
    lines = []
    seen_ids = {}
    for path, data, entries in carried:
        per_input = []
        for entry in entries["item_inputs"]:
            permille = round(entry.get("probability", 1) * 10_000)
            per_input.append(
                [(item, entry.get("amount", 1), permille) for item in _entry_items(entry)])
        fins = ", ".join(
            'FluidInput { fluid: "%s", amount: %d }'
            % (_fluid_id(entry, fluid_tags), entry["amount"])
            for entry in entries["fluid_inputs"])
        outs = ", ".join(_item_out(entry) for entry in entries["item_outputs"])
        base = "modern_industrialization:" + path.removesuffix(".json").replace("/", "_")
        for combo in itertools.product(*per_input) if per_input else [()]:
            recipe_id = base
            if recipe_id in seen_ids:
                seen_ids[recipe_id] += 1
                recipe_id = "%s_%d" % (base, seen_ids[recipe_id])
            else:
                seen_ids[base] = 1
            ins = ", ".join(
                'AssemblerInput { item: "%s", amount: %d, permille: %d }' % variant
                for variant in combo)
            lines.append(
                "    AssemblerRecipe {\n"
                "        // %s\n"
                '        id: "%s",\n'
                "        inputs: &[%s],\n"
                "        fluid_inputs: &[%s],\n"
                "        outputs: &[%s],\n"
                "        eu: %d,\n"
                "        duration: %d,\n"
                "    },"
                % (path, recipe_id, ins, fins, outs, data["eu"], data["duration"]))
    return "\n".join(lines)


def assembler_summary(jar):
    """The census line: files, carried, rows, blocked, the top blocked symbols."""
    carried, blocked = assembler_files(jar)
    rows = rust_assembler(jar).count("    AssemblerRecipe {")
    symbols = {}
    for problems in blocked.values():
        for problem in problems:
            symbols[problem] = symbols.get(problem, 0) + 1
    top = ", ".join("%s %d" % pair for pair in
                    sorted(symbols.items(), key=lambda pair: (-pair[1], pair[0]))[:12])
    return ("# %d jar assembler files: %d carried -> %d rows, %d blocked "
            "(top: %s)" % (len(carried) + len(blocked), len(carried), rows, len(blocked), top))


def check_assembler(jar):
    """Compare the generated assembler rows with runtime.rs's table."""
    runtime = (ROOT / "src/runtime.rs").read_text()
    start = runtime.index("pub const ASSEMBLER_RECIPES")
    rows_start = runtime.index("    AssemblerRecipe {", start)
    rows_end = runtime.index("\n];", rows_start)
    shipped = runtime[rows_start:rows_end]
    generated = rust_assembler(jar)
    if _normalised(shipped) != _normalised(generated):
        print("ASSEMBLER_RECIPES in runtime.rs differs from the jar selection",
              file=__import__("sys").stderr)
        return 1
    print("ASSEMBLER_RECIPES matches (%s)" % assembler_summary(jar).removeprefix("# "),
          file=__import__("sys").stderr)
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", type=Path, default=DEFAULT_JAR)
    parser.add_argument("--mixer", action="store_true",
                        help="print the mixer's dye table instead of the macerator's")
    parser.add_argument("--compressor", action="store_true",
                        help="print the compressor table instead of the macerator's")
    parser.add_argument("--packer", action="store_true",
                        help="print the packer table instead of the macerator's")
    parser.add_argument("--unpacker", action="store_true",
                        help="print the unpacker table instead of the macerator's")
    parser.add_argument("--cutting", action="store_true",
                        help="print the cutting machine table instead of the macerator's")
    parser.add_argument("--wiremill", action="store_true",
                        help="print the wiremill table instead of the macerator's")
    parser.add_argument("--polarizer", action="store_true",
                        help="print the polarizer table instead of the macerator's")
    parser.add_argument("--electrolyzer", action="store_true",
                        help="print the electrolyzer table instead of the macerator's")
    parser.add_argument("--chemical_reactor", action="store_true",
                        help="print the chemical reactor table instead of the macerator's")
    parser.add_argument("--assembler", action="store_true",
                        help="print the assembler table instead of the macerator's")
    parser.add_argument("--centrifuge", action="store_true",
                        help="print the centrifuge table instead of the macerator's")
    parser.add_argument("--distillery", action="store_true",
                        help="print the distillery table instead of the macerator's")
    parser.add_argument("--check", action="store_true",
                        help="with --compressor/--wiremill/--cutting/--packer/--unpacker/--polarizer/--electrolyzer/--centrifuge: compare with runtime.rs instead of printing")
    args = parser.parse_args()
    if args.distillery:
        if args.check:
            raise SystemExit(check_distillery(args.jar))
        print(rust_distillery(args.jar))
        count = sum(1 for _ in distillery_rows(args.jar))
        print("# %d jar distillery recipes selected" % count, file=__import__("sys").stderr)
        return
    if args.centrifuge:
        if args.check:
            raise SystemExit(check_centrifuge(args.jar))
        print(rust_centrifuge(args.jar))
        count = sum(1 for _ in centrifuge_rows(args.jar))
        print("# %d jar centrifuge recipes selected" % count, file=__import__("sys").stderr)
        return
    if args.electrolyzer:
        if args.check:
            raise SystemExit(check_electrolyzer(args.jar))
        print(rust_electrolyzer(args.jar))
        count = sum(1 for _ in electrolyzer_rows(args.jar))
        print("# %d jar electrolyzer recipes selected" % count, file=__import__("sys").stderr)
        return
    if args.chemical_reactor:
        if args.check:
            raise SystemExit(check_chemical_reactor(args.jar))
        print(rust_chemical_reactor(args.jar))
        count = sum(1 for _ in chemical_reactor_rows(args.jar))
        print("# %d jar chemical reactor files selected" % count, file=__import__("sys").stderr)
        return
    if args.assembler:
        if args.check:
            raise SystemExit(check_assembler(args.jar))
        print(rust_assembler(args.jar))
        print(assembler_summary(args.jar), file=__import__("sys").stderr)
        return
    if args.polarizer:
        if args.check:
            raise SystemExit(check_polarizer(args.jar))
        print(rust_polarizer(args.jar))
        count = sum(1 for _ in polarizer_rows(args.jar))
        print("# %d jar polarizer recipes selected" % count, file=__import__("sys").stderr)
        return
    if args.unpacker:
        if args.check:
            raise SystemExit(check_unpacker(args.jar))
        print(rust_unpacker(args.jar))
        count = sum(1 for _ in unpacker_rows(args.jar))
        print("# %d jar unpacker recipes selected" % count, file=__import__("sys").stderr)
        return
    if args.packer:
        if args.check:
            raise SystemExit(check_packer(args.jar))
        print(rust_packer(args.jar))
        count = sum(1 for _ in packer_rows(args.jar))
        print("# %d jar packer recipes selected" % count, file=__import__("sys").stderr)
        return
    if args.cutting:
        if args.check:
            raise SystemExit(check_cutting(args.jar))
        print(rust_cutting(args.jar))
        count = sum(1 for _ in cutting_rows(args.jar))
        print("# %d jar cutting-machine recipes selected" % count, file=__import__("sys").stderr)
        return
    if args.wiremill:
        if args.check:
            raise SystemExit(check_wiremill(args.jar))
        print(rust_wiremill(args.jar))
        count = sum(1 for _ in wiremill_rows(args.jar))
        print("# %d jar wiremill recipes selected" % count, file=__import__("sys").stderr)
        return
    if args.compressor:
        if args.check:
            raise SystemExit(check_compressor(args.jar))
        print(rust_compressor(args.jar))
        count = sum(1 for _ in compressor_rows(args.jar))
        print("# %d jar compressor recipes selected" % count, file=__import__("sys").stderr)
        return
    if args.mixer:
        print(rust_mixer(args.jar))
        count = sum(1 for _ in mixer_rows(args.jar))
        print("# %d jar mixer recipes selected" % count, file=__import__("sys").stderr)
        return
    print(rust(args.jar))
    count = sum(1 for _ in rows(args.jar))
    print("# %d jar recipes selected" % count, file=__import__("sys").stderr)


if __name__ == "__main__":
    main()
