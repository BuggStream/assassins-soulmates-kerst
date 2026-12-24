<script lang="ts">
	import { nl } from '#lib/nl.ts';

	interface Props {
		checks: { done: boolean; title: string; detail?: string }[];
	}
	let { checks }: Props = $props();
</script>

<ul class="plain">
	{#each checks as check (check.title)}
		<li class={{ done: check.done }}>
			<svg
				class="mark"
				viewBox="0 0 20 20"
				role="img"
				aria-label={check.done ? nl.start.done : nl.start.todo}
			>
				<path d={check.done ? 'M3 11l5 5L17 4' : 'M4 4l12 12M16 4L4 16'} />
			</svg>
			<div>
				<p>{check.title}</p>
				{#if check.detail}<p class="muted">{check.detail}</p>{/if}
			</div>
		</li>
	{/each}
</ul>

<style>
	li {
		display: flex;
		gap: 0.75rem;
	}

	.mark {
		flex: none;
		width: 1.1rem;
		height: 1.5rem;
		fill: none;
		stroke: var(--red);
		stroke-width: 3;
	}

	.done .mark {
		stroke: var(--green);
	}
</style>
