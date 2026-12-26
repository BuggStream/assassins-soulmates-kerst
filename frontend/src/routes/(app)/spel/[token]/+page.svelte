<script lang="ts">
	import { page } from '$app/state';
	import { ApiError, gameApi } from '#lib/api.ts';
	import CardsTab from '#lib/components/CardsTab.svelte';
	import GameTitle from '#lib/components/GameTitle.svelte';
	import ManageTab from '#lib/components/ManageTab.svelte';
	import MissionsTab from '#lib/components/MissionsTab.svelte';
	import PlayTab from '#lib/components/PlayTab.svelte';
	import PlayersTab from '#lib/components/PlayersTab.svelte';
	import SoulmatesDrawn from '#lib/components/SoulmatesDrawn.svelte';
	import SoulmatesSetup from '#lib/components/SoulmatesSetup.svelte';
	import StartTab from '#lib/components/StartTab.svelte';
	import { unsaved } from '#lib/form-drafts.svelte.ts';
	import { cleanDrafts } from '#lib/form-drafts.ts';
	import { nl } from '#lib/nl.ts';
	import { rememberLink } from '#lib/recent.ts';
	import type { Game } from '#lib/types.ts';

	type Tab = keyof typeof nl.tabs;
	const REFRESH_MS = 20_000;

	const api = $derived(gameApi(page.params.token ?? ''));
	let game = $state.raw<Game | null>(null);
	let failure = $state<ApiError | null>(null);
	let chosen = $state<Tab | null>(null);

	const soulmatesTab = $derived<Tab[]>(game?.soulmates ? ['soulmates'] : []);
	const tabs = $derived<Tab[]>(
		game?.status === 'started'
			? ['play', 'cards', ...soulmatesTab, 'players', 'manage']
			: ['players', 'missions', 'start', ...soulmatesTab]
	);
	// Until somebody is out, handing out the cards is what matters.
	const fallback = $derived<Tab>(
		game?.status === 'started'
			? game.out.length > 0
				? 'play'
				: 'cards'
			: game?.me.isOrganiser
				? 'players'
				: 'missions'
	);
	const tab = $derived(chosen && tabs.includes(chosen) ? chosen : fallback);

	// Only the newest answer counts: a slow refresh must not undo a later one.
	let latest = 0;
	async function refresh() {
		const current = ++latest;
		const token = page.params.token ?? '';
		try {
			const loaded = await api.load();
			if (current !== latest) return;
			// Only when opened or renamed, so a refresh doesn't undo removing it from the list.
			if (loaded.name !== game?.name) {
				rememberLink({ kind: 'spel', token, game: loaded.name, player: loaded.me });
			}
			game = loaded;
			const scoring = game.soulmates?.status === 'drawn' ? game.soulmates.scoring : null;
			unsaved.drafts = cleanDrafts(unsaved.drafts, scoring);
			failure = null;
		} catch (error) {
			if (current !== latest) return;
			failure = error instanceof ApiError ? error : new ApiError('internal');
			if (failure.code === 'invalid_link') game = null;
		}
	}

	function open(name: Tab) {
		chosen = name;
		refresh();
	}

	function refreshIfVisible() {
		if (document.visibilityState === 'visible') refresh();
	}

	// Other moderators work on the same game, so keep the screen up to date.
	$effect(() => {
		// After copying a game, never show the old one under the link of the new one.
		game = null;
		failure = null;
		chosen = null;
		refresh();
		const timer = setInterval(refreshIfVisible, REFRESH_MS);
		return () => clearInterval(timer);
	});
</script>

<svelte:document onvisibilitychange={refreshIfVisible} />
<svelte:head><title>{game?.name ?? nl.brand} | {nl.brand}</title></svelte:head>

{#if game}
	<GameTitle {game} {api} {refresh} />
	<nav aria-label={nl.tabsLabel}>
		{#each tabs as name (name)}
			<button aria-current={tab === name ? 'page' : undefined} onclick={() => open(name)}>
				{nl.tabs[name]}
			</button>
		{/each}
	</nav>
	{#if failure}<p class="notice error" role="alert">{failure.message}</p>{/if}

	{#if tab === 'players'}
		<PlayersTab {game} {api} {refresh} />
	{:else if tab === 'soulmates' && game.soulmates}
		{#if game.soulmates.status === 'drawn'}
			<SoulmatesDrawn {game} soulmates={game.soulmates} {api} {refresh} />
		{:else}
			<SoulmatesSetup {game} soulmates={game.soulmates} {api} {refresh} />
		{/if}
	{:else if game.status === 'started'}
		{#if tab === 'cards'}
			<CardsTab {game} {api} />
		{:else if tab === 'manage'}
			<ManageTab {game} {api} {refresh} />
		{:else}
			<PlayTab {game} {api} {refresh} />
		{/if}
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
		flex: 1 1 auto;
		min-width: 0;
		padding-inline: 0.25rem;
		/* Five tabs have to fit on a phone. */
		font-size: min(0.95rem, 3.9vw);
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
