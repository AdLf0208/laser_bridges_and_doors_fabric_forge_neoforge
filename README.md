# Laser Bridges & Doors for Horizon

Laser Bridges & Doors 6.3 (`Mars-The-Planet/Laser-Bridges-And-Doors`, **MIT**) rewritten for Horizon
as one flat SDK package (**mod API 0.2**, `.hmod`). A redstone-powered laser source fills the line in
front of it with a collidable laser block: a wall-mounted *bridge* source lays a walkable plate, a
floor or ceiling source lays a thin vertical wall (the "door"/"fence"). Power off, and the beam is
gone.

**Local-only** until the maintainer approves publishing (ARCHITECTURE.md §8). MIT allows
derivatives; the approval is still required.

- Implemented: the four sources, the two beams, redstone control, the beam geometry and its
  collision, the attached sources' sturdy-support requirement, and the two laser receivers (they
  power on the beam or a powered source in front, copy its colour, emit light only while powered
  and give 15 to their neighbours). Sources and receivers take dye by hand, from the off hand or
  from a dispenser facing them, tinted to the dye's colour. Every generation plays the carried
  on/off sound at the source, a removed or replaced source snaps with the metal break sound, and
  `config/laserbridges.json` (`max_length`, `blocks_cut_through_by_lasers`) is read and reloaded.
  Piston-moved sources follow the same removal + placement events (verified, no extra hook).
- Behaviour analysis: [FINDINGS.md](FINDINGS.md). Jar provenance and the carry list:
  [`../_shared/carry-work/laserbridges/SOURCE.md`](../_shared/carry-work/laserbridges/SOURCE.md);
  licence provenance: [LICENSE-NOTICE.md](LICENSE-NOTICE.md). Carried content: [CONTENT.md](CONTENT.md);
  the delivered package: [RECEIPT.md](RECEIPT.md).

## Package layout

```text
horizon-mod.toml        The only manifest and identity (api 0.2, side both, [native] pins)
Cargo.toml              One crate; its only dependency is horizon-mod-api from .horizon/sdk/
src/lib.rs              The one `impl Hooks`: the queue, the signal read, the writes, the use check,
                        the receiver part (block_signal / is_signal_source) and its front-cell read
src/runtime.rs          The pure beam, config and receiver model and its 52 unit tests
assets/laserbridges/    Carried upstream models, blockstates, textures, sounds, lang (48 files)
data/laserbridges/      The 26.3 block declarations, recipes, loot and creative tab (28 files)
tools/
  gen_content.py        Emits the block declarations and recipes (the upstream shape tables)
  patch_content.py      Patches the carried loot/lang/items/tags for 26.3
  craft_recipes.py      Crafts all twelve carried recipes in a real crafting table
  e2e.sh                The in-game scenario (fail-capable: CONTROL=1, SELFTEST=1/2/…, phases A-T,
                        sound windows settled by quiescence since Slice 10)
```

## Build and verify

```sh
# the package's own tests and lints (the SDK is fetched into .horizon/sdk/ on first use)
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check                     # NOT --all: that formats the fetched SDK

# the package
rm -f Cargo.lock                      # a packed lock changes the artifact
cargo horizon-mod build               # -> target/horizon-mod/laserbridges.hmod
cp target/horizon-mod/laserbridges.hmod ./laserbridges.hmod
cargo horizon-mod check laserbridges.hmod
cargo horizon-mod fits laserbridges.hmod --build 7ec3f5b46c2cd06bff377e8080bffef3e7edff19

# the content sources (only when changing them)
python3 tools/gen_content.py && python3 tools/patch_content.py

# the game: GitHub-hosted by default (Tier G), on the author repo's test branch
bash ports/tools/gh-slice.sh prepare laserbridges
bash ports/tools/gh-slice.sh dispatch laserbridges
bash ports/tools/gh-slice.sh await laserbridges <run-id>
bash ports/tools/gh-slice.sh mirror laserbridges <run-id>
```

Hosted is the default pipeline (`ports/_shared/github-actions-pipeline.md`); local slots are
fallback/vision only (`ports/_shared/build-slots-usage.md`). The verification results and their
logs are in [notes.md](notes.md) and `ports/_shared/evidence/laserbridges*/`.

## Licence

The upstream mod and this port are MIT. [`LICENSE`](LICENSE) is the MIT text; the carried assets,
models, blockstates, textures, sounds and loot tables are upstream's own files, and
[LICENSE-NOTICE.md](LICENSE-NOTICE.md) records where the licence and the copyright were read.
