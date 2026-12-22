/**
 * The pixel art scene behind the app: a reindeer on an evening walk, followed
 * by a Christmas tree that is clearly up to something.
 *
 * Everything on screen is a pure function of the tick number, so any moment
 * can be drawn on its own. Distances are in scene pixels.
 */

import { TAIL_STEPS, makeCast } from './pixel-cast.ts';
import { clamp, lerp, type Facing, type Sprite } from './pixel-paint.ts';

export const TICKS_PER_SECOND = 10;
/** Height of the strip along the bottom where everything happens. */
export const STRIP_HEIGHT = 40;

const GROUND_HEIGHT = 9;
/** Feet stand this far above the bottom edge. */
const FLOOR = 5;

const PALETTE = {
	w: '#f6f1e4',
	W: '#c3cec2',
	R: '#d13a45',
	r: '#a3222c',
	n: '#3f9f66',
	y: '#f4c95d',
	b: '#5b3a29',
	B: '#42291d'
} as const;

const NIGHT = '#14271d';
const HILL = '#1a3326';
const TREE = '#1f4a33';
const TREE_EDGE = '#2b6143';

type Canvas = HTMLCanvasElement;

function makeCanvas(width: number, height: number): [Canvas, CanvasRenderingContext2D] {
	const canvas = document.createElement('canvas');
	canvas.width = width;
	canvas.height = height;
	return [canvas, canvas.getContext('2d')!];
}

/** Half the width of the reindeer, antlers and ears included. */
const HALF = 11;

/** Small repeatable random generator (mulberry32). */
export function random(seed: number) {
	return () => {
		seed = (seed + 0x6d2b79f5) | 0;
		let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
	};
}

export type Act = 'walk' | 'look' | 'surprise' | 'leave' | 'tree' | 'rest';
interface Scene {
	act: Act;
	length: number;
	/** Position of the reindeer, and how far behind him the tree is. */
	from: number;
	to: number;
	gapFrom: number;
	gapTo: number;
	/** Which time he looks back. */
	round: number;
}

export interface Show {
	scenes: Scene[];
	length: number;
	/** Whether this one plays from right to left. */
	mirrored: boolean;
}

/** One complete chase, slightly different for each number. */
export function makeShow(width: number, index: number): Show {
	const next = random(index * 7919 + 17);
	const speed = Math.max(0.9, width / 200);
	const wide = Math.min(1.6, width / 120);
	const scenes: Scene[] = [];
	let at = -HALF - 4;
	let gap = 20 + 14 * wide;

	const walk = (to: number, gapTo: number) => {
		scenes.push({
			act: 'walk',
			length: Math.round((to - at) / speed),
			from: at,
			to,
			gapFrom: gap,
			gapTo,
			round: 0
		});
		at = to;
		gap = gapTo;
	};
	const pause = (act: Act, length: number, round = 0) =>
		scenes.push({ act, length, from: at, to: at, gapFrom: gap, gapTo: gap, round });

	const wobble = () => (next() - 0.5) * 0.06 * width;
	walk(0.42 * width + wobble(), 20 + 13 * wide);
	pause('look', 38 + Math.round(next() * 8), 1);
	walk(0.56 * width + wobble(), 20 + 9 * wide);
	pause('look', 50, 2);
	walk(0.7 * width + wobble() / 2, 27);
	pause('surprise', 78);
	const end = width + 60;
	scenes.push({
		act: 'leave',
		length: Math.round((end - at) / (speed * 1.3)),
		from: at,
		to: end,
		gapFrom: gap,
		gapTo: gap,
		round: 0
	});
	const chase = Math.round((width - at + gap + TOSS + 20) / 2);
	pause('tree', TREE_WAKES + chase);
	pause('rest', 40 + Math.round(next() * 60));

	return {
		scenes,
		length: scenes.reduce((sum, scene) => sum + scene.length, 0),
		mirrored: next() < 0.5 && index > 0
	};
}

