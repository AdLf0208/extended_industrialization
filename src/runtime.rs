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
    /// How many of the item named `item` (carrying potion `potion`, if named) the input
    /// slots hold. The runtime-resolved candidates name their items from the game's own
    /// data at run time, so they cannot borrow a `static` [`ItemSpec`]; these four reads
    /// are the same four by name.
    fn count_named(&self, item: &str, potion: Option<&str>) -> u32;
    /// Takes up to `amount` of the named item from the input slots, answering how many.
    fn take_named(&mut self, item: &str, potion: Option<&str>, amount: u32) -> u32;
    /// How many of `amount` of the named item fit in the output slots.
    fn room_named(&self, item: &str, potion: Option<&str>, amount: u32) -> u32;
    /// Puts `amount` of the named item into the output slots, answering how many did not fit.
    fn put_named(&mut self, item: &str, potion: Option<&str>, amount: u32) -> u32;
    /// The generated canning row the current inputs name, resolved from the game's data
    /// at run time by the glue (see the mojangtables gate): a canned-food row from the
    /// food component, or a bucket fill/empty row from the fluid's bucket item. `None`
    /// where nothing resolves.
    fn generated_canning(&self) -> Option<CanningCandidate> {
        None
    }
    /// The generated canning row with this candidate id, re-derived the same way, so a
    /// run in progress finishes into the row it started from.
    fn generated_canning_by_id(&self, _id: &str) -> Option<CanningCandidate> {
        None
    }
    /// The generated composter row the current inputs name (the input item's composting
    /// chance, resolved by the glue), if any.
    fn generated_compost(&self) -> Option<CompostCandidate> {
        None
    }
    /// The generated composter row with this candidate id.
    fn generated_compost_by_id(&self, _id: &str) -> Option<CompostCandidate> {
        None
    }
    /// The generated brewery row the current inputs name, from the brewing recipes in
    /// force (read by the glue from the game's recipe table at run time), if any.
    fn generated_brewery(&self) -> Option<BreweryCandidate> {
        None
    }
    /// The generated brewery row with this candidate id.
    fn generated_brewery_by_id(&self, _id: &str) -> Option<BreweryCandidate> {
        None
    }
    /// The smelting row the current input names, from the smelting recipes in force
    /// (read by the glue at run time), if any. The macerator rows stay a table: they are
    /// MI's own recipe files, which no player's game carries without MI.
    fn generated_batch(&self) -> Option<BatchCandidate> {
        None
    }
    /// The smelting row with this candidate id.
    fn generated_batch_by_id(&self, _id: &str) -> Option<BatchCandidate> {
        None
    }
}

/// An item named by a runtime-resolved candidate: the item id and the
/// `minecraft:potion_contents.potion` value it must carry, if any. Owned, because the
/// glue builds it from the game's data at run time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedSpec {
    /// The item id.
    pub item: String,
    /// The potion it must carry, if any.
    pub potion: Option<String>,
}

impl OwnedSpec {
    /// The plain item, with no component requirement.
    pub fn plain(item: &str) -> Self {
        Self {
            item: item.to_owned(),
            potion: None,
        }
    }

    /// An item carrying a named potion.
    pub fn with_potion(item: &str, potion: &str) -> Self {
        Self {
            item: item.to_owned(),
            potion: Some(potion.to_owned()),
        }
    }
}

/// A generated canning row resolved at run time (the mojangtables gate): the same shape
/// as a jar row in [`RECIPES`], built by the glue from the game's food components and
/// fluid buckets instead of a shipped table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanningCandidate {
    /// The candidate id the run saves (`generated:...`, see the id constructors below).
    pub id: String,
    /// EU a tick before the tier's base rate and the overclock.
    pub eu: i32,
    /// Ticks at `eu` before the overclock.
    pub duration: i32,
    /// What one run takes, at the start.
    pub item_inputs: Vec<(OwnedSpec, u32)>,
    /// What it takes from the input tank, at the start.
    pub fluid_inputs: Vec<(String, i32)>,
    /// What it puts in the output tank, at the end.
    pub fluid_outputs: Vec<(String, i32)>,
    /// What one run gives, at the end.
    pub item_outputs: Vec<(OwnedSpec, u32)>,
}

impl CanningCandidate {
    /// The energy one run costs, `eu * duration`, overclock or not.
    pub fn total_eu(&self) -> i64 {
        i64::from(self.eu) * i64::from(self.duration)
    }

    /// Whether one run can start: inputs present, every output has room.
    pub fn can_start(
        &self,
        ports: &dyn Ports,
        in_tank: usize,
        out_tank: usize,
        max_eu: i32,
    ) -> bool {
        self.eu <= max_eu
            && self.item_inputs.iter().all(|(item, amount)| {
                ports.count_named(&item.item, item.potion.as_deref()) >= *amount
            })
            && self
                .fluid_inputs
                .iter()
                .all(|(fluid, amount)| ports.fluid(in_tank, fluid) >= *amount)
            && self.item_outputs.iter().all(|(item, amount)| {
                ports.room_named(&item.item, item.potion.as_deref(), *amount) >= *amount
            })
            && self
                .fluid_outputs
                .iter()
                .all(|(fluid, amount)| ports.fluid_room(out_tank, fluid, *amount) >= *amount)
    }

    /// Takes one run's inputs at the start.
    pub fn take_inputs(&self, ports: &mut dyn Ports, in_tank: usize) {
        for (item, amount) in &self.item_inputs {
            ports.take_named(&item.item, item.potion.as_deref(), *amount);
        }
        for (fluid, amount) in &self.fluid_inputs {
            ports.take_fluid(in_tank, fluid, *amount);
        }
    }

    /// Gives one run's outputs at the end.
    pub fn apply_outputs(&self, ports: &mut dyn Ports, out_tank: usize) {
        for (item, amount) in &self.item_outputs {
            let leftover = ports.put_named(&item.item, item.potion.as_deref(), *amount);
            debug_assert_eq!(leftover, 0, "an item output without room is lost");
        }
        for (fluid, amount) in &self.fluid_outputs {
            let leftover = ports.put_fluid(out_tank, fluid, *amount);
            debug_assert_eq!(leftover, 0, "a fluid output without room is lost");
        }
    }
}

/// A generated composter row resolved at run time: `amount` of item `item` in, two bone
/// meal out, 2 EU x 100 ticks, no fluids (`ComposterMachineRecipeType.generate`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompostCandidate {
    /// The candidate id the run saves.
    pub id: String,
    /// The compostable item it takes.
    pub item: String,
    /// How many of it one run takes.
    pub amount: u32,
}

/// A generated brewery row resolved at run time from the brewing recipes in force: four
/// of the base potion and one reagent in, four of the brewed potion out, 1 mB of
/// blazing essence in, 4 EU x 100 ticks (`BreweryMachineRecipeType.generate`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreweryCandidate {
    /// The candidate id the run saves (it names the brewing recipe it came from).
    pub id: String,
    /// The base potion one run takes four of.
    pub input: OwnedSpec,
    /// The reagent one run takes.
    pub reagent: String,
    /// The potion one run gives four of.
    pub output: OwnedSpec,
}

impl BreweryCandidate {
    /// The energy one run costs, `eu * duration`, overclock or not.
    pub fn total_eu(&self) -> i64 {
        i64::from(BREWERY_EU) * i64::from(BREWERY_DURATION)
    }

    /// Whether one run can start on `ports` at `tier`.
    pub fn can_start(&self, ports: &dyn Ports, tier: BreweryTier) -> bool {
        ports.count_named(&self.input.item, self.input.potion.as_deref()) >= BREWERY_INPUT_COUNT
            && ports.count_named(&self.reagent, None) >= 1
            && ports.fluid(tier.in_tank(), BLAZING_ESSENCE) >= BREWERY_ESSENCE_MB
            && ports.room_named(
                &self.output.item,
                self.output.potion.as_deref(),
                BREWERY_OUTPUT_COUNT,
            ) >= BREWERY_OUTPUT_COUNT
    }

    /// Takes one run's inputs at the start.
    pub fn take_inputs(&self, ports: &mut dyn Ports, tier: BreweryTier) {
        ports.take_named(
            &self.input.item,
            self.input.potion.as_deref(),
            BREWERY_INPUT_COUNT,
        );
        ports.take_named(&self.reagent, None, 1);
        ports.take_fluid(tier.in_tank(), BLAZING_ESSENCE, BREWERY_ESSENCE_MB);
    }

    /// Gives one run's outputs at the end.
    pub fn apply_outputs(&self, ports: &mut dyn Ports) {
        let leftover = ports.put_named(
            &self.output.item,
            self.output.potion.as_deref(),
            BREWERY_OUTPUT_COUNT,
        );
        debug_assert_eq!(leftover, 0, "an item output without room is lost");
    }
}

/// A smelting row resolved at run time from the smelting recipes in force, at MI's
/// conversion (2 EU x the recipe's cooking time): the candidate form of a
/// [`BatchRecipe`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchCandidate {
    /// The candidate id the run saves (it names the smelting recipe and the input item).
    pub id: String,
    /// The item one run takes.
    pub input: String,
    /// How many of it one run takes (a smelting recipe takes one).
    pub input_amount: u32,
    /// The item one run gives.
    pub output: String,
    /// How many of it one run gives.
    pub output_amount: u32,
    /// EU a tick before the batch transform (MI's flat 2, see [`SMELTING_EU`]).
    pub eu: i32,
    /// Ticks at `eu` before the transform (the cooking time).
    pub duration: i32,
}

impl BatchCandidate {
    /// The energy one run costs before the batch transform, `eu * duration`.
    pub fn total_eu(&self) -> i64 {
        i64::from(self.eu) * i64::from(self.duration)
    }
}

/// The saved id prefix every runtime-resolved candidate carries, so a run in progress is
/// told from a jar row at a glance (and told apart across families by the kind word).
pub const GENERATED_ID_PREFIX: &str = "generated:";

/// The jar's `generated_recipes_blacklist/canning_food` tag: neither item generates a
/// canned-food row upstream. EI's own data file (its blacklist, not Mojang's), read by
/// the glue before it derives a canned candidate from a food component.
pub const CANNED_FOOD_BLACKLIST: [&str; 2] = [
    "extended_industrialization:canned_food",
    "minecraft:ominous_bottle",
];

/// The candidate id a canned-food run saves, naming its food item.
pub fn canned_candidate_id(food: &str) -> String {
    format!("{GENERATED_ID_PREFIX}canned_food|{food}")
}

/// The candidate id a bucket-filling run saves, naming its fluid.
pub fn bucket_fill_candidate_id(fluid: &str) -> String {
    format!("{GENERATED_ID_PREFIX}bucket_fill|{fluid}")
}

/// The candidate id a bucket-emptying run saves, naming its filled bucket item.
pub fn bucket_empty_candidate_id(bucket_item: &str) -> String {
    format!("{GENERATED_ID_PREFIX}bucket_empty|{bucket_item}")
}

/// The candidate id a generated composter run saves, naming its compostable item.
pub fn compost_candidate_id(item: &str) -> String {
    format!("{GENERATED_ID_PREFIX}compost|{item}")
}

/// The candidate id a generated brewery run saves, naming its brewing recipe.
pub fn brewing_candidate_id(recipe_id: &str) -> String {
    format!("{GENERATED_ID_PREFIX}brewing|{recipe_id}")
}

/// The candidate id a smelting run saves, naming its smelting recipe and its input item.
pub fn smelting_candidate_id(recipe_id: &str, input: &str) -> String {
    format!("{GENERATED_ID_PREFIX}smelting|{recipe_id}|{input}")
}

/// The suffix after `generated:<kind>|` in a candidate id, if the id is of that kind.
pub fn generated_candidate_suffix<'a>(id: &'a str, kind: &str) -> Option<&'a str> {
    id.strip_prefix(&format!("{GENERATED_ID_PREFIX}{kind}|"))
}

/// How many tin cans one canned-food run takes for a food of `nutrition`:
/// `ceil(nutrition / 2)` (`CanningMachineRecipeType`), `None` for a non-food.
pub fn canned_tin_count(nutrition: i32) -> Option<u32> {
    if nutrition <= 0 {
        return None;
    }
    Some(u32::try_from(nutrition).ok()?.div_ceil(2))
}

/// How many of a compostable item one generated run takes, from its resolved composting
/// chance: upstream's `max(1, floor((8 / chance) / 2))`, `None` where the chance cannot
/// name an amount (not compostable, zero, negative or non-finite).
pub fn compost_candidate_amount(chance: f32) -> Option<u32> {
    if !(chance > 0.0 && chance.is_finite()) {
        return None;
    }
    Some(compost_amount_needed(chance))
}

/// The fluid id a filled bucket item *candidate* names: `minecraft:water_bucket`
/// becomes `minecraft:water`. A search key only: the glue confirms it against the
/// game's own fluid-to-bucket read before any row forms from it.
pub fn bucket_fluid_candidate(item_id: &str) -> Option<String> {
    let stem = item_id.strip_suffix("_bucket")?;
    (!stem.is_empty()).then(|| stem.to_owned())
}

/// The EU a tick a smelting row asks for at the furnace tiers: MI's conversion of a
/// vanilla smelting recipe is a flat 2 EU a tick for the recipe's cooking time, so a
/// run totals `2 * cooking_time` EU (see [`BatchCandidate::total_eu`]).
pub const SMELTING_EU: i32 = 2;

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
#[derive(Debug, Clone, PartialEq, Eq, Default)]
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
    /// The active runtime-resolved candidate's id, when the run came from the game's
    /// data instead of the jar table. The glue persists it beside the saved state and
    /// restores it with [`restore_generated`](Self::restore_generated) before a tick.
    pub active_generated: Option<String>,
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
            active_generated: None,
        }
    }

    /// Restores a runtime-resolved run the glue persisted beside the saved state: its
    /// candidate id and the run's EU counters, clamped as `from_saved` clamps them.
    pub fn restore_generated(
        &mut self,
        id: String,
        used_eu: i64,
        recipe_energy: i64,
        recipe_max_eu: i64,
    ) {
        self.active = None;
        self.active_generated = Some(id);
        self.used_eu = used_eu.max(0);
        self.recipe_energy = recipe_energy.max(0);
        self.recipe_max_eu = recipe_max_eu.max(0);
    }

    /// The active recipe's id, jar row or runtime-resolved candidate.
    pub fn active_id(&self) -> Option<&str> {
        self.active.or(self.active_generated.as_deref())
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
            let locked_candidate = if self.efficiency > 0 {
                self.active_generated
                    .as_deref()
                    .and_then(|id| ports.generated_canning_by_id(id))
                    .filter(|found| found.can_start(ports, INPUT_TANK, OUTPUT_TANK, MAX_EU))
            } else {
                None
            };
            let candidate = locked
                .filter(|found| can_start(found, ports))
                .map(FoundCanning::Jar)
                .or_else(|| locked_candidate.map(FoundCanning::Candidate))
                .or_else(|| {
                    RECIPES
                        .iter()
                        .find(|recipe| recipe.eu <= MAX_EU && can_start(recipe, ports))
                        .map(FoundCanning::Jar)
                })
                .or_else(|| {
                    ports
                        .generated_canning()
                        .filter(|found| found.can_start(ports, INPUT_TANK, OUTPUT_TANK, MAX_EU))
                        .map(FoundCanning::Candidate)
                });
            if let Some(found) = candidate {
                let (found_id, found_eu, found_total) = found.summary();
                if self.active_id() != Some(found_id.as_str()) || self.efficiency == 0 {
                    self.max_efficiency = max_efficiency_ticks_eu(found_eu, found_total);
                    // `CrafterComponent` clamps the earned ticks to the new recipe's own maximum
                    // when the tier or recipe changes.
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                found.take_inputs(ports);
                match found {
                    FoundCanning::Jar(recipe) => {
                        self.active = Some(recipe.id);
                        self.active_generated = None;
                    }
                    FoundCanning::Candidate(candidate) => {
                        self.active = None;
                        self.active_generated = Some(candidate.id);
                    }
                }
                self.used_eu = 0;
                self.recipe_energy = found_total;
                self.recipe_max_eu = recipe_max_eu(found_eu, self.recipe_energy, self.efficiency);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        let jar_found = self.active.and_then(recipe);
        let candidate_found = if jar_found.is_none() {
            self.active_generated
                .as_deref()
                .and_then(|id| ports.generated_canning_by_id(id))
        } else {
            None
        };
        if jar_found.is_none()
            && candidate_found.is_none()
            && (self.active.is_some() || self.active_generated.is_some())
        {
            // The recipe is no longer in force (a datapack removed it): upstream resets
            // `usedEnergy` for a lost recipe.
            self.active = None;
            self.active_generated = None;
            self.used_eu = 0;
            self.recipe_energy = 0;
            self.recipe_max_eu = 0;
        }
        let found = match (jar_found, &candidate_found) {
            (Some(recipe), _) => Some(FoundCanning::Jar(recipe)),
            (None, Some(candidate)) => Some(FoundCanning::Candidate(candidate.clone())),
            (None, None) => None,
        };
        if let Some(found) = found {
            let found_eu = found.summary().1;
            self.recipe_max_eu = recipe_max_eu(found_eu, self.recipe_energy, self.efficiency);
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
                    match &found {
                        FoundCanning::Jar(recipe) => apply_outputs(recipe, ports),
                        FoundCanning::Candidate(candidate) => {
                            candidate.apply_outputs(ports, OUTPUT_TANK)
                        }
                    }
                    self.used_eu = 0;
                    finished = true;
                    crafted = match &found {
                        FoundCanning::Jar(recipe) => Some(recipe.id),
                        FoundCanning::Candidate(_) => None,
                    };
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
            self.active_generated = None;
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

    /// The shared cable-tier vocabulary this panel's voltage names (the one
    /// [`transformer_neighbour_tier`] answers neighbours in).
    #[must_use]
    pub const fn cable_tier(self) -> TeslaTier {
        match self {
            Self::Lv => TeslaTier::Lv,
            Self::Mv => TeslaTier::Mv,
            Self::Hv => TeslaTier::Hv,
        }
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

/// The faces a panel's output direction may name.
pub const PANEL_FACES: &[&str] = &["north", "south", "west", "east", "up", "down"];
/// A fresh panel's output face: `OrientationComponent`'s default before a placer
/// turns it (`onPlaced` sets it to the placer's view, down for this machine).
pub const PANEL_DEFAULT_OUTPUT: &str = "north";

/// A solar panel's saved configuration, as two words in its block entity's compound:
/// upstream saves `OrientationComponent`'s `outputDirection` and the
/// `RedstoneControlComponent`'s module stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelSaved {
    /// The output face's word (default north).
    pub output_face: String,
    /// The redstone mode's word (default none: no module fitted).
    pub redstone: String,
}

impl Default for PanelSaved {
    fn default() -> Self {
        Self {
            output_face: PANEL_DEFAULT_OUTPUT.to_owned(),
            redstone: String::new(),
        }
    }
}

/// One solar panel's configuration: where its buffer auto-outputs
/// (`EnergyHelper.autoOutput(this, orientation, tier, extractable)`) and how its
/// redstone control gates the generator (`doAllowNormalOperation`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelConfig {
    /// The configured output face's word.
    pub output_face: String,
    /// The redstone control's signal polarity.
    pub redstone: RedstoneControl,
}

impl Default for PanelConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl PanelConfig {
    /// A fresh panel: output north, no redstone module fitted.
    #[must_use]
    pub fn new() -> Self {
        Self {
            output_face: PANEL_DEFAULT_OUTPUT.to_owned(),
            redstone: RedstoneControl::Ignore,
        }
    }

    /// The configuration a saved form describes; an unknown face reads as north
    /// and an unknown mode as no module.
    #[must_use]
    pub fn from_saved(saved: &PanelSaved) -> Self {
        Self {
            output_face: if PANEL_FACES.contains(&saved.output_face.as_str()) {
                saved.output_face.clone()
            } else {
                PANEL_DEFAULT_OUTPUT.to_owned()
            },
            redstone: RedstoneControl::from_word(&saved.redstone)
                .unwrap_or(RedstoneControl::Ignore),
        }
    }

    /// The saved form of this configuration.
    #[must_use]
    pub fn saved(&self) -> PanelSaved {
        PanelSaved {
            output_face: self.output_face.clone(),
            redstone: self.redstone.word().to_owned(),
        }
    }

    /// Whether the generator may tick at this neighbor signal
    /// (`redstoneControl.doAllowNormalOperation(this)`).
    #[must_use]
    pub const fn allows(&self, has_signal: bool) -> bool {
        self.redstone.allows(has_signal)
    }
}

/// FE a panel's auto-output moves in one tick: `EnergyStorageUtil.move` takes
/// from the buffer no more than the neighbour's room, so the smaller of the two
/// (both non-negative; a negative saved value reads as empty).
#[must_use]
pub fn panel_auto_output(energy: i32, room: i32) -> i32 {
    energy.max(0).min(room.max(0))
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

/// The output face a machine pushes its fluids into when its compound carries no word:
/// `OrientationComponent` starts `outputDirection` at north, and the port's saved face
/// defaults to it.
pub const DEFAULT_OUTPUT_FACE: &str = "north";

/// Millibuckets one fluid auto-extract moves out of a machine's output tank in one tick:
/// `MIInventory.autoExtractFluids` hands the neighbour's handler
/// `TransferHelper.tryFluidTransfer(target, source, Integer.MAX_VALUE, true)`, so the
/// neighbour takes what it accepts, never more than the tank holds (a negative saved
/// amount reads as empty).
#[must_use]
pub fn auto_extract_moved(amount: i32, accepted: i32) -> i32 {
    amount.max(0).min(accepted.max(0))
}

/// The fluid and amount a tank keeps after one auto-extract moved `moved` mB out of it:
/// the amount falls, and an emptied tank forgets its fluid.
#[must_use]
pub fn tank_after_push(fluid: Option<&str>, amount: i32, moved: i32) -> (Option<String>, i32) {
    let amount = amount.max(0);
    let left = amount - auto_extract_moved(amount, moved);
    if left == 0 {
        (None, 0)
    } else {
        (fluid.map(str::to_owned), left)
    }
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

/// The electric honey extractor's state: its buffer, the pumping ticks banked toward the
/// next harvest (`pumpingTicks`, saved upstream) and its redstone control module
/// (`RedstoneControlComponent`). The tank and the hive belong to the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Extractor {
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// Ticks paid toward the next harvest.
    pub pumping_ticks: i32,
    /// The fitted redstone control module's polarity; no module always allows.
    pub redstone: RedstoneControl,
}

impl Extractor {
    /// The extractor a saved compound describes, clamped to what upstream can reach, with
    /// no redstone module.
    pub fn from_saved(energy: i32, pumping_ticks: i32) -> Self {
        Self {
            energy: energy.clamp(0, EXTRACTOR_CAPACITY_FE),
            pumping_ticks: pumping_ticks.clamp(0, EXTRACTOR_PUMPING_TICKS - 1),
            redstone: RedstoneControl::Ignore,
        }
    }

    /// The extractor with this redstone module fitted (its saved module stack reads it).
    #[must_use]
    pub fn with_redstone(mut self, redstone: RedstoneControl) -> Self {
        self.redstone = redstone;
        self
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
    /// only when the whole amount fits. Upstream wraps the whole tick in its
    /// `RedstoneControlComponent` (`doAllowNormalOperation`), so a module that does not allow
    /// normal operation at `has_signal` banks no pumping ticks, spends no FE and takes no
    /// level. Upstream's `operate` drops the level before measuring
    /// the room, so a full tank eats the level for nothing; that defect is fixed here (see
    /// notes.md): no room for the whole harvest, no level taken.
    pub fn tick(&mut self, ports: &mut dyn ExtractorPorts, has_signal: bool) -> ExtractorTick {
        let mut tick = ExtractorTick::default();
        if !self.redstone.allows(has_signal) {
            return tick;
        }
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

/// The electric waste collector's state: its buffer, the pumping ticks banked toward the
/// next harvest (`pumpingTicks`, saved upstream) and its redstone control module
/// (`RedstoneControlComponent`, the electric twin only). The tank and the animals belong
/// to the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WasteCollector {
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// Ticks paid toward the next harvest.
    pub pumping_ticks: i32,
    /// The fitted redstone control module's polarity; no module always allows.
    pub redstone: RedstoneControl,
}

impl WasteCollector {
    /// The collector a saved compound describes, clamped to what upstream can reach, with
    /// no redstone module.
    pub fn from_saved(energy: i32, pumping_ticks: i32) -> Self {
        Self {
            energy: energy.clamp(0, WASTE_BUFFER_FE),
            pumping_ticks: pumping_ticks.clamp(0, WASTE_PUMPING_TICKS - 1),
            redstone: RedstoneControl::Ignore,
        }
    }

    /// The collector with this redstone module fitted (its saved module stack reads it).
    #[must_use]
    pub fn with_redstone(mut self, redstone: RedstoneControl) -> Self {
        self.redstone = redstone;
        self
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
    /// as upstream's `canOperate` caps the count at `MAX_ANIMALS`. Upstream's electric twin
    /// wraps the whole tick in its `RedstoneControlComponent` (`doAllowNormalOperation`), so a
    /// module that does not allow normal operation at `has_signal` banks no pumping ticks and
    /// spends no FE.
    pub fn tick(&mut self, ports: &mut dyn WastePorts, has_signal: bool) -> WasteTick {
        let mut tick = WasteTick::default();
        if !self.redstone.allows(has_signal) {
            return tick;
        }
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
/// One hydrate's water cost (`FarmerComponent.consumeWater`: 50 mB of water a tile).
pub const HYDRATE_WATER_MB: i32 = 50;
/// Farmland's maximum `moisture` (`FarmBlock.MAX_MOISTURE`): a tile already at it is left alone.
pub const FARMLAND_MAX_MOISTURE: i32 = 7;

/// The output slots a farmer's auto-extract tick pushes, in slot order: the occupied slots
/// among its two item outputs (`MIInventory.autoExtractItems` walks the whole inventory; the
/// input pair is never pushed).
#[must_use]
pub fn farmer_extractable_slots(occupied: &[bool]) -> Vec<usize> {
    (INPUT_SLOTS..SLOTS)
        .filter(|index| occupied.get(*index).copied().unwrap_or(false))
        .collect()
}

/// The count a pushed stack keeps after the neighbour took `moved`: `None` when it emptied
/// (`ItemStack.split`'s remainder).
#[must_use]
pub fn stack_after_push(count: u32, moved: u32) -> Option<u32> {
    let left = count.saturating_sub(moved.min(count));
    (left > 0).then_some(left)
}

/// The adjusted capacity a fresh farmer input slot carries (`ConfigurableItemStack`:
/// `adjustedCapacity` starts at 64, clamped to `0..=64` by the GUI stepper).
pub const FARMER_DEFAULT_CAP: u32 = CHEST_DEFAULT_CAP;

/// The six face words in `Direction` number order (down, up, north, south, west, east).
pub const FARMER_FACES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];

/// The adjusted capacity of farmer slot `slot`, defaulting to 64 clamped to `0..=64`.
#[must_use]
pub fn farmer_slot_cap(caps: &[u32], slot: usize) -> u32 {
    caps.get(slot)
        .copied()
        .unwrap_or(FARMER_DEFAULT_CAP)
        .min(FARMER_DEFAULT_CAP)
}

/// Step an adjusted capacity by `delta`, clamped to `0..=64` (the GUI capacity stepper).
#[must_use]
pub fn farmer_cap_step(cap: u32, delta: i32) -> u32 {
    let base = i64::from(cap.min(FARMER_DEFAULT_CAP));
    let stepped = base.saturating_add(i64::from(delta));
    stepped.clamp(0, i64::from(FARMER_DEFAULT_CAP)) as u32
}

/// Cycle the saved output face through the six `Direction` words by `delta` (the GUI face button).
#[must_use]
pub fn farmer_face_cycle(face: &str, delta: i32) -> &'static str {
    let index = FARMER_FACES
        .iter()
        .position(|word| *word == face)
        .unwrap_or(2); // north upstream's OrientationComponent default
    let len = i32::try_from(FARMER_FACES.len()).unwrap_or(6);
    let next = (index as i32 + delta).rem_euclid(len);
    FARMER_FACES[next as usize]
}

/// Whether an automation insert may enter a slot holding `held` under `cap`
/// (`MIStorage.insert` / `can_place_item` reading `adjustedCapacity`).
#[must_use]
pub fn farmer_cap_admits(cap: u32, held: u32) -> bool {
    held < cap.min(FARMER_DEFAULT_CAP)
}

/// What the 26.3 hoe transformer makes of one disc tile
/// (`data/minecraft/block_transformer/hoe.json`): the tilling task fakes a diamond hoe, so
/// a tile changes exactly as a player's hoe would change it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmerTill {
    /// The tile becomes farmland at moisture 0 (the hoe's farmland rule).
    Farmland,
    /// The tile becomes plain dirt (the hoe's coarse-dirt and rooted-dirt rules).
    Dirt,
}

impl FarmerTill {
    /// The block id the tile becomes.
    pub const fn block_id(self) -> &'static str {
        match self {
            Self::Farmland => "minecraft:farmland",
            Self::Dirt => "minecraft:dirt",
        }
    }
}

/// One disc tile the tilling task may change: its position and what the hoe makes of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FarmerTillCell {
    pub pos: [i32; 3],
    pub result: FarmerTill,
}

/// What a diamond hoe's till makes of a disc tile at 26.3, or `None` when the hoe would
/// change nothing: upstream's task gates on `BlockTags.DIRT` first and then asks vanilla's
/// `getToolModifiedState(HOE_TILL)`, whose 26.3 data rules are `turns_into_farmland` with
/// air above -> farmland, coarse dirt with air above -> dirt, and rooted dirt -> dirt
/// (`data/minecraft/block_transformer/hoe.json`).
pub fn farmer_till_result(
    block_id: &str,
    above_is_air: bool,
    is_dirt: bool,
    turns_into_farmland: bool,
) -> Option<FarmerTill> {
    if !is_dirt {
        return None;
    }
    if above_is_air && turns_into_farmland {
        return Some(FarmerTill::Farmland);
    }
    if above_is_air && block_id == "minecraft:coarse_dirt" {
        return Some(FarmerTill::Dirt);
    }
    if block_id == "minecraft:rooted_dirt" {
        return Some(FarmerTill::Dirt);
    }
    None
}

/// Random-tick tries one fertilizer charge may make on a crop that is not bonemealable
/// (`EIConfig.farmerFertilizerMaxRandomTicks`, default 80).
pub const FERTILIZER_MAX_RANDOM_TICKS: i32 = 80;

/// One fertilizer's potency: the jar's `fertilizer_potency` fluid data map entry
/// (`FertilizerPotency(tickRate, mbToConsumePerFertilizerTick)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FertilizerPotency {
    /// Process ticks between two grow operations paid by one charge.
    pub tick_rate: i32,
    /// Millibuckets one charge costs.
    pub mb_per_tick: i32,
}

/// The potency of `fluid_id`, if it is a fertilizer: the jar's data map
/// (`data_maps/fluid/fertilizer_potency.json` at the packed jar).
pub fn fertilizer_potency(fluid_id: &str) -> Option<FertilizerPotency> {
    let (tick_rate, mb_per_tick) = match fluid_id {
        "extended_industrialization:npk_fertilizer" => (10, 30),
        "extended_industrialization:composted_manure" => (25, 150),
        "extended_industrialization:manure" => (25, 300),
        _ => return None,
    };
    Some(FertilizerPotency {
        tick_rate,
        mb_per_tick,
    })
}

/// One enchantment module's effect at the farmer's fixed LV tier: the jar's
/// `EnchantmentModule` item data map. The LV tier has no `values` entry, so the
/// fallback value applies (level 1, 32 EU for the looting module).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FarmerModule {
    /// The module's item id.
    pub id: &'static str,
    /// The enchantment level it applies to the harvest tool.
    pub level: u32,
    /// Additional EU the farmer pays a tick while it is fitted
    /// (`EnchantmentModuleComponent.getAdditionalEuCost`).
    pub eu_cost: i32,
    /// The enchantments it applies to the harvest tool (`applyEnchantment`).
    pub enchantments: &'static [&'static str],
}

impl FarmerModule {
    /// The looting level among its enchantments (0 when it has none): the level
    /// `LootTableHarvestableBehavior` reads for its drop bonus.
    pub fn looting_level(&self) -> u32 {
        if self.enchantments.contains(&"minecraft:looting") {
            self.level
        } else {
            0
        }
    }
}

/// The module `item_id` names, if this package carries it: the jar's
/// `enchantment_module` item data map at LV, filtered to the farmer tag's members
/// registered here.
pub fn farmer_module_for(item_id: &str) -> Option<FarmerModule> {
    match item_id {
        "extended_industrialization:looting_module" => Some(FarmerModule {
            id: "extended_industrialization:looting_module",
            level: 1,
            eu_cost: 32,
            enchantments: &["minecraft:looting", "minecraft:fortune"],
        }),
        _ => None,
    }
}

/// The jar's `LootTableHarvestableBehavior.applyBonusToDrops`: every drop stack
/// gains one roll in `0..=level` (`#374` buffs all drops, not only fortune's).
/// `roll` is one draw of the level's random for the given bound.
pub fn farmer_bonus_drops(
    drops: &mut [(String, u32)],
    level: u32,
    roll: &mut dyn FnMut(i32) -> u32,
) {
    if level == 0 {
        return;
    }
    let bound = i32::try_from(level + 1).unwrap_or(i32::MAX);
    for (_, count) in drops.iter_mut() {
        *count += roll(bound);
    }
}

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

    /// Ticks between hydrating runs (`FarmerProcessRates`: HYDRATING (1, 1) on both tiers).
    pub const fn hydrating_interval(self) -> i32 {
        match self {
            Self::Steam | Self::Electric => 1,
        }
    }

    /// Hydrating operations one run may do (HYDRATING's max operations: 1 on both tiers).
    const fn max_hydrate_ops(self) -> i32 {
        match self {
            Self::Steam | Self::Electric => 1,
        }
    }

    /// Ticks between tilling runs (`FarmerProcessRates`: TILLING (1, 1) on both tiers).
    pub const fn tilling_interval(self) -> i32 {
        match self {
            Self::Steam | Self::Electric => 1,
        }
    }

    /// Tilling operations one run may do (TILLING's max operations: 1 on both tiers).
    const fn max_till_ops(self) -> i32 {
        match self {
            Self::Steam | Self::Electric => 1,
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
    /// also drinks water to hydrate), the water input then the fertilizer input on electric
    /// (`FertilizingFarmerTask` scans the fluid inputs for a potency fluid).
    pub const fn tank_capacities(self) -> &'static [i32] {
        match self {
            Self::Steam | Self::Electric => &[FARMER_TANK_MB, FARMER_TANK_MB],
        }
    }

    /// The steam input slot, ahead of the water input on the steam tier.
    pub const fn steam_tank(self) -> Option<usize> {
        match self {
            Self::Steam => Some(0),
            Self::Electric => None,
        }
    }

    /// The water input slot: behind the steam slot on steam, the first input on electric.
    pub const fn water_tank(self) -> usize {
        match self {
            Self::Steam => 1,
            Self::Electric => 0,
        }
    }

    /// The fertilizer input slot: the electric tier's second fluid input (the steam tier
    /// has no fertilizing task upstream).
    pub const fn fertilizer_tank(self) -> Option<usize> {
        match self {
            Self::Steam => None,
            Self::Electric => Some(1),
        }
    }

    /// The planting mode a fresh farmer (or a saved one with no mode) runs:
    /// `PlantingMode.AS_NEEDED` is the steam farmer's default and
    /// `ALTERNATING_LINES` the electric farmer's (`SteamFarmerBlockEntity:34`,
    /// `ElectricFarmerBlockEntity:64`).
    pub const fn default_planting_mode(self) -> PlantingMode {
        match self {
            Self::Steam => PlantingMode::AsNeeded,
            Self::Electric => PlantingMode::AlternatingLines,
        }
    }

    /// Whether the player may choose the planting mode: upstream's
    /// `canChoosePlantingMode` is true only on the electric twin (the steam farmer
    /// passes false and its GUI has no mode selector).
    pub const fn can_choose_planting(self) -> bool {
        matches!(self, Self::Electric)
    }
}

/// How a planting run picks the plantable for a tile (`PlantingMode.java`): all
/// three upstream modes are carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlantingMode {
    /// Every plantable is tried on each tile in turn (upstream's index `-1`);
    /// the steam farmer's default.
    #[default]
    AsNeeded,
    /// A tile plants only the plantable its line selects
    /// (`line % plantables.size()`); the electric farmer's default.
    AlternatingLines,
    /// A tile plants only the plantable its quadrant selects
    /// (`quadrant % plantables.size()`).
    Quadrants,
}

