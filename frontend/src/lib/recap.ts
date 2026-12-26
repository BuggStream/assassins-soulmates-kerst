/** Turns a finished game into the scenes of its replay. */

import type { Recap } from './types.ts';

/** Players are given by their place in the circle, like in {@link Recap}. */
interface Hunt {
	/** Unknown for a swapped mission: whoever had it may have been caught since. */
	hunter?: number;
	victim: number;
	mission: string;
	/** Which elimination this is part of. Missing for what is still in play at the end. */
	step?: number;
}

export type Scene = {
	/** Who is still in when the scene starts, in hunting order. */
	ring: number[];
} & (
	| { kind: 'start' | 'finale' }
	/** There can be two of these, see {@link makeScenes}. */
	| { kind: 'awards'; awards: Award[] }
	/** A mission that turned out too hard. The one it was swapped for comes next. */
	| ({ kind: 'swap' } & Hunt)
	/** The victim is out at the end of these two. */
	| ({ kind: 'kill' | 'stop'; hunter: number } & Hunt)
	/** A mission still in play at the end. Whoever is left alone is their own hunter. */
	| ({ kind: 'unfinished'; hunter: number } & Hunt)
);

/** The awards get two scenes with `splitAwards`, for when they don't fit on one screen. */
export function makeScenes(recap: Recap, splitAwards = false): Scene[] {
	let ring = recap.circle.map((_, place) => place);
	const scenes: Scene[] = [{ kind: 'start', ring }];
	const addHunt = (kind: 'kill' | 'stop' | 'unfinished', victim: number, step?: number) => {
		const hunter = ring[(ring.indexOf(victim) + ring.length - 1) % ring.length];
		const { missions } = recap.circle[victim];
		missions.forEach((mission, index) => {
			const hunt = { ring, victim, mission, step };
			const last = index === missions.length - 1;
			scenes.push(last ? { kind, hunter, ...hunt } : { kind: 'swap', ...hunt });
		});
	};

	for (const [index, { victim, killer }] of recap.steps.entries()) {
		addHunt(killer === null ? 'stop' : 'kill', victim, index + 1);
		ring = ring.filter((player) => player !== victim);
	}
	for (const player of ring) addHunt('unfinished', player);
	const awards = makeAwards(recap);
	const half = splitAwards ? Math.ceil(awards.length / 2) : awards.length;
	for (const part of [awards.slice(0, half), awards.slice(half)]) {
		if (part.length > 0) scenes.push({ kind: 'awards', ring, awards: part });
	}
	scenes.push({ kind: 'finale', ring });
	return scenes;
}

export interface Award {
	kind:
		| 'streak'
		| 'chain'
		| 'bigFish'
		| 'elusive'
		| 'persistent'
		| 'quiet'
		| 'truce'
		| 'shortLived'
		| 'lateBloomer'
		| 'hardTarget';
	/**
	 * For a chain, everybody caught the next one in this list. For a truce, everybody
	 * had the next one as their first target.
	 */
	players: number[];
	/**
	 * Kills in a row, kills of the big fish, hunters outlasted, earlier holders of the
	 * card, players in the truce, kills of the short-lived or late player, or swaps.
	 */
	count: number;
}

/** An award that this many players share says little. */
const MAX_SHARED = 3;
/** Two in a row happens in nearly every game. */
const MIN_CHAIN = 3;
const MIN_TRUCE = 3;

