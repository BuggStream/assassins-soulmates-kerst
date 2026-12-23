<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import type { StartedGame } from '#lib/types.ts';
	import DashboardLink from './DashboardLink.svelte';

	interface Props {
		game: StartedGame;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { game, api, refresh }: Props = $props();

	/** Chosen instead of a killer when a player simply stops. */
	const NOBODY = 0;

	let busy = $state(false);
	let victimId = $state<number | null>(null);
	let killerId = $state<number | null>(null);
	let outError = $state<string | null>(null);
	let outResult = $state<string | null>(null);
	let undoError = $state<string | null>(null);
	let endError = $state<string | null>(null);
	let code = $state('');
	let swapError = $state<string | null>(null);
	let swapped = $state<{ oldCode: string; newCode: string } | null>(null);

	const finished = $derived(game.winners.length > 0);
	/** When time is up, only players who are still in can win. */
	const scored = $derived(
		game.out.some(({ killer }) => game.living.some((player) => player.name === killer))
	);

	async function run(action: () => Promise<unknown>) {
		busy = true;
		const message = await attempt(action);
		await refresh();
		busy = false;
		return message;
	}

	async function eliminate(event: SubmitEvent) {
		event.preventDefault();
		const victim = game.living.find((p) => p.id === victimId);
		if (!victim || killerId === null) return;
		const killer = [...game.living, ...game.out].find((p) => p.id === killerId);
		// A kill that is reported late: the killer got caught in the meantime.
		const late = game.out.some((p) => p.id === killerId);
		let question = nl.play.outConfirm(victim.name, killer?.name);
		if (game.living.length === 2) question += ` ${nl.play.lastOne}`;
		if (!(await ask(question, nl.play.outSubmit))) return;
		outResult = null;
		let { codes } = victim;
		outError = await run(async () => {
			if (!killer) {
				// The message names this card, and it may have changed since the last refresh.
				const latest = await api.load();
				if (latest.status === 'started') {
					codes = latest.living.find((p) => p.id === victim.id)?.codes ?? codes;
				}
			}
			await api.eliminate(victim.id, killer?.id ?? null);
		});
		if (outError === null) {
			if (killer) {
				const message = late ? nl.play.outDoneLate : nl.play.outDone;
				outResult = message(victim.name, killer.name);
			} else {
				outResult = finished ? null : nl.play.stopDone(victim.name, codes.at(-1) ?? '');
			}
			victimId = null;
			killerId = null;
		}
	}

	async function end() {
		if (!(await ask(nl.play.endConfirm, nl.play.endSubmit))) return;
		outResult = null;
		endError = await run(() => api.end());
	}

	async function resume() {
		endError = await run(() => api.resume());
	}

	async function undo(player: { id: number; name: string }) {
		if (!(await ask(nl.play.undoConfirm(player.name), nl.proceed))) return;
		outResult = null;
		undoError = await run(() => api.undoElimination(player.id));
	}

	async function swap(event: SubmitEvent) {
		event.preventDefault();
		if (!(await ask(nl.play.swapConfirm(code.trim().toUpperCase()), nl.play.swapSubmit))) return;
		swapped = null;
		swapError = await run(async () => {
			swapped = await api.swap(code);
			code = '';
		});
	}
</script>

<section class="paper">
	{#if finished}
		<h2>{nl.dashboard.winner(game.winners)}</h2>
		{#if game.ended}
			<p>{nl.play.ended}</p>
			<div><button disabled={busy} onclick={resume}>{nl.play.resume}</button></div>
			{#if endError}<p class="notice error" role="alert">{endError}</p>{/if}
		{/if}
	{:else}
		<h2>{nl.play.outTitle}</h2>
		<form class="stack" onsubmit={eliminate}>
			<label class="field">
				{nl.play.victim}
				<select bind:value={victimId} required>
					<option value={null} disabled>{nl.play.choose}</option>
					{#each game.living as player (player.id)}
						<option value={player.id}>{player.name}</option>
					{/each}
				</select>
			</label>
			<label class="field">
				{nl.play.killer}
				<select bind:value={killerId} required>
					<option value={null} disabled>{nl.play.choose}</option>
					<option value={NOBODY}>{nl.play.nobody}</option>
					{#each game.living.filter((p) => p.id !== victimId) as player (player.id)}
						<option value={player.id}>{player.name}</option>
					{/each}
					{#if game.out.length > 0}
						<optgroup label={nl.play.killersOut}>
							{#each game.out as player (player.id)}
								<option value={player.id}>{player.name}</option>
							{/each}
						</optgroup>
					{/if}
				</select>
			</label>
			<div>
				<button class="primary" disabled={busy || victimId === null || killerId === null}>
					{nl.play.outSubmit}
				</button>
			</div>
		</form>
	{/if}
	{#if outError}<p class="notice error" role="alert">{outError}</p>{/if}
	{#if outResult}<p class="notice" role="status">{outResult}</p>{/if}

	<h3>{nl.play.outList(game.out.length)}</h3>
	{#if undoError}<p class="notice error" role="alert">{undoError}</p>{/if}
	<ul class="plain">
		{#each game.out as player, index (player.id)}
			<li class="split">
				<span class="name">
					<strong>{player.name}</strong>
					<span class="muted">{player.killer ? nl.play.by(player.killer) : nl.play.stopped}</span>
				</span>
				{#if index === 0 && !game.ended}
					<button class="quiet" disabled={busy} onclick={() => undo(player)}>{nl.undo}</button>
				{/if}
			</li>
		{:else}
			<li class="muted">{nl.play.nobodyOut}</li>
		{/each}
	</ul>
</section>

{#if !finished}
	<section class="paper">
		<h2>{nl.play.swapTitle}</h2>
		<p>{nl.play.swapHint} {nl.play.spares(game.spareCount)}</p>
		<form class="swap" onsubmit={swap}>
			<label class="field">
				{nl.play.code}
				<input
					class="code"
					bind:value={code}
					required
					maxlength="8"
					autocomplete="off"
					autocapitalize="characters"
					spellcheck="false"
				/>
			</label>
			<button class="primary" disabled={busy}>{nl.play.swapSubmit}</button>
		</form>
		{#if swapError}<p class="notice error" role="alert">{swapError}</p>{/if}
		{#if swapped}
			<div class="notice" role="status">
				<p>{nl.play.swapResult(swapped.oldCode)}</p>
				<p class="code result">{swapped.newCode}</p>
				<p>{nl.play.swapNext}</p>
			</div>
		{/if}
	</section>

	<section class="paper">
		<h2>{nl.play.endTitle}</h2>
		<p>{nl.play.endHint}</p>
		{#if !scored}<p class="muted">{nl.play.endNobody}</p>{/if}
		{#if endError}<p class="notice error" role="alert">{endError}</p>{/if}
		<div><button disabled={busy || !scored} onclick={end}>{nl.play.endSubmit}</button></div>
	</section>
{/if}

<section class="paper">
	<h2>{nl.play.dashboardTitle}</h2>
	<p>{nl.play.dashboardHint}</p>
	<DashboardLink token={game.dashboardToken} />
</section>

<style>
	section + section {
		margin-top: 0.75rem;
	}

	.name {
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.swap {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: 0.5rem;
	}

	.swap input {
		max-width: 14rem;
		font-family: var(--mono);
		text-transform: uppercase;
	}

	.result {
		margin: 0.35rem 0;
		font-size: 2.2rem;
	}
</style>
