<script lang="ts">
	import { page } from '$app/state';
	import { ApiError, loadDashboard } from '#lib/api.ts';
	import Replay from '#lib/components/Replay.svelte';
	import VictoryScene from '#lib/components/VictoryScene.svelte';
	import { nl } from '#lib/nl.ts';
	import { rememberLink } from '#lib/recent.ts';
	import type { Dashboard } from '#lib/types.ts';

	const REFRESH_MS = 5_000;
	/** Longer leaderboards use two columns, so they still fit on a TV. */
	const ONE_COLUMN = 9;
	/** The same once the game is over, when the winner stands above the list. */
	const ONE_COLUMN_FINISHED = 5;
	/** An even longer list then needs the room of the podium. */
	const WITH_PODIUM = 12;
	/** Longer names of winners are smaller, for the same reason. */
	const LONG_NAME = 14;

	let board = $state.raw<Dashboard | null>(null);
	let loadedAt = $state<Date | null>(null);
	let failure = $state<ApiError | null>(null);

	// Equal scores share a rank: 1, 1, 3.
	const ranked = $derived(
		(board?.leaderboard ?? []).map((entry, _, all) => ({
			...entry,
			rank: all.findIndex((other) => other.kills === entry.kills) + 1
		}))
	);

	const long = $derived(ranked.length > (board?.recap ? ONE_COLUMN_FINISHED : ONE_COLUMN));

	async function refresh(token: string) {
		try {
			const loaded = await loadDashboard(token);
			if (loaded.name !== board?.name) {
				rememberLink({ kind: 'dashboard', token, game: loaded.name });
			}
			// Keeps the old objects when nothing changed, or the replay would start over.
			if (board && JSON.stringify(loaded.recap) === JSON.stringify(board.recap)) {
				loaded.recap = board.recap;
			}
			if (JSON.stringify(loaded) !== JSON.stringify(board)) board = loaded;
			loadedAt = new Date();
			failure = null;
		} catch (error) {
			failure = error instanceof ApiError ? error : new ApiError('internal');
			if (failure.code === 'invalid_link') board = null;
		}
	}

	$effect(() => {
		const token = page.params.token ?? '';
		refresh(token);
		const timer = setInterval(() => refresh(token), REFRESH_MS);
		return () => clearInterval(timer);
	});

	// Keeps the screen on where the browser allows it. The lock is lost
	// whenever the page is hidden, so ask again when it returns.
	async function keepAwake() {
		if (document.visibilityState !== 'visible') return;
		await navigator.wakeLock?.request('screen').catch(() => {});
	}
	$effect(() => {
		keepAwake();
	});
</script>

<svelte:document onvisibilitychange={keepAwake} />
<svelte:head><title>{nl.dashboard.title} | {nl.brand}</title></svelte:head>

