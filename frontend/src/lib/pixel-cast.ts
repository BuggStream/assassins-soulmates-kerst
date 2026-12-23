/** The characters of the pixel art scenes. All of them face right. */

import { Drawing, INK, RAMPS, Sprite, lerp } from './pixel-paint.ts';

type Mood = 'open' | 'happy' | 'wide' | 'sad';

function eye(drawing: Drawing, x: number, y: number, mood: Mood) {
	const colors = { k: INK, w: '#ffffff', b: '#5a3a34' };
	if (mood === 'happy') drawing.map(['.k.', 'k.k'], x - 1, y + 1, colors);
	else if (mood === 'wide')
		drawing.map(['.www.', 'wwwww', 'wwkww', 'wwkww', '.www.'], x - 1, y - 1, colors);
	else if (mood === 'sad') drawing.map(['wk', 'kk', 'kk'], x, y + 1, colors);
	else drawing.map(['wk', 'kk', 'kk', 'kb'], x, y, colors);
}

/** Where the legs are in the four steps of a walk, and how high each foot is. */
const SWING = [1, 0, -1, 0];
const LIFT_FRONT = [0, 0, 0, 2];
const LIFT_BACK = [0, 2, 0, 0];

const SIDES = [-1, 1];

type ReindeerPose = 'walk' | 'sadWalk' | 'stand' | 'sad' | 'shrug' | 'shock' | 'cheer';
const MOODS: Partial<Record<ReindeerPose, Mood>> = {
	shock: 'wide',
	cheer: 'happy',
	sad: 'sad',
	sadWalk: 'sad'
};

/** `step` is the step of a walk, or how deep it sighs when it is sad. */
function reindeer(drawing: Drawing, pose: ReindeerPose, step = 0) {
	const { fur, cream, hoof, antler, red, green } = RAMPS;
	const walking = pose === 'walk' || pose === 'sadWalk';
	const mood = MOODS[pose] ?? 'open';
	const sad = mood === 'sad';
	const armsUp = !walking && !sad && pose !== 'stand';
	const swing = walking ? SWING[step] : 0;
	const up = walking && step % 2 ? 1 : 0;

	const leg = (x: number, forward: number, lift: number) =>
		drawing.part((part) => {
			part.limb([x, -7 - up], [x + forward * 3.5, -2 - lift], 2, fur, 1.9);
			part.recolor((_, y) => y >= -2 - lift && hoof[2]);
		});
	leg(-2.8, -swing, walking ? LIFT_BACK[step] : 0);
	leg(2.8, swing, walking ? LIFT_FRONT[step] : 0);

	const arm = (side: number, forward: number) =>
		drawing.part((part) => {
			const x = side * (armsUp ? 9 : walking ? 5 : 7) + (armsUp ? 0 : forward * 3);
			const y = (armsUp ? -16 : -7) - up;
			part.limb([side * 4, -12 - up], [x, y], 1.9, fur);
			part.recolor((_, py) => (armsUp ? py <= y - 1 : py >= y) && hoof[2]);
		});
	drawing.part((tail) => tail.oval(-6.5, -8 - up, 2, 2, cream));
	arm(-1, swing);
	drawing.part((body) => {
		body.oval(0, -9.5 - up, 6, 5.4, fur);
		body.oval(1.2, -8.8 - up, 3.6, 4, cream);
	});
	arm(1, -swing);

	const head = -18.5 - up + (sad ? (walking ? 1 : step) : 0);
	for (const side of SIDES) {
		drawing.part((part) => {
			part.limb([side * 3.4, head - 5], [side * 6.5, head - 11.5], 0.9, antler);
			part.limb([side * 5, head - 8.4], [side * 9, head - 9.5], 0.8, antler);
			part.limb([side * 5.5, head - 10], [side * 3.4, head - 12.5], 0.8, antler);
		});
	}
	for (const side of SIDES) {
		drawing.part((ear) => {
			const hang = sad ? 4.5 : 0;
			ear.limb([side * 6, head - 3.4 + hang / 4], [side * 9.5, head - 4.2 + hang], 1.7, fur, 1.1);
			ear.dot(side < 0 ? -9 : 8, head - 4 + hang, '#e6a08c');
		});
	}
	drawing.part((part) => part.oval(0, head, 7, 6.4, fur));
	drawing.part((muzzle) => muzzle.oval(2.4, head + 3.4, 4.8, 2.9, cream));
	eye(drawing, -2, head - 3.5, mood);
	eye(drawing, 4, head - 3.5, mood);
	if (sad) {
		// Eyebrows that slope down on the outside.
		drawing.map(['..k', 'kk.'], -3, head - 5.5, { k: RAMPS.fur[0] });
		drawing.map(['k..', '.kk'], 4, head - 5.5, { k: RAMPS.fur[0] });
	}
	drawing.part((nose) => {
		nose.oval(3, head + 2.5, 2, 1.6, red);
		nose.dot(2, head + 1.4, '#ffd9d2');
	});
	const mouth = '#8a5a48';
	if (mood === 'wide') drawing.map(['kk'], 2, head + 5, { k: INK });
	else if (sad) drawing.map(['.kk.', 'k..k'], 1, head + 4.5, { k: INK });
	else drawing.map(['kkk'], 1.5, head + 4.6, { k: mouth });
	drawing.part((scarf) => {
		// It hangs lower on a sad reindeer, to leave the frown visible.
		const y = -12 - up + (sad ? 1.6 : 0);
		scarf.limb([-4.6, y], [4.6, y], 1.4, green);
		// Its end flutters behind him when he walks, unless he is sad.
		if (walking && !sad) scarf.limb([-4, y + 0.5], [-8.5, y + 1.5 + (step % 2)], 1.2, green, 1.5);
		else scarf.limb([-4, y + 0.5], [-5, y + 5], 1.2, green, 1.5);
	});
}

