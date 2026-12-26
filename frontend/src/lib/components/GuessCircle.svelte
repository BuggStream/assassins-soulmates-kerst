<script lang="ts">
	import {
		arrowRole,
		curve,
		makeArrows,
		makeViews,
		namesOf,
		personRoles,
		viewDuration,
		viewOf
	} from '#lib/guess-circle.ts';
	import { nl } from '#lib/nl.ts';
	import { makeRing, type Point } from '#lib/ring.ts';
	import type { Guesses } from '#lib/types.ts';

	interface Props {
		guesses: Guesses;
	}
	let { guesses }: Props = $props();

	/** Label sizes to try, from the nicest to the smallest. Longer names are cut off. */
	const LABELS = [
		{ scale: 1.15, longest: 14 },
		{ scale: 1.15, longest: 8 },
		{ scale: 1, longest: 8 },
		{ scale: 0.85, longest: 8 }
	];
	/** Between a person and their label, in em. */
	const LABEL_DISTANCE = 0.8;
	/** The text needs this much width between the people, in em. */
	const MIN_MIDDLE = 18;
	/** With more arrows than this, they get thinner and fainter. */
	const MANY_ARROWS = 40;

	let width = $state(0);
	let height = $state(0);
	let em = $state(16);
	let stage: HTMLElement;
	$effect(() => {
		if (width) em = parseFloat(getComputedStyle(stage).fontSize);
	});

	const count = $derived(guesses.circle.length);
	const views = $derived(makeViews(guesses));
	let position = $state(0);
	const index = $derived(Math.min(position, views.length - 1));
	const view = $derived(views[index]);
	const names = $derived(view === null ? null : namesOf(guesses, view));
	const roles = $derived(view === null ? null : personRoles(guesses, view));

	let paused = $state(false);
	let hidden = $state(document.hidden);
	/** A number, so that loading the same guesses again doesn't restart the timer. */
	const duration = $derived(viewDuration(guesses, view));
	const moves = $derived(views.length > 1 && !paused && !hidden);

	const show = (next: number) => (position = (next + views.length) % views.length);

	$effect(() => {
		if (!moves) return;
		const next = index + 1;
		const timer = setTimeout(() => show(next), duration);
		return () => clearTimeout(timer);
	});

	/** The width of the longest name in em, in whatever font this device uses. */
	const longestName = $derived.by(() => {
		const context = document.createElement('canvas').getContext('2d');
		if (width === 0 || !context) return 0;
		context.font = `600 100px ${getComputedStyle(stage).fontFamily}`;
		return Math.max(0, ...guesses.circle.map((name) => context.measureText(name).width)) / 100;
	});
	const labelSize = ({ scale, longest }: (typeof LABELS)[number]) => ({
		// The padding, and a little extra because browsers round differently.
		width: (Math.min(longestName, longest) + 0.7) * em * scale,
		height: 1.6 * em * scale
	});
	const size = $derived(
		LABELS.find((label) => {
			const ring = makeRing(width, height, labelSize(label), em * LABEL_DISTANCE);
			return ring.fits(count) && width - 2 * ring.at(0.75).x >= MIN_MIDDLE * em;
		})
	);
	const circle = $derived(
		size
			? makeRing(width, height, labelSize(size), em * LABEL_DISTANCE)
			: makeRing(width, height, { width: em, height: em }, 0)
	);

	/** Half a place further, so that the left and right side mirror each other. */
	const fraction = (person: number) => (person + 0.5) / count;
	const spots = $derived(guesses.circle.map((_, person) => circle.at(fraction(person))));
	const center = $derived({ x: width / 2, y: height / 2 });

	/** The least room between two people next to each other. */
	const apart = $derived(
		Math.min(
			em * 4,
			...spots.map((spot, person) => {
				const next = spots[(person + 1) % count];
				return count > 1 ? Math.hypot(spot.x - next.x, spot.y - next.y) : Infinity;
			})
		)
	);
	/** Dots shrink when there are many, so that the lines between them stay visible. */
	const dot = $derived(Math.max(2, Math.min(em * 0.36, apart * 0.18)));

	const middleOf = (people: number[]): Point => ({
		x: people.reduce((sum, person) => sum + spots[person].x, 0) / people.length,
		y: people.reduce((sum, person) => sum + spots[person].y, 0) / people.length
	});

	const all = $derived(makeArrows(guesses));
	const thin = $derived(Math.max(1, em * (all.length > MANY_ARROWS ? 0.05 : 0.08)));
	const thick = $derived(Math.max(2, em * 0.14));
	const arrows = $derived.by(() => {
		if (width === 0) return [];
		const drawn = all.map((arrow) => {
			const role = view === null ? 'plain' : arrowRole(guesses, arrow, view);
			const stroke = role === 'given' || role === 'received' ? thick : thin;
			const { people } = guesses.forms[arrow.team];
			const clear = { from: people.length > 1 ? 0 : dot * 1.5, to: dot * 1.4 + stroke };
			return {
				role,
				stroke,
				path: curve(middleOf(people), spots[arrow.person], center, clear)
			};
		});
		// What is highlighted goes on top.
		return [
			...drawn.filter(({ role }) => role === 'other' || role === 'plain'),
			...drawn.filter(({ role }) => role === 'given' || role === 'received')
		];
	});

	const people = $derived(
		width === 0
			? []
			: guesses.circle.map((name, person) => {
					const { x, y, towards } = circle.labelAt(fraction(person));
					return {
						name,
						spot: spots[person],
						// A percentage of the size of the label itself.
						label: { x, y, shift: { x: (towards.x - 1) * 50, y: (towards.y - 1) * 50 } },
						role: roles ? roles[person] : 'plain'
					};
				})
	);
	/** Easy to hit without covering the neighbours. */
	const target = $derived(Math.max(16, Math.min(44, apart)));

	const inner = $derived.by(() => {
		if (width === 0) return { width: 0, height: 0 };
		const [left, top] = [circle.at(0.75).x, circle.at(0).y];
		return { width: (width - 2 * left) * 0.74, height: (height - 2 * top) * 0.6 };
	});

	/** Makes the text smaller until it fits between the people. */
	function fitText(node: HTMLElement) {
		// Read, so that this runs again when any of them changes.
		void [names, inner];
		const text = node.firstElementChild as HTMLElement;
		for (let size = 1; size >= 0.5; size -= 0.05) {
			node.style.fontSize = `${size}em`;
			if (text.scrollHeight <= node.clientHeight) break;
		}
	}
