#!/usr/bin/env python3
"""Normalize the twelve stock Food Pyramid levels to their shared food prefabs.

Coordinates, names and BrickState values come from the scenes themselves.
The game tests check the stock coordinates, collider sizes and food sheet
depths against the Rust constants. Custom levels can be edited directly in RON.

Run from the repo root:

    python3 scripts/regenerate_levels.py          # normalize the twelve scenes
    python3 scripts/regenerate_levels.py --check  # check the committed layout format
"""

import json
import re
import sys
from pathlib import Path
from typing import NamedTuple

SCENES = Path(__file__).resolve().parent.parent / "assets" / "scenes"

RENDER_UNIT = 80.0
BRICK_CELL_WIDTH = 64
BRICK_CELL_HEIGHT = 32

# Row 0 is the top of the wall and of the pyramid; row 5 its base. Each food's
# sheet depth is its FoodSpec's in src/constants.rs — one depth per sheet,
# because the batcher draws a texture's batch whole.
FOODS_BY_ROW = [
    ("Donut", "donut", -0.35),
    ("Steak", "steak", -0.40),
    ("CheeseWheel", "cheese_wheel", -0.45),
    ("Baguette", "baguette", -0.50),
    ("Broccoli", "broccoli", -0.55),
    ("Watermelon", "watermelon", -0.60),
]

HEADER = """\
// {title_comment}
//
// Stock layout formatted by scripts/regenerate_levels.py.
// BrickState carries payout, armor and candy. Entity names and positions
// are independent of those values. The food prefab chooses the sheet and
// starting clip. Open the scene in the game's own editor to save BrickState.

"""


class RonParser:
    """Just enough RON for the level scenes: structs, tuples, lists, maps,
    strings, numbers, Some/None and bare identifiers, with // comments."""

    TOKEN = re.compile(
        r'\s*(?:(//[^\n]*)|("(?:[^"\\]|\\.)*")|(-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?)'
        r'|([A-Za-z_][A-Za-z_0-9]*)|([()\[\]{}:,]))'
    )

    def __init__(self, text):
        self.tokens = []
        position = 0
        while position < len(text):
            match = self.TOKEN.match(text, position)
            if not match:
                if text[position:].strip() == "":
                    break
                raise ValueError(f"unparsable RON near: {text[position:position + 40]!r}")
            position = match.end()
            comment, string, number, identifier, punctuation = match.groups()
            if comment is not None:
                continue
            if string is not None:
                self.tokens.append(("string", json.loads(string)))
            elif number is not None:
                self.tokens.append(("number", float(number)))
            elif identifier is not None:
                self.tokens.append(("identifier", identifier))
            else:
                self.tokens.append(("punctuation", punctuation))
        self.index = 0

    def peek(self):
        return self.tokens[self.index] if self.index < len(self.tokens) else (None, None)

    def take(self, expected=None):
        token = self.peek()
        if expected is not None and token[1] != expected:
            raise ValueError(f"expected {expected!r}, found {token!r}")
        self.index += 1
        return token

    def value(self):
        kind, text = self.peek()
        if kind == "string" or kind == "number":
            self.take()
            return text
        if text == "(":
            return self.parenthesised(None)
        if text == "[":
            return self.sequence("[", "]")
        if text == "{":
            return self.mapping()
        if kind == "identifier":
            self.take()
            if text == "None":
                return None
            if self.peek()[1] == "(":
                if text == "Some":
                    self.take("(")
                    inner = self.value()
                    self.take(")")
                    return inner
                return self.parenthesised(text)
            return text
        raise ValueError(f"unexpected token {self.peek()!r}")

    def parenthesised(self, name):
        """A struct `Name(field: value, ...)` or a tuple `(value, ...)`."""
        self.take("(")
        fields = {}
        items = []
        while self.peek()[1] != ")":
            kind, text = self.peek()
            following = self.tokens[self.index + 1] if self.index + 1 < len(self.tokens) else (None, None)
            if kind == "identifier" and following[1] == ":":
                self.take()
                self.take(":")
                fields[text] = self.value()
            else:
                items.append(self.value())
            if self.peek()[1] == ",":
                self.take(",")
        self.take(")")
        if fields or name is not None:
            return {"__struct__": name, **fields}
        return tuple(items)

    def sequence(self, opening, closing):
        self.take(opening)
        items = []
        while self.peek()[1] != closing:
            items.append(self.value())
            if self.peek()[1] == ",":
                self.take(",")
        self.take(closing)
        return items

    def mapping(self):
        self.take("{")
        entries = {}
        while self.peek()[1] != "}":
            key = self.value()
            self.take(":")
            entries[key] = self.value()
            if self.peek()[1] == ",":
                self.take(",")
        self.take("}")
        return entries


def parse_scene(text):
    parser = RonParser(text)
    scene = parser.value()
    if parser.index != len(parser.tokens):
        raise ValueError("trailing tokens after the scene")
    return scene


class Brick(NamedTuple):
    name: str | None
    position: tuple
    food_row: int
    value: int
    hits_left: int
    drop: str | None


def component_key(component):
    name = component["__struct__"]
    return component["type"] if name == "Dynamic" else name


