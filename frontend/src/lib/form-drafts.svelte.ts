import type { Drafts } from './form-drafts.ts';

/** Kept outside the forms, so that opening another tab doesn't lose them. */
export const unsaved = $state<{ drafts: Drafts }>({ drafts: {} });
