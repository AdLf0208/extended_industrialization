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

/// The canning recipes this slice carries: the jar's two water recipes.
///
/// `data/extended_industrialization/recipe/canning_machine/{filling,emptying}/minecraft/water_bottle.json`,
/// every `eu`, `duration` and amount copied. The jar's honey pair is not here: honey is a mod
/// fluid, and the pin's `native_fluid_insert` takes only water and lava, so a tank cannot be
/// filled with it (recorded as `blocked(mod-fluid-tank)` in notes.md). The machine's
/// runtime-generated families (canned food, every bucket) are not data, so they are not carried.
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
];

#[cfg(test)]
mod tests {
    use super::*;

    /// A bench the machine works on: two input slots, two output slots, and the machine's two
    /// tanks. It is the glue's view without the game.
    #[derive(Debug, Default)]
    struct Bench {
        inputs: Vec<(ItemSpec, u32)>,
        outputs: Vec<(ItemSpec, u32)>,
        tanks: [(Option<String>, i32); 2],
    }

    impl Bench {
        /// A machine with nothing in it.
        fn new() -> Self {
            Self::default()
        }

        /// A bench with `item` x`count` in the input slots.
        fn with_input(mut self, item: ItemSpec, count: u32) -> Self {
            self.inputs.push((item, count));
            self
        }

        /// A bench with `mb` of `fluid` in tank `tank`.
        fn with_fluid(mut self, tank: usize, fluid: &str, mb: i32) -> Self {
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
            2,
            "the jar's canning machine has two water recipes"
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
}
