//! Modern Industrialization for Horizon — the electric macerator and the coke oven.
//!
//! Slice 1 is one block, `modern_industrialization:electric_macerator`: a 32,000 FE
//! buffer, one item input slot, four item output slots, and upstream's `CrafterComponent` tick
//! with the LV tier's overclock. Slice 2 adds the mod's first **multiblock**,
//! `modern_industrialization:coke_oven`: a 3×3×3 shell of bricks around a controller, a
//! `formed` state the shape match writes, and the jar's coke recipe, which only runs while
//! the shell is whole. Every number (the buffer, the recipe tables, the rate, the overclock,
//! the shell, the shape match) lives in [`runtime`], which is pure; this file is the glue
//! that connects it to the game.
//!
//! Upstream's machine is a `MachineBlockEntity` plus three NeoForge capabilities (its item
//! handler, its energy storage and its GUI). The SDK's shape is typed: the block entity type is
//! declared once in [`Hooks::register`], and the moments a machine answers — the saved data it
//! starts with, that it ticks, one tick — are its Part's methods, so they are asked only for this
//! block entity type and never for another mod's machine. The item slots and the FE buffer are the
//! game's own default capabilities (`Registrar::block_container`, `Registrar::block_energy`),
//! which is what a hopper, a pipe or another mod's cable reach.
//!
//! A multiblock needs a moment the single block did not: the shape match reads blocks, and a
//! block-entity tick cannot (its event carries `pos` and the entity, no level). So the match
//! runs in [`Hooks::block_changed`], which has the level as a read-only [`LevelHost`], and the
//! result is written into the controller's saved data in [`Hooks::level_tick_post`], which has
//! the writer. That is also how upstream keeps its `ShapeMatcher` current: on block updates, not
//! every tick.
//!
//! `/modern_industrialization info|energy|efficiency` is the readout and the harness controls; the
//! mutation usages do not exist upstream and are recorded as additions in `notes.md`.
pub mod runtime;

use std::sync::{Mutex, MutexGuard};

use mod_api::{
    self, BlockChangedEvent, BlockEntityEvent, BlockEntityOnLoadEvent, BlockEntityPart,
    BlockEntityRef, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    Command, CommandArgumentValue, CommandInvocation, Compound, Flow, Hooks, Host, HostSide,
    Identifier, ItemKey, ItemStack, LevelHost, LevelRef, LevelSide, LevelTickPostEvent,
    ModContainer, ModEnergyBuffer, ModFluidTanks, RegisterCommandsEvent, Registrar,
    RegistrationContext, RunModCommandEvent, ServerHost, Tag, Text, Transaction,
};

use runtime::{
    ASSEMBLER_ID, ASSEMBLER_INPUT_SLOTS, ASSEMBLER_SLOTS, ASSEMBLER_TANK_MB, ASSEMBLER_TANKS,
    Assembler, assembler_recipe, is_assembler,
};
use runtime::{
    BRONZE_COMPRESSOR_ID, BRONZE_FLUID_HATCH_CAPACITY, BRONZE_FURNACE_ID, BRONZE_MACERATOR_ID,
    BRONZE_MIXER_ID, CAPACITY_FE, COKE_CAPACITY_FE, COKE_OVEN_ID, COKE_OVEN_SHELL,
    COKE_RECIPE_KIND, CokeOven, Compressor, ELECTRIC_COMPRESSOR_ID, ELECTRIC_MIXER_ID, FE_PER_EU,
    FURNACE_RECIPES, Fluids, HatchKind, Input, LoadedSmelting, MACERATOR_ID,
    MIXER_FIRST_OUTPUT_TANK, MIXER_INPUT_SLOTS, MIXER_OUTPUT_SLOTS, MIXER_TANK_MB, Macerator,
    MachineRecipe, Mixer, OUTPUT_SLOTS, Output, OvenSaved, PROBABILITY_SCALE, RECIPES,
    SMELTING_KIND, STACK_SIZE, STEAM_CAPACITY_FE, STEAM_CAPACITY_MB, STEAM_EU, STEEL_COMPRESSOR_ID,
    STEEL_MIXER_ID, Saved, Shell, ShellMatch, Slots, Status, SteamCompressor, SteamCompressorTier,
    SteamMachine, SteamMixer, SteamMixerTier, SteamSaved, coke_recipe, compressor_recipe,
    furnace_rows_to_add, hatch_members, is_bronze_furnace, is_bronze_macerator, is_coke_oven,
    is_electric_compressor, is_electric_mixer, is_macerator, match_shell, merge_count,
    mixer_recipe, move_energy_count, pyrolyse_shape_fixture, recipe, shell_relevant,
    steam_compressor_tier, steam_mixer_tier,
};
use runtime::{
    BRONZE_CUTTING_MACHINE_ID, CUTTING_TANK_MB, Cutting, ELECTRIC_CUTTING_MACHINE_ID,
    STEEL_CUTTING_MACHINE_ID, SteamCutting, SteamCuttingTier, cutting_base_recipe,
    is_electric_cutting_machine, steam_cutting_tier,
};
use runtime::{
    CENTRIFUGE_FIRST_OUTPUT_TANK, CENTRIFUGE_ID, CENTRIFUGE_INPUT_SLOTS, CENTRIFUGE_OUTPUT_SLOTS,
    CENTRIFUGE_TANK_MB, CENTRIFUGE_TANKS, Centrifuge, centrifuge_recipe, is_centrifuge,
};
use runtime::{
    CHEMICAL_REACTOR_FIRST_OUTPUT_TANK, CHEMICAL_REACTOR_ID, CHEMICAL_REACTOR_INPUT_SLOTS,
    CHEMICAL_REACTOR_SLOTS, CHEMICAL_REACTOR_TANK_MB, CHEMICAL_REACTOR_TANKS, ChemicalReactor,
    chemical_reactor_recipe, is_chemical_reactor,
};
use runtime::{
    DISTILLERY_FIRST_OUTPUT_TANK, DISTILLERY_ID, DISTILLERY_TANK_MB, DISTILLERY_TANKS, Distillery,
    distillery_recipe, is_distillery,
};
use runtime::{
    ELECTRIC_FURNACE_ID, ELECTRIC_POLARIZER_ID, ElectricFurnace, Polarizer, is_electric_furnace,
    is_electric_polarizer, polarizer_recipe,
};
use runtime::{
    ELECTRIC_PACKER_ID, Packer, STEEL_PACKER_ID, SteamPacker, SteamPackerTier, is_electric_packer,
    packer_recipe, steam_packer_tier,
};
use runtime::{
    ELECTRIC_UNPACKER_ID, STEEL_UNPACKER_ID, SteamUnpacker, SteamUnpackerTier, Unpacker,
    is_electric_unpacker, steam_unpacker_tier, unpacker_recipe,
};
use runtime::{
    ELECTRIC_WIREMILL_ID, STEEL_WIREMILL_ID, SteamWiremill, SteamWiremillTier, Wiremill,
    is_electric_wiremill, steam_wiremill_tier, wiremill_recipe,
};
use runtime::{
    ELECTROLYZER_FIRST_OUTPUT_TANK, ELECTROLYZER_ID, ELECTROLYZER_INPUT_SLOTS,
    ELECTROLYZER_OUTPUT_SLOTS, ELECTROLYZER_TANK_MB, ELECTROLYZER_TANKS, Electrolyzer, FluidTanks,
    electrolyzer_recipe, is_electrolyzer,
};

/// The item input slot (`MachineRecipeType.MACERATOR.withItemInputs()`).
const INPUT_SLOT: usize = 0;

/// The first of the four item output slots (`itemOutputCount = 4`).
const FIRST_OUTPUT: usize = 1;

/// The machine's slots in all: one input and four outputs.
const SLOTS: usize = FIRST_OUTPUT + OUTPUT_SLOTS;

/// The block entity type's name, `modern_industrialization:electric_macerator`: the same path as
/// the block's, so one string names both halves in this mod's namespace.
const ENTITY_TYPE: &str = "electric_macerator";

/// The coke oven's block entity type: the controller block's own name.
const COKE_ENTITY_TYPE: &str = "coke_oven";

/// The coke oven's item input slot: the run buffer the input hatch feeds.
const COKE_INPUT: usize = 0;

/// The coke oven's item output slot: the run buffer the output hatch drains.
const COKE_OUTPUT: usize = 1;

/// The same two slots as the item-slot API takes them.
const COKE_INPUT_SLOT: u32 = 0;
const COKE_OUTPUT_SLOT: u32 = 1;

/// The coke oven's slots in all.
const COKE_SLOTS: usize = COKE_OUTPUT + 1;

/// The bronze furnace's slots in all: one input and one output
/// (`registerMachineTiers(.., 1, 1, ..)` for the furnace, at every tier --
/// the bronze steam one and the electric LV one). The bronze macerator's
/// are the electric one's: one input and four outputs.
const FURNACE_SLOTS: usize = 2;

/// The electric mixer's slots in all: four item inputs and two item
/// outputs (`registerMachineTiers(.., 4, 2, 2, 2, ..)`), inputs first.
const MIXER_SLOTS: usize = MIXER_INPUT_SLOTS + MIXER_OUTPUT_SLOTS;

/// The mixer's fluid tanks in all: two inputs and two outputs of
/// 16,000 mB each (`ioBucketCapacity` 16), inputs first in the saved
/// `fluids` list, as upstream lists them.
const MIXER_TANKS: usize = MIXER_FIRST_OUTPUT_TANK * 2;

/// The compressor's slots in all: one item input and one item output
/// (`registerMachineTiers(.., 1, 1, 0, 0, ..)` for the compressor), at
/// every tier.
const COMPRESSOR_SLOTS: usize = 2;

/// The wiremill's slots in all: one item input and one item output
/// (`registerMachineTiers(.., 1, 1, 0, 0, ..)` for the wiremill), at
/// every tier.
const WIREMILL_SLOTS: usize = 2;

/// The cutting machine's slots in all: one item input and one item
/// output (`registerMachineTiers(.., 1, 1, 1, 0, ..)`), at every
/// tier; its one fluid input tank is declared separately.
const CUTTING_SLOTS: usize = 2;

/// The lubricant fluid id, declared in `register` and held in the
/// cutting machine's one fluid input tank.
const LUBRICANT: &str = "modern_industrialization:lubricant";

/// The packer's slots in all: three item inputs and one item output
/// (`registerMachineTiers(.., 3, 1, 0, 0, ..)` for the packer), at
/// every tier.
const PACKER_SLOTS: usize = 4;

/// The packer's first output slot, after its three inputs.
const PACKER_FIRST_OUTPUT: usize = 3;

/// The unpacker's slots in all: one item input and two item outputs
/// (`registerMachineTiers(.., 1, 2, 0, 0, ..)` for the unpacker), at
/// every tier.
const UNPACKER_SLOTS: usize = 3;

/// The unpacker's first output slot, after its one input.
const UNPACKER_FIRST_OUTPUT: usize = 1;

/// The polarizer's slots in all: two item inputs and one item output
/// (`registerMachineTiers(.., 2, 1, 0, 0, ..)` for the polarizer), at
/// its one tier, electric LV.
const POLARIZER_SLOTS: usize = 3;

/// The polarizer's first output slot, after its two inputs.
const POLARIZER_FIRST_OUTPUT: usize = 2;

/// The electrolyzer's slots in all: one item input and four item outputs
/// (`registerMachineTiers(.., 1, 4, 1, 4, ..)` for the electrolyzer), at
/// its one tier, electric LV.
const ELECTROLYZER_SLOTS: usize = ELECTROLYZER_INPUT_SLOTS + ELECTROLYZER_OUTPUT_SLOTS;

/// The centrifuge's slots in all: one item input and four item outputs
/// (`registerMachineTiers(.., 1, 4, 1, 4, ..)` for the centrifuge), at
/// its one tier, electric LV.
const CENTRIFUGE_SLOTS: usize = CENTRIFUGE_INPUT_SLOTS + CENTRIFUGE_OUTPUT_SLOTS;

/// The marker this port keeps in its first data slot — no menu shows it — meaning "the engine has
/// sized this entity's item slots". `data` is the one payload field nothing saves, so it is empty
/// on a fresh entity and after every reload, which is exactly when the slots have to be grown.
const SLOTS_READY: i32 = 1;

