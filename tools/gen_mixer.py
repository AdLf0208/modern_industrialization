#!/usr/bin/env python3
"""Generate the electric mixer's content files (slice 27).

One block: `electric_mixer`, the LV electric tier of
`SingleBlockCraftingMachines.registerMachineTiers` (4 item inputs,
2 item outputs, 2 fluid inputs, 2 fluid outputs). It needs the same
seven files the electric macerator has -- blockstate, block model,
item model, item definition, `horizon/block` declaration, loot
table and a lang key -- plus its entry in the two block tags and
the creative tab.

The block model is port-authored (upstream's `modern_
industrialization:machine` loader is a client mod feature): the
basic machine hull casing cube with the jar's mixer front overlay
on the north face and its top overlay on the up face, exactly as
the electric macerator is drawn. The overlay textures are the
jar's own (MIT), copied from the pack jar by this script so the
tree stays reproducible. The jar's loot table is a plain self-drop
with `survives_explosion`; the port's 26.3 loot table carries the
same singular condition shape every other block here uses.

    python3 tools/gen_mixer.py            # write
    python3 tools/gen_mixer.py --check    # exit 1 if anything differs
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

NAME = "electric_mixer"
LABEL = "Electric Mixer"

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


def model() -> dict:
    return {
        "textures": {
            "particle": f"{NS}:block/basic_machine_hull",
            "casing": f"{NS}:block/basic_machine_hull",
            "front": f"{NS}:block/machines/mixer/overlay_front",
            "top": f"{NS}:block/machines/mixer/overlay_top",
        },
        "render_type": "minecraft:cutout",
        "elements": [dict(CUBE), dict(FRONT_OVERLAY), dict(TOP_OVERLAY)],
    }


def per_block_files() -> dict[Path, str]:
    return {
        ASSETS / f"blockstates/{NAME}.json": dump(
            {"variants": {"": {"model": f"{NS}:block/{NAME}"}}}
        ),
        ASSETS / f"models/block/{NAME}.json": dump(model()),
        ASSETS / f"models/item/{NAME}.json": dump({"parent": f"{NS}:block/{NAME}"}),
        ASSETS / f"items/{NAME}.json": dump(
            {"model": {"type": "minecraft:model", "model": f"{NS}:block/{NAME}"}}
        ),
        # The electric macerator's declaration: upstream's machine block is
        # hardness 4.0, requires the right tool, metal map colour, stone
        # sounds (MachineRegistrationHelper), both tags below.
        DATA / f"horizon/block/{NAME}.json": dump(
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
        ),
        DATA / f"loot_table/blocks/{NAME}.json": dump(
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1.0,
                        "bonus_rolls": 0.0,
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{NAME}"}],
                        "condition": {"type": "minecraft:survives_explosion"},
                    }
                ],
                "random_sequence": f"{NS}:blocks/{NAME}",
            }
        ),
    }


def jar_textures() -> list[tuple[Path, bytes]]:
    """The mixer front and top overlays, as the pack jar ships them (MIT)."""
    out = []
    with zipfile.ZipFile(JAR) as jar:
        for overlay in ("overlay_front", "overlay_top"):
            entry = (
                "assets/modern_industrialization/textures/block/"
                f"machines/mixer/{overlay}.png"
            )
            out.append(
                (
                    ASSETS / f"textures/block/machines/mixer/{overlay}.png",
                    jar.read(entry),
                )
            )
    return out


def merge_lists() -> dict[Path, str]:
    """The shared files that gain the id: the block tags, the lang file
    and the creative tab."""
    block_id = f"{NS}:{NAME}"
    files: dict[Path, str] = {}
    for tag in ("mineable/pickaxe", "needs_stone_tool"):
        path = PORT / f"data/minecraft/tags/block/{tag}.json"
        data = json.loads(path.read_text())
        if block_id not in data["values"]:
            data["values"] = list(data["values"]) + [block_id]
        files[path] = dump(data)
    tab = DATA / "horizon/creative_tab/machines.json"
    data = json.loads(tab.read_text())
    if block_id not in data["items"]:
        data["items"] = list(data["items"]) + [block_id]
    files[tab] = dump(data)
    lang = ASSETS / "lang/en_us.json"
    data = json.loads(lang.read_text())
    data[f"block.{NS}.{NAME}"] = LABEL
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