function foxHead(drawing: Drawing, x: number, y: number, mood: Mood) {
	const { fox, cream } = RAMPS;
	const inner = [fox[0], '#5a2a1c', '#5a2a1c', '#5a2a1c'] as const;
	for (const side of SIDES) {
		drawing.part((ear) => {
			ear.polygon(
				[
					[x + side * 1.6, y - 4],
					[x + side * 6.4, y - 10.5],
					[x + side * 6.8, y - 2]
				],
				fox
			);
			ear.polygon(
				[
					[x + side * 3.4, y - 4.4],
					[x + side * 5.6, y - 8],
					[x + side * 5.8, y - 3.4]
				],
				inner
			);
		});
	}
	drawing.part((head) => {
		head.oval(x, y, 7, 5.6, fox);
		head.polygon(
			[
				[x - 7, y + 0.4],
				[x, y + 2],
				[x + 2, y + 2],
				[x + 7, y + 0.4],
				[x + 5, y + 5],
				[x + 1, y + 6.2],
				[x - 5, y + 5]
			],
			cream
		);
	});
	eye(drawing, x - 3, y - 3, mood);
	eye(drawing, x + 3, y - 3, mood);
	drawing.map(['kkk', '.k.'], x, y + 2, { k: INK });
}

/** Like the printed cards: a heading and two lines of mission, sealed with wax. */
const CARD = [
	'cccccccc',
	'ciiiiccc',
	'cccccccc',
	'cllllllc',
	'cllllccc',
	'ccccchRc',
	'ccccRRRR',
	'ccccRRRr',
	'sssssRrs'
];
const CARD_COLORS = {
	c: '#fffaf0',
	s: '#d9d3c4',
	i: INK,
	l: '#a39a86',
	R: RAMPS.red[2],
	h: RAMPS.red[3],
	r: RAMPS.red[1]
};

/** The fox without its tree, with both arms up. `step` is null when it stands. */
function fox(drawing: Drawing, step: number | null, wave: number, withCard: boolean) {
	const { fox: coat, cream } = RAMPS;
	const paw = coat[0];
	const swing = step === null ? 0 : SWING[step];
	const up = step !== null && step % 2 ? 1 : 0;

	drawing.part((tail) => {
		tail.limb([-4, -5 - up], [-9, -9 - up - wave], 2, coat, 3);
		tail.limb([-9, -9 - up - wave], [-10, -14 - up - wave], 2.8, coat, 1.4);
		tail.recolor((_, y) => y < -12 - up - wave && cream[2]);
	});
	const leg = (x: number, forward: number, lift: number) =>
		drawing.part((part) => {
			part.limb([x, -5 - up], [x + forward * 3, -1.8 - lift], 1.7, coat);
			part.recolor((_, y) => y >= -3 - lift && paw);
		});
	leg(-2.5, -swing, step === null ? 0 : LIFT_BACK[step]);
	leg(2.5, swing, step === null ? 0 : LIFT_FRONT[step]);
	drawing.part((body) => {
		body.oval(0, -8 - up, 5, 5, coat);
		body.oval(0.6, -7.4 - up, 2.8, 4, cream);
	});
	foxHead(drawing, 0, -17 - up, 'happy');
	// Before the arms, so that a paw holds it by the corner.
	if (withCard) {
		drawing.part((card) => card.map(CARD, 8, -25 - up - wave * 2, CARD_COLORS, '#4a3420'));
	}
	for (const side of SIDES) {
		drawing.part((arm) => {
			const y = -15 - up - (side > 0 ? wave : 1 - wave) * 2;
			arm.limb([side * 4, -10 - up], [side * 9, y], 1.6, coat);
			arm.recolor((_, py) => py <= y && paw);
		});
	}
}

