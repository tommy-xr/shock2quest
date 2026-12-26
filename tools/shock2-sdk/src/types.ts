/** Discrete input actions known to the game (see shock2vr/src/input/actions.rs). */
export type InputAction =
  | "PathfindingTestCycle"
  | "QuickSave"
  | "QuickLoad"
  | "SpawnDebugItem"
  | "DebugCycleWeapon"
  | "EquipWrench"
  | "EquipPistol"
  | "EquipShotgun"
  | "EquipAssaultRifle"
  | "EquipLaserPistol"
  | "EquipEmpRifle"
  | "EquipElectroShock"
  | "EquipGrenadeLauncher"
  | "EquipStasisFieldGenerator"
  | "EquipFusionCannon"
  | "EquipCrystalShard"
  | "EquipViralProliferator"
  | "EquipWormLauncher"
  | "EquipPsiAmp"
  | "CycleAmmo"
  | "EjectClip"
  | "CycleGunSetting"
  | "Reload"
  | "CyclePsiPower"
  | "ToggleUseMode"
  | "TogglePauseMenu"
  // Raw Touch face buttons: lower is left X / right A, upper is left Y /
  // right B. What a press does is resolved per hand against what that hand
  // holds (shock2vr/src/hand_buttons.rs).
  | "LeftHandLowerButton"
  | "LeftHandUpperButton"
  | "RightHandLowerButton"
  | "RightHandUpperButton"
  // The raw left Menu button: a short press toggles the cyber interface, a
  // long one (>= 0.5 s, held via input.hold) opens the pause menu.
  | "MenuButton"
  | "Jump"
  // Escape hatch so newly-added actions are usable before the SDK is updated.
  | (string & {});

export type Vec3 = [number, number, number];
export type Quat = [number, number, number, number];

/** One hand in GET /v1/control/input. Positions are pawn-local, rotation [x,y,z,w]. */
export interface InputHandState {
  position: Vec3;
  rotation: Quat;
  thumbstick: [number, number];
  trigger_value: number;
  squeeze_value: number;
  a_value: number;
  /** The `<hand>_hand.world_target` holding this hand, if any (VR only). */
  world_target: Vec3 | null;
  /** Where the game puts the hand's calibrated grip point (VR only). */
  world_position: Vec3 | null;
  /** Tracked hand joints (`<hand>_hand.joints`, XR_EXT_hand_tracking order), pawn-local; absent when untracked. */
  joints?: Vec3[];
}

/** The runtime-owned input state (GET /v1/control/input). */
export interface InputState {
  left_hand: InputHandState;
  right_hand: InputHandState;
  /** The tracked head's pawn-local orientation. */
  head: { rotation: Quat };
  crouch: boolean;
  jump: boolean;
  lean: number;
  /** Guardian play-area [width, depth] in metres (`roomscale.bounds`); null = unavailable. */
  roomscale_bounds: [number, number] | null;
}

export interface Position {
  x: number;
  y: number;
  z: number;
}

/** What the character controller was doing on a player-trail frame. */
export type TrailState = "supported" | "climbing" | "top_out" | "airborne";

/** One `GET /v1/player/trail` sample (the `player_trail` dev param must be on). */
export interface TrailSample {
  /** Recorded-frame counter since the trail was last cleared. */
  frame: number;
  /** The position `/v1/player/position` reports. */
  pos: Vec3;
  state: TrailState;
  crouched: boolean;
  /** Each VR hand's world position (the point climbing grabs with); absent in flat. */
  hands?: { left: Vec3; right: Vec3 };
}

/**
 * A VR hand event on the player trail: a hold taken (`grip`) or let go
 * (`release`), or the hold a hand vault pulled over (`top_out`), at the held
 * surface point.
 */
export interface TrailEvent {
  /** The sample frame it happened on. */
  frame: number;
  time: number;
  hand: "left" | "right";
  kind: "grip" | "release" | "top_out";
  hold: "ladder" | "ledge" | "surface";
  pos: Vec3;
}

/** `GET /v1/player/trail`, oldest first. */
export interface PlayerTrail {
  samples: TrailSample[];
  /** VR only. */
  events: TrailEvent[];
}

export interface StepSpec {
  frames?: number;
  /** humantime duration string, e.g. "5s" or "250ms" */
  duration?: string;
}

export interface StepResult {
  frames_advanced: number;
  /** Frames submitted to the GPU; hidden batches normally draw only their final frame. */
  frames_rendered: number;
  time_advanced: number;
  new_frame_index: number;
  new_total_time: number;
  /** The clock animated world textures render on: world time, frozen while paused. */
  render_time: number;
}

export interface CommandResult {
  success: boolean;
  message: string;
  data: unknown;
}

/** Monotonic pathfinding query counters (diff across steps for rates). */
/** One AI's most recent path query (GET /v1/ai/paths). */
export interface AiPathEntry {
  /** EntityId::inner() as i32 - same id space as the entity endpoints. */
  entity_id: number;
  /** Where the AI was trying to go. */
  goal: [number, number, number];
  /** "Full", "Partial" (closest reachable), or "Failed". */
  outcome: string;
  /** Route waypoints (empty for Failed). */
  waypoints: [number, number, number][];
  /** Index of the waypoint the steering is CURRENTLY following. */
  live_next_waypoint?: number | null;
  /** Length of the live path being followed. */
  live_path_len?: number | null;
  /** World position currently steered toward. */
  live_target?: [number, number, number] | null;
  /** Seconds without progress toward the current waypoint. */
  live_stall_seconds?: number | null;
  /**
   * Why the AI is deliberately standing still ("DoorWait" | "Pivot"), null
   * when it is moving freely. Absent on runtimes that predate the field.
   */
  movement_hold?: string | null;
}

/** One-off walk-graph query between two positions (GET /v1/pathfinding/route). */
export interface PathRouteResult {
  /** Cell containing the start (null when off-mesh). */
  from_cell: number | null;
  /** Cell containing the goal (null when off-mesh). */
  to_cell: number | null;
  /** Whether a walk route exists between them. */
  reachable: boolean;
  /** Waypoint count of that route (0 when unreachable). */
  waypoints: number;
}

export interface PathfindingStats {
  queries: number;
  stressed_retries: number;
  no_route: number;
  /**
   * Cell crossings currently excluded because an AI stalled on them,
   * counted once per AI holding one (an exclusion applies only to the AI
   * that reported it).
   */
  blocked_links: number;
  /** Cells currently penalized because an AI stalled inside them. */
  blocked_cells: number;
}

export interface PathfindingTestStatus {
  state: "WaitingForStart" | "WaitingForGoal" | "ShowingPath" | "Unavailable";
  test_path_waypoints: number;
}

/**
 * A script message that can be injected into a specific entity.
 *
 * Mirrors the engine's `DebugEntityMessage`; the `type` field is the serde tag.
 */
export type DebugEntityMessage =
  | { type: "PlayMotion"; name: string }
  | { type: "Hazard"; toxin: boolean; amount: number }
  | {
      type: "Damage";
      amount: number;
      /** Optional world-space blow direction (used by damage readouts). */
      direction?: [number, number, number];
      /** Optional world-space hit point (defaults to the victim's position). */
      point?: [number, number, number];
      /**
       * Optional skeleton joint id of the hitbox struck, as a real
       * hitbox-forwarded hit carries - exercises the per-limb paths (damage
       * readouts) without landing a live shot on a limb.
       */
      bone?: number;
    }
  | { type: "Frob" }
  | { type: "Signal"; name: string }
  | { type: "HeardNoise"; origin: Vec3 }
  | { type: "SetAlertness"; level: "Lowest" | "Low" | "Moderate" | "High" }
  // Switch-link activate/deactivate - what a tripwire/button sends to its targets.
  | { type: "TurnOn" }
  | { type: "TurnOff" }
  /**
   * Set a gun's condition (0..100) directly, so a test can put a gun at the
   * wear it wants without firing hundreds of rounds into it.
   */
  | { type: "SetGunCondition"; condition: number }
  /** Set an object's state directly - e.g. break a gun outright. */
  | {
      type: "SetObjectState";
      state:
        | "Normal"
        | "Broken"
        | "Destroyed"
        | "Unresearched"
        | "Locked"
        | "Hacked";
    };

