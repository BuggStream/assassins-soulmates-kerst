import assert from 'node:assert/strict';
import { test } from 'node:test';

import { cleanDrafts, isUnsaved, tick, tickedOn, type Drafts } from '../src/lib/form-drafts.ts';
import type { SoulmatesScoring } from '../src/lib/types.ts';

const person = (code: string) => ({ code, name: `Name of ${code}` });

/** A and B are a pair, and so are C and D. The first two found each other. */
function scoring(saved: { ab?: string[]; c?: string[] }): SoulmatesScoring {
	const [a, b, c, d] = ['A', 'B', 'C', 'D'].map(person);
	return {
		stage: 'guessing',
		pairs: [
			{ word: 'kaars', found: true, people: [a, b] },
			{ word: 'kalkoen', found: false, people: [c, d] }
		],
		forms: [
			{ people: [a, b], guessed: saved.ab ?? null },
			{ people: [c], guessed: saved.c ?? null },
			{ people: [d], guessed: null }
		],
		reveal: null
	};
}

test('ticks are kept until they are saved', () => {
	const before = scoring({ ab: ['C'] });
	const [form] = before.forms;
	const drafts = tick({}, form, 'D', true);
	assert.deepEqual(tickedOn(drafts, form), ['C', 'D']);
	assert.ok(isUnsaved(drafts, form));
	assert.deepEqual(cleanDrafts(drafts, before), drafts);
	// The order says nothing.
	assert.deepEqual(cleanDrafts(drafts, scoring({ ab: ['D', 'C'] })), {});
});

test('a tick that was taken back does not hide what another helper saves', () => {
	const [form] = scoring({}).forms;
	const drafts = tick(tick({}, form, 'C', true), form, 'C', false);
	assert.deepEqual(drafts, {});
	const [saved] = scoring({ ab: ['C', 'D'] }).forms;
	assert.deepEqual(tickedOn(drafts, saved), ['C', 'D']);
	assert.ok(!isUnsaved(drafts, saved));
});

test('the same ticks as another helper saved do not hide a later correction', () => {
	const [, form] = scoring({}).forms;
	const drafts = cleanDrafts(tick({}, form, 'A', true), scoring({ c: ['A'] }));
	assert.deepEqual(tickedOn(drafts, scoring({ c: ['A', 'B'] }).forms[1]), ['A', 'B']);
});

test('drafts of forms and people that are gone are dropped', () => {
	const drafts: Drafts = { 'A,B': ['C', 'X'], A: ['C'], D: ['X'] };
	assert.deepEqual(cleanDrafts(drafts, scoring({})), { 'A,B': ['C'] });
	assert.deepEqual(cleanDrafts(drafts, null), {});
});
