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
]

# The coil blocks: cube_column models with a side and an end texture, like the
# hand-carried cupronickel and kanthal coils. Their jar blockstate, block model
# and item model are plain JSON, carried verbatim.
COIL_BLOCKS = [
    ("superconductor_coil", "Superconductor Coil"),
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
]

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

# The one texture the fluid pipe item models use, as the jar ships it.
PIPE_TEXTURE = "assets/modern_industrialization/textures/block/pipes/fluid.png"
# The one texture the item pipe item models use, as the jar ships it.
ITEM_PIPE_TEXTURE = "assets/modern_industrialization/textures/block/pipes/item.png"
# The one texture the cable item models use, as the jar ships it.
CABLE_TEXTURE = "assets/modern_industrialization/textures/block/pipes/electricity.png"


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


def item_files(name: str, texture: str) -> dict[Path, str]:
    return {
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
        f"assets/modern_industrialization/textures/item/{name}.png":
            ASSETS / f"textures/item/{name}.png"
        for name, _label in COMPONENT_ITEMS
    }
    wanted[PIPE_TEXTURE] = ASSETS / "textures/block/pipes/fluid.png"
    wanted[ITEM_PIPE_TEXTURE] = ASSETS / "textures/block/pipes/item.png"
    wanted[CABLE_TEXTURE] = ASSETS / "textures/block/pipes/electricity.png"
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
        f"{NS}:{name}" for name, _label in MACHINE_BLOCKS + TANK_BLOCKS + COIL_BLOCKS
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
    )
    data["items"] = list(data["items"]) + [i for i in ids if i not in data["items"]]
    files[tab] = dump(data)
    lang = ASSETS / "lang/en_us.json"
    data = json.loads(lang.read_text())
    for name, label in MACHINE_BLOCKS + TANK_BLOCKS:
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
    files[lang] = dump(dict(sorted(data.items())))
    return files


def main() -> int:
    check = "--check" in sys.argv[1:]
    files: dict[Path, str] = {}
    for name, _label in MACHINE_BLOCKS:
        files |= block_files(name)
    for name, _label in TANK_BLOCKS:
        files |= tank_files(name)
    for name, _label in COIL_BLOCKS:
        files |= coil_files(name)
    for name, _label in COMPONENT_ITEMS:
        files |= item_files(name, f"item/{name}")
    for name, _label in CABLES:
        files |= item_files(name, "block/pipes/electricity")
    for name in FLUID_PIPES:
        files |= item_files(name, "block/pipes/fluid")
    for name in ITEM_PIPES:
        files |= item_files(name, "block/pipes/item")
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
