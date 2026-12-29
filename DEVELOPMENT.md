# Development

For player controls, see the [Quest player guide](docs/playing.md) or
[desktop runtime guide](runtimes/desktop_runtime/README.md). See the
[development tools guide](tools/README.md) for tool descriptions and examples.

## Source Code Overview

- `shock2quest`
  - `dark` - module that reads dark engine file formats (bin, mis, cal, gam, etc)
  - `engine` - core OpenGL rendering engine
  - `references` - just some output that was useful to refer to (ie, text form of the namemaps)
  - `runtimes`
    - `desktop_runtime` - code for running the desktop version
    - `tool` - a tool for viewing models and experimentation outside of gameplay
    - `oculus_runtime` - runtime for oculus using OpenXR
  - `shock2vr` - core gameplay logic
    - `scripts` - implementation of all the scripts needed for objects
    - `mission` - core logic for running a mission
    - `save_load` - serializing, deserializing game state
    - `creature` - constants and hitboxes for creature definitions

## Releases

See [Publishing releases](.github/RELEASING.md) for signing setup and the manual
release workflow. Users installing an APK should follow [INSTALL.md](INSTALL.md).

## Set up

### 1. Clone Repoo

- `git clone https://github.com/tommybuilds/shock2quest`
- `cd shock2quest`

### 2. Provide data files

shock2quest reads an unmodified **25th Anniversary Remaster** install. Copy these from it:

- `sshock2.kpf` — the base game data.
- the `mods/` folder — the remaster's upgraded models and textures, which the
  VR hands and weapons are built against.
- the `cutscenes/` folder, with its subfolders intact — the game's videos.

Skip `sshock2ee-vault.kpf` (a bonus gallery) and the root `sshock2ee.kpf`
(frontend-only) — nothing reads either, and together they are ~1.5 GB.

Either copy those into the repo, or point the engine at your install.

**Option A — copy into `Data/`**

- Copy the files above into the `shock2quest/Data` folder

**Option B — set `DARK_ASSET_PATH`**

Point the engine at game files that live outside the repo (handy when sharing
one copy of the data across several clones):

```bash
export DARK_ASSET_PATH=/path/to/your/shock2/data
```

**Either way, the data directory must contain a _sentinel_ file** —
`sshock2.kpf`. This is how the engine recognizes a directory as game data.
(`paths.rs` also accepts `shock2.gam`, `res/obj.crf`, `res/mesh.crf` and
`motiondb.bin`, which is how a pre-remaster install is still picked up. That
path is legacy and is missing the upgraded VR art.)

> **Gotcha:** if `DARK_ASSET_PATH` is set but contains no sentinel, it does *not*
> fail. It logs a warning and falls back to searching `./Data`, `../Data`,
> `../../Data`, `.` — which typically surfaces later as a confusing
> `shock2.gam not found`, even though the variable looks correctly set. If you
> hit that, check the sentinels before anything else.

Resolution order lives in `shock2vr/src/paths.rs`.

### 2b. Enable git hooks (recommended)

