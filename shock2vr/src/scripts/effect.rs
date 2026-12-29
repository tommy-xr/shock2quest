use cgmath::{Matrix4, Point3, Quaternion, Vector2, Vector3, Vector4};
use dark::{
    EnvSoundQuery,
    motion::{MotionQueryItem, MotionQuerySelectionStrategy},
    properties::{
        AIAlertLevel, AIMode, KeyCard, ObjectState, PropGunState, PropReplicatorHackedContents,
        QuestBitValue, TeleportSource,
    },
};
use engine::audio::AudioHandle;
use shipyard::EntityId;
use std::time::Duration;

use crate::{
    gui::{GuiComponentRenderInfo, GuiHandle},
    mission::entity_creator::CreateEntityOptions,
    vr_config::Handedness,
};

use super::Message;

/// How a level transition initializes the destination player's HP/PSI pools.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerVitalsTransition {
    /// Carry the live pools into the destination. This is the normal behavior
    /// for deck changes, reloads, and station training-year transitions.
    Preserve,
    /// Let the destination derive fresh pools from its player template,
    /// selected career, and persistent traits. Used when character creation
    /// deliberately selects the first career loadout.
    InitializeFromDestination,
}

#[derive(Clone, Debug)]
pub enum GlobalEffect {
    PlayerRadiationHit {
        damage: f32,
    },
    /// Over-held psi charge: the view's rim flashes white.
    PsiBurnout,
    // Save the game state to the given file_name
    Save {
        file_name: String,
    },

    // Load the game state from the given file_naem
    Load {
        file_name: String,
    },

    /// Floor-selector travel: carry eligible objects from the departure room.
    ElevatorTransition {
        level_file: String,
        marker: i32,
    },

    TransitionLevel {
        level_file: String,
        loc: Option<i32>,
        entities_to_trigger: Vec<String>,
        vitals_transition: PlayerVitalsTransition,
    },

    // Test the reload functionality (as if saving + loading)
    TestReload,

    /// The player died with no reconstruction available: replace the mission
    /// with the game-over screen, which offers the load/quit recovery path.
    GameOver,

    /// Open the load-game screen (the Tri-Optimum archive database), replacing
    /// whatever scene is active.
    ShowLoadGame,

    /// Return to the main menu, replacing whatever scene is active.
    ShowMainMenu,

    /// Begin a fresh campaign with a fixed difficulty, clearing the previous ledger.
    StartNewCampaign {
        difficulty: dark::gamesys::Difficulty,
    },

    /// Begin a fresh horde run with its own difficulty and campaign state.
    StartNewHorde {
        difficulty: dark::gamesys::Difficulty,
    },

    /// Open the pause menu over the active scene. The scene cannot open it
    /// itself - the overlay is `Game`'s, and a paused scene is not updated at
    /// all - so the cyber interface's system button asks for it this way.
    OpenPauseMenu,
    ShowHordeReport {
        wave: u32,
        stats: crate::horde_stats::HordeBattleStats,
    },

    /// Open the Developer screen (live-tunable runtime parameters), replacing
    /// whatever scene is active. Reached from the main menu; the pause menu
    /// hosts the same panel as an overlay page instead, so a mission is never
    /// unloaded to reach it.
    ShowDeveloper,

    /// Launch the named debug scene (see `scenes::DEBUG_SCENES`), replacing
    /// whatever scene is active. Reached from the Developer screen's launcher:
    /// on a headset the runtime picks its scene from a file at startup, so
    /// without an in-game entry point a scene change costs an APK relaunch.
    LaunchDebugScene {
        name: String,
    },

    /// Play `video` full-screen, replacing whatever scene is active, and
    /// dispatch `then` once it finishes. The name is resolved by
    /// `scenes::resolve_cutscene_path`; a video that cannot be opened is skipped
    /// straight to `then` rather than stranding the player.
    ///
    /// Handling this saves the scene being replaced - to the in-memory level
    /// ledger, and as the quest bits / held items / vitals a `then` transition
    /// carries forward. Without that the cutscene's own empty world would be
    /// what a chargen transition handed the next level, wiping the player's
    /// career, training year, inventory and health.
    PlayCutscene {
        video: String,
        then: Box<GlobalEffect>,
    },

    /// Play the retail ending and enter the campaign's terminal state.
    CompleteCampaign,

    /// The player just lost `damage` hit points. Handled by `Game`, which owns
    /// the view-locked hit tint (see `crate::hit_feedback`) the same way it
    /// owns the pause menu - the layer has to sit over whatever scene is
    /// running, and the tracked head pose it hangs from lives there.
    PlayerHit {
        damage: f32,
    },

    /// Show the character-creation debrief page - the `res/strings/CHARGEN.STR`
    /// entry `text_key` on the original `DEBRIEF.PCX` screen - and dispatch
    /// `then` when the player continues.
    ///
    /// A screen rather than an overlay, so the page owns the moment the way the
    /// original does. Like [`PlayCutscene`](GlobalEffect::PlayCutscene) it
    /// replaces the mission scene, so handling it saves that scene: a `then`
    /// transition has to carry the player's career, training year, inventory
    /// and vitals, not the empty world of the screen that stood in for it.
    ShowDebrief {
        text_key: String,
        then: Box<GlobalEffect>,
    },

    // Quit the game (e.g. from the main menu). The runtime is responsible for
    // observing this via `Game::should_quit` and closing its window.
    Quit,
}

impl GlobalEffect {
    /// Play `video` first and dispatch `self` when it ends.
    ///
    /// Movie names are not present in the mission or gamesys data - the original
    /// picked them in its engine/game-script code - so each authored moment
    /// names its own video at the site that emits the transition.
    pub fn after_cutscene(self, video: &str) -> Self {
        GlobalEffect::PlayCutscene {
            video: video.to_owned(),
            then: Box::new(self),
        }
    }

    /// Show the debrief page for `text_key` first and dispatch `self` when the
    /// player continues.
    pub fn after_debrief(self, text_key: &str) -> Self {
        GlobalEffect::ShowDebrief {
            text_key: text_key.to_owned(),
            then: Box::new(self),
        }
    }

    /// The new-game boot into `level_file`: map-default spawn, no triggers,
    /// vitals initialized from the destination. Shared by the main menu's New
    /// Game and the developer launcher's Missions tab so the two boots cannot
    /// drift.
    pub fn new_game_transition(level_file: String) -> Self {
        GlobalEffect::TransitionLevel {
            level_file,
            loc: None,
            entities_to_trigger: vec![],
            vitals_transition: PlayerVitalsTransition::InitializeFromDestination,
        }
    }
}

