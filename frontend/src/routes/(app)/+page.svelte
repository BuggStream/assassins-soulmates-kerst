<script lang="ts">
	import { goto } from '$app/navigation';
	import { attempt, createGame } from '#lib/api.ts';
	import RecentLinks from '#lib/components/RecentLinks.svelte';
	import { nl } from '#lib/nl.ts';

	let name = $state('');
	let organiser = $state('');
	let password = $state('');
	let busy = $state(false);
	let error = $state<string | null>(null);

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		error = await attempt(async () => {
			const token = await createGame(name, organiser, password);
			await goto(`/spel/${token}`);
		});
		busy = false;
	}
</script>

<svelte:head><title>{nl.home.title} | {nl.brand}</title></svelte:head>

<RecentLinks />

<form class="paper" onsubmit={submit}>
	<h1>{nl.home.title}</h1>
	<p>{nl.home.intro}</p>
	<label class="field">
		{nl.home.gameName}
		<input bind:value={name} required maxlength="60" autocomplete="off" />
		<span class="muted">{nl.home.gameNameHint}</span>
	</label>
	<label class="field">
		{nl.home.yourName}
		<input bind:value={organiser} required maxlength="40" autocomplete="given-name" />
		<span class="muted">{nl.home.yourNameHint}</span>
	</label>
	<label class="field">
		{nl.home.password}
		<input type="password" bind:value={password} required autocomplete="off" />
		<span class="muted">{nl.home.passwordHint}</span>
	</label>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	<div><button class="primary" disabled={busy}>{nl.home.submit}</button></div>
</form>
