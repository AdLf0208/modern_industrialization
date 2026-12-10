#!/usr/bin/env python3
"""Generate the crushed-dust items' content files (slice 6).

Six items -- `coal_crushed_dust`, `diamond_crushed_dust`,
`emerald_crushed_dust`, `lapis_crushed_dust`, `quartz_crushed_dust` and
`redstone_crushed_dust` -- the jar's twelve `<mat>_crushed_dust` items whose
dust output this port already registers (or which is vanilla redstone). Each
needs the same four files a dust has -- item definition, item model,
`horizon/item` declaration and its jar texture -- plus its lang key and its
creative-tab entry.

The jar registers no crushed item for iron, copper or gold (their chain is
ore -> raw metal -> dust), and no `modern_industrialization:iron_ingot`
(the jar's dust smelts to `minecraft:iron_ingot`); neither is invented here.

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
]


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


def jar_textures() -> dict[Path, bytes]:
    """Each crushed dust's texture, as the pack jar ships it (MIT)."""
    out: dict[Path, bytes] = {}
    with zipfile.ZipFile(JAR) as jar:
        for name, _label in ITEMS:
            entry = f"assets/modern_industrialization/textures/item/{name}.png"
            out[ASSETS / f"textures/item/{name}.png"] = jar.read(entry)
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
    files[lang] = dump(dict(sorted(data.items())))
    return files


def main() -> int:
    check = "--check" in sys.argv[1:]
    files = {**per_item_files(), **merge_lists()}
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