#[derive(Clone, Debug)]
pub enum AIPropertyUpdate {
    Alertness {
        level: AIAlertLevel,
        peak: AIAlertLevel,
    },
    Mode {
        mode: AIMode,
    },
    /// Name of the behavior the AI is currently running (debug introspection)
    Behavior {
        name: String,
    },
    /// Horizontal locomotion speed scale (heading-error / arrival
    /// coupling); consumed by the animation velocity write
    LocomotionScale {
        scale: f32,
    },
    /// Pace of the AI's animation clock (see `RuntimePropAIAnimationSpeed`).
    AnimationSpeed {
        speed: f32,
    },
    /// Skeletal flight motor velocity, consumed by animation integration.
    FlightVelocity {
        velocity: Vector3<f32>,
    },
    /// What the AI knows about its target (last-known position + current
    /// line of sight) - drives non-omniscient chase steering
    TargetAwareness {
        last_known_pos: Vector3<f32>,
        has_line_of_sight: bool,
    },
    /// The AI forgot its target (fully calmed / position consumed by a
    /// search) - chase falls back to the true player position again
    ClearTargetAwareness,
    /// Enable or disable the authored Dark `AI_Patrol` property. A true
    /// patrol-chain dead end disables it, matching the original ability.
    PatrolEnabled {
        enabled: bool,
    },
}

#[derive(Clone, Debug)]
pub enum Effect {
    BeginItemUse {
        request: super::item_psi::ItemUse,
    },
    ApplyItemUse {
        request: super::item_psi::ItemUse,
        target: EntityId,
    },
    SetPsiSword {
        amp: EntityId,
        enabled: bool,
    },
    NoEffect,
    /// Developer shortcuts for immediate full intoxication or sobriety.
    MaxPlayerAlcohol,
    ClearPlayerAlcohol,
    /// Cheat: add stored contamination directly, regardless of protection.
    AddPlayerHazard {
        toxin: bool,
        amount: f32,
    },
    ApplyHazard {
        entity_id: EntityId,
        toxin: bool,
        amount: f32,
    },
    RadiationRoom {
        entity_id: EntityId,
        entered: bool,
    },
    ClearHazard {
        toxin: bool,
    },
    ClearEnvironmentalRadiation,
    UseToxinPatch {
        entity_id: EntityId,
        amount: f32,
    },
    UnequipArmor {
        entity_id: EntityId,
    },
    DrainWormArmor {
        entity_id: EntityId,
        ticks: i32,
    },
    EquipArmor {
        entity_id: EntityId,
    },
    ToggleArmor {
        entity_id: EntityId,
    },
    InstallWeaponUpgrade {
        entity_id: EntityId,
        choice: crate::weapon_upgrades::WeaponUpgrade,
        expected_tier: usize,
        payment: crate::weapon_installation::Payment,
    },
    SetWeaponAccessory {
        entity_id: EntityId,
        accessory: crate::weapon_upgrades::WeaponAccessory,
        enabled: bool,
    },
    ToggleImplant {
        entity_id: EntityId,
    },
    EquipImplant {
        entity_id: EntityId,
        slot: u8,
    },
    UnequipImplant {
        entity_id: EntityId,
    },
    AdjustEquipmentEnergy {
        entity_id: EntityId,
        amount: f32,
        recharge: bool,
    },

    AwardXP {
        amount: i32,
        /// Retail AddExp's verbose flag. Rewards with their own summary stay quiet.
        verbose: bool,
    },

    /// Report a collected item while its name and stack count still exist.
    /// Explicit collection scripts emit this before destroying the pickup.
    ReportPickup {
        entity_id: EntityId,
    },

    /// Install a cartridge's authored bits and consume it atomically.
    InstallMiniGames {
        entity_id: EntityId,
    },

    UpdateOverWorld {
        entity_id: EntityId,
        command: crate::overworld_game::Command,
    },

    UnlockMiniGames {
        games: u32,
    },

    RecordMiniGameScore {
        game: u8,
        score: crate::mini_game_scores::MiniGameScore,
    },

    /// Resolve a world slot-machine wager atomically in the effect applier.
    PlaySlotMachine {
        entity_id: EntityId,
    },

    /// Award nanites (the game's money) directly to the player's persistent
    /// stat balance - the collect side of the "nanites as a player stat"
    /// model. Emitted by `internal_nanites_script` on Frob.
    AwardNanites {
        amount: i32,
    },

    /// Debit nanites from the player's persistent stat balance, clamped at 0.
    /// Spend paths debit the stat first, falling back to legacy carried
    /// nanite stacks (`AdjustStackCount`/`DestroyEntity`) for any remainder -
    /// see `scripts::script_util::spend_player_nanites`.
    SpendNanites {
        amount: i32,
    },

    /// Authored training pool assignment, without combat damage feedback.
    SetPlayerHitPoints {
        hit_points: i32,
    },

    AdjustHitPoints {
        entity_id: EntityId,
        delta: i32,
    },

    /// Adjust an item's stack count (`P$StackCoun`) by `delta`. The caller is
    /// responsible for destroying a stack it exhausts; this effect is used by
    /// authored-currency operations such as the HRM hacking board.
    AdjustStackCount {
        entity_id: EntityId,
        delta: i32,
    },

    /// Adjust a weapon's current clip ammo (`PropGunState.ammo`) by `delta`
    /// (negative to consume). No-op for entities without a gun state.
    AdjustAmmo {
        entity_id: EntityId,
        delta: i32,
    },

    /// Move a gun's condition (`PropGunState.condition`, a 0..100 percentage)
    /// by `delta`, clamped to that range: negative for the wear a shot costs,
    /// positive for the points the maintenance tool restores. No-op for
    /// entities without a gun state.
    AdjustWeaponCondition {
        entity_id: EntityId,
        delta: f32,
    },

    /// Start the wait a gun's fire setting imposes between shots
    /// (`RuntimePropShotCooldown`), in seconds. Pulls during it do nothing.
    BeginShotCooldown {
        entity_id: EntityId,
        seconds: f32,
    },

    /// Raise an energy weapon's charge to at least its authored capacity.
    /// Applied against the live gun state so duplicate recharge messages in one
    /// tick remain idempotent. No-op for entities without a gun state.
    RechargeAmmo {
        entity_id: EntityId,
        capacity: i32,
    },

    /// Cycle the explicit held weapon (or the preferred gun when None) to its
    /// next ammo type (the next
    /// `Projectile` link). No-op when no weapon is wielded or it has fewer than
    /// two projectile links, or while its magazine still has loaded rounds.
    CycleAmmo {
        weapon: Option<EntityId>,
    },

    /// Switch `entity_id`'s gun to fire setting `setting`, remapping its
    /// selected ammo type by `ProjectileOptions.order` so the same ammo stays
    /// chosen across the switch. No-op for a gun with no second fire mode.
    SetGunSetting {
        entity_id: EntityId,
        setting: i32,
    },

    /// Switch a gun to its other fire setting.
    ///
    /// `hand` names the gun, as [`Effect::EjectClip`] does: `Some(hand)` is the
    /// gun in that hand - what a per-hand face button means, so a dual-wielding
    /// player switches the one they pressed - and `None` is the hand-agnostic
    /// `InputAction::CycleGunSetting`, meaning whichever weapon is wielded.
    ///
    /// No-op when that hand holds no weapon, or the gun has no second mode
    /// (turrets, the psi amp).
    CycleGunSetting {
        hand: Option<Handedness>,
    },

    /// Open settings for the explicit held weapon, or the preferred gun when
    /// None. An explicit target that was put away never falls back.
    OpenWeaponSettings {
        weapon: Option<EntityId>,
        upgrade_device: Option<EntityId>,
        /// Inventory USE keeps the gun carried instead of equipping it.
        from_inventory: bool,
    },

