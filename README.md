# Extended Industrialization — a Horizon port

A clean-room Rust port of **Extended Industrialization 1.16.5** (`Swedz/Extended-Industrialization`,
MIT) for **Horizon 26.3**. Slice 1 is the **electric canning machine**.

## What it is

`extended_industrialization:electric_canning_machine` — the mod's LV canning machine, built on the
same machine engine its parent (Modern Industrialization) uses:

- a **32,000 FE buffer** (3,200 EU at 1 EU = 10 FE) any face fills and nothing drains;
- **2 item input slots**, **2 item output slots**, reachable by hoppers and by
  `/item replace block … container.N`;
- **two 16,000 mB tanks**: the one a recipe fills itself from, and the one it fills;
- Modern Industrialization's `CrafterComponent` tick — a recipe costs `eu × duration` EU, the LV
  tier runs at a base 8 EU a tick up to 32, with an efficiency-tick overclock;
- the jar's two **water** recipes: a glass bottle + 350 mB of water → a water bottle, and a water
  bottle → a glass bottle + 350 mB.

```
/extended_industrialization info <x> <y> <z>
extended_industrialization:electric_canning_machine at 0,100,0: 30000/32000 FE (3000 EU), in: 650 mB of minecraft:water, out: empty, slots [0=empty, 1=empty, 2=minecraft:potion(minecraft:water) x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=249
```

## Build and test

The package is built by the Horizon launcher against the pinned game build (`.hmod` SDK layout,
mod API `0.2`):

```sh
cargo horizon-mod build                         # -> target/horizon-mod/extended_industrialization.hmod
cargo horizon-mod check extended_industrialization.hmod
cargo test --offline                            # the pure runtime
```

The in-game leg needs the launcher-built game:

```sh
ports/tools/launcher-game.sh run extended_industrialization
```

## Not in this slice

The GUI, the honey recipes (a mod fluid the pin's tank fill cannot carry), the bending machine and
alloy smelter (their recipes need Modern Industrialization items), the composter, brewery and honey
extractor (mod fluids), the multiblocks, the solar panels and boilers, the tesla network, the tools
and armour, and the machine crafting recipes. See [`notes.md`](notes.md) for the full coverage
table and the reasons.

## Licence

MIT, as upstream. [`LICENSE`](LICENSE) is the jar's own text; [`LICENSE-NOTICE.md`](LICENSE-NOTICE.md)
says what was carried from it and what was authored here. Local-only until the maintainer approves
publishing.
