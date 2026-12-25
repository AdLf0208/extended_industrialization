//! Extended Industrialization for Horizon — slice 1, the electric canning machine.
//!
//! One flat SDK package (mod API 0.2): the carried block, model, texture, lang, loot table, tag
//! and creative tab are this package's `assets/` and `data/`, and the behaviour is the one
//! `impl mod_api::Hooks` below plus the block-entity Part in [`support`]. The rules themselves live
//! in [`runtime`], which knows nothing about the game.
//!
//! # Where the retired container's hooks went
//!
//! The 2026-11-17 mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`: the plan, the
//! injection points and the per-hook helper files are gone. A hook is a typed method here, a
//! moment that belongs to one block or block entity is a **Part** attached to it, and what
//! upstream registers as a capability is a `Registrar` declaration.
//!
//! | retired `.hnmod` injection (API) | here |
//! |---|---|
//! | `embedded-content` (`content_root` HEAD) | gone: one flat `.hmod` carries `assets/` and `data/` itself |
//! | `block-entity` (15) | the block entity **type** declared in [`Mod::register`] |
//! | `block-entity-ticks` (15) | `BlockEntityPart::block_entity_ticks` |
//! | `block-entity-container` (16) | `Registrar::block_container` (2 input slots, 2 output slots) |
//! | `block-entity-fluids` (54) | `Registrar::block_fluids` (the two 16,000 mB tanks) |
//! | `block-entity-energy` (142) | `Registrar::block_energy` (the 32,000 FE buffer) |
//! | `block-entity-tick` (17) | `BlockEntityPart::block_entity_tick` |
//! | `register-commands` (8) | [`Mod::register_commands`] |
//! | `perform-command` (8) | [`Mod::run_mod_command`] |
pub mod runtime;
pub mod support;

