#!/usr/bin/env python3
"""Generate the energy shield boots pool from the Path of Exile 2 game export and poe2db's weights.

    python3 crates/poe2/data/gen.py weights   # refetch poe2db's weights into boots_int.weights.json
    python3 crates/poe2/data/gen.py pool      # join them with the pinned export into boots_int.json

The export says which modifiers can roll: the first spawn-weight entry whose tag the base carries
decides, and its weight is only ever 0 or 1. poe2db says how likely each one is. Its weights are
players' estimates, and it writes 0 or 1 where it has none, so a weight below 2 is an error here.
"""

import base64
import datetime
import hashlib
import json
import pathlib
import re
import sys
import urllib.request

HERE = pathlib.Path(__file__).resolve().parent
WEIGHTS = HERE / "boots_int.weights.json"
POOL = HERE / "boots_int.json"

PATCH = "1.0.0.5.3"
COMMIT = "789d4e61846b0926a1ceb3c53b8d91ad9c3f730a"
EXPORT = f"https://raw.githubusercontent.com/repoe-fork/poe2/{COMMIT}/data/"
HASHES = {
    "mods.json": "sha256-mURxg9YVmzn/TJlCR9cQ5I+aT0YaT6hv+XVOlUvJvaY=",
    "base_items.json": "sha256-YGcQUxntuCDAkuT5nOM8f8Gr1dVZk4XoFDo6SeeEbWM=",
}
PAGE = "https://poe2db.tw/us/Boots_int"
SIDES = {"1": "prefix", "2": "suffix"}
NUMBER = r"\([\d.]+-[\d.]+\)|\d+(?:\.\d+)?"


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "how.poe.sale data generator"})
    with urllib.request.urlopen(request, timeout=120) as response:
        return response.read()


def export(name):
    body = fetch(EXPORT + name)
    got = "sha256-" + base64.b64encode(hashlib.sha256(body).digest()).decode()
    if got != HASHES[name]:
        sys.exit(f"{name}: expected {HASHES[name]}, got {got}")
    return json.loads(body)


def write(path, value):
    path.write_text(json.dumps(value, indent=1, ensure_ascii=False) + "\n")


def weights():
    page = fetch(PAGE).decode()
    mark = '"normal":'
    start = page.find(mark + "[")
    if start < 0:
        sys.exit(f"{PAGE}: no list of normal modifiers")
    rows, _ = json.JSONDecoder().raw_decode(page[start + len(mark):])
    out = [
        {
            "side": SIDES[str(row["ModGenerationTypeID"])],
            "name": re.sub(r"<[^>]*>", "", row["Name"]).strip(),
            "level": int(row["Level"]),
            "weight": int(row["DropChance"]),
        }
        for row in rows
    ]
    out.sort(key=lambda r: (r["side"], r["name"], r["level"]))
    write(WEIGHTS, {"url": PAGE, "fetched": datetime.date.today().isoformat(), "weights": out})


def spawns(mod, tags):
    return next((s["weight"] for s in mod["spawn_weights"] if s["tag"] in tags), 0) > 0


def rolls(id, mod, text):
    """The whole numbers each line of a modifier rolls, both ends included. Shown value = number / per."""
    lines = text.split("\n")
    if len(lines) != len(mod["stats"]):
        sys.exit(f"{id}: {len(lines)} lines for {len(mod['stats'])} stats")
    out = []
    for line, stat in zip(lines, mod["stats"]):
        per = 60 if stat["id"].endswith("_per_minute") else 1
        # A "reduced" stat is stored negative and shown positive.
        low, high = sorted((abs(stat["min"]), abs(stat["max"])))
        shown = [float(n) for n in re.findall(r"[\d.]+", re.search(NUMBER, line)[0])]
        if [round(low / per, 1), round(high / per, 1)] != [shown[0], shown[-1]]:
            sys.exit(f"{id}: {line!r} does not show {low} to {high} per {per}")
        out.append({"stat": re.sub(NUMBER, "#", line), "min": low, "max": high, "per": per})
    return out


def pool():
    source = json.loads(WEIGHTS.read_text())
    weight = {}
    for row in source["weights"]:
        key = (row["side"], row["name"], row["level"])
        if key in weight:
            sys.exit(f"{key}: listed twice in the weights")
        if row["weight"] < 2:
            sys.exit(f"{key}: weight {row['weight']} is a placeholder")
        weight[key] = row["weight"]

    mods = {
        id: mod
        for id, mod in export("mods.json").items()
        if mod["domain"] == "item" and mod["generation_type"] in ("prefix", "suffix")
    }
    boots = [
        base
        for base in export("base_items.json").values()
        if base["item_class"] == "Boots" and "int_armour" in base["tags"]
    ]
    pools = {frozenset(id for id, mod in mods.items() if spawns(mod, base["tags"])) for base in boots}
    if len(pools) != 1:
        sys.exit(f"{len(boots)} energy shield boots have {len(pools)} different pools")

    out = []
    families = {}
    for id in pools.pop():
        mod = mods[id]
        for family in mod["groups"]:
            # `Pool::goal` lets either side fill first, which needs the sides to share no family.
            if families.setdefault(family, mod["generation_type"]) != mod["generation_type"]:
                sys.exit(f"{id}: family {family} is on both sides")
        key = (mod["generation_type"], mod["name"], mod["required_level"])
        if key not in weight:
            sys.exit(f"{id}: no weight for {key}")
        # "[Resistances|Fire Resistance]" shows as "Fire Resistance", "[Intelligence]" as itself.
        text = re.sub(r"\[(?:[^\]|]*\|)?([^\]|]*)\]", r"\1", mod["text"])
        out.append(
            {
                "side": key[0],
                "name": key[1],
                "level": key[2],
                "weight": weight.pop(key),
                "label": re.sub(NUMBER, "#", text),
                "text": text,
                "rolls": rolls(id, mod, text),
            }
        )
    if weight:
        sys.exit(f"weights for modifiers these boots cannot roll: {sorted(weight)}")
    out.sort(key=lambda r: (r["side"], r["label"], r["level"]))
    write(
        POOL,
        {"patch": PATCH, "weightsUrl": source["url"], "weightsFetched": source["fetched"], "mods": out},
    )


if __name__ == "__main__":
    commands = {"weights": weights, "pool": pool}
    if len(sys.argv) != 2 or sys.argv[1] not in commands:
        sys.exit("usage: gen.py weights|pool")
    commands[sys.argv[1]]()
