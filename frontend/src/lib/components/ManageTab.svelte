<script lang="ts">
	import { goto } from '$app/navigation';
	import { attempt, type GameApi } from '#lib/api.ts';
	import { nl } from '#lib/nl.ts';
	import type { StartedGame } from '#lib/types.ts';

	interface Props {
		game: StartedGame;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { game, api, refresh }: Props = $props();

	let busy = $state(false);
	let copyName = $state('');
	let copyError = $state<string | null>(null);
	let confirmName = $state('');
	let reopenError = $state<string | null>(null);

	async function copy(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		copyError = await attempt(async () => {
			await goto(`/spel/${await api.copyGame(copyName)}`);
			scrollTo(0, 0);
		});
		busy = false;
	}

	async function reopen(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		reopenError = await attempt(() => api.reopen(confirmName));
		await refresh();
		busy = false;
	}
</script>

<section class="paper">
	<h2>{nl.manage.copyTitle}</h2>
	<p>{nl.manage.copyHint}</p>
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
	<section class="paper">
		<details>
			<summary>{nl.manage.reopenTitle}</summary>
			<form class="stack" onsubmit={reopen}>
				<p class="notice warning">{nl.manage.reopenWarning}</p>
				<label class="field">
					{nl.manage.reopenConfirm(game.name)}
					<input bind:value={confirmName} required autocomplete="off" />
				</label>
				{#if reopenError}<p class="notice error" role="alert">{reopenError}</p>{/if}
				<div><button disabled={busy}>{nl.manage.reopenSubmit}</button></div>
			</form>
		</details>
	</section>
{/if}

<style>
	section + section {
		margin-top: 0.75rem;
	}
</style>
