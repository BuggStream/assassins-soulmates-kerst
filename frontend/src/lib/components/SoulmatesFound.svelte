<script lang="ts">
	import type { GameApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { unsaved } from '#lib/form-drafts.svelte.ts';
	import { isUnsaved } from '#lib/form-drafts.ts';
	import { list, nl } from '#lib/nl.ts';
	import type { SoulmatesScoring } from '#lib/types.ts';

	interface Props {
		scoring: SoulmatesScoring;
		api: GameApi;
		busy: boolean;
		/** Resolves once the screen shows what the server says. */
		run: (action: () => Promise<unknown>) => Promise<boolean>;
		next: () => Promise<void>;
	}
	let { scoring, api, busy, run, next }: Props = $props();

	type Pair = SoulmatesScoring['pairs'][number];
	const pairs = $derived(scoring.pairs.filter((pair) => pair.people.length > 1));
	const alone = $derived(scoring.pairs.filter((pair) => pair.people.length === 1));

	const names = (pair: Pair) => pair.people.map((person) => person.name);

	/** After going back from the forms, forms of this pair may have been filled in already. */
	const hasForm = (pair: Pair) =>
		scoring.forms.some(
			(form) =>
				(form.guessed !== null || isUnsaved(unsaved.drafts, form)) &&
				form.people.some(({ code }) => pair.people.some((person) => person.code === code))
		);

	async function toggle(checkbox: HTMLInputElement, pair: Pair) {
		const { code } = pair.people[0];
		const found = checkbox.checked;
		if (!hasForm(pair) || (await ask(nl.scoring.foundClears(names(pair)), nl.proceed))) {
			await run(() => api.setFound(code, found));
		}
		// Also after a refusal.
		const latest = scoring.pairs.find((other) => other.people.some((p) => p.code === code));
		checkbox.checked = latest?.found ?? false;
	}
</script>

<p>{nl.scoring.foundHint}</p>
{#if pairs.length > 0}
	<ul class="plain">
		{#each pairs as pair (pair.people[0].code)}
			<li>
				<label>
					<span class="who">
						<strong>{list(names(pair))}</strong>
						<span class="muted">{pair.word}</span>
					</span>
					<span class="tick">
						<input
							type="checkbox"
							checked={pair.found}
							disabled={busy}
							aria-label={nl.scoring.foundLabel(names(pair))}
							onchange={(event) => toggle(event.currentTarget, pair)}
						/>
						{nl.scoring.found}
					</span>
				</label>
			</li>
		{/each}
	</ul>
{/if}
{#if alone.length > 0}
	<div>
		<h3>{nl.scoring.aloneTitle}</h3>
		<ul class="plain">
			{#each alone as pair (pair.people[0].code)}
				<li class="who">
					<strong>{pair.people[0].name}</strong>
					<span class="muted">{pair.word}</span>
				</li>
			{/each}
		</ul>
	</div>
{/if}
<div>
	<button class="primary" disabled={busy} onclick={next}>{nl.scoring.toForms}</button>
</div>

<style>
	label {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem 1rem;
		min-height: 2.75rem;
		cursor: pointer;
	}

	.who {
		flex: 1 1 9rem;
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.who .muted {
		display: block;
	}

	.tick {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	h3 {
		margin-bottom: 0.5rem;
	}
</style>