/** How far back the fox throws his tree. */
const TOSS = 23;
/** The abandoned tree starts running this long after the others left. */
const TREE_WAKES = 26;

/** Finds the scene playing at `tick` and how far along it is. */
export function sceneAt(show: Show, tick: number): { scene: Scene; tick: number } {
	for (const scene of show.scenes) {
		if (tick < scene.length) return { scene, tick };
		tick -= scene.length;
	}
	return { scene: show.scenes[show.scenes.length - 1], tick };
}

/** First tick of the given act, for still pictures and tests. */
export function startOf(show: Show, act: Act, round = 0): number {
	let tick = 0;
	for (const scene of show.scenes) {
		if (scene.act === act && scene.round === round) break;
		tick += scene.length;
	}
	return tick;
}

interface Light {
	x: number;
	y: number;
	color: string;
	phase: number;
}

export interface PixelScene {
	draw(ctx: CanvasRenderingContext2D, tick: number): void;
	/** A single picture for people who prefer no motion. */
	drawStill(ctx: CanvasRenderingContext2D): void;
}

export function createPixelScene(width: number, height: number): PixelScene {
	const cast = makeCast();
	const floor = height - FLOOR;
	const lights: Light[] = [];
	const chimney = { x: 0, y: 0 };
	const backdrop = paintBackdrop();

	const nextFlake = random(99);
	const flakes = Array.from({ length: Math.min(170, Math.round((width * height) / 420)) }, () => {
		const depth = nextFlake();
		return {
			x: nextFlake() * width,
			y: nextFlake() * height,
			fall: 0.5 + depth * 0.7,
			sway: 1 + nextFlake() * 3,
			phase: nextFlake() * 6.3,
			color: depth > 0.72 ? PALETTE.w : depth > 0.35 ? '#93a699' : '#4d6858'
		};
	});

	let current = { index: 0, start: 0, show: makeShow(width, 0) };

	function paintBackdrop(): Canvas {
		const [canvas, ctx] = makeCanvas(width, height);
		const next = random(5);
		const dot = (color: string, x: number, y: number, w = 1, h = 1) => {
			ctx.fillStyle = color;
			ctx.fillRect(Math.round(x), Math.round(y), w, h);
		};
		const strip = height - STRIP_HEIGHT;
		const wide = width > 200;

		dot(NIGHT, 0, 0, width, height);
		for (let i = 0; i < (width * height) / 700; i++) {
			const x = next() * width;
			const y = next() * (height - 24);
			dot(next() > 0.8 ? '#a9b7a4' : '#4d6858', x, y);
		}

		// Moon with a bite taken out, like a cookie.
		const moon = wide
			? { x: Math.round(width * 0.09), y: Math.round(height * 0.24), r: 9 }
			: { x: Math.round(width * 0.78), y: strip - 3, r: 5 };
		for (let y = -moon.r; y <= moon.r; y++) {
			for (let x = -moon.r; x <= moon.r; x++) {
				const inside = x * x + y * y <= moon.r * moon.r + 1;
				const bite = (x - moon.r * 0.7) ** 2 + (y + moon.r * 0.6) ** 2 < (moon.r * 0.75) ** 2;
				if (inside && !bite)
					dot(x + y > moon.r * 0.7 ? '#d9cfae' : '#f3e7bf', moon.x + x, moon.y + y);
			}
		}

		const ground = height - GROUND_HEIGHT;
		for (let x = 0; x < width; x++) {
			const hill = 7 + 4 * Math.sin(x / 23 + 1) + 3 * Math.sin(x / 11);
			dot(HILL, x, ground - hill, 1, hill + 2);
		}

		const tree = (x: number, size: number) => {
			const base = ground + 1;
			dot(PALETTE.b, x - 1, base - 3, 2, 3);
			let y = base - 3;
			for (let layer = 0; layer < 3; layer++) {
				const half = size - layer * 2;
				const rows = Math.round(size * 0.8);
				for (let row = 0; row < rows; row++) {
					const reach = Math.max(1, Math.round(half * (1 - row / (rows + 1))));
					dot(TREE, x - reach, y - row - 1, reach * 2);
					dot(TREE_EDGE, x - reach, y - row - 1);
					if (row === 0) {
						for (let i = -reach + 1; i < reach; i += 3) {
							const colors = [PALETTE.R, PALETTE.y, PALETTE.w];
							lights.push({
								x: x + i,
								y: y - 1 - ((i + reach) % 2),
								color: colors[Math.floor(next() * 3)],
								phase: Math.floor(next() * 16)
							});
						}
					}
					if (row === rows - 1) dot(PALETTE.W, x - reach, y - row - 1, reach * 2);
				}
				y -= Math.round(rows * 0.62);
			}
			const top = y - Math.round(size * 0.8) + Math.round(Math.round(size * 0.8) * 0.62) - 1;
			dot(PALETTE.y, x - 1, top - 2, 2, 4);
			dot(PALETTE.y, x - 2, top - 1, 4);
		};

		const house = (x: number) => {
			const base = ground + 1;
			dot(PALETTE.b, x, base - 11, 22, 11);
			for (let row = 1; row < 11; row += 3) dot(PALETTE.B, x, base - row, 22);
			for (let row = 0; row < 8; row++) {
				dot(PALETTE.w, x - 2 + row, base - 12 - row, 26 - row * 2);
				if (row < 2) dot(PALETTE.W, x - 2 + row, base - 12, 26 - row * 2);
			}
			dot('#6b4a3a', x + 16, base - 22, 4, 7);
			dot(PALETTE.w, x + 15, base - 23, 6, 1);
			chimney.x = x + 17;
			chimney.y = base - 25;
			dot(PALETTE.B, x + 2, base - 9, 8, 6);
			dot(PALETTE.y, x + 3, base - 8, 6, 4);
			dot(PALETTE.B, x + 5, base - 8, 1, 4);
			dot(PALETTE.r, x + 13, base - 8, 5, 8);
			dot(PALETTE.n, x + 14, base - 7, 3, 3);
			dot(PALETTE.r, x + 15, base - 6);
		};

		if (wide) {
			tree(Math.round(width * 0.05), 8);
			tree(Math.round(width * 0.11), 10);
			house(Math.round(width * 0.17));
			tree(Math.round(width * 0.27), 7);
			tree(Math.round(width * 0.74), 8);
			tree(Math.round(width * 0.87), 10);
			tree(Math.round(width * 0.94), 7);
		} else {
			tree(9, 8);
			house(Math.round(width * 0.17));
			tree(width - 11, 9);
			tree(width - 27, 6);
		}

		for (let x = 0; x < width; x++) {
			const bump = Math.round(Math.sin(x / 17) + Math.sin(x / 7) * 0.6);
			dot('#e3e6d9', x, ground - bump, 1, GROUND_HEIGHT + bump);
			dot(PALETTE.w, x, ground - bump);
		}
		for (let i = 0; i < width / 9; i++) {
			dot(PALETTE.W, next() * width, ground + 4 + next() * 5, 2 + Math.floor(next() * 5));
		}
		return canvas;
	}

	function drawShow(ctx: CanvasRenderingContext2D, show: Show, time: number) {
		const { scene, tick } = sceneAt(show, time);
		if (scene.act === 'rest') return;
		const { mirrored } = show;

		/** `x` is the middle of the sprite, `y` how far its feet are off the ground. */
		const put = (sprite: Sprite, x: number, y = 0, facing: Facing = 'right') =>
			sprite.draw(
				ctx,
				mirrored ? width - Math.round(x) : Math.round(x),
				floor - Math.round(y),
				mirrored === (facing === 'left') ? 'right' : 'left'
			);
		/** Symbols read the same in both directions. */
		const putSymbol = (sprite: Sprite, x: number, y: number) =>
			sprite.draw(ctx, mirrored ? width - x : x, floor - Math.round(y));
		const dot = (color: string, x: number, y: number, w = 1, h = 1) => {
			ctx.fillStyle = color;
			const left = mirrored ? width - x - w : x;
			ctx.fillRect(Math.round(left), floor - Math.round(y) - h, w, h);
		};

		const done = scene.length ? tick / scene.length : 1;
		const reindeer = Math.round(lerp(scene.from, scene.to, done));
		const tree = reindeer - Math.round(lerp(scene.gapFrom, scene.gapTo, done));
		const stride = Math.floor(tick / 2);
		/** Where the fox gave himself away. */
		const caught = show.scenes.find(({ act }) => act === 'surprise')!;
		const reveal = Math.round(caught.from) - Math.round(caught.gapFrom);

		/** The fox on tiptoe behind his tree. */
		const sneak = (walking: boolean) => {
			const lift = 4 + (walking ? stride % 2 : 0);
			put(cast.fox.wag[walking ? Math.round(Math.sin(tick / 2.5)) + 1 : 1], tree, lift - 3);
			put(cast.fox.feet[walking ? stride % 4 : 1], tree);
			put(cast.tree.plain, tree, lift);
			put(tick % 31 < 2 ? cast.tree.blink : cast.tree.eyes, tree, lift);
			put(cast.fox.paws, tree, lift);
		};
		/** Nothing to see here. Just a tree, with snow settling on it. */
		const innocent = (snow: number) => {
			put(cast.tree.plain, tree);
			cast.tree.ledges.forEach(({ x, y }, i) => {
				// Spreads the flakes instead of filling the tree from one side.
				const turn = ((i * 7) % cast.tree.ledges.length) / cast.tree.ledges.length;
				if (turn < snow) dot(PALETTE.w, tree + x, -y - 1);
			});
		};
		const puff = (x: number, age: number) => {
			if (age < 0 || age > 3) return;
			for (const side of [-1, 1]) {
				dot(PALETTE.w, x + side * (8 + age * 2) - 1, age, 2, 2);
				dot(PALETTE.W, x + side * (11 + age * 2), 0);
			}
		};

		switch (scene.act) {
			case 'walk': {
				sneak(true);
				put(cast.reindeer.walk[stride % 4], reindeer);
				break;
			}
			case 'look': {
				const turn = 9;
				const shrug = scene.length - 15;
				const resume = scene.length - 8;
				if (tick < turn - 1) {
					// One step too many: the fox notices late that he has stopped.
					sneak(tick < 4);
				} else {
					// The second time he forgets to pull in his tail.
					const hidden = scene.round === 2 ? 27 : turn;
					const out = TAIL_STEPS - Math.max(0, tick - hidden);
					if (out > 0) put(cast.fox.tail[out], tree);
					if (tick >= resume) {
						// Is the coast clear?
						const peek = Math.min(tick - resume, 3) / 3;
						put(cast.fox.head, tree + lerp(2, 10, peek));
					}
					innocent(clamp((tick - turn) / (shrug - turn)));
					puff(tree, tick - turn + 1);
				}

				const looking = tick >= turn && tick < shrug;
				// Leans in for a better look at that tail.
				const lean = scene.round === 2 && tick > 18 && tick < 36 ? 2 : 0;
				if (tick >= shrug && tick < scene.length - 5) {
					put(cast.reindeer.shrug, reindeer, tick % 4 < 2 ? 1 : 0);
				} else {
					put(cast.reindeer.stand, reindeer - lean, 0, looking ? 'left' : 'right');
				}
				if (tick > 3 && tick < shrug) {
					putSymbol(cast.question, reindeer + 15, 21 + (tick % 8 < 4 ? 0 : 1));
				}
				break;
			}
			case 'surprise': {
				const pop = 12;
				const love = 40;
				const facing = tick < 5 ? 'right' : 'left';
				const age = tick - pop;
				if (tick < pop) {
					put(cast.reindeer.stand, reindeer, 0, facing);
					putSymbol(cast.question, reindeer + 15, 21);
					sneak(false);
					break;
				}
				if (tick < love) {
					put(cast.reindeer.shock, reindeer, [2, 4, 5, 4, 2][age] ?? 0, facing);
				} else {
					put(cast.reindeer.cheer, reindeer, tick % 8 < 4 ? 0 : 1, facing);
				}
				tossedTree(age);
				put(cast.fox.wave[Math.floor(tick / 4) % 2], reveal, [3, 5, 6, 6, 5, 3][age] ?? 0);
				if (age < 14) putSymbol(cast.exclamation, reindeer + 16, 22);
				if (tick >= love) {
					const beat = tick % 8 < 2 ? 1 : 0;
					putSymbol(cast.heart, reindeer + 15, 21 + beat + clamp((tick - love) / 8) * 4);
				}
				break;
			}
			case 'leave': {
				tossedTree(99);
				put(cast.reindeer.happyWalk[stride % 4], reindeer);
				put(cast.fox.walk[stride % 4], tree);
				for (let i = 0; i < 3; i++) {
					const age = (tick + i * 6) % 18;
					if (tick > i * 6) putSymbol(cast.smallHeart, tree - 14 - age, 16 + age * 0.9);
				}
				break;
			}
			case 'tree': {
				// Everybody forgot the tree. The tree did not forget them.
				const x = reveal - TOSS;
				if (tick < TREE_WAKES) {
					put(cast.tree.plain, x);
					if (tick >= 12) put(tick % 7 < 2 ? cast.tree.blink : cast.tree.eyes, x);
				} else {
					const run = tick - TREE_WAKES;
					const step = x + run * 2;
					put(cast.tree.feet[run % 4], step);
					put(cast.tree.plain, step, 3 + (run % 2));
					put(cast.tree.eyes, step, 3 + (run % 2));
				}
				break;
			}
		}

		/** The tree, `age` ticks after the fox threw it over his shoulder. */
		function tossedTree(age: number) {
			const flight = 10;
			const t = Math.min(age + 1, flight);
			const height = (4 * 9 * t * (flight - t)) / flight ** 2;
			put(cast.tree.plain, reveal - (TOSS * t) / flight, height);
			puff(reveal - TOSS, age - flight + 1);
		}
	}

	function drawAt(ctx: CanvasRenderingContext2D, show: Show, time: number, tick: number) {
		ctx.drawImage(backdrop, 0, 0);
		for (const light of lights) {
			const on = (Math.floor(tick / 6) + light.phase) % 4 > 0;
			ctx.fillStyle = on ? light.color : TREE_EDGE;
			ctx.fillRect(light.x, light.y, 1, 1);
		}
		for (let i = 0; i < 3; i++) {
			const age = (tick / 3 + i * 5) % 15;
			ctx.fillStyle = age < 7 ? '#7f9185' : '#3f5a4a';
			const x = chimney.x + Math.sin(age / 2 + i) * 1.5 + age / 4;
			ctx.fillRect(Math.round(x), Math.round(chimney.y - age), age < 9 ? 2 : 1, age < 9 ? 2 : 1);
		}
		drawShow(ctx, show, time);
		for (const flake of flakes) {
			const y = Math.floor((flake.y + tick * flake.fall) % height);
			const x = flake.x + Math.sin(tick / 14 + flake.phase) * flake.sway;
			ctx.fillStyle = flake.color;
			ctx.fillRect(Math.round((x + width) % width), y, 1, 1);
		}
	}

	return {
		draw(ctx, tick) {
			if (tick < current.start) current = { index: 0, start: 0, show: makeShow(width, 0) };
			while (tick >= current.start + current.show.length) {
				const index = current.index + 1;
				current = {
					index,
					start: current.start + current.show.length,
					show: makeShow(width, index)
				};
			}
			drawAt(ctx, current.show, tick - current.start, tick);
		},
		drawStill(ctx) {
			const show = makeShow(width, 0);
			drawAt(ctx, show, startOf(show, 'look', 2) - 7, 40);
		}
	};
}
