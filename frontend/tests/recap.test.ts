import assert from 'node:assert/strict';
import { test } from 'node:test';

import { makeAwards, makeScenes } from '../src/lib/recap.ts';
import { makeRing, spread } from '../src/lib/ring.ts';
import type { Recap } from '../src/lib/types.ts';

/** Steps are [victim, killer]. */
function game(size: number, steps: [number, number | null][], swaps: number[] = []): Recap {
	return {
		circle: Array.from({ length: size }, (_, i) => ({
			name: `P${i}`,
			missions: [...Array(swaps[i] ?? 0).keys(), 'last'].map((m) => `${i}-${m}`)
		})),
		steps: steps.map(([victim, killer]) => ({ victim, killer }))
	};
}

const awards = (recap: Recap) =>
	Object.fromEntries(makeAwards(recap).map((a) => [a.kind, [a.players, a.count]]));

test('scenes follow the circle until one player is left', () => {
	const scenes = makeScenes(
		game(
			4,
			[
				[1, 0],
				[2, null],
				[0, 3]
			],
			[0, 2]
		)
	);
	assert.deepEqual(
		scenes.map((s) => s.kind),
		['start', 'swap', 'swap', 'kill', 'stop', 'kill', 'unfinished', 'awards', 'finale']
	);
	assert.deepEqual(
		scenes.map((s) => s.ring),
		[[0, 1, 2, 3], [0, 1, 2, 3], [0, 1, 2, 3], [0, 1, 2, 3], [0, 2, 3], [0, 3], [3], [3], [3]]
	);
	// Somebody else may have swapped these, so they don't name a hunter.
	const first = { step: 1, ring: [0, 1, 2, 3], victim: 1 };
	assert.deepEqual(scenes.slice(1, 4), [
		{ kind: 'swap', mission: '1-0', ...first },
		{ kind: 'swap', mission: '1-1', ...first },
		{ kind: 'kill', mission: '1-last', hunter: 0, ...first }
	]);
	// Player 0 took over the card about 2, who then stopped.
	const stop = scenes[4];
	assert.ok(stop.kind === 'stop' && stop.hunter === 0 && stop.victim === 2);
	const left = scenes[6];
	assert.ok(left.kind === 'unfinished' && left.hunter === 3 && left.mission === '3-last');
});

test('every mission still in play is shown when time is up', () => {
	const scenes = makeScenes(game(5, [[3, 2]]));
	const open = scenes.flatMap((s) => (s.kind === 'unfinished' ? [[s.hunter, s.victim]] : []));
	assert.deepEqual(open, [
		[4, 0],
		[0, 1],
		[1, 2],
		[2, 4]
	]);
});

test('awards that do not fit together get two scenes', () => {
	const recap = game(8, [
		[2, 1],
		[3, 1],
		[4, 1],
		[1, 0],
		[6, 5],
		[5, 0],
		[7, 0]
	]);
	const parts = (recap: Recap, split: boolean) =>
		makeScenes(recap, split).flatMap((s) => (s.kind === 'awards' ? [s.awards] : []));
	assert.deepEqual(parts(recap, false), [makeAwards(recap)]);
	const split = parts(recap, true);
	assert.deepEqual(
		split.map((part) => part.length),
		[4, 3]
	);
	assert.deepEqual(split.flat(), makeAwards(recap));
	// A second scene is never empty, and without awards there is none at all.
	const one = game(3, [[1, 0]]);
	assert.deepEqual(parts(one, true), [makeAwards(one)]);
	assert.deepEqual(parts(game(6, [[1, 0]]), true), []);
});

test('awards go to the right players', () => {
	// 1 takes three in a row, and is then caught by 0. Player 7 never scores.
	const recap = game(
		8,
		[
			[2, 1],
			[3, 1],
			[4, 1],
			[1, 0],
			[6, 5],
			[5, 0],
			[7, 0]
		],
		[0, 0, 1, 0, 0, 0, 3]
	);
	assert.deepEqual(awards(recap), {
		streak: [[1], 3],
		bigFish: [[0], 3],
		// 4 and then 1 were after 5, and 6 and then 5 were after 7.
		elusive: [[5, 7], 2],
		persistent: [[0], 2],
		quiet: [[7], 0],
		truce: [[2, 3, 4], 3],
		shortLived: [[1], 3],
		hardTarget: [[6], 3]
	});
});

