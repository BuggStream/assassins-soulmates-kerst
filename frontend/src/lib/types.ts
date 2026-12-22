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
	dashboardToken: string;
}

export type Game = SetupGame | StartedGame;

/** What everybody may see on the big screen: no codes, missions or targets. */
export interface Dashboard {
	name: string;
	started: boolean;
	living: string[];
	/** Most recent first. */
	out: { name: string; killed: boolean }[];
	leaderboard: { name: string; kills: number; out: boolean }[];
	winner: string | null;
}
