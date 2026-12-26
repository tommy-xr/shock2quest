import assert from "node:assert/strict";
import { test } from "node:test";
import { GameServer, lookQuat, type Vec3 } from "../src/index.js";
import { setHandWorldPose } from "../src/vr-pose.js";
import { add, aimVrHandAt, quatConjugate, quatRotate, sub } from "./helpers/vr-hand.js";
import { drawPouchAmmo, movePalmTo } from "./helpers/ammo-pouch.js";
import { ammoOf, cycleToWeapon, pullTrigger } from "./helpers/weapon.js";

const enabled = process.env.SHOCK2_E2E === "1";

/** Rounds in the backpack by ammo template. */
async function carriedRounds(game: GameServer): Promise<Record<string, number>> {
  const rounds: Record<string, number> = {};
  for (const item of (await game.player.inventory()).items) {
    if (item.location !== "inventory") continue;
    const detail = await game.entities.detail(item.entity_id);
    const count = detail.properties.find(p => p.name === "StackCount");
    if (count) rounds[String(detail.template_id)] = (rounds[String(detail.template_id)] ?? 0) + Number(count.value);
  }
  return rounds;
}

test("an unsqueezed pouch hand can trigger Rec1's elevator without drawing ammo", {
  skip: !enabled, timeout: 180_000,
}, async () => {
  await using game = await GameServer.launch({ mission: "rec1.mis", debugFlags: ["--vr"] });
  // Stage a fresh mission at the campaign's elevator; interaction itself uses
  // only the production hand trigger, never an injected Frob message.
  await game.player.teleport({ x: -5.4254, y: -3.956, z: -127.7168 });
  await game.step({ frames: 5 });
  const button = (await game.entities.byTemplate(74))[0];
  assert.ok(button);
  for (const hand of ["left", "right"] as const) {
    await game.input.set(`${hand}_hand.position`, [hand === "left" ? -.2 : .2, .3, -.6]);
  }
  await game.input.lookAtWorldPoint(button.position);
  await game.step({ frames: 60 });
  await game.input.set("right_hand.squeeze", 1);
  const gun = await game.player.spawnItem(-17, { hand: "right" });
  const reserve = await game.player.spawnItem(-31);
  await game.step({ frames: 5 });
  let player = (await game.info()).player;
  assert.equal(player.right_hand_entity_id, gun.entity_id);
  const center = player.hand_feedback?.ammo_pouch?.center;
  assert.ok(center);
  const rotation = lookQuat(sub(button.position, center));
  await setHandWorldPose(game, player, "left", center, rotation);
  await game.step({ frames: 3 });
  player = (await game.info()).player;
  const palm = player.hand_feedback?.glove_contacts?.centers[0];
  const pouchCenter = player.hand_feedback?.ammo_pouch?.center;
  assert.ok(palm && pouchCenter);
  await setHandWorldPose(game, player, "left", add(center, sub(pouchCenter, palm)), rotation);
  await game.step({ frames: 3 });
  const ready = (await game.info()).player;
  assert.equal(ready.hand_feedback?.ammo_pouch?.near[0], true);
  assert.equal(ready.hand_feedback?.ammo_pouch?.offers[0]?.reserve, reserve.entity_id);
  assert.equal(ready.hand_feedback?.left.target, button.id);
  assert.equal(ready.hand_feedback?.left.light, "Green");
  assert.equal((await game.ui.state()).active_panel, null);
  await game.input.set("left_hand.trigger", 1);
  await game.step({ frames: 2 });
  assert.equal((await game.ui.state()).active_panel?.entity_id, button.id);
  const pressed = (await game.info()).player;
  assert.equal(pressed.wielded_entity_id, null, "trigger-only frob must not draw ammo");
  assert.equal(pressed.hand_feedback?.ammo_pouch?.offers[0]?.stock,
    ready.hand_feedback?.ammo_pouch?.offers[0]?.stock, "trigger-only frob preserves reserve");
});

