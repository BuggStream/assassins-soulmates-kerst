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
	/** The first code is the card dealt at the start, the last one is in play. */
	codes: { player: string; codes: string[] }[];
	spareCount: number;
}

export type Game = SetupGame | StartedGame;