def flattened(scene):
    """Resolve the fields used by the stock prefabs, or read editor-flattened entities."""
    prefabs = scene.get("prefabs", {})
    entities = []
    for entity in scene["entities"]:
        prefab = prefabs.get(entity.get("prefab"), {})
        merged = {component_key(component): component for component in prefab.get("components", [])}
        for override in entity.get("overrides", []):
            key = component_key(override)
            previous = merged.get(key, {})
            component = {**previous, **override}
            if key == "BrickState":
                component["data"] = {**previous.get("data", {}), **override["data"]}
            merged[key] = component
        for component in entity.get("components", []):
            merged[component_key(component)] = component
        entities.append({"name": entity.get("name"), "components": list(merged.values())})
    return {**scene, "prefabs": {}, "entities": entities}


def bricks_of(scene):
    """Stock generation is limited to brick-only scenes with known food art."""
    food_rows = {
        f"sprites/ai_pyramid_{stem}_64x32.png": row
        for row, (_, stem, _) in enumerate(FOODS_BY_ROW)
    }
    bricks = []
    for entity in flattened(scene)["entities"]:
        components = {component_key(component): component for component in entity["components"]}
        name = entity["name"]
        if "BrickState" not in components:
            raise ValueError(f"{name!r} has no BrickState; the stock generator would drop it")
        state = components["BrickState"]["data"]
        food_row = food_rows[components["SpriteAnimation"]["sheet"]]
        bricks.append(Brick(
            name,
            components["Transform2D"]["position"],
            food_row,
            int(state["value"]),
            int(state["hits_left"]),
            state.get("drop") or None,
        ))
    return bricks


def number(value):
    return str(float(value))


def prefab_name(row, armored):
    base = FOODS_BY_ROW[row][0]
    return f"{base}Armored" if armored else base


def prefab_text(row, armored):
    _, stem, depth = FOODS_BY_ROW[row]
    sheet = f"sprites/ai_pyramid_{stem}_64x32.png"
    clip = "armored" if armored else "intact"
    scale = f"({number(BRICK_CELL_WIDTH / RENDER_UNIT)}, {number(BRICK_CELL_HEIGHT / RENDER_UNIT)})"
    half_extents = f"({number(BRICK_CELL_WIDTH / 2)}, {number(BRICK_CELL_HEIGHT / 2)})"
    return (
        f'        "{prefab_name(row, armored)}": PrefabData(\n'
        f"            components: [\n"
        f"                Transform2D(scale: {scale}),\n"
        f'                Sprite(texture: "{sheet}", depth: {depth:.2f}, emissive: 0.0),\n'
        f'                SpriteAnimation(sheet: Some("{sheet}"), autoplay: Some("{clip}")),\n'
        f"                RigidBody(body_type: Static),\n"
        f"                Collider(shape: Box(half_extents: {half_extents}), friction: 0.0, restitution: 1.0),\n"
        f"            ],\n"
        f"        ),\n"
    )


def generate(scene):
    bricks = bricks_of(scene)
    used = sorted({(brick.food_row, brick.hits_left > 1) for brick in bricks})

    lines = [HEADER.format(title_comment=f"{scene['name']} — The Food Pyramid's bricks.")]
    lines.append("SceneData(\n")
    lines.append(f'    name: {json.dumps(scene["name"], ensure_ascii=False)},\n')
    lines.append("    prefabs: {\n")
    for row, armored in used:
        lines.append(prefab_text(row, armored))
    lines.append("    },\n")
    lines.append("    entities: [\n")
    for brick in bricks:
        x, y = brick.position
        state = {"value": brick.value, "hits_left": brick.hits_left}
        if brick.drop is not None:
            state["drop"] = brick.drop
        name = "None" if brick.name is None else f"Some({json.dumps(brick.name, ensure_ascii=False)})"
        prefab = prefab_name(brick.food_row, brick.hits_left > 1)
        lines.append(
            f'        EntityData(name: {name}, prefab: Some("{prefab}"), '
            f'overrides: [Transform2D(position: ({number(x)}, {number(y)})), '
            f'Dynamic(type: "BrickState", data: {json.dumps(state)})]),\n'
        )
    lines.append("    ],\n")
    lines.append(")\n")
    return "".join(lines)


def main(arguments):
    check = "--check" in arguments
    scene_paths = sorted(SCENES.glob("level*.scene.ron"))
    if len(scene_paths) != 12:
        print(f"expected the twelve level scenes, found {len(scene_paths)}", file=sys.stderr)
        return 1

    differing = []
    for scene_path in scene_paths:
        original = scene_path.read_text()
        scene = parse_scene(original)
        regenerated = generate(scene)
        if bricks_of(scene) != bricks_of(parse_scene(regenerated)):
            raise AssertionError(f"{scene_path.name}: regenerated brick data changed")
        if generate(flattened(scene)) != regenerated:
            raise AssertionError(f"{scene_path.name}: an editor-flattened copy regenerates differently")
        if regenerated == original:
            continue
        differing.append(scene_path.name)
        if not check:
            scene_path.write_text(regenerated)

    if check:
        if differing:
            print("differ from a fresh generation: " + ", ".join(differing), file=sys.stderr)
            return 1
        print(f"all {len(scene_paths)} scenes equal a fresh generation")
        return 0
    print(f"regenerated {len(differing)} of {len(scene_paths)} scenes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
