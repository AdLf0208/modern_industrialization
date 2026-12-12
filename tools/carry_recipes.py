#!/usr/bin/env python3
"""Print the Rust recipe table from the pack jar, so every number is the jar's.

The electric macerator's recipe type is `modern_industrialization:macerator`:
`eu` (EU/t), `duration` (ticks), `item_inputs` and `item_outputs` (with an
optional `probability`). This slice carries the recipes whose inputs and outputs
both exist in the pack without the mod's own materials (the `vanilla_recipes/`
set and the material recipes over vanilla items), so nothing is dropped when the
content loads. Tag inputs (`#c:ingots/iron`) are resolved to the vanilla items
the tag holds in this pack; the tag is recorded in the row's comment.

Usage: python3 tools/carry_recipes.py [--jar PATH] [--mixer | --compressor [--check]]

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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jar", type=Path, default=DEFAULT_JAR)
    parser.add_argument("--mixer", action="store_true",
                        help="print the mixer's dye table instead of the macerator's")
    parser.add_argument("--compressor", action="store_true",
                        help="print the compressor table instead of the macerator's")
    parser.add_argument("--check", action="store_true",
                        help="with --compressor: compare with runtime.rs instead of printing")
    args = parser.parse_args()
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
