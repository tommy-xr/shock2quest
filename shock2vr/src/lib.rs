pub mod alcohol;
pub mod armor;
pub mod audio_log;
pub mod benchmark_scene;
pub mod burro_hog_game;
pub mod cyber_interface;
pub mod environment_map;
mod environmental_aux;
pub mod game_scene;
pub mod golf_courses;
pub mod golf_game;
pub mod hand_buttons;
pub mod hand_capture;
pub mod hand_pose;
pub mod hand_pose_library;
pub mod handheld_input;
pub mod haptics;
pub mod hit_feedback;
pub mod hog_wallow_game;
pub mod horde_stats;
pub mod implants;
pub mod input;
pub mod input_context;
pub mod install;
pub mod inventory;
pub mod ladder_holds;
mod melee_charge_visual;
mod melee_lighting;
mod melee_swing;
pub mod message_trace;
pub mod object_lighting;
pub mod particle_effects;
mod particle_group;
mod pipe_melee;
mod psi_amp_readout;
pub mod psi_amp_selection;
mod psi_carousel;
mod rapier;
pub mod reference_grid;
pub mod save_load;
pub mod scenes;
mod slot_machine;
pub mod time;
pub mod user_settings;
pub mod vr_comfort;
mod weapon_button_hold;

pub mod career;
pub mod creature;
pub mod damage_overlay;
pub mod data_files;
pub mod death_camera;
pub mod debug_trail;
pub mod dev_params;
mod developer_mode;
pub mod difficulty;
mod emissive_cue;
pub mod fixed_step;
mod flat_lean;
mod flat_player_controller;
mod flat_turn_sway;
mod flat_weapon_animation;
pub mod free_camera;
mod glove_fit;
mod gui;
pub mod hand_anticipation;
mod hand_feedback;
mod hand_glove;
mod hud;
mod interaction;
mod interaction_selection;
mod listener_sounds;
mod mission;
pub mod palette;
pub mod pathfinding;
pub mod paths;
pub mod pause_menu;
pub mod perf;
mod physics;
mod simulation_input;
mod speech_playback;
pub use physics::player_collision_shape;
pub mod item_tools;
pub mod mini_game_scores;
pub mod overworld;
pub mod overworld_game;
pub mod player_stats;
mod projectile_trail;
mod psi;
mod psi_defenses;
mod psi_heal_visual;
mod psi_invisibility;
mod psi_overload_glow;
pub mod psi_pull;
pub mod psi_radar;
pub mod psi_seekersense;
pub mod psi_sense;
mod psi_sword;
mod psi_teleport;
mod psi_visuals;
pub mod quest_info;
pub mod research;
mod runtime_props;
mod scripts;
mod speed_boost;
pub use scripts::{ScriptSupport, script_support};
mod security_alarm;
pub mod string_table;
mod systems;
#[cfg(test)]
mod test_support;
mod throwing;
/// Shared 2D canvas UI: layout, the screen-space presentation, and the
/// world-space (VR) panel. Public so a runtime can check where its simulated
/// controller ray lands on a frontend panel (`FrontendPanelAnchor` +
/// `ray_to_canvas`).
pub mod ui;
mod util;
mod virtual_hand;
pub mod vr_belt;
mod vr_config;
pub mod vr_holster;
pub mod vr_magazine;
mod vr_psi_pull;
mod vr_psi_sway;
mod vr_shotgun_pump;
mod vr_weapon_action;
mod weapon_attachments;
pub mod weapon_installation;
pub mod weapon_modification;
pub mod weapon_muzzle;
pub mod weapon_recoil;
pub mod weapon_repair;
mod weapon_requirements;
pub mod weapon_upgrades;
pub use hand_glove::{GloveRenderer, HandLight, PHALANX_JOINTS, posed_skin};
/// Re-exported (the module itself stays private) so the `melee_grip` example
/// can re-measure the melee `_h` contact offsets off the shipped rigs with the
/// same maths the wield uses.
pub use vr_config::{Handedness, MeleePosedArm, melee_contact_offset};
mod climb_marker;
pub mod climb_release;
pub mod swimming;
pub mod vr_climb;
pub mod vr_crouch;
pub mod vr_grip;
pub mod vr_support;
pub mod vr_tracking;
pub mod vr_weapon_grip;
mod wielded_weapon;
pub mod world_scale;
pub mod zip_asset_path;

use scenes::{
    CutscenePlayerScene, DebriefScene, DeveloperScene, GameOverScene, LoadGameScene, MainMenuScene,
    SceneInitResult, build_mission_from_save_data, create_initial_scene, resolve_ending_cutscene,
};

pub use mission::SpawnLocation;
pub use mission::visibility_engine::CullingInfo;

/// Player eye (camera) height above the physics body's center, in SS2 units
/// (before the `dark::SCALE_FACTOR` world-scale divide). Shared by every
/// runtime's render camera (`head_offset`) AND the flat controller's
/// shot/viewmodel origin, so the rendered view and where shots come from stay
/// consistent - if these drift, shots no longer line up with the crosshair and
/// the debug runtime renders at a different height than desktop. Crouch swaps
/// this for [`PLAYER_CROUCH_EYE_HEIGHT`] - flat runtimes should use
/// [`Game::player_eye_height`] rather than reading the constants directly.
///
/// This follows the original game's camera placement: the viewpoint is
/// anchored to the player's head sphere - `(PLAYER_HEIGHT / 2) -
/// PLAYER_RADIUS` = 1.8 ft above the body origin - and then raised by the
/// default eye offset ("eyeloc") of 0.8 ft, for a standing eye 2.6 ft above
/// the body center, i.e. 5.6 ft above the floor. Deriving it from the
/// collision profile keeps the eye *inside* the standing collider (2.6 ft is
/// below the 3.0 ft capsule crown): an eye above the crown starts the
/// crosshair ray outside any room whose ceiling the body itself clears, so the
/// ray hits that ceiling from above and nothing in the room can be highlighted
/// or frobbed (#795).
pub const PLAYER_EYE_HEIGHT: f32 = physics::PLAYER_HEAD_POS + physics::PLAYER_EYE_OFFSET;

/// Crouched eye height above the (crouched) body position, in SS2 units.
/// The crouched capsule is 2.8 ft tall with its center 1.4 ft above the feet;
/// +1.2 puts the eye at 2.6 ft above the feet - ~90% of crouched body height
/// like the original engine's crouch, and inside the capsule so the camera
/// cannot poke through a low ceiling the collider clears.
pub const PLAYER_CROUCH_EYE_HEIGHT: f32 = 1.2;

/// Default vertical FOV, in degrees, for the flat runtimes' projection
/// matrix - what `Game::desired_fov_deg` reports unless the dev-param
/// override forces another value. `oculus_runtime` is untouched: OpenXR view
/// FOVs must be used as-is.
pub const DEFAULT_FOV_DEG: f32 = 45.0;

/// Near and far clip planes, in world units, for every runtime's projection.
/// Near is ~2.5 cm: a shouldered rifle's stock or a hand brought to the face
/// sits closer than a centimetre-scale plane allows, and the 24-bit depth
/// buffer still resolves ~0.02 units at 100 units away.
pub const NEAR_PLANE: f32 = 0.03;
pub const FAR_PLANE: f32 = 1000.0;

/// Resolves `base` against `dev_params::FOV_OVERRIDE_DEG`: `0` (its default)
/// means "no override - use `base`"; any positive value forces that FOV
/// instead. Shared by `Game::desired_fov_deg` and the `App::MissingAssets`
/// fallback so the override rule lives in exactly one place.
pub(crate) fn resolve_fov_deg(base: f32) -> f32 {
    let override_deg = dev_params::get(dev_params::FOV_OVERRIDE_DEG);
    if override_deg > 0.0 {
        override_deg
    } else {
        base
    }
}

/// Default metres per world unit, treating an authored SS2 foot as 0.3048 m.
/// Physical tracking uses [`world_scale::meters_per_world_unit`] so world
/// size can be tuned independently of authored geometry and personal equipment.
pub const METERS_PER_WORLD_UNIT: f32 = 0.3048 * dark::SCALE_FACTOR;

/// The single mapping from crouch state to eye height. The render camera and
/// the flat controller's shot/viewmodel origin must both go through this (or
/// [`Game::player_eye_height`], which wraps it) so shots stay on the
/// crosshair.
pub fn player_eye_height_for(crouched: bool) -> f32 {
    let height = if crouched {
        PLAYER_CROUCH_EYE_HEIGHT
    } else {
        PLAYER_EYE_HEIGHT
    };
    height * world_scale::WorldScale::active().personal()
}

use std::{
    collections::{HashMap, HashSet},
    fs::{File, OpenOptions},
    io,
    path::Path,
    rc::Rc,
    sync::Arc,
    thread,
};

use cgmath::{Matrix4, Quaternion, Rotation, Vector2, Vector3, vec3};
use dark::{
    gamesys,
    importers::{AUDIO_IMPORTER, FONT_IMPORTER, STRINGS_IMPORTER},
    motion::MotionDB,
};
use engine::{
    assets::{asset_cache::AssetCache, asset_paths::AssetPath, bundle_asset_path::BundleAssetPath},
    audio::{AudioClip, AudioContext},
    file_system::Storage,
    game_log,
    scene::{RenderLayer, SceneObject},
};

use mission::entity_populator::{EntityPopulator, MissionEntityPopulator, SaveFileEntityPopulator};
use quest_info::QuestInfo;

use save_load::{EntitySaveData, GlobalData, HeldItemSaveData, PlayerVitals, SaveData};
use scenes::LoadingScene;
use scripts::{GlobalEffect, PlayerVitalsTransition};
use shipyard::*;
use time::Time;
use tracing::{Level, info, span, trace, warn};

use crate::{
    game_scene::GameScene,
    input::InputAction,
    mission::{GlobalContext, Mission, PlayerInfo, PlayerLifeState},
    pause_menu::PauseAction,
    scripts::Effect,
    ui::cheats_panel::CheatAction,
};
use zip_asset_path::ZipAssetPath;

/// The character-creation debrief string table (a page per training tour,
/// keyed `Mission1..Mission27`). Ships with classic and anniversary installs.
const CHARGEN_STRINGS: &str = "chargen.str";

const AUDIO_EAR_OFFSET: f32 = 1.0;

fn listener_ear_positions(
    position: Vector3<f32>,
    player_rotation: Quaternion<f32>,
    head_rotation: Quaternion<f32>,
) -> (Vector3<f32>, Vector3<f32>) {
    let right = (player_rotation * head_rotation) * vec3(AUDIO_EAR_OFFSET, 0.0, 0.0);
    (position - right, position + right)
}

fn read_save_file(path: &Path) -> io::Result<SaveData> {
    let mut file = File::open(path)?;
    SaveData::read(&mut file)
}

fn parse_saved_mission(
    path: &Path,
    assets: &dyn engine::assets::asset_paths::AbstractAssetPath,
    base_path: &str,
    context: &GlobalContext,
) -> io::Result<(SaveData, dark::mission::SystemShock2Level)> {
    println!("SHOCK2QUEST_LOAD path={}", path.display());
    let save = read_save_file(path)?;
    let name = &save.global_data.active_mission;
    if scenes::debug_scene_names().any(|scene| scene.eq_ignore_ascii_case(name)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Cannot load debug scene '{name}': generated scenes have no mission file"),
        ));
    }
    if assets
        .get_reader(
            base_path.to_owned(),
            mission::earth_horde::asset_mission(name).to_ascii_lowercase(),
        )
        .is_none()
    {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Mission '{name}' is unavailable"),
        ));
    }
    let level = Mission::parse(assets, base_path, name, context);
    Ok((save, level))
}

/// Whether the resolved data root is a 25th Anniversary Edition install rather
/// than a classic one. The remaster ships its data inside `sshock2.kpf`; a
/// classic install has loose `.crf` archives instead.
pub fn is_25th_anniversary_install() -> bool {
    data_files::is_25th_anniversary_install(paths::data_root())
}

/// Resource families, in the order a lookup should consult them.
///
/// This is the same precedence the classic `.crf` mount list uses: `obj` first
/// so a model material resolves to a model texture, `iface` and friends after.
const RESOURCE_FAMILIES: &[&str] = &[
    "obj",
    "bitmap",
    "book",
    "fam",
    "fonts",
    "iface",
    "intrface",
    "mesh",
    "motions",
    "objicon",
    "snd",
    "snd2",
    "song",
    "strings",
    "materials",
    "env",
    // Data-only animation tables; mounting these never executes Squirrel.
    "sq_scripts",
];

/// The 25AE mod stack, highest priority first, exactly as
/// `base.kpf:defaults/cam_mod.ini` declares it.
///
/// `sshock2ee` (the Nightdive layer) is deliberately excluded for `strings`:
/// 41 of its 42 string tables are `$`-token stubs that KEX resolves through
/// `localization/loc_english.txt`, which we do not implement - honouring them
/// renders raw keys like `$PSI6` in place of real text.
pub(crate) const MOD_ARCHIVES: &[&str] = &[
    "mods/sshock2ee.kpf",
    "mods/400.kpf",
    "mods/shtup.kpf",
    "mods/scp.kpf",
    "mods/patch_ext.kpf",
];

/// Whether a mod layer is allowed to override this resource family.
///
/// Two deliberate carve-outs, both of which would otherwise be *regressions* on
/// the modded path rather than upgrades:
///
/// - `strings` from the Nightdive layer: 41 of its 42 tables are `$`-token stubs
///   that KEX resolves through `localization/loc_english.txt`, which we do not
///   implement, so honouring them renders raw keys like `$PSI6`.
/// - `fam` (terrain) upgrades are enabled unless explicitly opted out.
///   Terrain loading resolves material redirects and logical dimensions before
///   substituting the higher-resolution art.
fn mod_layer_may_override(family: &str, archive: &str, upgraded_terrain: bool) -> bool {
    match family {
        "strings" => !archive.contains("sshock2ee"),
        "fam" => upgraded_terrain,
        _ => true,
    }
}

/// The Nightdive string tables, reachable only by their qualified
/// `nightdive_strings/` names: plain lookups keep the base tables, so the
/// `$`-token stubs never reach UI, while `lip_sync` can read `facepos.str`
/// (Nightdive's only data table there).
fn nightdive_strings_mount(archive: String) -> Box<ZipAssetPath> {
    ZipAssetPath::with_prefix_namespace_only(archive, "strings/", "nightdive_strings")
}

/// Mount one resource family, matching the options its `.crf` counterpart uses.
///
/// `strings` must not collapse basenames (translated tables share them), and
/// `iface`, `bitmap`, and `objicon` register family-qualified keys because
/// their basenames collide with object textures. Getting these wrong is silent: the wrong
/// string table or the wrong texture simply resolves first.
fn mount_family(
    archive: String,
    prefix: &str,
    family: &str,
) -> Box<dyn engine::assets::asset_paths::AbstractAssetPath> {
    match family {
        "strings" => ZipAssetPath::with_prefix_opts(archive, prefix, false, None),
        "materials" | "env" | "sq_scripts" => {
            ZipAssetPath::with_prefix_opts(archive, prefix, false, Some(family))
        }
        "iface" | "bitmap" | "objicon" | "obj" | "mesh" => {
            ZipAssetPath::with_prefix_opts(archive, prefix, true, Some(family))
        }
        _ => ZipAssetPath::with_prefix(archive, prefix),
    }
}

/// The 25AE mounts for one resource family, highest priority first: every mod
/// layer allowed to override it, then the base archive.
fn anniversary_family_mounts(
    family: &str,
    upgraded_terrain: bool,
) -> Vec<Box<dyn engine::assets::asset_paths::AbstractAssetPath>> {
    let mut mounts: Vec<Box<dyn engine::assets::asset_paths::AbstractAssetPath>> = Vec::new();
    for archive in MOD_ARCHIVES {
        if !mod_layer_may_override(family, archive, upgraded_terrain) {
            continue;
        }
        let path = resource_path(archive);
        if Path::new(&path).exists() {
            if family == "fam" {
                // No bare-name aliases: terrain must not replace object textures.
                mounts.push(ZipAssetPath::with_prefix_namespace_only(
                    path, "fam/", "fam",
                ));
            } else {
                mounts.push(mount_family(path, &format!("{family}/"), family));
            }
        }
    }
    if family == "strings" {
        let path = resource_path("mods/sshock2ee.kpf");
        if Path::new(&path).exists() {
            mounts.push(nightdive_strings_mount(path));
        }
    }
    // The base archive keeps the original `data/res/<family>/` layout.
    if family == "fam" && upgraded_terrain {
        // Keep original art addressable even when a replacement is incomplete.
        mounts.push(ZipAssetPath::with_prefix_opts(
            resource_path("sshock2.kpf"),
            "data/res/fam/",
            true,
            Some("original_fam"),
        ));
    } else {
        mounts.push(mount_family(
            resource_path("sshock2.kpf"),
            &format!("data/res/{family}/"),
            family,
        ));
    }
    mounts
}

/// The resource families a lookup consults, in priority order - for tools that
/// enumerate the mounts family by family (`resource_family_paths`).
pub fn resource_families() -> &'static [&'static str] {
    RESOURCE_FAMILIES
}

/// The mounts for a *single* resource family, for a CLI tool that needs one
/// family's files without a renderer - `dq maps` reads the map rectangles out
/// of `intrface`, which a classic install keeps in `res/intrface.crf` and a
/// 25AE one inside the KPF layers.
///
/// Same archives, same precedence the game resolves that family through. A
/// missing archive contributes no mount, so a lookup comes back empty instead
/// of panicking inside the archive reader.
pub fn resource_family_paths(
    family: &str,
) -> Box<dyn engine::assets::asset_paths::AbstractAssetPath> {
    let mounts = if is_25th_anniversary_install() {
        anniversary_family_mounts(family, false)
    } else {
        // A `.crf` holds one family at its root, so it needs no prefix.
        let archive = resource_path(&format!("res/{family}.crf"));
        if Path::new(&archive).exists() {
            vec![mount_family(archive, "", family)]
        } else {
            Vec::new()
        }
    };
    AssetPath::combine(mounts)
}

/// The full mount stack the game resolves assets through, for the current
/// install layout - shared with tools (dark_explorer's model preview) that
/// need game-identical asset resolution without a `Game`.
///
/// A 25th Anniversary install keeps everything inside KPF archives, so it
/// needs a different mount list from a pre-remaster install's loose `.crf`s.
pub fn game_asset_mounts(
    bundle_storage: Arc<dyn Storage>,
) -> Box<dyn engine::assets::asset_paths::AbstractAssetPath> {
    game_asset_mounts_with_terrain(bundle_storage, false)
}

