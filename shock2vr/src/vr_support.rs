//! Rigid two-anchor posing. Geometry, scale and ownership stay with the primary hand.
use cgmath::{
    Deg, EuclideanSpace, Euler, InnerSpace, Matrix4, Point3, Quaternion, Rotation, Transform,
    Vector3,
};
use serde::{Deserialize, Serialize};

use crate::vr_grip::FingerPose;

/// Authored support sockets and regions currently enabled in gameplay.
/// Keep the Explorer eligibility notice and runtime policy together.
pub fn supports_model(model: &str) -> bool {
    matches!(
        model,
        "wrench_h" | "rapier_h" | "shard_h" | "atek_h" | "ar15_h" | "sg_h" | "fsn_h" | "al_h"
    )
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct GripPose {
    pub position: Vector3<f32>,
    pub rotation: Quaternion<f32>,
}

impl GripPose {
    pub fn point(self, local: Vector3<f32>) -> Vector3<f32> {
        self.position + self.rotation.rotate_vector(local)
    }

    pub fn is_tracked(self) -> bool {
        [
            self.position.x,
            self.position.y,
            self.position.z,
            self.rotation.s,
            self.rotation.v.x,
            self.rotation.v.y,
            self.rotation.v.z,
        ]
        .into_iter()
        .all(f32::is_finite)
            && crate::util::tracked_rotation(self.rotation).is_some()
    }
}

/// A model-local segment swept by the profile's grab radius.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SupportRegion {
    pub start: [f32; 3],
    pub end: [f32; 3],
}

/// A support contact carried by an LGMD slider. Values use the asset's scalar
/// units; the rig supplies the axis and the prepared grip supplies the scale.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SupportMotion {
    pub parameter: i32,
    pub closed: f32,
    pub open: f32,
}

impl SupportMotion {
    pub fn value(self, fraction: f32) -> f32 {
        self.closed + (self.open - self.closed) * fraction
    }

    pub fn travel(
        self,
        rig: &dark::object_articulation::ObjectArticulation,
    ) -> Option<Vector3<f32>> {
        let joint = rig
            .joints
            .iter()
            .find(|j| j.parameter == self.parameter && j.motion_type == 2)?;
        let closed = rig.pose(&[(self.parameter, self.closed)]);
        let open = rig.pose(&[(self.parameter, self.open)]);
        Some((open.get(joint.index as usize)?.w - closed.get(joint.index as usize)?.w).truncate())
    }
}

/// The rail is inward from the support contact toward the primary hand. Match
/// hand separation, not a projection onto last frame's gun: steering around the
/// primary hand must not accidentally rack the pump. The two-hand solver then
/// aligns this anchor vector to the hand direction without stretching the gun.
pub fn pump_fraction_from_separation(
    closed: Vector3<f32>,
    travel: Vector3<f32>,
    separation: f32,
) -> Option<f32> {
    if !separation.is_finite()
        || travel.magnitude2() < 1e-8
        || closed.dot(travel) >= 0.0
        || (closed + travel).dot(travel) >= 0.0
    {
        return None;
    }
    let mut lo = 0.0;
    let mut hi = 1.0;
    for _ in 0..20 {
        let mid = (lo + hi) * 0.5;
        if (closed + travel * mid).magnitude() > separation {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some((lo + hi) * 0.5)
}

/// Anchor in the normalized weapon mesh used by prepared grips (before item scale).
/// Stored in the right-primary model frame; the renderer supplies the opposite frame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SupportProfile {
    pub palm_anchor: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<SupportRegion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<SupportMotion>,
    /// Support wrist rotation relative to the primary wrist; authored right-primary.
    #[serde(default)]
    pub rotation_degrees: [f32; 3],
    #[serde(flatten)]
    pub fingers: FingerPose,
    pub grab_radius: f32,
    pub release_distance: f32,
    pub max_swing_degrees: f32,
}

/// What the grip pose workbench captures of a support grip: the palm's place
/// on the item, the wrist rotation and the fingers. Region, motion and radii
/// stay authored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SupportPose {
    pub palm_anchor: [f32; 3],
    pub rotation_degrees: [f32; 3],
    #[serde(flatten)]
    pub fingers: FingerPose,
}

