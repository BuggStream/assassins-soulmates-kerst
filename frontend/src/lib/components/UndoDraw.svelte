<script lang="ts">
	import { attempt } from '#lib/api.ts';
	import { nl } from '#lib/nl.ts';

	interface Props {
		title: string;
		warnings: string[];
		gameName: string;
		undo: (confirmName: string) => Promise<unknown>;
		refresh: () => Promise<void>;
	}
	let { title, warnings, gameName, undo, refresh }: Props = $props();

	let busy = $state(false);
	let confirmName = $state('');
	let error = $state<string | null>(null);

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		error = await attempt(() => undo(confirmName));
		await refresh();
		busy = false;
	}
</script>

<section class="paper">
	<details>
		<summary>{title}</summary>
		<form class="stack" onsubmit={submit}>
			{#each warnings as warning (warning)}<p class="notice warning">{warning}</p>{/each}
			<label class="field">
				{nl.manage.reopenConfirm(gameName)}
				<input bind:value={confirmName} required autocomplete="off" />
			</label>
			{#if error}<p class="notice error" role="alert">{error}</p>{/if}
			<div><button disabled={busy}>{nl.manage.reopenSubmit}</button></div>
		</form>
	</details>
</section>