fn game_asset_mounts_with_terrain(
    bundle_storage: Arc<dyn Storage>,
    upgraded_terrain: bool,
) -> Box<dyn engine::assets::asset_paths::AbstractAssetPath> {
    if install::probe_data_root().kind == install::InstallKind::Anniversary {
        AssetPath::combine(build_25th_anniversary_mounts(
            bundle_storage.clone(),
            upgraded_terrain,
        ))
    } else {
        AssetPath::combine(vec![
            AssetPath::folder(resource_path("res/mesh")),
            // AssetPath::folder(resource_path("res/mesh/txt16")),
            AssetPath::folder(resource_path("res/obj")),
            // AssetPath::folder(resource_path("res/obj/txt16")),
            mount_family(resource_path("res/obj.crf"), "", "obj"),
            mount_family(resource_path("res/bitmap.crf"), "", "bitmap"),
            // Log/email sender portraits + deck icons (the reader panel art).
            ZipAssetPath::new(resource_path("res/book.crf")),
            ZipAssetPath::new(resource_path("res/fam.crf")),
            // The canonical font family. iface.crf also bundles a "fonts/"
            // subfolder sharing most of these basenames (mostly identical,
            // but its MAINFONT.FON/MAINAA.FON are stripped copies missing
            // glyph data for '%' and '&' - a 1px-wide blank cell instead of
            // the real bitmap), so this must be mounted first to win.
            ZipAssetPath::new(resource_path("res/fonts.crf")),
            // Also mounted under the "iface/" namespace: iface.crf shares seven
            // basenames with the obj/bitmap mounts above (access/block/log/
            // plant1/repair/stats.pcx + palette1.pal), and first-mount-wins
            // means those plain names must keep resolving to the model
            // textures. GUI code that wants the interface art requests the
            // archive-qualified "iface/<name>" key instead.
            ZipAssetPath::with_namespace(resource_path("res/iface.crf"), "iface"),
            ZipAssetPath::new(resource_path("res/intrface.crf")),
            mount_family(resource_path("res/mesh.crf"), "", "mesh"),
            ZipAssetPath::new(resource_path("res/motions.crf")),
            ZipAssetPath::with_namespace(resource_path("res/objicon.crf"), "objicon"),
            ZipAssetPath::new(resource_path("res/snd.crf")),
            ZipAssetPath::new(resource_path("res/snd2.crf")),
            ZipAssetPath::new(resource_path("res/song.crf")),
            ZipAssetPath::new2(resource_path("res/strings.crf"), false),
            // Bundle assets
            BundleAssetPath::new("".to_owned(), bundle_storage),
            // Textures
            // AssetPath::folder("res/bitmap".to_owned()),
            // AssetPath::folder("res/bitmap/txt16".to_owned()),
            //AssetPath::folder("res/fam".to_owned()),
            // Models
            // AssetPath::folder("res/mesh/txt16".to_owned()),
            // AssetPath::folder("res/obj".to_owned()),
            // AssetPath::folder("res/mesh".to_owned()),
            // Animations
            //AssetPath::folder("res/motions".to_owned()),
            // Motion db
            AssetPath::folder("".to_owned()),
            // Audio
            // AssetPath::folder("res/snd".to_owned()),
            // AssetPath::folder("res/snd/amb".to_owned()),
            // AssetPath::folder("res/snd/Assassin".to_owned()),
            // AssetPath::folder("res/snd/BBetty".to_owned()),
            // AssetPath::folder("res/snd/Devices".to_owned()),
            // AssetPath::folder("res/snd/GRUB".to_owned()),
            // AssetPath::folder("res/snd/HITS".to_owned()),
            // AssetPath::folder("res/snd/MaintBot/english".to_owned()),
            // AssetPath::folder("res/snd/Midwife/english".to_owned()),
            // AssetPath::folder("res/snd/OGRUNT/english".to_owned()),
            // AssetPath::folder("res/snd/Overlord/english".to_owned()),
            // AssetPath::folder("res/snd/SONGS".to_owned()),
            // AssetPath::folder("res/snd/TurrCam".to_owned()),
            // AssetPath::folder("res/snd/Weapons".to_owned()),
            // AssetPath::folder("res/snd2/vBriefs/ENGLISH".to_owned()),
            // AssetPath::folder("res/snd2/vCs/ENGLISH".to_owned()),
            // AssetPath::folder("res/snd2/vEmails/english".to_owned()),
            // AssetPath::folder("res/snd2/vLogs/english".to_owned()),
            // AssetPath::folder("res/snd2/vTriggers/english".to_owned()),
        ])
    }
}

fn build_25th_anniversary_mounts(
    bundle_storage: Arc<dyn Storage>,
    upgraded_terrain: bool,
) -> Vec<Box<dyn engine::assets::asset_paths::AbstractAssetPath>> {
    let mut mounts: Vec<Box<dyn engine::assets::asset_paths::AbstractAssetPath>> = Vec::new();

    for family in RESOURCE_FAMILIES {
        mounts.extend(anniversary_family_mounts(family, upgraded_terrain));
    }

    // The gamesys, missions and motiondb - shared with the CLI tools, which
    // need those files without any of the resource families above.
    mounts.extend(data_files::data_file_mounts(paths::data_root()));

    mounts.push(BundleAssetPath::new("".to_owned(), bundle_storage));
    mounts.push(AssetPath::folder("".to_owned()));
    mounts
}

/// Whether a mission file is available to load, in whichever layout is in use.
///
/// A classic install has the `.mis` on disk; a 25AE install has it inside
/// `sshock2.kpf` under `data/`. Callers that want to validate a mission name
/// before asking the game to load it (the debug runtime's `transition-level`
/// endpoint, for one) must not just stat the filesystem.
pub fn mission_exists(mission_file: &str) -> bool {
    if Path::new(&resource_path(mission_file)).exists() {
        return true;
    }
    data_files::mission_names(paths::data_root())
        .iter()
        .any(|mission| mission.eq_ignore_ascii_case(mission_file))
}

pub fn resource_path(str: &str) -> String {
    paths::data_root().join(str).to_string_lossy().into_owned()
}

/// Resolve a bare save name in the platform's save directory.
///
/// `name` is expected to be a bare name (no extension / path separators - the
/// caller validates that at the edge). Named saves live in a stable directory
/// resolved by [`save_load::save_directory`] so a save written in one launch can be
/// reloaded in a later launch (frontier persistence for automated play-through
/// loops).
pub fn save_file_path(name: &str) -> std::path::PathBuf {
    save_load::save_directory().join(format!("{name}.sav"))
}

/// How the game is presented and controlled.
///
/// `Vr` is the existing head/hands interaction model (forearm HUD panels,
/// `VirtualHand` grab-and-hold). `Flat` is the classic flatscreen presentation:
/// a screen-space 2D HUD, 2D menus, and first-person interaction. The flag is
/// threaded only to the presentation/interaction edges - the simulation is
/// shared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum PresentationMode {
    #[default]
    Vr,
    Flat,
}

pub struct GameOptions {
    /// Supplied by the runtime so Git/version changes do not rebuild gameplay.
    pub build_label: &'static str,
    pub save_writer: save_load::SaveWriter,
    /// Used only when starting a fresh campaign; loaded campaigns retain theirs.
    pub difficulty: dark::gamesys::Difficulty,
    pub mission: String,
    pub presentation_mode: PresentationMode,
    pub spawn_location: SpawnLocation,
    pub save_file: Option<String>,
    pub render_particles: bool,
    pub debug_draw: bool,
    pub debug_portals: bool,
    pub debug_show_ids: bool,
    pub debug_skeletons: bool,
    pub debug_ai: bool,
    pub debug_pathfinding: bool,
    pub experimental_features: HashSet<String>,
    /// The headset tracks hands and controllers at once (Quest multimodal),
    /// so a hand can be posed while the other holds its controller.
    pub multimodal: bool,
}

impl GameOptions {
    /// Remaster terrain is enabled on every runtime; an explicit opt-out wins
    /// even when an older launcher also supplies the opt-in flag.
    pub fn upgraded_terrain_enabled(&self) -> bool {
        !self.experimental_features.contains("no_upgraded_terrain")
    }
}

impl Default for GameOptions {
    fn default() -> Self {
        Self {
            build_label: "dev | unknown",
            save_writer: save_load::SaveWriter::default(),
            difficulty: dark::gamesys::Difficulty::Normal,
            mission: "earth.mis".to_owned(),
            presentation_mode: PresentationMode::Vr,
            spawn_location: SpawnLocation::MapDefault,
            save_file: None,
            debug_draw: false,
            debug_portals: false,
            debug_show_ids: false,
            debug_skeletons: false,
            debug_ai: false,
            debug_pathfinding: false,
            render_particles: true,
            experimental_features: HashSet::new(),
            multimodal: false,
        }
    }
}

/// Whether the open grip pose workbench reads this frame's controls: not
/// under the pause menu, nor while a system overlay has the session's input
/// focus. Otherwise its controls are held released, to be let go first.
fn workbench_owns_input(pause_menu_over: bool, session_focused: bool) -> bool {
    !pause_menu_over && session_focused
}

/// A level transition that has been started (outgoing scene already saved, loading
/// screen showing) and whose blocking load is deferred to the next `update` frame.
struct PendingTransition {
    level_name: String,
    spawn_loc: SpawnLocation,
    entities_to_trigger: Vec<String>,
    quest_info: QuestInfo,
    held_data: HeldItemSaveData,
    player_vitals: Option<PlayerVitals>,
    hazards: crate::scripts::radiation::ActiveRadiation,
    active_psi: crate::psi::ActivePsiPowers,
    /// The CPU parse running on a worker thread. While this is in flight the loading
    /// screen renders (and animates) every frame; once it finishes, the main thread runs
    /// the GPU `build` and swaps to the mission.
    parse_handle: thread::JoinHandle<dark::mission::SystemShock2Level>,
    /// Frames the loading screen has rendered so far (frame-counted, so it works under
    /// the debug runtime's zero-dt stepping). A minimum display so the loading screen is
    /// shown for a perceptible moment even if the parse finishes very quickly.
    frames_shown: u32,
    /// `frames_shown` when the worker parse was first observed finished. Drives the
    /// coarse checkpoint fill of the loading bar ([`transition_progress`]).
    parse_done_frame: Option<u32>,
}

/// The old scene and pause picker stay intact until the save is ready to install.
struct PendingSaveLoad {
    path: String,
    scene: LoadingScene,
    worker: thread::JoinHandle<io::Result<(SaveData, dark::mission::SystemShock2Level)>>,
    frames_shown: u32,
    parse_done_frame: Option<u32>,
}

/// Minimum number of frames to show the loading screen before swapping to the mission,
/// even if the background parse finished sooner. ~0.4s at 60fps.
const MIN_LOADING_FRAMES: u32 = 24;

/// Coarse checkpoint fill for the loading bar. The transition has two real phases -
/// the worker-thread parse and the main-thread build - and the original art draws
/// "% Transfer Completed" with no numeric readout, so a stepped fill is faithful.
const PROGRESS_PARSING: f32 = 0.25;
const PROGRESS_PARSE_DONE: f32 = 0.65;
/// Shown just before the blocking build, which submits no frames; the bar sits here
/// until the built mission swaps in. It stays visible only because the build blocks
/// presentation, so the last rendered frame persists (the desktop window keeps it,
/// the Quest compositor reprojects it).
const PROGRESS_BUILDING: f32 = 0.9;
/// Frames the parse-done fill is held (and rendered) before the build is allowed to
/// start. A deliberate ~0.2s (at 60fps) added to every transition: without at least
/// one rendered frame per later checkpoint, `finish_transition` would run the same
/// frame the parse ends and the frozen build would display the parsing fill forever.
const PARSE_DONE_HOLD_FRAMES: u32 = 12;

/// Map the deferred transition's checkpoints to the loading-bar fill.
fn transition_progress(frames_shown: u32, parse_done_frame: Option<u32>) -> f32 {
    match parse_done_frame {
        None => PROGRESS_PARSING,
        Some(done) if frames_shown < done + PARSE_DONE_HOLD_FRAMES => PROGRESS_PARSE_DONE,
        Some(_) => PROGRESS_BUILDING,
    }
}

/// Whether the deferred transition may run its blocking build this frame. Strictly
/// *after* the hold, not at it: the frame at `done + PARSE_DONE_HOLD_FRAMES` must
/// still render, because it is the one that shows [`PROGRESS_BUILDING`].
fn transition_ready(frames_shown: u32, parse_done_frame: Option<u32>) -> bool {
    parse_done_frame.is_some_and(|done| frames_shown > done + PARSE_DONE_HOLD_FRAMES)
        && frames_shown >= MIN_LOADING_FRAMES
}

/// What a scene hands to the level that follows it: the quest bits, the items
/// in hand and (unless the destination initializes them) the player's vitals.
///
/// A transition normally captures this from the scene that queued it, but a
/// cutscene played in between replaces that scene first - so the cutscene's own
/// empty world would be what got carried, wiping the player's career, training
/// year, inventory and health.
struct PreservedSceneState {
    quest_info: QuestInfo,
    held_data: HeldItemSaveData,
    player_vitals: Option<PlayerVitals>,
    hazards: crate::scripts::radiation::ActiveRadiation,
    active_psi: crate::psi::ActivePsiPowers,
}

pub struct Game {
    options: GameOptions,
    pub asset_cache: AssetCache,
    // `Arc` so the gamesys + definitions can be cloned into a background level-parse
    // thread. Shared immutably after init.
    global_context: Arc<GlobalContext>,
    active_game_scene: Box<dyn GameScene>,
    scene_generation: u64,
    /// Set while a deferred transition is in flight (loading screen showing).
    pending_transition: Option<PendingTransition>,
    pending_save_load: Option<PendingSaveLoad>,
    /// Set while a cutscene stands in for the scene that queued the transition
    /// following it. See [`PreservedSceneState`].
    preserved_scene_state: Option<PreservedSceneState>,
    // physics: PhysicsWorld,
    // script_world: ScriptWorld,
    audio_context: AudioContext<EntityId, String>,
    // id_to_scene_objects: HashMap<EntityId, Vec<RefCell<SceneObject>>>,
    // id_to_physics: HashMap<EntityId, RigidBodyHandle>,
    // scene_objects: Vec<RefCell<SceneObject>>,
    //world: World,
    // Schema identity, not its randomly selected sample: keep a bed stable.
    last_env_sound: Option<String>,
    environmental_aux: environmental_aux::EnvironmentalAuxAudio,

    mission_to_save_data: HashMap<String, EntitySaveData>,

    // Set when a scene requests quitting (e.g. the main menu's Quit). The
    // runtime observes this via `should_quit` and closes its window.
    should_quit: bool,

    // Set only once the retail finale chain reaches DIE-SHODAN-DIE and the
    // ending cutscene has become the active scene.
    campaign_completed: bool,

    /// The in-game pause menu. It lives here rather than in a scene so every
    /// gameplay scene - missions and `debug_*` alike - gets pause for free, and
    /// so the paused scene keeps rendering while its update is skipped.
    pause_menu: pause_menu::PauseMenu,

    /// The Menu button's short/long split (jack in vs. pause) and the hold
    /// readout that promises the long one. Here beside the pause menu for the
    /// same reason: it decides `Game`'s own overlay, and must keep running on
    /// a frame the scene is not updated at all.
    menu_hold: input::MenuHold,
    weapon_buttons: weapon_button_hold::WeaponButtons,
    handheld_input: handheld_input::HandheldInput,
    menu_hold_ring: scenes::cutscene_skip::RingArt,

    /// Wall-clock time spent with the simulation suspended, subtracted from the
    /// clock the scene sees. See [`Game::scene_time`].
    time_suspended: std::time::Duration,
    /// The scene clock's total at the last update; the render clock of scenes
    /// with no world clock (menus, loading). See [`Game::render_time`].
    scene_total: std::time::Duration,
    /// Campaign simulation time, preserved across missions and saves.
    played: std::time::Duration,
    simulation_clock: fixed_step::FixedStepClock,
    simulation_input: simulation_input::TickInput,
    simulation_focused: bool,
    /// The headset session has input focus (no system overlay over it),
    /// whatever the simulation clock does with it.
    session_focused: bool,

    /// The red rim tint shown for a moment after the player takes damage. Like
    /// the pause menu, it lives here because it is a view-locked layer over
    /// whichever scene is running. See [`crate::hit_feedback`].
    hit_feedback: hit_feedback::HitFeedback,

    /// The last head pose a runtime reported, in pawn space - what
    /// [`Game::hit_feedback`] hangs its layer from. Kept here rather than
    /// asked of the scene because `render` has no input context.
    head_pose: (Vector3<f32>, Quaternion<f32>),

    /// Active per-frame input recording (`ToggleInputRecording`).
    input_recorder: Option<input::recording::InputRecorder>,
    recording_badge: hud::RecordingBadge,

    /// How far the host's picture reaches from the view axis on each axis,
    /// taken from the projection it last handed `render_per_eye`. The hit tint
    /// is a *rim* effect, so it has to know where the picture ends - and only
    /// the host knows that (a Quest eye is roughly twice a 45-degree flat
    /// screen, and much closer to square). Carried a frame, because `render`
    /// runs before `render_per_eye` and the projection does not change between
    /// them - true whenever `desired_fov_deg` is held steady, which it is
    /// except for the dev-param override (a one-off manual poke).
    view_extents: (f32, f32),

    /// The detached debug camera. Purely a render-layer override: while it is
    /// detached the pawn stays put and every system that reads the player's
    /// position keeps reading the body. See [`crate::free_camera`].
    free_camera: free_camera::FreeCamera,

    /// The correction that turns the camera's view matrix back into the
    /// player's, carried from `render` to `finish_render` so the visibility
    /// engine culls from the *player* while the free camera is off flying.
    /// `None` whenever the two views are the same.
    free_camera_view_fixup: Option<Matrix4<f32>>,
}