/// Put captured support poses (the overrides file's) over the authored
/// profiles. A pose without an authored profile, or that would make it
/// invalid, is ignored.
pub fn apply_overrides(
    profiles: &mut std::collections::HashMap<String, SupportProfile>,
    overrides: &std::collections::BTreeMap<String, SupportPose>,
) {
    for (model, pose) in overrides {
        let posed = profiles.get(model).map(|profile| profile.with_pose(pose));
        match posed {
            Some(posed) if posed.is_valid() => {
                profiles.insert(model.clone(), posed);
            }
            _ => println!("SHOCK2QUEST_VR_GRIP_OVERRIDES support={model} ignored=true"),
        }
    }
}

/// A right-primary support rotation for `primary`: the glove mirrors hand X
/// independently of the item's model axes. Its own inverse.
fn mirror_for(primary: crate::Handedness, q: Quaternion<f32>) -> Quaternion<f32> {
    if primary == crate::Handedness::Left {
        Quaternion::new(q.s, q.v.x, -q.v.y, -q.v.z)
    } else {
        q
    }
}

impl SupportProfile {
    /// This profile with a captured pose in place of its authored one. A
    /// sliding grip keeps the palm on its region in play, so a palm off it
    /// moves to the region's nearest point (`closest_anchor` alike).
    pub fn with_pose(&self, pose: &SupportPose) -> SupportProfile {
        let palm = Vector3::from(pose.palm_anchor);
        let palm_anchor = self.region.as_ref().map_or(pose.palm_anchor, |region| {
            let (start, end) = (Vector3::from(region.start), Vector3::from(region.end));
            let along = end - start;
            let t = if along.magnitude2() < 1e-8 {
                0.0
            } else {
                ((palm - start).dot(along) / along.magnitude2()).clamp(0.0, 1.0)
            };
            (start + along * t).into()
        });
        SupportProfile {
            palm_anchor,
            rotation_degrees: pose.rotation_degrees,
            fingers: pose.fingers.clone(),
            ..self.clone()
        }
    }

    /// `glove_pose` inverted: the pose that draws the support glove at
    /// `glove` (with `fingers`) while the primary grip `grip` holds the
    /// item's model frame at `model`. `None` for a degenerate mirror.
    pub fn captured_pose(
        primary: crate::Handedness,
        model: GripPose,
        grip: &crate::vr_grip::ResolvedGrip,
        support_rig: &crate::vr_grip::GripKinematics,
        model_mirror: Matrix4<f32>,
        glove: GripPose,
        fingers: FingerPose,
    ) -> Option<SupportPose> {
        use cgmath::SquareMatrix;
        let primary_rotation = model.rotation * grip.rotation.conjugate();
        let q = mirror_for(
            primary,
            (primary_rotation.invert() * glove.rotation).normalize(),
        );
        let euler = Euler::from(q);
        let palm = glove.point(support_rig.palm_in_world());
        let local = Point3::from_vec(
            model.rotation.invert().rotate_vector(palm - model.position) / grip.item_scale,
        );
        let anchor = if primary == crate::Handedness::Left {
            model_mirror.invert()?.transform_point(local)
        } else {
            local
        };
        Some(SupportPose {
            palm_anchor: anchor.into(),
            rotation_degrees: [euler.x, euler.y, euler.z].map(|angle| Deg::from(angle).0),
            fingers,
        })
    }

    pub fn is_valid(&self) -> bool {
        self.palm_anchor.iter().all(|v| v.is_finite())
            && self.motion.is_none_or(|m| {
                m.parameter >= 0
                    && m.closed.is_finite()
                    && m.open.is_finite()
                    && (m.open - m.closed).abs() > 1e-5
            })
            && self
                .region
                .as_ref()
                .is_none_or(|r| r.start.iter().chain(&r.end).all(|v| v.is_finite()))
            && self
                .rotation_degrees
                .iter()
                .all(|v| v.is_finite() && v.abs() <= 360.0)
            && self.fingers.is_valid()
            && self.grab_radius.is_finite()
            && (0.01..=0.15).contains(&self.grab_radius)
            && self.release_distance.is_finite()
            && (self.grab_radius..=1.0).contains(&self.release_distance)
            && (20.0..=180.0).contains(&self.max_swing_degrees)
    }

