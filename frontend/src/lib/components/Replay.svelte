<script lang="ts">
	import { untrack } from 'svelte';
	import { cubicInOut } from 'svelte/easing';
	import { Tween, prefersReducedMotion } from 'svelte/motion';
	import { list, nl } from '#lib/nl.ts';
	import { makeAwards, makeScenes, type Award, type Scene } from '#lib/recap.ts';
	import { makeRing, spread, type Point, type Ring } from '#lib/ring.ts';
	import type { Recap } from '#lib/types.ts';

	interface Props {
		recap: Recap;
		winners: string[];
	}
	let { recap, winners }: Props = $props();

	/** How long somebody who is out stays visible before the circle closes. */
	const CROSSED_MS = 900;
	const CLOSE_MS = 1300;
	const OUT_MS = 2800;
	/**
	 * Label sizes to try, from the nicest to the smallest. The scale is relative to
	 * the text around the circle, and longer names than the longest are cut off.
	 */
	const LABELS = [
		{ scale: 1.15, longest: 14 },
		{ scale: 1.15, longest: 8 },
		{ scale: 1, longest: 8 },
		{ scale: 0.85, longest: 8 }
	];
	/** Between a player and their label. */
	const LABEL_DISTANCE = 0.8;
	/** The mission needs this much width between the players. */
	const MIN_MIDDLE = 22;
	/** The awards get a second scene when their text would have to be smaller than this. */
	const MIN_AWARDS_SCALE = 0.8;

	let width = $state(0);
	let height = $state(0);
	/** How high all awards together are at the smallest scale. */
	let awardsHeight = $state(0);

	const awards = $derived(makeAwards(recap));
	const splitAwards = $derived(awardsHeight > height);
	const scenes = $derived(makeScenes(recap, splitAwards));
	const places = $derived(
		spread(
			scenes.map((s) => s.ring),
			recap.circle.length
		)
	);
	const timeUp = $derived(scenes[scenes.length - 1].ring.length > 1);

	let position = $state(0);
	/** There is a scene less when the screen grows and all awards fit together again. */
	const index = $derived(Math.min(position, scenes.length - 1));
	/** The second half of an elimination: the victim leaves and the circle closes. */
	let out = $state(false);
	let paused = $state(false);
	let hidden = $state(document.hidden);
	const scene = $derived(scenes[index]);
	const goes = $derived(scene.kind === 'kill' || scene.kind === 'stop');
	const hunt = $derived('victim' in scene ? scene : null);
	const ring = $derived(
		out && hunt ? scene.ring.filter((player) => player !== hunt.victim) : scene.ring
	);

	const name = (player: number) => recap.circle[player].name;
	const fractions = new Tween(
		untrack(() => places[0]),
		{ easing: cubicInOut }
	);

	const awardedTo = ({ kind, players }: Award) =>
		kind === 'chain' || kind === 'truce' ? players.map(name).join(' → ') : list(players.map(name));

	/** Long enough to read everything aloud. */
	function duration(scene: Scene) {
		if (scene.kind === 'awards') return 4000 + scene.awards.length * 2500;
		if (!('victim' in scene)) return 7000;
		return 3000 + 45 * scene.mission.length;
	}

	function show(next: number, gliding = false) {
		position = (next + scenes.length) % scenes.length;
		out = false;
		if (!gliding) fractions.set(places[position], { duration: 0 });
	}

	function advance() {
		if (goes && !out) {
			out = true;
			const still = prefersReducedMotion.current;
			fractions.set(places[index + 1], {
				delay: still ? 0 : CROSSED_MS,
				duration: still ? 0 : CLOSE_MS
			});
		} else {
			show(index + 1, out);
		}
	}

	$effect(() => {
		if (paused || hidden) return;
		const timer = setTimeout(advance, out ? OUT_MS : duration(scene));
		return () => clearTimeout(timer);
	});

	let em = $state(16);
	let stage: HTMLElement;
	$effect(() => {
		if (width) em = parseFloat(getComputedStyle(stage).fontSize);
	});

	/** Three quarters of the way around is the left side, because both halves are equal. */
	const leftOf = (ring: Ring) => ring.at(0.75).x;
	/** The width of the longest name in em, in whatever font this device uses. */
	const longestName = $derived.by(() => {
		const context = document.createElement('canvas').getContext('2d');
		if (width === 0 || !context) return 0;
		context.font = `600 100px ${getComputedStyle(stage).fontFamily}`;
		return Math.max(...recap.circle.map((p) => context.measureText(p.name).width)) / 100;
	});
	const labelSize = ({ scale, longest }: (typeof LABELS)[number]) => ({
		// The padding, and a little extra because browsers round differently.
		width: (Math.min(longestName, longest) + 0.7) * em * scale,
		height: 1.6 * em * scale
	});
	/** The first label size at which everybody's name fits, if any. */
	const fit = (count: number) =>
		LABELS.find((label) => {
			const ring = makeRing(width, height, labelSize(label), em * LABEL_DISTANCE);
			return ring.fits(count) && width - 2 * leftOf(ring) >= MIN_MIDDLE * em;
		});
	// The size stays the same during a replay, except when names only fit later on.
	const size = $derived(fit(recap.circle.length) ?? LABELS[LABELS.length - 1]);
	const named = $derived(fit(scene.ring.length) !== undefined);
	const circle = $derived(
		named
			? makeRing(width, height, labelSize(size), em * LABEL_DISTANCE)
			: makeRing(width, height, { width: em, height: em }, 0)
	);

	/** Dots shrink when there are many, so that the arrows between them stay visible. */
	const dot = $derived.by(() => {
		const part = 1 / Math.max(2, scene.ring.length);
		const apart = (from: number) => {
			const [a, b] = [circle.at(from), circle.at(from + part)];
			return Math.hypot(a.x - b.x, a.y - b.y);
		};
		// Players stand closest together either at the top or at the sides.
		return Math.min(em * 0.36, Math.min(apart(-part / 2), apart(0.25 - part / 2)) * 0.18);
	});
	/** The size of the two players that a scene is about. */
	const bigDot = $derived(Math.max(dot * 1.25, em * 0.2));

	/** The part of the circle between two players, without the dots themselves. */
	function arrow(from: number, to: number, radius: number) {
		const samples = Math.max(6, Math.min(200, Math.round(800 / ring.length)));
		const [start, end] = [circle.at(from), circle.at(to)];
		const far = (a: Point, b: Point, distance: number) =>
			Math.hypot(a.x - b.x, a.y - b.y) >= distance;
		const points = Array.from({ length: samples + 1 }, (_, i) =>
			circle.at(from + ((to - from) * i) / samples)
		).filter((p) => far(p, start, radius + dot * 0.5) && far(p, end, radius + dot));
		return points.map((p) => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(' ');
	}

	const arrows = $derived(
		width === 0 || ring.length < 2
			? []
			: ring.map((hunter, rank) => {
					const last = rank === ring.length - 1;
					const target = ring[last ? 0 : rank + 1];
					const from = fractions.current[hunter];
					const to = fractions.current[target] + (last ? 1 : 0);
					const active = hunter === hunt?.hunter;
					return { hunter, active, points: arrow(from, to, active ? bigDot : dot) };
				})
	);

	/** The shift is a percentage of the size of the label itself. */
	function placeLabel(fraction: number) {
		const { x, y, towards } = circle.labelAt(fraction);
		return { x, y, shift: { x: (towards.x - 1) * 50, y: (towards.y - 1) * 50 } };
	}

	const players = $derived(
		width === 0
			? []
			: recap.circle.map((player, place) => ({
					name: player.name,
					place,
					spot: circle.at(fractions.current[place]),
					label: placeLabel(fractions.current[place]),
					gone: !ring.includes(place),
					hunter: place === hunt?.hunter,
					// Whoever is left alone is their own hunter.
					victim: place === hunt?.victim && place !== hunt.hunter,
					winner: hunt === null && winners.includes(player.name)
				}))
	);

	/** Makes the text smaller until it fits between the players. */
	function fitText(node: HTMLElement) {
		// Read, so that this runs again when any of them changes.
		void [scene, inner];
		const text = node.firstElementChild as HTMLElement;
		for (let size = 1; size >= 0.5; size -= 0.05) {
			node.style.fontSize = `${size}em`;
			if (text.offsetHeight <= node.clientHeight) break;
		}
	}
	const inner = $derived.by(() => {
		// The awards get all the space, because the circle doesn't matter there.
		if (width === 0 || scene.kind === 'awards') return { width, height };
		const top = circle.at(0).y;
		return { width: (width - 2 * leftOf(circle)) * 0.72, height: (height - 2 * top) * 0.58 };
	});
</script>

<svelte:document onvisibilitychange={() => (hidden = document.hidden)} />

{#snippet awardList(awards: Award[])}
	<p class="who">{nl.replay.awardsTitle}</p>
	<dl>
		{#each awards as award (award.kind)}
			<div>
				<dt>{nl.replay.awards[award.kind].title}</dt>
				<dd>
					<strong>{awardedTo(award)}</strong>
					<small>{nl.replay.awards[award.kind].why(award.count)}</small>
				</dd>
			</div>
		{/each}
	</dl>
{/snippet}

<section aria-label={nl.replay.title}>
	<div
		class={['stage', { closing: out, clear: scene.kind === 'awards' }]}
		bind:this={stage}
		bind:clientWidth={width}
		bind:clientHeight={height}
	>
		{#if width > 0}
			<svg aria-hidden="true" {width} {height}>
				<defs>
					{#each ['quiet', 'active'] as kind (kind)}
						<marker
							id="head-{kind}"
							class={kind}
							viewBox="0 0 8 8"
							refX="6"
							refY="4"
							markerWidth={kind === 'active' ? 3 : 5}
							markerHeight={kind === 'active' ? 3 : 5}
							orient="auto"
						>
							<path d="M0 0 8 4 0 8z" />
						</marker>
					{/each}
				</defs>
				{#each arrows as { hunter, active, points } (hunter)}
					<polyline
						class={{ active }}
						{points}
						stroke-width={Math.max(1, dot * (active ? 0.6 : 0.3))}
						marker-end="url(#head-{active ? 'active' : 'quiet'})"
					/>
				{/each}
				{#each players as { place, spot, gone, hunter, victim, winner } (place)}
					<circle
						class={{ gone, involved: hunter || victim, winner }}
						cx={spot.x}
						cy={spot.y}
						r={hunter || victim ? bigDot : dot}
					/>
				{/each}
			</svg>
			{#if named}
				{#each players as { place, name, label, gone, hunter, victim } (place)}
					<span
						class={['label', { gone, hunter, victim, out: out && victim }]}
						aria-hidden="true"
						style:left="{label.x}px"
						style:top="{label.y}px"
						style:transform="translate({label.shift.x}%, {label.shift.y}%)"
						style:font-size="{size.scale}em"
						style:max-width="{labelSize(size).width}px"
					>
						{name}
					</span>
				{/each}
			{/if}
			<!-- Never visible: only to measure whether all awards fit on one screen. -->
			<div class="measure" aria-hidden="true" style:font-size="{MIN_AWARDS_SCALE}em">
				<div class="text" bind:offsetHeight={awardsHeight}>{@render awardList(awards)}</div>
			</div>
			<div
				class="middle"
				style:width="{inner.width}px"
				style:height="{inner.height}px"
				{@attach fitText}
			>
				<div class="text">
					{#if scene.kind === 'start'}
						<p class="big">{nl.replay.start(scene.ring.length)}</p>
						<p>{nl.replay.arrows}</p>
					{:else if hunt}
						{#if scene.kind === 'stop'}
							<p class="who">{nl.replay.stop(name(hunt.victim))}</p>
							<p class="note">{nl.replay.unused}</p>
						{:else if hunt.hunter === undefined}
							<p class="who">
								{nl.replay.target} <span class="target">{name(hunt.victim)}</span>
							</p>
							<p class="note">{nl.replay.swapped}</p>
						{:else if hunt.hunter === hunt.victim}
							<p class="who">{nl.replay.survived(name(hunt.victim))}</p>
							<p class="note">{nl.replay.unused}</p>
						{:else}
							<p class="who">
								{name(hunt.hunter)}
								{nl.replay.hunts}
								<span class="target">{name(hunt.victim)}</span>
							</p>
							{#if scene.kind === 'unfinished'}<p class="note">{nl.replay.stillOpen}</p>{/if}
						{/if}
						<div class={['mission', { swapped: scene.kind === 'swap' }]}>
							<p>{hunt.mission}</p>
							{#if out}
								<p class="stamp">{scene.kind === 'stop' ? nl.replay.stopped : nl.replay.out}</p>
							{/if}
						</div>
					{:else if scene.kind === 'awards'}
						{@render awardList(scene.awards)}
					{:else}
						{#if timeUp}<p>{nl.replay.timeUp(scene.ring.length)}</p>{/if}
						<p class="big">{nl.dashboard.winner(winners)}</p>
					{/if}
				</div>
			</div>
		{/if}
	</div>
	<div class="controls">
		<span>
			{hunt?.step ? nl.replay.step(hunt.step, recap.steps.length) : nl.replay.title}
		</span>
		<button
			aria-label={nl.replay.back}
			title={nl.replay.back}
			onclick={() => show(out ? index : index - 1)}
		>
			<svg viewBox="0 0 10 10" aria-hidden="true"><path d="M1 1h2v8H1zM9 1v8L3 5z" /></svg>
		</button>
		<button
			aria-label={paused ? nl.replay.resume : nl.replay.pause}
			title={paused ? nl.replay.resume : nl.replay.pause}
			onclick={() => (paused = !paused)}
		>
			<svg viewBox="0 0 10 10" aria-hidden="true">
				<path d={paused ? 'M2 1l7 4-7 4z' : 'M2 1h2v8H2zM6 1h2v8H6z'} />
			</svg>
		</button>
		<button aria-label={nl.replay.next} title={nl.replay.next} onclick={advance}>
			<svg viewBox="0 0 10 10" aria-hidden="true"><path d="M7 1h2v8H7zM1 1v8l6-4z" /></svg>
		</button>
	</div>
</section>

<style>
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0.4em;
	}

	.stage {
		position: relative;
		/* Everything above and below the replay on a screen it has to fit on. Older
		   browsers only know vh. */
		height: max(24em, calc(100vh - var(--scene-height, 0px) - 11.5em));
		height: max(24em, calc(100dvh - var(--scene-height, 0px) - 11.5em));
		overflow: hidden;
	}

	.stage > svg {
		position: absolute;
		inset: 0;
		transition: opacity 0.3s;
	}

	polyline {
		fill: none;
		stroke: #7f9a8a;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	polyline.active {
		stroke: #e0626b;
	}

	marker {
		fill: #7f9a8a;
	}

	marker.active {
		fill: #e0626b;
	}

	circle {
		fill: var(--paper);
		transition: opacity 0.3s;
	}

	circle.involved {
		fill: #e0626b;
	}

	circle.winner {
		fill: #f2c94c;
	}

	circle.gone {
		opacity: 0;
	}

	.label {
		position: absolute;
		overflow: hidden;
		padding: 0.1em 0.3em;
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

	.label.hunter {
		background: var(--paper);
		color: var(--ink);
	}

	.label.victim {
		background: var(--red);
	}

	.label.out {
		text-decoration: line-through 0.15em;
	}

	.label.gone {
		opacity: 0;
	}

	/* Somebody who is out stays visible until the circle closes. */
	.closing circle.gone,
	.closing > .label.gone {
		transition: opacity 0.6s 0.9s;
	}

	.clear > svg,
	.clear > .label {
		opacity: 0;
		transition: opacity 0.3s;
	}

	.middle {
		position: absolute;
		top: 50%;
		left: 50%;
		display: grid;
		align-items: center;
		text-align: center;
		transform: translate(-50%, -50%);
	}

	.measure {
		position: absolute;
		top: 0;
		left: 0;
		width: 100%;
		text-align: center;
		visibility: hidden;
	}

	.text {
		display: grid;
		gap: 0.5em;
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.big {
		font: 2.4em/1.2 var(--display);
	}

	.who {
		font: 1.7em/1.25 var(--display);
	}

	.target {
		color: #f08a91;
	}

	.note {
		color: #b9c2bb;
	}

	.mission {
		position: relative;
		justify-self: center;
		padding: 0.5em 0.8em;
		border-radius: 4px;
		background: var(--paper);
		color: var(--ink);
		font-size: 1.35em;
		line-height: 1.35;
	}

	.mission.swapped {
		background: var(--paper-dark);
		color: var(--muted);
		text-decoration: line-through;
	}

	/* Only over the edge of the card, so that the text can still be read. */
	.stamp {
		position: absolute;
		top: calc(100% - 0.35em);
		right: -0.4em;
		padding: 0.3em 0.5em 0.15em;
		border: 3px solid var(--red);
		border-radius: 3px;
		background: var(--paper);
		color: var(--red);
		font: 1.1em/1 var(--display);
		text-transform: uppercase;
		transform: rotate(-3deg);
		animation: stamp 0.25s ease-in;
	}

	@keyframes stamp {
		from {
			opacity: 0;
			transform: rotate(-3deg) scale(2);
		}
	}

	dl {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 1em;
		margin: 0.5em 0 0;
	}

	dl div {
		flex: 0 1 16em;
		padding: 0.8em 1em;
		border-radius: 4px;
		background: var(--night-soft);
	}

	dt {
		color: #f08a91;
		font-family: var(--display);
	}

	dd {
		margin: 0;
		line-height: 1.35;
	}

	dd strong {
		display: block;
		font-size: 1.3em;
	}

	dd small {
		font-size: 0.95em;
		color: #b9c2bb;
	}

	.controls {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.4em;
		color: #b9c2bb;
	}

	.controls span {
		min-width: 9em;
		white-space: nowrap;
	}

	button {
		display: grid;
		place-items: center;
		width: 2.75rem;
		min-height: 2.75rem;
		padding: 0;
		border: 0;
		background: none;
		color: inherit;
	}

	button:hover {
		background: var(--night-soft);
	}

	button svg {
		width: 1rem;
		height: 1rem;
		fill: currentColor;
	}

	@media (max-width: 44rem) {
		.stage {
			height: 33em;
		}

		.controls span {
			font-size: 0.9em;
		}

		dl {
			gap: 0.5em;
		}

		dl div {
			flex-basis: 100%;
			padding: 0.4em 0.6em;
		}
	}

	/* The buttons don't fit next to the text here. */
	@media (max-width: 22rem) {
		.controls {
			flex-wrap: wrap;
		}

		.controls span {
			flex-basis: 100%;
			text-align: center;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.stage > svg,
		.stage circle.gone,
		.stage > .label.gone,
		.label,
		circle,
		.stamp {
			transition: none;
			animation: none;
		}
	}
</style>
