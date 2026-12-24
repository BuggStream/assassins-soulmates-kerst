<script lang="ts">
	import { nl } from '#lib/nl.ts';

	/** The last code is valid. The ones before it were replaced. */
	let { codes }: { codes: string[] } = $props();
</script>

<span class="chain">
	{#each codes as code, index (code)}
		{#if index > 0}<span class="muted" role="img" aria-label={nl.cards.replacedBy}> → </span>{/if}
		<span class={['code', { old: index < codes.length - 1 }]}>{code}</span>
	{/each}
</span>

<style>
	.chain {
		display: flex;
		flex-wrap: wrap;
		justify-content: end;
		gap: 0.15rem 0.5rem;
	}

	.code {
		white-space: nowrap;
	}

	.old {
		color: var(--muted);
		font-weight: 400;
		text-decoration: line-through;
	}
</style>
