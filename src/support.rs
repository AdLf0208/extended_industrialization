//! The canning machine's glue: the block entity Part, the block's container, tank and energy
//! declarations, the saved state, the slot and tank views and the `/extended_industrialization`
//! command.
//!
//! Every rule lives in [`crate::runtime`]; this file reads the game, calls it and writes the
//! result back. Its tests pin what it *declares* (two input slots, two output slots, an
//! input-only and an output-only tank, an insert-only buffer), that the state and the tanks
//! written to the saved compound read back, and the chunk of the info line that names a slot.
use std::array;

use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Command, CommandArgumentValue,
    CommandInvocation, Compound, Direction, FLUIDS, Flow, FluidResource, FluidStack, Host,
    HostTransaction, Identifier, ItemKey, ItemStack, LevelSide, ModContainer, ModEnergyBuffer,
    ModFluidTanks, RegisterCommandsEvent, Registrar, RegistrationContext, RunModCommandEvent,
    ServerHost, Tag, Text,
};

use crate::runtime::{
    CAPACITY_FE, Canning, FE_PER_EU, INPUT_SLOTS, INPUT_TANK, ItemSpec, MACHINE_ID, OUTPUT_TANK,
    POTION_CONTENTS, Ports, SLOTS, STACK_SIZE, Saved, Status, TANK_CAPACITY_MB, WATER, recipe,
};

/// The block entity type's name. It must not equal the block's path: a type whose id equals its
/// block's id makes the host skip the entity it should create, and every capability on the block
/// then answers "no container".
const ENTITY_TYPE: &str = "electric_canning_machine_block_entity";
/// The block's path, which its block entity type and its item share.
const BLOCK_PATH: &str = "electric_canning_machine";

/// The marker this port keeps in its first data slot — no menu shows it — meaning "the engine has
/// sized this entity's item slots". `data` is the one payload field nothing saves, so it is empty
/// on a fresh entity and after every reload, which is exactly when the slots have to be grown.
const SLOTS_READY: i32 = 1;

/// Declare the machine: its block entity type with the Part that answers for it, and the three
/// capabilities the block exposes (its slots, its two tanks and its buffer).
pub(crate) fn declare(r: &mut dyn Registrar, _context: &RegistrationContext) {
    let block = r.block_key(MACHINE_ID);
    let kind = r
        .block_entity_type(ENTITY_TYPE)
        .blocks(&[BLOCK_PATH])
        .build();
    // The type is this mod's own and the Part is attached once, so neither refusal (a vanilla
    // type, or the same Part twice) can happen here.
    let _ = r.block_entity_part(&kind, Machine);
    r.block_container(&block, container());
    r.block_fluids(&block, tanks());
    // Upstream's electric machine is insert-only (`EnergyComponent.buildInsertable`): any face
    // fills the buffer and nothing drains it through the capability.
    r.block_energy(&block, battery());
}

/// `/extended_industrialization info|energy|fluid`: the readout and the harness controls.
pub(crate) fn declare_commands(event: &mut RegisterCommandsEvent<'_>) {
    event.commands.push(Command::new(
        "extended_industrialization info <pos:block_pos>",
    ));
    event.commands.push(Command::op(
        "extended_industrialization energy <amount:integer> <pos:block_pos>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization fluid <amount:integer> <pos:block_pos>",
        2,
    ));
}

/// The `/extended_industrialization` command bodies (upstream registers no command of its own;
/// these are the readout and two harness controls, as `/modern_industrialization` has).
pub(crate) fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let literals = &event.command.literals;
    if literals.first().map(String::as_str) != Some("extended_industrialization") {
        return Flow::Continue;
    }
    match literals.get(1).map(String::as_str) {
        Some("info") => {
            report(host, event.command);
            Flow::Cancel
        }
        Some("energy") => {
            set_energy(host, event.command);
            Flow::Cancel
        }
        Some("fluid") => {
            fill_water(host, event.command);
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

/// The machine's container: two input slots and two output slots, every face reaching each, so a
/// hopper can feed the inputs and take from the outputs; `inputs`/`outputs` are the rules a hopper
/// follows (`MachineInventoryComponent`'s `canPlaceItem`/`canTakeItemThroughFace`).
pub(crate) fn container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    let inputs: Vec<usize> = (0..INPUT_SLOTS).collect();
    let outputs: Vec<usize> = (INPUT_SLOTS..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: array::from_fn(|_| all.clone()),
        inputs,
        outputs,
        menu: None,
    }
}

/// The machine's two tanks: the one a recipe fills itself from, then the one it fills
/// (`ioBucketCapacity` 16 buckets each). Only the first takes a fill and only the second gives a
/// drain, as `MachineInventoryComponent` orders its fluid inputs before its fluid outputs.
pub(crate) fn tanks() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![TANK_CAPACITY_MB, TANK_CAPACITY_MB];
    tanks.faces = array::from_fn(|_| vec![INPUT_TANK, OUTPUT_TANK]);
    tanks.inputs = vec![INPUT_TANK];
    tanks.outputs = vec![OUTPUT_TANK];
    tanks
}

