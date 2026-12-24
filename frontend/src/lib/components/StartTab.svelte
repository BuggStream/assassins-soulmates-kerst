<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import type { SetupGame } from '#lib/types.ts';
	import Checklist from './Checklist.svelte';

	interface Props {
		game: SetupGame;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { game, api, refresh }: Props = $props();

	let busy = $state(false);
	let error = $state<string | null>(null);

	const readiness = $derived(game.readiness);
	const missing = $derived(
		game.players.filter((p) => readiness.moderatorsWithoutMission.includes(p.id)).map((p) => p.name)
	);
	const moderators = $derived(game.players.filter((p) => p.isModerator).length);
	const checks = $derived([
		{
			done: game.players.length >= readiness.minPlayers,
			title: nl.start.players(game.players.length, readiness.minPlayers)
		},
		{
			done: missing.length === 0,
			title: nl.start.moderators,
			detail:
				moderators < 2
					? nl.start.needSecondModerator
					: missing.length > 0
						? nl.start.moderatorsMissing(missing)
						: undefined
		},
		{
			done: readiness.generalAvailable >= readiness.generalNeeded,
			title: nl.start.general,
			detail: nl.start.generalCount(readiness.generalAvailable, readiness.generalNeeded)
		}
	]);

	async function start() {
		if (!(await ask(nl.start.confirm, nl.start.confirmSubmit))) return;
		busy = true;
		error = await attempt(api.start);
		await refresh();
		busy = false;
	}
</script>

<section class="paper">
	<h2>{nl.start.title}</h2>
	<Checklist {checks} />
	<p class="muted">{nl.start.sparesHint}</p>
	<p class="notice warning">{nl.start.explanation}</p>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	<div>
		<button class="primary" disabled={busy || !readiness.ready} onclick={start}>
			{nl.start.submit}
		</button>
	</div>
</section>
