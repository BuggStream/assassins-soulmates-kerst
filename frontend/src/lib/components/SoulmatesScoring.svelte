<script lang="ts">
	import { tick } from 'svelte';
	import { attempt, type GameApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import type { SoulmatesScoring } from '#lib/types.ts';
	import SoulmatesForms from './SoulmatesForms.svelte';
	import SoulmatesFound from './SoulmatesFound.svelte';
	import SoulmatesReveal from './SoulmatesReveal.svelte';

	interface Props {
		scoring: SoulmatesScoring;
		dashboardToken: string;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { scoring, dashboardToken, api, refresh }: Props = $props();

	const STAGES = {
		matching: { step: 1, title: nl.scoring.foundTitle },
		guessing: { step: 2, title: nl.scoring.formsTitle },
		revealing: { step: 3, title: nl.scoring.revealTitle }
	};
	const stage = $derived(STAGES[scoring.stage]);

	let busy = $state(false);
	let failure = $state<string | null>(null);
	let heading = $state<HTMLElement>();

	/** Resolves once the screen shows what the server says. */
	async function run(action: () => Promise<unknown>) {
		busy = true;
		failure = await attempt(action);
		await refresh();
		busy = false;
		return failure === null;
	}

	type Stage = SoulmatesScoring['stage'];

	/**
	 * `from` is the stage of the button, and not the current one: that can change
	 * while a question is open.
	 */
	async function go(from: Stage, to: 'playing' | Stage) {
		if (!(await run(() => api.setSoulmatesStage(from, to)))) return;
		// The button is gone now, and the next stage starts at the top.
		await tick();
		heading?.focus();
	}

	async function resume() {
		if (await ask(nl.scoring.resumeConfirm, nl.scoring.resume)) await go('matching', 'playing');
	}
</script>

<section class="paper">
	<div>
		<p class="muted">{nl.scoring.step(stage.step)}</p>
		<h2 bind:this={heading} tabindex="-1">{stage.title}</h2>
	</div>
	{#if failure}<p class="notice error" role="alert">{failure}</p>{/if}
	{#if scoring.stage === 'matching'}
		<SoulmatesFound {scoring} {api} {busy} {run} next={() => go('matching', 'guessing')} />
		<div><button class="quiet" disabled={busy} onclick={resume}>{nl.scoring.resume}</button></div>
	{:else if scoring.stage === 'guessing'}
		<SoulmatesForms
			{scoring}
			{api}
			{busy}
			{run}
			back={() => go('guessing', 'matching')}
			next={() => go('guessing', 'revealing')}
		/>
	{:else if scoring.reveal}
		<SoulmatesReveal
			reveal={scoring.reveal}
			{dashboardToken}
			{api}
			{busy}
			{run}
			back={() => go('revealing', 'guessing')}
		/>
	{/if}
</section>

<style>
	.quiet {
		margin-left: -0.6rem;
	}
</style>