/// The mod: no settings of its own, so its state is the game's.
#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare the machine: its block entity type with the Part that answers for it, and the two
    /// capabilities the block exposes (its slots and its buffer).
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let block = r.block_key(MACERATOR_ID);
        let kind = r
            .block_entity_type(ENTITY_TYPE)
            .blocks(&[ENTITY_TYPE])
            .build();
        // The type is this mod's own and the Part is attached once, so neither refusal (a vanilla
        // type, or the same Part twice) can happen here.
        let _ = r.block_entity_part(&kind, Machine);
        r.block_container(
            &block,
            ModContainer {
                slots: SLOTS,
                faces: std::array::from_fn(|_| (0..SLOTS).collect()),
                inputs: vec![INPUT_SLOT],
                outputs: (FIRST_OUTPUT..SLOTS).collect(),
                ..Default::default()
            },
        );
        // Upstream's electric machine is insert-only (`EnergyComponent.buildInsertable`): any face
        // fills the buffer and nothing drains it through the capability.
        r.block_energy(
            &block,
            ModEnergyBuffer {
                capacity: CAPACITY_FE,
                max_insert: CAPACITY_FE,
                max_extract: 0,
                insert_faces: [true; 6],
                extract_faces: [false; 6],
            },
        );

        // The coke oven's controller: its own block entity type, the Part that answers for it,
        // the item slots its hatches would carry, and the buffer its steam is modelled as.
        let oven = r.block_key(COKE_OVEN_ID);
        let oven_kind = r
            .block_entity_type(COKE_ENTITY_TYPE)
            .blocks(&[COKE_ENTITY_TYPE])
            .build();
        let _ = r.block_entity_part(&oven_kind, CokeOvenPart);
        // The controller's two slots stay its internal run buffer, as slice 2
        // left them; the hatches are what the shell adds, and `pump_hatches`
        // feeds and drains these slots from them. Upstream has no controller
        // inventory at all, so the buttons are a recorded deviation (notes.md).
        r.block_container(
            &oven,
            ModContainer {
                slots: COKE_SLOTS,
                faces: std::array::from_fn(|_| (0..COKE_SLOTS).collect()),
                inputs: vec![COKE_INPUT],
                outputs: (COKE_OUTPUT..COKE_SLOTS).collect(),
                ..Default::default()
            },
        );
        // A steam machine stores steam, not FE: upstream's `SteamHelper.consumeSteamEu` takes one
        // millibucket of steam per EU, and the pin keeps no mod fluid in a block-entity tank, so
        // the same energy is stored as FE at the mod's own 1 EU = 10 FE.
        r.block_energy(
            &oven,
            ModEnergyBuffer {
                capacity: COKE_CAPACITY_FE,
                max_insert: COKE_CAPACITY_FE,
                max_extract: 0,
                insert_faces: [true; 6],
                extract_faces: [false; 6],
            },
        );

        // The steam pair (slice 5): the bronze macerator and the bronze furnace,
        // `SteamCraftingMachineBlockEntity`s at the bronze tier's fixed 2 EU/t.
        // Upstream's steam slot is a locked fluid input of two buckets
        // (`1000L * steamBuckets` mB of steam, 1 mB = 1 EU); the pin keeps no
        // mod fluid in a block-entity tank, so the same store is the FE buffer
        // at 1 EU = 10 FE, insert-only, as the coke oven's steam already is.
        // The macerator keeps the electric one's five slots (1 in, 4 out); the
        // furnace has one in and one out.
        for (id, slots, macerator) in [
            (BRONZE_MACERATOR_ID, SLOTS, true),
            (BRONZE_FURNACE_ID, FURNACE_SLOTS, false),
        ] {
            let path = id.strip_prefix("modern_industrialization:").unwrap_or(id);
            let block = r.block_key(id);
            let kind = r.block_entity_type(path).blocks(&[path]).build();
            let _ = r.block_entity_part(&kind, SteamPart { macerator, slots });
            r.block_container(
                &block,
                ModContainer {
                    slots,
                    faces: std::array::from_fn(|_| (0..slots).collect()),
                    inputs: vec![INPUT_SLOT],
                    outputs: (FIRST_OUTPUT..slots).collect(),
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: STEAM_CAPACITY_FE,
                    max_insert: STEAM_CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }

        // The electric mixer (slice 27): the LV electric machine with four
        // item inputs, two item outputs and two fluid inputs and outputs
        // of 16 buckets (`SingleBlockCraftingMachines` mixer row). Its
        // buffer is the LV tier's own, insert-only like the macerator's;
        // its tanks' contents live in the saved `fluids` list, which the
        // tick reads and the game's fluid capability fills.
        {
            let block = r.block_key(ELECTRIC_MIXER_ID);
            let kind = r
                .block_entity_type("electric_mixer")
                .blocks(&["electric_mixer"])
                .build();
            let _ = r.block_entity_part(&kind, MixerPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: MIXER_SLOTS,
                    faces: std::array::from_fn(|_| (0..MIXER_SLOTS).collect()),
                    inputs: (0..MIXER_INPUT_SLOTS).collect(),
                    outputs: (MIXER_INPUT_SLOTS..MIXER_SLOTS).collect(),
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![MIXER_TANK_MB; MIXER_TANKS];
            tanks.faces = std::array::from_fn(|_| (0..MIXER_TANKS).collect());
            tanks.inputs = (0..MIXER_FIRST_OUTPUT_TANK).collect();
            tanks.outputs = (MIXER_FIRST_OUTPUT_TANK..MIXER_TANKS).collect();
            r.block_fluids(&block, tanks);
        }

        // The steam mixers (slice 28): the mixer row's bronze and steel
        // tiers, `SteamCraftingMachineBlockEntity`s at their tiers' fixed
        // 2 / 4 EU/t over the same layout as the electric mixer. Upstream's
        // steam slot is a locked fluid input of two (bronze) or four
        // (steel) buckets ahead of the recipe fluid slots; the pin keeps
        // no mod fluid in a block-entity tank, so the same store is the
        // FE buffer at 1 EU = 10 FE, insert-only, as the steam pair's is
        // (slice 5). The recipe tanks stay the saved `fluids` store.
        for (id, tier) in [
            (BRONZE_MIXER_ID, SteamMixerTier::Bronze),
            (STEEL_MIXER_ID, SteamMixerTier::Steel),
        ] {
            let path = id.strip_prefix("modern_industrialization:").unwrap_or(id);
            let block = r.block_key(id);
            let kind = r.block_entity_type(path).blocks(&[path]).build();
            let _ = r.block_entity_part(&kind, SteamMixerPart { tier });
            r.block_container(
                &block,
                ModContainer {
                    slots: MIXER_SLOTS,
                    faces: std::array::from_fn(|_| (0..MIXER_SLOTS).collect()),
                    inputs: (0..MIXER_INPUT_SLOTS).collect(),
                    outputs: (MIXER_INPUT_SLOTS..MIXER_SLOTS).collect(),
                    ..Default::default()
                },
            );
            let capacity = tier.capacity_fe();
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity,
                    max_insert: capacity,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![MIXER_TANK_MB; MIXER_TANKS];
            tanks.faces = std::array::from_fn(|_| (0..MIXER_TANKS).collect());
            tanks.inputs = (0..MIXER_FIRST_OUTPUT_TANK).collect();
            tanks.outputs = (MIXER_FIRST_OUTPUT_TANK..MIXER_TANKS).collect();
            r.block_fluids(&block, tanks);
        }

        // The compressors (slice 29): the compressor row's three tiers --
        // one item input, one item output, no fluid slots. The electric
        // tier is the LV machine (32,000 FE buffer, insert-only); the
        // steam tiers carry the locked steam slot ahead of that layout,
        // modelled as FE at the tiers' capacities, as the steam pair's
        // and the steam mixers' are. No fluid tanks are declared: the
        // compressor's recipe type has none.
        {
            let block = r.block_key(ELECTRIC_COMPRESSOR_ID);
            let kind = r
                .block_entity_type("electric_compressor")
                .blocks(&["electric_compressor"])
                .build();
            let _ = r.block_entity_part(&kind, CompressorPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: COMPRESSOR_SLOTS,
                    faces: std::array::from_fn(|_| (0..COMPRESSOR_SLOTS).collect()),
                    inputs: vec![INPUT_SLOT],
                    outputs: (FIRST_OUTPUT..COMPRESSOR_SLOTS).collect(),
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }
        for (id, tier) in [
            (BRONZE_COMPRESSOR_ID, SteamCompressorTier::Bronze),
            (STEEL_COMPRESSOR_ID, SteamCompressorTier::Steel),
        ] {
            let path = id.strip_prefix("modern_industrialization:").unwrap_or(id);
            let block = r.block_key(id);
            let kind = r.block_entity_type(path).blocks(&[path]).build();
            let _ = r.block_entity_part(&kind, SteamCompressorPart { tier });
            r.block_container(
                &block,
                ModContainer {
                    slots: COMPRESSOR_SLOTS,
                    faces: std::array::from_fn(|_| (0..COMPRESSOR_SLOTS).collect()),
                    inputs: vec![INPUT_SLOT],
                    outputs: (FIRST_OUTPUT..COMPRESSOR_SLOTS).collect(),
                    ..Default::default()
                },
            );
            let capacity = tier.capacity_fe();
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity,
                    max_insert: capacity,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }

        // The wiremills (slice 31): the wiremill row's two tiers --
        // steel steam and electric -- one item input, one item output,
        // no fluid slots. The electric tier is the LV machine (32,000
        // FE buffer, insert-only); the steel tier carries the locked
        // four-bucket steam slot, modelled as FE at 40,000 FE, as the
        // steel steam compressors' is.
        {
            let block = r.block_key(ELECTRIC_WIREMILL_ID);
            let kind = r
                .block_entity_type("electric_wiremill")
                .blocks(&["electric_wiremill"])
                .build();
            let _ = r.block_entity_part(&kind, WiremillPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: WIREMILL_SLOTS,
                    faces: std::array::from_fn(|_| (0..WIREMILL_SLOTS).collect()),
                    inputs: vec![INPUT_SLOT],
                    outputs: (FIRST_OUTPUT..WIREMILL_SLOTS).collect(),
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }
        {
            let tier = SteamWiremillTier::Steel;
            let block = r.block_key(STEEL_WIREMILL_ID);
            let kind = r
                .block_entity_type("steel_wiremill")
                .blocks(&["steel_wiremill"])
                .build();
            let _ = r.block_entity_part(&kind, SteamWiremillPart { tier });
            r.block_container(
                &block,
                ModContainer {
                    slots: WIREMILL_SLOTS,
                    faces: std::array::from_fn(|_| (0..WIREMILL_SLOTS).collect()),
                    inputs: vec![INPUT_SLOT],
                    outputs: (FIRST_OUTPUT..WIREMILL_SLOTS).collect(),
                    ..Default::default()
                },
            );
            let capacity = tier.capacity_fe();
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity,
                    max_insert: capacity,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }

        // The cutting machines (slice 32): the cutting-machine row's
        // three tiers -- one item input, one item output, one fluid
        // input (lubricant), no fluid output. The electric tier is
        // the LV machine (32,000 FE buffer, insert-only); the steam
        // tiers carry their locked steam slots held as FE, as the
        // steam compressors' are. The lubricant fluid is declared
        // here (the SDK's `declare_fluid`, as actuallyadditions
        // declares its oils); every carried row draws 1 mB of it.
        {
            let _ = r.declare_fluid("lubricant");
        }
        {
            let block = r.block_key(ELECTRIC_CUTTING_MACHINE_ID);
            let kind = r
                .block_entity_type("electric_cutting_machine")
                .blocks(&["electric_cutting_machine"])
                .build();
            let _ = r.block_entity_part(&kind, CuttingPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: CUTTING_SLOTS,
                    faces: std::array::from_fn(|_| (0..CUTTING_SLOTS).collect()),
                    inputs: vec![INPUT_SLOT],
                    outputs: (FIRST_OUTPUT..CUTTING_SLOTS).collect(),
                    ..Default::default()
                },
            );
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![CUTTING_TANK_MB];
            tanks.faces = std::array::from_fn(|_| vec![0]);
            tanks.inputs = vec![0];
            tanks.outputs = vec![];
            r.block_fluids(&block, tanks);
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }
        for (id, tier) in [
            (BRONZE_CUTTING_MACHINE_ID, SteamCuttingTier::Bronze),
            (STEEL_CUTTING_MACHINE_ID, SteamCuttingTier::Steel),
        ] {
            let path = id.strip_prefix("modern_industrialization:").unwrap_or(id);
            let block = r.block_key(id);
            let kind = r.block_entity_type(path).blocks(&[path]).build();
            let _ = r.block_entity_part(&kind, SteamCuttingPart { tier });
            r.block_container(
                &block,
                ModContainer {
                    slots: CUTTING_SLOTS,
                    faces: std::array::from_fn(|_| (0..CUTTING_SLOTS).collect()),
                    inputs: vec![INPUT_SLOT],
                    outputs: (FIRST_OUTPUT..CUTTING_SLOTS).collect(),
                    ..Default::default()
                },
            );
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![CUTTING_TANK_MB];
            tanks.faces = std::array::from_fn(|_| vec![0]);
            tanks.inputs = vec![0];
            tanks.outputs = vec![];
            r.block_fluids(&block, tanks);
            let capacity = tier.capacity_fe();
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity,
                    max_insert: capacity,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }

        // The packers (slice 33): the packer row's two tiers -- steel
        // steam and electric (there is no bronze packer upstream) --
        // three item inputs, one item output, no fluid slots. The
        // electric tier is the LV machine (32,000 FE buffer,
        // insert-only); the steel tier carries the locked
        // four-bucket steam slot held as FE, as the steel steam
        // wiremills' is.
        {
            let block = r.block_key(ELECTRIC_PACKER_ID);
            let kind = r
                .block_entity_type("electric_packer")
                .blocks(&["electric_packer"])
                .build();
            let _ = r.block_entity_part(&kind, PackerPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: PACKER_SLOTS,
                    faces: std::array::from_fn(|_| (0..PACKER_SLOTS).collect()),
                    inputs: (INPUT_SLOT..PACKER_FIRST_OUTPUT).collect(),
                    outputs: vec![PACKER_FIRST_OUTPUT],
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }
        {
            let tier = SteamPackerTier::Steel;
            let block = r.block_key(STEEL_PACKER_ID);
            let kind = r
                .block_entity_type("steel_packer")
                .blocks(&["steel_packer"])
                .build();
            let _ = r.block_entity_part(&kind, SteamPackerPart { tier });
            r.block_container(
                &block,
                ModContainer {
                    slots: PACKER_SLOTS,
                    faces: std::array::from_fn(|_| (0..PACKER_SLOTS).collect()),
                    inputs: (INPUT_SLOT..PACKER_FIRST_OUTPUT).collect(),
                    outputs: vec![PACKER_FIRST_OUTPUT],
                    ..Default::default()
                },
            );
            let capacity = tier.capacity_fe();
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity,
                    max_insert: capacity,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }

        // The unpackers (slice 34): the unpacker row's two tiers --
        // steel steam and electric (there is no bronze unpacker
        // upstream) -- one item input, two item outputs, no fluid
        // slots. The electric tier is the LV machine (32,000 FE
        // buffer, insert-only); the steel tier carries the locked
        // four-bucket steam slot held as FE, as the steel steam
        // packers' is.
        {
            let block = r.block_key(ELECTRIC_UNPACKER_ID);
            let kind = r
                .block_entity_type("electric_unpacker")
                .blocks(&["electric_unpacker"])
                .build();
            let _ = r.block_entity_part(&kind, UnpackerPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: UNPACKER_SLOTS,
                    faces: std::array::from_fn(|_| (0..UNPACKER_SLOTS).collect()),
                    inputs: vec![INPUT_SLOT],
                    outputs: (UNPACKER_FIRST_OUTPUT..UNPACKER_SLOTS).collect(),
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }
        {
            let tier = SteamUnpackerTier::Steel;
            let block = r.block_key(STEEL_UNPACKER_ID);
            let kind = r
                .block_entity_type("steel_unpacker")
                .blocks(&["steel_unpacker"])
                .build();
            let _ = r.block_entity_part(&kind, SteamUnpackerPart { tier });
            r.block_container(
                &block,
                ModContainer {
                    slots: UNPACKER_SLOTS,
                    faces: std::array::from_fn(|_| (0..UNPACKER_SLOTS).collect()),
                    inputs: vec![INPUT_SLOT],
                    outputs: (UNPACKER_FIRST_OUTPUT..UNPACKER_SLOTS).collect(),
                    ..Default::default()
                },
            );
            let capacity = tier.capacity_fe();
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity,
                    max_insert: capacity,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }

        // The polarizer (slice 35): the polarizer row's one tier, electric
        // LV -- two item inputs, one item output, no fluid slots, the
        // 32,000 FE insert-only buffer.
        {
            let block = r.block_key(ELECTRIC_POLARIZER_ID);
            let kind = r
                .block_entity_type("electric_polarizer")
                .blocks(&["electric_polarizer"])
                .build();
            let _ = r.block_entity_part(&kind, PolarizerPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: POLARIZER_SLOTS,
                    faces: std::array::from_fn(|_| (0..POLARIZER_SLOTS).collect()),
                    inputs: (INPUT_SLOT..POLARIZER_FIRST_OUTPUT).collect(),
                    outputs: vec![POLARIZER_FIRST_OUTPUT],
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }

        // The electric furnace (slice 36): the furnace row's electric tier,
        // LV -- one item input, one item output, no fluid slots, the same
        // 32,000 FE insert-only buffer. Its table is the merged furnace one
        // (`furnace_table`): the jar's carried dust rows under the vanilla
        // smelting rows loaded at runtime, the table the bronze furnace runs.
        {
            let block = r.block_key(ELECTRIC_FURNACE_ID);
            let kind = r
                .block_entity_type("electric_furnace")
                .blocks(&["electric_furnace"])
                .build();
            let _ = r.block_entity_part(&kind, ElectricFurnacePart);
            r.block_container(
                &block,
                ModContainer {
                    slots: FURNACE_SLOTS,
                    faces: std::array::from_fn(|_| (0..FURNACE_SLOTS).collect()),
                    inputs: (0..FIRST_OUTPUT).collect(),
                    outputs: vec![FIRST_OUTPUT],
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
        }

        // The electrolyzer (slice 37): the electrolyzer row's one tier,
        // electric LV -- one item input, four item outputs, one fluid input
        // and four fluid outputs of 16,000 mB, the same 32,000 FE
        // insert-only buffer.
        {
            let block = r.block_key(ELECTROLYZER_ID);
            let kind = r
                .block_entity_type("electrolyzer")
                .blocks(&["electrolyzer"])
                .build();
            let _ = r.block_entity_part(&kind, ElectrolyzerPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: ELECTROLYZER_SLOTS,
                    faces: std::array::from_fn(|_| (0..ELECTROLYZER_SLOTS).collect()),
                    inputs: (0..ELECTROLYZER_INPUT_SLOTS).collect(),
                    outputs: (ELECTROLYZER_INPUT_SLOTS..ELECTROLYZER_SLOTS).collect(),
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![ELECTROLYZER_TANK_MB; ELECTROLYZER_TANKS];
            tanks.faces = std::array::from_fn(|_| (0..ELECTROLYZER_TANKS).collect());
            tanks.inputs = (0..ELECTROLYZER_FIRST_OUTPUT_TANK).collect();
            tanks.outputs = (ELECTROLYZER_FIRST_OUTPUT_TANK..ELECTROLYZER_TANKS).collect();
            r.block_fluids(&block, tanks);
        }

        // The centrifuge (slice 38): the centrifuge row's one tier,
        // electric LV -- one item input, four item outputs, one fluid input
        // and four fluid outputs of 16,000 mB, the same 32,000 FE
        // insert-only buffer.
        {
            let block = r.block_key(CENTRIFUGE_ID);
            let kind = r
                .block_entity_type("centrifuge")
                .blocks(&["centrifuge"])
                .build();
            let _ = r.block_entity_part(&kind, CentrifugePart);
            r.block_container(
                &block,
                ModContainer {
                    slots: CENTRIFUGE_SLOTS,
                    faces: std::array::from_fn(|_| (0..CENTRIFUGE_SLOTS).collect()),
                    inputs: (0..CENTRIFUGE_INPUT_SLOTS).collect(),
                    outputs: (CENTRIFUGE_INPUT_SLOTS..CENTRIFUGE_SLOTS).collect(),
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![CENTRIFUGE_TANK_MB; CENTRIFUGE_TANKS];
            tanks.faces = std::array::from_fn(|_| (0..CENTRIFUGE_TANKS).collect());
            tanks.inputs = (0..CENTRIFUGE_FIRST_OUTPUT_TANK).collect();
            tanks.outputs = (CENTRIFUGE_FIRST_OUTPUT_TANK..CENTRIFUGE_TANKS).collect();
            r.block_fluids(&block, tanks);
        }

        // The distillery (slice 39): the distillery row's one tier, electric
        // LV -- no item slots, one fluid input and one fluid output of
        // 16,000 mB, the same 32,000 FE insert-only buffer.
        {
            let block = r.block_key(DISTILLERY_ID);
            let kind = r
                .block_entity_type("distillery")
                .blocks(&["distillery"])
                .build();
            let _ = r.block_entity_part(&kind, DistilleryPart);
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![DISTILLERY_TANK_MB; DISTILLERY_TANKS];
            tanks.faces = std::array::from_fn(|_| (0..DISTILLERY_TANKS).collect());
            tanks.inputs = (0..DISTILLERY_FIRST_OUTPUT_TANK).collect();
            tanks.outputs = (DISTILLERY_FIRST_OUTPUT_TANK..DISTILLERY_TANKS).collect();
            r.block_fluids(&block, tanks);
        }

        // The chemical reactor (slice 40): the chemical reactor row's one
        // tier, electric LV -- three item inputs and three item outputs, three
        // fluid inputs and three fluid outputs of 24,000 mB, the same 32,000
        // FE insert-only buffer.
        {
            let block = r.block_key(CHEMICAL_REACTOR_ID);
            let kind = r
                .block_entity_type("chemical_reactor")
                .blocks(&["chemical_reactor"])
                .build();
            let _ = r.block_entity_part(&kind, ChemicalReactorPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: CHEMICAL_REACTOR_SLOTS,
                    faces: std::array::from_fn(|_| (0..CHEMICAL_REACTOR_SLOTS).collect()),
                    inputs: (0..CHEMICAL_REACTOR_INPUT_SLOTS).collect(),
                    outputs: (CHEMICAL_REACTOR_INPUT_SLOTS..CHEMICAL_REACTOR_SLOTS).collect(),
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![CHEMICAL_REACTOR_TANK_MB; CHEMICAL_REACTOR_TANKS];
            tanks.faces = std::array::from_fn(|_| (0..CHEMICAL_REACTOR_TANKS).collect());
            tanks.inputs = (0..CHEMICAL_REACTOR_FIRST_OUTPUT_TANK).collect();
            tanks.outputs = (CHEMICAL_REACTOR_FIRST_OUTPUT_TANK..CHEMICAL_REACTOR_TANKS).collect();
            r.block_fluids(&block, tanks);
        }

        // The assembler (slice 41): the assembler row's one tier, electric
        // LV -- nine item inputs and three item outputs, two fluid inputs and
        // no fluid outputs of 16,000 mB, the same 32,000 FE insert-only
        // buffer.
        {
            // The two rubber fluids the six cable rows name are declared here
            // (the SDK's `declare_fluid`, as lubricant in the cutting machine
            // and actuallyadditions declares its oils): the jar ships both
            // fluids, and slice 42 carries the tin/electrum/aluminum cable
            // rows that read them.
            let _ = r.declare_fluid("styrene_butadiene_rubber");
            let _ = r.declare_fluid("synthetic_rubber");
            let block = r.block_key(ASSEMBLER_ID);
            let kind = r
                .block_entity_type("assembler")
                .blocks(&["assembler"])
                .build();
            let _ = r.block_entity_part(&kind, AssemblerPart);
            r.block_container(
                &block,
                ModContainer {
                    slots: ASSEMBLER_SLOTS,
                    faces: std::array::from_fn(|_| (0..ASSEMBLER_SLOTS).collect()),
                    inputs: (0..ASSEMBLER_INPUT_SLOTS).collect(),
                    outputs: (ASSEMBLER_INPUT_SLOTS..ASSEMBLER_SLOTS).collect(),
                    ..Default::default()
                },
            );
            r.block_energy(
                &block,
                ModEnergyBuffer {
                    capacity: CAPACITY_FE,
                    max_insert: CAPACITY_FE,
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                },
            );
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![ASSEMBLER_TANK_MB; ASSEMBLER_TANKS];
            tanks.faces = std::array::from_fn(|_| (0..ASSEMBLER_TANKS).collect());
            tanks.inputs = (0..ASSEMBLER_TANKS).collect();
            r.block_fluids(&block, tanks);
        }

        // The four bronze hatches: each is a block a shell position may hold, with
        // one item slot or one 4,000 mB tank (`MultiblockHatches.BRONZE_ITEM` /
        // `BRONZE_FLUID`). The hatch block entity ticks only to materialise its
        // storage once (the `Changed` trap slice 1 records), and the controller's
        // `level_tick_post` pump moves items between it and the run.
        for kind in HatchKind::ALL {
            let id = kind.block();
            let path = id.strip_prefix("modern_industrialization:").unwrap_or(id);
            let hatch = r.block_key(id);
            let hatch_kind = r.block_entity_type(path).blocks(&[path]).build();
            let _ = r.block_entity_part(
                &hatch_kind,
                HatchPart {
                    items: kind.is_item(),
                },
            );
            if kind.is_item() {
                r.block_container(
                    &hatch,
                    ModContainer {
                        slots: 1,
                        faces: std::array::from_fn(|_| vec![0]),
                        inputs: if kind.is_input() { vec![0] } else { Vec::new() },
                        outputs: if kind.is_input() { Vec::new() } else { vec![0] },
                        menu: None,
                    },
                );
            } else {
                // Upstream's fluid hatch holds four buckets; the pin keeps a mod
                // fluid's amount in the saved `fluids`, which the harness cannot
                // fill (recorded in `notes.md`), so the tank is declared and the
                // coke oven's recipes take no fluid input.
                let mut tanks = ModFluidTanks::default();
                tanks.tanks = vec![BRONZE_FLUID_HATCH_CAPACITY];
                tanks.faces = std::array::from_fn(|_| vec![0]);
                tanks.inputs = if kind.is_input() { vec![0] } else { Vec::new() };
                tanks.outputs = if kind.is_input() { Vec::new() } else { vec![0] };
                r.block_fluids(&hatch, tanks);
            }
        }

        // The energy hatch family: ten blocks, one per cable tier and direction, each
        // with its tier's buffer (upstream's `EnergyHatch`: `30 * 20 * tier.eu` EU).
        // An input hatch is fillable through its capability and not drainable
        // (`insertable`), an output hatch the other way round (`extractable`); the
        // controller's pump moves the energy through the block entity's saved `energy`
        // key, which is the same store the capability reads.
        for kind in HatchKind::ENERGY {
            let id = kind.block();
            let path = id.strip_prefix("modern_industrialization:").unwrap_or(id);
            let hatch = r.block_key(id);
            let hatch_kind = r.block_entity_type(path).blocks(&[path]).build();
            let _ = r.block_entity_part(&hatch_kind, EnergyHatchPart);
            let capacity = kind.capacity_fe();
            let (max_insert, max_extract, insert_faces, extract_faces) = if kind.is_input() {
                (capacity, 0, [true; 6], [false; 6])
            } else {
                (0, capacity, [false; 6], [true; 6])
            };
            r.block_energy(
                &hatch,
                ModEnergyBuffer {
                    capacity,
                    max_insert,
                    max_extract,
                    insert_faces,
                    extract_faces,
                },
            );
        }

        // The coke oven's recipe kind, readable by another mod: the two files
        // under `data/modern_industrialization/recipe/coke_oven/` load against
        // this type, and `Host::recipes_of_type` gives their ids and JSON to any
        // mod that asks (the add-on's `PyrolyseOvenRecipeType` proxies it).
        r.register_recipe_type(COKE_RECIPE_KIND);
        r.register_raw_recipe_serializer(COKE_RECIPE_KIND, COKE_RECIPE_KIND);
    }

    /// `/modern_industrialization info|energy|efficiency`: the readout and the harness controls.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new(
            "modern_industrialization info <pos:block_pos>",
        ));
        event.commands.push(Command::op(
            "modern_industrialization energy <amount:integer> <pos:block_pos>",
            2,
        ));
        event.commands.push(Command::op(
            "modern_industrialization efficiency <amount:integer> <pos:block_pos>",
            2,
        ));
        // The mixer's water tank, filled by the harness control (a pipe or
        // a bucket through the fluid capability fills the same store in
        // play; the harness has no fluid path of its own).
        event.commands.push(Command::op(
            "modern_industrialization fluid <amount:integer> <pos:block_pos> [tank:integer] [fluid:id]",
            2,
        ));
        // The harness recipe lock: upstream's GUI `lockRecipe`, which the pin
        // has no menu for. It pins one assembler row so overlapping rows
        // (the dyed item pipes) can run.
        event.commands.push(Command::op(
            "modern_industrialization lock <recipe:id> <pos:block_pos>",
            2,
        ));
        // The mod-readable recipe kind, and the matcher's 3×3×4 harness check:
        // read-only additions (upstream has neither), recorded in `notes.md`.
        event
            .commands
            .push(Command::new("modern_industrialization recipes"));
        event.commands.push(Command::new(
            "modern_industrialization shape <pos:block_pos>",
        ));
    }

    /// `/modern_industrialization` command bodies and the shape match (upstream's executor;
    /// NeoForge's `CommandEvent` only watches, the tree node runs).
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let literals = &event.command.literals;
        if literals.first().map(String::as_str) != Some("modern_industrialization") {
            return Flow::Continue;
        }
        match literals.get(1).map(String::as_str) {
            Some("info") => {
                report(host, event.command);
                Flow::Cancel
            }
            Some("energy") => {
                set(host, event.command, Alter::Energy);
                Flow::Cancel
            }
            Some("efficiency") => {
                set(host, event.command, Alter::Efficiency);
                Flow::Cancel
            }
            Some("fluid") => {
                set_fluid(host, event.command);
                Flow::Cancel
            }
            Some("lock") => {
                lock_recipe(host, event.command);
                Flow::Cancel
            }
            Some("recipes") => {
                list_recipes(host);
                Flow::Cancel
            }
            Some("shape") => {
                match_shape(host, event.command);
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    /// A block the authoritative server wrote: if it is a shell member or a coke oven
    /// controller, re-match the controller that position belongs to and queue the answer.
    ///
    /// Upstream rematches its `ShapeMatcher` on block updates for the same reason: the shell
    /// is cheap to check and the world is not to poll. This hook is read-only (a
    /// [`LevelHost`]), so the answer is written in [`Hooks::level_tick_post`], which has the
    /// writer; a block-entity tick cannot do it at all, because its event carries no level.
    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        let Some(old) = level.state_block(event.old) else {
            return;
        };
        let Some(new) = level.state_block(event.new) else {
            return;
        };
        if !shell_relevant(old, new) {
            return;
        }
        let dimension = event.dimension.key().id();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        // A change can only affect a controller whose shape contains (or is) that position.
        // `(0, 0, 0)` covers "the controller itself was just placed on a waiting shell".
        for offset in COKE_OVEN_SHELL
            .iter()
            .map(|member| member.offset)
            .chain(std::iter::once([0, 0, 0]))
        {
            let controller = [pos[0] - offset[0], pos[1] - offset[1], pos[2] - offset[2]];
            if level_block(level, controller) != Some(COKE_OVEN_ID) {
                continue;
            }
            let matched = match_shell(&LevelShell { level }, controller, COKE_OVEN_SHELL);
            queue_match(dimension, controller, matched);
        }
    }

    /// The end of a level's tick: write the queued shape matches into the controllers' saved
    /// data, which is where the tick and the readout read `formed` from.
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let Some(dimension) = event.level.dimension().id(&*host) else {
            return;
        };
        let pending = take_matches(&dimension);
        for entry in pending {
            let Some(entity) = host.block_entity(event.level, entry.pos) else {
                // The block entity may not exist yet on the tick the controller was placed;
                // try once more on the next tick, then give up rather than keep the queue.
                if entry.retries > 0 {
                    queue_retry(entry);
                }
                continue;
            };
            let (kind, nbt) = {
                let base: &dyn Host = &*host;
                (
                    entity.kind(base).map(|kind| kind.id(base)),
                    entity.data(base),
                )
            };
            if kind.as_deref() != Some(COKE_OVEN_ID) {
                continue;
            }
            let Some(nbt) = nbt else {
                if entry.retries > 0 {
                    queue_retry(entry);
                }
                continue;
            };
            // `hatchKinds` is the per-position `Option<HatchKind>` the match
            // resolved: the controller's pump reads it in the block-entity tick,
            // which has no level to read the shell from.
            let codes = hatch_codes(&entry.hatches);
            let saved = match nbt.get(&"hatchKinds".into()) {
                Some(Tag::IntArray(values)) => values.clone(),
                _ => Vec::new(),
            };
            if be_int(&nbt, "formed") != i32::from(entry.formed)
                || be_int(&nbt, "shellMissing") != i32::from(entry.missing)
                || saved != codes
            {
                let mut patch = Compound::new();
                patch.insert("formed".into(), Tag::Int(i32::from(entry.formed)));
                patch.insert("shellMissing".into(), Tag::Int(i32::from(entry.missing)));
                patch.insert("hatchKinds".into(), Tag::IntArray(codes));
                let _ = entity.merge_data(host, patch);
            }
            set_formed(&dimension, entry.pos, entry.formed);
        }
        // Every formed controller pumps its hatches once a tick: the crafter's
        // input and output slots are internal, and the shell's hatches are the
        // inventory a hopper, a pipe or a player reaches.
        for pos in formed_in(&dimension) {
            if !pump_hatches(host, event.level, pos) {
                set_formed(&dimension, pos, false);
            }
        }
    }
}

/// The macerator's block entity Part: the data a fresh machine starts with, that it ticks, and one
/// tick of `CrafterComponent`.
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

    /// The macerator ticks on the server (`EntityBlock.getTicker`). Asked for each of the block's
    /// states when a world opens.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the machine: start a run if the buffer can pay for it, feed it, finish it into
    /// the output slots, and move the overclock ticks.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        if fields.items.len() < SLOTS {
            fields.items.resize(SLOTS, None);
        }
        // The engine sizes a mod block entity's own `items` to the declared container only on a
        // tick that answers `Changed`: `BlockEntityTickReply::Unchanged` discards the payload, and
        // a fresh or reloaded entity starts with an empty `items` (the save keeps only the
        // occupied slots). So the first tick of each has to write back, or the machine exposes no
        // slots at all and nothing can ever be inserted into it. `data` is the one payload field
        // nothing saves, so an empty `data` is exactly "this entity has not been materialised in
        // this session yet"; the tick sets it and lets the write-back happen once.
        let slots_ready = !fields.data.is_empty();
        if !slots_ready {
            fields.data = vec![SLOTS_READY];
        }
        let before = macerator_state(&fields.nbt);
        let mut state = before;
        // The tick event carries no level, so the roll is seeded from the machine's position and
        // the buffer it holds: every carried recipe is certain, and this only decides a future
        // chance output (`ThreadLocalRandom` upstream).
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: INPUT_SLOT + 1,
                first_output: FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store(&mut fields.nbt, &state);
        } else if slots_ready {
            // Nothing ran and nothing moved, and the slots are already there: no chunk dirty, no
            // comparator update, and the original payload is kept
            // (`BlockEntityTickReply::Unchanged`).
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The coke oven's block entity Part: the controller's saved data, its tick, and the item slots
/// its hatches would carry.
///
/// The `formed` flag is not written here: it is the shape match's answer, written by
/// [`Hooks::level_tick_post`] because a block-entity tick has no level to read the shell from.
/// The tick reads it and pauses the run while it is false, which is upstream's `NOT_MATCHED`.
struct CokeOvenPart;

#[mod_api::horizon_part]
impl BlockPart for CokeOvenPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CokeOvenPart {
    /// A fresh controller: empty, unformed, and `missing` unknown until the first match.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The controller ticks on the server, so an unformed oven can still be seen to be idle.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// A loaded controller that saved `formed` rejoins the pump list: a world
    /// reload fires no `block_changed`, so without this the hatches of an oven
    /// that was already built would stop moving items after a restart.
    fn block_entity_on_load(&self, host: HostSide<'_>, event: &mut BlockEntityOnLoadEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let base: &dyn Host = &*host;
        let (Some(level), Some(pos), Some(nbt)) = (
            event.entity.level(base),
            event.entity.position(base),
            event.entity.data(base),
        ) else {
            return;
        };
        let Some(dimension) = level.dimension().id(base) else {
            return;
        };
        if be_int(&nbt, "formed") != 0 {
            set_formed(&dimension, pos, true);
        }
    }

    /// One tick of the oven: the same `CrafterComponent` step as the macerator's, at the steam
    /// tier's fixed 2 EU/t, and only while the shell matches.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        // The same first-tick write-back the macerator needs (see `Machine::block_entity_tick`):
        // the engine only sizes a mod block entity's own `items` on a tick that answers
        // `Changed`, and `Unchanged` discards the payload. `data` is the one payload field
        // nothing saves, so it is empty exactly on a fresh or reloaded entity; the length check
        // beside it also catches a reload that shrank the vector again (the shape match writes
        // `formed` with `merge_data`, which reloads the entity).
        let fresh = !fields.data.is_empty() && fields.items.len() >= COKE_SLOTS;
        if !fresh {
            fields.items.resize(COKE_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = oven_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: COKE_INPUT,
                inputs_end: COKE_INPUT + 1,
                first_output: COKE_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_oven(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// A steam machine's block entity Part (slice 5): the bronze macerator or the
/// bronze furnace, one `SteamCraftingMachineBlockEntity` tick each at the
/// bronze tier's 2 EU/t over its own table. `slots` is the container's size
/// (five for the macerator, two for the furnace); the slot layout is the same
/// in both -- slot 0 in, the rest out.
struct SteamPart {
    /// Whether this is the bronze macerator (`true`) or the furnace (`false`).
    macerator: bool,
    /// How many item slots the container declares.
    slots: usize,
}

#[mod_api::horizon_part]
impl BlockPart for SteamPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SteamPart {
    /// A fresh steam machine starts empty, as its `MachineInventoryComponent`
    /// and steam slot do.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The machine ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the steam machine: start a run if the steam slot can pay
    /// for it, feed it 2 EU a tick, finish it into the output slots. The
    /// first-tick write-back grows the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= self.slots;
        if !fresh {
            fields.items.resize(self.slots, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = steam_state(&fields.nbt, self.macerator, host);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        // The furnace ticks over the merged table: carried MI dust rows
        // plus the smelting rows loaded from the player's game data.
        let table: &'static [MachineRecipe] = if self.macerator {
            RECIPES
        } else {
            furnace_table(host)
        };
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: INPUT_SLOT + 1,
                first_output: FIRST_OUTPUT,
            };
            state.tick(table, &mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_steam(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electric mixer's block entity Part (slice 27): the macerator's
/// tick over the mixer table, four item inputs and two outputs, and
/// the fluid inputs taken from the saved `fluids` list at the start
/// of a run (`black_dye.json`'s 50 mB of water is the carried case).
struct MixerPart;

#[mod_api::horizon_part]
impl BlockPart for MixerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for MixerPart {
    /// A fresh mixer starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The mixer ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the mixer: start a run if the buffer can pay for
    /// it and every input is present, take the inputs, feed the run,
    /// finish it into the output slots. The first-tick write-back
    /// grows the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= MIXER_SLOTS;
        if !fresh {
            fields.items.resize(MIXER_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = mixer_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: 0,
                inputs_end: MIXER_INPUT_SLOTS,
                first_output: MIXER_INPUT_SLOTS,
            };
            let mut fluids = FluidsView {
                nbt: &mut fields.nbt,
            };
            state.tick(&mut slots, &mut fluids, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_mixer(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// A steam mixer's block entity Part (slice 28): the mixer tick over
/// the mixer table at the tier's fixed rate, four item inputs and two
/// outputs, fed from the tier's steam slot (held as FE) instead of an
/// LV buffer, with the recipe fluid inputs taken from the saved
/// `fluids` list at the start of a run, as the electric mixer's are.
struct SteamMixerPart {
    /// The mixer's tier: its fixed rate and steam slot size.
    tier: SteamMixerTier,
}

#[mod_api::horizon_part]
impl BlockPart for SteamMixerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SteamMixerPart {
    /// A fresh steam mixer starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The steam mixer ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the steam mixer: start a run if the steam slot can
    /// pay for it and every input is present, take the inputs, feed
    /// the run at the tier's rate, finish it into the output slots.
    /// The first-tick write-back grows the slots as `MixerPart`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= MIXER_SLOTS;
        if !fresh {
            fields.items.resize(MIXER_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = steam_mixer_state(&fields.nbt, self.tier);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: 0,
                inputs_end: MIXER_INPUT_SLOTS,
                first_output: MIXER_INPUT_SLOTS,
            };
            let mut fluids = FluidsView {
                nbt: &mut fields.nbt,
            };
            state.tick(&mut slots, &mut fluids, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_steam_mixer(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electric compressor's block entity Part (slice 29): the
/// macerator's LV tick over the compressor table, one item input and
/// one item output.
struct CompressorPart;

#[mod_api::horizon_part]
impl BlockPart for CompressorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CompressorPart {
    /// A fresh compressor starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The compressor ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the compressor: start a run if the buffer can pay
    /// for it, take the input, feed the run, finish it into the one
    /// output slot. The first-tick write-back grows the slots as
    /// `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= COMPRESSOR_SLOTS;
        if !fresh {
            fields.items.resize(COMPRESSOR_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = compressor_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: INPUT_SLOT + 1,
                first_output: FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_compressor(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// A steam compressor's block entity Part (slice 29): the compressor
/// tick over the compressor table at the tier's fixed rate, one item
/// input and one item output, fed from the tier's steam slot (held as
/// FE) instead of an LV buffer.
struct SteamCompressorPart {
    /// The compressor's tier: its fixed rate and steam slot size.
    tier: SteamCompressorTier,
}

#[mod_api::horizon_part]
impl BlockPart for SteamCompressorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SteamCompressorPart {
    /// A fresh steam compressor starts empty, as its inventory
    /// component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The steam compressor ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the steam compressor: start a run if the steam
    /// slot can pay for it, take the input, feed the run at the
    /// tier's rate, finish it into the one output slot. The
    /// first-tick write-back grows the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= COMPRESSOR_SLOTS;
        if !fresh {
            fields.items.resize(COMPRESSOR_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = steam_compressor_state(&fields.nbt, self.tier);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: INPUT_SLOT + 1,
                first_output: FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_steam_compressor(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electric wiremill's block entity Part (slice 29): the
/// macerator's LV tick over the wiremill table, one item input and
/// one item output.
struct WiremillPart;

#[mod_api::horizon_part]
impl BlockPart for WiremillPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for WiremillPart {
    /// A fresh wiremill starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The wiremill ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the wiremill: start a run if the buffer can pay
    /// for it, take the input, feed the run, finish it into the one
    /// output slot. The first-tick write-back grows the slots as
    /// `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= WIREMILL_SLOTS;
        if !fresh {
            fields.items.resize(WIREMILL_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = wiremill_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: INPUT_SLOT + 1,
                first_output: FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_wiremill(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// A steam wiremill's block entity Part (slice 29): the wiremill
/// tick over the wiremill table at the tier's fixed rate, one item
/// input and one item output, fed from the tier's steam slot (held as
/// FE) instead of an LV buffer.
struct SteamWiremillPart {
    /// The wiremill's tier: its fixed rate and steam slot size.
    tier: SteamWiremillTier,
}

#[mod_api::horizon_part]
impl BlockPart for SteamWiremillPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SteamWiremillPart {
    /// A fresh steam wiremill starts empty, as its inventory
    /// component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The steam wiremill ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the steam wiremill: start a run if the steam
    /// slot can pay for it, take the input, feed the run at the
    /// tier's rate, finish it into the one output slot. The
    /// first-tick write-back grows the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= WIREMILL_SLOTS;
        if !fresh {
            fields.items.resize(WIREMILL_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = steam_wiremill_state(&fields.nbt, self.tier);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: INPUT_SLOT + 1,
                first_output: FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_steam_wiremill(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electric packer's block entity Part (slice 29): the
/// macerator's LV tick over the packer table, one item input and
/// one item output.
struct PackerPart;

#[mod_api::horizon_part]
impl BlockPart for PackerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for PackerPart {
    /// A fresh packer starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The packer ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the packer: start a run if the buffer can pay
    /// for it, take the input, feed the run, finish it into the one
    /// output slot. The first-tick write-back grows the slots as
    /// `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= PACKER_SLOTS;
        if !fresh {
            fields.items.resize(PACKER_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = packer_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: PACKER_FIRST_OUTPUT,
                first_output: PACKER_FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_packer(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// A steam packer's block entity Part (slice 29): the packer
/// tick over the packer table at the tier's fixed rate, one item
/// input and one item output, fed from the tier's steam slot (held as
/// FE) instead of an LV buffer.
struct SteamPackerPart {
    /// The packer's tier: its fixed rate and steam slot size.
    tier: SteamPackerTier,
}

#[mod_api::horizon_part]
impl BlockPart for SteamPackerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SteamPackerPart {
    /// A fresh steam packer starts empty, as its inventory
    /// component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The steam packer ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the steam packer: start a run if the steam
    /// slot can pay for it, take the input, feed the run at the
    /// tier's rate, finish it into the one output slot. The
    /// first-tick write-back grows the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= PACKER_SLOTS;
        if !fresh {
            fields.items.resize(PACKER_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = steam_packer_state(&fields.nbt, self.tier);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: PACKER_FIRST_OUTPUT,
                first_output: PACKER_FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_steam_packer(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electric unpacker's block entity Part (slice 34): the
/// macerator's LV tick over the unpacker table, one item input and
/// two item outputs.
struct UnpackerPart;

#[mod_api::horizon_part]
impl BlockPart for UnpackerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for UnpackerPart {
    /// A fresh unpacker starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The unpacker ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the unpacker: start a run if the buffer can pay
    /// for it, take the input, feed the run, finish it into the two
    /// output slots. The first-tick write-back grows the slots as
    /// `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= UNPACKER_SLOTS;
        if !fresh {
            fields.items.resize(UNPACKER_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = unpacker_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: UNPACKER_FIRST_OUTPUT,
                first_output: UNPACKER_FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_unpacker(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// A steam unpacker's block entity Part (slice 34): the unpacker
/// tick over the unpacker table at the tier's fixed rate, one item
/// input and two item outputs, fed from the tier's steam slot (held
/// as FE) instead of an LV buffer.
struct SteamUnpackerPart {
    /// The unpacker's tier: its fixed rate and steam slot size.
    tier: SteamUnpackerTier,
}

#[mod_api::horizon_part]
impl BlockPart for SteamUnpackerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SteamUnpackerPart {
    /// A fresh steam unpacker starts empty, as its inventory
    /// component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The steam unpacker ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the steam unpacker: start a run if the steam
    /// slot can pay for it, take the input, feed the run at the
    /// tier's rate, finish it into the two output slots. The
    /// first-tick write-back grows the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= UNPACKER_SLOTS;
        if !fresh {
            fields.items.resize(UNPACKER_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = steam_unpacker_state(&fields.nbt, self.tier);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: UNPACKER_FIRST_OUTPUT,
                first_output: UNPACKER_FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_steam_unpacker(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electric polarizer's block entity Part (slice 35): the
/// macerator's LV tick over the polarizer table, two item inputs and
/// one item output.
struct PolarizerPart;

#[mod_api::horizon_part]
impl BlockPart for PolarizerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for PolarizerPart {
    /// A fresh polarizer starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The polarizer ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the polarizer: start a run if the buffer can pay
    /// for it, take the inputs, feed the run, finish it into the one
    /// output slot. The first-tick write-back grows the slots as
    /// `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= POLARIZER_SLOTS;
        if !fresh {
            fields.items.resize(POLARIZER_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = polarizer_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: POLARIZER_FIRST_OUTPUT,
                first_output: POLARIZER_FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_polarizer(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electric furnace's block entity Part (slice 36): the macerator's LV
/// tick over the merged furnace table, one item input and one item output.
struct ElectricFurnacePart;

#[mod_api::horizon_part]
impl BlockPart for ElectricFurnacePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ElectricFurnacePart {
    /// A fresh electric furnace starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The electric furnace ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the electric furnace: start a run if the buffer can pay
    /// for it over the merged furnace table, take the input, feed the run,
    /// finish it into the output slot. The first-tick write-back grows the
    /// slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= FURNACE_SLOTS;
        if !fresh {
            fields.items.resize(FURNACE_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let table = furnace_table(host);
        let before = electric_furnace_state(&fields.nbt, table);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: FIRST_OUTPUT,
                first_output: FIRST_OUTPUT,
            };
            state.tick(table, &mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_electric_furnace(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electrolyzer's block entity Part (slice 37): the macerator's LV
/// tick over the electrolyzer table, one item input and four item outputs,
/// one fluid input and four fluid output tanks.
struct ElectrolyzerPart;

#[mod_api::horizon_part]
impl BlockPart for ElectrolyzerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ElectrolyzerPart {
    /// A fresh electrolyzer starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The electrolyzer ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the electrolyzer: start a run if the buffer can pay for
    /// it and every input is present, take the inputs, feed the run, finish
    /// it into the output slots and tanks. The first-tick write-back grows
    /// the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= ELECTROLYZER_SLOTS;
        if !fresh {
            fields.items.resize(ELECTROLYZER_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = electrolyzer_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: 0,
                inputs_end: ELECTROLYZER_INPUT_SLOTS,
                first_output: ELECTROLYZER_INPUT_SLOTS,
            };
            let mut fluids = ElectrolyzerFluids {
                nbt: &mut fields.nbt,
            };
            state.tick(&mut slots, &mut fluids, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_electrolyzer(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The centrifuge's block entity Part (slice 38): the macerator's LV
/// tick over the centrifuge table, one item input and four item outputs,
/// one fluid input and four fluid output tanks.
struct CentrifugePart;

#[mod_api::horizon_part]
impl BlockPart for CentrifugePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CentrifugePart {
    /// A fresh centrifuge starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The centrifuge ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the centrifuge: start a run if the buffer can pay for
    /// it and every input is present, take the inputs, feed the run, finish
    /// it into the output slots and tanks. The first-tick write-back grows
    /// the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= CENTRIFUGE_SLOTS;
        if !fresh {
            fields.items.resize(CENTRIFUGE_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = centrifuge_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: 0,
                inputs_end: CENTRIFUGE_INPUT_SLOTS,
                first_output: CENTRIFUGE_INPUT_SLOTS,
            };
            let mut fluids = CentrifugeFluids {
                nbt: &mut fields.nbt,
            };
            state.tick(&mut slots, &mut fluids, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_centrifuge(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The distillery's block entity Part (slice 39): the macerator's LV
/// tick over the distillery table, no item slots, one fluid input and
/// one fluid output tank.
struct DistilleryPart;

#[mod_api::horizon_part]
impl BlockPart for DistilleryPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for DistilleryPart {
    /// A fresh distillery starts empty, as its component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The distillery ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the distillery: start a run if the buffer can pay for
    /// it and the fluid input is present, take the input, feed the run,
    /// finish it into the fluid output tank.
    fn block_entity_tick(&self, _host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let before = distillery_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut fluids = DistilleryFluids {
                nbt: &mut fields.nbt,
            };
            state.tick(&mut fluids, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_distillery(&mut fields.nbt, &state);
        }
    }
}

/// The chemical reactor's block entity Part (slice 40): the macerator's LV
/// tick over the chemical reactor table, three item inputs and three item
/// outputs, three fluid inputs and three fluid output tanks.
struct ChemicalReactorPart;

#[mod_api::horizon_part]
impl BlockPart for ChemicalReactorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChemicalReactorPart {
    /// A fresh chemical reactor starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The chemical reactor ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the chemical reactor: start a run if the buffer can pay
    /// for it and every input is present, take the inputs, feed the run,
    /// finish it into the output slots and tanks. The first-tick write-back
    /// grows the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= CHEMICAL_REACTOR_SLOTS;
        if !fresh {
            fields.items.resize(CHEMICAL_REACTOR_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = chemical_reactor_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: 0,
                inputs_end: CHEMICAL_REACTOR_INPUT_SLOTS,
                first_output: CHEMICAL_REACTOR_INPUT_SLOTS,
            };
            let mut fluids = ChemicalReactorFluids {
                nbt: &mut fields.nbt,
            };
            state.tick(&mut slots, &mut fluids, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_chemical_reactor(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The assembler's block entity Part (slice 41): the chemical reactor's
/// LV tick over the assembler table, nine item inputs and three item
/// outputs, two fluid input tanks and no fluid outputs.
struct AssemblerPart;

#[mod_api::horizon_part]
impl BlockPart for AssemblerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AssemblerPart {
    /// A fresh assembler starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The assembler ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the assembler: start a run if the buffer can pay
    /// for it and every input is present, take the inputs, feed the run,
    /// finish it into the output slots. The first-tick write-back grows
    /// the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= ASSEMBLER_SLOTS;
        if !fresh {
            fields.items.resize(ASSEMBLER_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = assembler_state(&fields.nbt);
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: 0,
                inputs_end: ASSEMBLER_INPUT_SLOTS,
                first_output: ASSEMBLER_INPUT_SLOTS,
            };
            let mut fluids = AssemblerFluids {
                nbt: &mut fields.nbt,
            };
            state.tick(&mut slots, &mut fluids, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_assembler(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The electric cutting's block entity Part (slice 29): the
/// macerator's LV tick over the cutting table, one item input and
/// one item output.
struct CuttingPart;

#[mod_api::horizon_part]
impl BlockPart for CuttingPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CuttingPart {
    /// A fresh cutting starts empty, as its inventory component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The cutting ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the cutting: start a run if the buffer can pay
    /// for it, take the input, feed the run, finish it into the one
    /// output slot. The first-tick write-back grows the slots as
    /// `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= CUTTING_SLOTS;
        if !fresh {
            fields.items.resize(CUTTING_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = cutting_state(&fields.nbt, lubricant_mb_of(&fields.nbt));
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: INPUT_SLOT + 1,
                first_output: FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_cutting(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// A steam cutting's block entity Part (slice 29): the cutting
/// tick over the cutting table at the tier's fixed rate, one item
/// input and one item output, fed from the tier's steam slot (held as
/// FE) instead of an LV buffer.
struct SteamCuttingPart {
    /// The cutting's tier: its fixed rate and steam slot size.
    tier: SteamCuttingTier,
}

#[mod_api::horizon_part]
impl BlockPart for SteamCuttingPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SteamCuttingPart {
    /// A fresh steam cutting starts empty, as its inventory
    /// component does.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The steam cutting ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One tick of the steam cutting: start a run if the steam
    /// slot can pay for it, take the input, feed the run at the
    /// tier's rate, finish it into the one output slot. The
    /// first-tick write-back grows the slots as `Machine`'s does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let fields = &mut *event.entity;
        let fresh = !fields.data.is_empty() && fields.items.len() >= CUTTING_SLOTS;
        if !fresh {
            fields.items.resize(CUTTING_SLOTS, None);
            fields.data = vec![SLOTS_READY];
        }
        let before = steam_cutting_state(&fields.nbt, self.tier, lubricant_mb_of(&fields.nbt));
        let mut state = before;
        let mut seed = roll_seed(pos, before.energy);
        let mut roll = || next_roll(&mut seed);
        let tick = {
            let mut slots = SlotsView {
                host,
                items: &mut fields.items,
                first_input: INPUT_SLOT,
                inputs_end: INPUT_SLOT + 1,
                first_output: FIRST_OUTPUT,
            };
            state.tick(&mut slots, &mut roll)
        };
        if tick.active || tick.crafted.is_some() || state != before {
            store_steam_cutting(&mut fields.nbt, &state);
        } else if fresh {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// A bronze hatch's block entity Part. It runs no behaviour of its own: it ticks
/// only so its storage is materialised once (`items` for an item hatch, the
/// saved `fluids` for a fluid one), which the engine does on a tick that answers
/// `Changed` (slice 1's trap). The controller's pump does the transfer.
struct HatchPart {
    /// Whether this hatch has an item slot (the item hatches) or a fluid tank.
    items: bool,
}

#[mod_api::horizon_part]
impl BlockPart for HatchPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for HatchPart {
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
        let fields = &mut *event.entity;
        if fields.data.is_empty() {
            fields.data = vec![SLOTS_READY];
            if self.items && fields.items.is_empty() {
                fields.items.resize(1, None);
            }
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// An energy hatch's block entity Part. It has no storage of its own to materialise:
/// its buffer is the saved `energy` key the declared capability reads and writes, so
/// the Part only answers the initial empty compound. The transfer belongs to the
/// controller's pump, as upstream's `appendEnergyInputs` hands the hatch's component
/// to the multiblock.
struct EnergyHatchPart;

#[mod_api::horizon_part]
impl BlockPart for EnergyHatchPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for EnergyHatchPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

/// The block entity's slots seen through [`Slots`]: one input, the outputs from `first_output` on,
/// each one stack of the item's own `max_stack_size`. The macerator's container is slot 0 in and
/// 1..=4 out; the coke oven's is 0 in and 1 out.
struct SlotsView<'a> {
    host: &'a dyn ServerHost,
    items: &'a mut Vec<Option<ItemStack>>,
    /// The first slot a run takes its inputs from.
    first_input: usize,
    /// One past the last input slot: runs take across this range, as
    /// upstream's `takeItemInputs` takes across stacks (one slot for
    /// the macerator, four for the mixer).
    inputs_end: usize,
    /// The first slot a run puts its output into (every slot from here on is an output).
    first_output: usize,
}

impl SlotsView<'_> {
    fn host(&self) -> &dyn Host {
        self.host
    }

    fn slot(&self, index: usize) -> Option<&ItemStack> {
        self.items.get(index).and_then(Option::as_ref)
    }

    /// The item id a stack holds.
    fn id_of(&self, stack: &ItemStack) -> String {
        stack.item().id(self.host())
    }

    /// The key of an item id, or `None` for an id this world does not have.
    fn key(&self, item: &str) -> Option<ItemKey> {
        self.host().item_key(&Identifier::parse(item).ok()?)
    }

    fn stack_size(&self, item: &str) -> u32 {
        self.key(item)
            .and_then(|key| self.host().max_stack_size(key))
            .unwrap_or(STACK_SIZE)
    }
}

impl Slots for SlotsView<'_> {
    fn count(&self, item: &str) -> u32 {
        (self.first_input..self.inputs_end).fold(0, |total, index| {
            total
                + match self.slot(index) {
                    Some(stack) if self.id_of(stack) == item => stack.count(),
                    _ => 0,
                }
        })
    }

    fn take(&mut self, item: &str, amount: u32) -> u32 {
        let Self {
            host,
            items,
            first_input,
            inputs_end,
            ..
        } = self;
        let host: &dyn Host = &**host;
        let (first_input, inputs_end) = (*first_input, *inputs_end);
        let mut left = amount;
        for index in first_input..inputs_end {
            if left == 0 {
                break;
            }
            let Some(stack) = items.get_mut(index).and_then(Option::as_mut) else {
                continue;
            };
            let key = stack.item();
            let held = stack.count();
            if key.id(host) != item {
                continue;
            }
            let taken = held.min(left);
            items[index] = ItemStack::new(key, held - taken);
            left -= taken;
        }
        amount - left
    }

    fn room(&self, item: &str, amount: u32) -> u32 {
        let mut room = 0;
        for index in self.first_output..self.items.len() {
            match self.slot(index) {
                Some(stack) if self.id_of(stack) == item => {
                    room += self.stack_size(item).saturating_sub(stack.count());
                }
                Some(_) => {}
                None => room += self.stack_size(item),
            }
        }
        room.min(amount)
    }

    fn put(&mut self, item: &str, amount: u32) -> u32 {
        let Self {
            host,
            items,
            first_output,
            ..
        } = self;
        let host: &dyn Host = &**host;
        let first = *first_output;
        let Some(key) = Identifier::parse(item)
            .ok()
            .and_then(|id| host.item_key(&id))
        else {
            return amount;
        };
        let stack_size = host.max_stack_size(key).unwrap_or(STACK_SIZE);
        let mut left = amount;
        for index in first..items.len() {
            if left == 0 {
                break;
            }
            match items.get_mut(index).and_then(Option::as_mut) {
                Some(stack) if stack.item() == key => {
                    let held = stack.count();
                    let fits = stack_size.saturating_sub(held).min(left);
                    items[index] = ItemStack::new(key, held + fits);
                    left -= fits;
                }
                Some(_) => {}
                None => {
                    let fits = stack_size.min(left);
                    items[index] = ItemStack::new(key, fits);
                    left -= fits;
                }
            }
        }
        left
    }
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
    be_recipe_with(nbt, &recipe)
}

/// The mixer's saved active recipe id, through the mixer table.
fn be_mixer_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            mixer_recipe(&id).map(|found| found.id)
        }
        _ => None,
    }
}

/// The same, through another machine's table.
fn be_recipe_with(
    nbt: &Compound,
    lookup: &dyn Fn(&str) -> Option<&'static MachineRecipe>,
) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            lookup(&id).map(|found| found.id)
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

/// Saves or clears the assembler's harness lock (`lockedRecipe`).
fn set_be_lock(nbt: &mut Compound, id: Option<&str>) {
    match id {
        Some(id) => {
            nbt.insert("lockedRecipe".into(), Tag::String(id.into()));
        }
        None => {
            nbt.remove(&"lockedRecipe".into());
        }
    }
}

/// The saved machine; a fresh compound is a fresh machine.
fn macerator_state(nbt: &Compound) -> Macerator {
    Macerator::from_saved(&Saved {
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
fn store(nbt: &mut Compound, state: &Macerator) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The saved coke oven; `formed` and `shellMissing` are the shape match's answer, written by
/// [`Hooks::level_tick_post`] rather than by the tick.
fn oven_state(nbt: &Compound) -> CokeOven {
    CokeOven::from_saved(&OvenSaved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        active: be_recipe_with(nbt, &coke_recipe),
        formed: be_int(nbt, "formed") != 0,
        missing: u8::try_from(be_int(nbt, "shellMissing").clamp(0, 25)).unwrap_or(0),
    })
}

/// One loaded recipe as a pure [`LoadedSmelting`] record: the typed
/// `Recipe` fields the game parsed (`ingredients`, `results`,
/// `cooking_time`). The first ingredient's candidate item set is the game's
/// own resolve of a plain item, a tag or a list, so nothing about vanilla's
/// catalogue is embedded; a datapack override or removal shows here.
fn loaded_smelting(host: &dyn Host, recipe: &mod_api::Recipe) -> LoadedSmelting {
    let inputs = match recipe.ingredients.first() {
        None => Vec::new(),
        Some(ingredient) => {
            // A custom kind, a compound shape or a component predicate tests
            // the concrete stack: no item list is its exact input.
            let fixed = ingredient.custom.is_none()
                && ingredient.children.is_none()
                && ingredient.rule.is_none();
            if fixed {
                let mut inputs: Vec<String> = ingredient.items.iter().cloned().collect();
                inputs.sort_unstable();
                inputs
            } else {
                Vec::new()
            }
        }
    };
    let (result_item, result_count) = recipe.results.first().map_or_else(
        || (String::new(), 0),
        |stack| (stack.item().id(host).to_owned(), stack.count()),
    );
    LoadedSmelting {
        id: recipe.id.clone(),
        kind: recipe.kind.clone(),
        inputs,
        result_item,
        result_count,
        cooking_ticks: recipe
            .cooking_time
            .and_then(|ticks| i32::try_from(ticks).ok()),
    }
}

/// The merged furnace table used this session: the carried MI dust rows
/// first, then the vanilla smelting rows loaded from the player's game
/// data, converted by [`furnace_rows_to_add`] (which states the precedence:
/// a carried row wins over a loaded row for the same input, and the first
/// loaded row per input wins).
///
/// Loaded once, on first use, and leaked into a `'static` table because
/// the runtime tick takes `&'static [MachineRecipe]`; re-reading the
/// recipes on every tick would leak a fresh table per tick. The cost is
/// that a datapack `/reload` changing smelting recipes is picked up only
/// by a restart, where upstream reads its live recipe manager — recorded
/// as a deviation in `notes.md`. An empty load (outside a world, or
/// before the recipes publish) is not cached, so the first in-world use
/// loads the real table.
fn furnace_table(host: &dyn Host) -> &'static [MachineRecipe] {
    static TABLE: Mutex<Option<&'static [MachineRecipe]>> = Mutex::new(None);
    fn cached() -> MutexGuard<'static, Option<&'static [MachineRecipe]>> {
        TABLE
            .lock()
            .expect("the furnace table lock is not poisoned")
    }
    if let Some(table) = *cached() {
        return table;
    }
    let loaded: Vec<LoadedSmelting> = host
        .recipes_of_type(SMELTING_KIND)
        .iter()
        .map(|recipe| loaded_smelting(host, recipe))
        .collect();
    if loaded.is_empty() {
        return FURNACE_RECIPES;
    }
    let mut table: Vec<MachineRecipe> = FURNACE_RECIPES.to_vec();
    for row in furnace_rows_to_add(FURNACE_RECIPES, &loaded) {
        let id: &'static str = Box::leak(row.id.into_boxed_str());
        let input: &'static str = Box::leak(row.input.into_boxed_str());
        let output: &'static str = Box::leak(row.output.into_boxed_str());
        table.push(MachineRecipe {
            id,
            inputs: Box::leak(
                [Input {
                    item: input,
                    amount: 1,
                }]
                .into(),
            ),
            outputs: Box::leak(
                [Output {
                    item: output,
                    amount: row.amount,
                    permille: PROBABILITY_SCALE,
                }]
                .into(),
            ),
            eu: STEAM_EU,
            duration: row.duration,
        });
    }
    let leaked: &'static [MachineRecipe] = Box::leak(table.into_boxed_slice());
    *cached() = Some(leaked);
    leaked
}

/// The saved steam machine; `macerator` picks its recipe table. The
/// furnace's table is the merged carried-plus-loaded one, so a saved run
/// of a runtime-loaded row resumes across save and relaunch.
fn steam_state(nbt: &Compound, macerator: bool, host: &dyn Host) -> SteamMachine {
    let table: &'static [MachineRecipe] = if macerator {
        RECIPES
    } else {
        furnace_table(host)
    };
    let lookup = |id: &str| table.iter().find(|found| found.id == id);
    SteamMachine::from_saved(
        &SteamSaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            active: be_recipe_with(nbt, &lookup),
        },
        table,
    )
}

/// Writes the steam machine back under upstream's own keys.
fn store_steam(nbt: &mut Compound, state: &SteamMachine) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_recipe(nbt, saved.active);
}

/// Writes the oven back under upstream's keys, leaving `formed`/`shellMissing` to the match.
fn store_oven(nbt: &mut Compound, state: &CokeOven) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_recipe(nbt, saved.active);
}

/// The saved mixer; a fresh compound is a fresh machine.
fn mixer_state(nbt: &Compound) -> Mixer {
    Mixer::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_mixer_recipe(nbt),
    })
}

/// Writes the mixer back under upstream's own keys, so a reload
/// resumes the run. The `fluids` list is the tick's `FluidsView`
/// write, left as it is here.
fn store_mixer(nbt: &mut Compound, state: &Mixer) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The saved steam mixer; a fresh compound is a fresh machine.
fn steam_mixer_state(nbt: &Compound, tier: SteamMixerTier) -> SteamMixer {
    SteamMixer::from_saved(
        &SteamSaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            active: be_mixer_recipe(nbt),
        },
        tier,
    )
}

/// Writes the steam mixer back under upstream's own keys (the steam
/// pair's shape: no efficiency ticks at a steam tier), so a reload
/// resumes the run. The `fluids` list is the tick's `FluidsView`
/// write, left as it is here.
fn store_steam_mixer(nbt: &mut Compound, state: &SteamMixer) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_recipe(nbt, saved.active);
}

/// The saved electric compressor; a fresh compound is a fresh machine.
fn compressor_state(nbt: &Compound) -> Compressor {
    Compressor::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_recipe_with(nbt, &compressor_recipe),
    })
}

/// Writes the electric compressor back under upstream's own keys, so a
/// reload resumes the run (the macerator's shape).
fn store_compressor(nbt: &mut Compound, state: &Compressor) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The saved steam compressor; a fresh compound is a fresh machine.
fn steam_compressor_state(nbt: &Compound, tier: SteamCompressorTier) -> SteamCompressor {
    SteamCompressor::from_saved(
        &SteamSaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            active: be_recipe_with(nbt, &compressor_recipe),
        },
        tier,
    )
}

/// Writes the steam compressor back under upstream's own keys (the
/// steam pair's shape: no efficiency ticks at a steam tier), so a
/// reload resumes the run.
fn store_steam_compressor(nbt: &mut Compound, state: &SteamCompressor) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_recipe(nbt, saved.active);
}

/// The saved electric wiremill; a fresh compound is a fresh machine.
fn wiremill_state(nbt: &Compound) -> Wiremill {
    Wiremill::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_recipe_with(nbt, &wiremill_recipe),
    })
}

/// Writes the electric wiremill back under upstream's own keys, so a
/// reload resumes the run (the macerator's shape).
fn store_wiremill(nbt: &mut Compound, state: &Wiremill) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The saved steam wiremill; a fresh compound is a fresh machine.
fn steam_wiremill_state(nbt: &Compound, tier: SteamWiremillTier) -> SteamWiremill {
    SteamWiremill::from_saved(
        &SteamSaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            active: be_recipe_with(nbt, &wiremill_recipe),
        },
        tier,
    )
}

/// Writes the steam wiremill back under upstream's own keys (the
/// steam pair's shape: no efficiency ticks at a steam tier), so a
/// reload resumes the run.
fn store_steam_wiremill(nbt: &mut Compound, state: &SteamWiremill) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_recipe(nbt, saved.active);
}

/// The lubricant the saved fluids list's first tank holds, in
/// millibuckets; any other fluid there reads as none (the tank is
/// declared for lubricant alone).
fn lubricant_mb_of(nbt: &Compound) -> i32 {
    read_fluids(nbt)
        .first()
        .filter(|(fluid, _)| fluid == LUBRICANT)
        .map(|(_, amount)| *amount)
        .unwrap_or(0)
}

/// The fluids-list name for a lubricant store: the fluid itself, or
/// empty when the tank is dry (the mixer's empty-tank shape).
fn lubricant_tank(lubricant_mb: i32) -> String {
    if lubricant_mb > 0 {
        LUBRICANT.to_string()
    } else {
        String::new()
    }
}

/// The saved electric cutting; a fresh compound is a fresh machine.
fn cutting_state(nbt: &Compound, lubricant_mb: i32) -> Cutting {
    Cutting::from_saved(
        &Saved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            efficiency: be_int(nbt, "efficiencyTicks"),
            max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
            active: be_recipe_with(nbt, &cutting_base_recipe),
        },
        lubricant_mb,
    )
}

/// Writes the electric cutting back under upstream's own keys, so a
/// reload resumes the run (the macerator's shape).
fn store_cutting(nbt: &mut Compound, state: &Cutting) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
    write_fluids(
        nbt,
        &[(lubricant_tank(state.lubricant_mb), state.lubricant_mb)],
    );
}

/// The saved steam cutting; a fresh compound is a fresh machine.
fn steam_cutting_state(nbt: &Compound, tier: SteamCuttingTier, lubricant_mb: i32) -> SteamCutting {
    SteamCutting::from_saved(
        &SteamSaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            active: be_recipe_with(nbt, &cutting_base_recipe),
        },
        tier,
        lubricant_mb,
    )
}

/// Writes the steam cutting back under upstream's own keys (the
/// steam pair's shape: no efficiency ticks at a steam tier), so a
/// reload resumes the run.
fn store_steam_cutting(nbt: &mut Compound, state: &SteamCutting) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_recipe(nbt, saved.active);
    write_fluids(
        nbt,
        &[(lubricant_tank(state.lubricant_mb), state.lubricant_mb)],
    );
}

/// The saved packer recipe id, if the packer table holds it (the
/// `be_recipe_with` shape for a recipe type that is not
/// `MachineRecipe`).
fn be_packer_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            packer_recipe(&id).map(|found| found.id)
        }
        _ => None,
    }
}

/// The saved electric packer; a fresh compound is a fresh machine.
fn packer_state(nbt: &Compound) -> Packer {
    Packer::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_packer_recipe(nbt),
    })
}

/// Writes the electric packer back under upstream's own keys, so a
/// reload resumes the run (the wiremill's shape).
fn store_packer(nbt: &mut Compound, state: &Packer) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The saved steam packer; a fresh compound is a fresh machine.
fn steam_packer_state(nbt: &Compound, tier: SteamPackerTier) -> SteamPacker {
    SteamPacker::from_saved(
        &SteamSaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            active: be_packer_recipe(nbt),
        },
        tier,
    )
}

/// Writes the steam packer back under upstream's own keys (the
/// steam pair's shape: no efficiency ticks at a steam tier), so a
/// reload resumes the run.
fn store_steam_packer(nbt: &mut Compound, state: &SteamPacker) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_recipe(nbt, saved.active);
}

/// The saved unpacker recipe id, if the unpacker table holds it (the
/// `be_packer_recipe` shape for the unpacker table).
fn be_unpacker_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            unpacker_recipe(&id).map(|found| found.id)
        }
        _ => None,
    }
}

/// The saved electric unpacker; a fresh compound is a fresh machine.
fn unpacker_state(nbt: &Compound) -> Unpacker {
    Unpacker::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_unpacker_recipe(nbt),
    })
}

/// Writes the electric unpacker back under upstream's own keys, so a
/// reload resumes the run (the packer's shape).
fn store_unpacker(nbt: &mut Compound, state: &Unpacker) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The saved steam unpacker; a fresh compound is a fresh machine.
fn steam_unpacker_state(nbt: &Compound, tier: SteamUnpackerTier) -> SteamUnpacker {
    SteamUnpacker::from_saved(
        &SteamSaved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            active: be_unpacker_recipe(nbt),
        },
        tier,
    )
}

/// Writes the steam unpacker back under upstream's own keys (the
/// steam pair's shape: no efficiency ticks at a steam tier), so a
/// reload resumes the run.
fn store_steam_unpacker(nbt: &mut Compound, state: &SteamUnpacker) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_recipe(nbt, saved.active);
}

/// The saved polarizer recipe id, if the polarizer table holds it (the
/// `be_unpacker_recipe` shape for the polarizer table).
fn be_polarizer_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            polarizer_recipe(&id).map(|found| found.id)
        }
        _ => None,
    }
}

/// The saved electric polarizer; a fresh compound is a fresh machine.
fn polarizer_state(nbt: &Compound) -> Polarizer {
    Polarizer::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_polarizer_recipe(nbt),
    })
}

/// Writes the electric polarizer back under upstream's own keys, so a
/// reload resumes the run (the unpacker's shape).
fn store_polarizer(nbt: &mut Compound, state: &Polarizer) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The saved electric furnace recipe id, if the merged furnace table holds
/// it (the `be_polarizer_recipe` shape over the runtime-merged table, so a
/// loaded vanilla row resumes too).
fn be_electric_furnace_recipe(nbt: &Compound, table: &[MachineRecipe]) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            table
                .iter()
                .find(|found| found.id == id.as_str())
                .map(|found| found.id)
        }
        _ => None,
    }
}

/// The saved electric furnace over the merged furnace table; a fresh
/// compound is a fresh machine.
fn electric_furnace_state(nbt: &Compound, table: &[MachineRecipe]) -> ElectricFurnace {
    ElectricFurnace::from_saved(
        &Saved {
            energy: be_int(nbt, "energy"),
            used_eu: be_long(nbt, "usedEnergy"),
            recipe_energy: be_long(nbt, "recipeEnergy"),
            recipe_max_eu: be_long(nbt, "recipeMaxEu"),
            efficiency: be_int(nbt, "efficiencyTicks"),
            max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
            active: be_electric_furnace_recipe(nbt, table),
        },
        table,
    )
}

/// Writes the electric furnace back under upstream's own keys, so a
/// reload resumes the run (the polarizer's shape).
fn store_electric_furnace(nbt: &mut Compound, state: &ElectricFurnace) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The active recipe an electrolyzer's compound names, if the table
/// still holds it.
fn be_electrolyzer_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            electrolyzer_recipe(id.as_str()).map(|found| found.id)
        }
        _ => None,
    }
}

/// The saved electrolyzer; a fresh compound is a fresh machine.
fn electrolyzer_state(nbt: &Compound) -> Electrolyzer {
    Electrolyzer::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_electrolyzer_recipe(nbt),
    })
}

/// Writes the electrolyzer back under upstream's own keys, so a reload
/// resumes the run (the electric furnace's shape).
fn store_electrolyzer(nbt: &mut Compound, state: &Electrolyzer) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The active recipe a centrifuge's compound names, if the table
/// still holds it.
fn be_centrifuge_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            centrifuge_recipe(id.as_str()).map(|found| found.id)
        }
        _ => None,
    }
}

/// The saved centrifuge; a fresh compound is a fresh machine.
fn centrifuge_state(nbt: &Compound) -> Centrifuge {
    Centrifuge::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_centrifuge_recipe(nbt),
    })
}

/// Writes the centrifuge back under upstream's own keys, so a reload
/// resumes the run (the electrolyzer's shape).
fn store_centrifuge(nbt: &mut Compound, state: &Centrifuge) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The active recipe a distillery's compound names, if the table
/// still holds it.
fn be_distillery_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            distillery_recipe(id.as_str()).map(|found| found.id)
        }
        _ => None,
    }
}

/// The saved distillery; a fresh compound is a fresh machine.
fn distillery_state(nbt: &Compound) -> Distillery {
    Distillery::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_distillery_recipe(nbt),
    })
}

/// Writes the distillery back under upstream's own keys, so a reload
/// resumes the run (the centrifuge's shape).
fn store_distillery(nbt: &mut Compound, state: &Distillery) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The active recipe a chemical reactor's compound names, if the table
/// still holds it.
fn be_chemical_reactor_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            chemical_reactor_recipe(id.as_str()).map(|found| found.id)
        }
        _ => None,
    }
}

/// The saved chemical reactor; a fresh compound is a fresh machine.
fn chemical_reactor_state(nbt: &Compound) -> ChemicalReactor {
    ChemicalReactor::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_chemical_reactor_recipe(nbt),
    })
}

/// Writes the chemical reactor back under upstream's own keys, so a
/// reload resumes the run.
fn store_chemical_reactor(nbt: &mut Compound, state: &ChemicalReactor) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
}

/// The active recipe an assembler's compound names, if the table
/// still holds it.
fn be_assembler_recipe(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"activeRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            assembler_recipe(id.as_str()).map(|found| found.id)
        }
        _ => None,
    }
}

/// The locked recipe an assembler's compound names (`lockedRecipe`, this
/// port's harness key for upstream's GUI recipe lock), if the table holds it.
fn be_assembler_lock(nbt: &Compound) -> Option<&'static str> {
    match nbt.get(&"lockedRecipe".into()) {
        Some(Tag::String(value)) => {
            let id = value.to_string_lossy();
            assembler_recipe(id.as_str()).map(|found| found.id)
        }
        _ => None,
    }
}

/// The saved assembler; a fresh compound is a fresh machine.
fn assembler_state(nbt: &Compound) -> Assembler {
    let mut state = Assembler::from_saved(&Saved {
        energy: be_int(nbt, "energy"),
        used_eu: be_long(nbt, "usedEnergy"),
        recipe_energy: be_long(nbt, "recipeEnergy"),
        recipe_max_eu: be_long(nbt, "recipeMaxEu"),
        efficiency: be_int(nbt, "efficiencyTicks"),
        max_efficiency: be_int(nbt, "maxEfficiencyTicks"),
        active: be_assembler_recipe(nbt),
    });
    state.locked = be_assembler_lock(nbt);
    state
}

/// Writes the assembler back under upstream's own keys, so a reload
/// resumes the run (the chemical reactor's shape), plus the harness lock.
fn store_assembler(nbt: &mut Compound, state: &Assembler) {
    let saved = state.saved();
    set_be_int(nbt, "energy", saved.energy);
    set_be_long(nbt, "usedEnergy", saved.used_eu);
    set_be_long(nbt, "recipeEnergy", saved.recipe_energy);
    set_be_long(nbt, "recipeMaxEu", saved.recipe_max_eu);
    set_be_int(nbt, "efficiencyTicks", saved.efficiency);
    set_be_int(nbt, "maxEfficiencyTicks", saved.max_efficiency);
    set_be_recipe(nbt, saved.active);
    set_be_lock(nbt, state.locked);
}

/// The saved `fluids` list as `(fluid, millibuckets)` per tank, in
/// the shape the pin's fluid capability keeps it: one compound per
/// tank with a `Fluid` string (`minecraft:empty` for none) and an
/// `Amount` int. A missing list reads as no tanks.
fn read_fluids(nbt: &Compound) -> Vec<(String, i32)> {
    match nbt.get(&"fluids".into()) {
        Some(Tag::List(list)) => list
            .iter()
            .map(|tag| match tag {
                Tag::Compound(entry) => {
                    let fluid = match entry.get(&"Fluid".into()) {
                        Some(Tag::String(value)) => {
                            let value = value.to_string_lossy();
                            if value == "minecraft:empty" {
                                String::new()
                            } else {
                                value
                            }
                        }
                        _ => String::new(),
                    };
                    let amount = match entry.get(&"Amount".into()) {
                        Some(Tag::Int(amount)) => *amount,
                        _ => 0,
                    };
                    (fluid, amount)
                }
                _ => (String::new(), 0),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The tanks as a saved `fluids` tag: one compound per tank with a
/// `Fluid` string (`minecraft:empty` for none, so the tank numbers
/// stay in place) and an `Amount` int — the pin's own `write_tanks`
/// shape, which its fluid capability reads.
fn fluids_tag(tanks: &[(String, i32)]) -> Tag {
    Tag::List(
        tanks
            .iter()
            .map(|(fluid, amount)| {
                let mut entry = Compound::new();
                entry.insert(
                    "Fluid".into(),
                    Tag::String(
                        (if fluid.is_empty() {
                            "minecraft:empty"
                        } else {
                            fluid.as_str()
                        })
                        .into(),
                    ),
                );
                entry.insert("Amount".into(), Tag::Int(*amount));
                Tag::Compound(entry)
            })
            .collect(),
    )
}

/// Writes the tanks back into the saved compound under `fluids`.
fn write_fluids(nbt: &mut Compound, tanks: &[(String, i32)]) {
    nbt.insert("fluids".into(), fluids_tag(tanks));
}

/// How much water the mixer's input tanks hold, in millibuckets: the
/// readout's number and the fluid gate's, over the first
/// [`MIXER_FIRST_OUTPUT_TANK`] entries of the saved list.
fn mixer_water_mb(nbt: &Compound) -> i32 {
    read_fluids(nbt)
        .iter()
        .take(MIXER_FIRST_OUTPUT_TANK)
        .filter(|(fluid, _)| fluid == "minecraft:water")
        .map(|(_, amount)| (*amount).max(0))
        .sum()
}

/// The electrolyzer's and centrifuge's tanks as the info line prints them:
/// `id amount/<tank> mB` per non-empty tank, or `none`.
fn tank_list(nbt: &Compound, tank_mb: i32) -> String {
    let entries: Vec<String> = read_fluids(nbt)
        .iter()
        .filter(|(fluid, amount)| !fluid.is_empty() && *amount > 0)
        .map(|(fluid, amount)| format!("{fluid} {amount}/{tank_mb} mB"))
        .collect();
    if entries.is_empty() {
        "none".to_owned()
    } else {
        entries.join(", ")
    }
}

/// The mixer's fluid inputs as the tick works on them: the saved
/// `fluids` list, input tanks first. A take drains the input tanks
/// in order and writes the list back, so the capability and the
/// readout see the same store.
/// The electrolyzer's tanks in the saved `fluids` list: tank 0 is the one
/// fluid input (the `Fluids` half) and tanks 1..=4 are the fluid outputs
/// (the `FluidTanks` half), as upstream lists them.
struct ElectrolyzerFluids<'a> {
    nbt: &'a mut Compound,
}

impl Fluids for ElectrolyzerFluids<'_> {
    fn count(&self, fluid: &str) -> u32 {
        read_fluids(self.nbt)
            .first()
            .filter(|(held, _)| held == fluid)
            .map(|(_, amount)| (*amount).max(0) as u32)
            .unwrap_or(0)
    }

    fn take(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(ELECTROLYZER_TANKS, (String::new(), 0));
        let taken = match tanks.first_mut() {
            Some((held, held_amount)) if held == fluid => {
                let taken = (*held_amount).max(0).min(amount as i32);
                *held_amount -= taken;
                if *held_amount <= 0 {
                    *held_amount = 0;
                    held.clear();
                }
                taken as u32
            }
            _ => 0,
        };
        write_fluids(self.nbt, &tanks);
        taken
    }
}

impl FluidTanks for ElectrolyzerFluids<'_> {
    fn room(&self, fluid: &str, amount: u32) -> u32 {
        // A fresh block entity has no saved list yet: count the declared
        // tanks, not just the ones already written.
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(ELECTROLYZER_TANKS, (String::new(), 0));
        let room: u32 = tanks
            .iter()
            .skip(ELECTROLYZER_FIRST_OUTPUT_TANK)
            .map(|(held, held_amount)| {
                if held == fluid {
                    (ELECTROLYZER_TANK_MB - (*held_amount).max(0)) as u32
                } else if held.is_empty() || *held_amount <= 0 {
                    ELECTROLYZER_TANK_MB as u32
                } else {
                    0
                }
            })
            .sum();
        room.min(amount)
    }

    fn put(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(ELECTROLYZER_TANKS, (String::new(), 0));
        let mut left = amount;
        for (held, held_amount) in tanks.iter_mut().skip(ELECTROLYZER_FIRST_OUTPUT_TANK) {
            if left == 0 {
                break;
            }
            if *held_amount <= 0 {
                held.clear();
                *held_amount = 0;
            }
            if held.is_empty() {
                let fits = (ELECTROLYZER_TANK_MB as u32).min(left);
                *held = fluid.to_owned();
                *held_amount = fits as i32;
                left -= fits;
            } else if held.as_str() == fluid {
                let fits = ((ELECTROLYZER_TANK_MB - *held_amount).max(0) as u32).min(left);
                *held_amount += fits as i32;
                left -= fits;
            }
        }
        write_fluids(self.nbt, &tanks);
        left
    }
}

/// The centrifuge's tanks in the saved `fluids` list: tank 0 is the one
/// fluid input (the `Fluids` half) and tanks 1..=4 are the fluid outputs
/// (the `FluidTanks` half), as upstream lists them.
struct CentrifugeFluids<'a> {
    nbt: &'a mut Compound,
}

impl Fluids for CentrifugeFluids<'_> {
    fn count(&self, fluid: &str) -> u32 {
        read_fluids(self.nbt)
            .first()
            .filter(|(held, _)| held == fluid)
            .map(|(_, amount)| (*amount).max(0) as u32)
            .unwrap_or(0)
    }

    fn take(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(CENTRIFUGE_TANKS, (String::new(), 0));
        let taken = match tanks.first_mut() {
            Some((held, held_amount)) if held == fluid => {
                let taken = (*held_amount).max(0).min(amount as i32);
                *held_amount -= taken;
                if *held_amount <= 0 {
                    *held_amount = 0;
                    held.clear();
                }
                taken as u32
            }
            _ => 0,
        };
        write_fluids(self.nbt, &tanks);
        taken
    }
}

impl FluidTanks for CentrifugeFluids<'_> {
    fn room(&self, fluid: &str, amount: u32) -> u32 {
        // A fresh block entity has no saved list yet: count the declared
        // tanks, not just the ones already written.
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(CENTRIFUGE_TANKS, (String::new(), 0));
        let room: u32 = tanks
            .iter()
            .skip(CENTRIFUGE_FIRST_OUTPUT_TANK)
            .map(|(held, held_amount)| {
                if held == fluid {
                    (CENTRIFUGE_TANK_MB - (*held_amount).max(0)) as u32
                } else if held.is_empty() || *held_amount <= 0 {
                    CENTRIFUGE_TANK_MB as u32
                } else {
                    0
                }
            })
            .sum();
        room.min(amount)
    }

    fn put(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(CENTRIFUGE_TANKS, (String::new(), 0));
        let mut left = amount;
        for (held, held_amount) in tanks.iter_mut().skip(CENTRIFUGE_FIRST_OUTPUT_TANK) {
            if left == 0 {
                break;
            }
            if *held_amount <= 0 {
                held.clear();
                *held_amount = 0;
            }
            if held.is_empty() {
                let fits = (CENTRIFUGE_TANK_MB as u32).min(left);
                *held = fluid.to_owned();
                *held_amount = fits as i32;
                left -= fits;
            } else if held.as_str() == fluid {
                let fits = ((CENTRIFUGE_TANK_MB - *held_amount).max(0) as u32).min(left);
                *held_amount += fits as i32;
                left -= fits;
            }
        }
        write_fluids(self.nbt, &tanks);
        left
    }
}

/// The distillery's tanks in the saved `fluids` list: tank 0 is the one
/// fluid input (the `Fluids` half) and tank 1 the fluid output (the
/// `FluidTanks` half), as upstream lists them.
struct DistilleryFluids<'a> {
    nbt: &'a mut Compound,
}

impl Fluids for DistilleryFluids<'_> {
    fn count(&self, fluid: &str) -> u32 {
        read_fluids(self.nbt)
            .first()
            .filter(|(held, _)| held == fluid)
            .map(|(_, amount)| (*amount).max(0) as u32)
            .unwrap_or(0)
    }

    fn take(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(DISTILLERY_TANKS, (String::new(), 0));
        let taken = match tanks.first_mut() {
            Some((held, held_amount)) if held == fluid => {
                let taken = (*held_amount).max(0).min(amount as i32);
                *held_amount -= taken;
                if *held_amount <= 0 {
                    *held_amount = 0;
                    held.clear();
                }
                taken as u32
            }
            _ => 0,
        };
        write_fluids(self.nbt, &tanks);
        taken
    }
}

impl FluidTanks for DistilleryFluids<'_> {
    fn room(&self, fluid: &str, amount: u32) -> u32 {
        // A fresh block entity has no saved list yet: count the declared
        // tanks, not just the ones already written.
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(DISTILLERY_TANKS, (String::new(), 0));
        let room: u32 = tanks
            .iter()
            .skip(DISTILLERY_FIRST_OUTPUT_TANK)
            .map(|(held, held_amount)| {
                if held == fluid {
                    (DISTILLERY_TANK_MB - (*held_amount).max(0)) as u32
                } else if held.is_empty() || *held_amount <= 0 {
                    DISTILLERY_TANK_MB as u32
                } else {
                    0
                }
            })
            .sum();
        room.min(amount)
    }

    fn put(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(DISTILLERY_TANKS, (String::new(), 0));
        let mut left = amount;
        for (held, held_amount) in tanks.iter_mut().skip(DISTILLERY_FIRST_OUTPUT_TANK) {
            if left == 0 {
                break;
            }
            if *held_amount <= 0 {
                held.clear();
                *held_amount = 0;
            }
            if held.is_empty() {
                let fits = (DISTILLERY_TANK_MB as u32).min(left);
                *held = fluid.to_owned();
                *held_amount = fits as i32;
                left -= fits;
            } else if held.as_str() == fluid {
                let fits = ((DISTILLERY_TANK_MB - *held_amount).max(0) as u32).min(left);
                *held_amount += fits as i32;
                left -= fits;
            }
        }
        write_fluids(self.nbt, &tanks);
        left
    }
}

/// The chemical reactor's six tanks in the saved `fluids` list: tanks 0..3
/// are the fluid inputs (the `Fluids` half) and tanks 3..6 the fluid outputs
/// (the `FluidTanks` half), as upstream lists them.
struct ChemicalReactorFluids<'a> {
    nbt: &'a mut Compound,
}

impl Fluids for ChemicalReactorFluids<'_> {
    fn count(&self, fluid: &str) -> u32 {
        read_fluids(self.nbt)
            .iter()
            .take(CHEMICAL_REACTOR_FIRST_OUTPUT_TANK)
            .filter(|(held, amount)| held == fluid && *amount > 0)
            .map(|(_, amount)| (*amount).max(0) as u32)
            .sum()
    }

    fn take(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(CHEMICAL_REACTOR_TANKS, (String::new(), 0));
        let mut left = amount;
        for (held, held_amount) in tanks.iter_mut().take(CHEMICAL_REACTOR_FIRST_OUTPUT_TANK) {
            if left == 0 {
                break;
            }
            if held != fluid || *held_amount <= 0 {
                continue;
            }
            let taken = (*held_amount).min(left as i32);
            *held_amount -= taken;
            if *held_amount <= 0 {
                *held_amount = 0;
                held.clear();
            }
            left -= taken as u32;
        }
        write_fluids(self.nbt, &tanks);
        amount - left
    }
}

impl FluidTanks for ChemicalReactorFluids<'_> {
    fn room(&self, fluid: &str, amount: u32) -> u32 {
        // A fresh block entity has no saved list yet: count the declared
        // tanks, not just the ones already written.
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(CHEMICAL_REACTOR_TANKS, (String::new(), 0));
        let room: u32 = tanks
            .iter()
            .skip(CHEMICAL_REACTOR_FIRST_OUTPUT_TANK)
            .map(|(held, held_amount)| {
                if held == fluid {
                    (CHEMICAL_REACTOR_TANK_MB - (*held_amount).max(0)) as u32
                } else if held.is_empty() || *held_amount <= 0 {
                    CHEMICAL_REACTOR_TANK_MB as u32
                } else {
                    0
                }
            })
            .sum();
        room.min(amount)
    }

    fn put(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(CHEMICAL_REACTOR_TANKS, (String::new(), 0));
        let mut left = amount;
        for (held, held_amount) in tanks.iter_mut().skip(CHEMICAL_REACTOR_FIRST_OUTPUT_TANK) {
            if left == 0 {
                break;
            }
            if *held_amount <= 0 {
                held.clear();
                *held_amount = 0;
            }
            if held.is_empty() {
                let fits = (CHEMICAL_REACTOR_TANK_MB as u32).min(left);
                *held = fluid.to_owned();
                *held_amount = fits as i32;
                left -= fits;
            } else if held.as_str() == fluid {
                let fits = ((CHEMICAL_REACTOR_TANK_MB - *held_amount).max(0) as u32).min(left);
                *held_amount += fits as i32;
                left -= fits;
            }
        }
        write_fluids(self.nbt, &tanks);
        left
    }
}

/// The assembler's two tanks in the saved `fluids` list: both are fluid
/// inputs (the `Fluids` half). The machine declares no fluid output tanks,
/// so the `FluidTanks` half accepts nothing.
struct AssemblerFluids<'a> {
    nbt: &'a mut Compound,
}

impl Fluids for AssemblerFluids<'_> {
    fn count(&self, fluid: &str) -> u32 {
        read_fluids(self.nbt)
            .iter()
            .take(ASSEMBLER_TANKS)
            .filter(|(held, amount)| held == fluid && *amount > 0)
            .map(|(_, amount)| (*amount).max(0) as u32)
            .sum()
    }

    fn take(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(ASSEMBLER_TANKS, (String::new(), 0));
        let mut left = amount;
        for (held, held_amount) in tanks.iter_mut().take(ASSEMBLER_TANKS) {
            if left == 0 {
                break;
            }
            if held != fluid || *held_amount <= 0 {
                continue;
            }
            let taken = (*held_amount).min(left as i32);
            *held_amount -= taken;
            if *held_amount <= 0 {
                *held_amount = 0;
                held.clear();
            }
            left -= taken as u32;
        }
        write_fluids(self.nbt, &tanks);
        amount - left
    }
}

impl FluidTanks for AssemblerFluids<'_> {
    fn room(&self, _fluid: &str, _amount: u32) -> u32 {
        0 // the assembler has no fluid output tanks
    }

    fn put(&mut self, _fluid: &str, amount: u32) -> u32 {
        amount // nothing fits
    }
}

struct FluidsView<'a> {
    nbt: &'a mut Compound,
}

impl Fluids for FluidsView<'_> {
    fn count(&self, fluid: &str) -> u32 {
        read_fluids(self.nbt)
            .iter()
            .take(MIXER_FIRST_OUTPUT_TANK)
            .filter(|(held, _)| held == fluid)
            .map(|(_, amount)| (*amount).max(0) as u32)
            .sum()
    }

    fn take(&mut self, fluid: &str, amount: u32) -> u32 {
        let mut tanks = read_fluids(self.nbt);
        tanks.resize(MIXER_TANKS, (String::new(), 0));
        let mut left = amount;
        for (held, held_amount) in tanks.iter_mut().take(MIXER_FIRST_OUTPUT_TANK) {
            if left == 0 {
                break;
            }
            if held != fluid {
                continue;
            }
            let taken = (*held_amount).max(0).min(left as i32);
            *held_amount -= taken;
            if *held_amount <= 0 {
                *held_amount = 0;
                held.clear();
            }
            left -= taken as u32;
        }
        write_fluids(self.nbt, &tanks);
        amount - left
    }
}

/// A shape match waiting for the level's tick to end, so it can be written into the
/// controller's saved data (a `block_changed` host is read-only).
#[derive(Debug, Clone)]
struct PendingMatch {
    /// The level the controller stands in.
    dimension: String,
    /// The controller's block position.
    pos: [i32; 3],
    /// Whether the shell matched.
    formed: bool,
    /// How many members were wrong or missing.
    missing: u8,
    /// Every hatchable position that holds a hatch, and the kind it holds.
    hatches: Vec<([i32; 3], HatchKind)>,
    /// How many more ticks to try when the block entity is not there yet (0 = give up).
    retries: u8,
}

/// How many times a match may wait for its controller's block entity.
const PENDING_RETRIES: u8 = 4;

/// How many matches may wait at once; a whole 3×3×3 built in one tick is 25 positions, and a
/// server whose level tick never ends is a bug this queue must not grow without bound for.
const PENDING_CAP: usize = 512;

/// The matches waiting for their level's tick to end: written by [`Hooks::block_changed`] and
/// drained by [`Hooks::level_tick_post`]. The SDK keeps one `Default` [`Mod`] per session, so
/// this is session state; it is keyed by dimension and position and holds at most one entry per
/// controller, so a stale entry can only ever touch a block entity that is a coke oven again.
static PENDING: Mutex<Vec<PendingMatch>> = Mutex::new(Vec::new());

fn pending() -> MutexGuard<'static, Vec<PendingMatch>> {
    PENDING
        .lock()
        .expect("the match queue's lock is not poisoned")
}

/// Queues a match, replacing an older answer for the same controller.
fn queue_match(dimension: &str, pos: [i32; 3], matched: ShellMatch) {
    let mut queue = pending();
    queue.retain(|entry| !(entry.dimension == dimension && entry.pos == pos));
    if queue.len() >= PENDING_CAP {
        queue.remove(0);
    }
    queue.push(PendingMatch {
        dimension: dimension.to_owned(),
        pos,
        formed: matched.formed,
        missing: matched.missing,
        hatches: matched.hatches,
        retries: PENDING_RETRIES,
    });
}

/// Queues an entry again for the next tick.
fn queue_retry(mut entry: PendingMatch) {
    entry.retries -= 1;
    let mut queue = pending();
    if queue.len() >= PENDING_CAP {
        return;
    }
    queue.push(entry);
}

/// Takes this level's queued matches out of the queue.
fn take_matches(dimension: &str) -> Vec<PendingMatch> {
    let mut queue = pending();
    let (mine, others) = std::mem::take(&mut *queue)
        .into_iter()
        .partition(|entry: &PendingMatch| entry.dimension == dimension);
    *queue = others;
    mine
}

/// The controllers whose shell matched, so `level_tick_post` pumps their
/// hatches every tick: a block-entity tick has no level, so the transfer cannot
/// live there. A controller that stops matching, or whose block entity is gone,
/// leaves the list on the next tick.
static FORMED_OVENS: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

fn ovens() -> MutexGuard<'static, Vec<(String, [i32; 3])>> {
    FORMED_OVENS
        .lock()
        .expect("the formed-oven list's lock is not poisoned")
}

