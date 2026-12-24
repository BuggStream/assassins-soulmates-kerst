<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { download } from '#lib/download.ts';
	import { nl } from '#lib/nl.ts';
	import type { StartedGame } from '#lib/types.ts';
	import CodeChain from './CodeChain.svelte';

	interface Props {
		game: StartedGame;
		api: GameApi;
	}
	let { game, api }: Props = $props();

	let busy = $state(false);
	let error = $state<string | null>(null);

	async function print() {
		if (!(await ask(nl.cards.downloadConfirm, nl.cards.downloadSubmit))) return;
		busy = true;
		error = await attempt(async () => download(await api.cards(), nl.cards.fileName));
		busy = false;
	}
</script>

<!-- The last player standing has nobody left to hunt. -->
{#if game.living.length > 1}
	<section class="paper">
		<h2>{nl.cards.codesTitle}</h2>
		<p class="muted">{nl.cards.codesHint}</p>
		<ul class="plain">
			{#each game.living as player (player.id)}
				<li class="split">
					<span class="name">{player.name}</span>
					<CodeChain codes={player.codes} />
				</li>
			{/each}
		</ul>
	</section>
{/if}

<section class="paper">
	<h2>{nl.cards.printTitle}</h2>
	<p class="notice warning">{nl.cards.printWarning}</p>
	<p>{nl.cards.printHow}</p>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	<div>
		<button class="primary" disabled={busy} onclick={print}>{nl.cards.download}</button>
	</div>
</section>

<style>
	section + section {
		margin-top: 0.75rem;
	}

	.name {
		min-width: 0;
		overflow-wrap: anywhere;
	}
</style>
