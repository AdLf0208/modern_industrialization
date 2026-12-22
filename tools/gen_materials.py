#!/usr/bin/env python3
"""Generate the crushed-dust items', MI ore blocks' and slice-9 ingot items' content files (slices 6-9).

Slice 6's six crushed dusts -- `coal_crushed_dust`, `diamond_crushed_dust`,
`emerald_crushed_dust`, `lapis_crushed_dust`, `quartz_crushed_dust` and
`redstone_crushed_dust`. Slice 7 completes the jar's twelve crushed dusts:
the six crushed dusts and six dusts (`bauxite`, `chromium`, `lignite_coal`,
`manganese`, `monazite`, `salt`, each as `<mat>_crushed_dust` and
`<mat>_dust`) plus `sulfur_dust`, the 50% by-product of the jar's lignite
crushed-to-dust macerator row. Each needs the same four files a dust has --
item definition, item model, `horizon/item` declaration and its jar
texture -- plus its lang key and its creative-tab entry.

The jar registers no crushed item for iron, copper or gold (their chain is
ore -> raw metal -> dust), and no `modern_industrialization:iron_ingot`
(the jar's dust smelts to `minecraft:iron_ingot`); neither is invented here.
Nor does the jar register a macerator crushed-to-dust row for chromium or
manganese (their crushed dusts are centrifuge-made chemical-reactor inputs);
the items are registered, no row is invented for them.

    python3 tools/gen_materials.py            # write
    python3 tools/gen_materials.py --check    # exit 1 if anything differs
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

# (item id, lang label) -- labels are the jar's en_us names.
ITEMS = [
    ("coal_crushed_dust", "Coal Crushed Dust"),
    ("diamond_crushed_dust", "Diamond Crushed Dust"),
    ("emerald_crushed_dust", "Emerald Crushed Dust"),
    ("lapis_crushed_dust", "Lapis Lazuli Crushed Dust"),
    ("quartz_crushed_dust", "Quartz Crushed Dust"),
    ("redstone_crushed_dust", "Redstone Crushed Dust"),
    # Slice 7: the other six pairs, plus the lignite row's sulfur by-product.
    ("bauxite_crushed_dust", "Bauxite Crushed Dust"),
    ("bauxite_dust", "Bauxite Dust"),
    ("chromium_crushed_dust", "Chromium Crushed Dust"),
    ("chromium_dust", "Chromium Dust"),
    ("lignite_coal_crushed_dust", "Lignite Coal Crushed Dust"),
    ("lignite_coal_dust", "Lignite Coal Dust"),
    ("manganese_crushed_dust", "Manganese Crushed Dust"),
    ("manganese_dust", "Manganese Dust"),
    ("monazite_crushed_dust", "Monazite Crushed Dust"),
    ("monazite_dust", "Monazite Dust"),
    ("salt_crushed_dust", "Salt Crushed Dust"),
    ("salt_dust", "Salt Dust"),
    ("sulfur_dust", "Sulfur Dust"),
    # Slice 8: the lignite ore blocks drop the `lignite_coal` gem item itself
    # (jar loot_table/blocks/lignite_coal_ore.json), so the item is registered
    # with the ores that drop it.
    ("lignite_coal", "Lignite Coal"),
    # Slice 9: the material ingots/dusts/raw-metals of the jar's
    # ingot->dust and raw-metal->dust macerator rows (chromium_dust
    # already registered in slice 7; iron/copper/gold ingots are vanilla).
    ("aluminum_ingot", "Aluminum Ingot"),
    ("annealed_copper_ingot", "Annealed Copper Ingot"),
    ("antimony_ingot", "Antimony Ingot"),
    ("battery_alloy_ingot", "Battery Alloy Ingot"),
    ("beryllium_ingot", "Beryllium Ingot"),
    ("bronze_ingot", "Bronze Ingot"),
    ("cadmium_ingot", "Cadmium Ingot"),
    ("chromium_ingot", "Chromium Ingot"),
    ("cupronickel_ingot", "Cupronickel Ingot"),
    ("electrum_ingot", "Electrum Ingot"),
    ("he_mox_ingot", "HE Mox Ingot"),
    ("he_uranium_ingot", "HE Uranium Ingot"),
    ("invar_ingot", "Invar Ingot"),
    ("iridium_ingot", "Iridium Ingot"),
    ("kanthal_ingot", "Kanthal Ingot"),
    ("le_mox_ingot", "LE Mox Ingot"),
    ("le_uranium_ingot", "LE Uranium Ingot"),
    ("lead_ingot", "Lead Ingot"),
    ("nickel_ingot", "Nickel Ingot"),
    ("platinum_ingot", "Platinum Ingot"),
    ("plutonium_ingot", "Plutonium Ingot"),
    ("silicon_ingot", "Silicon Ingot"),
    ("silver_ingot", "Silver Ingot"),
    ("stainless_steel_ingot", "Stainless Steel Ingot"),
    ("steel_ingot", "Steel Ingot"),
    ("superconductor_ingot", "Superconductor Ingot"),
    ("tin_ingot", "Tin Ingot"),
    ("titanium_ingot", "Titanium Ingot"),
    ("tungsten_ingot", "Tungsten Ingot"),
    ("uranium_ingot", "Uranium Ingot"),
    ("uranium_235_ingot", "Uranium 235 Ingot"),
    ("uranium_238_ingot", "Uranium 238 Ingot"),
    ("aluminum_dust", "Aluminum Dust"),
    ("annealed_copper_dust", "Annealed Copper Dust"),
    ("antimony_dust", "Antimony Dust"),
    ("battery_alloy_dust", "Battery Alloy Dust"),
    ("beryllium_dust", "Beryllium Dust"),
    ("bronze_dust", "Bronze Dust"),
    ("cadmium_dust", "Cadmium Dust"),
    ("cupronickel_dust", "Cupronickel Dust"),
    ("electrum_dust", "Electrum Dust"),
    ("he_mox_dust", "HE Mox Dust"),
    ("he_uranium_dust", "HE Uranium Dust"),
    ("invar_dust", "Invar Dust"),
    ("iridium_dust", "Iridium Dust"),
    ("kanthal_dust", "Kanthal Dust"),
    ("le_mox_dust", "LE Mox Dust"),
    ("le_uranium_dust", "LE Uranium Dust"),
    ("lead_dust", "Lead Dust"),
    ("nickel_dust", "Nickel Dust"),
    ("platinum_dust", "Platinum Dust"),
    ("plutonium_dust", "Plutonium Dust"),
    ("silicon_dust", "Silicon Dust"),
    ("silver_dust", "Silver Dust"),
    ("stainless_steel_dust", "Stainless Steel Dust"),
    ("steel_dust", "Steel Dust"),
    ("superconductor_dust", "Superconductor Dust"),
    ("tin_dust", "Tin Dust"),
    ("titanium_dust", "Titanium Dust"),
    ("tungsten_dust", "Tungsten Dust"),
    ("uranium_dust", "Uranium Dust"),
    ("uranium_235_dust", "Uranium 235 Dust"),
    ("uranium_238_dust", "Uranium 238 Dust"),
    ("raw_antimony", "Raw Antimony"),
    ("raw_iridium", "Raw Iridium"),
    ("raw_lead", "Raw Lead"),
    ("raw_nickel", "Raw Nickel"),
    ("raw_silver", "Raw Silver"),
    ("raw_tin", "Raw Tin"),
    ("raw_tungsten", "Raw Tungsten"),
    ("raw_uranium", "Raw Uranium"),
    # Slice 10: the raw metals the jar's ore -> raw rows output for the two
    # materials whose raw item has no raw-metal -> dust row (platinum,
    # titanium have no raw-metal macerator row in the jar; none invented).
    ("raw_platinum", "Raw Platinum"),
    ("raw_titanium", "Raw Titanium"),
    # Slice 11: the jar's 25 <mat>_double_ingot items (item model, texture
    # and lang key each in the jar). The 26th double-ingot lang key,
    # packer_double_ingot_template, is a packer template item with no
    # macerator row, so it is not registered here.
    ("aluminum_double_ingot", "Aluminum Double Ingot"),
    ("annealed_copper_double_ingot", "Annealed Copper Double Ingot"),
    ("battery_alloy_double_ingot", "Battery Alloy Double Ingot"),
    ("beryllium_double_ingot", "Beryllium Double Ingot"),
    ("bronze_double_ingot", "Bronze Double Ingot"),
    ("cadmium_double_ingot", "Cadmium Double Ingot"),
    ("chromium_double_ingot", "Chromium Double Ingot"),
    ("copper_double_ingot", "Copper Double Ingot"),
    ("cupronickel_double_ingot", "Cupronickel Double Ingot"),
    ("electrum_double_ingot", "Electrum Double Ingot"),
    ("gold_double_ingot", "Gold Double Ingot"),
    ("invar_double_ingot", "Invar Double Ingot"),
    ("iron_double_ingot", "Iron Double Ingot"),
    ("kanthal_double_ingot", "Kanthal Double Ingot"),
    ("lead_double_ingot", "Lead Double Ingot"),
    ("nickel_double_ingot", "Nickel Double Ingot"),
    ("platinum_double_ingot", "Platinum Double Ingot"),
    ("silicon_double_ingot", "Silicon Double Ingot"),
    ("silver_double_ingot", "Silver Double Ingot"),
    ("stainless_steel_double_ingot", "Stainless Steel Double Ingot"),
    ("steel_double_ingot", "Steel Double Ingot"),
    ("superconductor_double_ingot", "Superconductor Double Ingot"),
    ("tin_double_ingot", "Tin Double Ingot"),
    ("titanium_double_ingot", "Titanium Double Ingot"),
    ("tungsten_double_ingot", "Tungsten Double Ingot"),
    # Slice 12: the jar's 29 plain <mat>_plate items that have a dust
    # (item model, texture and lang key each in the jar), plus carbon_dust,
    # the output of the carbon plate macerator row (registered here with
    # its plate, the slice-9 pattern; every other plate's dust already
    # exists in this port). blastproof_alloy_plate and
    # nuclear_alloy_plate are plain jar plates with a c:plates tag but no
    # dust item and no macerator plate row in the jar, so they are not
    # registered here. Curved/large/doped plate variants have no
    # macerator plate row either and are not registered here.
    ("carbon_dust", "Carbon Dust"),
    ("aluminum_plate", "Aluminum Plate"),
    ("annealed_copper_plate", "Annealed Copper Plate"),
    ("battery_alloy_plate", "Battery Alloy Plate"),
    ("beryllium_plate", "Beryllium Plate"),
    ("bronze_plate", "Bronze Plate"),
    ("cadmium_plate", "Cadmium Plate"),
    ("carbon_plate", "Carbon Plate"),
    ("chromium_plate", "Chromium Plate"),
    ("copper_plate", "Copper Plate"),
    ("cupronickel_plate", "Cupronickel Plate"),
    ("diamond_plate", "Diamond Plate"),
    ("electrum_plate", "Electrum Plate"),
    ("emerald_plate", "Emerald Plate"),
    ("gold_plate", "Gold Plate"),
    ("invar_plate", "Invar Plate"),
    ("iridium_plate", "Iridium Plate"),
    ("iron_plate", "Iron Plate"),
    ("kanthal_plate", "Kanthal Plate"),
    ("lead_plate", "Lead Plate"),
    ("nickel_plate", "Nickel Plate"),
    ("platinum_plate", "Platinum Plate"),
    ("silicon_plate", "Silicon Plate"),
    ("silver_plate", "Silver Plate"),
    ("stainless_steel_plate", "Stainless Steel Plate"),
    ("steel_plate", "Steel Plate"),
    ("superconductor_plate", "Superconductor Plate"),
    ("tin_plate", "Tin Plate"),
    ("titanium_plate", "Titanium Plate"),
    ("tungsten_plate", "Tungsten Plate"),
    # Slice 13: the jar's 10 plain <mat>_gear items (item model, texture
    # and lang key each in the jar; data/c/tags/item/gears/<mat>.json
    # naming the gear alone). Every gear's dust output already exists
    # in this port.
    ("aluminum_gear", "Aluminum Gear"),
    ("bronze_gear", "Bronze Gear"),
    ("copper_gear", "Copper Gear"),
    ("gold_gear", "Gold Gear"),
    ("invar_gear", "Invar Gear"),
    ("iron_gear", "Iron Gear"),
    ("stainless_steel_gear", "Stainless Steel Gear"),
    ("steel_gear", "Steel Gear"),
    ("tin_gear", "Tin Gear"),
    ("titanium_gear", "Titanium Gear"),
    # Slice 14: the jar's 10 plain <mat>_bolt items and the 10
    # <mat>_tiny_dust items their macerator rows output (item model,
    # texture and lang key each in the jar). Only these ten tiny dusts
    # are registered here -- the ones a carried row outputs; the jar's
    # 44 other tiny dusts wait for the rows that produce them. The jar
    # ships no c:bolts tag; c:tiny_dusts/<mat> tags are added below.
    ("aluminum_bolt", "Aluminum Bolt"),
    ("bronze_bolt", "Bronze Bolt"),
    ("copper_bolt", "Copper Bolt"),
    ("gold_bolt", "Gold Bolt"),
    ("invar_bolt", "Invar Bolt"),
    ("iron_bolt", "Iron Bolt"),
    ("stainless_steel_bolt", "Stainless Steel Bolt"),
    ("steel_bolt", "Steel Bolt"),
    ("tin_bolt", "Tin Bolt"),
    ("titanium_bolt", "Titanium Bolt"),
    ("aluminum_tiny_dust", "Aluminum Tiny Dust"),
    ("bronze_tiny_dust", "Bronze Tiny Dust"),
    ("copper_tiny_dust", "Copper Tiny Dust"),
    ("gold_tiny_dust", "Gold Tiny Dust"),
    ("invar_tiny_dust", "Invar Tiny Dust"),
    ("iron_tiny_dust", "Iron Tiny Dust"),
    ("stainless_steel_tiny_dust", "Stainless Steel Tiny Dust"),
    ("steel_tiny_dust", "Steel Tiny Dust"),
    ("tin_tiny_dust", "Tin Tiny Dust"),
    ("titanium_tiny_dust", "Titanium Tiny Dust"),
    # Slice 15: the jar's 16 plain <mat>_rod items and the 6 additional
    # <mat>_tiny_dust items their macerator rows output (cadmium,
    # he_mox, he_uranium, le_mox, le_uranium, uranium; the other ten
    # tiny dusts exist from slice 14). Item model, texture and lang key
    # each in the jar. The jar's *_fuel_rod / cadmium_control_rod items
    # are not macerator inputs and stay out.
    ("aluminum_rod", "Aluminum Rod"),
    ("bronze_rod", "Bronze Rod"),
    ("cadmium_rod", "Cadmium Rod"),
    ("copper_rod", "Copper Rod"),
    ("gold_rod", "Gold Rod"),
    ("he_mox_rod", "HE Mox Rod"),
    ("he_uranium_rod", "HE Uranium Rod"),
    ("invar_rod", "Invar Rod"),
    ("iron_rod", "Iron Rod"),
    ("le_mox_rod", "LE Mox Rod"),
    ("le_uranium_rod", "LE Uranium Rod"),
    ("stainless_steel_rod", "Stainless Steel Rod"),
    ("steel_rod", "Steel Rod"),
    ("tin_rod", "Tin Rod"),
    ("titanium_rod", "Titanium Rod"),
    ("uranium_rod", "Uranium Rod"),
    ("cadmium_tiny_dust", "Cadmium Tiny Dust"),
    ("he_mox_tiny_dust", "HE Mox Tiny Dust"),
    ("he_uranium_tiny_dust", "HE Uranium Tiny Dust"),
    ("le_mox_tiny_dust", "LE Mox Tiny Dust"),
    ("le_uranium_tiny_dust", "LE Uranium Tiny Dust"),
    ("uranium_tiny_dust", "Uranium Tiny Dust"),
    # Slice 17: the jar's 10 plain <mat>_wire items and the 7 additional
    # <mat>_tiny_dust items their macerator rows output (annealed_copper,
    # cupronickel, electrum, kanthal, platinum, silver, superconductor;
    # the aluminum, copper and tin tiny dusts exist from slices 14-15).
    # Item model, texture and lang key each in the jar. The jar's
    # *_me_wire / *_fine_wire items (and plain me_wire) have no
    # macerator wire row and stay out.
    ("aluminum_wire", "Aluminum Wire"),
    ("annealed_copper_wire", "Annealed Copper Wire"),
    ("copper_wire", "Copper Wire"),
    ("cupronickel_wire", "Cupronickel Wire"),
    ("electrum_wire", "Electrum Wire"),
    ("kanthal_wire", "Kanthal Wire"),
    ("platinum_wire", "Platinum Wire"),
    ("silver_wire", "Silver Wire"),
    ("superconductor_wire", "Superconductor Wire"),
    ("tin_wire", "Tin Wire"),
    ("annealed_copper_tiny_dust", "Annealed Copper Tiny Dust"),
    ("cupronickel_tiny_dust", "Cupronickel Tiny Dust"),
    ("electrum_tiny_dust", "Electrum Tiny Dust"),
    ("kanthal_tiny_dust", "Kanthal Tiny Dust"),
    ("platinum_tiny_dust", "Platinum Tiny Dust"),
    ("silver_tiny_dust", "Silver Tiny Dust"),
    ("superconductor_tiny_dust", "Superconductor Tiny Dust"),
    # Slice 18: the jar's 10 plain <mat>_ring items (item model, texture
    # and lang key each in the jar). Every ring row's tiny-dust output
    # was already registered from slice 14's bolt set, so no new tiny
    # dust lands here. The jar ships no c:rings tag.
    ("aluminum_ring", "Aluminum Ring"),
    ("bronze_ring", "Bronze Ring"),
    ("copper_ring", "Copper Ring"),
    ("gold_ring", "Gold Ring"),
    ("invar_ring", "Invar Ring"),
    ("iron_ring", "Iron Ring"),
    ("stainless_steel_ring", "Stainless Steel Ring"),
    ("steel_ring", "Steel Ring"),
    ("tin_ring", "Tin Ring"),
    ("titanium_ring", "Titanium Ring"),
    # Slice 19: the jar's 32 MI <mat>_nugget items (item model, texture
    # and lang key each in the jar; data/c/tags/item/nuggets/<mat>.json
    # naming each alone) and the 12 additional <mat>_tiny_dust items
    # their macerator rows output (antimony, battery_alloy, beryllium,
    # chromium, iridium, lead, nickel, plutonium, silicon, tungsten,
    # uranium_235, uranium_238; the other 22 nugget outputs exist).
    # Iron and gold have NO MI nugget item in the jar (no model,
    # texture, lang key or nuggets tag), so no iron_nugget/gold_nugget
    # is registered here; their nugget rows take the vanilla nuggets.
    ("aluminum_nugget", "Aluminum Nugget"),
    ("annealed_copper_nugget", "Annealed Copper Nugget"),
    ("antimony_nugget", "Antimony Nugget"),
    ("battery_alloy_nugget", "Battery Alloy Nugget"),
    ("beryllium_nugget", "Beryllium Nugget"),
    ("bronze_nugget", "Bronze Nugget"),
    ("chromium_nugget", "Chromium Nugget"),
    ("copper_nugget", "Copper Nugget"),
    ("cupronickel_nugget", "Cupronickel Nugget"),
    ("electrum_nugget", "Electrum Nugget"),
    ("he_mox_nugget", "HE Mox Nugget"),
    ("he_uranium_nugget", "HE Uranium Nugget"),
    ("invar_nugget", "Invar Nugget"),
    ("iridium_nugget", "Iridium Nugget"),
    ("kanthal_nugget", "Kanthal Nugget"),
    ("le_mox_nugget", "LE Mox Nugget"),
    ("le_uranium_nugget", "LE Uranium Nugget"),
    ("lead_nugget", "Lead Nugget"),
    ("nickel_nugget", "Nickel Nugget"),
    ("platinum_nugget", "Platinum Nugget"),
    ("plutonium_nugget", "Plutonium Nugget"),
    ("silicon_nugget", "Silicon Nugget"),
    ("silver_nugget", "Silver Nugget"),
    ("stainless_steel_nugget", "Stainless Steel Nugget"),
    ("steel_nugget", "Steel Nugget"),
    ("superconductor_nugget", "Superconductor Nugget"),
    ("tin_nugget", "Tin Nugget"),
    ("titanium_nugget", "Titanium Nugget"),
    ("tungsten_nugget", "Tungsten Nugget"),
    ("uranium_nugget", "Uranium Nugget"),
    ("uranium_235_nugget", "Uranium 235 Nugget"),
    ("uranium_238_nugget", "Uranium 238 Nugget"),
    ("antimony_tiny_dust", "Antimony Tiny Dust"),
    ("battery_alloy_tiny_dust", "Battery Alloy Tiny Dust"),
    ("beryllium_tiny_dust", "Beryllium Tiny Dust"),
    ("chromium_tiny_dust", "Chromium Tiny Dust"),
    ("iridium_tiny_dust", "Iridium Tiny Dust"),
    ("lead_tiny_dust", "Lead Tiny Dust"),
    ("nickel_tiny_dust", "Nickel Tiny Dust"),
    ("plutonium_tiny_dust", "Plutonium Tiny Dust"),
    ("silicon_tiny_dust", "Silicon Tiny Dust"),
    ("tungsten_tiny_dust", "Tungsten Tiny Dust"),
    ("uranium_235_tiny_dust", "Uranium 235 Tiny Dust"),
    ("uranium_238_tiny_dust", "Uranium 238 Tiny Dust"),
    # Slice 20: the jar's 10 plain <mat>_curved_plate items that have a
    # macerator row (item model, texture and lang key each in the jar).
    # Every row's <mat>_dust output was already registered in slice 9,
    # so no new dust lands here. The jar's 11th curved-plate item,
    # blastproof_alloy_curved_plate, has no macerator row and no
    # blastproof_alloy_dust, so it is not registered here (the
    # slice-11/12 pattern for row-less items). The jar ships no
    # c:curved_plates tag.
    ("aluminum_curved_plate", "Aluminum Curved Plate"),
    ("battery_alloy_curved_plate", "Battery Alloy Curved Plate"),
    ("bronze_curved_plate", "Bronze Curved Plate"),
    ("copper_curved_plate", "Copper Curved Plate"),
    ("gold_curved_plate", "Gold Curved Plate"),
    ("iridium_curved_plate", "Iridium Curved Plate"),
    ("stainless_steel_curved_plate", "Stainless Steel Curved Plate"),
    ("steel_curved_plate", "Steel Curved Plate"),
    ("tin_curved_plate", "Tin Curved Plate"),
    ("titanium_curved_plate", "Titanium Curved Plate"),
    # Slice 21: the jar's 9 plain <mat>_large_plate items that have a
    # macerator row (item model, texture and lang key each in the jar).
    # Every row's <mat>_dust output was already registered (carbon_dust
    # slice 12, the rest slices 6/9), so no new dust lands here. The jar's
    # other two large-plate items, blastproof_alloy_large_plate and
    # nuclear_alloy_large_plate, have no macerator row, so they are not
    # registered here (the slice-11/12/20 pattern for row-less items).
    # The jar ships no c:large_plates tag.
    ("aluminum_large_plate", "Aluminum Large Plate"),
    ("carbon_large_plate", "Carbon Large Plate"),
    ("diamond_large_plate", "Diamond Large Plate"),
    ("invar_large_plate", "Invar Large Plate"),
    ("iron_large_plate", "Iron Large Plate"),
    ("stainless_steel_large_plate", "Stainless Steel Large Plate"),
    ("steel_large_plate", "Steel Large Plate"),
    ("titanium_large_plate", "Titanium Large Plate"),
    ("tungsten_large_plate", "Tungsten Large Plate"),
    # Slice 22: the jar's 7 plain <mat>_drill_head items (item model,
    # texture and lang key each in the jar). Every row's
    # <mat>_tiny_dust output was already registered from slice 14's
    # bolt set, so no new tiny dust lands here. The jar ships no
    # c:drill_heads tag.
    ("aluminum_drill_head", "Aluminum Drill Head"),
    ("bronze_drill_head", "Bronze Drill Head"),
    ("copper_drill_head", "Copper Drill Head"),
    ("gold_drill_head", "Gold Drill Head"),
    ("stainless_steel_drill_head", "Stainless Steel Drill Head"),
    ("steel_drill_head", "Steel Drill Head"),
    ("titanium_drill_head", "Titanium Drill Head"),
    # Slice 23: the jar's 6 plain <mat>_blade items (item model,
    # texture and lang key each in the jar). Every row's
    # <mat>_tiny_dust output was already registered from slice 14's
    # bolt set, so no new tiny dust lands here. The jar ships no
    # c:blades tag. invar_rotary_blade has no blade macerator row, so
    # it is not registered here.
    ("aluminum_blade", "Aluminum Blade"),
    ("bronze_blade", "Bronze Blade"),
    ("copper_blade", "Copper Blade"),
    ("stainless_steel_blade", "Stainless Steel Blade"),
    ("tin_blade", "Tin Blade"),
    ("titanium_blade", "Titanium Blade"),
    # Slice 24: the jar's 6 plain <mat>_rotor items (item model,
    # texture and lang key each in the jar). Every row's <mat>_dust
    # output was already registered from slice 9, so no new dust
    # lands here. The jar ships no c:rotors tag.
    ("aluminum_rotor", "Aluminum Rotor"),
    ("bronze_rotor", "Bronze Rotor"),
    ("copper_rotor", "Copper Rotor"),
    ("stainless_steel_rotor", "Stainless Steel Rotor"),
    ("tin_rotor", "Tin Rotor"),
    ("titanium_rotor", "Titanium Rotor"),
    # Slice 26: the jar's wood_pulp item (item model, texture and
    # lang key each in the jar), the output of the
    # materials/macerator/wood_pulp.json row (#minecraft:logs -> 12).
    # It is the only new item this slice registers; coke, coke_dust,
    # lignite_coal, lignite_coal_dust, brick_dust and lapis_dust
    # already exist here.
    ("wood_pulp", "Wood Pulp"),
    # Slice 35: the polarizer's items -- the three magnetic outputs and
    # neodymium_dust, the stainless row's second input. Each has its
    # item model, texture and lang key in the jar.
    ("cupronickel_wire_magnetic", "Magnetic Cupronickel Wire"),
    ("steel_rod_magnetic", "Magnetic Steel Rod"),
    ("stainless_steel_rod_magnetic", "Magnetic Stainless Steel Rod"),
    ("neodymium_dust", "Neodymium Dust"),
    # Slice 37: the electrolyzer's items -- the salt and lapis rows' sodium
    # output and the manganese solution row's tiny dust. Each has its item
    # model, texture and lang key in the jar.
    ("sodium_dust", "Sodium Dust"),
    ("manganese_tiny_dust", "Manganese Tiny Dust"),
    # Slice 38: the centrifuge's items -- its ruby, monazite and wax rows'
    # inputs and outputs. Each has its item model, texture and lang key in
    # the jar.
    ("ruby_dust", "Ruby Dust"),
    ("neodymium_tiny_dust", "Neodymium Tiny Dust"),
    ("yttrium_dust", "Yttrium Dust"),
    ("yttrium_tiny_dust", "Yttrium Tiny Dust"),
    ("monazite_tiny_dust", "Monazite Tiny Dust"),
    ("wax", "Wax"),
    # Slice 40: the chemical reactor's items -- the silicon wafer chain's
    # wafer, its two doped plates and the random access memory they make.
    # Each has its item model, texture and lang key in the jar.
    ("silicon_wafer", "Silicon Wafer"),
    ("silicon_n_doped_plate", "N-Doped Silicon Plate"),
    ("silicon_p_doped_plate", "P-Doped Silicon Plate"),
    ("random_access_memory", "Random Access Memory"),
]

# Slice 8: the MI ore blocks the `c:ores/<mat>` tags name (jar
# data/c/tags/{block,item}/ores/<mat>.json). (block id, lang label, material,
# deepslate variant, drop item). Stone copies use hardness 3.0 and deepslate
# copies 4.5: upstream OrePart copies the host block (stone 1.5 / deepslate
# 3.0 destroy time) plus 1.5, requires the correct tool, explosion resistance
# 6.0. Quartz has no deepslate variant in the jar (tag holds one block) and
# drops vanilla quartz. No chromium or manganese ore exists in the jar.
ORE_BLOCKS = [
    ("bauxite_ore", "Bauxite Ore", "bauxite", False, "modern_industrialization:bauxite_dust"),
    ("deepslate_bauxite_ore", "Deepslate Bauxite Ore", "bauxite", True, "modern_industrialization:bauxite_dust"),
    ("lignite_coal_ore", "Lignite Coal Ore", "lignite_coal", False, "modern_industrialization:lignite_coal"),
    ("deepslate_lignite_coal_ore", "Deepslate Lignite Coal Ore", "lignite_coal", True, "modern_industrialization:lignite_coal"),
    ("monazite_ore", "Monazite Ore", "monazite", False, "modern_industrialization:monazite_dust"),
    ("deepslate_monazite_ore", "Deepslate Monazite Ore", "monazite", True, "modern_industrialization:monazite_dust"),
    ("salt_ore", "Salt Ore", "salt", False, "modern_industrialization:salt_dust"),
    ("deepslate_salt_ore", "Deepslate Salt Ore", "salt", True, "modern_industrialization:salt_dust"),
    ("quartz_ore", "Quartz Ore", "quartz", False, "minecraft:quartz"),
    # Slice 10: the MI ore blocks for the nine ore -> raw materials (jar
    # data/c/tags/{block,item}/ores/<mat>.json). Antimony, lead, nickel,
    # tin, tungsten and uranium have stone + deepslate variants; iridium,
    # platinum and titanium are stone only in the jar (no deepslate variant
    # anywhere). Each drops its raw metal (jar loot_table/blocks/<ore>.json,
    # silk touch -> block, else raw_<mat> with fortune ore_drops).
    ("antimony_ore", "Antimony Ore", "antimony", False, "modern_industrialization:raw_antimony"),
    ("deepslate_antimony_ore", "Deepslate Antimony Ore", "antimony", True, "modern_industrialization:raw_antimony"),
    ("iridium_ore", "Iridium Ore", "iridium", False, "modern_industrialization:raw_iridium"),
    ("lead_ore", "Lead Ore", "lead", False, "modern_industrialization:raw_lead"),
    ("deepslate_lead_ore", "Deepslate Lead Ore", "lead", True, "modern_industrialization:raw_lead"),
    ("nickel_ore", "Nickel Ore", "nickel", False, "modern_industrialization:raw_nickel"),
    ("deepslate_nickel_ore", "Deepslate Nickel Ore", "nickel", True, "modern_industrialization:raw_nickel"),
    ("tin_ore", "Tin Ore", "tin", False, "modern_industrialization:raw_tin"),
    ("deepslate_tin_ore", "Deepslate Tin Ore", "tin", True, "modern_industrialization:raw_tin"),
    ("tungsten_ore", "Tungsten Ore", "tungsten", False, "modern_industrialization:raw_tungsten"),
    ("deepslate_tungsten_ore", "Deepslate Tungsten Ore", "tungsten", True, "modern_industrialization:raw_tungsten"),
    ("uranium_ore", "Uranium Ore", "uranium", False, "modern_industrialization:raw_uranium"),
    ("deepslate_uranium_ore", "Deepslate Uranium Ore", "uranium", True, "modern_industrialization:raw_uranium"),
    ("platinum_ore", "Platinum Ore", "platinum", False, "modern_industrialization:raw_platinum"),
    ("titanium_ore", "Titanium Ore", "titanium", False, "modern_industrialization:raw_titanium"),
]
ORE_MATERIALS = ["bauxite", "lignite_coal", "monazite", "salt", "quartz", "antimony", "iridium", "lead", "nickel", "tin", "tungsten", "uranium", "platinum", "titanium"]


# Slice 9: the per-material c: tag files the jar ships for these items
# (data/c/tags/item/ingots/<mat>.json naming the ingot, dusts/<mat>.json
# naming the dust, raw_materials/<mat>.json naming raw_<mat>). Chromium's
# dust tag is included with its ingot's; chromium_dust itself was slice 7.
INGOT_MATERIALS = ['aluminum', 'annealed_copper', 'antimony', 'battery_alloy', 'beryllium', 'bronze', 'cadmium', 'chromium', 'cupronickel', 'electrum', 'he_mox', 'he_uranium', 'invar', 'iridium', 'kanthal', 'le_mox', 'le_uranium', 'lead', 'nickel', 'platinum', 'plutonium', 'silicon', 'silver', 'stainless_steel', 'steel', 'superconductor', 'tin', 'titanium', 'tungsten', 'uranium', 'uranium_235', 'uranium_238']
DUST_TAG_MATERIALS = ['aluminum', 'annealed_copper', 'antimony', 'battery_alloy', 'beryllium', 'bronze', 'cadmium', 'carbon', 'chromium', 'cupronickel', 'electrum', 'he_mox', 'he_uranium', 'invar', 'iridium', 'kanthal', 'le_mox', 'le_uranium', 'lead', 'nickel', 'platinum', 'plutonium', 'silicon', 'silver', 'stainless_steel', 'steel', 'superconductor', 'tin', 'titanium', 'tungsten', 'uranium', 'uranium_235', 'uranium_238', 'neodymium', 'ruby', 'yttrium']
# Slice 37: the four single-member c:dusts tags the electrolyzer rows read
# (bauxite, emerald, lapis, salt); each names the one dust above.
ELECTROLYZER_DUST_TAG_MATERIALS = ['bauxite', 'emerald', 'lapis', 'salt']
# Slice 12: the per-material c:plates/<mat> tags the jar ships for the 29
# plain plates registered here (data/c/tags/item/plates/<mat>.json naming
# the plate alone; blastproof_alloy/nuclear_alloy excluded with their items).
PLATE_MATERIALS = ['aluminum', 'annealed_copper', 'battery_alloy', 'beryllium', 'bronze', 'cadmium', 'carbon', 'chromium', 'copper', 'cupronickel', 'diamond', 'electrum', 'emerald', 'gold', 'invar', 'iridium', 'iron', 'kanthal', 'lead', 'nickel', 'platinum', 'silicon', 'silver', 'stainless_steel', 'steel', 'superconductor', 'tin', 'titanium', 'tungsten']
# Slice 13: the per-material c:gears/<mat> tags the jar ships for the 10
# plain gears registered here (data/c/tags/item/gears/<mat>.json naming
# the gear alone).
GEAR_MATERIALS = ['aluminum', 'bronze', 'copper', 'gold', 'invar', 'iron', 'stainless_steel', 'steel', 'tin', 'titanium']
# Slice 14: the per-material c:tiny_dusts/<mat> tags the jar ships for
# the 10 tiny dusts registered here (data/c/tags/item/tiny_dusts/<mat>.json
# naming the tiny dust alone). The jar ships no c:bolts tag. Slice 15
# added six more (its rod rows) and slice 17 seven more (its wire rows).
TINY_DUST_MATERIALS = ['aluminum', 'annealed_copper', 'bronze', 'cadmium', 'copper', 'cupronickel', 'electrum', 'gold', 'he_mox', 'he_uranium', 'invar', 'iron', 'kanthal', 'le_mox', 'le_uranium', 'platinum', 'silver', 'stainless_steel', 'steel', 'superconductor', 'tin', 'titanium', 'uranium', 'antimony', 'battery_alloy', 'beryllium', 'chromium', 'iridium', 'lead', 'nickel', 'plutonium', 'silicon', 'tungsten', 'uranium_235', 'uranium_238', 'neodymium', 'yttrium', 'monazite']
# Slice 19: the per-material c:nuggets/<mat> tags the jar ships for the
# 32 MI nuggets registered here (data/c/tags/item/nuggets/<mat>.json
# naming the nugget alone). Iron and gold ship no such tag in the jar
# and no MI nugget, so they are not here.
NUGGET_MATERIALS = ['aluminum', 'annealed_copper', 'antimony', 'battery_alloy', 'beryllium', 'bronze', 'chromium', 'copper', 'cupronickel', 'electrum', 'he_mox', 'he_uranium', 'invar', 'iridium', 'kanthal', 'le_mox', 'le_uranium', 'lead', 'nickel', 'platinum', 'plutonium', 'silicon', 'silver', 'stainless_steel', 'steel', 'superconductor', 'tin', 'titanium', 'tungsten', 'uranium', 'uranium_235', 'uranium_238']
# Slice 15: the per-material c:rods/<mat> tags the jar ships for the 16
# plain rods registered here (data/c/tags/item/rods/<mat>.json naming
# the rod alone).
ROD_MATERIALS = ['aluminum', 'bronze', 'cadmium', 'copper', 'gold', 'he_mox', 'he_uranium', 'invar', 'iron', 'le_mox', 'le_uranium', 'stainless_steel', 'steel', 'tin', 'titanium', 'uranium']
RAW_MATERIALS = ['antimony', 'iridium', 'lead', 'nickel', 'silver', 'tin', 'tungsten', 'uranium', 'platinum', 'titanium']


def dump(value: object) -> str:
    return json.dumps(value, indent=2) + "\n"


def per_item_files() -> dict[Path, str]:
    files: dict[Path, str] = {}
    for name, _label in ITEMS:
        files[ASSETS / f"items/{name}.json"] = dump(
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{name}"}}
        )
        files[ASSETS / f"models/item/{name}.json"] = dump(
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{name}"},
            }
        )
        files[DATA / f"horizon/item/{name}.json"] = dump(
            {"template": "minecraft:paper"}
        )
    return files


def per_ore_files() -> dict[Path, str]:
    files: dict[Path, str] = {}
    for name, _label, _mat, deepslate, drop in ORE_BLOCKS:
        template = "minecraft:deepslate" if deepslate else "minecraft:stone"
        files[DATA / f"horizon/block/{name}.json"] = dump(
            {
                "template": template,
                "properties": {
                    "hardness": 4.5 if deepslate else 3.0,
                    "explosion_resistance": 6.0,
                    "requires_tool": True,
                    "sounds": template,
                },
                "item": True,
            }
        )
        files[ASSETS / f"blockstates/{name}.json"] = dump(
            {"variants": {"": {"model": f"{NS}:block/{name}"}}}
        )
        files[ASSETS / f"models/block/{name}.json"] = dump(
            {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"{NS}:block/{name}"},
            }
        )
        files[ASSETS / f"models/item/{name}.json"] = dump(
            {"parent": f"{NS}:block/{name}"}
        )
        files[ASSETS / f"items/{name}.json"] = dump(
            {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}}
        )
        # 26.3 ore loot: silk touch gives the block, otherwise the jar's drop
        # item with the fortune ore_drops bonus and explosion decay (the
        # vanilla coal_ore shape; the jar's loot_table/blocks/<ore>.json).
        files[DATA / f"loot_table/blocks/{name}.json"] = dump(
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "entries": [
                            {
                                "type": "minecraft:alternatives",
                                "children": [
                                    {
                                        "type": "minecraft:item",
                                        "condition": "minecraft:tool/can_silk_touch",
                                        "name": f"{NS}:{name}",
                                    },
                                    {
                                        "type": "minecraft:item",
                                        "modifier": [
                                            {
                                                "type": "minecraft:apply_bonus",
                                                "enchantment": "minecraft:fortune",
                                                "formula": "minecraft:ore_drops",
                                            },
                                            {"type": "minecraft:explosion_decay"},
                                        ],
                                        "name": drop,
                                    },
                                ],
                            }
                        ],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"{NS}:blocks/{name}",
            }
        )
    # The c:ores/<mat> tags (block and item), as the jar ships them.
    for mat in ORE_MATERIALS:
        ids = [f"{NS}:{n}" for n, _l, m, _d, _dr in ORE_BLOCKS if m == mat]
        for kind in ("block", "item"):
            path = PORT / f"data/c/tags/{kind}/ores/{mat}.json"
            files[path] = dump({"values": ids})
    # The aggregated c:ores tag over the materials this port registers.
    refs = [f"#c:ores/{mat}" for mat in ORE_MATERIALS]
    for kind in ("block", "item"):
        path = PORT / f"data/c/tags/{kind}/ores.json"
        files[path] = dump({"values": refs})
    return files


def per_tag_files() -> dict[Path, str]:
    files: dict[Path, str] = {}
    for mat in INGOT_MATERIALS:
        path = PORT / f"data/c/tags/item/ingots/{mat}.json"
        files[path] = dump({"values": [f"{NS}:{mat}_ingot"]})
    for mat in DUST_TAG_MATERIALS:
        path = PORT / f"data/c/tags/item/dusts/{mat}.json"
        files[path] = dump({"values": [f"{NS}:{mat}_dust"]})
    for mat in ELECTROLYZER_DUST_TAG_MATERIALS:
        path = PORT / f"data/c/tags/item/dusts/{mat}.json"
        files[path] = dump({"values": [f"{NS}:{mat}_dust"]})
    for mat in RAW_MATERIALS:
        path = PORT / f"data/c/tags/item/raw_materials/{mat}.json"
        files[path] = dump({"values": [f"{NS}:raw_{mat}"]})
    for mat in PLATE_MATERIALS:
        path = PORT / f"data/c/tags/item/plates/{mat}.json"
        files[path] = dump({"values": [f"{NS}:{mat}_plate"]})
    for mat in GEAR_MATERIALS:
        path = PORT / f"data/c/tags/item/gears/{mat}.json"
        files[path] = dump({"values": [f"{NS}:{mat}_gear"]})
    for mat in TINY_DUST_MATERIALS:
        path = PORT / f"data/c/tags/item/tiny_dusts/{mat}.json"
        files[path] = dump({"values": [f"{NS}:{mat}_tiny_dust"]})
    for mat in ROD_MATERIALS:
        path = PORT / f"data/c/tags/item/rods/{mat}.json"
        files[path] = dump({"values": [f"{NS}:{mat}_rod"]})
    for mat in NUGGET_MATERIALS:
        path = PORT / f"data/c/tags/item/nuggets/{mat}.json"
        files[path] = dump({"values": [f"{NS}:{mat}_nugget"]})
    # Slice 59: the jar's c:plates/blastproof_alloy tag (one member, the
    # blastproof alloy plate registered by gen_machine_components.py), carried
    # byte-identically (the jar file has no trailing newline, unlike the other
    # plate tags, so it is read from the jar instead of re-serialised).
    path = PORT / "data/c/tags/item/plates/blastproof_alloy.json"
    with zipfile.ZipFile(JAR) as jar:
        files[path] = jar.read("data/c/tags/item/plates/blastproof_alloy.json").decode()
    # Slice 62: the jar's c:dusts/diamond tag (one member, this port's
    # diamond_dust), carried byte-identically for the same reason.
    path = PORT / "data/c/tags/item/dusts/diamond.json"
    with zipfile.ZipFile(JAR) as jar:
        files[path] = jar.read("data/c/tags/item/dusts/diamond.json").decode()
    return files


def jar_textures() -> dict[Path, bytes]:
    """Each crushed dust's texture, as the pack jar ships it (MIT)."""
    out: dict[Path, bytes] = {}
    with zipfile.ZipFile(JAR) as jar:
        for name, _label in ITEMS:
            entry = f"assets/modern_industrialization/textures/item/{name}.png"
            out[ASSETS / f"textures/item/{name}.png"] = jar.read(entry)
        for name, _label, _mat, _deep, _drop in ORE_BLOCKS:
            entry = f"assets/modern_industrialization/textures/block/{name}.png"
            out[ASSETS / f"textures/block/{name}.png"] = jar.read(entry)
    return out