    /// Show the selected held/scanned gun in the existing description reader.
    OpenWeaponDescription {
        weapon: EntityId,
    },

    /// Eject `entity_id`'s magazine back to the backpack, as clips of the ammo
    /// type the rounds already are. No-op for an empty gun, or one whose
    /// projectile has no clip archetype to return to.
    UnloadWeapon {
        entity_id: EntityId,
    },

    /// Equip a weapon of this gamesys class from the player's carried items.
    /// The handler resolves the live entity through the template hierarchy and
    /// then reuses `GrabEntity`, so no item is spawned and a displaced flat
    /// weapon returns to the backpack.
    EquipCarriedWeapon {
        class_template_id: i32,
    },

    /// Toggle the flat-mode "use" (metagame) mode - cursor-driven UI over the
    /// 3D view, as the original game does on Tab. Currently only tracks the
    /// mode (introspectable via the debug runtime's `GET /v1/ui`); the cursor
    /// and panel presentation land with the flat UI host. No-op in VR.
    ToggleUseMode,

    /// Start or stop authoring the held item's grip with tracked hands (VR
    /// developer tool; see `interaction::pose_tool`). No-op in flat.
    ToggleGripPoseTool,

    /// Leave the flat-mode "use" (metagame) mode and dismiss any open MFD
    /// panel, idempotently. Unlike [`Effect::ToggleUseMode`] this only ever
    /// closes, so the pause menu can suspend the metagame without having to
    /// know how many toggles it would take. No-op in VR.
    CloseUseMode,

    /// Open the presentation's object-bound panel slot - a flat MFD or a VR
    /// world quad - emitted by `GuiScript` when its entity is frobbed. This
    /// mirrors the original engine's frob-script overlay flow
    /// (`cShockGameSrv::Keypad`).
    BeginPsiHack {
        amp: EntityId,
        target: EntityId,
        psi: i32,
        cost: i32,
    },
    EndPsiHack,

    OpenPanel {
        entity: EntityId,
    },
    /// Show `entity` in the query panel, as the scanner or "?" would.
    InspectEntity {
        entity_id: EntityId,
    },

    /// Start or resume research on a carried researchable object.
    BeginResearch {
        entity_id: EntityId,
    },

    /// Read the collected research journal without requiring a live specimen.
    OpenResearchReports,
    /// Explicit research MFD suspend control.
    SuspendResearch,

    /// Offer one carried chemical to the active research project, or to
    /// `specimen`'s (which then becomes the active one). The handler consumes
    /// it only when it matches that project's currently authored gate.
    /// `released`: a VR hand just let go of it, so it is in no hand, container
    /// or world yet, and whatever is not used up is put back.
    UseResearchChemical {
        entity_id: EntityId,
        specimen: Option<EntityId>,
        released: bool,
    },

    /// Record an audio log the player just frobbed into the persistent
    /// collection (`QuestInfo`), then retire the pickup's world presence.
    /// Emitted by the log disc's `MediaGui` on frob. `deck`/`log` are the
    /// durable identity later localized by the player-owned reader host.
    CollectLog {
        entity_id: EntityId,
        deck: u32,
        log: u32,
    },

    /// Play back the newest unread audio log (the original's
    /// `play_unread_log`), falling back to replaying the newest collected log
    /// once all are read. Opens the localized player-owned reader before
    /// marking it read and playing its `LOG<dd><nn>` audio. No-op only when the
    /// collection is empty or the authored transcript is unavailable.
    /// Carries no payload: both presentations place the reader from state
    /// they already own - flat's MFD slot, and VR's head-anchored cyber-
    /// interface anchor, which tracks the live head pose rather than a
    /// rotation sampled at the input edge.
    ReadLastUnreadLog,
    /// Open one PDA entry (picked from the LOGS list) in the same reader.
    ReadPdaEntry(crate::quest_info::PdaEntry),
    /// The reader's return button: close it and show the LOGS list on the
    /// entry's deck and tab.
    ReturnToPda(crate::quest_info::PdaEntry),

    /// Apply a completed tap/hold only while this exact gun remains in this hand.
    PsiAmpButton {
        hand: crate::Handedness,
        amp: EntityId,
        long_press: bool,
        epoch: u64,
    },
    HeldGunButton {
        hand: Handedness,
        weapon: EntityId,
        long_press: bool,
    },

    /// Return a gun's loaded magazine to the backpack reserve, as clips of the
    /// ammo type the rounds already are (`reload::unload_to_reserve`). No
    /// physical clip is dropped into the world.
    ///
    /// `hand` names the gun: `Some(hand)` is the gun in that hand, which is
    /// what a per-hand face button means and what makes the eject dual-wield
    /// safe; `None` is the hand-agnostic `InputAction::EjectClip` and means
    /// whichever weapon is wielded.
    ///
    /// No-op with nothing loaded, and on a weapon whose ammo has no clip
    /// archetype to return to (an energy weapon).
    EjectClip {
        hand: Option<Handedness>,
    },

    /// A face button was pressed on one hand, before anything decided what it
    /// means. The mission resolves it against what that hand holds and
    /// whether the cyber interface is up - see [`crate::hand_buttons`] - and
    /// emits the resolved effect, if any.
    HandButton {
        hand: Handedness,
        button: crate::hand_buttons::HandButton,
    },

    /// Toggle the flat-mode automap panel (the original's BIOFULL MAP button /
    /// `M` key, `kOverlayMap 26`). Opens the wide map MFD bound to the
    /// synthetic map-panel entity, or closes it if it is already open. No-op in
    /// VR and in scenes without a map panel.
    ToggleMap,

    /// Unlock the help topics in an info terminal's `P$HelpText` mask
    /// (persisted in `QuestInfo`, in unlock order).
    UnlockHelp {
        bits: u32,
    },

    /// Mark an automap location as explored for the current mission (persisted
    /// in `QuestInfo`, the original's mission-scoped `EXPLORED[64]` file-var).
    /// Emitted by `CoreRoom` when the player enters a room whose room object
    /// carries `PropMapLoc`.
    RevealMapLocation {
        location: i32,
    },

    /// Step the psi selection one place along an axis, skipping powers not in
    /// `PlayerPsiKnownPowers` and wrapping. `Any` is the single-key cycle
    /// (`InputAction::CyclePsiPower`); `Tier`/`Power` are the AMMOFULL
    /// readout's four arrows. See [`crate::psi::step_selection`].
    StepPsiSelection {
        axis: crate::psi::PsiSelectionAxis,
        forward: bool,
    },

    /// Select the psi power with this **power id** outright, rather than
    /// stepping to it - a click on the selection MFD's grid. Ignored unless
    /// the player is trained in that power, so the guard holds for every way
    /// in (a click, HTTP) exactly as it does for a step.
    SelectPsiPower {
        power_id: i32,
    },

    /// Page the psi selection MFD to a tier (`crate::psi::PsiPanelTier`).
    /// Browsing only: the power the amp will cast is untouched.
    SetPsiBrowsedTier {
        tier: i32,
    },