/** Where a carried item is held. */
export type InventoryLocation = "inventory" | "left_hand" | "right_hand";

/** Whether an entity is in the world or carried by the player. */
export type EntityLocation = "world" | InventoryLocation;

export interface EntitySummary {
  id: number;
  name: string;
  template_id: number;
  /** Carried entities remain listed so runtime-id and template discovery continue to work. */
  location: EntityLocation;
  /** Live transform, or the player's current position for a backpack/nested item. */
  position: Vec3;
  /** Distance from the player; zero for a backpack/nested item. */
  distance: number;
  script_count: number;
  link_count: number;
}

export interface EntityListResult {
  entities: EntitySummary[];
  total_count: number;
  player_position: Vec3;
}

export interface PropertyInfo {
  name: string;
  value: string;
}

export interface LinkInfo {
  link_type: string;
  /** Opposite endpoint: target for outgoing links, source for incoming links. */
  target_id: number;
  target_name: string;
  /** Exact inventory cell for a Contains link; null for other link types. */
  contains_ordinal?: number | null;
}

export interface EntityDetailResult {
  /** Effective world-presence flag; true when P$HasRefs is absent.
   * Omitted only by runtimes predating this diagnostic field. */
  has_refs?: boolean;
  entity_id: number;
  name: string;
  template_id: number;
  position: Vec3;
  rotation: Quat;
  inheritance_chain: string[];
  properties: PropertyInfo[];
  outgoing_links: LinkInfo[];
  incoming_links: LinkInfo[];
  /** Runtime id of the container owning this entity, or null when it is loose. */
  contained_by?: number | null;
  /**
   * Live classified creature hitboxes. Optional for compatibility with debug
   * runtimes predating the aim-point capability.
   */
  aim_points?: AimPoint[];
  /**
   * World-space `[min, max]` of what the HUD highlight frames: the union of
   * the entity's hitboxes where it has them, otherwise its model's drawn
   * mesh, otherwise its own collider.
   */
  selection_bounds?: [[number, number, number], [number, number, number]] | null;
  /** World-space centre of a gun's magazine zone (VR clip insert); null when
   * the entity takes no magazine. */
  magazine_anchor?: Vec3 | null;
}

export interface AimPoint {
  proxy_entity_id: number;
  /** Null for query-only damage volumes, which have no Rapier body. */
  body_id: number | null;
  joint_id: number;
  classification: "head" | "torso" | "limb" | "extremity" | "no_damage";
  position: Vec3;
}

export type AimClassification =
  | "head"
  | "torso"
  | "limb"
  | "surface"
  | "center"
  | "nearest";

export interface AimOptions {
  hitbox?: AimClassification;
  eyeHeight?: number;
  /**
   * `required` verifies line of sight from the flat camera eye and rejects an
   * occluded target. It does not claim clearance from the weapon muzzle.
   */
  visibility?: "unchecked" | "required";
}

export interface AimVisibilityBlocker {
  entity_id: number | null;
  entity_name: string | null;
  body_id: number | null;
  collision_group: string | null;
  hit_point: Vec3 | null;
  distance: number | null;
}

export interface AimVisibility {
  state: "unchecked" | "visible" | "blocked";
  origin: "view";
  target_distance: number;
  blocker: AimVisibilityBlocker | null;
}

export interface AimResult {
  entity_id: number;
  proxy_entity_id: number | null;
  body_id: number | null;
  joint_id: number | null;
  requested: AimClassification;
  classification: AimPoint["classification"] | "surface" | "center";
  world_point: Vec3;
  head_rotation: Quat;
  fallback_used: boolean;
  /** Classification fallback and visibility are independent. */
  visibility: AimVisibility;
  /** Production-equivalent interaction-ray hit used to choose the aim point. */
  interaction_target_id: number | null;
  /** Whether that interaction ray selected the requested runtime entity. */
  target_confirmed: boolean;
}

/** A clip queued behind the currently-playing head clip. */
export interface AnimationQueueEntry {
  name: string | null;
  num_frames: number;
  looping: boolean;
}

/** An in-flight crossfade from a previous clip's pose. */
export interface AnimationBlend {
  from_clip: string | null;
  from_frame: number;
  /** Total blend duration (seconds). */
  duration: number;
  /** Time elapsed into the blend (seconds). */
  elapsed: number;
  /** Blend progress 0..1 (0 = fully the old pose). */
  alpha: number;
}

/**
 * Animation playback state + world-space posed skeleton for one entity, as
 * reported by GET /v1/entities/:id/animation (null when the entity has no
 * animation player).
 */
export interface AnimationState {
  /** Interrupted melee attack rewinding to its opening pose. */
  recoil: boolean;
  entity_id: number;
  /** Currently playing clip (queue head), null when the queue is empty. */
  clip: string | null;
  /** Current frame within the head clip. */
  frame: number;
  num_frames: number;
  looping: boolean;
  /** Sub-frame time carried toward the next frame advance (seconds). */
  remaining_time: number;
  /** Clips queued behind the head, in play order. */
  queue: AnimationQueueEntry[];
  /** Clip holding the skeleton in an authored or completed pose while the queue is empty. */
  last_clip: string | null;
  blend: AnimationBlend | null;
  /** Entity world position / rotation (the pose the joints are composed with). */
  position: Vec3;
  rotation: Quat;
  /**
   * World-space joint positions (fixed 40-slot skeleton; unused slots track
   * the entity transform).
   */
  joints: Vec3[];
  /** Posed model-space X/Y/Z axes, before entity placement (includes scale). */
  joint_axes: [Vec3, Vec3, Vec3][];
}

export interface ScreenshotResult {
  filename: string;
  full_path: string;
  resolution: [number, number];
  size_bytes: number;
}

export type RayCastCollisionGroup =
  | "world"
  | "entity"
  | "selectable"
  | "player"
  | "ui"
  | "hitbox"
  | "raycast"
  | "all"
  /** Backward-compatible alias for `world`. */
  | "level";

export interface RayCastRequest {
  start: Vec3;
  end: Vec3;
  /** Defaults to `["world", "entity"]`; an explicit empty list is invalid. */
  collision_groups?: RayCastCollisionGroup[];
  max_distance?: number;
  /** Defaults to `true`; pass `false` to probe trigger and other sensor volumes. */
  ignore_sensors?: boolean;
}

export interface RayCastResult {
  hit: boolean;
  hit_point: Vec3 | null;
  hit_normal: Vec3 | null;
  distance: number | null;
  entity_id: number | null;
  entity_name: string | null;
  /** Optional when connected to runtimes predating blocker-body reporting. */
  body_id?: number | null;
  collision_group: string | null;
  is_sensor: boolean;
  /**
   * Sound-schema material of the world surface hit ("metal", "plasticrete",
   * "glass", "fabric"), when the ray landed on level geometry. Optional when
   * connected to runtimes predating world surface materials.
   */
  surface_material?: string | null;
}

