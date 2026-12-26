/** What the circle of guesses shows: one view with every arrow, then one for each team. */

import type { Point } from './ring.ts';
import type { Guesses } from './types.ts';

/** The number of a team in `Guesses.forms`, or `null` for the view with all arrows. */
export type View = number | null;

/** From a team to somebody whose codeword they guessed. */
export interface GuessArrow {
	team: number;
	person: number;
}

/** `both` is for people who guessed the team and were guessed by it. */
export type Role = 'team' | 'given' | 'received' | 'both' | 'other';

/** The teams follow the circle, so the highlight goes around. Without any guess there is nothing to go past. */
export function makeViews({ forms }: Guesses): View[] {
	if (forms.every((form) => form.guessed.length === 0)) return [null];
	const teams = forms.map((_, team) => team);
	teams.sort((a, b) => Math.min(...forms[a].people) - Math.min(...forms[b].people));
	return [null, ...teams];
}

export const makeArrows = ({ forms }: Guesses): GuessArrow[] =>
	forms.flatMap((form, team) => form.guessed.map((person) => ({ team, person })));

/** Who is in the team, who they guessed, and the teams that guessed one of them. */
export function guessesOf({ forms }: Guesses, team: number) {
	const { people, guessed } = forms[team];
	const by = forms.flatMap((form, other) =>
		form.guessed.some((person) => people.includes(person)) ? [other] : []
	);
	return { people, guessed, by };
}

/** The same in names, each list in the order of the circle. */
export function namesOf(guesses: Guesses, team: number) {
	const names = (people: number[]) =>
		[...people].sort((a, b) => a - b).map((person) => guesses.circle[person]);
	const { people, guessed, by } = guessesOf(guesses, team);
	return {
		team: names(people),
		guessed: names(guessed),
		by: by.map((other) => names(guesses.forms[other].people))
	};
}

export function arrowRole(guesses: Guesses, arrow: GuessArrow, team: number) {
	if (arrow.team === team) return 'given';
	return guesses.forms[team].people.includes(arrow.person) ? 'received' : 'other';
}

/** What everybody in the circle has to do with this team. */
export function personRoles(guesses: Guesses, team: number): Role[] {
	const { people, guessed, by } = guessesOf(guesses, team);
	const guessers = by.flatMap((other) => guesses.forms[other].people);
	return guesses.circle.map((_, person) => {
		if (people.includes(person)) return 'team';
		const given = guessed.includes(person);
		if (guessers.includes(person)) return given ? 'both' : 'received';
		return given ? 'given' : 'other';
	});
}

/** The view to show when somebody picks this person. */
export function viewOf(guesses: Guesses, views: View[], person: number): number {
	const team = guesses.forms.findIndex((form) => form.people.includes(person));
	return Math.max(0, views.indexOf(team));
}

/** Long enough to read all names aloud. */
export function viewDuration(guesses: Guesses, view: View): number {
	if (view === null) return 8000;
	const { team, guessed, by } = namesOf(guesses, view);
	return 4000 + 600 * [team, guessed, ...by].reduce((sum, names) => sum + names.length, 0);
}

/**
 * A line that bends towards the center, and stays clear of what stands at both ends.
 * It also bends to its own right, so that two people who guessed each other get two lines.
 */
export function curve(
	from: Point,
	to: Point,
	center: Point,
	clear: { from: number; to: number }
): string {
	const [dx, dy] = [to.x - from.x, to.y - from.y];
	const bend = {
		x: (from.x + to.x) / 2 + ((center.x - (from.x + to.x) / 2) * 2) / 5 - dy * 0.08,
		y: (from.y + to.y) / 2 + ((center.y - (from.y + to.y) / 2) * 2) / 5 + dx * 0.08
	};
	const towardsBend = (point: Point, distance: number) => {
		const length = Math.hypot(bend.x - point.x, bend.y - point.y) || 1;
		// Never past the middle, however close together they are.
		const part = Math.min(distance / length, 0.45);
		return { x: point.x + (bend.x - point.x) * part, y: point.y + (bend.y - point.y) * part };
	};
	const text = ({ x, y }: Point) => `${x.toFixed(1)} ${y.toFixed(1)}`;
	const [start, end] = [towardsBend(from, clear.from), towardsBend(to, clear.to)];
	return `M${text(start)}Q${text(bend)} ${text(end)}`;
}
