/**
 * The pixel art scene behind the app: a gingerbread man on an evening walk,
 * followed by a present that is clearly up to something.
 *
 * Everything on screen is a pure function of the tick number, so any moment
 * can be drawn on its own. Distances are in scene pixels.
 */

export const TICKS_PER_SECOND = 10;
/** Height of the strip along the bottom where everything happens. */
export const STRIP_HEIGHT = 40;

const GROUND_HEIGHT = 9;
/** Feet stand this far above the bottom edge. */
const FLOOR = 5;

export const PALETTE = {
	k: '#0a140f',
	g: '#c9834a',
	G: '#97592b',
	w: '#f6f1e4',
	W: '#c3cec2',
	R: '#d13a45',
	r: '#a3222c',
	n: '#3f9f66',
	N: '#23633f',
	y: '#f4c95d',
	p: '#e9b48e',
	h: '#f08a91',
	b: '#5b3a29',
	B: '#42291d'
} as const;
type Ink = keyof typeof PALETTE;

const NIGHT = '#14271d';
const HILL = '#1a3326';
const TREE = '#1f4a33';
const TREE_EDGE = '#2b6143';

// One character is one pixel, a dot is transparent. All face right.

const GINGER_HEAD = `
....gggggg....
...gggggggg...
..gggggggggg..
..ggggkggkgg..
..ggggkggkgg..
..Gggggggggg..
..Ggggwggwgg..
...Ggggwwgg...`;
const GINGER_HAPPY_HEAD = `
....gggggg....
...gggggggg...
..gggggggggg..
..gggkkgkkgg..
..ggggggggggg.
..Gghgggggghg.
..Ggggwggwgg..
...Ggggwwgg...`;
const GINGER_SHOCK_HEAD = `
....gggggg....
...gggggggg...
..gggwwgwwgg..
..gggwkgwkgg..
..gggwwgwwgg..
..Gggggggggg..
..GggggkkGgg..
...Ggggkkgg...`;

const ARMS_SWING = `
....GggggG....
..ggggRgggggw.
.gggggggggg...
.w..GgRggg....
....Gggggg....`;
const ARMS_REST = `
....GggggG....
..ggggRggggg..
.ggGgggggGgg..
.w..GgRggg.w..
....Gggggg....`;
const ARMS_UP = `
.w..GggggG..w.
.gggggRgggggg.
...Gggggggg...
....GgRggg....
....Gggggg....`;

const LEGS_WIDE = `
....gggggg....
...ggg..ggg...
..ggg....ggg..
..ww......ww..`;
const LEGS_PASSING = `
....gggggg....
.....ggggg....
....gg.ggg....
...ww..www....`;
const LEGS_STAND = `
....gggggg....
....gg..gg....
....gg..gg....
....ww..ww....`;

const LID = `
....RRR....RRR....
...R..RR..RR..R...
....RRRrRRrRRR....
nnnnnnnRRRRnnnnnnn
nnnnnnnRRRRnnnnnnn
NNNNNNNrrrrNNNNNNN`;
const BOX = `
.nnnnnnRRRRnnnnnn.
.nnnnnnRRRRnnnnnn.
.nwnnnnRRRRnnnnwn.
.nnnnnnRRRRnnnnnn.
.nnnwnnRRRRnnwnnn.
.nnnnnnRRRRnnnnnn.
.nwnnnnRRRRnnnnwn.
.NnnnnnRRRRnnnnnN.
.NNNNNNrrrrNNNNNN.`;
const EYES_AHEAD = `
.kkwwwwkkkkwwwwkk.
.kkwwkkkkkkwwkkkk.
.kkwwwwkkkkwwwwkk.`;
const EYES_BACK = `
.kkwwwwkkkkwwwwkk.
.kkkkwwkkkkkkwwkk.
.kkwwwwkkkkwwwwkk.`;
const EYES_BLINK = `
.kkkkkkkkkkkkkkkk.
.kkwwwwkkkkwwwwkk.
.kkkkkkkkkkkkkkkk.`;
const FEET = [
	`
....bb......bb....
....bb......bb....
....bbbb....bbbb..`,
	`
.....bb...bb......
.....bb...bbbb....
.....bbbb.........`,
	`
......bb.bb.......
......bbbbb.......
.......bbbbbb.....`,
	`
.....bb...bb......
.....bbbb.bb......
..........bbbb....`
];
const FOOT = `
bb..
bb..
bbbb`;

