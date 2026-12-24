import { nl } from './nl.ts';
import type { Dashboard, Game, GameDetails, GameSummary } from './types.ts';

export class ApiError extends Error {
	constructor(public code: string) {
		super(nl.errors[code] ?? nl.errors.internal);
	}
}

async function request(method: string, path: string, token?: string, body?: unknown) {
	// A damaged link can hold characters that `fetch` refuses to send.
	if (token && !/^[0-9a-f]+$/.test(token)) throw new ApiError('invalid_link');
	let response: Response;
	try {
		response = await fetch(`/api${path}`, {
			method,
			headers: {
				...(token && { Authorization: `Bearer ${token}` }),
				...(body !== undefined && { 'Content-Type': 'application/json' })
			},
			body: body === undefined ? undefined : JSON.stringify(body)
		});
	} catch {
		throw new ApiError('offline');
	}
	if (!response.ok) {
		const failure = await response.json().catch(() => null);
		throw new ApiError(failure?.error ?? 'internal');
	}
	return response;
}

export async function createGame(
	name: string,
	organiserName: string,
	password: string
): Promise<string> {
	const response = await request('POST', '/games', undefined, { name, organiserName, password });
	return (await response.json()).token;
}

export async function loadDashboard(token: string): Promise<Dashboard> {
	return (await request('GET', '/dashboard', token)).json();
}

export interface MissionInput {
	text: string;
	targetId: number | null;
}

/** All calls a moderator can make with the secret from their link. */
export function gameApi(token: string) {
	const send = async (method: string, path: string, body?: unknown) => {
		await request(method, path, token, body);
	};
	return {
		load: async (): Promise<Game> => (await request('GET', '/game', token)).json(),
		renameGame: (name: string) => send('PATCH', '/game', { name }),
		/** Returns the organiser's secret for the new game. */
		copyGame: async (name: string): Promise<string> =>
			(await (await request('POST', '/game/copy', token, { name })).json()).token,
		importPlayers: async (names: string[]): Promise<{ added: number; skipped: string[] }> =>
			(await request('POST', '/players/import', token, { names })).json(),
		addPlayer: (name: string) => send('POST', '/players', { name }),
		updatePlayer: (id: number, change: { name?: string; isModerator?: boolean }) =>
			send('PATCH', `/players/${id}`, change),
		deletePlayer: (id: number) => send('DELETE', `/players/${id}`),
		/** Only the organiser chooses who helps with Soulmates. */
		setHelper: (id: number, helps: boolean) => send('PATCH', `/players/${id}/soulmates`, { helps }),
		/** This and everything below about Soulmates is only for helpers. */
		setAbsent: (id: number, absent: boolean) =>
			send('PATCH', `/players/${id}/soulmates`, { absent }),
		addCodeword: (word: string) => send('POST', '/codewords', { word }),
		/** `word` is what the helper saw; the server refuses if it is another one by now. */
		deleteCodeword: (id: number, word: string) => send('DELETE', `/codewords/${id}`, { word }),
		drawSoulmates: () => send('POST', '/soulmates/draw'),
		undoSoulmates: (confirmName: string) => send('POST', '/soulmates/undo', { confirmName }),
		/** Gives spare pairs to players whose soulmate is absent. */
		replaceSoulmates: () => send('POST', '/soulmates/replace'),
		/** The viewer plays as the soulmate of this player, who has none. */
		standIn: (playerId: number) => send('POST', `/players/${playerId}/stand-in`),
		stopStandingIn: (playerId: number) => send('DELETE', `/players/${playerId}/stand-in`),
		soulmatesCards: async (): Promise<Blob> =>
			(await request('GET', '/soulmates/cards.pdf', token)).blob(),
		addMission: (mission: MissionInput) => send('POST', '/missions', mission),
		/** `seen` is the mission as it was when the edit began; the server refuses if it changed. */
		updateMission: (id: number, mission: MissionInput, seen: MissionInput) =>
			send('PATCH', `/missions/${id}`, { ...mission, seen }),
		/** Like `updateMission`, refused if the mission is no longer as in `seen`. */
		deleteMission: (id: number, seen: MissionInput) => send('DELETE', `/missions/${id}`, seen),
		start: () => send('POST', '/game/start'),
		reopen: (confirmName: string) => send('POST', '/game/reopen', { confirmName }),
		/** Time is up: whoever is still in and has the most kills wins. */
		end: () => send('POST', '/game/end'),
		resume: () => send('DELETE', '/game/end'),
		eliminate: (victimId: number, killerId: number | null) =>
			send('POST', '/game/eliminations', { victimId, killerId }),
		undoElimination: (victimId: number) => send('DELETE', `/game/eliminations/${victimId}`),
		swap: async (code: string): Promise<{ oldCode: string; newCode: string }> =>
			(await request('POST', '/game/swap', token, { code })).json(),
		cards: async (): Promise<Blob> => (await request('GET', '/game/cards.pdf', token)).blob()
	};
}

export type GameApi = ReturnType<typeof gameApi>;

/** Returns the secret for `adminApi`. It expires, and then calls fail with `logged_out`. */
export async function logInAsAdmin(password: string): Promise<string> {
	return (await (await request('POST', '/admin/session', undefined, { password })).json()).token;
}

export function adminApi(token: string) {
	return {
		games: async (): Promise<GameSummary[]> => (await request('GET', '/admin/games', token)).json(),
		game: async (key: string): Promise<GameDetails> =>
			(await request('GET', `/admin/games/${key}`, token)).json(),
		/** Returns the secret of the organiser's own link. */
		organiser: async (key: string): Promise<string> =>
			(await (await request('GET', `/admin/games/${key}/organiser`, token)).json()).token,
		deleteGame: (key: string) => request('DELETE', `/admin/games/${key}`, token),
		logOut: () => request('DELETE', '/admin/session', token)
	};
}

export type AdminApi = ReturnType<typeof adminApi>;

/** Runs an action and reports a failure as Dutch text; `null` means success. */
export async function attempt(action: () => Promise<unknown>): Promise<string | null> {
	try {
		await action();
		return null;
	} catch (error) {
		return error instanceof ApiError ? error.message : nl.errors.internal;
	}
}