/** Summary of one rigid body, as reported by GET /v1/physics/bodies. */
export interface PhysicsBodySummary {
  body_id: number;
  entity_id: number | null;
  entity_name: string | null;
  body_type: "dynamic" | "static" | "kinematic";
  position: Vec3;
  rotation: Quat;
  mass: number | null;
  velocity: Vec3;
  angular_velocity: Vec3;
  collision_groups: string[];
  /**
   * Whether this body stops the player capsule. `collision_groups` reports
   * membership only, so debris that keeps `entity` membership while dropping
   * the player from its collider filter looks identical there. Optional when
   * connected to runtimes predating this field.
   */
  blocks_player?: boolean;
  /** Whether this body stops a living creature capsule. */
  blocks_actor?: boolean;
  is_sensor: boolean;
  is_enabled: boolean;
  is_sleeping: boolean;
}

/**
 * One body in full (GET /v1/physics/bodies/:id). Adds the fields the list
 * omits, notably `contact_count` - zero means the body touches nothing at all,
 * which is what tells a body hanging in the air apart from one at rest. Note
 * the detail response names the linear velocity `linear_velocity`, where the
 * list calls the same thing `velocity`.
 */
export interface PhysicsBodyDetail extends Omit<PhysicsBodySummary, "velocity"> {
  center_of_mass: Vec3;
  gravity_scale: number;
  linear_damping: number;
  angular_damping: number;
  linear_velocity: Vec3;
  contact_count: number;
  /**
   * `body_id` of every body this one is touching. Turns "it touches something"
   * into "it touches *that*" - e.g. that a creature is pressed against a
   * particular door leaf rather than merely standing near it. A mission's level
   * geometry has no rigid body behind it, so it raises `contact_count` without
   * appearing here: an empty list beside a non-zero count means every contact
   * is with the level. Optional when connected to runtimes predating this field.
   */
  contacts?: number[];
}

export interface PhysicsBodyListResult {
  bodies: PhysicsBodySummary[];
  total_count: number;
  player_position: Vec3;
}

/**
 * One object as submitted to the renderer on the last frame
 * (GET /v1/scene). Mirrors `commands::SceneObjectSummary`.
 */
/** Authored object lights before scene/hand lights are merged for drawing. */
export interface ObjectLightingSummary {
  light_count: number;
  /** Received energy at the origin, ignoring normals and spotlight coverage. */
  received: number;
  ambient: Vec3;
}

export interface SceneObjectSummary {
  /** Authored material identity and self-light before per-draw power scaling. */
  material_name?: string | null;
  emissivity?: number;
  entity_id: number | null;
  name: string | null;
  model: string | null;
  /**
   * Render path that produced it, e.g. "entity", "player_hands",
   * "frontend_pointer", "pause_dim". Null for engine-built geometry.
   */
  source: string | null;
  position: Vec3;
  /** Rendered world-transform axis magnitudes, excluding mesh-local transforms. */
  scale: Vec3;
  /** Transparency in effect for this draw (0 = opaque, 1 = invisible). */
  transparency: number | null;
  depth_write: boolean;
  /** Glow added this draw (e.g. an overloaded psi amp), limited to a UV rect [minU, minV, maxU, maxV]. */
  glow: { color: [number, number, number]; uv_rect: [number, number, number, number] } | null;
  /** Authored material passes in draw order. */
  material_passes?: string[];
  /** Per-instance weights on deformable LGMD object geometry. */
  morph_names?: string[];
  morph_weights?: number[] | null;
  material_only?: boolean;
  /** Explicit renderer composition layer. */
  render_layer: "world" | "scene_overlay" | "scene_ui" | "system_overlay";
  /** True only for the first submitted object in a depth-cleared layer. */
  clear_depth: boolean;
  /** Drawn unlit at full texture intensity (FullBright render type). */
  full_bright: boolean;
  /** Front-face winding used for culling, or null when double-sided. */
  backface_culling: string | null;
  /** Null unless experimental object lighting resolved a set for this object. */
  lighting?: ObjectLightingSummary | null;
}

export interface SceneListResult {
  /** Current carried lights from the shared runtime accessor. */
  carried_lights?: { kind: "point" | "spot"; position: Vec3; color_intensity: [number,number,number,number]; range: number }[];
  objects: SceneObjectSummary[];
  total_count: number;
  matched_count: number;
  frame_index: number;
}

/** What every developer parameter reports, whatever its kind. */
export interface DevParamCommon {
  /** Display category; stable parameter keys are independent of navigation. */
  category: string;
  /** Hidden under Locked in the menu, still editable through this API. */
  locked: boolean;
  key: string;
  label: string;
  /** Current value. Bools are 0 or 1, the registry's own representation. */
  value: number;
  default: number;
}

/** A float parameter, clamped to `min..=max` and snapped to `step`. */
export interface DevParamFloat extends DevParamCommon {
  kind: "float";
  min: number;
  max: number;
  step: number;
}

/** A bool parameter. It carries no range - `value` is 0 or 1. */
export interface DevParamBool extends DevParamCommon {
  kind: "bool";
}

/**
 * One live-tunable developer parameter (GET /v1/dev-params).
 *
 * A discriminated union on `kind`: narrow before reading `min`/`max`/`step`,
 * which only a float carries.
 */
export type DevParamSummary = DevParamFloat | DevParamBool;

export interface DevParamsListResult {
  params: DevParamSummary[];
}

/**
 * The free (debug) camera's state (GET /v1/camera).
 *
 * `position`/`rotation` are null while the camera is attached - there is no
 * separate camera pose then, only the player's eye.
 */
export interface CameraState {
  detached: boolean;
  /** Whether the developer option that gates the camera is on. */
  enabled: boolean;
  position: [number, number, number] | null;
  /** Rotation as [w, x, y, z]. */
  rotation: [number, number, number, number] | null;
  /**
   * Where the *eye* actually ends up, once the runtime composes its tracked
   * head offset/rotation onto the camera pose above. This is the pose
   * `camera.set()` takes and the one a screenshot is taken from, so it is the
   * one to assert against.
   */
  eye_position: [number, number, number] | null;
  /** Eye rotation as [w, x, y, z]. */
  eye_rotation: [number, number, number, number] | null;
}

/**
 * Where to put the free (debug) camera (POST /v1/camera).
 *
 * Poses are the *eye* pose in world space - where the picture is taken from.
 * `lookAt` and `rotation` are two ways to say the same thing; pass one.
 * Omitting a field keeps what the camera already has, so an already-placed
 * camera can be re-aimed with `{ lookAt }` alone.
 */
export interface CameraPlacement {
  position?: [number, number, number];
  /** A world point to aim at - the ergonomic way to frame an entity. */
  lookAt?: [number, number, number];
  /**
   * An explicit orientation as **[w, x, y, z]**, instead of `lookAt`. Note the
   * order: it matches what `camera.state()` reports back, NOT the `[x, y, z, w]`
   * the `head.rotation` input channel takes.
   */
  rotation?: [number, number, number, number];
}

/** What a POST /v1/dev-params actually applied (after clamp/snap). */
export interface DevParamSetResult {
  key: string;
  value: number;
}

/** A climbing hold a hand could take (GET /v1/physics/grip). */
export interface ClimbGrip {
  /** `"ladder"` = an authored climbable face whose per-face bit is set;
   * `"ledge"` = a walkable top surface more than a step above the feet. */
  kind: "ladder" | "ledge";
  entity_id: number | null;
  entity_name: string | null;
  /** World-space point on the gripped surface. */
  point: Vec3;
  /** World-space surface normal, pointing out toward the hand. */
  normal: Vec3;
}

