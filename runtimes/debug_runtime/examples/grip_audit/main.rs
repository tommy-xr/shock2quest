//! Render every fitted VR weapon with its gloves, one- and two-handed, trigger
//! open and pressed, from fixed cameras, and measure how far the glove's skin
//! is through (or off) the weapon. Headless: a hidden GL context, the game's
//! own assets, glove and grip math.
//!
//! cargo run -p debug_runtime --example grip_audit -- --output /tmp/grips
use std::{collections::BTreeMap, path::PathBuf};

use anyhow::{Context, Result, ensure};
use cgmath::{InnerSpace, Matrix3, Matrix4, One, Quaternion, Rotation, Vector3, vec2, vec3};
use clap::Parser;
use dark::{
    glb_model::GlbModel,
    importers::{
        GLB_MODELS_IMPORTER, GLOVE_WEAPON_IMPORTER, skinned_point, skinned_vertices_from_glb_bytes,
    },
};
use engine::{
    assets::asset_cache::AssetCache,
    scene::{SceneObject, VertexPosition, VertexPositionTextureSkinnedNormal, color_material},
};
use glfw::Context as _;
use shock2vr::{
    GloveRenderer, HandLight, Handedness, METERS_PER_WORLD_UNIT,
    hand_pose::{HandPoseRetarget, Pose},
    vr_grip::{FingerPose, GripKinematics, GripLibrary, GripSurface, ResolvedGrip, glove_to_hand},
    vr_support::{GripPose, SupportProfile},
    weapon_muzzle::aim_error_deg,
};

mod refine;

const WEAPONS: [&str; 14] = [
    "atek_h", "lasehand", "empgun_h", "ar15_h", "sg_h", "gren_h", "sfg_h", "fsn_h", "al_h",
    "viro_h", "wrench_h", "rapier_h", "shard_h", "psword_h",
];
const REGIONS: [&str; 6] = ["thumb", "index", "middle", "ring", "pinky", "palm"];
const GLOVE_MODEL: &str = "vr_glove_model.glb";

#[derive(Parser)]
struct Args {
    /// Weapon models to audit (default: all)
    #[arg(long, value_delimiter = ',')]
    models: Vec<String>,
    #[arg(long, default_value = "assets/vr-weapon-grips.json")]
    weapon_library: PathBuf,
    #[arg(long, default_value = "assets/vr-support-grips.json")]
    support_library: PathBuf,
    /// Primary hands to measure; only the first is drawn
    #[arg(long, value_delimiter = ',', default_value = "right")]
    hands: Vec<String>,
    /// Only these views (right,left,top,bottom,front,back,eye,close,wide)
    #[arg(long, value_delimiter = ',')]
    views: Vec<String>,
    #[arg(long, default_value_t = 420)]
    size: u32,
    /// Also draw the hands the weapon's artist modelled ("authored-*.png")
    #[arg(long)]
    authored: bool,
    /// Measure only, no images
    #[arg(long)]
    no_images: bool,
    /// Close the fingers onto the weapon before measuring (the grip tools'
    /// Unbury then Tighten) and write both libraries to <output>
    #[arg(long)]
    tighten: bool,
    /// Clean up the libraries' poses with small moves (`Refiner`) before
    /// measuring, and write both libraries to <output>. Only the first hand's
    /// primary grips move: mirror them to the other hand afterwards
    #[arg(long)]
    refine: bool,
    /// Moves `--refine` tries per weapon
    #[arg(long, default_value_t = 250)]
    evals: usize,
    /// Also write each weapon's triangles, in the frame grips are in, to
    /// <output>/<model>.json
    #[arg(long)]
    geometry: bool,
    /// Receives <model>/<state>-<view>.png and report.json
    #[arg(long)]
    output: PathBuf,
}

/// The glove's skin vertices, posed as `GloveRenderer` draws them.
struct Skin {
    model: GlbModel,
    retarget: HandPoseRetarget,
    vertices: Vec<VertexPositionTextureSkinnedNormal>,
}

