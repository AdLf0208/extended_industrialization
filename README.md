# Extended Industrialization — a Horizon port

A clean-room Rust port of **Extended Industrialization 1.16.5** (`Swedz/Extended-Industrialization`,
MIT) for **Horizon 26.3**. Slice 1 is the **electric canning machine**; slice 2 is the
**LV/MV/HV solar panels** and their **photovoltaic cells**.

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

`extended_industrialization:{lv,mv,hv}_solar_panel` — the mod's three solar panels, each a
generator:

- a buffer of **`tier × 100` EU** (32,000 FE / 128,000 / 512,000), **extract-only**, on **every face
  but the top** (`tier.getEu() * 100` behind `buildExtractable`);
- **one item slot** for a **photovoltaic cell of the same tier** and **one 32-bucket tank** locked to
  distilled water;
- the jar's rate: the cell's **32 / 128 / 512 EU a tick** times the day's sunlight efficiency
  (1 from 1,500 to 10,500 ticks, a parabola at the edges, nothing at night), times 1.5 with
  distilled water — **320 / 1,280 / 5,120 FE/t** at noon;
- the jar's **sky check**: `canSeeSky` above the panel, no rain, no thunder — a block over it, a
  storm or the night and it generates nothing;
- the cell **wears as it works** (12,000 ticks of sunlight) and carries its wear on the stack, so it
  moves between panels.

```
/extended_industrialization info <x> <y> <z>
extended_industrialization:electric_canning_machine at 0,100,0: 30000/32000 FE (3000 EU), in: 650 mB of minecraft:water, out: empty, slots [0=empty, 1=empty, 2=minecraft:potion(minecraft:water) x1, 3=empty], progress 0/1000, 0 FE/t, efficiency 0/72, active none, t=249
extended_industrialization:lv_solar_panel at 4,100,0: 17920/32000 FE (1792 EU), cell extended_industrialization:lv_photovoltaic_cell (lv) 11944/12000 left, 32 EU/t, match yes, water empty (distilled water is not a fluid in this pack), sunlight 6140 sky yes no rain, no storm, rate 320 FE/t, t=634
/extended_industrialization drain <amount> <x> <y> <z> <face>
Extracted 5000 FE.
```

## Build and test

The package is built by the Horizon launcher against the pinned game build (`.hmod` SDK layout,
mod API `0.2`):

```sh
cargo horizon-mod build                         # -> target/horizon-mod/extended_industrialization.hmod
cargo horizon-mod check extended_industrialization.hmod
cargo test --offline                            # the pure runtime and the glue's declarations
```

The in-game leg needs the launcher-built game:

```sh
ports/tools/launcher-game.sh run extended_industrialization
```

## Not in this port

The GUI screens, the bending machine and alloy smelter (their recipes need Modern
Industrialization items this game does not load), and every crafting recipe. The nano-suit
decorations, the Curios shoulders slot and the chainsaw's fuel-click path are blocked at the pin;
the chainsaw's burnt-fuel crafting remainder is carried into its containing-item slot
(`steamtake` empties that slot, as the GUI would). The processing array runs the generated
canning, composter and brewery rows of the machine placed in its slot since `0.1.45`, beside the
jar canning rows and the manager composter row.
See [`notes.md`](notes.md) for the full coverage table and the reasons.

## Licence

MIT, as upstream. [`LICENSE`](LICENSE) is the jar's own text; [`LICENSE-NOTICE.md`](LICENSE-NOTICE.md)
says what was carried from it and what was authored here. Local-only until the maintainer approves
publishing.