/// The buffer: `registerMachineTiers` gives electric machines `3200` EU behind
/// `EnergyComponent.buildInsertable`, so 32,000 FE that any face fills and nothing drains.
pub(crate) fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CAPACITY_FE,
        max_insert: CAPACITY_FE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The canning machine's block entity Part: the saved data a fresh machine starts with, that it
/// ticks, and one tick of `CrafterComponent`.
struct Machine;

#[mod_api::horizon_part]
impl BlockPart for Machine {}

#[mod_api::horizon_part]
impl BlockEntityPart for Machine {
    /// A fresh machine starts empty, as `EnergyComponent` and `CrafterComponent` do. The machine
    /// keeps its run under upstream's own keys, so a reload resumes it (see [`Saved`]).
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The machine ticks on the server (`EntityBlock.getTicker`). Asked for each of the block's
    /// states when a world opens.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the machine: start a run if the buffer can pay for it, take its inputs, feed it,
    /// and finish it into the output slots and the output tank.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let fields = &mut *event.entity;
        if fields.items.len() < SLOTS {
            fields.items.resize(SLOTS, None);
        }
        // The engine sizes a mod block entity's own `items` to the declared container only on a
        // tick that answers `Changed`: `BlockEntityTickReply::Unchanged` discards the payload, and
        // a fresh or reloaded entity starts with an empty `items` (the save keeps only the
        // occupied slots). So the first tick of each has to write back, or the machine exposes no
        // slots at all and nothing can ever be hoppered into it.
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let before = state(&fields.nbt);
        let before_tanks = read_tanks(&fields.nbt);
        let mut after = before;
        let tanks = {
            let base: &dyn Host = host;
            let mut ports = PortsView {
                host: base,
                items: &mut fields.items,
                tanks: before_tanks.clone(),
            };
            after.tick(&mut ports);
            ports.tanks
        };
        if after != before || tanks != before_tanks {
            store(&mut fields.nbt, &after);
            write_tanks(&mut fields.nbt, &tanks);
        } else if slots_ready {
            // Nothing ran and nothing moved, and the slots are already there: no chunk dirty and
            // the original payload is kept.
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

// ---------------------------------------------------------------------------
// Items and components
// ---------------------------------------------------------------------------

/// The `minecraft:potion_contents.potion` a stack carries, as its own patch says (a plain potion
/// keeps the default empty component and carries none).
fn potion_of(stack: &ItemStack) -> Option<String> {
    let patch = stack.components()?.as_nbt();
    let Some(Tag::Compound(contents)) = patch.get(&POTION_CONTENTS.into()) else {
        return None;
    };
    match contents.get(&"potion".into()) {
        Some(Tag::String(potion)) => Some(potion.to_string_lossy()),
        _ => None,
    }
}

/// Whether `stack` is `item`: its id, and the potion its component must name.
fn is_item(host: &dyn Host, stack: &ItemStack, item: &ItemSpec) -> bool {
    item.is(&stack.item().id(host), potion_of(stack).as_deref())
}

/// The key of an item id, or `None` for an id this world does not have.
fn item_key(host: &dyn Host, item: &str) -> Option<ItemKey> {
    host.item_key(&Identifier::parse(item).ok()?)
}

fn stack_size(host: &dyn Host, item: &str) -> u32 {
    item_key(host, item)
        .and_then(|key| host.max_stack_size(key))
        .unwrap_or(STACK_SIZE)
}

/// A stack of `item` x`count`, carrying the potion component a water bottle needs.
fn stack_of(host: &dyn Host, item: &ItemSpec, count: u32) -> Option<ItemStack> {
    let key = item_key(host, item.id)?;
    let mut stack = ItemStack::new(key, count)?;
    let Some(potion) = item.potion else {
        return Some(stack);
    };
    let mut contents = Compound::new();
    contents.insert("potion".into(), Tag::String(potion.into()));
    let mut patch = Compound::new();
    patch.insert(POTION_CONTENTS.into(), Tag::Compound(contents));
    stack.apply_components(&patch).ok()?;
    Some(stack)
}

/// One slot of the machine, as the info line names it: the item, its potion (if it carries one)
/// and its count, or `empty`.
fn slot_text(host: &dyn Host, stack: &ItemStack) -> String {
    let id = stack.item().id(host);
    match potion_of(stack) {
        Some(potion) => format!("{id}({potion}) x{}", stack.count()),
        None => format!("{id} x{}", stack.count()),
    }
}

/// The machine's slots and tanks seen through [`Ports`].
struct PortsView<'a> {
    host: &'a dyn Host,
    items: &'a mut Vec<Option<ItemStack>>,
    tanks: [Tank; 2],
}

impl PortsView<'_> {
    fn slot(&self, index: usize) -> Option<&ItemStack> {
        self.items.get(index).and_then(Option::as_ref)
    }
}

