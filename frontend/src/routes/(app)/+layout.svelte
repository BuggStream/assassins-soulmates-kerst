<script lang="ts">
	import Dialog from '#lib/components/Dialog.svelte';
	import { nl } from '#lib/nl.ts';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<header class="site">
	<span class="brand">{nl.brand}</span>
	<span class="stamp" aria-hidden="true">{nl.stamp}</span>
</header>
<main>
	{@render children()}
</main>
<Dialog />