    /// Shared runtime/editor support glove placement from the same palm anchor.
    pub fn glove_pose(
        &self,
        primary: crate::Handedness,
        model: GripPose,
        grip: &crate::vr_grip::ResolvedGrip,
        support_rig: &crate::vr_grip::GripKinematics,
        scaled_anchor: Vector3<f32>,
    ) -> GripPose {
        let [x, y, z] = self.rotation_degrees;
        let q = Quaternion::from(Euler::new(Deg(x), Deg(y), Deg(z)));
        let rotation = model.rotation * grip.rotation.conjugate() * mirror_for(primary, q);
        GripPose {
            position: model.point(scaled_anchor)
                - rotation.rotate_vector(support_rig.palm_in_world()),
            rotation,
        }
    }

    pub fn allows_swing(&self, from: Vector3<f32>, to: Vector3<f32>) -> bool {
        from.magnitude2() > 1e-8
            && to.magnitude2() > 1e-8
            && from.normalize().dot(to.normalize()) >= self.max_swing_degrees.to_radians().cos()
    }

    pub fn region_in_frame(
        &self,
        primary: crate::Handedness,
        mirror: Matrix4<f32>,
    ) -> [Vector3<f32>; 2] {
        let points = self
            .region
            .as_ref()
            .map_or([self.palm_anchor; 2], |r| [r.start, r.end]);
        points.map(|p| Self::point_in_frame(p, primary, mirror))
    }

    /// Query in scaled model space. The chosen anchor is locked by the attachment.
    pub fn closest_anchor(
        &self,
        primary: crate::Handedness,
        mirror: Matrix4<f32>,
        scale: f32,
        model: GripPose,
        palm: Vector3<f32>,
    ) -> Vector3<f32> {
        use rapier3d::{
            na,
            parry::{query::PointQuery, shape::Segment},
        };
        let [a, b] = self.region_in_frame(primary, mirror).map(|p| p * scale);
        if (b - a).magnitude2() < 1e-8 {
            return a;
        }
        let local = model
            .rotation
            .conjugate()
            .rotate_vector(palm - model.position);
        let segment = Segment::new(
            na::Point3::new(a.x, a.y, a.z),
            na::Point3::new(b.x, b.y, b.z),
        );
        let point = segment
            .project_local_point(&na::Point3::new(local.x, local.y, local.z), false)
            .point;
        Vector3::new(point.x, point.y, point.z)
    }

    /// Use the same reflection as the rendered item: gun Z and posed melee X
    /// are different model frames even though both gloves mirror hand X.
    pub fn anchor_in_frame(
        &self,
        primary: crate::Handedness,
        model_mirror: Matrix4<f32>,
    ) -> Vector3<f32> {
        Self::point_in_frame(self.palm_anchor, primary, model_mirror)
    }

    pub fn point_in_frame(
        point: [f32; 3],
        primary: crate::Handedness,
        model_mirror: Matrix4<f32>,
    ) -> Vector3<f32> {
        let point = Point3::from(point);
        let point = if primary == crate::Handedness::Left {
            model_mirror.transform_point(point)
        } else {
            point
        };
        point.to_homogeneous().truncate()
    }
}