/** A ladder's hand holds, read off its model (GET /v1/physics/ladder). */
export interface LadderHolds {
  entity_id: number;
  model: string;
  /** Rungs (bars, or a pole ladder's pegs) bottom to top, as [end, end]. */
  rungs: [Vec3, Vec3][];
  /** Rails (or the pole, or a slab's side edges), as [bottom, top]. */
  rails: [Vec3, Vec3][];
  /** The face normal; either side may be the climbing side. */
  normal: Vec3;
}

export interface ClimbGripResult {
  /** Null when nothing at the queried point is grabbable. */
  grip: ClimbGrip | null;
}

export interface PlayerSnapshot {
  /** Read-only campaign choice; null when no player is available. */
  difficulty: "easy" | "normal" | "hard" | "impossible" | null;
  entity_id: number | null;
  /** Runtime id of the backpack container; rediscover it after save/load. */
  inventory_entity_id?: number | null;
  position: Vec3;
  rotation: [number, number, number, number];
  /** Current player lifecycle. `dead` is the terminal death sequence (no
   * activated QBR), which hands off to the `game_over` screen after three
   * seconds; `respawning` is the five-second QBR reconstruction delay. */
  life_state: "alive" | "dead" | "game_over" | "respawning";
  /** The eye the runtime actually renders from, relative to the player's
   * collider centre, and its orientation `[w, x, y, z]`. Live and crouch-aware,
   * and it carries the death camera: while the player is dying these report the
   * fall to the floor rather than the upright tracked pose. */
  camera_offset: Vec3;
  camera_rotation: [number, number, number, number];
  /** The wielded/first-person weapon in flatscreen mode; null when unarmed. */
  wielded_entity_id: number | null;
  /** The entity held in the right hand (VR); null otherwise. */
  right_hand_entity_id: number | null;
  /** Whether the wielded weapon is mid-reload, plus the current viewmodel tilt
   * (degrees) and reload progress (0..1). false/0/0 when not reloading. */
  reloading: boolean;
  reload_pitch_deg: number;
  reload_progress: number;
  /** The wielded weapon's selected ammo type (e.g. "std"/"he"/"ap"), or null
   * when unarmed / melee (no projectile links). */
  wielded_ammo_type: string | null;
  /** The wielded gun's fire setting (0 or 1) and its short header ("NORM" /
   * "BURST"), or null when nothing gun-like is wielded. Switch modes with the
   * `CycleGunSetting` input action. */
  wielded_gun_setting: number | null;
  wielded_gun_setting_header: string | null;
  /** Milliseconds left of the wielded gun's between-shots wait (0 = ready to
   * fire, null = nothing wielded). A pull during the wait is ignored. */
  wielded_gun_cooldown_ms: number | null;
  /** The wielded gun's condition, 0..100 (100 = pristine), or null when
   * nothing with a gun state is wielded. Every shot wears it down by the
   * amount the gun's reliability authors. */
  wielded_gun_condition: number | null;
  /** The player's current / maximum hit points, or null when the player has
   * no health pool. Drained by psi burnout. */
  hit_points: number | null;
  max_hit_points: number | null;
  /** The player's current / maximum psi points, or null when the player has
   * no psi pool. */
  psi_points: number | null;
  max_psi_points: number | null;
  /** Saved game-scale alcohol level and eased visual intensity (0..1). */
  alcohol_level: number;
  alcohol_intensity: number;
  /** Accumulated retail radiation level (zero when clear). */
  radiation_level: number;
  toxin_level: number;
  /** The gamesys name of the selected psi power (what the psi amp casts),
   * e.g. "Cryokinesis". Cycle with the CyclePsiPower input action. */
  selected_psi_power: string | null;
  /** The psi amp's hold-to-overload meter fill (0..1) and phase
   * ("charging" / "overloaded" / "burnout"), or null when idle. */
  psi_charge: number | null;
  psi_charge_phase: string | null;
  /** The gamesys names of the active sustained psi powers (e.g. "Inviso"),
   * in activation order; empty when none. */
  active_psi_powers: string[];
  seekersense_contacts: { entity_id: number; position: Vec3; distance: number; strength: number }[];
  radar_contacts: { entity_id: number; position: Vec3; distance: number; strength: number }[];
  /** The player's persistent character sheet (primary stats, trained skills,
   * mastered psi disciplines), accumulated from career + station training
   * tours; null when the scene has no player. */
  stats: PlayerStats | null;
  /** Current stats including powered equipped implants; training is unchanged. */
  effective_stats: PlayerStats | null;
  /** Each skill at the level the game checks (weapon requirements,
   * maintenance, research): the sheet with a new player's start-marker floor. */
  checked_skills: SkillLevels | null;
  /** The audio logs the player has collected (frobbed), in pickup order.
   * Persisted in QuestInfo; survives level transitions and save/load. */
  collected_logs: CollectedLog[];
  /** The automap locations explored in the current mission (ascending).
   * Persisted per mission in QuestInfo; survives save/load. */
  explored_map_locations: number[];
  /** Archetype (template id) of the research project in progress, if any. */
  active_research_template: number | null;
  /** Climb state: ladder/hand climbing, and (VR) the hands holding on. */
  climb: ClimbState;
  /** Resolved per-hand glove feedback; null in flat presentation. */
  hand_feedback: Record<"left" | "right", {
    target: number | null;
    affordance: "None" | "Grabbable" | "Frobbable" | "Blocked";
    light: "Off" | "Green" | "Amber" | "Red";
  }> & {
    /** Visual-only pose preparation, left then right; never changes input or ownership. */
    anticipation: { curls: number[]; point: number }[];
    /** Rendered pouch selection and per-weapon holster ammo state. */
    body_gear?: {
      personal_card: {
        hand: number | null;
        center: Vec3 | null;
        scans: number;
        last_scan: number | null;
      };
      shoulder_weapons: [number | null, number | null];
      pouch: { weapon: number | null; icon: string | null; count: number | null; state: "inactive" | "ready" | "empty" | "refused"; near: boolean };
      /** Right thigh then left thigh, independently resolved. */
      holsters: { weapon: number | null; ammo: number | null; capacity: number | null; segments: number }[];
    };
    /** Hand arrays are left then right. */
    ammo_pouch?: {
      center: Vec3 | null;
      radius: number;
      near: [boolean, boolean];
      refused: [boolean, boolean];
      /** One badge per stocked ammo type while a free hand is at the pouch
       * with a choice to make; empty otherwise. */
      fan: {
        reserve: number;
        /** The place itself, and the badge drawn above it. */
        center: Vec3;
        badge: Vec3;
        chosen: boolean;
      }[];
      /** Per hand: what a squeeze would draw now. */
      offers: [{reserve: number; template: number; rounds: number; stock: number} | null, {reserve: number; template: number; rounds: number; stock: number} | null];
    };
    implant_sockets?: {
      centers: [Vec3 | null, Vec3 | null];
      enabled_slots: number;
      locked: [boolean, boolean];
      items: [number | null, number | null];
      near: [boolean, boolean];
    };
    chest_slots?: {
      centers: [Vec3, Vec3] | null;
      radius: number;
      enabled_slots: number;
      near: [number | null, number | null];
      items: [number | null, number | null];
      retained: [boolean, boolean];
      can_store: [boolean, boolean];
      refusal_flash: [number, number];
      counts: [number, number];
    };
    holsters?: {
      centers: [Vec3, Vec3] | null;
      radius: number;
      enabled_slots: number;
      near: [number | null, number | null];
      items: [number | null, number | null];
      retained: [boolean, boolean];
    };
    rapiers?: { entity_id: number; extension: number; held: boolean; hum_handle: number | null }[];
    /** Per-hand transient haptic requests and monotonic diagnostic counters. */
    haptics?: { pending: [{ amplitude: number; duration_ms: number } | null, { amplitude: number; duration_ms: number } | null]; sequence: [number, number]; last: [{ amplitude: number; duration_ms: number } | null, { amplitude: number; duration_ms: number } | null] };
    glove_contacts?: { centers: [Vec3 | null, Vec3 | null]; radius: number };
    /** Shoulder stow targets in world space; absent on older runtimes. */
    shoulder_backpack?: {
      centers: [Vec3, Vec3] | null;
      radius: number;
      near: [boolean, boolean];
      near_slot?: [number | null, number | null];
      entered?: [boolean, boolean];
      retained: [boolean, boolean];
    };
  } | null;
  /** Prepared VR pickup grips; empty for flat presentation or empty hands. */
  hand_grips: HandGrip[];
}

