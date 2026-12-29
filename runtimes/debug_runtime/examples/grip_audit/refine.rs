//! Cleans up a good pose without redoing it: small moves of the hand and
//! fingers that hide clipping and close gaps, each paid for by how far it
//! strays from the pose it was given.

use cgmath::{Deg, Euler, InnerSpace, Quaternion, Rotation, Vector3, Zero, vec3};
use shock2vr::{
    Handedness,
    vr_grip::{FingerPose, GripSurface, MIN_THUMB_CURL, ResolvedGrip},
};

use crate::{Skin, mm};

/// How far skin sinks in before it shows, mm. The palm's is hidden by the hand.
const FINGER_GIVE: f32 = 2.0;
const PALM_GIVE: f32 = 6.0;
/// One of these off the given pose costs as much as 1 mm of clipping.
const SHIFT: f32 = 4.0;
const TURN: f32 = 4.0;
const CURL: f32 = 0.08;
/// Fingers that bend apart look broken, so that costs more than curling together.
const APART: f32 = 0.05;

/// A deterministic generator: the same pose always refines to the same one.
struct Rng(u64);
impl Rng {
    /// In -1..1, denser near 0.
    fn next(&mut self) -> f32 {
        let mut unit = || {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 40) as f32 / (1u64 << 24) as f32
        };
        unit() + unit() - 1.0
    }
}

/// A move off the given pose.
#[derive(Clone, Copy)]
struct Move {
    /// The hand on the item, mm.
    shift: Vector3<f32>,
    /// The wrist, degrees.
    turn: Vector3<f32>,
    curls: [f32; 5],
    /// The pulled index's, on its own.
    pull: f32,
}

/// `curls` moved by `by`, within what a finger can do (`valid_finger_curls`).
fn bent(curls: [f32; 5], by: [f32; 5]) -> [f32; 5] {
    std::array::from_fn(|i| {
        let open = if i == 0 { MIN_THUMB_CURL } else { 0.0 };
        (curls[i] + by[i]).clamp(open, 1.0)
    })
}

pub struct Refiner<'a> {
    pub surface: &'a GripSurface,
    pub hand: Handedness,
    pub gun: bool,
    /// The palm's centre in the glove's frame.
    pub palm: Vector3<f32>,
}

impl Refiner<'_> {
    fn apply(&self, seed: &ResolvedGrip, at: &Move) -> ResolvedGrip {
        let turn: Quaternion<f32> =
            Euler::new(Deg(at.turn.x), Deg(at.turn.y), Deg(at.turn.z)).into();
        let back = turn.conjugate();
        let mut grip = seed.clone();
        // Turn about the palm: about the controller, a turn is mostly a shift.
        grip.offset = self.palm + back.rotate_vector(seed.offset - self.palm) + at.shift / mm(1.0);
        grip.rotation = back * seed.rotation;
        // A gun's barrel stays on the controller's aim: the glove turns.
        if self.gun {
            grip.hand_rotation = seed.hand_rotation * turn;
        }
        if let FingerPose::Curls {
            curls,
            trigger_curls,
        } = &mut grip.fingers
        {
            if let Some(pulled) = trigger_curls {
                // The pulled index stays further in than the waiting one.
                let travel = (pulled[1] - curls[1]).min(0.08);
                let index = (pulled[1] + at.pull).max(curls[1] + at.curls[1] + travel);
                *pulled = bent(*pulled, at.curls);
                pulled[1] = index.clamp(0.0, 1.0);
            }
            *curls = bent(*curls, at.curls);
        }
        grip
    }

    /// Clipping and gaps, mm.
    fn fit(&self, skin: &mut Skin, grip: &ResolvedGrip) -> f32 {
        let mut cost = 0.0;
        let pulled = grip.fingers.has_trigger_pose();
        for (trigger, regions) in [(0.0, 0..6), (1.0, 1..2)] {
            if trigger > 0.0 && !pulled {
                continue;
            }
            let posed = skin.posed(&grip.fingers.at(trigger), self.hand);
            for region in regions {
                let give = if region == 5 { PALM_GIVE } else { FINGER_GIVE };
                let mut nearest = f32::INFINITY;
                let (mut sunk, mut count) = (0.0, 0);
                for (point, _) in posed.iter().filter(|(_, r)| *r == region).step_by(3) {
                    let gap = mm(self.surface.signed_distance(grip, *point));
                    nearest = nearest.min(gap);
                    sunk += (-gap - give).max(0.0).powi(2);
                    count += 1;
                }
                cost += 3.0 * (sunk / count.max(1) as f32).sqrt();
                cost += 0.4 * (-nearest - give).max(0.0);
                // An index waiting beside its trigger touches nothing.
                if region != 1 {
                    cost += 0.8 * (nearest - 0.5).clamp(0.0, 20.0);
                }
            }
        }
        cost
    }

    fn cost(&self, skin: &mut Skin, seed: &ResolvedGrip, at: &Move) -> f32 {
        let [_, _, middle, ring, pinky] = at.curls;
        let stray = (at.shift / SHIFT).magnitude2()
            + (at.turn / TURN).magnitude2()
            + at.curls.iter().map(|c| (c / CURL).powi(2)).sum::<f32>()
            + (at.pull / CURL).powi(2)
            + [middle - ring, ring - pinky]
                .iter()
                .map(|d| (d / APART).powi(2))
                .sum::<f32>();
        self.fit(skin, &self.apply(seed, at)) + stray
    }

    /// The refined grip, and its fit before and after, mm.
    pub fn run(
        &self,
        skin: &mut Skin,
        seed: &ResolvedGrip,
        evals: usize,
    ) -> (ResolvedGrip, f32, f32) {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let mut best = Move {
            shift: Vector3::zero(),
            turn: Vector3::zero(),
            curls: [0.0; 5],
            pull: 0.0,
        };
        let before = self.cost(skin, seed, &best);
        let mut cost = before;
        let mut reach = 1.0_f32;
        for _ in 0..evals {
            let mut noise = || vec3(rng.next(), rng.next(), rng.next());
            let mut next = best;
            next.shift += noise() * 6.0 * reach;
            next.turn += noise() * 7.0 * reach;
            for curl in &mut next.curls {
                *curl += rng.next() * 0.12 * reach;
            }
            next.pull += rng.next() * 0.1 * reach;
            let tried = self.cost(skin, seed, &next);
            // Wider after a success, narrower after a miss.
            if tried < cost {
                (best, cost) = (next, tried);
                reach = (reach * 1.5).min(1.0);
            } else {
                reach = (reach * 0.97).max(0.05);
            }
        }
        let grip = self.apply(seed, &best);
        let after = self.fit(skin, &grip);
        (grip, before, after)
    }
}