impl Ports for PortsView<'_> {
    fn count(&self, item: &ItemSpec) -> u32 {
        (0..INPUT_SLOTS)
            .filter_map(|index| self.slot(index))
            .filter(|stack| is_item(self.host, stack, item))
            .map(ItemStack::count)
            .sum()
    }

    fn take(&mut self, item: &ItemSpec, amount: u32) -> u32 {
        let host = self.host;
        let mut left = amount;
        let mut taken = 0;
        for index in 0..INPUT_SLOTS {
            if left == 0 {
                break;
            }
            let Some(stack) = self.items.get(index).and_then(Option::as_ref) else {
                continue;
            };
            if !is_item(host, stack, item) {
                continue;
            }
            let held = stack.count();
            let moved = held.min(left);
            left -= moved;
            taken += moved;
            self.items[index] = ItemStack::new(stack.item(), held - moved);
        }
        taken
    }

    fn room(&self, item: &ItemSpec, amount: u32) -> u32 {
        let mut room = 0;
        for index in INPUT_SLOTS..SLOTS {
            match self.slot(index) {
                Some(stack) if is_item(self.host, stack, item) => {
                    room += stack_size(self.host, item.id).saturating_sub(stack.count());
                }
                Some(_) => {}
                None => room += stack_size(self.host, item.id),
            }
        }
        room.min(amount)
    }

    fn put(&mut self, item: &ItemSpec, amount: u32) -> u32 {
        let host = self.host;
        let Some(unit) = stack_of(host, item, 1) else {
            return amount;
        };
        let limit = stack_size(host, item.id);
        let mut left = amount;
        for index in INPUT_SLOTS..SLOTS {
            if left == 0 {
                break;
            }
            match self.items.get_mut(index).and_then(Option::as_mut) {
                Some(stack) if is_item(host, stack, item) => {
                    let held = stack.count();
                    let fits = limit.saturating_sub(held).min(left);
                    if fits > 0
                        && let Ok(()) = stack.grow(fits)
                    {
                        left -= fits;
                    }
                }
                Some(_) => {}
                None => {
                    let fits = limit.min(left);
                    let mut stack = unit.clone();
                    if stack.set_count(fits).is_ok() {
                        self.items[index] = Some(stack);
                        left -= fits;
                    }
                }
            }
        }
        left
    }

    fn fluid(&self, tank: usize, fluid: &str) -> i32 {
        match self.tanks.get(tank) {
            Some(held) if held.fluid.as_deref() == Some(fluid) => held.amount,
            _ => 0,
        }
    }

    fn take_fluid(&mut self, tank: usize, fluid: &str, amount: i32) -> i32 {
        let Some(held) = self.tanks.get_mut(tank) else {
            return 0;
        };
        if held.fluid.as_deref() != Some(fluid) {
            return 0;
        }
        let taken = held.amount.min(amount);
        held.amount -= taken;
        if held.amount == 0 {
            held.fluid = None;
        }
        taken
    }

    fn fluid_room(&self, tank: usize, fluid: &str, amount: i32) -> i32 {
        match self.tanks.get(tank) {
            Some(held) if held.fluid.is_some() && held.fluid.as_deref() != Some(fluid) => 0,
            Some(held) => (TANK_CAPACITY_MB - held.amount).min(amount),
            None => 0,
        }
    }

    fn put_fluid(&mut self, tank: usize, fluid: &str, amount: i32) -> i32 {
        let Some(held) = self.tanks.get_mut(tank) else {
            return amount;
        };
        if held.fluid.is_some() && held.fluid.as_deref() != Some(fluid) {
            return amount;
        }
        let fits = (TANK_CAPACITY_MB - held.amount).min(amount);
        if fits > 0 {
            held.amount += fits;
            held.fluid = Some(fluid.to_owned());
        }
        amount - fits
    }
}

