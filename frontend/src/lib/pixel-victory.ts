/**
 * The celebration for the last agent standing: the gingerbread man on the
 * podium, until his favourite present comes to congratulate him.
 *
 * Like the scene behind the app, every moment is a function of the tick.
 */

import {
	BOX_HEIGHT,
	BOX_WIDTH,
	FEET_HEIGHT,
	GINGER_HEIGHT,
	GINGER_WIDTH,
	PALETTE,
	PEEK,
	clamp,
	makeSprite,
	makeSprites,
	random,
	type Sprite
} from './pixel-scene.ts';

export const VICTORY_HEIGHT = 36;

const PODIUM = `
yyyyyyyyyyyyyyyyyyyyyy
RRRRRRRRRRwwRRRRRRRRRR
RRRRRRRRRwwwRRRRRRRRRR
RRRRRRRRRRwwRRRRRRRRRR
RRRRRRRRRwwwwRRRRRRRRR
rrrrrrrrrrrrrrrrrrrrrr`;
const CROWN = `
y..yy..y
yy.yy.yy
yyyyyyyy
yRyynyRy`;
const TROPHY = `
yyyyyyy
yywyyyy
y.wyy.y
.yyyyy.
...y...
..bbb..`;

const PODIUM_WIDTH = 22;
const PODIUM_HEIGHT = 6;
const GAP = 3;
/** The snow everybody stands on. */
const FLOOR = VICTORY_HEIGHT - 2;

// Moments in the show, in ticks.
const ARRIVE = 34;
const POP = 48;
const DUCK = 122;
const LEAVE = 134;
const LENGTH = 176;

const HOP = [0, 2, 3, 3, 2, 0, 0, 0];
const CONFETTI = [PALETTE.R, PALETTE.y, PALETTE.n, PALETTE.w, PALETTE.h];

export interface VictoryScene {
	/** Draws the given tick, or a still picture for null. */
	draw(ctx: CanvasRenderingContext2D, tick: number | null): void;
}

export function createVictoryScene(width: number): VictoryScene {
	const sprites = makeSprites();
	const podium = makeSprite(PODIUM);
	const crown = makeSprite(CROWN);
	const trophy = makeSprite(TROPHY);

	const next = random(24);
	const confetti = Array.from({ length: Math.round(width / 4) }, () => ({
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

	const left = Math.round((width - BOX_WIDTH - GAP - PODIUM_WIDTH) / 2);
	const stage = left + BOX_WIDTH + GAP;
	const ginger = stage + (PODIUM_WIDTH - GINGER_WIDTH) / 2;
	/** From just outside the frame to its place. */
	const path = left + BOX_WIDTH + 4;

	return {
		draw(ctx, tick) {
			const now = tick ?? POP + 30;
			const time = now % LENGTH;
			ctx.clearRect(0, 0, width, VICTORY_HEIGHT);

			/** `y` is the height of the sprite's bottom edge above the snow. */
			const put = (sprite: Sprite, x: number, y = 0, facing: 'left' | 'right' = 'right') =>
				ctx.drawImage(sprite[facing], Math.round(x) - 1, FLOOR - Math.round(y) - sprite.height - 1);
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
			ctx.fillStyle = PALETTE.w;
			ctx.fillRect(0, FLOOR, width, 1);
			ctx.fillStyle = PALETTE.W;
			ctx.fillRect(0, FLOOR + 1, width, 1);

			const together = time >= POP && time < DUCK;
			drawPresent();
			drawWinner();
			if (together) drawHearts();
			drawBurst();

			function drawWinner() {
				put(podium, stage);
				const surprised = time >= POP && time < POP + 9;
				const hop = HOP[time % HOP.length];
				const y = PODIUM_HEIGHT + (surprised ? 0 : hop);
				const facing = time >= ARRIVE && time < LEAVE + 10 ? 'left' : 'right';
				put(surprised ? sprites.shock : sprites.cheer, ginger, y, facing);
				put(crown, ginger + 3, y + GINGER_HEIGHT - 1 + (surprised ? 2 : 0));
				// Always in the hand on the far side, away from the present.
				put(trophy, ginger + GINGER_WIDTH - 2, y + 9);
			}

			function drawPresent() {
				if (time < ARRIVE) return walk(left - path * (1 - time / ARRIVE), 'right');
				if (time >= LEAVE) return walk(left - (path * (time - LEAVE)) / (LENGTH - LEAVE), 'left');
				if (time < POP || time >= DUCK + 6) {
					put(sprites.box, left);
					const eyes = time % 14 < 2 ? sprites.eyesBlink : sprites.eyesAhead;
					put(eyes, left, BOX_HEIGHT);
					put(sprites.lid, left, BOX_HEIGHT + PEEK);
					return;
				}
				// Santa stands up with the lid on his head, and ducks again.
				const rise = Math.min(clamp((time - POP + 1) / 4), clamp((DUCK + 6 - time) / 6));
				const bounce = together && rise === 1 && time % 8 < 4 ? 1 : 0;
				const visible = Math.round(sprites.santa.height * rise) - 1 + bounce;
				ctx.save();
				ctx.beginPath();
				ctx.rect(0, 0, width, FLOOR - BOX_HEIGHT);
				ctx.clip();
				put(sprites.santa, left + 1, BOX_HEIGHT + visible - sprites.santa.height);
				ctx.restore();
				put(sprites.lid, left, Math.max(BOX_HEIGHT, BOX_HEIGHT + visible - 3));
				put(sprites.box, left);
				if (rise < 1) return;
				const wave = time % 8 < 4;
				put(sprites.mitten, left - 2, BOX_HEIGHT + (wave ? 5 : 2), 'left');
				put(sprites.mitten, left + BOX_WIDTH - 2, BOX_HEIGHT + (wave ? 2 : 5));
			}

			function walk(x: number, facing: 'left' | 'right') {
				const stride = Math.floor(time / 3);
				const lift = FEET_HEIGHT + (stride % 2);
				put(sprites.feet[stride % 4], x, 0, facing);
				put(sprites.box, x, lift);
				put(sprites.eyesAhead, x, lift + BOX_HEIGHT, facing);
				put(sprites.lid, x, lift + BOX_HEIGHT + PEEK);
			}

			function drawHearts() {
				for (let i = 0; i < 3; i++) {
					const age = time - POP - 14 - i * 6;
					if (age < 0) continue;
					const step = age % 18;
					const x = left + BOX_WIDTH + 1 + Math.sin(step / 3 + i) * 2;
					put(sprites.smallHeart, x, 14 + step);
				}
			}

			function drawBurst() {
				const age = time - POP;
				if (age < 0 || age > 26) return;
				for (const { dx, dy, color } of burst) {
					const y = FLOOR - BOX_HEIGHT - PEEK - dy * age + 0.09 * age * age;
					if (y < FLOOR) dot(color, left + BOX_WIDTH / 2 + dx * age, y, age % 4 < 2 ? 2 : 1);
				}
			}
		}
	};
}