test("a full gun offers a spare clip whose B-cycle returns rounds to their stack", {
  skip: !enabled, timeout: 180_000,
}, async () => {
  await using game = await GameServer.launch({ mission: "debug_interactions", debugFlags: ["--vr"] });
  await game.step({ frames: 30 });
  const gun = (await game.entities.list()).entities.find(e => e.template_id === -17)!;
  await aimVrHandAt(game, gun.position, .2, 1, 0, { hand: "left" });
  await game.input.set("left_hand.position", [-.3, 1, -.5]);
  await game.input.set("left_hand.rotation", [0, 0, 0, 1]);
  const standard = await game.player.spawnItem(-1358);
  await game.player.spawnItem(-31);
  await game.player.spawnItem(-31);
  const he = await game.player.spawnItem(-32);
  await game.step({ frames: 5 });
  assert.equal(ammoOf(await game.entities.detail(gun.id)), 12);
  const { offer, entityId: clip } = await drawPouchAmmo(game, "right");
  assert.equal(offer.rounds, 12, "a full gun still offers a full spare clip");
  await game.input.trigger("RightHandUpperButton"); // B on the clip hand.
  await game.step({ frames: 5 });
  assert.equal((await game.info()).player.right_hand_entity_id, he.entity_id);
  assert.equal(ammoOf(await game.entities.detail(gun.id)), 12, "cycling the held clip does not unload the gun");
  const returned = (await game.entities.detail(standard.entity_id)).properties.find(p => p.name === "StackCount");
  assert.equal(Number(returned?.value), 30, "cycling returns the spare rounds to the existing reserve stack");
  assert.ok(!(await game.entities.list()).entities.some(e => e.id === clip), "the returned split clip must merge away");
});

for (const [hand, button] of [["left", "LeftHandUpperButton"], ["right", "RightHandUpperButton"]] as const) {
  test(`${hand} clip with no other type to swap to says so`, { skip: !enabled, timeout: 180_000 }, async () => {
    await using game = await GameServer.launch({ mission: "debug_interactions", debugFlags: ["--vr"] });
    await game.step({ frames: 30 });
    const primary = hand === "left" ? "right" : "left";
    const gun = (await game.entities.list()).entities.find(e => e.template_id === -17)!;
    await aimVrHandAt(game, gun.position, .2, 1, 0, { hand: primary });
    await game.input.set(`${primary}_hand.position`, [primary === "left" ? -.3 : .3, 1, -.5]);
    await game.input.set(`${primary}_hand.rotation`, [0, 0, 0, 1]);
    await game.player.spawnItem(-31);
    await game.step({ frames: 5 });
    const { entityId: clip } = await drawPouchAmmo(game, hand);
    const rounds = await carriedRounds(game);
    const clipRounds = async () => Number((await game.entities.detail(clip)).properties.find(p => p.name === "StackCount")?.value);
    const inClip = await clipRounds();
    assert.ok(inClip > 0);
    const before = Math.max(0, ...(await game.audio.recent()).sounds.map(sound => sound.sequence));
    await game.input.trigger(button);
    await game.step({ frames: 5 });
    const played = (await game.audio.recent()).sounds.filter(sound => sound.sequence > before);
    // `repfail`, the game's refusal chime, resolves to the `noinvrm` sample.
    assert.ok(played.some(sound => sound.sample === "noinvrm"), "the refusal is audible");
    assert.ok((await game.ui.state()).messages.includes("No other compatible ammo in your backpack"));
    const player = (await game.info()).player;
    assert.equal(hand === "left" ? player.wielded_entity_id : player.right_hand_entity_id, clip, "the clip stays in the hand");
    assert.equal(await clipRounds(), inClip, "with its rounds");
    assert.deepEqual(await carriedRounds(game), rounds);
  });
}

