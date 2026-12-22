<script lang="ts">
	import { onMount } from 'svelte';
	import { savedSession, saveSession } from '#lib/admin-session.ts';
	import { adminApi, ApiError, attempt, logInAsAdmin } from '#lib/api.ts';
	import AdminGame from '#lib/components/AdminGame.svelte';
	import { nl } from '#lib/nl.ts';
	import type { GameSummary } from '#lib/types.ts';

	let token = $state(savedSession());
	let password = $state('');
	let games = $state.raw<GameSummary[] | null>(null);
	let busy = $state(false);
	let error = $state<string | null>(null);

	const api = $derived(token ? adminApi(token) : null);

	function setSession(value: string | null) {
		token = value;
		saveSession(value);
		games = null;
	}

	/** Like `attempt`, but an expired session leads back to the password. */
	async function run(action: () => Promise<unknown>) {
		return attempt(async () => {
			try {
				await action();
			} catch (failure) {
				if (failure instanceof ApiError && failure.code === 'logged_out') {
					setSession(null);
					error = failure.message;
				}
				throw failure;
			}
		});
	}

	async function load() {
		error = await run(async () => (games = (await api?.games()) ?? null));
	}

	async function logIn(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		error = await attempt(async () => setSession(await logInAsAdmin(password)));
		if (!error) {
			password = '';
			await load();
		}
		busy = false;
	}

	async function logOut() {
		const failure = await run(async () => api?.logOut());
		// Without a connection the session would live on, so say so.
		if (token) error = failure;
		if (!failure) setSession(null);
	}

	onMount(() => {
		if (token) load();
	});
</script>

<svelte:head><title>{nl.admin.title} | {nl.brand}</title></svelte:head>

{#if !api}
	<form class="paper" onsubmit={logIn}>
		<h1>{nl.admin.title}</h1>
		<p>{nl.admin.intro}</p>
		<label class="field">
			{nl.admin.password}
			<input type="password" bind:value={password} required autocomplete="current-password" />
		</label>
		{#if error}<p class="notice error" role="alert">{error}</p>{/if}
		<div><button class="primary" disabled={busy}>{nl.admin.logIn}</button></div>
	</form>
{:else}
	<section class="paper">
		<div class="split">
			<h1>{nl.admin.title}</h1>
			<button class="quiet" onclick={logOut}>{nl.admin.logOut}</button>
		</div>
		{#if error}
			<p class="notice error" role="alert">{error}</p>
			<div><button onclick={load}>{nl.retry}</button></div>
		{/if}
		{#if games}
			<p class="notice warning">{nl.admin.spoilers}</p>
			{#if games.length > 0}
				<ul class="plain">
					{#each games as game (game.key)}
						<AdminGame {game} {api} {run} refresh={load} />
					{/each}
				</ul>
			{:else}
				<p>{nl.admin.empty}</p>
			{/if}
		{:else if !error}
			<p>{nl.loading}</p>
		{/if}
	</section>
{/if}
