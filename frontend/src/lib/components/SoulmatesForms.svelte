<script lang="ts">
	import type { GameApi } from '#lib/api.ts';
	import { unsaved } from '#lib/form-drafts.svelte.ts';
	import { isUnsaved, keyOf, tick, tickedOn } from '#lib/form-drafts.ts';
	import { list, nl } from '#lib/nl.ts';
	import type { SoulmatesScoring } from '#lib/types.ts';

	interface Props {
		scoring: SoulmatesScoring;
		api: GameApi;
		busy: boolean;
		/** Resolves once the screen shows what the server says. */
		run: (action: () => Promise<unknown>) => Promise<boolean>;
		back: () => Promise<void>;
		next: () => Promise<void>;
	}
	let { scoring, api, busy, run, back, next }: Props = $props();

	type Form = SoulmatesScoring['forms'][number];
	type Pair = SoulmatesScoring['pairs'][number];

	const names = (form: Form) => form.people.map((person) => person.name);
	const ticked = (form: Form) => tickedOn(unsaved.drafts, form);
	const changed = (form: Form) => isUnsaved(unsaved.drafts, form);

	const checked = $derived(scoring.forms.filter((form) => form.guessed !== null).length);
	const allChecked = $derived(checked === scoring.forms.length);
	const anyChanged = $derived(scoring.forms.some(changed));

	/** Their own codeword doesn't count. */
	const others = (form: Form) =>
		scoring.pairs.filter(
			(pair) => !pair.people.some(({ code }) => form.people.some((own) => own.code === code))
		);
	const isWhole = (pair: Pair, codes: string[]) =>
		pair.people.length === 2 && pair.people.every(({ code }) => codes.includes(code));

	function summary(form: Form) {
		const codes = ticked(form);
		if (codes.length === 0) return nl.scoring.formEmpty;
		const whole = scoring.pairs.filter((pair) => isWhole(pair, codes)).length;
		return nl.scoring.formSummary(codes.length, whole);
	}

	function status(form: Form) {
		if (changed(form)) return nl.scoring.unsaved;
		return form.guessed === null
			? nl.scoring.unchecked
			: `${nl.scoring.checked}: ${summary(form).toLowerCase()}`;
	}

	async function save(event: SubmitEvent, form: Form) {
		event.preventDefault();
		const details = (event.currentTarget as HTMLElement).closest('details');
		const codes = $state.snapshot(ticked(form));
		const people = form.people.map((person) => person.code);
		if (!(await run(() => api.saveForm(people, codes)))) return;
		if (!details) return;
		details.open = false;
		details.querySelector('summary')?.focus();
	}
</script>

<p>{nl.scoring.formsHint}</p>
<p role="status"><strong>{nl.scoring.formsProgress(checked, scoring.forms.length)}</strong></p>
<ul class="plain">
	{#each scoring.forms as form (keyOf(form))}
		<li>
			<details>
				<summary>
					<span class="names">{list(names(form))}</span>
					<span class={['status', { todo: form.guessed === null || changed(form) }]}>
						{status(form)}
					</span>
				</summary>
				<form class="stack" onsubmit={(event) => save(event, form)}>
					{#each others(form) as pair (pair.people[0].code)}
						<fieldset disabled={busy}>
							<legend>
								<strong>{pair.word}</strong>
								{#if isWhole(pair, ticked(form))}
									<span class="whole">{nl.scoring.wholePair}</span>
								{/if}
							</legend>
							{#each pair.people as person (person.code)}
								<label>
									<input
										type="checkbox"
										checked={ticked(form).includes(person.code)}
										onchange={({ currentTarget }) =>
											(unsaved.drafts = tick(
												unsaved.drafts,
												form,
												person.code,
												currentTarget.checked
											))}
									/>
									<span>{person.name}</span>
								</label>
							{/each}
						</fieldset>
					{/each}
					<div class="row">
						<button class="primary" disabled={busy}>{nl.save}</button>
						<span class="muted" role="status">
							{summary(form)}{changed(form) ? `, ${nl.scoring.unsaved}` : ''}
						</span>
					</div>
				</form>
			</details>
		</li>
	{/each}
</ul>
{#if !allChecked || anyChanged}
	<p id="forms-todo" class="muted">
		{allChecked ? nl.scoring.saveFirst : nl.scoring.notAllChecked}
	</p>
{/if}
<div class="row">
	<button disabled={busy} onclick={back}>{nl.scoring.backToFound}</button>
	<button
		class="primary"
		disabled={busy || !allChecked || anyChanged}
		aria-describedby={allChecked && !anyChanged ? undefined : 'forms-todo'}
		onclick={next}
	>
		{nl.scoring.toReveal}
	</button>
</div>

<style>
	.plain > li {
		padding-block: 0.25rem;
	}

	summary {
		overflow-wrap: anywhere;
	}

	.status {
		display: block;
		color: var(--green);
		font: 0.925rem/1.4 var(--body);
	}

	.status.todo {
		color: var(--red);
	}

	form {
		padding-bottom: 0.75rem;
	}

	fieldset {
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}

	legend {
		max-width: 100%;
		padding: 0;
		overflow-wrap: anywhere;
	}

	.whole {
		color: var(--green);
		font-size: 0.925rem;
	}

	label {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		min-height: 2.75rem;
		cursor: pointer;
	}

	label input {
		flex: none;
	}

	label span {
		min-width: 0;
		overflow-wrap: anywhere;
	}

	/* Two short names fit next to each other, which halves a long form. */
	@media (min-width: 30rem) {
		fieldset {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			column-gap: 1rem;
		}

		legend {
			grid-column: 1 / -1;
		}
	}
</style>