for (const [hand, spent] of [["left", 5], ["right", 9]] as const) {
  test(`${hand} pouch top-off consumes the drawn clip without leftovers`, { skip: !enabled, timeout: 180_000 }, async () => {
    await using game = await GameServer.launch({ mission: "debug_interactions", debugFlags: ["--vr"] });
    await game.step({ frames: 30 });
    const primary = hand === "left" ? "right" : "left";
    const gun = (await game.entities.list()).entities.find(e => e.template_id === -17)!;
    await aimVrHandAt(game, gun.position, .2, 1, 0, { hand: primary });
    await game.input.set(`${primary}_hand.position`, [primary === "left" ? -.3 : .3, 1, -.5]);
    await game.input.set(`${primary}_hand.rotation`, [0, 0, 0, 1]);
    await game.step({ frames: 10 });
    const capacity = ammoOf(await game.entities.detail(gun.id));
    for (let i = 0; i < spent; i++) {
      await pullTrigger(game, primary);
      await game.step({ frames: 60 });
    }
    assert.equal(ammoOf(await game.entities.detail(gun.id)), capacity - spent);
    const reserve = await game.player.spawnItem(-1358);
    await game.player.spawnItem(-31);
    await game.step({ frames: 3 });
    const rounds = async (id: number) => Number((await game.entities.detail(id)).properties.find(p => p.name === "StackCount")?.value);
    const stock = await rounds(reserve.entity_id);
    const { offer, player: held, entityId: clip } = await drawPouchAmmo(game, hand);
    assert.equal(offer.rounds, spent, "draw the magazine's missing rounds even from pooled small boxes");
    assert.equal(await rounds(clip), spent);
    assert.equal(await rounds(reserve.entity_id), stock - spent);
    const grip = held.hand_grips.find(g => g.entity_id === clip)?.grip;
    assert.ok(grip);
    const anchor = (await game.entities.detail(gun.id)).magazine_anchor;
    assert.ok(anchor);
    const local = quatRotate(quatConjugate(held.rotation), sub(anchor, held.position));
    await game.input.set(`${hand}_hand.position`, sub(local, [grip.offset.x, grip.offset.y, grip.offset.z]));
    await game.step({ frames: 5 });
    assert.equal(ammoOf(await game.entities.detail(gun.id)), capacity);
    const final = (await game.info()).player;
    assert.equal(hand === "left" ? final.wielded_entity_id : final.right_hand_entity_id, null);
    assert.ok(!(await game.entities.list()).entities.some(e => e.id === clip));
    assert.equal(await rounds(reserve.entity_id) + capacity, stock + capacity - spent, "reload conserves rounds");
  });
}

for (const hand of ["left", "right"] as const) {
  test(`${hand} pouch draws real reserve and returns it without duplication`, { skip: !enabled, timeout: 180_000 }, async () => {
    await using game = await GameServer.launch({ mission: "debug_interactions", debugFlags: ["--vr"] });
    await game.step({ frames: 30 });
    const gunHand = hand === "left" ? "right" : "left";
    const owner = hand === "left" ? "wielded_entity_id" : "right_hand_entity_id";
    const pistol = (await game.entities.list()).entities.find(e => e.template_id === -17);
    assert.ok(pistol);
    await aimVrHandAt(game, pistol.position, 0.2, 1, 0, { hand: gunHand });
    await game.step({ frames: 5 });
    const reserve = await game.player.spawnItem(-31);
    if (hand === "right") {
      let full = false;
      for (let i = 0; i < 50; i++) {
        try { await game.player.spawnItem(-1221); }
        catch (error) {
          assert.match(String(error), /could not add item to inventory/);
          full = true;
          break;
        }
      }
      assert.ok(full, "test must fill the backpack");
      await game.player.spawnItem(-31); // Matching ammo merges into the full pack.
    }
    await game.step({ frames: 5 });
    const player = (await game.info()).player;
    const center = player.hand_feedback?.ammo_pouch?.center;
    assert.ok(center);
    const i = hand === "left" ? 0 : 1;
    const offer = player.hand_feedback?.ammo_pouch?.offers[i];
    assert.ok(offer, "opposite gun must offer compatible reserve");
    assert.equal(offer.reserve, reserve.entity_id);
    await game.input.set(`${hand}_hand.position`, quatRotate(quatConjugate(player.rotation), sub(center, player.position)));
    await game.input.set(`${hand}_hand.rotation`, [0, 0, 0, 1]);
    await game.input.set(`${hand}_hand.squeeze`, 0);
    await game.step({ frames: 5 });
    // Body slots use the calibrated palm, not the controller origin. Center
    // that contact on the pouch so the nearby access card cannot win the grab.
    const reached = (await game.info()).player;
    const palm = reached.hand_feedback?.glove_contacts?.centers[i];
    const pouchCenter = reached.hand_feedback?.ammo_pouch?.center;
    assert.ok(palm && pouchCenter);
    await setHandWorldPose(game, reached, hand, add(center, sub(pouchCenter, palm)), reached.rotation);
    await game.step({ frames: 3 });
    assert.equal((await game.info()).player[owner], null, "reach alone must not draw");
    await game.input.set(`${hand}_hand.trigger`, 1);
    await game.step({ frames: 3 });
    assert.equal((await game.info()).player[owner], null, "trigger alone must not draw ammo");
    await game.input.set(`${hand}_hand.trigger`, 0);
    await game.step({ frames: 3 });
    const pickupsBefore = (await game.audio.recent()).sounds.filter(s => s.sample === "pickup").length;
    assert.ok((await game.info()).player.hand_feedback!.anticipation[i].curls.some(c => c > 0.03), "available pouch prepares an empty hand");
    await game.input.set(`${hand}_hand.squeeze`, 1);
    await game.step({ frames: 8 });
    assert.equal((await game.audio.recent()).sounds.filter(s => s.sample === "pickup").length, pickupsBefore,
      "drawing owned reserve, including a split clip, must not add a world-pickup cue");
    const drawn = (await game.info()).player[owner];
    assert.ok(drawn !== null);
    if (hand === "left") assert.equal(drawn, reserve.entity_id, "one clip moves the exact reserve entity");
    else {
      assert.ok(offer.stock > offer.rounds, "large reserve must be split");
      assert.notEqual(drawn, reserve.entity_id);
      const remaining = await game.entities.detail(reserve.entity_id);
      assert.equal(Number(remaining.properties.find(x => x.name === "StackCount")?.value), offer.stock - offer.rounds);
    }
    assert.equal((await game.player.inventory()).items.find(x => x.entity_id === drawn)?.location, `${hand}_hand`);
    await game.step({ frames: 20 });
    assert.equal((await game.info()).player[owner], drawn, "held squeeze does not duplicate");
    await game.input.set(`${hand}_hand.squeeze`, 0);
    await game.step({ frames: 8 });
    assert.equal((await game.info()).player[owner], null);
    assert.equal((await game.player.inventory()).items.filter(x => x.entity_id === reserve.entity_id && x.location === "inventory").length, 1);
    if (hand === "right") assert.ok(!(await game.entities.list()).entities.some(x => x.id === drawn), "returned split merges into the full pack");
    const detail = await game.entities.detail(reserve.entity_id);
    assert.equal(Number(detail.properties.find(x => x.name === "StackCount")?.value), offer.stock);
  });
}

