# Licence notice

This package is a port of **Extended Industrialization** (`extended_industrialization`), MIT,
Copyright (c) 2024 Swedz. The full upstream licence text is [`LICENSE`](LICENSE), taken verbatim
from the mod's own jar (`extended-industrialization-1.16.5-1.21.1.jar`, `LICENSE`).

## What was carried from the jar

All MIT, and each file is byte-identical to the jar's:

- `assets/extended_industrialization/textures/block/machines/canning_machine/overlay_front.png`
- `assets/extended_industrialization/textures/block/machines/canning_machine/overlay_front_active.png`
- `assets/extended_industrialization/textures/block/machines/canning_machine/overlay_side.png`
- `assets/extended_industrialization/textures/block/machines/canning_machine/overlay_side_active.png`

The two `*_active` overlays are carried for the next slice (the machine has no `active` state yet).

The recipe **numbers** (1 glass bottle + 350 mB → 1 water bottle; 1 water bottle → 1 glass bottle +
350 mB, `eu 2`, `duration 100`) are the jar's
`data/extended_industrialization/recipe/canning_machine/*/minecraft/water_bottle.json`. The recipe
JSONs themselves are not packed: at this pin a carried recipe of a type no serializer registers is a
hard load error, so the table is Rust in `src/runtime.rs` with each row's jar path in a comment.

The loose table shape (`template: minecraft:iron_block`, hardness 4.0, resistance 6.0,
`requires_tool`, stone sounds) follows Modern Industrialization's `MachineBlock`, which is the block
the mod's machines are; its loot table is the jar's, repaired to the 26.3 shape (see `notes.md`,
"Upstream defects fixed").

## What was authored here

- `assets/extended_industrialization/textures/block/lv_machine_casing.png` — a generated 16×16
  steel casing plate, reproducible with `python3 tools/gen_casing.py --check`. Upstream's model
  composites the machine on Modern Industrialization's LV casing through a loader 26.3 does not
  have, and another mod's namespace cannot be referenced from this package.
- the block model, blockstate, item model and 26.3 item definition, the block declaration, the
  creative tab, the tags, the lang file, `src/`, and `tools/`.
