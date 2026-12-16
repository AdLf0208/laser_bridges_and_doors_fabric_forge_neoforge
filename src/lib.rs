//! Laser Bridges & Doors — the one `impl Hooks` at the crate root.
//!
//! Upstream (Laser Bridges & Doors 6.3, MIT) recomputes a source in `neighborChanged`/`onPlace`
//! with the level in hand: `getBestNeighborSignal` → the `powered` state → `generateBridge`. Two of
//! those moments read-only here — a block part's `neighbor_changed` and the global `block_changed`
//! answer only a read-only level — so the port queues the source and applies it in
//! [`Hooks::level_tick_post`], where the level of the tick is writable. A source therefore reacts one
//! server tick late and then settles (`set_block` refuses an unchanged state, so the second pass
//! writes nothing). `block_changed` carries the old state, so a removed or replaced source clears
//! the beam it left in the same tick, without per-position memory a world reload would lose.
//!
//! The beam itself — its length, its line, what stops it, and the state a placement takes — lives in
//! [`runtime`], byte-identical to the retired bundle's `runtime.rs` and tested by `cargo test`
//! without the game. This module is only the glue between it and the SDK.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use mod_api::{
    self, BlockChangedEvent, BlockClick, BlockFace, BlockMetadata, BlockPart, BlockSignalEvent,
    BlockState, BlockTintSource, BlockUpdateFlags, ConfigKind, ConfigLoadingEvent,
    ConfigReloadingEvent, ConfigUnloadingEvent, Direction, DispenseMethodEvent, Dispensed, Flow,
    GameMode, Hand, Hooks, Host, HostBlockStates, HostSide, InteractionResult, IsSignalSourceEvent,
    LevelHost, LevelRef, LevelTickPostEvent, LevelTicksHost, NeighborChangedEvent,
    RegisterBlockTintSourcesEvent, RegisterConfigsEvent, Registrar, RegistrationContext,
    ServerHost, SoundSource, StatType, StateConstraint, StateForPlacementEvent, SupportType,
    TintLayer, UseItemOnBlockEvent, UsePhase,
};

pub mod runtime;

use runtime::{
    Beam, Cell, Clicked, DyeHand, Face, Facing, Front, Side, Write, bridge_sound, cell_for_name,
    dye_colour, dye_hand, dye_tint_argb, format_config, look, parse_config, placement, plan,
    receiver_signal, receiver_update, removal_sound, state_property,
};

/// One source block: the laser block it writes, and whether it hangs on a support (upstream's
/// `AbstractAttachedSourceBlock`; the full-block sources have no `canSurvive`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Source {
    /// The source's id, which is also its block item's id.
    id: &'static str,
    /// The laser block its beam writes.
    beam: &'static str,
    /// Whether it needs a sturdy face behind it when it is placed.
    attached: bool,
}

/// `ModRegistry.RegisterSetup`: each source and the laser block it generates.
const SOURCES: [Source; 4] = [
    Source {
        id: "laserbridges:laser_source_block",
        beam: "laserbridges:laser_block_powered",
        attached: true,
    },
    Source {
        id: "laserbridges:laser_source_fullblock",
        beam: "laserbridges:laser_block_powered",
        attached: false,
    },
    Source {
        id: "laserbridges:laser_fence_source_block",
        beam: "laserbridges:laser_fence_powered",
        attached: true,
    },
    Source {
        id: "laserbridges:laser_fence_source_fullblock",
        beam: "laserbridges:laser_fence_powered",
        attached: false,
    },
];

/// The two blocks a beam writes: what a receiver reads as a live laser.
const LASERS: [&str; 2] = [
    "laserbridges:laser_block_powered",
    "laserbridges:laser_fence_powered",
];

/// `ModRegistry`: the two laser receivers, which power on the beam in front of them and
/// answer a redstone signal.
const RECEIVERS: [&str; 2] = [
    "laserbridges:laser_attached_receiver",
    "laserbridges:laser_attached_receiver_fence",
];

/// The source with this block (or block item) id.
fn source_of(id: &str) -> Option<Source> {
    SOURCES.iter().copied().find(|source| source.id == id)
}

/// Whether this id is one of the two receivers.
fn receiver_of(id: &str) -> Option<&'static str> {
    RECEIVERS.iter().copied().find(|receiver| *receiver == id)
}

/// Whether a dye click recolours this block: upstream's dyeable set is the four
/// sources and the two receivers; the laser blocks it writes are not dyed by hand.
fn dyeable(id: &str) -> bool {
    source_of(id).is_some() || receiver_of(id).is_some()
}

/// Every block carrying a `color` state, for the block tint registration:
/// upstream registers its one tint layer for the whole `BLOCKS_REG` table.
const TINTED: [&str; 8] = [
    "laserbridges:laser_source_block",
    "laserbridges:laser_source_fullblock",
    "laserbridges:laser_fence_source_block",
    "laserbridges:laser_fence_source_fullblock",
    "laserbridges:laser_block_powered",
    "laserbridges:laser_fence_powered",
    "laserbridges:laser_attached_receiver",
    "laserbridges:laser_attached_receiver_fence",
];