test('a chain reaction lists who caught whom', () => {
	const chain = (steps: [number, number | null][]) => awards(game(8, steps)).chain;
	assert.deepEqual(
		chain([
			[7, 6],
			[3, 2],
			[2, 1],
			[1, 0]
		]),
		[[0, 1, 2, 3], 3]
	);
	// Two in a row isn't special, and neither is one hunter who goes on and on.
	assert.equal(
		chain([
			[3, 2],
			[2, 1],
			[5, 4]
		]),
		undefined
	);
	assert.equal(
		chain([
			[1, 0],
			[2, 0],
			[3, 0]
		]),
		undefined
	);
});

test('a hunter who stopped was not outlasted', () => {
	const steps: [number, number | null][] = [
		[2, null],
		[1, 0],
		[0, 5]
	];
	assert.deepEqual(awards(game(6, steps)).elusive, [[3], 2]);
	assert.equal(awards(game(6, steps.slice(0, 2))).elusive, undefined);
});

test('finishing a mission counts everybody who had it before', () => {
	// 3, 2 and then 1 had the card about 4. It makes no difference that 2 stopped.
	const steps: [number, number | null][] = [
		[3, 2],
		[2, null],
		[1, 0],
		[4, 0]
	];
	assert.deepEqual(awards(game(8, steps)).persistent, [[0], 3]);
	// Nobody knows who had which mission after a swap.
	assert.equal(awards(game(8, steps, [0, 0, 0, 0, 1])).persistent, undefined);
	// The mission has to succeed.
	assert.equal(awards(game(8, steps.slice(0, 3))).persistent, undefined);
	assert.equal(awards(game(8, [...steps.slice(0, 3), [4, null]])).persistent, undefined);
	// Every hunter who goes on has a card that somebody had before.
	assert.equal(
		awards(
			game(8, [
				[1, 0],
				[2, 0]
			])
		).persistent,
		undefined
	);
});

test('a truce is the longest row in the circle without a kill', () => {
	const steps: [number, number | null][] = [
		[1, 0],
		[3, 2],
		[5, 4],
		[6, 4],
		[7, 4]
	];
	// Not 5, 6 and 7 alone, because the row goes on past the end of the circle.
	const beyond: [number, number | null][] = [
		[2, 1],
		[4, 3],
		[5, null],
		[6, 3],
		[7, 3]
	];
	assert.deepEqual(awards(game(8, steps)).truce, [[5, 6, 7], 3]);
	assert.deepEqual(awards(game(8, beyond)).truce, [[4, 5, 6, 7, 0], 5]);
	// Two in a row isn't special, and neither is a row when hardly anybody is out.
	assert.equal(awards(game(7, steps.slice(0, 4))).truce, undefined);
	assert.equal(awards(game(8, steps.slice(0, 3))).truce, undefined);
	// The first of two equally long rows.
	const equal: [number, number | null][] = [
		[1, 0],
		[2, 0],
		[3, 0],
		[5, 4],
		[6, 4],
		[7, 4]
	];
	assert.deepEqual(awards(game(8, equal)).truce, [[1, 2, 3], 3]);
});

test('scoring and still being out early is an award', () => {
	const steps: [number, number | null][] = [
		[2, 1],
		[3, 1],
		[1, 0],
		[5, 4]
	];
	assert.deepEqual(awards(game(8, steps)).shortLived, [[1], 2]);
	// With fewer players, 1 outlasted half of the others.
	assert.equal(awards(game(5, steps.slice(0, 3))).shortLived, undefined);
	// Once isn't enough.
	assert.equal(awards(game(8, steps.slice(1))).shortLived, undefined);
});

test('a late bloomer starts late and still scores twice', () => {
	const steps: [number, number | null][] = [
		[1, 0],
		[2, 0],
		[3, 0],
		[5, 4],
		[0, 6],
		[4, 6]
	];
	assert.deepEqual(awards(game(7, steps)).lateBloomer, [[6], 2]);
	assert.equal(awards(game(7, steps.slice(0, 5))).lateBloomer, undefined);
	// Scoring twice isn't late when hardly anybody is out.
	assert.equal(
		awards(
			game(9, [
				[1, 0],
				[3, 2],
				[4, 2]
			])
		).lateBloomer,
		undefined
	);
});