/// Records whether the controller at `pos` matches, keeping the list bounded by
/// the number of controllers that are actually formed.
fn set_formed(dimension: &str, pos: [i32; 3], formed: bool) {
    let mut list = ovens();
    list.retain(|(at, p)| !(at == dimension && *p == pos));
    if formed {
        list.push((dimension.to_owned(), pos));
    }
}

/// The formed controllers of one level.
fn formed_in(dimension: &str) -> Vec<[i32; 3]> {
    ovens()
        .iter()
        .filter(|(at, _)| at == dimension)
        .map(|(_, pos)| *pos)
        .collect()
}

/// The `hatchKinds` array a controller saves: one code per hatchable shell
/// position, in [`hatch_members`] order, `-1` for a position holding no hatch.
fn hatch_codes(hatches: &[([i32; 3], HatchKind)]) -> Vec<i32> {
    hatch_members()
        .map(|member| {
            hatches
                .iter()
                .find(|(offset, _)| *offset == member.offset)
                .map(|(_, kind)| kind.code())
                .unwrap_or(-1)
        })
        .collect()
}

/// The saved hatch layout, `None` for a position holding no hatch (or a fluid
/// hatch: the pump moves items only).
fn be_hatch_kinds(nbt: &Compound) -> Vec<Option<HatchKind>> {
    let count = hatch_members().count();
    match nbt.get(&"hatchKinds".into()) {
        Some(Tag::IntArray(values)) => (0..count)
            .map(|index| values.get(index).copied().and_then(HatchKind::from_code))
            .collect(),
        _ => vec![None; count],
    }
}

