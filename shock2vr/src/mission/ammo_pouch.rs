//! A shared belt pouch serves stocked compatible ammo for the opposite hand's gun.
use super::{body_inventory::BodyPose, reload::PouchClip};
use crate::{input_context::InputContext, vr_support::GripPose};
use cgmath::{InnerSpace, Quaternion, Rotation, Vector3, vec3};
use shipyard::EntityId;

pub(super) fn radius() -> f32 {
    0.10 / crate::world_scale::meters_per_world_unit()
}
// The new belt includes its pouch; target its interior behind the front face.
const POUCH_OFFSET: f32 = -0.025;

pub(super) fn center_for(body: BodyPose) -> Vector3<f32> {
    body.front(
        crate::dev_params::get(crate::dev_params::VR_BELT_DROP),
        crate::dev_params::get(crate::dev_params::VR_BELT_DISTANCE) + POUCH_OFFSET,
    )
}

/// Where a badge floats relative to the point it stands for (m).
const BADGE_LIFT: f32 = 0.10;
const BADGE_FORWARD: f32 = 0.04;

/// Fan arc (m, degrees clockwise from straight ahead): far enough forward to
/// clear the chest mounts, and turned slightly right to clear the belt card.
const FAN_RADIUS: f32 = 0.16;
const FAN_MIDDLE: f32 = 7.0;
const FAN_STEP: f32 = 30.0;
/// A neighbour must be this much closer (m) to take the highlight.
const FAN_HYSTERESIS: f32 = 0.015;
/// How close a palm must be to a fanned badge outside the pouch's own reach (m).
/// Small, so the space ahead stays free for a supporting hand.
const FAN_REACH: f32 = 0.08;

fn world_units(meters: f32) -> f32 {
    meters / crate::world_scale::meters_per_world_unit()
}

/// Where a fan of `count` draws offer `slot`, which is what a hand aims for:
/// the default offer stays over the pouch and the others arc in front of it.
fn badge_center(body: BodyPose, slot: usize, count: usize) -> Vector3<f32> {
    let ahead = |degrees: f32, meters: f32| {
        let angle = body.yaw + degrees.to_radians();
        vec3(angle.sin(), 0.0, -angle.cos()) * world_units(meters)
    };
    let resting =
        center_for(body) + ahead(0.0, BADGE_FORWARD) + vec3(0.0, world_units(BADGE_LIFT), 0.0);
    if slot == 0 {
        return resting;
    }
    let from_middle = slot as f32 - count as f32 / 2.0;
    resting + ahead(FAN_MIDDLE + FAN_STEP * from_middle, FAN_RADIUS)
}

/// Distance to the nearest badge of an open fan; a single type opens none.
fn fan_distance(body: BodyPose, count: usize, hand: Vector3<f32>) -> f32 {
    (0..count)
        .filter(|_| count > 1)
        .map(|slot| (hand - badge_center(body, slot, count)).magnitude())
        .fold(f32::INFINITY, f32::min)
}

/// Whether a palm is within reach of the pouch or of its open fan.
pub(super) fn reaches(body: BodyPose, count: usize, hand: Vector3<f32>) -> bool {
    (hand - center_for(body)).magnitude() <= radius() + super::body_inventory::hand_radius()
        || fan_distance(body, count, hand) <= world_units(FAN_REACH)
}

/// Distance to the pouch or the nearest badge of its open fan, for a neighbour
/// deciding who a squeeze belongs to.
pub(super) fn nearest_distance(body: BodyPose, count: usize, hand: Vector3<f32>) -> f32 {
    (hand - center_for(body))
        .magnitude()
        .min(fan_distance(body, count, hand))
}

