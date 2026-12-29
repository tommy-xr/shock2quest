# Repository Agent Guidelines

This is the canonical guidance for coding agents working in this repository.
`CLAUDE.md` is a compatibility symlink to this file so Claude Code and Codex use
the same workflow and engine reference.

## Core Principles

### 1. Small, Incremental Changes

- **Always break larger changes into smaller, manageable steps**
- Make one logical change per commit
- Test each increment before moving to the next
- Prefer multiple small PRs over large, complex ones
- Each change should be independently reviewable and rollback-able

### 2. Development Workflow

- Read and understand existing code before making changes
- Follow existing patterns and conventions in the codebase
- Run tests after each change (if available)
- Use descriptive commit messages that explain the "why"
- Commit messages and PR titles use Conventional Commit style: `type(scope): summary`
  (e.g. `fix(physics): mantle over ladder tops`, `feat(play-through): ...`,
  `docs:`, `test:`, `refactor:`). Scope is optional; the type prefix is not.

### 3. UI Renders Identically in Flatscreen and VR

**A canvas must render the same way in flatscreen and in VR.** Text that is
styled, sized, or *positioned* differently between the two presentations is a
bug, not a cosmetic difference — a label that sits inside its button on screen
and above it in VR is the same class of defect as a wrong string.

Practically, when touching `shock2vr/src/ui/` or any UI emit path:

- **Placement is decided once**, in shared layout, in canvas pixels. Per-
  presentation code maps an already-resolved rect into its own space and makes
  no placement decisions of its own — no alignment, no text measurement, no
  ellipsizing, no per-element-kind branching that affects position or size.
- If a presentation genuinely must differ, confine it to one named conversion at
  the boundary, comment *why*, and cover it with a test. The known example used
  to be text anchoring - `world_space_text` anchored on the text's vertical
  centre while `screen_space_text` anchored on its top - which is now gone
  rather than confined: both build their glyphs from one routine, and
  `world_space_text` normalizes them into the centered unit square so a panel
  places a label with the same transform it uses for an image.
- **Prefer making divergence impossible over testing for it.** Independent emit
  paths drift silently: every feature added to one quietly misses the others
  (`ellipsize` shipped screen-only for exactly this reason).
- When changing a shared UI path, render-verify **both** presentations —
  `cargo dbgr --mission <scene>` and `--vr` — and compare where labels land
  relative to their widgets, not just that something drew.

### 4. Visual Changes

Whenever a change adds or alters something visible (a viewmodel/HUD/rendering/
material/lighting feature, a debug scene, an animation, a shader), capture a
short looping GIF and a still PNG of it and embed them in the PR — this is part
of the definition of done for visual work, so reviewers (human and LLM) can see
the result. When the change modifies an existing visual, include a before/after
too (capture the base ref with the same deterministic request sequence). Use the
**pr-visuals skill** (`.agents/skills/pr-visuals/`): it drives the headless
debug-runtime capture path (`/v1/step` + `/v1/screenshot` — no window
interaction, deterministic fixed-timestep), assembles the GIF, hosts the
binaries in a gist, and embeds them in the PR body. Run the capture in a
subagent when the active agent supports delegation; otherwise run it inline.

### 5. Saves Keep Loading

**A save written by any release since v0.0.3, or by the `main` a change is
based on, must load and restore its state in the changed build.** "This breaks
older saves" is a valid, blocking review finding. Both are tested (below).

- **Adding** a serialized field: give it `#[serde(default)]` (or make it an
  `Option`) so saves that predate it still decode.
- **Removing** one is free: decoding ignores unknown fields.
- **Renaming, retyping or reshaping** serialized state: append a migration to
  `MIGRATIONS` in `shock2vr/src/save_load/save_data.rs`. It rewrites the save's
  JSON from the previous format version before decoding (property values
  included), and bumps `SAVE_FORMAT_VERSION`. Never edit a shipped migration.
  The tests below cannot see a renamed field that has a default or is an
  `Option`: it decodes as the default and the old value is silently lost.
  `SaveMetadata` is the exception: the Load menu reads it unmigrated, so it
  only ever gains defaulted fields.
- **Newly parsed authored data** needs a `restore_missing_component!` backfill
  in `shock2vr/src/mission/entity_populator/save_file_entity_populator.rs` only
  when code relies on it and has no sensible default.

`cargo test -p shock2vr save_compat` loads every real release save under
`shock2vr/tests/fixtures/saves/<tag>/` and fails if one no longer decodes or
drops a saved property or link. The e2e
`tools/shock2-sdk/test/release-saves.e2e.test.ts` loads each in the real runtime
and checks mission, position, quests and inventory against the fixture's
`manifest.json`. When tagging a release, write its fixtures with
`tools/shock2-sdk/scripts/gen-save-fixtures.ts` (usage in its header) and commit
them.

