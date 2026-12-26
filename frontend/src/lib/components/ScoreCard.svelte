<script lang="ts">
	import { cubicOut } from 'svelte/easing';
	import { Tween } from 'svelte/motion';
	import { list, nl } from '#lib/nl.ts';
	import { COUNT_MS, minus, signed, totalOf, type Row, type Seen } from '#lib/soulmates-score.ts';

	interface Props {
		names: string[];
		/** Without them, the score is still secret. */
		rows?: Row[];
		/** Which of the points are visible. The others already take up their room. */
		seen?: Seen;
		/** Shown above the names. */
		place?: string;
		winner?: boolean;
		/** Whether new points draw attention. */
		animated?: boolean;
		/** Only the names and the total, for when there are many next to each other. */
		compact?: boolean;
	}
	let {
		names,
		rows,
		seen = {},
		place,
		winner = false,
		animated = false,
		compact = false
	}: Props = $props();

	const total = $derived(rows ? totalOf(rows, seen) : 0);
	const counting = Tween.of(() => total, { duration: COUNT_MS, easing: cubicOut });
</script>

<article class={{ winner, animated, compact, secret: !rows }}>
	{#if place && !compact}<p class="place">{place}</p>{/if}
	<h3>{list(names)}</h3>
	{#if rows}
		{#if !compact}
			<ul>
				{#each rows as { kind, marks } (kind)}
					<li class={{ hidden: !seen[kind] }}>
						<span class="label">{nl.soulmatesBoard.parts[kind]}</span>
						<span class="marks">
							{#each marks as { points, times }, index (index)}
								<span class={['mark', { hidden: index >= (seen[kind] ?? 0), minus: points < 0 }]}>
									{signed(points)}{times > 1 ? ` × ${times}` : ''}
								</span>
							{/each}
						</span>
					</li>
				{/each}
			</ul>
		{/if}
		<p class="total" role="img" aria-label={nl.soulmatesBoard.points(total)}>
			{minus(Math.round(counting.current))}
		</p>
	{:else}
		<p class="total" role="img" aria-label={nl.soulmatesBoard.secret}>?</p>
	{/if}
</article>

<style>
	article {
		display: flex;
		flex: 0 1 17em;
		flex-direction: column;
		gap: 0.5em;
		min-width: 0;
		padding: 0.9em 1em;
		border: 0.2em solid transparent;
		border-radius: 4px;
		background: var(--paper);
		color: var(--ink);
		text-align: center;
	}

	article.winner {
		border-color: #f2c94c;
		box-shadow: 0 0 1.5em rgb(242 201 76 / 0.5);
	}

	.place {
		color: var(--red);
		font: 0.95em/1.2 var(--display);
	}

	h3 {
		font-size: 1.4em;
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.6em;
		padding: 0.2em 0;
		border-top: 1px solid var(--line);
		line-height: 1.3;
		text-align: left;
	}

	.label {
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.marks {
		display: flex;
		flex: 0 1 auto;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 0.2em;
		/* Four of them next to each other. */
		max-width: 9.4em;
	}

	.mark {
		min-width: 2.1em;
		padding: 0.2em 0.35em 0.05em;
		border-radius: 3px;
		background: var(--green);
		color: #fff;
		font-family: var(--display);
		text-align: center;
		white-space: nowrap;
	}

	.mark.minus {
		background: var(--red);
	}

	/* Keeps its room, so that nothing moves when it appears. */
	.hidden {
		visibility: hidden;
	}

	.animated .mark:not(.hidden) {
		animation: pop 0.35s ease-out;
	}

	.animated .mark.minus:not(.hidden) {
		animation-name: stamp;
	}

	@keyframes pop {
		from {
			opacity: 0;
			transform: translateY(0.6em);
		}
	}

	@keyframes stamp {
		from {
			opacity: 0;
			transform: rotate(-8deg) scale(2.2);
		}
	}

	.total {
		margin-top: auto;
		padding-top: 0.1em;
		font: 2.6em/1.1 var(--display);
	}

	article.compact {
		flex: 0 1 11.5em;
		flex-direction: row;
		align-items: center;
		justify-content: space-between;
		padding: 0.35em 0.7em;
		text-align: left;
	}

	.compact h3 {
		min-width: 0;
		font-size: 1.2em;
	}

	.compact .total {
		flex: none;
		margin: 0;
		font-size: 1.7em;
	}

	.secret .total {
		color: var(--red);
		animation: heartbeat 1.4s ease-in-out infinite;
	}

	@keyframes heartbeat {
		0%,
		40%,
		100% {
			transform: none;
		}

		15%,
		55% {
			transform: scale(1.25);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.animated .mark:not(.hidden),
		.secret .total {
			animation: none;
		}
	}
</style>
