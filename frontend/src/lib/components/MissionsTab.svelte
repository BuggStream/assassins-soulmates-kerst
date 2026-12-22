<script lang="ts">
	import { attempt, type GameApi, type MissionInput } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import type { Mission, SetupGame } from '#lib/types.ts';
	import MissionForm from './MissionForm.svelte';

	interface Props {
		game: SetupGame;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { game, api, refresh }: Props = $props();

	let filter = $state<'all' | 'general' | number>('all');
	let editingId = $state<number | null>(null);
	let error = $state<string | null>(null);

	const names = $derived(new Map(game.players.map((p) => [p.id, p.name])));

	function describe(mission: Mission) {
		const target = names.get(mission.targetId ?? 0);
		const author = names.get(mission.createdBy ?? 0);
		return {
			about: target ? nl.missions.aboutPlayer(target) : nl.missions.generalLabel,
			by: author ? `, ${nl.missions.by(author)}` : ''
		};
	}
	const shown = $derived(
		game.missions.filter(
			(m) =>
				filter === 'all' || (filter === 'general' ? m.targetId === null : m.targetId === filter)
		)
	);

	async function run(action: () => Promise<unknown>) {
		const message = await attempt(action);
		await refresh();
		return message;
	}

	async function update(id: number, mission: MissionInput, seen: MissionInput) {
		const message = await run(() => api.updateMission(id, mission, seen));
		if (message === null) editingId = null;
		return message;
	}

	async function remove({ id, text, targetId }: Mission) {
		if (!(await ask(nl.missions.confirmRemove, nl.remove))) return;
		error = await run(() => api.deleteMission(id, { text, targetId }));
	}
</script>

<section class="paper">
	<h2>{nl.missions.add}</h2>
	<MissionForm {game} save={(mission) => run(() => api.addMission(mission))} />
</section>

<section class="paper list">
	<p class="notice">{nl.missions.hidden(game.hiddenAboutMe)}</p>
	<div class="top">
		<h2>{nl.missions.title(shown.length)}</h2>
		<label class="row">
			{nl.missions.filter}
			<select bind:value={filter}>
				<option value="all">{nl.missions.all}</option>
				<option value="general">{nl.missions.onlyGeneral}</option>
				{#each game.players.filter((p) => p.id !== game.me.id) as player (player.id)}
					<option value={player.id}>{nl.missions.aboutPlayer(player.name)}</option>
				{/each}
			</select>
		</label>
	</div>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	<ul class="plain">
		{#each shown as mission (mission.id)}
			<li>
				{#if editingId === mission.id}
					<MissionForm
						{game}
						{mission}
						save={(changed, seen) => update(mission.id, changed, seen)}
						cancel={() => (editingId = null)}
					/>
				{:else}
					<p class="text">{mission.text}</p>
					<div class="bottom">
						<span class="muted">
							<strong>{describe(mission).about}</strong>{describe(mission).by}
						</span>
						<span>
							<button class="quiet" onclick={() => (editingId = mission.id)}>{nl.edit}</button>
							<button class="quiet" onclick={() => remove(mission)}>{nl.remove}</button>
						</span>
					</div>
				{/if}
			</li>
		{:else}
			<li class="muted">{nl.missions.empty}</li>
		{/each}
	</ul>
</section>

<style>
	.list {
		margin-top: 0.75rem;
	}

	.top,
	.bottom {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.25rem 1rem;
	}

	.top label {
		flex-wrap: nowrap;
		min-width: 0;
	}

	.top select {
		width: auto;
		min-width: 0;
	}

	.text {
		overflow-wrap: anywhere;
	}
</style>
