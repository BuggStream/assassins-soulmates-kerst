<script lang="ts">
	import { prefersReducedMotion } from 'svelte/motion';
	import { page } from '$app/state';
	import { ApiError, loadSoulmatesBoard } from '#lib/api.ts';
	import GuessCircle from '#lib/components/GuessCircle.svelte';
	import ScoreCard from '#lib/components/ScoreCard.svelte';
	import VictoryScene from '#lib/components/VictoryScene.svelte';
	import { list, nl } from '#lib/nl.ts';
	import { rememberLink } from '#lib/recent.ts';
	import {
		beatsOf,
		byName,
		delaysOf,
		minus,
		ranking,
		rowsOf,
		seenAfter,
		spotlight,
		viewOf
	} from '#lib/soulmates-score.ts';
	import type { SoulmatesBoard } from '#lib/types.ts';

	/** A helper controls this screen from their phone, so it has to follow quickly. */
	const REFRESH_MS = 1_000;
	/** Longer rankings use two columns, so they stay readable on a TV. */
	const ONE_COLUMN = 11;
	/** Longer names of winners are smaller, so that the scores keep their room. */
	const LONG_HEADLINE = 36;
	/** With more teams at once, their cards only fit without the separate points. */
	const FULL_CARDS = 6;

	let board = $state.raw<SoulmatesBoard | null>(null);
	let loadedAt = $state<Date | null>(null);
	let failure = $state<ApiError | null>(null);
	/** How much of the newest scores is visible, see `delaysOf`. */
	let shown = $state(Infinity);
	/** Whether this screen saw the newest scores appear. */
	let animated = $state(false);

	const view = $derived(board ? viewOf(board) : null);
	const teams = $derived(
		(board ? spotlight(board) : []).map((team) => ({ ...team, rows: rowsOf(team.parts) }))
	);
	const beats = $derived(beatsOf(teams.map((team) => team.rows)));
	const delays = $derived(delaysOf(beats, view === 'winner'));
	const seen = $derived(seenAfter(beats, shown));
	const settled = $derived(shown >= delays.length);

	const ranked = $derived(board ? ranking(board, settled) : []);
	const finalists = $derived(byName(board?.finalists ?? [], (names) => names));
	/** Known from the start of the reveal, so that the screen keeps its layout. */
	const long = $derived((board?.teams ?? 0) > ONE_COLUMN);
	/** Neither in the ranking nor in the spotlight. After the finale, teams are in both. */
	const toCome = $derived(
		(board?.teams ?? 0) - ranked.length - (view === 'winner' ? 0 : teams.length + finalists.length)
	);

	const compact = $derived(teams.length + finalists.length > FULL_CARDS);

	const placeName = (rank: number) =>
		teams.filter((team) => team.rank === rank).length > 1
			? nl.soulmatesBoard.shared(rank)
			: nl.soulmatesBoard.place(rank);
	const headline = $derived.by(() => {
		if (view === 'place') return placeName(teams[0].rank);
		if (view !== 'winner' || !settled) return nl.soulmatesBoard.finale;
		const winners = teams.filter((team) => team.rank === 1);
		if (winners.length > FULL_CARDS) return nl.soulmatesBoard.manyWin(winners.length);
		return nl.soulmatesBoard.wins(winners.map((team) => team.names));
	});
	/** For screen readers: only once everybody can see it. */
	const announcement = $derived.by(() => {
		if (view === 'finalists') {
			return `${headline}: ${finalists.map(list).join('; ')}. ${nl.soulmatesBoard.finalistsHint}`;
		}
		if (!settled) return '';
		if (view === 'winner') return headline;
		if (view !== 'place') return '';
		const names = teams.map((team) => list(team.names)).join('; ');
		return `${headline}: ${names}, ${nl.soulmatesBoard.points(teams[0].score)}`;
	});

	function update(loaded: SoulmatesBoard) {
		// Keeps the old object when nothing changed, so that nothing starts over.
		if (JSON.stringify(loaded) === JSON.stringify(board)) return;
		if (loaded.revealed !== board?.revealed || loaded.stage !== board.stage) {
			// After loading the page or going back a step, there is nothing new to see.
			animated =
				board !== null && loaded.revealed > board.revealed && !prefersReducedMotion.current;
			shown = animated ? 0 : Infinity;
		}
		board = loaded;
	}

	$effect(() => {
		const token = page.params.token ?? '';
		let timer: ReturnType<typeof setTimeout>;
		let stopped = false;
		board = null;
		failure = null;

		async function poll() {
			try {
				const loaded = await loadSoulmatesBoard(token);
				if (stopped) return;
				if (loaded.name !== board?.name) {
					rememberLink({ kind: 'dashboard', token, game: loaded.name });
				}
				update(loaded);
				loadedAt = new Date();
				failure = null;
			} catch (error) {
				if (stopped) return;
				failure = error instanceof ApiError ? error : new ApiError('internal');
				if (failure.code === 'invalid_link') board = null;
			}
			// Only now, so there are never two requests at once.
			timer = setTimeout(poll, REFRESH_MS);
		}
		poll();
		return () => {
			stopped = true;
			clearTimeout(timer);
		};
	});

	$effect(() => {
		if (settled) return;
		const timer = setTimeout(() => (shown += 1), delays[shown]);
		return () => clearTimeout(timer);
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

	/**
	 * Makes the content smaller until it fits. Only matters on large screens: on
	 * others the element is as high as its content.
	 */
	function fit(node: HTMLElement) {
		// Read, so that this runs again when any of them changes.
		void [board, settled];
		const content = node.firstElementChild as HTMLElement;
		function resize() {
			for (let size = 1; size >= 0.3; size -= 0.05) {
				content.style.fontSize = `${size}em`;
				if (content.offsetHeight <= node.clientHeight + 1) break;
			}
		}
		resize();
		const observer = new ResizeObserver(resize);
		observer.observe(node);
		return () => observer.disconnect();
	}
</script>

<svelte:document onvisibilitychange={keepAwake} />
<svelte:head><title>{nl.soulmatesBoard.title} | {nl.brand}</title></svelte:head>

{#snippet message(text: string)}
	<p class="waiting">{text}</p>
{/snippet}

{#snippet standings()}
	<div class="side" {@attach fit}>
		<section>
			<h2>{nl.soulmatesBoard.ranking}</h2>
			<ol>
				{#if toCome > 0}<li class="secret">{nl.soulmatesBoard.toCome(toCome)}</li>{/if}
				{#each ranked as team, index (index)}
					<li class={{ first: team.rank === 1 }}>
						<span class="rank">{team.rank}</span>
						<span class="name">{list(team.names)}</span>
						<span class="score" role="img" aria-label={nl.soulmatesBoard.points(team.score)}>
							{minus(team.score)}
						</span>
					</li>
				{/each}
			</ol>
		</section>
	</div>
{/snippet}

<main>
	{#if board}
		<header>
			<p>
				<a href="/">{nl.brand}</a>
				<a class="back" href="/dashboard/{page.params.token}">{nl.soulmatesBoard.back}</a>
			</p>
			<h1>{board.name} <small>{nl.soulmatesBoard.title}</small></h1>
		</header>
		<p class="spoken" role="status">{announcement}</p>
		{#if view === 'playing'}
			{@render message(nl.soulmatesBoard.playing)}
		{:else if view === 'checking'}
			{@render message(nl.soulmatesBoard.checking)}
		{:else if view === 'ready'}
			{@render message(nl.soulmatesBoard.ready)}
		{:else if view === 'guesses' && board.guesses}
			<div class={['columns', { long }]}>
				<section class="guesses">
					<h2>{nl.guesses.title}</h2>
					<GuessCircle guesses={board.guesses} />
				</section>
				{@render standings()}
			</div>
		{:else}
			<div class={['columns', { long }]}>
				{#key board.revealed}
					<section class={['stage', { animated }]}>
						<h2
							class={[
								'headline',
								{ won: view === 'winner' && settled, small: headline.length > LONG_HEADLINE }
							]}
						>
							{headline}
						</h2>
						<div class="cards" {@attach fit}>
							<div class="teams">
								{#if view === 'finalists'}
									{#each finalists as names, index (index)}<ScoreCard {names} {compact} />{/each}
								{:else}
									{#each teams as team, index (index)}
										<ScoreCard
											names={team.names}
											rows={team.rows}
											{seen}
											{compact}
											{animated}
											place={view !== 'winner'
												? undefined
												: settled
													? placeName(team.rank)
													: '\u00a0'}
											winner={view === 'winner' && settled && team.rank === 1}
										/>
									{/each}
								{/if}
							</div>
						</div>
						{#if view === 'finalists'}
							<p class="hint">{nl.soulmatesBoard.finalistsHint}</p>
						{:else if view === 'winner'}
							<div class="podium">
								{#if settled}<VictoryScene />{/if}
							</div>
						{/if}
					</section>
				{/key}
				{@render standings()}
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
		{@render message(failure.code === 'invalid_link' ? nl.dashboard.badLink : failure.message)}
	{:else}
		{@render message(nl.loading)}
	{/if}
</main>

<style>
	/* One size that everything scales with, so it is readable across a room. */
	main {
		--unit: clamp(1rem, min(1.15vw, 2.05vh), 3rem);
		display: flex;
		flex-direction: column;
		gap: 1.2em;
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
	header .back {
		text-decoration: underline;
		text-underline-offset: 4px;
	}

	h1 {
		font-size: 2.4em;
	}

	h1 small {
		color: #b9c2bb;
		font-size: 0.6em;
	}

	/* Not visible, but read aloud. */
	.spoken {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	.columns {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 1.5em;
	}

	.guesses {
		min-width: 0;
	}

	.guesses h2 {
		font-size: 1.6em;
		text-align: center;
	}

	.stage {
		display: flex;
		flex-direction: column;
		gap: 0.8em;
		min-width: 0;
		text-align: center;
	}

	.headline {
		font-size: 2em;
	}

	.headline.won {
		color: #f2c94c;
		font-size: 2.4em;
	}

	.headline.small {
		font-size: 1.5em;
	}

	.animated .headline.won {
		animation: appear 0.5s ease-out;
	}

	.cards {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		align-items: center;
	}

	.teams {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 0.8em;
	}

	.animated .teams {
		animation: appear 0.5s ease-out;
	}

	@keyframes appear {
		from {
			opacity: 0;
			transform: scale(0.8);
		}
	}

	.hint {
		font: 1.4em/1.3 var(--display);
	}

	/* Always as high as the scene in it, so that the cards don't move at the end. */
	.podium {
		min-height: 6.6em;
	}

	.side section {
		padding: 1em 1.2em;
		border-radius: 4px;
		background: var(--paper);
		color: var(--ink);
	}

	.side h2 {
		margin-bottom: 0.4em;
		font-size: 1.4em;
	}

	ol {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 0.6em;
		padding: 0.2em 0;
		border-top: 1px solid var(--line);
		font-size: 1.1em;
		line-height: 1.3;
		break-inside: avoid;
	}

	.secret {
		color: var(--muted);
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

	.score {
		min-width: 2.4em;
		padding: 0.25em 0.4em 0.1em;
		border-radius: 3px;
		background: var(--green);
		color: #fff;
		font-family: var(--display);
		text-align: center;
	}

	.first .score {
		background: #f2c94c;
		color: var(--ink);
	}

	.waiting {
		align-self: flex-start;
		padding: 0.7em 0.8em;
		border-radius: 4px;
		/* Keeps the moon from shining through the text. */
		background: var(--night-soft);
		font: 1.6em/1.4 var(--display);
	}

	.stale {
		color: #f0b9bd;
	}

	/* Laptops and TVs: everything on one screen. Older browsers only know vh. */
	@media (min-width: 75rem) {
		main {
			--unit: clamp(0.75rem, min(1.15vw, 2.05vh), 3rem);
			height: max(38em, 100vh);
			height: max(38em, 100dvh);
		}

		.columns {
			flex: 1;
			grid-template-columns: minmax(0, 10fr) minmax(0, 4fr);
			grid-template-rows: minmax(0, 1fr);
			min-height: 0;
		}

		.columns.long {
			grid-template-columns: minmax(0, 10fr) minmax(0, 7fr);
		}

		.long ol {
			columns: 2;
			column-gap: 1.5em;
		}

		.stage {
			min-height: 0;
		}

		.cards {
			flex: 1;
			min-height: 0;
			font-size: 1.5em;
		}

		.side {
			min-height: 0;
			overflow: hidden;
		}
	}

	@media (max-width: 44rem) {
		main {
			padding-inline: 1rem;
		}

		h1 {
			font-size: 1.8em;
		}

		.headline.won:not(.small) {
			font-size: 2em;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.animated .headline.won,
		.animated .teams {
			animation: none;
		}
	}
</style>