/// Pumps the formed controller's item hatches once, answering whether the
/// controller's block entity is still there.
fn pump_hatches(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(controller) = host.block_entity(level, pos) else {
        return false;
    };
    let kinds = {
        let base: &dyn Host = &*host;
        controller
            .data(base)
            .map(|nbt| be_hatch_kinds(&nbt))
            .unwrap_or_default()
    };
    if kinds.iter().all(Option::is_none) {
        return true;
    }
    let offsets: Vec<[i32; 3]> = hatch_members().map(|member| member.offset).collect();
    let seal = host.transaction_open();
    {
        let transaction = seal.transaction();
        for (index, kind) in kinds.iter().enumerate() {
            let Some(kind) = *kind else {
                continue;
            };
            let Some(offset) = offsets.get(index) else {
                continue;
            };
            let hatch_pos = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
            let Some(hatch) = host.block_entity(level, hatch_pos) else {
                continue;
            };
            match kind {
                HatchKind::ItemInput | HatchKind::ItemOutput => {
                    pump_item(host, transaction, controller, hatch, kind);
                }
                HatchKind::EnergyHatch { .. } => pump_energy(host, controller, hatch, kind),
                HatchKind::FluidInput | HatchKind::FluidOutput => {}
            }
        }
    }
    host.transaction_close(&seal, true);
    true
}