/// Player state for debug introspection. Entity ids use `EntityId::inner() as
/// i32`, matching the debug runtime's entity endpoints. In flatscreen mode
/// `wielded_entity_id` is the first-person weapon (the controller wields into the
/// player's "left hand" slot); in VR the two hand slots hold whatever is grabbed.
#[derive(Clone, Debug)]
pub struct PlayerStateSnapshot {
    pub difficulty: dark::gamesys::Difficulty,
    pub entity_id: i32,
    /// Runtime id of the player's backpack container. Exposed for deterministic
    /// inventory/link assertions; like every concrete id it must be rediscovered
    /// after load.
    pub inventory_entity_id: i32,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    /// "alive", terminally "dead", or waiting for an activated QBR while
    /// "respawning". This is the automation-visible loss signal.
    pub life_state: String,
    pub wielded_entity_id: Option<i32>,
    pub right_hand_entity_id: Option<i32>,
    /// Whether the wielded weapon is mid-reload, and (if so) the current
    /// reload RAMP angle in degrees (0 -> authored peak -> 0) and the reload
    /// progress (0..1). When not reloading: `false`, `0.0`, `0.0`. Lets tooling
    /// verify the reload animation headlessly. NB: the applied viewmodel pitch
    /// is not this value verbatim - the flat controller interpolates from its
    /// carry pitch to the peak using this ramp (see `FlatPlayerController`).
    pub reloading: bool,
    pub reload_pitch_deg: f32,
    pub reload_progress: f32,
    /// The wielded weapon's selected ammo type (`ammotype` class-tag, e.g. "std"
    /// / "he" / "ap"), or `None` when unarmed or the weapon has no projectile
    /// links (melee). Reported whenever there is a projectile link, even if there
    /// is only one (it just cannot be cycled).
    pub wielded_ammo_type: Option<String>,
    /// The wielded gun's fire setting (0 or 1) and the short header for it
    /// ("NORM" / "BURST"), or `None` when nothing gun-like is wielded. Cycle
    /// with the `CycleGunSetting` input action.
    pub wielded_gun_setting: Option<i32>,
    pub wielded_gun_setting_header: Option<String>,
    /// Milliseconds left of the between-shots wait the wielded gun's fire
    /// setting imposes - 0 when it is ready to fire, `None` when nothing is
    /// wielded. A trigger pull while this is above zero does nothing.
    pub wielded_gun_cooldown_ms: Option<i32>,
    /// The wielded gun's condition as a 0..100 percentage (100 = pristine),
    /// or `None` when nothing with a gun state is wielded. Falls as the gun is
    /// fired, by the per-shot amount its reliability authors.
    pub wielded_gun_condition: Option<f32>,
    /// The player's hit points (current, max), or `None` when the player has
    /// no health pool. Seeded from `The Player` template and consumed by every
    /// damage path, with zero entering the player death lifecycle.
    pub hit_points: Option<(i32, i32)>,
    /// The player's psi pool (current, max), or `None` when the player has no
    /// psi state (e.g. gamesys not loaded).
    pub psi_points: Option<(i32, i32)>,
    /// Game-scale alcohol units and eased overlay intensity (0..1).
    pub alcohol_level: f32,
    pub alcohol_intensity: f32,
    /// Accumulated retail `RadLevel` after ambient absorption. Zero when the
    /// player has no active radiation status.
    pub radiation_level: f32,
    pub toxin_level: f32,
    /// The gamesys name of the currently selected psi power (what the psi amp
    /// casts), e.g. "Cryokinesis".
    pub selected_psi_power: Option<String>,
    /// The psi amp's hold-to-overload meter: `(fraction 0..1, phase)` where
    /// phase is "charging" / "overloaded" / "burnout". `None` when no charge
    /// is in progress.
    pub psi_charge: Option<(f32, &'static str)>,
    /// The gamesys names of the currently active sustained psi powers (e.g.
    /// "Inviso"), in activation order. Empty when none are active.
    pub active_psi_powers: Vec<String>,
    pub radar_contacts: Vec<crate::psi_sense::PsiSenseContact>,
    pub seekersense_contacts: Vec<crate::psi_sense::PsiSenseContact>,
    /// The player's persistent character sheet (primary stats, skills, mastered
    /// psi disciplines), accumulated from career + training tours. `None` when
    /// the scene has no `QuestInfo` (e.g. a menu). See `crate::player_stats`.
    pub stats: Option<crate::player_stats::PlayerStats>,
    pub effective_stats: Option<crate::player_stats::PlayerStats>,
    /// Each skill at the level the game checks (weapon requirements,
    /// maintenance, research): the sheet with a new player's start-marker
    /// floor. `None` without a player.
    pub checked_skills: Option<crate::player_stats::SkillLevels>,
    /// The audio logs the player has collected (frobbed), in pickup order. Empty
    /// when the scene has no `QuestInfo`. Persisted in `QuestInfo`, so it
    /// survives level transitions and save/load. See `crate::quest_info`.
    pub collected_logs: Vec<crate::quest_info::CollectedLog>,
    /// The automap locations explored in the current mission (ascending).
    /// Empty when the scene has no `QuestInfo` or no automap. Persisted per
    /// mission in `QuestInfo`.
    pub explored_map_locations: Vec<i32>,
    /// Archetype of the research project in progress, if any.
    pub active_research_template: Option<i32>,
}

/// Live player pose attached to a save refusal so automation can diagnose and
/// recover from the exact state that could not be persisted.
#[derive(Clone, Debug, serde::Serialize)]
pub struct SavePlayerPose {
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub is_crouched: bool,
}

/// A save failure with a stable machine-readable code and, for unsafe player
/// state, the live pose that was refused.
#[derive(Clone, Debug)]
pub struct SaveGameError {
    pub error_code: &'static str,
    pub reason: String,
    pub player_pose: Option<SavePlayerPose>,
}

impl std::fmt::Display for SaveGameError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Unable to save: {}", self.reason)
    }
}

impl std::error::Error for SaveGameError {}

/// Where the Menu button's hold ring hangs: straight ahead of the eye, a
/// little below the gaze so it never sits on what the player is looking at,
/// and sized as a fraction of that distance so it subtends the same angle
/// whatever the presentation.
const MENU_HOLD_RING_DISTANCE: f32 = 1.5;
const MENU_HOLD_RING_SIZE: f32 = 0.09;
const MENU_HOLD_RING_DROP: f32 = 0.12;

impl Game {
    /// True while a deferred level transition is in flight.
    /// `update` is what advances it (`pending_transition.frames_shown`
    /// and the background parse-completion check), so a caller that only calls
    /// `update` on activity - e.g. the debug runtime's idle-throttled loop
    /// (#784) - needs this to know a transition still needs frames pumped even
    /// while otherwise idle.
    pub fn has_pending_transition(&self) -> bool {
        self.pending_transition.is_some() || self.pending_save_load.is_some()
    }

    /// Model name, world holds and face normal of the ladder entity `id` (see
    /// [`ladder_holds`]), read from its `.bin`.
    pub fn ladder_holds(
        &mut self,
        id: i32,
    ) -> Result<(String, ladder_holds::LadderHolds, Vector3<f32>), String> {
        let entity = self
            .debug_scene()
            .and_then(|scene| scene.resolve_entity_id(id))
            .ok_or_else(|| format!("no entity {id}"))?;
        let world = self.active_game_scene.world();
        ladder_holds::entity_holds(&mut self.asset_cache, world, entity)
            .ok_or_else(|| format!("entity {id} has no object model"))
    }

    /// The pawn's position and rotation - the frame tracked hands are in - or
    /// `None` without a player. A cheap per-frame read for debug tooling.
    pub fn player_pose(&self) -> Option<(Vector3<f32>, Quaternion<f32>)> {
        use crate::mission::mission_core::PlayerInfo;
        let world = self.world();
        let info = world.borrow::<shipyard::UniqueView<PlayerInfo>>().ok()?;
        Some((info.pos, info.rotation))
    }

    /// The roomscale shift the game adds to the tracked head and hands, in
    /// pawn space. Zero while a save loads: the loading scene has no rig offset.
    pub fn roomscale_offset(&self) -> Vector3<f32> {
        if self.pending_save_load.is_none() {
            vr_tracking::RoomscaleState::offset(self.active_game_scene.world())
        } else {
            vec3(0.0, 0.0, 0.0)
        }
    }

    /// A snapshot of the player (position, look rotation, held/wielded entities)
    /// for debug tooling, or `None` if the active scene has no player (e.g. a
    /// menu). Reads the `PlayerInfo` unique from the active world.
    pub fn player_state(&self) -> Option<PlayerStateSnapshot> {
        use crate::mission::mission_core::PlayerInfo;
        use crate::runtime_props::RuntimePropReloading;
        let world = self.world();
        let info = world.borrow::<shipyard::UniqueView<PlayerInfo>>().ok()?;
        // Reload/ammo/psi readouts describe the WIELDED weapon, which in VR
        // may be in either hand (`crate::wielded_weapon`); the raw hand slots
        // are reported separately below.
        let wielded = crate::wielded_weapon::wielded_weapon(world);
        let reload = wielded.and_then(|weapon| {
            world
                .borrow::<shipyard::View<RuntimePropReloading>>()
                .ok()
                .and_then(|v| {
                    use shipyard::Get;
                    v.get(weapon).ok().map(|r| (r.pitch_deg(), r.progress()))
                })
        });
        let gun_setting = crate::hud::get_wielded_gun_setting(world);
        Some(PlayerStateSnapshot {
            difficulty: world.borrow::<UniqueView<QuestInfo>>().ok()?.difficulty(),
            entity_id: info.entity_id.inner() as i32,
            inventory_entity_id: info.inventory_entity_id.inner() as i32,
            position: [info.pos.x, info.pos.y, info.pos.z],
            rotation: [
                info.rotation.v.x,
                info.rotation.v.y,
                info.rotation.v.z,
                info.rotation.s,
            ],
            life_state: world
                .borrow::<shipyard::UniqueView<crate::mission::PlayerLifeState>>()
                .map(|life| life.as_str().to_owned())
                .unwrap_or_else(|_| "alive".to_owned()),
            wielded_entity_id: info.left_hand_entity_id.map(|e| e.inner() as i32),
            right_hand_entity_id: info.right_hand_entity_id.map(|e| e.inner() as i32),
            reloading: reload.is_some(),
            reload_pitch_deg: reload.map(|(p, _)| p).unwrap_or(0.0),
            reload_progress: reload.map(|(_, p)| p).unwrap_or(0.0),
            wielded_ammo_type: crate::hud::get_wielded_ammo_type(world),
            wielded_gun_setting: gun_setting.as_ref().map(|(setting, _)| *setting),
            wielded_gun_setting_header: gun_setting.and_then(|(_, header)| header),
            wielded_gun_cooldown_ms: wielded.map(|weapon| {
                world
                    .borrow::<shipyard::View<crate::runtime_props::RuntimePropShotCooldown>>()
                    .ok()
                    .and_then(|v| {
                        use shipyard::Get;
                        v.get(weapon)
                            .ok()
                            .map(|c| (c.remaining * 1000.0).ceil() as i32)
                    })
                    .unwrap_or(0)
            }),
            wielded_gun_condition: wielded.and_then(|weapon| {
                world
                    .borrow::<shipyard::View<dark::properties::PropGunState>>()
                    .ok()
                    .and_then(|v| {
                        use shipyard::Get;
                        v.get(weapon).ok().map(|state| state.condition)
                    })
            }),
            hit_points: (|| {
                use dark::properties::{PropHitPoints, PropMaxHitPoints};
                let v_hp = world.borrow::<shipyard::View<PropHitPoints>>().ok()?;
                let v_max = world.borrow::<shipyard::View<PropMaxHitPoints>>().ok()?;
                use shipyard::Get;
                let hp = v_hp.get(info.entity_id).ok()?.hit_points;
                let max = v_max.get(info.entity_id).ok()?.hit_points;
                Some((hp, max as i32))
            })(),
            psi_points: world
                .borrow::<shipyard::View<dark::properties::PropPsiState>>()
                .ok()
                .and_then(|v| {
                    use shipyard::Get;
                    v.get(info.entity_id)
                        .ok()
                        .map(|p| (p.psi_points, p.max_psi_points))
                }),
            alcohol_level: world
                .borrow::<shipyard::UniqueView<crate::alcohol::AlcoholVital>>()
                .map(|vital| vital.level())
                .unwrap_or(0.0),
            alcohol_intensity: world
                .borrow::<shipyard::UniqueView<crate::alcohol::AlcoholVital>>()
                .map(|vital| vital.intensity())
                .unwrap_or(0.0),
            toxin_level: world
                .borrow::<shipyard::UniqueView<crate::scripts::radiation::ActiveRadiation>>()
                .map(|state| state.toxin_level())
                .unwrap_or(0.0),
            radiation_level: world
                .borrow::<shipyard::UniqueView<crate::scripts::radiation::ActiveRadiation>>()
                .map(|radiation| radiation.level())
                .unwrap_or(0.0),
            selected_psi_power: (|| {
                let amp = crate::psi_amp_selection::target(world)?;
                crate::psi_amp_selection::selected_power(world, amp).map(|p| p.name)
            })(),
            psi_charge: wielded.and_then(|weapon| {
                use crate::runtime_props::{PsiChargePhase, RuntimePropPsiCharge};
                let v = world
                    .borrow::<shipyard::View<RuntimePropPsiCharge>>()
                    .ok()?;
                use shipyard::Get;
                v.get(weapon).ok().map(|c| {
                    let phase = match c.phase {
                        PsiChargePhase::Charging => "charging",
                        PsiChargePhase::Overloaded => "overloaded",
                        PsiChargePhase::Burnout => "burnout",
                    };
                    (c.fraction, phase)
                })
            }),
            active_psi_powers: world
                .borrow::<UniqueView<crate::psi::ActivePsiPowers>>()
                .map(|active| active.0.iter().map(|p| p.name.clone()).collect())
                .unwrap_or_default(),
            seekersense_contacts: world
                .borrow::<UniqueView<crate::psi_seekersense::Seekersense>>()
                .map(|sense| sense.contacts.clone())
                .unwrap_or_default(),
            radar_contacts: world
                .borrow::<UniqueView<crate::psi_radar::Radar>>()
                .map(|radar| radar.contacts.clone())
                .unwrap_or_default(),
            effective_stats: crate::implants::effective_stats(world),
            checked_skills: world
                .borrow::<UniqueView<crate::mission::PlayerInfo>>()
                .is_ok()
                .then(|| crate::scripts::script_util::checked_skill_levels(world)),
            stats: world
                .borrow::<UniqueView<QuestInfo>>()
                .ok()
                .map(|q| q.player_stats().clone()),
            collected_logs: world
                .borrow::<UniqueView<QuestInfo>>()
                .ok()
                .map(|q| q.collected_logs().to_vec())
                .unwrap_or_default(),
            explored_map_locations: world
                .borrow::<UniqueView<QuestInfo>>()
                .ok()
                .map(|q| q.explored_map_locations(self.scene_name()))
                .unwrap_or_default(),
            active_research_template: world
                .borrow::<UniqueView<QuestInfo>>()
                .ok()
                .and_then(|q| q.research().active_template_id()),
        })
    }

    /// Capture the outgoing scene's save data (so its state survives the transition)
    /// and return the context the new mission needs. Must run while the outgoing scene
    /// is still active.
    fn save_active_scene(&mut self, elevator_marker: Option<i32>) -> PreservedSceneState {
        self.active_game_scene.end_level();
        let current_quest_info = self
            .active_game_scene
            .world()
            .borrow::<UniqueView<QuestInfo>>()
            .unwrap()
            .clone();

        let (current_save_data, held_data) = save_load::to_transition_save_data(
            self.active_game_scene.world(),
            self.active_game_scene.script_world(),
            elevator_marker,
        );
        game_log!(
            DEBUG,
            "Saving {} entities to save data",
            current_save_data.all_entities.len()
        );

        save_load::insert_mission_snapshot(
            &mut self.mission_to_save_data,
            self.active_game_scene.scene_name(),
            current_save_data,
        );

        let player_vitals = save_load::capture_player_vitals(self.active_game_scene.world());

        PreservedSceneState {
            quest_info: current_quest_info,
            held_data,
            player_vitals,
            active_psi: self
                .active_game_scene
                .world()
                .borrow::<UniqueView<crate::psi::ActivePsiPowers>>()
                .map(|v| (*v).clone())
                .unwrap_or_default(),
            hazards: self
                .active_game_scene
                .world()
                .borrow::<UniqueView<crate::scripts::radiation::ActiveRadiation>>()
                .map(|v| (*v).clone())
                .unwrap_or_default(),
        }
    }

    /// Start a background transition: save the outgoing scene, spawn the GL-free level
    /// parse on a worker thread, and swap to the loading screen. The loading screen
    /// animates while the parse runs; `update` completes it once the parse finishes.
    fn begin_transition(
        &mut self,
        level_name: String,
        spawn_loc: SpawnLocation,
        entities_to_trigger: Vec<String>,
        vitals_transition: PlayerVitalsTransition,
        elevator_marker: Option<i32>,
    ) {
        // A transition started while one is already in flight would capture the
        // *loading* scene as the outgoing save - wiping quest bits, held items
        // and vitals, and filing a bogus "loading" entry in the mission ledger.
        // Nothing in-game can reach this (the loading scene runs no scripts),
        // but an external caller can, so refuse rather than corrupt.
        // Taken before the refusal below, so a rejected transition cannot leave
        // a cutscene's carried state behind for an unrelated later one.
        let preserved = self.preserved_scene_state.take();
        if self.has_pending_transition() {
            warn!(
                "Ignoring transition to '{}': a level transition is already in flight",
                level_name
            );
            return;
        }
        tracing::info!(
            "[loading-screen] begin_transition -> {} (background parse)",
            level_name
        );
        // A cutscene playing ahead of this transition already captured the scene
        // that queued it; its own empty world is not what should carry forward.
        let PreservedSceneState {
            quest_info,
            held_data,
            mut player_vitals,
            mut hazards,
            mut active_psi,
        } = match preserved {
            Some(preserved) => preserved,
            None => self.save_active_scene(elevator_marker),
        };
        if vitals_transition == PlayerVitalsTransition::InitializeFromDestination {
            player_vitals = None;
            hazards = Default::default();
            active_psi = Default::default();
        }

        // Spawn the GL-free parse off-thread. It owns `Arc`s of the asset-path layer and
        // the global context (gamesys + definitions), all `Send + Sync`, and produces a
        // `Send` `SystemShock2Level`.
        let asset_paths = self.asset_cache.asset_paths_arc();
        let base_path = self.asset_cache.base_path().to_string();
        let global_context = Arc::clone(&self.global_context);
        let parse_name = level_name.clone();
        let parse_handle = thread::spawn(move || {
            Mission::parse(&**asset_paths, &base_path, &parse_name, &global_context)
        });

        // Start the bar at the parsing fill: `begin_transition` runs after this
        // frame's pending-transition block, so a fresh scene's 0.0 would render
        // for one frame before the first checkpoint lands.
        let mut loading_scene = LoadingScene::new();
        loading_scene.set_progress(PROGRESS_PARSING);
        self.set_active_scene(Box::new(loading_scene));
        self.pending_transition = Some(PendingTransition {
            level_name,
            spawn_loc,
            entities_to_trigger,
            quest_info,
            held_data,
            player_vitals,
            hazards,
            active_psi,
            parse_handle,
            frames_shown: 0,
            parse_done_frame: None,
        });
    }

    /// Complete a background transition queued by [`begin_transition`]: join the finished
    /// parse and run the main-thread GPU `build`, then swap to the mission.
    fn finish_transition(&mut self, pending: PendingTransition) {
        tracing::info!(
            "[loading-screen] finish_transition -> {} (parse done, building)",
            pending.level_name
        );
        let level = pending
            .parse_handle
            .join()
            .expect("background level-parse thread panicked");

        let populator: Box<dyn EntityPopulator> = {
            if let Some(save_data) =
                save_load::mission_snapshot(&self.mission_to_save_data, &pending.level_name)
            {
                Box::new(SaveFileEntityPopulator::create(save_data.clone()))
            } else {
                Box::new(MissionEntityPopulator::create(
                    pending.quest_info.difficulty(),
                ))
            }
        };

        let mission = Mission::build(
            level,
            pending.level_name,
            &mut self.asset_cache,
            &mut self.audio_context,
            &self.global_context,
            pending.spawn_loc,
            pending.quest_info,
            populator,
            pending.held_data,
            &self.options,
        );
        save_load::restore_player_vitals(&mission.mission_core.world, pending.player_vitals);
        if let Ok(mut psi) = mission
            .mission_core
            .world
            .borrow::<shipyard::UniqueViewMut<crate::psi::ActivePsiPowers>>()
        {
            *psi = pending.active_psi;
        }
        if let Ok(mut status) = mission
            .mission_core
            .world
            .borrow::<shipyard::UniqueViewMut<crate::scripts::radiation::ActiveRadiation>>()
        {
            *status = pending.hazards;
            status.reset_ambient();
        }
        self.set_active_scene(Box::new(mission));
        self.campaign_completed = false;

        for entity_name in pending.entities_to_trigger {
            self.active_game_scene.queue_entity_trigger(entity_name);
        }
    }

    /// Get access to the world for debugging purposes
    pub fn world(&self) -> &shipyard::World {
        self.active_game_scene.world()
    }

    /// Whether a scene has requested to quit the game (e.g. the main menu's
    /// Quit). Runtimes should observe this and close their window.
    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    /// Whether the retail campaign finale is playing its terminal cutscene.
    /// Clears again when the chain reaches the main menu.
    pub fn campaign_completed(&self) -> bool {
        self.campaign_completed
    }

    /// Whether the active scene wants a 2D mouse cursor (e.g. a menu). Flat
    /// runtimes use this to show the OS cursor and feed `InputContext::pointer`
    /// rather than capturing the mouse for look.
    pub fn wants_pointer(&self) -> bool {
        // The pause menu is pointer-driven in flat presentation, and it is
        // drawn over scenes that otherwise capture the mouse for look.
        self.pending_save_load.is_none()
            && (self.pause_menu.is_open() || self.active_game_scene.wants_pointer())
    }

    /// Whether the in-game pause menu is up (and therefore the simulation is
    /// frozen). Automation reads this to tell "paused" from "stuck".
    pub fn is_paused(&self) -> bool {
        self.pause_menu.is_open()
    }

    /// Whether the grip pose workbench is up (the mission frozen under it).
    pub fn pose_workbench_open(&self) -> bool {
        self.active_game_scene.pose_workbench_open()
    }

