<script lang="ts">
	import { goto } from '$app/navigation';
	import type { AdminApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import type { GameDetails, GameSummary } from '#lib/types.ts';

	interface Props {
		game: GameSummary;
		api: AdminApi;
		run: (action: () => Promise<unknown>) => Promise<string | null>;
		refresh: () => Promise<void>;
	}
	let { game, api, run, refresh }: Props = $props();
	const id = $props.id();

	let open = $state(false);
	let details = $state.raw<GameDetails | null>(null);
	let busy = $state(false);
	let error = $state<string | null>(null);

	function describe({ target, author, code, state }: GameDetails['missions'][number]) {
		const about = target ? nl.missions.aboutPlayer(target) : nl.missions.generalLabel;
		const by = author ? `, ${nl.missions.by(author)}` : '';
		// Before the start every mission is still a spare.
		return about + by + (code ? ` · ${nl.admin.missionState[state]}` : '');
	}

	async function toggle() {
		open = !open;
		if (!open) return;
		// Always load, because the game goes on in the meantime.
		error = await run(async () => (details = await api.game(game.key)));
	}

	async function openAsOrganiser() {
		busy = true;
		error = await run(async () => goto(`/spel/${await api.organiser(game.key)}`));
		busy = false;
	}

	async function remove() {
		if (!(await ask(nl.admin.confirmRemove(game.name), nl.remove))) return;
		busy = true;
		error = await run(() => api.deleteGame(game.key));
		if (!error) await refresh();
		busy = false;
	}
</script>

<li class="stack">
	<div class="summary">
		<button class="game" aria-expanded={open} aria-controls="{id}-details" onclick={toggle}>
			<span class="name">{game.name}</span>
			<span class="muted">
				{nl.admin.status[game.status]}, {nl.admin.created(game.createdAt)}<br />
				{nl.admin.counts(game)}
			</span>
		</button>
		<div class="actions">
			<button disabled={busy} onclick={openAsOrganiser}>
				{nl.admin.openAsOrganiser}<span class="hidden">: {game.name}</span>
			</button>
			<button class="quiet" disabled={busy} onclick={remove}>
				{nl.remove}<span class="hidden"> {game.name}</span>
			</button>
		</div>
	</div>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	<div id="{id}-details" class="details stack" hidden={!open}>
		{#if details}
			<div>
				<h2>{nl.players.title(details.players.length)}</h2>
				<ul class="plain">
					{#each details.players as player (player.name)}
						<li>
							<strong>{player.name}</strong>
							{#if player.isOrganiser}
								<span class="muted">{nl.players.organiser}</span>
							{:else if player.isModerator}
								<span class="muted">{nl.players.moderator}</span>
							{/if}
							{#if player.kills > 0}
								<span class="muted">· {nl.dashboard.kills(player.kills)}</span>
							{/if}
							{#if player.isOut}
								<p class="muted">
									{player.killer ? nl.admin.killedBy(player.killer) : nl.admin.stopped}
								</p>
							{:else if player.card}
								<p>{nl.admin.hunts(player.card.target)} <em>{player.card.mission}</em></p>
								<p class="code">{player.card.code}</p>
							{/if}
						</li>
					{/each}
				</ul>
			</div>
			<div>
				<h2>{nl.missions.title(details.missions.length)}</h2>
				{#if details.missions.length > 0}
					<ul class="plain">
						{#each details.missions as mission, index (index)}
							<li>
								<p>{mission.text}</p>
								<p class="muted">{describe(mission)}</p>
								{#if mission.code}<p class="code">{mission.code}</p>{/if}
							</li>
						{/each}
					</ul>
				{:else}
					<p class="muted">{nl.missions.empty}</p>
				{/if}
			</div>
		{:else if !error}
			<p>{nl.loading}</p>
		{/if}
	</div>
</li>

<style>
	/* The buttons move below the name on a phone. */
	.summary {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem 1rem;
	}

	.actions {
		display: flex;
	}

	.game {
		display: grid;
		flex: 1 1 14rem;
		min-width: 0;
		padding-inline: 0;
		border-color: transparent;
		font-weight: 400;
		line-height: 1.5;
		text-align: left;
		overflow-wrap: anywhere;
	}

	.name {
		font-weight: 600;
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	.name::before {
		display: inline-block;
		width: 1.1em;
		content: '+';
	}

	[aria-expanded='true'] .name::before {
		content: '–';
	}

	.details {
		padding: 0.9rem;
		background: var(--paper-dark);
	}

	.details[hidden] {
		display: none;
	}

	.details li {
		overflow-wrap: anywhere;
	}

	.details .muted {
		color: var(--ink);
	}

	.hidden {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
	}
</style>