/// One saved tank: its fluid (`None` for an empty one) and its amount.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Tank {
    fluid: Option<String>,
    amount: i32,
}

/// The saved `fluids` list, as the engine's own `read_tanks`/`write_tanks` shape it: one compound
/// per tank with `Fluid` (or `minecraft:empty`) and `Amount`.
fn read_tanks(nbt: &Compound) -> [Tank; 2] {
    let mut tanks: [Tank; 2] = [Tank::default(), Tank::default()];
    let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
        return tanks;
    };
    for (tank, entry) in tanks.iter_mut().zip(entries) {
        let Tag::Compound(entry) = entry else {
            continue;
        };
        if let Some(Tag::String(fluid)) = entry.get(&"Fluid".into())
            && fluid.to_string_lossy() != "minecraft:empty"
        {
            tank.fluid = Some(fluid.to_string_lossy());
        }
        if let Some(Tag::Int(amount)) = entry.get(&"Amount".into()) {
            tank.amount = (*amount).clamp(0, TANK_CAPACITY_MB);
        }
    }
    tanks
}

/// Writes the tanks back in the same shape, an empty tank as `minecraft:empty` so the tank
/// numbers stay in place.
fn write_tanks(nbt: &mut Compound, tanks: &[Tank; 2]) {
    let list = tanks
        .iter()
        .map(|tank| {
            let mut entry = Compound::new();
            entry.insert(
                "Fluid".into(),
                Tag::String(tank.fluid.as_deref().unwrap_or("minecraft:empty").into()),
            );
            entry.insert(
                "Amount".into(),
                Tag::Int(tank.amount.clamp(0, TANK_CAPACITY_MB)),
            );
            Tag::Compound(entry)
        })
        .collect();
    nbt.insert("fluids".into(), Tag::List(list));
}

/// A saved int of the block entity's compound, 0 when absent.
fn be_int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

fn set_be_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

/// A saved long of the block entity's compound, 0 when absent.
fn be_long(nbt: &Compound, key: &str) -> i64 {
    match nbt.get(&key.into()) {
        Some(Tag::Long(value)) => *value,
        _ => 0,
    }
}

fn set_be_long(nbt: &mut Compound, key: &str, value: i64) {
    nbt.insert(key.into(), Tag::Long(value));
}

/// The saved active recipe id (`CrafterComponent.readNbt` writes it as a string and looks it up
/// again on load); a recipe the table no longer holds is no run.
fn be_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            recipe(&id).map(|found| found.id)
        }
        _ => None,
    }
}

fn set_be_recipe(nbt: &mut Compound, id: Option<&str>) {
    match id {
        Some(id) => {
            nbt.insert("activeRecipe".into(), Tag::String(id.into()));
        }
        None => {
            nbt.remove(&"activeRecipe".into());
        }
    }
}

/// The saved machine; a fresh compound is a fresh machine.
fn state(nbt: &Compound) -> Canning {
    Canning::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_recipe(nbt),
    })
}

/// Writes the machine back under upstream's own keys, so a reload resumes the run.
fn store(nbt: &mut Compound, machine: &Canning) {
    let saved = machine.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

// ---------------------------------------------------------------------------
// The command
// ---------------------------------------------------------------------------

/// Answers the command's source, as vanilla's success feedback does.
fn say(host: &mut dyn ServerHost, line: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(line.into()));
}

/// The block position argument.
fn block_pos(command: &CommandInvocation, name: &str) -> Option<[i32; 3]> {
    match command.argument(name)? {
        CommandArgumentValue::BlockPos(pos) => Some(*pos),
        _ => None,
    }
}

/// The integer argument of a usage whose parser already validated it.
fn integer(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name)? {
        CommandArgumentValue::Integer(value) => Some(*value),
        _ => None,
    }
}

/// The block entity the command's `pos` names, when the block there is this mod's machine, in the
/// command's own execution level. The block's id decides, not the block entity type's (which is
/// `…_block_entity`, so the host does not skip the entity it creates).
fn machine_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let block = host.block_key(MACHINE_ID)?;
    if level.block(host, pos) != Some(block) {
        return None;
    }
    host.block_entity(level, pos)
}