/// Upstream's block colour handler: `DyeColor.byId(state COLOR).getTextureDiffuseColor()`.
struct DyeTint;

impl BlockTintSource for DyeTint {
    fn color(&self, state: &BlockState, metadata: &dyn BlockMetadata) -> u32 {
        let colour = state
            .property(metadata, "color")
            .ok()
            .flatten()
            .and_then(|value| value.parse::<u8>().ok())
            .unwrap_or(0);
        dye_tint_argb(colour)
    }
}

/// Whether this block item is one of the wall-mounted blocks upstream refuses to place
/// without a sturdy face behind them: the two attached sources
/// (`AbstractAttachedSourceBlock`) and the two receivers, which are
/// `FaceAttachedHorizontalDirectionalBlock`s too.
fn sturdy_item(id: &str) -> bool {
    source_of(id).is_some_and(|source| source.attached) || receiver_of(id).is_some()
}

/// What one block change means for the beams: nothing, a new source to evaluate, an old source's
/// beam to clear, or both when one kind of source replaced another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    /// No source at either end: other blocks are none of the beam's business.
    Nothing,
    /// A source is there now (placed, or replaced by one of the same kind).
    Evaluate,
    /// A source went away; the beam its geometry left is still in the world.
    Clear(&'static str),
    /// One kind of source replaced another: clear the old beam, then build the new one.
    Replace(&'static str),
}

/// `onPlace` and `onRemove` over one change: a new source is evaluated, a removed one drops its
/// beam, and a source replaced by the other kind does both (upstream runs `onRemove` first).
fn change(old: Option<Source>, new: Option<Source>) -> Change {
    match (old, new) {
        (Some(before), Some(after)) if before.beam != after.beam => Change::Replace(before.beam),
        (Some(_), Some(_)) => Change::Evaluate,
        (Some(before), None) => Change::Clear(before.beam),
        (None, Some(_)) => Change::Evaluate,
        (None, None) => Change::Nothing,
    }
}

/// The runtime face for a clicked [`Direction`].
fn clicked(face: Direction) -> Clicked {
    match face {
        Direction::Up => Clicked::Up,
        Direction::Down => Clicked::Down,
        Direction::North => Clicked::North,
        Direction::South => Clicked::South,
        Direction::East => Clicked::East,
        Direction::West => Clicked::West,
    }
}

/// The [`Direction`] a clicked face's unit normal names.
fn direction([x, y, z]: [i32; 3]) -> Option<Direction> {
    Some(match (x, y, z) {
        (0, -1, 0) => Direction::Down,
        (0, 1, 0) => Direction::Up,
        (0, 0, -1) => Direction::North,
        (0, 0, 1) => Direction::South,
        (-1, 0, 0) => Direction::West,
        (1, 0, 0) => Direction::East,
        _ => return None,
    })
}

/// The SDK face of a [`Direction`].
fn block_face(direction: Direction) -> BlockFace {
    match direction {
        Direction::Down => BlockFace::Down,
        Direction::Up => BlockFace::Up,
        Direction::North => BlockFace::North,
        Direction::South => BlockFace::South,
        Direction::West => BlockFace::West,
        Direction::East => BlockFace::East,
    }
}

/// The runtime [`Side`] of a [`Direction`].
fn side(direction: Direction) -> Side {
    match direction {
        Direction::Down => Side::Down,
        Direction::Up => Side::Up,
        Direction::North => Side::North,
        Direction::South => Side::South,
        Direction::West => Side::West,
        Direction::East => Side::East,
    }
}

/// A parsed source state: which source, the beam its geometry describes, and whether it is powered.
struct Parsed {
    source: Source,
    beam: Beam,
    powered: bool,
}

/// The source a state spells, with its `face`/`facing`/`color`/`powered` read as the sidecar
/// constants the retired glue read from the registry.
fn parse(metadata: &dyn BlockMetadata, state: BlockState) -> Option<Parsed> {
    let source = source_of(metadata.name(state.block()).ok()?)?;
    let face = Face::from_name(state.property(metadata, "face").ok()??)?;
    let facing = Facing::from_name(state.property(metadata, "facing").ok()??)?;
    // `ISourceBlock.COLOR` is a dye id, 0 to 15; a state that spells anything else is not ours.
    let colour = state
        .property(metadata, "color")
        .ok()??
        .parse::<u8>()
        .ok()?;
    let powered = state.property(metadata, "powered").ok().flatten() == Some("true");
    Some(Parsed {
        source,
        beam: Beam {
            face,
            facing,
            colour,
        },
        powered,
    })
}

/// A parsed receiver state: where it looks and what it carries.
struct Receiver {
    face: Face,
    facing: Facing,
    powered: bool,
    colour: u8,
}

/// The receiver a state spells, or `None` for anything else (including a source).
fn parse_receiver(metadata: &dyn BlockMetadata, state: BlockState) -> Option<Receiver> {
    receiver_of(metadata.name(state.block()).ok()?)?;
    let face = Face::from_name(state.property(metadata, "face").ok()??)?;
    let facing = Facing::from_name(state.property(metadata, "facing").ok()??)?;
    let colour = state
        .property(metadata, "color")
        .ok()??
        .parse::<u8>()
        .ok()?;
    let powered = state.property(metadata, "powered").ok().flatten() == Some("true");
    Some(Receiver {
        face,
        facing,
        powered,
        colour,
    })
}

/// What sits in the cell a receiver looks into.
///
/// Upstream's own direction test (`laserDir == dir.getOpposite()`) reads the *receiver's*
/// state instead of the neighbour's, so it can never be true and every laser or powered
/// source in front powers the receiver; that effective rule is what the port keeps.
fn front(level: LevelRef, facts: &dyn Host, pos: [i32; 3], side: Side) -> Front {
    let at = offset(pos, side.vector());
    let Some(state) = level.block_state(facts, at) else {
        return Front::Other;
    };
    let states = facts.block_states();
    let Ok(name) = states.name(state.block()) else {
        return Front::Other;
    };
    let colour = state
        .property(&states, "color")
        .ok()
        .flatten()
        .and_then(|colour| colour.parse::<u8>().ok())
        .unwrap_or(0);
    if LASERS.contains(&name) {
        return Front::Laser { colour };
    }
    let powered = state.property(&states, "powered").ok().flatten() == Some("true");
    if source_of(name).is_some() && powered {
        return Front::PoweredSource { colour };
    }
    Front::Other
}

/// `IReceiverBlock.updateState`: read the cell the receiver looks into and write `powered`
/// (and the laser's colour) when it differs from what the receiver carries.
fn evaluate_receiver(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(current) = level.block_state(&*host, pos) else {
        return;
    };
    let parsed = {
        let facts: &dyn Host = &*host;
        let states = facts.block_states();
        parse_receiver(&states, current)
    };
    let Some(parsed) = parsed else {
        return;
    };
    let seen = {
        let facts: &dyn Host = &*host;
        front(level, facts, pos, look(parsed.face, parsed.facing))
    };
    let Some((powered, colour)) = receiver_update(parsed.powered, parsed.colour, seen) else {
        return;
    };
    let next = {
        let facts: &dyn Host = &*host;
        let states = facts.block_states();
        let powered = current
            .with(&states, "powered", if powered { "true" } else { "false" })
            .ok();
        powered.and_then(|state| state.with(&states, "color", &colour.to_string()).ok())
    };
    if let Some(next) = next {
        // `Level.setBlock(.., UPDATE_ALL)`, then upstream's own neighbour calls: the write
        // tells both neighbours anyway, and the signal is read from the new state.
        let _ = level.set_block(host, pos, next, update_flags());
    }
}

/// A position's pending work for the next level tick.
#[derive(Clone, Copy, Default)]
struct Job {
    /// Read the redstone input (or the cell a receiver looks into) and settle the block.
    evaluate: bool,
    /// Clear the beam a removed (or replaced) source left: the old source state (its geometry) and
    /// the laser block it wrote.
    clear: Option<(BlockState, &'static str)>,
}

/// The queue: one job per (dimension, position), merged as hooks report it.
#[derive(Default)]
struct Jobs {
    by_position: BTreeMap<(String, [i32; 3]), Job>,
}

/// The queue lives for the session. `Hooks` is `Send + Sync`, so it is a `Mutex`, and a block part
/// has no route to the mod value the macro boxes: the queue is module state, as the retired
/// bundle's was.
static JOBS: Mutex<Option<Jobs>> = Mutex::new(None);

fn jobs() -> MutexGuard<'static, Option<Jobs>> {
    JOBS.lock().expect("laserbridges job queue lock poisoned")
}

/// The loaded `laserbridges.json` (`LaserBridgesConfig`), or `None` before
/// the first read: the compiled defaults then apply, exactly as upstream's
/// shipped values. Module state for the same reason as [`JOBS`]: `generate`
/// is a free function the block parts cannot reach a mod value through.
static CONFIG: Mutex<Option<runtime::Config>> = Mutex::new(None);

/// The config `generate` and `classify` run under right now.
fn current_config() -> runtime::Config {
    CONFIG
        .lock()
        .expect("laserbridges config lock poisoned")
        .clone()
        .unwrap_or_default()
}

/// Keep the config a `config_loading`/`config_reloading` read parsed, ours
/// only (every mod hears every config).
fn config_seen(mod_id: &str, text: &str) {
    if mod_id != "laserbridges" {
        return;
    }
    let parsed = parse_config(text);
    *CONFIG.lock().expect("laserbridges config lock poisoned") = Some(parsed);
}

/// The registered config: a `Server` config (the world's `serverconfig/`
/// copy, else `config/`), written with the shipped defaults when missing.
fn registered_config() -> mod_api::Config {
    mod_api::Config::new(
        "laserbridges",
        ConfigKind::Server,
        &format_config(&runtime::Config::default()),
    )
    .file(runtime::CONFIG_FILE)
}

/// Queue `job` for `pos` in `dimension`; two hooks reporting the same position merge.
fn queue(dimension: &str, pos: [i32; 3], job: Job) {
    let mut guard = jobs();
    let jobs = guard.get_or_insert_with(Jobs::default);
    let entry = jobs
        .by_position
        .entry((dimension.to_owned(), pos))
        .or_default();
    entry.evaluate |= job.evaluate;
    if job.clear.is_some() {
        entry.clear = job.clear;
    }
}

/// Take every job queued for `dimension`, leaving the other dimensions' alone.
fn take(dimension: &str) -> Vec<([i32; 3], Job)> {
    let mut guard = jobs();
    let Some(jobs) = guard.as_mut() else {
        return Vec::new();
    };
    let keyed: Vec<(String, [i32; 3])> = jobs
        .by_position
        .keys()
        .filter(|(dim, _)| dim == dimension)
        .cloned()
        .collect();
    let mut ready = Vec::with_capacity(keyed.len());
    for key in keyed {
        if let Some(job) = jobs.by_position.remove(&key) {
            ready.push((key.1, job));
        }
    }
    ready
}

/// `ISourceBlock.generateBridge`: walk the line from the source, placing the laser block while
/// inside `length` and clearing the ones already there beyond it.
fn generate(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    beam: Beam,
    beam_id: &str,
    power: u8,
) {
    let Some(air) = host.block_state_id("minecraft:air") else {
        return;
    };
    // `LaserBridgesConfig` as loaded: upstream reads `max_length` and the
    // cut-through list from the same two fields on every generation.
    let config = current_config();
    let target;
    let block;
    let writes = {
        let facts: &dyn Host = &*host;
        let Some(state) = beam_state(facts, beam_id, beam) else {
            return;
        };
        target = state;
        block = target.block();
        plan(beam, power, config.max_length, |at| {
            classify(level, facts, origin, beam, at, target, &config.cut_through)
        })
    };
    // `generateBridge` plays its sound at the source on every generation:
    // `laserbridges:on` when the computed length is non-zero, `off`
    // otherwise, at BLOCKS source, 0.3 volume and 0.5 pitch. The clear of a
    // removed source is a generation with power 0, so it plays `off` here too.
    let _ = level.play_sound(
        host,
        bridge_sound(power, config.max_length),
        [
            f64::from(origin[0]) + 0.5,
            f64::from(origin[1]) + 0.5,
            f64::from(origin[2]) + 0.5,
        ],
        SoundSource::Blocks,
        0.3,
        0.5,
    );
    for write in writes {
        let at = match write {
            Write::Cut { at } | Write::Place { at } | Write::Clear { at } => at,
        };
        let pos = offset(origin, beam.offset(at));
        match write {
            Write::Cut { .. } => {
                // `Level.destroyBlock(pos, true)`: the cut plant drops.
                let _ = level.destroy_block(host, pos, true, None, false);
            }
            Write::Place { .. } => {
                if level.block_state(&*host, pos) != Some(target) {
                    let _ = level.set_block(host, pos, target, update_flags());
                }
            }
            Write::Clear { .. } => {
                if level
                    .block_state(&*host, pos)
                    .is_some_and(|current| current.block() == block)
                {
                    let _ = level.set_block(host, pos, air, update_flags());
                }
            }
        }
    }
}

/// This beam's laser-block state: its block, and the beam's `face`, `facing` and `color` over the
/// block's own defaults.
fn beam_state(facts: &dyn Host, beam_id: &str, beam: Beam) -> Option<BlockState> {
    let block = facts.block_key(beam_id)?;
    let colour = beam.colour.to_string();
    let constraints = [
        StateConstraint::new("face", beam.face.name()),
        StateConstraint::new("facing", beam.facing.name()),
        StateConstraint::new("color", colour),
    ];
    BlockState::of(&facts.block_states(), block, &constraints).ok()
}

/// What `generateBridge` finds in one cell of the line.
fn classify(
    level: LevelRef,
    facts: &dyn Host,
    origin: [i32; 3],
    beam: Beam,
    at: i32,
    target: BlockState,
    cut_through: &[String],
) -> Cell {
    let pos = offset(origin, beam.offset(at));
    let Some(current) = level.block_state(facts, pos) else {
        // A cell in an unloaded chunk stops the line, as a solid block does.
        return Cell::Solid;
    };
    if current == target {
        return Cell::Same;
    }
    let states = facts.block_states();
    let Ok(name) = states.name(current.block()) else {
        return Cell::Solid;
    };
    cell_for_name(name, cut_through)
}

/// `Level.setBlock`'s `UPDATE_ALL`: neighbours and clients are told.
fn update_flags() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}