const SANTA = `
......RRRRR.....
....RRRRRRRR....
.wwRRRRRRRRRR...
wwwwRRRRRRRRRR..
.ww.RRRRRRRRRR..
...wwwwwwwwwwww.
...wwwwwwwwwwww.
...kkkkkkkkkkkk.
...kpwkpppwkppk.
...kpwkpppwkppk.
.kkkkkkkkkkkkkk.
kk.kkwwwwwwwwkk.
..RRwwwwwwwwwwR.
..RRwwwwwwwwwWR.
..RRRwwwwwwwWRR.
..RRRRwwwwwWRRR.
..rRRRRwwWWRRRr.`;
const MITTEN = `
RRR.
RRwk
RRwk`;
const MISTLETOE = `
...RR...
..nRRn..
.nnnnnn.
nnnwwnnn
nn.wwwnn
n...w..n`;

const QUESTION = `
.www.
ww.ww
...ww
..ww.
..ww.
.....
..ww.`;
const EXCLAMATION = `
ww
ww
ww
ww
ww
..
ww`;
const HEART = `
.RR.RR.
RhRRRRR
RRRRRRR
.RRRRR.
..RRR..
...R...`;
const SMALL_HEART = `
R.R
RRR
.R.`;

type Canvas = HTMLCanvasElement;
export interface Sprite {
	width: number;
	height: number;
	right: Canvas;
	left: Canvas;
}

function makeCanvas(width: number, height: number): [Canvas, CanvasRenderingContext2D] {
	const canvas = document.createElement('canvas');
	canvas.width = width;
	canvas.height = height;
	return [canvas, canvas.getContext('2d')!];
}

/** Draws a character map once in both directions, with a dark outline. */
export function makeSprite(...maps: string[]): Sprite {
	const rows = maps.flatMap((map) => map.trim().split('\n'));
	const width = Math.max(...rows.map((row) => row.length));
	const height = rows.length;
	const paint = (mirrored: boolean) => {
		const [canvas, ctx] = makeCanvas(width + 2, height + 2);
		const each = (draw: (x: number, y: number, ink: Ink) => void) =>
			rows.forEach((row, y) =>
				[...row].forEach((ink, x) => {
					if (ink !== '.') draw(mirrored ? width - x : x + 1, y + 1, ink as Ink);
				})
			);
		ctx.fillStyle = PALETTE.k;
		each((x, y) => {
			ctx.fillRect(x - 1, y, 3, 1);
			ctx.fillRect(x, y - 1, 1, 3);
		});
		each((x, y, ink) => {
			ctx.fillStyle = PALETTE[ink];
			ctx.fillRect(x, y, 1, 1);
		});
		return canvas;
	};
	return { width, height, right: paint(false), left: paint(true) };
}

