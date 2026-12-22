import { showCopyable } from './dialog.svelte.ts';
import { nl } from './nl.ts';

/** Copies text and tells whether that worked without help from the user. */
export async function copyText(text: string): Promise<boolean> {
	try {
		await navigator.clipboard.writeText(text);
		return true;
	} catch {
		// Browsers only allow the clipboard on HTTPS and localhost.
		await showCopyable(nl.copyManually, text);
		return false;
	}
}
