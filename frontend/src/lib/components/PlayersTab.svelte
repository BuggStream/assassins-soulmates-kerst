<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { copyText } from '#lib/copy.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import type { Game, Player } from '#lib/types.ts';
	import DashboardLink from './DashboardLink.svelte';
	import ImportPlayers from './ImportPlayers.svelte';

	interface Props {
		game: Game;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { game, api, refresh }: Props = $props();

	let newName = $state('');
	let input = $state<HTMLInputElement>();
	let editing = $state<{ id: number; name: string } | null>(null);
	let busy = $state(false);
	let error = $state<string | null>(null);
	let copiedId = $state<number | null>(null);

	const editable = $derived(game.status === 'setup' && !game.soulmatesDrawn);
	const canChooseHelpers = $derived(game.me.isOrganiser && !game.soulmatesDrawn);
	const canEdit = (player: Player) => editable && (game.me.isOrganiser || !player.isModerator);
	const canShare = typeof navigator.share === 'function';

	async function run(action: () => Promise<unknown>) {
		busy = true;
		error = await attempt(action);
		await refresh();
		busy = false;
		return error === null;
	}

	async function add(event: SubmitEvent) {
		event.preventDefault();
		if (await run(() => api.addPlayer(newName))) newName = '';
		input?.focus();
	}

	async function rename(event: SubmitEvent) {
		event.preventDefault();
		if (!editing) return;
		const { id, name } = editing;
		if (await run(() => api.updatePlayer(id, { name }))) editing = null;
	}

	async function toggleModerator(player: Player, checkbox: HTMLInputElement) {
		const isModerator = checkbox.checked;
		const question = player.helpsSoulmates
			? nl.players.confirmRevokeHelper(player.name)
			: nl.players.confirmRevoke(player.name);
		if (isModerator || (await ask(question, nl.proceed))) {
			await run(() => api.updatePlayer(player.id, { isModerator }));
		}
		// Show what the server says, also after a refusal.
		checkbox.checked = game.players.find((p) => p.id === player.id)?.isModerator ?? false;
	}

	async function toggleHelper(player: Player, checkbox: HTMLInputElement) {
		const helps = checkbox.checked;
		if (helps || (await ask(nl.players.confirmStopHelping(player.name), nl.proceed))) {
			await run(() => api.setHelper(player.id, helps));
		}
		checkbox.checked = game.players.find((p) => p.id === player.id)?.helpsSoulmates ?? false;
	}

	async function remove(player: Player) {
		if (!(await ask(nl.players.confirmRemove(player.name), nl.remove))) return;
		await run(() => api.deletePlayer(player.id));
	}

	const linkOf = (player: Player) => `${location.origin}/spel/${player.token}`;

	async function copy(player: Player) {
		if (!(await copyText(linkOf(player)))) return;
		copiedId = player.id;
		setTimeout(() => (copiedId = null), 2000);
	}

	function share(player: Player) {
		const text = nl.players.shareText(player.name, game.name);
		// Rejects when the user closes the share sheet, which is fine.
		navigator.share({ text, url: linkOf(player) }).catch(() => {});
	}
</script>

{#snippet lock()}
	<svg viewBox="0 0 16 16" aria-hidden="true">
		<path d="M4.5 7V5a3.5 3.5 0 0 1 7 0v2" />
		<rect x="2.5" y="7" width="11" height="7.5" rx="1.5" />
	</svg>
{/snippet}

<section class="paper">
	<h2>{nl.players.title(game.players.length)}</h2>
	{#if game.me.isOrganiser}
		<p class="notice">{nl.players.saveYourLink}</p>
		<p class="muted">{nl.players.shareHint}</p>
		{#if canChooseHelpers}<p class="muted">{nl.players.helpsHint}</p>{/if}
	{/if}
	{#if game.status === 'started'}
		<p class="muted">{nl.players.locked}</p>
	{:else if game.soulmatesDrawn}
		<p class="muted">{nl.players.lockedSoulmates}</p>
	{:else if !game.me.isOrganiser}
		<p class="muted">{nl.players.notOrganiser}</p>
	{/if}

	{#if editable}
		<form class="add" onsubmit={add}>
			<label class="field">
				{nl.players.newName}
				<input
					bind:this={input}
					bind:value={newName}
					required
					maxlength="40"
					autocomplete="off"
					enterkeyhint="done"
				/>
			</label>
			<button class="primary" disabled={busy}>{nl.players.add}</button>
		</form>
		<ImportPlayers {api} {refresh} />
	{/if}
	{#if game.status === 'setup'}
		<details>
			<summary>{nl.players.dashboardTitle}</summary>
			<div class="stack">
				<p>{nl.players.dashboardHint}</p>
				<DashboardLink token={game.dashboardToken} />
			</div>
		</details>
	{/if}
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}

	<ul class="plain">
		{#each game.players as player (player.id)}
			<li>
				{#if editing?.id === player.id}
					<form class="add" onsubmit={rename}>
						<label class="field">
							{nl.players.newName}
							<input bind:value={editing.name} required maxlength="40" autocomplete="off" />
						</label>
						<div class="row">
							<button class="primary" disabled={busy}>{nl.save}</button>
							<button type="button" onclick={() => (editing = null)}>{nl.cancel}</button>
						</div>
					</form>
				{:else}
					<div class="player">
						<span class="name">
							{player.name}
							{#if player.id === game.me.id}<span class="muted">({nl.players.you})</span>{/if}
						</span>
						{#if player.isOrganiser}
							<span class="muted">{nl.players.organiser}</span>
						{:else if editable && game.me.isOrganiser}
							<label class="row">
								<input
									type="checkbox"
									checked={player.isModerator}
									disabled={busy}
									onchange={(event) => toggleModerator(player, event.currentTarget)}
								/>
								{nl.players.moderator}
							</label>
						{:else if player.isModerator}
							<span class="muted">{nl.players.moderator}</span>
						{/if}
					</div>
					{#if canChooseHelpers && player.isModerator}
						<label class="row helps">
							<input
								type="checkbox"
								checked={player.helpsSoulmates}
								disabled={busy}
								onchange={(event) => toggleHelper(player, event.currentTarget)}
							/>
							{nl.players.helps}
						</label>
					{:else if player.helpsSoulmates}
						<p class="muted">{nl.players.helps}</p>
					{/if}
					{#if player.token || canEdit(player)}
						<div class="row">
							{#if player.token}
								<button class="secret" onclick={() => copy(player)}>
									{@render lock()}
									{copiedId === player.id ? nl.copied : nl.copyLink}
								</button>
								{#if canShare && player.id !== game.me.id}
									<button class="secret" onclick={() => share(player)}>
										{@render lock()}
										{nl.players.shareLink}
									</button>
								{/if}
							{/if}
							{#if canEdit(player)}
								<button
									class="quiet"
									onclick={() => (editing = { id: player.id, name: player.name })}
								>
									{nl.players.rename}
								</button>
								{#if !player.isOrganiser}
									<button class="quiet" disabled={busy} onclick={() => remove(player)}>
										{nl.remove}
									</button>
								{/if}
							{/if}
						</div>
					{/if}
				{/if}
			</li>
		{/each}
	</ul>
</section>

<style>
	.add {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: 0.5rem;
	}

	.add .field {
		flex: 1 1 14rem;
	}

	.player {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		min-height: 2.25rem;
	}

	.player label,
	.helps {
		min-height: 2.75rem;
	}

	/* Stands out from other buttons: whoever gets this link can read nearly every mission. */
	.secret {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		border: 2px dashed #8a5a00;
		background: #f8dc94;
	}

	.secret:hover:not(:disabled) {
		background: #f1cb6a;
	}

	.secret svg {
		width: 1rem;
		height: 1rem;
		fill: currentcolor;
	}

	.secret path {
		fill: none;
		stroke: currentcolor;
		stroke-width: 2;
	}

	.name {
		min-width: 0;
		font-weight: 600;
		overflow-wrap: anywhere;
	}
</style>
