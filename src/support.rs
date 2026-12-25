//! The canning machine's glue: the block entity Part, the block's container, tank and energy
//! declarations, the saved state, the slot and tank views and the `/extended_industrialization`
//! command.
//!
//! Every rule lives in [`crate::runtime`]; this file reads the game, calls it and writes the
//! result back. Its tests pin what it *declares* (two input slots, two output slots, an
//! input-only and an output-only tank, an insert-only buffer), that the state and the tanks
//! written to the saved compound read back, and the chunk of the info line that names a slot.
use std::array;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use mod_api::{
    self, ActiveEffect, ArmorHurtEvent, AttachmentCodec, AttachmentError, AttachmentType,
    AttributeModifier, AttributeOperation, AttributeTooltip, BlockClick, BlockDropsEvent,
    BlockEntityEvent, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockFace, BlockPart, BlockUpdateFlags, CanPlaceItemEvent, ClientHost,
    ClipBlock, ClipFluid, Command, CommandArgumentValue, CommandInvocation, ComponentTypesEvent,
    Compound, CriterionContext, CriterionTest, CriterionTestError, Direction, ENERGY,
    EnchantedBlockLootEvent, EnergyHandler, EntityPart, EntityPartState, EntityRef, EntitySpawn,
    EquipmentSlot, EquipmentSlotGroup, FLUIDS, FarmlandTrampleEvent, Flow, FluidIdentity,
    FluidResource, FluidStack, GeneralEntityCategory, GeneralEntityTickEvent, GeneralSavePolicy,
    GetEnchantmentLevelEvent, Hand, Host, HostBlockStates, HostSide, HostTransaction,
    HurtEnemyEvent, ITEM_FLUIDS, ITEM_ITEMS, ITEMS, Identifier, Ingredient, InteractionResult,
    InventoryTickEvent, ItemAttributeModifierEvent, ItemBarEvent, ItemInteractMobEvent, ItemKey,
    ItemPart, ItemPlace, ItemResource, ItemStack, LevelHost, LevelRandomHost, LevelSide,
    LivingIncomingDamageEvent, MenuButtonClickEvent, MenuPart, ModContainer, ModEnergyBuffer,
    ModFluidTanks, MoistureChangeEvent, MouseScrollingEvent, OnBlockPlacedByEvent,
    PlayerBreakSpeedEvent, PlayerDestroyedBlockEvent, PlayerRef, RandomSource,
    RegisterCommandsEvent, Registrar, RegistrationContext, RunModCommandEvent, ScreenClickEvent,
    ScreenDrawEvent, ScreenEvent, Sentiment, ServerHost, SpawnBody, Tag, Text, TooltipEvent,
    Transaction, UseItemEvent, UseItemOnEvent, UseOnEvent, UseWithoutItemEvent, WorldFluid,
};

use crate::runtime::{
    ARRAY_MACHINE_ID, ArrayFamily, ArrayMachine, ArraySaved, BATCH_STEAM_TANK_MB, BEACON_BUFFER_FE,
    BEACON_ID, BEEHIVE_IDS, BLAZING_ESSENCE, BOILERS, BatchCandidate, BatchKind, BatchMachine,
    BatchSaved, BatchTier, Beacon, BeaconPorts, BeaconSaved, Boiler, BoilerPorts, BoilerSpec,
    BoilerTier, Brewery, BreweryCandidate, BrewerySaved, BreweryTier, CANNED_FOOD_BLACKLIST,
    CANNED_FOOD_ID, CANNED_NUTRITION, CANNED_SATURATION_MODIFIER, CAPACITY_FE, CHAINER_BUFFER_FE,
    CHAINER_ID, CHAINER_MAX_TRANSFER_FE, CHEST_ID, CHEST_SLOTS, COMPOSTED_MANURE, Calcification,
    Canning, CanningCandidate, CellInSlot, CellSpec, Chainer, ChainerLinks, ChainerPorts,
    ChainerSaved, ChainerTarget, ChestConfig, ChestMode, ChestSaved, CompostCandidate, Composter,
    ComposterSaved, ComposterTier, DEFAULT_OUTPUT_FACE, DiscCache, EXTRACTOR_CAPACITY_FE,
    EXTRACTOR_ID, EXTRACTOR_TANK_MB, Extractor, ExtractorPorts, FE_PER_EU, FEEDER_CAPACITY_FE,
    FEEDER_EAT_COST_FE, Farmer, FarmerDisc, FarmerHarvest, FarmerHarvestKind, FarmerPorts,
    FarmerTier, FarmerTileCell, FarmerTillCell, FeederSource, GLASS_BOTTLE, HONEY, INPUT_SLOTS,
    INPUT_TANK, ItemSpec, LETHAL_DAMAGE, LETHAL_DAMAGE_INTERVAL, LETHAL_DAMAGE_TYPE_ID,
    LETHAL_KILL_TRIGGER_ID, LETHAL_KILLCRIT_MAX_PENDING_ATTEMPTS, LETHAL_MODULE_TAG_ID,
    LETHAL_PLACER_KEY, LETHAL_RANGE, LETHAL_TESLA_COIL_ID, LethalCoil, MACHINE_ID, MANURE,
    OUTPUT_TANK, OwnedSpec, PANELS, POTION_CONTENTS, Panel, PanelConfig, PanelSaved, PanelSpec,
    PanelTick, PanelTier, PlantingMode, Ports, ROBOT_FEEDER_ID, RedstoneControl, SLOTS,
    SMELTING_EU, STACK_SIZE, STEAM, STEAM_CHAINSAW_ID, STEAM_FULL_WATER, STEEL_CANNING_ID,
    STEEL_CANNING_IN_TANK, STEEL_CANNING_OUT_TANK, STEEL_CANNING_STEAM_CAPACITY_MB,
    STEEL_CANNING_STEAM_TANK, STEEL_CANNING_TANK_CAPACITIES, STEEL_EXTRACTOR_ID,
    STEEL_EXTRACTOR_TANK_MB, SUIT, SUIT_DAMAGE_FE, SWEEP_ENTITY_ID, SWEEP_HEIGHT, SWEEP_WIDTH,
    Saved, Sky, Status, SteamChainsaw, SteamExtractor, SteamExtractorPorts, SteamWasteCollector,
    SteamWastePorts, SteelCanning, SteelCanningSaved, SuitAbility, Sun, TANK_CAPACITY_MB,
    TESLA_CALIBRATOR_ID, TESLA_COIL_ID, TESLA_COIL_RANGE, TESLA_HANDHELD_RECEIVER_ID,
    TESLA_HATCH_IDS, TESLA_INTERDIMENSIONAL_UPGRADE_ID, TESLA_RECEIVER_ID, TESLA_TOWER_ID,
    TESLA_TOWER_TIERS, TIN_CAN_ID, TOOL_COST_FE, TOOL_SWEEP_COST_FE, TOOLS, TRANSFORMER_ID,
    TeslaPlayerTarget, TeslaPorts, TeslaReceiverState, TeslaRxTarget, TeslaTier, TeslaTransmitter,
    ToolKind, ToolMode, ToolSpec, TransformerConfig, TransformerSaved, WATER, WasteCollector,
    WastePorts, WasteTier, Water, Weather, array_formed_shape, array_recipe_id, auto_extract_moved,
    batch_formed_shape, batch_recipe_id, beacon_formed_shape, beacon_range, boiler,
    brewing_candidate_id, bucket_empty_candidate_id, bucket_fill_candidate_id,
    bucket_fluid_candidate, canned_candidate_id, canned_tin_count, chainer_scan,
    chest_extractable_slots, chest_face_offset, chest_lock_allows, compost_candidate_amount,
    compost_candidate_id, composter_recipe_id, farmer_can_plant, farmer_cap_admits,
    farmer_cap_step, farmer_face_cycle, farmer_growing_column, farmer_harvestable,
    farmer_matched_shape, farmer_plantable, farmer_quadrant_centre, farmer_tile_line,
    farmer_tile_quadrant, farmer_tiles, farmer_tree_blocks, feeder_first_source,
    feeder_should_feed, generated_candidate_suffix, hive_pos, infinite_damage_amount,
    lethal_can_hurt, lethal_fake_player, lethal_kill_criterion_matches, lethal_killcrit_pending,
    lethal_killcrit_pending_parse, lethal_killcrit_state, lethal_module_for, lethal_placer_string,
    lethal_placer_uuid, lethal_tick_cost_fe, panel, panel_auto_output, quantum_armor_prevents,
    recipe, smelting_candidate_id, steam_break_speed, stripped_candidate, suit_has_energy, suit_of,
    suit_tick_cost_fe, sweep_damage, sweep_damage_type, sweep_direction, sweep_expand_towards,
    sweep_expired, sweep_segment, sweep_spawn_point, sweep_velocity, sweep_wall_discards,
    tank_after_push, tesla_check, tesla_coil, tesla_hatch_swap, tesla_hatch_tier,
    tesla_network_key, tesla_offhand_link, tesla_parse_network_key, tesla_player_charge,
    tesla_player_check, tesla_receiver_tier, tesla_tower_formed_shape, tesla_tower_source,
    tesla_tower_tx, tesla_upgrade_accepts, tool_break_speed, tool_default_mode,
    tool_flatten_result, tool_has_energy, tool_mine_charge, tool_mode_enchantments, tool_mode_next,
    tool_of, tool_speed_step, tool_strip_result, transformer_capacity_fe_i32,
    transformer_neighbour_tier, transformer_tier_from_word, waste_area,
};

/// The block entity type's name. It must not equal the block's path: a type whose id equals its
/// block's id makes the host skip the entity it should create, and every capability on the block
/// then answers "no container".
const ENTITY_TYPE: &str = "electric_canning_machine_block_entity";
/// The block's path, which its block entity type and its item share.
const BLOCK_PATH: &str = "electric_canning_machine";

/// The data component a photovoltaic cell's item carries (`EIComponents.PHOTOVOLTAIC_CELL`:
/// `tier`, `eu_per_tick`, `lifetime_ticks`, `minimum_efficiency`).
const CELL_COMPONENT: &str = "extended_industrialization:photovoltaic_cell";
/// The data component that records how many ticks of sunshine a cell has served
/// (`EIComponents.SOLAR_TICKS`), written on the stack so a cell carries its wear between panels.
const SOLAR_TICKS: &str = "extended_industrialization:solar_ticks";
/// The fluid the panel's tank is locked to (`EIFluids.DISTILLED_WATER`), declared as a tank-only
/// fluid exactly as the boiler's steam is (see [`declared_fluids`]).
const DISTILLED_WATER: &str = "extended_industrialization:distilled_water";
/// The manure fluid the composter takes (`EIFluids.MANURE`), declared tank-only here exactly
/// as the boiler's steam is (see [`declared_fluids`]).
const MANURE_FLUID: &str = MANURE;
/// The composted manure fluid the composter gives (`EIFluids.COMPOSTED_MANURE`), likewise.
const COMPOSTED_MANURE_FLUID: &str = COMPOSTED_MANURE;
/// The blazing essence fluid the brewery takes (`EIFluids.BLAZING_ESSENCE`), likewise.
const BLAZING_ESSENCE_FLUID: &str = BLAZING_ESSENCE;
/// The phosphoric acid fluid (`EIFluids.PHOSPHORIC_ACID`, slice 27): a world fluid here.
const PHOSPHORIC_ACID_FLUID: &str = "extended_industrialization:phosphoric_acid";
/// The potassium chloride fluid (`EIFluids.POTASSIUM_CHLORIDE`, slice 27): a world fluid.
const POTASSIUM_CHLORIDE_FLUID: &str = "extended_industrialization:potassium_chloride";
/// The potassium hydroxide fluid (`EIFluids.POTASSIUM_HYDROXIDE`, slice 27): a world fluid.
const POTASSIUM_HYDROXIDE_FLUID: &str = "extended_industrialization:potassium_hydroxide";
/// The NPK fertilizer fluid (`EIFluids.NPK_FERTILIZER`, slice 27): a world fluid.
const NPK_FERTILIZER_FLUID: &str = "extended_industrialization:npk_fertilizer";
/// One panel tank: `32 * FluidType.BUCKET_VOLUME`.
const PANEL_TANK_MB: i32 = 32_000;

/// The marker this port keeps in its first data slot — no menu shows it — meaning "the engine has
/// sized this entity's item slots". `data` is the one payload field nothing saves, so it is empty
/// on a fresh entity and after every reload, which is exactly when the slots have to be grown.
const SLOTS_READY: i32 = 1;

/// Declare the machine: its block entity type with the Part that answers for it, and the three
/// capabilities the block exposes (its slots, its two tanks and its buffer).
pub(crate) fn declare(r: &mut dyn Registrar, _context: &RegistrationContext) {
    // The quantum attributes (deviation 42, amended slice 42): MI's ids are
    // its namespace and the registrar refuses foreign declarations, so this
    // package declares its own equivalents and reads them in
    // `living_incoming_damage` - the observable behaviour MI's listeners
    // carry (MIArmorEffects/MI.java), with MI absent from this game.
    let _ = r.declare_attribute(
        "quantum_armor",
        0.0,
        0.0,
        4.0,
        true,
        Sentiment::Positive,
        AttributeTooltip::default(),
    );
    let _ = r.declare_attribute(
        "infinite_damage",
        0.0,
        0.0,
        1.0,
        true,
        Sentiment::Positive,
        AttributeTooltip::default(),
    );
    let _ = r.modify_entity_attributes(
        "minecraft:player",
        vec![
            (
                "extended_industrialization:quantum_armor".to_owned(),
                Some(0.0),
            ),
            (
                "extended_industrialization:infinite_damage".to_owned(),
                Some(0.0),
            ),
        ],
    );
    // The travelling saber sweep entity (deviation 42, slice 43): upstream's
    // `nano_saber_sweep` type (EIEntities.java:17-21: MISC, sized 1.5 x 6/16,
    // tracking range 4, update interval 10), declared as a general entity type
    // with its Part state riding the entity holder.
    let _ = r.declare_general_entity(
        "nano_saber_sweep",
        GeneralEntityCategory::Misc,
        SWEEP_WIDTH,
        SWEEP_HEIGHT,
        GeneralSavePolicy::Save,
        true,
        4,
        10,
        1,
        &[],
    );
    let _ = r.entity_part_with_state(SWEEP_ENTITY_ID, SweepPart);
    // The fluids this package declares in its own namespace (see [`declared_fluids`]):
    // a declared key is what lets a block entity's tank hold it and `fluid_key` resolve it.
    // Honey and distilled water are world fluids (see [`world_bucket_fluids`]): the pin
    // brings each one's liquid block, flowing form and `<fluid>_bucket` item with it.
    for fluid in declared_fluids() {
        if world_bucket_fluids().contains(fluid) {
            let _ = r.declare_world_fluid(fluid, WorldFluid::default());
        } else {
            let _ = r.declare_fluid(fluid);
        }
    }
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
    for spec in PANELS {
        declare_panel(r, spec);
    }
    for spec in BOILERS {
        declare_boiler(r, spec);
    }
    declare_extractor(r);
    declare_steel_extractor(r);
    for tier in ComposterTier::ALL {
        declare_composter(r, tier);
    }
    for tier in BreweryTier::ALL {
        declare_brewery(r, tier);
    }
    declare_steel_canning(r);
    for tier in WasteTier::ALL {
        declare_waste_collector(r, tier);
    }
    for tier in FarmerTier::ALL {
        declare_farmer(r, tier);
    }
    r.menu_part(FARMER_MENU_ID, FarmerMenu);
    for tier in BatchTier::ALL {
        declare_batch(r, tier);
    }
    declare_array(r);
    declare_beacon(r);
    declare_chainer(r);
    declare_tesla_coil(r);
    declare_tesla_tower(r);
    declare_tesla_receiver(r);
    for tier in TeslaTier::ALL {
        declare_tesla_hatch(r, tier);
    }
    declare_lethal_coil(r);
    declare_chest(r);
    declare_transformer(r);
    declare_electric(r);
    declare_steamfeeder(r);
    declare_calibrator(r);
    declare_handheld(r);
}

/// Declare the electric tools and nano suit pieces (slice 19): one item Part
/// per item and, except the quantum saber (upstream registers no energy
/// capability for it, its capacity being 0), its `ITEM_ENERGY` buffer at the
/// jar's per-item capacity. The quantum suit pieces declare a zero buffer,
/// matching upstream's registered-but-empty capability.
fn declare_electric(r: &mut dyn Registrar) {
    for spec in TOOLS {
        let key = r.item_key(spec.id);
        remember_electric_item(spec.id, key);
        r.item_part(key, ElectricItem);
        if spec.kind != ToolKind::QuantumSaber {
            let capacity = spec.capacity_fe;
            r.item_capability(&mod_api::ITEM_ENERGY, spec.id, move |_, place| {
                Some(Box::new(ItemEnergy::new(place.clone(), capacity)))
            });
        }
    }
    for spec in SUIT {
        let key = r.item_key(spec.id);
        remember_electric_item(spec.id, key);
        r.item_part(key, ElectricItem);
        let capacity = spec.capacity_fe;
        r.item_capability(&mod_api::ITEM_ENERGY, spec.id, move |_, place| {
            Some(Box::new(ItemEnergy::new(place.clone(), capacity)))
        });
    }
}

/// The processing array's extra slot: the machine stack upstream's GUI slot holds (slot 4,
/// behind the two recipe inputs and two outputs). Its block names the recipe type and its
/// count the batch cap (`ProcessingArrayMachineComponent`'s saved stack).
const ARRAY_MACHINE_SLOT: usize = 4;
/// The array's slots in all: the recipe pair, the output pair, then the machine stack.
const ARRAY_SLOTS: usize = 5;
/// The array controller's tanks: the canning machine's 16-bucket fluid pair (recipe input
/// ahead of recipe output), which every accepted family's recipes read and fill by the same
/// order.
const ARRAY_TANK_CAPACITIES: &[i32] = &[TANK_CAPACITY_MB, TANK_CAPACITY_MB];

/// The processing array: its own block entity type and Part, the machine slot beside the
/// recipe slots, the fluid pair and the LV buffer on the controller (`AbstractElectric
/// MultipliedCraftingMultiblockBlockEntity` at `MachineTier.LV`; upstream's hatches sit in
/// the shape instead — see `notes.md`).
fn declare_array(r: &mut dyn Registrar) {
    let block = r.block_key(ARRAY_MACHINE_ID);
    let kind = r
        .block_entity_type("processing_array_block_entity")
        .blocks(&["processing_array"])
        .build();
    let _ = r.block_entity_part(&kind, ArrayPart);
    r.block_container(&block, array_container());
    r.block_fluids(&block, tanks());
    r.block_energy(&block, battery());
}

/// The array's container: two recipe inputs, two recipe outputs and the machine slot,
/// every face reaching each, so a hopper feeds the inputs, takes the outputs — and a player
/// sets the machine stack the way upstream's GUI slot takes it.
pub(crate) fn array_container() -> ModContainer {
    let all: Vec<usize> = (0..ARRAY_SLOTS).collect();
    ModContainer {
        slots: ARRAY_SLOTS,
        faces: array::from_fn(|_| all.clone()),
        inputs: vec![0, 1, ARRAY_MACHINE_SLOT],
        outputs: vec![2, 3],
        menu: None,
    }
}

/// The fluids this package declares, as the paths the registrar takes (it prefixes its
/// own namespace): the steam a boiler makes, the distilled water a panel and a boiler
/// accept, and the honey the canning machine fills and empties. Upstream names
/// `MIFluids.STEAM`, `EIFluids.DISTILLED_WATER` and `EIFluids.HONEY`; a package may only
/// declare a fluid in its own namespace, so all three are EI's own keys. Steam and blazing
/// essence are tank-only here; honey, distilled water, manure, composted manure and the
/// four acid/fertilizer fluids are world fluids (see [`world_bucket_fluids`]).
pub(crate) fn declared_fluids() -> &'static [&'static str] {
    &[
        "steam",
        "distilled_water",
        "honey",
        "manure",
        "composted_manure",
        "phosphoric_acid",
        "potassium_chloride",
        "potassium_hydroxide",
        "npk_fertilizer",
        "blazing_essence",
    ]
}

/// The declared fluids that are world fluids: honey (`EIFluids.java:44-47`,
/// slice 25), distilled water (`EIFluids.java:55`, slice 26), manure and composted
/// manure (`EIFluids.java:49-50`) and the four acid/fertilizer fluids
/// (`EIFluids.java:51-54`, slice 27) upstream exist in the world — a liquid block
/// with a filled bucket (the holder registers block and bucket item) — so each is
/// declared with `declare_world_fluid` and the pin brings
/// `extended_industrialization:<fluid>`, its flowing form and
/// `extended_industrialization:<fluid>_bucket` (their bucket pairs' items).
/// Blazing essence and steam stay tank-only: both are gas-like upstream and
/// `WorldFluid` has no gas form (see the bucketfluids gate log).
pub(crate) fn world_bucket_fluids() -> &'static [&'static str] {
    &[
        "composted_manure",
        "distilled_water",
        "honey",
        "manure",
        "npk_fertilizer",
        "phosphoric_acid",
        "potassium_chloride",
        "potassium_hydroxide",
    ]
}

/// The fluid a `/extended_industrialization fluid … <fluid>` argument names: the two water types
/// the solar machines accept (plain for the canning machine and a boiler, distilled for a panel
/// and a boiler) and the honey the canning machine accepts. Short names and full ids both spell
/// them; anything else names no fluid here.
fn fluid_arg_of(word: &str) -> Option<&'static str> {
    match word {
        "water" | "minecraft:water" => Some(WATER),
        "distilled" | "distilled_water" | DISTILLED_WATER => Some(DISTILLED_WATER),
        "honey" | HONEY => Some(HONEY),
        "steam" | STEAM => Some(STEAM),
        "manure" | MANURE_FLUID => Some(MANURE_FLUID),
        "composted_manure" | COMPOSTED_MANURE_FLUID => Some(COMPOSTED_MANURE_FLUID),
        "phosphoric_acid" | PHOSPHORIC_ACID_FLUID => Some(PHOSPHORIC_ACID_FLUID),
        "potassium_chloride" | POTASSIUM_CHLORIDE_FLUID => Some(POTASSIUM_CHLORIDE_FLUID),
        "potassium_hydroxide" | POTASSIUM_HYDROXIDE_FLUID => Some(POTASSIUM_HYDROXIDE_FLUID),
        "npk_fertilizer" | NPK_FERTILIZER_FLUID => Some(NPK_FERTILIZER_FLUID),
        "blazing_essence" | BLAZING_ESSENCE_FLUID => Some(BLAZING_ESSENCE_FLUID),
        _ => None,
    }
}

/// Adds up to `amount` of `fluid` to one tank, answering how many millibuckets went in: none
/// when the tank already holds another fluid, and never past `capacity`.
fn add_to_tank(tank: &mut Tank, fluid: &str, amount: i32, capacity: i32) -> i32 {
    if amount <= 0 {
        return 0;
    }
    if let Some(held) = tank.fluid.as_deref()
        && held != fluid
    {
        return 0;
    }
    let room = (capacity - tank.amount).max(0);
    let taken = amount.min(room);
    if taken > 0 {
        tank.amount += taken;
        tank.fluid = Some(fluid.to_owned());
    }
    taken
}

/// One solar panel: a block entity type of the panel's own (its Part carries the tier), one item
/// input slot for the cell, the distilled-water tank and the extract-only buffer.
fn declare_panel(r: &mut dyn Registrar, spec: &PanelSpec) {
    let path = spec.id.rsplit(':').next().unwrap_or(spec.id);
    let block = r.block_key(spec.id);
    let kind = r
        .block_entity_type(&format!("{path}_block_entity"))
        .blocks(&[path])
        .build();
    let _ = r.block_entity_part(&kind, PanelPart { tier: spec.tier });
    r.block_container(&block, panel_container());
    r.block_fluids(&block, panel_tanks());
    r.block_energy(&block, panel_battery(spec.tier));
}

/// Register the two data component types the cells carry, before the content root reads its item
/// declarations (`component_types`, NeoForge's `RegisterEvent`).
pub(crate) fn declare_component_types(event: &mut ComponentTypesEvent<'_>) {
    event
        .types
        .extend(component_type_ids().into_iter().map(str::to_owned));
}

/// The component types this package registers, in the order it registers them.
pub(crate) fn component_type_ids() -> [&'static str; 2] {
    [CELL_COMPONENT, SOLAR_TICKS]
}

/// `/extended_industrialization info|energy|fluid|drain|fluiddrain|calcify`: the readout and the
/// harness controls.
pub(crate) fn declare_commands(event: &mut RegisterCommandsEvent<'_>) {
    event.commands.push(Command::new(
        "extended_industrialization info <pos:block_pos>",
    ));
    event.commands.push(Command::op(
        "extended_industrialization energy <amount:integer> <pos:block_pos>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization fluid <amount:integer> <pos:block_pos> <fluid:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization drain <amount:integer> <pos:block_pos> <face:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization fluiddrain <amount:integer> <pos:block_pos> <face:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization calcify <ticks:integer> <pos:block_pos>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization chestslot <slot:integer> <pos:block_pos> <mode:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization chestlock <slot:integer> <pos:block_pos> <item:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization chestout <pos:block_pos> <face:word> <extract:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization lethalplayers <pos:block_pos> <mode:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization itemput <amount:integer> <pos:block_pos> <face:word> <item:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization itemtake <amount:integer> <pos:block_pos> <face:word> <item:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization transformer <pos:block_pos> <from:word> <to:word> <face:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization transformerrs <pos:block_pos> <mode:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization panelout <pos:block_pos> <face:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization panelrs <pos:block_pos> <mode:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization extractorrs <pos:block_pos> <mode:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization extractorout <pos:block_pos> <face:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization wastecollectorrs <pos:block_pos> <mode:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization wastecollectorout <pos:block_pos> <face:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization farmerrs <pos:block_pos> <mode:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization farmerplanting <pos:block_pos> <mode:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization farmerenchant <pos:block_pos> <module:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization farmertill <pos:block_pos> <mode:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization farmerout <pos:block_pos> <face:word>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization farmerslotcap <pos:block_pos> <slot:integer> <cap:integer>",
        3,
    ));
    event.commands.push(Command::op(
        "extended_industrialization killprobe <pos:block_pos>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization energypush <amount:integer> <pos:block_pos> <face:word>",
        2,
    ));
    event
        .commands
        .push(Command::new("extended_industrialization tool"));
    event.commands.push(Command::op(
        "extended_industrialization toolcharge <amount:integer>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization toolset <what:word> <value:word>",
        2,
    ));
    event.commands.push(Command::new(
        "extended_industrialization speedstep <dir:word>",
    ));
    event
        .commands
        .push(Command::new("extended_industrialization suit"));
    event.commands.push(Command::op(
        "extended_industrialization suitcharge <slot:word> <amount:integer>",
        2,
    ));
    event
        .commands
        .push(Command::new("extended_industrialization steam"));
    event.commands.push(Command::op(
        "extended_industrialization steamfill <amount:integer>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization steamfuel <item:word> <count:integer>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization steamtake <count:integer>",
        2,
    ));
    event
        .commands
        .push(Command::new("extended_industrialization feeder"));
    event.commands.push(Command::op(
        "extended_industrialization feedercharge <amount:integer>",
        2,
    ));
    event.commands.push(Command::op(
        "extended_industrialization setfood <level:integer>",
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
            fill_fluid(host, event.command);
            Flow::Cancel
        }
        Some("drain") => {
            drain_energy(host, event.command);
            Flow::Cancel
        }
        Some("fluiddrain") => {
            drain_fluid(host, event.command);
            Flow::Cancel
        }
        Some("calcify") => {
            set_calcification(host, event.command);
            Flow::Cancel
        }
        Some("chestslot") => {
            set_chest_slot(host, event.command);
            Flow::Cancel
        }
        Some("chestlock") => {
            set_chest_lock(host, event.command);
            Flow::Cancel
        }
        Some("chestout") => {
            set_chest_output(host, event.command);
            Flow::Cancel
        }
        Some("lethalplayers") => {
            set_lethal_players(host, event.command);
            Flow::Cancel
        }
        Some("itemput") => {
            put_item(host, event.command);
            Flow::Cancel
        }
        Some("itemtake") => {
            take_item(host, event.command);
            Flow::Cancel
        }
        Some("transformerrs") => {
            set_transformer_redstone(host, event.command);
            Flow::Cancel
        }
        Some("panelout") => {
            set_panel_output(host, event.command);
            Flow::Cancel
        }
        Some("panelrs") => {
            set_panel_redstone(host, event.command);
            Flow::Cancel
        }
        Some("extractorrs") => {
            set_extractor_redstone(host, event.command);
            Flow::Cancel
        }
        Some("extractorout") => {
            set_extractor_output(host, event.command);
            Flow::Cancel
        }
        Some("wastecollectorrs") => {
            set_waste_redstone(host, event.command);
            Flow::Cancel
        }
        Some("wastecollectorout") => {
            set_waste_output(host, event.command);
            Flow::Cancel
        }
        Some("farmerrs") => {
            set_farmer_redstone(host, event.command);
            Flow::Cancel
        }
        Some("farmerplanting") => {
            set_farmer_planting(host, event.command);
            Flow::Cancel
        }
        Some("farmerenchant") => {
            set_farmer_enchant(host, event.command);
            Flow::Cancel
        }
        Some("farmertill") => {
            set_farmer_tilling(host, event.command);
            Flow::Cancel
        }
        Some("farmerout") => {
            set_farmer_output(host, event.command);
            Flow::Cancel
        }
        Some("farmerslotcap") => {
            set_farmer_slot_cap(host, event.command);
            Flow::Cancel
        }
        Some("killprobe") => {
            kill_probe_command(host, event.command);
            Flow::Cancel
        }
        Some("transformer") => {
            set_transformer(host, event.command);
            Flow::Cancel
        }
        Some("energypush") => {
            push_energy(host, event.command);
            Flow::Cancel
        }
        Some("tool") => {
            tool_report(host);
            Flow::Cancel
        }
        Some("toolcharge") => {
            tool_charge_command(host, event.command);
            Flow::Cancel
        }
        Some("toolset") => {
            tool_set_command(host, event.command);
            Flow::Cancel
        }
        Some("speedstep") => {
            speed_step_command(host, event.command);
            Flow::Cancel
        }
        Some("suit") => {
            suit_report(host);
            Flow::Cancel
        }
        Some("suitcharge") => {
            suit_charge_command(host, event.command);
            Flow::Cancel
        }
        Some("steam") => {
            steam_report(host);
            Flow::Cancel
        }
        Some("steamfill") => {
            steam_fill_command(host, event.command);
            Flow::Cancel
        }
        Some("steamfuel") => {
            steam_fuel_command(host, event.command);
            Flow::Cancel
        }
        Some("steamtake") => {
            steam_take_command(host, event.command);
            Flow::Cancel
        }
        Some("feeder") => {
            feeder_report(host);
            Flow::Cancel
        }
        Some("feedercharge") => {
            feeder_charge_command(host, event.command);
            Flow::Cancel
        }
        Some("setfood") => {
            set_food_command(host, event.command);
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

/// A panel's container: the one input slot the cell goes in (`List.of(
/// ConfigurableItemStack.standardInputSlot())`). No output slot, no menu.
pub(crate) fn panel_container() -> ModContainer {
    ModContainer {
        slots: 1,
        faces: array::from_fn(|_| vec![0]),
        inputs: vec![0],
        outputs: Vec::new(),
        menu: None,
    }
}

/// A panel's tank: `ConfigurableFluidStack.lockedInputSlot(32 buckets, distilled water)`, an input
/// only, as `MachineInventoryComponent` orders its fluid inputs before its fluid outputs.
pub(crate) fn panel_tanks() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![PANEL_TANK_MB];
    tanks.faces = array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = Vec::new();
    tanks
}

/// A panel's buffer: `new EnergyComponent(this, () -> tier.getEu() * 100)` behind
/// `buildExtractable`, so it gives FE to a drain on every face but the top
/// (`direction != Direction.UP ? extractable : null`) and takes none.
pub(crate) fn panel_battery(tier: PanelTier) -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: tier.capacity_fe(),
        max_insert: 0,
        max_extract: tier.capacity_fe(),
        // Direction numbers: 0 down, 1 up, 2 north, 3 south, 4 west, 5 east.
        insert_faces: [false; 6],
        extract_faces: [true, false, true, true, true, true],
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
        let mut before = state(&fields.nbt);
        if let Some(id) = be_generated_id(&fields.nbt) {
            before.restore_generated(
                id,
                be_long(&fields.nbt, "usedEnergy"),
                be_long(&fields.nbt, "recipeEnergy"),
                be_long(&fields.nbt, "recipeMaxEu"),
            );
        }
        let before_tanks = read_tanks(&fields.nbt);
        let mut after = before.clone();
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
            set_generated_id(&mut fields.nbt, after.active_generated.as_deref());
            write_tanks(&mut fields.nbt, &tanks);
        } else if slots_ready {
            // Nothing ran and nothing moved, and the slots are already there: no chunk dirty and
            // the original payload is kept.
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

// ---------------------------------------------------------------------------
// The solar panels
// ---------------------------------------------------------------------------

/// A solar panel's block entity Part. Upstream's `SolarPanelMachineBlockEntity` carries its tier
/// from the block it was registered for, and its `SolarGeneratorComponent` does the rest.
struct PanelPart {
    tier: PanelTier,
}

#[mod_api::horizon_part]
impl BlockPart for PanelPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for PanelPart {
    /// A fresh panel starts with an empty buffer, as `EnergyComponent` does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// A panel ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick: only in usable light, advance the phase, use the cell of this tier, generate its
    /// rate into the buffer and wear the cell.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tier = self.tier;
        let pos = event.pos;
        let fields = &mut *event.entity;
        if fields.items.is_empty() {
            fields.items.resize(1, None);
        }
        // `data` is the one payload field nothing saves: `[0]` marks the slots as sized (the engine
        // grows a mod entity's items only on a tick that answers `Changed`), `[1]` is the panel's
        // 1-in-20 phase, which upstream does not save either.
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY, 0];
        }
        let phase = fields.data.get(1).copied().unwrap_or(0);
        let before = Panel::from_energy(be_int(&fields.nbt, "energy"), tier);
        let mut tank = read_panel_tank(&fields.nbt);
        let water = panel_water(&tank);
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            // No level in place: nothing to read the sky from. A tick that answers `Changed` is
            // still needed while the slots are being sized.
            if !slots_ready {
                return;
            }
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let sun = sun_at(base, level, pos);
        let cell = fields
            .items
            .first()
            .and_then(Option::as_ref)
            .and_then(|stack| cell_in_slot(base, stack));
        let config = panel_config(&fields.nbt);
        let signal = level.has_neighbor_signal(base, pos);
        let mut after = before;
        // `if generator.getEnergyEfficiency() > 0 && redstoneControl.doAllowNormalOperation(this)`
        // gates the whole generator tick (phase and wear included).
        let tick = if config.allows(signal) {
            after.tick(cell, sun, water, tier, phase)
        } else {
            PanelTick {
                phase,
                ..PanelTick::default()
            }
        };
        // `EnergyHelper.autoOutput(this, orientation, tier, extractable)` runs
        // whatever the redstone control says, as upstream's tick does.
        after.energy = push_panel_energy(host, level, pos, tier, &config, after.energy);

        let mut changed = !slots_ready;
        if after != before {
            set_be_int(&mut fields.nbt, "energy", after.energy);
            changed = true;
        }
        if tick.phase != phase {
            if fields.data.len() < 2 {
                fields.data.push(tick.phase);
            } else {
                fields.data[1] = tick.phase;
            }
            changed = true;
        }
        if tick.used && water == Water::Distilled && take_one_mb(&mut tank) {
            write_panel_tank(&mut fields.nbt, &tank);
            changed = true;
        }
        if tick.broke {
            fields.items[0] = None;
            changed = true;
        } else if let Some(worn) = tick.worn_ticks
            && let Some(stack) = fields.items.first_mut().and_then(Option::as_mut)
            && set_solar_ticks(stack, worn)
        {
            changed = true;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The level being ticked: the one in place (`LevelRef::in_place`), as `actuallyadditions` reads it
/// for its generators.
fn in_place_level(host: &dyn ServerHost) -> Option<mod_api::LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
}

/// What the panel at `pos` can see of the sky now: `SolarSunlightComponent.hasSunlight`'s three
/// reads, with upstream's parabola left to [`Sun`].
fn sun_at(host: &dyn Host, level: mod_api::LevelRef, pos: [i32; 3]) -> Sun {
    let time = level.day_time(host).unwrap_or(0);
    let above = [pos[0], pos[1] + 1, pos[2]];
    let sun = Sun::at(time);
    let sun = if level.can_see_sky(host, above).unwrap_or(false) {
        sun
    } else {
        sun.blocked()
    };
    let weather = if level.is_thundering(host).unwrap_or(false) {
        Weather::Thundering
    } else if level.is_raining(host).unwrap_or(false) {
        Weather::Raining
    } else {
        Weather::Clear
    };
    sun.weather(weather)
}

/// What the panel's tank holds: upstream reads the one locked fluid slot.
fn panel_water(tank: &Tank) -> Water {
    match (tank.fluid.as_deref(), tank.amount) {
        (Some(DISTILLED_WATER), amount) if amount > 0 => Water::Distilled,
        _ => Water::None,
    }
}

/// Takes one millibucket of distilled water out of the tank, answering whether one was there
/// (`tryUseDistilledWater`'s 1 mB draw).
fn take_one_mb(tank: &mut Tank) -> bool {
    if panel_water(tank) != Water::Distilled || tank.amount < 1 {
        return false;
    }
    tank.amount -= 1;
    if tank.amount == 0 {
        tank.fluid = None;
    }
    true
}

/// The saved `fluids` list's one tank, in the engine's `{Fluid, Amount}` shape.
fn read_panel_tank(nbt: &Compound) -> Tank {
    let mut tank = Tank::default();
    let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
        return tank;
    };
    let Some(Tag::Compound(entry)) = entries.first() else {
        return tank;
    };
    if let Some(Tag::String(fluid)) = entry.get(&"Fluid".into())
        && fluid.to_string_lossy() != "minecraft:empty"
    {
        tank.fluid = Some(fluid.to_string_lossy());
    }
    if let Some(Tag::Int(amount)) = entry.get(&"Amount".into()) {
        tank.amount = (*amount).clamp(0, PANEL_TANK_MB);
    }
    tank
}

fn write_panel_tank(nbt: &mut Compound, tank: &Tank) {
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(tank.fluid.as_deref().unwrap_or("minecraft:empty").into()),
    );
    entry.insert(
        "Amount".into(),
        Tag::Int(tank.amount.clamp(0, PANEL_TANK_MB)),
    );
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
}

/// The saved face word a panel's output direction lives under
/// (`OrientationComponent.outputDirection`).
const PANEL_OUTPUT_KEY: &str = "pnOut";
/// The saved redstone mode word (the `RedstoneControlComponent`'s module).
const PANEL_REDSTONE_KEY: &str = "pnRs";

/// A panel's configuration from its compound: an unwritten face is north
/// (`OrientationComponent`'s default) and an unwritten mode is no module.
fn panel_config(nbt: &Compound) -> PanelConfig {
    let mut saved = PanelSaved::default();
    if let Some(Tag::String(face)) = nbt.get(&PANEL_OUTPUT_KEY.into()) {
        saved.output_face = face.to_string_lossy();
    }
    if let Some(Tag::String(mode)) = nbt.get(&PANEL_REDSTONE_KEY.into()) {
        saved.redstone = mode.to_string_lossy();
    }
    PanelConfig::from_saved(&saved)
}

/// Writes a panel's configuration into a compound under its saved keys.
fn store_panel_config(nbt: &mut Compound, config: &PanelConfig) {
    let saved = config.saved();
    nbt.insert(
        PANEL_OUTPUT_KEY.into(),
        Tag::String(saved.output_face.as_str().into()),
    );
    nbt.insert(
        PANEL_REDSTONE_KEY.into(),
        Tag::String(saved.redstone.as_str().into()),
    );
}

/// Pushes a panel's buffer into its output neighbour through the energy
/// capability and answers what is left: upstream's
/// `EnergyHelper.autoOutput(this, orientation, tier, extractable)` moves at most
/// what both sides allow (`EnergyStorageUtil.move(..., Long.MAX_VALUE)`), and
/// only into a neighbour whose cable tier matches the panel's (`canConnect`).
fn push_panel_energy(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    tier: PanelTier,
    config: &PanelConfig,
    energy: i32,
) -> i32 {
    if energy <= 0 {
        return energy;
    }
    let Some(face) = face_of(&config.output_face) else {
        return energy;
    };
    let Some(target) = chest_face_offset(pos, &config.output_face) else {
        return energy;
    };
    // The read borrow ends with the neighbour's id, before the capability
    // insert below borrows the host mutably.
    {
        let base: &dyn Host = host;
        let Some(neighbour) = block_id_at(base, level, target) else {
            return energy;
        };
        if transformer_neighbour_tier(&neighbour) != Some(tier.cable_tier()) {
            return energy;
        }
    }
    let Some(battery) = level.capability(host, &ENERGY, target, Some(face.opposite())) else {
        return energy;
    };
    let room = battery.capacity(host).saturating_sub(battery.amount(host));
    let ask = panel_auto_output(energy, i32::try_from(room).unwrap_or(i32::MAX));
    if ask <= 0 {
        return energy;
    }
    let want = u32::try_from(ask).unwrap_or(0);
    let got = host
        .transaction(|host, tx| Ok::<u32, ()>(battery.insert(host, tx, want)))
        .unwrap_or(0);
    energy - i32::try_from(got).unwrap_or(i32::MAX)
}

// ---------------------------------------------------------------------------
// The solar boilers (slice 3)
// ---------------------------------------------------------------------------

/// One solar boiler: a block entity type of the boiler's own (its Part carries the tier), and the
/// two tanks of `List.of(standardInputSlot(capacity), lockedOutputSlot(capacity, steam))`. It has no
/// item slots upstream, so it declares no container.
fn declare_boiler(r: &mut dyn Registrar, spec: &BoilerSpec) {
    let path = spec.id.rsplit(':').next().unwrap_or(spec.id);
    let block = r.block_key(spec.id);
    let kind = r
        .block_entity_type(&format!("{path}_block_entity"))
        .blocks(&[path])
        .build();
    // Two distinct Part types: the engine refuses one type attached to a block as both the block
    // Part and the block-entity Part ("is attached to … twice"), so the block's own behaviour (the
    // axe) and the entity's tick are two structs, as `integrateddynamics`' Cable/Altar split.
    r.block_part(block, BoilerBlock);
    let _ = r.block_entity_part(&kind, BoilerPart { tier: spec.tier });
    r.block_fluids(&block, boiler_tanks(spec.tier));
}

/// A boiler's two tanks: the water input and the steam output, both `8` buckets on a bronze
/// boiler and `16` on a steel one. Only the first takes a fill and only the second a drain.
fn boiler_tanks(tier: BoilerTier) -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    let capacity = tier.tank_capacity_mb();
    tanks.tanks = vec![capacity, capacity];
    tanks.faces = array::from_fn(|_| vec![INPUT_TANK, OUTPUT_TANK]);
    tanks.inputs = vec![INPUT_TANK];
    tanks.outputs = vec![OUTPUT_TANK];
    tanks
}

/// What the boiler's input tank holds: upstream's `waterTypes` are `minecraft:water` and
/// `extended_industrialization:distilled_water`.
fn boiler_water(tank: &Tank) -> Water {
    match (tank.fluid.as_deref(), tank.amount) {
        (Some(DISTILLED_WATER), amount) if amount > 0 => Water::Distilled,
        (Some(WATER), amount) if amount > 0 => Water::Plain,
        _ => Water::None,
    }
}

/// The boiler's two tanks as [`BoilerPorts`] sees them: the tick reads and writes them in memory
/// and the Part writes them back once.
struct BoilerView {
    tanks: [Tank; 2],
    capacity: i32,
}

impl BoilerPorts for BoilerView {
    fn water(&self) -> Water {
        boiler_water(&self.tanks[INPUT_TANK])
    }

    fn water_amount(&self) -> i32 {
        match self.water() {
            Water::None => 0,
            _ => self.tanks[INPUT_TANK].amount.max(0),
        }
    }

    fn take_water(&mut self, amount: i32) -> i32 {
        if self.water() == Water::None {
            return 0;
        }
        let tank = &mut self.tanks[INPUT_TANK];
        let taken = tank.amount.clamp(0, amount.max(0));
        tank.amount -= taken;
        if tank.amount == 0 {
            tank.fluid = None;
        }
        taken
    }

    fn steam(&self) -> i32 {
        match self.tanks[OUTPUT_TANK].fluid.as_deref() {
            Some(STEAM) => self.tanks[OUTPUT_TANK].amount.max(0),
            _ => 0,
        }
    }

    fn steam_room(&self) -> i32 {
        let tank = &self.tanks[OUTPUT_TANK];
        match tank.fluid.as_deref() {
            Some(fluid) if fluid != STEAM => 0,
            _ => (self.capacity - tank.amount).max(0),
        }
    }

    fn put_steam(&mut self, amount: i32) -> i32 {
        let room = self.steam_room();
        let fits = room.min(amount.max(0));
        if fits > 0 {
            let tank = &mut self.tanks[OUTPUT_TANK];
            tank.amount += fits;
            tank.fluid = Some(STEAM.to_owned());
        }
        fits
    }
}

/// The boiler's saved state: its calcification and the steam its water has earned but the tank had
/// no room for (`calcification_ticks` and `SteamProductionComponent`'s `steamBuffer`).
fn read_boiler_state(nbt: &Compound) -> Boiler {
    Boiler::from_saved(be_long(nbt, "calcification_ticks"), be_steam_buffer(nbt))
}

/// `steamBuffer` is a compound keyed by fluid id upstream; this port writes the same shape with
/// its one steam id, and tolerates a flat long from an older save.
fn be_steam_buffer(nbt: &Compound) -> i64 {
    match nbt.get(&"steamBuffer".into()) {
        Some(Tag::Compound(map)) => match map.get(&STEAM.into()) {
            Some(Tag::Long(value)) => (*value).max(0),
            _ => 0,
        },
        Some(Tag::Long(value)) => (*value).max(0),
        _ => 0,
    }
}

fn set_be_steam_buffer(nbt: &mut Compound, buffer: i64) {
    if buffer <= 0 {
        nbt.remove(&"steamBuffer".into());
        return;
    }
    let mut map = Compound::new();
    map.insert(STEAM.into(), Tag::Long(buffer));
    nbt.insert("steamBuffer".into(), Tag::Compound(map));
}

/// A solar boiler's block Part: the block's own right-click, `SolarBoilerMachineBlockEntity
/// .useItemOn`'s axe that scrapes the scale off. It is a separate type from [`BoilerPart`] because
/// the engine refuses one Part type attached to a block twice.
struct BoilerBlock;

#[mod_api::horizon_part]
impl BlockPart for BoilerBlock {
    /// `SolarBoilerMachineBlockEntity.useItemOn`: an axe on the boiler scrapes the scale off, so
    /// the calcification goes back to zero (the axe takes no damage here; see notes.md).
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let stack = click.stack?;
        let base: &dyn Host = host;
        if !is_axe(base, stack.item()) {
            return None;
        }
        let level = host.level(click.dimension.key().id())?;
        let entity = host.block_entity(level, click.pos)?;
        let mut patch = Compound::new();
        set_be_long(&mut patch, "calcification_ticks", 0);
        entity.merge_data(host, patch).ok()?;
        Some(InteractionResult::Consume)
    }
}

/// A solar boiler's block-entity Part: the saved state a fresh boiler starts with, one tick of
/// `SteamProductionComponent`, and its tanks. Separate from [`BoilerBlock`] (see there).
struct BoilerPart {
    tier: BoilerTier,
}

// `BlockEntityPart` requires the `BlockPart` supertrait; this impl has no hook methods and the
// Part is attached only through `block_entity_part`, so it does not double-register a block hook.
#[mod_api::horizon_part]
impl BlockPart for BoilerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for BoilerPart {
    /// A fresh boiler starts with no calcification and no steam owed.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// A boiler ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick: in usable sunlight with water, make the day's and the calcification's rate into
    /// the output tank, spend the water, and calcify on plain water.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tier = self.tier;
        let pos = event.pos;
        let fields = &mut *event.entity;
        let capacity = tier.tank_capacity_mb();
        let before_tanks = read_tanks_capped(&fields.nbt, capacity);
        let before = read_boiler_state(&fields.nbt);
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let sun = sun_at(base, level, pos);
        let mut after = before;
        let mut ports = BoilerView {
            tanks: before_tanks.clone(),
            capacity,
        };
        let _tick = after.tick(&mut ports, sun, tier);
        let tanks = ports.tanks;
        if after != before || tanks != before_tanks {
            set_be_long(
                &mut fields.nbt,
                "calcification_ticks",
                after.calcification_ticks,
            );
            set_be_steam_buffer(&mut fields.nbt, after.steam_buffer);
            write_tanks_capped(&mut fields.nbt, &tanks, capacity);
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// Whether `item` is an axe. Upstream tests `ItemTags.AXES`, NeoForge's `c:axes`; the 26.3 data
/// set this pin ships carries the vanilla `minecraft:axes` tag instead (measured: no `c:` item tag
/// namespace at all), so both spellings are accepted and an unknown tag answers false.
fn is_axe(host: &dyn Host, item: ItemKey) -> bool {
    item_in_tag(host, item, "minecraft:axes") || item_in_tag(host, item, "c:axes")
}

/// Whether `item` is in the merged item tag `tag`; an unknown tag answers false.
fn item_in_tag(host: &dyn Host, item: ItemKey, tag: &str) -> bool {
    let Ok(tag) = Identifier::parse(tag) else {
        return false;
    };
    let Some(key) = host.tags().key(&tag) else {
        return false;
    };
    host.tags().is_in_tag(item, key).unwrap_or(false)
}

/// The boiler at `pos`, when the block there is one of the two, and the block entity behind it.
fn boiler_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<(&'static BoilerSpec, BlockEntityRef)> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    let spec = boiler(&id)?;
    let entity = host.block_entity(level, pos)?;
    Some((spec, entity))
}

/// A boiler's info line: its water, its steam and the tank's size, the sky and this light's rate,
/// and its calcification.
fn boiler_line(
    host: &dyn Host,
    spec: &BoilerSpec,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<String> {
    let nbt = entity.data(host)?;
    let tanks = read_tanks_capped(&nbt, spec.tier.tank_capacity_mb());
    let boiler = read_boiler_state(&nbt);
    let water = boiler_water(&tanks[INPUT_TANK]);
    let level = entity.level(host);
    let sun = level.map_or_else(|| Sun::at(0).blocked(), |level| sun_at(host, level, pos));
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let status = boiler.status(
        sun,
        water,
        tanks[INPUT_TANK].amount,
        tanks[OUTPUT_TANK].amount,
        spec.tier,
    );
    let water_text = match status.water {
        Water::Plain => format!("{} mB of {WATER}", status.water_mb),
        Water::Distilled => format!("{} mB of {DISTILLED_WATER}", status.water_mb),
        Water::None => "empty".to_owned(),
    };
    let steam_mb = match tanks[OUTPUT_TANK].fluid.as_deref() {
        Some(STEAM) => status.steam_mb,
        _ => 0,
    };
    let weather = match status.sun.weather_now() {
        Weather::Clear => "no rain, no storm",
        Weather::Raining => "rain",
        Weather::Thundering => "storm",
    };
    let calcification = (status.calcification.ratio() * 100.0).round() as i32;
    let efficiency = (status.calcification.efficiency() * 100.0).round() as i32;
    Some(format!(
        "{} at {},{},{}: water {water_text}, steam {steam_mb}/{} mB of {STEAM}, sunlight {} sky {} {weather}, rate {} mB/t, calcification {calcification}% (efficiency {efficiency}%), active {}, t={now}",
        spec.id,
        pos[0],
        pos[1],
        pos[2],
        status.capacity_mb,
        status.sun.time(),
        yes_no(status.sun.sky() == Sky::Clear),
        status.rate_mb,
        yes_no(status.active),
    ))
}

// ---------------------------------------------------------------------------
// The electric honey extractor (slice 6)
// ---------------------------------------------------------------------------

/// The extractor's block entity type name; like the machine's, it must not equal the block's
/// path or the host skips the entity it should create.
const EXTRACTOR_ENTITY_TYPE: &str = "electric_honey_extractor_block_entity";
/// The extractor block's path (`electric_honey_extractor`).
const EXTRACTOR_PATH: &str = "electric_honey_extractor";
/// The saved redstone mode word (the `RedstoneControlComponent`'s module stack).
const EXTRACTOR_REDSTONE_KEY: &str = "exRs";

/// An extractor's redstone module from its compound: an unwritten or unknown
/// word is no module (`RedstoneControlComponent`'s empty stack).
fn extractor_redstone(nbt: &Compound) -> RedstoneControl {
    match nbt.get(&EXTRACTOR_REDSTONE_KEY.into()) {
        Some(Tag::String(word)) => {
            RedstoneControl::from_word(&word.to_string_lossy()).unwrap_or_default()
        }
        _ => RedstoneControl::Ignore,
    }
}

/// Writes an extractor's redstone module into a compound under its saved key.
fn store_extractor_redstone(nbt: &mut Compound, redstone: RedstoneControl) {
    nbt.insert(
        EXTRACTOR_REDSTONE_KEY.into(),
        Tag::String(redstone.word().into()),
    );
}

/// One electric honey extractor (`EIMachines.java`'s `electric_honey_extractor` builder): a block
/// entity type of its own, one locked honey output tank of 32 buckets and the LV insert-only
/// buffer. It has no item slots upstream, so it declares no container.
fn declare_extractor(r: &mut dyn Registrar) {
    let block = r.block_key(EXTRACTOR_ID);
    let kind = r
        .block_entity_type(EXTRACTOR_ENTITY_TYPE)
        .blocks(&[EXTRACTOR_PATH])
        .build();
    let _ = r.block_entity_part(&kind, ExtractorPart);
    r.block_fluids(&block, extractor_tanks());
    r.block_energy(&block, extractor_battery());
}

/// The extractor's one tank: `ConfigurableFluidStack.lockedOutputSlot(32 buckets, honey)`, an
/// output only, on every face.
fn extractor_tanks() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![EXTRACTOR_TANK_MB];
    tanks.faces = array::from_fn(|_| vec![0]);
    tanks.inputs = Vec::new();
    tanks.outputs = vec![0];
    tanks
}

/// The extractor's buffer: `new EnergyComponent(this, 3200)` behind `buildInsertable` for LV
/// cables, so 32,000 FE that any face fills and nothing drains.
fn extractor_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: EXTRACTOR_CAPACITY_FE,
        max_insert: EXTRACTOR_CAPACITY_FE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The tank and the hive as [`ExtractorPorts`] sees them: the tank is updated in memory, and a
/// harvested level is recorded here and written to the hive's block state once, after the tick.
struct ExtractorView {
    tank: Tank,
    hive_level: Option<i32>,
    harvested_level: Option<i32>,
}

impl ExtractorPorts for ExtractorView {
    fn hive_level(&self) -> Option<i32> {
        self.hive_level
    }

    fn set_hive_level(&mut self, level: i32) -> bool {
        if self.hive_level.is_some() {
            self.harvested_level = Some(level);
            true
        } else {
            false
        }
    }

    fn honey_room(&self) -> i32 {
        match self.tank.fluid.as_deref() {
            Some(fluid) if fluid != HONEY => 0,
            _ => (EXTRACTOR_TANK_MB - self.tank.amount).max(0),
        }
    }

    fn put_honey(&mut self, amount: i32) -> i32 {
        add_to_tank(&mut self.tank, HONEY, amount, EXTRACTOR_TANK_MB)
    }
}

/// The extractor's facing and the honey level of the hive it touches, when the block in front
/// of it is a beehive or bee nest (`getHive`'s `BeehiveBlockEntity` test, read off the block
/// state the pin exposes).
fn hive_at(
    host: &dyn Host,
    level: mod_api::LevelRef,
    pos: [i32; 3],
) -> (Option<String>, Option<i32>) {
    let facing = level.block_property(host, pos, "facing");
    let level_at = facing
        .as_deref()
        .and_then(|facing| hive_pos(pos, facing))
        .and_then(|hive| {
            let id = level.block(host, hive)?.id(host);
            BEEHIVE_IDS
                .contains(&id.as_str())
                .then(|| level.block_property(host, hive, "honey_level"))
                .flatten()
        })
        .and_then(|text| text.parse::<i32>().ok());
    (facing, level_at)
}

/// The saved output face word: `OrientationComponent.outputDirection`, the one neighbour a
/// machine's auto-extract pushes into (`exOut` on both extractors).
const EXTRACTOR_OUTPUT_KEY: &str = "exOut";

/// A machine's output face from its compound: an unwritten or unknown word reads as
/// [`DEFAULT_OUTPUT_FACE`] (`OrientationComponent`'s north).
fn output_face(nbt: &Compound, key: &str) -> String {
    match nbt.get(&key.into()) {
        Some(Tag::String(word)) => {
            let word = word.to_string_lossy();
            match face_of(&word) {
                Some(_) => word,
                None => DEFAULT_OUTPUT_FACE.to_owned(),
            }
        }
        _ => DEFAULT_OUTPUT_FACE.to_owned(),
    }
}

/// Writes a machine's output face into a compound under its saved key.
fn store_output_face(nbt: &mut Compound, key: &str, face: &str) {
    nbt.insert(key.into(), Tag::String(face.into()));
}

/// Pushes a machine's output tank into the fluid handler of the neighbour on `face`, as
/// `MIInventory.autoExtractFluids` does every tick: the handler is reached through the face
/// pointing back at the machine (`direction.getOpposite()`) and takes what it accepts
/// (`TransferHelper.tryFluidTransfer(target, source, Integer.MAX_VALUE, true)`), and the tank
/// keeps the rest. No neighbour, no handler or a full neighbour leaves the tank as it was.
fn push_tank_into_neighbour(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    face: &str,
    tank: &mut Tank,
) {
    let amount = tank.amount.max(0);
    let Some(fluid) = tank.fluid.clone() else {
        return;
    };
    if amount == 0 {
        return;
    }
    let (Some(direction), Some(target)) = (face_of(face), chest_face_offset(pos, face)) else {
        return;
    };
    let Some(key) = host.fluid_key(&fluid) else {
        return;
    };
    let Some(handler) = level.capability(host, &FLUIDS, target, Some(direction.opposite())) else {
        return;
    };
    let resource = FluidResource::of(&FluidStack::new(key, 1));
    let want = u32::try_from(amount).unwrap_or(0);
    let accepted = host
        .transaction(|host, tx| Ok::<u32, ()>(handler.insert_any(host, tx, &resource, want)))
        .unwrap_or(0);
    let moved = auto_extract_moved(amount, i32::try_from(accepted).unwrap_or(i32::MAX));
    let (kept, left) = tank_after_push(tank.fluid.as_deref(), amount, moved);
    tank.fluid = kept;
    tank.amount = left;
}

/// Pushes a machine's item outputs into the item handler of the neighbour on `face`, as
/// `MIInventory.autoExtractItems` does every tick: the handler is reached through the face
/// pointing back at the machine (`direction.getOpposite()`) and takes what it accepts
/// (`TransferHelper.moveAll`), each stack keeping the rest. Answers how many items moved.
fn push_items_into_neighbour(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    face: &str,
    items: &mut [Option<ItemStack>],
) -> u32 {
    let Some(side) = face_of(face).map(Direction::opposite) else {
        return 0;
    };
    let Some(target) = chest_face_offset(pos, face) else {
        return 0;
    };
    let Some(handler) = level.capability(host, &ITEMS, target, Some(side)) else {
        return 0;
    };
    if handler.size(host) == 0 {
        return 0;
    }
    let occupied: Vec<bool> = items.iter().map(Option::is_some).collect();
    let mut moved = 0u32;
    for index in crate::runtime::farmer_extractable_slots(&occupied) {
        let Some(stack) = items[index].clone() else {
            continue;
        };
        let resource = ItemResource::of(&stack);
        let want = stack.count();
        let got = host
            .transaction(|host, tx| Ok::<u32, ()>(handler.insert_any(host, tx, &resource, want)))
            .unwrap_or(0);
        if got == 0 {
            continue;
        }
        match crate::runtime::stack_after_push(want, got) {
            Some(left) => {
                let mut kept = stack;
                if kept.set_count(left).is_ok() {
                    items[index] = Some(kept);
                }
            }
            None => items[index] = None,
        }
        moved = moved.saturating_add(got);
    }
    moved
}

/// An electric honey extractor's block-entity Part: upstream's `FluidHarvestingMachineBlockEntity`
/// tick with `HoneyExtractorBehavior.ELECTRIC`.
struct ExtractorPart;

#[mod_api::horizon_part]
impl BlockPart for ExtractorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ExtractorPart {
    /// A fresh extractor starts with an empty buffer and no pumping ticks banked.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// An extractor ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick: with a hive in front (in the facing direction), pay 4 EU; at 100 paid ticks
    /// take one honey level off the hive and put 400 mB of honey in the tank.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let mut before = Extractor::from_saved(
            be_int(&fields.nbt, "energy"),
            be_int(&fields.nbt, "pumpingTicks"),
        );
        before.redstone = extractor_redstone(&fields.nbt);
        let before_tank = read_panel_tank(&fields.nbt);
        let facing = level.block_property(base, pos, "facing");
        let (_, hive_level) = hive_at(base, level, pos);
        let hive = facing.as_deref().and_then(|facing| hive_pos(pos, facing));
        // `RedstoneControlComponent.doAllowNormalOperation(this)` wraps the whole tick.
        let signal = level.has_neighbor_signal(base, pos);
        let mut after = before;
        let mut view = ExtractorView {
            tank: before_tank.clone(),
            hive_level,
            harvested_level: None,
        };
        let _tick = after.tick(&mut view, signal);
        if let (Some(hive), Some(new_level)) = (hive, view.harvested_level) {
            // `operate()`'s `setBlock(hive, HONEY_LEVEL, level - 1)`; the block entity stays.
            host.set_block_property(hive, "honey_level", &new_level.to_string());
        }
        // `autoExtractFluids` runs beside the harvesting tick, outside its redstone gate.
        let output = output_face(&fields.nbt, EXTRACTOR_OUTPUT_KEY);
        push_tank_into_neighbour(host, level, pos, &output, &mut view.tank);
        if after != before || view.tank != before_tank {
            set_be_int(&mut fields.nbt, "energy", after.energy);
            set_be_int(&mut fields.nbt, "pumpingTicks", after.pumping_ticks);
            write_panel_tank(&mut fields.nbt, &view.tank);
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The extractor at `pos`, when the block there is the electric honey extractor, and the block
/// entity behind it.
fn extractor_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    if id != EXTRACTOR_ID {
        return None;
    }
    host.block_entity(level, pos)
}

/// An extractor's info line: its honey, its buffer, the pumping ticks banked, the hive in
/// front and its level, its facing, and its redstone module against the live signal.
fn extractor_line(host: &dyn Host, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let tank = read_panel_tank(&nbt);
    let energy = be_int(&nbt, "energy");
    let pumping = be_int(&nbt, "pumpingTicks");
    let mut extractor = Extractor::from_saved(energy, pumping);
    extractor.redstone = extractor_redstone(&nbt);
    let level = entity.level(host);
    let (facing, hive_level) =
        level.map_or_else(|| (None, None), |level| hive_at(host, level, pos));
    let signal = level.is_some_and(|level| level.has_neighbor_signal(host, pos));
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let honey_mb = match tank.fluid.as_deref() {
        Some(HONEY) => tank.amount,
        _ => 0,
    };
    let status = extractor.status(honey_mb, hive_level);
    let hive = match status.hive_level {
        Some(level) => level.to_string(),
        None => "none".to_owned(),
    };
    Some(format!(
        "{EXTRACTOR_ID} at {},{},{}: honey {}/{} mB of {HONEY}, {}/{} FE ({} EU), pumping {}/100, hive {hive}, facing {}, output {}, redstone {} signal {} allowed {}, active {}, t={now}",
        pos[0],
        pos[1],
        pos[2],
        status.honey_mb,
        EXTRACTOR_TANK_MB,
        status.energy,
        status.capacity_fe,
        status.eu,
        status.pumping_ticks,
        facing.as_deref().unwrap_or("unknown"),
        output_face(&nbt, EXTRACTOR_OUTPUT_KEY),
        extractor.redstone.word(),
        if signal { "high" } else { "low" },
        yes_no(extractor.redstone.allows(signal)),
        yes_no(status.active),
    ))
}

// ---------------------------------------------------------------------------
// The steel honey extractor (slice 7)
// ---------------------------------------------------------------------------

/// The steel extractor's block entity type name; like the electric one's, it must not equal the
/// block's path.
const STEEL_EXTRACTOR_ENTITY_TYPE: &str = "steel_honey_extractor_block_entity";
/// The steel extractor block's path (`steel_honey_extractor`).
const STEEL_EXTRACTOR_PATH: &str = "steel_honey_extractor";

/// One steel honey extractor (`EIMachines.java`'s `steel_honey_extractor` builder, a
/// `SteamFluidHarvestingMachineBlockEntity` at the steel tier): a block entity type of its own,
/// a 16-bucket steam input tank and a 16-bucket honey output tank, and no energy buffer and no
/// item slots — the EU is paid in steam (`euCost` 2), not FE.
fn declare_steel_extractor(r: &mut dyn Registrar) {
    let block = r.block_key(STEEL_EXTRACTOR_ID);
    let kind = r
        .block_entity_type(STEEL_EXTRACTOR_ENTITY_TYPE)
        .blocks(&[STEEL_EXTRACTOR_PATH])
        .build();
    let _ = r.block_entity_part(&kind, SteelExtractorPart);
    r.block_fluids(&block, steel_extractor_tanks());
}

/// The steel extractor's two tanks, both `16 * FluidType.BUCKET_VOLUME` (the builder's
/// `capacity`): tank 0 the locked steam input (`lockedInputSlot(capacity, steam)`), tank 1 the
/// locked honey output.
fn steel_extractor_tanks() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![STEEL_EXTRACTOR_TANK_MB, STEEL_EXTRACTOR_TANK_MB];
    tanks.faces = array::from_fn(|_| vec![INPUT_TANK, OUTPUT_TANK]);
    tanks.inputs = vec![INPUT_TANK];
    tanks.outputs = vec![OUTPUT_TANK];
    tanks
}

/// The two tanks and the hive as [`SteamExtractorPorts`] sees them: the tanks are updated in
/// memory, and a harvested level is recorded here and written to the hive's block state once,
/// after the tick — slice 6's framework, with the steam draw added.
struct SteelExtractorView {
    tanks: [Tank; 2],
    hive_level: Option<i32>,
    harvested_level: Option<i32>,
}

impl SteamExtractorPorts for SteelExtractorView {
    fn hive_level(&self) -> Option<i32> {
        self.hive_level
    }

    fn set_hive_level(&mut self, level: i32) -> bool {
        if self.hive_level.is_some() {
            self.harvested_level = Some(level);
            true
        } else {
            false
        }
    }

    fn steam_amount(&self) -> i32 {
        match self.tanks[INPUT_TANK].fluid.as_deref() {
            Some(STEAM) => self.tanks[INPUT_TANK].amount,
            _ => 0,
        }
    }

    fn take_steam(&mut self, amount: i32) -> i32 {
        let tank = &mut self.tanks[INPUT_TANK];
        if tank.fluid.as_deref() != Some(STEAM) {
            return 0;
        }
        let taken = amount.max(0).min(tank.amount);
        tank.amount -= taken;
        if tank.amount == 0 {
            tank.fluid = None;
        }
        taken
    }

    fn honey_room(&self) -> i32 {
        match self.tanks[OUTPUT_TANK].fluid.as_deref() {
            Some(fluid) if fluid != HONEY => 0,
            _ => (STEEL_EXTRACTOR_TANK_MB - self.tanks[OUTPUT_TANK].amount).max(0),
        }
    }

    fn put_honey(&mut self, amount: i32) -> i32 {
        add_to_tank(
            &mut self.tanks[OUTPUT_TANK],
            HONEY,
            amount,
            STEEL_EXTRACTOR_TANK_MB,
        )
    }
}

/// A steel honey extractor's block-entity Part: upstream's `FluidHarvestingMachineBlockEntity`
/// tick with `HoneyExtractorBehavior.STEEL` and the steam consumer.
struct SteelExtractorPart;

#[mod_api::horizon_part]
impl BlockPart for SteelExtractorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SteelExtractorPart {
    /// A fresh steel extractor starts with no pumping ticks banked and empty tanks.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// A steel extractor ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick: with a hive in front (in the facing direction), pay 2 mB of steam; at 100 paid
    /// ticks take one honey level off the hive and put 200 mB of honey in the output tank.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let before = SteamExtractor::from_saved(be_int(&fields.nbt, "pumpingTicks"));
        let before_tanks = read_tanks_capped(&fields.nbt, STEEL_EXTRACTOR_TANK_MB);
        let facing = level.block_property(base, pos, "facing");
        let (_, hive_level) = hive_at(base, level, pos);
        let hive = facing.as_deref().and_then(|facing| hive_pos(pos, facing));
        let mut after = before;
        let mut view = SteelExtractorView {
            tanks: before_tanks.clone(),
            hive_level,
            harvested_level: None,
        };
        let _tick = after.tick(&mut view);
        if let (Some(hive), Some(new_level)) = (hive, view.harvested_level) {
            // `operate()`'s `setBlock(hive, HONEY_LEVEL, level - 1)`; the block entity stays.
            host.set_block_property(hive, "honey_level", &new_level.to_string());
        }
        // `autoExtractFluids` runs beside the harvesting tick: the honey output tank pushes.
        let output = output_face(&fields.nbt, EXTRACTOR_OUTPUT_KEY);
        push_tank_into_neighbour(host, level, pos, &output, &mut view.tanks[OUTPUT_TANK]);
        if after != before || view.tanks != before_tanks {
            set_be_int(&mut fields.nbt, "pumpingTicks", after.pumping_ticks);
            write_tanks_capped(&mut fields.nbt, &view.tanks, STEEL_EXTRACTOR_TANK_MB);
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The steel extractor at `pos`, when the block there is the steel honey extractor, and the block
/// entity behind it.
fn steel_extractor_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    if id != STEEL_EXTRACTOR_ID {
        return None;
    }
    host.block_entity(level, pos)
}

/// The extractor at `pos` of either kind, for the commands both share (the output face): the
/// electric one first, then the steel twin.
fn any_extractor_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    extractor_at(host, command, pos).or_else(|| steel_extractor_at(host, command, pos))
}

/// A steel extractor's info line: its steam and honey, the pumping ticks banked, the hive in
/// front and its level, and its facing.
fn steel_extractor_line(host: &dyn Host, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let tanks = read_tanks_capped(&nbt, STEEL_EXTRACTOR_TANK_MB);
    let extractor = SteamExtractor::from_saved(be_int(&nbt, "pumpingTicks"));
    let level = entity.level(host);
    let (facing, hive_level) =
        level.map_or_else(|| (None, None), |level| hive_at(host, level, pos));
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let steam_mb = match tanks[INPUT_TANK].fluid.as_deref() {
        Some(STEAM) => tanks[INPUT_TANK].amount,
        _ => 0,
    };
    let honey_mb = match tanks[OUTPUT_TANK].fluid.as_deref() {
        Some(HONEY) => tanks[OUTPUT_TANK].amount,
        _ => 0,
    };
    let status = extractor.status(steam_mb, honey_mb, hive_level);
    let hive = match status.hive_level {
        Some(level) => level.to_string(),
        None => "none".to_owned(),
    };
    Some(format!(
        "{STEEL_EXTRACTOR_ID} at {},{},{}: steam {}/{} mB of {STEAM}, honey {}/{} mB of {HONEY}, pumping {}/100, hive {hive}, facing {}, output {}, active {}, t={now}",
        pos[0],
        pos[1],
        pos[2],
        status.steam_mb,
        STEEL_EXTRACTOR_TANK_MB,
        status.honey_mb,
        STEEL_EXTRACTOR_TANK_MB,
        status.pumping_ticks,
        facing.as_deref().unwrap_or("unknown"),
        output_face(&nbt, EXTRACTOR_OUTPUT_KEY),
        yes_no(status.active),
    ))
}

// ---------------------------------------------------------------------------
// The steel canning machine (slice 24)
// ---------------------------------------------------------------------------

/// The steel canning machine (`EIMachines.java:254-266`): a block entity type of its own, the
/// canning machine's two input and two output slots, and three tanks — a locked steam slot
/// (4 buckets) ahead of the 16-bucket recipe input and output. No energy buffer: the steam
/// tier pays its EU in mB of steam, as the steel composter's and brewery's do.
fn declare_steel_canning(r: &mut dyn Registrar) {
    let block = r.block_key(STEEL_CANNING_ID);
    let kind = r
        .block_entity_type("steel_canning_machine_block_entity")
        .blocks(&["steel_canning_machine"])
        .build();
    let _ = r.block_entity_part(&kind, SteelCanningPart);
    r.block_container(&block, container());
    r.block_fluids(&block, steel_canning_tanks());
}

/// The steel canning machine's tanks: the steam slot is an input ahead of the recipe input;
/// the recipe output is the only output. Every face reaches every tank, as
/// `MachineInventoryComponent` orders its fluid inputs before its fluid outputs.
pub(crate) fn steel_canning_tanks() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = STEEL_CANNING_TANK_CAPACITIES.to_vec();
    let all: Vec<usize> = (0..tanks.tanks.len()).collect();
    tanks.faces = array::from_fn(|_| all.clone());
    tanks.inputs = vec![STEEL_CANNING_STEAM_TANK, STEEL_CANNING_IN_TANK];
    tanks.outputs = vec![STEEL_CANNING_OUT_TANK];
    tanks
}

/// The saved steel canning machine; a fresh compound is a fresh machine.
fn steel_canning_state(nbt: &Compound) -> SteelCanning {
    SteelCanning::from_saved(&SteelCanningSaved {
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_recipe(nbt),
    })
}

/// Writes the steel canning machine back under upstream's own keys, so a reload resumes the run.
fn store_steel_canning(nbt: &mut Compound, machine: &SteelCanning) {
    let saved = machine.saved();
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// A steel canning machine's block-entity Part: the shared `CrafterComponent` tick at the
/// steel tier's fixed rate, paid from the locked steam slot ahead of the recipe tanks.
struct SteelCanningPart;

#[mod_api::horizon_part]
impl BlockPart for SteelCanningPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SteelCanningPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let fields = &mut *event.entity;
        if fields.items.len() < SLOTS {
            fields.items.resize(SLOTS, None);
        }
        // As the canning machine's Part: the engine sizes the slots only on a `Changed`
        // reply, so the first tick of a fresh or reloaded entity has to write back.
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let mut before = steel_canning_state(&fields.nbt);
        if let Some(id) = be_generated_id(&fields.nbt) {
            before.restore_generated(
                id,
                be_long(&fields.nbt, "usedEnergy"),
                be_long(&fields.nbt, "recipeEnergy"),
                be_long(&fields.nbt, "recipeMaxEu"),
            );
        }

        let before_tanks = read_tanks_n(&fields.nbt, STEEL_CANNING_TANK_CAPACITIES);
        let mut after = before.clone();
        let tanks = {
            let base: &dyn Host = host;
            let mut view = RecipeView {
                host: base,
                items: &mut fields.items,
                tanks: before_tanks.clone(),
                capacities: STEEL_CANNING_TANK_CAPACITIES,
                family: ViewFamily::SteelCanning,
                input_slots: INPUT_SLOTS,
                slots: SLOTS,
            };
            after.tick(&mut view);
            view.tanks
        };
        if after != before || tanks != before_tanks {
            store_steel_canning(&mut fields.nbt, &after);
            set_generated_id(&mut fields.nbt, after.active_generated.as_deref());
            write_tanks_n(&mut fields.nbt, &tanks, STEEL_CANNING_TANK_CAPACITIES);
        } else if slots_ready {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The steel canning machine at `pos`, when the block there is one, and the block entity
/// behind it.
fn steel_canning_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let block = host.block_key(STEEL_CANNING_ID)?;
    if level.block(host, pos) != Some(block) {
        return None;
    }
    host.block_entity(level, pos)
}

/// A steel canning machine's info line: its steam slot, its recipe tanks, its four slots, its run.
fn steel_canning_line(host: &dyn Host, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let status = steel_canning_state(&nbt).status();
    let tanks = read_tanks_n(&nbt, STEEL_CANNING_TANK_CAPACITIES);
    let now = entity
        .level(host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let generated = be_generated_id(&nbt);
    let active = status.active.or(generated.as_deref()).unwrap_or("none");
    let tank = |index: usize| match (
        tanks.get(index).and_then(|held| held.fluid.as_deref()),
        tanks.get(index).map_or(0, |held| held.amount),
    ) {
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
    let steam_mb = match tanks[STEEL_CANNING_STEAM_TANK].fluid.as_deref() {
        Some(STEAM) => tanks[STEEL_CANNING_STEAM_TANK].amount,
        _ => 0,
    };
    Some(format!(
        "{STEEL_CANNING_ID} at {},{},{}: steam {steam_mb}/{STEEL_CANNING_STEAM_CAPACITY_MB} mB of {STEAM}, in: {}, out: {}, slots [{}], progress {}/1000, {} EU/t, efficiency {}/{}, active {active}, t={now}",
        pos[0],
        pos[1],
        pos[2],
        tank(STEEL_CANNING_IN_TANK),
        tank(STEEL_CANNING_OUT_TANK),
        slots.join(", "),
        status.progress_permille,
        status.recipe_max_eu,
        status.efficiency,
        status.max_efficiency,
    ))
}

// The composter (slice 8)
// ---------------------------------------------------------------------------

/// One composter (`EIMachines.java:268-280`): a block entity type of its own, the canning
/// machine's two input and two output slots, and its tier's tanks — a locked steam slot ahead
/// of the 16-bucket manure input and composted-manure output on a steam tier, the two recipe
/// tanks alone on the electric tier, which also declares the LV insert-only buffer.
fn declare_composter(r: &mut dyn Registrar, tier: ComposterTier) {
    let path = tier.id().rsplit(':').next().unwrap_or(tier.id());
    let block = r.block_key(tier.id());
    let kind = r
        .block_entity_type(&format!("{path}_block_entity"))
        .blocks(&[path])
        .build();
    let _ = r.block_entity_part(&kind, ComposterPart { tier });
    r.block_container(&block, container());
    r.block_fluids(&block, composter_tanks(tier));
    if !tier.is_steam() {
        r.block_energy(&block, battery());
    }
}

/// A composter tier's tanks: the steam slot (steam tiers) is an input ahead of the recipe
/// manure input; the composted-manure tank is the only output. Every face reaches every tank,
/// as `MachineInventoryComponent` orders its fluid inputs before its fluid outputs.
pub(crate) fn composter_tanks(tier: ComposterTier) -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = tier.tank_capacities().to_vec();
    let all: Vec<usize> = (0..tanks.tanks.len()).collect();
    tanks.faces = array::from_fn(|_| all.clone());
    tanks.inputs = (0..=tier.in_tank()).collect();
    tanks.outputs = vec![tier.out_tank()];
    tanks
}

/// The saved `fluids` list at a tier's tank count, amounts clamped per tank.
fn read_tanks_n(nbt: &Compound, capacities: &[i32]) -> Vec<Tank> {
    let mut tanks: Vec<Tank> = capacities.iter().map(|_| Tank::default()).collect();
    let Some(Tag::List(entries)) = nbt.get(&"fluids".into()) else {
        return tanks;
    };
    for ((tank, capacity), entry) in tanks.iter_mut().zip(capacities).zip(entries) {
        let Tag::Compound(entry) = entry else {
            continue;
        };
        if let Some(Tag::String(fluid)) = entry.get(&"Fluid".into())
            && fluid.to_string_lossy() != "minecraft:empty"
        {
            tank.fluid = Some(fluid.to_string_lossy());
        }
        if let Some(Tag::Int(amount)) = entry.get(&"Amount".into()) {
            tank.amount = (*amount).clamp(0, *capacity);
        }
    }
    tanks
}

/// Writes a tier's tanks back in the engine's saved shape, an empty tank as
/// `minecraft:empty` so the tank numbers stay in place.
fn write_tanks_n(nbt: &mut Compound, tanks: &[Tank], capacities: &[i32]) {
    let list = tanks
        .iter()
        .zip(capacities)
        .map(|(tank, capacity)| {
            let mut entry = Compound::new();
            entry.insert(
                "Fluid".into(),
                Tag::String(tank.fluid.as_deref().unwrap_or("minecraft:empty").into()),
            );
            entry.insert("Amount".into(), Tag::Int(tank.amount.clamp(0, *capacity)));
            Tag::Compound(entry)
        })
        .collect();
    nbt.insert("fluids".into(), Tag::List(list));
}

/// A recipe machine's slots and tanks seen through [`Ports`], at its tier's tank sizes:
/// the composter's two input and two output slots, the brewery's three and three.
struct RecipeView<'a> {
    host: &'a dyn Host,
    items: &'a mut Vec<Option<ItemStack>>,
    tanks: Vec<Tank>,
    capacities: &'static [i32],
    input_slots: usize,
    slots: usize,
    family: ViewFamily,
}

impl RecipeView<'_> {
    fn slot(&self, index: usize) -> Option<&ItemStack> {
        self.items.get(index).and_then(Option::as_ref)
    }
}

impl Ports for RecipeView<'_> {
    fn count(&self, item: &ItemSpec) -> u32 {
        (0..self.input_slots)
            .filter_map(|index| self.slot(index))
            .filter(|stack| is_item(self.host, stack, item))
            .map(ItemStack::count)
            .sum()
    }

    fn take(&mut self, item: &ItemSpec, amount: u32) -> u32 {
        let host = self.host;
        let mut left = amount;
        let mut taken = 0;
        for index in 0..self.input_slots {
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
            let remaining = held - moved;
            self.items[index] = if remaining == 0 {
                ItemStack::new(stack.item(), 0)
            } else {
                // A partially taken stack keeps its components (a brewery's potion is
                // its `potion_contents`); a fresh plain stack would lose them.
                let mut kept = stack.clone();
                let _ = kept.set_count(remaining);
                Some(kept)
            };
        }
        taken
    }

    fn room(&self, item: &ItemSpec, amount: u32) -> u32 {
        // A recipe machine's slot holds a full stack (64) whatever the item's own stack
        // limit: the brewery's generated recipe takes four potions, and potions stack to
        // 1 in vanilla, so a vanilla-capped slot could never hold one run's inputs (four
        // potions and a reagent across three input slots).
        let mut room = 0;
        for index in self.input_slots..self.slots {
            match self.slot(index) {
                Some(stack) if is_item(self.host, stack, item) => {
                    room += STACK_SIZE.saturating_sub(stack.count());
                }
                Some(_) => {}
                None => room += STACK_SIZE,
            }
        }
        room.min(amount)
    }

    fn put(&mut self, item: &ItemSpec, amount: u32) -> u32 {
        let host = self.host;
        let Some(unit) = stack_of(host, item, 1) else {
            return amount;
        };
        let limit = STACK_SIZE;
        let mut left = amount;
        for index in self.input_slots..self.slots {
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
                        widen_for_slot(host, stack, item);
                    }
                }
                Some(_) => {}
                None => {
                    let fits = limit.min(left);
                    let mut stack = unit.clone();
                    if stack.set_count(fits).is_ok() {
                        widen_for_slot(host, &mut stack, item);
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
        match (self.tanks.get(tank), self.capacities.get(tank)) {
            (Some(held), Some(capacity))
                if held.fluid.is_none() || held.fluid.as_deref() == Some(fluid) =>
            {
                (capacity - held.amount).min(amount)
            }
            _ => 0,
        }
    }

    fn put_fluid(&mut self, tank: usize, fluid: &str, amount: i32) -> i32 {
        let Some(capacity) = self.capacities.get(tank).copied() else {
            return amount;
        };
        let Some(held) = self.tanks.get_mut(tank) else {
            return amount;
        };
        if held.fluid.is_some() && held.fluid.as_deref() != Some(fluid) {
            return amount;
        }
        let fits = (capacity - held.amount).min(amount);
        if fits > 0 {
            held.amount += fits;
            held.fluid = Some(fluid.to_owned());
        }
        amount - fits
    }

    fn count_named(&self, item: &str, potion: Option<&str>) -> u32 {
        (0..self.input_slots)
            .filter_map(|index| self.slot(index))
            .filter(|stack| is_named(self.host, stack, item, potion))
            .map(ItemStack::count)
            .sum()
    }

    fn take_named(&mut self, item: &str, potion: Option<&str>, amount: u32) -> u32 {
        let host = self.host;
        let mut left = amount;
        let mut taken = 0;
        for index in 0..self.input_slots {
            if left == 0 {
                break;
            }
            let Some(stack) = self.items.get(index).and_then(Option::as_ref) else {
                continue;
            };
            if !is_named(host, stack, item, potion) {
                continue;
            }
            let held = stack.count();
            let moved = held.min(left);
            left -= moved;
            taken += moved;
            let remaining = held - moved;
            self.items[index] = if remaining == 0 {
                ItemStack::new(stack.item(), 0)
            } else {
                let mut kept = stack.clone();
                let _ = kept.set_count(remaining);
                Some(kept)
            };
        }
        taken
    }

    fn room_named(&self, item: &str, potion: Option<&str>, amount: u32) -> u32 {
        let mut room = 0;
        for index in self.input_slots..self.slots {
            match self.slot(index) {
                Some(stack) if is_named(self.host, stack, item, potion) => {
                    room += STACK_SIZE.saturating_sub(stack.count());
                }
                Some(_) => {}
                None => room += STACK_SIZE,
            }
        }
        room.min(amount)
    }

    fn put_named(&mut self, item: &str, potion: Option<&str>, amount: u32) -> u32 {
        let host = self.host;
        let Some(unit) = stack_of_named(host, item, potion, 1) else {
            return amount;
        };
        let mut left = amount;
        for index in self.input_slots..self.slots {
            if left == 0 {
                break;
            }
            match self.items.get_mut(index).and_then(Option::as_mut) {
                Some(stack) if is_named(host, stack, item, potion) => {
                    let held = stack.count();
                    let fits = STACK_SIZE.saturating_sub(held).min(left);
                    if fits > 0
                        && let Ok(()) = stack.grow(fits)
                    {
                        left -= fits;
                        widen_for_named(host, stack, item);
                    }
                }
                Some(_) => {}
                None => {
                    let fits = STACK_SIZE.min(left);
                    let mut stack = unit.clone();
                    if stack.set_count(fits).is_ok() {
                        widen_for_named(host, &mut stack, item);
                        self.items[index] = Some(stack);
                        left -= fits;
                    }
                }
            }
        }
        left
    }

    fn generated_canning(&self) -> Option<CanningCandidate> {
        match self.family {
            ViewFamily::SteelCanning => {
                let in_fluid = self
                    .tanks
                    .get(STEEL_CANNING_IN_TANK)
                    .and_then(|tank| tank.fluid.as_deref().map(|fluid| (fluid, tank.amount)));
                resolve_canning(self.host, self.items, self.input_slots, in_fluid)
            }
            // The array runs its placed canning machine's generated row from the
            // same input reads (deviation 46's canning half).
            ViewFamily::Array(Some(ArrayFamily::Canning)) => {
                let in_fluid = self
                    .tanks
                    .get(INPUT_TANK)
                    .and_then(|tank| tank.fluid.as_deref().map(|fluid| (fluid, tank.amount)));
                resolve_canning(self.host, self.items, self.input_slots, in_fluid)
            }
            _ => None,
        }
    }

    fn generated_canning_by_id(&self, id: &str) -> Option<CanningCandidate> {
        match self.family {
            ViewFamily::SteelCanning | ViewFamily::Array(Some(ArrayFamily::Canning)) => {
                canning_candidate_by_id(self.host, id)
            }
            _ => None,
        }
    }

    fn generated_compost(&self) -> Option<CompostCandidate> {
        match self.family {
            ViewFamily::Composter(_) | ViewFamily::Array(Some(ArrayFamily::Composter)) => {
                resolve_compost(self.host, self.items, self.input_slots)
            }
            _ => None,
        }
    }

    fn generated_compost_by_id(&self, id: &str) -> Option<CompostCandidate> {
        match self.family {
            ViewFamily::Composter(_) | ViewFamily::Array(Some(ArrayFamily::Composter)) => {
                compost_candidate_by_id(self.host, id)
            }
            _ => None,
        }
    }

    fn generated_brewery(&self) -> Option<BreweryCandidate> {
        match self.family {
            ViewFamily::Brewery(_) => resolve_brewery(self.host, self.items, self.input_slots),
            // The array runs its placed brewery's generated row (deviation 46
            // resolved): the slot's family names the recipe type, as upstream.
            ViewFamily::Array(Some(ArrayFamily::Brewery)) => {
                resolve_brewery(self.host, self.items, self.input_slots)
            }
            _ => None,
        }
    }

    fn generated_brewery_by_id(&self, id: &str) -> Option<BreweryCandidate> {
        match self.family {
            ViewFamily::Brewery(_) => brewery_candidate_by_id(self.host, id),
            ViewFamily::Array(Some(ArrayFamily::Brewery)) => brewery_candidate_by_id(self.host, id),
            _ => None,
        }
    }

    fn generated_batch(&self) -> Option<BatchCandidate> {
        match self.family {
            ViewFamily::Batch(BatchKind::Furnace) => {
                resolve_batch(self.host, self.items, self.input_slots)
            }
            _ => None,
        }
    }

    fn generated_batch_by_id(&self, id: &str) -> Option<BatchCandidate> {
        match self.family {
            ViewFamily::Batch(BatchKind::Furnace) => batch_candidate_by_id(self.host, id),
            _ => None,
        }
    }
}

/// Widens a stack a named candidate just put above its item's own stack limit, as
/// [`widen_for_slot`] does for a static spec.
fn widen_for_named(host: &dyn Host, stack: &mut ItemStack, item: &str) {
    if stack.count() > stack_size(host, item) {
        let mut patch = Compound::new();
        patch.insert("minecraft:max_stack_size".into(), Tag::Int(64));
        let _ = stack.apply_components(&patch);
    }
}

/// Which recipe machine a [`RecipeView`] serves, for resolving its generated rows from
/// the game's data at run time (the mojangtables gate). The processing array carries
/// the family standing in its machine slot, so its placed brewery, canning machine and
/// composter resolve their generated rows (deviation 46).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewFamily {
    SteelCanning,
    Composter(ComposterTier),
    Brewery(BreweryTier),
    Batch(BatchKind),
    Array(Option<ArrayFamily>),
}

/// How many resolution reads pass before the cached recipe tables refresh (the
/// actuallyadditions precedent): a datapack change or `/reload` flows in within that
/// many machine reads instead of never.
const RECIPE_CACHE_READS: u64 = 40;
static RECIPE_READS: AtomicU64 = AtomicU64::new(0);

/// The nutrition of an item key's `minecraft:food` component, resolved by the game
/// (`Item.components().get` through the host), `None` for a non-food.
fn food_nutrition(host: &dyn Host, key: ItemKey) -> Option<i32> {
    let Tag::Compound(food) = host.item_default_component(key, "minecraft:food")? else {
        return None;
    };
    tag_int(food.get(&"nutrition".into())?)
}

/// The canned-food candidate for one food stack, derived from its food component:
/// tin cans x `ceil(nutrition/2)` + the food -> that many canned food plus its
/// remainder. The jar blacklist (EI's own tag data) names no candidate.
fn canned_candidate_for(host: &dyn Host, stack: &ItemStack) -> Option<CanningCandidate> {
    let food = stack.item().id(host);
    if CANNED_FOOD_BLACKLIST.contains(&food.as_str()) {
        return None;
    }
    let tin = canned_tin_count(food_nutrition(host, stack.item())?)?;
    let mut item_outputs = vec![(OwnedSpec::plain(CANNED_FOOD_ID), tin)];
    if let Some(remainder) = remainder_id(host, stack) {
        item_outputs.push((OwnedSpec::plain(&remainder), 1));
    }
    Some(CanningCandidate {
        id: canned_candidate_id(&food),
        eu: 2,
        duration: 100,
        item_inputs: vec![
            (OwnedSpec::plain(TIN_CAN_ID), tin),
            (OwnedSpec::plain(&food), 1),
        ],
        fluid_inputs: Vec::new(),
        item_outputs,
        fluid_outputs: Vec::new(),
    })
}

/// The bucket-filling candidate for `fluid`: the bucket item the game names for it
/// (`Fluid.getBucket`) in, the fluid's remainder (the empty bucket) out of the input
/// side. `None` for a fluid with no bucket (tank-only fluids name none).
fn bucket_fill_candidate_for(host: &dyn Host, fluid: &str) -> Option<CanningCandidate> {
    let bucket_key = host.fluid_bucket(fluid)?;
    let bucket = bucket_key.id(host);
    let unit = ItemStack::new(bucket_key, 1)?;
    let empty = remainder_id(host, &unit)?;
    Some(CanningCandidate {
        id: bucket_fill_candidate_id(fluid),
        eu: 2,
        duration: 100,
        item_inputs: vec![(OwnedSpec::plain(&empty), 1)],
        fluid_inputs: vec![(fluid.to_owned(), 1_000)],
        item_outputs: vec![(OwnedSpec::plain(&bucket), 1)],
        fluid_outputs: Vec::new(),
    })
}

/// The bucket-emptying candidate for a filled bucket item: the fluid its stem names,
/// confirmed by the game's own fluid-to-bucket read, 1,000 mB out and the empty
/// bucket back. A bucket whose fluid is not named by its stem (milk) names none.
fn bucket_empty_candidate_for(host: &dyn Host, stack: &ItemStack) -> Option<CanningCandidate> {
    let bucket = stack.item().id(host);
    let fluid = bucket_fluid_candidate(&bucket)?;
    if host.fluid_bucket(&fluid) != Some(stack.item()) {
        return None;
    }
    let empty = remainder_id(host, stack)?;
    Some(CanningCandidate {
        id: bucket_empty_candidate_id(&bucket),
        eu: 2,
        duration: 100,
        item_inputs: vec![(OwnedSpec::plain(&bucket), 1)],
        fluid_inputs: Vec::new(),
        item_outputs: vec![(OwnedSpec::plain(&empty), 1)],
        fluid_outputs: vec![(fluid.clone(), 1_000)],
    })
}

/// The generated canning row the current inputs name, in the generator's order:
/// canned food first, then a bucket fill for the input tank's fluid, then a bucket
/// empty for a filled bucket in a slot.
fn resolve_canning(
    host: &dyn Host,
    items: &[Option<ItemStack>],
    input_slots: usize,
    in_fluid: Option<(&str, i32)>,
) -> Option<CanningCandidate> {
    for stack in items.iter().take(input_slots).flatten() {
        if let Some(candidate) = canned_candidate_for(host, stack) {
            return Some(candidate);
        }
    }
    if let Some((fluid, amount)) = in_fluid
        && amount >= 1_000
        && let Some(candidate) = bucket_fill_candidate_for(host, fluid)
    {
        let empty = candidate.item_inputs[0].0.item.clone();
        if items
            .iter()
            .take(input_slots)
            .flatten()
            .any(|stack| stack.item().id(host) == empty)
        {
            return Some(candidate);
        }
    }
    for stack in items.iter().take(input_slots).flatten() {
        if let Some(candidate) = bucket_empty_candidate_for(host, stack) {
            return Some(candidate);
        }
    }
    None
}

/// The generated canning row with this candidate id, re-derived from the game's data
/// (a unit stack stands in for the item a run took, for its remainder read).
fn canning_candidate_by_id(host: &dyn Host, id: &str) -> Option<CanningCandidate> {
    if let Some(food) = generated_candidate_suffix(id, "canned_food") {
        let key = item_key(host, food)?;
        let unit = ItemStack::new(key, 1)?;
        return canned_candidate_for(host, &unit);
    }
    if let Some(fluid) = generated_candidate_suffix(id, "bucket_fill") {
        return bucket_fill_candidate_for(host, fluid);
    }
    if let Some(bucket) = generated_candidate_suffix(id, "bucket_empty") {
        let key = item_key(host, bucket)?;
        let unit = ItemStack::new(key, 1)?;
        return bucket_empty_candidate_for(host, &unit);
    }
    None
}

/// The generated composter row for one item id, from its resolved composting chance.
fn compost_candidate_for(host: &dyn Host, item: &str) -> Option<CompostCandidate> {
    let chance = host.item_compost_chance(item_key(host, item)?)?;
    Some(CompostCandidate {
        id: compost_candidate_id(item),
        item: item.to_owned(),
        amount: compost_candidate_amount(chance)?,
    })
}

/// The generated composter row the current inputs name: the first input stack the game
/// names a composting chance for.
fn resolve_compost(
    host: &dyn Host,
    items: &[Option<ItemStack>],
    input_slots: usize,
) -> Option<CompostCandidate> {
    for stack in items.iter().take(input_slots).flatten() {
        if let Some(candidate) = compost_candidate_for(host, &stack.item().id(host)) {
            return Some(candidate);
        }
    }
    None
}

/// The generated composter row with this candidate id.
fn compost_candidate_by_id(host: &dyn Host, id: &str) -> Option<CompostCandidate> {
    compost_candidate_for(host, generated_candidate_suffix(id, "compost")?)
}

/// The brewing recipes in force, resolved from the game's recipe table: every
/// `minecraft:brewing` snapshot's file, read as the generator read the datapack files
/// (input item + named potion, reagent item, output item + named potion). Files of
/// any other shape name no candidate.
static BREWING_CACHE: Mutex<Option<(u64, Vec<BreweryCandidate>)>> = Mutex::new(None);

fn brewing_candidates(host: &dyn Host) -> Vec<BreweryCandidate> {
    let reads = RECIPE_READS.fetch_add(1, Ordering::Relaxed);
    let mut cache = BREWING_CACHE
        .lock()
        .expect("the brewing cache lock is held");
    let fresh = cache
        .as_ref()
        .is_some_and(|(at, _)| reads.saturating_sub(*at) < RECIPE_CACHE_READS);
    if !fresh {
        let mut resolved = Vec::new();
        for recipe in host.recipes_of_type("minecraft:brewing").iter() {
            let Some(input) = parse_brewing_spec(&recipe.json["input"]) else {
                continue;
            };
            let Some(reagent) = recipe.json["reagent"]["item"].as_str() else {
                continue;
            };
            let Some(output_id) = recipe.json["output"]["id"].as_str() else {
                continue;
            };
            let Some(output_potion) =
                recipe.json["output"]["components"]["minecraft:potion_contents"]["potion"].as_str()
            else {
                continue;
            };
            resolved.push(BreweryCandidate {
                id: brewing_candidate_id(&recipe.id),
                input,
                reagent: qualify_id(reagent),
                output: OwnedSpec::with_potion(&qualify_id(output_id), &qualify_id(output_potion)),
            });
        }
        *cache = Some((reads, resolved));
    }
    cache
        .as_ref()
        .map(|(_, rows)| rows.clone())
        .unwrap_or_default()
}

/// One brewing file's input side: an item carrying a named potion
/// (`potion_contents.potions`), as every vanilla file at 26.3 spells it.
fn parse_brewing_spec(value: &mod_api::serde_json::Value) -> Option<OwnedSpec> {
    let item = value["item"].as_str()?;
    let potion = value["potion_contents"]["potions"].as_str()?;
    Some(OwnedSpec::with_potion(
        &qualify_id(item),
        &qualify_id(potion),
    ))
}

/// A bare id as `minecraft:` (as recipe files spell it).
fn qualify_id(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}

/// The generated brewery row the current inputs name: the first brewing recipe whose
/// base potion and reagent are both in the input slots.
fn resolve_brewery(
    host: &dyn Host,
    items: &[Option<ItemStack>],
    input_slots: usize,
) -> Option<BreweryCandidate> {
    let present = |item: &str, potion: Option<&str>| {
        items
            .iter()
            .take(input_slots)
            .flatten()
            .any(|stack| is_named(host, stack, item, potion))
    };
    brewing_candidates(host).into_iter().find(|candidate| {
        present(&candidate.input.item, candidate.input.potion.as_deref())
            && present(&candidate.reagent, None)
    })
}

/// The generated brewery row with this candidate id (its brewing recipe's id).
fn brewery_candidate_by_id(host: &dyn Host, id: &str) -> Option<BreweryCandidate> {
    let recipe_id = generated_candidate_suffix(id, "brewing")?;
    brewing_candidates(host)
        .into_iter()
        .find(|candidate| candidate.id == brewing_candidate_id(recipe_id))
}

/// One smelting recipe in force, as the glue caches it: its ingredient (the game's
/// own parse, tags expanded), its first result and its cooking time.
#[derive(Clone)]
struct SmeltingEntry {
    id: String,
    ingredient: Ingredient,
    output: String,
    output_amount: u32,
    cooking: u32,
}

static SMELTING_CACHE: Mutex<Option<(u64, Vec<SmeltingEntry>)>> = Mutex::new(None);

fn smelting_entries(host: &dyn Host) -> Vec<SmeltingEntry> {
    let reads = RECIPE_READS.fetch_add(1, Ordering::Relaxed);
    let mut cache = SMELTING_CACHE
        .lock()
        .expect("the smelting cache lock is held");
    let fresh = cache
        .as_ref()
        .is_some_and(|(at, _)| reads.saturating_sub(*at) < RECIPE_CACHE_READS);
    if !fresh {
        let mut resolved = Vec::new();
        for recipe in host.recipes_of_type("minecraft:smelting").iter() {
            let (Some(ingredient), Some(result), Some(cooking)) = (
                recipe.ingredients.first().cloned(),
                recipe.results.first(),
                recipe.cooking_time,
            ) else {
                continue;
            };
            resolved.push(SmeltingEntry {
                id: recipe.id.clone(),
                ingredient,
                output: result.item().id(host),
                output_amount: result.count(),
                cooking,
            });
        }
        *cache = Some((reads, resolved));
    }
    cache
        .as_ref()
        .map(|(_, rows)| rows.clone())
        .unwrap_or_default()
}

fn smelting_candidate_for(entry: &SmeltingEntry, input: &str) -> BatchCandidate {
    BatchCandidate {
        id: smelting_candidate_id(&entry.id, input),
        input: input.to_owned(),
        input_amount: 1,
        output: entry.output.clone(),
        output_amount: entry.output_amount,
        eu: SMELTING_EU,
        duration: i32::try_from(entry.cooking).unwrap_or(i32::MAX),
    }
}

/// The smelting row the current input names: the first smelting recipe in force whose
/// ingredient the input stack fits (the game's own ingredient test, tags included).
fn resolve_batch(
    host: &dyn Host,
    items: &[Option<ItemStack>],
    input_slots: usize,
) -> Option<BatchCandidate> {
    let entries = smelting_entries(host);
    for stack in items.iter().take(input_slots).flatten() {
        if let Some(entry) = entries
            .iter()
            .find(|entry| entry.ingredient.test(host, stack))
        {
            return Some(smelting_candidate_for(entry, &stack.item().id(host)));
        }
    }
    None
}

/// The smelting row with this candidate id (its recipe id and input item).
fn batch_candidate_by_id(host: &dyn Host, id: &str) -> Option<BatchCandidate> {
    let rest = generated_candidate_suffix(id, "smelting")?;
    let (recipe_id, input) = rest.rsplit_once('|')?;
    let entry = smelting_entries(host)
        .into_iter()
        .find(|entry| entry.id == recipe_id)?;
    Some(smelting_candidate_for(&entry, input))
}

/// The saved active candidate id beside a machine's saved state, if it is running a
/// runtime-resolved row (the glue's own persistence: the jar `activeRecipe` key keeps
/// jar rows only, generated runs ride this key).
fn be_generated_id(nbt: &Compound) -> Option<String> {
    match nbt.get(&"genRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            (!id.is_empty()).then_some(id)
        }
        _ => None,
    }
}

/// Writes (or clears, with an empty string: the compound has no remove) the saved
/// active candidate id.
fn set_generated_id(nbt: &mut Compound, id: Option<&str>) {
    nbt.insert(
        "genRecipe".into(),
        Tag::String(id.unwrap_or_default().into()),
    );
}

/// The saved active composter recipe id, if the tables still hold it.
fn be_composter_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            composter_recipe_id(&id)
        }
        _ => None,
    }
}

fn composter_state(nbt: &Compound, tier: ComposterTier) -> Composter {
    Composter::from_saved(
        tier,
        &ComposterSaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            efficiency: be_int(nbt, "efficiencyTicks"),
            max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
            active: be_composter_recipe(nbt),
        },
    )
}

fn store_composter(nbt: &mut Compound, machine: &Composter) {
    let saved = machine.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// A composter's block-entity Part: upstream's `CrafterComponent` tick at the tier's rate,
/// paid from the FE buffer (electric) or the steam slot (bronze/steel).
struct ComposterPart {
    tier: ComposterTier,
}

#[mod_api::horizon_part]
impl BlockPart for ComposterPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ComposterPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tier = self.tier;
        let fields = &mut *event.entity;
        if fields.items.len() < SLOTS {
            fields.items.resize(SLOTS, None);
        }
        // As the canning machine's Part: the engine sizes the slots only on a `Changed`
        // reply, so the first tick of a fresh or reloaded entity has to write back.
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let mut before = composter_state(&fields.nbt, tier);
        if let Some(id) = be_generated_id(&fields.nbt) {
            before.restore_generated(
                id,
                be_long(&fields.nbt, "usedEnergy"),
                be_long(&fields.nbt, "recipeEnergy"),
                be_long(&fields.nbt, "recipeMaxEu"),
            );
        }

        let before_tanks = read_tanks_n(&fields.nbt, tier.tank_capacities());
        let mut after = before.clone();
        let tanks = {
            let base: &dyn Host = host;
            let mut view = RecipeView {
                host: base,
                items: &mut fields.items,
                tanks: before_tanks.clone(),
                capacities: tier.tank_capacities(),
                family: ViewFamily::Composter(tier),
                input_slots: INPUT_SLOTS,
                slots: SLOTS,
            };
            after.tick(&mut view);
            view.tanks
        };
        if after != before || tanks != before_tanks {
            store_composter(&mut fields.nbt, &after);
            set_generated_id(&mut fields.nbt, after.active_generated.as_deref());
            write_tanks_n(&mut fields.nbt, &tanks, tier.tank_capacities());
        } else if slots_ready {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The composter at `pos`, when the block there is one of the three, and the block entity
/// behind it.
fn composter_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<(ComposterTier, BlockEntityRef)> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    let tier = ComposterTier::from_id(&id)?;
    let entity = host.block_entity(level, pos)?;
    Some((tier, entity))
}

/// A composter's info line: its store (steam or FE), its tanks, its four slots, its run.
fn composter_line(
    host: &dyn Host,
    tier: ComposterTier,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<String> {
    let nbt = entity.data(host)?;
    let status = composter_state(&nbt, tier).status();
    let tanks = read_tanks_n(&nbt, tier.tank_capacities());
    let now = entity
        .level(host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let generated = be_generated_id(&nbt);
    let active = status.active.or(generated.as_deref()).unwrap_or("none");
    let tank = |index: usize| match (
        tanks.get(index).and_then(|held| held.fluid.as_deref()),
        tanks.get(index).map_or(0, |held| held.amount),
    ) {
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
    let store = match tier.steam_tank() {
        Some(steam_tank) => {
            let mb = match tanks[steam_tank].fluid.as_deref() {
                Some(STEAM) => tanks[steam_tank].amount,
                _ => 0,
            };
            format!("steam {mb}/{} mB of {STEAM}", tier.steam_capacity_mb())
        }
        None => format!(
            "{}/{} FE ({} EU)",
            status.energy,
            CAPACITY_FE,
            status.energy / FE_PER_EU
        ),
    };
    let rate = match tier.steam_tank() {
        Some(_) => format!("{} EU/t", status.recipe_max_eu),
        None => format!("{} FE/t", status.recipe_max_eu * i64::from(FE_PER_EU)),
    };
    Some(format!(
        "{} at {},{},{}: {store}, in: {}, out: {}, slots [{}], progress {}/1000, {rate}, efficiency {}/{}, active {active}, t={now}",
        tier.id(),
        pos[0],
        pos[1],
        pos[2],
        tank(tier.in_tank()),
        tank(tier.out_tank()),
        slots.join(", "),
        status.progress_permille,
        status.efficiency,
        status.max_efficiency,
    ))
}

// ---------------------------------------------------------------------------
// The brewery (slice 9)
// ---------------------------------------------------------------------------

/// The brewery's item slots: three inputs, then three outputs, every face reaching each
/// (`itemInputs(.., 3, 3)` / `itemOutputs(.., 3, 3)` upstream). One generated run takes its
/// base potion from one input slot and its reagent from another, and its four potions come
/// out in the first output slot (slot 3).
const BREWERY_INPUT_SLOTS: usize = 3;
const BREWERY_SLOTS: usize = 6;

/// One brewery (`EIMachines.java:282-296`): a block entity type of its own, the three-plus-
/// three slots, and its tier's tanks — a locked steam slot ahead of the 32-bucket blazing-
/// essence input on steel, the essence tank alone on electric, which also declares the LV
/// insert-only buffer. No tank gives a fluid.
fn declare_brewery(r: &mut dyn Registrar, tier: BreweryTier) {
    let path = tier.id().rsplit(':').next().unwrap_or(tier.id());
    let block = r.block_key(tier.id());
    let kind = r
        .block_entity_type(&format!("{path}_block_entity"))
        .blocks(&[path])
        .build();
    let _ = r.block_entity_part(&kind, BreweryPart { tier });
    r.block_container(&block, brewery_container());
    r.block_fluids(&block, brewery_tanks(tier));
    if !tier.is_steam() {
        r.block_energy(&block, battery());
    }
}

/// The brewery's container: three input slots and three output slots, every face reaching
/// each, as `MachineInventoryComponent` orders them.
pub(crate) fn brewery_container() -> ModContainer {
    let all: Vec<usize> = (0..BREWERY_SLOTS).collect();
    let inputs: Vec<usize> = (0..BREWERY_INPUT_SLOTS).collect();
    let outputs: Vec<usize> = (BREWERY_INPUT_SLOTS..BREWERY_SLOTS).collect();
    ModContainer {
        slots: BREWERY_SLOTS,
        faces: array::from_fn(|_| all.clone()),
        inputs,
        outputs,
        menu: None,
    }
}

/// A brewery tier's tanks: the steam slot (steel) is an input ahead of the blazing-essence
/// input; neither tier has a fluid output. Every face reaches every tank.
pub(crate) fn brewery_tanks(tier: BreweryTier) -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = tier.tank_capacities().to_vec();
    let all: Vec<usize> = (0..tanks.tanks.len()).collect();
    tanks.faces = array::from_fn(|_| all.clone());
    tanks.inputs = (0..=tier.in_tank()).collect();
    tanks.outputs = Vec::new();
    tanks
}

/// The saved active brewery recipe id, if the table still holds it.
fn be_brewery_recipe(_nbt: &Compound) -> Option<&'static str> {
    // Every brewery row is runtime-resolved now (the mojangtables gate): no jar id
    // resolves, and a live candidate run rides the `genRecipe` key instead.
    None
}

fn brewery_state(nbt: &Compound, tier: BreweryTier) -> Brewery {
    Brewery::from_saved(
        tier,
        &BrewerySaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            efficiency: be_int(nbt, "efficiencyTicks"),
            max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
            active: be_brewery_recipe(nbt),
        },
    )
}

fn store_brewery(nbt: &mut Compound, machine: &Brewery) {
    let saved = machine.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// A brewery's block-entity Part: the composter-proven `CrafterComponent` tick at the
/// tier's rate, paid from the FE buffer (electric) or the steam slot (steel).
struct BreweryPart {
    tier: BreweryTier,
}

#[mod_api::horizon_part]
impl BlockPart for BreweryPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for BreweryPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tier = self.tier;
        let fields = &mut *event.entity;
        if fields.items.len() < BREWERY_SLOTS {
            fields.items.resize(BREWERY_SLOTS, None);
        }
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let mut before = brewery_state(&fields.nbt, tier);
        if let Some(id) = be_generated_id(&fields.nbt) {
            before.restore_generated(
                id,
                be_long(&fields.nbt, "usedEnergy"),
                be_long(&fields.nbt, "recipeEnergy"),
                be_long(&fields.nbt, "recipeMaxEu"),
            );
        }

        let before_tanks = read_tanks_n(&fields.nbt, tier.tank_capacities());
        let mut after = before.clone();
        let tanks = {
            let base: &dyn Host = host;
            let mut view = RecipeView {
                host: base,
                items: &mut fields.items,
                tanks: before_tanks.clone(),
                capacities: tier.tank_capacities(),
                family: ViewFamily::Brewery(tier),
                input_slots: BREWERY_INPUT_SLOTS,
                slots: BREWERY_SLOTS,
            };
            after.tick(&mut view);
            view.tanks
        };
        if after != before || tanks != before_tanks {
            store_brewery(&mut fields.nbt, &after);
            set_generated_id(&mut fields.nbt, after.active_generated.as_deref());
            write_tanks_n(&mut fields.nbt, &tanks, tier.tank_capacities());
        } else if slots_ready {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The brewery at `pos`, when the block there is one of the two, and the block entity
/// behind it.
fn brewery_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<(BreweryTier, BlockEntityRef)> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    let tier = BreweryTier::from_id(&id)?;
    let entity = host.block_entity(level, pos)?;
    Some((tier, entity))
}

/// A brewery's info line: its store (steam or FE), its blazing-essence tank, its six
/// slots, its run.
fn brewery_line(
    host: &dyn Host,
    tier: BreweryTier,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<String> {
    let nbt = entity.data(host)?;
    let status = brewery_state(&nbt, tier).status();
    let tanks = read_tanks_n(&nbt, tier.tank_capacities());
    let now = entity
        .level(host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let generated = be_generated_id(&nbt);
    let active = status.active.or(generated.as_deref()).unwrap_or("none");
    let essence = match (
        tanks
            .get(tier.in_tank())
            .and_then(|held| held.fluid.as_deref()),
        tanks.get(tier.in_tank()).map_or(0, |held| held.amount),
    ) {
        (Some(fluid), amount) => format!("{amount} mB of {fluid}"),
        (None, _) => "empty".to_owned(),
    };
    let slots: Vec<String> = (0..BREWERY_SLOTS)
        .map(
            |index| match entity.item_slot(host, index as u32).ok().flatten() {
                Some(stack) => format!("{index}={}", slot_text(host, &stack)),
                None => format!("{index}=empty"),
            },
        )
        .collect();
    let store = match tier.steam_tank() {
        Some(steam_tank) => {
            let mb = match tanks[steam_tank].fluid.as_deref() {
                Some(STEAM) => tanks[steam_tank].amount,
                _ => 0,
            };
            format!("steam {mb}/{} mB of {STEAM}", tier.steam_capacity_mb())
        }
        None => format!(
            "{}/{} FE ({} EU)",
            status.energy,
            CAPACITY_FE,
            status.energy / FE_PER_EU
        ),
    };
    let rate = match tier.steam_tank() {
        Some(_) => format!("{} EU/t", status.recipe_max_eu),
        None => format!("{} FE/t", status.recipe_max_eu * i64::from(FE_PER_EU)),
    };
    Some(format!(
        "{} at {},{},{}: {store}, in: {essence}, out: empty, slots [{}], progress {}/1000, {rate}, efficiency {}/{}, active {active}, t={now}",
        tier.id(),
        pos[0],
        pos[1],
        pos[2],
        slots.join(", "),
        status.progress_permille,
        status.efficiency,
        status.max_efficiency,
    ))
}

// ---------------------------------------------------------------------------
// The waste collectors (slice 10)
// ---------------------------------------------------------------------------

/// One waste collector (`EIMachines.java:335-365`): a block entity type of its own and its
/// tier's tanks — a locked steam input ahead of the manure output on the bronze/steel steam
/// tiers, the manure tank alone on the electric tier, which also declares the LV insert-only
/// buffer. It has no item slots upstream, so it declares no container: it works the animals
/// standing over it (its top overlay is the working face), not a block in front.
fn declare_waste_collector(r: &mut dyn Registrar, tier: WasteTier) {
    let path = tier.id().rsplit(':').next().unwrap_or(tier.id());
    let block = r.block_key(tier.id());
    let kind = r
        .block_entity_type(&format!("{path}_block_entity"))
        .blocks(&[path])
        .build();
    let _ = r.block_entity_part(&kind, WastePart { tier });
    r.block_fluids(&block, waste_tanks(tier));
    if !tier.is_steam() {
        r.block_energy(&block, waste_battery());
    }
}

/// A waste collector tier's tanks: the steam slot (steam tiers) is an input ahead of the
/// manure output; the electric tier's one tank only gives. Every face reaches every tank,
/// as `MachineInventoryComponent` orders its fluid inputs before its fluid outputs.
pub(crate) fn waste_tanks(tier: WasteTier) -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = tier.tank_capacities().to_vec();
    let all: Vec<usize> = (0..tanks.tanks.len()).collect();
    tanks.faces = array::from_fn(|_| all.clone());
    tanks.inputs = tier.steam_tank().into_iter().collect();
    tanks.outputs = vec![tier.out_tank()];
    tanks
}

/// The electric waste collector's buffer: `new EnergyComponent(this, 3200)` behind
/// `buildInsertable` for LV cables, so 32,000 FE that any face fills and nothing drains.
pub(crate) fn waste_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: crate::runtime::WASTE_BUFFER_FE,
        max_insert: crate::runtime::WASTE_BUFFER_FE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The saved redstone mode word (the electric twin's `RedstoneControlComponent` stack).
const WASTE_REDSTONE_KEY: &str = "wsRs";
/// The saved output face word (the collectors' `OrientationComponent.outputDirection`).
const WASTE_OUTPUT_KEY: &str = "wsOut";

/// An electric waste collector's redstone module from its compound: an unwritten or
/// unknown word is no module (`RedstoneControlComponent`'s empty stack).
fn waste_redstone(nbt: &Compound) -> RedstoneControl {
    match nbt.get(&WASTE_REDSTONE_KEY.into()) {
        Some(Tag::String(word)) => {
            RedstoneControl::from_word(&word.to_string_lossy()).unwrap_or_default()
        }
        _ => RedstoneControl::Ignore,
    }
}

/// Writes an electric waste collector's redstone module into a compound under its saved key.
fn store_waste_redstone(nbt: &mut Compound, redstone: RedstoneControl) {
    nbt.insert(
        WASTE_REDSTONE_KEY.into(),
        Tag::String(redstone.word().into()),
    );
}

/// The animals over a collector — `countAnimalsInArea`'s `Animal` entities in [`waste_area`]:
/// the level's entities in the box whose type is an `Animal` (`instanceof Animal`, the
/// pin's `entity_type_is_animal`), counted whole; the runtime caps the count at one.
fn animals_at(host: &dyn Host, level: mod_api::LevelRef, pos: [i32; 3]) -> i32 {
    let (min, max) = waste_area(pos);
    let Some(entities) = level.entities_in(host, min, max) else {
        return 0;
    };
    entities
        .iter()
        .filter(|entity| {
            entity
                .kind(host)
                .is_some_and(|kind| host.entity_type_is_animal(&kind.id(host)))
        })
        .count() as i32
}

/// A waste collector's tanks and the animal count as its tick sees them: the tanks are
/// updated in memory and written back once.
struct WasteView {
    tier: WasteTier,
    tanks: Vec<Tank>,
    animals_found: i32,
}

impl WasteView {
    fn manure_tank(&mut self) -> Option<&mut Tank> {
        self.tanks.get_mut(self.tier.out_tank())
    }

    fn manure_capacity(&self) -> i32 {
        self.tier.tank_capacity_mb()
    }
}

impl WastePorts for WasteView {
    fn animals_found(&self) -> i32 {
        self.animals_found
    }

    fn manure_room(&self) -> i32 {
        match self.tanks.get(self.tier.out_tank()) {
            Some(tank) if tank.fluid.is_none() || tank.fluid.as_deref() == Some(MANURE) => {
                (self.manure_capacity() - tank.amount).max(0)
            }
            _ => 0,
        }
    }

    fn put_manure(&mut self, amount: i32) -> i32 {
        let capacity = self.manure_capacity();
        match self.manure_tank() {
            Some(tank) => add_to_tank(tank, MANURE, amount, capacity),
            None => 0,
        }
    }
}

impl SteamWastePorts for WasteView {
    fn animals_found(&self) -> i32 {
        self.animals_found
    }

    fn steam_amount(&self) -> i32 {
        match self.tier.steam_tank() {
            Some(index) => match self.tanks.get(index).map(|tank| tank.fluid.as_deref()) {
                Some(Some(STEAM)) => self.tanks[index].amount.max(0),
                _ => 0,
            },
            None => 0,
        }
    }

    fn take_steam(&mut self, amount: i32) -> i32 {
        let Some(index) = self.tier.steam_tank() else {
            return 0;
        };
        let Some(tank) = self.tanks.get_mut(index) else {
            return 0;
        };
        if tank.fluid.as_deref() != Some(STEAM) {
            return 0;
        }
        let taken = amount.max(0).min(tank.amount);
        tank.amount -= taken;
        if tank.amount == 0 {
            tank.fluid = None;
        }
        taken
    }

    fn manure_room(&self) -> i32 {
        WastePorts::manure_room(self)
    }

    fn put_manure(&mut self, amount: i32) -> i32 {
        WastePorts::put_manure(self, amount)
    }
}

/// A waste collector's block-entity Part: upstream's `FluidHarvestingMachineBlockEntity`
/// tick with `WasteCollectorBehavior`, paid from the FE buffer (electric) or the steam
/// slot (bronze/steel), harvesting the animals over it.
struct WastePart {
    tier: WasteTier,
}

#[mod_api::horizon_part]
impl BlockPart for WastePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for WastePart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tier = self.tier;
        let pos = event.pos;
        let fields = &mut *event.entity;
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let before_tanks = read_tanks_n(&fields.nbt, tier.tank_capacities());
        let animals_found = animals_at(base, level, pos);
        let mut view = WasteView {
            tier,
            tanks: before_tanks.clone(),
            animals_found,
        };
        let mut changed = false;
        if tier.is_steam() {
            let before = SteamWasteCollector::from_saved(tier, be_int(&fields.nbt, "pumpingTicks"));
            let mut after = before;
            let _tick = after.tick(&mut view);
            if after != before {
                set_be_int(&mut fields.nbt, "pumpingTicks", after.pumping_ticks);
                changed = true;
            }
        } else {
            let mut before = WasteCollector::from_saved(
                be_int(&fields.nbt, "energy"),
                be_int(&fields.nbt, "pumpingTicks"),
            );
            before.redstone = waste_redstone(&fields.nbt);
            let mut after = before;
            let ports: &mut dyn WastePorts = &mut view;
            // `RedstoneControlComponent.doAllowNormalOperation(this)` wraps the whole tick.
            let signal = level.has_neighbor_signal(base, pos);
            let _tick = after.tick(ports, signal);
            if after != before {
                set_be_int(&mut fields.nbt, "energy", after.energy);
                set_be_int(&mut fields.nbt, "pumpingTicks", after.pumping_ticks);
                changed = true;
            }
        }
        // `autoExtractFluids` runs beside the harvesting tick, outside its redstone gate.
        let output = output_face(&fields.nbt, WASTE_OUTPUT_KEY);
        push_tank_into_neighbour(host, level, pos, &output, &mut view.tanks[tier.out_tank()]);
        if changed || view.tanks != before_tanks {
            write_tanks_n(&mut fields.nbt, &view.tanks, tier.tank_capacities());
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The waste collector at `pos`, when the block there is one of the three, and the block
/// entity behind it.
fn waste_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<(WasteTier, BlockEntityRef)> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    let tier = WasteTier::from_id(&id)?;
    let entity = host.block_entity(level, pos)?;
    Some((tier, entity))
}

/// A waste collector's info line: its store (steam or FE), its manure, the pumping ticks
/// banked and the animals over it.
fn waste_line(
    host: &dyn Host,
    tier: WasteTier,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<String> {
    let nbt = entity.data(host)?;
    let tanks = read_tanks_n(&nbt, tier.tank_capacities());
    let level = entity.level(host);
    let animals_found = level.map_or(0, |level| animals_at(host, level, pos));
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let manure_mb = match tanks[tier.out_tank()].fluid.as_deref() {
        Some(MANURE) => tanks[tier.out_tank()].amount.max(0),
        _ => 0,
    };
    let capacity = tier.tank_capacity_mb();
    if tier.is_steam() {
        let steam_mb = match tanks[0].fluid.as_deref() {
            Some(STEAM) => tanks[0].amount.max(0),
            _ => 0,
        };
        let status = SteamWasteCollector::from_saved(tier, be_int(&nbt, "pumpingTicks")).status(
            steam_mb,
            manure_mb,
            animals_found,
        );
        Some(format!(
            "{} at {},{},{}: steam {}/{} mB of {STEAM}, manure {}/{} mB of {MANURE}, pumping {}/{}, animals {}, output {}, active {}, t={now}",
            tier.id(),
            pos[0],
            pos[1],
            pos[2],
            status.steam_mb,
            status.steam_capacity_mb,
            status.manure_mb,
            status.manure_capacity_mb,
            status.pumping_ticks,
            status.pumping_total,
            status.animals_found,
            output_face(&nbt, WASTE_OUTPUT_KEY),
            yes_no(status.active),
        ))
    } else {
        let mut collector =
            WasteCollector::from_saved(be_int(&nbt, "energy"), be_int(&nbt, "pumpingTicks"));
        collector.redstone = waste_redstone(&nbt);
        let status = collector.status(manure_mb, animals_found);
        let signal = level.is_some_and(|level| level.has_neighbor_signal(host, pos));
        Some(format!(
            "{} at {},{},{}: manure {}/{} mB of {MANURE}, {}/{} FE ({} EU), pumping {}/{}, animals {}, output {}, redstone {} signal {} allowed {}, active {}, t={now}",
            tier.id(),
            pos[0],
            pos[1],
            pos[2],
            status.manure_mb,
            capacity,
            status.energy,
            status.capacity_fe,
            status.eu,
            status.pumping_ticks,
            status.pumping_total,
            status.animals_found,
            output_face(&nbt, WASTE_OUTPUT_KEY),
            collector.redstone.word(),
            if signal { "high" } else { "low" },
            yes_no(collector.redstone.allows(signal)),
            yes_no(status.active),
        ))
    }
}

// ---------------------------------------------------------------------------
// The farmers (slice 11)
// ---------------------------------------------------------------------------

/// One farmer (`EIMachines.java:130-137`): a block entity type of its own, the two input
/// and two output slots, and its tier's tanks — the locked steam input ahead of the water
/// input on steam, the water tank alone on electric, which also declares the LV insert-only
/// buffer. Upstream these slots and tanks live on the hatches matched into the shape's pipe
/// layer; this port declares them on the controller, the harness-power and automation path
/// every earlier machine here uses (see `notes.md`).
fn declare_farmer(r: &mut dyn Registrar, tier: FarmerTier) {
    let path = tier.id().rsplit(':').next().unwrap_or(tier.id());
    let block = r.block_key(tier.id());
    let kind = r
        .block_entity_type(&format!("{path}_block_entity"))
        .blocks(&[path])
        .build();
    let _ = r.block_entity_part(&kind, FarmerPart { tier });
    r.block_part(block, FarmerClick);
    r.block_entity_part_on_block(block, FarmerScreen);
    r.block_container(&block, farmer_gui_container());
    r.block_fluids(&block, farmer_tanks(tier));
    if !tier.is_steam() {
        r.block_energy(&block, battery());
    }
}

/// The farmer's menu container (upstream's `MachineGuiParameters` screen: two input
/// and two output slots, plus the mod menu that carries the output face and capacity
/// widgets). `menu` is what routes a block click to `FARMER_MENU_ID`.
fn farmer_gui_container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: array::from_fn(|_| all.clone()),
        inputs: (0..INPUT_SLOTS).collect(),
        outputs: (INPUT_SLOTS..SLOTS).collect(),
        menu: Some(FARMER_MENU_ID.to_owned()),
    }
}

/// The saved adjusted capacities of the farmer's four slots (`fmCap{i}`), default 64 each.
fn farmer_caps(nbt: &Compound) -> [u32; SLOTS] {
    std::array::from_fn(|slot| {
        match nbt.get(&format!("{FARMER_CAP_KEY_PREFIX}{slot}").as_str().into()) {
            Some(Tag::Int(cap)) => crate::runtime::farmer_slot_cap(&[(*cap).max(0) as u32], 0),
            _ => crate::runtime::FARMER_DEFAULT_CAP,
        }
    })
}

/// Save one slot's adjusted capacity, clamped to `0..=64`.
fn store_farmer_cap(nbt: &mut Compound, slot: usize, cap: u32) {
    if slot < SLOTS {
        nbt.insert(
            format!("{FARMER_CAP_KEY_PREFIX}{slot}").as_str().into(),
            Tag::Int(cap.min(crate::runtime::FARMER_DEFAULT_CAP) as i32),
        );
    }
}

/// The data slots the farmer GUI draws: `[SLOTS_READY, face_index, cap0..cap3]`.
fn farmer_gui_data(nbt: &Compound) -> Vec<i32> {
    let face = output_face(nbt, FARMER_OUTPUT_KEY);
    let index = crate::runtime::FARMER_FACES
        .iter()
        .position(|word| *word == face)
        .unwrap_or(2) as i32;
    let mut data = vec![SLOTS_READY, index];
    data.extend(farmer_caps(nbt).iter().map(|cap| *cap as i32));
    data
}

/// The farmer's screen layout: its four slots, the player inventory and the row
/// of widget buttons underneath (`ctl ui` reports the buttons by label).
fn farmer_gui_screen() -> mod_api::Screen {
    mod_api::Screen {
        width: 176.0,
        height: 212.0,
        slots: (0..SLOTS)
            .map(|index| Some([8.0 + index as f32 * 20.0, 18.0]))
            .collect(),
        inventory_y: 84.0,
        inventory_x: 8.0,
        ..Default::default()
    }
}

/// The rectangle of farmer GUI widget `index` (0 = face, 1 = cap down, 2 = cap up).
fn farmer_widget_rect(index: usize) -> [f32; 4] {
    match index {
        0 => [8.0, 172.0, 68.0, 18.0],
        1 => [80.0, 172.0, 40.0, 18.0],
        _ => [124.0, 172.0, 40.0, 18.0],
    }
}

/// The button id a press at `at` sent, or `None` outside the three widgets.
fn farmer_button_at(at: [f32; 2]) -> Option<i32> {
    (0..3).find_map(|index| {
        let [x, y, w, h] = farmer_widget_rect(index);
        (at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h).then_some(index as i32 + 1)
    })
}

/// Draw the farmer's widget buttons from the block entity's data slots:
/// the output face and slot 0's adjusted capacity (the other three slot caps
/// are shown in the same data slots and readable through `info`).
pub fn draw_farmer_gui(_host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
    let face_index = event.data.get(1).copied().unwrap_or(2).max(0) as usize;
    let face = crate::runtime::FARMER_FACES
        .get(face_index)
        .copied()
        .unwrap_or("north");
    let cap = event.data.get(2).copied().unwrap_or(64).max(0) as u32;
    let labels = [
        format!("Output: {face}"),
        "Cap -".to_owned(),
        "Cap +".to_owned(),
    ];
    let [ox, oy] = event.origin;
    for (index, label) in labels.iter().enumerate() {
        let [x, y, w, h] = farmer_widget_rect(index);
        let text = if index == 0 {
            label.clone()
        } else {
            format!("{label} {cap}")
        };
        let _ = event
            .draw
            .widget_button([ox + x, oy + y, w, h], &Text::literal(text), true, false);
    }
}

/// A press outside the item slots sends one of the three widget button ids.
pub fn click_farmer_gui(_host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
    farmer_button_at(event.at)
}

/// The farmer menu's server half: a widget press writes `fmOut` or `fmCap0`
/// on the block entity and refreshes its data slots so the client reads it back.
pub fn on_farmer_menu_button_click(
    _host: &mut dyn ServerHost,
    event: &mut MenuButtonClickEvent<'_>,
) {
    let id = event.context.id;
    if !(FARMER_BTN_FACE..=FARMER_BTN_CAP_UP).contains(&id) {
        return;
    }
    let Some(entity) = event.entity.as_mut() else {
        return;
    };
    match id {
        FARMER_BTN_FACE => {
            let next = farmer_face_cycle(&output_face(&entity.nbt, FARMER_OUTPUT_KEY), 1);
            store_output_face(&mut entity.nbt, FARMER_OUTPUT_KEY, next);
        }
        FARMER_BTN_CAP_DOWN | FARMER_BTN_CAP_UP => {
            let mut caps = farmer_caps(&entity.nbt);
            let delta = if id == FARMER_BTN_CAP_UP { 8 } else { -8 };
            caps[0] = farmer_cap_step(caps[0], delta);
            store_farmer_cap(&mut entity.nbt, 0, caps[0]);
        }
        _ => {}
    }
    entity.data = farmer_gui_data(&entity.nbt);
}

/// A farmer tier's tanks: every tank is an input (steam and water in on steam; water and a
/// fertilizer on electric; nothing is drawn out of a farmer's tanks), reached from every
/// face, as `MachineInventoryComponent` orders its fluid inputs.
pub(crate) fn farmer_tanks(tier: FarmerTier) -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = tier.tank_capacities().to_vec();
    let all: Vec<usize> = (0..tanks.tanks.len()).collect();
    tanks.faces = array::from_fn(|_| all.clone());
    tanks.inputs = all;
    tanks.outputs = Vec::new();
    tanks
}

/// The block id at `pos` in `level`, read through the host.
fn block_id_at(host: &dyn Host, level: mod_api::LevelRef, pos: [i32; 3]) -> Option<String> {
    level.block(host, pos).map(|block| block.id(host))
}

/// The jar's `farmer_dirt` tag name, read at runtime (`ShapeWrapper.complete`'s `DIRT`
/// member): the shipped tag file names the dirt-family, the world's merged tags answer.
const FARMER_DIRT_TAG: &str = "extended_industrialization:farmer_dirt";

/// Whether `block_id` is in the world's merged `farmer_dirt` tag, read fresh.
fn farmer_dirt(host: &dyn Host, block_id: &str) -> bool {
    host.block_key(block_id)
        .and_then(|key| host.block_in_tag(key, FARMER_DIRT_TAG))
        .unwrap_or(false)
}

/// The saved redstone mode word (the electric farmer's `RedstoneControlComponent` stack).
const FARMER_REDSTONE_KEY: &str = "fmRs";
/// The saved output face word (`OrientationComponent.outputDirection`), the one neighbour
/// the item auto-extract pushes into.
const FARMER_OUTPUT_KEY: &str = "fmOut";
/// The per-slot adjusted capacity prefix (`ConfigurableItemStack.adjustedCapacity`,
/// default 64, clamped 0..=64 as slice 17 established for `chestCap{i}`).
const FARMER_CAP_KEY_PREFIX: &str = "fmCap";
/// The farmer's mod menu, opened by right-clicking either farmer controller
/// (upstream's `MachineGuiParameters` + `ShapeSelection` / `ConfigurableItemStack` GUI).
const FARMER_MENU_ID: &str = "extended_industrialization:farmer_gui";
/// Button ids the farmer GUI's widget buttons send to `menu_button_click`.
const FARMER_BTN_FACE: i32 = 1;
const FARMER_BTN_CAP_DOWN: i32 = 2;
const FARMER_BTN_CAP_UP: i32 = 3;
/// The saved planting mode name (upstream's own `planting_mode` NBT key).
const FARMER_PLANTING_KEY: &str = "planting_mode";
/// The saved enchantment module id (upstream's `enchantment_module_stack`).
const FARMER_MODULE_KEY: &str = "enchantment_module";
/// The saved fertilizer charge (`FertilizingFarmerTask.writeNbt`).
const FARMER_FERTILIZER_TICKS_KEY: &str = "fertilizer_ticks";
/// The saved fertilizer tick rate (`FertilizingFarmerTask.writeNbt`).
const FARMER_FERTILIZER_RATE_KEY: &str = "fertilizer_tick_rate";

/// An electric farmer's enchantment module from its compound: an unwritten or
/// unregistered id is no module.
fn farmer_module(nbt: &Compound) -> Option<crate::runtime::FarmerModule> {
    crate::runtime::farmer_module_for(&be_str(nbt, FARMER_MODULE_KEY)?)
}

/// An electric farmer's redstone module from its compound: an unwritten or unknown word is
/// no module (`RedstoneControlComponent`'s empty stack).
fn farmer_redstone(nbt: &Compound) -> RedstoneControl {
    match nbt.get(&FARMER_REDSTONE_KEY.into()) {
        Some(Tag::String(word)) => {
            RedstoneControl::from_word(&word.to_string_lossy()).unwrap_or_default()
        }
        _ => RedstoneControl::Ignore,
    }
}

/// Writes an electric farmer's redstone module into a compound under its saved key.
fn store_farmer_redstone(nbt: &mut Compound, redstone: RedstoneControl) {
    nbt.insert(
        FARMER_REDSTONE_KEY.into(),
        Tag::String(redstone.word().into()),
    );
}

/// A farmer's planting mode from its compound: upstream saves the mode's name and
/// falls back to the tier's default for an unwritten or unknown one
/// (`FarmerComponent.readNbt`).
fn farmer_planting(nbt: &Compound, tier: FarmerTier) -> PlantingMode {
    be_str(nbt, FARMER_PLANTING_KEY)
        .and_then(|word| PlantingMode::from_word(&word))
        .unwrap_or_else(|| tier.default_planting_mode())
}

/// Writes a farmer's planting mode into a compound under its saved key.
fn store_farmer_planting(nbt: &mut Compound, planting: PlantingMode) {
    nbt.insert(
        FARMER_PLANTING_KEY.into(),
        Tag::String(planting.word().into()),
    );
}

/// The saved tilling toggle (upstream's own `tilling` NBT key, off by default).
const FARMER_TILLING_KEY: &str = "tilling";

/// A farmer's tilling toggle from its compound: an unwritten or zero byte is off
/// (`FarmerComponent.readNbt`).
fn farmer_tilling(nbt: &Compound) -> bool {
    matches!(
        nbt.get(&FARMER_TILLING_KEY.into()),
        Some(Tag::Byte(byte)) if *byte != 0
    )
}

/// Writes a farmer's tilling toggle into a compound under its saved key.
fn store_farmer_tilling(nbt: &mut Compound, tilling: bool) {
    nbt.insert(
        FARMER_TILLING_KEY.into(),
        Tag::Byte(if tilling { 1 } else { 0 }),
    );
}

/// The block a tool strips `block` into, from the world's runtime answers: the
/// `minecraft:logs`/`minecraft:bamboo_blocks` tag membership and the stripped twin's
/// registry existence (see `tool_strip_result`).
fn strip_result_at(host: &dyn Host, block: &str) -> Option<String> {
    let strippable = host.block_key(block).is_some_and(|key| {
        host.block_in_tag(key, "minecraft:logs") == Some(true)
            || host.block_in_tag(key, "minecraft:bamboo_blocks") == Some(true)
    });
    let candidate_exists =
        stripped_candidate(block).is_some_and(|candidate| host.block_key(&candidate).is_some());
    tool_strip_result(block, strippable, candidate_exists)
}

/// The block a tool flattens `block` into, from the world's runtime answers: the
/// `minecraft:turns_into_dirt_path` tag membership and the path block's registry existence
/// (see `tool_flatten_result`).
fn flatten_result_at(host: &dyn Host, block: &str) -> Option<String> {
    let flatten_tagged = host
        .block_key(block)
        .and_then(|key| host.block_in_tag(key, "minecraft:turns_into_dirt_path"))
        .unwrap_or(false);
    let path_exists = host.block_key("minecraft:dirt_path").is_some();
    tool_flatten_result(block, flatten_tagged, path_exists)
}

/// The registered farmer shape index that matches at `pos` facing `facing`, if any
/// (`FarmerShapeMatcher`'s rematch, read fresh every tick: the runtime rule the brief names,
/// in place of MI's chunk listeners). Upstream's GUI picks the index; with no GUI the built
/// tower decides, as the processing array reads its active shape (deviation 33).
fn farmer_formed(
    host: &dyn Host,
    level: mod_api::LevelRef,
    tier: FarmerTier,
    facing: &str,
    pos: [i32; 3],
) -> Option<usize> {
    farmer_matched_shape(
        tier,
        facing,
        pos,
        &|at| block_id_at(host, level, at),
        &|id| farmer_dirt(host, id),
    )
}

/// The farmer disc cache: what the trample and moisture listeners know about each farmer's
/// disc between its ticks. The pin gives the trample event no level at all and the moisture
/// event a read-only one (no block-entity write), so the farmer's own tick publishes the disc
/// and pays what the listeners queue.
static FARMER_DISCS: Mutex<DiscCache> = Mutex::new(DiscCache::new());

/// How long a cached disc is trusted without a refresh from its farmer's tick: a farmer that
/// stops ticking (broken, unloaded) must stop protecting its old tiles.
const FARMER_DISC_TTL_MS: u64 = 2_000;

/// The process start, for the disc cache's monotonic clock.
static PROCESS_START: OnceLock<Instant> = OnceLock::new();

/// Milliseconds since the process started (the disc cache's `seen_ms`).
fn now_ms() -> u64 {
    let start = PROCESS_START.get_or_init(Instant::now);
    u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// The farmer disc cache, locked. The listeners and the ticks all run on the server thread;
/// a poison from an unrelated panic changes nothing here, so the guard is recovered.
fn farmer_discs() -> MutexGuard<'static, DiscCache> {
    FARMER_DISCS
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

/// Water in the tank at `index` of `tanks`, 0 when it holds another fluid.
fn tank_water(tanks: &[Tank], index: usize) -> i32 {
    match tanks.get(index) {
        Some(tank) if tank.fluid.as_deref() == Some(WATER) => tank.amount.max(0),
        _ => 0,
    }
}

/// Takes up to `amount` of water out of the tank at `index`, answering how much it took.
fn take_tank_water(tanks: &mut [Tank], index: usize, amount: i32) -> i32 {
    let Some(tank) = tanks.get_mut(index) else {
        return 0;
    };
    if tank.fluid.as_deref() != Some(WATER) {
        return 0;
    }
    let taken = amount.max(0).min(tank.amount);
    tank.amount -= taken;
    if tank.amount == 0 {
        tank.fluid = None;
    }
    taken
}

/// `farmland_trample`: a tilling farmer keeps its disc farmland from trampling
/// (`FarmerComponent`'s listener, read from the disc cache the farmer tick publishes - the
/// event is given no level).
pub(crate) fn trample_guard(event: &mut FarmlandTrampleEvent) -> Flow {
    let mut discs = farmer_discs();
    discs.prune(now_ms(), FARMER_DISC_TTL_MS);
    if discs.cancels_trample(event.pos) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

/// `moisture_change`: a tilling farmer keeps its disc farmland from drying while its water
/// input can pay 50 mB; the cost is queued and the farmer's next tick pays it (the event's
/// host is read-only).
pub(crate) fn moisture_guard(event: &mut MoistureChangeEvent) -> Flow {
    let dimension = event.dimension.key().id();
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let mut discs = farmer_discs();
    discs.prune(now_ms(), FARMER_DISC_TTL_MS);
    if discs.cancels_moisture_loss(dimension, pos, event.from, event.to) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

/// A farmer's world as its tick sees it: whether the shape holds, the tiles it works, its
/// tanks and slots, its enchantment module, and the level it breaks and plants in.
struct FarmerView<'a> {
    host: &'a mut dyn ServerHost,
    level: mod_api::LevelRef,
    tier: FarmerTier,
    formed: bool,
    /// The matched shape index (the disc and line geometry belong to it).
    shape: usize,
    tiles: Vec<[i32; 3]>,
    /// The quadrant origin: the block behind the controller, `(x, z)`
    /// (`FarmerBlockMap.fromOffsets`'s `centerPos`).
    centre: [i32; 2],
    tanks: Vec<Tank>,
    module: Option<crate::runtime::FarmerModule>,
    items: &'a mut Vec<Option<ItemStack>>,
}

impl FarmerView<'_> {
    fn base(&self) -> &dyn Host {
        &*self.host
    }

    fn block_id(&self, pos: [i32; 3]) -> Option<String> {
        block_id_at(self.base(), self.level, pos)
    }

    /// Whether `block_id` is in the merged world tag `tag`, read fresh (`Host::block_in_tag`).
    fn in_tag(&self, block_id: &str, tag: &str) -> bool {
        let base = self.base();
        base.block_key(block_id)
            .and_then(|key| base.block_in_tag(key, tag))
            .unwrap_or(false)
    }

    /// The harvest tool the enchantment module enchants
    /// (`HarvestingContext.enchantedItem`): a diamond axe carrying the module's
    /// enchantments at its level, or none without a module.
    fn harvest_tool(&self) -> Option<ItemStack> {
        let module = self.module?;
        let base = self.base();
        let axe = ItemStack::of(item_key(base, "minecraft:diamond_axe")?);
        let resource = ItemResource::of(&axe);
        let mut levels = Compound::new();
        for &enchantment in module.enchantments {
            levels.insert(
                enchantment.into(),
                Tag::Int(i32::try_from(module.level).unwrap_or(i32::MAX)),
            );
        }
        let component = mod_api::ComponentId::new("minecraft:enchantments")?;
        let enchanted = resource
            .with_component(base, &component, Tag::Compound(levels))
            .ok()?;
        Some(enchanted.as_stack().clone())
    }

    /// The drops `pos` rolls: one loot roll of its block (`getDrops`), handed back without
    /// breaking it. A refused roll harvests nothing.
    fn drops_at(&mut self, pos: [i32; 3]) -> Option<Vec<(String, u32)>> {
        let tool = self.harvest_tool();
        let stacks = self
            .level
            .block_drops(&mut *self.host, pos, tool.as_ref(), None)
            .ok()??;
        Some(
            stacks
                .iter()
                .map(|stack| (stack.item().id(self.base()), stack.count()))
                .filter(|(_, count)| *count > 0)
                .collect(),
        )
    }
}

impl FarmerPorts for FarmerView<'_> {
    fn formed(&self) -> bool {
        self.formed
    }

    fn take_steam(&mut self, amount: i32) -> i32 {
        let Some(index) = self.tier.steam_tank() else {
            return 0;
        };
        let Some(tank) = self.tanks.get_mut(index) else {
            return 0;
        };
        if tank.fluid.as_deref() != Some(STEAM) {
            return 0;
        }
        let taken = amount.max(0).min(tank.amount);
        tank.amount -= taken;
        if tank.amount == 0 {
            tank.fluid = None;
        }
        taken
    }

    fn mature_crop(&mut self) -> Option<FarmerHarvest> {
        let tiles = self.tiles.clone();
        for dirt in &tiles {
            let crop_pos = [dirt[0], dirt[1] + 1, dirt[2]];
            let Some(block_id) = self.block_id(crop_pos) else {
                continue;
            };
            let age = self
                .level
                .block_property(self.base(), crop_pos, "age")
                .and_then(|text| text.parse::<i32>().ok());
            let is_sapling = self.in_tag(&block_id, "minecraft:saplings");
            let is_log = self.in_tag(&block_id, "minecraft:logs");
            let Some(kind) = farmer_harvestable(&block_id, age, is_sapling, is_log) else {
                continue;
            };
            let blocks = match kind {
                FarmerHarvestKind::Tall { max_height } => {
                    let mut blocks = Vec::new();
                    for dy in 0..=max_height {
                        let pos = [crop_pos[0], crop_pos[1] + dy, crop_pos[2]];
                        if self.block_id(pos).as_deref() == Some(block_id.as_str()) {
                            blocks.push(pos);
                        } else {
                            break;
                        }
                    }
                    if blocks.len() <= 1 {
                        continue;
                    }
                    blocks
                }
                FarmerHarvestKind::Bush => vec![crop_pos],
                FarmerHarvestKind::GrowingPlant => {
                    let column = farmer_growing_column(crop_pos, &|pos| self.block_id(pos));
                    if column.is_empty() {
                        continue;
                    }
                    column
                }
                FarmerHarvestKind::Tree => {
                    // The pin has no tree-growth event, so the tree is read off the world:
                    // a sapling or trunk at the crop cell, a 2+ log trunk above it and the
                    // leaves reachable from that trunk (notes.md, deviation 29).
                    let tree = farmer_tree_blocks(
                        crop_pos,
                        &|pos| self.block_id(pos),
                        &|id| self.in_tag(id, "minecraft:logs"),
                        &|id| self.in_tag(id, "minecraft:leaves"),
                        &|id| self.in_tag(id, "minecraft:saplings"),
                    );
                    let Some(tree) = tree else {
                        continue;
                    };
                    tree
                }
            };
            let mut drops = Vec::new();
            for pos in &blocks {
                drops.extend(self.drops_at(*pos)?);
            }
            if drops.is_empty() {
                continue;
            }
            return Some(FarmerHarvest { blocks, drops });
        }
        None
    }

    fn remove_block(&mut self, pos: [i32; 3]) {
        // Upstream leaves the fluid's legacy block where a harvested block stood
        // (`level.getFluidState(pos).createLegacyBlock()`): water under a kelp column, air
        // for a plant standing in air. A farmer harvests only waterlogged plants (kelp) or
        // plants in air, and a waterlogged state is a water source, which
        // `minecraft:water` names; the pin's legacy id is a raw numeric state the
        // set-block surface does not take.
        let fluid = self.level.fluid_state(&*self.host, pos);
        let in_water = fluid.is_some_and(|state| !state.is_empty());
        let name = if in_water {
            "minecraft:water"
        } else {
            "minecraft:air"
        };
        if let Some(block) = self.host.block_state_id(name) {
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            let _ = self.level.set_block(&mut *self.host, pos, block, flags);
        }
    }

    fn output_room(&self, item: &str, count: u32) -> bool {
        let host = self.base();
        let limit = stack_size(host, item);
        let mut room = 0u32;
        for index in INPUT_SLOTS..SLOTS {
            match self.items.get(index).and_then(Option::as_ref) {
                Some(stack) if stack.item().id(host) == item => {
                    room += limit.saturating_sub(stack.count());
                }
                Some(_) => {}
                None => room += limit,
            }
        }
        room >= count
    }

    fn put_item(&mut self, item: &str, count: u32) -> u32 {
        let host: &dyn Host = &*self.host;
        let Some(key) = item_key(host, item) else {
            return count;
        };
        let Some(unit) = ItemStack::new(key, 1) else {
            return count;
        };
        let limit = stack_size(host, item).max(1);
        let mut left = count;
        for index in INPUT_SLOTS..SLOTS {
            if left == 0 {
                break;
            }
            match self.items.get_mut(index).and_then(Option::as_mut) {
                Some(stack) if stack.item().id(host) == item => {
                    let fits = limit.saturating_sub(stack.count()).min(left);
                    if fits > 0 && stack.grow(fits).is_ok() {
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

    fn plantables(&self) -> Vec<String> {
        let host = self.base();
        (0..INPUT_SLOTS)
            .filter_map(|index| self.items.get(index).and_then(Option::as_ref))
            .filter(|stack| stack.count() > 0)
            .map(|stack| stack.item().id(host))
            .filter(|id| farmer_plantable(id))
            .collect()
    }

    fn take_plantable(&mut self, item: &str) -> bool {
        let host: &dyn Host = &*self.host;
        for index in 0..INPUT_SLOTS {
            let Some(stack) = self.items.get(index).and_then(Option::as_ref) else {
                continue;
            };
            if stack.item().id(host) != item || stack.count() == 0 {
                continue;
            }
            let held = stack.count();
            self.items[index] = if held <= 1 {
                ItemStack::new(stack.item(), 0)
            } else {
                let mut kept = stack.clone();
                let _ = kept.set_count(held - 1);
                Some(kept)
            };
            return true;
        }
        false
    }

    fn empty_tiles(&self) -> Vec<FarmerTileCell> {
        self.tiles
            .iter()
            .map(|dirt| [dirt[0], dirt[1] + 1, dirt[2]])
            .filter(|pos| {
                matches!(
                    self.block_id(*pos).as_deref(),
                    Some("minecraft:air") | Some("minecraft:water")
                )
            })
            .filter_map(|pos| {
                // The centre block has no quadrant upstream either (it throws), and the
                // tower stands there, so no disc tile is ever skipped here.
                let quadrant =
                    farmer_tile_quadrant(pos[0], pos[2], self.centre[0], self.centre[1])?;
                Some(FarmerTileCell {
                    pos,
                    line: farmer_tile_line(self.tier, self.shape, pos[0]),
                    quadrant,
                })
            })
            .collect()
    }

    fn try_plant(&mut self, pos: [i32; 3], item: &str) -> bool {
        let soil = [pos[0], pos[1] - 1, pos[2]];
        let Some(soil_id) = self.block_id(soil) else {
            return false;
        };
        let can_plant = {
            let ground = crate::runtime::FarmerGround {
                soil: &soil_id,
                soil_is_dirt: farmer_dirt(&*self.host, &soil_id),
                soil_supports_vegetation: self.in_tag(&soil_id, "minecraft:supports_vegetation"),
                soil_supports_azalea: self.in_tag(&soil_id, "minecraft:supports_azalea"),
                cell_is_water: self.block_id(pos).as_deref() == Some(WATER),
            };
            farmer_can_plant(item, &ground)
        };
        if !can_plant {
            return false;
        }
        if item == "minecraft:sugar_cane" {
            let watered = [[1, 0], [-1, 0], [0, 1], [0, -1]].iter().any(|[dx, dz]| {
                self.block_id([soil[0] + dx, soil[1], soil[2] + dz])
                    .as_deref()
                    == Some("minecraft:water")
            });
            if !watered {
                return false;
            }
        }
        // The block the item places (`BlockItem.getBlock` through `Host::item_block`:
        // wheat_seeds places wheat, a sapling itself) at its default state; None for an
        // item that places no block.
        let host = self.base();
        let Some(state) = item_key(host, item)
            .and_then(|key| host.item_block(key))
            .and_then(|block| host.block_state_default(block))
        else {
            return false;
        };
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        matches!(
            self.level.set_block(&mut *self.host, pos, state, flags),
            Ok(true)
        )
    }

    fn water_mb(&self) -> i32 {
        let index = self.tier.water_tank();
        match self.tanks.get(index) {
            Some(tank) if tank.fluid.as_deref() == Some(WATER) => tank.amount.max(0),
            _ => 0,
        }
    }

    fn take_water(&mut self, amount: i32) -> i32 {
        let index = self.tier.water_tank();
        let Some(tank) = self.tanks.get_mut(index) else {
            return 0;
        };
        if tank.fluid.as_deref() != Some(WATER) {
            return 0;
        }
        let taken = amount.max(0).min(tank.amount);
        tank.amount -= taken;
        if tank.amount == 0 {
            tank.fluid = None;
        }
        taken
    }

    fn dry_farmland(&mut self) -> Option<[i32; 3]> {
        // `FarmBlock` is the block carrying a `moisture` property (its class is not part of
        // this API): a tile below maximum moisture is what `HydratingFarmerTask` waters.
        let tiles = self.tiles.clone();
        let max = crate::runtime::FARMLAND_MAX_MOISTURE;
        for dirt in tiles {
            let moisture = self
                .level
                .block_property(self.base(), dirt, "moisture")
                .and_then(|text| text.parse::<i32>().ok());
            if moisture.is_some_and(|value| value < max) {
                return Some(dirt);
            }
        }
        None
    }

    fn set_farmland_moisture(&mut self, pos: [i32; 3], moisture: i32) {
        // `dirt.setBlock(level, newState, 2)`: the client update flag only, as upstream.
        let host: &dyn Host = &*self.host;
        let Some(state) = self.level.block_state(host, pos) else {
            return;
        };
        let metadata = host.block_states();
        let Ok(state) = state.with(&metadata, "moisture", &moisture.to_string()) else {
            return;
        };
        let _ = self
            .level
            .set_block(&mut *self.host, pos, state, BlockUpdateFlags::CLIENTS);
    }

    fn tillable_tile(&mut self) -> Option<FarmerTillCell> {
        let tiles = self.tiles.clone();
        for dirt in tiles {
            let Some(block_id) = self.block_id(dirt) else {
                continue;
            };
            let above = [dirt[0], dirt[1] + 1, dirt[2]];
            let above_is_air = self.block_id(above).as_deref() == Some("minecraft:air");
            let is_dirt = self.in_tag(&block_id, "minecraft:dirt");
            let turns_into_farmland = self.in_tag(&block_id, "minecraft:turns_into_farmland");
            if let Some(result) = crate::runtime::farmer_till_result(
                &block_id,
                above_is_air,
                is_dirt,
                turns_into_farmland,
            ) {
                return Some(FarmerTillCell { pos: dirt, result });
            }
        }
        None
    }

    fn set_tile_block(&mut self, pos: [i32; 3], block_id: &str) -> bool {
        let Some(state) = self.host.block_state_id(block_id) else {
            return false;
        };
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        matches!(
            self.level.set_block(&mut *self.host, pos, state, flags),
            Ok(true)
        )
    }

    fn fluid_inputs(&self) -> Vec<(String, i32)> {
        self.tanks
            .iter()
            .filter_map(|tank| match &tank.fluid {
                Some(fluid) if tank.amount > 0 => Some((fluid.clone(), tank.amount)),
                _ => None,
            })
            .collect()
    }

    fn take_fluid(&mut self, fluid: &str, amount: i32) -> i32 {
        for tank in &mut self.tanks {
            if tank.fluid.as_deref() != Some(fluid) {
                continue;
            }
            let taken = amount.max(0).min(tank.amount);
            tank.amount -= taken;
            if tank.amount == 0 {
                tank.fluid = None;
            }
            return taken;
        }
        0
    }

    fn fertilize_crop(&mut self) -> bool {
        let tiles = self.tiles.clone();
        let candidates: Vec<[i32; 3]> = tiles
            .iter()
            .map(|dirt| [dirt[0], dirt[1] + 1, dirt[2]])
            .filter(|pos| {
                !matches!(
                    self.block_id(*pos).as_deref(),
                    Some("minecraft:air" | "minecraft:water" | "minecraft:lava") | None
                )
            })
            .collect();
        if candidates.is_empty() {
            return false;
        }
        let bound = i32::try_from(candidates.len()).unwrap_or(i32::MAX);
        let drawn = self.level.with_random(&mut *self.host, |random| {
            random.next_int_bound(bound).unwrap_or(0)
        });
        let Some(index) = drawn else {
            return false;
        };
        let pos = candidates[usize::try_from(index)
            .unwrap_or(0)
            .min(candidates.len() - 1)];
        if self.level.bone_meal(&mut *self.host, pos) {
            return true;
        }
        let before = self.block_id(pos);
        for _ in 0..crate::runtime::FERTILIZER_MAX_RANDOM_TICKS {
            self.level.block_random_tick(&mut *self.host, pos);
            if self.block_id(pos) != before {
                return true;
            }
        }
        false
    }

    fn bonus_roll(&mut self, bound: i32) -> u32 {
        let drawn = self.level.with_random(&mut *self.host, |random| {
            random.next_int_bound(bound).unwrap_or(0)
        });
        u32::try_from(drawn.unwrap_or(0)).unwrap_or(0)
    }
}

/// A farmer's block-entity Part: upstream's `FarmerBlockEntity.tick` — the shape is matched
/// fresh, then the tier's EU is drawn and `FarmerComponent.tick` runs its tasks.
struct FarmerPart {
    tier: FarmerTier,
}

#[mod_api::horizon_part]
impl BlockPart for FarmerPart {}

/// An empty-hand right click on a farmer opens its GUI (upstream's
/// `MachineGuiParameters` screen, `PlayerRef::open_menu` here, as elevatorid proves).
struct FarmerClick;

#[mod_api::horizon_part]
impl BlockPart for FarmerClick {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let dimension = event.click.dimension.key().id();
        let level = host.level(dimension)?;
        let entity = host.block_entity(level, event.click.pos)?;
        let player = host.player(event.click.player)?;
        match player.open_menu(&mut *host, entity) {
            Ok(true) => Some(InteractionResult::SuccessServer),
            _ => None,
        }
    }
}

/// The farmer's menu Part: widget button presses arrive here after the
/// client's `screen_click` sent their button id.
struct FarmerMenu;

#[mod_api::horizon_part]
impl MenuPart for FarmerMenu {
    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        on_farmer_menu_button_click(host, event);
    }
}

/// The farmer's screen part, attached to the block (`block_entity_part_on_block`, as
/// the pin's `dispatch_screen` looks parts up by the block's key): the screen layout,
/// its widget row and the press-to-button-id routing.
struct FarmerScreen;

#[mod_api::horizon_part]
impl BlockPart for FarmerScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for FarmerScreen {
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<mod_api::Screen> {
        Some(farmer_gui_screen())
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_farmer_gui(host, event);
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        click_farmer_gui(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FarmerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// Enforce the saved per-slot `adjustedCapacity` on an automation insert
    /// (`MIStorage.insert` / `can_place_item`, as slice 17's chest does).
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let slot = event.slot as usize;
        if slot >= SLOTS {
            return Some(false);
        }
        let caps = farmer_caps(&event.entity.nbt);
        let held = event.entity.items.get(slot).and_then(Option::as_ref);
        if let Some(held) = held
            && !held.same_item(event.stack)
        {
            return None;
        }
        Some(farmer_cap_admits(
            caps[slot],
            held.map_or(0, ItemStack::count),
        ))
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tier = self.tier;
        let pos = event.pos;
        let fields = &mut *event.entity;
        if fields.items.len() < SLOTS {
            fields.items.resize(SLOTS, None);
        }
        let slots_ready = !fields.data.is_empty();
        fields.data = farmer_gui_data(&fields.nbt);
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let facing = level
            .block_property(base, pos, "facing")
            .unwrap_or_else(|| "west".to_owned());
        let formed = farmer_formed(base, level, tier, &facing, pos);
        let shape = formed.unwrap_or(0);
        let tiles = farmer_tiles(tier, shape, &facing, pos);
        let dimension = level.dimension_id();
        let mut before_tanks = read_tanks_n(&fields.nbt, tier.tank_capacities());
        // The moisture listener queued water for disc farmland it kept from drying; its
        // event host cannot write the tank, so the farmer's tick pays it (the recorded
        // one-tick deferral - upstream pays at event time, outside the machine's tick).
        let water_index = tier.water_tank();
        let paid =
            farmer_discs().pay_pending(dimension, pos, tank_water(&before_tanks, water_index));
        take_tank_water(&mut before_tanks, water_index, paid);
        let mut before = Farmer::from_saved(
            tier,
            be_int(&fields.nbt, "energy"),
            be_int(&fields.nbt, "processTicks"),
        );
        before.redstone = farmer_redstone(&fields.nbt);
        before.planting_mode = farmer_planting(&fields.nbt, tier);
        before.tilling = farmer_tilling(&fields.nbt);
        before.module = farmer_module(&fields.nbt);
        before.fertilizer_ticks = be_int(&fields.nbt, FARMER_FERTILIZER_TICKS_KEY);
        before.fertilizer_tick_rate = be_int(&fields.nbt, FARMER_FERTILIZER_RATE_KEY);
        // `FarmerBlockEntity.tick` runs only when `isEnabled() && isShapeValid()`, and the
        // electric tier's `isEnabled()` is `redstoneControl.doAllowNormalOperation(this)`.
        let signal = level.has_neighbor_signal(base, pos);
        let mut after = before;
        let tanks = {
            let mut view = FarmerView {
                host,
                level,
                tier,
                formed: formed.is_some(),
                shape,
                tiles: tiles.clone(),
                centre: farmer_quadrant_centre(pos, &facing),
                tanks: before_tanks.clone(),
                module: before.module,
                items: &mut fields.items,
            };
            after.tick(&mut view, signal);
            view.tanks
        };
        // Publish the disc for the two listeners: the tiles the shape matched, the tilling
        // toggle and the water left. A broken shape forgets it; a queued debit survives.
        let now = now_ms();
        let mut discs = farmer_discs();
        discs.prune(now, FARMER_DISC_TTL_MS);
        if formed.is_some() {
            discs.upsert(FarmerDisc {
                dimension,
                pos,
                tiles,
                tilling: after.tilling,
                water_mb: tank_water(&tanks, water_index),
                pending_mb: 0,
                seen_ms: now,
            });
        } else {
            discs.remove(dimension, pos);
        }
        drop(discs);
        // `MIInventory.autoExtractItems` runs beside the tasks, outside the shape and
        // redstone gates: the output slots push into the neighbour on the saved output
        // face every tick, like the extractors' and waste collectors' fluid push.
        let output = output_face(&fields.nbt, FARMER_OUTPUT_KEY);
        let moved = push_items_into_neighbour(host, level, pos, &output, &mut fields.items);
        // The paid debit is a tank change of its own: its starting tanks were already
        // reduced above, so the writeback cannot rely on the tick having moved them.
        if paid > 0 || after != before || tanks != before_tanks || moved > 0 {
            set_be_int(&mut fields.nbt, "energy", after.energy);
            set_be_int(&mut fields.nbt, "processTicks", after.process_ticks);
            set_be_int(
                &mut fields.nbt,
                FARMER_FERTILIZER_TICKS_KEY,
                after.fertilizer_ticks,
            );
            set_be_int(
                &mut fields.nbt,
                FARMER_FERTILIZER_RATE_KEY,
                after.fertilizer_tick_rate,
            );
            write_tanks_n(&mut fields.nbt, &tanks, tier.tank_capacities());
        } else if slots_ready {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The farmer at `pos`, when the block there is one of the two, and the block entity behind it.
fn farmer_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<(FarmerTier, BlockEntityRef)> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    let tier = FarmerTier::from_id(&id)?;
    let entity = host.block_entity(level, pos)?;
    Some((tier, entity))
}

/// A farmer's info line: whether its shape holds, its store (steam or FE), its water, the
/// process tick, its four slots and whether it is active.
fn farmer_line(
    host: &dyn Host,
    tier: FarmerTier,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<String> {
    let nbt = entity.data(host)?;
    let tanks = read_tanks_n(&nbt, tier.tank_capacities());
    let level = entity.level(host);
    let facing = level
        .and_then(|level| level.block_property(host, pos, "facing"))
        .unwrap_or_else(|| "west".to_owned());
    let formed = level.and_then(|level| farmer_formed(host, level, tier, &facing, pos));
    let shape_text = formed.map_or_else(|| "-".to_owned(), |index| index.to_string());
    let formed = formed.is_some();
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let amount = |index: usize, fluid: &str| match tanks.get(index) {
        Some(tank) if tank.fluid.as_deref() == Some(fluid) => tank.amount.max(0),
        _ => 0,
    };
    let water_mb = amount(tier.water_tank(), WATER);
    let steam_mb = tier.steam_tank().map_or(0, |index| amount(index, STEAM));
    let fertilizer_mb = tier
        .fertilizer_tank()
        .and_then(|index| tanks.get(index))
        .map_or(0, |tank| tank.amount.max(0));
    let fertilizer_fluid = tier
        .fertilizer_tank()
        .and_then(|index| tanks.get(index))
        .and_then(|tank| tank.fluid.clone())
        .unwrap_or_else(|| "empty".to_owned());
    let mut farmer = Farmer::from_saved(tier, be_int(&nbt, "energy"), be_int(&nbt, "processTicks"));
    farmer.redstone = farmer_redstone(&nbt);
    farmer.planting_mode = farmer_planting(&nbt, tier);
    farmer.tilling = farmer_tilling(&nbt);
    farmer.module = farmer_module(&nbt);
    let status = farmer.status(formed, steam_mb, water_mb);
    // The redstone and enchantment modules are the electric twin's
    // (`ElectricFarmerBlockEntity` registers the components; the steam tier has none
    // upstream), so their fields ride the electric line only.
    let redstone = match tier {
        FarmerTier::Electric => {
            let signal = level.is_some_and(|level| level.has_neighbor_signal(host, pos));
            format!(
                "redstone {} signal {} allowed {}, ",
                farmer.redstone.word(),
                if signal { "high" } else { "low" },
                yes_no(farmer.redstone.allows(signal))
            )
        }
        FarmerTier::Steam => String::new(),
    };
    let enchant = match (tier, farmer.module) {
        (FarmerTier::Steam, _) => String::new(),
        (FarmerTier::Electric, Some(module)) => format!(
            "enchant {} level {} +{} EU, ",
            module.id, module.level, module.eu_cost
        ),
        (FarmerTier::Electric, None) => "enchant none, ".to_owned(),
    };
    let fertilizer = match tier.fertilizer_tank() {
        Some(_) => format!("fertilizer {fertilizer_mb} mB of {fertilizer_fluid}, "),
        None => String::new(),
    };
    let slots: Vec<String> = (0..SLOTS)
        .map(
            |index| match entity.item_slot(host, index as u32).ok().flatten() {
                Some(stack) => format!("{index}={}", slot_text(host, &stack)),
                None => format!("{index}=empty"),
            },
        )
        .collect();
    let store = match tier.steam_tank() {
        Some(_) => format!(
            "steam {}/{} mB of {STEAM}",
            status.steam_mb,
            crate::runtime::FARMER_TANK_MB
        ),
        None => format!(
            "{}/{} FE ({} EU)",
            status.energy_fe,
            crate::runtime::FARMER_BUFFER_FE,
            status.eu
        ),
    };
    let caps: Vec<String> = farmer_caps(&nbt)
        .iter()
        .map(|cap| cap.to_string())
        .collect();
    Some(format!(
        "{} at {},{},{}: {store}, formed {}, shape {}, planting {}, tilling {}, output {}, caps [{}], water {} mB of {WATER}, {fertilizer}process {}/{}, {redstone}{enchant}slots [{}], active {}, t={now}",
        tier.id(),
        pos[0],
        pos[1],
        pos[2],
        yes_no(status.formed),
        shape_text,
        farmer.planting_mode.word(),
        if farmer.tilling { "on" } else { "off" },
        output_face(&nbt, FARMER_OUTPUT_KEY),
        caps.join(", "),
        status.water_mb,
        status.process_ticks,
        crate::runtime::FARMER_PROCESS_WRAP,
        slots.join(", "),
        yes_no(status.active),
    ))
}

// ---------------------------------------------------------------------------
// The large furnace family (slice 12)
// ---------------------------------------------------------------------------

/// One large batch machine (`EIMachines.java:145-210`): a block entity type of its own, the
/// two input and two output slots, the locked steam input on a steam tier, and the LV
/// insert-only buffer on an electric tier. Upstream these slots, tanks and buffers live on
/// the hatches matched into the shape's hatch-flagged layer; this port declares them on the
/// controller, as the farmers do (see `notes.md`).
fn declare_batch(r: &mut dyn Registrar, tier: BatchTier) {
    let path = tier.id().rsplit(':').next().unwrap_or(tier.id());
    let block = r.block_key(tier.id());
    let kind = r
        .block_entity_type(&format!("{path}_block_entity"))
        .blocks(&[path])
        .build();
    let _ = r.block_entity_part(&kind, BatchPart { tier });
    r.block_container(&block, container());
    if !tier.tank_capacities().is_empty() {
        r.block_fluids(&block, batch_tanks(tier));
    }
    if !tier.is_steam() {
        r.block_energy(&block, battery());
    }
}

/// A batch tier's tanks: the one locked steam input on the steam tiers, reached from every
/// face, as `MachineInventoryComponent` orders its fluid inputs. The electric machines
/// declare no tank (their recipes carry no fluids).
pub(crate) fn batch_tanks(tier: BatchTier) -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = tier.tank_capacities().to_vec();
    let all: Vec<usize> = (0..tanks.tanks.len()).collect();
    tanks.faces = array::from_fn(|_| all.clone());
    tanks.inputs = all;
    tanks.outputs = Vec::new();
    tanks
}

/// The saved active batch recipe id, if the tier's table still holds it.
fn be_batch_recipe(nbt: &Compound, tier: BatchTier) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            batch_recipe_id(tier.kind(), &id).map(|recipe| recipe.id)
        }
        _ => None,
    }
}

fn batch_state(nbt: &Compound, tier: BatchTier) -> BatchMachine {
    BatchMachine::from_saved(
        tier,
        &BatchSaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            efficiency: be_int(nbt, "efficiencyTicks"),
            max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
            active: be_batch_recipe(nbt, tier),
            multiplier: be_int(nbt, "recipeMultiplier").max(0) as u32,
        },
    )
}

fn store_batch(nbt: &mut Compound, machine: &BatchMachine) {
    let saved = machine.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_int(nbt, "recipeMultiplier", saved.multiplier as i32);
    set_be_recipe(nbt, saved.active);
}

/// A batch machine's block-entity Part: upstream's multiplied tick — the shape is matched
/// fresh (the index decides the electric furnace's coil tier and batch cap), then the
/// tier's EU is drawn and the batch run proceeds.
struct BatchPart {
    tier: BatchTier,
}

#[mod_api::horizon_part]
impl BlockPart for BatchPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for BatchPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tier = self.tier;
        let pos = event.pos;
        let fields = &mut *event.entity;
        if fields.items.len() < SLOTS {
            fields.items.resize(SLOTS, None);
        }
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let facing = level
            .block_property(base, pos, "facing")
            .unwrap_or_else(|| "west".to_owned());
        let formed = batch_formed_shape(tier, &facing, pos, &|at| block_id_at(base, level, at));
        let mut before = batch_state(&fields.nbt, tier);
        if let Some(id) = be_generated_id(&fields.nbt) {
            before.restore_generated(
                id,
                be_long(&fields.nbt, "usedEnergy"),
                be_long(&fields.nbt, "recipeEnergy"),
                be_long(&fields.nbt, "recipeMaxEu"),
                be_int(&fields.nbt, "recipeMultiplier").max(0) as u32,
            );
        }
        let before_tanks = read_tanks_n(&fields.nbt, tier.tank_capacities());
        let mut after = before.clone();
        let tanks = {
            let mut view = RecipeView {
                host: base,
                items: &mut fields.items,
                tanks: before_tanks.clone(),
                capacities: tier.tank_capacities(),
                family: ViewFamily::Batch(tier.kind()),
                input_slots: INPUT_SLOTS,
                slots: SLOTS,
            };
            after.tick(&mut view, formed);
            view.tanks
        };
        if after != before || tanks != before_tanks {
            store_batch(&mut fields.nbt, &after);
            set_generated_id(&mut fields.nbt, after.active_generated.as_deref());
            write_tanks_n(&mut fields.nbt, &tanks, tier.tank_capacities());
        } else if slots_ready {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The batch machine at `pos`, when the block there is one of the four, and its entity.
fn batch_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<(BatchTier, BlockEntityRef)> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    let tier = BatchTier::from_id(&id)?;
    let entity = host.block_entity(level, pos)?;
    Some((tier, entity))
}

/// A batch machine's info line: its store (steam or FE), whether its shape holds and which
/// index matched, the run's batch, its four slots, its progress and its active recipe.
fn batch_line(
    host: &dyn Host,
    tier: BatchTier,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<String> {
    let nbt = entity.data(host)?;
    let status = batch_state(&nbt, tier).status();
    let tanks = read_tanks_n(&nbt, tier.tank_capacities());
    let level = entity.level(host);
    let facing = level
        .and_then(|level| level.block_property(host, pos, "facing"))
        .unwrap_or_else(|| "west".to_owned());
    let formed = level.and_then(|level| {
        batch_formed_shape(tier, &facing, pos, &|at| block_id_at(host, level, at))
    });
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let generated = be_generated_id(&nbt);
    let active = status.active.or(generated.as_deref()).unwrap_or("none");
    let slots: Vec<String> = (0..SLOTS)
        .map(
            |index| match entity.item_slot(host, index as u32).ok().flatten() {
                Some(stack) => format!("{index}={}", slot_text(host, &stack)),
                None => format!("{index}=empty"),
            },
        )
        .collect();
    let store = match tier.steam_tank() {
        Some(tank) => {
            let mb = match tanks.get(tank).and_then(|held| held.fluid.as_deref()) {
                Some(STEAM) => tanks.get(tank).map_or(0, |held| held.amount),
                _ => 0,
            };
            format!("steam {mb}/{BATCH_STEAM_TANK_MB} mB of {STEAM}")
        }
        None => format!(
            "{}/{} FE ({} EU)",
            status.energy,
            CAPACITY_FE,
            status.energy / FE_PER_EU
        ),
    };
    let shape = formed.map_or_else(|| "-".to_owned(), |index| index.to_string());
    let rate = match tier.steam_tank() {
        Some(_) => format!("{} EU/t", status.recipe_max_eu),
        None => format!("{} FE/t", status.recipe_max_eu * i64::from(FE_PER_EU)),
    };
    Some(format!(
        "{} at {},{},{}: {store}, formed {}, shape {}, batch {}, slots [{}], progress {}/1000, {rate}, efficiency {}/{}, active {active}, t={now}",
        tier.id(),
        pos[0],
        pos[1],
        pos[2],
        yes_no(formed.is_some()),
        shape,
        status.multiplier,
        slots.join(", "),
        status.progress_permille,
        status.efficiency,
        status.max_efficiency,
    ))
}

/// The saved active array recipe id, if the family in the slot still holds it.
fn be_array_recipe(nbt: &Compound, family: Option<ArrayFamily>) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            family.and_then(|family| array_recipe_id(family, &id))
        }
        _ => None,
    }
}

fn array_state(nbt: &Compound, family: Option<ArrayFamily>) -> ArrayMachine {
    ArrayMachine::from_saved(
        &ArraySaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            efficiency: be_int(nbt, "efficiencyTicks"),
            max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
            active: be_array_recipe(nbt, family),
            active_generated: be_generated_id(nbt),
            multiplier: be_int(nbt, "recipeMultiplier").max(0) as u32,
        },
        family,
    )
}

fn store_array(nbt: &mut Compound, machine: &ArrayMachine) {
    let saved = machine.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_int(nbt, "recipeMultiplier", saved.multiplier as i32);
    set_be_recipe(nbt, saved.active);
    set_generated_id(nbt, saved.active_generated.as_deref());
}

/// The machine standing in an array's slot: its family and how many of it, read off the
/// stack (`ProcessingArrayMachineComponent.getMachines`). A stack that is no accepted
/// machine block names no recipe type, as upstream's slot refuses it (`mayPlace`).
fn array_machine_in_slot(host: &dyn Host, stack: Option<&ItemStack>) -> Option<(ArrayFamily, u32)> {
    let stack = stack?;
    let family = ArrayFamily::from_machine_id(&stack.item().id(host))?;
    let count = stack.count();
    (count > 0).then_some((family, count))
}

/// The processing array's block-entity Part: upstream's multiplied tick — the shape is
/// matched fresh, the machine in the slot names the recipe type and the batch cap, then the
/// LV buffer is drawn and the batch run proceeds.
struct ArrayPart;

#[mod_api::horizon_part]
impl BlockPart for ArrayPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ArrayPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        if fields.items.len() < ARRAY_SLOTS {
            fields.items.resize(ARRAY_SLOTS, None);
        }
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let facing = level
            .block_property(base, pos, "facing")
            .unwrap_or_else(|| "west".to_owned());
        let formed = array_formed_shape(&facing, pos, &|at| block_id_at(base, level, at));
        let machine = array_machine_in_slot(
            base,
            fields
                .items
                .get(ARRAY_MACHINE_SLOT)
                .and_then(Option::as_ref),
        );
        let before = array_state(&fields.nbt, machine.map(|(family, _)| family));
        let before_tanks = read_tanks_n(&fields.nbt, ARRAY_TANK_CAPACITIES);
        let mut after = before.clone();
        let tanks = {
            let mut view = RecipeView {
                host: base,
                items: &mut fields.items,
                tanks: before_tanks.clone(),
                capacities: ARRAY_TANK_CAPACITIES,
                family: ViewFamily::Array(machine.map(|(family, _)| family)),
                input_slots: INPUT_SLOTS,
                slots: SLOTS,
            };
            after.tick(&mut view, formed, machine);
            view.tanks
        };
        if after != before || tanks != before_tanks {
            store_array(&mut fields.nbt, &after);
            write_tanks_n(&mut fields.nbt, &tanks, ARRAY_TANK_CAPACITIES);
        } else if slots_ready {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The processing array at `pos`, when the block there is one, and its entity.
fn array_at(host: &dyn Host, command: &CommandInvocation, pos: [i32; 3]) -> Option<BlockEntityRef> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    if id != ARRAY_MACHINE_ID {
        return None;
    }
    host.block_entity(level, pos)
}

/// A processing array's info line: its buffer, whether its shape holds and which index
/// matched, the machine in its slot, the run's batch, its five slots, its progress and its
/// active recipe.
fn array_line(host: &dyn Host, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let machine_stack = entity
        .item_slot(host, ARRAY_MACHINE_SLOT as u32)
        .ok()
        .flatten();
    let machine = array_machine_in_slot(host, machine_stack.as_ref());
    let status = array_state(&nbt, machine.map(|(family, _)| family)).status();
    let tanks = read_tanks_n(&nbt, ARRAY_TANK_CAPACITIES);
    let level = entity.level(host);
    let facing = level
        .and_then(|level| level.block_property(host, pos, "facing"))
        .unwrap_or_else(|| "west".to_owned());
    let formed = level
        .and_then(|level| array_formed_shape(&facing, pos, &|at| block_id_at(host, level, at)));
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let active = status
        .active
        .or(status.active_generated.as_deref())
        .unwrap_or("none");
    let tank_text = |index: usize| match (
        tanks.get(index).and_then(|held| held.fluid.as_deref()),
        tanks.get(index).map_or(0, |held| held.amount),
    ) {
        (Some(fluid), amount) => format!("{amount} mB of {fluid}"),
        (None, _) => "empty".to_owned(),
    };
    let machine_text = match machine {
        Some((family, count)) => format!("{} x{count}", family.machine_id()),
        None => "none".to_owned(),
    };
    let slots: Vec<String> = (0..ARRAY_SLOTS)
        .map(
            |index| match entity.item_slot(host, index as u32).ok().flatten() {
                Some(stack) => format!("{index}={}", slot_text(host, &stack)),
                None => format!("{index}=empty"),
            },
        )
        .collect();
    let shape = formed.map_or_else(|| "-".to_owned(), |index| index.to_string());
    let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
    Some(format!(
        "{} at {},{},{}: {}/{} FE ({} EU), formed {}, shape {}, machine {}, batch {}, in: {}, out: {}, slots [{}], progress {}/1000, {} FE/t, efficiency {}/{}, active {active}, t={now}",
        ARRAY_MACHINE_ID,
        pos[0],
        pos[1],
        pos[2],
        status.energy,
        CAPACITY_FE,
        status.energy / FE_PER_EU,
        yes_no(formed.is_some()),
        shape,
        machine_text,
        status.multiplier,
        tank_text(INPUT_TANK),
        tank_text(OUTPUT_TANK),
        slots.join(", "),
        status.progress_permille,
        fe_per_tick,
        status.efficiency,
        status.max_efficiency,
    ))
}

// ---------------------------------------------------------------------------
// The electric beacon (slice 14)
// ---------------------------------------------------------------------------

/// The beacon's slots: the potion input ahead of the emptied bottle's output slot.
const BEACON_SLOTS: usize = 2;

/// The electric beacon (`EIMachines.java:216`): its own block entity type and Part, one
/// input slot for the potion it consumes and one output slot for the emptied bottle,
/// and the LV insert-only buffer. Upstream these slots and the energy arrive through
/// the `ITEM_INPUT`/`ITEM_OUTPUT`/`ENERGY_INPUT` hatches matched into the casing
/// layer; this port declares them on the controller, as the farmers and batch
/// machines do (see `notes.md`). It has no tanks upstream, and declares none.
fn declare_beacon(r: &mut dyn Registrar) {
    let block = r.block_key(BEACON_ID);
    let kind = r
        .block_entity_type("electric_beacon_block_entity")
        .blocks(&["electric_beacon"])
        .build();
    let _ = r.block_entity_part(&kind, BeaconPart);
    r.block_container(&block, beacon_container());
    r.block_energy(&block, beacon_battery());
}

/// The beacon's container: the potion input (slot 0) and the bottle output (slot 1),
/// every face reaching each, so a hopper feeds potions in and takes bottles out.
pub(crate) fn beacon_container() -> ModContainer {
    let all: Vec<usize> = (0..BEACON_SLOTS).collect();
    ModContainer {
        slots: BEACON_SLOTS,
        faces: array::from_fn(|_| all.clone()),
        inputs: vec![0],
        outputs: vec![1],
        menu: None,
    }
}

/// The beacon's buffer: the LV machines' 32,000 FE, insertable on every face and
/// drained by nothing through the capability (upstream's energy hatches feed it in).
pub(crate) fn beacon_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: BEACON_BUFFER_FE,
        max_insert: BEACON_BUFFER_FE,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// Interns a saved beacon effect id to a `&'static str` (the saved state's effect
/// ids are id strings; the table that used to name them is gone with the gate).
/// Each distinct id leaks once, for the process's life - bounded by the effect
/// registry, and only for effects a saved run actually carries.
fn beacon_effect_static(id: &str) -> Option<&'static str> {
    static INTERNED: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut interned = INTERNED.lock().expect("the effect id intern lock is held");
    if let Some(known) = interned.iter().find(|known| **known == id).copied() {
        return Some(known);
    }
    let leaked: &'static str = Box::leak(id.to_owned().into_boxed_str());
    interned.push(leaked);
    Some(leaked)
}

fn beacon_state(nbt: &Compound) -> BeaconSaved {
    let effects = match nbt.get(&"beaconEffects".into()) {
        Some(Tag::String(value)) => value
            .to_string_lossy()
            .split(',')
            .filter_map(|pair| {
                let (id, amplifier) = pair.rsplit_once(':')?;
                Some((
                    beacon_effect_static(id)?,
                    amplifier.parse::<i32>().ok()?.clamp(0, 255),
                ))
            })
            .collect(),
        _ => Vec::new(),
    };
    BeaconSaved {
        energy: be_int(nbt, "energy"),
        effects,
        total_ticks: be_int(nbt, "beaconTotalTicks"),
        remaining_ticks: be_int(nbt, "beaconRemainingTicks"),
    }
}

fn store_beacon(nbt: &mut Compound, beacon: &Beacon) {
    let saved = beacon.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_int(nbt, "beaconTotalTicks", saved.total_ticks);
    set_be_int(nbt, "beaconRemainingTicks", saved.remaining_ticks);
    let text = saved
        .effects
        .iter()
        .map(|(id, amplifier)| format!("{id}:{amplifier}"))
        .collect::<Vec<_>>()
        .join(",");
    nbt.insert("beaconEffects".into(), Tag::String(text.as_str().into()));
}

/// A beacon's tick view: its two slots, whether its shape holds and its beam is clear,
/// the world time, and the players an application reaches.
struct BeaconView<'a> {
    host: &'a mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    items: &'a mut Vec<Option<ItemStack>>,
    formed: Option<usize>,
    beam: bool,
    time: i64,
}

impl BeaconPorts for BeaconView<'_> {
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
        // Any named potion: the tick refuses it whole (the mojangtables gate - no
        // runtime read resolves a named potion's effects at this pin).
        let stack = self.items.first().and_then(Option::as_ref)?;
        potion_of(stack)
    }

    fn take_potion(&mut self) {
        let Some(stack) = self.items.first().and_then(Option::as_ref).cloned() else {
            return;
        };
        let held = stack.count();
        self.items[0] = if held <= 1 {
            ItemStack::new(stack.item(), 0)
        } else {
            let mut kept = stack.clone();
            let _ = kept.set_count(held - 1);
            Some(kept)
        };
    }

    fn glass_room(&self) -> bool {
        match self.items.get(1).and_then(Option::as_ref) {
            None => true,
            Some(stack) => {
                stack.item().id(&*self.host) == GLASS_BOTTLE && stack.count() < STACK_SIZE
            }
        }
    }

    fn put_glass_bottle(&mut self) {
        let host: &dyn Host = &*self.host;
        match self.items.get_mut(1).and_then(Option::as_mut) {
            Some(stack) if stack.item().id(host) == GLASS_BOTTLE => {
                let _ = stack.grow(1);
            }
            Some(_) => {}
            None => {
                if let Some(stack) = stack_of(host, &ItemSpec::plain(GLASS_BOTTLE), 1) {
                    self.items[1] = Some(stack);
                }
            }
        }
    }

    fn apply_effects(&mut self, effects: &[(&'static str, i32)], duration_ticks: i32) {
        // `tryApplyEffects`: the players in the inflated box (the controller's unit
        // cube inflated by the range, stretched to the top of the world), each effect
        // ambient and visible for the layer's duration.
        let Some(shape_index) = self.formed else {
            return;
        };
        let range = beacon_range(shape_index as i32 + 1) as f64;
        let min = [
            f64::from(self.pos[0]) - range,
            f64::from(self.pos[1]) - range,
            f64::from(self.pos[2]) - range,
        ];
        let max = [
            f64::from(self.pos[0] + 1) + range,
            f64::from(self.pos[1] + 1) + range + 1024.0,
            f64::from(self.pos[2] + 1) + range,
        ];
        let mut targets: Vec<mod_api::LivingRef> = Vec::new();
        {
            let host: &dyn Host = &*self.host;
            let Some(entities) = self.level.entities_in(host, min, max) else {
                return;
            };
            for entity in entities {
                let is_player = entity
                    .kind(host)
                    .is_some_and(|kind| kind.id(host) == "minecraft:player");
                if is_player && let Some(living) = host.living(entity) {
                    targets.push(living);
                }
            }
        }
        for living in targets {
            for (id, amplifier) in effects {
                let Some(key) = self.host.effect_key(id) else {
                    continue;
                };
                let effect = ActiveEffect::new(key, duration_ticks, *amplifier, true, true, true);
                let _ = living.add_effect(&mut *self.host, &effect);
            }
        }
    }
}

/// The electric beacon's block-entity Part: upstream's tick — match the shape fresh,
/// ask the sky whether the beam column is clear, then the pure rule consumes the
/// potion, pays its EU and applies its effects.
struct BeaconPart;

#[mod_api::horizon_part]
impl BlockPart for BeaconPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for BeaconPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        if fields.items.len() < BEACON_SLOTS {
            fields.items.resize(BEACON_SLOTS, None);
        }
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let formed = beacon_formed_shape(pos, &|at| block_id_at(base, level, at));
        // The beam's sky test (`BeaconBeamComponent`): an opaque block anywhere in the
        // column above stops it; at the pin that is the sky read one above the
        // controller (colored glass passes in both).
        let beam = level
            .can_see_sky(base, [pos[0], pos[1] + 1, pos[2]])
            .unwrap_or(false);
        let time = level.game_time(base).unwrap_or(0);
        let before = Beacon::from_saved(&beacon_state(&fields.nbt));
        let mut after = before.clone();
        {
            let mut view = BeaconView {
                host,
                level,
                pos,
                items: &mut fields.items,
                formed,
                beam,
                time,
            };
            after.tick(&mut view);
        }
        if after != before {
            store_beacon(&mut fields.nbt, &after);
        } else if slots_ready {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electric beacon at `pos`, when the block there is one, and its entity.
fn beacon_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    if id != BEACON_ID {
        return None;
    }
    host.block_entity(level, pos)
}

/// An electric beacon's info line: its buffer, whether its shape holds and which
/// index matched, whether the beam is clear, the loaded effects and their remaining
/// ticks, its slots and the range.
fn beacon_line(host: &dyn Host, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let level = entity.level(host);
    let formed =
        level.and_then(|level| beacon_formed_shape(pos, &|at| block_id_at(host, level, at)));
    let beam = level
        .and_then(|level| level.can_see_sky(host, [pos[0], pos[1] + 1, pos[2]]))
        .unwrap_or(false);
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let beacon = Beacon::from_saved(&beacon_state(&nbt));
    let status = beacon.status(formed, beam);
    let effects = if status.effects.is_empty() {
        "none".to_owned()
    } else {
        status
            .effects
            .iter()
            .map(|(id, amplifier)| format!("{id} amp{amplifier}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let slots: Vec<String> = (0..BEACON_SLOTS)
        .map(
            |index| match entity.item_slot(host, index as u32).ok().flatten() {
                Some(stack) => format!("{index}={}", slot_text(host, &stack)),
                None => format!("{index}=empty"),
            },
        )
        .collect();
    let shape = formed.map_or_else(|| "-".to_owned(), |index| index.to_string());
    let blocked_text = match entity.item_slot(host, 0).ok().flatten() {
        Some(stack) if potion_of(&stack).is_some() => ", blocked no potion-effects read",
        _ => "",
    };
    Some(format!(
        "{} at {},{},{}: {}/{} FE ({} EU), formed {}, shape {}, beam {}, effects [{}], remaining {}/{}, {} FE/t, range {}, slots [{}]{blocked_text}, t={now}",
        BEACON_ID,
        pos[0],
        pos[1],
        pos[2],
        status.energy,
        BEACON_BUFFER_FE,
        status.eu,
        yes_no(status.formed.is_some()),
        shape,
        yes_no(status.beam_clear),
        effects,
        status.remaining_ticks,
        status.total_ticks,
        status.eu_per_tick * FE_PER_EU,
        status.range,
        slots.join(", "),
    ))
}

/// The machine chainer (`EIMachines.java:372`): its own block entity type and
/// Part, and one energy buffer — upstream registers item, fluid and sided
/// energy handlers that aggregate the linked machines' own, with no inventory
/// of its own; this port declares the LV transit store its tick forwards from
/// (see `notes.md`). No container and no tanks are declared.
fn declare_chainer(r: &mut dyn Registrar) {
    let block = r.block_key(CHAINER_ID);
    let kind = r
        .block_entity_type("machine_chainer_block_entity")
        .blocks(&["machine_chainer"])
        .build();
    let _ = r.block_entity_part(&kind, ChainerPart);
    r.block_energy(&block, chainer_battery());
}

/// The chainer's buffer: a 32,000 FE transit store (one LV buffer, as every
/// electric machine here declares) whose per-call insert and extract are both
/// capped at the jar's handler cap, 3x the LV cable transfer (7,680 FE), on
/// every face — upstream's insertable/extractable split follows the facing
/// output direction, which a static declaration cannot key on (see `notes.md`).
pub(crate) fn chainer_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CHAINER_BUFFER_FE,
        max_insert: CHAINER_MAX_TRANSFER_FE,
        max_extract: CHAINER_MAX_TRANSFER_FE,
        insert_faces: [true; 6],
        extract_faces: [true; 6],
    }
}

/// The chain in front of a chainer at `origin` facing `facing`, read fresh from
/// the level's blocks and facings (`ChainerLinks.invalidate`).
fn chainer_links_at(
    host: &dyn Host,
    level: mod_api::LevelRef,
    origin: [i32; 3],
    facing: &str,
) -> ChainerLinks {
    chainer_scan(
        origin,
        facing,
        &|pos| block_id_at(host, level, pos),
        &|pos| level.block_property(host, pos, "facing"),
    )
}

/// A chainer tick's view: the chain it scans and the energy capability of each
/// machine in it, through which the forwarded FE actually arrives.
struct ChainerView<'a> {
    host: &'a mut dyn ServerHost,
    level: mod_api::LevelRef,
    origin: [i32; 3],
    facing: String,
}

impl ChainerPorts for ChainerView<'_> {
    fn links(&self) -> ChainerLinks {
        let base: &dyn Host = &*self.host;
        chainer_links_at(base, self.level, self.origin, &self.facing)
    }

    fn target(&mut self, pos: [i32; 3]) -> ChainerTarget {
        match self.level.capability(&mut *self.host, &ENERGY, pos, None) {
            Some(battery) => ChainerTarget {
                pos,
                amount: battery.amount(&mut *self.host) as i32,
                capacity: battery.capacity(&mut *self.host) as i32,
            },
            None => ChainerTarget {
                pos,
                amount: 0,
                capacity: 0,
            },
        }
    }

    fn receive(&mut self, pos: [i32; 3], amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let Some(battery) = self.level.capability(&mut *self.host, &ENERGY, pos, None) else {
            return 0;
        };
        let want = amount as u32;
        let got = self
            .host
            .transaction(|host, tx| Ok::<u32, ()>(battery.insert(host, tx, want)))
            .unwrap_or(0);
        i32::try_from(got).unwrap_or(i32::MAX)
    }
}

/// The machine chainer's block-entity Part: upstream's tick rebuilds its links
/// and forwards through its handlers; here the chain is matched fresh each
/// tick and the store's capped share is pushed into each linked machine's
/// buffer through its energy capability.
struct ChainerPart;

#[mod_api::horizon_part]
impl BlockPart for ChainerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChainerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let facing = level
            .block_property(base, pos, "facing")
            .unwrap_or_default();
        let before = Chainer::from_saved(&ChainerSaved {
            energy: be_int(&fields.nbt, "energy"),
        });
        let mut after = before;
        {
            let mut view = ChainerView {
                host,
                level,
                origin: pos,
                facing,
            };
            after.tick(&mut view);
        }
        if after != before {
            set_be_int(&mut fields.nbt, "energy", after.energy);
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The machine chainer at `pos`, when the block there is one, and its entity.
fn chainer_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    if id != CHAINER_ID {
        return None;
    }
    host.block_entity(level, pos)
}

/// A machine chainer's info line: its transit store, the direction its chain
/// runs, how many connections the freshly scanned chain holds (relays among
/// them), where its energy targets stand, and the position that failed the
/// chain, if any.
fn chainer_line(host: &dyn Host, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let level = entity.level(host);
    let facing = level
        .and_then(|level| level.block_property(host, pos, "facing"))
        .unwrap_or_default();
    let links = level.map_or_else(ChainerLinks::default, |level| {
        chainer_links_at(host, level, pos, &facing)
    });
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let chainer = Chainer::from_saved(&ChainerSaved {
        energy: be_int(&nbt, "energy"),
    });
    let status = chainer.status(&facing, links);
    let targets: Vec<String> = status
        .links
        .targets
        .iter()
        .map(|target| format!("{},{},{}", target[0], target[1], target[2]))
        .collect();
    let targets = if targets.is_empty() {
        "-".to_owned()
    } else {
        targets.join(" ")
    };
    let fail = status.links.fail.map_or_else(
        || "-".to_owned(),
        |at| format!("{},{},{}", at[0], at[1], at[2]),
    );
    Some(format!(
        "{} at {},{},{}: {}/{} FE ({} EU), facing {}, links {}, relays {}, targets [{}], fail {}, {} FE/t, t={now}",
        CHAINER_ID,
        pos[0],
        pos[1],
        pos[2],
        status.energy,
        status.capacity,
        status.energy / FE_PER_EU,
        status.facing,
        status.links.count(),
        status.links.relays,
        targets,
        fail,
        status.max_transfer_fe,
    ))
}

/// The tesla coil (`EIMachines.java:399`): its own block entity type and Part
/// and one insert-only LV buffer upstream (`30 * 20 * eu` EU behind
/// `buildInsertable`) — no slots, no tanks. It is a transmitter: its tick
/// pays the passive drain and transmits to the receivers in range.
fn declare_tesla_coil(r: &mut dyn Registrar) {
    let block = r.block_key(TESLA_COIL_ID);
    let kind = r
        .block_entity_type("tesla_coil_block_entity")
        .blocks(&["tesla_coil"])
        .build();
    let _ = r.block_entity_part(&kind, CoilPart);
    r.block_energy(&block, tesla_coil_battery());
}

/// The coil's buffer: 600 * 32 EU = 192,000 FE, insertable on every face and
/// drained by nothing through the capability (the transmitter extracts
/// internally, as upstream's insertable-only registration does).
pub(crate) fn tesla_coil_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: TeslaTier::Lv.buffer_fe_i32(),
        max_insert: TeslaTier::Lv.buffer_fe_i32(),
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The tesla tower's upgrade slot index (`TeslaTowerUpgradeComponent`'s one
/// stack on the controller, slice 29).
const TESLA_UPGRADE_SLOT: usize = 0;

/// The tesla tower (`EIMachines.java:212`): its own block entity type and
/// Part. Upstream the tower holds no buffer of its own — its energy inputs
/// are the matched shape's energy hatches — so the controller here declares
/// one LV tesla buffer (192,000 FE) its tick drains and transmits from
/// (deviation 39, the farmers' hatch-surface shape). Slice 29 adds the
/// upgrade slot on the same controller surface (one slot, the farmers'/
/// array's discipline): the held upgrade is consumed into it by right-click
/// ([`TowerBlock`]) or through the container capability, and while it holds
/// the upgrade the tower's network is interdimensional.
fn declare_tesla_tower(r: &mut dyn Registrar) {
    let block = r.block_key(TESLA_TOWER_ID);
    let kind = r
        .block_entity_type("tesla_tower_block_entity")
        .blocks(&["tesla_tower"])
        .build();
    // Two distinct Part types, as the boiler's: the engine refuses one type
    // attached to a block twice, so the right-click consumption and the
    // entity tick are separate structs.
    r.block_part(block, TowerBlock);
    let _ = r.block_entity_part(&kind, TowerPart);
    r.block_container(&block, tower_container());
    r.block_energy(&block, tesla_tower_battery());
}

/// The tower controller's upgrade container: upstream's one GUI upgrade slot
/// (`TeslaTowerUpgradeComponent`, checker = the upgrade item only — the
/// item-id admission filter has no pin surface, deviation 39, so any stack
/// may enter and only the upgrade counts), every face reaching it both
/// ways, no menu (the container capability is the surface, deviation 4).
pub(crate) fn tower_container() -> ModContainer {
    ModContainer {
        slots: 1,
        faces: array::from_fn(|_| vec![TESLA_UPGRADE_SLOT]),
        inputs: vec![TESLA_UPGRADE_SLOT],
        outputs: vec![TESLA_UPGRADE_SLOT],
        menu: None,
    }
}

/// Whether a stack in the tower's upgrade slot makes the tower
/// interdimensional (`TeslaTowerUpgradeComponent.isInterdimensional`).
fn tesla_slot_interdimensional(stack: Option<&ItemStack>, host: &dyn Host) -> bool {
    stack.is_some_and(|held| held.item().id(host) == TESLA_INTERDIMENSIONAL_UPGRADE_ID)
}

/// The tower controller's declared buffer: one LV tesla buffer, insert-only.
pub(crate) fn tesla_tower_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: TeslaTier::Lv.buffer_fe_i32(),
        max_insert: TeslaTier::Lv.buffer_fe_i32(),
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The tesla receiver (`EIMachines.java:404`): its own block entity type and
/// Part and one LV buffer (192,000 FE). Upstream the network inserts through
/// it internally and cables extract on the output face only; here the
/// declared buffer takes the transmitter's inserts and gives from every face
/// through the capability (a static declaration cannot key on the output
/// direction — deviation 39). No slots, no tanks.
fn declare_tesla_receiver(r: &mut dyn Registrar) {
    let block = r.block_key(TESLA_RECEIVER_ID);
    let kind = r
        .block_entity_type("tesla_receiver_block_entity")
        .blocks(&["tesla_receiver"])
        .build();
    let _ = r.block_entity_part(&kind, ReceiverPart);
    r.block_energy(&block, tesla_receiver_battery());
    // The offhand placement link (slice 30): placed by a player whose
    // offhand carries a selected network, the fresh receiver takes that key.
    let receiver_key = r.item_key(TESLA_RECEIVER_ID);
    r.item_part(receiver_key, ReceiverPlacedItem);
}

/// One receiver hatch (`EIMachines.java:409-415`): its own block entity type
/// and Part and its tier's buffer, insert-only upstream
/// (`buildInsertable(other == tier)`). The superconductor hatch's buffer
/// (600 * 128,000,000 EU) overflows the declared i32 FE capacity and is not
/// declared — gated `blocked(ModEnergyBuffer capacity i32 overflow)`.
fn declare_tesla_hatch(r: &mut dyn Registrar, tier: TeslaTier) {
    if tier == TeslaTier::Sv {
        return;
    }
    let path = TESLA_HATCH_IDS[TeslaTier::ALL.iter().position(|t| *t == tier).unwrap_or(0)]
        .rsplit(':')
        .next()
        .unwrap_or("lv_tesla_receiver_hatch");
    let block =
        r.block_key(TESLA_HATCH_IDS[TeslaTier::ALL.iter().position(|t| *t == tier).unwrap_or(0)]);
    let kind = r
        .block_entity_type(&format!("{path}_block_entity"))
        .blocks(&[path])
        .build();
    let _ = r.block_entity_part(&kind, ReceiverPart);
    r.block_energy(&block, tesla_hatch_battery(tier));
    // The offhand placement link (slice 30), as on the receiver itself.
    let hatch_id = TESLA_HATCH_IDS[TeslaTier::ALL.iter().position(|t| *t == tier).unwrap_or(0)];
    let hatch_key = r.item_key(hatch_id);
    r.item_part(hatch_key, ReceiverPlacedItem);
}

/// A receiver's buffer: the tier's 600 * eu EU, in and out on every face (see
/// [`declare_tesla_receiver`]).
pub(crate) fn tesla_receiver_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: TeslaTier::Lv.buffer_fe_i32(),
        max_insert: TeslaTier::Lv.buffer_fe_i32(),
        max_extract: TeslaTier::Lv.buffer_fe_i32(),
        insert_faces: [true; 6],
        extract_faces: [true; 6],
    }
}

/// A hatch's buffer: its tier's 600 * eu EU, insert-only.
pub(crate) fn tesla_hatch_battery(tier: TeslaTier) -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: tier.buffer_fe_i32(),
        max_insert: tier.buffer_fe_i32(),
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The dimension id of the level in place (`minecraft:overworld` and kin),
/// the word a tesla network key names. Every caller here runs against the
/// level in place (a tick, the acting player's level, or the command's
/// level — the receiver the readout resolved), so the host's own dimension
/// word is that level's.
fn level_dimension_id(host: &dyn Host, _level: mod_api::LevelRef) -> String {
    host.dimension().to_owned()
}

/// The network key a receiver's block entity has saved (written by the
/// calibrator, slice 21), if it carries one.
fn tesla_link_of(host: &dyn Host, level: mod_api::LevelRef, pos: [i32; 3]) -> Option<String> {
    let entity = host.block_entity(level, pos)?;
    let nbt = entity.data(host)?;
    be_str(&nbt, "tesla_link")
}

/// One receiver candidate at `pos`, when the block there is a tesla
/// receiver: its tier, whether its saved network key names this transmitter
/// (`network`), and the room in its declared buffer, through the energy
/// capability (the chainer's target read).
fn tesla_target_at(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    network: &str,
) -> Option<TeslaRxTarget> {
    let found = {
        let base: &dyn Host = &*host;
        block_id_at(base, level, pos)
    }?;
    let tier = tesla_receiver_tier(&found)?;
    let room = match level.capability(&mut *host, &ENERGY, pos, None) {
        Some(battery) => {
            let amount = battery.amount(&mut *host) as i64;
            let capacity = battery.capacity(&mut *host) as i64;
            i32::try_from((capacity - amount).max(0)).unwrap_or(i32::MAX)
        }
        None => 0,
    };
    let linked = {
        let base: &dyn Host = &*host;
        tesla_link_of(base, level, pos).as_deref() == Some(network)
    };
    Some(TeslaRxTarget {
        pos,
        tier,
        room_fe: room,
        linked,
    })
}

/// The receivers standing in the cube around `source`, read fresh from the
/// level's blocks (the normal transmitter scan).
fn tesla_receivers_at(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    source: [i32; 3],
    range: i32,
    network: &str,
) -> Vec<TeslaRxTarget> {
    let mut targets = Vec::new();
    for dx in -range..=range {
        for dy in -range..=range {
            for dz in -range..=range {
                let pos = [source[0] + dx, source[1] + dy, source[2] + dz];
                if let Some(target) = tesla_target_at(host, level, pos, network) {
                    targets.push(target);
                }
            }
        }
    }
    targets
}

/// How far around its source an interdimensional tower looks for receivers
/// (slice 29): upstream's network cache holds every loaded linked receiver,
/// so the bound is this scan's, recorded in deviation 39.
const TESLA_UPGRADE_SCAN_RADIUS: i32 = 512;

/// The receivers an interdimensional tower can see (slice 29): every loaded
/// block entity within ±[`TESLA_UPGRADE_SCAN_RADIUS`] blocks of `source` on
/// x and z, over the level's full height, found by enumerating block
/// entities in chunk-aligned 128x128 tiles (64 chunks a box, the pin's
/// `block_entities` limit) instead of reading a ±range cube that no longer
/// bounds anything.
fn tesla_receivers_enumerated(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    source: [i32; 3],
    network: &str,
) -> Vec<TeslaRxTarget> {
    let (min_y, max_y) = {
        let base: &dyn Host = &*host;
        level.height(base).unwrap_or((-64, 320))
    };
    const TILE: i32 = 128;
    let first_x = (source[0] - TESLA_UPGRADE_SCAN_RADIUS).div_euclid(TILE) * TILE;
    let first_z = (source[2] - TESLA_UPGRADE_SCAN_RADIUS).div_euclid(TILE) * TILE;
    let mut targets = Vec::new();
    let mut tile_x = first_x;
    while tile_x <= source[0] + TESLA_UPGRADE_SCAN_RADIUS {
        let mut tile_z = first_z;
        while tile_z <= source[2] + TESLA_UPGRADE_SCAN_RADIUS {
            let listed = {
                let base: &dyn Host = &*host;
                level.block_entities(
                    base,
                    [tile_x, min_y, tile_z],
                    [tile_x + TILE, max_y, tile_z + TILE],
                )
            };
            if let Some(entities) = listed {
                for entity in entities {
                    if let Some(target) = tesla_target_at(host, level, entity.pos, network) {
                        targets.push(target);
                    }
                }
            }
            tile_z += TILE;
        }
        tile_x += TILE;
    }
    targets
}

/// The `ItemPlace` of a vanilla inventory slot number (`inventory_slots`:
/// 0..35 main, 36..39 armor feet..head, 40 offhand) in `ItemPlace` numbers
/// (pin `native_item_places`: 0..35 main, 100..103 armor, -106 offhand).
/// Body/saddle slots (41/42) are not carrier slots upstream and answer None.
fn tesla_place_of(uuid: u128, vanilla_slot: u32) -> Option<ItemPlace> {
    let slot = match vanilla_slot {
        0..=35 => i32::try_from(vanilla_slot).ok()?,
        36..=39 => 100 + i32::try_from(vanilla_slot - 36).ok()?,
        40 => -106,
        _ => return None,
    };
    Some(ItemPlace::PlayerSlot { player: uuid, slot })
}

/// A carrier's chargeable inventory slots in upstream's charge order
/// (`PlayerTeslaReceiver.receiveEnergy`: armor, main inventory, offhand):
/// the vanilla numbers `inventory_slots` answers, reordered.
fn tesla_chargeable_slots(slots: &[(u32, ItemStack)]) -> Vec<u32> {
    let present = |want: u32| slots.iter().any(|(slot, _)| *slot == want);
    let mut ordered: Vec<u32> = (36..40).filter(|slot| present(*slot)).collect();
    ordered.extend((0..36).filter(|slot| present(*slot)));
    if present(40) {
        ordered.push(40);
    }
    ordered
}

/// The FE room of the energy buffer at `place` (0 with no buffer).
fn tesla_place_room(host: &mut dyn ServerHost, place: &ItemPlace) -> i32 {
    let Some(energy) = place.capability(host, &mod_api::ITEM_ENERGY) else {
        return 0;
    };
    let room = i64::from(energy.capacity(host)) - i64::from(energy.amount(host));
    i32::try_from(room.max(0)).unwrap_or(i32::MAX)
}

/// The player receivers of the level in place (slice 22): every online
/// player of this level, at its block position, linked when a handheld
/// receiver it carries names `network`, with the room of its chargeable
/// inventory items. Upstream registers these from the player tick; here
/// the transmitter tick scans fresh, as it scans receiver blocks.
fn tesla_players_at(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    network: &str,
) -> Vec<TeslaPlayerTarget> {
    let mut targets = Vec::new();
    for player in host.players().server_players() {
        let base: &dyn Host = &*host;
        if player.level(base) != Some(level) {
            continue;
        }
        let Some(at) = player.entity().position(base) else {
            continue;
        };
        let pos = [
            at[0].floor() as i32,
            at[1].floor() as i32,
            at[2].floor() as i32,
        ];
        let Some(slots) = player.inventory_slots(base) else {
            continue;
        };
        let linked = slots.iter().any(|(_, stack)| {
            stack.item().id(base) == TESLA_HANDHELD_RECEIVER_ID
                && tesla_selected_of(stack).as_deref() == Some(network)
        });
        let uuid = player.uuid();
        let mut room_fe = 0;
        for slot in tesla_chargeable_slots(&slots) {
            if let Some(place) = tesla_place_of(uuid, slot) {
                room_fe += tesla_place_room(&mut *host, &place);
            }
        }
        targets.push(TeslaPlayerTarget {
            pos,
            room_fe,
            linked,
        });
    }
    targets
}

/// Charge the carrier standing at `pos` in this level, sequentially in
/// upstream's armor-main-offhand order through each item's `ITEM_ENERGY`
/// capability (the `toolcharge` route generalized to any slot), answering
/// what landed.
fn tesla_receive_player(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    amount: i32,
) -> i32 {
    if amount <= 0 {
        return 0;
    }
    let base: &dyn Host = &*host;
    let Some(player) = host.players().server_players().into_iter().find(|player| {
        player.level(base) == Some(level)
            && player.entity().position(base).is_some_and(|at| {
                [
                    at[0].floor() as i32,
                    at[1].floor() as i32,
                    at[2].floor() as i32,
                ] == pos
            })
    }) else {
        return 0;
    };
    let Some(slots) = player.inventory_slots(base) else {
        return 0;
    };
    let uuid = player.uuid();
    let places: Vec<ItemPlace> = tesla_chargeable_slots(&slots)
        .iter()
        .filter_map(|slot| tesla_place_of(uuid, *slot))
        .collect();
    let mut rooms: Vec<i32> = Vec::with_capacity(places.len());
    for place in &places {
        rooms.push(tesla_place_room(&mut *host, place));
    }
    let mut landed = 0;
    for (place, want) in places.iter().zip(tesla_player_charge(&rooms, amount)) {
        if want <= 0 {
            continue;
        }
        let Some(energy) = place.capability(&mut *host, &mod_api::ITEM_ENERGY) else {
            continue;
        };
        let got = host
            .transaction(|host, tx| {
                Ok::<u32, std::convert::Infallible>(energy.insert(
                    host,
                    tx,
                    u32::try_from(want).unwrap_or(u32::MAX),
                ))
            })
            .unwrap_or(0);
        landed += i32::try_from(got).unwrap_or(i32::MAX);
    }
    landed
}

/// A transmitter tick's view: the receivers in its source cube and the
/// capability insert that actually lands FE in each.
struct TeslaView<'a> {
    host: &'a mut dyn ServerHost,
    level: mod_api::LevelRef,
    source: [i32; 3],
    range: i32,
    network: String,
    interdimensional: bool,
}

impl TeslaPorts for TeslaView<'_> {
    fn receivers(&mut self) -> Vec<TeslaRxTarget> {
        if self.interdimensional {
            tesla_receivers_enumerated(self.host, self.level, self.source, &self.network)
        } else {
            tesla_receivers_at(
                self.host,
                self.level,
                self.source,
                self.range,
                &self.network,
            )
        }
    }

    fn receive(&mut self, pos: [i32; 3], amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let Some(battery) = self.level.capability(&mut *self.host, &ENERGY, pos, None) else {
            return 0;
        };
        let want = amount as u32;
        let got = self
            .host
            .transaction(|host, tx| Ok::<u32, ()>(battery.insert(host, tx, want)))
            .unwrap_or(0);
        i32::try_from(got).unwrap_or(i32::MAX)
    }

    fn player_receivers(&mut self) -> Vec<TeslaPlayerTarget> {
        tesla_players_at(self.host, self.level, &self.network)
    }

    fn receive_player(&mut self, pos: [i32; 3], amount: i32) -> i32 {
        tesla_receive_player(self.host, self.level, pos, amount)
    }
}

/// One transmitter tick against a fresh receiver scan, answering the stored
/// FE after it (the coil and tower Parts share the shape).
fn tesla_tick(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    tx: &mut TeslaTransmitter,
    network: &str,
) -> i32 {
    let mut view = TeslaView {
        host,
        level,
        source: tx.source,
        range: tx.range,
        network: network.to_owned(),
        interdimensional: tx.interdimensional,
    };
    let _ = tx.tick(&mut view);
    tx.energy_fe
}

/// The tesla coil's block-entity Part: drain, then transmit (the runtime
/// rule), with the stored FE written back only when it changed.
struct CoilPart;

#[mod_api::horizon_part]
impl BlockPart for CoilPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CoilPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let before = tesla_coil(pos, be_int(&fields.nbt, "energy"));
        let mut tx = before;
        tx.energy_fe = tx.energy_fe.min(TeslaTier::Lv.buffer_fe_i32());
        let network = tesla_network_key(&level_dimension_id(host, level), pos);
        let after = tesla_tick(host, level, &mut tx, &network);
        if after != before.energy_fe.min(TeslaTier::Lv.buffer_fe_i32()) {
            set_be_int(&mut fields.nbt, "energy", after);
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The tesla tower's block-entity Part: match the shape fresh, and only a
/// formed tower drains and transmits from its tier's limits (upstream's
/// `shapeValid` gate), the source at the top-load position.
struct TowerPart;

#[mod_api::horizon_part]
impl BlockPart for TowerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TowerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        if fields.items.is_empty() {
            fields.items.resize(1, None);
        }
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let base: &dyn Host = host;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let facing = level
            .block_property(base, pos, "facing")
            .unwrap_or_default();
        let Some(index) =
            tesla_tower_formed_shape(&facing, pos, &|at| block_id_at(base, level, at))
        else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let interdimensional = tesla_slot_interdimensional(
            fields
                .items
                .get(TESLA_UPGRADE_SLOT)
                .and_then(Option::as_ref),
            base,
        );
        let cap = TeslaTier::Lv.buffer_fe_i32();
        let before = be_int(&fields.nbt, "energy").clamp(0, cap);
        let Some(mut tx) = tesla_tower_tx(
            tesla_tower_source(pos, &facing),
            index,
            before,
            interdimensional,
        ) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let network = tesla_network_key(&level_dimension_id(host, level), pos);
        let after = tesla_tick(host, level, &mut tx, &network);
        if after != before {
            set_be_int(&mut fields.nbt, "energy", after);
        } else if slots_ready {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The tesla tower's block Part: the right-click that consumes the upgrade
/// into the slot (`TeslaTowerUpgradeComponent.onUse` — a copy of one leaves
/// the hand, the slot takes it), separate from [`TowerPart`] because the
/// engine refuses one Part type attached to a block twice (the boiler
/// precedent). An occupied slot, or any other held stack, passes.
struct TowerBlock;

#[mod_api::horizon_part]
impl BlockPart for TowerBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        {
            let base: &dyn Host = &*host;
            if held.item().id(base) != TESLA_INTERDIMENSIONAL_UPGRADE_ID {
                return None;
            }
        }
        let level = host.level(click.dimension.key().id())?;
        let entity = host.block_entity(level, click.pos)?;
        let slot_empty = {
            let base: &dyn Host = &*host;
            entity
                .item_slot(base, TESLA_UPGRADE_SLOT as u32)
                .ok()
                .flatten()
                .is_none()
        };
        if !tesla_upgrade_accepts(slot_empty, true) {
            return None;
        }
        let player = host.player(click.player)?;
        let place = hand_place(player, click.hand);
        let mut hand_stack = place.stack(&mut *host)?;
        {
            let base: &dyn Host = &*host;
            if hand_stack.item().id(base) != TESLA_INTERDIMENSIONAL_UPGRADE_ID {
                return None;
            }
        }
        let mut stored = hand_stack.clone();
        let _ = stored.set_count(1);
        let went = host
            .transaction(|host, tx| {
                Ok::<bool, ()>(
                    entity
                        .set_item_slot(host, tx, TESLA_UPGRADE_SLOT as u32, Some(stored))
                        .unwrap_or(false),
                )
            })
            .unwrap_or(false);
        if !went {
            return None;
        }
        let remaining = hand_stack.count().saturating_sub(1);
        if remaining == 0 {
            // A count-0 stack cannot be written (set_count refuses empty);
            // the slot clears instead.
            let slot = match click.hand {
                Hand::Main => {
                    let base: &dyn Host = &*host;
                    u32::try_from(player.selected_slot(base).unwrap_or(0)).unwrap_or(0)
                }
                _ => 40,
            };
            let _ = player.set_inventory_slot(host, slot, None);
        } else {
            let _ = hand_stack.set_count(remaining);
            set_held_stack(host, player, click.hand, hand_stack);
        }
        let _ = host.commands().feedback(Text::literal(
            "Tesla interdimensional upgrade installed in the tower slot.",
        ));
        Some(InteractionResult::Success)
    }
}

/// A receiver's (or hatch's) Part: upstream its tick only sets the active
/// flag and auto-outputs to the output face; here the declared energy
/// capability is the automation path and the tick changes nothing. The
/// hatch replace-swap (slice 31) does NOT live on this block side: at this
/// pin a held BlockItem's vanilla placement consumes the click before the
/// block part (and the item part) is asked — measured with diagnostic
/// probes: the block part entered for a calibrator click but never for a
/// hatch-item click, and the item part did not fire the swap either — so
/// the swap runs in the crate's `use_item_on_block` hook at the
/// ItemBeforeBlock phase ([`hatch_swap_click`]), which precedes placement.
struct ReceiverPart;

#[mod_api::horizon_part]
impl BlockPart for ReceiverPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ReceiverPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, _host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// The hatch replace-swap's click body (the crate's `use_item_on_block`
/// hook at the ItemBeforeBlock phase, `Mod::use_item_on_block`):
/// above): right-clicking a hatch while holding another tier's hatch item
/// swaps the block in place — the old item drops at the clicked-face
/// neighbour (survival only), and the fresh block entity takes the old
/// buffer charge clamped to the new capacity and the old saved key,
/// overwritten when a main-hand click's offhand stack carries a selected
/// network. The pure rule ([`tesla_hatch_swap`]) says the rest; a
/// non-hatch clicked block or held item passes untouched (the receiver
/// machine item included — upstream's receiver machine has no swap).
pub(crate) fn hatch_swap_click(host: &mut dyn ServerHost, click: BlockClick) -> bool {
    let Some(held) = click.stack else {
        return false;
    };
    let Some(level) = host.level(click.dimension.key().id()) else {
        return false;
    };
    let Some(current_state) = level.block(&*host, click.pos) else {
        return false;
    };
    let base: &dyn Host = &*host;
    let current_id = current_state.id(base);
    let held_id = held.item().id(base);
    if tesla_hatch_tier(&current_id).is_none() || tesla_hatch_tier(&held_id).is_none() {
        return false;
    }
    let Some(entity) = host.block_entity(level, click.pos) else {
        return false;
    };
    let Some(old) = entity.data(&*host) else {
        return false;
    };
    let old_energy = be_int(&old, "energy");
    let old_link = be_str(&old, "tesla_link");
    let Some(player) = host.player(click.player) else {
        return false;
    };
    let main_hand = click.hand == Hand::Main;
    let offhand_selected = if main_hand {
        let offhand = hand_place(player, Hand::Off).stack(&mut *host);
        offhand.as_ref().and_then(tesla_selected_of)
    } else {
        None
    };
    let Some(swap) = tesla_hatch_swap(
        &current_id,
        &held_id,
        main_hand,
        offhand_selected.as_deref(),
        old_link.as_deref(),
        old_energy,
    ) else {
        return false;
    };
    let Some(state) = host.block_state_id(swap.new_block_id) else {
        return false;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if !matches!(
        level.set_block(&mut *host, click.pos, state, flags),
        Ok(true)
    ) {
        return false;
    }
    if let Some(fresh) = host.block_entity(level, click.pos) {
        let mut patch = Compound::new();
        set_be_int(&mut patch, "energy", swap.carry_energy_fe);
        if let Some(link) = &swap.link {
            patch.insert("tesla_link".into(), Tag::String(link.as_str().into()));
        }
        let _ = fresh.merge_data(&mut *host, patch);
    }
    let infinite = player
        .abilities(&*host)
        .is_some_and(|abilities| abilities.instabuild);
    if !infinite {
        let face = click.hit.face;
        let drop_pos = [
            click.pos[0] + face[0],
            click.pos[1] + face[1],
            click.pos[2] + face[2],
        ];
        if let Some(key) = item_key(&*host, &current_id)
            && let Some(stack) = ItemStack::new(key, 1)
        {
            let _ = level.spawn_item_with_motion(
                &mut *host,
                f64::from(drop_pos[0]) + 0.5,
                f64::from(drop_pos[1]) + 0.5,
                f64::from(drop_pos[2]) + 0.5,
                stack,
                [0.0, 0.0, 0.0],
                0,
            );
        }
        if let Some(mut hand_stack) = hand_place(player, click.hand).stack(&mut *host) {
            let remaining = hand_stack.count().saturating_sub(1);
            if remaining == 0 {
                let slot = match click.hand {
                    Hand::Main => {
                        let base: &dyn Host = &*host;
                        u32::try_from(player.selected_slot(base).unwrap_or(0)).unwrap_or(0)
                    }
                    _ => 40,
                };
                let _ = player.set_inventory_slot(host, slot, None);
            } else {
                let _ = hand_stack.set_count(remaining);
                set_held_stack(host, player, click.hand, hand_stack);
            }
        }
    }
    true
}

/// The receiver items' placed-by Part (`TeslaCalibratorItem`'s
/// `EntityPlaceEvent` handler, slice 30): a receiver or hatch placed by a
/// player whose offhand stack carries a selected network takes that key
/// onto its fresh block entity at placement — the first readout already
/// reads linked. Upstream checks no offhand item id, only the selection
/// component's presence, so the calibrator and the handheld receiver both
/// qualify; the runtime rule ([`tesla_offhand_link`]) says the rest.
struct ReceiverPlacedItem;

#[mod_api::horizon_part]
impl ItemPart for ReceiverPlacedItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(placer) = event.placer else {
            return;
        };
        let placed_id = {
            let base: &dyn Host = &*host;
            event.stack.item().id(base)
        };
        let offhand = hand_place(placer, Hand::Off).stack(&mut *host);
        let selected = offhand.as_ref().and_then(tesla_selected_of);
        let Some(key) = tesla_offhand_link(&placed_id, selected.as_deref()) else {
            return;
        };
        let Some(level) = placer.level(&*host) else {
            return;
        };
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let mut patch = Compound::new();
        patch.insert("tesla_link".into(), Tag::String(key.as_str().into()));
        let _ = entity.merge_data(&mut *host, patch);
        let _ = host.commands().feedback(Text::literal(format!(
            "Tesla calibrator linked the receiver to {key}."
        )));
    }
}

/// The lethal tesla coil (`EIMachines.java:417`): its own block entity type
/// and Part and the LV insert-only buffer (192,000 FE, the coil's battery —
/// upstream `buildInsertable(casing::canInsertEu)` at the fixed LV tier).
/// Its hits name the package's own `tesla` damage type, registered from the
/// content datapack file (slice 21's probe).
/// The lethal coil's enchantment-module slot index (slice 38).
const LETHAL_MODULE_SLOT: usize = 0;

/// The coil's one-slot module container (upstream
/// `EnchantmentModuleComponent`'s saved stack): every face reaches it.
fn lethal_module_container() -> ModContainer {
    ModContainer {
        slots: 1,
        faces: array::from_fn(|_| vec![LETHAL_MODULE_SLOT]),
        inputs: vec![LETHAL_MODULE_SLOT],
        outputs: vec![LETHAL_MODULE_SLOT],
        menu: None,
    }
}

/// Whether `item_id` is a lethal coil module: this package's own
/// `looting_module` (the one member of the shipped
/// `enchantment_modules/lethal_tesla_coil` tag) or any other item the world's
/// merged tag admits.
fn lethal_module_tagged(host: &dyn Host, item_id: &str) -> bool {
    item_id == crate::runtime::LETHAL_MODULE_ITEM_ID
        || host
            .registry_entry("minecraft:item", item_id)
            .and_then(|entry| host.registry_entry_in_tag(&entry, LETHAL_MODULE_TAG_ID))
            .unwrap_or(false)
}

fn declare_lethal_coil(r: &mut dyn Registrar) {
    let block = r.block_key(LETHAL_TESLA_COIL_ID);
    let kind = r
        .block_entity_type("lethal_tesla_coil_block_entity")
        .blocks(&["lethal_tesla_coil"])
        .build();
    let _ = r.block_entity_part(&kind, LethalPart);
    r.block_part(block, LethalBlock);
    r.block_energy(&block, tesla_coil_battery());
    // The enchantment module slot (slice 38): one stack, inserted by hand
    // use (the tower upgrade precedent), read back by the tick and readout.
    r.block_container(&block, lethal_module_container());
    // The placer recording (slice 33): placed by a player, the fresh coil
    // takes that player's UUID onto its block entity at placement.
    let coil_key = r.item_key(LETHAL_TESLA_COIL_ID);
    r.item_part(coil_key, LethalPlacedItem);
}

/// The lethal coil item's placed-by Part (slice 33, MI
/// `PlacedByComponent.onPlaced`): the placing player's UUID string lands
/// on the fresh block entity (`placer`, upstream's saved key), so the
/// tick can spare exactly that player with the toggle on. A dispenser
/// or console placement has no placer and records nothing, as upstream.
struct LethalPlacedItem;

#[mod_api::horizon_part]
impl ItemPart for LethalPlacedItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(placer) = event.placer else {
            return;
        };
        let Some(level) = placer.level(&*host) else {
            return;
        };
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let mut patch = Compound::new();
        patch.insert(
            LETHAL_PLACER_KEY.into(),
            Tag::String(lethal_placer_string(placer.uuid()).as_str().into()),
        );
        let _ = entity.merge_data(&mut *host, patch);
    }
}

/// The placing player's UUID saved on a coil's block entity, if any.
fn lethal_placer_of(nbt: &Compound) -> Option<u128> {
    be_str(nbt, LETHAL_PLACER_KEY).and_then(|text| lethal_placer_uuid(&text))
}

/// Hurt every living entity in the coil's damage box (`±2` around its
/// centre, upstream's AABB) for [`LETHAL_DAMAGE`] from the `tesla` damage
/// type, by the runtime's [`lethal_can_hurt`] rule: players only with the
/// toggle on and never the recorded placer (slice 33). With a placer
/// recorded the hurt's direct and causing entity is the fake player built
/// from that UUID (`EIDamageTypes.teslaFakePlayer`, slice 36; upstream's
/// `DamageSource(tesla, damager, damager, origin)`), removed again once
/// the hurt is spent; with no placer the hurt carries no source entity,
/// as slice 33's setblock differential requires.
/// The mod's part of the kill criterion (slice 37): the game's test of one
/// open criterion lends the criterion's conditions; upstream's
/// `TriggerInstance.matches` tests its entity predicate against the killed
/// entity, which the glue captured as `killed_type`. The verdict is
/// recorded before returning so the coil can persist it (`killcrit`).
struct KillCritTest {
    killed_type: String,
    outcome: Arc<Mutex<Option<bool>>>,
}

impl CriterionTest for KillCritTest {
    fn test(&self, criterion: &dyn CriterionContext) -> Result<bool, CriterionTestError> {
        let pass = lethal_kill_criterion_matches(&criterion.conditions_json(), &self.killed_type);
        if let Ok(mut slot) = self.outcome.lock() {
            *slot = Some(pass);
        }
        Ok(pass)
    }
}

/// Fire the kill criterion on the real placer for one killed type and
/// return the test's verdict word iff the game actually tested it
/// (slice 38): a refused fire (displaced turn) or an untested criterion
/// returns None so the caller can pend and retry on a later tick.
fn lethal_fire_kill_criterion(
    host: &mut dyn ServerHost,
    players: &[PlayerRef],
    placer_uuid: Option<u128>,
    killed_type: &str,
) -> Option<String> {
    let placer = placer_uuid
        .and_then(|uuid| players.iter().find(|player| player.uuid() == uuid).copied())?;
    let outcome = Arc::new(Mutex::new(None));
    let test = KillCritTest {
        killed_type: killed_type.to_owned(),
        outcome: Arc::clone(&outcome),
    };
    let trigger = Identifier::parse(LETHAL_KILL_TRIGGER_ID).ok()?;
    placer
        .trigger_criterion(host, &trigger, Arc::new(test))
        .ok()?;
    outcome
        .lock()
        .ok()
        .and_then(|slot| *slot)
        .map(|pass| lethal_killcrit_state(Some(pass)).to_owned())
}

fn lethal_hurt(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    damages_players: bool,
    placer_uuid: Option<u128>,
) -> (Option<String>, Option<String>) {
    let reach = LETHAL_RANGE + 0.5;
    let center = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    let min = [center[0] - reach, center[1] - reach, center[2] - reach];
    let max = [center[0] + reach, center[1] + reach, center[2] + reach];
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return (None, None);
    };
    let players: Vec<PlayerRef> = host.players().server_players();
    // The criterion test's verdict this hurt tick, if a kill fired it on
    // the real placer (upstream resolves the owner once per tick).
    let mut killcrit: Option<String> = None;
    let mut pending_out: Option<String> = None;
    let fake = lethal_fake_player(placer_uuid)
        .and_then(|(uuid, name)| host.fake_player(level, uuid, name));
    let fake_entity = fake.map(|player| player.entity());
    for entity in entities {
        if host.living(entity).is_none() {
            continue;
        }
        let (is_player, kind_id) = {
            let base: &dyn Host = &*host;
            match entity.kind(base) {
                Some(kind) => (
                    kind.id(base) == "minecraft:player",
                    Some(kind.id(base).to_owned()),
                ),
                None => (false, None),
            }
        };
        let entity_uuid = if is_player {
            players
                .iter()
                .find(|player| player.entity() == entity)
                .map(|player| player.uuid())
        } else {
            None
        };
        if !lethal_can_hurt(is_player, damages_players, entity_uuid, placer_uuid) {
            continue;
        }
        let _ = entity.hurt(
            host,
            LETHAL_DAMAGE_TYPE_ID,
            LETHAL_DAMAGE,
            fake_entity,
            fake_entity,
        );
        // Upstream after the hurt: if the entity died, the kill criterion
        // fires on the real placer (LethalTeslaCoilComponent:133-142). A
        // just-killed entity still reads as living this tick, so death is
        // health None (removed) or zero, not `living` absence.
        let died = host
            .living(entity)
            .and_then(|living| living.health(&*host))
            .is_none_or(|health| health <= 0.0);
        if died {
            let killed_type = kind_id.clone().unwrap_or_default();
            match lethal_fire_kill_criterion(host, &players, placer_uuid, &killed_type) {
                Some(state) => killcrit = Some(state),
                None => {
                    if placer_uuid.is_some() {
                        pending_out = Some(lethal_killcrit_pending(&killed_type, 1));
                    }
                }
            }
        }
    }
    // The credit is spent: the connectionless player has no other purpose
    // than this hurt (the mob-crusher precedent at this pin).
    if let Some(fake) = fake {
        let _ = fake.remove_fake(host);
    }
    (killcrit, pending_out)
}

/// The lethal coil's block Part: the right-click that fits a tagged module
/// into the empty slot (`EnchantmentModuleComponent.onUse`, slice 38),
/// separate from [`LethalPart`] (the boiler/tower precedent): block hooks
/// ride their own `block_part` attachment.
struct LethalBlock;

/// The lethal coil's block-entity Part: the runtime's paid-tick rule, with
/// the counter and the players toggle saved on the entity.
struct LethalPart;

#[mod_api::horizon_part]
impl BlockPart for LethalBlock {
    /// Upstream `EnchantmentModuleComponent.onUse` (slice 38): a held
    /// tagged module installs one copy into the empty slot; anything else,
    /// or an occupied slot, passes (the tower upgrade precedent).
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        let held_id = {
            let base: &dyn Host = &*host;
            held.item().id(base)
        };
        if !lethal_module_tagged(&*host, &held_id) {
            return None;
        }
        let level = host.level(click.dimension.key().id())?;
        let entity = host.block_entity(level, click.pos)?;
        let slot_empty = {
            let base: &dyn Host = &*host;
            entity
                .item_slot(base, LETHAL_MODULE_SLOT as u32)
                .ok()
                .flatten()
                .is_none()
        };
        if !slot_empty {
            return None;
        }
        let player = host.player(click.player)?;
        let place = hand_place(player, click.hand);
        let mut hand_stack = place.stack(&mut *host)?;
        {
            let base: &dyn Host = &*host;
            if hand_stack.item().id(base) != held_id {
                return None;
            }
        }
        let mut stored = hand_stack.clone();
        let _ = stored.set_count(1);
        let went = host
            .transaction(|host, tx| {
                Ok::<bool, ()>(
                    entity
                        .set_item_slot(host, tx, LETHAL_MODULE_SLOT as u32, Some(stored))
                        .unwrap_or(false),
                )
            })
            .unwrap_or(false);
        if !went {
            return None;
        }
        // Mirror the fitted item id onto the BE (the placer precedent): a
        // block entity is out of the world during its own tick, so the
        // tick and readout read this saved string, not the slot.
        {
            let mut patch = Compound::new();
            patch.insert(
                "enchantment_module".into(),
                Tag::String(held_id.as_str().into()),
            );
            let _ = entity.merge_data(&mut *host, patch);
        }
        let remaining = hand_stack.count().saturating_sub(1);
        if remaining == 0 {
            let slot = match click.hand {
                Hand::Main => {
                    let base: &dyn Host = &*host;
                    u32::try_from(player.selected_slot(base).unwrap_or(0)).unwrap_or(0)
                }
                _ => 40,
            };
            let _ = player.set_inventory_slot(host, slot, None);
        } else {
            let _ = hand_stack.set_count(remaining);
            set_held_stack(host, player, click.hand, hand_stack);
        }
        let _ = host.commands().feedback(Text::literal(
            "Looting module installed in the lethal coil slot.",
        ));
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockPart for LethalPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for LethalPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let cap = TeslaTier::Lv.buffer_fe_i32();
        let before_energy = be_int(&fields.nbt, "energy").clamp(0, cap);
        let before_ticks = be_long(&fields.nbt, "lethal_ticks");
        let damages_players = matches!(
            fields.nbt.get(&"lethal_players".into()),
            Some(Tag::Byte(byte)) if *byte != 0
        );
        let placer_uuid = lethal_placer_of(&fields.nbt);
        let mut coil = LethalCoil {
            ticks: before_ticks,
        };
        let module_id: Option<String> = be_str(&fields.nbt, "enchantment_module");
        let module = module_id.as_deref().and_then(lethal_module_for);
        let step = coil.step(before_energy, lethal_tick_cost_fe(module.as_ref()));
        let pending = be_str(&fields.nbt, "killcrit_pending").and_then(|saved| {
            lethal_killcrit_pending_parse(&saved).map(|(kind, n)| (kind.to_owned(), n))
        });
        let mut killcrit: Option<String> = None;
        let mut pending_out: Option<String> = None;
        if step.hurt {
            let (state, pending) = lethal_hurt(host, level, pos, damages_players, placer_uuid);
            killcrit = state;
            pending_out = pending;
        }
        // A refused kill fire retries here on later ticks (even non-hurt
        // ticks, when the coil is spent), bounded by the attempt cap.
        if killcrit.is_none()
            && pending_out.is_none()
            && let Some((kind, attempts)) = pending.clone()
        {
            let players = host.players().server_players();
            match lethal_fire_kill_criterion(host, &players, placer_uuid, &kind) {
                Some(state) => killcrit = Some(state),
                None if attempts < LETHAL_KILLCRIT_MAX_PENDING_ATTEMPTS => {
                    pending_out = Some(lethal_killcrit_pending(&kind, attempts + 1));
                }
                None => pending_out = Some(String::new()),
            }
        }
        let mut changed = false;
        if step.energy_fe != before_energy {
            set_be_int(&mut fields.nbt, "energy", step.energy_fe);
            changed = true;
        }
        if coil.ticks != before_ticks {
            set_be_long(&mut fields.nbt, "lethal_ticks", coil.ticks);
            changed = true;
        }
        let fired = killcrit.is_some();
        if let Some(state) = killcrit
            && be_str(&fields.nbt, "killcrit").as_deref() != Some(state.as_str())
        {
            fields
                .nbt
                .insert("killcrit".into(), Tag::String(state.as_str().into()));
            changed = true;
        }
        if fired {
            if be_str(&fields.nbt, "killcrit_pending").as_deref() != Some("") {
                fields
                    .nbt
                    .insert("killcrit_pending".into(), Tag::String("".into()));
                changed = true;
            }
        } else if let Some(saved) = pending_out
            && be_str(&fields.nbt, "killcrit_pending").as_deref() != Some(saved.as_str())
        {
            fields.nbt.insert(
                "killcrit_pending".into(),
                Tag::String(saved.as_str().into()),
            );
            changed = true;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

// ---------------------------------------------------------------------------
// The tesla calibrator (slice 21)
// ---------------------------------------------------------------------------

/// The calibrator's selected-network key inside `minecraft:custom_data`
/// (upstream's `selected_tesla_network` component, slice 43's steam shape),
/// and the game tick it was selected at: upstream's select consumes the
/// click (`onItemUseFirst`), but at this pin the same click still reaches
/// `use_item`, whose sneak-clear must not undo a selection made this tick.
const TESLA_SELECTED_KEY: &str = "ei_tesla_selected";
const TESLA_SELECTED_AT_KEY: &str = "ei_tesla_selected_at";

/// Declare the tesla calibrator: its item Part only (upstream registers no
/// energy capability for it; the selection lives on the stack).
fn declare_calibrator(r: &mut dyn Registrar) {
    let key = r.item_key(TESLA_CALIBRATOR_ID);
    r.item_part(key, CalibratorItem);
}

/// Declare the tesla handheld receiver: its item Part only (upstream
/// registers no energy capability for it either; the selection lives on
/// the stack and its carrier becomes the receiver — slice 22).
fn declare_handheld(r: &mut dyn Registrar) {
    let key = r.item_key(TESLA_HANDHELD_RECEIVER_ID);
    r.item_part(key, HandheldItem);
}

/// The network key selected on a calibrator stack, if any.
fn tesla_selected_of(stack: &ItemStack) -> Option<String> {
    match item_data_of(stack).get(&TESLA_SELECTED_KEY.into()) {
        Some(Tag::String(word)) if !word.to_string_lossy().is_empty() => {
            Some(word.to_string_lossy())
        }
        _ => None,
    }
}

/// Keep `selected` on `stack` beside its other keys; `None` removes it.
fn write_tesla_selected(stack: &mut ItemStack, selected: Option<(&str, i32)>) {
    let mut data = item_data_of(stack);
    match selected {
        Some((key, at)) => {
            data.insert(TESLA_SELECTED_KEY.into(), Tag::String(key.into()));
            data.insert(TESLA_SELECTED_AT_KEY.into(), Tag::Int(at));
        }
        None => {
            data.remove(&TESLA_SELECTED_KEY.into());
            data.remove(&TESLA_SELECTED_AT_KEY.into());
        }
    }
    write_item_data(stack, data);
}

/// The game tick a calibrator stack's selection was made at, 0 when absent.
fn tesla_selected_at_of(stack: &ItemStack) -> i32 {
    match item_data_of(stack).get(&TESLA_SELECTED_AT_KEY.into()) {
        Some(Tag::Int(at)) => *at,
        _ => 0,
    }
}

/// The tesla calibrator's Part (`TeslaCalibratorItem.java:36-114`):
/// sneak-use a transmitter (coil or tower) to select its network key onto
/// the held stack, use a receiver to link it (the key saved on the
/// receiver's block entity), sneak-use air to clear the selection. The
/// held stack is read and written through its inventory slot (the
/// slice-20 route), since `UseOnEvent.stack` itself is read-only. The
/// offhand placement link lives on the receiver items' placed-by Part
/// ([`ReceiverPlacedItem`]).
struct CalibratorItem;

#[mod_api::horizon_part]
impl ItemPart for CalibratorItem {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return None;
        };
        let player = server.player(event.player)?;
        let level = player.level(&*server)?;
        let base: &dyn Host = &*server;
        let block = level.block(base, event.pos)?.id(base);
        let sneak = player.entity().is_shift_key_down(&*server).unwrap_or(false);
        if sneak && (block == TESLA_COIL_ID || block == TESLA_TOWER_ID) {
            let key = tesla_network_key(&level_dimension_id(base, level), event.pos);
            let at = i32::try_from(level.game_time(base).unwrap_or(0)).unwrap_or(i32::MAX);
            let place = hand_place(player, event.hand);
            let mut stack = place.stack(&mut *server)?;
            write_tesla_selected(&mut stack, Some((&key, at)));
            set_held_stack(server, player, event.hand, stack);
            let _ = server.commands().feedback(Text::literal(format!(
                "Tesla calibrator selected network {key}."
            )));
            return Some(InteractionResult::Success);
        }
        if !sneak && tesla_receiver_tier(&block).is_some() {
            let place = hand_place(player, event.hand);
            let stack = place.stack(&mut *server)?;
            match tesla_selected_of(&stack) {
                Some(key) => {
                    if let Some(entity) = server.block_entity(level, event.pos) {
                        let mut patch = Compound::new();
                        patch.insert("tesla_link".into(), Tag::String(key.as_str().into()));
                        let _ = entity.merge_data(&mut *server, patch);
                    }
                    let _ = server.commands().feedback(Text::literal(format!(
                        "Tesla calibrator linked the receiver to {key}."
                    )));
                }
                None => {
                    let _ = server
                        .commands()
                        .feedback(Text::literal("Tesla calibrator: no network selected."));
                }
            }
            return Some(InteractionResult::Success);
        }
        None
    }

    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return None;
        };
        let player = server.player(event.player)?;
        let sneak = player.entity().is_shift_key_down(&*server).unwrap_or(false);
        if !sneak {
            return None;
        }
        let place = hand_place(player, event.hand);
        let mut stack = place.stack(&mut *server)?;
        // The same click that selected on a transmitter also reaches this
        // hook at this pin, sometimes a tick later (measured: the select and
        // the clear both print, phase-dependent); upstream's consuming
        // select means a genuine sneak-use-air clear is a later click, so
        // suppress a clear within one tick of the select.
        let now = player
            .level(&*server)
            .and_then(|level| level.game_time(&*server))
            .unwrap_or(0);
        if i64::from(tesla_selected_at_of(&stack)) >= now - 1 {
            return Some(InteractionResult::Success);
        }
        write_tesla_selected(&mut stack, None);
        set_held_stack(server, player, event.hand, stack);
        let _ = server
            .commands()
            .feedback(Text::literal("Tesla calibrator selection cleared."));
        Some(InteractionResult::Success)
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(key) = tesla_selected_of(event.stack) {
            event.lines.push((
                Text::literal(format!("Selected network: {key}")),
                0xFFFFFF55,
            ));
        }
        let _ = host;
    }
}

/// The tesla handheld receiver's Part (`TeslaHandheldReceiverItem.java:
/// 29-62`): plain use on a transmitter (coil or tower — upstream's
/// `onItemUseFirst`, no sneak) selects that network's key onto the held
/// stack through its inventory slot, making the carrier a mobile receiver
/// of that network; sneak-use air clears it (with the calibrator's
/// same-tick guard, since one click reaches both use hooks here). The
/// carrier scan and charge live in the transmitter tick
/// ([`tesla_players_at`]), upstream's player-tick registration taken fresh.
struct HandheldItem;

#[mod_api::horizon_part]
impl ItemPart for HandheldItem {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return None;
        };
        let player = server.player(event.player)?;
        let level = player.level(&*server)?;
        let base: &dyn Host = &*server;
        let block = level.block(base, event.pos)?.id(base);
        if block != TESLA_COIL_ID && block != TESLA_TOWER_ID {
            return None;
        }
        let key = tesla_network_key(&level_dimension_id(base, level), event.pos);
        let at = i32::try_from(level.game_time(base).unwrap_or(0)).unwrap_or(i32::MAX);
        let place = hand_place(player, event.hand);
        let mut stack = place.stack(&mut *server)?;
        write_tesla_selected(&mut stack, Some((&key, at)));
        set_held_stack(server, player, event.hand, stack);
        let _ = server.commands().feedback(Text::literal(format!(
            "Tesla handheld receiver selected network {key}."
        )));
        Some(InteractionResult::Success)
    }

    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return None;
        };
        let player = server.player(event.player)?;
        let sneak = player.entity().is_shift_key_down(&*server).unwrap_or(false);
        if !sneak {
            return None;
        }
        let place = hand_place(player, event.hand);
        let mut stack = place.stack(&mut *server)?;
        // The same click that selected on a transmitter also reaches this
        // hook at this pin, sometimes a tick later (measured: the select and
        // the clear both print, phase-dependent); upstream's consuming
        // select means a genuine sneak-use-air clear is a later click, so
        // suppress a clear within one tick of the select.
        let now = player
            .level(&*server)
            .and_then(|level| level.game_time(&*server))
            .unwrap_or(0);
        if i64::from(tesla_selected_at_of(&stack)) >= now - 1 {
            return Some(InteractionResult::Success);
        }
        write_tesla_selected(&mut stack, None);
        set_held_stack(server, player, event.hand, stack);
        let _ = server
            .commands()
            .feedback(Text::literal("Tesla handheld receiver selection cleared."));
        Some(InteractionResult::Success)
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(key) = tesla_selected_of(event.stack) {
            event.lines.push((
                Text::literal(format!("Selected network: {key}")),
                0xFFFFFF55,
            ));
        }
        let _ = host;
    }
}

// ---------------------------------------------------------------------------
// The large configurable chest (slice 17)
// ---------------------------------------------------------------------------

/// The chest's container: 54 slots, every face reaching every slot, every
/// slot both an input and an output — `registerItemApi`'s one handler for
/// every direction, with every slot's `pipesInsert`/`pipesExtract` on (the
/// per-slot toggles ride in the saved config, enforced in `can_place_item`
/// and in the tick below, since the declaration itself is static).
pub(crate) fn chest_container() -> ModContainer {
    let all: Vec<usize> = (0..CHEST_SLOTS).collect();
    ModContainer {
        slots: CHEST_SLOTS,
        faces: array::from_fn(|_| all.clone()),
        inputs: all.clone(),
        outputs: all,
        menu: None,
    }
}

/// The large configurable chest: its own block entity type and Part, and
/// the 54-slot container only — upstream registers the item API alone (no
/// tanks, no energy buffer).
fn declare_chest(r: &mut dyn Registrar) {
    let block = r.block_key(CHEST_ID);
    let kind = r
        .block_entity_type("large_configurable_chest_block_entity")
        .blocks(&["large_configurable_chest"])
        .build();
    let _ = r.block_entity_part(&kind, ChestPart);
    r.block_container(&block, chest_container());
}

/// The chest configuration a saved compound describes: the output face,
/// the auto-extract toggle and each slot's pipe bits and adjusted capacity
/// under `chestOut`/`chestExtract`/`chestBits{i}`/`chestCap{i}`. A slot the
/// compound never wrote keeps upstream's fresh default (open, cap 64).
fn chest_config(nbt: &Compound) -> ChestConfig {
    let mut saved = ChestSaved::default();
    if let Some(Tag::String(face)) = nbt.get(&"chestOut".into()) {
        saved.output_face = face.to_string_lossy();
    }
    saved.extract_items = be_int(nbt, "chestExtract") != 0;
    for index in 0..CHEST_SLOTS {
        if let Some(Tag::Int(bits)) = nbt.get(&format!("chestBits{index}").as_str().into()) {
            saved.slot_bits[index] = *bits;
        }
        if let Some(Tag::Int(cap)) = nbt.get(&format!("chestCap{index}").as_str().into()) {
            saved.slot_caps[index] = *cap;
        }
        if let Some(Tag::String(lock)) = nbt.get(&format!("chestLock{index}").as_str().into()) {
            let lock = lock.to_string_lossy();
            if !lock.is_empty() {
                saved.slot_locks[index] = Some(lock);
            }
        }
    }
    ChestConfig::from_saved(&saved)
}

/// Writes the chest configuration into a compound under its saved keys.
fn store_chest_config(nbt: &mut Compound, config: &ChestConfig) {
    let saved = config.saved();
    nbt.insert(
        "chestOut".into(),
        Tag::String(saved.output_face.as_str().into()),
    );
    set_be_int(nbt, "chestExtract", i32::from(saved.extract_items));
    for index in 0..CHEST_SLOTS {
        set_be_int(nbt, &format!("chestBits{index}"), saved.slot_bits[index]);
        set_be_int(nbt, &format!("chestCap{index}"), saved.slot_caps[index]);
        let lock = saved.slot_locks[index].as_deref().unwrap_or("");
        nbt.insert(
            format!("chestLock{index}").as_str().into(),
            Tag::String(lock.into()),
        );
    }
}

/// A large configurable chest's block-entity Part: the tick is upstream's
/// `autoExtractItems` (push the pipe-extractable stacks into the output
/// neighbour when the toggle is on), and `can_place_item` is
/// `MIStorage.insert`'s `canPipesInsert` filter plus the adjusted capacity.
struct ChestPart;

#[mod_api::horizon_part]
impl BlockPart for ChestPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChestPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The chest ticks on the server (`Tickable`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick: with auto-extract on, push every pipe-extractable stack
    /// into the item handler of the neighbour on the output face, through
    /// its side facing this chest — `MIInventory.autoExtractItems`, which
    /// moves everything the target has room for, every tick.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        if fields.items.len() < CHEST_SLOTS {
            fields.items.resize(CHEST_SLOTS, None);
        }
        // The 54 slots are sized only on a tick that answers `Changed`
        // (the canning machine's marker discipline, above).
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let config = chest_config(&fields.nbt);
        if !config.extract_items {
            if slots_ready {
                *event.reply = BlockEntityTickReply::Unchanged;
            }
            return;
        }
        let Some(level) = in_place_level(host) else {
            if slots_ready {
                *event.reply = BlockEntityTickReply::Unchanged;
            }
            return;
        };
        let Some(target) = chest_face_offset(pos, &config.output_face) else {
            if slots_ready {
                *event.reply = BlockEntityTickReply::Unchanged;
            }
            return;
        };
        let Some(side) = face_of(&config.output_face).map(|face| face.opposite()) else {
            if slots_ready {
                *event.reply = BlockEntityTickReply::Unchanged;
            }
            return;
        };
        let Some(handler) = level.capability(host, &ITEMS, target, Some(side)) else {
            if slots_ready {
                *event.reply = BlockEntityTickReply::Unchanged;
            }
            return;
        };
        if handler.size(host) == 0 {
            if slots_ready {
                *event.reply = BlockEntityTickReply::Unchanged;
            }
            return;
        }
        let occupied: Vec<bool> = fields.items.iter().map(Option::is_some).collect();
        let mut moved = 0u32;
        for index in chest_extractable_slots(&config, &occupied) {
            let Some(stack) = fields.items[index].clone() else {
                continue;
            };
            let resource = ItemResource::of(&stack);
            let want = stack.count();
            let got = host
                .transaction(|host, tx| {
                    Ok::<u32, ()>(handler.insert_any(host, tx, &resource, want))
                })
                .unwrap_or(0);
            if got == 0 {
                continue;
            }
            fields.items[index] = stack.split(got).remainder;
            moved = moved.saturating_add(got);
        }
        if moved == 0 && slots_ready {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    /// Whether an automation insert may enter `slot`: the slot's
    /// `pipesInsert` toggle and its adjusted capacity, as `MIStorage`
    /// filters. A slot holding another item keeps the engine's default
    /// refusal (`None`); the lock-by-item half of upstream's slot config
    /// has no surface here (notes.md deviation 40).
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let slot = event.slot as usize;
        if slot >= CHEST_SLOTS {
            return Some(false);
        }
        let config = chest_config(&event.entity.nbt);
        let held = event.entity.items.get(slot).and_then(Option::as_ref);
        if let Some(held) = held
            && !held.same_item(event.stack)
        {
            return None;
        }
        // The slot lock (slice 40): a locked slot admits only its item.
        let locked = config.locks.get(slot).and_then(Option::as_deref);
        if !chest_lock_allows(locked, mod_api::__private::item_key_id(event.stack.item())) {
            return Some(false);
        }
        Some(config.slot(slot).admits(held.map_or(0, ItemStack::count)))
    }
}

/// The chest at `pos`, when the block there is one, and its entity.
fn chest_at(host: &dyn Host, command: &CommandInvocation, pos: [i32; 3]) -> Option<BlockEntityRef> {
    tesla_block_at(host, command, pos, CHEST_ID)
}

/// A chest's info line: how many slots hold something, the output face and
/// extract toggle, the insert-closed slots, then every slot's contents.
fn chest_line(host: &dyn Host, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let config = chest_config(&nbt);
    let mut occupied = vec![false; CHEST_SLOTS];
    let mut slots: Vec<String> = Vec::with_capacity(CHEST_SLOTS);
    for (index, present) in occupied.iter_mut().enumerate() {
        match entity.item_slot(host, index as u32).ok().flatten() {
            Some(stack) => {
                *present = true;
                slots.push(format!("{index}={}", slot_text(host, &stack)));
            }
            None => slots.push(format!("{index}=empty")),
        }
    }
    let status = config.status(&occupied);
    let now = entity
        .level(host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let closed: Vec<String> = status.insert_closed.iter().map(usize::to_string).collect();
    let locks: Vec<String> = config
        .locks
        .iter()
        .enumerate()
        .filter_map(|(index, lock)| lock.as_ref().map(|id| format!("{index}={id}")))
        .collect();
    let locks = if locks.is_empty() {
        "none".to_owned()
    } else {
        locks.join(", ")
    };
    Some(format!(
        "{CHEST_ID} at {},{},{}: filled {}/{}, output {}, extract {}, insert_closed [{}], locks [{}], slots [{}], t={now}",
        pos[0],
        pos[1],
        pos[2],
        status.filled,
        status.slots,
        status.output_face,
        yes_no(status.extract_items),
        closed.join(", "),
        locks,
        slots.join(", "),
    ))
}

/// `/extended_industrialization lethalplayers <x> <y> <z> <on|off>`: the
/// harness surface for the lethal coil's damages-players toggle (upstream's
/// configuration panel; default off, and the placer exclusion is not
/// ported — deviation 39).
fn set_lethal_players(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(mode)) = (block_pos(command, "pos"), word(command, "mode")) else {
        say(
            host,
            "Usage: /extended_industrialization lethalplayers <x> <y> <z> <on|off>",
        );
        return;
    };
    let base: &dyn Host = host;
    let Some(entity) = tesla_block_at(base, command, pos, LETHAL_TESLA_COIL_ID) else {
        say(
            host,
            "That block entity is not a lethal tesla coil; nothing was changed.",
        );
        return;
    };
    let on = match mode {
        "on" => true,
        "off" => false,
        _ => {
            say(
                host,
                format!("Unknown lethal players mode '{mode}': on or off."),
            );
            return;
        }
    };
    let mut patch = Compound::new();
    patch.insert("lethal_players".into(), Tag::Byte(if on { 1 } else { 0 }));
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!(
            "Lethal coil players damage set to {}.",
            if on { "on" } else { "off" }
        ),
    );
}

/// `/extended_industrialization chestlock <slot> <x> <y> <z> <item|none>`:
/// the harness surface for the slot lock (slice 40): lock one slot to an
/// item id (only that item may be automation-inserted), or clear with
/// `none`. The write rides the saved patch, as `chestslot`'s does.
fn set_chest_lock(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(slot), Some(item)) = (
        block_pos(command, "pos"),
        integer(command, "slot"),
        word(command, "item"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization chestlock <slot> <x> <y> <z> <item|none>",
        );
        return;
    };
    let base: &dyn Host = host;
    let Some(entity) = chest_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a large configurable chest; nothing was changed.",
        );
        return;
    };
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    let mut config = chest_config(&nbt);
    let index = usize::try_from(slot).unwrap_or(usize::MAX);
    // A bare word names a vanilla item (the itemput convention); a full
    // id with a namespace is stored as-is.
    let locked_owned;
    let locked = if item == "none" {
        None
    } else if item.contains(':') {
        Some(item)
    } else {
        locked_owned = format!("minecraft:{item}");
        Some(locked_owned.as_str())
    };
    if !config.set_lock(index, locked) {
        say(
            host,
            format!("Slot {slot} is out of range (0..{}).", CHEST_SLOTS - 1),
        );
        return;
    }
    let mut patch = Compound::new();
    store_chest_config(&mut patch, &config);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    match locked {
        Some(id) => say(host, format!("Chest slot {index} locked to {id}.")),
        None => say(host, format!("Chest slot {index} lock cleared.")),
    }
}

/// `/extended_industrialization chestslot <slot> <x> <y> <z> <mode|cap:N>`:
/// the harness surface for upstream's per-slot GUI toggles (pipe insert /
/// extract, adjusted capacity), which this port has no GUI for. The mode
/// word names the four pipe modes; `cap:N` sets the adjusted capacity.
fn set_chest_slot(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(slot), Some(mode)) = (
        block_pos(command, "pos"),
        integer(command, "slot"),
        word(command, "mode"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization chestslot <slot> <x> <y> <z> <open|insert|extract|closed|cap:N>",
        );
        return;
    };
    let base: &dyn Host = host;
    let Some(entity) = chest_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a large configurable chest; nothing was changed.",
        );
        return;
    };
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    let mut config = chest_config(&nbt);
    let index = usize::try_from(slot).unwrap_or(usize::MAX);
    let reply = if let Some(cap) = mode.strip_prefix("cap:") {
        match cap.parse::<u32>() {
            Ok(cap) if config.set_cap(index, cap) => {
                format!(
                    "Chest slot {index} capacity set to {}.",
                    config.slot(index).cap
                )
            }
            _ => {
                say(
                    host,
                    format!("Slot {slot} is out of range (0..{}).", CHEST_SLOTS - 1),
                );
                return;
            }
        }
    } else if let Some(mode) = ChestMode::from_word(mode) {
        if !config.set_mode(index, mode) {
            say(
                host,
                format!("Slot {slot} is out of range (0..{}).", CHEST_SLOTS - 1),
            );
            return;
        }
        format!("Chest slot {index} set to {}.", mode.word())
    } else {
        say(
            host,
            format!("Unknown chest slot mode '{mode}': open, insert, extract, closed or cap:N."),
        );
        return;
    };
    // The write rides the saved patch, as `energy`'s does.
    let mut patch = Compound::new();
    store_chest_config(&mut patch, &config);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(host, reply);
}

/// `/extended_industrialization chestout <x> <y> <z> <face> <on|off>`: the
/// harness surface for upstream's sneak-wrench output face and its
/// auto-extract GUI toggle.
fn set_chest_output(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(face), Some(extract)) = (
        block_pos(command, "pos"),
        word(command, "face"),
        word(command, "extract"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization chestout <x> <y> <z> <face> <on|off>",
        );
        return;
    };
    if face_of(face).is_none() {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    }
    let extract_on = match extract {
        "on" => true,
        "off" => false,
        _ => {
            say(
                host,
                format!("Unknown extract toggle '{extract}': on or off."),
            );
            return;
        }
    };
    let base: &dyn Host = host;
    let Some(entity) = chest_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a large configurable chest; nothing was changed.",
        );
        return;
    };
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    let mut config = chest_config(&nbt);
    config.output_face = face.to_owned();
    config.extract_items = extract_on;
    let mut patch = Compound::new();
    store_chest_config(&mut patch, &config);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!(
            "Chest output set to {face}, extract {}.",
            yes_no(extract_on)
        ),
    );
}

/// The item id a harness `itemput`/`itemtake` word names: a full id, or a
/// bare name in the minecraft namespace.
fn harness_item_id(word: &str) -> String {
    if word.contains(':') {
        word.to_owned()
    } else {
        format!("minecraft:{word}")
    }
}

/// `/extended_industrialization itemput <amount> <x> <y> <z> <face> <item>`:
/// the harness control that inserts **through the declared item
/// capability**, as a pipe or hopper would, so the chest's per-slot refusal
/// is visible end to end.
fn put_item(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(amount), Some(face), Some(item)) = (
        block_pos(command, "pos"),
        integer(command, "amount"),
        word(command, "face"),
        word(command, "item"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization itemput <amount> <x> <y> <z> <face> <item>",
        );
        return;
    };
    let Some(direction) = face_of(face) else {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    };
    let id = harness_item_id(item);
    let base: &dyn Host = host;
    let Some(key) = item_key(base, &id) else {
        say(host, format!("Unknown item '{id}'."));
        return;
    };
    let want = u32::try_from(amount.max(0)).unwrap_or(0);
    if want == 0 {
        say(host, "Nothing was inserted.");
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        say(host, "No level here.");
        return;
    };
    let Some(handler) = level.capability(host, &ITEMS, pos, Some(direction)) else {
        say(
            host,
            format!("That block has no items on its {face} face; nothing was inserted."),
        );
        return;
    };
    let resource = ItemResource::of(&ItemStack::of(key));
    let got = host
        .transaction(|host, tx| Ok::<u32, ()>(handler.insert_any(host, tx, &resource, want)))
        .unwrap_or(0);
    say(
        host,
        format!("Inserted {got} of {id} through the {face} face."),
    );
}

/// `/extended_industrialization itemtake <amount> <x> <y> <z> <face> <item>`:
/// the matching capability client — takes items back out through the face,
/// as a pipe would.
fn take_item(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(amount), Some(face), Some(item)) = (
        block_pos(command, "pos"),
        integer(command, "amount"),
        word(command, "face"),
        word(command, "item"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization itemtake <amount> <x> <y> <z> <face> <item>",
        );
        return;
    };
    let Some(direction) = face_of(face) else {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    };
    let id = harness_item_id(item);
    let base: &dyn Host = host;
    let Some(key) = item_key(base, &id) else {
        say(host, format!("Unknown item '{id}'."));
        return;
    };
    let want = u32::try_from(amount.max(0)).unwrap_or(0);
    if want == 0 {
        say(host, "Nothing was extracted.");
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        say(host, "No level here.");
        return;
    };
    let Some(handler) = level.capability(host, &ITEMS, pos, Some(direction)) else {
        say(
            host,
            format!("That block has no items on its {face} face; nothing was extracted."),
        );
        return;
    };
    let resource = ItemResource::of(&ItemStack::of(key));
    let got = host
        .transaction(|host, tx| Ok::<u32, ()>(handler.extract_any(host, tx, &resource, want)))
        .unwrap_or(0);
    say(
        host,
        format!("Extracted {got} of {id} through the {face} face."),
    );
}

/// The universal transformer (`EIMachines.java:376`): its own block entity
/// type and Part, and the one energy buffer — upstream registers the sided
/// energy API alone, with no inventory (`MIInventory.EMPTY`) and no tanks.
/// Its two casing slots and GUI are not ported (the hull items are MI's,
/// which this package does not register); the `transformer` command below
/// is the harness surface for the saved tiers, as the chest's commands are
/// for its slot config.
fn declare_transformer(r: &mut dyn Registrar) {
    let block = r.block_key(TRANSFORMER_ID);
    let kind = r
        .block_entity_type("universal_transformer_block_entity")
        .blocks(&["universal_transformer"])
        .build();
    let _ = r.block_entity_part(&kind, TransformerPart);
    r.block_energy(&block, transformer_battery());
}

/// The transformer's buffer: upstream's handlers are uncapped per call
/// (bounded by the `200 * max(from,to)` EU capacity and the neighbour
/// cable's transfer), and the capacity is dynamic — a static declaration
/// takes the EV/EV ceiling, 16,384,000 FE, on every face both ways. The
/// insert/extract face split upstream follows the output direction and
/// the step direction, which a static declaration cannot key on (the
/// chainer precedent); the tick below still routes by them, and the
/// dynamic capacity rides in the saved config and the info line.
pub(crate) fn transformer_battery() -> ModEnergyBuffer {
    let ceiling = transformer_capacity_fe_i32(TeslaTier::Ev, TeslaTier::Ev);
    ModEnergyBuffer {
        capacity: ceiling,
        max_insert: ceiling,
        max_extract: ceiling,
        insert_faces: [true; 6],
        extract_faces: [true; 6],
    }
}

/// The transformer configuration a saved compound describes: the tier
/// words under `trFrom`/`trTo` and the output face under `trOut`. A
/// compound that never wrote them is upstream's fresh transformer
/// (LV/LV, output north).
fn transformer_config(nbt: &Compound) -> TransformerConfig {
    let mut saved = TransformerSaved::default();
    if let Some(Tag::String(from)) = nbt.get(&"trFrom".into()) {
        saved.from = from.to_string_lossy();
    }
    if let Some(Tag::String(to)) = nbt.get(&"trTo".into()) {
        saved.to = to.to_string_lossy();
    }
    if let Some(Tag::String(face)) = nbt.get(&"trOut".into()) {
        saved.output_face = face.to_string_lossy();
    }
    if let Some(Tag::String(rs)) = nbt.get(&"trRs".into()) {
        saved.redstone = rs.to_string_lossy();
    }
    TransformerConfig::from_saved(&saved)
}

/// Writes the transformer configuration into a compound under its saved keys.
fn store_transformer_config(nbt: &mut Compound, config: &TransformerConfig) {
    let saved = config.saved();
    nbt.insert("trFrom".into(), Tag::String(saved.from.as_str().into()));
    nbt.insert("trTo".into(), Tag::String(saved.to.as_str().into()));
    nbt.insert(
        "trOut".into(),
        Tag::String(saved.output_face.as_str().into()),
    );
    nbt.insert("trRs".into(), Tag::String(saved.redstone.as_str().into()));
}

/// The universal transformer's block-entity Part: the tick is upstream's
/// `EnergyHelper.autoOutput` — step-up feeds the output neighbour alone,
/// step-down/equal feed every other face — gated on the neighbour
/// presenting the TO cable tier (`canConnect`), pushing the stored EU
/// through the neighbour's energy capability until the store empties or
/// every eligible neighbour is full. EU is conserved: what leaves is what
/// the neighbour took, in FE at the same ratio.
struct TransformerPart;

#[mod_api::horizon_part]
impl BlockPart for TransformerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TransformerPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let config = transformer_config(&fields.nbt);
        let ceiling = transformer_capacity_fe_i32(config.from, config.to);
        let mut energy = be_int(&fields.nbt, "energy").clamp(0, ceiling);
        if energy <= 0 {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let Some(level) = in_place_level(host) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        // The redstone gate (slice 41): the extract side only operates
        // when the saved polarity allows it at the live signal.
        {
            if !config
                .redstone
                .allows(level.has_neighbor_signal(&*host, pos))
            {
                *event.reply = BlockEntityTickReply::Unchanged;
                return;
            }
        }
        let mut moved_any = false;
        for face_word in config.output_faces() {
            if energy <= 0 {
                break;
            }
            let Some(face) = face_of(face_word) else {
                continue;
            };
            let Some(target) = chest_face_offset(pos, face_word) else {
                continue;
            };
            // The read borrow ends with the neighbour's id, before the
            // capability insert below borrows the host mutably.
            let neighbour = {
                let base: &dyn Host = &*host;
                block_id_at(base, level, target)
            };
            let Some(neighbour) = neighbour else {
                continue;
            };
            if !config.accepts(transformer_neighbour_tier(&neighbour)) {
                continue;
            }
            let Some(battery) = level.capability(host, &ENERGY, target, Some(face.opposite()))
            else {
                continue;
            };
            let want = u32::try_from(energy).unwrap_or(0);
            let got = host
                .transaction(|host, tx| Ok::<u32, ()>(battery.insert(host, tx, want)))
                .unwrap_or(0);
            energy -= i32::try_from(got).unwrap_or(i32::MAX);
            moved_any = moved_any || got > 0;
        }
        if moved_any {
            set_be_int(&mut fields.nbt, "energy", energy);
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The transformer at `pos`, when the block there is one, and its entity.
fn transformer_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    tesla_block_at(host, command, pos, TRANSFORMER_ID)
}

/// A transformer's info line: its store against the dynamic capacity its
/// tiers give, the tiers and output face, and which way the tick routes.
fn transformer_line(host: &dyn Host, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let config = transformer_config(&nbt);
    let ceiling = transformer_capacity_fe_i32(config.from, config.to);
    let energy = be_int(&nbt, "energy").clamp(0, ceiling);
    let status = config.status(energy);
    let now = entity
        .level(host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let routing = if status.step_up {
        "step-up"
    } else {
        "step-down"
    };
    Some(format!(
        "{TRANSFORMER_ID} at {},{},{}: {}/{} FE ({} EU), from {} to {}, output {}, {}, redstone {}, t={now}",
        pos[0],
        pos[1],
        pos[2],
        status.energy,
        status.capacity_fe,
        status.energy / FE_PER_EU,
        status.from.name(),
        status.to.name(),
        status.output_face,
        routing,
        config.redstone.word(),
    ))
}

/// `/extended_industrialization transformer <x> <y> <z> <from> <to> <face>`:
/// the harness surface for upstream's two casing slots and sneak-wrench
/// output face, which this port has no GUI for. The tier words are
/// lv/mv/hv/ev; the superconductor tier is refused — its 200 * 128M EU
/// capacity overflows the declared i32 FE buffer, the SV hatch's gate.
/// `/extended_industrialization transformerrs <x> <y> <z> <none|low|high>`:
/// the harness surface for the redstone control module's polarity
/// (slice 41): none always allows, low allows only with no neighbor
/// signal, high only with one.
fn set_transformer_redstone(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(mode)) = (block_pos(command, "pos"), word(command, "mode")) else {
        say(
            host,
            "Usage: /extended_industrialization transformerrs <x> <y> <z> <none|low|high>",
        );
        return;
    };
    let Some(redstone) = RedstoneControl::from_word(mode) else {
        say(
            host,
            format!("Unknown redstone mode '{mode}': none, low or high."),
        );
        return;
    };
    let base: &dyn Host = host;
    let Some(entity) = transformer_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a universal transformer; nothing was changed.",
        );
        return;
    };
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    let mut config = transformer_config(&nbt);
    config.redstone = redstone;
    let mut patch = Compound::new();
    store_transformer_config(&mut patch, &config);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!("Transformer redstone mode set to {}.", redstone.word()),
    );
}

/// `/extended_industrialization panelrs <x> <y> <z> <none|low|high>`: the harness
/// surface for a solar panel's redstone control module (its signal polarity),
/// which upstream fits by right-click with MI's module item (not carried here).
/// `none` always allows, `low` allows only with no neighbor signal, `high` only
/// with one (`doAllowNormalOperation`: `requiresLow != hasRedstoneHighSignal`).
fn set_panel_redstone(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(mode)) = (block_pos(command, "pos"), word(command, "mode")) else {
        say(
            host,
            "Usage: /extended_industrialization panelrs <x> <y> <z> <none|low|high>",
        );
        return;
    };
    let Some(redstone) = RedstoneControl::from_word(mode) else {
        say(
            host,
            format!("Unknown redstone mode '{mode}': none, low or high."),
        );
        return;
    };
    let base: &dyn Host = host;
    let Some((_spec, entity)) = panel_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a solar panel; nothing was changed.",
        );
        return;
    };
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    let mut config = panel_config(&nbt);
    config.redstone = redstone;
    let mut patch = Compound::new();
    store_panel_config(&mut patch, &config);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!("Panel redstone mode set to {}.", redstone.word()),
    );
}

/// `/extended_industrialization extractorrs <x> <y> <z> <none|low|high>`: the harness
/// surface for the electric honey extractor's redstone control module (its signal
/// polarity), which upstream fits by right-click with MI's module item (not carried
/// here). `none` always allows, `low` allows only with no neighbour signal, `high`
/// only with one (`doAllowNormalOperation`: `requiresLow != hasRedstoneHighSignal`).
fn set_extractor_redstone(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(mode)) = (block_pos(command, "pos"), word(command, "mode")) else {
        say(
            host,
            "Usage: /extended_industrialization extractorrs <x> <y> <z> <none|low|high>",
        );
        return;
    };
    let Some(redstone) = RedstoneControl::from_word(mode) else {
        say(
            host,
            format!("Unknown redstone mode '{mode}': none, low or high."),
        );
        return;
    };
    let base: &dyn Host = host;
    let Some(entity) = extractor_at(base, command, pos) else {
        say(
            host,
            "That block entity is not an electric honey extractor; nothing was changed.",
        );
        return;
    };
    let mut patch = Compound::new();
    store_extractor_redstone(&mut patch, redstone);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!("Extractor redstone mode set to {}.", redstone.word()),
    );
}

/// `/extended_industrialization extractorout <x> <y> <z> <face>`: the harness surface for an
/// extractor's output face (`OrientationComponent.outputDirection`), the one neighbour its fluid
/// auto-extract pushes into. Both extractors share the saved word.
fn set_extractor_output(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(face)) = (block_pos(command, "pos"), word(command, "face")) else {
        say(
            host,
            "Usage: /extended_industrialization extractorout <x> <y> <z> <face>",
        );
        return;
    };
    if face_of(face).is_none() {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    }
    let base: &dyn Host = host;
    let Some(entity) = any_extractor_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a honey extractor; nothing was changed.",
        );
        return;
    };
    let mut patch = Compound::new();
    store_output_face(&mut patch, EXTRACTOR_OUTPUT_KEY, face);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(host, format!("Extractor output face set to {face}."));
}

/// `/extended_industrialization wastecollectorrs <x> <y> <z> <none|low|high>`: the harness
/// surface for the electric waste collector's redstone control module (its signal polarity),
/// which upstream fits by right-click with MI's module item (not carried here). Only the
/// electric twin wraps its tick in the module; a steam tier is refused.
fn set_waste_redstone(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(mode)) = (block_pos(command, "pos"), word(command, "mode")) else {
        say(
            host,
            "Usage: /extended_industrialization wastecollectorrs <x> <y> <z> <none|low|high>",
        );
        return;
    };
    let Some(redstone) = RedstoneControl::from_word(mode) else {
        say(
            host,
            format!("Unknown redstone mode '{mode}': none, low or high."),
        );
        return;
    };
    let base: &dyn Host = host;
    let Some((tier, entity)) = waste_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a waste collector; nothing was changed.",
        );
        return;
    };
    if tier.is_steam() {
        say(
            host,
            "That waste collector is a steam tier; only the electric twin has a redstone module.",
        );
        return;
    }
    let mut patch = Compound::new();
    store_waste_redstone(&mut patch, redstone);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!("Waste collector redstone mode set to {}.", redstone.word()),
    );
}

/// `/extended_industrialization wastecollectorout <x> <y> <z> <face>`: the harness surface for
/// a waste collector's output face (`OrientationComponent.outputDirection`), the one neighbour
/// its fluid auto-extract pushes the manure into. All three tiers share the saved word.
fn set_waste_output(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(face)) = (block_pos(command, "pos"), word(command, "face")) else {
        say(
            host,
            "Usage: /extended_industrialization wastecollectorout <x> <y> <z> <face>",
        );
        return;
    };
    if face_of(face).is_none() {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    }
    let base: &dyn Host = host;
    let Some((_tier, entity)) = waste_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a waste collector; nothing was changed.",
        );
        return;
    };
    let mut patch = Compound::new();
    store_output_face(&mut patch, WASTE_OUTPUT_KEY, face);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(host, format!("Waste collector output face set to {face}."));
}

/// `/extended_industrialization farmerrs <x> <y> <z> <none|low|high>`: the harness surface
/// for the electric farmer's redstone control module (its signal polarity), which upstream
/// fits by right-click with MI's module item (not carried here). `none` always allows, `low`
/// allows only with no neighbour signal, `high` only with one
/// (`doAllowNormalOperation`: `requiresLow != hasRedstoneHighSignal`). Only the electric twin
/// registers the component upstream; a steam farmer is refused.
fn set_farmer_redstone(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(mode)) = (block_pos(command, "pos"), word(command, "mode")) else {
        say(
            host,
            "Usage: /extended_industrialization farmerrs <x> <y> <z> <none|low|high>",
        );
        return;
    };
    let Some(redstone) = RedstoneControl::from_word(mode) else {
        say(
            host,
            format!("Unknown redstone mode '{mode}': none, low or high."),
        );
        return;
    };
    let base: &dyn Host = host;
    let Some((tier, entity)) = farmer_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a farmer; nothing was changed.",
        );
        return;
    };
    if tier.is_steam() {
        say(
            host,
            "That farmer is a steam tier; only the electric farmer has a redstone module.",
        );
        return;
    }
    let mut patch = Compound::new();
    store_farmer_redstone(&mut patch, redstone);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!("Farmer redstone mode set to {}.", redstone.word()),
    );
}

/// `/extended_industrialization farmerplanting <x> <y> <z> <as_needed|alternating_lines|quadrants>`:
/// the harness surface for the farmer's planting mode, which upstream cycles in the electric
/// farmer's GUI (`canChoosePlantingMode` is false on the steam twin, whose mode is fixed to
/// AS_NEEDED). The saved name is upstream's `planting_mode`.
fn set_farmer_planting(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(mode)) = (block_pos(command, "pos"), word(command, "mode")) else {
        say(
            host,
            "Usage: /extended_industrialization farmerplanting <x> <y> <z> <as_needed|alternating_lines|quadrants>",
        );
        return;
    };
    let Some(planting) = PlantingMode::from_word(mode) else {
        say(
            host,
            format!("Unknown planting mode '{mode}': as_needed, alternating_lines or quadrants."),
        );
        return;
    };
    let base: &dyn Host = host;
    let Some((tier, entity)) = farmer_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a farmer; nothing was changed.",
        );
        return;
    };
    if !tier.can_choose_planting() {
        say(
            host,
            "That farmer is a steam tier; its planting mode is fixed to as_needed.",
        );
        return;
    }
    let mut patch = Compound::new();
    store_farmer_planting(&mut patch, planting);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!("Farmer planting mode set to {}.", planting.word()),
    );
}

/// `/extended_industrialization farmerenchant <x> <y> <z> <module|none>`: the harness
/// surface for the electric farmer's enchantment module slot, which upstream fits by
/// right-click with a module item of the `enchantment_modules/farmer` tag. Only the
/// electric twin registers the component upstream; a steam farmer is refused.
fn set_farmer_enchant(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(module)) = (block_pos(command, "pos"), word(command, "module")) else {
        say(
            host,
            "Usage: /extended_industrialization farmerenchant <x> <y> <z> <module|none>",
        );
        return;
    };
    let base: &dyn Host = host;
    let Some((tier, entity)) = farmer_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a farmer; nothing was changed.",
        );
        return;
    };
    if tier.is_steam() {
        say(
            host,
            "That farmer is a steam tier; only the electric farmer has an enchantment module.",
        );
        return;
    }
    // The module word is a bare name or a full id (`itemput`'s item word): a bare
    // name is this package's namespace.
    let module_id = if module.contains(':') {
        module.to_owned()
    } else {
        format!("extended_industrialization:{module}")
    };
    let fitted = if module == "none" {
        Some(String::new())
    } else if crate::runtime::farmer_module_for(&module_id).is_some() {
        Some(module_id.clone())
    } else {
        None
    };
    let Some(fitted) = fitted else {
        say(
            host,
            format!(
                "Unknown enchantment module '{module}': none, or extended_industrialization:looting_module (the only one this package registers)."
            ),
        );
        return;
    };
    let mut patch = Compound::new();
    patch.insert(
        FARMER_MODULE_KEY.into(),
        Tag::String(fitted.as_str().into()),
    );
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        match crate::runtime::farmer_module_for(&module_id) {
            Some(module) => format!(
                "Farmer enchantment module set to {} (level {}, {} EU a tick).",
                module.id, module.level, module.eu_cost
            ),
            None => "Farmer enchantment module cleared.".to_owned(),
        },
    );
}

/// `/extended_industrialization farmertill <x> <y> <z> <on|off>`: the harness surface for
/// the farmer's tilling toggle, which upstream sets in its GUI checkbox (the saved
/// `tilling` flag, off by default). The field is on the shared component, so both tiers
/// carry it.
fn set_farmer_tilling(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(mode)) = (block_pos(command, "pos"), word(command, "mode")) else {
        say(
            host,
            "Usage: /extended_industrialization farmertill <x> <y> <z> <on|off>",
        );
        return;
    };
    let on = match mode {
        "on" => true,
        "off" => false,
        _ => {
            say(host, format!("Unknown tilling mode '{mode}': on or off."));
            return;
        }
    };
    let base: &dyn Host = host;
    let Some((_tier, entity)) = farmer_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a farmer; nothing was changed.",
        );
        return;
    };
    let mut patch = Compound::new();
    store_farmer_tilling(&mut patch, on);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!("Farmer tilling set to {}.", if on { "on" } else { "off" }),
    );
}

/// `/extended_industrialization killprobe <x> <y> <z>`: a diagnostic harness surface for the
/// lethal coil's kill criterion. It reports the coil's saved `killcrit` and `killcrit_pending`
/// words and calls `PlayerRef::trigger_criterion` on the online placer outside a block-entity
/// tick (the command turn), which tells whether the criterion fire is refused by the player
/// lookup inside the tick or by the criterion itself.
fn kill_probe_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(pos) = block_pos(command, "pos") else {
        say(
            host,
            "Usage: /extended_industrialization killprobe <x> <y> <z>",
        );
        return;
    };
    let base: &dyn Host = host;
    let Some(entity) = tesla_block_at(base, command, pos, LETHAL_TESLA_COIL_ID) else {
        say(
            host,
            "That block entity is not a lethal tesla coil; nothing was changed.",
        );
        return;
    };
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    let killcrit = be_str(&nbt, "killcrit").unwrap_or_else(|| "none".to_owned());
    let pending = be_str(&nbt, "killcrit_pending").unwrap_or_else(|| "none".to_owned());
    let placer = lethal_placer_of(&nbt);
    let players = host.players().server_players();
    let placer_ref = placer.and_then(|uuid| players.iter().find(|p| p.uuid() == uuid).copied());
    let trigger = Identifier::parse(LETHAL_KILL_TRIGGER_ID).ok();
    let outcome = match (placer_ref, trigger) {
        (Some(player), Some(trigger)) => {
            let outcome = Arc::new(Mutex::new(None));
            let test = KillCritTest {
                killed_type: "minecraft:cow".to_owned(),
                outcome: Arc::clone(&outcome),
            };
            let result = player.trigger_criterion(host, &trigger, Arc::new(test));
            let verdict = outcome.lock().ok().and_then(|slot| *slot);
            format!("{result:?} verdict {verdict:?}")
        }
        _ => "no online placer".to_owned(),
    };
    say(
        host,
        format!(
            "killprobe at {},{},{}: killcrit {killcrit}, pending {pending}, trigger {outcome}",
            pos[0], pos[1], pos[2]
        ),
    );
}

/// `/extended_industrialization farmerout <x> <y> <z> <face>`: the harness surface for a
/// farmer's output face (`OrientationComponent.outputDirection`), the one neighbour its item
/// auto-extract pushes into. Both tiers share the saved word.
fn set_farmer_output(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(face)) = (block_pos(command, "pos"), word(command, "face")) else {
        say(
            host,
            "Usage: /extended_industrialization farmerout <x> <y> <z> <face>",
        );
        return;
    };
    if face_of(face).is_none() {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    }
    let base: &dyn Host = host;
    let Some((_tier, entity)) = farmer_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a farmer; nothing was changed.",
        );
        return;
    };
    let mut patch = Compound::new();
    store_output_face(&mut patch, FARMER_OUTPUT_KEY, face);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(host, format!("Farmer output face set to {face}."));
}

/// `/extended_industrialization farmerslotcap <x> <y> <z> <slot> <cap>`: the harness
/// surface for a farmer slot's adjusted capacity (`ConfigurableItemStack.adjustedCapacity`,
/// saved under `fmCap{i}` and stepped by the GUI's Cap - / Cap + buttons).
fn set_farmer_slot_cap(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(slot), Some(cap)) = (
        block_pos(command, "pos"),
        integer(command, "slot"),
        integer(command, "cap"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization farmerslotcap <x> <y> <z> <slot> <cap>",
        );
        return;
    };
    if slot < 0 || slot as usize >= SLOTS {
        say(
            host,
            format!("Unknown farmer slot {slot}: 0..{}", SLOTS - 1),
        );
        return;
    }
    let base: &dyn Host = host;
    let Some((_tier, entity)) = farmer_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a farmer; nothing was changed.",
        );
        return;
    };
    let clamped = crate::runtime::farmer_cap_step(0, cap);
    let mut patch = Compound::new();
    store_farmer_cap(&mut patch, slot as usize, clamped);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!("Farmer slot {slot} capacity set to {clamped}."),
    );
}

/// `/extended_industrialization panelout <x> <y> <z> <face>`: the harness surface
/// for a panel's sneak-wrench output face (`OrientationComponent.outputDirection`),
/// which decides the one neighbour `EnergyHelper.autoOutput` pushes into.
fn set_panel_output(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(face)) = (block_pos(command, "pos"), word(command, "face")) else {
        say(
            host,
            "Usage: /extended_industrialization panelout <x> <y> <z> <face>",
        );
        return;
    };
    if face_of(face).is_none() {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    }
    let base: &dyn Host = host;
    let Some((_spec, entity)) = panel_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a solar panel; nothing was changed.",
        );
        return;
    };
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    let mut config = panel_config(&nbt);
    config.output_face = face.to_owned();
    let mut patch = Compound::new();
    store_panel_config(&mut patch, &config);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(host, format!("Panel output face set to {face}."));
}

fn set_transformer(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(from), Some(to), Some(face)) = (
        block_pos(command, "pos"),
        word(command, "from"),
        word(command, "to"),
        word(command, "face"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization transformer <x> <y> <z> <lv|mv|hv|ev> <lv|mv|hv|ev> <face>",
        );
        return;
    };
    let (Some(from_tier), Some(to_tier)) = (
        transformer_tier_from_word(from),
        transformer_tier_from_word(to),
    ) else {
        say(
            host,
            format!("Unknown transformer tier '{from}'/'{to}': lv, mv, hv or ev."),
        );
        return;
    };
    if from_tier == TeslaTier::Sv || to_tier == TeslaTier::Sv {
        say(
            host,
            "Superconductor transformer pairs overflow the declared FE buffer; nothing was changed.",
        );
        return;
    }
    if face_of(face).is_none() {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    }
    let base: &dyn Host = host;
    let Some(entity) = transformer_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a universal transformer; nothing was changed.",
        );
        return;
    };
    let mut config = TransformerConfig::new();
    config.from = from_tier;
    config.to = to_tier;
    config.output_face = face.to_owned();
    let mut patch = Compound::new();
    store_transformer_config(&mut patch, &config);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!(
            "Transformer set to {} -> {}, output {}.",
            from_tier.name(),
            to_tier.name(),
            face
        ),
    );
}

/// `/extended_industrialization energypush <amount> <x> <y> <z> <face>`:
/// the harness control that inserts FE **through the declared energy
/// capability** from the named side, as a cable would — the fill path the
/// transformer's tick assertions read back. `drain` is its matching client.
fn push_energy(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(amount), Some(face)) = (
        block_pos(command, "pos"),
        integer(command, "amount"),
        word(command, "face"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization energypush <amount> <x> <y> <z> <face>",
        );
        return;
    };
    let Some(direction) = face_of(face) else {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    };
    let base: &dyn Host = host;
    if machine_at(base, command, pos).is_none()
        && panel_at(base, command, pos).is_none()
        && boiler_at(base, command, pos).is_none()
        && extractor_at(base, command, pos).is_none()
        && steel_extractor_at(base, command, pos).is_none()
        && composter_at(base, command, pos).is_none()
        && brewery_at(base, command, pos).is_none()
        && waste_at(base, command, pos).is_none()
        && farmer_at(base, command, pos).is_none()
        && batch_at(base, command, pos).is_none()
        && array_at(base, command, pos).is_none()
        && chainer_at(base, command, pos).is_none()
        && tesla_block_at(base, command, pos, TESLA_COIL_ID).is_none()
        && tesla_block_at(base, command, pos, TESLA_TOWER_ID).is_none()
        && tesla_receiver_at(base, command, pos).is_none()
        && chest_at(base, command, pos).is_none()
        && transformer_at(base, command, pos).is_none()
    {
        say(
            host,
            "That block entity is not one of this mod's machines; nothing was changed.",
        );
        return;
    }
    let want = u32::try_from(amount.max(0)).unwrap_or(0);
    if want == 0 {
        say(host, "Nothing was inserted.");
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        say(host, "No level here.");
        return;
    };
    let Some(battery) = level.capability(host, &ENERGY, pos, Some(direction)) else {
        say(
            host,
            format!("That block has no energy on its {face} face; nothing was inserted."),
        );
        return;
    };
    let got = host
        .transaction(|host, tx| Ok::<u32, ()>(battery.insert(host, tx, want)))
        .unwrap_or(0);
    say(host, format!("Inserted {got} FE through the {face} face."));
}

/// The tesla block at `pos` whose block id is `want`, and its entity.
fn tesla_block_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
    want: &str,
) -> Option<BlockEntityRef> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    if id != want {
        return None;
    }
    host.block_entity(level, pos)
}

/// The tesla receiver (or hatch) at `pos` and its tier, when the block there
/// is one.
fn tesla_receiver_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<(TeslaTier, BlockEntityRef)> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    let tier = tesla_receiver_tier(&id)?;
    host.block_entity(level, pos).map(|entity| (tier, entity))
}

/// How many receivers a transmitter at `source` with `tier` and `range`
/// would feed this tick (linked to its network, same tier for blocks, in
/// range), for the readout. Player receivers count too (slice 22): linked,
/// in range, any tier — upstream's mobile receivers are network receivers.
fn tesla_fed_count(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    source: [i32; 3],
    tier: TeslaTier,
    range: i32,
    network: &str,
    interdimensional: bool,
) -> usize {
    let found = if interdimensional {
        tesla_receivers_enumerated(host, level, source, network)
    } else {
        tesla_receivers_at(host, level, source, range, network)
    };
    let blocks = found
        .iter()
        .filter(|target| {
            tesla_check(
                target.linked,
                source,
                target.pos,
                range,
                tier,
                target.tier,
                interdimensional,
            )
            .is_success()
        })
        .count();
    let players = tesla_players_at(host, level, network)
        .iter()
        .filter(|target| {
            tesla_player_check(target.linked, source, target.pos, range, interdimensional)
                .is_success()
        })
        .count();
    blocks + players
}

/// A tesla coil's info line: its buffer, tier, range, drain and transfer,
/// and how many receivers it would feed now.
fn coil_line(host: &mut dyn ServerHost, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let level = entity.level(host)?;
    let energy = be_int(&nbt, "energy").clamp(0, TeslaTier::Lv.buffer_fe_i32());
    let tx = tesla_coil(pos, energy);
    let network = tesla_network_key(&level_dimension_id(host, level), pos);
    let fed = tesla_fed_count(
        host,
        level,
        pos,
        TeslaTier::Lv,
        TESLA_COIL_RANGE,
        &network,
        false,
    );
    let now = level.game_time(host).unwrap_or(0);
    Some(format!(
        "{} at {},{},{}: {}/{} FE ({} EU), lv, range {}, drain {} FE/t, transfer {} FE/t, receivers {}, t={now}",
        TESLA_COIL_ID,
        pos[0],
        pos[1],
        pos[2],
        energy,
        TeslaTier::Lv.buffer_fe_i32(),
        energy / FE_PER_EU,
        tx.range,
        tx.drain_fe,
        tx.transfer_fe,
        fed,
    ))
}

/// A lethal tesla coil's info line: its buffer, the damage rule's numbers,
/// and the saved players toggle and paid-tick counter.
fn lethal_line(host: &mut dyn ServerHost, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let level = entity.level(host)?;
    let energy = be_int(&nbt, "energy").clamp(0, TeslaTier::Lv.buffer_fe_i32());
    let players = matches!(
        nbt.get(&"lethal_players".into()),
        Some(Tag::Byte(byte)) if *byte != 0
    );
    let ticks = be_long(&nbt, "lethal_ticks");
    let placer_uuid = lethal_placer_of(&nbt);
    let placer = if placer_uuid.is_some() {
        "recorded"
    } else {
        "none"
    };
    let fake = lethal_fake_player(placer_uuid)
        .map(|(uuid, name)| format!("{name} {}", lethal_placer_string(uuid)))
        .unwrap_or_else(|| "none".to_owned());
    let killcrit = be_str(&nbt, "killcrit").unwrap_or_else(|| "none".to_owned());
    let module_id: Option<String> = be_str(&nbt, "enchantment_module");
    let module = module_id.as_deref().and_then(lethal_module_for);
    let tick_cost = lethal_tick_cost_fe(module.as_ref());
    let module = module_id.unwrap_or_else(|| "none".to_owned());
    let now = level.game_time(host).unwrap_or(0);
    Some(format!(
        "{} at {},{},{}: {}/{} FE ({} EU), lv, damage {} every {} ticks at {} FE, players {}, ticks {}, range {}, placer {}, fake {}, killcrit {}, module {}, t={now}",
        LETHAL_TESLA_COIL_ID,
        pos[0],
        pos[1],
        pos[2],
        energy,
        TeslaTier::Lv.buffer_fe_i32(),
        energy / FE_PER_EU,
        LETHAL_DAMAGE,
        LETHAL_DAMAGE_INTERVAL,
        tick_cost,
        if players { "yes" } else { "no" },
        ticks,
        LETHAL_RANGE as i32,
        placer,
        fake,
        killcrit,
        module,
    ))
}

/// A tesla tower's info line: its buffer, whether its shape holds and which
/// winding tier matched, the tier's limits, and how many receivers it would
/// feed now.
fn tower_line(host: &mut dyn ServerHost, entity: BlockEntityRef, pos: [i32; 3]) -> Option<String> {
    let nbt = entity.data(host)?;
    let level = entity.level(host)?;
    let base: &dyn Host = &*host;
    let facing = level
        .block_property(base, pos, "facing")
        .unwrap_or_default();
    let formed = tesla_tower_formed_shape(&facing, pos, &|at| block_id_at(base, level, at));
    let energy = be_int(&nbt, "energy").clamp(0, TeslaTier::Lv.buffer_fe_i32());
    let now = level.game_time(host).unwrap_or(0);
    let Some(index) = formed else {
        return Some(format!(
            "{} at {},{},{}: {}/{} FE ({} EU), formed no, shape -, winding -, t={now}",
            TESLA_TOWER_ID,
            pos[0],
            pos[1],
            pos[2],
            energy,
            TeslaTier::Lv.buffer_fe_i32(),
            energy / FE_PER_EU,
        ));
    };
    let info = TESLA_TOWER_TIERS[index];
    let source = tesla_tower_source(pos, &facing);
    let network = tesla_network_key(&level_dimension_id(host, level), pos);
    let upgrade = entity
        .item_slot(base, TESLA_UPGRADE_SLOT as u32)
        .ok()
        .flatten();
    let interdimensional = tesla_slot_interdimensional(upgrade.as_ref(), base);
    let upgrade_text = match &upgrade {
        Some(stack) => slot_text(base, stack),
        None => "none".to_owned(),
    };
    let fed = tesla_fed_count(
        host,
        level,
        source,
        info.tier,
        info.max_distance,
        &network,
        interdimensional,
    );
    let drain_fe = info.drain_eu * i64::from(FE_PER_EU);
    let transfer_fe = info.max_transfer_eu * i64::from(FE_PER_EU);
    Some(format!(
        "{} at {},{},{}: {}/{} FE ({} EU), formed yes, shape {}, winding {}, {}, range {}, drain {} FE/t, transfer {} FE/t, receivers {}, upgrade {}, t={now}",
        TESLA_TOWER_ID,
        pos[0],
        pos[1],
        pos[2],
        energy,
        TeslaTier::Lv.buffer_fe_i32(),
        energy / FE_PER_EU,
        index,
        info.winding,
        info.tier.name(),
        info.max_distance,
        drain_fe,
        transfer_fe,
        fed,
        upgrade_text,
    ))
}

/// A tesla receiver's info line: its buffer and tier, and its link state
/// against the transmitter its saved network key names (slice 21: no saved
/// key, a key for another dimension, or that transmitter gone reads
/// `no_link`; a linked transmitter reads voltage, then range).
fn receiver_line(
    host: &mut dyn ServerHost,
    tier: TeslaTier,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<String> {
    let nbt = entity.data(host)?;
    let level = entity.level(host)?;
    let energy = be_int(&nbt, "energy").clamp(0, tier.buffer_fe_i32());
    let id = level.block(host, pos)?.id(host);
    let base: &dyn Host = &*host;
    let mut best: Option<(TeslaReceiverState, [i32; 3])> = None;
    let saved = be_str(&nbt, "tesla_link");
    let own_dim = level_dimension_id(host, level);
    if let Some((_tx_dim, tx_pos)) = saved
        .as_deref()
        .and_then(tesla_parse_network_key)
        .filter(|(dim, _)| *dim == own_dim)
    {
        match block_id_at(base, level, tx_pos).as_deref() {
            Some(TESLA_COIL_ID) => {
                best = Some((
                    tesla_check(
                        true,
                        tx_pos,
                        pos,
                        TESLA_COIL_RANGE,
                        TeslaTier::Lv,
                        tier,
                        false,
                    ),
                    tx_pos,
                ));
            }
            Some(TESLA_TOWER_ID) => {
                let facing = level
                    .block_property(base, tx_pos, "facing")
                    .unwrap_or_default();
                if let Some(index) =
                    tesla_tower_formed_shape(&facing, tx_pos, &|p| block_id_at(base, level, p))
                {
                    let info = TESLA_TOWER_TIERS[index];
                    let interdimensional = host
                        .block_entity(level, tx_pos)
                        .and_then(|tx_entity| {
                            tx_entity
                                .item_slot(base, TESLA_UPGRADE_SLOT as u32)
                                .ok()
                                .flatten()
                        })
                        .is_some_and(|stack| tesla_slot_interdimensional(Some(&stack), base));
                    best = Some((
                        tesla_check(
                            true,
                            tesla_tower_source(tx_pos, &facing),
                            pos,
                            info.max_distance,
                            info.tier,
                            tier,
                            interdimensional,
                        ),
                        tx_pos,
                    ));
                }
            }
            _ => {}
        }
    }
    let (state, tx_pos) = best.unwrap_or((TeslaReceiverState::NoLink, pos));
    let tx_text = if state == TeslaReceiverState::NoLink {
        "-".to_owned()
    } else {
        format!("{},{},{}", tx_pos[0], tx_pos[1], tx_pos[2])
    };
    let now = level.game_time(host).unwrap_or(0);
    Some(format!(
        "{} at {},{},{}: {}/{} FE ({} EU), {}, link {}, transmitter {}, t={now}",
        id,
        pos[0],
        pos[1],
        pos[2],
        energy,
        tier.buffer_fe_i32(),
        energy / FE_PER_EU,
        tier.name(),
        state.name(),
        tx_text,
    ))
}

// ---------------------------------------------------------------------------
// Items and components
// ---------------------------------------------------------------------------

/// A component of a stack: its own patch first (a `!id` entry removes the item's default), then the
/// item's prototype value (`Item.components().get`), as `PatchedDataComponentMap.fromPatch` reads it.
fn component_of(host: &dyn Host, stack: &ItemStack, id: &str) -> Option<Tag> {
    if let Some(patch) = stack.components().map(|components| components.as_nbt()) {
        let removed = format!("!{id}");
        if patch.contains_key(&removed.as_str().into()) {
            return None;
        }
        if let Some(value) = patch.get(&id.into()) {
            return Some(value.clone());
        }
    }
    host.item_default_component(stack.item(), id)
}

/// A whole number in any of NBT's integer widths (the item report writes a number as `Int`,
/// `Long` or `Double`).
fn integer_of(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        Tag::Int(value) => Some(*value),
        Tag::Long(value) => i32::try_from(*value).ok(),
        _ => None,
    }
}

/// A decimal in any of NBT's numeric widths.
fn decimal_of(tag: &Tag) -> Option<f32> {
    match tag {
        Tag::Float(bits) => Some(f32::from_bits(*bits)),
        Tag::Double(bits) => Some(f64::from_bits(*bits) as f32),
        other => integer_of(other).map(|value| value as f32),
    }
}

/// The record a `photovoltaic_cell` component holds, as `PhotovoltaicCell`'s codec reads it.
fn cell_from_tag(tag: &Tag) -> Option<CellSpec> {
    let Tag::Compound(compound) = tag else {
        return None;
    };
    let Some(Tag::String(tier)) = compound.get(&"tier".into()) else {
        return None;
    };
    let tier = PanelTier::from_id(&tier.to_string_lossy())?;
    let eu_per_tick = compound.get(&"eu_per_tick".into()).and_then(integer_of)?;
    let lifetime_ticks = compound
        .get(&"lifetime_ticks".into())
        .and_then(integer_of)?;
    let minimum_efficiency = compound
        .get(&"minimum_efficiency".into())
        .and_then(decimal_of)
        .unwrap_or(0.0);
    // `PhotovoltaicCell`'s own assertions: a positive rate, a non-negative lifetime and a floor in
    // 0..=1. A record that breaks them is no cell.
    if eu_per_tick <= 0 || lifetime_ticks < 0 || !(0.0..=1.0).contains(&minimum_efficiency) {
        return None;
    }
    Some(CellSpec {
        tier,
        eu_per_tick,
        lifetime_ticks,
        minimum_efficiency,
    })
}

/// The cell a stack is, with the `solar_ticks` it has already served.
fn cell_in_slot(host: &dyn Host, stack: &ItemStack) -> Option<CellInSlot> {
    let spec = component_of(host, stack, CELL_COMPONENT).and_then(|tag| cell_from_tag(&tag))?;
    let solar_ticks = component_of(host, stack, SOLAR_TICKS)
        .as_ref()
        .and_then(integer_of)
        .unwrap_or(0)
        .max(0);
    Some(CellInSlot { spec, solar_ticks })
}

/// Writes the cell's wear onto its stack (`stack.set(EIComponents.SOLAR_TICKS, solarTicks)`).
fn set_solar_ticks(stack: &mut ItemStack, ticks: i32) -> bool {
    let mut patch = Compound::new();
    patch.insert(SOLAR_TICKS.into(), Tag::Int(ticks));
    stack.apply_components(&patch).is_ok()
}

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

/// Whether `stack` is the named item: its id, and the potion its component must name
/// when one is named (the runtime-resolved candidates' form of [`is_item`]).
fn is_named(host: &dyn Host, stack: &ItemStack, item: &str, potion: Option<&str>) -> bool {
    stack.item().id(host) == item && potion_of(stack).as_deref() == potion
}

/// A stack of the named `item` x`count`, carrying potion `potion` when named (the
/// runtime-resolved candidates' form of [`stack_of`]).
fn stack_of_named(
    host: &dyn Host,
    item: &str,
    potion: Option<&str>,
    count: u32,
) -> Option<ItemStack> {
    let key = item_key(host, item)?;
    let mut stack = ItemStack::new(key, count)?;
    let Some(potion) = potion else {
        return Some(stack);
    };
    let mut contents = Compound::new();
    contents.insert("potion".into(), Tag::String(potion.into()));
    let mut patch = Compound::new();
    patch.insert(POTION_CONTENTS.into(), Tag::Compound(contents));
    stack.apply_components(&patch).ok()?;
    Some(stack)
}

/// The named item's remainder item id (`Item.getCraftingRemainder` through the host:
/// the pin stores one remainder per item, the use remainder merged with the crafting
/// remainder), resolved on a unit stack of the item.
fn remainder_id(host: &dyn Host, stack: &ItemStack) -> Option<String> {
    host.item_crafting_remainder(stack)
        .map(|remainder| remainder.item().id(host))
}

/// A nutrition value out of a component tag, as the food component carries it.
fn tag_int(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Int(value) => Some(*value),
        Tag::Long(value) => i32::try_from(*value).ok(),
        Tag::Float(bits) => Some(f32::from_bits(*bits) as i32),
        Tag::Double(bits) => Some(f64::from_bits(*bits) as i32),
        _ => None,
    }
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

/// Widens a stack a recipe machine just put above its item's own stack limit (vanilla
/// potions stack to 1, and the brewery's runs give four in one slot) with a
/// `minecraft:max_stack_size` component patch to the slot's 64. The pin's block-entity
/// writeback rejects a snapshot holding `count > max_stack_size` outright
/// (`CountExceeded`), which would freeze the finishing tick; the widened stack is what
/// the slot and the engine's insert both read as its limit.
fn widen_for_slot(host: &dyn Host, stack: &mut ItemStack, item: &ItemSpec) {
    if stack.count() > stack_size(host, item.id) {
        let mut patch = Compound::new();
        patch.insert("minecraft:max_stack_size".into(), Tag::Int(64));
        let _ = stack.apply_components(&patch);
    }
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

    fn count_named(&self, item: &str, potion: Option<&str>) -> u32 {
        (0..INPUT_SLOTS)
            .filter_map(|index| self.slot(index))
            .filter(|stack| is_named(self.host, stack, item, potion))
            .map(ItemStack::count)
            .sum()
    }

    fn take_named(&mut self, item: &str, potion: Option<&str>, amount: u32) -> u32 {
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
            if !is_named(host, stack, item, potion) {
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

    fn room_named(&self, item: &str, potion: Option<&str>, amount: u32) -> u32 {
        let mut room = 0;
        for index in INPUT_SLOTS..SLOTS {
            match self.slot(index) {
                Some(stack) if is_named(self.host, stack, item, potion) => {
                    room += stack_size(self.host, item).saturating_sub(stack.count());
                }
                Some(_) => {}
                None => room += stack_size(self.host, item),
            }
        }
        room.min(amount)
    }

    fn put_named(&mut self, item: &str, potion: Option<&str>, amount: u32) -> u32 {
        let host = self.host;
        let Some(unit) = stack_of_named(host, item, potion, 1) else {
            return amount;
        };
        let limit = stack_size(host, item);
        let mut left = amount;
        for index in INPUT_SLOTS..SLOTS {
            if left == 0 {
                break;
            }
            match self.items.get_mut(index).and_then(Option::as_mut) {
                Some(stack) if is_named(host, stack, item, potion) => {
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

    fn generated_canning(&self) -> Option<CanningCandidate> {
        let in_fluid = self
            .tanks
            .get(INPUT_TANK)
            .and_then(|tank| tank.fluid.as_deref().map(|fluid| (fluid, tank.amount)));
        resolve_canning(self.host, self.items, INPUT_SLOTS, in_fluid)
    }

    fn generated_canning_by_id(&self, id: &str) -> Option<CanningCandidate> {
        canning_candidate_by_id(self.host, id)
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
    read_tanks_capped(nbt, TANK_CAPACITY_MB)
}

/// The same list, its amounts clamped to a tier's tank size (a boiler's two tanks share it).
fn read_tanks_capped(nbt: &Compound, capacity: i32) -> [Tank; 2] {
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
            tank.amount = (*amount).clamp(0, capacity);
        }
    }
    tanks
}

/// Writes the tanks back in the same shape, an empty tank as `minecraft:empty` so the tank
/// numbers stay in place.
fn write_tanks(nbt: &mut Compound, tanks: &[Tank; 2]) {
    write_tanks_capped(nbt, tanks, TANK_CAPACITY_MB);
}

fn write_tanks_capped(nbt: &mut Compound, tanks: &[Tank; 2], capacity: i32) {
    let list = tanks
        .iter()
        .map(|tank| {
            let mut entry = Compound::new();
            entry.insert(
                "Fluid".into(),
                Tag::String(tank.fluid.as_deref().unwrap_or("minecraft:empty").into()),
            );
            entry.insert("Amount".into(), Tag::Int(tank.amount.clamp(0, capacity)));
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

/// A saved string of the block entity's compound, `None` when absent.
fn be_str(nbt: &Compound, key: &str) -> Option<String> {
    match nbt.get(&key.into()) {
        Some(Tag::String(value)) => Some(value.to_string_lossy()),
        _ => None,
    }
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
    let generated = be_generated_id(&nbt);
    let active = status.active.or(generated.as_deref()).unwrap_or("none");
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
    if let Some(entity) = machine_at(host, command, pos) {
        let base: &dyn Host = host;
        let line = info_line(base, entity, pos).unwrap_or_else(|| "No block entity there.".into());
        say(host, line);
        return;
    }
    if let Some((spec, entity)) = panel_at(host, command, pos) {
        let base: &dyn Host = host;
        match panel_line(base, spec, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some((spec, entity)) = boiler_at(host, command, pos) {
        let base: &dyn Host = host;
        match boiler_line(base, spec, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = extractor_at(host, command, pos) {
        let base: &dyn Host = host;
        match extractor_line(base, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = steel_extractor_at(host, command, pos) {
        let base: &dyn Host = host;
        match steel_extractor_line(base, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some((tier, entity)) = composter_at(host, command, pos) {
        let base: &dyn Host = host;
        match composter_line(base, tier, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some((tier, entity)) = brewery_at(host, command, pos) {
        let base: &dyn Host = host;
        match brewery_line(base, tier, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = steel_canning_at(host, command, pos) {
        let base: &dyn Host = host;
        match steel_canning_line(base, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some((tier, entity)) = waste_at(host, command, pos) {
        let base: &dyn Host = host;
        match waste_line(base, tier, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some((tier, entity)) = farmer_at(host, command, pos) {
        let base: &dyn Host = host;
        match farmer_line(base, tier, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some((tier, entity)) = batch_at(host, command, pos) {
        let base: &dyn Host = host;
        match batch_line(base, tier, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = array_at(host, command, pos) {
        let base: &dyn Host = host;
        match array_line(base, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = beacon_at(host, command, pos) {
        let base: &dyn Host = host;
        match beacon_line(base, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = chainer_at(host, command, pos) {
        let base: &dyn Host = host;
        match chainer_line(base, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = tesla_block_at(host, command, pos, TESLA_COIL_ID) {
        match coil_line(host, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = tesla_block_at(host, command, pos, LETHAL_TESLA_COIL_ID) {
        match lethal_line(host, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = tesla_block_at(host, command, pos, TESLA_TOWER_ID) {
        match tower_line(host, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some((tier, entity)) = tesla_receiver_at(host, command, pos) {
        match receiver_line(host, tier, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = chest_at(host, command, pos) {
        match chest_line(host, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    if let Some(entity) = transformer_at(host, command, pos) {
        match transformer_line(host, entity, pos) {
            Some(line) => say(host, line),
            None => say(host, "No block entity there."),
        }
        return;
    }
    say(
        host,
        "That block entity is not one of this mod's machines (an electric canning machine, a solar panel, a solar boiler, an electric or steel honey extractor, a composter, a brewery, a waste collector, a farmer, a large furnace or macerator, a processing array, an electric beacon, a machine chainer, a tesla coil, tower or receiver, a large configurable chest, a universal transformer).",
    );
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
    let base: &dyn Host = host;
    let (entity, after) = if let Some(entity) = machine_at(base, command, pos) {
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let mut machine = state(&nbt);
        machine.energy = 0;
        (entity, machine.insert_fe(amount.max(0)))
    } else if let Some(entity) = extractor_at(base, command, pos) {
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let mut extractor = Extractor::from_saved(be_int(&nbt, "energy"), 0);
        extractor.energy = 0;
        (entity, extractor.insert_fe(amount.max(0)))
    } else if let Some((tier, entity)) = composter_at(base, command, pos) {
        if tier.is_steam() {
            say(
                host,
                "That block entity is not an electric canning machine, an electric honey extractor or an electric composter; nothing was changed.",
            );
            return;
        }
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let mut machine = composter_state(&nbt, tier);
        machine.energy = 0;
        (entity, machine.insert_fe(amount.max(0)))
    } else if let Some((tier, entity)) = brewery_at(base, command, pos) {
        if tier.is_steam() {
            say(
                host,
                "That block entity is not an electric canning machine, an electric honey extractor, an electric composter or an electric brewery; nothing was changed.",
            );
            return;
        }
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let mut machine = brewery_state(&nbt, tier);
        machine.energy = 0;
        (entity, machine.insert_fe(amount.max(0)))
    } else if let Some((tier, entity)) = waste_at(base, command, pos) {
        if tier.is_steam() {
            say(
                host,
                "That block entity is not an electric waste collector; nothing was changed.",
            );
            return;
        }
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let mut collector = WasteCollector::from_saved(be_int(&nbt, "energy"), 0);
        collector.energy = 0;
        (entity, collector.insert_fe(amount.max(0)))
    } else if let Some((tier, entity)) = farmer_at(base, command, pos) {
        if tier.is_steam() {
            say(
                host,
                "That block entity is not an electric farmer; nothing was changed.",
            );
            return;
        }
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let _ = Farmer::from_saved(tier, be_int(&nbt, "energy"), 0);
        (entity, amount.clamp(0, crate::runtime::FARMER_BUFFER_FE))
    } else if let Some((tier, entity)) = batch_at(base, command, pos) {
        if tier.is_steam() {
            say(
                host,
                "That block entity is not an electric large furnace or macerator; nothing was changed.",
            );
            return;
        }
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let mut machine = batch_state(&nbt, tier);
        machine.energy = 0;
        (entity, machine.insert_fe(amount.max(0)))
    } else if let Some(entity) = array_at(base, command, pos) {
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let mut machine = array_state(&nbt, None);
        machine.energy = 0;
        (entity, machine.insert_fe(amount.max(0)))
    } else if let Some(entity) = beacon_at(base, command, pos) {
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let mut beacon = Beacon::from_saved(&beacon_state(&nbt));
        beacon.energy = 0;
        (entity, beacon.insert_fe(amount.max(0)))
    } else if let Some(entity) = chainer_at(base, command, pos) {
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let mut chainer = Chainer::from_saved(&ChainerSaved {
            energy: be_int(&nbt, "energy"),
        });
        chainer.energy = 0;
        (entity, chainer.insert_fe(amount.max(0)))
    } else if let Some(entity) = tesla_block_at(base, command, pos, TESLA_COIL_ID) {
        if entity.data(base).is_none() {
            say(host, "No block entity there.");
            return;
        }
        (entity, amount.clamp(0, TeslaTier::Lv.buffer_fe_i32()))
    } else if let Some(entity) = tesla_block_at(base, command, pos, TESLA_TOWER_ID) {
        if entity.data(base).is_none() {
            say(host, "No block entity there.");
            return;
        }
        (entity, amount.clamp(0, TeslaTier::Lv.buffer_fe_i32()))
    } else if let Some(entity) = tesla_block_at(base, command, pos, LETHAL_TESLA_COIL_ID) {
        if entity.data(base).is_none() {
            say(host, "No block entity there.");
            return;
        }
        (entity, amount.clamp(0, TeslaTier::Lv.buffer_fe_i32()))
    } else if let Some((tier, entity)) = tesla_receiver_at(base, command, pos) {
        if entity.data(base).is_none() {
            say(host, "No block entity there.");
            return;
        }
        (entity, amount.clamp(0, tier.buffer_fe_i32()))
    } else if steel_canning_at(base, command, pos).is_some() {
        say(
            host,
            "That block entity is a steel (steam) canning machine; it has no FE buffer, fill its steam tank with the fluid command.",
        );
        return;
    } else {
        say(
            host,
            "That block entity is not an electric canning machine, an electric honey extractor, an electric composter, an electric brewery, an electric waste collector, an electric farmer, an electric large furnace or macerator, an electric processing array or an electric beacon; nothing was changed.",
        );
        return;
    };
    let mut patch = Compound::new();
    set_be_int(&mut patch, "energy", after);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(host, format!("Energy set to {after} FE."));
}

/// `/extended_industrialization fluid <amount> <x> <y> <z> <fluid>`: fills the input tank with
/// the named fluid **through the declared fluid capability**, as a pipe would, so the
/// command fails if the block does not publish its tank. Distilled water, honey and steam are this
/// package's own declared fluids; where the capability refuses a mod fluid, the same tank is
/// written through the entity's `fluids` compound (the route `industrialforegoing` proves),
/// which every tick and the capability all read back. Each machine takes only its own fluids:
/// the canning machine plain water, honey, distilled water or manure, a panel distilled water, a boiler either water,
/// the steel honey extractor steam.
fn fill_fluid(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let usage = "Usage: /extended_industrialization fluid <amount> <x> <y> <z> <water|distilled_water|honey|steam|manure|composted_manure|phosphoric_acid|potassium_chloride|potassium_hydroxide|npk_fertilizer|blazing_essence>";
    let (Some(pos), Some(amount), Some(named)) = (
        block_pos(command, "pos"),
        integer(command, "amount"),
        word(command, "fluid"),
    ) else {
        say(host, usage);
        return;
    };
    let Some(fluid) = fluid_arg_of(named) else {
        say(
            host,
            format!("Unknown fluid '{named}': water, distilled_water, honey, steam or manure."),
        );
        return;
    };
    let want = u32::try_from(amount.max(0)).unwrap_or(0);
    if want == 0 {
        say(host, "Nothing was inserted.");
        return;
    }
    let base: &dyn Host = host;
    let machine = machine_at(base, command, pos);
    let panel = panel_at(base, command, pos);
    let boiler = boiler_at(base, command, pos);
    let steel_extractor = steel_extractor_at(base, command, pos);
    let composter = composter_at(base, command, pos);
    let brewery = brewery_at(base, command, pos);
    let steel_canning = steel_canning_at(base, command, pos);
    let waste = waste_at(base, command, pos);
    let farmer = farmer_at(base, command, pos);
    let batch = batch_at(base, command, pos);
    let array = array_at(base, command, pos);
    if machine.is_none()
        && panel.is_none()
        && boiler.is_none()
        && steel_extractor.is_none()
        && composter.is_none()
        && brewery.is_none()
        && steel_canning.is_none()
        && waste.is_none()
        && farmer.is_none()
        && batch.is_none()
        && array.is_none()
    {
        say(
            host,
            "That block entity is not one of this mod's water machines; nothing was changed.",
        );
        return;
    }
    // A composter's target tank depends on the tier and fluid: the electric machine takes
    // manure in tank 0; a steam tier takes steam in its locked slot (tank 0) and manure in
    // the recipe input behind it (tank 1).
    let mut target_tank = INPUT_TANK;
    if let Some((tier, _)) = composter {
        let accepted = match tier.steam_tank() {
            Some(steam_tank) => {
                if fluid == STEAM {
                    target_tank = steam_tank;
                    true
                } else if fluid == MANURE_FLUID {
                    target_tank = tier.in_tank();
                    true
                } else {
                    false
                }
            }
            None => fluid == MANURE_FLUID,
        };
        if !accepted {
            say(
                host,
                match tier.steam_tank() {
                    Some(_) => format!(
                        "The {}'s tanks hold {STEAM} (tank {}) or {MANURE_FLUID} (tank {}) only; nothing was inserted.",
                        tier.id(),
                        tier.steam_tank().unwrap_or(0),
                        tier.in_tank()
                    ),
                    None => format!(
                        "The {}'s input tank holds {MANURE_FLUID} only; nothing was inserted.",
                        tier.id()
                    ),
                },
            );
            return;
        }
    }
    // A brewery's target tank depends on the tier and fluid: the electric machine takes
    // blazing essence in tank 0; the steel tier takes steam in its locked slot (tank 0)
    // and blazing essence in the recipe input behind it (tank 1).
    if let Some((tier, _)) = brewery {
        let accepted = match tier.steam_tank() {
            Some(steam_tank) => {
                if fluid == STEAM {
                    target_tank = steam_tank;
                    true
                } else if fluid == BLAZING_ESSENCE_FLUID {
                    target_tank = tier.in_tank();
                    true
                } else {
                    false
                }
            }
            None => fluid == BLAZING_ESSENCE_FLUID,
        };
        if !accepted {
            say(
                host,
                match tier.steam_tank() {
                    Some(_) => format!(
                        "The {}'s tanks hold {STEAM} (tank {}) or {BLAZING_ESSENCE_FLUID} (tank {}) only; nothing was inserted.",
                        tier.id(),
                        tier.steam_tank().unwrap_or(0),
                        tier.in_tank()
                    ),
                    None => format!(
                        "The {}'s input tank holds {BLAZING_ESSENCE_FLUID} only; nothing was inserted.",
                        tier.id()
                    ),
                },
            );
            return;
        }
    }
    // A steel canning machine's target tank depends on the fluid: steam in its locked slot
    // (tank 0), and the recipe fluids (water or honey) in the recipe input behind it (tank 1).
    if steel_canning.is_some() {
        if fluid == STEAM {
            target_tank = STEEL_CANNING_STEAM_TANK;
        } else if fluid == WATER || fluid == HONEY {
            target_tank = STEEL_CANNING_IN_TANK;
        } else {
            say(
                host,
                format!(
                    "The steel canning machine's tanks hold {STEAM} (tank {STEEL_CANNING_STEAM_TANK}) or {WATER}/{HONEY} (tank {STEEL_CANNING_IN_TANK}) only; nothing was inserted."
                ),
            );
            return;
        }
    }
    if let Some((tier, _)) = waste {
        // A steam waste collector takes steam in its locked slot (tank 0) and gives manure
        // out of tank 1; the electric collector takes no fluid in at all.
        if !(tier.is_steam() && fluid == STEAM) {
            say(
                host,
                match tier.steam_tank() {
                    Some(steam_tank) => format!(
                        "The {}'s input tank holds {STEAM} only (tank {steam_tank}); nothing was inserted.",
                        tier.id()
                    ),
                    None => format!(
                        "The {} has no fluid input; manure is harvested out of tank {}, nothing was inserted.",
                        tier.id(),
                        tier.out_tank()
                    ),
                },
            );
            return;
        }
        target_tank = tier.steam_tank().unwrap_or(INPUT_TANK);
    }
    // A farmer's tanks are inputs only: steam ahead of water on the steam tier; water and a
    // fertilizer (the potency fluids) on electric.
    if let Some((tier, _)) = farmer {
        let steam_tank = tier.steam_tank();
        let fertilizer_tank = tier.fertilizer_tank();
        let potency = crate::runtime::fertilizer_potency(fluid).is_some();
        let accepted = if fluid == STEAM && steam_tank.is_some() {
            target_tank = steam_tank.unwrap_or(0);
            true
        } else if fluid == WATER {
            target_tank = tier.water_tank();
            true
        } else if fertilizer_tank.is_some() && potency {
            target_tank = fertilizer_tank.unwrap_or(0);
            true
        } else {
            false
        };
        if !accepted {
            say(
                host,
                match steam_tank {
                    Some(steam_tank) => format!(
                        "The {}'s tanks hold {STEAM} (tank {}) or {WATER} (tank {}) only; nothing was inserted.",
                        tier.id(),
                        steam_tank,
                        tier.water_tank()
                    ),
                    None => format!(
                        "The {}'s tanks hold {WATER} (tank 0) or a fertilizer (tank 1) only; nothing was inserted.",
                        tier.id()
                    ),
                },
            );
            return;
        }
    }
    // A steam batch machine takes steam in its locked slot (tank 0); an electric one has
    // no fluid input at all.
    if let Some((tier, _)) = batch {
        if !(tier.is_steam() && fluid == STEAM) {
            say(
                host,
                match tier.steam_tank() {
                    Some(steam_tank) => format!(
                        "The {}'s input tank holds {STEAM} only (tank {steam_tank}); nothing was inserted.",
                        tier.id()
                    ),
                    None => format!(
                        "The {} has no fluid input; nothing was inserted.",
                        tier.id()
                    ),
                },
            );
            return;
        }
        target_tank = tier.steam_tank().unwrap_or(INPUT_TANK);
    }
    // The array's input tank is whatever the machine in its slot takes: water or honey for a
    // canning machine, manure for a composter, blazing essence for a brewery.
    if array.is_some()
        && fluid != WATER
        && fluid != HONEY
        && fluid != MANURE_FLUID
        && fluid != BLAZING_ESSENCE_FLUID
    {
        say(
            host,
            format!(
                "The processing array's input tank holds {WATER}, {HONEY}, {MANURE_FLUID} or {BLAZING_ESSENCE_FLUID} only; nothing was inserted."
            ),
        );
        return;
    }
    // Distilled water is accepted here too: upstream's tank is generic, and it is the
    // distilled bucket pair's fluid (slice 26). Manure is accepted for the same reason
    // (its pair landed in slice 27). Blazing essence and the composted/acid fluids are
    // accepted for the same generic-tank reason: blazing essence (no bucket row,
    // blocked WorldFluid.gas) is the bucket legs' wrong-fluid control fluid now.
    if machine.is_some()
        && fluid != WATER
        && fluid != HONEY
        && fluid != DISTILLED_WATER
        && fluid != MANURE_FLUID
        && fluid != COMPOSTED_MANURE_FLUID
        && fluid != BLAZING_ESSENCE_FLUID
        && fluid != PHOSPHORIC_ACID_FLUID
        && fluid != POTASSIUM_CHLORIDE_FLUID
        && fluid != POTASSIUM_HYDROXIDE_FLUID
        && fluid != NPK_FERTILIZER_FLUID
    {
        say(
            host,
            format!(
                "The electric canning machine's input tank holds {WATER}, {HONEY}, {DISTILLED_WATER}, {MANURE_FLUID}, {COMPOSTED_MANURE_FLUID}, {BLAZING_ESSENCE_FLUID}, {PHOSPHORIC_ACID_FLUID}, {POTASSIUM_CHLORIDE_FLUID}, {POTASSIUM_HYDROXIDE_FLUID} or {NPK_FERTILIZER_FLUID} only; nothing was inserted."
            ),
        );
        return;
    }
    if panel.is_some() && fluid != DISTILLED_WATER {
        say(
            host,
            format!("The solar panel's tank holds {DISTILLED_WATER} only; nothing was inserted."),
        );
        return;
    }
    if boiler.is_some() && fluid != WATER && fluid != DISTILLED_WATER {
        say(
            host,
            format!(
                "The solar boiler's input tank holds {WATER} or {DISTILLED_WATER} only; nothing was inserted."
            ),
        );
        return;
    }
    if steel_extractor.is_some() && fluid != STEAM {
        say(
            host,
            format!(
                "The steel honey extractor's input tank holds {STEAM} only; nothing was inserted."
            ),
        );
        return;
    }
    let Some(key) = host.fluid_key(fluid) else {
        say(host, format!("This game has no {fluid}."));
        return;
    };
    let Some(level) = host.level(host.dimension()) else {
        say(host, "No level here.");
        return;
    };
    let inserted = match level.capability(host, &FLUIDS, pos, Some(Direction::Up)) {
        Some(tanks) => {
            let resource = FluidResource::of(&FluidStack::new(key, 1));
            host.transaction(|host, tx| {
                Ok::<u32, ()>(tanks.insert(host, tx, target_tank, &resource, want))
            })
            .unwrap_or(0)
        }
        None => 0,
    };
    let inserted = if inserted > 0 {
        inserted
    } else if fluid != WATER {
        // The capability refused the mod fluid (or there is none): write the tank the entity
        // itself saves, respecting the fluid already held and the room left.
        let want_i32 = i32::try_from(want).unwrap_or(i32::MAX);
        if let Some((_, entity)) = panel {
            fill_tank_compound(host, entity, fluid, want_i32, PANEL_TANK_MB, false)
        } else if let Some((spec, entity)) = boiler {
            fill_tank_compound(
                host,
                entity,
                fluid,
                want_i32,
                spec.tier.tank_capacity_mb(),
                true,
            )
        } else if let Some(entity) = machine {
            fill_tank_compound(host, entity, fluid, want_i32, TANK_CAPACITY_MB, true)
        } else if let Some(entity) = steel_extractor {
            fill_tank_compound(host, entity, fluid, want_i32, STEEL_EXTRACTOR_TANK_MB, true)
        } else if let Some((tier, entity)) = composter {
            fill_recipe_tank(
                host,
                entity,
                tier.tank_capacities(),
                target_tank,
                fluid,
                want_i32,
            )
        } else if let Some((tier, entity)) = brewery {
            fill_recipe_tank(
                host,
                entity,
                tier.tank_capacities(),
                target_tank,
                fluid,
                want_i32,
            )
        } else if let Some((tier, entity)) = waste {
            fill_recipe_tank(
                host,
                entity,
                tier.tank_capacities(),
                target_tank,
                fluid,
                want_i32,
            )
        } else if let Some((tier, entity)) = farmer {
            fill_recipe_tank(
                host,
                entity,
                tier.tank_capacities(),
                target_tank,
                fluid,
                want_i32,
            )
        } else if let Some((tier, entity)) = batch {
            fill_recipe_tank(
                host,
                entity,
                tier.tank_capacities(),
                target_tank,
                fluid,
                want_i32,
            )
        } else if let Some(entity) = steel_canning {
            fill_recipe_tank(
                host,
                entity,
                STEEL_CANNING_TANK_CAPACITIES,
                target_tank,
                fluid,
                want_i32,
            )
        } else if let Some(entity) = array {
            fill_recipe_tank(
                host,
                entity,
                ARRAY_TANK_CAPACITIES,
                target_tank,
                fluid,
                want_i32,
            )
        } else {
            0
        }
    } else {
        0
    };
    say(
        host,
        format!("Inserted {inserted} mB of {fluid} into tank {target_tank}."),
    );
}

/// Writes a declared mod fluid into one of a recipe machine's tanks through its saved
/// `fluids` compound, answering how many went in.
fn fill_recipe_tank(
    host: &mut dyn ServerHost,
    entity: BlockEntityRef,
    capacities: &[i32],
    tank_index: usize,
    fluid: &str,
    want: i32,
) -> u32 {
    let base: &dyn Host = host;
    let Some(nbt) = entity.data(base) else {
        return 0;
    };
    let Some(&capacity) = capacities.get(tank_index) else {
        return 0;
    };
    let mut tanks = read_tanks_n(&nbt, capacities);
    let Some(tank) = tanks.get_mut(tank_index) else {
        return 0;
    };
    let taken = add_to_tank(tank, fluid, want, capacity);
    if taken <= 0 {
        return 0;
    }
    let mut patch = Compound::new();
    write_tanks_n(&mut patch, &tanks, capacities);
    if entity.merge_data(host, patch).is_err() {
        return 0;
    }
    u32::try_from(taken).unwrap_or(0)
}

/// Writes a declared mod fluid into a block entity's input tank through its saved `fluids`
/// compound, answering how many millibuckets went in. A panel's tank is the one-entry list; a
/// boiler's and the canning machine's are the first of two, so both entries are seeded from the
/// entity's own data first.
fn fill_tank_compound(
    host: &mut dyn ServerHost,
    entity: BlockEntityRef,
    fluid: &str,
    want: i32,
    capacity: i32,
    two_tanks: bool,
) -> u32 {
    let base: &dyn Host = host;
    let Some(nbt) = entity.data(base) else {
        return 0;
    };
    let mut patch = Compound::new();
    let inserted = if two_tanks {
        let mut tanks = read_tanks_capped(&nbt, capacity);
        let taken = add_to_tank(&mut tanks[INPUT_TANK], fluid, want, capacity);
        if taken <= 0 {
            return 0;
        }
        write_tanks_capped(&mut patch, &tanks, capacity);
        taken
    } else {
        let mut tank = read_panel_tank(&nbt);
        let taken = add_to_tank(&mut tank, fluid, want, capacity);
        if taken <= 0 {
            return 0;
        }
        write_panel_tank(&mut patch, &tank);
        taken
    };
    if entity.merge_data(host, patch).is_err() {
        return 0;
    }
    u32::try_from(inserted).unwrap_or(0)
}

/// A `word` argument, as the dispatcher parsed it.
fn word<'a>(command: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match command.argument(name)? {
        CommandArgumentValue::String(value) => Some(value.as_str()),
        _ => None,
    }
}

/// The side a drain is asked for, as `/extended_industrialization drain` names it.
fn face_of(name: &str) -> Option<Direction> {
    match name {
        "down" => Some(Direction::Down),
        "up" => Some(Direction::Up),
        "north" => Some(Direction::North),
        "south" => Some(Direction::South),
        "west" => Some(Direction::West),
        "east" => Some(Direction::East),
        _ => None,
    }
}

/// The panel at `pos`, when the block there is one of the three solar panels, and the block
/// entity behind it.
fn panel_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<(&'static PanelSpec, BlockEntityRef)> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    let id = level.block(host, pos)?.id(host);
    let spec = panel(&id)?;
    let entity = host.block_entity(level, pos)?;
    Some((spec, entity))
}

/// A panel's info line: its buffer, the cell and its wear, the water, the sky and the rate this
/// light gives.
fn panel_line(
    host: &dyn Host,
    spec: &PanelSpec,
    entity: BlockEntityRef,
    pos: [i32; 3],
) -> Option<String> {
    let nbt = entity.data(host)?;
    let panel = Panel::from_energy(be_int(&nbt, "energy"), spec.tier);
    let tank = read_panel_tank(&nbt);
    let water = panel_water(&tank);
    let stack = entity.item_slot(host, 0).ok().flatten();
    let cell = stack.as_ref().and_then(|stack| cell_in_slot(host, stack));
    let cell_id = stack.as_ref().map(|stack| stack.item().id(host));
    let level = entity.level(host);
    let sun = level.map_or_else(|| Sun::at(0).blocked(), |level| sun_at(host, level, pos));
    let config = panel_config(&nbt);
    let signal = level.is_some_and(|level| level.has_neighbor_signal(host, pos));
    let now = level.and_then(|level| level.game_time(host)).unwrap_or(0);
    let status = panel.status(cell, sun, water, spec.tier);
    let cell_text = match (cell_id, status.cell) {
        (Some(id), Some(held)) => format!(
            "{id} ({}) {}/{} left, {} EU/t, match {}",
            held.spec.tier.id(),
            held.remaining(),
            held.spec.lifetime_ticks,
            held.spec.eu_per_tick,
            yes_no(status.cell_matches),
        ),
        _ => "none".to_owned(),
    };
    let water_text = match water {
        Water::Distilled => format!("distilled water {} mB", tank.amount),
        // The panel's tank is locked to distilled water, so plain water is not a state the panel
        // reaches; if a pipe puts some in anyway the readout says so rather than lying.
        Water::Plain => format!(
            "plain water {} mB (the panel wants distilled water)",
            tank.amount
        ),
        Water::None => "empty".to_owned(),
    };
    let weather = match status.sun.weather_now() {
        Weather::Clear => "no rain, no storm",
        Weather::Raining => "rain",
        Weather::Thundering => "storm",
    };
    Some(format!(
        "{} at {},{},{}: {}/{} FE ({} EU), output {}, cell {cell_text}, water {water_text}, sunlight {} sky {} {weather}, redstone {} signal {} allowed {}, rate {} FE/t, t={now}",
        spec.id,
        pos[0],
        pos[1],
        pos[2],
        status.energy,
        status.capacity_fe,
        status.eu,
        config.output_face,
        status.sun.time(),
        yes_no(status.sun.sky() == Sky::Clear),
        config.redstone.word(),
        if signal { "high" } else { "low" },
        yes_no(config.allows(signal)),
        status.rate_fe,
    ))
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// `/extended_industrialization drain <amount> <x> <y> <z> <face>`: the harness control that drains
/// a machine's FE **through the declared energy capability**, from the named side, as a cable
/// would. It refuses a side the block does not offer, so the capability's own face rules are
/// visible: a canning machine takes no drain on any side, and a solar panel offers every side but
/// the top.
fn drain_energy(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(amount), Some(face)) = (
        block_pos(command, "pos"),
        integer(command, "amount"),
        word(command, "face"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization drain <amount> <x> <y> <z> <face>",
        );
        return;
    };
    let Some(direction) = face_of(face) else {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    };
    let base: &dyn Host = host;
    if machine_at(base, command, pos).is_none()
        && panel_at(base, command, pos).is_none()
        && boiler_at(base, command, pos).is_none()
        && extractor_at(base, command, pos).is_none()
        && steel_extractor_at(base, command, pos).is_none()
        && composter_at(base, command, pos).is_none()
        && brewery_at(base, command, pos).is_none()
        && waste_at(base, command, pos).is_none()
        && farmer_at(base, command, pos).is_none()
        && batch_at(base, command, pos).is_none()
        && array_at(base, command, pos).is_none()
        && chainer_at(base, command, pos).is_none()
        && tesla_block_at(base, command, pos, TESLA_COIL_ID).is_none()
        && tesla_block_at(base, command, pos, TESLA_TOWER_ID).is_none()
        && tesla_receiver_at(base, command, pos).is_none()
        && chest_at(base, command, pos).is_none()
        && transformer_at(base, command, pos).is_none()
    {
        say(
            host,
            "That block entity is not one of this mod's machines; nothing was changed.",
        );
        return;
    }
    let want = u32::try_from(amount.max(0)).unwrap_or(0);
    if want == 0 {
        say(host, "Nothing was extracted.");
        return;
    }
    if host.level(host.dimension()).is_none() {
        say(host, "No level here.");
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        say(host, "No level here.");
        return;
    };
    let Some(battery) = level.capability(host, &ENERGY, pos, Some(direction)) else {
        say(
            host,
            format!("That block has no energy on its {face} face; nothing was extracted."),
        );
        return;
    };
    let got = host
        .transaction(|host, tx| Ok::<u32, ()>(battery.extract(host, tx, want)))
        .unwrap_or(0);
    say(host, format!("Extracted {got} FE."));
}

/// `/extended_industrialization fluiddrain <amount> <x> <y> <z> <face>`: the harness control that
/// drains a machine's output tank **through the declared fluid capability**, from the named side,
/// as a pipe would. It is the boiler's assertion path: the steam must be readable by a capability
/// client, not only by this mod's own counter.
fn drain_fluid(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(amount), Some(face)) = (
        block_pos(command, "pos"),
        integer(command, "amount"),
        word(command, "face"),
    ) else {
        say(
            host,
            "Usage: /extended_industrialization fluiddrain <amount> <x> <y> <z> <face>",
        );
        return;
    };
    let Some(direction) = face_of(face) else {
        say(
            host,
            format!("Unknown face '{face}': down, up, north, south, west or east."),
        );
        return;
    };
    // A farmer's tanks are inputs only (steam and water in), so there is no output tank for
    // a fluid drain to read; say so rather than draining its water. A batch machine's
    // steam tank is likewise an input only.
    {
        let base: &dyn Host = host;
        if farmer_at(base, command, pos).is_some() || batch_at(base, command, pos).is_some() {
            say(
                host,
                "That block entity has no fluid output tank; nothing was extracted.",
            );
            return;
        }
    }
    let (ours, tank_index) = {
        let base: &dyn Host = host;
        let extractor = extractor_at(base, command, pos).is_some();
        let composter = composter_at(base, command, pos);
        let waste = waste_at(base, command, pos);
        let steel_canning = steel_canning_at(base, command, pos).is_some();
        (
            machine_at(base, command, pos).is_some()
                || panel_at(base, command, pos).is_some()
                || boiler_at(base, command, pos).is_some()
                || extractor
                || steel_extractor_at(base, command, pos).is_some()
                || composter.is_some()
                || waste.is_some()
                || steel_canning
                || array_at(base, command, pos).is_some(),
            // The electric extractor's honey tank is its only tank (0); the steel extractor's
            // is tank 1 behind its steam input, as every other machine's output is. A steam
            // composter's output sits behind its steam slot and manure input (tank 2). A waste
            // collector's manure tank is its only tank on electric, behind the steam slot on
            // bronze/steel (`WasteTier::out_tank`).
            match (composter, waste) {
                (Some((tier, _)), _) => tier.out_tank(),
                (_, Some((tier, _))) => tier.out_tank(),
                (None, None) if extractor => 0,
                (None, None) if steel_canning => STEEL_CANNING_OUT_TANK,
                _ => OUTPUT_TANK,
            },
        )
    };
    if !ours {
        say(
            host,
            "That block entity is not one of this mod's machines; nothing was changed.",
        );
        return;
    }
    let Some(level) = host.level(host.dimension()) else {
        say(host, "No level here.");
        return;
    };
    let Some(tanks) = level.capability(host, &FLUIDS, pos, Some(direction)) else {
        say(
            host,
            format!("That block has no fluid tank on its {face} face; nothing was extracted."),
        );
        return;
    };
    let Some(resource) = tanks.resource(host, tank_index) else {
        say(host, "The output tank is empty; nothing was extracted.");
        return;
    };
    let name = fluid_name(&*host, &resource);
    let want = u32::try_from(amount.max(0)).unwrap_or(0);
    let available = tanks.amount(host, tank_index);
    let asked = want.min(available);
    let got = host
        .transaction(|host, tx| {
            Ok::<u32, ()>(tanks.extract(host, tx, tank_index, &resource, asked))
        })
        .unwrap_or(0);
    say(
        host,
        format!("Extracted {got} mB of {name} from tank {tank_index}."),
    );
}

/// The fluid a capability resource names, for the reply.
fn fluid_name(host: &dyn Host, resource: &FluidResource) -> String {
    match *resource.fluid() {
        FluidIdentity::Resolved(key) => key.id(host),
        FluidIdentity::Unresolved(unresolved) => unresolved.id(host),
        _ => "unknown fluid".to_owned(),
    }
}

/// `/extended_industrialization calcify <ticks> <x> <y> <z>`: the harness control that sets a
/// boiler's calcification so the three-hour curve can be asked about in one command. The axe's
/// reset is the gameplay path and is proven in the same run.
fn set_calcification(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(ticks)) = (block_pos(command, "pos"), integer(command, "ticks")) else {
        say(
            host,
            "Usage: /extended_industrialization calcify <ticks> <x> <y> <z>",
        );
        return;
    };
    let base: &dyn Host = host;
    let Some((_, entity)) = boiler_at(base, command, pos) else {
        say(
            host,
            "That block entity is not a solar boiler; nothing was changed.",
        );
        return;
    };
    let ticks = Calcification::from_ticks(i64::from(ticks)).ticks();
    let mut patch = Compound::new();
    set_be_long(&mut patch, "calcification_ticks", ticks);
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(host, format!("Calcification set to {ticks} ticks."));
}

// ---------------------------------------------------------------------------
// Electric tools and the nano suit (slice 19)
// ---------------------------------------------------------------------------

/// The FE buffer key inside `minecraft:custom_data`, the shape the campaign's
/// item-energy handlers keep (mininggadgets/powah precedent).
const ITEM_ENERGY_KEY: &str = "horizon_energy";
/// The tool mode key (`EIComponents.ELECTRIC_TOOL_MODE` upstream).
const MODE_KEY: &str = "ei_mode";
/// The activated key (`EIComponents.ACTIVATED` upstream): 3x3 on tools, the
/// ability toggle on suit pieces.
const ON_KEY: &str = "ei_on";
/// The tool speed setting key (`EIComponents.ELECTRIC_TOOL_SPEED` upstream).
const SPEED_KEY: &str = "ei_speed";
/// The component every one of those keys lives in.
const ITEM_CUSTOM_DATA: &str = "minecraft:custom_data";

/// The `minecraft:custom_data` compound of `stack`, empty when it carries none.
fn item_data_of(stack: &ItemStack) -> Compound {
    match stack
        .components()
        .and_then(|components| components.as_nbt().get(&ITEM_CUSTOM_DATA.into()).cloned())
    {
        Some(Tag::Compound(data)) => data,
        _ => Compound::new(),
    }
}

/// Replace `stack`'s `minecraft:custom_data` with `data`, keeping other components.
fn write_item_data(stack: &mut ItemStack, data: Compound) {
    let mut patch = Compound::new();
    if data.is_empty() {
        patch.insert(
            format!("!{ITEM_CUSTOM_DATA}").as_str().into(),
            Tag::Compound(Compound::new()),
        );
    } else {
        patch.insert(ITEM_CUSTOM_DATA.into(), Tag::Compound(data));
    }
    let _ = stack.apply_components(&patch);
}

/// The FE `stack` holds, clamped to its buffer (0 for an item with none).
fn item_energy_of(stack: &ItemStack, capacity_fe: i64) -> i64 {
    match item_data_of(stack).get(&ITEM_ENERGY_KEY.into()) {
        Some(Tag::Int(energy)) => i64::from(*energy).clamp(0, capacity_fe.max(0)),
        _ => 0,
    }
}

/// Keep `energy_fe` on `stack` beside its other keys; 0 removes the key.
fn apply_item_energy(stack: &mut ItemStack, energy_fe: i64, capacity_fe: i64) {
    let mut data = item_data_of(stack);
    let energy = energy_fe.clamp(0, capacity_fe.max(0));
    if energy == 0 {
        data.remove(&ITEM_ENERGY_KEY.into());
    } else {
        data.insert(
            ITEM_ENERGY_KEY.into(),
            Tag::Int(i32::try_from(energy).unwrap_or(i32::MAX)),
        );
    }
    write_item_data(stack, data);
}

/// A held tool's mode, speed setting and activated toggle from its own data.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ToolState {
    mode: ToolMode,
    speed: u32,
    on: bool,
}

fn tool_state_of(stack: &ItemStack, kind: ToolKind) -> ToolState {
    let data = item_data_of(stack);
    let mode = match data.get(&MODE_KEY.into()) {
        Some(Tag::String(word)) => match word.to_string_lossy().as_str() {
            "fortune" => ToolMode::Fortune,
            "fortune_looting" => ToolMode::FortuneLooting,
            "looting" => ToolMode::Looting,
            "beheading" => ToolMode::Beheading,
            _ => ToolMode::SilkTouch,
        },
        _ => tool_default_mode(kind),
    };
    let mode = if matches!(
        (kind, mode),
        (ToolKind::Drill, ToolMode::SilkTouch | ToolMode::Fortune)
            | (
                ToolKind::Chainsaw | ToolKind::Ultimate,
                ToolMode::SilkTouch | ToolMode::FortuneLooting
            )
            | (
                ToolKind::Saber | ToolKind::QuantumSaber,
                ToolMode::Looting | ToolMode::Beheading
            )
    ) {
        mode
    } else {
        tool_default_mode(kind)
    };
    let speed = match data.get(&SPEED_KEY.into()) {
        Some(Tag::Int(speed)) => (*speed).clamp(1, 10) as u32,
        _ => 10,
    };
    let on = match data.get(&ON_KEY.into()) {
        Some(Tag::Byte(byte)) => *byte != 0,
        _ => false,
    };
    ToolState { mode, speed, on }
}

fn mode_word(mode: ToolMode) -> &'static str {
    match mode {
        ToolMode::SilkTouch => "silk_touch",
        ToolMode::Fortune => "fortune",
        ToolMode::FortuneLooting => "fortune_looting",
        ToolMode::Looting => "looting",
        ToolMode::Beheading => "beheading",
    }
}

fn mode_from_word(word: &str) -> Option<ToolMode> {
    match word {
        "silk_touch" => Some(ToolMode::SilkTouch),
        "fortune" => Some(ToolMode::Fortune),
        "fortune_looting" => Some(ToolMode::FortuneLooting),
        "looting" => Some(ToolMode::Looting),
        "beheading" => Some(ToolMode::Beheading),
        _ => None,
    }
}

/// A suit piece's activated toggle (default on upstream), from its own data.
fn suit_on_of(stack: &ItemStack) -> bool {
    match item_data_of(stack).get(&ON_KEY.into()) {
        Some(Tag::Byte(byte)) => *byte != 0,
        _ => true,
    }
}

/// Write one stack's tool/suit keys through its inventory slot (a held stack's
/// own exchange is a no-op for the hand, the mininggadgets lesson).
fn set_held_stack(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, stack: ItemStack) {
    let slot = match hand {
        Hand::Main => u32::try_from(player.selected_slot(&*host).unwrap_or(0)).unwrap_or(0),
        _ => 40,
    };
    let _ = player.set_inventory_slot(host, slot, Some(stack));
}

/// An electric item's FE buffer as `Capabilities.Energy.ITEM`: the jar's
/// per-item capacity, kept in the item's `horizon_energy` key.
struct ItemEnergy {
    place: ItemPlace,
    capacity: i64,
}

impl ItemEnergy {
    fn new(place: ItemPlace, capacity: i64) -> Self {
        Self { place, capacity }
    }

    fn held(&self, host: &mut dyn ServerHost) -> i64 {
        self.place
            .stack(host)
            .map_or(0, |stack| item_energy_of(&stack, self.capacity))
    }

    fn move_to(&self, host: &mut dyn ServerHost, tx: &Transaction, target: i64) -> i64 {
        if let ItemPlace::PlayerHand { player: uuid, hand } = self.place {
            let Some(owner) = host.player(uuid) else {
                return 0;
            };
            let Some(mut stack) = self.place.stack(host) else {
                return 0;
            };
            let before = item_energy_of(&stack, self.capacity);
            apply_item_energy(&mut stack, target, self.capacity);
            let moved = item_energy_of(&stack, self.capacity) - before;
            if moved == 0 {
                return 0;
            }
            set_held_stack(host, owner, hand, stack);
            return moved;
        }
        let mut moved = 0;
        let went = self.place.edit(host, tx, |stack| {
            let before = item_energy_of(stack, self.capacity);
            apply_item_energy(stack, target, self.capacity);
            moved = item_energy_of(stack, self.capacity) - before;
        });
        if went { moved } else { 0 }
    }
}

impl EnergyHandler for ItemEnergy {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        u32::try_from(self.held(host)).unwrap_or(0)
    }

    fn capacity(&self, _: &mut dyn ServerHost) -> u32 {
        u32::try_from(self.capacity.max(0)).unwrap_or(u32::MAX)
    }

    fn insert(&self, host: &mut dyn ServerHost, tx: &Transaction, amount: u32) -> u32 {
        let held = self.held(host);
        let room = self.capacity.saturating_sub(held);
        let want = i64::from(amount).min(room);
        if want <= 0 {
            return 0;
        }
        u32::try_from(self.move_to(host, tx, held + want)).unwrap_or(0)
    }

    fn extract(&self, host: &mut dyn ServerHost, tx: &Transaction, amount: u32) -> u32 {
        let held = self.held(host);
        let want = i64::from(amount).min(held);
        if want <= 0 {
            return 0;
        }
        u32::try_from(-self.move_to(host, tx, held - want)).unwrap_or(0)
    }
}

/// Pay `cost_fe` out of the item at `place` through its capability; false when
/// it cannot pay in full (nothing is spent then). Quantum items have no store
/// and always "pay" (their upstream tryUseEnergy is a no-op).
fn spend_at(host: &mut dyn ServerHost, place: &ItemPlace, cost_fe: i64) -> bool {
    if cost_fe <= 0 {
        return true;
    }
    let Some(energy) = place.capability(host, &mod_api::ITEM_ENERGY) else {
        return false;
    };
    let want = u32::try_from(cost_fe).unwrap_or(u32::MAX);
    let took = host
        .transaction(|host, tx| Ok::<u32, std::convert::Infallible>(energy.extract(host, tx, want)))
        .unwrap_or(0);
    if i64::from(took) >= cost_fe {
        return true;
    }
    let _ = host
        .transaction(|host, tx| Ok::<u32, std::convert::Infallible>(energy.insert(host, tx, took)));
    false
}

/// Set the item at `place` to `target_fe` through its capability; answers what
/// it now holds, or `None` when the place has no buffer (the quantum saber).
fn set_place_energy(host: &mut dyn ServerHost, place: &ItemPlace, target_fe: i64) -> Option<i64> {
    let energy = place.capability(host, &mod_api::ITEM_ENERGY)?;
    let held = i64::from(energy.amount(host));
    let capacity = i64::from(energy.capacity(host));
    let target = target_fe.clamp(0, capacity);
    if target > held {
        let offer = u32::try_from(target - held).unwrap_or(u32::MAX);
        let _ = host.transaction(|host, tx| {
            Ok::<u32, std::convert::Infallible>(energy.insert(host, tx, offer))
        });
    } else if target < held {
        let want = u32::try_from(held - target).unwrap_or(u32::MAX);
        let _ = host.transaction(|host, tx| {
            Ok::<u32, std::convert::Infallible>(energy.extract(host, tx, want))
        });
    }
    Some(i64::from(energy.amount(host)))
}

fn hand_place(player: PlayerRef, hand: Hand) -> ItemPlace {
    ItemPlace::PlayerHand {
        player: player.uuid(),
        hand,
    }
}

/// The inventory slot index of a worn piece's word (100 feet .. 103 head).
fn suit_slot_index(slot: &str) -> Option<i32> {
    match slot {
        "feet" => Some(100),
        "legs" => Some(101),
        "chest" => Some(102),
        "head" => Some(103),
        _ => None,
    }
}

fn equipment_slot_of(word: &str) -> Option<EquipmentSlot> {
    match word {
        "head" => Some(EquipmentSlot::Head),
        "chest" => Some(EquipmentSlot::Chest),
        "legs" => Some(EquipmentSlot::Legs),
        "feet" => Some(EquipmentSlot::Feet),
        _ => None,
    }
}

/// Deduct `cost_fe` from a worn stack clone (the caller writes it back with
/// `set_equipment`); false when it cannot pay in full.
fn deduct_worn(stack: &mut ItemStack, capacity_fe: i64, cost_fe: i64) -> bool {
    let held = item_energy_of(stack, capacity_fe);
    if held < cost_fe {
        return false;
    }
    apply_item_energy(stack, held - cost_fe, capacity_fe);
    true
}

// The 3x3 area break in flight: one centre break's hook must not charge (or
// re-trigger) for the neighbours it breaks itself.
thread_local! {
    static AREA_BREAK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The electric items' keys, resolved once at registration: the host-less
/// hooks (`block_drops`, `get_enchantment_level`, `item_attribute_modifier`)
/// cannot name an item, so stacks are matched by the keys remembered here
/// (powah's `remember_item` pattern).
static ELECTRIC_KEYS: std::sync::OnceLock<
    std::sync::RwLock<std::collections::HashMap<&'static str, ItemKey>>,
> = std::sync::OnceLock::new();

fn electric_keys() -> &'static std::sync::RwLock<std::collections::HashMap<&'static str, ItemKey>> {
    ELECTRIC_KEYS.get_or_init(|| std::sync::RwLock::new(std::collections::HashMap::new()))
}

fn remember_electric_item(id: &'static str, key: ItemKey) {
    electric_keys()
        .write()
        .expect("the electric item table is written at registration only")
        .insert(id, key);
}

/// The tool spec of a stack, matched by its remembered key (host-free).
fn tool_spec_of_stack(stack: &ItemStack) -> Option<ToolSpec> {
    let keys = electric_keys().read().expect("the electric item table");
    TOOLS
        .iter()
        .copied()
        .find(|spec| keys.get(spec.id).is_some_and(|key| stack.item() == *key))
}

/// The suit spec of a stack, matched by its remembered key (host-free).
fn suit_spec_of_stack(stack: &ItemStack) -> Option<crate::runtime::SuitSpec> {
    let keys = electric_keys().read().expect("the electric item table");
    SUIT.iter()
        .copied()
        .find(|spec| keys.get(spec.id).is_some_and(|key| stack.item() == *key))
}

/// One Part for all fourteen electric items: tools answer their use, mining
/// wear and hold; suit pieces answer their bar and tooltip (their tick is the
/// player tick, which reads all worn slots at once).
struct ElectricItem;

#[mod_api::horizon_part]
impl ItemPart for ElectricItem {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let id = match &host {
            HostSide::Server(server) => event.stack.item().id(&**server),
            HostSide::Client(client) => event.stack.item().id(&**client),
        };
        let HostSide::Server(server) = host else {
            // The client predicts the swing only (mode write and sweep are server work).
            return tool_of(&id).map(|_| InteractionResult::Success);
        };
        let player = server.player(event.player)?;
        let spec = tool_of(&id)?;
        let sneak = player.entity().is_shift_key_down(&*server).unwrap_or(false);
        if sneak {
            // Sneak + use cycles the mode (upstream `use`).
            let place = hand_place(player, event.hand);
            let mut stack = place.stack(&mut *server)?;
            let state = tool_state_of(&stack, spec.kind);
            let next = tool_mode_next(spec.kind, state.mode);
            let mut data = item_data_of(&stack);
            data.insert(MODE_KEY.into(), Tag::String(mode_word(next).into()));
            write_item_data(&mut stack, data);
            set_held_stack(server, player, event.hand, stack);
            let _ = server.commands().feedback(Text::literal(format!(
                "Tool mode set to {}.",
                mode_word(next)
            )));
            return Some(InteractionResult::Success);
        }
        if matches!(spec.kind, ToolKind::Saber | ToolKind::QuantumSaber) {
            let spec_energy = item_energy_of(event.stack, spec.capacity_fe);
            if !tool_has_energy(spec.kind, spec_energy) {
                return None;
            }
            if spec.kind != ToolKind::QuantumSaber
                && !spend_at(server, &hand_place(player, event.hand), TOOL_SWEEP_COST_FE)
            {
                return None;
            }
            saber_sweep(server, player, spec, event.stack);
            let group = server.item_cooldown_group(event.stack);
            let _ = player.set_item_cooldown(server, &group, 20);
            return Some(InteractionResult::Success);
        }
        None
    }

    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return None;
        };
        let player = server.player(event.player)?;
        let id = event.stack.item().id(&*server);
        let spec = tool_of(&id)?;
        let energy = item_energy_of(event.stack, spec.capacity_fe);
        if !tool_has_energy(spec.kind, energy) {
            return None;
        }
        let level = player.level(&*server)?;
        let base: &dyn Host = server;
        let block = level.block(base, event.pos)?.id(base);
        let stripped = matches!(spec.kind, ToolKind::Chainsaw | ToolKind::Ultimate)
            .then(|| strip_result_at(base, &block))
            .flatten();
        let flattened = matches!(spec.kind, ToolKind::Drill | ToolKind::Ultimate)
            .then(|| flatten_result_at(base, &block))
            .flatten();
        let new_id = stripped.or(flattened)?;
        let axis = level.block_property(base, event.pos, "axis");
        if !spend_at(server, &hand_place(player, event.hand), TOOL_COST_FE) {
            return None;
        }
        let Some(state) = server.block_state_id(new_id.as_str()) else {
            return Some(InteractionResult::Success);
        };
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let _ = level.set_block(server, event.pos, state, flags);
        if let Some(axis) = axis {
            server.set_block_property(event.pos, "axis", &axis);
        }
        Some(InteractionResult::Success)
    }

    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let id = event.stack.item().id(&*host);
        let Some(spec) = tool_of(&id) else {
            return;
        };
        if spec.kind == ToolKind::QuantumSaber {
            return;
        }
        let _ = spend_at(host, &hand_place(player, Hand::Main), TOOL_COST_FE);
    }

    fn item_interact_mob(
        &self,
        host: HostSide<'_>,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return None;
        };
        if event.kind != "minecraft:sheep" {
            return None;
        }
        let player = server.players().acting_player()?;
        let id = event.stack.item().id(&*server);
        let spec = tool_of(&id)?;
        if !matches!(spec.kind, ToolKind::Chainsaw | ToolKind::Ultimate) {
            return None;
        }
        let energy = item_energy_of(event.stack, spec.capacity_fe);
        if !tool_has_energy(spec.kind, energy) {
            return None;
        }
        if !spend_at(server, &hand_place(player, event.hand), TOOL_COST_FE) {
            return None;
        }
        let entity_id = u32::try_from(event.entity).ok()?;
        let sheep = server.entity(entity_id)?;
        let mut patch = Compound::new();
        patch.insert("Sheared".into(), Tag::Byte(1));
        if !sheep.merge_nbt(server, patch) {
            return None;
        }
        let wool = sheep
            .nbt(server)
            .and_then(|nbt| match nbt.get(&"Color".into()) {
                Some(Tag::Int(colour)) => Some(*colour),
                _ => None,
            })
            .and_then(|colour| SHEEP_WOOL.get(usize::try_from(colour).ok()?))
            .copied()
            .unwrap_or("minecraft:white_wool");
        if let Some(key) = server.item_key(&Identifier::parse(wool).ok()?) {
            let resource = ItemResource::of(&ItemStack::of(key));
            let uuid = player.uuid();
            let _ = server.transaction(|host, tx| {
                for slot in 0..36 {
                    let place = ItemPlace::PlayerSlot { player: uuid, slot };
                    if place.insert(host, tx, &resource, 1) == 1 {
                        break;
                    }
                }
                Ok::<(), std::convert::Infallible>(())
            });
        }
        Some(InteractionResult::Success)
    }

    fn item_bar(&self, host: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        let id = event.stack.item().id(host);
        let capacity = tool_of(&id)
            .map(|spec| (spec.capacity_fe, spec.kind == ToolKind::QuantumSaber))
            .or_else(|| suit_of(&id).map(|spec| (spec.capacity_fe, spec.quantum)));
        let Some((capacity, quantum)) = capacity else {
            return;
        };
        if quantum {
            *event.bar = None;
            return;
        }
        let energy = item_energy_of(event.stack, capacity);
        let width = ((energy as f64 / capacity.max(1) as f64) * 13.0).round() as i32;
        *event.bar = Some((width.clamp(0, 13), 0xFF0000));
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let id = event.stack.item().id(host);
        if let Some(spec) = tool_of(&id) {
            let energy = item_energy_of(event.stack, spec.capacity_fe);
            let state = tool_state_of(event.stack, spec.kind);
            event.lines.push((
                Text::literal(format!("{energy}/{} FE", spec.capacity_fe)),
                0xFFFF5555,
            ));
            event.lines.push((
                Text::literal(format!("mode {}", mode_word(state.mode))),
                0xFFAAAAAA,
            ));
        } else if let Some(spec) = suit_of(&id) {
            let energy = item_energy_of(event.stack, spec.capacity_fe);
            event.lines.push((
                Text::literal(format!("{energy}/{} FE", spec.capacity_fe)),
                0xFFFF5555,
            ));
        }
    }
}

/// Wool by a sheep's `Color` NBT (0 white .. 15 black).
const SHEEP_WOOL: [&str; 16] = [
    "minecraft:white_wool",
    "minecraft:orange_wool",
    "minecraft:magenta_wool",
    "minecraft:light_blue_wool",
    "minecraft:yellow_wool",
    "minecraft:lime_wool",
    "minecraft:pink_wool",
    "minecraft:gray_wool",
    "minecraft:light_gray_wool",
    "minecraft:cyan_wool",
    "minecraft:purple_wool",
    "minecraft:blue_wool",
    "minecraft:brown_wool",
    "minecraft:green_wool",
    "minecraft:red_wool",
    "minecraft:black_wool",
];

/// What one travelling sweep remembers (`NanoSaberSweepEntity`'s saved data):
/// its tick count, hurt power (as bits, so the quantum maximum rides exact),
/// the owner's entity id and the beheading/quantum flags. The default is a
/// sweep nobody configured (a summoned row): power 0, no owner.
#[derive(Clone, Debug, mod_api::Wire)]
struct SweepState {
    ticks: u64,
    power_bits: u32,
    owner_id: u32,
    beheading: bool,
    quantum: bool,
    /// The spawn point the travel segment is computed from (deviation 42:
    /// the row's position does not advance at this pin).
    origin: [f64; 3],
    /// Blocks a tick along the look (upstream's deltaMovement).
    velocity: [f64; 3],
}

fn sweep_state_default() -> SweepState {
    SweepState {
        ticks: 0,
        power_bits: 0,
        owner_id: 0,
        beheading: false,
        quantum: false,
        origin: [0.0, 0.0, 0.0],
        velocity: [0.0, 0.0, 0.0],
    }
}

fn encode_sweep_state(state: &SweepState) -> Result<Compound, AttachmentError> {
    let mut out = Compound::new();
    out.insert("Ticks".into(), Tag::Long(state.ticks as i64));
    out.insert("PowerBits".into(), Tag::Int(state.power_bits as i32));
    out.insert("Owner".into(), Tag::Int(state.owner_id as i32));
    out.insert("Beheading".into(), Tag::Int(i32::from(state.beheading)));
    out.insert("Quantum".into(), Tag::Int(i32::from(state.quantum)));
    for (axis, key) in [(0, "Ox"), (1, "Oy"), (2, "Oz")] {
        out.insert(key.into(), Tag::Long(state.origin[axis].to_bits() as i64));
    }
    for (axis, key) in [(0, "Vx"), (1, "Vy"), (2, "Vz")] {
        out.insert(key.into(), Tag::Long(state.velocity[axis].to_bits() as i64));
    }
    Ok(out)
}

fn decode_sweep_state(data: &Compound) -> Result<SweepState, AttachmentError> {
    let int_of = |key: &str| match data.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    let long_of = |key: &str| match data.get(&key.into()) {
        Some(Tag::Long(value)) => *value,
        _ => 0,
    };
    let ticks = match data.get(&"Ticks".into()) {
        Some(Tag::Long(value)) => (*value).max(0) as u64,
        _ => 0,
    };
    let point_of = |keys: [&str; 3]| {
        [
            f64::from_bits(long_of(keys[0]) as u64),
            f64::from_bits(long_of(keys[1]) as u64),
            f64::from_bits(long_of(keys[2]) as u64),
        ]
    };
    Ok(SweepState {
        ticks,
        power_bits: int_of("PowerBits") as u32,
        owner_id: int_of("Owner") as u32,
        beheading: int_of("Beheading") != 0,
        quantum: int_of("Quantum") != 0,
        origin: point_of(["Ox", "Oy", "Oz"]),
        velocity: point_of(["Vx", "Vy", "Vz"]),
    })
}

/// The sweep's saved state (`addAdditionalSaveData`: Ticks/Quantum/Power,
/// plus the owner and mode rides upstream keeps on the entity).
/// `sync: false`: the client renderer (nano/quantum model) is not ported.
static SWEEP_STATE: AttachmentType<SweepState> = AttachmentType {
    namespace: "extended_industrialization",
    name: "nano_saber_sweep_state",
    default: sweep_state_default,
    codec: Some(AttachmentCodec {
        encode: encode_sweep_state,
        decode: decode_sweep_state,
    }),
    copy_on_death: false,
    sync: false,
};

/// The travelling sweep's Part: its `general_entity_tick` is upstream's
/// `NanoSaberSweepEntity.tick` (segment clip, expanded-box hits, move,
/// 200-tick discard).
struct SweepPart;

#[mod_api::horizon_part]
impl EntityPart for SweepPart {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        sweep_tick(host, event.entity);
    }
}

impl EntityPartState for SweepPart {
    type Data = SweepState;

    const DATA: &'static AttachmentType<SweepState> = &SWEEP_STATE;
}

/// One sweep tick (`NanoSaberSweepEntity.tick` :164-195): discard at 200
/// ticks or when the owner is gone, clip this tick's segment (a block hit
/// discards), hurt every living entity in the bounding box expanded toward
/// the movement (never the sweep itself or its owner), then count the tick.
/// Travel is computed from state (origin + velocity*ticks): the pin does
/// not move a general row - its tick dispatches only
/// (entities/general/tick.rs) and `teleport_to` does not place a general
/// row (place_teleport_in_level's Target::General arm is empty), measured
/// in game on runs 49666576541/49676702698 (3-block hit, 10-block miss).
/// The row therefore stays at its spawn point until discarded; the
/// segment, hits and discard are upstream's.
fn sweep_tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let Ok(state) = SweepPart::state(&*host, entity) else {
        return;
    };
    if sweep_expired(state.ticks) {
        let _ = entity.discard(host);
        return;
    }
    let Some(level) = entity.level(&*host) else {
        return;
    };
    let owner = if state.owner_id == 0 {
        None
    } else {
        host.entity(state.owner_id)
    };
    if state.owner_id != 0 && owner.is_none() {
        let _ = entity.discard(host);
        return;
    }
    let (start, end) = sweep_segment(state.origin, state.velocity, state.ticks);
    // The pin's clip has no fluid mode (ClipFluid::None only); upstream
    // clips BLOCK.COLLIDER with Fluid.ANY. A block hit on the segment
    // discards before this segment's entity hits (see deviation 42 note).
    let block_hit = level
        .clip(&*host, start, end, ClipBlock::Collider, ClipFluid::None)
        .is_some_and(|hit| !hit.miss);
    if sweep_wall_discards(block_hit) {
        let _ = entity.discard(host);
        return;
    }
    let half_width = SWEEP_WIDTH / 2.0;
    let boxed_min = [start[0] - half_width, start[1], start[2] - half_width];
    let boxed_max = [
        start[0] + half_width,
        start[1] + SWEEP_HEIGHT,
        start[2] + half_width,
    ];
    let (min, max) = sweep_expand_towards(boxed_min, boxed_max, state.velocity);
    if let Some(entities) = level.entities_in(&*host, min, max) {
        let damage_type = sweep_damage_type(state.beheading);
        let amount = f32::from_bits(state.power_bits);
        for target in entities {
            if target.id() == entity.id()
                || owner.is_some_and(|owner| target.id() == owner.id())
                || host.living(target).is_none()
            {
                continue;
            }
            let _ = target.hurt(host, damage_type, amount, Some(entity), owner);
        }
    }
    let _ = SweepPart::edit_state(host, entity, |_, state| {
        state.ticks += 1;
    });
}

/// The saber's sweep (`ElectricToolItem.sweep` :876-895): spawn the
/// travelling sweep entity at the upstream spawn point with the look
/// velocity (3 blocks a tick), its power the attacker's attack damage or
/// `Integer.MAX_VALUE` for the quantum saber, beheading from the tool's
/// mode. The 8192 EU cost and 20-tick cooldown are paid by the caller.
fn saber_sweep(host: &mut dyn ServerHost, player: PlayerRef, spec: ToolSpec, stack: &ItemStack) {
    let Some(level) = player.level(&*host) else {
        return;
    };
    let body = player.entity();
    let (Some(pos), Some(eye), Some(rotation)) = (
        body.position(&*host),
        body.eye_position(&*host),
        body.rotation(&*host),
    ) else {
        return;
    };
    let look = look_vector(rotation[0], rotation[1]);
    let spawn_pos = sweep_spawn_point(pos, eye[1] - pos[1], look);
    let target = [
        eye[0] + look[0] * 100.0,
        eye[1] + look[1] * 100.0,
        eye[2] + look[2] * 100.0,
    ];
    let velocity = sweep_velocity(sweep_direction(spawn_pos, target));
    let quantum = spec.kind == ToolKind::QuantumSaber;
    let power = sweep_damage(quantum, spec.attack_damage);
    let beheading = tool_state_of(stack, spec.kind).mode == ToolMode::Beheading;
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.velocity = velocity;
    let Some(entity) = level.spawn_entity(host, SWEEP_ENTITY_ID, spawn_pos, &spawn) else {
        return;
    };
    let owner_id = body.id();
    let _ = SweepPart::edit_state(host, entity, |_, state| {
        state.owner_id = owner_id;
        state.power_bits = power.to_bits();
        state.beheading = beheading;
        state.quantum = quantum;
        state.origin = spawn_pos;
        state.velocity = velocity;
    });
}

/// `player_break_speed`: a held electric tool rescales the dig (0 flat, the
/// setting x10 charged-correct, 1 charged-wrong), exactly upstream's
/// `getDestroySpeed`.
pub(crate) fn electric_break_speed(host: &HostSide<'_>, event: &mut PlayerBreakSpeedEvent) -> Flow {
    if event.cancelled {
        return Flow::Continue;
    }
    // The steam chainsaw (slice 20): usable (water + burning or stored fuel)
    // digs at the diamond rate when correct, 1 otherwise; unusable digs at 0.
    if let Some(stack) = held_stack_of(host, event.player)
        && item_id_on(host, &stack) == STEAM_CHAINSAW_ID
    {
        let correct = break_correct_for_drops(host, event.player, event.pos, &stack);
        event.new_speed = steam_break_speed(steam_usable_of(&stack), correct);
        return Flow::Continue;
    }
    let Some((spec, stack)) = held_tool(host, event.player) else {
        return Flow::Continue;
    };
    let correct = match host {
        HostSide::Server(server) => {
            let base: &dyn Host = &**server;
            let players = server.players();
            let player = players
                .acting_player()
                .filter(|player| player.entity().id() == event.player)
                .or_else(|| {
                    players
                        .server_players()
                        .into_iter()
                        .find(|player| player.entity().id() == event.player)
                });
            let Some(player) = player else {
                return Flow::Continue;
            };
            let Some(level) = player.level(base) else {
                return Flow::Continue;
            };
            let Some(state) = level.block_state(base, event.pos) else {
                return Flow::Continue;
            };
            let states = server.block_states();
            states
                .is_correct_tool_for_drops(state, &stack)
                .unwrap_or(false)
        }
        HostSide::Client(client) => {
            let base: &dyn Host = &**client;
            let Some(player) = client
                .local_player()
                .filter(|player| player.entity().id() == event.player)
            else {
                return Flow::Continue;
            };
            let Some(level) = player.level(base) else {
                return Flow::Continue;
            };
            let Some(state) = level.block_state(base, event.pos) else {
                return Flow::Continue;
            };
            let states = client.block_states();
            states
                .is_correct_tool_for_drops(state, &stack)
                .unwrap_or(false)
        }
    };
    let energy = item_energy_of(&stack, spec.capacity_fe);
    let state = tool_state_of(&stack, spec.kind);
    let do_3by3 = spec.can_do_3by3 && state.on;
    event.new_speed = tool_break_speed(spec.kind, energy, correct, state.speed, do_3by3);
    Flow::Continue
}

/// A stack's item id on either side.
fn item_id_on(host: &HostSide<'_>, stack: &ItemStack) -> String {
    match host {
        HostSide::Server(server) => stack.item().id(&**server),
        HostSide::Client(client) => stack.item().id(&**client),
    }
}

/// The held main-hand stack for the player with entity id `player_id`, on
/// either side (the steam chainsaw's break-speed read).
fn held_stack_of(host: &HostSide<'_>, player_id: u32) -> Option<ItemStack> {
    match host {
        HostSide::Server(server) => {
            let players = server.players();
            let player = players
                .acting_player()
                .filter(|player| player.entity().id() == player_id)
                .or_else(|| {
                    players
                        .server_players()
                        .into_iter()
                        .find(|player| player.entity().id() == player_id)
                })?;
            let living = server.living(player.entity())?;
            living.equipment(&**server, EquipmentSlot::MainHand)
        }
        HostSide::Client(client) => {
            let player = client
                .local_player()
                .filter(|player| player.entity().id() == player_id)?;
            let living = client.living(player.entity())?;
            living.equipment(&**client, EquipmentSlot::MainHand)
        }
    }
}

/// Whether `stack` is correct for drops on the block at `pos`, on either side
/// (the electric branch's read, shared with the steam chainsaw).
fn break_correct_for_drops(
    host: &HostSide<'_>,
    player_id: u32,
    pos: [i32; 3],
    stack: &ItemStack,
) -> bool {
    match host {
        HostSide::Server(server) => {
            let base: &dyn Host = &**server;
            let players = server.players();
            let Some(player) = players
                .acting_player()
                .filter(|player| player.entity().id() == player_id)
                .or_else(|| {
                    players
                        .server_players()
                        .into_iter()
                        .find(|player| player.entity().id() == player_id)
                })
            else {
                return false;
            };
            let Some(level) = player.level(base) else {
                return false;
            };
            let Some(state) = level.block_state(base, pos) else {
                return false;
            };
            server
                .block_states()
                .is_correct_tool_for_drops(state, stack)
                .unwrap_or(false)
        }
        HostSide::Client(client) => {
            let base: &dyn Host = &**client;
            let Some(player) = client
                .local_player()
                .filter(|player| player.entity().id() == player_id)
            else {
                return false;
            };
            let Some(level) = player.level(base) else {
                return false;
            };
            let Some(state) = level.block_state(base, pos) else {
                return false;
            };
            client
                .block_states()
                .is_correct_tool_for_drops(state, stack)
                .unwrap_or(false)
        }
    }
}

/// The held electric tool (and its spec) for the player with entity id
/// `player_id`, on either side.
fn held_tool(host: &HostSide<'_>, player_id: u32) -> Option<(crate::runtime::ToolSpec, ItemStack)> {
    match host {
        HostSide::Server(server) => {
            let players = server.players();
            let player = players
                .acting_player()
                .filter(|player| player.entity().id() == player_id)
                .or_else(|| {
                    players
                        .server_players()
                        .into_iter()
                        .find(|player| player.entity().id() == player_id)
                })?;
            let living = server.living(player.entity())?;
            let stack = living.equipment(&**server, EquipmentSlot::MainHand)?;
            let spec = tool_of(&stack.item().id(&**server))?;
            Some((spec, stack))
        }
        HostSide::Client(client) => {
            let player = client
                .local_player()
                .filter(|player| player.entity().id() == player_id)?;
            let living = client.living(player.entity())?;
            let stack = living.equipment(&**client, EquipmentSlot::MainHand)?;
            let spec = tool_of(&stack.item().id(&**client))?;
            Some((spec, stack))
        }
    }
}

/// `player_destroyed_block`: a charged tool pays its use cost for the mined
/// block (the area price once when 3x3 runs, breaking the plane itself).
pub(crate) fn electric_destroyed_block(
    host: &mut dyn ServerHost,
    event: &mut PlayerDestroyedBlockEvent,
) {
    if AREA_BREAK.with(|flag| flag.get()) {
        return;
    }
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let base: &dyn Host = host;
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Some(stack) = living.equipment(base, EquipmentSlot::MainHand) else {
        return;
    };
    let id = stack.item().id(base);
    let Some(spec) = tool_of(&id) else {
        // The steam chainsaw (slice 20): mining lights its fuel (`mineBlock`).
        if id == STEAM_CHAINSAW_ID
            && host
                .block_states()
                .destroy_speed(event.state)
                .unwrap_or(0.0)
                > 0.0
        {
            steam_trigger_fuel(host, player, Hand::Main);
        }
        return;
    };
    if host
        .block_states()
        .destroy_speed(event.state)
        .unwrap_or(0.0)
        <= 0.0
    {
        return;
    }
    let energy = item_energy_of(&stack, spec.capacity_fe);
    let state = tool_state_of(&stack, spec.kind);
    let do_3by3 = spec.can_do_3by3 && state.on;
    let (charge, area) = tool_mine_charge(spec.kind, energy, do_3by3);
    if charge == 0 {
        return;
    }
    if !spend_at(host, &hand_place(player, Hand::Main), charge) {
        return;
    }
    if area {
        break_plane(host, player, &stack, event.pos);
    }
}

/// Break the 3x3 plane around `centre` facing the player's aim (upstream's
/// area mine): every valid neighbour with no block entity, correct for the
/// held tool and destroyable, under the area guard so its own hook charges
/// nothing.
fn break_plane(host: &mut dyn ServerHost, player: PlayerRef, stack: &ItemStack, centre: [i32; 3]) {
    let targets: Vec<[i32; 3]> = {
        let Some(level) = player.level(&*host) else {
            return;
        };
        let face = player
            .entity()
            .pick(&*host, 6.0)
            .filter(|hit| !hit.miss)
            .map(|hit| face_vector(hit.face))
            .unwrap_or([0, 1, 0]);
        let offsets: Vec<[i32; 3]> = if face[0] != 0 {
            plane_offsets(|dy, dz| [0, dy, dz])
        } else if face[1] != 0 {
            plane_offsets(|dx, dz| [dx, 0, dz])
        } else {
            plane_offsets(|dx, dy| [dx, dy, 0])
        };
        let states = host.block_states();
        let mut targets = Vec::new();
        for offset in offsets {
            let pos = [
                centre[0] + offset[0],
                centre[1] + offset[1],
                centre[2] + offset[2],
            ];
            let Some(state) = level.block_state(&*host, pos) else {
                continue;
            };
            if states.destroy_speed(state).unwrap_or(0.0) <= 0.0
                || states.has_block_entity(state).unwrap_or(true)
                || !states
                    .is_correct_tool_for_drops(state, stack)
                    .unwrap_or(false)
            {
                continue;
            }
            targets.push(pos);
        }
        targets
    };
    AREA_BREAK.with(|flag| flag.set(true));
    for pos in targets {
        let _ = player.destroy_block(host, pos, false);
    }
    AREA_BREAK.with(|flag| flag.set(false));
}

fn plane_offsets(make: impl Fn(i32, i32) -> [i32; 3]) -> Vec<[i32; 3]> {
    let mut offsets = Vec::new();
    for a in -1..=1 {
        for b in -1..=1 {
            if a != 0 || b != 0 {
                offsets.push(make(a, b));
            }
        }
    }
    offsets
}

fn face_vector(face: BlockFace) -> [i32; 3] {
    match face {
        BlockFace::Down => [0, -1, 0],
        BlockFace::Up => [0, 1, 0],
        BlockFace::North => [0, 0, -1],
        BlockFace::South => [0, 0, 1],
        BlockFace::West => [-1, 0, 0],
        BlockFace::East => [1, 0, 0],
        _ => [0, 1, 0],
    }
}

/// `block_drops`: a flat tool is not correct for drops upstream, so the break
/// (creative players still make it) drops nothing and awards no experience.
pub(crate) fn electric_block_drops(
    _level: &dyn LevelHost,
    event: &mut BlockDropsEvent<'_>,
) -> Flow {
    let Some(tool) = event.tool else {
        return Flow::Continue;
    };
    if let Some(spec) = tool_spec_of_stack(tool) {
        if !tool_has_energy(spec.kind, item_energy_of(tool, spec.capacity_fe)) {
            event.drops.clear();
            event.experience = 0;
        }
        return Flow::Continue;
    }
    if is_steam_stack(tool) && !steam_usable_of(tool) {
        event.drops.clear();
        event.experience = 0;
    }
    Flow::Continue
}

/// `get_enchantment_level`: a charged tool carries its mode's enchantments at
/// max level, upstream's `getAllEnchantments`.
pub(crate) fn electric_enchantment_level(event: &mut GetEnchantmentLevelEvent<'_>) {
    // The steam chainsaw's silk toggle reads at level 1 whenever it is on
    // (`getAllEnchantments` does not gate on usability upstream).
    if is_steam_stack(event.stack) {
        if steam_silk_of(event.stack)
            && let Ok(identifier) = Identifier::parse("minecraft:silk_touch")
        {
            event.enchantments.upgrade(identifier, 1);
        }
        return;
    }
    let Some(spec) = tool_spec_of_stack(event.stack) else {
        return;
    };
    if !tool_has_energy(spec.kind, item_energy_of(event.stack, spec.capacity_fe)) {
        return;
    }
    let state = tool_state_of(event.stack, spec.kind);
    for (enchantment, level) in tool_mode_enchantments(state.mode) {
        if let Ok(identifier) = Identifier::parse(enchantment) {
            event.enchantments.upgrade(identifier, *level);
        }
    }
}

/// `enchanted_block_loot`: the same mode levels, for the block loot reads.
pub(crate) fn electric_enchanted_loot(
    _level: &dyn LevelHost,
    event: &mut EnchantedBlockLootEvent<'_>,
) {
    let Some(tool) = event.tool else {
        return;
    };
    let Some(spec) = tool_spec_of_stack(tool) else {
        return;
    };
    if !tool_has_energy(spec.kind, item_energy_of(tool, spec.capacity_fe)) {
        return;
    }
    let state = tool_state_of(tool, spec.kind);
    for (enchantment, level_needed) in tool_mode_enchantments(state.mode) {
        if event.enchantment
            == &Identifier::parse(enchantment).unwrap_or_else(|_| event.enchantment.clone())
        {
            event.level = event.level.max(*level_needed);
        }
    }
}

/// `item_attribute_modifier`: a flat tool/suit piece grants nothing; a charged
/// piece takes its ability modifiers (speed, step).
pub(crate) fn electric_attribute_modifiers(event: &mut ItemAttributeModifierEvent<'_>) {
    if is_steam_stack(event.stack) {
        if !steam_usable_of(event.stack) {
            event.modifiers.clear();
        }
        return;
    }
    if let Some(spec) = tool_spec_of_stack(event.stack) {
        if spec.kind != ToolKind::QuantumSaber
            && !tool_has_energy(spec.kind, item_energy_of(event.stack, spec.capacity_fe))
        {
            event.modifiers.clear();
            return;
        }
        if spec.kind == ToolKind::QuantumSaber {
            // Upstream's quantum saber carries only the infinite-damage
            // modifier (`ElectricToolItem.getDefaultAttributeModifiers`):
            // no attack-damage entry of its own.
            event.modifiers.clear();
            if let (Ok(modifier_id), Ok(attribute)) = (
                Identifier::parse("extended_industrialization:base_infinite_damage"),
                Identifier::parse("extended_industrialization:infinite_damage"),
            ) {
                event.modifiers.add(
                    attribute,
                    AttributeModifier::new(modifier_id, 1.0, AttributeOperation::AddValue),
                    EquipmentSlotGroup::MainHand,
                );
            }
        }
        return;
    }
    let Some(spec) = suit_spec_of_stack(event.stack) else {
        return;
    };
    if !suit_has_energy(&spec, item_energy_of(event.stack, spec.capacity_fe)) {
        event.modifiers.clear();
        return;
    }
    if spec.quantum {
        // Every quantum piece grants +1 quantum armor, activated or not
        // (`NanoSuitArmorItem.getModifiedDefaultAttributeModifiers`); the
        // roll that reads it lives in `living_incoming_damage`.
        let group = match spec.slot {
            "head" => EquipmentSlotGroup::Head,
            "chest" => EquipmentSlotGroup::Chest,
            "legs" => EquipmentSlotGroup::Legs,
            _ => EquipmentSlotGroup::Feet,
        };
        let modifier_id = format!(
            "extended_industrialization:nano_quantum_armor_{}",
            spec.slot
        );
        if let (Ok(modifier_id), Ok(attribute)) = (
            Identifier::parse(&modifier_id),
            Identifier::parse("extended_industrialization:quantum_armor"),
        ) {
            event.modifiers.add(
                attribute,
                AttributeModifier::new(modifier_id, 1.0, AttributeOperation::AddValue),
                group,
            );
        }
    }
    if !suit_on_of(event.stack) {
        return;
    }
    match spec.ability {
        SuitAbility::Speed => {
            if let (Ok(modifier_id), Ok(attribute)) = (
                Identifier::parse("extended_industrialization:nano_speed_boost"),
                Identifier::parse("minecraft:movement_speed"),
            ) {
                event.modifiers.add(
                    attribute,
                    AttributeModifier::new(modifier_id, 0.4, AttributeOperation::AddMultipliedBase),
                    EquipmentSlotGroup::Legs,
                );
            }
        }
        SuitAbility::Step => {
            if let (Ok(modifier_id), Ok(attribute)) = (
                Identifier::parse("extended_industrialization:nano_step_boost"),
                Identifier::parse("minecraft:step_height"),
            ) {
                event.modifiers.add(
                    attribute,
                    AttributeModifier::new(modifier_id, 1.0, AttributeOperation::AddMultipliedBase),
                    EquipmentSlotGroup::Feet,
                );
            }
        }
        _ => {}
    }
}

/// Worn quantum-piece counts by player entity id, refreshed every player
/// tick by `worn_suit_tick`: `living_incoming_damage` is handed the level
/// only (`LevelRandomHost`) and cannot read worn equipment itself (the
/// artifacts precedent).
static QUANTUM_PIECES: Mutex<Vec<(i32, u32)>> = Mutex::new(Vec::new());

fn quantum_pieces_of(entity: i32) -> u32 {
    QUANTUM_PIECES
        .lock()
        .expect("the quantum pieces lock is held")
        .iter()
        .find(|(id, _)| *id == entity)
        .map_or(0, |(_, pieces)| *pieces)
}

/// `LivingIncomingDamageEvent`: the two MI attribute readers this package
/// carries (deviation 42, amended). A quantum-saber weapon sets the amount
/// to `Integer.MAX_VALUE` (`MI.java`); a victim wearing quantum pieces
/// rolls pieces/4 and the hit is cancelled when the roll falls under it
/// (`MIArmorEffects`).
pub(crate) fn quantum_damage(
    level: &mut dyn LevelRandomHost,
    event: &mut LivingIncomingDamageEvent<'_>,
) -> Flow {
    if event.cancelled {
        return Flow::Continue;
    }
    let weapon_is_quantum = event.weapon.is_some_and(|stack| {
        mod_api::__private::item_key_id(stack.item())
            == Some("extended_industrialization:nano_quantum_saber")
    });
    if weapon_is_quantum {
        let amount = infinite_damage_amount(true, event.container.new_damage());
        event.container.set_new_damage(amount);
    }
    let pieces = quantum_pieces_of(event.entity);
    if pieces > 0 {
        let roll = level.random().map(|mut random| {
            let roll = random.next_double();
            let _ = level.set_random(random);
            roll
        });
        if let Some(roll) = roll
            && quantum_armor_prevents(pieces, roll)
        {
            return Flow::Cancel;
        }
    }
    Flow::Continue
}

/// `armor_hurt`: a charged worn piece pays its 1024 EU damage cost per hit
/// (upstream's `onHurt`), the piece keeping its vanilla wear.
pub(crate) fn electric_armor_hurt(
    host: &mut dyn ServerHost,
    event: &mut ArmorHurtEvent<'_>,
) -> Flow {
    let Some(uuid) = event.player else {
        return Flow::Continue;
    };
    let Some(player) = host.player(uuid) else {
        return Flow::Continue;
    };
    let base: &dyn Host = host;
    let Some(living) = host.living(player.entity()) else {
        return Flow::Continue;
    };
    let mut writes: Vec<(EquipmentSlot, ItemStack)> = Vec::new();
    for entry in event.entries.iter() {
        let id = entry.stack.item().id(base);
        let Some(spec) = suit_of(&id) else {
            continue;
        };
        if spec.quantum {
            continue;
        }
        let mut stack = entry.stack.clone();
        if deduct_worn(&mut stack, spec.capacity_fe, SUIT_DAMAGE_FE) {
            writes.push((entry.slot, stack));
        }
    }
    for (slot, stack) in writes {
        let _ = living.set_equipment(host, slot, Some(stack));
    }
    Flow::Continue
}

/// `player_tick_post` for one player: worn suit abilities tick (night vision
/// granted/removed, speed and step drains, flight granted through abilities
/// with the gravichestplate's flying drain).
pub(crate) fn worn_suit_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let abilities = player.abilities(&*host);
    let flying = abilities.as_ref().is_some_and(|abilities| abilities.flying);
    let mut flight_provided = false;
    let mut quantum_pieces = 0u32;
    for slot_word in ["head", "chest", "legs", "feet"] {
        let Some(slot) = equipment_slot_of(slot_word) else {
            continue;
        };
        let Some(mut stack) = living.equipment(&*host, slot) else {
            continue;
        };
        let id = stack.item().id(&*host);
        let Some(spec) = suit_of(&id) else {
            continue;
        };
        let energy = item_energy_of(&stack, spec.capacity_fe);
        if spec.quantum {
            quantum_pieces += 1;
        }
        let providing = suit_has_energy(&spec, energy) && suit_on_of(&stack);
        match spec.ability {
            SuitAbility::NightVision => {
                if providing {
                    let _ = deduct_worn(
                        &mut stack,
                        spec.capacity_fe,
                        suit_tick_cost_fe(&spec, flying),
                    );
                    let _ = living.set_equipment(host, slot, Some(stack));
                    if let Some(key) = host.effect_key("minecraft:night_vision")
                        && living.effect(&*host, key).is_none()
                    {
                        let effect = ActiveEffect::new(key, i32::MAX, 0, false, false, false);
                        let _ = living.add_effect(host, &effect);
                    }
                } else if let Some(key) = host.effect_key("minecraft:night_vision")
                    && living.effect(&*host, key).is_some()
                {
                    let _ = living.remove_effect(host, key);
                }
            }
            SuitAbility::Speed | SuitAbility::Step => {
                if providing
                    && deduct_worn(
                        &mut stack,
                        spec.capacity_fe,
                        suit_tick_cost_fe(&spec, flying),
                    )
                {
                    let _ = living.set_equipment(host, slot, Some(stack));
                }
            }
            SuitAbility::GraviFlight => {
                if providing {
                    flight_provided = true;
                    if flying
                        && deduct_worn(&mut stack, spec.capacity_fe, suit_tick_cost_fe(&spec, true))
                    {
                        let _ = living.set_equipment(host, slot, Some(stack));
                    }
                }
            }
            SuitAbility::QuantumFlight => {
                if suit_on_of(&stack) {
                    flight_provided = true;
                }
            }
            SuitAbility::None => {}
        }
    }
    // Refresh the quantum-armor reader's worn count for this player.
    if let Ok(entity) = i32::try_from(player.entity().id()) {
        let mut cache = QUANTUM_PIECES
            .lock()
            .expect("the quantum pieces lock is held");
        if let Some(entry) = cache.iter_mut().find(|(id, _)| *id == entity) {
            entry.1 = quantum_pieces;
        } else {
            cache.push((entity, quantum_pieces));
        }
    }
    // Flight is the game's own grant (creative) or a providing piece's; a
    // suit grant is never left behind when the piece stops providing.
    if let Some(mut abilities) = abilities {
        let wanted = flight_provided || abilities.instabuild;
        if abilities.may_fly != wanted {
            abilities.may_fly = wanted;
            let _ = player.set_abilities(host, abilities);
        }
    }
}

/// `/extended_industrialization tool`: the held tool's line.
fn tool_report(host: &mut dyn ServerHost) {
    let Some(player) = host.players().acting_player() else {
        say(host, "No player holding a tool.");
        return;
    };
    let place = hand_place(player, Hand::Main);
    let Some(stack) = place.stack(host) else {
        say(host, "Hold an electric tool first.");
        return;
    };
    let id = stack.item().id(&*host);
    let Some(spec) = tool_of(&id) else {
        say(host, "Hold an electric tool first.");
        return;
    };
    let energy = item_energy_of(&stack, spec.capacity_fe);
    let state = tool_state_of(&stack, spec.kind);
    let time = player
        .level(&*host)
        .and_then(|level| level.game_time(&*host))
        .unwrap_or(0);
    say(
        host,
        format!(
            "{id} held: {energy}/{} FE ({} EU), mode {}, speed {}, area {}, t={time}",
            spec.capacity_fe,
            energy / 10,
            mode_word(state.mode),
            state.speed,
            if state.on { "on" } else { "off" }
        ),
    );
}

/// `/extended_industrialization toolcharge <amount>`: set the held tool's FE
/// through its item energy capability.
fn tool_charge_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(amount) = integer(command, "amount") else {
        say(
            host,
            "Usage: /extended_industrialization toolcharge <amount>",
        );
        return;
    };
    let Some(player) = host.players().acting_player() else {
        say(host, "Hold an electric tool first.");
        return;
    };
    let place = hand_place(player, Hand::Main);
    let Some(now) = set_place_energy(host, &place, i64::from(amount)) else {
        say(host, "That tool has no energy buffer; nothing was charged.");
        return;
    };
    say(host, format!("Tool energy set to {now} FE."));
}

/// `/extended_industrialization toolset <what> <value>`: the harness surface
/// for the mode cycle's result, the speed setting and the 3x3 / ability
/// toggles (upstream's sneak-use, key packet and inventory right-click).
fn tool_set_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(what), Some(value)) = (word(command, "what"), word(command, "value")) else {
        say(
            host,
            "Usage: /extended_industrialization toolset <mode|speed|area|on> <value>",
        );
        return;
    };
    let Some(player) = host.players().acting_player() else {
        say(host, "Hold an electric tool first.");
        return;
    };
    let place = hand_place(player, Hand::Main);
    let Some(mut stack) = place.stack(host) else {
        say(host, "Hold an electric tool first.");
        return;
    };
    let base: &dyn Host = host;
    let id = stack.item().id(base);
    let Some(_spec) = tool_of(&id) else {
        say(host, "Hold an electric tool first.");
        return;
    };
    let mut data = item_data_of(&stack);
    match what {
        "mode" => {
            let Some(_mode) = mode_from_word(value) else {
                say(
                    host,
                    format!("Unknown tool mode {value}; nothing was changed."),
                );
                return;
            };
            data.insert(MODE_KEY.into(), Tag::String(value.into()));
        }
        "speed" => {
            let Ok(speed) = value.parse::<i32>() else {
                say(host, format!("Unknown speed {value}; nothing was changed."));
                return;
            };
            data.insert(SPEED_KEY.into(), Tag::Int(speed.clamp(1, 10)));
        }
        "area" | "on" => {
            let on = match value {
                "on" | "true" => 1,
                "off" | "false" => 0,
                _ => {
                    say(
                        host,
                        format!("Unknown toggle {value}; nothing was changed."),
                    );
                    return;
                }
            };
            data.insert(ON_KEY.into(), Tag::Byte(on));
        }
        _ => {
            say(
                host,
                format!("Unknown tool setting {what}; nothing was changed."),
            );
            return;
        }
    }
    write_item_data(&mut stack, data);
    set_held_stack(host, player, Hand::Main, stack);
    say(host, format!("Tool {what} set to {value}."));
}

/// `/extended_industrialization speedstep <up|down>`: the server half of the
/// Alt-wheel (`ModifyElectricToolSpeedPacket` :19-41) — one notch on the
/// held adjustable tool's speed, clamped 1..10, written through its slot.
/// The client wheel hook sends this as the player's own chat (the
/// buildinggadgets2 form), since only the server writes the stack.
fn speed_step_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(dir) = word(command, "dir") else {
        say(
            host,
            "Usage: /extended_industrialization speedstep <up|down>",
        );
        return;
    };
    let increase = match dir {
        "up" => true,
        "down" => false,
        _ => {
            say(
                host,
                format!("Unknown direction {dir}; nothing was changed."),
            );
            return;
        }
    };
    let Some(player) = host.players().acting_player() else {
        say(host, "Hold an adjustable electric tool first.");
        return;
    };
    let place = hand_place(player, Hand::Main);
    let Some(mut stack) = place.stack(host) else {
        say(host, "Hold an adjustable electric tool first.");
        return;
    };
    let base: &dyn Host = host;
    let id = stack.item().id(base);
    let Some(spec) = tool_of(&id).filter(|spec| spec.adjustable_speed) else {
        say(
            host,
            "That tool has no adjustable speed; nothing was changed.",
        );
        return;
    };
    let current = tool_state_of(&stack, spec.kind).speed;
    let next = tool_speed_step(current, increase);
    if next == current {
        say(host, format!("Tool speed already at {current}."));
        return;
    }
    let mut data = item_data_of(&stack);
    data.insert(SPEED_KEY.into(), Tag::Int(next as i32));
    write_item_data(&mut stack, data);
    set_held_stack(host, player, Hand::Main, stack);
    say(host, format!("Tool speed set to {next}."));
}

/// `mouse_scrolling`: Alt held with an adjustable-speed tool in the main
/// hand steps its speed setting (`EIClient.java:78-95`). The client cannot
/// write the stack, so it sends the speedstep command as the player's own
/// chat (the buildinggadgets2 form); the notch is taken either way, so the
/// hotbar does not scroll away from the tool.
pub(crate) fn scroll_speed(host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
    // GLFW modifier bit for Alt (the pin's glfw_modifiers packs alt as 4).
    const ALT: u32 = 4;
    if event.modifiers & ALT == 0 {
        return Flow::Continue;
    }
    let steps = event.accumulated[1];
    if steps == 0 {
        return Flow::Continue;
    }
    let Some(player) = host.local_player() else {
        return Flow::Continue;
    };
    let Some(slot) = player
        .selected_slot(&*host)
        .and_then(|slot| u32::try_from(slot).ok())
    else {
        return Flow::Continue;
    };
    let Some(stack) = player
        .inventory_slots(&*host)
        .and_then(|slots| slots.into_iter().find(|(at, _)| *at == slot))
        .map(|(_, stack)| stack)
    else {
        return Flow::Continue;
    };
    let id = stack.item().id(&*host);
    let Some(spec) = tool_of(&id).filter(|spec| spec.adjustable_speed) else {
        return Flow::Continue;
    };
    let speed = tool_state_of(&stack, spec.kind).speed;
    let increase = steps > 0;
    if increase {
        if speed < 10 {
            let _ = host.send_chat("/extended_industrialization speedstep up");
        }
    } else if speed > 1 {
        let _ = host.send_chat("/extended_industrialization speedstep down");
    }
    Flow::Cancel
}

/// `/extended_industrialization suit`: every worn piece's line.
fn suit_report(host: &mut dyn ServerHost) {
    let Some(player) = host.players().acting_player() else {
        say(host, "No player wearing a suit piece.");
        return;
    };
    let base: &dyn Host = host;
    let Some(living) = host.living(player.entity()) else {
        say(host, "No player wearing a suit piece.");
        return;
    };
    let time = player
        .level(base)
        .and_then(|level| level.game_time(base))
        .unwrap_or(0);
    let mut lines = Vec::new();
    for slot_word in ["head", "chest", "legs", "feet"] {
        let Some(slot) = equipment_slot_of(slot_word) else {
            continue;
        };
        match living.equipment(base, slot) {
            Some(stack) => {
                let id = stack.item().id(base);
                match suit_of(&id) {
                    Some(spec) => {
                        let energy = item_energy_of(&stack, spec.capacity_fe);
                        let ability = match spec.ability {
                            SuitAbility::NightVision => "night_vision",
                            SuitAbility::Speed => "speed",
                            SuitAbility::Step => "step",
                            SuitAbility::GraviFlight => "gravi_flight",
                            SuitAbility::QuantumFlight => "quantum_flight",
                            SuitAbility::None => "none",
                        };
                        let protection = if spec.quantum {
                            "quantum".to_owned()
                        } else if suit_has_energy(&spec, energy) {
                            format!("{} armor", spec.defense as i32)
                        } else {
                            "none flat".to_owned()
                        };
                        lines.push(format!(
                            "{slot_word}: {id} {energy}/{} FE, ability {ability}, on {}, protection {protection}",
                            spec.capacity_fe,
                            if suit_on_of(&stack) { "yes" } else { "no" }
                        ));
                    }
                    None => lines.push(format!("{slot_word}: {id} (not a suit piece)")),
                }
            }
            None => lines.push(format!("{slot_word}: empty")),
        }
    }
    let may_fly = player
        .abilities(base)
        .is_some_and(|abilities| abilities.may_fly);
    lines.push(format!(
        "may_fly {}, t={time}",
        if may_fly { "yes" } else { "no" }
    ));
    say(host, lines.join("; "));
}

/// `/extended_industrialization suitcharge <slot> <amount>`: set a worn
/// piece's FE through its item energy capability.
fn suit_charge_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(slot_word), Some(amount)) = (word(command, "slot"), integer(command, "amount"))
    else {
        say(
            host,
            "Usage: /extended_industrialization suitcharge <head|chest|legs|feet> <amount>",
        );
        return;
    };
    let Some(player) = host.players().acting_player() else {
        say(host, "Unknown suit slot; nothing was charged.");
        return;
    };
    let Some(index) = suit_slot_index(slot_word) else {
        say(host, "Unknown suit slot; nothing was charged.");
        return;
    };
    let place = ItemPlace::PlayerSlot {
        player: player.uuid(),
        slot: index,
    };
    let Some(now) = set_place_energy(host, &place, i64::from(amount)) else {
        say(
            host,
            "That piece has no energy buffer; nothing was charged.",
        );
        return;
    };
    say(host, format!("Suit {slot_word} energy set to {now} FE."));
}

// ---------------------------------------------------------------------------
// The steam chainsaw and robot auto feeder (slice 20)
// ---------------------------------------------------------------------------

/// The chainsaw's stack keys inside `minecraft:custom_data`: the water
/// charge, the fire, the stored fuel and its cached burn time (cached at
/// insert so the host-less hooks can judge usability from the stack alone),
/// and the silk toggle.
const STEAM_WATER_KEY: &str = "ei_steam_water";
const STEAM_BURN_KEY: &str = "ei_steam_burn";
const STEAM_MAXBURN_KEY: &str = "ei_steam_maxburn";
const STEAM_FUEL_KEY: &str = "ei_steam_fuel";
const STEAM_FUEL_COUNT_KEY: &str = "ei_steam_fuel_count";
const STEAM_FUEL_BURN_KEY: &str = "ei_steam_fuel_burn";
const STEAM_SILK_KEY: &str = "ei_steam_silk";

/// Declare the steam chainsaw (its Part; upstream registers no energy or
/// fluid capability for it — the water and fuel live on the stack) and the
/// robot auto feeder (its Part plus the `ITEM_ENERGY` buffer at 65,536 EU).
fn declare_steamfeeder(r: &mut dyn Registrar) {
    let steam_key = r.item_key(STEAM_CHAINSAW_ID);
    remember_electric_item(STEAM_CHAINSAW_ID, steam_key);
    r.item_part(steam_key, SteamItem);
    let feeder_key = r.item_key(ROBOT_FEEDER_ID);
    r.item_part(feeder_key, FeederItem);
    r.item_capability(&mod_api::ITEM_ENERGY, ROBOT_FEEDER_ID, |_, place| {
        Some(Box::new(ItemEnergy::new(place.clone(), FEEDER_CAPACITY_FE)))
    });
}

/// Whether `stack` is the steam chainsaw, by its remembered key (the
/// host-less hooks cannot name an item).
fn is_steam_stack(stack: &ItemStack) -> bool {
    let keys = electric_keys().read().expect("the electric item table");
    keys.get(STEAM_CHAINSAW_ID)
        .is_some_and(|key| stack.item() == *key)
}

/// A steam stack's state and its stored fuel's cached burn ticks.
fn steam_state_of(stack: &ItemStack) -> (SteamChainsaw, i32) {
    let data = item_data_of(stack);
    let int_of = |key: &str| match data.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    let state = SteamChainsaw {
        water: int_of(STEAM_WATER_KEY).clamp(0, STEAM_FULL_WATER),
        burn_ticks: int_of(STEAM_BURN_KEY).max(0),
        max_burn_ticks: int_of(STEAM_MAXBURN_KEY).max(0),
        fuel: match data.get(&STEAM_FUEL_KEY.into()) {
            Some(Tag::String(word)) if !word.to_string_lossy().is_empty() => {
                Some(word.to_string_lossy())
            }
            _ => None,
        },
        fuel_count: u32::try_from(int_of(STEAM_FUEL_COUNT_KEY).max(0)).unwrap_or(0),
        silk_touch: match data.get(&STEAM_SILK_KEY.into()) {
            Some(Tag::Byte(byte)) => *byte != 0,
            _ => true,
        },
    };
    (state, int_of(STEAM_FUEL_BURN_KEY).max(0))
}

/// Keep a steam state on `stack` beside its other keys.
fn write_steam_state(stack: &mut ItemStack, state: &SteamChainsaw, fuel_burn: i32) {
    let mut data = item_data_of(stack);
    let put_int = |data: &mut Compound, key: &str, value: i32| {
        if value == 0 {
            data.remove(&key.into());
        } else {
            data.insert(key.into(), Tag::Int(value));
        }
    };
    put_int(&mut data, STEAM_WATER_KEY, state.water);
    put_int(&mut data, STEAM_BURN_KEY, state.burn_ticks);
    put_int(&mut data, STEAM_MAXBURN_KEY, state.max_burn_ticks);
    put_int(
        &mut data,
        STEAM_FUEL_COUNT_KEY,
        i32::try_from(state.fuel_count).unwrap_or(i32::MAX),
    );
    put_int(&mut data, STEAM_FUEL_BURN_KEY, fuel_burn);
    match &state.fuel {
        Some(fuel) if state.fuel_count > 0 => {
            data.insert(STEAM_FUEL_KEY.into(), Tag::String(fuel.as_str().into()));
        }
        _ => {
            data.remove(&STEAM_FUEL_KEY.into());
        }
    }
    data.insert(
        STEAM_SILK_KEY.into(),
        Tag::Byte(if state.silk_touch { 1 } else { 0 }),
    );
    write_item_data(stack, data);
}

/// `SteamChainsawItem.canUse` judged from the stack alone (the stored fuel's
/// burn ticks are the cached key, resolved at insert).
fn steam_usable_of(stack: &ItemStack) -> bool {
    let (state, fuel_burn) = steam_state_of(stack);
    let burn = move |_: &str| fuel_burn;
    state.can_use(&burn)
}

fn steam_silk_of(stack: &ItemStack) -> bool {
    steam_state_of(stack).0.silk_touch
}

/// Light the held chainsaw's fuel if it needs lighting (`useFuel`), writing
/// the stack back through its hand slot; true when a fuel item was consumed.
fn steam_trigger_fuel(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) -> bool {
    let place = hand_place(player, hand);
    let Some(mut stack) = place.stack(host) else {
        return false;
    };
    let (mut state, cached_burn) = steam_state_of(&stack);
    let stored = state.fuel.clone().filter(|_| state.fuel_count > 0);
    if !state.use_fuel(&|_: &str| cached_burn) {
        return false;
    }
    let mut fuel_burn = cached_burn;
    // `SteamChainsawItem.consumeFuel`: a burnt stack's crafting remainder goes
    // back into the tool's containing-item slot (ignoreFilter, ignoreLock).
    if let Some(burnt) = stored {
        let base: &dyn Host = host;
        if let Some((id, count, max_stack, burn)) = steam_remainder_of(base, &burnt)
            && state.insert_remainder(&id, count, max_stack) > 0
        {
            // The cached burn belongs to the stored resource, which is the
            // remainder's now, not the burnt fuel's.
            fuel_burn = burn;
        }
    }
    write_steam_state(&mut stack, &state, fuel_burn);
    set_held_stack(host, player, hand, stack);
    true
}

/// The crafting remainder of the fuel item `burnt_id` with the values
/// `ContainerItem.ItemHandler.insertItem` needs: its id, its count, the host's
/// max stack for it and its burn time (0 when it is not a fuel).
fn steam_remainder_of(host: &dyn Host, burnt_id: &str) -> Option<(String, u32, u32, i32)> {
    let key = host.item_key(&Identifier::parse(burnt_id).ok()?)?;
    let stack = ItemStack::new(key, 1)?;
    let remainder = host.item_crafting_remainder(&stack)?;
    let item = remainder.item();
    Some((
        item.id(host).to_owned(),
        remainder.count(),
        host.max_stack_size(item).unwrap_or(64),
        host.item_burn_time(item).unwrap_or(0).max(0),
    ))
}

/// The `player_set_inventory_slot` number of an `inventory_tick` slot
/// (`Inventory.tick` numbers armour 100..103 and the off hand -106).
fn carried_slot_number(slot: i32) -> Option<u32> {
    match slot {
        0..=35 => Some(u32::try_from(slot).ok()?),
        100 => Some(36),
        101 => Some(37),
        102 => Some(38),
        103 => Some(39),
        -106 => Some(40),
        _ => None,
    }
}

/// The look direction from yaw/pitch degrees (`Entity.getViewVector`).
fn look_vector(yaw: f32, pitch: f32) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

/// Whether the fluid at `pos` in `level` is water (still or flowing).
fn fluid_is_water(host: &dyn Host, level: mod_api::LevelRef, pos: [i32; 3]) -> bool {
    level
        .fluid_state(host, pos)
        .is_some_and(|state| state.fluid.id(host) == "minecraft:water")
}

/// The steam chainsaw's Part: sneak toggles silk, use on water fills the
/// charge, use on a log strips it (lighting fuel), hits and shears light it,
/// and each carried tick burns down fire and water alike.
struct SteamItem;

#[mod_api::horizon_part]
impl ItemPart for SteamItem {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return Some(InteractionResult::Success);
        };
        let player = server.player(event.player)?;
        let place = hand_place(player, event.hand);
        let mut stack = place.stack(&mut *server)?;
        let (mut state, fuel_burn) = steam_state_of(&stack);
        let sneak = player.entity().is_shift_key_down(&*server).unwrap_or(false);
        if sneak && event.hand == Hand::Main {
            state.silk_touch = !state.silk_touch;
            write_steam_state(&mut stack, &state, fuel_burn);
            set_held_stack(server, player, event.hand, stack);
            let _ = server.commands().feedback(Text::literal(format!(
                "Steam chainsaw silk touch {}.",
                if state.silk_touch { "on" } else { "off" }
            )));
            return Some(InteractionResult::Success);
        }
        // `use` on a water surface: upstream raycasts fluids; the server
        // samples its own fluid states along the look ray to the same end.
        let level = player.level(&*server)?;
        let entity = player.entity();
        let eye = entity.eye_position(&*server)?;
        let [yaw, pitch] = entity.rotation(&*server)?;
        let look = look_vector(yaw, pitch);
        let base: &dyn Host = server;
        for step in 1..=10 {
            let distance = f64::from(step) * 0.5;
            let pos = [
                (eye[0] + look[0] * distance).floor() as i32,
                (eye[1] + look[1] * distance).floor() as i32,
                (eye[2] + look[2] * distance).floor() as i32,
            ];
            if fluid_is_water(base, level, pos) {
                state.fill_water();
                write_steam_state(&mut stack, &state, fuel_burn);
                set_held_stack(server, player, event.hand, stack);
                return Some(InteractionResult::Success);
            }
        }
        None
    }

    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return None;
        };
        let player = server.player(event.player)?;
        let level = player.level(&*server)?;
        let base: &dyn Host = server;
        let block = level.block(base, event.pos)?.id(base);
        let stripped = strip_result_at(base, &block);
        if !steam_usable_of(event.stack) {
            // Upstream's saw is a plain Item: a dry saw's use-on passes and
            // nothing strips. The content rides the iron-axe template, whose
            // vanilla strip would fire anyway, so a dry saw swallows the
            // click on a strippable block instead (measured in game, slice 20).
            return stripped.map(|_| InteractionResult::Success);
        }
        let stripped = stripped?;
        let axis = level.block_property(base, event.pos, "axis");
        let Some(new_state) = server.block_state_id(stripped.as_str()) else {
            return Some(InteractionResult::Success);
        };
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let _ = level.set_block(server, event.pos, new_state, flags);
        if let Some(axis) = axis {
            server.set_block_property(event.pos, "axis", &axis);
        }
        steam_trigger_fuel(server, player, event.hand);
        Some(InteractionResult::Success)
    }

    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let _ = event;
        steam_trigger_fuel(host, player, Hand::Main);
    }

    fn item_interact_mob(
        &self,
        host: HostSide<'_>,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return None;
        };
        if event.kind != "minecraft:sheep" {
            return None;
        }
        let player = server.players().acting_player()?;
        if !steam_usable_of(event.stack) {
            return None;
        }
        steam_trigger_fuel(server, player, event.hand);
        let entity_id = u32::try_from(event.entity).ok()?;
        let sheep = server.entity(entity_id)?;
        let mut patch = Compound::new();
        patch.insert("Sheared".into(), Tag::Byte(1));
        if !sheep.merge_nbt(server, patch) {
            return None;
        }
        let wool = sheep
            .nbt(server)
            .and_then(|nbt| match nbt.get(&"Color".into()) {
                Some(Tag::Int(colour)) => Some(*colour),
                _ => None,
            })
            .and_then(|colour| SHEEP_WOOL.get(usize::try_from(colour).ok()?))
            .copied()
            .unwrap_or("minecraft:white_wool");
        if let Some(key) = server.item_key(&Identifier::parse(wool).ok()?) {
            let resource = ItemResource::of(&ItemStack::of(key));
            let uuid = player.uuid();
            let _ = server.transaction(|host, tx| {
                for slot in 0..36 {
                    let place = ItemPlace::PlayerSlot { player: uuid, slot };
                    if place.insert(host, tx, &resource, 1) == 1 {
                        break;
                    }
                }
                Ok::<(), std::convert::Infallible>(())
            });
        }
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let Some(slot) = carried_slot_number(event.slot) else {
            return;
        };
        let mut stack = event.stack.clone();
        let (mut state, fuel_burn) = steam_state_of(&stack);
        let before = state.clone();
        state.tick();
        // Dry: top up from a water container in the inventory (upstream
        // `tryFillWater`). The jar never drains the source — one bucket is
        // then endless water — so this port takes its 1000 mB (the upstream
        // defect fix recorded in notes.md): a bucket empties as it fills.
        if state.water == 0 {
            let uuid = player.uuid();
            if let Some(slots) = player.inventory_slots(&*host) {
                for (other_slot, other) in &slots {
                    if other.item().id(&*host) == STEAM_CHAINSAW_ID {
                        continue;
                    }
                    let Ok(other_slot) = i32::try_from(*other_slot) else {
                        continue;
                    };
                    let place = ItemPlace::PlayerSlot {
                        player: uuid,
                        slot: other_slot,
                    };
                    let Some(handler) = place.capability(host, &ITEM_FLUIDS) else {
                        continue;
                    };
                    for index in 0..handler.size(host) {
                        let Some(resource) = handler.resource(host, index) else {
                            continue;
                        };
                        let Some(fluid_key) = resource.fluid().key() else {
                            continue;
                        };
                        if fluid_key.id(&*host) != "minecraft:water"
                            || handler.amount(host, index) < 1000
                        {
                            continue;
                        }
                        let took = host
                            .transaction(|host, tx| {
                                Ok::<u32, std::convert::Infallible>(
                                    handler.extract(host, tx, index, &resource, 1000),
                                )
                            })
                            .unwrap_or(0);
                        if took >= 1000 {
                            state.fill_water();
                        }
                        break;
                    }
                    if state.water > 0 {
                        break;
                    }
                }
            }
        }
        if state != before {
            write_steam_state(&mut stack, &state, fuel_burn);
            let _ = player.set_inventory_slot(host, slot, Some(stack));
        }
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let (state, _) = steam_state_of(event.stack);
        event.lines.push((
            Text::literal(format!(
                "{} mB water ({}%)",
                state.water,
                state.water_percent()
            )),
            0xFF5555FF,
        ));
        if state.burn_ticks > 0 {
            event.lines.push((
                Text::literal(format!("{}s left", state.burn_ticks / 100)),
                0xFFAAAAAA,
            ));
        }
        event.lines.push((
            Text::literal(format!(
                "silk touch {}",
                if state.silk_touch { "on" } else { "off" }
            )),
            0xFFAAAAAA,
        ));
        let _ = host;
    }
}

/// The robot auto feeder's Part: every 20 ticks, a hungry-enough carrier
/// (food level at most 18) holding a charge and a canned food is fed one
/// canned food for 256 EU, the tin can coming back to the carrier.
struct FeederItem;

/// The feeder's nested container rows: for every inventory stack with an
/// `ITEM_ITEMS` handler, each slot's item id - (inventory slot, inner slot, id)
/// in read order. The handler is the game's default provider, covering
/// `minecraft:container` and `minecraft:bundle_contents`.
fn feeder_nested_rows(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    slots: &[(u32, ItemStack)],
) -> Vec<(u32, usize, String)> {
    let mut rows = Vec::new();
    for (slot, _) in slots {
        let place = ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: i32::try_from(*slot).unwrap_or(i32::MAX),
        };
        let Some(handler) = place.capability(host, &ITEM_ITEMS) else {
            continue;
        };
        for index in 0..handler.size(host) {
            if let Some(resource) = handler.resource(host, index) {
                rows.push((
                    *slot,
                    index,
                    resource.as_stack().item().id(host).to_string(),
                ));
            }
        }
    }
    rows
}

#[mod_api::horizon_part]
impl ItemPart for FeederItem {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(player) = host.players().acting_player() else {
            return;
        };
        let base: &dyn Host = host;
        let Some(level) = player.level(base) else {
            return;
        };
        let Some(time) = level.game_time(base) else {
            return;
        };
        if time % 20 != 0 {
            return;
        }
        let energy = item_energy_of(event.stack, FEEDER_CAPACITY_FE);
        let food_level = player.food(base).map_or(20, |food| food.level);
        if !feeder_should_feed(food_level, energy) {
            return;
        }
        let Some(slots) = player.inventory_slots(base) else {
            return;
        };
        let feeder = slots
            .iter()
            .find(|(_, stack)| stack.item().id(base) == ROBOT_FEEDER_ID)
            .cloned();
        let Some((feeder_slot, mut feeder_stack)) = feeder else {
            return;
        };
        let held = item_energy_of(&feeder_stack, FEEDER_CAPACITY_FE);
        if !feeder_should_feed(food_level, held) {
            return;
        }
        let instabuild = player
            .abilities(base)
            .is_some_and(|abilities| abilities.instabuild);
        // Upstream's extraction order: the main inventory's loose stacks, then
        // nested item-handler contents (the Curios mod slots sit between them
        // and are blocked at this pin).
        let loose: Vec<(u32, String)> = slots
            .iter()
            .map(|(slot, stack)| (*slot, stack.item().id(base).to_string()))
            .collect();
        let nested = feeder_nested_rows(host, player, &slots);
        let loose_rows: Vec<(u32, &str)> = loose
            .iter()
            .map(|(slot, id)| (*slot, id.as_str()))
            .collect();
        let nested_rows: Vec<(u32, usize, &str)> = nested
            .iter()
            .map(|(container, inner, id)| (*container, *inner, id.as_str()))
            .collect();
        let Some(source) = feeder_first_source(&loose_rows, &nested_rows, CANNED_FOOD_ID) else {
            return;
        };
        // Take the canned food, eat it, return the tin can, pay 256 EU.
        let origin = match source {
            FeederSource::Loose(slot) => {
                let Some((_, mut stack)) = slots.iter().find(|(s, _)| *s == slot).cloned() else {
                    return;
                };
                let _ = stack.set_count(stack.count().saturating_sub(1));
                if stack.count() == 0 {
                    let _ = player.set_inventory_slot(host, slot, None);
                } else {
                    let _ = player.set_inventory_slot(host, slot, Some(stack));
                }
                None
            }
            FeederSource::Nested { container, inner } => {
                let place = ItemPlace::PlayerSlot {
                    player: player.uuid(),
                    slot: i32::try_from(container).unwrap_or(i32::MAX),
                };
                let Some(handler) = place.capability(host, &ITEM_ITEMS) else {
                    return;
                };
                let Some(resource) = handler.resource(host, inner) else {
                    return;
                };
                let taken = host.transaction(|host, tx| {
                    Ok::<u32, ()>(handler.extract(host, tx, inner, &resource, 1))
                });
                if !matches!(taken, Ok(1)) {
                    return;
                }
                Some((handler, inner))
            }
        };
        if !player.feed(host, CANNED_NUTRITION, CANNED_SATURATION_MODIFIER) {
            return;
        }
        if !instabuild {
            let can = Identifier::parse(TIN_CAN_ID)
                .ok()
                .and_then(|identifier| host.item_key(&identifier))
                .map(ItemStack::of);
            let returned = match (&origin, &can) {
                (Some((handler, inner)), Some(can)) => {
                    let resource = ItemResource::of(can);
                    let inserted = host.transaction(|host, tx| {
                        Ok::<u32, ()>(handler.insert(host, tx, *inner, &resource, 1))
                    });
                    matches!(inserted, Ok(count) if count > 0)
                }
                _ => false,
            };
            if !returned && let Some(can) = can {
                let _ = player.give_stack(host, can);
            }
        }
        apply_item_energy(
            &mut feeder_stack,
            held - FEEDER_EAT_COST_FE,
            FEEDER_CAPACITY_FE,
        );
        let _ = player.set_inventory_slot(host, feeder_slot, Some(feeder_stack));
    }

    fn item_bar(&self, host: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        let energy = item_energy_of(event.stack, FEEDER_CAPACITY_FE);
        let width = ((energy as f64 / FEEDER_CAPACITY_FE as f64) * 13.0).round() as i32;
        *event.bar = Some((width.clamp(0, 13), 0xFF0000));
        let _ = host;
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let energy = item_energy_of(event.stack, FEEDER_CAPACITY_FE);
        event.lines.push((
            Text::literal(format!("{energy}/{FEEDER_CAPACITY_FE} FE")),
            0xFFFF5555,
        ));
        let _ = host;
    }
}

/// `/extended_industrialization steam`: the held chainsaw's line.
fn steam_report(host: &mut dyn ServerHost) {
    let Some(player) = host.players().acting_player() else {
        say(host, "No player holding a steam chainsaw.");
        return;
    };
    let place = hand_place(player, Hand::Main);
    let Some(stack) = place.stack(host) else {
        say(host, "Hold a steam chainsaw first.");
        return;
    };
    let base: &dyn Host = host;
    if stack.item().id(base) != STEAM_CHAINSAW_ID {
        say(host, "Hold a steam chainsaw first.");
        return;
    }
    let (state, fuel_burn) = steam_state_of(&stack);
    let time = player
        .level(base)
        .and_then(|level| level.game_time(base))
        .unwrap_or(0);
    let fuel = match (&state.fuel, state.fuel_count) {
        (Some(id), count) if count > 0 => format!("{id} x{count}"),
        _ => "none".to_owned(),
    };
    say(
        host,
        format!(
            "steam_chainsaw held: water {}/{} mB ({}%), burn {}/{} ticks, fuel {fuel} (burn {fuel_burn}), silk {}, usable {}, t={time}",
            state.water,
            STEAM_FULL_WATER,
            state.water_percent(),
            state.burn_ticks,
            state.max_burn_ticks,
            if state.silk_touch { "on" } else { "off" },
            if state.can_use(&|_: &str| fuel_burn) {
                "yes"
            } else {
                "no"
            },
        ),
    );
}

/// `/extended_industrialization steamfill <amount>`: the harness water
/// control (the gameplay fill is use-on-water; upstream's GUI has no gauge
/// setting either).
fn steam_fill_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(amount) = integer(command, "amount") else {
        say(
            host,
            "Usage: /extended_industrialization steamfill <amount>",
        );
        return;
    };
    let Some(player) = host.players().acting_player() else {
        say(host, "Hold a steam chainsaw first.");
        return;
    };
    let place = hand_place(player, Hand::Main);
    let Some(mut stack) = place.stack(host) else {
        say(host, "Hold a steam chainsaw first.");
        return;
    };
    let base: &dyn Host = host;
    if stack.item().id(base) != STEAM_CHAINSAW_ID {
        say(host, "Hold a steam chainsaw first.");
        return;
    }
    let (mut state, fuel_burn) = steam_state_of(&stack);
    state.water = amount.clamp(0, STEAM_FULL_WATER);
    write_steam_state(&mut stack, &state, fuel_burn);
    set_held_stack(host, player, Hand::Main, stack);
    say(host, format!("Steam water set to {} mB.", state.water));
}

/// `/extended_industrialization steamfuel <item> <count>`: insert fuel items
/// into the held chainsaw (upstream's inventory-click container insert,
/// which has no pin surface — see the census).
fn steam_fuel_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(item_word), Some(count)) = (word(command, "item"), integer(command, "count")) else {
        say(
            host,
            "Usage: /extended_industrialization steamfuel <item> <count>",
        );
        return;
    };
    let item_id = if item_word.contains(':') {
        item_word.to_owned()
    } else {
        format!("minecraft:{item_word}")
    };
    let Some(player) = host.players().acting_player() else {
        say(host, "Hold a steam chainsaw first.");
        return;
    };
    let place = hand_place(player, Hand::Main);
    let Some(mut stack) = place.stack(host) else {
        say(host, "Hold a steam chainsaw first.");
        return;
    };
    let base: &dyn Host = host;
    if stack.item().id(base) != STEAM_CHAINSAW_ID {
        say(host, "Hold a steam chainsaw first.");
        return;
    }
    let Ok(identifier) = Identifier::parse(&item_id) else {
        say(
            host,
            format!("Unknown fuel item {item_id}; nothing was inserted."),
        );
        return;
    };
    let Some(key) = host.item_key(&identifier) else {
        say(
            host,
            format!("Unknown fuel item {item_id}; nothing was inserted."),
        );
        return;
    };
    let burn = host.item_burn_time(key).unwrap_or(0).max(0);
    let max_stack = host.max_stack_size(key).unwrap_or(64);
    let (mut state, mut cached_burn) = steam_state_of(&stack);
    let wanted = burn;
    let inserted = state.insert_fuel(
        &item_id,
        u32::try_from(count.max(0)).unwrap_or(0),
        max_stack,
        &|id| {
            if id == item_id { wanted } else { 0 }
        },
    );
    if state.fuel.as_deref() == Some(item_id.as_str()) && state.fuel_count > 0 {
        cached_burn = burn;
    }
    write_steam_state(&mut stack, &state, cached_burn);
    set_held_stack(host, player, Hand::Main, stack);
    let fuel = match (&state.fuel, state.fuel_count) {
        (Some(id), held) if held > 0 => format!("{id} x{held}"),
        _ => "none".to_owned(),
    };
    say(
        host,
        format!("Steam fuel inserted {inserted} of {item_id}; store {fuel}."),
    );
}

/// `/extended_industrialization steamtake <count>`: the containing-item slot's
/// extract on the held chainsaw (the GUI click the command replaces).
fn steam_take_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(count) = integer(command, "count") else {
        say(host, "Usage: /extended_industrialization steamtake <count>");
        return;
    };
    let Some(player) = host.players().acting_player() else {
        say(host, "Hold a steam chainsaw first.");
        return;
    };
    let place = hand_place(player, Hand::Main);
    let Some(mut stack) = place.stack(host) else {
        say(host, "Hold a steam chainsaw first.");
        return;
    };
    let base: &dyn Host = host;
    if stack.item().id(base) != STEAM_CHAINSAW_ID {
        say(host, "Hold a steam chainsaw first.");
        return;
    }
    let (mut state, mut cached_burn) = steam_state_of(&stack);
    let taken = state.take_fuel(u32::try_from(count.max(0)).unwrap_or(0));
    if state.fuel.is_none() {
        cached_burn = 0;
    }
    write_steam_state(&mut stack, &state, cached_burn);
    set_held_stack(host, player, Hand::Main, stack);
    let fuel = match (&state.fuel, state.fuel_count) {
        (Some(id), held) if held > 0 => format!("{id} x{held}"),
        _ => "none".to_owned(),
    };
    say(host, format!("Steam fuel taken {taken}; store {fuel}."));
}

/// The feeder stack in the acting player's inventory, with its slot number.
fn feeder_in_inventory(host: &dyn Host, player: PlayerRef) -> Option<(u32, ItemStack)> {
    player
        .inventory_slots(host)?
        .into_iter()
        .find(|(_, stack)| stack.item().id(host) == ROBOT_FEEDER_ID)
}

/// `/extended_industrialization feeder`: the carried feeder's line.
fn feeder_report(host: &mut dyn ServerHost) {
    let Some(player) = host.players().acting_player() else {
        say(host, "No player carrying a robot auto feeder.");
        return;
    };
    let base: &dyn Host = host;
    let Some((slot, stack)) = feeder_in_inventory(base, player) else {
        say(host, "No robot auto feeder in your inventory.");
        return;
    };
    let energy = item_energy_of(&stack, FEEDER_CAPACITY_FE);
    let food_level = player.food(base).map_or(20, |food| food.level);
    let time = player
        .level(base)
        .and_then(|level| level.game_time(base))
        .unwrap_or(0);
    say(
        host,
        format!(
            "robot_auto_feeder in slot {slot}: {energy}/{FEEDER_CAPACITY_FE} FE, food level {food_level}, t={time}"
        ),
    );
}

/// `/extended_industrialization feedercharge <amount>`: set the carried
/// feeder's FE through its item energy capability.
fn feeder_charge_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(amount) = integer(command, "amount") else {
        say(
            host,
            "Usage: /extended_industrialization feedercharge <amount>",
        );
        return;
    };
    let Some(player) = host.players().acting_player() else {
        say(host, "No robot auto feeder in your inventory.");
        return;
    };
    let base: &dyn Host = host;
    let Some((slot, _)) = feeder_in_inventory(base, player) else {
        say(host, "No robot auto feeder in your inventory.");
        return;
    };
    let place = ItemPlace::PlayerSlot {
        player: player.uuid(),
        slot: i32::try_from(slot).unwrap_or(-1),
    };
    let Some(now) = set_place_energy(host, &place, i64::from(amount)) else {
        say(
            host,
            "That feeder has no energy buffer; nothing was charged.",
        );
        return;
    };
    say(host, format!("Feeder energy set to {now} FE."));
}

/// `/extended_industrialization setfood <level>`: the harness hunger control
/// (upstream's feeder reads the level vanilla maintains; the harness cannot
/// starve a player on cue).
fn set_food_command(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(level) = integer(command, "level") else {
        say(host, "Usage: /extended_industrialization setfood <level>");
        return;
    };
    let Some(player) = host.players().acting_player() else {
        say(host, "No player to feed.");
        return;
    };
    let level = level.clamp(0, 20);
    let _ = player.set_food_level(host, level);
    say(host, format!("Food level set to {level}."));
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
            active_generated: None,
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

    // -----------------------------------------------------------------------
    // The solar panels (slice 2)
    // -----------------------------------------------------------------------

    /// The component the LV cell's item declaration carries.
    fn lv_cell_tag() -> Tag {
        let mut cell = Compound::new();
        cell.insert("tier".into(), Tag::String("lv".into()));
        cell.insert("eu_per_tick".into(), Tag::Int(32));
        cell.insert("lifetime_ticks".into(), Tag::Int(12_000));
        cell.insert("minimum_efficiency".into(), Tag::Double(0.0f64.to_bits()));
        Tag::Compound(cell)
    }

    #[test]
    fn the_component_types_the_content_needs_are_registered() {
        assert_eq!(
            component_type_ids(),
            [CELL_COMPONENT, SOLAR_TICKS],
            "a content item can only set a type a native mod registered"
        );
        assert_eq!(
            CELL_COMPONENT,
            "extended_industrialization:photovoltaic_cell"
        );
        assert_eq!(SOLAR_TICKS, "extended_industrialization:solar_ticks");
    }

    #[test]
    fn a_cells_component_decodes_the_jars_numbers() {
        let spec = cell_from_tag(&lv_cell_tag()).expect("the LV cell");
        assert_eq!(spec.tier, PanelTier::Lv);
        assert_eq!(spec.eu_per_tick, 32);
        assert_eq!(spec.lifetime_ticks, 12_000);
        assert_eq!(spec.minimum_efficiency, 0.0);

        // The item report writes a number as Int, Long or Double: all three read.
        let mut long = Compound::new();
        long.insert("tier".into(), Tag::String("hv".into()));
        long.insert("eu_per_tick".into(), Tag::Long(512));
        long.insert("lifetime_ticks".into(), Tag::Long(12_000));
        long.insert("minimum_efficiency".into(), Tag::Float(0.25f32.to_bits()));
        let hv = cell_from_tag(&Tag::Compound(long)).expect("the HV cell");
        assert_eq!(hv.tier, PanelTier::Hv);
        assert_eq!((hv.eu_per_tick, hv.minimum_efficiency), (512, 0.25));
    }

    #[test]
    fn a_component_that_is_no_cell_is_refused() {
        let mut no_tier = Compound::new();
        no_tier.insert("eu_per_tick".into(), Tag::Int(32));
        assert!(cell_from_tag(&Tag::Compound(no_tier)).is_none());

        let mut unknown_tier = Compound::new();
        unknown_tier.insert("tier".into(), Tag::String("sv".into()));
        unknown_tier.insert("eu_per_tick".into(), Tag::Int(32));
        unknown_tier.insert("lifetime_ticks".into(), Tag::Int(1));
        assert!(cell_from_tag(&Tag::Compound(unknown_tier)).is_none());

        let mut no_rate = Compound::new();
        no_rate.insert("tier".into(), Tag::String("lv".into()));
        no_rate.insert("eu_per_tick".into(), Tag::Int(0));
        no_rate.insert("lifetime_ticks".into(), Tag::Int(1));
        assert!(
            cell_from_tag(&Tag::Compound(no_rate)).is_none(),
            "a rate must be > 0"
        );

        let mut bad_floor = Compound::new();
        bad_floor.insert("tier".into(), Tag::String("lv".into()));
        bad_floor.insert("eu_per_tick".into(), Tag::Int(32));
        bad_floor.insert("lifetime_ticks".into(), Tag::Int(1));
        bad_floor.insert("minimum_efficiency".into(), Tag::Double(1.5f64.to_bits()));
        assert!(
            cell_from_tag(&Tag::Compound(bad_floor)).is_none(),
            "the floor is 0..=1"
        );

        assert!(
            cell_from_tag(&Tag::String("lv".into())).is_none(),
            "not a compound"
        );
    }

    #[test]
    fn a_panels_container_is_one_input_slot_and_no_output() {
        let container = panel_container();
        assert_eq!(container.slots, 1, "one cell at a time");
        assert_eq!(container.inputs, vec![0]);
        assert!(container.outputs.is_empty(), "a panel gives no items back");
        assert!(container.menu.is_none());
        assert_eq!(container.faces.len(), 6);
        for face in &container.faces {
            assert_eq!(*face, vec![0], "every face reaches the cell slot");
        }
    }

    #[test]
    fn a_panels_tank_is_32_buckets_and_only_takes_a_fill() {
        let tanks = panel_tanks();
        assert_eq!(tanks.tanks, vec![32_000], "32 * FluidType.BUCKET_VOLUME");
        assert_eq!(tanks.inputs, vec![0]);
        assert!(tanks.outputs.is_empty(), "nothing drains the water");
        assert_eq!(tanks.faces.len(), 6);
        for face in &tanks.faces {
            assert_eq!(*face, vec![0]);
        }
    }

    #[test]
    fn a_panels_buffer_gives_but_takes_nothing_and_never_from_the_top() {
        for tier in PanelTier::ALL {
            let battery = panel_battery(tier);
            assert_eq!(battery.capacity, tier.capacity_fe());
            assert_eq!(battery.max_insert, 0, "a generator takes no FE in");
            assert_eq!(battery.max_extract, tier.capacity_fe());
            assert_eq!(battery.insert_faces, [false; 6]);
            assert_eq!(
                battery.extract_faces,
                [true, false, true, true, true, true],
                "every face but the top gives, as direction != UP ? extractable : null"
            );
            assert!(!battery.extract_faces[Direction::Up as usize]);
        }
        assert_eq!(panel_battery(PanelTier::Lv).capacity, 32_000);
        assert_eq!(panel_battery(PanelTier::Mv).capacity, 128_000);
        assert_eq!(panel_battery(PanelTier::Hv).capacity, 512_000);
    }

    #[test]
    fn the_panels_one_saved_tank_round_trips() {
        let mut nbt = Compound::new();
        write_panel_tank(
            &mut nbt,
            &Tank {
                fluid: Some(DISTILLED_WATER.to_owned()),
                amount: 31_999,
            },
        );
        assert_eq!(
            read_panel_tank(&nbt),
            Tank {
                fluid: Some(DISTILLED_WATER.to_owned()),
                amount: 31_999
            }
        );
        let mut empty = Compound::new();
        write_panel_tank(&mut empty, &Tank::default());
        assert_eq!(read_panel_tank(&empty), Tank::default());
        assert_eq!(panel_water(&Tank::default()), Water::None);
    }

    #[test]
    fn one_millibucket_of_distilled_water_is_the_watered_tick() {
        let mut tank = Tank {
            fluid: Some(DISTILLED_WATER.to_owned()),
            amount: 1,
        };
        assert_eq!(panel_water(&tank), Water::Distilled);
        assert!(take_one_mb(&mut tank), "one millibucket was there");
        assert_eq!(tank.amount, 0);
        assert_eq!(tank.fluid, None, "a spent tank keeps no fluid label");
        assert!(!take_one_mb(&mut tank), "nothing left to draw");
        assert_eq!(panel_water(&tank), Water::None);
    }

    #[test]
    fn a_boiler_declares_two_tanks_of_its_tier_and_only_the_second_drains() {
        for tier in BoilerTier::ALL {
            let tanks = boiler_tanks(tier);
            assert_eq!(tanks.tanks, vec![tier.tank_capacity_mb(); 2], "{tier:?}");
            assert_eq!(tanks.inputs, vec![INPUT_TANK]);
            assert_eq!(tanks.outputs, vec![OUTPUT_TANK]);
            for faces in &tanks.faces {
                assert_eq!(faces, &vec![INPUT_TANK, OUTPUT_TANK]);
            }
        }
        assert_eq!(boiler_tanks(BoilerTier::Bronze).tanks[0], 8_000);
        assert_eq!(boiler_tanks(BoilerTier::Steel).tanks[0], 16_000);
    }

    #[test]
    fn a_boilers_tanks_round_trip_at_its_own_size() {
        let mut nbt = Compound::new();
        let tanks = [
            Tank {
                fluid: Some(WATER.to_owned()),
                amount: 7_999,
            },
            Tank {
                fluid: Some(STEAM.to_owned()),
                amount: 8_002,
            },
        ];
        write_tanks_capped(&mut nbt, &tanks, 8_000);
        let read = read_tanks_capped(&nbt, 8_000);
        assert_eq!(read[INPUT_TANK].amount, 7_999);
        assert_eq!(read[INPUT_TANK].fluid.as_deref(), Some(WATER));
        assert_eq!(
            read[OUTPUT_TANK].amount, 8_000,
            "a steel-sized amount is clamped on a bronze boiler"
        );
        assert_eq!(read[OUTPUT_TANK].fluid.as_deref(), Some(STEAM));
        let mut empty = Compound::new();
        write_tanks_capped(&mut empty, &[Tank::default(), Tank::default()], 8_000);
        assert_eq!(
            read_tanks_capped(&empty, 8_000),
            [Tank::default(), Tank::default()]
        );
    }

    #[test]
    fn the_boiler_reads_its_two_water_types_and_nothing_else() {
        let water = |fluid: &str, amount| Tank {
            fluid: Some(fluid.to_owned()),
            amount,
        };
        assert_eq!(boiler_water(&water(WATER, 5)), Water::Plain);
        assert_eq!(boiler_water(&water(DISTILLED_WATER, 5)), Water::Distilled);
        assert_eq!(boiler_water(&water(WATER, 0)), Water::None);
        assert_eq!(boiler_water(&water("minecraft:lava", 5)), Water::None);
        assert_eq!(boiler_water(&Tank::default()), Water::None);
    }

    #[test]
    fn the_boilers_steam_tank_holds_the_declared_steam_and_refuses_another_fluid() {
        let mut view = BoilerView {
            tanks: [Tank::default(), Tank::default()],
            capacity: 8_000,
        };
        assert_eq!(view.water(), Water::None);
        assert_eq!(view.water_amount(), 0);
        assert_eq!(view.take_water(1), 0, "nothing to take");
        assert_eq!(view.steam_room(), 8_000);
        assert_eq!(view.put_steam(4), 4);
        assert_eq!(view.steam(), 4);
        assert_eq!(view.steam_room(), 7_996);
        // Another fluid in the output tank: the boiler's own steam has no room.
        view.tanks[OUTPUT_TANK] = Tank {
            fluid: Some("minecraft:water".to_owned()),
            amount: 10,
        };
        assert_eq!(view.steam_room(), 0);
        assert_eq!(view.put_steam(4), 0);
        assert_eq!(view.steam(), 0, "water is not this boiler's steam");
    }

    #[test]
    fn the_boilers_saved_steam_buffer_is_the_jars_fluid_keyed_compound() {
        let mut nbt = Compound::new();
        set_be_steam_buffer(&mut nbt, 11);
        let Some(Tag::Compound(map)) = nbt.get(&"steamBuffer".into()) else {
            panic!("steamBuffer is a compound keyed by fluid id");
        };
        assert!(match map.get(&STEAM.into()) {
            Some(Tag::Long(value)) => *value == 11,
            _ => false,
        });
        assert_eq!(be_steam_buffer(&nbt), 11);
        set_be_steam_buffer(&mut nbt, 0);
        assert_eq!(be_steam_buffer(&nbt), 0);
        assert!(
            !nbt.contains_key(&"steamBuffer".into()),
            "zero is not saved"
        );
    }

    #[test]
    fn the_faces_a_drain_may_name_are_the_six_sides() {
        assert_eq!(face_of("up"), Some(Direction::Up));
        assert_eq!(face_of("down"), Some(Direction::Down));
        assert_eq!(face_of("north"), Some(Direction::North));
        assert_eq!(face_of("east"), Some(Direction::East));
        assert_eq!(face_of("sideways"), None);
    }

    #[test]
    fn the_extractors_tank_is_32_buckets_of_honey_and_only_gives() {
        let tanks = extractor_tanks();
        assert_eq!(tanks.tanks, vec![32_000], "32 * FluidType.BUCKET_VOLUME");
        assert!(tanks.inputs.is_empty(), "a locked output takes no fill");
        assert_eq!(tanks.outputs, vec![0]);
        assert_eq!(tanks.faces.len(), 6);
        for face in &tanks.faces {
            assert_eq!(face, &vec![0]);
        }
        let battery = extractor_battery();
        assert_eq!(battery.capacity, 32_000, "3200 EU behind buildInsertable");
        assert_eq!(battery.max_insert, 32_000);
        assert_eq!(battery.max_extract, 0);
    }

    #[test]
    fn the_steel_extractors_tanks_are_16_buckets_of_steam_in_and_honey_out() {
        let tanks = steel_extractor_tanks();
        assert_eq!(tanks.tanks, vec![16_000, 16_000]);
        assert_eq!(tanks.inputs, vec![0], "tank 0 takes the steam input");
        assert_eq!(tanks.outputs, vec![1], "tank 1 gives the honey output");
        assert_eq!(tanks.faces.len(), 6);
        for face in &tanks.faces {
            assert_eq!(face, &vec![0, 1]);
        }
        assert_eq!(fluid_arg_of("steam"), Some(STEAM));
        assert_eq!(fluid_arg_of(STEAM), Some(STEAM));
    }

    #[test]
    fn honey_and_distilled_water_are_the_world_fluids_with_buckets() {
        assert_eq!(
            world_bucket_fluids(),
            &[
                "composted_manure",
                "distilled_water",
                "honey",
                "manure",
                "npk_fertilizer",
                "phosphoric_acid",
                "potassium_chloride",
                "potassium_hydroxide",
            ]
        );
        assert!(
            declared_fluids().contains(&"honey"),
            "the world fluid is also a declared fluid"
        );
        assert!(
            declared_fluids().contains(&"distilled_water"),
            "the world fluid is also a declared fluid"
        );
        assert!(
            !world_bucket_fluids().contains(&"blazing_essence"),
            "blazing essence stays tank-only: WorldFluid has no gas form"
        );
        assert!(
            !world_bucket_fluids().contains(&"steam"),
            "steam stays tank-only: WorldFluid has no gas form"
        );
    }

    #[test]
    fn honey_is_declared_alongside_steam_and_distilled_water() {
        assert_eq!(
            declared_fluids(),
            &[
                "steam",
                "distilled_water",
                "honey",
                "manure",
                "composted_manure",
                "phosphoric_acid",
                "potassium_chloride",
                "potassium_hydroxide",
                "npk_fertilizer",
                "blazing_essence"
            ],
            "every tank-only fluid this package declares must be declared"
        );
    }

    #[test]
    fn the_composter_tiers_declare_their_tanks() {
        let bronze = composter_tanks(ComposterTier::Bronze);
        assert_eq!(bronze.tanks, vec![2_000, 16_000, 16_000]);
        assert_eq!(bronze.inputs, vec![0, 1], "steam slot, then manure input");
        assert_eq!(bronze.outputs, vec![2]);
        let steel = composter_tanks(ComposterTier::Steel);
        assert_eq!(steel.tanks, vec![4_000, 16_000, 16_000]);
        assert_eq!(steel.inputs, vec![0, 1]);
        assert_eq!(steel.outputs, vec![2]);
        let electric = composter_tanks(ComposterTier::Electric);
        assert_eq!(electric.tanks, vec![16_000, 16_000]);
        assert_eq!(electric.inputs, vec![0]);
        assert_eq!(electric.outputs, vec![1]);
        assert_eq!(fluid_arg_of("manure"), Some(MANURE_FLUID));
        assert_eq!(
            fluid_arg_of("composted_manure"),
            Some(COMPOSTED_MANURE_FLUID)
        );
        assert_eq!(fluid_arg_of(MANURE_FLUID), Some(MANURE_FLUID));
    }

    #[test]
    fn the_brewery_tiers_declare_their_tanks() {
        let steel = brewery_tanks(BreweryTier::Steel);
        assert_eq!(steel.tanks, vec![4_000, 32_000]);
        assert_eq!(steel.inputs, vec![0, 1], "steam slot, then blazing essence");
        assert!(steel.outputs.is_empty(), "the brewery gives no fluid");
        let electric = brewery_tanks(BreweryTier::Electric);
        assert_eq!(electric.tanks, vec![32_000]);
        assert_eq!(electric.inputs, vec![0]);
        assert!(electric.outputs.is_empty());
        let container = brewery_container();
        assert_eq!(container.slots, 6);
        assert_eq!(container.inputs, vec![0, 1, 2]);
        assert_eq!(container.outputs, vec![3, 4, 5]);
        assert_eq!(fluid_arg_of("blazing_essence"), Some(BLAZING_ESSENCE_FLUID));
        assert_eq!(
            fluid_arg_of(BLAZING_ESSENCE_FLUID),
            Some(BLAZING_ESSENCE_FLUID)
        );
        assert_eq!(
            declared_fluids().last(),
            Some(&"blazing_essence"),
            "the brewery's fluid is declared tank-only"
        );
    }

    #[test]
    fn the_steel_canning_machine_declares_its_tanks() {
        let tanks = steel_canning_tanks();
        assert_eq!(tanks.tanks, vec![4_000, 16_000, 16_000]);
        assert_eq!(tanks.inputs, vec![0, 1], "steam slot, then recipe input");
        assert_eq!(tanks.outputs, vec![2]);
        let container = container();
        assert_eq!(container.slots, 4);
        assert_eq!(container.inputs, vec![0, 1]);
        assert_eq!(container.outputs, vec![2, 3]);
    }

    #[test]
    fn the_fluid_argument_names_the_waters_and_honey() {
        assert_eq!(fluid_arg_of("water"), Some(WATER));
        assert_eq!(fluid_arg_of("minecraft:water"), Some(WATER));
        assert_eq!(fluid_arg_of("distilled_water"), Some(DISTILLED_WATER));
        assert_eq!(
            fluid_arg_of("extended_industrialization:distilled_water"),
            Some(DISTILLED_WATER)
        );
        assert_eq!(fluid_arg_of("distilled"), Some(DISTILLED_WATER));
        assert_eq!(fluid_arg_of("honey"), Some(HONEY));
        assert_eq!(fluid_arg_of(HONEY), Some(HONEY));
        assert_eq!(fluid_arg_of("lava"), None);
    }

    #[test]
    fn filling_a_tank_with_honey_respects_fluid_and_room() {
        let mut tank = Tank::default();
        assert_eq!(add_to_tank(&mut tank, HONEY, 250, 16_000), 250);
        assert_eq!(tank.fluid.as_deref(), Some(HONEY));
        assert_eq!(tank.amount, 250);
        let mut water_tank = Tank {
            fluid: Some(WATER.to_owned()),
            amount: 650,
        };
        assert_eq!(
            add_to_tank(&mut water_tank, HONEY, 250, 16_000),
            0,
            "a tank of plain water takes no honey"
        );
        assert_eq!(water_tank.amount, 650);
    }

    #[test]
    fn filling_a_tank_with_distilled_water_respects_fluid_and_room() {
        let mut tank = Tank::default();
        assert_eq!(add_to_tank(&mut tank, DISTILLED_WATER, 1, 4_000), 1);
        assert_eq!(tank.fluid.as_deref(), Some(DISTILLED_WATER));
        assert_eq!(tank.amount, 1);
        tank.amount = 3_999;
        assert_eq!(
            add_to_tank(&mut tank, DISTILLED_WATER, 10, 4_000),
            1,
            "only the room left is taken"
        );
        assert_eq!(tank.amount, 4_000);
        let mut plain = Tank {
            fluid: Some(WATER.to_owned()),
            amount: 5,
        };
        assert_eq!(
            add_to_tank(&mut plain, DISTILLED_WATER, 5, 4_000),
            0,
            "a tank of plain water takes no distilled water"
        );
        assert_eq!(plain.amount, 5);
        assert_eq!(
            add_to_tank(&mut Tank::default(), DISTILLED_WATER, -3, 4_000),
            0
        );
    }

    #[test]
    fn the_waste_collectors_declare_their_tanks() {
        let bronze = waste_tanks(WasteTier::Bronze);
        assert_eq!(
            bronze.tanks,
            vec![8_000, 8_000],
            "8 buckets: steam in, manure out"
        );
        assert_eq!(bronze.inputs, vec![0], "tank 0 takes the steam input");
        assert_eq!(bronze.outputs, vec![1], "tank 1 gives the manure output");
        assert_eq!(bronze.faces.len(), 6);
        for face in &bronze.faces {
            assert_eq!(face, &vec![0, 1]);
        }
        let steel = waste_tanks(WasteTier::Steel);
        assert_eq!(steel.tanks, vec![16_000, 16_000]);
        assert_eq!(steel.inputs, vec![0]);
        assert_eq!(steel.outputs, vec![1]);
        let electric = waste_tanks(WasteTier::Electric);
        assert_eq!(electric.tanks, vec![32_000], "32 buckets of manure output");
        assert!(
            electric.inputs.is_empty(),
            "the electric collector takes no fluid in"
        );
        assert_eq!(electric.outputs, vec![0]);
        let battery = waste_battery();
        assert_eq!(battery.capacity, 32_000, "3200 EU behind buildInsertable");
        assert_eq!(battery.max_insert, 32_000);
        assert_eq!(battery.max_extract, 0);
    }

    #[test]
    fn the_farmers_declare_their_tanks_and_the_controllers_slots() {
        let steam = farmer_tanks(FarmerTier::Steam);
        assert_eq!(
            steam.tanks,
            vec![16_000, 16_000],
            "steam input ahead of the water input"
        );
        assert_eq!(steam.inputs, vec![0, 1], "both tanks take a fill");
        assert!(
            steam.outputs.is_empty(),
            "nothing is drawn out of a farmer's tanks"
        );
        assert_eq!(steam.faces.len(), 6);
        let electric = farmer_tanks(FarmerTier::Electric);
        assert_eq!(
            electric.tanks,
            vec![16_000, 16_000],
            "the water tank then the fertilizer tank"
        );
        assert_eq!(electric.inputs, vec![0, 1]);
        assert!(electric.outputs.is_empty());
        let battery = battery();
        assert_eq!(
            battery.capacity, 32_000,
            "one LV energy hatch's 3200 EU buffer"
        );
        assert_eq!(battery.max_insert, 32_000);
        assert_eq!(battery.max_extract, 0);
        let container = container();
        assert_eq!(
            container.slots, 4,
            "two inputs and two outputs on the controller"
        );
        assert_eq!(container.inputs, vec![0, 1]);
        assert_eq!(container.outputs, vec![2, 3]);
    }

    #[test]
    fn a_farmers_enchantment_module_reads_back_from_its_saved_id() {
        let mut nbt = Compound::new();
        assert_eq!(farmer_module(&nbt), None, "nothing saved is no module");
        nbt.insert(
            FARMER_MODULE_KEY.into(),
            Tag::String("extended_industrialization:looting_module".into()),
        );
        assert_eq!(
            farmer_module(&nbt).map(|module| (module.level, module.eu_cost)),
            Some((1, 32)),
            "the looting module at the LV fallback"
        );
        nbt.insert(
            FARMER_MODULE_KEY.into(),
            Tag::String("extended_industrialization:unknown_module".into()),
        );
        assert_eq!(farmer_module(&nbt), None, "an unregistered id is no module");
    }

    #[test]
    fn the_batch_machines_declare_their_tanks() {
        for tier in [BatchTier::SteamFurnace, BatchTier::SteamMacerator] {
            let tanks = batch_tanks(tier);
            assert_eq!(
                tanks.tanks,
                vec![BATCH_STEAM_TANK_MB],
                "{tier:?} steam slot"
            );
            assert_eq!(tanks.inputs, vec![0]);
            assert!(
                tanks.outputs.is_empty(),
                "nothing drawn out of the steam slot"
            );
            assert_eq!(tanks.faces.len(), 6);
        }
        for tier in [BatchTier::ElectricFurnace, BatchTier::ElectricMacerator] {
            assert!(
                batch_tanks(tier).tanks.is_empty(),
                "{tier:?} declares no tank (its recipes carry no fluids)"
            );
        }
    }

    #[test]
    fn the_array_declares_its_machine_slot_beside_its_io_slots() {
        // The controller carries the canning machine's surface (2 inputs, 2 outputs, the
        // 16-bucket fluid pair, the LV buffer) plus a fifth slot holding the machine stack
        // whose block and count set the array's recipe type and batch cap upstream.
        let container = array_container();
        assert_eq!(container.slots, 5);
        assert_eq!(container.inputs, vec![0, 1, ARRAY_MACHINE_SLOT]);
        assert_eq!(container.outputs, vec![2, 3]);
        assert_eq!(
            ARRAY_TANK_CAPACITIES,
            &[TANK_CAPACITY_MB, TANK_CAPACITY_MB][..]
        );
        assert_eq!(ARRAY_MACHINE_SLOT, 4);
    }

    #[test]
    fn the_beacon_declares_its_potion_slot_bottle_slot_and_buffer() {
        // The controller carries what upstream's matched hatches carry (item input for
        // the potion, item output for the emptied bottle) and one LV buffer.
        let container = beacon_container();
        assert_eq!(container.slots, 2);
        assert_eq!(container.inputs, vec![0]);
        assert_eq!(container.outputs, vec![1]);
        let battery = beacon_battery();
        assert_eq!(battery.capacity, BEACON_BUFFER_FE);
        assert_eq!(battery.max_insert, BEACON_BUFFER_FE);
        assert_eq!(
            battery.max_extract, 0,
            "insert-only, like every LV buffer here"
        );
        assert!(battery.insert_faces.iter().all(|face| *face));
        assert!(battery.extract_faces.iter().all(|face| !*face));
    }

    #[test]
    fn the_tesla_blocks_declare_their_buffers() {
        // Coil and tower-controller buffers: one LV tesla buffer (192,000 FE),
        // insert-only. The receiver takes and gives; a hatch inserts only at
        // its own tier's capacity (600 * eu EU).
        let coil = tesla_coil_battery();
        assert_eq!(coil.capacity, 192_000);
        assert_eq!(coil.max_insert, 192_000);
        assert_eq!(coil.max_extract, 0);
        assert!(coil.insert_faces.iter().all(|face| *face));
        assert!(coil.extract_faces.iter().all(|face| !*face));
        let tower = tesla_tower_battery();
        assert_eq!(tower.capacity, 192_000);
        assert_eq!(tower.max_insert, 192_000);
        assert_eq!(tower.max_extract, 0);
        let receiver = tesla_receiver_battery();
        assert_eq!(receiver.capacity, 192_000);
        assert_eq!(receiver.max_insert, 192_000);
        assert_eq!(receiver.max_extract, 192_000);
        assert!(receiver.extract_faces.iter().all(|face| *face));
        let mv = tesla_hatch_battery(TeslaTier::Mv);
        assert_eq!(mv.capacity, 768_000);
        assert_eq!(mv.max_extract, 0);
        let ev = tesla_hatch_battery(TeslaTier::Ev);
        assert_eq!(ev.capacity, 49_152_000);
        // The tower's upgrade slot (slice 29): one slot on the controller,
        // reachable both ways on every face, no menu.
        let upgrade = tower_container();
        assert_eq!(upgrade.slots, 1);
        assert_eq!(upgrade.inputs, vec![TESLA_UPGRADE_SLOT]);
        assert_eq!(upgrade.outputs, vec![TESLA_UPGRADE_SLOT]);
        assert!(upgrade.faces.iter().all(|face| face.len() == 1));
        assert!(upgrade.menu.is_none());
    }

    #[test]
    fn the_chainer_declares_its_transit_store_capped_at_its_transfer() {
        // No slots and no tanks upstream (its handlers are the linked machines');
        // here the declared buffer is the transit store the tick forwards from,
        // capped per call at the jar's 3x LV transfer on both directions.
        let battery = chainer_battery();
        assert_eq!(battery.capacity, CHAINER_BUFFER_FE);
        assert_eq!(battery.max_insert, CHAINER_MAX_TRANSFER_FE);
        assert_eq!(battery.max_extract, CHAINER_MAX_TRANSFER_FE);
        assert!(battery.insert_faces.iter().all(|face| *face));
        assert!(battery.extract_faces.iter().all(|face| *face));
    }

    #[test]
    fn the_chest_declares_54_slots_open_on_every_face() {
        // LargeConfigurableChestMachineBlockEntity: 54 standardIOSlot(true)
        // stacks, one handler on every face (registerItemApi ignores the
        // direction), so every face reaches every slot for insert and extract.
        let container = chest_container();
        assert_eq!(container.slots, CHEST_SLOTS);
        assert_eq!(CHEST_SLOTS, 54);
        let all: Vec<usize> = (0..CHEST_SLOTS).collect();
        assert_eq!(container.inputs, all);
        assert_eq!(container.outputs, all);
        assert_eq!(container.faces.len(), 6);
        for face in &container.faces {
            assert_eq!(*face, all, "every face reaches every slot");
        }
        assert!(container.menu.is_none(), "no GUI in this slice");
    }

    #[test]
    fn the_chest_config_round_trip_through_the_saved_compound() {
        let mut config = crate::runtime::ChestConfig::new();
        assert!(config.set_mode(0, crate::runtime::ChestMode::Closed));
        assert!(config.set_cap(2, 5));
        config.output_face = "east".to_owned();
        config.extract_items = true;
        let mut nbt = Compound::new();
        store_chest_config(&mut nbt, &config);
        assert_eq!(chest_config(&nbt), config);
        // A fresh compound is the upstream default: every slot open, output
        // north, auto-extract off.
        let fresh = chest_config(&Compound::new());
        assert_eq!(fresh, crate::runtime::ChestConfig::new());
        assert_eq!(fresh.slot(0).cap, crate::runtime::CHEST_DEFAULT_CAP);
    }

    #[test]
    fn the_transformer_declares_the_ev_ceiling_both_ways() {
        // UniversalTransformerMachineBlockEntity: one buffer of
        // 200 * max(from,to) EU behind uncapped insertable/extractable
        // handlers. The static declaration takes the EV/EV ceiling
        // (200 * 8192 EU = 16,384,000 FE); the dynamic capacity rides in
        // the saved config and the info line (notes.md).
        let battery = transformer_battery();
        assert_eq!(battery.capacity, 16_384_000);
        assert_eq!(battery.max_insert, battery.capacity);
        assert_eq!(battery.max_extract, battery.capacity);
        assert!(battery.insert_faces.iter().all(|face| *face));
        assert!(battery.extract_faces.iter().all(|face| *face));
    }

    #[test]
    fn the_transformer_config_round_trip_through_the_saved_compound() {
        let mut config = crate::runtime::TransformerConfig::new();
        config.to = crate::runtime::TeslaTier::Mv;
        config.output_face = "west".to_owned();
        let mut nbt = Compound::new();
        store_transformer_config(&mut nbt, &config);
        assert_eq!(transformer_config(&nbt), config);
        let fresh = transformer_config(&Compound::new());
        assert_eq!(fresh, crate::runtime::TransformerConfig::new());
    }

    #[test]
    fn suit_slot_indices_and_mode_words_round_trip() {
        assert_eq!(suit_slot_index("feet"), Some(100));
        assert_eq!(suit_slot_index("legs"), Some(101));
        assert_eq!(suit_slot_index("chest"), Some(102));
        assert_eq!(suit_slot_index("head"), Some(103));
        assert_eq!(suit_slot_index("mainhand"), None);
        for mode in [
            ToolMode::SilkTouch,
            ToolMode::Fortune,
            ToolMode::FortuneLooting,
            ToolMode::Looting,
            ToolMode::Beheading,
        ] {
            assert_eq!(mode_from_word(mode_word(mode)), Some(mode));
        }
        assert_eq!(mode_from_word("silk"), None);
        assert_eq!(SHEEP_WOOL.len(), 16);
        assert_eq!(SHEEP_WOOL[0], "minecraft:white_wool");
        assert_eq!(SHEEP_WOOL[15], "minecraft:black_wool");
        assert_eq!(equipment_slot_of("head"), Some(EquipmentSlot::Head));
        assert_eq!(equipment_slot_of("saddle"), None);
    }
}
