export interface Player {
	id: number;
	name: string;
	isModerator: boolean;
	isOrganiser: boolean;
	/** Prepares Soulmates instead of playing it. Always a moderator. */
	helpsSoulmates: boolean;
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

export interface SoulmatesSetup {
	status: 'setup';
	/** Ids of players who are not there. */
	absent: number[];
	/** Newest first. */
	codewords: { id: number; word: string }[];
	/** How many players need a soulmate. */
	playing: number;
	minPlayers: number;
	ready: boolean;
}

export interface SoulmatesDrawn {
	status: 'drawn';
	/** Ids of players who are not there. */
	absent: number[];
	/**
	 * The last code is valid. The ones before it were replaced by a spare. Empty for
	 * somebody who was absent during the draw.
	 */
	holders: { id: number; name: string; codes: string[] }[];
	/**
	 * Who plays with which codeword now, helpers who stand in included. Just one
	 * player if the other card was replaced.
	 */
	pairs: { word: string; players: number[] }[];
	spares: { word: string; codes: string[] }[];
	/**
	 * Players whose soulmate isn't there, with the other card that has their codeword.
	 * `null` for somebody who was absent during the draw and has no card.
	 */
	alone: { id: number; name: string; otherCode: string | null }[];
	/** Helpers who play as somebody's soulmate. */
	standIns: { playerId: number; name: string; code: string; helper: string; helperCode: string }[];
}

interface GameBase {
	name: string;
	me: { id: number; name: string; isOrganiser: boolean; helpsSoulmates: boolean };
	players: Player[];
	dashboardToken: string;
	/** Locks the players, just like the start of the game. */
	soulmatesDrawn: boolean;
	/** Only for moderators who help with Soulmates. */
	soulmates?: SoulmatesSetup | SoulmatesDrawn;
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
