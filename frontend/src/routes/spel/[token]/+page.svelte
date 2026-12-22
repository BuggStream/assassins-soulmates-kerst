<script lang="ts">
	import { page } from '$app/state';
	import { ApiError, gameApi } from '#lib/api.ts';
	import MissionsTab from '#lib/components/MissionsTab.svelte';
	import PlayTab from '#lib/components/PlayTab.svelte';
	import PlayersTab from '#lib/components/PlayersTab.svelte';
	import StartTab from '#lib/components/StartTab.svelte';
	import { nl } from '#lib/nl.ts';
	import type { Game } from '#lib/types.ts';

	type Tab = keyof typeof nl.tabs;
	const REFRESH_MS = 20_000;

	const api = $derived(gameApi(page.params.token ?? ''));
	let game = $state.raw<Game | null>(null);
	let failure = $state<ApiError | null>(null);
	let chosen = $state<Tab | null>(null);

	const tabs = $derived<Tab[]>(
		game?.status === 'started' ? ['play', 'players'] : ['players', 'missions', 'start']
	);
	const fallback = $derived<Tab>(
		game?.status === 'started' ? 'play' : game?.me.isOrganiser ? 'players' : 'missions'
	);
	const tab = $derived(chosen && tabs.includes(chosen) ? chosen : fallback);

	// Only the newest answer counts: a slow refresh must not undo a later one.
	let latest = 0;
	async function refresh() {
		const current = ++latest;
		try {
			const loaded = await api.load();
			if (current !== latest) return;
			game = loaded;
			failure = null;
		} catch (error) {
			if (current !== latest) return;
			failure = error instanceof ApiError ? error : new ApiError('internal');
			if (failure.code === 'invalid_link') game = null;
		}
	}

	function refreshIfVisible() {
		if (document.visibilityState === 'visible') refresh();
	}

	// Other moderators work on the same game, so keep the screen up to date.
	$effect(() => {
		refresh();
		const timer = setInterval(refreshIfVisible, REFRESH_MS);
		return () => clearInterval(timer);
	});
</script>

<svelte:document onvisibilitychange={refreshIfVisible} />
<svelte:head><title>{game?.name ?? nl.brand} | {nl.brand}</title></svelte:head>

{#if game}
	<div class="heading">
		<h1>{game.name}</h1>
		<p>{nl.greeting(game.me.name, game.me.isOrganiser)}</p>
	</div>
	<nav aria-label={nl.tabsLabel}>
		{#each tabs as name (name)}
			<button aria-current={tab === name ? 'page' : undefined} onclick={() => (chosen = name)}>
				{nl.tabs[name]}
			</button>
		{/each}
	</nav>
	{#if failure}<p class="notice error" role="alert">{failure.message}</p>{/if}

	{#if tab === 'players'}
		<PlayersTab {game} {api} {refresh} />
	{:else if game.status === 'started'}
		<PlayTab {game} {api} {refresh} />
	{:else if tab === 'missions'}
		<MissionsTab {game} {api} {refresh} />
	{:else}
		<StartTab {game} {api} {refresh} />
	{/if}
{:else if failure?.code === 'invalid_link'}
	<div class="paper">
		<h1>{nl.badLink.title}</h1>
		<p>{nl.badLink.text}</p>
	</div>
{:else if failure}
	<div class="paper">
		<p role="alert">{failure.message}</p>
		<div><button onclick={refresh}>{nl.retry}</button></div>
	</div>
{:else}
	<p class="loading">{nl.loading}</p>
{/if}

<style>
	.heading,
	.loading {
		padding: 0.5rem 0.25rem 1.25rem;
		color: var(--paper);
	}

	nav {
		display: flex;
		gap: 0.25rem;
	}

	/* Dossier tabs that sit on top of the paper. */
	nav button {
		flex: 1;
		padding-inline: 0.4rem;
		border: 0;
		border-radius: 6px 6px 0 0;
		background: var(--night-soft);
		color: var(--paper);
	}

	nav button:hover:not([aria-current]) {
		background: #2c4f3d;
	}

	nav button[aria-current],
	nav button[aria-current]:hover {
		background: var(--paper);
		color: var(--ink);
	}

	nav + :global(*) {
		border-top-left-radius: 0;
		border-top-right-radius: 0;
	}
</style>
