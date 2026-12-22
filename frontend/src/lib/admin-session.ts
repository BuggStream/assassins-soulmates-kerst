/** Keeps the admin logged in while this browser tab stays open. */

const KEY = 'admin-session';

export function savedSession(): string | null {
	try {
		return sessionStorage.getItem(KEY);
	} catch {
		// The browser blocks storage: log in again after a reload.
		return null;
	}
}

export function saveSession(token: string | null) {
	try {
		if (token) sessionStorage.setItem(KEY, token);
		else sessionStorage.removeItem(KEY);
	} catch {
		// See above.
	}
}