export function makeSprites() {
	return {
		walk: [LEGS_WIDE, LEGS_PASSING].map((legs) => makeSprite(GINGER_HEAD, ARMS_SWING, legs)),
		happyWalk: [LEGS_WIDE, LEGS_PASSING].map((legs) =>
			makeSprite(GINGER_HAPPY_HEAD, ARMS_UP, legs)
		),
		stand: makeSprite(GINGER_HEAD, ARMS_REST, LEGS_STAND),
		shrug: makeSprite(GINGER_HEAD, ARMS_UP, LEGS_STAND),
		shock: makeSprite(GINGER_SHOCK_HEAD, ARMS_UP, LEGS_STAND),
		happy: makeSprite(GINGER_HAPPY_HEAD, ARMS_REST, LEGS_STAND),
		cheer: makeSprite(GINGER_HAPPY_HEAD, ARMS_UP, LEGS_STAND),
		lid: makeSprite(LID),
		box: makeSprite(BOX),
		eyesAhead: makeSprite(EYES_AHEAD),
		eyesBack: makeSprite(EYES_BACK),
		eyesBlink: makeSprite(EYES_BLINK),
		feet: FEET.map((map) => makeSprite(map)),
		foot: makeSprite(FOOT),
		santa: makeSprite(SANTA),
		mitten: makeSprite(MITTEN),
		mistletoe: makeSprite(MISTLETOE),
		question: makeSprite(QUESTION),
		exclamation: makeSprite(EXCLAMATION),
		heart: makeSprite(HEART),
		smallHeart: makeSprite(SMALL_HEART)
	};
}
type Sprites = ReturnType<typeof makeSprites>;

export const GINGER_WIDTH = 14;
export const GINGER_HEIGHT = 17;
export const BOX_WIDTH = 18;
export const BOX_HEIGHT = 9;
export const FEET_HEIGHT = 3;
export const PEEK = 3;

/** Small repeatable random generator (mulberry32). */
export function random(seed: number) {
	return () => {
		seed = (seed + 0x6d2b79f5) | 0;
		let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
	};
}

export const clamp = (value: number) => Math.min(1, Math.max(0, value));

export type Act = 'walk' | 'look' | 'surprise' | 'leave' | 'lid' | 'rest';
interface Scene {
	act: Act;
	length: number;
	/** Position of the gingerbread man, and the space between him and the present. */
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
	let at = -GINGER_WIDTH - 2;
	let gap = 14 * wide;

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
	walk(0.36 * width + wobble(), 13 * wide);
	pause('look', 34 + Math.round(next() * 8), 1);
	walk(0.5 * width + wobble(), 9 * wide);
	pause('look', 46, 2);
	walk(0.64 * width + wobble() / 2, 4);
	pause('surprise', 74);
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
	const lidWalk = Math.round((width - at + 60) / 2);
	pause('lid', 26 + lidWalk);
	pause('rest', 40 + Math.round(next() * 60));