    /// Open the psi power selection MFD in the presentation's panel slot.
    /// No-op unless the psi amp is wielded. In VR it also brings up the cyber
    /// interface around the panel (the slot is only presented there), and a
    /// second press is its own inverse - see `Effect::ReadLastUnreadLog`.
    OpenPsiPowers,

    /// Jump once, as [`crate::input::InputAction::Jump`] means it: a Quest
    /// hand's lower face button, or an injected `Jump` action. The ordinary
    /// jump is the held `InputContext::jump` channel every runtime provides;
    /// this latches one frame of it, so the physics controller sees exactly
    /// one rising edge whichever way the request arrived.
    Jump,

    /// Train the player in a psi power (insert its template id into
    /// `PlayerPsiKnownPowers`), making it selectable and castable - for
    /// trainers and debug tooling. No-op if already trained.
    GrantPsiPower {
        template_id: i32,
    },

    /// Validate the unlocked tier, learned set and authored module price,
    /// then purchase one discipline atomically.
    PurchasePsiPower {
        template_id: i32,
    },

    /// Deduct psi points from the player's pool (`PropPsiState`), clamped at
    /// zero. Emitted by the psi amp when a power is cast.
    SpendPsiPoints {
        amount: i32,
    },

    /// Set the player's current psi-point pool, clamped to `[0, max]`.
    /// Emitted by authored psi consumables and training-room scripts.
    SetPsiPoints {
        points: i32,
    },

    /// Atomically restore the live player's psi pool and consume one unit of
    /// the originating booster. Applied against live state so simultaneous
    /// uses add independently, while an already-full pool or an already-used
    /// entity remains untouched.
    UsePsiKit {
        entity_id: EntityId,
        amount: i32,
    },

    /// Apply a carried stat booster's timed bonuses to the player and consume
    /// one unit. Reusing a booster restarts its timer rather than stacking.
    /// Like psi stat bonuses, the remaining time survives level changes and saves.
    UseStatBooster {
        entity_id: EntityId,
        boosts: Vec<(crate::player_stats::Stat, i32)>,
        duration: std::time::Duration,
    },

    /// Start (or restart) the Speed Boost hypo's timer and consume one unit.
    UseSpeedBoost {
        entity_id: EntityId,
        duration: std::time::Duration,
    },

    /// Atomically use one food/drink or diagnostic module against the live
    /// player, decrementing a stack or destroying its final item. Even full
    /// health consumes one; healing is clamped to the authored maximum.
    UseComestible {
        entity_id: EntityId,
        hit_points: i32,
    },

    /// Retail Liquor: heal one HP, subtract four PSI (floored at zero), play
    /// Activate and consume one carried bottle, even at full HP or zero PSI.
    UseLiquor {
        entity_id: EntityId,
    },

    /// Consume one Med Patch / Medical Kit and queue its retail timed healing
    /// course. Invalid and full-health uses leave the source item untouched.
    UseHealingItem {
        entity_id: EntityId,
        total: i32,
        pulse: i32,
        first_pulse_secs: f32,
        pulse_interval_secs: f32,
    },

    /// Atomically subtract one retail Rad Patch dose from the live player's
    /// accumulated radiation and consume one source unit. A zero-radiation
    /// use leaves the item untouched.
    UseRadiationPatch {
        entity_id: EntityId,
        amount: f32,
    },

    /// Install a soft on the character sheet and consume the object it came
    /// from. Emitted by `scripts::auto_install_soft` when a soft is frobbed in
    /// the world or taken from a container. The applier does the atomic
    /// compare (installing only ever raises the version) so a redundant soft
    /// is reported rather than downgrading the sheet; either way the object is
    /// consumed - softs never occupy inventory.
    InstallSoftware {
        entity_id: EntityId,
        software: crate::player_stats::Software,
        level: i32,
    },

    /// End one sustained power while preserving the others.
    DeactivatePsiPower {
        template_id: i32,
    },

    /// Activate (or refresh) a sustained psi power on the player for
    /// `duration_secs` (`ActivePsiPowers` unique). Emitted by the psi amp
    /// when a sustained (activation type 1) power is cast; a per-frame tick
    /// in `MissionCore::update` counts the duration down and expires it.
    ActivatePsiPower {
        template_id: i32,
        name: String,
        duration_secs: f32,
    },

    /// Set the psi amp's hold-to-overload meter state
    /// (`RuntimePropPsiCharge`) on the amp entity - drives the HUD meter and
    /// debug introspection while a charge is in progress or flashing its
    /// result.
    SetPsiCharge {
        entity_id: EntityId,
        fraction: f32,
        phase: crate::runtime_props::PsiChargePhase,
    },

    /// Remove the psi amp's charge meter state (charge resolved and the
    /// result flash expired).
    ClearPsiCharge {
        entity_id: EntityId,
    },

    /// Reload the explicit held weapon (or preferred gun when None) from compatible backpack reserve,
    /// up to the magazine capacity of its selected fire setting. No-op when no
    /// weapon is wielded, it has no gun state / clip, or no matching reserve is
    /// carried.
    ReloadWeapon {
        weapon: Option<EntityId>,
    },

    ApplyForce {
        entity_id: EntityId,
        force: Vector3<f32>,
    },

    /// A radius stim blast (explosions): entities within `radius` of `center`
    /// receive the stim at `intensity` with linear distance falloff - damage
    /// is resolved per target through its receptrons for `stim_template_id`
    /// (no receptron = no response) - and every dynamic body in range is
    /// shoved outward. Emitted once by `internal_explosion` from the entity's
    /// arSrcDesc data.
    RadiusBlast {
        source_entity_id: EntityId,
        center: Vector3<f32>,
        radius: f32,
        intensity: f32,
        stim_template_id: i32,
    },

    /// Persistent radius stimulus without an explosion's physical impulse.
    /// Radiation sources refresh this every frame while their player is in
    /// range; the player status integrates the ambient exposure separately.
    RadiusStim {
        /// False for authored constant-intensity clouds; true for existing blasts/hazards.
        linear_falloff: bool,
        source_entity_id: Option<EntityId>,
        center: Vector3<f32>,
        radius: f32,
        intensity: f32,
        stim_template_id: i32,
    },

    /// A player-caused noise. Range is scaled by listener acuity and cover.
    /// Source identity excludes the emitting collider from acoustic rays.
    RaiseNoise {
        source: EntityId,
        origin: Vector3<f32>,
        radius: f32,
    },

    ChangeModel {
        entity_id: EntityId,
        model_name: String,
    },
    /// Undo a `ChangeModel` on an entity that had no model to begin with -
    /// the inverse of the VR wield swap for the PsiSword, whose gamesys
    /// template authors only `PropLimbModel` and so renders nothing until it
    /// is wielded. Without it a dropped PsiSword would keep the first-person
    /// arm mesh (and its animation player) lying in the world forever.
    ClearModel {
        entity_id: EntityId,
    },
    CreateEntityByTemplateName {
        source_entity_id: EntityId,
        template_name: String,
        position: Point3<f32>,
        orientation: Quaternion<f32>,
        initial_velocity: Vector3<f32>,
        /// How the fresh entity is built. A Tweq emitter passes
        /// `launch_projectile` because Dark hands its emissions to
        /// `launchProjectile`; a payload that is a creature must not, or the
        /// authored projectile sphere replaces its selection collider (the
        /// Swarm's is zero-radius, leaving nothing to shoot at).
        options: CreateEntityOptions,
    },

