/**
 * The celebration for the last agent standing: the reindeer on the podium,
 * until his favourite Christmas tree comes to congratulate him.
 *
 * Like the scene behind the app, every moment is a function of the tick.
 */

import { TAIL_STEPS, makeCast, mapSprite } from './pixel-cast.ts';
import { RAMPS, clamp, lerp, type Facing, type Sprite } from './pixel-paint.ts';
import { random } from './pixel-scene.ts';

export const VICTORY_HEIGHT = 46;

const { red, gold, green, fur } = RAMPS;
const SNOW = '#f6f1e4';
const SNOW_SHADOW = '#c3cec2';

const PODIUM = [
	'yyyyyyyyyyyyyyyyyyyyyyyyyyyyyy',
	'oooooooooooooooooooooooooooooo',
	'RRRRRRRRRRRRRRwRRRRRRRRRrrrrrr',
	'RRRRRRRRRRRRRwwRRRRRRRRRrrrrrr',
	'RRRRRRRRRRRRRRwRRRRRRRRRrrrrrr',
	'RRRRRRRRRRRRRRwRRRRRRRRRrrrrrr',
	'RRRRRRRRRRRRRwwwRRRRRRRRrrrrrr',
	'RRRRRRRRRRRRRRRRRRRRRRRRrrrrrr'
];
const CROWN = ['y...y...y', 'yy.yyy.yy', 'yyyyyyyyy', 'yRyygyyRy', 'ooooooooo'];
const TROPHY = [
	'.yyyyyyy.',
	'yywyyyyoy',
	'y.wyyyo.y',
	'.yywyyoy.',
	'...yyo...',
	'....o....',
	'..bbbbb..'
];
const COLORS = {
	y: gold[2],
	o: gold[1],
	w: '#fff7e6',
	R: red[2],
	r: red[1],
	g: green[3],
	b: fur[1]
};

const PODIUM_HEIGHT = PODIUM.length;
/** From the tree to the winner. */
const DISTANCE = 36;
/** The fox jumps out on one side of the tree, and pushes it to the other. */
const JUMP = 9;
const SHOVE = 7;
/** The snow everybody stands on. */
const FLOOR = VICTORY_HEIGHT - 2;

// Moments in the show, in ticks.
const ARRIVE = 38;
const POP = 54;
const HIDE = 128;
const LEAVE = 142;
const LENGTH = 186;

const HOP = [0, 2, 3, 3, 2, 0, 0, 0];
const CONFETTI = [red[2], gold[2], green[2], SNOW, '#ef8f86'];

export interface VictoryScene {
	/** Draws the given tick, or a still picture for null. */
	draw(ctx: CanvasRenderingContext2D, tick: number | null): void;
}

