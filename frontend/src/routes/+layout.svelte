<script lang="ts">
	import '@fontsource/special-elite/400.css';
	import '#lib/app.css';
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