    /// Name of the currently active scene (e.g. "medsci1.mis"), tracking
    /// level transitions
    /// Changes on every scene replacement, including reloading the same mission.
    /// Debug clients use this to discard references to the old scene's entities.
    pub fn scene_generation(&self) -> u64 {
        self.scene_generation
    }

    pub fn scene_name(&self) -> &str {
        if self.pending_save_load.is_some() {
            "loading"
        } else {
            self.active_game_scene.scene_name()
        }
    }

    /// Trigger a level transition programmatically (debug/testing lever).
    ///
    /// Mirrors what an in-game `TrapTripLevel` trigger emits when the player
    /// enters its volume: switch to `level_file` at spawn `loc` (a `PropStartLoc`
    /// marker id, or the map default when `None`). `level_file` should be the
    /// mission filename (e.g. "eng1.mis"). This lets an automated tester warp to
    /// any level in isolation instead of having to physically reach each
    /// transition trigger. The switch is deferred (the loading screen renders
    /// first), so `scene_name()` only reflects the new level after subsequent
    /// updates.
    pub fn transition_level(&mut self, level_file: String, loc: Option<i32>) {
        self.handle_global_effect(GlobalEffect::TransitionLevel {
            level_file,
            loc,
            entities_to_trigger: vec![],
            vitals_transition: PlayerVitalsTransition::Preserve,
        });
    }

    /// Save the current game to a named file in the platform's save directory.
    ///
    /// `file` is a bare name (no extension / path separators - validate at the
    /// edge); it resolves through [`save_file_path`]. This is the same
    /// serialization an in-game quicksave performs (`GlobalEffect::Save`) -
    /// active mission, player position/rotation, quest bits, held items, and
    /// exact current/maximum player vitals.
    /// Returns the scene name that was saved so the caller can report it, or
    /// an error when transient locomotion has no collision-valid standing pose.
    pub fn save_game(&mut self, file: String) -> Result<String, SaveGameError> {
        let path = save_file_path(&file);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        self.save_to_file(path.to_string_lossy().into_owned())?;
        Ok(self.active_game_scene.scene_name().to_string())
    }

    /// Load a named game from the platform's save directory,
    /// restoring the active mission, player position/rotation, quest bits, held
    /// items, and exact current/maximum player vitals. The switch is synchronous
    /// (no loading-screen deferral), so the returned scene name already reflects
    /// the restored mission. A missing save leaves the active game unchanged.
    pub fn load_game(&mut self, file: String) -> io::Result<String> {
        self.load_game_at(&save_file_path(&file))
    }

    /// Load a save by path - e.g. a recording's start save, which lives beside
    /// the recording rather than among the named saves.
    pub fn load_game_at(&mut self, path: &Path) -> io::Result<String> {
        self.load_from_file(path.to_string_lossy().into_owned())?;
        Ok(self.scene_name().to_string())
    }

    /// Get access to the debug scene interface if available
    ///
    /// Returns a reference to the current scene as a DebuggableScene trait object
    /// if the scene supports debugging capabilities. This provides access to
    /// entity inspection, raycasting, and other debug functionality.
    ///
    /// Returns None if the current scene doesn't implement DebuggableScene.
    pub fn debug_scene(&self) -> Option<&dyn game_scene::DebuggableScene> {
        self.active_game_scene.as_debuggable()
    }

    /// Get mutable access to the debug scene interface if available
    ///
    /// Returns a mutable reference to the current scene as a DebuggableScene
    /// trait object if the scene supports debugging capabilities. This allows
    /// modifying scene state such as teleporting the player.
    ///
    /// Returns None if the current scene doesn't implement DebuggableScene.
    pub fn debug_scene_mut(&mut self) -> Option<&mut dyn game_scene::DebuggableScene> {
        self.active_game_scene.as_debuggable_mut()
    }

    /// Debug provisioning: instantiate an item template straight into the
    /// player's backpack (see
    /// [`DebuggableScene::spawn_item_for_player`](game_scene::DebuggableScene::spawn_item_for_player)).
    /// Lives on `Game` rather than being reachable through `debug_scene_mut`
    /// because entity creation also needs the game-owned `AssetCache`.
    pub fn debug_spawn_item(
        &mut self,
        template: &game_scene::DebugItemTemplate,
        hand: Option<Handedness>,
    ) -> Result<game_scene::DebugSpawnedItem, String> {
        let asset_cache = &mut self.asset_cache;
        self.active_game_scene
            .as_debuggable_mut()
            .ok_or_else(|| "no debuggable scene available".to_string())?
            .spawn_item_for_player(asset_cache, template, hand)
    }

    /// Resolve the high-detail (`PMNM`) mesh setting from the experimental flags,
    /// falling back to the platform default.
    ///
    /// Two explicit flags rather than one so either direction can be forced
    /// regardless of the default: `high_detail_meshes` forces it on,
    /// `no_high_detail_meshes` forces it off (the A/B lever that proved #1022
    /// on desktop and measured it on Quest).
    fn resolve_high_detail_meshes(features: &HashSet<String>) -> bool {
        if features.contains("no_high_detail_meshes") {
            false
        } else if features.contains("high_detail_meshes") {
            true
        } else {
            dark::high_detail::default_enabled()
        }
    }

    pub fn init(options: GameOptions, bundle_storage: Arc<dyn Storage>) -> Game {
        engine::platform::service_events();
        // Must happen before any model is loaded.
        let high_detail = Self::resolve_high_detail_meshes(&options.experimental_features);
        dark::high_detail::set_enabled(high_detail);
        // `println!` for the same reason as the install summary below: no
        // tracing subscriber runs on desktop or Quest, and this line is the
        // on-device tell-tale that the PMNM gate is open (#1022).
        println!("high-detail (PMNM) meshes: {high_detail}");

        // What data is actually here, decided once and reported before anything
        // mounts it. `println!` rather than `info!`: neither `desktop_runtime`
        // nor `oculus_runtime` installs a tracing subscriber, so an `info!` here
        // is dropped on the desktop and on the Quest - the two places this line
        // is needed most. On Quest it is the only way to tell a
        // wrongly-provisioned headset from a broken build. (ndk-glue redirects
        // stdout into logcat, so `println!` does arrive there.)
        let install = install::probe_data_root();
        println!("{}", install.summary());

        // Fail here rather than several layers down. Without this, an empty data
        // root reaches the mount list and dies inside the archive reader on
        // whichever `.crf` it happens to open first - a stack trace that names a
        // zip path and says nothing about the actual problem.
        //
        // `App::init` routes this case to the missing-assets screen instead, so
        // the player never reaches this panic. It still guards `debug_runtime`
        // and `dark_viewer`, which build a `Game` directly.
        if !install.has_data() {
            panic!("cannot load the game: {}", install.summary());
        }

        perf::set_enabled(options.experimental_features.contains("profile_cpu"));
        println!(
            "SHOCK2QUEST_SIMULATION fixed={} step_hz=60 max_catchup_steps=8",
            options.experimental_features.contains("fixed_simulation")
        );
        let upgraded_terrain = options.upgraded_terrain_enabled();
        println!("upgraded terrain textures: {upgraded_terrain}");
        let asset_paths = game_asset_mounts_with_terrain(bundle_storage.clone(), upgraded_terrain);
        // Global items
        let base_path = paths::data_root().to_string_lossy().into_owned();
        let mut asset_cache = AssetCache::new(base_path, asset_paths);
        engine::platform::service_events();

        // TODO: Start ffmpeg stuff
        #[cfg(feature = "ffmpeg")]
        engine_ffmpeg::init().unwrap();

        let (properties, links, links_with_data) = dark::properties::get();
        engine::platform::service_events();

        // Through the asset paths, like the missions and motiondb: on a 25AE
        // install the gamesys lives inside `sshock2.kpf`.
        let game_reader = asset_cache.get_raw_reader("shock2.gam").unwrap_or_else(|| {
            panic!(
                "cannot load the game: shock2.gam not found in the mounted data ({})",
                install.summary()
            )
        });

        let _strings = asset_cache.get(&STRINGS_IMPORTER, "objname.str");

        // vhot logging:
        // let atek_file = File::open(resource_path("res/obj/ar15_w.bin")).unwrap();
        // let mut atek_reader = BufReader::new(atek_file);
        // let header = ss2_bin_header::read(&mut atek_reader);
        // let obj = ss2_bin_obj_loader::read(&mut atek_reader, &header);

        let gamesys = gamesys::read(
            &mut *game_reader.borrow_mut(),
            &links,
            &links_with_data,
            &properties,
        );
        engine::platform::service_events();

        // Likewise: 25AE moves this to `data/res/mschema/motiondb.bin`.
        let motiondb_reader = asset_cache
            .get_raw_reader("motiondb.bin")
            .expect("motiondb.bin should be present in the mounted data");
        let motiondb = MotionDB::read(&mut *motiondb_reader.borrow_mut());
        engine::platform::service_events();

        let mut audio_context = AudioContext::new();

        let global_context = GlobalContext {
            links,
            links_with_data,
            properties,
            motiondb,
            gamesys,
        };

        // TEST: Load all missions
        // Load all missions:
        // for _x in 0..100 {
        //     let all_missions = vec![
        //         "earth.mis",
        //         "station.mis",
        //         "medsci1.mis",
        //         "medsci2.mis",
        //         "eng1.mis",
        //         "eng2.mis",
        //         "hydro1.mis",
        //         "hydro2.mis",
        //         "hydro3.mis",
        //         "ops1.mis",
        //         "ops2.mis",
        //         "ops3.mis",
        //         "ops4.mis",
        //         "rec1.mis",
        //         "rec2.mis",
        //         "rec3.mis",
        //         "command1.mis",
        //         "command2.mis",
        //         "rick1.mis",
        //         "rick2.mis",
        //         "rick3.mis",
        //         "rick3.mis",
        //         "many.mis",
        //         "shodan.mis",
        //     ];

        //     for mission in all_missions {
        //         warn!("Loading mission: {}", mission);
        //         let _ = Mission::load(
        //             mission.to_owned(),
        //             &mut asset_cache,
        //             &mut audio_context,
        //             &global_context,
        //             None,
        //             QuestInfo::new(),
        //         );
        //     }
        // }

        let SceneInitResult {
            played,
            scene: active_game_scene,
            mission_save_data: mission_to_save_data,
        } = create_initial_scene(
            &mut asset_cache,
            &mut audio_context,
            &global_context,
            &options,
        );
        engine::platform::service_events();

        // log_entities_with_link(&active_mission.world, |link| {
        //     matches!(link, Link::AIWatchObj(_))
        // });
        // panic!();

        // log_property::<PropSignalType>(&active_mission.world);
        // panic!();

        // log_entity(
        //     &active_mission.world,
        //     **(&active_mission.template_to_entity_id.get(&365).unwrap()),
        // );
        // panic!();

        Game {
            asset_cache,
            audio_context,
            active_game_scene,
            scene_generation: 0,
            pending_transition: None,
            pending_save_load: None,
            preserved_scene_state: None,
            global_context: Arc::new(global_context),
            last_env_sound: None,
            environmental_aux: Default::default(),
            options,
            mission_to_save_data,
            should_quit: false,
            campaign_completed: false,
            pause_menu: pause_menu::PauseMenu::new(),
            menu_hold: input::MenuHold::default(),
            weapon_buttons: Default::default(),
            handheld_input: Default::default(),
            menu_hold_ring: scenes::cutscene_skip::RingArt::default(),
            time_suspended: std::time::Duration::ZERO,
            scene_total: std::time::Duration::ZERO,
            played,
            simulation_clock: fixed_step::FixedStepClock::new(
                std::num::NonZeroU32::new(60).unwrap(),
                std::num::NonZeroU32::new(8).unwrap(),
            ),
            simulation_input: Default::default(),
            simulation_focused: true,
            session_focused: true,
            hit_feedback: hit_feedback::HitFeedback::new(),
            head_pose: (
                vec3(0.0, player_eye_height_for(false) / dark::SCALE_FACTOR, 0.0),
                Quaternion::new(1.0, 0.0, 0.0, 0.0),
            ),
            input_recorder: None,
            recording_badge: hud::RecordingBadge::default(),
            view_extents: hit_feedback::DEFAULT_VIEW_EXTENTS,
            free_camera: free_camera::FreeCamera::new(),
            free_camera_view_fixup: None,
        }
    }

    pub fn update(
        &mut self,
        time: &Time,
        input_context: &input_context::InputContext,
        actions: &mut input::InputActionState,
    ) {
        let _profile = perf::scope(perf::Phase::GameUpdate);
        // Record the raw input first, ahead of every early return, so a
        // replay feeds `update` exactly what the runtime did.
        if actions.just_triggered(input::InputAction::ToggleInputRecording) {
            self.toggle_input_recording();
        }
        if let Some(recorder) = &mut self.input_recorder {
            let frame = input::recording::RecordedFrame::capture(time, input_context, actions);
            if let Err(error) = recorder.record(&frame) {
                warn!("input recording stopped: {error}");
                self.input_recorder = None;
            }
        }
        let calibrated_input = glove_fit::calibrated_input(
            input_context,
            self.options.presentation_mode,
            matches!(
                self.active_game_scene.scene_name(),
                "debug_gloves" | "debug_psi_fit"
            ),
            dev_params::get(dev_params::GLOVE_FORWARD_CM),
        );
        let input_context = &calibrated_input;
        let span = span!(Level::INFO, "update");
        let _enter = span.enter();
        let delta_time = time.elapsed.as_secs_f32();
        self.scene_total = self.scene_time(time).total;
        // Discard unconsumed output before every early return (pause/loading).
        // A short feedback pulse belongs only to the frame that requested it.
        haptics::take(self.world());
        trace!("delta_time: {}", delta_time);

        // Publish the simulation clock for the diagnostics ring buffers
        // (audio log / message trace), so their entries can be stamped
        // without threading `Time` through every record site.
        let diagnostic_time = if self
            .options
            .experimental_features
            .contains("fixed_simulation")
        {
            self.simulation_clock.total()
        } else {
            self.scene_total
        };
        audio_log::set_sim_time(diagnostic_time.as_secs_f64());

        // The hit tint decays on *wall* time, ahead of every early return in
        // this function: a hit taken as the player opens the pause menu or
        // starts a level transition must fade out on its own rather than hang
        // frozen at full strength until the simulation resumes.
        self.head_pose = (input_context.head.position, input_context.head.rotation);
        self.hit_feedback.update(delta_time);

        if let Some(pending) = self.pending_save_load.as_mut() {
            // Animate only the loading UI; the retained world must not age on failure.
            self.time_suspended += time.elapsed;
            self.simulation_input.clear();
            actions.clear_triggered();
            self.audio_context.set_scene_paused(true);
            self.audio_context.reap_finished_sounds();
            pending.frames_shown += 1;
            if pending.parse_done_frame.is_none() && pending.worker.is_finished() {
                pending.parse_done_frame = Some(pending.frames_shown);
            }
            pending.scene.set_progress(transition_progress(
                pending.frames_shown,
                pending.parse_done_frame,
            ));
            pending.scene.update(
                time,
                input_context,
                &mut self.asset_cache,
                &self.options,
                vec![],
            );
            if transition_ready(pending.frames_shown, pending.parse_done_frame) {
                let pending = self.pending_save_load.take().unwrap();
                let result = pending
                    .worker
                    .join()
                    .unwrap_or_else(|_| Err(io::Error::other("Save mission parse failed")));
                match result {
                    Ok((save, level)) => {
                        self.restore_save(pending.path, save, level);
                        self.close_pause_menu(true);
                    }
                    Err(error) => {
                        warn!("Unable to load '{}': {error}", pending.path);
                        // Quest captures stdout without a tracing subscriber.
                        println!(
                            "SHOCK2QUEST_LOAD_FAILED path={} error={error}",
                            pending.path
                        );
                        if self.pause_menu.is_open() {
                            self.pause_menu.show_load_failure(error.kind());
                        } else {
                            self.active_game_scene.on_load_failed(error.kind());
                            self.apply_scene_effects(vec![Effect::ShowMessage {
                                text: save_load::load_failure_message(error.kind())
                                    .replace('\n', " "),
                            }]);
                        }
                    }
                }
                self.audio_context
                    .set_scene_paused(self.pause_menu.suspends_scene());
            }
            return;
        }

        // The free camera is consumed here rather than dispatched as an
        // `Effect`, for the same reason `TogglePauseMenu` is: it is `Game`'s
        // own render-layer state and deliberately changes nothing in the
        // world. The gate is enforced here too - once, for every runtime and
        // for HTTP injection alike, so no input path can drift from the rule
        // that the toggle is inert until the Developer screen enables it.
        self.free_camera.sync_gate();
        if free_camera::FreeCamera::is_enabled() {
            // The chord IS the right hand's own two face buttons, and a chord
            // is pressed one button at a time - so without this the press on
            // the way to A+B would first open the cyber interface. Arming the
            // developer toggle costs that hand its contextual buttons; nothing
            // else can reach them anyway while the camera is being flown.
            actions.suppress(input::InputAction::RightHandLowerButton);
            actions.suppress(input::InputAction::RightHandUpperButton);
            if actions.just_triggered(input::InputAction::ToggleFreeCamera) {
                self.free_camera.toggle();
            }
        }

        // Drive a background transition: the loading screen animates while the parse
        // runs on its worker thread. Once the parse has finished AND the loading screen
        // has shown for its minimum, run the main-thread build and swap to the mission.
        if let Some(pending) = self.pending_transition.as_mut() {
            pending.frames_shown += 1;
            if pending.parse_done_frame.is_none() && pending.parse_handle.is_finished() {
                pending.parse_done_frame = Some(pending.frames_shown);
            }
            let progress = transition_progress(pending.frames_shown, pending.parse_done_frame);
            let ready = transition_ready(pending.frames_shown, pending.parse_done_frame);
            if ready {
                let pending = self.pending_transition.take().unwrap();
                self.finish_transition(pending);
            } else if let Some(scene) = self
                .active_game_scene
                .as_any_mut()
                .and_then(|scene| scene.downcast_mut::<LoadingScene>())
            {
                scene.set_progress(progress);
            }
        }

        // Split the raw Menu button into the actions it can mean, before
        // either is looked at below.
        self.resolve_menu_button(time.elapsed, actions);

        // The pause menu is a Game-level overlay, so its toggle is consumed
        // here instead of being dispatched into the scene: while paused the
        // scene is not updated at all, so a scene-routed effect could never
        // close the menu again.
        self.update_pause_menu(time, input_context, actions);
        let workbench = self.active_game_scene.pose_workbench_open();
        let scene_suspended = self.pause_menu.suspends_scene()
            || workbench
            || (self
                .options
                .experimental_features
                .contains("fixed_simulation")
                && !self.simulation_focused);
        self.audio_context.set_scene_paused(scene_suspended);
        self.audio_context.reap_finished_sounds();
        if scene_suspended {
            self.simulation_input.clear();
            self.active_game_scene.cancel_transient_input();
            self.weapon_buttons.cancel(self.active_game_scene.world());
            self.handheld_input.cancel();
            // Paused: the scene is not updated (nothing simulates, and
            // `VirtualHand` is never advanced, so hands are inert but keep
            // whatever they were holding). It is still *rendered* every frame
            // by `render`/`render_per_eye` - in VR the world must never stop
            // drawing.
            //
            // Nothing simulated, so nothing aged: bank this frame's wall time
            // as suspended rather than letting it reach the scene's clock.
            // Without this a minute spent in the menu expires every AI deadline
            // and jumps every total-time-driven animation the moment the world
            // comes back.
            self.time_suspended += time.elapsed;
            // The grip pose workbench holds the world still like the pause
            // menu, but owns the hands - unless the pause menu or a system
            // overlay is over it, which holds its controls released.
            if workbench
                && workbench_owns_input(self.pause_menu.suspends_scene(), self.session_focused)
            {
                self.active_game_scene
                    .update_pose_workbench(time.elapsed, input_context, actions);
            } else if workbench {
                self.active_game_scene.hold_pose_workbench();
            }
            actions.clear_triggered();
            return;
        }
        let time = &self.scene_time(time);

        // Convert triggered actions into effects; triggered actions are
        // consumed here so injected actions (e.g. from the debug runtime)
        // apply exactly once.
        let allowed = self.pause_is_allowed() && !self.active_game_scene.wants_pointer();
        let (handheld_context, mut action_effects, captured_lower) = self.handheld_input.update(
            self.active_game_scene.world(),
            self.active_game_scene.active_world_panel(),
            actions,
            input_context,
            time.elapsed,
            allowed && self.options.presentation_mode == PresentationMode::Vr,
        );
        let input_context = &handheld_context;
        action_effects.extend(self.weapon_buttons.update(
            self.active_game_scene.world(),
            actions,
            time.elapsed,
            allowed,
            free_camera::FreeCamera::is_enabled(),
        ));
        action_effects.extend(input::ActionDispatcher::dispatch(actions, input_context));
        actions.clear_triggered();
        let jump_button_held = (!captured_lower[0]
            && actions.is_held(input::InputAction::LeftHandLowerButton))
            || (!captured_lower[1] && actions.is_held(input::InputAction::RightHandLowerButton));
        let with_jump_button;
        let input_context = if jump_button_held {
            with_jump_button = input_context::InputContext {
                jump_button_held,
                ..input_context.clone()
            };
            &with_jump_button
        } else {
            input_context
        };

        // Fly the detached camera, then withhold the channels it consumed from
        // the scene so the pawn does not sleepwalk off while the sticks are
        // flying. Everything else in the context still reaches the scene: the
        // body can be looked at, damaged and scripted as usual - it just does
        // not walk. Done here, in the one place the scene is updated, so no
        // runtime has to know the camera exists.
        self.free_camera
            .fly(time, input_context, self.options.presentation_mode);
        let withheld;
        let input_context = if self.free_camera.consumes_locomotion() {
            withheld = free_camera::without_locomotion(input_context);
            &withheld
        } else {
            input_context
        };

        perf::active_elapsed(time.elapsed);
        if self
            .options
            .experimental_features
            .contains("fixed_simulation")
        {
            self.simulation_input.push(input_context, action_effects);
            // Keep unconsumed ticks pending if a load interrupts this batch.
            // A local clock lets scene updates borrow Game while advancing lazily.
            let mut clock = self.simulation_clock.clone();
            for tick in clock.advance(time.elapsed) {
                let (input, effects) = self.simulation_input.next(input_context);
                self.update_scene_tick(&tick, &input, effects);
                // A load, or the grip pose workbench freezing the scene, ends
                // the batch; the rest of its ticks stay pending.
                if self.pending_save_load.is_some() || self.active_game_scene.pose_workbench_open()
                {
                    break;
                }
            }
            self.simulation_clock = clock;
        } else {
            self.update_scene_tick(time, input_context, action_effects);
        }
    }

