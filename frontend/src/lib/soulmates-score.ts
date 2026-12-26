/** How the scores of Soulmates build up on the big screen. */

import type { ScorePart, ScorePlace, SoulmatesBoard } from './types.ts';

type Kind = ScorePart['kind'];

/** Everybody down to this place is in the finale. */
const FINALE = 2;
/** Somebody who was guessed more often gets one mark for all of them. */
const SEPARATE_MARKS = 8;
const KINDS: Kind[] = ['start', 'soulmate', 'codewords', 'pairs', 'guessed'];

export interface Team {
	rank: number;
	score: number;
	names: string[];
	parts: ScorePart[];
}

/** Everybody in these places, in the same order. */
export const teamsIn = (places: ScorePlace[]): Team[] =>
	places.flatMap(({ rank, score, teams }) => teams.map((team) => ({ rank, score, ...team })));

export type View = 'playing' | 'checking' | 'ready' | 'place' | 'finalists' | 'winner' | 'guesses';

export function viewOf(board: SoulmatesBoard): View {
	if (board.stage === 'playing') return 'playing';
	if (board.stage !== 'revealing') return 'checking';
	if (board.guesses) return 'guesses';
	if (board.places.some((place) => place.rank === 1)) return 'winner';
	if (board.finalists.length > 0) return 'finalists';
	return board.places.length > 0 ? 'place' : 'ready';
}

/**
 * Sorts by name. The server sends the finale from first to last, and that order
 * would give away the winner while the scores are still counting.
 */
export const byName = <T>(teams: T[], names: (team: T) => string[]): T[] =>
	teams
		.map((team) => ({ team, name: names(team).join('\n') }))
		.sort((a, b) => a.name.localeCompare(b.name, 'nl'))
		.map(({ team }) => team);

/** The teams whose points build up in this step. */
export function spotlight(board: SoulmatesBoard): Team[] {
	const view = viewOf(board);
	if (view === 'place') return teamsIn(board.places.slice(0, 1));
	if (view !== 'winner') return [];
	return byName(teamsIn(board.places.filter((p) => p.rank <= FINALE)), (team) => team.names);
}

/** The teams in the ranking. The finale stays out of it until its scores are complete. */
export function ranking(board: SoulmatesBoard, settled: boolean): Team[] {
	const view = viewOf(board);
	const teams = teamsIn(board.places);
	if (view === 'place') return teams.filter((team) => team.rank !== board.places[0].rank);
	if (view === 'winner' && !settled) return teams.filter((team) => team.rank > FINALE);
	return teams;
}

/** Points that appear at once: `points`, this many times. */
export interface Mark {
	points: number;
	times: number;
}

export interface Row {
	kind: Kind;
	marks: Mark[];
}

export function rowsOf(parts: ScorePart[]): Row[] {
	return KINDS.map((kind) => {
		const points = parts.filter((part) => part.kind === kind).map((part) => part.points);
		const marks =
			points.length > SEPARATE_MARKS
				? [{ points: points[0], times: points.length }]
				: points.map((points) => ({ points, times: 1 }));
		return { kind, marks };
	}).filter((row) => row.marks.length > 0);
}

/**
 * What appears one after the other. Teams go in step: a beat shows the next mark
 * of this kind for everybody who has one.
 */
export function beatsOf(teams: Row[][]): Kind[] {
	return KINDS.flatMap((kind) => {
		const marks = teams.map((rows) => rows.find((row) => row.kind === kind)?.marks.length ?? 0);
		return Array<Kind>(Math.max(0, ...marks)).fill(kind);
	});
}

/** How many marks of each kind are visible after some beats. */
export type Seen = Partial<Record<Kind, number>>;

export function seenAfter(beats: Kind[], shown: number): Seen {
	const seen: Seen = {};
	for (const kind of beats.slice(0, shown)) seen[kind] = (seen[kind] ?? 0) + 1;
	return seen;
}

/** The total of the visible marks. */
export const totalOf = (rows: Row[], seen: Seen): number =>
	rows
		.flatMap((row) => row.marks.slice(0, seen[row.kind] ?? 0))
		.reduce((sum, mark) => sum + mark.points * mark.times, 0);

/** How long the total takes to count along with one beat. */
export const COUNT_MS = 500;

/**
 * How long to wait before each beat, and at last before the result. In the finale
 * the long pause comes before the last beat: afterwards the totals are complete,
 * and everybody can see who won.
 */
export function delaysOf(beats: Kind[], finale: boolean): number[] {
	const delays = beats.map((kind, index) => {
		if (finale && index > 0 && index === beats.length - 1) return 3500;
		if (index === 0) return finale ? 1500 : 700;
		const quick = kind === 'guessed' && beats[index - 1] === 'guessed';
		return (finale ? 1700 : 900) / (quick ? 2 : 1);
	});
	return [...delays, COUNT_MS + 100];
}

/** With a real minus sign, which is as wide as a plus. */
export const minus = (points: number) => `${points}`.replace('-', '−');
export const signed = (points: number) => (points > 0 ? '+' : '') + minus(points);