use mod_api::{
    self, ArmorHurtEvent, BlockDropsEvent, ClientHost, ComponentTypesEvent, DataPackFilesEvent,
    EnchantedBlockLootEvent, FarmlandTrampleEvent, Flow, GetEnchantmentLevelEvent, Hooks, HostSide,
    InteractionResult, ItemAttributeModifierEvent, LevelHost, LevelRandomHost,
    LivingIncomingDamageEvent, LoopContext, MoistureChangeEvent, MouseScrollingEvent,
    PlayerBreakSpeedEvent, PlayerDestroyedBlockEvent, PlayerTickPostEvent, RegisterCommandsEvent,
    Registrar, RegistrationContext, RunModCommandEvent, ServerHost, UseItemOnBlockEvent, UsePhase,
};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare the machine: a block entity type with its Part, the container, the two tanks and
    /// the buffer. Keyed by the block, so another mod's machine is another key.
    fn register(&self, registrar: &mut dyn Registrar, context: &RegistrationContext) {
        support::declare(registrar, context);
    }

    /// The server is assembling its data tables: contribute the lethal coil's
    /// kill-wither advancement through the hook. A native package's `data/`
    /// files are not loaded as advancement definitions at `ee172b7` (measured:
    /// `advancement revoke @s only extended_industrialization:lethal_tesla_coil_kill_wither`
    /// answered "Can't find element ... of type 'minecraft:advancement'", and
    /// four minimal variants failed the same way), whereas `data_pack_files`
    /// is the pin's route for a mod's advancement files (the redstonepen
    /// precedent). The JSON is the carried data file's bytes inline: the
    /// launcher's native build stages `src/` only, so `include_bytes!` cannot
    /// reach `data/` here.
    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        const KILL_WITHER_ADVANCEMENT: &str = r#"{
  "criteria": {
    "kill_wither": {
      "conditions": {
        "entity": [
          {
            "condition": "minecraft:entity_properties",
            "entity": "this",
            "predicate": {
              "type": "minecraft:wither"
            }
          }
        ]
      },
      "trigger": "extended_industrialization:killed_by_lethal_tesla_coil"
    }
  },
  "display": {
    "background": "minecraft:textures/gui/advancements/backgrounds/stone.png",
    "description": {
      "translate": "advancements.extended_industrialization.lethal_tesla_coil_kill_wither.description"
    },
    "frame": "challenge",
    "icon": {
      "count": 1,
      "id": "minecraft:nether_star"
    },
    "title": {
      "translate": "advancements.extended_industrialization.lethal_tesla_coil_kill_wither.title"
    }
  },
  "requirements": [
    [
      "kill_wither"
    ]
  ],
  "sends_telemetry_event": true
}"#;
        event.files.push((
            "advancement/extended_industrialization:lethal_tesla_coil_kill_wither".to_owned(),
            KILL_WITHER_ADVANCEMENT.as_bytes().to_vec(),
        ));
    }

    /// The hatch replace-swap (slice 31): at the ItemBeforeBlock phase —
    /// before the item's and block's parts and before vanilla placement —
    /// a hatch right-clicked with another tier's hatch item swaps in
    /// place. Measured at this pin: neither the block part nor the item
    /// part is reached for a BlockItem click (vanilla placement consumes
    /// the click first), while this phase precedes placement (the
    /// laserbridges precedent).
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        let HostSide::Server(server) = host else {
            return Flow::Continue;
        };
        if event.phase != UsePhase::ItemBeforeBlock {
            return Flow::Continue;
        }
        if support::hatch_swap_click(server, *event.click) {
            *event.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// `/extended_industrialization info|energy|fluid|drain`: the readout and the harness controls.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::declare_commands(event);
    }

    /// The two data component types the photovoltaic cells carry. A content item may only set a
    /// type a native mod registered (`docs/mods.md`), and this is the one moment to register them.
    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        support::declare_component_types(event);
    }

    /// The command body: the parsed position, then one line about the machine there.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        support::run_command(host, event)
    }

    /// `PlayerEvent.BreakSpeed`: a held electric tool's dig speed is energy-gated
    /// (slice 19), exactly upstream's `getDestroySpeed`.
    fn player_break_speed(&self, host: HostSide<'_>, event: &mut PlayerBreakSpeedEvent) -> Flow {
        support::electric_break_speed(&host, event)
    }

    /// A player's break landed: a charged tool pays its per-block cost (the
    /// area price once in 3x3, slice 19).
    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        support::electric_destroyed_block(host, event);
    }

    /// `BlockDropsEvent`: a flat tool is not correct for drops, so its break
    /// drops nothing (slice 19).
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        support::electric_block_drops(level, event)
    }

    /// `GetEnchantmentLevelEvent`: a charged tool's mode enchantments count
    /// at max level (slice 19).
    fn get_enchantment_level(&self, event: &mut GetEnchantmentLevelEvent<'_>) {
        support::electric_enchantment_level(event);
    }

    /// `EnchantedBlockLootEvent`: the same mode levels for block loot reads
    /// (slice 19).
    fn enchanted_block_loot(&self, level: &dyn LevelHost, event: &mut EnchantedBlockLootEvent<'_>) {
        support::electric_enchanted_loot(level, event);
    }

    /// `ItemAttributeModifierEvent`: flat electric items grant nothing; charged
    /// suit pieces take their speed/step modifiers (slice 19).
    fn item_attribute_modifier(&self, event: &mut ItemAttributeModifierEvent<'_>) {
        support::electric_attribute_modifiers(event);
    }

    /// `ArmorHurtEvent`: a charged suit piece pays its damage cost per hit
    /// (slice 19).
    fn armor_hurt(&self, host: &mut dyn ServerHost, event: &mut ArmorHurtEvent<'_>) -> Flow {
        support::electric_armor_hurt(host, event)
    }

    /// `LivingIncomingDamageEvent`: the quantum readers (slice 42) - the
    /// quantum saber's infinite amount and the worn quantum pieces' roll.
    fn living_incoming_damage(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        support::quantum_damage(level, event)
    }

    /// `MouseScrollingEvent`: Alt + wheel over an adjustable-speed tool
    /// steps its speed setting through the speedstep chat command the
    /// wheel itself sends upstream as a packet (slice 44).
    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        support::scroll_speed(host, event)
    }

    /// `BlockEvent.FarmlandTrampleEvent`: a tilling farmer keeps its disc farmland
    /// from trampling (`FarmerComponent`'s listener; the disc cache the farmer tick
    /// publishes answers, as the event is given no level).
    fn farmland_trample(
        &self,
        _context: &dyn LoopContext,
        event: &mut FarmlandTrampleEvent,
    ) -> Flow {
        support::trample_guard(event)
    }

    /// `MoistureChangeEvent`: a tilling farmer keeps its disc farmland from drying
    /// while its water input can pay 50 mB (queued; its tick pays - the host here is
    /// read-only).
    fn moisture_change(&self, _level: &dyn LevelHost, event: &mut MoistureChangeEvent) -> Flow {
        support::moisture_guard(event)
    }

    /// Each player's tick: worn suit abilities run (slice 19).
    fn player_tick_post(&self, host: HostSide<'_>, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(server) = host {
            support::worn_suit_tick(server, event.player);
        }
    }
}