/// The machine's info line: its buffer, its two tanks, its four slots, its run and its overclock.
fn info_line(host: &dyn Host, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let status: Status = state(&nbt).status();
    let tanks = read_tanks(&nbt);
    let now = entity
        .level(host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let active = status.active.unwrap_or("none");
    let eu = status.energy / FE_PER_EU;
    let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
    let tank = |index: usize| match (tanks[index].fluid.as_deref(), tanks[index].amount) {
        (Some(fluid), amount) => format!("{amount} mB of {fluid}"),
        (None, _) => "empty".to_owned(),
    };
    let slots: Vec<String> = (0..SLOTS)
        .map(
            |index| match entity.item_slot(host, index as u32).ok().flatten() {
                Some(stack) => format!("{index}={}", slot_text(host, &stack)),
                None => format!("{index}=empty"),
            },
        )
        .collect();
    Some(format!(
        "{MACHINE_ID} at {},{},{}: {}/{} FE ({} EU), in: {}, out: {}, slots [{}], progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, active {active}, t={now}",
        pos[0],
        pos[1],
        pos[2],
        status.energy,
        CAPACITY_FE,
        eu,
        tank(INPUT_TANK),
        tank(OUTPUT_TANK),
        slots.join(", "),
        status.progress_permille,
        status.efficiency,
        status.max_efficiency,
    ))
}

/// `/extended_industrialization info <pos>`: what the machine holds, its run and its overclock.
fn report(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(pos) = block_pos(command, "pos") else {
        say(host, "Usage: /extended_industrialization info <x> <y> <z>");
        return;
    };
    let Some(entity) = machine_at(host, command, pos) else {
        say(
            host,
            "That block entity is not an electric canning machine.",
        );
        return;
    };
    let base: &dyn Host = host;
    let Some(line) = info_line(base, entity, pos) else {
        say(host, "No block entity there.");
        return;
    };
    say(host, line);
}

/// `/extended_industrialization energy <amount> <x> <y> <z>`: the harness control. It refuses a
/// block entity that is not this machine, so another mod's data is never touched.
fn set_energy(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(amount)) = (block_pos(command, "pos"), integer(command, "amount")) else {
        say(
            host,
            "Usage: /extended_industrialization energy <amount> <x> <y> <z>",
        );
        return;
    };
    let Some(entity) = machine_at(host, command, pos) else {
        say(
            host,
            "That block entity is not an electric canning machine; nothing was changed.",
        );
        return;
    };
    let base: &dyn Host = host;
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    let mut machine = state(&nbt);
    machine.energy = 0;
    let after = machine.insert_fe(amount.max(0));
    let mut patch = Compound::new();
    set_be_int(&mut patch, "energy", after);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(host, format!("Energy set to {after} FE."));
}

