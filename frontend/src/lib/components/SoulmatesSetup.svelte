<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import type { Game, SoulmatesSetup } from '#lib/types.ts';
	import AbsentToggle from './AbsentToggle.svelte';
	import Checklist from './Checklist.svelte';

	interface Props {
		game: Game;
		soulmates: SoulmatesSetup;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { game, soulmates, api, refresh }: Props = $props();

	let newWord = $state('');
	let input = $state<HTMLInputElement>();
	let busy = $state(false);
	/** Shown next to what was tried. */
	let failure = $state<{ at: 'words' | 'absent' | 'draw'; text: string } | null>(null);

	const pairs = $derived(Math.ceil(soulmates.playing / 2));
	const words = $derived(soulmates.codewords.length);
	const candidates = $derived(game.players.filter((p) => !p.helpsSoulmates));
	const even = $derived(soulmates.playing % 2 === 0);
	const checks = $derived([
		{
			done: soulmates.playing >= soulmates.minPlayers,
			title: nl.soulmates.players(soulmates.playing, soulmates.minPlayers)
		},
		{
			done: even,
			title: nl.soulmates.even,
			detail: even ? undefined : nl.soulmates.odd
		},
		{
			done: words >= pairs,
			title: nl.soulmates.enoughWords,
			detail: nl.soulmates.wordCount(words, pairs)
		}
	]);

	async function run(at: 'words' | 'absent' | 'draw', action: () => Promise<unknown>) {
		busy = true;
		const text = await attempt(action);
		failure = text === null ? null : { at, text };
		await refresh();
		busy = false;
		return text === null;
	}

	async function add(event: SubmitEvent) {
		event.preventDefault();
		if (await run('words', () => api.addCodeword(newWord))) newWord = '';
		input?.focus();
	}

	async function draw() {
		if (!(await ask(nl.soulmates.drawConfirm, nl.soulmates.drawSubmit))) return;
		await run('draw', api.drawSoulmates);
	}
</script>

{#snippet error(at: 'words' | 'absent' | 'draw')}
	{#if failure?.at === at}<p class="notice error" role="alert">{failure.text}</p>{/if}
{/snippet}

<section class="paper">
	<p class="notice">{nl.soulmates.secret}</p>
	<h2>{nl.soulmates.wordsTitle(words)}</h2>
	<form onsubmit={add}>
		<label class="field">
			{nl.soulmates.newWord}
			<input
				bind:this={input}
				bind:value={newWord}
				required
				maxlength="28"
				autocomplete="off"
				enterkeyhint="done"
				aria-describedby="word-hint"
			/>
		</label>
		<button class="primary" disabled={busy}>{nl.players.add}</button>
	</form>
	<p id="word-hint" class="muted">{nl.soulmates.wordHint}</p>
	{@render error('words')}
	{#if words > 0}
		<ul class="plain">
			{#each soulmates.codewords as codeword (codeword.id)}
				<li class="split">
					<span class="word">{codeword.word}</span>
					<button
						class="quiet"
						disabled={busy}
						aria-label="{codeword.word} {nl.remove.toLowerCase()}"
						onclick={() => run('words', () => api.deleteCodeword(codeword.id, codeword.word))}
					>
						{nl.remove}
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</section>

<section class="paper">
	<h2>{nl.soulmates.drawTitle}</h2>
	<Checklist {checks} />
	<p class="muted">{nl.soulmates.sparesHint}</p>
	<details>
		<summary>{nl.soulmates.absentTitle(soulmates.absent.length)}</summary>
		<div class="stack">
			<p class="muted">{nl.soulmates.absentHint}</p>
			{@render error('absent')}
			<ul class="plain">
				{#each candidates as player (player.id)}
					<li class="split">
						<span class="word">{player.name}</span>
						<AbsentToggle
							name={player.name}
							absent={soulmates.absent.includes(player.id)}
							disabled={busy}
							change={(absent) => run('absent', () => api.setAbsent(player.id, absent))}
						/>
					</li>
				{/each}
			</ul>
		</div>
	</details>
	<p class="notice warning">{nl.soulmates.drawExplanation(game.status === 'started')}</p>
	{@render error('draw')}
	<div>
		<button class="primary" disabled={busy || !soulmates.ready} onclick={draw}>
			{nl.soulmates.drawSubmit}
		</button>
	</div>
</section>

<style>
	section + section {
		margin-top: 0.75rem;
	}

	form {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: 0.5rem;
	}

	form .field {
		flex: 1 1 14rem;
	}

	.split {
		padding-block: 0.35rem;
	}

	.word {
		min-width: 0;
		overflow-wrap: anywhere;
	}
</style>