    fn update_scene_tick(
        &mut self,
        time: &Time,
        input_context: &input_context::InputContext,
        action_effects: Vec<Effect>,
    ) {
        if self.active_game_scene.is_pausable() {
            self.played += time.elapsed;
        }
        audio_log::set_sim_time(time.total.as_secs_f64());
        // Update the scene (handles movement, physics, collision, teleport internally)
        let effects = self.active_game_scene.update(
            time,
            input_context,
            &mut self.asset_cache,
            &self.options,
            action_effects,
        );

        // A live scale/stance change must also move eye-attached render layers.
        if input_context.tracking.is_some() {
            let mut rendered_input = input_context.clone();
            vr_tracking::TrackingTransform::rebase_input(
                &mut rendered_input,
                self.player_center_above_floor(),
                self.player_eye_cap_above_center(),
            );
            self.head_pose = (rendered_input.head.position, rendered_input.head.rotation);
        }

        let audio_profile = perf::scope(perf::Phase::Audio);
        // `time` is the player's clock; world sounds follow the scene's
        // slowed world clock.
        let audio_rate = time::world_audio_rate(
            self.active_game_scene.world_time_scale(),
            dev_params::get(dev_params::SLOW_TIME_AUDIO_FLOOR),
        );
        self.audio_context.set_world_rate(audio_rate);
        // Handle ambient audio
        let ambient_state = self.active_game_scene.ambient_audio_state();
        self.environmental_aux.update(
            ambient_state
                .as_ref()
                .and_then(|state| state.environmental_cue.as_ref()),
            // Aux layers play at the world rate, so schedule them on audio
            // time or a slowed sample is cut off by the next one.
            if audio_rate < 1.0 {
                time.elapsed.mul_f32(audio_rate)
            } else {
                time.elapsed
            },
            &self.global_context.gamesys.sound_schema,
            &mut self.asset_cache,
            &mut self.audio_context,
        );
        let player_pose = self
            .active_game_scene
            .world()
            .borrow::<UniqueView<PlayerInfo>>()
            .ok()
            .map(|player_info| (player_info.pos, player_info.rotation));
        let listener_position = ambient_state
            .as_ref()
            .map(|state| state.player_position)
            .or_else(|| player_pose.map(|pose| pose.0))
            .unwrap_or(vec3(0.0, 0.0, 0.0));
        let player_rotation = player_pose
            .map(|pose| pose.1)
            .unwrap_or_else(|| Quaternion::new(1.0, 0.0, 0.0, 0.0));
        let (left_ear_position, right_ear_position) = listener_ear_positions(
            listener_position,
            player_rotation,
            input_context.head.rotation,
        );

        let ambient_sounds = if let Some(state) = ambient_state {
            if let Some(cue) = state.music_cue {
                // Markers contain bare theme names. Re-supply while inside so a
                // newly loaded song also receives the same theme as the old one.
                // SongPlayer retains it after the player leaves the marker.
                self.audio_context
                    .set_background_music_cue(format!("theme {}", cue.to_ascii_lowercase()));
            }

            if let Some(cue_schema) = state.environmental_cue {
                self.update_env_sound_if_necessary(cue_schema.schema);
            } else {
                self.audio_context.stop_environmental_sound();
                self.last_env_sound = None;
            }

            state
                .ambient_emitters
                .into_iter()
                .filter_map(|(id, position, schema_name)| {
                    let asset_name = self.resolve_schema(&schema_name);
                    let maybe_audio_clip = self
                        .asset_cache
                        .get_opt(&AUDIO_IMPORTER, &format!("{asset_name}.wav"));
                    maybe_audio_clip.map(|clip| (id, position, clip.clone()))
                })
                .collect::<Vec<(EntityId, Vector3<f32>, Rc<AudioClip>)>>()
        } else {
            self.audio_context.stop_environmental_sound();
            self.last_env_sound = None;
            Vec::new()
        };

        let world = self.active_game_scene.world();
        self.audio_context.update(
            left_ear_position,
            right_ear_position,
            ambient_sounds,
            |entity_id| util::get_entity_position(world, entity_id),
        );

        drop(audio_profile);
        self.apply_scene_effects(effects);
    }

    /// The clock the active scene sees: wall time with every suspended frame
    /// taken back out, so simulation time stops while the pause menu is up.
    /// `elapsed` is untouched - a suspended frame never reaches the scene at
    /// all, so its delta is never applied.
    fn scene_time(&self, time: &Time) -> Time {
        Time {
            elapsed: time.elapsed,
            total: time.total.saturating_sub(self.time_suspended),
        }
    }

    /// Seconds on the clock every runtime renders with
    /// (`EngineRenderContext::time`): the world clock, so animated textures
    /// (held items' included) slow with `world_time_scale` and stop while
    /// paused. Scenes without one (menus, loading) use the scene clock, as
    /// does a save load in flight, which renders its loading scene.
    pub fn render_time(&self) -> f32 {
        self.pending_save_load
            .is_none()
            .then(|| self.active_game_scene.world_time())
            .flatten()
            .unwrap_or(self.scene_total)
            .as_secs_f32()
    }

    /// Whether the pause menu is allowed to be up right now.
    ///
    /// Frontend screens are already system UI with their own way out; a dead
    /// player belongs to the game-over screen, which owns that moment; and a
    /// level transition in flight owns the scene swap, so pausing over the
    /// loading screen would only hide it.
    fn pause_is_allowed(&self) -> bool {
        !self.has_pending_transition()
            && self.active_game_scene.is_pausable()
            && self.player_is_alive()
    }

    /// The debrief page for `text_key`, from `res/strings/CHARGEN.STR`.
    /// `None` when the table or the page is missing or blank.
    fn debrief_page(&mut self, text_key: &str) -> Option<String> {
        let strings = self
            .asset_cache
            .get_opt(&STRINGS_IMPORTER, CHARGEN_STRINGS)?;
        crate::player_stats::debrief_text(&strings, text_key)
    }

    /// The debrief page on screen right now, for debug introspection: the
    /// active scene is the debrief screen exactly while one is showing.
    pub fn active_debrief_text(&self) -> Option<&str> {
        self.active_game_scene.debrief_text()
    }

    fn player_is_alive(&self) -> bool {
        // Scenes without the life-state unique (the debug scenes) have no death
        // to be in, so they count as alive.
        self.active_game_scene
            .world()
            .borrow::<UniqueView<PlayerLifeState>>()
            .map(|state| state.is_alive())
            .unwrap_or(true)
    }

    /// Turn the raw left Menu button into what its press meant: a short press
    /// jacks in or out of the cyber interface (what the left face button used
    /// to do), a hold of [`input::MENU_LONG_PRESS`] opens the pause menu.
    ///
    /// Both arrive as ordinary triggered actions, so every path below - the
    /// pause toggle here, the dispatcher's `ToggleUseMode` - stays unaware
    /// that one button fed it. Run before the pause menu is updated, and
    /// before the suspended-scene early return, so a button released inside
    /// the pause menu is still accounted for.
    fn resolve_menu_button(
        &mut self,
        elapsed: std::time::Duration,
        actions: &mut input::InputActionState,
    ) {
        // Where the pause menu cannot open - a frontend screen, a transition in
        // flight, a dead player - the hold means nothing, so it is not run at
        // all: no ring promising a menu that will not come, and no long press
        // minted for `update_pause_menu` to drop. (The cutscene player is one
        // of these, and draws this very ring for its own hold-to-skip.)
        if !self.pause_is_allowed() {
            self.menu_hold.cancel();
            return;
        }
        if actions.just_triggered(InputAction::MenuButton) {
            self.menu_hold.press();
        }
        // A single-shot injection (`/v1/input/action`) triggers and releases in
        // one frame, so it lands here as a short press - the button's ordinary
        // meaning.
        let press = if actions.is_held(InputAction::MenuButton) {
            self.menu_hold.tick(elapsed)
        } else {
            self.menu_hold.release()
        };
        let resolved = match press {
            // The pause menu swallows the scene's actions while it is up, so
            // its own button must close it rather than emit an interface
            // toggle nothing would ever see.
            input::MenuPress::Short if self.pause_menu.is_open() => {
                Some(InputAction::TogglePauseMenu)
            }
            // ...and the grip pose workbench, which suspends the scene too.
            input::MenuPress::Short if self.active_game_scene.pose_workbench_open() => {
                Some(InputAction::ToggleGripPoseTool)
            }
            input::MenuPress::Short => Some(InputAction::ToggleUseMode),
            input::MenuPress::Long => Some(InputAction::TogglePauseMenu),
            input::MenuPress::None => None,
        };
        if let Some(action) = resolved {
            actions.trigger(action);
            // Released straight away: what the Menu button synthesizes is an
            // EDGE, and neither of these has a Quest binding to deliver the
            // release that would otherwise clear the latch - it would sit in
            // the held set for the rest of the session.
            actions.release(action);
        }
    }

    /// Freeze the opt-in simulation while the runtime cannot receive input.
    /// The runtime also resets its elapsed-time origin on focus transitions.
    pub fn set_simulation_focus(&mut self, focused: bool) {
        self.session_focused = focused;
        if !self
            .options
            .experimental_features
            .contains("fixed_simulation")
        {
            return;
        }
        self.simulation_focused = focused;
        self.simulation_input.clear();
        if !focused {
            self.active_game_scene.cancel_transient_input();
            self.cancel_menu_hold();
        }
    }

    /// Forget any Menu button press in flight, deciding neither a short press
    /// nor a long one.
    ///
    /// For a runtime whose session restarted (a doff/don): OpenXR stops
    /// reporting edges for an inactive action, so the release of a button that
    /// is still physically down never arrives - and an accumulating hold would
    /// then pause the game on its own the moment focus came back. Releasing it
    /// instead would mint the short press nobody made.
    pub fn cancel_menu_hold(&mut self) {
        self.simulation_input.clear();
        self.menu_hold.cancel();
        throwing::cancel_tracking(self.active_game_scene.world());
        self.weapon_buttons.cancel(self.active_game_scene.world());
        self.handheld_input.cancel();
    }

    /// Apply the pause toggle and, while open, drive the overlay.
    fn update_pause_menu(
        &mut self,
        time: &Time,
        input_context: &input_context::InputContext,
        actions: &input::InputActionState,
    ) {
        self.pause_menu.poll_release(input_context);

        if !self.pause_is_allowed() {
            // Also covers a menu that was up when the scene stopped being
            // pausable (the player died, a transition started): close rather
            // than strand the player on a panel over a screen that has taken
            // over. The toggle itself is left unhandled - i.e. ignored.
            self.close_pause_menu(false);
            return;
        }

        // `just_triggered` is a rising edge by construction (mappers trigger on
        // key/button down), so holding the menu button cannot re-toggle.
        if actions.just_triggered(InputAction::TogglePauseMenu)
            && !self.pause_menu.is_horde_report()
        {
            if self.pause_menu.is_open() {
                self.close_pause_menu(false);
            } else {
                self.open_pause_menu();
            }
        }

        if !self.pause_menu.is_open() {
            return;
        }

        let mut pause_input = input_context.clone();
        pause_input.shift_rig(self.roomscale_offset());
        let action = self.pause_menu.update(
            time.elapsed,
            &pause_input,
            &mut self.asset_cache,
            &self.options,
        );
        self.pause_menu
            .pump_sfx(&mut self.asset_cache, &mut self.audio_context);
        match action {
            Some(PauseAction::ContinueHorde) => {
                self.close_pause_menu(true);
                self.apply_scene_effects(vec![Effect::ContinueHorde]);
            }
            Some(PauseAction::Resume) => self.close_pause_menu(true),
            Some(PauseAction::SaveSelectedGame) => {
                if let Some(path) = self.pause_menu.selected_save_path() {
                    match self.save_to_file(path.to_string_lossy().into_owned()) {
                        Ok(()) => self.pause_menu.show_save_result(Some(self.save_metadata())),
                        Err(error) => {
                            warn!("Unable to save from pause menu: {error}");
                            self.pause_menu.show_save_result(None);
                        }
                    }
                }
            }
            Some(PauseAction::LoadSelectedGame) => {
                if let Some(path) = self.pause_menu.selected_save_path()
                    && self.close_pose_workbench()
                {
                    self.begin_save_load(path.to_string_lossy().into_owned());
                }
            }
            Some(PauseAction::QuitToMainMenu) if self.close_pose_workbench() => {
                // Keep the overlay open through the swap so the new menu
                // inherits its placement before the pause session ends.
                self.handle_global_effect(GlobalEffect::ShowMainMenu);
                self.close_pause_menu(true);
            }
            // A cheat acts on the paused scene and leaves the overlay up, so
            // several can be fired before resuming. The page describes what a
            // row does; turning that into an effect is the host's job.
            Some(PauseAction::Cheat(action)) => {
                let effect = match action {
                    CheatAction::Rain(template_ids) => Effect::RainItems {
                        template_ids: template_ids.to_vec(),
                    },
                    CheatAction::Alertness { level, pin } => {
                        Effect::SetAllAIAlertness { level, pin }
                    }
                    CheatAction::MaxStats => Effect::MaxPlayerStats,
                    CheatAction::MaxAlcohol => Effect::MaxPlayerAlcohol,
                    CheatAction::ClearAlcohol => Effect::ClearPlayerAlcohol,
                    CheatAction::StartHordeWave => Effect::StartHordeWave {
                        wave: dev_params::get(dev_params::HORDE_START_WAVE) as u32,
                    },
                    CheatAction::AddRadiation | CheatAction::AddToxin => Effect::AddPlayerHazard {
                        toxin: action == CheatAction::AddToxin,
                        amount: 10.0,
                    },
                    CheatAction::GripPoseTool => Effect::ToggleGripPoseTool,
                    CheatAction::ClearExposure => Effect::Multiple(vec![
                        Effect::ClearHazard { toxin: false },
                        Effect::ClearHazard { toxin: true },
                    ]),
                };
                self.apply_scene_effects(Effect::flatten(vec![effect]));
            }
            // Nothing, or a Quit the workbench's failed save refused.
            Some(PauseAction::QuitToMainMenu) | None => {}
        }
    }

    fn close_pause_menu(&mut self, after_click: bool) {
        if after_click {
            self.pause_menu.close_after_click();
        } else {
            self.pause_menu.close();
        }
        self.pause_menu.stop_sfx(&mut self.audio_context);
    }

    fn open_pause_menu(&mut self) {
        // Taking over the screen suspends the flat metagame (Tab/MFD) mode, so
        // the player is not left with a cursor-driven overlay under the pause
        // panel.
        self.apply_scene_effects(vec![Effect::CloseUseMode]);
        throwing::cancel_tracking(self.active_game_scene.world());
        self.pause_menu.open();
    }

    /// Leaving the mission from the pause menu closes the grip pose
    /// workbench first: closing saves a staged capture. Whether it closed: a
    /// failed save keeps it open (with its error), and the mission with it.
    fn close_pose_workbench(&mut self) -> bool {
        if self.pose_workbench_open() {
            self.apply_scene_effects(vec![Effect::ToggleGripPoseTool]);
        }
        !self.pose_workbench_open()
    }

    /// Hand effects to the active scene, forwarding whatever global effects
    /// come back. Used by the ordinary update and by the pause overlay alike:
    /// `handle_effects` stays callable while the scene's `update` is skipped,
    /// which is what lets the overlay act on the scene underneath it.
    fn apply_scene_effects(&mut self, effects: Vec<Effect>) {
        let _profile = perf::scope(perf::Phase::Effects);
        let global_effects = self.active_game_scene.handle_effects(
            effects,
            &self.global_context,
            &self.options,
            &mut self.asset_cache,
            &mut self.audio_context,
        );
        for effect in global_effects {
            self.handle_global_effect(effect);
        }
    }

    /// Start a recording (saving the game beside it to replay from), or
    /// finish the active one.
    fn toggle_input_recording(&mut self) {
        let message = match self.input_recorder.take() {
            Some(recorder) => match recorder.finish() {
                Ok(path) => format!("Recording saved: {}", path.display()),
                Err(error) => format!("Recording failed: {error}"),
            },
            None => match self.start_input_recording() {
                Ok(()) => "Recording input".to_owned(),
                Err(error) => format!("Recording failed: {error}"),
            },
        };
        info!("{message}");
        self.apply_scene_effects(vec![Effect::ShowMessage { text: message }]);
    }