	return {
		scenes,
		length: scenes.reduce((sum, scene) => sum + scene.length, 0),
		mirrored: next() < 0.5 && index > 0
	};
}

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
	const sprites = makeSprites();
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
		const mirrored = show.mirrored;

		/** `y` is the height of the sprite's bottom edge above the floor. */
		const put = (sprite: Sprite, x: number, y = 0, lookBack = false, symbol = false) => {
			const left = mirrored ? width - x - sprite.width : x;
			const image = mirrored !== lookBack && !symbol ? sprite.left : sprite.right;
			ctx.drawImage(image, Math.round(left) - 1, floor - Math.round(y) - sprite.height - 1);
		};
		const dot = (color: string, x: number, y: number, w = 1, h = 1) => {
			ctx.fillStyle = color;
			const left = mirrored ? width - x - w : x;
			ctx.fillRect(Math.round(left), floor - Math.round(y) - h, w, h);
		};

		const done = scene.length ? tick / scene.length : 1;
		const ginger = scene.from + (scene.to - scene.from) * done;
		const gap = scene.gapFrom + (scene.gapTo - scene.gapFrom) * done;
		const box = Math.round(ginger) - Math.round(gap) - BOX_WIDTH;
		const stride = Math.floor(tick / 3);
		/** Where the present stood when it gave itself away. */
		const reveal = Math.round(show.scenes.find((s) => s.act === 'surprise')!.from) - 4 - BOX_WIDTH;

		/** The present on tiptoe, with the lid lifted just enough to see. */
		const sneak = (eyes: Sprite) => {
			const lift = FEET_HEIGHT + (stride % 2);
			put(sprites.feet[stride % 4], box, lift % 2 ? 0 : 1);
			put(sprites.box, box, lift);
			put(eyes, box, lift + BOX_HEIGHT);
			put(sprites.lid, box, lift + BOX_HEIGHT + PEEK);
		};
		/** Nothing to see here. Just a present, with snow settling on it. */
		const innocent = (snow: number, peek = 0) => {
			put(sprites.box, box);
			if (peek) put(sprites.eyesAhead, box, BOX_HEIGHT);
			const top = BOX_HEIGHT + peek;
			put(sprites.lid, box, top);
			for (let i = 0; i < BOX_WIDTH; i++) {
				// Spreads the flakes over the lid instead of filling it from one side.
				if (((i * 7) % BOX_WIDTH) / BOX_WIDTH < snow) dot(PALETTE.w, box + i, top + 3);
				if (((i * 5) % BOX_WIDTH) / BOX_WIDTH < snow - 0.55) dot(PALETTE.w, box + i, top + 4);
			}
		};
		const puff = (age: number) => {
			if (age < 0 || age > 3) return;
			for (const side of [-1, 1]) {
				const x = side < 0 ? box - 2 - age * 2 : box + BOX_WIDTH + age * 2;
				dot(PALETTE.w, x, age, 2, 2);
				dot(PALETTE.W, x + side * 2, 0, 1, 1);
			}
		};
		const above = (sprite: Sprite, x: number, y: number) =>
			put(sprite, x + (GINGER_WIDTH - sprite.width) / 2, y, false, true);

		switch (scene.act) {
			case 'walk': {
				sneak(tick % 31 < 2 ? sprites.eyesBlink : sprites.eyesAhead);
				put(sprites.walk[stride % 2], ginger, stride % 2);
				break;
			}
			case 'look': {
				const turn = 9;
				const shrug = scene.length - 13;
				const resume = scene.length - 5;
				if (tick < turn - 1) {
					// One step too many: it notices late that he has stopped.
					if (tick < 3) sneak(sprites.eyesAhead);
					else sneakStill(sprites.eyesAhead);
				} else if (tick < resume) {
					innocent(clamp((tick - turn) / (shrug - turn)));
					puff(tick - turn + 1);
					if (scene.round === 2) {
						// Forgot to pull in a foot.
						const out = tick < 26 ? 5 : 5 - (tick - 26);
						if (out > 0) {
							ctx.save();
							ctx.beginPath();
							const edge = mirrored ? 0 : box + BOX_WIDTH;
							ctx.rect(edge, 0, mirrored ? width - box - BOX_WIDTH : width, height);
							ctx.clip();
							put(sprites.foot, box + BOX_WIDTH - 5 + out, 0);
							ctx.restore();
						}
					}
				} else {
					innocent(0.4, PEEK);
				}

				const looking = tick >= turn && tick < shrug;
				// Leans in for a better look at that foot.
				const lean = scene.round === 2 && tick > 18 && tick < 34 ? 2 : 0;
				if (tick >= shrug && tick < scene.length - 4) {
					put(sprites.shrug, ginger, tick % 4 < 2 ? 1 : 0);
				} else {
					put(sprites.stand, ginger - lean, 0, looking);
				}
				if (tick > 3 && tick < shrug) {
					above(sprites.question, ginger - lean, GINGER_HEIGHT + 3 + (tick % 8 < 4 ? 0 : 1));
				}
				break;
			}
			case 'surprise': {
				const pop = 12;
				if (tick < pop) {
					sneakStill(tick < 6 ? sprites.eyesAhead : sprites.eyesBlink);
				} else {
					santaBox(box, clamp((tick - pop + 1) / 3), clamp((tick - pop - 4) / 5), 0);
					put(sprites.lid, ...lidFlight(tick - pop));
				}
				const love = 38;
				const hop = tick >= pop && tick < pop + 6 ? [2, 4, 5, 4, 2, 0][tick - pop] : 0;
				if (tick < 5) put(sprites.stand, ginger);
				else if (tick < pop) put(sprites.stand, ginger, 0, true);
				else if (tick < love) put(sprites.shock, ginger, hop, true);
				else put(sprites.happy, ginger, tick % 8 < 4 ? 0 : 1, true);

				if (tick >= 5 && tick < pop) above(sprites.question, ginger, GINGER_HEIGHT + 3);
				if (tick >= pop && tick < pop + 13) {
					put(sprites.exclamation, ginger + GINGER_WIDTH + 1, GINGER_HEIGHT - 2, false, true);
				}
				if (tick >= love) {
					const beat = tick % 8 < 2 ? 1 : 0;
					put(
						sprites.heart,
						ginger + GINGER_WIDTH,
						14 + beat + clamp((tick - love) / 8) * 4,
						false,
						true
					);
				}
				break;
			}
			case 'leave': {
				put(sprites.lid, ...lidFlight(99));
				santaBox(box, 1, 1, FEET_HEIGHT + (stride % 2));
				put(sprites.feet[stride % 4], box);
				put(sprites.happyWalk[stride % 2], ginger, stride % 2);
				for (let i = 0; i < 3; i++) {
					const age = (tick + i * 6) % 18;
					if (tick > i * 6) put(sprites.smallHeart, box - 3 - age, 12 + age * 0.9, false, true);
				}
				break;
			}
			case 'lid': {
				// Everybody forgot the lid. The lid did not forget them.
				const [x, y] = lidFlight(99);
				const wake = 12;
				if (tick < wake) {
					put(sprites.lid, x, y);
				} else if (tick < 24) {
					put(
						tick % 6 < 1 ? sprites.eyesBlink : tick < 18 ? sprites.eyesBack : sprites.eyesAhead,
						x,
						y
					);
					put(sprites.lid, x, y + PEEK);
				} else {
					const run = Math.floor((tick - 24) / 2);
					const step = x + (tick - 24) * 2;
					put(sprites.feet[run % 4], step);
					put(sprites.eyesAhead, step, FEET_HEIGHT + (run % 2));
					put(sprites.lid, step, FEET_HEIGHT + (run % 2) + PEEK);
				}
				break;
			}
		}

		function sneakStill(eyes: Sprite) {
			put(sprites.feet[0], box);
			put(sprites.box, box, FEET_HEIGHT);
			put(eyes, box, FEET_HEIGHT + BOX_HEIGHT);
			put(sprites.lid, box, FEET_HEIGHT + BOX_HEIGHT + PEEK);
		}

		/** Where the lid is, `age` ticks after it popped off. */
		function lidFlight(age: number): [number, number] {
			const t = Math.min(age + 1, 12);
			return [reveal - t * 1.9, Math.max(0, 14 + 4.2 * t - 0.45 * t * t)];
		}

		/** Santa in his mask, `rise` out of the box, fishing with mistletoe. */
		function santaBox(x: number, rise: number, cast: number, lift: number) {
			const visible = Math.round(sprites.santa.height * rise);
			const rim = lift + BOX_HEIGHT;
			ctx.save();
			ctx.beginPath();
			ctx.rect(0, 0, width, floor - rim);
			ctx.clip();
			put(sprites.santa, x + 1, rim + visible - sprites.santa.height);
			ctx.restore();
			put(sprites.box, x, lift);
			if (rise < 1 || cast <= 0) return;

			// A candy cane as fishing rod, with the catch above his head.
			const hand = x + BOX_WIDTH - 2;
			const reach = Math.round(14 * cast);
			for (let i = 0; i <= reach; i++) {
				const y = rim + 4 + Math.round(Math.sqrt(i / 14) * 15);
				dot(PALETTE.k, hand + i, y - 1, 1, 4);
			}
			for (let i = 0; i <= reach; i++) {
				const y = rim + 4 + Math.round(Math.sqrt(i / 14) * 15);
				dot(i % 4 < 2 ? PALETTE.w : PALETTE.R, hand + i, y, 1, 2);
			}
			put(sprites.mitten, hand - 2, rim + 2);
			if (cast === 1) {
				put(sprites.mistletoe, hand + 10 + Math.round(Math.sin(tick / 3)), rim + 11);
			}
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
