#!/usr/bin/env python3
"""Generate the centrifuge's content files (slice 38).

One block: `centrifuge`, the centrifuge row's only tier
(`SingleBlockCraftingMachines.registerMachineTiers("Centrifuge",
"centrifuge", CENTRIFUGE, 1, 4, 1, 4, ..., TIER_ELECTRIC, 16)`: one item
input, four item outputs, one fluid input and four fluid outputs; there is
no steam centrifuge upstream), exactly as `gen_compressors.py` draws the electric machines:
the basic machine hull cube with the jar's centrifuge front overlay on
the north face and its top overlay on the up face. The overlay textures
are the jar's own (MIT), copied from the pack jar by this script so the
tree stays reproducible. The block needs the same seven files the
electric macerator has -- blockstate, block model, item model, item
definition, `horizon/block` declaration, loot table and a lang key --
plus its entry in the two block tags and the creative tab. The six
items its rows read or make are the item generator's (`gen_materials.py`:
ruby_dust, neodymium_tiny_dust, yttrium_dust, yttrium_tiny_dust,
monazite_tiny_dust and wax).

    python3 tools/gen_centrifuge.py            # write
    python3 tools/gen_centrifuge.py --check    # exit 1 if anything differs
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

# (block id, label, casing texture)
BLOCKS = [
    ("centrifuge", "Centrifuge", f"{NS}:block/basic_machine_hull"),
]

CUBE = {
    "name": "casing",
    "from": [0, 0, 0],
    "to": [16, 16, 16],
    "faces": {
        side: {"uv": [0, 0, 16, 16], "texture": "#casing", "cullface": side}
        for side in ("north", "east", "south", "west", "up", "down")
    },
}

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


def dump(value: object) -> str:
    return json.dumps(value, indent=2) + "\n"


def model(casing: str) -> dict:
    return {
        "textures": {
            "particle": casing,
            "casing": casing,
            "front": f"{NS}:block/machines/centrifuge/overlay_front",
            "top": f"{NS}:block/machines/centrifuge/overlay_top",
        },
        "render_type": "minecraft:cutout",
        "elements": [dict(CUBE), dict(FRONT_OVERLAY), dict(TOP_OVERLAY)],
    }


def per_block_files() -> dict[Path, str]:
    files: dict[Path, str] = {}
    for name, _label, casing in BLOCKS:
        files[ASSETS / f"blockstates/{name}.json"] = dump(
            {"variants": {"": {"model": f"{NS}:block/{name}"}}}
        )
        files[ASSETS / f"models/block/{name}.json"] = dump(model(casing))
        files[ASSETS / f"models/item/{name}.json"] = dump({"parent": f"{NS}:block/{name}"})
        files[ASSETS / f"items/{name}.json"] = dump(
            {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}}
        )
        # The electric macerator's declaration: upstream's machine block is
        # hardness 4.0, requires the right tool, metal map colour, stone
        # sounds (MachineRegistrationHelper), both tags below.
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


def jar_textures() -> list[tuple[Path, bytes]]:
    """The centrifuge front and top overlays, as the pack jar ships them (MIT)."""
    out = []
    with zipfile.ZipFile(JAR) as jar:
        for overlay in ("overlay_front", "overlay_top"):
            entry = (
                "assets/modern_industrialization/textures/block/"
                f"machines/centrifuge/{overlay}.png"
            )
            out.append(
                (
                    ASSETS / f"textures/block/machines/centrifuge/{overlay}.png",
                    jar.read(entry),
                )
            )
    return out


def merge_lists() -> dict[Path, str]:
    """The shared files that gain the block id: the block tags, the lang file
    and the creative tab."""
    ids = [f"{NS}:{name}" for name, _label, _casing in BLOCKS]
    files: dict[Path, str] = {}
    for tag in ("mineable/pickaxe", "needs_stone_tool"):
        path = PORT / f"data/minecraft/tags/block/{tag}.json"
        data = json.loads(path.read_text())
        data["values"] = list(data["values"]) + [i for i in ids if i not in data["values"]]
        files[path] = dump(data)
    tab = DATA / "horizon/creative_tab/machines.json"
    data = json.loads(tab.read_text())
    data["items"] = list(data["items"]) + [i for i in ids if i not in data["items"]]
    files[tab] = dump(data)
    lang = ASSETS / "lang/en_us.json"
    data = json.loads(lang.read_text())
    for name, label, _casing in BLOCKS:
        data[f"block.{NS}.{name}"] = label
    files[lang] = dump(dict(sorted(data.items())))
    return files


def main() -> int:
    check = "--check" in sys.argv[1:]
    files = {**per_block_files(), **merge_lists()}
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
    for texture_path, texture_bytes in textures:
        if texture_path.exists() and texture_path.read_bytes() == texture_bytes:
            continue
        dirty.append(texture_path)
        if not check:
            texture_path.parent.mkdir(parents=True, exist_ok=True)
            texture_path.write_bytes(texture_bytes)
    if check:
        for path in dirty:
            print(f"differs: {path.relative_to(PORT)}", file=sys.stderr)
        return 1 if dirty else 0
    print(f"wrote {len(dirty)} of {len(files) + len(textures)} files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