/// Keep the primary anchor exact, align the anchor vector, and inherit twist
/// from the primary orientation. Coincident hands keep the previous rotation.
/// Anchors are already scaled: there is no scale solve or hand-distance stretch.
pub fn solve_two_hand_pose(
    primary_palm: Vector3<f32>,
    support_palm: Vector3<f32>,
    primary_rotation: Quaternion<f32>,
    primary_anchor: Vector3<f32>,
    support_anchor: Vector3<f32>,
    previous_rotation: Quaternion<f32>,
) -> GripPose {
    let source = primary_rotation.rotate_vector(support_anchor - primary_anchor);
    let target = support_palm - primary_palm;
    let rotation = if source.magnitude2() < 1e-8 || target.magnitude2() < 1e-8 {
        previous_rotation
    } else {
        let from = source.normalize();
        // The antiparallel case needs a deterministic primary-hand twist axis.
        let mut axis = primary_rotation.rotate_vector(Vector3::unit_x());
        if axis.dot(from).abs() > 0.9 {
            axis = primary_rotation.rotate_vector(Vector3::unit_z());
        }
        let axis = (axis - from * axis.dot(from)).normalize();
        (Quaternion::from_arc(from, target.normalize(), Some(axis)) * primary_rotation).normalize()
    };
    GripPose {
        position: primary_palm - rotation.rotate_vector(primary_anchor),
        rotation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cgmath::{Deg, One, Rotation3, vec3};

    #[test]
    fn pump_travel_is_independent_of_steering_and_mirroring() {
        for mirror in [1.0, -1.0] {
            let closed = vec3(-0.35, -0.03, mirror * 0.01);
            let travel = vec3(0.13, 0.0, 0.0);
            for fraction in [0.0, 0.3, 0.7, 1.0] {
                for yaw in [-70.0, 0.0, 70.0] {
                    let hands = Quaternion::from_angle_y(Deg(yaw))
                        .rotate_vector(closed + travel * fraction);
                    let actual =
                        pump_fraction_from_separation(closed, travel, hands.magnitude()).unwrap();
                    assert!((actual - fraction).abs() < 1e-5);
                }
            }
        }
        assert!(
            pump_fraction_from_separation(vec3(0.1, 0.0, 0.0), vec3(-0.2, 0.0, 0.0), 0.05)
                .is_none(),
            "a rail passing the primary hand is ambiguous"
        );
    }

    #[test]
    fn shipped_support_json_is_unchanged_and_a_bone_pose_loads() {
        // A Windows checkout may have CRLF line endings.
        let shipped = include_str!("../../assets/vr-support-grips.json").replace("\r\n", "\n");
        let profiles: std::collections::BTreeMap<String, SupportProfile> =
            serde_json::from_str(&shipped).unwrap();
        let mut text = serde_json::to_string_pretty(&profiles).unwrap();
        text.push('\n');
        assert_eq!(text, shipped, "curl profiles keep their JSON");
        let mut value = serde_json::json!({
            "palm_anchor": [-0.5, -0.08, 0.0], "rotation_degrees": [0.0, -35.0, 95.0],
            "grab_radius": 0.07, "release_distance": 0.6, "max_swing_degrees": 150.0
        });
        let bones =
            serde_json::to_value(crate::vr_grip::FingerPose::curls([0.4; 5]).to_bones()).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .extend(bones.as_object().unwrap().clone());
        let profile: SupportProfile =
            serde_json::from_value(value.clone()).expect("a captured bone pose loads");
        assert!(profile.is_valid());
        let written = serde_json::to_value(&profile).unwrap();
        assert_eq!(
            written.as_object().unwrap().keys().collect::<Vec<_>>(),
            value.as_object().unwrap().keys().collect::<Vec<_>>()
        );
        assert_eq!(
            serde_json::from_value::<SupportProfile>(written).unwrap(),
            profile
        );
    }

    #[test]
    fn support_region_projects_in_scaled_rotated_and_mirrored_model_frames() {
        let mut profile: SupportProfile = serde_json::from_value(serde_json::json!({
            "palm_anchor": [0.0,0.2,0.0], "curls":[0.5,0.5,0.5,0.5,0.5],
            "grab_radius":0.07,"release_distance":0.12,"max_swing_degrees":75.0
        }))
        .unwrap();
        profile.region = Some(SupportRegion {
            start: [0.1, 0.2, 0.1],
            end: [0.1, 0.6, 0.1],
        });
        let model = GripPose {
            position: vec3(2.0, 3.0, 4.0),
            rotation: Quaternion::from_angle_z(Deg(47.0)),
        };
        for hand in [crate::Handedness::Left, crate::Handedness::Right] {
            let mirror = Matrix4::from_translation(vec3(0.0, 0.0, 0.15))
                * crate::Handedness::Left.gun_mirror();
            let [a, b] = profile.region_in_frame(hand, mirror).map(|p| p * 0.55);
            for t in [-0.5_f32, 0.0, 0.3, 1.0, 1.5] {
                let palm = model.point(a + (b - a) * t + vec3(0.02, 0.0, 0.0));
                let anchor = profile.closest_anchor(hand, mirror, 0.55, model, palm);
                assert!((anchor - (a + (b - a) * t.clamp(0.0, 1.0))).magnitude() < 1e-5);
            }
        }
        profile.region.as_mut().unwrap().end = profile.region.as_ref().unwrap().start;
        assert!(profile.is_valid(), "zero-length region behaves as a socket");
        let expected = Vector3::from(profile.region.as_ref().unwrap().start);
        assert_eq!(
            profile.closest_anchor(
                crate::Handedness::Right,
                Matrix4::one(),
                1.0,
                model,
                model.position
            ),
            expected
        );
        let restored: SupportProfile =
            serde_json::from_str(&serde_json::to_string(&profile).unwrap()).unwrap();
        assert_eq!(restored, profile);
        profile.region.as_mut().unwrap().start[0] = f32::NAN;
        assert!(!profile.is_valid());
    }

    #[test]
    fn rotated_support_pose_preserves_the_mirrored_palm_in_runtime_and_editor() {
        let profile = SupportProfile {
            palm_anchor: [-0.09, 0.354, 0.02],
            region: None,
            motion: None,
            rotation_degrees: [20.0, 15.0, -30.0],
            fingers: FingerPose::curls([0.4; 5]),
            grab_radius: 0.07,
            release_distance: 0.12,
            max_swing_degrees: 75.0,
        };
        let grip = crate::vr_grip::ResolvedGrip {
            item_scale: 0.7,
            pose_family: "cylindrical".into(),
            offset: vec3(-0.05, -0.1, 0.02),
            rotation: Quaternion::from_angle_x(Deg(20.0)),
            hand_rotation: Quaternion::new(1.0, 0.0, 0.0, 0.0),
            fingers: crate::vr_grip::FingerPose::curls([0.4; 5]),
            contacts: [None; 5],
            anchor: [0.0; 3],
            score: 0.0,
        };
        let model = GripPose {
            position: vec3(2.0, 3.0, 4.0),
            rotation: Quaternion::from_angle_y(Deg(35.0)),
        };
        for primary in [crate::Handedness::Left, crate::Handedness::Right] {
            let rig = crate::vr_grip::GripKinematics {
                fingers: std::array::from_fn(|_| Vec::new()),
                palm: vec3(0.01, -0.001, -0.079),
                normal: Vector3::unit_x(),
            };
            let pose = profile.glove_pose(
                primary,
                model,
                &grip,
                &rig,
                profile.anchor_in_frame(primary, crate::Handedness::Left.mirror())
                    * grip.item_scale,
            );
            let expected =
                model.point(primary.mirror_point(vec3(-0.09, 0.354, 0.02)) * grip.item_scale);
            assert!((pose.point(rig.palm) - expected).magnitude() < 1e-5);
            assert!((pose.rotation.magnitude() - 1.0).abs() < 1e-5);
            let sign = if primary == crate::Handedness::Left {
                -1.0
            } else {
                1.0
            };
            let editor_rotation = Quaternion::from(cgmath::Euler::new(
                Deg(20.0),
                Deg(15.0 * sign),
                Deg(-30.0 * sign),
            ));
            let expected_rotation = model.rotation * grip.rotation.conjugate() * editor_rotation;
            for axis in [Vector3::unit_x(), Vector3::unit_y(), Vector3::unit_z()] {
                assert!((pose.rotation * axis - expected_rotation * axis).magnitude() < 1e-5);
            }
            assert!(pose.is_tracked());
        }
    }

    #[test]
    fn a_saved_support_pose_overrides_only_what_it_captured() {
        let shipped: std::collections::HashMap<String, SupportProfile> =
            serde_json::from_str(include_str!("../../assets/vr-support-grips.json")).unwrap();
        let mut profiles = shipped.clone();
        let pose = SupportPose {
            palm_anchor: [-0.5, -0.07, 0.01],
            rotation_degrees: [5.0, -30.0, 90.0],
            fingers: FingerPose::curls([0.3; 5]).to_bones(),
        };
        let mut invalid = pose.clone();
        invalid.palm_anchor[0] = f32::NAN;
        let overrides = [
            ("sg_h".to_owned(), pose.clone()),
            ("al_h".to_owned(), invalid),
            ("no_such_model".to_owned(), pose.clone()),
        ]
        .into_iter()
        .collect();
        apply_overrides(&mut profiles, &overrides);
        let sg = &profiles["sg_h"];
        assert_eq!(
            (sg.palm_anchor, sg.rotation_degrees, &sg.fingers),
            (pose.palm_anchor, pose.rotation_degrees, &pose.fingers)
        );
        // Region, motion and radii stay authored.
        assert_eq!(sg.motion, shipped["sg_h"].motion);
        assert_eq!(sg.grab_radius, shipped["sg_h"].grab_radius);
        assert_eq!(sg.release_distance, shipped["sg_h"].release_distance);
        assert_eq!(
            profiles["al_h"], shipped["al_h"],
            "an invalid pose is ignored"
        );
        assert!(!profiles.contains_key("no_such_model"));
        // A sliding grip holds the palm on its region in play, so a captured
        // palm off it lands on the region's nearest point.
        let fusion = shipped["fsn_h"].with_pose(&pose);
        let region = shipped["fsn_h"].region.as_ref().unwrap();
        assert_eq!(fusion.palm_anchor, region.start);
        assert_eq!(fusion.region, shipped["fsn_h"].region);
    }

    #[test]
    fn a_captured_support_pose_redraws_the_glove_where_it_was_captured() {
        let profile = SupportProfile {
            palm_anchor: [0.0; 3],
            region: None,
            motion: None,
            rotation_degrees: [0.0; 3],
            fingers: FingerPose::curls([0.4; 5]),
            grab_radius: 0.07,
            release_distance: 0.6,
            max_swing_degrees: 150.0,
        };
        let grip = crate::vr_grip::ResolvedGrip {
            item_scale: 0.6,
            pose_family: "cylindrical".into(),
            offset: vec3(-0.05, -0.1, 0.02),
            rotation: Quaternion::from_angle_x(Deg(20.0)),
            hand_rotation: Quaternion::new(1.0, 0.0, 0.0, 0.0),
            fingers: FingerPose::curls([0.4; 5]),
            contacts: [None; 5],
            anchor: [0.0; 3],
            score: 0.0,
        };
        let rig = crate::vr_grip::GripKinematics {
            fingers: std::array::from_fn(|_| Vec::new()),
            palm: vec3(0.01, -0.001, -0.079),
            normal: Vector3::unit_x(),
        };
        // The item where the frozen primary hand holds it, and the support
        // glove somewhere along it, turned.
        let hand = GripPose {
            position: vec3(2.0, 3.0, 4.0),
            rotation: Quaternion::from_angle_y(Deg(35.0)),
        };
        let model = GripPose {
            position: hand.point(grip.offset),
            rotation: hand.rotation * grip.rotation,
        };
        let glove = GripPose {
            position: model.point(vec3(-0.3, -0.05, 0.02)),
            rotation: hand.rotation
                * Quaternion::from(Euler::new(Deg(10.0), Deg(-40.0), Deg(95.0))),
        };
        let mirror =
            Matrix4::from_translation(vec3(0.0, 0.0, 0.15)) * crate::Handedness::Left.gun_mirror();
        let bones = FingerPose::curls([0.7; 5]).to_bones();
        for primary in [crate::Handedness::Left, crate::Handedness::Right] {
            let pose = SupportProfile::captured_pose(
                primary,
                model,
                &grip,
                &rig,
                mirror,
                glove,
                bones.clone(),
            )
            .unwrap();
            let captured = profile.with_pose(&pose);
            assert!(captured.is_valid());
            assert_eq!(captured.fingers, bones);
            assert_eq!(captured.grab_radius, profile.grab_radius);
            let redrawn = captured.glove_pose(
                primary,
                model,
                &grip,
                &rig,
                captured.anchor_in_frame(primary, mirror) * grip.item_scale,
            );
            assert!(
                (redrawn.position - glove.position).magnitude() < 1e-4,
                "{primary:?}"
            );
            for axis in [Vector3::unit_x(), Vector3::unit_y(), Vector3::unit_z()] {
                assert!((redrawn.rotation * axis - glove.rotation * axis).magnitude() < 1e-4);
            }
        }
    }

    #[test]
    fn primary_twist_survives_and_invalid_profiles_do_not_opt_in() {
        let a = vec3(0.0, 0.0, 0.0);
        let b = vec3(0.0, 0.2, 0.0);
        let q = Quaternion::from_angle_y(Deg(73.0));
        let pose = solve_two_hand_pose(a, b, q, a, b, Quaternion::one());
        assert!(
            (pose.rotation.rotate_vector(Vector3::unit_x()) - q.rotate_vector(Vector3::unit_x()))
                .magnitude()
                < 1e-5
        );
        let mut profile = SupportProfile {
            palm_anchor: [0.02, 0.2, 0.0],
            region: None,
            motion: None,
            rotation_degrees: [0.0; 3],
            fingers: FingerPose::curls([0.5; 5]),
            grab_radius: 0.07,
            release_distance: 0.12,
            max_swing_degrees: 75.0,
        };
        assert!(profile.is_valid());
        assert!(profile.allows_swing(Vector3::unit_y(), Vector3::unit_y()));
        assert!(!profile.allows_swing(Vector3::unit_y(), Vector3::unit_x()));
        assert_eq!(
            profile
                .anchor_in_frame(crate::Handedness::Left, crate::Handedness::Left.mirror())
                .x,
            -profile
                .anchor_in_frame(crate::Handedness::Right, crate::Handedness::Left.mirror())
                .x
        );
        profile.release_distance = 0.02;
        assert!(!profile.is_valid());
        profile.release_distance = 0.6;
        profile.max_swing_degrees = 150.0;
        assert!(
            profile.is_valid(),
            "manual pump retention allows broad hand motion"
        );
        assert!(profile.allows_swing(Vector3::unit_y(), Vector3::unit_x()));
        assert!(!profile.allows_swing(Vector3::unit_y(), -Vector3::unit_y()));
        profile.release_distance = 1.01;
        assert!(!profile.is_valid());
        profile.release_distance = 0.6;
        profile.max_swing_degrees = 181.0;
        assert!(!profile.is_valid());
        profile.max_swing_degrees = 150.0;
        profile.fingers = FingerPose::Curls {
            curls: [-0.5, 0.5, 0.5, 0.5, 0.5],
            trigger_curls: Some([-1.0, 0.5, 0.5, 0.5, 0.5]),
        };
        assert!(
            profile.is_valid(),
            "support thumbs can extend past the open pose too"
        );
        profile.fingers.rest_curls_mut().unwrap()[0] = f32::NAN;
        assert!(!profile.is_valid());
    }

    #[test]
    fn off_axis_anchors_preserve_primary_and_align_without_stretching() {
        let a = vec3(0.04, 0.1, -0.06);
        let b = vec3(-0.03, 0.35, -0.02);
        let p = vec3(2.0, 3.0, 4.0);
        let target = vec3(0.5, 0.3, -0.2);
        let q = Quaternion::from_angle_z(Deg(27.0));
        let pose = solve_two_hand_pose(p, p + target, q, a, b, q);
        assert!((pose.point(a) - p).magnitude() < 1e-5);
        assert!(((pose.point(b) - p).normalize() - target.normalize()).magnitude() < 1e-5);
        assert!(((pose.point(b) - p).magnitude() - (b - a).magnitude()).abs() < 1e-5);
        assert!((pose.rotation.magnitude() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn antiparallel_and_coincident_hands_are_finite_and_stable() {
        let a = Vector3::new(0.03, 0.02, -0.01);
        let b = a + Vector3::unit_y() * 0.2;
        let q = Quaternion::from_angle_y(Deg(41.0));
        let p = Vector3::new(1.0, 2.0, 3.0);
        let pose = solve_two_hand_pose(p, p - Vector3::unit_y(), q, a, b, q);
        assert!(pose.is_tracked());
        assert!((pose.point(a) - p).magnitude() < 1e-5);
        assert!(((pose.point(b) - p).normalize() + Vector3::unit_y()).magnitude() < 1e-5);
        let still = solve_two_hand_pose(p, p, q, a, b, pose.rotation);
        assert_eq!(still.rotation, pose.rotation);
        assert!((still.point(a) - p).magnitude() < 1e-5);
        assert!(
            !GripPose {
                position: p,
                rotation: Quaternion::new(0.0, 0.0, 0.0, 0.0)
            }
            .is_tracked()
        );
        assert!(
            GripPose {
                position: p,
                rotation: Quaternion::one()
            }
            .is_tracked()
        );
    }
}
