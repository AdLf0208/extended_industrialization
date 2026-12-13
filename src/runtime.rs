//! The electric canning machine's rules, pure: the recipe table, Modern Industrialization's
//! `CrafterComponent` tick, and the two tanks and four slots it works on.
//!
//! Nothing here touches the game. The glue ([`crate::support`]) reads a block entity into the
//! [`Ports`] view, calls [`Canning::tick`], and writes the result back. Every number is the
//! jar's: the machine is EI 1.16.5's `machines/recipe/CanningMachineRecipeType` on MI 2.5.12's
//! `ElectricCraftingMachineBlockEntity` at `MachineTier.LV` (3,200 EU, base 8 EU a tick, cap 32),
//! with `ioBucketCapacity = 16` for each tank and `itemInputs(.., 1, 2)` / `itemOutputs(.., 1, 2)`
//! for the slots.

/// The block's id, and the namespace the package registers.
pub const MACHINE_ID: &str = "extended_industrialization:electric_canning_machine";

/// The LV machine buffer in FE: `registerMachineTiers` passes `3200` EU, and this mod's own
/// default is 1 EU = 10 FE, so 3,200 EU = 32,000 FE.
pub const CAPACITY_FE: i32 = 32_000;
/// FE in one EU (Modern Industrialization's `MIEnergyStorage` convention).
pub const FE_PER_EU: i32 = 10;
/// The LV tier's base rate (`MachineTier.LV` `baseEu`).
pub const BASE_EU: i32 = 8;
/// The LV tier's ceiling (`MachineTier.LV` `maxEu`).
pub const MAX_EU: i32 = 32;
/// `20 * 30` in `CrafterComponent.getRecipeMaxEu`: the ticks the overclock divides by.
pub const OVERCLOCK_DIVISOR: i64 = 600;

/// The machine's item input slots (`itemInputs(58, 27, 1, 2)`).
pub const INPUT_SLOTS: usize = 2;
/// The machine's item output slots (`itemOutputs(102, 27, 1, 2)`).
pub const OUTPUT_SLOTS: usize = 2;
/// Slots in all: the input pair, then the output pair.
pub const SLOTS: usize = INPUT_SLOTS + OUTPUT_SLOTS;
/// Vanilla's stack limit, for an item this world does not know.
pub const STACK_SIZE: u32 = 64;

/// One tank's capacity: `ioBucketCapacity` 16 buckets.
pub const TANK_CAPACITY_MB: i32 = 16_000;
/// The tank a recipe fills itself from (`MachineInventoryComponent.fluidInputs`).
pub const INPUT_TANK: usize = 0;
/// The tank a recipe fills (`fluidOutputs`), which follows the inputs in the saved list.
pub const OUTPUT_TANK: usize = 1;

/// The one fluid this slice's recipes use.
pub const WATER: &str = "minecraft:water";
/// The item a recipe fills, and the one it empties.
pub const POTION: &str = "minecraft:potion";
/// The empty container both water recipes move.
pub const GLASS_BOTTLE: &str = "minecraft:glass_bottle";
/// The component that makes a potion a *water* bottle (`neoforge:components` in the jar's
/// emptying recipe names it).
pub const POTION_CONTENTS: &str = "minecraft:potion_contents";
/// The potion value a water bottle carries.
pub const WATER_POTION: &str = "minecraft:water";
/// The honey fluid the jar's honey pair moves (`EIFluids.HONEY`, entered in the filling recipe
/// as the `c:honey` fluid tag, which the jar's own tag fills with this one fluid). This package
/// declares it in its own namespace tank-only, exactly as steam and distilled water are declared.
pub const HONEY: &str = "extended_industrialization:honey";
/// The filled container the honey recipes move.
pub const HONEY_BOTTLE: &str = "minecraft:honey_bottle";

/// An item a recipe asks for, or gives: its id and, where the jar narrows it, the potion its
/// `minecraft:potion_contents` must name. `None` matches the plain item, as an ingredient without
/// components does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemSpec {
    /// The item id.
    pub id: &'static str,
    /// The `minecraft:potion_contents.potion` value it must carry, if any.
    pub potion: Option<&'static str>,
}

impl ItemSpec {
    /// The plain item, with no component requirement.
    pub const fn plain(id: &'static str) -> Self {
        Self { id, potion: None }
    }

    /// A potion with this `potion_contents.potion` value.
    pub const fn potion(potion: &'static str) -> Self {
        Self {
            id: POTION,
            potion: Some(potion),
        }
    }

    /// A potion item with this `potion_contents.potion` value: the brewery's rows name
    /// `minecraft:potion`, `minecraft:splash_potion` and `minecraft:lingering_potion` alike.
    pub const fn with_potion(id: &'static str, potion: &'static str) -> Self {
        Self {
            id,
            potion: Some(potion),
        }
    }

    /// Whether `(id, potion)` is this item.
    pub fn is(&self, id: &str, potion: Option<&str>) -> bool {
        self.id == id && self.potion == potion
    }
}

/// One item an operation takes, at the start of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemInput {
    /// The item.
    pub item: ItemSpec,
    /// How many.
    pub amount: u32,
}

/// One item an operation gives, at the end of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemOutput {
    /// The item.
    pub item: ItemSpec,
    /// How many.
    pub amount: u32,
}

/// One fluid a recipe takes, at the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FluidInput {
    /// The fluid id.
    pub fluid: &'static str,
    /// How many millibuckets.
    pub amount: i32,
}

/// One fluid a recipe gives, at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FluidOutput {
    /// The fluid id.
    pub fluid: &'static str,
    /// How many millibuckets.
    pub amount: i32,
}

/// One canning recipe, as the jar holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanningRecipe {
    /// The jar's recipe id, saved in the block entity's compound.
    pub id: &'static str,
    /// EU a tick before the tier's base rate and the overclock (`eu`).
    pub eu: i32,
    /// Ticks at `eu` before the overclock (`duration`).
    pub duration: i32,
    /// What one run takes, at the start.
    pub item_inputs: &'static [ItemInput],
    /// What it takes from the input tank, at the start.
    pub fluid_inputs: &'static [FluidInput],
    /// What one run gives, at the end.
    pub item_outputs: &'static [ItemOutput],
    /// What it puts in the output tank, at the end.
    pub fluid_outputs: &'static [FluidOutput],
}

impl CanningRecipe {
    /// The energy one run costs, `eu * duration`, overclock or not.
    pub fn total_eu(&self) -> i64 {
        i64::from(self.eu) * i64::from(self.duration)
    }
}

/// The machine's slots and tanks: the glue's block entity, or a test's bench.
pub trait Ports {
    /// How many of `item` the input slots hold.
    fn count(&self, item: &ItemSpec) -> u32;
    /// Takes up to `amount` of `item` from the input slots, answering how many.
    fn take(&mut self, item: &ItemSpec, amount: u32) -> u32;
    /// How many of `amount` fit in the output slots, without changing them.
    fn room(&self, item: &ItemSpec, amount: u32) -> u32;
    /// Puts `amount` into the output slots, answering how many did not fit.
    fn put(&mut self, item: &ItemSpec, amount: u32) -> u32;
    /// How much of `fluid` tank `tank` holds.
    fn fluid(&self, tank: usize, fluid: &str) -> i32;
    /// Takes up to `amount` of `fluid` out of tank `tank`, answering how much.
    fn take_fluid(&mut self, tank: usize, fluid: &str, amount: i32) -> i32;
    /// How much of `amount` tank `tank` can still take, without changing it.
    fn fluid_room(&self, tank: usize, fluid: &str, amount: i32) -> i32;
    /// Puts `amount` of `fluid` into tank `tank`, answering how much did not fit.
    fn put_fluid(&mut self, tank: usize, fluid: &str, amount: i32) -> i32;
}

/// What the block entity saves, so a reload resumes the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Saved {
    /// Stored FE.
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
}

/// What `/extended_industrialization info` prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    /// Stored FE.
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// Progress through the active run, in thousandths.
    pub progress_permille: u16,
}

/// What one tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tick {
    /// EU the tick consumed from the buffer.
    pub energy_used_eu: i64,
    /// The recipe that finished this tick, if one did.
    pub crafted: Option<&'static str>,
    /// Whether the machine ran this tick.
    pub active: bool,
}

/// The electric canning machine's state: the buffer, the run in progress and the overclock
/// ticks. The slots and tanks belong to the block entity, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Canning {
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id; a warm machine stays locked to it.
    pub active: Option<&'static str>,
}

impl Canning {
    /// Whether the block entity type is this machine's.
    pub fn is_machine(id: &str) -> bool {
        id == MACHINE_ID
    }

    /// The machine a saved compound describes; a recipe the table no longer holds resets the
    /// run, as upstream resets `usedEnergy` for a lost recipe.
    pub fn from_saved(saved: &Saved) -> Self {
        let active = saved.active.filter(|id| recipe(id).is_some());
        let (used_eu, recipe_energy, recipe_max_eu) = match active {
            Some(_) => (
                saved.used_eu.max(0),
                saved.recipe_energy.max(0),
                saved.recipe_max_eu.max(0),
            ),
            None => (0, 0, 0),
        };
        Self {
            energy: saved.energy.clamp(0, CAPACITY_FE),
            used_eu,
            recipe_energy,
            recipe_max_eu,
            efficiency: saved.efficiency.max(0),
            max_efficiency: saved.max_efficiency.max(0),
            active,
        }
    }

    /// What to save.
    pub fn saved(&self) -> Saved {
        Saved {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
        }
    }

    /// Takes up to `amount` FE into the buffer, answering how many it took.
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, CAPACITY_FE - self.energy);
        self.energy += taken;
        taken
    }

    /// What the info command prints.
    pub fn status(&self) -> Status {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        Status {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick (`CrafterComponent.tickRecipe`): start a run if the buffer holds at least
    /// 1 EU, feed it `recipe_max_eu` EU, finish it into the outputs, and move the overclock ticks.
    pub fn tick(&mut self, ports: &mut dyn Ports) -> Tick {
        let mut started = false;

        // START. A warm machine only restarts its own recipe, as upstream's `getRecipes` answers
        // the active recipe while efficiency ticks remain. `active` is only None when the machine
        // is cold, so a set efficiency without a run (the harness control, and a state upstream
        // cannot reach) still searches the table.
        if self.used_eu == 0 && self.energy >= FE_PER_EU {
            let locked = if self.efficiency > 0 {
                self.active.and_then(recipe)
            } else {
                None
            };
            let candidate = locked.or_else(|| {
                RECIPES
                    .iter()
                    .find(|recipe| recipe.eu <= MAX_EU && can_start(recipe, ports))
            });
            if let Some(found) = candidate
                && can_start(found, ports)
            {
                if self.active != Some(found.id) || self.efficiency == 0 {
                    self.max_efficiency = max_efficiency_ticks(found);
                    // `CrafterComponent` clamps the earned ticks to the new recipe's own maximum
                    // when the tier or recipe changes.
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                take_inputs(found, ports);
                self.active = Some(found.id);
                self.used_eu = 0;
                self.recipe_energy = found.total_eu();
                self.recipe_max_eu = recipe_max_eu(found.eu, self.recipe_energy, self.efficiency);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(recipe) {
            self.recipe_max_eu = recipe_max_eu(found.eu, self.recipe_energy, self.efficiency);
            if self.used_eu > 0 || started {
                let needed_eu = (self.recipe_energy - self.used_eu)
                    .max(0)
                    .min(self.recipe_max_eu);
                let moved_eu = (needed_eu * i64::from(FE_PER_EU)).min(i64::from(self.energy))
                    / i64::from(FE_PER_EU);
                self.energy -= i32::try_from(moved_eu * i64::from(FE_PER_EU)).unwrap_or(0);
                self.used_eu += moved_eu;
                energy_used_eu = moved_eu;
                if self.recipe_energy > 0 && self.used_eu == self.recipe_energy {
                    apply_outputs(found, ports);
                    self.used_eu = 0;
                    finished = true;
                    crafted = Some(found.id);
                }
            }
        }
        let active = energy_used_eu > 0;

        // EFFICIENCY.
        if finished {
            if self.efficiency < self.max_efficiency {
                self.efficiency += 1;
            }
        } else if energy_used_eu < self.recipe_max_eu && self.efficiency > 0 {
            self.efficiency -= 1;
        }
        if self.efficiency == 0 && self.used_eu == 0 {
            self.active = None;
        }

        Tick {
            energy_used_eu,
            crafted,
            active,
        }
    }
}

// ---------------------------------------------------------------------------
// The solar panels (slice 2)
// ---------------------------------------------------------------------------

/// A solar panel's (and a photovoltaic cell's) cable tier: the three the jar registers
/// (`EIMachines.java:381`, `EIItems.java:105-107`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelTier {
    /// `CableTier.LV`.
    Lv,
    /// `CableTier.MV`.
    Mv,
    /// `CableTier.HV`.
    Hv,
}

impl PanelTier {
    /// The jar's tiers, lowest first.
    pub const ALL: [Self; 3] = [Self::Lv, Self::Mv, Self::Hv];

    /// The id part the block and the cell share (`lv`).
    pub const fn id(self) -> &'static str {
        match self {
            Self::Lv => "lv",
            Self::Mv => "mv",
            Self::Hv => "hv",
        }
    }

    /// The tier's cable limit in EU a tick (`CableTier.getEu`).
    pub const fn cable_eu(self) -> i32 {
        match self {
            Self::Lv => 32,
            Self::Mv => 128,
            Self::Hv => 512,
        }
    }

    /// The panel's buffer in EU: `new EnergyComponent(this, () -> tier.getEu() * 100)`.
    pub const fn capacity_eu(self) -> i32 {
        self.cable_eu() * 100
    }

    /// The panel's buffer in FE, the unit this port stores.
    pub const fn capacity_fe(self) -> i32 {
        self.capacity_eu() * FE_PER_EU
    }

    /// The tier an id part names.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.id() == id)
    }
}

/// One solar panel block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelSpec {
    /// The block's id.
    pub id: &'static str,
    /// The tier it is built at, which its cell must match.
    pub tier: PanelTier,
}

/// The jar's three panels (`EIMachines.java:381-391`).
pub const PANELS: &[PanelSpec] = &[
    PanelSpec {
        id: "extended_industrialization:lv_solar_panel",
        tier: PanelTier::Lv,
    },
    PanelSpec {
        id: "extended_industrialization:mv_solar_panel",
        tier: PanelTier::Mv,
    },
    PanelSpec {
        id: "extended_industrialization:hv_solar_panel",
        tier: PanelTier::Hv,
    },
];

/// The panel with this id, if it is one of ours.
pub fn panel(id: &str) -> Option<&'static PanelSpec> {
    PANELS.iter().find(|panel| panel.id == id)
}

/// Ticks in a Minecraft day (`SolarSunlightComponent.getTime`: `dayTime % 24000`).
pub const DAY_TICKS: i64 = 24_000;
/// The first tick of the day (`isSolarTime`: `0 <= time <= 12000`).
pub const SUNRISE: i64 = 0;
/// The last tick the sun shines (`isSolarTime`).
pub const SUNSET: i64 = 12_000;
/// From here to [`NOON_TO`] the efficiency is exactly 1 (`getSolarEfficiency`).
pub const NOON_FROM: i64 = 1_500;
/// The last tick of full efficiency.
pub const NOON_TO: i64 = 10_500;
/// `15750000` in `getSolarEfficiency`'s parabola.
pub const PARABOLA_DIVISOR: f32 = 15_750_000.0;
/// `2 / 2625` in the same parabola.
pub const PARABOLA_SLOPE: f32 = 2.0 / 2_625.0;
/// `usedDistilledWater ? 1.5 : 1` in `SolarGeneratorComponent.getEnergyPerTick`.
pub const DISTILLED_WATER_BONUS: f32 = 1.5;

/// The time of day a day time names, as upstream's `getTime` wraps it.
pub fn solar_time_of_day(day_time: i64) -> i64 {
    day_time.rem_euclid(DAY_TICKS)
}

/// Whether the sky above the panel can be seen (`SolarSunlightComponent.hasSunlight`'s first half).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    /// `level.canSeeSky(pos.above())`: nothing above the panel.
    Clear,
    /// A block above it: full sky light does not reach the panel.
    Blocked,
}

/// The level's weather, which `hasSunlight` also refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    /// Neither raining nor thundering.
    Clear,
    /// `Level.isRaining`.
    Raining,
    /// `Level.isThundering` (it rains too).
    Thundering,
}

/// What the panel can see of the sky this tick: `SolarSunlightComponent`'s inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sun {
    time: i64,
    sky: Sky,
    weather: Weather,
}

impl Sun {
    /// The sky at `time` (a day time, wrapped), as a clear day shows it.
    pub fn at(time: i64) -> Self {
        Self {
            time: solar_time_of_day(time),
            sky: Sky::Clear,
            weather: Weather::Clear,
        }
    }

    /// The same moment with the sky covered.
    pub fn blocked(self) -> Self {
        Self {
            sky: Sky::Blocked,
            ..self
        }
    }

    /// The same moment in this weather.
    pub fn weather(self, weather: Weather) -> Self {
        Self { weather, ..self }
    }

    /// The time of day, 0 to 23,999.
    pub fn time(self) -> i64 {
        self.time
    }

    /// Whether the sky above is open.
    pub fn sky(self) -> Sky {
        self.sky
    }

    /// The weather.
    pub fn weather_now(self) -> Weather {
        self.weather
    }

    /// `isSolarTime`: the day half of the clock, both ends included.
    pub fn is_solar_time(self) -> bool {
        (SUNRISE..=SUNSET).contains(&self.time)
    }

    /// `hasSunlight`: open sky, no rain, no thunder.
    pub fn has_sunlight(self) -> bool {
        self.sky == Sky::Clear && self.weather == Weather::Clear
    }

    /// `canOperate`: daylight and sunlight.
    pub fn can_operate(self) -> bool {
        self.is_solar_time() && self.has_sunlight()
    }

    /// `getSolarEfficiency`: 0 when the panel cannot operate, 1 from 1,500 to 10,500, else the
    /// parabola through (0, 0), (1500, 1), (12000, 0).
    pub fn efficiency(self) -> f32 {
        if !self.can_operate() {
            return 0.0;
        }
        if (NOON_FROM..=NOON_TO).contains(&self.time) {
            return 1.0;
        }
        let time = self.time as f32;
        // The ends of the curve are 0 in the jar's algebra; f32 rounding can leave a hair below
        // zero there, and the jar's own guard only reads `> 0`, so the clamp changes nothing.
        (-(time * time) / PARABOLA_DIVISOR + PARABOLA_SLOPE * time).max(0.0)
    }
}

/// What a water tank holds: the two fluids upstream's solar machines accept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Water {
    /// Nothing in the tank.
    None,
    /// `minecraft:water`: the panel's plain water, and the boiler's calcifying water.
    Plain,
    /// `extended_industrialization:distilled_water`: 1.5 times the energy, half the wear, and no
    /// calcification in a boiler.
    Distilled,
}

/// A photovoltaic cell's component (`component/PhotovoltaicCell.java`): the jar's record, as the
/// item carries it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellSpec {
    /// The tier the cell belongs to; a panel only uses its own tier's cell.
    pub tier: PanelTier,
    /// EU a tick at full sunlight, before the weather and the water.
    pub eu_per_tick: i32,
    /// Ticks of sunlight it lasts; 0 means it never wears out (`lastsForever`).
    pub lifetime_ticks: i32,
    /// The efficiency floor it guarantees (`minimumEfficiency`); the jar's three ship 0.
    pub minimum_efficiency: f32,
}

impl CellSpec {
    /// `lastsForever`: a cell with no lifetime.
    pub fn lasts_forever(&self) -> bool {
        self.lifetime_ticks <= 0
    }
}

/// The cell in the panel's slot: its component and the `solar_ticks` the stack has served.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellInSlot {
    /// The item's component.
    pub spec: CellSpec,
    /// The `extended_industrialization:solar_ticks` component on the stack.
    pub solar_ticks: i32,
}

impl CellInSlot {
    /// A fresh cell, as the item's own components give it.
    pub fn fresh(spec: CellSpec) -> Self {
        Self {
            spec,
            solar_ticks: 0,
        }
    }

    /// `getSolarTicksRemaining`: what the cell has left.
    pub fn remaining(&self) -> i32 {
        (self.spec.lifetime_ticks - self.solar_ticks).max(0)
    }
}

/// What one tick of a panel decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PanelTick {
    /// FE the cell's rate asked for this tick (a full buffer keeps the rest).
    pub produced_fe: i32,
    /// FE that actually entered the buffer.
    pub inserted_fe: i32,
    /// The cell the panel used, if one matched its tier.
    pub used: bool,
    /// The `solar_ticks` to write on the stack, when it wore this tick.
    pub worn_ticks: Option<i32>,
    /// Whether the cell reached its lifetime and left the slot.
    pub broke: bool,
    /// The panel's 1-in-20 phase counter after this tick (upstream's `SolarGeneratorComponent.tick`).
    pub phase: i32,
}

/// A solar panel's saved state: its buffer. The cell and its wear live on the item stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Panel {
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
}

impl Panel {
    /// A panel holding `energy`, clamped to its tier's buffer (`readNbt` clamps nothing; the
    /// capability does, and this is the same bound).
    pub fn from_energy(energy: i32, tier: PanelTier) -> Self {
        Self {
            energy: energy.clamp(0, tier.capacity_fe()),
        }
    }

    /// Takes up to `amount` FE into the buffer, answering how many it took.
    pub fn insert_fe(&mut self, amount: i32, tier: PanelTier) -> i32 {
        let room = (tier.capacity_fe() - self.energy).max(0);
        let taken = amount.clamp(0, room);
        self.energy += taken;
        taken
    }

    /// `getEnergyEfficiency`: the sun's efficiency, floored by the cell's own minimum. The jar's
    /// three cells ship 0, so this is the sun's; the floor is why a cell may keep working in poor
    /// light.
    pub fn efficiency(cell: Option<&CellInSlot>, sun: Sun) -> f32 {
        let sun = sun.efficiency();
        match cell {
            Some(held) => sun.max(held.spec.minimum_efficiency),
            None => sun,
        }
    }

    /// `getEnergyPerTick`: the cell's EU a tick, times the efficiency, times the water's bonus,
    /// in FE. The jar truncates the float to `long` before storing EU; so does this.
    pub fn rate_fe(cell: &CellSpec, efficiency: f32, water: Water) -> i32 {
        if efficiency <= 0.0 || cell.eu_per_tick <= 0 {
            return 0;
        }
        let multiplier = if water == Water::Distilled {
            DISTILLED_WATER_BONUS
        } else {
            1.0
        };
        let eu = (cell.eu_per_tick as f32 * efficiency * multiplier) as i64;
        i32::try_from(eu * i64::from(FE_PER_EU)).unwrap_or(i32::MAX)
    }

    /// Whether the cell wears this tick: one tick per run without water, one every other tick with
    /// it (`(!usedDistilledWater || tick % 2 == 0) && !lastsForever`).
    pub fn wears(cell: &CellSpec, water: Water, phase: i32) -> bool {
        !cell.lasts_forever() && (water != Water::Distilled || phase % 2 == 0)
    }

    /// `SolarPanelMachineBlockEntity.tick` and `SolarGeneratorComponent.tick` for one tick: only in
    /// usable light (`getEnergyEfficiency() > 0`), the panel advances its phase, uses a cell of its
    /// own tier, inserts the cell's rate and wears the cell.
    pub fn tick(
        &mut self,
        cell: Option<CellInSlot>,
        sun: Sun,
        water: Water,
        tier: PanelTier,
        phase: i32,
    ) -> PanelTick {
        let mut tick = PanelTick {
            phase,
            ..PanelTick::default()
        };
        // `if generator.getEnergyEfficiency() > 0 && ... { generator.tick() }`: with no usable
        // light the panel does nothing at all, its phase included.
        if Self::efficiency(cell.as_ref(), sun) <= 0.0 {
            return tick;
        }
        tick.phase = phase % 20 + 1;
        // A cell of another tier is not used, and stays in its slot: upstream's
        // `photovoltaicCellTest` answers false and the else branch only forgets the cell.
        let Some(mut held) = cell.filter(|held| held.spec.tier == tier) else {
            return tick;
        };
        let efficiency = Self::efficiency(Some(&held), sun);
        tick.produced_fe = Self::rate_fe(&held.spec, efficiency, water);
        tick.inserted_fe = self.insert_fe(tick.produced_fe, tier);
        tick.used = true;
        if Self::wears(&held.spec, water, tick.phase) {
            held.solar_ticks += 1;
            if held.remaining() <= 0 {
                tick.broke = true;
            } else {
                tick.worn_ticks = Some(held.solar_ticks);
            }
        }
        tick
    }
}

/// What `/extended_industrialization info` prints for a panel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanelStatus {
    /// Stored FE.
    pub energy: i32,
    /// The tier's capacity in FE.
    pub capacity_fe: i32,
    /// Stored FE in EU (`energy / FE_PER_EU`), as upstream reports EU.
    pub eu: i32,
    /// The rate this tick's light gives, in FE a tick.
    pub rate_fe: i32,
    /// The light's efficiency in thousandths, for the readout.
    pub efficiency_permille: u16,
    /// The cell in the slot and its wear, if there is one.
    pub cell: Option<CellInSlot>,
    /// Whether the cell's tier is the panel's, so it is used.
    pub cell_matches: bool,
    /// What the sky is.
    pub sun: Sun,
    /// What the water tank holds.
    pub water: Water,
}

impl Panel {
    /// The readout's numbers for this panel, its cell and the sky now.
    pub fn status(
        &self,
        cell: Option<CellInSlot>,
        sun: Sun,
        water: Water,
        tier: PanelTier,
    ) -> PanelStatus {
        let efficiency = Self::efficiency(cell.as_ref(), sun);
        // A cell of another tier is not used, so the readout shows no rate for it, as the tick
        // generates nothing from it.
        let cell_matches = cell.is_some_and(|held| held.spec.tier == tier);
        let rate_fe = cell
            .filter(|_| cell_matches)
            .map(|held| Self::rate_fe(&held.spec, efficiency, water))
            .unwrap_or(0);
        PanelStatus {
            energy: self.energy,
            capacity_fe: tier.capacity_fe(),
            eu: self.energy / FE_PER_EU,
            rate_fe,
            efficiency_permille: (efficiency * 1_000.0).clamp(0.0, 1_000.0) as u16,
            cell,
            cell_matches,
            sun,
            water,
        }
    }
}

// ---------------------------------------------------------------------------
// The solar boilers (slice 3)
// ---------------------------------------------------------------------------

/// The steam a boiler makes. Upstream names `MIFluids.STEAM`; the campaign's
/// `modern_industrialization` port keeps steam as an FE buffer rather than a fluid, and a package
/// may only declare a fluid in its own namespace, so this is declared tank-only (see notes.md).
pub const STEAM: &str = "extended_industrialization:steam";
/// `SteamProductionComponent`'s `waterToSteam` argument in `SolarBoilerMachineBlockEntity`: one
/// millibucket of water becomes sixteen of steam.
pub const WATER_TO_STEAM: i64 = 16;
/// `SolarBoilerCalcificationComponent.START_AFTER_TICKS`: three hours of plain water.
pub const CALCIFICATION_START_TICKS: i64 = 3 * 60 * 60 * 20;
/// `CALCIFICATION_DURATION`: another three hours to reach the floor.
pub const CALCIFICATION_DURATION: i64 = 3 * 60 * 60 * 20;
/// `MINIMUM_EFFICIENCY`: a fully calcified boiler still makes a third.
pub const MINIMUM_EFFICIENCY: f32 = 0.33;

/// A solar boiler's tier: the two the jar registers (`EIMachines.java:301-306`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoilerTier {
    /// The bronze boiler: 4 EU a tick and two 8-bucket tanks.
    Bronze,
    /// The steel boiler: 8 EU a tick and two 16-bucket tanks.
    Steel,
}

impl BoilerTier {
    /// The jar's tiers, lowest first.
    pub const ALL: [Self; 2] = [Self::Bronze, Self::Steel];

    /// The id part the block shares its name with (`bronze`).
    pub const fn id(self) -> &'static str {
        match self {
            Self::Bronze => "bronze",
            Self::Steel => "steel",
        }
    }

    /// The steam a tick at full efficiency (`maxEuProduction`, where 1 mB of steam is 1 EU).
    pub const fn eu_per_tick(self) -> i32 {
        match self {
            Self::Bronze => 4,
            Self::Steel => 8,
        }
    }

    /// `FluidType.BUCKET_VOLUME * (bronze ? 8 : 16)` for each of the two tanks.
    pub const fn tank_capacity_mb(self) -> i32 {
        match self {
            Self::Bronze => 8_000,
            Self::Steel => 16_000,
        }
    }

    /// The block's id.
    pub const fn block_id(self) -> &'static str {
        match self {
            Self::Bronze => "extended_industrialization:bronze_solar_boiler",
            Self::Steel => "extended_industrialization:steel_solar_boiler",
        }
    }

    /// The tier an id part names.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.id() == id)
    }
}

/// One solar boiler block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoilerSpec {
    /// The block's id.
    pub id: &'static str,
    /// The tier it is built at.
    pub tier: BoilerTier,
}

/// The jar's two boilers (`EIMachines.java:301-306`).
pub const BOILERS: &[BoilerSpec] = &[
    BoilerSpec {
        id: "extended_industrialization:bronze_solar_boiler",
        tier: BoilerTier::Bronze,
    },
    BoilerSpec {
        id: "extended_industrialization:steel_solar_boiler",
        tier: BoilerTier::Steel,
    },
];

/// The boiler with this id, if it is one of ours.
pub fn boiler(id: &str) -> Option<&'static BoilerSpec> {
    BOILERS.iter().find(|boiler| boiler.id == id)
}

/// `SolarBoilerCalcificationComponent`: the ticks a boiler has run on plain water, and the
/// efficiency they cost. Upstream saves the tick count (`calcification_ticks`) and resets it to
/// zero when a player uses an axe on the boiler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Calcification {
    ticks: i64,
}

impl Calcification {
    /// The component at `ticks`, clamped to the range upstream's `tick` can reach.
    pub fn from_ticks(ticks: i64) -> Self {
        Self {
            ticks: ticks.clamp(0, CALCIFICATION_START_TICKS + CALCIFICATION_DURATION),
        }
    }

    /// The saved tick count.
    pub fn ticks(self) -> i64 {
        self.ticks
    }

    /// `tick`: one more tick on plain water, never past the floor.
    pub fn advance(&mut self) {
        self.ticks = (self.ticks + 1).min(CALCIFICATION_START_TICKS + CALCIFICATION_DURATION);
    }

    /// `reset`: what an axe does to the boiler.
    pub fn reset(&mut self) {
        self.ticks = 0;
    }

    /// `getCalcification`: 0 during the first three hours, then the fraction of the second three.
    pub fn ratio(self) -> f32 {
        if self.ticks <= CALCIFICATION_START_TICKS {
            return 0.0;
        }
        let past = (self.ticks - CALCIFICATION_START_TICKS) as f32;
        (past / CALCIFICATION_DURATION as f32).clamp(0.0, 1.0)
    }

    /// `getEfficiency`: 1 until the start, then a straight line down to [`MINIMUM_EFFICIENCY`].
    pub fn efficiency(self) -> f32 {
        if self.ticks <= CALCIFICATION_START_TICKS {
            return 1.0;
        }
        let range = 1.0 - MINIMUM_EFFICIENCY;
        MINIMUM_EFFICIENCY + range * (1.0 - self.ratio())
    }
}

/// What one tick of a boiler decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BoilerTick {
    /// Steam the tick's efficiency asked for, in millibuckets.
    pub produced_mb: i32,
    /// Steam that actually entered the output tank.
    pub inserted_mb: i32,
    /// Water the tick spent, in millibuckets.
    pub water_used_mb: i32,
    /// Whether the boiler ran (it had water and usable sunlight).
    pub active: bool,
    /// Whether this tick counted towards calcification.
    pub calcified: bool,
}

/// The boiler's own state: how calcified it is, and the fractional steam its water has earned but
/// the tank had no room for (`SteamProductionComponent`'s `steamBuffer`, saved by fluid id).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Boiler {
    /// The saved `calcification_ticks`.
    pub calcification_ticks: i64,
    /// Millibuckets of steam owed to the boiler, not yet in the tank.
    pub steam_buffer: i64,
}

/// The tanks a boiler's tick reads and writes: the glue's view without the game.
pub trait BoilerPorts {
    /// What the input tank holds.
    fn water(&self) -> Water;
    /// How much of it, in millibuckets.
    fn water_amount(&self) -> i32;
    /// Takes up to `amount` millibuckets of the water, answering what it took.
    fn take_water(&mut self, amount: i32) -> i32;
    /// How much steam the output tank holds.
    fn steam(&self) -> i32;
    /// How much steam the output tank can still take.
    fn steam_room(&self) -> i32;
    /// Puts up to `amount` millibuckets of steam in the output tank, answering how many went in.
    fn put_steam(&mut self, amount: i32) -> i32;
}

/// What `/extended_industrialization info` prints for a boiler.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoilerStatus {
    /// What the input tank holds.
    pub water: Water,
    /// How much water, in millibuckets.
    pub water_mb: i32,
    /// How much steam, in millibuckets.
    pub steam_mb: i32,
    /// The output tank's capacity, in millibuckets.
    pub capacity_mb: i32,
    /// Steam a tick this light and this calcification give, in millibuckets.
    pub rate_mb: i32,
    /// The calcification component.
    pub calcification: Calcification,
    /// What the sky is.
    pub sun: Sun,
    /// Whether the boiler has water and usable sunlight.
    pub active: bool,
}

impl Boiler {
    /// A fresh boiler: no calcification, no steam owed.
    pub fn new() -> Self {
        Self::default()
    }

    /// The boiler a saved compound describes; a tampered count is clamped to the range upstream
    /// can reach and a negative buffer to zero.
    pub fn from_saved(calcification_ticks: i64, steam_buffer: i64) -> Self {
        Self {
            calcification_ticks: Calcification::from_ticks(calcification_ticks).ticks(),
            steam_buffer: steam_buffer.max(0),
        }
    }

    /// The calcification component this boiler's ticks describe.
    pub fn calcification(&self) -> Calcification {
        Calcification::from_ticks(self.calcification_ticks)
    }

    /// `SolarBoilerCalcificationComponent.reset`: what a player's axe does to the boiler.
    pub fn reset_calcification(&mut self) {
        self.calcification_ticks = 0;
    }

    /// The steam a tick's rate asks for, in millibuckets: `(long) (maxEuProduction *
    /// getEfficiency(true))`, the java truncating the float as this does.
    pub fn rate_mb(&self, sun: Sun, tier: BoilerTier) -> i32 {
        let efficiency = sun.efficiency() * self.calcification().efficiency();
        let rate = (tier.eu_per_tick() as f32 * efficiency) as i64;
        i32::try_from(rate.max(0)).unwrap_or(i32::MAX)
    }

    /// What the readout says now.
    pub fn status(
        &self,
        sun: Sun,
        water: Water,
        water_mb: i32,
        steam_mb: i32,
        tier: BoilerTier,
    ) -> BoilerStatus {
        BoilerStatus {
            water,
            water_mb,
            steam_mb,
            capacity_mb: tier.tank_capacity_mb(),
            rate_mb: self.rate_mb(sun, tier),
            calcification: self.calcification(),
            sun,
            active: sun.can_operate() && water != Water::None && water_mb > 0,
        }
    }

    /// `SolarBoilerMachineBlockEntity.tick` and `SteamProductionComponent.tryMakeSteam` for one
    /// tick: in usable sunlight with water, the day's and the calcification's efficiency make
    /// steam; plain water calcifies the boiler, distilled water does not.
    pub fn tick(&mut self, ports: &mut dyn BoilerPorts, sun: Sun, tier: BoilerTier) -> BoilerTick {
        let mut tick = BoilerTick::default();
        let water = ports.water();
        // `tryMakeSteam` answers blank with no water, and the caller marks the boiler inactive;
        // `canOperate` is the sun's own day/sky/weather answer.
        if !sun.can_operate() || water == Water::None || ports.water_amount() <= 0 {
            return tick;
        }
        tick.active = true;
        tick.produced_mb = self.rate_mb(sun, tier);
        let room = i64::from(ports.steam_room().max(0));
        // The simulation `tryMakeSteam` runs first: how much of the rate the tank would take.
        let simulated = i64::from(tick.produced_mb).min(room);
        if simulated > 0 {
            // `(steamProducedSimulation - buffer + waterToSteam - 1) / waterToSteam`, java's
            // truncating division included, then clamped by what the tank holds.
            let owed = simulated - self.steam_buffer;
            let need = ((owed + WATER_TO_STEAM - 1) / WATER_TO_STEAM).max(0);
            let available = i64::from(ports.water_amount().max(0));
            let used = ports.take_water(i32::try_from(need.min(available)).unwrap_or(i32::MAX));
            tick.water_used_mb = used;
            self.steam_buffer += i64::from(used) * WATER_TO_STEAM;
            let amount = i64::from(tick.produced_mb).min(self.steam_buffer).min(room);
            let inserted = ports.put_steam(i32::try_from(amount).unwrap_or(i32::MAX));
            self.steam_buffer -= i64::from(inserted);
            tick.inserted_mb = inserted;
        }
        // The caller's own rule: `!waterFluid.isOf(DISTILLED_WATER)` ticks the component, whether
        // or not the tank had room for the steam.
        if water == Water::Plain {
            let mut calcification = self.calcification();
            calcification.advance();
            self.calcification_ticks = calcification.ticks();
            tick.calcified = true;
        }
        tick
    }
}

// ---------------------------------------------------------------------------
// The electric honey extractor (slice 6)
// ---------------------------------------------------------------------------

/// The electric honey extractor's block id (`EIMachines.java`, `ElectricFluidHarvestingMachineBlockEntity`).
pub const EXTRACTOR_ID: &str = "extended_industrialization:electric_honey_extractor";
/// The extractor's energy buffer: `new EnergyComponent(this, 3200)` EU for LV, in FE.
pub const EXTRACTOR_CAPACITY_FE: i32 = 32_000;
/// The extractor's one tank: `32 * FluidType.BUCKET_VOLUME`, locked to honey output.
pub const EXTRACTOR_TANK_MB: i32 = 32_000;
/// EU the electric extractor consumes a pumping tick (its `euCost` in `EIMachines`).
pub const EXTRACTOR_EU_PER_TICK: i32 = 4;
/// Ticks of pumping between harvests (`HoneyExtractorBehavior.ELECTRIC`: 100).
pub const EXTRACTOR_PUMPING_TICKS: i32 = 100;
/// Millibuckets per harvest: `(long) outputMultiplier * BUCKET_VOLUME / 5` with the electric
/// multiplier 2, so 2 × 1,000 / 5 = 400 mB a honey level.
pub const EXTRACTOR_OUTPUT_MB: i32 = 400;
/// The blocks whose block entity is a `BeehiveBlockEntity`; the extractor reads the one in
/// front of it.
pub const BEEHIVE_IDS: &[&str] = &["minecraft:beehive", "minecraft:bee_nest"];

/// The position a machine at `pos` facing `facing` touches: upstream's
/// `machine.getBlockPos().relative(machine.orientation.facingDirection)`. A vertical or
/// unknown facing touches no hive.
pub fn hive_pos(pos: [i32; 3], facing: &str) -> Option<[i32; 3]> {
    let step = match facing {
        "north" => [0, 0, -1],
        "south" => [0, 0, 1],
        "west" => [-1, 0, 0],
        "east" => [1, 0, 0],
        _ => return None,
    };
    Some([pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]])
}

/// What the extractor's tick reads and writes outside its own state: the hive in front and
/// the honey tank.
pub trait ExtractorPorts {
    /// The hive's `honey_level`, or `None` when no beehive block entity is in front.
    fn hive_level(&self) -> Option<i32>;
    /// Sets the hive's `honey_level`, answering whether the hive took it.
    fn set_hive_level(&mut self, level: i32) -> bool;
    /// How much more honey the tank can take, without changing it.
    fn honey_room(&self) -> i32;
    /// Puts up to `amount` millibuckets of honey in the tank, answering how many went in.
    fn put_honey(&mut self, amount: i32) -> i32;
}

/// What one extractor tick decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExtractorTick {
    /// EU the tick consumed from the buffer.
    pub energy_used_eu: i64,
    /// Whether the extractor paid for this tick.
    pub active: bool,
    /// Whether this tick harvested a honey level.
    pub harvested: bool,
    /// Honey the harvest put in the tank.
    pub collected_mb: i32,
}

/// What `/extended_industrialization info` prints for an extractor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtractorStatus {
    /// Stored FE.
    pub energy: i32,
    /// Stored FE in EU.
    pub eu: i32,
    /// The buffer's capacity in FE.
    pub capacity_fe: i32,
    /// Pumping ticks banked toward the next harvest.
    pub pumping_ticks: i32,
    /// Honey in the tank.
    pub honey_mb: i32,
    /// The hive in front and its level, if there is one.
    pub hive_level: Option<i32>,
    /// Whether a hive is in front and the buffer can pay a tick.
    pub active: bool,
}

/// The electric honey extractor's state: its buffer and the pumping ticks banked toward the
/// next harvest (`pumpingTicks`, saved upstream). The tank and the hive belong to the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Extractor {
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// Ticks paid toward the next harvest.
    pub pumping_ticks: i32,
}

impl Extractor {
    /// The extractor a saved compound describes, clamped to what upstream can reach.
    pub fn from_saved(energy: i32, pumping_ticks: i32) -> Self {
        Self {
            energy: energy.clamp(0, EXTRACTOR_CAPACITY_FE),
            pumping_ticks: pumping_ticks.clamp(0, EXTRACTOR_PUMPING_TICKS - 1),
        }
    }

    /// Takes up to `amount` FE into the buffer, answering how many it took.
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, EXTRACTOR_CAPACITY_FE - self.energy);
        self.energy += taken;
        taken
    }

    /// What the readout says now.
    pub fn status(&self, honey_mb: i32, hive_level: Option<i32>) -> ExtractorStatus {
        ExtractorStatus {
            energy: self.energy,
            eu: self.energy / FE_PER_EU,
            capacity_fe: EXTRACTOR_CAPACITY_FE,
            pumping_ticks: self.pumping_ticks,
            honey_mb: honey_mb.max(0),
            hive_level,
            active: hive_level.is_some() && self.energy >= FE_PER_EU,
        }
    }

    /// `FluidHarvestingMachineBlockEntity.tick` with `HoneyExtractorBehavior`: with a hive in
    /// front, pay 4 EU a tick; every 100 paid ticks, take one honey level for 400 mB — but
    /// only when the whole amount fits. Upstream's `operate` drops the level before measuring
    /// the room, so a full tank eats the level for nothing; that defect is fixed here (see
    /// notes.md): no room for the whole harvest, no level taken.
    pub fn tick(&mut self, ports: &mut dyn ExtractorPorts) -> ExtractorTick {
        let mut tick = ExtractorTick::default();
        let Some(level) = ports.hive_level() else {
            return tick;
        };
        let moved_eu = i64::from(EXTRACTOR_EU_PER_TICK.min(self.energy / FE_PER_EU)).max(0);
        if moved_eu == 0 {
            return tick;
        }
        self.energy -= i32::try_from(moved_eu * i64::from(FE_PER_EU)).unwrap_or(0);
        tick.energy_used_eu = moved_eu;
        tick.active = true;
        self.pumping_ticks += 1;
        if self.pumping_ticks >= EXTRACTOR_PUMPING_TICKS {
            self.pumping_ticks = 0;
            if level > 0 && ports.honey_room() >= EXTRACTOR_OUTPUT_MB {
                let taken = ports.set_hive_level(level - 1);
                let collected = ports.put_honey(EXTRACTOR_OUTPUT_MB);
                tick.collected_mb = collected;
                tick.harvested = taken && collected >= EXTRACTOR_OUTPUT_MB;
            }
        }
        tick
    }
}

// ---------------------------------------------------------------------------
// The steel honey extractor (slice 7)
// ---------------------------------------------------------------------------

/// The steel honey extractor's block id (`EIMachines.java`, `SteamFluidHarvestingMachineBlockEntity`).
pub const STEEL_EXTRACTOR_ID: &str = "extended_industrialization:steel_honey_extractor";
/// One steel-extractor tank: `16 * FluidType.BUCKET_VOLUME`, for the steam input and the honey
/// output alike (the `capacity` both locked slots are built with).
pub const STEEL_EXTRACTOR_TANK_MB: i32 = 16_000;
/// Millibuckets of steam the steel extractor consumes a pumping tick: its `euCost` is 2 EU, and
/// 1 mB of steam is 1 EU in Modern Industrialization, so the tank loses 2 mB a tick.
pub const STEEL_EXTRACTOR_STEAM_PER_TICK: i32 = 2;
/// Ticks of pumping between harvests (`HoneyExtractorBehavior.STEEL`: 100, the same as electric).
pub const STEEL_EXTRACTOR_PUMPING_TICKS: i32 = 100;
/// Millibuckets per harvest: `(long) outputMultiplier * BUCKET_VOLUME / 5` with the steel
/// multiplier 1, so 1 × 1,000 / 5 = 200 mB a honey level.
pub const STEEL_EXTRACTOR_OUTPUT_MB: i32 = 200;

/// What the steel extractor's tick reads and writes outside its own state: the hive in front,
/// the steam input tank and the honey tank.
pub trait SteamExtractorPorts {
    /// The hive's `honey_level`, or `None` when no beehive block entity is in front.
    fn hive_level(&self) -> Option<i32>;
    /// Sets the hive's `honey_level`, answering whether the hive took it.
    fn set_hive_level(&mut self, level: i32) -> bool;
    /// How much steam the input tank holds.
    fn steam_amount(&self) -> i32;
    /// Takes up to `amount` millibuckets of steam out of the input tank, answering how much.
    fn take_steam(&mut self, amount: i32) -> i32;
    /// How much more honey the output tank can take, without changing it.
    fn honey_room(&self) -> i32;
    /// Puts up to `amount` millibuckets of honey in the output tank, answering how many went in.
    fn put_honey(&mut self, amount: i32) -> i32;
}

/// What one steel-extractor tick decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SteamExtractorTick {
    /// Millibuckets of steam the tick consumed from the input tank.
    pub steam_used_mb: i32,
    /// Whether the extractor paid for this tick.
    pub active: bool,
    /// Whether this tick harvested a honey level.
    pub harvested: bool,
    /// Honey the harvest put in the tank.
    pub collected_mb: i32,
}

/// What `/extended_industrialization info` prints for a steel extractor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteamExtractorStatus {
    /// Steam in the input tank.
    pub steam_mb: i32,
    /// Honey in the output tank.
    pub honey_mb: i32,
    /// Pumping ticks banked toward the next harvest.
    pub pumping_ticks: i32,
    /// The hive in front and its level, if there is one.
    pub hive_level: Option<i32>,
    /// Whether a hive is in front and the input tank can pay a tick.
    pub active: bool,
}

/// The steel honey extractor's state: the pumping ticks banked toward the next harvest
/// (`pumpingTicks`, saved upstream). The tanks and the hive belong to the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SteamExtractor {
    /// Ticks paid toward the next harvest.
    pub pumping_ticks: i32,
}

impl SteamExtractor {
    /// The extractor a saved compound describes, clamped to what upstream can reach.
    pub fn from_saved(pumping_ticks: i32) -> Self {
        Self {
            pumping_ticks: pumping_ticks.clamp(0, STEEL_EXTRACTOR_PUMPING_TICKS - 1),
        }
    }

    /// What the readout says now.
    pub fn status(
        &self,
        steam_mb: i32,
        honey_mb: i32,
        hive_level: Option<i32>,
    ) -> SteamExtractorStatus {
        SteamExtractorStatus {
            steam_mb: steam_mb.max(0),
            honey_mb: honey_mb.max(0),
            pumping_ticks: self.pumping_ticks,
            hive_level,
            active: hive_level.is_some() && steam_mb > 0,
        }
    }

    /// `FluidHarvestingMachineBlockEntity.tick` with `HoneyExtractorBehavior.STEEL` and the steam
    /// consumer: with a hive in front, pay 2 mB of steam a tick; every 100 paid ticks, take one
    /// honey level for 200 mB — but only when the whole amount fits, the slice-6 fix carried over
    /// (upstream's `operate` drops the level before measuring the room).
    pub fn tick(&mut self, ports: &mut dyn SteamExtractorPorts) -> SteamExtractorTick {
        let mut tick = SteamExtractorTick::default();
        let Some(level) = ports.hive_level() else {
            return tick;
        };
        let moved = ports.take_steam(STEEL_EXTRACTOR_STEAM_PER_TICK).max(0);
        if moved == 0 {
            return tick;
        }
        tick.steam_used_mb = moved;
        tick.active = true;
        self.pumping_ticks += 1;
        if self.pumping_ticks >= STEEL_EXTRACTOR_PUMPING_TICKS {
            self.pumping_ticks = 0;
            if level > 0 && ports.honey_room() >= STEEL_EXTRACTOR_OUTPUT_MB {
                let taken = ports.set_hive_level(level - 1);
                let collected = ports.put_honey(STEEL_EXTRACTOR_OUTPUT_MB);
                tick.collected_mb = collected;
                tick.harvested = taken && collected >= STEEL_EXTRACTOR_OUTPUT_MB;
            }
        }
        tick
    }
}

// ---------------------------------------------------------------------------
// The waste collectors (slice 10)
// ---------------------------------------------------------------------------

/// The electric waste collector's energy buffer: `new EnergyComponent(this, 3200)` EU for LV,
/// in FE (the harvesting machines' shared buffer, slices 6–7).
pub const WASTE_BUFFER_FE: i32 = 32_000;
/// Ticks of pumping between harvests (`WasteCollectorBehavior`: `15 * 20`, every tier).
pub const WASTE_PUMPING_TICKS: i32 = 300;
/// Millibuckets of manure one animal gives a harvest (`MANURE_PER_ANIMAL`), before the tier's
/// output multiplier.
pub const WASTE_MANURE_PER_ANIMAL_MB: i32 = 500;
/// The most animals one harvest counts (`MAX_ANIMALS`): a herd pays like a single animal.
pub const WASTE_MAX_ANIMALS: i32 = 1;

/// The waste collectors' three tiers (`EIMachines.java:335-365`): the bronze and steel steam
/// machines (`SteamFluidHarvestingMachineBlockEntity`, euCost 1 and 2, both tanks 8 and 16
/// buckets) and the electric LV twin (euCost 4 EU, one 32-bucket manure tank behind the LV
/// buffer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasteTier {
    /// `bronze_waste_collector`: steam at 1 EU a tick, multiplier 1.
    Bronze,
    /// `steel_waste_collector`: steam at 2 EU a tick, multiplier 2.
    Steel,
    /// `electric_waste_collector`: 4 EU of FE a tick, multiplier 4.
    Electric,
}

impl WasteTier {
    /// Every tier, in registration order.
    pub const ALL: [Self; 3] = [Self::Bronze, Self::Steel, Self::Electric];

    /// The tier with this block id, if one of the three collectors carries it.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.id() == id)
    }

    /// The block id (`EIMachines.java`).
    pub const fn id(self) -> &'static str {
        match self {
            Self::Bronze => "extended_industrialization:bronze_waste_collector",
            Self::Steel => "extended_industrialization:steel_waste_collector",
            Self::Electric => "extended_industrialization:electric_waste_collector",
        }
    }

    /// Whether the tier pays in steam millibuckets out of its input tank (`bronze`/`steel`)
    /// rather than FE out of a buffer (`electric`).
    pub const fn is_steam(self) -> bool {
        matches!(self, Self::Bronze | Self::Steel)
    }

    /// EU the collector consumes a pumping tick: the machine's `euCost` (1, 2 and 4). On a
    /// steam tier 1 EU is 1 mB of steam; on the electric tier it is 10 FE.
    pub const fn eu_per_tick(self) -> i32 {
        match self {
            Self::Bronze => 1,
            Self::Steel => 2,
            Self::Electric => 4,
        }
    }

    /// The behaviour's output multiplier (`WasteCollectorBehavior.BRONZE/STEEL/ELECTRIC`).
    const fn multiplier(self) -> i32 {
        match self {
            Self::Bronze => 1,
            Self::Steel => 2,
            Self::Electric => 4,
        }
    }

    /// Paid pumping ticks between harvests: `15 * 20` on every tier.
    pub const fn pumping_ticks(self) -> i32 {
        WASTE_PUMPING_TICKS
    }

    /// Millibuckets of manure one harvest puts in the tank with one animal counted:
    /// `multiplier * MANURE_PER_ANIMAL * 1`, so 500, 1,000 and 2,000 mB.
    pub const fn output_mb(self) -> i32 {
        self.multiplier() * WASTE_MANURE_PER_ANIMAL_MB * WASTE_MAX_ANIMALS
    }

    /// One tank's size: the builder's `capacity` (8, 16 and 32 buckets), which a steam tier
    /// builds both of its locked slots with and the electric tier its one manure slot.
    pub const fn tank_capacity_mb(self) -> i32 {
        match self {
            Self::Bronze => 8_000,
            Self::Steel => 16_000,
            Self::Electric => 32_000,
        }
    }

    /// The tier's tank capacities in slot order: steam input then manure output on a steam
    /// tier, the manure output alone on the electric tier.
    pub const fn tank_capacities(self) -> &'static [i32] {
        match self {
            Self::Bronze => &[8_000, 8_000],
            Self::Steel => &[16_000, 16_000],
            Self::Electric => &[32_000],
        }
    }

    /// The locked steam input slot, ahead of the manure tank on a steam tier
    /// (`lockedInputSlot(capacity, steam)` first, as MI orders its fluid inputs).
    pub const fn steam_tank(self) -> Option<usize> {
        match self {
            Self::Bronze | Self::Steel => Some(0),
            Self::Electric => None,
        }
    }

    /// The manure output slot: behind the steam slot on a steam tier, the only tank on the
    /// electric tier.
    pub const fn out_tank(self) -> usize {
        match self {
            Self::Bronze | Self::Steel => 1,
            Self::Electric => 0,
        }
    }
}

/// The area a collector at `pos` counts animals in, as `(min, max)` for an entity query:
/// `WasteCollectorBehavior.countAnimalsInArea` builds the box over the machine's own column
/// (`range` 0 on every tier) from one above the machine to three above its top — `minY + 1`
/// to `maxY + 3`, where the block box's `maxY` is `pos.y + 1`. An animal standing on the
/// collector is the one it works.
pub fn waste_area(pos: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    (
        [f64::from(pos[0]), f64::from(pos[1] + 1), f64::from(pos[2])],
        [
            f64::from(pos[0] + 1),
            f64::from(pos[1] + 4),
            f64::from(pos[2] + 1),
        ],
    )
}

/// What the electric collector's tick reads and writes outside its own state: the animals
/// over it and the manure tank.
pub trait WastePorts {
    /// Animals in the area (`countAnimalsInArea`); the tick caps the count at
    /// [`WASTE_MAX_ANIMALS`], as upstream's `canOperate` does.
    fn animals_found(&self) -> i32;
    /// How much more manure the output tank can take, without changing it.
    fn manure_room(&self) -> i32;
    /// Puts up to `amount` millibuckets of manure in the tank, answering how many went in.
    fn put_manure(&mut self, amount: i32) -> i32;
}

/// What one electric waste-collector tick decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WasteTick {
    /// EU the tick consumed from the buffer.
    pub energy_used_eu: i64,
    /// Whether the collector paid for this tick.
    pub active: bool,
    /// Whether this tick harvested manure.
    pub harvested: bool,
    /// Manure the harvest put in the tank.
    pub collected_mb: i32,
}

/// What `/extended_industrialization info` prints for an electric waste collector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasteStatus {
    /// Stored FE.
    pub energy: i32,
    /// Stored FE in EU.
    pub eu: i32,
    /// The buffer's capacity in FE.
    pub capacity_fe: i32,
    /// Pumping ticks banked toward the next harvest.
    pub pumping_ticks: i32,
    /// Paid pumping ticks between harvests.
    pub pumping_total: i32,
    /// Manure in the output tank.
    pub manure_mb: i32,
    /// Animals counted, capped at [`WASTE_MAX_ANIMALS`] as upstream's `canOperate` caps it.
    pub animals_found: i32,
    /// Whether an animal is over it and the buffer can pay a tick.
    pub active: bool,
}

/// The electric waste collector's state: its buffer and the pumping ticks banked toward the
/// next harvest (`pumpingTicks`, saved upstream). The tank and the animals belong to the
/// world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WasteCollector {
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// Ticks paid toward the next harvest.
    pub pumping_ticks: i32,
}

impl WasteCollector {
    /// The collector a saved compound describes, clamped to what upstream can reach.
    pub fn from_saved(energy: i32, pumping_ticks: i32) -> Self {
        Self {
            energy: energy.clamp(0, WASTE_BUFFER_FE),
            pumping_ticks: pumping_ticks.clamp(0, WASTE_PUMPING_TICKS - 1),
        }
    }

    /// Takes up to `amount` FE into the buffer, answering how many it took.
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, WASTE_BUFFER_FE - self.energy);
        self.energy += taken;
        taken
    }

    /// What the readout says now.
    pub fn status(&self, manure_mb: i32, animals_found: i32) -> WasteStatus {
        let animals_found = animals_found.clamp(0, WASTE_MAX_ANIMALS);
        WasteStatus {
            energy: self.energy,
            eu: self.energy / FE_PER_EU,
            capacity_fe: WASTE_BUFFER_FE,
            pumping_ticks: self.pumping_ticks,
            pumping_total: WASTE_PUMPING_TICKS,
            manure_mb: manure_mb.max(0),
            animals_found,
            active: animals_found > 0 && self.energy >= FE_PER_EU,
        }
    }

    /// `FluidHarvestingMachineBlockEntity.tick` with `WasteCollectorBehavior.ELECTRIC`: with
    /// an animal over it, pay 4 EU a tick; every 300 paid ticks put
    /// `min(4 * 500 * animals, remaining space)` of manure in the tank — one animal counted,
    /// as upstream's `canOperate` caps the count at `MAX_ANIMALS`.
    pub fn tick(&mut self, ports: &mut dyn WastePorts) -> WasteTick {
        let mut tick = WasteTick::default();
        if ports.animals_found().min(WASTE_MAX_ANIMALS) <= 0 {
            return tick;
        }
        let moved_eu = i64::from(WasteTier::Electric.eu_per_tick())
            .min(i64::from(self.energy / FE_PER_EU))
            .max(0);
        if moved_eu == 0 {
            return tick;
        }
        self.energy -= i32::try_from(moved_eu * i64::from(FE_PER_EU)).unwrap_or(0);
        tick.energy_used_eu = moved_eu;
        tick.active = true;
        self.pumping_ticks += 1;
        if self.pumping_ticks >= WASTE_PUMPING_TICKS {
            self.pumping_ticks = 0;
            let collected = ports.put_manure(WasteTier::Electric.output_mb());
            tick.collected_mb = collected;
            tick.harvested = collected > 0;
        }
        tick
    }
}

/// What a steam waste collector's tick reads and writes outside its own state: the animals
/// over it, the steam input tank and the manure tank.
pub trait SteamWastePorts {
    /// Animals in the area (`countAnimalsInArea`), capped by the tick at
    /// [`WASTE_MAX_ANIMALS`].
    fn animals_found(&self) -> i32;
    /// How much steam the input tank holds.
    fn steam_amount(&self) -> i32;
    /// Takes up to `amount` millibuckets of steam out of the input tank, answering how much.
    fn take_steam(&mut self, amount: i32) -> i32;
    /// How much more manure the output tank can take, without changing it.
    fn manure_room(&self) -> i32;
    /// Puts up to `amount` millibuckets of manure in the output tank, answering how many went
    /// in.
    fn put_manure(&mut self, amount: i32) -> i32;
}

/// What one steam waste-collector tick decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SteamWasteTick {
    /// Millibuckets of steam the tick consumed from the input tank.
    pub steam_used_mb: i32,
    /// Whether the collector paid for this tick.
    pub active: bool,
    /// Whether this tick harvested manure.
    pub harvested: bool,
    /// Manure the harvest put in the tank.
    pub collected_mb: i32,
}

/// What `/extended_industrialization info` prints for a steam waste collector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteamWasteStatus {
    /// Steam in the input tank.
    pub steam_mb: i32,
    /// The steam tank's capacity.
    pub steam_capacity_mb: i32,
    /// Manure in the output tank.
    pub manure_mb: i32,
    /// The manure tank's capacity.
    pub manure_capacity_mb: i32,
    /// Pumping ticks banked toward the next harvest.
    pub pumping_ticks: i32,
    /// Paid pumping ticks between harvests.
    pub pumping_total: i32,
    /// Animals counted, capped at [`WASTE_MAX_ANIMALS`].
    pub animals_found: i32,
    /// Whether an animal is over it and the input tank can pay a tick.
    pub active: bool,
}

/// A steam waste collector's state: its tier and the pumping ticks banked toward the next
/// harvest (`pumpingTicks`, saved upstream). The tanks and the animals belong to the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteamWasteCollector {
    /// The machine's tier: its euCost, yield and tank sizes.
    pub tier: WasteTier,
    /// Ticks paid toward the next harvest.
    pub pumping_ticks: i32,
}

impl SteamWasteCollector {
    /// The collector a saved compound describes, clamped to what upstream can reach.
    pub fn from_saved(tier: WasteTier, pumping_ticks: i32) -> Self {
        Self {
            tier,
            pumping_ticks: pumping_ticks.clamp(0, WASTE_PUMPING_TICKS - 1),
        }
    }

    /// What the readout says now.
    pub fn status(&self, steam_mb: i32, manure_mb: i32, animals_found: i32) -> SteamWasteStatus {
        let animals_found = animals_found.clamp(0, WASTE_MAX_ANIMALS);
        SteamWasteStatus {
            steam_mb: steam_mb.max(0),
            steam_capacity_mb: self.tier.tank_capacity_mb(),
            manure_mb: manure_mb.max(0),
            manure_capacity_mb: self.tier.tank_capacity_mb(),
            pumping_ticks: self.pumping_ticks,
            pumping_total: WASTE_PUMPING_TICKS,
            animals_found,
            active: animals_found > 0 && steam_mb > 0,
        }
    }

    /// `FluidHarvestingMachineBlockEntity.tick` with `WasteCollectorBehavior` and the steam
    /// consumer: with an animal over it, pay the tier's `euCost` millibuckets of steam a
    /// tick; every 300 paid ticks put the tier's yield of manure in the output tank, capped
    /// by the room left, one animal counted.
    pub fn tick(&mut self, ports: &mut dyn SteamWastePorts) -> SteamWasteTick {
        let mut tick = SteamWasteTick::default();
        if ports.animals_found().min(WASTE_MAX_ANIMALS) <= 0 {
            return tick;
        }
        let moved = ports.take_steam(self.tier.eu_per_tick()).max(0);
        if moved == 0 {
            return tick;
        }
        tick.steam_used_mb = moved;
        tick.active = true;
        self.pumping_ticks += 1;
        if self.pumping_ticks >= WASTE_PUMPING_TICKS {
            self.pumping_ticks = 0;
            let collected = ports.put_manure(self.tier.output_mb());
            tick.collected_mb = collected;
            tick.harvested = collected > 0;
        }
        tick
    }
}

// ---------------------------------------------------------------------------
// The farmers (slice 11)
// ---------------------------------------------------------------------------

/// The electric farmer's energy buffer: one LV energy hatch's store (`new
/// EnergyComponent(this, 3200)` EU on an LV hatch), in FE. Upstream sums its matched energy
/// hatches; this port declares the controller's own buffer instead (see `notes.md`).
pub const FARMER_BUFFER_FE: i32 = 32_000;
/// One farmer tank: 16 buckets. Upstream's fluid comes from fluid hatches in the shape's
/// pipe layer; this port declares the steam and water tanks on the controller (see
/// `notes.md`), at the 16-bucket size the steam machines here use.
pub const FARMER_TANK_MB: i32 = 16_000;
/// The process tick wraps here (`FarmerComponent.tick`: `60 * 20`).
pub const FARMER_PROCESS_WRAP: i32 = 1200;

/// The farmers' two tiers (`EIMachines.java:130-137`): the steam farmer on bronze plated
/// bricks (`SteamFarmerBlockEntity`, baseEuCost 32, two shapes) and the electric farmer on
/// steel machine casing (`ElectricFarmerBlockEntity`, baseEuCost 64, four shapes). Both are
/// `FarmerBlockEntity` multiblocks over a dirt disc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmerTier {
    /// `steam_farmer`: 32 EU/t paid in millibuckets of steam out of a fluid input.
    Steam,
    /// `electric_farmer`: 64 EU/t paid out of its energy hatches' buffers.
    Electric,
}

impl FarmerTier {
    /// Every tier, in registration order.
    pub const ALL: [Self; 2] = [Self::Steam, Self::Electric];

    /// The tier with this block id, if one of the two farmers carries it.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.id() == id)
    }

    /// The block id (`EIMachines.java:130-137`).
    pub const fn id(self) -> &'static str {
        match self {
            Self::Steam => "extended_industrialization:steam_farmer",
            Self::Electric => "extended_industrialization:electric_farmer",
        }
    }

    /// Whether the tier pays in steam millibuckets (`SteamFarmerBlockEntity.consumeEu`
    /// draws out of the fluid inputs, 1 mB of steam = 1 EU) rather than FE.
    pub const fn is_steam(self) -> bool {
        matches!(self, Self::Steam)
    }

    /// EU the farmer consumes a tick while its shape holds: the `baseEuCost` (32 steam,
    /// 64 electric; the guide states both).
    pub const fn eu_per_tick(self) -> i32 {
        match self {
            Self::Steam => 32,
            Self::Electric => 64,
        }
    }

    /// Ticks between harvesting runs (`FarmerProcessRates`: steam `HARVESTING (1, 2 * 20)`,
    /// electric `(Integer.MAX_VALUE, 5)`).
    pub const fn harvest_interval(self) -> i32 {
        match self {
            Self::Steam => 40,
            Self::Electric => 5,
        }
    }

    /// Ticks between planting runs (steam `PLANTING (1, 10)`, electric `(1, 5)`).
    pub const fn planting_interval(self) -> i32 {
        match self {
            Self::Steam => 10,
            Self::Electric => 5,
        }
    }

    /// Harvesting operations one run may do: 1 on steam, unbounded (`Integer.MAX_VALUE`)
    /// on electric.
    const fn max_harvest_ops(self) -> i32 {
        match self {
            Self::Steam => 1,
            Self::Electric => i32::MAX,
        }
    }

    /// EU one harvesting interval costs: 32 x 40 = 1,280 on steam, 64 x 5 = 320 on electric.
    pub const fn harvest_cycle_eu(self) -> i32 {
        self.eu_per_tick() * self.harvest_interval()
    }

    /// How many shapes the tier registers (the `ShapeWrapper` sizes): 2 and 4.
    pub const fn shape_count(self) -> usize {
        match self {
            Self::Steam => 2,
            Self::Electric => 4,
        }
    }

    /// The shape index this port's controller is built to: the smallest (index 0). Upstream
    /// cycles shapes in its GUI (`ShapeSelection`); there is no GUI here (see `notes.md`).
    pub const fn shape_index(self) -> usize {
        0
    }

    /// The tower's base casing block: MI's `bronze_plated_bricks` on steam and
    /// `steel_machine_casing` on electric (`SteamFarmerBlockEntity`/`ElectricFarmerBlockEntity`
    /// `withCasing`), declared in this package's own namespace because a package may only own
    /// its own (see `notes.md`).
    pub const fn base_block(self) -> &'static str {
        match self {
            Self::Steam => "extended_industrialization:bronze_plated_bricks",
            Self::Electric => "extended_industrialization:steel_machine_casing",
        }
    }

    /// The tower's pipe casing block (the middle layers, where hatches sit upstream):
    /// `bronze_machine_casing_pipe` and `steel_machine_casing_pipe`.
    pub const fn pipe_block(self) -> &'static str {
        match self {
            Self::Steam => "extended_industrialization:bronze_machine_casing_pipe",
            Self::Electric => "extended_industrialization:steel_machine_casing_pipe",
        }
    }

    /// The tier's tank capacities in slot order: the locked steam input ahead of the water
    /// input on steam (`SteamHelper.consumeSteamEu` draws from the fluid inputs; the farmer
    /// also drinks water to hydrate), the water input alone on electric.
    pub const fn tank_capacities(self) -> &'static [i32] {
        match self {
            Self::Steam => &[FARMER_TANK_MB, FARMER_TANK_MB],
            Self::Electric => &[FARMER_TANK_MB],
        }
    }

    /// The steam input slot, ahead of the water input on the steam tier.
    pub const fn steam_tank(self) -> Option<usize> {
        match self {
            Self::Steam => Some(0),
            Self::Electric => None,
        }
    }

    /// The water input slot: behind the steam slot on steam, the only tank on electric.
    pub const fn water_tank(self) -> usize {
        match self {
            Self::Steam => 1,
            Self::Electric => 0,
        }
    }
}

/// What a shape member block is: a base-casing block (top, second and bottom tower layers),
/// a pipe-casing block (the middle layers, hatch positions upstream), or a farmer-dirt
/// block of the disc the crops stand on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmerRole {
    Base,
    Pipe,
    Dirt,
}

/// One block of a farmer shape, at its template offset from the controller
/// (`FarmerBlockEntity.ShapeWrapper.complete`'s `ShapeTemplate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FarmerMember {
    /// The template offset `(x, y, z)`; the controller itself `(0, 0, 0)` is not a member.
    pub offset: [i32; 3],
    pub role: FarmerRole,
}

/// A farmer shape: the template of `FarmerBlockEntity.ShapeWrapper.complete` for one tier
/// and size index, in template coordinates. The tower is `size + 4` layers of 3x3 (z 0..=2,
/// x -1..=1): the first, second and last layers are base casing, every layer between is
/// pipe casing (the hollow centre filled with pipe casing), and the disc at `y = -1` is
/// every `(x, z)` with `x*x + z*z` strictly below `(4.5 + 2*size)^2` truncated, outside the
/// 3x3 the tower stands on, at template `(x, -1, z + 1)`.
pub fn farmer_shape(tier: FarmerTier, size: usize) -> Vec<FarmerMember> {
    let mut members: Vec<FarmerMember> = Vec::new();
    let put = |offset: [i32; 3], role: FarmerRole, members: &mut Vec<FarmerMember>| {
        if offset == [0, 0, 0] {
            return;
        }
        if let Some(held) = members.iter_mut().find(|member| member.offset == offset) {
            held.role = role;
        } else {
            members.push(FarmerMember { offset, role });
        }
    };
    let height = size as i32 + 4;
    let mut y = 0;
    while y > -height {
        let bottom = y == -height + 1;
        let top = y == 0;
        let top_second = y == -1;
        let middle = !bottom && !top && !top_second;
        let role = if middle {
            FarmerRole::Pipe
        } else {
            FarmerRole::Base
        };
        for x in -1..=1 {
            for z in 0..=2 {
                if middle && x == 0 && z == 1 {
                    continue;
                }
                put([x, y, z], role, &mut members);
            }
        }
        if middle {
            put([0, y, 1], FarmerRole::Pipe, &mut members);
        }
        y -= 1;
    }
    for offset in farmer_dirt_offsets(tier, size) {
        put(offset, FarmerRole::Dirt, &mut members);
    }
    members
}

/// The dirt disc's template offsets, in upstream's order (x outer, z inner): the tiles the
/// farmer works, the crop of each standing one above its dirt.
pub fn farmer_dirt_offsets(tier: FarmerTier, size: usize) -> Vec<[i32; 3]> {
    let _ = tier;
    let max_distance = 4.5 + size as f64 * 2.0;
    let rounded = max_distance.ceil() as i32;
    let max_squared = (max_distance * max_distance) as i32;
    let mut offsets = Vec::new();
    for x in -rounded..=rounded {
        for z in -rounded..=rounded {
            if x.abs() <= 1 && z.abs() <= 1 {
                continue;
            }
            if x * x + z * z < max_squared {
                offsets.push([x, -1, z + 1]);
            }
        }
    }
    offsets
}

/// A template offset in the world: MI's `ShapeMatcher.toWorldPos` rotation for the
/// controller's facing (north `(-x, y, z)`, south `(x, y, -z)`, east `(-z, y, -x)`, and the
/// upstream default branch west `(z, y, x)`).
pub fn farmer_to_world(controller: [i32; 3], facing: &str, offset: [i32; 3]) -> [i32; 3] {
    let [x, y, z] = offset;
    let rotated = match facing {
        "north" => [-x, y, z],
        "south" => [x, y, -z],
        "east" => [-z, y, -x],
        _ => [z, y, x],
    };
    [
        controller[0] + rotated[0],
        controller[1] + rotated[1],
        controller[2] + rotated[2],
    ]
}

/// The world positions of a shape's dirt tiles, in upstream's tile order.
pub fn farmer_tiles(
    tier: FarmerTier,
    size: usize,
    facing: &str,
    controller: [i32; 3],
) -> Vec<[i32; 3]> {
    farmer_dirt_offsets(tier, size)
        .into_iter()
        .map(|offset| farmer_to_world(controller, facing, offset))
        .collect()
}

/// Whether a block may stand in the disc: the jar's `farmer_dirt` tag — soul sand, netherrack,
/// the vanilla dirt tag, the sand tag and nylium — read at 26.3 as the dirt-like blocks, plus
/// water, whose fluid state the upstream `DIRT` member also accepts.
pub fn is_farmer_dirt(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:dirt"
            | "minecraft:grass_block"
            | "minecraft:farmland"
            | "minecraft:coarse_dirt"
            | "minecraft:rooted_dirt"
            | "minecraft:podzol"
            | "minecraft:mycelium"
            | "minecraft:mud"
            | "minecraft:soul_sand"
            | "minecraft:soul_soil"
            | "minecraft:netherrack"
            | "minecraft:sand"
            | "minecraft:red_sand"
            | "minecraft:crimson_nylium"
            | "minecraft:warped_nylium"
            | "minecraft:water"
    )
}

/// Whether the blocks `block_at` reports complete a farmer shape: every base member is the
/// tier's base casing, every pipe member its pipe casing, and every dirt member farmer dirt.
/// A hatch in a pipe position is upstream's other way to match one; hatches are not ported
/// (see `notes.md`), so a missing pipe block breaks the shape here as anywhere.
pub fn farmer_shape_matches(
    tier: FarmerTier,
    size: usize,
    facing: &str,
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> bool {
    farmer_shape(tier, size).into_iter().all(|member| {
        let pos = farmer_to_world(controller, facing, member.offset);
        match (member.role, block_at(pos)) {
            (FarmerRole::Base, Some(id)) => id == tier.base_block(),
            (FarmerRole::Pipe, Some(id)) => id == tier.pipe_block(),
            (FarmerRole::Dirt, Some(id)) => is_farmer_dirt(&id),
            _ => false,
        }
    })
}

/// How the farmer may harvest a crop block: a tall crop column (the jar's
/// `farmer_simple_tall_crop_size` data map, cactus and sugar cane at max height 3, harvested
/// whole when taller than one block), or a bush crop at its maximum age
/// (`BushBlockHarvestable`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmerHarvestKind {
    Tall {
        /// The data map's `max_height`: the column is scanned `0..=max_height` blocks up.
        max_height: i32,
    },
    Bush,
}

/// The harvestable kind of the crop block `block_id` at `age` (the block's `age` property,
/// when it has one), if the farmer harvests it.
pub fn farmer_harvestable(block_id: &str, age: Option<i32>) -> Option<FarmerHarvestKind> {
    match block_id {
        "minecraft:cactus" | "minecraft:sugar_cane" => {
            Some(FarmerHarvestKind::Tall { max_height: 3 })
        }
        "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" if age == Some(7) => {
            Some(FarmerHarvestKind::Bush)
        }
        "minecraft:beetroot" if age == Some(3) => Some(FarmerHarvestKind::Bush),
        "minecraft:nether_wart" if age == Some(3) => Some(FarmerHarvestKind::Bush),
        "minecraft:sweet_berry_bush" if age == Some(3) => Some(FarmerHarvestKind::Bush),
        "minecraft:cocoa" if age == Some(2) => Some(FarmerHarvestKind::Bush),
        _ => None,
    }
}

/// Whether an item is low-priority output that may be discarded when the outputs are full
/// (`farmer_voidable` tag: sticks, apples and kin, saplings included).
pub fn farmer_voidable(item_id: &str) -> bool {
    matches!(
        item_id,
        "minecraft:stick"
            | "minecraft:apple"
            | "minecraft:moss_carpet"
            | "minecraft:mangrove_roots"
            | "minecraft:weeping_vines"
            | "minecraft:nether_wart_block"
            | "minecraft:warped_wart_block"
            | "minecraft:shroomlight"
            | "minecraft:oak_sapling"
            | "minecraft:spruce_sapling"
            | "minecraft:birch_sapling"
            | "minecraft:jungle_sapling"
            | "minecraft:acacia_sapling"
            | "minecraft:dark_oak_sapling"
            | "minecraft:cherry_sapling"
            | "minecraft:pale_oak_sapling"
            | "minecraft:mangrove_propagule"
    )
}

/// Whether an item may be planted: the jar's `farmer_plantable` tag (seeds and crops,
/// saplings and fungi included, wheat and beetroot removed by the tag itself), restricted
/// here to the block items this port places (see `notes.md`).
pub fn farmer_plantable(item_id: &str) -> bool {
    matches!(
        item_id,
        "minecraft:cactus"
            | "minecraft:sugar_cane"
            | "minecraft:bamboo"
            | "minecraft:crimson_fungus"
            | "minecraft:warped_fungus"
            | "minecraft:oak_sapling"
            | "minecraft:spruce_sapling"
            | "minecraft:birch_sapling"
            | "minecraft:jungle_sapling"
            | "minecraft:acacia_sapling"
            | "minecraft:dark_oak_sapling"
            | "minecraft:cherry_sapling"
            | "minecraft:pale_oak_sapling"
            | "minecraft:mangrove_propagule"
    )
}

/// Whether `item_id` can be planted on the soil block `soil_id` below the tile's crop cell
/// (`FarmerPlantable.canPlace`'s sustain check, read for the plantables above): fungi want
/// their nylium, sugar cane additionally wants water beside its soil (the glue checks the
/// neighbours), and the rest take any farmer dirt.
pub fn farmer_can_plant(item_id: &str, soil_id: &str) -> bool {
    match item_id {
        "minecraft:crimson_fungus" => soil_id == "minecraft:crimson_nylium",
        "minecraft:warped_fungus" => soil_id == "minecraft:warped_nylium",
        _ => farmer_plantable(item_id) && is_farmer_dirt(soil_id),
    }
}

/// One harvest the glue offers the tick: the blocks to break and the drops they roll (one
/// loot roll per block, upstream's `LootTableHarvestableBehavior.getDrops`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarmerHarvest {
    pub blocks: Vec<[i32; 3]>,
    pub drops: Vec<(String, u32)>,
}

/// What a farmer's tick reads and writes outside its own state: whether its shape holds,
/// its steam tank and water, the crops standing on its tiles, and its item slots.
pub trait FarmerPorts {
    /// Whether the multiblock shape currently matches (`FarmerBlockEntity.tick`'s
    /// `isShapeValid`).
    fn formed(&self) -> bool;
    /// Takes up to `amount` millibuckets of steam out of the steam input, answering how
    /// much it took (`SteamFarmerBlockEntity.consumeEu`).
    fn take_steam(&mut self, amount: i32) -> i32;
    /// The first mature crop in tile order and the drops it rolls, without breaking it
    /// (`HarvestingFarmerTask`'s scan). `None` when no tile holds a harvestable crop.
    fn mature_crop(&mut self) -> Option<FarmerHarvest>;
    /// Breaks one harvested block (`level.setBlock(pos, air)` upstream).
    fn remove_block(&mut self, pos: [i32; 3]);
    /// Whether `count` of `item` fits the output slots (`insertDrops` simulated).
    fn output_room(&self, item: &str, count: u32) -> bool;
    /// Puts up to `count` of `item` in the output slots, answering what did not fit.
    fn put_item(&mut self, item: &str, count: u32) -> u32;
    /// The plantable items in the input slots, in slot order.
    fn plantables(&self) -> Vec<String>;
    /// Takes one of `item` out of the input slots, answering whether one was there.
    fn take_plantable(&mut self, item: &str) -> bool;
    /// The crop cells standing empty (air, or a fluid's legacy block), in tile order.
    fn empty_tiles(&self) -> Vec<[i32; 3]>;
    /// Plants `item` at `pos` when it can stand there (`FarmerPlantable.plant`), answering
    /// whether it went in. The item is not consumed here.
    fn try_plant(&mut self, pos: [i32; 3], item: &str) -> bool;
}

/// What one farmer tick decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FarmerTick {
    /// EU the tick consumed (steam millibuckets on the steam tier).
    pub energy_used_eu: i64,
    /// Millibuckets of steam the tick consumed (steam tier only).
    pub steam_used_mb: i32,
    /// Whether the farmer paid for this tick.
    pub active: bool,
    /// Whether this tick harvested at least one crop.
    pub harvested: bool,
    /// Whether this tick planted a crop.
    pub planted: bool,
}

/// What `/extended_industrialization info` prints for a farmer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FarmerStatus {
    pub formed: bool,
    /// Stored FE (electric tier; 0 on steam).
    pub energy_fe: i32,
    /// Stored FE in EU.
    pub eu: i32,
    /// Steam in the steam tank (steam tier; 0 on electric).
    pub steam_mb: i32,
    /// Water in the water tank.
    pub water_mb: i32,
    /// Process ticks banked toward the next task run (`processTick`, saved upstream).
    pub process_ticks: i32,
    /// Whether the shape holds and the store can pay a tick.
    pub active: bool,
}

/// A farmer's state: its tier, its FE buffer (electric) and its process tick. The shape,
/// the tanks, the crops and the slots belong to the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Farmer {
    pub tier: FarmerTier,
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// Ticks paid toward the next task interval (`processTick`).
    pub process_ticks: i32,
}

impl Farmer {
    /// The farmer a saved compound describes, clamped to what upstream can reach.
    pub fn from_saved(tier: FarmerTier, energy: i32, process_ticks: i32) -> Self {
        Self {
            tier,
            energy: energy.clamp(0, FARMER_BUFFER_FE),
            process_ticks: process_ticks.clamp(0, FARMER_PROCESS_WRAP - 1),
        }
    }

    /// What the readout says now.
    pub fn status(&self, formed: bool, steam_mb: i32, water_mb: i32) -> FarmerStatus {
        FarmerStatus {
            formed,
            energy_fe: self.energy,
            eu: self.energy / FE_PER_EU,
            steam_mb: steam_mb.max(0),
            water_mb: water_mb.max(0),
            process_ticks: self.process_ticks,
            active: formed
                && match self.tier {
                    FarmerTier::Steam => steam_mb > 0,
                    FarmerTier::Electric => self.energy >= FE_PER_EU,
                },
        }
    }

    /// `FarmerBlockEntity.tick` with `FarmerComponent.tick`: with the shape valid, pay the
    /// tier's EU a tick (steam millibuckets out of the steam input, FE out of the buffer);
    /// only then does the process tick advance, and on its intervals the harvesting task
    /// (first) and the planting task run. Tilling is off by default upstream and its GUI
    /// toggle is not ported; hydrating and fertilizing are not ported (see `notes.md`).
    pub fn tick(&mut self, ports: &mut dyn FarmerPorts) -> FarmerTick {
        let mut tick = FarmerTick::default();
        if !ports.formed() {
            return tick;
        }
        match self.tier {
            FarmerTier::Steam => {
                let taken = ports.take_steam(self.tier.eu_per_tick()).max(0);
                if taken == 0 {
                    return tick;
                }
                tick.steam_used_mb = taken;
                tick.energy_used_eu = i64::from(taken);
            }
            FarmerTier::Electric => {
                let moved_eu = i64::from(self.tier.eu_per_tick())
                    .min(i64::from(self.energy / FE_PER_EU))
                    .max(0);
                if moved_eu == 0 {
                    return tick;
                }
                self.energy -= i32::try_from(moved_eu * i64::from(FE_PER_EU)).unwrap_or(0);
                tick.energy_used_eu = moved_eu;
            }
        }
        tick.active = true;
        self.process_ticks += 1;
        let process_tick = self.process_ticks;
        if process_tick % self.tier.harvest_interval() == 0 {
            tick.harvested = self.harvest(&mut *ports);
        }
        if process_tick % self.tier.planting_interval() == 0 {
            tick.planted = self.plant(&mut *ports);
        }
        if self.process_ticks >= FARMER_PROCESS_WRAP {
            self.process_ticks = 0;
        }
        tick
    }

    /// One harvesting run: harvest mature crops in tile order until the tier's operation
    /// limit, each only when every non-voidable drop fits the outputs (upstream simulates
    /// the insert before breaking anything).
    fn harvest(&mut self, ports: &mut dyn FarmerPorts) -> bool {
        let mut harvested = false;
        let mut operations = 0;
        while operations < self.tier.max_harvest_ops() {
            let Some(crop) = ports.mature_crop() else {
                break;
            };
            if crop.blocks.is_empty() || crop.drops.is_empty() {
                break;
            }
            let fits = crop
                .drops
                .iter()
                .filter(|(item, _)| !farmer_voidable(item))
                .all(|(item, count)| ports.output_room(item, *count));
            if !fits {
                break;
            }
            for (item, count) in &crop.drops {
                let _ = ports.put_item(item, *count);
            }
            for pos in &crop.blocks {
                ports.remove_block(*pos);
            }
            harvested = true;
            operations += 1;
        }
        harvested
    }

    /// One planting run: plant on the first empty tile a plantable input can stand on
    /// (upstream's `PlantingFarmerTask` under its default modes; with one plantable type
    /// the modes agree), taking the item from the inputs.
    fn plant(&mut self, ports: &mut dyn FarmerPorts) -> bool {
        let plantables = ports.plantables();
        if plantables.is_empty() {
            return false;
        }
        for pos in ports.empty_tiles() {
            for item in &plantables {
                if ports.try_plant(pos, item) {
                    ports.take_plantable(item);
                    return true;
                }
            }
        }
        false
    }
}

/// The recipe with this id, if the table holds it.
pub fn recipe(id: &str) -> Option<&'static CanningRecipe> {
    RECIPES.iter().find(|recipe| recipe.id == id)
}

/// Whether a run can start now: every item input is in the slots, every fluid input is in the
/// input tank, and every output has room (`CrafterComponent.canStartRecipe`, without the locks).
pub fn can_start(recipe: &CanningRecipe, ports: &dyn Ports) -> bool {
    if recipe
        .item_inputs
        .iter()
        .any(|input| ports.count(&input.item) < input.amount)
    {
        return false;
    }
    if recipe
        .fluid_inputs
        .iter()
        .any(|input| ports.fluid(INPUT_TANK, input.fluid) < input.amount)
    {
        return false;
    }
    if recipe
        .item_outputs
        .iter()
        .any(|output| ports.room(&output.item, output.amount) < output.amount)
    {
        return false;
    }
    recipe
        .fluid_outputs
        .iter()
        .all(|output| ports.fluid_room(OUTPUT_TANK, output.fluid, output.amount) >= output.amount)
}

/// Takes the inputs of a run (`CrafterComponent.takeItemInputs` and `takeFluidInputs`).
fn take_inputs(recipe: &CanningRecipe, ports: &mut dyn Ports) {
    for input in recipe.item_inputs {
        ports.take(&input.item, input.amount);
    }
    for input in recipe.fluid_inputs {
        ports.take_fluid(INPUT_TANK, input.fluid, input.amount);
    }
}

/// Gives the outputs of a finished run (`CrafterComponent.putItemOutputs` and
/// `putFluidOutputs`). Upstream inserts what fits and loses the rest; the start check keeps that
/// unreachable unless a player fills an output mid-run.
pub fn apply_outputs(recipe: &CanningRecipe, ports: &mut dyn Ports) {
    for output in recipe.item_outputs {
        let leftover = ports.put(&output.item, output.amount);
        debug_assert_eq!(leftover, 0, "an item output without room is lost");
    }
    for output in recipe.fluid_outputs {
        let leftover = ports.put_fluid(OUTPUT_TANK, output.fluid, output.amount);
        debug_assert_eq!(leftover, 0, "a fluid output without room is lost");
    }
}

/// `CrafterComponent.getRecipeMaxEu`: the EU a tick, with the tier's base rate and the overclock
/// ticks, never above the recipe's total or the tier's cap.
pub fn recipe_max_eu(recipe_eu: i32, total_eu: i64, efficiency: i32) -> i64 {
    let base = i64::from(BASE_EU).max(i64::from(recipe_eu));
    let overclocked = base + i64::from(efficiency) * total_eu / OVERCLOCK_DIVISOR;
    total_eu.min(overclocked.min(i64::from(MAX_EU)))
}

/// `CrafterComponent.getRecipeMaxEfficiencyTicks`: the overclock ticks at which a recipe reaches
/// `min(maxEu, totalEu)`.
pub fn max_efficiency_ticks(recipe: &CanningRecipe) -> i32 {
    let total = recipe.total_eu();
    let target = total.min(i64::from(MAX_EU));
    if recipe_max_eu(recipe.eu, total, 0) >= target {
        return 0;
    }
    let base = i64::from(BASE_EU).max(i64::from(recipe.eu));
    let product = (target - base) * OVERCLOCK_DIVISOR;
    let ticks = (product + total - 1) / total;
    i32::try_from(ticks).unwrap_or(i32::MAX)
}

/// The canning recipes this slice carries: the jar's two water recipes and its two honey
/// recipes, plus the generated families (slice 23).
///
/// `data/extended_industrialization/recipe/canning_machine/{filling,emptying}/minecraft/{water_bottle,honey_bottle}.json`,
/// every `eu`, `duration` and amount copied. The honey pair names 250 mB a way (350 mB for
/// water): the filling row takes the `c:honey` fluid tag (the jar's tag holds only
/// `extended_industrialization:honey`, declared tank-only by this package) and the emptying
/// row names that fluid directly. The generated families upstream builds at runtime
/// (`CanningMachineRecipeType`) are carried for the rows whose items and fluids this package
/// or vanilla 26.3 registers — 45 canned-food rows, the water/lava bucket pairs and the
/// EI bucket pairs for honey and distilled water (slices 25-26) and for manure,
/// composted manure and the four acid/fertilizer fluids (slice 27: all eight are
/// registered as world fluids, which bring their `<fluid>_bucket` items),
/// regenerated from the prepared resources by `tools/gen_canning_recipes.py`;
/// blazing essence and steam stay excluded `blocked(WorldFluid.gas)`
/// (notes.md, deviation 44).
pub const RECIPES: &[CanningRecipe] = &[
    CanningRecipe {
        // canning_machine/filling/minecraft/water_bottle.json
        id: "extended_industrialization:canning_machine/filling/minecraft/water_bottle",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain(GLASS_BOTTLE),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: WATER,
            amount: 350,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::potion(WATER_POTION),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        // canning_machine/emptying/minecraft/water_bottle.json
        id: "extended_industrialization:canning_machine/emptying/minecraft/water_bottle",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::potion(WATER_POTION),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain(GLASS_BOTTLE),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: WATER,
            amount: 350,
        }],
    },
    CanningRecipe {
        // canning_machine/filling/minecraft/honey_bottle.json
        id: "extended_industrialization:canning_machine/filling/minecraft/honey_bottle",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain(GLASS_BOTTLE),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: HONEY,
            amount: 250,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain(HONEY_BOTTLE),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        // canning_machine/emptying/minecraft/honey_bottle.json
        id: "extended_industrialization:canning_machine/emptying/minecraft/honey_bottle",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain(HONEY_BOTTLE),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain(GLASS_BOTTLE),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: HONEY,
            amount: 250,
        }],
    },
    // GENERATED_CANNING_BEGIN
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/extended_industrialization/crystallized_honey",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:crystallized_honey"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/extended_industrialization/mulch",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:mulch"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/apple",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:apple"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/baked_potato",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:baked_potato"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 3,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/beef",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:beef"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/beetroot",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:beetroot"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/beetroot_soup",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:beetroot_soup"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[
            ItemOutput {
                item: ItemSpec::plain("extended_industrialization:canned_food"),
                amount: 3,
            },
            ItemOutput {
                item: ItemSpec::plain("minecraft:bowl"),
                amount: 1,
            },
        ],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/bread",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:bread"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 3,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/carrot",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:carrot"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/chicken",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:chicken"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/chorus_fruit",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:chorus_fruit"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cod",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cod"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cod_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cod_bucket"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cooked_beef",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 4,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cooked_beef"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 4,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cooked_chicken",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cooked_chicken"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 3,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cooked_cod",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cooked_cod"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 3,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cooked_mutton",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cooked_mutton"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 3,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cooked_porkchop",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 4,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cooked_porkchop"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 4,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cooked_rabbit",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cooked_rabbit"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 3,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cooked_salmon",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cooked_salmon"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 3,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/cookie",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:cookie"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/dried_kelp",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:dried_kelp"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/enchanted_golden_apple",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:enchanted_golden_apple"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/glow_berries",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:glow_berries"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/golden_apple",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:golden_apple"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/golden_carrot",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:golden_carrot"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 3,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/honey_bottle",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:honey_bottle"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[
            ItemOutput {
                item: ItemSpec::plain("extended_industrialization:canned_food"),
                amount: 3,
            },
            ItemOutput {
                item: ItemSpec::plain("minecraft:glass_bottle"),
                amount: 1,
            },
        ],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/melon_slice",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:melon_slice"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/mushroom_stew",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:mushroom_stew"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[
            ItemOutput {
                item: ItemSpec::plain("extended_industrialization:canned_food"),
                amount: 3,
            },
            ItemOutput {
                item: ItemSpec::plain("minecraft:bowl"),
                amount: 1,
            },
        ],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/mutton",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:mutton"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/poisonous_potato",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:poisonous_potato"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/porkchop",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:porkchop"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/potato",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:potato"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/pufferfish",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:pufferfish"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/pufferfish_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:pufferfish_bucket"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/pumpkin_pie",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 4,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:pumpkin_pie"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 4,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/rabbit",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:rabbit"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/rabbit_stew",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 5,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:rabbit_stew"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[
            ItemOutput {
                item: ItemSpec::plain("extended_industrialization:canned_food"),
                amount: 5,
            },
            ItemOutput {
                item: ItemSpec::plain("minecraft:bowl"),
                amount: 1,
            },
        ],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/rotten_flesh",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 2,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:rotten_flesh"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 2,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/salmon",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:salmon"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/salmon_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:salmon_bucket"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/spider_eye",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:spider_eye"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/suspicious_stew",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 3,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:suspicious_stew"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[
            ItemOutput {
                item: ItemSpec::plain("extended_industrialization:canned_food"),
                amount: 3,
            },
            ItemOutput {
                item: ItemSpec::plain("minecraft:bowl"),
                amount: 1,
            },
        ],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/sweet_berries",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:sweet_berries"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/tropical_fish",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:tropical_fish"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/canned_food/minecraft/tropical_fish_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[
            ItemInput {
                item: ItemSpec::plain("extended_industrialization:tin_can"),
                amount: 1,
            },
            ItemInput {
                item: ItemSpec::plain("minecraft:tropical_fish_bucket"),
                amount: 1,
            },
        ],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:canned_food"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/minecraft/lava_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: "minecraft:lava",
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:lava_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/minecraft/lava_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:lava_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: "minecraft:lava",
            amount: 1_000,
        }],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/minecraft/water_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: WATER,
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:water_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/minecraft/water_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:water_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: WATER,
            amount: 1_000,
        }],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/extended_industrialization/honey_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: "extended_industrialization:honey",
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:honey_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/honey_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("extended_industrialization:honey_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: "extended_industrialization:honey",
            amount: 1_000,
        }],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/extended_industrialization/distilled_water_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: "extended_industrialization:distilled_water",
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:distilled_water_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/distilled_water_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("extended_industrialization:distilled_water_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: "extended_industrialization:distilled_water",
            amount: 1_000,
        }],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/extended_industrialization/manure_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: "extended_industrialization:manure",
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:manure_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/manure_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("extended_industrialization:manure_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: "extended_industrialization:manure",
            amount: 1_000,
        }],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/extended_industrialization/composted_manure_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: "extended_industrialization:composted_manure",
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:composted_manure_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/composted_manure_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("extended_industrialization:composted_manure_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: "extended_industrialization:composted_manure",
            amount: 1_000,
        }],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/extended_industrialization/phosphoric_acid_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: "extended_industrialization:phosphoric_acid",
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:phosphoric_acid_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/phosphoric_acid_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("extended_industrialization:phosphoric_acid_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: "extended_industrialization:phosphoric_acid",
            amount: 1_000,
        }],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/extended_industrialization/potassium_chloride_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: "extended_industrialization:potassium_chloride",
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:potassium_chloride_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/potassium_chloride_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("extended_industrialization:potassium_chloride_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: "extended_industrialization:potassium_chloride",
            amount: 1_000,
        }],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/extended_industrialization/potassium_hydroxide_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: "extended_industrialization:potassium_hydroxide",
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:potassium_hydroxide_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/potassium_hydroxide_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("extended_industrialization:potassium_hydroxide_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: "extended_industrialization:potassium_hydroxide",
            amount: 1_000,
        }],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/filling/extended_industrialization/npk_fertilizer_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_inputs: &[FluidInput {
            fluid: "extended_industrialization:npk_fertilizer",
            amount: 1_000,
        }],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("extended_industrialization:npk_fertilizer_bucket"),
            amount: 1,
        }],
        fluid_outputs: &[],
    },
    CanningRecipe {
        id: "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/npk_fertilizer_bucket",
        eu: 2,
        duration: 100,
        item_inputs: &[ItemInput {
            item: ItemSpec::plain("extended_industrialization:npk_fertilizer_bucket"),
            amount: 1,
        }],
        fluid_inputs: &[],
        item_outputs: &[ItemOutput {
            item: ItemSpec::plain("minecraft:bucket"),
            amount: 1,
        }],
        fluid_outputs: &[FluidOutput {
            fluid: "extended_industrialization:npk_fertilizer",
            amount: 1_000,
        }],
    },
    // GENERATED_CANNING_END
];

// ---------------------------------------------------------------------------
// The steel canning machine (slice 24)
// ---------------------------------------------------------------------------

/// The steel canning machine's block id (`EIMachines.java:254-266`: the `canning_machine`
/// builder's `.steel().electric()` tier, `SteamMode.BOTH`, two item inputs, two item outputs
/// and two 16-bucket fluid tanks).
pub const STEEL_CANNING_ID: &str = "extended_industrialization:steel_canning_machine";
/// The steel tier's base rate: MI's `MachineTier.STEEL` `baseEu` 4, as the steel composter's.
pub const STEEL_CANNING_BASE_EU: i32 = 4;
/// The steel tier's ceiling: MI's `MachineTier.STEEL` `maxEu` 4.
pub const STEEL_CANNING_MAX_EU: i32 = 4;
/// The locked steam slot's capacity: 4 buckets, ahead of the recipe tanks, as the steel
/// composter's and brewery's.
pub const STEEL_CANNING_STEAM_CAPACITY_MB: i32 = 4_000;
/// The steam slot's tank index, ahead of the recipe tanks (`SingleBlockCraftingMachines` puts
/// the locked steam input first).
pub const STEEL_CANNING_STEAM_TANK: usize = 0;
/// The recipe fluid input tank's index, behind the steam slot.
pub const STEEL_CANNING_IN_TANK: usize = 1;
/// The recipe fluid output tank's index.
pub const STEEL_CANNING_OUT_TANK: usize = 2;
/// Tank capacities in saved order: the 4-bucket steam slot, then the 16-bucket recipe pair.
pub const STEEL_CANNING_TANK_CAPACITIES: &[i32] = &[
    STEEL_CANNING_STEAM_CAPACITY_MB,
    TANK_CAPACITY_MB,
    TANK_CAPACITY_MB,
];

/// What a steel canning machine saves, so a reload resumes the run (`CrafterComponent`'s keys;
/// the steam tier saves no FE, its store is the steam tank).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SteelCanningSaved {
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
}

/// What `/extended_industrialization info` prints for a steel canning machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteelCanningStatus {
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// Progress through the active run, in thousandths.
    pub progress_permille: u16,
}

/// What one steel canning tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SteelCanningTick {
    /// EU the tick consumed, in mB of steam.
    pub energy_used_eu: i64,
    /// The recipe that finished this tick, if one did.
    pub crafted: Option<&'static str>,
    /// Whether the machine ran this tick.
    pub active: bool,
}

/// The steel canning machine's state: the run in progress and the overclock ticks. The slots
/// and tanks belong to the block entity, not here; the tier has no FE buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SteelCanning {
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id; a warm machine stays locked to it.
    pub active: Option<&'static str>,
}

/// `CrafterComponent.getRecipeMaxEu` at the steel tier's base and ceiling.
pub fn steel_canning_recipe_max_eu(recipe_eu: i32, total_eu: i64, efficiency: i32) -> i64 {
    let base = i64::from(STEEL_CANNING_BASE_EU).max(i64::from(recipe_eu));
    let overclocked = base + i64::from(efficiency) * total_eu / OVERCLOCK_DIVISOR;
    total_eu.min(overclocked.min(i64::from(STEEL_CANNING_MAX_EU)))
}

/// Whether a steel run can start: every item input is in the slots, every fluid input in the
/// recipe input tank (tank 1, behind the steam slot), and every output has room.
fn steel_canning_can_start(recipe: &CanningRecipe, ports: &dyn Ports) -> bool {
    recipe.eu <= STEEL_CANNING_MAX_EU
        && recipe
            .item_inputs
            .iter()
            .all(|input| ports.count(&input.item) >= input.amount)
        && recipe
            .fluid_inputs
            .iter()
            .all(|input| ports.fluid(STEEL_CANNING_IN_TANK, input.fluid) >= input.amount)
        && recipe
            .item_outputs
            .iter()
            .all(|output| ports.room(&output.item, output.amount) >= output.amount)
        && recipe.fluid_outputs.iter().all(|output| {
            ports.fluid_room(STEEL_CANNING_OUT_TANK, output.fluid, output.amount) >= output.amount
        })
}

impl SteelCanning {
    /// A fresh steel canning machine.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the block entity type is this machine's.
    pub fn is_machine(id: &str) -> bool {
        id == STEEL_CANNING_ID
    }

    /// The machine a saved compound describes; a recipe the table no longer holds resets the
    /// run, as upstream resets `usedEnergy` for a lost recipe.
    pub fn from_saved(saved: &SteelCanningSaved) -> Self {
        let active = saved.active.filter(|id| recipe(id).is_some());
        let (used_eu, recipe_energy, recipe_max_eu) = match active {
            Some(_) => (
                saved.used_eu.max(0),
                saved.recipe_energy.max(0),
                saved.recipe_max_eu.max(0),
            ),
            None => (0, 0, 0),
        };
        Self {
            used_eu,
            recipe_energy,
            recipe_max_eu,
            efficiency: saved.efficiency.max(0),
            max_efficiency: saved.max_efficiency.max(0),
            active,
        }
    }

    /// What to save.
    pub fn saved(&self) -> SteelCanningSaved {
        SteelCanningSaved {
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
        }
    }

    /// What the info command prints.
    pub fn status(&self) -> SteelCanningStatus {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        SteelCanningStatus {
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick (`CrafterComponent.tickRecipe` at the steel tier): start a run if the
    /// steam slot holds at least 1 EU (1 mB of steam is 1 EU) and a recipe fits, take its
    /// inputs, feed it the tier's fixed rate out of the steam slot, and finish it into the
    /// outputs. The shared [`RECIPES`] table runs, the electric tier's rows included.
    pub fn tick(&mut self, ports: &mut dyn Ports) -> SteelCanningTick {
        let mut started = false;

        // START.
        if self.used_eu == 0 && ports.fluid(STEEL_CANNING_STEAM_TANK, STEAM) >= 1 {
            let locked = if self.efficiency > 0 {
                self.active.and_then(recipe)
            } else {
                None
            };
            let candidate = locked
                .filter(|found| steel_canning_can_start(found, ports))
                .or_else(|| {
                    RECIPES
                        .iter()
                        .find(|found| steel_canning_can_start(found, ports))
                });
            if let Some(found) = candidate {
                if self.active != Some(found.id) || self.efficiency == 0 {
                    self.max_efficiency = 0;
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                for input in found.item_inputs {
                    ports.take(&input.item, input.amount);
                }
                for input in found.fluid_inputs {
                    ports.take_fluid(STEEL_CANNING_IN_TANK, input.fluid, input.amount);
                }
                self.active = Some(found.id);
                self.used_eu = 0;
                self.recipe_energy = found.total_eu();
                self.recipe_max_eu =
                    steel_canning_recipe_max_eu(found.eu, self.recipe_energy, self.efficiency);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(recipe) {
            self.recipe_max_eu =
                steel_canning_recipe_max_eu(found.eu, self.recipe_energy, self.efficiency);
            if self.used_eu > 0 || started {
                let needed_eu = (self.recipe_energy - self.used_eu)
                    .max(0)
                    .min(self.recipe_max_eu);
                // `SteamHelper.consumeSteamEu`: 1 mB of steam is 1 EU.
                let moved_eu = i64::from(ports.take_fluid(
                    STEEL_CANNING_STEAM_TANK,
                    STEAM,
                    i32::try_from(needed_eu).unwrap_or(i32::MAX),
                ));
                self.used_eu += moved_eu;
                energy_used_eu = moved_eu;
                if self.recipe_energy > 0 && self.used_eu == self.recipe_energy {
                    for output in found.item_outputs {
                        let leftover = ports.put(&output.item, output.amount);
                        debug_assert_eq!(leftover, 0, "an item output without room is lost");
                    }
                    for output in found.fluid_outputs {
                        let leftover =
                            ports.put_fluid(STEEL_CANNING_OUT_TANK, output.fluid, output.amount);
                        debug_assert_eq!(leftover, 0, "a fluid output without room is lost");
                    }
                    self.used_eu = 0;
                    finished = true;
                    crafted = Some(found.id);
                }
            }
        }
        let active = energy_used_eu > 0;

        // EFFICIENCY.
        if finished {
            if self.efficiency < self.max_efficiency {
                self.efficiency += 1;
            }
        } else if energy_used_eu < self.recipe_max_eu && self.efficiency > 0 {
            self.efficiency -= 1;
        }
        if self.efficiency == 0 && self.used_eu == 0 {
            self.active = None;
        }

        SteelCanningTick {
            energy_used_eu,
            crafted,
            active,
        }
    }
}

// ---------------------------------------------------------------------------
// The composter (slice 8)
// ---------------------------------------------------------------------------

/// The manure fluid a composter takes (`EIFluids.MANURE`, `EIFluids.java:49`). This package
/// declares it in its own namespace tank-only, exactly as steam and honey are declared.
pub const MANURE: &str = "extended_industrialization:manure";
/// The composted manure fluid the composter's manager recipe gives
/// (`EIFluids.COMPOSTED_MANURE`, `EIFluids.java:50`), likewise declared tank-only here.
pub const COMPOSTED_MANURE: &str = "extended_industrialization:composted_manure";
/// The item the manager recipe takes (`EIItems.MULCH`, `EIItems.java:100`).
pub const MULCH: &str = "extended_industrialization:mulch";
/// The item the generated recipes give two of, and the manager recipe takes one of.
pub const BONE_MEAL: &str = "minecraft:bone_meal";

/// A composter tier: the three the jar registers (`EIMachines.java:268-280`, bronze, steel and
/// electric on `SteamMode.BOTH`). The steam tiers are MI's `MachineTier.BRONZE`/`STEEL`
/// (base and ceiling both 2 resp. 4 EU a tick, paid in mB of steam at 1 mB = 1 EU from a locked
/// steam slot of 2 resp. 4 buckets ahead of the recipe tanks); the electric tier is
/// `MachineTier.LV` (base 8, ceiling 32, a 3,200 EU buffer), as the canning machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ComposterTier {
    /// `bronze_composter`: steam at a fixed 2 EU/t.
    Bronze,
    /// `steel_composter`: steam at a fixed 4 EU/t.
    Steel,
    /// `electric_composter`: the LV electric tier.
    #[default]
    Electric,
}

impl ComposterTier {
    /// The jar's tiers, lowest first.
    pub const ALL: [Self; 3] = [Self::Bronze, Self::Steel, Self::Electric];

    /// The block's id.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Bronze => "extended_industrialization:bronze_composter",
            Self::Steel => "extended_industrialization:steel_composter",
            Self::Electric => "extended_industrialization:electric_composter",
        }
    }

    /// The tier an id names.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.id() == id)
    }

    /// Whether this tier pays its EU from the steam slot rather than an FE buffer.
    pub const fn is_steam(self) -> bool {
        matches!(self, Self::Bronze | Self::Steel)
    }

    /// The tier's base rate (`MachineTier` `baseEu`).
    pub const fn base_eu(self) -> i32 {
        match self {
            Self::Bronze => 2,
            Self::Steel => 4,
            Self::Electric => BASE_EU,
        }
    }

    /// The tier's ceiling (`MachineTier` `maxEu`); a recipe above it never starts.
    pub const fn max_eu(self) -> i32 {
        match self {
            Self::Bronze => 2,
            Self::Steel => 4,
            Self::Electric => MAX_EU,
        }
    }

    /// The steam slot's capacity in millibuckets: 2 buckets bronze, 4 steel, none electric.
    pub const fn steam_capacity_mb(self) -> i32 {
        match self {
            Self::Bronze => 2_000,
            Self::Steel => 4_000,
            Self::Electric => 0,
        }
    }

    /// The FE buffer's capacity: the LV tier's 3,200 EU on the electric machine, none else.
    pub const fn capacity_fe(self) -> i32 {
        match self {
            Self::Electric => CAPACITY_FE,
            Self::Bronze | Self::Steel => 0,
        }
    }

    /// Tank capacities in saved order: the steam slot first on a steam tier (upstream's
    /// `buildComponent` puts the locked steam input ahead of the recipe fluid inputs), then the
    /// 16-bucket recipe input and output.
    pub const fn tank_capacities(self) -> &'static [i32] {
        match self {
            Self::Bronze => &[2_000, TANK_CAPACITY_MB, TANK_CAPACITY_MB],
            Self::Steel => &[4_000, TANK_CAPACITY_MB, TANK_CAPACITY_MB],
            Self::Electric => &[TANK_CAPACITY_MB, TANK_CAPACITY_MB],
        }
    }

    /// The steam tank's index, on a steam tier.
    pub const fn steam_tank(self) -> Option<usize> {
        match self {
            Self::Bronze | Self::Steel => Some(0),
            Self::Electric => None,
        }
    }

    /// The recipe fluid input tank's index.
    pub const fn in_tank(self) -> usize {
        match self {
            Self::Bronze | Self::Steel => 1,
            Self::Electric => INPUT_TANK,
        }
    }

    /// The recipe fluid output tank's index.
    pub const fn out_tank(self) -> usize {
        match self {
            Self::Bronze | Self::Steel => 2,
            Self::Electric => OUTPUT_TANK,
        }
    }
}

/// One composter recipe, as the jar holds it (the manager family; the generated family is
/// [`GeneratedCompost`] with its fixed 2 EU × 100 ticks and two bone meal out).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComposterRecipe {
    /// The jar's recipe id, saved in the block entity's compound.
    pub id: &'static str,
    /// EU a tick before the tier's base rate and the overclock (`eu`).
    pub eu: i32,
    /// Ticks at `eu` before the overclock (`duration`).
    pub duration: i32,
    /// What one run takes, at the start.
    pub item_inputs: &'static [ItemInput],
    /// What it takes from the input tank, at the start.
    pub fluid_inputs: &'static [FluidInput],
    /// What one run gives, at the end.
    pub item_outputs: &'static [ItemOutput],
    /// What it puts in the output tank, at the end.
    pub fluid_outputs: &'static [FluidOutput],
}

impl ComposterRecipe {
    /// The energy one run costs, `eu * duration`, overclock or not.
    pub fn total_eu(&self) -> i64 {
        i64::from(self.eu) * i64::from(self.duration)
    }
}

/// The jar's one manager (data-file) composter recipe:
/// `recipe/composter/fertilizer/composted_manure.json` — 1 bone meal + 1 mulch + 150 mB of
/// manure in, 200 mB of composted manure out, 4 EU × 100 ticks, no item output.
pub const COMPOSTED_MANURE_RECIPE: ComposterRecipe = ComposterRecipe {
    id: "extended_industrialization:composter/fertilizer/composted_manure",
    eu: 4,
    duration: 100,
    item_inputs: &[
        ItemInput {
            item: ItemSpec::plain(BONE_MEAL),
            amount: 1,
        },
        ItemInput {
            item: ItemSpec::plain(MULCH),
            amount: 1,
        },
    ],
    fluid_inputs: &[FluidInput {
        fluid: MANURE,
        amount: 150,
    }],
    item_outputs: &[],
    fluid_outputs: &[FluidOutput {
        fluid: COMPOSTED_MANURE,
        amount: 200,
    }],
};

/// How many of a compostable item one generated run takes: upstream's
/// `max(1, floor((8 / chance) / 2))` (`ComposterMachineRecipeType.generate`), where `chance` is
/// vanilla's composting chance for the item.
pub fn compost_amount_needed(chance: f32) -> u32 {
    let amount = ((8.0_f32 / chance) / 2.0).floor();
    if amount < 1.0 { 1 } else { amount as u32 }
}

/// One runtime-generated composter recipe (`ComposterMachineRecipeType.generate`): `amount` of
/// one compostable item in, two bone meal out, 2 EU × 100 ticks, no fluids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeneratedCompost {
    /// The generated recipe's id.
    pub id: &'static str,
    /// The compostable item it takes.
    pub item: &'static str,
    /// How many of it one run takes (`compost_amount_needed` of its chance).
    pub amount: u32,
}

/// The EU a generated run asks for (`new MIMachineRecipeBuilder(this, 2, 5 * 20)`).
pub const GENERATED_EU: i32 = 2;
/// The ticks a generated run asks for at that EU.
pub const GENERATED_DURATION: i32 = 100;

/// The generated family: every vanilla compostable item at 26.3 and the amount upstream's
/// formula gives its chance (30% → 13, 50% → 8, 65% → 6, 85% → 4, 100% → 4), regenerated from
/// the prepared resources' `minecraft:compostable` components by
/// `tools/gen_composter_recipes.py --check`. Items other mods make compostable are not in this
/// table (a deviation recorded in `notes.md`): the upstream list is the whole item registry.
pub const GENERATED_COMPOST: &[GeneratedCompost] = &[
    // GENERATED_COMPOST_BEGIN
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/acacia_leaves_to_bonemeal",
        item: "minecraft:acacia_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/acacia_sapling_to_bonemeal",
        item: "minecraft:acacia_sapling",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/allium_to_bonemeal",
        item: "minecraft:allium",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/apple_to_bonemeal",
        item: "minecraft:apple",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/azalea_to_bonemeal",
        item: "minecraft:azalea",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/azalea_leaves_to_bonemeal",
        item: "minecraft:azalea_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/azure_bluet_to_bonemeal",
        item: "minecraft:azure_bluet",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/baked_potato_to_bonemeal",
        item: "minecraft:baked_potato",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/beetroot_to_bonemeal",
        item: "minecraft:beetroot",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/beetroot_seeds_to_bonemeal",
        item: "minecraft:beetroot_seeds",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/big_dripleaf_to_bonemeal",
        item: "minecraft:big_dripleaf",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/birch_leaves_to_bonemeal",
        item: "minecraft:birch_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/birch_sapling_to_bonemeal",
        item: "minecraft:birch_sapling",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/blue_orchid_to_bonemeal",
        item: "minecraft:blue_orchid",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/bread_to_bonemeal",
        item: "minecraft:bread",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/brown_mushroom_to_bonemeal",
        item: "minecraft:brown_mushroom",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/brown_mushroom_block_to_bonemeal",
        item: "minecraft:brown_mushroom_block",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/bush_to_bonemeal",
        item: "minecraft:bush",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/cactus_to_bonemeal",
        item: "minecraft:cactus",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/cactus_flower_to_bonemeal",
        item: "minecraft:cactus_flower",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/cake_to_bonemeal",
        item: "minecraft:cake",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/carrot_to_bonemeal",
        item: "minecraft:carrot",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/carved_pumpkin_to_bonemeal",
        item: "minecraft:carved_pumpkin",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/cherry_leaves_to_bonemeal",
        item: "minecraft:cherry_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/cherry_sapling_to_bonemeal",
        item: "minecraft:cherry_sapling",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/closed_eyeblossom_to_bonemeal",
        item: "minecraft:closed_eyeblossom",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/cocoa_beans_to_bonemeal",
        item: "minecraft:cocoa_beans",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/cookie_to_bonemeal",
        item: "minecraft:cookie",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/cornflower_to_bonemeal",
        item: "minecraft:cornflower",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/crimson_fungus_to_bonemeal",
        item: "minecraft:crimson_fungus",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/crimson_roots_to_bonemeal",
        item: "minecraft:crimson_roots",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/dandelion_to_bonemeal",
        item: "minecraft:dandelion",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/dark_oak_leaves_to_bonemeal",
        item: "minecraft:dark_oak_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/dark_oak_sapling_to_bonemeal",
        item: "minecraft:dark_oak_sapling",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/dried_kelp_to_bonemeal",
        item: "minecraft:dried_kelp",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/dried_kelp_block_to_bonemeal",
        item: "minecraft:dried_kelp_block",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/fern_to_bonemeal",
        item: "minecraft:fern",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/firefly_bush_to_bonemeal",
        item: "minecraft:firefly_bush",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/flowering_azalea_to_bonemeal",
        item: "minecraft:flowering_azalea",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/flowering_azalea_leaves_to_bonemeal",
        item: "minecraft:flowering_azalea_leaves",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/glow_berries_to_bonemeal",
        item: "minecraft:glow_berries",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/glow_lichen_to_bonemeal",
        item: "minecraft:glow_lichen",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/hanging_roots_to_bonemeal",
        item: "minecraft:hanging_roots",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/hay_block_to_bonemeal",
        item: "minecraft:hay_block",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/jungle_leaves_to_bonemeal",
        item: "minecraft:jungle_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/jungle_sapling_to_bonemeal",
        item: "minecraft:jungle_sapling",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/kelp_to_bonemeal",
        item: "minecraft:kelp",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/large_fern_to_bonemeal",
        item: "minecraft:large_fern",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/leaf_litter_to_bonemeal",
        item: "minecraft:leaf_litter",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/lilac_to_bonemeal",
        item: "minecraft:lilac",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/lily_of_the_valley_to_bonemeal",
        item: "minecraft:lily_of_the_valley",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/lily_pad_to_bonemeal",
        item: "minecraft:lily_pad",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/mangrove_leaves_to_bonemeal",
        item: "minecraft:mangrove_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/mangrove_propagule_to_bonemeal",
        item: "minecraft:mangrove_propagule",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/mangrove_roots_to_bonemeal",
        item: "minecraft:mangrove_roots",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/melon_to_bonemeal",
        item: "minecraft:melon",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/melon_seeds_to_bonemeal",
        item: "minecraft:melon_seeds",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/melon_slice_to_bonemeal",
        item: "minecraft:melon_slice",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/moss_block_to_bonemeal",
        item: "minecraft:moss_block",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/moss_carpet_to_bonemeal",
        item: "minecraft:moss_carpet",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/mushroom_stem_to_bonemeal",
        item: "minecraft:mushroom_stem",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/nether_sprouts_to_bonemeal",
        item: "minecraft:nether_sprouts",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/nether_wart_to_bonemeal",
        item: "minecraft:nether_wart",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/nether_wart_block_to_bonemeal",
        item: "minecraft:nether_wart_block",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/oak_leaves_to_bonemeal",
        item: "minecraft:oak_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/oak_sapling_to_bonemeal",
        item: "minecraft:oak_sapling",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/open_eyeblossom_to_bonemeal",
        item: "minecraft:open_eyeblossom",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/orange_poplar_leaves_to_bonemeal",
        item: "minecraft:orange_poplar_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/orange_tulip_to_bonemeal",
        item: "minecraft:orange_tulip",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/oxeye_daisy_to_bonemeal",
        item: "minecraft:oxeye_daisy",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pale_hanging_moss_to_bonemeal",
        item: "minecraft:pale_hanging_moss",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pale_moss_block_to_bonemeal",
        item: "minecraft:pale_moss_block",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pale_moss_carpet_to_bonemeal",
        item: "minecraft:pale_moss_carpet",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pale_oak_leaves_to_bonemeal",
        item: "minecraft:pale_oak_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pale_oak_sapling_to_bonemeal",
        item: "minecraft:pale_oak_sapling",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/peony_to_bonemeal",
        item: "minecraft:peony",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pink_petals_to_bonemeal",
        item: "minecraft:pink_petals",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pink_tulip_to_bonemeal",
        item: "minecraft:pink_tulip",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pitcher_plant_to_bonemeal",
        item: "minecraft:pitcher_plant",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pitcher_pod_to_bonemeal",
        item: "minecraft:pitcher_pod",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/poplar_sapling_to_bonemeal",
        item: "minecraft:poplar_sapling",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/poppy_to_bonemeal",
        item: "minecraft:poppy",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/potato_to_bonemeal",
        item: "minecraft:potato",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pumpkin_to_bonemeal",
        item: "minecraft:pumpkin",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pumpkin_pie_to_bonemeal",
        item: "minecraft:pumpkin_pie",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/pumpkin_seeds_to_bonemeal",
        item: "minecraft:pumpkin_seeds",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/red_mushroom_to_bonemeal",
        item: "minecraft:red_mushroom",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/red_mushroom_block_to_bonemeal",
        item: "minecraft:red_mushroom_block",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/red_poplar_leaves_to_bonemeal",
        item: "minecraft:red_poplar_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/red_shrub_to_bonemeal",
        item: "minecraft:red_shrub",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/red_tulip_to_bonemeal",
        item: "minecraft:red_tulip",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/rose_bush_to_bonemeal",
        item: "minecraft:rose_bush",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/sea_pickle_to_bonemeal",
        item: "minecraft:sea_pickle",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/seagrass_to_bonemeal",
        item: "minecraft:seagrass",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/shelf_mushroom_to_bonemeal",
        item: "minecraft:shelf_mushroom",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/short_dry_grass_to_bonemeal",
        item: "minecraft:short_dry_grass",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/short_grass_to_bonemeal",
        item: "minecraft:short_grass",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/shroomlight_to_bonemeal",
        item: "minecraft:shroomlight",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/small_dripleaf_to_bonemeal",
        item: "minecraft:small_dripleaf",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/spore_blossom_to_bonemeal",
        item: "minecraft:spore_blossom",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/spruce_leaves_to_bonemeal",
        item: "minecraft:spruce_leaves",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/spruce_sapling_to_bonemeal",
        item: "minecraft:spruce_sapling",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/straw_bed_to_bonemeal",
        item: "minecraft:straw_bed",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/sugar_cane_to_bonemeal",
        item: "minecraft:sugar_cane",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/sunflower_to_bonemeal",
        item: "minecraft:sunflower",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/sweet_berries_to_bonemeal",
        item: "minecraft:sweet_berries",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/tall_dry_grass_to_bonemeal",
        item: "minecraft:tall_dry_grass",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/tall_grass_to_bonemeal",
        item: "minecraft:tall_grass",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/torchflower_to_bonemeal",
        item: "minecraft:torchflower",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/torchflower_seeds_to_bonemeal",
        item: "minecraft:torchflower_seeds",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/twisting_vines_to_bonemeal",
        item: "minecraft:twisting_vines",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/vine_to_bonemeal",
        item: "minecraft:vine",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/warped_fungus_to_bonemeal",
        item: "minecraft:warped_fungus",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/warped_roots_to_bonemeal",
        item: "minecraft:warped_roots",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/warped_wart_block_to_bonemeal",
        item: "minecraft:warped_wart_block",
        amount: 4,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/weeping_vines_to_bonemeal",
        item: "minecraft:weeping_vines",
        amount: 8,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/wheat_to_bonemeal",
        item: "minecraft:wheat",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/wheat_seeds_to_bonemeal",
        item: "minecraft:wheat_seeds",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/white_tulip_to_bonemeal",
        item: "minecraft:white_tulip",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/wildflowers_to_bonemeal",
        item: "minecraft:wildflowers",
        amount: 13,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/wither_rose_to_bonemeal",
        item: "minecraft:wither_rose",
        amount: 6,
    },
    GeneratedCompost {
        id: "extended_industrialization:composter/generated/minecraft/yellow_poplar_leaves_to_bonemeal",
        item: "minecraft:yellow_poplar_leaves",
        amount: 13,
    },
    // GENERATED_COMPOST_END
];

/// The recipe (either family) with this id, if the tables hold it.
pub fn composter_recipe_id(id: &str) -> Option<&'static str> {
    if id == COMPOSTED_MANURE_RECIPE.id {
        return Some(COMPOSTED_MANURE_RECIPE.id);
    }
    GENERATED_COMPOST
        .iter()
        .find(|row| row.id == id)
        .map(|row| row.id)
}

/// Which recipe a run is: the manager row, or one generated row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ComposterRecipeRef {
    Manager(&'static ComposterRecipe),
    Generated(&'static GeneratedCompost),
}

impl ComposterRecipeRef {
    fn id(self) -> &'static str {
        match self {
            Self::Manager(recipe) => recipe.id,
            Self::Generated(row) => row.id,
        }
    }

    fn eu(self) -> i32 {
        match self {
            Self::Manager(recipe) => recipe.eu,
            Self::Generated(_) => GENERATED_EU,
        }
    }

    fn total_eu(self) -> i64 {
        match self {
            Self::Manager(recipe) => recipe.total_eu(),
            Self::Generated(_) => i64::from(GENERATED_EU) * i64::from(GENERATED_DURATION),
        }
    }

    fn can_start(self, ports: &dyn Ports, tier: ComposterTier) -> bool {
        match self {
            Self::Manager(recipe) => {
                recipe
                    .item_inputs
                    .iter()
                    .all(|input| ports.count(&input.item) >= input.amount)
                    && recipe
                        .fluid_inputs
                        .iter()
                        .all(|input| ports.fluid(tier.in_tank(), input.fluid) >= input.amount)
                    && recipe
                        .item_outputs
                        .iter()
                        .all(|output| ports.room(&output.item, output.amount) >= output.amount)
                    && recipe.fluid_outputs.iter().all(|output| {
                        ports.fluid_room(tier.out_tank(), output.fluid, output.amount)
                            >= output.amount
                    })
            }
            Self::Generated(row) => {
                ports.count(&ItemSpec::plain(row.item)) >= row.amount
                    && ports.room(&ItemSpec::plain(BONE_MEAL), 2) >= 2
            }
        }
    }

    fn take_inputs(self, ports: &mut dyn Ports, tier: ComposterTier) {
        match self {
            Self::Manager(recipe) => {
                for input in recipe.item_inputs {
                    ports.take(&input.item, input.amount);
                }
                for input in recipe.fluid_inputs {
                    ports.take_fluid(tier.in_tank(), input.fluid, input.amount);
                }
            }
            Self::Generated(row) => {
                ports.take(&ItemSpec::plain(row.item), row.amount);
            }
        }
    }

    fn apply_outputs(self, ports: &mut dyn Ports, tier: ComposterTier) {
        match self {
            Self::Manager(recipe) => {
                for output in recipe.item_outputs {
                    let leftover = ports.put(&output.item, output.amount);
                    debug_assert_eq!(leftover, 0, "an item output without room is lost");
                }
                for output in recipe.fluid_outputs {
                    let leftover = ports.put_fluid(tier.out_tank(), output.fluid, output.amount);
                    debug_assert_eq!(leftover, 0, "a fluid output without room is lost");
                }
            }
            Self::Generated(_) => {
                let leftover = ports.put(&ItemSpec::plain(BONE_MEAL), 2);
                debug_assert_eq!(leftover, 0, "an item output without room is lost");
            }
        }
    }
}

fn composter_recipe_ref(id: &str) -> Option<ComposterRecipeRef> {
    if id == COMPOSTED_MANURE_RECIPE.id {
        return Some(ComposterRecipeRef::Manager(&COMPOSTED_MANURE_RECIPE));
    }
    GENERATED_COMPOST
        .iter()
        .find(|row| row.id == id)
        .map(ComposterRecipeRef::Generated)
}

/// First recipe (manager family first, as upstream's list orders it) a tier at `max_eu` may run
/// whose inputs are present.
fn composter_candidate(ports: &dyn Ports, tier: ComposterTier) -> Option<ComposterRecipeRef> {
    let manager = ComposterRecipeRef::Manager(&COMPOSTED_MANURE_RECIPE);
    if manager.eu() <= tier.max_eu() && manager.can_start(ports, tier) {
        return Some(manager);
    }
    GENERATED_COMPOST
        .iter()
        .map(ComposterRecipeRef::Generated)
        .find(|found| found.eu() <= tier.max_eu() && found.can_start(ports, tier))
}

/// `CrafterComponent.getRecipeMaxEu` at a tier's own base and ceiling.
pub fn composter_recipe_max_eu(
    tier: ComposterTier,
    recipe_eu: i32,
    total_eu: i64,
    efficiency: i32,
) -> i64 {
    let base = i64::from(tier.base_eu()).max(i64::from(recipe_eu));
    let overclocked = base + i64::from(efficiency) * total_eu / OVERCLOCK_DIVISOR;
    total_eu.min(overclocked.min(i64::from(tier.max_eu())))
}

/// `CrafterComponent.getRecipeMaxEfficiencyTicks` at a tier's own base and ceiling.
pub fn composter_max_efficiency_ticks(tier: ComposterTier, recipe_eu: i32, total_eu: i64) -> i32 {
    let target = total_eu.min(i64::from(tier.max_eu()));
    if composter_recipe_max_eu(tier, recipe_eu, total_eu, 0) >= target {
        return 0;
    }
    let base = i64::from(tier.base_eu()).max(i64::from(recipe_eu));
    let product = (target - base) * OVERCLOCK_DIVISOR;
    let ticks = (product + total_eu - 1) / total_eu;
    i32::try_from(ticks).unwrap_or(i32::MAX)
}

/// What a composter saves, so a reload resumes the run (`CrafterComponent.readNbt`'s keys; the
/// steam tiers save no FE, their store is the steam tank).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ComposterSaved {
    /// Stored FE (the electric tier only).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
}

/// What `/extended_industrialization info` prints for a composter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComposterStatus {
    /// Stored FE (the electric tier only).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// Progress through the active run, in thousandths.
    pub progress_permille: u16,
}

/// What one composter tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ComposterTick {
    /// EU the tick consumed (FE on the electric tier, mB of steam on a steam tier).
    pub energy_used_eu: i64,
    /// The recipe that finished this tick, if one did.
    pub crafted: Option<&'static str>,
    /// Whether the machine ran this tick.
    pub active: bool,
}

/// A composter's state: its tier, its FE buffer (electric only), the run in progress and the
/// overclock ticks. The slots and tanks belong to the block entity, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Composter {
    /// The tier this machine was built at.
    pub tier: ComposterTier,
    /// Stored FE (the block entity's saved `energy`); always 0 on a steam tier.
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id; a warm machine stays locked to it.
    pub active: Option<&'static str>,
}

impl Default for Composter {
    fn default() -> Self {
        Self::new(ComposterTier::Electric)
    }
}

impl Composter {
    /// A fresh composter of this tier.
    pub fn new(tier: ComposterTier) -> Self {
        Self {
            tier,
            energy: 0,
            used_eu: 0,
            recipe_energy: 0,
            recipe_max_eu: 0,
            efficiency: 0,
            max_efficiency: 0,
            active: None,
        }
    }

    /// The composter a saved compound describes; a recipe the tables no longer hold resets the
    /// run, as upstream resets `usedEnergy` for a lost recipe.
    pub fn from_saved(tier: ComposterTier, saved: &ComposterSaved) -> Self {
        let active = saved.active.and_then(composter_recipe_id);
        let (used_eu, recipe_energy, recipe_max_eu) = match active {
            Some(_) => (
                saved.used_eu.max(0),
                saved.recipe_energy.max(0),
                saved.recipe_max_eu.max(0),
            ),
            None => (0, 0, 0),
        };
        Self {
            tier,
            energy: saved.energy.clamp(0, tier.capacity_fe()),
            used_eu,
            recipe_energy,
            recipe_max_eu,
            efficiency: saved.efficiency.max(0),
            max_efficiency: saved.max_efficiency.max(0),
            active,
        }
    }

    /// What to save.
    pub fn saved(&self) -> ComposterSaved {
        ComposterSaved {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
        }
    }

    /// Takes up to `amount` FE into the buffer, answering how many it took (nothing on a steam
    /// tier, which has no buffer).
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, self.tier.capacity_fe() - self.energy);
        self.energy += taken;
        taken
    }

    /// Whether the tier's store holds at least 1 EU (`consumeEu(1, SIMULATE) == 1`).
    fn has_one_eu(&self, ports: &dyn Ports) -> bool {
        match self.tier.steam_tank() {
            Some(tank) => ports.fluid(tank, STEAM) >= 1,
            None => self.energy >= FE_PER_EU,
        }
    }

    /// What the info command prints.
    pub fn status(&self) -> ComposterStatus {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        ComposterStatus {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick (`CrafterComponent.tickRecipe` at this tier): start a run if the store
    /// holds at least 1 EU and a recipe fits, take its inputs, feed it the tier's rate (FE on
    /// the electric tier, mB of steam on a steam tier), and finish it into the outputs.
    pub fn tick(&mut self, ports: &mut dyn Ports) -> ComposterTick {
        let tier = self.tier;
        let mut started = false;

        // START (the canning machine's tick, at this tier's numbers).
        if self.used_eu == 0 && self.has_one_eu(ports) {
            let locked = if self.efficiency > 0 {
                self.active.and_then(composter_recipe_ref)
            } else {
                None
            };
            let candidate = locked
                .filter(|found| found.can_start(ports, tier))
                .or_else(|| composter_candidate(ports, tier));
            if let Some(found) = candidate {
                if self.active != Some(found.id()) || self.efficiency == 0 {
                    self.max_efficiency =
                        composter_max_efficiency_ticks(tier, found.eu(), found.total_eu());
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                found.take_inputs(ports, tier);
                self.active = Some(found.id());
                self.used_eu = 0;
                self.recipe_energy = found.total_eu();
                self.recipe_max_eu =
                    composter_recipe_max_eu(tier, found.eu(), self.recipe_energy, self.efficiency);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(composter_recipe_ref) {
            self.recipe_max_eu =
                composter_recipe_max_eu(tier, found.eu(), self.recipe_energy, self.efficiency);
            if self.used_eu > 0 || started {
                let needed_eu = (self.recipe_energy - self.used_eu)
                    .max(0)
                    .min(self.recipe_max_eu);
                let moved_eu = match tier.steam_tank() {
                    // `SteamHelper.consumeSteamEu`: 1 mB of steam is 1 EU, capped at the tier.
                    Some(tank) => i64::from(ports.take_fluid(
                        tank,
                        STEAM,
                        i32::try_from(needed_eu).unwrap_or(i32::MAX),
                    )),
                    None => {
                        let moved = (needed_eu * i64::from(FE_PER_EU)).min(i64::from(self.energy))
                            / i64::from(FE_PER_EU);
                        self.energy -= i32::try_from(moved * i64::from(FE_PER_EU)).unwrap_or(0);
                        moved
                    }
                };
                self.used_eu += moved_eu;
                energy_used_eu = moved_eu;
                if self.recipe_energy > 0 && self.used_eu == self.recipe_energy {
                    found.apply_outputs(ports, tier);
                    self.used_eu = 0;
                    finished = true;
                    crafted = Some(found.id());
                }
            }
        }
        let active = energy_used_eu > 0;

        // EFFICIENCY.
        if finished {
            if self.efficiency < self.max_efficiency {
                self.efficiency += 1;
            }
        } else if energy_used_eu < self.recipe_max_eu && self.efficiency > 0 {
            self.efficiency -= 1;
        }
        if self.efficiency == 0 && self.used_eu == 0 {
            self.active = None;
        }

        ComposterTick {
            energy_used_eu,
            crafted,
            active,
        }
    }
}

// ---------------------------------------------------------------------------
// The brewery (slice 9)
// ---------------------------------------------------------------------------

/// The blazing essence fluid a brewery takes (`EIFluids.BLAZING_ESSENCE`,
/// `EIFluids.java:56`). This package declares it in its own namespace tank-only, exactly as
/// steam and honey are declared.
pub const BLAZING_ESSENCE: &str = "extended_industrialization:blazing_essence";
/// The EU a generated brewing run asks for (`new MIMachineRecipeBuilder(this, 4, 5 * 20)` in
/// `BreweryMachineRecipeType.generate`).
pub const BREWERY_EU: i32 = 4;
/// The ticks a generated brewing run takes at `BREWERY_EU` (`5 * 20` upstream).
pub const BREWERY_DURATION: i32 = 100;
/// How many of the base potion one run takes (`addItemInput(input, 4, 1f)` upstream).
pub const BREWERY_INPUT_COUNT: u32 = 4;
/// How many potions one run gives (`addItemOutput(output, 4, 1f)` upstream): the brewery
/// brews exactly four at a time, as its guide says.
pub const BREWERY_OUTPUT_COUNT: u32 = 4;
/// How much blazing essence one run takes (`addFluidInput(BLAZING_ESSENCE, 1)` upstream):
/// exactly 1 mB a brew.
pub const BREWERY_ESSENCE_MB: i32 = 1;
/// One brewery fluid input tank: `fluidInput(24, 45, blazing_essence, 32)` upstream is
/// 32 buckets.
pub const BREWERY_TANK_MB: i32 = 32_000;

/// A brewery tier: the two the jar registers (`EIMachines.java:282-296`, steel and electric
/// on `SteamMode.BOTH`, three item inputs, three item outputs, no fluid output). The steel
/// tier is MI's `MachineTier.STEEL` (base and ceiling both 4 EU a tick, paid in mB of steam
/// at 1 mB = 1 EU from a locked steam slot of 4 buckets ahead of the recipe tank); the
/// electric tier is `MachineTier.LV` (base 8, ceiling 32, a 3,200 EU buffer), as the
/// canning machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BreweryTier {
    /// `steel_brewery`: steam at a fixed 4 EU/t.
    Steel,
    /// `electric_brewery`: the LV electric tier.
    #[default]
    Electric,
}

impl BreweryTier {
    /// The jar's tiers, lowest first.
    pub const ALL: [Self; 2] = [Self::Steel, Self::Electric];

    /// The block's id.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Steel => "extended_industrialization:steel_brewery",
            Self::Electric => "extended_industrialization:electric_brewery",
        }
    }

    /// The tier an id names.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.id() == id)
    }

    /// Whether this tier pays its EU from the steam slot rather than an FE buffer.
    pub const fn is_steam(self) -> bool {
        matches!(self, Self::Steel)
    }

    /// The tier's base rate (`MachineTier` `baseEu`).
    pub const fn base_eu(self) -> i32 {
        match self {
            Self::Steel => 4,
            Self::Electric => BASE_EU,
        }
    }

    /// The tier's ceiling (`MachineTier` `maxEu`); a recipe above it never starts.
    pub const fn max_eu(self) -> i32 {
        match self {
            Self::Steel => 4,
            Self::Electric => MAX_EU,
        }
    }

    /// The steam slot's capacity in millibuckets: 4 buckets steel, none electric.
    pub const fn steam_capacity_mb(self) -> i32 {
        match self {
            Self::Steel => 4_000,
            Self::Electric => 0,
        }
    }

    /// The FE buffer's capacity: the LV tier's 3,200 EU on the electric machine, none else.
    pub const fn capacity_fe(self) -> i32 {
        match self {
            Self::Electric => CAPACITY_FE,
            Self::Steel => 0,
        }
    }

    /// Tank capacities in saved order: the steam slot first on the steel tier (upstream's
    /// `buildComponent` puts the locked steam input ahead of the recipe fluid input), then
    /// the 32-bucket blazing-essence input. There is no fluid output.
    pub const fn tank_capacities(self) -> &'static [i32] {
        match self {
            Self::Steel => &[4_000, BREWERY_TANK_MB],
            Self::Electric => &[BREWERY_TANK_MB],
        }
    }

    /// The steam tank's index, on a steam tier.
    pub const fn steam_tank(self) -> Option<usize> {
        match self {
            Self::Steel => Some(0),
            Self::Electric => None,
        }
    }

    /// The recipe fluid input tank's index.
    pub const fn in_tank(self) -> usize {
        match self {
            Self::Steel => 1,
            Self::Electric => INPUT_TANK,
        }
    }
}

/// One runtime-generated brewery recipe (`BreweryMachineRecipeType.generate`): four of a
/// base potion (an item and the potion it carries) and one reagent in, four of the brewed
/// potion out, 1 mB of blazing essence in, 4 EU × 100 ticks, no fluid out. Every row is a
/// vanilla brewing recipe at 26.3 (`data/minecraft/recipe/brewing/*.json` in the prepared
/// resources); the jar holds no brewery data recipes of its own, only the machine's craft
/// and assembler recipes. Regenerated by `tools/gen_brewery_recipes.py`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreweryRecipe {
    /// The generated recipe's id.
    pub id: &'static str,
    /// The base potion one run takes four of.
    pub input: ItemSpec,
    /// The reagent one run takes (`addItemInput(reagent, 1, 1f)` upstream).
    pub reagent: &'static str,
    /// The potion one run gives four of.
    pub output: ItemSpec,
}

impl BreweryRecipe {
    /// The energy one run costs, `eu * duration`, overclock or not.
    pub fn total_eu(&self) -> i64 {
        i64::from(BREWERY_EU) * i64::from(BREWERY_DURATION)
    }

    /// Whether one run can start on `ports` at `tier`.
    fn can_start(self, ports: &dyn Ports, tier: BreweryTier) -> bool {
        ports.count(&self.input) >= BREWERY_INPUT_COUNT
            && ports.count(&ItemSpec::plain(self.reagent)) >= 1
            && ports.fluid(tier.in_tank(), BLAZING_ESSENCE) >= BREWERY_ESSENCE_MB
            && ports.room(&self.output, BREWERY_OUTPUT_COUNT) >= BREWERY_OUTPUT_COUNT
    }

    /// Takes one run's inputs at the start.
    fn take_inputs(self, ports: &mut dyn Ports, tier: BreweryTier) {
        ports.take(&self.input, BREWERY_INPUT_COUNT);
        ports.take(&ItemSpec::plain(self.reagent), 1);
        ports.take_fluid(tier.in_tank(), BLAZING_ESSENCE, BREWERY_ESSENCE_MB);
    }

    /// Gives one run's outputs at the end.
    fn apply_outputs(self, ports: &mut dyn Ports) {
        let leftover = ports.put(&self.output, BREWERY_OUTPUT_COUNT);
        debug_assert_eq!(leftover, 0, "an item output without room is lost");
    }
}

/// The vanilla brewing graph at 26.3, as `BreweryMachineRecipeType` generates it: every
/// `data/minecraft/recipe/brewing/*.json` row of the prepared resources, regenerated by
/// `tools/gen_brewery_recipes.py --check`. Brewing recipes other mods add are the recorded
/// deviation below (the pure runtime has no brewing registry to enumerate).
pub const GENERATED_BREWERY: &[BreweryRecipe] = &[
    // GENERATED_BREWERY_BEGIN
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_blaze_powder",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:blaze_powder",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_breeze_rod",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:breeze_rod",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:wind_charged"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_cobweb",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:cobweb",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:weaving"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_ghast_tear",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:ghast_tear",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_glistering_melon_slice",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:glistering_melon_slice",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_golden_carrot",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:golden_carrot",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_magma_cream",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:magma_cream",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:fire_resistance"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_phantom_membrane",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:phantom_membrane",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_pufferfish",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:pufferfish",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water_breathing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_rabbit_foot",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:rabbit_foot",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_slime_block",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:slime_block",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:oozing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_stone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:stone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:infested"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_sugar",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:sugar",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_awkward_turtle_helmet",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
        reagent: "minecraft:turtle_helmet",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_fire_resistance_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:fire_resistance"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion(
            "minecraft:lingering_potion",
            "minecraft:long_fire_resistance",
        ),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_harming_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:harming"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_healing_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:healing"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_healing_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:healing"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_invisibility_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:invisibility"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_leaping_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:leaping"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_leaping_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:leaping"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_leaping_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:leaping"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_long_leaping_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_leaping"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_long_night_vision_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_night_vision"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_long_poison_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_poison"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_long_swiftness_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_swiftness"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_night_vision_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:night_vision"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_night_vision_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:night_vision"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_poison_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:poison"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_poison_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:poison"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_poison_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:poison"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_regeneration_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:regeneration"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion(
            "minecraft:lingering_potion",
            "minecraft:strong_regeneration",
        ),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_regeneration_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:regeneration"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_slow_falling_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:slow_falling"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_slowness_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:slowness"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_slowness_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:slowness"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_strength_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strength"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_strength_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strength"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_strong_healing_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_healing"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_strong_poison_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_poison"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_swiftness_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:swiftness"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_swiftness_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:swiftness"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_swiftness_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:swiftness"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_turtle_master_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:turtle_master"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion(
            "minecraft:lingering_potion",
            "minecraft:strong_turtle_master",
        ),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_turtle_master_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:turtle_master"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_blaze_powder",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:blaze_powder",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_breathing_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water_breathing"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion(
            "minecraft:lingering_potion",
            "minecraft:long_water_breathing",
        ),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_breeze_rod",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:breeze_rod",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_cobweb",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:cobweb",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_ghast_tear",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:ghast_tear",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_glistering_melon_slice",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:glistering_melon_slice",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:thick"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_magma_cream",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:magma_cream",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_nether_wart",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:nether_wart",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_rabbit_foot",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:rabbit_foot",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_slime_block",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:slime_block",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_spider_eye",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:spider_eye",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_stone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:stone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_water_sugar",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
        reagent: "minecraft:sugar",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/lingering_potion_weakness_redstone",
        input: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:weakness"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_blaze_powder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:blaze_powder",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_breeze_rod",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:breeze_rod",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:wind_charged"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_cobweb",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:cobweb",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:weaving"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_ghast_tear",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:ghast_tear",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_glistering_melon_slice",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:glistering_melon_slice",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_golden_carrot",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:golden_carrot",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_magma_cream",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:magma_cream",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:fire_resistance"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_phantom_membrane",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:phantom_membrane",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_pufferfish",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:pufferfish",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:water_breathing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_rabbit_foot",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:rabbit_foot",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_slime_block",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:slime_block",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:oozing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_stone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:stone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:infested"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_sugar",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:sugar",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_awkward_turtle_helmet",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        reagent: "minecraft:turtle_helmet",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_fire_resistance_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:fire_resistance"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:fire_resistance"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_fire_resistance_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:fire_resistance"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_fire_resistance"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_harming_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:harming"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_harming_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:harming"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_healing_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:healing"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_healing_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:healing"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_healing_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:healing"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_infested_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:infested"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:infested"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_invisibility_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:invisibility"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_invisibility_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:invisibility"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_leaping_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:leaping"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_leaping_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:leaping"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_leaping_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:leaping"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_leaping_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:leaping"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_fire_resistance_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_fire_resistance"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_fire_resistance"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_invisibility_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_invisibility"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_leaping_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_leaping"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_leaping_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_leaping"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_night_vision_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_night_vision"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_night_vision_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_night_vision"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_poison_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_poison"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_poison_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_poison"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_regeneration_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_regeneration"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_slow_falling_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_slow_falling"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_slowness_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_slowness"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_strength_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_strength"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_swiftness_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_swiftness"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_swiftness_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_swiftness"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_turtle_master_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_turtle_master"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_water_breathing_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_water_breathing"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_water_breathing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_long_weakness_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:long_weakness"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_mundane_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_night_vision_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:night_vision"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_night_vision_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:night_vision"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_night_vision_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:night_vision"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_oozing_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:oozing"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:oozing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_poison_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:poison"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_poison_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:poison"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_poison_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:poison"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_poison_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:poison"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_regeneration_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:regeneration"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_regeneration_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:regeneration"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_regeneration_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:regeneration"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_slow_falling_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:slow_falling"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_slow_falling_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:slow_falling"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_slowness_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:slowness"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_slowness_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:slowness"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_slowness_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:slowness"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strength_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strength"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strength_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strength"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strength_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strength"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_harming_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_harming"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_healing_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_healing"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_healing_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_healing"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_leaping_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_leaping"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_poison_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_poison"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_poison_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_poison"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_regeneration_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_regeneration"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_slowness_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_slowness"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_strength_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_strength"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_swiftness_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_swiftness"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_strong_turtle_master_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_turtle_master"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_swiftness_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:swiftness"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_swiftness_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:swiftness"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_swiftness_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:swiftness"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_swiftness_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:swiftness"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_thick_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:thick"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:thick"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_turtle_master_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:turtle_master"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:strong_turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_turtle_master_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:turtle_master"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_turtle_master_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:turtle_master"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_blaze_powder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:blaze_powder",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_breathing_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water_breathing"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water_breathing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_breathing_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water_breathing"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_water_breathing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_breeze_rod",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:breeze_rod",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_cobweb",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:cobweb",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_ghast_tear",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:ghast_tear",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_glistering_melon_slice",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:glistering_melon_slice",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:thick"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_magma_cream",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:magma_cream",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_nether_wart",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:nether_wart",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_rabbit_foot",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:rabbit_foot",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_slime_block",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:slime_block",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_spider_eye",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:spider_eye",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_stone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:stone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_water_sugar",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
        reagent: "minecraft:sugar",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_weakness_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:weakness"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_weakness_redstone",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:weakness"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:potion", "minecraft:long_weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_weaving_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:weaving"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:weaving"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/potion_wind_charged_gunpowder",
        input: ItemSpec::with_potion("minecraft:potion", "minecraft:wind_charged"),
        reagent: "minecraft:gunpowder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:wind_charged"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_blaze_powder",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:blaze_powder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_breeze_rod",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:breeze_rod",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:wind_charged"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_cobweb",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:cobweb",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:weaving"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:awkward"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_ghast_tear",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:ghast_tear",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_glistering_melon_slice",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:glistering_melon_slice",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_golden_carrot",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:golden_carrot",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_magma_cream",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:magma_cream",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:fire_resistance"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_phantom_membrane",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:phantom_membrane",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_pufferfish",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:pufferfish",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water_breathing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_rabbit_foot",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:rabbit_foot",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_slime_block",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:slime_block",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:oozing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_stone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:stone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:infested"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_sugar",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:sugar",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_awkward_turtle_helmet",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
        reagent: "minecraft:turtle_helmet",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_fire_resistance_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:fire_resistance"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:fire_resistance"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_fire_resistance_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:fire_resistance"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_fire_resistance"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_harming_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:harming"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_harming_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:harming"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_healing_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:healing"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_healing_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:healing"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_healing_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:healing"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_infested_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:infested"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:infested"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_invisibility_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:invisibility"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_invisibility_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:invisibility"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_leaping_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:leaping"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_leaping_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:leaping"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_leaping_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:leaping"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_leaping_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:leaping"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_fire_resistance_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_fire_resistance"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion(
            "minecraft:lingering_potion",
            "minecraft:long_fire_resistance",
        ),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_invisibility_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_invisibility"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_leaping_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_leaping"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_leaping_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_leaping"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_night_vision_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_night_vision"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_night_vision_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_night_vision"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_poison_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_poison"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_poison_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_poison"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_regeneration_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_regeneration"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_slow_falling_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_slow_falling"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_slowness_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_slowness"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_strength_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_strength"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_swiftness_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_swiftness"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_swiftness_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_swiftness"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_turtle_master_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_turtle_master"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_water_breathing_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_water_breathing"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion(
            "minecraft:lingering_potion",
            "minecraft:long_water_breathing",
        ),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_long_weakness_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_weakness"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:long_weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_mundane_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_night_vision_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:night_vision"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_night_vision_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:night_vision"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:invisibility"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_night_vision_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:night_vision"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_night_vision"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_oozing_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:oozing"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:oozing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_poison_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:poison"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_poison_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:poison"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_poison_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:poison"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_poison_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:poison"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_regeneration_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:regeneration"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_regeneration_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:regeneration"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_regeneration_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:regeneration"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_regeneration"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_slow_falling_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slow_falling"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_slow_falling_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slow_falling"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_slow_falling"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_slowness_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slowness"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_slowness_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slowness"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_slowness_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slowness"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strength_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strength"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strength_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strength"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strength_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strength"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_harming_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_harming"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_healing_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_healing"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_healing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_healing_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_healing"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_leaping_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_leaping"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_leaping"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_poison_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_poison"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_poison"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_poison_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_poison"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_harming"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_regeneration_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_regeneration"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion(
            "minecraft:lingering_potion",
            "minecraft:strong_regeneration",
        ),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_slowness_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_slowness"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_strength_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_strength"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_strength"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_swiftness_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_swiftness"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:strong_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_strong_turtle_master_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_turtle_master"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion(
            "minecraft:lingering_potion",
            "minecraft:strong_turtle_master",
        ),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_swiftness_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:swiftness"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_swiftness_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:swiftness"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:slowness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_swiftness_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:swiftness"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_swiftness_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:swiftness"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_swiftness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_thick_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:thick"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:thick"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_turtle_master_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:turtle_master"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_turtle_master_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:turtle_master"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:strong_turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_turtle_master_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:turtle_master"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_turtle_master"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_blaze_powder",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:blaze_powder",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_breathing_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water_breathing"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water_breathing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_breathing_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water_breathing"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_water_breathing"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_breeze_rod",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:breeze_rod",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_cobweb",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:cobweb",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:water"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_fermented_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:fermented_spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_ghast_tear",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:ghast_tear",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_glistering_melon_slice",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:glistering_melon_slice",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_glowstone_dust",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:glowstone_dust",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:thick"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_magma_cream",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:magma_cream",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_nether_wart",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:nether_wart",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:awkward"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_rabbit_foot",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:rabbit_foot",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_slime_block",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:slime_block",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_spider_eye",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:spider_eye",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_stone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:stone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_water_sugar",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:water"),
        reagent: "minecraft:sugar",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:mundane"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_weakness_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:weakness"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_weakness_redstone",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:weakness"),
        reagent: "minecraft:redstone",
        output: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:long_weakness"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_weaving_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:weaving"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:weaving"),
    },
    BreweryRecipe {
        id: "extended_industrialization:brewery/generated/minecraft/splash_potion_wind_charged_dragon_breath",
        input: ItemSpec::with_potion("minecraft:splash_potion", "minecraft:wind_charged"),
        reagent: "minecraft:dragon_breath",
        output: ItemSpec::with_potion("minecraft:lingering_potion", "minecraft:wind_charged"),
    },
    // GENERATED_BREWERY_END
];

/// The recipe with this generated id, if the table holds it.
pub fn brewery_recipe_id(id: &str) -> Option<&'static str> {
    GENERATED_BREWERY
        .iter()
        .find(|row| row.id == id)
        .map(|row| row.id)
}

fn brewery_recipe_ref(id: &str) -> Option<&'static BreweryRecipe> {
    GENERATED_BREWERY.iter().find(|row| row.id == id)
}

/// First generated recipe a tier at `max_eu` may run whose inputs are present.
fn brewery_candidate(ports: &dyn Ports, tier: BreweryTier) -> Option<&'static BreweryRecipe> {
    GENERATED_BREWERY
        .iter()
        .find(|found| BREWERY_EU <= tier.max_eu() && found.can_start(ports, tier))
}

/// `CrafterComponent.getRecipeMaxEu` at a tier's own base and ceiling.
pub fn brewery_recipe_max_eu(
    tier: BreweryTier,
    recipe_eu: i32,
    total_eu: i64,
    efficiency: i32,
) -> i64 {
    let base = i64::from(tier.base_eu()).max(i64::from(recipe_eu));
    let overclocked = base + i64::from(efficiency) * total_eu / OVERCLOCK_DIVISOR;
    total_eu.min(overclocked.min(i64::from(tier.max_eu())))
}

/// `CrafterComponent.getRecipeMaxEfficiencyTicks` at a tier's own base and ceiling.
pub fn brewery_max_efficiency_ticks(tier: BreweryTier, recipe_eu: i32, total_eu: i64) -> i32 {
    let target = total_eu.min(i64::from(tier.max_eu()));
    if brewery_recipe_max_eu(tier, recipe_eu, total_eu, 0) >= target {
        return 0;
    }
    let base = i64::from(tier.base_eu()).max(i64::from(recipe_eu));
    let product = (target - base) * OVERCLOCK_DIVISOR;
    let ticks = (product + total_eu - 1) / total_eu;
    i32::try_from(ticks).unwrap_or(i32::MAX)
}

/// What a brewery saves, so a reload resumes the run (`CrafterComponent.readNbt`'s keys; the
/// steel tier saves no FE, its store is the steam tank).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BrewerySaved {
    /// Stored FE (the electric tier only).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
}

/// What `/extended_industrialization info` prints for a brewery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreweryStatus {
    /// Stored FE (the electric tier only).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// Progress through the active run, in thousandths.
    pub progress_permille: u16,
}

/// What one brewery tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BreweryTick {
    /// EU the tick consumed (FE on the electric tier, mB of steam on the steel tier).
    pub energy_used_eu: i64,
    /// The recipe that finished this tick, if one did.
    pub crafted: Option<&'static str>,
    /// Whether the machine ran this tick.
    pub active: bool,
}

/// A brewery's state: its tier, its FE buffer (electric only), the run in progress and the
/// overclock ticks. The slots and tanks belong to the block entity, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Brewery {
    /// The tier this machine was built at.
    pub tier: BreweryTier,
    /// Stored FE (the block entity's saved `energy`); always 0 on the steel tier.
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id; a warm machine stays locked to it.
    pub active: Option<&'static str>,
}

impl Default for Brewery {
    fn default() -> Self {
        Self::new(BreweryTier::Electric)
    }
}

impl Brewery {
    /// A fresh brewery of this tier.
    pub fn new(tier: BreweryTier) -> Self {
        Self {
            tier,
            energy: 0,
            used_eu: 0,
            recipe_energy: 0,
            recipe_max_eu: 0,
            efficiency: 0,
            max_efficiency: 0,
            active: None,
        }
    }

    /// The brewery a saved compound describes; a recipe the table no longer holds resets
    /// the run, as upstream resets `usedEnergy` for a lost recipe.
    pub fn from_saved(tier: BreweryTier, saved: &BrewerySaved) -> Self {
        let active = saved.active.and_then(brewery_recipe_id);
        let (used_eu, recipe_energy, recipe_max_eu) = match active {
            Some(_) => (
                saved.used_eu.max(0),
                saved.recipe_energy.max(0),
                saved.recipe_max_eu.max(0),
            ),
            None => (0, 0, 0),
        };
        Self {
            tier,
            energy: saved.energy.clamp(0, tier.capacity_fe()),
            used_eu,
            recipe_energy,
            recipe_max_eu,
            efficiency: saved.efficiency.max(0),
            max_efficiency: saved.max_efficiency.max(0),
            active,
        }
    }

    /// What to save.
    pub fn saved(&self) -> BrewerySaved {
        BrewerySaved {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
        }
    }

    /// Takes up to `amount` FE into the buffer, answering how many it took (nothing on the
    /// steel tier, which has no buffer).
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, self.tier.capacity_fe() - self.energy);
        self.energy += taken;
        taken
    }

    /// Whether the tier's store holds at least 1 EU (`consumeEu(1, SIMULATE) == 1`).
    fn has_one_eu(&self, ports: &dyn Ports) -> bool {
        match self.tier.steam_tank() {
            Some(tank) => ports.fluid(tank, STEAM) >= 1,
            None => self.energy >= FE_PER_EU,
        }
    }

    /// What the info command prints.
    pub fn status(&self) -> BreweryStatus {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        BreweryStatus {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick (`CrafterComponent.tickRecipe` at this tier): start a run if the
    /// store holds at least 1 EU and a recipe fits, take its inputs, feed it the tier's
    /// rate (FE on the electric tier, mB of steam on the steel tier), and finish it into
    /// the outputs.
    pub fn tick(&mut self, ports: &mut dyn Ports) -> BreweryTick {
        let tier = self.tier;
        let mut started = false;

        // START (the canning machine's tick, at this tier's numbers).
        if self.used_eu == 0 && self.has_one_eu(ports) {
            let locked = if self.efficiency > 0 {
                self.active.and_then(brewery_recipe_ref)
            } else {
                None
            };
            let candidate = locked
                .filter(|found| found.can_start(ports, tier))
                .or_else(|| brewery_candidate(ports, tier));
            if let Some(found) = candidate {
                if self.active != Some(found.id) || self.efficiency == 0 {
                    self.max_efficiency =
                        brewery_max_efficiency_ticks(tier, BREWERY_EU, found.total_eu());
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                found.take_inputs(ports, tier);
                self.active = Some(found.id);
                self.used_eu = 0;
                self.recipe_energy = found.total_eu();
                self.recipe_max_eu =
                    brewery_recipe_max_eu(tier, BREWERY_EU, self.recipe_energy, self.efficiency);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(brewery_recipe_ref) {
            self.recipe_max_eu =
                brewery_recipe_max_eu(tier, BREWERY_EU, self.recipe_energy, self.efficiency);
            if self.used_eu > 0 || started {
                let needed_eu = (self.recipe_energy - self.used_eu)
                    .max(0)
                    .min(self.recipe_max_eu);
                let moved_eu = match tier.steam_tank() {
                    // `SteamHelper.consumeSteamEu`: 1 mB of steam is 1 EU, capped at the tier.
                    Some(tank) => i64::from(ports.take_fluid(
                        tank,
                        STEAM,
                        i32::try_from(needed_eu).unwrap_or(i32::MAX),
                    )),
                    None => {
                        let moved = (needed_eu * i64::from(FE_PER_EU)).min(i64::from(self.energy))
                            / i64::from(FE_PER_EU);
                        self.energy -= i32::try_from(moved * i64::from(FE_PER_EU)).unwrap_or(0);
                        moved
                    }
                };
                self.used_eu += moved_eu;
                energy_used_eu = moved_eu;
                if self.recipe_energy > 0 && self.used_eu == self.recipe_energy {
                    found.apply_outputs(ports);
                    self.used_eu = 0;
                    finished = true;
                    crafted = Some(found.id);
                }
            }
        }
        let active = energy_used_eu > 0;

        // EFFICIENCY.
        if finished {
            if self.efficiency < self.max_efficiency {
                self.efficiency += 1;
            }
        } else if energy_used_eu < self.recipe_max_eu && self.efficiency > 0 {
            self.efficiency -= 1;
        }
        if self.efficiency == 0 && self.used_eu == 0 {
            self.active = None;
        }

        BreweryTick {
            energy_used_eu,
            crafted,
            active,
        }
    }
}

// ---------------------------------------------------------------------------
// The large furnace family (slice 12)
// ---------------------------------------------------------------------------

/// The EU percentage every multiplied machine registers by default (`EIConfig.java`
/// BatchingMachines: 0.75 for the steam furnace, the steam macerator and the electric
/// macerator; the electric furnace's coil tiers carry 0.75 in the jar's data map).
pub const BATCH_EU_PERCENT: f32 = 0.75;
/// The steam batch machines' one fluid tank: the locked steam input the tier's EU is drawn
/// from, declared on the controller in place of the shape's fluid hatches (see `notes.md`).
pub const BATCH_STEAM_TANK_MB: i32 = 16_000;

/// The EU cost transformer (`EuCostTransformers.percentage` in tesseract): the recipe's EU
/// (a tick, or the run's total) times the run's batch multiplier times the percentage,
/// truncated to a long, exactly as the Java float arithmetic casts.
pub fn batch_transform(eu: i64, multiplier: u32) -> i64 {
    (eu as f32 * multiplier as f32 * batch_eu_percent()) as i64
}

/// The registered EU percentage (`EIConfig` batching defaults, 0.75 on every machine here).
pub const fn batch_eu_percent() -> f32 {
    BATCH_EU_PERCENT
}

/// Which recipe family a batch machine runs (`MIMachineRecipeTypes.FURNACE`/`MACERATOR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchKind {
    /// Vanilla smelting converted at 2 EU (`RecipeConversions.ofSmelting`).
    Furnace,
    /// MI macerator recipes (the jar's vanilla set carried here).
    Macerator,
}

/// A large batching multiblock (`EIMachines.java:145-210`): the steam and electric furnaces
/// and macerators. The electric furnace's shape is tiered by its coil layer (cupronickel,
/// then kanthal); the others register one shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchTier {
    /// `large_steam_furnace`: fire-clay bricks under bronze plated bricks, batch 8.
    SteamFurnace,
    /// `large_electric_furnace`: heatproof casing around a coil layer, batch 16 or 32.
    ElectricFurnace,
    /// `large_steam_macerator`: three bronze-plated-brick layers, batch 8.
    SteamMacerator,
    /// `large_electric_macerator`: three steel-plated-brick layers, batch 16.
    ElectricMacerator,
}

impl BatchTier {
    /// Every tier, in registration order.
    pub const ALL: [Self; 4] = [
        Self::SteamFurnace,
        Self::ElectricFurnace,
        Self::SteamMacerator,
        Self::ElectricMacerator,
    ];

    /// The tier with this block id, if one of the four carries it.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.id() == id)
    }

    /// The block id (`EIMachines.java:154,168,179,197`).
    pub const fn id(self) -> &'static str {
        match self {
            Self::SteamFurnace => "extended_industrialization:large_steam_furnace",
            Self::ElectricFurnace => "extended_industrialization:large_electric_furnace",
            Self::SteamMacerator => "extended_industrialization:large_steam_macerator",
            Self::ElectricMacerator => "extended_industrialization:large_electric_macerator",
        }
    }

    /// Whether the tier pays its EU in millibuckets of steam out of its fluid input
    /// (`SteamHelper.consumeSteamEu`, 1 mB = 1 EU) rather than FE.
    pub const fn is_steam(self) -> bool {
        matches!(self, Self::SteamFurnace | Self::SteamMacerator)
    }

    /// The recipe family the tier runs.
    pub const fn kind(self) -> BatchKind {
        match self {
            Self::SteamFurnace | Self::ElectricFurnace => BatchKind::Furnace,
            Self::SteamMacerator | Self::ElectricMacerator => BatchKind::Macerator,
        }
    }

    /// How many shapes the tier registers: the electric furnace's two coil tiers, one else.
    pub const fn shape_count(self) -> usize {
        match self {
            Self::ElectricFurnace => 2,
            _ => 1,
        }
    }

    /// The batch size of one shape (`EIConfig` defaults 8/8/16; the electric furnace's
    /// data-map tiers 16 cupronickel, 32 kanthal).
    pub const fn max_multiplier(self, shape_index: usize) -> u32 {
        match self {
            Self::SteamFurnace | Self::SteamMacerator => 8,
            Self::ElectricMacerator => 16,
            Self::ElectricFurnace => {
                if shape_index == 0 {
                    16
                } else {
                    32
                }
            }
        }
    }

    /// The tier's base rate (`MachineTier` `baseEu`; the steam abstract's bronze 2 EU).
    pub const fn base_eu(self) -> i32 {
        match self {
            Self::SteamFurnace | Self::SteamMacerator => 2,
            _ => BASE_EU,
        }
    }

    /// The tier's ceiling (`MachineTier` `maxEu`; the steam abstract's base again).
    pub const fn max_eu(self) -> i32 {
        match self {
            Self::SteamFurnace | Self::SteamMacerator => 2,
            _ => MAX_EU,
        }
    }

    /// The FE buffer's capacity: the LV tier's 3,200 EU on the electric machines, none else.
    pub const fn capacity_fe(self) -> i32 {
        match self {
            Self::SteamFurnace | Self::SteamMacerator => 0,
            _ => CAPACITY_FE,
        }
    }

    /// Tank capacities in saved order: the locked steam input alone on a steam tier; the
    /// electric machines' recipes carry no fluids, so they declare no tank.
    pub const fn tank_capacities(self) -> &'static [i32] {
        match self {
            Self::SteamFurnace | Self::SteamMacerator => &[BATCH_STEAM_TANK_MB],
            _ => &[],
        }
    }

    /// The steam tank's index, on a steam tier.
    pub const fn steam_tank(self) -> Option<usize> {
        match self {
            Self::SteamFurnace | Self::SteamMacerator => Some(0),
            _ => None,
        }
    }
}

/// One block of a batch shape, at its template offset from the controller
/// (`ShapeTemplate` coordinates: x -1..=1, z 0..=2, controller `(0, 0, 0)` removed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchMember {
    /// The template offset `(x, y, z)`.
    pub offset: [i32; 3],
    /// The block id the member must be (this package's namespace for upstream MI casings).
    pub block: &'static str,
}

fn batch_layer(members: &mut Vec<BatchMember>, y: i32, block: &'static str, hollow: bool) {
    for x in -1..=1 {
        for z in 0..=2 {
            if hollow && x == 0 && z == 1 {
                continue;
            }
            if x == 0 && y == 0 && z == 0 {
                continue;
            }
            members.push(BatchMember {
                offset: [x, y, z],
                block,
            });
        }
    }
}

/// A batch shape's template (`EIMachines.java:145-210`): the steam furnace's fire-clay layer
/// under two bronze-plated layers (the controller layer hollow), the electric furnace's
/// heatproof layers around a hollow coil layer, and the macerators' three roofed layers of
/// plated bricks (ends full, middle hollow). Hatch-flagged positions upstream take hatches
/// or casing; this port matches casing only (see `notes.md`).
pub fn batch_shape(tier: BatchTier, shape_index: usize) -> Vec<BatchMember> {
    let mut members = Vec::new();
    match tier {
        BatchTier::SteamFurnace => {
            batch_layer(
                &mut members,
                -1,
                "extended_industrialization:fire_clay_bricks",
                false,
            );
            batch_layer(
                &mut members,
                0,
                "extended_industrialization:bronze_plated_bricks",
                true,
            );
            batch_layer(
                &mut members,
                1,
                "extended_industrialization:bronze_plated_bricks",
                false,
            );
        }
        BatchTier::ElectricFurnace => {
            let coil = if shape_index == 0 {
                "extended_industrialization:cupronickel_coil"
            } else {
                "extended_industrialization:kanthal_coil"
            };
            batch_layer(
                &mut members,
                0,
                "extended_industrialization:heatproof_machine_casing",
                false,
            );
            batch_layer(&mut members, 1, coil, true);
            batch_layer(
                &mut members,
                2,
                "extended_industrialization:heatproof_machine_casing",
                false,
            );
        }
        BatchTier::SteamMacerator => {
            batch_layer(
                &mut members,
                -1,
                "extended_industrialization:bronze_plated_bricks",
                false,
            );
            batch_layer(
                &mut members,
                0,
                "extended_industrialization:bronze_plated_bricks",
                true,
            );
            batch_layer(
                &mut members,
                1,
                "extended_industrialization:bronze_plated_bricks",
                false,
            );
        }
        BatchTier::ElectricMacerator => {
            batch_layer(
                &mut members,
                -1,
                "extended_industrialization:steel_plated_bricks",
                false,
            );
            batch_layer(
                &mut members,
                0,
                "extended_industrialization:steel_plated_bricks",
                true,
            );
            batch_layer(
                &mut members,
                1,
                "extended_industrialization:steel_plated_bricks",
                false,
            );
        }
    }
    members
}

/// Whether the blocks `block_at` reports complete one batch shape, block for block (MI's
/// `ShapeMatcher` rotation, the farmers' rule).
pub fn batch_shape_matches(
    tier: BatchTier,
    shape_index: usize,
    facing: &str,
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> bool {
    batch_shape(tier, shape_index).into_iter().all(|member| {
        let pos = farmer_to_world(controller, facing, member.offset);
        block_at(pos).as_deref() == Some(member.block)
    })
}

/// The index of the first registered shape `block_at` completes, if any (the electric
/// furnace's cupronickel shape is index 0, its kanthal shape 1).
pub fn batch_formed_shape(
    tier: BatchTier,
    facing: &str,
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> Option<usize> {
    (0..tier.shape_count())
        .find(|&index| batch_shape_matches(tier, index, facing, controller, block_at))
}

/// One batch recipe: one item input (times the batch multiplier) in, one item output out,
/// at `eu` a tick for `duration` ticks before the multiplier and percentage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchRecipe {
    /// The recipe's id, saved in the block entity's compound.
    pub id: &'static str,
    /// The item one run takes.
    pub input: &'static str,
    /// How many of it one run takes.
    pub input_amount: u32,
    /// The item one run gives.
    pub output: &'static str,
    /// How many of it one run gives.
    pub output_amount: u32,
    /// EU a tick before the tier's base rate, multiplier and percentage (`eu`).
    pub eu: i32,
    /// Ticks at `eu` before the overclock (`duration`).
    pub duration: i32,
}

impl BatchRecipe {
    /// The energy one single run costs, `eu * duration`, before batching.
    pub fn total_eu(&self) -> i64 {
        i64::from(self.eu) * i64::from(self.duration)
    }
}

/// The furnace family: every vanilla smelting recipe at 26.3 converted at 2 EU with the
/// smelting cooking time (`RecipeConversions.ofSmelting`, MI's `FurnaceMachineRecipeType`
/// list is its own machine recipes — none in the jar — plus these rows), regenerated by
/// `tools/gen_furnace_recipes.py`. Tag-ingredient smelting rows are not carried.
pub const GENERATED_FURNACE: &[BatchRecipe] = &[
    // GENERATED_FURNACE_BEGIN
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/baked_potato",
        input: "minecraft:potato",
        input_amount: 1,
        output: "minecraft:baked_potato",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/black_glazed_terracotta",
        input: "minecraft:black_terracotta",
        input_amount: 1,
        output: "minecraft:black_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/blue_glazed_terracotta",
        input: "minecraft:blue_terracotta",
        input_amount: 1,
        output: "minecraft:blue_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/brick",
        input: "minecraft:clay_ball",
        input_amount: 1,
        output: "minecraft:brick",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/brown_glazed_terracotta",
        input: "minecraft:brown_terracotta",
        input_amount: 1,
        output: "minecraft:brown_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/coal_from_smelting_coal_ore",
        input: "minecraft:coal_ore",
        input_amount: 1,
        output: "minecraft:coal",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/coal_from_smelting_deepslate_coal_ore",
        input: "minecraft:deepslate_coal_ore",
        input_amount: 1,
        output: "minecraft:coal",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cooked_beef",
        input: "minecraft:beef",
        input_amount: 1,
        output: "minecraft:cooked_beef",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cooked_chicken",
        input: "minecraft:chicken",
        input_amount: 1,
        output: "minecraft:cooked_chicken",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cooked_cod",
        input: "minecraft:cod",
        input_amount: 1,
        output: "minecraft:cooked_cod",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cooked_mutton",
        input: "minecraft:mutton",
        input_amount: 1,
        output: "minecraft:cooked_mutton",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cooked_porkchop",
        input: "minecraft:porkchop",
        input_amount: 1,
        output: "minecraft:cooked_porkchop",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cooked_rabbit",
        input: "minecraft:rabbit",
        input_amount: 1,
        output: "minecraft:cooked_rabbit",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cooked_salmon",
        input: "minecraft:salmon",
        input_amount: 1,
        output: "minecraft:cooked_salmon",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/copper_ingot_from_smelting_copper_ore",
        input: "minecraft:copper_ore",
        input_amount: 1,
        output: "minecraft:copper_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/copper_ingot_from_smelting_deepslate_copper_ore",
        input: "minecraft:deepslate_copper_ore",
        input_amount: 1,
        output: "minecraft:copper_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/copper_ingot_from_smelting_raw_copper",
        input: "minecraft:raw_copper",
        input_amount: 1,
        output: "minecraft:copper_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cracked_deepslate_bricks",
        input: "minecraft:deepslate_bricks",
        input_amount: 1,
        output: "minecraft:cracked_deepslate_bricks",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cracked_deepslate_tiles",
        input: "minecraft:deepslate_tiles",
        input_amount: 1,
        output: "minecraft:cracked_deepslate_tiles",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cracked_nether_bricks",
        input: "minecraft:nether_bricks",
        input_amount: 1,
        output: "minecraft:cracked_nether_bricks",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cracked_polished_blackstone_bricks",
        input: "minecraft:polished_blackstone_bricks",
        input_amount: 1,
        output: "minecraft:cracked_polished_blackstone_bricks",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cracked_stone_bricks",
        input: "minecraft:stone_bricks",
        input_amount: 1,
        output: "minecraft:cracked_stone_bricks",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/cyan_glazed_terracotta",
        input: "minecraft:cyan_terracotta",
        input_amount: 1,
        output: "minecraft:cyan_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/deepslate",
        input: "minecraft:cobbled_deepslate",
        input_amount: 1,
        output: "minecraft:deepslate",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/diamond_from_smelting_deepslate_diamond_ore",
        input: "minecraft:deepslate_diamond_ore",
        input_amount: 1,
        output: "minecraft:diamond",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/diamond_from_smelting_diamond_ore",
        input: "minecraft:diamond_ore",
        input_amount: 1,
        output: "minecraft:diamond",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/dried_kelp_from_smelting",
        input: "minecraft:kelp",
        input_amount: 1,
        output: "minecraft:dried_kelp",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/emerald_from_smelting_deepslate_emerald_ore",
        input: "minecraft:deepslate_emerald_ore",
        input_amount: 1,
        output: "minecraft:emerald",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/emerald_from_smelting_emerald_ore",
        input: "minecraft:emerald_ore",
        input_amount: 1,
        output: "minecraft:emerald",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/gold_ingot_from_smelting_deepslate_gold_ore",
        input: "minecraft:deepslate_gold_ore",
        input_amount: 1,
        output: "minecraft:gold_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/gold_ingot_from_smelting_gold_ore",
        input: "minecraft:gold_ore",
        input_amount: 1,
        output: "minecraft:gold_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/gold_ingot_from_smelting_nether_gold_ore",
        input: "minecraft:nether_gold_ore",
        input_amount: 1,
        output: "minecraft:gold_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/gold_ingot_from_smelting_raw_gold",
        input: "minecraft:raw_gold",
        input_amount: 1,
        output: "minecraft:gold_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/gray_glazed_terracotta",
        input: "minecraft:gray_terracotta",
        input_amount: 1,
        output: "minecraft:gray_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/green_dye",
        input: "minecraft:cactus",
        input_amount: 1,
        output: "minecraft:green_dye",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/green_glazed_terracotta",
        input: "minecraft:green_terracotta",
        input_amount: 1,
        output: "minecraft:green_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/iron_ingot_from_smelting_deepslate_iron_ore",
        input: "minecraft:deepslate_iron_ore",
        input_amount: 1,
        output: "minecraft:iron_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/iron_ingot_from_smelting_iron_ore",
        input: "minecraft:iron_ore",
        input_amount: 1,
        output: "minecraft:iron_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/iron_ingot_from_smelting_raw_iron",
        input: "minecraft:raw_iron",
        input_amount: 1,
        output: "minecraft:iron_ingot",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/lapis_lazuli_from_smelting_deepslate_lapis_ore",
        input: "minecraft:deepslate_lapis_ore",
        input_amount: 1,
        output: "minecraft:lapis_lazuli",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/lapis_lazuli_from_smelting_lapis_ore",
        input: "minecraft:lapis_ore",
        input_amount: 1,
        output: "minecraft:lapis_lazuli",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/light_blue_glazed_terracotta",
        input: "minecraft:light_blue_terracotta",
        input_amount: 1,
        output: "minecraft:light_blue_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/light_gray_glazed_terracotta",
        input: "minecraft:light_gray_terracotta",
        input_amount: 1,
        output: "minecraft:light_gray_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/lime_dye_from_smelting",
        input: "minecraft:sea_pickle",
        input_amount: 1,
        output: "minecraft:lime_dye",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/lime_glazed_terracotta",
        input: "minecraft:lime_terracotta",
        input_amount: 1,
        output: "minecraft:lime_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/magenta_glazed_terracotta",
        input: "minecraft:magenta_terracotta",
        input_amount: 1,
        output: "minecraft:magenta_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/nether_brick",
        input: "minecraft:netherrack",
        input_amount: 1,
        output: "minecraft:nether_brick",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/netherite_scrap",
        input: "minecraft:ancient_debris",
        input_amount: 1,
        output: "minecraft:netherite_scrap",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/orange_glazed_terracotta",
        input: "minecraft:orange_terracotta",
        input_amount: 1,
        output: "minecraft:orange_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/pink_glazed_terracotta",
        input: "minecraft:pink_terracotta",
        input_amount: 1,
        output: "minecraft:pink_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/popped_chorus_fruit",
        input: "minecraft:chorus_fruit",
        input_amount: 1,
        output: "minecraft:popped_chorus_fruit",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/purple_glazed_terracotta",
        input: "minecraft:purple_terracotta",
        input_amount: 1,
        output: "minecraft:purple_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/quartz",
        input: "minecraft:nether_quartz_ore",
        input_amount: 1,
        output: "minecraft:quartz",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/red_glazed_terracotta",
        input: "minecraft:red_terracotta",
        input_amount: 1,
        output: "minecraft:red_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/redstone_from_smelting_deepslate_redstone_ore",
        input: "minecraft:deepslate_redstone_ore",
        input_amount: 1,
        output: "minecraft:redstone",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/redstone_from_smelting_redstone_ore",
        input: "minecraft:redstone_ore",
        input_amount: 1,
        output: "minecraft:redstone",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/resin_brick",
        input: "minecraft:resin_clump",
        input_amount: 1,
        output: "minecraft:resin_brick",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/smooth_basalt",
        input: "minecraft:basalt",
        input_amount: 1,
        output: "minecraft:smooth_basalt",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/smooth_quartz",
        input: "minecraft:quartz_block",
        input_amount: 1,
        output: "minecraft:smooth_quartz",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/smooth_red_sandstone",
        input: "minecraft:red_sandstone",
        input_amount: 1,
        output: "minecraft:smooth_red_sandstone",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/smooth_sandstone",
        input: "minecraft:sandstone",
        input_amount: 1,
        output: "minecraft:smooth_sandstone",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/smooth_stone",
        input: "minecraft:stone",
        input_amount: 1,
        output: "minecraft:smooth_stone",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/sponge",
        input: "minecraft:wet_sponge",
        input_amount: 1,
        output: "minecraft:sponge",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/stone",
        input: "minecraft:cobblestone",
        input_amount: 1,
        output: "minecraft:stone",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/terracotta",
        input: "minecraft:clay",
        input_amount: 1,
        output: "minecraft:terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/white_glazed_terracotta",
        input: "minecraft:white_terracotta",
        input_amount: 1,
        output: "minecraft:white_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    BatchRecipe {
        id: "extended_industrialization:furnace/generated/minecraft/yellow_glazed_terracotta",
        input: "minecraft:yellow_terracotta",
        input_amount: 1,
        output: "minecraft:yellow_glazed_terracotta",
        output_amount: 1,
        eu: 2,
        duration: 200,
    },
    // GENERATED_FURNACE_END
];

/// The macerator rows carried: the MI jar's `vanilla_recipes/macerator/` set over plain
/// vanilla items (2 EU a run; 100 ticks, the ancient-debris row 800), every output certain.
/// Tag-input rows (`c:dusts/lapis`, `minecraft:wool`) and the rows over this mod's own
/// dusts are not carried (see `notes.md`).
pub const MACERATOR_RECIPES: &[BatchRecipe] = &[
    BatchRecipe {
        id: "extended_industrialization:macerator/blaze_dust",
        input: "minecraft:blaze_rod",
        input_amount: 1,
        output: "minecraft:blaze_powder",
        output_amount: 4,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/bone_meal_from_block",
        input: "minecraft:bone_block",
        input_amount: 1,
        output: "minecraft:bone_meal",
        output_amount: 9,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/bone_meal_from_bone",
        input: "minecraft:bone",
        input_amount: 1,
        output: "minecraft:bone_meal",
        output_amount: 6,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/clay_ball",
        input: "minecraft:clay",
        input_amount: 1,
        output: "minecraft:clay_ball",
        output_amount: 4,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/cobbled_deepslate",
        input: "minecraft:deepslate",
        input_amount: 1,
        output: "minecraft:cobbled_deepslate",
        output_amount: 1,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/gilded_blackstone",
        input: "minecraft:gilded_blackstone",
        input_amount: 1,
        output: "minecraft:gold_nugget",
        output_amount: 8,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/glowstone_dust",
        input: "minecraft:glowstone",
        input_amount: 1,
        output: "minecraft:glowstone_dust",
        output_amount: 4,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/cobblestone_to_gravel",
        input: "minecraft:cobblestone",
        input_amount: 1,
        output: "minecraft:gravel",
        output_amount: 1,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/netherite_scrap",
        input: "minecraft:ancient_debris",
        input_amount: 1,
        output: "minecraft:netherite_scrap",
        output_amount: 2,
        eu: 2,
        duration: 800,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/red_sandstone_to_sand",
        input: "minecraft:red_sandstone",
        input_amount: 1,
        output: "minecraft:red_sand",
        output_amount: 4,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/gravel_to_sand",
        input: "minecraft:gravel",
        input_amount: 1,
        output: "minecraft:sand",
        output_amount: 1,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/sandstone_to_sand",
        input: "minecraft:sandstone",
        input_amount: 1,
        output: "minecraft:sand",
        output_amount: 4,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/stone_to_cobblestone",
        input: "minecraft:stone",
        input_amount: 1,
        output: "minecraft:cobblestone",
        output_amount: 1,
        eu: 2,
        duration: 100,
    },
    BatchRecipe {
        id: "extended_industrialization:macerator/sugar",
        input: "minecraft:sugar_cane",
        input_amount: 1,
        output: "minecraft:sugar",
        output_amount: 3,
        eu: 2,
        duration: 100,
    },
];

/// The recipe table of one family.
pub fn batch_recipes(kind: BatchKind) -> &'static [BatchRecipe] {
    match kind {
        BatchKind::Furnace => GENERATED_FURNACE,
        BatchKind::Macerator => MACERATOR_RECIPES,
    }
}

/// The recipe of `kind` with this id, if either table still holds it.
pub fn batch_recipe_id(kind: BatchKind, id: &str) -> Option<&'static BatchRecipe> {
    batch_recipes(kind).iter().find(|recipe| recipe.id == id)
}

/// The batch multiplier upstream computes for a recipe (`MultipliedCrafterComponent`):
/// capped by the inputs present and by the largest batch whose outputs all fit, never
/// above the shape's maximum. `None` when no batch can start (no input, or nothing fits).
fn batch_multiplier(recipe: &BatchRecipe, ports: &dyn Ports, max_multiplier: u32) -> Option<u32> {
    if max_multiplier <= 1 {
        return Some(1);
    }
    let input_multiplier = (ports.count(&ItemSpec::plain(recipe.input))
        / recipe.input_amount.max(1))
    .min(max_multiplier);
    if input_multiplier == 0 {
        return None;
    }
    // `calculateItemOutputRecipeMultiplier`: binary search for the largest fitting batch.
    let mut multiplier = 1u32;
    let mut maximum = max_multiplier;
    while multiplier < maximum {
        let middle = (multiplier + maximum).div_ceil(2);
        let wanted = recipe.output_amount.saturating_mul(middle);
        if ports.room(&ItemSpec::plain(recipe.output), wanted) >= wanted {
            multiplier = middle;
        } else {
            maximum = middle - 1;
        }
    }
    let chosen = input_multiplier.min(multiplier).max(1);
    // Upstream's floor of 1 still has to pass `canStartRecipe`'s output simulation: a batch
    // whose outputs do not fit even once does not start.
    let wanted = recipe.output_amount.saturating_mul(chosen);
    if ports.room(&ItemSpec::plain(recipe.output), wanted) < wanted {
        return None;
    }
    Some(chosen)
}

/// `getRecipeMaxEu` under the multiplied transformer: the base and recipe rates and the
/// tier ceiling all pass through the multiplier and percentage; the total is the
/// transformed one.
pub fn batch_recipe_max_eu(
    tier: BatchTier,
    recipe_eu: i32,
    total_eu: i64,
    efficiency: i32,
    multiplier: u32,
) -> i64 {
    let base = batch_transform(i64::from(tier.base_eu()), multiplier)
        .max(batch_transform(i64::from(recipe_eu), multiplier));
    let overclocked = base + i64::from(efficiency) * total_eu / OVERCLOCK_DIVISOR;
    total_eu.min(overclocked.min(batch_transform(i64::from(tier.max_eu()), multiplier)))
}

/// `getRecipeMaxEfficiencyTicks` under the transformer.
pub fn batch_max_efficiency_ticks(
    tier: BatchTier,
    recipe_eu: i32,
    total_eu: i64,
    multiplier: u32,
) -> i32 {
    let target = total_eu.min(batch_transform(i64::from(tier.max_eu()), multiplier));
    if batch_recipe_max_eu(tier, recipe_eu, total_eu, 0, multiplier) >= target {
        return 0;
    }
    let base = batch_transform(i64::from(tier.base_eu()), multiplier)
        .max(batch_transform(i64::from(recipe_eu), multiplier));
    let product = (target - base) * OVERCLOCK_DIVISOR;
    let ticks = (product + total_eu - 1) / total_eu.max(1);
    i32::try_from(ticks).unwrap_or(i32::MAX)
}

/// What a batch machine saves, so a reload resumes the run (the multiplier upstream saves
/// as `recipeMultiplier`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BatchSaved {
    /// Stored FE (the electric tiers only).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all (transformed).
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// The active run's batch multiplier.
    pub multiplier: u32,
}

/// What `/extended_industrialization info` prints for a batch machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchStatus {
    /// Stored FE.
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// The active run's batch multiplier.
    pub multiplier: u32,
    /// Progress through the active run, in thousandths.
    pub progress_permille: u16,
}

/// What one batch tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BatchTick {
    /// EU the tick consumed (FE on the electric tiers, mB of steam on a steam tier).
    pub energy_used_eu: i64,
    /// The recipe that finished this tick, if one did.
    pub crafted: Option<&'static str>,
    /// Whether the machine ran this tick.
    pub active: bool,
}

/// A batch machine's state: its tier, its FE buffer (electric only), the run in progress
/// with its multiplier, and the overclock ticks. The slots and tanks belong to the block
/// entity, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchMachine {
    /// The tier this machine was built at.
    pub tier: BatchTier,
    /// Stored FE (the block entity's saved `energy`); always 0 on a steam tier.
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id; a warm machine stays locked to it.
    pub active: Option<&'static str>,
    /// The active run's batch multiplier.
    pub multiplier: u32,
}

impl Default for BatchMachine {
    fn default() -> Self {
        Self::new(BatchTier::ElectricFurnace)
    }
}

impl BatchMachine {
    /// A fresh batch machine of this tier.
    pub fn new(tier: BatchTier) -> Self {
        Self {
            tier,
            energy: 0,
            used_eu: 0,
            recipe_energy: 0,
            recipe_max_eu: 0,
            efficiency: 0,
            max_efficiency: 0,
            active: None,
            multiplier: 0,
        }
    }

    /// The machine a saved compound describes; a recipe the tables no longer hold resets
    /// the run, as upstream resets `usedEnergy` for a lost recipe.
    pub fn from_saved(tier: BatchTier, saved: &BatchSaved) -> Self {
        let active = saved.active.and_then(|id| batch_recipe_id(tier.kind(), id));
        let (used_eu, recipe_energy, recipe_max_eu, multiplier) = match active {
            Some(_) => (
                saved.used_eu.max(0),
                saved.recipe_energy.max(0),
                saved.recipe_max_eu.max(0),
                saved.multiplier.max(1),
            ),
            // Keep the last finished run's multiplier for the readout; the next start
            // always recalculates it from the inputs present.
            None => (0, 0, 0, saved.multiplier),
        };
        Self {
            tier,
            energy: saved.energy.clamp(0, tier.capacity_fe()),
            used_eu,
            recipe_energy,
            recipe_max_eu,
            efficiency: saved.efficiency.max(0),
            max_efficiency: saved.max_efficiency.max(0),
            active: active.map(|recipe| recipe.id),
            multiplier,
        }
    }

    /// What to save.
    pub fn saved(&self) -> BatchSaved {
        BatchSaved {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
            multiplier: self.multiplier,
        }
    }

    /// Takes up to `amount` FE into the buffer, answering how many it took (nothing on a
    /// steam tier, which has no buffer).
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, self.tier.capacity_fe() - self.energy);
        self.energy += taken;
        taken
    }

    /// Whether the tier's store holds at least 1 EU (`consumeEu(1, SIMULATE) == 1`).
    fn has_one_eu(&self, ports: &dyn Ports) -> bool {
        match self.tier.steam_tank() {
            Some(tank) => ports.fluid(tank, STEAM) >= 1,
            None => self.energy >= FE_PER_EU,
        }
    }

    /// What the info command prints.
    pub fn status(&self) -> BatchStatus {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        BatchStatus {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
            multiplier: self.multiplier,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick (`AbstractMultipliedCraftingMultiblockBlockEntity.tick`): with no
    /// matched shape nothing is spent and the efficiency ticks decay; matched, a run starts
    /// when the store holds at least 1 EU and a recipe fits at some batch multiplier, takes
    /// that many inputs at once, and finishes that many outputs at the transformed total.
    pub fn tick(&mut self, ports: &mut dyn Ports, formed_shape: Option<usize>) -> BatchTick {
        let tier = self.tier;
        let Some(shape_index) = formed_shape else {
            if self.efficiency > 0 {
                self.efficiency -= 1;
            }
            if self.efficiency == 0 && self.used_eu == 0 {
                self.active = None;
            }
            return BatchTick::default();
        };
        let max_multiplier = tier.max_multiplier(shape_index);
        let mut started = false;

        // START.
        if self.used_eu == 0 && self.has_one_eu(ports) {
            let locked = if self.efficiency > 0 {
                self.active.and_then(|id| batch_recipe_id(tier.kind(), id))
            } else {
                None
            };
            let candidate = locked
                .and_then(|recipe| {
                    batch_multiplier(recipe, ports, max_multiplier)
                        .map(|multiplier| (recipe, multiplier))
                })
                .or_else(|| {
                    batch_recipes(tier.kind())
                        .iter()
                        .filter(|recipe| recipe.eu <= tier.max_eu())
                        .find_map(|recipe| {
                            batch_multiplier(recipe, ports, max_multiplier)
                                .map(|multiplier| (recipe, multiplier))
                        })
                });
            if let Some((found, multiplier)) = candidate {
                let total = batch_transform(found.total_eu(), multiplier);
                if self.active != Some(found.id) || self.efficiency == 0 {
                    self.max_efficiency =
                        batch_max_efficiency_ticks(tier, found.eu, total, multiplier);
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                ports.take(
                    &ItemSpec::plain(found.input),
                    found.input_amount.saturating_mul(multiplier),
                );
                self.active = Some(found.id);
                self.used_eu = 0;
                self.multiplier = multiplier;
                self.recipe_energy = total;
                self.recipe_max_eu =
                    batch_recipe_max_eu(tier, found.eu, total, self.efficiency, multiplier);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(|id| batch_recipe_id(tier.kind(), id)) {
            self.recipe_max_eu = batch_recipe_max_eu(
                tier,
                found.eu,
                self.recipe_energy,
                self.efficiency,
                self.multiplier,
            );
            if self.used_eu > 0 || started {
                let needed_eu = (self.recipe_energy - self.used_eu)
                    .max(0)
                    .min(self.recipe_max_eu);
                let moved_eu = match tier.steam_tank() {
                    Some(tank) => i64::from(ports.take_fluid(
                        tank,
                        STEAM,
                        i32::try_from(needed_eu).unwrap_or(i32::MAX),
                    )),
                    None => {
                        let moved = (needed_eu * i64::from(FE_PER_EU)).min(i64::from(self.energy))
                            / i64::from(FE_PER_EU);
                        self.energy -= i32::try_from(moved * i64::from(FE_PER_EU)).unwrap_or(0);
                        moved
                    }
                };
                self.used_eu += moved_eu;
                energy_used_eu = moved_eu;
                if self.recipe_energy > 0 && self.used_eu == self.recipe_energy {
                    let leftover = ports.put(
                        &ItemSpec::plain(found.output),
                        found.output_amount.saturating_mul(self.multiplier),
                    );
                    debug_assert_eq!(leftover, 0, "a batch output without room is lost");
                    self.used_eu = 0;
                    finished = true;
                    crafted = Some(found.id);
                }
            }
        }
        let active = energy_used_eu > 0;

        // EFFICIENCY.
        if finished {
            if self.efficiency < self.max_efficiency {
                self.efficiency += 1;
            }
        } else if energy_used_eu < self.recipe_max_eu && self.efficiency > 0 {
            self.efficiency -= 1;
        }
        if self.efficiency == 0 && self.used_eu == 0 {
            self.active = None;
        }

        BatchTick {
            energy_used_eu,
            crafted,
            active,
        }
    }
}

// ---------------------------------------------------------------------------
// The processing array (slice 13)
// ---------------------------------------------------------------------------

/// The processing array's block id (`EIMachines.java:140`).
pub const ARRAY_MACHINE_ID: &str = "extended_industrialization:processing_array";
/// The casing the array's shape is built from, in this package's namespace (upstream's is MI's
/// `clean_stainless_steel_machine_casing`; a package may only own its namespace, slice 11).
pub const ARRAY_CASING_ID: &str = "extended_industrialization:clean_stainless_steel_machine_casing";
/// The pipe casing at the shape's centre column, likewise in this package's namespace
/// (upstream MI's `stainless_steel_machine_casing_pipe`).
pub const ARRAY_PIPE_ID: &str = "extended_industrialization:stainless_steel_machine_casing_pipe";
/// The registered shapes (`ProcessingArrayBlockEntity` `SPLIT`): depths 3, 5, 7, 9.
pub const ARRAY_SHAPE_COUNT: usize = 4;
/// The EU percentage the array registers by default (`EIConfig.batchingMachines`
/// `processingArrayEU` returns 1): a batch costs the full multiplied recipe EU.
pub const ARRAY_EU_PERCENT: f32 = 1.0;

/// The array's EU transformer at its default percentage: the recipe's EU (a tick, or the run's
/// total) times the run's batch multiplier times 1.0, truncated to a long, as upstream casts.
pub fn array_transform(eu: i64, multiplier: u32) -> i64 {
    (eu as f32 * multiplier as f32 * ARRAY_EU_PERCENT) as i64
}

/// How many machines a shape's slot stacks at most (`getMachineStackSize`: 8 * 2^index).
pub const fn array_machine_cap(shape_index: usize) -> u32 {
    match shape_index {
        0 => 8,
        1 => 16,
        2 => 32,
        _ => 64,
    }
}

/// A shape's depth in blocks (`size` starts at 3 and grows by 2 a tier).
pub const fn array_shape_depth(shape_index: usize) -> i32 {
    3 + 2 * shape_index as i32
}

/// A machine family the array's slot accepts, by the block that was placed in it
/// (`ProcessingArrayMachineSlot.isMachine`: a `MachineBlock` whose block entity is an
/// `ElectricCraftingMachineBlockEntity`, item not in the (empty by default)
/// `processing_array_blacklist` tag). Of this port's blocks that is the electric canning
/// machine, the electric composter and the electric brewery; the array runs the placed
/// machine's recipe type (`ProcessingArrayBlockEntity.getRecipeType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrayFamily {
    /// `electric_canning_machine`: the canning recipe type.
    Canning,
    /// `electric_composter`: the composter recipe type.
    Composter,
    /// `electric_brewery`: the brewery recipe type.
    Brewery,
}

impl ArrayFamily {
    /// Every accepted family, in the slot's terms.
    pub const ALL: [Self; 3] = [Self::Canning, Self::Composter, Self::Brewery];

    /// The family a placed machine block belongs to, if the array accepts it.
    pub fn from_machine_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|family| family.machine_id() == id)
    }

    /// The accepted machine block's id (this port registers only the electric tier of each
    /// family, which is the tier whose block entity is electric crafting upstream).
    pub const fn machine_id(self) -> &'static str {
        match self {
            Self::Canning => MACHINE_ID,
            Self::Composter => "extended_industrialization:electric_composter",
            Self::Brewery => "extended_industrialization:electric_brewery",
        }
    }

    /// The recipe type the placed machine carries (`getMachine(...).recipeType()`).
    pub const fn recipe_type_id(self) -> &'static str {
        match self {
            Self::Canning => "extended_industrialization:canning_machine",
            Self::Composter => "extended_industrialization:composter",
            Self::Brewery => "extended_industrialization:brewery",
        }
    }
}

/// What one position of an array shape must hold (`ProcessingArrayBlockEntity`'s static
/// builder): clean stainless casing, pipe casing down the centre (`x == 0, y == 0`), or a
/// glass block at the middle row's sides (`x != 0, y == 0`). Hatch flags upstream sit on the
/// casing positions (front ENERGY_INPUT, top ITEM+FLUID_INPUT, bottom ITEM+FLUID_OUTPUT);
/// this port matches casing there and carries the equivalent slots, tanks and buffer on the
/// controller, as the farmers and batch machines do (see `notes.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrayBlock {
    /// The clean stainless steel machine casing of this package.
    Casing,
    /// The stainless steel machine casing pipe of this package, the centre column.
    Pipe,
    /// A glass block (`PredicateSimpleMember` on the common `glass_blocks` tag, glass itself
    /// as its fallback): the vanilla glass blocks count.
    Glass,
}

/// One block of an array shape, at its template offset from the controller (template
/// coordinates: x -1..=1, y -1..=1, z 0..depth-1, the controller `(0, 0, 0)` removed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArrayMember {
    /// The template offset `(x, y, z)`.
    pub offset: [i32; 3],
    /// What must stand there.
    pub block: ArrayBlock,
}

/// Whether a vanilla glass block can fill a shape's glass position.
pub fn is_array_glass(id: &str) -> bool {
    matches!(
        id,
        "minecraft:glass"
            | "minecraft:tinted_glass"
            | "minecraft:white_stained_glass"
            | "minecraft:orange_stained_glass"
            | "minecraft:magenta_stained_glass"
            | "minecraft:light_blue_stained_glass"
            | "minecraft:yellow_stained_glass"
            | "minecraft:lime_stained_glass"
            | "minecraft:pink_stained_glass"
            | "minecraft:gray_stained_glass"
            | "minecraft:light_gray_stained_glass"
            | "minecraft:cyan_stained_glass"
            | "minecraft:purple_stained_glass"
            | "minecraft:blue_stained_glass"
            | "minecraft:brown_stained_glass"
            | "minecraft:green_stained_glass"
            | "minecraft:red_stained_glass"
            | "minecraft:black_stained_glass"
    )
}

/// An array shape's template (`ProcessingArrayBlockEntity`'s static builder): for each depth
/// layer, casing everywhere except the centre pipe column and the glass middle-row sides.
pub fn array_shape(shape_index: usize) -> Vec<ArrayMember> {
    let depth = array_shape_depth(shape_index);
    let mut members = Vec::new();
    for z in 0..depth {
        for x in -1..=1 {
            for y in -1..=1 {
                if x == 0 && y == 0 && z == 0 {
                    continue;
                }
                let block = if x == 0 && y == 0 {
                    ArrayBlock::Pipe
                } else if y == 0 {
                    ArrayBlock::Glass
                } else {
                    ArrayBlock::Casing
                };
                members.push(ArrayMember {
                    offset: [x, y, z],
                    block,
                });
            }
        }
    }
    members
}

/// Whether the blocks `block_at` reports complete one array shape (MI's `ShapeMatcher`
/// rotation, the farmers' rule).
pub fn array_shape_matches(
    shape_index: usize,
    facing: &str,
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> bool {
    array_shape(shape_index).into_iter().all(|member| {
        let pos = farmer_to_world(controller, facing, member.offset);
        let got = block_at(pos);
        match member.block {
            ArrayBlock::Casing => got.as_deref() == Some(ARRAY_CASING_ID),
            ArrayBlock::Pipe => got.as_deref() == Some(ARRAY_PIPE_ID),
            ArrayBlock::Glass => got.as_deref().is_some_and(is_array_glass),
        }
    })
}

/// The index of the first registered shape `block_at` completes, if any (the smallest first,
/// as the GUI's shape selection would find it).
pub fn array_formed_shape(
    facing: &str,
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> Option<usize> {
    (0..ARRAY_SHAPE_COUNT).find(|&index| array_shape_matches(index, facing, controller, block_at))
}

/// One recipe of any accepted family, seen alike: the multiplied tick computes its stages
/// over the same four lists (items and fluids, in and out) for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArrayRecipeRef {
    Canning(&'static CanningRecipe),
    Composter(ComposterRecipeRef),
    Brewery(&'static BreweryRecipe),
}

impl ArrayRecipeRef {
    fn id(self) -> &'static str {
        match self {
            Self::Canning(recipe) => recipe.id,
            Self::Composter(recipe) => recipe.id(),
            Self::Brewery(recipe) => recipe.id,
        }
    }

    fn eu(self) -> i32 {
        match self {
            Self::Canning(recipe) => recipe.eu,
            Self::Composter(recipe) => recipe.eu(),
            Self::Brewery(_) => BREWERY_EU,
        }
    }

    /// One single run's EU before the multiplier and percentage.
    fn total_eu(self) -> i64 {
        match self {
            Self::Canning(recipe) => recipe.total_eu(),
            Self::Composter(recipe) => recipe.total_eu(),
            Self::Brewery(recipe) => recipe.total_eu(),
        }
    }

    /// `calculateItemInputRecipeMultiplier`: the placed inputs divided by one run's amount,
    /// over every item input, capped at the placed machines' count.
    fn item_input_multiplier(self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
        let mut multiplier = max_multiplier;
        for (item, amount) in self.item_inputs() {
            multiplier = multiplier.min(ports.count(&item) / amount.max(1));
        }
        multiplier
    }

    /// Every item output of `multiplier` runs fits in the output slots.
    fn item_output_fits(self, ports: &dyn Ports, multiplier: u32) -> bool {
        self.item_outputs().into_iter().all(|(item, amount)| {
            let wanted = amount.saturating_mul(multiplier);
            ports.room(&item, wanted) >= wanted
        })
    }

    /// `calculateItemOutputRecipeMultiplier`: the largest batch (from 1) whose outputs fit.
    fn item_output_multiplier(self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
        let mut multiplier = 1u32;
        let mut maximum = max_multiplier;
        while multiplier < maximum {
            let middle = (multiplier + maximum).div_ceil(2);
            if self.item_output_fits(ports, middle) {
                multiplier = middle;
            } else {
                maximum = middle - 1;
            }
        }
        multiplier
    }

    /// `calculateFluidInputRecipeMultiplier`: the input tank's millibuckets divided by one
    /// run's take, over every fluid input (the cap itself when the recipe takes none).
    fn fluid_input_multiplier(self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
        let mut multiplier = max_multiplier;
        for (fluid, amount) in self.fluid_inputs() {
            multiplier = multiplier.min((ports.fluid(INPUT_TANK, fluid) / amount.max(1)) as u32);
        }
        multiplier
    }

    /// `calculateFluidOutputRecipeMultiplier`: the output tank's room divided by one run's
    /// give (the cap itself when the recipe gives no fluid).
    fn fluid_output_multiplier(self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
        let mut multiplier = max_multiplier;
        for (fluid, amount) in self.fluid_outputs() {
            let room = ports.fluid_room(OUTPUT_TANK, fluid, i32::MAX);
            multiplier = multiplier.min((room / amount.max(1)) as u32);
        }
        multiplier
    }

    /// `MultipliedCrafterComponent.calculateMultiplier`: any stage at or below 1 yields a
    /// single run; otherwise the item and fluid stage minima, capped by the machines placed.
    fn calculate_multiplier(self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
        if max_multiplier <= 1 {
            return 1;
        }
        let item_input = self.item_input_multiplier(ports, max_multiplier);
        if item_input <= 1 {
            return 1;
        }
        let item_output = self.item_output_multiplier(ports, max_multiplier);
        if item_output <= 1 {
            return 1;
        }
        let fluid_input = self.fluid_input_multiplier(ports, max_multiplier);
        if fluid_input <= 1 {
            return 1;
        }
        let fluid_output = self.fluid_output_multiplier(ports, max_multiplier);
        if fluid_output <= 1 {
            return 1;
        }
        item_input
            .min(item_output)
            .min(fluid_input.min(fluid_output))
    }

    /// Whether `multiplier` runs can start (`canStartRecipe` at that batch): every input
    /// multiplied is present and every output multiplied has room.
    fn can_start_at(self, ports: &dyn Ports, multiplier: u32) -> bool {
        self.item_inputs()
            .into_iter()
            .all(|(item, amount)| ports.count(&item) >= amount.saturating_mul(multiplier))
            && self.fluid_inputs().into_iter().all(|(fluid, amount)| {
                ports.fluid(INPUT_TANK, fluid) >= amount.saturating_mul(multiplier as i32)
            })
            && self.item_output_fits(ports, multiplier)
            && self.fluid_outputs().into_iter().all(|(fluid, amount)| {
                ports.fluid_room(OUTPUT_TANK, fluid, amount.saturating_mul(multiplier as i32))
                    >= amount.saturating_mul(multiplier as i32)
            })
    }

    /// Takes `multiplier` runs' inputs at the start.
    fn take_inputs(self, ports: &mut dyn Ports, multiplier: u32) {
        for (item, amount) in self.item_inputs() {
            ports.take(&item, amount.saturating_mul(multiplier));
        }
        for (fluid, amount) in self.fluid_inputs() {
            ports.take_fluid(INPUT_TANK, fluid, amount.saturating_mul(multiplier as i32));
        }
    }

    /// Gives `multiplier` runs' outputs at the end.
    fn apply_outputs(self, ports: &mut dyn Ports, multiplier: u32) {
        for (item, amount) in self.item_outputs() {
            let leftover = ports.put(&item, amount.saturating_mul(multiplier));
            debug_assert_eq!(leftover, 0, "a batch item output without room is lost");
        }
        for (fluid, amount) in self.fluid_outputs() {
            let leftover =
                ports.put_fluid(OUTPUT_TANK, fluid, amount.saturating_mul(multiplier as i32));
            debug_assert_eq!(leftover, 0, "a batch fluid output without room is lost");
        }
    }

    /// One run's item inputs as `(item, amount)` pairs.
    fn item_inputs(self) -> Vec<(ItemSpec, u32)> {
        match self {
            Self::Canning(recipe) => recipe
                .item_inputs
                .iter()
                .map(|input| (input.item, input.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Manager(recipe)) => recipe
                .item_inputs
                .iter()
                .map(|input| (input.item, input.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Generated(row)) => {
                vec![(ItemSpec::plain(row.item), row.amount)]
            }
            Self::Brewery(recipe) => vec![
                (recipe.input, BREWERY_INPUT_COUNT),
                (ItemSpec::plain(recipe.reagent), 1),
            ],
        }
    }

    /// One run's item outputs as `(item, amount)` pairs.
    fn item_outputs(self) -> Vec<(ItemSpec, u32)> {
        match self {
            Self::Canning(recipe) => recipe
                .item_outputs
                .iter()
                .map(|output| (output.item, output.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Manager(recipe)) => recipe
                .item_outputs
                .iter()
                .map(|output| (output.item, output.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Generated(_)) => {
                vec![(ItemSpec::plain(BONE_MEAL), 2)]
            }
            Self::Brewery(recipe) => vec![(recipe.output, BREWERY_OUTPUT_COUNT)],
        }
    }

    /// One run's fluid inputs as `(fluid, millibuckets)` pairs.
    fn fluid_inputs(self) -> Vec<(&'static str, i32)> {
        match self {
            Self::Canning(recipe) => recipe
                .fluid_inputs
                .iter()
                .map(|input| (input.fluid, input.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Manager(recipe)) => recipe
                .fluid_inputs
                .iter()
                .map(|input| (input.fluid, input.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Generated(_)) => Vec::new(),
            Self::Brewery(_) => vec![(BLAZING_ESSENCE, BREWERY_ESSENCE_MB)],
        }
    }

    /// One run's fluid outputs as `(fluid, millibuckets)` pairs.
    fn fluid_outputs(self) -> Vec<(&'static str, i32)> {
        match self {
            Self::Canning(recipe) => recipe
                .fluid_outputs
                .iter()
                .map(|output| (output.fluid, output.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Manager(recipe)) => recipe
                .fluid_outputs
                .iter()
                .map(|output| (output.fluid, output.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Generated(_)) | Self::Brewery(_) => Vec::new(),
        }
    }
}

/// The recipe of `family` with this id, if its table still holds it.
fn array_recipe_ref(family: ArrayFamily, id: &str) -> Option<ArrayRecipeRef> {
    match family {
        ArrayFamily::Canning => RECIPES
            .iter()
            .find(|recipe| recipe.id == id)
            .map(ArrayRecipeRef::Canning),
        ArrayFamily::Composter => composter_recipe_ref(id).map(ArrayRecipeRef::Composter),
        ArrayFamily::Brewery => GENERATED_BREWERY
            .iter()
            .find(|recipe| recipe.id == id)
            .map(ArrayRecipeRef::Brewery),
    }
}

/// The recipe of `family` with this id, if its table still holds it.
pub fn array_recipe_id(family: ArrayFamily, id: &str) -> Option<&'static str> {
    array_recipe_ref(family, id).map(|recipe| recipe.id())
}

/// The first recipe of `family` that can start at some batch no larger than the machines
/// placed, with that batch (`MultipliedCrafterComponent.tryStartRecipe`'s search).
fn array_candidate(
    family: ArrayFamily,
    ports: &dyn Ports,
    max_multiplier: u32,
) -> Option<(ArrayRecipeRef, u32)> {
    let try_recipe = |recipe: ArrayRecipeRef| {
        let multiplier = recipe.calculate_multiplier(ports, max_multiplier);
        recipe
            .can_start_at(ports, multiplier)
            .then_some((recipe, multiplier))
    };
    match family {
        ArrayFamily::Canning => RECIPES
            .iter()
            .filter(|recipe| recipe.eu <= MAX_EU)
            .find_map(|recipe| try_recipe(ArrayRecipeRef::Canning(recipe))),
        ArrayFamily::Composter => {
            let manager =
                ArrayRecipeRef::Composter(ComposterRecipeRef::Manager(&COMPOSTED_MANURE_RECIPE));
            if manager.eu() <= MAX_EU
                && let Some(found) = try_recipe(manager)
            {
                return Some(found);
            }
            GENERATED_COMPOST.iter().find_map(|row| {
                try_recipe(ArrayRecipeRef::Composter(ComposterRecipeRef::Generated(
                    row,
                )))
            })
        }
        ArrayFamily::Brewery => GENERATED_BREWERY
            .iter()
            .filter(|_| BREWERY_EU <= MAX_EU)
            .find_map(|recipe| try_recipe(ArrayRecipeRef::Brewery(recipe))),
    }
}

/// `getRecipeMaxEu` under the array's transformer: the LV base and recipe rates and the
/// ceiling all pass through the multiplier at 100%.
pub fn array_recipe_max_eu(recipe_eu: i32, total_eu: i64, efficiency: i32, multiplier: u32) -> i64 {
    let base = array_transform(i64::from(BASE_EU), multiplier)
        .max(array_transform(i64::from(recipe_eu), multiplier));
    let overclocked = base + i64::from(efficiency) * total_eu / OVERCLOCK_DIVISOR;
    total_eu.min(overclocked.min(array_transform(i64::from(MAX_EU), multiplier)))
}

/// `getRecipeMaxEfficiencyTicks` under the array's transformer.
pub fn array_max_efficiency_ticks(recipe_eu: i32, total_eu: i64, multiplier: u32) -> i32 {
    let target = total_eu.min(array_transform(i64::from(MAX_EU), multiplier));
    if array_recipe_max_eu(recipe_eu, total_eu, 0, multiplier) >= target {
        return 0;
    }
    let base = array_transform(i64::from(BASE_EU), multiplier)
        .max(array_transform(i64::from(recipe_eu), multiplier));
    let product = (target - base) * OVERCLOCK_DIVISOR;
    let ticks = (product + total_eu - 1) / total_eu.max(1);
    i32::try_from(ticks).unwrap_or(i32::MAX)
}

/// What an array saves, so a reload resumes the run (the multiplier upstream saves as
/// `recipeMultiplier`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArraySaved {
    /// Stored FE.
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all (transformed).
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// The active run's batch multiplier.
    pub multiplier: u32,
}

/// What `/extended_industrialization info` prints for an array.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArrayStatus {
    /// Stored FE.
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// The active run's batch multiplier.
    pub multiplier: u32,
    /// Progress through the active run, in thousandths.
    pub progress_permille: u16,
}

/// What one array tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArrayTick {
    /// EU the tick consumed from the buffer.
    pub energy_used_eu: i64,
    /// The recipe that finished this tick, if one did.
    pub crafted: Option<&'static str>,
    /// Whether the machine ran this tick.
    pub active: bool,
}

/// The processing array's state: its FE buffer, the run in progress with its multiplier, and
/// the overclock ticks. The family it runs is whatever machine block stands in its slot
/// (passed each tick), the slots and tanks belong to the block entity, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArrayMachine {
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// Overclock ticks earned.
    pub efficiency: i32,
    /// The most overclock ticks this machine can hold.
    pub max_efficiency: i32,
    /// The active recipe's id; a warm machine stays locked to it.
    pub active: Option<&'static str>,
    /// The active run's batch multiplier.
    pub multiplier: u32,
}

impl ArrayMachine {
    /// A fresh array with an empty buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// The array a saved compound describes, for the family standing in its slot now; a
    /// recipe that family's table no longer holds (or no machine at all) resets the run,
    /// as upstream resets `usedEnergy` for a lost recipe.
    pub fn from_saved(saved: &ArraySaved, family: Option<ArrayFamily>) -> Self {
        let active = saved
            .active
            .and_then(|id| family.and_then(|family| array_recipe_id(family, id)));
        let (used_eu, recipe_energy, recipe_max_eu, multiplier) = match active {
            Some(_) => (
                saved.used_eu.max(0),
                saved.recipe_energy.max(0),
                saved.recipe_max_eu.max(0),
                saved.multiplier.max(1),
            ),
            // Keep the last finished run's multiplier for the readout; the next start
            // always recalculates it from the machines placed and inputs present.
            None => (0, 0, 0, saved.multiplier),
        };
        Self {
            energy: saved.energy.clamp(0, CAPACITY_FE),
            used_eu,
            recipe_energy,
            recipe_max_eu,
            efficiency: saved.efficiency.max(0),
            max_efficiency: saved.max_efficiency.max(0),
            active,
            multiplier,
        }
    }

    /// What to save.
    pub fn saved(&self) -> ArraySaved {
        ArraySaved {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
            multiplier: self.multiplier,
        }
    }

    /// Takes up to `amount` FE into the buffer, answering how many it took.
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, CAPACITY_FE - self.energy);
        self.energy += taken;
        taken
    }

    /// Decay the overclock ticks and forget a finished run, as an unformed or machineless
    /// array's tick does.
    fn decay(&mut self) {
        if self.efficiency > 0 {
            self.efficiency -= 1;
        }
        if self.efficiency == 0 && self.used_eu == 0 {
            self.active = None;
        }
    }

    /// What the info command prints.
    pub fn status(&self) -> ArrayStatus {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        ArrayStatus {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            efficiency: self.efficiency,
            max_efficiency: self.max_efficiency,
            active: self.active,
            multiplier: self.multiplier,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick (`AbstractMultipliedCraftingMultiblockBlockEntity.tick`): with no
    /// matched shape, or no machine in the slot, nothing is spent and the efficiency ticks
    /// decay; formed with a machine placed, a run starts when the buffer holds at least
    /// 1 EU under the placed machine's recipe type, takes the batch's inputs at once, and
    /// finishes that many outputs at the transformed total — the batch capped by the shape's
    /// machine stack and by the count actually placed (`getMaxMultiplier`).
    pub fn tick(
        &mut self,
        ports: &mut dyn Ports,
        formed_shape: Option<usize>,
        machine: Option<(ArrayFamily, u32)>,
    ) -> ArrayTick {
        let Some(shape_index) = formed_shape else {
            self.decay();
            return ArrayTick::default();
        };
        let Some((family, placed)) = machine.filter(|(_, count)| *count > 0) else {
            self.decay();
            return ArrayTick::default();
        };
        let max_multiplier = array_machine_cap(shape_index).min(placed);
        let mut started = false;

        // START.
        if self.used_eu == 0 && self.energy >= FE_PER_EU {
            let locked = if self.efficiency > 0 {
                self.active.and_then(|id| array_recipe_ref(family, id))
            } else {
                None
            };
            let candidate = locked
                .and_then(|recipe| {
                    let multiplier = recipe.calculate_multiplier(ports, max_multiplier);
                    recipe
                        .can_start_at(ports, multiplier)
                        .then_some((recipe, multiplier))
                })
                .or_else(|| array_candidate(family, ports, max_multiplier));
            if let Some((found, multiplier)) = candidate {
                let total = array_transform(found.total_eu(), multiplier);
                if self.active != Some(found.id()) || self.efficiency == 0 {
                    self.max_efficiency = array_max_efficiency_ticks(found.eu(), total, multiplier);
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                found.take_inputs(ports, multiplier);
                self.active = Some(found.id());
                self.used_eu = 0;
                self.multiplier = multiplier;
                self.recipe_energy = total;
                self.recipe_max_eu =
                    array_recipe_max_eu(found.eu(), total, self.efficiency, multiplier);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(|id| array_recipe_ref(family, id)) {
            self.recipe_max_eu = array_recipe_max_eu(
                found.eu(),
                self.recipe_energy,
                self.efficiency,
                self.multiplier,
            );
            if self.used_eu > 0 || started {
                let needed_eu = (self.recipe_energy - self.used_eu)
                    .max(0)
                    .min(self.recipe_max_eu);
                let moved_eu = (needed_eu * i64::from(FE_PER_EU)).min(i64::from(self.energy))
                    / i64::from(FE_PER_EU);
                self.energy -= i32::try_from(moved_eu * i64::from(FE_PER_EU)).unwrap_or(0);
                self.used_eu += moved_eu;
                energy_used_eu = moved_eu;
                if self.recipe_energy > 0 && self.used_eu == self.recipe_energy {
                    found.apply_outputs(ports, self.multiplier);
                    self.used_eu = 0;
                    finished = true;
                    crafted = Some(found.id());
                }
            }
        }
        let active = energy_used_eu > 0;

        // EFFICIENCY.
        if finished {
            if self.efficiency < self.max_efficiency {
                self.efficiency += 1;
            }
        } else if energy_used_eu < self.recipe_max_eu && self.efficiency > 0 {
            self.efficiency -= 1;
        }
        if self.efficiency == 0 && self.used_eu == 0 {
            self.active = None;
        }

        ArrayTick {
            energy_used_eu,
            crafted,
            active,
        }
    }
}

// ---------------------------------------------------------------------------
// The electric beacon (slice 14)
// ---------------------------------------------------------------------------

/// The electric beacon's block id (`EIMachines.java:216`).
pub const BEACON_ID: &str = "extended_industrialization:electric_beacon";
/// The buffer this port declares on the controller: upstream's energy arrives through
/// the matched `ENERGY_INPUT` hatches in the casing layer; here it is the LV buffer
/// every earlier electric machine declares (3200 EU = 32,000 FE).
pub const BEACON_BUFFER_FE: i32 = 32_000;
/// EU a tick per active effect (`getEuCostPerEffect`): 256, so a one-effect beacon
/// pays 2,560 FE a tick.
pub const BEACON_EU_PER_EFFECT: i32 = 256;
/// The registered shapes (`ElectricBeaconMachineBlockEntity.MAX_LAYERS`).
pub const BEACON_SHAPE_COUNT: usize = 4;
/// Effects a potion may carry and still be consumed (`BeaconEffectComponent.MAX_EFFECTS`;
/// its comment says the GUI shows at most three).
pub const BEACON_MAX_EFFECTS: usize = 3;
/// Ticks between effect applications (`tick`'s `gameTime % (4 * 20)`).
pub const BEACON_APPLY_INTERVAL_TICKS: i64 = 80;
/// An infinite potion effect counts as this many ticks before the halving
/// (`calculateEffectResult`: 10 minutes).
const BEACON_INFINITE_TICKS: i32 = 10 * 60 * 20;
/// The casing the shape's bottom layer is built from, in this package's namespace
/// (upstream MI's `steel_machine_casing`; a package may only own its namespace, slice 11).
pub const BEACON_CASING_ID: &str = "extended_industrialization:steel_machine_casing";
/// The pipe casing at the shape's centre column, likewise (MI's
/// `steel_machine_casing_pipe`).
pub const BEACON_PIPE_ID: &str = "extended_industrialization:steel_machine_casing_pipe";

/// What one position of a beacon shape must hold (`ElectricBeaconMachineBlockEntity`'s
/// static builder): steel casing on the bottom layer (its hatch-flagged positions),
/// pipe casing down the centre column, a beacon-base metal everywhere else. Hatch
/// flags upstream sit on the casing positions (`ENERGY_INPUT`, `ITEM_INPUT`,
/// `ITEM_OUTPUT`); this port carries the equivalent slots and buffer on the
/// controller, as the farmers and batch machines do (see `notes.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeaconBlock {
    /// The steel machine casing of this package.
    Casing,
    /// The steel machine casing pipe of this package, the centre column.
    Pipe,
    /// A beacon-base metal (`SimpleMember.forBlockTag(Blocks.IRON_BLOCK,
    /// BEACON_BASE_BLOCKS)`): the 26.3 tag's five metal blocks.
    Metal,
}

/// One block of a beacon shape, at its offset from the controller (the shape is a
/// pyramid centred on the controller's column: square layers at `y = -1, -2, ...`,
/// the top one 3x3, each below one wider, the bottom one casing). Being centred and
/// square it reads the same under MI's facing rotation, so offsets are world offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeaconMember {
    /// The offset `(x, y, z)` from the controller.
    pub offset: [i32; 3],
    /// What must stand there.
    pub block: BeaconBlock,
}

/// Whether a vanilla metal block can fill a beacon shape's metal position (the
/// `minecraft:beacon_base_blocks` tag at 26.3).
pub fn is_beacon_metal(id: &str) -> bool {
    matches!(
        id,
        "minecraft:iron_block"
            | "minecraft:gold_block"
            | "minecraft:emerald_block"
            | "minecraft:diamond_block"
            | "minecraft:netherite_block"
    )
}

/// A beacon shape's template for one registered index (`size = index + 1` layers of
/// metal over a casing base: layer `l` is `(2l+3)^2` blocks at `y = -l-1`, its centre
/// the pipe casing except on the bottom layer, which is casing throughout).
pub fn beacon_shape(shape_index: usize) -> Vec<BeaconMember> {
    let size = shape_index as i32 + 1;
    let mut members = Vec::new();
    for layer in 0..=size {
        let y = -layer - 1;
        let is_bottom = layer == size;
        let layer_size = layer + 1;
        for x in -layer_size..=layer_size {
            for z in -layer_size..=layer_size {
                let block = if is_bottom {
                    BeaconBlock::Casing
                } else if x == 0 && z == 0 {
                    BeaconBlock::Pipe
                } else {
                    BeaconBlock::Metal
                };
                members.push(BeaconMember {
                    offset: [x, y, z],
                    block,
                });
            }
        }
    }
    members
}

/// Whether the blocks `block_at` reports complete one beacon shape.
pub fn beacon_shape_matches(
    shape_index: usize,
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> bool {
    beacon_shape(shape_index).into_iter().all(|member| {
        let pos = [
            controller[0] + member.offset[0],
            controller[1] + member.offset[1],
            controller[2] + member.offset[2],
        ];
        let got = block_at(pos);
        match member.block {
            BeaconBlock::Casing => got.as_deref() == Some(BEACON_CASING_ID),
            BeaconBlock::Pipe => got.as_deref() == Some(BEACON_PIPE_ID),
            BeaconBlock::Metal => got.as_deref().is_some_and(is_beacon_metal),
        }
    })
}

/// The index of the first registered shape `block_at` completes, if any (the smallest
/// first, as the crystallised GUI selection would find it; the shape a player builds
/// is the one that matches).
pub fn beacon_formed_shape(
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> Option<usize> {
    (0..BEACON_SHAPE_COUNT).find(|&index| beacon_shape_matches(index, controller, block_at))
}

/// The effect range for a pyramid of `layers` metal layers (`rangeFunction`:
/// `layers * 20 + 10`, so 30/50/70/90 for shapes 0-3; the guide's table agrees).
pub const fn beacon_range(layers: i32) -> i32 {
    layers * 20 + 10
}

/// How long an applied effect lasts on a player, in ticks (`tryApplyEffects`:
/// `(9 + layers * 2) * 20`, so 220/260/300/340).
pub const fn beacon_player_duration(layers: i32) -> i32 {
    (9 + layers * 2) * 20
}

/// One effect a vanilla potion carries: its id, amplifier and duration in ticks
/// (-1 is infinite, as vanilla spells it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeaconPotionEffect {
    /// The effect id, namespaced.
    pub id: &'static str,
    /// The amplifier, from 0.
    pub amplifier: i32,
    /// The duration in ticks, -1 for infinite.
    pub duration: i32,
}

/// One vanilla potion and the effects it carries (`Potions` at the pin).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeaconPotion {
    /// The potion id, namespaced (`minecraft:potion_contents.potion`).
    pub id: &'static str,
    /// Its effects.
    pub effects: &'static [BeaconPotionEffect],
}

/// The vanilla potions (`tools/gen_beacon_potions.py` regenerates these rows from the
/// pin's own potion table; modded potions are not carried — see `notes.md`).
pub const BEACON_POTIONS: &[BeaconPotion] = &[
    // GENERATED_BEACON_BEGIN
    BeaconPotion {
        id: "minecraft:water",
        effects: &[],
    },
    BeaconPotion {
        id: "minecraft:mundane",
        effects: &[],
    },
    BeaconPotion {
        id: "minecraft:thick",
        effects: &[],
    },
    BeaconPotion {
        id: "minecraft:awkward",
        effects: &[],
    },
    BeaconPotion {
        id: "minecraft:night_vision",
        effects: &[BeaconPotionEffect {
            id: "minecraft:night_vision",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_night_vision",
        effects: &[BeaconPotionEffect {
            id: "minecraft:night_vision",
            amplifier: 0,
            duration: 9600,
        }],
    },
    BeaconPotion {
        id: "minecraft:invisibility",
        effects: &[BeaconPotionEffect {
            id: "minecraft:invisibility",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_invisibility",
        effects: &[BeaconPotionEffect {
            id: "minecraft:invisibility",
            amplifier: 0,
            duration: 9600,
        }],
    },
    BeaconPotion {
        id: "minecraft:leaping",
        effects: &[BeaconPotionEffect {
            id: "minecraft:jump_boost",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_leaping",
        effects: &[BeaconPotionEffect {
            id: "minecraft:jump_boost",
            amplifier: 0,
            duration: 9600,
        }],
    },
    BeaconPotion {
        id: "minecraft:strong_leaping",
        effects: &[BeaconPotionEffect {
            id: "minecraft:jump_boost",
            amplifier: 1,
            duration: 1800,
        }],
    },
    BeaconPotion {
        id: "minecraft:fire_resistance",
        effects: &[BeaconPotionEffect {
            id: "minecraft:fire_resistance",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_fire_resistance",
        effects: &[BeaconPotionEffect {
            id: "minecraft:fire_resistance",
            amplifier: 0,
            duration: 9600,
        }],
    },
    BeaconPotion {
        id: "minecraft:swiftness",
        effects: &[BeaconPotionEffect {
            id: "minecraft:speed",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_swiftness",
        effects: &[BeaconPotionEffect {
            id: "minecraft:speed",
            amplifier: 0,
            duration: 9600,
        }],
    },
    BeaconPotion {
        id: "minecraft:strong_swiftness",
        effects: &[BeaconPotionEffect {
            id: "minecraft:speed",
            amplifier: 1,
            duration: 1800,
        }],
    },
    BeaconPotion {
        id: "minecraft:slowness",
        effects: &[BeaconPotionEffect {
            id: "minecraft:slowness",
            amplifier: 0,
            duration: 1800,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_slowness",
        effects: &[BeaconPotionEffect {
            id: "minecraft:slowness",
            amplifier: 0,
            duration: 4800,
        }],
    },
    BeaconPotion {
        id: "minecraft:strong_slowness",
        effects: &[BeaconPotionEffect {
            id: "minecraft:slowness",
            amplifier: 3,
            duration: 400,
        }],
    },
    BeaconPotion {
        id: "minecraft:turtle_master",
        effects: &[
            BeaconPotionEffect {
                id: "minecraft:slowness",
                amplifier: 3,
                duration: 400,
            },
            BeaconPotionEffect {
                id: "minecraft:resistance",
                amplifier: 2,
                duration: 400,
            },
        ],
    },
    BeaconPotion {
        id: "minecraft:long_turtle_master",
        effects: &[
            BeaconPotionEffect {
                id: "minecraft:slowness",
                amplifier: 3,
                duration: 800,
            },
            BeaconPotionEffect {
                id: "minecraft:resistance",
                amplifier: 2,
                duration: 800,
            },
        ],
    },
    BeaconPotion {
        id: "minecraft:strong_turtle_master",
        effects: &[
            BeaconPotionEffect {
                id: "minecraft:slowness",
                amplifier: 5,
                duration: 400,
            },
            BeaconPotionEffect {
                id: "minecraft:resistance",
                amplifier: 3,
                duration: 400,
            },
        ],
    },
    BeaconPotion {
        id: "minecraft:water_breathing",
        effects: &[BeaconPotionEffect {
            id: "minecraft:water_breathing",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_water_breathing",
        effects: &[BeaconPotionEffect {
            id: "minecraft:water_breathing",
            amplifier: 0,
            duration: 9600,
        }],
    },
    BeaconPotion {
        id: "minecraft:healing",
        effects: &[BeaconPotionEffect {
            id: "minecraft:instant_health",
            amplifier: 0,
            duration: 1,
        }],
    },
    BeaconPotion {
        id: "minecraft:strong_healing",
        effects: &[BeaconPotionEffect {
            id: "minecraft:instant_health",
            amplifier: 1,
            duration: 1,
        }],
    },
    BeaconPotion {
        id: "minecraft:harming",
        effects: &[BeaconPotionEffect {
            id: "minecraft:instant_damage",
            amplifier: 0,
            duration: 1,
        }],
    },
    BeaconPotion {
        id: "minecraft:strong_harming",
        effects: &[BeaconPotionEffect {
            id: "minecraft:instant_damage",
            amplifier: 1,
            duration: 1,
        }],
    },
    BeaconPotion {
        id: "minecraft:poison",
        effects: &[BeaconPotionEffect {
            id: "minecraft:poison",
            amplifier: 0,
            duration: 900,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_poison",
        effects: &[BeaconPotionEffect {
            id: "minecraft:poison",
            amplifier: 0,
            duration: 1800,
        }],
    },
    BeaconPotion {
        id: "minecraft:strong_poison",
        effects: &[BeaconPotionEffect {
            id: "minecraft:poison",
            amplifier: 1,
            duration: 432,
        }],
    },
    BeaconPotion {
        id: "minecraft:regeneration",
        effects: &[BeaconPotionEffect {
            id: "minecraft:regeneration",
            amplifier: 0,
            duration: 900,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_regeneration",
        effects: &[BeaconPotionEffect {
            id: "minecraft:regeneration",
            amplifier: 0,
            duration: 1800,
        }],
    },
    BeaconPotion {
        id: "minecraft:strong_regeneration",
        effects: &[BeaconPotionEffect {
            id: "minecraft:regeneration",
            amplifier: 1,
            duration: 450,
        }],
    },
    BeaconPotion {
        id: "minecraft:strength",
        effects: &[BeaconPotionEffect {
            id: "minecraft:strength",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_strength",
        effects: &[BeaconPotionEffect {
            id: "minecraft:strength",
            amplifier: 0,
            duration: 9600,
        }],
    },
    BeaconPotion {
        id: "minecraft:strong_strength",
        effects: &[BeaconPotionEffect {
            id: "minecraft:strength",
            amplifier: 1,
            duration: 1800,
        }],
    },
    BeaconPotion {
        id: "minecraft:weakness",
        effects: &[BeaconPotionEffect {
            id: "minecraft:weakness",
            amplifier: 0,
            duration: 1800,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_weakness",
        effects: &[BeaconPotionEffect {
            id: "minecraft:weakness",
            amplifier: 0,
            duration: 4800,
        }],
    },
    BeaconPotion {
        id: "minecraft:luck",
        effects: &[BeaconPotionEffect {
            id: "minecraft:luck",
            amplifier: 0,
            duration: 6000,
        }],
    },
    BeaconPotion {
        id: "minecraft:slow_falling",
        effects: &[BeaconPotionEffect {
            id: "minecraft:slow_falling",
            amplifier: 0,
            duration: 1800,
        }],
    },
    BeaconPotion {
        id: "minecraft:long_slow_falling",
        effects: &[BeaconPotionEffect {
            id: "minecraft:slow_falling",
            amplifier: 0,
            duration: 4800,
        }],
    },
    BeaconPotion {
        id: "minecraft:wind_charged",
        effects: &[BeaconPotionEffect {
            id: "minecraft:wind_charged",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:weaving",
        effects: &[BeaconPotionEffect {
            id: "minecraft:weaving",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:oozing",
        effects: &[BeaconPotionEffect {
            id: "minecraft:oozing",
            amplifier: 0,
            duration: 3600,
        }],
    },
    BeaconPotion {
        id: "minecraft:infested",
        effects: &[BeaconPotionEffect {
            id: "minecraft:infested",
            amplifier: 0,
            duration: 3600,
        }],
    },
    // GENERATED_BEACON_END
];

/// The vanilla potion with this id (bare and namespaced spellings both resolve), if
/// the table holds it.
pub fn beacon_potion(id: &str) -> Option<&'static BeaconPotion> {
    let bare = id.strip_prefix("minecraft:").unwrap_or(id);
    BEACON_POTIONS
        .iter()
        .find(|potion| potion.id == format!("minecraft:{bare}"))
}

/// Whether an effect is instantaneous (`MobEffect.isInstantenous`, the pin's table
/// marks `instant_health`, `instant_damage` and `saturation`): the beacon skips
/// those (`calculateEffectResult`).
pub fn is_beacon_instant_effect(id: &str) -> bool {
    let bare = id.strip_prefix("minecraft:").unwrap_or(id);
    matches!(bare, "instant_health" | "instant_damage" | "saturation")
}

/// What a potion gives the beacon (`calculateEffectResult`): its non-instantous,
/// non-blacklisted effects (this mod's `electric_beacon/blacklist` tag ships no file
/// in the jar, so the blacklist is empty) and the run length in ticks — half the
/// shortest effect's duration (`durationMultiplier` 0.5), an infinite effect counting
/// as ten minutes. `None` when nothing usable remains or there are more than
/// [`BEACON_MAX_EFFECTS`] effects, in which case the potion is not consumed.
fn beacon_effects_of(potion: &BeaconPotion) -> Option<(Vec<(&'static str, i32)>, i32)> {
    let mut effects: Vec<(&'static str, i32)> = Vec::new();
    let mut ticks = 0;
    for effect in potion.effects {
        if is_beacon_instant_effect(effect.id) {
            continue;
        }
        effects.push((effect.id, effect.amplifier));
        let duration = if effect.duration < 0 {
            BEACON_INFINITE_TICKS
        } else {
            effect.duration
        };
        if ticks == 0 || duration < ticks {
            ticks = duration;
        }
    }
    if effects.is_empty() || effects.len() > BEACON_MAX_EFFECTS {
        return None;
    }
    // ceil(ticks * 0.5) for ticks >= 0.
    Some((effects, (ticks + 1) / 2))
}

/// What a beacon's tick reads and writes outside its own state: whether its shape
/// holds and the beam reaches the sky, the world time, the potion in its input slot
/// and the emptied bottle's way out, and the players it applies effects to.
pub trait BeaconPorts {
    /// The matched shape index (`tick`'s `isShapeValid` and `getActiveShapeIndex`).
    fn formed_index(&self) -> Option<usize>;
    /// Whether the beam column above the controller is clear to the sky
    /// (`BeaconBeamComponent.isActive`: no opaque block in the column).
    fn beam_clear(&self) -> bool;
    /// The world game time (`level.getGameTime()`), for the 80-tick application.
    fn game_time(&self) -> i64;
    /// The potion the input slot's stack names (`potion_contents.potion`), if it
    /// names a potion the table holds.
    fn potion(&self) -> Option<String>;
    /// Takes one potion out of the input slot (`takeItemInput`).
    fn take_potion(&mut self);
    /// Whether a glass bottle fits the output slot (`putItemOutput`, simulated).
    fn glass_room(&self) -> bool;
    /// Puts one glass bottle in the output slot.
    fn put_glass_bottle(&mut self);
    /// Applies `effects` for `duration_ticks` to every player in range
    /// (`tryApplyEffects`' 80-tick application).
    fn apply_effects(&mut self, effects: &[(&'static str, i32)], duration_ticks: i32);
}

/// What one beacon tick decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BeaconTick {
    /// Whether the tick consumed a potion.
    pub consumed_potion: bool,
    /// EU the tick consumed (its buffer drained by that much FE).
    pub eu_used: i64,
    /// Whether the tick applied its effects to the players in range.
    pub applied: bool,
    /// Whether the beacon counts active this tick (beam clear and the tick paid,
    /// as upstream's `updateActive`).
    pub active: bool,
}

/// A beacon's saved state: its buffer, its loaded effects and their tick budget
/// (`beacon_effects`/`total_beacon_effect_ticks`/`remaining_beacon_effect_ticks`
/// upstream, in this package's own spelling).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BeaconSaved {
    pub energy: i32,
    pub effects: Vec<(&'static str, i32)>,
    pub total_ticks: i32,
    pub remaining_ticks: i32,
}

/// What `/extended_industrialization info` prints for a beacon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeaconStatus {
    pub energy: i32,
    pub eu: i32,
    pub formed: Option<usize>,
    pub beam_clear: bool,
    pub effects: Vec<(&'static str, i32)>,
    pub remaining_ticks: i32,
    pub total_ticks: i32,
    pub eu_per_tick: i32,
    pub range: i32,
}

/// An electric beacon's state: its FE buffer and the potion run it is working through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beacon {
    pub energy: i32,
    /// The loaded effects, as `(id, amplifier)` pairs.
    pub effects: Vec<(&'static str, i32)>,
    pub total_ticks: i32,
    pub remaining_ticks: i32,
}

impl Beacon {
    /// The beacon a saved state describes, clamped to what upstream can reach.
    pub fn from_saved(saved: &BeaconSaved) -> Self {
        let mut effects = saved.effects.clone();
        effects.truncate(BEACON_MAX_EFFECTS);
        Self {
            energy: saved.energy.clamp(0, BEACON_BUFFER_FE),
            effects,
            total_ticks: saved.total_ticks.max(0),
            remaining_ticks: saved.remaining_ticks.max(0),
        }
    }

    /// The state to save back.
    pub fn saved(&self) -> BeaconSaved {
        BeaconSaved {
            energy: self.energy,
            effects: self.effects.clone(),
            total_ticks: self.total_ticks,
            remaining_ticks: self.remaining_ticks,
        }
    }

    /// What `amount` FE more would leave in the buffer (the harness control's
    /// arithmetic, as the other machines').
    pub fn insert_fe(&self, amount: i32) -> i32 {
        self.energy
            .saturating_add(amount.max(0))
            .clamp(0, BEACON_BUFFER_FE)
    }

    /// EU a tick at the current effects (`getEuCost`): 256 per effect.
    pub fn eu_per_tick(&self) -> i32 {
        BEACON_EU_PER_EFFECT * self.effects.len() as i32
    }

    /// What the readout says now.
    pub fn status(&self, formed: Option<usize>, beam_clear: bool) -> BeaconStatus {
        BeaconStatus {
            energy: self.energy,
            eu: self.energy / FE_PER_EU,
            formed,
            beam_clear,
            effects: self.effects.clone(),
            remaining_ticks: self.remaining_ticks,
            total_ticks: self.total_ticks,
            eu_per_tick: self.eu_per_tick(),
            range: formed.map_or(0, |index| beacon_range(index as i32 + 1)),
        }
    }

    /// `ElectricBeaconMachineBlockEntity.tick` with `BeaconEffectComponent`: with a
    /// formed shape and a clear beam, consume a potion when the last run ends, pay
    /// 256 EU per effect a tick out of the buffer (a partial payment is drained and
    /// the tick counts unpaid), apply the effects to the players in range every 80
    /// ticks for the layer's duration, and count the run down only on paid ticks.
    /// The redstone control (default ignore) and the beam renderer are not ported.
    pub fn tick(&mut self, ports: &mut dyn BeaconPorts) -> BeaconTick {
        let mut tick = BeaconTick::default();
        let Some(shape_index) = ports.formed_index() else {
            return tick;
        };
        if !ports.beam_clear() {
            return tick;
        }
        if self.remaining_ticks <= 0 {
            let loaded = ports
                .potion()
                .and_then(|id| beacon_potion(&id).copied())
                .and_then(|potion| beacon_effects_of(&potion));
            match loaded {
                Some((effects, ticks)) if ports.glass_room() => {
                    ports.take_potion();
                    ports.put_glass_bottle();
                    self.effects = effects;
                    self.total_ticks = ticks;
                    self.remaining_ticks = ticks;
                    tick.consumed_potion = true;
                }
                _ => {
                    self.effects.clear();
                    self.total_ticks = 0;
                    self.remaining_ticks = 0;
                }
            }
        }
        let cost_eu = i64::from(self.eu_per_tick());
        let cost_fe = cost_eu * i64::from(FE_PER_EU);
        let available = i64::from(self.energy.max(0));
        let drained = available.min(cost_fe);
        self.energy -= drained as i32;
        tick.eu_used = drained / i64::from(FE_PER_EU);
        if drained != cost_fe {
            return tick;
        }
        tick.active = true;
        if !self.effects.is_empty() {
            if ports.game_time() % BEACON_APPLY_INTERVAL_TICKS == 0 {
                let layers = shape_index as i32 + 1;
                ports.apply_effects(&self.effects, beacon_player_duration(layers));
                tick.applied = true;
            }
            self.remaining_ticks -= 1;
        }
        tick
    }
}

// ---------------------------------------------------------------------------
// The machine chainer (slice 15)
// ---------------------------------------------------------------------------

/// The machine chainer's block id (`EIMachines.java:372`).
pub const CHAINER_ID: &str = "extended_industrialization:machine_chainer";
/// The chainer relay's block id (`EIBlocks.java:49`): a filler with no inventory
/// a chainer may link through (`EITags`' `machine_chainer/relay`).
pub const CHAINER_RELAY_ID: &str = "extended_industrialization:machine_chainer_relay";
/// How far a chainer's line may reach (`EIConfig.machineChainerMaxConnections`,
/// default 64).
pub const CHAINER_MAX_CONNECTIONS: usize = 64;
/// The transfer multiplier over one cable of the chainer's tier
/// (`EIConfig.machineChainerMaxTransferMultiplier`, default 3; 0 would be
/// infinite, which this port does not take).
pub const CHAINER_TRANSFER_MULTIPLIER: i32 = 3;
/// One LV cable's transfer a tick in EU (`CableTier.LV.getMaxTransfer()`:
/// `eu * 8` = 32 * 8). The chainer's casing is LV upstream (`machine_chainer`
/// model casing `modern_industrialization:lv`).
pub const CHAINER_LV_CABLE_TRANSFER_EU: i32 = 256;
/// What one energy-handler call may move through the chainer: the multiplier
/// times the LV transfer, in FE (3 * 256 EU * 10 FE/EU = 7,680 FE).
pub const CHAINER_MAX_TRANSFER_FE: i32 =
    CHAINER_LV_CABLE_TRANSFER_EU * CHAINER_TRANSFER_MULTIPLIER * FE_PER_EU;
/// The transit store this port declares on the chainer block: upstream has no
/// buffer at all (a cable's insert goes straight through the handler, capped
/// per call as above), so here one LV buffer holds what the tick forwards in
/// the same capped amounts (see `notes.md`).
pub const CHAINER_BUFFER_FE: i32 = 32_000;

/// The facing step for a direction name, or `None` for a name no block state
/// carries. The chainer's orientation may point any way upstream, up and down
/// included; this port's block rides the furnace template, which faces the
/// four horizontal directions (see `notes.md`).
fn chainer_step(facing: &str) -> Option<[i32; 3]> {
    match facing {
        "north" => Some([0, 0, -1]),
        "south" => Some([0, 0, 1]),
        "west" => Some([-1, 0, 0]),
        "east" => Some([1, 0, 0]),
        "up" => Some([0, 1, 0]),
        "down" => Some([0, -1, 0]),
        _ => None,
    }
}

/// Whether `id` is the relay block a chainer links through.
pub fn is_chainer_relay(id: &str) -> bool {
    id == CHAINER_RELAY_ID
}

/// Whether a block of this package may stand in a chainer's line at all: every
/// block entity this port registers is one of upstream's `MachineBlock`
/// machines, and the chainer itself is one (its handlers are its own links').
/// Upstream's tagged barrels and tanks (`#machine_chainer/linkable`) are not
/// registered by this package (see `notes.md`).
pub fn is_chainer_linkable(id: &str) -> bool {
    matches!(
        id,
        MACHINE_ID
            | CHAINER_ID
            | BEACON_ID
            | ARRAY_MACHINE_ID
            | EXTRACTOR_ID
            | STEEL_EXTRACTOR_ID
            | "extended_industrialization:lv_solar_panel"
            | "extended_industrialization:mv_solar_panel"
            | "extended_industrialization:hv_solar_panel"
            | "extended_industrialization:bronze_solar_boiler"
            | "extended_industrialization:steel_solar_boiler"
            | "extended_industrialization:bronze_composter"
            | "extended_industrialization:steel_composter"
            | "extended_industrialization:electric_composter"
            | "extended_industrialization:steel_brewery"
            | "extended_industrialization:electric_brewery"
            | "extended_industrialization:bronze_waste_collector"
            | "extended_industrialization:steel_waste_collector"
            | "extended_industrialization:electric_waste_collector"
            | "extended_industrialization:steam_farmer"
            | "extended_industrialization:electric_farmer"
            | "extended_industrialization:large_steam_furnace"
            | "extended_industrialization:large_electric_furnace"
            | "extended_industrialization:large_steam_macerator"
            | "extended_industrialization:large_electric_macerator"
    )
}

/// Whether a linked block takes energy through the handler this slice forwards:
/// the LV electric machines of this package. Upstream also requires the
/// handler's cable tier to match the chainer's (`canConnect`: LV here), which
/// every machine below is; steam tiers, panels (extract-only) and boilers take
/// none this way.
pub fn chainer_target_takes_energy(id: &str) -> bool {
    matches!(
        id,
        MACHINE_ID
            | BEACON_ID
            | ARRAY_MACHINE_ID
            | EXTRACTOR_ID
            | "extended_industrialization:electric_composter"
            | "extended_industrialization:electric_brewery"
            | "extended_industrialization:electric_waste_collector"
            | "extended_industrialization:electric_farmer"
            | "extended_industrialization:large_electric_furnace"
            | "extended_industrialization:large_electric_macerator"
    )
}

/// What a scan of the line in front of a chainer found (`ChainerLinks`): the
/// linked positions in order (relays included, as upstream counts them), the
/// positions the energy handler may push into, how many of the links are
/// relays, and the position that failed the whole chain, if any.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChainerLinks {
    /// Every linked position, nearest first.
    pub positions: Vec<[i32; 3]>,
    /// The linked positions whose block takes energy.
    pub targets: Vec<[i32; 3]>,
    /// How many of the linked positions are relay blocks.
    pub relays: usize,
    /// The position a failure invalidated everything at, upstream's
    /// `failPosition`: empty links when this is set.
    pub fail: Option<[i32; 3]>,
}

impl ChainerLinks {
    /// How many connections the chain holds (`ChainerLinks.count`).
    pub fn count(&self) -> usize {
        self.positions.len()
    }
}

/// Whether a chain scanned from `from` along `step` reaches `needle`, following
/// nested chainers (upstream's recursive `contains`). Depth-bounded so a ring
/// of chainers terminates; a ring that closes is exactly the reach being
/// asked about, so the bound only guards the walk.
#[allow(clippy::too_many_arguments)]
fn chainer_chain_reaches(
    from: [i32; 3],
    step: [i32; 3],
    needle: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
    facing_at: &dyn Fn([i32; 3]) -> Option<String>,
    depth: usize,
) -> bool {
    if depth == 0 {
        return false;
    }
    for offset in 1..=CHAINER_MAX_CONNECTIONS as i32 {
        let pos = [
            from[0] + step[0] * offset,
            from[1] + step[1] * offset,
            from[2] + step[2] * offset,
        ];
        if pos == needle {
            return true;
        }
        let Some(id) = block_at(pos) else {
            return false;
        };
        if is_chainer_relay(&id) {
            continue;
        }
        if id == CHAINER_ID {
            let Some(other) = facing_at(pos).and_then(|face| chainer_step(&face)) else {
                return false;
            };
            if chainer_chain_reaches(pos, other, needle, block_at, facing_at, depth - 1) {
                return true;
            }
            continue;
        }
        if !is_chainer_linkable(&id) {
            return false;
        }
    }
    false
}

/// Scan the straight line a chainer faces, as `ChainerLinks.invalidate` does:
/// positions `1..=64` along `facing`, relays passing with no handler, linkable
/// machines joining (energy targets among them), the first other block ending
/// the chain quietly, and a neighbouring chainer that faces along or against
/// the line — or whose own chain reaches back to `origin` — clearing
/// everything at its position.
pub fn chainer_scan(
    origin: [i32; 3],
    facing: &str,
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
    facing_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> ChainerLinks {
    let mut links = ChainerLinks::default();
    let Some(step) = chainer_step(facing) else {
        return links;
    };
    let opposite = [-step[0], -step[1], -step[2]];
    for offset in 1..=CHAINER_MAX_CONNECTIONS as i32 {
        let pos = [
            origin[0] + step[0] * offset,
            origin[1] + step[1] * offset,
            origin[2] + step[2] * offset,
        ];
        let Some(id) = block_at(pos) else {
            break;
        };
        if is_chainer_relay(&id) {
            links.positions.push(pos);
            links.relays += 1;
            continue;
        }
        if id == CHAINER_ID {
            let other = facing_at(pos).and_then(|face| chainer_step(&face));
            let cyclic = other.is_some_and(|other_step| {
                chainer_chain_reaches(pos, other_step, origin, block_at, facing_at, 16)
            });
            if other == Some(step) || other == Some(opposite) || cyclic {
                return ChainerLinks {
                    fail: Some(pos),
                    ..ChainerLinks::default()
                };
            }
            links.positions.push(pos);
            links.targets.push(pos);
            continue;
        }
        if !is_chainer_linkable(&id) {
            break;
        }
        links.positions.push(pos);
        if chainer_target_takes_energy(&id) {
            links.targets.push(pos);
        }
    }
    links
}

/// One target the energy handler may push into: where it stands and how much
/// FE it holds against its capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainerTarget {
    /// The block's position.
    pub pos: [i32; 3],
    /// The FE it currently holds.
    pub amount: i32,
    /// Its buffer's capacity in FE.
    pub capacity: i32,
}

/// What one chainer tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainerTick {
    /// How many connections the chain held (0 when it failed).
    pub links: usize,
    /// The FE forwarded into the linked machines.
    pub moved_fe: i32,
    /// Whether the chain failed and nothing was forwarded.
    pub failed: bool,
}

/// What the chainer tick reads and writes outside its own store: the chain in
/// front of it, each target's fill, and the push into a target.
pub trait ChainerPorts {
    /// The chain as scanned now.
    fn links(&self) -> ChainerLinks;
    /// One target's current fill.
    fn target(&mut self, pos: [i32; 3]) -> ChainerTarget;
    /// Puts up to `amount` FE into the target at `pos`, answering how much it
    /// took (never more than its room or the chainer's per-call cap).
    fn receive(&mut self, pos: [i32; 3], amount: i32) -> i32;
}

/// The chainer state that is saved: its transit store, and nothing else
/// (upstream saves only the link count and the fail position, both recomputed
/// here fresh each tick — see `notes.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChainerSaved {
    /// The FE waiting to be forwarded.
    pub energy: i32,
}

/// The machine chainer: a transit store and the tick that forwards it into the
/// chain's machines, capped per tick at the tier transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chainer {
    /// The FE waiting to be forwarded.
    pub energy: i32,
}

impl Chainer {
    /// The chainer a saved state describes, clamped to the store.
    pub fn from_saved(saved: &ChainerSaved) -> Self {
        Self {
            energy: saved.energy.clamp(0, CHAINER_BUFFER_FE),
        }
    }

    /// The state to save back.
    pub fn saved(&self) -> ChainerSaved {
        ChainerSaved {
            energy: self.energy.clamp(0, CHAINER_BUFFER_FE),
        }
    }

    /// What `amount` FE more would leave in the store (the harness control's
    /// arithmetic, as the other machines').
    pub fn insert_fe(&self, amount: i32) -> i32 {
        self.energy
            .saturating_add(amount.max(0))
            .min(CHAINER_BUFFER_FE)
    }

    /// One tick of `ChainerEnergyHandler.receive` over the chain: up to the
    /// per-call cap out of the store, distributed in link order into each
    /// target's room. A failed chain forwards nothing; unlinked or unpowered,
    /// the store simply stands.
    pub fn tick(&mut self, ports: &mut dyn ChainerPorts) -> ChainerTick {
        let links = ports.links();
        if links.fail.is_some() {
            return ChainerTick {
                links: 0,
                moved_fe: 0,
                failed: true,
            };
        }
        let mut budget = self.energy.min(CHAINER_MAX_TRANSFER_FE);
        let mut moved = 0;
        for pos in &links.targets {
            if budget <= 0 {
                break;
            }
            let target = ports.target(*pos);
            let room = (target.capacity - target.amount).max(0);
            let want = room.min(budget);
            if want <= 0 {
                continue;
            }
            let got = ports.receive(*pos, want).clamp(0, want);
            budget -= got;
            moved += got;
        }
        self.energy = (self.energy - moved).clamp(0, CHAINER_BUFFER_FE);
        ChainerTick {
            links: links.count(),
            moved_fe: moved,
            failed: false,
        }
    }
}

/// What `/extended_industrialization info` prints for a chainer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainerStatus {
    /// The FE in the transit store.
    pub energy: i32,
    /// The store's capacity.
    pub capacity: i32,
    /// The facing the chain runs along.
    pub facing: String,
    /// The scanned chain.
    pub links: ChainerLinks,
    /// The FE one tick may forward.
    pub max_transfer_fe: i32,
}

impl Chainer {
    /// The readout for a chainer facing `facing` with the given chain.
    pub fn status(&self, facing: &str, links: ChainerLinks) -> ChainerStatus {
        ChainerStatus {
            energy: self.energy,
            capacity: CHAINER_BUFFER_FE,
            facing: facing.to_owned(),
            links,
            max_transfer_fe: CHAINER_MAX_TRANSFER_FE,
        }
    }
}

// ---------------------------------------------------------------------------
// The tesla family (slice 16): coil, tower, receiver and receiver hatches.
//
// Upstream semantics (tag `1.16.5-1.21.1`, see FINDINGS slice 16): a tesla
// network has one transmitter (coil or tower) keyed by its own position and
// any number of receivers. A receiver may take energy only from a network of
// exactly its cable tier (`TeslaReceiverComponent.checkReceiveFrom` reports
// MISMATCHING_VOLTAGE first) and only within the transmitter's range on every
// axis (`TeslaReceiver.checkReceiveFrom`). The transmitter's tick pays a
// passive drain first and transmits only when the drain was paid in full
// (`TeslaCoilMachineBlockEntity.tick`, `TeslaTowerBlockEntity.tick`), moving
// at most its transfer limit, shared fairly over the receivers
// (`TeslaNetwork.receive` -> `TransferHelper.distributeLong`). A receiver
// joins a network only when the calibrator has written that transmitter's
// key onto it (`TeslaCalibratorItem`, slice 21): the glue reads the saved
// key per receiver and hands the tick (and the readout) whether it names
// this transmitter, so an unlinked receiver is inert here as upstream.

/// The tesla coil block (`EIMachines.java:399`).
pub const TESLA_COIL_ID: &str = "extended_industrialization:tesla_coil";
/// The tesla receiver block (`EIMachines.java:404`).
pub const TESLA_RECEIVER_ID: &str = "extended_industrialization:tesla_receiver";
/// The tesla tower controller block (`EIMachines.java:212`).
pub const TESLA_TOWER_ID: &str = "extended_industrialization:tesla_tower";
/// The tesla calibrator item (`EIItems.java:92`): sneak-use a transmitter to
/// select its network key onto the stack, use a receiver to link it.
pub const TESLA_CALIBRATOR_ID: &str = "extended_industrialization:tesla_calibrator";
/// The tesla handheld receiver item (`EIItems.java:93`): use it on a
/// transmitter to select that network onto the stack; its carrier then is a
/// mobile player receiver of that network (slice 22).
pub const TESLA_HANDHELD_RECEIVER_ID: &str = "extended_industrialization:tesla_handheld_receiver";
/// The tesla interdimensional upgrade item (`EIItems.java:95`, a plain item,
/// stacksTo 1, EPIC): consumed into a tower's upgrade slot to make the
/// tower's network interdimensional (slice 29).
pub const TESLA_INTERDIMENSIONAL_UPGRADE_ID: &str =
    "extended_industrialization:tesla_interdimensional_upgrade";
/// The tower's polished-silver casing block (the shape's `T` positions,
/// `TeslaTowerShapes`).
pub const POLISHED_SILVER_ID: &str = "extended_industrialization:polished_silver_machine_casing";
/// The coil's range (`EIConfig.teslaCoilRange`, default 32).
pub const TESLA_COIL_RANGE: i32 = 32;
/// The five winding blocks, in shape-tier order (`TeslaTowerBlockEntity.DEFAULT_TIERS`).
pub const TESLA_WINDING_IDS: [&str; 5] = [
    "extended_industrialization:copper_tesla_winding",
    "extended_industrialization:electrum_tesla_winding",
    "extended_industrialization:aluminum_tesla_winding",
    "extended_industrialization:annealed_copper_tesla_winding",
    "extended_industrialization:superconductor_tesla_winding",
];
/// The five receiver hatch blocks, in cable-tier order (`EIMachines.java:409-415`,
/// `CableTier.allTiers()`). The superconductor hatch's buffer overflows the
/// declared i32 FE capacity and is gated in support (see notes.md).
pub const TESLA_HATCH_IDS: [&str; 5] = [
    "extended_industrialization:lv_tesla_receiver_hatch",
    "extended_industrialization:mv_tesla_receiver_hatch",
    "extended_industrialization:hv_tesla_receiver_hatch",
    "extended_industrialization:ev_tesla_receiver_hatch",
    "extended_industrialization:superconductor_tesla_receiver_hatch",
];

/// A cable tier's EU value (`CableTier`: LV 32, MV 32*4, HV 32*4*8, EV *8,
/// SUPERCONDUCTOR 128,000,000). The tesla voltage a transmitter offers and a
/// receiver demands must match exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TeslaTier {
    /// `CableTier.LV`, 32 EU.
    Lv,
    /// `CableTier.MV`, 128 EU.
    Mv,
    /// `CableTier.HV`, 1,024 EU.
    Hv,
    /// `CableTier.EV`, 8,192 EU.
    Ev,
    /// `CableTier.SUPERCONDUCTOR`, 128,000,000 EU.
    Sv,
}

impl TeslaTier {
    /// Every tier, in voltage order.
    pub const ALL: [Self; 5] = [Self::Lv, Self::Mv, Self::Hv, Self::Ev, Self::Sv];

    /// The tier's EU value (`CableTier.eu`).
    #[must_use]
    pub const fn eu(self) -> i64 {
        match self {
            Self::Lv => 32,
            Self::Mv => 32 * 4,
            Self::Hv => 32 * 4 * 8,
            Self::Ev => 32 * 4 * 8 * 8,
            Self::Sv => 128_000_000,
        }
    }

    /// The tier's short name (`CableTier.name`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Lv => "lv",
            Self::Mv => "mv",
            Self::Hv => "hv",
            Self::Ev => "ev",
            Self::Sv => "superconductor",
        }
    }

    /// The cable tier's per-tick transfer (`CableTier.getMaxTransfer() = eu * 8` EU/t).
    #[must_use]
    pub const fn cable_transfer_eu(self) -> i64 {
        self.eu() * 8
    }

    /// The tesla buffer upstream builds for the tier: `30 * 20 * eu` EU
    /// (600 seconds of EU value), here in FE. This overflows i32 FE for the
    /// superconductor tier, which is why that hatch is gated in support.
    #[must_use]
    pub const fn buffer_fe(self) -> i64 {
        30 * 20 * self.eu() * FE_PER_EU as i64
    }

    /// The buffer clamped into the declared i32 FE capacity (the superconductor
    /// tier's saturation is recorded in notes.md; its hatch is not declared).
    #[must_use]
    pub fn buffer_fe_i32(self) -> i32 {
        i32::try_from(self.buffer_fe()).unwrap_or(i32::MAX)
    }
}

/// One winding tier of the tesla tower (`TeslaTowerTier`: the winding block,
/// the transfer limit, the range and the passive drain, in EU except range).
/// The five rows are `TeslaTowerBlockEntity.DEFAULT_TIERS`, identical to the
/// jar's `tesla_tower_tier` data map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeslaTowerTierInfo {
    /// The winding block id that builds this tier's shape.
    pub winding: &'static str,
    /// The cable tier the tier is paired with in `DEFAULT_TIERS` (upstream the
    /// tower's voltage comes from its energy hatches instead — deviation 39).
    pub tier: TeslaTier,
    /// EU a tick the transmitter may move (`CableTier.getMaxTransfer() * 6` of
    /// the paired tier).
    pub max_transfer_eu: i64,
    /// Blocks of range on every axis.
    pub max_distance: i32,
    /// EU a tick the passive drain costs before anything transmits.
    pub drain_eu: i64,
}

/// The tower's five registered tiers, smallest first (`DEFAULT_TIERS` order;
/// the shapes are sorted by distance, which this order already follows).
pub const TESLA_TOWER_TIERS: [TeslaTowerTierInfo; 5] = [
    TeslaTowerTierInfo {
        winding: TESLA_WINDING_IDS[0],
        tier: TeslaTier::Lv,
        max_transfer_eu: 1_536,
        max_distance: 32,
        drain_eu: 64,
    },
    TeslaTowerTierInfo {
        winding: TESLA_WINDING_IDS[1],
        tier: TeslaTier::Mv,
        max_transfer_eu: 6_144,
        max_distance: 64,
        drain_eu: 256,
    },
    TeslaTowerTierInfo {
        winding: TESLA_WINDING_IDS[2],
        tier: TeslaTier::Hv,
        max_transfer_eu: 49_152,
        max_distance: 128,
        drain_eu: 1_024,
    },
    TeslaTowerTierInfo {
        winding: TESLA_WINDING_IDS[3],
        tier: TeslaTier::Ev,
        max_transfer_eu: 393_216,
        max_distance: 256,
        drain_eu: 4_096,
    },
    TeslaTowerTierInfo {
        winding: TESLA_WINDING_IDS[4],
        tier: TeslaTier::Sv,
        max_transfer_eu: 6_144_000_000,
        max_distance: 512,
        drain_eu: 16_384,
    },
];

/// Whether a receiver may take energy from a transmitter's network
/// (`TeslaReceiverState`, the states this port's readout reports).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeslaReceiverState {
    /// Linked, same voltage, in range.
    Success,
    /// No transmitter answers for this receiver.
    NoLink,
    /// The transmitter's voltage is not the receiver's.
    MismatchingVoltage,
    /// Same voltage, but a coordinate is past the transmitter's range.
    TooFar,
}

impl TeslaReceiverState {
    /// Whether energy may flow.
    #[must_use]
    pub const fn is_success(self) -> bool {
        matches!(self, Self::Success)
    }

    /// The name the readout prints.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::NoLink => "no_link",
            Self::MismatchingVoltage => "mismatching_voltage",
            Self::TooFar => "too_far",
        }
    }
}

/// Whether `a` is within `range` of `b` on every axis (`TeslaReceiver.
/// checkReceiveFrom` compares each coordinate difference to the max distance).
#[must_use]
pub fn tesla_in_range(a: [i32; 3], b: [i32; 3], range: i32) -> bool {
    (a[0] - b[0]).abs() <= range && (a[1] - b[1]).abs() <= range && (a[2] - b[2]).abs() <= range
}

/// The network key naming a transmitter (`TeslaNetwork` keyed by the
/// transmitter's `WorldPos`): its dimension id and block position as
/// `"{dimension}@{x},{y},{z}"` — the word the calibrator's selection and a
/// receiver's saved link carry.
#[must_use]
pub fn tesla_network_key(dimension: &str, pos: [i32; 3]) -> String {
    format!("{dimension}@{},{},{}", pos[0], pos[1], pos[2])
}

/// Parse a [`tesla_network_key`] back into its dimension id and position;
/// anything else (no `@`, a missing or extra coordinate, a non-number)
/// parses to `None`.
#[must_use]
pub fn tesla_parse_network_key(key: &str) -> Option<(&str, [i32; 3])> {
    let (dimension, coords) = key.split_once('@')?;
    if dimension.is_empty() {
        return None;
    }
    let mut pos = [0i32; 3];
    let mut parts = coords.split(',');
    for slot in &mut pos {
        *slot = parts.next()?.parse().ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    Some((dimension, pos))
}

/// The state of a receiver at `rx_pos` fed by a transmitter whose source
/// stands at `tx_source`: the link is checked first (a receiver joins a
/// network only by the calibrator's saved key), then voltage, then — unless
/// the transmitter is interdimensional (`TeslaTowerUpgradeComponent` in its
/// slot, slice 29) — the per-axis range
/// (`TeslaReceiverComponent.checkReceiveFrom` over
/// `TeslaReceiver.checkReceiveFrom`, whose first test is the
/// interdimensional shortcut). Same-level is the caller's fact (the scan
/// runs in one level), so the dimension half of the shortcut is the
/// caller's to have already established.
#[must_use]
pub fn tesla_check(
    linked: bool,
    tx_source: [i32; 3],
    rx_pos: [i32; 3],
    tx_range: i32,
    tx_tier: TeslaTier,
    rx_tier: TeslaTier,
    interdimensional: bool,
) -> TeslaReceiverState {
    if !linked {
        TeslaReceiverState::NoLink
    } else if tx_tier != rx_tier {
        TeslaReceiverState::MismatchingVoltage
    } else if interdimensional || tesla_in_range(tx_source, rx_pos, tx_range) {
        TeslaReceiverState::Success
    } else {
        TeslaReceiverState::TooFar
    }
}

/// The cable tier of a receiver block: the single-block receiver is LV here
/// (upstream its voltage follows the casing hull in its GUI slot, an MI item
/// this package does not register — deviation 39), and each hatch carries its
/// own tier.
#[must_use]
pub fn tesla_receiver_tier(block_id: &str) -> Option<TeslaTier> {
    if block_id == TESLA_RECEIVER_ID {
        return Some(TeslaTier::Lv);
    }
    TESLA_HATCH_IDS
        .iter()
        .zip(TeslaTier::ALL)
        .find(|(id, _)| **id == block_id)
        .map(|(_, tier)| tier)
}

/// Whether a block is a tesla receiver (the single block or a hatch).
#[must_use]
pub fn is_tesla_receiver(block_id: &str) -> bool {
    tesla_receiver_tier(block_id).is_some()
}

/// The network key an offhand placement link writes onto a freshly placed
/// receiver: upstream's `EntityPlaceEvent` handler in
/// `TeslaCalibratorItem` links the placed receiver when the placer's
/// offhand stack carries a selected network — the selection's presence is
/// the condition (no item-id check upstream; the calibrator and the
/// handheld receiver both write it). `None` when the placed block is no
/// receiver or the offhand carries no (or an empty) selection.
#[must_use]
pub fn tesla_offhand_link(placed_block_id: &str, offhand_selected: Option<&str>) -> Option<String> {
    let key = offhand_selected.filter(|key| !key.is_empty())?;
    is_tesla_receiver(placed_block_id).then(|| key.to_owned())
}

/// The cable tier of a receiver hatch block (never the single-block
/// receiver, whose block entity has no replace interaction upstream).
#[must_use]
pub fn tesla_hatch_tier(block_id: &str) -> Option<TeslaTier> {
    TESLA_HATCH_IDS
        .iter()
        .zip(TeslaTier::ALL)
        .find(|(id, _)| **id == block_id)
        .map(|(_, tier)| tier)
}

/// One hatch replace-swap's carried state: the new hatch block and tier,
/// the buffer charge carried onto it (the old saved charge clamped to the
/// new capacity, MI `EnergyComponent.readNbt`'s rule), and the network key
/// the new hatch ends linked to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeslaHatchSwap {
    /// The block the hatch becomes (`TESLA_HATCH_IDS` at `new_tier`).
    pub new_block_id: &'static str,
    /// The new hatch's cable tier.
    pub new_tier: TeslaTier,
    /// The FE carried from the old hatch's buffer, clamped to the new one.
    pub carry_energy_fe: i32,
    /// The saved key after the swap: the offhand selection when a main-hand
    /// click carried one, else the old hatch's saved key.
    pub link: Option<String>,
}

/// The hatch replace-swap rule (`TeslaReceiverHatchBlockEntity.
/// tryReplaceHatch:248-307`): holding a hatch item of a different tier
/// against a hatch replaces it in place; the new block entity loads the
/// old saved data (buffer clamped, saved network carried), and only a
/// **main-hand** click whose offhand stack carries a selection overwrites
/// the key. `None` keeps the click untouched — a non-hatch on either side,
/// the same tier, or the superconductor tier, whose hatch block entity
/// this package does not declare (`blocked(ModEnergyBuffer capacity i32
/// overflow)`, deviation 39).
#[must_use]
pub fn tesla_hatch_swap(
    current_id: &str,
    held_id: &str,
    main_hand: bool,
    offhand_selected: Option<&str>,
    old_link: Option<&str>,
    old_energy_fe: i32,
) -> Option<TeslaHatchSwap> {
    let current = tesla_hatch_tier(current_id)?;
    let new_tier = tesla_hatch_tier(held_id)?;
    if current == new_tier || current == TeslaTier::Sv || new_tier == TeslaTier::Sv {
        return None;
    }
    let link = if main_hand {
        offhand_selected
            .filter(|key| !key.is_empty())
            .map(|key| key.to_owned())
            .or_else(|| old_link.map(|key| key.to_owned()))
    } else {
        old_link.map(|key| key.to_owned())
    };
    Some(TeslaHatchSwap {
        new_block_id: TESLA_HATCH_IDS[TeslaTier::ALL
            .iter()
            .position(|tier| *tier == new_tier)
            .unwrap_or(0)],
        new_tier,
        carry_energy_fe: old_energy_fe.clamp(0, new_tier.buffer_fe_i32()),
        link,
    })
}

/// What a tower shape member block is: the clean-stainless casing `S` (the
/// energy-hatch positions upstream), the stainless pipe `P`, the polished
/// silver casing `T`, or the tier's winding block `W`/`w`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeslaRole {
    /// `S`: clean stainless steel machine casing, hatch-flagged upstream.
    Casing,
    /// `P`: stainless steel machine casing pipe.
    Pipe,
    /// `T`: polished silver machine casing.
    Silver,
    /// `W`/`w`: the shape tier's winding block.
    Winding,
}

/// One block of a tesla tower shape, at its template offset from the
/// controller (`TeslaTowerShapes.pattern` through MI's `LayeredBuilder`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeslaMember {
    /// The template offset `(x, y, z)`; the controller `(0, 0, 0)` is not a member.
    pub offset: [i32; 3],
    /// What the position takes.
    pub role: TeslaRole,
}

/// The tower pattern layers (`TeslaTowerShapes.pattern`): each layer is
/// seven strings of seven (`S` clean-stainless casing, `P` pipe casing, `T`
/// polished silver casing, `W`/`w` the tier winding, `#` the controller).
/// The seventeen layers bottom to top are: the base layer, the first
/// winding ring, then winding and ringed-winding layers alternating, and
/// the ball end/middle layers closing the top.
const TESLA_TOWER_BASE: [&str; 7] = [
    " SSSSS ", "SSWWWSS", "SWWWWWS", "SWWwWWS", "SWWWWWS", "SSWWWSS", " SS#SS ",
];
/// The first winding ring layer.
const TESLA_TOWER_RING: [&str; 7] = [
    "       ", "  WWW  ", " W   W ", " W w W ", " W   W ", "  WWW  ", "       ",
];
/// A lone-winding layer: one winding block on the tower axis.
const TESLA_TOWER_WINDING: [&str; 7] = [
    "       ", "       ", "       ", "   w   ", "       ", "       ", "       ",
];
/// A ringed winding layer: silver ring and pipe columns around the axis.
const TESLA_TOWER_RINGED: [&str; 7] = [
    "       ", "  TTT  ", " T P T ", " TPwPT ", " T P T ", "  TTT  ", "       ",
];
/// The ball's end layer.
const TESLA_TOWER_BALL_END: [&str; 7] = [
    "       ", "       ", "  TTT  ", "  TTT  ", "  TTT  ", "       ", "       ",
];
/// The ball's middle layer.
const TESLA_TOWER_BALL_MID: [&str; 7] = [
    "       ", "  TTT  ", " TTTTT ", " TTTTT ", " TTTTT ", "  TTT  ", "       ",
];

/// A tesla tower shape for one winding tier: the same 212 members for every
/// tier, the winding positions taking that tier's block. Decoded as upstream
/// decodes it: `layersConvertFromVertical` transposes the pattern, then MI's
/// `LayeredBuilder` puts the controller `#` at the origin and adds
/// `(k - 3, j, 6 - i)` for converted layer `i`, row `j`, char `k` — here
/// layer `j` is the y level, row `i` runs z 6..=0 and char `k` runs x -3..=3.
#[must_use]
pub fn tesla_tower_shape(_tier_index: usize) -> Vec<TeslaMember> {
    let layers: [&[&str; 7]; 17] = [
        &TESLA_TOWER_BASE,
        &TESLA_TOWER_RING,
        &TESLA_TOWER_WINDING,
        &TESLA_TOWER_WINDING,
        &TESLA_TOWER_RINGED,
        &TESLA_TOWER_WINDING,
        &TESLA_TOWER_RINGED,
        &TESLA_TOWER_WINDING,
        &TESLA_TOWER_RINGED,
        &TESLA_TOWER_WINDING,
        &TESLA_TOWER_RINGED,
        &TESLA_TOWER_WINDING,
        &TESLA_TOWER_BALL_END,
        &TESLA_TOWER_BALL_MID,
        &TESLA_TOWER_BALL_MID,
        &TESLA_TOWER_BALL_MID,
        &TESLA_TOWER_BALL_END,
    ];
    let mut members = Vec::new();
    for (y, layer) in layers.iter().enumerate() {
        for (i, row) in layer.iter().enumerate() {
            for (k, ch) in row.chars().enumerate() {
                let role = match ch {
                    'S' => TeslaRole::Casing,
                    'P' => TeslaRole::Pipe,
                    'T' => TeslaRole::Silver,
                    'W' | 'w' => TeslaRole::Winding,
                    _ => continue,
                };
                members.push(TeslaMember {
                    offset: [
                        i32::try_from(k).unwrap_or(0) - 3,
                        i32::try_from(y).unwrap_or(0),
                        6 - i32::try_from(i).unwrap_or(0),
                    ],
                    role,
                });
            }
        }
    }
    members
}

/// The block a tower member position takes for a shape tier.
#[must_use]
pub fn tesla_tower_member_block(tier_index: usize, role: TeslaRole) -> &'static str {
    match role {
        TeslaRole::Casing => "extended_industrialization:clean_stainless_steel_machine_casing",
        TeslaRole::Pipe => "extended_industrialization:stainless_steel_machine_casing_pipe",
        TeslaRole::Silver => POLISHED_SILVER_ID,
        TeslaRole::Winding => TESLA_TOWER_TIERS[tier_index].winding,
    }
}

/// A template offset in the world: MI's `ShapeMatcher.toWorldPos` rotation
/// for the controller's facing (the same table the farmers match with).
#[must_use]
pub fn tesla_to_world(controller: [i32; 3], facing: &str, offset: [i32; 3]) -> [i32; 3] {
    farmer_to_world(controller, facing, offset)
}

/// The winding tier index whose shape `block_at` completes at this
/// controller, smallest first, or `None` when no registered shape matches
/// (upstream's matcher also refuses mismatched energy-hatch tiers; here the
/// casing positions take the clean-stainless block, deviation 39).
#[must_use]
pub fn tesla_tower_formed_shape(
    facing: &str,
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> Option<usize> {
    (0..TESLA_TOWER_TIERS.len()).find(|&index| {
        tesla_tower_shape(index).into_iter().all(|member| {
            let pos = tesla_to_world(controller, facing, member.offset);
            block_at(pos).as_deref() == Some(tesla_tower_member_block(index, member.role))
        })
    })
}

/// The tower's transmission source (`TeslaTowerBlockEntity.getTopLoadPosition`):
/// three blocks behind the facing direction and fourteen up.
#[must_use]
pub fn tesla_tower_source(controller: [i32; 3], facing: &str) -> [i32; 3] {
    let behind = match facing {
        "north" => [0, 0, 3],
        "south" => [0, 0, -3],
        "east" => [-3, 0, 0],
        _ => [3, 0, 0],
    };
    [
        controller[0] + behind[0],
        controller[1] + 14,
        controller[2] + behind[2],
    ]
}

/// One receiver a transmitter's tick can see: where it stands, its voltage
/// and how much room its buffer has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeslaRxTarget {
    /// The receiver block's position.
    pub pos: [i32; 3],
    /// The receiver's cable tier.
    pub tier: TeslaTier,
    /// Free FE in its buffer.
    pub room_fe: i32,
    /// Whether the receiver's saved network key names this transmitter
    /// (the calibrator's link; upstream `TeslaReceiver.hasNetwork` over the
    /// transmitter's key).
    pub linked: bool,
}

/// One player receiver a transmitter's tick can see (slice 22): a carrier
/// whose handheld receiver names this transmitter. Upstream
/// `PlayerTeslaReceiver` is mobile and has **no voltage check** (its
/// `getCableTier` throws; the default `TeslaReceiver.checkReceiveFrom` has
/// no tier term), so there is no tier here — only the link and the per-axis
/// range test. `room_fe` is the total room of the carrier's inventory
/// energy items (upstream's `receiveEnergy(max, simulate)`), which is what
/// the transmitter's fair share sorts by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeslaPlayerTarget {
    /// The carrier's block position.
    pub pos: [i32; 3],
    /// Free FE across the carrier's chargeable inventory items.
    pub room_fe: i32,
    /// Whether a handheld the carrier holds names this transmitter.
    pub linked: bool,
}

/// Whether a player receiver may take energy from a transmitter
/// (`TeslaReceiver.checkReceiveFrom` as `PlayerTeslaReceiver` inherits it:
/// link first, then the interdimensional shortcut or the per-axis range —
/// never voltage).
#[must_use]
pub fn tesla_player_check(
    linked: bool,
    tx_source: [i32; 3],
    rx_pos: [i32; 3],
    tx_range: i32,
    interdimensional: bool,
) -> TeslaReceiverState {
    if !linked {
        TeslaReceiverState::NoLink
    } else if interdimensional || tesla_in_range(tx_source, rx_pos, tx_range) {
        TeslaReceiverState::Success
    } else {
        TeslaReceiverState::TooFar
    }
}

/// Whether a tower's upgrade slot takes the held stack
/// (`TeslaTowerUpgradeComponent.onUse`): only the interdimensional upgrade,
/// and only into an empty slot — anything else passes to the default block
/// interaction.
#[must_use]
pub const fn tesla_upgrade_accepts(slot_empty: bool, held_is_upgrade: bool) -> bool {
    slot_empty && held_is_upgrade
}

/// How a carrier's inventory takes `amount` FE (`ChargeInventoryHelper.
/// charge` upstream): **sequentially** in the order the rooms are given
/// (armor, then main inventory, then offhand) — each item takes up to what
/// is left, clamped by its own room. Answers the FE each room took.
#[must_use]
pub fn tesla_player_charge(rooms: &[i32], amount: i32) -> Vec<i32> {
    let mut remaining = amount.max(0);
    let mut taken = Vec::with_capacity(rooms.len());
    for room in rooms {
        let got = remaining.min((*room).max(0));
        taken.push(got);
        remaining -= got;
    }
    taken
}

/// What the glue hands a transmitter tick: every receiver in the scan cube
/// (the runtime filters by tier and range) and the insert that actually
/// lands FE through a receiver's declared energy capability.
pub trait TeslaPorts {
    /// The receivers in reach of the scan.
    fn receivers(&mut self) -> Vec<TeslaRxTarget>;
    /// Insert up to `amount` FE at `pos`, answering what landed.
    fn receive(&mut self, pos: [i32; 3], amount: i32) -> i32;
    /// The player receivers in reach of the scan (slice 22); empty for a
    /// ports view with no player scan.
    fn player_receivers(&mut self) -> Vec<TeslaPlayerTarget> {
        Vec::new()
    }
    /// Charge a carrier's inventory items sequentially with up to `amount`
    /// FE, answering what landed.
    fn receive_player(&mut self, _pos: [i32; 3], _amount: i32) -> i32 {
        0
    }
}

/// What one transmitter tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeslaTick {
    /// FE paid to the passive drain (a partial payment is lost upstream-style:
    /// the tick extracts it, then transmits nothing).
    pub drained_fe: i32,
    /// FE delivered to receivers.
    pub transmitted_fe: i32,
    /// Receivers that took energy this tick.
    pub receivers: usize,
}

/// A tesla transmitter's tick state (the coil, or a formed tower): its stored
/// FE and its transfer limits. The singing-coil note (1 EU drain while a note
/// block sings) is not ported — there is no note-block read here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeslaTransmitter {
    /// Stored FE.
    pub energy_fe: i32,
    /// The voltage offered.
    pub tier: TeslaTier,
    /// Passive drain a tick, FE.
    pub drain_fe: i32,
    /// Transfer limit a tick, FE.
    pub transfer_fe: i32,
    /// Range on every axis, blocks.
    pub range: i32,
    /// The source position ranges are measured from.
    pub source: [i32; 3],
    /// Whether the transmitter is interdimensional (a tower with the
    /// upgrade in its slot; a coil never is — upstream looks the upgrade
    /// component up on the machine, and only the tower has one).
    pub interdimensional: bool,
}

/// A coil at `source` holding `energy_fe` (LV: `CableTier.LV` by default, the
/// hull slot upstream either leaves empty or fills with an MI hull this
/// package does not register — deviation 39).
#[must_use]
pub fn tesla_coil(source: [i32; 3], energy_fe: i32) -> TeslaTransmitter {
    TeslaTransmitter {
        energy_fe: energy_fe.max(0),
        tier: TeslaTier::Lv,
        drain_fe: i32::try_from(TeslaTier::Lv.eu() / 16 * FE_PER_EU as i64).unwrap_or(0),
        transfer_fe: i32::try_from(TeslaTier::Lv.cable_transfer_eu() * FE_PER_EU as i64)
            .unwrap_or(i32::MAX),
        range: TESLA_COIL_RANGE,
        source,
        interdimensional: false,
    }
}

/// A tower transmitter for winding tier `tier_index` (`TeslaTransferLimits.
/// of(cableTier, towerTier)`), or `None` past the registered tiers. FE rates
/// saturate at i32 for the superconductor tier (its EU transfer * 10 FE
/// overflows; see notes.md). `interdimensional` is the upgrade slot's state
/// (`TeslaTowerUpgradeComponent.isInterdimensional`, slice 29).
#[must_use]
pub fn tesla_tower_tx(
    source: [i32; 3],
    tier_index: usize,
    energy_fe: i32,
    interdimensional: bool,
) -> Option<TeslaTransmitter> {
    let info = TESLA_TOWER_TIERS.get(tier_index)?;
    Some(TeslaTransmitter {
        energy_fe: energy_fe.max(0),
        tier: info.tier,
        drain_fe: i32::try_from(info.drain_eu * FE_PER_EU as i64).unwrap_or(i32::MAX),
        transfer_fe: i32::try_from(info.max_transfer_eu * FE_PER_EU as i64).unwrap_or(i32::MAX),
        range: info.max_distance,
        source,
        interdimensional,
    })
}

impl TeslaTransmitter {
    /// One tick (`TeslaCoilMachineBlockEntity.tick` /
    /// `TeslaTowerBlockEntity.tick`): pay the passive drain; only a full
    /// payment transmits, at most the transfer limit, shared fairly over the
    /// same-tier in-range receivers sorted by room (upstream shuffles first,
    /// then sorts by simulated room in `distributeLong`).
    pub fn tick(&mut self, ports: &mut dyn TeslaPorts) -> TeslaTick {
        let drained = self.energy_fe.min(self.drain_fe).max(0);
        self.energy_fe -= drained;
        if drained != self.drain_fe {
            return TeslaTick {
                drained_fe: drained,
                transmitted_fe: 0,
                receivers: 0,
            };
        }
        // One fair-share pass over block receivers and player receivers
        // alike (upstream `TeslaNetwork.receive` buckets by priority — all
        // zero here — then `distributeLong` over every receiver): block
        // receivers must match voltage, player receivers have no tier.
        enum Target {
            Block(TeslaRxTarget),
            Player(TeslaPlayerTarget),
        }
        impl Target {
            fn pos(&self) -> [i32; 3] {
                match self {
                    Self::Block(target) => target.pos,
                    Self::Player(target) => target.pos,
                }
            }

            fn room_fe(&self) -> i32 {
                match self {
                    Self::Block(target) => target.room_fe,
                    Self::Player(target) => target.room_fe,
                }
            }
        }
        let mut targets: Vec<Target> = ports
            .receivers()
            .into_iter()
            .filter(|target| {
                target.linked
                    && target.tier == self.tier
                    && target.room_fe > 0
                    && (self.interdimensional
                        || tesla_in_range(self.source, target.pos, self.range))
            })
            .map(Target::Block)
            .collect();
        targets.extend(
            ports
                .player_receivers()
                .into_iter()
                .filter(|target| {
                    target.room_fe > 0
                        && tesla_player_check(
                            target.linked,
                            self.source,
                            target.pos,
                            self.range,
                            self.interdimensional,
                        )
                        .is_success()
                })
                .map(Target::Player),
        );
        targets.sort_by_key(|target| (target.room_fe(), target.pos()));
        let mut remaining = self.transfer_fe.min(self.energy_fe).max(0);
        let total = remaining;
        let mut fed = 0;
        for (index, target) in targets.iter().enumerate() {
            let left = targets.len() - index;
            let share = remaining / i32::try_from(left).unwrap_or(1);
            let want = share.min(target.room_fe());
            let got = match target {
                Target::Block(_) => ports.receive(target.pos(), want).max(0),
                Target::Player(_) => ports.receive_player(target.pos(), want).max(0),
            };
            remaining -= got;
            self.energy_fe -= got;
            if got > 0 {
                fed += 1;
            }
        }
        TeslaTick {
            drained_fe: drained,
            transmitted_fe: total - remaining,
            receivers: fed,
        }
    }
}

// ---------------------------------------------------------------------------
// The lethal tesla coil (slice 21).
//
// Upstream semantics (tag `1.16.5-1.21.1`, see FINDINGS slices 16/21): the
// lethal coil is a transmitter-shaped block that hurts instead of feeding
// (`LethalTeslaCoilMachineBlockEntity`, `LethalTeslaCoilComponent`): buffer
// `30 * 20 * eu` EU behind the casing-selected tier (LV here, the coil's
// deviation-39 shape), and every 20th tick it can pay `eu / 8` EU it hurts
// every living entity in the ±2 box (config range 2) for `eu / 16` damage
// from the mod's own `tesla` damage type as a fake player (its placer).
// Players are hurt only when its GUI toggle is on (default off) and are
// never the placer. The damage type registers from this package's content
// datapack file (`data/.../damage_type/tesla.json`, probed in game slice
// 21); the fake-player source and placer exclusion have no pin surface
// (deviation 39), so the hurt carries no causing entity and the toggle's
// placer half is not ported.

/// The lethal tesla coil block (`EIMachines.java:417`).
pub const LETHAL_TESLA_COIL_ID: &str = "extended_industrialization:lethal_tesla_coil";
/// The damage type its hits name (`data/extended_industrialization/damage_type/tesla.json`:
/// message `extended_industrialization.tesla`, scaling never, exhaustion 0.1).
pub const LETHAL_DAMAGE_TYPE_ID: &str = "extended_industrialization:tesla";
/// LV buffer in FE (`30 * 20 * 32` EU, the coil's buffer).
pub const LETHAL_BUFFER_FE: i32 = 192_000;
/// EU a damage tick costs at LV (`tier.eu / 8` = 4 EU), here in FE.
pub const LETHAL_TICK_COST_FE: i32 = 40;
/// Damage a hit deals at LV (`tier.eu / 16` = 2.0; the superconductor tier's
/// configured `Integer.MAX_VALUE` is not reached by this LV block).
pub const LETHAL_DAMAGE: f32 = 2.0;
/// Affordable ticks between damage ticks (`DAMAGE_INTERVAL`).
pub const LETHAL_DAMAGE_INTERVAL: i64 = 20;
/// Half-extent of the damage box around the coil's centre, blocks
/// (`EIConfig.lethalTeslaCoil.range`, default 2; upstream's AABB is the
/// centre ± range ± 0.5).
pub const LETHAL_RANGE: f64 = 2.0;

/// What one lethal-coil tick decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LethalStep {
    /// Stored FE after the tick.
    pub energy_fe: i32,
    /// Whether this tick hurts (and paid the cost).
    pub hurt: bool,
}

/// The lethal coil's tick state: its paid-tick counter (upstream's
/// transient `tick`, saved here in the block entity — deviation 39).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LethalCoil {
    /// Affordable ticks banked so far.
    pub ticks: i64,
}

impl LethalCoil {
    /// One tick (`LethalTeslaCoilComponent.tick`): only a tick that can pay
    /// the cost in full advances the counter; every
    /// [`LETHAL_DAMAGE_INTERVAL`]-th paid tick (the first included) pays
    /// the cost and hurts.
    pub fn step(&mut self, energy_fe: i32) -> LethalStep {
        let energy_fe = energy_fe.max(0);
        if energy_fe < LETHAL_TICK_COST_FE {
            return LethalStep {
                energy_fe,
                hurt: false,
            };
        }
        let hurt = self.ticks % LETHAL_DAMAGE_INTERVAL == 0;
        self.ticks += 1;
        LethalStep {
            energy_fe: if hurt {
                energy_fe - LETHAL_TICK_COST_FE
            } else {
                energy_fe
            },
            hurt,
        }
    }
}

// ---------------------------------------------------------------------------
// The large configurable chest (slice 17).
//
// Upstream semantics (tag `1.16.5-1.21.1`, see FINDINGS slice 17): the chest
// is one pool of 54 `ConfigurableItemStack.standardIOSlot(true)` slots —
// player-insertable, pipe-insertable and pipe-extractable, on every face
// alike (`MachineBlockEntity.registerItemApi` ignores the direction). What is
// configurable is per slot: the pipe insert/extract toggles and the adjusted
// capacity (`adjCap`, default 64, clamped 0..64), saved with the slot. The
// only directional state is the orientation's single output face, chosen
// with the sneak-wrench, and the auto-extract toggle: when it is on, the
// tick pushes the inventory's pipe-extractable stacks into the neighbour on
// the output face (`MIInventory.autoExtractItems`). MI's own configurable
// chest is the same machine at 27 slots. There are no per-face slot modes
// and no input/storage/output routing upstream; the brief's west-in /
// east-out pointer is corrected by the artefact (see notes.md).

/// The large configurable chest block (`EIMachines.java:394`).
pub const CHEST_ID: &str = "extended_industrialization:large_configurable_chest";
/// The slot count (`LargeConfigurableChestMachineBlockEntity`: 54
/// `standardIOSlot(true)` stacks in a 9x6 grid).
pub const CHEST_SLOTS: usize = 54;
/// The adjusted capacity a fresh slot carries (`ConfigurableItemStack`:
/// `adjustedCapacity` starts at 64, clamped to 0..=64 by the GUI stepper).
pub const CHEST_DEFAULT_CAP: u32 = 64;
/// The six face words, in `Direction` number order (down, up, north, south,
/// west, east) — the order the container's `faces` list uses.
pub const CHEST_FACES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];

/// One slot's pipe configuration (`AbstractConfigurableStack`'s
/// `pipesInsert`/`pipesExtract` plus the item stack's `adjCap`). The
/// player-lock half of upstream's slot config is gated at this pin (see
/// notes.md deviation 40) and is not modelled here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChestSlotConfig {
    /// `pipesInsert`: a pipe (or the item capability) may put items in.
    pub pipes_insert: bool,
    /// `pipesExtract`: a pipe (or the auto-extract tick) may take items out.
    pub pipes_extract: bool,
    /// `adjCap`: the most this slot holds, on top of the item's own limit.
    pub cap: u32,
}

impl Default for ChestSlotConfig {
    fn default() -> Self {
        Self {
            pipes_insert: true,
            pipes_extract: true,
            cap: CHEST_DEFAULT_CAP,
        }
    }
}

impl ChestSlotConfig {
    /// Whether an automation insert may go into this slot holding
    /// `held_count` items now: `MIStorage.insert`'s `canPipesInsert` filter
    /// plus the capacity check (`getRemainingCapacityFor` > 0).
    #[must_use]
    pub fn admits(self, held_count: u32) -> bool {
        self.pipes_insert && held_count < self.cap
    }

    /// Whether automation may take items out of this slot
    /// (`AbstractConfigurableStack.extract`'s `pipesExtract` gate).
    #[must_use]
    pub const fn extractable(self) -> bool {
        self.pipes_extract
    }

    /// The saved bits: bit 0 pipe-insert, bit 1 pipe-extract (the cap rides
    /// in its own saved word).
    #[must_use]
    pub const fn bits(self) -> i32 {
        (self.pipes_insert as i32) | ((self.pipes_extract as i32) << 1)
    }

    /// A slot from its saved bits and cap word.
    #[must_use]
    pub fn from_bits(bits: i32, cap: i32) -> Self {
        Self {
            pipes_insert: bits & 1 != 0,
            pipes_extract: bits & 2 != 0,
            cap: cap.clamp(0, i32::try_from(CHEST_DEFAULT_CAP).unwrap_or(64)) as u32,
        }
    }
}

/// The four pipe modes a slot's GUI buttons offer (`SlotConfig`'s
/// insert/extract toggles): both ways, either way alone, or closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChestMode {
    /// `pipesInsert` and `pipesExtract` both on (the fresh slot).
    Open,
    /// `pipesInsert` only.
    InsertOnly,
    /// `pipesExtract` only.
    ExtractOnly,
    /// Neither way: the slot stores nothing through automation.
    Closed,
}

impl ChestMode {
    /// The mode a `chestslot` command word names.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "open" => Some(Self::Open),
            "insert" => Some(Self::InsertOnly),
            "extract" => Some(Self::ExtractOnly),
            "closed" => Some(Self::Closed),
            _ => None,
        }
    }

    /// The mode's command word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::InsertOnly => "insert",
            Self::ExtractOnly => "extract",
            Self::Closed => "closed",
        }
    }
}

/// The chest's saved configuration (`OrientationComponent` + the per-slot
/// configs): what the block entity's compound carries between restarts.
/// `slot_bits` bit 0/1 and `slot_caps` are parallel to the 54 slots; the
/// glue passes a default-filled array for a slot it never wrote, so a
/// fresh chest reads back as upstream's fresh one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChestSaved {
    /// The output face's word (`outputDirection`, default north).
    pub output_face: String,
    /// The auto-extract toggle (`extractItems`, default off).
    pub extract_items: bool,
    /// Per-slot pipe bits (`pipesInsert` bit 0, `pipesExtract` bit 1).
    pub slot_bits: [i32; CHEST_SLOTS],
    /// Per-slot adjusted capacities.
    pub slot_caps: [i32; CHEST_SLOTS],
}

impl Default for ChestSaved {
    fn default() -> Self {
        Self {
            output_face: "north".to_owned(),
            extract_items: false,
            slot_bits: [3; CHEST_SLOTS],
            slot_caps: [i32::try_from(CHEST_DEFAULT_CAP).unwrap_or(64); CHEST_SLOTS],
        }
    }
}

/// The chest's configuration in force: 54 slot configs, the output face and
/// the auto-extract toggle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChestConfig {
    /// Per-slot pipe configuration, in slot order.
    pub slots: Vec<ChestSlotConfig>,
    /// The output face's word: the neighbour the auto-extract tick pushes
    /// into (`orientation.outputDirection`).
    pub output_face: String,
    /// Whether the tick auto-extracts (`orientation.extractItems`).
    pub extract_items: bool,
}

impl Default for ChestConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl ChestConfig {
    /// A fresh chest: every slot open at capacity 64, output north,
    /// auto-extract off — upstream's defaults before the GUI is touched.
    #[must_use]
    pub fn new() -> Self {
        Self {
            slots: vec![ChestSlotConfig::default(); CHEST_SLOTS],
            output_face: "north".to_owned(),
            extract_items: false,
        }
    }

    /// The configuration a saved compound describes.
    #[must_use]
    pub fn from_saved(saved: &ChestSaved) -> Self {
        Self {
            slots: (0..CHEST_SLOTS)
                .map(|index| {
                    ChestSlotConfig::from_bits(saved.slot_bits[index], saved.slot_caps[index])
                })
                .collect(),
            output_face: if CHEST_FACES.contains(&saved.output_face.as_str()) {
                saved.output_face.clone()
            } else {
                "north".to_owned()
            },
            extract_items: saved.extract_items,
        }
    }

    /// The saved form of this configuration.
    #[must_use]
    pub fn saved(&self) -> ChestSaved {
        let mut slot_bits = [0; CHEST_SLOTS];
        let mut slot_caps = [0; CHEST_SLOTS];
        for (index, slot) in self.slots.iter().enumerate().take(CHEST_SLOTS) {
            slot_bits[index] = slot.bits();
            slot_caps[index] = i32::try_from(slot.cap).unwrap_or(64);
        }
        ChestSaved {
            output_face: self.output_face.clone(),
            extract_items: self.extract_items,
            slot_bits,
            slot_caps,
        }
    }

    /// One slot's configuration (the default for a slot past the end).
    #[must_use]
    pub fn slot(&self, index: usize) -> ChestSlotConfig {
        self.slots.get(index).copied().unwrap_or_default()
    }

    /// Set one slot's pipe mode; false when the slot does not exist.
    pub fn set_mode(&mut self, index: usize, mode: ChestMode) -> bool {
        let Some(slot) = self.slots.get_mut(index) else {
            return false;
        };
        (slot.pipes_insert, slot.pipes_extract) = match mode {
            ChestMode::Open => (true, true),
            ChestMode::InsertOnly => (true, false),
            ChestMode::ExtractOnly => (false, true),
            ChestMode::Closed => (false, false),
        };
        true
    }

    /// Set one slot's adjusted capacity, clamped to 0..=64 as upstream's
    /// GUI stepper clamps it; false when the slot does not exist.
    pub fn set_cap(&mut self, index: usize, cap: u32) -> bool {
        let Some(slot) = self.slots.get_mut(index) else {
            return false;
        };
        slot.cap = cap.min(CHEST_DEFAULT_CAP);
        true
    }

    /// The slots automation may not insert into (the readout's closed list):
    /// every slot whose `pipesInsert` is off.
    #[must_use]
    pub fn insert_closed(&self) -> Vec<usize> {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| !slot.pipes_insert)
            .map(|(index, _)| index)
            .collect()
    }

    /// What `/extended_industrialization info` prints for a chest.
    #[must_use]
    pub fn status(&self, occupied: &[bool]) -> ChestStatus {
        ChestStatus {
            filled: occupied
                .iter()
                .take(CHEST_SLOTS)
                .filter(|present| **present)
                .count(),
            slots: CHEST_SLOTS,
            output_face: self.output_face.clone(),
            extract_items: self.extract_items,
            insert_closed: self.insert_closed(),
        }
    }
}

/// What `/extended_industrialization info` prints for a chest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChestStatus {
    /// How many of the slots hold something.
    pub filled: usize,
    /// The slot count.
    pub slots: usize,
    /// The output face's word.
    pub output_face: String,
    /// Whether the auto-extract tick pushes to the output neighbour.
    pub extract_items: bool,
    /// The slots automation may not insert into.
    pub insert_closed: Vec<usize>,
}

/// The neighbour position a face word reaches from `pos` (`pos.relative(dir)`),
/// or none for a word that names no face.
#[must_use]
pub fn chest_face_offset(pos: [i32; 3], face: &str) -> Option<[i32; 3]> {
    let (dx, dy, dz) = match face {
        "down" => (0, -1, 0),
        "up" => (0, 1, 0),
        "north" => (0, 0, -1),
        "south" => (0, 0, 1),
        "west" => (-1, 0, 0),
        "east" => (1, 0, 0),
        _ => return None,
    };
    Some([pos[0] + dx, pos[1] + dy, pos[2] + dz])
}

/// The face opposite a face word (the side the neighbour is reached
/// through), or none for a word that names no face.
#[must_use]
pub fn chest_opposite_face(face: &str) -> Option<&'static str> {
    match face {
        "down" => Some("up"),
        "up" => Some("down"),
        "north" => Some("south"),
        "south" => Some("north"),
        "west" => Some("east"),
        "east" => Some("west"),
        _ => None,
    }
}

/// The slots the auto-extract tick may take from: occupied slots whose
/// `pipesExtract` is on (`MIStorage.extract`'s filter, applied per slot).
#[must_use]
pub fn chest_extractable_slots(config: &ChestConfig, occupied: &[bool]) -> Vec<usize> {
    (0..CHEST_SLOTS)
        .filter(|index| {
            occupied.get(*index).copied().unwrap_or(false) && config.slot(*index).extractable()
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The universal transformer (slice 18).
//
// Upstream semantics (tag `1.16.5-1.21.1`, see FINDINGS slice 18): one buffer
// of `200 * max(from.eu, to.eu)` EU behind two handlers — insertable gated on
// the FROM cable tier, extractable gated on the TO cable tier
// (`canConnect` equality). Energy is conserved: EU in is EU out; the
// "conversion" is voltage, expressed as (a) that capacity, (b) the face
// routing — step-up (`from < to`) feeds only the output face, step-down and
// equal feed every face but the output — and (c) delivering only to a
// neighbour of the TO tier. Both tiers default to LV until a casing hull
// item is put in the side's GUI slot; the output face defaults to north.
// The brief's "exact conversion ratio" pointer is corrected by the artefact:
// the ratio is 1:1 in EU (and so in this port's FE, at `FE_PER_EU` on both
// sides), and tier shows in capacity, routing and acceptance instead.

/// The universal transformer block (`EIMachines.java:376`).
pub const TRANSFORMER_ID: &str = "extended_industrialization:universal_transformer";
/// The face words in `Direction.values()` order, the order upstream's tick
/// walks its output faces in.
pub const TRANSFORMER_FACES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
/// The output face a fresh transformer carries (`OrientationComponent`:
/// `outputDirection` starts at north).
pub const TRANSFORMER_DEFAULT_OUTPUT: &str = "north";

/// The cable tier a command word names (`CableTier.name`, plus `sv` for the
/// superconductor tier's short name).
#[must_use]
pub fn transformer_tier_from_word(word: &str) -> Option<TeslaTier> {
    match word {
        "lv" => Some(TeslaTier::Lv),
        "mv" => Some(TeslaTier::Mv),
        "hv" => Some(TeslaTier::Hv),
        "ev" => Some(TeslaTier::Ev),
        "sv" | "superconductor" => Some(TeslaTier::Sv),
        _ => None,
    }
}

/// The transformer's buffer capacity in EU:
/// `200 * max(from.eu, to.eu)` (`UniversalTransformerMachineBlockEntity`'s
/// `EnergyComponent` supplier).
#[must_use]
pub const fn transformer_capacity_eu(from: TeslaTier, to: TeslaTier) -> i64 {
    let high = if from.eu() >= to.eu() {
        from.eu()
    } else {
        to.eu()
    };
    200 * high
}

/// The buffer capacity in FE. The superconductor pairings overflow i32 FE,
/// which is why they are gated in support (the SV hatch precedent).
#[must_use]
pub fn transformer_capacity_fe(from: TeslaTier, to: TeslaTier) -> i64 {
    transformer_capacity_eu(from, to) * i64::from(FE_PER_EU)
}

/// The capacity clamped into the declared i32 FE ceiling.
#[must_use]
pub fn transformer_capacity_fe_i32(from: TeslaTier, to: TeslaTier) -> i32 {
    i32::try_from(transformer_capacity_fe(from, to)).unwrap_or(i32::MAX)
}

/// The transformer's saved configuration (`TransformerTierComponent`'s
/// `casing_from`/`casing_to` stacks as tier words, plus the orientation's
/// `outputDirection`): what the block entity's compound carries. The glue
/// stores tier words where upstream stores the casing stacks — the casing
/// hull items are MI's, which this package does not register (notes.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformerSaved {
    /// The FROM tier's word (default lv).
    pub from: String,
    /// The TO tier's word (default lv).
    pub to: String,
    /// The output face's word (default north).
    pub output_face: String,
}

impl Default for TransformerSaved {
    fn default() -> Self {
        Self {
            from: String::new(),
            to: String::new(),
            output_face: TRANSFORMER_DEFAULT_OUTPUT.to_owned(),
        }
    }
}

/// One transformer's configuration: the tier its input side accepts, the
/// tier its output side delivers to, and its output face.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformerConfig {
    /// The FROM cable tier (the insertable side's `canConnect` tier).
    pub from: TeslaTier,
    /// The TO cable tier (the extractable side's `canConnect` tier).
    pub to: TeslaTier,
    /// The configured output face's word.
    pub output_face: String,
}

impl Default for TransformerConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl TransformerConfig {
    /// A fresh transformer: LV in, LV out, output north (both casing slots
    /// empty, `OrientationComponent`'s default output).
    #[must_use]
    pub fn new() -> Self {
        Self {
            from: TeslaTier::Lv,
            to: TeslaTier::Lv,
            output_face: TRANSFORMER_DEFAULT_OUTPUT.to_owned(),
        }
    }

    /// The configuration a saved form describes: an unknown tier word reads
    /// as LV (upstream's empty-or-unmatched casing), an unknown face as
    /// north.
    #[must_use]
    pub fn from_saved(saved: &TransformerSaved) -> Self {
        Self {
            from: transformer_tier_from_word(&saved.from).unwrap_or(TeslaTier::Lv),
            to: transformer_tier_from_word(&saved.to).unwrap_or(TeslaTier::Lv),
            output_face: if TRANSFORMER_FACES.contains(&saved.output_face.as_str()) {
                saved.output_face.clone()
            } else {
                TRANSFORMER_DEFAULT_OUTPUT.to_owned()
            },
        }
    }

    /// The saved form of this configuration.
    #[must_use]
    pub fn saved(&self) -> TransformerSaved {
        TransformerSaved {
            from: self.from.name().to_owned(),
            to: self.to.name().to_owned(),
            output_face: self.output_face.clone(),
        }
    }

    /// Whether this is a step-up (`from.eu < to.eu`), the branch that feeds
    /// only the output face and makes the output face the extractable one.
    #[must_use]
    pub const fn is_step_up(&self) -> bool {
        self.from.eu() < self.to.eu()
    }

    /// The buffer capacity in EU (`200 * max(from.eu, to.eu)`).
    #[must_use]
    pub fn capacity_eu(&self) -> i64 {
        transformer_capacity_eu(self.from, self.to)
    }

    /// The buffer capacity in FE.
    #[must_use]
    pub fn capacity_fe(&self) -> i64 {
        transformer_capacity_fe(self.from, self.to)
    }

    /// The faces the tick feeds, in `Direction.values()` order: step-up
    /// feeds the output face alone; step-down and equal feed every face
    /// but the output (`UniversalTransformerMachineBlockEntity.tick`).
    #[must_use]
    pub fn output_faces(&self) -> Vec<&'static str> {
        if self.is_step_up() {
            TRANSFORMER_FACES
                .iter()
                .copied()
                .filter(|face| *face == self.output_face.as_str())
                .collect()
        } else {
            TRANSFORMER_FACES
                .iter()
                .copied()
                .filter(|face| *face != self.output_face.as_str())
                .collect()
        }
    }

    /// Whether a neighbour of `neighbour`'s tier may receive from this
    /// transformer: the extractable handler's `canConnect(toTier)`.
    #[must_use]
    pub const fn accepts(&self, neighbour: Option<TeslaTier>) -> bool {
        match neighbour {
            Some(tier) => tier.eu() == self.to.eu(),
            None => false,
        }
    }

    /// This transformer's readout at `energy` FE stored.
    #[must_use]
    pub fn status(&self, energy: i32) -> TransformerStatus {
        TransformerStatus {
            energy,
            capacity_fe: self.capacity_fe(),
            from: self.from,
            to: self.to,
            output_face: self.output_face.clone(),
            step_up: self.is_step_up(),
        }
    }
}

/// A transformer's readout: its store against the dynamic capacity the
/// tiers give it, and the routing that capacity implies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformerStatus {
    /// Stored FE.
    pub energy: i32,
    /// The dynamic capacity in FE (`200 * max(from,to)` EU).
    pub capacity_fe: i64,
    /// The FROM tier.
    pub from: TeslaTier,
    /// The TO tier.
    pub to: TeslaTier,
    /// The configured output face.
    pub output_face: String,
    /// Whether the tick feeds the output face alone.
    pub step_up: bool,
}

/// The LV blocks of this package whose buffers are LV-tier stores: the
/// electric machines (the 3,200 EU `battery()` and its kin), the chainer's
/// transit store and the tesla coil. A neighbour's "cable tier" has no
/// Horizon surface (this port ships no cables), so — as with the tesla
/// receivers' tiers — the block itself names its tier (notes.md).
const TRANSFORMER_LV_BLOCKS: &[&str] = &[
    MACHINE_ID,
    EXTRACTOR_ID,
    BEACON_ID,
    ARRAY_MACHINE_ID,
    CHAINER_ID,
    TESLA_COIL_ID,
    "extended_industrialization:electric_composter",
    "extended_industrialization:electric_brewery",
    "extended_industrialization:electric_waste_collector",
    "extended_industrialization:electric_farmer",
    "extended_industrialization:large_electric_furnace",
    "extended_industrialization:large_electric_macerator",
];

/// The cable tier a neighbour block presents to a transformer's output:
/// the tesla receivers and hatches carry their own (`tesla_receiver_tier`),
/// this package's electric machines are LV, and anything else — including
/// another transformer, whose two sides disagree — presents no tier the
/// tick will feed.
#[must_use]
pub fn transformer_neighbour_tier(block_id: &str) -> Option<TeslaTier> {
    if let Some(tier) = tesla_receiver_tier(block_id) {
        return Some(tier);
    }
    if TRANSFORMER_LV_BLOCKS.contains(&block_id) {
        return Some(TeslaTier::Lv);
    }
    None
}

/// One electric tool use (`ElectricToolItem.ENERGY_COST` 2048 EU), in FE.
pub const TOOL_COST_FE: i64 = 20_480;
/// A 3x3 area mine (`ENERGY_COST * 3`), in FE.
pub const TOOL_AREA_COST_FE: i64 = 61_440;
/// A nano saber sweep (`ENERGY_COST * 4`), in FE.
pub const TOOL_SWEEP_COST_FE: i64 = 81_920;
/// One suit piece taking a hit (`ElectricArmorItem` damage cost 1024 EU), in FE.
pub const SUIT_DAMAGE_FE: i64 = 10_240;

/// The five electric tool kinds upstream registers (`EIItems.java:72-76`), with
/// the jar's per-type capacity (60*20*CableTier max-transfer EU, at 10 FE/EU),
/// attack damage (`Type.damage() - 1`), adjustable speed and 3x3 capability.
/// The quantum saber has no energy store upstream (capacity 0, no capability).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    Drill,
    Chainsaw,
    Saber,
    QuantumSaber,
    Ultimate,
}

/// One electric tool's jar numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToolSpec {
    pub id: &'static str,
    pub kind: ToolKind,
    pub capacity_fe: i64,
    pub attack_damage: f64,
    pub adjustable_speed: bool,
    pub can_do_3by3: bool,
}

/// The tool table (`ElectricToolItem.Type`, `EIItems.java:72-76`).
pub const TOOLS: [ToolSpec; 5] = [
    ToolSpec {
        id: "extended_industrialization:electric_mining_drill",
        kind: ToolKind::Drill,
        capacity_fe: 98_304_000,
        attack_damage: 7.0,
        adjustable_speed: true,
        can_do_3by3: true,
    },
    ToolSpec {
        id: "extended_industrialization:electric_chainsaw",
        kind: ToolKind::Chainsaw,
        capacity_fe: 98_304_000,
        attack_damage: 9.0,
        adjustable_speed: true,
        can_do_3by3: false,
    },
    ToolSpec {
        id: "extended_industrialization:nano_saber",
        kind: ToolKind::Saber,
        capacity_fe: 98_304_000,
        attack_damage: 14.0,
        adjustable_speed: false,
        can_do_3by3: false,
    },
    ToolSpec {
        id: "extended_industrialization:nano_quantum_saber",
        kind: ToolKind::QuantumSaber,
        capacity_fe: 0,
        attack_damage: 14.0,
        adjustable_speed: false,
        can_do_3by3: false,
    },
    ToolSpec {
        id: "extended_industrialization:ultimate_laser_drill",
        kind: ToolKind::Ultimate,
        capacity_fe: 786_432_000,
        attack_damage: 19.0,
        adjustable_speed: true,
        can_do_3by3: true,
    },
];

/// The tool spec for an item id, if it is one of the five electric tools.
#[must_use]
pub fn tool_of(item: &str) -> Option<ToolSpec> {
    TOOLS.iter().copied().find(|spec| spec.id == item)
}

/// How much of an `offer` a buffer of `capacity_fe` holding `held_fe` accepts
/// (upstream's per-call input is the whole capacity; the room decides).
#[must_use]
pub fn charge_accepted(capacity_fe: i64, held_fe: i64, offer: i64) -> i64 {
    capacity_fe.saturating_sub(held_fe).max(0).min(offer.max(0))
}

/// `ElectricToolItem.hasEnergy`: the quantum saber always; any other tool
/// holds at least one use's 2048 EU.
#[must_use]
pub fn tool_has_energy(kind: ToolKind, energy_fe: i64) -> bool {
    kind == ToolKind::QuantumSaber || energy_fe >= TOOL_COST_FE
}

/// What one mined block costs, and whether the 3x3 area runs: the area price
/// (3 uses) when the toggle is on, the tool can do it and the store pays it;
/// else the single price when it can pay that; else nothing (the caller then
/// leaves the tool inert). The quantum saber never pays (it has no store).
#[must_use]
pub fn tool_mine_charge(kind: ToolKind, energy_fe: i64, do_3by3: bool) -> (i64, bool) {
    if kind == ToolKind::QuantumSaber {
        return (0, false);
    }
    let can_area = TOOLS
        .iter()
        .find(|spec| spec.kind == kind)
        .is_some_and(|spec| spec.can_do_3by3);
    if do_3by3 && can_area && energy_fe >= TOOL_AREA_COST_FE {
        return (TOOL_AREA_COST_FE, true);
    }
    if energy_fe >= TOOL_COST_FE {
        return (TOOL_COST_FE, false);
    }
    (0, false)
}

/// `ElectricToolItem.getDestroySpeed`: flat tools dig at 0, a charged tool on
/// a correct block at its speed setting x10 (quartered in 3x3), on any other
/// block at 1.
#[must_use]
pub fn tool_break_speed(
    kind: ToolKind,
    energy_fe: i64,
    correct_for_drops: bool,
    speed_setting: u32,
    do_3by3: bool,
) -> f32 {
    if !tool_has_energy(kind, energy_fe) {
        return 0.0;
    }
    if !correct_for_drops {
        return 1.0;
    }
    let setting = speed_setting.clamp(1, 10);
    let speed = setting as f32 * 10.0;
    if do_3by3 { speed / 4.0 } else { speed }
}

/// A tool mode (`ElectricToolItem.Mode`): the enchantments the tool pretends
/// to carry while charged, silence meaning none (beheading is a loot effect,
/// not an enchantment).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolMode {
    SilkTouch,
    Fortune,
    FortuneLooting,
    Looting,
    Beheading,
}

/// The enchantments a mode grants at max level, as (id, level) pairs.
#[must_use]
pub fn tool_mode_enchantments(mode: ToolMode) -> &'static [(&'static str, u32)] {
    match mode {
        ToolMode::SilkTouch => &[("minecraft:silk_touch", 1)],
        ToolMode::Fortune => &[("minecraft:fortune", 3)],
        ToolMode::FortuneLooting => &[("minecraft:fortune", 3), ("minecraft:looting", 3)],
        ToolMode::Looting => &[("minecraft:looting", 3)],
        ToolMode::Beheading => &[],
    }
}

/// The mode a fresh tool carries (`Type.modes` first).
#[must_use]
pub fn tool_default_mode(kind: ToolKind) -> ToolMode {
    match kind {
        ToolKind::Drill | ToolKind::Ultimate => ToolMode::SilkTouch,
        ToolKind::Chainsaw => ToolMode::SilkTouch,
        ToolKind::Saber | ToolKind::QuantumSaber => ToolMode::Looting,
    }
}

/// The next mode in a type's cycle (sneak + use upstream).
#[must_use]
pub fn tool_mode_next(kind: ToolKind, mode: ToolMode) -> ToolMode {
    match kind {
        ToolKind::Drill => match mode {
            ToolMode::SilkTouch => ToolMode::Fortune,
            _ => ToolMode::SilkTouch,
        },
        ToolKind::Chainsaw | ToolKind::Ultimate => match mode {
            ToolMode::SilkTouch => ToolMode::FortuneLooting,
            _ => ToolMode::SilkTouch,
        },
        ToolKind::Saber | ToolKind::QuantumSaber => match mode {
            ToolMode::Looting => ToolMode::Beheading,
            _ => ToolMode::Looting,
        },
    }
}

/// A nano suit piece's ability (`NanoSuitAbility`): what wearing it charged
/// and activated does, beyond its protection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuitAbility {
    None,
    NightVision,
    Speed,
    Step,
    GraviFlight,
    QuantumFlight,
}

/// One nano suit piece's jar numbers: capacity (60*20*MV-max EU by default,
/// the gravichestplate's MI override, 0 quantum), defence/toughness/knockback
/// (EIArmorMaterials: 6/3/0.1, quantum's empty defence map 0/0/0.1), slot word
/// and ability.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SuitSpec {
    pub id: &'static str,
    pub slot: &'static str,
    pub capacity_fe: i64,
    pub defense: f64,
    pub toughness: f64,
    pub knockback_resistance: f64,
    pub ability: SuitAbility,
    pub quantum: bool,
}

/// The suit table (`EIItems.java:77-85`).
pub const SUIT: [SuitSpec; 9] = [
    SuitSpec {
        id: "extended_industrialization:nano_helmet",
        slot: "head",
        capacity_fe: 12_288_000,
        defense: 6.0,
        toughness: 3.0,
        knockback_resistance: 0.1,
        ability: SuitAbility::NightVision,
        quantum: false,
    },
    SuitSpec {
        id: "extended_industrialization:nano_chestplate",
        slot: "chest",
        capacity_fe: 12_288_000,
        defense: 6.0,
        toughness: 3.0,
        knockback_resistance: 0.1,
        ability: SuitAbility::None,
        quantum: false,
    },
    SuitSpec {
        id: "extended_industrialization:nano_gravichestplate",
        slot: "chest",
        capacity_fe: 167_772_160,
        defense: 6.0,
        toughness: 3.0,
        knockback_resistance: 0.1,
        ability: SuitAbility::GraviFlight,
        quantum: false,
    },
    SuitSpec {
        id: "extended_industrialization:nano_leggings",
        slot: "legs",
        capacity_fe: 12_288_000,
        defense: 6.0,
        toughness: 3.0,
        knockback_resistance: 0.1,
        ability: SuitAbility::Speed,
        quantum: false,
    },
    SuitSpec {
        id: "extended_industrialization:nano_boots",
        slot: "feet",
        capacity_fe: 12_288_000,
        defense: 6.0,
        toughness: 3.0,
        knockback_resistance: 0.1,
        ability: SuitAbility::Step,
        quantum: false,
    },
    SuitSpec {
        id: "extended_industrialization:nano_quantum_helmet",
        slot: "head",
        capacity_fe: 0,
        defense: 0.0,
        toughness: 0.0,
        knockback_resistance: 0.1,
        ability: SuitAbility::NightVision,
        quantum: true,
    },
    SuitSpec {
        id: "extended_industrialization:nano_quantum_chestplate",
        slot: "chest",
        capacity_fe: 0,
        defense: 0.0,
        toughness: 0.0,
        knockback_resistance: 0.1,
        ability: SuitAbility::QuantumFlight,
        quantum: true,
    },
    SuitSpec {
        id: "extended_industrialization:nano_quantum_leggings",
        slot: "legs",
        capacity_fe: 0,
        defense: 0.0,
        toughness: 0.0,
        knockback_resistance: 0.1,
        ability: SuitAbility::Speed,
        quantum: true,
    },
    SuitSpec {
        id: "extended_industrialization:nano_quantum_boots",
        slot: "feet",
        capacity_fe: 0,
        defense: 0.0,
        toughness: 0.0,
        knockback_resistance: 0.1,
        ability: SuitAbility::Step,
        quantum: true,
    },
];

/// The suit spec for an item id, if it is one of the nine nano pieces.
#[must_use]
pub fn suit_of(item: &str) -> Option<SuitSpec> {
    SUIT.iter().copied().find(|spec| spec.id == item)
}

/// `ElectricArmorItem.hasEnergy`: quantum pieces always; any other piece
/// holds at least the 1024 EU damage cost. Below it the piece grants nothing
/// (its modifiers are cleared upstream).
#[must_use]
pub fn suit_has_energy(spec: &SuitSpec, energy_fe: i64) -> bool {
    spec.quantum || energy_fe >= SUIT_DAMAGE_FE
}

/// One tick of an activated, charged piece's ability (`ability/*`): night
/// vision 4 EU, speed and step 2 EU, the gravichestplate 1024 EU while
/// actually flying, the quantum flight and the plain chestplate nothing.
#[must_use]
pub fn suit_tick_cost_fe(spec: &SuitSpec, flying: bool) -> i64 {
    match spec.ability {
        SuitAbility::NightVision => 40,
        SuitAbility::Speed | SuitAbility::Step => 20,
        SuitAbility::GraviFlight => {
            if flying {
                SUIT_DAMAGE_FE
            } else {
                0
            }
        }
        SuitAbility::None | SuitAbility::QuantumFlight => 0,
    }
}

/// The block an axe strips a log or stem into (vanilla's strip set), if this
/// is one.
#[must_use]
pub fn stripped_id(block: &str) -> Option<&'static str> {
    const STRIPPED: &[(&str, &str)] = &[
        ("minecraft:oak_log", "minecraft:stripped_oak_log"),
        ("minecraft:oak_wood", "minecraft:stripped_oak_wood"),
        ("minecraft:spruce_log", "minecraft:stripped_spruce_log"),
        ("minecraft:spruce_wood", "minecraft:stripped_spruce_wood"),
        ("minecraft:birch_log", "minecraft:stripped_birch_log"),
        ("minecraft:birch_wood", "minecraft:stripped_birch_wood"),
        ("minecraft:jungle_log", "minecraft:stripped_jungle_log"),
        ("minecraft:jungle_wood", "minecraft:stripped_jungle_wood"),
        ("minecraft:acacia_log", "minecraft:stripped_acacia_log"),
        ("minecraft:acacia_wood", "minecraft:stripped_acacia_wood"),
        ("minecraft:dark_oak_log", "minecraft:stripped_dark_oak_log"),
        (
            "minecraft:dark_oak_wood",
            "minecraft:stripped_dark_oak_wood",
        ),
        ("minecraft:mangrove_log", "minecraft:stripped_mangrove_log"),
        (
            "minecraft:mangrove_wood",
            "minecraft:stripped_mangrove_wood",
        ),
        ("minecraft:cherry_log", "minecraft:stripped_cherry_log"),
        ("minecraft:cherry_wood", "minecraft:stripped_cherry_wood"),
        ("minecraft:pale_oak_log", "minecraft:stripped_pale_oak_log"),
        (
            "minecraft:pale_oak_wood",
            "minecraft:stripped_pale_oak_wood",
        ),
        ("minecraft:crimson_stem", "minecraft:stripped_crimson_stem"),
        (
            "minecraft:crimson_hyphae",
            "minecraft:stripped_crimson_hyphae",
        ),
        ("minecraft:warped_stem", "minecraft:stripped_warped_stem"),
        (
            "minecraft:warped_hyphae",
            "minecraft:stripped_warped_hyphae",
        ),
        ("minecraft:bamboo_block", "minecraft:stripped_bamboo_block"),
    ];
    STRIPPED
        .iter()
        .find(|(from, _)| *from == block)
        .map(|(_, to)| *to)
}

/// The steam chainsaw's item id (`SteamChainsawItem`, `EIItems.java:71`).
pub const STEAM_CHAINSAW_ID: &str = "extended_industrialization:steam_chainsaw";
/// The robot auto feeder's item id (`RobotAutoFeederItem`, `EIItems.java:89`).
pub const ROBOT_FEEDER_ID: &str = "extended_industrialization:robot_auto_feeder";
/// The canned food the feeder extracts (`EIItems.java:88`).
pub const CANNED_FOOD_ID: &str = "extended_industrialization:canned_food";
/// The tin can an eaten canned food converts to (`EIItems.java:88`).
pub const TIN_CAN_ID: &str = "extended_industrialization:tin_can";
/// A full water charge (`SteamChainsawItem.FULL_WATER`).
pub const STEAM_FULL_WATER: i32 = 18_000;
/// Water and burn ticks spent per inventory tick while burning.
pub const STEAM_DRAIN_PER_TICK: i32 = 5;
/// The chainsaw's attack damage while usable (+7 over the bare hand).
pub const STEAM_ATTACK_DAMAGE: f64 = 7.0;
/// The feeder buffer: the LV cable max transfer (256 EU) times the eat cost.
pub const FEEDER_CAPACITY_FE: i64 = 655_360;
/// One feed's energy cost (256 EU), in FE.
pub const FEEDER_EAT_COST_FE: i64 = 2_560;
/// The food level at or below which the feeder feeds its player.
pub const FEEDER_TRIGGER_LEVEL: i32 = 18;
/// Canned food's nutrition (`EIItems.java:88`).
pub const CANNED_NUTRITION: i32 = 2;
/// Canned food's saturation modifier (`EIItems.java:88`).
pub const CANNED_SATURATION_MODIFIER: f32 = 0.3;

/// The steam chainsaw's stack state (`SteamChainsawItem`): the water charge,
/// the burning fuel's remaining/max ticks, the fuel item stored inside it and
/// the silk-touch toggle (on by component default).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamChainsaw {
    pub water: i32,
    pub burn_ticks: i32,
    pub max_burn_ticks: i32,
    pub fuel: Option<String>,
    pub fuel_count: u32,
    pub silk_touch: bool,
}

impl SteamChainsaw {
    #[must_use]
    pub fn new() -> Self {
        Self {
            water: 0,
            burn_ticks: 0,
            max_burn_ticks: 0,
            fuel: None,
            fuel_count: 0,
            silk_touch: true,
        }
    }

    /// The stored fuel's burn time in ticks (0 with no fuel stored, as
    /// upstream's simulated consume).
    #[must_use]
    pub fn fuel_burn_time(&self, burn_time: &dyn Fn(&str) -> i32) -> i32 {
        if self.fuel_count == 0 {
            return 0;
        }
        self.fuel.as_deref().map_or(0, |id| burn_time(id).max(0))
    }

    /// `SteamChainsawItem.canUse`: water aboard and either already burning or
    /// a stored fuel that would light.
    #[must_use]
    pub fn can_use(&self, burn_time: &dyn Fn(&str) -> i32) -> bool {
        self.water > 0 && (self.burn_ticks > 0 || self.fuel_burn_time(burn_time) > 0)
    }

    /// `fillWater`: top the water charge to full; false when already full.
    pub fn fill_water(&mut self) -> bool {
        if self.water == STEAM_FULL_WATER {
            return false;
        }
        self.water = STEAM_FULL_WATER;
        true
    }

    /// `useFuel`: with water aboard and the fire out, consume one stored fuel
    /// item and light its full burn time; true when a fuel was consumed.
    pub fn use_fuel(&mut self, burn_time: &dyn Fn(&str) -> i32) -> bool {
        if self.water <= 0 || self.burn_ticks > 0 {
            return false;
        }
        let burn = self.fuel_burn_time(burn_time);
        if burn <= 0 || self.fuel_count == 0 {
            return false;
        }
        self.fuel_count -= 1;
        if self.fuel_count == 0 {
            self.fuel = None;
        }
        self.burn_ticks = burn;
        self.max_burn_ticks = burn;
        true
    }

    /// One `inventoryTick` while carried: a burning saw spends 5 burn ticks
    /// and 5 water; at zero the fire's record is dropped.
    pub fn tick(&mut self) {
        if self.burn_ticks > 0 {
            self.burn_ticks = (self.burn_ticks - STEAM_DRAIN_PER_TICK).max(0);
            self.water = (self.water - STEAM_DRAIN_PER_TICK).max(0);
        }
        if self.burn_ticks == 0 {
            self.max_burn_ticks = 0;
        }
    }

    /// Insert fuel items (upstream's `StorageBehaviour`: only burnable items,
    /// one resource at a time, capacity the fuel item's max stack). Returns
    /// how many went in.
    pub fn insert_fuel(
        &mut self,
        item: &str,
        count: u32,
        max_stack: u32,
        burn_time: &dyn Fn(&str) -> i32,
    ) -> u32 {
        if burn_time(item) <= 0 {
            return 0;
        }
        if self.fuel_count > 0 && self.fuel.as_deref() != Some(item) {
            return 0;
        }
        let room = max_stack.saturating_sub(self.fuel_count);
        let inserted = count.min(room);
        if inserted > 0 {
            self.fuel = Some(item.to_owned());
            self.fuel_count += inserted;
        }
        inserted
    }

    /// The tooltip's whole-percent water level.
    #[must_use]
    pub fn water_percent(&self) -> i32 {
        (i64::from(self.water) * 100 / i64::from(STEAM_FULL_WATER)) as i32
    }
}

impl Default for SteamChainsaw {
    fn default() -> Self {
        Self::new()
    }
}

/// `SteamChainsawItem.getDestroySpeed`: unusable 0, usable-and-correct the
/// diamond tier's 8, usable-otherwise 1.
#[must_use]
pub fn steam_break_speed(can_use: bool, correct_for_drops: bool) -> f32 {
    if !can_use {
        0.0
    } else if correct_for_drops {
        8.0
    } else {
        1.0
    }
}

/// `RobotAutoFeederItem.inventoryTick`'s gate: hungry enough (level at most
/// 18) and at least one feed's energy stored.
#[must_use]
pub fn feeder_should_feed(food_level: i32, energy_fe: i64) -> bool {
    food_level <= FEEDER_TRIGGER_LEVEL && energy_fe >= FEEDER_EAT_COST_FE
}

/// The food level after one canned food (nutrition 2, clamped to 20).
#[must_use]
pub fn feeder_level_after(food_level: i32) -> i32 {
    (food_level + CANNED_NUTRITION).clamp(0, 20)
}

/// The block a shovel flattens soil into (vanilla's flatten set), if this is
/// one.
#[must_use]
pub fn flattened_id(block: &str) -> Option<&'static str> {
    match block {
        "minecraft:grass_block"
        | "minecraft:podzol"
        | "minecraft:coarse_dirt"
        | "minecraft:mycelium"
        | "minecraft:rooted_dirt" => Some("minecraft:dirt_path"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bench the machine works on: two input slots, two output slots, and the machine's two
    /// tanks. It is the glue's view without the game.
    #[derive(Debug, Default)]
    struct Bench {
        inputs: Vec<(ItemSpec, u32)>,
        outputs: Vec<(ItemSpec, u32)>,
        tanks: Vec<(Option<String>, i32)>,
    }

    impl Bench {
        /// A machine with nothing in it.
        fn new() -> Self {
            Self {
                // Three tanks: the steam tiers keep their output behind the steam slot.
                tanks: vec![(None, 0), (None, 0), (None, 0)],
                ..Self::default()
            }
        }

        /// A bench with `item` x`count` in the input slots.
        fn with_input(mut self, item: ItemSpec, count: u32) -> Self {
            self.inputs.push((item, count));
            self
        }

        /// A bench with `mb` of `fluid` in tank `tank`.
        fn with_fluid(mut self, tank: usize, fluid: &str, mb: i32) -> Self {
            if self.tanks.len() <= tank {
                self.tanks.resize_with(tank + 1, Default::default);
            }
            self.tanks[tank] = (Some(fluid.to_owned()), mb);
            self
        }

        /// A bench whose output slots already hold `item` x`count` and no room left.
        fn with_output_full(mut self, item: ItemSpec, count: u32) -> Self {
            self.outputs.push((item, count));
            self.outputs.push((item, count));
            self
        }

        /// How many of `item` the output slots hold, for the assertions.
        fn output_count(&self, item: ItemSpec) -> u32 {
            self.outputs
                .iter()
                .filter(|(held, _)| *held == item)
                .map(|(_, count)| *count)
                .sum()
        }
    }

    impl Ports for Bench {
        fn count(&self, item: &ItemSpec) -> u32 {
            self.inputs
                .iter()
                .filter(|(held, _)| held == item)
                .map(|(_, count)| *count)
                .sum()
        }

        fn take(&mut self, item: &ItemSpec, amount: u32) -> u32 {
            let mut left = amount;
            let mut taken = 0;
            self.inputs.retain_mut(|(held, count)| {
                if left == 0 || held != item {
                    return true;
                }
                let moved = (*count).min(left);
                *count -= moved;
                left -= moved;
                taken += moved;
                *count > 0
            });
            taken
        }

        fn room(&self, item: &ItemSpec, amount: u32) -> u32 {
            let mut room = 0;
            for (held, count) in &self.outputs {
                room += if held == item {
                    STACK_SIZE.saturating_sub(*count)
                } else {
                    0
                };
            }
            room += STACK_SIZE.saturating_sub(0) * (OUTPUT_SLOTS - self.outputs.len()) as u32;
            room.min(amount)
        }

        fn put(&mut self, item: &ItemSpec, amount: u32) -> u32 {
            let mut left = amount;
            for (held, count) in &mut self.outputs {
                if left == 0 {
                    break;
                }
                if held != item {
                    continue;
                }
                let fits = STACK_SIZE.saturating_sub(*count).min(left);
                *count += fits;
                left -= fits;
            }
            while left > 0 && self.outputs.len() < OUTPUT_SLOTS {
                let fits = STACK_SIZE.min(left);
                self.outputs.push((*item, fits));
                left -= fits;
            }
            left
        }

        fn fluid(&self, tank: usize, fluid: &str) -> i32 {
            match self.tanks.get(tank) {
                Some((Some(held), amount)) if held == fluid => *amount,
                _ => 0,
            }
        }

        fn take_fluid(&mut self, tank: usize, fluid: &str, amount: i32) -> i32 {
            let Some((held, current)) = self.tanks.get_mut(tank) else {
                return 0;
            };
            if held.as_deref() != Some(fluid) {
                return 0;
            }
            let taken = (*current).min(amount);
            *current -= taken;
            if *current == 0 {
                *held = None;
            }
            taken
        }

        fn fluid_room(&self, tank: usize, fluid: &str, amount: i32) -> i32 {
            match self.tanks.get(tank) {
                Some((Some(held), _)) if held != fluid => 0,
                Some((_, current)) => (TANK_CAPACITY_MB - *current).min(amount),
                None => 0,
            }
        }

        fn put_fluid(&mut self, tank: usize, fluid: &str, amount: i32) -> i32 {
            let Some((held, current)) = self.tanks.get_mut(tank) else {
                return amount;
            };
            if let Some(other) = held
                && other != fluid
            {
                return amount;
            }
            let fits = (TANK_CAPACITY_MB - *current).min(amount);
            if fits > 0 {
                *current += fits;
                *held = Some(fluid.to_owned());
            }
            amount - fits
        }
    }

    /// How many ticks the machine takes to finish one run, the crafting tick included.
    fn ticks_to_finish(machine: &mut Canning, bench: &mut Bench) -> usize {
        for ticks in 1..=1_000 {
            if machine.tick(bench).crafted.is_some() {
                return ticks;
            }
        }
        panic!("no run finished in 1000 ticks");
    }

    /// A machine with a full buffer: 32,000 FE is 3,200 EU.
    fn charged() -> Canning {
        Canning {
            energy: CAPACITY_FE,
            ..Canning::default()
        }
    }

    /// Runs the machine until nothing is active and no recipe starts, at most `ticks` ticks;
    /// answers whether a run finished and which.
    fn run_to_completion(
        machine: &mut Canning,
        bench: &mut Bench,
        ticks: usize,
    ) -> Option<&'static str> {
        let mut crafted = None;
        for _ in 0..ticks {
            let tick = machine.tick(bench);
            if let Some(id) = tick.crafted {
                crafted = Some(id);
            }
        }
        crafted
    }

    #[test]
    fn the_table_holds_the_jars_two_water_recipes() {
        assert_eq!(
            RECIPES.len(),
            70,
            "four manager recipes plus 66 generated rows (slices 23, 25, 26, 27 and 28)"
        );
        let fill =
            recipe("extended_industrialization:canning_machine/filling/minecraft/water_bottle")
                .expect("the filling recipe");
        assert_eq!((fill.eu, fill.duration), (2, 100));
        assert_eq!(fill.item_inputs.len(), 1);
        assert_eq!(
            fill.item_inputs[0],
            ItemInput {
                item: ItemSpec::plain(GLASS_BOTTLE),
                amount: 1
            }
        );
        assert_eq!(
            fill.fluid_inputs[0],
            FluidInput {
                fluid: WATER,
                amount: 350
            }
        );
        assert_eq!(
            fill.item_outputs[0],
            ItemOutput {
                item: ItemSpec::potion(WATER_POTION),
                amount: 1
            }
        );
        assert!(fill.fluid_outputs.is_empty());

        let empty =
            recipe("extended_industrialization:canning_machine/emptying/minecraft/water_bottle")
                .expect("the emptying recipe");
        assert_eq!((empty.eu, empty.duration), (2, 100));
        assert_eq!(
            empty.item_inputs[0],
            ItemInput {
                item: ItemSpec::potion(WATER_POTION),
                amount: 1
            }
        );
        assert!(empty.fluid_inputs.is_empty());
        assert_eq!(
            empty.item_outputs[0],
            ItemOutput {
                item: ItemSpec::plain(GLASS_BOTTLE),
                amount: 1
            }
        );
        assert_eq!(
            empty.fluid_outputs[0],
            FluidOutput {
                fluid: WATER,
                amount: 350
            }
        );
    }

    #[test]
    fn the_table_holds_the_jars_two_honey_recipes() {
        let fill =
            recipe("extended_industrialization:canning_machine/filling/minecraft/honey_bottle")
                .expect("the honey filling recipe");
        assert_eq!((fill.eu, fill.duration), (2, 100));
        assert_eq!(
            fill.item_inputs[0],
            ItemInput {
                item: ItemSpec::plain(GLASS_BOTTLE),
                amount: 1
            }
        );
        assert_eq!(
            fill.fluid_inputs[0],
            FluidInput {
                fluid: HONEY,
                amount: 250
            }
        );
        assert_eq!(
            fill.item_outputs[0],
            ItemOutput {
                item: ItemSpec::plain(HONEY_BOTTLE),
                amount: 1
            }
        );
        assert!(fill.fluid_outputs.is_empty());

        let empty =
            recipe("extended_industrialization:canning_machine/emptying/minecraft/honey_bottle")
                .expect("the honey emptying recipe");
        assert_eq!((empty.eu, empty.duration), (2, 100));
        assert_eq!(
            empty.item_inputs[0],
            ItemInput {
                item: ItemSpec::plain(HONEY_BOTTLE),
                amount: 1
            }
        );
        assert!(empty.fluid_inputs.is_empty());
        assert_eq!(
            empty.item_outputs[0],
            ItemOutput {
                item: ItemSpec::plain(GLASS_BOTTLE),
                amount: 1
            }
        );
        assert_eq!(
            empty.fluid_outputs[0],
            FluidOutput {
                fluid: HONEY,
                amount: 250
            }
        );
    }

    #[test]
    fn the_table_holds_the_generated_canned_food_rows() {
        let apple = recipe(
            "extended_industrialization:canning_machine/generated/canned_food/minecraft/apple",
        )
        .expect("the generated canned apple row");
        assert_eq!((apple.eu, apple.duration), (2, 100));
        assert_eq!(
            apple.item_inputs,
            &[
                ItemInput {
                    item: ItemSpec::plain("extended_industrialization:tin_can"),
                    amount: 2
                },
                ItemInput {
                    item: ItemSpec::plain("minecraft:apple"),
                    amount: 1
                },
            ]
        );
        assert!(apple.fluid_inputs.is_empty());
        assert_eq!(
            apple.item_outputs,
            &[ItemOutput {
                item: ItemSpec::plain("extended_industrialization:canned_food"),
                amount: 2
            }]
        );
        assert!(apple.fluid_outputs.is_empty());

        let stew = recipe(
            "extended_industrialization:canning_machine/generated/canned_food/minecraft/rabbit_stew",
        )
        .expect("the generated canned rabbit stew row");
        assert_eq!(
            stew.item_outputs,
            &[
                ItemOutput {
                    item: ItemSpec::plain("extended_industrialization:canned_food"),
                    amount: 5
                },
                ItemOutput {
                    item: ItemSpec::plain("minecraft:bowl"),
                    amount: 1
                },
            ],
            "the stew's bowl comes back as its usingConvertsTo remainder"
        );

        let mulch = recipe(
            "extended_industrialization:canning_machine/generated/canned_food/extended_industrialization/mulch",
        )
        .expect("the generated canned mulch row");
        assert_eq!(mulch.item_outputs[0].amount, 1);

        assert!(
            recipe(
                "extended_industrialization:canning_machine/generated/canned_food/extended_industrialization/canned_food"
            )
            .is_none(),
            "canned food itself is blacklisted upstream"
        );
        assert!(
            recipe(
                "extended_industrialization:canning_machine/generated/canned_food/minecraft/ominous_bottle"
            )
            .is_none(),
            "the ominous bottle is blacklisted upstream"
        );
        let crystallized = recipe(
            "extended_industrialization:canning_machine/generated/canned_food/extended_industrialization/crystallized_honey",
        )
        .expect("the generated canned crystallized honey row");
        assert_eq!((crystallized.eu, crystallized.duration), (2, 100));
        assert_eq!(
            crystallized.item_inputs,
            &[
                ItemInput {
                    item: ItemSpec::plain("extended_industrialization:tin_can"),
                    amount: 2
                },
                ItemInput {
                    item: ItemSpec::plain("extended_industrialization:crystallized_honey"),
                    amount: 1
                },
            ],
            "EIItems.java:102 nutrition 3 takes ceil(3/2) = 2 tin cans"
        );
        assert!(crystallized.fluid_inputs.is_empty());
        assert_eq!(
            crystallized.item_outputs,
            &[ItemOutput {
                item: ItemSpec::plain("extended_industrialization:canned_food"),
                amount: 2
            }],
            "no remainder: upstream's food builder has no usingConvertsTo"
        );
        assert!(crystallized.fluid_outputs.is_empty());
    }

    #[test]
    fn a_crystallized_honey_run_takes_two_tin_cans_and_the_honey() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("extended_industrialization:tin_can"), 2)
            .with_input(
                ItemSpec::plain("extended_industrialization:crystallized_honey"),
                1,
            );
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/canned_food/extended_industrialization/crystallized_honey"
            )
        );
        assert_eq!(
            bench.output_count(ItemSpec::plain("extended_industrialization:canned_food")),
            2
        );
        assert_eq!(
            bench.count(&ItemSpec::plain("extended_industrialization:tin_can")),
            0
        );
        assert_eq!(
            bench.count(&ItemSpec::plain(
                "extended_industrialization:crystallized_honey"
            )),
            0
        );
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        // Wrong container: glass bottles instead of tin cans run nothing.
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 2)
            .with_input(
                ItemSpec::plain("extended_industrialization:crystallized_honey"),
                1,
            );
        assert_eq!(run_to_completion(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 2);
        assert_eq!(
            bench.count(&ItemSpec::plain(
                "extended_industrialization:crystallized_honey"
            )),
            1
        );
        assert_eq!(machine.energy, CAPACITY_FE, "nothing spent");
    }

    #[test]
    fn a_canned_food_run_takes_the_tin_cans_and_the_food() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("extended_industrialization:tin_can"), 2)
            .with_input(ItemSpec::plain("minecraft:apple"), 1);
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/canned_food/minecraft/apple"
            )
        );
        assert_eq!(
            bench.output_count(ItemSpec::plain("extended_industrialization:canned_food")),
            2
        );
        assert_eq!(
            bench.count(&ItemSpec::plain("extended_industrialization:tin_can")),
            0
        );
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:apple")), 0);
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        // Wrong container: glass bottles instead of tin cans run nothing.
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 2)
            .with_input(ItemSpec::plain("minecraft:apple"), 1);
        assert_eq!(run_to_completion(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 2);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:apple")), 1);
        assert_eq!(machine.energy, CAPACITY_FE, "nothing spent");
    }

    #[test]
    fn the_table_holds_the_generated_vanilla_bucket_rows() {
        let fill = recipe(
            "extended_industrialization:canning_machine/generated/filling/minecraft/water_bucket",
        )
        .expect("the generated water bucket filling row");
        assert_eq!((fill.eu, fill.duration), (2, 100));
        assert_eq!(
            fill.fluid_inputs,
            &[FluidInput {
                fluid: WATER,
                amount: 1_000
            }]
        );
        assert_eq!(
            fill.item_inputs,
            &[ItemInput {
                item: ItemSpec::plain("minecraft:bucket"),
                amount: 1
            }]
        );
        assert_eq!(
            fill.item_outputs,
            &[ItemOutput {
                item: ItemSpec::plain("minecraft:water_bucket"),
                amount: 1
            }]
        );

        let lava = recipe(
            "extended_industrialization:canning_machine/generated/emptying/minecraft/lava_bucket",
        )
        .expect("the generated lava bucket emptying row");
        assert_eq!(
            lava.fluid_outputs,
            &[FluidOutput {
                fluid: "minecraft:lava",
                amount: 1_000
            }]
        );
        assert_eq!(
            lava.item_outputs,
            &[ItemOutput {
                item: ItemSpec::plain("minecraft:bucket"),
                amount: 1
            }]
        );
        let honey_fill = recipe(
            "extended_industrialization:canning_machine/generated/filling/extended_industrialization/honey_bucket",
        )
        .expect("the generated EI honey bucket filling row");
        assert_eq!((honey_fill.eu, honey_fill.duration), (2, 100));
        assert_eq!(
            honey_fill.fluid_inputs,
            &[FluidInput {
                fluid: HONEY,
                amount: 1_000
            }]
        );
        assert_eq!(
            honey_fill.item_inputs,
            &[ItemInput {
                item: ItemSpec::plain("minecraft:bucket"),
                amount: 1
            }]
        );
        assert_eq!(
            honey_fill.item_outputs,
            &[ItemOutput {
                item: ItemSpec::plain("extended_industrialization:honey_bucket"),
                amount: 1
            }]
        );
        let distilled_fill = recipe(
            "extended_industrialization:canning_machine/generated/filling/extended_industrialization/distilled_water_bucket",
        )
        .expect("the generated EI distilled water bucket filling row");
        assert_eq!((distilled_fill.eu, distilled_fill.duration), (2, 100));
        assert_eq!(
            distilled_fill.fluid_inputs,
            &[FluidInput {
                fluid: "extended_industrialization:distilled_water",
                amount: 1_000
            }]
        );
        assert_eq!(
            distilled_fill.item_inputs,
            &[ItemInput {
                item: ItemSpec::plain("minecraft:bucket"),
                amount: 1
            }]
        );
        assert_eq!(
            distilled_fill.item_outputs,
            &[ItemOutput {
                item: ItemSpec::plain("extended_industrialization:distilled_water_bucket"),
                amount: 1
            }]
        );
        for (path, fluid, bucket) in [
            (
                "manure",
                "extended_industrialization:manure",
                "extended_industrialization:manure_bucket",
            ),
            (
                "composted_manure",
                "extended_industrialization:composted_manure",
                "extended_industrialization:composted_manure_bucket",
            ),
            (
                "phosphoric_acid",
                "extended_industrialization:phosphoric_acid",
                "extended_industrialization:phosphoric_acid_bucket",
            ),
            (
                "potassium_chloride",
                "extended_industrialization:potassium_chloride",
                "extended_industrialization:potassium_chloride_bucket",
            ),
            (
                "potassium_hydroxide",
                "extended_industrialization:potassium_hydroxide",
                "extended_industrialization:potassium_hydroxide_bucket",
            ),
            (
                "npk_fertilizer",
                "extended_industrialization:npk_fertilizer",
                "extended_industrialization:npk_fertilizer_bucket",
            ),
        ] {
            let fill = recipe(&format!(
                "extended_industrialization:canning_machine/generated/filling/extended_industrialization/{path}_bucket"
            ))
            .expect("the generated EI bucket filling row");
            assert_eq!((fill.eu, fill.duration), (2, 100), "{path} filling");
            assert_eq!(
                fill.fluid_inputs,
                &[FluidInput {
                    fluid,
                    amount: 1_000
                }],
                "{path} filling takes 1000 mB"
            );
            assert_eq!(
                fill.item_outputs,
                &[ItemOutput {
                    item: ItemSpec::plain(bucket),
                    amount: 1
                }],
                "{path} filling gives its bucket"
            );
            let empty = recipe(&format!(
                "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/{path}_bucket"
            ))
            .expect("the generated EI bucket emptying row");
            assert_eq!(
                empty.fluid_outputs,
                &[FluidOutput {
                    fluid,
                    amount: 1_000
                }],
                "{path} emptying gives 1000 mB"
            );
            assert_eq!(
                empty.item_inputs,
                &[ItemInput {
                    item: ItemSpec::plain(bucket),
                    amount: 1
                }],
                "{path} emptying takes its bucket"
            );
        }
    }

    #[test]
    fn a_manure_bucket_run_takes_1000_mb_and_the_bucket() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:bucket"), 1)
            .with_fluid(INPUT_TANK, MANURE, 999);
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(crafted, None, "999 mB of manure cannot fill a bucket");
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:bucket")), 1);
        assert_eq!(bench.fluid(INPUT_TANK, MANURE), 999, "nothing spent");
        assert_eq!(machine.energy, CAPACITY_FE, "no run started, no FE spent");

        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:bucket"), 1)
            .with_fluid(INPUT_TANK, MANURE, 1_000);
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/filling/extended_industrialization/manure_bucket"
            )
        );
        assert_eq!(
            bench.output_count(ItemSpec::plain("extended_industrialization:manure_bucket")),
            1
        );
        assert_eq!(bench.fluid(INPUT_TANK, MANURE), 0, "1000 mB spent");
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        let mut machine = charged();
        let mut bench = Bench::new().with_input(
            ItemSpec::plain("extended_industrialization:manure_bucket"),
            1,
        );
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/manure_bucket"
            )
        );
        assert_eq!(bench.output_count(ItemSpec::plain("minecraft:bucket")), 1);
        assert_eq!(bench.fluid(OUTPUT_TANK, MANURE), 1_000);
    }

    #[test]
    fn a_honey_bucket_run_takes_1000_mb_and_the_bucket() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:bucket"), 1)
            .with_fluid(INPUT_TANK, HONEY, 1_000);
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/filling/extended_industrialization/honey_bucket"
            )
        );
        assert_eq!(
            bench.output_count(ItemSpec::plain("extended_industrialization:honey_bucket")),
            1
        );
        assert_eq!(bench.fluid(INPUT_TANK, HONEY), 0, "1000 mB spent");
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        let mut machine = charged();
        let mut bench = Bench::new().with_input(
            ItemSpec::plain("extended_industrialization:honey_bucket"),
            1,
        );
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/honey_bucket"
            )
        );
        assert_eq!(bench.output_count(ItemSpec::plain("minecraft:bucket")), 1);
        assert_eq!(bench.fluid(OUTPUT_TANK, HONEY), 1_000);
    }

    #[test]
    fn a_distilled_water_bucket_run_takes_1000_mb_and_the_bucket() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:bucket"), 1)
            .with_fluid(
                INPUT_TANK,
                "extended_industrialization:distilled_water",
                1_000,
            );
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/filling/extended_industrialization/distilled_water_bucket"
            )
        );
        assert_eq!(
            bench.output_count(ItemSpec::plain(
                "extended_industrialization:distilled_water_bucket"
            )),
            1
        );
        assert_eq!(
            bench.fluid(INPUT_TANK, "extended_industrialization:distilled_water"),
            0,
            "1000 mB spent"
        );
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        let mut machine = charged();
        let mut bench = Bench::new().with_input(
            ItemSpec::plain("extended_industrialization:distilled_water_bucket"),
            1,
        );
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/emptying/extended_industrialization/distilled_water_bucket"
            )
        );
        assert_eq!(bench.output_count(ItemSpec::plain("minecraft:bucket")), 1);
        assert_eq!(
            bench.fluid(OUTPUT_TANK, "extended_industrialization:distilled_water"),
            1_000
        );
    }

    #[test]
    fn a_bucket_filling_run_takes_1000_mb_and_the_bucket() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:bucket"), 1)
            .with_fluid(INPUT_TANK, WATER, 1_000);
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/filling/minecraft/water_bucket"
            )
        );
        assert_eq!(
            bench.output_count(ItemSpec::plain("minecraft:water_bucket")),
            1
        );
        assert_eq!(bench.fluid(INPUT_TANK, WATER), 0, "1000 mB spent");
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        let mut machine = charged();
        let mut bench = Bench::new().with_input(ItemSpec::plain("minecraft:water_bucket"), 1);
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some(
                "extended_industrialization:canning_machine/generated/emptying/minecraft/water_bucket"
            )
        );
        assert_eq!(bench.output_count(ItemSpec::plain("minecraft:bucket")), 1);
        assert_eq!(bench.fluid(OUTPUT_TANK, WATER), 1_000);
    }

    #[test]
    fn honey_filling_takes_the_bottle_and_250_mb_and_gives_a_honey_bottle() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, HONEY, 1_000);
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some("extended_industrialization:canning_machine/filling/minecraft/honey_bottle")
        );
        assert_eq!(bench.output_count(ItemSpec::plain(HONEY_BOTTLE)), 1);
        assert_eq!(
            bench.count(&ItemSpec::plain(GLASS_BOTTLE)),
            0,
            "the one bottle is used"
        );
        assert_eq!(bench.fluid(INPUT_TANK, HONEY), 750, "250 mB spent");
    }

    #[test]
    fn honey_emptying_gives_250_mb_and_a_glass_bottle() {
        let mut machine = charged();
        let mut bench = Bench::new().with_input(ItemSpec::plain(HONEY_BOTTLE), 1);
        let crafted = run_to_completion(&mut machine, &mut bench, 200);
        assert_eq!(
            crafted,
            Some("extended_industrialization:canning_machine/emptying/minecraft/honey_bottle")
        );
        assert_eq!(bench.output_count(ItemSpec::plain(GLASS_BOTTLE)), 1);
        assert_eq!(bench.count(&ItemSpec::plain(HONEY_BOTTLE)), 0);
        assert_eq!(bench.fluid(OUTPUT_TANK, HONEY), 250);
    }

    #[test]
    fn a_honey_bottle_is_not_a_glass_bottle_and_honey_is_not_water() {
        let mut machine = charged();
        // A glass bottle with only plain water in the tank fills water, never honey.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 1_000);
        assert_eq!(
            run_to_completion(&mut machine, &mut bench, 40),
            Some("extended_industrialization:canning_machine/filling/minecraft/water_bottle")
        );
        assert_eq!(bench.output_count(ItemSpec::plain(HONEY_BOTTLE)), 0);
        // A honey bottle with only honey in the tank empties; it is not refilled as glass.
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(HONEY_BOTTLE), 1)
            .with_fluid(INPUT_TANK, HONEY, 1_000);
        assert_eq!(
            run_to_completion(&mut machine, &mut bench, 200),
            Some("extended_industrialization:canning_machine/emptying/minecraft/honey_bottle")
        );
        assert_eq!(bench.output_count(ItemSpec::plain(HONEY_BOTTLE)), 0);
        assert_eq!(bench.fluid(INPUT_TANK, HONEY), 1_000, "nothing was filled");
    }

    #[test]
    fn filling_takes_the_bottle_and_350_mb_and_gives_a_water_bottle() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 1_000);
        let crafted = run_to_completion(&mut machine, &mut bench, 40);
        assert_eq!(
            crafted,
            Some("extended_industrialization:canning_machine/filling/minecraft/water_bottle")
        );
        assert_eq!(bench.output_count(ItemSpec::potion(WATER_POTION)), 1);
        assert_eq!(
            bench.count(&ItemSpec::plain(GLASS_BOTTLE)),
            0,
            "the one bottle is used"
        );
        assert_eq!(bench.fluid(INPUT_TANK, WATER), 650, "350 mB spent");
        assert_eq!(machine.status().progress_permille, 0, "the run is over");
    }

    #[test]
    fn emptying_gives_350_mb_and_a_glass_bottle() {
        let mut machine = charged();
        let mut bench = Bench::new().with_input(ItemSpec::potion(WATER_POTION), 1);
        let crafted = run_to_completion(&mut machine, &mut bench, 200);
        assert_eq!(
            crafted,
            Some("extended_industrialization:canning_machine/emptying/minecraft/water_bottle")
        );
        assert_eq!(bench.output_count(ItemSpec::plain(GLASS_BOTTLE)), 1);
        assert_eq!(bench.count(&ItemSpec::potion(WATER_POTION)), 0);
        assert_eq!(bench.fluid(OUTPUT_TANK, WATER), 350);
    }

    #[test]
    fn a_plain_or_other_potion_is_not_a_water_bottle() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(POTION), 1)
            .with_input(ItemSpec::potion("minecraft:awkward"), 1);
        assert_eq!(run_to_completion(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.fluid(OUTPUT_TANK, WATER), 0);
        assert_eq!(bench.output_count(ItemSpec::plain(GLASS_BOTTLE)), 0);
    }

    #[test]
    fn a_water_bottle_is_not_a_glass_bottle() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::potion(WATER_POTION), 1)
            .with_fluid(INPUT_TANK, WATER, 1_000);
        // The emptying recipe needs the output tank, which has room; it must not fill the
        // bottle it was given. The filling recipe must refuse a water bottle as its input.
        run_to_completion(&mut machine, &mut bench, 200);
        assert_eq!(bench.output_count(ItemSpec::potion(WATER_POTION)), 0);
        assert_eq!(bench.fluid(INPUT_TANK, WATER), 1_000, "nothing was filled");
    }

    #[test]
    fn the_filling_recipe_needs_water_in_the_tank() {
        let mut machine = charged();
        let mut bench = Bench::new().with_input(ItemSpec::plain(GLASS_BOTTLE), 1);
        assert_eq!(run_to_completion(&mut machine, &mut bench, 40), None);
        assert_eq!(
            bench.count(&ItemSpec::plain(GLASS_BOTTLE)),
            1,
            "the bottle stays"
        );
        assert_eq!(bench.output_count(ItemSpec::potion(WATER_POTION)), 0);
    }

    #[test]
    fn the_filling_recipe_needs_a_bottle() {
        let mut machine = charged();
        let mut bench = Bench::new().with_fluid(INPUT_TANK, WATER, 1_000);
        assert_eq!(run_to_completion(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.fluid(INPUT_TANK, WATER), 1_000, "the water stays");
    }

    #[test]
    fn a_run_takes_its_inputs_at_the_start() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 350);
        let first = machine.tick(&mut bench);
        assert!(first.active, "the machine started");
        assert_eq!(
            bench.count(&ItemSpec::plain(GLASS_BOTTLE)),
            0,
            "the bottle is taken"
        );
        assert_eq!(bench.fluid(INPUT_TANK, WATER), 0, "the water is taken");
        assert!(machine.status().used_eu > 0, "the run is under way");
    }

    #[test]
    fn a_full_output_tank_refuses_the_emptying_recipe() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::potion(WATER_POTION), 1)
            .with_fluid(OUTPUT_TANK, WATER, TANK_CAPACITY_MB);
        assert_eq!(run_to_completion(&mut machine, &mut bench, 40), None);
        assert_eq!(machine.status().active, None, "no run started");
        assert_eq!(
            bench.count(&ItemSpec::potion(WATER_POTION)),
            1,
            "the bottle stays"
        );
    }

    #[test]
    fn full_output_slots_refuse_the_filling_recipe() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 1_000)
            .with_output_full(ItemSpec::plain("minecraft:stone"), 64);
        assert_eq!(run_to_completion(&mut machine, &mut bench, 40), None);
        assert_eq!(
            bench.count(&ItemSpec::plain(GLASS_BOTTLE)),
            1,
            "the bottle stays"
        );
    }

    #[test]
    fn a_water_tank_is_one_fluid_at_a_time() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, "minecraft:lava", 1_000);
        // The input tank holds lava, so the filling recipe, which needs water, does not start.
        assert_eq!(run_to_completion(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 1);
        assert_eq!(
            bench.fluid(INPUT_TANK, "minecraft:lava"),
            1_000,
            "the lava stays"
        );
    }

    #[test]
    fn a_200_eu_recipe_takes_25_ticks_at_the_base_rate() {
        let recipe =
            recipe("extended_industrialization:canning_machine/filling/minecraft/water_bottle")
                .expect("the filling recipe");
        assert_eq!(recipe.total_eu(), 200);
        assert_eq!(recipe_max_eu(recipe.eu, 200, 0), 8);
        assert_eq!(max_efficiency_ticks(recipe), 72, "8 + 72 * 200 / 600 = 32");
        assert_eq!(recipe_max_eu(recipe.eu, 200, 72), 32);
        assert_eq!(
            recipe_max_eu(recipe.eu, 200, 10_000),
            32,
            "never above the tier's cap"
        );

        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 350);
        let ticks = ticks_to_finish(&mut machine, &mut bench);
        assert_eq!(ticks, 25, "200 EU at 8 EU a tick");
    }

    #[test]
    fn the_overclocked_run_takes_fewer_ticks_and_the_same_energy() {
        let mut machine = charged();
        machine.efficiency = 72;
        machine.max_efficiency = 72;
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 350);
        let before = machine.energy;
        let ticks = ticks_to_finish(&mut machine, &mut bench);
        assert_eq!(ticks, 7, "200 EU at 32 EU a tick, rounded up");
        assert_eq!(before - machine.energy, 200 * FE_PER_EU, "the same 200 EU");
        assert_eq!(
            machine.efficiency, 72,
            "a finished run stays at the maximum"
        );
    }

    #[test]
    fn a_warm_machine_stays_on_its_recipe() {
        let mut machine = charged();
        machine.efficiency = 1;
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_input(ItemSpec::potion(WATER_POTION), 1)
            .with_fluid(INPUT_TANK, WATER, 1_000);
        machine.tick(&mut bench);
        assert_eq!(
            machine.active,
            Some("extended_industrialization:canning_machine/filling/minecraft/water_bottle"),
            "the bottle recipe is taken first"
        );
        // A water bottle is in the other slot, which the emptying recipe would take; a warm
        // machine does not switch to it.
        assert_eq!(bench.count(&ItemSpec::potion(WATER_POTION)), 1);
    }

    #[test]
    fn no_energy_means_no_run() {
        let mut machine = Canning::default();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 1_000);
        let tick = machine.tick(&mut bench);
        assert!(!tick.active);
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 1);
    }

    #[test]
    fn one_eu_is_enough_to_start() {
        let mut machine = Canning {
            energy: FE_PER_EU,
            ..Canning::default()
        };
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 350);
        let tick = machine.tick(&mut bench);
        assert!(tick.active);
        assert_eq!(tick.energy_used_eu, 1, "one EU in the buffer buys one");
    }

    #[test]
    fn a_buffer_takes_no_more_than_it_holds() {
        let mut machine = Canning::default();
        assert_eq!(machine.insert_fe(CAPACITY_FE + 50), CAPACITY_FE);
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.insert_fe(1), 0);
        assert_eq!(machine.insert_fe(-5), 0);
    }

    #[test]
    fn putting_nothing_into_an_empty_tank_leaves_it_empty() {
        let mut bench = Bench::new();
        assert_eq!(bench.put_fluid(OUTPUT_TANK, WATER, 0), 0);
        assert_eq!(
            bench.tanks[OUTPUT_TANK].0, None,
            "an empty tank keeps no fluid label when nothing was put in"
        );
        assert_eq!(bench.fluid(OUTPUT_TANK, WATER), 0);
    }

    #[test]
    fn a_full_tank_takes_nothing_more() {
        let mut bench = Bench::new().with_fluid(OUTPUT_TANK, WATER, TANK_CAPACITY_MB);
        assert_eq!(
            bench.put_fluid(OUTPUT_TANK, WATER, 350),
            350,
            "all of it is refused"
        );
        assert_eq!(bench.fluid(OUTPUT_TANK, WATER), TANK_CAPACITY_MB);
        assert_eq!(
            bench.fluid_room(OUTPUT_TANK, WATER, 350),
            0,
            "a full tank has no room"
        );
    }

    #[test]
    fn a_tank_of_another_fluid_takes_none_of_this_one() {
        let mut bench = Bench::new().with_fluid(OUTPUT_TANK, "minecraft:lava", 100);
        assert_eq!(bench.put_fluid(OUTPUT_TANK, WATER, 350), 350);
        assert_eq!(bench.fluid(OUTPUT_TANK, "minecraft:lava"), 100);
        assert_eq!(bench.fluid(OUTPUT_TANK, WATER), 0);
    }

    #[test]
    fn the_saved_state_round_trips() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 350);
        for _ in 0..3 {
            machine.tick(&mut bench);
        }
        let saved = machine.saved();
        assert_eq!(Canning::from_saved(&saved), machine);
        assert_eq!(
            saved.active,
            Some("extended_industrialization:canning_machine/filling/minecraft/water_bottle")
        );
        assert!(saved.used_eu > 0);
    }

    #[test]
    fn a_lost_recipe_resets_the_run() {
        let saved = Saved {
            energy: 1_000,
            used_eu: 50,
            recipe_energy: 200,
            recipe_max_eu: 8,
            efficiency: 3,
            max_efficiency: 72,
            active: Some("extended_industrialization:canning_machine/removed"),
        };
        let machine = Canning::from_saved(&saved);
        assert_eq!(machine.used_eu, 0);
        assert_eq!(machine.recipe_energy, 0);
        assert_eq!(machine.active, None);
        assert_eq!(machine.energy, 1_000, "the buffer is kept");
        assert_eq!(machine.efficiency, 3);
    }

    #[test]
    fn the_status_reports_progress_in_thousandths() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(INPUT_TANK, WATER, 350);
        machine.tick(&mut bench);
        machine.tick(&mut bench);
        let status = machine.status();
        assert_eq!(status.used_eu, 16);
        assert_eq!(status.recipe_energy, 200);
        assert_eq!(status.progress_permille, 80);
        assert_eq!(
            status.active,
            Some("extended_industrialization:canning_machine/filling/minecraft/water_bottle")
        );
    }

    // -----------------------------------------------------------------------
    // The solar panels (slice 2)
    // -----------------------------------------------------------------------

    /// The jar's LV cell (`EIItems.java:105`): 32 EU a tick, 12,000 ticks, no floor.
    fn lv_cell() -> CellSpec {
        CellSpec {
            tier: PanelTier::Lv,
            eu_per_tick: 32,
            lifetime_ticks: 12_000,
            minimum_efficiency: 0.0,
        }
    }

    /// The jar's MV cell (`EIItems.java:106`).
    fn mv_cell() -> CellSpec {
        CellSpec {
            tier: PanelTier::Mv,
            eu_per_tick: 128,
            lifetime_ticks: 12_000,
            minimum_efficiency: 0.0,
        }
    }

    /// Noon: the sun at full efficiency, no cloud.
    fn noon() -> Sun {
        Sun::at(6_000)
    }

    #[test]
    fn the_three_panels_are_the_jars_tiers_and_the_cell_sets_their_buffer() {
        assert_eq!(PANELS.len(), 3, "the jar registers LV, MV and HV");
        let lv = panel("extended_industrialization:lv_solar_panel").expect("the LV panel");
        assert_eq!(lv.tier, PanelTier::Lv);
        assert_eq!(lv.tier.capacity_eu(), 3_200, "tier.getEu() * 100");
        assert_eq!(
            lv.tier.capacity_fe(),
            32_000,
            "the same buffer as the canning machine"
        );
        assert_eq!(PanelTier::Mv.capacity_fe(), 128_000);
        assert_eq!(PanelTier::Hv.capacity_fe(), 512_000);
        assert_eq!(
            panel("extended_industrialization:mv_solar_panel").map(|p| p.tier),
            Some(PanelTier::Mv)
        );
        assert_eq!(
            panel("extended_industrialization:hv_solar_panel").map(|p| p.tier),
            Some(PanelTier::Hv)
        );
        assert!(panel("extended_industrialization:electric_canning_machine").is_none());
        assert!(panel("extended_industrialization:lv_solar_boiler").is_none());
        assert_eq!(PanelTier::from_id("hv"), Some(PanelTier::Hv));
        assert_eq!(PanelTier::from_id("ev"), None);
    }

    #[test]
    fn the_sun_is_up_from_zero_to_twelve_thousand_ticks() {
        assert_eq!(solar_time_of_day(6_000), 6_000);
        assert_eq!(solar_time_of_day(30_000), 6_000, "the clock wraps at a day");
        assert!(Sun::at(0).is_solar_time());
        assert!(Sun::at(12_000).is_solar_time());
        assert!(!Sun::at(12_001).is_solar_time());
        assert!(!Sun::at(18_000).is_solar_time(), "midnight");
    }

    #[test]
    fn the_middle_of_the_day_is_full_efficiency_and_the_edges_fall_to_nothing() {
        assert_eq!(Sun::at(1_500).efficiency(), 1.0);
        assert_eq!(Sun::at(6_000).efficiency(), 1.0);
        assert_eq!(Sun::at(10_500).efficiency(), 1.0);
        assert_eq!(
            Sun::at(12_000).efficiency(),
            0.0,
            "(12000, 0) is on the curve"
        );
        assert_eq!(Sun::at(0).efficiency(), 0.0, "(0, 0) is on the curve");
        // (750, 0.5357…): -(750²)/15750000 + 2*750/2625.
        let dawn = Sun::at(750).efficiency();
        assert!(
            (dawn - 0.535_714).abs() < 1e-5,
            "the dawn parabola gave {dawn}"
        );
        let dusk = Sun::at(11_250).efficiency();
        assert!(
            (dusk - 0.535_714).abs() < 1e-5,
            "the dusk parabola gave {dusk}"
        );
        assert_eq!(Sun::at(18_000).efficiency(), 0.0, "no sun at night");
    }

    #[test]
    fn a_covered_sky_rain_and_thunder_all_stop_the_sun() {
        assert_eq!(noon().efficiency(), 1.0);
        assert!(
            !noon().blocked().can_operate(),
            "canSeeSky above the panel is what makes it a solar panel"
        );
        assert_eq!(noon().blocked().efficiency(), 0.0);
        assert_eq!(noon().weather(Weather::Raining).efficiency(), 0.0);
        assert_eq!(noon().weather(Weather::Thundering).efficiency(), 0.0);
        assert!(
            noon().weather(Weather::Raining).is_solar_time(),
            "it is still day"
        );
    }

    #[test]
    fn the_rate_is_the_cells_eu_a_tick_times_the_light() {
        let cell = lv_cell();
        assert_eq!(
            Panel::rate_fe(&cell, noon().efficiency(), Water::None),
            320,
            "32 EU a tick at full sun, in FE"
        );
        assert_eq!(
            Panel::rate_fe(&cell, Sun::at(750).efficiency(), Water::None),
            170,
            "32 * 0.5357 truncated to 17 EU"
        );
        assert_eq!(
            Panel::rate_fe(&cell, noon().efficiency(), Water::Distilled),
            480,
            "1.5x with distilled water"
        );
        assert_eq!(
            Panel::rate_fe(&mv_cell(), noon().efficiency(), Water::None),
            1_280
        );
        assert_eq!(
            Panel::rate_fe(
                &CellSpec {
                    tier: PanelTier::Hv,
                    eu_per_tick: 512,
                    lifetime_ticks: 12_000,
                    minimum_efficiency: 0.0,
                },
                noon().efficiency(),
                Water::None
            ),
            5_120
        );
        assert_eq!(
            Panel::rate_fe(&cell, 0.0, Water::None),
            0,
            "no light, no FE"
        );
    }

    #[test]
    fn a_panel_generates_at_its_cells_rate_and_fills_its_buffer() {
        let mut panel = Panel::default();
        let tick = panel.tick(
            Some(CellInSlot::fresh(lv_cell())),
            noon(),
            Water::None,
            PanelTier::Lv,
            0,
        );
        assert!(tick.used, "the cell is the panel's tier");
        assert_eq!(tick.produced_fe, 320);
        assert_eq!(tick.inserted_fe, 320);
        assert_eq!(panel.energy, 320);
        assert_eq!(
            tick.worn_ticks,
            Some(1),
            "one tick of sunshine is one tick of wear"
        );
        assert!(!tick.broke);
        assert_eq!(tick.phase, 1);

        // The buffer stops at the tier's capacity, and reports only what fitted.
        panel.energy = PanelTier::Lv.capacity_fe() - 100;
        let tick = panel.tick(
            Some(CellInSlot::fresh(lv_cell())),
            noon(),
            Water::None,
            PanelTier::Lv,
            1,
        );
        assert_eq!(tick.produced_fe, 320);
        assert_eq!(tick.inserted_fe, 100);
        assert_eq!(panel.energy, PanelTier::Lv.capacity_fe());
    }

    #[test]
    fn night_and_a_covered_sky_give_nothing_and_do_not_wear_the_cell() {
        for sun in [
            Sun::at(18_000),
            noon().blocked(),
            noon().weather(Weather::Raining),
        ] {
            let mut panel = Panel::default();
            let tick = panel.tick(
                Some(CellInSlot::fresh(lv_cell())),
                sun,
                Water::None,
                PanelTier::Lv,
                5,
            );
            assert_eq!(tick.produced_fe, 0, "no sun at {sun:?}");
            assert!(!tick.used, "the cell is not used in the dark");
            assert_eq!(tick.worn_ticks, None, "no sunshine, no wear");
            assert_eq!(
                tick.phase, 5,
                "the phase only advances while the panel runs"
            );
            assert_eq!(panel.energy, 0);
        }
    }

    #[test]
    fn a_cell_of_another_tier_is_not_used() {
        let mut panel = Panel::default();
        let tick = panel.tick(
            Some(CellInSlot::fresh(mv_cell())),
            noon(),
            Water::None,
            PanelTier::Lv,
            0,
        );
        assert!(!tick.used, "an MV cell in an LV panel");
        assert_eq!(tick.produced_fe, 0);
        assert_eq!(tick.worn_ticks, None, "an unused cell does not wear");
        assert_eq!(panel.energy, 0);
        assert_eq!(tick.phase, 1, "the panel still ran");
    }

    #[test]
    fn a_panel_with_no_cell_makes_nothing() {
        let mut panel = Panel::default();
        let tick = panel.tick(None, noon(), Water::None, PanelTier::Lv, 0);
        assert!(!tick.used);
        assert_eq!(tick.produced_fe, 0);
        assert_eq!(panel.energy, 0);
        assert_eq!(
            tick.phase, 1,
            "upstream advances the phase before it reads the slot"
        );
    }

    #[test]
    fn distilled_water_raises_the_rate_and_halves_the_wear() {
        let mut panel = Panel::default();
        let fresh = CellInSlot::fresh(lv_cell());
        // Without water: wear on every tick.
        assert_eq!(
            panel
                .tick(Some(fresh), noon(), Water::None, PanelTier::Lv, 0)
                .worn_ticks,
            Some(1)
        );
        assert_eq!(
            panel
                .tick(Some(fresh), noon(), Water::None, PanelTier::Lv, 1)
                .worn_ticks,
            Some(1)
        );
        // With distilled water: only on the even phase, and at 1.5x the rate.
        let odd = panel.tick(Some(fresh), noon(), Water::Distilled, PanelTier::Lv, 0);
        assert_eq!(odd.worn_ticks, None, "phase 1 does not wear a watered cell");
        assert_eq!(odd.produced_fe, 480);
        let even = panel.tick(Some(fresh), noon(), Water::Distilled, PanelTier::Lv, 1);
        assert_eq!(even.worn_ticks, Some(1), "phase 2 wears it");
    }

    #[test]
    fn a_cell_breaks_when_its_lifetime_is_spent() {
        let short = CellSpec {
            lifetime_ticks: 2,
            ..lv_cell()
        };
        let mut panel = Panel::default();
        let first = panel.tick(
            Some(CellInSlot::fresh(short)),
            noon(),
            Water::None,
            PanelTier::Lv,
            0,
        );
        assert_eq!(first.worn_ticks, Some(1));
        assert!(!first.broke);
        let second = panel.tick(
            Some(CellInSlot {
                spec: short,
                solar_ticks: 1,
            }),
            noon(),
            Water::None,
            PanelTier::Lv,
            1,
        );
        assert!(
            second.broke,
            "the second tick spends the second of two ticks"
        );
        assert_eq!(second.worn_ticks, None);
        assert!(second.used, "it still generated on the tick it broke");
    }

    #[test]
    fn a_cell_that_lasts_forever_never_wears() {
        let forever = CellSpec {
            lifetime_ticks: 0,
            ..lv_cell()
        };
        assert!(forever.lasts_forever());
        let mut panel = Panel::default();
        for phase in 0..5 {
            let tick = panel.tick(
                Some(CellInSlot::fresh(forever)),
                noon(),
                Water::None,
                PanelTier::Lv,
                phase,
            );
            assert_eq!(tick.worn_ticks, None);
            assert!(!tick.broke);
        }
        assert_eq!(panel.energy, 320 * 5);
    }

    #[test]
    fn the_hv_panel_holds_five_hundred_and_twelve_thousand_fe() {
        let mut panel = Panel::from_energy(PanelTier::Hv.capacity_fe() + 1, PanelTier::Hv);
        assert_eq!(panel.energy, PanelTier::Hv.capacity_fe());
        assert_eq!(panel.insert_fe(1, PanelTier::Hv), 0);
        panel.energy = 0;
        assert_eq!(panel.insert_fe(-5, PanelTier::Hv), 0);
        assert_eq!(Panel::from_energy(-1, PanelTier::Lv).energy, 0);
    }

    #[test]
    fn the_readout_says_what_the_panel_makes_now() {
        let panel = Panel { energy: 12_800 };
        let status = panel.status(
            Some(CellInSlot {
                spec: lv_cell(),
                solar_ticks: 40,
            }),
            noon(),
            Water::None,
            PanelTier::Lv,
        );
        assert_eq!(status.energy, 12_800);
        assert_eq!(status.capacity_fe, 32_000);
        assert_eq!(status.eu, 1_280);
        assert_eq!(status.rate_fe, 320);
        assert_eq!(status.efficiency_permille, 1_000);
        assert!(status.cell_matches);
        assert_eq!(status.cell.map(|cell| cell.remaining()), Some(11_960));
        assert_eq!(status.sun.time(), 6_000);

        let mismatched = panel.status(
            Some(CellInSlot::fresh(mv_cell())),
            noon(),
            Water::None,
            PanelTier::Lv,
        );
        assert!(!mismatched.cell_matches);
        assert_eq!(mismatched.rate_fe, 0, "the panel would not use this cell");
    }

    #[test]
    fn only_the_three_panel_ids_are_panels() {
        for tier in PanelTier::ALL {
            let id = format!("extended_industrialization:{}_solar_panel", tier.id());
            assert!(panel(&id).is_some(), "{id}");
        }
        assert!(
            panel(MACHINE_ID).is_none(),
            "the canning machine is no panel"
        );
        assert!(
            !Canning::is_machine("extended_industrialization:hv_solar_panel"),
            "a panel is no canning machine"
        );
    }

    /// A boiler's two tanks without the game: the input holds water, the output steam.
    #[derive(Debug)]
    struct SteamBench {
        water: Water,
        water_mb: i32,
        steam: i32,
        capacity: i32,
    }

    impl SteamBench {
        /// A bronze boiler's tanks with one bucket of plain water and nothing made yet.
        fn with_water() -> Self {
            Self {
                water: Water::Plain,
                water_mb: 1_000,
                steam: 0,
                capacity: BoilerTier::Bronze.tank_capacity_mb(),
            }
        }

        /// The same bench for another tier, its tanks at that tier's size.
        fn for_tier(tier: BoilerTier) -> Self {
            Self {
                capacity: tier.tank_capacity_mb(),
                ..Self::with_water()
            }
        }
    }

    impl BoilerPorts for SteamBench {
        fn water(&self) -> Water {
            self.water
        }

        fn water_amount(&self) -> i32 {
            self.water_mb
        }

        fn take_water(&mut self, amount: i32) -> i32 {
            let taken = self.water_mb.clamp(0, amount.max(0));
            self.water_mb -= taken;
            if self.water_mb == 0 {
                self.water = Water::None;
            }
            taken
        }

        fn steam(&self) -> i32 {
            self.steam
        }

        fn steam_room(&self) -> i32 {
            (self.capacity - self.steam).max(0)
        }

        fn put_steam(&mut self, amount: i32) -> i32 {
            let fits = self.steam_room().min(amount.max(0));
            self.steam += fits;
            fits
        }
    }

    #[test]
    fn a_bronze_boiler_makes_four_millibuckets_of_steam_a_tick_at_noon() {
        let mut boiler = Boiler::new();
        let mut bench = SteamBench::with_water();
        let tick = boiler.tick(&mut bench, noon(), BoilerTier::Bronze);
        assert_eq!(tick.produced_mb, 4);
        assert_eq!(tick.inserted_mb, 4);
        assert_eq!(bench.steam, 4);
        assert_eq!(tick.water_used_mb, 1, "the first steam costs one water");
        assert_eq!(bench.water_mb, 999);
        assert!(tick.active);
    }

    #[test]
    fn a_steel_boiler_makes_eight_millibuckets_of_steam_a_tick_at_noon() {
        let mut boiler = Boiler::new();
        let mut bench = SteamBench::for_tier(BoilerTier::Steel);
        let tick = boiler.tick(&mut bench, noon(), BoilerTier::Steel);
        assert_eq!(tick.produced_mb, 8);
        assert_eq!(tick.inserted_mb, 8);
        assert_eq!(bench.steam, 8);
        assert_eq!(tick.water_used_mb, 1);
    }

    #[test]
    fn one_millibucket_of_water_is_sixteen_of_steam() {
        let mut boiler = Boiler::new();
        let mut bench = SteamBench::with_water();
        let mut used = Vec::new();
        for _ in 0..5 {
            used.push(
                boiler
                    .tick(&mut bench, noon(), BoilerTier::Bronze)
                    .water_used_mb,
            );
        }
        assert_eq!(used, vec![1, 0, 0, 0, 1], "16 mB of steam per water");
        assert_eq!(bench.water_mb, 998);
        assert_eq!(bench.steam, 20);
        assert_eq!(boiler.steam_buffer, 12, "20 made from 32 mB earned");
    }

    #[test]
    fn a_full_steam_tank_stops_the_steam_but_not_the_calcification() {
        let mut boiler = Boiler::new();
        let mut bench = SteamBench::with_water();
        bench.steam = bench.capacity;
        let tick = boiler.tick(&mut bench, noon(), BoilerTier::Bronze);
        assert_eq!(
            tick.produced_mb, 4,
            "the rate is the machine's, tank or no tank"
        );
        assert_eq!(tick.inserted_mb, 0, "a full tank takes no steam");
        assert_eq!(tick.water_used_mb, 0, "no water is spent on steam lost");
        assert!(tick.active, "upstream reports active while it has water");
        assert!(tick.calcified, "plain water calcifies even at a full tank");
        assert_eq!(boiler.calcification_ticks, 1);
    }

    #[test]
    fn a_covered_sky_makes_no_steam_and_no_calcification() {
        let mut boiler = Boiler::new();
        let mut bench = SteamBench::with_water();
        let tick = boiler.tick(&mut bench, noon().blocked(), BoilerTier::Bronze);
        assert_eq!(tick.produced_mb, 0);
        assert_eq!(bench.steam, 0);
        assert_eq!(bench.water_mb, 1_000, "no water is spent in the dark");
        assert!(!tick.active);
        assert_eq!(boiler.calcification_ticks, 0);
    }

    #[test]
    fn no_water_makes_no_steam() {
        let mut boiler = Boiler::new();
        let mut bench = SteamBench::with_water();
        bench.water = Water::None;
        bench.water_mb = 0;
        let tick = boiler.tick(&mut bench, noon(), BoilerTier::Bronze);
        assert_eq!(tick.produced_mb, 0);
        assert_eq!(bench.steam, 0);
        assert!(!tick.active);
        assert_eq!(boiler.calcification_ticks, 0);
    }

    #[test]
    fn distilled_water_does_not_calcify_the_boiler() {
        let mut boiler = Boiler::new();
        let mut bench = SteamBench::with_water();
        bench.water = Water::Distilled;
        let tick = boiler.tick(&mut bench, noon(), BoilerTier::Bronze);
        assert_eq!(tick.produced_mb, 4);
        assert_eq!(tick.water_used_mb, 1);
        assert!(!tick.calcified);
        assert_eq!(boiler.calcification_ticks, 0);
    }

    #[test]
    fn the_calcification_curve_starts_after_three_hours_and_floors_at_a_third() {
        assert_eq!(
            Calcification::from_ticks(CALCIFICATION_START_TICKS).efficiency(),
            1.0
        );
        let half =
            Calcification::from_ticks(CALCIFICATION_START_TICKS + CALCIFICATION_DURATION / 2);
        assert!((half.ratio() - 0.5).abs() < 0.001, "{}", half.ratio());
        assert!(
            (half.efficiency() - 0.665).abs() < 0.001,
            "{}",
            half.efficiency()
        );
        let spent =
            Calcification::from_ticks(CALCIFICATION_START_TICKS + CALCIFICATION_DURATION + 1);
        assert_eq!(spent.ratio(), 1.0);
        assert!((spent.efficiency() - MINIMUM_EFFICIENCY).abs() < 0.001);
        assert_eq!(
            spent.ticks(),
            CALCIFICATION_START_TICKS + CALCIFICATION_DURATION
        );
    }

    #[test]
    fn plain_water_advances_calcification_one_tick_at_a_time() {
        let mut calcification = Calcification::default();
        for _ in 0..3 {
            calcification.advance();
        }
        assert_eq!(calcification.ticks(), 3);
        // Reaching the end caps the count rather than running past it.
        let mut spent =
            Calcification::from_ticks(CALCIFICATION_START_TICKS + CALCIFICATION_DURATION);
        spent.advance();
        assert_eq!(
            spent.ticks(),
            CALCIFICATION_START_TICKS + CALCIFICATION_DURATION
        );
    }

    #[test]
    fn an_axe_resets_the_calcification() {
        let mut boiler = Boiler::from_saved(CALCIFICATION_START_TICKS + 40_000, 0);
        assert!(boiler.calcification().efficiency() < 1.0);
        boiler.reset_calcification();
        assert_eq!(boiler.calcification_ticks, 0);
        assert_eq!(boiler.calcification().efficiency(), 1.0);
    }

    #[test]
    fn a_calcified_boiler_makes_less_steam() {
        let mut boiler =
            Boiler::from_saved(CALCIFICATION_START_TICKS + CALCIFICATION_DURATION / 2, 0);
        let mut bench = SteamBench::with_water();
        let tick = boiler.tick(&mut bench, noon(), BoilerTier::Bronze);
        assert_eq!(tick.produced_mb, 2, "4 * 0.665 truncates to 2");
        assert_eq!(boiler.rate_mb(noon(), BoilerTier::Bronze), 2);
    }

    #[test]
    fn dawn_makes_less_than_noon() {
        let boiler = Boiler::new();
        // `Sun::at(750)`: the parabola gives about 0.536 of full efficiency, and 4 * that floors to 2.
        assert_eq!(boiler.rate_mb(Sun::at(750), BoilerTier::Bronze), 2);
        assert_eq!(boiler.rate_mb(Sun::at(6_000), BoilerTier::Bronze), 4);
        assert_eq!(boiler.rate_mb(Sun::at(18_000), BoilerTier::Bronze), 0);
    }

    #[test]
    fn the_bronze_and_steel_tanks_are_eight_and_sixteen_buckets() {
        assert_eq!(BoilerTier::Bronze.tank_capacity_mb(), 8_000);
        assert_eq!(BoilerTier::Steel.tank_capacity_mb(), 16_000);
        assert_eq!(BoilerTier::Bronze.eu_per_tick(), 4);
        assert_eq!(BoilerTier::Steel.eu_per_tick(), 8);
    }

    #[test]
    fn a_saved_boiler_round_trips_and_clamps() {
        let saved = Boiler::from_saved(120, 11);
        assert_eq!((saved.calcification_ticks, saved.steam_buffer), (120, 11));
        let tampered = Boiler::from_saved(-5, -3);
        assert_eq!(
            (tampered.calcification_ticks, tampered.steam_buffer),
            (0, 0)
        );
        let over = Boiler::from_saved(i64::MAX, i64::MAX);
        assert_eq!(
            over.calcification_ticks,
            CALCIFICATION_START_TICKS + CALCIFICATION_DURATION
        );
    }

    #[test]
    fn only_the_two_boiler_ids_are_boilers() {
        for tier in BoilerTier::ALL {
            assert_eq!(
                boiler(tier.block_id()).map(|spec| spec.tier),
                Some(tier),
                "{}",
                tier.block_id()
            );
        }
        assert!(boiler(MACHINE_ID).is_none(), "the machine is no boiler");
        assert!(
            boiler("extended_industrialization:lv_solar_panel").is_none(),
            "a panel is no boiler"
        );
        assert_eq!(BOILERS.len(), 2);
    }

    #[test]
    fn the_readout_says_what_the_boiler_makes_now() {
        let mut boiler = Boiler::new();
        let mut bench = SteamBench::with_water();
        let tick = boiler.tick(&mut bench, noon(), BoilerTier::Bronze);
        assert_eq!(tick.produced_mb, 4);
        let status = boiler.status(
            noon(),
            Water::Plain,
            bench.water_mb,
            bench.steam,
            BoilerTier::Bronze,
        );
        assert_eq!(status.rate_mb, 4);
        assert_eq!(status.capacity_mb, 8_000);
        assert_eq!(status.steam_mb, 4);
        assert_eq!(status.water_mb, 999);
        assert_eq!(status.calcification.ratio(), 0.0);
        assert!(status.active);
        let dark = boiler.status(
            noon().blocked(),
            Water::Plain,
            bench.water_mb,
            bench.steam,
            BoilerTier::Bronze,
        );
        assert_eq!(dark.rate_mb, 0);
        assert!(!dark.active);
    }

    // -----------------------------------------------------------------------
    // The electric honey extractor (slice 6)
    // -----------------------------------------------------------------------

    /// A bench with a hive in front of the extractor and one honey tank.
    #[derive(Debug)]
    struct HiveBench {
        level: Option<i32>,
        honey_mb: i32,
        capacity_mb: i32,
    }

    impl HiveBench {
        fn new(level: Option<i32>) -> Self {
            Self {
                level,
                honey_mb: 0,
                capacity_mb: EXTRACTOR_TANK_MB,
            }
        }
    }

    impl ExtractorPorts for HiveBench {
        fn hive_level(&self) -> Option<i32> {
            self.level
        }

        fn set_hive_level(&mut self, level: i32) -> bool {
            if self.level.is_some() {
                self.level = Some(level.clamp(0, 5));
                true
            } else {
                false
            }
        }

        fn honey_room(&self) -> i32 {
            (self.capacity_mb - self.honey_mb).max(0)
        }

        fn put_honey(&mut self, amount: i32) -> i32 {
            let fits = self.honey_room().min(amount.max(0));
            self.honey_mb += fits;
            fits
        }
    }

    #[test]
    fn the_extractor_uses_the_jars_numbers() {
        assert_eq!(
            EXTRACTOR_ID,
            "extended_industrialization:electric_honey_extractor"
        );
        assert_eq!(EXTRACTOR_CAPACITY_FE, 32_000, "3200 EU at 1 EU = 10 FE");
        assert_eq!(EXTRACTOR_TANK_MB, 32_000, "32 buckets, locked honey output");
        assert_eq!(EXTRACTOR_EU_PER_TICK, 4, "the electric machine's euCost");
        assert_eq!(EXTRACTOR_PUMPING_TICKS, 100);
        assert_eq!(
            EXTRACTOR_OUTPUT_MB, 400,
            "multiplier 2 * 1000 mB / 5 per honey level"
        );
        assert_eq!(BEEHIVE_IDS, &["minecraft:beehive", "minecraft:bee_nest"]);
    }

    #[test]
    fn the_hive_sits_in_the_facing_direction_only() {
        assert_eq!(hive_pos([1, 100, 2], "north"), Some([1, 100, 1]));
        assert_eq!(hive_pos([1, 100, 2], "south"), Some([1, 100, 3]));
        assert_eq!(hive_pos([1, 100, 2], "west"), Some([0, 100, 2]));
        assert_eq!(hive_pos([1, 100, 2], "east"), Some([2, 100, 2]));
        assert_eq!(hive_pos([1, 100, 2], "up"), None);
        assert_eq!(hive_pos([1, 100, 2], "down"), None);
        assert_eq!(hive_pos([1, 100, 2], "sideways"), None);
    }

    #[test]
    fn the_extractor_pumps_100_ticks_then_takes_one_honey_level() {
        let mut bench = HiveBench::new(Some(3));
        let mut extractor = Extractor::from_saved(32_000, 0);
        for _ in 0..99 {
            let tick = extractor.tick(&mut bench);
            assert!(tick.active);
            assert!(!tick.harvested);
        }
        assert_eq!(extractor.pumping_ticks, 99);
        assert_eq!(
            bench.honey_mb, 0,
            "nothing is collected before the 100th tick"
        );
        assert_eq!(bench.level, Some(3));
        let tick = extractor.tick(&mut bench);
        assert!(tick.harvested);
        assert_eq!(tick.collected_mb, 400);
        assert_eq!(bench.honey_mb, 400);
        assert_eq!(bench.level, Some(2), "one honey level is taken");
        assert_eq!(extractor.pumping_ticks, 0, "the pump starts over");
        assert_eq!(
            extractor.energy,
            32_000 - 4 * 100 * FE_PER_EU,
            "4 EU a tick for 100 ticks is the whole run's cost"
        );
    }

    #[test]
    fn the_extractor_spends_nothing_without_a_hive_in_front() {
        let mut bench = HiveBench::new(None);
        let mut extractor = Extractor::from_saved(32_000, 0);
        for _ in 0..120 {
            let tick = extractor.tick(&mut bench);
            assert!(!tick.active);
            assert!(!tick.harvested);
        }
        assert_eq!(extractor.energy, 32_000);
        assert_eq!(extractor.pumping_ticks, 0);
        assert_eq!(bench.honey_mb, 0);
    }

    #[test]
    fn the_extractor_pumps_a_dry_hive_but_takes_nothing_from_it() {
        // Upstream's `canOperate` asks only for a hive, so a level-0 hive is pumped for the
        // full 100 ticks and then gives nothing.
        let mut bench = HiveBench::new(Some(0));
        let mut extractor = Extractor::from_saved(32_000, 0);
        for _ in 0..100 {
            extractor.tick(&mut bench);
        }
        assert_eq!(bench.honey_mb, 0);
        assert_eq!(bench.level, Some(0));
        assert_eq!(extractor.pumping_ticks, 0);
        assert_eq!(extractor.energy, 32_000 - 400 * FE_PER_EU);
    }

    #[test]
    fn a_full_tank_keeps_the_honey_level() {
        // Upstream defect, fixed here: `operate()` drops the level before asking the tank for
        // room, so a full tank eats a level for nothing. This port takes the level only when
        // the whole 400 mB fits.
        let mut bench = HiveBench::new(Some(5));
        bench.honey_mb = EXTRACTOR_TANK_MB - 399;
        let mut extractor = Extractor::from_saved(32_000, 99);
        let tick = extractor.tick(&mut bench);
        assert!(!tick.harvested);
        assert_eq!(bench.level, Some(5), "no room, no level taken");
        assert_eq!(bench.honey_mb, EXTRACTOR_TANK_MB - 399);
    }

    #[test]
    fn the_extractor_holds_its_pumping_ticks_while_unpowered() {
        let mut bench = HiveBench::new(Some(1));
        let mut extractor = Extractor::from_saved(0, 40);
        let tick = extractor.tick(&mut bench);
        assert!(!tick.active);
        assert_eq!(
            extractor.pumping_ticks, 40,
            "an unpaid tick does not advance the pump"
        );
        assert_eq!(extractor.insert_fe(50_000), 32_000);
        assert_eq!(extractor.energy, 32_000);
    }

    // -----------------------------------------------------------------------
    // The steel honey extractor (slice 7)
    // -----------------------------------------------------------------------

    /// A bench with a hive in front of the steel extractor, a steam input tank and a honey tank.
    #[derive(Debug)]
    struct SteelBench {
        level: Option<i32>,
        steam_mb: i32,
        honey_mb: i32,
    }

    impl SteelBench {
        fn new(level: Option<i32>, steam_mb: i32) -> Self {
            Self {
                level,
                steam_mb,
                honey_mb: 0,
            }
        }
    }

    impl SteamExtractorPorts for SteelBench {
        fn hive_level(&self) -> Option<i32> {
            self.level
        }

        fn set_hive_level(&mut self, level: i32) -> bool {
            if self.level.is_some() {
                self.level = Some(level.clamp(0, 5));
                true
            } else {
                false
            }
        }

        fn steam_amount(&self) -> i32 {
            self.steam_mb
        }

        fn take_steam(&mut self, amount: i32) -> i32 {
            let taken = self.steam_mb.min(amount.max(0));
            self.steam_mb -= taken;
            taken
        }

        fn honey_room(&self) -> i32 {
            (STEEL_EXTRACTOR_TANK_MB - self.honey_mb).max(0)
        }

        fn put_honey(&mut self, amount: i32) -> i32 {
            let fits = self.honey_room().min(amount.max(0));
            self.honey_mb += fits;
            fits
        }
    }

    #[test]
    fn the_steel_extractor_uses_the_jars_numbers() {
        assert_eq!(
            STEEL_EXTRACTOR_ID,
            "extended_industrialization:steel_honey_extractor"
        );
        assert_eq!(
            STEEL_EXTRACTOR_TANK_MB, 16_000,
            "16 * FluidType.BUCKET_VOLUME, for the steam input and the honey output alike"
        );
        assert_eq!(
            STEEL_EXTRACTOR_STEAM_PER_TICK, 2,
            "the steel machine's euCost, paid in mB of steam (1 mB = 1 EU)"
        );
        assert_eq!(STEEL_EXTRACTOR_PUMPING_TICKS, 100);
        assert_eq!(
            STEEL_EXTRACTOR_OUTPUT_MB, 200,
            "multiplier 1 * 1000 mB / 5 per honey level"
        );
    }

    #[test]
    fn the_steel_extractor_pumps_100_ticks_then_takes_one_honey_level() {
        let mut bench = SteelBench::new(Some(3), 1_000);
        let mut extractor = SteamExtractor::from_saved(0);
        for _ in 0..99 {
            let tick = extractor.tick(&mut bench);
            assert!(tick.active);
            assert!(!tick.harvested);
            assert_eq!(tick.steam_used_mb, 2);
        }
        assert_eq!(extractor.pumping_ticks, 99);
        assert_eq!(
            bench.steam_mb,
            1_000 - 99 * 2,
            "2 mB of steam a pumping tick"
        );
        assert_eq!(bench.honey_mb, 0, "nothing before the 100th tick");
        assert_eq!(bench.level, Some(3));
        let tick = extractor.tick(&mut bench);
        assert!(tick.harvested);
        assert_eq!(tick.collected_mb, 200);
        assert_eq!(bench.honey_mb, 200);
        assert_eq!(bench.level, Some(2), "one honey level is taken");
        assert_eq!(bench.steam_mb, 1_000 - 200, "200 mB of steam spent in all");
        assert_eq!(extractor.pumping_ticks, 0, "the pump starts over");
    }

    #[test]
    fn the_steel_extractor_spends_nothing_without_steam() {
        let mut bench = SteelBench::new(Some(3), 0);
        let mut extractor = SteamExtractor::from_saved(40);
        for _ in 0..120 {
            let tick = extractor.tick(&mut bench);
            assert!(!tick.active);
            assert!(!tick.harvested);
        }
        assert_eq!(bench.steam_mb, 0);
        assert_eq!(bench.honey_mb, 0);
        assert_eq!(
            bench.level,
            Some(3),
            "a steam-less extractor takes no level"
        );
        assert_eq!(
            extractor.pumping_ticks, 40,
            "banked pumping ticks are kept while steam-less"
        );
    }

    #[test]
    fn the_steel_extractor_spends_nothing_without_a_hive_in_front() {
        let mut bench = SteelBench::new(None, 1_000);
        let mut extractor = SteamExtractor::from_saved(0);
        for _ in 0..120 {
            let tick = extractor.tick(&mut bench);
            assert!(!tick.active);
        }
        assert_eq!(bench.steam_mb, 1_000);
        assert_eq!(bench.honey_mb, 0);
        assert_eq!(extractor.pumping_ticks, 0);
    }

    #[test]
    fn the_steel_extractor_pumps_a_dry_hive_but_takes_nothing_from_it() {
        let mut bench = SteelBench::new(Some(0), 1_000);
        let mut extractor = SteamExtractor::from_saved(99);
        let tick = extractor.tick(&mut bench);
        assert!(tick.active);
        assert!(!tick.harvested);
        assert_eq!(bench.honey_mb, 0);
        assert_eq!(bench.level, Some(0));
        assert_eq!(
            bench.steam_mb,
            1_000 - 2,
            "the pumping tick was still paid for"
        );
        assert_eq!(extractor.pumping_ticks, 0);
    }

    #[test]
    fn a_full_honey_tank_keeps_the_honey_level() {
        // Slice 6's fix carried over: the level is taken only when the whole 200 mB fits.
        let mut bench = SteelBench::new(Some(5), 1_000);
        bench.honey_mb = STEEL_EXTRACTOR_TANK_MB - 199;
        let mut extractor = SteamExtractor::from_saved(99);
        let tick = extractor.tick(&mut bench);
        assert!(!tick.harvested);
        assert_eq!(bench.level, Some(5), "no room, no level taken");
        assert_eq!(bench.honey_mb, STEEL_EXTRACTOR_TANK_MB - 199);
        assert_eq!(bench.steam_mb, 998, "the pumping tick was still paid for");
    }

    // --- Slice 10: the waste collectors -------------------------------------

    /// A bench with animals over the machine and a manure tank, for the electric collector.
    #[derive(Debug)]
    struct WasteBench {
        animals: i32,
        manure_mb: i32,
        capacity_mb: i32,
    }

    impl WasteBench {
        fn new(animals: i32, capacity_mb: i32) -> Self {
            Self {
                animals,
                manure_mb: 0,
                capacity_mb,
            }
        }
    }

    impl WastePorts for WasteBench {
        fn animals_found(&self) -> i32 {
            self.animals
        }

        fn manure_room(&self) -> i32 {
            (self.capacity_mb - self.manure_mb).max(0)
        }

        fn put_manure(&mut self, amount: i32) -> i32 {
            let fits = self.manure_room().min(amount.max(0));
            self.manure_mb += fits;
            fits
        }
    }

    /// A bench for a steam waste collector: animals over it, a steam input tank and a manure tank.
    #[derive(Debug)]
    struct SteamWasteBench {
        animals: i32,
        steam_mb: i32,
        manure_mb: i32,
        capacity_mb: i32,
    }

    impl SteamWasteBench {
        fn new(animals: i32, steam_mb: i32, capacity_mb: i32) -> Self {
            Self {
                animals,
                steam_mb,
                manure_mb: 0,
                capacity_mb,
            }
        }
    }

    impl SteamWastePorts for SteamWasteBench {
        fn animals_found(&self) -> i32 {
            self.animals
        }

        fn steam_amount(&self) -> i32 {
            self.steam_mb
        }

        fn take_steam(&mut self, amount: i32) -> i32 {
            let taken = self.steam_mb.min(amount.max(0));
            self.steam_mb -= taken;
            taken
        }

        fn manure_room(&self) -> i32 {
            (self.capacity_mb - self.manure_mb).max(0)
        }

        fn put_manure(&mut self, amount: i32) -> i32 {
            let fits = self.manure_room().min(amount.max(0));
            self.manure_mb += fits;
            fits
        }
    }

    #[test]
    fn the_waste_tiers_are_the_jars_three_with_their_numbers() {
        // EIMachines.java:335-365: bronze euCost 1 into 8 buckets, steel 2 into 16,
        // electric 4 into 32; WasteCollectorBehavior: 300 pumping ticks, multipliers
        // 1/2/4, 500 mB of manure per animal, at most one animal counted.
        let bronze = WasteTier::Bronze;
        assert_eq!(
            bronze.id(),
            "extended_industrialization:bronze_waste_collector"
        );
        assert!(bronze.is_steam());
        assert_eq!(bronze.eu_per_tick(), 1);
        assert_eq!(
            bronze.output_mb(),
            500,
            "multiplier 1 * 500 mB for one animal"
        );
        assert_eq!(bronze.tank_capacity_mb(), 8_000, "8 buckets, both tanks");
        assert_eq!(bronze.tank_capacities(), &[8_000, 8_000][..]);
        assert_eq!(bronze.steam_tank(), Some(0));
        assert_eq!(bronze.out_tank(), 1);
        let steel = WasteTier::Steel;
        assert_eq!(
            steel.id(),
            "extended_industrialization:steel_waste_collector"
        );
        assert!(steel.is_steam());
        assert_eq!(steel.eu_per_tick(), 2);
        assert_eq!(steel.output_mb(), 1_000, "multiplier 2 * 500 mB");
        assert_eq!(steel.tank_capacity_mb(), 16_000, "16 buckets, both tanks");
        assert_eq!(steel.tank_capacities(), &[16_000, 16_000][..]);
        assert_eq!(steel.steam_tank(), Some(0));
        assert_eq!(steel.out_tank(), 1);
        let electric = WasteTier::Electric;
        assert_eq!(
            electric.id(),
            "extended_industrialization:electric_waste_collector"
        );
        assert!(!electric.is_steam());
        assert_eq!(electric.eu_per_tick(), 4);
        assert_eq!(electric.output_mb(), 2_000, "multiplier 4 * 500 mB");
        assert_eq!(
            electric.tank_capacity_mb(),
            32_000,
            "32 buckets, manure only"
        );
        assert_eq!(electric.tank_capacities(), &[32_000][..]);
        assert_eq!(electric.steam_tank(), None);
        assert_eq!(electric.out_tank(), 0);
        for tier in WasteTier::ALL {
            assert_eq!(tier.pumping_ticks(), 300, "15 * 20, every tier");
            assert_eq!(WasteTier::from_id(tier.id()), Some(tier));
        }
        assert_eq!(
            WasteTier::from_id("extended_industrialization:brewery"),
            None
        );
        assert_eq!(WASTE_PUMPING_TICKS, 300);
        assert_eq!(WASTE_MANURE_PER_ANIMAL_MB, 500);
        assert_eq!(WASTE_MAX_ANIMALS, 1);
        assert_eq!(WASTE_BUFFER_FE, 32_000, "3200 EU at 1 EU = 10 FE");
    }

    #[test]
    fn the_waste_area_is_the_column_above_the_machine() {
        // WasteCollectorBehavior.countAnimalsInArea: range 0, so the box over the machine's
        // own column from one above it to four above its base (maxY = y + 1, plus 3).
        assert_eq!(
            waste_area([2, 100, 3]),
            ([2.0, 101.0, 3.0], [3.0, 104.0, 4.0])
        );
    }

    #[test]
    fn the_electric_waste_collector_pumps_300_ticks_then_gives_2000_mb() {
        let mut bench = WasteBench::new(3, 32_000);
        let mut collector = WasteCollector::from_saved(32_000, 0);
        for _ in 0..299 {
            let tick = collector.tick(&mut bench);
            assert!(tick.active);
            assert!(!tick.harvested);
        }
        assert_eq!(collector.pumping_ticks, 299);
        assert_eq!(bench.manure_mb, 0, "nothing before the 300th paid tick");
        let tick = collector.tick(&mut bench);
        assert!(tick.harvested);
        assert_eq!(
            tick.collected_mb, 2_000,
            "multiplier 4 * 500 mB, one animal"
        );
        assert_eq!(bench.manure_mb, 2_000);
        assert_eq!(collector.pumping_ticks, 0, "the pump starts over");
        assert_eq!(
            collector.energy,
            32_000 - 4 * 300 * FE_PER_EU,
            "4 EU a tick for 300 ticks is one cycle's FE"
        );
    }

    #[test]
    fn the_electric_waste_collector_spends_nothing_without_an_animal() {
        let mut bench = WasteBench::new(0, 32_000);
        let mut collector = WasteCollector::from_saved(32_000, 7);
        for _ in 0..320 {
            let tick = collector.tick(&mut bench);
            assert!(!tick.active);
            assert!(!tick.harvested);
        }
        assert_eq!(collector.energy, 32_000);
        assert_eq!(collector.pumping_ticks, 7, "banked ticks are kept");
        assert_eq!(bench.manure_mb, 0);
    }

    #[test]
    fn the_electric_waste_collector_harvests_nothing_without_fe() {
        let mut bench = WasteBench::new(2, 32_000);
        let mut collector = WasteCollector::from_saved(0, 40);
        let tick = collector.tick(&mut bench);
        assert!(!tick.active);
        assert_eq!(
            collector.pumping_ticks, 40,
            "an unpaid tick does not advance"
        );
        assert_eq!(bench.manure_mb, 0);
    }

    #[test]
    fn the_steel_waste_collector_pumps_300_ticks_paying_steam() {
        let mut bench = SteamWasteBench::new(1, 10_000, 16_000);
        let mut collector = SteamWasteCollector::from_saved(WasteTier::Steel, 0);
        for _ in 0..299 {
            let tick = collector.tick(&mut bench);
            assert!(tick.active);
            assert!(!tick.harvested);
            assert_eq!(tick.steam_used_mb, 2);
        }
        let tick = collector.tick(&mut bench);
        assert!(tick.harvested);
        assert_eq!(tick.collected_mb, 1_000, "multiplier 2 * 500 mB");
        assert_eq!(bench.manure_mb, 1_000);
        assert_eq!(bench.steam_mb, 10_000 - 600, "2 mB a tick for 300 ticks");
        assert_eq!(collector.pumping_ticks, 0);
    }

    #[test]
    fn the_bronze_waste_collector_pays_1_mb_a_tick_for_500_mb() {
        let mut bench = SteamWasteBench::new(4, 1_000, 8_000);
        let mut collector = SteamWasteCollector::from_saved(WasteTier::Bronze, 0);
        for _ in 0..300 {
            collector.tick(&mut bench);
        }
        assert_eq!(
            bench.manure_mb, 500,
            "multiplier 1 * 500 mB, one animal of four"
        );
        assert_eq!(bench.steam_mb, 700, "1 mB a tick for 300 ticks");
    }

    #[test]
    fn the_steam_waste_collectors_spend_nothing_without_steam_or_an_animal() {
        let mut steamless = SteamWasteBench::new(2, 0, 16_000);
        let mut steel = SteamWasteCollector::from_saved(WasteTier::Steel, 11);
        let tick = steel.tick(&mut steamless);
        assert!(!tick.active);
        assert_eq!(
            steel.pumping_ticks, 11,
            "banked ticks are kept while steam-less"
        );
        assert_eq!(steamless.manure_mb, 0);
        let mut animal_less = SteamWasteBench::new(0, 1_000, 8_000);
        let mut bronze = SteamWasteCollector::from_saved(WasteTier::Bronze, 0);
        for _ in 0..320 {
            bronze.tick(&mut animal_less);
        }
        assert_eq!(animal_less.steam_mb, 1_000, "no animal, no steam spent");
        assert_eq!(animal_less.manure_mb, 0);
    }

    #[test]
    fn the_waste_harvest_is_capped_by_the_tank_room() {
        // Upstream's operate(): min(multiplier * 500 * animals, remaining space).
        let mut bench = WasteBench::new(1, 32_000);
        bench.manure_mb = 32_000 - 1_000;
        let mut collector = WasteCollector::from_saved(32_000, 299);
        let tick = collector.tick(&mut bench);
        assert_eq!(tick.collected_mb, 1_000, "only the room left is taken");
        assert_eq!(bench.manure_mb, 32_000);
    }

    // --- Slice 8: the composter -------------------------------------------------

    /// Ticks a composter until it crafts or the budget runs out.
    fn run_composter(
        machine: &mut Composter,
        bench: &mut Bench,
        budget: usize,
    ) -> Option<&'static str> {
        for _ in 0..budget {
            let tick = machine.tick(bench);
            if let Some(done) = tick.crafted {
                return Some(done);
            }
        }
        None
    }

    /// Ticks a steel canning machine until it crafts or the budget runs out.
    fn run_steel_canning(
        machine: &mut SteelCanning,
        bench: &mut Bench,
        budget: usize,
    ) -> Option<&'static str> {
        for _ in 0..budget {
            let tick = machine.tick(bench);
            if let Some(done) = tick.crafted {
                return Some(done);
            }
        }
        None
    }

    #[test]
    fn the_composter_tiers_are_the_jars_three_with_their_rates() {
        assert_eq!(ComposterTier::ALL.len(), 3);
        let bronze = ComposterTier::Bronze;
        assert_eq!(bronze.id(), "extended_industrialization:bronze_composter");
        assert_eq!((bronze.base_eu(), bronze.max_eu()), (2, 2));
        assert_eq!(bronze.steam_capacity_mb(), 2_000);
        assert_eq!(bronze.in_tank(), 1);
        assert_eq!(bronze.out_tank(), 2);
        let steel = ComposterTier::Steel;
        assert_eq!(steel.id(), "extended_industrialization:steel_composter");
        assert_eq!((steel.base_eu(), steel.max_eu()), (4, 4));
        assert_eq!(steel.steam_capacity_mb(), 4_000);
        let electric = ComposterTier::Electric;
        assert_eq!(
            electric.id(),
            "extended_industrialization:electric_composter"
        );
        assert_eq!((electric.base_eu(), electric.max_eu()), (8, 32));
        assert_eq!(electric.steam_capacity_mb(), 0);
        assert_eq!(electric.capacity_fe(), CAPACITY_FE);
        assert_eq!(electric.in_tank(), 0);
        assert_eq!(electric.out_tank(), 1);
        assert_eq!(
            ComposterTier::from_id("extended_industrialization:bronze_composter"),
            Some(bronze)
        );
        assert_eq!(ComposterTier::from_id(MACHINE_ID), None);
    }

    #[test]
    fn the_manager_recipe_is_the_jars_composted_manure_row() {
        let recipe = COMPOSTED_MANURE_RECIPE;
        assert_eq!(
            recipe.id,
            "extended_industrialization:composter/fertilizer/composted_manure"
        );
        assert_eq!((recipe.eu, recipe.duration), (4, 100));
        assert_eq!(recipe.total_eu(), 400);
        assert_eq!(recipe.fluid_inputs.len(), 1);
        assert_eq!(recipe.fluid_inputs[0].fluid, MANURE);
        assert_eq!(recipe.fluid_inputs[0].amount, 150);
        assert_eq!(recipe.fluid_outputs.len(), 1);
        assert_eq!(recipe.fluid_outputs[0].fluid, COMPOSTED_MANURE);
        assert_eq!(recipe.fluid_outputs[0].amount, 200);
        assert!(recipe.item_outputs.is_empty(), "the jar row gives no item");
        assert_eq!(composter_recipe_id(recipe.id), Some(recipe.id));
    }

    #[test]
    fn the_generated_amount_follows_the_upstream_formula() {
        assert_eq!(compost_amount_needed(0.30), 13);
        assert_eq!(compost_amount_needed(0.50), 8);
        assert_eq!(compost_amount_needed(0.65), 6);
        assert_eq!(compost_amount_needed(0.85), 4);
        assert_eq!(compost_amount_needed(1.00), 4);
        assert_eq!(GENERATED_COMPOST.len(), 122);
        let cake = GENERATED_COMPOST
            .iter()
            .find(|row| row.item == "minecraft:cake")
            .expect("cake is compostable");
        assert_eq!(cake.amount, 4);
        let seeds = GENERATED_COMPOST
            .iter()
            .find(|row| row.item == "minecraft:wheat_seeds")
            .expect("wheat seeds are compostable");
        assert_eq!(seeds.amount, 13);
        assert_eq!(
            composter_recipe_id(cake.id),
            Some("extended_industrialization:composter/generated/minecraft/cake_to_bonemeal")
        );
    }

    #[test]
    fn the_electric_composter_makes_composted_manure_for_400_eu() {
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(BONE_MEAL), 1)
            .with_input(ItemSpec::plain(MULCH), 1)
            .with_fluid(0, MANURE, 150);
        let mut machine = Composter::new(ComposterTier::Electric);
        assert_eq!(machine.insert_fe(4_000), 4_000);
        let done = run_composter(&mut machine, &mut bench, 200);
        assert_eq!(done, Some(COMPOSTED_MANURE_RECIPE.id));
        assert_eq!(bench.count(&ItemSpec::plain(BONE_MEAL)), 0);
        assert_eq!(bench.count(&ItemSpec::plain(MULCH)), 0);
        assert_eq!(bench.fluid(0, MANURE), 0, "150 mB of manure consumed");
        assert_eq!(
            bench.fluid(1, COMPOSTED_MANURE),
            200,
            "200 mB of composted manure out"
        );
        assert_eq!(machine.energy, 0, "exactly 400 EU spent");
        assert_eq!(bench.output_count(ItemSpec::plain(BONE_MEAL)), 0);
    }

    #[test]
    fn the_bronze_composter_cannot_run_the_eu4_manager_recipe() {
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(BONE_MEAL), 1)
            .with_input(ItemSpec::plain(MULCH), 1)
            .with_fluid(0, STEAM, 400)
            .with_fluid(1, MANURE, 150);
        let mut machine = Composter::new(ComposterTier::Bronze);
        assert_eq!(run_composter(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.fluid(0, STEAM), 400, "no steam spent");
        assert_eq!(bench.fluid(1, MANURE), 150);
        assert_eq!(bench.count(&ItemSpec::plain(BONE_MEAL)), 1);
    }

    #[test]
    fn the_steel_composter_makes_composted_manure_paying_steam() {
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(BONE_MEAL), 1)
            .with_input(ItemSpec::plain(MULCH), 1)
            .with_fluid(0, STEAM, 400)
            .with_fluid(1, MANURE, 150);
        let mut machine = Composter::new(ComposterTier::Steel);
        let done = run_composter(&mut machine, &mut bench, 300);
        assert_eq!(done, Some(COMPOSTED_MANURE_RECIPE.id));
        assert_eq!(bench.fluid(0, STEAM), 0, "400 mB of steam paid");
        assert_eq!(bench.fluid(1, MANURE), 0);
        assert_eq!(bench.fluid(2, COMPOSTED_MANURE), 200);
    }

    #[test]
    fn the_steel_canning_tier_is_the_jars_steel_numbers() {
        assert_eq!(
            STEEL_CANNING_ID,
            "extended_industrialization:steel_canning_machine"
        );
        assert_eq!(STEEL_CANNING_TANK_CAPACITIES, &[4_000, 16_000, 16_000]);
        assert_eq!(STEEL_CANNING_STEAM_TANK, 0);
        assert_eq!(STEEL_CANNING_IN_TANK, 1);
        assert_eq!(STEEL_CANNING_OUT_TANK, 2);
        assert_eq!((STEEL_CANNING_BASE_EU, STEEL_CANNING_MAX_EU), (4, 4));
        assert!(SteelCanning::is_machine(STEEL_CANNING_ID));
        assert!(!SteelCanning::is_machine(MACHINE_ID));
    }

    #[test]
    fn a_steamless_steel_canning_machine_runs_nothing() {
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(STEEL_CANNING_IN_TANK, WATER, 350);
        let mut machine = SteelCanning::new();
        let done = run_steel_canning(&mut machine, &mut bench, 40);
        assert_eq!(done, None);
        assert_eq!(bench.fluid(STEEL_CANNING_STEAM_TANK, STEAM), 0);
        assert_eq!(bench.fluid(STEEL_CANNING_IN_TANK, WATER), 350);
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 1);
        assert_eq!(machine.status().active, None);
    }

    #[test]
    fn the_steel_canning_machine_fills_a_water_bottle_paying_200_mb_of_steam() {
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
            .with_fluid(STEEL_CANNING_STEAM_TANK, STEAM, 200)
            .with_fluid(STEEL_CANNING_IN_TANK, WATER, 350);
        let mut machine = SteelCanning::new();
        let done = run_steel_canning(&mut machine, &mut bench, 300);
        assert_eq!(
            done,
            Some("extended_industrialization:canning_machine/filling/minecraft/water_bottle")
        );
        assert_eq!(
            bench.fluid(STEEL_CANNING_STEAM_TANK, STEAM),
            0,
            "exactly 200 mB of steam paid"
        );
        assert_eq!(bench.fluid(STEEL_CANNING_IN_TANK, WATER), 0);
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 0);
        assert_eq!(
            bench.output_count(ItemSpec::potion(WATER_POTION)),
            1,
            "one water bottle in the output slots"
        );
    }

    #[test]
    fn the_generated_recipe_makes_bone_meal_on_the_bronze_composter() {
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:cake"), 4)
            .with_fluid(0, STEAM, 200);
        let mut machine = Composter::new(ComposterTier::Bronze);
        let done = run_composter(&mut machine, &mut bench, 300);
        assert_eq!(
            done,
            Some("extended_industrialization:composter/generated/minecraft/cake_to_bonemeal")
        );
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:cake")), 0);
        assert_eq!(
            bench.output_count(ItemSpec::plain(BONE_MEAL)),
            2,
            "two bone meal in the output slots"
        );
        assert_eq!(bench.fluid(0, STEAM), 0, "200 mB of steam paid");
    }

    #[test]
    fn a_composter_without_energy_or_inputs_runs_nothing() {
        // No FE: the cake stays.
        let mut bench = Bench::new().with_input(ItemSpec::plain("minecraft:cake"), 4);
        let mut machine = Composter::new(ComposterTier::Electric);
        assert_eq!(run_composter(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:cake")), 4);
        // No steam: the cake stays.
        let mut bench = Bench::new().with_input(ItemSpec::plain("minecraft:cake"), 4);
        let mut machine = Composter::new(ComposterTier::Bronze);
        assert_eq!(run_composter(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:cake")), 4);
        // A non-compostable item starts nothing even powered.
        let mut bench = Bench::new().with_input(ItemSpec::plain("minecraft:stone"), 64);
        let mut machine = Composter::new(ComposterTier::Electric);
        machine.insert_fe(32_000);
        assert_eq!(run_composter(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:stone")), 64);
        assert_eq!(machine.energy, 32_000);
    }

    // --- Slice 9: the brewery --------------------------------------------------

    /// Ticks a brewery until it crafts or the budget runs out.
    fn run_brewery(
        machine: &mut Brewery,
        bench: &mut Bench,
        budget: usize,
    ) -> Option<&'static str> {
        for _ in 0..budget {
            let tick = machine.tick(bench);
            if let Some(done) = tick.crafted {
                return Some(done);
            }
        }
        None
    }

    /// Four water bottles and one nether wart beside `essence_mb` of blazing essence.
    fn water_and_wart(essence_mb: i32) -> Bench {
        Bench::new()
            .with_input(
                ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
                4,
            )
            .with_input(ItemSpec::plain("minecraft:nether_wart"), 1)
            .with_fluid(0, BLAZING_ESSENCE, essence_mb)
    }

    #[test]
    fn the_brewery_tiers_are_the_jars_two_with_their_rates() {
        assert_eq!(BreweryTier::ALL.len(), 2);
        let steel = BreweryTier::Steel;
        assert_eq!(steel.id(), "extended_industrialization:steel_brewery");
        assert_eq!((steel.base_eu(), steel.max_eu()), (4, 4));
        assert_eq!(steel.steam_capacity_mb(), 4_000);
        assert_eq!(steel.in_tank(), 1);
        let electric = BreweryTier::Electric;
        assert_eq!(electric.id(), "extended_industrialization:electric_brewery");
        assert_eq!((electric.base_eu(), electric.max_eu()), (8, 32));
        assert_eq!(electric.steam_capacity_mb(), 0);
        assert_eq!(electric.capacity_fe(), CAPACITY_FE);
        assert_eq!(electric.in_tank(), 0);
        assert_eq!(
            BreweryTier::from_id("extended_industrialization:steel_brewery"),
            Some(steel)
        );
        assert_eq!(BreweryTier::from_id(MACHINE_ID), None);
    }

    #[test]
    fn the_generated_brewery_table_holds_the_vanilla_brewing_graph() {
        assert_eq!(GENERATED_BREWERY.len(), 279);
        assert_eq!((BREWERY_EU, BREWERY_DURATION), (4, 100));
        assert_eq!(BREWERY_INPUT_COUNT, 4);
        assert_eq!(BREWERY_OUTPUT_COUNT, 4);
        assert_eq!(BREWERY_ESSENCE_MB, 1);
        let row = GENERATED_BREWERY
            .iter()
            .find(|row| {
                row.id
                    == "extended_industrialization:brewery/generated/minecraft/potion_water_nether_wart"
            })
            .expect("water + nether wart brews awkward");
        assert_eq!(
            row.id,
            "extended_industrialization:brewery/generated/minecraft/potion_water_nether_wart"
        );
        assert_eq!(
            row.input,
            ItemSpec::with_potion("minecraft:potion", "minecraft:water")
        );
        assert_eq!(
            row.output,
            ItemSpec::with_potion("minecraft:potion", "minecraft:awkward")
        );
        assert_eq!(brewery_recipe_id(row.id), Some(row.id));
    }

    #[test]
    fn the_electric_brewery_brews_four_awkward_potions_for_400_eu() {
        let mut bench = water_and_wart(10);
        let mut machine = Brewery::new(BreweryTier::Electric);
        assert_eq!(machine.insert_fe(4_000), 4_000);
        let done = run_brewery(&mut machine, &mut bench, 200);
        assert_eq!(
            done,
            Some("extended_industrialization:brewery/generated/minecraft/potion_water_nether_wart")
        );
        assert_eq!(
            bench.count(&ItemSpec::with_potion(
                "minecraft:potion",
                "minecraft:water"
            )),
            0,
            "the four water bottles are consumed"
        );
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:nether_wart")), 0);
        assert_eq!(
            bench.fluid(0, BLAZING_ESSENCE),
            9,
            "exactly 1 mB of blazing essence is consumed"
        );
        assert_eq!(
            bench.output_count(ItemSpec::with_potion(
                "minecraft:potion",
                "minecraft:awkward"
            )),
            4,
            "exactly four potions come out"
        );
        assert_eq!(machine.energy, 0, "exactly 400 EU spent");
    }

    #[test]
    fn the_steel_brewery_brews_paying_steam() {
        let mut bench = Bench::new()
            .with_input(
                ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
                4,
            )
            .with_input(ItemSpec::plain("minecraft:nether_wart"), 1)
            .with_fluid(0, STEAM, 400)
            .with_fluid(1, BLAZING_ESSENCE, 10);
        let mut machine = Brewery::new(BreweryTier::Steel);
        let done = run_brewery(&mut machine, &mut bench, 300);
        assert_eq!(
            done,
            Some("extended_industrialization:brewery/generated/minecraft/potion_water_nether_wart")
        );
        assert_eq!(bench.fluid(0, STEAM), 0, "400 mB of steam paid");
        assert_eq!(bench.fluid(1, BLAZING_ESSENCE), 9);
        assert_eq!(
            bench.output_count(ItemSpec::with_potion(
                "minecraft:potion",
                "minecraft:awkward"
            )),
            4
        );
    }

    #[test]
    fn a_steam_less_steel_brewery_runs_nothing() {
        let mut bench = Bench::new()
            .with_input(
                ItemSpec::with_potion("minecraft:potion", "minecraft:water"),
                4,
            )
            .with_input(ItemSpec::plain("minecraft:nether_wart"), 1)
            .with_fluid(1, BLAZING_ESSENCE, 10);
        let mut machine = Brewery::new(BreweryTier::Steel);
        assert_eq!(run_brewery(&mut machine, &mut bench, 40), None);
        assert_eq!(bench.fluid(1, BLAZING_ESSENCE), 10);
        assert_eq!(
            bench.count(&ItemSpec::with_potion(
                "minecraft:potion",
                "minecraft:water"
            )),
            4
        );
    }

    #[test]
    fn a_brewery_without_essence_or_the_right_potion_runs_nothing() {
        // No essence: the inputs stay.
        let mut bench = water_and_wart(0);
        let mut machine = Brewery::new(BreweryTier::Electric);
        machine.insert_fe(32_000);
        assert_eq!(run_brewery(&mut machine, &mut bench, 40), None);
        assert_eq!(
            bench.count(&ItemSpec::with_potion(
                "minecraft:potion",
                "minecraft:water"
            )),
            4
        );
        // An awkward potion is not a water bottle: nether wart brews nothing from it.
        let mut bench = Bench::new()
            .with_input(
                ItemSpec::with_potion("minecraft:potion", "minecraft:awkward"),
                4,
            )
            .with_input(ItemSpec::plain("minecraft:nether_wart"), 1)
            .with_fluid(0, BLAZING_ESSENCE, 10);
        let mut machine = Brewery::new(BreweryTier::Electric);
        machine.insert_fe(32_000);
        assert_eq!(run_brewery(&mut machine, &mut bench, 40), None);
        assert_eq!(machine.energy, 32_000);
    }

    /// A bench for a farmer: its shape, its steam tank, one mature tall crop to harvest
    /// (a two-high cactus column dropping two cactus), its outputs and its planting.
    #[derive(Debug, Default)]
    struct FarmerBench {
        formed: bool,
        steam: i32,
        harvests: Vec<FarmerHarvest>,
        removed: Vec<[i32; 3]>,
        outputs: Vec<(String, u32)>,
        no_room: Vec<String>,
        empty_tiles: Vec<[i32; 3]>,
        plantables: Vec<String>,
        planted: Vec<([i32; 3], String)>,
    }

    impl FarmerBench {
        fn new() -> Self {
            Self {
                formed: true,
                ..Self::default()
            }
        }

        fn with_cactus_column(mut self) -> Self {
            self.harvests.push(FarmerHarvest {
                blocks: vec![[3, 100, -3], [3, 101, -3]],
                drops: vec![("minecraft:cactus".to_owned(), 2)],
            });
            self
        }
    }

    impl FarmerPorts for FarmerBench {
        fn formed(&self) -> bool {
            self.formed
        }

        fn take_steam(&mut self, amount: i32) -> i32 {
            let taken = amount.max(0).min(self.steam);
            self.steam -= taken;
            taken
        }

        fn mature_crop(&mut self) -> Option<FarmerHarvest> {
            self.harvests.first().cloned()
        }

        fn remove_block(&mut self, pos: [i32; 3]) {
            self.removed.push(pos);
            if let Some(crop) = self.harvests.first()
                && crop.blocks.contains(&pos)
            {
                self.harvests.remove(0);
            }
        }

        fn output_room(&self, item: &str, _count: u32) -> bool {
            !self.no_room.iter().any(|held| held == item)
        }

        fn put_item(&mut self, item: &str, count: u32) -> u32 {
            if self.no_room.iter().any(|held| held == item) {
                return count;
            }
            self.outputs.push((item.to_owned(), count));
            0
        }

        fn plantables(&self) -> Vec<String> {
            self.plantables.clone()
        }

        fn take_plantable(&mut self, item: &str) -> bool {
            if let Some(position) = self.plantables.iter().position(|held| held == item) {
                self.plantables.remove(position);
                true
            } else {
                false
            }
        }

        fn empty_tiles(&self) -> Vec<[i32; 3]> {
            self.empty_tiles.clone()
        }

        fn try_plant(&mut self, pos: [i32; 3], item: &str) -> bool {
            self.planted.push((pos, item.to_owned()));
            true
        }
    }

    #[test]
    fn the_farmer_tiers_are_the_jars_two_with_their_numbers() {
        // EIMachines.java:130-137 and the two block entities: steam pays 32 EU/t of steam
        // (FarmerBlockEntity baseEuCost 32) and harvests every 2*20 ticks (SteamFarmer
        // PROCESS_RATES HARVESTING (1, 2*20)) and plants every 10; electric pays 64 EU/t
        // (baseEuCost 64) and harvests and plants every 5 (ElectricFarmerBlockEntity
        // PROCESS_RATES HARVESTING (Integer.MAX_VALUE, 5), PLANTING (1, 5)). The guide says
        // it plainly: 32 EU/t steam, 64 EU/t electric.
        assert_eq!(
            FarmerTier::Steam.id(),
            "extended_industrialization:steam_farmer"
        );
        assert_eq!(
            FarmerTier::Electric.id(),
            "extended_industrialization:electric_farmer"
        );
        assert_eq!(FarmerTier::Steam.eu_per_tick(), 32);
        assert_eq!(FarmerTier::Electric.eu_per_tick(), 64);
        assert_eq!(FarmerTier::Steam.harvest_interval(), 40);
        assert_eq!(FarmerTier::Electric.harvest_interval(), 5);
        assert_eq!(FarmerTier::Steam.planting_interval(), 10);
        assert_eq!(FarmerTier::Electric.planting_interval(), 5);
        assert_eq!(FarmerTier::Steam.harvest_cycle_eu(), 1280);
        assert_eq!(FarmerTier::Electric.harvest_cycle_eu(), 320);
        assert_eq!(
            FarmerTier::Steam.base_block(),
            "extended_industrialization:bronze_plated_bricks"
        );
        assert_eq!(
            FarmerTier::Steam.pipe_block(),
            "extended_industrialization:bronze_machine_casing_pipe"
        );
        assert_eq!(
            FarmerTier::Electric.base_block(),
            "extended_industrialization:steel_machine_casing"
        );
        assert_eq!(
            FarmerTier::Electric.pipe_block(),
            "extended_industrialization:steel_machine_casing_pipe"
        );
        assert_eq!(FarmerTier::Steam.shape_count(), 2);
        assert_eq!(FarmerTier::Electric.shape_count(), 4);
        assert_eq!(FarmerTier::Steam.tank_capacities(), &[16_000, 16_000][..]);
        assert_eq!(FarmerTier::Electric.tank_capacities(), &[16_000][..]);
        assert_eq!(
            FarmerTier::from_id(FarmerTier::Steam.id()),
            Some(FarmerTier::Steam)
        );
        assert_eq!(
            FarmerTier::from_id(FarmerTier::Electric.id()),
            Some(FarmerTier::Electric)
        );
        assert_eq!(
            FarmerTier::from_id("extended_industrialization:brewery"),
            None
        );
    }

    #[test]
    fn the_farmer_shapes_are_the_jars_tower_over_a_dirt_disc() {
        // FarmerBlockEntity.ShapeWrapper.complete(): height = size + 4; the top, second and
        // bottom 3x3 layers are the base casing, every layer between is the pipe casing with
        // hatches allowed and the centre filled with pipe; the dirt disc at y=-1 has radius
        // 4.5 + 2*size (distance squared strictly below the truncated square), skipping the
        // 3x3 the tower stands on.
        for (tier, size, dirt, pipe_layers) in [
            (FarmerTier::Steam, 0, 52, 1),
            (FarmerTier::Steam, 1, 128, 2),
            (FarmerTier::Electric, 0, 52, 1),
            (FarmerTier::Electric, 3, 340, 4),
        ] {
            let shape = farmer_shape(tier, size);
            let base = shape.iter().filter(|m| m.role == FarmerRole::Base).count();
            let pipe = shape.iter().filter(|m| m.role == FarmerRole::Pipe).count();
            let dirt_count = shape.iter().filter(|m| m.role == FarmerRole::Dirt).count();
            assert_eq!(base, 26, "{tier:?} shape {size}: base casing blocks");
            assert_eq!(pipe, 9 * pipe_layers, "{tier:?} shape {size}: pipe blocks");
            assert_eq!(dirt_count, dirt, "{tier:?} shape {size}: dirt disc");
            assert_eq!(farmer_dirt_offsets(tier, size).len(), dirt);
            assert!(
                !shape.iter().any(|m| m.offset == [0, 0, 0]),
                "the controller's own cell is not a member"
            );
        }
        // The smallest disc's first tiles, in upstream's x-then-z order.
        assert_eq!(
            farmer_dirt_offsets(FarmerTier::Steam, 0)[..3],
            [[-4, -1, 0], [-4, -1, 1], [-4, -1, 2]]
        );
    }

    #[test]
    fn the_farmer_template_rotates_as_mi_s_shape_matcher_does() {
        // ShapeMatcher.toWorldPos: north (-x,y,z), south (x,y,-z), east (-z,y,-x), else (west) (z,y,x).
        let controller = [10, 104, 10];
        let offset = [2, -1, 3];
        assert_eq!(farmer_to_world(controller, "north", offset), [8, 103, 13]);
        assert_eq!(farmer_to_world(controller, "south", offset), [12, 103, 7]);
        assert_eq!(farmer_to_world(controller, "east", offset), [7, 103, 8]);
        assert_eq!(farmer_to_world(controller, "west", offset), [13, 103, 12]);
    }

    #[test]
    fn a_complete_farmer_shape_matches_and_a_wrong_block_breaks_it() {
        use std::collections::HashMap;
        let controller = [0, 104, 0];
        let build = |tier: FarmerTier, facing: &str| {
            let mut world: HashMap<[i32; 3], String> = HashMap::new();
            for member in farmer_shape(tier, 0) {
                let id = match member.role {
                    FarmerRole::Base => tier.base_block(),
                    FarmerRole::Pipe => tier.pipe_block(),
                    FarmerRole::Dirt => "minecraft:dirt",
                };
                world.insert(
                    farmer_to_world(controller, facing, member.offset),
                    id.to_owned(),
                );
            }
            world
        };
        let world = build(FarmerTier::Steam, "south");
        fn at<'w>(
            world: &'w HashMap<[i32; 3], String>,
        ) -> impl Fn([i32; 3]) -> Option<String> + 'w {
            move |pos: [i32; 3]| world.get(&pos).cloned()
        }
        // The centre pipe block, south facing: template (0,-2,1) -> world (0,-2,-1) from the
        // controller, and it is pipe casing.
        assert_eq!(
            world.get(&[0, 102, -1]).map(String::as_str),
            Some(FarmerTier::Steam.pipe_block())
        );
        assert!(farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "south",
            controller,
            &at(&world)
        ));
        // The same blocks read facing north do not match: the disc lies the other way.
        assert!(!farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "north",
            controller,
            &at(&world)
        ));
        // One wrong casing block breaks the shape.
        let mut wrong = world.clone();
        wrong.insert([1, 104, 0], "minecraft:stone".to_owned());
        assert!(!farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "south",
            controller,
            &at(&wrong)
        ));
        // A missing pipe block breaks it (the mis-shaped control).
        let mut missing = world;
        missing.remove(&[0, 102, -1]);
        assert!(!farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "south",
            controller,
            &at(&missing)
        ));
        // A farmer-dirt substitute (grass block, in the jar's farmer_dirt tag) still matches.
        let mut grass = build(FarmerTier::Steam, "south");
        grass.insert([-4, 103, 0], "minecraft:grass_block".to_owned());
        assert!(farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "south",
            controller,
            &at(&grass)
        ));
    }

    #[test]
    fn the_harvestable_kinds_are_the_jars_data_map_and_the_bush_crops() {
        // FarmerSimpleTallCropSize (the jar's data map): cactus and sugar cane, max height 3.
        // BushBlockHarvestable: a BushBlock crop at its maximum age.
        assert_eq!(
            farmer_harvestable("minecraft:cactus", None),
            Some(FarmerHarvestKind::Tall { max_height: 3 })
        );
        assert_eq!(
            farmer_harvestable("minecraft:sugar_cane", Some(0)),
            Some(FarmerHarvestKind::Tall { max_height: 3 })
        );
        assert_eq!(
            farmer_harvestable("minecraft:wheat", Some(7)),
            Some(FarmerHarvestKind::Bush)
        );
        assert_eq!(farmer_harvestable("minecraft:wheat", Some(6)), None);
        assert_eq!(
            farmer_harvestable("minecraft:nether_wart", Some(3)),
            Some(FarmerHarvestKind::Bush)
        );
        assert_eq!(farmer_harvestable("minecraft:stone", None), None);
    }

    #[test]
    fn the_steam_farmer_spends_1280_mb_of_steam_to_harvest_one_cactus_column() {
        // 32 mB of steam a tick (32 EU) for 40 ticks deposits the column's two cactus on
        // tick 40 and spends the tank to zero; before that tick nothing is harvested.
        let mut bench = FarmerBench::new().with_cactus_column();
        bench.steam = 1280;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        for _ in 0..39 {
            farmer.tick(&mut bench);
        }
        assert_eq!(bench.steam, 32, "39 ticks at 32 mB of steam");
        assert!(bench.outputs.is_empty(), "nothing harvested before tick 40");
        assert_eq!(farmer.process_ticks, 39);
        let tick = farmer.tick(&mut bench);
        assert!(tick.harvested);
        assert_eq!(tick.steam_used_mb, 32);
        assert_eq!(bench.steam, 0);
        assert_eq!(
            bench.outputs,
            vec![("minecraft:cactus".to_owned(), 2)],
            "two cactus blocks, one drop each"
        );
        assert_eq!(bench.removed, vec![[3, 100, -3], [3, 101, -3]]);
        assert_eq!(farmer.process_ticks, 40);
        // With an empty tank the farmer neither spends nor advances its process tick.
        farmer.tick(&mut bench);
        assert_eq!(farmer.process_ticks, 40);
    }

    #[test]
    fn the_electric_farmer_spends_320_eu_in_5_ticks_and_harvests_every_column() {
        // 64 EU a tick (640 FE); the electric harvesting rate's max operations is
        // Integer.MAX_VALUE, so one interval tick harvests every mature column it finds.
        let mut bench = FarmerBench::new().with_cactus_column();
        bench.harvests.push(FarmerHarvest {
            blocks: vec![[5, 100, -3]],
            drops: vec![("minecraft:cactus".to_owned(), 1)],
        });
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 3200, 0);
        for _ in 0..4 {
            farmer.tick(&mut bench);
        }
        assert!(bench.outputs.is_empty());
        assert_eq!(farmer.energy, 640);
        let tick = farmer.tick(&mut bench);
        assert!(tick.harvested);
        assert_eq!(tick.energy_used_eu, 64);
        assert_eq!(farmer.energy, 0, "exactly 320 EU spent");
        assert_eq!(bench.outputs.len(), 2, "both columns in one interval tick");
        assert_eq!(bench.removed.len(), 3);
    }

    #[test]
    fn an_unformed_or_unpowered_farmer_spends_nothing_and_advances_nothing() {
        let mut bench = FarmerBench::new().with_cactus_column();
        bench.formed = false;
        bench.steam = 1280;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 7);
        for _ in 0..40 {
            farmer.tick(&mut bench);
        }
        assert_eq!(bench.steam, 1280, "a mis-shaped farmer spends no steam");
        assert!(bench.outputs.is_empty());
        assert_eq!(
            farmer.process_ticks, 7,
            "process tick stands while unformed"
        );
        // Formed but steam-less: same standstill.
        bench.formed = true;
        bench.steam = 0;
        for _ in 0..40 {
            farmer.tick(&mut bench);
        }
        assert_eq!(farmer.process_ticks, 7);
        assert!(bench.outputs.is_empty());
    }

    #[test]
    fn a_farmer_with_full_outputs_harvests_nothing_but_still_spends() {
        // HarvestingFarmerTask simulates the insert first: a crop whose drops do not fit a
        // non-voidable output is left standing (and the tick's EU is spent regardless).
        let mut bench = FarmerBench::new().with_cactus_column();
        bench.no_room.push("minecraft:cactus".to_owned());
        bench.steam = 1280;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        for _ in 0..40 {
            farmer.tick(&mut bench);
        }
        assert_eq!(bench.steam, 0, "the EU is spent either way");
        assert!(bench.removed.is_empty(), "the crop was not broken");
        assert_eq!(bench.harvests.len(), 1);
    }

    #[test]
    fn a_voidable_drop_is_discarded_when_the_outputs_are_full() {
        // EITags farmer_voidable: sticks and apples have low priority; with no room for the
        // stick the cactus still goes out and the crop is harvested.
        let mut bench = FarmerBench::new();
        bench.harvests.push(FarmerHarvest {
            blocks: vec![[3, 100, -3]],
            drops: vec![
                ("minecraft:stick".to_owned(), 1),
                ("minecraft:cactus".to_owned(), 1),
            ],
        });
        bench.no_room.push("minecraft:stick".to_owned());
        bench.steam = 1280;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        for _ in 0..40 {
            farmer.tick(&mut bench);
        }
        assert_eq!(
            bench.outputs,
            vec![("minecraft:cactus".to_owned(), 1)],
            "the stick was discarded, the cactus kept"
        );
        assert_eq!(bench.removed, vec![[3, 100, -3]]);
    }

    #[test]
    fn the_farmer_plants_on_its_planting_interval_from_its_inputs() {
        // Steam planting: every 10 ticks (1 operation) at 32 EU/t; the planted item is
        // taken from the input slots when it goes in.
        let mut bench = FarmerBench::new();
        bench.empty_tiles = vec![[-4, 104, 0]];
        bench.plantables = vec!["minecraft:cactus".to_owned()];
        bench.steam = 1280;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        for _ in 0..9 {
            farmer.tick(&mut bench);
        }
        assert!(bench.planted.is_empty(), "nothing planted before tick 10");
        farmer.tick(&mut bench);
        assert_eq!(
            bench.planted,
            vec![([-4, 104, 0], "minecraft:cactus".to_owned())]
        );
        assert!(
            bench.plantables.is_empty(),
            "the cactus came out of the inputs"
        );
        assert_eq!(bench.steam, 1280 - 320, "10 ticks at 32 mB of steam");
    }

    #[test]
    fn the_batch_tiers_are_the_jars_four_with_their_batching_config() {
        // `EIMachines.java:145-210` + `EIConfig.java` BatchingMachines defaults: batch
        // sizes 8/8/16, EU percentage 0.75 on every multiplied machine; the electric
        // furnace's batch comes from its coil tier (cupronickel 16, kanthal 32).
        assert_eq!(
            BatchTier::SteamFurnace.id(),
            "extended_industrialization:large_steam_furnace"
        );
        assert_eq!(
            BatchTier::ElectricFurnace.id(),
            "extended_industrialization:large_electric_furnace"
        );
        assert_eq!(
            BatchTier::SteamMacerator.id(),
            "extended_industrialization:large_steam_macerator"
        );
        assert_eq!(
            BatchTier::ElectricMacerator.id(),
            "extended_industrialization:large_electric_macerator"
        );
        for tier in BatchTier::ALL {
            assert_eq!(batch_transform(400, 1), 300, "400 EU at 75%");
            assert!((batch_eu_percent() - 0.75).abs() < f32::EPSILON);
            let _ = tier;
        }
        assert_eq!(BatchTier::SteamFurnace.max_multiplier(0), 8);
        assert_eq!(BatchTier::SteamMacerator.max_multiplier(0), 8);
        assert_eq!(BatchTier::ElectricMacerator.max_multiplier(0), 16);
        assert_eq!(BatchTier::ElectricFurnace.max_multiplier(0), 16);
        assert_eq!(BatchTier::ElectricFurnace.max_multiplier(1), 32);
        assert_eq!(BatchTier::ElectricFurnace.shape_count(), 2);
        assert_eq!(BatchTier::SteamFurnace.shape_count(), 1);
        assert!(BatchTier::SteamFurnace.is_steam());
        assert!(BatchTier::SteamMacerator.is_steam());
        assert!(!BatchTier::ElectricFurnace.is_steam());
        assert!(!BatchTier::ElectricMacerator.is_steam());
        assert_eq!(BatchTier::SteamFurnace.base_eu(), 2);
        assert_eq!(BatchTier::SteamFurnace.max_eu(), 2);
        assert_eq!(BatchTier::ElectricMacerator.base_eu(), BASE_EU);
        assert_eq!(BatchTier::ElectricMacerator.max_eu(), MAX_EU);
        assert_eq!(BatchTier::SteamFurnace.tank_capacities(), &[16_000][..]);
        assert!(BatchTier::ElectricFurnace.tank_capacities().is_empty());
        assert_eq!(
            BatchTier::from_id(BatchTier::ElectricFurnace.id()),
            Some(BatchTier::ElectricFurnace)
        );
        assert_eq!(
            BatchTier::from_id("extended_industrialization:steam_farmer"),
            None
        );
    }

    #[test]
    fn the_batch_shapes_are_the_jars_three_layers() {
        // `ShapeTemplate.Builder.add3by3` layers over the controller at (0,0,0): 25 members
        // (9+7+9 on the roofed/steam shapes; the electric furnace's coil layer is hollow).
        for tier in BatchTier::ALL {
            for shape in 0..tier.shape_count() {
                let members = batch_shape(tier, shape);
                assert_eq!(members.len(), 25, "{tier:?} shape {shape}");
                assert!(members.iter().all(|m| m.offset != [0, 0, 0]));
            }
        }
        let steam_furnace = batch_shape(BatchTier::SteamFurnace, 0);
        assert_eq!(
            steam_furnace
                .iter()
                .filter(|m| m.offset[1] == -1
                    && m.block == "extended_industrialization:fire_clay_bricks")
                .count(),
            9
        );
        assert_eq!(
            steam_furnace
                .iter()
                .filter(|m| m.offset == [0, 0, 1])
                .count(),
            0,
            "hollow centre at the controller layer"
        );
        assert_eq!(
            steam_furnace
                .iter()
                .filter(|m| m.offset == [0, -1, 1])
                .count(),
            1,
            "fire-clay centre filled below"
        );
        let electric_furnace = batch_shape(BatchTier::ElectricFurnace, 1);
        assert_eq!(
            electric_furnace
                .iter()
                .filter(|m| m.block == "extended_industrialization:kanthal_coil")
                .count(),
            8
        );
        assert_eq!(
            batch_shape(BatchTier::ElectricFurnace, 0)
                .iter()
                .filter(|m| m.block == "extended_industrialization:cupronickel_coil")
                .count(),
            8
        );
        // A built shape matches facing south and north; one wrong block breaks it, and the
        // kanthal shape does not match the cupronickel index.
        let build = |tier: BatchTier, shape: usize, facing: &str| {
            let controller = [10, 100, 10];
            let mut world = std::collections::HashMap::new();
            for member in batch_shape(tier, shape) {
                let pos = farmer_to_world(controller, facing, member.offset);
                world.insert(pos, member.block.to_owned());
            }
            world
        };
        for facing in ["south", "north", "east", "west"] {
            let world = build(BatchTier::SteamFurnace, 0, facing);
            let at = |pos: [i32; 3]| world.get(&pos).cloned();
            assert!(
                batch_shape_matches(BatchTier::SteamFurnace, 0, facing, [10, 100, 10], &at),
                "facing {facing}"
            );
            assert_eq!(
                batch_formed_shape(BatchTier::SteamFurnace, facing, [10, 100, 10], &at),
                Some(0)
            );
        }
        let mut world = build(BatchTier::ElectricFurnace, 1, "south");
        {
            let at = |pos: [i32; 3]| world.get(&pos).cloned();
            assert_eq!(
                batch_formed_shape(BatchTier::ElectricFurnace, "south", [10, 100, 10], &at),
                Some(1)
            );
            assert!(!batch_shape_matches(
                BatchTier::ElectricFurnace,
                0,
                "south",
                [10, 100, 10],
                &at
            ));
        }
        let wrong = farmer_to_world([10, 100, 10], "south", [1, 1, 2]);
        world.insert(wrong, "minecraft:stone".to_owned());
        let at = |pos: [i32; 3]| world.get(&pos).cloned();
        assert_eq!(
            batch_formed_shape(BatchTier::ElectricFurnace, "south", [10, 100, 10], &at),
            None
        );
    }

    #[test]
    fn the_steam_furnace_batches_eight_cobblestone_for_2400_mb_of_steam() {
        // One smelting run: 2 EU x 200 ticks = 400 EU; batch 8 at 75% = 2,400 mB of steam,
        // 8 cobblestone out, inputs consumed.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:cobblestone"), 8)
            .with_fluid(0, STEAM, 2400);
        let mut machine = BatchMachine::from_saved(BatchTier::SteamFurnace, &BatchSaved::default());
        let mut crafted = None;
        for _ in 0..2000 {
            let tick = machine.tick(&mut bench, Some(0));
            if tick.crafted.is_some() {
                crafted = tick.crafted;
                break;
            }
        }
        assert!(crafted.is_some(), "the batch finished");
        assert_eq!(machine.multiplier, 8);
        assert_eq!(
            bench.fluid(0, STEAM),
            0,
            "exactly one batch cycle's steam spent"
        );
        assert_eq!(bench.output_count(ItemSpec::plain("minecraft:stone")), 8);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:cobblestone")), 0);
        // The readout after a reload still names the finished run's batch.
        let reloaded = BatchMachine::from_saved(BatchTier::SteamFurnace, &machine.saved());
        assert_eq!(reloaded.multiplier, 8);
    }

    #[test]
    fn the_batch_multiplier_is_capped_by_inputs_and_output_room() {
        // 3 cobblestone in: batch 3, total 400 x 3 x 75% = 900 mB.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:cobblestone"), 3)
            .with_fluid(0, STEAM, 900);
        let mut machine = BatchMachine::from_saved(BatchTier::SteamFurnace, &BatchSaved::default());
        machine.tick(&mut bench, Some(0));
        assert_eq!(machine.multiplier, 3);
        assert_eq!(machine.recipe_energy, 900);
        // Full outputs: no start at all.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:cobblestone"), 8)
            .with_fluid(0, STEAM, 2400)
            .with_output_full(ItemSpec::plain("minecraft:stone"), 64);
        let mut machine = BatchMachine::from_saved(BatchTier::SteamFurnace, &BatchSaved::default());
        for _ in 0..10 {
            machine.tick(&mut bench, Some(0));
        }
        assert_eq!(machine.active, None);
        assert_eq!(bench.fluid(0, STEAM), 2400);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:cobblestone")), 8);
    }

    #[test]
    fn the_electric_macerator_batches_sixteen_stone_for_2400_eu() {
        // 2 EU x 100 = 200 EU a run; batch 16 at 75% = 2,400 EU = 24,000 FE, 16 cobblestone.
        let mut bench = Bench::new().with_input(ItemSpec::plain("minecraft:stone"), 16);
        let mut machine = BatchMachine::from_saved(
            BatchTier::ElectricMacerator,
            &BatchSaved {
                energy: 24_000,
                ..BatchSaved::default()
            },
        );
        let mut crafted = false;
        for _ in 0..3000 {
            if machine.tick(&mut bench, Some(0)).crafted.is_some() {
                crafted = true;
                break;
            }
        }
        assert!(crafted);
        assert_eq!(machine.multiplier, 16);
        assert_eq!(machine.energy, 0, "exactly one batch cycle's FE spent");
        assert_eq!(
            bench.output_count(ItemSpec::plain("minecraft:cobblestone")),
            16
        );
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:stone")), 0);
    }

    #[test]
    fn a_misshaped_or_unpowered_batch_machine_spends_nothing() {
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:cobblestone"), 8)
            .with_fluid(0, STEAM, 2400);
        let mut machine = BatchMachine::from_saved(BatchTier::SteamFurnace, &BatchSaved::default());
        for _ in 0..50 {
            machine.tick(&mut bench, None);
        }
        assert_eq!(machine.active, None);
        assert_eq!(bench.fluid(0, STEAM), 2400, "unformed spends no steam");
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:cobblestone")), 8);
        // Formed but steam-less: also nothing.
        let mut bench = Bench::new().with_input(ItemSpec::plain("minecraft:cobblestone"), 8);
        let mut machine = BatchMachine::from_saved(BatchTier::SteamFurnace, &BatchSaved::default());
        for _ in 0..50 {
            machine.tick(&mut bench, Some(0));
        }
        assert_eq!(machine.active, None);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:cobblestone")), 8);
    }

    #[test]
    fn the_electric_furnace_kanthal_tier_batches_thirty_two() {
        // Kanthal shape index 1: max multiplier 32; 32 raw iron start one run whose total is
        // 400 EU x 32 x 75% = 9,600 EU.
        let mut bench = Bench::new().with_input(ItemSpec::plain("minecraft:raw_iron"), 32);
        let mut machine = BatchMachine::from_saved(
            BatchTier::ElectricFurnace,
            &BatchSaved {
                energy: 32_000,
                ..BatchSaved::default()
            },
        );
        machine.tick(&mut bench, Some(1));
        assert_eq!(machine.multiplier, 32);
        assert_eq!(machine.recipe_energy, 9_600);
        assert_eq!(
            bench.count(&ItemSpec::plain("minecraft:raw_iron")),
            0,
            "inputs taken at the start"
        );
    }

    #[test]
    fn only_this_machines_block_entity_is_answered() {
        assert!(Canning::is_machine(MACHINE_ID));
        assert!(!Canning::is_machine(
            "modern_industrialization:electric_macerator"
        ));
        assert!(!Canning::is_machine(
            "extended_industrialization:electric_bending_machine"
        ));
    }

    // -- The processing array (slice 13) ------------------------------------

    #[test]
    fn the_array_shapes_are_the_jars_four_sizes() {
        // `ProcessingArrayBlockEntity` static shapes: depth 3, 5, 7, 9 (size += 2),
        // machine caps 8, 16, 32, 64 (`BASE_MACHINES 8 * MULT_MACHINES 2^i`), the
        // controller (0,0,0) removed: members per shape are depth*9 - 1.
        for (index, (members, cap)) in [(26usize, 8u32), (44, 16), (62, 32), (80, 64)]
            .into_iter()
            .enumerate()
        {
            let shape = array_shape(index);
            assert_eq!(shape.len(), members, "shape {index}");
            assert_eq!(array_machine_cap(index), cap, "shape {index}");
            assert!(shape.iter().all(|m| m.offset != [0, 0, 0]));
        }
        let small = array_shape(0);
        // The centre column behind the controller is pipe casing (the shape's centre).
        for z in 1..=2 {
            assert_eq!(
                small
                    .iter()
                    .find(|m| m.offset == [0, 0, z])
                    .map(|m| m.block),
                Some(ArrayBlock::Pipe),
                "centre z={z}"
            );
        }
        // The middle row's sides are glass (`x != 0 && y == 0`, every z): 2 per layer.
        assert_eq!(
            small
                .iter()
                .filter(|m| m.block == ArrayBlock::Glass)
                .count(),
            6
        );
        assert_eq!(
            small
                .iter()
                .find(|m| m.offset == [1, 0, 0])
                .map(|m| m.block),
            Some(ArrayBlock::Glass)
        );
        // Everything else is the clean stainless casing (hatch-flagged or not).
        assert_eq!(
            small
                .iter()
                .filter(|m| m.block == ArrayBlock::Casing)
                .count(),
            26 - 2 - 6
        );
        // `processingArrayEU` defaults to 1.0 (`EIConfig.Batch​ingMachines`): no discount.
        assert!((ARRAY_EU_PERCENT - 1.0).abs() < f32::EPSILON);
        assert_eq!(array_transform(400, 8), 3200);
        assert_eq!(array_transform(200, 1), 200);
    }

    #[test]
    fn an_array_shape_matches_block_for_block_and_glass_variants_count() {
        let block_id = |kind: ArrayBlock| match kind {
            ArrayBlock::Casing => "extended_industrialization:clean_stainless_steel_machine_casing",
            ArrayBlock::Pipe => "extended_industrialization:stainless_steel_machine_casing_pipe",
            ArrayBlock::Glass => "minecraft:glass",
        };
        for facing in ["south", "east", "north.dotdot", "west"] {
            let facing = facing.strip_suffix(".dotdot").unwrap_or(facing);
            let controller = [10, 100, 10];
            let mut world = std::collections::HashMap::new();
            for member in array_shape(0) {
                let pos = farmer_to_world(controller, facing, member.offset);
                world.insert(pos, block_id(member.block).to_owned());
            }
            let at = |pos: [i32; 3]| world.get(&pos).cloned();
            assert!(
                array_shape_matches(0, facing, controller, &at),
                "facing {facing}"
            );
            assert_eq!(array_formed_shape(facing, controller, &at), Some(0));
        }
        // A stained glass in a glass slot still completes the shape; a wrong casing breaks it.
        let controller = [10, 100, 10];
        let mut world = std::collections::HashMap::new();
        for member in array_shape(0) {
            let pos = farmer_to_world(controller, "south", member.offset);
            let id = if member.block == ArrayBlock::Glass {
                "minecraft:white_stained_glass"
            } else {
                block_id(member.block)
            };
            world.insert(pos, id.to_owned());
        }
        let at = |pos: [i32; 3]| world.get(&pos).cloned();
        assert!(array_shape_matches(0, "south", controller, &at));
        assert!(is_array_glass("minecraft:glass"));
        assert!(is_array_glass("minecraft:tinted_glass"));
        assert!(!is_array_glass("minecraft:stone"));
        let wrong = farmer_to_world(controller, "south", [1, 1, 0]);
        world.insert(wrong, "minecraft:stone".to_owned());
        let at = |pos: [i32; 3]| world.get(&pos).cloned();
        assert!(!array_shape_matches(0, "south", controller, &at));
        assert_eq!(array_formed_shape("south", controller, &at), None);
    }

    #[test]
    fn the_array_accepts_the_electric_crafting_machines_this_port_registers() {
        // Upstream's rule (`ProcessingArrayMachineSlot.isMachine`): a machine block whose block
        // entity is an `ElectricCraftingMachineBlockEntity`. Of this port's blocks that is the
        // electric canning machine, the electric composter and the electric brewery.
        assert_eq!(
            ArrayFamily::from_machine_id(MACHINE_ID),
            Some(ArrayFamily::Canning)
        );
        assert_eq!(
            ArrayFamily::from_machine_id("extended_industrialization:electric_composter"),
            Some(ArrayFamily::Composter)
        );
        assert_eq!(
            ArrayFamily::from_machine_id("extended_industrialization:electric_brewery"),
            Some(ArrayFamily::Brewery)
        );
        assert_eq!(
            ArrayFamily::Canning.recipe_type_id(),
            "extended_industrialization:canning_machine"
        );
        assert_eq!(
            ArrayFamily::Composter.recipe_type_id(),
            "extended_industrialization:composter"
        );
        assert_eq!(
            ArrayFamily::Brewery.recipe_type_id(),
            "extended_industrialization:brewery"
        );
        for rejected in [
            "extended_industrialization:processing_array",
            "extended_industrialization:lv_solar_panel",
            "extended_industrialization:bronze_solar_boiler",
            "extended_industrialization:steel_solar_boiler",
            "extended_industrialization:electric_honey_extractor",
            "extended_industrialization:steel_honey_extractor",
            "extended_industrialization:electric_waste_collector",
            "extended_industrialization:steam_farmer",
            "extended_industrialization:electric_farmer",
            "extended_industrialization:large_electric_furnace",
            "extended_industrialization:large_steam_macerator",
            "extended_industrialization:steel_canning_machine",
            "extended_industrialization:electric_bending_machine",
            "minecraft:glass_bottle",
            "minecraft:iron_block",
        ] {
            assert_eq!(
                ArrayFamily::from_machine_id(rejected),
                None,
                "{rejected} is not an accepted machine"
            );
        }
    }

    #[test]
    fn the_array_batches_canning_eight_machines_for_eight_times_the_eu() {
        // 8 canning machines in the slot (the small shape's cap): the water filling row
        // (2 EU x 100 = 200 EU) batches 8 at processingArrayEU 1.0 = 1,600 EU = 16,000 FE,
        // taking 8 bottles and 8 x 350 mB of water at once.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 8)
            .with_fluid(INPUT_TANK, WATER, 2800);
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 16_000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Canning),
        );
        let placed = Some((ArrayFamily::Canning, 8));
        let mut crafted = None;
        for _ in 0..2000 {
            let tick = machine.tick(&mut bench, Some(0), placed);
            if tick.crafted.is_some() {
                crafted = tick.crafted;
                break;
            }
        }
        assert!(crafted.is_some(), "the batch finished");
        assert_eq!(machine.multiplier, 8);
        assert_eq!(machine.recipe_energy, 1600);
        assert_eq!(machine.energy, 0, "exactly one batch cycle's FE spent");
        assert_eq!(bench.fluid(INPUT_TANK, WATER), 0);
        assert_eq!(
            bench.output_count(ItemSpec::potion(WATER_POTION)),
            8,
            "eight water bottles out"
        );
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 0);
        let reloaded = ArrayMachine::from_saved(&machine.saved(), Some(ArrayFamily::Canning));
        assert_eq!(reloaded.multiplier, 8);
    }

    #[test]
    fn one_machine_in_the_arrays_slot_caps_the_batch_at_one() {
        // `getMaxMultiplier()` is the placed machines' count: one canning machine batches one
        // run however many bottles stand in the inputs.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 8)
            .with_fluid(INPUT_TANK, WATER, 2800);
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 2000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Canning),
        );
        let tick = machine.tick(&mut bench, Some(0), Some((ArrayFamily::Canning, 1)));
        assert_eq!(machine.multiplier, 1);
        assert_eq!(machine.recipe_energy, 200, "one cycle's EU at multiplier 1");
        let mut crafted = tick.crafted;
        for _ in 0..500 {
            if crafted.is_some() {
                break;
            }
            crafted = machine
                .tick(&mut bench, Some(0), Some((ArrayFamily::Canning, 1)))
                .crafted;
        }
        assert!(crafted.is_some());
        assert_eq!(machine.energy, 0);
        assert_eq!(bench.output_count(ItemSpec::potion(WATER_POTION)), 1);
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 7);
        assert_eq!(bench.fluid(INPUT_TANK, WATER), 2450);
    }

    #[test]
    fn the_array_runs_a_composter_batch_on_the_same_surface() {
        // Two electric composters: the manager row (4 EU x 100 = 400 EU, bone meal + mulch +
        // 150 mB manure in, 200 mB composted manure out) batches 2 for 800 EU = 8,000 FE.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(BONE_MEAL), 2)
            .with_input(ItemSpec::plain(MULCH), 2)
            .with_fluid(INPUT_TANK, MANURE, 300);
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 8000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Composter),
        );
        let placed = Some((ArrayFamily::Composter, 2));
        let mut crafted = None;
        for _ in 0..2000 {
            let tick = machine.tick(&mut bench, Some(0), placed);
            if tick.crafted.is_some() {
                crafted = tick.crafted;
                break;
            }
        }
        assert!(crafted.is_some(), "the composting batch finished");
        assert_eq!(machine.multiplier, 2);
        assert_eq!(machine.energy, 0);
        assert_eq!(bench.fluid(OUTPUT_TANK, COMPOSTED_MANURE), 400);
        assert_eq!(bench.fluid(INPUT_TANK, MANURE), 0);
        assert_eq!(bench.count(&ItemSpec::plain(BONE_MEAL)), 0);
        assert_eq!(bench.count(&ItemSpec::plain(MULCH)), 0);
    }

    #[test]
    fn the_array_runs_a_brewery_batch_on_the_same_surface() {
        // One electric brewery: 4 water bottles + 1 nether wart + 1 mB of blazing essence
        // (4 EU x 100 = 400 EU = 4,000 FE) for 4 awkward potions.
        let mut bench = Bench::new()
            .with_input(ItemSpec::potion(WATER_POTION), 4)
            .with_input(ItemSpec::plain("minecraft:nether_wart"), 1)
            .with_fluid(INPUT_TANK, BLAZING_ESSENCE, 1);
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 4000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Brewery),
        );
        let placed = Some((ArrayFamily::Brewery, 1));
        let mut crafted = None;
        for _ in 0..2000 {
            let tick = machine.tick(&mut bench, Some(0), placed);
            if tick.crafted.is_some() {
                crafted = tick.crafted;
                break;
            }
        }
        assert!(crafted.is_some(), "the brewing batch finished");
        assert_eq!(machine.multiplier, 1);
        assert_eq!(machine.energy, 0);
        assert_eq!(bench.output_count(ItemSpec::potion("minecraft:awkward")), 4);
        assert_eq!(bench.fluid(INPUT_TANK, BLAZING_ESSENCE), 0);
    }

    #[test]
    fn a_misshaped_or_machineless_array_spends_nothing() {
        let bench_with_inputs = || {
            Bench::new()
                .with_input(ItemSpec::plain(GLASS_BOTTLE), 1)
                .with_fluid(INPUT_TANK, WATER, 350)
        };
        // Mis-shaped: nothing runs, nothing is spent.
        let mut bench = bench_with_inputs();
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 2000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Canning),
        );
        for _ in 0..50 {
            machine.tick(&mut bench, None, Some((ArrayFamily::Canning, 1)));
        }
        assert_eq!(machine.active, None);
        assert_eq!(machine.energy, 2000, "unformed spends no FE");
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 1);
        assert_eq!(bench.fluid(INPUT_TANK, WATER), 350);
        // Formed but no machine in the slot (the recipe type is null upstream): nothing runs.
        let mut bench = bench_with_inputs();
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 2000,
                ..ArraySaved::default()
            },
            None,
        );
        for _ in 0..50 {
            machine.tick(&mut bench, Some(0), None);
        }
        assert_eq!(machine.active, None);
        assert_eq!(machine.energy, 2000, "a machineless array spends no FE");
        // A machine of the wrong family for these inputs (a brewery wants potions, wart and
        // essence; a glass bottle and water is not its recipe): nothing runs either.
        let mut bench = bench_with_inputs();
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 2000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Brewery),
        );
        for _ in 0..50 {
            machine.tick(&mut bench, Some(0), Some((ArrayFamily::Brewery, 1)));
        }
        assert_eq!(machine.active, None);
        assert_eq!(machine.energy, 2000);
    }

    // --- Slice 14: the electric beacon ---------------------------------------

    /// A bench for the beacon: its shape and beam, the potion in its input slot, the
    /// glass bottles it puts out, and every effect application it makes.
    #[derive(Debug)]
    struct BeaconBench {
        formed: Option<usize>,
        beam: bool,
        time: i64,
        potion: Option<String>,
        bottles: i32,
        applied: Vec<(Vec<(&'static str, i32)>, i32)>,
    }

    impl BeaconBench {
        fn new(energy_potion: Option<&str>) -> Self {
            Self {
                formed: Some(0),
                beam: true,
                time: 100,
                potion: energy_potion.map(str::to_owned),
                bottles: 0,
                applied: Vec::new(),
            }
        }
    }

    impl BeaconPorts for BeaconBench {
        fn formed_index(&self) -> Option<usize> {
            self.formed
        }

        fn beam_clear(&self) -> bool {
            self.beam
        }

        fn game_time(&self) -> i64 {
            self.time
        }

        fn potion(&self) -> Option<String> {
            self.potion.clone()
        }

        fn take_potion(&mut self) {
            self.potion = None;
        }

        fn glass_room(&self) -> bool {
            true
        }

        fn put_glass_bottle(&mut self) {
            self.bottles += 1;
        }

        fn apply_effects(&mut self, effects: &[(&'static str, i32)], duration_ticks: i32) {
            self.applied.push((effects.to_vec(), duration_ticks));
        }
    }

    #[test]
    fn the_beacon_shapes_are_the_jars_pyramid() {
        // ElectricBeaconMachineBlockEntity's static builder: four shapes, layer
        // `layer` of size `index + 1` is a (2*layer+3)-wide square at y = -layer-1,
        // the bottom layer steel casing (hatch-flagged upstream), the centre column
        // pipe casing, everything else a beacon-base metal block.
        let counts: Vec<usize> = (0..BEACON_SHAPE_COUNT)
            .map(|i| beacon_shape(i).len())
            .collect();
        assert_eq!(counts, vec![34, 83, 164, 285]);
        let shape = beacon_shape(0);
        let at = |offset: [i32; 3]| {
            shape
                .iter()
                .find(|member| member.offset == offset)
                .map(|member| member.block)
        };
        assert_eq!(at([0, -1, 0]), Some(BeaconBlock::Pipe));
        assert_eq!(at([1, -1, 1]), Some(BeaconBlock::Metal));
        assert_eq!(at([-1, -1, -1]), Some(BeaconBlock::Metal));
        assert_eq!(at([0, -2, 0]), Some(BeaconBlock::Casing));
        assert_eq!(at([2, -2, -2]), Some(BeaconBlock::Casing));
        assert_eq!(at([2, -1, 0]), None, "the top layer is only 3x3");
        assert_eq!(BEACON_ID, "extended_industrialization:electric_beacon");
        assert_eq!(BEACON_BUFFER_FE, 32_000, "one LV buffer on the controller");
        assert_eq!(BEACON_EU_PER_EFFECT, 256);
    }

    #[test]
    fn a_complete_beacon_shape_matches_and_a_wrong_block_breaks_it() {
        let controller = [10, 104, 10];
        let mut world: std::collections::HashMap<[i32; 3], String> =
            std::collections::HashMap::new();
        for member in beacon_shape(0) {
            let id = match member.block {
                BeaconBlock::Casing => "extended_industrialization:steel_machine_casing",
                BeaconBlock::Pipe => "extended_industrialization:steel_machine_casing_pipe",
                BeaconBlock::Metal => "minecraft:iron_block",
            };
            let pos = [
                controller[0] + member.offset[0],
                controller[1] + member.offset[1],
                controller[2] + member.offset[2],
            ];
            world.insert(pos, id.to_owned());
        }
        let read = |pos: [i32; 3], world: &std::collections::HashMap<[i32; 3], String>| {
            world.get(&pos).cloned()
        };
        assert_eq!(
            beacon_formed_shape(controller, &|pos| read(pos, &world)),
            Some(0)
        );
        // Every beacon-base metal counts (the 26.3 `beacon_base_blocks` tag).
        world.insert([11, 103, 11], "minecraft:gold_block".to_owned());
        assert_eq!(
            beacon_formed_shape(controller, &|pos| read(pos, &world)),
            Some(0)
        );
        // One wrong block in the casing layer breaks the shape.
        world.insert([12, 102, 10], "minecraft:stone".to_owned());
        assert_eq!(
            beacon_formed_shape(controller, &|pos| read(pos, &world)),
            None
        );
        assert!(is_beacon_metal("minecraft:netherite_block"));
        assert!(!is_beacon_metal("minecraft:iron_bars"));
    }

    #[test]
    fn the_beacon_range_and_player_duration_follow_the_layers() {
        // rangeFunction (layers * 20) + 10; the applied duration (9 + layers * 2) * 20,
        // layers being the shape index + 1 (`tick` passes `getActiveShapeIndex() + 1`).
        for (index, range, duration) in [(0, 30, 220), (1, 50, 260), (2, 70, 300), (3, 90, 340)] {
            let layers = index + 1;
            assert_eq!(beacon_range(layers), range, "shape {index}");
            assert_eq!(beacon_player_duration(layers), duration, "shape {index}");
        }
        assert_eq!(BEACON_APPLY_INTERVAL_TICKS, 80, "every 4 * 20 ticks");
    }

    #[test]
    fn a_powered_beacon_consumes_one_potion_and_pays_256_eu_per_effect() {
        // One effect: 256 EU a tick. The potion is taken and a glass bottle put out on
        // the tick the run starts; the effect lands on players only on the 80-tick
        // boundary, for the layer's duration, and that tick's payment decrements the
        // remaining ticks.
        let mut bench = BeaconBench::new(Some("minecraft:swiftness"));
        let mut beacon = Beacon::from_saved(&BeaconSaved {
            energy: 2_560,
            ..BeaconSaved::default()
        });
        let tick = beacon.tick(&mut bench);
        assert!(tick.consumed_potion);
        assert!(tick.active);
        assert!(!tick.applied, "t=100 is no 80-tick boundary");
        assert_eq!(tick.eu_used, 256);
        assert_eq!(beacon.energy, 0, "one cycle's FE spent to 0");
        assert_eq!(beacon.effects, vec![("minecraft:speed", 0)]);
        assert_eq!(
            beacon.total_ticks, 1_800,
            "3600 halved (the 0.5 multiplier)"
        );
        assert_eq!(beacon.remaining_ticks, 1_799, "the paid tick decrements");
        assert_eq!(bench.bottles, 1, "the empty bottle comes back out");
        assert_eq!(bench.potion, None, "the potion was taken");
        assert!(bench.applied.is_empty());
        // The next payment, on a boundary tick, applies the effect for 220 ticks.
        bench.time = 160;
        beacon.energy = beacon.insert_fe(2_560);
        let tick = beacon.tick(&mut bench);
        assert!(!tick.consumed_potion, "the run is already fed");
        assert!(tick.applied);
        assert_eq!(beacon.energy, 0);
        assert_eq!(beacon.remaining_ticks, 1_798);
        assert_eq!(
            bench.applied,
            vec![(vec![("minecraft:speed", 0)], 220)],
            "shape 0 is one layer: (9 + 2) * 20 ticks on the player"
        );
    }

    #[test]
    fn an_unpowered_beacon_takes_the_potion_but_spends_and_applies_nothing() {
        // Upstream's tick order: consume the potion first, then try to pay. With no FE
        // the potion is gone and the effect set, but nothing is spent, nothing is
        // applied and the remaining ticks do not run down.
        let mut bench = BeaconBench::new(Some("minecraft:swiftness"));
        bench.time = 160;
        let mut beacon = Beacon::from_saved(&BeaconSaved::default());
        let tick = beacon.tick(&mut bench);
        assert!(tick.consumed_potion);
        assert!(!tick.active);
        assert!(!tick.applied);
        assert_eq!(tick.eu_used, 0);
        assert_eq!(beacon.energy, 0);
        assert_eq!(
            beacon.remaining_ticks, 1_800,
            "unpaid ticks do not count down"
        );
        assert!(bench.applied.is_empty());
        // A half payment is drained and still applies nothing (upstream consumes what
        // it can and only counts the tick paid when the full cost landed).
        beacon.energy = beacon.insert_fe(1_280);
        let tick = beacon.tick(&mut bench);
        assert_eq!(tick.eu_used, 128, "the partial payment was taken");
        assert_eq!(beacon.energy, 0);
        assert!(!tick.applied);
        assert_eq!(beacon.remaining_ticks, 1_800);
    }

    #[test]
    fn a_blocked_or_unformed_beacon_takes_spends_and_applies_nothing() {
        // No shape, or a beam that does not reach the sky: the tick does nothing at
        // all (the potion is not even looked at).
        for bench in [
            BeaconBench {
                beam: false,
                ..BeaconBench::new(Some("minecraft:swiftness"))
            },
            BeaconBench {
                formed: None,
                ..BeaconBench::new(Some("minecraft:swiftness"))
            },
        ] {
            let mut bench = bench;
            let energy_before = 2_560;
            let mut beacon = Beacon::from_saved(&BeaconSaved {
                energy: energy_before,
                ..BeaconSaved::default()
            });
            let tick = beacon.tick(&mut bench);
            assert!(!tick.active && !tick.consumed_potion && !tick.applied);
            assert_eq!(beacon.energy, energy_before, "nothing spent");
            assert_eq!(bench.bottles, 0);
            assert_eq!(bench.potion.as_deref(), Some("minecraft:swiftness"));
            assert!(bench.applied.is_empty());
        }
    }

    #[test]
    fn the_beacon_refuses_water_and_instant_potions_and_charges_per_effect() {
        // Water carries no effects and healing only an instantaneous one: neither is
        // consumed (`BeaconEffectComponent.calculateEffectResult` filters both out).
        for potion in ["minecraft:water", "minecraft:healing", "minecraft:awkward"] {
            let mut bench = BeaconBench::new(Some(potion));
            let mut beacon = Beacon::from_saved(&BeaconSaved {
                energy: 5_120,
                ..BeaconSaved::default()
            });
            let tick = beacon.tick(&mut bench);
            assert!(!tick.consumed_potion, "{potion} must not be taken");
            assert_eq!(beacon.energy, 5_120, "no effects, no cost");
            assert_eq!(bench.bottles, 0);
        }
        // Turtle master carries two effects: 512 EU a tick, and its run lasts half its
        // shortest effect (400 ticks -> 200).
        let mut bench = BeaconBench::new(Some("minecraft:turtle_master"));
        let mut beacon = Beacon::from_saved(&BeaconSaved {
            energy: 5_120,
            ..BeaconSaved::default()
        });
        let tick = beacon.tick(&mut bench);
        assert!(tick.consumed_potion);
        assert_eq!(tick.eu_used, 512, "256 EU per effect");
        assert_eq!(beacon.energy, 0);
        assert_eq!(
            beacon.effects,
            vec![("minecraft:slowness", 3), ("minecraft:resistance", 2)]
        );
        assert_eq!(beacon.total_ticks, 200, "ceil(400 * 0.5)");
    }

    #[test]
    fn the_potion_table_holds_the_pins_vanilla_potions() {
        // Generated from the pin's own vanilla potion table
        // (`horizon-client-core/src/potions.rs` `POTIONS`), effects and durations.
        assert_eq!(BEACON_POTIONS.len(), 46);
        let swiftness = beacon_potion("minecraft:swiftness").expect("swiftness");
        assert_eq!(swiftness.effects.len(), 1);
        assert_eq!(swiftness.effects[0].id, "minecraft:speed");
        assert_eq!(swiftness.effects[0].amplifier, 0);
        assert_eq!(swiftness.effects[0].duration, 3_600);
        let strong = beacon_potion("strong_poison").expect("bare ids resolve too");
        assert_eq!(strong.effects[0].duration, 432);
        assert_eq!(strong.effects[0].amplifier, 1);
        assert!(beacon_potion("minecraft:no_such_potion").is_none());
        assert!(is_beacon_instant_effect("minecraft:instant_health"));
        assert!(!is_beacon_instant_effect("minecraft:speed"));
    }

    #[test]
    fn a_beacons_saved_state_round_trips_and_clamps() {
        let beacon = Beacon::from_saved(&BeaconSaved {
            energy: 99_999,
            effects: vec![("minecraft:speed", 1)],
            total_ticks: 900,
            remaining_ticks: 450,
        });
        assert_eq!(beacon.energy, BEACON_BUFFER_FE, "clamped to the buffer");
        let saved = beacon.saved();
        assert_eq!(saved.energy, BEACON_BUFFER_FE);
        assert_eq!(saved.effects, vec![("minecraft:speed", 1)]);
        assert_eq!(saved.total_ticks, 900);
        assert_eq!(saved.remaining_ticks, 450);
        assert_eq!(beacon.eu_per_tick(), 256);
        assert_eq!(
            Beacon::from_saved(&BeaconSaved::default()).effects,
            Vec::new()
        );
    }

    // -- the machine chainer (slice 15) --------------------------------------

    struct ChainerBench {
        links: ChainerLinks,
        amounts: std::collections::HashMap<[i32; 3], i32>,
        received: Vec<([i32; 3], i32)>,
    }

    impl ChainerBench {
        fn new(links: ChainerLinks) -> Self {
            Self {
                links,
                amounts: std::collections::HashMap::new(),
                received: Vec::new(),
            }
        }
    }

    impl ChainerPorts for ChainerBench {
        fn links(&self) -> ChainerLinks {
            self.links.clone()
        }

        fn target(&mut self, pos: [i32; 3]) -> ChainerTarget {
            ChainerTarget {
                pos,
                amount: self.amounts.get(&pos).copied().unwrap_or(0),
                capacity: CAPACITY_FE,
            }
        }

        fn receive(&mut self, pos: [i32; 3], amount: i32) -> i32 {
            let room = CAPACITY_FE - self.amounts.get(&pos).copied().unwrap_or(0);
            let got = amount.min(room).max(0);
            *self.amounts.entry(pos).or_insert(0) += got;
            self.received.push((pos, got));
            got
        }
    }

    fn chainer_world(blocks: &[([i32; 3], &str)]) -> std::collections::HashMap<[i32; 3], String> {
        blocks
            .iter()
            .map(|(pos, id)| (*pos, (*id).to_owned()))
            .collect()
    }

    #[test]
    fn the_chainer_numbers_are_the_jars() {
        // EIConfig defaults: 64 connections, transfer multiplier 3 (0 would be
        // infinite); CableTier.LV.getMaxTransfer() is eu * 8 = 32 * 8 = 256 EU/t,
        // so one handler call may move 3 * 256 EU = 768 EU = 7,680 FE.
        assert_eq!(CHAINER_ID, "extended_industrialization:machine_chainer");
        assert_eq!(
            CHAINER_RELAY_ID,
            "extended_industrialization:machine_chainer_relay"
        );
        assert_eq!(CHAINER_MAX_CONNECTIONS, 64);
        assert_eq!(CHAINER_TRANSFER_MULTIPLIER, 3);
        assert_eq!(CHAINER_LV_CABLE_TRANSFER_EU, 256);
        assert_eq!(CHAINER_MAX_TRANSFER_FE, 7_680);
        assert_eq!(CHAINER_BUFFER_FE, 32_000, "the declared LV transit store");
        assert!(is_chainer_relay(CHAINER_RELAY_ID));
        assert!(!is_chainer_relay(CHAINER_ID));
        assert!(is_chainer_linkable(
            "extended_industrialization:electric_canning_machine"
        ));
        assert!(is_chainer_linkable(
            "extended_industrialization:steam_farmer"
        ));
        assert!(!is_chainer_linkable("minecraft:chest"));
        assert!(!is_chainer_linkable(
            "extended_industrialization:steel_machine_casing"
        ));
        assert!(chainer_target_takes_energy(
            "extended_industrialization:electric_canning_machine"
        ));
        assert!(!chainer_target_takes_energy(
            "extended_industrialization:steam_farmer"
        ));
        assert!(!chainer_target_takes_energy(
            "extended_industrialization:lv_solar_panel"
        ));
    }

    #[test]
    fn a_chainer_scans_a_straight_line_through_relays_to_a_machine() {
        // ChainerLinks.invalidate: walk the facing line, relays pass with no
        // handler, a machine joins, the first other block ends the chain.
        let origin = [0, 100, 0];
        let world = chainer_world(&[
            ([1, 100, 0], CHAINER_RELAY_ID),
            ([2, 100, 0], CHAINER_RELAY_ID),
            (
                [3, 100, 0],
                "extended_industrialization:electric_canning_machine",
            ),
            ([4, 100, 0], "minecraft:stone"),
            ([5, 100, 0], "extended_industrialization:electric_brewery"),
        ]);
        let facing_at = |_pos: [i32; 3]| None;
        let links = chainer_scan(origin, "east", &|pos| world.get(&pos).cloned(), &facing_at);
        assert_eq!(links.positions.len(), 3);
        assert_eq!(links.count(), 3, "relays count as connections");
        assert_eq!(links.relays, 2);
        assert_eq!(links.targets, vec![[3, 100, 0]]);
        assert_eq!(links.fail, None);
        // The same line read westward finds nothing.
        let west = chainer_scan(origin, "west", &|pos| world.get(&pos).cloned(), &facing_at);
        assert_eq!(west.count(), 0);
        assert!(west.targets.is_empty());
    }

    #[test]
    fn a_chainer_stops_at_the_first_unlinkable_block_and_at_64() {
        let origin = [0, 100, 0];
        let world = chainer_world(&[
            ([1, 100, 0], "minecraft:stone"),
            (
                [2, 100, 0],
                "extended_industrialization:electric_canning_machine",
            ),
        ]);
        let links = chainer_scan(origin, "east", &|pos| world.get(&pos).cloned(), &|_| None);
        assert_eq!(links.count(), 0, "stone first: nothing is linked");
        assert_eq!(links.fail, None);
        // Seventy relays east: the config cap of 64 bounds the scan.
        let mut long: Vec<([i32; 3], &str)> = Vec::new();
        for i in 1..=70 {
            long.push(([i, 100, 0], CHAINER_RELAY_ID));
        }
        let world = chainer_world(&long);
        let links = chainer_scan(origin, "east", &|pos| world.get(&pos).cloned(), &|_| None);
        assert_eq!(links.count(), CHAINER_MAX_CONNECTIONS);
        assert_eq!(links.relays, CHAINER_MAX_CONNECTIONS);
        assert!(links.targets.is_empty());
    }

    #[test]
    fn a_parallel_chainer_and_a_cycle_fail_everything() {
        // MachineBlockLinkable: a chainer facing along (or against) our line, or
        // one whose links reach back to our origin, fails the whole chain.
        let origin = [0, 100, 0];
        let world = chainer_world(&[([1, 100, 0], CHAINER_RELAY_ID), ([2, 100, 0], CHAINER_ID)]);
        // A perpendicular neighbour is a plain link, not a failure.
        let mut facings: std::collections::HashMap<[i32; 3], &'static str> =
            std::collections::HashMap::new();
        facings.insert([2, 100, 0], "south");
        let links = chainer_scan(origin, "east", &|pos| world.get(&pos).cloned(), &|pos| {
            facings.get(&pos).map(|s| (*s).to_owned())
        });
        assert_eq!(links.fail, None, "perpendicular chainer joins as a target");
        assert!(links.targets.contains(&[2, 100, 0]));
        // Facing on along our line: everything fails.
        facings.insert([2, 100, 0], "east");
        let links = chainer_scan(origin, "east", &|pos| world.get(&pos).cloned(), &|pos| {
            facings.get(&pos).map(|s| (*s).to_owned())
        });
        assert_eq!(links.fail, Some([2, 100, 0]));
        assert_eq!(links.count(), 0, "a failure clears the whole chain");
        assert!(links.targets.is_empty());
        // Facing back at us fails the same way.
        facings.insert([2, 100, 0], "west");
        let links = chainer_scan(origin, "east", &|pos| world.get(&pos).cloned(), &|pos| {
            facings.get(&pos).map(|s| (*s).to_owned())
        });
        assert_eq!(links.fail, Some([2, 100, 0]));
        // A bent cycle: A -east-> B -south-> C -west-> D -north-> A.
        let bent = chainer_world(&[
            ([1, 0, 0], CHAINER_RELAY_ID),
            ([2, 0, 0], CHAINER_ID),
            ([2, 0, 1], CHAINER_ID),
            (
                [1, 0, 1],
                "extended_industrialization:electric_canning_machine",
            ),
            ([0, 0, 1], CHAINER_ID),
        ]);
        let mut bent_facings: std::collections::HashMap<[i32; 3], &'static str> =
            std::collections::HashMap::new();
        bent_facings.insert([2, 0, 0], "south");
        bent_facings.insert([2, 0, 1], "west");
        bent_facings.insert([0, 0, 1], "north");
        let links = chainer_scan([0, 0, 0], "east", &|pos| bent.get(&pos).cloned(), &|pos| {
            bent_facings.get(&pos).map(|s| (*s).to_owned())
        });
        assert_eq!(
            links.fail,
            Some([2, 0, 0]),
            "B's chain reaches A's cell, so A fails at B: {links:?}"
        );
        assert_eq!(links.count(), 0);
    }

    #[test]
    fn one_cycle_of_fe_moves_through_the_chained_machine_to_zero() {
        // The jar's canning cycle is 2 EU x 100 = 200 EU = 2,000 FE (slice 1):
        // exactly that in the chainer's store forwards in one tick (the 7,680 FE
        // cap allows it), leaving the store spent to 0 and the target holding
        // the cycle's FE.
        let links = ChainerLinks {
            positions: vec![[1, 100, 0], [2, 100, 0]],
            targets: vec![[2, 100, 0]],
            relays: 1,
            fail: None,
        };
        let mut bench = ChainerBench::new(links);
        let mut chainer = Chainer::from_saved(&ChainerSaved { energy: 2_000 });
        let tick = chainer.tick(&mut bench);
        assert_eq!(tick.moved_fe, 2_000);
        assert_eq!(tick.links, 2);
        assert!(!tick.failed);
        assert_eq!(chainer.energy, 0, "the store spent to 0");
        assert_eq!(bench.received, vec![([2, 100, 0], 2_000)]);
        assert_eq!(bench.amounts.get(&[2, 100, 0]), Some(&2_000));
    }

    #[test]
    fn an_unlinked_unpowered_or_failed_chainer_moves_nothing() {
        // No targets in line: the store is held, exactly as a handler over no
        // wrappers answers 0.
        let empty = ChainerLinks {
            positions: Vec::new(),
            targets: Vec::new(),
            relays: 0,
            fail: None,
        };
        let mut bench = ChainerBench::new(empty);
        let mut chainer = Chainer::from_saved(&ChainerSaved { energy: 2_000 });
        let tick = chainer.tick(&mut bench);
        assert_eq!(tick.moved_fe, 0);
        assert_eq!(chainer.energy, 2_000, "unlinked: nothing leaves the store");
        assert!(bench.received.is_empty());
        // Linked but unpowered: nothing arrives at the target either.
        let linked = ChainerLinks {
            positions: vec![[1, 100, 0]],
            targets: vec![[1, 100, 0]],
            relays: 0,
            fail: None,
        };
        let mut bench = ChainerBench::new(linked);
        let mut chainer = Chainer::from_saved(&ChainerSaved::default());
        let tick = chainer.tick(&mut bench);
        assert_eq!(tick.moved_fe, 0);
        assert_eq!(chainer.energy, 0);
        assert!(bench.received.is_empty());
        // A failed chain invalidates everything (ChainerLinks.invalidate).
        let failed = ChainerLinks {
            positions: Vec::new(),
            targets: Vec::new(),
            relays: 0,
            fail: Some([1, 100, 0]),
        };
        let mut bench = ChainerBench::new(failed);
        let mut chainer = Chainer::from_saved(&ChainerSaved { energy: 2_000 });
        let tick = chainer.tick(&mut bench);
        assert!(tick.failed);
        assert_eq!(tick.moved_fe, 0);
        assert_eq!(chainer.energy, 2_000);
        assert!(bench.received.is_empty());
    }

    #[test]
    fn the_forwarding_is_capped_per_tick_and_bounded_by_each_targets_room() {
        // ChainerEnergyHandler.receive caps the whole call at the tier's
        // 3x transfer, then distributes in link order; a full target takes none.
        let links = ChainerLinks {
            positions: vec![[1, 100, 0], [2, 100, 0]],
            targets: vec![[1, 100, 0], [2, 100, 0]],
            relays: 0,
            fail: None,
        };
        let mut bench = ChainerBench::new(links);
        bench.amounts.insert([1, 100, 0], CAPACITY_FE - 1_000);
        let mut chainer = Chainer::from_saved(&ChainerSaved { energy: 32_000 });
        let tick = chainer.tick(&mut bench);
        assert_eq!(tick.moved_fe, CHAINER_MAX_TRANSFER_FE, "768 EU a tick");
        assert_eq!(
            bench.received,
            vec![
                ([1, 100, 0], 1_000),
                ([2, 100, 0], CHAINER_MAX_TRANSFER_FE - 1_000)
            ]
        );
        assert_eq!(chainer.energy, 32_000 - CHAINER_MAX_TRANSFER_FE);
        // Both targets full: nothing moves however much the store holds.
        let mut bench = ChainerBench::new(ChainerLinks {
            positions: vec![[1, 100, 0]],
            targets: vec![[1, 100, 0]],
            relays: 0,
            fail: None,
        });
        bench.amounts.insert([1, 100, 0], CAPACITY_FE);
        let mut chainer = Chainer::from_saved(&ChainerSaved { energy: 5_000 });
        let tick = chainer.tick(&mut bench);
        assert_eq!(tick.moved_fe, 0);
        assert_eq!(chainer.energy, 5_000);
    }

    #[test]
    fn a_chainers_saved_state_round_trips_and_clamps() {
        let chainer = Chainer::from_saved(&ChainerSaved { energy: 99_999 });
        assert_eq!(chainer.energy, CHAINER_BUFFER_FE, "clamped to the store");
        assert_eq!(
            chainer.saved(),
            ChainerSaved {
                energy: CHAINER_BUFFER_FE
            }
        );
        assert_eq!(Chainer::from_saved(&ChainerSaved { energy: -50 }).energy, 0);
        assert_eq!(Chainer::from_saved(&ChainerSaved::default()).energy, 0);
        let chainer = Chainer::from_saved(&ChainerSaved { energy: 31_000 });
        assert_eq!(chainer.insert_fe(2_000), CHAINER_BUFFER_FE);
    }

    // -- the tesla family (slice 16) -----------------------------------------

    struct TeslaBench {
        targets: Vec<TeslaRxTarget>,
        received: Vec<([i32; 3], i32)>,
    }

    impl TeslaPorts for TeslaBench {
        fn receivers(&mut self) -> Vec<TeslaRxTarget> {
            self.targets.clone()
        }

        fn receive(&mut self, pos: [i32; 3], amount: i32) -> i32 {
            let room = self
                .targets
                .iter()
                .find(|target| target.pos == pos)
                .map_or(0, |target| target.room_fe);
            let got = amount.min(room).max(0);
            self.received.push((pos, got));
            got
        }
    }

    #[test]
    fn the_tesla_numbers_are_the_jars() {
        // CableTier eu (MI): LV 32, MV 32*4, HV 32*4*8, EV *8 again, SV 128,000,000;
        // getMaxTransfer() = eu * 8. A tesla buffer is 30 * 20 * eu EU
        // (coil/receiver/hatch EnergyComponent), here at 1 EU = 10 FE.
        assert_eq!(TeslaTier::Lv.eu(), 32);
        assert_eq!(TeslaTier::Mv.eu(), 128);
        assert_eq!(TeslaTier::Hv.eu(), 1_024);
        assert_eq!(TeslaTier::Ev.eu(), 8_192);
        assert_eq!(TeslaTier::Sv.eu(), 128_000_000);
        assert_eq!(TeslaTier::Lv.buffer_fe(), 192_000);
        assert_eq!(TeslaTier::Mv.buffer_fe(), 768_000);
        // EIConfig.teslaCoilRange default 32; coil passive drain tier.eu / 16 EU/t
        // (LV: 2 EU = 20 FE), transfer the cable tier's max (LV 256 EU = 2,560 FE).
        assert_eq!(TESLA_COIL_RANGE, 32);
        let coil = tesla_coil([0, 100, 0], 0);
        assert_eq!(coil.tier, TeslaTier::Lv);
        assert_eq!(coil.drain_fe, 20);
        assert_eq!(coil.transfer_fe, 2_560);
        assert_eq!(coil.range, 32);
        // TeslaTowerBlockEntity.DEFAULT_TIERS, cross-checked against the jar's
        // tesla_tower_tier data map (copper 1536/32/64, electrum 6144/64/256,
        // aluminum 49152/128/1024, annealed 393216/256/4096, superconductor
        // 6144000000/512/16384 EU-t, blocks, EU/t).
        let expected: [(&str, TeslaTier, i64, i32, i64); 5] = [
            (
                "extended_industrialization:copper_tesla_winding",
                TeslaTier::Lv,
                1_536,
                32,
                64,
            ),
            (
                "extended_industrialization:electrum_tesla_winding",
                TeslaTier::Mv,
                6_144,
                64,
                256,
            ),
            (
                "extended_industrialization:aluminum_tesla_winding",
                TeslaTier::Hv,
                49_152,
                128,
                1_024,
            ),
            (
                "extended_industrialization:annealed_copper_tesla_winding",
                TeslaTier::Ev,
                393_216,
                256,
                4_096,
            ),
            (
                "extended_industrialization:superconductor_tesla_winding",
                TeslaTier::Sv,
                6_144_000_000,
                512,
                16_384,
            ),
        ];
        for (index, (winding, tier, transfer, distance, drain)) in expected.iter().enumerate() {
            let info = TESLA_TOWER_TIERS[index];
            assert_eq!(info.winding, *winding, "tier {index}");
            assert_eq!(info.tier, *tier, "tier {index}");
            assert_eq!(info.max_transfer_eu, *transfer, "tier {index}");
            assert_eq!(info.max_distance, *distance, "tier {index}");
            assert_eq!(info.drain_eu, *drain, "tier {index}");
        }
        // The superconductor buffer (600 * 128,000,000 EU) cannot fit the declared
        // i32 FE capacity, which is why its hatch is gated in support.
        assert!(TeslaTier::Sv.buffer_fe() > i64::from(i32::MAX));
    }

    #[test]
    fn a_linked_in_range_receiver_gains_the_exact_fe() {
        // Copper tower, one tick: drain 64 EU = 640 FE, then transmit up to
        // 1,536 EU = 15,360 FE (TeslaTowerBlockEntity.tick).
        let mut bench = TeslaBench {
            targets: vec![TeslaRxTarget {
                pos: [90, 100, 34],
                tier: TeslaTier::Lv,
                room_fe: 192_000,
                linked: true,
            }],
            received: Vec::new(),
        };
        let mut tower =
            tesla_tower_tx([90, 114, 23], 0, 16_000, false).expect("copper tier exists");
        let tick = tower.tick(&mut bench);
        assert_eq!(tick.drained_fe, 640);
        assert_eq!(tick.transmitted_fe, 15_360);
        assert_eq!(
            tower.energy_fe, 0,
            "640 drain + 15,360 sent spends the fill"
        );
        assert_eq!(bench.received, vec![([90, 100, 34], 15_360)]);
        // The coil, one tick: drain 2 EU, transmit 256 EU.
        let mut bench = TeslaBench {
            targets: vec![TeslaRxTarget {
                pos: [110, 100, 30],
                tier: TeslaTier::Lv,
                room_fe: 192_000,
                linked: true,
            }],
            received: Vec::new(),
        };
        let mut coil = tesla_coil([110, 100, 20], 2_580);
        let tick = coil.tick(&mut bench);
        assert_eq!(tick.drained_fe, 20);
        assert_eq!(tick.transmitted_fe, 2_560);
        assert_eq!(coil.energy_fe, 0);
        assert_eq!(bench.received, vec![([110, 100, 30], 2_560)]);
    }

    #[test]
    fn out_of_range_wrong_tier_and_unpowered_receivers_gain_nothing() {
        // Too far (chebyshev per axis over the transmitter's range), a wrong
        // voltage, and an unpowered transmitter: the receiver gains nothing.
        for target in [
            TeslaRxTarget {
                pos: [90, 100, 70],
                tier: TeslaTier::Lv,
                room_fe: 192_000,
                linked: true,
            },
            TeslaRxTarget {
                pos: [90, 100, 34],
                tier: TeslaTier::Mv,
                room_fe: 768_000,
                linked: true,
            },
        ] {
            let mut bench = TeslaBench {
                targets: vec![target],
                received: Vec::new(),
            };
            let mut tower =
                tesla_tower_tx([90, 114, 23], 0, 16_000, false).expect("copper tier exists");
            let tick = tower.tick(&mut bench);
            assert_eq!(
                tick.drained_fe, 640,
                "upstream pays the passive drain first"
            );
            assert_eq!(tick.transmitted_fe, 0);
            assert_eq!(tower.energy_fe, 16_000 - 640);
            assert!(bench.received.iter().all(|(_, got)| *got == 0));
        }
        // Unpowered: less than one drain in the buffer pays the partial drain
        // upstream-style and transmits nothing.
        let mut bench = TeslaBench {
            targets: vec![TeslaRxTarget {
                pos: [90, 100, 34],
                tier: TeslaTier::Lv,
                room_fe: 192_000,
                linked: true,
            }],
            received: Vec::new(),
        };
        let mut tower = tesla_tower_tx([90, 114, 23], 0, 100, false).expect("copper tier exists");
        let tick = tower.tick(&mut bench);
        assert_eq!(tick.drained_fe, 100);
        assert_eq!(tick.transmitted_fe, 0);
        assert_eq!(tower.energy_fe, 0);
        assert!(bench.received.is_empty());
    }

    #[test]
    fn tesla_check_reads_voltage_first_then_range() {
        // TeslaReceiverComponent.checkReceiveFrom: voltage mismatch is reported
        // before TeslaReceiver's per-axis range test.
        assert_eq!(
            tesla_check(
                true,
                [0, 0, 0],
                [40, 0, 0],
                32,
                TeslaTier::Lv,
                TeslaTier::Mv,
                false
            ),
            TeslaReceiverState::MismatchingVoltage
        );
        assert_eq!(
            tesla_check(
                true,
                [0, 0, 0],
                [33, 0, 0],
                32,
                TeslaTier::Lv,
                TeslaTier::Lv,
                false
            ),
            TeslaReceiverState::TooFar
        );
        assert_eq!(
            tesla_check(
                true,
                [0, 0, 0],
                [32, 32, 32],
                32,
                TeslaTier::Lv,
                TeslaTier::Lv,
                false
            ),
            TeslaReceiverState::Success,
            "the boundary itself is in range on every axis"
        );
        assert_eq!(TeslaReceiverState::Success.name(), "success");
        assert!(TeslaReceiverState::Success.is_success());
        assert!(!TeslaReceiverState::TooFar.is_success());
    }

    #[test]
    fn an_interdimensional_tower_skips_range_but_voltage_still_gates() {
        // TeslaReceiver.checkReceiveFrom: an interdimensional transmitter
        // answers SUCCESS before the dimension and per-axis range tests, but
        // TeslaReceiverComponent still reports a voltage mismatch first. The
        // upgrade item is EIItems' stacksTo(1) EPIC plain item.
        assert_eq!(
            TESLA_INTERDIMENSIONAL_UPGRADE_ID,
            "extended_industrialization:tesla_interdimensional_upgrade"
        );
        assert_eq!(
            tesla_check(
                true,
                [0, 0, 0],
                [400, 0, -300],
                32,
                TeslaTier::Lv,
                TeslaTier::Lv,
                true
            ),
            TeslaReceiverState::Success,
            "interdimensional skips the range test entirely"
        );
        assert_eq!(
            tesla_check(
                true,
                [0, 0, 0],
                [400, 0, 0],
                32,
                TeslaTier::Lv,
                TeslaTier::Mv,
                true
            ),
            TeslaReceiverState::MismatchingVoltage,
            "voltage is still checked before the interdimensional shortcut"
        );
        assert_eq!(
            tesla_check(
                false,
                [0, 0, 0],
                [400, 0, 0],
                32,
                TeslaTier::Lv,
                TeslaTier::Lv,
                true
            ),
            TeslaReceiverState::NoLink,
            "an unlinked receiver stays unlinked"
        );
        assert_eq!(
            tesla_player_check(true, [0, 0, 0], [400, 0, 0], 32, true),
            TeslaReceiverState::Success,
            "a carrier past the range feeds from an interdimensional tower"
        );
        assert_eq!(
            tesla_player_check(true, [0, 0, 0], [400, 0, 0], 32, false),
            TeslaReceiverState::TooFar
        );
    }

    #[test]
    fn an_upgraded_tower_transmits_to_an_out_of_range_receiver() {
        // One copper cycle (drain 640 FE, transfer 15,360 FE) with the
        // upgrade in the tower slot: the linked LV receiver 37 blocks past
        // the range cube (source 90,114,23, receiver z=60) and the in-range
        // receiver split the transfer fairly, 7,680 FE each.
        let targets = || {
            vec![
                TeslaRxTarget {
                    pos: [90, 100, 34],
                    tier: TeslaTier::Lv,
                    room_fe: 192_000,
                    linked: true,
                },
                TeslaRxTarget {
                    pos: [90, 100, 60],
                    tier: TeslaTier::Lv,
                    room_fe: 192_000,
                    linked: true,
                },
            ]
        };
        let mut bench = TeslaBench {
            targets: targets(),
            received: Vec::new(),
        };
        let mut tower = tesla_tower_tx([90, 114, 23], 0, 16_000, true).expect("copper tier exists");
        let tick = tower.tick(&mut bench);
        assert_eq!(tick.drained_fe, 640);
        assert_eq!(tick.transmitted_fe, 15_360);
        assert_eq!(
            tower.energy_fe, 0,
            "640 drain + 15,360 sent spends the fill"
        );
        assert_eq!(
            bench.received,
            vec![([90, 100, 34], 7_680), ([90, 100, 60], 7_680)],
            "the far receiver takes its fair share through the upgrade"
        );
        // The same tower and receivers without the upgrade: the far receiver
        // is inert and the near one takes the whole transfer.
        let mut bench = TeslaBench {
            targets: targets(),
            received: Vec::new(),
        };
        let mut tower =
            tesla_tower_tx([90, 114, 23], 0, 16_000, false).expect("copper tier exists");
        let tick = tower.tick(&mut bench);
        assert_eq!(tick.transmitted_fe, 15_360);
        assert_eq!(bench.received, vec![([90, 100, 34], 15_360)]);
    }

    #[test]
    fn the_upgrade_slot_takes_the_upgrade_only_into_an_empty_slot() {
        // TeslaTowerUpgradeComponent.onUse: the held upgrade is consumed
        // into the slot only while the slot is empty; anything else passes.
        assert!(tesla_upgrade_accepts(true, true));
        assert!(
            !tesla_upgrade_accepts(false, true),
            "an occupied slot refuses a second upgrade"
        );
        assert!(
            !tesla_upgrade_accepts(true, false),
            "a non-upgrade stack is never consumed"
        );
        assert!(!tesla_upgrade_accepts(false, false));
    }

    #[test]
    fn the_tower_shape_is_the_jars_212_blocks_over_17_layers() {
        // TeslaTowerShapes.pattern decoded through LayeredBuilder (controller
        // '#' removed): 23 clean-stainless S, 16 pipe P, 129 polished-silver T
        // and 44 winding blocks (32 W + 12 w) = 212 members, y 0..=16.
        let shape = tesla_tower_shape(0);
        assert_eq!(shape.len(), 212);
        let role = |want: TeslaRole| shape.iter().filter(|m| m.role == want).count();
        assert_eq!(role(TeslaRole::Casing), 23);
        assert_eq!(role(TeslaRole::Pipe), 16);
        assert_eq!(role(TeslaRole::Silver), 129);
        assert_eq!(role(TeslaRole::Winding), 44);
        assert_eq!(shape.iter().map(|m| m.offset[1]).min(), Some(0));
        assert_eq!(shape.iter().map(|m| m.offset[1]).max(), Some(16));
        assert!(
            !shape.iter().any(|m| m.offset == [0, 0, 0]),
            "the controller is not a member"
        );
        // A built copper tower matches facing north; one wrong block breaks it.
        let controller = [90, 100, 20];
        let mut world: std::collections::HashMap<[i32; 3], String> =
            std::collections::HashMap::new();
        for member in tesla_tower_shape(0) {
            let pos = tesla_to_world(controller, "north", member.offset);
            world.insert(pos, tesla_tower_member_block(0, member.role).to_owned());
        }
        {
            let block_at = |pos: [i32; 3]| world.get(&pos).cloned();
            assert_eq!(
                tesla_tower_formed_shape("north", controller, &block_at),
                Some(0)
            );
        }
        world.insert([90, 100, 20 + 3], "minecraft:stone".to_owned());
        let block_at = |pos: [i32; 3]| world.get(&pos).cloned();
        assert_eq!(
            tesla_tower_formed_shape("north", controller, &block_at),
            None
        );
        // The top-load source sits 14 above and 3 behind the facing direction
        // (TeslaTowerBlockEntity.getTopLoadPosition).
        assert_eq!(tesla_tower_source(controller, "north"), [90, 114, 23]);
        assert_eq!(tesla_tower_source(controller, "east"), [87, 114, 20]);
        assert_eq!(tesla_tower_source(controller, "south"), [90, 114, 17]);
        assert_eq!(tesla_tower_source(controller, "west"), [93, 114, 20]);
    }

    #[test]
    fn tesla_distribution_shares_fairly_after_the_smallest_room() {
        // TransferHelper.distributeLong: sort by simulated room, then each
        // target gets remaining / remaining-targets of what is left.
        let mut bench = TeslaBench {
            targets: vec![
                TeslaRxTarget {
                    pos: [1, 100, 0],
                    tier: TeslaTier::Lv,
                    room_fe: 30,
                    linked: true,
                },
                TeslaRxTarget {
                    pos: [2, 100, 0],
                    tier: TeslaTier::Lv,
                    room_fe: 1_000,
                    linked: true,
                },
            ],
            received: Vec::new(),
        };
        let mut tx = TeslaTransmitter {
            energy_fe: 1_000,
            tier: TeslaTier::Lv,
            drain_fe: 0,
            transfer_fe: 100,
            range: 32,
            source: [0, 100, 0],
            interdimensional: false,
        };
        let tick = tx.tick(&mut bench);
        assert_eq!(tick.transmitted_fe, 100);
        assert_eq!(bench.received, vec![([1, 100, 0], 30), ([2, 100, 0], 70)]);
        assert_eq!(tx.energy_fe, 900);
    }

    // -- the tesla handheld + player receivers (slice 22) -------------------
    // Upstream (FINDINGS slice 16/22): holding a selected handheld makes its
    // carrier a mobile receiver (PlayerTeslaReceiver) with NO voltage check;
    // a transmitter's fair share reaches it like any receiver, and inside the
    // carrier ChargeInventoryHelper fills inventory energy items sequentially
    // (armor, main, offhand), not fairly.

    struct TeslaPlayerBench {
        players: Vec<TeslaPlayerTarget>,
        received: Vec<([i32; 3], i32)>,
    }

    impl TeslaPorts for TeslaPlayerBench {
        fn receivers(&mut self) -> Vec<TeslaRxTarget> {
            Vec::new()
        }

        fn receive(&mut self, _pos: [i32; 3], _amount: i32) -> i32 {
            0
        }

        fn player_receivers(&mut self) -> Vec<TeslaPlayerTarget> {
            self.players.clone()
        }

        fn receive_player(&mut self, pos: [i32; 3], amount: i32) -> i32 {
            let room = self
                .players
                .iter()
                .find(|target| target.pos == pos)
                .map_or(0, |target| target.room_fe);
            let got = amount.min(room).max(0);
            self.received.push((pos, got));
            got
        }
    }

    #[test]
    fn the_handheld_receiver_is_the_jars_item() {
        assert_eq!(
            TESLA_HANDHELD_RECEIVER_ID,
            "extended_industrialization:tesla_handheld_receiver"
        );
    }

    #[test]
    fn a_carriers_inventory_charges_sequentially_not_fairly() {
        // ChargeInventoryHelper.charge: each stack in order takes up to what
        // is left (armor room 100 first, then main 50, then offhand 30).
        assert_eq!(tesla_player_charge(&[100, 50, 30], 120), vec![100, 20, 0]);
        assert_eq!(
            tesla_player_charge(&[100, 50, 30], 10_000),
            vec![100, 50, 30]
        );
        assert_eq!(tesla_player_charge(&[100, 50, 30], 0), vec![0, 0, 0]);
        assert_eq!(tesla_player_charge(&[100, 50, 30], -5), vec![0, 0, 0]);
        assert_eq!(tesla_player_charge(&[], 120), Vec::<i32>::new());
    }

    #[test]
    fn a_linked_carrier_takes_its_fair_share_of_one_tower_cycle() {
        // Copper tower, sole receiver is the carrier in range: drain 640 FE,
        // then the whole 15,360 FE transfer limit reaches the carrier.
        let mut bench = TeslaPlayerBench {
            players: vec![TeslaPlayerTarget {
                pos: [90, 101, 23],
                room_fe: 98_304_000,
                linked: true,
            }],
            received: Vec::new(),
        };
        let mut tower =
            tesla_tower_tx([90, 114, 23], 0, 16_000, false).expect("copper tier exists");
        let tick = tower.tick(&mut bench);
        assert_eq!(tick.drained_fe, 640);
        assert_eq!(tick.transmitted_fe, 15_360);
        assert_eq!(tower.energy_fe, 0);
        assert_eq!(bench.received, vec![([90, 101, 23], 15_360)]);
    }

    #[test]
    fn an_unlinked_or_out_of_range_carrier_gains_nothing() {
        for player in [
            TeslaPlayerTarget {
                pos: [90, 101, 23],
                room_fe: 98_304_000,
                linked: false,
            },
            TeslaPlayerTarget {
                pos: [90, 101, 90],
                room_fe: 98_304_000,
                linked: true,
            },
        ] {
            let mut bench = TeslaPlayerBench {
                players: vec![player],
                received: Vec::new(),
            };
            let mut tower =
                tesla_tower_tx([90, 114, 23], 0, 16_000, false).expect("copper tier exists");
            let tick = tower.tick(&mut bench);
            assert_eq!(
                tick.drained_fe, 640,
                "upstream pays the passive drain first"
            );
            assert_eq!(tick.transmitted_fe, 0);
            assert_eq!(tower.energy_fe, 16_000 - 640);
            assert!(bench.received.iter().all(|(_, got)| *got == 0));
        }
    }

    #[test]
    fn a_carrier_has_no_voltage_check() {
        // PlayerTeslaReceiver.getCableTier throws upstream; the default
        // checkReceiveFrom has no tier term, so an MV tower feeds a carrier.
        let mut bench = TeslaPlayerBench {
            players: vec![TeslaPlayerTarget {
                pos: [90, 101, 23],
                room_fe: 98_304_000,
                linked: true,
            }],
            received: Vec::new(),
        };
        let mut tower =
            tesla_tower_tx([90, 114, 23], 1, 100_000, false).expect("electrum tier exists");
        let tick = tower.tick(&mut bench);
        assert_eq!(tick.drained_fe, 2_560);
        assert_eq!(tick.transmitted_fe, 61_440);
        assert_eq!(bench.received, vec![([90, 101, 23], 61_440)]);
        // The player check itself: link first, then per-axis range.
        assert_eq!(
            tesla_player_check(false, [0, 0, 0], [1, 0, 0], 32, false),
            TeslaReceiverState::NoLink
        );
        assert_eq!(
            tesla_player_check(true, [0, 0, 0], [33, 0, 0], 32, false),
            TeslaReceiverState::TooFar
        );
        assert_eq!(
            tesla_player_check(true, [0, 0, 0], [32, 32, 32], 32, false),
            TeslaReceiverState::Success
        );
    }

    #[test]
    fn tesla_receiver_tiers_name_their_blocks() {
        assert_eq!(tesla_receiver_tier(TESLA_RECEIVER_ID), Some(TeslaTier::Lv));
        assert_eq!(
            tesla_receiver_tier("extended_industrialization:mv_tesla_receiver_hatch"),
            Some(TeslaTier::Mv)
        );
        assert_eq!(
            tesla_receiver_tier("extended_industrialization:superconductor_tesla_receiver_hatch"),
            Some(TeslaTier::Sv)
        );
        assert_eq!(tesla_receiver_tier(TESLA_COIL_ID), None);
        assert_eq!(tesla_receiver_tier("minecraft:stone"), None);
        assert!(is_tesla_receiver(TESLA_RECEIVER_ID));
        assert!(!is_tesla_receiver(TESLA_TOWER_ID));
    }

    #[test]
    fn an_offhand_selection_links_a_placed_receiver_only() {
        // Upstream's placement link (TeslaCalibratorItem's EntityPlaceEvent):
        // a receiver-family block placed by a player whose offhand stack
        // carries a selected network takes that key at placement; anything
        // else placed, or a receiver placed without a selection, is inert.
        let key = tesla_network_key("minecraft:overworld", [90, 100, 20]);
        assert_eq!(
            tesla_offhand_link(TESLA_RECEIVER_ID, Some(&key)),
            Some(key.clone())
        );
        assert_eq!(
            tesla_offhand_link(
                "extended_industrialization:hv_tesla_receiver_hatch",
                Some(&key)
            ),
            Some(key.clone())
        );
        assert_eq!(tesla_offhand_link(TESLA_RECEIVER_ID, None), None);
        assert_eq!(tesla_offhand_link(TESLA_RECEIVER_ID, Some("")), None);
        assert_eq!(tesla_offhand_link(TESLA_COIL_ID, Some(&key)), None);
        assert_eq!(tesla_offhand_link(TESLA_TOWER_ID, Some(&key)), None);
        assert_eq!(tesla_offhand_link("minecraft:stone", Some(&key)), None);
    }

    #[test]
    fn a_hatch_swap_carries_buffer_and_link_and_takes_the_offhand_key() {
        // Upstream's tryReplaceHatch (TeslaReceiverHatchBlockEntity:248-307):
        // the new hatch loads the old saved data (buffer clamped to the new
        // capacity, saved network carried), and a main-hand click whose
        // offhand stack carries a selection overwrites the key.
        let copper = tesla_network_key("minecraft:overworld", [90, 100, 20]);
        let mv_tx = tesla_network_key("minecraft:overworld", [204, 100, 20]);
        let lv_hatch = TESLA_HATCH_IDS[0];
        let mv_hatch = TESLA_HATCH_IDS[1];
        // LV->MV by main hand with the MV tower selected in the offhand: the
        // offhand key overwrites the carried copper key, buffer carries exact.
        let swap = tesla_hatch_swap(lv_hatch, mv_hatch, true, Some(&mv_tx), Some(&copper), 12345)
            .expect("an LV hatch swaps to an MV hatch item");
        assert_eq!(swap.new_block_id, mv_hatch);
        assert_eq!(swap.new_tier, TeslaTier::Mv);
        assert_eq!(swap.carry_energy_fe, 12345);
        assert_eq!(swap.link.as_deref(), Some(mv_tx.as_str()));
        // LV->MV with no offhand selection: the old saved key carries (the
        // jar loads the old data onto the new hatch), buffer exact.
        let carried = tesla_hatch_swap(lv_hatch, mv_hatch, true, None, Some(&copper), 12345)
            .expect("an LV hatch swaps to an MV hatch item empty-offhand");
        assert_eq!(carried.link.as_deref(), Some(copper.as_str()));
        assert_eq!(carried.carry_energy_fe, 12345);
        // An offhand-hand click never overwrites, selection or not.
        let offhand_click = tesla_hatch_swap(
            lv_hatch,
            mv_hatch,
            false,
            Some(&mv_tx),
            Some(&copper),
            12345,
        )
        .expect("an LV hatch swaps to an MV hatch item from the offhand");
        assert_eq!(offhand_click.link.as_deref(), Some(copper.as_str()));
        // An unlinked hatch with no selection takes no link; buffer exact.
        let unlinked = tesla_hatch_swap(lv_hatch, mv_hatch, true, None, None, 6789)
            .expect("an unlinked LV hatch swaps to an MV hatch item");
        assert_eq!(unlinked.link, None);
        assert_eq!(unlinked.carry_energy_fe, 6789);
        // An empty selection string is no selection.
        let empty = tesla_hatch_swap(lv_hatch, mv_hatch, true, Some(""), Some(&copper), 1)
            .expect("an LV hatch swaps to an MV hatch item");
        assert_eq!(empty.link.as_deref(), Some(copper.as_str()));
        // Same tier, the receiver machine on either side, and the
        // undeclared superconductor tier never swap.
        assert_eq!(
            tesla_hatch_swap(lv_hatch, lv_hatch, true, Some(&mv_tx), Some(&copper), 1),
            None
        );
        assert_eq!(
            tesla_hatch_swap(TESLA_RECEIVER_ID, mv_hatch, true, None, Some(&copper), 1),
            None
        );
        assert_eq!(
            tesla_hatch_swap(lv_hatch, TESLA_RECEIVER_ID, true, None, Some(&copper), 1),
            None
        );
        assert_eq!(
            tesla_hatch_swap(lv_hatch, TESLA_HATCH_IDS[4], true, None, Some(&copper), 1),
            None
        );
        assert_eq!(
            tesla_hatch_swap(TESLA_HATCH_IDS[4], lv_hatch, true, None, Some(&copper), 1),
            None
        );
        // MV->LV clamps the carried buffer to the LV capacity; a negative
        // saved charge reads as empty.
        let clamped = tesla_hatch_swap(mv_hatch, lv_hatch, true, None, None, 700_000)
            .expect("an MV hatch swaps to an LV hatch item");
        assert_eq!(clamped.carry_energy_fe, TeslaTier::Lv.buffer_fe_i32());
        let negative = tesla_hatch_swap(lv_hatch, mv_hatch, true, None, None, -5)
            .expect("an LV hatch swaps to an MV hatch item");
        assert_eq!(negative.carry_energy_fe, 0);
        // The hatch-only tier reading excludes the receiver machine and coil.
        assert_eq!(tesla_hatch_tier(mv_hatch), Some(TeslaTier::Mv));
        assert_eq!(tesla_hatch_tier(TESLA_RECEIVER_ID), None);
        assert_eq!(tesla_hatch_tier(TESLA_COIL_ID), None);
    }

    #[test]
    fn tesla_network_keys_name_their_transmitter() {
        // Upstream a network is keyed by the transmitter's WorldPos
        // (dimension + block position); the calibrator carries that key and
        // writes it onto the receiver (TeslaCalibratorItem,
        // SelectedTeslaNetwork). Here the key rides as "{dimension}@{x},{y},{z}".
        let key = tesla_network_key("minecraft:overworld", [90, 100, 20]);
        assert_eq!(key, "minecraft:overworld@90,100,20");
        assert_eq!(
            tesla_parse_network_key(&key),
            Some(("minecraft:overworld", [90, 100, 20]))
        );
        assert_eq!(
            tesla_parse_network_key("minecraft:the_nether@-5,64,7"),
            Some(("minecraft:the_nether", [-5, 64, 7]))
        );
        assert_eq!(tesla_parse_network_key(""), None);
        assert_eq!(tesla_parse_network_key("minecraft:overworld"), None);
        assert_eq!(tesla_parse_network_key("@1,2"), None);
        assert_eq!(tesla_parse_network_key("minecraft:overworld@1,2,x"), None);
        assert_eq!(tesla_parse_network_key("minecraft:overworld@1,2,3,4"), None);
        assert_eq!(
            TESLA_CALIBRATOR_ID,
            "extended_industrialization:tesla_calibrator"
        );
    }

    #[test]
    fn an_unlinked_receiver_gains_nothing() {
        // Upstream a receiver joins a network only by its saved key
        // (TeslaReceiverComponent.hasNetwork / checkReceiveFrom NO_LINK):
        // same tier, in range, but never calibrated onto this transmitter -
        // the drain is still paid and nothing is transmitted.
        let mut bench = TeslaBench {
            targets: vec![TeslaRxTarget {
                pos: [90, 100, 34],
                tier: TeslaTier::Lv,
                room_fe: 192_000,
                linked: false,
            }],
            received: Vec::new(),
        };
        let mut tower =
            tesla_tower_tx([90, 114, 23], 0, 16_000, false).expect("copper tier exists");
        let tick = tower.tick(&mut bench);
        assert_eq!(
            tick.drained_fe, 640,
            "upstream pays the passive drain first"
        );
        assert_eq!(tick.transmitted_fe, 0);
        assert_eq!(tower.energy_fe, 16_000 - 640);
        assert!(bench.received.is_empty());
        // Link first, then voltage, then range (TeslaReceiverComponent).
        assert_eq!(
            tesla_check(
                false,
                [0, 0, 0],
                [1, 100, 0],
                32,
                TeslaTier::Lv,
                TeslaTier::Mv,
                false
            ),
            TeslaReceiverState::NoLink,
            "an unlinked receiver reports no_link even at the wrong voltage"
        );
        assert_eq!(
            tesla_check(
                true,
                [0, 0, 0],
                [40, 0, 0],
                32,
                TeslaTier::Lv,
                TeslaTier::Mv,
                false
            ),
            TeslaReceiverState::MismatchingVoltage
        );
        assert_eq!(
            tesla_check(
                true,
                [0, 0, 0],
                [40, 0, 0],
                32,
                TeslaTier::Lv,
                TeslaTier::Lv,
                false
            ),
            TeslaReceiverState::TooFar
        );
        assert_eq!(
            tesla_check(
                true,
                [0, 0, 0],
                [32, 32, 32],
                32,
                TeslaTier::Lv,
                TeslaTier::Lv,
                false
            ),
            TeslaReceiverState::Success
        );
    }

    #[test]
    fn the_lethal_coil_pays_40_fe_and_hurts_every_20_paid_ticks() {
        // LethalTeslaCoilMachineBlockEntity (LV, slice 21): buffer
        // 30 * 20 * eu EU; LethalTeslaCoilComponent.tick pays eu / 8 EU
        // (4 EU = 40 FE) only on damage ticks, every 20th affordable tick,
        // for eu / 16 = 2.0 damage from the tesla damage type.
        assert_eq!(
            LETHAL_TESLA_COIL_ID,
            "extended_industrialization:lethal_tesla_coil"
        );
        assert_eq!(LETHAL_DAMAGE_TYPE_ID, "extended_industrialization:tesla");
        assert_eq!(LETHAL_TICK_COST_FE, 40);
        assert_eq!(LETHAL_DAMAGE, 2.0);
        assert_eq!(LETHAL_DAMAGE_INTERVAL, 20);
        assert_eq!(LETHAL_RANGE, 2.0);
        assert_eq!(
            TeslaTier::Lv.buffer_fe_i32(),
            LETHAL_BUFFER_FE,
            "the lethal coil carries the tier buffer like the coil"
        );
        let mut coil = LethalCoil::default();
        // Tick 0 hurts at once and pays.
        let step = coil.step(120);
        assert!(step.hurt);
        assert_eq!(step.energy_fe, 80);
        // Paid ticks 1..20 hurt nothing and pay nothing.
        for _ in 0..19 {
            let step = coil.step(80);
            assert!(!step.hurt);
            assert_eq!(step.energy_fe, 80);
        }
        // The 21st affordable tick is the next damage tick.
        let step = coil.step(80);
        assert!(step.hurt);
        assert_eq!(step.energy_fe, 40);
        assert_eq!(coil.ticks, 21);
    }

    #[test]
    fn the_lethal_coil_freezes_its_counter_while_unpowered() {
        // Upstream `active` gates the counter: an unaffordable tick banks
        // nothing, pays nothing, and does not advance the damage interval.
        let mut coil = LethalCoil::default();
        for _ in 0..25 {
            let step = coil.step(0);
            assert!(!step.hurt);
            assert_eq!(step.energy_fe, 0);
        }
        assert_eq!(coil.ticks, 0);
        // One affordable tick with exactly the cost hurts and spends it.
        let step = coil.step(LETHAL_TICK_COST_FE);
        assert!(step.hurt);
        assert_eq!(step.energy_fe, 0);
        assert_eq!(coil.ticks, 1);
        // Below the cost again: frozen.
        let step = coil.step(LETHAL_TICK_COST_FE - 1);
        assert!(!step.hurt);
        assert_eq!(step.energy_fe, LETHAL_TICK_COST_FE - 1);
        assert_eq!(coil.ticks, 1);
    }

    #[test]
    fn the_chest_is_54_slots_open_both_ways_by_default() {
        // LargeConfigurableChestMachineBlockEntity: 54 standardIOSlot(true) stacks
        // (playerInsert + pipesInsert + pipesExtract), adjCap 64, no auto-extract
        // until the GUI toggle turns it on.
        let config = ChestConfig::new();
        assert_eq!(config.slots.len(), CHEST_SLOTS);
        assert_eq!(CHEST_SLOTS, 54);
        assert_eq!(config.output_face, "north");
        assert!(!config.extract_items);
        for slot in config.slots.iter() {
            assert!(slot.pipes_insert);
            assert!(slot.pipes_extract);
            assert_eq!(slot.cap, CHEST_DEFAULT_CAP);
            assert_eq!(CHEST_DEFAULT_CAP, 64);
        }
        assert_eq!(
            CHEST_ID,
            "extended_industrialization:large_configurable_chest"
        );
    }

    #[test]
    fn chest_modes_close_a_slot_to_pipes_each_way() {
        let mut config = ChestConfig::new();
        assert!(config.set_mode(0, ChestMode::InsertOnly));
        assert!(config.slot(0).admits(0));
        assert!(!config.slot(0).extractable());
        assert!(config.set_mode(0, ChestMode::ExtractOnly));
        assert!(!config.slot(0).admits(0));
        assert!(config.slot(0).extractable());
        assert!(config.set_mode(0, ChestMode::Closed));
        assert!(!config.slot(0).admits(0));
        assert!(!config.slot(0).extractable());
        assert!(config.set_mode(0, ChestMode::Open));
        assert!(config.slot(0).admits(0));
        assert!(config.slot(0).extractable());
        assert!(!config.set_mode(CHEST_SLOTS, ChestMode::Closed));
        assert_eq!(ChestMode::from_word("insert"), Some(ChestMode::InsertOnly));
        assert_eq!(
            ChestMode::from_word("extract"),
            Some(ChestMode::ExtractOnly)
        );
        assert_eq!(ChestMode::from_word("closed"), Some(ChestMode::Closed));
        assert_eq!(ChestMode::from_word("open"), Some(ChestMode::Open));
        assert_eq!(ChestMode::from_word("sideways"), None);
    }

    #[test]
    fn chest_admission_stops_at_the_slots_adjusted_capacity() {
        let mut config = ChestConfig::new();
        assert!(config.set_cap(3, 3));
        assert!(config.slot(3).admits(0));
        assert!(config.slot(3).admits(2));
        assert!(!config.slot(3).admits(3));
        assert!(!config.slot(3).admits(64));
        assert!(config.set_cap(3, 0));
        assert!(!config.slot(3).admits(0));
        assert!(config.set_cap(3, 999));
        assert_eq!(config.slot(3).cap, 64);
        assert!(!config.set_cap(CHEST_SLOTS, 1));
    }

    #[test]
    fn chest_face_math_names_the_output_neighbour() {
        assert_eq!(chest_face_offset([10, 100, 10], "west"), Some([9, 100, 10]));
        assert_eq!(
            chest_face_offset([10, 100, 10], "east"),
            Some([11, 100, 10])
        );
        assert_eq!(
            chest_face_offset([10, 100, 10], "north"),
            Some([10, 100, 9])
        );
        assert_eq!(
            chest_face_offset([10, 100, 10], "south"),
            Some([10, 100, 11])
        );
        assert_eq!(chest_face_offset([10, 100, 10], "up"), Some([10, 101, 10]));
        assert_eq!(chest_face_offset([10, 100, 10], "down"), Some([10, 99, 10]));
        assert_eq!(chest_face_offset([10, 100, 10], "sideways"), None);
        assert_eq!(chest_opposite_face("west"), Some("east"));
        assert_eq!(chest_opposite_face("east"), Some("west"));
        assert_eq!(chest_opposite_face("north"), Some("south"));
        assert_eq!(chest_opposite_face("up"), Some("down"));
        assert_eq!(chest_opposite_face("sideways"), None);
    }

    #[test]
    fn chest_extractable_slots_skip_closed_and_empty_ones() {
        let mut config = ChestConfig::new();
        assert!(config.set_mode(1, ChestMode::Closed));
        assert!(config.set_mode(2, ChestMode::InsertOnly));
        let mut occupied = vec![false; CHEST_SLOTS];
        occupied[0] = true;
        occupied[1] = true;
        occupied[2] = true;
        occupied[3] = true;
        assert_eq!(chest_extractable_slots(&config, &occupied), vec![0, 3]);
    }

    #[test]
    fn the_chest_config_round_trip_through_its_saved_form() {
        let mut config = ChestConfig::new();
        assert!(config.set_mode(5, ChestMode::Closed));
        assert!(config.set_cap(5, 7));
        assert!(config.set_mode(6, ChestMode::InsertOnly));
        config.output_face = "east".to_owned();
        config.extract_items = true;
        let saved = config.saved();
        assert_eq!(ChestConfig::from_saved(&saved), config);
        // A slot the saved form never wrote (bits 0 here means closed, the way
        // the glue passes an unwritten slot) stays closed.
        let mut blank = ChestSaved::default();
        blank.slot_bits[0] = 0;
        blank.slot_caps[0] = 64;
        assert!(!ChestConfig::from_saved(&blank).slot(0).pipes_insert);
    }

    #[test]
    fn chest_status_counts_filled_slots_and_names_the_closed_ones() {
        let mut config = ChestConfig::new();
        assert!(config.set_mode(0, ChestMode::Closed));
        assert!(config.set_mode(9, ChestMode::ExtractOnly));
        config.output_face = "east".to_owned();
        config.extract_items = true;
        let mut occupied = vec![false; CHEST_SLOTS];
        occupied[0] = true;
        occupied[4] = true;
        let status = config.status(&occupied);
        assert_eq!(status.filled, 2);
        assert_eq!(status.slots, CHEST_SLOTS);
        assert_eq!(status.output_face, "east");
        assert!(status.extract_items);
        assert_eq!(status.insert_closed, vec![0, 9]);
    }

    #[test]
    fn transformer_defaults_are_lv_to_lv_out_north() {
        let config = TransformerConfig::new();
        assert_eq!(config.from, TeslaTier::Lv);
        assert_eq!(config.to, TeslaTier::Lv);
        assert_eq!(config.output_face, "north");
        assert!(!config.is_step_up());
        assert_eq!(config.capacity_eu(), 200 * 32);
        assert_eq!(config.capacity_fe(), 64_000);
    }

    #[test]
    fn transformer_capacity_is_200_times_the_higher_tier() {
        assert_eq!(
            transformer_capacity_fe(TeslaTier::Lv, TeslaTier::Mv),
            200 * 128 * i64::from(FE_PER_EU)
        );
        assert_eq!(
            transformer_capacity_fe(TeslaTier::Mv, TeslaTier::Lv),
            200 * 128 * i64::from(FE_PER_EU)
        );
        assert_eq!(
            transformer_capacity_fe(TeslaTier::Hv, TeslaTier::Mv),
            200 * 1_024 * i64::from(FE_PER_EU)
        );
        assert_eq!(
            transformer_capacity_fe(TeslaTier::Ev, TeslaTier::Ev),
            16_384_000
        );
        assert_eq!(
            transformer_capacity_fe_i32(TeslaTier::Sv, TeslaTier::Lv),
            i32::MAX
        );
    }

    #[test]
    fn transformer_output_faces_follow_the_step_direction() {
        // Step-up: only the output face is fed (`EnergyHelper.autoOutput`
        // on `orientation.outputDirection` alone).
        let mut up = TransformerConfig::new();
        up.to = TeslaTier::Mv;
        up.output_face = "west".to_owned();
        assert!(up.is_step_up());
        assert_eq!(up.output_faces(), vec!["west"]);
        // Equal tiers take the other branch: every face but the output.
        let equal = TransformerConfig::new();
        assert!(!equal.is_step_up());
        assert_eq!(
            equal.output_faces(),
            vec!["down", "up", "south", "west", "east"]
        );
        // Step-down likewise, with the new output face left out.
        let mut down = TransformerConfig::new();
        down.from = TeslaTier::Mv;
        down.output_face = "east".to_owned();
        assert!(!down.is_step_up());
        assert_eq!(
            down.output_faces(),
            vec!["down", "up", "north", "south", "west"]
        );
    }

    #[test]
    fn transformer_accepts_only_the_to_tier() {
        let mut config = TransformerConfig::new();
        config.to = TeslaTier::Mv;
        assert!(config.accepts(Some(TeslaTier::Mv)));
        assert!(!config.accepts(Some(TeslaTier::Lv)));
        assert!(!config.accepts(Some(TeslaTier::Hv)));
        assert!(!config.accepts(None));
    }

    #[test]
    fn transformer_neighbour_tiers_name_this_packages_blocks() {
        assert_eq!(
            transformer_neighbour_tier(TESLA_RECEIVER_ID),
            Some(TeslaTier::Lv)
        );
        assert_eq!(
            transformer_neighbour_tier("extended_industrialization:mv_tesla_receiver_hatch"),
            Some(TeslaTier::Mv)
        );
        assert_eq!(
            transformer_neighbour_tier("extended_industrialization:ev_tesla_receiver_hatch"),
            Some(TeslaTier::Ev)
        );
        assert_eq!(transformer_neighbour_tier(MACHINE_ID), Some(TeslaTier::Lv));
        assert_eq!(transformer_neighbour_tier(CHAINER_ID), Some(TeslaTier::Lv));
        assert_eq!(
            transformer_neighbour_tier(TESLA_COIL_ID),
            Some(TeslaTier::Lv)
        );
        assert_eq!(transformer_neighbour_tier(TRANSFORMER_ID), None);
        assert_eq!(transformer_neighbour_tier("minecraft:stone"), None);
    }

    #[test]
    fn transformer_words_and_saved_round_trip() {
        assert_eq!(transformer_tier_from_word("lv"), Some(TeslaTier::Lv));
        assert_eq!(transformer_tier_from_word("mv"), Some(TeslaTier::Mv));
        assert_eq!(transformer_tier_from_word("hv"), Some(TeslaTier::Hv));
        assert_eq!(transformer_tier_from_word("ev"), Some(TeslaTier::Ev));
        assert_eq!(
            transformer_tier_from_word("superconductor"),
            Some(TeslaTier::Sv)
        );
        assert_eq!(transformer_tier_from_word("uu"), None);
        let mut config = TransformerConfig::new();
        config.from = TeslaTier::Lv;
        config.to = TeslaTier::Hv;
        config.output_face = "down".to_owned();
        assert_eq!(TransformerConfig::from_saved(&config.saved()), config);
        // Unwritten/unknown words read back as upstream's fresh defaults.
        let blank = TransformerSaved {
            from: String::new(),
            to: "uu".to_owned(),
            output_face: "sideways".to_owned(),
        };
        let fresh = TransformerConfig::from_saved(&blank);
        assert_eq!(fresh.from, TeslaTier::Lv);
        assert_eq!(fresh.to, TeslaTier::Lv);
        assert_eq!(fresh.output_face, "north");
    }

    #[test]
    fn transformer_status_reports_the_dynamic_capacity() {
        let mut config = TransformerConfig::new();
        config.to = TeslaTier::Mv;
        let status = config.status(25_600);
        assert_eq!(status.energy, 25_600);
        assert_eq!(status.capacity_fe, 256_000);
        assert_eq!(status.from, TeslaTier::Lv);
        assert_eq!(status.to, TeslaTier::Mv);
        assert!(status.step_up);
    }

    #[test]
    fn tool_table_carries_the_jars_capacities_and_damage() {
        let drill = tool_of("extended_industrialization:electric_mining_drill").unwrap();
        assert_eq!(drill.capacity_fe, 98_304_000);
        assert_eq!(drill.attack_damage, 7.0);
        assert!(drill.adjustable_speed && drill.can_do_3by3);
        let saw = tool_of("extended_industrialization:electric_chainsaw").unwrap();
        assert_eq!(saw.capacity_fe, 98_304_000);
        assert_eq!(saw.attack_damage, 9.0);
        assert!(saw.adjustable_speed && !saw.can_do_3by3);
        let saber = tool_of("extended_industrialization:nano_saber").unwrap();
        assert_eq!(saber.capacity_fe, 98_304_000);
        assert_eq!(saber.attack_damage, 14.0);
        assert!(!saber.adjustable_speed && !saber.can_do_3by3);
        let quantum = tool_of("extended_industrialization:nano_quantum_saber").unwrap();
        assert_eq!(quantum.capacity_fe, 0);
        assert_eq!(quantum.attack_damage, 14.0);
        let ultimate = tool_of("extended_industrialization:ultimate_laser_drill").unwrap();
        assert_eq!(ultimate.capacity_fe, 786_432_000);
        assert_eq!(ultimate.attack_damage, 19.0);
        assert!(ultimate.adjustable_speed && ultimate.can_do_3by3);
        assert!(tool_of("minecraft:iron_pickaxe").is_none());
        assert!(tool_of("extended_industrialization:nano_helmet").is_none());
    }

    #[test]
    fn charge_acceptance_clamps_to_the_buffer_room() {
        assert_eq!(charge_accepted(98_304_000, 98_303_990, 20_480), 10);
        assert_eq!(charge_accepted(98_304_000, 98_304_000, 20_480), 0);
        assert_eq!(charge_accepted(98_304_000, 0, 20_480), 20_480);
        assert_eq!(charge_accepted(12_288_000, 12_288_000 - 5, 100), 5);
    }

    #[test]
    fn uncharged_tool_refuses_and_pays_exact_costs() {
        assert_eq!(TOOL_COST_FE, 20_480);
        assert_eq!(TOOL_AREA_COST_FE, 61_440);
        assert_eq!(TOOL_SWEEP_COST_FE, 81_920);
        assert!(!tool_has_energy(ToolKind::Drill, 20_479));
        assert!(tool_has_energy(ToolKind::Drill, 20_480));
        assert!(tool_has_energy(ToolKind::QuantumSaber, 0));
        assert_eq!(tool_mine_charge(ToolKind::Drill, 0, false), (0, false));
        assert_eq!(
            tool_mine_charge(ToolKind::Drill, 20_480, false),
            (20_480, false)
        );
        assert_eq!(
            tool_mine_charge(ToolKind::Ultimate, 61_440, true),
            (61_440, true)
        );
        assert_eq!(
            tool_mine_charge(ToolKind::Ultimate, 20_480, true),
            (20_480, false),
            "a 3x3 tool short of the area price mines single"
        );
        assert_eq!(
            tool_mine_charge(ToolKind::QuantumSaber, 0, false),
            (0, false)
        );
    }

    #[test]
    fn break_speed_is_zero_flat_and_setting_times_ten_charged() {
        assert_eq!(tool_break_speed(ToolKind::Drill, 0, true, 10, false), 0.0);
        assert_eq!(
            tool_break_speed(ToolKind::Drill, 20_480, true, 10, false),
            100.0
        );
        assert_eq!(
            tool_break_speed(ToolKind::Drill, 20_480, true, 10, true),
            25.0
        );
        assert_eq!(
            tool_break_speed(ToolKind::Drill, 20_480, true, 3, false),
            30.0
        );
        assert_eq!(
            tool_break_speed(ToolKind::Drill, 20_480, false, 10, false),
            1.0
        );
        assert_eq!(
            tool_break_speed(ToolKind::QuantumSaber, 0, true, 10, false),
            100.0
        );
    }

    #[test]
    fn tool_modes_cycle_and_carry_the_jars_enchantments() {
        assert_eq!(tool_default_mode(ToolKind::Drill), ToolMode::SilkTouch);
        assert_eq!(
            tool_mode_next(ToolKind::Drill, ToolMode::SilkTouch),
            ToolMode::Fortune
        );
        assert_eq!(
            tool_mode_next(ToolKind::Drill, ToolMode::Fortune),
            ToolMode::SilkTouch
        );
        assert_eq!(
            tool_mode_next(ToolKind::Chainsaw, ToolMode::SilkTouch),
            ToolMode::FortuneLooting
        );
        assert_eq!(
            tool_mode_next(ToolKind::Saber, ToolMode::Looting),
            ToolMode::Beheading
        );
        assert_eq!(
            tool_mode_next(ToolKind::Saber, ToolMode::Beheading),
            ToolMode::Looting
        );
        assert_eq!(
            tool_mode_enchantments(ToolMode::FortuneLooting),
            &[("minecraft:fortune", 3), ("minecraft:looting", 3)]
        );
        assert_eq!(
            tool_mode_enchantments(ToolMode::SilkTouch),
            &[("minecraft:silk_touch", 1)]
        );
        assert!(tool_mode_enchantments(ToolMode::Beheading).is_empty());
    }

    #[test]
    fn suit_table_carries_the_jars_capacities_defence_and_abilities() {
        let helmet = suit_of("extended_industrialization:nano_helmet").unwrap();
        assert_eq!(helmet.capacity_fe, 12_288_000);
        assert_eq!(helmet.defense, 6.0);
        assert_eq!(helmet.toughness, 3.0);
        assert_eq!(helmet.knockback_resistance, 0.1);
        assert_eq!(helmet.slot, "head");
        assert_eq!(helmet.ability, SuitAbility::NightVision);
        assert!(!helmet.quantum);
        let gravi = suit_of("extended_industrialization:nano_gravichestplate").unwrap();
        assert_eq!(gravi.capacity_fe, 167_772_160);
        assert_eq!(gravi.ability, SuitAbility::GraviFlight);
        assert_eq!(gravi.slot, "chest");
        let quantum = suit_of("extended_industrialization:nano_quantum_chestplate").unwrap();
        assert_eq!(quantum.capacity_fe, 0);
        assert_eq!(quantum.defense, 0.0);
        assert_eq!(quantum.ability, SuitAbility::QuantumFlight);
        assert!(quantum.quantum);
        let qboots = suit_of("extended_industrialization:nano_quantum_boots").unwrap();
        assert_eq!(qboots.slot, "feet");
        assert_eq!(qboots.ability, SuitAbility::Step);
        assert!(suit_of("extended_industrialization:nano_saber").is_none());
    }

    #[test]
    fn suit_thresholds_and_tick_costs_match_the_jar() {
        let helmet = suit_of("extended_industrialization:nano_helmet").unwrap();
        assert!(!suit_has_energy(&helmet, 10_239));
        assert!(suit_has_energy(&helmet, 10_240));
        let qhelmet = suit_of("extended_industrialization:nano_quantum_helmet").unwrap();
        assert!(suit_has_energy(&qhelmet, 0));
        assert_eq!(suit_tick_cost_fe(&helmet, false), 40);
        let legs = suit_of("extended_industrialization:nano_leggings").unwrap();
        assert_eq!(suit_tick_cost_fe(&legs, false), 20);
        let boots = suit_of("extended_industrialization:nano_boots").unwrap();
        assert_eq!(suit_tick_cost_fe(&boots, false), 20);
        let gravi = suit_of("extended_industrialization:nano_gravichestplate").unwrap();
        assert_eq!(suit_tick_cost_fe(&gravi, false), 0);
        assert_eq!(suit_tick_cost_fe(&gravi, true), 10_240);
        let qchest = suit_of("extended_industrialization:nano_quantum_chestplate").unwrap();
        assert_eq!(suit_tick_cost_fe(&qchest, true), 0);
        let chest = suit_of("extended_industrialization:nano_chestplate").unwrap();
        assert_eq!(suit_tick_cost_fe(&chest, true), 0);
        assert_eq!(SUIT_DAMAGE_FE, 10_240);
    }

    #[test]
    fn strip_and_flatten_tables_match_vanilla_tool_actions() {
        assert_eq!(
            stripped_id("minecraft:oak_log"),
            Some("minecraft:stripped_oak_log")
        );
        assert_eq!(
            stripped_id("minecraft:crimson_stem"),
            Some("minecraft:stripped_crimson_stem")
        );
        assert_eq!(
            stripped_id("minecraft:bamboo_block"),
            Some("minecraft:stripped_bamboo_block")
        );
        assert_eq!(stripped_id("minecraft:stone"), None);
        assert_eq!(
            flattened_id("minecraft:grass_block"),
            Some("minecraft:dirt_path")
        );
        assert_eq!(
            flattened_id("minecraft:podzol"),
            Some("minecraft:dirt_path")
        );
        assert_eq!(
            flattened_id("minecraft:mycelium"),
            Some("minecraft:dirt_path")
        );
        assert_eq!(
            flattened_id("minecraft:coarse_dirt"),
            Some("minecraft:dirt_path")
        );
        assert_eq!(
            flattened_id("minecraft:rooted_dirt"),
            Some("minecraft:dirt_path")
        );
        assert_eq!(flattened_id("minecraft:stone"), None);
    }

    fn burn_times(item: &str) -> i32 {
        match item {
            "minecraft:coal" => 1600,
            "minecraft:oak_planks" => 300,
            "minecraft:lava_bucket" => 20_000,
            _ => 0,
        }
    }

    #[test]
    fn steam_chainsaw_fill_fuel_and_burn_match_the_jar() {
        assert_eq!(STEAM_FULL_WATER, 18_000);
        assert_eq!(STEAM_DRAIN_PER_TICK, 5);
        assert_eq!(STEAM_ATTACK_DAMAGE, 7.0);
        let mut saw = SteamChainsaw::new();
        assert!(saw.silk_touch, "the jar component default is silk on");
        assert_eq!(saw.water, 0);
        assert!(!saw.can_use(&burn_times), "dry saw cannot be used");
        assert!(saw.fill_water());
        assert_eq!(saw.water, STEAM_FULL_WATER);
        assert!(
            !saw.fill_water(),
            "already full: the jar sets nothing again"
        );
        assert!(!saw.can_use(&burn_times), "water alone is not usable");
        assert_eq!(saw.insert_fuel("minecraft:stone", 1, 64, &burn_times), 0);
        assert_eq!(saw.insert_fuel("minecraft:coal", 2, 64, &burn_times), 2);
        assert_eq!(
            saw.insert_fuel("minecraft:oak_planks", 1, 64, &burn_times),
            0
        );
        assert_eq!(saw.insert_fuel("minecraft:coal", 100, 64, &burn_times), 62);
        assert!(saw.can_use(&burn_times));
        assert!(saw.use_fuel(&burn_times), "first use lights one coal");
        assert_eq!(saw.burn_ticks, 1600);
        assert_eq!(saw.max_burn_ticks, 1600);
        assert_eq!(saw.fuel_count, 63);
        assert!(
            !saw.use_fuel(&burn_times),
            "already burning: no second fuel"
        );
        assert_eq!(saw.fuel_count, 63);
        saw.tick();
        assert_eq!(saw.burn_ticks, 1595);
        assert_eq!(saw.water, STEAM_FULL_WATER - 5);
        for _ in 0..320 {
            saw.tick();
        }
        assert_eq!(saw.burn_ticks, 0);
        assert_eq!(saw.max_burn_ticks, 0);
        assert_eq!(saw.water, STEAM_FULL_WATER - 1600);
        assert!(saw.can_use(&burn_times), "stored coal relights it");
        saw.water = 0;
        assert!(!saw.can_use(&burn_times), "no water: never usable");
        assert!(!saw.use_fuel(&burn_times));
        assert_eq!(steam_break_speed(false, true), 0.0);
        assert_eq!(steam_break_speed(true, true), 8.0);
        assert_eq!(steam_break_speed(true, false), 1.0);
        assert_eq!(saw.water_percent(), 0);
        saw.water = 9000;
        assert_eq!(saw.water_percent(), 50);
    }

    #[test]
    fn robot_feeder_numbers_match_the_jar() {
        assert_eq!(FEEDER_CAPACITY_FE, 655_360);
        assert_eq!(FEEDER_EAT_COST_FE, 2_560);
        assert_eq!(FEEDER_TRIGGER_LEVEL, 18);
        assert_eq!(CANNED_NUTRITION, 2);
        assert_eq!(CANNED_SATURATION_MODIFIER, 0.3);
        assert!(feeder_should_feed(18, FEEDER_EAT_COST_FE));
        assert!(feeder_should_feed(0, FEEDER_CAPACITY_FE));
        assert!(!feeder_should_feed(19, FEEDER_CAPACITY_FE));
        assert!(!feeder_should_feed(20, FEEDER_CAPACITY_FE));
        assert!(!feeder_should_feed(10, FEEDER_EAT_COST_FE - 1));
        assert_eq!(feeder_level_after(10), 12);
        assert_eq!(feeder_level_after(19), 20);
        assert_eq!(feeder_level_after(20), 20);
    }
}