impl Skin {
    fn new(cache: &mut AssetCache) -> Result<Self> {
        let model = cache
            .get(&GLB_MODELS_IMPORTER, GLOVE_MODEL)
            .as_ref()
            .clone();
        let reader = cache.get_raw_reader(GLOVE_MODEL).context("No glove")?;
        let mut bytes = Vec::new();
        std::io::copy(&mut *reader.borrow_mut(), &mut bytes)?;
        Ok(Self {
            retarget: HandPoseRetarget::for_right_glove(model.skeleton()),
            vertices: skinned_vertices_from_glb_bytes(&bytes).context("No glove skin")?,
            model,
        })
    }

    /// Each vertex in the glove's frame, with its `REGIONS` index.
    fn posed(&mut self, fingers: &FingerPose, hand: Handedness) -> Vec<(Vector3<f32>, usize)> {
        let pose = Pose::from_finger_bones(&fingers.rest_bones());
        self.retarget.apply(&pose, &mut self.model);
        let palette = self.model.get_skinning_matrices();
        let to_hand = glove_to_hand(hand);
        self.vertices
            .iter()
            .filter_map(|vertex| {
                let point = to_hand * skinned_point(vertex, &palette)?.to_homogeneous();
                let heaviest = (0..4)
                    .max_by(|&a, &b| vertex.bone_weights[a].total_cmp(&vertex.bone_weights[b]))?;
                let region = match vertex.bone_indices[heaviest] {
                    2..=5 => 0,
                    7..=10 => 1,
                    12..=15 => 2,
                    17..=20 => 3,
                    22..=25 => 4,
                    _ => 5,
                };
                Some((point.truncate(), region))
            })
            .collect()
    }
}

fn mm(world: f32) -> f32 {
    (world * METERS_PER_WORLD_UNIT * 10_000.0).round() / 10.0
}

/// Per region: how deep its skin is in the weapon and how much of it is over
/// 2 mm in, or how far off the weapon its nearest skin is.
fn measure(
    surface: &GripSurface,
    grip: &ResolvedGrip,
    skin: &[(Vector3<f32>, usize)],
) -> serde_json::Value {
    let mut nearest = [f32::INFINITY; 6];
    let mut deep = [0usize; 6];
    let mut count = [0usize; 6];
    for (point, region) in skin {
        let distance = surface.signed_distance(grip, *point);
        nearest[*region] = nearest[*region].min(distance);
        count[*region] += 1;
        deep[*region] += (mm(distance) < -2.0) as usize;
    }
    REGIONS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let value = serde_json::json!({
                "nearest_mm": mm(nearest[i]),
                "buried_pct": (100.0 * deep[i] as f32 / count[i].max(1) as f32).round(),
            });
            (name.to_string(), value)
        })
        .collect::<serde_json::Map<_, _>>()
        .into()
}

/// `grip`'s fingers opened out of the weapon, then closed onto it: the rest
/// pose, then the trigger pose's index.
fn tighten(
    surface: &GripSurface,
    glove: &mut GloveRenderer,
    hand: Handedness,
    grip: &ResolvedGrip,
) -> ResolvedGrip {
    let mut grip = grip.clone();
    let trigger = grip.fingers.has_trigger_pose();
    for (pressed, fingers) in [
        (false, [true; 5]),
        (true, [false, true, false, false, false]),
    ] {
        if pressed && !trigger {
            continue;
        }
        grip = surface
            .unbury(&grip, pressed, fingers, |b| glove.finger_chains(b, hand))
            .grip;
        grip = surface
            .tighten(&grip, pressed, fingers, |b| glove.finger_chains(b, hand))
            .grip;
    }
    grip
}

struct Camera {
    name: &'static str,
    /// Eye direction from the target, in the controller's frame (-Z fires).
    from: Vector3<f32>,
    up: Vector3<f32>,
}