/** One hand's hold in the /v1/info climb readout. */
export interface ClimbHold {
  hand: "left" | "right";
  /** `surface`: any static solid, taken as a grace grab near a ladder. */
  kind: "ladder" | "ledge" | "surface";
  entity_id: number | null;
  point: Vec3;
  /** Which grace grab took this hold (1 or 2); 0 for an ordinary hold. */
  grace: number;
}

/** The player's climb state (GET /v1/info). Flat climbs ladders by pushing
 * into them and holds nothing, so `is_climbing` is not implied by `grips`. */
export interface ClimbState {
  is_climbing: boolean;
  /** A scripted top-out is carrying the body over a lip: the second half of a
   * VR hand vault, and flat's ladder mantle. */
  vaulting: boolean;
  /** The hand currently moving the body, or null. */
  anchor_hand: "left" | "right" | null;
  grips: ClimbHold[];
  /** Grace grabs left in this ladder departure (0..2). */
  grace_remaining: number;
  /** Free [left, right] gloves glowing in reach of a hold they would take. */
  reach: [boolean, boolean];
  /** What letting go of every hold does: the footprint and held gloves show it. */
  release: ClimbRelease;
}

/** The climb release readout (GET /v1/info): where letting go of every hold lands. */
export interface ClimbRelease {
  /** `assisted`: a gaze-selected landing a release glides to; `natural`: the plain drop/throw. */
  mode: "assisted" | "natural" | "none";
  /** Resting body centre at the landing. */
  landing: Vec3 | null;
  floor_y: number | null;
  /** Feet height now minus the landing floor. */
  expected_drop: number | null;
  /** A known landing within the `climb_safe_drop` dev param: green gloves. */
  safe: boolean;
  /** Why the gaze offered no assisted landing, if it did not. */
  rejection:
    | "inactive"
    | "no_hit"
    | "not_walkable"
    | "too_far"
    | "too_high"
    | "too_low"
    | "no_fit"
    | "unsupported"
    | "blocked"
    | null;
  /** The aimed surface point behind the gaze verdict. */
  gaze_candidate: Vec3 | null;
  /** The landing a committed assisted release is moving to (glide or teleport). */
  gliding_to: Vec3 | null;
  /** Opacity of a teleporting exit's black fade, 0..1 (0 when none runs). */
  exit_fade: number;
}

/** One audio log the player has collected, keyed by its per-deck identity. */
export interface CollectedLog {
  deck: number;
  log: number;
  /** Whether the player has played this log back. Collecting only files it. */
  read: boolean;
}

/** Trainable skill levels (weapon proficiencies + tech skills). */
export interface SkillLevels {
  standard_weapons: number;
  energy_weapons: number;
  heavy_weapons: number;
  exotic_weapons: number;
  hack: number;
  repair: number;
  modify: number;
  maintenance: number;
  research: number;
}

export type PrimaryStat = "strength" | "endurance" | "agility" | "psionic_ability" | "cyber_affinity";
export interface StatModifierRequest {
  source: string;
  stat: PrimaryStat;
  delta: number;
  duration_secs: number;
}

/** The player's persistent character sheet. Primary stats start at a baseline
 * of 1 and skills at 0; station training tours raise them per the (career,
 * year, tour) reward table. `psi_disciplines` lists OSA-mastered disciplines by
 * display name; `granted_years` records which training years were applied. */
export interface PlayerStats {
  modifiers: Array<{ source: string; stat: PrimaryStat; delta: number; remaining: { secs: number; nanos: number } }>;
  strength: number;
  endurance: number;
  agility: number;
  psionic_ability: number;
  cyber_affinity: number;
  skills: SkillLevels;
  psi_disciplines: string[];
  granted_years: number[];
  /** Cyber modules: the game's upgrade currency, awarded by quest/`PropExp`
   * traps and module pickups, spent at trainer stations. Persists across level
   * transitions and save/load. Defaults to 0 for saves written before the
   * currency existed. */
  cyber_modules: number;
  /** Highest psi tier unlocked at a psi trainer (0..=5, sequential). */
  psi_tier: number;
  /** O/S upgrade traits acquired at trait machines, by retail trait id
   * (1..=16, TRAITS.STR order), in acquisition order; at most 4. */
  os_traits: number[];
  /** Installed software versions, raised by picking up a soft (softs
   * auto-install and never enter inventory). 0 = none installed. */
  software: SoftwareVersions;
  /** Nanites: the game's money, collected directly into this counter by
   * world nanite pickups (never inventory items). Legacy carried nanite
   * stacks (pre-existing saves, panel-taken piles) remain separately
   * spendable; see `player_nanite_total` in the Rust source. Defaults to 0
   * for saves written before the stat existed. */
  nanites: number;
}

/** Installed software versions, one per soft class. Installing keeps the
 * higher of the installed and picked-up version (a V2 supersedes a V1). */
export interface SoftwareVersions {
  hack: number;
  modify: number;
  repair: number;
  research: number;
}

export interface FrameSnapshot {
  frame_index: number;
  /** Clock supplied to the last advanced runtime frame, held while idle. */
  time: { total_ms: number; elapsed_ms: number };
  mission: string;
  /** True while the retail finale is playing its terminal ending cutscene;
   * false again once the chain reaches the main menu. */
  campaign_completed: boolean;
  /** True once a scene asked the runtime to quit (the main menu's Quit). The
   * debug runtime stays up regardless, so this is how the quit path is
   * observed headlessly. */
  quit_requested: boolean;
  /** True while the in-game pause menu is up (the simulation is frozen). */
  paused: boolean;
  player: PlayerSnapshot;
  entity_count: number;
  debug_features: string[];
  inputs: unknown;
}

export interface TeleportResult {
  success: boolean;
  message: string;
  new_position: Vec3;
}

/** Result of a bounded, shape-cast-validated player move (`player.moveTo`). */
export interface MoveResult {
  /** Whether the player position actually changed. */
  moved: boolean;
  /** Whether the bounded destination was not reached; not a dead-end verdict. */
  blocked: boolean;
  /** A collision-safe step/slide was rejected by the requested horizontal radius. */
  budget_limited: boolean;
  new_position: Vec3;
  /** Reduction in distance to the bounded horizontal destination (world units). */
  distance_moved: number;
  /** The distance the move was allowed to attempt: `min(horizontal target distance, 5.0)`. */
  requested_distance: number;
}

export interface TransitionLevelResult {
  success: boolean;
  /** Scene name after the transition, e.g. "eng1.mis". */
  mission: string;
  message: string;
}