fn offset([x, y, z]: [i32; 3], [dx, dy, dz]: [i32; 3]) -> [i32; 3] {
    [x + dx, y + dy, z + dz]
}

fn xyz(pos: mod_api::BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

/// A source block's own part: where a placement points it, and its redstone input moving.
struct SourcePart;

/// `getStateForPlacement` for every wall/floor/ceiling mount this mod registers: a vertical
/// click mounts on the floor or ceiling and a horizontal one on the wall, emitting away from
/// it. The attached blocks' support requirement is [`Hooks::use_item_on_block`]: this
/// moment's level is read-only and has no sturdy-face query, while the use moment has the
/// whole host.
fn placement_state(
    level: &dyn LevelHost,
    event: &mut StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    let (face, facing) = placement(clicked(event.context.face), event.context.yaw);
    let face = level.state_with_property(event.state, "face", face.name())?;
    let state = level.state_with_property(face, "facing", facing.name())?;
    Some(Some(state))
}

/// Queue this position for the next level tick: a neighbour changed, so a source's redstone
/// input (or a receiver's front cell) may have moved. The level's own tick moments cannot
/// replace blocks, which is why the work waits for [`Hooks::level_tick_post`].
fn queue_evaluate(event: &NeighborChangedEvent) {
    queue(
        event.dimension.key().id(),
        xyz(event.pos),
        Job {
            evaluate: true,
            clear: None,
        },
    );
}

#[mod_api::horizon_part]
impl BlockPart for SourcePart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        placement_state(level, event)
    }

    fn neighbor_changed(&self, _level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        queue_evaluate(event);
    }

    /// `CommonClass.init`'s dispenser dye behaviour, sources only (this part
    /// is attached to the four sources, never the receivers): the faced
    /// source takes the dye's colour and the dispenser keeps the rest.
    fn dispense_method(
        &self,
        host: &mut dyn ServerHost,
        event: &mut DispenseMethodEvent<'_>,
    ) -> Option<Dispensed> {
        let colour = dye_colour(&event.stack.item().id(&*host))?;
        let level = host.level(event.dimension)?;
        let front = offset(event.pos, side(event.facing).vector());
        let next = {
            let facts: &dyn Host = &*host;
            let states = facts.block_states();
            event
                .state
                .with(&states, "color", &colour.to_string())
                .ok()?
        };
        level.set_block(host, front, next, update_flags()).ok()?;
        // 1000: the dispenser's click event, as a successful dispense (upstream's setSuccess).
        Some((event.stack.clone().shrink(1), 1000))
    }
}