test('awards that say nothing are left out', () => {
	assert.deepEqual(
		awards(
			game(3, [
				[1, null],
				[2, null]
			])
		),
		{ quiet: [[0], 0] }
	);
	// The first victim isn't the longest quiet player.
	assert.deepEqual(
		awards(
			game(3, [
				[1, 0],
				[2, 0]
			])
		),
		{ streak: [[0], 2], quiet: [[2], 0] }
	);
	assert.deepEqual(
		awards(
			game(3, [
				[1, 0],
				[0, 2]
			])
		),
		{ elusive: [[2], 2] }
	);
	// Everybody who never scored was out in the first half, and nobody swapped.
	const early = awards(
		game(6, [
			[1, 0],
			[2, 0],
			[4, 3],
			[3, 0],
			[0, 5]
		])
	);
	assert.equal(early.quiet, undefined);
	assert.equal(early.hardTarget, undefined);
	// Too many players share these.
	assert.deepEqual(awards(game(9, [[1, 0]], [1, 1, 1, 1])), {});
});

test('players keep their order, spread evenly, and hardly move', () => {
	const rings = makeScenes(
		game(6, [
			[1, 0],
			[5, 4],
			[0, 4]
		])
	).map((s) => s.ring);
	const places = spread(rings, 6);
	rings.forEach((ring, scene) => {
		ring.forEach((player, rank) => {
			const next = ring[(rank + 1) % ring.length];
			const lap = rank === ring.length - 1 ? 1 : 0;
			const distance = places[scene][next] + lap - places[scene][player];
			assert.ok(Math.abs(distance - 1 / ring.length) < 1e-9);
			if (scene > 0) {
				assert.ok(Math.abs(places[scene][player] - places[scene - 1][player]) < 0.2);
				// Everybody has a mirror image on the other half.
				const mirror = ring.some((other) => {
					const sum = places[scene][player] + places[scene][other];
					return Math.abs(sum - Math.round(sum)) < 1e-9;
				});
				assert.ok(mirror);
			}
		});
	});
	// Somebody who is out stays where they were.
	assert.equal(places.at(-1)![1], places[1][1]);

	const alone = spread([[0, 1, 2], [0, 2], [2]], 3).at(-1)!;
	assert.ok(Number.isInteger(alone[2]));
});

test('a full circle has no room for more names', () => {
	const ring = makeRing(780, 430, { width: 100, height: 24 }, 12);
	assert.ok(ring.fits(24));
	assert.ok(!ring.fits(60));
	assert.ok(!makeRing(300, 200, { width: 140, height: 24 }, 12).fits(3));
});

test('labels stay on screen and never overlap when they fit', () => {
	for (const [width, height, players] of [
		[780, 430, 24],
		[1400, 700, 40],
		[600, 500, 3],
		[900, 500, 1]
	]) {
		const label = { width: 100, height: 24 };
		const ring = makeRing(width, height, label, 12);
		assert.ok(ring.fits(players), `${width}x${height}`);
		for (const shift of [0, 0.5 / players]) {
			const boxes = Array.from({ length: players }, (_, i) => {
				const { x, y, towards } = ring.labelAt(shift + i / players);
				// Names differ in length, and the labels with them.
				const w = label.width * (i % 3 === 0 ? 1 : 0.3);
				const left = x + ((towards.x - 1) / 2) * w;
				const top = y + ((towards.y - 1) / 2) * label.height;
				return { left, top, right: left + w, bottom: top + label.height };
			});
			boxes.forEach((a, i) => {
				assert.ok(a.left >= -0.1 && a.right <= width + 0.1);
				assert.ok(a.top >= -0.1 && a.bottom <= height + 0.1);
				// No label comes near a player or an arrow.
				for (let at = 0; at < 1; at += 0.002) {
					const { x, y } = ring.at(at);
					const dx = Math.max(a.left - x, 0, x - a.right);
					const dy = Math.max(a.top - y, 0, y - a.bottom);
					assert.ok(Math.hypot(dx, dy) > 5, `${width}x${height} ${shift}: ${JSON.stringify(a)}`);
				}
				for (const b of boxes.slice(i + 1)) {
					assert.ok(
						a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top,
						`${width}x${height} ${shift}: ${JSON.stringify([a, b])}`
					);
				}
			});
		}
	}
});