export interface SaveLoadResult {
  success: boolean;
  /** Bare save name (no extension) that was saved/loaded. */
  file: string;
  /** Active scene after the operation, e.g. "medsci1.mis". */
  mission: string;
  message: string;
  /** Stable machine-readable failure code; absent on success. */
  error_code?: string;
  /** Human-readable failure reason; absent on success. */
  reason?: string;
  /** Exact live player pose when save safety refused the request. */
  player_pose?: {
    position: Vec3;
    rotation: Quat;
    is_crouched: boolean;
  };
}

/** The 3-state value of a quest bit (objective flag). */
export type QuestBitValue = "unknown" | "incomplete" | "complete";

export interface QuestBitEntry {
  name: string;
  /** Friendly 3-state projection of `bits` (COMPLETE takes precedence). */
  value: QuestBitValue;
  /** Exact raw flag value; use when the precise value matters (scripts compare by raw value). */
  bits: number;
}

export interface QuestBitsResult {
  quests: QuestBitEntry[];
  count: number;
  /** Help topics unlocked at info terminals, in unlock order (topic `i` = `P$HelpText` bit `i`). */
  help_topics: number[];
}

export interface InventoryItem {
  entity_id: number;
  name: string | null;
  location: InventoryLocation;
}

export interface PlayerInventoryResult {
  items: InventoryItem[];
  count: number;
}

/** An item provisioned into the backpack by `POST /v1/player/spawn-item`. */
export interface SpawnedItem {
  /** Runtime entity id of the fresh item (same id space as /v1/entities). */
  entity_id: number;
  /** The template it was instantiated from - stable across runs. */
  template_id: number;
  name: string | null;
}

/** Debug provisioning target for the character sheet (`POST /v1/player/stats`).
 * Mirrors the read-side `player.stats` shape; every field is optional and names
 * the level to establish (not a delta). Provisioning only raises: a target
 * below the current level is rejected with a 400. */
export interface PlayerStatsRequest {
  strength?: number;
  endurance?: number;
  agility?: number;
  psionic_ability?: number;
  cyber_affinity?: number;
  skills?: Partial<SkillLevels>;
  /** Highest psi tier unlocked (0..=5, granted sequentially). */
  psi_tier?: number;
  /** Target cyber-module balance (the upgrade currency). */
  cyber_modules?: number;
}

/**
 * One drawn element of the active flat-mode MFD panel. `label` gives
 * clickable elements a semantic identity (keypad digits "0"-"9", "clear",
 * the host "close" button); `rect` is on the 640x480 virtual canvas and
 * `screen_rect` is the same rect in normalized [0,1] screen coordinates
 * (letterbox-corrected) - feed its center straight to the `pointer.position`
 * input channel.
 */
export interface UiElement {
  /** "button" (clickable), "image", or "text". */
  kind: "button" | "image" | "text" | "fill";
  texture: string | null;
  text: string | null;
  label: string | null;
  /** For loot-panel item buttons: the contained item's runtime entity id
   * (NOT stable across runs - resolve identity via label / entity lookup). */
  entity_id: number | null;
  /** Canvas-space rect [x, y, w, h] (640x480 virtual canvas). */
  rect: [number, number, number, number];
  /**
   * Normalized screen-space rect [x, y, w, h] - the flat mouse target. Only
   * meaningful in the flat presentation: in VR nothing maps the canvas to a
   * screen, so this degenerates to the canvas rect. Aim a VR controller with
   * `rect` and the interface's `panel_pose` instead.
   */
  screen_rect: [number, number, number, number];
}

/** The open MFD or VR world panel (opened by a production UI action/frob). */
export interface UiPanel {
  /** Runtime entity id of the bound object (NOT stable across runs). */
  entity_id: number;
  /** Stable template id (mission-file object id for level entities). */
  template_id: number;
  name: string | null;
  elements: UiElement[];
}

/**
 * The item currently held on the cursor (the original's "cursor IS the item"
 * drag model, §2.4): lifting a strip item puts it here and empties its slot;
 * placing/throwing clears it. `null` when the cursor is empty.
 */
export interface UiCursor {
  /** Runtime entity id of the held item (NOT stable across runs). */
  entity_id: number;
  /** The item's symbolic name (e.g. "Wrench"), if any. */
  label: string | null;
}

/** Active-presentation UI snapshot (GET /v1/ui). */
export interface UiState {
  water?: { submerged: boolean; remaining_seconds: number; maximum_seconds: number; tint: number };
  mode: "shooter" | "use" | "device" | "psi_hack";
  /** The open MFD panel, or null when none is open. */
  active_panel: UiPanel | null;
  /**
   * The top-docked inventory strip (Tab metagame mode): the player's carried
   * items as labeled, clickable elements. Present only in "use" mode; null in
   * shooter mode.
   */
  strip: UiPanel | null;
  /**
   * The inventory bar's mini-frame name line: the display name of whatever the
   * player is pointing at - a strip/panel item, the item on the cursor, or
   * failing all of those the world object under the aim. null when the bar is
   * down or nothing named is being pointed at.
   */
  name_strip: string | null;
  /** The item held on the cursor mid-drag, or null when the cursor is empty. */
  cursor: UiCursor | null;
  /**
   * Every AMMOFULL readout control shown this frame, labeled by meaning:
   * `gun_setting` (its `text` is the current fire-mode header), `reload`,
   * `cycle_ammo`, the psi selector's `psi_tier_prev`/`psi_tier_next`/
   * `psi_power_prev`/`psi_power_next`, and `psi_select` (the badge and
   * discipline name themselves, which open the power selection MFD). Empty
   * outside use mode. `select_left_hand` / `select_right_hand` choose which
   * held weapon feeds the full controls; their entity IDs name their own hand.
   * Click a control's `screen_rect` center to invoke it.
   */
  readout: UiElement[];
  /**
   * Everything the expanded use-mode readouts drew along the bottom of the
   * shared interface canvas: the `biofull` / `ammofull` backdrops, the
   * `hpbar` / `psibar` bars, and the numbers and labels over them (images and
   * bars are labeled with their art's stem; text carries no label). Empty
   * outside use mode. Present in BOTH presentations - the VR cyber interface
   * carries the same readouts the flat cursor clicks.
   */
  readout_elements: UiElement[];
  /** Utility buttons and character/access panel contents, empty outside use mode. */
  utilities: UiElement[];
  /**
   * Where the pointer last landed on the shared canvas: the mouse on flat, the
   * controller ray on the VR cyber-interface panel. null when nothing is
   * driving the canvas this frame.
   */
  pointer: UiPointer | null;
  /**
   * The VR cyber-interface panel's pose, in pawn space (the same space
   * `/v1/control/input` hand positions use). Present exactly while the
   * interface is up in VR; null on flat. Aim a controller at a canvas rect by
   * mapping it through this pose - see `test/helpers/vr-hand.ts`.
   */
  panel_pose: UiPanelPose | null;
  /**
   * The character-creation debrief page on screen right now, verbatim; null
   * when the debrief screen is not up.
   */
  debrief_text: string | null;
  /** Actual rear lens in pawn space; emits along its local -Z. */
  scanner_pose: { origin: Vec3; rotation: [number, number, number, number] } | null;
  /**
   * The HUD status-message lines showing right now, oldest first - the channel
   * a `TrapMessage` writes its `P$UseMsg` text to. Each line clears five
   * seconds after it was added.
   */
  messages: string[];
  /**
   * The HUD use-slot text under each bracketed object on the last rendered
   * frame - retail's tech verb alone (e.g. "Hack") while a held tool is ready.
   */
  bracket_hints: string[];
  /**
   * The station security alarm - present exactly while one is up, which is
   * when the HUD shows its badge and countdown.
   */
  security_alarm: UiSecurityAlarm | null;
}