/// A laser receiver's own part: where a placement points it, the front cell that moves it,
/// and the redstone signal it gives.
struct ReceiverPart;

#[mod_api::horizon_part]
impl BlockPart for ReceiverPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        placement_state(level, event)
    }

    /// `AbstractAttachedReceiverBlock.neighborChanged`: the beam, source or block in front may
    /// have changed, so queue the receiver for the next level tick.
    fn neighbor_changed(&self, _level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        queue_evaluate(event);
    }

    /// `IReceiverBlock.handleIsSignalSource`: a receiver is a signal source whether or not it
    /// is powered, so wire beside it connects.
    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    /// `IReceiverBlock.handleGetSignal` / `getDirectSignal`, asked from inside the level's own
    /// update. The moment has no metadata service, so the state's serialized form is the only
    /// route to `powered`/`face`/`facing`; nothing here reads or changes the world.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let Some(text) = level.state_string(event.state) else {
            return;
        };
        let (Some(face), Some(facing)) = (
            state_property(&text, "face").and_then(Face::from_name),
            state_property(&text, "facing").and_then(Facing::from_name),
        ) else {
            return;
        };
        let powered = state_property(&text, "powered") == Some("true");
        event.signal = receiver_signal(powered, face, facing, side(event.face), event.direct);
    }
}

