<script lang="ts">
	import { copyText } from '#lib/copy.ts';
	import { nl } from '#lib/nl.ts';

	interface Props {
		token: string;
	}
	let { token }: Props = $props();

	let copied = $state(false);
	const url = $derived(`${location.origin}/dashboard/${token}`);

	async function copy() {
		copied = await copyText(url);
		setTimeout(() => (copied = false), 2000);
	}
</script>

<div class="row">
	<a class="button" href={url} target="_blank">{nl.dashboard.open}</a>
	<button type="button" onclick={copy}>{copied ? nl.copied : nl.dashboard.copyLink}</button>
</div>
