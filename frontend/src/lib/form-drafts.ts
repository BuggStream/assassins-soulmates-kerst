/** Answer forms that a helper changed but didn't save yet. */

import type { SoulmatesScoring } from './types.ts';

type Form = SoulmatesScoring['forms'][number];

/** The ticked codes on each changed form. */
export type Drafts = Record<string, string[]>;

/** Both cards, because somebody has another form alone than together with their soulmate. */
export const keyOf = (form: Form) => form.people.map((person) => person.code).join();

export const tickedOn = (drafts: Drafts, form: Form) => drafts[keyOf(form)] ?? form.guessed ?? [];

const same = (a: string[], b: string[]) =>
	a.length === b.length && a.every((code) => b.includes(code));

export const isUnsaved = (drafts: Drafts, form: Form) =>
	!same(tickedOn(drafts, form), form.guessed ?? []);

export function tick(drafts: Drafts, form: Form, code: string, right: boolean): Drafts {
	const rest = tickedOn(drafts, form).filter((other) => other !== code);
	return withDraft(drafts, form, right ? [...rest, code] : rest);
}

/**
 * Drops what no longer differs from what was saved, or it would hide what
 * another helper saves later. Also drops forms and people that are gone, and
 * everything once there are no scores to enter.
 */
export function cleanDrafts(drafts: Drafts, scoring: SoulmatesScoring | null): Drafts {
	if (!scoring) return {};
	const codes = scoring.pairs.flatMap((pair) => pair.people.map((person) => person.code));
	return scoring.forms.reduce<Drafts>((kept, form) => {
		const draft = drafts[keyOf(form)];
		if (!draft) return kept;
		return withDraft(
			kept,
			form,
			draft.filter((code) => codes.includes(code))
		);
	}, {});
}

function withDraft(drafts: Drafts, form: Form, codes: string[]): Drafts {
	const { [keyOf(form)]: _, ...others } = drafts;
	return same(codes, form.guessed ?? []) ? others : { ...others, [keyOf(form)]: codes };
}