test("empty pouch refuses selected ammo without grabbing nearby objects", { skip: !enabled, timeout: 180_000 }, async () => {
  await using game = await GameServer.launch({ mission: "debug_interactions", debugFlags: ["--vr"] });
  await game.step({ frames: 30 });
  const pistol = (await game.entities.list()).entities.find(e => e.template_id === -17)!;
  await aimVrHandAt(game, pistol.position, 0.2, 1);
  await game.step({ frames: 5 });
  // An incompatible reserve must never be silently substituted.
  await game.player.spawnItem(-42);
  await game.step({ frames: 5 });
  const player = (await game.info()).player;
  const center = player.hand_feedback?.ammo_pouch?.center;
  assert.ok(center);
  assert.equal(player.hand_feedback?.ammo_pouch?.offers[0], null);
  const stock = await game.player.inventory();
  await game.input.set("left_hand.position", quatRotate(quatConjugate(player.rotation), sub(center, player.position)));
  await game.input.set("left_hand.squeeze", 0);
  await game.step({ frames: 3 });
  const before = (await game.audio.recent()).sounds.at(-1)?.sequence ?? 0;
  await game.input.set("left_hand.squeeze", 1);
  await game.step({ frames: 5 });
  assert.equal((await game.info()).player.wielded_entity_id, null);
  assert.deepEqual(await game.player.inventory(), stock);
  const sounds = (await game.audio.recent()).sounds.filter(s => s.sequence > before);
  assert.ok(sounds.length > 0, "empty pouch must provide audible feedback");
});

