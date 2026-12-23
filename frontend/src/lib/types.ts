export interface Player {
	id: number;
	name: string;
	isModerator: boolean;
	isOrganiser: boolean;
	/** Only present for the organiser. */
	token?: string;
}

export interface Mission {
	id: number;
	text: string;
	/** `null` means the general pool. */
	targetId: number | null;
	createdBy: number | null;
}

export interface Readiness {
	ready: boolean;
	minPlayers: number;
	moderatorsWithoutMission: number[];
	generalNeeded: number;
	generalAvailable: number;
}

interface GameBase {
	name: string;
	me: { id: number; name: string; isOrganiser: boolean };
	players: Player[];
	dashboardToken: string;
}

export interface SetupGame extends GameBase {
	status: 'setup';
	missions: Mission[];
	hiddenAboutMe: number;
	readiness: Readiness;
}

export interface StartedGame extends GameBase {
	status: 'started';
	/** With the card each player holds now: the last code is in play, earlier ones were swapped. */
	living: { id: number; name: string; codes: string[] }[];
	/** Most recent first. Without a killer, the player simply stopped. */
	out: { id: number; name: string; killer: string | null }[];
	spareCount: number;
	/** Time was up before one player was left. */
	ended: boolean;
	/** Empty as long as the game goes on. */
	winners: string[];
}

export type Game = SetupGame | StartedGame;

/** The whole game, to replay it. Players are given by their place in the circle. */
export interface Recap {
	/**
	 * Each player hunts the next one, and the last hunts the first. The missions
	 * are what others had to make this player do; all but the last were swapped.
	 */
	circle: { name: string; missions: string[] }[];
	/** Without a killer, the player simply stopped. */
	steps: { victim: number; killer: number | null }[];
}

/** What everybody may see on the big screen: no codes, missions or targets until the end. */
export interface Dashboard {
	name: string;
	started: boolean;
	/** Before the start: everybody who signed up. */
	living: string[];
	/** Most recent first. */
	out: { name: string; killed: boolean }[];
	leaderboard: { name: string; kills: number; out: boolean }[];
	/** Empty as long as the game goes on. */
	winners: string[];
	/** Only for a finished game. */
	recap: Recap | null;
}

/** One row in the admin panel. */
export interface GameSummary {
	key: string;
	name: string;
	status: 'setup' | 'started' | 'finished';
	createdAt: string;
	players: number;
	missions: number;
	out: number;
}

/** Everything in a game, for the admin only. */
export interface GameDetails {
	players: {
		name: string;
		isModerator: boolean;
		isOrganiser: boolean;
		isOut: boolean;
		/** Somebody who is out without a killer simply stopped. */
		killer: string | null;
		kills: number;
		card: { target: string; mission: string; code: string } | null;
	}[];
	missions: {
		text: string;
		/** `null` for a general mission without a target so far. */
		target: string | null;
		author: string | null;
		/** Exists only once the game has started. */
		code: string | null;
		state: 'spare' | 'inPlay' | 'done' | 'swapped';
	}[];
}
