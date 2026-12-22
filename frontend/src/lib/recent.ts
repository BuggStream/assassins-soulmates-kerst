/** Links opened in this browser, newest first. They never leave the device. */

const KEY = 'recent-links';

export interface RecentLink {
	kind: 'spel' | 'dashboard';
	token: string;
	/** Name of the game. */
	game: string;
	/** Whose link it is. Missing for a dashboard. */
	player?: { name: string; isOrganiser: boolean };
}

export function recentLinks(): RecentLink[] {
	try {
		const links = JSON.parse(localStorage.getItem(KEY) ?? '[]');
		return Array.isArray(links) ? links : [];
	} catch {
		// Unreadable, or the browser blocks storage.
		return [];
	}
}

function save(links: RecentLink[]) {
	try {
		localStorage.setItem(KEY, JSON.stringify(links));
	} catch {
		// Without storage there is simply no list.
	}
}

/** Puts a link at the top of the list. */
export function rememberLink(link: RecentLink) {
	save([link, ...recentLinks().filter(({ token }) => token !== link.token)]);
}

export function forgetLink(token: string) {
	save(recentLinks().filter((link) => link.token !== token));
}