    fn start_input_recording(&mut self) -> Result<(), String> {
        use input::recording::{
            InputRecorder, RECORDING_VERSION, RecordingHeader, recordings_directory,
        };
        // The pause menu is not saved, so a replay could not start paused.
        if self.pause_menu.is_open() {
            return Err("close the pause menu first".to_owned());
        }
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let name = format!("rec-{millis}");
        let directory = recordings_directory();
        let save = format!("{name}.sav");
        self.save_to_file(directory.join(&save).to_string_lossy().into_owned())
            .map_err(|error| error.to_string())?;
        let mut experimental: Vec<String> =
            self.options.experimental_features.iter().cloned().collect();
        experimental.sort();
        let header = RecordingHeader {
            version: RECORDING_VERSION,
            scene: self.active_game_scene.scene_name().to_owned(),
            save,
            presentation: self.options.presentation_mode,
            experimental,
            glove_forward_cm: dev_params::get(dev_params::GLOVE_FORWARD_CM),
        };
        let recorder = InputRecorder::create(&directory.join(format!("{name}.jsonl")), &header)
            .map_err(|error| error.to_string())?;
        self.input_recorder = Some(recorder);
        Ok(())
    }

    fn save_to_file(&self, file_name: String) -> Result<(), SaveGameError> {
        let scene_name = self.active_game_scene.scene_name();
        if scenes::debug_scene_names().any(|name| name.eq_ignore_ascii_case(scene_name)) {
            return Err(SaveGameError {
                error_code: "unsupported_scene",
                reason: format!(
                    "Cannot save debug scene '{scene_name}': generated scenes have no mission file to reload"
                ),
                player_pose: None,
            });
        }
        let save_data = self.build_save_data()?;
        // The save directory may not exist yet on a fresh
        // install - a quicksave must create it rather than fail (and a failure
        // must not take the game down).
        let path = Path::new(&file_name);
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent).map_err(|error| SaveGameError {
                error_code: "save_io_error",
                reason: format!("unable to create '{}': {}", parent.display(), error),
                player_pose: None,
            })?;
        }
        // Replace the slot only after a complete write, so a full disk preserves the previous save.
        let temporary = path.with_extension("sav.tmp");
        let result = (|| -> io::Result<()> {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&temporary)?;
            save_data.write(&mut file)?;
            file.sync_all()?;
            drop(file);
            std::fs::rename(&temporary, path)
        })();
        if let Err(error) = result {
            let _ = std::fs::remove_file(&temporary);
            return Err(SaveGameError {
                error_code: "save_io_error",
                reason: format!("unable to write '{}': {}", path.display(), error),
                player_pose: None,
            });
        }
        println!(
            "SHOCK2QUEST_SAVE path={} mission={scene_name}",
            path.display()
        );
        Ok(())
    }

    fn begin_save_load(&mut self, path: String) {
        if self.has_pending_transition() {
            return;
        }
        let mut scene = LoadingScene::new();
        scene.set_progress(PROGRESS_PARSING);
        let anchor = if self.pause_menu.is_open() {
            Some(self.pause_menu.panel_anchor())
        } else {
            self.active_game_scene.frontend_panel_anchor()
        };
        if let Some(anchor) = anchor {
            *scene.frontend_panel_anchor().unwrap() = anchor.clone();
        }
        let assets = self.asset_cache.asset_paths_arc();
        let base_path = self.asset_cache.base_path().to_owned();
        let context = Arc::clone(&self.global_context);
        let worker_path = path.clone();
        let worker = thread::spawn(move || {
            parse_saved_mission(Path::new(&worker_path), &**assets, &base_path, &context)
        });
        throwing::cancel_tracking(self.active_game_scene.world());
        self.active_game_scene.cancel_transient_input();
        self.weapon_buttons.cancel(self.active_game_scene.world());
        self.pending_save_load = Some(PendingSaveLoad {
            path,
            scene,
            worker,
            frames_shown: 0,
            parse_done_frame: None,
        });
    }

    fn load_from_file(&mut self, file_name: String) -> io::Result<()> {
        let (save, level) = parse_saved_mission(
            Path::new(&file_name),
            self.asset_cache.asset_paths(),
            self.asset_cache.base_path(),
            &self.global_context,
        )?;
        self.restore_save(file_name, save, level);
        Ok(())
    }

    fn restore_save(
        &mut self,
        file_name: String,
        save_data: SaveData,
        level: dark::mission::SystemShock2Level,
    ) {
        let played = save_data.metadata.played;
        let was_crouched = save_data.global_data.is_crouched;
        let (mut mission, level_map) = build_mission_from_save_data(
            level,
            save_data,
            &mut self.asset_cache,
            &mut self.audio_context,
            &self.global_context,
            &self.options,
        );
        // The saved position is the standing-equivalent center (see
        // GlobalData) and the player was created standing there; re-applying
        // the crouch drops the capsule back into the saved crouched pose
        // (e.g. inside a crawlspace the standing capsule wouldn't fit).
        if was_crouched {
            mission.mission_core.restore_saved_crouch();
        }
        self.set_active_scene(Box::new(mission));
        self.mission_to_save_data = level_map;
        self.played = played;
        self.campaign_completed = false;
        // A load replaces the world wholesale, so any transition still in
        // flight (a quickload while the loading screen is up) must be dropped -
        // otherwise it lands a few frames later and overwrites the loaded save
        // with the pre-load destination.
        self.pending_transition = None;
        println!(
            "SHOCK2QUEST_LOAD_COMPLETE path={file_name} mission={}",
            self.scene_name()
        );
    }

    /// Player transform with the center normalized to a collision-valid
    /// standing pose. Both persistent saves and debug reloads recreate a
    /// standing capsule, so neither may use a transient compressed mantle pose.
    /// An error defers the operation when a live blocker has occupied the
    /// mantle's cached recovery pose.
    fn player_standing_transform(&self) -> Result<(Vector3<f32>, Quaternion<f32>), SaveGameError> {
        let safe_position = self
            .active_game_scene
            .player_save_position()
            .map_err(|error| SaveGameError {
                error_code: error.code(),
                reason: error.reason().to_owned(),
                player_pose: self.player_state().map(|state| SavePlayerPose {
                    position: state.position,
                    rotation: state.rotation,
                    is_crouched: self.active_game_scene.player_is_crouched(),
                }),
            })?;
        let (position, rotation) = {
            let player_info = self
                .active_game_scene
                .world()
                .borrow::<UniqueView<PlayerInfo>>()
                .unwrap();
            (safe_position, player_info.rotation)
        };
        let position = if self.active_game_scene.player_is_crouched() {
            position + vec3(0.0, physics::player_crouch_center_shift(), 0.0)
        } else {
            position
        };
        Ok((position, rotation))
    }

    fn save_metadata(&self) -> save_load::SaveMetadata {
        save_load::SaveMetadata {
            format_version: Some(save_load::SAVE_FORMAT_VERSION),
            writer: Some(self.options.save_writer.clone()),
            mission: self.active_game_scene.scene_name().to_owned(),
            played: self.played,
        }
    }

    fn build_save_data(&self) -> Result<SaveData, SaveGameError> {
        let mut level_data = save_load::canonicalized_mission_snapshots(&self.mission_to_save_data);

        let (save_data, held_items) = save_load::to_save_data_with_scripts(
            self.active_game_scene.world(),
            self.active_game_scene.script_world(),
        );

        save_load::insert_mission_snapshot(
            &mut level_data,
            self.active_game_scene.scene_name(),
            save_data,
        );

        let is_crouched = self.active_game_scene.player_is_crouched();
        let (position, rotation) = self.player_standing_transform()?;
        let position = position - vec3(0.0, physics::player_scale_center_offset(), 0.0);

        let quest_info = self
            .active_game_scene
            .world()
            .borrow::<UniqueView<QuestInfo>>()
            .unwrap()
            .clone();

        let global_data = GlobalData {
            held_items,
            position,
            rotation,
            quest_info,
            player_vitals: save_load::capture_player_vitals(self.active_game_scene.world()),
            active_healing: self
                .active_game_scene
                .world()
                .borrow::<UniqueView<crate::scripts::healing_item::ActiveHealing>>()
                .map(|active| active.clone())
                .unwrap_or_default(),
            active_psi: self
                .active_game_scene
                .world()
                .borrow::<UniqueView<crate::psi::ActivePsiPowers>>()
                .map(|v| (*v).clone())
                .unwrap_or_default(),
            active_radiation: self
                .active_game_scene
                .world()
                .borrow::<UniqueView<crate::scripts::radiation::ActiveRadiation>>()
                .map(|active| active.clone())
                .unwrap_or_default(),
            active_mission: self.active_game_scene.scene_name().to_string(),
            is_crouched,
            player_fall_state: self.active_game_scene.player_fall_state(),
            player_gravity_scale: self.active_game_scene.player_gravity_scale(),
        };

        Ok(SaveData {
            metadata: self.save_metadata(),
            global_data,
            level_data,
        })
    }

    fn handle_global_effect(&mut self, global_effect: GlobalEffect) {
        match global_effect {
            GlobalEffect::Save { file_name } => {
                if let Err(error) = self.save_to_file(file_name) {
                    warn!("{error}");
                }
            }
            GlobalEffect::Load { file_name } => {
                self.begin_save_load(file_name);
            }
            GlobalEffect::ElevatorTransition { level_file, marker } => {
                self.begin_transition(
                    level_file,
                    SpawnLocation::Marker(marker),
                    vec![],
                    PlayerVitalsTransition::Preserve,
                    Some(marker),
                );
            }
            GlobalEffect::TransitionLevel {
                level_file,
                loc,
                entities_to_trigger,
                vitals_transition,
            } => {
                let spawn_loc = match loc {
                    None => SpawnLocation::MapDefault,
                    Some(marker) => SpawnLocation::Marker(marker),
                };

                self.begin_transition(
                    level_file,
                    spawn_loc,
                    entities_to_trigger,
                    vitals_transition,
                    None,
                );
            }
            GlobalEffect::ShowHordeReport { wave, stats } => {
                if self.pause_is_allowed() {
                    self.open_pause_menu();
                    self.pause_menu.show_horde_report(wave, stats);
                }
            }
            GlobalEffect::OpenPauseMenu => {
                if self.pause_is_allowed() && !self.pause_menu.is_open() {
                    self.open_pause_menu();
                }
            }
            GlobalEffect::TestReload => {
                let level_name = self.active_game_scene.scene_name().to_string();
                if scenes::debug_scene_names().any(|name| name.eq_ignore_ascii_case(&level_name)) {
                    // Generated scenes have no .mis to parse. Reuse the
                    // Developer launcher's reset path instead of sending their
                    // names to the background mission loader.
                    self.handle_global_effect(GlobalEffect::LaunchDebugScene { name: level_name });
                    return;
                }
                let (position, rotation) = match self.player_standing_transform() {
                    Ok(transform) => transform,
                    Err(error) => {
                        warn!("Unable to reload level: {}", error.reason);
                        return;
                    }
                };
                let spawn_loc = SpawnLocation::PositionRotation(position, rotation);
                self.begin_transition(
                    level_name,
                    spawn_loc,
                    vec![],
                    PlayerVitalsTransition::Preserve,
                    None,
                );
            }
            GlobalEffect::GameOver => {
                // The run is over, so the dead mission is deliberately NOT
                // written back to the in-memory level ledger: the only way
                // forward is the screen's own recovery path (reload a save),
                // which replaces the ledger wholesale.
                self.pending_transition = None;
                self.set_active_scene(Box::new(GameOverScene::new()));
            }
            GlobalEffect::ShowLoadGame => {
                // A frontend screen swap, not a level transition: no ledger
                // write-back, and any pending transition is abandoned.
                self.pending_transition = None;
                self.set_active_scene(Box::new(LoadGameScene::new()));
            }
            GlobalEffect::StartNewCampaign { difficulty }
            | GlobalEffect::StartNewHorde { difficulty } => {
                let horde = matches!(global_effect, GlobalEffect::StartNewHorde { .. });
                self.played = std::time::Duration::ZERO;
                self.pending_transition = None;
                self.campaign_completed = false;
                self.mission_to_save_data.clear();
                // Seed fresh run state explicitly; neither the previous campaign
                // nor the frontend/cutscene world contributes inventory or difficulty.
                self.preserved_scene_state = Some(PreservedSceneState {
                    quest_info: QuestInfo::with_difficulty(difficulty),
                    held_data: HeldItemSaveData::empty(),
                    player_vitals: None,
                    hazards: Default::default(),
                    active_psi: Default::default(),
                });
                let next = if horde {
                    GlobalEffect::new_game_transition("earth_horde".to_owned())
                } else {
                    GlobalEffect::new_game_transition(
                        scenes::main_menu::NEW_GAME_MISSION.to_owned(),
                    )
                    .after_cutscene(scenes::main_menu::NEW_GAME_CUTSCENE)
                };
                self.handle_global_effect(next);
            }
            GlobalEffect::ShowMainMenu => {
                self.pending_transition = None;
                // The flag means "the finale is on screen", so reaching the menu
                // ends it - the ending cutscene now finishes rather than holding
                // its last frame forever.
                self.campaign_completed = false;
                self.set_active_scene(Box::new(MainMenuScene::new()));
            }
            GlobalEffect::ShowDeveloper => {
                // A frontend screen swap, like ShowLoadGame: no ledger
                // write-back, and any pending transition is abandoned.
                self.pending_transition = None;
                self.set_active_scene(Box::new(DeveloperScene::with_navigation(
                    self.pause_menu.dev_navigation(),
                )));
            }
            GlobalEffect::LaunchDebugScene { name } => {
                // A scene swap like the frontend ones: no ledger write-back,
                // and any pending transition is abandoned. Built through the
                // same registry `--mission debug_x` dispatches from, so a scene
                // started here is the scene the CLI would have started.
                self.pending_transition = None;
                match scenes::create_debug_scene(
                    &name,
                    &self.global_context,
                    &self.options,
                    &mut self.asset_cache,
                    &mut self.audio_context,
                ) {
                    Some(scene) => self.set_active_scene(scene),
                    None => warn!("Unknown debug scene '{}'", name),
                }
            }
            GlobalEffect::PlayerRadiationHit { damage } => {
                self.hit_feedback.trigger_radiation(damage);
            }
            GlobalEffect::PsiBurnout => {
                self.hit_feedback.trigger_burnout();
            }
            GlobalEffect::PlayerHit { damage } => {
                self.hit_feedback.trigger(damage);
            }
            GlobalEffect::PlayCutscene { video, then } => {
                let follow_on = *then;
                let cutscene =
                    CutscenePlayerScene::new(video, follow_on.clone(), &mut self.audio_context)
                        .map(|cutscene| Box::new(cutscene) as Box<dyn GameScene>)
                        .map_err(|error| {
                            // An install missing a movie must not strand the
                            // player on the scene the cutscene was replacing.
                            warn!("{error} - skipping it");
                        })
                        .ok();
                self.show_over_mission(cutscene, follow_on);
            }
            GlobalEffect::CompleteCampaign => {
                // The destroyed head and the rest of the finale state reach the
                // in-memory mission ledger through `PlayCutscene`, which saves
                // the scene it replaces.
                let after_ending =
                    scenes::credits_then_main_menu(scenes::resolve_credits_cutscene());

                self.campaign_completed = true;
                self.handle_global_effect(after_ending.after_cutscene(&resolve_ending_cutscene()));
            }
            GlobalEffect::ShowDebrief { text_key, then } => {
                let follow_on = *then;
                let page = self.debrief_page(&text_key).map(|text| {
                    Box::new(DebriefScene::new(&text_key, text, follow_on.clone()))
                        as Box<dyn GameScene>
                });
                if page.is_none() {
                    // A missing or blank page must not strand the player on the
                    // scene the debrief was replacing.
                    warn!("No debrief page for '{}' - skipping it", text_key);
                }
                self.show_over_mission(page, follow_on);
            }
            GlobalEffect::Quit => {
                self.should_quit = true;
            }
        }
    }

    /// Put `scene` on screen in place of the mission until it hands on to
    /// `follow_on` (a cutscene, the character-creation debrief). `None` means
    /// the stand-in could not be built, and `follow_on` runs straight away
    /// rather than stranding the player on the scene it was replacing.
    ///
    /// The scene being replaced is saved first, so a `follow_on` transition
    /// carries the player's state and not the stand-in's empty world. A
    /// stand-in chaining into another keeps what the first captured - the empty
    /// world it would capture now is exactly what must not win.
    fn show_over_mission(&mut self, scene: Option<Box<dyn GameScene>>, follow_on: GlobalEffect) {
        // The same refusal `begin_transition` makes, for the same reason: with a
        // transition in flight the active scene is the loading screen, and
        // saving *that* as the outgoing state wipes quest bits, held items and
        // vitals. Nothing in-game can reach this (the loading scene runs no
        // scripts), but an external caller can, so refuse rather than corrupt -
        // the transition already under way is what the player is waiting for.
        if self.has_pending_transition() {
            warn!("Ignoring a scene standing in for the mission: a level transition is in flight");
            return;
        }
        let preserved = match self.preserved_scene_state.take() {
            Some(carried) => carried,
            None => self.save_active_scene(None),
        };
        match scene {
            Some(scene) => {
                self.set_active_scene(scene);
                // After the swap: `set_active_scene` clears this.
                self.preserved_scene_state = Some(preserved);
            }
            None => {
                // Re-armed *before* dispatching: the follow-on transition reads
                // it, and in a chain it is the state of the gameplay scene an
                // earlier stand-in replaced.
                self.preserved_scene_state = Some(preserved);
                self.handle_global_effect(follow_on);
            }
        }
    }

    /// Replace the active scene, giving the outgoing one a chance to release
    /// what it owns beyond its own frame (see [`GameScene::on_exit`]). Every
    /// scene swap goes through here so that hook cannot be forgotten.
    fn set_active_scene(&mut self, mut scene: Box<dyn GameScene>) {
        self.pending_save_load = None;
        if let Some(next) = scene.frontend_panel_anchor() {
            let previous = if self.pause_menu.is_open() {
                Some(self.pause_menu.panel_anchor())
            } else {
                self.active_game_scene.frontend_panel_anchor()
            };
            if let Some(previous) = previous {
                // Navigation changes the canvas, not where it hangs. Move the
                // whole anchor, including any recenter timer/ease, before the
                // new scene can render or read the latest head pose.
                *next = std::mem::take(previous);
            }
        }
        self.weapon_buttons.cancel(self.active_game_scene.world());
        self.handheld_input.cancel();
        self.active_game_scene.on_exit(&mut self.audio_context);
        self.environmental_aux.clear(&mut self.audio_context);
        self.audio_context.stop_ambient_sounds();
        self.last_env_sound = None;
        // Only a scene standing in for the mission carries state on its behalf,
        // and `show_over_mission` re-arms this straight after the swap. Clearing
        // it for every other swap means a chain that ends anywhere but a
        // transition cannot leak the old scene's state into a later one.
        self.preserved_scene_state = None;
        self.simulation_input.clear();
        self.active_game_scene = scene;
        self.scene_generation = self.scene_generation.wrapping_add(1);
        // Whatever hurt the player belongs to the scene being left: a quickload
        // taken mid-fight must not open on a red rim, and the main menu must
        // never show one at all.
        self.hit_feedback.clear();
        // The free camera's pose is in the *outgoing* scene's coordinates, so
        // carrying it across a level transition, quickload or a return to the
        // menu would render the new scene from a point inside its geometry or
        // outside it entirely. Worse, it strands the player: the frontend
        // panel is pawn-anchored, so a detached camera cannot see the menu it
        // would take to switch the camera back off.
        self.attach_free_camera();
    }

    /// The free camera's observable state: whether it is detached, and the
    /// pose it is rendering from (`None` while attached, when the camera is
    /// simply the player's eye). Exposed for the debug runtime's
    /// `GET /v1/camera`, which is what lets an agent verify the camera
    /// without reading pixels.
    pub fn free_camera_state(&self) -> (bool, Option<free_camera::Pose>) {
        (self.free_camera.is_detached(), self.free_camera.pose())
    }

    /// Detach the free camera and put it at an explicit *camera* pose - the
    /// write side of [`free_camera_state`], for a caller with no stick to fly
    /// it with (the debug runtime's `POST /v1/camera`).
    ///
    /// The pose is the one a runtime composes its tracked head offset/rotation
    /// onto, not the eye pose; [`free_camera::pose_for_eye`] converts.
    ///
    /// [`free_camera_state`]: Self::free_camera_state
    pub fn place_free_camera(&mut self, pose: free_camera::Pose) {
        self.free_camera.place(pose);
    }

    /// Re-attach the free camera to the player. The pawn never moved, so there
    /// is nothing to restore beyond dropping the override.
    pub fn attach_free_camera(&mut self) {
        self.free_camera.attach();
        self.free_camera_view_fixup = None;
    }

    /// Lights carried by the player, including flashlights and luminous melee weapons.
    pub fn get_hand_lights(&self) -> Vec<engine::scene::light::SceneLight> {
        // The lights belong to the hands: with the hands suppressed they would
        // be two pools cast by nothing - and, being world lighting, they light
        // the scene *before* the pause dim and show straight through it. The
        // grip pose workbench lights its own room.
        if self.pause_menu.is_open()
            || self.pending_save_load.is_some()
            || self.active_game_scene.pose_workbench_open()
        {
            return Vec::new();
        }
        self.active_game_scene.get_hand_lights(&self.options)
    }

    /// Eye (render camera) height above the pawn position returned by
    /// [`Game::render`], in SS2 units - crouch-aware, reflecting the player's
    /// *actual* collider state (stand-up can be refused for lack of headroom).
    /// Flat runtimes should use this for their camera `head_offset` so the
    /// view matches the flat controller's shot origin.
    pub fn player_eye_height(&self) -> f32 {
        player_eye_height_for(
            self.pending_save_load.is_none() && self.active_game_scene.player_is_crouched(),
        )
    }

    /// Vertical FOV (degrees) the flat runtimes should build their projection
    /// matrix with this frame: [`DEFAULT_FOV_DEG`], unless
    /// `dev_params::FOV_OVERRIDE_DEG` forces a value live for testing without
    /// a rebuild.
    ///
    /// VR is explicitly out of scope: OpenXR view FOVs must be used as-is, so
    /// `oculus_runtime` does not read this.
    pub fn desired_fov_deg(&self) -> f32 {
        resolve_fov_deg(DEFAULT_FOV_DEG)
    }

    /// Height (world units) of the player collider's center above the surface
    /// it stands on, for the current stance. VR runtimes subtract this from
    /// the pawn position returned by [`Game::render`] to anchor floor-relative
    /// tracked poses at the player's feet instead of the collider center.
    pub fn player_center_above_floor(&self) -> f32 {
        physics::player_center_above_floor(self.active_game_scene.player_tracking_is_crouched())
    }

    /// Whether a VR hand is holding a climb hold. VR runtimes freeze their
    /// physical-crouch detector while it is true - see
    /// [`vr_crouch::VrCrouchDetector::update`].
    pub fn player_is_gripping(&self) -> bool {
        self.active_game_scene.player_is_gripping()
    }

    /// Highest the eye may sit (world units) above the player collider's
    /// center for the current stance. VR runtimes clamp the tracked eye to
    /// this so the camera cannot leave the collider crown; see
    /// [`physics::player_eye_cap_above_center`].
    pub fn player_eye_cap_above_center(&self) -> f32 {
        physics::player_eye_cap_above_center(self.active_game_scene.player_tracking_is_crouched())
    }

    /// Fold the death camera into the camera a runtime is about to render
    /// from. Every runtime resolves its own tracked head pose - the flat ones
    /// from [`Game::player_eye_height`] plus their look rotation, the VR one
    /// from the OpenXR view pose - then routes it through here on the way into
    /// `EngineRenderContext`, so the fall to the floor is decided once for both
    /// presentations instead of once per runtime (AGENTS.md section 3).
    ///
    /// Flat gameplay supplies its collision-resolved eye; VR retains tracked poses.
    /// Whether the player's own body - VR hands in [`Game::render`], the flat
    /// weapon viewmodel and HUD in [`Game::render_per_eye`] - should be dropped
    /// this frame because the death camera has taken the view.
    ///
    /// The hands and the viewmodel stay anchored to the play space while the
    /// camera falls away from it, so a dying player would watch their own hands
    /// hang in the air above them. Once the camera is no longer theirs to move,
    /// their body is no longer theirs to see. One predicate, used by both emit
    /// paths, so the two presentations cannot drift apart here.
    fn player_visuals_hidden(&self) -> bool {
        self.active_game_scene
            .death_camera()
            .is_some_and(|sample| sample.weight > 0.0)
    }

    pub fn resolve_camera(
        &self,
        pawn_position: Vector3<f32>,
        pawn_rotation: Quaternion<f32>,
        tracked_head_offset: Vector3<f32>,
        tracked_head_rotation: Quaternion<f32>,
    ) -> death_camera::CameraPose {
        let flat_eye = (self.pending_save_load.is_none() && !self.free_camera.is_detached())
            .then(|| self.active_game_scene.flat_eye_pose())
            .flatten();
        self.resolve_free_camera(
            pawn_position,
            pawn_rotation,
            flat_eye.map_or(tracked_head_offset, |eye| eye.position),
            flat_eye.map_or(tracked_head_rotation, |eye| eye.rotation),
        )
    }

    /// Compose tracked input and death pose without gameplay lean. Placement
    /// tools use this before detaching, matching the eventual detached view.
    pub fn resolve_free_camera(
        &self,
        pawn_position: Vector3<f32>,
        pawn_rotation: Quaternion<f32>,
        head_offset: Vector3<f32>,
        head_rotation: Quaternion<f32>,
    ) -> death_camera::CameraPose {
        let head_offset = head_offset + self.roomscale_offset();
        death_camera::resolve(
            pawn_position,
            pawn_rotation,
            head_offset,
            head_rotation,
            self.pending_save_load
                .is_none()
                .then(|| self.active_game_scene.death_camera())
                .flatten(),
        )
    }

    pub fn render(&mut self) -> (Vec<SceneObject>, Vector3<f32>, Quaternion<f32>) {
        if let Some(pending) = self.pending_save_load.as_mut() {
            self.free_camera_view_fixup = None;
            return pending.scene.render(&mut self.asset_cache, &self.options);
        }
        let (mut scene, pos, rot) = self
            .active_game_scene
            .render(&mut self.asset_cache, &self.options);

        if self.options.presentation_mode == PresentationMode::Vr
            && self.free_camera.is_detached()
            && dev_params::get_bool(dev_params::VR_DEBUG_BODY)
            && !self.pause_menu.is_open()
            && !self.player_visuals_hidden()
            && !self.active_game_scene.pose_workbench_open()
        {
            scene.extend(
                self.active_game_scene
                    .render_debug_body(&mut self.asset_cache),
            );
        }

        // While the menu is up it draws its own pointer hands, so the scene's
        // must not draw a second pair inside them (issue #1018). Dropped here,
        // by render-path label, rather than through a per-scene opt-in: every
        // scene that emits hands is covered, present and future, and nothing is
        // left latched when the menu closes. The same `is_open()` gate drops the
        // scene's screen-space UI in `render_per_eye`.
        // The same drop covers the death camera - see `player_visuals_hidden`.
        // The `show_position` readout rides along: it is the VR half of an
        // overlay whose flat half is dropped with the per-eye scene below, so
        // dropping it here is what keeps the two presentations agreeing.
        if self.pause_menu.is_open() || self.player_visuals_hidden() {
            scene.retain(|object| {
                let source = object.debug_tag().and_then(|tag| tag.source.as_deref());
                source != Some(util::render_source::PLAYER_HANDS)
                    && source != Some(util::render_source::DEBUG_OVERLAY)
                    && source != Some(util::render_source::GAMEPLAY_HUD)
            });
        }

        // The pause panel hangs in front of the still-rendered world. It is
        // anchored in the tracked play space (like the head and hands that
        // aim at it), so it is mapped into world coordinates with the same
        // pawn transform the runtime builds its camera from.
        let pawn_to_world = Matrix4::from_translation(pos) * Matrix4::from(rot);

        // Eye pose for the view-locked hit tint below, which occupies the
        // explicit scene-overlay layer: over the world, behind scene UI and
        // the pause menu, identically in flat and VR.
        // Through the death camera first: these layers are view-LOCKED, and
        // while the player is dying the rendered view is no longer the tracked
        // head. Anchored to the raw tracked pose, the damage tint would slide
        // off to the side as the camera falls away from it - and the killing
        // blow is exactly when it is on screen.
        let rendered_eye = self.resolve_camera(
            vec3(0.0, 0.0, 0.0),
            Quaternion::new(1.0, 0.0, 0.0, 0.0),
            self.head_pose.0,
            self.head_pose.1,
        );
        let (mut eye_position, eye_forward) =
            hit_feedback::eye_pose(rendered_eye.head_offset, rendered_eye.head_rotation);
        // Centre the layer on the eye the frame is actually drawn from, which
        // is NOT the eye the input context reports: both flat runtimes put the
        // *standing* eye in `head.position` while rendering from a crouch-aware
        // one, and the VR runtimes clamp the tracked eye to the collider crown.
        // Crouched, that is 0.56 units of disagreement - enough to swing the
        // rim by ~13 degrees and drag the ramp onto the crosshair. The same
        // clamp the cameras use is a no-op standing.
        eye_position.y = eye_position.y.min(self.player_eye_cap_above_center());

        // The grip pose workbench draws a room of its own, which the mission's
        // view effects (water and hit tints, the drunk wave) stay out of.
        let workbench = self.active_game_scene.pose_workbench_open();
        let water = swimming::WaterStatus::from_world(self.active_game_scene.world());
        if water.tint > 0.001 && !workbench {
            let mut layer = hit_feedback::vignette_layer_at_pose(
                self.view_extents,
                Matrix4::from_translation(eye_position)
                    * Matrix4::from(util::get_rotation_from_forward_vector(-eye_forward)),
                vec3(0.05, 0.3, 0.38),
                water.tint,
                (0.0, 0.65),
                "underwater-tint",
            );
            layer.set_transform(pawn_to_world * layer.get_transform());
            scene.push(layer);
        }

        // The hit tint occupies the explicit scene-overlay layer: over the
        // world, behind scene UI and the pause menu, identically in flat and
        // VR. It remains view-locked, so only the eye pose differs.
        if let Some(mut layer) = self
            .hit_feedback
            .render(self.view_extents, eye_position, eye_forward)
            .filter(|_| !workbench)
        {
            layer.set_transform(pawn_to_world * layer.get_transform());
            scene.push(layer);
        }

        // The Menu button's hold readout: the same ring the cutscene skip
        // draws, head-locked at the centre of the picture and a little low, so
        // a button held anywhere in the room shows its progress toward the
        // pause menu. Transient and small - unlike a panel, which is placed
        // and left world-locked - so it rides the eye directly.
        if let Some(progress) = self.menu_hold.progress() {
            let size = MENU_HOLD_RING_SIZE * MENU_HOLD_RING_DISTANCE;
            let mut ring = self.menu_hold_ring.quad(progress, 1.0);
            // Down in VIEW space: a pawn-space drop collapses onto the gaze
            // axis as the head pitches, putting the ring back on exactly what
            // the player is looking at. An untracked head has no usable
            // rotation, so it falls back to the world down `eye_pose` implies.
            let down = util::tracked_gaze(rendered_eye.head_offset, rendered_eye.head_rotation)
                .map(|_| {
                    rendered_eye
                        .head_rotation
                        .rotate_vector(vec3(0.0, -1.0, 0.0))
                })
                .unwrap_or_else(|| vec3(0.0, -1.0, 0.0));
            let centre = eye_position
                + eye_forward * MENU_HOLD_RING_DISTANCE
                + down * (MENU_HOLD_RING_DROP * MENU_HOLD_RING_DISTANCE);
            ring.set_transform(
                pawn_to_world
                    * Matrix4::from_translation(centre)
                    * Matrix4::from(util::get_rotation_from_forward_vector(-eye_forward))
                    * Matrix4::from_nonuniform_scale(size, size, 1.0),
            );
            ring.set_depth_write(false);
            ring.set_render_layer(RenderLayer::SystemOverlay);
            ring.set_debug_tag(Some(util::render_source_tag(
                util::render_source::MENU_HOLD_RING,
            )));
            scene.push(ring);
        }

        // While input recording runs, a view-locked badge says so. An
        // untracked head falls back to identity, as `eye_pose` does.
        if self.input_recorder.is_some() {
            let view = util::tracked_rotation(rendered_eye.head_rotation)
                .unwrap_or(Quaternion::new(1.0, 0.0, 0.0, 0.0));
            scene.extend(self.recording_badge.render(
                &mut self.asset_cache,
                pawn_to_world,
                eye_position,
                view,
            ));
        }

        let mut pause_objects = self.pause_menu.render(
            &mut self.asset_cache,
            &self.options,
            pawn_to_world,
            self.active_game_scene.scene_name() == "debug_gloves",
        );
        for object in &mut pause_objects {
            object.set_render_layer(RenderLayer::SystemOverlay);
        }
        scene.extend(pause_objects);

        if !self.player_visuals_hidden() && !workbench {
            if let Ok(alcohol) = self
                .world()
                .borrow::<shipyard::UniqueView<alcohol::AlcoholVital>>()
            {
                alcohol.apply_world_wave(&mut scene, pos.y);
            }
        }

        // let font = File::open(resource_path("res/fonts/mainfont.FON")).unwrap();
        // let mut font_reader = BufReader::new(font);
        // let font: Rc<Box<dyn engine::Font>> =
        //     Rc::new(Box::new(dark::font::Font::read(&mut font_reader)));

        // let text = SceneObject::world_space_text("test1234567890", font, 0.0);
        // scene.push(RefCell::new(text));

        // The camera override is applied last, to the returned pose ONLY.
        // Everything above has already been anchored with `pawn_to_world`, so
        // the pause panel and the view-locked rim layers stay with the player
        // - which is what a spectator camera should show: the body's HUD where
        // the body is.
        self.free_camera_view_fixup = self.free_camera.view_fixup((pos, rot));
        let (camera_position, camera_rotation) = self.free_camera.camera_pose((pos, rot));

        (scene, camera_position, camera_rotation)
    }

    pub fn render_per_eye(
        &mut self,
        view: Matrix4<f32>,
        projection: Matrix4<f32>,
        screen_size: Vector2<f32>,
    ) -> Vec<SceneObject> {
        if let Some(pending) = self.pending_save_load.as_mut() {
            return pending.scene.render_per_eye(
                &mut self.asset_cache,
                view,
                projection,
                screen_size,
                &self.options,
            );
        }
        // Record how far the host's picture reaches for the next frame's
        // `render`, which is where the view-locked hit tint is emitted (see
        // `hit_feedback::view_extents_from_projection`).
        self.view_extents = hit_feedback::view_extents_from_projection(projection);

        // Sample for rendering
        let font = self.asset_cache.get(&FONT_IMPORTER, "mainfont.fon");
        // let text_obj_0_0 =
        //     SceneObject::screen_space_text("0, 0", font.clone(), 16.0, 0.5, 0.0, 0.0);

        // While the pause menu is up, the scene's own screen-space UI
        // (viewmodel, HUD, MFD, and the frozen frob highlights and item labels
        // that this path emits in VR too) must not show through it. Dropping it
        // here rather than relying on draw order is deliberate: the renderer
        // runs a transparent pass after the opaque one, so the HUD's
        // translucent meters land on top of the backdrop no matter which order
        // the objects are handed over in. It is dropped in BOTH presentations
        // because the two VR hosts disagree about where per-eye objects land in
        // the list (the debug runtime appends, the oculus runtime prepends), so
        // leaving them in would depth-fight the panel on one host only. The 3D
        // world is unaffected - `render` still emits it every frame.
        // ...and the same drop covers the death camera, for the SAME reason it
        // covers the VR hands in `render`: the flat weapon viewmodel is emitted
        // here, not there, so gating only on `render` would leave a flat player
        // with a gun welded to their face while the camera rolled onto the
        // floor - the two presentations diverging on exactly the beat this
        // feature exists for (AGENTS.md section 3).
        // The grip pose workbench is a scene of its own, so none of this
        // shows over it either (an item's label would read through).
        let mut objs = if self.pause_menu.is_open()
            || self.player_visuals_hidden()
            || self.active_game_scene.pose_workbench_open()
        {
            Vec::new()
        } else {
            self.active_game_scene.render_per_eye(
                &mut self.asset_cache,
                view,
                projection,
                screen_size,
                &self.options,
            )
        };
        for object in &mut objs {
            if object.render_layer() == RenderLayer::World {
                object.set_render_layer(RenderLayer::SceneUi);
            }
        }

        let mut pause_objects =
            self.pause_menu
                .render_per_eye(&mut self.asset_cache, screen_size, &self.options);
        for object in &mut pause_objects {
            object.set_render_layer(RenderLayer::SystemOverlay);
        }
        objs.extend(pause_objects);

        let world_position = vec3(0.0, 1.0, 0.0);
        let screen_width = screen_size.x;
        let screen_height = screen_size.y;
        let world_space_pos = engine::util::project(
            view,
            projection,
            world_position,
            screen_width,
            screen_height,
        );
        let _text_obj_dynamic = SceneObject::screen_space_text(
            "{dynamic}",
            font.clone(),
            16.0,
            0.5,
            world_space_pos.x,
            world_space_pos.y,
        );
        // let text_material =
        //     TextMaterial::create(font.get_texture().clone(), vec4(1.0, 0.0, 0.0, 1.0));
        // let font_size = 30.0f32;

        // 4 years earlier
        // Ramsey Recruitment Ctr
        // let text_string = "Ramsey Recruitment Ctr.";
        objs
    }

    pub fn finish_render(
        &mut self,
        view: Matrix4<f32>,
        projection: Matrix4<f32>,
        screen_size: Vector2<f32>,
    ) {
        // Loading uses a different camera; leave the retained world's visibility intact.
        if self.pending_save_load.is_some() {
            return;
        }
        // Culling follows the *player*, not the detached camera: flying out
        // then shows exactly what the player's viewpoint decided to draw,
        // which is the whole point of watching from outside. The fixup was
        // computed in `render`, from the two poses that frame was built with.
        let view = match self.free_camera_view_fixup {
            Some(fixup) => view * fixup,
            None => view,
        };
        self.active_game_scene
            .finish_render(&mut self.asset_cache, view, projection, screen_size)
    }

    /// Snapshot real live looping sinks; duration follows rodio's wall clock.
    pub fn active_audio_loops(&self) -> Vec<engine::audio::ActiveLoop<EntityId>> {
        self.audio_context.active_loops()
    }

    /// World audio rate and every live sink's speed (slow time).
    pub fn audio_rates(&self) -> (f32, Vec<engine::audio::SinkRate>) {
        (
            self.audio_context.world_rate(),
            self.audio_context.sink_rates(),
        )
    }

    fn update_env_sound_if_necessary(&mut self, new_cue: String) {
        // Retail permits an auxiliary-only environmental region.
        if new_cue.is_empty() {
            self.audio_context.stop_environmental_sound();
            self.last_env_sound = None;
            return;
        }
        if self.last_env_sound.is_none() || !self.last_env_sound.as_ref().unwrap().eq(&new_cue) {
            self.audio_context.stop_environmental_sound();
            self.last_env_sound = None;
            let sample = self.resolve_schema(&new_cue);
            let maybe_audio_clip = self
                .asset_cache
                .get_opt(&AUDIO_IMPORTER, &format!("{sample}.wav"));

            if let Some(audio_clip) = maybe_audio_clip {
                info!("updating env_sound: {}", new_cue);
                self.audio_context.set_environmental_sound(audio_clip);
                self.last_env_sound = Some(new_cue);
            } else {
                warn!("env_sound: unable to load sound: {}", new_cue);
                // Missing retail schemas (eng1's eng_pump1) must not cause
                // another asset lookup and warning every frame.
                self.last_env_sound = Some(new_cue);
            }
        }
    }

    fn resolve_schema(&self, name: &str) -> String {
        let sound_schema = &self.global_context.gamesys.sound_schema;
        let ret = sound_schema
            .get_random_sample(name)
            .unwrap_or_else(|| name.to_owned());
        trace!("resolved sound schema {} to {}", name, ret);
        ret
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cgmath::{Deg, InnerSpace, Rotation3};
    use std::path::PathBuf;

    #[test]
    fn the_workbench_takes_input_only_focused_and_unpaused() {
        assert!(workbench_owns_input(false, true));
        assert!(!workbench_owns_input(true, true), "pause menu over it");
        assert!(!workbench_owns_input(false, false), "system overlay up");
    }

    #[test]
    fn sprite_namespaces_avoid_object_texture_collisions() {
        for family in ["bitmap", "objicon"] {
            for prefix in [
                String::new(),
                format!("data/res/{family}/"),
                format!("{family}/"),
            ] {
                let root = crate::test_support::TempDir::new("particle-bitmap-family");
                let object_archive = root.path().join("obj.zip");
                let bitmap_archive = root.path().join("bitmap.zip");
                let sprite = format!("{prefix}BLOOD.PCX");
                crate::test_support::write_archive(
                    &object_archive,
                    &[("obj/txt16/BLOOD.PCX", b"red object blood")],
                );
                crate::test_support::write_archive(
                    &bitmap_archive,
                    &[(&sprite, b"blue particle glow")],
                );
                let mounts = AssetPath::combine(vec![
                    ZipAssetPath::with_prefix(
                        object_archive.to_string_lossy().into_owned(),
                        "obj/",
                    ),
                    mount_family(
                        bitmap_archive.to_string_lossy().into_owned(),
                        &prefix,
                        family,
                    ),
                ]);
                for (name, expected) in [
                    ("blood.pcx".to_owned(), "red object blood"),
                    (format!("{family}/blood.pcx"), "blue particle glow"),
                ] {
                    let reader = mounts
                        .get_reader(String::new(), name.to_owned())
                        .expect("qualified bitmap must resolve");
                    let mut bytes = Vec::new();
                    reader.borrow_mut().read_to_end(&mut bytes).unwrap();
                    assert_eq!(
                        bytes,
                        expected.as_bytes(),
                        "wrong family for {name} in {prefix}"
                    );
                }
            }
        }
    }

    #[test]
    fn nightdive_strings_expose_facepos_without_shadowing_base_tables() {
        let root = crate::test_support::TempDir::new("nightdive-strings");
        let nightdive = root.path().join("sshock2ee.zip");
        let base = root.path().join("sshock2.zip");
        crate::test_support::write_archive(
            &nightdive,
            &[
                ("strings/facepos.str", b"cs2601:\"0022\"\r\n"),
                ("strings/objname.str", b"psi6:\"$PSI6\""),
            ],
        );
        crate::test_support::write_archive(
            &base,
            &[("data/res/strings/objname.str", b"psi6:\"Psi Amp\"")],
        );
        let mounts = AssetPath::combine(vec![
            nightdive_strings_mount(nightdive.to_string_lossy().into_owned()),
            mount_family(
                base.to_string_lossy().into_owned(),
                "data/res/strings/",
                "strings",
            ),
        ]);
        let read = |name: &str| {
            let mut bytes = String::new();
            mounts
                .get_reader(String::new(), name.to_owned())
                .unwrap()
                .borrow_mut()
                .read_to_string(&mut bytes)
                .unwrap();
            bytes
        };
        assert_eq!(read("objname.str"), "psi6:\"Psi Amp\"");
        assert!(read(crate::lip_sync::FACEPOS_TABLE).starts_with("cs2601:"));
        assert!(!mounts.exists(String::new(), "facepos.str".into()));
        let table = dark::importers::parse_strings(
            &read(crate::lip_sync::FACEPOS_TABLE)
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        );
        assert_eq!(table["cs2601"].trim(), "0022");
    }

    fn features(list: &[&str]) -> HashSet<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    /// The bar steps through the coarse transition checkpoints (#1005): parsing,
    /// parse done (held so it renders), then just-before-build.
    #[test]
    fn transition_progress_steps_through_checkpoints() {
        // Worker parse still running.
        assert_eq!(transition_progress(1, None), PROGRESS_PARSING);
        assert_eq!(transition_progress(500, None), PROGRESS_PARSING);
        // Parse finished at frame 10: held at the parse-done fill...
        assert_eq!(transition_progress(10, Some(10)), PROGRESS_PARSE_DONE);
        assert_eq!(
            transition_progress(10 + PARSE_DONE_HOLD_FRAMES - 1, Some(10)),
            PROGRESS_PARSE_DONE
        );
        // ...then the build fill once the hold elapses.
        assert_eq!(
            transition_progress(10 + PARSE_DONE_HOLD_FRAMES, Some(10)),
            PROGRESS_BUILDING
        );
    }

    /// The build checkpoint must actually render: the last frame before
    /// `transition_ready` fires shows PROGRESS_BUILDING. Weakening `ready`'s
    /// strict `>` to `>=` would silently delete the 0.9 state (#1005).
    #[test]
    fn the_build_fill_renders_before_the_transition_finishes() {
        let done = MIN_LOADING_FRAMES; // parse finished after the minimum display
        let last_shown = done + PARSE_DONE_HOLD_FRAMES;
        assert!(!transition_ready(last_shown, Some(done)));
        assert_eq!(
            transition_progress(last_shown, Some(done)),
            PROGRESS_BUILDING
        );
        assert!(transition_ready(last_shown + 1, Some(done)));
        // The minimum display still gates a fast parse.
        assert!(!transition_ready(MIN_LOADING_FRAMES - 1, Some(1)));
        // And an unfinished parse is never ready.
        assert!(!transition_ready(1000, None));
    }

    #[test]
    fn upgraded_terrain_defaults_on_with_explicit_opt_out() {
        for (flags, expected) in [
            (vec![], true),
            (vec!["upgraded_terrain"], true),
            (vec!["no_upgraded_terrain"], false),
            (vec!["upgraded_terrain", "no_upgraded_terrain"], false),
        ] {
            let options = GameOptions {
                experimental_features: features(&flags),
                ..Default::default()
            };
            assert_eq!(options.upgraded_terrain_enabled(), expected);
        }
    }

    /// On by default on every platform since the Quest measurement (#1022).
    #[test]
    fn defaults_to_enabled_when_unspecified() {
        assert!(Game::resolve_high_detail_meshes(&features(&[])));
    }

    #[test]
    fn opt_out_flag_disables_it() {
        assert!(!Game::resolve_high_detail_meshes(&features(&[
            "no_high_detail_meshes"
        ])));
    }

    #[test]
    fn opt_in_flag_enables_it() {
        assert!(Game::resolve_high_detail_meshes(&features(&[
            "high_detail_meshes"
        ])));
    }

    /// Opting out is the safer outcome, so it wins a contradiction.
    #[test]
    fn opt_out_beats_opt_in() {
        assert!(!Game::resolve_high_detail_meshes(&features(&[
            "high_detail_meshes",
            "no_high_detail_meshes"
        ])));
    }

    #[test]
    fn missing_save_file_returns_an_error_instead_of_panicking() {
        let missing = std::env::temp_dir().join(PathBuf::from(format!(
            "shock2vr-missing-save-{}-{}.sav",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        )));

        let result = read_save_file(&missing);

        assert!(result.is_err());
    }

    #[test]
    fn malformed_save_file_returns_an_error_instead_of_panicking() {
        let directory = crate::test_support::TempDir::new("malformed-save-file");
        let path = directory.path().join("corrupt.sav");
        std::fs::write(&path, b"this is not a valid save file").unwrap();

        let outcome = std::panic::catch_unwind(|| read_save_file(&path));

        assert!(
            matches!(outcome, Ok(Err(_))),
            "malformed save data must be reported through the load result"
        );
    }

    #[test]
    fn listener_ears_follow_head_rotation() {
        let position = vec3(10.0, 20.0, 30.0);
        let player_rotation = Quaternion::new(1.0, 0.0, 0.0, 0.0);
        let head_rotation = Quaternion::from_angle_y(Deg(90.0));

        let (left, right) = listener_ear_positions(position, player_rotation, head_rotation);

        assert!((left - vec3(10.0, 20.0, 31.0)).magnitude() < 0.0001);
        assert!((right - vec3(10.0, 20.0, 29.0)).magnitude() < 0.0001);
    }
}