fn cameras(hand: Handedness) -> Vec<Camera> {
    let side = if hand == Handedness::Right { 1.0 } else { -1.0 };
    let up = vec3(0.0, 1.0, 0.0);
    let camera = |name, from: Vector3<f32>, up| Camera { name, from, up };
    vec![
        camera("right", vec3(1.0, 0.0, 0.0), up),
        camera("left", vec3(-1.0, 0.0, 0.0), up),
        camera("top", vec3(0.0, 1.0, 0.0), vec3(0.0, 0.0, -1.0)),
        camera("bottom", vec3(0.0, -1.0, 0.0), vec3(0.0, 0.0, -1.0)),
        camera("front", vec3(0.0, 0.0, -1.0), up),
        camera("back", vec3(0.0, 0.0, 1.0), up),
        // The player's own eye: above, behind and inboard of the hand.
        camera("eye", vec3(-0.15 * side, 0.22, 0.42), up),
        // Thumb side of the primary hand, from the front quarter.
        camera("close", vec3(-0.8 * side, 0.35, -0.5), up),
        camera("wide", vec3(-1.0 * side, 0.25, 0.35), up),
    ]
}

struct Target {
    fbo: u32,
    size: i32,
}

impl Target {
    fn new(size: i32) -> Result<Self> {
        let (mut fbo, mut color, mut depth) = (0, 0, 0);
        unsafe {
            gl::GenFramebuffers(1, &mut fbo);
            gl::BindFramebuffer(gl::FRAMEBUFFER, fbo);
            gl::GenRenderbuffers(1, &mut color);
            gl::BindRenderbuffer(gl::RENDERBUFFER, color);
            gl::RenderbufferStorage(gl::RENDERBUFFER, gl::RGBA8, size, size);
            gl::FramebufferRenderbuffer(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::RENDERBUFFER,
                color,
            );
            gl::GenRenderbuffers(1, &mut depth);
            gl::BindRenderbuffer(gl::RENDERBUFFER, depth);
            gl::RenderbufferStorage(gl::RENDERBUFFER, gl::DEPTH_COMPONENT24, size, size);
            gl::FramebufferRenderbuffer(
                gl::FRAMEBUFFER,
                gl::DEPTH_ATTACHMENT,
                gl::RENDERBUFFER,
                depth,
            );
            ensure!(
                gl::CheckFramebufferStatus(gl::FRAMEBUFFER) == gl::FRAMEBUFFER_COMPLETE,
                "Framebuffer incomplete"
            );
        }
        Ok(Self { fbo, size })
    }

    /// Draw `objects` from `camera`, framing a `radius` sphere at `center`.
    fn shoot(
        &self,
        engine: &dyn engine::Engine,
        objects: &[SceneObject],
        camera: &Camera,
        (center, radius): (Vector3<f32>, f32),
        path: &std::path::Path,
    ) -> Result<()> {
        let mut scene = engine::scene::Scene::from_objects(objects.to_vec());
        let mut lights = engine::scene::light::LightArray::new()
            .with_object_lighting(vec3(0.55, 0.55, 0.55), 0.0)
            .with_specular(1.0);
        let lit = radius.max(0.8);
        for offset in [vec3(2.0, 2.0, 1.0), vec3(-2.0, 1.0, 1.0)] {
            let mut light = engine::scene::SpotLight::new(
                center + offset * lit,
                -offset * lit,
                vec3(1.0, 0.97, 0.92),
                0.9 * lit * offset.magnitude(),
            );
            light.range = lit * 8.0;
            lights.add_light(light);
        }
        scene.lights = lights;
        let back = camera.from.normalize();
        let right = camera.up.cross(back).normalize();
        let rotation = Quaternion::from(Matrix3::from_cols(right, back.cross(right), back));
        let context = engine::EngineRenderContext {
            terrain_wetness: 0.0,
            self_depth: engine::scene::self_depth::Phase::None,
            world_wave: Default::default(),
            ambient_light_intensity: 1.0,
            level_light_intensity: 1.0,
            time: 0.0,
            camera_offset: center + back * radius * 3.9,
            camera_rotation: Quaternion::one(),
            head_offset: vec3(0.0, 0.0, 0.0),
            head_rotation: rotation,
            projection_matrix: cgmath::perspective(cgmath::Deg(30.0), 1.0, 0.01, 100.0),
            screen_size: vec2(self.size as f32, self.size as f32),
            multiview: None,
        };
        let mut pixels = vec![0u8; (self.size * self.size * 4) as usize];
        let mut depths = vec![0f32; (self.size * self.size) as usize];
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, self.fbo);
            gl::Viewport(0, 0, self.size, self.size);
            engine.render(&context, &scene);
            gl::BindFramebuffer(gl::FRAMEBUFFER, self.fbo);
            gl::PixelStorei(gl::PACK_ALIGNMENT, 1);
            gl::ReadPixels(
                0,
                0,
                self.size,
                self.size,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                pixels.as_mut_ptr().cast(),
            );
            gl::ReadPixels(
                0,
                0,
                self.size,
                self.size,
                gl::DEPTH_COMPONENT,
                gl::FLOAT,
                depths.as_mut_ptr().cast(),
            );
        }
        // A grey backdrop, and lifted shadows: the glove and most guns are
        // near black.
        for (pixel, depth) in pixels.chunks_exact_mut(4).zip(&depths) {
            if *depth >= 1.0 {
                pixel[..3].copy_from_slice(&[92, 98, 108]);
            } else {
                for channel in &mut pixel[..3] {
                    *channel = (255.0 * (*channel as f32 / 255.0).powf(0.55)) as u8;
                }
            }
            pixel[3] = 255;
        }
        let size = self.size as u32;
        let image = image::RgbaImage::from_raw(size, size, pixels).context("Image size")?;
        let image = image::imageops::flip_vertical(&image);
        // Drawn at twice the size: this is the antialiasing.
        let half = image::imageops::resize(
            &image,
            size / 2,
            size / 2,
            image::imageops::FilterType::Triangle,
        );
        image::DynamicImage::ImageRgba8(half).to_rgb8().save(path)?;
        Ok(())
    }
}