    /// Deploy the authored proximity sensor and link its lifetime to the mine.
    ArmProximityGrenade {
        entity_id: EntityId,
    },

    /// StunFX presentation follows the AI motion lifetime, including restoration.
    SetStunFx {
        entity_id: EntityId,
        active: bool,
    },

    /// Validate and create the authored solid barrier, charging only a successful placement.
    PsiBarrier {
        amp: EntityId,
        cost: i32,
        hit_points: i32,
    },

    CreateEntity {
        template_id: i32,
        position: Point3<f32>,
        orientation: Quaternion<f32>,
        root_transform: Matrix4<f32>,
        options: CreateEntityOptions,
    },

    /// Fill `entity_id`'s corpse from its authored loot table (`P$LootInfo`),
    /// the moment it dies. The roll needs the gamesys archetype names, the
    /// campaign difficulty and the player's O/S upgrades, none of which a
    /// script can reach, so the whole generation lives in the applier.
    GenerateLoot {
        entity_id: EntityId,
    },

    /// Create `template_id` directly inside `container_entity_id`'s grid - the
    /// script cannot do this itself, because the fresh entity's id only exists
    /// once creation has run. The deposit follows the ordinary container rules
    /// (stack merge, then first cell that fits the item's footprint), so loot
    /// added this way reconciles with whatever the container already holds. A
    /// container with no room refuses it and the fresh entity is destroyed
    /// rather than left lying in the world.
    CreateEntityInContainer {
        template_id: i32,
        container_entity_id: EntityId,
    },

    /// `TrapSpawn` creation with the Dark ecology bookkeeping that cannot be
    /// expressed until the fresh runtime entity id exists.
    SpawnEcologyEntity {
        template_name: String,
        spawn_point: EntityId,
        ecology_type: Option<i32>,
        goto_player: bool,
    },

    HealingPulse {
        amp: EntityId,
    },

    /// Revalidate and acquire an aimed world item before spending psi.
    /// Set the current-position marker or recall to it, spending the authored cost.
    PsiTeleport {
        amp: EntityId,
        cost: i32,
    },
    ClearPsiTeleport,

    PsiPull {
        amp: EntityId,
        cost: i32,
        hand: Option<usize>,
    },

    PsiDrainVisual {
        from: Vector3<f32>,
        to: Vector3<f32>,
    },
    /// Where a traveling shot struck, so its trail reaches the impact: the
    /// shot is destroyed before its trail would sample it there.
    ProjectileTrailEnd {
        entity_id: EntityId,
        point: Vector3<f32>,
    },

    DrawDebugLines {
        lines: Vec<(Point3<f32>, Point3<f32>, Vector4<f32>)>,
    },

    /// Play the flat melee viewmodel's swing animation for `entity_id` (the
    /// wielded melee weapon). Emitted by the melee attack; a no-op in VR.
    FlatMeleeSwing {
        entity_id: EntityId,
        bonus_damage: f32,
    },

    SetMeleeCharge {
        entity_id: EntityId,
        fraction: Option<f32>,
        held_seconds: Option<f32>,
    },

    DestroyEntity {
        entity_id: EntityId,
    },
    DropEntityInfo {
        parent_entity_id: EntityId,
        dropped_entity_id: EntityId,
    },
    WithdrawChestItem {
        source: EntityId,
        slot: usize,
        hand: Handedness,
    },
    WithdrawPouchAmmo {
        weapon: EntityId,
        /// The chosen ammo type; `None` is a battery.
        projectile: Option<i32>,
        hand: Handedness,
    },
    GrabEntity {
        entity_id: EntityId,
        hand: Handedness,
        current_parent_id: Option<EntityId>,
    },
    SlayEntity {
        entity_id: EntityId,
    },

    /// Keep the animated corpse grounded and lootable without blocking characters.
    MakeCorpseNonBlocking {
        entity_id: EntityId,
    },

    /// Debug-runtime reproduction of one authored motion, without choosing
    /// randomly among a schema's attacks. Still emits normal animation flags.
    DebugPlayMotion {
        entity_id: EntityId,
        name: String,
    },

    /// Play the matching clip next, replacing any clip still playing, over the
    /// incoming clip's authored blend (see `AnimationPlayer::queue_animation`).
    QueueAnimationBySchema {
        // ActorType, MotActorTags get inferred from the entity id
        entity_id: EntityId,
        selection_strategy: MotionQuerySelectionStrategy,
        /// Queries tried in order; the first one that matches a motion wins.
        /// Lets a caller prefer a creature's directly-keyed clips and fall
        /// back to a context-tagged variant only when there are none.
        motion_queries: Vec<Vec<MotionQueryItem>>,
    },

    /// Like `QueueAnimationBySchema`, but an interruption: the cross-fade
    /// from the current pose is floored so even a zero-blend clip doesn't pop
    /// (see `AnimationPlayer::play_animation`). Used for reactions that must
    /// not wait for the in-flight clip, e.g. death.
    PlayAnimationBySchema {
        entity_id: EntityId,
        selection_strategy: MotionQuerySelectionStrategy,
        /// Queries tried in order; the first one that matches a motion wins.
        motion_queries: Vec<Vec<MotionQueryItem>>,
    },

    /// Pivot in place with the creature's own authored turn clip: the applier
    /// picks the stand-schema clip whose authored facing change is nearest
    /// `delta` and plays it, reporting back with `TurnClipStarted`. No clip
    /// covers a small pivot, and a creature without turn clips gets none -
    /// then nothing plays and the applier answers `TurnClipCancelled`.
    ///
    /// Every answer echoes `token`, so a report belonging to a pivot the
    /// requester has already abandoned is recognisable and ignorable.
    PlayTurnClip {
        entity_id: EntityId,
        /// This request's identity, echoed by every report about it.
        token: u64,
        delta: cgmath::Deg<f32>,
        /// The longest turn the creature can afford to stand still for.
        max_seconds: f32,
    },

    ReplaceEntity {
        entity_id: EntityId,
        template_id: i32,
    },

    /// Revalidate and apply one explicit inventory-tool use before the next.
    ApplyItemTool {
        tool: EntityId,
        target: Option<EntityId>,
    },

    ContinueHorde,
    StartHordeWave {
        wave: u32,
    },