/// What a runtime drives: either the game, or the screen explaining that there
/// is no game data to run.
///
/// [`Game::init`] needs the gamesys, so it cannot be built at all on a machine
/// with no data - and the failure it used to produce was a panic, which on a
/// headset is a silent return to the Horizon shell. The runtimes construct this
/// instead, and drive it with the same calls they already made on `Game`, so
/// neither of them needs a second render loop for the one screen that has to
/// work when nothing else does.
pub enum App {
    Ready(Box<Game>),
    MissingAssets(MissingAssets),
}

impl App {
    /// Recover from an optional startup workload failure without losing the
    /// runtime's event/render loop. Missing-assets recovery stays authoritative.
    pub fn show_main_menu_notice(&mut self, text: String) {
        if let App::Ready(game) = self {
            game.handle_global_effect(GlobalEffect::ShowMainMenu);
            game.apply_scene_effects(vec![Effect::ShowMessage { text }]);
        }
    }

    pub fn take_haptics(&self) -> [Option<haptics::HapticPulse>; 2] {
        match self {
            App::Ready(game) => haptics::take(game.world()),
            App::MissingAssets(_) => [None; 2],
        }
    }

    /// Probe the data root, then build whichever of the two is appropriate.
    pub fn init(options: GameOptions, bundle_storage: Arc<dyn Storage>) -> App {
        let install = install::probe_data_root();
        if !install.has_data() {
            // `Game::init` reports the install itself; it never runs here.
            println!("{}", install.summary());
            return App::MissingAssets(MissingAssets::new(&install, options));
        }
        App::Ready(Box::new(Game::init(options, bundle_storage)))
    }