impl PlantingMode {
    /// Every mode this port carries.
    pub const ALL: [Self; 3] = [Self::AsNeeded, Self::AlternatingLines, Self::Quadrants];

    /// The mode a harness word (or the saved mode name) names.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "as_needed" => Some(Self::AsNeeded),
            "alternating_lines" => Some(Self::AlternatingLines),
            "quadrants" => Some(Self::Quadrants),
            _ => None,
        }
    }

    /// The saved/readout word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::AsNeeded => "as_needed",
            Self::AlternatingLines => "alternating_lines",
            Self::Quadrants => "quadrants",
        }
    }

    /// The index into the plantable list a tile plants, or `None` when every
    /// plantable is tried (upstream's `-1`). `plantables` is never zero here
    /// (the task returns early on an empty list upstream).
    #[must_use]
    pub fn index(self, line: i32, quadrant: i32, plantables: usize) -> Option<usize> {
        if plantables == 0 {
            return None;
        }
        let size = i32::try_from(plantables).unwrap_or(i32::MAX);
        match self {
            Self::AsNeeded => None,
            Self::AlternatingLines => Some(usize::try_from(line.rem_euclid(size)).unwrap_or(0)),
            Self::Quadrants => Some(usize::try_from(quadrant.rem_euclid(size)).unwrap_or(0)),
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

/// A disc tile's line index (`FarmerTile.line` in `FarmerBlockMap.fromOffsets`):
/// upstream measures the tile's world X from the **template** disc's minimum X
/// (`Math.abs(dirtPos.getX() - minX)`), so every tile in one column shares a line
/// and the index is the column's distance from the disc's left edge. For a
/// south-facing farmer at controller x `c`, template x `t` gives line `|c + t - min|`.
pub fn farmer_tile_line(tier: FarmerTier, size: usize, tile_x: i32) -> i32 {
    let min_x = farmer_dirt_offsets(tier, size)
        .iter()
        .map(|offset| offset[0])
        .min()
        .unwrap_or(0);
    (tile_x - min_x).abs()
}

/// The quadrant origin of `FarmerBlockMap.fromOffsets`: the block behind the controller
/// (`controllerPos.relative(controllerDirection.getOpposite())`), as `(x, z)`.
pub fn farmer_quadrant_centre(controller: [i32; 3], facing: &str) -> [i32; 2] {
    let [dx, dz] = match facing {
        "north" => [0, 1],
        "south" => [0, -1],
        "east" => [-1, 0],
        "west" => [1, 0],
        _ => [0, 0],
    };
    [controller[0] + dx, controller[2] + dz]
}

/// A disc tile's quadrant around the controller's back position
/// (`FarmerBlockMap.quadrant`): 0 for x > centre and z <= centre, then 1, 2 and 3 in
/// that order of tests (so the boundaries x == centre and z == centre belong to 1/2/3
/// as upstream assigns them). `None` exactly at the centre block, where upstream throws
/// and where no disc tile can stand (the controller's tower occupies it).
pub fn farmer_tile_quadrant(tile_x: i32, tile_z: i32, centre_x: i32, centre_z: i32) -> Option<i32> {
    if tile_x > centre_x && tile_z <= centre_z {
        Some(0)
    } else if tile_x >= centre_x && tile_z > centre_z {
        Some(1)
    } else if tile_x < centre_x && tile_z >= centre_z {
        Some(2)
    } else if tile_x <= centre_x && tile_z < centre_z {
        Some(3)
    } else {
        None
    }
}

/// Whether the blocks `block_at` reports complete a farmer shape: every base member is the
/// tier's base casing, every pipe member its pipe casing, and every dirt member answers `is_dirt`
/// — the glue's runtime read of the jar's `farmer_dirt` tag (`ShapeWrapper.complete`'s `DIRT`
/// member), never a list kept here. A hatch in a pipe position is upstream's other way to match
/// one; hatches are not ported (see `notes.md`), so a missing pipe block breaks the shape here
/// as anywhere.
pub fn farmer_shape_matches(
    tier: FarmerTier,
    size: usize,
    facing: &str,
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
    is_dirt: &dyn Fn(&str) -> bool,
) -> bool {
    farmer_shape(tier, size).into_iter().all(|member| {
        let pos = farmer_to_world(controller, facing, member.offset);
        match (member.role, block_at(pos)) {
            (FarmerRole::Base, Some(id)) => id == tier.base_block(),
            (FarmerRole::Pipe, Some(id)) => id == tier.pipe_block(),
            (FarmerRole::Dirt, Some(id)) => is_dirt(&id),
            _ => false,
        }
    })
}

/// The registered shape index a farmer matches, if any: the first template that completes, in
/// registration order (the smallest first). Upstream picks the index in its GUI
/// (`ShapeSelection`); with no GUI here the built shape decides, as the processing array
/// reads its active shape (deviation 33 in `notes.md`). The shapes are mutually exclusive
/// on the tower's layer count, so a correct tower matches exactly one.
pub fn farmer_matched_shape(
    tier: FarmerTier,
    facing: &str,
    controller: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
    is_dirt: &dyn Fn(&str) -> bool,
) -> Option<usize> {
    (0..tier.shape_count())
        .find(|&size| farmer_shape_matches(tier, size, facing, controller, block_at, is_dirt))
}

/// How the farmer may harvest a crop block: a tall crop column (the jar's
/// `farmer_simple_tall_crop_size` data map, cactus and sugar cane at max height 3, harvested
/// whole when taller than one block), a bush crop at its maximum age
/// (`BushBlockHarvestable`), an upward-growing plant column (`GrowingPlantHarvestable`:
/// kelp and twisting vines, harvested whole when taller than one block), or a tree
/// (`TreeHarvestable`: a sapling or a log the world's tags name, its trunk read by
/// [`farmer_tree_blocks`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmerHarvestKind {
    Tall {
        /// The data map's `max_height`: the column is scanned `0..=max_height` blocks up.
        max_height: i32,
    },
    Bush,
    GrowingPlant,
    Tree,
}

/// The tallest growing-plant column scan: upstream `GrowingPlantHarvestable.getBlocks`
/// walks `y = 0..=26` from the crop cell.
pub const FARMER_GROWING_MAX_HEIGHT: i32 = 26;

/// Whether `block_id` is an upward-growing plant (`GrowingPlantBlock` with
/// `growthDirection == UP`). The 26.3 census (the prepared root's `block-behaviours.json`):
/// kelp and its plant body, twisting vines and theirs. Weeping vines and cave vines grow
/// down and are not this handler's.
pub fn farmer_growing_plant(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:kelp"
            | "minecraft:kelp_plant"
            | "minecraft:twisting_vines"
            | "minecraft:twisting_vines_plant"
    )
}

/// The blocks a growing-plant harvest takes (`GrowingPlantHarvestable.getBlocks`): every
/// consecutive upward-growing plant block from `start` up, at most 27 (`0..=26`), returned
/// top-down, and only when the column is 2 or more blocks (a single block harvests nothing).
pub fn farmer_growing_column(
    start: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
) -> Vec<[i32; 3]> {
    let mut blocks = Vec::new();
    for dy in 0..=FARMER_GROWING_MAX_HEIGHT {
        let pos = [start[0], start[1] + dy, start[2]];
        match block_at(pos) {
            Some(id) if farmer_growing_plant(&id) => blocks.push(pos),
            _ => break,
        }
    }
    if blocks.len() > 1 {
        blocks.reverse();
        blocks
    } else {
        Vec::new()
    }
}

/// The longest trunk a tree harvest walks up from its origin.
pub const FARMER_TREE_TRUNK_MAX: i32 = 32;
/// How many blocks one tree harvest takes at most: the trunk and its canopy.
pub const FARMER_TREE_MAX_BLOCKS: usize = 256;

/// The blocks a tree harvest takes, or `None` when the tile holds no tree.
///
/// Upstream's `TreeHarvestable` matches a tile whose tree it recorded earlier from a
/// `TreeGrowthEvent` (the blocks above the origin, sorted top-down, saved under `trees` and
/// dropped after the harvest; the origin must stand on a dirt tile of the farmer's map).
/// The pin has no tree-growth event, so this port detects the tree from block reads:
/// the tile's crop cell is a sapling (what the farmer planted, taken with the tree) or a
/// trunk log (a tree that has already replaced its origin), a trunk of two or more logs
/// stands above it, and the canopy is every leaf reachable from the trunk. A single log
/// over a sapling is no tree. The result is sorted top-down (upstream's reverse y order),
/// then by x and z, so the drop rolls are deterministic.
pub fn farmer_tree_blocks(
    start: [i32; 3],
    block_at: &dyn Fn([i32; 3]) -> Option<String>,
    is_log: &dyn Fn(&str) -> bool,
    is_leaf: &dyn Fn(&str) -> bool,
    is_sapling: &dyn Fn(&str) -> bool,
) -> Option<Vec<[i32; 3]>> {
    let origin = block_at(start)?;
    let mut blocks = Vec::new();
    let trunk_start = if is_sapling(&origin) {
        blocks.push(start);
        [start[0], start[1] + 1, start[2]]
    } else if is_log(&origin) {
        start
    } else {
        return None;
    };
    let mut trunk = Vec::new();
    for dy in 0..FARMER_TREE_TRUNK_MAX {
        let pos = [trunk_start[0], trunk_start[1] + dy, trunk_start[2]];
        match block_at(pos) {
            Some(id) if is_log(&id) => trunk.push(pos),
            _ => break,
        }
    }
    if trunk.len() < 2 {
        return None;
    }
    blocks.extend(trunk.iter().copied());
    let mut queue: std::collections::VecDeque<[i32; 3]> = trunk.iter().copied().collect();
    let mut seen: std::collections::BTreeSet<[i32; 3]> = trunk.iter().copied().collect();
    while let Some(pos) = queue.pop_front() {
        if blocks.len() >= FARMER_TREE_MAX_BLOCKS {
            break;
        }
        for [dx, dy, dz] in [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ] {
            let next = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
            if !seen.insert(next) {
                continue;
            }
            let Some(id) = block_at(next) else {
                continue;
            };
            if !is_leaf(&id) {
                continue;
            }
            blocks.push(next);
            queue.push_back(next);
            if blocks.len() >= FARMER_TREE_MAX_BLOCKS {
                break;
            }
        }
    }
    blocks.sort_by(|a, b| b[1].cmp(&a[1]).then(a[0].cmp(&b[0])).then(a[2].cmp(&b[2])));
    Some(blocks)
}

/// The harvestable kind of the crop block `block_id` at `age` (the block's `age` property,
/// when it has one), if the farmer harvests it. `is_sapling`/`is_log` are the world's
/// `minecraft:saplings`/`minecraft:logs` tag reads: a tree's origin is either.
pub fn farmer_harvestable(
    block_id: &str,
    age: Option<i32>,
    is_sapling: bool,
    is_log: bool,
) -> Option<FarmerHarvestKind> {
    if is_sapling || is_log {
        return Some(FarmerHarvestKind::Tree);
    }
    if farmer_growing_plant(block_id) {
        return Some(FarmerHarvestKind::GrowingPlant);
    }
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
/// here to the entries this port plants (see `notes.md`): the block items it places itself
/// and the crop items whose block `Host::item_block` resolves (the 26.3
/// `#minecraft:villager_plantable_seeds` family, `pitcher_pod` excepted as a double plant).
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
            | "minecraft:azalea"
            | "minecraft:flowering_azalea"
            | "minecraft:poplar_sapling"
            | "minecraft:mangrove_propagule"
            | "minecraft:sweet_berries"
            | "minecraft:kelp"
            | "minecraft:wheat_seeds"
            | "minecraft:potato"
            | "minecraft:carrot"
            | "minecraft:beetroot_seeds"
            | "minecraft:torchflower_seeds"
    )
}

/// What the glue read about the ground a planting run may use: the soil below the tile's
/// crop cell and the cell itself.
#[derive(Debug, Clone, Copy)]
pub struct FarmerGround<'a> {
    /// The soil block's id.
    pub soil: &'a str,
    /// Whether the soil is in the jar's `farmer_dirt` tag, read at runtime.
    pub soil_is_dirt: bool,
    /// Whether the soil is in the 26.3 `minecraft:supports_vegetation` tag.
    pub soil_supports_vegetation: bool,
    /// Whether the soil is in the 26.3 `minecraft:supports_azalea` tag.
    pub soil_supports_azalea: bool,
    /// Whether the crop cell holds water (a kelp head stands in water).
    pub cell_is_water: bool,
}

/// Whether `item_id` can be planted on `ground` below the tile's crop cell
/// (`FarmerPlantable.canPlace`'s sustain check, read for the plantables above): a crop wants
/// farmland (the one block the 26.3 `minecraft:supports_crops` tag holds), fungi want their
/// nylium, sugar cane additionally wants water beside its soil (the glue checks the
/// neighbours), a kelp head wants water in its cell over a support that is not magma, and
/// the plants admitted by their own 26.3 `mayPlaceOn` want its tag: a vegetation plant
/// (`#minecraft:supports_vegetation`) or an azalea (`#minecraft:supports_azalea`). The rest
/// take any soil the glue's runtime `farmer_dirt` tag read accepts (`soil_is_dirt`).
pub fn farmer_can_plant(item_id: &str, ground: &FarmerGround<'_>) -> bool {
    match item_id {
        "minecraft:crimson_fungus" => ground.soil == "minecraft:crimson_nylium",
        "minecraft:warped_fungus" => ground.soil == "minecraft:warped_nylium",
        "minecraft:wheat_seeds"
        | "minecraft:potato"
        | "minecraft:carrot"
        | "minecraft:beetroot_seeds"
        | "minecraft:torchflower_seeds" => ground.soil == "minecraft:farmland",
        // VegetationBlock.mayPlaceOn: #minecraft:supports_vegetation (#substrate_overworld
        // plus farmland at 26.3).
        "minecraft:sweet_berries" | "minecraft:poplar_sapling" => ground.soil_supports_vegetation,
        // AzaleaBlock.mayPlaceOn: #minecraft:supports_azalea (vegetation plus clay).
        "minecraft:azalea" | "minecraft:flowering_azalea" => ground.soil_supports_azalea,
        // GrowingPlantBlock: a kelp head in water attaches to a face-sturdy support that is
        // not magma (the `cannot_support_kelp` tag). The face-sturdy check is approximated
        // by the farmer_dirt read, whose members are support blocks apart from water.
        "minecraft:kelp" => {
            ground.cell_is_water
                && ground.soil_is_dirt
                && ground.soil != "minecraft:water"
                && ground.soil != "minecraft:magma_block"
        }
        _ => farmer_plantable(item_id) && ground.soil_is_dirt,
    }
}

/// One harvest the glue offers the tick: the blocks to break and the drops they roll (one
/// loot roll per block, upstream's `LootTableHarvestableBehavior.getDrops`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarmerHarvest {
    pub blocks: Vec<[i32; 3]>,
    pub drops: Vec<(String, u32)>,
}

/// One empty disc tile a planting run may use: the crop cell, its line index
/// (`FarmerTile.line`, `|world x - the disc's minimum template x|`, computed in
/// `FarmerBlockMap.fromOffsets`) and its quadrant (`FarmerTile.quadrant`, around the
/// block behind the controller).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FarmerTileCell {
    pub pos: [i32; 3],
    pub line: i32,
    pub quadrant: i32,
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
    /// The crop cells standing empty (air, or a fluid's legacy block), in tile order,
    /// each with its line index.
    fn empty_tiles(&self) -> Vec<FarmerTileCell>;
    /// Plants `item` at `pos` when it can stand there (`FarmerPlantable.plant`), answering
    /// whether it went in. The item is not consumed here.
    fn try_plant(&mut self, pos: [i32; 3], item: &str) -> bool;
    /// Water in the water input tank, the hydrate's availability check
    /// (`FarmerComponent.consumeWater(inventory, Simulation.SIMULATE)`).
    fn water_mb(&self) -> i32;
    /// Takes up to `amount` millibuckets of water out of the water input, answering how much
    /// it took (`FarmerComponent.consumeWater`).
    fn take_water(&mut self, amount: i32) -> i32;
    /// The first disc tile standing on farmland below maximum moisture, in tile order
    /// (`HydratingFarmerTask`'s scan over `blockMap.tiles()`).
    fn dry_farmland(&mut self) -> Option<[i32; 3]>;
    /// Sets a farmland tile's `moisture` (`newState.setValue(FarmBlock.MOISTURE, 7)`).
    fn set_farmland_moisture(&mut self, pos: [i32; 3], moisture: i32);
    /// The first disc tile the fake diamond hoe would change, in tile order
    /// (`TillingFarmerTask`'s scan: the `minecraft:dirt` gate, then vanilla's hoe rules
    /// over the `minecraft:turns_into_farmland` tag and the block above).
    fn tillable_tile(&mut self) -> Option<FarmerTillCell>;
    /// Sets a disc tile's block (`dirt.setBlock(level, newState, 1 | 2 | 8)`), answering
    /// whether it went in.
    fn set_tile_block(&mut self, pos: [i32; 3], block_id: &str) -> bool;
    /// The fluid inputs in tank order, with what each holds
    /// (`FertilizingFarmerTask.tryConsumeFertilizer` scans them for a fertilizer).
    fn fluid_inputs(&self) -> Vec<(String, i32)>;
    /// Takes up to `amount` of `fluid` out of its input tank, answering how much it took.
    fn take_fluid(&mut self, fluid: &str, amount: i32) -> i32;
    /// Grows one crop tile: bone meal first, then bounded random ticks, answering whether
    /// the crop changed (`FertilizingFarmerTask`'s crop pick and grow).
    fn fertilize_crop(&mut self) -> bool;
    /// One draw of the level's random in `0..bound` (the looting bonus roll).
    fn bonus_roll(&mut self, bound: i32) -> u32;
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
    /// Whether this tick tilled at least one disc tile.
    pub tilled: bool,
    /// Whether this tick hydrated at least one farmland tile.
    pub hydrated: bool,
    /// Whether this tick fertilized (grew) a crop.
    pub fertilized: bool,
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

/// A farmer's state: its tier, its FE buffer (electric), its process tick, its redstone
/// control module (`RedstoneControlComponent`, the electric tier only), its planting
/// mode and its enchantment module. The shape, the tanks, the crops and the slots belong
/// to the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Farmer {
    pub tier: FarmerTier,
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// Ticks paid toward the next task interval (`processTick`).
    pub process_ticks: i32,
    /// The fitted redstone control module's polarity; no module always allows.
    pub redstone: RedstoneControl,
    /// How the planting run picks a tile's plantable (`planting_mode`).
    pub planting_mode: PlantingMode,
    /// Whether the tilling task runs (upstream's saved `tilling` flag, the GUI checkbox's
    /// field; off by default).
    pub tilling: bool,
    /// Ticks left on the fertilizer charge (`fertilizer_ticks`, saved upstream).
    pub fertilizer_ticks: i32,
    /// Process ticks between two grow operations of one charge (`fertilizer_tick_rate`).
    pub fertilizer_tick_rate: i32,
    /// The fitted enchantment module (electric tier only upstream).
    pub module: Option<FarmerModule>,
}

impl Farmer {
    /// The farmer a saved compound describes, clamped to what upstream can reach, with no
    /// redstone module and the tier's default planting mode.
    pub fn from_saved(tier: FarmerTier, energy: i32, process_ticks: i32) -> Self {
        Self {
            tier,
            energy: energy.clamp(0, FARMER_BUFFER_FE),
            process_ticks: process_ticks.clamp(0, FARMER_PROCESS_WRAP - 1),
            redstone: RedstoneControl::Ignore,
            planting_mode: tier.default_planting_mode(),
            tilling: false,
            fertilizer_ticks: 0,
            fertilizer_tick_rate: 0,
            module: None,
        }
    }

    /// The farmer with this redstone module fitted (its saved module stack reads it).
    #[must_use]
    pub fn with_redstone(mut self, redstone: RedstoneControl) -> Self {
        self.redstone = redstone;
        self
    }

    /// The farmer with this planting mode (its saved `planting_mode` name reads it).
    #[must_use]
    pub fn with_planting_mode(mut self, planting_mode: PlantingMode) -> Self {
        self.planting_mode = planting_mode;
        self
    }

    /// The farmer with its tilling toggle set (upstream's saved `tilling` flag, the GUI
    /// checkbox's field).
    #[must_use]
    pub fn with_tilling(mut self, tilling: bool) -> Self {
        self.tilling = tilling;
        self
    }

    /// The farmer with a fertilizer charge in progress (its saved task fields).
    #[must_use]
    pub fn with_fertilizer(mut self, ticks: i32, tick_rate: i32) -> Self {
        self.fertilizer_ticks = ticks.max(0);
        self.fertilizer_tick_rate = tick_rate.max(0);
        self
    }

    /// The farmer with this enchantment module fitted (electric tier only upstream).
    #[must_use]
    pub fn with_module(mut self, module: Option<FarmerModule>) -> Self {
        self.module = module;
        self
    }

    /// EU one paid tick costs: the tier's `baseEuCost` plus the fitted enchantment
    /// module's `getAdditionalEuCost` at the highest cable tier (LV here, so the
    /// module's fallback value). The steam farmer has no module upstream.
    pub fn eu_per_tick(&self) -> i32 {
        let base = self.tier.eu_per_tick();
        if self.tier.is_steam() {
            base
        } else {
            base + self.module.map_or(0, |module| module.eu_cost)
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
                    FarmerTier::Electric => self.energy >= self.eu_per_tick() * FE_PER_EU,
                },
        }
    }

    /// `FarmerBlockEntity.tick` with `FarmerComponent.tick`: with the shape valid, pay the
    /// tier's EU a tick (steam millibuckets out of the steam input, FE out of the buffer);
    /// only then does the process tick advance, and on its intervals the tasks run in
    /// upstream's order: tilling (only with its toggle on), hydrating (every tick),
    /// fertilizing (electric only, every tick), harvesting, then planting.
    /// Upstream gates the whole thing on `isEnabled()`: the electric tier's
    /// `RedstoneControlComponent.doAllowNormalOperation(this)` at `has_signal` (the steam
    /// tier has no module and always allows).
    pub fn tick(&mut self, ports: &mut dyn FarmerPorts, has_signal: bool) -> FarmerTick {
        let mut tick = FarmerTick::default();
        // Only the electric twin registers the component upstream; the steam farmer's
        // `isEnabled()` is always true.
        if self.tier == FarmerTier::Electric && !self.redstone.allows(has_signal) {
            return tick;
        }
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
                let moved_eu = i64::from(self.eu_per_tick())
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
        if process_tick % self.tier.tilling_interval() == 0 {
            tick.tilled = self.till(&mut *ports);
        }
        if process_tick % self.tier.hydrating_interval() == 0 {
            tick.hydrated = self.hydrate(&mut *ports);
        }
        if self.tier == FarmerTier::Electric {
            tick.fertilized = self.fertilize(&mut *ports);
        }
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

    /// One fertilizing run (`FertilizingFarmerTask`, electric only): a charge is one
    /// potency amount out of the first fluid input holding a fertilizer; every
    /// `tick_rate` process ticks it bone-meals (or random-ticks) one growing crop and
    /// uses the charge up. The saved task fields are `fertilizer_ticks` and
    /// `fertilizer_tick_rate`.
    fn fertilize(&mut self, ports: &mut dyn FarmerPorts) -> bool {
        if self.fertilizer_ticks <= 0 || self.fertilizer_tick_rate <= 0 {
            let inputs = ports.fluid_inputs();
            let charge = inputs.iter().find_map(|(fluid, amount)| {
                let potency = fertilizer_potency(fluid)?;
                if *amount < potency.mb_per_tick {
                    return None;
                }
                Some((fluid.clone(), potency))
            });
            if let Some((fluid, potency)) = charge
                && ports.take_fluid(&fluid, potency.mb_per_tick) == potency.mb_per_tick
            {
                self.fertilizer_tick_rate = potency.tick_rate;
                self.fertilizer_ticks = 1;
            }
        }
        if self.fertilizer_ticks > 0
            && self.fertilizer_tick_rate > 0
            && self.process_ticks % self.fertilizer_tick_rate == 0
            && ports.fertilize_crop()
        {
            self.fertilizer_ticks -= 1;
            return true;
        }
        false
    }

    /// One tilling run (`TillingFarmerTask`): only with the tilling toggle on and 50 mB of
    /// water present in the fluid inputs (upstream's `hasWater` simulate check; tilling
    /// itself spends no water), the first disc tile the fake diamond hoe would change is
    /// set to its result, one operation a run.
    fn till(&mut self, ports: &mut dyn FarmerPorts) -> bool {
        if !self.tilling || ports.water_mb() < HYDRATE_WATER_MB {
            return false;
        }
        let mut operations = 0;
        while operations < self.tier.max_till_ops() {
            let Some(cell) = ports.tillable_tile() else {
                break;
            };
            if !ports.set_tile_block(cell.pos, cell.result.block_id()) {
                break;
            }
            operations += 1;
        }
        operations > 0
    }

    /// One hydrating run (`HydratingFarmerTask`): farmland tiles below maximum moisture
    /// are watered to 7 in tile order, each paying 50 mB out of the water input, until the
    /// tier's operation cap. The task upstream checks the water first (`hasWater`) and pays
    /// per tile (`FarmerComponent.consumeWater`).
    fn hydrate(&mut self, ports: &mut dyn FarmerPorts) -> bool {
        let mut hydrated = false;
        let mut operations = 0;
        while operations < self.tier.max_hydrate_ops() {
            if ports.water_mb() < HYDRATE_WATER_MB {
                break;
            }
            let Some(pos) = ports.dry_farmland() else {
                break;
            };
            if ports.take_water(HYDRATE_WATER_MB) != HYDRATE_WATER_MB {
                break;
            }
            ports.set_farmland_moisture(pos, FARMLAND_MAX_MOISTURE);
            hydrated = true;
            operations += 1;
        }
        hydrated
    }

    /// One harvesting run: harvest mature crops in tile order until the tier's operation
    /// limit, each only when every non-voidable drop fits the outputs (upstream simulates
    /// the insert before breaking anything). The fitted module's looting bonus is rolled
    /// per drop stack before the fit check (`applyBonusToDrops`).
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
            let mut drops = crop.drops;
            let level = self.module.map_or(0, |module| module.looting_level());
            if level > 0 {
                farmer_bonus_drops(&mut drops, level, &mut |bound| ports.bonus_roll(bound));
            }
            let fits = drops
                .iter()
                .filter(|(item, _)| !farmer_voidable(item))
                .all(|(item, count)| ports.output_room(item, *count));
            if !fits {
                break;
            }
            for (item, count) in &drops {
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

    /// One planting run (`PlantingFarmerTask`): over the empty tiles in tile order, the
    /// selected mode picks the plantable the tile tries. `AS_NEEDED` tries every
    /// plantable in input order (the steam default); `ALTERNATING_LINES` tries only
    /// `plantables[line % size]` (the electric default); `QUADRANTS` tries only
    /// `plantables[quadrant % size]`. A tile whose selected type cannot stand is left
    /// empty instead of falling back to another type. The first planted tile takes one
    /// item from the inputs and ends the run (upstream's one operation).
    fn plant(&mut self, ports: &mut dyn FarmerPorts) -> bool {
        let plantables = ports.plantables();
        if plantables.is_empty() {
            return false;
        }
        for tile in ports.empty_tiles() {
            match self
                .planting_mode
                .index(tile.line, tile.quadrant, plantables.len())
            {
                None => {
                    for item in &plantables {
                        if ports.try_plant(tile.pos, item) {
                            ports.take_plantable(item);
                            return true;
                        }
                    }
                }
                Some(index) => {
                    let item = &plantables[index];
                    if ports.try_plant(tile.pos, item) {
                        ports.take_plantable(item);
                        return true;
                    }
                }
            }
        }
        false
    }
}

/// One farmer's disc in mod memory: the tiles its built shape covers, its tilling toggle
/// and the water its moisture listener queued.
///
/// The listeners run outside the farmer's own block entity: the pin's `farmland_trample`
/// event is given no level at all and `moisture_change` a read-only one, so neither can see
/// a farmer's disc or write its tank. The farmer's tick publishes this entry, the listeners
/// read it, and the tick pays what they queued (a one-tick deferral, recorded in `notes.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarmerDisc {
    /// The dimension the farmer stands in (`LevelRef::dimension_id`).
    pub dimension: &'static str,
    /// The controller's position: the entry's key within its dimension.
    pub pos: [i32; 3],
    /// The disc tiles the shape match accepted (the dirt layer).
    pub tiles: Vec<[i32; 3]>,
    /// The saved tilling toggle: both listeners act only while it is on.
    pub tilling: bool,
    /// Water left in the water input, as of the farmer's last tick or queued loss.
    pub water_mb: i32,
    /// Water the moisture listener queued for the farmer's next tick.
    pub pending_mb: i32,
    /// The glue's monotonic milliseconds when the farmer last refreshed this entry.
    pub seen_ms: u64,
}