The repo ships a pre-push hook that runs `cargo fmt --all -- --check` so
unformatted Rust never reaches a PR (it would otherwise fail the CI "Format
Check"). Enable it once per clone:

```bash
git config core.hooksPath .githooks
```

The hook only checks formatting before a push (it does not slow down individual
commits). Bypass in a pinch with `git push --no-verify`.

### 3. Build Locally

#### 3a. Desktop (Windows, OSX)

> **NOTE:** In theory, this should work on Linux as well - just haven' tried.

##### Pre-requisites

- Install [rustup](https://www.rust-lang.org/tools/install). The repository pins
  Rust 1.101.0 in `rust-toolchain.toml`; Cargo automatically uses this version
  locally and in CI. Run `rustup show active-toolchain` from the repository
  to install and verify it.
- (Windows) Install [cmake](https://cmake.org/install/)

##### Running

- `cd runtimes/desktop_runtime`
- `cargo run` (the dev profile is optimized; `--release` builds a second tree)

The desktop, debug, and Quest runtimes stamp their build label and pass it to
`shock2vr` through `GameOptions::build_label`. Git commits and the release
overrides (`SHOCK2QUEST_RELEASE_VERSION` / `SHOCK2QUEST_GIT_SHA`, and
`SHOCK2QUEST_BUILD_CHANNEL`, which names unreleased builds) rebuild the
runtime without invalidating the gameplay library. The shared build-script
helper lives in `build-support/version.rs`; tools and tests use `dev | unknown`
unless they supply a label.

##### Quick Start with Cargo Aliases

Alternatively, use the project's cargo aliases from the root directory:
- `cargo dr` - Run desktop runtime
- `cargo dq entities --help` - Use dark_query CLI tool
- `cargo dv --help` - Use dark_viewer tool

Example:
```bash
cargo run -p desktop_runtime -- --vr --experimental physical_held_items
```

### Unused code and dependencies

Run `cargo check-unused` to reject compiler-detected dead code, unused imports,
and unused variables across the host workspace, including tests, examples and
tools. It uses Clippy as a driver for Rust's compiler lints; Clippy style lints
are disabled. CI runs it on
Linux and macOS. The Android package (`shock2quest`) is built separately by the
Android workflow. This host command uses default features, including FFmpeg.

For unused dependency declarations:

```bash
cargo install cargo-machete --version 0.9.2 --locked
cargo machete
```

CI runs the same pinned version. Review findings before deleting dependencies:
feature-only dependencies can be necessary without imports. The Android
`oboe` dependency is explicitly ignored because it configures the audio
backend's shared C++ runtime.

The compiler cannot identify every unused exported public API, and its results
depend on the target and features compiled. Existing `allow(dead_code)`
attributes also suppress findings. To audit those exceptions without editing
source, run:

```bash
cargo clippy --workspace --exclude shock2quest --all-targets --no-deps -- -A clippy::all --force-warn dead_code
```

Keep exceptions narrow and document why the item is retained. For intentional
unused fields, prefer `expect(dead_code, reason = "...")` so Rust warns when
the exception is no longer needed. Resource owners may need to live until
drop even when never read; binary-format fields and other-platform code also
need review before removal.

### Song explorer

Open `cargo dx ui --select song/engsong.snc` (or select a `.snc` in the
explorer's song family or Archives tab). **Play song** sends the authored start
event; **Stop** cuts off the current WAV immediately. Event buttons queue the
latest event for the next clip boundary. `theme ...` events persist across clip
boundaries until another theme is selected; other events are one-shot. Restart
clears the previous theme and selects the authored start event.

The view lists section WAVs, event branches and normalized branch probabilities.
Green marks the playing section; blue marks the branch the player actually took.
Recent transitions show the requested event, matched/default option and selected
weight. **Audition WAV** stops the song and plays that sample alone. Changing
assets or tabs stops playback.

For native-window capture, `--play-song --screenshot /tmp/song.png
--screenshot-after 1` starts the selected song and captures after one second.
Playback uses the audio device clock; these captures are not fixed-timestep.
The installed-asset regression can be run with
`cargo test -p dark_explorer mounted_songs -- --ignored`.

### Model viewer lighting

In `cargo dx ui`, expand **Lighting** above a model preview to adjust ambient
light, the strength of three fixed spotlights, and their colors. The lights
stay fixed as you orbit; **Reset lighting** restores ambient-only viewing.
The rig uses the game's object-lighting shader and inverse-distance falloff.
Unlit material passes remain independent of those controls.

For repeatable previews, use `--model-ambient 0.08 --model-lights cool` with
`--select obj/eggcl.bin`. The light preset accepts `off`, `warm`, `cool`, `green`,
or `all`; `--screenshot /absolute/path.png` captures the result.

`debug_annelid` also has white, warm, cool and green station lights. Its lamps
and egg/grub highlights respond to **Developer → Lighting**, including object
lighting, ambient/level intensity, brightness, ambient boost and wrap. This
scene supplies synthetic object lights because it has no mission light table;
use a real mission to test cell-based light selection.

### Flashlight beam

Weapon flashlights and the `hand_spotlights` developer override share a 20°
outer half-angle (40° full cone), with a soft hotspot and wider, dimmer spill.
`spotlight_cone`, `spotlight_intensity`, and `spotlight_range` remain live tuning
controls. The last quarter of the range fades smoothly to zero.

Walls, props and characters use the same analytic radial projection profile;
there is no texture-resolution limit or additional texture sample. World
positions and beam math retain high precision on GLES to avoid stepped light
motion and cone bands on Quest. Authored object lights keep their original
cone and inverse-distance falloff.

### Weapon parts and Nightdive animations in `dark_explorer`

Run `cargo dx ui` and select `obj/atek_h.bin` (pistol), `obj/sg_h.bin`
(shotgun), or `obj/ar15_h.bin` (assault rifle). **Parts and joints** and the
Nightdive clip picker appear automatically; no articulation flag is required.
Select `reload`, `shoot`, or `raise`, then play/pause or scrub the frame slider.
Turn off **Whole-weapon motion** to study the mechanical parts in a fixed frame.
This is an asset preview; clip sound, flash, and casing events do not spawn effects.

Each sub-object has a visibility checkbox and **Solo** button. Sliders drive
its authored scalar parameter (Nightdive's one-based `joint1`, `joint2`, etc.;
this number can differ from the zero-based sub-object index). Moving a slider
switches to manual posing. **Rest pose** resets all parameters, **Show all**
restores geometry, and **Frame visible** fits the selected geometry to the camera.
Hidden parents still transform visible children.

Materials can be hidden or isolated too. To inspect just the pistol magazine,
use **Solo** beside `ND-ammo1.psd`: the magazine shares `joint2` with a hand, but
has its own material. For the AR15, use **Solo** beside sub-object
`2: @s02_cli`, driven by `joint3`; its material is shared with the rifle body.
These are preview selections, not exported meshes or physical inventory items.
The optional **Articulation** checkbox overlays moving pivots and attachment
markers; it does not enable the parts controls.

The same initial states are available for reproducible screenshots:

```bash
cargo dx ui --select obj/atek_h.bin --isolate-material ND-ammo1.psd
cargo dx ui --select obj/ar15_h.bin --isolate-joint 2
cargo dx ui --select obj/atek_h.bin --joint 2=-2
cargo dx ui --select obj/ar15_h.bin --weapon-clip reload --advance 0.5 --screenshot /tmp/ar15-reload.png
```

To adjust how the extracted pistol magazine sits in the glove, open **VR Setup
→ Hand grips → Magazines**, or jump directly to it:

```bash
cargo dx ui --grip atek_h_magazine --grip-hand left
cargo dx ui --grip atek_h_magazine --grip-hand right
```

`ar15_h_magazine` opens the rifle magazine. The preview uses the same extracted,
centered mesh as the ammo pouch. First opening prepares automatic grip drafts;
adjust position, rotation and finger curls for each hand, then **Save all edits**.
The overrides are stored in `assets/vr-magazine-grips.json`. Restart gameplay to
load them, and include that resource when deploying to Quest. **Save As** writes
a separate library; copy it to that canonical path to use it in game.

Magazine size follows the source weapon rather than an independent size slider.
The editor previews the weapon scale for the opposite hand. An empty or missing
magazine grip library keeps the existing automatic fit; normal ammo pickups and
the gun's grip are unaffected. If you resize a weapon, review its magazine's
finger curls again.

All hand-grip editors allow **Thumb** values from **−1 to 1**: zero is the open
pose, positive values curl inward, and negative values extend outward past open.
The **Thumbs up** preset uses −0.5 with the other fingers closed. This works for
both hands, primary/support grips, and separate Rest/Trigger pressed poses.
The other fingers remain in 0–1. Save and restart gameplay to load the pose;
the preview and runtime share the same skeletal blend. Auto-fit continues to
search the measured 0–1 finger arcs, leaving thumb extension for manual tuning.

To audit inventory model coverage or batch-fit missing pickup poses (run from
the repository root with the remaster data installed):

```sh
cargo dq inventory-audit --all-missions > /tmp/inventory-audit.json
cargo run -p debug_runtime --example fit_inventory_grips -- \
  --models beaker1,beaker2,beakew1,beakew2 \
  --refit beaker1,beaker2,beakew1,beakew2 --scale 0.55 \
  --output /tmp/refitted-beakers.json
```

The fitter fills only missing poses unless a model is listed in `--refit`. It
reads `assets/vr-grips.json`, uses the production glove rig and `GripSurface`
auto-fit path, and writes a separate output file (it refuses to overwrite one).
Inspect the output before replacing the source library.

### Gameplay music themes

Mission music is driven by `PropAmbientHacked` markers with the `MUSIC` flag.
Entering a marker's radius selects its schema as a theme: `quiet` becomes
`theme quiet`, `restart` becomes `theme restart`, etc. The shared song player
retains that theme after leaving the marker and reapplies it at each WAV
boundary, falling back to the section's default branch when unhandled. A new
song starts fresh; standing inside a marker supplies its theme again after a
level load. Events match complete names, case-insensitively (`quiet` and
`quietlo`, or `begin` and `begin2`, are distinct).

For example, MedSci 1 object 2014 (`music quiet turret1`) selects `quiet`;
2026 selects `restart`, and 2013 selects `end`. These are location triggers,
not automatic reactions to AI alertness or combat. Their musical effects come
from each `.snc` graph: not every song supports every theme. The installed
songs also use `quietlo`, `soft`, `bass`, `windy`, `beet`, `break`, `begin2`,
and `begin3`. An unhandled event follows the default branch, not a guessed
musical equivalent. Horde has no authored spatial theme markers and continues
using each wave song's start theme; rest/preparation stop playback.

The persistence behavior follows the original `sound/ambient.c` →
`SongUtilSetTheme` → `cSongPlayer::SetTheme` / `_DoSegmentCallback` path.
Sample offsets, branch randomness, and themes outside markers are not saved.

### Flatscreen leaning

Hold `Q` / `E` to lean left / right; holding both returns to center. The eye
moves up to two SS2 feet (~61 cm), with 7 degrees of roll, over 150 ms. The
movement collider stays put. A sphere sweep limits eye displacement and roll
against solid geometry, including when crouched. Rendering, weapon placement,
shots and interaction all use the same resolved eye pose. The damage collider
is unchanged. Use mode recenters the view; pause freezes it; free camera ignores
lean. VR keeps tracked head movement and desktop `--vr` Q/E hand controls.

The debug runtime accepts `{"lean": -1.0}` / `0.0` / `1.0` through
`POST /v1/control/input`; `/v1/info` exposes the resulting `player.camera_offset`
and `player.camera_rotation`. Lean is transient and resets on mission load.

Tune **Pause → Developer → Camera & view → Max lean (ft)** live: `flat_lean_distance`
defaults to `2.0`, ranges from `0.0` to `4.0` SS2 feet in `0.1` steps, and takes
effect on the next frame. `1.0` restores the original distance; `0.0` disables
lean including roll. The maximum roll remains 7 degrees. Like other developer
parameters, the value resets when the app restarts. The debug API can set it via
`POST /v1/dev-params` with `{"key":"flat_lean_distance","value":2.0}`.

### Roomscale VR

**Options → Comfort → Roomscale** (`Auto` / `On` / `Off`, saved as
`vr.roomscale` in the user settings file) controls whether physical horizontal
walking moves the player controller in VR. `Auto`, the default, enables it only
when the guardian play area is at least 1.5 m on both sides; stationary and
boundary-less guardians report no bounds and stay stationary. The debug runtime
reports no bounds unless the `roomscale.bounds` input channel is set
(`[width, depth]` metres, or `null`). To test, run
`cargo dbgr --mission debug_ladder --vr`, set `roomscale.bounds` to `[2, 2]` (or
the setting to `On`), and inject incremental head and hand positions with zero
stick input. Strict correction discards blocked travel and
retains the resulting tracking offset on retreat. Independent leaning and head
collision are follow-up work; see [the roomscale project](projects/vr-roomscale.md).

### Debug & developer keys

Player-facing controls are listed in [README.md](README.md#controls). The keys
below are development tools; they are bound in
`runtimes/desktop_runtime/src/input_mapper.rs` (the authoritative list) and, on
the Quest, in `InputAction::quest_touch_click_path` /
`quest_touch_chord_paths` (`shock2vr/src/input/actions.rs`).

Debug bindings take `Alt` (`Option` on macOS) to keep them clear of gameplay keys.

| Key | Action | Notes |
| --- | ------ | ----- |
| `P` | `PathfindingTestCycle` | set start → set goal → show path |
| `Alt+B` | `DebugCycleWeapon` | spawns and wields the next weapon (unlike the number row) |
| `Alt+X` | `EjectClip` | magazine back to the backpack reserve; no Quest button - in VR it is the settings MFD's UNLOAD |
| `B` (or `T`) / `Y` | `CycleAmmo` / `CyclePsiPower` | no Quest binding: a clip is inserted by hand; the amp selector uses its hand's stick |
| - | `SelectPsiPower` | opens the lightweight amp selector in VR world mode; flat and the cyber interface retain the power MFD |
| `Alt+T` | `ClearPsiTeleport` | clears the Quantum Relocation marker for free; also CLEAR MARKER in the shared flat/VR psi MFD |
| `F` | `CycleGunSetting` | switch the wielded gun's fire mode (e.g. NORM / BURST); Quest: the gun hand's *upper* face button |
| `U` | `ReadLastUnreadLog` | on Quest a free hand's *upper* face button resolves to this - see below |
| `M` | `ToggleMap` | flat only |
| `Tab` | `ToggleUseMode` | the cyber interface; Quest: a **short** press of left `Menu` |
| `Space` | `Jump` | the flat key is the held jump channel, not this action; Quest: either *lower* face button |
| `Esc` | `TogglePauseMenu` | Quest: left `Menu` held ~0.5 s, or the interface's MENU button |
| `Alt+S` / `Alt+L` | `QuickSave` / `QuickLoad` | |
| `Alt+R` | `ToggleInputRecording` | Records per-frame input to `<data>/recordings/rec-*.jsonl` (plus a start save) for debug-runtime replay |
| `Alt+G` | `DebugForceChase` | every monster hunts the player, pinned |
| `Alt+C` | `DebugCalmAll` | clears the pin |
| `Alt+V` | `ToggleFreeCamera` | requires the **Free camera** developer option; Quest: right `A`+`B` together |

Every action is also triggerable without a keyboard - over HTTP on the debug
runtime (`POST /v1/input/action`) or through the SDK (`game.input.trigger(...)`).
`GET /v1/input/actions` lists them.

#### The cyber interface carries the use-mode readouts

The bottom-center mouse-look button exits the entire cyber interface in one
click, in flat and VR. It remains available without interface software and
returns any cursor-held item to the backpack. The shared canvas uses the
remaster's `MICELOOK.png` / `ML0.png` / `ML1.png` art; `/v1/ui.readout` exposes
the button as `close_use_mode`.

Frobbing a trainer (stats, tech, weapons, or psi) or replicator opens its panel
inside the cyber interface in both presentations. A held VR MFD keeps the
panel on its screen. Closing the object panel leaves the interface open; the
mouse-look button exits both. The full interface requires installed
cyber-interface software.

The expanded bio (BIOFULL) and ammo (AMMOFULL) readouts along the bottom of the
640x480 interface canvas are part of the interface itself, not the flat HUD -
one emit (`shock2vr/src/hud/readouts.rs`) drawn by the pointer host, so the VR
cyber-interface panel shows the same pair at the same pixels the flat cursor
clicks. Their SETTING / RELOAD / ammo-cycle / psi-selector controls are
hit-tested from that same layout, so the weapon settings and psi power MFDs open
from the readout with the controller ray exactly as they do with the mouse.
`GET /v1/ui` reports everything they draw as `readout_elements` (derived by
replaying the same emit, so it cannot drift) and their controls as `readout`, in
both presentations. Outside use mode flat keeps its compact
BIO/AMMOBACK overlay and VR its forearm panels.

The VR **forearm** panels are not suppressed while the interface is up, so in
VR use mode the same bio and ammo readings appear both on the arms and on the
interface - deliberately left alone for now (issue #1268), unlike flat, which
does drop its compact pair.

#### Left and right weapon readouts

The bottom-right ammo panel carries **LEFT** and **RIGHT** selectors above its
native weapon controls. Both show their hand's loaded rounds, or `PSI` for an
amp; `--` means the hand has no ammo readout and cannot be selected. A cyan
underline marks the weapon whose ammo type, condition, settings, and reload
controls are shown below. Clicking a selector does not equip or fire anything.
The inventory's hand slots still select the same readout.

Selection follows the weapon if it changes hands. Dropping the selected weapon
falls back to the other gun or amp. Switching weapons dismisses the old gun's
settings MFD, while the character MFD remains open. Both presentations use the
same tab and control rectangles; `/v1/ui.readout` exposes `select_left_hand` and
`select_right_hand`, each with its own weapon entity ID. Empty hands are
non-clickable and appear only in `readout_elements`.

#### Character MFD and access cards

The card icon beside the log button opens the collected access-card reader.
It lists the keyring's named access regions; the cards are credentials, not
inventory items. The adjacent **MFD** button opens the character sheet, with
**STATS**, **TECH**, **CMBT**, and **PSI** tabs in the original right-hand panel.
Stats and skills use arrow meters; Tech also shows installed software versions.
Point at a stat, skill, software icon, trait, or psi discipline for its authored
description. The Psi tab browses all five tiers and distinguishes trained powers
using the same icon grid as the amp selector. Character-sheet browsing is
read-only and does not change the amp's selected power or browsed tier.

These controls share their layout in flat and VR. `GET /v1/ui` exposes their
buttons and current contents in `utilities`, including `access_cards`,
`character_stats`, `character_tab_0` through `character_tab_3`, and `psi_tier_N`.

#### Query item information

Select **?** in the cyber interface to arm the inspection cursor, then select
an inventory item or a held-item readout. The left QUERY panel shows its short
name and authored description without using, moving, or consuming the item.
Selection returns the cursor to normal; select **?** again to cancel before
selecting anything. An item already being dragged keeps ownership of the cursor.
The four arrow buttons scroll by line or page, and the top-right X closes the
reader. Unresearched items show the original research-required message until
identified. The preview currently uses the inventory icon, not the original
rotating 3D model.

Flat and VR use the same canvas, selection logic, and text bounds. Debug UI labels
include `inspect`, `query_title`, `query_line_up`, `query_line_down`,
`utility_previous`, `utility_next`, and `utility_close`.

#### Recording a session in the headset

Record real VR play (organic hand motion) to replay on desktop at any
resolution:

1. Pause menu > Developer > Camera & view: turn on **Rec input R-stick** (`input_recording`).
2. Click the right thumbstick to start; a message confirms. Play, then click
   again to stop. Pause first is refused: the pause menu is not saved.
3. `cargo dvr pull-recording` copies the newest recording (`rec-<ms>.jsonl`) and
   the `rec-<ms>.sav` it starts from to `./recordings` (`cargo dvr recordings` lists them).
4. `cd tools/shock2-sdk && npm run build && node scripts/hero-shots.mjs --replay <rec.jsonl> --name <gif>`
   renders it first-person to `screenshots/hero/<gif>.{gif,mp4}`
   (or `POST /v1/replay` on the debug runtime for custom capture).

Replay is approximate (a save omits transient state; some systems are
unseeded), so short clips track best. A replay stops at a level transition.

#### Quest face buttons are per-hand and contextual

The four face buttons are bound raw, by hand and position - lower is left `X` /
right `A`, upper is left `Y` / right `B` (`LeftHandLowerButton` ..
`RightHandUpperButton`). What a press does is resolved per hand against what
that hand holds (`shock2vr/src/hand_buttons.rs`):

| that hand holds | lower (`X`/`A`) | upper (`Y`/`B`) |
| --- | --- | --- |
| nothing, a melee weapon, or any other item | `Jump` | `ReadLastUnreadLog` |
| a gun | `Jump` | tap/release switches that gun's fire mode; hold ~0.5 s drops its loaded clip, with progress on its cuff meter |
| an ammo clip | `Jump` | swap with the next compatible carried ammo type, returning the original clip to the backpack |
| the psi amp | `Jump` | tap swaps current/alternate; hold 0.5 s opens its power carousel |
| GamePig | open / primary game action | tap secondary game action; hold 0.5 s returns to the game list |

The lower button remains jump with a held weapon. GamePig captures only its
holding hand: the thumbstick navigates or plays, X/A opens the closed handheld
or performs the primary action, and Y/B taps the secondary action or holds to
return to the game list. The opening input is consumed. The other hand retains
its normal controls. When the handheld loses input ownership, held buttons and
sticks remain consumed until release and neutral so they cannot leak into world
movement or a jump.
GamePig's shared content canvas fits uniformly inside the physical VR screen;
flatscreen retains the full handheld frame. The settings MFD's UNLOAD and `EjectClip` still return rounds to the backpack;
upper-button holding drops a physical clip instead. `CyclePsiPower` stays on
the psi MFD's stick navigation. Both actions keep their flat keys and HTTP/SDK paths.

Gun taps fire on release, and a completed hold fires once and swallows release.
Changing weapons, entering a panel, pausing, death, or a session interruption
cancels a pending hold. Empty and energy weapons eject nothing. Ammo swaps
preserve the actual clip entities and counts, skip unavailable or unrelated
ammo, and refuse if the outgoing clip cannot fit in the backpack. The other
hand's gun determines compatibility first, then carried guns, then authored
ammo families when no gun is carried.

Mode first: while the cyber interface is up the lower button keeps its close
(rather than jumping) and the upper one the log reader, on both hands whatever
is held, so the interface can always be shut. While the **Free camera**
developer option is on, the right hand's two buttons are the chord and nothing
else - they resolve to nothing at all.

#### The left Menu button: short press jacks in, long press pauses

The Touch has one Menu button to give (the right one is the Quest system UI's),
so it is bound raw (`MenuButton`) and split by how long it is held
(`shock2vr/src/input/menu_hold.rs`):

- **short press** (released under 0.5 s) - toggle the cyber interface, which is
  what the left `X` button used to do. It fires on *release*, so a long press
  never also jacks in on its way past the threshold.
- **long press** (held 0.5 s) - open the pause menu, fired the moment the
  threshold is crossed. The release that follows is swallowed.

While the button is held, the same circular hold readout the cutscene skip uses
fills up head-locked in front of the player, so the pause menu is a visible
promise rather than a surprise. Because the hold is not discoverable on its own,
the cyber interface canvas also carries a **MENU** button (rect `(288, 372,
64x36)`, in the free column between the inventory strip, the MFD slot and the
bottom readouts) that opens the pause menu directly - drawn and hit-tested
through the same readout-control list, so it is there in both presentations
(flat's `Esc` still works too).

#### Amp quick selection

Each amp saves its own current and alternate power. Tap its upper face button
(right B / left Y) to swap them. Hold for half a second to open its lightweight
hologram above the amp; releasing that opening hold leaves it open. Up to three
curved rows show purchased powers in adjacent trained tiers. Empty tiers and
unpurchased powers are hidden. The highlighted power sits forward, and icons
rotate through a fixed focal point as you browse (a 0.25 s eased transition).
Corner C/A badges identify the saved current/alternate powers. Flick the **amp hand's** stick up/down to
change tiers, or left/right to browse trained powers in that tier. That stick
stops driving locomotion while browsing; the other hand remains available.

B/Y or that amp's trigger confirms and closes. Choosing a different power makes
the previous current power the alternate; choosing the same power preserves the
pair. Confirmation consumes the input through release and cannot also cast or
swap. Dropping the amp, death, tracking loss, the cyber interface or pause cancels
browsing. The game keeps running while the lightweight selector is open.

The full psi MFD is still available inside the cyber interface, with its existing
pointer controls and thumbstick navigation. Its readout resolves the target amp's
selection rather than a shared setting.

### Melee swing feedback

VR melee weapons play their authored swing sound when hand-relative weapon
speed crosses the same `melee_free_swing` threshold used for damage (default
2.0 world units/s). Slow movements stay silent; the hand must slow below 70%
of that threshold before another whoosh. Walking with a still hand does not
count. The cue signals a damage-capable swing; contact direction, target motion,
and the per-target damage cooldown still determine whether a hit deals damage.
Wrench, rapier, and shard use their motion schemas; the psi sword falls back
to the shard's whoosh. Flatscreen plays the cue once when a swing is accepted.

### VR laser rapier activation

The remaster rapier is hilt-only while stowed or loose. Grabbing it extends the
blade in 0.45 seconds with a short controller pulse and a quiet positional
`ES_loop` hum. Releasing it retracts the blade in 0.14 seconds and fades/stops
the loop. Ownership comes from the existing hands/holsters; quick redraws
reverse the animation without restarting the hum. The blade must finish
extending before it can damage or play a damage-speed whoosh. Its held collider
grows from the measured hilt bounds with the blade, respecting the authored grip
scale, so a retracted tip cannot block the hand. Flatscreen keeps its authored
blade presentation.

`/v1/info` includes `player.hand_feedback.rapiers` (entity, extension, held,
hum handle); `/v1/audio/loops` reports the live loop. The model's separate
`ND-rapier_b` material animates around measured emitter anchors, leaving the
hilt, grip, and shared cached materials unchanged. Classic meshes without
that separate material retain their original appearance.

The remaster's separate rapier blade is self-lit; the crystal shard has a subtle
0.12 emissive contribution that preserves its texture and room shading. Held
rapiers cast a short-range blue point light and shards cast a softer green/cyan
light (2 world units, about 1 metre). Rapier light intensity follows extension;
release removes the held light. Both VR and flatscreen use the same light path,
with flatscreen positions mapped from the viewmodel into mission space.
`/v1/scene` reports material names/emissivity and current `carried_lights` for
inspection. These lights do not replace the existing weapon flashlights.

The held remaster rapier also loads the hilt's four authored material passes
from its shared `obj/txt16` script. A soft additive blade halo follows the
blade's skinning and extension, with depth testing and no depth writes. This
halo is a local effect using the laser shader, not the remaster's bloom pass.

### VR pipe parries

`cargo dbgr --mission debug_melee --vr --port 0` provides live pipe hybrids and
a rack of melee weapons. Hold a wrench across the incoming pipe: no trigger or
swing-speed threshold is required to block. Held ranged guns also guard, costing
5 condition points per successful block (clamped at zero); zero-condition guns,
psi amps and dropped items cannot guard. Melee parries are free. Gun guards work
without the experimental physical-held-items flag. The first contact wins, so
a pipe that reaches the player before the weapon still damages. Each attack can
connect only once. Guards can intercept the windup of an attack, before the
pipe's authored damage window opens; idle poses cannot parry, and windup still
cannot damage the player.

Under **Pause → Developer → Visualizations → Combat**, enable **Melee contact
volumes** (`melee_volumes`) to show the held weapon in red and the retail
wrist-to-tip pipe spheres: purple during parryable windup, yellow during the
damage window, cyan during recoil, and gray outside the attack. Enable
**Creature hitboxes** (`show_hitboxes`) for green
creature hurtboxes. Both overlays are visible in the headset. Entity detail exposes
`PipeAttack` (`active` damage window, `guardable` parry window, consumption,
recovery and parry count), and the animation
endpoint exposes `recoil`. `/v1/audio/recent` records the resolved metal clang;
player `hand_feedback.haptics.sequence` reports the blocking hand's pulse.

For repeatable tests, discover the hybrid by template/name, set its alertness
to High, step, then send `{"type":"PlayMotion","name":"bh413001"}` to its
`/v1/entities/:id/message` endpoint and step once. `bh413001` is the rising
attack; `bh413004` is a high sweep. This selects the clip while preserving normal
AI, animation flags and collision handling. The SDK regression is
`test/vr-pipe-parry.e2e.test.ts`; it covers both directions, missed guards,
recovery, damage, sound, haptics and ranged-weapon condition costs. Other enemy types and flatscreen retain
their existing melee resolution.

### VR implant sockets

The existing powered implant system has a narrow socket on the pinky side
of each wristband, between its front and back health/psi readouts. A thin bevelled
rim surrounds a recessed bed; a small trapezoidal connector receives the
implant's two prongs fully, leaving only a narrow seam against the body. Native open/locked inventory
art marks an empty socket; the installed implant's solid model seats inside the
rim. A separate strip below the housing shows live charge relative to its
Maintenance-based recharge capacity.
At zero charge, the bonus stops and the retail `bb07` voice cue plays once.
The implant stays installed; recharging restores its bonus without reinsertion.
Release a held implant at the **opposite wristband slot** to install it; squeeze there
with an empty hand to remove the original item. Either wrist accepts the first
implant, then the other locks until it is removed. **Cybernetically Enhanced**
allows both wrists at once. Full,
locked, duplicate-type, unresearched, and unpowered inserts are refused.

Installed implants retain their backpack cells, energy, and script timers, so
the existing inventory controls, recharge stations, saves, and deck transitions
continue to apply. Inserting also requires backpack room; a refused release
keeps the implant in hand until you squeeze again and reports the refusal.
The inventory’s blocked-cell art marks the other slot when capacity is full. Tracked poses are
required for gestures; recovering tracking cannot manufacture a squeeze or
release. Socket placement still needs a seated/standing comfort pass on a headset.

**Developer → Hands & gloves** has separate glove and psi-amp bracelet fit
controls. `glove_band_forward_cm` and `psi_band_forward_cm` move the health/psi
bracelet and implant socket together along the wrist: positive is toward the
fingers, negative toward the elbow. Values are physical centimetres, independent
of the amp's model scale. `glove_band_scale` and `psi_band_scale` uniformly resize
the bracelet assembly around its wrist axis, preserving the readout's aspect
ratio. The visible implant and its insertion/removal target follow the same fit.
These controls apply live in VR gameplay and reset on restart; the glove's ammo
readout retains its cuff mount.

| Fit | Forward cm | Size | Back cm |
| --- | --- | --- | --- |
| Glove default | 0.7 | 0.97 | — |
| Amp behind cord (default) | 5.5 | 0.77 | 0.45 |
| Amp in front of cord (alternative) | 10.5 | 0.85 | 0.0 |

`psi_band_back_cm` recenters the amp bracelet toward the back of the hand
(positive) or palm (negative). This allows a smaller radius to fit both sides
without sinking one readout into the skin. It moves the implant and its target
with the bracelet. Set all three amp values when comparing the presets.

`glove_band_palm_lift_cm` sets the extra palm-side clearance before bracelet
scaling (default 1.2 cm), allowing a snug palm fit without burying the dorsal
readout. The amp's front alternative sits partly on the back of the hand;
the behind-cord default stays on the forearm side of the connector. Check cord
motion and both hands when experimenting with other values.

### Elevator cargo and level persistence

The main five-deck elevator carries loose objects marked `P$ElevAble` from
the departure marker's authored room, including their contained items. Cargo
keeps its offset relative to the elevator marker, falling back to the player's
arrival point when destination geometry obstructs it. It is removed from the
departing deck's snapshot, so revisiting does not duplicate it. This applies
to floor-selector travel; an ordinary bulkhead or debug level warp leaves loose
items on their current deck.

Campaign saves include snapshots of every visited level. Items left elsewhere
remain on that level when revisiting, including after quitting and loading a
save on another deck. Carried inventory travels separately from those snapshots.

### Free-hand Kinetic Redirection

**Developer options → Weapons → Free-hand psi pull**
(`vr_free_hand_psi_pull`, on by default) toggles it. Hold a psi amp in one hand and aim the
empty hand at a loose, pullable item; pull that hand's trigger to bring it to you.
Kinetic Redirection must be trained, but need not be selected on the amp. A valid
cast spends the power's authored psi cost once. Walls and ineligible objects
block the ray; doors and panels keep their ordinary trigger interaction.

Squeeze to catch the arriving item. Preparing the grip does not cancel its
flight, and holding the trigger through the catch cannot use the item. Release
and pull again to use it. Dropping the amp, losing tracking, or entering the cyber
interface cancels the flight and restores the item's gravity. Uncaught items
fall normally; the power never puts them directly into the backpack.

### Campaign difficulty

New Game offers Easy, Normal (the default), Hard, and Impossible. Choose a level,
then Start Game; the choice is fixed for that campaign. Starting another game
creates a fresh character and fresh mission state.

For debug runs, use `cargo dbgr --mission medsci1.mis --difficulty hard`.
The choices are `easy`, `normal` (default), `hard`, and `impossible`; the SDK
accepts the same strings as `GameServer.launch({ mission, difficulty })`.
Difficulty is fixed for a campaign and reported by `/v1/info` as
`player.difficulty`. Saves and deck transitions retain it, including when loading
an existing campaign from a runtime launched with a different choice. The generic
quest-bit API cannot change it. The choice drives authored player pools, trainer
and replicator prices, mission object masks, and Easy ecology and hypo bonuses.

### Player options

**Options** on the main menu, New Game screen, and pause menu uses retail's
`OPTIONS.PCX`, `OPTIONSR.BIN`, and `OPTIONTR.BIN`. Comfort controls occupy the
full-width rows from `OPTIONAR.BIN`. Flat and VR render the same canvas and apply the same comfort preferences.
On desktop, WASD triggers the movement vignette and Left/Right arrows use the
selected turn mode; mouse-look stays direct.

- **Comfort:** movement vignette Off/Low/Medium/High (default Low), separate
  switches for stick movement and smooth turning (both default On), and reset.
  The soft black border fades in over 0.2 seconds and out over 0.4 seconds.
  Physical head movement and snap turns do not activate it. It is hidden while
  paused or using the cyber interface.
- **Reference grid:** Off (default), During movement, or Always; opacity
  15/30/50% (default 30%), and line spacing 0.5/1/2 metres (default 1). A
  holographic cube surrounds the player with floor, walls, and ceiling. Its size
  is adjustable to 8/10/12/16 metres per side (default 10), independently of line
  spacing; resizing keeps the floor at the same height.
  Its lines stay fixed to the physical tracking stage, with a soft clear window
  in the centre of the view for aiming and reading. The cage follows
  artificial locomotion so it remains a stable reference during game motion.
  During movement includes stick travel/smooth turns, elevators, trams, and
  falls. Physical head motion and snap-turn origin corrections do not activate
  it. Passive motion must exceed 0.08 world units/sec for 0.05 seconds to filter
  contact jitter. Entry/release fades last 0.25/0.5 seconds. It is available in
  flatscreen for testing and hidden while paused or using the cyber interface.
- **Controls:** Snap/Smooth turning (default Snap), 30/45/60 degree snap angles
  (default 30), smooth speeds of 45/60/90/120/180 degrees per second (default
  90), and reset. Snap turning requires centering the stick before each turn.
  Entering a scene, resuming, or changing turn settings also requires centering
  before turning. Turns pivot around the tracked head; a turn is rejected if
  shifting the capsule to preserve that pivot would cross geometry. The movement
  and turning sticks keep their existing mapping.
- Audio and Display tabs are disabled until their controls are implemented.

Click or point-and-trigger a value to cycle it. Changes save immediately to
`user-settings.json` in the game data directory, independently of campaign
saves. Failed writes keep the prior values and display an error. **Done**
returns to the screen that opened Options; from pause, the mission stays paused
until **Continue**. Developer mode has its own bottom-left pause entry.

Automated tests can set `SHOCK2_SETTINGS_PATH` to an isolated JSON file; its
parent directory must exist. This keeps test settings out of the user's profile.
The reference grid draws thin cyan lines with derivative antialiasing on one
transparent cube. It shares the comfort-mask shader; only the soft central
opening follows the eye, while the lines remain fixed in tracking space.

### Developer options

**Fixed simulation clock (experimental).** `--experimental fixed_simulation`
on the debug/desktop runtime runs scene updates at 60 Hz while keeping the
solver's existing 1/60-second timestep. Quest benchmark fixtures opt in with
`"fixed_simulation": true`, or use `tools/quest-bench/run.mjs --fixed-simulation`.
The benchmark option also enables CPU/clock diagnostics and rejects clock drift.
For normal Quest play, put `fixed` in `/sdcard/shock2quest/simulation-clock.txt`
and restart; `legacy` or removing the file restores the current frame-driven
behavior. Benchmark fixtures override this file in either direction.
This remains opt-in pending interaction and presentation validation; refresh rate
is unchanged. Physics/world transforms currently render the most recent tick,
without interpolation; tracked eye poses and the pause menu still update each
rendered frame. Expect 60 Hz world/hand motion on faster displays until the
presentation follow-up. Catch-up is limited to eight ticks per rendered frame,
retaining all remaining time; sustained overload can therefore lag real time.


**Quest fixed foveated rendering.** FFR is low by default. Put `off`, `low`,
`medium`, or `high` in `/sdcard/shock2quest/ffr-level.txt` and restart to select
one level. Removing the file restores low. Missing OpenXR/GLES support or
profile setup failure falls back to off for both eyes. `SHOCK2QUEST_FFR`
reports requested and effective levels. Benchmark fixtures override the file
with their `ffr` setting (default `off`). This changes neither refresh rate nor
simulation timing.

**Upgraded terrain textures.** The remaster's wall, floor, and ceiling upgrades
are **on by default** on Quest, desktop, and the debug runtime. Supported
animation, UV effects, and material layers are included. Use
`--experimental no_upgraded_terrain` on desktop/debug for a classic-terrain
comparison; the older `upgraded_terrain` flag remains accepted. An explicit
opt-out wins if both are supplied. Restart to change asset mounts; saves do
not store this setting.

```bash
cargo dbgr --mission medsci1.mis --port 8080 --experimental no_upgraded_terrain
cargo dbgr --mission medsci1.mis --port 8080
```

Run separately with the same camera and stepping sequence; add `--vr` for the
VR presentation. Startup prints `upgraded terrain textures: true/false`.
Quest benchmark fixtures explicitly select classic or upgraded terrain, so
both comparisons remain available in the same APK. See the
[Quest measurements](benchmarks/results/2026-10-09-quest3-many-terrain.md).

Terrain material includes, diffuse redirects, and square/rectangular
`terrain_scale` / `tile_factor` values preserve the authored world tiling while increasing
image detail. Missing art or incomplete/invalid sizing falls back to the
original image **and** its dimensions. Single-pass numbered texture sequences now honor `ani_rate` (milliseconds) and
`ani_mode PINGPONG`, including the Many's eight-frame `OMW` surface. Playback
uses simulation time and turns around without duplicating endpoint frames.
All frames must resolve before replacing the original material. Single passes
also support continuous `SCROLL` and independent U/V offset waves (`SINE` and
`SAWTOOTH`). Only diffuse UVs move; baked lightmaps stay fixed. Ordered terrain layers
can combine scrolling, waves, frame animation, authored blending and color/alpha
modulation (for example the Many's OVM015). The first pass writes depth;
subsequent passes blend over it. All pass textures must resolve. Water,
materials without an ordinary base pass, stepped motion, environment/incidence
effects, and other waveforms retain their original art.
Classic installs are unchanged.

Wet highlights on upgraded Many terrain are **on by default** at strength **1.5**.
Developer → Organic shine → `terrain_wetness` adjusts the strength independently
of the texture upgrade; set it to **0** to disable the highlights live.
This adds a project-owned, light-driven specular highlight to
selected flesh surfaces using their own texture as a provisional mask; it does
not add authored normal maps or reflections. Benchmark fixtures explicitly
select their wetness, so classic and dry upgraded comparisons remain dry.

The main menu's bottom-left build label shows `dev | <commit>` for local builds,
`pr | <commit>` for CI APKs, and `v<version> | <commit>` for release builds. Click it three times to enable
Developer. In VR, point at the label and press/release the trigger three times.
The extra bottom-left Developer button then appears; the pause menu's Developer
entry is enabled too. The build label moves into the Developer menu UI while
developer mode is active. A held press counts only once.

Developer mode survives restarts via the `developer-mode` sentinel in the game
data directory (`/sdcard/shock2quest/developer-mode` on Quest). Choose **Disable
developer mode** on the main-menu Developer screen to remove the sentinel and
hide those entries again. A failed write/removal leaves the current mode intact
and displays an error. This preference is independent of campaign saves.

While a mission is running, **Pause → Developer → Cheats** includes
**Add radiation (+10)**, **Add toxin (+10)**, and **Clear radiation + toxin**.
Repeated clicks add another 10 points, even with protective equipment equipped.
Clear resets both stored exposure levels to zero; environmental hazards can
expose you again after resuming. These cheats work in flatscreen and VR.

**Rain gadgets** drops one French-Epstein device, one auto-repair unit, one
ICE-pick, and each of the nine supported implants around the player. Click it
again for another set, then resume to pick them up. Implants retain their normal
energy and research requirements; the inert RunFast and WormBlend templates are
excluded.

The **Developer** screen (from the main menu, or the pause overlay's Developer
page) hosts the live-tunable parameters registered in
`shock2vr/src/dev_params.rs` - panel distance, pause dim, FOV override, and the
free-camera switches. Values are read every frame, so a change is live on the
next one, and the same registry is exposed over HTTP by the debug runtime
(`GET`/`POST /v1/dev-params`) for headless runs.

**Lighting → Ambient intensity** (`ambient_light_intensity`) scales the
mission's authored world ambient floor and the fixed `0.5` ambient contribution
on object and creature materials. It defaults to `0` (disabled), ranges from
`0` to `3` in `0.05` steps, and resets on app restart. Baked lighting and
authored object lights provide the default illumination; `1` restores ambient. Emissive contributions and runtime spotlights remain independent.
UI, video, and explicitly fullbright world surfaces keep their existing brightness.
Debug galleries supply fixed key and fill lights for models without a custom
lighting rig, so props, creatures, and viewmodels remain visible at zero ambient.
These lights follow **Object lighting**, **Obj light** (`object_light_brightness`), and
**Level light intensity**; scenes with their own lamps retain those lamps.
Gloves, held items, and VR holstered weapons share the
**Held item light floor** (`held_light_floor`, default `0.15`), which stays
active even with ambient disabled. Adjust it under **Developer options → Lighting**
from `0` to `1.5` in `0.05` steps; changes reset on restart.

**Lighting → Level light intensity** (`level_light_intensity`) scales baked
world lightmaps and authored object lights, also from `0` to `3` in `0.05` steps
with default `1`. The ambient floor still applies after this scaling; lower both
controls to darken both baked lighting and the minimum light level. Authored
object contributions receive this multiplier once, in addition to
`object_light_brightness`. Ambient, emissive contributions, and runtime spotlights
remain independent.

Object lighting is enabled by default for props, creatures, held items, and gloves.
**Lighting → Object lighting** (`object_lighting`) can disable it live for
comparison with legacy shading. For example, POST `/v1/dev-params` with
`{"key":"object_lighting","value":0}`; reset the parameter or set it to `1` to
restore authored lighting. It resets to on at app restart. Debug scenes without
world cells retain their existing shading. Quest benchmark fixtures explicitly
override this parameter for their on/off measurements.

**Lighting → Hand spotlights** (`hand_spotlights`, off by default) casts a
spotlight along each VR hand's pointing ray, like a torch in each hand.
`spotlight_intensity`, `spotlight_cone` (outer half-angle in degrees; the
bright core is half of it) and `spotlight_range` tune it live.

Developer parameters use category submenus. **Back** moves up one category;
**Resume** on the pause Developer page returns directly to gameplay. Opening
Pause still starts at the pause root, but choosing Developer restores the last
category and its scroll position. The main-menu Developer screen shares this
navigation for the lifetime of the application, including across mission changes.

**Visualizations** offers **All on / All off** for all overlays or just a
subcategory. Individual switches stay editable; counts show how many are on.
Hands & zones includes gloves, support grips, clip insertion, body inventory,
holsters, and backpack zones. **Body inventory zones** (`vr_body_inventory_zones`)
shows the base spheres for both chest slots (7.5 cm radius) and the ammo pouch
(10 cm). Enable **Glove contact spheres** (`vr_glove_spheres`) alongside it to see
the separate hand volumes: their intersection with a zone marks contact.
Combat includes creature hitboxes
(`show_hitboxes`), held melee contact volumes, and damage numbers. Bulk controls
only change visualization flags, never fit settings or tuning values.

**Visualizations → Show position** (`show_position`) displays the player's
world X/Y/Z coordinates and each hand ray's surface-hit coordinates, rounded to
two decimal places for object placement. White laser beams connect both hands to
their hit spots without holding a trigger, including while holding an item. The
debug rays reach distant walls and floors without extending grab/use range; a miss or
untracked hand reads `no hit`. The display updates live in flat and VR. It defaults
off and participates in All on / All off. VR places the shared readout on an upright
panel with lazy recentering; it is hidden while the cyber interface, pause menu,
or death camera owns the view. Values last until app restart.

**Visualizations → Show height** (`show_height`) shows eye height above the game
floor in metres and feet, plus the actual **Crouched: Yes/No** state. A second
row shows raw tracked eye height above the headset runtime's floor, before
crouch/eye-offset correction; synthetic or lost tracking reads `unavailable`.
Game height uses the grounded pawn's floor anchor and reads `not grounded`
while jumping, falling or climbing. It shares the position readout's flat/VR
presentation and visibility rules, works independently of Show position, and
defaults off. Compare both heights while standing to investigate boundary calibration.

**Visualizations → Physics wireframe** (`debug_physics`) toggles collider,
contact, and joint debug drawing without restarting the mission. It defaults
off and participates in All on / All off. Desktop and debug runtime
`--debug-physics` starts it on; menu and HTTP changes can still turn it off
immediately. Like other live parameters, it lasts until app restart.

**Locked** contains settled tuning, hidden from the ordinary categories but
editable when opened. HTTP access is unchanged. Initially this includes global
glove forward offset and melee drive limits, swing threshold, and model scale.
Declarations use `Category::float(...)` / `Category::bool(...)`, or
`float_locked(...)` / `bool_locked(...)`; locking only changes menu placement.
`GET /v1/dev-params` also reports each parameter's category label and locked flag.

To fit the VR battle belt, adjust **Belt below eyes (m)** (smaller raises it)
and **Belt forward (m)** (default 0.0 m, range −0.5 to +0.5 m; larger brings
it farther out). Both move the belt,
personal card, ammo pouch and grab targets together; thigh holsters retain their
separate controls. **Holster forward (m)** (`vr_holster_forward`) defaults to
−0.16 m and spans −0.5 to +0.5 m in 1 cm steps; negative values move both
thigh holsters and their grab targets rearward. These developer values apply
for the current session.

For persistent tool placement **relative to the belt**, use
`cargo dx ui --belt-mfd` (VR Setup → Belt tool). The editor previews the actual
belt and tricorder, and saves position and rotation to `assets/vr-belt-mfd.json`.
Use `--belt-card` for the legacy card and `assets/vr-belt-card.json`.
The **Player collision capsule** checkbox shows the standing or crouched collision
envelope against the mount. In game, **Developer → Body → Player collision capsule**
(`vr_player_collider`) shows the live collider, including crouching. Its 36.6 cm
radius represents collision clearance, not torso geometry.
Restart the game after saving; include the saved asset in your next Quest deploy.
Hand-held card poses remain in the Hand grips editor (`--grip scipass`).

#### Swimming pools (`debug_rec_pool`, `debug_many_pool`)

These presets load the real `rec1.mis` and `many.mis` terrain and water cells,
without mission objects or room scripts. Switchable baked lights stay on so
the geometry remains visible without light entities. Both are available in
the Developer scene picker and on desktop/debug runtimes:

```bash
cargo dbgr --mission debug_rec_pool --vr
cargo dbgr --mission debug_many_pool --vr
cargo dr --mission debug_rec_pool --vr
```

Omit `--vr` for flatscreen. `debug_rec_pool` starts in the Athletics pool next
to its west rim; `debug_many_pool` starts in deep water facing a sloping exit.
Move with the right stick in the direction you look, including up/down;
hold X/A to rise independently of your gaze. With an empty hand at the solid
rim, squeeze grip and lower the hand to pull yourself up, just like a ladder.
Grabbing alone holds your position; a deliberate pull with your head above
the edge completes the climb onto a clear landing. The Many basin slopes up
to its rim, so you can also swim toward it and walk out with the stick.

Re-launch the preset from Developer to reset. The debug runtime can reset
through `DebugReloadLevel` (`POST /v1/input/action`), which returns to the
preset spawn without restoring campaign entities. Preset spawn positions are
body centers: rec `(12.35, -6.25, -231.1)`, many `(41.3, 9.3, 45)`.
Avoid teleporting closer to the Many rim: its submerged slope can intersect
the standing capsule even when the head appears above water.

Breathing is measured at the player's head, independently of swimming at the
body. Air capacity is **60 + 10 × effective Endurance seconds** (70 s at END 1,
120 s at END 6), in both presentations. At 30 seconds remaining, a status
message and beep warn of low air. There is no persistent oxygen meter.
Exhaustion costs 3 HP every 3 seconds, with
the normal hurt sound and hit feedback. Surfacing refills air at 5× real time.
Remaining air and the damage interval survive saves and level transitions.

Water feedback uses the shipped wading, surface-swim, underwater-stroke,
diving, surfacing, splash and underwater-ambience sounds. Movement sounds are
paced by actual movement; idle floating is quiet apart from the underwater
loop. A faint blue-green peripheral tint and small rising bubbles identify
head immersion without moving the camera. The shared renderer applies the
tint behind the HUD. `/v1/ui` exposes `water` (immersion, remaining/capacity
seconds, tint) for deterministic checks. This does not change buoyancy.

#### Research lab (`debug_research`)

Open `debug_research` in the Developer scene picker, or run:

```bash
cargo dbgr --mission debug_research
cargo dbgr --mission debug_research --vr
```

The quiet lab starts with Research 6 and maxed character stats. Six labeled
specimens range from the quick hybrid organ to Anti-Annelid toxin, monkey brain,
arachnid organ, rumbler organ, and crystal shard. The opposite bench
stocks five doses of each of the 19 retail chemicals, labeled by name and symbol.

Pick up a specimen and use it to begin research: double-click it in the flat
inventory, or pull the trigger while holding it in VR. Use the chemical named
by the Research panel when progress pauses. Research uses the authored times,
requirements and reports; completion and chemical requests play their retail
announcements. Reload level (`DebugReloadLevel`) resets projects, held/carried
items and every supply station, so a completed specimen can be tried again.

Research progress and reports persist in normal campaign saves. Completing an
organ's research applies the gamesys damage bonus against enemies linked to that
organ, including limb hits. Toxin-A must be researched before an environmental
regulator will accept it.

#### Casino slot machine (`debug_slot`)

`cargo dbgr --mission debug_slot` (or add `--vr`) starts beside an ordinary
retail Slot Machine with 20 nanites. Use it to gamble: each press costs 2,
then immediately reports a loss, a 4-nanite win, or a 400-nanite jackpot with
the retail message and sound. There is no reel animation or separate panel.
Reload level (`DebugReloadLevel`) resets the fixture and bankroll.

This is the same script used by the seven casino machines in `rec3.mis`
and the machine in `ops2.mis`.
It is separate from the PDA slot minigame. Outcomes use retail's roll
thresholds (0.001 jackpot, through 0.98 loss, otherwise win); the fixture
does not force outcomes. Insufficient funds produces the cost message and
does not play or pay out.

#### Material effects gallery (`debug_nd_materials`)

Run `cargo dr --mission debug_nd_materials --vr` for a walkable gallery of
metal sparks, plasticrete dust/chips, glass shards, blood, goo, and electrical
arcs/glow. Effects repeat automatically; metal and plasticrete decal samples
sit below their stations. Omit `--vr` for flatscreen, or use `cargo dbgr` for
headless capture. These are preview effects using installed remaster art;
campaign impacts and extra material passes are separate work.




#### Height calibration (`debug_calibration`)

Open **Developer → Scenes → debug_calibration** on Quest. It requests room
passthrough and places a passive pipe hybrid two metres ahead, frozen in its
authored standing pose at normal game scale. Its lowest posed mesh point and
the ruler's zero sit on an invisible collision floor at Y=0. The ruler has
10 cm ticks and a six-foot **top-of-head** marker; six-foot stature is not
six-foot eye height. The hybrid's measured posed mesh height appears beside
the ruler and in the `SHOCK2QUEST_CALIBRATION` log record.

Enable **Developer → Visualizations → Show height** to compare the game eye
height, tracked eye height and crouch state. Check the virtual soles/ruler zero
against your real floor, then compare the hybrid's eyes with your own. Repeat
after resetting your boundary to distinguish a floor offset from world scale.
The scene does not recalibrate tracking.

**Developer → Camera → World scale** (`world_scale`, default `1.0`) changes
the physical size of the world. Try `0.82` for a remaster hybrid near six feet
tall. Gloves, held items, body equipment and the metre ruler retain their
physical size. This is a session-only developer setting, not a claim about
the hybrid's intended height.

Resume play while standing to apply a change; no level reload is needed.
Expansion waits until the player has sufficient clearance and is grounded.
Level geometry and its physics coordinates stay unchanged. Saves keep their
original position convention and can be loaded at another scale.

Without passthrough support the background is black. For synthetic captures:
`cargo dbgr --mission debug_calibration --vr` (omit `--vr` for flatscreen).
The debug runtime starts with desktop mouse-look even in VR mode. Send
`{"head.rotation": [0, 0, 0, 1]}` to `/v1/control/input` for a neutral headset
pose facing the hybrid; a real headset supplies that pose itself.

#### Glove fit check (`debug_gloves`)

Open `debug_gloves` from the Developer scene list. On Quest it requests room
passthrough behind the controller-driven gloves. Desktop/debug use a black
background and synthetic hand input (`cargo dbgr --mission debug_gloves --vr`).
The old pose gallery is replaced by the production glove mesh and analog curls;
`debug_hand_poses` remains available for authored-pose inspection.

Hold Menu to open Pause, then Developer, to adjust these live parameters:

| Label | HTTP key | Meaning |
| --- | --- | --- |
| Glove forward cm | `glove_forward_cm` | Default `−15`; applies globally to VR menus and gameplay. Negative pulls back, positive moves along hand-local -Z. Range ±20 cm, steps of 0.5 cm. |
| Glove side cm | `glove_side_cm` | Default `0`; mirrored controller-local X (positive: right for right hand, left for left). ±10 cm in 0.5 cm steps. |
| Glove up cm | `glove_up_cm` | Default `0`; controller-local +Y, rotating with your hand. ±10 cm in 0.5 cm steps. |
| Glove size | `glove_fit_size` | Default `1`; scales the mesh about its hand origin, from 0.5–1.5. |
| Fit gloves | `glove_fit_visible` | Hide/show the gloves to compare your real hand silhouette. |
| Hand pose | `glove_fit_grip_pose` | Quest only: choose **Aim** (default, current gameplay reference) or **Grip** (experimental holding reference). HTTP stores Aim as `0`, Grip as `1`. |
| Fit passthrough | `glove_fit_passthrough` | Quest only: toggle room/black background. Default on. |

Forward applies to the shared VR hand frame everywhere: gloves, wrist UI, held
items and interaction origins move together. Normal flatscreen gameplay is
unchanged; the flat fit scene uses the same calibration as VR for comparison.
The other six controls apply only to this scene, including its pause-menu
gloves. All controls remain set across scene changes and reset to their defaults
on app restart. Keep controllers in hand: passthrough shows your real
hands, but this experiment does **not** implement optical hand tracking. First
compare aim/grip with offset `0` and size `1`; then adjust one parameter at a
time while holding still and looking at the wrist, palm and fingertips from
several angles. Record pose mode, offset and size together. Grip and aim differ
in rotation as well as position, so translation alone may not align every pose.

Passthrough is optional: unsupported devices or creation failures retain a
black background and emit `SHOCK2QUEST_PASSTHROUGH` diagnostics. Toggle it off
and on to retry creation. Leaving the scene releases its passthrough objects.
Local screenshots verify geometry and tuning, **not** real-hand registration;
physical fit requires a wearer, and compositor/session recovery requires device checks.

Quest 3 device checks confirmed stereo room passthrough and a successful
suspend/return cycle. Repeated Home/reopen cycles can also stall at XR `IDLE`
with loading dots; the same failure reproduces in `debug_minimal` without
passthrough running. A fresh app launch recovers. Physical glove alignment
was checked by a wearer: aim reference with forward **−15 cm** aligned well
with palms facing each other, but gloves sat slightly below real hands with
palms down. At the wearer’s request, −15 cm is now the global forward default;
further orientation-dependent refinement remains open. Use the side
and up controls to test the remaining error, keeping forward and size fixed;
if the wrist aligns but the fingertips diverge, investigate rotation or size.
Menu gloves use the same calibrated hand input as gameplay. Side/up/size
previews only change the fit-scene mesh; beam, hit dot and click targeting
continue to share one pointer pass.

`dark::SCALE_FACTOR` stays constant. It scales loaded geometry, motion and
physics data, and feeds `METERS_PER_WORLD_UNIT`; changing it live would mix old
and new units. Geometry divided by this factor and meters-per-unit multiplied
by it cancel: it is an internal unit convention, not a physical-size slider.
Glove size is deliberately an independent fit experiment and
does not change the world, stereo separation, tracking conversion or saved grips.

#### Psi amp fit check (`debug_psi_fit`)

Open **Developer → Scenes → debug_psi_fit** on Quest. Like the glove fit
scene, it shows your room through passthrough, with the amp's authored hand
model on each controller. There are no enemies or casting interactions;
the previews stay attached without squeezing. Hold Menu, then open
**Developer → Hands & gloves** to tune:

| Label | HTTP key | Meaning |
| --- | --- | --- |
| Psi amp forward cm | `psi_amp_forward_cm` | Offset from the current placement; positive moves forward along hand-local -Z, negative pulls back. Default 2, ±20 cm, 0.5 cm steps. |
| Psi amp up cm | `psi_amp_up_cm` | Offset along hand-local +Y, rotating with the controller. Default 0, ±20 cm, 0.5 cm steps. |
| Psi amp scale | `psi_amp_scale` | Uniform size about the hand origin. Default 0.40, range 0.25–2, 0.01 steps. |
| Psi amp left roll deg | `psi_amp_left_roll_deg` | Left-hand rotation about local forward (−Z), around the hand origin. Default +90°, range −180° to 180°, 5° steps. |
| Psi amp right roll deg | `psi_amp_right_roll_deg` | Right-hand rotation about local forward (−Z), around the hand origin. Default −90°, range −180° to 180°, 5° steps. |
| Psi amp left yaw deg | `psi_amp_left_yaw_deg` | Left-hand rotation about local up (+Y), after roll. Default 0°, range −180° to 180°, 5° steps. |
| Psi amp right yaw deg | `psi_amp_right_yaw_deg` | Right-hand rotation about local up (+Y), after roll. Default 0°, range −180° to 180°, 5° steps. |

These seven controls also apply to the held amp in normal VR gameplay, without
re-equipping. They reset on app restart; record your preferred values before
quitting. Defaults use the tuned 0.40 scale and +2 cm forward, with +90° left /
−90° right roll and zero yaw as the starting grip alignment. Forward/up offsets
stay on the controller axes. Scale includes the amp's authored hand mesh; it is visual
tuning and does not resize collision geometry.
Normal flatscreen viewmodels and dropped amps are unaffected.

**Hands & gloves → Fit experiment → Fit passthrough** switches between the
room and a black background. The amp scene always uses gameplay's aim pose;
the glove scene's grip-pose and size previews do not apply here. Global glove
forward calibration still applies, matching gameplay. Compare both hands at
several orientations and tune position separately from size. Physical alignment
needs an in-headset check.

For synthetic desktop captures: `cargo dbgr --mission debug_psi_fit --vr`.
Desktop/debug show black behind the models. The scene is also visible in flat
debug presentation, using the same hand transforms.

#### Testing VR weapon handling at different stats

Open `debug_weapons` from the Developer scene list and pick up a gun from the
bench. Hold the left Menu button to pause, then open **Developer**. The
**Gun STR ovrd** and **Gun AGI ovrd** rows override Strength and Agility for
physical gun handling: `0` follows your character, and `1`–`6` selects a test
level. Use the row arrows, return to the game, and repeat while holding the
same weapon. Decrease both back to `0` to restore character-driven handling.

The pen starts with maxed character stats, so try STR `1`, `3`, `6` with AGI
`1` first; compare one hand with the fore-end supported. Then hold STR at `3`
and vary AGI `1`, `3`, `6`. Strength reduces recoil and downward muzzle weight;
Agility reduces angular recoil (the extra one-handed pitch remains at AGI 6).
These knobs do not change weapon skill, shot spread, inventory capacity,
movement, or your saved character sheet. They remain active across scene/load
changes in the running process and reset on app restart. Hand-motion inertia
is not implemented yet.

**Back scale**, **Pitch scale**, and **Yaw scale** independently
multiply new recoil impulses on each axis, for both one-handed and supported
shots. Each ranges from `0` to `3`, defaults to `1`, and uses `0.1` steps. `0`
disables new recoil on that axis; existing recoil settles normally. Authored
travel limits and recovery rates still apply, so high gains can reach the caps.
These scales do not change downward weight or restore pitch/yaw suppressed by
Agility or Still Hand. For a first balance experiment, try back `0.3`, pitch `1.5`,
yaw `1`, with STR `1` and AGI `1`; these are test values, not new defaults.
**1-hand scale** multiplies only the extra one-handed recoil after Strength:
`0` removes that penalty, `1` keeps the current amount, and up to `3` increases
it. The axis gains still apply to both baseline and extra recoil; supported
shots retain baseline recoil regardless of this setting. Downward weight is
separate. Return all four scales to `1` to restore the profiles.

**Flat scale** is the flatscreen equivalent, and the only recoil row that is
flat-*specific*: the same spring drives the first-person viewmodel, which
kicks back along its own barrel and pitches its muzzle up before settling. It
ranges from `0.25` to `5` in `0.25` steps (default `1`) and rescales the kick
together with its travel caps, so the knob keeps biting at the top of its
range. Flat holds the gun in both hands, so the one-hand penalty never applies
there; **Back/Pitch/Yaw scale**, Strength and Agility still do, underneath.
The flat kick is presentation only - the camera and the crosshair the shot
actually follows never move - so it cannot change your accuracy. Note that at
AGI `6` the authored angular kick is zero (as in the original), leaving only
kickback: drop **Gun AGI ovrd** to `1` to see muzzle rise at all.

**Flat aim follow** (`flat_recoil_aim`, 0-1, step 0.1, default 1) decides how
much of that kick the *shot* rides. VR shots leave along the physically
displaced muzzle, which is why firing faster than the spring recovers walks
your aim up; flat reproduces that by bending the crosshair fire ray by the
viewmodel's own kick. `0` restores purely cosmetic recoil (the shot always
leaves along the crosshair). A settled gun fires exactly on the crosshair at
every setting, so the reticle only ever lies while the gun is visibly
displaced - and the camera never moves. This is a **balance-affecting** knob,
unlike **Flat scale**: it stacks on top of the existing weapon-skill spread.

Quest enables physical held guns, downward gun weight, and particles by default.
Desktop/debug VR testing needs
`--vr --experimental physical_held_items,physical_gun_weight`. Automated tests
can set the same knobs through `game.devParams.set("gun_strength_override", 3)`
and `game.devParams.set("gun_agility_override", 1)`; `reset(key)` restores `0`.

Physical VR weapons recover if an obstruction keeps their grip more than
0.5 metres from its target for 150 ms. Recovery waits for valid head/controller
tracking, a held grip, a clear chest-to-grip corridor, and clearance for the
entire weapon at its intended orientation. A blocked destination stays blocked;
bring the controller back into clear space. The same weapon returns immediately,
with a subtle 180 ms cyan particle trail and no teleport-derived melee strike.
The deterministic regression uses the button post in `debug_interactions`:
`tools/shock2-sdk/test/physical-held-recovery.e2e.test.ts` snags a rifle, walks
past the post, and checks recovery and retained weapon state.

**Player flight** (`player_flight`, off by default) enables debug ascent/descent
on the turn stick's vertical axis: right stick in VR, left-stick channel in
flatscreen (`↑` / `↓` on desktop). It moves the player through normal physics;
fall damage still applies. Normal play ignores that axis. Enable it in the
Camera developer parameters or via `POST /v1/dev-params` with
`{"key":"player_flight","value":1}`.

**Free camera** detaches the view from the player: the camera stays where it
was while the pawn stands still, so you can watch the simulation from outside
without perturbing it. Nothing in the simulation follows it - AI keeps reading
the player's body position - and by default neither does culling, so flying out
shows exactly what the *player's* viewpoint decided to draw. Turn on **Cull
from cam** when you would rather just look at things. The developer option is
the gate: while it is off the `Alt+V` / `A`+`B` toggle does nothing, and turning
it off while detached re-attaches the camera.

Flying uses the ordinary locomotion controls, so they are the ones your hands
already know - and while the camera has them, the player stands still rather
than sleepwalking off:

| Control | Desktop | Effect |
| ------- | ------- | ------ |
| Left thumbstick (VR) | `W` `A` `S` `D` | fly along the view / strafe |
| Right thumbstick x (VR) | `←` `→` | turn |
| Right thumbstick y (VR) | `↑` `↓` | rise / fall |
| Head / mouse | mouse | aim (the camera is a freeze-frame of the eye, so looking works as it always does) |
| — | `Shift` | double speed |

Flat debug input keeps right-stick movement and left-stick turn/rise/fall.
Detached camera flight does not require `player_flight`.

The camera noclips - flying through a wall to look at the far side is the tool
working, not a bug. **Cam speed** sets the pace in the player's own speed
units - the default *is* the player's walk speed. Those are pre-scale SS2
units, not world units per second (the default 25 travels 10 world units a
second), because the camera divides by `dark::SCALE_FACTOR` exactly as
locomotion does.

Headlessly, `GET /v1/camera` reports whether the camera is detached and the
pose it is rendering from, so a test can check what the camera did without
reading pixels - see `tools/shock2-sdk/test/free-camera.e2e.test.ts`.

**Hacker VR body** (`vr_debug_body`, off by default) adds a `player.bin`
avatar, including its head, while the free camera is detached in VR. The original
hands are removed; two-bone arm IK reaches the visible glove cuffs. The abdomen
and cosmetic backpack follow the same belt centre and smoothed heading as the
holsters. Existing belt/holster developer
fit controls still apply. Reattaching the camera hides the body immediately.

Try `cargo dbgr --mission debug_weapons --vr --port 8080`, then:

```bash
curl -X POST localhost:8080/v1/dev-params -d '{"key":"vr_debug_body","value":1}'
curl -X POST localhost:8080/v1/camera -d '{"position":[-5.5,3.4,-2.5],"look_at":[0,1.8,0]}'
curl -X POST localhost:8080/v1/step -d '{"frames":5}'
```

This is a spectator fit prototype: fixed standing legs, approximate body size,
no feet IK or walking animation, and no forearm twist tracking. Unreachable
controllers leave a wrist gap instead of stretching the arms. Tracking loss
relaxes the affected arm. It has no collision or saved state. Validate seated,
crouched and standing proportions on a headset before considering first-person use.

#### Throw tuning

**Developer → Weapons → Throwing** contains the live, unlocked throw controls.
They appear in both the main-menu and pause Developer pages introduced in #1541,
and are also available through `game.devParams.set(key, value)` or
`POST /v1/dev-params`. Values reset on app restart; Reset restores each default.
Launch settings apply on the next release, smoothing on the next motion sample,
and damage settings at impact. Damage window is selected when releasing.

| Key | Default | Controls |
| --- | --- | --- |
| `throw_speed_scale` | 1 | Overall hand-speed gain, before the speed cap |
| `throw_spin_scale` | 1 | Overall angular-speed gain, before the spin cap |
| `throw_max_speed` | 12 | Maximum hand-derived speed in world units/s; player motion is added afterward |
| `throw_max_spin` | 25 | Maximum spin in radians/s |
| `throw_smoothing_ms` | 50 | Recent motion averaging window; 0 uses the latest sample |
| `throw_strength_override` | 0 | 0 follows the character sheet; 1–6 tests Strength without changing saved stats |
| `throw_strength_bonus` | 0.25 | Extra speed at Strength 6, interpolated from no bonus at Strength 1 |
| `throw_weight_exponent` | 0.25 | Slowdown for objects heavier than the reference mug; 0 removes it |
| `throw_strength_weight_relief` | 0.5 | Fraction of heavy-object slowdown removed at Strength 6 |
| `throw_min_speed` | 1.5 | Minimum hand speed in world units/s to arm impact damage |
| `throw_impact_min_speed` | 2 | Minimum closing speed for damage |
| `throw_damage_speed` | 6 | Reference-mug closing speed that reaches its damage cap |
| `throw_organic_cap` | 2 | Whole HP per flesh-target hit, adjustable from 0 to 2 |
| `throw_inorganic_cap` | 1 | Whole HP per other-material hit, adjustable from 0 to 1 |
| `throw_damage_window` | 5 | Seconds after release during which the first contact can damage |

Start with speed/spin scale and smoothing to tune release feel, then compare
Strength 1 and 6 with the same object. The mug uses authored mass 30 as the
reference weight; these are Dark units, not kilograms. First contact spends a
throw even against scenery. Tracking validity, teleport rejection, and the
one-impact rule stay fixed.

#### 3b. Oculus Quest 2

##### Pre-requisites

- Install Android SDK

  - Mac:
    - Install Java 8: https://stackoverflow.com/a/46405092
    - Install Android SDK: https://guides.codepath.com/android/installing-android-sdk-tools
    - Install tools
      - `sdkmanager "build-tools;33.0.0"`
      - `sdkmanager "platform-tools" "platforms;android-26"`
      - `sdkmanager "ndk;24.0.8215888"`
      - `sdkmanager --update`
    - Install cargo-apk: `cargo install cargo-apk`
    - Add android target: `rustup target add aarch64-linux-android`
    - Install adb: `brew install android-platform-tools`

- Create a `develop.keystore` for signing release APKs. Keep it **outside** the
  repo - it is gitignored, so a copy inside one clone is invisible to every other
  clone and worktree:
  ```sh
  mkdir -p ~/.shock2quest
  keytool -genkey -v -keystore ~/.shock2quest/develop.keystore \
    -alias com_tommybuilds_shock2quest -keyalg RSA -keysize 2048 -validity 10000
  ```
  - The password must match `keystore_password` in
    `runtimes/oculus_runtime/Cargo.toml`.
  - `set_up_android_sdk.sh` symlinks it into whichever checkout you source it
    from, so each new clone or worktree picks it up with no extra step. Set
    `SHOCK2QUEST_KEYSTORE` to keep it somewhere else.
- Make sure [Developer Mode is enabled on your Quest device](https://www.reddit.com/r/OculusQuest/comments/17sa8n6/tutorial_quest_3_developer_mode_4_easy_steps/)
- Make sure `adb` is installed and working. With Oculus connected, run `adb devices` and verify your headset shows up
- Tweak `runtimes/oculus_runtime/set_up_android_sdk.sh` to match your paths
- Before running for the first time, copy your Remaster KPF archives, mods, and
  cutscenes to the headset. Follow [Copy your game files](INSTALL.md#copy-your-game-files)
  for macOS/Linux and Windows commands.
  The runtime switches to the remaster as soon as `sshock2.kpf` is present, and
  does not mount the legacy `.crf` archives at all in that mode — so pushing
  these over an older install is safe and needs no cleanup first.

##### Running

- `cd runtimes/oculus_runtime`
- `source ./set_up_android_sdk.sh`
- `cargo apk run --release`

Or use the host-side Quest tool, which sources the setup script for you:

```sh
cargo dvr                         # live device dashboard
cargo dvr mission set medsci1.mis  # startup override on the headset
cargo dvr mission unset           # return to main menu on next launch
cargo dvr build                   # release APK, no headset required
cargo dvr run                     # release build, install and launch
cargo dvr deploy                  # release build and install only
cargo dvr pr 1234                 # install and launch PR #1234's CI APK (needs gh)
cargo dvr assets copy             # copy retail assets from DARK_ASSET_PATH
cargo dvr assets recopy           # replace retail assets; preserves saves/settings
cargo dvr features                # opt-in switch files: values, defaults, device state
cargo dvr features set multiview on  # validated; applies on next launch (unset: default)
```

See [dark_vr_tool](tools/dark_vr_tool/README.md) for device selection, filesystem
access, debug-port configuration, and the `ss2vr` shell alias.

`pr` installs the APK CI attached to the PR's head commit. CI APKs are signed
with a dedicated dev key and, like local builds, versioned 0.0.0, below every
release. A local build signed with the same key is replaced in place; one with
another key, or a release, is uninstalled first (`--no-uninstall` refuses
instead). Saves survive either way (see [vr-device-loop](.claude/skills/vr-device-loop/SKILL.md#install-a-prs-ci-build)).

##### Saved games

The pause menu's **Save Game** opens 12 manual slots, quicksave, and a disabled
reserved autosave row, fitting all 14 rows without scrolling. Select a row, then
**Save**; selecting an occupied slot overwrites it.
Labels use the localized map name and elapsed campaign time (`H:MM:SS`). Paused
and loading time do not count. **Load Game** keeps the same slot positions, disables empty rows, and lists extra
imported saves after the fixed slots; **Done**
returns to the paused game, including after a failed load. Names are automatic.

Menu loads and quickload show the animated loading screen while a worker reads
the save and parses its mission. The current game stays frozen until loading
succeeds; failures return to the same picker or game. The final GPU build still
runs on the main thread. Debug API loads remain synchronous; use
`--defer-transitions` to inspect menu loading screens in the debug runtime.

Each `.sav` contains its own menu metadata; there is no separate index.
Writes replace the selected slot only after the temporary file is complete.
`SHOCK2QUEST_SAVE`, `SHOCK2QUEST_LOAD`, and `SHOCK2QUEST_LOAD_COMPLETE` log the
actual file paths and successful operations.

Quest saves live in `/sdcard/shock2quest/saves/`, beside the retail assets and
under the same storage permission, so uninstalling, replacing a build or
clearing app data keeps them. Logcat records the actual path as
`SHOCK2QUEST_SAVE_DIRECTORY path=...`. Releases v0.0.3 and v0.0.4 kept saves in
Android's app-private files directory. At startup the game moves those `.sav`
files over one at a time, logging `SHOCK2QUEST_SAVE_MIGRATED from=... to=...`.
It never overwrites a shared save: a clashing name (e.g. an older `slot01.sav`
from v0.0.2) lands as `slot01-legacy.sav`, listed with the imported saves. A
failure (`SHOCK2QUEST_SAVE_MIGRATION_FAILED`) leaves the rest in place for the
next launch. Uninstalling one of those builds before a shared-storage build has
run still deletes its saves. Desktop saves remain in `<data_root>/saves/`.

##### Save format and build provenance

Each save's leading `metadata` object records `format_version` and a `writer`
with the build version (`dev` or release version), full Git commit, and tracked
working-tree `dirty` status. Missing Git information is `null`; untracked local
files are excluded from dirty status. All runtimes use the same build stamp.
Release CI supplies `SHOCK2QUEST_RELEASE_VERSION` and `SHOCK2QUEST_GIT_SHA`;
local builds derive the commit and dirty status from Git.

`SAVE_FORMAT_VERSION` in `shock2vr/src/save_load/save_data.rs` is the compatibility
boundary, independent of release versions and commits. Increment it when a
persisted shape or meaning requires an upgrade. The loader currently accepts
only format 1; other explicit versions fail before replacing the live game.
Unversioned saves load best-effort with a warning, without a compatibility
guarantee. There are no migrations yet. A successful load never rewrites its
source file; saving again records the current writer and format.

Build-stamp verification: `python3 -m unittest discover -s build-support -p 'test_*.py'`.

##### Launcher icon

`runtimes/oculus_runtime/res/mipmap/icon.png` is a neutral placeholder, on
purpose: the obvious icon is SHODAN, and that art belongs to the game's
rightsholders, so it is not committed here. Anyone who owns the game can swap in
the 25th Anniversary portrait locally — it is a 1024x1024 BC7 texture with no
logo or watermark, which is what makes it read at launcher-tile size. Run it
from the repo root, with `DARK_ASSET_PATH` pointing at your install:

```sh
pip install texture2ddecoder pillow
python3 - <<'EOF'
import zipfile, os, texture2ddecoder
from PIL import Image
kpf = os.path.join(os.environ["DARK_ASSET_PATH"], "mods/sshock2ee.kpf")
dds = zipfile.ZipFile(kpf).read("obj/txt16/ND-shodan.dds")
W = H = 1024                                  # DX10 header is 20 bytes past the 128-byte DDS header
px = texture2ddecoder.decode_bc7(dds[148:148 + W * H], W, H)
im = Image.frombytes("RGBA", (W, H), px, "raw", "BGRA").convert("RGB")
m = int(W * 0.05)                             # trim the framing so the face fills the tile
im.crop((m, m, W - m, H - m)).resize((512, 512), Image.LANCZOS).save(
    "runtimes/oculus_runtime/res/mipmap/icon.png", optimize=True)
EOF
```

That leaves `res/mipmap/icon.png` modified in your working tree — keep it local,
don't commit it.

##### Wireless deploy & logs (no cable)

Everything in the Quest loop (`cargo apk run`, `adb install`, `adb logcat`) goes
through adb, so it all works over Wi-Fi once adb is connected wirelessly. Once per
headset boot, with the cable plugged in:

```sh
cargo dvr wifi         # adb tcpip 5555 + adb connect <headset IP>:5555
```

Then unplug. `adb devices` lists `192.168.1.42:5555` (your headset's IP) and
`cargo apk run --release` installs + launches over the air; `adb logcat` streams
logs wirelessly.

- `cargo dvr` recognizes USB and Wi-Fi transports for the same headset and prefers
  USB. For raw ADB/cargo-apk, target one with `adb -s 192.168.1.42:5555 ...` or
  `export ANDROID_SERIAL=192.168.1.42:5555`.
- A reboot (and sometimes sleep / a Wi-Fi drop) resets tcpip mode — reconnect the
  cable and repeat. For a fully cable-free flow, use the headset's Wireless
  Debugging (Settings → System → Developer) with `adb pair` once and
  `adb connect` per session, or let Meta Quest Developer Hub manage the
  connection (it auto-reconnects and can keep the headset awake).
- APK push is slower over Wi-Fi than USB; fine for the normal iterate loop.

### AI hearing and distractions

AI hearing receives player gunshots, player footsteps/landings, and qualifying
player-caused material impacts (held weapons, released props, and player-fired
projectiles). Creature footsteps, voices, and enemy projectile impacts play
normally without generating investigation cues. Audible playback and AI hearing
are separate; music, narration, ambient audio, and other schema sounds do not
alert enemies merely because they play.

| Noise | Base range (world units), before listener acuity and cover |
| --- | --- |
| Gunshot | 20 |
| Material impact | 8 |
| Walking | 6 at Agility 1, falling linearly to 3 at Agility 6 |
| Crouching | Half the walking range |
| Landing | 1.5 times the walking/crouching range |

These source ranges and the Agility/cover curves are gameplay tuning, not a
claim of exact original-engine parity. `P$AI_Hearin` uses the original default
range multipliers: 0 (deaf), 0.25, 0.65, 1, 1.5, 3 for ratings 0–5. An absent
property means normal hearing (rating 3). Three rays toward the listener sample
solid cover, sharing the explosion ray filtering. Full cover reduces range to
25%; partial cover interpolates toward full range. This approximates muffling,
not sound paths around corners or a room/portal acoustic simulation.

A heard noise supplies the landing/firing/footstep position to the existing AI
investigation behavior. Each fresh heard cue renews the loss-of-contact timer,
including when the AI is already alerted. On arrival, the monster stops and scans
rather than attacking the empty location. Seeing the player again resumes pursuit/combat.
The player can throw a cup away from their hiding place to draw a monster there.
Released props use pre-solve relative contact speed and the existing impact
sound gate (0.1 world units/s, 0.15 s cooldown per contact partner), independently
of throw damage. Contacts below that threshold and `NO_COLLISION_SOUND` props are
silent. Impact noises notify AI only after a sound sample resolves and plays. A rebound may clatter again after the cooldown. Flat inventory tosses
also use this sound path while retaining their existing speed/damage behavior.

During pursuit/search, mobile monsters can also pick up the player's recent
scent after reaching their current seen/heard destination. A mission-local buffer
holds at most 200 grounded positions, sampled every 0.1 simulation seconds with
nearby samples merged. Scent lasts 20 seconds; pickup range fades from 2.5 to
0.75 world units. A solid-cover ray must be clear. Idle monsters do not acquire
scent, and scent does not interrupt travel toward a thrown distraction.

The first pickup chooses the freshest nearby point. Later pickups follow newer
points in order, each discovered locally after reaching the previous goal. There
is no access to remote trail points or the unseen player's live position. Sight
and audible cues keep their existing priority; a trail gap or expiry ends scent
tracking and leaves the normal search/decay behavior. Trail age and each monster's
tracking cursor/destination survive save/load. These are initial tuning constants;
Agility/hearing affect sound detection, not scent lifetime or range.

The acoustic regression tests cover hearing ratings, cover, Agility, and crouch;
SDK scenarios exercise real footsteps, gunfire, and thrown-cup audio/investigation.
Footstep pacing retains its existing limits: tracked room-scale head movement
alone does not move the pawn or generate steps.

### VR thigh holsters

Both left and right thigh holsters are available from the start, independently
of O/S upgrades. Pack-Rat adds three backpack slots only. Either hand can stow
an item with an authored holster pose in either holster with a deliberate release,
and retrieve it with a fresh squeeze.

The cyber interface's left and right paperdoll arm wells show the corresponding
holstered items. They are read-only storage indicators; the weapon selectors
below still operate on the items actually held in each hand.

In the VR cyber interface, an empty hand’s trigger click uses an inventory item.
Using a gun opens its settings, repair/modify controls, and Info without equipping
it. Squeeze still grabs the item; flatscreen double-click still equips weapons.
The handheld tricorder does not stop a gun in the other hand from firing.

Author an item's placement with `cargo dx ui --holster atek_w` (or
`cargo run -p dark_explorer -- ui --holster atek_w`). VR Setup → **Holster**
previews the item inside the new shell; adjust position in centimetres,
rotation in degrees, item length, and independent **Width X / Height Y / Depth Z**
shell scale multipliers (0.1–3.0; 1.0 is the default). Each occupied holster uses
its item’s shell scale; empty holsters return to the default size. Shell scaling
does not change item placement, item length, or grab radius. Hand grips also
offers **Edit holster pose**.
The initial library includes the pistol, laser pistol, wrench, laser rapier /
electro shock, crystal shard and psi amp. Each has its own pose.

**Save holster poses** writes `assets/vr-holsters.json`. Restart the game and
include the JSON when deploying to Quest. `--holster-library <path>` edits an
alternate resource. Item definitions accept BIN world models only (with or
without the `.bin` suffix). Add a world model to author another item; removing its
entry disables holstering. Eligibility and rendering use this same resource,
with no separate weapon-category allowlist. The shell is 20% smaller; its size
is independent of item length and grab radius. The new belt includes the ammo
pouch; its old separate mesh is removed. The shared body badge shows the
offered ammo icon and total reserve count above its mouth. When the selected
reserve is empty, it falls back through the gun’s authored ammo order to the
next stocked compatible type. With several types stocked, a free hand at the
pouch opens a fan (`ammo_pouch::badge_center`): the default offer stays put and
the rest arc about 20 cm in front. The badge nearest the hand is what a grip
draws. While the fan is open the reach extends just around its outer badges, and
the belt holds its heading while a hand is on one. Preview/draw never changes loaded rounds; normal
clip insertion performs the type switch and returns the previous rounds.

### VR chest quick slots

Two chest mounts provide physical quick access to health, psi, anti-radiation,
and anti-toxin hypos, plus Portable Batteries and charged/dead power cells. They use the same
fresh-grip/release state machine as thigh holsters, but retain normal backpack
cells. Each draw takes one item using the same atomic stack-withdrawal helper as the
ammo pouch. Remaining matching backpack stock automatically refills the slot;
its count includes all matching stacks and cells, excluding held/world items.
Returning a matching item merges into the assigned reserve. Existing item-use
behavior is unchanged.

Developer → Body controls `vr_chest_drop`, `vr_chest_side`, and
`vr_chest_forward` tune whole-mount reach in metres. Head pitch/roll do not tilt
the mounts. The desktop debug runtime with `--vr` verifies this interaction and
its rendering.

The mounts use compact circular indicators with the stored item's inventory icon.
Chest and ammo badges share neutral grey rings, brighter targeting, red hover
for incompatible held items, and a 0.35-second red flash after refused input.
Both use the same fixed, upward-tilted body frame; they do not billboard toward
the camera. An empty circle marks a free slot.
Held-item models and grip scales are unchanged. `/v1/info` reports
`player.hand_feedback.chest_slots` with world centres, per-hand targets,
occupants, total counts, refusal-flash timers, and refused-release latches.

The design follows [Armature's RE4 Quest developer interview](https://www.unrealengine.com/developer-interviews/how-armature-studio-brought-resident-evil-4-into-vr-using-unreal-engine?lang=en): forgiving grabs, clear physical access to frequent items, and retained inventory management.

### Belt MFD device

The handheld MFD is enabled by default in VR (`cargo dbgr --mission earth.mis --vr`).
Key doors/readers accept an ordinary frob when you have the matching credential;
scanning remains an alternative. Frobbing a replicator, trainer or O/S upgrade
opens its MFD on the held tricorder, or in the cyber interface when stowed.
Opening a machine does not purchase anything. Scanning or frobbing an info
terminal unlocks its help topic and opens it in the same place (PDA Help tab).
Keypads retain their in-world UI.
Scanned machine panels on the handheld tricorder stay connected within 8 metres
of the player. An open machine panel or PDA list suspends automatic focus
scanning so arm movement cannot replace it; the holding-hand trigger can explicitly scan another
target. Automatic scanning resumes when the panel closes. Ordinary
cyber-interface panels retain their walk-away range.

Disable **Developer → Tricorder → MFD device prototype** (`vr_mfd_device`,
session-only) to restore the personal card. `--experimental mfd_device` still
forces the device on for explicit test launches. Draw with squeeze and focus on a target
to scan; use an empty other hand's pointer to click or squeeze loot out of the
screen. Crate and corpse loot opens in this MFD while held, or in the cyber
interface when stowed, with no separate world container panel. Release to
return it. Nanites/modules and LOG / KEY / MFD / RES / ? sit
below the original panel, with the HRM plug alongside when applicable.
`--experimental mfd_device_preview` presents the same compact canvas in flat
mode for layout checks.

The experimental body's live developer parameters are `vr_mfd_body`
(3 = original stepped frame, the default; 0 = `scipass.bin`,
1 = `upgrade.bin`, 2 = `magci.bin`) and
`vr_mfd_width` (full face width in metres, default 0.14).
The stepped frame has an 8 mm solid backing. `vr_mfd_grip_margin` reserves a
extra bezel on the selected grip edge (default 0 m). The three retail model
comparisons use their original geometry with a private dark blank texture,
preserving the world items' materials. The body uses independent authored tricorder grips in either hand; only an empty
opposite hand can click it or pull out loot. A held gun keeps firing and its
face-button actions.

`vr_mfd_map_wide` compares the two landscape map presentations: off (default)
rotates the map within the screen so the device can be turned sideways; on
opens a wider panel immediately above the body. The footer remains usable in
both modes. Changing the mode while holding a UI trigger requires releasing it
before another click.

The MFD prototype now scans its focused target after a 0.4-second dwell,
including objects held in the other hand. `vr_mfd_focus_scan` defaults true;
disable it to compare holding-hand trigger scanning. A stable target scans
once; look away and reacquire to scan it again. Only empty hands operate the
screen, so a held weapon keeps its trigger and face-button behavior.

**Developer → Tricorder → Hand grips** adjusts this device independently
of the access-card fit. Each hand has an edge selector (0 authored, 1 left,
2 top, 3 right), XYZ translation in controller-local metres, and pitch/yaw/roll
in degrees. Edge 0 uses the saved phone pose; alternate edges reposition the
frame for portrait/landscape experiments. Rotations pivot about the authored grip contact. The stepped frame's
grip bezel follows the selected edge, and its screen, pointer and hologram share
the resulting pose. These are live developer choices, not automatic regrabbing.

HTTP keys are `vr_mfd_left_grip_edge`, `vr_mfd_left_grip_x`,
`vr_mfd_left_grip_y`, `vr_mfd_left_grip_z`, `vr_mfd_left_grip_pitch`,
`vr_mfd_left_grip_yaw`, and `vr_mfd_left_grip_roll`; replace `left` with `right`
for the other hand. Offsets and angles default to zero; both edges default to
authored. Reset those values to restore the saved fit. These live controls add
to the saved ss2ex placement.

`vr_mfd_left_grip_clearance` / `vr_mfd_right_grip_clearance` add bezel clearance
for alternate grips (both default 0 m). The physical frame extends with this
clearance rather than separating from the fingers.

### Authoring the tricorder grip in ss2ex

Run `cargo dx ui --grip tricorder --grip-hand left` (or `right`), or select
**Tricorder** in the existing grip editor. Adjust each hand's position,
rotation and finger curls against the same stepped body and rear scanner lens
used in the game. Save writes `assets/vr-tricorder-grips.json`; restart the game
to load it. These poses are separate from the access card and ordinary pickups.
Reset the live Tricorder → Hand grips offsets/angles to zero and edge to **authored**
when comparing the editor to the runtime. The shipped poses are an initial
phone-style side hold; headset comfort still needs hands-on tuning.

The bright green lens on the back marks the scan origin. Its ray points outward
from the back, follows the complete device/grip transform, and has a short guide
when no object is focused. Query pages alone show the hologram; replicator,
loot, weapon, research and other interactive panels hide it.

The ss2ex tricorder preview renders the real idle MFD canvas over the frame,
including query chrome, instructions, resource wells and utility buttons.
**Uniform item scale** scales the body, screen and scanner lens together while
leaving the glove unchanged; each hand saves its own scale. The preview is
read-only and uses zero balances.

On the belt, the device stays upright close to the belt, using the independent
mount in `assets/vr-belt-mfd.json` (13 cm left, 2.5 cm up, 27 cm forward, 30° yaw).
The screen faces the player and shows live balances; the rear lens faces outward.
Its rear lens passively queries named objects as the player moves: a target shows its
query icon/name/description, and moving away restores the idle screen. This
preview never activates readers, opens action panels, consumes chemicals or
claims the UI pointer. Drawing removes the belt screen and enables the normal
handheld interaction. The stowed device uses `vr_mfd_width`; per-hand scale
applies once that hand draws it.

**Developer → Tricorder → Belt vertical offset (m)** (`vr_mfd_belt_y`)
raises/lowers the centered mount live, from -0.15 to +0.20 metres in 0.005 m
steps. Zero is the default; positive moves up. The screen, rear lens and grab
point move together, while the held hand poses stay unchanged. Tricorder device,
scan, map, body and hologram settings live in this top-level category; per-hand
placement controls are under its **Hand grips** subcategory. Existing HTTP keys
are unchanged.

**Belt yaw offset (deg)** (`vr_mfd_belt_yaw`, default 0°, range ±45°) adds a
session-only rotation to the authored mount. Adjust it live under **Tricorder**;
the display and rear scanner rotate together. It affects
only the stowed mount, leaving the saved left/right hand grips unchanged.
