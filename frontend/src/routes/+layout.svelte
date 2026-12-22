<script lang="ts">
	import '@fontsource/special-elite/400.css';
	import '#lib/app.css';
	import PixelScene from '#lib/components/PixelScene.svelte';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<PixelScene />
{@render children()}