Before landing a change to anything serialized (save structs, script state,
parsed properties), run `npm run check:save-compat` in `tools/shock2-sdk` (needs
`DARK_ASSET_PATH`; the e2e suite's assets). It builds the merge-base with
`origin/main` in its own worktree and target dir (`target/save-compat-base` in
the clone, shared by its worktrees: ~2.4 GB, kept warm between runs), writes the
same checkpoint saves with it, and runs both tests above on them. Pass a ref to
compare against another base.

### 6. Token-Efficient Tool Output

A 30-day audit of agent sessions (the `audit-our-commands` skill) showed most
tool-result tokens go to *reading habits*, not to game tooling — `sed`-paging
source files (much of it re-paging files already read that session), whole-file
reads, wide greps, and full diffs. The debug runtime's HTTP responses and
`dark_query` are already cheap. Rules, ranked by measured savings:

- **Outline before paging any file over ~800 lines.** Grep its structure first
  (`grep -nE '^\s*(pub )?(fn|struct|impl|enum|trait)' <file>`), then make one
  targeted Read with `offset`/`limit` at the section you need. Don't page
  through a large file in serial `sed -n 'A,Bp'` windows — on `mission_core.rs`
  an outline is ~30x smaller than the file, and serial paging tends to re-fetch
  the same regions.
- **Never re-read what is already in context.** Repeat Reads of the same path,
  repeat searches, and `cat` followed by `cat -n` of the same file measured at
  ~6% of all tool-result tokens. If you saved a diff/log to a file yourself,
  grep it for what you need — don't page your own dump back into context.
- **`git diff --stat` first.** Only after the stat, diff the specific files you
  care about. Never `git diff | head -1200`-style truncation — you pay for the
  head and still might not see the file you needed.
- **Keep greps narrow.** `-A/-B/-C` context and unanchored patterns are where
  grep cost concentrates; scope by path and tighten the pattern before adding
  context lines. Never `grep -n "" file` as a substitute for reading a range.
  If the `rtk` proxy is installed, `rtk grep` is a large win for deliberately
  wide greps (it caps at 200 hits / 80-char lines, so don't use it when the
  exact hit count or long lines matter, and skip it for small greps — it's
  measurably worse there). Do **not** use `rtk git diff` for review — it drops
  hunks.

## Project Documentation

### Essential Reading

Before making any changes, review these documents:

- **`DEVELOPMENT.md`** - Setup and build instructions
- **`README.md`** - Project overview and goals

### Reference Materials

- **`references/`** - Technical specifications and data formats
  - `entities.md` - Comprehensive entity system documentation (templates, properties, links)
  - `cutscene_formats.md` - Cutscene format documentation
  - `pathfinding.md` - AI pathfinding and navigation mesh documentation
  - `dark_engine_climbing_info.md` - Climbing mechanics reference
  - Various `.spew` files with animation and sound data
- **`projects/`** - In-progress feature documentation and design notes
- **[Telliamed's script reference](https://thiefmissions.com/telliamed/allscripts.html)**
  - Reference for original Dark Engine object scripts, including their inheritance,
    messages, properties, links, and behavior. Consult it when implementing or
    debugging script parity; for example, `LaserShot` delays making its object
    visible, so an authored `NoRender` property need not mean permanent invisibility.
  - Cross-check with game data and original source where available; the reference
    does not specify every implementation detail or timing value.

## Project Structure

This is a Rust-based VR port of System Shock 2. Key components:

- `dark/` - Dark engine file format readers (bin, mis, cal, gam, etc)
- `engine/` - Core OpenGL rendering engine
- `shock2vr/` - Core gameplay logic
  - `scripts/` - Object script implementations
  - `mission/` - Mission running logic
  - `save_load/` - Game state serialization
  - `creature/` - Creature definitions and hitboxes
  - `input/` - Discrete input actions shared across runtimes (see Input Action System below)
  - `pathfinding/` - A* pathfinding service and path visualization
- `runtimes/` - Platform-specific runtime implementations
  - `desktop_runtime/` - Desktop version
  - `oculus_runtime/` - Oculus Quest VR version
  - `debug_runtime/` - HTTP-controlled runtime for automation and testing
- `tools/` - Development tools
  - `dark_query/`, `dark_viewer/` - CLI tools for inspecting game data
  - `shock2-sdk/` - TypeScript SDK for driving the debug runtime (npm package)
  - `debug_command/` - CLI client for the debug runtime (placeholder)

## Entity System Workflow

The System Shock 2 entity system is central to game logic. Understanding it is crucial for most gameplay modifications.

### Core Entity Concepts

- **Templates**: Blueprint definitions with unique IDs (stored in gamesys + mission files)
- **Properties**: Data components defining entity behavior (P$ chunks)
- **Links**: Relationships between entities (L$ chunks, with optional LD$ data)
- **Inheritance**: MetaProp links create template hierarchies
- **Scripts**: Rust implementations providing entity logic

### Key Files and Data Flow

```
Data Files:
├── shock2.gam (gamesys)     - Base templates, common objects
└── *.mis (missions)         - Level-specific entities, overrides

Parsing:
├── dark/src/gamesys/        - Gamesys parsing (shock2.gam)
├── dark/src/ss2_entity_info.rs - Core entity data structures
├── dark/src/properties/     - Property definitions (P$ chunks)
└── dark/src/mission/        - Mission file parsing (*.mis)

Runtime:
├── shock2vr/src/mission/mod.rs - Entity merging and instantiation
├── shock2vr/src/mission/entity_creator.rs - Entity creation logic
└── shock2vr/src/scripts/    - Entity behavior implementations
```

### Script Purity & Effects

Object scripts (`shock2vr/src/scripts/`) are pure with respect to the world:
they read via `View<...>` borrows, mutate only their own `&mut self` state, and
express every world change as a returned `Effect` (applied centrally by the
mission loop, `mission_core`'s effect handler). This keeps world mutation in
one traceable choke point, makes scripts unit-testable by asserting on the
returned effects, and keeps save/load consistent.

- **One-shot semantic transitions → an `Effect`.** Setting a Dark property
  (`SetObjectState`, `SetLocked`, `SetEcologyState`, ...) gets a dedicated
  variant; the applier's `world.add_component` inserts-or-replaces, so it also
  covers entities that never authored the property. Note the effect is applied
  *after* the script returns: a script cannot read back state it just emitted
  in the same frame — track the post-transition value locally if the same
  update depends on it (see `trigger_ecology`'s recovery-expiry poll).
- **Continuous per-frame integration of a prop the script exclusively owns**
  (e.g. `std_door`'s `PropTranslatingDoor` motion, tweq frame advancement) is
  the tolerated exception where `ViewMut` is acceptable — a round-trip effect
  per frame adds ceremony without benefit. Prefer an effect when in doubt.
- **Scripts never add components** (`EntitiesView::add_component`) — component
  creation belongs to entity instantiation or the effect applier.
- Script-private state that must survive save/load (timers, latches, modes)
  goes through the `script_state_key`/`save_state`/`restore_state` hooks
  (`SavedScriptState`), not new ECS components or bespoke save fields — see
  `picture_swap` and `trigger_ecology` for the pattern.

## Input Action System

Discrete, non-contextual inputs (quick save/load, debug spawns, pathfinding test) flow through a unified action system in `shock2vr/src/input/` rather than per-runtime key handling:

```
Desktop:  GLFW polling → DesktopInputMapper → InputActionState → ActionDispatcher → Effects
Debug:    HTTP POST /v1/input/action      → InputActionState → ActionDispatcher → Effects
Oculus:   OpenXR action states            → InputActionState → ActionDispatcher → Effects
```

Quest button/chord paths live beside their actions in
`InputAction::quest_touch_click_path` / `quest_touch_chord_paths`, so the
mapping is host-testable even though `oculus_runtime` only builds for Android.
The four Touch **face buttons** are bound there RAW, by hand and position
(`LeftHandLowerButton` .. `RightHandUpperButton`); what a press means is
resolved per hand by the pure table in `shock2vr/src/hand_buttons.rs`
(`resolve_hand_button`), which the mission applies. The **lower** button (left
`X` / right `A`) is `Jump` on both hands whatever they hold - a hand full of gun
still has to be able to jump - and only the **upper** one (left `Y` / right `B`)
is contextual: the log reader with a free hand, the gun's fire mode with a gun,
the psi selection MFD with the amp. While the cyber interface is up, lower
closes it instead. The left **Menu** button is raw too (`MenuButton`): `Game`
splits it with `input::MenuHold` into a short press (toggle the cyber interface)
and a 0.5 s hold (the pause menu, with the cutscene skip's ring as its hold
readout). The current key and controller bindings are listed in
[DEVELOPMENT.md](DEVELOPMENT.md#debug--developer-keys).

- **`InputAction`** (`input/actions.rs`) - serde-enabled enum of all discrete actions
- **`InputActionState`** (`input/state.rs`) - edge-triggered action state, consumed once per `Game::update`
- **`ActionDispatcher`** (`input/dispatcher.rs`) - maps triggered actions to `Effect`s; takes `&InputContext` because player-relative actions need head rotation

**Contextual** hand interactions (trigger pull, grab, drop) are NOT actions - they depend on game state and are handled by `VirtualHand` reading `InputContext` directly.

### Adding a New Action

1. Add a variant to `InputAction` plus its `all()` / `as_str()` entries (`shock2vr/src/input/actions.rs`)
2. Map it to an `Effect` in `ActionDispatcher::dispatch` (`shock2vr/src/input/dispatcher.rs`)
3. Optional: bind a key in `DesktopInputMapper` (`runtimes/desktop_runtime/src/input_mapper.rs`)
4. It is now triggerable via HTTP (`POST /v1/input/action`) and the SDK (`game.input.trigger(...)`) with no further wiring

## Tooling Notes

### VR Pose Authoring (`dark_explorer`)

Use **`dark_explorer` for persistent VR asset placement edits**, including hand
poses and the personal access card's resting pose on the battle belt. Its
**VR Setup** tab provides Hand grips and Belt card modes:

```bash
cargo dx ui --belt-card                 # card at rest, previewed against the belt
cargo dx ui --grip scipass              # card held in a hand
cargo dx ui --grip atek_h --grip-hand left
```

The Belt card editor saves position (centimetres in the UI) and rotation
(degrees) to `assets/vr-belt-card.json`; gameplay loads it when the mission
starts. Save, then restart the game; include the asset when deploying to
Quest. `--belt-card-library <path>` opens another resource for editing or
preview. Save As writes a separate file; copy it to the canonical asset path
to use it in game. The preview and runtime share `shock2vr::vr_belt` transforms,
so rendering and the resting grab target follow the same pose.

Grip poses saved on the headset live in `<data root>/vr-grip-overrides.json`
(same format as `assets/vr-grips.json`) and win over every shipped grip at
load. Its `support` map holds support-hand poses captured in the workbench's
Support mode (palm anchor, wrist rotation, fingers; region, motion and radii
stay authored in `assets/vr-support-grips.json`). Bring them into the repo with
`cargo dvr grips pull`, then `cargo dx merge-grips vr-grip-overrides.json`
(each pose replaces the entry the game would have used), and
`cargo dvr grips clear` so they stop shadowing
later asset edits. To pose with a tracked hand while the other holds a
controller, run `cargo dvr features set multimodal on` (Quest multimodal; off by
default).

To judge weapon grips without a headset, render them:
`cargo run -p debug_runtime --example grip_audit -- --output /tmp/grips` draws
every weapon one- and two-handed, trigger open and pressed, from nine cameras,
and writes clipping depths and gaps to `report.json`. Pose by eye from the
images and use the numbers only as a check: a hand with no clipping can still
sit beside the handle. `--refine` then trims clipping with small moves off the
primary poses (mirrored to the other hand; support poses stay) and writes the
library beside the images; look again before copying it to `assets/`.

Models with the same geometry share one grip: `assets/vr-grip-classes.json`
lists each class as an array whose **first model is canonical**. Every grip
lookup, headset save, Explorer edit and `merge-grips` uses the canonical
model's entry, so shipped libraries keep entries for canonical models only
(a test enforces it; headset poses saved under a member are re-keyed on
load). To let another member's pose win, move it first and rename its entry
(restore it from git if it was pruned); a model taken out of a class needs a
pose of its own (Explorer prepares one). Add a model only when its mesh
matches the canonical one within ~1 mm at the same scale. An invalid file (a
model in two classes, a one-model class) is logged and ignored.

Developer parameters such as belt height/distance are **session-only whole-belt
fit controls**. They do not replace asset authoring when the request is to
adjust the card *relative to the buckle*, or a hand *relative to an item*.
Preserve that distinction when choosing or extending a calibration tool.

### Entity, Motion & Speech Queries (`dark_query`)

`cargo dq` inspects gamesys/mission data without launching the game — use it to understand entity relationships and debug complex interactions (`cargo dq --help` for full usage):

```bash
# Entities and templates (positive IDs = entities, negative = templates)
cargo dq entities earth.mis --limit 5          # list entities in a mission
cargo dq entities earth.mis 443                # entity detail: properties, links (both directions), inheritance tree
cargo dq templates 22                          # template -22 detail (avoids awkward negative-ID args)
cargo dq entities earth.mis --filter "*Door*"  # wildcard search across names, properties, links, scripts
cargo dq entities earth.mis --filter "P$SymName:*Robot*"  # property-value filter
cargo dq entities earth.mis --filter "S$stddoor"          # script filter (inheritance-aware)
cargo dq templates --filter "ParticleLaunchInfo.launch_type=2"  # property field value (type name as dq prints it; value is a glob)
cargo dq entities --only-unparsed              # find entities with unparsed data
cargo dq unparsed-audit                        # tally unparsed chunks, stub/no-op/unregistered scripts and unhandled reactions across gamesys + all missions

# Motion database (creature animations, tag-based like the original spew files)
cargo dq motion human +playspecmotion --limit 5  # creature by name or ActorType id (0=human, 2=droid, ...)
cargo dq motion 0 +cs:184                        # tags support values (e.g. a specific cutscene)

# Speech database (voices, concepts, tags)
cargo dq speech                                  # list voices
cargo dq speech 2 +concept:spotplayer +alertlevel:three  # query clips by tag filters
```

Tips: use `--limit N` for quick iteration; all filters are case-insensitive and inheritance-aware.

### Benchmarks (`tools/bench`)

`cargo bn` is the benchmark CLI, namespaced by subsystem so new domains (e.g. mission loading) can be added beside `path`. The `path` domain loads AIPATH data straight from mission files (no game session) and exercises `shock2vr::pathfinding::PathfindingService`, so pathfinding changes are measurable:

```bash
cargo bn path stats medsci1.mis     # cell/link counts, flag + okBits audit, walk connectivity
cargo bn path bench --all           # seeded queries: latency, success rate, path quality (inflation/turn)
cargo bn path bench medsci1.mis --queries 500 --json   # machine-readable, reproducible via --seed
cargo bn path show medsci1.mis --from "-10,0,5" --to "20,0,30"  # dump one path's waypoints
cargo bn path cell medsci1.mis --at "20,0,30"   # all cells overlapping a position, with links
```

Run `cargo bn path bench` before and after touching `shock2vr/src/pathfinding/` or `dark/src/mission/path_database.rs` and compare the tables (fixed `--seed` makes runs comparable).

To visualize a path in-game instead of numerically: launch the debug runtime, set start/goal with the `PathfindingTestCycle` input action (bound to P on desktop), and screenshot - see "Iterating on Visual Features" below.

### Iterating on Visual Features

For debugging visual/rendering changes without a full interactive session:

1. **dark_viewer with `--debug-no-render`**: Loads assets and exits after the first frame, useful for adding logging to inspect model/asset data:

   ```bash
   cargo dv grunt_p.bin --debug-no-render
   # Overlay the fitted per-joint hitbox shapes (capsules/boxes) on the animated
   # mesh - physics-free, animatable - to eyeball fit across poses:
   cargo dv grunt_p.bin --animation <clip> --debug-hitboxes --debug-skeletons
   # Dump a .bin object model's sub-objects with their model-space bounds, to
   # read a per-model anchor (a magazine, a grip) off the art instead of
   # eyeballing it - see `vr_config::MAGAZINE_ANCHORS`:
   cargo dv ar15_h.bin --debug-subobjects
   ```

2. **Debug Runtime**: HTTP-controlled game runtime for programmatic control and introspection:

   ```bash
   # Start debug runtime. NOTE: do NOT add an extra `--` after `cargo dbgr` -
   # the alias already ends in `--`, so `cargo dbgr -- --mission ...` passes a
   # literal `--` to clap and fails with "unexpected argument '--mission'".
   #
   # Presentation defaults to FLATSCREEN (like desktop_runtime) - first-person
   # viewmodel, screen-space HUD, right-hand trigger fires. Pass `--vr` for the
   # VR forearm/two-hand path. (Flat is what most weapon/aim testing needs; in VR
   # mode the flat weapon-wield / fire path is inactive.)
   #
   # The window is HIDDEN by default (offscreen render) so the runtime never
   # steals focus or pops to the foreground - `/v1/screenshot` still works.
   # Pass `--visible` to watch the game in a real window.
   # `--window-size 1920x1080` renders (and screenshots) at that size;
   # the default is 800x600.
   cargo dbgr --mission medsci1.mis --port 8080

   # With no --mission it boots the main menu (same entry point as the flat
   # desktop runtime), so always pass one when a scene/mission is what you want.
   #
   # --port binds EXACTLY the port given and fails loudly if it is taken (a
   # silent move to another port would leave callers talking to somebody
   # else's runtime). For a throwaway capture, pass `--port 0` to get an
   # OS-assigned port. Either way the runtime prints the port it bound before
   # it serves anything, so read it rather than assume it (the pid and
   # instance_id answer "what is running, and is it mine?" without lsof):
   #   SHOCK2QUEST_PORT port=54321 pid=8123 instance_id= address=127.0.0.1:54321
   #
   # The runtime also exits by itself after 30 minutes with NO HTTP request
   # (`--idle-timeout-secs`, 0 disables), logging SHOCK2QUEST_IDLE_EXIT, so a
   # runtime orphaned by a dead session stops holding ~700 MB and a port. Any
   # request resets the timer; a request in flight never counts as idle.

   # Level transitions are deferred behind the loading screen on the shipping
   # runtimes, but that deferral waits on a wall-clock level parse while
   # stepping is deliberately wall-clock independent - so this runtime lands a
   # transition as soon as it starts and a warp/bulkhead button is observable
   # immediately. Pass `--defer-transitions` to see the loading screen instead.

   # Control via HTTP
   curl http://127.0.0.1:8080/v1/step -X POST -d '{"frames": 10}'
   curl http://127.0.0.1:8080/v1/screenshot -X POST -d '{"filename": "test.png"}'

   # Inspect physics state (works for full missions AND debug_* scenes).
   # Bodies are enumerated from Rapier directly, so many bodies can share one
   # entity_id - use ?entity_id=N to scope to one entity.
   curl "http://127.0.0.1:8080/v1/physics/bodies?entity_id=4"
   curl http://127.0.0.1:8080/v1/physics/bodies/12   # detail by body_id

   # Ask what a hand at a world point could grab: "ladder" (an authored
   # climbable face whose per-face `PropPhysAttr.climbable` bit is set),
   # "ledge" (a walkable top more than a step above the feet - the mantle
   # hold), or null. Optional `radius` and `feet_y` (defaults to the player's).
   curl "http://127.0.0.1:8080/v1/physics/grip?x=-6.8&y=3&z=0"
   # A ladder's rungs and rails, read off its model (its physics body is one
   # box): rick ladders give 2 rails + a rung every 0.8, the 16' pole ladder
   # 1 pole + side pegs. 404 with the reason for an entity with no model.
   # Take the id from a /v1/physics/grip hit (`entity_id`) - ids change per run.
   curl "http://127.0.0.1:8080/v1/physics/ladder?entity_id=8"

   # Inspect what the renderer actually drew on the last frame: per-object
   # entity/model, effective transparency, depth-write and backface-culling
   # winding. Answers "why does this prop look transparent/inside-out?" with
   # data rather than screenshots. A translucent prop with depth_write=false
   # came from PropRenderAlpha; with depth_write=true it is the material's own
   # transparency.
   curl "http://127.0.0.1:8080/v1/scene?transparent=true"
   curl "http://127.0.0.1:8080/v1/scene?entity_id=246"

   # Inspect impulse joints (constraint health): per-joint anchor
   # separation + applied impulse. A healthy ball
   # joint at rest has separation ~0 and a small impulse; persistent values mean
   # the rig is fighting itself.
   curl http://127.0.0.1:8080/v1/physics/joints

   # Trigger discrete input actions (same actions as desktop keybindings)
   curl http://127.0.0.1:8080/v1/input/actions
   curl -X POST http://127.0.0.1:8080/v1/input/action -d '{"action": "PathfindingTestCycle"}'

   # Inject a script message into an entity (damage/frob/AI signal/switch-link
   # on/off) - drives script behavior directly without a world interaction.
   # Body is a tagged DebugEntityMessage. TurnOn/TurnOff are what tripwires and
   # buttons send over SwitchLinks - use them to exercise doors/traps directly.
   curl -X POST http://127.0.0.1:8080/v1/entities/122/message -d '{"type": "Damage", "amount": 5.0}'
   curl -X POST http://127.0.0.1:8080/v1/entities/40/message -d '{"type": "TurnOn"}'

   # Flat debug input: right stick = movement [strafe, forward], left x = turn.
   # Every stick reads +x as a push right and +y as a push forward.
   # With --vr: left stick = movement, right x = turn. The turn stick y
   # flies only with the player_flight dev parameter enabled (default off).
   # (Teleporting into a trigger volume fires it, same as walking in.)
   curl -X POST http://127.0.0.1:8080/v1/control/input -d '{"right_hand.thumbstick": [0.0, 1.0]}'

   # Aim the head with head.look [yaw_deg, pitch_deg]. Pitch is POSITIVE DOWN
   # (+60 looks at the floor, -60 at the ceiling), like mouse-look. For an
   # exact world direction, place the debug camera with look_at instead.
   curl -X POST http://127.0.0.1:8080/v1/control/input -d '{"head.look": [90.0, -30.0]}'

   # (--vr) Hold a hand's grip point on a WORLD point: re-solved into the pawn-
   # local hand pose every frame, so it stays put while the body moves/turns
   # (exact at rest; trails by one frame's motion while moving). Rejected (400,
   # reason in body) beyond 0.7 m of that shoulder (a crouch lowers it - step
   # the crouch before targeting from it); while the body is out of
   # reach the hand stays put, then follows again. `null`, a
   # `<hand>_hand.position` patch, a replay or a level change releases it. A gripped hand held this way
   # pulls nothing - to climb, release it and drive `position` down.
   # GET /v1/control/input reports each hand's world_target and world_position.
   curl -X POST http://127.0.0.1:8080/v1/control/input -d '{"right_hand.world_target": [-6.8, 2.3, 0]}'

   # Place the debug (free) camera anywhere and aim it - the only way to
   # photograph something the player's own eye cannot see, the player and
   # whatever they are holding included. `position` is the world-space EYE
   # position (the head composition is divided back out for you), and
   # `look_at` aims at a world point; pass `rotation` [w,x,y,z] instead for an
   # explicit orientation. Then step and screenshot as usual.
   curl -X POST http://127.0.0.1:8080/v1/camera \
     -d '{"position": [-32, 1, 21], "look_at": [-35, 0, 21]}'
   curl http://127.0.0.1:8080/v1/camera            # read it back (eye_position/eye_rotation)
   curl -X POST http://127.0.0.1:8080/v1/camera -d '{"detached": false}'   # back to the player
   #
   # Notes: placing turns the `free_camera` developer option on (nothing else
   # would keep the placement past the next /v1/step, which re-attaches while
   # the option is off). The pawn is NOT moved and nothing that reads the
   # player's position notices - but while detached the locomotion sticks fly
   # the camera instead of walking the player, so re-attach before driving.
   # Aim the head (/v1/control/input head.look) BEFORE placing: the runtime
   # composes the tracked head onto the camera pose, and the placement divides
   # out the head as it was at request time, so a later head patch swings the
   # camera off its look_at. Re-POST the placement if you re-aim.
   # Culling still follows the *player* by default, so a camera placed in
   # another room may see culled-away geometry; set the `free_camera_cull`
   # dev param (POST /v1/dev-params) when framing from far away.

   # Replay a recorded session (ToggleInputRecording, `<data>/recordings/rec-*.jsonl`):
   # loads its start save; the next N stepped frames play the recorded input,
   # dt and clock. Launch with the recording's --vr/--experimental flags.
   # Input/action patches sent mid-replay are overwritten by the next frame, and
   # a replay stops at a level transition (its loading frames are skipped).
   curl -X POST http://127.0.0.1:8080/v1/replay -d '{"path": "/path/to/rec-123.jsonl"}'

   # IMPORTANT: Always shut down when done to avoid interfering with user's session
   curl -X POST http://127.0.0.1:8080/v1/shutdown
   ```

   **Entity IDs are NOT stable across runs**: the runtime assigns each object a
   shipyard entity ID at load, and a given object gets a **different ID every
   launch** (these also differ from the mission-file object IDs that `dark_query`
   prints). Only **templates** (negative IDs / `PropTemplateId`) and mission-file
   object IDs are stable identities; concrete runtime entity IDs are not. So any
   automation must **discover entities by name or template** each run - e.g.
   `GET /v1/entities?filter=OG-Pipe` then read `AIBehavior`/`AIAlertness` from
   `/v1/entities/:id` - and must **never hardcode a runtime entity ID** (a
   hardcoded ID silently points at a different object next run). The
   `template_id` field in `/v1/entities` output *is* stable across runs and
   matches `dark_query`'s id space, so it's a durable handle for identifying an
   entity (e.g. all three eng1 Blue Monkeys report `template_id` 164/781/809
   every launch); filtering by **name** also works.

   **Stepping & determinism**: stepping uses a **fixed 60 Hz timestep**, so
   `{"frames": N}` advances exactly `N/60` s of simulation time and
   `{"duration":"3s"}` runs exactly `3 * 60` frames - deterministic and
   independent of HTTP request timing (a settling crate falls at a real rate
   regardless of how fast you poll). Only free-running (not stepping) uses real
   wall-clock dt. One caveat: AI path queries run on a dedicated worker
   thread (`pathfinding::async_queries`), so the exact frame an AI adopts a
   new route can jitter by a frame or two between runs - assert on coarse AI
   behavior (distances, alertness) rather than exact positions.

   **Reliable control (no headers/retries/sleeps needed)**: `/v1/step` **blocks
   until all requested frames have actually run**, and `/v1/screenshot` captures
   the **fully-rendered** frame, so a plain `step` then `screenshot` is
   deterministic - no `sleep`, no re-shooting to dodge blank frames. JSON bodies
   are parsed **regardless of `Content-Type`**, so `curl -d '{"frames":120}'`
   (without `-H 'Content-Type: application/json'`) works; an omitted body is
   treated as `{}`. (Note: time-based systems - particles, animation - only
   advance via `/v1/step`; physics also advances while free-running because it
   uses its own fixed substep.)

   **Driving the 2D UI headlessly.** Two traps cost a whole verification pass
   each; neither is a runtime limitation.

   - **A frobbed object panel auto-closes unless the player is standing next to
     it.** `POST /v1/entities/:id/message '{"type":"Frob"}'` on a keypad,
     replicator or corpse really does open its panel - and `FlatUiHost` then
     closes it on the very next frame when the object is further than
     `PANEL_AUTO_CLOSE_DISTANCE` (4.0 world units, the original's per-overlay
     `distance` check). So `/v1/ui` reports `active_panel: null` and the frob
     looks like it did nothing. **Teleport within ~4 units first**, then frob;
     one `/v1/step` frame is enough:

     ```bash
     curl -X POST .../v1/player/teleport -d '{"x":-25.2,"y":0.9,"z":-11.4}'
     curl -X POST .../v1/entities/195/message -d '{"type":"Frob"}'
     curl -X POST .../v1/step -d '{"frames":1}'      # active_panel is now the keypad
     ```

   - **`pointer.pressed` is a NUMBER channel, not a boolean.** `{"pointer.pressed":
     true}` is rejected with `channel 'pointer.pressed' expects a number, got true`
     in the response body - and since `curl` still exits 0, a script that does not
     read the body sees a silent no-op and concludes the button is unimplemented.
     Use `1.0` / `0.0`, and press *and release* to make a click edge. This is how
     the use-mode utility buttons (`ACCESS`, `MFD`, `RES`, `MAP`, `?`) open the
     character sheet, research overview and access-card list:

     ```bash
     curl -X POST .../v1/input/action -d '{"action":"ToggleUseMode"}'
     # rects come from /v1/ui `utilities`; normalize by the 640x480 canvas
     curl -X POST .../v1/control/input -d '{"pointer.position":[0.74375,0.9375]}'
     curl -X POST .../v1/control/input -d '{"pointer.pressed":1.0}'
     curl -X POST .../v1/step -d '{"frames":2}'
     curl -X POST .../v1/control/input -d '{"pointer.pressed":0.0}'
     curl -X POST .../v1/step -d '{"frames":5}'      # character sheet is up
     ```

   In general: **read the response body of `/v1/control/input`.** It reports
   per-channel rejections, and every channel is a float.

3. **TypeScript SDK (`tools/shock2-sdk`)** — **preferred for multi-step testing and verification**. A Playwright-style wrapper over the debug runtime HTTP API that handles the full lifecycle: spawning the runtime, waiting for readiness, capturing logs, and automatic shutdown via `await using`. See `tools/shock2-sdk/README.md` for the full API.

   ```bash
   cd tools/shock2-sdk
   npm install         # first time only (per worktree - node_modules is not shared)
   npm test            # fast unit tests
   npm run test:e2e    # launches real debug runtimes (pathfinding scenario, mission load smoke tests)
   ```

   ```ts
   import { GameServer } from "@shock2vr/sdk";

   await using game = await GameServer.launch({ mission: "medsci1.mis", port: 8091 });
   await game.step({ frames: 10 });
   await game.input.trigger("PathfindingTestCycle");
   await game.waitFor(
     async () => (await game.pathfindingTest.status()).state === "WaitingForGoal",
   );
   ```

   **When to use which**: raw `curl` is fine for one-off pokes at a running instance; use the SDK whenever a task needs launch/verify/shutdown or multi-step assertions. Write durable scenario tests as `tools/shock2-sdk/test/*.e2e.test.ts` (gated behind `SHOCK2_E2E=1` so `npm test` stays fast). `test/missions.e2e.test.ts` verifies every mission in `Data/` loads — run it after changes to level loading or entity instantiation.

4. **Debug Scenes**: Minimal test scenes for isolating specific features. Pass as the `--mission` argument:

   | Scene                    | Purpose                                      |
   | ------------------------ | -------------------------------------------- |
   | `debug_camera`           | Test security camera AI behavior             |
   | `debug_turret`           | Test turret AI and targeting                 |
   | `debug_hitbox`           | View fitted hitbox shapes across poses |
   | `debug_gloves`           | Test VR hand/glove rendering                 |
   | `debug_hand_poses`       | 25AE authored hand poses, anchored at a common hand origin |
   | `debug_joint_constraint` | Test physics joint constraints               |
   | `debug_hud`              | Test HUD rendering                           |
   | `debug_map`              | Test map/automap rendering                   |
   | `debug_melee`            | VR melee: weapon rack, hybrids and arachnids to hit, trigger-free contact damage |
   | `debug_ai_ranged`        | Shotgun hybrid, midwife, security droid and slug turret firing on sight (AI muzzle flash/smoke); set `cheat` to survive |
   | `debug_bullet_time`      | VR bullet time: Speed Boost hypo (left) + laser-sighted pistol (right), second in the left holster, vs a shotgun hybrid; the hypo slows the world to 0.25; hold both grips |
   | `debug_interactions`     | Quiet labeled rack: mug, magazine, basketball, wrench, pistol, shotgun, fusion cannon, worm launcher, ammo clip, psi amp; DebugReloadLevel resets the rack |
   | `debug_ladder`           | Climbing stations: ledge top-out, two-sided arch, stacked rungs, short ladder, mantle block, plain wall (flat + VR); plus mission-repro stations for open ladder bugs (z=36..96) |
   | `debug_minimal`          | Bare minimum scene for basic testing         |
   | `debug_weapons`          | Flat weapon viewmodel + aim (wall ahead; cycle weapons with `DebugCycleWeapon`) |
   | `debug_psi`              | Psi amp casting (auto-equips the amp; select powers with `CyclePsiPower`) |
   | `debug_annelid`          | Annelid egg pods (goo / grub / swarmer), one per station; walk up to hatch one |
   | `debug_gamepig`          | GamePig handheld auto-equipped, every game installed |

   ```bash
   # Use with debug runtime for programmatic control
   cargo dbgr --mission debug_camera --port 8080
   ```

   Debug scenes are defined in `shock2vr/src/scenes/` and provide isolated environments for testing specific game systems without loading full missions. They are fully introspectable over HTTP (entities, physics bodies, raycast) just like real missions, via `GameScene::as_debuggable()`.

### Available Mission Files

For testing entity queries and game features, these mission files are available in `Data/`:

| Mission       | Description                    |
| ------------- | ------------------------------ |
| `earth.mis`   | Earth - tutorial/intro level   |
| `station.mis` | Station - hub area             |
| `medsci1.mis` | MedSci deck 1                  |
| `medsci2.mis` | MedSci deck 2                  |
| `eng1.mis`    | Engineering deck 1             |
| `eng2.mis`    | Engineering deck 2             |
| `hydro1.mis`  | Hydroponics deck 1             |
| `ops1.mis`    | Operations deck 1              |
| `rec1.mis`    | Recreation deck 1              |
| `command1.mis`| Command deck 1                 |

Use with `dark_query`: `cargo dq entities earth.mis --limit 10`

This table lists the most commonly used levels; `Data/` contains the full set (23 `.mis` files including `hydro2/3`, `ops2-4`, `rec2/3`, `command2`, `rick1-3`, `many`, `shodan`). The SDK smoke test `tools/shock2-sdk/test/missions.e2e.test.ts` verifies all of them load.

All 23 missions currently load, including `shodan.mis` (the AIPATH parser EOF crash was fixed
in [#267](https://github.com/tommy-xr/shock2quest/issues/267)).

### File Format Investigation

When working with entity data, you may need to examine raw game files:

1. **Inspect model files**:

```bash
# Use dark_viewer to examine model structure
cargo dv grunt_p.bin

# Use dark_query to list entities
cargo dq entities medsci1.mis
```

2. **Compare gamesys vs mission data**:

   - Gamesys contains base templates and common definitions
   - Mission files override/extend gamesys data for level-specific needs
   - The `merge_with_gamesys()` function combines both sources

3. **Verify property data**:
   - Property chunks have 8-character names (P$Position, P$Scripts, etc.)
   - Each property has a length prefix and binary data
   - Property parsing must exactly match Dark Engine format

### 2D Screen Layouts (`*R.BIN` widget rects)

Each frontend/HUD screen in `res/intrface/` pairs a `*.PCX` backdrop with a `<SCREEN>R.BIN`
**layout file** giving the pixel-perfect widget positions — so don't eyeball overlay
coordinates, read them from the BIN. Examples: `LOADING.PCX` + `loadingr.BIN` (loading
screen: disc, bar, status text), `MAIN.PCX` + `MAINR.BIN` (main menu: 6 buttons + corner),
`NEWGAME.PCX` + `NEWGAMER.BIN`, `OPTION*.PCX` + `OPTION*R.BIN`, `GAMELODR/GAMESAVR.BIN`.

Format: a header-less list of **LTRB `int16` rectangles** in the 640×480 UI canvas, 8 bytes
each (`file_size / 8` = widget count), in a screen-defined order. Load via
`dark::importers::UI_LAYOUT_IMPORTER` → `Vec<MapRect>` (same binary format as the
map-position files). See `shock2vr/src/scenes/loading.rs` for a usage example.

Quick peek (decode the rects directly):

```bash
python3 -c "import struct,sys; d=open(sys.argv[1],'rb').read(); v=struct.unpack('<%dh'%(len(d)//2),d); print([(v[i],v[i+1],v[i+2]-v[i],v[i+3]-v[i+1]) for i in range(0,len(v),4)])" /path/to/res/intrface/loadingr.BIN
```

### Entity System Reference

See `references/entities.md` for comprehensive documentation of:

- Template inheritance mechanisms
- Property types and data formats
- Link types and their purposes
- File format specifications
- Code architecture details

## Development Commands

### Building

- Desktop: `cargo dr`
- Quest VR: `cd runtimes/oculus_runtime && source ./set_up_android_sdk.sh && cargo apk run --release`

### Cargo Aliases

For faster development, the project includes convenient cargo aliases (defined in `.cargo/config.toml`). They run the optimized dev profile (see `[profile.dev]` in `Cargo.toml`), the same build `cargo test`/`cargo check` use - prefer them to `--release`, which compiles a second multi-GB tree.

- `cargo dr` - Desktop runtime (shorthand for `cargo run -p desktop_runtime --`)
- `cargo dq` - Dark query CLI tool (shorthand for `cargo run -p dark_query --`)
- `cargo dv` - Dark viewer tool (shorthand for `cargo run -p dark_viewer --`)
- `cargo dbgr` - Debug runtime with HTTP control (shorthand for `cargo run -p debug_runtime --`)
- `cargo dbgc` - Debug command client (shorthand for `cargo run -p debug_command --`)
- `cargo bn` - Benchmark CLI (shorthand for `cargo run -p bench --`; `bench` collides with the built-in cargo command)
- `cargo dxr` / `cargo dqr` / `cargo dbgrr` - `dx` / `dq` / `dbgr` from the binaries CI built for a PR or ref, with no local build (`cargo dxr 1234 ui`; needs `gh`). `cargo ci 1234` prints that `debug_runtime`'s path. Only the build is remote: `assets/` (grips, belt, holsters) and tests come from your checkout, so check out the PR when it changes them. Refs resolve on GitHub, so push first; CI keeps builds 7 days. A flag right after the target goes to the tool, so pass the binary's own flags after `--` (`cargo dbgrr 1234 -- --mission earth.mis`)

Example usage:
```bash
cargo run -p desktop_runtime -- --vr --experimental physical_held_items
cargo dq entities earth.mis --filter "*Door*" --limit 10
cargo dv grunt_p.bin
```

**Note**: These aliases only work for desktop development. Android builds still require the full `cargo apk` commands.

**For agents**: Do not use `cargo dr` - it opens an interactive window that requires user intervention to close. Use the debug runtime (`cargo dbgr`) instead, which can be programmatically controlled and shut down via HTTP.

### Experimental Features

The project supports experimental flags for gating in-progress features during development:

#### Using Experimental Flags

- Add `--experimental` flag followed by feature names when running desktop runtime
- Example: `cargo run -p desktop_runtime -- --vr --experimental physical_held_items`
- Multiple features: `cargo run -p desktop_runtime -- --vr --experimental physical_held_items,physical_gun_weight`

#### Available Experimental Features

- **`profile_cpu`**: opt-in inclusive CPU phase timings and simulation-clock
  diagnostics. This does not change simulation timing; see `benchmarks/README.md`.
- **`fixed_simulation`**: opt-in 60 Hz scene scheduling with the existing solver
  timestep. Legacy frame-driven updates remain the default. On Quest use
  `simulation-clock.txt` containing `fixed` (`cargo dvr features set
  simulation-clock fixed`), or an explicit benchmark fixture.
  Catch-up/input-backlog and interaction/presentation checks remain before default
  promotion; see `projects/quest-120hz.md`.

- **`nav_bridges`**: reconnect the AI navigation mesh for full-map pathfinding. The
  shipped mission data partitions the walk graph into per-area islands with no links
  between them (original AI pathfinding was area-local); this flag synthesizes
  island-crossing links across small gaps (stair strips, thresholds) and makes
  blocking-OBB cells (furniture baked into the mesh) passable at a cost penalty so
  A* can route across the whole level. Without it, pathfinding uses only the
  faithful shipped graph (per-area, plus zone-pair and flat-seam traversal which are
  always on). Doors the engine cannot operate (no runtime entity / no TransDoor
  prop, e.g. shield membranes) are sealed in A* in every mode. Verify AI routing
  with `GET /v1/ai/paths` on the debug runtime.

- **`high_detail_meshes`** / **`no_high_detail_meshes`**: force the 25AE
  high-detail (`PMNM`) creature meshes on or off, overriding the default (on
  everywhere since the Quest 3 measurement in #1022; ~0.3 ms extra combined eye
  time in a 6-creature stress scene, +12 MiB PSS on medsci1). A classic install
  is unaffected either way - those `.bin`s carry no `PMNM` chunk. `no_...` wins
  a contradiction. The Quest runtime hardcodes its flag set, so on device the
  default is the only reachable setting without a rebuild. Tell-tale log line:
  `high-detail (PMNM) meshes: true|false`.

#### Adding New Experimental Features

1. **Gate the feature in code**:

   ```rust
   if options.experimental_features.contains("feature_name") {
       // Enable feature logic
   }
   ```

2. **Update this documentation** to list the new experimental feature

### Object lighting (enabled by default)

Objects (props, creatures, held items) are lit from the mission's own lights.
The `object_lighting` developer parameter can disable it for testing.
When disabled every object is shaded a flat ambient plus
the player's hand lights, so a prop under a lamp and one in a black corridor
look identical. With it, each object takes the lights its cell says reach it,
ranked and capped at the renderer's slots, and is shaded the way the original
did - inverse-*distance* falloff over the mission's authored ambient. Objects
are legitimately dimmer than the lightmapped walls behind them; three dev
params (`object_light_brightness`, `object_light_ambient`,
`object_light_wrap`) tune that live over HTTP. **No-op in `debug_*` scenes**,
which have no world rep and therefore no cells to take lights from. Inspect
the result with `GET /v1/scene`, whose `lighting` block reports each object's
resolved light count and the light it receives (authored lights before hand
lights are merged). Switched `P$AnimLight` sources use the same live intensity
map as the wall lightmaps, including restored save state; an off source does
not occupy a light slot. This does not add temporal flicker/pulse modes beyond
the existing controller. VR gloves sample at each rendered hand pose; VR held
models and flat first-person weapons use the same selection path. A held
visual outside the world rep falls back to the player's cell. Lit gloves drop
full-texture emission while keeping their emissive status-light mask.
The player's gloves and held items (VR and flat) never drop below the
`held_light_floor` ambient: authored lamps are mostly downward cones that
miss a hand at chest height, which otherwise reads as a black silhouette. Flat weapon
FOV is a per-object projection override, preserving world positions/normals
for lighting; its emissive attachments and the HUD remain independent.
This is no longer an experimental flag.

### Code Quality

- Check code: `cargo check`
- Format code: `cargo fmt`
- Lint code: `cargo clippy`
- Run tests: `cargo test`

### Build Validation

**MANDATORY: Core crates must compile before committing any changes.**

#### CI Compiles with `-D warnings`

The Build & Unit Test workflow sets `RUSTFLAGS="-D warnings"`, so **any warning (including `dead_code`) fails CI** even though it compiles locally. Before pushing, check with no warnings printed (cargo replays cached warnings, so a no-op check still reports them):

```bash
cargo check -p shock2vr -p desktop_runtime -p debug_runtime 2>&1 | grep -E '^(warning|error)'   # must print nothing
```

Don't set `RUSTFLAGS` locally: it is part of every crate's fingerprint, so
switching it on and off rebuilds all dependencies each time.

#### Always Scope to Packages (`-p`)

Do not run bare `cargo check`/`cargo build` at the workspace root on desktop - the workspace includes Android-only crates (`oculus_runtime` → `ndk-sys`, `oboe-sys`) that fail to compile for non-Android targets. CI scopes every build per-package for the same reason.

#### Standard Validation

For most changes to core crates (`shock2vr`, `dark`, `engine`):

```bash
cargo check -p shock2vr
```

This validates the main game logic without requiring platform-specific setup.

#### Runtime-Specific Validation

Only validate specific runtimes when you've made changes to them:

```bash
# Desktop runtime (if changes made to runtimes/desktop_runtime)
cargo check -p desktop_runtime

# Oculus runtime (if changes made to runtimes/oculus_runtime)
cd runtimes/oculus_runtime
source ./set_up_android_sdk.sh
cargo apk check
```

**Note**: The oculus runtime requires Android SDK setup. Only validate it when making oculus-specific changes.

## Incremental Change Process

### 1. Research Phase

- Read relevant source files and understand data flow
- Check `references/` folder for technical specifications
- Understand existing patterns and conventions

### 2. Planning Phase

- Break the change into 2-3 small, logical steps maximum
- Identify which files need modification
- Plan testing approach for each increment
- Consider VR performance implications:
  - Quest hardware constraints require efficient code
  - Analyze rendering paths for frame rate optimization
  - Review memory usage patterns

### 3. Implementation Phase

- Make minimal changes to achieve one specific goal
- If there are issues found, like a bug or potential refactoring, that are outside of the scope of the current goal, you _MAY_ open an issue with enough details to make it actionable in a separate pass.
- It may be necessary to create one-off CLI tools to exercise functionality - feel free to add these as part of the PR. This is especially useful when a change requires understanding game metadata (the .gam or .mis files) - querying the data with existing parsing tools helps with understanding the format.
- Follow existing code patterns and naming conventions
- **Run `cargo check -p shock2vr` after each logical group of changes** (see Build Validation for CI's exact flags)

### 4. Validation Phase

- Validate per **Build Validation** above - never commit code that doesn't compile warning-free
- Test core functionality on desktop (debug runtime / SDK for anything needing a running game)
- Verify VR compatibility if changes affect rendering
- Update documentation if architectural changes were made

## Special Considerations for Trait/Interface Changes

When modifying trait definitions or function signatures:

1. **Change the trait definition first**
2. **Immediately run `cargo check` to identify ALL affected implementations**
3. **Fix each implementation before proceeding**
4. **Re-run `cargo check` after each fix to ensure progress**
5. **Only commit when compilation is successful**

This pattern prevents leaving the codebase in a broken state and ensures all implementations stay in sync.

## Data Path Management

The project includes a centralized data path management system to handle platform-specific data locations:

### Using `shock2vr::paths::data_root()`

**ALWAYS use `shock2vr::paths::data_root()` instead of hardcoded "Data/" paths.**

```rust
use shock2vr::paths;

// ✅ Correct - uses data_root() helper
let motiondb_path = paths::data_root().join("motiondb.bin");
let error_msg = format!("File not found under {}/res/motions", paths::data_root().display());

// ❌ Incorrect - hardcoded paths
let motiondb_path = "Data/motiondb.bin";
let motiondb_path = "../../Data/motiondb.bin";
```

### How `data_root()` Works

- **Desktop**:
  1. First checks `DARK_ASSET_PATH` environment variable if set
  2. Then searches `["./Data", "../Data", "../../Data", "."]` for sentinel files (`shock2.gam`, `motiondb.bin`, etc.)
  3. Falls back to `"../../Data"` if no sentinel files found
- **Android**: Returns `/mnt/sdcard/shock2quest`

### Environment Variable

Set `DARK_ASSET_PATH` to point to your data directory for multi-repo development:

```bash
export DARK_ASSET_PATH=/path/to/your/shock2/data
cargo run -p dark_query -- entities
```

**Note**: The `engine` crate cannot depend on `shock2vr`, so `engine/src/gl_engine.rs` keeps its hardcoded path.

## Testing

- Make sure, when adding a test that exercises code in a PR, to do a _negative_ test first - it should fail without the necessary change. Then, validate the code change makes it green
- For behavior that needs a running game (level loading, AI, input, gameplay), write an SDK scenario test in `tools/shock2-sdk/test/*.e2e.test.ts` (gated behind `SHOCK2_E2E=1`) - see "Iterating on Visual Features" above

### Run the full e2e suite before landing a change

**Before landing any non-trivial change, run the full SDK e2e suite** (skip only
for trivial / docs / formatting edits):

```bash
cd tools/shock2-sdk && npm run test:e2e
```

CI runs only the fast `npm test` (unit tests); the e2e suite is **opt-in
(`SHOCK2_E2E=1`) and is NOT run by CI**, so a green CI does not mean the game
still loads or runs. `test/missions.e2e.test.ts` launches every mission in
`Data/` and is the safety net for changes to parsing, level loading, entity
instantiation, or serialization - exactly the class of change that can compile
and pass unit tests while breaking every mission at runtime (e.g. a property
parser reading the wrong byte count). If the full suite is too slow to run every
iteration, at minimum run `missions.e2e.test.ts` plus any e2e test covering the
system you touched, and run the full suite once before you consider the change
done.
