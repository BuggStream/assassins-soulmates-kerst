import { nl } from './nl.ts';
import type {
	Dashboard,
	Game,
	GameDetails,
	GameSummary,
	SoulmatesBoard,
	SoulmatesScoring
} from './types.ts';

export class ApiError extends Error {
	code: string;

	constructor(code: string) {
		super(nl.errors[code] ?? nl.errors.internal);
		this.code = code;
	}
}

/** A connection can die without a word, and then a request would never end. */
const TIMEOUT_MS = 15_000;
/** During the reveal of the scores, the screen has to notice that sooner. */
const REVEAL_TIMEOUT_MS = 5_000;
/** The server itself gives up after 30 seconds. */
const PDF_TIMEOUT_MS = 35_000;

async function request(
	method: string,
	path: string,
	token?: string,
	body?: unknown,
	timeout = TIMEOUT_MS
) {
	// A damaged link can hold characters that `fetch` refuses to send.
	if (token && !/^[0-9a-f]+$/.test(token)) throw new ApiError('invalid_link');
	// Not `AbortSignal.timeout`, which older browsers don't have. The timer keeps
	// running after this function, because loading the body can also get stuck.
	const controller = new AbortController();
	setTimeout(() => controller.abort(), timeout);
	let response: Response;
	try {
		response = await fetch(`/api${path}`, {
			method,
			headers: {
				...(token && { Authorization: `Bearer ${token}` }),
				...(body !== undefined && { 'Content-Type': 'application/json' })
			},
			body: body === undefined ? undefined : JSON.stringify(body),
			signal: controller.signal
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

/** Takes the token of the dashboard. */
export async function loadSoulmatesBoard(token: string): Promise<SoulmatesBoard> {
	return (await request('GET', '/dashboard/soulmates', token, undefined, REVEAL_TIMEOUT_MS)).json();
}

export interface MissionInput {
	text: string;
	targetId: number | null;
}

/** All calls a moderator can make with the secret from their link. */
export function gameApi(token: string) {
	const send = async (method: string, path: string, body?: unknown, timeout?: number) => {
		await request(method, path, token, body, timeout);
	};
	const pdf = async (path: string): Promise<Blob> =>
		(await request('GET', path, token, undefined, PDF_TIMEOUT_MS)).blob();
	type Stage = 'playing' | SoulmatesScoring['stage'];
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
		/**
		 * One stage forward or back. Going back to `playing` discards everything entered.
		 * `from` is what the helper saw; the server refuses if it is another one by now.
		 */
		setSoulmatesStage: (from: Stage, stage: Stage) =>
			send('PUT', '/soulmates/stage', { from, stage }),
		/** `code` is the card of one of the two. A change discards their forms. */
		setFound: (code: string, found: boolean) => send('PUT', '/soulmates/found', { code, found }),
		/**
		 * `people` holds the cards of the whole team, and `guessed` those of everybody they have
		 * right. The server refuses if the team is another one by now.
		 */
		saveForm: (people: string[], guessed: string[]) =>
			send('PUT', '/soulmates/forms', { people, guessed }),
		/** Shows this many steps on the big screen, unless it no longer shows `from` steps. */
		setRevealed: (from: number, revealed: number) =>
			send('PUT', '/soulmates/reveal', { from, revealed }, REVEAL_TIMEOUT_MS),
		soulmatesCards: () => pdf('/soulmates/cards.pdf'),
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
		cards: () => pdf('/game/cards.pdf')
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