for (const [hand, spent] of [["left", 1], ["right", 12]] as const) {
  test(`${hand} pouch automatically offers another stocked ammo type`, { skip: !enabled, timeout: 180_000 }, async () => {
    await using game = await GameServer.launch({ mission: "debug_interactions", debugFlags: ["--vr"] });
    await game.step({ frames: 30 });
    const primary = hand === "left" ? "right" : "left";
    const gun = (await game.entities.list()).entities.find(e => e.template_id === -17)!;
    await aimVrHandAt(game, gun.position, .2, 1, 0, { hand: primary });
    await game.input.set(`${primary}_hand.position`, [primary === "left" ? -.3 : .3, 1, -.5]);
    await game.input.set(`${primary}_hand.rotation`, [0, 0, 0, 1]);
    await game.step({ frames: 5 });
    for (let i = 0; i < spent; i++) {
      await pullTrigger(game, primary);
      await game.step({ frames: 60 });
    }
    const loaded = ammoOf(await game.entities.detail(gun.id));
    assert.equal(loaded, 12 - spent);
    const he = await game.player.spawnItem(-32);
    await game.step({ frames: 3 });
    const feedback = (await game.info()).player.hand_feedback!;
    assert.equal(feedback.body_gear?.pouch.state, "ready", "no standard reserve: automatically offer HE");
    const icon = feedback.body_gear?.pouch.icon;
    assert.ok(icon);
    const stock = Number((await game.entities.detail(he.entity_id)).properties.find(p => p.name === "StackCount")?.value);
    assert.equal(feedback.body_gear?.pouch.count, stock);
    const { offer, player, entityId: clip } = await drawPouchAmmo(game, hand);
    assert.equal(offer.reserve, he.entity_id);
    assert.equal(offer.rounds, Math.min(stock, 12), "different ammo draws a full replacement, not a one-round top-off");
    assert.equal(ammoOf(await game.entities.detail(gun.id)), loaded, "offering and drawing cannot convert loaded rounds");
    const grip = player.hand_grips.find(g => g.entity_id === clip)?.grip;
    const anchor = (await game.entities.detail(gun.id)).magazine_anchor;
    assert.ok(grip && anchor);
    await game.input.set(`${hand}_hand.position`, sub(quatRotate(quatConjugate(player.rotation), sub(anchor, player.position)), [grip.offset.x, grip.offset.y, grip.offset.z]));
    await game.step({ frames: 5 });
    assert.equal(ammoOf(await game.entities.detail(gun.id)), offer.rounds);
    const remaining = (await game.player.inventory()).items;
    const standard = (await game.entities.list()).entities.find(item => (item.template_id === -31 || item.template_id === -1358) && remaining.some(entry => entry.entity_id === item.id));
    if (loaded > 0) {
      assert.ok(standard, "previous loaded rounds return to reserve");
      assert.equal(Number((await game.entities.detail(standard.id)).properties.find(p => p.name === "StackCount")?.value), loaded);
      assert.notEqual((await game.info()).player.hand_feedback?.body_gear?.pouch.icon, icon, "exhausted HE now falls back to the returned standard rounds");
    } else {
      assert.equal((await game.info()).player.hand_feedback?.body_gear?.pouch.count, 0, "all reserve types are now exhausted");
      assert.equal(standard, undefined, "an empty magazine creates no returned rounds");
    }
  });
}

