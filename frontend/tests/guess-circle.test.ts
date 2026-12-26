import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
	arrowRole,
	curve,
	guessesOf,
	makeArrows,
	makeViews,
	namesOf,
	personRoles,
	viewDuration,
	viewOf
} from '../src/lib/guess-circle.ts';
import type { Guesses } from '../src/lib/types.ts';

/** Anna and Bram found each other, Cees and Daan didn't. Bram also stands in for Eva's soulmate. */
const guesses: Guesses = {
	circle: ['Anna', 'Bram', 'Cees', 'Daan', 'Bram', 'Eva'],
	pairs: [
		{ people: [0, 1], found: true },
		{ people: [2, 3], found: false },
		{ people: [4, 5], found: true }
	],
	// Not in the order of the circle.
	forms: [
		{ people: [4, 5], guessed: [] },
		{ people: [0, 1], guessed: [3, 2] },
		{ people: [3], guessed: [0, 1, 5] },
		{ people: [2], guessed: [] }
	]
};

test('the views start with everything and then follow the circle', () => {
	assert.deepEqual(makeViews(guesses), [null, 1, 3, 2, 0]);
	const forms = guesses.forms.map((form) => ({ ...form, guessed: [] }));
	assert.deepEqual(makeViews({ ...guesses, forms }), [null]);
	assert.deepEqual(makeViews({ circle: [], pairs: [], forms: [] }), [null]);
});

test('there is an arrow for every guess', () => {
	const arrows = makeArrows(guesses);
	assert.deepEqual(
		arrows.map(({ team, person }) => [team, person]),
		[
			[1, 3],
			[1, 2],
			[2, 0],
			[2, 1],
			[2, 5]
		]
	);
	const roles = (team: number) => arrows.map((arrow) => arrowRole(guesses, arrow, team));
	assert.deepEqual(roles(1), ['given', 'given', 'received', 'received', 'other']);
	assert.deepEqual(roles(3), ['other', 'received', 'other', 'other', 'other']);
});

test('a team that guessed both of a pair is named once', () => {
	assert.deepEqual(guessesOf(guesses, 1).by, [2]);
	assert.deepEqual(namesOf(guesses, 1), {
		team: ['Anna', 'Bram'],
		guessed: ['Cees', 'Daan'],
		by: [['Daan']]
	});
	assert.deepEqual(namesOf(guesses, 0), { team: ['Bram', 'Eva'], guessed: [], by: [['Daan']] });
	assert.deepEqual(namesOf(guesses, 3).by, [['Anna', 'Bram']]);
});

test('everybody has a role, also with a name that occurs twice', () => {
	assert.deepEqual(personRoles(guesses, 1), ['team', 'team', 'given', 'both', 'other', 'other']);
	assert.deepEqual(personRoles(guesses, 0), [
		'other',
		'other',
		'other',
		'received',
		'team',
		'team'
	]);
});

test('picking somebody shows their team', () => {
	const views = makeViews(guesses);
	const shown = guesses.circle.map((_, person) => views[viewOf(guesses, views, person)]);
	assert.deepEqual(shown, [1, 1, 3, 2, 0, 0]);
	assert.equal(viewOf(guesses, [null], 3), 0);
});

test('more names take longer to read', () => {
	assert.ok(viewDuration(guesses, 1) > viewDuration(guesses, 0));
});

test('arrows between the same two people do not cover each other', () => {
	const [a, b, center] = [
		{ x: 0, y: 0 },
		{ x: 100, y: 0 },
		{ x: 50, y: 100 }
	];
	const middle = (path: string) =>
		path
			.match(/Q(\S+) (\S+)/)!
			.slice(1)
			.map(Number);
	const clear = { from: 5, to: 5 };
	assert.deepEqual(middle(curve(a, b, center, clear)), [50, 48]);
	assert.deepEqual(middle(curve(b, a, center, clear)), [50, 32]);
	// Also when somebody stands right on top of somebody else.
	assert.doesNotMatch(curve(a, a, a, clear), /NaN/);
});