/// The controller frame's bounding sphere of the hands (`near`) and of
/// everything (`wide`).
fn sphere(points: impl Iterator<Item = Vector3<f32>>) -> (Vector3<f32>, f32) {
    let inf = f32::INFINITY;
    let (mut min, mut max) = (vec3(inf, inf, inf), vec3(-inf, -inf, -inf));
    for p in points {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    ((min + max) * 0.5, (max - min).magnitude() * 0.5)
}

struct Hand {
    side: Handedness,
    pose: GripPose,
    /// The weapon as this glove holds it.
    grip: ResolvedGrip,
}

fn glove_objects(glove: &mut GloveRenderer, hand: &Hand, fingers: &FingerPose) -> Vec<SceneObject> {
    glove.render_hand(
        hand.pose.position,
        hand.pose.rotation,
        hand.side,
        0.0,
        0.0,
        true,
        None,
        Some((fingers.hand_shape_at(0.0), 1.0)),
        HandLight::Off,
        None,
    )
}

fn main() -> Result<()> {
    let args = Args::parse();
    let mut weapons: GripLibrary = serde_json::from_slice(&std::fs::read(&args.weapon_library)?)?;
    let mut supports: BTreeMap<String, SupportProfile> =
        serde_json::from_slice(&std::fs::read(&args.support_library)?)?;
    std::fs::create_dir_all(&args.output)?;

    let mut glfw = glfw::init(glfw::fail_on_errors)?;
    glfw.window_hint(glfw::WindowHint::ContextVersion(4, 1));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));
    #[cfg(target_os = "macos")]
    glfw.window_hint(glfw::WindowHint::OpenGlForwardCompat(true));
    glfw.window_hint(glfw::WindowHint::Visible(false));
    let (mut window, _events) = glfw
        .create_window(64, 64, "Grip audit", glfw::WindowMode::Windowed)
        .context("GL context unavailable")?;
    window.make_current();
    gl::load_with(|symbol| window.get_proc_address(symbol) as *const _);
    let engine = engine::opengl();
    let mut cache = AssetCache::new(
        shock2vr::paths::data_root().to_string_lossy().into_owned(),
        shock2vr::game_asset_mounts(engine.get_storage()),
    );
    let mut glove = GloveRenderer::new(&mut cache).context("Production glove unavailable")?;
    let mut skin = Skin::new(&mut cache)?;
    let rigs: [GripKinematics; 2] =
        [Handedness::Left, Handedness::Right].map(|hand| glove.grip_kinematics(hand));
    let rig = |hand| &rigs[(hand == Handedness::Right) as usize];
    let target = Target::new(args.size as i32 * 2)?;

    let mut report = serde_json::Map::new();
    let models: Vec<String> = if args.models.is_empty() {
        WEAPONS.map(str::to_owned).to_vec()
    } else {
        args.models.clone()
    };
    for name in &models {
        let file = format!("{name}.bin");
        let mut by_hand = serde_json::Map::new();
        for (drawn, hand_name) in args.hands.iter().enumerate() {
            let hand = match hand_name.as_str() {
                "left" => Handedness::Left,
                "right" => Handedness::Right,
                other => anyhow::bail!("Unknown hand {other}"),
            };
            let other = match hand {
                Handedness::Left => Handedness::Right,
                Handedness::Right => Handedness::Left,
            };
            let (triangles, arms, _) = shock2vr::vr_weapon_grip::inputs(&mut cache, &file, hand)
                .with_context(|| format!("{name}: no weapon geometry"))?;
            if args.geometry && drawn == 0 {
                let points: Vec<[f32; 3]> = triangles
                    .iter()
                    .flatten()
                    .map(|p| [p.x, p.y, p.z])
                    .collect();
                std::fs::write(
                    args.output.join(format!("{name}.json")),
                    serde_json::to_string(&points)?,
                )?;
            }
            let surface = GripSurface::new(&triangles).context("Unusable surface")?;
            let entry = weapons
                .entries
                .iter_mut()
                .find(|e| e.model == *name && e.hand == *hand_name)
                .with_context(|| format!("{name}/{hand_name}: no grip"))?;
            if args.tighten {
                entry.grip = tighten(&surface, &mut glove, hand, &entry.grip);
            }
            if args.refine && drawn == 0 {
                let refiner = refine::Refiner {
                    surface: &surface,
                    hand,
                    gun: !shock2vr::vr_weapon_grip::is_melee(name),
                    palm: rig(hand).palm,
                };
                let (grip, before, after) = refiner.run(&mut skin, &entry.grip, args.evals);
                entry.grip = grip;
                println!("{name} primary fit {before:.1} -> {after:.1}");
            }
            let grip = entry.grip.clone();
            let turn = grip.hand_rotation;
            let gun = GripPose {
                position: turn.rotate_vector(grip.offset),
                rotation: turn * grip.rotation,
            };
            let primary = Hand {
                side: hand,
                pose: GripPose {
                    position: vec3(0.0, 0.0, 0.0),
                    rotation: turn,
                },
                grip: grip.clone(),
            };
            let support = match supports.get_mut(name) {
                Some(profile) => {
                    let mirror = shock2vr::vr_weapon_grip::model_mirror(&mut cache, &file)
                        .context("No model mirror")?;
                    let anchor = profile.anchor_in_frame(hand, mirror) * grip.item_scale;
                    let pose = profile.glove_pose(hand, gun, &grip, rig(other), anchor);
                    let back = pose.rotation.conjugate();
                    let mut held = grip.clone();
                    held.offset = back.rotate_vector(gun.position - pose.position);
                    held.rotation = back * gun.rotation;
                    held.fingers = profile.fingers.clone();
                    // The support pose is shared: fit it as the first hand sees it.
                    if args.tighten && drawn == 0 {
                        held = tighten(&surface, &mut glove, other, &held);
                        profile.fingers = held.fingers.clone();
                    }
                    Some(Hand {
                        side: other,
                        pose,
                        grip: held,
                    })
                }
                None => None,
            };

            let aim = shock2vr::weapon_muzzle::held_muzzle(&mut cache, &file, hand)
                .map(|muzzle| aim_error_deg(gun.rotation, muzzle.axis));
            let mut states = serde_json::Map::new();
            let source = cache.get(&GLOVE_WEAPON_IMPORTER, &file);
            let source = source.as_ref().as_ref().context("No weapon model")?;
            let mut model = source.model.clone();
            model.apply_local_transform(shock2vr::vr_weapon_grip::model_frame(source, name, hand));
            let gun_transform = Matrix4::from_translation(gun.position)
                * Matrix4::from(gun.rotation)
                * Matrix4::from_scale(grip.item_scale);
            let gun_objects = dark::model::Model::transform(&model, gun_transform);
            let gun_objects = gun_objects.clone_scene_objects();
            let gun_points = || {
                triangles
                    .iter()
                    .flatten()
                    .map(|p| (gun_transform * p.to_homogeneous()).truncate())
            };
            let draw = drawn == 0 && !args.no_images;
            let folder = args.output.join(name);
            if draw {
                std::fs::create_dir_all(&folder)?;
            }
            let wanted = |camera: &Camera| {
                args.views.is_empty() || args.views.iter().any(|v| v == camera.name)
            };
            for (stance, hands) in [
                ("one", vec![&primary]),
                (
                    "two",
                    support.iter().fold(vec![&primary], |mut v, s| {
                        v.push(s);
                        v
                    }),
                ),
            ] {
                if stance == "two" && support.is_none() {
                    continue;
                }
                for (trigger, amount) in [("open", 0.0), ("pressed", 1.0)] {
                    let mut objects = gun_objects.clone();
                    let mut hand_points = Vec::new();
                    let mut measured = serde_json::Map::new();
                    for (i, held) in hands.iter().enumerate() {
                        // The support glove has its own trigger, unpulled here.
                        let fingers = held.grip.fingers.at(if i == 0 { amount } else { 0.0 });
                        let posed = skin.posed(&fingers, held.side);
                        measured.insert(
                            ["primary", "support"][i].to_owned(),
                            measure(&surface, &held.grip, &posed),
                        );
                        hand_points.extend(posed.iter().map(|(p, _)| held.pose.point(*p)));
                        objects.extend(glove_objects(&mut glove, held, &fingers));
                    }
                    let state = format!("{stance}-{trigger}");
                    states.insert(state.clone(), measured.into());
                    if !draw {
                        continue;
                    }
                    let near = sphere(hand_points.iter().copied());
                    let wide = sphere(hand_points.iter().copied().chain(gun_points()));
                    for camera in cameras(hand).iter().filter(|c| wanted(c)) {
                        let frame = match camera.name {
                            "wide" => wide,
                            _ => (near.0, near.1 * 0.9),
                        };
                        let path = folder.join(format!("{state}-{}.png", camera.name));
                        target.shoot(&*engine, &objects, camera, frame, &path)?;
                    }
                }
            }
            if draw && args.authored && !arms.is_empty() {
                let mut objects = gun_objects.clone();
                let vertices: Vec<_> = arms
                    .iter()
                    .map(|p| VertexPosition {
                        position: (gun_transform * p.to_homogeneous()).truncate(),
                    })
                    .collect();
                objects.push(SceneObject::new(
                    color_material::create_shaded_grid(vec3(0.85, 0.62, 0.48)),
                    Box::new(engine::scene::mesh::create(vertices)),
                ));
                let posed = skin.posed(&grip.fingers.at(0.0), hand);
                let near = sphere(posed.iter().map(|(p, _)| primary.pose.point(*p)));
                let wide = sphere(gun_points());
                for camera in cameras(hand).iter().filter(|c| wanted(c)) {
                    let frame = match camera.name {
                        "wide" => wide,
                        _ => (near.0, near.1 * 0.9),
                    };
                    let path = folder.join(format!("authored-{}.png", camera.name));
                    target.shoot(&*engine, &objects, camera, frame, &path)?;
                }
            }
            by_hand.insert(
                hand_name.clone(),
                serde_json::json!({
                    "aim_error_deg": aim,
                    "wrist_turn_deg": shock2vr::weapon_muzzle::turn_deg(turn),
                    "item_scale": grip.item_scale,
                    "has_trigger_pose": grip.fingers.has_trigger_pose(),
                    "states": states,
                }),
            );
        }
        println!("{name}");
        report.insert(name.clone(), by_hand.into());
    }
    std::fs::write(
        args.output.join("report.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    if args.tighten || args.refine {
        std::fs::write(
            args.output.join("vr-weapon-grips.json"),
            serde_json::to_string_pretty(&weapons)? + "\n",
        )?;
        std::fs::write(
            args.output.join("vr-support-grips.json"),
            serde_json::to_string_pretty(&supports)? + "\n",
        )?;
    }
    Ok(())
}