/** The tail beside the tree, from pulled in (0) to all the way out (1). */
function foxTail(drawing: Drawing, out: number, wag: number) {
	const { fox: coat, cream } = RAMPS;
	const middle = [lerp(-4, -11, out), lerp(-5, -8, out) + wag] as const;
	const tip = [lerp(-5, -15, out), lerp(-5, -13, out) + wag] as const;
	drawing.part((tail) => {
		tail.limb([-4, -6], middle, 2, coat, 3.2);
		tail.limb(middle, tip, 3, coat, 1.6);
		tail.recolor((x, y) => Math.hypot(x + 0.5 - tip[0], y + 0.5 - tip[1]) < 3.4 && cream[2]);
	});
}

/** Two feet on tiptoe, in one of four steps. */
function feet(drawing: Drawing, step: number, ramp: typeof RAMPS.fox | typeof RAMPS.fur) {
	for (const side of SIDES) {
		const phase = side < 0 ? step : (step + 2) % 4;
		const x = side * 4 + [2, 0, -2, 0][phase];
		const lift = phase === 3 ? 2 : 0;
		drawing.part((foot) => {
			foot.limb([side * 4, -4 - lift], [x, -2 - lift], 1.3, ramp);
			foot.oval(x + 1, -1.2 - lift, 2.7, 1.5, ramp);
		});
	}
}

const BRANCHES = [
	{ y: -4, reach: 10.5, height: 9 },
	{ y: -11, reach: 8.5, height: 8 },
	{ y: -17.5, reach: 6, height: 8 }
];
const BAUBLES = [
	{ x: -6, y: -6, ramp: RAMPS.red },
	{ x: 4, y: -5, ramp: RAMPS.gold },
	{ x: -3, y: -12, ramp: RAMPS.gold },
	{ x: 5, y: -13, ramp: RAMPS.red },
	{ x: -1, y: -7, ramp: RAMPS.white },
	{ x: 1, y: -19, ramp: RAMPS.red }
];

/** A Santa hat with its tip hanging down on the right. */
const HAT = [
	'....hhRR....',
	'...hRRRRRr..',
	'..hRRRRrRRr.',
	'..hRRRRr.rRr',
	'.hRRRRRRr.ww',
	'.RRRRRRRr.ws',
	'wwwwwwwwws..',
	'wwwwwwwwss..'
];

/** A thin layer of snow on top, a bit thicker here and there. */
function snowOn(branch: Drawing) {
	const tops = new Map<number, number>();
	for (const { x, y } of branch.pixels.values()) tops.set(x, Math.min(y, tops.get(x) ?? y));
	branch.recolor((x, y) => {
		const depth = y - tops.get(x)!;
		const snowy = depth === 0 || (depth === 1 && x % 3 !== 0);
		return snowy && (x < 0 ? RAMPS.white[3] : RAMPS.white[1]);
	});
}

