<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { copyText } from '#lib/copy.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import type { Game, Player } from '#lib/types.ts';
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

	const editable = $derived(game.status === 'setup');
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
		if (isModerator || (await ask(nl.players.confirmRevoke(player.name), nl.proceed))) {
			await run(() => api.updatePlayer(player.id, { isModerator }));
		}
		// Show what the server says, also after a refusal.
		checkbox.checked = game.players.find((p) => p.id === player.id)?.isModerator ?? false;
	}

	async function remove(player: Player) {
		if (!(await ask(nl.players.confirmRemove(player.name), nl.remove))) return;
		await run(() => api.deletePlayer(player.id));
	}

	const changeable = (player: Player) => editable && player.canManage;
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

<section class="paper">
	<h2>{nl.players.title(game.players.length)}</h2>
	{#if game.me.isOrganiser}
		<p class="notice">{nl.players.saveYourLink}</p>
		<p class="muted">{nl.players.shareHint}</p>
	{:else if editable}
		<p class="muted">{nl.players.yourPlayers}</p>
		<p class="muted">{nl.players.shareHint} {nl.players.dontOpen}</p>
	{/if}
	{#if !editable}<p class="muted">{nl.players.locked}</p>{/if}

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
						{:else if changeable(player)}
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
					{#if player.token || changeable(player)}
						<div class="row">
							{#if player.token}
								<button onclick={() => copy(player)}>
									{copiedId === player.id ? nl.copied : nl.copyLink}
								</button>
								{#if canShare && player.id !== game.me.id}
									<button onclick={() => share(player)}>{nl.players.shareLink}</button>
								{/if}
							{/if}
							{#if changeable(player)}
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

	.player label {
		min-height: 2.75rem;
	}

	.name {
		min-width: 0;
		font-weight: 600;
		overflow-wrap: anywhere;
	}
</style>