/// The fan slot a hand means, keeping `current` until another is clearly
/// nearer. Height is ignored: a hand may reach for the badge or beneath it.
fn fan_choice(body: BodyPose, count: usize, current: usize, hand: Vector3<f32>) -> usize {
    let distance = |slot: usize| {
        let delta = hand - badge_center(body, slot, count);
        delta.x.hypot(delta.z)
    };
    let current = if current < count { current } else { 0 };
    (0..count)
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
        .filter(|slot| distance(*slot) + world_units(FAN_HYSTERESIS) < distance(current))
        .unwrap_or(current)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Action {
    Withdraw {
        weapon: EntityId,
        projectile: Option<i32>,
    },
    Return {
        entity: EntityId,
    },
    Empty,
}

pub(super) struct AmmoPouch {
    pub enabled: bool,
    pub center: Option<Vector3<f32>>,
    pub near: [bool; 2],
    pub blocks_grab: [bool; 2],
    /// Per free hand: every type it could draw, default first.
    pub offers: [Vec<PouchClip>; 2],
    /// Per hand: the offer a squeeze would draw.
    pub choice: [usize; 2],
    /// Per hand: how many badges its open fan holds; 0 while closed. Outlives a
    /// draw, so letting go of the clip where it was taken returns it.
    pub open: [usize; 2],
    body: Option<BodyPose>,
    pub refused: [bool; 2],
    pub incompatible: [bool; 2],
    pub refusal_flash: f32,
    /// Per hand: a shoulder or chest zone already owns it.
    pub shoulder_priority: [bool; 2],
    consumed: [bool; 2],
    pressed: [bool; 2],
    pressed_item: [Option<EntityId>; 2],
}

impl Default for AmmoPouch {
    fn default() -> Self {
        Self {
            enabled: false,
            center: None,
            near: [false; 2],
            blocks_grab: [false; 2],
            offers: Default::default(),
            choice: [0; 2],
            open: [0; 2],
            body: None,
            refused: [false; 2],
            incompatible: [false; 2],
            refusal_flash: 0.0,
            shoulder_priority: [false; 2],
            consumed: [false; 2],
            pressed: [true; 2],
            pressed_item: [None; 2],
        }
    }
}

impl AmmoPouch {
    pub fn update(
        &mut self,
        input: &InputContext,
        body: Option<BodyPose>,
        held: [Option<EntityId>; 2],
        available: [bool; 2],
        weapons: [Option<EntityId>; 2],
        ammo: [bool; 2],
        offers: [Vec<PouchClip>; 2],
        enabled: bool,
    ) -> [Option<Action>; 2] {
        self.enabled = enabled && body.is_some();
        self.center = body.map(center_for);
        self.body = body;
        self.offers = offers;
        self.near = [false; 2];
        self.blocks_grab = [false; 2];
        let active_center = self.center.filter(|_| enabled);
        let mut actions = [None; 2];
        for (i, hand) in [&input.left_hand, &input.right_hand]
            .into_iter()
            .enumerate()
        {
            let tracked = GripPose {
                position: hand.position,
                rotation: hand.rotation,
            }
            .is_tracked()
                && hand.squeeze_value.is_finite()
                && input.pose_tracking.is_none_or(|p| p.hands[i]);
            let pressed = hand.squeeze_value >= 0.5;
            let at_pouch = tracked
                // An empty hand ignores the pouch unless the other hand has a gun.
                && (held[i].is_some() || weapons[i].is_some())
                && active_center.is_some()
                && body.is_some_and(|body| reaches(body, self.open[i], hand.position));
            self.near[i] = at_pouch && !self.shoulder_priority[i];
            // The fan keeps its layout until the hand leaves, so holding a clip
            // or brushing a chest mount does not move the badges.
            if !at_pouch {
                self.open[i] = 0;
                self.choice[i] = 0;
            } else if let Some(body) = body.filter(|_| self.near[i] && held[i].is_none()) {
                self.open[i] = self.offers[i].len();
                self.choice[i] = fan_choice(body, self.open[i], self.choice[i], hand.position);
            }
            self.incompatible[i] = self.near[i] && held[i].is_some() && !ammo[i];
            if tracked && !pressed {
                self.consumed[i] = false;
            }
            let can_draw =
                self.near[i] && held[i].is_none() && available[i] && weapons[i].is_some();
            // Proximity prepares a clip; only a squeeze owns the interaction.
            // Leave an unsqueezed hand's independent world trigger available.
            self.blocks_grab[i] = held[i].is_none() && ((can_draw && pressed) || self.consumed[i]);
            if self.near[i] {
                if ammo[i] && !pressed && self.pressed_item[i] == held[i] {
                    if let Some(entity) = held[i] {
                        actions[i] = Some(Action::Return { entity });
                    }
                } else if can_draw && pressed && !self.pressed[i] {
                    self.consumed[i] = true;
                    actions[i] = Some(match self.chosen(i) {
                        Some(offer) => Action::Withdraw {
                            weapon: weapons[i].unwrap(),
                            projectile: offer.projectile,
                        },
                        None => Action::Empty,
                    });
                }
            }
            self.pressed[i] = active_center.is_none() || !tracked || pressed;
            self.pressed_item[i] = if active_center.is_some() && tracked && pressed {
                held[i]
            } else {
                None
            };
        }
        actions
    }

    /// The offer hand `i` would draw.
    pub fn chosen(&self, i: usize) -> Option<PouchClip> {
        self.offers[i].get(self.choice[i]).copied()
    }

    /// The hand holding the fan open: free, at the pouch, with a choice to make.
    pub fn fan_hand(&self) -> Option<usize> {
        (0..2).find(|i| self.near[*i] && self.offers[*i].len() > 1)
    }

    /// Per hand: on a fanned badge other than the pouch's own.
    pub fn on_outer_badge(&self) -> [bool; 2] {
        std::array::from_fn(|i| self.near[i] && self.choice[i] != 0)
    }

    /// World centre of the pouch's own badge.
    pub fn resting_badge(
        &self,
        position: Vector3<f32>,
        rotation: Quaternion<f32>,
    ) -> Option<Vector3<f32>> {
        self.body
            .map(|body| position + rotation.rotate_vector(badge_center(body, 0, 1)))
    }

    /// The open fan's badges as (offer, world centre, highlighted).
    pub fn fan(
        &self,
        position: Vector3<f32>,
        rotation: Quaternion<f32>,
    ) -> Vec<(PouchClip, Vector3<f32>, bool)> {
        let (Some(hand), Some(body)) = (self.fan_hand(), self.body) else {
            return vec![];
        };
        self.offers[hand]
            .iter()
            .enumerate()
            .map(|(slot, offer)| {
                let center =
                    position + rotation.rotate_vector(badge_center(body, slot, self.open[hand]));
                (*offer, center, slot == self.choice[hand])
            })
            .collect()
    }

    pub fn world_center(
        &self,
        position: Vector3<f32>,
        rotation: Quaternion<f32>,
    ) -> Option<Vector3<f32>> {
        self.center
            .map(|center| position + rotation.rotate_vector(center))
    }

    pub fn diagnostics(
        &self,
        position: Vector3<f32>,
        rotation: Quaternion<f32>,
    ) -> serde_json::Value {
        serde_json::json!({
            "center": self.world_center(position, rotation).map(|p| [p.x,p.y,p.z]),
            "radius": radius(), "near": self.near, "refused": self.refused,
            "refusal_flash": self.refusal_flash, "incompatible": self.incompatible,
            "fan": self.fan(position, rotation).iter().map(|(offer, badge, chosen)| serde_json::json!({
                "reserve": offer.reserve.inner() as i32, "badge": [badge.x, badge.y, badge.z], "chosen": chosen,
            })).collect::<Vec<_>>(),
            "offers": std::array::from_fn::<_, 2, _>(|i| self.chosen(i).map(|o| serde_json::json!({
                "reserve": o.reserve.inner() as i32, "template": o.template, "rounds": o.rounds, "stock": o.stock
            })))
        })
    }

    pub fn render_zone(
        &self,
        position: Vector3<f32>,
        rotation: Quaternion<f32>,
    ) -> Vec<engine::scene::SceneObject> {
        let Some(center) = self.world_center(position, rotation) else {
            return vec![];
        };
        let color = super::body_gear_feedback::badge_color(
            self.near.iter().any(|near| *near),
            self.incompatible.iter().any(|bad| *bad),
            self.refusal_flash > 0.0,
        );
        let mut objects = vec![dark::hit_box::draw_debug_wire_sphere(
            center,
            radius(),
            color.truncate(),
        )];
        crate::util::tag_render_source(&mut objects, crate::util::render_source::PLAYER_HANDS);
        objects
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shipyard::World;

    #[test]
    fn empty_hands_ignore_pouch_without_a_gun() {
        let mut input = InputContext::default();
        let body = BodyPose {
            head: input.head.position,
            yaw: 0.0,
        };
        input.left_hand.position = center_for(body);
        input.right_hand.position = center_for(body);
        let mut pouch = AmmoPouch::default();
        for squeeze in [0.0, 1.0, 1.0, 0.0] {
            input.left_hand.squeeze_value = squeeze;
            input.right_hand.squeeze_value = squeeze;
            assert_eq!(
                pouch.update(
                    &input,
                    Some(body),
                    [None; 2],
                    [true; 2],
                    [None; 2],
                    [false; 2],
                    Default::default(),
                    true,
                ),
                [None; 2]
            );
            assert_eq!(pouch.blocks_grab, [false; 2]);
            assert_eq!(
                pouch.near, [false; 2],
                "inactive pouch cannot freeze belt heading"
            );
        }
        // A held non-ammo item still sees the pouch, so it can flag the refusal.
        let mug = World::new().add_entity(());
        pouch.update(
            &input,
            Some(body),
            [Some(mug), None],
            [true; 2],
            [None; 2],
            [false; 2],
            Default::default(),
            true,
        );
        assert_eq!(pouch.incompatible, [true, false]);
    }

    #[test]
    fn draw_requires_fresh_squeeze_tracking_free_hand_and_other_gun() {
        let mut world = World::new();
        let gun = world.add_entity(());
        let reserve = world.add_entity(());
        let offer = PouchClip {
            projectile: Some(-362),
            reserve,
            template: -31,
            rounds: 12,
            stock: 24,
        };
        let mut input = InputContext::default();
        let body = BodyPose {
            head: input.head.position,
            yaw: 0.0,
        };
        input.left_hand.position = center_for(body);
        let mut pouch = AmmoPouch::default();
        let update = |pouch: &mut AmmoPouch, input: &InputContext, available: bool, enabled| {
            pouch.update(
                input,
                Some(body),
                [None, Some(gun)],
                [available, false],
                [Some(gun), None],
                [false; 2],
                [vec![offer], vec![]],
                enabled,
            )[0]
        };
        assert_eq!(update(&mut pouch, &input, true, true), None);
        input.left_hand.squeeze_value = 1.0;
        assert_eq!(
            update(&mut pouch, &input, true, true),
            Some(Action::Withdraw {
                weapon: gun,
                projectile: Some(-362)
            })
        );
        assert_eq!(update(&mut pouch, &input, true, true), None);
        update(&mut pouch, &input, true, false);
        assert_eq!(update(&mut pouch, &input, true, true), None);
        input.left_hand.squeeze_value = 0.0;
        update(&mut pouch, &input, true, true);
        input.left_hand.squeeze_value = 1.0;
        assert_eq!(update(&mut pouch, &input, false, true), None);
        input.pose_tracking = Some(crate::input_context::PoseTracking {
            head: true,
            hands: [false, true],
        });
        assert_eq!(update(&mut pouch, &input, true, true), None);
        input.pose_tracking = None;
        assert_eq!(update(&mut pouch, &input, true, true), None);
    }

    #[test]
    fn fan_draws_the_type_under_the_hand_and_defaults_at_the_pouch() {
        let mut world = World::new();
        let gun = world.add_entity(());
        let offers: Vec<_> = [-1, -2, -3, -4, -5]
            .map(|projectile| PouchClip {
                projectile: Some(projectile),
                reserve: world.add_entity(()),
                template: projectile,
                rounds: 1,
                stock: 1,
            })
            .into();
        for yaw in [0.0, 1.1] {
            let mut input = InputContext::default();
            let body = BodyPose {
                head: input.head.position,
                yaw,
            };
            for slot in 0..offers.len() {
                let mut pouch = AmmoPouch::default();
                let mut update = |input: &InputContext| {
                    pouch.update(
                        input,
                        Some(body),
                        [None, Some(gun)],
                        [true, false],
                        [Some(gun), None],
                        [false; 2],
                        [offers.clone(), vec![]],
                        true,
                    )[0]
                };
                // Open at the pouch, then reach a little past the drawn badge.
                input.left_hand.squeeze_value = 0.0;
                input.left_hand.position = center_for(body);
                for _ in 0..2 {
                    assert_eq!(update(&input), None);
                }
                let badge = badge_center(body, slot, offers.len());
                let past = badge - center_for(body);
                input.left_hand.position = badge + past.normalize_to(world_units(0.03));
                assert_eq!(update(&input), None);
                input.left_hand.squeeze_value = 1.0;
                assert_eq!(
                    update(&input),
                    Some(Action::Withdraw {
                        weapon: gun,
                        projectile: offers[slot].projectile
                    }),
                    "slot {slot}"
                );
                assert_eq!(
                    pouch
                        .fan(vec3(0.0, 0.0, 0.0), Quaternion::new(1.0, 0.0, 0.0, 0.0))
                        .len(),
                    5
                );
            }
        }
    }

    #[test]
    fn only_an_open_fan_reaches_past_the_pouch() {
        let body = BodyPose {
            head: vec3(0.0, 0.0, 0.0),
            yaw: 0.0,
        };
        let hand = badge_center(body, 4, 5);
        assert!(!reaches(body, 0, hand));
        assert!(reaches(body, 5, hand));
        // A hand supporting a lowered gun is ahead of the belt, not at the fan.
        let supporting = center_for(body) + vec3(0.0, world_units(0.10), -world_units(0.30));
        assert!(!reaches(body, 5, supporting));
        // The pouch's own badge is no closer than the pouch it floats above.
        let over_pouch = badge_center(body, 0, 1);
        assert_eq!(
            nearest_distance(body, 0, over_pouch),
            (over_pouch - center_for(body)).magnitude()
        );
    }

    #[test]
    fn fan_layout_survives_a_chest_mount_taking_the_hand() {
        let mut world = World::new();
        let gun = world.add_entity(());
        let offers: Vec<_> = [-1, -2, -3]
            .map(|projectile| PouchClip {
                projectile: Some(projectile),
                reserve: world.add_entity(()),
                template: projectile,
                rounds: 1,
                stock: 1,
            })
            .into();
        let mut input = InputContext::default();
        let body = BodyPose {
            head: input.head.position,
            yaw: 0.0,
        };
        let mut pouch = AmmoPouch::default();
        let update = |pouch: &mut AmmoPouch, input: &InputContext| {
            pouch.update(
                input,
                Some(body),
                [None, Some(gun)],
                [true, false],
                [Some(gun), None],
                [false; 2],
                [offers.clone(), vec![]],
                true,
            )
        };
        input.left_hand.position = center_for(body);
        update(&mut pouch, &input);
        input.left_hand.position = badge_center(body, 2, 3);
        update(&mut pouch, &input);
        assert_eq!(pouch.on_outer_badge(), [true, false]);
        pouch.shoulder_priority[0] = true;
        update(&mut pouch, &input);
        assert_eq!(
            (pouch.near[0], pouch.open[0], pouch.choice[0]),
            (false, 3, 2)
        );
        assert_eq!(pouch.on_outer_badge(), [false; 2]);
        input.left_hand.position.z -= world_units(0.5);
        update(&mut pouch, &input);
        assert_eq!(
            (pouch.open[0], pouch.choice[0]),
            (0, 0),
            "leaving closes it"
        );
    }

    #[test]
    fn fan_highlight_does_not_flicker_between_neighbours() {
        let body = BodyPose {
            head: vec3(0.0, 0.0, 0.0),
            yaw: 0.0,
        };
        for from in 0..5 {
            for to in 0..5 {
                let hand = badge_center(body, to, 5);
                assert_eq!(fan_choice(body, 5, from, hand), to, "{from} to {to}");
            }
        }
        let middle = (badge_center(body, 1, 5) + badge_center(body, 2, 5)) / 2.0;
        assert_eq!(fan_choice(body, 5, 1, middle), 1);
        assert_eq!(fan_choice(body, 5, 2, middle), 2);
        assert_eq!(fan_choice(body, 1, 2, middle), 0, "stale choice resets");
    }

    #[test]
    fn pouch_reach_leaves_world_trigger_free_until_a_squeeze_claims_it() {
        let mut world = World::new();
        let gun = world.add_entity(());
        let reserve = world.add_entity(());
        let offer = PouchClip {
            projectile: Some(-362),
            reserve,
            template: -31,
            rounds: 12,
            stock: 24,
        };
        for hand in 0..2 {
            let mut input = InputContext::default();
            let body = BodyPose {
                head: input.head.position,
                yaw: 0.0,
            };
            let mut pouch = AmmoPouch::default();
            let mut held = [Some(gun); 2];
            held[hand] = None;
            let update = |pouch: &mut AmmoPouch, input: &InputContext| {
                pouch.update(
                    input,
                    Some(body),
                    held,
                    [true; 2],
                    [Some(gun); 2],
                    [false; 2],
                    [vec![offer], vec![offer]],
                    true,
                )[hand]
            };
            let set_hand = |input: &mut InputContext, squeeze, trigger| {
                let input = if hand == 0 {
                    &mut input.left_hand
                } else {
                    &mut input.right_hand
                };
                input.position = center_for(body);
                input.squeeze_value = squeeze;
                input.trigger_value = trigger;
            };
            for trigger in [0.0, 1.0, 0.0] {
                set_hand(&mut input, 0.0, trigger);
                assert_eq!(update(&mut pouch, &input), None);
                assert!(pouch.near[hand]);
                assert!(
                    !pouch.blocks_grab[hand],
                    "reach cannot consume world trigger"
                );
            }
            set_hand(&mut input, 1.0, 1.0);
            assert_eq!(
                update(&mut pouch, &input),
                Some(Action::Withdraw {
                    weapon: gun,
                    projectile: Some(-362)
                })
            );
            assert!(pouch.blocks_grab[hand], "actual pouch squeeze claims input");
            set_hand(&mut input, 0.0, 0.0);
            assert_eq!(update(&mut pouch, &input), None);
            assert!(!pouch.blocks_grab[hand], "release restores world input");
        }
    }

    #[test]
    fn threshold_release_and_empty_squeeze_do_not_leak() {
        let mut world = World::new();
        let clip = world.add_entity(());
        let mut input = InputContext::default();
        let body = BodyPose {
            head: input.head.position,
            yaw: 0.0,
        };
        input.left_hand.position = center_for(body);
        let mut pouch = AmmoPouch::default();
        for squeeze in [1.0, 0.5] {
            input.left_hand.squeeze_value = squeeze;
            assert_eq!(
                pouch.update(
                    &input,
                    Some(body),
                    [Some(clip), None],
                    [false; 2],
                    [None; 2],
                    [true, false],
                    Default::default(),
                    true
                )[0],
                None
            );
        }
        input.left_hand.squeeze_value = 0.4;
        assert_eq!(
            pouch.update(
                &input,
                Some(body),
                [Some(clip), None],
                [false; 2],
                [None; 2],
                [true, false],
                Default::default(),
                true
            )[0],
            Some(Action::Return { entity: clip })
        );
        input.left_hand.squeeze_value = 1.0;
        assert_eq!(
            pouch.update(
                &input,
                Some(body),
                [None; 2],
                [true; 2],
                [Some(clip), None],
                [false; 2],
                Default::default(),
                true
            )[0],
            Some(Action::Empty)
        );
        input.left_hand.position.x += 5.0;
        pouch.update(
            &input,
            Some(body),
            [None; 2],
            [true; 2],
            [Some(clip), None],
            [false; 2],
            Default::default(),
            true,
        );
        assert!(
            pouch.blocks_grab[0],
            "consumed squeeze stays blocked outside pouch"
        );
        pouch.update(
            &input,
            None,
            [None; 2],
            [true; 2],
            [Some(clip), None],
            [false; 2],
            Default::default(),
            false,
        );
        assert!(
            pouch.blocks_grab[0],
            "disabled mode must keep consumed input masked"
        );
        input.left_hand.squeeze_value = 0.0;
        pouch.update(
            &input,
            Some(body),
            [None; 2],
            [true; 2],
            [Some(clip), None],
            [false; 2],
            Default::default(),
            true,
        );
        assert!(!pouch.blocks_grab[0]);
    }
}
