// The pure core of Modern Industrialization slice 1: the electric macerator's
// energy buffer, recipe matching, tick and overclock.
//
// This exact file is the standalone `horizon-modern_industrialization` library
// and, injected by horizon-mixins, the `crate::game::modern_industrialization`
// module of the staged game. It has no game types: the block entity glue passes
// in the container's slots through [`Slots`] and the RNG through a closure, and
// reads back the stored FE, the progress and the efficiency ticks.
//
// The numbers are Modern Industrialization 2.5.12's own, read from the jar and
// from tag 2.5.12 of `AztechMC/Modern-Industrialization`:
//
// - `MachineTier.LV` is `maxEu 32`, `baseEu 8` and `getMaxStoredEu = maxEu * 100
//   = 3200 EU` (`machines/init/MachineTier.java`), and
//   `SingleBlockCraftingMachines.registerMachineTiers` builds the electric
//   macerator with `MachineTier.LV, 3200`, one item input and four item outputs.
// - `CrafterComponent` consumes `recipeMaxEu` EU a tick until
//   `usedEnergy == eu * duration`, takes the inputs when the recipe starts, and
//   puts the outputs when it ends; `getRecipeMaxEu` is
//   `min(totalEu, min(max(baseEu, recipeEu) + efficiency * totalEu / 600, maxEu))`
//   and one finished recipe adds an efficiency tick, a tick that used less than
//   the maximum removes one (`machines/components/CrafterComponent.java`).
// - The mod's own default conversion is **1 EU = 10 FE** (2.3.2 changelog: "Make
//   the ratio between EU and FE configurable. Default: 1 EU = 10 FE"), so this
//   port stores FE and converts at that ratio: 3200 EU = 32,000 FE, 8 EU/t = 80
//   FE/t, 32 EU/t = 320 FE/t.

/// The mod's own EU to FE ratio: 1 EU = 10 FE (MI 2.3.2's configurable default).
pub const FE_PER_EU: i32 = 10;

/// The LV tier's buffer: `MachineTier.LV.getMaxStoredEu()` (32 x 100 EU).
pub const CAPACITY_FE: i32 = 3_200 * FE_PER_EU;

/// The LV tier's base rate, EU a tick (`MachineTier.LV.getBaseEu()`).
pub const BASE_EU: i32 = 8;

/// The LV tier's ceiling, EU a tick (`MachineTier.LV.getMaxEu()`).
pub const MAX_EU: i32 = 32;

/// The divisor an overclock tick adds `totalEu / OVERCLOCK_DIVISOR` of
/// (`CrafterComponent.getRecipeMaxEu`: `20 * 30`).
pub const OVERCLOCK_DIVISOR: i64 = 20 * 30;

/// The electric macerator's item output slots (`registerMachineTiers(.., 1, 4, ..)`).
pub const OUTPUT_SLOTS: usize = 4;

/// A stack's capacity in a slot (`ConfigurableItemStack`'s default 64).
pub const STACK_SIZE: u32 = 64;

/// Probabilities are kept in ten-thousandths; this value is certainty.
pub const PROBABILITY_SCALE: u32 = 10_000;

/// The slice's one block id (`SingleBlockCraftingMachines`, TIER_ELECTRIC). The
/// hook helpers compare a block entity's own `id` with it, so a command or a
/// tick never reads or writes this machine's keys in another mod's entity.
pub const MACERATOR_ID: &str = "modern_industrialization:electric_macerator";

/// Whether a block entity is this slice's machine. `/modern_industrialization
/// energy` and `… efficiency` accept a position, not a block, so they must
/// check the entity at it before writing macerator state; the tick and the
/// template hooks already key on the block's id.
#[must_use]
pub fn is_macerator(entity_id: &str) -> bool {
    entity_id == MACERATOR_ID
}

/// One item requirement of a recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input {
    /// The item id the machine matches on (`minecraft:stone`).
    pub item: &'static str,
    /// How many of it one recipe run takes.
    pub amount: u32,
}

/// One item result of a recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Output {
    /// The item id given.
    pub item: &'static str,
    /// How many are given when the output lands.
    pub amount: u32,
    /// The chance it lands, in ten-thousandths; [`PROBABILITY_SCALE`] is certain.
    pub permille: u32,
}

/// One macerator recipe, as the mod's datapack holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MachineRecipe {
    /// A stable id, saved in the block entity's compound.
    pub id: &'static str,
    /// EU a tick, before the tier's base rate and the overclock (`eu`).
    pub eu: i32,
    /// Ticks at `eu` before the overclock (`duration`).
    pub duration: i32,
    /// What one run takes, at the start.
    pub inputs: &'static [Input],
    /// What one run gives, at the end.
    pub outputs: &'static [Output],
}

impl MachineRecipe {
    /// The energy one run costs, `eu * duration`, overclock or not.
    pub fn total_eu(&self) -> i64 {
        i64::from(self.eu) * i64::from(self.duration)
    }
}

/// The slots a machine works on: the glue's container, or a test's bench.
///
/// The block entity keeps one input slot (`count`/`take`) and four output slots
/// (`room`/`put`), as upstream's `MachineInventoryComponent` does.
pub trait Slots {
    /// How many of `item` the input slot holds.
    fn count(&self, item: &str) -> u32;
    /// Takes up to `amount` of `item` from the input slot, answering how many.
    fn take(&mut self, item: &str, amount: u32) -> u32;
    /// How many of `amount` fit in the output slots, without changing them.
    fn room(&self, item: &str, amount: u32) -> u32;
    /// Puts `amount` into the output slots, answering how many did not fit.
    fn put(&mut self, item: &str, amount: u32) -> u32;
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

/// What `/modern_industrialization info` prints.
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

/// The electric macerator's state: the buffer, the run in progress and the
/// overclock ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Macerator {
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

/// The recipe with this id, if the table holds it.
pub fn recipe(id: &str) -> Option<&'static MachineRecipe> {
    RECIPES.iter().find(|recipe| recipe.id == id)
}

/// `CrafterComponent.getRecipeMaxEu`: the EU a tick, with the tier's base rate
/// and the overclock ticks, never above the recipe's total or the tier's cap.
pub fn recipe_max_eu(recipe_eu: i32, total_eu: i64, efficiency: i32) -> i64 {
    let base = i64::from(BASE_EU).max(i64::from(recipe_eu));
    let overclocked = base + i64::from(efficiency) * total_eu / OVERCLOCK_DIVISOR;
    total_eu.min(overclocked.min(i64::from(MAX_EU)))
}

/// `CrafterComponent.getRecipeMaxEfficiencyTicks`: the overclock ticks at which
/// a recipe reaches `min(maxEu, totalEu)`.
pub fn max_efficiency_ticks(recipe: &MachineRecipe) -> i32 {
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

/// Whether a run can start now: every input is in the slot and every certain
/// output has room (`CrafterComponent.canStartRecipe`, without the locks).
pub fn can_start(recipe: &MachineRecipe, slots: &dyn Slots) -> bool {
    let inputs = combined(recipe.inputs.iter().map(|input| (input.item, input.amount)));
    if inputs
        .iter()
        .any(|(item, amount)| slots.count(item) < *amount)
    {
        return false;
    }
    let outputs = combined(
        recipe
            .outputs
            .iter()
            .filter(|output| output.permille >= PROBABILITY_SCALE)
            .map(|output| (output.item, output.amount)),
    );
    outputs
        .iter()
        .all(|(item, amount)| slots.room(item, *amount) >= *amount)
}

/// Adds requirements that name the same item (`amount` is a total, as upstream's
/// `remainingAmount` is).
fn combined<'a>(items: impl Iterator<Item = (&'a str, u32)>) -> Vec<(&'a str, u32)> {
    let mut needs: Vec<(&str, u32)> = Vec::new();
    for (item, amount) in items {
        match needs.iter_mut().find(|(name, _)| *name == item) {
            Some((_, total)) => *total += amount,
            None => needs.push((item, amount)),
        }
    }
    needs
}

/// Takes the inputs of a run (`CrafterComponent.takeItemInputs`).
fn take_inputs(recipe: &MachineRecipe, slots: &mut dyn Slots) {
    for input in recipe.inputs {
        slots.take(input.item, input.amount);
    }
}

/// Gives the outputs of a finished run, rolling each chance with `roll`
/// (`CrafterComponent.putItemOutputs`). `roll` answers 0..[`PROBABILITY_SCALE`].
pub fn apply_outputs(recipe: &MachineRecipe, slots: &mut dyn Slots, roll: &mut dyn FnMut() -> u32) {
    for output in recipe.outputs {
        if output.permille < PROBABILITY_SCALE && roll() >= output.permille {
            continue;
        }
        // Upstream inserts what fits and loses the rest (`putItemOutputs`
        // answers false and nothing retries); the start check keeps that
        // unreachable unless a player fills an output slot mid-run.
        let leftover = slots.put(output.item, output.amount);
        debug_assert_eq!(leftover, 0, "an output without room is lost");
    }
}

impl Macerator {
    /// The machine a saved compound describes; a recipe the table no longer
    /// holds resets the run, as upstream resets `usedEnergy` for a lost recipe.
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

    /// One server tick (`CrafterComponent.tickRecipe`): start a run if the
    /// buffer holds at least 1 EU, feed it `recipe_max_eu` EU, finish it, and
    /// move the overclock ticks.
    pub fn tick(&mut self, slots: &mut dyn Slots, roll: &mut dyn FnMut() -> u32) -> Tick {
        let mut started = false;

        // START. A warm machine only restarts its own recipe, as upstream's
        // `getRecipes` answers the active recipe while efficiency ticks remain.
        // `active` is only None when the machine is cold, so a set efficiency
        // without a run (the harness control, and a state upstream cannot
        // reach) still searches the table.
        if self.used_eu == 0 && self.energy >= FE_PER_EU {
            let locked = if self.efficiency > 0 {
                self.active.and_then(recipe)
            } else {
                None
            };
            let candidate = locked.or_else(|| {
                RECIPES
                    .iter()
                    .find(|recipe| recipe.eu <= MAX_EU && can_start(recipe, slots))
            });
            if let Some(found) = candidate
                && can_start(found, slots)
            {
                if self.active != Some(found.id) || self.efficiency == 0 {
                    self.max_efficiency = max_efficiency_ticks(found);
                    // `CrafterComponent` clamps the earned ticks to the new
                    // recipe's own maximum when the tier or recipe changes.
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                take_inputs(found, slots);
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
                    apply_outputs(found, slots, roll);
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

/// The macerator recipes this slice carries.
///
/// Generated from the pack jar by `tools/carry_recipes.py` (every `eu`,
/// `duration`, amount and probability is the jar's; each row's comment names its
/// file), restricted to the recipes whose inputs and outputs the pack already
/// has: the `vanilla_recipes/macerator/` set and the material recipes over
/// vanilla items. A `#c:` tag input became one row per item the tag holds in
/// this pack. Slice 6 grew the table with the crushed-dust chain (the six
/// `<mat>_crushed_dust` items whose dust this port registers: ore -> crushed
/// -> dust). Slice 7 added the four crushed -> dust rows the jar registers
/// for its other six pairs (bauxite, lignite coal, monazite, salt; chromium
/// and manganese crushed dusts have no macerator row in the jar). Slice 8
/// added the nine ore -> crushed rows over the registered MI ore blocks
/// (bauxite, lignite coal, monazite and salt in stone and deepslate, quartz
/// in stone; eu 2 x 100 to 3 crushed dust, quartz to 4). Slice 9 added the
/// 32 ingot -> dust and 8 raw-metal -> dust rows. Slice 10 added the fifteen
/// ore -> raw rows over the registered MI ore blocks (antimony, lead,
/// nickel, tin, tungsten, uranium in stone and deepslate; iridium,
/// platinum, titanium in stone only; eu 2 to 3 raw metal). Slice 11 added
/// the 25 double-ingot -> dust rows (eu 2, one `<mat>_double_ingot` to two
/// `<mat>_dust` certain). Slice 12 added the 29 plain plate -> dust rows
/// (eu 2, one `c:plates/<mat>` plate to one `<mat>_dust` certain; carbon_dust
/// registered with its plate). Slice 13 added the 10 gear -> dust rows
/// (eu 2, one `c:gears/<mat>` gear to two `<mat>_dust` certain). Slice 14
/// added the 10 bolt -> tiny-dust rows (eu 2, one `<mat>_bolt` to two
/// `<mat>_tiny_dust` certain, with the ten tiny dusts registered). Slice 15
/// added the 16 plain rod -> tiny-dust rows (eu 2, one `c:rods/<mat>` rod to
/// four `<mat>_tiny_dust` certain, with the six further tiny dusts
/// registered; `*_fuel_rod`/`cadmium_control_rod` items stay out). Slice 17
/// added the 10 plain wire -> tiny-dust rows (eu 2, one `<mat>_wire` to four
/// `<mat>_tiny_dust` certain, with the seven further tiny dusts registered;
/// `*_me_wire`/`*_fine_wire` items stay out). Slice 18 added the 10 plain
/// ring -> tiny-dust rows (eu 2, one `<mat>_ring` to four `<mat>_tiny_dust`
/// certain; every output already registered from slice 14). Slice 25 added
/// the 21 macerator-type dye rows from `vanilla_recipes/mixer/dye/` (eu 2 x
/// 100t, one vanilla item to one dye certain; lilac, peony, rose_bush and
/// sunflower make 2). Slice 26 added the jar's 6 remaining non-compat
/// macerator files (eu 2 x 100t each): coke and lignite coal to one
/// dust certain each, the 17 `minecraft:terracotta` members to 4
/// brick dust, the 48 `minecraft:logs` members to 12 wood pulp (the
/// item registered with this slice), `c:dusts/lapis` (this port's
/// lapis dust alone, as the jar's tag) to 1 blue dye and the 16
/// `minecraft:wool` members to 4 string. The 16 compat files stay
/// out. The mod's other macerator recipes need the remaining
/// material items, which this port does not register yet.
pub const RECIPES: &[MachineRecipe] = &[
    MachineRecipe {
        // vanilla_recipes/macerator/stone_to_cobblestone.json
        id: "modern_industrialization:stone_to_cobblestone",
        inputs: &[Input {
            item: "minecraft:stone",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:cobblestone",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/gravel.json
        id: "modern_industrialization:cobblestone_to_gravel",
        inputs: &[Input {
            item: "minecraft:cobblestone",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:gravel",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/sand.json
        id: "modern_industrialization:gravel_to_sand",
        inputs: &[Input {
            item: "minecraft:gravel",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:sand",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/sandstone_to_sand.json
        id: "modern_industrialization:sandstone_to_sand",
        inputs: &[Input {
            item: "minecraft:sandstone",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:sand",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/red_sandstone_to_sand.json
        id: "modern_industrialization:red_sandstone_to_red_sand",
        inputs: &[Input {
            item: "minecraft:red_sandstone",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:red_sand",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/cobbled_deepslate.json
        id: "modern_industrialization:deepslate_to_cobbled_deepslate",
        inputs: &[Input {
            item: "minecraft:deepslate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:cobbled_deepslate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/glowstone_dust.json
        id: "modern_industrialization:glowstone_to_glowstone_dust",
        inputs: &[Input {
            item: "minecraft:glowstone",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:glowstone_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/bone_meal_from_block.json
        id: "modern_industrialization:bone_block_to_bone_meal",
        inputs: &[Input {
            item: "minecraft:bone_block",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:bone_meal",
            amount: 9,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/bone_meal_from_bone.json
        id: "modern_industrialization:bone_to_bone_meal",
        inputs: &[Input {
            item: "minecraft:bone",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:bone_meal",
            amount: 6,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/blaze_dust.json
        id: "modern_industrialization:blaze_rod_to_blaze_powder",
        inputs: &[Input {
            item: "minecraft:blaze_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:blaze_powder",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/clay_ball.json
        id: "modern_industrialization:clay_to_clay_ball",
        inputs: &[Input {
            item: "minecraft:clay",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:clay_ball",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/sugar.json
        id: "modern_industrialization:sugar_cane_to_sugar",
        inputs: &[Input {
            item: "minecraft:sugar_cane",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:sugar",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/gilded_blackstone.json
        id: "modern_industrialization:gilded_blackstone_to_gold_nugget",
        inputs: &[Input {
            item: "minecraft:gilded_blackstone",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:gold_nugget",
            amount: 8,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/netherite_scrap.json
        id: "modern_industrialization:ancient_debris_to_netherite_scrap",
        inputs: &[Input {
            item: "minecraft:ancient_debris",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:netherite_scrap",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_block.json
        id: "modern_industrialization:bricks_to_brick_dust",
        inputs: &[Input {
            item: "minecraft:bricks",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/macerator/copper_ore_to_raw.json (tag c:ores/copper)
        id: "modern_industrialization:copper_ore_to_raw_copper",
        inputs: &[Input {
            item: "minecraft:copper_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:raw_copper",
            amount: 8,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/copper_ore_to_raw.json (tag c:ores/copper)
        id: "modern_industrialization:copper_ore_to_raw_copper_from_deepslate_copper_ore",
        inputs: &[Input {
            item: "minecraft:deepslate_copper_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:raw_copper",
            amount: 8,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/coal/macerator/gem.json
        id: "modern_industrialization:coal_to_coal_dust",
        inputs: &[Input {
            item: "minecraft:coal",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:coal_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/brick/macerator/ingot.json
        id: "modern_industrialization:brick_to_brick_dust",
        inputs: &[Input {
            item: "minecraft:brick",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/diamond/macerator/gem.json
        id: "modern_industrialization:diamond_to_diamond_dust",
        inputs: &[Input {
            item: "minecraft:diamond",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:diamond_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/emerald/macerator/gem.json
        id: "modern_industrialization:emerald_to_emerald_dust",
        inputs: &[Input {
            item: "minecraft:emerald",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:emerald_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/lapis/macerator/gem.json
        id: "modern_industrialization:lapis_lazuli_to_lapis_dust",
        inputs: &[Input {
            item: "minecraft:lapis_lazuli",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lapis_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/quartz/macerator/gem.json
        id: "modern_industrialization:quartz_to_quartz_dust",
        inputs: &[Input {
            item: "minecraft:quartz",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:quartz_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/iron/macerator/ingot.json (tag c:ingots/iron)
        id: "modern_industrialization:iron_ingot_to_iron_dust",
        inputs: &[Input {
            item: "minecraft:iron_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/copper/macerator/ingot.json (tag c:ingots/copper)
        id: "modern_industrialization:copper_ingot_to_copper_dust",
        inputs: &[Input {
            item: "minecraft:copper_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/ingot.json (tag c:ingots/gold)
        id: "modern_industrialization:gold_ingot_to_gold_dust",
        inputs: &[Input {
            item: "minecraft:gold_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/iron/macerator/raw_metal.json (tag c:raw_materials/iron)
        id: "modern_industrialization:raw_iron_to_iron_dust",
        inputs: &[Input {
            item: "minecraft:raw_iron",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:iron_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:iron_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/raw_metal.json (tag c:raw_materials/copper)
        id: "modern_industrialization:raw_copper_to_copper_dust",
        inputs: &[Input {
            item: "minecraft:raw_copper",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:copper_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:copper_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/gold/macerator/raw_metal.json (tag c:raw_materials/gold)
        id: "modern_industrialization:raw_gold_to_gold_dust",
        inputs: &[Input {
            item: "minecraft:raw_gold",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:gold_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:gold_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/iron/macerator/ore_to_raw.json (tag c:ores/iron)
        id: "modern_industrialization:iron_ore_to_raw_iron",
        inputs: &[Input {
            item: "minecraft:iron_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:raw_iron",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iron/macerator/ore_to_raw.json (tag c:ores/iron)
        id: "modern_industrialization:iron_ore_to_raw_iron_from_deepslate_iron_ore",
        inputs: &[Input {
            item: "minecraft:deepslate_iron_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:raw_iron",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/gold/macerator/ore_to_raw.json (tag c:ores/gold)
        id: "modern_industrialization:gold_ore_to_raw_gold",
        inputs: &[Input {
            item: "minecraft:gold_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:raw_gold",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/ore_to_raw.json (tag c:ores/gold)
        id: "modern_industrialization:gold_ore_to_raw_gold_from_deepslate_gold_ore",
        inputs: &[Input {
            item: "minecraft:deepslate_gold_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:raw_gold",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/coal/macerator/ore_to_crushed.json (tag c:ores/coal)
        id: "modern_industrialization:coal_ore_to_coal_crushed_dust",
        inputs: &[Input {
            item: "minecraft:coal_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:coal_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/coal/macerator/ore_to_crushed.json (tag c:ores/coal)
        id: "modern_industrialization:coal_ore_to_coal_crushed_dust_from_deepslate_coal_ore",
        inputs: &[Input {
            item: "minecraft:deepslate_coal_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:coal_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/coal/macerator/crushed_dust.json
        id: "modern_industrialization:coal_crushed_dust_to_coal_dust",
        inputs: &[Input {
            item: "modern_industrialization:coal_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:coal_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:coal_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/diamond/macerator/ore_to_crushed.json (tag c:ores/diamond)
        id: "modern_industrialization:diamond_ore_to_diamond_crushed_dust",
        inputs: &[Input {
            item: "minecraft:diamond_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:diamond_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/diamond/macerator/ore_to_crushed.json (tag c:ores/diamond)
        id: "modern_industrialization:diamond_ore_to_diamond_crushed_dust_from_deepslate_diamond_ore",
        inputs: &[Input {
            item: "minecraft:deepslate_diamond_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:diamond_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/diamond/macerator/crushed_dust.json
        id: "modern_industrialization:diamond_crushed_dust_to_diamond_dust",
        inputs: &[Input {
            item: "modern_industrialization:diamond_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:diamond_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:diamond_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/emerald/macerator/ore_to_crushed.json (tag c:ores/emerald)
        id: "modern_industrialization:emerald_ore_to_emerald_crushed_dust",
        inputs: &[Input {
            item: "minecraft:emerald_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:emerald_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/emerald/macerator/ore_to_crushed.json (tag c:ores/emerald)
        id: "modern_industrialization:emerald_ore_to_emerald_crushed_dust_from_deepslate_emerald_ore",
        inputs: &[Input {
            item: "minecraft:deepslate_emerald_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:emerald_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/emerald/macerator/crushed_dust.json
        id: "modern_industrialization:emerald_crushed_dust_to_emerald_dust",
        inputs: &[Input {
            item: "modern_industrialization:emerald_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:emerald_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:emerald_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/macerator/lapis_ore_to_crushed.json (tag c:ores/lapis)
        id: "modern_industrialization:lapis_ore_to_lapis_crushed_dust",
        inputs: &[Input {
            item: "minecraft:lapis_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lapis_crushed_dust",
            amount: 16,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/lapis_ore_to_crushed.json (tag c:ores/lapis)
        id: "modern_industrialization:lapis_ore_to_lapis_crushed_dust_from_deepslate_lapis_ore",
        inputs: &[Input {
            item: "minecraft:deepslate_lapis_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lapis_crushed_dust",
            amount: 16,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/lapis/macerator/crushed_dust.json
        id: "modern_industrialization:lapis_crushed_dust_to_lapis_dust",
        inputs: &[Input {
            item: "modern_industrialization:lapis_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:lapis_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:lapis_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/quartz/macerator/crushed_dust.json
        id: "modern_industrialization:quartz_crushed_dust_to_quartz_dust",
        inputs: &[Input {
            item: "modern_industrialization:quartz_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:quartz_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:quartz_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/macerator/redstone_ore_to_crushed.json (tag c:ores/redstone)
        id: "modern_industrialization:redstone_ore_to_redstone_crushed_dust",
        inputs: &[Input {
            item: "minecraft:redstone_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:redstone_crushed_dust",
            amount: 6,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/redstone_ore_to_crushed.json (tag c:ores/redstone)
        id: "modern_industrialization:redstone_ore_to_redstone_crushed_dust_from_deepslate_redstone_ore",
        inputs: &[Input {
            item: "minecraft:deepslate_redstone_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:redstone_crushed_dust",
            amount: 6,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/redstone/macerator/crushed_dust.json
        id: "modern_industrialization:redstone_crushed_dust_to_redstone",
        inputs: &[Input {
            item: "modern_industrialization:redstone_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "minecraft:redstone",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "minecraft:redstone",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/bauxite/macerator/crushed_dust.json
        id: "modern_industrialization:bauxite_crushed_dust_to_bauxite_dust",
        inputs: &[Input {
            item: "modern_industrialization:bauxite_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:bauxite_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:bauxite_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/macerator/lignite_coal_crushed_to_dust.json
        id: "modern_industrialization:lignite_coal_crushed_dust_to_lignite_coal_dust",
        inputs: &[Input {
            item: "modern_industrialization:lignite_coal_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:lignite_coal_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:lignite_coal_dust",
                amount: 1,
                permille: 5000,
            },
            Output {
                item: "modern_industrialization:sulfur_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/monazite/macerator/crushed_dust.json
        id: "modern_industrialization:monazite_crushed_dust_to_monazite_dust",
        inputs: &[Input {
            item: "modern_industrialization:monazite_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:monazite_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:monazite_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/salt/macerator/crushed_dust.json
        id: "modern_industrialization:salt_crushed_dust_to_salt_dust",
        inputs: &[Input {
            item: "modern_industrialization:salt_crushed_dust",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:salt_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:salt_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/bauxite/macerator/ore_to_crushed.json (tag c:ores/bauxite)
        id: "modern_industrialization:bauxite_ore_to_bauxite_crushed_dust",
        inputs: &[Input {
            item: "modern_industrialization:bauxite_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bauxite_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/bauxite/macerator/ore_to_crushed.json (tag c:ores/bauxite)
        id: "modern_industrialization:bauxite_ore_to_bauxite_crushed_dust_from_deepslate_bauxite_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_bauxite_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bauxite_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/lignite_coal/macerator/ore_to_crushed.json (tag c:ores/lignite_coal)
        id: "modern_industrialization:lignite_coal_ore_to_lignite_coal_crushed_dust",
        inputs: &[Input {
            item: "modern_industrialization:lignite_coal_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lignite_coal_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/lignite_coal/macerator/ore_to_crushed.json (tag c:ores/lignite_coal)
        id: "modern_industrialization:lignite_coal_ore_to_lignite_coal_crushed_dust_from_deepslate_lignite_coal_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_lignite_coal_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lignite_coal_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/monazite/macerator/ore_to_crushed.json (tag c:ores/monazite)
        id: "modern_industrialization:monazite_ore_to_monazite_crushed_dust",
        inputs: &[Input {
            item: "modern_industrialization:monazite_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:monazite_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/monazite/macerator/ore_to_crushed.json (tag c:ores/monazite)
        id: "modern_industrialization:monazite_ore_to_monazite_crushed_dust_from_deepslate_monazite_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_monazite_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:monazite_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/salt/macerator/ore_to_crushed.json (tag c:ores/salt)
        id: "modern_industrialization:salt_ore_to_salt_crushed_dust",
        inputs: &[Input {
            item: "modern_industrialization:salt_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:salt_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/salt/macerator/ore_to_crushed.json (tag c:ores/salt)
        id: "modern_industrialization:salt_ore_to_salt_crushed_dust_from_deepslate_salt_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_salt_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:salt_crushed_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/quartz_ore_to_crushed.json (tag c:ores/quartz)
        id: "modern_industrialization:quartz_ore_to_quartz_crushed_dust",
        inputs: &[Input {
            item: "modern_industrialization:quartz_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:quartz_crushed_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/aluminum/macerator/ingot.json (tag c:ingots/aluminum)
        id: "modern_industrialization:aluminum_ingot_to_aluminum_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/annealed_copper/macerator/ingot.json (tag c:ingots/annealed_copper)
        id: "modern_industrialization:annealed_copper_ingot_to_annealed_copper_dust",
        inputs: &[Input {
            item: "modern_industrialization:annealed_copper_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:annealed_copper_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/antimony/macerator/ingot.json (tag c:ingots/antimony)
        id: "modern_industrialization:antimony_ingot_to_antimony_dust",
        inputs: &[Input {
            item: "modern_industrialization:antimony_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:antimony_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/battery_alloy/macerator/ingot.json (tag c:ingots/battery_alloy)
        id: "modern_industrialization:battery_alloy_ingot_to_battery_alloy_dust",
        inputs: &[Input {
            item: "modern_industrialization:battery_alloy_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:battery_alloy_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/beryllium/macerator/ingot.json (tag c:ingots/beryllium)
        id: "modern_industrialization:beryllium_ingot_to_beryllium_dust",
        inputs: &[Input {
            item: "modern_industrialization:beryllium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:beryllium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/bronze/macerator/ingot.json (tag c:ingots/bronze)
        id: "modern_industrialization:bronze_ingot_to_bronze_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cadmium/macerator/ingot.json (tag c:ingots/cadmium)
        id: "modern_industrialization:cadmium_ingot_to_cadmium_dust",
        inputs: &[Input {
            item: "modern_industrialization:cadmium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cadmium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/chromium/macerator/ingot.json (tag c:ingots/chromium)
        id: "modern_industrialization:chromium_ingot_to_chromium_dust",
        inputs: &[Input {
            item: "modern_industrialization:chromium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:chromium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/cupronickel/macerator/ingot.json (tag c:ingots/cupronickel)
        id: "modern_industrialization:cupronickel_ingot_to_cupronickel_dust",
        inputs: &[Input {
            item: "modern_industrialization:cupronickel_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cupronickel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/electrum/macerator/ingot.json (tag c:ingots/electrum)
        id: "modern_industrialization:electrum_ingot_to_electrum_dust",
        inputs: &[Input {
            item: "modern_industrialization:electrum_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:electrum_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/he_mox/macerator/ingot.json (tag c:ingots/he_mox)
        id: "modern_industrialization:he_mox_ingot_to_he_mox_dust",
        inputs: &[Input {
            item: "modern_industrialization:he_mox_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:he_mox_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/he_uranium/macerator/ingot.json (tag c:ingots/he_uranium)
        id: "modern_industrialization:he_uranium_ingot_to_he_uranium_dust",
        inputs: &[Input {
            item: "modern_industrialization:he_uranium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:he_uranium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/invar/macerator/ingot.json (tag c:ingots/invar)
        id: "modern_industrialization:invar_ingot_to_invar_dust",
        inputs: &[Input {
            item: "modern_industrialization:invar_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iridium/macerator/ingot.json (tag c:ingots/iridium)
        id: "modern_industrialization:iridium_ingot_to_iridium_dust",
        inputs: &[Input {
            item: "modern_industrialization:iridium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iridium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/kanthal/macerator/ingot.json (tag c:ingots/kanthal)
        id: "modern_industrialization:kanthal_ingot_to_kanthal_dust",
        inputs: &[Input {
            item: "modern_industrialization:kanthal_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:kanthal_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/le_mox/macerator/ingot.json (tag c:ingots/le_mox)
        id: "modern_industrialization:le_mox_ingot_to_le_mox_dust",
        inputs: &[Input {
            item: "modern_industrialization:le_mox_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:le_mox_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/le_uranium/macerator/ingot.json (tag c:ingots/le_uranium)
        id: "modern_industrialization:le_uranium_ingot_to_le_uranium_dust",
        inputs: &[Input {
            item: "modern_industrialization:le_uranium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:le_uranium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/lead/macerator/ingot.json (tag c:ingots/lead)
        id: "modern_industrialization:lead_ingot_to_lead_dust",
        inputs: &[Input {
            item: "modern_industrialization:lead_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lead_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/nickel/macerator/ingot.json (tag c:ingots/nickel)
        id: "modern_industrialization:nickel_ingot_to_nickel_dust",
        inputs: &[Input {
            item: "modern_industrialization:nickel_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:nickel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/platinum/macerator/ingot.json (tag c:ingots/platinum)
        id: "modern_industrialization:platinum_ingot_to_platinum_dust",
        inputs: &[Input {
            item: "modern_industrialization:platinum_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:platinum_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/plutonium/macerator/ingot.json (tag c:ingots/plutonium)
        id: "modern_industrialization:plutonium_ingot_to_plutonium_dust",
        inputs: &[Input {
            item: "modern_industrialization:plutonium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:plutonium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/silicon/macerator/ingot.json (tag c:ingots/silicon)
        id: "modern_industrialization:silicon_ingot_to_silicon_dust",
        inputs: &[Input {
            item: "modern_industrialization:silicon_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silicon_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/silver/macerator/ingot.json (tag c:ingots/silver)
        id: "modern_industrialization:silver_ingot_to_silver_dust",
        inputs: &[Input {
            item: "modern_industrialization:silver_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silver_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/ingot.json (tag c:ingots/stainless_steel)
        id: "modern_industrialization:stainless_steel_ingot_to_stainless_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/ingot.json (tag c:ingots/steel)
        id: "modern_industrialization:steel_ingot_to_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/superconductor/macerator/ingot.json (tag c:ingots/superconductor)
        id: "modern_industrialization:superconductor_ingot_to_superconductor_dust",
        inputs: &[Input {
            item: "modern_industrialization:superconductor_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:superconductor_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tin/macerator/ingot.json (tag c:ingots/tin)
        id: "modern_industrialization:tin_ingot_to_tin_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/ingot.json (tag c:ingots/titanium)
        id: "modern_industrialization:titanium_ingot_to_titanium_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tungsten/macerator/ingot.json (tag c:ingots/tungsten)
        id: "modern_industrialization:tungsten_ingot_to_tungsten_dust",
        inputs: &[Input {
            item: "modern_industrialization:tungsten_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tungsten_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/uranium/macerator/ingot.json (tag c:ingots/uranium)
        id: "modern_industrialization:uranium_ingot_to_uranium_dust",
        inputs: &[Input {
            item: "modern_industrialization:uranium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:uranium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/uranium_235/macerator/ingot.json (tag c:ingots/uranium_235)
        id: "modern_industrialization:uranium_235_ingot_to_uranium_235_dust",
        inputs: &[Input {
            item: "modern_industrialization:uranium_235_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:uranium_235_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/uranium_238/macerator/ingot.json (tag c:ingots/uranium_238)
        id: "modern_industrialization:uranium_238_ingot_to_uranium_238_dust",
        inputs: &[Input {
            item: "modern_industrialization:uranium_238_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:uranium_238_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/antimony/macerator/raw_metal.json (tag c:raw_materials/antimony)
        id: "modern_industrialization:raw_antimony_to_antimony_dust",
        inputs: &[Input {
            item: "modern_industrialization:raw_antimony",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:antimony_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:antimony_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/iridium/macerator/raw_metal.json (tag c:raw_materials/iridium)
        id: "modern_industrialization:raw_iridium_to_iridium_dust",
        inputs: &[Input {
            item: "modern_industrialization:raw_iridium",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:iridium_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:iridium_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/macerator/lead_crushed_to_dust.json (tag c:raw_materials/lead)
        id: "modern_industrialization:raw_lead_to_lead_dust",
        inputs: &[Input {
            item: "modern_industrialization:raw_lead",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:lead_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:raw_silver",
                amount: 1,
                permille: 5000,
            },
            Output {
                item: "modern_industrialization:lead_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/nickel/macerator/raw_metal.json (tag c:raw_materials/nickel)
        id: "modern_industrialization:raw_nickel_to_nickel_dust",
        inputs: &[Input {
            item: "modern_industrialization:raw_nickel",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:nickel_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:nickel_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/silver/macerator/raw_metal.json (tag c:raw_materials/silver)
        id: "modern_industrialization:raw_silver_to_silver_dust",
        inputs: &[Input {
            item: "modern_industrialization:raw_silver",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:silver_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:silver_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/tin/macerator/raw_metal.json (tag c:raw_materials/tin)
        id: "modern_industrialization:raw_tin_to_tin_dust",
        inputs: &[Input {
            item: "modern_industrialization:raw_tin",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:tin_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:tin_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 50,
    },
    MachineRecipe {
        // materials/tungsten/macerator/raw_metal.json (tag c:raw_materials/tungsten)
        id: "modern_industrialization:raw_tungsten_to_tungsten_dust",
        inputs: &[Input {
            item: "modern_industrialization:raw_tungsten",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:tungsten_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:tungsten_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/uranium/macerator/raw_metal.json (tag c:raw_materials/uranium)
        id: "modern_industrialization:raw_uranium_to_uranium_dust",
        inputs: &[Input {
            item: "modern_industrialization:raw_uranium",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:uranium_dust",
                amount: 1,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:uranium_dust",
                amount: 1,
                permille: 5000,
            },
        ],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/antimony/macerator/ore_to_raw.json (tag c:ores/antimony)
        id: "modern_industrialization:antimony_ore_to_raw_antimony",
        inputs: &[Input {
            item: "modern_industrialization:antimony_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_antimony",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/antimony/macerator/ore_to_raw.json (tag c:ores/antimony)
        id: "modern_industrialization:antimony_ore_to_raw_antimony_from_deepslate_antimony_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_antimony_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_antimony",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/iridium/macerator/ore_to_raw.json (tag c:ores/iridium)
        id: "modern_industrialization:iridium_ore_to_raw_iridium",
        inputs: &[Input {
            item: "modern_industrialization:iridium_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_iridium",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/lead/macerator/ore_to_raw.json (tag c:ores/lead)
        id: "modern_industrialization:lead_ore_to_raw_lead",
        inputs: &[Input {
            item: "modern_industrialization:lead_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_lead",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/lead/macerator/ore_to_raw.json (tag c:ores/lead)
        id: "modern_industrialization:lead_ore_to_raw_lead_from_deepslate_lead_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_lead_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_lead",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/nickel/macerator/ore_to_raw.json (tag c:ores/nickel)
        id: "modern_industrialization:nickel_ore_to_raw_nickel",
        inputs: &[Input {
            item: "modern_industrialization:nickel_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_nickel",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/nickel/macerator/ore_to_raw.json (tag c:ores/nickel)
        id: "modern_industrialization:nickel_ore_to_raw_nickel_from_deepslate_nickel_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_nickel_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_nickel",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/tin/macerator/ore_to_raw.json (tag c:ores/tin)
        id: "modern_industrialization:tin_ore_to_raw_tin",
        inputs: &[Input {
            item: "modern_industrialization:tin_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_tin",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/tin/macerator/ore_to_raw.json (tag c:ores/tin)
        id: "modern_industrialization:tin_ore_to_raw_tin_from_deepslate_tin_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_tin_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_tin",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/tungsten/macerator/ore_to_raw.json (tag c:ores/tungsten)
        id: "modern_industrialization:tungsten_ore_to_raw_tungsten",
        inputs: &[Input {
            item: "modern_industrialization:tungsten_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_tungsten",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/tungsten/macerator/ore_to_raw.json (tag c:ores/tungsten)
        id: "modern_industrialization:tungsten_ore_to_raw_tungsten_from_deepslate_tungsten_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_tungsten_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_tungsten",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/uranium/macerator/ore_to_raw.json (tag c:ores/uranium)
        id: "modern_industrialization:uranium_ore_to_raw_uranium",
        inputs: &[Input {
            item: "modern_industrialization:uranium_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_uranium",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/uranium/macerator/ore_to_raw.json (tag c:ores/uranium)
        id: "modern_industrialization:uranium_ore_to_raw_uranium_from_deepslate_uranium_ore",
        inputs: &[Input {
            item: "modern_industrialization:deepslate_uranium_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_uranium",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/platinum/macerator/ore_to_raw.json (tag c:ores/platinum)
        id: "modern_industrialization:platinum_ore_to_raw_platinum",
        inputs: &[Input {
            item: "modern_industrialization:platinum_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_platinum",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/titanium/macerator/ore_to_raw.json (tag c:ores/titanium)
        id: "modern_industrialization:titanium_ore_to_raw_titanium",
        inputs: &[Input {
            item: "modern_industrialization:titanium_ore",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:raw_titanium",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/aluminum/macerator/double_ingot.json
        id: "modern_industrialization:aluminum_double_ingot_to_aluminum_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/annealed_copper/macerator/double_ingot.json
        id: "modern_industrialization:annealed_copper_double_ingot_to_annealed_copper_dust",
        inputs: &[Input {
            item: "modern_industrialization:annealed_copper_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:annealed_copper_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/battery_alloy/macerator/double_ingot.json
        id: "modern_industrialization:battery_alloy_double_ingot_to_battery_alloy_dust",
        inputs: &[Input {
            item: "modern_industrialization:battery_alloy_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:battery_alloy_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/beryllium/macerator/double_ingot.json
        id: "modern_industrialization:beryllium_double_ingot_to_beryllium_dust",
        inputs: &[Input {
            item: "modern_industrialization:beryllium_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:beryllium_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/bronze/macerator/double_ingot.json
        id: "modern_industrialization:bronze_double_ingot_to_bronze_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cadmium/macerator/double_ingot.json
        id: "modern_industrialization:cadmium_double_ingot_to_cadmium_dust",
        inputs: &[Input {
            item: "modern_industrialization:cadmium_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cadmium_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/chromium/macerator/double_ingot.json
        id: "modern_industrialization:chromium_double_ingot_to_chromium_dust",
        inputs: &[Input {
            item: "modern_industrialization:chromium_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:chromium_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/copper/macerator/double_ingot.json
        id: "modern_industrialization:copper_double_ingot_to_copper_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cupronickel/macerator/double_ingot.json
        id: "modern_industrialization:cupronickel_double_ingot_to_cupronickel_dust",
        inputs: &[Input {
            item: "modern_industrialization:cupronickel_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cupronickel_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/electrum/macerator/double_ingot.json
        id: "modern_industrialization:electrum_double_ingot_to_electrum_dust",
        inputs: &[Input {
            item: "modern_industrialization:electrum_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:electrum_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/double_ingot.json
        id: "modern_industrialization:gold_double_ingot_to_gold_dust",
        inputs: &[Input {
            item: "modern_industrialization:gold_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/invar/macerator/double_ingot.json
        id: "modern_industrialization:invar_double_ingot_to_invar_dust",
        inputs: &[Input {
            item: "modern_industrialization:invar_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iron/macerator/double_ingot.json
        id: "modern_industrialization:iron_double_ingot_to_iron_dust",
        inputs: &[Input {
            item: "modern_industrialization:iron_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/kanthal/macerator/double_ingot.json
        id: "modern_industrialization:kanthal_double_ingot_to_kanthal_dust",
        inputs: &[Input {
            item: "modern_industrialization:kanthal_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:kanthal_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/lead/macerator/double_ingot.json
        id: "modern_industrialization:lead_double_ingot_to_lead_dust",
        inputs: &[Input {
            item: "modern_industrialization:lead_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lead_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/nickel/macerator/double_ingot.json
        id: "modern_industrialization:nickel_double_ingot_to_nickel_dust",
        inputs: &[Input {
            item: "modern_industrialization:nickel_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:nickel_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/platinum/macerator/double_ingot.json
        id: "modern_industrialization:platinum_double_ingot_to_platinum_dust",
        inputs: &[Input {
            item: "modern_industrialization:platinum_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:platinum_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/silicon/macerator/double_ingot.json
        id: "modern_industrialization:silicon_double_ingot_to_silicon_dust",
        inputs: &[Input {
            item: "modern_industrialization:silicon_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silicon_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/silver/macerator/double_ingot.json
        id: "modern_industrialization:silver_double_ingot_to_silver_dust",
        inputs: &[Input {
            item: "modern_industrialization:silver_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silver_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/double_ingot.json
        id: "modern_industrialization:stainless_steel_double_ingot_to_stainless_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/double_ingot.json
        id: "modern_industrialization:steel_double_ingot_to_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/superconductor/macerator/double_ingot.json
        id: "modern_industrialization:superconductor_double_ingot_to_superconductor_dust",
        inputs: &[Input {
            item: "modern_industrialization:superconductor_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:superconductor_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tin/macerator/double_ingot.json
        id: "modern_industrialization:tin_double_ingot_to_tin_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/double_ingot.json
        id: "modern_industrialization:titanium_double_ingot_to_titanium_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tungsten/macerator/double_ingot.json
        id: "modern_industrialization:tungsten_double_ingot_to_tungsten_dust",
        inputs: &[Input {
            item: "modern_industrialization:tungsten_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tungsten_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/aluminum/macerator/plate.json (tag c:plates/aluminum)
        id: "modern_industrialization:aluminum_plate_to_aluminum_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/annealed_copper/macerator/plate.json (tag c:plates/annealed_copper)
        id: "modern_industrialization:annealed_copper_plate_to_annealed_copper_dust",
        inputs: &[Input {
            item: "modern_industrialization:annealed_copper_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:annealed_copper_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/battery_alloy/macerator/plate.json (tag c:plates/battery_alloy)
        id: "modern_industrialization:battery_alloy_plate_to_battery_alloy_dust",
        inputs: &[Input {
            item: "modern_industrialization:battery_alloy_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:battery_alloy_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/beryllium/macerator/plate.json (tag c:plates/beryllium)
        id: "modern_industrialization:beryllium_plate_to_beryllium_dust",
        inputs: &[Input {
            item: "modern_industrialization:beryllium_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:beryllium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/bronze/macerator/plate.json (tag c:plates/bronze)
        id: "modern_industrialization:bronze_plate_to_bronze_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cadmium/macerator/plate.json (tag c:plates/cadmium)
        id: "modern_industrialization:cadmium_plate_to_cadmium_dust",
        inputs: &[Input {
            item: "modern_industrialization:cadmium_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cadmium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/carbon/macerator/plate.json (tag c:plates/carbon)
        id: "modern_industrialization:carbon_plate_to_carbon_dust",
        inputs: &[Input {
            item: "modern_industrialization:carbon_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:carbon_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/chromium/macerator/plate.json (tag c:plates/chromium)
        id: "modern_industrialization:chromium_plate_to_chromium_dust",
        inputs: &[Input {
            item: "modern_industrialization:chromium_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:chromium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/copper/macerator/plate.json (tag c:plates/copper)
        id: "modern_industrialization:copper_plate_to_copper_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cupronickel/macerator/plate.json (tag c:plates/cupronickel)
        id: "modern_industrialization:cupronickel_plate_to_cupronickel_dust",
        inputs: &[Input {
            item: "modern_industrialization:cupronickel_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cupronickel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/diamond/macerator/plate.json (tag c:plates/diamond)
        id: "modern_industrialization:diamond_plate_to_diamond_dust",
        inputs: &[Input {
            item: "modern_industrialization:diamond_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:diamond_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/electrum/macerator/plate.json (tag c:plates/electrum)
        id: "modern_industrialization:electrum_plate_to_electrum_dust",
        inputs: &[Input {
            item: "modern_industrialization:electrum_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:electrum_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/emerald/macerator/plate.json (tag c:plates/emerald)
        id: "modern_industrialization:emerald_plate_to_emerald_dust",
        inputs: &[Input {
            item: "modern_industrialization:emerald_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:emerald_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/gold/macerator/plate.json (tag c:plates/gold)
        id: "modern_industrialization:gold_plate_to_gold_dust",
        inputs: &[Input {
            item: "modern_industrialization:gold_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/invar/macerator/plate.json (tag c:plates/invar)
        id: "modern_industrialization:invar_plate_to_invar_dust",
        inputs: &[Input {
            item: "modern_industrialization:invar_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iridium/macerator/plate.json (tag c:plates/iridium)
        id: "modern_industrialization:iridium_plate_to_iridium_dust",
        inputs: &[Input {
            item: "modern_industrialization:iridium_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iridium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/iron/macerator/plate.json (tag c:plates/iron)
        id: "modern_industrialization:iron_plate_to_iron_dust",
        inputs: &[Input {
            item: "modern_industrialization:iron_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/kanthal/macerator/plate.json (tag c:plates/kanthal)
        id: "modern_industrialization:kanthal_plate_to_kanthal_dust",
        inputs: &[Input {
            item: "modern_industrialization:kanthal_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:kanthal_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/lead/macerator/plate.json (tag c:plates/lead)
        id: "modern_industrialization:lead_plate_to_lead_dust",
        inputs: &[Input {
            item: "modern_industrialization:lead_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lead_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/nickel/macerator/plate.json (tag c:plates/nickel)
        id: "modern_industrialization:nickel_plate_to_nickel_dust",
        inputs: &[Input {
            item: "modern_industrialization:nickel_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:nickel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/platinum/macerator/plate.json (tag c:plates/platinum)
        id: "modern_industrialization:platinum_plate_to_platinum_dust",
        inputs: &[Input {
            item: "modern_industrialization:platinum_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:platinum_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/silicon/macerator/plate.json (tag c:plates/silicon)
        id: "modern_industrialization:silicon_plate_to_silicon_dust",
        inputs: &[Input {
            item: "modern_industrialization:silicon_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silicon_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/silver/macerator/plate.json (tag c:plates/silver)
        id: "modern_industrialization:silver_plate_to_silver_dust",
        inputs: &[Input {
            item: "modern_industrialization:silver_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silver_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/plate.json (tag c:plates/stainless_steel)
        id: "modern_industrialization:stainless_steel_plate_to_stainless_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/plate.json (tag c:plates/steel)
        id: "modern_industrialization:steel_plate_to_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/superconductor/macerator/plate.json (tag c:plates/superconductor)
        id: "modern_industrialization:superconductor_plate_to_superconductor_dust",
        inputs: &[Input {
            item: "modern_industrialization:superconductor_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:superconductor_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tin/macerator/plate.json (tag c:plates/tin)
        id: "modern_industrialization:tin_plate_to_tin_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/plate.json (tag c:plates/titanium)
        id: "modern_industrialization:titanium_plate_to_titanium_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tungsten/macerator/plate.json (tag c:plates/tungsten)
        id: "modern_industrialization:tungsten_plate_to_tungsten_dust",
        inputs: &[Input {
            item: "modern_industrialization:tungsten_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tungsten_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/aluminum/macerator/gear.json (tag c:gears/aluminum)
        id: "modern_industrialization:aluminum_gear_to_aluminum_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/bronze/macerator/gear.json (tag c:gears/bronze)
        id: "modern_industrialization:bronze_gear_to_bronze_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/gear.json (tag c:gears/copper)
        id: "modern_industrialization:copper_gear_to_copper_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/gear.json (tag c:gears/gold)
        id: "modern_industrialization:gold_gear_to_gold_dust",
        inputs: &[Input {
            item: "modern_industrialization:gold_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/invar/macerator/gear.json (tag c:gears/invar)
        id: "modern_industrialization:invar_gear_to_invar_dust",
        inputs: &[Input {
            item: "modern_industrialization:invar_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iron/macerator/gear.json (tag c:gears/iron)
        id: "modern_industrialization:iron_gear_to_iron_dust",
        inputs: &[Input {
            item: "modern_industrialization:iron_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/gear.json (tag c:gears/stainless_steel)
        id: "modern_industrialization:stainless_steel_gear_to_stainless_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/gear.json (tag c:gears/steel)
        id: "modern_industrialization:steel_gear_to_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/tin/macerator/gear.json (tag c:gears/tin)
        id: "modern_industrialization:tin_gear_to_tin_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/gear.json (tag c:gears/titanium)
        id: "modern_industrialization:titanium_gear_to_titanium_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_gear",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/aluminum/macerator/bolt.json
        id: "modern_industrialization:aluminum_bolt_to_aluminum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/bronze/macerator/bolt.json
        id: "modern_industrialization:bronze_bolt_to_bronze_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/bolt.json
        id: "modern_industrialization:copper_bolt_to_copper_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/bolt.json
        id: "modern_industrialization:gold_bolt_to_gold_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:gold_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/invar/macerator/bolt.json
        id: "modern_industrialization:invar_bolt_to_invar_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:invar_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iron/macerator/bolt.json
        id: "modern_industrialization:iron_bolt_to_iron_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:iron_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/bolt.json
        id: "modern_industrialization:stainless_steel_bolt_to_stainless_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/bolt.json
        id: "modern_industrialization:steel_bolt_to_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/tin/macerator/bolt.json
        id: "modern_industrialization:tin_bolt_to_tin_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/bolt.json
        id: "modern_industrialization:titanium_bolt_to_titanium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_bolt",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_tiny_dust",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/aluminum/macerator/rod.json (tag c:rods/aluminum)
        id: "modern_industrialization:aluminum_rod_to_aluminum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/bronze/macerator/rod.json (tag c:rods/bronze)
        id: "modern_industrialization:bronze_rod_to_bronze_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cadmium/macerator/rod.json (tag c:rods/cadmium)
        id: "modern_industrialization:cadmium_rod_to_cadmium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:cadmium_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cadmium_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/rod.json (tag c:rods/copper)
        id: "modern_industrialization:copper_rod_to_copper_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/rod.json (tag c:rods/gold)
        id: "modern_industrialization:gold_rod_to_gold_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:gold_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/he_mox/macerator/rod.json (tag c:rods/he_mox)
        id: "modern_industrialization:he_mox_rod_to_he_mox_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:he_mox_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:he_mox_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/he_uranium/macerator/rod.json (tag c:rods/he_uranium)
        id: "modern_industrialization:he_uranium_rod_to_he_uranium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:he_uranium_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:he_uranium_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/invar/macerator/rod.json (tag c:rods/invar)
        id: "modern_industrialization:invar_rod_to_invar_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:invar_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iron/macerator/rod.json (tag c:rods/iron)
        id: "modern_industrialization:iron_rod_to_iron_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:iron_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/le_mox/macerator/rod.json (tag c:rods/le_mox)
        id: "modern_industrialization:le_mox_rod_to_le_mox_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:le_mox_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:le_mox_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/le_uranium/macerator/rod.json (tag c:rods/le_uranium)
        id: "modern_industrialization:le_uranium_rod_to_le_uranium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:le_uranium_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:le_uranium_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/rod.json (tag c:rods/stainless_steel)
        id: "modern_industrialization:stainless_steel_rod_to_stainless_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/rod.json (tag c:rods/steel)
        id: "modern_industrialization:steel_rod_to_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/tin/macerator/rod.json (tag c:rods/tin)
        id: "modern_industrialization:tin_rod_to_tin_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/rod.json (tag c:rods/titanium)
        id: "modern_industrialization:titanium_rod_to_titanium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/uranium/macerator/rod.json (tag c:rods/uranium)
        id: "modern_industrialization:uranium_rod_to_uranium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:uranium_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:uranium_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/aluminum/macerator/wire.json
        id: "modern_industrialization:aluminum_wire_to_aluminum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/annealed_copper/macerator/wire.json
        id: "modern_industrialization:annealed_copper_wire_to_annealed_copper_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:annealed_copper_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:annealed_copper_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/wire.json
        id: "modern_industrialization:copper_wire_to_copper_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cupronickel/macerator/wire.json
        id: "modern_industrialization:cupronickel_wire_to_cupronickel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:cupronickel_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cupronickel_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/electrum/macerator/wire.json
        id: "modern_industrialization:electrum_wire_to_electrum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:electrum_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:electrum_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/kanthal/macerator/wire.json
        id: "modern_industrialization:kanthal_wire_to_kanthal_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:kanthal_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:kanthal_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/platinum/macerator/wire.json
        id: "modern_industrialization:platinum_wire_to_platinum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:platinum_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:platinum_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/silver/macerator/wire.json
        id: "modern_industrialization:silver_wire_to_silver_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:silver_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silver_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/superconductor/macerator/wire.json
        id: "modern_industrialization:superconductor_wire_to_superconductor_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:superconductor_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:superconductor_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tin/macerator/wire.json
        id: "modern_industrialization:tin_wire_to_tin_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_wire",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/aluminum/macerator/ring.json
        id: "modern_industrialization:aluminum_ring_to_aluminum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/bronze/macerator/ring.json
        id: "modern_industrialization:bronze_ring_to_bronze_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/ring.json
        id: "modern_industrialization:copper_ring_to_copper_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/ring.json
        id: "modern_industrialization:gold_ring_to_gold_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:gold_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/invar/macerator/ring.json
        id: "modern_industrialization:invar_ring_to_invar_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:invar_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iron/macerator/ring.json
        id: "modern_industrialization:iron_ring_to_iron_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:iron_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/ring.json
        id: "modern_industrialization:stainless_steel_ring_to_stainless_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/ring.json
        id: "modern_industrialization:steel_ring_to_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/tin/macerator/ring.json
        id: "modern_industrialization:tin_ring_to_tin_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/ring.json
        id: "modern_industrialization:titanium_ring_to_titanium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_ring",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_tiny_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/aluminum/macerator/nugget.json (tag c:nuggets/aluminum)
        id: "modern_industrialization:aluminum_nugget_to_aluminum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/annealed_copper/macerator/nugget.json (tag c:nuggets/annealed_copper)
        id: "modern_industrialization:annealed_copper_nugget_to_annealed_copper_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:annealed_copper_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:annealed_copper_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/antimony/macerator/nugget.json (tag c:nuggets/antimony)
        id: "modern_industrialization:antimony_nugget_to_antimony_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:antimony_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:antimony_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/battery_alloy/macerator/nugget.json (tag c:nuggets/battery_alloy)
        id: "modern_industrialization:battery_alloy_nugget_to_battery_alloy_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:battery_alloy_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:battery_alloy_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/beryllium/macerator/nugget.json (tag c:nuggets/beryllium)
        id: "modern_industrialization:beryllium_nugget_to_beryllium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:beryllium_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:beryllium_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/bronze/macerator/nugget.json (tag c:nuggets/bronze)
        id: "modern_industrialization:bronze_nugget_to_bronze_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/chromium/macerator/nugget.json (tag c:nuggets/chromium)
        id: "modern_industrialization:chromium_nugget_to_chromium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:chromium_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:chromium_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/copper/macerator/nugget.json (tag c:nuggets/copper)
        id: "modern_industrialization:copper_nugget_to_copper_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cupronickel/macerator/nugget.json (tag c:nuggets/cupronickel)
        id: "modern_industrialization:cupronickel_nugget_to_cupronickel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:cupronickel_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cupronickel_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/electrum/macerator/nugget.json (tag c:nuggets/electrum)
        id: "modern_industrialization:electrum_nugget_to_electrum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:electrum_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:electrum_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/nugget.json (tag c:nuggets/gold)
        id: "modern_industrialization:gold_nugget_to_gold_tiny_dust",
        inputs: &[Input {
            item: "minecraft:gold_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/he_mox/macerator/nugget.json (tag c:nuggets/he_mox)
        id: "modern_industrialization:he_mox_nugget_to_he_mox_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:he_mox_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:he_mox_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/he_uranium/macerator/nugget.json (tag c:nuggets/he_uranium)
        id: "modern_industrialization:he_uranium_nugget_to_he_uranium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:he_uranium_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:he_uranium_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/invar/macerator/nugget.json (tag c:nuggets/invar)
        id: "modern_industrialization:invar_nugget_to_invar_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:invar_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iridium/macerator/nugget.json (tag c:nuggets/iridium)
        id: "modern_industrialization:iridium_nugget_to_iridium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:iridium_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iridium_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/iron/macerator/nugget.json (tag c:nuggets/iron)
        id: "modern_industrialization:iron_nugget_to_iron_tiny_dust",
        inputs: &[Input {
            item: "minecraft:iron_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/kanthal/macerator/nugget.json (tag c:nuggets/kanthal)
        id: "modern_industrialization:kanthal_nugget_to_kanthal_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:kanthal_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:kanthal_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/le_mox/macerator/nugget.json (tag c:nuggets/le_mox)
        id: "modern_industrialization:le_mox_nugget_to_le_mox_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:le_mox_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:le_mox_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/le_uranium/macerator/nugget.json (tag c:nuggets/le_uranium)
        id: "modern_industrialization:le_uranium_nugget_to_le_uranium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:le_uranium_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:le_uranium_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/lead/macerator/nugget.json (tag c:nuggets/lead)
        id: "modern_industrialization:lead_nugget_to_lead_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:lead_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lead_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/nickel/macerator/nugget.json (tag c:nuggets/nickel)
        id: "modern_industrialization:nickel_nugget_to_nickel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:nickel_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:nickel_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/platinum/macerator/nugget.json (tag c:nuggets/platinum)
        id: "modern_industrialization:platinum_nugget_to_platinum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:platinum_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:platinum_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/plutonium/macerator/nugget.json (tag c:nuggets/plutonium)
        id: "modern_industrialization:plutonium_nugget_to_plutonium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:plutonium_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:plutonium_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/silicon/macerator/nugget.json (tag c:nuggets/silicon)
        id: "modern_industrialization:silicon_nugget_to_silicon_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:silicon_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silicon_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/silver/macerator/nugget.json (tag c:nuggets/silver)
        id: "modern_industrialization:silver_nugget_to_silver_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:silver_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silver_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/nugget.json (tag c:nuggets/stainless_steel)
        id: "modern_industrialization:stainless_steel_nugget_to_stainless_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/nugget.json (tag c:nuggets/steel)
        id: "modern_industrialization:steel_nugget_to_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/superconductor/macerator/nugget.json (tag c:nuggets/superconductor)
        id: "modern_industrialization:superconductor_nugget_to_superconductor_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:superconductor_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:superconductor_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tin/macerator/nugget.json (tag c:nuggets/tin)
        id: "modern_industrialization:tin_nugget_to_tin_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/nugget.json (tag c:nuggets/titanium)
        id: "modern_industrialization:titanium_nugget_to_titanium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tungsten/macerator/nugget.json (tag c:nuggets/tungsten)
        id: "modern_industrialization:tungsten_nugget_to_tungsten_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:tungsten_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tungsten_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/uranium/macerator/nugget.json (tag c:nuggets/uranium)
        id: "modern_industrialization:uranium_nugget_to_uranium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:uranium_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:uranium_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/uranium_235/macerator/nugget.json (tag c:nuggets/uranium_235)
        id: "modern_industrialization:uranium_235_nugget_to_uranium_235_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:uranium_235_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:uranium_235_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/uranium_238/macerator/nugget.json (tag c:nuggets/uranium_238)
        id: "modern_industrialization:uranium_238_nugget_to_uranium_238_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:uranium_238_nugget",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:uranium_238_tiny_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/aluminum/macerator/curved_plate.json
        id: "modern_industrialization:aluminum_curved_plate_to_aluminum_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/battery_alloy/macerator/curved_plate.json
        id: "modern_industrialization:battery_alloy_curved_plate_to_battery_alloy_dust",
        inputs: &[Input {
            item: "modern_industrialization:battery_alloy_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:battery_alloy_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/bronze/macerator/curved_plate.json
        id: "modern_industrialization:bronze_curved_plate_to_bronze_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/curved_plate.json
        id: "modern_industrialization:copper_curved_plate_to_copper_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/curved_plate.json
        id: "modern_industrialization:gold_curved_plate_to_gold_dust",
        inputs: &[Input {
            item: "modern_industrialization:gold_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/iridium/macerator/curved_plate.json
        id: "modern_industrialization:iridium_curved_plate_to_iridium_dust",
        inputs: &[Input {
            item: "modern_industrialization:iridium_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iridium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/curved_plate.json
        id: "modern_industrialization:stainless_steel_curved_plate_to_stainless_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/curved_plate.json
        id: "modern_industrialization:steel_curved_plate_to_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/tin/macerator/curved_plate.json
        id: "modern_industrialization:tin_curved_plate_to_tin_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/curved_plate.json
        id: "modern_industrialization:titanium_curved_plate_to_titanium_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_curved_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/aluminum/macerator/large_plate.json
        id: "modern_industrialization:aluminum_large_plate_to_aluminum_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_large_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/carbon/macerator/large_plate.json
        id: "modern_industrialization:carbon_large_plate_to_carbon_dust",
        inputs: &[Input {
            item: "modern_industrialization:carbon_large_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:carbon_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/diamond/macerator/large_plate.json
        id: "modern_industrialization:diamond_large_plate_to_diamond_dust",
        inputs: &[Input {
            item: "modern_industrialization:diamond_large_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:diamond_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/invar/macerator/large_plate.json
        id: "modern_industrialization:invar_large_plate_to_invar_dust",
        inputs: &[Input {
            item: "modern_industrialization:invar_large_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iron/macerator/large_plate.json
        id: "modern_industrialization:iron_large_plate_to_iron_dust",
        inputs: &[Input {
            item: "modern_industrialization:iron_large_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/large_plate.json
        id: "modern_industrialization:stainless_steel_large_plate_to_stainless_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_large_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/large_plate.json
        id: "modern_industrialization:steel_large_plate_to_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_large_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/titanium/macerator/large_plate.json
        id: "modern_industrialization:titanium_large_plate_to_titanium_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_large_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tungsten/macerator/large_plate.json
        id: "modern_industrialization:tungsten_large_plate_to_tungsten_dust",
        inputs: &[Input {
            item: "modern_industrialization:tungsten_large_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tungsten_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/aluminum/macerator/drill_head.json
        id: "modern_industrialization:aluminum_drill_head_to_aluminum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_drill_head",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:aluminum_tiny_dust",
                amount: 64,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:aluminum_tiny_dust",
                amount: 3,
                permille: 10000,
            },
        ],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/bronze/macerator/drill_head.json
        id: "modern_industrialization:bronze_drill_head_to_bronze_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_drill_head",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:bronze_tiny_dust",
                amount: 64,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:bronze_tiny_dust",
                amount: 3,
                permille: 10000,
            },
        ],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/drill_head.json
        id: "modern_industrialization:copper_drill_head_to_copper_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_drill_head",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:copper_tiny_dust",
                amount: 64,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:copper_tiny_dust",
                amount: 3,
                permille: 10000,
            },
        ],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/macerator/drill_head.json
        id: "modern_industrialization:gold_drill_head_to_gold_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:gold_drill_head",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:gold_tiny_dust",
                amount: 64,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:gold_tiny_dust",
                amount: 3,
                permille: 10000,
            },
        ],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/drill_head.json
        id: "modern_industrialization:stainless_steel_drill_head_to_stainless_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_drill_head",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:stainless_steel_tiny_dust",
                amount: 64,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:stainless_steel_tiny_dust",
                amount: 3,
                permille: 10000,
            },
        ],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/macerator/drill_head.json
        id: "modern_industrialization:steel_drill_head_to_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:steel_drill_head",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:steel_tiny_dust",
                amount: 64,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:steel_tiny_dust",
                amount: 3,
                permille: 10000,
            },
        ],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/titanium/macerator/drill_head.json
        id: "modern_industrialization:titanium_drill_head_to_titanium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_drill_head",
            amount: 1,
        }],
        outputs: &[
            Output {
                item: "modern_industrialization:titanium_tiny_dust",
                amount: 64,
                permille: 10000,
            },
            Output {
                item: "modern_industrialization:titanium_tiny_dust",
                amount: 3,
                permille: 10000,
            },
        ],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/aluminum/macerator/blade.json
        id: "modern_industrialization:aluminum_blade_to_aluminum_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_blade",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_tiny_dust",
            amount: 5,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/bronze/macerator/blade.json
        id: "modern_industrialization:bronze_blade_to_bronze_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_blade",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_tiny_dust",
            amount: 5,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/blade.json
        id: "modern_industrialization:copper_blade_to_copper_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_blade",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_tiny_dust",
            amount: 5,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/blade.json
        id: "modern_industrialization:stainless_steel_blade_to_stainless_steel_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_blade",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_tiny_dust",
            amount: 5,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tin/macerator/blade.json
        id: "modern_industrialization:tin_blade_to_tin_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_blade",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_tiny_dust",
            amount: 5,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/blade.json
        id: "modern_industrialization:titanium_blade_to_titanium_tiny_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_blade",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_tiny_dust",
            amount: 5,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/aluminum/macerator/rotor.json
        id: "modern_industrialization:aluminum_rotor_to_aluminum_dust",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_rotor",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/bronze/macerator/rotor.json
        id: "modern_industrialization:bronze_rotor_to_bronze_dust",
        inputs: &[Input {
            item: "modern_industrialization:bronze_rotor",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/macerator/rotor.json
        id: "modern_industrialization:copper_rotor_to_copper_dust",
        inputs: &[Input {
            item: "modern_industrialization:copper_rotor",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/stainless_steel/macerator/rotor.json
        id: "modern_industrialization:stainless_steel_rotor_to_stainless_steel_dust",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_rotor",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tin/macerator/rotor.json
        id: "modern_industrialization:tin_rotor_to_tin_dust",
        inputs: &[Input {
            item: "modern_industrialization:tin_rotor",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/macerator/rotor.json
        id: "modern_industrialization:titanium_rotor_to_titanium_dust",
        inputs: &[Input {
            item: "modern_industrialization:titanium_rotor",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_dust",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/black_dye2.json
        id: "modern_industrialization:ink_sac_to_black_dye",
        inputs: &[Input {
            item: "minecraft:ink_sac",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:black_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/black_dye3.json
        id: "modern_industrialization:wither_rose_to_black_dye",
        inputs: &[Input {
            item: "minecraft:wither_rose",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:black_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/blue_dye2.json
        id: "modern_industrialization:cornflower_to_blue_dye",
        inputs: &[Input {
            item: "minecraft:cornflower",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:blue_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/brown_dye.json
        id: "modern_industrialization:cocoa_beans_to_brown_dye",
        inputs: &[Input {
            item: "minecraft:cocoa_beans",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:brown_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/light_blue_dye.json
        id: "modern_industrialization:blue_orchid_to_light_blue_dye",
        inputs: &[Input {
            item: "minecraft:blue_orchid",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:light_blue_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/light_gray_dye1.json
        id: "modern_industrialization:azure_bluet_to_light_gray_dye",
        inputs: &[Input {
            item: "minecraft:azure_bluet",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:light_gray_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/light_gray_dye2.json
        id: "modern_industrialization:oxeye_daisy_to_light_gray_dye",
        inputs: &[Input {
            item: "minecraft:oxeye_daisy",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:light_gray_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/light_gray_dye3.json
        id: "modern_industrialization:white_tulip_to_light_gray_dye",
        inputs: &[Input {
            item: "minecraft:white_tulip",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:light_gray_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/magenta_dye1.json
        id: "modern_industrialization:allium_to_magenta_dye",
        inputs: &[Input {
            item: "minecraft:allium",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:magenta_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/magenta_dye2.json
        id: "modern_industrialization:lilac_to_magenta_dye",
        inputs: &[Input {
            item: "minecraft:lilac",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:magenta_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/orange_dye1.json
        id: "modern_industrialization:orange_tulip_to_orange_dye",
        inputs: &[Input {
            item: "minecraft:orange_tulip",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:orange_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/pink_dye.json
        id: "modern_industrialization:peony_to_pink_dye",
        inputs: &[Input {
            item: "minecraft:peony",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:pink_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/pink_dye2.json
        id: "modern_industrialization:pink_tulip_to_pink_dye",
        inputs: &[Input {
            item: "minecraft:pink_tulip",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:pink_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/red_dye1.json
        id: "modern_industrialization:beetroot_to_red_dye",
        inputs: &[Input {
            item: "minecraft:beetroot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:red_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/red_dye2.json
        id: "modern_industrialization:poppy_to_red_dye",
        inputs: &[Input {
            item: "minecraft:poppy",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:red_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/red_dye3.json
        id: "modern_industrialization:rose_bush_to_red_dye",
        inputs: &[Input {
            item: "minecraft:rose_bush",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:red_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/red_dye4.json
        id: "modern_industrialization:red_tulip_to_red_dye",
        inputs: &[Input {
            item: "minecraft:red_tulip",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:red_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/white_dye1.json
        id: "modern_industrialization:bone_meal_to_white_dye",
        inputs: &[Input {
            item: "minecraft:bone_meal",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:white_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/white_dye2.json
        id: "modern_industrialization:lily_of_the_valley_to_white_dye",
        inputs: &[Input {
            item: "minecraft:lily_of_the_valley",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:white_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/yellow_dye.json
        id: "modern_industrialization:sunflower_to_yellow_dye",
        inputs: &[Input {
            item: "minecraft:sunflower",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:yellow_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/mixer/dye/yellow_dye2.json
        id: "modern_industrialization:dandelion_to_yellow_dye",
        inputs: &[Input {
            item: "minecraft:dandelion",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:yellow_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/coke/macerator/gem.json
        id: "modern_industrialization:coke_to_coke_dust",
        inputs: &[Input {
            item: "modern_industrialization:coke",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:coke_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/lignite_coal/macerator/gem.json
        id: "modern_industrialization:lignite_coal_to_lignite_coal_dust",
        inputs: &[Input {
            item: "modern_industrialization:lignite_coal",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lignite_coal_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust",
        inputs: &[Input {
            item: "minecraft:terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_white_terracotta",
        inputs: &[Input {
            item: "minecraft:white_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_orange_terracotta",
        inputs: &[Input {
            item: "minecraft:orange_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_magenta_terracotta",
        inputs: &[Input {
            item: "minecraft:magenta_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_light_blue_terracotta",
        inputs: &[Input {
            item: "minecraft:light_blue_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_yellow_terracotta",
        inputs: &[Input {
            item: "minecraft:yellow_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_lime_terracotta",
        inputs: &[Input {
            item: "minecraft:lime_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_pink_terracotta",
        inputs: &[Input {
            item: "minecraft:pink_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_gray_terracotta",
        inputs: &[Input {
            item: "minecraft:gray_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_light_gray_terracotta",
        inputs: &[Input {
            item: "minecraft:light_gray_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_cyan_terracotta",
        inputs: &[Input {
            item: "minecraft:cyan_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_purple_terracotta",
        inputs: &[Input {
            item: "minecraft:purple_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_blue_terracotta",
        inputs: &[Input {
            item: "minecraft:blue_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_brown_terracotta",
        inputs: &[Input {
            item: "minecraft:brown_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_green_terracotta",
        inputs: &[Input {
            item: "minecraft:green_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_red_terracotta",
        inputs: &[Input {
            item: "minecraft:red_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/brick_dust_from_terracotta.json (tag minecraft:terracotta)
        id: "modern_industrialization:terracotta_to_brick_dust_from_black_terracotta",
        inputs: &[Input {
            item: "minecraft:black_terracotta",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:brick_dust",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp",
        inputs: &[Input {
            item: "minecraft:oak_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_dark_oak_log",
        inputs: &[Input {
            item: "minecraft:dark_oak_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_dark_oak_wood",
        inputs: &[Input {
            item: "minecraft:dark_oak_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_dark_oak_log",
        inputs: &[Input {
            item: "minecraft:stripped_dark_oak_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_dark_oak_wood",
        inputs: &[Input {
            item: "minecraft:stripped_dark_oak_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_pale_oak_log",
        inputs: &[Input {
            item: "minecraft:pale_oak_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_pale_oak_wood",
        inputs: &[Input {
            item: "minecraft:pale_oak_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_pale_oak_log",
        inputs: &[Input {
            item: "minecraft:stripped_pale_oak_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_pale_oak_wood",
        inputs: &[Input {
            item: "minecraft:stripped_pale_oak_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_oak_wood",
        inputs: &[Input {
            item: "minecraft:oak_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_oak_log",
        inputs: &[Input {
            item: "minecraft:stripped_oak_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_oak_wood",
        inputs: &[Input {
            item: "minecraft:stripped_oak_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_acacia_log",
        inputs: &[Input {
            item: "minecraft:acacia_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_acacia_wood",
        inputs: &[Input {
            item: "minecraft:acacia_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_acacia_log",
        inputs: &[Input {
            item: "minecraft:stripped_acacia_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_acacia_wood",
        inputs: &[Input {
            item: "minecraft:stripped_acacia_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_birch_log",
        inputs: &[Input {
            item: "minecraft:birch_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_birch_wood",
        inputs: &[Input {
            item: "minecraft:birch_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_birch_log",
        inputs: &[Input {
            item: "minecraft:stripped_birch_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_birch_wood",
        inputs: &[Input {
            item: "minecraft:stripped_birch_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_jungle_log",
        inputs: &[Input {
            item: "minecraft:jungle_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_jungle_wood",
        inputs: &[Input {
            item: "minecraft:jungle_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_jungle_log",
        inputs: &[Input {
            item: "minecraft:stripped_jungle_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_jungle_wood",
        inputs: &[Input {
            item: "minecraft:stripped_jungle_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_spruce_log",
        inputs: &[Input {
            item: "minecraft:spruce_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_spruce_wood",
        inputs: &[Input {
            item: "minecraft:spruce_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_spruce_log",
        inputs: &[Input {
            item: "minecraft:stripped_spruce_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_spruce_wood",
        inputs: &[Input {
            item: "minecraft:stripped_spruce_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_mangrove_log",
        inputs: &[Input {
            item: "minecraft:mangrove_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_mangrove_wood",
        inputs: &[Input {
            item: "minecraft:mangrove_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_mangrove_log",
        inputs: &[Input {
            item: "minecraft:stripped_mangrove_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_mangrove_wood",
        inputs: &[Input {
            item: "minecraft:stripped_mangrove_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_cherry_log",
        inputs: &[Input {
            item: "minecraft:cherry_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_cherry_wood",
        inputs: &[Input {
            item: "minecraft:cherry_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_cherry_log",
        inputs: &[Input {
            item: "minecraft:stripped_cherry_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_cherry_wood",
        inputs: &[Input {
            item: "minecraft:stripped_cherry_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_poplar_log",
        inputs: &[Input {
            item: "minecraft:poplar_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_poplar_wood",
        inputs: &[Input {
            item: "minecraft:poplar_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_poplar_log",
        inputs: &[Input {
            item: "minecraft:stripped_poplar_log",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_poplar_wood",
        inputs: &[Input {
            item: "minecraft:stripped_poplar_wood",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_crimson_stem",
        inputs: &[Input {
            item: "minecraft:crimson_stem",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_crimson_stem",
        inputs: &[Input {
            item: "minecraft:stripped_crimson_stem",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_crimson_hyphae",
        inputs: &[Input {
            item: "minecraft:crimson_hyphae",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_crimson_hyphae",
        inputs: &[Input {
            item: "minecraft:stripped_crimson_hyphae",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_warped_stem",
        inputs: &[Input {
            item: "minecraft:warped_stem",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_warped_stem",
        inputs: &[Input {
            item: "minecraft:stripped_warped_stem",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_warped_hyphae",
        inputs: &[Input {
            item: "minecraft:warped_hyphae",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/macerator/wood_pulp.json (tag minecraft:logs)
        id: "modern_industrialization:oak_log_to_wood_pulp_from_stripped_warped_hyphae",
        inputs: &[Input {
            item: "minecraft:stripped_warped_hyphae",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:wood_pulp",
            amount: 12,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/blue_dye1.json (tag c:dusts/lapis)
        id: "modern_industrialization:lapis_dust_to_blue_dye",
        inputs: &[Input {
            item: "modern_industrialization:lapis_dust",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:blue_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string",
        inputs: &[Input {
            item: "minecraft:white_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_orange_wool",
        inputs: &[Input {
            item: "minecraft:orange_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_magenta_wool",
        inputs: &[Input {
            item: "minecraft:magenta_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_light_blue_wool",
        inputs: &[Input {
            item: "minecraft:light_blue_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_yellow_wool",
        inputs: &[Input {
            item: "minecraft:yellow_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_lime_wool",
        inputs: &[Input {
            item: "minecraft:lime_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_pink_wool",
        inputs: &[Input {
            item: "minecraft:pink_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_gray_wool",
        inputs: &[Input {
            item: "minecraft:gray_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_light_gray_wool",
        inputs: &[Input {
            item: "minecraft:light_gray_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_cyan_wool",
        inputs: &[Input {
            item: "minecraft:cyan_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_purple_wool",
        inputs: &[Input {
            item: "minecraft:purple_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_blue_wool",
        inputs: &[Input {
            item: "minecraft:blue_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_brown_wool",
        inputs: &[Input {
            item: "minecraft:brown_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_green_wool",
        inputs: &[Input {
            item: "minecraft:green_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_red_wool",
        inputs: &[Input {
            item: "minecraft:red_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/macerator/strings.json (tag minecraft:wool)
        id: "modern_industrialization:white_wool_to_string_from_black_wool",
        inputs: &[Input {
            item: "minecraft:black_wool",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:string",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
];

// ---------------------------------------------------------------------------
// Slice 2: the coke oven multiblock
// ---------------------------------------------------------------------------

/// The controller's block id: upstream's `MultiblockMachines.cokeOven`.
pub const COKE_OVEN_ID: &str = "modern_industrialization:coke_oven";

/// The block the shell must be: upstream's `SimpleMember.forBlock(() -> Blocks.BRICKS)`.
/// The coke oven is the one multiblock whose casing is vanilla's brick, which is
/// why its shell is not one of the mod's own machine blocks.
pub const COKE_OVEN_BRICK: &str = "minecraft:bricks";

/// The hollow interior of the middle layer. Upstream's `add3by3(hollow = true)`
/// skips `(0, 0, 1)` and `ShapeTemplate.build()` removes the controller's own
/// `(0, 0, 0)`, so neither position is part of the shape and neither is checked:
/// air, stone or a machine there is the player's business.
pub const COKE_OVEN_INTERIOR: [i32; 3] = [0, 0, 1];

/// The bronze item input hatch: one input slot
/// (`MultiblockHatches.BRONZE_ITEM`, `registerItemHatches(…, rows 1, columns 1,
/// …)`).
pub const BRONZE_ITEM_INPUT_HATCH: &str = "modern_industrialization:bronze_item_input_hatch";

/// The bronze item output hatch: one output slot.
pub const BRONZE_ITEM_OUTPUT_HATCH: &str = "modern_industrialization:bronze_item_output_hatch";

/// The bronze fluid input hatch: one 4,000 mB tank (`registerFluidHatches(…, 4)`).
pub const BRONZE_FLUID_INPUT_HATCH: &str = "modern_industrialization:bronze_fluid_input_hatch";

/// The bronze fluid output hatch: one 4,000 mB tank.
pub const BRONZE_FLUID_OUTPUT_HATCH: &str = "modern_industrialization:bronze_fluid_output_hatch";

/// The bronze fluid hatch's tank, in millibuckets: upstream's
/// `registerFluidHatches("Bronze", "bronze", …, 4)` is four buckets.
pub const BRONZE_FLUID_HATCH_CAPACITY: i32 = 4 * 1_000;

/// The bricked bronze casing block of the add-on's pyrolyse oven shell
/// (`MIMaterials`' `MACHINE_CASING_SPECIAL.of("Bronze Plated Bricks", …)`).
pub const BRONZE_PLATED_BRICKS: &str = "modern_industrialization:bronze_plated_bricks";

/// The cupronickel coil block (`MIParts.COIL` for cupronickel; the add-on's
/// `pyrolyse_oven_tier` data map keys batch 8 on it).
pub const CUPRONICKEL_COIL: &str = "modern_industrialization:cupronickel_coil";

/// The kanthal coil block (batch 32 in the add-on's data map).
pub const KANTHAL_COIL: &str = "modern_industrialization:kanthal_coil";

/// The hatch kinds the coke oven's end-layer positions accept: upstream's
/// `HatchFlags.Builder().with(ITEM_INPUT).with(ITEM_OUTPUT).with(FLUID_INPUT)
/// .with(FLUID_OUTPUT).build()` plus the **energy family** this slice adds.
///
/// Upstream's coke oven is a steam machine and its own `HatchFlags` name only the
/// four item/fluid kinds; a position that accepts `ENERGY_INPUT` is an *electric*
/// multiblock's (`AbstractElectricCraftingMultiblockBlockEntity`'s
/// `appendEnergyInputs`). This port has no electric multiblock yet, so the coke
/// oven carries the energy hatch's aggregation — the one controller this slice
/// owns — and `notes.md` records that as a deviation: a player can build a coke
/// oven shell with an energy hatch in it, where upstream would refuse the shape.
pub const COKE_OVEN_HATCHES: &[HatchKind] = &[
    HatchKind::ItemInput,
    HatchKind::ItemOutput,
    HatchKind::FluidInput,
    HatchKind::FluidOutput,
    HatchKind::EnergyHatch {
        tier: HatchTier::Lv,
        input: true,
    },
    HatchKind::EnergyHatch {
        tier: HatchTier::Lv,
        input: false,
    },
    HatchKind::EnergyHatch {
        tier: HatchTier::Mv,
        input: true,
    },
    HatchKind::EnergyHatch {
        tier: HatchTier::Mv,
        input: false,
    },
    HatchKind::EnergyHatch {
        tier: HatchTier::Hv,
        input: true,
    },
    HatchKind::EnergyHatch {
        tier: HatchTier::Hv,
        input: false,
    },
    HatchKind::EnergyHatch {
        tier: HatchTier::Ev,
        input: true,
    },
    HatchKind::EnergyHatch {
        tier: HatchTier::Ev,
        input: false,
    },
    HatchKind::EnergyHatch {
        tier: HatchTier::Superconductor,
        input: true,
    },
    HatchKind::EnergyHatch {
        tier: HatchTier::Superconductor,
        input: false,
    },
];

/// A cable tier: upstream's `CableTier`, which decides an energy hatch's buffer.
///
/// `CableTier`'s `eu` is the EU a tick the tier carries — 32, 128, 1,024, 8,192
/// and 128,000,000 — and `EnergyHatch`'s buffer is `30 * 20 * tier.getEu()` EU
/// (one second of that tier's transfer, in EU). The five tiers are the ones
/// `MultiblockHatches.registerEnergyHatches` registers in base MI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HatchTier {
    /// Low voltage: 32 EU/t.
    Lv,
    /// Medium voltage: 128 EU/t.
    Mv,
    /// High voltage: 1,024 EU/t.
    Hv,
    /// Extreme voltage: 8,192 EU/t.
    Ev,
    /// Superconductor: 128,000,000 EU/t.
    Superconductor,
}

impl HatchTier {
    /// Every tier base MI registers, in `CableTier`'s own order.
    pub const ALL: [Self; 5] = [Self::Lv, Self::Mv, Self::Hv, Self::Ev, Self::Superconductor];

    /// The block-id prefix and `CableTier.name` (`lv`, …, `superconductor`).
    #[must_use]
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Lv => "lv",
            Self::Mv => "mv",
            Self::Hv => "hv",
            Self::Ev => "ev",
            Self::Superconductor => "superconductor",
        }
    }

    /// The tier a block-id prefix names.
    #[must_use]
    pub fn from_prefix(prefix: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.prefix() == prefix)
    }

    /// `CableTier.eu`: the EU a tick the tier carries (`getEu`).
    #[must_use]
    pub fn eu(self) -> i64 {
        match self {
            Self::Lv => 32,
            Self::Mv => 128,
            Self::Hv => 1_024,
            Self::Ev => 8_192,
            Self::Superconductor => 128_000_000,
        }
    }

    /// The hatch's buffer in FE: upstream's `30 * 20 * tier.getEu()` EU at this
    /// mod's own 1 EU = 10 FE.
    ///
    /// The superconductor tier's 76,800,000,000 EU do not fit this pin's 32-bit FE
    /// buffer (`ModEnergyBuffer::capacity` is an `i32`), so it keeps the largest it
    /// can — `i32::MAX` FE, 214,748,364 EU, 0.28 % of upstream's — and `notes.md`
    /// records the difference rather than hiding it.
    #[must_use]
    pub fn capacity_fe(self) -> i32 {
        let fe = 600 * self.eu() * i64::from(FE_PER_EU);
        i32::try_from(fe).unwrap_or(i32::MAX)
    }
}

/// The steam tier's EU a tick: `SteamCraftingMultiblockBlockEntity.getBaseRecipeEu`
/// is `overclockComponent.getRecipeEu(steelHatches ? 4 : 2)` and `getMaxRecipeEu`
/// returns the same, so a coke oven runs at exactly 2 EU/t (20 FE/t) with the
/// bronze hatches the jar's shape allows, and the steel hatches' 4 EU/t are not
/// ported. There is no overclock: the recipe always costs `eu * duration`.
pub const COKE_EU: i32 = 2;

/// The controller's buffer in FE. Upstream's steam machines store steam, not EU
/// (`SteamHelper.consumeSteamEu`: 1 mB of steam is 1 EU); the pin cannot keep a
/// mod's fluid in a block-entity tank, so this slice stores the same amount of
/// energy as FE at the mod's own ratio — 3,200 EU = 32,000 FE, the LV tier's
/// buffer, as slice 1's electric macerator does. `notes.md` records the deviation.
pub const COKE_CAPACITY_FE: i32 = CAPACITY_FE;

/// One position of a multiblock shape and the block that must be there
/// (upstream's `ShapeTemplate.simpleMembers`: an offset from the controller and
/// a `SimpleMember`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShellMember {
    /// The position relative to the controller's own block.
    pub offset: [i32; 3],
    /// The block id the position must hold when it holds no hatch.
    pub block: &'static str,
    /// The hatch kinds this position may hold *instead of* `block` — upstream's
    /// `HatchFlags` for the position. Empty means brick only.
    pub hatches: &'static [HatchKind],
}

impl ShellMember {
    /// A position that must hold the shell's own block: upstream's
    /// `HatchFlags.NO_HATCH`.
    const fn brick(offset: [i32; 3], block: &'static str) -> Self {
        Self {
            offset,
            block,
            hatches: &[],
        }
    }

    /// A position that may hold any of the coke oven's hatch kinds.
    const fn hatchable(offset: [i32; 3]) -> Self {
        Self {
            offset,
            block: COKE_OVEN_BRICK,
            hatches: COKE_OVEN_HATCHES,
        }
    }

    /// Whether this position accepts `kind` instead of its own block.
    #[must_use]
    pub fn allows(&self, kind: HatchKind) -> bool {
        self.hatches.contains(&kind)
    }
}

/// A kind of hatch a multiblock position may hold: the four kinds the coke
/// oven's `HatchFlags` allows and the energy family `MultiBlockHatches` registers
/// (ten blocks: five cable tiers, in and out). Upstream's `HatchType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HatchKind {
    /// An item hatch the multiblock takes its inputs from.
    ItemInput,
    /// An item hatch the multiblock puts its outputs into.
    ItemOutput,
    /// A fluid hatch the multiblock takes its inputs from.
    FluidInput,
    /// A fluid hatch the multiblock puts its outputs into.
    FluidOutput,
    /// An energy hatch of one cable tier: upstream's `EnergyHatch`, whose
    /// `appendEnergyInputs`/`appendEnergyOutputs` put its buffer into the
    /// multiblock's (`AbstractElectricCraftingMultiblockBlockEntity`).
    EnergyHatch {
        /// The cable tier, which decides the buffer (`HatchTier::capacity_fe`).
        tier: HatchTier,
        /// Whether it feeds the multiblock (an input hatch) or drains it.
        input: bool,
    },
}

impl HatchKind {
    /// Every kind slice 3 ports, in upstream's registration order.
    pub const ALL: [Self; 4] = [
        Self::ItemInput,
        Self::ItemOutput,
        Self::FluidInput,
        Self::FluidOutput,
    ];

    /// The energy hatches, in `registerEnergyHatches`'s order: one input and one
    /// output per tier, tier by tier.
    pub const ENERGY: [Self; 10] = [
        Self::EnergyHatch {
            tier: HatchTier::Lv,
            input: true,
        },
        Self::EnergyHatch {
            tier: HatchTier::Lv,
            input: false,
        },
        Self::EnergyHatch {
            tier: HatchTier::Mv,
            input: true,
        },
        Self::EnergyHatch {
            tier: HatchTier::Mv,
            input: false,
        },
        Self::EnergyHatch {
            tier: HatchTier::Hv,
            input: true,
        },
        Self::EnergyHatch {
            tier: HatchTier::Hv,
            input: false,
        },
        Self::EnergyHatch {
            tier: HatchTier::Ev,
            input: true,
        },
        Self::EnergyHatch {
            tier: HatchTier::Ev,
            input: false,
        },
        Self::EnergyHatch {
            tier: HatchTier::Superconductor,
            input: true,
        },
        Self::EnergyHatch {
            tier: HatchTier::Superconductor,
            input: false,
        },
    ];

    /// Every hatch kind this slice ships: the four item/fluid kinds, then the ten
    /// energy ones.
    pub fn every() -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().chain(Self::ENERGY)
    }

    /// The block this kind is made of: the bronze hatch or the tier's energy hatch.
    #[must_use]
    pub fn block(self) -> &'static str {
        match self {
            Self::ItemInput => BRONZE_ITEM_INPUT_HATCH,
            Self::ItemOutput => BRONZE_ITEM_OUTPUT_HATCH,
            Self::FluidInput => BRONZE_FLUID_INPUT_HATCH,
            Self::FluidOutput => BRONZE_FLUID_OUTPUT_HATCH,
            Self::EnergyHatch { tier, input } => match (tier, input) {
                (HatchTier::Lv, true) => "modern_industrialization:lv_energy_input_hatch",
                (HatchTier::Lv, false) => "modern_industrialization:lv_energy_output_hatch",
                (HatchTier::Mv, true) => "modern_industrialization:mv_energy_input_hatch",
                (HatchTier::Mv, false) => "modern_industrialization:mv_energy_output_hatch",
                (HatchTier::Hv, true) => "modern_industrialization:hv_energy_input_hatch",
                (HatchTier::Hv, false) => "modern_industrialization:hv_energy_output_hatch",
                (HatchTier::Ev, true) => "modern_industrialization:ev_energy_input_hatch",
                (HatchTier::Ev, false) => "modern_industrialization:ev_energy_output_hatch",
                (HatchTier::Superconductor, true) => {
                    "modern_industrialization:superconductor_energy_input_hatch"
                }
                (HatchTier::Superconductor, false) => {
                    "modern_industrialization:superconductor_energy_output_hatch"
                }
            },
        }
    }

    /// The kind a block id is, if it is one of this slice's hatches.
    #[must_use]
    pub fn from_block(block: &str) -> Option<Self> {
        Self::every().find(|kind| kind.block() == block)
    }

    /// The stable number this port saves in a controller's `hatchKinds`: 0–3 for
    /// the item/fluid kinds, then 4–13 for the energy ones, tier by tier.
    #[must_use]
    pub fn code(self) -> i32 {
        match self {
            Self::ItemInput => 0,
            Self::ItemOutput => 1,
            Self::FluidInput => 2,
            Self::FluidOutput => 3,
            Self::EnergyHatch { .. } => {
                let index = Self::ENERGY
                    .iter()
                    .position(|kind| *kind == self)
                    .unwrap_or(0);
                4 + i32::try_from(index).unwrap_or(0)
            }
        }
    }

    /// The kind a saved code is, if it is one.
    #[must_use]
    pub fn from_code(code: i32) -> Option<Self> {
        Self::every().find(|kind| kind.code() == code)
    }

    /// Whether the hatch takes items or fluid out of the multiblock.
    #[must_use]
    pub fn is_item(self) -> bool {
        matches!(self, Self::ItemInput | Self::ItemOutput)
    }

    /// Whether the hatch carries energy rather than an item or a fluid.
    #[must_use]
    pub fn is_energy(self) -> bool {
        matches!(self, Self::EnergyHatch { .. })
    }

    /// Whether the hatch feeds the multiblock rather than draining it.
    #[must_use]
    pub fn is_input(self) -> bool {
        match self {
            Self::ItemInput | Self::FluidInput => true,
            Self::ItemOutput | Self::FluidOutput => false,
            Self::EnergyHatch { input, .. } => input,
        }
    }

    /// The hatch's own FE capacity: the tier's buffer for an energy hatch, 0 for
    /// the item and fluid kinds (which hold no energy).
    #[must_use]
    pub fn capacity_fe(self) -> i32 {
        match self {
            Self::EnergyHatch { tier, .. } => tier.capacity_fe(),
            Self::ItemInput | Self::ItemOutput | Self::FluidInput | Self::FluidOutput => 0,
        }
    }
}

/// Whether a block id is any of this slice's hatches (a change of one can
/// change a shell match, exactly as a brick's can).
#[must_use]
pub fn is_hatch(block: &str) -> bool {
    HatchKind::from_block(block).is_some()
}

/// The coke oven's shell, exactly as tag 2.5.12 builds it:
///
/// ```java
/// ShapeTemplate cokeOvenShape = new ShapeTemplate.Builder(MachineCasings.BRICKS)
///         .add3by3Levels(-1, 1, bricks, cokeOvenHatches).build();
/// ```
///
/// `add3by3Levels(-1, 1, …)` writes the full 3×3 at y=-1, the 3×3 at y=0 with the
/// interior `(0,0,1)` hollowed out, and the full 3×3 at y=1; `build()` then
/// removes `(0,0,0)`, the controller's own position. That is 9 + 7 + 9 = 25
/// members, all `minecraft:bricks`, in a 3×3×3 box whose front-centre of the
/// middle layer is the controller and which extends two blocks to +z.
pub const COKE_OVEN_SHELL: &[ShellMember] = &[
    // y = -1: the full 3x3 floor (upstream: hatchable, `add3by3(-1, …, false, …)`).
    ShellMember::hatchable([-1, -1, 0]),
    ShellMember::hatchable([0, -1, 0]),
    ShellMember::hatchable([1, -1, 0]),
    ShellMember::hatchable([-1, -1, 1]),
    ShellMember::hatchable([0, -1, 1]),
    ShellMember::hatchable([1, -1, 1]),
    ShellMember::hatchable([-1, -1, 2]),
    ShellMember::hatchable([0, -1, 2]),
    ShellMember::hatchable([1, -1, 2]),
    // y = 0: the ring around the hollow interior and the controller (7). The
    // jar gives these positions `HatchFlags.NO_HATCH`: bricks only.
    ShellMember::brick([-1, 0, 0], COKE_OVEN_BRICK),
    ShellMember::brick([1, 0, 0], COKE_OVEN_BRICK),
    ShellMember::brick([-1, 0, 1], COKE_OVEN_BRICK),
    ShellMember::brick([1, 0, 1], COKE_OVEN_BRICK),
    ShellMember::brick([-1, 0, 2], COKE_OVEN_BRICK),
    ShellMember::brick([0, 0, 2], COKE_OVEN_BRICK),
    ShellMember::brick([1, 0, 2], COKE_OVEN_BRICK),
    // y = 1: the full 3x3 roof (upstream: hatchable).
    ShellMember::hatchable([-1, 1, 0]),
    ShellMember::hatchable([0, 1, 0]),
    ShellMember::hatchable([1, 1, 0]),
    ShellMember::hatchable([-1, 1, 1]),
    ShellMember::hatchable([0, 1, 1]),
    ShellMember::hatchable([1, 1, 1]),
    ShellMember::hatchable([-1, 1, 2]),
    ShellMember::hatchable([0, 1, 2]),
    ShellMember::hatchable([1, 1, 2]),
];
/// Whether a block change can change a coke oven's match: only a shell member's
/// block or the controller's own block can, so a world full of leaf decay and
/// water flow does not make the glue read 25 blocks per change.
#[must_use]
pub fn shell_relevant(old: &str, new: &str) -> bool {
    [old, new]
        .iter()
        .any(|id| *id == COKE_OVEN_BRICK || *id == COKE_OVEN_ID || is_hatch(id))
}

/// The world as a shape match sees it: the block id at an absolute position.
///
/// The id is owned because not every source can borrow one: a command reads a
/// [`crate::BlockState`] and formats its id, while `block_changed` already has
/// the string. A match is 25 reads on a block update, never per tick, so the
/// allocation is not on a hot path.
pub trait Shell {
    /// The block at `pos`, or `None` where the level has none.
    fn block_at(&self, pos: [i32; 3]) -> Option<String>;
}

/// What a shape match found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShellMatch {
    /// Whether every member holds its declared block or an allowed hatch.
    pub formed: bool,
    /// How many members are wrong or missing (upstream's "missing blocks").
    pub missing: u8,
    /// Every hatchable position that holds a hatch, and the kind it holds: the
    /// per-position `Option<HatchKind>` the shell template's `HatchFlags`
    /// resolves to. Saved in the controller's `hatchKinds`.
    pub hatches: Vec<([i32; 3], HatchKind)>,
}

/// Whether the block at a member's position satisfies it: the member's own
/// block, or a hatch whose kind the position's `HatchFlags` allows.
fn member_holds(member: &ShellMember, block: Option<&str>) -> bool {
    match block {
        Some(id) if id == member.block => true,
        Some(id) => HatchKind::from_block(id).is_some_and(|kind| member.allows(kind)),
        None => false,
    }
}

/// Matches `members` around the controller at `origin`.
#[must_use]
pub fn match_shell(shell: &dyn Shell, origin: [i32; 3], members: &[ShellMember]) -> ShellMatch {
    let mut missing = 0;
    let mut hatches = Vec::new();
    for member in members {
        let pos = [
            origin[0] + member.offset[0],
            origin[1] + member.offset[1],
            origin[2] + member.offset[2],
        ];
        let block = shell.block_at(pos);
        if !member_holds(member, block.as_deref()) {
            missing += 1;
            continue;
        }
        if members_hatch_position(member)
            && let Some(kind) = block.as_deref().and_then(HatchKind::from_block)
        {
            hatches.push((member.offset, kind));
        }
    }
    ShellMatch {
        formed: missing == 0,
        missing,
        hatches,
    }
}

/// Whether a position accepts hatches at all (upstream's `hatchFlags` map).
fn members_hatch_position(member: &ShellMember) -> bool {
    !member.hatches.is_empty()
}

/// The coke oven's hatchable positions, in the order its controller saves their
/// kinds (`hatchKinds`).
pub fn hatch_members() -> impl Iterator<Item = &'static ShellMember> {
    COKE_OVEN_SHELL
        .iter()
        .filter(|member| members_hatch_position(member))
}

/// What a coke oven saves, so a reload resumes its run and its shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OvenSaved {
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// Whether the shell matched at the last check.
    pub formed: bool,
    /// The members that were wrong or missing at the last check.
    pub missing: u8,
}

/// What `/modern_industrialization info` prints for a coke oven.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OvenStatus {
    /// Stored FE.
    pub energy: i32,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// Whether the shell matched at the last check.
    pub formed: bool,
    /// The members that were wrong or missing at the last check.
    pub missing: u8,
    /// Progress through the active run, in thousandths.
    pub progress_permille: u16,
}

/// The coke oven's state: its buffer, its run, and whether its shell matches.
///
/// Upstream's `AbstractCraftingMultiblockBlockEntity` ticks its `CrafterComponent`
/// only while the shape matches (`OperatingState.NORMAL_OPERATION`); while it does
/// not (`NOT_MATCHED`) the crafter is not ticked at all, so a run is paused and
/// resumes (`TRYING_TO_RESUME`) once the shell is whole again. This type is that
/// state machine without the level: the glue writes [`formed`](Self::formed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CokeOven {
    /// Stored FE.
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// Whether the shell matched at the last check.
    pub formed: bool,
    /// The members that were wrong or missing at the last check.
    pub missing: u8,
}

impl CokeOven {
    /// The oven a saved compound describes; a recipe the table no longer holds
    /// resets the run, as upstream resets `usedEnergy` for a lost recipe.
    pub fn from_saved(saved: &OvenSaved) -> Self {
        let active = saved.active.filter(|id| coke_recipe(id).is_some());
        let (used_eu, recipe_energy, recipe_max_eu) = match active {
            Some(_) => (
                saved.used_eu.max(0),
                saved.recipe_energy.max(0),
                saved.recipe_max_eu.max(0),
            ),
            None => (0, 0, 0),
        };
        Self {
            energy: saved.energy.clamp(0, COKE_CAPACITY_FE),
            used_eu,
            recipe_energy,
            recipe_max_eu,
            active,
            formed: saved.formed,
            missing: saved.missing.min(COKE_OVEN_SHELL.len() as u8),
        }
    }

    /// What to save.
    pub fn saved(&self) -> OvenSaved {
        OvenSaved {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            active: self.active,
            formed: self.formed,
            missing: self.missing,
        }
    }

    /// Takes up to `amount` FE into the buffer, answering how many it took.
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, COKE_CAPACITY_FE - self.energy);
        self.energy += taken;
        taken
    }

    /// What the info command prints.
    pub fn status(&self) -> OvenStatus {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        OvenStatus {
            energy: self.energy,
            recipe_max_eu: self.recipe_max_eu,
            active: self.active,
            formed: self.formed,
            missing: self.missing,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick of `CrafterComponent` at the steam tier's 2 EU/t.
    ///
    /// An unformed oven ticks nothing: the run stays exactly where it was, no
    /// energy is taken and no input is consumed, which is upstream's
    /// `NOT_MATCHED` branch.
    pub fn tick(&mut self, slots: &mut dyn Slots, roll: &mut dyn FnMut() -> u32) -> Tick {
        if !self.formed {
            return Tick::default();
        }
        let mut started = false;

        // START, or resume the paused run upstream puts in TRYING_TO_RESUME.
        if self.used_eu == 0 && self.energy >= FE_PER_EU {
            let resumable = self
                .active
                .and_then(coke_recipe)
                .filter(|found| can_start(found, slots));
            let found =
                resumable.or_else(|| COKE_RECIPES.iter().find(|found| can_start(found, slots)));
            if let Some(found) = found {
                take_inputs(found, slots);
                self.active = Some(found.id);
                self.used_eu = 0;
                self.recipe_energy = found.total_eu();
                self.recipe_max_eu = i64::from(COKE_EU);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(coke_recipe) {
            self.recipe_max_eu = i64::from(COKE_EU);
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
                    apply_outputs(found, slots, roll);
                    self.used_eu = 0;
                    crafted = Some(found.id);
                }
            }
        }
        // The steam oven has no efficiency ticks, so a finished run clears its
        // recipe at once (`clearActiveRecipeIfPossible` with 0 ticks).
        if self.used_eu == 0 && crafted.is_some() {
            self.active = None;
        }

        Tick {
            energy_used_eu,
            crafted,
            active: energy_used_eu > 0,
        }
    }
}

/// [`COKE_OVEN_ID`]'s entity check, as [`is_macerator`] is for the macerator.
#[must_use]
pub fn is_coke_oven(entity_id: &str) -> bool {
    entity_id == COKE_OVEN_ID
}

/// The coke oven recipe with this id, if the table holds it.
pub fn coke_recipe(id: &str) -> Option<&'static MachineRecipe> {
    COKE_RECIPES.iter().find(|recipe| recipe.id == id)
}

/// The coke oven recipes this slice carries, from the jar's
/// `data/modern_industrialization/recipe/materials/coke_oven/`.
///
/// Both rows are the jar's own: `coke.json` (1 coal → 1 coke at 2 EU/t for 600
/// ticks) and `coke_dust.json` (1 `#c:dusts/coal` → 1 coke dust, the tag resolved
/// to this package's own coal dust). Each jar recipe also names a **fluid**
/// output — 500 mB of `modern_industrialization:creosote` at 50% — which this
/// slice does not model: a fluid tank for the mod's own fluid is the gap recorded
/// in `notes.md`, and dropping a chance output is upstream's own behaviour when a
/// machine has nowhere to put it.
pub const COKE_RECIPES: &[MachineRecipe] = &[
    MachineRecipe {
        // materials/coke_oven/coke.json
        id: "modern_industrialization:coke_oven_coal_to_coke",
        inputs: &[Input {
            item: "minecraft:coal",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:coke",
            amount: 1,
            permille: 10000,
        }],
        eu: COKE_EU,
        duration: 600,
    },
    MachineRecipe {
        // materials/coke_oven/coke_dust.json (tag c:dusts/coal)
        id: "modern_industrialization:coke_oven_coal_dust_to_coke_dust",
        inputs: &[Input {
            item: "modern_industrialization:coal_dust",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:coke_dust",
            amount: 1,
            permille: 10000,
        }],
        eu: COKE_EU,
        duration: 600,
    },
];

// ---------------------------------------------------------------------------
// Slice 3: hatches, casings and the mod-readable coke recipe kind
// ---------------------------------------------------------------------------

/// The coke oven's recipe kind, registered with the game and read by another
/// mod through `recipes_of_type`: upstream's `MIMachineRecipeTypes.COKE_OVEN`
/// serializes under `modern_industrialization:coke_oven`. The machine's table
/// stays [`COKE_RECIPES`]; the shipped `data/modern_industrialization/recipe/
/// coke_oven/` files are the same two runs in the kind another mod can read,
/// and a test pins the two together.
pub const COKE_RECIPE_KIND: &str = "modern_industrialization:coke_oven";

/// The shipped recipe files of [`COKE_RECIPE_KIND`], as the package's
/// `data/modern_industrialization/recipe/coke_oven/` carries them.
pub const COKE_RECIPE_FILES: &[(&str, &str)] = &[
    (
        "modern_industrialization:coke_oven/coke",
        include_str!("../data/modern_industrialization/recipe/coke_oven/coke.json"),
    ),
    (
        "modern_industrialization:coke_oven/coke_dust",
        include_str!("../data/modern_industrialization/recipe/coke_oven/coke_dust.json"),
    ),
];

/// How many of `source` a move into `target` lifts: a whole stack into an empty
/// slot, the free room into a stack of the same item, nothing into another
/// item or a full slot. This is the item hatch's pump half — the controller
/// has the other half (`CrafterComponent`'s slots) — and it is pure so the
/// arithmetic is tested without a world.
#[must_use]
pub fn merge_count(source: (&str, u32), target: Option<(&str, u32)>, stack_size: u32) -> u32 {
    let (item, count) = source;
    match target {
        Some((held, amount)) if held == item => stack_size.saturating_sub(amount).min(count),
        Some(_) => 0,
        None => stack_size.min(count),
    }
}

/// How much energy a move lifts from one buffer into another: what the source
/// holds, what the target's room allows, and the move's own limit, whichever is
/// smallest, never negative.
///
/// This is the energy half of the hatch pump (`merge_count` is the item half):
/// upstream's `AbstractElectricCraftingMultiblockBlockEntity.consumeEu` draws the
/// EU straight out of the hatches' `EnergyComponent`s, and this port's glue moves
/// the same energy into the controller's own buffer one tick at a time, so the
/// arithmetic is pure and tested without a world.
#[must_use]
pub fn move_energy_count(from: i32, to: i32, to_capacity: i32, max: i32) -> i32 {
    let room = to_capacity.saturating_sub(to).max(0);
    from.max(0).min(max.max(0)).min(room)
}

/// The add-on `industrialization_overdrive`'s pyrolyse oven shell, as its
/// parent-surface matrix describes it: a 3×3×4 box of 33 members — 17
/// `bronze_plated_bricks`, then 16 coil positions of which the two roof corners
/// may hold a hatch — around a controller with two interior blocks.
///
/// It is a **harness fixture**: the add-on owns the controller and declares its
/// own template; this port owns the matcher, the blocks and the hatch kinds, and
/// `/modern_industrialization shape` matches this template in game so the 3×3×4
/// case is proven before the add-on's slice exists.
#[must_use]
pub fn pyrolyse_shape_fixture() -> Vec<ShellMember> {
    let mut offsets = Vec::new();
    for y in 0..4 {
        for z in 0..3 {
            for x in -1..=1 {
                if [x, y, z] == [0, 0, 0] || [x, y, z] == [0, 0, 1] || [x, y, z] == [0, 0, 2] {
                    continue; // the controller and its two interior blocks
                }
                offsets.push([x, y, z]);
            }
        }
    }
    debug_assert_eq!(
        offsets.len(),
        33,
        "3 x 3 x 4 minus a controller and 2 interior"
    );
    let hatchable = [[-1, 3, 0], [1, 3, 2]];
    offsets
        .into_iter()
        .enumerate()
        .map(|(index, offset)| ShellMember {
            offset,
            block: if index < 17 {
                BRONZE_PLATED_BRICKS
            } else {
                CUPRONICKEL_COIL
            },
            hatches: if hatchable.contains(&offset) {
                COKE_OVEN_HATCHES
            } else {
                &[]
            },
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Slice 5: the steam pair (bronze macerator and bronze furnace)
// ---------------------------------------------------------------------------

/// The bronze macerator's block id (`SingleBlockCraftingMachines`, the bronze
/// tier of the macerator: one item input, four item outputs, no fluid slots
/// of its own).
pub const BRONZE_MACERATOR_ID: &str = "modern_industrialization:bronze_macerator";

/// The bronze furnace's block id (the bronze tier of the furnace: one item
/// input, one item output).
pub const BRONZE_FURNACE_ID: &str = "modern_industrialization:bronze_furnace";

/// Whether a block entity is the bronze macerator.
#[must_use]
pub fn is_bronze_macerator(entity_id: &str) -> bool {
    entity_id == BRONZE_MACERATOR_ID
}

/// Whether a block entity is the bronze furnace.
#[must_use]
pub fn is_bronze_furnace(entity_id: &str) -> bool {
    entity_id == BRONZE_FURNACE_ID
}

/// The bronze tier's rate, EU a tick: `MachineTier.BRONZE("bronze", true, 2,
/// 2)` sets both `maxEu` and `baseEu` to 2, and `SteamCraftingMachineBlockEntity`
/// answers both from the tier, so a steam run has no overclock headroom and
/// takes exactly 2 EU a tick (the gunpowder catalyst is not ported; see
/// `notes.md`).
pub const STEAM_EU: i32 = 2;

/// Buckets in the bronze tier's steam slot: `registerMachineTiers` builds
/// the steam machines with `steamBuckets = 2` for bronze (4 for steel), and
/// `buildComponent` locks that slot to `1000L * steamBuckets` mB of
/// `MIFluids.STEAM`.
pub const STEAM_BUCKETS: i32 = 2;

/// The steam slot's capacity in millibuckets: two buckets, 2,000 mB.
pub const STEAM_CAPACITY_MB: i32 = STEAM_BUCKETS * 1_000;

/// The steam slot's capacity as this port stores it, in FE: `SteamHelper`
/// takes 1 mB of steam per EU, so 2,000 mB is 2,000 EU, stored at the mod's
/// own 1 EU = 10 FE like the coke oven's steam (the pin keeps no mod fluid
/// in a block-entity tank; `notes.md` slice 5).
pub const STEAM_CAPACITY_FE: i32 = STEAM_CAPACITY_MB * FE_PER_EU;

/// What a steam machine saves, so a reload resumes its run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SteamSaved {
    /// Stored FE (the block entity's saved `energy`).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// The active recipe's id.
    pub active: Option<&'static str>,
}

/// What `/modern_industrialization info` prints for a steam machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteamStatus {
    /// Stored FE.
    pub energy: i32,
    /// Steam held, in millibuckets (`energy / FE_PER_EU`: 1 mB is 1 EU).
    pub steam_mb: i32,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// The active recipe's id.
    pub active: Option<&'static str>,
    /// Progress through the active run, in thousandths.
    pub progress_permille: u16,
}

/// One steam crafting machine's state: its steam store and its run.
///
/// Both bronze machines are `SteamCraftingMachineBlockEntity`s over the same
/// `CrafterComponent` tick the electric macerator and the coke oven run, at
/// the bronze tier's fixed 2 EU/t, fed from the locked steam slot instead of
/// an FE buffer (`SteamHelper.consumeSteamEu` over the fluid stacks). The
/// table differs per machine -- the macerator's [`RECIPES`], the furnace's
/// carried [`FURNACE_RECIPES`] merged under the smelting rows loaded at
/// runtime from the player's game data -- so the tick takes it as a
/// parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SteamMachine {
    /// Stored FE (the saved `energy` key).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now.
    pub recipe_max_eu: i64,
    /// The active recipe's id.
    pub active: Option<&'static str>,
}

impl SteamMachine {
    /// The machine a saved compound describes; a recipe the table no longer
    /// holds resets the run.
    pub fn from_saved(saved: &SteamSaved, recipes: &'static [MachineRecipe]) -> Self {
        let active = saved
            .active
            .filter(|id| recipes.iter().any(|recipe| recipe.id == *id));
        let (used_eu, recipe_energy, recipe_max_eu) = match active {
            Some(_) => (
                saved.used_eu.max(0),
                saved.recipe_energy.max(0),
                saved.recipe_max_eu.max(0),
            ),
            None => (0, 0, 0),
        };
        Self {
            energy: saved.energy.clamp(0, STEAM_CAPACITY_FE),
            used_eu,
            recipe_energy,
            recipe_max_eu,
            active,
        }
    }

    /// What to save.
    pub fn saved(&self) -> SteamSaved {
        SteamSaved {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            active: self.active,
        }
    }

    /// Takes up to `amount` FE of steam into the slot, answering how many.
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, STEAM_CAPACITY_FE - self.energy);
        self.energy += taken;
        taken
    }

    /// Steam held, in millibuckets: 1 mB is 1 EU, and the store is FE.
    #[must_use]
    pub fn steam_mb(&self) -> i32 {
        self.energy / FE_PER_EU
    }

    /// What the info command prints.
    pub fn status(&self) -> SteamStatus {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        SteamStatus {
            energy: self.energy,
            steam_mb: self.steam_mb(),
            recipe_max_eu: self.recipe_max_eu,
            active: self.active,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick of `CrafterComponent` at the bronze tier's 2 EU/t,
    /// drawing steam at 1 mB per EU (`SteamHelper.consumeSteamEu`).
    ///
    /// A recipe above the tier's ceiling never starts (`CrafterComponent`
    /// asks `recipe.eu > getMaxRecipeEu()`), which for the bronze tier is
    /// every row above 2 EU/t -- the macerator's four 8 EU/t rows included.
    pub fn tick(
        &mut self,
        recipes: &'static [MachineRecipe],
        slots: &mut dyn Slots,
        roll: &mut dyn FnMut() -> u32,
    ) -> Tick {
        let lookup = |id: &str| recipes.iter().find(|recipe| recipe.id == id);
        let mut started = false;

        // START, or resume the paused run as upstream's TRYING_TO_RESUME does.
        if self.used_eu == 0 && self.energy >= FE_PER_EU {
            let resumable = self
                .active
                .and_then(lookup)
                .filter(|found| found.eu <= STEAM_EU && can_start(found, slots));
            let found = resumable.or_else(|| {
                recipes
                    .iter()
                    .find(|found| found.eu <= STEAM_EU && can_start(found, slots))
            });
            if let Some(found) = found {
                take_inputs(found, slots);
                self.active = Some(found.id);
                self.used_eu = 0;
                self.recipe_energy = found.total_eu();
                self.recipe_max_eu = i64::from(STEAM_EU);
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(lookup) {
            self.recipe_max_eu = i64::from(STEAM_EU);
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
                    apply_outputs(found, slots, roll);
                    self.used_eu = 0;
                    crafted = Some(found.id);
                }
            }
        }
        // No efficiency ticks at the bronze tier, so a finished run clears
        // its recipe at once.
        if self.used_eu == 0 && crafted.is_some() {
            self.active = None;
        }

        Tick {
            energy_used_eu,
            crafted,
            active: energy_used_eu > 0,
        }
    }
}

/// The bronze furnace recipe with this id, if the table holds it.
pub fn furnace_recipe(id: &str) -> Option<&'static MachineRecipe> {
    FURNACE_RECIPES.iter().find(|recipe| recipe.id == id)
}

include!("furnace_recipes.rs");

/// The recipe-file kind the loaded vanilla smelting rows answer under
/// (`Host::recipes_of_type`): the `minecraft:smelting` serializer's own
/// kind, distinct from `blasting`/`smoking`/`campfire_cooking`, which
/// upstream's `RecipeConversions.ofSmelting` does not convert.
pub const SMELTING_KIND: &str = "minecraft:smelting";

/// One smelting recipe as the player's loaded game data holds it, read
/// through `recipes_of_type(SMELTING_KIND)`: the typed `Recipe` fields, not
/// a table this package ships. `plain_item` is the ingredient's single item
/// when the recipe file names a plain item; a tag, list or predicate
/// ingredient has none and is not carried, exactly as the shipped table
/// never carried the tag-ingredient rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedSmelting {
    /// The loaded recipe's id (`<namespace>:<path>`).
    pub id: String,
    /// The loaded recipe's type kind; only [`SMELTING_KIND`] converts.
    pub kind: String,
    /// The plain item ingredient, or `None` for a tag/complex ingredient.
    pub plain_item: Option<String>,
    /// The result item id.
    pub result_item: String,
    /// How many of the result one recipe makes.
    pub result_count: u32,
    /// The file's `cookingtime`, in ticks.
    pub cooking_ticks: Option<i32>,
}

/// One loaded smelting row admitted to the furnace table: upstream's
/// `RecipeConversions.ofSmelting` shape (one item in, the smelting result
/// out, the bronze tier's eu 2 for the recipe's cooking time).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedFurnaceRow {
    /// The loaded recipe's id, kept so the saved run names the recipe the
    /// player's data pack holds.
    pub id: String,
    /// The one item taken.
    pub input: String,
    /// The item given.
    pub output: String,
    /// How many of the output one run gives.
    pub amount: u32,
    /// The loaded cooking time, in ticks.
    pub duration: i32,
}

/// The loaded smelting rows the bronze furnace adds to the carried table.
///
/// A record converts only when it is a `minecraft:smelting` recipe with a
/// plain item ingredient, a non-empty result with a count, and a positive
/// cooking time. Precedence: a carried row wins over a loaded row for the
/// same input (the jar's MI dust rows are this port's own, so a datapack
/// row for `iron_dust` never shadows them), and among loaded rows the
/// first for an input wins, mirroring the game's first-match lookup.
#[must_use]
pub fn furnace_rows_to_add(
    carried: &[MachineRecipe],
    loaded: &[LoadedSmelting],
) -> Vec<LoadedFurnaceRow> {
    let mut rows: Vec<LoadedFurnaceRow> = Vec::new();
    for record in loaded {
        if record.kind != SMELTING_KIND {
            continue;
        }
        let Some(input) = record.plain_item.as_deref().filter(|item| !item.is_empty()) else {
            continue;
        };
        if record.result_item.is_empty() || record.result_count == 0 {
            continue;
        }
        let Some(duration) = record.cooking_ticks.filter(|ticks| *ticks > 0) else {
            continue;
        };
        if carried
            .iter()
            .any(|recipe| recipe.inputs.iter().any(|taken| taken.item == input))
        {
            continue;
        }
        if rows.iter().any(|row| row.input == input) {
            continue;
        }
        rows.push(LoadedFurnaceRow {
            id: record.id.clone(),
            input: input.to_owned(),
            output: record.result_item.clone(),
            amount: record.result_count,
            duration,
        });
    }
    rows
}

// Slice 27: the electric mixer, the mod's second electric single-block
// crafting machine. `SingleBlockCraftingMachines` registers the mixer
// (`"Mixer", "mixer", MIMachineRecipeTypes.MIXER, 4, 2, 2, 2, ..,
// TIER_BRONZE | TIER_STEEL | TIER_ELECTRIC, 16)`: four item inputs, two
// item outputs, two fluid inputs and two fluid outputs of 16 buckets
// (16,000 mB) each, built at the electric tier with
// `MachineTier.LV, 3200` — the macerator's own 32,000 FE buffer, base
// rate and overclock (`machines/init/SingleBlockCraftingMachines.java`
// lines 119-125 and 225-229 in tag 2.5.12). The recipe type
// (`MIMachineRecipeTypes.MIXER`) carries item and fluid inputs and
// outputs; `CrafterComponent` takes every input when a run starts and
// puts the outputs when it ends, fluid inputs included, and a run
// only starts when every input is present and every certain output
// has room. The tank contents live in the block entity's saved
// `fluids` list (the pin's `ModFluidTanks` contract), which this
// machine's tick reads and writes through [`Fluids`]; the game's own
// fluid capability reads and writes the same list, so a pipe or a
// bucket fills what the tick consumes.

/// The electric mixer's block id (`SingleBlockCraftingMachines`, TIER_ELECTRIC).
pub const ELECTRIC_MIXER_ID: &str = "modern_industrialization:electric_mixer";

/// Whether a block entity is this slice's mixer.
#[must_use]
pub fn is_electric_mixer(entity_id: &str) -> bool {
    entity_id == ELECTRIC_MIXER_ID
}

/// The mixer's item input slots (`registerMachineTiers(.., 4, 2, 2, 2, ..)`).
pub const MIXER_INPUT_SLOTS: usize = 4;

/// The mixer's item output slots.
pub const MIXER_OUTPUT_SLOTS: usize = 2;

/// One fluid tank's capacity in millibuckets: the registration's
/// `ioBucketCapacity` of 16 buckets, for each of the two fluid inputs
/// and two fluid outputs.
pub const MIXER_TANK_MB: i32 = 16_000;

/// The saved `fluids` list position of the first fluid output tank
/// (the two input tanks come first, as upstream lists them).
pub const MIXER_FIRST_OUTPUT_TANK: usize = 2;

/// One fluid requirement of a mixer recipe, in millibuckets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FluidInput {
    /// The fluid id the machine matches on (`minecraft:water`).
    pub fluid: &'static str,
    /// How many millibuckets one run takes.
    pub amount: u32,
}

/// One mixer recipe, as the mod's datapack holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MixerRecipe {
    /// A stable id, saved in the block entity's compound.
    pub id: &'static str,
    /// EU a tick, before the tier's base rate and the overclock (`eu`).
    pub eu: i32,
    /// Ticks at `eu` before the overclock (`duration`).
    pub duration: i32,
    /// What one run takes from the item inputs, at the start.
    pub inputs: &'static [Input],
    /// What one run takes from the fluid inputs, at the start.
    pub fluid_input: Option<FluidInput>,
    /// What one run gives, at the end.
    pub outputs: &'static [Output],
}

impl MixerRecipe {
    /// The energy one run costs, `eu * duration`, overclock or not.
    pub fn total_eu(&self) -> i64 {
        i64::from(self.eu) * i64::from(self.duration)
    }
}

/// The mixer recipe with this id, if the table holds it.
#[must_use]
pub fn mixer_recipe(id: &str) -> Option<&'static MixerRecipe> {
    MIXER_RECIPES.iter().find(|recipe| recipe.id == id)
}

/// The fluid input tanks a machine works on: the glue's saved `fluids`
/// list, or a test's bench. Only the input tanks are named here; a
/// carried recipe's outputs are items.
pub trait Fluids {
    /// How many millibuckets of `fluid` the input tanks hold.
    fn count(&self, fluid: &str) -> u32;
    /// Takes up to `amount` millibuckets of `fluid`, answering how many.
    fn take(&mut self, fluid: &str, amount: u32) -> u32;
}

/// Whether a mixer run can start now: every item input is in the
/// slots, the fluid input (if any) is in a tank, and every certain
/// output has room (`CrafterComponent.canStartRecipe`, fluid
/// inputs included).
fn mixer_can_start(recipe: &MixerRecipe, slots: &dyn Slots, fluids: &dyn Fluids) -> bool {
    let inputs = combined(recipe.inputs.iter().map(|input| (input.item, input.amount)));
    if inputs
        .iter()
        .any(|(item, amount)| slots.count(item) < *amount)
    {
        return false;
    }
    if let Some(fluid) = &recipe.fluid_input
        && fluids.count(fluid.fluid) < fluid.amount
    {
        return false;
    }
    let outputs = combined(
        recipe
            .outputs
            .iter()
            .filter(|output| output.permille >= PROBABILITY_SCALE)
            .map(|output| (output.item, output.amount)),
    );
    outputs
        .iter()
        .all(|(item, amount)| slots.room(item, *amount) >= *amount)
}

/// Gives a finished mixer run's outputs, rolling each chance with
/// `roll` (`CrafterComponent.putItemOutputs`).
fn apply_mixer_outputs(recipe: &MixerRecipe, slots: &mut dyn Slots, roll: &mut dyn FnMut() -> u32) {
    for output in recipe.outputs {
        if output.permille < PROBABILITY_SCALE && roll() >= output.permille {
            continue;
        }
        let leftover = slots.put(output.item, output.amount);
        debug_assert_eq!(leftover, 0, "an output without room is lost");
    }
}

/// The electric mixer's state: the buffer, the run in progress and the
/// overclock ticks. The same fields the macerator saves, under the
/// same keys, because both machines are upstream's one
/// `ElectricCraftingMachineBlockEntity` tick at the LV tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mixer {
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

impl Mixer {
    /// The machine a saved compound describes; a recipe the table no
    /// longer holds resets the run, as upstream resets `usedEnergy`
    /// for a lost recipe.
    #[must_use]
    pub fn from_saved(saved: &Saved) -> Self {
        let active = saved.active.filter(|id| mixer_recipe(id).is_some());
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
    #[must_use]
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
    #[must_use]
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

    /// One server tick (`CrafterComponent.tickRecipe` over the mixer
    /// table): start a run if the buffer holds at least 1 EU and
    /// every input is present, taking the item and fluid inputs at
    /// the start; feed it `recipe_max_eu` EU; finish it into the
    /// output slots; and move the overclock ticks.
    pub fn tick(
        &mut self,
        slots: &mut dyn Slots,
        fluids: &mut dyn Fluids,
        roll: &mut dyn FnMut() -> u32,
    ) -> Tick {
        let mut started = false;

        // START. A warm machine only restarts its own recipe, as
        // upstream's `getRecipes` answers the active recipe while
        // efficiency ticks remain.
        if self.used_eu == 0 && self.energy >= FE_PER_EU {
            let locked = if self.efficiency > 0 {
                self.active.and_then(mixer_recipe)
            } else {
                None
            };
            let candidate = locked.or_else(|| {
                MIXER_RECIPES
                    .iter()
                    .find(|recipe| recipe.eu <= MAX_EU && mixer_can_start(recipe, slots, fluids))
            });
            if let Some(found) = candidate
                && mixer_can_start(found, slots, fluids)
            {
                if self.active != Some(found.id) || self.efficiency == 0 {
                    self.max_efficiency = {
                        // The LV overclock formula over this recipe's
                        // own numbers (`max_efficiency_ticks` takes a
                        // macerator row; the arithmetic is the same).
                        let probe = MachineRecipe {
                            id: found.id,
                            eu: found.eu,
                            duration: found.duration,
                            inputs: found.inputs,
                            outputs: found.outputs,
                        };
                        max_efficiency_ticks(&probe)
                    };
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                for input in found.inputs {
                    slots.take(input.item, input.amount);
                }
                if let Some(fluid) = &found.fluid_input {
                    fluids.take(fluid.fluid, fluid.amount);
                }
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
        if let Some(found) = self.active.and_then(mixer_recipe) {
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
                    apply_mixer_outputs(found, slots, roll);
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

/// The mixer dye recipes this slice carries.
///
/// Generated from the pack jar by `tools/carry_recipes.py --mixer`
/// (every `eu`, `duration`, amount and probability is the jar's;
/// each row's comment names its file): the 13 mixer-type files
/// under `vanilla_recipes/mixer/dye/`, each eu 2 x 100t with one
/// certain output entry. Twelve mix two or three vanilla dyes;
/// `black_dye.json` adds one coal dust and a 50 mB water fluid
/// input. The mixer's other 394 jar recipes (materials, petrochem
/// and the rest) stay out until a later slice registers what they
/// read; the bronze and steel steam mixers run this same table
/// (slice 28).
pub const MIXER_RECIPES: &[MixerRecipe] = &[
    MixerRecipe {
        // vanilla_recipes/mixer/dye/black_dye.json
        id: "modern_industrialization:coal_dust_and_water_to_black_dye",
        inputs: &[Input {
            item: "modern_industrialization:coal_dust",
            amount: 1,
        }],
        fluid_input: Some(FluidInput {
            fluid: "minecraft:water",
            amount: 50,
        }),
        outputs: &[Output {
            item: "minecraft:black_dye",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/cyan_dye.json
        id: "modern_industrialization:green_and_blue_dye_to_cyan_dye",
        inputs: &[
            Input {
                item: "minecraft:green_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:blue_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:cyan_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/gray_dye.json
        id: "modern_industrialization:black_and_white_dye_to_gray_dye",
        inputs: &[
            Input {
                item: "minecraft:black_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:white_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:gray_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/light_blue_dye2.json
        id: "modern_industrialization:blue_and_white_dye_to_light_blue_dye",
        inputs: &[
            Input {
                item: "minecraft:blue_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:white_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:light_blue_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/light_gray_dye4.json
        id: "modern_industrialization:gray_and_white_dye_to_light_gray_dye",
        inputs: &[
            Input {
                item: "minecraft:gray_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:white_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:light_gray_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/light_gray_dye5.json
        id: "modern_industrialization:black_and_two_white_dye_to_light_gray_dye",
        inputs: &[
            Input {
                item: "minecraft:black_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:white_dye",
                amount: 2,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:light_gray_dye",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/lime_dye.json
        id: "modern_industrialization:green_and_white_dye_to_lime_dye",
        inputs: &[
            Input {
                item: "minecraft:green_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:white_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:lime_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/magenta_dye3.json
        id: "modern_industrialization:purple_and_pink_dye_to_magenta_dye",
        inputs: &[
            Input {
                item: "minecraft:purple_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:pink_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:magenta_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/magenta_dye4.json
        id: "modern_industrialization:blue_two_red_and_white_dye_to_magenta_dye",
        inputs: &[
            Input {
                item: "minecraft:blue_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:red_dye",
                amount: 2,
            },
            Input {
                item: "minecraft:white_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:magenta_dye",
            amount: 4,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/magenta_dye5.json
        id: "modern_industrialization:blue_red_and_pink_dye_to_magenta_dye",
        inputs: &[
            Input {
                item: "minecraft:blue_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:red_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:pink_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:magenta_dye",
            amount: 3,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/orange_dye2.json
        id: "modern_industrialization:yellow_and_red_dye_to_orange_dye",
        inputs: &[
            Input {
                item: "minecraft:yellow_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:red_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:orange_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/pink_dye3.json
        id: "modern_industrialization:red_and_white_dye_to_pink_dye",
        inputs: &[
            Input {
                item: "minecraft:red_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:white_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:pink_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MixerRecipe {
        // vanilla_recipes/mixer/dye/purple_dye.json
        id: "modern_industrialization:red_and_blue_dye_to_purple_dye",
        inputs: &[
            Input {
                item: "minecraft:red_dye",
                amount: 1,
            },
            Input {
                item: "minecraft:blue_dye",
                amount: 1,
            },
        ],
        fluid_input: None,
        outputs: &[Output {
            item: "minecraft:purple_dye",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
];

// Slice 28: the steam mixers. The same registration row as slice 27's
// electric mixer (`"Mixer", "mixer", MIXER, 4, 2, 2, 2, ..,
// TIER_BRONZE | TIER_STEEL | TIER_ELECTRIC, 16` in
// `SingleBlockCraftingMachines`, tag 2.5.12), built at the two steam
// tiers: `registerMachineTiers` builds them as
// `SteamCraftingMachineBlockEntity`s with a locked steam slot ahead of
// the same 2 fluid inputs / 2 fluid outputs (`steamBuckets` 2 for
// bronze, 4 for steel; `1000L * steamBuckets` mB of steam), and
// `MachineTier.BRONZE` / `STEEL` set both `maxEu` and `baseEu` (2 and
// 4), so a steam run takes exactly the tier's EU a tick and a recipe
// above it never starts. The steam slot itself is modelled as slice 5
// modelled the steam pair's: the same energy held as FE at the mod's
// own 1 EU = 10 FE (1 mB of steam is 1 EU), insert-only, because the
// pin keeps no mod fluid in a block-entity tank. The recipe fluid
// input (`black_dye`'s 50 mB of water) stays slice 27's saved `fluids`
// tank store. The same 13 dye rows run, at the tiers' fixed rates.

/// The bronze steam mixer's block id (the mixer row's bronze tier).
pub const BRONZE_MIXER_ID: &str = "modern_industrialization:bronze_mixer";

/// The steel steam mixer's block id (the mixer row's steel tier).
pub const STEEL_MIXER_ID: &str = "modern_industrialization:steel_mixer";

/// Whether a block entity is the bronze steam mixer.
#[must_use]
pub fn is_bronze_mixer(entity_id: &str) -> bool {
    entity_id == BRONZE_MIXER_ID
}

/// Whether a block entity is the steel steam mixer.
#[must_use]
pub fn is_steel_mixer(entity_id: &str) -> bool {
    entity_id == STEEL_MIXER_ID
}

/// Whether a block entity is one of the steam mixers.
#[must_use]
pub fn is_steam_mixer(entity_id: &str) -> bool {
    is_bronze_mixer(entity_id) || is_steel_mixer(entity_id)
}

/// The steel tier's rate, EU a tick: `MachineTier.STEEL("steel", true, 4,
/// 4)` sets both `maxEu` and `baseEu` to 4, as bronze's 2 above.
pub const STEEL_EU: i32 = 4;

/// Buckets in the steel tier's steam slot (`steamBuckets = 4` for steel).
pub const STEEL_STEAM_BUCKETS: i32 = 4;

/// The steel steam slot's capacity in millibuckets: four buckets, 4,000 mB.
pub const STEEL_STEAM_CAPACITY_MB: i32 = STEEL_STEAM_BUCKETS * 1_000;

/// The steel steam slot's capacity as this port stores it, in FE:
/// 4,000 mB is 4,000 EU, stored at the mod's own 1 EU = 10 FE, like
/// the bronze slot's [`STEAM_CAPACITY_FE`].
pub const STEEL_STEAM_CAPACITY_FE: i32 = STEEL_STEAM_CAPACITY_MB * FE_PER_EU;

/// A steam mixer's tier: its fixed EU a tick and its steam slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamMixerTier {
    /// Bronze: 2 EU/t on a two-bucket (2,000 mB) steam slot.
    Bronze,
    /// Steel: 4 EU/t on a four-bucket (4,000 mB) steam slot.
    Steel,
}

impl SteamMixerTier {
    /// The tier's fixed rate, EU a tick (`MachineTier`'s base and max).
    #[must_use]
    pub fn eu(self) -> i32 {
        match self {
            Self::Bronze => STEAM_EU,
            Self::Steel => STEEL_EU,
        }
    }

    /// The steam slot's capacity as this port stores it, in FE
    /// (1 mB of steam is 1 EU, held at the mod's own 10 FE/EU).
    #[must_use]
    pub fn capacity_fe(self) -> i32 {
        match self {
            Self::Bronze => STEAM_CAPACITY_FE,
            Self::Steel => STEEL_STEAM_CAPACITY_FE,
        }
    }
}

/// The steam mixer tier a block entity belongs to, if it is one.
#[must_use]
pub fn steam_mixer_tier(entity_id: &str) -> Option<SteamMixerTier> {
    if is_bronze_mixer(entity_id) {
        Some(SteamMixerTier::Bronze)
    } else if is_steel_mixer(entity_id) {
        Some(SteamMixerTier::Steel)
    } else {
        None
    }
}

/// One steam mixer's state: its steam store (held as FE, slice 5's
/// modelling), its run, and its tier. The saved shape is
/// [`SteamSaved`]'s, without the electric machine's efficiency ticks:
/// a steam tier has no overclock headroom, so a finished run clears
/// its recipe at once, as the bronze steam pair's does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteamMixer {
    /// The mixer's tier, fixed at registration.
    pub tier: SteamMixerTier,
    /// Stored FE (the saved `energy` key).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now (the tier's fixed rate).
    pub recipe_max_eu: i64,
    /// The active recipe's id.
    pub active: Option<&'static str>,
}

impl SteamMixer {
    /// A fresh steam mixer at `tier`, empty, as upstream's component is.
    #[must_use]
    pub fn new(tier: SteamMixerTier) -> Self {
        Self {
            tier,
            energy: 0,
            used_eu: 0,
            recipe_energy: 0,
            recipe_max_eu: 0,
            active: None,
        }
    }

    /// The machine a saved compound describes; a recipe the table no
    /// longer holds resets the run.
    #[must_use]
    pub fn from_saved(saved: &SteamSaved, tier: SteamMixerTier) -> Self {
        let active = saved.active.filter(|id| mixer_recipe(id).is_some());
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
            active,
        }
    }

    /// What to save.
    #[must_use]
    pub fn saved(&self) -> SteamSaved {
        SteamSaved {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            active: self.active,
        }
    }

    /// Takes up to `amount` FE of steam into the slot, answering how many.
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, self.tier.capacity_fe() - self.energy);
        self.energy += taken;
        taken
    }

    /// Steam held, in millibuckets: 1 mB is 1 EU, and the store is FE.
    #[must_use]
    pub fn steam_mb(&self) -> i32 {
        self.energy / FE_PER_EU
    }

    /// What the info command prints (the steam pair's readout shape).
    #[must_use]
    pub fn status(&self) -> SteamStatus {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        SteamStatus {
            energy: self.energy,
            steam_mb: self.steam_mb(),
            recipe_max_eu: self.recipe_max_eu,
            active: self.active,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick of `CrafterComponent` over the mixer table at
    /// the tier's fixed rate, drawing steam at 1 mB per EU and taking
    /// the item and fluid inputs at the start. A recipe above the
    /// tier's ceiling never starts.
    pub fn tick(
        &mut self,
        slots: &mut dyn Slots,
        fluids: &mut dyn Fluids,
        roll: &mut dyn FnMut() -> u32,
    ) -> Tick {
        let rate = i64::from(self.tier.eu());
        let mut started = false;

        // START, or resume the paused run as upstream's TRYING_TO_RESUME does.
        if self.used_eu == 0 && self.energy >= FE_PER_EU {
            let resumable = self.active.and_then(mixer_recipe).filter(|found| {
                found.eu <= self.tier.eu() && mixer_can_start(found, slots, fluids)
            });
            let found = resumable.or_else(|| {
                MIXER_RECIPES.iter().find(|found| {
                    found.eu <= self.tier.eu() && mixer_can_start(found, slots, fluids)
                })
            });
            if let Some(found) = found {
                for input in found.inputs {
                    slots.take(input.item, input.amount);
                }
                if let Some(fluid) = &found.fluid_input {
                    fluids.take(fluid.fluid, fluid.amount);
                }
                self.active = Some(found.id);
                self.used_eu = 0;
                self.recipe_energy = found.total_eu();
                self.recipe_max_eu = rate;
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(mixer_recipe) {
            self.recipe_max_eu = rate;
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
                    apply_mixer_outputs(found, slots, roll);
                    self.used_eu = 0;
                    crafted = Some(found.id);
                }
            }
        }
        // No efficiency ticks at a steam tier, so a finished run clears
        // its recipe at once.
        if self.used_eu == 0 && crafted.is_some() {
            self.active = None;
        }

        Tick {
            energy_used_eu,
            crafted,
            active: energy_used_eu > 0,
        }
    }
}

// ---------------------------------------------------------------------------
// Slice 29: the compressor family (bronze / steel / electric)
// ---------------------------------------------------------------------------

/// The electric compressor's block id (`SingleBlockCraftingMachines`, the
/// compressor row's electric tier: one item input, one item output, no
/// fluid slots, built with `MachineTier.LV, 3200`).
pub const ELECTRIC_COMPRESSOR_ID: &str = "modern_industrialization:electric_compressor";

/// The bronze compressor's block id (the compressor row's bronze tier).
pub const BRONZE_COMPRESSOR_ID: &str = "modern_industrialization:bronze_compressor";

/// The steel compressor's block id (the compressor row's steel tier).
pub const STEEL_COMPRESSOR_ID: &str = "modern_industrialization:steel_compressor";

/// Whether a block entity is the electric compressor.
#[must_use]
pub fn is_electric_compressor(entity_id: &str) -> bool {
    entity_id == ELECTRIC_COMPRESSOR_ID
}

/// Whether a block entity is the bronze compressor.
#[must_use]
pub fn is_bronze_compressor(entity_id: &str) -> bool {
    entity_id == BRONZE_COMPRESSOR_ID
}

/// Whether a block entity is the steel compressor.
#[must_use]
pub fn is_steel_compressor(entity_id: &str) -> bool {
    entity_id == STEEL_COMPRESSOR_ID
}

/// Whether a block entity is one of the steam compressors.
#[must_use]
pub fn is_steam_compressor(entity_id: &str) -> bool {
    is_bronze_compressor(entity_id) || is_steel_compressor(entity_id)
}

/// A steam compressor's tier: its fixed EU a tick and its steam slot
/// (the compressor row's `steamBuckets` 2 / 4, as the steam mixers').
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamCompressorTier {
    /// Bronze: 2 EU/t on a two-bucket (2,000 mB) steam slot.
    Bronze,
    /// Steel: 4 EU/t on a four-bucket (4,000 mB) steam slot.
    Steel,
}

impl SteamCompressorTier {
    /// The tier's fixed rate, EU a tick (`MachineTier`'s base and max).
    #[must_use]
    pub fn eu(self) -> i32 {
        match self {
            Self::Bronze => STEAM_EU,
            Self::Steel => STEEL_EU,
        }
    }

    /// The steam slot's capacity as this port stores it, in FE
    /// (1 mB of steam is 1 EU, held at the mod's own 10 FE/EU).
    #[must_use]
    pub fn capacity_fe(self) -> i32 {
        match self {
            Self::Bronze => STEAM_CAPACITY_FE,
            Self::Steel => STEEL_STEAM_CAPACITY_FE,
        }
    }
}

/// The steam compressor tier a block entity belongs to, if it is one.
#[must_use]
pub fn steam_compressor_tier(entity_id: &str) -> Option<SteamCompressorTier> {
    if is_bronze_compressor(entity_id) {
        Some(SteamCompressorTier::Bronze)
    } else if is_steel_compressor(entity_id) {
        Some(SteamCompressorTier::Steel)
    } else {
        None
    }
}

/// The compressor recipe with this id, if the table holds it.
pub fn compressor_recipe(id: &str) -> Option<&'static MachineRecipe> {
    COMPRESSOR_RECIPES.iter().find(|recipe| recipe.id == id)
}

/// The electric compressor's state: the LV buffer, the run in progress
/// and the overclock ticks -- upstream's `CrafterComponent` tick over
/// the compressor table, as the macerator's is over its own. The saved
/// shape is [`Saved`]'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Compressor {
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

impl Compressor {
    /// A fresh compressor, empty, as upstream's component is.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The machine a saved compound describes; a recipe the table no
    /// longer holds resets the run.
    #[must_use]
    pub fn from_saved(saved: &Saved) -> Self {
        let active = saved.active.filter(|id| compressor_recipe(id).is_some());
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
    #[must_use]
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
    #[must_use]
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

    /// One server tick (`CrafterComponent.tickRecipe`) over the
    /// compressor table at the LV tier: start a run if the buffer
    /// holds at least 1 EU, feed it `recipe_max_eu` EU, finish it,
    /// and move the overclock ticks.
    pub fn tick(&mut self, slots: &mut dyn Slots, roll: &mut dyn FnMut() -> u32) -> Tick {
        let mut started = false;

        // START. A warm machine only restarts its own recipe, as
        // upstream's `getRecipes` answers the active recipe while
        // efficiency ticks remain.
        if self.used_eu == 0 && self.energy >= FE_PER_EU {
            let locked = if self.efficiency > 0 {
                self.active.and_then(compressor_recipe)
            } else {
                None
            };
            let candidate = locked.or_else(|| {
                COMPRESSOR_RECIPES
                    .iter()
                    .find(|recipe| recipe.eu <= MAX_EU && can_start(recipe, slots))
            });
            if let Some(found) = candidate
                && can_start(found, slots)
            {
                if self.active != Some(found.id) || self.efficiency == 0 {
                    self.max_efficiency = max_efficiency_ticks(found);
                    self.efficiency = self.efficiency.min(self.max_efficiency);
                }
                take_inputs(found, slots);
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
        if let Some(found) = self.active.and_then(compressor_recipe) {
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
                    apply_outputs(found, slots, roll);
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

/// One steam compressor's state: its steam store (held as FE, slice 5's
/// modelling), its run, and its tier. The saved shape is
/// [`SteamSaved`]'s, without the electric machine's efficiency ticks:
/// a steam tier has no overclock headroom, so a finished run clears
/// its recipe at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteamCompressor {
    /// The compressor's tier, fixed at registration.
    pub tier: SteamCompressorTier,
    /// Stored FE (the saved `energy` key).
    pub energy: i32,
    /// EU the active run has used.
    pub used_eu: i64,
    /// EU the active run costs in all.
    pub recipe_energy: i64,
    /// EU a tick the active run takes now (the tier's fixed rate).
    pub recipe_max_eu: i64,
    /// The active recipe's id.
    pub active: Option<&'static str>,
}

impl SteamCompressor {
    /// A fresh steam compressor at `tier`, empty, as upstream's
    /// component is.
    #[must_use]
    pub fn new(tier: SteamCompressorTier) -> Self {
        Self {
            tier,
            energy: 0,
            used_eu: 0,
            recipe_energy: 0,
            recipe_max_eu: 0,
            active: None,
        }
    }

    /// The machine a saved compound describes; a recipe the table no
    /// longer holds resets the run.
    #[must_use]
    pub fn from_saved(saved: &SteamSaved, tier: SteamCompressorTier) -> Self {
        let active = saved.active.filter(|id| compressor_recipe(id).is_some());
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
            active,
        }
    }

    /// What to save.
    #[must_use]
    pub fn saved(&self) -> SteamSaved {
        SteamSaved {
            energy: self.energy,
            used_eu: self.used_eu,
            recipe_energy: self.recipe_energy,
            recipe_max_eu: self.recipe_max_eu,
            active: self.active,
        }
    }

    /// Takes up to `amount` FE of steam into the slot, answering how many.
    pub fn insert_fe(&mut self, amount: i32) -> i32 {
        let taken = amount.clamp(0, self.tier.capacity_fe() - self.energy);
        self.energy += taken;
        taken
    }

    /// Steam held, in millibuckets: 1 mB is 1 EU, and the store is FE.
    #[must_use]
    pub fn steam_mb(&self) -> i32 {
        self.energy / FE_PER_EU
    }

    /// What the info command prints (the steam pair's readout shape).
    #[must_use]
    pub fn status(&self) -> SteamStatus {
        let progress = if self.recipe_energy > 0 {
            (self.used_eu * 1_000 / self.recipe_energy).clamp(0, 1_000)
        } else {
            0
        };
        SteamStatus {
            energy: self.energy,
            steam_mb: self.steam_mb(),
            recipe_max_eu: self.recipe_max_eu,
            active: self.active,
            progress_permille: u16::try_from(progress).unwrap_or(0),
        }
    }

    /// One server tick of `CrafterComponent` over the compressor
    /// table at the tier's fixed rate, drawing steam at 1 mB per EU
    /// and taking the item input at the start. A recipe above the
    /// tier's ceiling never starts.
    pub fn tick(&mut self, slots: &mut dyn Slots, roll: &mut dyn FnMut() -> u32) -> Tick {
        let rate = i64::from(self.tier.eu());
        let mut started = false;

        // START, or resume the paused run as upstream's TRYING_TO_RESUME does.
        if self.used_eu == 0 && self.energy >= FE_PER_EU {
            let resumable = self
                .active
                .and_then(compressor_recipe)
                .filter(|found| found.eu <= self.tier.eu() && can_start(found, slots));
            let found = resumable.or_else(|| {
                COMPRESSOR_RECIPES
                    .iter()
                    .find(|found| found.eu <= self.tier.eu() && can_start(found, slots))
            });
            if let Some(found) = found {
                take_inputs(found, slots);
                self.active = Some(found.id);
                self.used_eu = 0;
                self.recipe_energy = found.total_eu();
                self.recipe_max_eu = rate;
                started = true;
            }
        }

        // PROCESS.
        let mut energy_used_eu = 0;
        let mut crafted = None;
        if let Some(found) = self.active.and_then(compressor_recipe) {
            self.recipe_max_eu = rate;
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
                    apply_outputs(found, slots, roll);
                    self.used_eu = 0;
                    crafted = Some(found.id);
                }
            }
        }
        // No efficiency ticks at a steam tier, so a finished run clears
        // its recipe at once.
        if self.used_eu == 0 && crafted.is_some() {
            self.active = None;
        }

        Tick {
            energy_used_eu,
            crafted,
            active: energy_used_eu > 0,
        }
    }
}

/// The compressor recipes this port carries: 83 of the jar's 92
/// compressor-type files (slice 29's gate, in
/// `tools/carry_recipes.py`'s `COMPRESSOR_SELECTED`; every eu, duration,
/// amount is the jar file's, named in each row's comment). The 9 blocked
/// files are the 5 compat/create rows, the 3 blastproof_alloy rows and
/// `vanilla_recipes/compressor/glass_bottle.json` (`c:glass_blocks`
/// unresolved); see `notes.md` slice 29.
pub const COMPRESSOR_RECIPES: &[MachineRecipe] = &[
    MachineRecipe {
        // materials/aluminum/compressor/double_ingot.json
        id: "modern_industrialization:aluminum_double_ingot_to_aluminum_plate",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/aluminum/compressor/main.json
        id: "modern_industrialization:aluminum_ingot_to_aluminum_plate",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/aluminum/compressor/plate.json
        id: "modern_industrialization:aluminum_plate_to_aluminum_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/aluminum/compressor/ring.json
        id: "modern_industrialization:aluminum_rod_to_aluminum_ring",
        inputs: &[Input {
            item: "modern_industrialization:aluminum_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:aluminum_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/annealed_copper/compressor/double_ingot.json
        id: "modern_industrialization:annealed_copper_double_ingot_to_annealed_copper_plate",
        inputs: &[Input {
            item: "modern_industrialization:annealed_copper_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:annealed_copper_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/annealed_copper/compressor/main.json
        id: "modern_industrialization:annealed_copper_ingot_to_annealed_copper_plate",
        inputs: &[Input {
            item: "modern_industrialization:annealed_copper_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:annealed_copper_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/battery_alloy/compressor/double_ingot.json
        id: "modern_industrialization:battery_alloy_double_ingot_to_battery_alloy_plate",
        inputs: &[Input {
            item: "modern_industrialization:battery_alloy_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:battery_alloy_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/battery_alloy/compressor/main.json
        id: "modern_industrialization:battery_alloy_ingot_to_battery_alloy_plate",
        inputs: &[Input {
            item: "modern_industrialization:battery_alloy_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:battery_alloy_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/battery_alloy/compressor/plate.json
        id: "modern_industrialization:battery_alloy_plate_to_battery_alloy_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:battery_alloy_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:battery_alloy_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/beryllium/compressor/double_ingot.json
        id: "modern_industrialization:beryllium_double_ingot_to_beryllium_plate",
        inputs: &[Input {
            item: "modern_industrialization:beryllium_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:beryllium_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/beryllium/compressor/main.json
        id: "modern_industrialization:beryllium_ingot_to_beryllium_plate",
        inputs: &[Input {
            item: "modern_industrialization:beryllium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:beryllium_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/bronze/compressor/double_ingot.json
        id: "modern_industrialization:bronze_double_ingot_to_bronze_plate",
        inputs: &[Input {
            item: "modern_industrialization:bronze_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/bronze/compressor/main.json
        id: "modern_industrialization:bronze_ingot_to_bronze_plate",
        inputs: &[Input {
            item: "modern_industrialization:bronze_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/bronze/compressor/plate.json
        id: "modern_industrialization:bronze_plate_to_bronze_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:bronze_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/bronze/compressor/ring.json
        id: "modern_industrialization:bronze_rod_to_bronze_ring",
        inputs: &[Input {
            item: "modern_industrialization:bronze_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:bronze_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cadmium/compressor/double_ingot.json
        id: "modern_industrialization:cadmium_double_ingot_to_cadmium_plate",
        inputs: &[Input {
            item: "modern_industrialization:cadmium_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cadmium_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cadmium/compressor/main.json
        id: "modern_industrialization:cadmium_ingot_to_cadmium_plate",
        inputs: &[Input {
            item: "modern_industrialization:cadmium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cadmium_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/carbon/compressor/dust.json
        id: "modern_industrialization:carbon_dust_to_carbon_plate",
        inputs: &[Input {
            item: "modern_industrialization:carbon_dust",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:carbon_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/chromium/compressor/double_ingot.json
        id: "modern_industrialization:chromium_double_ingot_to_chromium_plate",
        inputs: &[Input {
            item: "modern_industrialization:chromium_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:chromium_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/chromium/compressor/main.json
        id: "modern_industrialization:chromium_ingot_to_chromium_plate",
        inputs: &[Input {
            item: "modern_industrialization:chromium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:chromium_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/coal/compressor/coal.json
        id: "modern_industrialization:coal_dust_to_coal",
        inputs: &[Input {
            item: "modern_industrialization:coal_dust",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:coal",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/coke/compressor/dust.json
        id: "modern_industrialization:coke_dust_to_coke",
        inputs: &[Input {
            item: "modern_industrialization:coke_dust",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:coke",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/compressor/tungsten_tiny_dust_to_ingot.json
        id: "modern_industrialization:tungsten_tiny_dust_to_tungsten_nugget",
        inputs: &[Input {
            item: "modern_industrialization:tungsten_tiny_dust",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tungsten_nugget",
            amount: 1,
            permille: 10000,
        }],
        eu: 32,
        duration: 2400,
    },
    MachineRecipe {
        // materials/copper/compressor/double_ingot.json
        id: "modern_industrialization:copper_double_ingot_to_copper_plate",
        inputs: &[Input {
            item: "modern_industrialization:copper_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/compressor/main.json
        id: "modern_industrialization:copper_ingot_to_copper_plate",
        inputs: &[Input {
            item: "minecraft:copper_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/compressor/plate.json
        id: "modern_industrialization:copper_plate_to_copper_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:copper_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/copper/compressor/ring.json
        id: "modern_industrialization:copper_rod_to_copper_ring",
        inputs: &[Input {
            item: "modern_industrialization:copper_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:copper_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cupronickel/compressor/double_ingot.json
        id: "modern_industrialization:cupronickel_double_ingot_to_cupronickel_plate",
        inputs: &[Input {
            item: "modern_industrialization:cupronickel_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cupronickel_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/cupronickel/compressor/main.json
        id: "modern_industrialization:cupronickel_ingot_to_cupronickel_plate",
        inputs: &[Input {
            item: "modern_industrialization:cupronickel_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:cupronickel_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/diamond/compressor/main.json
        id: "modern_industrialization:diamond_to_diamond_plate",
        inputs: &[Input {
            item: "minecraft:diamond",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:diamond_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/electrum/compressor/double_ingot.json
        id: "modern_industrialization:electrum_double_ingot_to_electrum_plate",
        inputs: &[Input {
            item: "modern_industrialization:electrum_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:electrum_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/electrum/compressor/main.json
        id: "modern_industrialization:electrum_ingot_to_electrum_plate",
        inputs: &[Input {
            item: "modern_industrialization:electrum_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:electrum_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/emerald/compressor/main.json
        id: "modern_industrialization:emerald_to_emerald_plate",
        inputs: &[Input {
            item: "minecraft:emerald",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:emerald_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/gold/compressor/double_ingot.json
        id: "modern_industrialization:gold_double_ingot_to_gold_plate",
        inputs: &[Input {
            item: "modern_industrialization:gold_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/compressor/main.json
        id: "modern_industrialization:gold_ingot_to_gold_plate",
        inputs: &[Input {
            item: "minecraft:gold_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/compressor/plate.json
        id: "modern_industrialization:gold_plate_to_gold_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:gold_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/gold/compressor/ring.json
        id: "modern_industrialization:gold_rod_to_gold_ring",
        inputs: &[Input {
            item: "modern_industrialization:gold_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:gold_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/invar/compressor/double_ingot.json
        id: "modern_industrialization:invar_double_ingot_to_invar_plate",
        inputs: &[Input {
            item: "modern_industrialization:invar_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/invar/compressor/main.json
        id: "modern_industrialization:invar_ingot_to_invar_plate",
        inputs: &[Input {
            item: "modern_industrialization:invar_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/invar/compressor/ring.json
        id: "modern_industrialization:invar_rod_to_invar_ring",
        inputs: &[Input {
            item: "modern_industrialization:invar_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:invar_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iridium/compressor/plate.json
        id: "modern_industrialization:iridium_plate_to_iridium_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:iridium_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iridium_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/iron/compressor/double_ingot.json
        id: "modern_industrialization:iron_double_ingot_to_iron_plate",
        inputs: &[Input {
            item: "modern_industrialization:iron_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iron/compressor/main.json
        id: "modern_industrialization:iron_ingot_to_iron_plate",
        inputs: &[Input {
            item: "minecraft:iron_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/iron/compressor/ring.json
        id: "modern_industrialization:iron_rod_to_iron_ring",
        inputs: &[Input {
            item: "modern_industrialization:iron_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:iron_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/kanthal/compressor/double_ingot.json
        id: "modern_industrialization:kanthal_double_ingot_to_kanthal_plate",
        inputs: &[Input {
            item: "modern_industrialization:kanthal_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:kanthal_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/kanthal/compressor/main.json
        id: "modern_industrialization:kanthal_ingot_to_kanthal_plate",
        inputs: &[Input {
            item: "modern_industrialization:kanthal_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:kanthal_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/lapis/compressor/lapis.json
        id: "modern_industrialization:lapis_dust_to_lapis_lazuli",
        inputs: &[Input {
            item: "modern_industrialization:lapis_dust",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:lapis_lazuli",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/lead/compressor/double_ingot.json
        id: "modern_industrialization:lead_double_ingot_to_lead_plate",
        inputs: &[Input {
            item: "modern_industrialization:lead_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lead_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/lead/compressor/main.json
        id: "modern_industrialization:lead_ingot_to_lead_plate",
        inputs: &[Input {
            item: "modern_industrialization:lead_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lead_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/lignite_coal/compressor/lignite_coal.json
        id: "modern_industrialization:lignite_coal_dust_to_lignite_coal",
        inputs: &[Input {
            item: "modern_industrialization:lignite_coal_dust",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:lignite_coal",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/nickel/compressor/double_ingot.json
        id: "modern_industrialization:nickel_double_ingot_to_nickel_plate",
        inputs: &[Input {
            item: "modern_industrialization:nickel_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:nickel_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/nickel/compressor/main.json
        id: "modern_industrialization:nickel_ingot_to_nickel_plate",
        inputs: &[Input {
            item: "modern_industrialization:nickel_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:nickel_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/platinum/compressor/double_ingot.json
        id: "modern_industrialization:platinum_double_ingot_to_platinum_plate",
        inputs: &[Input {
            item: "modern_industrialization:platinum_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:platinum_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/platinum/compressor/main.json
        id: "modern_industrialization:platinum_ingot_to_platinum_plate",
        inputs: &[Input {
            item: "modern_industrialization:platinum_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:platinum_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/quartz/compressor/quartz.json
        id: "modern_industrialization:quartz_dust_to_quartz",
        inputs: &[Input {
            item: "modern_industrialization:quartz_dust",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:quartz",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/silicon/compressor/double_ingot.json
        id: "modern_industrialization:silicon_double_ingot_to_silicon_plate",
        inputs: &[Input {
            item: "modern_industrialization:silicon_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silicon_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/silicon/compressor/main.json
        id: "modern_industrialization:silicon_ingot_to_silicon_plate",
        inputs: &[Input {
            item: "modern_industrialization:silicon_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silicon_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/silver/compressor/double_ingot.json
        id: "modern_industrialization:silver_double_ingot_to_silver_plate",
        inputs: &[Input {
            item: "modern_industrialization:silver_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silver_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/silver/compressor/main.json
        id: "modern_industrialization:silver_ingot_to_silver_plate",
        inputs: &[Input {
            item: "modern_industrialization:silver_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:silver_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/stainless_steel/compressor/double_ingot.json
        id: "modern_industrialization:stainless_steel_double_ingot_to_stainless_steel_plate",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/stainless_steel/compressor/main.json
        id: "modern_industrialization:stainless_steel_ingot_to_stainless_steel_plate",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/stainless_steel/compressor/plate.json
        id: "modern_industrialization:stainless_steel_plate_to_stainless_steel_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/stainless_steel/compressor/ring.json
        id: "modern_industrialization:stainless_steel_rod_to_stainless_steel_ring",
        inputs: &[Input {
            item: "modern_industrialization:stainless_steel_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:stainless_steel_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/steel/compressor/double_ingot.json
        id: "modern_industrialization:steel_double_ingot_to_steel_plate",
        inputs: &[Input {
            item: "modern_industrialization:steel_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/steel/compressor/main.json
        id: "modern_industrialization:steel_ingot_to_steel_plate",
        inputs: &[Input {
            item: "modern_industrialization:steel_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/steel/compressor/plate.json
        id: "modern_industrialization:steel_plate_to_steel_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:steel_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/steel/compressor/ring.json
        id: "modern_industrialization:steel_rod_to_steel_ring",
        inputs: &[Input {
            item: "modern_industrialization:steel_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:steel_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 200,
    },
    MachineRecipe {
        // materials/superconductor/compressor/double_ingot.json
        id: "modern_industrialization:superconductor_double_ingot_to_superconductor_plate",
        inputs: &[Input {
            item: "modern_industrialization:superconductor_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:superconductor_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/superconductor/compressor/main.json
        id: "modern_industrialization:superconductor_ingot_to_superconductor_plate",
        inputs: &[Input {
            item: "modern_industrialization:superconductor_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:superconductor_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tin/compressor/double_ingot.json
        id: "modern_industrialization:tin_double_ingot_to_tin_plate",
        inputs: &[Input {
            item: "modern_industrialization:tin_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/tin/compressor/main.json
        id: "modern_industrialization:tin_ingot_to_tin_plate",
        inputs: &[Input {
            item: "modern_industrialization:tin_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/tin/compressor/plate.json
        id: "modern_industrialization:tin_plate_to_tin_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:tin_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/tin/compressor/ring.json
        id: "modern_industrialization:tin_rod_to_tin_ring",
        inputs: &[Input {
            item: "modern_industrialization:tin_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tin_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // materials/titanium/compressor/double_ingot.json
        id: "modern_industrialization:titanium_double_ingot_to_titanium_plate",
        inputs: &[Input {
            item: "modern_industrialization:titanium_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/titanium/compressor/main.json
        id: "modern_industrialization:titanium_ingot_to_titanium_plate",
        inputs: &[Input {
            item: "modern_industrialization:titanium_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/titanium/compressor/plate.json
        id: "modern_industrialization:titanium_plate_to_titanium_curved_plate",
        inputs: &[Input {
            item: "modern_industrialization:titanium_plate",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_curved_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/titanium/compressor/ring.json
        id: "modern_industrialization:titanium_rod_to_titanium_ring",
        inputs: &[Input {
            item: "modern_industrialization:titanium_rod",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:titanium_ring",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 400,
    },
    MachineRecipe {
        // materials/tungsten/compressor/double_ingot.json
        id: "modern_industrialization:tungsten_double_ingot_to_tungsten_plate",
        inputs: &[Input {
            item: "modern_industrialization:tungsten_double_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tungsten_plate",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // materials/tungsten/compressor/main.json
        id: "modern_industrialization:tungsten_ingot_to_tungsten_plate",
        inputs: &[Input {
            item: "modern_industrialization:tungsten_ingot",
            amount: 1,
        }],
        outputs: &[Output {
            item: "modern_industrialization:tungsten_plate",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 800,
    },
    MachineRecipe {
        // vanilla_recipes/compressor/diamond_from_coal.json
        id: "modern_industrialization:coal_block_to_diamond",
        inputs: &[Input {
            item: "minecraft:coal_block",
            amount: 16,
        }],
        outputs: &[Output {
            item: "minecraft:diamond",
            amount: 1,
            permille: 10000,
        }],
        eu: 4,
        duration: 6000,
    },
    MachineRecipe {
        // vanilla_recipes/compressor/packed_mud.json
        id: "modern_industrialization:mud_to_packed_mud",
        inputs: &[Input {
            item: "minecraft:mud",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:packed_mud",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/compressor/paper_with_sugarcane.json
        id: "modern_industrialization:sugar_cane_to_paper",
        inputs: &[Input {
            item: "minecraft:sugar_cane",
            amount: 1,
        }],
        outputs: &[Output {
            item: "minecraft:paper",
            amount: 2,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
    MachineRecipe {
        // vanilla_recipes/compressor/string_to_wool.json
        id: "modern_industrialization:string_to_wool",
        inputs: &[Input {
            item: "minecraft:string",
            amount: 4,
        }],
        outputs: &[Output {
            item: "minecraft:white_wool",
            amount: 1,
            permille: 10000,
        }],
        eu: 2,
        duration: 100,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The container under test: one input slot holding stacks, four output
    /// slots of 64, as the block entity's `items` are laid out.
    struct Bench {
        input: Vec<(String, u32)>,
        outputs: [Option<(String, u32)>; OUTPUT_SLOTS],
    }

    impl Bench {
        fn new(input: &[(&'static str, u32)]) -> Self {
            Self {
                input: input
                    .iter()
                    .map(|(item, count)| ((*item).to_owned(), *count))
                    .collect(),
                outputs: std::array::from_fn(|_| None),
            }
        }

        fn held(&self, item: &str) -> u32 {
            self.input
                .iter()
                .filter(|(id, _)| id == item)
                .map(|(_, count)| *count)
                .sum()
        }

        fn out(&self, item: &str) -> u32 {
            self.outputs
                .iter()
                .flatten()
                .filter(|(id, _)| id == item)
                .map(|(_, count)| *count)
                .sum()
        }
    }

    impl Slots for Bench {
        fn count(&self, item: &str) -> u32 {
            self.held(item)
        }

        fn take(&mut self, item: &str, amount: u32) -> u32 {
            let mut left = amount;
            for (id, count) in &mut self.input {
                if id == item && *count > 0 {
                    let taken = (*count).min(left);
                    *count -= taken;
                    left -= taken;
                }
            }
            self.input.retain(|(_, count)| *count > 0);
            amount - left
        }

        fn room(&self, item: &str, amount: u32) -> u32 {
            let mut room = 0;
            for slot in &self.outputs {
                match slot {
                    Some((id, count)) if id == item => room += STACK_SIZE - count,
                    Some(_) => {}
                    None => room += STACK_SIZE,
                }
            }
            room.min(amount)
        }

        fn put(&mut self, item: &str, amount: u32) -> u32 {
            let mut left = amount;
            for slot in &mut self.outputs {
                match slot {
                    Some((id, count)) if id == item => {
                        let fits = (STACK_SIZE - *count).min(left);
                        *count += fits;
                        left -= fits;
                    }
                    Some(_) => {}
                    None => {
                        let fits = STACK_SIZE.min(left);
                        *slot = Some((item.to_owned(), fits));
                        left -= fits;
                    }
                }
                if left == 0 {
                    break;
                }
            }
            left
        }
    }

    /// A roll that always lands under any probability.
    fn always() -> u32 {
        0
    }

    /// A roll that never lands under a probability below certainty.
    fn never() -> u32 {
        PROBABILITY_SCALE - 1
    }

    #[test]
    fn a_fresh_macerator_is_empty_and_idle() {
        let machine = Macerator::default();
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.active, None);
        assert_eq!(machine.efficiency, 0);
        assert_eq!(machine.status().progress_permille, 0);
    }

    #[test]
    fn the_buffer_is_the_lv_tier_capacity() {
        assert_eq!(CAPACITY_FE, 32_000, "3200 EU x 10 FE");
        assert_eq!(CAPACITY_FE / FE_PER_EU, 3_200);
        assert_eq!(BASE_EU, 8);
        assert_eq!(MAX_EU, 32);
        assert_eq!(
            OUTPUT_SLOTS, 4,
            "the electric macerator has four output slots"
        );
    }

    #[test]
    fn a_machine_never_exceeds_its_buffer() {
        let mut machine = Macerator::default();
        assert_eq!(machine.insert_fe(100_000), CAPACITY_FE);
        assert_eq!(machine.energy, CAPACITY_FE);
        assert_eq!(machine.insert_fe(1), 0, "a full buffer takes nothing");
    }

    #[test]
    fn a_recipe_needs_energy_before_it_starts() {
        let mut machine = Macerator::default();
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for _ in 0..40 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(machine.active, None, "no energy means no recipe");
        assert_eq!(bench.held("minecraft:stone"), 1, "the input is kept");
        assert_eq!(bench.out("minecraft:cobblestone"), 0);
        assert_eq!(machine.energy, 0);
    }

    #[test]
    fn the_first_tick_burns_the_tier_base_rate() {
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        let tick = machine.tick(&mut bench, &mut always);
        assert_eq!(tick.energy_used_eu, i64::from(BASE_EU), "8 EU = 80 FE");
        assert_eq!(machine.energy, 10_000 - BASE_EU * FE_PER_EU);
        assert!(tick.active);
        assert_eq!(
            machine.active,
            Some("modern_industrialization:stone_to_cobblestone")
        );
    }

    #[test]
    fn the_recipe_takes_its_inputs_at_the_start() {
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:stone", 2)]);
        machine.tick(&mut bench, &mut always);
        assert_eq!(bench.held("minecraft:stone"), 1, "one stone was taken");
    }

    #[test]
    fn one_stone_becomes_one_cobblestone_in_twenty_five_ticks() {
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        let mut crafted = None;
        for tick in 1..=25 {
            let step = machine.tick(&mut bench, &mut always);
            if step.crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at 8 EU/t");
        assert_eq!(bench.out("minecraft:cobblestone"), 1);
        assert_eq!(bench.held("minecraft:stone"), 0);
        assert_eq!(
            machine.energy,
            10_000 - 200 * FE_PER_EU,
            "the recipe cost 200 EU = 2000 FE"
        );
    }

    #[test]
    fn a_recipe_stops_when_the_energy_runs_out() {
        let mut machine = Macerator::default();
        machine.insert_fe(1_000); // 100 EU: half of the recipe
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for _ in 0..60 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(machine.energy, 0);
        assert_eq!(machine.used_eu, 100);
        assert_eq!(bench.out("minecraft:cobblestone"), 0);
        assert_eq!(
            machine.active,
            Some("modern_industrialization:stone_to_cobblestone")
        );
        assert_eq!(machine.status().progress_permille, 500);
    }

    #[test]
    fn a_stalled_recipe_resumes_when_energy_returns() {
        let mut machine = Macerator::default();
        machine.insert_fe(1_000);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for _ in 0..60 {
            machine.tick(&mut bench, &mut always);
        }
        machine.insert_fe(1_000);
        for _ in 0..60 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(bench.out("minecraft:cobblestone"), 1);
        assert_eq!(
            machine.energy, 0,
            "1000 + 1000 FE is exactly the 2000 FE cost"
        );
        assert_eq!(machine.used_eu, 0, "a finished recipe resets its counter");
    }

    #[test]
    fn a_longer_recipe_costs_more_energy() {
        let mut machine = Macerator::default();
        machine.insert_fe(20_000);
        let mut bench = Bench::new(&[("minecraft:iron_ore", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at 8 EU/t");
        assert_eq!(
            bench.out("minecraft:raw_iron"),
            3,
            "the jar gives three raw iron"
        );
        assert_eq!(machine.energy, 20_000 - 400 * FE_PER_EU);
    }

    #[test]
    fn a_recipe_keeps_its_output_count() {
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:bricks", 1)]);
        for _ in 0..60 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(bench.out("modern_industrialization:brick_dust"), 4);
    }

    #[test]
    fn a_full_output_keeps_the_recipe_from_starting() {
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for slot in &mut bench.outputs {
            *slot = Some(("minecraft:basalt".to_owned(), STACK_SIZE));
        }
        for _ in 0..40 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(machine.active, None, "no room for the output");
        assert_eq!(bench.held("minecraft:stone"), 1, "the input is kept");
        assert_eq!(
            machine.energy, 10_000,
            "an unstartable recipe burns nothing"
        );
    }

    #[test]
    fn a_different_input_is_taken_once_the_machine_cools() {
        let mut machine = Macerator::default();
        machine.insert_fe(20_000);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for _ in 0..25 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(
            machine.efficiency, 1,
            "one finished recipe warmed the machine"
        );
        bench.input.push(("minecraft:gravel".to_owned(), 1));
        // The warm machine is locked to stone until its efficiency reaches zero.
        let step = machine.tick(&mut bench, &mut always);
        assert_eq!(step.crafted, None);
        assert_eq!(machine.efficiency, 0, "a starved tick cools it");
        for _ in 0..30 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(bench.out("minecraft:sand"), 1);
    }

    #[test]
    fn completing_a_recipe_adds_an_efficiency_tick() {
        let mut machine = Macerator::default();
        machine.insert_fe(100_000);
        let mut bench = Bench::new(&[("minecraft:stone", 8)]);
        for _ in 0..25 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(machine.efficiency, 1);
        for _ in 0..25 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(machine.efficiency, 2, "the second recipe warmed it again");
    }

    #[test]
    fn a_starved_tick_cools_the_machine() {
        let mut machine = Macerator::default();
        machine.insert_fe(100_000);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for _ in 0..25 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(machine.efficiency, 1);
        for _ in 0..3 {
            machine.tick(&mut bench, &mut always); // no input left
        }
        assert_eq!(machine.efficiency, 0);
        assert_eq!(machine.active, None);
    }

    #[test]
    fn the_maximum_efficiency_is_the_overclock_point() {
        assert_eq!(
            max_efficiency_ticks(recipe("modern_industrialization:stone_to_cobblestone").unwrap()),
            72
        );
        assert_eq!(
            max_efficiency_ticks(
                recipe("modern_industrialization:ancient_debris_to_netherite_scrap").unwrap()
            ),
            9,
            "1600 EU reaches 32 EU/t after nine ticks of efficiency"
        );
    }

    #[test]
    fn an_overclocked_recipe_takes_fewer_ticks() {
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        machine.active = Some("modern_industrialization:stone_to_cobblestone");
        machine.efficiency = 72;
        machine.max_efficiency = 72;
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        let mut ticks = 0;
        for tick in 1..=20 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                ticks = tick;
                break;
            }
        }
        assert_eq!(ticks, 7, "200 EU at the 32 EU/t cap");
        assert_eq!(
            machine.energy,
            10_000 - 200 * FE_PER_EU,
            "the total stays 200 EU"
        );
    }

    #[test]
    fn the_overclock_formula_matches_upstream() {
        // getRecipeMaxEu(eu=2, total=200, efficiency=3) = 8 + 3 * 200 / 600.
        assert_eq!(recipe_max_eu(2, 200, 0), 8);
        assert_eq!(recipe_max_eu(2, 200, 3), 9);
        assert_eq!(recipe_max_eu(2, 200, 72), 32);
        assert_eq!(
            recipe_max_eu(2, 200, 1_000),
            32,
            "capped at the tier maximum"
        );
        // A recipe shorter than the base rate never exceeds its own total.
        assert_eq!(recipe_max_eu(2, 100, 0), 8);
        assert_eq!(recipe_max_eu(2, 10, 0), 8);
        assert_eq!(
            recipe_max_eu(1, 3, 0),
            3,
            "a recipe shorter than the base rate"
        );
    }

    #[test]
    fn an_unknown_item_starts_nothing() {
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:dirt", 1)]);
        for _ in 0..20 {
            machine.tick(&mut bench, &mut always);
        }
        assert_eq!(machine.active, None);
        assert_eq!(bench.held("minecraft:dirt"), 1);
    }

    #[test]
    fn a_probability_output_is_rolled() {
        let seed = MachineRecipe {
            id: "test:chanced",
            eu: 2,
            duration: 100,
            inputs: &[Input {
                item: "minecraft:stone",
                amount: 1,
            }],
            outputs: &[
                Output {
                    item: "minecraft:cobblestone",
                    amount: 1,
                    permille: PROBABILITY_SCALE,
                },
                Output {
                    item: "minecraft:flint",
                    amount: 1,
                    permille: 300,
                },
            ],
        };
        let mut bench = Bench::new(&[]);
        apply_outputs(&seed, &mut bench, &mut always);
        assert_eq!(bench.out("minecraft:cobblestone"), 1);
        assert_eq!(
            bench.out("minecraft:flint"),
            1,
            "a roll of 0 lands under 0.3"
        );

        let mut bench = Bench::new(&[]);
        apply_outputs(&seed, &mut bench, &mut never);
        assert_eq!(bench.out("minecraft:cobblestone"), 1);
        assert_eq!(bench.out("minecraft:flint"), 0, "a roll of 9999 does not");
    }

    #[test]
    fn the_status_reports_progress() {
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for _ in 0..5 {
            machine.tick(&mut bench, &mut always);
        }
        let status = machine.status();
        assert_eq!(status.energy, 9_600);
        assert_eq!(status.progress_permille, 200, "40 of 200 EU");
        assert_eq!(
            status.active,
            Some("modern_industrialization:stone_to_cobblestone")
        );
        assert_eq!(status.recipe_max_eu, 8);
        assert_eq!(status.max_efficiency, 72);
    }

    #[test]
    fn a_set_efficiency_without_a_run_still_starts_a_recipe() {
        let mut machine = Macerator::default();
        machine.insert_fe(20_000);
        machine.efficiency = 72;
        let mut bench = Bench::new(&[("minecraft:ancient_debris", 1)]);
        let step = machine.tick(&mut bench, &mut always);
        assert!(step.active, "a warm machine with no run still starts one");
        assert_eq!(step.energy_used_eu, i64::from(MAX_EU), "the 32 EU/t cap");
        assert_eq!(
            machine.active,
            Some("modern_industrialization:ancient_debris_to_netherite_scrap")
        );
    }

    #[test]
    fn a_new_recipe_clamps_the_earned_efficiency() {
        let mut machine = Macerator::default();
        machine.insert_fe(20_000);
        machine.efficiency = 72;
        machine.max_efficiency = 72;
        let mut bench = Bench::new(&[("minecraft:ancient_debris", 1)]);
        machine.tick(&mut bench, &mut always);
        assert_eq!(
            machine.efficiency, 9,
            "1600 EU reaches 32 EU/t after nine efficiency ticks, so 72 clamps to 9"
        );
        assert_eq!(machine.max_efficiency, 9);
        assert_eq!(machine.recipe_max_eu, i64::from(MAX_EU), "still the cap");
    }

    #[test]
    fn a_saved_machine_reads_back() {
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for _ in 0..5 {
            machine.tick(&mut bench, &mut always);
        }
        let saved = machine.saved();
        let reloaded = Macerator::from_saved(&saved);
        assert_eq!(reloaded.energy, machine.energy);
        assert_eq!(reloaded.used_eu, machine.used_eu);
        assert_eq!(reloaded.active, machine.active);
        assert_eq!(reloaded.efficiency, machine.efficiency);
    }

    #[test]
    fn a_saved_recipe_that_is_gone_resets_the_progress() {
        let machine = Macerator::from_saved(&Saved {
            energy: 5_000,
            used_eu: 40,
            recipe_energy: 200,
            recipe_max_eu: 8,
            efficiency: 2,
            max_efficiency: 72,
            active: Some("modern_industrialization:removed_recipe"),
        });
        assert_eq!(machine.active, None);
        assert_eq!(machine.used_eu, 0, "an unknown recipe cannot be resumed");
        assert_eq!(machine.energy, 5_000, "the stored FE is kept");
    }

    #[test]
    fn every_recipe_is_well_formed() {
        let mut seen = Vec::new();
        for recipe in RECIPES {
            assert!(recipe.id.contains(':'), "{} is namespaced", recipe.id);
            for input in recipe.inputs {
                assert!(input.item.contains(':'), "{}: input namespaced", recipe.id);
                assert!(input.amount > 0, "{}: a positive input", recipe.id);
                assert!(
                    !seen.contains(&input.item),
                    "{} repeats the input {}",
                    recipe.id,
                    input.item
                );
                seen.push(input.item);
            }
            assert!(!recipe.outputs.is_empty(), "{} has an output", recipe.id);
            for output in recipe.outputs {
                assert!(
                    output.item.contains(':'),
                    "{}: output namespaced",
                    recipe.id
                );
                assert!(output.amount > 0, "{}: a positive output", recipe.id);
                assert!(
                    output.permille <= PROBABILITY_SCALE,
                    "{}: a probability at most one",
                    recipe.id
                );
            }
            assert_eq!(recipe.eu, 2, "{}: every carried recipe is LV", recipe.id);
            assert!(recipe.duration > 0, "{}: a positive duration", recipe.id);
            assert!(recipe.eu <= MAX_EU, "{}: an LV machine runs it", recipe.id);
        }
        assert!(RECIPES.len() >= 30, "the carried recipe set");
    }

    #[test]
    fn the_mutation_commands_only_touch_this_slices_machine() {
        assert!(is_macerator(MACERATOR_ID));
        // `/modern_industrialization energy` and `… efficiency` take a
        // position; an entity of another mod standing there must not be read or
        // written (its own `energy` key and this port's run keys would clash).
        assert!(!is_macerator("minecraft:furnace"));
        assert!(!is_macerator("modern_industrialization:steam_boiler"));
        assert!(!is_macerator(""));
    }

    // -----------------------------------------------------------------------
    // Slice 2: the coke oven multiblock
    // -----------------------------------------------------------------------

    /// A shell as the game would answer it: absolute position to block id.
    #[derive(Clone)]
    struct ShellBench {
        blocks: Vec<([i32; 3], &'static str)>,
    }

    impl ShellBench {
        /// The controller at `origin` standing in a complete shell of bricks.
        fn complete(origin: [i32; 3]) -> Self {
            Self::complete_with(origin, COKE_OVEN_SHELL)
        }

        /// The controller at `origin` standing in `members`, each holding its
        /// declared block.
        fn complete_with(origin: [i32; 3], members: &[ShellMember]) -> Self {
            Self {
                blocks: members
                    .iter()
                    .map(|member| {
                        (
                            [
                                origin[0] + member.offset[0],
                                origin[1] + member.offset[1],
                                origin[2] + member.offset[2],
                            ],
                            member.block,
                        )
                    })
                    .collect(),
            }
        }

        fn with(mut self, pos: [i32; 3], block: &'static str) -> Self {
            self.blocks.retain(|(at, _)| *at != pos);
            self.blocks.push((pos, block));
            self
        }

        fn without(mut self, pos: [i32; 3]) -> Self {
            self.blocks.retain(|(at, _)| *at != pos);
            self
        }
    }

    impl Shell for ShellBench {
        fn block_at(&self, pos: [i32; 3]) -> Option<String> {
            self.blocks
                .iter()
                .find(|(at, _)| *at == pos)
                .map(|(_, block)| (*block).to_owned())
        }
    }

    /// The 25 shell positions of a controller at the origin, as the jar's
    /// `ShapeTemplate` lays them out.
    fn shelf() -> ShellBench {
        ShellBench::complete([0, 0, 0])
    }

    #[test]
    fn the_coke_oven_shell_is_upstreams_three_by_three_by_three() {
        assert_eq!(COKE_OVEN_SHELL.len(), 25, "9 + 7 + 9 positions");
        assert!(
            COKE_OVEN_SHELL
                .iter()
                .all(|m| m.block == "minecraft:bricks")
        );
        for (y, want) in [(-1, 9), (0, 7), (1, 9)] {
            let layer = COKE_OVEN_SHELL.iter().filter(|m| m.offset[1] == y).count();
            assert_eq!(layer, want, "layer y={y}");
        }
        // The controller's own position and the hollow interior are not members.
        assert!(!COKE_OVEN_SHELL.iter().any(|m| m.offset == [0, 0, 0]));
        assert!(
            !COKE_OVEN_SHELL
                .iter()
                .any(|m| m.offset == COKE_OVEN_INTERIOR)
        );
        // Every position is unique, and the shape is 3 wide and 3 deep.
        for (index, member) in COKE_OVEN_SHELL.iter().enumerate() {
            assert!(
                !COKE_OVEN_SHELL[..index]
                    .iter()
                    .any(|other| other.offset == member.offset),
                "{:?} twice",
                member.offset
            );
            assert!((-1..=1).contains(&member.offset[0]));
            assert!((0..=2).contains(&member.offset[2]));
        }
    }

    #[test]
    fn a_shell_of_bricks_forms_the_coke_oven() {
        let matched = match_shell(&shelf(), [0, 0, 0], COKE_OVEN_SHELL);
        assert!(matched.formed, "{matched:?}");
        assert_eq!(matched.missing, 0);
    }

    #[test]
    fn one_missing_brick_leaves_the_coke_oven_unformed() {
        let matched = match_shell(&shelf().without([1, 1, 2]), [0, 0, 0], COKE_OVEN_SHELL);
        assert!(!matched.formed);
        assert_eq!(matched.missing, 1);
    }

    #[test]
    fn a_shell_member_of_another_block_does_not_form() {
        // The macerator is this port's own block and still not the oven's brick.
        let matched = match_shell(
            &shelf().with([-1, -1, 0], "modern_industrialization:electric_macerator"),
            [0, 0, 0],
            COKE_OVEN_SHELL,
        );
        assert!(!matched.formed);
        assert_eq!(matched.missing, 1);
    }

    #[test]
    fn the_coke_ovens_interior_and_its_controller_are_not_checked() {
        // Upstream's hollow layer skips (0,0,1) and `build()` removes (0,0,0):
        // what stands there is the player's business, not the shape's.
        let mut bench = shelf();
        bench.blocks.push((COKE_OVEN_INTERIOR, "minecraft:stone"));
        bench.blocks.push(([0, 0, 0], COKE_OVEN_ID));
        let matched = match_shell(&bench, [0, 0, 0], COKE_OVEN_SHELL);
        assert!(matched.formed, "{matched:?}");
    }

    #[test]
    fn the_match_is_relative_to_the_controller() {
        let bench = ShellBench::complete([10, 100, -4]);
        assert!(match_shell(&bench, [10, 100, -4], COKE_OVEN_SHELL).formed);
        assert!(!match_shell(&bench, [0, 0, 0], COKE_OVEN_SHELL).formed);
    }

    #[test]
    fn only_a_shell_member_or_the_controller_can_change_a_match() {
        // Reading 25 blocks for every block change in the world is wasteful; a
        // change of anything else cannot change a coke oven's match.
        assert!(
            shell_relevant(COKE_OVEN_BRICK, "minecraft:air"),
            "a brick goes"
        );
        assert!(
            shell_relevant("minecraft:air", COKE_OVEN_BRICK),
            "a brick comes"
        );
        assert!(
            shell_relevant(COKE_OVEN_ID, "minecraft:air"),
            "the controller goes"
        );
        assert!(
            shell_relevant("minecraft:air", COKE_OVEN_ID),
            "the controller comes"
        );
        assert!(
            shell_relevant(BRONZE_ITEM_INPUT_HATCH, "minecraft:air"),
            "a hatch goes"
        );
        assert!(
            shell_relevant("minecraft:air", BRONZE_FLUID_OUTPUT_HATCH),
            "a hatch comes"
        );
        assert!(!shell_relevant("minecraft:stone", "minecraft:gravel"));
        assert!(!shell_relevant("minecraft:air", "minecraft:water"));
    }

    #[test]
    fn the_carried_coke_recipe_is_the_jars_two_eu_six_hundred_ticks() {
        let coke = coke_recipe("modern_industrialization:coke_oven_coal_to_coke")
            .expect("the jar's coke recipe is carried");
        assert_eq!(coke.eu, 2);
        assert_eq!(coke.duration, 600);
        assert_eq!(coke.total_eu(), 1_200, "2 EU/t x 600 ticks");
        assert_eq!(coke.inputs.len(), 1);
        assert_eq!(
            coke.inputs[0],
            Input {
                item: "minecraft:coal",
                amount: 1
            }
        );
        assert_eq!(coke.outputs.len(), 1, "the item half of the recipe");
        assert_eq!(coke.outputs[0].item, "modern_industrialization:coke");
        assert_eq!(coke.outputs[0].amount, 1);
        assert_eq!(coke.outputs[0].permille, PROBABILITY_SCALE);
        assert_eq!(COKE_RECIPES.len(), 2, "coal and coal dust");
    }

    #[test]
    fn an_unformed_coke_oven_does_nothing_and_consumes_nothing() {
        let mut oven = CokeOven::default();
        assert!(!oven.formed);
        oven.insert_fe(20_000);
        let mut bench = Bench::new(&[("minecraft:coal", 1)]);
        for _ in 0..600 {
            oven.tick(&mut bench, &mut always);
        }
        assert_eq!(oven.energy, 20_000, "an unformed oven burns nothing");
        assert_eq!(oven.active, None);
        assert_eq!(bench.held("minecraft:coal"), 1, "the input is kept");
        assert_eq!(bench.out("modern_industrialization:coke"), 0);
        assert_eq!(oven.status().progress_permille, 0);
    }

    #[test]
    fn a_formed_coke_oven_makes_one_coke_for_exactly_twelve_thousand_fe() {
        let mut oven = CokeOven {
            formed: true,
            ..Default::default()
        };
        oven.insert_fe(20_000);
        let mut bench = Bench::new(&[("minecraft:coal", 1)]);
        for _ in 0..600 {
            oven.tick(&mut bench, &mut always);
        }
        assert_eq!(bench.held("minecraft:coal"), 0, "the coal was consumed");
        assert_eq!(bench.out("modern_industrialization:coke"), 1);
        assert_eq!(oven.energy, 8_000, "1,200 EU = 12,000 FE exactly");
        assert_eq!(oven.active, None, "the run is over");
    }

    #[test]
    fn the_coke_run_takes_exactly_six_hundred_ticks() {
        let mut oven = CokeOven {
            formed: true,
            ..Default::default()
        };
        oven.insert_fe(20_000);
        let mut bench = Bench::new(&[("minecraft:coal", 1)]);
        for _ in 0..599 {
            oven.tick(&mut bench, &mut always);
        }
        assert_eq!(
            bench.out("modern_industrialization:coke"),
            0,
            "599 is too few"
        );
        assert_eq!(oven.status().progress_permille, 998, "1198 of 1200 EU");
        assert_eq!(oven.energy, 20_000 - 11_980);
        oven.tick(&mut bench, &mut always);
        assert_eq!(bench.out("modern_industrialization:coke"), 1);
        assert_eq!(oven.energy, 8_000);
    }

    #[test]
    fn breaking_a_brick_stops_the_oven_and_reforming_resumes_it() {
        let mut oven = CokeOven {
            formed: true,
            ..Default::default()
        };
        oven.insert_fe(20_000);
        let mut bench = Bench::new(&[("minecraft:coal", 1)]);
        for _ in 0..100 {
            oven.tick(&mut bench, &mut always);
        }
        let paused_energy = oven.energy;
        let paused_progress = oven.status().progress_permille;
        assert!(paused_progress > 0 && paused_progress < 1_000);

        // The shell is broken: the controller is told so by the glue.
        oven.formed = false;
        for _ in 0..200 {
            oven.tick(&mut bench, &mut always);
        }
        assert_eq!(oven.energy, paused_energy, "an unformed oven burns nothing");
        assert_eq!(oven.status().progress_permille, paused_progress);
        assert_eq!(bench.out("modern_industrialization:coke"), 0);

        // Rebuilt: upstream resumes the run (`TRYING_TO_RESUME`) rather than
        // starting it again, and the whole run still costs the recipe's energy.
        oven.formed = true;
        for _ in 0..500 {
            oven.tick(&mut bench, &mut always);
        }
        assert_eq!(bench.out("modern_industrialization:coke"), 1);
        assert_eq!(oven.energy, 8_000, "the paused ticks cost nothing");
    }

    #[test]
    fn an_oven_without_its_input_starts_nothing() {
        let mut oven = CokeOven {
            formed: true,
            ..Default::default()
        };
        oven.insert_fe(20_000);
        let mut bench = Bench::new(&[]);
        for _ in 0..40 {
            oven.tick(&mut bench, &mut always);
        }
        assert_eq!(oven.energy, 20_000);
        assert_eq!(oven.active, None);
    }

    #[test]
    fn the_coke_ovens_hatch_flags_are_upstreams_two_end_layers() {
        // `add3by3Levels(-1, 1, bricks, cokeOvenHatches)` flags the floor and the
        // roof; the middle ring keeps `HatchFlags.NO_HATCH`.
        let hatchable: Vec<_> = COKE_OVEN_SHELL
            .iter()
            .filter(|member| !member.hatches.is_empty())
            .collect();
        assert_eq!(hatchable.len(), 18, "9 floor + 9 roof positions");
        assert!(
            hatchable
                .iter()
                .all(|member| member.offset[1] != 0 && member.hatches == COKE_OVEN_HATCHES)
        );
        assert_eq!(
            COKE_OVEN_SHELL
                .iter()
                .filter(|member| member.offset[1] == 0 && member.hatches.is_empty())
                .count(),
            7,
            "the middle ring is brick-only"
        );
        assert_eq!(HatchKind::ALL.len(), 4);
        // The jar's flags name four kinds; the energy family (10 blocks, 5 tiers x
        // in/out) is the fifth hatch kind this slice adds to the same positions.
        assert_eq!(COKE_OVEN_HATCHES.len(), 14);
    }

    #[test]
    fn an_allowed_hatch_forms_the_coke_oven_and_is_recorded() {
        let bench = shelf()
            .with([-1, -1, 0], BRONZE_ITEM_INPUT_HATCH)
            .with([1, 1, 2], BRONZE_ITEM_OUTPUT_HATCH);
        let matched = match_shell(&bench, [0, 0, 0], COKE_OVEN_SHELL);
        assert!(matched.formed, "{matched:?}");
        assert_eq!(matched.missing, 0);
        assert_eq!(
            matched.hatches,
            vec![
                ([-1, -1, 0], HatchKind::ItemInput),
                ([1, 1, 2], HatchKind::ItemOutput),
            ],
            "the per-position hatch kinds are the layout the controller saves"
        );
    }

    #[test]
    fn a_hatch_in_a_brick_only_position_does_not_form() {
        // (1, 0, 0) is in the middle ring, which the jar gives no hatch flags.
        let bench = shelf().with([1, 0, 0], BRONZE_FLUID_INPUT_HATCH);
        let matched = match_shell(&bench, [0, 0, 0], COKE_OVEN_SHELL);
        assert!(!matched.formed);
        assert_eq!(matched.missing, 1);
    }

    #[test]
    fn a_hatch_whose_kind_the_position_does_not_allow_does_not_form() {
        // A template that allows only an item input at its one hatch position,
        // as the jar's other shapes do (the steam boiler takes no item output).
        const ALLOWED: &[HatchKind] = &[HatchKind::ItemInput];
        let members = [
            ShellMember {
                offset: [0, 1, 0],
                block: COKE_OVEN_BRICK,
                hatches: ALLOWED,
            },
            ShellMember {
                offset: [0, 2, 0],
                block: COKE_OVEN_BRICK,
                hatches: &[],
            },
        ];
        let allowed =
            ShellBench::complete_with([0, 0, 0], &members).with([0, 1, 0], BRONZE_ITEM_INPUT_HATCH);
        assert!(match_shell(&allowed, [0, 0, 0], &members).formed);
        let refused = ShellBench::complete_with([0, 0, 0], &members)
            .with([0, 1, 0], BRONZE_ITEM_OUTPUT_HATCH);
        let matched = match_shell(&refused, [0, 0, 0], &members);
        assert!(!matched.formed);
        assert_eq!(matched.missing, 1, "an item output is not allowed here");
    }

    #[test]
    fn a_coil_where_a_brick_belongs_does_not_form() {
        let bench = shelf().with([-1, -1, 0], CUPRONICKEL_COIL);
        let matched = match_shell(&bench, [0, 0, 0], COKE_OVEN_SHELL);
        assert!(!matched.formed);
        assert_eq!(matched.missing, 1);
        let bench = shelf().with([-1, -1, 0], KANTHAL_COIL);
        assert!(!match_shell(&bench, [0, 0, 0], COKE_OVEN_SHELL).formed);
    }

    #[test]
    fn the_three_by_three_by_four_add_on_shell_matches() {
        let members = pyrolyse_shape_fixture();
        let bricks = members
            .iter()
            .filter(|member| member.block == BRONZE_PLATED_BRICKS)
            .count();
        let coils = members
            .iter()
            .filter(|member| member.block == CUPRONICKEL_COIL)
            .count();
        assert_eq!((bricks, coils), (17, 16), "the add-on's 33-member shell");
        let hatchable: Vec<_> = members
            .iter()
            .filter(|member| !member.hatches.is_empty())
            .map(|member| member.offset)
            .collect();
        assert_eq!(hatchable.len(), 2);

        // 17 bricks, 16 coils: the matcher accepts a mixed shell.
        let complete = ShellBench::complete_with([0, 0, 0], &members);
        let matched = match_shell(&complete, [0, 0, 0], &members);
        assert!(matched.formed, "{matched:?}");
        assert_eq!(matched.missing, 0);

        // Two of the coil positions hold an item hatch and a fluid hatch.
        let with_hatches = complete
            .clone()
            .with(hatchable[0], BRONZE_ITEM_INPUT_HATCH)
            .with(hatchable[1], BRONZE_FLUID_INPUT_HATCH);
        let matched = match_shell(&with_hatches, [0, 0, 0], &members);
        assert!(matched.formed, "{matched:?}");
        assert_eq!(matched.hatches.len(), 2);

        // One coil broken: one member missing, and it unforms.
        let broken = complete.clone().without([1, 2, 0]);
        let matched = match_shell(&broken, [0, 0, 0], &members);
        assert!(!matched.formed);
        assert_eq!(matched.missing, 1);

        // A brick where a coil belongs is still unformed.
        let wrong = complete.clone().with([1, 2, 0], BRONZE_PLATED_BRICKS);
        let matched = match_shell(&wrong, [0, 0, 0], &members);
        assert!(!matched.formed);
        assert_eq!(matched.missing, 1);

        // A hatch at a coil position that allows none is unformed too.
        let refused = complete.with([1, 2, 0], BRONZE_ITEM_OUTPUT_HATCH);
        let matched = match_shell(&refused, [0, 0, 0], &members);
        assert!(!matched.formed);
        assert_eq!(matched.missing, 1);
    }

    #[test]
    fn the_hatch_kinds_are_upstreams_four_blocks() {
        assert_eq!(HatchKind::ItemInput.block(), BRONZE_ITEM_INPUT_HATCH);
        assert_eq!(HatchKind::ItemOutput.block(), BRONZE_ITEM_OUTPUT_HATCH);
        assert_eq!(HatchKind::FluidInput.block(), BRONZE_FLUID_INPUT_HATCH);
        assert_eq!(HatchKind::FluidOutput.block(), BRONZE_FLUID_OUTPUT_HATCH);
        for kind in HatchKind::ALL {
            assert_eq!(HatchKind::from_block(kind.block()), Some(kind));
            assert_eq!(HatchKind::from_code(kind.code()), Some(kind));
            assert!(is_hatch(kind.block()));
        }
        assert_eq!(HatchKind::from_block("minecraft:bricks"), None);
        assert!(HatchKind::ItemInput.is_item() && HatchKind::ItemInput.is_input());
        assert!(HatchKind::ItemOutput.is_item() && !HatchKind::ItemOutput.is_input());
        assert!(!HatchKind::FluidOutput.is_item());
    }

    #[test]
    fn an_item_hatch_moves_a_whole_stack_and_respects_its_room() {
        assert_eq!(merge_count(("minecraft:coal", 3), None, 64), 3);
        assert_eq!(
            merge_count(("minecraft:coal", 100), None, 64),
            64,
            "one stack"
        );
        assert_eq!(
            merge_count(("minecraft:coal", 5), Some(("minecraft:coal", 62)), 64),
            2,
            "the target's last two"
        );
        assert_eq!(
            merge_count(("minecraft:coal", 5), Some(("minecraft:coke", 1)), 64),
            0,
            "another item does not mix"
        );
        assert_eq!(
            merge_count(("minecraft:coal", 5), Some(("minecraft:coal", 64)), 64),
            0,
            "a full slot takes nothing"
        );
        assert_eq!(merge_count(("minecraft:coal", 0), None, 64), 0);
    }

    #[test]
    fn the_shipped_coke_recipe_data_is_the_kind_another_mod_reads() {
        // The jar's two files, shipped under `data/modern_industrialization/
        // recipe/coke_oven/` and registered as a mod-readable recipe type; the
        // machine's table stays `COKE_RECIPES`, and this pins the two together
        // so the data and the run cannot drift apart.
        assert_eq!(COKE_RECIPE_FILES.len(), 2);
        let compact = |json: &str| -> String {
            json.chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
        };
        for (id, json) in COKE_RECIPE_FILES {
            let text = compact(json);
            assert!(
                id.starts_with("modern_industrialization:coke_oven/"),
                "{id} is a coke oven recipe file"
            );
            assert!(
                text.contains(r#""type":"modern_industrialization:coke_oven""#),
                "{id} names the registered kind: {text}"
            );
            assert!(text.contains(r#""eu":2"#), "{id} is 2 EU/t");
            assert!(text.contains(r#""duration":600"#), "{id} is 600 ticks");
        }
        let coke = compact(COKE_RECIPE_FILES[0].1);
        assert!(coke.contains(r#""item":"minecraft:coal""#));
        assert!(coke.contains(r#""item":"modern_industrialization:coke""#));
        let dust = compact(COKE_RECIPE_FILES[1].1);
        assert!(dust.contains(r#""tag":"c:dusts/coal""#));
        assert!(dust.contains(r#""item":"modern_industrialization:coke_dust""#));
        // The table's first row is the coal run, the second the coal-dust run.
        assert_eq!(COKE_RECIPES[0].inputs[0].item, "minecraft:coal");
        assert_eq!(
            COKE_RECIPES[1].inputs[0].item,
            "modern_industrialization:coal_dust"
        );
        assert_eq!(COKE_RECIPES[0].eu, 2);
        assert_eq!(COKE_RECIPES[0].duration, 600);
        assert_eq!(COKE_RECIPE_KIND, "modern_industrialization:coke_oven");
    }

    // -----------------------------------------------------------------------
    // Slice 4: the energy hatch family
    // -----------------------------------------------------------------------

    #[test]
    fn the_energy_hatch_family_is_the_five_cable_tiers() {
        // `MultiblockHatches.registerEnergyHatches(CableTier)` registers one pair per
        // tier, and `EnergyHatch`'s buffer is `30 * 20 * tier.getEu()` EU, i.e. 600 EU
        // per tier EU. At this mod's own 1 EU = 10 FE that is 6,000 FE per tier EU.
        let want = [
            (HatchTier::Lv, "lv", 32, 192_000),
            (HatchTier::Mv, "mv", 128, 768_000),
            (HatchTier::Hv, "hv", 1_024, 6_144_000),
            (HatchTier::Ev, "ev", 8_192, 49_152_000),
            // 600 x 128,000,000 EU = 76,800,000,000 EU = 768,000,000,000 FE, past the
            // pin's 32-bit FE buffer: the port keeps the largest it can (i32::MAX FE,
            // 214,748,364 EU) and `notes.md` records the difference.
            (
                HatchTier::Superconductor,
                "superconductor",
                128_000_000,
                i32::MAX,
            ),
        ];
        assert_eq!(
            HatchTier::ALL.len(),
            want.len(),
            "the jar's five cable tiers"
        );
        for (tier, prefix, eu, capacity) in want {
            assert_eq!(tier.prefix(), prefix);
            assert_eq!(tier.eu(), eu, "{prefix} EU");
            assert_eq!(tier.capacity_fe(), capacity, "{prefix} FE");
        }
    }

    #[test]
    fn every_hatch_kind_has_one_block_and_one_saved_code() {
        let kinds: Vec<HatchKind> = HatchKind::every().collect();
        assert_eq!(kinds.len(), 14, "4 item/fluid + 5 tiers x 2 directions");
        for (index, kind) in kinds.iter().enumerate() {
            assert!(
                kinds[..index]
                    .iter()
                    .all(|other| other.block() != kind.block()),
                "{} twice",
                kind.block()
            );
            assert!(kind.block().starts_with("modern_industrialization:"));
            assert_eq!(HatchKind::from_block(kind.block()), Some(*kind));
            assert_eq!(kind.code(), i32::try_from(index).unwrap());
            assert_eq!(HatchKind::from_code(kind.code()), Some(*kind));
            assert!(is_hatch(kind.block()));
        }
        assert_eq!(HatchKind::from_block("modern_industrialization:nope"), None);
        assert_eq!(HatchKind::from_code(14), None);
        // The four kinds slice 3 shipped keep their ids and their saved codes.
        assert_eq!(HatchKind::ItemInput.code(), 0);
        assert_eq!(HatchKind::ItemOutput.code(), 1);
        assert_eq!(HatchKind::FluidInput.code(), 2);
        assert_eq!(HatchKind::FluidOutput.code(), 3);
    }

    #[test]
    fn the_energy_hatch_blocks_are_upstreams_ten_ids() {
        let input = HatchKind::EnergyHatch {
            tier: HatchTier::Lv,
            input: true,
        };
        let output = HatchKind::EnergyHatch {
            tier: HatchTier::Lv,
            input: false,
        };
        assert_eq!(
            input.block(),
            "modern_industrialization:lv_energy_input_hatch"
        );
        assert_eq!(
            output.block(),
            "modern_industrialization:lv_energy_output_hatch"
        );
        assert_eq!(
            HatchKind::EnergyHatch {
                tier: HatchTier::Superconductor,
                input: false,
            }
            .block(),
            "modern_industrialization:superconductor_energy_output_hatch"
        );
        // `registerEnergyHatches` names the block `<tier>_energy_<input|output>_hatch`.
        for kind in HatchKind::ENERGY {
            let Some(HatchKind::EnergyHatch { tier, input }) = Some(kind) else {
                panic!("{kind:?} is not an energy hatch");
            };
            let direction = if input {
                "energy_input"
            } else {
                "energy_output"
            };
            assert_eq!(
                kind.block(),
                format!(
                    "modern_industrialization:{}_{direction}_hatch",
                    tier.prefix()
                )
            );
        }
    }

    #[test]
    fn an_energy_hatch_is_a_direction_and_a_tier_but_never_an_item_hatch() {
        let input = HatchKind::EnergyHatch {
            tier: HatchTier::Mv,
            input: true,
        };
        let output = HatchKind::EnergyHatch {
            tier: HatchTier::Mv,
            input: false,
        };
        assert!(input.is_energy() && output.is_energy());
        assert!(input.is_input() && !output.is_input());
        assert!(!input.is_item() && !output.is_item());
        assert_eq!(input.capacity_fe(), 768_000);
        assert_eq!(output.capacity_fe(), 768_000);
        assert_eq!(HatchKind::ItemInput.capacity_fe(), 0);
        assert!(!HatchKind::ItemInput.is_energy());
    }

    #[test]
    fn a_hatchable_coke_oven_position_takes_an_energy_hatch_of_any_tier() {
        for member in COKE_OVEN_SHELL
            .iter()
            .filter(|member| !member.hatches.is_empty())
        {
            for kind in HatchKind::ENERGY {
                assert!(member.allows(kind), "{kind:?} at {:?}", member.offset);
            }
        }
        // The middle ring keeps `HatchFlags.NO_HATCH`: bricks only, energy or not.
        let ring = COKE_OVEN_SHELL
            .iter()
            .find(|member| member.offset == [1, 0, 0])
            .expect("the middle ring's +x position");
        assert!(!ring.allows(HatchKind::EnergyHatch {
            tier: HatchTier::Lv,
            input: true,
        }));
    }

    #[test]
    fn an_energy_hatch_forms_the_coke_oven_and_its_tier_is_recorded() {
        let bench = shelf()
            .with(
                [-1, -1, 0],
                "modern_industrialization:lv_energy_input_hatch",
            )
            .with([1, 1, 2], "modern_industrialization:ev_energy_output_hatch");
        let matched = match_shell(&bench, [0, 0, 0], COKE_OVEN_SHELL);
        assert!(matched.formed, "{matched:?}");
        assert_eq!(matched.missing, 0);
        assert_eq!(
            matched.hatches,
            vec![
                (
                    [-1, -1, 0],
                    HatchKind::EnergyHatch {
                        tier: HatchTier::Lv,
                        input: true
                    }
                ),
                (
                    [1, 1, 2],
                    HatchKind::EnergyHatch {
                        tier: HatchTier::Ev,
                        input: false
                    }
                ),
            ],
            "the per-position kinds are the layout the controller saves"
        );
        // A player swapping a brick for an energy hatch changes a match.
        assert!(shell_relevant(
            "minecraft:bricks",
            "modern_industrialization:lv_energy_input_hatch"
        ));
        assert!(shell_relevant(
            "modern_industrialization:hv_energy_output_hatch",
            "minecraft:air"
        ));
    }

    #[test]
    fn the_add_on_shell_takes_an_energy_hatch_at_its_hatch_positions() {
        // `industrialization_overdrive`'s pyrolyse shell flags ENERGY_INPUT at its
        // hatch positions (FINDINGS.md:52), so the fixture must accept one.
        let members = pyrolyse_shape_fixture();
        let hatchable: Vec<[i32; 3]> = members
            .iter()
            .filter(|member| !member.hatches.is_empty())
            .map(|member| member.offset)
            .collect();
        assert_eq!(hatchable.len(), 2);
        let bench = ShellBench::complete_with([0, 0, 0], &members)
            .with(
                hatchable[0],
                "modern_industrialization:mv_energy_input_hatch",
            )
            .with(
                hatchable[1],
                "modern_industrialization:lv_energy_input_hatch",
            );
        let matched = match_shell(&bench, [0, 0, 0], &members);
        assert!(matched.formed, "{matched:?}");
        assert_eq!(matched.hatches.len(), 2);
    }

    #[test]
    fn the_pump_takes_only_what_the_target_holds_room_for() {
        assert_eq!(
            move_energy_count(5_000, 0, COKE_CAPACITY_FE, i32::MAX),
            5_000
        );
        assert_eq!(
            move_energy_count(192_000, 30_000, COKE_CAPACITY_FE, i32::MAX),
            2_000,
            "the controller's own buffer is the room"
        );
        assert_eq!(
            move_energy_count(1_000, COKE_CAPACITY_FE, COKE_CAPACITY_FE, i32::MAX),
            0,
            "a full target takes nothing"
        );
        assert_eq!(move_energy_count(0, 5, COKE_CAPACITY_FE, i32::MAX), 0);
        assert_eq!(
            move_energy_count(-5, 0, COKE_CAPACITY_FE, i32::MAX),
            0,
            "a corrupt buffer moves nothing"
        );
        assert_eq!(
            move_energy_count(5_000, 0, COKE_CAPACITY_FE, 1_000),
            1_000,
            "a limit caps the move"
        );
    }

    #[test]
    fn an_energy_hatch_pays_for_a_whole_coke_run_and_twenty_fe_short_of_one_more() {
        // The controller's buffer is fed from the hatch (`move_energy_count`) and the
        // run draws from it: exactly 12,000 FE makes one coke and leaves nothing.
        let mut oven = CokeOven {
            formed: true,
            ..Default::default()
        };
        let moved = move_energy_count(12_000, 0, COKE_CAPACITY_FE, i32::MAX);
        assert_eq!(oven.insert_fe(moved), 12_000);
        let mut bench = Bench::new(&[("minecraft:coal", 1)]);
        for _ in 0..600 {
            oven.tick(&mut bench, &mut always);
        }
        assert_eq!(oven.energy, 0, "the run took exactly what the hatch held");
        assert_eq!(bench.out("modern_industrialization:coke"), 1);

        // One tick's worth short (11,980 FE) leaves the run 2 EU from its end: no coke.
        let mut oven = CokeOven {
            formed: true,
            ..Default::default()
        };
        assert_eq!(
            oven.insert_fe(move_energy_count(11_980, 0, COKE_CAPACITY_FE, i32::MAX)),
            11_980
        );
        let mut bench = Bench::new(&[("minecraft:coal", 1)]);
        for _ in 0..620 {
            oven.tick(&mut bench, &mut always);
        }
        assert_eq!(bench.out("modern_industrialization:coke"), 0);
        assert_eq!(oven.energy, 0);
        assert_eq!(oven.status().progress_permille, 998, "1198 of 1200 EU");
        assert!(oven.active.is_some(), "the run is stalled, not over");
    }

    #[test]
    fn the_oven_state_survives_a_save_and_a_load() {
        let mut oven = CokeOven {
            formed: true,
            ..Default::default()
        };
        oven.insert_fe(20_000);
        let mut bench = Bench::new(&[("minecraft:coal", 1)]);
        for _ in 0..300 {
            oven.tick(&mut bench, &mut always);
        }
        let reloaded = CokeOven::from_saved(&oven.saved());
        assert_eq!(reloaded, oven, "the run, the buffer and formed are saved");
        assert!(reloaded.formed);
    }

    // --- Slice 5: the steam pair (bronze macerator and bronze furnace) ---

    #[test]
    fn the_steam_numbers_are_the_bronze_tiers() {
        assert_eq!(
            BRONZE_MACERATOR_ID,
            "modern_industrialization:bronze_macerator"
        );
        assert_eq!(BRONZE_FURNACE_ID, "modern_industrialization:bronze_furnace");
        assert!(is_bronze_macerator(BRONZE_MACERATOR_ID));
        assert!(is_bronze_furnace(BRONZE_FURNACE_ID));
        assert!(!is_bronze_macerator(BRONZE_FURNACE_ID));
        assert!(!is_bronze_furnace(BRONZE_MACERATOR_ID));
        // `MachineTier.BRONZE("bronze", true, 2, 2)`: base and max are both
        // 2 EU/t, and the bronze steam slot holds two buckets (`steamBuckets
        // = 2` for the bronze tier, `1000L * steamBuckets` mB).
        assert_eq!(STEAM_EU, 2);
        assert_eq!(STEAM_CAPACITY_MB, 2_000);
        assert_eq!(
            STEAM_CAPACITY_FE,
            STEAM_CAPACITY_MB * FE_PER_EU,
            "1 mB of steam is 1 EU, stored as FE at the mod's own 10 FE/EU"
        );
    }

    #[test]
    fn a_steam_buffer_never_exceeds_the_steam_slot() {
        let mut machine = SteamMachine::default();
        assert_eq!(machine.insert_fe(99_999), STEAM_CAPACITY_FE);
        assert_eq!(machine.energy, STEAM_CAPACITY_FE);
        assert_eq!(machine.steam_mb(), STEAM_CAPACITY_MB);
        assert_eq!(machine.insert_fe(1), 0, "a full steam slot takes nothing");
    }

    #[test]
    fn a_bronze_macerator_makes_one_cobblestone_for_two_hundred_mb_of_steam() {
        let mut machine = SteamMachine::default();
        machine.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        let mut crafted = None;
        for tick in 1..=100 {
            if machine
                .tick(RECIPES, &mut bench, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(100), "200 EU at the bronze tier's 2 EU/t");
        assert_eq!(bench.out("minecraft:cobblestone"), 1);
        assert_eq!(bench.held("minecraft:stone"), 0, "the input was consumed");
        assert_eq!(
            machine.energy,
            STEAM_CAPACITY_FE - 200 * FE_PER_EU,
            "200 EU = 200 mB of steam = 2000 FE"
        );
        assert_eq!(machine.steam_mb(), 1_800);
        assert_eq!(machine.status().steam_mb, 1_800);
    }

    #[test]
    fn a_bronze_macerator_without_steam_starts_nothing() {
        let mut machine = SteamMachine::default();
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for _ in 0..150 {
            machine.tick(RECIPES, &mut bench, &mut always);
        }
        assert_eq!(machine.active, None, "no steam means no recipe");
        assert_eq!(bench.held("minecraft:stone"), 1, "the input is kept");
        assert_eq!(bench.out("minecraft:cobblestone"), 0);
        assert_eq!(machine.energy, 0);
    }

    #[test]
    fn a_bronze_macerator_with_steam_but_no_input_burns_nothing() {
        let mut machine = SteamMachine::default();
        machine.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[]);
        for _ in 0..150 {
            machine.tick(RECIPES, &mut bench, &mut always);
        }
        assert_eq!(machine.energy, STEAM_CAPACITY_FE);
        assert_eq!(machine.active, None);
    }

    /// A loaded smelting record as the glue reads one from the player's game
    /// data (`recipes_of_type("minecraft:smelting")`).
    fn loaded(
        id: &str,
        kind: &str,
        plain: Option<&str>,
        result: &str,
        count: u32,
        ticks: Option<i32>,
    ) -> LoadedSmelting {
        LoadedSmelting {
            id: id.to_owned(),
            kind: kind.to_owned(),
            plain_item: plain.map(str::to_owned),
            result_item: result.to_owned(),
            result_count: count,
            cooking_ticks: ticks,
        }
    }

    fn loaded_vanilla() -> Vec<LoadedSmelting> {
        vec![
            loaded(
                "minecraft:stone",
                SMELTING_KIND,
                Some("minecraft:cobblestone"),
                "minecraft:stone",
                1,
                Some(200),
            ),
            loaded(
                "minecraft:iron_ingot_from_smelting_raw_iron",
                SMELTING_KIND,
                Some("minecraft:raw_iron"),
                "minecraft:iron_ingot",
                1,
                Some(200),
            ),
        ]
    }

    /// The merged table the glue builds: the carried rows plus the loaded
    /// rows `furnace_rows_to_add` admits, with their strings leaked so the
    /// table can be `&'static` exactly as the tick takes it.
    fn merged_furnace_table(loaded: &[LoadedSmelting]) -> &'static [MachineRecipe] {
        let mut table: Vec<MachineRecipe> = FURNACE_RECIPES.to_vec();
        for row in furnace_rows_to_add(FURNACE_RECIPES, loaded) {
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
        Box::leak(table.into_boxed_slice())
    }

    #[test]
    fn a_bronze_furnace_makes_stone_from_cobblestone_for_four_hundred_mb() {
        // The cobblestone -> stone row is no longer carried: it arrives as a
        // loaded vanilla smelting record at its loaded 200 cooking ticks.
        let table = merged_furnace_table(&loaded_vanilla());
        let mut machine = SteamMachine::default();
        machine.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("minecraft:cobblestone", 1)]);
        let mut crafted = None;
        for tick in 1..=200 {
            if machine
                .tick(table, &mut bench, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(
            crafted,
            Some(200),
            "a 200-tick loaded smelting row at 2 EU/t, with no overclock"
        );
        assert_eq!(bench.out("minecraft:stone"), 1);
        assert_eq!(bench.held("minecraft:cobblestone"), 0);
        assert_eq!(machine.steam_mb(), 1_600, "400 EU = 400 mB gone");
    }

    #[test]
    fn a_bronze_furnace_makes_an_iron_ingot_from_raw_iron() {
        let table = merged_furnace_table(&loaded_vanilla());
        let mut machine = SteamMachine::default();
        machine.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("minecraft:raw_iron", 1)]);
        for _ in 0..200 {
            machine.tick(table, &mut bench, &mut always);
        }
        assert_eq!(bench.out("minecraft:iron_ingot"), 1);
        assert_eq!(machine.steam_mb(), 1_600);
    }

    #[test]
    fn a_loaded_row_runs_for_its_loaded_cooking_time_not_a_carried_one() {
        // A datapack smelting row at 100 cooking ticks: the merged furnace
        // must honour the loaded time (100 ticks, 200 mB), proving the
        // duration comes from the record and not from any shipped table.
        let table = merged_furnace_table(&[loaded(
            "example:quick_stone",
            SMELTING_KIND,
            Some("minecraft:cobblestone"),
            "minecraft:stone",
            1,
            Some(100),
        )]);
        let mut machine = SteamMachine::default();
        machine.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("minecraft:cobblestone", 1)]);
        let mut crafted = None;
        for tick in 1..=200 {
            if machine
                .tick(table, &mut bench, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(100), "the loaded cooking time, in ticks");
        assert_eq!(bench.out("minecraft:stone"), 1);
        assert_eq!(machine.steam_mb(), STEAM_CAPACITY_MB - 200, "200 mB spent");
    }

    #[test]
    fn furnace_rows_to_add_admits_only_plain_smelting_rows_the_carried_table_lacks() {
        let loaded = vec![
            // admitted: plain smelting, 200 ticks
            loaded(
                "minecraft:stone",
                SMELTING_KIND,
                Some("minecraft:cobblestone"),
                "minecraft:stone",
                1,
                Some(200),
            ),
            // skipped: a blasting row is not a smelting row
            loaded(
                "minecraft:iron_ingot_from_blasting_raw_iron",
                "minecraft:blasting",
                Some("minecraft:raw_iron"),
                "minecraft:iron_ingot",
                1,
                Some(100),
            ),
            // skipped: a tag ingredient has no plain item
            loaded(
                "example:tagged",
                SMELTING_KIND,
                None,
                "minecraft:stone",
                1,
                Some(200),
            ),
            // skipped: no cooking time on the record
            loaded(
                "example:timeless",
                SMELTING_KIND,
                Some("minecraft:dirt"),
                "minecraft:stone",
                1,
                None,
            ),
            // skipped: zero-time and zero-count rows carry nothing
            loaded(
                "example:instant",
                SMELTING_KIND,
                Some("minecraft:sand"),
                "minecraft:glass",
                1,
                Some(0),
            ),
            loaded(
                "example:empty",
                SMELTING_KIND,
                Some("minecraft:clay_ball"),
                "minecraft:brick",
                0,
                Some(200),
            ),
            // skipped: the carried MI dust row already takes iron dust
            // (carried rows win over a colliding loaded row)
            loaded(
                "example:iron_dust_again",
                SMELTING_KIND,
                Some("modern_industrialization:iron_dust"),
                "minecraft:iron_ingot",
                1,
                Some(50),
            ),
            // skipped: a second row for the same input (first wins)
            loaded(
                "example:stone_again",
                SMELTING_KIND,
                Some("minecraft:cobblestone"),
                "minecraft:stone",
                2,
                Some(10),
            ),
        ];
        let rows = furnace_rows_to_add(FURNACE_RECIPES, &loaded);
        assert_eq!(rows.len(), 1, "only the plain smelting row is admitted");
        assert_eq!(rows[0].id, "minecraft:stone");
        assert_eq!(rows[0].input, "minecraft:cobblestone");
        assert_eq!(rows[0].output, "minecraft:stone");
        assert_eq!(rows[0].amount, 1);
        assert_eq!(rows[0].duration, 200);
    }

    #[test]
    fn the_carried_furnace_table_holds_only_the_jars_dust_rows() {
        // The vanilla smelting conversions shipped until 0.2.14 are Mojang
        // data and must not ship (MOD-POLICY/REVIEWING item 4): the carried
        // table is exactly the jar's three MI dust-to-ingot rows, and every
        // vanilla row now arrives at runtime from the player's game data.
        assert_eq!(
            FURNACE_RECIPES.len(),
            3,
            "the jar's iron/copper/gold dust-to-ingot rows and nothing else"
        );
        let mut ids: Vec<&str> = FURNACE_RECIPES.iter().map(|recipe| recipe.id).collect();
        ids.sort_unstable();
        assert_eq!(
            ids,
            [
                "modern_industrialization:furnace_copper_dust_to_copper_ingot",
                "modern_industrialization:furnace_gold_dust_to_gold_ingot",
                "modern_industrialization:furnace_iron_dust_to_iron_ingot",
            ]
        );
        for recipe in FURNACE_RECIPES {
            assert_eq!(
                recipe.eu, STEAM_EU,
                "{}: RecipeConversions sets eu 2",
                recipe.id
            );
            assert_eq!(
                recipe.duration, 200,
                "{}: the jar row's cooking time",
                recipe.id
            );
            assert_eq!(recipe.inputs.len(), 1, "{}: one input", recipe.id);
            assert_eq!(recipe.inputs[0].amount, 1, "{}: one taken", recipe.id);
            assert_eq!(recipe.outputs.len(), 1, "{}: one output", recipe.id);
            assert_eq!(
                recipe.outputs[0].permille, PROBABILITY_SCALE,
                "{}: a smelting result is certain",
                recipe.id
            );
            assert!(
                recipe.inputs[0]
                    .item
                    .starts_with("modern_industrialization:")
                    && recipe.inputs[0].item.ends_with("_dust"),
                "{}: an MI dust input only — no vanilla input ships",
                recipe.id
            );
            assert!(
                recipe.outputs[0].item.starts_with("minecraft:")
                    && recipe.outputs[0].item.ends_with("_ingot"),
                "{}: the vanilla ingot the jar row names",
                recipe.id
            );
        }
        assert!(furnace_recipe("modern_industrialization:furnace_stone").is_none());
        assert!(furnace_recipe("modern_industrialization:no_such_recipe").is_none());
    }

    #[test]
    fn a_steam_run_survives_a_save_and_a_load() {
        let mut machine = SteamMachine::default();
        machine.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("minecraft:stone", 1)]);
        for _ in 0..50 {
            machine.tick(RECIPES, &mut bench, &mut always);
        }
        let reloaded = SteamMachine::from_saved(&machine.saved(), RECIPES);
        assert_eq!(reloaded, machine, "the run and the steam are saved");
        assert_eq!(reloaded.status().progress_permille, 500);
        // A saved recipe the table no longer holds resets the run.
        let gone = SteamMachine::from_saved(&machine.saved(), FURNACE_RECIPES);
        assert_eq!(gone.active, None);
        assert_eq!(gone.used_eu, 0);
    }

    // --- Slice 6: the material chains (crushed dusts, the iron dust row) ---

    #[test]
    fn the_crushed_dust_rows_are_the_jars_rows() {
        // (recipe id, input item, input amount, duration, output item, output
        // amount, permille) — every number from the jar file the row names.
        // Ore rows: materials/<mat>/macerator/ore_to_crushed.json (or the
        // generic materials/macerator/<mat>_ore_to_crushed.json for lapis and
        // redstone, whose amounts mirror the vanilla ore drops).
        let ore_rows: &[(&str, &str, u32, i32, &str)] = &[
            (
                "modern_industrialization:coal_ore_to_coal_crushed_dust",
                "minecraft:coal_ore",
                3,
                100,
                "modern_industrialization:coal_crushed_dust",
            ),
            (
                "modern_industrialization:diamond_ore_to_diamond_crushed_dust",
                "minecraft:diamond_ore",
                3,
                800,
                "modern_industrialization:diamond_crushed_dust",
            ),
            (
                "modern_industrialization:emerald_ore_to_emerald_crushed_dust",
                "minecraft:emerald_ore",
                3,
                800,
                "modern_industrialization:emerald_crushed_dust",
            ),
            (
                "modern_industrialization:lapis_ore_to_lapis_crushed_dust",
                "minecraft:lapis_ore",
                16,
                100,
                "modern_industrialization:lapis_crushed_dust",
            ),
            (
                "modern_industrialization:redstone_ore_to_redstone_crushed_dust",
                "minecraft:redstone_ore",
                6,
                100,
                "modern_industrialization:redstone_crushed_dust",
            ),
        ];
        for &(id, input, amount, duration, output) in ore_rows {
            let row = recipe(id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}: one input");
            assert_eq!(row.inputs[0].item, input, "{id}: its input item");
            assert_eq!(row.inputs[0].amount, 1, "{id}: one taken");
            assert_eq!(row.outputs.len(), 1, "{id}: one output");
            assert_eq!(row.outputs[0].item, output, "{id}: its output item");
            assert_eq!(row.outputs[0].amount, amount, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        // Crushed rows: materials/<mat>/macerator/crushed_dust.json — 1 dust
        // certain and a second at 50% in every one of the jar's six files.
        let crushed_rows: &[(&str, &str, i32, &str)] = &[
            (
                "modern_industrialization:coal_crushed_dust_to_coal_dust",
                "modern_industrialization:coal_crushed_dust",
                50,
                "modern_industrialization:coal_dust",
            ),
            (
                "modern_industrialization:diamond_crushed_dust_to_diamond_dust",
                "modern_industrialization:diamond_crushed_dust",
                400,
                "modern_industrialization:diamond_dust",
            ),
            (
                "modern_industrialization:emerald_crushed_dust_to_emerald_dust",
                "modern_industrialization:emerald_crushed_dust",
                400,
                "modern_industrialization:emerald_dust",
            ),
            (
                "modern_industrialization:lapis_crushed_dust_to_lapis_dust",
                "modern_industrialization:lapis_crushed_dust",
                50,
                "modern_industrialization:lapis_dust",
            ),
            (
                "modern_industrialization:quartz_crushed_dust_to_quartz_dust",
                "modern_industrialization:quartz_crushed_dust",
                50,
                "modern_industrialization:quartz_dust",
            ),
            (
                "modern_industrialization:redstone_crushed_dust_to_redstone",
                "modern_industrialization:redstone_crushed_dust",
                50,
                "minecraft:redstone",
            ),
        ];
        for &(id, input, duration, output) in crushed_rows {
            let row = recipe(id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs[0].item, input, "{id}: its input item");
            assert_eq!(row.outputs.len(), 2, "{id}: certain plus a chance output");
            assert_eq!(row.outputs[0].item, output, "{id}: its output item");
            assert_eq!(row.outputs[0].amount, 1, "{id}: one certain");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}");
            assert_eq!(row.outputs[1].item, output, "{id}: the chance output");
            assert_eq!(row.outputs[1].permille, 5_000, "{id}: 50% in the jar");
        }
        assert_eq!(
            RECIPES.len(),
            404,
            "320 rows through slice 25 plus the 84 slice-26 remnant rows \
             (2 gem rows, the 17 minecraft:terracotta members, the 48 \
             minecraft:logs members, c:dusts/lapis and the 16 \
             minecraft:wool members)"
        );
    }

    #[test]
    fn the_other_six_crushed_dust_rows_are_the_jars_rows() {
        // Slice 7: the jar's remaining crushed-dust items. Bauxite, monazite
        // and salt carry materials/<mat>/macerator/crushed_dust.json (eu 2,
        // 50 ticks, one dust certain and a second at 50%). Lignite coal's
        // row is materials/macerator/lignite_coal_crushed_to_dust.json
        // (eu 2, 100 ticks, the same pair plus one sulfur dust at 50%).
        // Chromium and manganese crushed dusts have NO macerator row in the
        // jar -- materials/centrifuge/{chromium,manganese}_crushed_dust.json
        // make them and the chemical reactor consumes them -- so none is
        // invented here; their items are registered (see the e2e give legs).
        let simple_rows: &[(&str, &str, &str)] = &[
            (
                "modern_industrialization:bauxite_crushed_dust_to_bauxite_dust",
                "modern_industrialization:bauxite_crushed_dust",
                "modern_industrialization:bauxite_dust",
            ),
            (
                "modern_industrialization:monazite_crushed_dust_to_monazite_dust",
                "modern_industrialization:monazite_crushed_dust",
                "modern_industrialization:monazite_dust",
            ),
            (
                "modern_industrialization:salt_crushed_dust_to_salt_dust",
                "modern_industrialization:salt_crushed_dust",
                "modern_industrialization:salt_dust",
            ),
        ];
        for &(id, input, output) in simple_rows {
            let row = recipe(id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, 50, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}: one input");
            assert_eq!(row.inputs[0].item, input, "{id}: its input item");
            assert_eq!(row.inputs[0].amount, 1, "{id}: one taken");
            assert_eq!(row.outputs.len(), 2, "{id}: certain plus a chance output");
            assert_eq!(row.outputs[0].item, output, "{id}: its output item");
            assert_eq!(row.outputs[0].amount, 1, "{id}: one certain");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}");
            assert_eq!(row.outputs[1].item, output, "{id}: the chance output");
            assert_eq!(row.outputs[1].permille, 5_000, "{id}: 50% in the jar");
        }
        // Lignite coal: eu 2 x 100 ticks (200 EU, not 100), and the jar's
        // row also rolls one sulfur dust at 50%.
        let lignite =
            recipe("modern_industrialization:lignite_coal_crushed_dust_to_lignite_coal_dust")
                .expect("the jar's lignite crushed row is carried");
        assert_eq!(
            (lignite.eu, lignite.duration),
            (2, 100),
            "the jar's lignite row"
        );
        assert_eq!(
            lignite.inputs[0].item,
            "modern_industrialization:lignite_coal_crushed_dust"
        );
        assert_eq!(
            lignite.outputs.len(),
            3,
            "lignite pair plus the sulfur roll"
        );
        assert_eq!(
            lignite.outputs[0].item,
            "modern_industrialization:lignite_coal_dust"
        );
        assert_eq!(lignite.outputs[0].permille, PROBABILITY_SCALE);
        assert_eq!(
            lignite.outputs[1].item,
            "modern_industrialization:lignite_coal_dust"
        );
        assert_eq!(lignite.outputs[1].permille, 5_000, "50% in the jar");
        assert_eq!(
            lignite.outputs[2].item, "modern_industrialization:sulfur_dust",
            "the jar's by-product"
        );
        assert_eq!(lignite.outputs[2].permille, 5_000, "50% in the jar");
        // No macerator crushed-to-dust row exists for these two in the jar.
        assert!(
            recipe("modern_industrialization:chromium_crushed_dust_to_chromium_dust").is_none(),
            "the jar registers no chromium crushed-to-dust macerator row"
        );
        assert!(
            recipe("modern_industrialization:manganese_crushed_dust_to_manganese_dust").is_none(),
            "the jar registers no manganese crushed-to-dust macerator row"
        );
    }

    #[test]
    fn a_bauxite_crushed_dust_makes_bauxite_dust_for_exactly_100_eu() {
        // materials/bauxite/macerator/crushed_dust.json: eu 2 x 50 ticks =
        // 100 EU; at the LV tier's 8 EU/t that is 13 ticks (12 x 8 + 4).
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:bauxite_crushed_dust", 1)]);
        let mut crafted = None;
        for tick in 1..=20 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(13), "100 EU at the LV tier's 8 EU/t");
        assert!(
            bench.out("modern_industrialization:bauxite_dust") >= 1,
            "at least the certain bauxite dust"
        );
        assert_eq!(
            bench.held("modern_industrialization:bauxite_crushed_dust"),
            0,
            "the input was consumed"
        );
        assert_eq!(machine.energy, 10_000 - 100 * FE_PER_EU, "100 EU = 1000 FE");
    }

    #[test]
    fn the_mi_ore_to_crushed_rows_are_the_jars_rows() {
        // Slice 8. Jar 2.5.12 registers, for each of bauxite, lignite_coal,
        // monazite and salt, materials/<mat>/macerator/ore_to_crushed.json
        // (eu 2 x 100 ticks, input tag c:ores/<mat>, 3 <mat>_crushed_dust out)
        // and materials/macerator/quartz_ore_to_crushed.json (eu 2 x 100,
        // c:ores/quartz, 4 quartz_crushed_dust out). Each c:ores/<mat> tag
        // holds the mod's own stone and deepslate ore blocks (quartz: stone
        // only), so each jar file is two carried rows (quartz: one). No
        // chromium or manganese ore tag or ore row exists in the jar.
        let rows: &[(&str, &str, &str, u32)] = &[
            (
                "modern_industrialization:bauxite_ore_to_bauxite_crushed_dust",
                "modern_industrialization:bauxite_ore",
                "modern_industrialization:bauxite_crushed_dust",
                3,
            ),
            (
                "modern_industrialization:bauxite_ore_to_bauxite_crushed_dust_from_deepslate_bauxite_ore",
                "modern_industrialization:deepslate_bauxite_ore",
                "modern_industrialization:bauxite_crushed_dust",
                3,
            ),
            (
                "modern_industrialization:lignite_coal_ore_to_lignite_coal_crushed_dust",
                "modern_industrialization:lignite_coal_ore",
                "modern_industrialization:lignite_coal_crushed_dust",
                3,
            ),
            (
                "modern_industrialization:lignite_coal_ore_to_lignite_coal_crushed_dust_from_deepslate_lignite_coal_ore",
                "modern_industrialization:deepslate_lignite_coal_ore",
                "modern_industrialization:lignite_coal_crushed_dust",
                3,
            ),
            (
                "modern_industrialization:monazite_ore_to_monazite_crushed_dust",
                "modern_industrialization:monazite_ore",
                "modern_industrialization:monazite_crushed_dust",
                3,
            ),
            (
                "modern_industrialization:monazite_ore_to_monazite_crushed_dust_from_deepslate_monazite_ore",
                "modern_industrialization:deepslate_monazite_ore",
                "modern_industrialization:monazite_crushed_dust",
                3,
            ),
            (
                "modern_industrialization:salt_ore_to_salt_crushed_dust",
                "modern_industrialization:salt_ore",
                "modern_industrialization:salt_crushed_dust",
                3,
            ),
            (
                "modern_industrialization:salt_ore_to_salt_crushed_dust_from_deepslate_salt_ore",
                "modern_industrialization:deepslate_salt_ore",
                "modern_industrialization:salt_crushed_dust",
                3,
            ),
            (
                "modern_industrialization:quartz_ore_to_quartz_crushed_dust",
                "modern_industrialization:quartz_ore",
                "modern_industrialization:quartz_crushed_dust",
                4,
            ),
        ];
        for &(id, input, output, amount) in rows {
            let row = recipe(id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(
                (row.eu, row.duration),
                (2, 100),
                "{id}: the jar's eu x duration"
            );
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(row.inputs[0].item, input, "{id}: its ore block");
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}");
            assert_eq!(row.outputs[0].item, output, "{id}: its crushed dust");
            assert_eq!(row.outputs[0].amount, amount, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        assert!(
            RECIPES
                .iter()
                .all(|row| !row.inputs[0].item.contains("chromium_ore")
                    && !row.inputs[0].item.contains("manganese_ore")),
            "the jar registers no chromium or manganese ore row"
        );
    }

    #[test]
    fn a_bauxite_ore_makes_three_bauxite_crushed_dust_for_exactly_200_eu() {
        // materials/bauxite/macerator/ore_to_crushed.json: eu 2 x 100 ticks =
        // 200 EU; at the LV tier's 8 EU/t that is 25 ticks.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:bauxite_ore", 1)]);
        let mut crafted = None;
        for tick in 1..=40 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at the LV tier's 8 EU/t");
        assert_eq!(
            bench.out("modern_industrialization:bauxite_crushed_dust"),
            3,
            "the jar's three crushed dust"
        );
        assert_eq!(bench.held("modern_industrialization:bauxite_ore"), 0);
        assert_eq!(machine.energy, 10_000 - 200 * FE_PER_EU, "200 EU = 2000 FE");
    }

    #[test]
    fn the_material_ingot_to_dust_rows_are_the_jars_rows() {
        // Slice 9. Jar 2.5.12 registers materials/<mat>/macerator/ingot.json
        // (eu 2, one <mat>_dust certain, no chance output) with input tag
        // c:ingots/<mat> for the 32 materials whose ingot is the mod's own
        // item. Iron, copper and gold are the other three ingot rows in the
        // jar, but their tags hold the vanilla ingots and those rows were
        // already carried before this slice.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("annealed_copper", 100),
            ("antimony", 100),
            ("battery_alloy", 100),
            ("beryllium", 400),
            ("bronze", 100),
            ("cadmium", 100),
            ("chromium", 200),
            ("cupronickel", 100),
            ("electrum", 100),
            ("he_mox", 800),
            ("he_uranium", 800),
            ("invar", 200),
            ("iridium", 800),
            ("kanthal", 400),
            ("le_mox", 800),
            ("le_uranium", 800),
            ("lead", 200),
            ("nickel", 200),
            ("platinum", 200),
            ("plutonium", 800),
            ("silicon", 100),
            ("silver", 100),
            ("stainless_steel", 400),
            ("steel", 200),
            ("superconductor", 400),
            ("tin", 100),
            ("titanium", 400),
            ("tungsten", 800),
            ("uranium", 200),
            ("uranium_235", 800),
            ("uranium_238", 100),
        ];
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_ingot_to_{mat}_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}: one input");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_ingot"),
                "{id}"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(
                row.outputs.len(),
                1,
                "{id}: one certain output, no chance roll"
            );
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_dust"),
                "{id}"
            );
            assert_eq!(row.outputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
    }

    #[test]
    fn the_raw_metal_to_dust_rows_are_the_jars_rows() {
        // Slice 9. Jar 2.5.12 registers a raw-metal macerator row for eight
        // materials whose raw item is the mod's own (input tag
        // c:raw_materials/<mat>, eu 2, one dust certain and a second at 50%),
        // plus the vanilla iron/copper/gold rows carried earlier. Lead's row
        // (materials/macerator/lead_crushed_to_dust.json) also rolls one
        // raw_silver at 50%.
        let rows: &[(&str, i32)] = &[
            ("antimony", 50),
            ("iridium", 400),
            ("nickel", 100),
            ("silver", 50),
            ("tin", 50),
            ("tungsten", 400),
            ("uranium", 100),
        ];
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:raw_{mat}_to_{mat}_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(
                (row.eu, row.duration),
                (2, duration),
                "{id}: the jar's eu x duration"
            );
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:raw_{mat}"),
                "{id}"
            );
            assert_eq!(row.outputs.len(), 2, "{id}: certain plus a chance output");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_dust"),
                "{id}"
            );
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}");
            assert_eq!(
                row.outputs[1].item,
                format!("modern_industrialization:{mat}_dust"),
                "{id}"
            );
            assert_eq!(row.outputs[1].permille, 5_000, "{id}: 50% in the jar");
        }
        let lead = recipe("modern_industrialization:raw_lead_to_lead_dust")
            .expect("the jar's lead raw-metal row is carried");
        assert_eq!((lead.eu, lead.duration), (2, 100), "the jar's lead row");
        assert_eq!(lead.inputs[0].item, "modern_industrialization:raw_lead");
        assert_eq!(
            lead.outputs.len(),
            3,
            "lead dust, the raw-silver roll, the chance lead dust"
        );
        assert_eq!(lead.outputs[0].item, "modern_industrialization:lead_dust");
        assert_eq!(lead.outputs[0].permille, PROBABILITY_SCALE);
        assert_eq!(lead.outputs[1].item, "modern_industrialization:raw_silver");
        assert_eq!(lead.outputs[1].permille, 5_000, "50% in the jar");
        assert_eq!(lead.outputs[2].item, "modern_industrialization:lead_dust");
        assert_eq!(lead.outputs[2].permille, 5_000, "50% in the jar");
    }

    #[test]
    fn a_tin_ingot_makes_tin_dust_for_exactly_200_eu() {
        // materials/tin/macerator/ingot.json: eu 2 x 100 ticks = 200 EU, one
        // tin_dust certain (the 1 + 50% shape is that material's raw-metal
        // row, materials/tin/macerator/raw_metal.json at eu 2 x 50). At the
        // LV tier's 8 EU/t the ingot run is 25 ticks and costs 2,000 FE.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:tin_ingot", 1)]);
        let mut crafted = None;
        for tick in 1..=40 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at the LV tier's 8 EU/t");
        assert_eq!(
            bench.out("modern_industrialization:tin_dust"),
            1,
            "the jar's one certain tin dust"
        );
        assert_eq!(bench.held("modern_industrialization:tin_ingot"), 0);
        assert_eq!(machine.energy, 10_000 - 200 * FE_PER_EU, "200 EU = 2000 FE");
    }

    #[test]
    fn the_mi_ore_to_raw_rows_are_the_jars_rows() {
        // Slice 10. Jar 2.5.12 registers, for each of antimony, iridium,
        // lead, nickel, tin, tungsten, uranium, platinum and titanium,
        // materials/<mat>/macerator/ore_to_raw.json (eu 2, input tag
        // c:ores/<mat>, 3 raw_<mat> out). Durations differ per material.
        // Each c:ores/<mat> tag holds the mod's own stone and deepslate
        // ore blocks -- except iridium, platinum and titanium, whose jar
        // tags hold the stone block only (no deepslate variant anywhere in
        // the jar) -- so each jar file is two carried rows (three
        // materials: one). Platinum and titanium have raw items but no
        // raw-metal-to-dust row, which is not invented here.
        let rows: &[(&str, &str, &str, i32)] = &[
            (
                "modern_industrialization:antimony_ore_to_raw_antimony",
                "modern_industrialization:antimony_ore",
                "modern_industrialization:raw_antimony",
                100,
            ),
            (
                "modern_industrialization:antimony_ore_to_raw_antimony_from_deepslate_antimony_ore",
                "modern_industrialization:deepslate_antimony_ore",
                "modern_industrialization:raw_antimony",
                100,
            ),
            (
                "modern_industrialization:iridium_ore_to_raw_iridium",
                "modern_industrialization:iridium_ore",
                "modern_industrialization:raw_iridium",
                800,
            ),
            (
                "modern_industrialization:lead_ore_to_raw_lead",
                "modern_industrialization:lead_ore",
                "modern_industrialization:raw_lead",
                200,
            ),
            (
                "modern_industrialization:lead_ore_to_raw_lead_from_deepslate_lead_ore",
                "modern_industrialization:deepslate_lead_ore",
                "modern_industrialization:raw_lead",
                200,
            ),
            (
                "modern_industrialization:nickel_ore_to_raw_nickel",
                "modern_industrialization:nickel_ore",
                "modern_industrialization:raw_nickel",
                200,
            ),
            (
                "modern_industrialization:nickel_ore_to_raw_nickel_from_deepslate_nickel_ore",
                "modern_industrialization:deepslate_nickel_ore",
                "modern_industrialization:raw_nickel",
                200,
            ),
            (
                "modern_industrialization:tin_ore_to_raw_tin",
                "modern_industrialization:tin_ore",
                "modern_industrialization:raw_tin",
                100,
            ),
            (
                "modern_industrialization:tin_ore_to_raw_tin_from_deepslate_tin_ore",
                "modern_industrialization:deepslate_tin_ore",
                "modern_industrialization:raw_tin",
                100,
            ),
            (
                "modern_industrialization:tungsten_ore_to_raw_tungsten",
                "modern_industrialization:tungsten_ore",
                "modern_industrialization:raw_tungsten",
                800,
            ),
            (
                "modern_industrialization:tungsten_ore_to_raw_tungsten_from_deepslate_tungsten_ore",
                "modern_industrialization:deepslate_tungsten_ore",
                "modern_industrialization:raw_tungsten",
                800,
            ),
            (
                "modern_industrialization:uranium_ore_to_raw_uranium",
                "modern_industrialization:uranium_ore",
                "modern_industrialization:raw_uranium",
                200,
            ),
            (
                "modern_industrialization:uranium_ore_to_raw_uranium_from_deepslate_uranium_ore",
                "modern_industrialization:deepslate_uranium_ore",
                "modern_industrialization:raw_uranium",
                200,
            ),
            (
                "modern_industrialization:platinum_ore_to_raw_platinum",
                "modern_industrialization:platinum_ore",
                "modern_industrialization:raw_platinum",
                200,
            ),
            (
                "modern_industrialization:titanium_ore_to_raw_titanium",
                "modern_industrialization:titanium_ore",
                "modern_industrialization:raw_titanium",
                400,
            ),
        ];
        for &(id, input, output, duration) in rows {
            let row = recipe(id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(row.inputs[0].item, input, "{id}: its ore block");
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}");
            assert_eq!(row.outputs[0].item, output, "{id}: its raw metal");
            assert_eq!(row.outputs[0].amount, 3, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        assert!(
            recipe(
                "modern_industrialization:iridium_ore_to_raw_iridium_from_deepslate_iridium_ore"
            )
            .is_none(),
            "the jar registers no deepslate iridium ore"
        );
        assert!(
            recipe(
                "modern_industrialization:platinum_ore_to_raw_platinum_from_deepslate_platinum_ore"
            )
            .is_none(),
            "the jar registers no deepslate platinum ore"
        );
        assert!(
            recipe("modern_industrialization:raw_platinum_to_platinum_dust").is_none(),
            "the jar registers no raw-platinum-to-dust row"
        );
        assert!(
            recipe("modern_industrialization:raw_titanium_to_titanium_dust").is_none(),
            "the jar registers no raw-titanium-to-dust row"
        );
    }

    #[test]
    fn a_tin_ore_makes_three_raw_tin_for_exactly_200_eu() {
        // materials/tin/macerator/ore_to_raw.json: eu 2 x 100 ticks =
        // 200 EU; at the LV tier's 8 EU/t that is 25 ticks.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:tin_ore", 1)]);
        let mut crafted = None;
        for tick in 1..=40 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:raw_tin"), 3);
        assert_eq!(bench.held("modern_industrialization:tin_ore"), 0);
        assert_eq!(machine.energy, 10_000 - 200 * FE_PER_EU, "200 EU = 2000 FE");
    }

    #[test]
    fn an_electric_macerator_makes_iron_dust_from_raw_iron_for_exactly_200_eu() {
        // The jar's iron chain has no crushed-iron item: materials/iron/
        // macerator/raw_metal.json is the row (eu 2, 100 ticks, raw iron in,
        // one iron dust certain and a second at 50%).
        let row = recipe("modern_industrialization:raw_iron_to_iron_dust").expect("carried");
        assert_eq!((row.eu, row.duration), (2, 100), "the jar's raw-metal row");
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:raw_iron", 1)]);
        let mut crafted = None;
        for tick in 1..=25 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at the LV tier's 8 EU/t");
        assert!(
            bench.out("modern_industrialization:iron_dust") >= 1,
            "at least the certain iron dust"
        );
        assert_eq!(
            bench.held("minecraft:raw_iron"),
            0,
            "the input was consumed"
        );
        assert_eq!(
            machine.energy,
            10_000 - 200 * FE_PER_EU,
            "200 EU = 2000 FE, exactly"
        );
    }

    #[test]
    fn a_bronze_furnace_makes_an_iron_ingot_from_iron_dust_for_four_hundred_mb() {
        // materials/iron/smelting/dust_to_ingot_smelting.json: iron dust in,
        // minecraft:iron_ingot out, 200 cooking ticks — at the bronze tier's
        // 2 EU/t that is 400 EU = 400 mB of steam.
        let row = furnace_recipe("modern_industrialization:furnace_iron_dust_to_iron_ingot")
            .expect("the jar's dust smelting row is carried");
        assert_eq!((row.eu, row.duration), (STEAM_EU, 200));
        assert_eq!(row.inputs[0].item, "modern_industrialization:iron_dust");
        assert_eq!(row.outputs[0].item, "minecraft:iron_ingot");
        let mut machine = SteamMachine::default();
        machine.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("modern_industrialization:iron_dust", 1)]);
        let mut crafted = None;
        for tick in 1..=200 {
            if machine
                .tick(FURNACE_RECIPES, &mut bench, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(200), "a 200-tick smelting row at 2 EU/t");
        assert_eq!(bench.out("minecraft:iron_ingot"), 1);
        assert_eq!(bench.held("modern_industrialization:iron_dust"), 0);
        assert_eq!(machine.steam_mb(), STEAM_CAPACITY_MB - 400, "400 mB spent");
    }

    #[test]
    fn an_aluminum_double_ingot_makes_two_aluminum_dust_for_exactly_400_eu() {
        // Slice 11. materials/aluminum/macerator/double_ingot.json: eu 2 x
        // 200 ticks = 400 EU, one aluminum_double_ingot to two
        // aluminum_dust certain. At the LV tier's 8 EU/t that is 50 ticks.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_double_ingot", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_dust"), 2);
        assert_eq!(
            bench.held("modern_industrialization:aluminum_double_ingot"),
            0
        );
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_double_ingot_rows_are_the_jars_rows() {
        // Slice 11. Jar 2.5.12 registers 25
        // materials/<mat>/macerator/double_ingot.json files (eu 2, one
        // <mat>_double_ingot in, two <mat>_dust certain out); durations
        // differ per material as listed. The 26th double-ingot lang key
        // is packer_double_ingot_template, a packer template item with no
        // macerator row, so it is not registered here.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("annealed_copper", 100),
            ("battery_alloy", 100),
            ("beryllium", 400),
            ("bronze", 100),
            ("cadmium", 100),
            ("chromium", 200),
            ("copper", 100),
            ("cupronickel", 100),
            ("electrum", 100),
            ("gold", 100),
            ("invar", 200),
            ("iron", 200),
            ("kanthal", 400),
            ("lead", 200),
            ("nickel", 200),
            ("platinum", 200),
            ("silicon", 100),
            ("silver", 100),
            ("stainless_steel", 400),
            ("steel", 200),
            ("superconductor", 400),
            ("tin", 100),
            ("titanium", 400),
            ("tungsten", 800),
        ];
        assert_eq!(rows.len(), 25, "the jar's 25 double-ingot materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_double_ingot_to_{mat}_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_double_ingot"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 2, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        assert!(
            recipe(
                "modern_industrialization:packer_double_ingot_template_to_packer_double_ingot_dust"
            )
            .is_none(),
            "the packer template is no macerator row"
        );
    }

    #[test]
    fn an_aluminum_plate_makes_one_aluminum_dust_for_exactly_400_eu() {
        // Slice 12. materials/aluminum/macerator/plate.json: eu 2 x 200
        // ticks = 400 EU, one aluminum_plate (c:plates/aluminum) to one
        // aluminum_dust certain. At the LV tier's 8 EU/t that is 50 ticks.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_plate", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_dust"), 1);
        assert_eq!(bench.held("modern_industrialization:aluminum_plate"), 0);
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_plate_rows_are_the_jars_rows() {
        // Slice 12. Jar 2.5.12 registers 29
        // materials/<mat>/macerator/plate.json files (eu 2, one
        // c:plates/<mat> in, one <mat>_dust certain out); durations per
        // material as listed. carbon_dust is registered with its plate
        // (its row's output; the slice-9 pattern). blastproof_alloy and
        // nuclear_alloy have a plain plate item and a c:plates tag in the
        // jar but no dust item and no macerator plate row, so neither a
        // plate nor a row is registered for them here.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("annealed_copper", 100),
            ("battery_alloy", 100),
            ("beryllium", 400),
            ("bronze", 100),
            ("cadmium", 100),
            ("carbon", 100),
            ("chromium", 200),
            ("copper", 100),
            ("cupronickel", 100),
            ("diamond", 800),
            ("electrum", 100),
            ("emerald", 800),
            ("gold", 100),
            ("invar", 200),
            ("iridium", 800),
            ("iron", 200),
            ("kanthal", 400),
            ("lead", 200),
            ("nickel", 200),
            ("platinum", 200),
            ("silicon", 100),
            ("silver", 100),
            ("stainless_steel", 400),
            ("steel", 200),
            ("superconductor", 400),
            ("tin", 100),
            ("titanium", 400),
            ("tungsten", 800),
        ];
        assert_eq!(rows.len(), 29, "the jar's 29 plate materials with a dust");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_plate_to_{mat}_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_plate"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 1, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        assert!(
            recipe("modern_industrialization:blastproof_alloy_plate_to_blastproof_alloy_dust")
                .is_none(),
            "the jar registers no blastproof_alloy plate macerator row"
        );
        assert!(
            recipe("modern_industrialization:nuclear_alloy_plate_to_nuclear_alloy_dust").is_none(),
            "the jar registers no nuclear_alloy plate macerator row"
        );
    }

    #[test]
    fn an_aluminum_gear_makes_two_aluminum_dust_for_exactly_400_eu() {
        // Slice 13. materials/aluminum/macerator/gear.json: eu 2 x 200
        // ticks = 400 EU, one aluminum_gear (c:gears/aluminum) to two
        // aluminum_dust certain. At the LV tier's 8 EU/t that is 50 ticks.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_gear", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_dust"), 2);
        assert_eq!(bench.held("modern_industrialization:aluminum_gear"), 0);
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_gear_rows_are_the_jars_rows() {
        // Slice 13. Jar 2.5.12 registers 10
        // materials/<mat>/macerator/gear.json files (eu 2, one
        // c:gears/<mat> in, two <mat>_dust certain out); durations per
        // material as listed. Each gear's dust already exists in this port.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("bronze", 100),
            ("copper", 100),
            ("gold", 100),
            ("invar", 200),
            ("iron", 200),
            ("stainless_steel", 400),
            ("steel", 200),
            ("tin", 100),
            ("titanium", 400),
        ];
        assert_eq!(rows.len(), 10, "the jar's 10 gear materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_gear_to_{mat}_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_gear"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 2, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
    }

    #[test]
    fn an_aluminum_bolt_makes_two_aluminum_tiny_dust_for_exactly_400_eu() {
        // Slice 14. materials/aluminum/macerator/bolt.json: eu 2 x 200
        // ticks = 400 EU, one aluminum_bolt to two aluminum_tiny_dust
        // certain. At the LV tier's 8 EU/t that is 50 ticks.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_bolt", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_tiny_dust"), 2);
        assert_eq!(bench.held("modern_industrialization:aluminum_bolt"), 0);
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_bolt_rows_are_the_jars_rows() {
        // Slice 14. Jar 2.5.12 registers 10
        // materials/<mat>/macerator/bolt.json files (eu 2, one
        // <mat>_bolt in, two <mat>_tiny_dust certain out); durations per
        // material as listed. Each bolt's tiny dust is registered in
        // this slice, so no row outputs an unregistered item.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("bronze", 100),
            ("copper", 100),
            ("gold", 100),
            ("invar", 200),
            ("iron", 200),
            ("stainless_steel", 400),
            ("steel", 200),
            ("tin", 100),
            ("titanium", 400),
        ];
        assert_eq!(rows.len(), 10, "the jar's 10 bolt materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_bolt_to_{mat}_tiny_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_bolt"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_tiny_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 2, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
    }

    #[test]
    fn an_aluminum_rod_makes_four_aluminum_tiny_dust_for_exactly_400_eu() {
        // Slice 15. materials/aluminum/macerator/rod.json: eu 2 x 200
        // ticks = 400 EU, one aluminum_rod to four aluminum_tiny_dust
        // certain. At the LV tier's 8 EU/t that is 50 ticks.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_rod", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_tiny_dust"), 4);
        assert_eq!(bench.held("modern_industrialization:aluminum_rod"), 0);
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_rod_rows_are_the_jars_rows() {
        // Slice 15. Jar 2.5.12 registers 16 plain
        // materials/<mat>/macerator/rod.json files (eu 2, one
        // c:rods/<mat> rod in, four <mat>_tiny_dust certain out);
        // durations per material as listed. Each rod's tiny dust is
        // registered in this slice (the six new ones with their rods),
        // so no row outputs an unregistered item. The jar's
        // *_fuel_rod / cadmium_control_rod items are not macerator
        // inputs and stay out: no carried row may name them.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("bronze", 100),
            ("cadmium", 100),
            ("copper", 100),
            ("gold", 100),
            ("he_mox", 800),
            ("he_uranium", 800),
            ("invar", 200),
            ("iron", 200),
            ("le_mox", 800),
            ("le_uranium", 800),
            ("stainless_steel", 400),
            ("steel", 200),
            ("tin", 100),
            ("titanium", 400),
            ("uranium", 200),
        ];
        assert_eq!(rows.len(), 16, "the jar's 16 plain rod materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_rod_to_{mat}_tiny_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_rod"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_tiny_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 4, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        for row in RECIPES.iter() {
            for input in row.inputs {
                assert!(
                    !input.item.contains("_fuel_rod") && !input.item.contains("_control_rod"),
                    "{}: fuel/control rods stay out of the macerator table (input {})",
                    row.id,
                    input.item
                );
            }
            assert!(
                !row.id.contains("_fuel_rod") && !row.id.contains("_control_rod"),
                "{}: fuel/control rods stay out of the macerator table",
                row.id
            );
        }
    }

    #[test]
    fn an_aluminum_wire_makes_four_aluminum_tiny_dust_for_exactly_400_eu() {
        // Slice 17. materials/aluminum/macerator/wire.json: eu 2 x 200
        // ticks = 400 EU, one aluminum_wire to four aluminum_tiny_dust
        // certain. At the LV tier's 8 EU/t that is 50 ticks.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_wire", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_tiny_dust"), 4);
        assert_eq!(bench.held("modern_industrialization:aluminum_wire"), 0);
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_wire_rows_are_the_jars_rows() {
        // Slice 17. Jar 2.5.12 registers 10 plain
        // materials/<mat>/macerator/wire.json files (eu 2, one
        // <mat>_wire in, four <mat>_tiny_dust certain out);
        // durations per material as listed. Each wire's tiny dust is
        // registered in this slice (the seven new ones with their
        // wires), so no row outputs an unregistered item. The jar's
        // *_me_wire / *_fine_wire items have no macerator row and
        // stay out: no carried row may name them.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("annealed_copper", 100),
            ("copper", 100),
            ("cupronickel", 100),
            ("electrum", 100),
            ("kanthal", 400),
            ("platinum", 200),
            ("silver", 100),
            ("superconductor", 400),
            ("tin", 100),
        ];
        assert_eq!(rows.len(), 10, "the jar's 10 plain wire materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_wire_to_{mat}_tiny_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_wire"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_tiny_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 4, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        for row in RECIPES.iter() {
            for input in row.inputs {
                assert!(
                    !input.item.contains("_me_wire")
                        && !input.item.contains(":me_wire")
                        && !input.item.contains("_fine_wire"),
                    "{}: me/fine wires stay out of the macerator table (input {})",
                    row.id,
                    input.item
                );
            }
            assert!(
                !row.id.contains("_me_wire") && !row.id.contains("_fine_wire"),
                "{}: me/fine wires stay out of the macerator table",
                row.id
            );
        }
    }

    #[test]
    fn an_aluminum_ring_makes_four_aluminum_tiny_dust_for_exactly_400_eu() {
        // Slice 18. materials/aluminum/macerator/ring.json: eu 2 x 200
        // ticks = 400 EU, one aluminum_ring to four aluminum_tiny_dust
        // certain. At the LV tier's 8 EU/t that is 50 ticks.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_ring", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_tiny_dust"), 4);
        assert_eq!(bench.held("modern_industrialization:aluminum_ring"), 0);
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_ring_rows_are_the_jars_rows() {
        // Slice 18. Jar 2.5.12 registers 10 plain
        // materials/<mat>/macerator/ring.json files (eu 2, one
        // <mat>_ring in, four <mat>_tiny_dust certain out);
        // durations per material as listed. Every output tiny dust
        // was already registered from slice 14's bolt set, so no new
        // tiny dust lands with this slice and no row outputs an
        // unregistered item. The jar has no other ring-like item id.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("bronze", 100),
            ("copper", 100),
            ("gold", 100),
            ("invar", 200),
            ("iron", 200),
            ("stainless_steel", 400),
            ("steel", 200),
            ("tin", 100),
            ("titanium", 400),
        ];
        assert_eq!(rows.len(), 10, "the jar's 10 plain ring materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_ring_to_{mat}_tiny_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_ring"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_tiny_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 4, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
    }

    #[test]
    fn an_aluminum_nugget_makes_one_aluminum_tiny_dust_for_exactly_400_eu() {
        // Slice 19. materials/aluminum/macerator/nugget.json: eu 2 x 200
        // ticks = 400 EU, one c:nuggets/aluminum nugget to one
        // aluminum_tiny_dust certain. At the LV tier's 8 EU/t that is
        // 50 ticks, so 10,000 FE reads 6,000 FE in the 60-tick wait.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_nugget", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_tiny_dust"), 1);
        assert_eq!(bench.held("modern_industrialization:aluminum_nugget"), 0);
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_nugget_rows_are_the_jars_rows() {
        // Slice 19. Jar 2.5.12 registers 34
        // materials/<mat>/macerator/nugget.json files (eu 2, one
        // c:nuggets/<mat> in, one <mat>_tiny_dust certain out).
        // The jar's c:nuggets/<mat> tag names the MI <mat>_nugget alone
        // for 32 materials; iron and gold have no MI nugget item and no
        // jar nugget tag, so their rows take the vanilla nuggets. The
        // 12 tiny-dust outputs not yet registered (antimony,
        // battery_alloy, beryllium, chromium, iridium, lead, nickel,
        // plutonium, silicon, tungsten, uranium_235, uranium_238) land
        // with this slice, so no carried row outputs an unregistered
        // item.
        let rows: &[(&str, i32, &str)] = &[
            ("aluminum", 200, "modern_industrialization:aluminum_nugget"),
            (
                "annealed_copper",
                100,
                "modern_industrialization:annealed_copper_nugget",
            ),
            ("antimony", 100, "modern_industrialization:antimony_nugget"),
            (
                "battery_alloy",
                100,
                "modern_industrialization:battery_alloy_nugget",
            ),
            (
                "beryllium",
                400,
                "modern_industrialization:beryllium_nugget",
            ),
            ("bronze", 100, "modern_industrialization:bronze_nugget"),
            ("chromium", 200, "modern_industrialization:chromium_nugget"),
            ("copper", 100, "modern_industrialization:copper_nugget"),
            (
                "cupronickel",
                100,
                "modern_industrialization:cupronickel_nugget",
            ),
            ("electrum", 100, "modern_industrialization:electrum_nugget"),
            ("gold", 100, "minecraft:gold_nugget"),
            ("he_mox", 800, "modern_industrialization:he_mox_nugget"),
            (
                "he_uranium",
                800,
                "modern_industrialization:he_uranium_nugget",
            ),
            ("invar", 200, "modern_industrialization:invar_nugget"),
            ("iridium", 800, "modern_industrialization:iridium_nugget"),
            ("iron", 200, "minecraft:iron_nugget"),
            ("kanthal", 400, "modern_industrialization:kanthal_nugget"),
            ("le_mox", 800, "modern_industrialization:le_mox_nugget"),
            (
                "le_uranium",
                800,
                "modern_industrialization:le_uranium_nugget",
            ),
            ("lead", 200, "modern_industrialization:lead_nugget"),
            ("nickel", 200, "modern_industrialization:nickel_nugget"),
            ("platinum", 200, "modern_industrialization:platinum_nugget"),
            (
                "plutonium",
                800,
                "modern_industrialization:plutonium_nugget",
            ),
            ("silicon", 100, "modern_industrialization:silicon_nugget"),
            ("silver", 100, "modern_industrialization:silver_nugget"),
            (
                "stainless_steel",
                400,
                "modern_industrialization:stainless_steel_nugget",
            ),
            ("steel", 200, "modern_industrialization:steel_nugget"),
            (
                "superconductor",
                400,
                "modern_industrialization:superconductor_nugget",
            ),
            ("tin", 100, "modern_industrialization:tin_nugget"),
            ("titanium", 400, "modern_industrialization:titanium_nugget"),
            ("tungsten", 800, "modern_industrialization:tungsten_nugget"),
            ("uranium", 200, "modern_industrialization:uranium_nugget"),
            (
                "uranium_235",
                800,
                "modern_industrialization:uranium_235_nugget",
            ),
            (
                "uranium_238",
                100,
                "modern_industrialization:uranium_238_nugget",
            ),
        ];
        assert_eq!(rows.len(), 34, "the jar's 34 nugget materials");
        for &(mat, duration, input) in rows {
            let id = format!("modern_industrialization:{mat}_nugget_to_{mat}_tiny_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(row.inputs[0].item, input, "{id}: its input item");
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_tiny_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 1, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        // The jar registers no MI iron/gold nugget: no carried row may
        // name one as an input or in its id beyond the vanilla rows above.
        for row in RECIPES.iter() {
            for input in row.inputs {
                assert!(
                    input.item != "modern_industrialization:iron_nugget"
                        && input.item != "modern_industrialization:gold_nugget",
                    "{}: MI iron/gold nuggets stay out (input {})",
                    row.id,
                    input.item
                );
            }
        }
    }

    #[test]
    fn an_aluminum_curved_plate_makes_one_aluminum_dust_for_exactly_400_eu() {
        // Slice 20. materials/aluminum/macerator/curved_plate.json: eu 2 x
        // 200 ticks = 400 EU, one aluminum_curved_plate to one
        // aluminum_dust certain. At the LV tier's 8 EU/t that is 50 ticks,
        // so 10,000 FE reads 6,000 FE in the 60-tick wait.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_curved_plate", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_dust"), 1);
        assert_eq!(
            bench.held("modern_industrialization:aluminum_curved_plate"),
            0
        );
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_curved_plate_rows_are_the_jars_rows() {
        // Slice 20. Jar 2.5.12 registers 10
        // materials/<mat>/macerator/curved_plate.json files (eu 2, one
        // <mat>_curved_plate in, one <mat>_dust certain out, no chance
        // output). Every dust output already exists in this port
        // (slice 9), so no carried row outputs an unregistered item.
        // The jar's 11th curved-plate item, blastproof_alloy_curved_plate,
        // has an item model/texture/lang key but NO macerator row and no
        // blastproof_alloy_dust, so it stays out (the slice-11/12
        // pattern for row-less items) and no row names it.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("battery_alloy", 100),
            ("bronze", 100),
            ("copper", 100),
            ("gold", 100),
            ("iridium", 800),
            ("stainless_steel", 400),
            ("steel", 200),
            ("tin", 100),
            ("titanium", 400),
        ];
        assert_eq!(rows.len(), 10, "the jar's 10 curved-plate materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_curved_plate_to_{mat}_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_curved_plate"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 1, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        for row in RECIPES.iter() {
            for input in row.inputs {
                assert!(
                    input.item != "modern_industrialization:blastproof_alloy_curved_plate",
                    "{}: blastproof_alloy_curved_plate has no jar macerator row (input {})",
                    row.id,
                    input.item
                );
            }
        }
    }

    #[test]
    fn an_aluminum_large_plate_makes_four_aluminum_dust_for_exactly_400_eu() {
        // Slice 21. materials/aluminum/macerator/large_plate.json: eu 2 x
        // 200 ticks = 400 EU, one aluminum_large_plate to four
        // aluminum_dust certain. At the LV tier's 8 EU/t that is 50 ticks,
        // so 10,000 FE reads 6,000 FE in the 60-tick wait.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_large_plate", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_dust"), 4);
        assert_eq!(
            bench.held("modern_industrialization:aluminum_large_plate"),
            0
        );
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_large_plate_rows_are_the_jars_rows() {
        // Slice 21. Jar 2.5.12 registers 9
        // materials/<mat>/macerator/large_plate.json files (eu 2, one
        // <mat>_large_plate in, four <mat>_dust certain out, no chance
        // output). Every dust output already exists in this port
        // (carbon_dust slice 12, the rest slices 6/9), so no carried row
        // outputs an unregistered item. The jar's other two large-plate
        // items, blastproof_alloy_large_plate and nuclear_alloy_large_plate,
        // have item model/texture/lang keys but NO macerator row, so they
        // stay out and no row names them.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("carbon", 100),
            ("diamond", 800),
            ("invar", 200),
            ("iron", 200),
            ("stainless_steel", 400),
            ("steel", 200),
            ("titanium", 400),
            ("tungsten", 800),
        ];
        assert_eq!(rows.len(), 9, "the jar's 9 large-plate materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_large_plate_to_{mat}_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_large_plate"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one certain output entry");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].amount, 4, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        for row in RECIPES.iter() {
            for input in row.inputs {
                assert!(
                    input.item != "modern_industrialization:blastproof_alloy_large_plate"
                        && input.item != "modern_industrialization:nuclear_alloy_large_plate",
                    "{}: blastproof/nuclear_alloy large plates have no jar macerator row (input {})",
                    row.id,
                    input.item
                );
            }
        }
    }

    #[test]
    fn an_aluminum_drill_head_makes_sixty_seven_tiny_dust_for_exactly_400_eu() {
        // Slice 22. materials/aluminum/macerator/drill_head.json: eu 2 x
        // 200 ticks = 400 EU, one aluminum_drill_head to 64 + 3 = 67
        // aluminum_tiny_dust certain (the jar declares two output entries,
        // 64 and 3, of the same item). At the LV tier's 8 EU/t that is 50
        // ticks, so 10,000 FE reads 6,000 FE in the 60-tick wait.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_drill_head", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_tiny_dust"), 67);
        assert_eq!(
            bench.held("modern_industrialization:aluminum_drill_head"),
            0
        );
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_drill_head_rows_are_the_jars_rows() {
        // Slice 22. Jar 2.5.12 registers 7
        // materials/<mat>/macerator/drill_head.json files (eu 2, one
        // <mat>_drill_head in, two certain output entries of the same
        // <mat>_tiny_dust: 64 and 3, totalling 67; no chance output).
        // Every tiny-dust output already exists in this port (slice 14's
        // bolt set), so no carried row outputs an unregistered item.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("bronze", 100),
            ("copper", 100),
            ("gold", 100),
            ("stainless_steel", 400),
            ("steel", 200),
            ("titanium", 400),
        ];
        assert_eq!(rows.len(), 7, "the jar's 7 drill-head materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_drill_head_to_{mat}_tiny_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_drill_head"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 2, "{id}: the jar's two output entries");
            assert_eq!(row.outputs[0].amount, 64, "{id}: the jar's first amount");
            assert_eq!(row.outputs[1].amount, 3, "{id}: the jar's second amount");
            assert_eq!(
                row.outputs[0].amount + row.outputs[1].amount,
                67,
                "{id}: 64 + 3 tiny dust"
            );
            for output in row.outputs.iter() {
                assert_eq!(
                    output.item,
                    format!("modern_industrialization:{mat}_tiny_dust"),
                    "{id}: its output item"
                );
                assert_eq!(output.permille, PROBABILITY_SCALE, "{id}: certain");
            }
        }
    }
    #[test]
    fn an_aluminum_blade_makes_five_tiny_dust_for_exactly_400_eu() {
        // Slice 23. materials/aluminum/macerator/blade.json: eu 2 x
        // 200 ticks = 400 EU, one aluminum_blade to 5 aluminum_tiny_dust
        // certain (one output entry). At the LV tier's 8 EU/t that is 50
        // ticks, so 10,000 FE reads 6,000 FE in the 60-tick wait.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_blade", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_tiny_dust"), 5);
        assert_eq!(bench.held("modern_industrialization:aluminum_blade"), 0);
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_blade_rows_are_the_jars_rows() {
        // Slice 23. Jar 2.5.12 registers 6
        // materials/<mat>/macerator/blade.json files (eu 2, one
        // <mat>_blade in, one certain output entry of 5
        // <mat>_tiny_dust; no chance output). Every tiny-dust output
        // already exists in this port (slice 14's bolt set), so no
        // carried row outputs an unregistered item. invar_rotary_blade
        // has no blade row and stays out.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("bronze", 100),
            ("copper", 100),
            ("stainless_steel", 400),
            ("tin", 100),
            ("titanium", 400),
        ];
        assert_eq!(rows.len(), 6, "the jar's 6 blade materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_blade_to_{mat}_tiny_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_blade"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one output entry");
            assert_eq!(row.outputs[0].amount, 5, "{id}: the jar's amount");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_tiny_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        assert!(
            recipe("modern_industrialization:invar_rotary_blade_to_invar_tiny_dust").is_none(),
            "invar_rotary_blade has no jar blade row"
        );
    }

    #[test]
    fn an_aluminum_rotor_makes_three_dust_for_exactly_400_eu() {
        // Slice 24. materials/aluminum/macerator/rotor.json: eu 2 x
        // 200 ticks = 400 EU, one aluminum_rotor to 3 aluminum_dust
        // certain (one output entry). At the LV tier's 8 EU/t that is 50
        // ticks, so 10,000 FE reads 6,000 FE in the 60-tick wait.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_rotor", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_dust"), 3);
        assert_eq!(bench.held("modern_industrialization:aluminum_rotor"), 0);
        assert_eq!(machine.energy, 10_000 - 400 * FE_PER_EU, "400 EU = 4000 FE");
    }

    #[test]
    fn the_rotor_rows_are_the_jars_rows() {
        // Slice 24. Jar 2.5.12 registers 6
        // materials/<mat>/macerator/rotor.json files (eu 2, one
        // <mat>_rotor in, one certain output entry of 3 <mat>_dust;
        // no chance output). Every dust output already exists in
        // this port (slice 9), so no carried row outputs an
        // unregistered item.
        let rows: &[(&str, i32)] = &[
            ("aluminum", 200),
            ("bronze", 100),
            ("copper", 100),
            ("stainless_steel", 400),
            ("tin", 100),
            ("titanium", 400),
        ];
        assert_eq!(rows.len(), 6, "the jar's 6 rotor materials");
        for &(mat, duration) in rows {
            let id = format!("modern_industrialization:{mat}_rotor_to_{mat}_dust");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, duration, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(
                row.inputs[0].item,
                format!("modern_industrialization:{mat}_rotor"),
                "{id}: its input item"
            );
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one output entry");
            assert_eq!(row.outputs[0].amount, 3, "{id}: the jar's amount");
            assert_eq!(
                row.outputs[0].item,
                format!("modern_industrialization:{mat}_dust"),
                "{id}: its output item"
            );
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
    }

    #[test]
    fn an_ink_sac_makes_one_black_dye_for_exactly_200_eu() {
        // Slice 25. vanilla_recipes/mixer/dye/black_dye2.json: eu 2 x
        // 100 ticks = 200 EU, one ink_sac to 1 black_dye certain.
        // At the LV tier's 8 EU/t that is 25 ticks, so 10,000 FE
        // reads 8,000 FE in the 60-tick wait.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:ink_sac", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("minecraft:black_dye"), 1);
        assert_eq!(bench.held("minecraft:ink_sac"), 0);
        assert_eq!(machine.energy, 10_000 - 200 * FE_PER_EU, "200 EU = 2000 FE");
    }

    #[test]
    fn the_dye_rows_are_the_jars_rows() {
        // Slice 25. Jar 2.5.12 registers 21 macerator-type files
        // under vanilla_recipes/mixer/dye/ (eu 2, 100 ticks, one
        // vanilla item in, one certain output entry; lilac, peony,
        // rose_bush and sunflower make 2). Every input and output
        // is a vanilla item, so no new item needs registering.
        // The 13 mixer-type dye files (including black_dye.json:
        // coal dust plus a 50 mB water fluid input) are a
        // different machine family and are not carried here.
        let rows: &[(&str, &str, u32)] = &[
            ("ink_sac_to_black_dye", "minecraft:ink_sac", 1),
            ("wither_rose_to_black_dye", "minecraft:wither_rose", 1),
            ("cornflower_to_blue_dye", "minecraft:cornflower", 1),
            ("cocoa_beans_to_brown_dye", "minecraft:cocoa_beans", 1),
            ("blue_orchid_to_light_blue_dye", "minecraft:blue_orchid", 1),
            ("azure_bluet_to_light_gray_dye", "minecraft:azure_bluet", 1),
            ("oxeye_daisy_to_light_gray_dye", "minecraft:oxeye_daisy", 1),
            ("white_tulip_to_light_gray_dye", "minecraft:white_tulip", 1),
            ("allium_to_magenta_dye", "minecraft:allium", 1),
            ("lilac_to_magenta_dye", "minecraft:lilac", 2),
            ("orange_tulip_to_orange_dye", "minecraft:orange_tulip", 1),
            ("peony_to_pink_dye", "minecraft:peony", 2),
            ("pink_tulip_to_pink_dye", "minecraft:pink_tulip", 1),
            ("beetroot_to_red_dye", "minecraft:beetroot", 1),
            ("poppy_to_red_dye", "minecraft:poppy", 1),
            ("rose_bush_to_red_dye", "minecraft:rose_bush", 2),
            ("red_tulip_to_red_dye", "minecraft:red_tulip", 1),
            ("bone_meal_to_white_dye", "minecraft:bone_meal", 1),
            (
                "lily_of_the_valley_to_white_dye",
                "minecraft:lily_of_the_valley",
                1,
            ),
            ("sunflower_to_yellow_dye", "minecraft:sunflower", 2),
            ("dandelion_to_yellow_dye", "minecraft:dandelion", 1),
        ];
        assert_eq!(rows.len(), 21, "the jar's 21 macerator dye files");
        for &(suffix, input, amount) in rows {
            let id = format!("modern_industrialization:{suffix}");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, 100, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(row.inputs[0].item, input, "{id}: its input item");
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one output entry");
            assert_eq!(row.outputs[0].amount, amount, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
    }

    #[test]
    fn a_coke_makes_one_coke_dust_for_exactly_200_eu() {
        // Slice 26. materials/coke/macerator/gem.json: eu 2 x 100
        // ticks = 200 EU, one coke to 1 coke_dust certain, no chance
        // output. At the LV tier's 8 EU/t that is 25 ticks, so
        // 10,000 FE reads 8,000 FE in the 60-tick wait.
        let mut machine = Macerator::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:coke", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:coke_dust"), 1);
        assert_eq!(bench.held("modern_industrialization:coke"), 0);
        assert_eq!(machine.energy, 10_000 - 200 * FE_PER_EU, "200 EU = 2000 FE");
    }

    #[test]
    fn the_remnant_rows_are_the_jars_rows() {
        // Slice 26. The jar's 6 remaining non-compat macerator files,
        // each eu 2 x 100 ticks, one input, one certain output entry:
        // materials/coke/macerator/gem.json (1 coke -> 1 coke_dust),
        // materials/lignite_coal/macerator/gem.json (1 lignite_coal ->
        // 1 lignite_coal_dust), materials/macerator/
        // brick_dust_from_terracotta.json (#minecraft:terracotta ->
        // 4 brick_dust), materials/macerator/wood_pulp.json
        // (#minecraft:logs -> 12 wood_pulp), vanilla_recipes/
        // macerator/blue_dye1.json (#c:dusts/lapis -> 1 blue_dye) and
        // vanilla_recipes/macerator/strings.json (#minecraft:wool ->
        // 4 string). The minecraft tag memberships are the 26.3
        // prepared tags resolved (logs through its sub-tags); the
        // c:dusts/lapis tag names this port's lapis_dust alone, as
        // the jar's tag does. The 16 compat files stay out.
        let direct: &[(&str, &str, &str, u32)] = &[
            (
                "coke_to_coke_dust",
                "modern_industrialization:coke",
                "modern_industrialization:coke_dust",
                1,
            ),
            (
                "lignite_coal_to_lignite_coal_dust",
                "modern_industrialization:lignite_coal",
                "modern_industrialization:lignite_coal_dust",
                1,
            ),
            (
                "lapis_dust_to_blue_dye",
                "modern_industrialization:lapis_dust",
                "minecraft:blue_dye",
                1,
            ),
        ];
        for &(suffix, input, output, amount) in direct {
            let id = format!("modern_industrialization:{suffix}");
            let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, 100, "{id}: the jar's duration");
            assert_eq!(row.inputs.len(), 1, "{id}");
            assert_eq!(row.inputs[0].item, input, "{id}: its input item");
            assert_eq!(row.inputs[0].amount, 1, "{id}");
            assert_eq!(row.outputs.len(), 1, "{id}: one output entry");
            assert_eq!(row.outputs[0].item, output, "{id}: its output item");
            assert_eq!(row.outputs[0].amount, amount, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
        // (base id suffix, output item, amount, tag members in
        // generator order). The generator names the base row with the
        // suffix and each later variant `<suffix>_from_<item>`.
        let tagged: &[(&str, &str, u32, &[&str])] = &[
            (
                "terracotta_to_brick_dust",
                "modern_industrialization:brick_dust",
                4,
                &[
                    "minecraft:terracotta",
                    "minecraft:white_terracotta",
                    "minecraft:orange_terracotta",
                    "minecraft:magenta_terracotta",
                    "minecraft:light_blue_terracotta",
                    "minecraft:yellow_terracotta",
                    "minecraft:lime_terracotta",
                    "minecraft:pink_terracotta",
                    "minecraft:gray_terracotta",
                    "minecraft:light_gray_terracotta",
                    "minecraft:cyan_terracotta",
                    "minecraft:purple_terracotta",
                    "minecraft:blue_terracotta",
                    "minecraft:brown_terracotta",
                    "minecraft:green_terracotta",
                    "minecraft:red_terracotta",
                    "minecraft:black_terracotta",
                ],
            ),
            (
                "oak_log_to_wood_pulp",
                "modern_industrialization:wood_pulp",
                12,
                &[
                    "minecraft:oak_log",
                    "minecraft:dark_oak_log",
                    "minecraft:dark_oak_wood",
                    "minecraft:stripped_dark_oak_log",
                    "minecraft:stripped_dark_oak_wood",
                    "minecraft:pale_oak_log",
                    "minecraft:pale_oak_wood",
                    "minecraft:stripped_pale_oak_log",
                    "minecraft:stripped_pale_oak_wood",
                    "minecraft:oak_wood",
                    "minecraft:stripped_oak_log",
                    "minecraft:stripped_oak_wood",
                    "minecraft:acacia_log",
                    "minecraft:acacia_wood",
                    "minecraft:stripped_acacia_log",
                    "minecraft:stripped_acacia_wood",
                    "minecraft:birch_log",
                    "minecraft:birch_wood",
                    "minecraft:stripped_birch_log",
                    "minecraft:stripped_birch_wood",
                    "minecraft:jungle_log",
                    "minecraft:jungle_wood",
                    "minecraft:stripped_jungle_log",
                    "minecraft:stripped_jungle_wood",
                    "minecraft:spruce_log",
                    "minecraft:spruce_wood",
                    "minecraft:stripped_spruce_log",
                    "minecraft:stripped_spruce_wood",
                    "minecraft:mangrove_log",
                    "minecraft:mangrove_wood",
                    "minecraft:stripped_mangrove_log",
                    "minecraft:stripped_mangrove_wood",
                    "minecraft:cherry_log",
                    "minecraft:cherry_wood",
                    "minecraft:stripped_cherry_log",
                    "minecraft:stripped_cherry_wood",
                    "minecraft:poplar_log",
                    "minecraft:poplar_wood",
                    "minecraft:stripped_poplar_log",
                    "minecraft:stripped_poplar_wood",
                    "minecraft:crimson_stem",
                    "minecraft:stripped_crimson_stem",
                    "minecraft:crimson_hyphae",
                    "minecraft:stripped_crimson_hyphae",
                    "minecraft:warped_stem",
                    "minecraft:stripped_warped_stem",
                    "minecraft:warped_hyphae",
                    "minecraft:stripped_warped_hyphae",
                ],
            ),
            (
                "white_wool_to_string",
                "minecraft:string",
                4,
                &[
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
                ],
            ),
        ];
        let tag_counts: Vec<usize> = tagged
            .iter()
            .map(|(_, _, _, members)| members.len())
            .collect();
        assert_eq!(tag_counts, vec![17, 48, 16], "the 26.3 prepared tag sizes");
        for &(suffix, output, amount, members) in tagged {
            for (position, input) in members.iter().enumerate() {
                let id = if position == 0 {
                    format!("modern_industrialization:{suffix}")
                } else {
                    format!(
                        "modern_industrialization:{suffix}_from_{}",
                        input.split(':').nth(1).expect("a namespaced item id")
                    )
                };
                let row = recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
                assert_eq!(row.eu, 2, "{id}: the jar's eu");
                assert_eq!(row.duration, 100, "{id}: the jar's duration");
                assert_eq!(row.inputs.len(), 1, "{id}");
                assert_eq!(row.inputs[0].item, *input, "{id}: its input item");
                assert_eq!(row.inputs[0].amount, 1, "{id}");
                assert_eq!(row.outputs.len(), 1, "{id}: one output entry");
                assert_eq!(row.outputs[0].item, output, "{id}: its output item");
                assert_eq!(row.outputs[0].amount, amount, "{id}: the jar's amount");
                assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
            }
        }
    }

    /// The mixer's fluid tanks under test: one fluid holding some millibuckets
    /// in the input tanks, as the block entity's saved `fluids` list lays them
    /// out.
    struct TankBench {
        fluid: &'static str,
        amount: u32,
    }

    impl TankBench {
        fn new(fluid: &'static str, amount: u32) -> Self {
            Self { fluid, amount }
        }
    }

    impl Fluids for TankBench {
        fn count(&self, fluid: &str) -> u32 {
            if self.fluid == fluid { self.amount } else { 0 }
        }

        fn take(&mut self, fluid: &str, amount: u32) -> u32 {
            if self.fluid != fluid {
                return 0;
            }
            let taken = self.amount.min(amount);
            self.amount -= taken;
            taken
        }
    }

    #[test]
    fn green_and_blue_dye_make_two_cyan_dye_for_exactly_200_eu() {
        // Slice 27. vanilla_recipes/mixer/dye/cyan_dye.json: eu 2 x
        // 100 ticks = 200 EU, one green_dye and one blue_dye to 2
        // cyan_dye certain, no fluid. At the LV tier's 8 EU/t that is
        // 25 ticks, so 10,000 FE reads 8,000 FE in the 60-tick wait.
        let mut machine = Mixer::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("minecraft:green_dye", 1), ("minecraft:blue_dye", 1)]);
        let mut tanks = TankBench::new("minecraft:water", 0);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine
                .tick(&mut bench, &mut tanks, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("minecraft:cyan_dye"), 2);
        assert_eq!(bench.held("minecraft:green_dye"), 0);
        assert_eq!(bench.held("minecraft:blue_dye"), 0);
        assert_eq!(machine.energy, 10_000 - 200 * FE_PER_EU, "200 EU = 2000 FE");
    }

    #[test]
    fn three_dyes_make_three_magenta_dye_for_exactly_200_eu() {
        // Slice 27. vanilla_recipes/mixer/dye/magenta_dye5.json: eu 2
        // x 100 ticks = 200 EU, one blue_dye, one red_dye and one
        // pink_dye to 3 magenta_dye certain. (The dye4 row's blue,
        // two red and white inputs also satisfy the earlier
        // light_blue_dye2 row's blue and white, so dye5 is the
        // three-input row this bench can isolate: no earlier row's
        // inputs are a subset of it.) Every entry is taken from the
        // input slots at the start, as upstream's `takeItemInputs`
        // takes across stacks.
        let mut machine = Mixer::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[
            ("minecraft:blue_dye", 1),
            ("minecraft:red_dye", 1),
            ("minecraft:pink_dye", 1),
        ]);
        let mut tanks = TankBench::new("minecraft:water", 0);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine
                .tick(&mut bench, &mut tanks, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("minecraft:magenta_dye"), 3);
        assert_eq!(bench.held("minecraft:blue_dye"), 0);
        assert_eq!(bench.held("minecraft:red_dye"), 0);
        assert_eq!(bench.held("minecraft:pink_dye"), 0);
        assert_eq!(machine.energy, 10_000 - 200 * FE_PER_EU, "200 EU = 2000 FE");
    }

    #[test]
    fn coal_dust_and_water_make_one_black_dye_for_exactly_200_eu() {
        // Slice 27. vanilla_recipes/mixer/dye/black_dye.json: eu 2 x
        // 100 ticks = 200 EU, one coal_dust and 50 mB of water to 1
        // black_dye certain. Both inputs are taken when the run
        // starts, so the water reads 0 after the run.
        let mut machine = Mixer::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:coal_dust", 1)]);
        let mut tanks = TankBench::new("minecraft:water", 50);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine
                .tick(&mut bench, &mut tanks, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(25), "200 EU at the LV tier's 8 EU/t");
        assert_eq!(bench.out("minecraft:black_dye"), 1);
        assert_eq!(bench.held("modern_industrialization:coal_dust"), 0);
        assert_eq!(tanks.amount, 0, "the 50 mB of water is taken at the start");
        assert_eq!(machine.energy, 10_000 - 200 * FE_PER_EU, "200 EU = 2000 FE");
    }

    #[test]
    fn coal_dust_without_water_makes_nothing() {
        // The fluid gate: black_dye's row needs its 50 mB of water in
        // an input tank before a run may start (`canStartRecipe`
        // covers the fluid inputs too), so a dry mixer holds its coal
        // dust and its FE.
        let mut machine = Mixer::default();
        machine.insert_fe(10_000);
        let mut bench = Bench::new(&[("modern_industrialization:coal_dust", 1)]);
        let mut tanks = TankBench::new("minecraft:water", 0);
        for _ in 0..60 {
            assert_eq!(
                machine.tick(&mut bench, &mut tanks, &mut always).crafted,
                None
            );
        }
        assert_eq!(bench.out("minecraft:black_dye"), 0);
        assert_eq!(bench.held("modern_industrialization:coal_dust"), 1);
        assert_eq!(machine.energy, 10_000);
    }

    #[test]
    fn the_mixer_rows_are_the_jars_rows() {
        // Slice 27. Jar 2.5.12 registers 13 mixer-type files under
        // vanilla_recipes/mixer/dye/ (eu 2, 100 ticks each): twelve
        // mix two or three vanilla dyes into one certain output
        // entry, and black_dye.json alone adds a 50 mB water fluid
        // input to one coal_dust. Every input and output is vanilla
        // except that coal_dust, already registered here.
        type Row = (
            &'static str,
            &'static [(&'static str, u32)],
            Option<u32>,
            &'static str,
            u32,
        );
        let rows: &[Row] = &[
            (
                "coal_dust_and_water_to_black_dye",
                &[("modern_industrialization:coal_dust", 1)],
                Some(50),
                "minecraft:black_dye",
                1,
            ),
            (
                "green_and_blue_dye_to_cyan_dye",
                &[("minecraft:green_dye", 1), ("minecraft:blue_dye", 1)],
                None,
                "minecraft:cyan_dye",
                2,
            ),
            (
                "black_and_white_dye_to_gray_dye",
                &[("minecraft:black_dye", 1), ("minecraft:white_dye", 1)],
                None,
                "minecraft:gray_dye",
                2,
            ),
            (
                "blue_and_white_dye_to_light_blue_dye",
                &[("minecraft:blue_dye", 1), ("minecraft:white_dye", 1)],
                None,
                "minecraft:light_blue_dye",
                2,
            ),
            (
                "gray_and_white_dye_to_light_gray_dye",
                &[("minecraft:gray_dye", 1), ("minecraft:white_dye", 1)],
                None,
                "minecraft:light_gray_dye",
                2,
            ),
            (
                "black_and_two_white_dye_to_light_gray_dye",
                &[("minecraft:black_dye", 1), ("minecraft:white_dye", 2)],
                None,
                "minecraft:light_gray_dye",
                3,
            ),
            (
                "green_and_white_dye_to_lime_dye",
                &[("minecraft:green_dye", 1), ("minecraft:white_dye", 1)],
                None,
                "minecraft:lime_dye",
                2,
            ),
            (
                "purple_and_pink_dye_to_magenta_dye",
                &[("minecraft:purple_dye", 1), ("minecraft:pink_dye", 1)],
                None,
                "minecraft:magenta_dye",
                2,
            ),
            (
                "blue_two_red_and_white_dye_to_magenta_dye",
                &[
                    ("minecraft:blue_dye", 1),
                    ("minecraft:red_dye", 2),
                    ("minecraft:white_dye", 1),
                ],
                None,
                "minecraft:magenta_dye",
                4,
            ),
            (
                "blue_red_and_pink_dye_to_magenta_dye",
                &[
                    ("minecraft:blue_dye", 1),
                    ("minecraft:red_dye", 1),
                    ("minecraft:pink_dye", 1),
                ],
                None,
                "minecraft:magenta_dye",
                3,
            ),
            (
                "yellow_and_red_dye_to_orange_dye",
                &[("minecraft:yellow_dye", 1), ("minecraft:red_dye", 1)],
                None,
                "minecraft:orange_dye",
                2,
            ),
            (
                "red_and_white_dye_to_pink_dye",
                &[("minecraft:red_dye", 1), ("minecraft:white_dye", 1)],
                None,
                "minecraft:pink_dye",
                2,
            ),
            (
                "red_and_blue_dye_to_purple_dye",
                &[("minecraft:red_dye", 1), ("minecraft:blue_dye", 1)],
                None,
                "minecraft:purple_dye",
                2,
            ),
        ];
        assert_eq!(rows.len(), 13, "the jar's 13 mixer dye files");
        assert_eq!(MIXER_RECIPES.len(), 13, "every mixer dye file is carried");
        for &(suffix, inputs, water, output, amount) in rows {
            let id = format!("modern_industrialization:{suffix}");
            let row = mixer_recipe(&id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, 2, "{id}: the jar's eu");
            assert_eq!(row.duration, 100, "{id}: the jar's duration");
            let carried: Vec<(&str, u32)> = row
                .inputs
                .iter()
                .map(|input| (input.item, input.amount))
                .collect();
            assert_eq!(carried.as_slice(), inputs, "{id}: its item inputs");
            match (row.fluid_input, water) {
                (Some(fluid), Some(mb)) => {
                    assert_eq!(fluid.fluid, "minecraft:water", "{id}: its fluid input");
                    assert_eq!(fluid.amount, mb, "{id}: its fluid amount");
                }
                (None, None) => {}
                _ => panic!("{id}: fluid input mismatch"),
            }
            assert_eq!(row.outputs.len(), 1, "{id}: one output entry");
            assert_eq!(row.outputs[0].item, output, "{id}: its output item");
            assert_eq!(row.outputs[0].amount, amount, "{id}: the jar's amount");
            assert_eq!(row.outputs[0].permille, PROBABILITY_SCALE, "{id}: certain");
        }
    }

    #[test]
    fn the_steam_mixer_tiers_are_the_jars_tiers() {
        // Slice 28. `SingleBlockCraftingMachines` registers the mixer
        // (`"Mixer", "mixer", MIXER, 4, 2, 2, 2`, tiers BRONZE | STEEL |
        // ELECTRIC, ioBucketCapacity 16) and `registerMachineTiers` builds
        // the steam tiers with `steamBuckets` 2 (bronze) / 4 (steel) ahead
        // of the same fluid layout; `MachineTier.BRONZE` is (maxEu 2,
        // baseEu 2) and `STEEL` is (4, 4), so a steam run takes exactly
        // the tier's EU a tick with no overclock headroom.
        assert_eq!(BRONZE_MIXER_ID, "modern_industrialization:bronze_mixer");
        assert_eq!(STEEL_MIXER_ID, "modern_industrialization:steel_mixer");
        assert!(is_bronze_mixer(BRONZE_MIXER_ID));
        assert!(is_steel_mixer(STEEL_MIXER_ID));
        assert!(is_steam_mixer(BRONZE_MIXER_ID) && is_steam_mixer(STEEL_MIXER_ID));
        assert!(!is_steam_mixer(ELECTRIC_MIXER_ID));
        assert_eq!(STEEL_EU, 4);
        assert_eq!(SteamMixerTier::Bronze.eu(), STEAM_EU);
        assert_eq!(SteamMixerTier::Steel.eu(), STEEL_EU);
        assert_eq!(STEAM_CAPACITY_MB, 2_000);
        assert_eq!(STEAM_CAPACITY_FE, 20_000);
        assert_eq!(STEEL_STEAM_CAPACITY_MB, 4_000);
        assert_eq!(STEEL_STEAM_CAPACITY_FE, 40_000);
        assert_eq!(SteamMixerTier::Bronze.capacity_fe(), STEAM_CAPACITY_FE);
        assert_eq!(SteamMixerTier::Steel.capacity_fe(), STEEL_STEAM_CAPACITY_FE);
        assert_eq!(
            steam_mixer_tier(BRONZE_MIXER_ID),
            Some(SteamMixerTier::Bronze)
        );
        assert_eq!(
            steam_mixer_tier(STEEL_MIXER_ID),
            Some(SteamMixerTier::Steel)
        );
        assert_eq!(steam_mixer_tier(ELECTRIC_MIXER_ID), None);
    }

    #[test]
    fn a_bronze_steam_mixer_makes_two_cyan_dye_for_two_hundred_mb_of_steam() {
        // Slice 28. cyan_dye.json: eu 2 x 100 ticks = 200 EU. At the
        // bronze tier's fixed 2 EU/t that is 100 ticks and 200 mB of
        // steam (1 mB = 1 EU) off a full 2,000 mB slot: 20,000 FE in
        // reads 18,000 FE (1,800 mB) after the run.
        let mut machine = SteamMixer::new(SteamMixerTier::Bronze);
        assert_eq!(machine.insert_fe(99_999), STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("minecraft:green_dye", 1), ("minecraft:blue_dye", 1)]);
        let mut tanks = TankBench::new("minecraft:water", 0);
        let mut crafted = None;
        for tick in 1..=120 {
            if machine
                .tick(&mut bench, &mut tanks, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(100), "200 EU at the bronze tier's 2 EU/t");
        assert_eq!(bench.out("minecraft:cyan_dye"), 2);
        assert_eq!(bench.held("minecraft:green_dye"), 0);
        assert_eq!(bench.held("minecraft:blue_dye"), 0);
        assert_eq!(machine.energy, 18_000);
        assert_eq!(machine.steam_mb(), 1_800);
        assert_eq!(machine.status().steam_mb, 1_800);
    }

    #[test]
    fn a_bronze_steam_mixer_makes_one_black_dye_from_coal_dust_and_water() {
        // Slice 28. black_dye.json: one coal_dust and 50 mB of water to
        // 1 black_dye, eu 2 x 100 ticks. The water tank is slice 27's
        // saved `fluids` store; both inputs are taken at the start.
        let mut machine = SteamMixer::new(SteamMixerTier::Bronze);
        machine.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("modern_industrialization:coal_dust", 1)]);
        let mut tanks = TankBench::new("minecraft:water", 50);
        let mut crafted = None;
        for tick in 1..=120 {
            if machine
                .tick(&mut bench, &mut tanks, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(100));
        assert_eq!(bench.out("minecraft:black_dye"), 1);
        assert_eq!(bench.held("modern_industrialization:coal_dust"), 0);
        assert_eq!(tanks.amount, 0);
        assert_eq!(machine.energy, 18_000);
        assert_eq!(machine.steam_mb(), 1_800);
    }

    #[test]
    fn a_steel_steam_mixer_makes_two_cyan_dye_at_four_eu_a_tick() {
        // Slice 28. The steel tier's fixed 4 EU/t: the same 200 EU row
        // finishes in 50 ticks off a 4,000 mB (40,000 FE) slot, leaving
        // 38,000 FE (3,800 mB).
        let mut machine = SteamMixer::new(SteamMixerTier::Steel);
        assert_eq!(machine.insert_fe(99_999), STEEL_STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("minecraft:green_dye", 1), ("minecraft:blue_dye", 1)]);
        let mut tanks = TankBench::new("minecraft:water", 0);
        let mut crafted = None;
        for tick in 1..=120 {
            if machine
                .tick(&mut bench, &mut tanks, &mut always)
                .crafted
                .is_some()
            {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "200 EU at the steel tier's 4 EU/t");
        assert_eq!(bench.out("minecraft:cyan_dye"), 2);
        assert_eq!(machine.energy, 38_000);
        assert_eq!(machine.steam_mb(), 3_800);
    }

    #[test]
    fn a_steam_mixer_without_steam_or_water_starts_nothing() {
        // Slice 28. The controls: no steam burns nothing, and the fluid
        // gate holds on a steam tier too (coal dust without its 50 mB
        // of water starts no run and spends no steam).
        let mut dry = SteamMixer::new(SteamMixerTier::Bronze);
        let mut bench = Bench::new(&[("minecraft:green_dye", 1), ("minecraft:blue_dye", 1)]);
        let mut tanks = TankBench::new("minecraft:water", 0);
        for _ in 0..120 {
            assert_eq!(dry.tick(&mut bench, &mut tanks, &mut always).crafted, None);
        }
        assert_eq!(bench.out("minecraft:cyan_dye"), 0);
        assert_eq!(dry.energy, 0);

        let mut machine = SteamMixer::new(SteamMixerTier::Bronze);
        machine.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("modern_industrialization:coal_dust", 1)]);
        let mut tanks = TankBench::new("minecraft:water", 0);
        for _ in 0..120 {
            assert_eq!(
                machine.tick(&mut bench, &mut tanks, &mut always).crafted,
                None
            );
        }
        assert_eq!(bench.out("minecraft:black_dye"), 0);
        assert_eq!(bench.held("modern_industrialization:coal_dust"), 1);
        assert_eq!(machine.energy, STEAM_CAPACITY_FE);
    }

    #[test]
    fn the_compressor_tiers_are_the_jars_tiers() {
        // Slice 29. `SingleBlockCraftingMachines` registers the compressor
        // (`"Compressor", "compressor", COMPRESSOR, 1, 1, 0, 0`, tiers
        // BRONZE | STEEL | ELECTRIC): one item in, one item out, no fluid
        // slots, `steamBuckets` 2 (bronze) / 4 (steel) ahead of that
        // layout, and the electric tier built with `MachineTier.LV, 3200`
        // like the macerator's (32,000 FE, base 8 EU/t, ceiling 32 EU/t).
        assert_eq!(
            ELECTRIC_COMPRESSOR_ID,
            "modern_industrialization:electric_compressor"
        );
        assert_eq!(
            BRONZE_COMPRESSOR_ID,
            "modern_industrialization:bronze_compressor"
        );
        assert_eq!(
            STEEL_COMPRESSOR_ID,
            "modern_industrialization:steel_compressor"
        );
        assert!(is_electric_compressor(ELECTRIC_COMPRESSOR_ID));
        assert!(is_bronze_compressor(BRONZE_COMPRESSOR_ID));
        assert!(is_steel_compressor(STEEL_COMPRESSOR_ID));
        assert!(is_steam_compressor(BRONZE_COMPRESSOR_ID));
        assert!(is_steam_compressor(STEEL_COMPRESSOR_ID));
        assert!(!is_steam_compressor(ELECTRIC_COMPRESSOR_ID));
        assert!(!is_electric_compressor(BRONZE_COMPRESSOR_ID));
        assert_eq!(SteamCompressorTier::Bronze.eu(), STEAM_EU);
        assert_eq!(SteamCompressorTier::Steel.eu(), STEEL_EU);
        assert_eq!(SteamCompressorTier::Bronze.capacity_fe(), STEAM_CAPACITY_FE);
        assert_eq!(
            SteamCompressorTier::Steel.capacity_fe(),
            STEEL_STEAM_CAPACITY_FE
        );
        assert_eq!(
            steam_compressor_tier(BRONZE_COMPRESSOR_ID),
            Some(SteamCompressorTier::Bronze)
        );
        assert_eq!(
            steam_compressor_tier(STEEL_COMPRESSOR_ID),
            Some(SteamCompressorTier::Steel)
        );
        assert_eq!(steam_compressor_tier(ELECTRIC_COMPRESSOR_ID), None);
    }

    #[test]
    fn an_electric_compressor_makes_one_aluminum_plate_for_exactly_400_eu() {
        // Slice 29. materials/aluminum/compressor/main.json: eu 2 x 200
        // ticks = 400 EU, one aluminum_ingot to one aluminum_plate. At
        // the LV tier's base rate (max(8, 2) EU/t) that is 50 ticks and
        // exactly 4,000 FE: 10,000 FE in reads 6,000 FE after the run.
        let row = compressor_recipe("modern_industrialization:aluminum_ingot_to_aluminum_plate")
            .expect("the aluminum compressor row is carried");
        assert_eq!(max_efficiency_ticks(row), 36);
        let mut machine = Compressor::new();
        assert_eq!(machine.insert_fe(99_999), CAPACITY_FE);
        machine.energy = 0;
        assert_eq!(machine.insert_fe(10_000), 10_000);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_ingot", 1)]);
        let mut crafted = None;
        for tick in 1..=60 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(50), "400 EU at 8 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_plate"), 1);
        assert_eq!(bench.held("modern_industrialization:aluminum_ingot"), 0);
        assert_eq!(machine.energy, 6_000, "exactly 400 EU = 4,000 FE spent");
    }

    #[test]
    fn a_bronze_steam_compressor_makes_one_aluminum_plate_for_four_hundred_mb() {
        // Slice 29. The same 400 EU row on the bronze tier: fixed
        // 2 EU/t, so 200 ticks, and 400 mB of steam (1 mB = 1 EU) off a
        // full 2,000 mB slot: 20,000 FE in reads 16,000 FE (1,600 mB).
        let mut machine = SteamCompressor::new(SteamCompressorTier::Bronze);
        assert_eq!(machine.insert_fe(99_999), STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_ingot", 1)]);
        let mut crafted = None;
        for tick in 1..=220 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(200), "400 EU at the bronze tier's 2 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_plate"), 1);
        assert_eq!(bench.held("modern_industrialization:aluminum_ingot"), 0);
        assert_eq!(machine.energy, 16_000);
        assert_eq!(machine.steam_mb(), 1_600);
        assert_eq!(machine.status().steam_mb, 1_600);
    }

    #[test]
    fn a_steel_steam_compressor_makes_one_aluminum_plate_at_four_eu_a_tick() {
        // Slice 29. The steel tier's fixed 4 EU/t: the same 400 EU row
        // finishes in 100 ticks off a 4,000 mB (40,000 FE) slot, leaving
        // 36,000 FE (3,600 mB) -- the same 400 mB of steam.
        let mut machine = SteamCompressor::new(SteamCompressorTier::Steel);
        assert_eq!(machine.insert_fe(99_999), STEEL_STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_ingot", 1)]);
        let mut crafted = None;
        for tick in 1..=120 {
            if machine.tick(&mut bench, &mut always).crafted.is_some() {
                crafted = Some(tick);
            }
        }
        assert_eq!(crafted, Some(100), "400 EU at the steel tier's 4 EU/t");
        assert_eq!(bench.out("modern_industrialization:aluminum_plate"), 1);
        assert_eq!(machine.energy, 36_000);
        assert_eq!(machine.steam_mb(), 3_600);
    }

    #[test]
    fn a_steam_compressor_starts_nothing_without_steam_or_above_its_tier() {
        // Slice 29. The controls: no steam burns nothing, and a recipe
        // above a steam tier's ceiling never starts on it -- the
        // tungsten tiny-dust row (eu 32) on either steam tier, and the
        // diamond-from-coal row (eu 4) on bronze.
        let mut dry = SteamCompressor::new(SteamCompressorTier::Bronze);
        let mut bench = Bench::new(&[("modern_industrialization:aluminum_ingot", 1)]);
        for _ in 0..10 {
            assert_eq!(dry.tick(&mut bench, &mut always).crafted, None);
        }
        assert_eq!(bench.out("modern_industrialization:aluminum_plate"), 0);
        assert_eq!(dry.energy, 0);

        for tier in [SteamCompressorTier::Bronze, SteamCompressorTier::Steel] {
            let mut machine = SteamCompressor::new(tier);
            machine.insert_fe(tier.capacity_fe());
            let mut bench = Bench::new(&[("modern_industrialization:tungsten_tiny_dust", 1)]);
            for _ in 0..50 {
                assert_eq!(machine.tick(&mut bench, &mut always).crafted, None);
            }
            assert_eq!(bench.out("modern_industrialization:tungsten_nugget"), 0);
            assert_eq!(bench.held("modern_industrialization:tungsten_tiny_dust"), 1);
            assert_eq!(machine.energy, tier.capacity_fe());
        }

        let mut bronze = SteamCompressor::new(SteamCompressorTier::Bronze);
        bronze.insert_fe(STEAM_CAPACITY_FE);
        let mut bench = Bench::new(&[("minecraft:coal_block", 16)]);
        for _ in 0..50 {
            assert_eq!(bronze.tick(&mut bench, &mut always).crafted, None);
        }
        assert_eq!(bench.out("minecraft:diamond"), 0);
        assert_eq!(bronze.energy, STEAM_CAPACITY_FE);
    }

    #[test]
    fn the_compressor_rows_are_the_jars_rows() {
        // Slice 29. The gate, pinned: 83 of the jar's 92 compressor-type
        // files are carried (every input and output registered here or
        // vanilla), each eu/duration is the jar file's, inputs and
        // outputs are single certain entries, and ids are unique. The
        // 9 blocked files are the 5 compat/create rows (foreign items),
        // the 3 blastproof_alloy rows (its ingot, plate and curved plate
        // are not registered here) and glass_bottle (`c:glass_blocks`
        // resolves in neither the jar nor the 26.3 prepared tags).
        assert_eq!(COMPRESSOR_RECIPES.len(), 83, "92 jar files minus 9 blocked");
        let mut ids: Vec<&str> = COMPRESSOR_RECIPES.iter().map(|recipe| recipe.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(
            ids.len(),
            COMPRESSOR_RECIPES.len(),
            "compressor ids are unique"
        );
        for recipe in COMPRESSOR_RECIPES {
            assert_eq!(recipe.inputs.len(), 1, "{}", recipe.id);
            assert_eq!(recipe.outputs.len(), 1, "{}", recipe.id);
            assert_eq!(
                recipe.outputs[0].permille, PROBABILITY_SCALE,
                "{}",
                recipe.id
            );
            assert!(recipe.eu > 0 && recipe.duration > 0, "{}", recipe.id);
            assert!(!recipe.inputs[0].item.starts_with("create:"));
            assert!(!recipe.outputs[0].item.starts_with("create:"));
            assert_ne!(recipe.outputs[0].item, "minecraft:glass_bottle");
            assert_ne!(
                recipe.outputs[0].item,
                "modern_industrialization:blastproof_alloy_plate"
            );
            assert_ne!(
                recipe.outputs[0].item,
                "modern_industrialization:blastproof_alloy_curved_plate"
            );
            assert_ne!(
                recipe.inputs[0].item,
                "modern_industrialization:mixed_ingot_blastproof"
            );
        }
        let pin = |id: &str,
                   eu: i32,
                   duration: i32,
                   input: &str,
                   amount: u32,
                   output: &str,
                   out_amount: u32| {
            let row = compressor_recipe(id).unwrap_or_else(|| panic!("{id} is carried"));
            assert_eq!(row.eu, eu, "{id}");
            assert_eq!(row.duration, duration, "{id}");
            assert_eq!(row.inputs[0].item, input, "{id}");
            assert_eq!(row.inputs[0].amount, amount, "{id}");
            assert_eq!(row.outputs[0].item, output, "{id}");
            assert_eq!(row.outputs[0].amount, out_amount, "{id}");
        };
        pin(
            "modern_industrialization:aluminum_ingot_to_aluminum_plate",
            2,
            200,
            "modern_industrialization:aluminum_ingot",
            1,
            "modern_industrialization:aluminum_plate",
            1,
        );
        pin(
            "modern_industrialization:aluminum_double_ingot_to_aluminum_plate",
            2,
            200,
            "modern_industrialization:aluminum_double_ingot",
            1,
            "modern_industrialization:aluminum_plate",
            2,
        );
        pin(
            "modern_industrialization:aluminum_plate_to_aluminum_curved_plate",
            2,
            200,
            "modern_industrialization:aluminum_plate",
            1,
            "modern_industrialization:aluminum_curved_plate",
            1,
        );
        pin(
            "modern_industrialization:aluminum_rod_to_aluminum_ring",
            2,
            200,
            "modern_industrialization:aluminum_rod",
            1,
            "modern_industrialization:aluminum_ring",
            1,
        );
        pin(
            "modern_industrialization:carbon_dust_to_carbon_plate",
            2,
            100,
            "modern_industrialization:carbon_dust",
            1,
            "modern_industrialization:carbon_plate",
            1,
        );
        pin(
            "modern_industrialization:coal_dust_to_coal",
            2,
            100,
            "modern_industrialization:coal_dust",
            1,
            "minecraft:coal",
            1,
        );
        pin(
            "modern_industrialization:diamond_to_diamond_plate",
            2,
            800,
            "minecraft:diamond",
            1,
            "modern_industrialization:diamond_plate",
            1,
        );
        pin(
            "modern_industrialization:coal_block_to_diamond",
            4,
            6_000,
            "minecraft:coal_block",
            16,
            "minecraft:diamond",
            1,
        );
        pin(
            "modern_industrialization:tungsten_tiny_dust_to_tungsten_nugget",
            32,
            2_400,
            "modern_industrialization:tungsten_tiny_dust",
            1,
            "modern_industrialization:tungsten_nugget",
            1,
        );
        pin(
            "modern_industrialization:sugar_cane_to_paper",
            2,
            100,
            "minecraft:sugar_cane",
            1,
            "minecraft:paper",
            2,
        );
        pin(
            "modern_industrialization:string_to_wool",
            2,
            100,
            "minecraft:string",
            4,
            "minecraft:white_wool",
            1,
        );
        pin(
            "modern_industrialization:mud_to_packed_mud",
            2,
            100,
            "minecraft:mud",
            1,
            "minecraft:packed_mud",
            1,
        );
    }
}