/// Every loaded farmer's disc, for the trample and moisture listeners.
#[derive(Debug, Default)]
pub struct DiscCache {
    entries: Vec<FarmerDisc>,
}

impl DiscCache {
    /// An empty cache (usable in a `static`).
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// The entry of the farmer at `pos` in `dimension`, for writing.
    fn entry_mut(&mut self, dimension: &str, pos: [i32; 3]) -> Option<&mut FarmerDisc> {
        self.entries
            .iter_mut()
            .find(|entry| entry.dimension == dimension && entry.pos == pos)
    }

    /// Publishes a farmer's disc as its tick sees it. A queued debit survives the
    /// refresh: the listener queued it and only the tick pays it.
    pub fn upsert(&mut self, disc: FarmerDisc) {
        match self.entry_mut(disc.dimension, disc.pos) {
            Some(entry) => {
                let pending = entry.pending_mb;
                *entry = FarmerDisc {
                    pending_mb: pending,
                    ..disc
                };
            }
            None => self.entries.push(disc),
        }
    }

    /// Forgets a farmer (its shape no longer holds).
    pub fn remove(&mut self, dimension: &str, pos: [i32; 3]) {
        self.entries
            .retain(|entry| !(entry.dimension == dimension && entry.pos == pos));
    }

    /// Drops entries no farmer refreshed within `ttl_ms`: a broken or unloaded farmer
    /// must stop protecting its old tiles.
    pub fn prune(&mut self, now_ms: u64, ttl_ms: u64) {
        self.entries
            .retain(|entry| now_ms.saturating_sub(entry.seen_ms) <= ttl_ms);
    }

