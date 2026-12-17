# Laser Bridges & Doors — port notes

Ported from **Laser Bridges & Doors 6.3** (`Mars-The-Planet/Laser-Bridges-And-Doors`, **MIT**),
branch `1.21.1`, commit `792de13e5acb5ba1f650a1b1de46bf7b43c6a620` (2026-10-31). Minecraft Java
1.21.1 NeoForge, the exact ATM10 jar `laserbridges-1.21.1-neoforge-6.3.jar` (SHA-1
`6f3ec7b8e77450ed0a0865e3ca646ab41464adf3`); provenance in
[`_shared/carry-work/laserbridges/SOURCE.md`](../_shared/carry-work/laserbridges/SOURCE.md).
The upstream Java was read for behaviour only; this is a clean-room Rust rewrite.

**Licence: MIT → rank 0.** Local-only until the maintainer approves publishing (ARCHITECTURE.md §8).
Queue: core mechanics, no required ATM10 parent.

**Class + tier:** `content` · `machines` (the ledger row). Both slices are the block-state/redstone
half of the tier: no block entity is needed, and the receivers' redstone output is now shipped as a
block part (`block_signal` / `is_signal_source`), so what remains machine-shaped is the dispenser dye
path and the dye interaction, both deferred rather than pretended.

**Status: slice 2 implemented and verified in-game** — the two receivers
(`laser_attached_receiver`, `laser_attached_receiver_fence`) now ship beside slice 1's four sources
and two beams: they power on the laser block (or powered source) in front of them, copy its colour,
emit light only while powered, answer a redstone signal on every face but the one they hang from
(the direct signal on the face they look into), and are attached blocks with the same sturdy-support
rule. **0.2.1** also repoints the package at pin `0a875da` and removes the powered-light deviation
with the pin's `state_light`.

**Package (0.2.1):** one flat SDK `.hmod` (`horizon-mod.toml`, `api = "0.2"`, code and content in the
same archive) — [`laserbridges.hmod`](laserbridges.hmod), 77,460 B, 84 entries, SHA-256
`192d58ff59c5…3656` (see [Slice 2](#slice-2--the-receivers-021-2026-11-21) for the measured ladder).
The retired `.hnmod` tree is kept as evidence at
[`_shared/evidence/laserbridges/retired-hnmod-0.1.0/`](../_shared/evidence/laserbridges/retired-hnmod-0.1.0/).
How the glue was rewritten: [Migration to the SDK format](#migration-to-the-sdk-format-020-2026-11-18).

## Migration to the SDK format (0.2.0, 2026-11-18)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70; the registry closed every `.hnmod` submission
with one reason) replaced the native container with a **flat `.hmod`**: `horizon-mod.toml`
(`api = "0.2"`) + `Cargo.toml` + `src/lib.rs` (one `impl mod_api::Hooks`) + `assets/` + `data/`, built
by the launcher against the pinned game build. Pins: SDK/nightly
**`0b14f8acfd97fa2c750e42795249dcc981178ca4`**, mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, for 26.3. This supersedes closed PR **#805**.
Reference recipes: `ports/imfast/notes.md` (the 12-step original) and `ports/naturesaura/notes.md`
(blocks, parts, a content half at the root).

**Order done in this job:** the retired paths were moved to evidence *before* the first build (the
packer refuses a root holding a retired package path), `runtime.rs` was copied with `cp` and proved
with `cmp` + `sha256sum`, `cargo test` ran on the new crate with **no glue** (15/15 runtime tests
green), and only then was `src/lib.rs` written — with the pure helpers stubbed as `todo!()` so the
glue's first run was **red** (8 failed, `not yet implemented`), then green (23 passed).

### File map (old → new)

| Old `.hnmod` layout | New SDK package |
|---|---|
| `horizon-mixin.toml` (`[mod]`, `[compatibility]`, 2 `[[module]]`, 5 `[[injection]]`) | `horizon-mod.toml` (id/name/version/description/authors/api/side/capabilities + `[native]` game/horizon/mixins) |
| `Cargo.toml` (`[lib] path = "mixins/laserbridges/runtime.rs"`, `[workspace] members = ["tools/audit"]`) | `Cargo.toml` (`[lib]` default `src/lib.rs`, one dependency: `horizon-mod-api` from `.horizon/sdk/`, `publish = false`) |
| `mixins/laserbridges/runtime.rs` (crate lib *and* injected module) | `src/runtime.rs` — **byte-identical** (`ec94f3be…cd94a`), `pub mod runtime;` at the crate root |
| `mixins/laserbridges/support.rs` (the `laserbridges_state` module: queue, parse, generate) | `src/lib.rs` — the private helpers (`Source`, `Job`, `Jobs`, `parse`, `generate`, `classify`) and the `Mutex` queue |
| 5 per-hook helper `.rs` files (`placement.rs`, `neighbor.rs`, `changed.rs`, `tick_post.rs`, `embedded_content.rs`) | methods of `impl Hooks` / a `BlockPart`; no per-hook files |
| `content/` (`assets/`, `data/`, its own `horizon-mod.toml`, the built `laserbridges.hmod`) | package root: `assets/`, `data/`; the content manifest merges into the root one; no separate content archive |
| `mixins/laserbridges/data/laserbridges-content.hmod` + `embedded_content.rs` (the AE2 write-out) | **gone**: one package carries code and content, so there is nothing to embed or append to the dev list |
| `compatibility.json`, `rust-toolchain.toml` | **gone**: `[native]` in `horizon-mod.toml` is the pin, the launcher's toolchain builds |
| `tools/horizon.py`, `tools/package.py`, `tools/ladder-embed.sh`, `tools/hmod-load.sh`, `tools/notice.py`, `tools/audit/` | **gone** (moved to evidence); the ladder is `cargo test` + `cargo horizon-mod build/check/fits` |
| `laserbridges-0.1.0.hnmod` (the 0.1.0 artifact) and `laserbridges.hnmod` (an auxiliary byte-identical copy, written 8 min later by the packaging step) | `laserbridges.hmod` (62,787 B, 63 entries) |

**Kept and updated:** `tools/gen_content.py` and `tools/patch_content.py` (now write/read the package
root instead of `content/`), `tools/e2e.sh` (now launches a launcher-built game; `GAME=`,
`CONTROL_GAME=`, `SELFTEST=1`), `FINDINGS.md`, `VALIDATION.md`, this file, `LICENSE`,
`LICENSE-NOTICE.md` (new), `README.md` (rewritten for 0.2.0).
**Retired into evidence:** `mixins/`, both `.hnmod` files, `compatibility.json`,
`rust-toolchain.toml`, `Cargo.lock`, the old `AGENTS.md` (it told readers to open `compatibility.json`
and run `tools/horizon.py`), `content/` (assets/data were *moved* to the root; the old manifest, the
built 42,865 B content `.hmod` and `content/target/` stayed behind as evidence), and the tools above.

### Hook → SDK table

| Old `[[injection]]` / helper | New place | Mapping notes |
|---|---|---|
| `state-for-placement` (`placement.rs`: clicked face → `face`/`facing`) | `BlockPart::state_for_placement` on `SourcePart`, attached to the four source blocks by `Registrar::block_part` in `Hooks::register` | the part is per block, so the game asks it only for our sources; `event.context.face`/`.yaw` are the old `PlacementContext`, and `level.state_with_property` builds the state |
| the attached sources' sturdy-support requirement (was inside `placement.rs`) | `Hooks::use_item_on_block`, `UsePhase::ItemBeforeBlock`, `Flow::Cancel` + `InteractionResult::Fail` | **moved, not dropped**: the placement moments get only `&dyn LevelHost`, which has no sturdy-face read; the pre-block use moment has the host and `LevelRef::block_face_sturdy` (`SupportType::Full`, upstream's 3-arg `isFaceSturdy`) |
| `neighbor-changed` (`neighbor.rs`) | `BlockPart::neighbor_changed` on `SourcePart` | a block-scoped part hook: it fires only for our sources, so the old `parse(..).is_none()` guard is gone; it queues the position for the next tick |
| `block-changed` (`changed.rs`) | `Hooks::block_changed` (global, `level: &dyn LevelHost`) | `event.old`/`.new` are `BlockState`s; `level.state_block(..)` names them and `change()` decides. The *old state* rides in the job, because this moment has no metadata service to read its `face`/`facing`/`color` |
| `level-tick-post` (`tick_post.rs`) | `Hooks::level_tick_post` (`HostSide::Server`, `event.level: LevelRef`) | reads `best_neighbor_signal`, writes `powered` and the beam through `LevelRef::{set_block,destroy_block}` with `NEIGHBORS \| CLIENTS` (`UPDATE_ALL`); metadata from `host.block_states()` |
| `embedded-content` (`content_root` HEAD) | **none** | `assets/` + `data/` are loaded because they are in the same package |
| `[[module]] runtime` / `[[module]] state` | `pub mod runtime;` / private items in `src/lib.rs` | the queue is `static JOBS: Mutex<Option<Jobs>>`, as 0.1.0's `static STATE` was: a block part has no route to the mod value the macro boxes |

No hook, method or capability of the retired bundle is left homeless except `embedded-content`,
which the format deletes. Nothing new was invented: the `use_item_on_block` home is the SDK's own
pre-block, cancellable moment for placement.

### Package and ladder (measured 2026-11-18)

Every step ran in a `ports/tools/build-slot.sh` lease with `BUILD_LOCAL=1` and `CARGO_INCREMENTAL=0`,
directly in the port (`build-slot.sh` still speaks the retired `tools/horizon.py` ladder, so it is
used as the slot guard), no `--target-dir`.

| Check | Command | Result |
|---|---|---|
| Runtime tests, before any glue existed | `cargo test` | **15 passed**, 0 failed (`evidence/laserbridges/sdk-test-runtime.log`) |
| Glue first red | `cargo test` with the helpers as `todo!()` | **15 passed, 8 failed** — every failure `not yet implemented` (`sdk-glue-red.log`) |
| Tests after the glue | `cargo test` | **23 passed**, 0 failed (`sdk-test.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** (`sdk-clippy.log`) |
| Formatting | `cargo fmt --check` (not `--all`) | clean, exit 0 (`sdk-fmt.log`) |
| Package | `rm -f Cargo.lock && cargo horizon-mod build` | `target/horizon-mod/laserbridges.hmod` (`sdk-build.log`) |
| Registry check | `cargo horizon-mod check laserbridges.hmod` | exit 0: `laserbridges 0.2.0 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)`, **62,787 B**, SHA-256 `f8820b1a…8ed8`, unsigned (`sdk-check.log`) |
| Fits the pinned build | `cargo horizon-mod fits laserbridges.hmod --build nightly` | `0b14f8a  made for`, exit 0 (`sdk-fits.log`) |
| Same package twice | a second `rm -f Cargo.lock && cargo horizon-mod build` | 62,787 B, `f8820b1a…8ed8` both times (`sdk-build-second.log`, `sdk-sha256.txt`) |
| `runtime.rs` untouched | `unzip -p laserbridges.hmod src/runtime.rs \| sha256sum` | `ec94f3be…cd94a` = the retired file (`sdk-runtime-sha256.txt`) |
| Carried content unchanged | size + sha256 of all 55 carried files vs the retired copy | identical lists (`sdk-content-carry.txt`) |
| Contents | `unzip -l laserbridges.hmod` | **63 entries**: 35 `assets/`, 20 `data/`, `src/lib.rs`, `src/runtime.rs`, `horizon-mod.toml`, `Cargo.toml`, `README.md`, `LICENSE`, `LICENSE-NOTICE.md`, `uses.json`; **no `Cargo.lock`** (`sdk-entries.txt`) |

`uses.json` (in the package, `sdk-uses.json`, summarised in `sdk-uses-summary.txt`): **183 entries** —
5 hooks (`block_changed`, `level_tick_post`, `neighbor_changed`, `state_for_placement`,
`use_item_on_block`) with their fields, 2 parts (`block`, `item`), `Hooks::register`,
`BlocksRegistrar::block_key`, `Registrar::block_part`, the `LevelRef` handles (`block`, `block_state`,
`set_block`, `destroy_block`, `best_neighbor_signal`, `block_face_sturdy`, `dimension`), the
`BlockMetadata` reads (`name`, `property`, `with`) and `BlockState::of`, `HostBlockStates::block_states`,
`KeysHost::block_key`, `EntitiesHost::level`, the `registries` capability, 2 macros and 16 traits.

### Traps this migration hit (new to this port)

1. **`host.block_states()` needs `HostBlockStates` imported.** It is an extension trait
   (`impl<H: Host> HostBlockStates for H`), so without the import the compiler suggests
   `block_state_string` and the error looks like a missing method.
2. **`BlockState` cannot be built in a test.** `BlockKey`'s field is crate-private and only the
   registry makes keys, so a unit test can never hold a `BlockState`. Any decision a test must see
   has to be lifted off it: `change(old, new)` answers `Change::{Nothing,Evaluate,Clear,Replace}`
   over `Source` values, and the hook attaches the old state afterwards.
3. **`event.cancellation_result` is `&mut InteractionResult`**, not a field to assign: write
   `*event.cancellation_result = …`.
4. **A block part's placement moments get `&dyn LevelHost` only** — no `Host`, no
   `LevelRef::block_face_sturdy`. `state_for_placement`'s `Some(None)` (upstream's `null`) therefore
   cannot test the support, and `can_survive` cannot either; the check lives in
   `Hooks::use_item_on_block` (`UsePhase::ItemBeforeBlock`), whose `HostSide` has the level and the
   sturdy read. The observable outcome is upstream's: nothing placed, the stack kept.
5. **`block_changed` has no metadata service** (`level: &dyn LevelHost`), so the removed source's
   `face`/`facing`/`color` cannot be parsed there. The job carries the old `BlockState` (a
   process-local key + ordinal, valid for the tick) and `level_tick_post` parses it through
   `host.block_states()`.
6. **`Host::level(dimension)` is declared on `EntitiesHost`**, not `LevelsHost`; that is the only way
   from a dimension id to a `LevelRef` in the use hook.
7. **`DimensionKey` is opaque**: only `.id(host)` names it. The queue is keyed by that string, and
   `LevelDimension::key().id()` (the block moments) gives the same ids, as 0.1.0's
   `dimension_name()` did.
8. **The packer does not pack this file.** The 63 entries carry `README.md` and the licences but not
   `notes.md`/`FINDINGS.md`/`VALIDATION.md`, so those stay repository documents; nothing important
   may live only in them.

### Gaps (the migration closes none and adds two records)

> Slice 2 (0.2.1) closed item 1 and the light half of item 3; see
> [Gaps after slice 2](#gaps-after-slice-2).

1. ~~The two receivers (`laser_attached_receiver`, `laser_attached_receiver_fence`).~~
2. Dyeing a source (upstream's `useItemOn` with a dye, and the dispenser's dye behaviour).
3. The `laserbridges:on`/`off` playback (carried sounds, never played).
4. `config/laserbridges.json` (`max_length`, `blocks_cut_through_by_lasers`): both are constants.
5. A colour change mid-line strands the far cells (upstream's exact-state test, kept deliberately).
6. The beams are unbreakable like upstream (bedrock template), so there is no drop or
   break-progress path.
7. **No 0.2.0 in-game run.** `horizon-launcher` is not installed here, so no game carrying this
   package can be built; `tools/e2e.sh` is updated for a launcher-built game and its 0.1.0 logs are
   historical (the rules they exercised are `runtime.rs`, byte-identical). A behaviour claim for
   0.2.0 waits for that run.
8. The support refusal now fires at the use moment rather than inside `getStateForPlacement`
   (trap 4); if a future SDK hands placement a host, it should move back.

### Changelog for the resubmission (supersedes #805)

> Supersedes #805, closed with the `.hnmod` retirement (Horizon's mod-API merge #16941, launcher
> ≥ 0.2.70). 0.2.0 is the flat SDK package: `api = "0.2"`, one `impl Hooks` in `src/lib.rs`, the
> content at the package root, `[native]` pinned to nightly
> `0b14f8acfd97fa2c750e42795249dcc981178ca4` and mixins
> `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. What is new for `api = "0.2"`: the five
> retired injections became four typed moments — `block_changed`, `level_tick_post`,
> `BlockPart::neighbor_changed`, `BlockPart::state_for_placement` — plus one `use_item_on_block`
> check that keeps the attached sources' sturdy-support rule (the placement moment cannot read a
> sturdy face); the embedded-content write-out is gone because code and content are one package; the
> per-hook helper files and the `state`/`runtime` module plan are gone. `src/runtime.rs` and its 15
> tests are unchanged, byte for byte. Package: 63 entries, **62,787 B**, SHA-256
> `f8820b1a85a47b85bc88964ae77ed13083e86b707ea696c007957d508d9b8ed8`; `check` and `fits` exit 0; a
> second build is byte-identical. No 0.2.0 in-game run: the launcher is not installed here (gap 7).

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