/// Moves energy between one energy hatch and the controller's own buffer once a
/// tick: an input hatch fills the controller, an output hatch drains it.
///
/// Upstream's electric multiblocks draw straight out of the hatches'
/// `EnergyComponent`s (`AbstractElectricCraftingMultiblockBlockEntity.consumeEu`);
/// this port's controller keeps the run's buffer itself, so the same energy is
/// moved into it here — through the saved `energy` key, which is the store the
/// declared capability reads and the tick reads.
fn pump_energy(
    host: &mut dyn ServerHost,
    controller: BlockEntityRef,
    hatch: BlockEntityRef,
    kind: HatchKind,
) {
    let capacity = kind.capacity_fe();
    if capacity == 0 {
        return;
    }
    let (hatch_energy, controller_energy) = {
        let base: &dyn Host = &*host;
        let (Some(hatch_nbt), Some(controller_nbt)) = (hatch.data(base), controller.data(base))
        else {
            return;
        };
        (
            be_int(&hatch_nbt, "energy").clamp(0, capacity),
            be_int(&controller_nbt, "energy").clamp(0, COKE_CAPACITY_FE),
        )
    };
    let moved = if kind.is_input() {
        move_energy_count(hatch_energy, controller_energy, COKE_CAPACITY_FE, i32::MAX)
    } else {
        move_energy_count(controller_energy, hatch_energy, capacity, i32::MAX)
    };
    if moved <= 0 {
        return;
    }
    let (from, from_after, to, to_after) = if kind.is_input() {
        (
            hatch,
            hatch_energy - moved,
            controller,
            controller_energy + moved,
        )
    } else {
        (
            controller,
            controller_energy - moved,
            hatch,
            hatch_energy + moved,
        )
    };
    // Only the `energy` key is merged, so the hatch's or the controller's other
    // keys (the run, `formed`, the hatch layout) stay as they are.
    let mut source = Compound::new();
    source.insert("energy".into(), Tag::Int(from_after));
    let _ = from.merge_data(host, source);
    let mut target = Compound::new();
    target.insert("energy".into(), Tag::Int(to_after));
    let _ = to.merge_data(host, target);
}

