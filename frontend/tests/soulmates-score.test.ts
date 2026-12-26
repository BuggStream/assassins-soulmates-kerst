import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
	beatsOf,
	delaysOf,
	ranking,
	rowsOf,
	seenAfter,
	signed,
	spotlight,
	totalOf,
	viewOf
} from '../src/lib/soulmates-score.ts';
import type { ScorePart, ScorePlace, SoulmatesBoard } from '../src/lib/types.ts';

/** The parts of a pair that found each other, and was guessed this many times. */
function parts(codewords: number, guessed: number): ScorePart[] {
	const list: ScorePart[] = [
		{ kind: 'start', points: 20 },
		{ kind: 'soulmate', points: 10 }
	];
	if (codewords > 0) list.push({ kind: 'codewords', points: codewords });
	for (let i = 0; i < guessed; i++) list.push({ kind: 'guessed', points: -2 });
	return list;
}

const place = (rank: number, ...names: string[]): ScorePlace => ({
	rank,
	score: 100 - rank,
	teams: names.map((name) => ({ names: [name], parts: [{ kind: 'start', points: 100 - rank }] }))
});

const board = (change: Partial<SoulmatesBoard>): SoulmatesBoard => ({
	name: 'Kerst',
	stage: 'revealing',
	teams: 5,
	steps: 6,
	revealed: 0,
	places: [],
	finalists: [],
	guesses: null,
	...change
});

const names = (teams: { names: string[] }[]) => teams.map((team) => team.names.join());

test('the total counts along with every beat', () => {
	const rows = rowsOf(parts(3, 2));
	const beats = beatsOf([rows]);
	assert.deepEqual(beats, ['start', 'soulmate', 'codewords', 'guessed', 'guessed']);
	const totals = [0, 1, 2, 3, 4, 5, Infinity].map((shown) =>
		totalOf(rows, seenAfter(beats, shown))
	);
	assert.deepEqual(totals, [0, 20, 30, 33, 31, 29, 29]);
});

test('teams go in step, also when one of them has fewer points to show', () => {
	const [some, none] = [rowsOf(parts(0, 3)), rowsOf(parts(4, 1))];
	const beats = beatsOf([some, none]);
	assert.deepEqual(beats, ['start', 'soulmate', 'codewords', 'guessed', 'guessed', 'guessed']);
	const at = (shown: number) => [some, none].map((rows) => totalOf(rows, seenAfter(beats, shown)));
	assert.deepEqual(at(3), [30, 34]);
	assert.deepEqual(at(4), [28, 32]);
	assert.deepEqual(at(6), [24, 32]);
});

test('somebody who was guessed often gets a single mark', () => {
	assert.equal(rowsOf(parts(0, 8)).pop()?.marks.length, 8);
	const rows = rowsOf(parts(0, 9));
	assert.deepEqual(rows.pop(), { kind: 'guessed', marks: [{ points: -2, times: 9 }] });
	const all = rowsOf(parts(0, 9));
	assert.equal(totalOf(all, seenAfter(beatsOf([all]), Infinity)), 12);
});

test('in the finale the longest wait comes before the totals are complete', () => {
	const beats = beatsOf([rowsOf(parts(3, 4))]);
	const finale = delaysOf(beats, true);
	assert.equal(finale.length, beats.length + 1);
	assert.equal(Math.max(...finale), finale[beats.length - 1]);
	const sum = (delays: number[]) => delays.reduce((a, b) => a + b);
	assert.ok(sum(finale) > sum(delaysOf(beats, false)));
	assert.equal(delaysOf([], false).length, 1);
});

test('the view follows what the helper revealed', () => {
	const places = [place(3, 'C', 'D'), place(5, 'E')];
	const guesses = { circle: [], pairs: [], forms: [] };
	assert.equal(viewOf(board({ stage: 'playing' })), 'playing');
	assert.equal(viewOf(board({ stage: 'matching' })), 'checking');
	assert.equal(viewOf(board({ stage: 'guessing' })), 'checking');
	assert.equal(viewOf(board({})), 'ready');
	assert.equal(viewOf(board({ places })), 'place');
	assert.equal(viewOf(board({ places, finalists: [['A'], ['B']] })), 'finalists');
	const all = [place(1, 'B'), place(2, 'A'), ...places];
	assert.equal(viewOf(board({ places: all })), 'winner');
	assert.equal(viewOf(board({ places: all, guesses })), 'guesses');
});

test('the newest place is in the spotlight and the earlier ones in the ranking', () => {
	const one = board({ places: [place(3, 'C', 'D'), place(5, 'E')] });
	assert.deepEqual(names(spotlight(one)), ['C', 'D']);
	assert.deepEqual(names(ranking(one, true)), ['E']);
});

test('nothing gives away the winner before the scores are complete', () => {
	const finale = board({ places: [place(1, 'Zoë'), place(2, 'Bram', 'Anna'), place(4, 'E')] });
	assert.deepEqual(names(spotlight(finale)), ['Anna', 'Bram', 'Zoë']);
	assert.deepEqual(names(ranking(finale, false)), ['E']);
	assert.deepEqual(names(ranking(finale, true)), ['Zoë', 'Bram', 'Anna', 'E']);
});

test('points have a sign', () => {
	assert.deepEqual([20, 0, -2].map(signed), ['+20', '0', '−2']);
});
