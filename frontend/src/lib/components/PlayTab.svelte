<script lang="ts">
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
	let printError = $state<string | null>(null);
	let code = $state('');
	let swapError = $state<string | null>(null);
	let swapped = $state<{ oldCode: string; newCode: string } | null>(null);
	let confirmName = $state('');
	let reopenError = $state<string | null>(null);

	async function run(action: () => Promise<unknown>) {
		busy = true;
		const message = await attempt(action);
		busy = false;
		return message;
	}

	async function download() {
		if (!confirm(nl.play.downloadConfirm)) return;
		printError = await run(async () => {
			const url = URL.createObjectURL(await api.cards());
			const link = document.createElement('a');
			link.href = url;
			link.download = nl.play.fileName;
			link.click();
			// Safari needs the address for a moment after the click.
			setTimeout(() => URL.revokeObjectURL(url), 60_000);
		});
	}

	async function swap(event: SubmitEvent) {
		event.preventDefault();
		if (!confirm(nl.play.swapConfirm(code.trim().toUpperCase()))) return;
		swapped = null;
		swapError = await run(async () => {
			swapped = await api.swap(code);
			code = '';
		});
		await refresh();
	}

	async function reopen(event: SubmitEvent) {
		event.preventDefault();
		reopenError = await run(() => api.reopen(confirmName));
		await refresh();
	}
</script>

<section class="paper">
	<h2>{nl.play.codesTitle}</h2>
	<p class="muted">{nl.play.codesHint}</p>
	<ul class="plain codes">
		{#each game.codes as entry (entry.player)}
			<li>
				<span class="name">{entry.player}</span>
				<span class="chain">
					{#each entry.codes as cardCode, index (cardCode)}
						{#if index > 0}<span class="muted" role="img" aria-label={nl.play.replacedBy}>
								→
							</span>{/if}
						<span class={['code', { old: index < entry.codes.length - 1 }]}>{cardCode}</span>
					{/each}
				</span>
			</li>
		{/each}
	</ul>
</section>

<section class="paper">
	<h2>{nl.play.printTitle}</h2>
	<p class="notice warning">{nl.play.printWarning}</p>
	<p>{nl.play.printHow}</p>
	{#if printError}<p class="notice error" role="alert">{printError}</p>{/if}
	<div><button class="primary" disabled={busy} onclick={download}>{nl.play.download}</button></div>
</section>

<section class="paper">
	<h2>{nl.play.swapTitle}</h2>
	<p>{nl.play.swapHint} {nl.play.spares(game.spareCount)}</p>
	<form class="swap" onsubmit={swap}>
		<label class="field">
			{nl.play.code}
			<input
				class="code"
				bind:value={code}
				required
				maxlength="8"
				autocomplete="off"
				autocapitalize="characters"
				spellcheck="false"
			/>
		</label>
		<button class="primary" disabled={busy}>{nl.play.swapSubmit}</button>
	</form>
	{#if swapError}<p class="notice error" role="alert">{swapError}</p>{/if}
	{#if swapped}
		<div class="notice" role="status">
			<p>{nl.play.swapResult(swapped.oldCode)}</p>
			<p class="code result">{swapped.newCode}</p>
			<p>{nl.play.swapNext}</p>
		</div>
	{/if}
</section>

{#if game.me.isOrganiser}
	<section class="paper">
		<details>
			<summary>{nl.play.reopenTitle}</summary>
			<form class="stack" onsubmit={reopen}>
				<p class="notice warning">{nl.play.reopenWarning}</p>
				<label class="field">
					{nl.play.reopenConfirm(game.name)}
					<input bind:value={confirmName} required autocomplete="off" />
				</label>
				{#if reopenError}<p class="notice error" role="alert">{reopenError}</p>{/if}
				<div><button disabled={busy}>{nl.play.reopenSubmit}</button></div>
			</form>
		</details>
	</section>
{/if}

<style>
	section + section {
		margin-top: 0.75rem;
	}

	.codes li {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 1rem;
	}

	.name {
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.chain {
		display: flex;
		flex-wrap: wrap;
		justify-content: end;
		gap: 0.15rem 0.5rem;
	}

	.old {
		color: var(--muted);
		font-weight: 400;
		text-decoration: line-through;
	}

	.swap {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: 0.5rem;
	}

	.swap input {
		max-width: 14rem;
		font-family: var(--mono);
		text-transform: uppercase;
	}

	.result {
		margin: 0.35rem 0;
		font-size: 2.2rem;
	}

	summary {
		font: 1.1rem/1.4 var(--display);
		cursor: pointer;
	}

	details form {
		margin-top: 1rem;
	}
</style>