for (const hand of ["left", "right"] as const) {
  test(`${hand} pouch fans out stocked types; the badge under the hand is drawn and can be put back`, { skip: !enabled, timeout: 180_000 }, async () => {
    await using game = await GameServer.launch({ mission: "debug_interactions", debugFlags: ["--vr"] });
    await game.step({ frames: 30 });
    const primary = hand === "left" ? "right" : "left";
    const i = hand === "left" ? 0 : 1;
    const gun = (await game.entities.list()).entities.find(e => e.template_id === -17)!;
    await aimVrHandAt(game, gun.position, .2, 1, 0, { hand: primary });
    await game.input.set(`${primary}_hand.position`, [primary === "left" ? -.3 : .3, 1, -.5]);
    await game.input.set(`${primary}_hand.rotation`, [0, 0, 0, 1]);
    const std = (await game.player.spawnItem(-1358)).entity_id;
    await game.step({ frames: 5 });

    const pouch = async () => (await game.info()).player.hand_feedback!.ammo_pouch!;
    const held = async () => {
      const player = (await game.info()).player;
      return hand === "left" ? player.wielded_entity_id : player.right_hand_entity_id;
    };
    const moveTo = (target: Vec3) => movePalmTo(game, hand, target);

    await game.input.set(`${hand}_hand.squeeze`, 0);
    await moveTo((await pouch()).center!);
    assert.deepEqual((await pouch()).fan, [], "one stocked type needs no fan");
    const he = (await game.player.spawnItem(-32)).entity_id;
    // More than one magazine, so some is left after loading it below.
    for (let i = 0; i < 2; i++) await game.player.spawnItem(-32);
    await game.step({ frames: 3 });

    const fan = (await pouch()).fan;
    assert.deepEqual(fan.map(slot => [slot.reserve, slot.chosen]), [[std, true], [he, false]], "the gun's type stays at the pouch");
    const pulses = async () => (await game.info()).player.hand_feedback!.haptics!.sequence[i];
    const before = await pulses();
    await moveTo(fan[1].badge);
    assert.equal((await pouch()).offers[i]?.reserve, he);
    assert.equal(await pulses(), before + 1, "crossing onto another type ticks once");

    const rounds = await carriedRounds(game);
    await game.input.set(`${hand}_hand.squeeze`, 1);
    await game.step({ frames: 8 });
    const clip = await held();
    assert.ok(clip != null);
    assert.equal((await game.entities.detail(clip)).template_id, -32, "the squeeze draws HE, not the gun's standard rounds");
    assert.deepEqual((await pouch()).fan, [], "a full hand closes the fan");
    await game.input.set(`${hand}_hand.squeeze`, 0);
    await game.step({ frames: 5 });
    assert.equal(await held(), null);
    assert.deepEqual(await carriedRounds(game), rounds, "letting go where it was drawn returns every round");

    await moveTo((await pouch()).center!);
    assert.equal((await pouch()).offers[i]?.reserve, std, "back at the pouch, a quick reload draws the gun's type");

    // Arriving and squeezing in one frame already draws the type under the hand.
    const { center, fan: [, heBadge] } = await pouch();
    await moveTo(add(center!, sub(heBadge.badge, center!).map(v => v * .8) as Vec3));
    const arrival = (await game.input.state())[`${hand}_hand`].position;
    await game.input.set(`${hand}_hand.position`, [hand === "left" ? -.6 : .6, 1, -.4]);
    await game.step({ frames: 5 });
    assert.equal((await pouch()).near[i], false);
    await game.input.set(`${hand}_hand.position`, arrival);
    await game.input.set(`${hand}_hand.squeeze`, 1);
    await game.step({ frames: 8 });
    const quick = await held();
    assert.ok(quick != null);
    assert.equal((await game.entities.detail(quick)).template_id, -32, "no frame spent on the default type");
    await game.input.set(`${hand}_hand.squeeze`, 0);
    await game.step({ frames: 5 });
    assert.deepEqual(await carriedRounds(game), rounds);
    await moveTo(center!);

    // The whole point of #2377: pick HE off the fan and load it.
    const player = async () => (await game.info()).player;
    const gunAmmo = async () => ammoOf(await game.entities.detail(gun.id));
    assert.equal(await gunAmmo(), 12);
    await moveTo((await pouch()).fan[1].badge);
    await game.input.set(`${hand}_hand.squeeze`, 1);
    await game.step({ frames: 8 });
    const he2 = (await held())!;
    for (let tries = 0; tries < 6; tries++) {
      const item = (await game.entities.list()).entities.find(e => e.id === he2);
      if (!item) break;
      const anchor = (await game.entities.detail(gun.id)).magazine_anchor!;
      const now = (await game.input.state())[`${hand}_hand`].position;
      await game.input.set(`${hand}_hand.position`, add(now, quatRotate(quatConjugate((await player()).rotation), sub(anchor, item.position))));
      await game.step({ frames: 3 });
    }
    const loaded = (await gunAmmo())!;
    assert.ok(loaded > 0, "HE rounds are in the gun");
    assert.deepEqual(await carriedRounds(game), { ...rounds, "-32": rounds["-32"] - loaded, "-1358": rounds["-1358"] + 12 }, "HE went in; the 12 standard rounds came back");
    await game.input.set(`${hand}_hand.squeeze`, 0);
    await moveTo((await pouch()).center!);
    assert.equal((await pouch()).offers[i]?.reserve, he, "the pouch now offers HE first");
  });
}

