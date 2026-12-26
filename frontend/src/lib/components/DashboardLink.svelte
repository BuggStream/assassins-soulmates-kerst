<script lang="ts">
	import { copyText } from '#lib/copy.ts';
	import { nl } from '#lib/nl.ts';

	interface Props {
		token: string;
		/** Another screen that belongs to the scoreboard. */
		path?: string;
		openLabel?: string;
		copyLabel?: string;
	}
	let {
		token,
		path = '',
		openLabel = nl.dashboard.open,
		copyLabel = nl.dashboard.copyLink
	}: Props = $props();

	let copied = $state(false);
	const url = $derived(`${location.origin}/dashboard/${token}${path}`);

	async function copy() {
		copied = await copyText(url);
		setTimeout(() => (copied = false), 2000);
	}
</script>

<div class="row">
	<a class="button" href={url} target="_blank">{openLabel}</a>
	<button type="button" onclick={copy}>{copied ? nl.copied : copyLabel}</button>
</div>