    Send {
        msg: Message,
    },
    /// A relay or timer preserves the activation that requested this message.
    SendWithOrigin {
        msg: Message,
        origin: super::MessageOrigin,
    },
    PlayEmail {
        deck: u32,
        email: u32,
        force: bool,
    },
    /// A gun fired a round; routed to its holding and support hands as haptics.
    WeaponRecoil {
        entity_id: EntityId,
    },
    /// An AI (creature or turret) fired: spawn its muzzle flash sprite and smoke at `frame`
    /// (origin at the muzzle, +Z along the shot).
    AiMuzzleParticles {
        shooter: EntityId,
        kind: crate::particle_effects::AiMuzzle,
        frame: Matrix4<f32>,
    },
    /// A flat animation reached the chamber's ejection event. Resolve the
    /// current weapon transform when applied, after this frame's placement.
    EjectWeaponCasings {
        entity_id: EntityId,
    },
    /// One-shot controller feedback. Gameplay describes it; only the runtime
    /// talks to hardware. Transient output is never serialized into saves.
    HandHaptic {
        hand: crate::Handedness,
        pulse: crate::haptics::HapticPulse,
    },
    /// A held weapon the player cannot handle springs out of the VR hand
    /// holding it, away from `away_from` (the contact it was refused at),
    /// with a jolt on that hand. No-op unless a VR hand holds it.
    FumbleHeldItem {
        entity_id: EntityId,
        away_from: Option<Vector3<f32>>,
    },
    /// Set an entity's `PropScale` and the rendered transform built from it
    /// (a scale tweq's per-frame size).
    SetScale {
        entity_id: EntityId,
        scale: Vector3<f32>,
    },
    PlaySound {
        handle: AudioHandle,
        name: String,
        /// The entity the sound belongs to, when the emitter knows it. Purely
        /// diagnostic (recorded in `audio_log`); `None` for sounds with no
        /// world source, e.g. cutscene schemas.
        source: Option<EntityId>,
        /// Play positionally at `source`'s location (original-engine object
        /// sound behavior). Only for diegetic emitters anchored in the world
        /// (e.g. TrapSound narrations); non-diegetic audio that must stay at
        /// constant volume - audio logs, cutscene narration, UI feedback -
        /// keeps this false even when it has a `source` for attribution.
        spatial: bool,
    },
    /// [`Effect::PlaySound`] that repeats until `StopSound` when
    /// the schema authors a seamless loop (`P$SchLoopPa`), else plays once.
    /// Opt-in: many authored loops are also played as one-shots.
    PlayLoopingSound {
        handle: AudioHandle,
        name: String,
        /// A world emitter, or None for listener-relative ambience.
        source: Option<EntityId>,
    },
    PlaySpatialLoopingSound {
        handle: AudioHandle,
        name: String,
        source: EntityId,
        gain: f32,
    },
    SetSoundGain {
        handle: AudioHandle,
        gain: f32,
    },
    PlaySpeech {
        entity_id: EntityId,
        voice_index: usize,
        concept: String,
        tags: Vec<(String, String)>,
    },
    /// Raise every stat, skill and psi tier to its cap (the "Max out stats"
    /// cheat). Applied through the same provisioning path the debug HTTP API
    /// uses, so capping, the backpack resize and the health/psi pool refresh
    /// all behave exactly as a trainer purchase would.
    MaxPlayerStats,
    KickHeldGun {
        entity_id: EntityId,
        impulse: crate::weapon_recoil::RecoilImpulse,
        one_hand: crate::weapon_recoil::RecoilImpulse,
    },
    PlayEnvironmentalSound {
        audio_handle: AudioHandle,
        query: EnvSoundQuery,
        position: Vector3<f32>,
    },
    /// Apply a source-level gain after resolving the authored schema. Used by
    /// installed silencers without changing reload, empty or impact sounds.
    PlayEnvironmentalSoundWithGain {
        audio_handle: AudioHandle,
        query: EnvSoundQuery,
        position: Vector3<f32>,
        gain: f32,
    },
    /// Try the authored schema first, using a fallback only when none resolves.
    PlayEnvironmentalSoundWithFallback {
        audio_handle: AudioHandle,
        query: EnvSoundQuery,
        fallback: EnvSoundQuery,
        position: Vector3<f32>,
    },
    /// A qualifying player impact: notify AI only if an authored or fallback
    /// sample actually resolves and plays. Unresolved schemas stay silent.
    PlayImpactSound {
        audio_handle: AudioHandle,
        query: EnvSoundQuery,
        fallback: Option<EnvSoundQuery>,
        position: Vector3<f32>,
        source: EntityId,
    },
    PositionInventory {
        position: Vector3<f32>,
        rotation: Quaternion<f32>,
    },
    /// Standalone-mode music: start the named song and repeat its initial
    /// theme event at clip boundaries, or stop immediately with None.
    SetBackgroundMusic {
        song: Option<String>,
    },
    StopSound {
        handle: AudioHandle,
    },
    /// Start the player-wide security suppression window.
    ActivateSecurityHack {
        duration_seconds: f32,
    },
    /// Raise the station security alarm for `seconds` (the alarm is
    /// refcounted, so overlapping alarms stack). See `security_alarm`.
    RaiseSecurityAlarm {
        seconds: f32,
    },
    /// Remote Electron Tampering reduces the shared alarm deadline.
    ReduceSecurityAlarm {
        seconds: f32,
    },
    /// Stand station security down: clear every outstanding alarm and reset
    /// the alerted ecologies. `from` is the object that did it.
    ClearSecurityAlarm {
        from: EntityId,
    },
    SetPosition {
        entity_id: EntityId,
        position: Vector3<f32>,
    },
    SetRotation {
        entity_id: EntityId,
        rotation: Quaternion<f32>,
    },
    /// Set a physics-driven actor or projectile's velocity without changing its pose.
    SetLinearVelocity {
        entity_id: EntityId,
        velocity: Vector3<f32>,
    },
    SetPositionRotation {
        entity_id: EntityId,
        position: Vector3<f32>,
        rotation: Quaternion<f32>,
    },
    /// LGMD parameter IDs, in degrees or Dark feet according to the model.
    SetObjectParameters {
        entity_id: EntityId,
        parameters: Vec<(i32, f32)>,
    },
    SetJointTransform {
        entity_id: EntityId,
        joint_id: u32,
        transform: Matrix4<f32>,
    },
    SetPlayerPosition {
        position: Vector3<f32>,
        is_teleport: bool,
        /// What repositioned the player. `ScriptedTrap` arrivals suppress
        /// tripwire ENTER (#515); `Locomotion` (debug repositioning) still fires it.
        source: TeleportSource,
    },

    /// Set the player's pawn yaw, used by authored seating/cutscene markers.
    SetPlayerRotation {
        rotation: Quaternion<f32>,
    },

    /// Allow or suppress ordinary player movement and interaction channels.
    /// Discrete recovery actions such as quick-load remain available.
    SetPlayerControlsEnabled {
        enabled: bool,
    },

    /// Full-screen white transition overlay (0.0 = clear, 1.0 = white).
    SetScreenFade {
        alpha: f32,
    },

    /// Remove an entity's `PropTeleported` marker. Emitted by a tripwire once it
    /// has consumed a scripted-teleport arrival, so the ~1s marker can't also
    /// suppress a later walk-in to a *different* nearby tripwire (#515).
    ClearTeleportedMarker {
        entity_id: EntityId,
    },

    /// Transition an object's authored render mode, e.g. LaserShot's delayed reveal.
    SetRenderType {
        entity_id: EntityId,
        render_type: dark::properties::RenderType,
    },

    /// Regenerate a living object's HP against its current pool, after any
    /// queued damage, without treating an authored cap correction as damage.
    RegenerateHitPoints {
        entity_id: EntityId,
        amount: i32,
        cap: i32,
    },