export function createVictoryScene(width: number): VictoryScene {
	const cast = makeCast();
	const podium = mapSprite(PODIUM, COLORS);
	const crown = mapSprite(CROWN, COLORS);
	const trophy = mapSprite(TROPHY, COLORS);

	const next = random(24);
	const confetti = Array.from({ length: Math.round(width / 3) }, () => ({
		x: next() * width,
		y: next() * VICTORY_HEIGHT,
		fall: 0.35 + next() * 0.4,
		phase: next() * 6.3,
		color: CONFETTI[Math.floor(next() * CONFETTI.length)]
	}));
	const burst = Array.from({ length: 26 }, () => ({
		dx: (next() - 0.5) * 3.4,
		dy: 1.6 + next() * 1.6,
		color: CONFETTI[Math.floor(next() * CONFETTI.length)]
	}));

	/** Where the tree stops. Together they are in the middle. */
	const place = Math.round((width - DISTANCE) / 2);
	const winner = place + DISTANCE;
	/** From just outside the frame to its place. */
	const path = place + 20;

	return {
		draw(ctx, tick) {
			const now = tick ?? POP + 30;
			const time = now % LENGTH;
			ctx.clearRect(0, 0, width, VICTORY_HEIGHT);

			/** `x` is the middle of the sprite, `y` its height above the snow. */
			const put = (sprite: Sprite, x: number, y = 0, facing: Facing = 'right') =>
				sprite.draw(ctx, x, FLOOR - Math.round(y), facing);
			const dot = (color: string, x: number, y: number, w = 1) => {
				ctx.fillStyle = color;
				ctx.fillRect(Math.round(x), Math.round(y), w, 1);
			};

			for (const { x, y, fall, phase, color } of confetti) {
				// Paper turns over while it falls, so it looks wide and narrow in turn.
				const flat = Math.sin(now / 3 + phase) > 0;
				dot(
					color,
					x + Math.sin(now / 9 + phase) * 2,
					(y + now * fall) % VICTORY_HEIGHT,
					flat ? 2 : 1
				);
			}
			ctx.fillStyle = SNOW;
			ctx.fillRect(0, FLOOR, width, 1);
			ctx.fillStyle = SNOW_SHADOW;
			ctx.fillRect(0, FLOOR + 1, width, 1);

			const together = time >= POP && time < HIDE;
			drawWinner();
			drawTree();
			if (together) drawHearts();
			drawBurst();

			function drawWinner() {
				put(podium, winner);
				const surprised = time >= POP && time < POP + 9;
				const y = PODIUM_HEIGHT + (surprised ? 0 : HOP[time % HOP.length]);
				const facing = time >= ARRIVE && time < LEAVE + 10 ? 'left' : 'right';
				put(surprised ? cast.reindeer.shock : cast.reindeer.cheer, winner, y, facing);
				put(crown, winner, y + 24 + (surprised ? 3 : 0));
				// Always in the hand on the far side, away from the tree.
				put(trophy, winner + 10, y + 18);
			}

			function drawTree() {
				if (time < ARRIVE) return walk(place - path * (1 - time / ARRIVE), 'right');
				if (time >= LEAVE) {
					return walk(place - (path * (time - LEAVE)) / (LENGTH - LEAVE), 'left');
				}
				// How far the fox is out: he jumps from behind the tree, and back again.
				const out = Math.min(clamp((time - POP + 1) / 5), clamp((HIDE + 5 - time) / 5));
				if (out > 0) {
					put(cast.tree.plain, place - SHOVE * out);
					const wave = Math.floor(time / 4) % 2;
					put(cast.fox.wave[wave], place + JUMP * out, Math.sin(out * Math.PI) * 5);
					return;
				}
				const hiding = time < POP ? time - ARRIVE : time - HIDE - 5;
				const tail = TAIL_STEPS - hiding;
				if (tail > 0) put(cast.fox.tail[tail], place);
				const peek = time < POP ? clamp((time - ARRIVE - 6) / 3) : 0;
				if (peek) put(cast.fox.head, place + lerp(2, 10, peek));
				put(cast.tree.plain, place);
			}

			/** On tiptoe, hidden behind the tree. */
			function walk(x: number, facing: Facing) {
				const stride = Math.floor(time / 2);
				const lift = 4 + (stride % 2);
				put(cast.fox.wag[Math.round(Math.sin(time / 2.5)) + 1], x, lift - 3, facing);
				put(cast.fox.feet[stride % 4], x, 0, facing);
				put(cast.tree.plain, x, lift, facing);
				put(time % 31 < 2 ? cast.tree.blink : cast.tree.eyes, x, lift, facing);
				put(cast.fox.paws, x, lift, facing);
			}

			function drawHearts() {
				for (let i = 0; i < 3; i++) {
					const age = time - POP - 14 - i * 6;
					if (age < 0) continue;
					const step = age % 18;
					put(cast.smallHeart, place + JUMP + 11 + Math.sin(step / 3 + i) * 2, 30 + step);
				}
			}

			function drawBurst() {
				const age = time - POP;
				if (age < 0 || age > 26) return;
				for (const { dx, dy, color } of burst) {
					const y = FLOOR - 14 - dy * age + 0.09 * age * age;
					if (y < FLOOR) dot(color, place + dx * age, y, age % 4 < 2 ? 2 : 1);
				}
			}
		}
	};
}