/** The station security alarm as the HUD presents it. */
export interface UiSecurityAlarm {
  /** Alarms raised since the last station stand-down. */
  count: number;
  /** Seconds left on the alarm's deadline, floored at zero. */
  seconds_remaining: number;
}

/** One frame of pointing at the shared UI canvas. */
export interface UiPointer {
  /** Position on the 640x480 canvas, or null when the pointer is off it
   * (flat: the letterbox bars; VR: the ray missed the panel). */
  canvas: [number, number] | null;
  /** The click button (flat LMB / VR trigger) is down. */
  pressed: boolean;
  /** The grab gesture (VR squeeze) is down. */
  grabbing: boolean;
  /** Which hand owns the pointer, or null when nothing is on the canvas. */
  hand: "left" | "right" | null;
  /** Canvas rect [x, y, w, h] of the interface button showing the hover
   * outline, or null when the pointer is on none. */
  hovered: [number, number, number, number] | null;
}

/** The world panel a VR presentation hangs the shared canvas on (pawn space). */
export interface UiPanelPose {
  center: Vec3;
  /** [x, y, z, w]; the face normal is this applied to +Z and points at the viewer. */
  rotation: [number, number, number, number];
  /** Panel size in metres, [width, height]. */
  size: [number, number];
  /** The authored canvas the panel presents, in pixels. */
  canvas: [number, number];
}

export interface TransitionEntry {
  entity_id: number;
  name: string | null;
  /** Destination mission (no ".mis" suffix, e.g. "eng1"). */
  dest_level: string;
  dest_loc: number | null;
  position: Vec3;
}

export interface TransitionsResult {
  transitions: TransitionEntry[];
  count: number;
}

/**
 * Stable identity of the entity a sound came from. Runtime entity ids are
 * reassigned every launch, so only the name and template id are reported.
 */
export interface SoundSourceEntity {
  name: string;
  template_id: number | null;
}

/** Real live repeating sinks, independent of the finite recent-play ring buffer. */
export interface ActiveAudioLoopsResult {
  loops: Array<{
    handle: number;
    sample: string;
    owner: "scene" | "environmental" | "ambient_emitter";
    /** Runtime entity ID for ambient emitters; discover again each launch. */
    entity_id: number | null;
    /** Wall-clock playback age; audio runs independently of simulation stepping. */
    elapsed_secs: number;
    paused: boolean;
  }>;
}

/** One resolved-and-played sound (GET /v1/audio/recent). */
export interface PlayedSound {
  /** Monotonically increasing id - diff against a snapshot to find new plays. */
  sequence: number;
  /** Simulation time (seconds) at which the sound started. */
  sim_time: number;
  /** `sim_time` in fixed 60 Hz frames. */
  frame: number;
  /** Resolved schema sample name without extension (e.g. "bulmet2"). */
  sample: string;
  /** Dark-schema volume in millibels, or null for a direct sample. */
  volume_millibels: number | null;
  /** Linear gain assigned to the audio sink. */
  gain: number;
  /** Resolved Dark-schema pan in millibels, or null for a direct sample. */
  pan_millibels: number | null;
  /** False when positional 3D audio supersedes the schema's fixed pan. */
  pan_applied: boolean;
  /** The schema query's (tag, value) pairs (e.g. ["event", "collision"]). */
  tags: [string, string][];
  position: [number, number, number];
  /** Clip length in seconds, when the decoder reports one. */
  duration_secs: number | null;
  /** The entity that caused the sound, when known. */
  source_entity: SoundSourceEntity | null;
  /** Audio handle id - correlates a play with the StopSound that ends it. */
  handle: number | null;
  /** Simulation time at which a StopSound cut the play short. */
  stopped_at_sim_time: number | null;
  /**
   * Derived from simulation time (looping or `sim_time + duration_secs > now`, and not
   * stopped), NOT from live audio-device state - stepping is decoupled from
   * the wall clock. False when the duration is unknown.
   */
  still_playing: boolean;
  /** Seamless loop; remains audible until explicitly stopped. */
  looping: boolean;
}

export interface RecentAudioResult {
  sounds: PlayedSound[];
}

/** A message endpoint in the script message trace. */
export interface TracedMessageEntity {
  name: string;
  /**
   * Matches the id space of the entity endpoints, but is only meaningful
   * within one run - ids are reassigned every launch.
   */
  entity_id: number;
  template_id: number | null;
}

/** Physical context carried by a Damage message, when known. */
export interface TracedDamageImpact {
  /** Unit direction the blow traveled, attacker toward victim. */
  direction: Vec3;
  /** World-space hit point. */
  point: Vec3;
  /** Skeleton joint id when damage was forwarded through a creature hitbox. */
  bone: number | null;
}

/** One delivered script message (GET /v1/messages/recent). */
export interface TracedMessage {
  /** Monotonically increasing id - diff against a snapshot to find new ones. */
  sequence: number;
  /** Simulation time (seconds) at which the message was delivered. */
  sim_time: number;
  /** `sim_time` in fixed 60 Hz frames. */
  frame: number;
  to: TracedMessageEntity;
  /** Payload variant name (e.g. "TurnOn", "Frob"). */
  payload: string;
  /** Physical context for Damage, null for directionless/other messages. */
  impact: TracedDamageImpact | null;
  /** Sender (TurnOn/TurnOff/Alarm/Reset), or contact partner (Collided). */
  from: TracedMessageEntity | null;
}

export interface RecentMessagesResult {
  messages: TracedMessage[];
}

export interface WaitForOptions {
  /** Total time to wait in milliseconds (default 10_000). */
  timeoutMs?: number;
  /** Poll interval in milliseconds (default 100). */
  intervalMs?: number;
  /** Description used in the timeout error message. */
  description?: string;
}