/// Moves one stack between one item hatch and the controller's internal slots:
/// a whole stack into an empty slot, the free room into a stack of the same
/// item (`merge_count`), nothing into another item.
fn pump_item(
    host: &mut dyn ServerHost,
    transaction: &Transaction,
    controller: BlockEntityRef,
    hatch: BlockEntityRef,
    kind: HatchKind,
) {
    // An input hatch feeds the controller's input slot; an output hatch drains
    // the controller's output slot. Both are one slot on the hatch's side.
    let (from, from_slot, to, to_slot) = match kind {
        HatchKind::ItemInput => (hatch, 0, controller, COKE_INPUT_SLOT),
        HatchKind::ItemOutput => (controller, COKE_OUTPUT_SLOT, hatch, 0),
        _ => return,
    };
    // Plan under a shared borrow; the writes need the host mutably.
    struct Move {
        from: BlockEntityRef,
        from_slot: u32,
        to: BlockEntityRef,
        to_slot: u32,
        entry: ItemKey,
        held: u32,
        source_left: u32,
        moved: u32,
    }
    let plan = {
        let base: &dyn Host = &*host;
        let Some(source) = from.item_slot(base, from_slot).ok().flatten() else {
            return;
        };
        let entry = source.item();
        let count = source.count();
        let target = to.item_slot(base, to_slot).ok().flatten();
        let held = target.as_ref().map(|stack| stack.count()).unwrap_or(0);
        // `merge_count` takes ids; the keys are what the stacks are built from.
        let source_id = entry.id(base);
        let target_id = target
            .as_ref()
            .map(|stack| stack.item().id(base))
            .unwrap_or_default();
        let stack_size = base.max_stack_size(entry).unwrap_or(STACK_SIZE);
        let moved = merge_count(
            (&source_id, count),
            target.as_ref().map(|_| (target_id.as_str(), held)),
            stack_size,
        );
        if moved == 0 {
            return;
        }
        Move {
            from,
            from_slot,
            to,
            to_slot,
            entry,
            held,
            source_left: count - moved,
            moved,
        }
    };
    let source_after = (plan.source_left > 0)
        .then(|| ItemStack::new(plan.entry, plan.source_left))
        .flatten();
    let target_after = ItemStack::new(plan.entry, plan.held + plan.moved);
    let _ = plan
        .from
        .set_item_slot(host, transaction, plan.from_slot, source_after);
    let _ = plan
        .to
        .set_item_slot(host, transaction, plan.to_slot, target_after);
    let _ = plan.from.set_changed(host);
    let _ = plan.to.set_changed(host);
}