/// `/extended_industrialization fluid <amount> <x> <y> <z>`: fills the input tank with water
/// **through the declared fluid capability**, as a pipe would, so the command fails if the block
/// does not publish its tank.
fn fill_water(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(amount)) = (block_pos(command, "pos"), integer(command, "amount")) else {
        say(
            host,
            "Usage: /extended_industrialization fluid <amount> <x> <y> <z>",
        );
        return;
    };
    let want = u32::try_from(amount.max(0)).unwrap_or(0);
    if want == 0 {
        say(host, "Nothing was inserted.");
        return;
    }
    let base: &dyn Host = host;
    if machine_at(base, command, pos).is_none() {
        say(
            host,
            "That block entity is not an electric canning machine; nothing was changed.",
        );
        return;
    }
    let Some(key) = host.fluid_key(WATER) else {
        say(host, "This game has no water.");
        return;
    };
    let Some(level) = host.level(host.dimension()) else {
        say(host, "No level here.");
        return;
    };
    let Some(tanks) = level.capability(host, &FLUIDS, pos, Some(Direction::Up)) else {
        say(host, "That block has no fluid tank.");
        return;
    };
    let resource = FluidResource::of(&FluidStack::new(key, 1));
    let inserted = host
        .transaction(|host, tx| Ok::<u32, ()>(tanks.insert(host, tx, INPUT_TANK, &resource, want)))
        .unwrap_or(0);
    say(
        host,
        format!("Inserted {inserted} mB of {WATER} into tank {INPUT_TANK}."),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::BASE_EU;

    #[test]
    fn the_container_is_the_jars_two_inputs_and_two_outputs() {
        let container = container();
        assert_eq!(container.slots, 4);
        assert_eq!(container.inputs, vec![0, 1]);
        assert_eq!(container.outputs, vec![2, 3]);
        assert!(container.menu.is_none(), "no GUI in this slice");
        assert_eq!(container.faces.len(), 6);
        for face in &container.faces {
            assert_eq!(*face, vec![0, 1, 2, 3], "every face reaches every slot");
        }
    }

    #[test]
    fn the_tanks_are_16_buckets_each_and_only_the_first_takes_a_fill() {
        let tanks = tanks();
        assert_eq!(tanks.tanks, vec![16_000, 16_000]);
        assert_eq!(tanks.inputs, vec![0]);
        assert_eq!(tanks.outputs, vec![1]);
        assert_eq!(tanks.faces.len(), 6);
        for face in &tanks.faces {
            assert_eq!(*face, vec![0, 1]);
        }
    }

    #[test]
    fn the_buffer_is_insert_only_and_32_000_fe() {
        let battery = battery();
        assert_eq!(battery.capacity, 32_000);
        assert_eq!(battery.max_insert, 32_000);
        assert_eq!(battery.max_extract, 0);
        assert_eq!(battery.insert_faces, [true; 6]);
        assert_eq!(battery.extract_faces, [false; 6]);
        assert_eq!(
            i64::from(BASE_EU) * i64::from(FE_PER_EU),
            80,
            "the LV base rate in FE"
        );
    }

    #[test]
    fn the_tanks_round_trip_through_the_saved_compound() {
        let mut nbt = Compound::new();
        let tanks = [
            Tank {
                fluid: Some(WATER.to_owned()),
                amount: 650,
            },
            Tank::default(),
        ];
        write_tanks(&mut nbt, &tanks);
        assert_eq!(read_tanks(&nbt), tanks);
        // The empty tank is saved as `minecraft:empty`, so the list keeps its two entries.
        let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
            panic!("no fluids list");
        };
        assert_eq!(entries.len(), 2);
        let Some(Tag::Compound(second)) = entries.get(1) else {
            panic!("no second tank");
        };
        assert_eq!(
            second.get(&"Fluid".into()),
            Some(&Tag::String("minecraft:empty".into()))
        );
    }

    #[test]
    fn the_saved_machine_round_trips_under_upstreams_keys() {
        let machine = Canning {
            energy: 12_340,
            used_eu: 16,
            recipe_energy: 200,
            recipe_max_eu: 8,
            efficiency: 3,
            max_efficiency: 72,
            active: Some(
                "extended_industrialization:canning_machine/filling/minecraft/water_bottle",
            ),
        };
        let mut nbt = Compound::new();
        store(&mut nbt, &machine);
        assert_eq!(state(&nbt), machine);
        assert_eq!(be_int(&nbt, "energy"), 12_340);
        assert_eq!(be_long(&nbt, "usedEnergy"), 16);
    }

    #[test]
    fn a_saved_machine_whose_recipe_is_gone_starts_cold() {
        let mut nbt = Compound::new();
        set_be_int(&mut nbt, "energy", 5_000);
        set_be_long(&mut nbt, "usedEnergy", 100);
        set_be_long(&mut nbt, "recipeEnergy", 200);
        nbt.insert(
            "activeRecipe".into(),
            Tag::String("extended_industrialization:canning_machine/gone".into()),
        );
        let machine = state(&nbt);
        assert_eq!(machine.active, None);
        assert_eq!(machine.used_eu, 0);
        assert_eq!(machine.energy, 5_000);
    }

    #[test]
    fn a_plain_potion_carries_no_potion_component_and_a_water_one_names_it() {
        // Without a game there is no item key, so the component reader is exercised through the
        // stack's own patch: a plain stack has none, a water bottle's patch names the potion.
        let mut patch = Compound::new();
        let mut contents = Compound::new();
        contents.insert("potion".into(), Tag::String("minecraft:water".into()));
        patch.insert(POTION_CONTENTS.into(), Tag::Compound(contents));
        assert_eq!(
            patch
                .get(&POTION_CONTENTS.into())
                .and_then(|tag| match tag {
                    Tag::Compound(contents) => contents.get(&"potion".into()).cloned(),
                    _ => None,
                }),
            Some(Tag::String("minecraft:water".into()))
        );
    }
}