/** Diagnostics from the same resolved pose used by gameplay and rendering. */
export interface HandGrip {
  /** Visible fitted mesh bounds in the glove's frame (the grip's offset and rotation), excluding the glove. */
  item_bounds: [Vec3, Vec3] | null;
  /** Manual Explorer override; solver contact samples do not validate this pose. */
  authored: boolean;
  hand: "left" | "right";
  entity_id: number;
  model: string;
  /** `mirrored`: the other hand's grip, mirrored (a glove weapon posed on
   * the headset for one hand only). */
  source: "bake" | "prepared" | "mirrored" | "missing_or_invalid";
  solve_ms: number;
  surface_hash: string;
  kinematics_hash: string;
  hints_hash: string;
  solver_revision: number;
  palm: {x:number;y:number;z:number};
  palm_normal: {x:number;y:number;z:number};
  grip: ResolvedGrip | null;
  /** Raw analog input used for held finger animation, independent of action reservation. */
  visual_trigger: number;
  finger_curls: FingerCurls | null;
  /** The finger bones drawn at `visual_trigger` (bone grips; null for curls). */
  finger_bones: ResolvedGrip["rotation"][] | null;
  /** Where the held hand's glove is drawn when not at its tracked pose: following a physical body, or its controller turned by the grip's `hand_rotation`; null uses the raw tracked pose. */
  glove_pose: { position: ResolvedGrip["offset"]; rotation: ResolvedGrip["rotation"] } | null;
  /** The grip pose tool posing this hand: an unsaved capture is applied
   * live (`staged`) until saved; a failed save stays staged.
   * `tip_error_mm`: glove vs tracked fingertip distance (thumb..little) for
   * the tracked posing hand, and `hand_size_ratio` that hand's size over the
   * glove's (wrist to middle tip); `capture_failure`: why the last capture request
   * captured nothing (`no_joints`, `window_short`, `jitter max_mm=<x>`,
   * `degenerate_joints`). */
  pose_tool?: {
    /** `support`: the other hand (`posing`) is posed as the support grip
     * against this hand's glove, frozen at its grip. */
    mode: "primary" | "support";
    posing: "left" | "right";
    /** Which pose a snapshot sets: the rest grip, or only the fingers with
     * the trigger pulled; and whether the grip has a pulled pose. */
    slot: "rest" | "trigger";
    has_trigger_pose: boolean;
    staged: boolean;
    last_save_error: string | null;
    tip_error_mm: number[] | null;
    hand_size_ratio: number | null;
    capture_failure: string | null;
    /** A save succeeded and nothing was staged since. */
    saved: boolean;
    /** Test hold: the posing hand's controller holds the item as play
     * would; `tracked` false leaves it where that controller was last seen.
     * `nudging`: the free controller's squeeze is carrying the item; let go,
     * the grip that holds it there is staged. */
    test_hold: { tracked: boolean; nudging: boolean } | null;
    /** While a gun's aim is shown (on the bench from where its glove puts
     * the controller, or test-held with its controller tracked): degrees
     * between where it fires and where the controller aims. */
    aim_error_deg: number | null;
    /** A gun's glove turn as a share (0..1) of Align aim's full turn; null
     * for no barrel. */
    align_amount: number | null;
    /** The workbench's control panel: its status line, why "Pose: <other
     * hand>" is disabled (null when enabled), the pointer on it in canvas
     * pixels, and where it and each enabled button are (world space). */
    panel: {
      status: string;
      switch_disabled: string | null;
      /** Why the Primary/Support mode button is disabled (null when enabled). */
      support_disabled: string | null;
      /** Why Test hold cannot start, and why Align aim is disabled. */
      test_hold_disabled: string | null;
      align_disabled: string | null;
      /** Why the aim toggle is hidden (no barrel), and whether it is on. */
      aim_disabled: string | null;
      show_aim: boolean;
      /** Why the Rest/Trigger slot button is disabled. */
      slot_disabled: string | null;
      /** Whether a rest snapshot keeps the grip's placement (fingers only). */
      keep_placement: boolean;
      /** How far the trigger pose curls the index from rest toward a fist
       * (0..1), null with no trigger pose. */
      trigger_index: number | null;
      /** Why the Index steps are disabled (not the Trigger slot, or the
       * index locked). */
      index_steps_disabled: string | null;
      /** Why Tighten (close the slot's fingers onto the item) is disabled. */
      tighten_disabled: string | null;
      /** Which fingers (thumb..little) are locked: kept as stored by the
       * live glove, snapshots and Tighten. */
      locks: [boolean, boolean, boolean, boolean, boolean];
      /** The held item's shared grip as the panel names it ("Shared by N
       * models (canonical: X)"), null if its grip is its own. */
      class: string | null;
      hover: { x: number; y: number } | null;
      panel: {
        center: ResolvedGrip["offset"];
        rotation: ResolvedGrip["rotation"];
        normal: ResolvedGrip["offset"];
        size: { x: number; y: number };
        buttons: {
          event: "Save" | "Discard" | "TestHold" | "AlignAim" | "AlignLess" | "AlignMore" | "ShowAim" | "SwitchHand" | "SupportMode" | "Slot" | "Placement" | "IndexLess" | "IndexMore" | "Unbury" | "Tighten" | `Lock(${0 | 1 | 2 | 3 | 4})` | "ResetView" | "Exit";
          center: ResolvedGrip["offset"];
        }[];
      } | null;
      /** How the free controller's squeeze has turned the bench for
       * viewing (world-space rotation about `pivot`, the item's origin);
       * captures stay relative to the unturned item. */
      view: { turn: ResolvedGrip["rotation"]; pivot: ResolvedGrip["offset"] };
    };
  } | null;
  /** Pistol slide contact, independent of the ordinary two-hand support grip. */
  slide?: {
    attached: boolean;
    fraction: number;
    glove_pose: { position: ResolvedGrip["offset"]; rotation: ResolvedGrip["rotation"] } | null;
    controller_position: ResolvedGrip["offset"];
    controller_rotation: ResolvedGrip["rotation"];
    world_travel: ResolvedGrip["offset"];
  } | null;
  /** Optional support socket on this owned item; the support hand owns no entity. */
  support: {
    hand: "left" | "right";
    attached: boolean;
    blend: number;
    tracked_palm: ResolvedGrip["offset"];
    pressed: [boolean, boolean];
    blocked: [boolean, boolean];
    step_dt: number;
    visual_trigger: number;
    finger_curls: FingerCurls | null;
    /** The support profile in use: its palm anchor and wrist rotation, and
     * whether its fingers are curls or captured bones. */
    palm_anchor: Vec3;
    rotation_degrees: Vec3;
    finger_pose: "curls" | "bones";
    socket_position: ResolvedGrip["offset"];
    pump?: {
      parameter: number;
      value: number;
      fraction: number;
      travel: ResolvedGrip["offset"];
      world_travel: ResolvedGrip["offset"];
    } | null;
    controller_position: ResolvedGrip["offset"];
    controller_rotation: ResolvedGrip["rotation"];
    model_position: ResolvedGrip["offset"];
    model_rotation: ResolvedGrip["rotation"];
    primary_palm: ResolvedGrip["offset"];
    /** Primary palm on the rendered, collision-resolved weapon. */
    visible_primary_palm: ResolvedGrip["offset"];
    /** Controller-driven pivot calibrated on support acquisition. */
    control_primary_palm: ResolvedGrip["offset"];
    primary_anchor: ResolvedGrip["offset"];
    support_anchor: ResolvedGrip["offset"];
    /** World-space segment endpoints, or null for a fixed socket. */
    region_endpoints: [ResolvedGrip["offset"], ResolvedGrip["offset"]] | null;
    grab_radius: number;
    release_distance: number;
    max_swing_degrees: number;
  } | null;
}

export type FingerCurls = [number,number,number,number,number];

/** Per-finger curls, or explicit finger-bone rotations (SteamVR bones 2..=25). */
export type GripFingers =
  | {
      curls: FingerCurls;
      /** Optional pressed pose; omission preserves resting curls at any trigger value. */
      trigger_curls?: FingerCurls;
    }
  | {
      bones: ResolvedGrip["rotation"][];
      trigger_bones?: ResolvedGrip["rotation"][];
    };

export type ResolvedGrip = {
  item_scale: number;
  pose_family: string;
  offset: {x:number;y:number;z:number};
  rotation: {s:number;v:{x:number;y:number;z:number}};
  /** The glove's turn off its controller; absent for none. */
  hand_rotation?: {s:number;v:{x:number;y:number;z:number}};
  contacts: (Vec3 | null)[];
  anchor: Vec3;
  score: number;
} & GripFingers;

/** Opt-in debug VR floor-relative stage poses, in meters. Requires --vr. */
export interface TrackingPatch {
  enabled?: boolean;
  position_tracked?: boolean;
  /** Forget standing calibration after changing reference space. */
  reset?: boolean;
  head_position?: Vec3;
  left_hand_position?: Vec3;
  right_hand_position?: Vec3;
}

export interface TrackingStatus {
  enabled: boolean;
  position_tracked: boolean;
  head_position: Vec3 | null;
  left_hand_position: Vec3 | null;
  right_hand_position: Vec3 | null;
  physical_crouch: boolean;
  explicit_crouch: boolean;
  /** Actual post-stance pawn-local eye, in world units. */
  resolved_head_position: Vec3;
}