function tree(drawing: Drawing) {
	const { fur, pine, red, white } = RAMPS;
	drawing.part((trunk) => trunk.limb([0, -4], [0, -1.6], 1.8, fur));
	BRANCHES.forEach(({ y, reach, height }, layer) =>
		drawing.part((part) => {
			// The lower edge is ragged, like the tips of the branches.
			const hem: [number, number][] = [];
			for (let x = reach; x >= -reach; x -= 2) hem.push([x, y + (hem.length % 2 ? 1.6 : 0)]);
			part.polygon([[0, y - height - 0.6], ...hem], pine, (px, py) => {
				const up = (y - py) / height;
				const side = px / (reach * Math.max(0.2, 1 - up));
				return up > 0.5 && px < 0 ? 0.7 : up < 0.1 || side > 0.55 ? -0.6 : 0;
			});
			const needles = Math.sin((layer + 1) * 12.9);
			part.recolor((px, py) => Math.sin(px * 31.7 + py * 17.3 + needles) > 0.94 && pine[3]);
			snowOn(part);
		})
	);
	for (const { x, y, ramp } of BAUBLES) {
		drawing.part((bauble) =>
			bauble.map(['ab', 'bc'], x, y, { a: ramp[3], b: ramp[2], c: ramp[1] }, ramp[0])
		);
	}
	drawing.part((hat) => {
		hat.map(HAT, -5, -30, { h: red[3], R: red[2], r: red[1] }, red[0]);
		hat.map(HAT, -5, -30, { w: white[2], s: white[1] }, white[0]);
	});
}

/** Eyes in the dark between the branches. */
function treeEyes(drawing: Drawing, open: boolean) {
	const colors = { w: '#fff7d6', k: '#10151a' };
	const rows = open ? ['.ww.', 'wwkk', 'wwkk', '.ww.'] : ['', '', 'wwww'];
	drawing.part((dark) => {
		for (const x of [-2, 4]) dark.oval(x, -10, 3.4, 3.2, RAMPS.hoof);
		dark.recolor(() => RAMPS.hoof[1]);
	});
	for (const x of [-4, 2]) drawing.map(rows, x, -12, colors);
}

function pawsOnTree(drawing: Drawing) {
	for (const x of [-8.5, 9]) drawing.part((paw) => paw.oval(x, -6, 2, 1.7, RAMPS.fox));
}

const QUESTION = ['.www.', 'ww.ww', '...ww', '..ww.', '..ww.', '.....', '..ww.'];
const EXCLAMATION = ['yy', 'yy', 'yy', 'yy', '..', 'yy'];
const SYMBOL_COLORS = { w: '#fffaf0', y: '#f4c95d' };

/** A sprite with its middle at the bottom of a character map. */
export const mapSprite = (rows: string[], colors: Record<string, string>) =>
	new Sprite((drawing) => drawing.map(rows, -Math.floor(rows[0].length / 2), -rows.length, colors));

const STEPS = [0, 1, 2, 3];
/** How far the tail sticks out, in the order of `cast.tail`. */
export const TAIL_STEPS = 4;

export function makeCast() {
	const reindeerIn = (pose: ReindeerPose, step?: number) =>
		new Sprite((drawing) => reindeer(drawing, pose, step));
	return {
		reindeer: {
			walk: STEPS.map((step) => reindeerIn('walk', step)),
			sadWalk: STEPS.map((step) => reindeerIn('sadWalk', step)),
			stand: reindeerIn('stand'),
			sigh: [0, 1].map((depth) => reindeerIn('sad', depth)),
			shrug: reindeerIn('shrug'),
			shock: reindeerIn('shock'),
			cheer: reindeerIn('cheer')
		},
		fox: {
			walk: STEPS.map((step) => new Sprite((drawing) => fox(drawing, step, step >> 1, true))),
			showCard: [0, 1].map((wave) => new Sprite((drawing) => fox(drawing, null, wave, true))),
			cheer: [0, 1].map((wave) => new Sprite((drawing) => fox(drawing, null, wave, false))),
			head: new Sprite((drawing) => foxHead(drawing, 0, -12, 'open')),
			feet: STEPS.map((step) => new Sprite((drawing) => feet(drawing, step, RAMPS.fox))),
			paws: new Sprite(pawsOnTree),
			/** Wagging while it walks. */
			wag: [-1, 0, 1].map((wag) => new Sprite((drawing) => foxTail(drawing, 1, wag))),
			tail: Array.from(
				{ length: TAIL_STEPS + 1 },
				(_, i) => new Sprite((drawing) => foxTail(drawing, i / TAIL_STEPS, 0))
			)
		},
		tree: {
			plain: new Sprite(tree),
			eyes: new Sprite((drawing) => treeEyes(drawing, true)),
			blink: new Sprite((drawing) => treeEyes(drawing, false)),
			feet: STEPS.map((step) => new Sprite((drawing) => feet(drawing, step, RAMPS.fur)))
		},
		question: mapSprite(QUESTION, SYMBOL_COLORS),
		exclamation: mapSprite(EXCLAMATION, SYMBOL_COLORS)
	};
}
export type Cast = ReturnType<typeof makeCast>;