</script>

<svelte:document onvisibilitychange={() => (hidden = document.hidden)} />

{#snippet line(kind: string)}
	<svg class="sample" viewBox="0 0 30 10" aria-hidden="true">
		<path class={kind} d="M1 5h{kind === 'given' || kind === 'received' ? 21 : 28}" />
		{#if kind === 'given'}<path class="tip given" d="M20 1l8 4-8 4z" />{/if}
		{#if kind === 'received'}<path class="tip received" d="M20 1l7 4-7 4" />{/if}
	</svg>
{/snippet}

<section aria-label={nl.guesses.title}>
	<div class="stage" bind:this={stage} bind:clientWidth={width} bind:clientHeight={height}>
		{#if width > 0}
			<svg class="lines" aria-hidden="true" {width} {height}>
				<defs>
					{#each ['plain', 'given'] as kind (kind)}
						<marker
							id="guess-head-{kind}"
							class={kind}
							viewBox="0 0 8 8"
							refX="6"
							refY="4"
							markerWidth={kind === 'given' ? 4 : 6}
							markerHeight={kind === 'given' ? 4 : 6}
							orient="auto"
						>
							<path d="M0 0 8 4 0 8z" />
						</marker>
					{/each}
					<!-- Open, to tell it apart without colors as well. -->
					<marker
						id="guess-head-received"
						class="received"
						viewBox="0 0 8 8"
						refX="6.5"
						refY="4"
						markerWidth="4.5"
						markerHeight="4.5"
						orient="auto"
					>
						<path d="M1 1 7 4 1 7" />
					</marker>
				</defs>
				{#each guesses.pairs as pair, i (i)}
					{#if pair.people.length === 2}
						<line
							class={{ missed: !pair.found }}
							x1={spots[pair.people[0]].x}
							y1={spots[pair.people[0]].y}
							x2={spots[pair.people[1]].x}
							y2={spots[pair.people[1]].y}
							stroke-width={Math.max(2, dot * 0.6)}
						/>
					{/if}
				{/each}
				{#each arrows as { role, stroke, path }, i (i)}
					<path
						class={['arrow', role, { many: arrows.length > MANY_ARROWS }]}
						d={path}
						stroke-width={stroke}
						marker-end={role === 'other'
							? undefined
							: `url(#guess-head-${role === 'plain' ? 'plain' : role})`}
					/>
				{/each}
				{#each people as { spot, role }, i (i)}
					<circle
						class={role}
						cx={spot.x}
						cy={spot.y}
						r={role === 'plain' || role === 'other' ? dot : dot * 1.3}
					/>
				{/each}
			</svg>

			{#if names || views.length === 1}
				<div
					class="middle"
					style:width="{inner.width}px"
					style:height="{inner.height}px"
					{@attach fitText}
				>
					<div class="text">
						{#if names}
							<p>
								{#if names.guessed.length > 0}
									{@render line('given')}
									{nl.guesses.guessed(names.team, names.guessed)}
								{:else}
									{nl.guesses.guessedNobody(names.team)}
								{/if}
							</p>
							<p>
								{#if names.by.length > 0}
									{@render line('received')}
									{nl.guesses.guessedBy(names.by)}
								{:else}
									{nl.guesses.guessedByNobody}
								{/if}
							</p>
						{:else}
							<p>{nl.guesses.none}</p>
						{/if}
					</div>
				</div>
			{/if}

			{#each people as { name, spot, label, role }, i (i)}
				{#if size}
					<button
						class={['label', role]}
						title={name}
						aria-label={nl.guesses.show(name)}
						disabled={views.length === 1}
						style:left="{label.x}px"
						style:top="{label.y}px"
						style:transform="translate({label.shift.x}%, {label.shift.y}%)"
						style:font-size="{size.scale}em"
						style:max-width="{labelSize(size).width}px"
						onclick={() => show(viewOf(guesses, views, i))}
					>
						{name}
					</button>
				{:else}
					<button
						class="spot"
						title={name}
						aria-label={nl.guesses.show(name)}
						disabled={views.length === 1}
						style:left="{spot.x}px"
						style:top="{spot.y}px"
						style:width="{target}px"
						style:height="{target}px"
						onclick={() => show(viewOf(guesses, views, i))}
					></button>
				{/if}
			{/each}
		{/if}
	</div>

	<div class="legend">
		{#if views.length > 1}<span>{nl.guesses.intro}</span>{/if}
		{#if guesses.pairs.some((pair) => pair.found)}
			<span>{@render line('found')} {nl.guesses.foundLine}</span>
		{/if}
		{#if guesses.pairs.some((pair) => !pair.found && pair.people.length === 2)}
			<span>{@render line('missed')} {nl.guesses.missedLine}</span>
		{/if}
	</div>

	{#if views.length > 1}
		<div class="controls">
			<button class="all" disabled={view === null} onclick={() => show(0)}>
				{nl.guesses.overview}
			</button>
			<button
				class="icon"
				aria-label={nl.guesses.back}
				title={nl.guesses.back}
				onclick={() => show(index - 1)}
			>
				<svg viewBox="0 0 10 10" aria-hidden="true"><path d="M1 1h2v8H1zM9 1v8L3 5z" /></svg>
			</button>
			<button
				class="icon"
				aria-label={paused ? nl.guesses.resume : nl.guesses.pause}
				title={paused ? nl.guesses.resume : nl.guesses.pause}
				onclick={() => (paused = !paused)}
			>
				<svg viewBox="0 0 10 10" aria-hidden="true">
					<path d={paused ? 'M2 1l7 4-7 4z' : 'M2 1h2v8H2zM6 1h2v8H6z'} />
				</svg>
			</button>
			<button
				class="icon"
				aria-label={nl.guesses.next}
				title={nl.guesses.next}
				onclick={() => show(index + 1)}
			>
				<svg viewBox="0 0 10 10" aria-hidden="true"><path d="M7 1h2v8H7zM1 1v8l6-4z" /></svg>
			</button>
		</div>
	{/if}
</section>

<style>
	section {
		--given: #8fdcae;
		--received: #f08a91;
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0.4em;
		color: var(--paper);
	}

	.stage {
		position: relative;
		/* Everything above and below the circle on a screen it has to fit on. Older
		   browsers only know vh. */
		height: max(24em, calc(100vh - var(--scene-height, 0px) - 14em));
		height: max(24em, calc(100dvh - var(--scene-height, 0px) - 14em));
		overflow: hidden;
	}

	.lines {
		position: absolute;
		top: 0;
		left: 0;
	}

	line,
	.sample .found,
	.sample .missed {
		stroke: #f2c94c;
	}

	line.missed,
	.sample .missed {
		stroke-dasharray: 5 4;
	}

	.arrow {
		fill: none;
		stroke: #b9c2bb;
		stroke-linecap: round;
		opacity: 0.6;
	}

	.arrow.many {
		opacity: 0.35;
	}

	.arrow.other {
		opacity: 0.12;
	}

	.arrow.given,
	.arrow.received {
		opacity: 1;
	}

	.arrow.given,
	.sample .given {
		stroke: var(--given);
	}

	.arrow.received,
	.sample .received {
		stroke: var(--received);
		stroke-dasharray: 5 5;
	}

	marker {
		fill: #b9c2bb;
	}

	marker.given {
		fill: var(--given);
	}

	marker.received {
		fill: none;
		stroke: var(--received);
		stroke-width: 1.6;
	}

	circle {
		fill: var(--paper);
	}

	circle.team {
		fill: #f2c94c;
	}

	circle.given,
	circle.both {
		fill: var(--given);
	}

	circle.received {
		fill: var(--received);
	}

	circle.both {
		stroke: var(--received);
		stroke-width: 2;
	}

	circle.other {
		opacity: 0.45;
	}

	.label {
		position: absolute;
		overflow: hidden;
		min-height: 0;
		padding: 0.1em 0.3em;
		border: 0;
		border-radius: 3px;
		background: #2c5a41;
		color: var(--paper);
		font-weight: 600;
		line-height: 1.4;
		text-overflow: ellipsis;
		white-space: nowrap;
		transition:
			opacity 0.3s,
			background 0.3s;
	}

	.label:disabled,
	.spot:disabled {
		opacity: 1;
		cursor: default;
	}

	.label:hover:not(:disabled) {
		background: #3a7556;
	}

	.label.team,
	.label.team:hover:not(:disabled) {
		background: var(--paper);
		color: var(--ink);
	}

	.label.given,
	.label.both,
	.label.given:hover:not(:disabled),
	.label.both:hover:not(:disabled) {
		background: var(--given);
		color: var(--ink);
	}

	.label.received,
	.label.received:hover:not(:disabled) {
		background: var(--red);
	}

	.label.both {
		box-shadow: inset 0 0 0 0.15em var(--red);
	}

	.label.other {
		opacity: 0.55;
	}

	.label:focus-visible,
	.spot:focus-visible {
		z-index: 1;
		opacity: 1;
		/* Inside, because the stage cuts off what sticks out. */
		outline-offset: -3px;
	}

	.spot {
		position: absolute;
		min-height: 0;
		padding: 0;
		border: 0;
		border-radius: 50%;
		background: none;
		transform: translate(-50%, -50%);
	}

	.spot:hover:not(:disabled) {
		background: rgba(246, 241, 228, 0.25);
	}

	.middle {
		position: absolute;
		top: 50%;
		left: 50%;
		display: grid;
		/* Keeps the text within this height, whatever its length. */
		grid-template-rows: minmax(0, 1fr);
		align-items: center;
		justify-items: center;
		text-align: center;
		transform: translate(-50%, -50%);
		/* The people around it stay within reach. */
		pointer-events: none;
	}

	.text {
		display: grid;
		gap: 0.5em;
		min-width: 0;
		max-width: 100%;
		max-height: 100%;
		overflow-y: auto;
		padding: 0.6em 0.9em;
		border-radius: 4px;
		/* Arrows run underneath. */
		background: rgba(20, 39, 29, 0.9);
		pointer-events: auto;
	}

	.text p {
		font-size: 1.35em;
		line-height: 1.35;
		overflow-wrap: anywhere;
	}

	.sample {
		width: 1.8em;
		height: 0.6em;
		vertical-align: 0.05em;
	}

	.sample path {
		fill: none;
		stroke-width: 2.5;
	}

	.sample .tip {
		stroke-width: 2;
		stroke-dasharray: none;
	}

	.sample .tip.given {
		fill: var(--given);
	}

	.legend {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 0.2em 1.5em;
		color: #b9c2bb;
		line-height: 1.4;
		text-align: center;
	}

	.controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 0.4em;
		color: #b9c2bb;
	}

	.controls button {
		border: 0;
		background: none;
		color: inherit;
	}

	.controls button:hover:not(:disabled) {
		background: var(--night-soft);
	}

	.controls .all {
		padding-inline: 0.8rem;
		font-size: 1em;
	}

	.icon {
		display: grid;
		place-items: center;
		width: 2.75rem;
		padding: 0;
	}

	.icon svg {
		width: 1rem;
		height: 1rem;
		fill: currentColor;
	}

	@media (max-width: 44rem) {
		.stage {
			height: 33em;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.label {
			transition: none;
		}
	}
</style>
