<script lang="ts">
	import { nl } from '#lib/nl.ts';

	interface Props {
		/** For screen readers, which read the tick without the rest of the row. */
		name: string;
		absent: boolean;
		disabled: boolean;
		/** Resolves once the screen shows what the server says. */
		change: (absent: boolean) => Promise<unknown>;
	}
	let { name, absent, disabled, change }: Props = $props();

	async function toggle(checkbox: HTMLInputElement) {
		await change(checkbox.checked);
		// Also after a refusal.
		checkbox.checked = absent;
	}
</script>

<label class="row">
	<input
		type="checkbox"
		checked={absent}
		{disabled}
		aria-label={nl.soulmates.absentLabel(name)}
		onchange={(event) => toggle(event.currentTarget)}
	/>
	{nl.soulmates.absent}
</label>

<style>
	label {
		flex: none;
		flex-wrap: nowrap;
		min-height: 2.75rem;
		margin-left: auto;
	}
</style>