    /// Whether a trample at `pos` is on a tilling farmer's disc
    /// (`FarmerComponent`'s `tilling && blockMap.containsDirtAt(pos)`). The trample
    /// event names no dimension, so a same-position disc in another dimension answers
    /// too (recorded deviation).
    pub fn cancels_trample(&self, pos: [i32; 3]) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.tilling && entry.tiles.contains(&pos))
    }

    /// Whether a moisture change at `pos` from `from` to `to` in `dimension` is one a
    /// tilling farmer keeps: only a loss (`to < from`, upstream's
    /// `FarmlandLoseMoistureEvent`) on its disc, and only while its water input can pay
    /// `HYDRATE_WATER_MB` (`consumeWater(SIMULATE)`). The cost is then queued for the
    /// farmer's next tick, which the read-only hook cannot spend itself.
    pub fn cancels_moisture_loss(
        &mut self,
        dimension: &str,
        pos: [i32; 3],
        from: i32,
        to: i32,
    ) -> bool {
        if to >= from {
            return false;
        }
        let Some(entry) = self.entries.iter_mut().find(|entry| {
            entry.dimension == dimension
                && entry.tilling
                && entry.tiles.contains(&pos)
                && entry.water_mb >= HYDRATE_WATER_MB
        }) else {
            return false;
        };
        entry.water_mb -= HYDRATE_WATER_MB;
        entry.pending_mb += HYDRATE_WATER_MB;
        true
    }

    /// Pays up to `available_mb` of the debit queued for the farmer at `pos`, answering
    /// what was paid; the rest stays queued for a later tick.
    pub fn pay_pending(&mut self, dimension: &str, pos: [i32; 3], available_mb: i32) -> i32 {
        let Some(entry) = self.entry_mut(dimension, pos) else {
            return 0;
        };
        let paid = entry.pending_mb.min(available_mb.max(0)).max(0);
        entry.pending_mb -= paid;
        paid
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

/// `max_efficiency_ticks` over a candidate's own numbers (the same formula).
pub fn max_efficiency_ticks_eu(recipe_eu: i32, total_eu: i64) -> i32 {
    let target = total_eu.min(i64::from(MAX_EU));
    if recipe_max_eu(recipe_eu, total_eu, 0) >= target {
        return 0;
    }
    let base = i64::from(BASE_EU).max(i64::from(recipe_eu));
    let product = (target - base) * OVERCLOCK_DIVISOR;
    let ticks = (product + total_eu - 1) / total_eu;
    i32::try_from(ticks).unwrap_or(i32::MAX)
}

/// A canning run's recipe, found at the start: a jar row from [`RECIPES`], or a
/// runtime-resolved candidate the glue derived from the game's data.
enum FoundCanning<'a> {
    /// A jar row.
    Jar(&'a CanningRecipe),
    /// A runtime-resolved candidate.
    Candidate(CanningCandidate),
}

impl FoundCanning<'_> {
    /// The found row's id, per-tick EU and total EU.
    fn summary(&self) -> (String, i32, i64) {
        match self {
            Self::Jar(recipe) => (recipe.id.to_owned(), recipe.eu, recipe.total_eu()),
            Self::Candidate(candidate) => {
                (candidate.id.clone(), candidate.eu, candidate.total_eu())
            }
        }
    }

    /// Takes the found row's inputs.
    fn take_inputs(&self, ports: &mut dyn Ports) {
        match self {
            Self::Jar(recipe) => take_inputs(recipe, ports),
            Self::Candidate(candidate) => candidate.take_inputs(ports, INPUT_TANK),
        }
    }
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
    // EI's own mulch canned row (EIItems.java:100, nutrition 2): the mulch item
    // this package registers carries no food component (deviation 23), so this one
    // generated row stays jar data beside the jar's own rows; every other generated
    // canning row resolves at run time (mojangtables gate).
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
#[derive(Debug, Clone, PartialEq, Eq, Default)]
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
    /// The active runtime-resolved candidate's id, when the run came from the game's
    /// data instead of the jar table (restored by the glue, as on [`Canning`]).
    pub active_generated: Option<String>,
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
            active_generated: None,
        }
    }

    /// Restores a runtime-resolved run the glue persisted beside the saved state.
    pub fn restore_generated(
        &mut self,
        id: String,
        used_eu: i64,
        recipe_energy: i64,
        recipe_max_eu: i64,
    ) {
        self.active = None;
        self.active_generated = Some(id);
        self.used_eu = used_eu.max(0);
        self.recipe_energy = recipe_energy.max(0);
        self.recipe_max_eu = recipe_max_eu.max(0);
    }

    /// The active recipe's id, jar row or runtime-resolved candidate.
    pub fn active_id(&self) -> Option<&str> {
        self.active.or(self.active_generated.as_deref())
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
            let locked_candidate = if self.efficiency > 0 {
                self.active_generated
                    .as_deref()
                    .and_then(|id| ports.generated_canning_by_id(id))
                    .filter(|found| {
                        found.can_start(
                            ports,
                            STEEL_CANNING_IN_TANK,
                            STEEL_CANNING_OUT_TANK,
                            STEEL_CANNING_MAX_EU,
                        )
                    })
            } else {
                None
            };
            let candidate = locked
                .filter(|found| steel_canning_can_start(found, ports))
                .map(FoundCanning::Jar)
                .or_else(|| locked_candidate.map(FoundCanning::Candidate))
                .or_else(|| {
                    RECIPES
                        .iter()
                        .find(|found| steel_canning_can_start(found, ports))
                        .map(FoundCanning::Jar)
                })
                .or_else(|| {
                    ports
                        .generated_canning()
                        .filter(|found| {
                            found.can_start(
                                ports,
                                STEEL_CANNING_IN_TANK,
                                STEEL_CANNING_OUT_TANK,
                                STEEL_CANNING_MAX_EU,
                            )
                        })
                        .map(FoundCanning::Candidate)
                });
            if let Some(found) = candidate {
                let (found_id, found_eu, found_total) = found.summary();
                if self.active_id() != Some(found_id.as_str()) || self.efficiency == 0 {
                    self.max_efficiency = 0;
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                match &found {
                    FoundCanning::Jar(recipe) => {
                        for input in recipe.item_inputs {
                            ports.take(&input.item, input.amount);
                        }
                        for input in recipe.fluid_inputs {
                            ports.take_fluid(STEEL_CANNING_IN_TANK, input.fluid, input.amount);
                        }
                    }
                    FoundCanning::Candidate(candidate) => {
                        candidate.take_inputs(ports, STEEL_CANNING_IN_TANK)
                    }
                }
                match found {
                    FoundCanning::Jar(recipe) => {
                        self.active = Some(recipe.id);
                        self.active_generated = None;
                    }
                    FoundCanning::Candidate(candidate) => {
                        self.active = None;
                        self.active_generated = Some(candidate.id);
                    }
                }
                self.used_eu = 0;
                self.recipe_energy = found_total;
                self.recipe_max_eu =
                    steel_canning_recipe_max_eu(found_eu, self.recipe_energy, self.efficiency);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        let jar_found = self.active.and_then(recipe);
        let candidate_found = if jar_found.is_none() {
            self.active_generated
                .as_deref()
                .and_then(|id| ports.generated_canning_by_id(id))
        } else {
            None
        };
        if jar_found.is_none()
            && candidate_found.is_none()
            && (self.active.is_some() || self.active_generated.is_some())
        {
            self.active = None;
            self.active_generated = None;
            self.used_eu = 0;
            self.recipe_energy = 0;
            self.recipe_max_eu = 0;
        }
        let found = match (jar_found, &candidate_found) {
            (Some(recipe), _) => Some(FoundCanning::Jar(recipe)),
            (None, Some(candidate)) => Some(FoundCanning::Candidate(candidate.clone())),
            (None, None) => None,
        };
        if let Some(found) = found {
            let found_eu = found.summary().1;
            self.recipe_max_eu =
                steel_canning_recipe_max_eu(found_eu, self.recipe_energy, self.efficiency);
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
                    match &found {
                        FoundCanning::Jar(recipe) => {
                            for output in recipe.item_outputs {
                                let leftover = ports.put(&output.item, output.amount);
                                debug_assert_eq!(
                                    leftover, 0,
                                    "an item output without room is lost"
                                );
                            }
                            for output in recipe.fluid_outputs {
                                let leftover = ports.put_fluid(
                                    STEEL_CANNING_OUT_TANK,
                                    output.fluid,
                                    output.amount,
                                );
                                debug_assert_eq!(
                                    leftover, 0,
                                    "a fluid output without room is lost"
                                );
                            }
                        }
                        FoundCanning::Candidate(candidate) => {
                            candidate.apply_outputs(ports, STEEL_CANNING_OUT_TANK)
                        }
                    }
                    self.used_eu = 0;
                    finished = true;
                    crafted = match &found {
                        FoundCanning::Jar(recipe) => Some(recipe.id),
                        FoundCanning::Candidate(_) => None,
                    };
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
            self.active_generated = None;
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

/// One composter recipe, as the jar holds it (the manager family; the generated family
/// resolves at run time as a [`CompostCandidate`], 2 EU × 100 ticks and two bone meal out).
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

/// The EU a generated run asks for (`new MIMachineRecipeBuilder(this, 2, 5 * 20)`).
pub const GENERATED_EU: i32 = 2;
/// The ticks a generated run asks for at that EU.
pub const GENERATED_DURATION: i32 = 100;

/// The manager row's id, if the id is the manager row's: the only composter row this
/// package ships as data. The generated family resolves at run time from each item's
/// composting chance (the mojangtables gate), so no generated id resolves here.
pub fn composter_recipe_id(id: &str) -> Option<&'static str> {
    if id == COMPOSTED_MANURE_RECIPE.id {
        return Some(COMPOSTED_MANURE_RECIPE.id);
    }
    None
}

/// Which recipe a run is: the manager row. (The generated family is a
/// [`CompostCandidate`] the glue resolves; it never enters this enum.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ComposterRecipeRef {
    Manager(&'static ComposterRecipe),
}

impl ComposterRecipeRef {
    fn id(self) -> &'static str {
        match self {
            Self::Manager(recipe) => recipe.id,
        }
    }

    fn eu(self) -> i32 {
        match self {
            Self::Manager(recipe) => recipe.eu,
        }
    }

    fn total_eu(self) -> i64 {
        match self {
            Self::Manager(recipe) => recipe.total_eu(),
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
        }
    }
}

fn composter_recipe_ref(id: &str) -> Option<ComposterRecipeRef> {
    if id == COMPOSTED_MANURE_RECIPE.id {
        return Some(ComposterRecipeRef::Manager(&COMPOSTED_MANURE_RECIPE));
    }
    None
}

/// The manager row, when a tier at `max_eu` may run it and its inputs are present
/// (manager family first, as upstream's list orders it; the generated family follows
/// through the ports).
fn composter_candidate(ports: &dyn Ports, tier: ComposterTier) -> Option<ComposterRecipeRef> {
    let manager = ComposterRecipeRef::Manager(&COMPOSTED_MANURE_RECIPE);
    if manager.eu() <= tier.max_eu() && manager.can_start(ports, tier) {
        return Some(manager);
    }
    None
}

/// Whether a generated composter candidate can start at `tier`: its amount is in the
/// input slots and two bone meal fit the outputs.
fn compost_candidate_can_start(
    candidate: &CompostCandidate,
    ports: &dyn Ports,
    tier: ComposterTier,
) -> bool {
    GENERATED_EU <= tier.max_eu()
        && ports.count_named(&candidate.item, None) >= candidate.amount
        && ports.room_named(BONE_MEAL, None, 2) >= 2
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
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// The active runtime-resolved candidate's id, when the run came from the game's
    /// data instead of the manager row (restored by the glue, as on [`Canning`]).
    pub active_generated: Option<String>,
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
            active_generated: None,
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
            active_generated: None,
        }
    }

    /// Restores a runtime-resolved run the glue persisted beside the saved state.
    pub fn restore_generated(
        &mut self,
        id: String,
        used_eu: i64,
        recipe_energy: i64,
        recipe_max_eu: i64,
    ) {
        self.active = None;
        self.active_generated = Some(id);
        self.used_eu = used_eu.max(0);
        self.recipe_energy = recipe_energy.max(0);
        self.recipe_max_eu = recipe_max_eu.max(0);
    }

    /// The active recipe's id, manager row or runtime-resolved candidate.
    pub fn active_id(&self) -> Option<&str> {
        self.active.or(self.active_generated.as_deref())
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
            let locked_candidate = if self.efficiency > 0 {
                self.active_generated
                    .as_deref()
                    .and_then(|id| ports.generated_compost_by_id(id))
                    .filter(|found| compost_candidate_can_start(found, ports, tier))
            } else {
                None
            };
            let manager_candidate = locked
                .filter(|found| found.can_start(ports, tier))
                .or_else(|| composter_candidate(ports, tier));
            let generated_candidate = locked_candidate.or_else(|| {
                ports
                    .generated_compost()
                    .filter(|found| compost_candidate_can_start(found, ports, tier))
            });
            // Manager family first, as upstream's list orders it, then the generated one.
            let (found_eu, found_total, found_id) = match (manager_candidate, &generated_candidate)
            {
                (Some(found), _) => (found.eu(), found.total_eu(), found.id().to_owned()),
                (None, Some(found)) => (
                    GENERATED_EU,
                    i64::from(GENERATED_EU) * i64::from(GENERATED_DURATION),
                    found.id.clone(),
                ),
                (None, None) => (0, 0, String::new()),
            };
            if found_total > 0 {
                if self.active_id() != Some(found_id.as_str()) || self.efficiency == 0 {
                    self.max_efficiency =
                        composter_max_efficiency_ticks(tier, found_eu, found_total);
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                match (manager_candidate, &generated_candidate) {
                    (Some(found), _) => {
                        found.take_inputs(ports, tier);
                        self.active = Some(found.id());
                        self.active_generated = None;
                    }
                    (None, Some(found)) => {
                        ports.take_named(&found.item, None, found.amount);
                        self.active = None;
                        self.active_generated = Some(found.id.clone());
                    }
                    (None, None) => unreachable!("found_total > 0 above"),
                }
                self.used_eu = 0;
                self.recipe_energy = found_total;
                self.recipe_max_eu =
                    composter_recipe_max_eu(tier, found_eu, self.recipe_energy, self.efficiency);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        let manager_found = self.active.and_then(composter_recipe_ref);
        let candidate_found = if manager_found.is_none() {
            self.active_generated
                .as_deref()
                .and_then(|id| ports.generated_compost_by_id(id))
        } else {
            None
        };
        if manager_found.is_none()
            && candidate_found.is_none()
            && (self.active.is_some() || self.active_generated.is_some())
        {
            self.active = None;
            self.active_generated = None;
            self.used_eu = 0;
            self.recipe_energy = 0;
            self.recipe_max_eu = 0;
        }
        let found_eu = match (manager_found, &candidate_found) {
            (Some(found), _) => Some(found.eu()),
            (None, Some(_)) => Some(GENERATED_EU),
            (None, None) => None,
        };
        if let Some(found_eu) = found_eu {
            self.recipe_max_eu =
                composter_recipe_max_eu(tier, found_eu, self.recipe_energy, self.efficiency);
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
                    match (manager_found, &candidate_found) {
                        (Some(found), _) => {
                            found.apply_outputs(ports, tier);
                            crafted = Some(found.id());
                        }
                        (None, Some(_)) => {
                            let leftover = ports.put(&ItemSpec::plain(BONE_MEAL), 2);
                            debug_assert_eq!(leftover, 0, "an item output without room is lost");
                        }
                        (None, None) => unreachable!("found_eu.is_some() above"),
                    }
                    self.used_eu = 0;
                    finished = true;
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
            self.active_generated = None;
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
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// The active recipe's id; a warm machine stays locked to it. Every brewery row is
    /// runtime-resolved now, so this stays `None` and the run's id rides the next field.
    pub active: Option<&'static str>,
    /// The active runtime-resolved candidate's id (restored by the glue, as on [`Canning`]).
    pub active_generated: Option<String>,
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
            active_generated: None,
        }
    }

    /// The brewery a saved compound describes; a recipe the table no longer holds resets
    /// the run, as upstream resets `usedEnergy` for a lost recipe.
    pub fn from_saved(tier: BreweryTier, saved: &BrewerySaved) -> Self {
        // Every brewery row is runtime-resolved now: a saved jar id (none ships) or a
        // pre-gate generated id resets the run, as upstream resets `usedEnergy` for a
        // lost recipe. The glue restores a live candidate run instead (below).
        let (used_eu, recipe_energy, recipe_max_eu) = (0, 0, 0);
        Self {
            tier,
            energy: saved.energy.clamp(0, tier.capacity_fe()),
            used_eu,
            recipe_energy,
            recipe_max_eu,
            efficiency: saved.efficiency.max(0),
            max_efficiency: saved.max_efficiency.max(0),
            active: None,
            active_generated: None,
        }
    }

    /// Restores a runtime-resolved run the glue persisted beside the saved state.
    pub fn restore_generated(
        &mut self,
        id: String,
        used_eu: i64,
        recipe_energy: i64,
        recipe_max_eu: i64,
    ) {
        self.active = None;
        self.active_generated = Some(id);
        self.used_eu = used_eu.max(0);
        self.recipe_energy = recipe_energy.max(0);
        self.recipe_max_eu = recipe_max_eu.max(0);
    }

    /// The active recipe's id, jar row or runtime-resolved candidate.
    pub fn active_id(&self) -> Option<&str> {
        self.active.or(self.active_generated.as_deref())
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
                self.active_generated
                    .as_deref()
                    .and_then(|id| ports.generated_brewery_by_id(id))
            } else {
                None
            };
            let candidate = locked
                .filter(|found| found.can_start(ports, tier))
                .or_else(|| {
                    ports
                        .generated_brewery()
                        .filter(|found| found.can_start(ports, tier))
                });
            if let Some(found) = candidate {
                if self.active_id() != Some(found.id.as_str()) || self.efficiency == 0 {
                    self.max_efficiency =
                        brewery_max_efficiency_ticks(tier, BREWERY_EU, found.total_eu());
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                found.take_inputs(ports, tier);
                self.active = None;
                self.active_generated = Some(found.id.clone());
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
        let crafted = None;
        let found = self
            .active_generated
            .as_deref()
            .and_then(|id| ports.generated_brewery_by_id(id));
        if found.is_none() && self.active_generated.is_some() {
            self.active_generated = None;
            self.used_eu = 0;
            self.recipe_energy = 0;
            self.recipe_max_eu = 0;
        }
        if let Some(found) = found {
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
            self.active_generated = None;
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

/// The recipe table of one family. The furnace family's rows resolve at run time from
/// the smelting recipes in force (the mojangtables gate), so its table is empty; the
/// macerator rows stay MI jar data (see [`MACERATOR_RECIPES`]).
pub fn batch_recipes(kind: BatchKind) -> &'static [BatchRecipe] {
    match kind {
        BatchKind::Furnace => &[],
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
    batch_multiplier_parts(
        recipe.input,
        recipe.input_amount,
        recipe.output,
        recipe.output_amount,
        ports,
        max_multiplier,
    )
}

/// The batch multiplier over a runtime-resolved candidate's parts, as
/// [`batch_multiplier`] computes it over a table row's.
fn batch_multiplier_candidate(
    candidate: &BatchCandidate,
    ports: &dyn Ports,
    max_multiplier: u32,
) -> Option<u32> {
    batch_multiplier_parts(
        &candidate.input,
        candidate.input_amount,
        &candidate.output,
        candidate.output_amount,
        ports,
        max_multiplier,
    )
}

/// The shared multiplier maths: the largest batch the inputs present and the outputs
/// fit, capped at `max_multiplier`, with upstream's floor of 1 still passing the
/// output simulation.
fn batch_multiplier_parts(
    input: &str,
    input_amount: u32,
    output: &str,
    output_amount: u32,
    ports: &dyn Ports,
    max_multiplier: u32,
) -> Option<u32> {
    if max_multiplier <= 1 {
        return Some(1);
    }
    let input_multiplier =
        (ports.count_named(input, None) / input_amount.max(1)).min(max_multiplier);
    if input_multiplier == 0 {
        return None;
    }
    // `calculateItemOutputRecipeMultiplier`: binary search for the largest fitting batch.
    let mut multiplier = 1u32;
    let mut maximum = max_multiplier;
    while multiplier < maximum {
        let middle = (multiplier + maximum).div_ceil(2);
        let wanted = output_amount.saturating_mul(middle);
        if ports.room_named(output, None, wanted) >= wanted {
            multiplier = middle;
        } else {
            maximum = middle - 1;
        }
    }
    let chosen = input_multiplier.min(multiplier).max(1);
    // Upstream's floor of 1 still has to pass `canStartRecipe`'s output simulation: a batch
    // whose outputs do not fit even once does not start.
    let wanted = output_amount.saturating_mul(chosen);
    if ports.room_named(output, None, wanted) < wanted {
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
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// The active runtime-resolved candidate's id, when the run came from the game's
    /// smelting recipes instead of the macerator table (restored by the glue).
    pub active_generated: Option<String>,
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
            active_generated: None,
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
            active_generated: None,
            multiplier,
        }
    }

    /// Restores a runtime-resolved run the glue persisted beside the saved state.
    pub fn restore_generated(
        &mut self,
        id: String,
        used_eu: i64,
        recipe_energy: i64,
        recipe_max_eu: i64,
        multiplier: u32,
    ) {
        self.active = None;
        self.active_generated = Some(id);
        self.used_eu = used_eu.max(0);
        self.recipe_energy = recipe_energy.max(0);
        self.recipe_max_eu = recipe_max_eu.max(0);
        self.multiplier = multiplier.max(1);
    }

    /// The active recipe's id, table row or runtime-resolved candidate.
    pub fn active_id(&self) -> Option<&str> {
        self.active.or(self.active_generated.as_deref())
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
                self.active_generated = None;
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
            let locked_candidate = if self.efficiency > 0 {
                self.active_generated
                    .as_deref()
                    .and_then(|id| ports.generated_batch_by_id(id))
                    .filter(|found| found.eu <= tier.max_eu())
                    .and_then(|found| {
                        batch_multiplier_candidate(&found, ports, max_multiplier)
                            .map(|multiplier| (found, multiplier))
                    })
            } else {
                None
            };
            let locked_table = locked.and_then(|recipe| {
                batch_multiplier(recipe, ports, max_multiplier)
                    .map(|multiplier| (recipe, multiplier))
            });
            let table_find = batch_recipes(tier.kind())
                .iter()
                .filter(|recipe| recipe.eu <= tier.max_eu())
                .find_map(|recipe| {
                    batch_multiplier(recipe, ports, max_multiplier)
                        .map(|multiplier| (recipe, multiplier))
                });
            let generated_new = ports
                .generated_batch()
                .filter(|found| found.eu <= tier.max_eu())
                .and_then(|found| {
                    batch_multiplier_candidate(&found, ports, max_multiplier)
                        .map(|multiplier| (found, multiplier))
                });
            // Locked row first (warm machine), then the table, then a fresh candidate.
            let (table_candidate, generated_candidate) =
                if locked_table.is_some() || locked_candidate.is_some() {
                    (locked_table, locked_candidate)
                } else {
                    (table_find, generated_new)
                };
            // (id, eu, untransformed total, multiplier)
            let found_summary = match (&table_candidate, &generated_candidate) {
                (Some((recipe, multiplier)), _) => Some((
                    recipe.id.to_owned(),
                    recipe.eu,
                    recipe.total_eu(),
                    *multiplier,
                )),
                (None, Some((candidate, multiplier))) => Some((
                    candidate.id.clone(),
                    candidate.eu,
                    candidate.total_eu(),
                    *multiplier,
                )),
                (None, None) => None,
            };
            if let Some((found_id, found_eu, found_total_raw, multiplier)) = found_summary {
                let total = batch_transform(found_total_raw, multiplier);
                if self.active_id() != Some(found_id.as_str()) || self.efficiency == 0 {
                    self.max_efficiency =
                        batch_max_efficiency_ticks(tier, found_eu, total, multiplier);
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                match (&table_candidate, &generated_candidate) {
                    (Some((recipe, _)), _) => {
                        ports.take(
                            &ItemSpec::plain(recipe.input),
                            recipe.input_amount.saturating_mul(multiplier),
                        );
                        self.active = Some(recipe.id);
                        self.active_generated = None;
                    }
                    (None, Some((candidate, _))) => {
                        ports.take_named(
                            &candidate.input,
                            None,
                            candidate.input_amount.saturating_mul(multiplier),
                        );
                        self.active = None;
                        self.active_generated = Some(candidate.id.clone());
                    }
                    (None, None) => unreachable!("found_summary.is_some() above"),
                }
                self.used_eu = 0;
                self.multiplier = multiplier;
                self.recipe_energy = total;
                self.recipe_max_eu =
                    batch_recipe_max_eu(tier, found_eu, total, self.efficiency, multiplier);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut finished = false;
        let mut crafted = None;
        let jar_found = self.active.and_then(|id| batch_recipe_id(tier.kind(), id));
        let candidate_found = if jar_found.is_none() {
            self.active_generated
                .as_deref()
                .and_then(|id| ports.generated_batch_by_id(id))
        } else {
            None
        };
        if jar_found.is_none()
            && candidate_found.is_none()
            && (self.active.is_some() || self.active_generated.is_some())
        {
            self.active = None;
            self.active_generated = None;
            self.used_eu = 0;
            self.recipe_energy = 0;
            self.recipe_max_eu = 0;
        }
        // (eu, output item, output amount) of the run in progress, table row or candidate.
        let found_parts = match (jar_found, &candidate_found) {
            (Some(recipe), _) => Some((recipe.eu, recipe.output.to_owned(), recipe.output_amount)),
            (None, Some(candidate)) => Some((
                candidate.eu,
                candidate.output.clone(),
                candidate.output_amount,
            )),
            (None, None) => None,
        };
        if let Some((found_eu, found_output, found_output_amount)) = found_parts {
            self.recipe_max_eu = batch_recipe_max_eu(
                tier,
                found_eu,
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
                    let leftover = ports.put_named(
                        &found_output,
                        None,
                        found_output_amount.saturating_mul(self.multiplier),
                    );
                    debug_assert_eq!(leftover, 0, "a batch output without room is lost");
                    self.used_eu = 0;
                    finished = true;
                    crafted = jar_found.map(|recipe| recipe.id);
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
            self.active_generated = None;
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
/// over the same four lists (items and fluids, in and out) for each. The canning and
/// composter rows are the jar/manager tables first; their runtime-generated rows and the
/// brewery row are the candidates the glue derives from the game's data at run time
/// (slice 32's route), carried by name because their items are not `static` specs.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ArrayRecipeRef {
    Canning(&'static CanningRecipe),
    Composter(ComposterRecipeRef),
    Brewery(BreweryCandidate),
    /// A generated canning row the glue resolved (deviation 46's canning half).
    CanningGenerated(CanningCandidate),
    /// A generated composter row the glue resolved (deviation 46's composter half).
    ComposterGenerated(CompostCandidate),
}

impl ArrayRecipeRef {
    fn id(&self) -> &str {
        match self {
            Self::Canning(recipe) => recipe.id,
            Self::Composter(recipe) => recipe.id(),
            Self::Brewery(candidate) => &candidate.id,
            Self::CanningGenerated(candidate) => &candidate.id,
            Self::ComposterGenerated(candidate) => &candidate.id,
        }
    }

    /// The runtime-resolved id of a generated row, `None` for a static one: the run
    /// rides `active_generated` instead of `active`.
    fn generated_id(&self) -> Option<&str> {
        match self {
            Self::Brewery(candidate) => Some(&candidate.id),
            Self::CanningGenerated(candidate) => Some(&candidate.id),
            Self::ComposterGenerated(candidate) => Some(&candidate.id),
            Self::Canning(_) | Self::Composter(_) => None,
        }
    }

    fn eu(&self) -> i32 {
        match self {
            Self::Canning(recipe) => recipe.eu,
            Self::Composter(recipe) => recipe.eu(),
            Self::Brewery(_) => BREWERY_EU,
            Self::CanningGenerated(candidate) => candidate.eu,
            Self::ComposterGenerated(_) => GENERATED_EU,
        }
    }

    /// One single run's EU before the multiplier and percentage.
    fn total_eu(&self) -> i64 {
        match self {
            Self::Canning(recipe) => recipe.total_eu(),
            Self::Composter(recipe) => recipe.total_eu(),
            Self::Brewery(candidate) => candidate.total_eu(),
            Self::CanningGenerated(candidate) => candidate.total_eu(),
            Self::ComposterGenerated(_) => i64::from(GENERATED_EU) * i64::from(GENERATED_DURATION),
        }
    }

    /// `calculateItemInputRecipeMultiplier`: the placed inputs divided by one run's amount,
    /// over every item input, capped at the placed machines' count.
    fn item_input_multiplier(&self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
        let mut multiplier = max_multiplier;
        for (item, amount) in self.item_inputs() {
            multiplier = multiplier
                .min(ports.count_named(&item.item, item.potion.as_deref()) / amount.max(1));
        }
        multiplier
    }

    /// Every item output of `multiplier` runs fits in the output slots.
    fn item_output_fits(&self, ports: &dyn Ports, multiplier: u32) -> bool {
        self.item_outputs().into_iter().all(|(item, amount)| {
            let wanted = amount.saturating_mul(multiplier);
            ports.room_named(&item.item, item.potion.as_deref(), wanted) >= wanted
        })
    }

    /// `calculateItemOutputRecipeMultiplier`: the largest batch (from 1) whose outputs fit.
    fn item_output_multiplier(&self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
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
    fn fluid_input_multiplier(&self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
        let mut multiplier = max_multiplier;
        for (fluid, amount) in self.fluid_inputs() {
            multiplier = multiplier.min((ports.fluid(INPUT_TANK, fluid) / amount.max(1)) as u32);
        }
        multiplier
    }

    /// `calculateFluidOutputRecipeMultiplier`: the output tank's room divided by one run's
    /// give (the cap itself when the recipe gives no fluid).
    fn fluid_output_multiplier(&self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
        let mut multiplier = max_multiplier;
        for (fluid, amount) in self.fluid_outputs() {
            let room = ports.fluid_room(OUTPUT_TANK, fluid, i32::MAX);
            multiplier = multiplier.min((room / amount.max(1)) as u32);
        }
        multiplier
    }

    /// `MultipliedCrafterComponent.calculateMultiplier`: any stage at or below 1 yields a
    /// single run; otherwise the item and fluid stage minima, capped by the machines placed.
    fn calculate_multiplier(&self, ports: &dyn Ports, max_multiplier: u32) -> u32 {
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
    fn can_start_at(&self, ports: &dyn Ports, multiplier: u32) -> bool {
        self.item_inputs().into_iter().all(|(item, amount)| {
            ports.count_named(&item.item, item.potion.as_deref())
                >= amount.saturating_mul(multiplier)
        }) && self.fluid_inputs().into_iter().all(|(fluid, amount)| {
            ports.fluid(INPUT_TANK, fluid) >= amount.saturating_mul(multiplier as i32)
        }) && self.item_output_fits(ports, multiplier)
            && self.fluid_outputs().into_iter().all(|(fluid, amount)| {
                ports.fluid_room(OUTPUT_TANK, fluid, amount.saturating_mul(multiplier as i32))
                    >= amount.saturating_mul(multiplier as i32)
            })
    }

    /// Takes `multiplier` runs' inputs at the start.
    fn take_inputs(&self, ports: &mut dyn Ports, multiplier: u32) {
        for (item, amount) in self.item_inputs() {
            ports.take_named(
                &item.item,
                item.potion.as_deref(),
                amount.saturating_mul(multiplier),
            );
        }
        for (fluid, amount) in self.fluid_inputs() {
            ports.take_fluid(INPUT_TANK, fluid, amount.saturating_mul(multiplier as i32));
        }
    }

    /// Gives `multiplier` runs' outputs at the end.
    fn apply_outputs(&self, ports: &mut dyn Ports, multiplier: u32) {
        for (item, amount) in self.item_outputs() {
            let leftover = ports.put_named(
                &item.item,
                item.potion.as_deref(),
                amount.saturating_mul(multiplier),
            );
            debug_assert_eq!(leftover, 0, "a batch item output without room is lost");
        }
        for (fluid, amount) in self.fluid_outputs() {
            let leftover =
                ports.put_fluid(OUTPUT_TANK, fluid, amount.saturating_mul(multiplier as i32));
            debug_assert_eq!(leftover, 0, "a batch fluid output without room is lost");
        }
    }

    /// One run's item inputs as `(item, amount)` pairs, by name: the static rows convert
    /// their specs, the brewery candidate already names its items.
    fn item_inputs(&self) -> Vec<(OwnedSpec, u32)> {
        match self {
            Self::Canning(recipe) => recipe
                .item_inputs
                .iter()
                .map(|input| (owned_spec(input.item), input.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Manager(recipe)) => recipe
                .item_inputs
                .iter()
                .map(|input| (owned_spec(input.item), input.amount))
                .collect(),
            Self::Brewery(candidate) => vec![
                (candidate.input.clone(), BREWERY_INPUT_COUNT),
                (OwnedSpec::plain(&candidate.reagent), 1),
            ],
            Self::CanningGenerated(candidate) => candidate.item_inputs.clone(),
            Self::ComposterGenerated(candidate) => {
                vec![(OwnedSpec::plain(&candidate.item), candidate.amount)]
            }
        }
    }

    /// One run's item outputs as `(item, amount)` pairs, by name.
    fn item_outputs(&self) -> Vec<(OwnedSpec, u32)> {
        match self {
            Self::Canning(recipe) => recipe
                .item_outputs
                .iter()
                .map(|output| (owned_spec(output.item), output.amount))
                .collect(),
            Self::Composter(ComposterRecipeRef::Manager(recipe)) => recipe
                .item_outputs
                .iter()
                .map(|output| (owned_spec(output.item), output.amount))
                .collect(),
            Self::Brewery(candidate) => {
                vec![(candidate.output.clone(), BREWERY_OUTPUT_COUNT)]
            }
            Self::CanningGenerated(candidate) => candidate.item_outputs.clone(),
            Self::ComposterGenerated(_) => vec![(OwnedSpec::plain(BONE_MEAL), 2)],
        }
    }

    /// One run's fluid inputs as `(fluid, millibuckets)` pairs.
    fn fluid_inputs(&self) -> Vec<(&str, i32)> {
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
            Self::Brewery(_) => vec![(BLAZING_ESSENCE, BREWERY_ESSENCE_MB)],
            Self::CanningGenerated(candidate) => candidate
                .fluid_inputs
                .iter()
                .map(|(fluid, amount)| (fluid.as_str(), *amount))
                .collect(),
            Self::ComposterGenerated(_) => Vec::new(),
        }
    }

    /// One run's fluid outputs as `(fluid, millibuckets)` pairs.
    fn fluid_outputs(&self) -> Vec<(&str, i32)> {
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
            Self::Brewery(_) => Vec::new(),
            Self::CanningGenerated(candidate) => candidate
                .fluid_outputs
                .iter()
                .map(|(fluid, amount)| (fluid.as_str(), *amount))
                .collect(),
            Self::ComposterGenerated(_) => Vec::new(),
        }
    }
}

/// The owned form of a static item spec, for the array's named stage lists.
fn owned_spec(item: ItemSpec) -> OwnedSpec {
    OwnedSpec {
        item: item.id.to_owned(),
        potion: item.potion.map(ToOwned::to_owned),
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
        // Brewery rows are runtime-resolved; they resolve through the ports
        // (`array_recipe_ref_for`), not a table.
        ArrayFamily::Brewery => None,
    }
}

/// The recipe of `family` with this id, resolving a runtime-generated row through
/// the glue's own read (`generated_*_by_id`) when no static table holds the id, so a
/// run in progress finishes into the row it started from.
fn array_recipe_ref_for(
    ports: &dyn Ports,
    family: ArrayFamily,
    id: &str,
) -> Option<ArrayRecipeRef> {
    match family {
        ArrayFamily::Brewery => ports
            .generated_brewery_by_id(id)
            .map(ArrayRecipeRef::Brewery),
        ArrayFamily::Canning => array_recipe_ref(family, id).or_else(|| {
            ports
                .generated_canning_by_id(id)
                .map(ArrayRecipeRef::CanningGenerated)
        }),
        ArrayFamily::Composter => array_recipe_ref(family, id).or_else(|| {
            ports
                .generated_compost_by_id(id)
                .map(ArrayRecipeRef::ComposterGenerated)
        }),
    }
}

/// The static-table recipe id of `family` with this id, if its table still holds
/// it. Brewery rows are runtime-resolved and have no static id.
pub fn array_recipe_id(family: ArrayFamily, id: &str) -> Option<&'static str> {
    match family {
        ArrayFamily::Canning => RECIPES
            .iter()
            .find(|recipe| recipe.id == id)
            .map(|recipe| recipe.id),
        ArrayFamily::Composter => composter_recipe_id(id),
        ArrayFamily::Brewery => None,
    }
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
        // The jar rows first, then the runtime-generated canning family, as the
        // single canning machine's own list orders them.
        ArrayFamily::Canning => RECIPES
            .iter()
            .filter(|recipe| recipe.eu <= MAX_EU)
            .find_map(|recipe| try_recipe(ArrayRecipeRef::Canning(recipe)))
            .or_else(|| {
                ports
                    .generated_canning()
                    .filter(|candidate| candidate.eu <= MAX_EU)
                    .and_then(|candidate| try_recipe(ArrayRecipeRef::CanningGenerated(candidate)))
            }),
        ArrayFamily::Composter => {
            let manager =
                ArrayRecipeRef::Composter(ComposterRecipeRef::Manager(&COMPOSTED_MANURE_RECIPE));
            if manager.eu() <= MAX_EU
                && let Some(found) = try_recipe(manager)
            {
                return Some(found);
            }
            // Manager family first, then the generated one, as upstream's list orders it.
            ports
                .generated_compost()
                .filter(|_| GENERATED_EU <= MAX_EU)
                .and_then(|candidate| try_recipe(ArrayRecipeRef::ComposterGenerated(candidate)))
        }
        ArrayFamily::Brewery => ports
            .generated_brewery()
            .filter(|candidate| candidate.total_eu() > 0 && BREWERY_EU <= MAX_EU)
            .and_then(|candidate| try_recipe(ArrayRecipeRef::Brewery(candidate))),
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
#[derive(Debug, Clone, PartialEq, Eq, Default)]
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
    /// The active runtime-resolved candidate's id (a brewery row), if any.
    pub active_generated: Option<String>,
    /// The active run's batch multiplier.
    pub multiplier: u32,
}

/// What `/extended_industrialization info` prints for an array.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// The active runtime-resolved candidate's id (a brewery row), if any.
    pub active_generated: Option<String>,
    /// The active run's batch multiplier.
    pub multiplier: u32,
    /// Progress through the active run, in thousandths.
    pub progress_permille: u16,
}

/// What one array tick did.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ArrayTick {
    /// EU the tick consumed from the buffer.
    pub energy_used_eu: i64,
    /// The recipe that finished this tick, if one did.
    pub crafted: Option<String>,
    /// Whether the machine ran this tick.
    pub active: bool,
}

/// The processing array's state: its FE buffer, the run in progress with its multiplier, and
/// the overclock ticks. The family it runs is whatever machine block stands in its slot
/// (passed each tick), the slots and tanks belong to the block entity, not here.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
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
    /// The active runtime-resolved candidate's id (a generated canning,
    /// composter or brewery row); a warm machine stays locked to it the same way.
    pub active_generated: Option<String>,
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
        // A runtime-resolved run rides its generated id; the tick re-derives
        // the row through the ports and clears it if the row (or its family)
        // is gone, as upstream resets a lost recipe.
        let active_generated = if active.is_none() {
            saved.active_generated.clone()
        } else {
            None
        };
        let has_run = active.is_some() || active_generated.is_some();
        let (used_eu, recipe_energy, recipe_max_eu, multiplier) = if has_run {
            (
                saved.used_eu.max(0),
                saved.recipe_energy.max(0),
                saved.recipe_max_eu.max(0),
                saved.multiplier.max(1),
            )
        } else {
            // Keep the last finished run's multiplier for the readout; the next start
            // always recalculates it from the machines placed and inputs present.
            (0, 0, 0, saved.multiplier)
        };
        Self {
            energy: saved.energy.clamp(0, CAPACITY_FE),
            used_eu,
            recipe_energy,
            recipe_max_eu,
            efficiency: saved.efficiency.max(0),
            max_efficiency: saved.max_efficiency.max(0),
            active,
            active_generated,
            multiplier,
        }
    }

    /// The active recipe's id, jar/manager row or runtime-resolved candidate.
    pub fn active_id(&self) -> Option<&str> {
        self.active.or(self.active_generated.as_deref())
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
            active_generated: self.active_generated.clone(),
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
            self.active_generated = None;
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
            active_generated: self.active_generated.clone(),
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
                self.active_id()
                    .and_then(|id| array_recipe_ref_for(ports, family, id))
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
                if self.active_id() != Some(found.id()) || self.efficiency == 0 {
                    self.max_efficiency = array_max_efficiency_ticks(found.eu(), total, multiplier);
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                found.take_inputs(ports, multiplier);
                if let Some(id) = found.generated_id() {
                    self.active = None;
                    self.active_generated = Some(id.to_owned());
                } else {
                    self.active = array_recipe_id(family, found.id());
                    self.active_generated = None;
                }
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
        let found = self
            .active_id()
            .and_then(|id| array_recipe_ref_for(ports, family, id));
        if found.is_none() && self.active_generated.is_some() {
            self.active_generated = None;
            self.used_eu = 0;
            self.recipe_energy = 0;
            self.recipe_max_eu = 0;
        }
        if let Some(found) = &found {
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
                    crafted = Some(found.id().to_owned());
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
            self.active_generated = None;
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
    /// Whether the tick refused a potion in the input slot because no runtime read at
    /// this pin resolves a named potion's effects (the mojangtables gate): nothing was
    /// consumed, spent or applied.
    pub blocked_potion: bool,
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
            // GATE (mojangtables slice): no runtime read at this pin resolves a named
            // potion's effects, so a potion in the input slot is refused outright -
            // not consumed, not spent on, nothing applied - instead of resolving it
            // from a shipped vanilla table. A run already loaded (its effects saved by
            // id) still counts down below.
            self.effects.clear();
            self.total_ticks = 0;
            self.remaining_ticks = 0;
            if ports.potion().is_some() {
                tick.blocked_potion = true;
                return tick;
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
// 21). Slice 33 records the placer (MI `PlacedByComponent`'s saved
// "placer" UUID string, written at placement through the pin's
// placed-by notice) and excludes it from the toggle's hurt; the
// fake-player source, enchantment surcharge and kill advancement stay
// deviation 39, so the hurt still carries no causing entity.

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
/// Saved block-entity key for the placing player's UUID string (MI
/// `PlacedByComponent.writeNbt`: `putString("placer", placerId)`).
pub const LETHAL_PLACER_KEY: &str = "placer";

/// Whether one living entity in the box may be hurt
/// (`LethalTeslaCoilComponent.canDamageEntity`): a non-player always may;
/// a player only with the toggle on and never when it is the recorded
/// placer. `entity_uuid` is the player's UUID when resolved (`None` for
/// non-players); with no placer recorded any player may be hurt.
#[must_use]
pub fn lethal_can_hurt(
    is_player: bool,
    damages_players: bool,
    entity_uuid: Option<u128>,
    placer_uuid: Option<u128>,
) -> bool {
    if !is_player {
        return true;
    }
    damages_players && entity_uuid != placer_uuid
}

/// The canonical UUID string an upstream placer id saves as.
#[must_use]
pub fn lethal_placer_string(uuid: u128) -> String {
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (uuid >> 96) as u32,
        (uuid >> 80) as u16,
        (uuid >> 64) as u16,
        (uuid >> 48) as u16,
        uuid & 0xffff_ffff_ffff
    )
}

/// Parses a canonical UUID string [`lethal_placer_string`] wrote; any
/// other text (upstream's unreadable placer included) is no placer.
#[must_use]
pub fn lethal_placer_uuid(text: &str) -> Option<u128> {
    let bytes = text.as_bytes();
    if bytes.len() != 36 {
        return None;
    }
    let mut uuid: u128 = 0;
    for (index, byte) in bytes.iter().enumerate() {
        if matches!(index, 8 | 13 | 18 | 23) {
            if *byte != b'-' {
                return None;
            }
            continue;
        }
        let digit = (*byte as char).to_digit(16)? as u128;
        uuid = (uuid << 4) | digit;
    }
    Some(uuid)
}

/// The fake player's name (`new GameProfile(ownerUUID, "Tesla")` in
/// `EIDamageTypes.teslaFakePlayer`).
pub const LETHAL_FAKE_PLAYER_NAME: &str = "Tesla";

/// The fake-player identity a lethal hurt credits
/// (`EIDamageTypes.teslaFakePlayer`): the recorded placer's UUID under
/// [`LETHAL_FAKE_PLAYER_NAME`], or no fake source when no placer is
/// recorded (a setblock/dispenser placement hurts with no causing entity,
/// slice 33's differential shape).
#[must_use]
pub fn lethal_fake_player(placer_uuid: Option<u128>) -> Option<(u128, &'static str)> {
    placer_uuid.map(|uuid| (uuid, LETHAL_FAKE_PLAYER_NAME))
}

/// The kill criterion's trigger id (`EICriterionTriggers.KILLED_BY_LETHAL_TESLA_COIL`,
/// slice 37): fired on the real placer when the coil's hurt kills.
pub const LETHAL_KILL_TRIGGER_ID: &str = "extended_industrialization:killed_by_lethal_tesla_coil";

/// Whether a kill criterion's `entity` conditions match the killed entity
/// (upstream `TriggerInstance.matches`): every `type` requirement in the
/// conditions must equal the killed entity's type id; a criterion with no
/// `type` requirement matches any kill. `conditions_json` is the criterion
/// conditions exactly as the game lends them (the shipped kill_wither
/// criterion carries one `entity_properties` condition on `this`).
#[must_use]
pub fn lethal_kill_criterion_matches(conditions_json: &str, killed_type_id: &str) -> bool {
    let bytes = conditions_json.as_bytes();
    let mut i = 0;
    while i + 6 <= bytes.len() {
        if &bytes[i..i + 6] == b"\"type\"" {
            let mut j = i + 6;
            while j < bytes.len() && matches!(bytes[j], b' ' | b'\t' | b'\n' | b'\r' | b':') {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'"' {
                let start = j + 1;
                let mut end = start;
                while end < bytes.len() && bytes[end] != b'"' {
                    end += 1;
                }
                if &conditions_json[start..end] != killed_type_id {
                    return false;
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    true
}

/// The coil readout's `killcrit` word for one criterion test outcome
/// (slice 37): `passed` when the test matched (the game's player predicate
/// then grants), `mismatch` when the trigger fired on the placer but the
/// entity predicate refused the killed entity, `none` when never fired.
#[must_use]
pub fn lethal_killcrit_state(test_passed: Option<bool>) -> &'static str {
    match test_passed {
        Some(true) => "passed",
        Some(false) => "mismatch",
        None => "none",
    }
}

/// How many later ticks a refused kill-criterion fire retries before the
/// pending award is dropped (slice 38).
pub const LETHAL_KILLCRIT_MAX_PENDING_ATTEMPTS: u32 = 100;

/// The saved pending-fire string (`<killed type>:<attempts>`): a kill whose
/// criterion fire the game refused at the kill tick (a displaced player
/// turn) retries on later ticks instead of losing the award.
#[must_use]
pub fn lethal_killcrit_pending(killed_type_id: &str, attempts: u32) -> String {
    format!("{killed_type_id}:{attempts}")
}

/// Parse a saved pending-fire string back into its killed type and attempt
/// count (the type id itself contains a colon, so the count is the suffix
/// after the last one).
#[must_use]
pub fn lethal_killcrit_pending_parse(saved: &str) -> Option<(&str, u32)> {
    let (kind, attempts) = saved.rsplit_once(':')?;
    if kind.is_empty() {
        return None;
    }
    attempts.parse().ok().map(|count| (kind, count))
}

/// The enchantment module the lethal tag carries (slice 38): the one member
/// of `enchantment_modules/lethal_tesla_coil` upstream.
pub const LETHAL_MODULE_ITEM_ID: &str = "extended_industrialization:looting_module";

/// The item tag whose members the coil's module slot admits.
pub const LETHAL_MODULE_TAG_ID: &str =
    "extended_industrialization:enchantment_modules/lethal_tesla_coil";

/// One enchantment module's effect at the coil's fixed LV tier
/// (`datamap/EnchantmentModule`: the LV tier has no `values` entry, so the
/// fallback applies upstream too).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LethalModule {
    /// Additional FE paid per hurt tick.
    pub surcharge_fe: i32,
    /// The enchantment level the fake's sword carries.
    pub level: u32,
    /// The enchantments applied to the fake's sword.
    pub enchantments: &'static [&'static str],
}

/// The module a fitted item id names, upstream's datamap resolution for the
/// tagged lethal module at LV (fallback: level 1, eu_cost 32 EU = 320 FE).
#[must_use]
pub fn lethal_module_for(item_id: &str) -> Option<LethalModule> {
    match item_id {
        LETHAL_MODULE_ITEM_ID => Some(LethalModule {
            surcharge_fe: 32 * FE_PER_EU,
            level: 1,
            enchantments: &["minecraft:looting", "minecraft:fortune"],
        }),
        _ => None,
    }
}

/// One hurt tick's full energy cost (`getEnergyCost(tier) +
/// enchantmentModule.getAdditionalEuCost(tier)`): the plain 40 FE, plus the
/// fitted module's surcharge.
#[must_use]
pub fn lethal_tick_cost_fe(module: Option<&LethalModule>) -> i32 {
    LETHAL_TICK_COST_FE + module.map_or(0, |module| module.surcharge_fe)
}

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
    pub fn step(&mut self, energy_fe: i32, tick_cost_fe: i32) -> LethalStep {
        let energy_fe = energy_fe.max(0);
        let tick_cost_fe = tick_cost_fe.max(0);
        if energy_fe < tick_cost_fe {
            return LethalStep {
                energy_fe,
                hurt: false,
            };
        }
        let hurt = self.ticks % LETHAL_DAMAGE_INTERVAL == 0;
        self.ticks += 1;
        LethalStep {
            energy_fe: if hurt {
                energy_fe - tick_cost_fe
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

/// Whether a locked slot admits an incoming item: unlocked admits
/// anything; locked admits only its item id, and refuses an incoming
/// stack whose item id could not be resolved (slice 40).
#[must_use]
pub fn chest_lock_allows(locked: Option<&str>, incoming: Option<&str>) -> bool {
    match locked {
        None => true,
        Some(id) => incoming == Some(id),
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
    /// Per-slot locked item ids (slice 40): the one item a locked slot
    /// admits, `None` when unlocked.
    pub slot_locks: Vec<Option<String>>,
}

impl Default for ChestSaved {
    fn default() -> Self {
        Self {
            output_face: "north".to_owned(),
            extract_items: false,
            slot_bits: [3; CHEST_SLOTS],
            slot_caps: [i32::try_from(CHEST_DEFAULT_CAP).unwrap_or(64); CHEST_SLOTS],
            slot_locks: vec![None; CHEST_SLOTS],
        }
    }
}

/// The chest's configuration in force: 54 slot configs, the output face and
/// the auto-extract toggle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChestConfig {
    /// Per-slot pipe configuration, in slot order.
    pub slots: Vec<ChestSlotConfig>,
    /// Per-slot locked item ids (slice 40), in slot order.
    pub locks: Vec<Option<String>>,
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
            locks: vec![None; CHEST_SLOTS],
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
            locks: (0..CHEST_SLOTS)
                .map(|index| saved.slot_locks.get(index).cloned().flatten())
                .collect(),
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
            slot_locks: (0..CHEST_SLOTS)
                .map(|index| self.locks.get(index).cloned().flatten())
                .collect(),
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

    /// Lock one slot to an item id (or unlock it with `None`); false when
    /// the slot does not exist (slice 40).
    pub fn set_lock(&mut self, index: usize, locked: Option<&str>) -> bool {
        let Some(slot) = self.locks.get_mut(index) else {
            return false;
        };
        *slot = locked.map(str::to_owned);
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
    /// The redstone mode's word (default none).
    pub redstone: String,
}

impl Default for TransformerSaved {
    fn default() -> Self {
        Self {
            from: String::new(),
            to: String::new(),
            output_face: TRANSFORMER_DEFAULT_OUTPUT.to_owned(),
            redstone: String::new(),
        }
    }
}

/// The redstone control's signal polarity (slice 41, MI
/// `RedstoneControlComponent`): no module fitted allows always; a
/// low-signal module allows only with no signal; a high-signal module
/// only with signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RedstoneControl {
    /// No control module fitted: normal operation always allows.
    #[default]
    Ignore,
    /// Requires low signal: allows only while no neighbor signal stands.
    Low,
    /// Requires high signal: allows only while a signal stands.
    High,
}

impl RedstoneControl {
    /// The mode a harness word names.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "none" => Some(Self::Ignore),
            "low" => Some(Self::Low),
            "high" => Some(Self::High),
            _ => None,
        }
    }

    /// The saved/readout word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Ignore => "none",
            Self::Low => "low",
            Self::High => "high",
        }
    }

    /// Whether normal (extract-side) operation is allowed at this signal
    /// (`doAllowNormalOperation`: `requiresLow != hasHighSignal`, with no
    /// module always allowing).
    #[must_use]
    pub const fn allows(self, has_signal: bool) -> bool {
        match self {
            Self::Ignore => true,
            Self::Low => !has_signal,
            Self::High => has_signal,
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
    /// The redstone control's signal polarity.
    pub redstone: RedstoneControl,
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
            redstone: RedstoneControl::Ignore,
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
            redstone: RedstoneControl::from_word(&saved.redstone)
                .unwrap_or(RedstoneControl::Ignore),
        }
    }

    /// The saved form of this configuration.
    #[must_use]
    pub fn saved(&self) -> TransformerSaved {
        TransformerSaved {
            from: self.from.name().to_owned(),
            to: self.to.name().to_owned(),
            output_face: self.output_face.clone(),
            redstone: self.redstone.word().to_owned(),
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

/// One wheel notch on the speed setting (`ModifyElectricToolSpeedPacket`
/// :31-32): plus or minus one, clamped to the jar's 1..10.
#[must_use]
pub fn tool_speed_step(speed: u32, increase: bool) -> u32 {
    let next = if increase {
        speed.saturating_add(1)
    } else {
        speed.saturating_sub(1)
    };
    next.clamp(1, 10)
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

/// MI's quantum-armor prevention roll (`MIArmorEffects.quantumArmorPreventsDamage`):
/// a hit is prevented when `roll` (drawn from [0, 1)) falls under the worn
/// quantum pieces divided by four - never at zero pieces, always at four.
#[must_use]
pub fn quantum_armor_prevents(pieces: u32, roll: f64) -> bool {
    roll < f64::from(pieces) / 4.0
}

/// The amount a hit dealt with the quantum saber takes
/// (`MI.java`'s infinite-damage listener): `Integer.MAX_VALUE` when the
/// weapon is the quantum saber, the hit's own amount otherwise.
#[must_use]
pub fn infinite_damage_amount(weapon_is_quantum_saber: bool, amount: f32) -> f32 {
    if weapon_is_quantum_saber {
        i32::MAX as f32
    } else {
        amount
    }
}

/// A saber sweep's hurt amount (`ElectricToolItem.sweep`): the attacker's
/// attack damage, or `Integer.MAX_VALUE` under the infinite-damage
/// attribute (the quantum saber).
#[must_use]
pub fn sweep_damage(quantum: bool, attack_damage: f64) -> f32 {
    if quantum {
        i32::MAX as f32
    } else {
        (1.0 + attack_damage) as f32
    }
}

/// The travelling sweep entity's type id (`EIEntities.java:17`).
pub const SWEEP_ENTITY_ID: &str = "extended_industrialization:nano_saber_sweep";
/// The sweep's damage type id (`EIDamageTypes.java:58`).
pub const SWEEP_DAMAGE_TYPE_ID: &str = "extended_industrialization:nano_saber_sweep";
/// The beheading sweep's damage type id (`EIDamageTypes.java:59`).
pub const SWEEP_BEHEADING_DAMAGE_TYPE_ID: &str =
    "extended_industrialization:nano_saber_sweep_beheading";
/// The sweep entity's width in blocks (`EIEntities.java:19` sized 1.5f).
pub const SWEEP_WIDTH: f64 = 1.5;
/// The sweep entity's height in blocks (`EIEntities.java:19` sized 6f/16f).
pub const SWEEP_HEIGHT: f64 = 6.0 / 16.0;
/// The sweep's speed in blocks a tick (`NanoSaberSweepEntity.java:70` multiply(3,3,3)).
pub const SWEEP_VELOCITY_PER_TICK: f64 = 3.0;
/// The sweep's lifetime in ticks (`NanoSaberSweepEntity.java:164` 10*20).
pub const SWEEP_LIFETIME_TICKS: u64 = 200;

/// The sweep damage type for a mode (`EIDamageTypes.nanoSweep` :61-68).
#[must_use]
pub fn sweep_damage_type(beheading: bool) -> &'static str {
    if beheading {
        SWEEP_BEHEADING_DAMAGE_TYPE_ID
    } else {
        SWEEP_DAMAGE_TYPE_ID
    }
}

/// The unit vector along `delta`, or the zero vector when it has no length.
fn normalized(delta: [f64; 3]) -> [f64; 3] {
    let length = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
    if length > 0.0 && length.is_finite() {
        [delta[0] / length, delta[1] / length, delta[2] / length]
    } else {
        [0.0, 0.0, 0.0]
    }
}

/// The sweep spawn point (`ElectricToolItem.java:885`): the player's position
/// raised by half the eye height, pushed a quarter block along the look.
#[must_use]
pub fn sweep_spawn_point(player_pos: [f64; 3], eye_height: f64, look: [f64; 3]) -> [f64; 3] {
    let look = normalized(look);
    [
        player_pos[0] + look[0] * 0.25,
        player_pos[1] + eye_height / 2.0 + look[1] * 0.25,
        player_pos[2] + look[2] * 0.25,
    ]
}

/// The sweep velocity for a look direction (`NanoSaberSweepEntity.java:70`):
/// the normalized look at 3 blocks a tick.
#[must_use]
pub fn sweep_velocity(look: [f64; 3]) -> [f64; 3] {
    let look = normalized(look);
    [
        look[0] * SWEEP_VELOCITY_PER_TICK,
        look[1] * SWEEP_VELOCITY_PER_TICK,
        look[2] * SWEEP_VELOCITY_PER_TICK,
    ]
}

/// The unit direction from `from` to `to` (`ElectricToolItem.java:887`
/// motion = target.subtract(spawnPos).normalize()).
#[must_use]
pub fn sweep_direction(from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    normalized([to[0] - from[0], to[1] - from[1], to[2] - from[2]])
}

/// Whether the sweep has reached its lifetime (`NanoSaberSweepEntity.java:164`).
#[must_use]
pub const fn sweep_expired(ticks: u64) -> bool {
    ticks >= SWEEP_LIFETIME_TICKS
}

/// One tick's travel segment (`NanoSaberSweepEntity.java:143-144,187`):
/// from the origin advanced by `ticks` velocities to one velocity more.
/// The row's own position does not advance at this pin (deviation 42), so
/// the segment is computed from state, not read off the entity.
#[must_use]
pub fn sweep_segment(origin: [f64; 3], velocity: [f64; 3], ticks: u64) -> ([f64; 3], [f64; 3]) {
    let advanced = ticks as f64;
    let start = [
        origin[0] + velocity[0] * advanced,
        origin[1] + velocity[1] * advanced,
        origin[2] + velocity[2] * advanced,
    ];
    let end = [
        start[0] + velocity[0],
        start[1] + velocity[1],
        start[2] + velocity[2],
    ];
    (start, end)
}

/// Whether a block hit on the sweep's clip segment discards it
/// (`NanoSaberSweepEntity.java:176-178`, onHitBlock :228).
#[must_use]
pub const fn sweep_wall_discards(block_hit: bool) -> bool {
    block_hit
}

/// The hit box for one sweep tick (`NanoSaberSweepEntity.java:147`
/// boundingBox.expandTowards(movement)): grow max toward a positive
/// movement component and min toward a negative one.
#[must_use]
pub fn sweep_expand_towards(
    min: [f64; 3],
    max: [f64; 3],
    movement: [f64; 3],
) -> ([f64; 3], [f64; 3]) {
    let mut lo = min;
    let mut hi = max;
    for axis in 0..3 {
        if movement[axis] < 0.0 {
            lo[axis] += movement[axis];
        } else {
            hi[axis] += movement[axis];
        }
    }
    (lo, hi)
}

/// The stripped twin's name for `block`: vanilla's naming convention, named here and
/// confirmed against the registry by the caller. `None` for an id without a namespace or
/// one already stripped.
#[must_use]
pub fn stripped_candidate(block: &str) -> Option<String> {
    let (namespace, path) = block.split_once(':')?;
    if path.starts_with("stripped_") {
        return None;
    }
    Some(format!("{namespace}:stripped_{path}"))
}

/// The block a tool strips `block` into, from the glue's runtime answers: `strippable` is
/// the world's `minecraft:logs`/`minecraft:bamboo_blocks` tag read, `candidate_exists` is
/// the stripped twin resolving in the registry. No strip table is kept here.
#[must_use]
pub fn tool_strip_result(block: &str, strippable: bool, candidate_exists: bool) -> Option<String> {
    if !strippable || !candidate_exists {
        return None;
    }
    stripped_candidate(block)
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

    /// The containing-item slot's insert (`ContainerItem.ItemHandler.insertItem`
    /// with `ignoreFilter` and `ignoreLock` set): what `SteamChainsawItem.consumeFuel`
    /// does with a burnt fuel's crafting remainder. Past the burnable filter and
    /// the lock, the slot takes the remainder only when it is blank or already
    /// holds it, up to the remainder's own max stack. The leftover is upstream's
    /// silently dropped answer; returns how many went in.
    pub fn insert_remainder(&mut self, item: &str, count: u32, max_stack: u32) -> u32 {
        if count == 0 {
            return 0;
        }
        if self.fuel.as_deref().is_some_and(|held| held != item) {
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

    /// The containing-item slot's extract: take up to `count` of the stored
    /// resource out (the GUI click the command replaces). Returns how many left.
    pub fn take_fuel(&mut self, count: u32) -> u32 {
        let taken = count.min(self.fuel_count);
        self.fuel_count -= taken;
        if self.fuel_count == 0 {
            self.fuel = None;
        }
        taken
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

/// Where the feeder's next canned food comes from: a loose inventory stack, or
/// a nested container item's contents (the inventory slot holding the
/// container, and the slot inside it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeederSource {
    /// The inventory slot holding a loose stack of the wanted item.
    Loose(u32),
    /// A container stack in an inventory slot, and the slot inside it.
    Nested { container: u32, inner: usize },
}

/// The first source holding `wanted` in the feeder's extraction order (upstream
/// `RobotAutoFeederItem.inventoryTick` scans the main inventory, then Curios mod
/// slots, then nested item handlers; the mod slots are blocked at this pin): any
/// loose row first, then the first nested row in read order. `loose` is
/// (inventory slot, item id); `nested` is (inventory slot, inner slot, item id),
/// both in the order the glue reads them.
#[must_use]
pub fn feeder_first_source(
    loose: &[(u32, &str)],
    nested: &[(u32, usize, &str)],
    wanted: &str,
) -> Option<FeederSource> {
    loose
        .iter()
        .find(|(_, id)| *id == wanted)
        .map(|&(slot, _)| FeederSource::Loose(slot))
        .or_else(|| {
            nested
                .iter()
                .find(|(_, _, id)| *id == wanted)
                .map(|&(container, inner, _)| FeederSource::Nested { container, inner })
        })
}

/// The block a tool flattens `block` into, from the glue's runtime answers: `flatten_tagged`
/// is the world's `minecraft:turns_into_dirt_path` tag read and `path_exists` is
/// `minecraft:dirt_path` resolving in the registry. The 26.3 tag also lists plain dirt, which
/// vanilla's shovel (and upstream's drill flatten) does not flatten, so that one id is excluded
/// here. No flatten table is kept here.
#[must_use]
pub fn tool_flatten_result(block: &str, flatten_tagged: bool, path_exists: bool) -> Option<String> {
    if flatten_tagged && path_exists && block != "minecraft:dirt" {
        Some("minecraft:dirt_path".to_owned())
    } else {
        None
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
        /// Outputs a runtime-resolved candidate put, by name (the bench's static
        /// `outputs` cannot hold a name the test did not spell statically).
        named_outputs: Vec<(String, Option<String>, u32)>,
        /// The runtime-resolved candidates this bench hands the machine, as the glue
        /// would resolve them from the game's data.
        canning_candidate: Option<CanningCandidate>,
        compost_candidate: Option<CompostCandidate>,
        brewery_candidate: Option<BreweryCandidate>,
        batch_candidate: Option<BatchCandidate>,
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

        /// How many of `item` the output slots hold, for the assertions (static
        /// outs and named outs alike: the array's stages put by name).
        fn output_count(&self, item: ItemSpec) -> u32 {
            self.outputs
                .iter()
                .filter(|(held, _)| *held == item)
                .map(|(_, count)| *count)
                .sum::<u32>()
                + self
                    .named_outputs
                    .iter()
                    .filter(|(held, held_potion, _)| {
                        held == item.id && held_potion.as_deref() == item.potion
                    })
                    .map(|(_, _, count)| *count)
                    .sum::<u32>()
        }

        /// How many of the named item the output slots hold, for the assertions.
        fn output_count_named(&self, item: &str, potion: Option<&str>) -> u32 {
            self.outputs
                .iter()
                .filter(|(held, _)| held.id == item && held.potion == potion)
                .map(|(_, count)| *count)
                .sum::<u32>()
                + self
                    .named_outputs
                    .iter()
                    .filter(|(held, held_potion, _)| {
                        held == item && held_potion.as_deref() == potion
                    })
                    .map(|(_, _, count)| *count)
                    .sum::<u32>()
        }

        /// A bench whose glue resolves this canning candidate.
        fn with_canning(mut self, candidate: CanningCandidate) -> Self {
            self.canning_candidate = Some(candidate);
            self
        }

        /// A bench whose glue resolves this composter candidate.
        fn with_compost(mut self, candidate: CompostCandidate) -> Self {
            self.compost_candidate = Some(candidate);
            self
        }

        /// A bench whose glue resolves this brewery candidate.
        fn with_brewery(mut self, candidate: BreweryCandidate) -> Self {
            self.brewery_candidate = Some(candidate);
            self
        }

        /// A bench whose glue resolves this smelting candidate.
        fn with_batch(mut self, candidate: BatchCandidate) -> Self {
            self.batch_candidate = Some(candidate);
            self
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

        fn count_named(&self, item: &str, potion: Option<&str>) -> u32 {
            self.inputs
                .iter()
                .filter(|(held, _)| held.id == item && held.potion == potion)
                .map(|(_, count)| *count)
                .sum()
        }

        fn take_named(&mut self, item: &str, potion: Option<&str>, amount: u32) -> u32 {
            let mut left = amount;
            let mut taken = 0;
            self.inputs.retain_mut(|(held, count)| {
                if left == 0 || held.id != item || held.potion != potion {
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

        fn room_named(&self, item: &str, potion: Option<&str>, amount: u32) -> u32 {
            let mut room = 0;
            for (held, count) in &self.outputs {
                if held.id == item && held.potion == potion {
                    room += STACK_SIZE.saturating_sub(*count);
                }
            }
            for (held, held_potion, count) in &self.named_outputs {
                if held == item && held_potion.as_deref() == potion {
                    room += STACK_SIZE.saturating_sub(*count);
                }
            }
            let used_slots = self.outputs.len() + self.named_outputs.len();
            room += STACK_SIZE * (OUTPUT_SLOTS - used_slots.min(OUTPUT_SLOTS)) as u32;
            room.min(amount)
        }

        fn put_named(&mut self, item: &str, potion: Option<&str>, amount: u32) -> u32 {
            let mut left = amount;
            for (held, held_potion, count) in &mut self.named_outputs {
                if left == 0 {
                    break;
                }
                if held != item || held_potion.as_deref() != potion {
                    continue;
                }
                let fits = STACK_SIZE.saturating_sub(*count).min(left);
                *count += fits;
                left -= fits;
            }
            while left > 0 {
                let fits = STACK_SIZE.min(left);
                self.named_outputs
                    .push((item.to_owned(), potion.map(ToOwned::to_owned), fits));
                left -= fits;
            }
            left
        }

        fn generated_canning(&self) -> Option<CanningCandidate> {
            self.canning_candidate.clone()
        }

        fn generated_canning_by_id(&self, id: &str) -> Option<CanningCandidate> {
            self.canning_candidate
                .clone()
                .filter(|candidate| candidate.id == id)
        }

        fn generated_compost(&self) -> Option<CompostCandidate> {
            self.compost_candidate.clone()
        }

        fn generated_compost_by_id(&self, id: &str) -> Option<CompostCandidate> {
            self.compost_candidate
                .clone()
                .filter(|candidate| candidate.id == id)
        }

        fn generated_brewery(&self) -> Option<BreweryCandidate> {
            self.brewery_candidate.clone()
        }

        fn generated_brewery_by_id(&self, id: &str) -> Option<BreweryCandidate> {
            self.brewery_candidate
                .clone()
                .filter(|candidate| candidate.id == id)
        }

        fn generated_batch(&self) -> Option<BatchCandidate> {
            self.batch_candidate.clone()
        }

        fn generated_batch_by_id(&self, id: &str) -> Option<BatchCandidate> {
            self.batch_candidate
                .clone()
                .filter(|candidate| candidate.id == id)
        }
    }

    /// Ticks a canning machine `ticks` times (a runtime-resolved run reports no jar
    /// `crafted` id, so the run helpers that wait on one cannot drive it).
    fn tick_n(machine: &mut Canning, bench: &mut Bench, ticks: usize) {
        for _ in 0..ticks {
            machine.tick(bench);
        }
    }

    /// The canned-food candidate the glue derives for `food` at `nutrition`, with its
    /// using-converts-to remainder item if it has one: tin cans x `canned_tin_count`.
    fn canned_candidate(food: &str, nutrition: i32, remainder: Option<&str>) -> CanningCandidate {
        let tin = canned_tin_count(nutrition).expect("a food");
        let mut item_outputs = vec![(
            OwnedSpec::plain("extended_industrialization:canned_food"),
            tin,
        )];
        if let Some(remainder) = remainder {
            item_outputs.push((OwnedSpec::plain(remainder), 1));
        }
        CanningCandidate {
            id: canned_candidate_id(food),
            eu: 2,
            duration: 100,
            item_inputs: vec![
                (OwnedSpec::plain("extended_industrialization:tin_can"), tin),
                (OwnedSpec::plain(food), 1),
            ],
            fluid_inputs: Vec::new(),
            item_outputs,
            fluid_outputs: Vec::new(),
        }
    }

    /// The bucket-filling candidate the glue derives for `fluid` (its bucket item is
    /// `bucket`, whose empty side is `empty`).
    fn bucket_fill_candidate(fluid: &str, bucket: &str, empty: &str) -> CanningCandidate {
        CanningCandidate {
            id: bucket_fill_candidate_id(fluid),
            eu: 2,
            duration: 100,
            item_inputs: vec![(OwnedSpec::plain(empty), 1)],
            fluid_inputs: vec![(fluid.to_owned(), 1_000)],
            item_outputs: vec![(OwnedSpec::plain(bucket), 1)],
            fluid_outputs: Vec::new(),
        }
    }

    /// The bucket-emptying candidate the glue derives for a filled bucket item.
    fn bucket_empty_candidate(bucket: &str, fluid: &str, empty: &str) -> CanningCandidate {
        CanningCandidate {
            id: bucket_empty_candidate_id(bucket),
            eu: 2,
            duration: 100,
            item_inputs: vec![(OwnedSpec::plain(bucket), 1)],
            fluid_inputs: Vec::new(),
            item_outputs: vec![(OwnedSpec::plain(empty), 1)],
            fluid_outputs: vec![(fluid.to_owned(), 1_000)],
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
            5,
            "the jar's four rows plus EI's own mulch row; every other generated row              resolves at run time (the mojangtables gate)"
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
    fn the_canned_candidate_rules_follow_upstreams_generator() {
        // ceil(nutrition/2) tin cans: apple 4 -> 2, rabbit stew 10 -> 5, crystallized 3 -> 2.
        assert_eq!(canned_tin_count(4), Some(2));
        assert_eq!(canned_tin_count(10), Some(5));
        assert_eq!(canned_tin_count(3), Some(2));
        assert_eq!(canned_tin_count(2), Some(1));
        assert_eq!(canned_tin_count(1), Some(1));
        assert_eq!(canned_tin_count(0), None, "a non-food names no row");
        assert_eq!(canned_tin_count(-1), None);

        let apple = canned_candidate("minecraft:apple", 4, None);
        assert_eq!((apple.eu, apple.duration), (2, 100));
        assert_eq!(apple.id, "generated:canned_food|minecraft:apple");
        assert_eq!(
            generated_candidate_suffix(&apple.id, "canned_food"),
            Some("minecraft:apple")
        );
        assert_eq!(generated_candidate_suffix(&apple.id, "compost"), None);
        assert_eq!(
            apple.item_inputs,
            vec![
                (OwnedSpec::plain("extended_industrialization:tin_can"), 2),
                (OwnedSpec::plain("minecraft:apple"), 1),
            ]
        );
        assert_eq!(
            apple.item_outputs,
            vec![(
                OwnedSpec::plain("extended_industrialization:canned_food"),
                2
            )]
        );

        let stew = canned_candidate("minecraft:rabbit_stew", 10, Some("minecraft:bowl"));
        assert_eq!(
            stew.item_outputs,
            vec![
                (
                    OwnedSpec::plain("extended_industrialization:canned_food"),
                    5
                ),
                (OwnedSpec::plain("minecraft:bowl"), 1),
            ],
            "the stew's bowl comes back as its remainder"
        );

        // Mulch keeps its jar row: the item this package registers carries no food
        // component (deviation 23), so the glue cannot derive its row.
        let mulch = recipe(
            "extended_industrialization:canning_machine/generated/canned_food/extended_industrialization/mulch",
        )
        .expect("the jar canned mulch row");
        assert_eq!(mulch.item_outputs[0].amount, 1);

        // The jar blacklist stays EI's own two-id data for the glue's derivation.
        assert_eq!(
            CANNED_FOOD_BLACKLIST,
            [
                "extended_industrialization:canned_food",
                "minecraft:ominous_bottle"
            ]
        );
    }
    #[test]
    fn a_crystallized_honey_run_takes_two_tin_cans_and_the_honey() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("extended_industrialization:tin_can"), 2)
            .with_input(
                ItemSpec::plain("extended_industrialization:crystallized_honey"),
                1,
            )
            .with_canning(canned_candidate(
                "extended_industrialization:crystallized_honey",
                3,
                None,
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(
            bench.output_count_named("extended_industrialization:canned_food", None),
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
        assert_eq!(machine.active_generated, None, "the run finished");

        // Wrong container: glass bottles instead of tin cans run nothing.
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(GLASS_BOTTLE), 2)
            .with_input(
                ItemSpec::plain("extended_industrialization:crystallized_honey"),
                1,
            )
            .with_canning(canned_candidate(
                "extended_industrialization:crystallized_honey",
                3,
                None,
            ));
        tick_n(&mut machine, &mut bench, 40);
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
            .with_input(ItemSpec::plain("minecraft:apple"), 1)
            .with_canning(canned_candidate("minecraft:apple", 4, None));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(
            bench.output_count_named("extended_industrialization:canned_food", None),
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
            .with_input(ItemSpec::plain("minecraft:apple"), 1)
            .with_canning(canned_candidate("minecraft:apple", 4, None));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(bench.count(&ItemSpec::plain(GLASS_BOTTLE)), 2);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:apple")), 1);
        assert_eq!(machine.energy, CAPACITY_FE, "nothing spent");
    }
    #[test]
    fn the_bucket_candidate_rules_follow_the_fluids_bucket() {
        // The stem candidate the glue confirms against the game's fluid->bucket read.
        assert_eq!(
            bucket_fluid_candidate("minecraft:water_bucket").as_deref(),
            Some("minecraft:water")
        );
        assert_eq!(
            bucket_fluid_candidate("extended_industrialization:manure_bucket").as_deref(),
            Some("extended_industrialization:manure")
        );
        assert_eq!(bucket_fluid_candidate("minecraft:bucket"), None);
        assert_eq!(bucket_fluid_candidate("_bucket"), None);
        assert_eq!(bucket_fluid_candidate("minecraft:stone"), None);

        let fill = bucket_fill_candidate(WATER, "minecraft:water_bucket", "minecraft:bucket");
        assert_eq!((fill.eu, fill.duration), (2, 100));
        assert_eq!(fill.id, "generated:bucket_fill|minecraft:water");
        assert_eq!(fill.fluid_inputs, vec![(WATER.to_owned(), 1_000)]);
        assert_eq!(
            fill.item_inputs,
            vec![(OwnedSpec::plain("minecraft:bucket"), 1)]
        );
        assert_eq!(
            fill.item_outputs,
            vec![(OwnedSpec::plain("minecraft:water_bucket"), 1)]
        );

        let empty = bucket_empty_candidate(
            "minecraft:lava_bucket",
            "minecraft:lava",
            "minecraft:bucket",
        );
        assert_eq!(empty.id, "generated:bucket_empty|minecraft:lava_bucket");
        assert_eq!(
            empty.fluid_outputs,
            vec![("minecraft:lava".to_owned(), 1_000)]
        );
        assert_eq!(
            empty.item_outputs,
            vec![(OwnedSpec::plain("minecraft:bucket"), 1)]
        );

        // EI's own fluids name their buckets the same way (slices 25-27).
        let honey = bucket_fill_candidate(
            HONEY,
            "extended_industrialization:honey_bucket",
            "minecraft:bucket",
        );
        assert_eq!(honey.fluid_inputs, vec![(HONEY.to_owned(), 1_000)]);
        assert_eq!(
            bucket_fluid_candidate("extended_industrialization:honey_bucket").as_deref(),
            Some(HONEY)
        );
    }
    #[test]
    fn a_manure_bucket_run_takes_1000_mb_and_the_bucket() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:bucket"), 1)
            .with_fluid(INPUT_TANK, MANURE, 999)
            .with_canning(bucket_fill_candidate(
                MANURE,
                "extended_industrialization:manure_bucket",
                "minecraft:bucket",
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:bucket")), 1);
        assert_eq!(bench.fluid(INPUT_TANK, MANURE), 999, "nothing spent");
        assert_eq!(machine.energy, CAPACITY_FE, "no run started, no FE spent");

        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:bucket"), 1)
            .with_fluid(INPUT_TANK, MANURE, 1_000)
            .with_canning(bucket_fill_candidate(
                MANURE,
                "extended_industrialization:manure_bucket",
                "minecraft:bucket",
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(
            bench.output_count_named("extended_industrialization:manure_bucket", None),
            1
        );
        assert_eq!(bench.fluid(INPUT_TANK, MANURE), 0, "1000 mB spent");
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(
                ItemSpec::plain("extended_industrialization:manure_bucket"),
                1,
            )
            .with_canning(bucket_empty_candidate(
                "extended_industrialization:manure_bucket",
                MANURE,
                "minecraft:bucket",
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(bench.output_count_named("minecraft:bucket", None), 1);
        assert_eq!(bench.fluid(OUTPUT_TANK, MANURE), 1_000);
    }
    #[test]
    fn a_honey_bucket_run_takes_1000_mb_and_the_bucket() {
        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:bucket"), 1)
            .with_fluid(INPUT_TANK, HONEY, 1_000)
            .with_canning(bucket_fill_candidate(
                HONEY,
                "extended_industrialization:honey_bucket",
                "minecraft:bucket",
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(
            bench.output_count_named("extended_industrialization:honey_bucket", None),
            1
        );
        assert_eq!(bench.fluid(INPUT_TANK, HONEY), 0, "1000 mB spent");
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(
                ItemSpec::plain("extended_industrialization:honey_bucket"),
                1,
            )
            .with_canning(bucket_empty_candidate(
                "extended_industrialization:honey_bucket",
                HONEY,
                "minecraft:bucket",
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(bench.output_count_named("minecraft:bucket", None), 1);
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
            )
            .with_canning(bucket_fill_candidate(
                "extended_industrialization:distilled_water",
                "extended_industrialization:distilled_water_bucket",
                "minecraft:bucket",
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(
            bench.output_count_named("extended_industrialization:distilled_water_bucket", None),
            1
        );
        assert_eq!(
            bench.fluid(INPUT_TANK, "extended_industrialization:distilled_water"),
            0,
            "1000 mB spent"
        );
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(
                ItemSpec::plain("extended_industrialization:distilled_water_bucket"),
                1,
            )
            .with_canning(bucket_empty_candidate(
                "extended_industrialization:distilled_water_bucket",
                "extended_industrialization:distilled_water",
                "minecraft:bucket",
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(bench.output_count_named("minecraft:bucket", None), 1);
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
            .with_fluid(INPUT_TANK, WATER, 1_000)
            .with_canning(bucket_fill_candidate(
                WATER,
                "minecraft:water_bucket",
                "minecraft:bucket",
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(bench.output_count_named("minecraft:water_bucket", None), 1);
        assert_eq!(bench.fluid(INPUT_TANK, WATER), 0, "1000 mB spent");
        assert_eq!(machine.energy, CAPACITY_FE - 2_000, "200 EU spent");

        let mut machine = charged();
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:water_bucket"), 1)
            .with_canning(bucket_empty_candidate(
                "minecraft:water_bucket",
                WATER,
                "minecraft:bucket",
            ));
        tick_n(&mut machine, &mut bench, 40);
        assert_eq!(bench.output_count_named("minecraft:bucket", None), 1);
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

    #[test]
    fn a_panel_auto_output_moves_only_what_fits() {
        // EnergyStorageUtil.move(energySource, storage, Long.MAX_VALUE): the
        // neighbour's room bounds what leaves the buffer.
        assert_eq!(panel_auto_output(6_400, 32_000), 6_400);
        assert_eq!(panel_auto_output(6_400, 1_000), 1_000);
        assert_eq!(
            panel_auto_output(6_400, 0),
            0,
            "a full neighbour takes nothing"
        );
        assert_eq!(
            panel_auto_output(0, 32_000),
            0,
            "an empty buffer sends nothing"
        );
        assert_eq!(
            panel_auto_output(-5, 32_000),
            0,
            "a negative saved value is empty"
        );
        assert_eq!(panel_auto_output(6_400, -5), 0);
    }

    #[test]
    fn the_panel_config_round_trips_its_saved_words() {
        let mut config = PanelConfig::new();
        assert_eq!(config.output_face, "north");
        assert_eq!(config.redstone, RedstoneControl::Ignore);
        assert!(config.allows(false), "no module always allows");
        config.output_face = "down".to_owned();
        config.redstone = RedstoneControl::Low;
        assert!(
            !config.allows(true),
            "a low-signal module blocks on a signal"
        );
        assert!(config.allows(false));
        let saved = config.saved();
        assert_eq!(saved.output_face, "down");
        assert_eq!(saved.redstone, "low");
        assert_eq!(PanelConfig::from_saved(&saved), config);
        // An unknown face or mode word reads back as the fresh defaults.
        let junk = PanelSaved {
            output_face: "sideways".to_owned(),
            redstone: "bogus".to_owned(),
        };
        assert_eq!(PanelConfig::from_saved(&junk), PanelConfig::new());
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
    fn the_auto_extract_moves_exactly_what_the_neighbour_takes() {
        // `autoExtractFluids` drains the output tank into the neighbour's handler: the
        // neighbour takes what it accepts, never more than the tank holds.
        assert_eq!(auto_extract_moved(2_000, 700), 700);
        assert_eq!(auto_extract_moved(400, 400), 400, "the whole tank moves");
        assert_eq!(
            auto_extract_moved(400, 900),
            400,
            "never more than the tank holds"
        );
        assert_eq!(auto_extract_moved(0, 500), 0, "an empty tank moves nothing");
        assert_eq!(
            auto_extract_moved(400, 0),
            0,
            "a full neighbour takes nothing"
        );
        assert_eq!(
            auto_extract_moved(400, -5),
            0,
            "a negative acceptance moves nothing"
        );
        assert_eq!(
            auto_extract_moved(-100, 500),
            0,
            "a negative saved amount reads as empty"
        );
    }

    #[test]
    fn the_tank_keeps_its_fluid_until_the_push_empties_it() {
        assert_eq!(
            tank_after_push(Some(HONEY), 400, 150),
            (Some(HONEY.to_owned()), 250),
            "a partial push keeps the fluid and the rest"
        );
        assert_eq!(
            tank_after_push(Some(HONEY), 400, 400),
            (None, 0),
            "the last mB clears it"
        );
        assert_eq!(
            tank_after_push(None, 0, 400),
            (None, 0),
            "an empty tank pushes nothing"
        );
        assert_eq!(
            tank_after_push(Some(HONEY), 400, 0),
            (Some(HONEY.to_owned()), 400)
        );
    }

    #[test]
    fn a_farmer_pushes_only_its_occupied_output_slots() {
        // `MIInventory.autoExtractItems` walks the inventory; the farmer's input pair is
        // never pushed, and an empty output has nothing to move.
        assert_eq!(
            farmer_extractable_slots(&[true, true, true, false]),
            vec![2],
            "one occupied output"
        );
        assert_eq!(
            farmer_extractable_slots(&[false, false, true, true]),
            vec![2, 3],
            "both outputs, in slot order"
        );
        assert!(
            farmer_extractable_slots(&[true, true, false, false]).is_empty(),
            "the input pair is never pushed"
        );
        assert!(
            farmer_extractable_slots(&[]).is_empty(),
            "a missing slot list pushes nothing"
        );
    }

    #[test]
    fn a_pushed_stack_keeps_what_the_neighbour_did_not_take() {
        assert_eq!(
            stack_after_push(64, 64),
            None,
            "a fully accepted stack empties"
        );
        assert_eq!(stack_after_push(64, 10), Some(54), "the rest stays");
        assert_eq!(
            stack_after_push(5, 0),
            Some(5),
            "a full neighbour takes nothing"
        );
        assert_eq!(stack_after_push(5, 9), None, "never keeps a negative count");
    }

    #[test]
    fn a_farmer_slot_defaults_to_64_and_clamps_its_adjusted_capacity() {
        assert_eq!(farmer_slot_cap(&[], 0), 64, "an unsaved slot starts at 64");
        assert_eq!(farmer_slot_cap(&[8, 0], 0), 8, "a saved cap is read back");
        assert_eq!(farmer_slot_cap(&[8, 0], 1), 0, "a zero cap refuses all");
        assert_eq!(farmer_slot_cap(&[8, 0], 3), 64, "later slots default to 64");
        assert_eq!(
            farmer_cap_step(64, -8),
            56,
            "the GUI stepper lowers the cap"
        );
        assert_eq!(farmer_cap_step(3, -8), 0, "the cap floors at zero");
        assert_eq!(farmer_cap_step(60, 8), 64, "the cap ceilings at 64");
    }

    #[test]
    fn the_farmer_gui_cycles_its_output_face_in_direction_order() {
        assert_eq!(
            farmer_face_cycle("east", 1),
            "down",
            "Direction order wraps east to down"
        );
        assert_eq!(farmer_face_cycle("north", 1), "south");
        assert_eq!(farmer_face_cycle("north", -1), "up");
        assert_eq!(farmer_face_cycle("down", -1), "east");
        assert_eq!(
            farmer_face_cycle("sideways", 1),
            "south",
            "an unknown word falls back to north before the step"
        );
    }

    #[test]
    fn a_farmer_slot_with_a_reduced_adjusted_capacity_refuses_the_insert() {
        assert!(farmer_cap_admits(64, 63), "a default slot has room");
        assert!(!farmer_cap_admits(64, 64), "a full default slot refuses");
        assert!(
            farmer_cap_admits(8, 7),
            "a lowered cap still admits below it"
        );
        assert!(
            !farmer_cap_admits(8, 8),
            "the lowered cap stops inserts at 8"
        );
        assert!(
            !farmer_cap_admits(0, 0),
            "a zero cap refuses even an empty slot"
        );
    }

    #[test]
    fn the_extractor_pumps_100_ticks_then_takes_one_honey_level() {
        let mut bench = HiveBench::new(Some(3));
        let mut extractor = Extractor::from_saved(32_000, 0);
        for _ in 0..99 {
            let tick = extractor.tick(&mut bench, false);
            assert!(tick.active);
            assert!(!tick.harvested);
        }
        assert_eq!(extractor.pumping_ticks, 99);
        assert_eq!(
            bench.honey_mb, 0,
            "nothing is collected before the 100th tick"
        );
        assert_eq!(bench.level, Some(3));
        let tick = extractor.tick(&mut bench, false);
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
            let tick = extractor.tick(&mut bench, false);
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
            extractor.tick(&mut bench, false);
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
        let tick = extractor.tick(&mut bench, false);
        assert!(!tick.harvested);
        assert_eq!(bench.level, Some(5), "no room, no level taken");
        assert_eq!(bench.honey_mb, EXTRACTOR_TANK_MB - 399);
    }

    #[test]
    fn the_extractor_holds_its_pumping_ticks_while_unpowered() {
        let mut bench = HiveBench::new(Some(1));
        let mut extractor = Extractor::from_saved(0, 40);
        let tick = extractor.tick(&mut bench, false);
        assert!(!tick.active);
        assert_eq!(
            extractor.pumping_ticks, 40,
            "an unpaid tick does not advance the pump"
        );
        assert_eq!(extractor.insert_fe(50_000), 32_000);
        assert_eq!(extractor.energy, 32_000);
    }

    #[test]
    fn the_extractor_redstone_module_gates_its_pump() {
        // `RedstoneControlComponent` wraps the whole harvesting tick
        // (`doAllowNormalOperation`): a low-signal module with a neighbour signal
        // banks no pumping ticks, spends no FE and takes no honey level.
        let mut bench = HiveBench::new(Some(3));
        let mut extractor = Extractor::from_saved(4_000, 0).with_redstone(RedstoneControl::Low);
        for _ in 0..120 {
            let tick = extractor.tick(&mut bench, true);
            assert!(!tick.active, "a disallowed tick pays nothing");
            assert!(!tick.harvested);
        }
        assert_eq!(
            extractor.pumping_ticks, 0,
            "a redstone-blocked extractor banks no pumping ticks"
        );
        assert_eq!(
            extractor.energy, 4_000,
            "a redstone-blocked extractor spends no FE"
        );
        assert_eq!(bench.level, Some(3), "a blocked extractor takes no level");
        assert_eq!(bench.honey_mb, 0);
        // The same module with no signal allows the pump: 100 ticks cost 4,000 FE.
        for _ in 0..100 {
            extractor.tick(&mut bench, false);
        }
        assert_eq!(bench.level, Some(2), "the pump resumes with no signal");
        assert_eq!(bench.honey_mb, 400);
        assert_eq!(extractor.energy, 0);
        // No module fitted: a neighbour signal does not block
        // (`doAllowNormalOperation` always allows an empty module stack).
        let mut bench = HiveBench::new(Some(3));
        let mut extractor = Extractor::from_saved(4_000, 0);
        for _ in 0..100 {
            extractor.tick(&mut bench, true);
        }
        assert_eq!(bench.level, Some(2));
        assert_eq!(bench.honey_mb, 400);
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
            let tick = collector.tick(&mut bench, false);
            assert!(tick.active);
            assert!(!tick.harvested);
        }
        assert_eq!(collector.pumping_ticks, 299);
        assert_eq!(bench.manure_mb, 0, "nothing before the 300th paid tick");
        let tick = collector.tick(&mut bench, false);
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
            let tick = collector.tick(&mut bench, false);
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
        let tick = collector.tick(&mut bench, false);
        assert!(!tick.active);
        assert_eq!(
            collector.pumping_ticks, 40,
            "an unpaid tick does not advance"
        );
        assert_eq!(bench.manure_mb, 0);
    }

    #[test]
    fn the_waste_collector_redstone_module_gates_its_pump() {
        // The electric twin wraps its whole harvesting tick in a
        // `RedstoneControlComponent` (`doAllowNormalOperation`): a low-signal module
        // with a neighbour signal banks no pumping ticks, spends no FE and harvests
        // nothing; with no signal the pump resumes.
        let mut bench = WasteBench::new(1, 32_000);
        let mut collector =
            WasteCollector::from_saved(12_000, 0).with_redstone(RedstoneControl::Low);
        for _ in 0..320 {
            let tick = collector.tick(&mut bench, true);
            assert!(!tick.active, "a disallowed tick pays nothing");
            assert!(!tick.harvested);
        }
        assert_eq!(
            collector.pumping_ticks, 0,
            "a blocked collector banks no pumping ticks"
        );
        assert_eq!(collector.energy, 12_000, "a blocked collector spends no FE");
        assert_eq!(bench.manure_mb, 0, "a blocked collector harvests nothing");
        // The block leaves: 300 paid ticks harvest 2,000 mB for exactly 12,000 FE.
        for _ in 0..300 {
            collector.tick(&mut bench, false);
        }
        assert_eq!(bench.manure_mb, 2_000, "multiplier 4 * 500 mB, one animal");
        assert_eq!(
            collector.energy, 0,
            "300 ticks at 4 EU (40 FE) is exactly 12,000 FE"
        );
        assert_eq!(collector.pumping_ticks, 0);
        // A high-signal module is the mirror: blocked with no signal, allowed with one.
        let mut bench = WasteBench::new(1, 32_000);
        let mut high = WasteCollector::from_saved(12_000, 0).with_redstone(RedstoneControl::High);
        for _ in 0..320 {
            high.tick(&mut bench, false);
        }
        assert_eq!(high.pumping_ticks, 0, "a high module blocks with no signal");
        assert_eq!(high.energy, 12_000);
        high.tick(&mut bench, true);
        assert_eq!(high.pumping_ticks, 1, "a high module allows with a signal");
        // No module fitted: the same signal does not block (an empty module stack
        // always allows).
        let mut bench = WasteBench::new(1, 32_000);
        let mut twin = WasteCollector::from_saved(12_000, 0);
        for _ in 0..300 {
            twin.tick(&mut bench, true);
        }
        assert_eq!(
            bench.manure_mb, 2_000,
            "the no-module twin harvests beside the same block"
        );
        assert_eq!(twin.energy, 0);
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
        let tick = collector.tick(&mut bench, false);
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
        // The runtime candidate amount: the same formula over a resolved chance,
        // refused where no amount can be named.
        assert_eq!(compost_candidate_amount(0.30), Some(13));
        assert_eq!(compost_candidate_amount(1.00), Some(4));
        assert_eq!(compost_candidate_amount(0.0), None);
        assert_eq!(compost_candidate_amount(-0.5), None);
        assert_eq!(compost_candidate_amount(f32::NAN), None);
        assert_eq!(compost_candidate_amount(f32::INFINITY), None);
        // Cake at 100% takes 4 (the old table's row), wheat seeds at 30% take 13.
        let cake = CompostCandidate {
            id: compost_candidate_id("minecraft:cake"),
            item: "minecraft:cake".to_owned(),
            amount: compost_candidate_amount(1.00).expect("cake chance"),
        };
        assert_eq!(cake.amount, 4);
        assert_eq!(cake.id, "generated:compost|minecraft:cake");
        assert_eq!(
            compost_candidate_amount(0.30),
            Some(13),
            "wheat seeds at 30% take 13"
        );
        // No generated id resolves as a jar row any more.
        assert_eq!(
            composter_recipe_id(
                "extended_industrialization:composter/generated/minecraft/cake_to_bonemeal"
            ),
            None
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
            .with_fluid(0, STEAM, 200)
            .with_compost(CompostCandidate {
                id: compost_candidate_id("minecraft:cake"),
                item: "minecraft:cake".to_owned(),
                amount: 4,
            });
        let mut machine = Composter::new(ComposterTier::Bronze);
        for _ in 0..300 {
            machine.tick(&mut bench);
        }
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:cake")), 0);
        assert_eq!(
            bench.output_count(ItemSpec::plain(BONE_MEAL)),
            2,
            "two bone meal in the output slots"
        );
        assert_eq!(bench.fluid(0, STEAM), 0, "200 mB of steam paid");
        assert_eq!(machine.active_generated, None, "the run finished");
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

    /// The water + nether wart -> awkward candidate the glue resolves from the
    /// brewing recipes in force.
    fn awkward_candidate() -> BreweryCandidate {
        BreweryCandidate {
            id: brewing_candidate_id("minecraft:potion_water_nether_wart"),
            input: OwnedSpec::with_potion("minecraft:potion", "minecraft:water"),
            reagent: "minecraft:nether_wart".to_owned(),
            output: OwnedSpec::with_potion("minecraft:potion", "minecraft:awkward"),
        }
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
            .with_brewery(awkward_candidate())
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
    fn the_brewery_candidate_comes_from_the_brewing_recipes_in_force() {
        assert_eq!((BREWERY_EU, BREWERY_DURATION), (4, 100));
        assert_eq!(BREWERY_INPUT_COUNT, 4);
        assert_eq!(BREWERY_OUTPUT_COUNT, 4);
        assert_eq!(BREWERY_ESSENCE_MB, 1);
        let candidate = awkward_candidate();
        assert_eq!(
            candidate.id,
            "generated:brewing|minecraft:potion_water_nether_wart"
        );
        assert_eq!(
            candidate.input,
            OwnedSpec::with_potion("minecraft:potion", "minecraft:water")
        );
        assert_eq!(
            candidate.output,
            OwnedSpec::with_potion("minecraft:potion", "minecraft:awkward")
        );
        assert_eq!(candidate.total_eu(), 400);
    }
    #[test]
    fn the_electric_brewery_brews_four_awkward_potions_for_400_eu() {
        let mut bench = water_and_wart(10);
        let mut machine = Brewery::new(BreweryTier::Electric);
        assert_eq!(machine.insert_fe(4_000), 4_000);
        for _ in 0..200 {
            machine.tick(&mut bench);
        }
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
            bench.output_count_named("minecraft:potion", Some("minecraft:awkward")),
            4,
            "exactly four potions come out"
        );
        assert_eq!(machine.energy, 0, "exactly 400 EU spent");
        assert_eq!(machine.active_generated, None, "the run finished");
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
            .with_fluid(1, BLAZING_ESSENCE, 10)
            .with_brewery(awkward_candidate());
        let mut machine = Brewery::new(BreweryTier::Steel);
        for _ in 0..300 {
            machine.tick(&mut bench);
        }
        assert_eq!(bench.fluid(0, STEAM), 0, "400 mB of steam paid");
        assert_eq!(bench.fluid(1, BLAZING_ESSENCE), 9);
        assert_eq!(
            bench.output_count_named("minecraft:potion", Some("minecraft:awkward")),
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
            .with_fluid(1, BLAZING_ESSENCE, 10)
            .with_brewery(awkward_candidate());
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
            .with_fluid(0, BLAZING_ESSENCE, 10)
            .with_brewery(awkward_candidate());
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
        empty_tiles: Vec<FarmerTileCell>,
        plantables: Vec<String>,
        taken: Vec<String>,
        planted: Vec<([i32; 3], String)>,
        refuse: Vec<String>,
        water: i32,
        farmland: Vec<[i32; 3]>,
        moisture: Vec<([i32; 3], i32)>,
        fluids: Vec<(String, i32)>,
        fertilize_succeeds: bool,
        rolls: std::collections::VecDeque<u32>,
        /// The disc tiles as the world holds them: (position, block id, air above).
        tiles: Vec<([i32; 3], String, bool)>,
        /// The blocks the bench's `minecraft:dirt` tag holds.
        dirt_tag: Vec<String>,
        /// The blocks the bench's `minecraft:turns_into_farmland` tag holds.
        farmland_tag: Vec<String>,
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

        fn with_cane_pair(mut self) -> Self {
            self.harvests.push(FarmerHarvest {
                blocks: vec![[3, 100, -3], [3, 101, -3]],
                drops: vec![
                    ("minecraft:sugar_cane".to_owned(), 1),
                    ("minecraft:sugar_cane".to_owned(), 1),
                ],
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
            // One entry per input slot, its count unbounded (upstream keeps the
            // slot's entry in the list while the stack is not empty): the entry is
            // not removed, the take is recorded.
            if self.plantables.iter().any(|held| held == item) {
                self.taken.push(item.to_owned());
                true
            } else {
                false
            }
        }

        fn empty_tiles(&self) -> Vec<FarmerTileCell> {
            self.empty_tiles
                .iter()
                .copied()
                .filter(|tile| !self.planted.iter().any(|(pos, _)| *pos == tile.pos))
                .collect()
        }

        fn try_plant(&mut self, pos: [i32; 3], item: &str) -> bool {
            if self.refuse.iter().any(|held| held == item) {
                return false;
            }
            self.planted.push((pos, item.to_owned()));
            true
        }

        fn water_mb(&self) -> i32 {
            self.water
        }

        fn take_water(&mut self, amount: i32) -> i32 {
            let taken = amount.max(0).min(self.water);
            self.water -= taken;
            taken
        }

        fn dry_farmland(&mut self) -> Option<[i32; 3]> {
            self.farmland.first().copied()
        }

        fn set_farmland_moisture(&mut self, pos: [i32; 3], moisture: i32) {
            if let Some(position) = self.farmland.iter().position(|at| *at == pos) {
                self.farmland.remove(position);
            }
            self.moisture.push((pos, moisture));
        }

        fn tillable_tile(&mut self) -> Option<FarmerTillCell> {
            for (pos, block_id, above_is_air) in &self.tiles {
                let is_dirt = self.dirt_tag.iter().any(|held| held == block_id);
                let turns_into_farmland = self.farmland_tag.iter().any(|held| held == block_id);
                if let Some(result) =
                    farmer_till_result(block_id, *above_is_air, is_dirt, turns_into_farmland)
                {
                    return Some(FarmerTillCell { pos: *pos, result });
                }
            }
            None
        }

        fn set_tile_block(&mut self, pos: [i32; 3], block_id: &str) -> bool {
            let Some(tile) = self.tiles.iter_mut().find(|(at, _, _)| *at == pos) else {
                return false;
            };
            tile.1 = block_id.to_owned();
            if block_id == "minecraft:farmland" {
                self.farmland.push(pos);
            }
            true
        }

        fn fluid_inputs(&self) -> Vec<(String, i32)> {
            self.fluids.clone()
        }

        fn take_fluid(&mut self, fluid: &str, amount: i32) -> i32 {
            let Some(entry) = self.fluids.iter_mut().find(|(id, _)| id == fluid) else {
                return 0;
            };
            let taken = amount.max(0).min(entry.1);
            entry.1 -= taken;
            taken
        }

        fn fertilize_crop(&mut self) -> bool {
            self.fertilize_succeeds
        }

        fn bonus_roll(&mut self, bound: i32) -> u32 {
            assert!(bound > 0, "a bonus roll needs a positive bound");
            self.rolls
                .pop_front()
                .unwrap_or(0)
                .min(u32::try_from(bound - 1).unwrap_or(0))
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
        assert_eq!(
            FarmerTier::Electric.tank_capacities(),
            &[16_000, 16_000][..]
        );
        assert_eq!(FarmerTier::Steam.fertilizer_tank(), None);
        assert_eq!(FarmerTier::Electric.fertilizer_tank(), Some(1));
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
        // The glue's dirt answer stands in for its runtime farmer_dirt tag read:
        // dirt and grass_block answer yes, everything else no.
        let is_dirt = |id: &str| id == "minecraft:dirt" || id == "minecraft:grass_block";
        assert!(farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "south",
            controller,
            &at(&world),
            &is_dirt
        ));
        // The same blocks read facing north do not match: the disc lies the other way.
        assert!(!farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "north",
            controller,
            &at(&world),
            &is_dirt
        ));
        // One wrong casing block breaks the shape.
        let mut wrong = world.clone();
        wrong.insert([1, 104, 0], "minecraft:stone".to_owned());
        assert!(!farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "south",
            controller,
            &at(&wrong),
            &is_dirt
        ));
        // A missing pipe block breaks it (the mis-shaped control).
        let mut missing = world;
        missing.remove(&[0, 102, -1]);
        assert!(!farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "south",
            controller,
            &at(&missing),
            &is_dirt
        ));
        // A farmer-dirt substitute (grass block, in the jar's farmer_dirt tag) still matches
        // when the predicate answers yes for it, and breaks the shape when it answers no:
        // dirt membership is the glue's runtime tag answer, never a hardcoded list here.
        let mut grass = build(FarmerTier::Steam, "south");
        grass.insert([-4, 103, 0], "minecraft:grass_block".to_owned());
        assert!(farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "south",
            controller,
            &at(&grass),
            &is_dirt
        ));
        assert!(!farmer_shape_matches(
            FarmerTier::Steam,
            0,
            "south",
            controller,
            &at(&grass),
            &|id: &str| id == "minecraft:dirt"
        ));
    }

    #[test]
    fn a_larger_farmer_shape_is_matched_by_its_tower_and_works_tiles_beyond_the_smallest_disc() {
        use std::collections::HashMap;
        fn at<'w>(
            world: &'w HashMap<[i32; 3], String>,
        ) -> impl Fn([i32; 3]) -> Option<String> + 'w {
            move |pos: [i32; 3]| world.get(&pos).cloned()
        }
        let controller = [0, 104, 0];
        let build = |tier: FarmerTier, size: usize| {
            let mut world: HashMap<[i32; 3], String> = HashMap::new();
            for member in farmer_shape(tier, size) {
                let id = match member.role {
                    FarmerRole::Base => tier.base_block(),
                    FarmerRole::Pipe => tier.pipe_block(),
                    FarmerRole::Dirt => "minecraft:dirt",
                };
                world.insert(
                    farmer_to_world(controller, "south", member.offset),
                    id.to_owned(),
                );
            }
            world
        };
        let is_dirt = |id: &str| id == "minecraft:dirt";
        // The size-1 tower's fifth layer breaks shape 0 (its y=-3 layer is pipe, shape 0's
        // bottom is base), so the built tower decides the index: 1 for the larger, 0 for the
        // smallest. Upstream picks it in its GUI, which this port has not.
        let large = build(FarmerTier::Electric, 1);
        let large_shape = farmer_matched_shape(
            FarmerTier::Electric,
            "south",
            controller,
            &at(&large),
            &is_dirt,
        );
        assert_eq!(large_shape, Some(1));
        let small = build(FarmerTier::Electric, 0);
        let small_shape = farmer_matched_shape(
            FarmerTier::Electric,
            "south",
            controller,
            &at(&small),
            &is_dirt,
        );
        assert_eq!(small_shape, Some(0));
        // Template (5, -1, 3): x^2 + z^2 = 29, outside the size-0 disc (4.5^2 truncated 20)
        // and inside size 1's (6.5^2 truncated 42): a tile only the larger shape works.
        let far = farmer_to_world(controller, "south", [5, -1, 3]);
        assert!(farmer_tiles(FarmerTier::Electric, 1, "south", controller).contains(&far));
        assert!(!farmer_tiles(FarmerTier::Electric, 0, "south", controller).contains(&far));
        // A size-1 tower missing one far disc block matches nothing (no smaller shape fits
        // its taller tower).
        let mut broken = build(FarmerTier::Electric, 1);
        broken.remove(&far);
        let broken_shape = farmer_matched_shape(
            FarmerTier::Electric,
            "south",
            controller,
            &at(&broken),
            &is_dirt,
        );
        assert_eq!(broken_shape, None);
        // Steam registers two shapes; the same tower rule applies to it.
        let steam_large = build(FarmerTier::Steam, 1);
        let steam_shape = farmer_matched_shape(
            FarmerTier::Steam,
            "south",
            controller,
            &at(&steam_large),
            &is_dirt,
        );
        assert_eq!(steam_shape, Some(1));
    }

    #[test]
    fn the_harvestable_kinds_are_the_jars_data_map_and_the_bush_crops() {
        // FarmerSimpleTallCropSize (the jar's data map): cactus and sugar cane, max height 3.
        // BushBlockHarvestable: a BushBlock crop at its maximum age.
        assert_eq!(
            farmer_harvestable("minecraft:cactus", None, false, false),
            Some(FarmerHarvestKind::Tall { max_height: 3 })
        );
        assert_eq!(
            farmer_harvestable("minecraft:sugar_cane", Some(0), false, false),
            Some(FarmerHarvestKind::Tall { max_height: 3 })
        );
        assert_eq!(
            farmer_harvestable("minecraft:wheat", Some(7), false, false),
            Some(FarmerHarvestKind::Bush)
        );
        assert_eq!(
            farmer_harvestable("minecraft:wheat", Some(6), false, false),
            None
        );
        assert_eq!(
            farmer_harvestable("minecraft:nether_wart", Some(3), false, false),
            Some(FarmerHarvestKind::Bush)
        );
        assert_eq!(
            farmer_harvestable("minecraft:stone", None, false, false),
            None
        );
    }

    #[test]
    fn the_tree_family_is_a_sapling_or_a_log() {
        // TreeHarvestable's origin is a tile the farmer planted: the tags decide, so both a
        // sapling and a trunk log are the family's origin.
        assert_eq!(
            farmer_harvestable("minecraft:oak_sapling", None, true, false),
            Some(FarmerHarvestKind::Tree)
        );
        assert_eq!(
            farmer_harvestable("minecraft:oak_log", None, false, true),
            Some(FarmerHarvestKind::Tree)
        );
        assert_eq!(
            farmer_harvestable("minecraft:oak_leaves", None, false, false),
            None
        );
    }

    #[test]
    fn the_growing_plant_family_is_the_upward_growing_plants() {
        // GrowingPlantBlock with growthDirection UP at 26.3 (the prepared root's
        // block-behaviours.json): kelp and its plant body, twisting vines and theirs.
        // Weeping vines and cave vines grow down and are not this handler's.
        for id in [
            "minecraft:kelp",
            "minecraft:kelp_plant",
            "minecraft:twisting_vines",
            "minecraft:twisting_vines_plant",
        ] {
            assert_eq!(
                farmer_harvestable(id, None, false, false),
                Some(FarmerHarvestKind::GrowingPlant),
                "{id}"
            );
        }
        for id in [
            "minecraft:weeping_vines",
            "minecraft:weeping_vines_plant",
            "minecraft:cave_vines",
            "minecraft:cave_vines_plant",
        ] {
            assert_eq!(farmer_harvestable(id, None, false, false), None, "{id}");
        }
    }

    #[test]
    fn a_growing_plant_column_is_harvested_top_down_only_when_two_or_more() {
        let column = |ids: &[&str]| {
            let ids: Vec<String> = ids.iter().map(|id| (*id).to_owned()).collect();
            farmer_growing_column([3, 100, -3], &move |pos: [i32; 3]| {
                let dy = usize::try_from(pos[1] - 100).unwrap_or(usize::MAX);
                ids.get(dy).cloned()
            })
        };
        // Whole column, top-down (upstream reverses a growing plant's blocks).
        assert_eq!(
            column(&["minecraft:kelp", "minecraft:kelp_plant"]),
            vec![[3, 101, -3], [3, 100, -3]]
        );
        // A column of one harvests nothing.
        assert_eq!(column(&["minecraft:kelp"]), Vec::<[i32; 3]>::new());
        // The family is mixed (kelp head then plant body) and the scan stops at the first
        // non-member.
        assert_eq!(
            column(&[
                "minecraft:kelp",
                "minecraft:kelp_plant",
                "minecraft:water",
                "minecraft:kelp",
            ]),
            vec![[3, 101, -3], [3, 100, -3]]
        );
        // The scan is capped at 27 blocks (y 0..=26).
        let long = vec!["minecraft:kelp_plant"; 30];
        assert_eq!(column(&long).len(), 27);
    }

    /// A block map for the tree tests: the blocks given as (position, id) pairs, air elsewhere.
    fn tree_world<'a>(
        blocks: &'a [([i32; 3], &'a str)],
    ) -> impl Fn([i32; 3]) -> Option<String> + 'a {
        move |pos| {
            Some(
                blocks
                    .iter()
                    .find(|(at, _)| *at == pos)
                    .map_or("minecraft:air", |(_, id)| *id)
                    .to_owned(),
            )
        }
    }

    fn tree_blocks(blocks: &[([i32; 3], &str)]) -> Option<Vec<[i32; 3]>> {
        let world = tree_world(blocks);
        farmer_tree_blocks(
            [3, 100, -3],
            &world,
            &|id: &str| id.ends_with("_log"),
            &|id: &str| id.ends_with("_leaves"),
            &|id: &str| id.ends_with("_sapling"),
        )
    }

    #[test]
    fn a_tree_is_a_two_log_trunk_and_its_reachable_canopy_taken_top_down() {
        // The pin has no tree-growth event (notes.md, deviation 29): the tile's sapling is
        // taken with a 2+ log trunk above it and every leaf reachable from that trunk, in
        // upstream's reverse-y order (then x, then z).
        let tree = [
            ([3, 100, -3], "minecraft:oak_sapling"),
            ([3, 101, -3], "minecraft:oak_log"),
            ([3, 102, -3], "minecraft:oak_log"),
            ([3, 103, -3], "minecraft:oak_log"),
            ([3, 104, -3], "minecraft:oak_leaves"),
            ([4, 103, -3], "minecraft:oak_leaves"),
            ([2, 102, -3], "minecraft:oak_leaves"),
        ];
        assert_eq!(
            tree_blocks(&tree),
            Some(vec![
                [3, 104, -3],
                [3, 103, -3],
                [4, 103, -3],
                [2, 102, -3],
                [3, 102, -3],
                [3, 101, -3],
                [3, 100, -3],
            ])
        );
        // A grown tree has replaced its origin sapling with the trunk.
        let grown = [
            ([3, 100, -3], "minecraft:oak_log"),
            ([3, 101, -3], "minecraft:oak_log"),
        ];
        assert_eq!(tree_blocks(&grown), Some(vec![[3, 101, -3], [3, 100, -3]]));
        // A lone log over a sapling is no tree (the control).
        let one = [
            ([3, 100, -3], "minecraft:oak_sapling"),
            ([3, 101, -3], "minecraft:oak_log"),
        ];
        assert_eq!(tree_blocks(&one), None);
        // Nothing tree-like at all.
        assert_eq!(tree_blocks(&[([3, 100, -3], "minecraft:air")]), None);
    }

    #[test]
    fn the_tree_canopy_gather_is_capped() {
        let trunk = [[0, 100, 0], [0, 101, 0]];
        let field = |pos: [i32; 3]| -> Option<String> {
            if trunk.contains(&pos) {
                Some("minecraft:oak_log".to_owned())
            } else if (99..=110).contains(&pos[1]) && pos[0].abs() <= 6 && pos[2].abs() <= 6 {
                Some("minecraft:oak_leaves".to_owned())
            } else {
                Some("minecraft:air".to_owned())
            }
        };
        let blocks = farmer_tree_blocks(
            [0, 100, 0],
            &field,
            &|id: &str| id.ends_with("_log"),
            &|id: &str| id.ends_with("_leaves"),
            &|id: &str| id.ends_with("_sapling"),
        )
        .expect("a trunk of two is a tree");
        assert_eq!(blocks.len(), FARMER_TREE_MAX_BLOCKS);
        assert_eq!(
            blocks.iter().filter(|pos| trunk.contains(*pos)).count(),
            2,
            "the trunk is always taken"
        );
    }

    #[test]
    fn the_steam_farmer_spends_1280_mb_of_steam_to_harvest_one_cactus_column() {
        // 32 mB of steam a tick (32 EU) for 40 ticks deposits the column's two cactus on
        // tick 40 and spends the tank to zero; before that tick nothing is harvested.
        let mut bench = FarmerBench::new().with_cactus_column();
        bench.steam = 1280;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        for _ in 0..39 {
            farmer.tick(&mut bench, false);
        }
        assert_eq!(bench.steam, 32, "39 ticks at 32 mB of steam");
        assert!(bench.outputs.is_empty(), "nothing harvested before tick 40");
        assert_eq!(farmer.process_ticks, 39);
        let tick = farmer.tick(&mut bench, false);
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
        farmer.tick(&mut bench, false);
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
            farmer.tick(&mut bench, false);
        }
        assert!(bench.outputs.is_empty());
        assert_eq!(farmer.energy, 640);
        let tick = farmer.tick(&mut bench, false);
        assert!(tick.harvested);
        assert_eq!(tick.energy_used_eu, 64);
        assert_eq!(farmer.energy, 0, "exactly 320 EU spent");
        assert_eq!(bench.outputs.len(), 2, "both columns in one interval tick");
        assert_eq!(bench.removed.len(), 3);
    }

    #[test]
    fn the_farmer_redstone_module_gates_its_tick() {
        // `FarmerBlockEntity.tick` runs only when `isEnabled() && isShapeValid()`, and
        // `ElectricFarmerBlockEntity.isEnabled()` is
        // `redstoneControl.doAllowNormalOperation(this)`: a low-signal module with a
        // neighbour signal pays nothing, banks no process ticks and harvests nothing.
        let mut bench = FarmerBench::new().with_cactus_column();
        let farmer = Farmer::from_saved(FarmerTier::Electric, 3200, 0);
        let mut farmer = farmer.with_redstone(RedstoneControl::Low);
        for _ in 0..40 {
            let tick = farmer.tick(&mut bench, true);
            assert!(!tick.active, "a disallowed tick pays nothing");
            assert!(!tick.harvested);
        }
        assert_eq!(
            farmer.energy, 3200,
            "a redstone-blocked farmer spends no FE"
        );
        assert_eq!(
            farmer.process_ticks, 0,
            "a blocked farmer banks no process ticks"
        );
        assert!(bench.outputs.is_empty());
        assert!(bench.removed.is_empty());
        // The same module with no signal allows the tick: 5 paid ticks cost exactly 320 EU
        // and run the harvesting interval.
        for _ in 0..5 {
            farmer.tick(&mut bench, false);
        }
        assert_eq!(farmer.energy, 0, "the resumed harvest cost exactly 320 EU");
        assert_eq!(farmer.process_ticks, 5);
        assert_eq!(bench.outputs, vec![("minecraft:cactus".to_owned(), 2)]);
        // No module fitted: a neighbour signal does not block
        // (`doAllowNormalOperation` always allows an empty module stack).
        let mut bench = FarmerBench::new().with_cactus_column();
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 3200, 0);
        for _ in 0..5 {
            farmer.tick(&mut bench, true);
        }
        assert_eq!(bench.outputs, vec![("minecraft:cactus".to_owned(), 2)]);
        assert_eq!(farmer.energy, 0);
        // The steam tier has no module upstream (`FarmerBlockEntity.isEnabled()` is true):
        // a stray saved word does not block it.
        let mut bench = FarmerBench::new();
        bench.steam = 32;
        let farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        let mut farmer = farmer.with_redstone(RedstoneControl::Low);
        let tick = farmer.tick(&mut bench, true);
        assert!(tick.active, "no module upstream on steam");
    }

    #[test]
    fn an_unformed_or_unpowered_farmer_spends_nothing_and_advances_nothing() {
        let mut bench = FarmerBench::new().with_cactus_column();
        bench.formed = false;
        bench.steam = 1280;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 7);
        for _ in 0..40 {
            farmer.tick(&mut bench, false);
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
            farmer.tick(&mut bench, false);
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
            farmer.tick(&mut bench, false);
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
            farmer.tick(&mut bench, false);
        }
        assert_eq!(
            bench.outputs,
            vec![("minecraft:cactus".to_owned(), 1)],
            "the stick was discarded, the cactus kept"
        );
        assert_eq!(bench.removed, vec![[3, 100, -3]]);
    }

    #[test]
    fn the_hydrating_task_waters_a_dry_farmland_tile_for_50_mb() {
        // HydratingFarmerTask: a farmland tile below moisture 7 is set to 7, paying 50 mB of
        // water out of the water input (FarmerComponent.consumeWater) on the every-tick
        // interval (HYDRATING (1, 1) on both tiers), one operation a run.
        let mut bench = FarmerBench::new();
        bench.water = 500;
        bench.farmland = vec![[-4, 103, 0], [-4, 103, 1]];
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 3200, 0);
        let tick = farmer.tick(&mut bench, false);
        assert!(tick.hydrated, "the first paid tick hydrated a tile");
        assert_eq!(
            tick.energy_used_eu, 64,
            "the paid tick still costs its 64 EU"
        );
        assert_eq!(farmer.energy, 3200 - 640, "3200 FE - 64 EU at 10 FE an EU");
        assert_eq!(bench.water, 450, "one hydrate costs 50 mB of water");
        assert_eq!(
            bench.moisture,
            vec![([-4, 103, 0], 7)],
            "one operation a run: only the first dry tile"
        );
        // The next paid tick waters the second tile.
        let tick = farmer.tick(&mut bench, false);
        assert!(tick.hydrated);
        assert_eq!(bench.water, 400);
        assert_eq!(bench.moisture.len(), 2);
        // Under 50 mB of water nothing is hydrated (the availability check is at least
        // 50 mB), and the tick is still paid.
        bench.water = 49;
        bench.farmland.push([-4, 103, 2]);
        let tick = farmer.tick(&mut bench, false);
        assert!(!tick.hydrated, "49 mB cannot pay a hydrate");
        assert!(tick.active, "the tick is paid regardless");
        assert_eq!(bench.water, 49, "nothing was consumed");
        assert_eq!(bench.moisture.len(), 2);
        // The steam tier hydrates on the same every-tick interval, out of its water input,
        // while its 32 mB of steam pays the tick.
        let mut bench = FarmerBench::new();
        bench.water = 100;
        bench.farmland.push([0, 103, 0]);
        bench.steam = 32;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        let tick = farmer.tick(&mut bench, false);
        assert!(tick.hydrated);
        assert_eq!(bench.water, 50);
        assert_eq!(bench.steam, 0, "32 mB of steam paid");
    }

    #[test]
    fn the_tilling_task_turns_a_dirt_tile_into_farmland_and_the_hydrating_task_waters_it() {
        // TillingFarmerTask runs first in the task order (FarmerTaskType.TILLING before
        // HYDRATING): with its toggle on and 50 mB of water present (a simulate check --
        // tilling spends no water) it changes the first dirt-tag tile a diamond hoe would
        // change, one operation a run; the hydrating task then waters the new farmland.
        let mut bench = FarmerBench::new();
        bench.water = 500;
        bench.dirt_tag = vec!["minecraft:dirt".to_owned()];
        bench.farmland_tag = vec!["minecraft:dirt".to_owned()];
        bench.tiles = vec![
            ([-4, 103, 0], "minecraft:sand".to_owned(), true),
            ([-4, 103, 1], "minecraft:dirt".to_owned(), true),
        ];
        // Off by default: nothing is tilled even with dirt under an empty cell and water.
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 32_000, 0);
        let tick = farmer.tick(&mut bench, false);
        assert!(!tick.tilled, "tilling is off until its toggle is on");
        assert_eq!(bench.tiles[1].1, "minecraft:dirt");
        // Toggle on: the dirt tile becomes farmland and hydrating waters it in the same
        // tick for 50 mB, while the sand tile (not in the dirt tag) is skipped.
        farmer.tilling = true;
        let tick = farmer.tick(&mut bench, false);
        assert!(tick.tilled, "the toggle-on tick tilled the dirt tile");
        assert!(
            tick.hydrated,
            "the new farmland was watered in the same tick"
        );
        assert_eq!(bench.tiles[0].1, "minecraft:sand", "sand is not dirt");
        assert_eq!(bench.tiles[1].1, "minecraft:farmland");
        assert_eq!(
            bench.water, 450,
            "the till spent nothing; the hydrate 50 mB"
        );
        assert_eq!(bench.moisture, vec![([-4, 103, 1], 7)]);
        // One operation a run: a second dirt tile waits for the next paid tick.
        bench
            .tiles
            .push(([-4, 103, 2], "minecraft:dirt".to_owned(), true));
        let tick = farmer.tick(&mut bench, false);
        assert!(tick.tilled);
        assert_eq!(bench.tiles[2].1, "minecraft:farmland");
        assert_eq!(
            bench.water, 400,
            "the second tile was tilled and then watered"
        );
        // The water gate: 49 mB is not enough for the task to run (hasWater is a 50 mB
        // simulate check) and nothing is tilled, while the tick is still paid.
        let mut bench = FarmerBench::new();
        bench.water = 49;
        bench.dirt_tag = vec!["minecraft:dirt".to_owned()];
        bench.farmland_tag = vec!["minecraft:dirt".to_owned()];
        bench.tiles = vec![([0, 103, 0], "minecraft:dirt".to_owned(), true)];
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 640, 0).with_tilling(true);
        let tick = farmer.tick(&mut bench, false);
        assert!(!tick.tilled, "49 mB cannot pay the till's water check");
        assert!(tick.active, "the tick is paid regardless");
        assert_eq!(bench.tiles[0].1, "minecraft:dirt");
        // Coarse dirt is the hoe's second rule: dirt this run (no water spent, nothing
        // for the hydrate to water), farmland on the next.
        let mut bench = FarmerBench::new();
        bench.water = 50;
        bench.dirt_tag = vec!["minecraft:coarse_dirt".to_owned()];
        bench.tiles = vec![([1, 103, 0], "minecraft:coarse_dirt".to_owned(), true)];
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0).with_tilling(true);
        bench.steam = 64;
        let tick = farmer.tick(&mut bench, false);
        assert!(tick.tilled);
        assert_eq!(bench.tiles[0].1, "minecraft:dirt");
        assert_eq!(bench.water, 50, "tilling spends no water");
    }

    #[test]
    fn farmer_till_follows_the_26_3_hoe_rules() {
        // data/minecraft/block_transformer/hoe.json: turns_into_farmland with air above ->
        // farmland; coarse dirt with air above -> dirt; rooted dirt -> dirt. Upstream gates
        // on BlockTags.DIRT before asking the hoe.
        assert_eq!(
            farmer_till_result("minecraft:dirt", true, true, true),
            Some(FarmerTill::Farmland)
        );
        assert_eq!(
            farmer_till_result("minecraft:dirt", false, true, true),
            None,
            "a solid block above blocks the hoe"
        );
        assert_eq!(
            farmer_till_result("minecraft:dirt", true, false, true),
            None,
            "the task gates on the dirt tag"
        );
        assert_eq!(
            farmer_till_result("minecraft:coarse_dirt", true, true, false),
            Some(FarmerTill::Dirt)
        );
        assert_eq!(
            farmer_till_result("minecraft:rooted_dirt", false, true, false),
            Some(FarmerTill::Dirt),
            "rooted dirt needs no air above"
        );
        assert_eq!(FarmerTill::Farmland.block_id(), "minecraft:farmland");
        assert_eq!(FarmerTill::Dirt.block_id(), "minecraft:dirt");
    }

    /// A disc entry for the cache tests: one farmer at [0, 100, 0] over one tile.
    fn test_disc() -> FarmerDisc {
        FarmerDisc {
            dimension: "minecraft:overworld",
            pos: [0, 100, 0],
            tiles: vec![[1, 99, 1]],
            tilling: true,
            water_mb: 50,
            pending_mb: 0,
            seen_ms: 0,
        }
    }

    #[test]
    fn a_disc_cancels_trample_only_with_tilling_on() {
        // FarmerComponent's listener: `if (tilling && blockMap.containsDirtAt(pos)) cancel`.
        let mut cache = DiscCache::new();
        let disc = test_disc();
        cache.upsert(disc.clone());
        assert!(cache.cancels_trample([1, 99, 1]));
        assert!(
            !cache.cancels_trample([2, 99, 1]),
            "a position outside the disc is not protected"
        );
        cache.upsert(FarmerDisc {
            tilling: false,
            ..disc
        });
        assert!(
            !cache.cancels_trample([1, 99, 1]),
            "the tilling toggle gates the trample cancel"
        );
    }

    #[test]
    fn a_moisture_loss_queues_water_only_when_the_disc_can_pay() {
        // FarmerComponent's second listener: `tilling && containsDirtAt(pos)
        // && consumeWater(SIMULATE)` -> `consumeWater(ACT)` + cancel. The event is the
        // loss only (FarmlandLoseMoistureEvent), and the pay is deferred to the tick.
        let mut cache = DiscCache::new();
        cache.upsert(test_disc());
        assert!(
            !cache.cancels_moisture_loss("minecraft:overworld", [1, 99, 1], 0, 7),
            "a moisture gain is not the lose event"
        );
        assert!(
            !cache.cancels_moisture_loss("minecraft:the_nether", [1, 99, 1], 7, 6),
            "another dimension's farmland is not this disc"
        );
        assert!(
            !cache.cancels_moisture_loss("minecraft:overworld", [2, 99, 1], 7, 6),
            "a position outside the disc is not watered"
        );
        assert!(cache.cancels_moisture_loss("minecraft:overworld", [1, 99, 1], 7, 6));
        assert_eq!(
            cache.pay_pending("minecraft:overworld", [0, 100, 0], 1_000),
            50,
            "the queued cost is paid once"
        );
        assert!(
            !cache.cancels_moisture_loss("minecraft:overworld", [1, 99, 1], 7, 6),
            "the water is committed once queued"
        );
        assert_eq!(
            cache.pay_pending("minecraft:overworld", [0, 100, 0], 1_000),
            0
        );
    }

    #[test]
    fn a_queued_debit_waits_for_water_and_survives_a_refresh() {
        let mut cache = DiscCache::new();
        let disc = test_disc();
        cache.upsert(FarmerDisc {
            water_mb: 100,
            ..disc.clone()
        });
        assert!(cache.cancels_moisture_loss("minecraft:overworld", [1, 99, 1], 7, 6));
        // The farmer refreshes its entry with its real tank: the queued 50 is kept.
        cache.upsert(FarmerDisc {
            water_mb: 0,
            seen_ms: 10,
            ..disc
        });
        assert_eq!(
            cache.pay_pending("minecraft:overworld", [0, 100, 0], 20),
            20,
            "only what the tank has is paid"
        );
        assert_eq!(
            cache.pay_pending("minecraft:overworld", [0, 100, 0], 100),
            30,
            "the rest waits for water"
        );
        assert_eq!(
            cache.pay_pending("minecraft:overworld", [0, 100, 0], 100),
            0
        );
    }

    #[test]
    fn a_stale_disc_is_dropped_after_its_ttl() {
        let mut cache = DiscCache::new();
        let disc = test_disc();
        cache.upsert(FarmerDisc {
            seen_ms: 1_000,
            ..disc.clone()
        });
        cache.prune(2_000, 2_000);
        assert!(
            cache.cancels_trample([1, 99, 1]),
            "a farmer refreshed within the ttl still protects its disc"
        );
        cache.prune(3_001, 2_000);
        assert!(
            !cache.cancels_trample([1, 99, 1]),
            "a farmer that stopped ticking stops protecting its disc"
        );
        cache.upsert(FarmerDisc {
            seen_ms: 4_000,
            ..disc
        });
        cache.remove("minecraft:overworld", [0, 100, 0]);
        assert!(
            !cache.cancels_trample([1, 99, 1]),
            "a farmer whose shape broke is forgotten"
        );
    }

    #[test]
    fn the_farmer_fertilizer_potencies_are_the_jars_data_map() {
        // data_maps/fluid/fertilizer_potency.json: npk 10 ticks / 30 mB, composted manure
        // and manure 25 ticks / 150 and 300 mB.
        let npk = fertilizer_potency("extended_industrialization:npk_fertilizer");
        assert_eq!(npk.map(|p| (p.tick_rate, p.mb_per_tick)), Some((10, 30)));
        let composted = fertilizer_potency("extended_industrialization:composted_manure");
        assert_eq!(
            composted.map(|p| (p.tick_rate, p.mb_per_tick)),
            Some((25, 150))
        );
        let manure = fertilizer_potency("extended_industrialization:manure");
        assert_eq!(
            manure.map(|p| (p.tick_rate, p.mb_per_tick)),
            Some((25, 300))
        );
        assert_eq!(fertilizer_potency("minecraft:water"), None);
        assert_eq!(
            fertilizer_potency("extended_industrialization:blazing_essence"),
            None
        );
    }

    #[test]
    fn the_fertilizing_task_charges_one_potency_and_grows_on_its_rate() {
        // FertilizingFarmerTask: a charge is one potency amount (npk 30 mB) taken out of
        // the fluid inputs; the crop grows on the potency's tick_rate (10) process ticks
        // and a success uses the charge up. Exactly 6,400 FE pays 10 ticks at 64 EU.
        let mut bench = FarmerBench::new();
        bench.fluids = vec![("extended_industrialization:npk_fertilizer".to_owned(), 500)];
        bench.fertilize_succeeds = true;
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 6400, 0);
        let mut grown_at = Vec::new();
        for tick in 1..=10 {
            if farmer.tick(&mut bench, false).fertilized {
                grown_at.push(tick);
            }
        }
        assert_eq!(
            grown_at,
            vec![10],
            "one operation on the potency's 10th process tick"
        );
        assert_eq!(bench.fluids[0].1, 470, "one charge of 30 mB");
        assert_eq!(farmer.fertilizer_ticks, 0, "the charge was used up");
        assert_eq!(farmer.fertilizer_tick_rate, 10);
        assert_eq!(farmer.energy, 0, "6,400 FE is 10 paid ticks at 64 EU");
        // No fertilizer: the same bench grows nothing and takes nothing.
        let mut bench = FarmerBench::new();
        bench.fertilize_succeeds = true;
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 6400, 0);
        for _ in 0..10 {
            assert!(!farmer.tick(&mut bench, false).fertilized);
        }
        assert!(bench.fluids.is_empty());
        // Too little for one charge: nothing is taken and nothing grows.
        let mut bench = FarmerBench::new();
        bench.fluids = vec![("extended_industrialization:npk_fertilizer".to_owned(), 29)];
        bench.fertilize_succeeds = true;
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 6400, 0);
        for _ in 0..10 {
            assert!(!farmer.tick(&mut bench, false).fertilized);
        }
        assert_eq!(bench.fluids[0].1, 29);
        // The steam farmer has no fertilizing task upstream (its process rates omit it).
        let mut bench = FarmerBench::new();
        bench.fluids = vec![("extended_industrialization:npk_fertilizer".to_owned(), 500)];
        bench.fertilize_succeeds = true;
        bench.steam = 320;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        for _ in 0..10 {
            assert!(!farmer.tick(&mut bench, false).fertilized);
        }
        assert_eq!(bench.fluids[0].1, 500, "the steam tier takes no fertilizer");
    }

    #[test]
    fn the_farmer_module_surcharges_the_tick_and_raises_the_harvest_drops() {
        // EnchantmentModule data map at LV (no values entry -> the fallback): the looting
        // module is level 1 for 32 EU a tick and enchants the harvest tool with looting +
        // fortune. The silk touch module is in the jar's farmer tag but not registered in
        // this package.
        let module = farmer_module_for("extended_industrialization:looting_module")
            .expect("the looting module is carried");
        assert_eq!(module.level, 1);
        assert_eq!(module.eu_cost, 32);
        assert_eq!(
            module.enchantments,
            &["minecraft:looting", "minecraft:fortune"]
        );
        assert_eq!(module.looting_level(), 1);
        assert_eq!(
            farmer_module_for("extended_industrialization:silk_touch_module"),
            None,
            "not registered in this package"
        );
        // The electric tick pays 64 + 32 EU with the module fitted; the steam tier has no
        // module upstream, so a stray one changes nothing.
        let mut bench = FarmerBench::new();
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 960, 0).with_module(Some(module));
        assert_eq!(farmer.eu_per_tick(), 96);
        let tick = farmer.tick(&mut bench, false);
        assert_eq!(tick.energy_used_eu, 96);
        assert_eq!(farmer.energy, 0, "960 FE is exactly one 96-EU tick");
        let mut steam = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        steam.module = Some(module);
        assert_eq!(steam.eu_per_tick(), 32);
        // The bonus rule: one roll in 0..=level per drop stack (#374 buffs all drops).
        let mut drops = vec![
            ("minecraft:sugar_cane".to_owned(), 1),
            ("minecraft:sugar_cane".to_owned(), 1),
        ];
        let mut rolls = [1u32, 1u32].into_iter();
        farmer_bonus_drops(&mut drops, 1, &mut |bound| {
            assert_eq!(bound, 2);
            rolls.next().unwrap()
        });
        assert_eq!(
            drops.iter().map(|(_, count)| *count).sum::<u32>(),
            4,
            "two stacks of 1 with +1 each is x4"
        );
        // No level, no roll and no change.
        let mut drops = vec![("minecraft:sugar_cane".to_owned(), 1)];
        farmer_bonus_drops(&mut drops, 0, &mut |_| panic!("level 0 rolls nothing"));
        assert_eq!(drops[0].1, 1);
        // In the harvest, the fitted module's bonus lands in the outputs.
        let mut bench = FarmerBench::new().with_cane_pair();
        bench.rolls = vec![1, 1].into();
        let mut farmer =
            Farmer::from_saved(FarmerTier::Electric, 4800, 0).with_module(Some(module));
        for _ in 0..5 {
            farmer.tick(&mut bench, false);
        }
        assert_eq!(
            bench.outputs.iter().map(|(_, count)| *count).sum::<u32>(),
            4,
            "two 1-count stacks with +1 each is x4"
        );
        // The module-less twin rolls nothing: the bench's queued rolls stay unused.
        let mut bench = FarmerBench::new().with_cane_pair();
        bench.rolls = vec![1, 1].into();
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 3200, 0);
        for _ in 0..5 {
            farmer.tick(&mut bench, false);
        }
        assert_eq!(bench.rolls.len(), 2, "no module, no bonus rolls");
    }

    #[test]
    fn the_farmer_plants_on_its_planting_interval_from_its_inputs() {
        // Steam planting: every 10 ticks (1 operation) at 32 EU/t; the planted item is
        // taken from the input slots when it goes in.
        let mut bench = FarmerBench::new();
        bench.empty_tiles = vec![FarmerTileCell {
            pos: [-4, 104, 0],
            line: 0,
            quadrant: 0,
        }];
        bench.plantables = vec!["minecraft:cactus".to_owned()];
        bench.steam = 1280;
        let mut farmer = Farmer::from_saved(FarmerTier::Steam, 0, 0);
        for _ in 0..9 {
            farmer.tick(&mut bench, false);
        }
        assert!(bench.planted.is_empty(), "nothing planted before tick 10");
        farmer.tick(&mut bench, false);
        assert_eq!(
            bench.planted,
            vec![([-4, 104, 0], "minecraft:cactus".to_owned())]
        );
        assert_eq!(
            bench.taken,
            vec!["minecraft:cactus".to_owned()],
            "the cactus came out of the inputs"
        );
        assert_eq!(bench.steam, 1280 - 320, "10 ticks at 32 mB of steam");
    }

    #[test]
    fn the_planting_modes_default_per_tier_and_parse_their_words() {
        // PlantingMode.java: the steam farmer defaults to AS_NEEDED and cannot choose
        // (canChoosePlantingMode false), the electric to ALTERNATING_LINES and can.
        assert_eq!(
            FarmerTier::Steam.default_planting_mode(),
            PlantingMode::AsNeeded
        );
        assert_eq!(
            FarmerTier::Electric.default_planting_mode(),
            PlantingMode::AlternatingLines
        );
        assert!(!FarmerTier::Steam.can_choose_planting());
        assert!(FarmerTier::Electric.can_choose_planting());
        assert_eq!(
            Farmer::from_saved(FarmerTier::Steam, 0, 0).planting_mode,
            PlantingMode::AsNeeded
        );
        assert_eq!(
            Farmer::from_saved(FarmerTier::Electric, 0, 0).planting_mode,
            PlantingMode::AlternatingLines
        );
        for mode in PlantingMode::ALL {
            assert_eq!(PlantingMode::from_word(mode.word()), Some(mode));
        }
        // Upstream's third mode is carried (slice 56): its word round-trips and ALL holds it.
        assert_eq!(
            PlantingMode::from_word("quadrants").map(PlantingMode::word),
            Some("quadrants")
        );
        assert_eq!(PlantingMode::ALL.len(), 3);
        // The line index: `line % plantables.size()`, and every type on AS_NEEDED.
        assert_eq!(PlantingMode::AlternatingLines.index(340, 0, 2), Some(0));
        assert_eq!(PlantingMode::AlternatingLines.index(341, 0, 2), Some(1));
        assert_eq!(PlantingMode::AlternatingLines.index(341, 0, 1), Some(0));
        assert_eq!(PlantingMode::AlternatingLines.index(342, 0, 2), Some(0));
        assert_eq!(PlantingMode::AsNeeded.index(341, 0, 2), None);
        // The quadrant index: `quadrant % plantables.size()` (PlantingMode.QUADRANTS).
        assert_eq!(PlantingMode::Quadrants.index(340, 2, 2), Some(0));
        assert_eq!(PlantingMode::Quadrants.index(340, 3, 2), Some(1));
        assert_eq!(PlantingMode::Quadrants.index(340, 4, 2), Some(0));
        assert_eq!(PlantingMode::Quadrants.index(340, 3, 1), Some(0));
    }

    #[test]
    fn alternating_lines_plants_the_type_its_line_selects() {
        // Two empty tiles on different lines, two plantable types: the even line plants
        // the first type and the odd line the second, one from each input.
        let mut bench = FarmerBench::new();
        bench.empty_tiles = vec![
            FarmerTileCell {
                pos: [0, 104, 0],
                line: 340,
                quadrant: 0,
            },
            FarmerTileCell {
                pos: [1, 104, 0],
                line: 341,
                quadrant: 0,
            },
        ];
        bench.plantables = vec![
            "minecraft:oak_sapling".to_owned(),
            "minecraft:sugar_cane".to_owned(),
        ];
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 32_000, 0);
        for _ in 0..10 {
            farmer.tick(&mut bench, false);
        }
        assert_eq!(
            bench.planted,
            vec![
                ([0, 104, 0], "minecraft:oak_sapling".to_owned()),
                ([1, 104, 0], "minecraft:sugar_cane".to_owned()),
            ]
        );
        assert_eq!(
            bench.taken,
            vec![
                "minecraft:oak_sapling".to_owned(),
                "minecraft:sugar_cane".to_owned()
            ],
            "both planted types came out of the inputs"
        );
    }

    #[test]
    fn as_needed_plants_the_first_suitable_type_on_every_tile() {
        // The same tiles and types under the steam default: each tile tries the sapling
        // first and plants it (its slot still holds stock), leaving the cane untouched.
        let mut bench = FarmerBench::new();
        bench.empty_tiles = vec![
            FarmerTileCell {
                pos: [0, 104, 0],
                line: 340,
                quadrant: 0,
            },
            FarmerTileCell {
                pos: [1, 104, 0],
                line: 341,
                quadrant: 0,
            },
        ];
        bench.plantables = vec![
            "minecraft:oak_sapling".to_owned(),
            "minecraft:sugar_cane".to_owned(),
        ];
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 32_000, 0)
            .with_planting_mode(PlantingMode::AsNeeded);
        for _ in 0..10 {
            farmer.tick(&mut bench, false);
        }
        assert_eq!(
            bench.planted,
            vec![
                ([0, 104, 0], "minecraft:oak_sapling".to_owned()),
                ([1, 104, 0], "minecraft:oak_sapling".to_owned()),
            ]
        );
        assert_eq!(
            bench.taken,
            vec![
                "minecraft:oak_sapling".to_owned(),
                "minecraft:oak_sapling".to_owned()
            ]
        );
    }

    #[test]
    fn as_needed_falls_back_to_the_next_plantable_where_alternating_does_not() {
        // One even-line tile, the first type refused (no water beside its soil): under
        // alternating lines the tile tries only the line's type and stays empty; under
        // AS_NEEDED it falls through to the second type.
        let mut bench = FarmerBench::new();
        bench.empty_tiles = vec![FarmerTileCell {
            pos: [0, 104, 0],
            line: 340,
            quadrant: 0,
        }];
        bench.refuse = vec!["minecraft:sugar_cane".to_owned()];
        bench.plantables = vec![
            "minecraft:sugar_cane".to_owned(),
            "minecraft:oak_sapling".to_owned(),
        ];
        let mut alternating = Farmer::from_saved(FarmerTier::Electric, 32_000, 0);
        for _ in 0..5 {
            alternating.tick(&mut bench, false);
        }
        assert!(
            bench.planted.is_empty(),
            "alternating lines must not fall back to another type"
        );
        let mut as_needed = Farmer::from_saved(FarmerTier::Electric, 32_000, 0)
            .with_planting_mode(PlantingMode::AsNeeded);
        for _ in 0..5 {
            as_needed.tick(&mut bench, false);
        }
        assert_eq!(
            bench.planted,
            vec![([0, 104, 0], "minecraft:oak_sapling".to_owned())]
        );
    }

    #[test]
    fn a_line_type_that_cannot_stand_leaves_its_tile_empty() {
        // The odd tile's line selects the sugar cane, refused here (no water beside its
        // soil): alternating lines do not fall back to the sapling, as_needed would.
        let mut bench = FarmerBench::new();
        bench.empty_tiles = vec![
            FarmerTileCell {
                pos: [0, 104, 0],
                line: 340,
                quadrant: 0,
            },
            FarmerTileCell {
                pos: [1, 104, 0],
                line: 341,
                quadrant: 0,
            },
        ];
        bench.refuse = vec!["minecraft:sugar_cane".to_owned()];
        bench.plantables = vec![
            "minecraft:oak_sapling".to_owned(),
            "minecraft:sugar_cane".to_owned(),
        ];
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 32_000, 0);
        for _ in 0..10 {
            farmer.tick(&mut bench, false);
        }
        assert_eq!(
            bench.planted,
            vec![([0, 104, 0], "minecraft:oak_sapling".to_owned())]
        );
        assert_eq!(
            bench.taken,
            vec!["minecraft:oak_sapling".to_owned()],
            "the refused line type was not taken, and the sapling was not retried on it"
        );
    }

    #[test]
    fn quadrants_plant_the_type_their_quadrant_selects() {
        // FarmerBlockMap.quadrant around the block behind the controller: facing south
        // the centre is (x, z-1). The two tiles below share one line (same x) but sit in
        // quadrants 2 and 3, so QUADRANTS plants the first type on the quadrant-2 tile and
        // the second on the quadrant-3 tile, while ALTERNATING_LINES gives both the type
        // its line selects.
        assert_eq!(farmer_quadrant_centre([340, 104, 200], "south"), [340, 199]);
        assert_eq!(farmer_quadrant_centre([340, 104, 200], "north"), [340, 201]);
        assert_eq!(farmer_quadrant_centre([340, 104, 200], "east"), [339, 200]);
        assert_eq!(farmer_quadrant_centre([340, 104, 200], "west"), [341, 200]);
        // Upstream's if-chain: 0 (x > c, z <= c), 1 (x >= c, z > c), 2 (x < c, z >= c),
        // 3 (x <= c, z < c); the centre itself has none (upstream throws there).
        assert_eq!(farmer_tile_quadrant(341, 199, 340, 199), Some(0));
        assert_eq!(farmer_tile_quadrant(341, 198, 340, 199), Some(0));
        assert_eq!(farmer_tile_quadrant(340, 200, 340, 199), Some(1));
        assert_eq!(farmer_tile_quadrant(341, 200, 340, 199), Some(1));
        assert_eq!(farmer_tile_quadrant(339, 199, 340, 199), Some(2));
        assert_eq!(farmer_tile_quadrant(339, 200, 340, 199), Some(2));
        assert_eq!(farmer_tile_quadrant(340, 198, 340, 199), Some(3));
        assert_eq!(farmer_tile_quadrant(339, 198, 340, 199), Some(3));
        assert_eq!(farmer_tile_quadrant(340, 199, 340, 199), None);
        let tiles = [
            FarmerTileCell {
                pos: [0, 104, 0],
                line: 341,
                quadrant: 2,
            },
            FarmerTileCell {
                pos: [0, 104, -4],
                line: 341,
                quadrant: 3,
            },
        ];
        let plantables = vec![
            "minecraft:oak_sapling".to_owned(),
            "minecraft:birch_sapling".to_owned(),
        ];
        let mut alternating_bench = FarmerBench::new();
        alternating_bench.empty_tiles = tiles.to_vec();
        alternating_bench.plantables = plantables.clone();
        let mut alternating = Farmer::from_saved(FarmerTier::Electric, 32_000, 0);
        for _ in 0..10 {
            alternating.tick(&mut alternating_bench, false);
        }
        assert_eq!(
            alternating_bench.planted,
            vec![
                ([0, 104, 0], "minecraft:birch_sapling".to_owned()),
                ([0, 104, -4], "minecraft:birch_sapling".to_owned()),
            ],
            "one line, one type under alternating lines"
        );
        let mut quadrant_bench = FarmerBench::new();
        quadrant_bench.empty_tiles = tiles.to_vec();
        quadrant_bench.plantables = plantables;
        let mut quadrants = Farmer::from_saved(FarmerTier::Electric, 32_000, 0)
            .with_planting_mode(PlantingMode::Quadrants);
        for _ in 0..10 {
            quadrants.tick(&mut quadrant_bench, false);
        }
        assert_eq!(
            quadrant_bench.planted,
            vec![
                ([0, 104, 0], "minecraft:oak_sapling".to_owned()),
                ([0, 104, -4], "minecraft:birch_sapling".to_owned()),
            ],
            "quadrant 2 plants the first type, quadrant 3 the second"
        );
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

    /// The smelting candidate the glue resolves for one recipe at `cooking` ticks:
    /// MI's conversion is 2 EU a tick for the cooking time.
    fn smelting_candidate(
        recipe: &str,
        input: &str,
        output: &str,
        output_amount: u32,
        cooking: u32,
    ) -> BatchCandidate {
        BatchCandidate {
            id: smelting_candidate_id(recipe, input),
            input: input.to_owned(),
            input_amount: 1,
            output: output.to_owned(),
            output_amount,
            eu: SMELTING_EU,
            duration: i32::try_from(cooking).unwrap_or(i32::MAX),
        }
    }

    #[test]
    fn the_steam_furnace_batches_eight_cobblestone_for_2400_mb_of_steam() {
        // One smelting run: 2 EU x 200 ticks = 400 EU; batch 8 at 75% = 2,400 mB of steam,
        // 8 cobblestone out, inputs consumed.
        let candidate = smelting_candidate(
            "minecraft:cobblestone",
            "minecraft:cobblestone",
            "minecraft:stone",
            1,
            200,
        );
        assert_eq!(
            (candidate.eu, candidate.duration),
            (2, 200),
            "2 EU a tick for the cooking time"
        );
        assert_eq!(candidate.total_eu(), 400, "2 EU x 200 ticks");
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:cobblestone"), 8)
            .with_fluid(0, STEAM, 2400)
            .with_batch(candidate);
        let mut machine = BatchMachine::from_saved(BatchTier::SteamFurnace, &BatchSaved::default());
        for _ in 0..2000 {
            machine.tick(&mut bench, Some(0));
        }
        assert_eq!(machine.multiplier, 8);
        assert_eq!(
            bench.fluid(0, STEAM),
            0,
            "exactly one batch cycle's steam spent"
        );
        assert_eq!(bench.output_count_named("minecraft:stone", None), 8);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:cobblestone")), 0);
        assert_eq!(machine.active_generated, None, "the run finished");
        // The readout after a reload still names the finished run's batch.
        let reloaded = BatchMachine::from_saved(BatchTier::SteamFurnace, &machine.saved());
        assert_eq!(reloaded.multiplier, 8);
    }
    #[test]
    fn the_batch_multiplier_is_capped_by_inputs_and_output_room() {
        // 3 cobblestone in: batch 3, total 400 x 3 x 75% = 900 mB.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:cobblestone"), 3)
            .with_fluid(0, STEAM, 900)
            .with_batch(smelting_candidate(
                "minecraft:cobblestone",
                "minecraft:cobblestone",
                "minecraft:stone",
                1,
                200,
            ));
        let mut machine = BatchMachine::from_saved(BatchTier::SteamFurnace, &BatchSaved::default());
        machine.tick(&mut bench, Some(0));
        assert_eq!(machine.multiplier, 3);
        assert_eq!(machine.recipe_energy, 900);
        // Full outputs: no start at all.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:cobblestone"), 8)
            .with_fluid(0, STEAM, 2400)
            .with_output_full(ItemSpec::plain("minecraft:stone"), 64)
            .with_batch(smelting_candidate(
                "minecraft:cobblestone",
                "minecraft:cobblestone",
                "minecraft:stone",
                1,
                200,
            ));
        let mut machine = BatchMachine::from_saved(BatchTier::SteamFurnace, &BatchSaved::default());
        for _ in 0..10 {
            machine.tick(&mut bench, Some(0));
        }
        assert_eq!(machine.active_id(), None);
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
            bench.output_count_named("minecraft:cobblestone", None),
            16,
            "the batch output went through the named put"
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
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:raw_iron"), 32)
            .with_batch(smelting_candidate(
                "minecraft:iron_ore",
                "minecraft:raw_iron",
                "minecraft:iron_ingot",
                1,
                200,
            ));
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
    fn the_array_brews_four_awkward_potions_for_one_placed_brewery() {
        // One electric brewery in the slot caps the batch at one
        // (`getMaxMultiplier()` is the placed count): the runtime-resolved
        // water + nether wart row (4 EU x 100 = 400 EU, 4 water bottles + 1 wart
        // + 1 mB of essence -> 4 awkward) batches once at processingArrayEU 1.0,
        // for exactly 400 EU = 4,000 FE.
        let mut bench = Bench::new()
            .with_input(ItemSpec::potion(WATER_POTION), 4)
            .with_input(ItemSpec::plain("minecraft:nether_wart"), 1)
            .with_fluid(INPUT_TANK, BLAZING_ESSENCE, 1)
            .with_brewery(awkward_candidate());
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 4000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Brewery),
        );
        let placed = Some((ArrayFamily::Brewery, 1));
        // Start the run, then prove a saved/reloaded array resumes it.
        machine.tick(&mut bench, Some(0), placed);
        assert!(machine.used_eu > 0, "the brewery batch started");
        let mut machine = ArrayMachine::from_saved(&machine.saved(), Some(ArrayFamily::Brewery));
        assert!(machine.used_eu > 0, "the reloaded array kept the run");
        let mut crafted = None;
        for _ in 0..2000 {
            let tick = machine.tick(&mut bench, Some(0), placed);
            if tick.crafted.is_some() {
                crafted = tick.crafted;
                break;
            }
        }
        assert!(crafted.is_some(), "the brewery batch finished");
        assert_eq!(machine.multiplier, 1);
        assert_eq!(machine.recipe_energy, 400);
        assert_eq!(machine.energy, 0, "exactly 400 EU = 4,000 FE spent");
        assert_eq!(
            bench.output_count_named("minecraft:potion", Some("minecraft:awkward")),
            4,
            "four awkward potions out"
        );
        assert_eq!(bench.count(&ItemSpec::potion(WATER_POTION)), 0);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:nether_wart")), 0);
        assert_eq!(bench.fluid(INPUT_TANK, BLAZING_ESSENCE), 0);
    }

    #[test]
    fn the_array_batches_two_breweries_for_twice_the_eu() {
        // Two placed breweries: the same row batches 2 (8 water bottles, 2 wart,
        // 2 mB in; 8 awkward out) for 800 EU = 8,000 FE at processingArrayEU 1.0.
        let mut bench = Bench::new()
            .with_input(ItemSpec::potion(WATER_POTION), 8)
            .with_input(ItemSpec::plain("minecraft:nether_wart"), 2)
            .with_fluid(INPUT_TANK, BLAZING_ESSENCE, 2)
            .with_brewery(awkward_candidate());
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 8000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Brewery),
        );
        let placed = Some((ArrayFamily::Brewery, 2));
        let mut crafted = None;
        for _ in 0..2000 {
            let tick = machine.tick(&mut bench, Some(0), placed);
            if tick.crafted.is_some() {
                crafted = tick.crafted;
                break;
            }
        }
        assert!(crafted.is_some(), "the two-brewery batch finished");
        assert_eq!(machine.multiplier, 2);
        assert_eq!(machine.recipe_energy, 800);
        assert_eq!(machine.energy, 0, "exactly 800 EU = 8,000 FE spent");
        assert_eq!(
            bench.output_count_named("minecraft:potion", Some("minecraft:awkward")),
            8,
            "eight awkward potions out"
        );
        assert_eq!(bench.fluid(INPUT_TANK, BLAZING_ESSENCE), 0);
    }

    #[test]
    fn the_array_cans_a_generated_food_row_for_one_batch() {
        // One canning machine in the slot caps the batch at one: the runtime
        // generated apple row (2 tin cans + 1 apple -> 2 canned food, 2 EU x 100)
        // costs 200 EU x 1 x processingArrayEU 1.0 = exactly 2,000 FE.
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain(TIN_CAN_ID), 2)
            .with_input(ItemSpec::plain("minecraft:apple"), 1)
            .with_canning(canned_candidate("minecraft:apple", 4, None));
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 2000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Canning),
        );
        let placed = Some((ArrayFamily::Canning, 1));
        let mut crafted = None;
        for _ in 0..2000 {
            let tick = machine.tick(&mut bench, Some(0), placed);
            if tick.crafted.is_some() {
                crafted = tick.crafted;
                break;
            }
        }
        assert!(crafted.is_some(), "the generated canning batch finished");
        assert_eq!(machine.multiplier, 1);
        assert_eq!(machine.recipe_energy, 200);
        assert_eq!(machine.energy, 0, "exactly 200 EU = 2,000 FE spent");
        assert_eq!(
            bench.output_count_named(CANNED_FOOD_ID, None),
            2,
            "two canned food out"
        );
        assert_eq!(bench.count(&ItemSpec::plain(TIN_CAN_ID)), 0);
        assert_eq!(bench.count(&ItemSpec::plain("minecraft:apple")), 0);
    }

    #[test]
    fn the_array_composts_a_generated_row_for_one_batch() {
        // One electric composter: 4 pumpkin pies (chance 1.0 -> 4 needed) give
        // 2 bone meal at 2 EU x 100, i.e. exactly 2,000 FE for batch 1.
        let candidate = CompostCandidate {
            id: compost_candidate_id("minecraft:pumpkin_pie"),
            item: "minecraft:pumpkin_pie".to_owned(),
            amount: 4,
        };
        let mut bench = Bench::new()
            .with_input(ItemSpec::plain("minecraft:pumpkin_pie"), 4)
            .with_compost(candidate);
        let mut machine = ArrayMachine::from_saved(
            &ArraySaved {
                energy: 2000,
                ..ArraySaved::default()
            },
            Some(ArrayFamily::Composter),
        );
        let placed = Some((ArrayFamily::Composter, 1));
        let mut crafted = None;
        for _ in 0..2000 {
            let tick = machine.tick(&mut bench, Some(0), placed);
            if tick.crafted.is_some() {
                crafted = tick.crafted;
                break;
            }
        }
        assert!(crafted.is_some(), "the generated composter batch finished");
        assert_eq!(machine.multiplier, 1);
        assert_eq!(machine.energy, 0, "exactly 200 EU = 2,000 FE spent");
        assert_eq!(bench.output_count(ItemSpec::plain(BONE_MEAL)), 2);
        assert_eq!(
            bench.count(&ItemSpec::plain("minecraft:pumpkin_pie")),
            0,
            "the pies were taken"
        );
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
    fn a_potion_in_the_slot_is_refused_and_nothing_moves() {
        // The mojangtables gate: no runtime read at this pin resolves a named potion's
        // effects, so the beacon does not consume the potion, spend FE or apply
        // anything - the shipped vanilla potion table is gone.
        let mut bench = BeaconBench::new(Some("minecraft:swiftness"));
        let mut beacon = Beacon::from_saved(&BeaconSaved {
            energy: 2_560,
            ..BeaconSaved::default()
        });
        let tick = beacon.tick(&mut bench);
        assert!(tick.blocked_potion, "the potion is refused, recorded");
        assert!(!tick.consumed_potion && !tick.active && !tick.applied);
        assert_eq!(beacon.energy, 2_560, "nothing spent");
        assert_eq!(bench.bottles, 0);
        assert_eq!(
            bench.potion.as_deref(),
            Some("minecraft:swiftness"),
            "the potion stays in the slot"
        );
        assert!(bench.applied.is_empty());

        // A run loaded before the gate (its effects saved by id) still pays and
        // applies: the countdown needs no table.
        bench.potion = None;
        bench.time = 160;
        let mut loaded = Beacon::from_saved(&BeaconSaved {
            energy: 2_560,
            effects: vec![("minecraft:speed", 0)],
            total_ticks: 1_800,
            remaining_ticks: 1_800,
        });
        let tick = loaded.tick(&mut bench);
        assert!(!tick.blocked_potion);
        assert!(tick.active);
        assert!(tick.applied, "t=160 is an 80-tick boundary");
        assert_eq!(tick.eu_used, 256);
        assert_eq!(loaded.energy, 0);
        assert_eq!(loaded.remaining_ticks, 1_799);
        assert_eq!(
            bench.applied,
            vec![(vec![("minecraft:speed", 0)], 220)],
            "shape 0 is one layer: (9 + 2) * 20 ticks on the player"
        );
    }
    #[test]
    fn an_unpowered_loaded_beacon_spends_and_applies_nothing() {
        // A loaded run with no FE: nothing is spent, nothing applied, the remaining
        // ticks do not run down. A half payment is drained and still applies nothing
        // (upstream consumes what it can and only counts the tick paid in full).
        let mut bench = BeaconBench::new(None);
        bench.time = 160;
        let mut beacon = Beacon::from_saved(&BeaconSaved {
            effects: vec![("minecraft:speed", 0)],
            total_ticks: 1_800,
            remaining_ticks: 1_800,
            ..BeaconSaved::default()
        });
        let tick = beacon.tick(&mut bench);
        assert!(!tick.active);
        assert!(!tick.applied);
        assert_eq!(tick.eu_used, 0);
        assert_eq!(beacon.energy, 0);
        assert_eq!(
            beacon.remaining_ticks, 1_800,
            "unpaid ticks do not count down"
        );
        assert!(bench.applied.is_empty());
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
    fn the_beacon_refuses_every_named_potion_and_charges_nothing() {
        // With no potion-effects read, every named potion refuses the same way - water,
        // healing, turtle master and a nonsense id alike - and no FE is charged.
        for potion in [
            "minecraft:water",
            "minecraft:healing",
            "minecraft:awkward",
            "minecraft:turtle_master",
            "minecraft:no_such_potion",
        ] {
            let mut bench = BeaconBench::new(Some(potion));
            let mut beacon = Beacon::from_saved(&BeaconSaved {
                energy: 5_120,
                ..BeaconSaved::default()
            });
            let tick = beacon.tick(&mut bench);
            assert!(tick.blocked_potion, "{potion} must be refused");
            assert!(!tick.consumed_potion, "{potion} must not be taken");
            assert_eq!(beacon.energy, 5_120, "nothing charged for {potion}");
            assert_eq!(bench.bottles, 0);
            assert!(beacon.effects.is_empty());
        }
    }
    #[test]
    fn the_potion_table_is_gone_from_the_shipped_runtime() {
        // The gate, stated as a test: no shipped table resolves a named potion, bare
        // or namespaced - the refusal above is the whole behaviour now.
        let mut bench = BeaconBench::new(Some("strong_poison"));
        let mut beacon = Beacon::from_saved(&BeaconSaved {
            energy: 5_120,
            ..BeaconSaved::default()
        });
        let tick = beacon.tick(&mut bench);
        assert!(tick.blocked_potion);
        assert_eq!(beacon.energy, 5_120);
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
        let step = coil.step(120, LETHAL_TICK_COST_FE);
        assert!(step.hurt);
        assert_eq!(step.energy_fe, 80);
        // Paid ticks 1..20 hurt nothing and pay nothing.
        for _ in 0..19 {
            let step = coil.step(80, LETHAL_TICK_COST_FE);
            assert!(!step.hurt);
            assert_eq!(step.energy_fe, 80);
        }
        // The 21st affordable tick is the next damage tick.
        let step = coil.step(80, LETHAL_TICK_COST_FE);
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
            let step = coil.step(0, LETHAL_TICK_COST_FE);
            assert!(!step.hurt);
            assert_eq!(step.energy_fe, 0);
        }
        assert_eq!(coil.ticks, 0);
        // One affordable tick with exactly the cost hurts and spends it.
        let step = coil.step(LETHAL_TICK_COST_FE, LETHAL_TICK_COST_FE);
        assert!(step.hurt);
        assert_eq!(step.energy_fe, 0);
        assert_eq!(coil.ticks, 1);
        // Below the cost again: frozen.
        let step = coil.step(LETHAL_TICK_COST_FE - 1, LETHAL_TICK_COST_FE);
        assert!(!step.hurt);
        assert_eq!(step.energy_fe, LETHAL_TICK_COST_FE - 1);
        assert_eq!(coil.ticks, 1);
    }

    #[test]
    fn the_lethal_coil_excludes_its_placer_only_with_the_toggle_on() {
        // LethalTeslaCoilComponent.canDamageEntity (slice 33): a player is
        // hurt only when the toggle is on and the player is not the placer;
        // a non-player is hurt either way, placer or not.
        let placer: u128 = 0x1234_5678_9abc_def0_1234_5678_9abc_def0;
        let other = placer + 1;
        assert!(lethal_can_hurt(false, false, None, Some(placer)));
        assert!(lethal_can_hurt(false, true, None, Some(placer)));
        assert!(!lethal_can_hurt(true, false, Some(placer), Some(placer)));
        assert!(!lethal_can_hurt(true, false, Some(other), Some(placer)));
        assert!(!lethal_can_hurt(true, true, Some(placer), Some(placer)));
        assert!(lethal_can_hurt(true, true, Some(other), Some(placer)));
        // No placer recorded (setblock/dispenser): toggle-on hurts any player.
        assert!(lethal_can_hurt(true, true, Some(placer), None));
        assert!(!lethal_can_hurt(true, false, Some(placer), None));
    }

    #[test]
    fn the_lethal_placer_uuid_string_round_trips() {
        // MI PlacedByComponent saves the placer as a "placer" UUID string.
        assert_eq!(LETHAL_PLACER_KEY, "placer");
        for uuid in [
            0u128,
            1,
            u128::MAX,
            0x1234_5678_9abc_def0_1234_5678_9abc_def0,
        ] {
            assert_eq!(
                lethal_placer_uuid(&lethal_placer_string(uuid)),
                Some(uuid),
                "uuid {uuid:#x}"
            );
        }
        assert_eq!(
            lethal_placer_string(0x1234_5678_9abc_def0_1234_5678_9abc_def0),
            "12345678-9abc-def0-1234-56789abcdef0"
        );
        assert_eq!(
            lethal_placer_string(0),
            "00000000-0000-0000-0000-000000000000"
        );
        assert_eq!(lethal_placer_uuid("not-a-uuid"), None);
        assert_eq!(lethal_placer_uuid(""), None);
    }

    #[test]
    fn a_recorded_placer_names_the_lethal_fake_player() {
        // EIDamageTypes.teslaFakePlayer (slice 36): the fake player is built
        // from the recorded placer UUID under the name "Tesla"; with no
        // placer recorded (setblock/dispenser) there is no fake source and
        // the hurt carries no causing entity, as slice 33's differential
        // requires.
        let placer: u128 = 0x1234_5678_9abc_def0_1234_5678_9abc_def0;
        assert_eq!(LETHAL_FAKE_PLAYER_NAME, "Tesla");
        assert_eq!(
            lethal_fake_player(Some(placer)),
            Some((placer, LETHAL_FAKE_PLAYER_NAME))
        );
        assert_eq!(lethal_fake_player(None), None);
    }

    #[test]
    fn a_lethal_kill_only_matches_the_criterions_entity_type() {
        // KilledByLethalTeslaCoilTrigger.TriggerInstance.matches (slice 37):
        // the criterion's entity predicate is tested against the killed
        // entity; the shipped kill_wither criterion requires the wither, so
        // a cow kill fires the trigger but matches nothing, and a criterion
        // with no entity type requirement matches any kill.
        assert_eq!(
            LETHAL_KILL_TRIGGER_ID,
            "extended_industrialization:killed_by_lethal_tesla_coil"
        );
        let wither_criterion = "{\"entity\":[{\"condition\":\"minecraft:entity_properties\",\"entity\":\"this\",\"predicate\":{\"type\":\"minecraft:wither\"}}]}";
        assert!(lethal_kill_criterion_matches(
            wither_criterion,
            "minecraft:wither"
        ));
        assert!(!lethal_kill_criterion_matches(
            wither_criterion,
            "minecraft:cow"
        ));
        assert!(lethal_kill_criterion_matches("null", "minecraft:cow"));
        assert!(lethal_kill_criterion_matches("{}", "minecraft:cow"));
        assert!(lethal_kill_criterion_matches(
            "{\"entity\":[{\"condition\":\"minecraft:entity_properties\",\"entity\":\"this\",\"predicate\":{\"flags\":{\"is_on_fire\":true}}}]}",
            "minecraft:cow"
        ));
    }

    #[test]
    fn a_fitted_looting_module_surcharges_the_lethal_tick() {
        // EnchantmentModuleComponent + the looting datamap (slice 38): the
        // coil is fixed LV, a tier with no datamap entry, so the fallback
        // applies - level 1, eu_cost 32 EU = 320 FE over the plain 40 FE a
        // hit. Any other item is no module.
        let module = lethal_module_for(LETHAL_MODULE_ITEM_ID)
            .expect("the looting module is the tagged lethal module");
        assert_eq!(module.surcharge_fe, 320);
        assert_eq!(module.level, 1);
        assert_eq!(
            module.enchantments,
            ["minecraft:looting", "minecraft:fortune"]
        );
        assert_eq!(lethal_module_for("minecraft:stick"), None);
        assert_eq!(lethal_tick_cost_fe(None), LETHAL_TICK_COST_FE);
        assert_eq!(lethal_tick_cost_fe(Some(&module)), 360);
    }

    #[test]
    fn a_surcharged_coil_only_hurts_when_it_can_pay_the_whole_cost() {
        // LethalTeslaCoilComponent's energy supplier: getEnergyCost(tier) +
        // the module's additional EU cost, paid in full or the tick is inert.
        let mut coil = LethalCoil { ticks: 0 };
        let step = coil.step(359, 360);
        assert!(!step.hurt);
        assert_eq!(step.energy_fe, 359);
        assert_eq!(coil.ticks, 0);
        let step = coil.step(360, 360);
        assert!(step.hurt);
        assert_eq!(step.energy_fe, 0);
    }

    #[test]
    fn a_refused_kill_fire_pends_with_its_bounded_attempt_count() {
        // Slice 38: a criterion fire the game refuses at the kill tick
        // (displaced player turn) pends on the block entity as
        // `<killed type>:<attempts>` and retries on later ticks, bounded.
        assert_eq!(
            lethal_killcrit_pending_parse(&lethal_killcrit_pending("minecraft:cow", 3)),
            Some(("minecraft:cow", 3))
        );
        assert_eq!(lethal_killcrit_pending_parse("passed"), None);
        assert_eq!(lethal_killcrit_pending_parse("minecraft:cow:x"), None);
        assert_eq!(lethal_killcrit_pending_parse(""), None);
        assert_eq!(LETHAL_KILLCRIT_MAX_PENDING_ATTEMPTS, 100);
    }

    #[test]
    fn the_kill_criterion_readout_names_each_test_outcome() {
        // The coil readout's killcrit field (slice 37): the criterion test's
        // verdict persisted on the block entity - passed (the game's player
        // predicate then grants), mismatch (fired on the placer, entity
        // predicate refused), or none (never fired: no kill, or no placer).
        assert_eq!(lethal_killcrit_state(Some(true)), "passed");
        assert_eq!(lethal_killcrit_state(Some(false)), "mismatch");
        assert_eq!(lethal_killcrit_state(None), "none");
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
    fn a_chest_slot_lock_admits_only_its_item() {
        // The slot lock (slice 40): a locked slot admits only its item id;
        // an unlocked slot admits anything resolvable; a locked slot
        // refuses an unresolved incoming item rather than guessing.
        assert!(chest_lock_allows(None, Some("minecraft:cobblestone")));
        assert!(chest_lock_allows(
            Some("extended_industrialization:looting_module"),
            Some("extended_industrialization:looting_module")
        ));
        assert!(!chest_lock_allows(
            Some("extended_industrialization:looting_module"),
            Some("minecraft:cobblestone")
        ));
        assert!(!chest_lock_allows(
            Some("extended_industrialization:looting_module"),
            None
        ));
        // The lock rides the saved config like bits/caps do.
        let mut config = ChestConfig::new();
        assert!(config.locks.iter().all(Option::is_none));
        assert!(config.set_lock(3, Some("extended_industrialization:looting_module")));
        assert!(!config.set_lock(CHEST_SLOTS, Some("minecraft:cobblestone")));
        let saved = config.saved();
        assert_eq!(
            saved.slot_locks[3].as_deref(),
            Some("extended_industrialization:looting_module")
        );
        assert_eq!(saved.slot_locks[0], None);
        let mut restored = ChestConfig::from_saved(&saved);
        assert_eq!(
            restored.locks[3].as_deref(),
            Some("extended_industrialization:looting_module")
        );
        assert!(restored.set_lock(3, None));
        assert_eq!(restored.saved().slot_locks[3], None);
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
    fn a_redstone_gate_allows_by_its_signal_polarity() {
        // RedstoneControlComponent.doAllowNormalOperation (slice 41): no
        // module always allows; a low-signal module allows only with no
        // signal; a high-signal module only with signal present.
        assert!(RedstoneControl::Ignore.allows(false));
        assert!(RedstoneControl::Ignore.allows(true));
        assert!(RedstoneControl::Low.allows(false));
        assert!(!RedstoneControl::Low.allows(true));
        assert!(!RedstoneControl::High.allows(false));
        assert!(RedstoneControl::High.allows(true));
        assert_eq!(
            RedstoneControl::from_word("none"),
            Some(RedstoneControl::Ignore)
        );
        assert_eq!(
            RedstoneControl::from_word("low"),
            Some(RedstoneControl::Low)
        );
        assert_eq!(
            RedstoneControl::from_word("high"),
            Some(RedstoneControl::High)
        );
        assert_eq!(RedstoneControl::from_word("bogus"), None);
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
            redstone: String::new(),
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
    fn wheel_speed_step_clamps_to_the_jars_bounds() {
        // ModifyElectricToolSpeedPacket.java:31-32: +/-1 clamped 1..10.
        assert_eq!(tool_speed_step(5, true), 6);
        assert_eq!(tool_speed_step(5, false), 4);
        assert_eq!(tool_speed_step(10, true), 10);
        assert_eq!(tool_speed_step(1, false), 1);
        assert_eq!(tool_speed_step(10, false), 9);
        assert_eq!(tool_speed_step(1, true), 2);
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
    fn quantum_armor_prevents_a_rolled_share_of_hits() {
        // MIArmorEffects: a hit is prevented when the roll falls under
        // pieces/4: never at zero pieces, always at the full set.
        assert!(!quantum_armor_prevents(0, 0.0));
        assert!(!quantum_armor_prevents(0, 0.999_999));
        assert!(quantum_armor_prevents(1, 0.0));
        assert!(quantum_armor_prevents(1, 0.24));
        assert!(!quantum_armor_prevents(1, 0.25));
        assert!(!quantum_armor_prevents(1, 0.9));
        assert!(quantum_armor_prevents(2, 0.49));
        assert!(!quantum_armor_prevents(2, 0.5));
        assert!(quantum_armor_prevents(3, 0.74));
        assert!(!quantum_armor_prevents(3, 0.75));
        assert!(quantum_armor_prevents(4, 0.999_999));
    }

    #[test]
    fn infinite_damage_replaces_the_amount_only_for_the_quantum_saber() {
        // MI.java's LivingIncomingDamageEvent listener and
        // ElectricToolItem.sweep: the quantum saber sets Integer.MAX_VALUE.
        let max = i32::MAX as f32;
        assert_eq!(infinite_damage_amount(true, 15.0), max);
        assert_eq!(infinite_damage_amount(true, 0.0), max);
        assert_eq!(infinite_damage_amount(false, 15.0), 15.0);
        assert_eq!(sweep_damage(true, 14.0), max);
        assert_eq!(sweep_damage(false, 14.0), 15.0);
        assert_eq!(sweep_damage(false, 7.0), 8.0);
    }

    #[test]
    fn travelling_sweep_carries_the_upstream_constants() {
        // EIEntities.java:17-21 sized(1.5f, 6f/16f), tracking 4, interval 10;
        // NanoSaberSweepEntity.java:70 velocity x3; :164 discard at 10*20 ticks;
        // EIDamageTypes.java:58-59 the two damage type ids.
        assert_eq!(
            SWEEP_ENTITY_ID,
            "extended_industrialization:nano_saber_sweep"
        );
        assert_eq!(SWEEP_WIDTH, 1.5);
        assert_eq!(SWEEP_HEIGHT, 6.0 / 16.0);
        assert_eq!(SWEEP_LIFETIME_TICKS, 200);
        assert_eq!(
            sweep_damage_type(false),
            "extended_industrialization:nano_saber_sweep"
        );
        assert_eq!(
            sweep_damage_type(true),
            "extended_industrialization:nano_saber_sweep_beheading"
        );
    }

    #[test]
    fn travelling_sweep_spawn_point_and_velocity_follow_the_look() {
        // ElectricToolItem.java:885 spawnPos = position + (0, eyeHeight/2, 0)
        // + look*0.25 (look normalized), :70/:887 velocity = motion normalized * 3.
        let spawn = sweep_spawn_point([10.0, 64.0, 20.0], 1.62, [1.0, 0.0, 0.0]);
        assert_eq!(spawn, [10.25, 64.81, 20.0]);
        let spawn = sweep_spawn_point([10.0, 64.0, 20.0], 1.62, [0.0, 0.0, -2.0]);
        assert_eq!(spawn, [10.0, 64.81, 19.75]);
        let velocity = sweep_velocity([3.0, 4.0, 0.0]);
        assert!((velocity[0] - 1.8).abs() < 1e-12 && (velocity[1] - 2.4).abs() < 1e-12);
        assert_eq!(velocity[2], 0.0);
        assert_eq!(sweep_velocity([0.0, 0.0, -1.0]), [0.0, 0.0, -3.0]);
        assert_eq!(sweep_velocity([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
        // :886-887 motion = normalize(eye + look*100 - spawnPos).
        let direction = sweep_direction([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]);
        assert!((direction[0] - 0.6).abs() < 1e-12 && (direction[1] - 0.8).abs() < 1e-12);
        assert_eq!(direction[2], 0.0);
        assert_eq!(
            sweep_direction([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]),
            [0.0, 0.0, 0.0]
        );
    }

    #[test]
    fn travelling_sweep_discards_on_wall_and_at_lifetime() {
        // NanoSaberSweepEntity.java:164-169 discard at 200 ticks;
        // :176-178 a block hit on the clip segment discards (onHitBlock :228).
        assert!(!sweep_expired(0));
        assert!(!sweep_expired(199));
        assert!(sweep_expired(200));
        assert!(sweep_expired(1_000));
        assert!(sweep_wall_discards(true));
        assert!(!sweep_wall_discards(false));
        // Tick n travels origin + n*velocity -> +(n+1)*velocity.
        let (start, end) = sweep_segment([0.0, 0.0, 10.0], [0.0, 0.0, -3.0], 0);
        assert_eq!(start, [0.0, 0.0, 10.0]);
        assert_eq!(end, [0.0, 0.0, 7.0]);
        let (start, end) = sweep_segment([0.0, 0.0, 10.0], [0.0, 0.0, -3.0], 3);
        assert_eq!(start, [0.0, 0.0, 1.0]);
        assert_eq!(end, [0.0, 0.0, -2.0]);
    }

    #[test]
    fn travelling_sweep_hit_box_expands_toward_movement() {
        // NanoSaberSweepEntity.java:147 boundingBox.expandTowards(movement):
        // a positive component grows max, a negative one grows min.
        let (min, max) = sweep_expand_towards([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [3.0, -2.0, 0.0]);
        assert_eq!(min, [0.0, -2.0, 0.0]);
        assert_eq!(max, [4.0, 1.0, 1.0]);
        let (min, max) = sweep_expand_towards([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [-3.0, 0.0, 2.0]);
        assert_eq!(min, [-3.0, 0.0, 0.0]);
        assert_eq!(max, [1.0, 1.0, 3.0]);
    }

    #[test]
    fn strip_and_flatten_follow_the_runtime_tag_and_registry_answers() {
        // Strip: the glue answers strippable from the logs/bamboo_blocks tags and
        // candidate existence from the registry; the pure rule only names the twin.
        assert_eq!(
            tool_strip_result("minecraft:oak_log", true, true),
            Some("minecraft:stripped_oak_log".to_owned())
        );
        assert_eq!(
            tool_strip_result("minecraft:crimson_stem", true, true),
            Some("minecraft:stripped_crimson_stem".to_owned())
        );
        assert_eq!(
            tool_strip_result("minecraft:bamboo_block", true, true),
            Some("minecraft:stripped_bamboo_block".to_owned())
        );
        assert_eq!(tool_strip_result("minecraft:stone", false, true), None);
        // Already stripped: no twin to name.
        assert_eq!(
            tool_strip_result("minecraft:stripped_oak_log", true, true),
            None
        );
        // Tagged but the registry has no stripped twin: nothing strips.
        assert_eq!(tool_strip_result("minecraft:oak_log", true, false), None);
        // Flatten: turns_into_dirt_path membership + dirt_path existence, dirt excluded.
        assert_eq!(
            tool_flatten_result("minecraft:grass_block", true, true),
            Some("minecraft:dirt_path".to_owned())
        );
        assert_eq!(
            tool_flatten_result("minecraft:podzol", true, true),
            Some("minecraft:dirt_path".to_owned())
        );
        assert_eq!(tool_flatten_result("minecraft:dirt", true, true), None);
        assert_eq!(tool_flatten_result("minecraft:stone", false, true), None);
        assert_eq!(
            tool_flatten_result("minecraft:grass_block", true, false),
            None
        );
    }

    /// The ground facts a planting test hands the rule: the soil id, its `farmer_dirt`
    /// answer, and no vegetation/azalea/water fact unless the case sets one.
    fn ground(soil: &str, soil_is_dirt: bool) -> FarmerGround<'_> {
        FarmerGround {
            soil,
            soil_is_dirt,
            soil_supports_vegetation: false,
            soil_supports_azalea: false,
            cell_is_water: false,
        }
    }

    #[test]
    fn farmer_planting_follows_the_glues_dirt_answer() {
        // The glue answers soil_is_dirt from the farmer_dirt tag read at runtime.
        assert!(farmer_can_plant(
            "minecraft:cactus",
            &ground("minecraft:dirt", true)
        ));
        assert!(!farmer_can_plant(
            "minecraft:cactus",
            &ground("minecraft:dirt", false)
        ));
        assert!(!farmer_can_plant(
            "minecraft:stone",
            &ground("minecraft:dirt", true)
        ));
        assert!(farmer_can_plant(
            "minecraft:crimson_fungus",
            &ground("minecraft:crimson_nylium", false)
        ));
        assert!(!farmer_can_plant(
            "minecraft:crimson_fungus",
            &ground("minecraft:warped_nylium", true)
        ));
    }

    #[test]
    fn a_seed_plants_its_crop_block_on_crop_sustaining_soil() {
        // The jar's farmer_plantable tag inherits #minecraft:villager_plantable_seeds
        // (wheat_seeds, potato, carrot, beetroot_seeds, torchflower_seeds and pitcher_pod
        // at 26.3): seed and crop items are plantable, and a seed's crop stands on the
        // 26.3 supports_crops tag (farmland), not on any farmer_dirt block. pitcher_pod
        // is left out: PitcherCropBlock is a double plant, and the farmer writes one cell.
        assert!(farmer_plantable("minecraft:wheat_seeds"));
        assert!(farmer_plantable("minecraft:potato"));
        assert!(farmer_plantable("minecraft:carrot"));
        assert!(farmer_plantable("minecraft:beetroot_seeds"));
        assert!(farmer_plantable("minecraft:torchflower_seeds"));
        assert!(!farmer_plantable("minecraft:pitcher_pod"));
        let on_farmland =
            farmer_can_plant("minecraft:wheat_seeds", &ground("minecraft:farmland", true));
        assert!(on_farmland, "a seed's crop stands on farmland");
        // A seed on bare dirt: the dirt tile of the differential is not sustained.
        assert!(!farmer_can_plant(
            "minecraft:wheat_seeds",
            &ground("minecraft:dirt", true)
        ));
        // The planting run takes one seed for its one operation.
        let mut bench = FarmerBench::new();
        bench.empty_tiles = vec![FarmerTileCell {
            pos: [0, 104, 0],
            line: 340,
            quadrant: 0,
        }];
        bench.plantables = vec!["minecraft:wheat_seeds".to_owned()];
        let mut farmer = Farmer::from_saved(FarmerTier::Electric, 32_000, 0);
        for _ in 0..5 {
            farmer.tick(&mut bench, false);
        }
        assert_eq!(
            bench.planted,
            vec![([0, 104, 0], "minecraft:wheat_seeds".to_owned())]
        );
        assert_eq!(bench.taken, vec!["minecraft:wheat_seeds".to_owned()]);
    }

    #[test]
    fn the_remaining_tag_plantables_follow_their_own_sustain_rules() {
        // The jar's farmer_plantable tag also names sweet berries, the saplings the
        // mirrored table left out, and kelp. Each places its own block (item_block), so
        // the gate is the plant's own 26.3 mayPlaceOn, read by the glue's tag reads.
        for item in [
            "minecraft:sweet_berries",
            "minecraft:azalea",
            "minecraft:flowering_azalea",
            "minecraft:poplar_sapling",
            "minecraft:kelp",
        ] {
            assert!(
                farmer_plantable(item),
                "{item} is a farmer_plantable tag member"
            );
        }
        let dirt = FarmerGround {
            soil: "minecraft:dirt",
            soil_is_dirt: true,
            soil_supports_vegetation: true,
            soil_supports_azalea: true,
            cell_is_water: false,
        };
        // Netherrack is in the jar's farmer_dirt tag but in no vegetation tag.
        let netherrack = FarmerGround {
            soil: "minecraft:netherrack",
            soil_is_dirt: true,
            soil_supports_vegetation: false,
            soil_supports_azalea: false,
            cell_is_water: false,
        };
        // Sweet berries (VegetationBlock): supports_vegetation, which holds farmland too
        // at 26.3, so a bush also stands there (unlike a seed, whose supports_crops is
        // farmland only).
        assert!(farmer_can_plant("minecraft:sweet_berries", &dirt));
        let farmland = FarmerGround {
            soil: "minecraft:farmland",
            ..dirt
        };
        assert!(farmer_can_plant("minecraft:sweet_berries", &farmland));
        assert!(!farmer_can_plant("minecraft:sweet_berries", &netherrack));
        // Azalea (AzaleaBlock): supports_azalea, vegetation plus clay.
        let clay = FarmerGround {
            soil: "minecraft:clay",
            soil_is_dirt: false,
            soil_supports_vegetation: false,
            soil_supports_azalea: true,
            cell_is_water: false,
        };
        assert!(farmer_can_plant("minecraft:azalea", &clay));
        assert!(farmer_can_plant("minecraft:flowering_azalea", &dirt));
        assert!(!farmer_can_plant("minecraft:azalea", &netherrack));
        // Poplar sapling: a vegetation plant like the other saplings.
        assert!(farmer_can_plant("minecraft:poplar_sapling", &dirt));
        assert!(!farmer_can_plant("minecraft:poplar_sapling", &netherrack));
        // Kelp (GrowingPlantBlock): a water plant on a support that is not magma.
        let water_dirt = FarmerGround {
            cell_is_water: true,
            ..dirt
        };
        assert!(farmer_can_plant("minecraft:kelp", &water_dirt));
        assert!(
            !farmer_can_plant("minecraft:kelp", &dirt),
            "kelp needs water"
        );
        let magma = FarmerGround {
            soil: "minecraft:magma_block",
            soil_is_dirt: true,
            soil_supports_vegetation: false,
            soil_supports_azalea: false,
            cell_is_water: true,
        };
        assert!(
            !farmer_can_plant("minecraft:kelp", &magma),
            "magma is in cannot_support_kelp"
        );
    }

    #[test]
    fn farmer_lines_are_columns_from_the_discs_left_edge() {
        // FarmerTile.line = |world x - the template disc's minimum x|: for the smallest
        // electric shape min is -4, every tile of one column shares a line, and the two
        // neighbouring columns differ by one (that difference is what alternating lines
        // reads).
        let controller_x = 340;
        let left = farmer_tile_line(FarmerTier::Electric, 0, controller_x - 4);
        let next = farmer_tile_line(FarmerTier::Electric, 0, controller_x - 3);
        assert_eq!(left, 340);
        assert_eq!(next, 341);
        assert_eq!(
            farmer_tile_line(FarmerTier::Electric, 0, controller_x - 4),
            left,
            "one column, one line"
        );
        assert_eq!(
            farmer_tile_line(FarmerTier::Electric, 0, controller_x + 4),
            left + 8
        );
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
    fn a_burnt_fuel_leaves_its_crafting_remainder_in_the_store() {
        // Upstream `SteamChainsawItem.consumeFuel` consumes one stored fuel and
        // reinserts its crafting remainder through `ContainerItem.ItemHandler`
        // with ignoreFilter and ignoreLock set: the burnable-only filter and the
        // lock are bypassed, the slot takes the remainder when it is blank or
        // already holds it, up to the remainder's own max stack, and the answer
        // (an overflow) is ignored. A lava bucket (max stack 1) leaves a bucket.
        let mut saw = SteamChainsaw::new();
        assert!(saw.fill_water());
        assert_eq!(
            saw.insert_fuel("minecraft:lava_bucket", 1, 1, &burn_times),
            1
        );
        assert!(saw.use_fuel(&burn_times));
        assert_eq!(saw.fuel, None, "the burnt fuel is gone");
        assert_eq!(saw.insert_remainder("minecraft:bucket", 1, 16), 1);
        assert_eq!(saw.fuel.as_deref(), Some("minecraft:bucket"));
        assert_eq!(saw.fuel_count, 1);
        // The burnable-only insert path refuses another resource while the
        // remainder occupies the slot (admission is blank-or-same).
        assert_eq!(saw.insert_fuel("minecraft:coal", 1, 64, &burn_times), 0);
        // Same-resource admission, bounded by the remainder's max stack.
        assert_eq!(saw.insert_remainder("minecraft:bucket", 100, 16), 15);
        // Another resource is refused.
        assert_eq!(saw.insert_remainder("minecraft:glass_bottle", 1, 64), 0);
        // The slot extracts, and the store is empty again.
        assert_eq!(saw.take_fuel(16), 16);
        assert_eq!(saw.fuel, None);
        assert_eq!(saw.fuel_count, 0);
        assert_eq!(saw.insert_fuel("minecraft:coal", 2, 64, &burn_times), 2);
    }

    #[test]
    fn feeder_source_order_is_inventory_then_nested() {
        // Upstream `RobotAutoFeederItem.inventoryTick` scans the main inventory
        // first, then Curios mod slots, then nested item-handler containers; the
        // mod slots are blocked at this pin, so a loose stack always wins over a
        // container's contents, whatever order the container was read in.
        assert_eq!(
            feeder_first_source(
                &[(3, "minecraft:coal"), (9, CANNED_FOOD_ID)],
                &[(2, 0, CANNED_FOOD_ID)],
                CANNED_FOOD_ID,
            ),
            Some(FeederSource::Loose(9))
        );
        // With no loose stack, the first nested row in read order wins: the
        // container's slot order is the handler's (a bundle's front first).
        assert_eq!(
            feeder_first_source(
                &[(3, "minecraft:coal")],
                &[
                    (2, 1, "minecraft:coal"),
                    (4, 0, CANNED_FOOD_ID),
                    (4, 1, CANNED_FOOD_ID),
                ],
                CANNED_FOOD_ID,
            ),
            Some(FeederSource::Nested {
                container: 4,
                inner: 0,
            })
        );
        // Nothing to eat anywhere.
        assert_eq!(
            feeder_first_source(
                &[(1, "minecraft:coal")],
                &[(2, 0, TIN_CAN_ID)],
                CANNED_FOOD_ID
            ),
            None
        );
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
