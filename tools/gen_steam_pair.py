#!/usr/bin/env python3
"""Generate the steam pair's content files (slice 5).

Two blocks: `bronze_macerator` (one item input, four item outputs) and
`bronze_furnace` (one item input, one item output), the bronze tier of
`SingleBlockCraftingMachines.registerMachineTiers`. Each needs the same
seven files the electric macerator has -- blockstate, block model, item
model, item definition, `horizon/block` declaration, loot table and a lang
key -- plus its entry in the two block tags and the creative tab.

The block models are port-authored (upstream's `modern_industrialization:
machine` loader is a client mod feature): the bronze casing cube with the
jar's front overlay on the north face, and for the macerator the jar's top
overlay on the up face, exactly as the electric macerator is drawn. The
textures are the jar's own (MIT); the furnace's front overlay is copied
from the pack jar by this script so the tree stays reproducible.

    python3 tools/gen_steam_pair.py            # write
    python3 tools/gen_steam_pair.py --check    # exit 1 if anything differs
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

# (block id, label, front overlay texture, has a top overlay)
BLOCKS = [
    ("bronze_macerator", "Bronze Macerator", f"{NS}:block/machines/macerator/overlay_front", True),
    ("bronze_furnace", "Bronze Furnace", f"{NS}:block/machines/furnace/overlay_front", False),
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


def model(front: str, has_top: bool) -> dict:
    textures = {
        "particle": f"{NS}:block/bronze_machine_casing",
        "casing": f"{NS}:block/bronze_machine_casing",
        "front": front,
    }
    elements = [dict(CUBE), dict(FRONT_OVERLAY)]
    if has_top:
        textures["top"] = f"{NS}:block/machines/macerator/overlay_top"
        elements.append(dict(TOP_OVERLAY))
    return {"textures": textures, "render_type": "minecraft:cutout", "elements": elements}


def per_block_files() -> dict[Path, str]:
    files: dict[Path, str] = {}
    for name, _label, front, has_top in BLOCKS:
        files[ASSETS / f"blockstates/{name}.json"] = dump(
            {"variants": {"": {"model": f"{NS}:block/{name}"}}}
        )
        files[ASSETS / f"models/block/{name}.json"] = dump(model(front, has_top))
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


def jar_texture() -> tuple[Path, bytes]:
    """The furnace front overlay, as the pack jar ships it (MIT)."""
    entry = "assets/modern_industrialization/textures/block/machines/furnace/overlay_front.png"
    with zipfile.ZipFile(JAR) as jar:
        data = jar.read(entry)
    return ASSETS / "textures/block/machines/furnace/overlay_front.png", data


def merge_lists() -> dict[Path, str]:
    """The shared files that gain the two ids: the block tags, the lang file
    and the creative tab, after the energy hatch family."""
    ids = [f"{NS}:{name}" for name, _label, _front, _top in BLOCKS]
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
    for name, label, _front, _top in BLOCKS:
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
    texture_path, texture_bytes = jar_texture()
    if texture_path.exists() and texture_path.read_bytes() == texture_bytes:
        texture_status = "matches"
    else:
        dirty.append(texture_path)
        texture_status = "differs"
        if not check:
            texture_path.parent.mkdir(parents=True, exist_ok=True)
            texture_path.write_bytes(texture_bytes)
    if check:
        for path in dirty:
            print(f"differs: {path.relative_to(PORT)}", file=sys.stderr)
        print(f"texture {texture_status}", file=sys.stderr)
        return 1 if dirty else 0
    print(f"wrote {len(dirty)} of {len(files) + 1} files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
