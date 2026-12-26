<script lang="ts">
	import type { GameApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { list, nl } from '#lib/nl.ts';
	import type { ScorePart, SoulmatesScoring } from '#lib/types.ts';
	import DashboardLink from './DashboardLink.svelte';

	interface Props {
		reveal: NonNullable<SoulmatesScoring['reveal']>;
		dashboardToken: string;
		api: GameApi;
		busy: boolean;
		/** Resolves once the screen shows what the server says. */
		run: (action: () => Promise<unknown>) => Promise<boolean>;
		back: () => Promise<void>;
	}
	let { reveal, dashboardToken, api, busy, run, back }: Props = $props();

	/**
	 * How long to ignore the buttons after a step. The big screen looks for a new
	 * one every second, so a double tap would skip one without showing it.
	 */
	const PAUSE_MS = 1_500;

	/** The last three steps are the finalists, their scores and who guessed whom. */
	const upcoming = $derived.by(() => {
		const left = reveal.steps - reveal.revealed;
		if (left <= 0) return nl.scoring.allShown;
		if (left === 1) return nl.scoring.nextGuesses;
		if (left === 2) return nl.scoring.nextWinner;
		if (left === 3) return nl.scoring.nextFinalists;
		// The places are best first, and are revealed the other way around.
		const place = reveal.places[reveal.places.length - 1 - reveal.revealed];
		return place ? nl.scoring.nextPlace(place.rank, place.teams.length) : '';
	});

	let pausing = $state(false);
	/** Not `disabled`, or the buttons would lose the focus after every step. */
	const waits = $derived(busy || pausing);

	async function show(steps: number) {
		if (waits) return;
		if (!(await run(() => api.setRevealed(reveal.revealed, steps)))) return;
		pausing = true;
		setTimeout(() => (pausing = false), PAUSE_MS);
	}

	async function goBack() {
		const confirmed =
			reveal.revealed === 0 || (await ask(nl.scoring.backToFormsConfirm, nl.scoring.backToForms));
		if (confirmed) await back();
	}

	function explain(parts: ScorePart[]) {
		const totals = new Map<ScorePart['kind'], number>();
		for (const { kind, points } of parts) totals.set(kind, (totals.get(kind) ?? 0) + points);
		return [...totals]
			.map(([kind, points]) => {
				const sign = points < 0 ? '−' : kind === 'start' ? '' : '+';
				return `${nl.soulmatesBoard.parts[kind]} ${sign}${Math.abs(points)}`;
			})
			.join(', ');
	}
</script>

<p>{nl.scoring.revealHint}</p>
<DashboardLink
	token={dashboardToken}
	path="/soulmates"
	openLabel={nl.scoring.openScreen}
	copyLabel={nl.scoring.copyScreen}
/>
<div class="notice" role="status">
	<p><strong>{upcoming}</strong></p>
	<p class="muted">{nl.scoring.progress(reveal.revealed, reveal.steps)}</p>
</div>
<div class="remote">
	<button
		disabled={reveal.revealed === 0}
		aria-disabled={waits}
		onclick={() => show(reveal.revealed - 1)}
	>
		{nl.scoring.previous}
	</button>
	<button
		class="primary"
		disabled={reveal.revealed >= reveal.steps}
		aria-disabled={waits}
		onclick={() => show(reveal.revealed + 1)}
	>
		{nl.scoring.next}
	</button>
</div>
<details>
	<summary>{nl.scoring.spoilerTitle}</summary>
	<ul class="plain">
		<!-- Names can occur twice, so the order is all there is to tell teams apart. -->
		{#each reveal.places as place (place.rank)}
			{#each place.teams as team, index (index)}
				<li class="team">
					<span class="rank">{place.rank}</span>
					<div class="who">
						<p><strong>{list(team.names)}</strong></p>
						<p class="muted">{explain(team.parts)}</p>
					</div>
					<strong>{nl.soulmatesBoard.points(place.score)}</strong>
				</li>
			{/each}
		{/each}
	</ul>
</details>
<div><button disabled={busy} onclick={goBack}>{nl.scoring.backToForms}</button></div>

<style>
	/* Large enough to press without looking away from the big screen. */
	.remote {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
		gap: 0.5rem;
	}

	.remote button {
		min-height: 4rem;
		padding-inline: 0.5rem;
		font-size: 1.1rem;
	}

	.remote button[aria-disabled='true'] {
		opacity: 0.5;
	}

	.team {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 0.75rem;
	}

	.rank {
		min-width: 1.5rem;
		color: var(--muted);
		font-family: var(--display);
	}

	.who {
		flex: 1 1 10rem;
		min-width: 0;
	}
</style>