/// The block id at `pos` in a read-only level (the `block_changed` view).
fn level_block(level: &dyn LevelHost, pos: [i32; 3]) -> Option<&str> {
    level.state_block(level.block_state(pos)?)
}

/// The shape match's view of a level, which answers absolute positions.
struct LevelShell<'a> {
    level: &'a dyn LevelHost,
}

impl Shell for LevelShell<'_> {
    fn block_at(&self, pos: [i32; 3]) -> Option<String> {
        level_block(self.level, pos).map(str::to_owned)
    }
}

/// The same view over a `LevelRef`, for the commands (which hold a `Host` and a
/// dimension rather than a [`LevelHost`]).
struct RefShell<'a> {
    host: &'a dyn Host,
    level: LevelRef,
}

impl Shell for RefShell<'_> {
    fn block_at(&self, pos: [i32; 3]) -> Option<String> {
        let state = self.level.block_state(self.host, pos)?;
        self.host.block_state_string(state)
    }
}

/// A roll seed from the machine's position and buffer, which change as a run goes on.
fn roll_seed(pos: [i32; 3], energy: i32) -> u64 {
    (u64::from(pos[0] as u32) << 40)
        ^ (u64::from(pos[1] as u32) << 20)
        ^ u64::from(pos[2] as u32)
        ^ (u64::from(energy as u32) << 8)
}

/// A roll in `0..PROBABILITY_SCALE` (SplitMix64's finaliser over the seed).
fn next_roll(seed: &mut u64) -> u32 {
    *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut value = *seed;
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^= value >> 31;
    u32::try_from(value % u64::from(PROBABILITY_SCALE)).unwrap_or(0)
}

/// Answers the command's source, as vanilla's success feedback does.
fn say(host: &mut dyn ServerHost, line: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(line.into()));
}

/// The block position argument, as the plain coordinates the runtime works in.
///
/// The variant carries the three coordinates itself, so this is a copy of an array, not the
/// construction of an SDK type. The generated `uses.json` nevertheless records
/// `type:BlockPos built: full` here, because it is a source-text scan and resolves the variant's
/// name against the SDK's `BlockPos`: the same class of false entry as the `Recipe` one that
/// `notes.md` §"Registry fit-gate repair" records, and harmless for the same kind of reason —
/// `BlockPos` is constructible and has the same three fields at the previous build, so
/// `fits --build 0b14f8a` is green (see `sdk-fits-next.log`).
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

/// The string argument `name` of a command, if it carries one.
fn word(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name)? {
        CommandArgumentValue::String(value) => Some(value.clone()),
        _ => None,
    }
}

/// The block entity the command's `pos` names, in the command's own execution level.
fn entity_at(
    host: &dyn Host,
    command: &CommandInvocation,
    pos: [i32; 3],
) -> Option<BlockEntityRef> {
    let dimension = command.dimension.id(host)?;
    let level = host.level(&dimension)?;
    host.block_entity(level, pos)
}

/// Whether the block entity is this slice's machine, answering its id when it is.
fn machine_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_macerator(&id).then_some(id)
}

/// Whether the block entity is a steam machine, answering its id and which of
/// the pair it is (`true` = bronze macerator, `false` = bronze furnace).
fn steam_machine(host: &dyn Host, entity: BlockEntityRef) -> Option<(String, bool)> {
    let id = entity.kind(host)?.id(host);
    if is_bronze_macerator(&id) {
        Some((id, true))
    } else if is_bronze_furnace(&id) {
        Some((id, false))
    } else {
        None
    }
}

/// Whether the block entity is the coke oven's controller, answering its id when it is.
fn oven_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_coke_oven(&id).then_some(id)
}

/// Whether the block entity is the electric mixer, answering its id when it is.
fn mixer_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_electric_mixer(&id).then_some(id)
}

/// Whether the block entity is a steam mixer, answering its id and tier.
fn steam_mixer(host: &dyn Host, entity: BlockEntityRef) -> Option<(String, SteamMixerTier)> {
    let id = entity.kind(host)?.id(host);
    steam_mixer_tier(&id).map(|tier| (id, tier))
}

/// Whether the block entity is the electric compressor, answering its id.
fn compressor_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_electric_compressor(&id).then_some(id)
}

/// Whether the block entity is a steam compressor, answering its id and tier.
fn steam_compressor(
    host: &dyn Host,
    entity: BlockEntityRef,
) -> Option<(String, SteamCompressorTier)> {
    let id = entity.kind(host)?.id(host);
    steam_compressor_tier(&id).map(|tier| (id, tier))
}

/// Whether the block entity is the electric wiremill, answering its id.
fn wiremill_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_electric_wiremill(&id).then_some(id)
}

/// Whether the block entity is a steam wiremill, answering its id and tier.
fn steam_wiremill(host: &dyn Host, entity: BlockEntityRef) -> Option<(String, SteamWiremillTier)> {
    let id = entity.kind(host)?.id(host);
    steam_wiremill_tier(&id).map(|tier| (id, tier))
}

/// Whether the block entity is the electric cutting machine, answering its id.
fn cutting_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_electric_cutting_machine(&id).then_some(id)
}

/// Whether the block entity is a steam cutting machine, answering its id and tier.
fn steam_cutting(host: &dyn Host, entity: BlockEntityRef) -> Option<(String, SteamCuttingTier)> {
    let id = entity.kind(host)?.id(host);
    steam_cutting_tier(&id).map(|tier| (id, tier))
}

/// Whether the block entity is the electric packer, answering its id.
fn packer_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_electric_packer(&id).then_some(id)
}

/// Whether the block entity is a steam packer, answering its id and tier.
fn steam_packer(host: &dyn Host, entity: BlockEntityRef) -> Option<(String, SteamPackerTier)> {
    let id = entity.kind(host)?.id(host);
    steam_packer_tier(&id).map(|tier| (id, tier))
}

/// Whether the block entity is the electric unpacker, answering its id.
fn unpacker_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_electric_unpacker(&id).then_some(id)
}

/// Whether the block entity is the electric polarizer, answering its id.
fn polarizer_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_electric_polarizer(&id).then_some(id)
}

/// Whether the block entity is the electric furnace, answering its id.
fn electric_furnace_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_electric_furnace(&id).then_some(id)
}

/// Whether the block entity is the electrolyzer, answering its id.
fn electrolyzer_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_electrolyzer(&id).then_some(id)
}

/// Whether the block entity is the centrifuge, answering its id.
fn centrifuge_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_centrifuge(&id).then_some(id)
}

/// Whether the block entity is the distillery, answering its id.
fn distillery_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_distillery(&id).then_some(id)
}

/// Whether the block entity is the chemical reactor, answering its id.
fn chemical_reactor_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_chemical_reactor(&id).then_some(id)
}

/// The assembler's id, if the block entity is one.
fn assembler_id(host: &dyn Host, entity: BlockEntityRef) -> Option<String> {
    let id = entity.kind(host)?.id(host);
    is_assembler(&id).then_some(id)
}

/// Whether the block entity is a steam unpacker, answering its id and tier.
fn steam_unpacker(host: &dyn Host, entity: BlockEntityRef) -> Option<(String, SteamUnpackerTier)> {
    let id = entity.kind(host)?.id(host);
    steam_unpacker_tier(&id).map(|tier| (id, tier))
}

/// Whether the block entity is an energy hatch, answering its kind when it is.
fn energy_hatch_kind(host: &dyn Host, entity: BlockEntityRef) -> Option<HatchKind> {
    let id = entity.kind(host)?.id(host);
    HatchKind::from_block(&id).filter(|kind| kind.is_energy())
}

