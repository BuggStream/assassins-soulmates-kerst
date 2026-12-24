<script lang="ts">
	import { goto } from '$app/navigation';
	import { attempt, type GameApi } from '#lib/api.ts';
	import { nl } from '#lib/nl.ts';
	import type { StartedGame } from '#lib/types.ts';
	import UndoDraw from './UndoDraw.svelte';

	interface Props {
		game: StartedGame;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { game, api, refresh }: Props = $props();

	let busy = $state(false);
	let copyName = $state('');
	let copyError = $state<string | null>(null);

	async function copy(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		copyError = await attempt(async () => {
			await goto(`/spel/${await api.copyGame(copyName)}`);
			scrollTo(0, 0);
		});
		busy = false;
	}
</script>

<section class="paper">
	<h2>{nl.manage.copyTitle}</h2>
	<p>{nl.manage.copyHint}</p>
	{#if game.players.some((player) => player.helpsSoulmates)}
		<p>{game.me.helpsSoulmates ? nl.manage.copyCodewords : nl.manage.copyNoCodewords}</p>
	{/if}
	{#if !game.me.isOrganiser}<p>{nl.manage.copyOrganiser}</p>{/if}
	<p class="notice">{nl.manage.copyLinks}</p>
	<form class="stack" onsubmit={copy}>
		<label class="field">
			{nl.manage.copyName}
			<input bind:value={copyName} required maxlength="60" autocomplete="off" />
		</label>
		{#if copyError}<p class="notice error" role="alert">{copyError}</p>{/if}
		<div><button class="primary" disabled={busy}>{nl.manage.copySubmit}</button></div>
	</form>
</section>

{#if game.me.isOrganiser}
	<UndoDraw
		title={nl.manage.reopenTitle}
		warnings={game.soulmatesDrawn
			? [nl.manage.reopenWarning, nl.manage.reopenSoulmates]
			: [nl.manage.reopenWarning]}
		gameName={game.name}
		undo={api.reopen}
		{refresh}
	/>
{/if}

<style>
	section + :global(section) {
		margin-top: 0.75rem;
	}
</style>