    /// Resolve alpha from the applied HP pool, rather than a script's stale
    /// pre-effect view of damage or regeneration.
    SetRenderAlphaFromHitPoints {
        entity_id: EntityId,
    },

    /// Set an entity's render alpha (Renderer\Transparency (alpha): 1.0 =
    /// opaque, 0.0 = invisible). Drives holo/ghost fades (Transluce scripts,
    /// CS9 cutscene exhibits).
    SetRenderAlpha {
        entity_id: EntityId,
        alpha: f32,
    },

    /// Show or hide an entity (PropHasRefs) - e.g. apparitions materializing
    /// on ApparBegin and vanishing on ApparEnd.
    SetVisibility {
        entity_id: EntityId,
        visible: bool,
    },
    /// Materialization changes references and physics together.
    SetWorldPresence {
        entity_id: EntityId,
        present: bool,
    },
    SetSlayResult {
        entity_id: EntityId,
        result: i32,
    },
    /// Dark damage-service resurrection: restore max HP and notify retained AI.
    ResurrectEntity {
        entity_id: EntityId,
    },

    /// Change allegiance while retaining the entity and its current pose.
    SetAITeam {
        entity_id: EntityId,
        team: dark::properties::AITeam,
    },
    /// Persistently set Dark's `P$ObjState` on one live object. Replicator HRM
    /// success uses Hacked; a critical failure uses Broken. Because ObjState is
    /// a registered Dark property, mission save/load serializes the result.
    SetObjectState {
        entity_id: EntityId,
        state: ObjectState,
    },

    /// Turn one authored particle group (`P$ParticleG`) on or off - e.g. the
    /// recharge station pulsing its attached `RechargeFX` while it charges.
    /// Deactivating also clears the live particle system, so the next
    /// activation restarts the burst from scratch.
    SetParticleActive {
        entity_id: EntityId,
        active: bool,
    },

    /// Persistently switch one authored animated light and update the matching
    /// world-representation lightmap layers. `intensity` is normalized against
    /// the light's authored maximum; `inactive` is stored in `P$AnimLight` so
    /// the state survives mission save/load.
    SetAnimatedLight {
        entity_id: EntityId,
        intensity: f32,
        inactive: bool,
    },

    /// Persistently replace a replicator's hacked catalog. Retail's
    /// `PutBombInReplicator` uses this to add the Command-deck objective item;
    /// the registered Dark property makes the change survive save/load.
    SetReplicatorHackedContents {
        entity_id: EntityId,
        contents: PropReplicatorHackedContents,
    },

    /// Persistently set Dark's `P$EcoState` on one live object - emitted by
    /// `scripts::trigger_ecology` for alarm/recovery transitions. Most
    /// ecologies author no explicit EcoState, so this may create the
    /// component. A registered Dark property, so save/load serializes it.
    SetEcologyState {
        entity_id: EntityId,
        state: i32,
    },

    /// Persistently set Dark's `P$Locked` on one live object - the lock state
    /// `script_util::is_entity_locked` consults. Emitted by the in-world lock
    /// traps; see `scripts::trap_lock`.
    SetLocked {
        entity_id: EntityId,
        locked: bool,
    },

    /// Set `P$UseMsg` on one live object. `ChooseMission` uses it to give the
    /// station's posting traps this year's posting text.
    SetUseMessage {
        entity_id: EntityId,
        message: String,
    },

    /// Persistently set Dark's `P$TransDoor` motion fields (`state` and
    /// `base_location`) on one live object - emitted by `scripts::std_door` so
    /// door motion survives saves.
    SetTranslatingDoorState {
        entity_id: EntityId,
        state: i32,
        base_location: Vector3<f32>,
    },

    /// Persistently set Dark's `P$RotDoor` motion fields on one live object.
    /// Keeping normalized progress lets an interrupted hinged motion resume
    /// faithfully after a save/load.
    SetRotatingDoorState {
        entity_id: EntityId,
        state: i32,
        progress: f32,
    },

    /// Add/remove one room sensor's gravity contribution; overlapping sensors
    /// remain independent even when they link to the same authored archetype.
    SetRoomGravity {
        entity_id: EntityId,
        sensor_id: EntityId,
        gravity_percent: Option<f32>,
    },

    /// Ignore physical contacts for these pairs without changing either object's groups.
    IgnoreCollisionPairs {
        entity_id: EntityId,
        others: Vec<EntityId>,
    },

    ResetGravity {
        entity_id: EntityId,
    },

    /// Set CollisionType=0 and PhysAIColl=false, as Dark's TrapCollideOff does.
    DisableObjectCollisions {
        entity_id: EntityId,
    },
    SetGravity {
        entity_id: EntityId,
        gravity_percent: f32,
    },

    SetQuestBit {
        quest_bit_name: String,
        quest_bit_value: QuestBitValue,
    },

    /// Apply the training-tour reward for `(career, year, tour)` to the player's
    /// persistent stats (in `QuestInfo`). Applied at most once per training
    /// year. Emitted by `ChooseMissionScript` on tour completion.
    GrantTourReward {
        career: crate::career::Career,
        year: u32,
        tour: u32,
    },

    /// Buy one trainer upgrade: atomically validate (cost table + caps +
    /// module balance), spend the cyber modules and raise the target stat /
    /// skill / psi tier in the player's persistent stats. Emitted by
    /// `TrainerGui`; validation lives in `scripts::gui::trainer::upgrade_quote`
    /// so the panel's refusal text and the applied purchase can never diverge.
    TrainerPurchase {
        target: crate::scripts::gui::TrainerTarget,
    },

    /// Buy one replicator item: atomically revalidate the player's live
    /// carried nanite stacks, debit `cost`, then create the item at the
    /// authored output marker. `ReplicatorGui` pre-validates for immediate
    /// refusal text, but the effect handler is authoritative so two
    /// same-frame selections cannot both spend the same balance.
    ReplicatorPurchase {
        replicator: EntityId,
        slot: usize,
        cost: i32,
        template_name: String,
        position: Point3<f32>,
        orientation: Quaternion<f32>,
    },

    /// Acquire an O/S upgrade trait at a trait machine: atomically validate
    /// (machine unused, trait not owned, a free slot), record the trait on the
    /// persistent character sheet, mark the machine used (a quest bit keyed by
    /// its stable mission object id), and apply the trait's live effect where
    /// implemented (Tank, Naturally Able). Emitted by `TraitGui`; purchases
    /// are free, per the original.
    AcquireOsTrait {
        trait_id: u8,
        machine: EntityId,
    },

    SetAIProperty {
        entity_id: EntityId,
        update: AIPropertyUpdate,
    },

    /// Add or remove one named Dark metaproperty and recompose only the
    /// component types contributed by that metaproperty's inheritance branch.
    SetMetaProperty {
        entity_id: EntityId,
        name: String,
        add: bool,
    },

    /// Replace Dark's runtime-only `AICurrentPatrol` relation for one AI.
    /// `None` removes the relation when patrol stops or gives up.
    SetAICurrentPatrol {
        entity_id: EntityId,
        target: Option<EntityId>,
    },

