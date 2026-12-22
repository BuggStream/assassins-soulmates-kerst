<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import type { StartedGame } from '#lib/types.ts';

	interface Props {
		game: StartedGame;
		api: GameApi;
	}
	let { game, api }: Props = $props();

	let busy = $state(false);
	let error = $state<string | null>(null);

	async function download() {
		if (!(await ask(nl.cards.downloadConfirm, nl.cards.downloadSubmit))) return;
		busy = true;
		error = await attempt(async () => {
			const url = URL.createObjectURL(await api.cards());
			const link = document.createElement('a');
			link.href = url;
			link.download = nl.cards.fileName;
			link.click();
			// Safari needs the address for a moment after the click.
			setTimeout(() => URL.revokeObjectURL(url), 60_000);
		});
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
					<span class="chain">
						{#each player.codes as cardCode, index (cardCode)}
							{#if index > 0}<span class="muted" role="img" aria-label={nl.cards.replacedBy}>
									→
								</span>{/if}
							<span class={['code', { old: index < player.codes.length - 1 }]}>{cardCode}</span>
						{/each}
					</span>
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
		<button class="primary" disabled={busy} onclick={download}>{nl.cards.download}</button>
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
</style>