{#snippet rules()}
	<section class="rules">
		<h2>{nl.dashboard.rulesTitle}</h2>
		<ol>
			{#each nl.dashboard.rules as rule (rule)}<li>{rule}</li>{/each}
		</ol>
	</section>
{/snippet}

{#snippet leaderboard()}
	<section class={['panel', { long }]}>
		<h2>{nl.dashboard.leaderboard}</h2>
		<ol>
			{#each ranked as entry (entry.name)}
				<li class={{ out: entry.out }}>
					<span class="rank">{entry.rank}</span>
					<span class="name">{entry.name}</span>
					<span class="kills" role="img" aria-label={nl.dashboard.kills(entry.kills)}>
						{entry.kills}
					</span>
				</li>
			{:else}
				<li class="empty">{nl.dashboard.noKills}</li>
			{/each}
		</ol>
	</section>
{/snippet}

<main>
	{#if board}
		<header>
			<p>
				<a href="/">{nl.brand}</a>
				{#if board.soulmatesEnded}
					<a class="soulmates" href="/dashboard/{page.params.token}/soulmates">
						{nl.soulmatesBoard.link}
					</a>
				{/if}
			</p>
			<h1>{board.name}</h1>
		</header>
		{#if board.recap}
			<div class={['columns finished', { even: long, crowded: ranked.length > WITH_PODIUM }]}>
				<div class="side">
					<section class="winner">
						<p class={['big', { small: board.winners.join().length > LONG_NAME }]}>
							{nl.dashboard.winner(board.winners)}
						</p>
						<div class="podium"><VictoryScene /></div>
					</section>
					{@render leaderboard()}
				</div>
				{#key board.recap}<Replay recap={board.recap} winners={board.winners} />{/key}
			</div>
		{:else if board.started}
			<div class={['columns', { even: long }]}>
				{@render leaderboard()}
				<div class="side">
					<section>
						<h2>{nl.dashboard.living(board.living.length)}</h2>
						<ul>
							{#each board.living as name (name)}<li>{name}</li>{/each}
						</ul>
					</section>
					<section class="gone">
						<h2>{nl.dashboard.out(board.out.length)}</h2>
						<ul>
							{#each board.out as player (player.name)}
								<li>
									<s>{player.name}</s>
									{#if !player.killed}<small>({nl.dashboard.stopped})</small>{/if}
								</li>
							{:else}
								<li class="empty">{nl.dashboard.nobodyOut}</li>
							{/each}
						</ul>
					</section>
				</div>
				{@render rules()}
			</div>
		{:else}
			<div class="columns signup">
				<section class="panel">
					<h2>{nl.dashboard.signedUp(board.living.length)}</h2>
					<p>{nl.dashboard.checkNames} {nl.dashboard.waiting}</p>
					<ol>
						{#each board.living as name (name)}<li><span class="name">{name}</span></li>{/each}
					</ol>
				</section>
				{@render rules()}
			</div>
		{/if}
		{#if failure && loadedAt}
			<p class="stale" role="status">
				{nl.dashboard.stale(
					loadedAt.toLocaleTimeString('nl', { hour: '2-digit', minute: '2-digit' })
				)}
			</p>
		{/if}
	{:else if failure}
		<p class="waiting">
			{failure.code === 'invalid_link' ? nl.dashboard.badLink : failure.message}
		</p>
	{:else}
		<p class="waiting">{nl.loading}</p>
	{/if}
</main>

<style>
	/* One size that everything scales with, so it is readable across a room. */
	main {
		--unit: clamp(1rem, min(1.15vw, 2.05vh), 3rem);
		display: grid;
		gap: 1.2em;
		align-content: start;
		max-width: none;
		padding: 1.4em 2em calc(var(--scene-height, 0px) + 1em);
		color: var(--paper);
		font-size: var(--unit);
	}

	header p {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		gap: 0 1.5em;
		color: #f08a91;
		font: 1.1em/1.3 var(--display);
	}

	/* The margin takes back the padding, which is only there to make it easier to tap. */
	header a {
		display: inline-block;
		margin-block: -0.5em;
		padding-block: 0.5em;
		color: inherit;
		text-decoration: none;
	}

	header a:hover,
	header .soulmates {
		text-decoration: underline;
		text-underline-offset: 4px;
	}

	h1 {
		font-size: 2.4em;
	}

	h2 {
		margin-bottom: 0.5em;
		font-size: 1.4em;
	}

	.columns {
		display: grid;
		grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
		align-items: start;
		gap: 2em;
	}

	.columns.signup {
		grid-template-columns: minmax(0, 1fr);
	}

	/* Names run down each column, so an alphabetical list is easy to search. */
	.signup .panel ol {
		margin-top: 0.8em;
		columns: 9em;
		column-gap: 1.5em;
	}

	.side {
		display: grid;
		gap: 1.4em;
	}

	ol,
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.panel {
		padding: 1.2em;
		border-radius: 4px;
		background: var(--paper);
		color: var(--ink);
	}

	.panel li {
		display: flex;
		align-items: center;
		gap: 0.7em;
		padding: 0.2em 0;
		border-top: 1px solid var(--line);
		font-size: 1.15em;
		break-inside: avoid;
	}

	.rank {
		width: 1.4em;
		color: var(--muted);
		font-family: var(--display);
	}

	.name {
		flex: 1;
		min-width: 0;
		font-weight: 600;
		overflow-wrap: anywhere;
	}

	.out .name {
		color: var(--muted);
		text-decoration: line-through;
	}

	.kills {
		min-width: 1.9em;
		padding: 0.25em 0.4em 0.1em;
		border-radius: 3px;
		background: var(--red);
		color: #fff;
		font-family: var(--display);
		text-align: center;
	}

	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.45em;
	}

	ul li {
		max-width: 100%;
		padding: 0.3em 0.7em;
		border-radius: 3px;
		background: #2c5a41;
		font-size: 1.15em;
		font-weight: 600;
		overflow-wrap: anywhere;
	}

	.gone li {
		background: #0e1c15;
		color: #b9c2bb;
		font-weight: 400;
	}

	li.empty {
		padding-inline: 0;
		background: none;
		font-weight: 400;
	}

	.rules {
		max-width: 60em;
		padding: 1em 1.2em;
		border-radius: 4px;
		background: var(--night-soft);
	}

	.columns .rules {
		grid-column: 1 / -1;
	}

	.rules ol {
		display: grid;
		gap: 0.3em;
		padding-left: 1.5em;
		list-style: decimal;
	}

	.rules li::marker {
		color: #f08a91;
		font-family: var(--display);
	}

	.winner {
		padding: 0.7em 1em;
		border: 3px solid #e0626b;
		border-radius: 4px;
		background: var(--night);
		text-align: center;
	}

	.big {
		font: 3em/1.2 var(--display);
		overflow-wrap: anywhere;
	}

	.big.small {
		font-size: 1.6em;
	}

	.waiting {
		justify-self: start;
		padding: 0.7em 0.8em;
		border-radius: 4px;
		/* Keeps the moon from shining through the text. */
		background: var(--night-soft);
		font: 1.6em/1.4 var(--display);
	}

	.stale {
		color: #f0b9bd;
	}

	@media (min-width: 44.01rem) {
		.columns.even {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.long ol {
			columns: 2;
			column-gap: 1.5em;
		}
	}

	/* Laptops and TVs: everything on one screen, with the rules in a third column. */
	@media (min-width: 75rem) {
		main {
			--unit: clamp(0.75rem, min(1.15vw, 2.05vh), 3rem);
		}

		.columns {
			grid-template-columns: minmax(0, 4fr) minmax(0, 6fr) minmax(0, 4fr);
			gap: 1.5em;
		}

		.columns.signup {
			grid-template-columns: minmax(0, 10fr) minmax(0, 4fr);
		}

		.columns.finished {
			grid-template-columns: minmax(0, 4fr) minmax(0, 10fr);
		}

		.columns .rules {
			grid-column: auto;
			font-size: 0.92em;
			line-height: 1.4;
		}

		.gone li:not(.empty) {
			padding: 0.2em 0.6em;
			font-size: 1em;
		}

		.columns.even {
			grid-template-columns: minmax(0, 11fr) minmax(0, 9fr) minmax(0, 9fr);
		}

		.columns.finished.even {
			grid-template-columns: minmax(0, 5fr) minmax(0, 9fr);
		}

		/* The winner stands above the list here, so both take up less room. */
		.finished .side {
			gap: 1em;
		}

		.finished.even .winner {
			font-size: 0.8em;
		}

		.finished .panel {
			padding-block: 0.8em;
		}

		.finished .panel li {
			padding-block: 0.12em;
			font-size: 1em;
		}

		.crowded .podium {
			display: none;
		}

		.crowded .panel {
			font-size: 0.8em;
		}

		.finished .name {
			display: -webkit-box;
			overflow: hidden;
			-webkit-box-orient: vertical;
			-webkit-line-clamp: 2;
			line-clamp: 2;
			line-height: 1.25;
		}
	}

	@media (max-width: 44rem) {
		main {
			padding-inline: 1rem;
		}

		h1 {
			font-size: 1.8em;
		}

		.big {
			font-size: 2.2em;
		}

		.columns {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