    /// Debug: force the alertness level of every AI in the mission (broadcast
    /// as a SetAlertness message to each creature's script). `pin` holds the
    /// level against decay and keeps target awareness on the player's live
    /// position until cleared by a non-pinned SetAllAIAlertness.
    SetAllAIAlertness {
        level: AIAlertLevel,
        pin: bool,
    },

    AcquireKeyCard {
        key_card: KeyCard,
    },

    TurnOffTweqs {
        entity_id: EntityId,
    },
    TurnOnTweqs {
        entity_id: EntityId,
    },

    /// Defer pure panel layout until preceding effects have selected its host.
    /// Hidden panels discard this request without creating text or components.
    BuildUI {
        parent_entity: EntityId,
        handle: GuiHandle,
        input: crate::gui::GuiFrameInput,
    },

    SetUI {
        parent_entity: EntityId,
        handle: GuiHandle,
        world_offset: Vector3<f32>,
        world_size: Vector2<f32>,
        components: Vec<GuiComponentRenderInfo>,
        sidecar: Option<crate::gui::PanelSidecar>,
    },

    /// Put a line on the HUD's status-message channel, where it stays for the
    /// original's five-second message time.
    ShowMessage {
        text: String,
    },

    /// [`Effect::ShowMessage`] for an authored time instead of the default
    /// (a `TrapMessage`'s `P$MsgTime`).
    ShowMessageFor {
        text: String,
        duration: Duration,
    },

    /// Show a centered interstitial banner - the black title card the original
    /// opens the Earth mission with. `text` may hold two `\n`-separated lines.
    /// Replaces any banner already up.
    ShowBanner {
        text: String,
        duration: Duration,
    },

    /// Derived Survive readout, refreshed from the director after load.
    SetSurvivalStatus(crate::hud::SurvivalStatus),

    ShowWeaponSkillRequirement {
        entity_id: EntityId,
        requirement: crate::weapon_requirements::WeaponSkillRequirement,
    },

    Multiple(Vec<Effect>),
    // Deprecated:
    // Use Multiple instead
    Combined {
        effects: Vec<Effect>,
    },

    GlobalEffect(GlobalEffect),

    /// Interactive pathfinding test system
    PathfindingTest,

    /// Spawn an entity in front of the player (player position is resolved
    /// by the effect handler; head rotation comes from the input context,
    /// since it isn't stored in the world). `auto_wield` lets flat mode pick
    /// the spawn up as the viewmodel when empty-handed - for item spawns
    /// only, never creatures.
    SpawnInFrontOfPlayer {
        template_id: i32,
        head_rotation: Quaternion<f32>,
        auto_wield: bool,
    },

    /// Developer cheat: rain a spread of template instances down around the
    /// player, one per id, so they fall and settle as ordinary world pickups.
    /// Player position is resolved by the effect handler.
    RainItems {
        template_ids: Vec<i32>,
    },

    /// Debug: spawn the next player weapon in front of the player and wield it
    /// as the flat viewmodel (holstering the previously wielded one). Cycles
    /// the SS2 weapon roster for aim/viewmodel testing.
    DebugCycleWeapon {
        head_rotation: Quaternion<f32>,
    },

    /// Advance every creature to its next animation pose. Debug-only, used by the
    /// `debug_hitbox` scene to inspect per-joint hitbox fit across poses.
    DebugCycleHitboxPose,
}

pub(crate) fn recharge_ammo_to_capacity(gun_state: &mut PropGunState, capacity: i32) {
    gun_state.ammo = gun_state.ammo.max(capacity.max(0));
}

/// Move a gun's condition by `delta` (negative wears it, positive restores
/// it). Condition is a 0..100 percentage and stays inside it: a worn-out gun
/// does not accumulate negative condition over the shots it keeps firing, and
/// a maintained one never reads better than new.
pub(crate) fn adjust_condition(gun_state: &mut PropGunState, delta: f32) {
    gun_state.condition = (gun_state.condition + delta).clamp(0.0, 100.0);
}

#[cfg(test)]
mod tests {
    use dark::properties::PropGunState;

    use super::{adjust_condition, recharge_ammo_to_capacity};

    fn gun_state(ammo: i32) -> PropGunState {
        PropGunState {
            ammo,
            condition: 75.0,
            setting: 1,
            modification: 2,
            silence_value: 0.25,
        }
    }

    #[test]
    fn duplicate_same_tick_recharges_are_idempotent_and_preserve_other_state() {
        let mut state = gun_state(0);

        recharge_ammo_to_capacity(&mut state, 100);
        recharge_ammo_to_capacity(&mut state, 100);

        assert_eq!(state.ammo, 100);
        assert_eq!(state.condition, 75.0);
        assert_eq!(state.setting, 1);
        assert_eq!(state.modification, 2);
        assert_eq!(state.silence_value, 0.25);
    }

    #[test]
    fn each_shot_costs_the_authored_condition_points() {
        let mut state = gun_state(12);
        state.condition = 100.0;

        adjust_condition(&mut state, -1.0);
        adjust_condition(&mut state, -1.0);
        adjust_condition(&mut state, -1.0);

        assert_eq!(state.condition, 97.0);
        assert_eq!(state.ammo, 12);
    }

    #[test]
    fn a_worn_out_gun_never_goes_below_zero_condition() {
        let mut state = gun_state(12);
        state.condition = 0.5;

        adjust_condition(&mut state, -1.0);
        adjust_condition(&mut state, -1.0);

        assert_eq!(state.condition, 0.0);
    }

    #[test]
    fn a_restored_gun_never_reads_better_than_new() {
        let mut state = gun_state(12);
        state.condition = 95.0;

        adjust_condition(&mut state, 10.0);

        assert_eq!(state.condition, 100.0);
    }

    #[test]
    fn recharge_does_not_reduce_over_capacity_charge() {
        let mut state = gun_state(125);

        recharge_ammo_to_capacity(&mut state, 100);

        assert_eq!(state.ammo, 125);
    }
}

impl Effect {
    pub(crate) fn with_message_origin(self, origin: super::MessageOrigin) -> Self {
        match self {
            Self::Send { msg } => Self::SendWithOrigin { msg, origin },
            Self::Combined { effects } => Self::Combined {
                effects: effects
                    .into_iter()
                    .map(|effect| effect.with_message_origin(origin))
                    .collect(),
            },
            Self::Multiple(effects) => Self::Multiple(
                effects
                    .into_iter()
                    .map(|effect| effect.with_message_origin(origin))
                    .collect(),
            ),
            // An explicit origin from a delayed message must not be replaced.
            other => other,
        }
    }

    pub fn combine(effects: Vec<Effect>) -> Effect {
        Effect::Combined { effects }
    }
    pub fn flatten(effects: Vec<Effect>) -> Vec<Effect> {
        let mut ret = Vec::new();

        for v in effects {
            match v {
                Effect::NoEffect => (),
                Effect::Multiple(inner_effects) => {
                    ret.append(&mut Self::flatten(inner_effects).clone())
                }
                Effect::Combined {
                    effects: inner_effects,
                } => ret.append(&mut Self::flatten(inner_effects).clone()),
                _ => ret.push(v),
            }
        }

        ret
    }
}