export function makeAwards({ circle, steps }: Recap): Award[] {
	const awards: Award[] = [];
	const give = (kind: Award['kind'], players: number[], count = 0) => {
		const unique = [...new Set(players)];
		if (unique.length > 0 && unique.length <= MAX_SHARED) {
			awards.push({ kind, players: unique, count });
		}
	};
	const everyone = circle.map((_, place) => place);
	const kills = steps.flatMap(({ victim, killer }) =>
		killer === null ? [] : [{ victim, killer }]
	);
	const score = (player: number) => kills.filter(({ killer }) => killer === player).length;

	let run = 0;
	const runs = kills.map(({ killer }, index) => {
		run = killer === kills[index - 1]?.killer ? run + 1 : 1;
		return { killer, run };
	});
	const longest = Math.max(0, ...runs.map((r) => r.run));
	if (longest >= 2) {
		give(
			'streak',
			runs.filter((r) => r.run === longest).map((r) => r.killer),
			longest
		);
	}

	// Every hunter in a chain is the next one to be caught.
	let chain: typeof kills = [];
	let best = chain;
	for (const kill of kills) {
		chain = chain.at(-1)?.killer === kill.victim ? [...chain, kill] : [kill];
		if (chain.length > best.length) best = chain;
	}
	if (best.length >= MIN_CHAIN) {
		const caught = best.map(({ victim }) => victim);
		const players = [...caught, best[best.length - 1].killer].reverse();
		awards.push({ kind: 'chain', players, count: best.length });
	}

	const biggest = Math.max(0, ...kills.map(({ victim }) => score(victim)));
	if (biggest >= 2) {
		give(
			'bigFish',
			kills.filter(({ victim }) => score(victim) === biggest).map(({ killer }) => killer),
			biggest
		);
	}

	const outlasted = circle.map(() => 0);
	/** How many hunters lost the card about this player, also by stopping. */
	const passedOn = circle.map(() => 0);
	/** Kills with a card that others had before, and how many of them. */
	const takenOver: { killer: number; holders: number }[] = [];
	let ring = everyone;
	for (const { victim, killer } of steps) {
		const target = ring[(ring.indexOf(victim) + 1) % ring.length];
		if (killer !== null) outlasted[target] += 1;
		passedOn[target] += 1;
		// After a swap it's unknown who had which mission.
		if (killer !== null && circle[victim].missions.length === 1) {
			takenOver.push({ killer, holders: passedOn[victim] });
		}
		ring = ring.filter((player) => player !== victim);
	}
	const toughest = Math.max(...outlasted);
	if (toughest >= 2) {
		give(
			'elusive',
			everyone.filter((player) => outlasted[player] === toughest),
			toughest
		);
	}

	// One earlier holder isn't special: every second kill is with the victim's card.
	const mostHolders = Math.max(0, ...takenOver.map(({ holders }) => holders));
	if (mostHolders >= 2) {
		give(
			'persistent',
			takenOver.filter(({ holders }) => holders === mostHolders).map(({ killer }) => killer),
			mostHolders
		);
	}

	// Outlasting less than half of the others isn't surviving for long.
	const half = (circle.length - 1) / 2;
	const gone = new Set(steps.map(({ victim }) => victim));
	const quietSurvivors = everyone.filter((player) => !gone.has(player) && score(player) === 0);
	// Not findLastIndex, which the browsers of many TVs don't have.
	const lastQuiet = steps
		.map(({ victim, killer }) => killer !== null && score(victim) === 0)
		.lastIndexOf(true);
	if (quietSurvivors.length > 0) {
		if (steps.length >= half) give('quiet', quietSurvivors);
	} else if (lastQuiet >= half) {
		give('quiet', [steps[lastQuiet].victim]);
	}

	// The longest row in the circle without a single kill. Early on that's nearly
	// everyone, and when nobody has a kill at all it's no award.
	let truce: number[] = [];
	for (const start of everyone) {
		const row = [...everyone.slice(start), ...everyone.slice(0, start)];
		const end = row.findIndex((player) => score(player) > 0);
		if (end > truce.length) truce = row.slice(0, end);
	}
	if (truce.length >= MIN_TRUCE && steps.length >= half) {
		awards.push({ kind: 'truce', players: truce, count: truce.length });
	}

	const early = steps.filter((_, index) => index < half).map(({ victim }) => victim);
	const bravest = Math.max(0, ...early.map(score));
	if (bravest >= 2) {
		give(
			'shortLived',
			early.filter((player) => score(player) === bravest),
			bravest
		);
	}

	// Whoever scored first when at least half of the others were already out.
	const firstKill = (player: number) => steps.findIndex(({ killer }) => killer === player);
	const late = everyone
		.filter((player) => score(player) >= 2 && firstKill(player) >= half)
		.sort((a, b) => firstKill(b) - firstKill(a));
	if (late.length > 0) give('lateBloomer', [late[0]], score(late[0]));

	const swaps = (player: number) => circle[player].missions.length - 1;
	const most = Math.max(0, ...everyone.map(swaps));
	if (most > 0) {
		give(
			'hardTarget',
			everyone.filter((player) => swaps(player) === most),
			most
		);
	}
	return awards;
}