/// The hatch block ids of a saved layout, without the namespace, in the shell's
/// own order: `bronze_item_input_hatch, lv_energy_input_hatch`.
fn chunk_names(kinds: &[Option<HatchKind>]) -> String {
    kinds
        .iter()
        .flatten()
        .map(|kind| kind.block().trim_start_matches("modern_industrialization:"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `/modern_industrialization recipes`: the coke oven's recipe kind, as another
/// mod reads it. `Host::recipes_of_type` is the call the add-on makes; printing
/// the ids and the files' JSON is the proof that the kind and its data are in
/// force in this world.
fn list_recipes(host: &mut dyn ServerHost) {
    let recipes = host.recipes_of_type(COKE_RECIPE_KIND);
    say(
        host,
        format!("{COKE_RECIPE_KIND}: {} recipes", recipes.len()),
    );
    for recipe in recipes.iter() {
        let json = recipe.json.to_string();
        say(host, format!("{} [{}] {json}", recipe.id, recipe.kind));
    }
}

/// `/modern_industrialization shape <pos>`: the matcher's 3×3×4 harness check.
/// The add-on `industrialization_overdrive` owns the pyrolyse oven's controller
/// and declares that shell in its own code; this command matches the same
/// template in the world so the parent's matcher, its per-position
/// `HatchFlags`, and its hatch kinds are proven at 3×3×4 before that slice.
fn match_shape(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(pos) = block_pos(command, "pos") else {
        say(host, "Usage: /modern_industrialization shape <x> <y> <z>");
        return;
    };
    let Some(dimension) = command.dimension.id(host) else {
        say(host, "No level for that position.");
        return;
    };
    let Some(level) = host.level(&dimension) else {
        say(host, "No level for that position.");
        return;
    };
    let members = pyrolyse_shape_fixture();
    let matched = match_shell(
        &RefShell {
            host: &*host,
            level,
        },
        pos,
        &members,
    );
    let now = level.game_time(&*host).unwrap_or(0);
    let formed = if matched.formed { "true" } else { "false" };
    // The kinds the hatch positions hold, so the readout names them and not only
    // their count (`lv_energy_input_hatch, bronze_item_input_hatch`).
    let names = matched
        .hatches
        .iter()
        .map(|(_, kind)| kind.block().trim_start_matches("modern_industrialization:"))
        .collect::<Vec<_>>()
        .join(", ");
    say(
        host,
        format!(
            "pyrolyse shape at {},{},{}: formed {formed}, missing {}, hatches {} [{names}] ({} members), t={now}",
            pos[0],
            pos[1],
            pos[2],
            matched.missing,
            matched.hatches.len(),
            members.len(),
        ),
    );
}

/// `/modern_industrialization info <pos>`: what the machine holds, its run, its overclock, and
/// for a multiblock its shell.
fn report(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(pos) = block_pos(command, "pos") else {
        say(host, "Usage: /modern_industrialization info <x> <y> <z>");
        return;
    };
    let Some(entity) = entity_at(host, command, pos) else {
        say(host, "No block entity there.");
        return;
    };
    let line = {
        let base: &dyn Host = host;
        let Some(nbt) = entity.data(base) else {
            say(host, "No block entity there.");
            return;
        };
        let now = entity
            .level(base)
            .and_then(|level| level.game_time(base))
            .unwrap_or(0);
        if let Some(id) = machine_id(base, entity) {
            let status: Status = macerator_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some(id) = mixer_id(base, entity) {
            let status: Status = mixer_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let water = mixer_water_mb(&nbt);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, water {water}/{MIXER_TANK_MB} mB, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some((id, tier)) = steam_mixer(base, entity) {
            let status = steam_mixer_state(&nbt, tier).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let capacity = tier.capacity_fe();
            let capacity_mb = capacity / FE_PER_EU;
            let water = mixer_water_mb(&nbt);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU, {}/{} mB steam), progress {}/1000, {fe_per_tick} FE/t, water {water}/{MIXER_TANK_MB} mB, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                capacity,
                eu,
                status.steam_mb,
                capacity_mb,
                status.progress_permille,
            )
        } else if let Some(id) = compressor_id(base, entity) {
            let status: Status = compressor_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some((id, tier)) = steam_compressor(base, entity) {
            let status = steam_compressor_state(&nbt, tier).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let capacity = tier.capacity_fe();
            let capacity_mb = capacity / FE_PER_EU;
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU, {}/{} mB steam), progress {}/1000, {fe_per_tick} FE/t, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                capacity,
                eu,
                status.steam_mb,
                capacity_mb,
                status.progress_permille,
            )
        } else if let Some(id) = wiremill_id(base, entity) {
            let status: Status = wiremill_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some((id, tier)) = steam_wiremill(base, entity) {
            let status = steam_wiremill_state(&nbt, tier).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let capacity = tier.capacity_fe();
            let capacity_mb = capacity / FE_PER_EU;
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU, {}/{} mB steam), progress {}/1000, {fe_per_tick} FE/t, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                capacity,
                eu,
                status.steam_mb,
                capacity_mb,
                status.progress_permille,
            )
        } else if let Some(id) = cutting_id(base, entity) {
            let state = cutting_state(&nbt, lubricant_mb_of(&nbt));
            let status = state.status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, active {active}, lubricant {}/{} mB, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
                state.lubricant_mb,
                CUTTING_TANK_MB,
            )
        } else if let Some((id, tier)) = steam_cutting(base, entity) {
            let state = steam_cutting_state(&nbt, tier, lubricant_mb_of(&nbt));
            let status = state.status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let capacity = tier.capacity_fe();
            let capacity_mb = capacity / FE_PER_EU;
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU, {}/{} mB steam), progress {}/1000, {fe_per_tick} FE/t, active {active}, lubricant {}/{} mB, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                capacity,
                eu,
                status.steam_mb,
                capacity_mb,
                status.progress_permille,
                state.lubricant_mb,
                CUTTING_TANK_MB,
            )
        } else if let Some(id) = packer_id(base, entity) {
            let status: Status = packer_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some(id) = unpacker_id(base, entity) {
            let status: Status = unpacker_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some(id) = polarizer_id(base, entity) {
            let status: Status = polarizer_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some(id) = electric_furnace_id(base, entity) {
            let status: Status = electric_furnace_state(&nbt, furnace_table(base)).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some(id) = electrolyzer_id(base, entity) {
            let status: Status = electrolyzer_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let fluids = tank_list(&nbt, ELECTROLYZER_TANK_MB);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, fluids {fluids}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some(id) = centrifuge_id(base, entity) {
            let status: Status = centrifuge_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let fluids = tank_list(&nbt, CENTRIFUGE_TANK_MB);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, fluids {fluids}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some(id) = distillery_id(base, entity) {
            let status: Status = distillery_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let fluids = tank_list(&nbt, DISTILLERY_TANK_MB);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, fluids {fluids}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some(id) = chemical_reactor_id(base, entity) {
            let status: Status = chemical_reactor_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let fluids = tank_list(&nbt, CHEMICAL_REACTOR_TANK_MB);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, fluids {fluids}, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some(id) = assembler_id(base, entity) {
            let state = assembler_state(&nbt);
            let status: Status = state.status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let fluids = tank_list(&nbt, ASSEMBLER_TANK_MB);
            let locked = match state.locked {
                Some(locked) => format!(", locked {locked}"),
                None => String::new(),
            };
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, efficiency {}/{}, fluids {fluids}, active {active}, t={now}{locked}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                CAPACITY_FE,
                eu,
                status.progress_permille,
                status.efficiency,
                status.max_efficiency,
            )
        } else if let Some((id, tier)) = steam_packer(base, entity) {
            let status = steam_packer_state(&nbt, tier).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let capacity = tier.capacity_fe();
            let capacity_mb = capacity / FE_PER_EU;
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU, {}/{} mB steam), progress {}/1000, {fe_per_tick} FE/t, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                capacity,
                eu,
                status.steam_mb,
                capacity_mb,
                status.progress_permille,
            )
        } else if let Some((id, tier)) = steam_unpacker(base, entity) {
            let status = steam_unpacker_state(&nbt, tier).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let capacity = tier.capacity_fe();
            let capacity_mb = capacity / FE_PER_EU;
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU, {}/{} mB steam), progress {}/1000, {fe_per_tick} FE/t, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                capacity,
                eu,
                status.steam_mb,
                capacity_mb,
                status.progress_permille,
            )
        } else if let Some((id, macerator)) = steam_machine(base, entity) {
            let status = steam_state(&nbt, macerator, base).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU, {}/{} mB steam), progress {}/1000, {fe_per_tick} FE/t, active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                STEAM_CAPACITY_FE,
                eu,
                status.steam_mb,
                STEAM_CAPACITY_MB,
                status.progress_permille,
            )
        } else if let Some(id) = oven_id(base, entity) {
            let status = oven_state(&nbt).status();
            let active = status.active.unwrap_or("none");
            let eu = status.energy / FE_PER_EU;
            let fe_per_tick = status.recipe_max_eu * i64::from(FE_PER_EU);
            let formed = if status.formed { "true" } else { "false" };
            let kinds = be_hatch_kinds(&nbt);
            let hatches = kinds.iter().flatten().count();
            // The shell's hatch layout as the match recorded it: the kind at each
            // hatchable position, so the readout names what the shell holds.
            let names = chunk_names(&kinds);
            format!(
                "{id} at {},{},{}: {}/{} FE ({} EU), progress {}/1000, {fe_per_tick} FE/t, formed {formed}, missing {}, hatches {hatches} [{names}], active {active}, t={now}",
                pos[0],
                pos[1],
                pos[2],
                status.energy,
                COKE_CAPACITY_FE,
                eu,
                status.progress_permille,
                status.missing,
            )
        } else if let Some(kind) = energy_hatch_kind(base, entity) {
            // An energy hatch's own buffer, at its tier's capacity; the harness
            // control and the shell are the other two ways to see it.
            let id = entity
                .kind(base)
                .map(|key| key.id(base))
                .unwrap_or_default();
            let capacity = kind.capacity_fe();
            let energy = be_int(&nbt, "energy").clamp(0, capacity);
            let eu = energy / FE_PER_EU;
            format!(
                "{id} at {},{},{}: {energy}/{capacity} FE ({eu} EU), t={now}",
                pos[0], pos[1], pos[2],
            )
        } else {
            say(
                host,
                "That block entity is not one of this port's machines.",
            );
            return;
        }
    };
    say(host, line);
}

/// What a harness control changes.
#[derive(Clone, Copy)]
enum Alter {
    Energy,
    Efficiency,
}

/// `/modern_industrialization energy|efficiency`: the harness controls. Both refuse a block
/// entity that is not this machine, so another mod's data is never touched.
fn set(host: &mut dyn ServerHost, command: &CommandInvocation, alter: Alter) {
    let usage = match alter {
        Alter::Energy => "Usage: /modern_industrialization energy <amount> <x> <y> <z>",
        Alter::Efficiency => "Usage: /modern_industrialization efficiency <amount> <x> <y> <z>",
    };
    let (Some(pos), Some(amount)) = (block_pos(command, "pos"), integer(command, "amount")) else {
        say(host, usage);
        return;
    };
    let Some(entity) = entity_at(host, command, pos) else {
        say(host, "No block entity there.");
        return;
    };
    let base: &dyn Host = host;
    let is_oven = oven_id(base, entity).is_some();
    let hatch = energy_hatch_kind(base, entity);
    let steam = steam_machine(base, entity);
    let steam_mixer = steam_mixer(base, entity);
    let steam_compressor = steam_compressor(base, entity);
    let compressor = compressor_id(base, entity).is_some();
    let steam_wiremill = steam_wiremill(base, entity);
    let wiremill = wiremill_id(base, entity).is_some();
    let steam_cutting = steam_cutting(base, entity);
    let cutting = cutting_id(base, entity).is_some();
    let steam_packer = steam_packer(base, entity);
    let packer = packer_id(base, entity).is_some();
    let steam_unpacker = steam_unpacker(base, entity);
    let unpacker = unpacker_id(base, entity).is_some();
    let polarizer = polarizer_id(base, entity).is_some();
    let electric_furnace = electric_furnace_id(base, entity).is_some();
    let electrolyzer = electrolyzer_id(base, entity).is_some();
    let centrifuge = centrifuge_id(base, entity).is_some();
    let distillery = distillery_id(base, entity).is_some();
    let chemical_reactor = chemical_reactor_id(base, entity).is_some();
    let assembler = assembler_id(base, entity).is_some();
    let mixer = mixer_id(base, entity).is_some();
    // `energy` fills either machine's buffer, a steam machine's slot or an energy
    // hatch's; `efficiency` is the electric machines' overclock only (the
    // macerator's and the mixer's — the coke oven has none, upstream's steam
    // tier caps its rate at its own 2 EU/t — the steam pair has none either,
    // and a hatch has no run at all).
    if machine_id(base, entity).is_none()
        && !is_oven
        && hatch.is_none()
        && steam.is_none()
        && steam_mixer.is_none()
        && steam_compressor.is_none()
        && steam_wiremill.is_none()
        && steam_cutting.is_none()
        && steam_packer.is_none()
        && steam_unpacker.is_none()
        && !compressor
        && !wiremill
        && !cutting
        && !packer
        && !unpacker
        && !polarizer
        && !electric_furnace
        && !electrolyzer
        && !centrifuge
        && !distillery
        && !chemical_reactor
        && !assembler
        && !mixer
    {
        say(
            host,
            "That block entity is not one of this port's machines; nothing was changed.",
        );
        return;
    }
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    if matches!(alter, Alter::Efficiency)
        && (is_oven
            || hatch.is_some()
            || steam.is_some()
            || steam_mixer.is_some()
            || steam_compressor.is_some()
            || steam_wiremill.is_some()
            || steam_cutting.is_some()
            || steam_packer.is_some()
            || steam_unpacker.is_some())
    {
        say(
            host,
            "That block entity is not an electric macerator; nothing was changed.",
        );
        return;
    }
    // Only the keys the control changes are merged, so the run in progress and any key another
    // mod keeps on this block entity stay as they are.
    let mut patch = Compound::new();
    let after = if let Some(kind) = hatch {
        match alter {
            // An energy hatch's buffer is its tier's: the control fills it, and the
            // tier's own capacity is what it can hold (`EnergyHatch`'s
            // `30 * 20 * tier.eu`).
            Alter::Energy => {
                let after = amount.clamp(0, kind.capacity_fe());
                patch.insert("energy".into(), Tag::Int(after));
                after
            }
            Alter::Efficiency => 0,
        }
    } else if let Some((_, tier)) = steam_mixer {
        let mut state = steam_mixer_state(&nbt, tier);
        match alter {
            Alter::Energy => {
                state.energy = 0;
                state.insert_fe(amount.max(0))
            }
            Alter::Efficiency => 0,
        }
    } else if let Some((_, tier)) = steam_unpacker {
        let mut state = steam_unpacker_state(&nbt, tier);
        match alter {
            Alter::Energy => {
                state.energy = 0;
                state.insert_fe(amount.max(0))
            }
            Alter::Efficiency => 0,
        }
    } else if let Some((_, tier)) = steam_packer {
        let mut state = steam_packer_state(&nbt, tier);
        match alter {
            Alter::Energy => {
                state.energy = 0;
                state.insert_fe(amount.max(0))
            }
            Alter::Efficiency => 0,
        }
    } else if let Some((_, tier)) = steam_cutting {
        let mut state = steam_cutting_state(&nbt, tier, lubricant_mb_of(&nbt));
        match alter {
            Alter::Energy => {
                state.energy = 0;
                state.insert_fe(amount.max(0))
            }
            Alter::Efficiency => 0,
        }
    } else if let Some((_, tier)) = steam_wiremill {
        let mut state = steam_wiremill_state(&nbt, tier);
        match alter {
            Alter::Energy => {
                state.energy = 0;
                state.insert_fe(amount.max(0))
            }
            Alter::Efficiency => 0,
        }
    } else if let Some((_, tier)) = steam_compressor {
        let mut state = steam_compressor_state(&nbt, tier);
        match alter {
            Alter::Energy => {
                state.energy = 0;
                state.insert_fe(amount.max(0))
            }
            Alter::Efficiency => 0,
        }
    } else if let Some((_, macerator)) = steam {
        let mut state = steam_state(&nbt, macerator, base);
        match alter {
            Alter::Energy => {
                state.energy = 0;
                state.insert_fe(amount.max(0))
            }
            Alter::Efficiency => 0,
        }
    } else if is_oven {
        let mut state = oven_state(&nbt);
        match alter {
            Alter::Energy => {
                state.energy = 0;
                state.insert_fe(amount.max(0))
            }
            Alter::Efficiency => 0,
        }
    } else {
        let mut state = macerator_state(&nbt);
        match alter {
            Alter::Energy => {
                // Set the buffer: empty it, then take as much as its capacity lets in.
                state.energy = 0;
                state.insert_fe(amount.max(0))
            }
            Alter::Efficiency => {
                state.efficiency = amount.max(0);
                state.max_efficiency = state.max_efficiency.max(state.efficiency);
                patch.insert("efficiencyTicks".into(), Tag::Int(state.efficiency));
                patch.insert("maxEfficiencyTicks".into(), Tag::Int(state.max_efficiency));
                state.efficiency
            }
        }
    };
    if matches!(alter, Alter::Energy) {
        patch.insert("energy".into(), Tag::Int(after));
    }
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    match alter {
        Alter::Energy => say(
            host,
            format!(
                "Energy set to {after} FE at {},{},{}.",
                pos[0], pos[1], pos[2]
            ),
        ),
        Alter::Efficiency => say(
            host,
            format!(
                "Efficiency set to {after} ticks at {},{},{}.",
                pos[0], pos[1], pos[2]
            ),
        ),
    }
}

/// `/modern_industrialization fluid`: the harness control for a machine's
/// input tanks. It writes one input tank of the saved `fluids` list — the
/// same store the tick consumes from and the game's fluid capability fills
/// in play — clamped to the tank's size, and refuses any block entity that
/// is not a fluid machine of this port.
///
/// `[tank:integer]` picks the input tank (default 0); `[fluid:id]` names
/// the fluid (default: the machine's usual one). The chemical reactor needs
/// both, because a row can take up to three different fluids.
fn set_fluid(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(amount)) = (block_pos(command, "pos"), integer(command, "amount")) else {
        say(
            host,
            "Usage: /modern_industrialization fluid <amount> <x> <y> <z> [tank] [fluid]",
        );
        return;
    };
    let tank = integer(command, "tank").unwrap_or(0).max(0) as usize;
    let named = word(command, "fluid");
    let Some(entity) = entity_at(host, command, pos) else {
        say(host, "No block entity there.");
        return;
    };
    let base: &dyn Host = host;
    let is_cutting = cutting_id(base, entity).is_some() || steam_cutting(base, entity).is_some();
    let electrolyzer_tank = electrolyzer_id(base, entity).is_some();
    let centrifuge_tank = centrifuge_id(base, entity).is_some();
    let distillery_tank = distillery_id(base, entity).is_some();
    let chemical_reactor_tank = chemical_reactor_id(base, entity).is_some();
    let assembler_tank = assembler_id(base, entity).is_some();
    if mixer_id(base, entity).is_none()
        && steam_mixer(base, entity).is_none()
        && !is_cutting
        && !electrolyzer_tank
        && !centrifuge_tank
        && !distillery_tank
        && !chemical_reactor_tank
        && !assembler_tank
    {
        say(
            host,
            "That block entity is not a mixer, cutting machine, electrolyzer, centrifuge, distillery, chemical reactor or assembler; nothing was changed.",
        );
        return;
    }
    let Some(nbt) = entity.data(base) else {
        say(host, "No block entity there.");
        return;
    };
    // The cutting machine's tank holds lubricant (1 mB a run); the
    // mixer's first tank and the electrolyzer's input tank hold water;
    // the centrifuge's input tank holds naphtha (its wax row); the
    // distillery's input tank holds sugar solution (its ethanol row).
    // The chemical reactor has three input tanks, filled by name.
    let (default_fluid, tank_mb, tank_count, input_tanks, default_display) = if is_cutting {
        (LUBRICANT, CUTTING_TANK_MB, 1, 1, LUBRICANT)
    } else if electrolyzer_tank {
        (
            "minecraft:water",
            ELECTROLYZER_TANK_MB,
            ELECTROLYZER_TANKS,
            ELECTROLYZER_FIRST_OUTPUT_TANK,
            "water",
        )
    } else if centrifuge_tank {
        (
            "modern_industrialization:naphtha",
            CENTRIFUGE_TANK_MB,
            CENTRIFUGE_TANKS,
            CENTRIFUGE_FIRST_OUTPUT_TANK,
            "naphtha",
        )
    } else if distillery_tank {
        (
            "modern_industrialization:sugar_solution",
            DISTILLERY_TANK_MB,
            DISTILLERY_TANKS,
            DISTILLERY_FIRST_OUTPUT_TANK,
            "sugar solution",
        )
    } else if chemical_reactor_tank {
        (
            "minecraft:water",
            CHEMICAL_REACTOR_TANK_MB,
            CHEMICAL_REACTOR_TANKS,
            CHEMICAL_REACTOR_FIRST_OUTPUT_TANK,
            "water",
        )
    } else if assembler_tank {
        (
            "modern_industrialization:soldering_alloy",
            ASSEMBLER_TANK_MB,
            ASSEMBLER_TANKS,
            ASSEMBLER_TANKS,
            "soldering alloy",
        )
    } else {
        (
            "minecraft:water",
            MIXER_TANK_MB,
            MIXER_TANKS,
            MIXER_FIRST_OUTPUT_TANK,
            "water",
        )
    };
    if tank >= input_tanks {
        say(
            host,
            format!("Tank {tank} is not an input tank; nothing was changed."),
        );
        return;
    }
    let (fluid_name, fluid_display) = match named {
        Some(fluid) => (fluid.clone(), fluid),
        None => (default_fluid.to_owned(), default_display.to_owned()),
    };
    let mut tanks = read_fluids(&nbt);
    tanks.resize(tank_count, (String::new(), 0));
    let after = amount.clamp(0, tank_mb);
    tanks[tank] = if after > 0 {
        (fluid_name, after)
    } else {
        (String::new(), 0)
    };
    // The patch carries the whole list, tank numbers in place, as
    // `write_fluids` writes it into a tick's compound.
    let mut patch = Compound::new();
    patch.insert("fluids".into(), fluids_tag(&tanks));
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!(
            "Fluid set to {after} mB {fluid_display} in tank {tank} at {},{},{}.",
            pos[0], pos[1], pos[2]
        ),
    );
}

/// `/modern_industrialization lock <recipe> <pos>`: the harness stand-in for
/// upstream's GUI recipe lock. Saves the recipe id on an assembler's block
/// entity; while it is set the assembler starts only that row.
fn lock_recipe(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let (Some(pos), Some(recipe)) = (block_pos(command, "pos"), word(command, "recipe")) else {
        say(
            host,
            "Usage: /modern_industrialization lock <recipe-id> <x> <y> <z>",
        );
        return;
    };
    let Some(entity) = entity_at(host, command, pos) else {
        say(host, "No block entity there.");
        return;
    };
    let base: &dyn Host = host;
    if assembler_id(base, entity).is_none() {
        say(
            host,
            "That block entity is not an assembler; nothing was changed.",
        );
        return;
    }
    if assembler_recipe(&recipe).is_none() {
        say(
            host,
            format!("No assembler recipe {recipe}; nothing was changed."),
        );
        return;
    }
    let mut patch = Compound::new();
    patch.insert("lockedRecipe".into(), Tag::String(recipe.as_str().into()));
    if entity.merge_data(host, patch).is_err() {
        say(host, "No block entity there.");
        return;
    }
    say(
        host,
        format!(
            "Locked recipe {recipe} at {},{},{}.",
            pos[0], pos[1], pos[2]
        ),
    );
}