test("the grenade launcher's five badges each draw their type beside a stocked chest slot", { skip: !enabled, timeout: 180_000 }, async () => {
  await using game = await GameServer.launch({ mission: "debug_interactions", debugFlags: ["--vr"] });
  await game.step({ frames: 30 });
  const feedback = async () => (await game.info()).player.hand_feedback!;
  // The right chest slot is the outer badges' neighbour.
  const hypo = (await game.entities.list()).entities.find(e => e.template_id === -57)!;
  await aimVrHandAt(game, hypo.position, .2, 1);
  await movePalmTo(game, "right", (await feedback()).chest_slots!.centers![0]);
  await game.input.set("right_hand.squeeze", 0);
  await game.step({ frames: 8 });
  const docked = (await feedback()).chest_slots!.items;
  assert.equal(docked[0], hypo.id);

  await game.player.setStats({ skills: { heavy_weapons: 6 } });
  const gun = await cycleToWeapon(game, e => e.template_id === -21, { settleFrames: 90 });
  await aimVrHandAt(game, gun.position, .45, 1, 0, { hand: "right" });
  await game.step({ frames: 8 });
  assert.equal((await game.info()).player.right_hand_entity_id, gun.id);
  await game.input.set("right_hand.position", [.6, 1, -.5]);
  await game.input.set("right_hand.rotation", [0, 0, 0, 1]);
  for (const grenade of [-36, -37, -38, -39, -40]) await game.player.spawnItem(grenade);
  await game.step({ frames: 5 });
  const palmTo = (target: Vec3) => movePalmTo(game, "left", target);
  const squeeze = async (value: number) => {
    await game.input.set("left_hand.squeeze", value);
    await game.step({ frames: 8 });
    return (await game.info()).player.wielded_entity_id;
  };
  const template = async (id: number) => (await game.entities.detail(id)).template_id;
  const rounds = await carriedRounds(game);
  await palmTo((await feedback()).ammo_pouch!.center!);
  const { fan } = (await feedback()).ammo_pouch!;
  const types = await Promise.all(fan.map(slot => template(slot.reserve)));
  assert.deepEqual([...types].sort(), [-36, -37, -38, -39, -40]);
  // Badge to badge without going back to the pouch, both ways round.
  const stops = fan.map((slot, i) => [i, slot.badge] as const);
  for (const [slot, target] of [...stops, ...[...stops].reverse()]) {
    await palmTo(target);
    const clip = await squeeze(1);
    assert.ok(clip != null, `slot ${slot} draws`);
    assert.equal(await template(clip), types[slot], `slot ${slot} draws its own type`);
    assert.equal(await squeeze(0), null, `slot ${slot} takes it back`);
    assert.deepEqual(await carriedRounds(game), rounds, `slot ${slot} loses no rounds`);
    assert.deepEqual((await feedback()).chest_slots!.items, docked, "the hypo stays put");
  }
  // Looking around while choosing leaves the badges where they are.
  await palmTo(fan[2].badge);
  const aimed = (await feedback()).ammo_pouch!.fan[2].badge;
  await game.input.set("head.look", [40, 0]);
  await game.step({ frames: 60 });
  assert.ok(Math.hypot(...sub((await feedback()).ammo_pouch!.fan[2].badge, aimed)) < .02, "the fan holds still under a turning head");
  await game.input.set("head.look", [0, 0]);
  await game.step({ frames: 60 });
  // Between the mount and the pouch's badge with the fan open, the nearer wins,
  // and brushing the mount does not close the fan.
  const { ammo_pouch, chest_slots } = await feedback();
  const mount = chest_slots!.centers![0], toBadge = sub(fan[0].badge, mount);
  const between = (t: number) => add(mount, toBadge.map(v => v * t) as Vec3);
  await palmTo(ammo_pouch!.center!);
  await palmTo(between(.45));
  assert.equal(await squeeze(1), hypo.id, "nearer the mount, the hypo");
  const { "-57": _hypo, ...ammo } = rounds;
  assert.deepEqual(await carriedRounds(game), ammo, "and no ammo");
  assert.equal(await squeeze(0), null);
  for (const [slot, target] of [[4, fan[4].badge], [0, between(.6)]] as const) {
    await palmTo(between(.45));
    assert.equal((await feedback()).ammo_pouch!.near[0], false, "the mount has the hand");
    await palmTo(target);
    const grenade = await squeeze(1);
    assert.ok(grenade != null);
    assert.equal(await template(grenade), types[slot], "straight from the mount to a badge");
    assert.deepEqual((await feedback()).chest_slots!.items, docked, "and the hypo stays");
    assert.equal(await squeeze(0), null);
  }
  // Arriving from outside, the fan is closed: the mount is all there is.
  await game.input.set("left_hand.position", [-.6, 1, -.4]);
  await game.step({ frames: 5 });
  await movePalmTo(game, "left", (await feedback()).chest_slots!.centers![0]);
  await game.input.set("left_hand.squeeze", 1);
  await game.step({ frames: 8 });
  assert.equal((await game.info()).player.wielded_entity_id, hypo.id, "a closed fan leaves the chest slot alone");
});