def merge_lists() -> dict[Path, str]:
    """The shared files that gain the six ids: the lang file and the tab."""
    ids = [f"{NS}:{name}" for name, _label in ITEMS]
    files: dict[Path, str] = {}
    tab = DATA / "horizon/creative_tab/machines.json"
    data = json.loads(tab.read_text())
    data["items"] = list(data["items"]) + [i for i in ids if i not in data["items"]]
    files[tab] = dump(data)
    lang = ASSETS / "lang/en_us.json"
    data = json.loads(lang.read_text())
    for name, label in ITEMS:
        data[f"item.{NS}.{name}"] = label
    for name, label, _mat, _deep, _drop in ORE_BLOCKS:
        data[f"block.{NS}.{name}"] = label
        data[f"item.{NS}.{name}"] = label
    files[lang] = dump(dict(sorted(data.items())))
    # The creative tab also gains the ore blocks; pickaxe / needs-stone tags
    # gain them too (append-if-missing, existing order kept).
    ore_ids = [f"{NS}:{name}" for name, _l, _m, _d, _dr in ORE_BLOCKS]
    data = json.loads(files[tab])
    data["items"] = list(data["items"]) + [i for i in ore_ids if i not in data["items"]]
    files[tab] = dump(data)
    for tag in ("mineable/pickaxe", "needs_stone_tool"):
        path = PORT / f"data/minecraft/tags/block/{tag}.json"
        data = json.loads(path.read_text())
        data["values"] = list(data["values"]) + [i for i in ore_ids if i not in data["values"]]
        files[path] = dump(data)
    return files


def main() -> int:
    check = "--check" in sys.argv[1:]
    files = {**per_item_files(), **per_ore_files(), **per_tag_files(), **merge_lists()}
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
