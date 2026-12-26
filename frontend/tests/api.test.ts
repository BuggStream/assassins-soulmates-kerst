import assert from 'node:assert/strict';
import { test } from 'node:test';

import { ApiError, loadSoulmatesBoard } from '../src/lib/api.ts';

test('the scores of Soulmates stop waiting for a dead connection', async (t) => {
	t.mock.timers.enable({ apis: ['setTimeout'] });
	t.mock.method(
		globalThis,
		'fetch',
		(_: string, { signal }: RequestInit) =>
			new Promise((_, reject) => signal!.addEventListener('abort', () => reject(signal!.reason)))
	);
	const failure = assert.rejects(
		loadSoulmatesBoard('0a1b'),
		(error) => error instanceof ApiError && error.code === 'offline'
	);
	t.mock.timers.tick(5_000);
	await failure;
});