## Slice 2 — the receivers (0.2.1, 2026-11-21, pin `0a875da`)

**The gap it closes** — `notes.md` Gaps item 1 and `FINDINGS.md` gap 1, verbatim:

> The two receivers (`laser_attached_receiver`, `laser_attached_receiver_fence`): blocks, models,
> textures, lang, recipes and their redstone output (`is_signal_source` + `block_signal` + the
> colour copy from the beam in front).

**Why this family, and why it fits `machines`.** It is the last large family in the jar and the one
that turns the mod from "a beam appears" into "a beam does something": redstone in, a laser, redstone
out. The ledger's tier is `machines`, whose shape is "content + use/place/break/tick hooks, block
entities, menus, capabilities" — a receiver is content plus a block *part* (`block_signal`,
`is_signal_source`) and the same deferred write the sources use (`level_tick_post`), with no block
entity, menu or renderer. A block entity here would be over-building; a plain content block without
the part would be the "registers, so it must work" illusion.

The other candidates were rejected on evidence, not taste: dyeing needs `use_item_on_block` with a
dye and only sets a `color` state whose texture tint has no client equivalent at this pin (a state
change a player cannot see — the wrong thing to spend a slice on before the visible family); the
on/off sounds are a carried asset the pin cannot play (`native_play_sound` takes vanilla events); the
config file is a `data`-shaped feature behind a `machines` port, and it would change `max_length`
without any behaviour the receiver slice does not already prove.

### The rule (pure, `src/runtime.rs`)

`IReceiverBlock.updateState` / `handleGetSignal` / `handleGetDirectSignal` (upstream files read:
`blocks/receiver/{IReceiverBlock,AbstractAttachedReceiverBlock,BridgeAttachedReceiverBlock,
FenceAttachedReceiverBlock}.java`, commit `792de13`):

