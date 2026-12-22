<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { nl } from '#lib/nl.ts';

	interface Props {
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { api, refresh }: Props = $props();

	const MAX_NAME = 40;

	let raw = $state('');
	let busy = $state(false);
	let error = $state<string | null>(null);
	let result = $state<{ added: number; skipped: string[] } | null>(null);

	const names = $derived(
		raw
			.split(/[,;\n]/)
			.map((name) => name.trim())
			.filter(Boolean)
	);
	const tooLong = $derived(names.filter((name) => [...name].length > MAX_NAME));

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		result = null;
		error = await attempt(async () => {
			result = await api.importPlayers(names);
			raw = '';
		});
		await refresh();
		busy = false;
	}
</script>

<details>
	<summary>{nl.players.importTitle}</summary>
	<form class="stack" onsubmit={submit}>
		<label class="field">
			{nl.players.importLabel}
			<textarea
				bind:value={raw}
				rows="4"
				placeholder={nl.players.importPlaceholder}
				autocapitalize="words"
				spellcheck="false"></textarea>
			<span class="muted">{nl.players.importHint}</span>
		</label>
		{#if tooLong.length > 0}
			<p class="notice error">{nl.players.importTooLong(tooLong)}</p>
		{/if}
		{#if error}<p class="notice error" role="alert">{error}</p>{/if}
		{#if result}
			<p class="notice" role="status">{nl.players.importResult(result.added, result.skipped)}</p>
		{/if}
		<div>
			<button class="primary" disabled={busy || names.length === 0 || tooLong.length > 0}>
				{nl.players.importSubmit(names.length)}
			</button>
		</div>
	</form>
</details>