    pub fn update(
        &mut self,
        time: &Time,
        input_context: &input_context::InputContext,
        action_state: &mut input::InputActionState,
    ) {
        match self {
            App::Ready(game) => game.update(time, input_context, action_state),
            App::MissingAssets(missing) => missing.update(time, input_context),
        }
    }

    /// See [`Game::render_time`]. The missing-assets screen draws only text.
    pub fn render_time(&self) -> f32 {
        match self {
            App::Ready(game) => game.render_time(),
            App::MissingAssets(_) => 0.0,
        }
    }

    pub fn pose_workbench_open(&self) -> bool {
        matches!(self, App::Ready(game) if game.pose_workbench_open())
    }

    pub fn render(&mut self) -> (Vec<SceneObject>, Vector3<f32>, Quaternion<f32>) {
        match self {
            App::Ready(game) => game.render(),
            App::MissingAssets(missing) => missing.render(),
        }
    }

    pub fn render_per_eye(
        &mut self,
        view: Matrix4<f32>,
        projection: Matrix4<f32>,
        screen_size: Vector2<f32>,
    ) -> Vec<SceneObject> {
        let mut objects = match self {
            App::Ready(game) => game.render_per_eye(view, projection, screen_size),
            App::MissingAssets(missing) => missing.render_per_eye(view, projection, screen_size),
        };
        for object in &mut objects {
            if object.render_layer() == RenderLayer::World {
                object.set_render_layer(RenderLayer::SceneUi);
            }
        }
        objects
    }

    pub fn finish_render(
        &mut self,
        view: Matrix4<f32>,
        projection: Matrix4<f32>,
        screen_size: Vector2<f32>,
    ) {
        if let App::Ready(game) = self {
            game.finish_render(view, projection, screen_size);
        }
    }

    pub fn should_quit(&self) -> bool {
        match self {
            App::Ready(game) => game.should_quit(),
            App::MissingAssets(_) => false,
        }
    }

    pub fn set_simulation_focus(&mut self, focused: bool) {
        if let App::Ready(game) = self {
            game.set_simulation_focus(focused);
        }
    }

    pub fn cancel_menu_hold(&mut self) {
        if let App::Ready(game) = self {
            game.cancel_menu_hold();
        }
    }

    pub fn wants_pointer(&self) -> bool {
        match self {
            App::Ready(game) => game.wants_pointer(),
            // Nothing to click; leave the cursor to the window manager so the
            // player can close the window.
            App::MissingAssets(_) => true,
        }
    }

    pub fn get_hand_lights(&self) -> Vec<engine::scene::light::SceneLight> {
        match self {
            App::Ready(game) => game.get_hand_lights(),
            App::MissingAssets(_) => Vec::new(),
        }
    }

    // The three pose accessors below must answer exactly as an uncrouched
    // `Game` does. They are not cosmetic: the VR runtime derives the tracked
    // head offset from them, and a wrong *unit* here (unscaled eye height where
    // a scaled collider-center height is expected) tilts the panel tens of
    // degrees off the player's gaze - on the one screen whose entire job is to
    // be read. `no_assets_pose_matches_a_standing_game` pins them.
    pub fn player_eye_height(&self) -> f32 {
        match self {
            App::Ready(game) => game.player_eye_height(),
            App::MissingAssets(_) => PLAYER_EYE_HEIGHT,
        }
    }

    pub fn player_center_above_floor(&self) -> f32 {
        match self {
            App::Ready(game) => game.player_center_above_floor(),
            App::MissingAssets(_) => physics::player_center_above_floor(false),
        }
    }

    /// See [`Game::player_is_gripping`].
    pub fn player_is_gripping(&self) -> bool {
        match self {
            App::Ready(game) => game.player_is_gripping(),
            App::MissingAssets(_) => false,
        }
    }

    /// See [`Game::desired_fov_deg`].
    pub fn desired_fov_deg(&self) -> f32 {
        match self {
            App::Ready(game) => game.desired_fov_deg(),
            App::MissingAssets(_) => resolve_fov_deg(DEFAULT_FOV_DEG),
        }
    }

    pub fn player_eye_cap_above_center(&self) -> f32 {
        match self {
            App::Ready(game) => game.player_eye_cap_above_center(),
            App::MissingAssets(_) => physics::player_eye_cap_above_center(false),
        }
    }

    /// See [`Game::resolve_camera`]. The missing-assets screen has no player
    /// to kill, so it renders from the tracked camera unchanged.
    pub fn resolve_camera(
        &self,
        pawn_position: Vector3<f32>,
        pawn_rotation: Quaternion<f32>,
        tracked_head_offset: Vector3<f32>,
        tracked_head_rotation: Quaternion<f32>,
    ) -> death_camera::CameraPose {
        match self {
            App::Ready(game) => game.resolve_camera(
                pawn_position,
                pawn_rotation,
                tracked_head_offset,
                tracked_head_rotation,
            ),
            // Nothing here can die, so the tracked camera IS the camera.
            App::MissingAssets(_) => death_camera::CameraPose {
                pawn_position,
                pawn_rotation,
                head_offset: tracked_head_offset,
                head_rotation: tracked_head_rotation,
            },
        }
    }
}

/// The missing-assets screen and the little it needs to render itself.
///
/// The asset cache is real but empty: [`scenes::NoAssetsScene`] draws only text
/// in the engine's compiled-in font, so nothing ever resolves through it. It
/// exists because the shared canvas rendering takes one.
pub struct MissingAssets {
    scene: scenes::NoAssetsScene,
    asset_cache: AssetCache,
    options: GameOptions,
}

impl MissingAssets {
    /// Takes no bundle storage: nothing here resolves an asset, and not taking
    /// it keeps the type constructible in a unit test.
    fn new(install: &install::InstallStatus, options: GameOptions) -> MissingAssets {
        // Deliberately empty: the scene draws only text in the compiled-in
        // font, so nothing resolves through here. Mounting the working
        // directory would let a stray future lookup succeed by accident
        // instead of failing loudly.
        let asset_paths = AssetPath::combine(Vec::new());
        MissingAssets {
            scene: scenes::NoAssetsScene::new(install),
            asset_cache: AssetCache::new(
                paths::data_root().to_string_lossy().into_owned(),
                asset_paths,
            ),
            options,
        }
    }

    fn update(&mut self, time: &Time, input_context: &input_context::InputContext) {
        use crate::game_scene::GameScene;
        let calibrated_input = glove_fit::calibrated_input(
            input_context,
            self.options.presentation_mode,
            false,
            dev_params::get(dev_params::GLOVE_FORWARD_CM),
        );
        let input_context = &calibrated_input;
        self.scene.update(
            time,
            input_context,
            &mut self.asset_cache,
            &self.options,
            Vec::new(),
        );
    }

    fn render(&mut self) -> (Vec<SceneObject>, Vector3<f32>, Quaternion<f32>) {
        use crate::game_scene::GameScene;
        self.scene.render(&mut self.asset_cache, &self.options)
    }

    fn render_per_eye(
        &mut self,
        view: Matrix4<f32>,
        projection: Matrix4<f32>,
        screen_size: Vector2<f32>,
    ) -> Vec<SceneObject> {
        use crate::game_scene::GameScene;
        self.scene.render_per_eye(
            &mut self.asset_cache,
            view,
            projection,
            screen_size,
            &self.options,
        )
    }
}

#[cfg(test)]
mod app_tests {
    use super::*;

    fn missing_assets_app() -> App {
        let status = install::InstallStatus {
            data_root: std::path::PathBuf::from("/nowhere"),
            kind: install::InstallKind::Missing,
            found: Vec::new(),
            missing_mods: Vec::new(),
        };
        App::MissingAssets(MissingAssets::new(&status, GameOptions::default()))
    }

    /// The VR runtime derives the tracked head offset from these three, so a
    /// value in the wrong *unit space* silently tilts the panel tens of degrees
    /// off the player's gaze - on the one screen whose whole job is to be read,
    /// and in a state no debug scene can reach (the debug scene runs inside a
    /// real `Game`). They must answer exactly as an uncrouched player does.
    #[test]
    fn the_missing_assets_pose_matches_a_standing_player() {
        let app = missing_assets_app();
        assert_eq!(
            app.player_center_above_floor(),
            physics::player_center_above_floor(false)
        );
        assert_eq!(
            app.player_eye_cap_above_center(),
            physics::player_eye_cap_above_center(false)
        );
        assert_eq!(app.player_eye_height(), PLAYER_EYE_HEIGHT);
    }

    /// The specific mix-up that shipped: `PLAYER_EYE_HEIGHT` is an *unscaled*
    /// eye height, while these two are *scaled* world units. Returning the
    /// former for either is wrong by a factor of `SCALE_FACTOR`.
    #[test]
    fn the_pose_accessors_are_in_scaled_world_units() {
        let app = missing_assets_app();
        assert!(app.player_center_above_floor() < PLAYER_EYE_HEIGHT);
        assert!(app.player_eye_cap_above_center() > 0.0);
        assert!(app.player_eye_cap_above_center() < PLAYER_EYE_HEIGHT);
    }
}

pub mod tricorder;

pub mod lip_sync;
mod model_frame_animation;
pub mod monster_idle;
pub mod plant_animation;