- `look(face, facing)` — the cell a receiver reads: `floor → up`, `ceiling → down`, `wall → facing`
  (upstream's `dir`).
- `Front::{Laser{colour}, PoweredSource{colour}, Other}` — what it finds there: a laser block, a
  *powered* source, or anything else.
- `receiver_state(powered, colour, front)` / `receiver_update(...)` — a receiver is powered by a
  laser or powered source and carries that block's colour; otherwise unpowered with the colour it
  already had (upstream assigns `color` only inside the match). `receiver_update` returns `Some`
  only when the pair moves, so a settled receiver writes nothing.
- `receiver_signal(powered, face, facing, asked, direct)` — 15 when powered, `0` on the face it
  hangs from (`facing.getOpposite()`), and for a direct signal only on the face it looks into.
- `state_property(state, name)` — the property of a serialized state, for the signal moment (see
  below).

### Hooks (SDK 0.2, `src/lib.rs`)

| Moment | Part / hook | What it does |
|---|---|---|
| `register` | `Registrar::block_part` | attaches `ReceiverPart` to the two receiver blocks (the game asks it only for them) |
| `state_for_placement` | `BlockPart` | `getStateForPlacement` — the same click→face/facing rule as the sources |
| `neighbor_changed` | `BlockPart` | queues the receiver for the next level tick (the level's own tick moments cannot write) |
| `block_signal` | `BlockPart` | `getSignal`/`getDirectSignal` through `receiver_signal`; the state's `powered`/`face`/`facing` are read from `level.state_string(..)`, because this moment gets only `&dyn LevelHost` (no metadata service) |
| `is_signal_source` | `BlockPart` | `true` always, as upstream's `handleIsSignalSource` |
| `level_tick_post` | `Hooks` | `evaluate_receiver`: read the front cell, write `powered`/`color` with `UPDATE_ALL` when `receiver_update` says so |
| `block_changed` | `Hooks` | a placed/replaced/removed receiver queues an evaluation (nothing to clear: its signal goes with the block) |
| `use_item_on_block` | `Hooks` | the sturdy-support rule now covers the receiver items too (`sturdy_item`) |

No new API gap: `block_signal` v1 and `is_signal_source` v1 are both stamped at `0a875da`, and the
fixtures in the SDK (`parts/blocks_fixtures/signal_game_thread.rs`) exercise the same moment.

### Red → green (TDD)

The runtime rule was written as `todo!()` stubs with its tests first, so the first run failed for the
right reason:

```
running 35 tests
test runtime::tests::a_receiver_powers_on_a_laser_and_copies_its_colour ... FAILED
...
---- runtime::tests::a_receiver_powers_on_a_laser_and_copies_its_colour stdout ----
thread 'runtime::tests::a_receiver_powers_on_a_laser_and_copies_its_colour' panicked at src/runtime.rs:260:5:
not yet implemented: receiver state
...
test result: FAILED. 26 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out
```

(`ports/_shared/evidence/laserbridges-tmp/sdk-test-receiver-red.log`; the parser followed the same
cycle: 35 passed / 1 failed, `not yet implemented: state property`, in
`sdk-test-stateparse-red.log`.) Then the implementation, then the glue, then `37 passed` — 28
`runtime::` and 9 `tests::`.

### Upstream defect fixed — the dead "is it looking into me?" test

`IReceiverBlock.updateState` computes the neighbour's direction from **its own** state:

```java
Direction laserFacing = state.getValue(ILaserGeneratingBlock.FACING);   // receiver's own state
AttachFace laserFace  = state.getValue(ILaserGeneratingBlock.FACE);
...
if (!(laserDir == dir.getOpposite())) { shouldPowered = true; color = laserColor; }
```

`laserDir` is therefore always `dir`, and `dir == dir.getOpposite()` is never true: the guard can
never fail, so every laser block or powered source in front powers the receiver — including one at
the *end* of a beam, which is the mod's main use. Read literally from `checkState` instead, the guard
would make an end-of-beam receiver dead. The port implements the effective rule ("a laser or a
powered source in front powers it and its colour is copied") and does **not** reproduce the dead
comparison; nothing a user can notice changes, and the receiver at the end of a beam works.
Worth an upstream report: the test reads `state` where it means `checkState`.

### Content

Carried byte-for-byte from the jar (`unzip -p`, same command shape as 0.2.0):

- `assets/laserbridges/blockstates/{laser_attached_receiver,laser_attached_receiver_fence}.json`
- `assets/laserbridges/models/block/{…,_powered} × 2 receivers` (4 files), `models/item/ × 2`
- `assets/laserbridges/textures/block/laser_attached_receiver{,_fence,_powered}.png`
- the jar's own two `lang` keys and the two `loot_table` entries (the pool-level `conditions` array
  converted to the 26.3 pool-level `condition` object, as 0.2.0 did for the sources)
- `mineable/pickaxe` now names the jar's six blocks (four sources + two receivers)

Written for 26.3 by `tools/gen_content.py` (audit trail for the `Block.box` tables):
`data/laserbridges/horizon/block/{laser_attached_receiver,laser_attached_receiver_fence}.json` —
the same `face`/`facing`/`powered`/`color` state set, 24 shape tuples each from
`BridgeAttachedReceiverBlock`/`FenceAttachedReceiverBlock` (a powered receiver adds the beam plane),
`strength(0.8f)`, `noOcclusion`, and **`state_light`** on `powered`; four recipes from
`CommonClass.init` (two shaped `IGI/IEI/III` and `III/IEG/III` with iron + glass + redstone, and the
two 1:1 conversion recipes); both items in the mod's creative tab; `assets/…/items/*.json` for the
26.3 item-model definition; the `uses.json` grew from 183 to 212 entries (two more hooks —
`block_signal`, `is_signal_source` — and the handles/methods they pull in).

### The powered-light deviation is closed

`ModRegistry` gives the attached sources and both receivers `lightLevel(state -> POWERED ? 10 : 0)`;
0.2.0 declared a constant `light: 10` because the schema was taken to be per-block. At this pin the
content schema has `state_light` (`properties` + `values` + `default`), so all three blocks now emit
10 only while powered and 0 otherwise. The in-game leg reads `ctl light`: unpowered `0`, powered
`a`. This removes deviation 2 from the 0.2.0 list.

### In-game leg (quoted from `e2e.log`, 0.2.1)

```
== H: a receiver on the beam powers and drives a lamp ==
block 19,100,24: ... "state":"laserbridges:laser_attached_receiver[color=0,face=wall,facing=west,powered=false]"
block 19,101,24: ... "state":"minecraft:redstone_lamp[lit=false]"
the unpowered receiver gives nothing: the lamp above it is unlit
block 19,100,24: ... "state":"laserbridges:laser_attached_receiver[color=0,face=wall,facing=west,powered=true]"
block 18,100,24: ... "state":"laserbridges:laser_block_powered[color=0,face=wall,facing=east]"
block 19,101,24: ... "state":"minecraft:redstone_lamp[lit=true]"
block 20,100,24: ... "state":"minecraft:redstone_lamp[lit=false]"
the receiver powered on the beam, its colour is 0, and the lamp above it lights while the one behind stays dark
unpowering the source clears the beam and the receiver's signal with it
block 18,100,24: ... "state":"laserbridges:laser_block_powered[color=5,face=wall,facing=east]"
block 19,100,24: ... "state":"laserbridges:laser_attached_receiver[color=5,face=wall,facing=west,powered=true]"
the receiver copied the beam's colour 5
block 19,100,24: air
block 19,101,24: ... "state":"minecraft:redstone_lamp[lit=false]"
breaking the receiver drops its signal
== I: a receiver facing away from the beam stays off ==
the beam is one cell behind the receiver, which looks the other way and stays unpowered
== J: a powered source in front powers a receiver, an unpowered one does not ==
an unpowered source in front does not power the receiver
the same source powered by redstone does
with the redstone gone the pair stays on: the receiver signals the source it looks into
breaking the receiver breaks the loop: the source loses its 15 and the lamp above it goes out
== K: the receivers and the attached sources emit light only while powered ==
unpowered attached source light: 0
powered attached source light: a
powered receiver light: a
unpowered receiver light: 0
== L: the receivers take their facing from the click and refuse a thin support ==
receiver place reply: {"block":{"block":"laserbridges:laser_attached_receiver",..."state":"...[color=0,face=wall,facing=west,powered=false]"}...}
the fence refused the mount and kept the stack; the stone accepted it
== M: every carried recipe crafts in a crafting table ==
  result: {"count": 1, "item": "laserbridges:laser_attached_receiver", "slot": 200}
  crafted 1 laserbridges:laser_attached_receiver, ingredients consumed
  ... (12 recipes)
PASS: all 12 carried recipes craft in a crafting table, each makes its declared item and consumes its ingredients
== N: a broken receiver and source drop themselves ==
receiver drops on the ground: 1, in the inventory: 1
source drops on the ground: 1, in the inventory: 0
168 declared states accepted (168: 8 blocks x face x facing), and a colour-15 source binds
PASS: ... EXIT:0
```

Controls inside the run: the unpowered receiver, the receiver facing away, the unpowered source in
front, the lamp on the excluded face, the cleared beam and the fence click each hold the value the
powered run inverts; `SELFTEST=2` flips the receiver's `powered` assertion and the run fails at it
(`FAIL: expected powered=false at 19,100,24, got ...powered=true`, `EXIT:1`); `SELFTEST=1` fails at
the beam assertion; `CONTROL=1` runs the receiver leg on the unmodded Nightly game and fails at the
receiver id (`got {"block":"minecraft:stone"}`), so the leg is not vacuous.

**A latch, recorded not "fixed":** a receiver gives 15 on every face but the one it hangs from, so a
receiver looking into a *source* also signals that source; with the redstone removed the pair holds
itself on (see phase J). That is upstream's own `getSignal` (the exclusion is the hanging face, not
the front), so the port keeps it and the leg proves the way out: breaking the receiver drops the
source and the lamp. Not a defect — a redstone design choice; noted here so it is not "reported" as
one.

### Coverage (parity rule, ruling 2026-11-20)

| Family (from the jar) | State | Where it is proved |
|---|---|---|
| four sources: place, state set, redstone control, beam geometry, walkability | tested | phases A–E, F (states) |
| two laser blocks (unbreakable, light 10, collider) | tested | phases B, D, G (no item), F (states) |
| **two receivers: blocks, states, shapes, models** | tested | phases F (168 states), H–L |
| **receiver redstone output (`block_signal` / `is_signal_source`)** | tested | phase H (lamp above lit / lamp behind dark), J |
| **receiver colour copy** | tested | phase H (colour 5) |
| **receiver light (powered only)** | tested | phase K (`ctl light` 0 / a) |
| **attached sources' light (powered only)** | tested | phase K (0 / a) |
| **attached support requirement (sources and receivers)** | tested | phase L (fence refused, stone accepted, stack kept) |
| **all twelve carried recipes** | tested | phase M (`tools/craft_recipes.py`, each output + count + consumed ingredients) |
| **loot tables (sources and receivers)** | tested | phase N (survival break, drops on the ground) |
| `mineable/pickaxe` tag | not testable, inert | carried as the jar lists it (four sources + two receivers); no block sets `requires_tool`, so membership changes nothing the game exposes — `check_261_dialect.py` sees every block in the tag |
| sounds `laserbridges:on`/`off` | tested | phase P (`ctl status` `.heard` windowed deltas: unpowered evaluation only `off`, powered generation only `on`, source removal `off`) |
| `onRemove` `minecraft:block.metal.break` | tested | phase R (placement delta 0; removal +1 with the clear generation's `off`; beam-kind replace +1) |
| piston-moved sources | tested (evidence-only, 0.2.6 bytes unchanged) | phase T (powered up-push: metal_break +1, source lands powered with beam rebuilt, old line air; unpowered east push builds none; powered along-axis push refused by the immovable beam, metal_break +0) |
| dyeing a source/receiver (`useItemOn` with a dye) | tested | phase O (stick leaves colour 0; red dye sets 14, lime sets the receiver to 5; survival consumes one) |
| off-hand dye (second try) | tested | phase S (stick main + red dye offhand 504: colour 14, offhand 2->1 in survival; stick offhand leaves colour 0) |
| `Stats.ITEM_USED` on dye | tested | phase S (`minecraft.used:minecraft.red_dye` scoreboard delta 0->1 on the off-hand dye; awarded on every successful dye, both hands) |
| dispenser dye behaviour | tested | phase O (`dispense_method` on the sources: a blue-dye dispenser sets colour 11, a stick dispenser leaves 0) |
| block tint (`tintindex: 0` faces) | tested | phase O screenshot: the colour-14 laser plate renders red (39,975 centre-crop red pixels; frame read-opened, sha recorded in slice 3) |
| `config/laserbridges.json` (`max_length`, cut-through list) | tested | phase Q (Server config placed post-launch: max_length=5 fills offsets 1..4, offset 5 air; short_grass unlisted stops the line and survives; listed fern cut) |
| a colour change mid-line strands the far cells | tested (kept) | phase H changes colour with the beam off and says why |
| receiver→source latch | tested (kept) | phase J |
| piston-moved source | not ported | gap 7 (no piston hook; upstream has none either) |
| worldgen / biomes / structures / commands / multiblocks / machines | n/a | the mod has none; class `content`, no block entity |

### Ladder and artifact (0.2.1, pin `0a875da`)

Every step through `ports/tools/build-slot.sh` (`BUILD_LOCAL=1`, `CARGO_INCREMENTAL=0`), no bare
`cargo`, no `--target-dir`.

| Step | Command | Result |
|---|---|---|
| repin | `cargo horizon-mod update` | `Laser Bridges & Doors, from 0b14f8a to 0a875da: none of the 183 items it uses changed.` / `Pinned to Horizon 0a875da…`; `.horizon/sdk` refetched (`SDK 0a875da (build 0a875da…)`) |
| baseline at the pin | `cargo test --offline` | 23 passed (`sdk-test-baseline.log`) |
| runtime first (red) | the same, with the receiver helpers as `todo!()` | **26 passed, 9 failed**, every failure `not yet implemented: receiver …` (`sdk-test-receiver-red.log`) |
| tests | `cargo test --offline` | **37 passed, 0 failed** (28 `runtime::`, 9 `tests::`) — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check` | `FMT_EXIT:0` — `sdk-fmt.log` |
| build 1 | `rm -f Cargo.lock && cargo horizon-mod build` | `SDK 0a875da…`, package built (`sdk-build.log`) |
| build 2 | the same again, lock removed | `CMP:identical` (`sdk-build-second.log`) |
| registry check | `cargo horizon-mod check laserbridges.hmod` | `laserbridges 0.2.1 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **77,460 B**, SHA-256 `192d58ff…3656`, unsigned (`sdk-check.log`) |
| fits the pin | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, exit 0 (`sdk-fits.log`) |
| fits another build | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, exit 0 (`sdk-fits-other.log`) |
| gate | `python3 ports/tools/verify-sdk-package.py laserbridges` | **1/1** |
| game | `launcher-game.sh build laserbridges` | `Compiling laserbridges (1 of 1)` |
| in game | one leased `tools/e2e.sh` + `CONTROL=1` + `SELFTEST=1` + `SELFTEST=2` | `PASS`+`EXIT:0`, `FAIL`+`EXIT:1` ×3 (`laserbridges-e2e/`) |
| log gate | `check-e2e-logs.py laserbridges-e2e --strict` | `logs=4 ok=4`, exit 0 |

Artifact: **77,460 B**, SHA-256 `192d58ff59c5fa038cefa8dcdc0dcfccb0ad71189ce376fd4e29af707b983656`,
**84 entries**, no packed `Cargo.lock` (`sdk-entries.txt`, `sdk-sha256.txt`; the delivered file and
the game build were made from the same manifest and sources).

`check_261_dialect.py` reports 12 offenders, all of them the two *unverified* shapes from HANDOVER
§9d item 13 (`bonus_rolls`, `rolls: 1.0`) on the six block loot tables — the shipped form is the one
the in-game loot leg (phase N) proves works, so it is left alone rather than churned; the three
game-confirmed-fatal shapes are absent (recipe ingredients are bare strings, the loot condition is a
pool-level object, every `requires_tool:false` block is in `mineable/pickaxe`).

### Gaps after slice 2

1. Dyeing a source or a receiver (`useItemOn` with a dye, `Stats.ITEM_USED`, and the dispenser's dye
   behaviour): the `color` state is settable by `setblock`, but no interaction hook sets it and the
   carried models' `tintindex: 0` has no client tint handler here.
2. `laserbridges:on`/`off` playback: carried, never played (the pin's `native_play_sound` takes
   vanilla sound events).
3. `config/laserbridges.json`: `max_length` (15) and `blocks_cut_through_by_lasers` are constants.
4. A colour change under a live beam strands the far cells (upstream's exact-state test, kept), and a
   receiver facing a source latches (upstream's `getSignal`, kept).
5. Piston-moved sources are not hooked.
6. **Slice 3 candidate:** dyeing (the only remaining *content* interaction) with the tint recorded as
   a client-side gap, or the config file — see the Next-slice line in the report.

### Changelog for 0.2.1

> 0.2.1 adds the two receivers (`laser_attached_receiver`, `laser_attached_receiver_fence`) that make
> a beam a redstone signal source: they power on a laser block or powered source in front of them,
> copy its colour, emit light only while powered, answer 15 to their neighbours (0 on the face they
> hang from; the direct signal only on the face they look into) and are attached blocks with the
> sturdy-support rule. All twelve carried recipes are crafted in a real crafting table by the in-game
> leg. Repointed to nightly `0a875da` (mixins `e59da90…`, unchanged); the attached sources' and
> receivers' light is now per-state (`state_light`), closing the constant-light deviation. 84
> entries, 77,460 B, SHA-256 `192d58ff…3656`; `check` and both `fits` runs exit 0.

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

## Slice 1 boundary

In scope:

- the four sources `laser_source_block`, `laser_source_fullblock`,
  `laser_fence_source_block`, `laser_fence_source_fullblock` with the upstream state set
  (`face` × `facing` × `powered` × `color`) and their upstream outlines/powered outlines;
- the two beams `laser_block_powered` and `laser_fence_powered` (unbreakable, light 10, thin
  collidable plates) that the sources write and clear;
- `getStateForPlacement` (clicked face → `face`/`facing`, plus the attached variants' sturdy-support
  requirement), `generateBridge`'s line (length, cut-through blocks, obstruction stop, shrinking
  tail clear), the powered state, and clearing the beam when the source is broken or replaced;
- carried content: models, blockstates, textures, sounds, lang, loot, the pickaxe tag, the six
  container recipes and a creative tab.

Out of scope (see Gaps): the two receivers, dyeing, the on/off sounds at runtime, the dispenser dye
behaviour, the config file.

## Behaviour (from `FINDINGS.md`)

`generateBridge` walks `i = 1 .. max_length-1` from the source along its face/facing with
`length = (max_length / 15) * power` (truncated), cuts through air/grass/fern/dead-bush, stops at
anything else, places the laser block while `i < length` and clears its own kind beyond it. A full
signal fills 14 cells; a signal of 1 fills none. The wall-mounted bridge source lays a horizontal
plate whose top is exactly half a block above the course (walkable); a floor/ceiling source lays a
thin vertical wall (the "door"/"fence").

## Hooks (0.1.0, retired `.hnmod`) — HISTORICAL, see the SDK table above

| Hook (API) | Helper | What it does |
|---|---|---|
| `state_for_placement` (1) | `placement.rs` | `getStateForPlacement`: the clicked face picks floor/ceiling/wall and the facing; an attached source answers `None` without a sturdy support |
| `neighbor_changed` (6) | `neighbor.rs` | a source's redstone input may have moved → queue it |
| `block_changed` (7) | `changed.rs` | a placed/replaced source → evaluate; a removed or replaced one → clear the beam its old state left |
| `level_tick_post` (23) | `tick_post.rs` | read `native_neighbor_signal` (96), set `powered`, write the line through `native_set_block` (24) |

Why the tick: `native_neighbor_changed`/`native_block_changed` are `&self` on `GameLevel` and cannot
write; see `FINDINGS.md` §"Why the port defers to `level_tick_post`".

## Runtime and glue split (0.1.0) — HISTORICAL for the glue; `src/runtime.rs` is unchanged

- `mixins/laserbridges/runtime.rs` — the pure crate `lib` and the injected
  `crate::game::laserbridges`: `Face`, `Facing`, `Beam`, `Clicked`, `Cell`, `Write`,
  `length()`, `Beam::offset()`, `plan()`, `placement()`, `horizontal()`. 15 unit tests.
- `mixins/laserbridges/support.rs` — the injected `crate::game::laserbridges_state`: the source
  table, the state parser, the per-tick job queue, the world reads and the writes.

## Deliberate deviations (all recorded)

1. **One tick of latency** between a redstone change and the beam (the pin's neighbour hooks cannot
   write); the second pass writes nothing, so the beam settles after one tick.
2. ~~Attached sources glow at light 10 while unpowered~~ — **closed in 0.2.1**: the pin's content
   schema has `state_light`, so the attached sources and the receivers emit 10 only while powered
   (phase K of the in-game leg reads `ctl light` 0 / a).
3. ~~Colour is state-only: no dye hook, so every beam is colour 0 and the carried models' tint is
   not applied~~ — **closed in 0.2.2 (slice 3)**: dye clicks, the dispenser dye path and the
   block tint (`register_block_tint_sources`) are implemented and proved in game (phase O).
4. ~~Sounds carried but not played~~ — **closed in 0.2.3 (slice 4)**: `generate()` plays
   `laserbridges:on`/`off` at the source via `LevelRef::play_sound` (the pin sends a
   non-`minecraft:` event by name; phase P reads the deltas in `ctl status` `.heard`).
5. **Cut blocks drop** through `native_machine_destroy_block` (upstream's `destroyBlock(pos, true)`);
   a cut *air* cell is a no-op, as upstream's call is.
6. ~~`max_length` and the cut-through list are constants~~ — **closed in 0.2.4 (slice 5)**:
   a registered `Server` config (`laserbridges.json`) supplies both, re-read on reload;
   the compiled defaults are upstream's shipped values and apply until a read succeeds.
7. A source moved by a piston is not hooked (no piston hook is used); its beam would stay.

## Gaps

> The list below is the **0.2.0 state**, kept as history. Slice 2 closed item 1 and item 3's light
> half; the live gap list is [Gaps after slice 2](#gaps-after-slice-2).

1. ~~The two receivers (`laser_attached_receiver`, `laser_attached_receiver_fence`): blocks, models,
   textures, lang, recipes, and their redstone output (`is_signal_source` + `block_signal` + the
   colour copy from the laser in front).~~ — **shipped in 0.2.1**, see
   [Slice 2](#slice-2--the-receivers-021-2026-11-21).
2. Dyeing a source (`useItemOn` with a dye, and the dispenser's dye behaviour).
3. `laserbridges:on`/`off` playback.
4. `config/laserbridges.json` (`max_length`, `blocks_cut_through_by_lasers`).
5. A colour change mid-line strands the far cells (upstream's exact-state test, kept deliberately).
6. Beam blocks are unbreakable like upstream (bedrock template), so there is no drop and no
   break-progress path to test.

## Embedded content — one `.hnmod` deliverable (2026-11-10) — HISTORICAL, retired format

The content half now travels **inside** the native bundle (the AE2 pattern, proved
on `charginggadgets`): the built `content/laserbridges.hmod` is carried at
`mixins/laserbridges/data/laserbridges-content.hmod`; `embedded_content.rs` writes it to
`.horizon-cache/` at start and appends it to the dev list from one `content_root`
HEAD injection (`cancellable = true`; bindings `root`, `enabled`, `dev`). One
installed `.hnmod` installs both halves, so the split content+code blocker is
gone. `tools/package.py` packs `data/` and refuses a copy that differs from
`content/laserbridges.hmod`.

Verification (2026-11-10, pin `1d63e0a`, Minecraft 26.3):
- **ladder**: `cargo fmt --check`, `clippy --all-targets -- -D warnings` (0
  warnings), `cargo test` **15 passed / 0 failed**, `horizon.py stage / check / test /
  build` all `cargo_exit: 0` (embedded tests included).
- **artifacts**: `content/laserbridges.hmod` **42,865 B**, SHA-256 `e5a1f61f0b19d3e8497637bffb9d1b735bff042342cb17a43e7dbf981d3869fb`,
  **56** entries; `laserbridges-0.1.0.hnmod` **46,093 B**, SHA-256 `0ebbd437df732eba3979c985782259ece89a5c8dbc38f2fe179b007d0c0b2867`, **10**
  entries (rebuilt locally from these sources with `tools/package.py`; a second
  run is byte-identical and `horizon-mod check --kind native-mod` passes);
  `mixins/laserbridges/data/laserbridges-content.hmod` is byte-identical to the built `.hmod`.
- **e2e with no `--dev-mod`** (`EMBEDDED=1`): `PASS` + `EXIT:0`; the run printed
  `embedded content: 42865 B, identical to content/laserbridges.hmod`.
- **control** (`e2e-control.log`, `.horizon-cache` made unusable): the sample id
  is unknown, `PASS` + `EXIT:0` - the content really comes from the bundle.
- **fail leg** (`SELFTEST=1`): `FAIL` + `EXIT:1`.
- `check-e2e-logs.py laserbridges --strict` green (all logs end `EXIT:<n>`);
  `upstream_ready.py laserbridges` -> `READY`, exit 0.

The compile ladder ran on the second build machine; the in-game legs ran locally.

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Verification (0.1.0, retired `.hnmod`) — HISTORICAL

Pin **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`** (game.rs
`64813cf4db0b9c3983d42908609bb633b9fbbc705f0c890396f940a6c7cef80f`), mixins
`5a64af938ec86b00d53d16a408aabc0038fb3e57` (schema 6). Every build/test/e2e step ran through
`ports/tools/build-slot.sh` with `CARGO_INCREMENTAL=0`; no bare `cargo`, no `--target-dir`.
Evidence: `ports/_shared/evidence/laserbridges/{runtime-test-red,runtime-test-green,unit,check,test,build,e2e,selftest,hmod-load}.log`.

### Ladder

| Step | Command (via the slot runner) | Result |
|---|---|---|
| runtime TDD (red) | `cargo test --offline` with `todo!()` stubs | **4 passed, 11 failed** — every failure `not yet implemented: beam plan / source placement / horizontal facing` (`runtime-test-red.log`) |
| runtime TDD (green) | `cargo test --offline` | **15 passed**, 0 failed (`runtime-test-green.log`) |
| fmt / clippy / tests | `cargo fmt --all --check && cargo clippy --all-targets --locked --offline -- -D warnings && cargo test --locked --offline` | exit 0, **0 warnings**, 15 passed (`unit.log`) |
| stage + check | `python3 tools/horizon.py check` | `cargo_exit: 0`, **0 warnings** (`check.log`) |
| embedded tests | `python3 tools/horizon.py test` | `test result: ok. 15 passed; 0 failed; 1240 filtered` (`test.log`) |
| fast build | `python3 tools/horizon.py build` | `cargo_exit: 0` (`build.log`) |
| e2e | `build-slot.sh e2e --job lb-1d63e0a --port ports/laserbridges -- tools/e2e.sh` | **PASS**, `EXIT:0` (`e2e.log`) |
| fail-capability | `SELFTEST=1 tools/e2e.sh` | **EXIT:1** at the flipped full-power assertion (`selftest.log`) |
| content package | `cargo-horizon-mod horizon-mod build` + `check` | 42,865 B, 56 entries, no code (`hmod` below) |
| load-check | `tools/hmod-load.sh` (shared unmodded game, `--dev-mod`) | **PASS**, `EXIT:0`, with the no-`--dev-mod` negative control (`hmod-load.log`) |
| native package | `python3 tools/package.py` | 11,042 B, 8 entries |

### In-game scenario (quoted from `e2e.log`, 0.1.0 build) — HISTORICAL

```
place reply: {"block":{"block":"laserbridges:laser_source_block","pos":[2,101,-2],
  "state":"laserbridges:laser_source_block[color=0,face=wall,facing=west,powered=false]"},"changed":true,"ok":true}
block 4,100,0: ... "state":"laserbridges:laser_source_fullblock[color=0,face=wall,facing=east,powered=true]"
block 5,100,0: ... "state":"laserbridges:laser_block_powered[color=0,face=wall,facing=east]"
block 18,100,0: ... "state":"laserbridges:laser_block_powered[color=0,face=wall,facing=east]"
block 19,100,0: air
feet y at beam: 100.5
the beam is walkable: feet at 100.5 on the plate whose top is 100.5
block 5,100,0: air
block 10,100,0: air
block 18,100,0: air
feet y at unpowered: 100.0
unpowered the beam is gone: feet at 100.0 on the floor at 100.0
block 18,100,0: ... "state":"laserbridges:laser_block_powered[color=0,face=wall,facing=east]"
re-powering builds the beam again
the plate beside the source: {"block":"minecraft:light_weighted_pressure_plate","state":"... [power=7]"}
block 10,100,6: ... "state":"laserbridges:laser_block_powered[color=0,face=wall,facing=east]"
block 11,100,6: air
a signal of 7 built 6 cells (5..10) and cleared the rest of the line
block 0,101,20: ... "state":"laserbridges:laser_fence_powered[color=0,face=floor,facing=north]"
block 0,114,20: ... "state":"laserbridges:laser_fence_powered[color=0,face=floor,facing=north]"
block 0,115,20: air
the door stands 14 cells tall (101..114)
block 0,101,20: air
block 0,114,20: air
unpowered the door opens (every cell is air again)
block 4,100,-7: ... "state":"laserbridges:laser_block_powered[face=wall,facing=north]"  (a north-facing source)
block 5,100,-6: air
a north-facing source leaves the +x line empty
block 5,100,10: air / block 10,100,10: air
an unpowered source builds nothing
block 8,100,14: "laserbridges:laser_block_powered" / block 9,100,14: "minecraft:stone" / block 10,100,14: air
the stone at x=9 stopped the beam; the cells past it stay empty
block 5,100,14: air / block 8,100,14: air
breaking the source cleared its beam
120 declared states accepted, and a colour-15 source binds
give of a beam block: {"error":"unknown item laserbridges:laser_block_powered"}
PASS: … EXIT:0
```

The controls are inside the run: the wrong-facing source, the unpowered source, the stone
obstruction and the broken source each keep a line empty that the powered run fills, and the
player's feet drop from 100.5 to 100.0 when the beam goes. `SELFTEST=1` flips the full-power
assertion and the run fails at it (`EXIT:1`), so the scenario can fail.

### Artifacts

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `content/laserbridges.hmod` | 42,865 B | `e5a1f61f0b19d3e8497637bffb9d1b735bff042342cb17a43e7dbf981d3869fb` | 56 |
| `target/laserbridges-0.1.0.hnmod` | 11,042 B | `ddb228a5a7ab6354e4ebd25bbf481e762f03d5fa7cd08675fb7c443d65a51b90` | 8 |

Load-check: the shared unmodded 1d63e0a5 game with `--dev-mod` registers all six blocks, binds
`face`/`facing`/`color`, refuses `color=16` and a `powered` property on a beam block, and gives the
source item; **without** `--dev-mod` the same ids are unknown (`Unknown block type`, `unknown
item`), so the check is not vacuous.

Harness notes: the content package was built with the pin's `cargo-horizon-mod` binary that the
`ironfurnaces` job left at `/tmp/opencode/ironfurnaces-work/cargo-horizon-mod` (same pin, so the
same content schema); `horizon-mod check` reports `laserbridges 6.3 (mod, API 0.2, both) … no code`.
A `setblock` sent through `ctl command` lands one server tick later, so the scenario waits before
reading a block back; a redstone wire cannot power these sources (see `FINDINGS.md`), so the
signal-strength case uses a weighted pressure plate.

### Upstream source read

- Repository, branch and commit as above (`gradle.properties` `version=6.3`, matching the jar).
- Files read: `Constants.java`, `ModRegistry.java`, `LaserBridgesConfig.java`, `CommonClass.java`,
  `neoforge/src/main/java/com/mars/laserbridges/LaserBridges.java`,
  `blocks/ILaserGeneratingBlock.java`, `blocks/source/{AbstractSourceBlock,AbstractAttachedSourceBlock,
  ISourceBlock,BridgeSourceBlock,FenceSourceBlock,BridgeAttachedSourceBlock,FenceAttachedSourceBlock}.java`,
  `blocks/laser/{AbstractLaserBlock,LaserBridgeBlock,LaserFenceBlock}.java`,
  `blocks/receiver/{IReceiverBlock,AbstractAttachedReceiverBlock}.java` (for the gap list), and the
  jar's `blockstates/`, `models/`, `lang/`, `sounds.json`, `loot_table/`, `mineable/pickaxe` tag.
- Behaviours extracted: the beam walk, length mapping, cut-through list, obstruction stop, tail
  clear, the powered/lifecycle rules, the shapes (1/16-unit tables), the recipe grids, the attached
  sources' support requirement, the receiver logic (deferred).
- Where the rewrite differs: the tick deferral, the constant light, the colour-only state, the
  sound/particle/tint omissions — see Deviations and Gaps.

## Mode B rebuild (2026-11-09) — artifact made provably current (HISTORICAL, retired format)

Pin unchanged; ladder + repackage + both e2e legs re-run in one lease
(`build-slot.sh e2e --job MB-laserbridges`, `CARGO_INCREMENTAL=0`).

| Step | Result |
|---|---|
| fmt / clippy `-D warnings` | exit 0, **0 warnings** |
| `cargo test --locked --offline` | **15 passed**, 0 failed |
| `horizon.py stage/check/test` | `cargo_exit: 0`, **15 passed** embedded |
| `.hmod` rebuild | **42,865 B**, `e5a1f61f…69fb`, **56 entries** |
| `.hnmod` repack | **11,042 B**, `ddb228a5…1b90`, **8 entries** |
| default / selftest | **`PASS`+`EXIT:0`** / **`FAIL`+`EXIT:1`** |

`check-e2e-logs.py laserbridges --strict` → `logs=2 ok=2`, exit 0.
`upstream_ready.py laserbridges` reports only the campaign-level split-port
blocker (one file per registry entry); no artifact, pin or evidence blocker.
The e2e script now also emits `EXIT:<status>` from its cleanup trap.

### Mode B + AE2 embedding (2026-11-10) — one listable artifact, re-verified

Pin unchanged (`1d63e0a5…` / `5a64af93…`, schema 6, `game.rs`
`64813cf4…f80f`). The session rebuilt the port from its current sources and
applied the **AE2 embedding pattern** so one `.hnmod` installs the content and
the code (the registry keeps one file per project): `mixins/laserbridges/data/laserbridges-content.hmod`
is the built `content/laserbridges.hmod` byte for byte, `mixins/laserbridges/embedded_content.rs`
compiles it in with `native_data!`, and the `embedded-content` `[[injection]]`
(`target = "horizon_client::game::mods::content_root"`, `kind = "HEAD"`,
`cancellable = true`, bindings `root`/`enabled`/`dev`) writes it to the game's
`.horizon-cache` and appends it to the dev-mod list. `tools/package.py` refuses
an embedded copy that differs from the built hmod.

All compile/e2e steps ran through `ports/tools/build-slot.sh` with
`CARGO_INCREMENTAL=0`; the ladder is the shared `tools/ladder-embed.sh`
(hmod build → embed → hnmod → fmt → clippy → test → stage/check/test/build),
evidence `ports/_shared/evidence/laserbridges/ladder-*`.

| Step | Result |
|---|---|
| `cargo fmt --all --check` / clippy `-D warnings` | exit 0, **0 warnings** |
| `cargo test --locked --offline` | **15 passed**, 0 failed |
| `horizon.py stage/check/test/build` | `cargo_exit: 0` in every step |
| `content/laserbridges.hmod` | **42,865 B**, `e5a1f61f…69fb`, **56 entries**, "no code: content only" |
| `laserbridges.hnmod` (single artifact, carries the content) | **46,093 B**, `0ebbd437…2867`, **10 entries** |
| e2e (with `EMBEDDED=1`, the shipped shape) | default **PASS + `EXIT:0`** / selftest **FAIL + `EXIT:1`** |
| `check-e2e-logs.py laserbridges --strict` | green (`logs=… ok=…`, exit 0) |
| `upstream_ready.py --copyleft laserbridges` | **READY**, exit 0 |

Fail-capability: the selftest/negative legs flip a real assertion and exit
non-zero; the embedded shape is the one the artifact ships (no `--dev-mod`), and
the e2e checks the bundle wrote its content out (or the loader reports
`content from 1 mod(s)` when the game consumes the file).

## Review repairs (PR #610, 2026-11-11) — HISTORICAL, retired format

Review: `ports/_shared/horizon-mods/reviews/pr-610-laserbridges.md` (CHANGES_REQUESTED, 2 items + addendum).

| Reviewer's item | This job |
|---|---|
| 1. artifact not staged in the registry | **orchestrator** (no write access) |
| 2. relative link and prose ending mid-sentence ("shrinking", "no drop and no") | link was already absolute; the **description is rewritten** with the four sources, the two beams, placement, the bridge generator, and the real gap list (receivers, dyeing, sounds, config, the deliberate colour-change stranding, no drop/break sound) |
| addendum: neither archive includes LICENSE/NOTICE | **fixed** by the packager (`mixins/laserbridges/LICENSE`) |
| the PR/release prose still advertises the old `c4e2c5c7…` digest | **orchestrator** (the file is the new `03342186471c…`) |

Artifact: `laserbridges-0.1.0.hnmod` **47,693 B** `03342186471cb9f70eba549fdc25ad15cd6dc362583edab3b6b44a69059a6753`
(content `laserbridges.hmod`).

## Slice 3 — dyeing, dispenser dye and block tint (0.2.2, 2026-12-16, pin `7ec3f5b`)

**Gate (quoted verbatim from this file's tail at the time):**

> 6. **Slice 3 candidate:** dyeing (the only remaining *content* interaction) with the tint recorded as
>    a client-side gap, or the config file — see the Next-slice line in the report.

Licence gate MIT rank 0 exit 0; dispatch gate `OURS on main: publish an Update, never an Add`
exit 0. Author repo `AdLf0208/laser_bridges_and_doors_fabric_forge_neoforge` exists, so the
slice ran hosted via `gh-slice.sh` on `test/github-actions-laserbridges`. Registry `main` head
version is 0.2.1, so 0.2.2 was unused. **Route decisions:** ladder `ROUTE_BACKEND=circle`
(Circle dispatch answered HTTP 403, recorded, GitHub override used for the red run); full runs
`ROUTE_BACKEND=github` (GH core 86–99%, Circle remaining 29631/30000).

**Recut:** the manifest named retired pin `0a875da`, so `repin-port.sh laserbridges --bump patch
--apply` moved it to `7ec3f5b46c…` / mixins `e59da909…` and version 0.2.1 -> **0.2.2**. No
pin-breakage fixes were needed: none of the breaking-at-this-pin items (`entity_inside`,
`living_breathe`, `server_list_ping` v2, `Block.scaffolding_collision`, `GeneralEntityCategory`,
`SceneBlock.light`, `SpecialModelPart.item_transform`) is used by this port.

**Re-gate at `7ec3f5b` (the slice-2 reasons to defer no longer hold):**

| Part | Pin surface | Verdict |
|---|---|---|
| player dye (`useItemOn` with a `DyeItem`) | `use_item_on_block` (already used for sturdy support) + player inventory writes | implemented |
| block tint | `register_block_tint_sources` + `BlockTintSource` (ARGB `color(state, metadata)`) | implemented for all 8 blocks, as upstream's `BLOCKS_REG` loop |
| dispenser dye | `dispense_method` block part (event pos = dispenser, state = faced block) | implemented on the four sources only, as upstream |
| on/off sounds | `LevelRef::play_sound` exists in surface | not this slice (separate gap row; see Next slice) |
| config file | `register_configs` / `config_loading` exist | not taken (the candidate's alternative) |

**Upstream semantics kept** (commit `792de13`, behaviour only): a dye sets `COLOR` to
`DyeColor.getId()` (white 0 … black 15) and consumes one in survival; the dispenser behaviour
dyes sources only; the tint is `getTextureDiffuseColor()` for every registered block. Deviations
from upstream, recorded: an off-hand dye click is not consumed into a colour change (main hand
only — upstream tries the off hand second); `Stats.ITEM_USED` is not awarded (no stat hook is
taken for it); the dispenser does not fire upstream's extra `GameEvent.BLOCK_CHANGE` (the
`set_block` with `UPDATE_ALL` tells neighbours as vanilla does).

### TDD

Baseline intact at the pin: **37 passed** (28 `runtime::` + 9 `tests::`). Red first, hosted
(run 49666863634, ladder): `dye_colour`/`dye_tint_argb`/`dyeable` as `todo!()` stubs —

```
test result: FAILED. 37 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
thread 'runtime::tests::every_vanilla_dye_sets_its_dye_id_and_nothing_else_does' panicked ... not yet implemented: dye colour
thread 'runtime::tests::the_tint_is_the_dyes_texture_diffuse_colour' panicked ... not yet implemented: dye tint
thread 'tests::the_sources_and_receivers_are_dyeable_and_the_lasers_are_not' panicked ... not yet implemented: dyeable block
```

(`ports/_shared/evidence/github-actions-probes/laserbridges/run-49666863634/unit.log`, EXIT:101.)
Green: **40 passed** (30 runtime + 10 lib), fmt/clippy/native-build EXIT:0 (final run
49680106322, conclusion success; an identical-bytes run 49678792103 also concluded success
before the harness `fail()` tail restatement below). Earlier attempts failed honestly and
are kept in evidence: run 49665249007 (fmt gate, and its branch workflow's
`REGFILTER_SELFTEST` env name mismatch — the template has since been fixed to `SELFTEST=1`),
run 49668817165 (`selected_slot` is `usize`), run 49670270730 (a borrowed block name + fmt),
run 49677781397 (the first tint screenshot framed the source's dark back face: 0 red pixels
in the centre crop; run 49676590209's frame was the hotbar icon, 621 false red pixels, caught
by read-opening it).

### In-game leg (phase O, quoted from run 49680106322 `e2e-human.log`)

```
a stick does not dye: the source is still colour 0
right-click on the source with red dye: {... "state":"laserbridges:laser_source_fullblock[color=14,...]"}
red dye set the source to colour 14 (DyeColor red)
right-click on the receiver with lime dye: {... "color=5" ...}
lime dye set the receiver to colour 5 (DyeColor lime)
survival right-click on the source with blue dye: {... "color=11" ..., "inventory_change":{"minecraft:blue_dye":-1}}
blue dye in the inventory: 2 before, 1 after
the survival click set colour 11 and consumed exactly one blue dye
fill the dispenser with one blue dye: {"chat":["Modified block data of 15, 100, 24"],"ok":true}
the dispenser dyed the source it faces to colour 11
a dispenser with a stick left its source at colour 0
strongly red pixels in the dye-source frame: 39975
the colour-14 laser plate renders with a red tint (39975 red pixels in the centre crop)
```

`SELFTEST=3` flips the dye assertion (expects colour 0 after red dye) inside the same script;
the hosted inverted leg (`SELFTEST=1`) failed as required:
`FAIL: expected air at 10,100,0, got {...laser_block_powered...}` restated at the log tail
(the harness `fail()` now restates its message in cleanup, after the log dump) + `EXIT:1`.
**Screenshot verdict:** the exported frame (e2e-shots-49680106322, sha256
`495564fe9758dbd4b1a912d6cbca2521d3e3ff9ffaf85d22f63671ecc72a0c86`) was read-opened: a large red
plate fills the centre (the colour-14 laser block seen from above), crosshair on it — agreeing
with the 39,975 centre-crop red pixels (the crop excludes the hotbar, whose red-dye icon
produced the first attempt's false 621). PNG deleted locally after the verdict; the sha and
manifest remain as text.

### Package (0.2.2)

`cargo horizon-mod build` twice, byte-identical: **81,286 B**, 84 entries, SHA-256
`db993627b2c4c363650abfe18174846284fe4fdd95eaacd84922d0cd33d8c6d3`; deployed to the port root.
`check`: `laserbridges 0.2.2 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, exit 0.
`fits --build 7ec3f5b…`: `7ec3f5b  made for`, exit 0. Version inside the archive: `0.2.2`.
Hosted ladder (final run 49680106322): fmt EXIT:0, unit 40 passed EXIT:0, clippy EXIT:0,
native-build EXIT:0, e2e PASS + EXIT:0, inverted SELFTEST EXIT:1.
`check-e2e-logs.py laserbridges-e2e --strict`: `logs=6 ok=6`, exit 0 (new logs
`e2e-0.2.2.log` / `e2e-0.2.2-selftest.log` copied from the hosted run).

### Gaps after slice 3

1. `laserbridges:on`/`off` playback: carried, never played. `LevelRef::play_sound` exists at
   this pin; upstream plays it in `generateBridge` at the source, 0.3 volume, 0.5 pitch,
   `BLOCKS`, on/off by computed length.
2. `config/laserbridges.json`: `max_length` (15) and `blocks_cut_through_by_lasers` are
   constants. `register_configs`/`config_loading` exist at this pin.
3. A colour change under a live beam strands the far cells (upstream's exact-state test, kept;
   a dye click on a powered source now reaches it the same way), and a receiver facing a
   source latches (kept).
4. Piston-moved sources are not hooked; off-hand dye clicks and `Stats.ITEM_USED` are not
   taken (see deviations above).

### Changelog for 0.2.2

> 0.2.2 adds dyeing: a dye in hand recolours a source or receiver (consuming one in survival),
> a dispenser facing a source dyes it, and every block's tinted faces now take their dye's
> colour (`register_block_tint_sources`). Repointed to Horizon `7ec3f5b` (mixins `e59da90`
> unchanged). 84 entries, 81,286 B, SHA-256 `db993627…68d3`; `check` and `fits` exit 0;
> hosted ladder + full e2e green with inverted SELFTEST.

Skills: superpowers/using-superpowers, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 4 — on/off sound playback (0.2.3, 2026-12-16, pin `7ec3f5b`)

**Gate (quoted verbatim from this file's tail at the time):**

> - **Family:** on/off sound playback (gap row 2 above, verbatim: "`laserbridges:on`/`off`
>   playback: carried, never played").
> - **Tier fit:** `machines` logic half — one `LevelRef::play_sound` call in `generate()`
>   (upstream plays it on every `generateBridge` at the source: `BLOCKS`, 0.3 volume, 0.5 pitch,
>   on when the computed length is non-zero, off otherwise). No new content; the sound events
>   and `.ogg` files already ship.
> - **Concrete in-game assertion:** power a source, then read `ctl state` and assert its parsed
>   `sounds.heard` map contains `laserbridges:on` with count >= 1 (and `laserbridges:off` after
>   unpowering); counterfactual: an unpowered source's first evaluation hears only `off`.
>   `SELFTEST=4` flips the heard-count assertion for the EXIT:1 leg.

Licence gate MIT rank 0 exit 0; dispatch gate `OURS on main: publish an Update, never an Add`
exit 0. Author repo `AdLf0208/laser_bridges_and_doors_fabric_forge_neoforge` exists. Registry
`main` head version is 0.2.2 (sha256 `db993627…68d3` == the delivered bytes), so 0.2.3 was
unused. **Route decisions:** ladder/full `ROUTE_DECISION backend=circle kind=full` (spend-Circle-first,
remaining 29574/30000); Circle dispatch answered HTTP 403 (red run) / HTTP 403→401 (final run),
recorded, GitHub override used on the same prepared branch both times. Resume-check: no sound work
was in flight — slice 3's green run 49680106322 stands on the unchanged 0.2.2 bytes.

**Recut:** none — the manifest already named `7ec3f5b46c…` / `e59da909…` at 0.2.2, so no pin
flips; the version moves only because a product family lands.

**Re-gate at `7ec3f5b` (the old "vanilla events only" reason no longer holds):**

| Part | Pin surface | Verdict |
|---|---|---|
| play the carried events | `LevelRef::play_sound(host, sound, at, SoundSource, vol, pitch)` (`mod_api_generated_host.rs:2785`); non-`minecraft:` events are sent by name (`hooks/notes.rs:1688`) | implemented in `generate()` |
| heard readout | `ctl status` `.heard` (`control.rs:1958`); gate-measured to increment under `--offscreen` + `HORIZON_NO_AUDIO=1` (elevatorid probe) | phase P windowed deltas |

One readout correction to the proposal above: the heard map is on `ctl status` (`.heard`), not
`ctl state` — measured at the pin, `ctl state` carries neither field (elevatorid's probe, same
launch shape).

**Upstream semantics kept** (commit `792de13`, behaviour only): `generateBridge` plays
`laserbridges:on`/`off` at the source, 0.3 volume, 0.5 pitch, `BLOCKS`, on every generation —
`on` when the computed length is non-zero, `off` otherwise; `onRemove` generates with 0. The
port's `generate()` is its single generation point (evaluate with the signal, clear with 0), so
one call there covers both, exactly as upstream's single `generateBridge` does. The choice is by
computed length, not by raw power: at the shipped `max_length` 15 they coincide, but the pure
rule keeps upstream's form (`length()`), pinned by a unit test at a maximum of 10.

### TDD

Baseline intact at the pin: **40 passed** (30 `runtime::` + 10 `lib`). Red first, hosted
(run 49688787856, GitHub override after the Circle 403):

```
test result: FAILED. 40 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out
thread 'runtime::tests::a_nonzero_computed_length_plays_the_on_sound' panicked at src/runtime.rs:132:5:
not yet implemented: bridge sound
thread 'runtime::tests::a_zero_computed_length_plays_the_off_sound' panicked ... not yet implemented: bridge sound
```

(`ports/_shared/evidence/github-actions-probes/laserbridges/run-49688787856/unit.log`, EXIT:101.)
Green: **42 passed** on the final hosted run **49695735093** (conclusion success, branch
`61aa3afe`): fmt EXIT:0, unit 42 passed EXIT:0, clippy EXIT:0, native-build EXIT:0, e2e PASS +
EXIT:0, inverted SELFTEST EXIT:1. One earlier attempt (49692222515) failed only the fmt gate
(an import wrap) with the e2e already PASS; kept in evidence. Route for the final run: circle
(HTTP 403/401 recorded) → GitHub override, same prepared branch; a GitHub secondary rate limit
delayed dispatch once (sparse retries, no failure inferred).

### In-game leg (phase P)

Windowed `ctl status` `.heard` deltas around one action each, player standing two cells from a
dedicated source: re-evaluating it unpowered plays only `off`; powering it plays only `on`;
unpowering plays only `off`; removing it (the power-0 clear generation) plays `off`. Each window
asserts the other event's delta is exactly 0, so a wrong-event or silent generation fails.
`SELFTEST=4` flips the powered-window assertion (expects no `on` delta) for a standalone
inverted run; the hosted inverted leg (`SELFTEST=1`) fails at the phase-B beam assertion as
before, and phase P's own other-event-zero windows are the in-run counterfactuals. Quoted
values are in the slice report and the mirrored hosted `e2e-human.log`. Screenshot verdict
(final run, phase O frame exported with the run): read-opened — the large red laser plate
fills the centre with the crosshair on it, agreeing with the 39,970 centre-crop red pixels;
sha256 `c10d9c6f…1d05`, PNG deleted locally after the verdict, manifest retained as text.

### Package (0.2.3)

`cargo horizon-mod build` twice, byte-identical: **82,214 B**, SHA-256
`a760119e622b803264330e46d33ac98cf522838e707eacd04aa38ec80a31bd3e`; deployed to the port root.
`check`: `laserbridges 0.2.3 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, exit 0.
`fits --build 7ec3f5b…`: `7ec3f5b  made for`, exit 0. Version inside the archive: `0.2.3`.

### Gaps after slice 4

1. `config/laserbridges.json`: `max_length` (15) and `blocks_cut_through_by_lasers` are
   constants. `register_configs`/`config_loading` exist at this pin.
2. A colour change under a live beam strands the far cells (upstream's exact-state test, kept),
   and a receiver facing a source latches (kept).
3. Piston-moved sources are not hooked; upstream's `onRemove` `minecraft:metal_break` is not
   played (that break sound is vanilla's own block-break path here, not a generation sound);
   off-hand dye clicks and `Stats.ITEM_USED` are not taken (see slice 3 deviations).

### Changelog for 0.2.3

> 0.2.3 adds the on/off sounds: every beam generation plays `laserbridges:on` (computed length
> non-zero) or `laserbridges:off` at the source, 0.3 volume, 0.5 pitch, BLOCKS source — including
> the power-0 clear when a source is removed. 82,214 B, SHA-256 `a760119e…31bd3e`; pin unchanged
> (`7ec3f5b`); `check` and `fits` exit 0; hosted ladder + full e2e green with inverted SELFTEST.

Skills: superpowers/using-superpowers, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 5 — the config file (0.2.4, 2026-12-16, pin `7ec3f5b`)

**Gate (quoted verbatim from the 0.2.3 report's `## Next slice`):**

> Config file (`config/laserbridges.json`: `max_length` (15) and
> `blocks_cut_through_by_lasers` are constants) — `machines` logic half via
> `register_configs`/`config_loading` at this pin; assertion: with `max_length=5` configured,
> signal 15 fills offsets 1..4 and offset 5 reads `minecraft:air` by `ctl block` (constant 15
> fills 1..14); removing `short_grass` from the cut-through list makes a grass cell stop the
> line. Full text in notes.md `## Next slice`.

Licence gate MIT rank 0 exit 0; dispatch gate `OURS on main: publish an Update, never an Add`
exit 0. Merge state at the gate: PR **2459 (Update laserbridges 0.2.3) still OPEN**, registry
`main` head 0.2.2 — so 0.2.4 was unused (not 0.2.3, which the open PR carries). Resume-check: no
config work in flight; slice 4's green run 49695735093 stands on the unchanged 0.2.3 bytes.

**Re-gate at `7ec3f5b` (per part):**

| Part | Pin surface | Verdict |
|---|---|---|
| register the file | `register_configs` + `Config::new(id, ConfigKind::Server, default).file("laserbridges.json")` | implemented |
| read + re-read | `config_loading` / `config_reloading` (`event.config` = mod_id/file/text; mtime poll ~1 s) | implemented, owner-checked |
| reset on stop | `config_unloading` | implemented (compiled defaults) |
| harness write route | post-launch placement to every candidate root (moredragoneggs route) + reload poll | phase Q |

**Defaults re-derived:** `max_length` 15 and the eight cut-through ids (`air`, `cave_air`,
`void_air`, `short_grass`, `tall_grass`, `fern`, `large_fern`, `dead_bush`) from
`FINDINGS.md` (upstream commit `792de13`). The pure rule lives in `runtime.rs`: `Config`
(default = shipped values), hand-rolled JSON `parse_config`/`format_config` (per-field
fallback to the default, so a missing/broken file behaves as the constants did), and
`cell_for_name` (list membership decides Air/Cuttable/Solid, airs included — removing an air
from the list stops the line there, upstream's list test). The glue snapshots the loaded
config per generation; `bridge_sound` takes the configured maximum too.

### TDD

Baseline intact: **42 passed**. Red first, hosted (run 49699374423; an earlier attempt
49697916489 stopped at the fmt gate): `43 passed; 4 failed`, every failure
`not yet implemented` (`parse config` / `format config` / `cell for name`), unit EXIT:101.
Green: **47 passed** on final run **49705394092** (conclusion success):
fmt/unit/clippy/native-build EXIT:0, e2e PASS EXIT:0, inverted SELFTEST EXIT:1.
Two honest failures on the way, kept in evidence: 49700764258 (fmt wrap; e2e grass leg cut
the grass — diagnosed below) and 49704314234 (clippy needless-borrow; same grass leg).

The grass leg took three attempts to read correctly. Attempts 1–2 placed `short_grass` on
the arena's stone floor; a vanilla plant on stone does not survive, so it popped off before
any beam reached it and the laser legitimately filled the air cell — with max_length=5
already applied, which is what made the first diagnosis (a truncated config read) plausible.
Attempt 3 puts dirt under each plant and asserts the plant survives *before* powering, which
separates "the plant is there" from "the beam respects the list". Config placement in the
harness is atomic (tmp + rename) and written twice, so no partial read can occur either way.

### In-game leg (phase Q, quoted from run 49705394092 `e2e-human.log`)

```
conf .../config/laserbridges.json: {|  "max_length": 15,| ... "minecraft:short_grass", ...|}|
wrote config .../game/config/laserbridges.json   (and the other candidate roots)
block 8,100,-14: ... "laserbridges:laser_block_powered[color=0,face=wall,facing=east]"
block 9,100,-14: air
with max_length=5 the beam fills offsets 1..4 and offset 5 is air
block 6,100,18: {"block":"minecraft:short_grass",...}
block 6,100,18: {"block":"minecraft:short_grass",...}
block 7,100,18: air
with short_grass removed from the list the grass stops the line and survives
block 6,100,16: {"block":"minecraft:fern",...}
block 6,100,16: ... "laserbridges:laser_block_powered[color=0,face=wall,facing=east]"
a fern still in the list is cut through and beamed over
```

`SELFTEST=5` flips the offset-5 expectation (expects the beam there) for a standalone
inverted run; the hosted inverted leg (`SELFTEST=1`) fails at the phase-B beam assertion as
before, and phase Q's listed-fern differential is the in-run counterfactual. Screenshot
verdict (phase O frame, same run): read-opened — the large red laser plate fills the centre
with the crosshair on it, agreeing with the 39,987 centre-crop red pixels; sha256
`01f593a6…3517`, PNG deleted locally after the verdict, manifest retained as text.

### Package (0.2.4)

`cargo horizon-mod build` twice, byte-identical: **86,305 B**, SHA-256
`b9745565e10dcd3f49205b2d77d2bf63f112a5ac42d79881ae5667e5e0dcf30c`; deployed to the port root.
`check`: `laserbridges 0.2.4 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)` exit 0.
`fits --build 7ec3f5b…`: `7ec3f5b  made for`, exit 0. Version inside the archive: `0.2.4`.

### Gaps after slice 5

1. A colour change under a live beam strands the far cells (upstream's exact-state test, kept),
   and a receiver facing a source latches (kept). The same stranding applies to a mid-game
   `max_length` shrink: cells beyond the new walk bound are not cleared (upstream's walk
   bound is the configured maximum, kept).
2. Piston-moved sources are not hooked; upstream's `onRemove` `minecraft:metal_break` is not
   played (see Next slice); off-hand dye clicks and `Stats.ITEM_USED` are not taken.

### Changelog for 0.2.4

> 0.2.4 adds the config file: `config/laserbridges.json` is registered as a Server config with
> upstream's shipped defaults, and its `max_length` and `blocks_cut_through_by_lasers` drive
> every generation (re-read on reload; a missing or broken field keeps its default). Pin
> unchanged (`7ec3f5b`). 86,305 B, SHA-256 `b9745565…f30c`; `check` and `fits` exit 0; hosted
> ladder + full e2e green with inverted SELFTEST.

Skills: superpowers/using-superpowers, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 6 — onRemove metal break (0.2.5, 2026-12-16, pin `7ec3f5b`)

**Gate (quoted verbatim from the config report's `## Next slice`):**

> Upstream's `onRemove` break sound (notes gap row verbatim: "upstream's `onRemove`
> `minecraft:metal_break` is not played") — `machines` logic half, one `play_sound` in the
> clear path; assertion: removing a source raises `ctl status`
> `.heard["minecraft:metal_break"]` by >= 1 while placing one plays none. Full text in
> notes.md `## Next slice`.

Licence gate MIT rank 0 exit 0; dispatch gate `OURS on main: publish an Update, never an Add`
exit 0. Merge state at the gate: PR 2459 merged (0.2.3 on `main`), PR **2479 OPEN carries
0.2.4** — so the unused bump is **0.2.5**. Resume-check: no metal-break work in flight;
slice 5's green run 49705394092 stands on the unchanged 0.2.4 bytes.

**Re-gate at `7ec3f5b` (per part):** upstream re-derived from the clone (behaviour only):
`ISourceBlock.handleOnRemove` plays `SoundEvents.METAL_BREAK` at the source, `BLOCKS`,
0.3 volume, 0.5 pitch, server-side, then generates with 0; both source classes route
`onRemove` to it; receivers never play it. One readout correction, like slice 4's: the
vanilla id is `minecraft:block.metal.break` (pin protocol ids), not the Java-field spelling
`minecraft:metal_break` in the gap shorthand. The port's clear job (`Change::Clear` /
`Change::Replace`) is the exact onRemove equivalent for the four sources, and receivers
never queue one — so one `play_sound` in the clear branch, before `generate(0)`, at the
source centre, is the whole slice. The pure rule is `removal_sound(cleared)` in `runtime.rs`.

### TDD

Baseline intact: **47 passed**. Red first, hosted (run 49710815163): `47 passed; 2 failed`,
both `not yet implemented: removal sound`, unit EXIT:101. (Dispatch needed sparse retries
against a GitHub secondary rate limit; the branch existed via git throughout — no failure
inferred.) Green: **49 passed** on final run **49712446781** (conclusion success):
fmt/unit/clippy/native-build EXIT:0, e2e PASS EXIT:0, inverted SELFTEST EXIT:1.

### In-game leg (phase R, quoted from run 49712446781 `e2e-human.log`)

```
placement: metal_break 5->5
removal: metal_break 5->6, off 43->44
replacing the fence source with a bridge source: metal_break 6->7
```

Placing plays none (the differential); removing plays `metal_break` then the clear
generation's `off`; replacing across beam kinds (the `Replace` clear) plays it again.
`SELFTEST=6` flips the removal window for a standalone inverted run; the hosted inverted
leg (`SELFTEST=1`) fails at the phase-B beam assertion as before. Screenshot verdict
(phase O frame, same run): read-opened — the large red laser plate fills the centre with
the crosshair on it, agreeing with the 49,647 centre-crop red pixels; sha256
`0423deca…3512`, PNG deleted locally after the verdict, manifest retained as text.

### Package (0.2.5)

`cargo horizon-mod build` twice, byte-identical: **86,877 B**, SHA-256
`8a934b48e2c174f0a5b076f545f1ddf1616fc0982aee8ab72635b3ede8e7477f`; deployed to the port root.
`check`: `laserbridges 0.2.5 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)` exit 0.
`fits --build 7ec3f5b…`: `7ec3f5b  made for`, exit 0. Version inside the archive: `0.2.5`.

### Gaps after slice 6

1. A colour change under a live beam strands the far cells (upstream's exact-state test, kept),
   and a receiver facing a source latches (kept); a mid-game `max_length` shrink likewise
   leaves cells beyond the new walk bound stranded (kept, slice 5).
2. Piston-moved sources are not hooked (no piston hook is used); off-hand dye clicks and
   `Stats.ITEM_USED` are not taken (see Next slice for the dye half).

### Changelog for 0.2.5

> 0.2.5 adds the onRemove metal break: removing or replacing a source plays
> `minecraft:block.metal.break` at it (BLOCKS, 0.3/0.5) before its beam clears, as upstream's
> `handleOnRemove` does; placing a source plays none. Pin unchanged (`7ec3f5b`). 86,877 B,
> SHA-256 `8a934b48…7477f`; `check` and `fits` exit 0; hosted ladder + full e2e green with
> inverted SELFTEST.

Skills: superpowers/using-superpowers, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 7 — off-hand dye + ITEM_USED (0.2.6, 2026-12-16, pin `7ec3f5b`)

**Gate (quoted verbatim from the metal-break report's `## Next slice`):**

> Off-hand dye clicks (notes gap verbatim: "off-hand dye clicks and `Stats.ITEM_USED` are not
> taken"; slice-3 deviation: "an off-hand dye click is not consumed into a colour change
> (main hand only — upstream tries the off hand second)") — `machines` logic half in
> `use_item_on_block`; assertion: red dye in the off hand (slot 504) + stick in main hand,
> interact a colour-0 source → `color=14` by `ctl block` and off-hand count −1 in survival;
> stick off-hand leaves colour 0. Full text in notes.md `## Next slice`.

Licence gate MIT rank 0 exit 0; dispatch gate `OURS on main: publish an Update, never an Add`
exit 0. Merge state at the gate: PR 2479 merged (0.2.4 on `main`), PR **2489 OPEN carries
0.2.5** — so the unused bump is **0.2.6**. Resume-check: no offhand work in flight; slice 6's
green run 49712446781 stands on the unchanged 0.2.5 bytes.

**Re-gate at `7ec3f5b` (per part):** upstream re-derived from the clone (behaviour only):
`handleUseItemOn` (identical on sources and receivers) consumes one dye
(`stack.consume(1, player)`, creative no-op), awards `Stats.ITEM_USED`, sets `COLOR`, and
returns PASS for non-dyes — vanilla tries main hand, then off hand. Pin surfaces, all
present: per-hand `use_item_on_block` events with the other hand readable from
`inventory_slots` (40 = offhand; `ctl` 504), `set_inventory_slot(40, ...)` writeback, and
`player_award_stat(player, StatType::Used, item_id, 1)` (the `Used`+item precedent in
bridgingmod/RTV). The pure precedence rule is `dye_hand(main, off)` in `runtime.rs`; the glue
dyes only on the clicked hand's own event when the resolved hand matches it — measured
necessary: resolving the off-hand dye on the main-hand event dyed twice (both events fire),
draining the off hand 2→0 (run 49723423339).

### TDD

Baseline intact: **49 passed**. Red first, hosted (run 49715173644; an earlier attempt
49714209918 stopped at the fmt gate): `49 passed; 3 failed`, every failure
`not yet implemented: dye hand`, unit EXIT:101. Green: **52 passed** on final run
**49724415543** (conclusion success): fmt/unit/clippy/native-build EXIT:0, e2e PASS EXIT:0,
inverted SELFTEST EXIT:1. Honest failures on the way, kept in evidence: 49716408019 (fmt;
phase-P heard flake), 49717495874 (clippy closure lints; phase-R replace window), 49720845180
(two clippy lints; scoreboard criterion spelling `minecraft.used:minecraft.red_dye` rejected
— the pin's canonical form uses dot separators), 49723423339 (the double-dye above). Phase P
also took settle waits before its baselines: late-counted sounds flipped two windows in
opposite directions across runs (49716408019 on-silent, 49722448712 off-bleed).

### In-game leg (phase S, quoted from run 49724415543 `e2e-human.log`)

```
offhand red dye before: 2 (inventory: {"selected":2,"offhand":{"count":2,"item":"minecraft:red_dye","slot":504}})
scoreboard before: {"chat":["Can't get value of lbused for Player36017; none is set"],"ok":true}
right-click on the source with stick main / red dye off: {..."state":"laserbridges:laser_source_fullblock[color=14,face=wall,facing=west,powered=false]"...}
offhand red dye after: 1
scoreboard after: {"chat":["Player36017 has 1 [lbused]"],"ok":true}
used:red_dye score 0 -> 1
the off-hand dye recoloured the source to 14, consumed one in survival, and awarded ITEM_USED
a stick in the off hand leaves the colour 0
```

`SELFTEST=7` flips the colour expectation for a standalone inverted run; the hosted inverted
leg (`SELFTEST=1`) fails at the phase-B beam assertion as before. Screenshot verdict
(phase O frame, same run): read-opened — the large red laser plate fills the centre with
the crosshair on it, agreeing with the 39,982 centre-crop red pixels; sha256
`aaea8d07…45ddef`, PNG deleted locally after the verdict, manifest retained as text.

### Package (0.2.6)

`cargo horizon-mod build` twice, byte-identical: **88,040 B**, SHA-256
`ead302c40ed0bfff5f411043f99d4233ecc23b97504db41ceb7f1015f7edad45`; deployed to the port root.
`check`: `laserbridges 0.2.6 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)` exit 0.
`fits --build 7ec3f5b…`: `7ec3f5b  made for`, exit 0. Version inside the archive: `0.2.6`.

### Gaps after slice 7

1. A colour change under a live beam strands the far cells (upstream's exact-state test, kept),
   and a receiver facing a source latches (kept); a mid-game `max_length` shrink likewise
   leaves cells beyond the new walk bound stranded (kept, slice 5).
2. Piston-moved sources are not hooked (no piston hook is used; see Next slice);
   `Stats.ITEM_USED` on the dispenser dye path is not awarded (upstream's dispenser
   behaviour awards no stat — only `handleUseItemOn` does; recorded, not a gap in behaviour).

### Changelog for 0.2.6

> 0.2.6 adds the off-hand dye try and the dye stat: a dye in either hand now recolours a
> source or receiver exactly as upstream's per-hand flow does (main hand first, off hand
> second), consuming one dye from the hand that dyed in survival and awarding
> `Stats.ITEM_USED` on every successful dye. Pin unchanged (`7ec3f5b`). 88,040 B, SHA-256
> `ead302c4…edad45`; `check` and `fits` exit 0; hosted ladder + full e2e green with
> inverted SELFTEST.

Skills: superpowers/using-superpowers, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 8 — piston-moved sources, evidence-only (0.2.6 unchanged, 2026-12-16, pin `7ec3f5b`)

**Gate (quoted verbatim from the off-hand-dye report's `## Next slice`):**

> Piston-moved sources (notes gap verbatim: "Piston-moved sources are not hooked (no piston
> hook is used; see Next slice)") — `machines` logic half; a push is removal+placement to
> `block_changed`, so the slice may already work (evidence-only if so). Assertion: push a
> powered source one cell along its beam axis with a piston; old line air, source at the new
> cell still `powered=true` with a new beam; unpowered push builds none. Full text in
> notes.md `## Next slice`.

Licence gate MIT rank 0 exit 0; dispatch gate `OURS on main: publish an Update, never an Add`
exit 0. Merge state at the gate: PR 2489 merged (0.2.5 on `main`), PR **2502 OPEN carries
0.2.6**. Resume-check: no piston work in flight; slice 7's green run 49724415543 stands on
the unchanged 0.2.6 bytes.

**Re-gate at `7ec3f5b` (per part):** upstream has no piston-specific code (behaviour only,
from the clone): a vanilla push is a removal plus a placement, so `onRemove` clears at the
old cell and neighbour updates regenerate at the new one. One geometry correction to the
proposal, measured: pushing a *powered* source along its beam axis runs into its own beam
cells, which ride the immovable bedrock template — that push is refused whole, upstream
too. Sources ride the pushable stone template and carry no block entity, so no carry
machinery is involved; the pin's `piston_post` hook exists as the fallback surface but was
not needed: the pin fires `block_changed` for piston moves, and the port's existing
clear/evaluate jobs (plus the slice-6 metal break on the clear) carry the whole move.
**Verdict: already works on 0.2.6 bytes — evidence-only slice, no product change, no bump**
(sha unchanged `ead302c4…edad45`, 88,040 B).

### TDD / evidence run

No code change, so no unit red: baseline **52 passed** quoted from slice 7 and intact.
The probe is harness-only (phase T added to `tools/e2e.sh`): first attempts failed on
harness geometry, each diagnosed from logs and kept in evidence — 49726281136 (vanilla
quasi-connectivity quasi-powers the piston under a side-powered source, so the setup push
fired early; restructured so the triggering redstone travels with the source),
49729316712 (the refused-push leg's beam line collided with a leftover phase-O source at
(24,100,24); moved to the unused z=25 row), 49730186608 (a phase-O dye-click flake on
unchanged bytes; passed on re-run). Final: run **49731125462** (conclusion success):
fmt/unit 52/clippy/native-build EXIT:0, e2e PASS EXIT:0, inverted SELFTEST EXIT:1.

### In-game leg (phase T, quoted from run 49731125462 `e2e-human.log`)

```
push window: metal_break 9->10
block 6,101,20: {..."laserbridges:laser_source_fullblock[color=0,face=wall,facing=east,powered=true]"}
block 7,101,20: {..."laserbridges:laser_block_powered[color=0,face=wall,facing=east]"}
old source cell after the push: {"block":"minecraft:air",...}   (piston retracted: its QC power left with the source)
the powered source moved up one cell, still powered, beam rebuilt on the new line and cleared on the old
old cell after the unpowered push: {"block":"minecraft:piston_head",...}
the unpowered source moved east and built no beam
refused push window: metal_break 11->11
the powered along-axis push is refused whole: source and beam unmoved
```

`SELFTEST=8` flips the old-line expectation for a standalone inverted run; the hosted
inverted leg (`SELFTEST=1`) fails at the phase-B beam assertion as before. Screenshot
verdict (phase O frame, same run): read-opened — the large red laser plate fills the centre
with the crosshair on it, agreeing with the 39,989 centre-crop red pixels; sha256
`629ec160…a737`, PNG deleted locally after the verdict, manifest retained as text.

### Package (unchanged 0.2.6)

No product change: delivered `laserbridges.hmod` still **88,040 B**, SHA-256
`ead302c40ed0bfff5f411043f99d4233ecc23b97504db41ceb7f1015f7edad45`, version inside `0.2.6`
(re-measured at the gate; hosted `check`/`fits` re-quoted from the final run's ladder in the
slice report). No changelog: evidence-only slices are not versions (2026-11-21 ruling).

### Gaps after slice 8

1. A colour change under a live beam strands the far cells (upstream's exact-state test, kept),
   and a receiver facing a source latches (kept); a mid-game `max_length` shrink likewise
   leaves cells beyond the new walk bound stranded (kept, slice 5). No unported family
   remains from the jar inventory.

Skills: superpowers/using-superpowers, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 9 — pin-upgrade re-verification at the campaign pin (0.2.6 unchanged, 2026-12-16, pin `7ec3f5b`)

**Gate** (`ports/_shared/evidence/laserbridges-reverify-gate/gate.log`): the notes tail
`## Next slice` above was the scope; licence gate `laserbridges: MIT status=ported ->
dispatchable` exit 0 (rank 0); dispatch gate `OURS on main: publish an Update, never an Add`
exit 0; `precheck-mod.py` exit 3 (`already ported - not a new dispatch` + `work only
continuation slices`), the expected continuation signal. Re-measured: manifest 0.2.6 at
pin `7ec3f5b`/mixins `e59da90`; delivered package 88,040 B `ead302c4…edad45`, 84 entries,
version inside 0.2.6, newer than every source. Merge state checked before any action: no
open PR for laserbridges (`gh pr list --search` → `[]`); registry `main` head 0.2.6 (PR
2502 merged) → next unused patch 0.2.7. Pin watch: `PIN MOVED: 1221 commit(s) ahead`
(`7ec3f5b` → `4e51d283`), `PIN_CHECK_EXIT:2`; **stay at the campaign pin** — no repin audit
for `4e51d283`, the SDK cache holds only adopted pins, and this slice depends on none of
the new surface. Record the delta, do not chase it.

**Hosted re-verification** (branch `test/github-actions-laserbridges` @
`05ac4631427c91371e1700b8c2aed3326c887845`, run **49902538783**, conclusion **success**,
29m53s): `ROUTE_DECISION backend=github kind=full` (GH core 91%; pipeline order GitHub →
Cloudflare → CircleCI, Circle overflow only; no other backend tried). Ladder: `fmt.log`
EXIT:0, `unit.log` EXIT:0 (`test result: ok. 52 passed`), `clippy.log` EXIT:0,
`native-build.log` EXIT:0 (`native-7ec3f5b-95a4ffa4d031 built and selected`),
`prepare.log` EXIT:0. E2E: `PASS` + `e2e-human.log` **EXIT:0**; inverted SELFTEST
`e2e-selftest.log` **EXIT:1** (`FAIL: expected air at 10,100,0, got
{…laser_block_powered…}`, the SELFTEST=1 phase-B flip).

**Attempts kept in evidence (honest failures, no product change between them):**

- run 49886365759 (branch `67f2342e`): `FAIL: the recipe check failed`; the harness helper
  `tools/craft_recipes.py` was corrected and the next run crafted all 12 recipes.
- run 49888893009 (branch `2263aa82`): `FAIL: replacing the source played no metal_break
  (metal_break 6->6)` in phase R — the late-counted `heard` flake already recorded for
  phase P (slice 7) and seen once in slice 7's run 49717495874 for this same window, which
  passed on re-run. Re-run on the same harness bytes: green, phase R `6->7`.

**In-game leg (quoted from run 49902538783 `e2e-human.log`):**

```
== R: removing a source plays metal_break, placing one plays none ==
placement: metal_break 5->5
removal: metal_break 5->6, off 43->44
replacing the fence source with a bridge source: metal_break 6->7
== S: an off-hand dye recolours, is consumed, and awards ITEM_USED ==
offhand red dye before: 2 ... scoreboard before: none is set
right-click on the source with stick main / red dye off: ... "block_before":"...[color=0]..." -> "block":{..."[color=14..."},"inventory_change":{"minecraft:red_dye":-1}
offhand red dye after: 1
scoreboard after: {"chat":["Player57787 has 1 [lbused]"],"ok":true}
used:red_dye score 0 -> 1
== T: a piston push moves a source and its beam follows ==
push window: metal_break 7->8
block 6,101,20: ...laser_source_fullblock[color=0,face=wall,facing=east,powered=true]
block 7,101,20: ...laser_block_powered[...]   block 10,101,20: ...laser_block_powered[...]
old source cell after the push: {"block":"minecraft:air",...}
the powered source moved up one cell, still powered, beam rebuilt on the new line and cleared on the old
the unpowered source moved east and built no beam
refused push window: metal_break 9->9
the powered along-axis push is refused whole: source and beam unmoved
```

Visual: screenshots read-open 1 frame(s), sha256 920654025a96b54fcf92cac928cc27dbbaf62aea48c0164698c398b1bebc9b71, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

The frame (`dye-source.png`) was read-opened: the large red laser plate fills the centre
with the crosshair on it, agreeing with the parsed 39,970 centre-crop red pixels. Manifest
retained as text at `ports/_shared/evidence/laserbridges/shots-49902538783/shots-manifest.txt`;
the PNG was deleted after the verdict.

**Package (unchanged 0.2.6):** two bare `cargo horizon-mod build` runs were byte-identical
(`cmp`), **88,040 B** SHA-256 `ead302c40ed0bfff5f411043f99d4233ecc23b97504db41ceb7f1015f7edad45`,
84 entries, version inside 0.2.6, deployed at the port root; `cargo horizon-mod check`
EXIT:0 and `fits --build 7ec3f5b` EXIT:0. Product bytes did not change at this pin → no
bump (0.2.7 stays unused). No changelog: evidence-only slices are not versions (2026-11-21
ruling).

**Gaps after slice 9:** unchanged from slice 8 (the kept upstream behaviours), plus one
harness observation: the phase-R replace window's `heard` count flaked twice across ~33
runs today (both times green on re-run). No unported family remains.

Skills: superpowers/using-superpowers, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 10 - phase-R heard-window hardening (0.2.6 unchanged, 2026-12-17, pin `7ec3f5b`)

**Gate** (quoted verbatim from the 0.2.6 re-verification section's `## Next slice`):

> - **Family:** heard-window hardening for phase R (the flake above), then the next pin's
>   re-verification. Gap line: "the phase-R replace window's `heard` count flaked twice
>   across ~33 runs today (both times green on re-run)".
> - **Tier fit:** `machines` logic half, harness slice - phase P already took settle waits
>   before its baselines for the same late-counted-sound class; phase R's baselines get the
>   same treatment, no product change expected.
> - **Concrete in-game assertion:** the three phase-R windows read the same deltas on three
>   consecutive hosted runs (placement `-eq 0`, removal `-ge 1` with the clear generation's
>   `off`, replace `-ge 1`) ...

Gate log: `ports/_shared/evidence/laserbridges-reverify-gate/gate.log`. Licence gate
`laserbridges: MIT  status=ported -> dispatchable` exit 0 (rank 0); dispatch gate `OURS on main:
publish an Update, never an Add` exit 0; `precheck-mod.py` exit 3 (`already ported - not a new
dispatch`, `work only continuation slices`) - the expected continuation signal. Merge state
checked before any action: **no open PR** (`gh pr list --search laserbridges` -> `[]`); registry
`main` head **0.2.6** (PR 2502 merged), so the next unused patch is 0.2.7. Pin watch:
`PIN MOVED: 1294 commit(s) ahead` (`7ec3f5b` -> `dcb5252e`), `PIN_CHECK_EXIT:2`; **stay at the
campaign pin** - no repin audit exists for the newer pin, and this slice depends on none of its
surface. Brief gate `check-skills.py --brief var/migration/brief-slice-laserbridges-topup.md`
PASS. (The brief file still carries the 0.2.6 re-verification shape; the dispatch's scope is
this section's family, from the notes tail - the artefact text governs.)

**Root cause read (before the fix).** `ctl status` `.heard` is a **client-side** count filled
when a sound packet is processed (`Audio::record_heard` from `play_seeded`), not when the
server plays it: the readout is asynchronous and can lag a window by tens of ticks. Phase P
already measured that (its fixed 20-tick settle still let an `on` count bleed 19->20 into the
next baseline, run 49915995516), and phase R had **no settle at all** - its windows took the
baseline immediately and allowed only 40 polls for a rise. The observed failures are the same
class on both sides of a window: `replacing ...: metal_break 6->6` (slice 9's flake) and
`removal: metal_break 5->5, off 42->42` (this slice's first hosted run).

**Harness change (`tools/e2e.sh` only - no product bytes).**

- `settle_heard <id> [max]`: waits until a count has not moved for **10 consecutive 2-tick
  reads** (capped at 120 ticks) before a phase-R baseline - phase P's settle made
  condition-based, because the lateness has no fixed bound.
- `wait_heard_rise` takes a budget; the phase-R windows use **160** ticks instead of 40.
- the first phase-R source placement is **read back** (`expect_block`): `setblock` discards its
  reply, and a silently failed placement makes the next clear an air->air no-op that loses
  *both* sounds - exactly the 5->5-with-flat-`off` shape of run 49915995516. A harness ghost
  now fails deterministically instead of masquerading as a sound flake.
- a failed window prints the full `.heard` map for the next diagnosis.

**Hosted runs** (author repo `AdLf0208/laser_bridges_and_doors_fabric_forge_neoforge`, branch
`test/github-actions-laserbridges`; queue order GitHub -> Cloudflare -> CircleCI, GitHub
default, Circle not tried): `ROUTE_DECISION backend=github kind=full` (GH core 88 %, then 97 %).

- run **49915995516** (branch `848ef704`, the first harness, fixed settle only): **failure** -
  `removal: metal_break 5->5, off 42->42`, `FAIL: removing the source played no metal_break`.
  Kept as honest evidence: it is what moved the fix from a fixed wait to quiescence.
- Re-prepared at branch **`69df8a58`** (same bytes for all three runs) and three consecutive
  hosted runs, all **success**:
  - run **49923769844**: `placement: metal_break 5->5`, `removal: metal_break 5->6, off
    43->44`, `replacing the fence source with a bridge source: metal_break 6->7`
  - run **49933684724**: `placement: metal_break 5->5`, `removal: metal_break 5->6, off
    47->48`, `replacing ...: metal_break 6->7`
  - run **49936184284**: `placement: metal_break 5->5`, `removal: metal_break 5->6, off
    43->44`, `replacing ...: metal_break 6->7`

  The metal windows are identical across the three runs; the `off` baseline differs run to run
  as it always has (absolute history), and only its in-window delta is asserted. Each run:
  ladder `fmt`/`unit` (**52 passed**)/`clippy`/`native-build` EXIT:0; `tools/e2e.sh` `PASS` +
  `EXIT:0`; inverted `SELFTEST=1` leg `FAIL` + `EXIT:1`. Logs mirrored under
  `ports/_shared/evidence/github-actions-probes/laserbridges/run-<id>/`; the final run's pair is
  copied as `laserbridges-e2e/e2e-0.2.6-heardsettle{,-selftest}.log`.

Phase S and T also re-ran green in each run (quoted in the slice report): the off-hand dye
`color=14`, off hand 2->1, `used:red_dye score 0 -> 1`; the piston push `metal_break 7->8`, the
source landing `powered=true` with the beam rebuilt, and the refused along-axis push
`metal_break 9->9`.

Visual: screenshots read-open 4 frame(s), sha256 24375b764e05, 834e9fcc3634, 1c7d36ad62db, 1cd29ae80738, verdict recorded, PNGs deleted

Each exported phase-O frame (runs 49915995516, 49923769844, 49933684724, 49936184284) was
read-opened: a large red colour-14 laser plate fills the centre with the crosshair on it, in
The End - agreeing with the parsed centre-crop red-pixel assertions (39,970-39,989). No
discrepancy between image and parsed count. Hashes kept as text in
`ports/_shared/evidence/SCREENSHOT-HASHES.txt`; the PNGs were deleted.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Package (unchanged 0.2.6).** The delivered `laserbridges.hmod` stays at the port root:
**88,040 B**, SHA-256 `ead302c40ed0bfff5f411043f99d4233ecc23b97504db41ceb7f1015f7edad45`,
84 entries, version inside 0.2.6; `cargo horizon-mod check` EXIT:0 and `fits --build 7ec3f5b`
EXIT:0. Two fresh builds were byte-identical **to each other** (`a92fb532...`) but differ from
the delivered archive in exactly **one entry, `README.md`** - the slice-9 docs edit landed at
23:43, after the 0.2.6 package was built at 23:35. A README-only delta is not product bytes, so
there was **no bump** and no deploy over the published 0.2.6 record (the registry record pins
`ead302c4...`); the next real version bump should deploy the rebuilt archive.

**Coverage (parity rule).** The full e2e re-ran every carried family, phases A-T, with the same
assertions; the coverage table of Slice 2/8 stands unchanged, with the phase-R row now
`tested` on three identical consecutive hosted runs instead of `tested (evidence-only)`.

**Gaps after slice 10:** unchanged from slice 8 (the kept upstream behaviours: mid-line colour
change stranding, the receiver->source latch, the max_length shrink, piston/stat notes). No
unported family remains. The next pin is unaudited.

Skills: superpowers/using-superpowers, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the next pin's re-pin audit - `python3 ports/tools/check-pin-updates.py` measured
  `PIN MOVED: 1294 commit(s) ahead` (`7ec3f5b` -> `dcb5252e`, 2026-12-17; the earlier reading was
  `4e51d283`, 1,221 ahead). Gap line: "the next pin is unaudited".
- **Tier fit:** re-pin slice (`machines` logic half, no family change): read the surface delta,
  rule per item, and either adopt the pin with a full re-verification or record a stay-at-pin
  ruling. Nothing in this port depends on the new surface as far as the 7ec3f5b audit showed.
- **Concrete in-game assertion:** once an audit adopts a pin, re-cut the manifest and run the
  full hosted e2e at it: `PASS` + `EXIT:0` with the inverted SELFTEST `EXIT:1`, and the phase-R
  windows still reading `placement 5->5`, `removal 5->6`, `replacing 6->7` from the run's
  `e2e-human.log` (their stability was the point of this slice).

