<script lang="ts">
	import type { MissionInput } from '#lib/api.ts';
	import { nl } from '#lib/nl.ts';
	import type { Mission, SetupGame } from '#lib/types.ts';

	interface Props {
		game: SetupGame;
		/** The mission being edited, or nothing for a new one. */
		mission?: Mission;
		/** Resolves to an error message, or `null` when saved. */
		save: (mission: MissionInput, seen: MissionInput) => Promise<string | null>;
		cancel?: () => void;
	}
	let { game, mission, save, cancel }: Props = $props();

	const MAX_LENGTH = 280;

	// Copied on purpose: a background refresh must not overwrite typing.
	// svelte-ignore state_referenced_locally
	const seen: MissionInput = { text: mission?.text ?? '', targetId: mission?.targetId ?? null };
	let text = $state(seen.text);
	let targetId = $state(seen.targetId);
	let field = $state<HTMLTextAreaElement>();
	let busy = $state(false);
	let error = $state<string | null>(null);

	// A moderator could already read an existing mission, so it can't become
	// a secret one about them. The server refuses this too.
	const targets = $derived(
		game.players.filter(
			(p) => p.id !== game.me.id && (!mission || !p.isModerator || p.id === mission.targetId)
		)
	);

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		error = await save({ text, targetId }, seen);
		busy = false;
		if (error === null && !mission) {
			text = '';
			field?.focus();
		}
	}
</script>

<form class="stack" onsubmit={submit}>
	<label class="field">
		{nl.missions.about}
		<select bind:value={targetId}>
			<option value={null}>{nl.missions.general}</option>
			{#each targets as player (player.id)}
				<option value={player.id}>{player.name}</option>
			{/each}
		</select>
		{#if mission}<span class="muted">{nl.missions.moderatorsHint}</span>{/if}
	</label>
	<label class="field">
		{nl.missions.text}
		<textarea
			bind:this={field}
			bind:value={text}
			rows="3"
			required
			maxlength={MAX_LENGTH}
			placeholder={nl.missions.placeholder}></textarea>
		<span class="muted">{nl.missions.textHint} ({nl.missions.left(MAX_LENGTH - text.length)})</span>
	</label>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	<div class="row">
		<button class="primary" disabled={busy}>{mission ? nl.save : nl.missions.add}</button>
		{#if cancel}<button type="button" onclick={cancel}>{nl.cancel}</button>{/if}
	</div>
</form>