/// The off-hand slot in `inventory_slots` numbering (0..35 main, 40 offhand;
/// `ctl inventory` presents it as 504).
const OFFHAND_SLOT: u32 = 40;

/// A dye click on a source or receiver (`handleUseItemOn`): set its `color`
/// state and take one dye from the hand that dyed (`consume_slot`, a creative
/// player keeps theirs, as upstream's `stack.consume(1, player)` does), and
/// award `Stats.ITEM_USED` for the dye, as upstream does on every dye.
/// Whether the click dyed the block.
fn dye_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    colour: u8,
    item_id: &str,
    consume_slot: Option<u32>,
) -> bool {
    let Some(level) = host.level(click.dimension.key().id()) else {
        return false;
    };
    let Some(state) = level.block_state(&*host, click.pos) else {
        return false;
    };
    let name = {
        let facts: &dyn Host = &*host;
        let states = facts.block_states();
        match states.name(state.block()) {
            Ok(name) => name.to_owned(),
            Err(_) => return false,
        }
    };
    if !dyeable(&name) {
        return false;
    }
    let next = {
        let facts: &dyn Host = &*host;
        let states = facts.block_states();
        match state.with(&states, "color", &colour.to_string()) {
            Ok(next) => next,
            Err(_) => return false,
        }
    };
    if level
        .set_block(host, click.pos, next, update_flags())
        .is_err()
    {
        return false;
    }
    // One dye from the hand that dyed; upstream's consume(1, player) is a
    // no-op for a creative player. The stat is awarded either way, as
    // upstream's unconditional awardStat after consuming.
    if let Some(player) = host.player(click.player) {
        if player.game_mode(host) != Some(GameMode::Creative)
            && let Some(slot) = consume_slot
            && let Some(slots) = player.inventory_slots(host)
            && let Some((_, held)) = slots.into_iter().find(|(at, _)| *at == slot)
        {
            match held.shrink(1) {
                Some(rest) => {
                    let _ = player.set_inventory_slot(host, slot, Some(rest));
                }
                None => {
                    let _ = player.set_inventory_slot(host, slot, None);
                }
            }
        }
        let _ = player.award_stat(host, StatType::Used, item_id, 1);
    }
    true
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Attach each part to its blocks. A part is per block, so the game asks it only for these
    /// blocks and no method has to check which block it was asked about.
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        for source in SOURCES {
            let key = registrar.block_key(source.id);
            registrar.block_part(key, SourcePart);
        }
        for receiver in RECEIVERS {
            let key = registrar.block_key(receiver);
            registrar.block_part(key, ReceiverPart);
        }
    }

    /// Upstream's `config/laserbridges.json` (a `Server` config): written
    /// with the shipped defaults when missing, read per world.
    fn register_configs(&self, _host: HostSide<'_>, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(registered_config());
    }

    /// A registered config was read: keep ours (`max_length` + cut list) for
    /// the generations that follow.
    fn config_loading(&self, _host: HostSide<'_>, event: &mut ConfigLoadingEvent<'_>) {
        config_seen(&event.config.mod_id, &event.config.text);
    }

    /// The loaded file changed on disk: re-read it, as upstream's reload does.
    fn config_reloading(&self, _host: HostSide<'_>, event: &mut ConfigReloadingEvent<'_>) {
        config_seen(&event.config.mod_id, &event.config.text);
    }

    /// The `Server` config was dropped as its server stopped: the next world
    /// reads it again, and until then the compiled defaults apply.
    fn config_unloading(&self, _host: &mut dyn ServerHost, event: &mut ConfigUnloadingEvent<'_>) {
        if event.config.mod_id == "laserbridges" {
            *CONFIG.lock().expect("laserbridges config lock poisoned") = None;
        }
    }

    /// Upstream's `RegisterColorHandlersEvent.Block` listener, for every
    /// block in `BLOCKS_REG`: one tint layer, the dye colour of the state.
    fn register_block_tint_sources(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        event.sources.register(
            vec![TintLayer::Source(Arc::new(DyeTint))],
            TINTED.iter().map(|id| (*id).to_owned()).collect(),
        );
    }

    /// An authoritative server committed a changed state: evaluate a new source or receiver, and
    /// clear the beam a removed or replaced source left. Applied at the next level tick, where the
    /// level writes.
    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        if event.old == event.new {
            return;
        }
        let old_id = level.state_block(event.old);
        let new_id = level.state_block(event.new);
        let old = old_id.and_then(source_of);
        let new = new_id.and_then(source_of);
        let (evaluate, clear) = match change(old, new) {
            Change::Nothing => {
                // A receiver placed, replaced or removed needs no beam cleared: its signal
                // goes with the block, and the level tells its neighbours as vanilla does.
                if new_id.is_some_and(|id| receiver_of(id).is_some())
                    || old_id.is_some_and(|id| receiver_of(id).is_some())
                {
                    (true, None)
                } else {
                    return;
                }
            }
            Change::Evaluate => (true, None),
            Change::Clear(beam) => (false, Some(beam)),
            Change::Replace(beam) => (true, Some(beam)),
        };
        queue(
            event.dimension.key().id(),
            xyz(event.pos),
            Job {
                evaluate,
                clear: clear.map(|beam| (event.old, beam)),
            },
        );
    }

    /// After a level finished its tick pass, with that level in place: read each queued source's
    /// signal, set its `powered` state and generate (or clear) its beam.
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let level = event.level;
        let Some(dimension) = level.dimension().id(&*host) else {
            return;
        };
        for (pos, job) in take(&dimension) {
            if let Some((old, beam_id)) = job.clear {
                // `handleOnRemove`: the metal break at the removed source
                // (BLOCKS source, 0.3 volume, 0.5 pitch), then the beam
                // clears with power 0 below (which plays `off`).
                if let Some(sound) = removal_sound(true) {
                    let _ = level.play_sound(
                        host,
                        sound,
                        [
                            f64::from(pos[0]) + 0.5,
                            f64::from(pos[1]) + 0.5,
                            f64::from(pos[2]) + 0.5,
                        ],
                        SoundSource::Blocks,
                        0.3,
                        0.5,
                    );
                }
                let beam = {
                    let facts: &dyn Host = &*host;
                    let states = facts.block_states();
                    parse(&states, old).map(|parsed| parsed.beam)
                };
                if let Some(beam) = beam {
                    generate(host, level, pos, beam, beam_id, 0);
                }
            }
            if !job.evaluate {
                continue;
            }
            let Some(current) = level.block_state(&*host, pos) else {
                continue;
            };
            let parsed = {
                let facts: &dyn Host = &*host;
                let states = facts.block_states();
                parse(&states, current)
            };
            let Some(parsed) = parsed else {
                // Not a source: the only other block of ours queued here is a receiver.
                evaluate_receiver(host, level, pos);
                continue;
            };
            let signal = level.best_neighbor_signal(&*host, pos).unwrap_or(0);
            let power = u8::try_from(signal).unwrap_or(0).min(15);
            if parsed.powered != (power > 0) {
                let powered = if power > 0 { "true" } else { "false" };
                let new = {
                    let facts: &dyn Host = &*host;
                    let states = facts.block_states();
                    current.with(&states, "powered", powered).ok()
                };
                if let Some(new) = new {
                    let _ = level.set_block(host, pos, new, update_flags());
                }
            }
            generate(host, level, pos, parsed.beam, parsed.source.beam, power);
        }
    }

    /// An attached source needs a sturdy face behind it (`FaceAttachedHorizontalDirectionalBlock`'s
    /// `canSurvive`). Upstream refuses the placement and keeps the stack; the pre-block phase of the
    /// click is where that can still be done, because the placement part's level has no sturdy-face
    /// query.
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        if event.phase != UsePhase::ItemBeforeBlock {
            return Flow::Continue;
        }
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let click = event.click;
        let Some(stack) = click.stack else {
            return Flow::Continue;
        };
        // Upstream tries the main hand, then the off hand (`handleUseItemOn`
        // per hand): resolve which hand dyed from both held items — the
        // clicked hand's stack, the other hand read from the inventory — and
        // take the dye from that hand's slot. A dye click claims the block
        // interaction.
        let clicked_id = stack.item().id(&*host).to_owned();
        let player = host.player(click.player);
        let selected = player.and_then(|player| {
            u32::try_from(player.selected_slot(&*host).unwrap_or(usize::MAX)).ok()
        });
        let main_id = if click.hand == Hand::Main {
            clicked_id.clone()
        } else {
            match selected {
                Some(slot) => player
                    .and_then(|player| player.inventory_slots(&*host))
                    .and_then(|slots| slots.into_iter().find(|(at, _)| *at == slot))
                    .map(|(_, held)| held.item().id(&*host).to_owned())
                    .unwrap_or_default(),
                None => String::new(),
            }
        };
        let off_id = if click.hand == Hand::Off {
            clicked_id.clone()
        } else {
            player
                .and_then(|player| player.inventory_slots(&*host))
                .and_then(|slots| slots.into_iter().find(|(at, _)| *at == OFFHAND_SLOT))
                .map(|(_, held)| held.item().id(&*host).to_owned())
                .unwrap_or_default()
        };
        // Dye only on the clicked hand's own event: the pin offers both hand
        // attempts, and dying on the main-hand event via the off hand's dye
        // would dye again when the off-hand event arrives. Resolution still
        // follows upstream precedence (main dye wins over off dye).
        let clicked_hand = if click.hand == Hand::Main {
            DyeHand::Main
        } else {
            DyeHand::Off
        };
        if let Some(hand) = dye_hand(&main_id, &off_id)
            && hand == clicked_hand
        {
            let (item_id, slot) = match hand {
                DyeHand::Main => (&main_id, selected),
                DyeHand::Off => (&off_id, Some(OFFHAND_SLOT)),
            };
            if let Some(colour) = dye_colour(item_id)
                && dye_click(host, click, colour, item_id, slot)
            {
                *event.cancellation_result = InteractionResult::Success;
                return Flow::Cancel;
            }
        }
        if !sturdy_item(&stack.item().id(&*host)) {
            return Flow::Continue;
        }
        let Some(face) = direction(click.hit.face) else {
            return Flow::Continue;
        };
        let Some(level) = host.level(click.dimension.key().id()) else {
            return Flow::Continue;
        };
        if level.block_face_sturdy(&*host, click.pos, block_face(face), SupportType::Full)
            != Some(false)
        {
            return Flow::Continue;
        }
        // `getStateForPlacement` answers null upstream: nothing is placed and the stack stays.
        *event.cancellation_result = InteractionResult::Fail;
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `SOURCES`' four ids, for the tests below.
    const BRIDGE: &str = "laserbridges:laser_source_block";
    const BRIDGE_FULL: &str = "laserbridges:laser_source_fullblock";
    const FENCE: &str = "laserbridges:laser_fence_source_block";
    const FENCE_FULL: &str = "laserbridges:laser_fence_source_fullblock";

    #[test]
    fn each_source_names_the_laser_block_it_writes() {
        let bridge = source_of(BRIDGE).expect("the wall bridge is a source");
        assert_eq!(bridge.beam, "laserbridges:laser_block_powered");
        assert!(bridge.attached);
        let full = source_of(BRIDGE_FULL).expect("the full block bridge is a source");
        assert_eq!(full.beam, "laserbridges:laser_block_powered");
        assert!(!full.attached);
        assert_eq!(
            source_of(FENCE).map(|source| source.beam),
            Some("laserbridges:laser_fence_powered")
        );
        assert_eq!(
            source_of(FENCE_FULL).map(|source| source.beam),
            Some("laserbridges:laser_fence_powered")
        );
    }

    #[test]
    fn a_laser_block_and_an_unknown_id_are_not_sources() {
        assert_eq!(source_of("laserbridges:laser_block_powered"), None);
        assert_eq!(source_of("minecraft:stone"), None);
        assert_eq!(source_of(""), None);
    }

    #[test]
    fn only_the_wall_mounted_blocks_need_a_support() {
        assert!(sturdy_item(BRIDGE));
        assert!(sturdy_item(FENCE));
        assert!(!sturdy_item(BRIDGE_FULL));
        assert!(!sturdy_item(FENCE_FULL));
        assert!(!sturdy_item("laserbridges:laser_block_powered"));
        // `AbstractAttachedReceiverBlock` is a `FaceAttachedHorizontalDirectionalBlock` too.
        assert!(sturdy_item("laserbridges:laser_attached_receiver"));
        assert!(sturdy_item("laserbridges:laser_attached_receiver_fence"));
    }

    #[test]
    fn the_two_receivers_are_known_and_nothing_else_is() {
        assert_eq!(
            receiver_of("laserbridges:laser_attached_receiver"),
            Some("laserbridges:laser_attached_receiver")
        );
        assert_eq!(
            receiver_of("laserbridges:laser_attached_receiver_fence"),
            Some("laserbridges:laser_attached_receiver_fence")
        );
        assert_eq!(receiver_of(BRIDGE), None);
        assert_eq!(receiver_of("laserbridges:laser_block_powered"), None);
        assert_eq!(receiver_of("minecraft:stone"), None);
    }

    #[test]
    fn the_sources_and_receivers_are_dyeable_and_the_lasers_are_not() {
        for id in [BRIDGE, BRIDGE_FULL, FENCE, FENCE_FULL] {
            assert!(dyeable(id), "{id}");
        }
        assert!(dyeable("laserbridges:laser_attached_receiver"));
        assert!(dyeable("laserbridges:laser_attached_receiver_fence"));
        assert!(!dyeable("laserbridges:laser_block_powered"));
        assert!(!dyeable("laserbridges:laser_fence_powered"));
        assert!(!dyeable("minecraft:stone"));
    }

    #[test]
    fn a_placed_source_is_evaluated_and_a_removed_one_clears_its_beam() {
        let bridge = source_of(BRIDGE).expect("a source");
        assert_eq!(
            change(None, Some(bridge)),
            Change::Evaluate,
            "a fresh source is evaluated"
        );
        assert_eq!(
            change(Some(bridge), Some(bridge)),
            Change::Evaluate,
            "the same kind re-evaluates without clearing (upstream's onPlace)"
        );
        assert_eq!(
            change(Some(bridge), None),
            Change::Clear("laserbridges:laser_block_powered"),
            "a removed source clears the beam it left"
        );
        assert_eq!(change(None, None), Change::Nothing);
    }

    #[test]
    fn a_source_replaced_by_the_other_kind_clears_the_old_beam_and_builds_the_new_one() {
        let bridge = source_of(BRIDGE).expect("a source");
        let fence = source_of(FENCE).expect("a source");
        assert_eq!(
            change(Some(bridge), Some(fence)),
            Change::Replace("laserbridges:laser_block_powered"),
            "the old bridge beam is cleared and the fence beam built in the same tick"
        );
        assert_eq!(
            change(Some(fence), Some(bridge)),
            Change::Replace("laserbridges:laser_fence_powered")
        );
    }

    #[test]
    fn a_vertical_click_mounts_on_the_floor_or_ceiling_and_a_horizontal_one_on_the_wall() {
        assert_eq!(clicked(Direction::Up), Clicked::Up);
        assert_eq!(clicked(Direction::Down), Clicked::Down);
        assert_eq!(clicked(Direction::North), Clicked::North);
        assert_eq!(clicked(Direction::South), Clicked::South);
        assert_eq!(clicked(Direction::East), Clicked::East);
        assert_eq!(clicked(Direction::West), Clicked::West);
    }

    #[test]
    fn a_face_normal_names_its_direction_and_a_non_axis_is_refused() {
        assert_eq!(direction([0, 1, 0]), Some(Direction::Up));
        assert_eq!(direction([0, -1, 0]), Some(Direction::Down));
        assert_eq!(direction([0, 0, -1]), Some(Direction::North));
        assert_eq!(direction([0, 0, 1]), Some(Direction::South));
        assert_eq!(direction([-1, 0, 0]), Some(Direction::West));
        assert_eq!(direction([1, 0, 0]), Some(Direction::East));
        assert_eq!(direction([1, 1, 0]), None);
    }

    #[test]
    fn every_direction_has_the_sdk_face_of_the_same_name() {
        for (direction, face) in [
            (Direction::Down, BlockFace::Down),
            (Direction::Up, BlockFace::Up),
            (Direction::North, BlockFace::North),
            (Direction::South, BlockFace::South),
            (Direction::West, BlockFace::West),
            (Direction::East, BlockFace::East),
        ] {
            assert_eq!(block_face(direction), face, "{direction:?}");
        }
    }
}
