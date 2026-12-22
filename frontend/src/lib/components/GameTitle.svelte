<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { nl } from '#lib/nl.ts';
	import type { Game } from '#lib/types.ts';

	interface Props {
		game: Game;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { game, api, refresh }: Props = $props();

	/** The name being typed, or `null` when not renaming. */
	let draft = $state<string | null>(null);
	let busy = $state(false);
	let error = $state<string | null>(null);

	async function rename(event: SubmitEvent) {
		event.preventDefault();
		const name = draft ?? '';
		busy = true;
		error = await attempt(() => api.renameGame(name));
		if (error === null) {
			await refresh();
			draft = null;
		}
		busy = false;
	}
</script>

<div class="heading">
	{#if draft === null}
		<div class="row title">
			<h1>{game.name}</h1>
			{#if game.me.isOrganiser}
				<button class="quiet" onclick={() => (draft = game.name)}>{nl.renameGame}</button>
			{/if}
		</div>
	{:else}
		<form class="stack" onsubmit={rename}>
			<label class="field">
				{nl.home.gameName}
				<input bind:value={draft} required maxlength="60" autocomplete="off" />
			</label>
			{#if error}<p role="alert">{error}</p>{/if}
			<div class="row">
				<button class="primary" disabled={busy}>{nl.save}</button>
				<button type="button" onclick={() => (draft = null)}>{nl.cancel}</button>
			</div>
		</form>
	{/if}
	<p>{nl.greeting(game.me.name, game.me.isOrganiser)}</p>
</div>

<style>
	.heading {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0.5rem;
		padding: 0.25rem 0.25rem 1.25rem;
		color: var(--paper);
	}

	/* Lines up the text of the button with the name when it wraps below it. */
	.title {
		margin-left: -0.6rem;
	}

	h1 {
		margin-left: 0.6rem;
	}

	button:not(.primary) {
		border-color: var(--paper);
		color: var(--paper);
	}

	button.quiet {
		border-color: transparent;
	}

	button:not(.primary):hover {
		background: var(--night-soft);
	}
</style>
