<script lang="ts">
	import { attempt, type GameApi } from '#lib/api.ts';
	import { ask } from '#lib/dialog.svelte.ts';
	import { download } from '#lib/download.ts';
	import { list, nl } from '#lib/nl.ts';
	import type { Game, SoulmatesDrawn } from '#lib/types.ts';
	import AbsentToggle from './AbsentToggle.svelte';
	import CodeChain from './CodeChain.svelte';
	import SoulmatesScoring from './SoulmatesScoring.svelte';
	import UndoDraw from './UndoDraw.svelte';

	interface Props {
		game: Game;
		soulmates: SoulmatesDrawn;
		api: GameApi;
		refresh: () => Promise<void>;
	}
	let { game, soulmates, api, refresh }: Props = $props();

	type At = 'list' | 'print' | 'end';
	let busy = $state(false);
	/** Shown next to what was tried. */
	let failure = $state<{ at: At; text: string } | null>(null);

	const names = $derived(new Map(game.players.map((p) => [p.id, p.name])));
	const alone = $derived(soulmates.alone);
	const canReplace = $derived(alone.length > 1 && soulmates.spares.length > 0);
	const replaced = $derived(soulmates.holders.some((holder) => holder.codes.length > 1));

	const isAbsent = (id: number) => soulmates.absent.includes(id);
	const helpers = $derived(new Set(game.players.filter((p) => p.helpsSoulmates).map((p) => p.id)));
	function nameOf(id: number) {
		const note = isAbsent(id)
			? nl.soulmates.isAbsent
			: helpers.has(id)
				? nl.soulmates.isStandIn
				: null;
		return (names.get(id) ?? '') + (note ? ` (${note})` : '');
	}

	async function run(at: At, action: () => Promise<unknown>) {
		busy = true;
		const text = await attempt(action);
		failure = text === null ? null : { at, text };
		await refresh();
		busy = false;
	}

	async function replace() {
		if (!(await ask(nl.soulmates.replaceConfirm, nl.soulmates.replaceSubmit))) return;
		await run('list', api.replaceSoulmates);
	}

	async function end() {
		if (!(await ask(nl.soulmates.endConfirm, nl.soulmates.endSubmit))) return;
		await run('end', () => api.setSoulmatesStage('playing', 'matching'));
	}

	const print = () =>
		run('print', async () => download(await api.soulmatesCards(), nl.soulmates.fileName));
</script>

{#snippet error(at: At)}
	{#if failure?.at === at}<p class="notice error" role="alert">{failure.text}</p>{/if}
{/snippet}

{#if soulmates.scoring}
	<SoulmatesScoring
		scoring={soulmates.scoring}
		dashboardToken={game.dashboardToken}
		{api}
		{refresh}
	/>
{:else}
	<section class="paper">
		<h2>{nl.soulmates.codesTitle}</h2>
		<p class="muted">{nl.soulmates.codesHint}</p>
		{#if alone.length > 0}
			<div class="notice warning stack" role="status">
				<p><strong>{nl.soulmates.alone(alone.map((player) => player.name))}</strong></p>
				{#if canReplace}
					<p>{nl.soulmates.replaceHint}</p>
					<div>
						<button class="primary" disabled={busy} onclick={replace}>
							{nl.soulmates.replaceSubmit}
						</button>
					</div>
				{:else}
					<p>{alone.length > 1 ? nl.soulmates.noSpares : nl.soulmates.onlyOne}</p>
					<ul class="plain">
						{#each alone as player (player.id)}
							<li class="stack">
								<p>
									{player.otherCode
										? nl.soulmates.standIn(player.name, player.otherCode)
										: nl.soulmates.noCard(player.name, soulmates.spares.length > 0)}
								</p>
								{#if player.otherCode || soulmates.spares.length > 0}
									<div>
										<button
											class="primary"
											disabled={busy}
											aria-label={nl.soulmates.standInLabel(player.name)}
											onclick={() => run('list', () => api.standIn(player.id))}
										>
											{nl.soulmates.standInSubmit}
										</button>
									</div>
								{/if}
							</li>
						{/each}
					</ul>
				{/if}
			</div>
		{/if}
		{#if soulmates.standIns.length > 0}
			<div class="notice stack">
				<ul class="plain">
					{#each soulmates.standIns as pair (pair.playerId)}
						<li>
							<p>{nl.soulmates.standsIn(pair.helper, pair.helperCode, pair.name, pair.code)}</p>
							<button
								class="quiet"
								disabled={busy}
								aria-label={nl.soulmates.stopStandInLabel(pair.helper, pair.name)}
								onclick={() => run('list', () => api.stopStandingIn(pair.playerId))}
							>
								{nl.soulmates.stopStandIn}
							</button>
						</li>
					{/each}
				</ul>
				<p class="muted">{nl.soulmates.standInHint}</p>
			</div>
		{/if}
		{#if replaced}<p class="notice">{nl.soulmates.replaced}</p>{/if}
		{@render error('list')}
		<ul class="plain">
			{#each soulmates.holders as holder (holder.id)}
				<li class="holder">
					<span class={['name', { absent: isAbsent(holder.id) }]}>{holder.name}</span>
					{#if holder.codes.length > 0}
						<CodeChain codes={holder.codes} />
					{:else}
						<span class="muted">{nl.soulmates.withoutCard}</span>
					{/if}
					<AbsentToggle
						name={holder.name}
						absent={isAbsent(holder.id)}
						disabled={busy}
						change={(value) => run('list', () => api.setAbsent(holder.id, value))}
					/>
				</li>
			{/each}
		</ul>
	</section>

	<section class="paper">
		<h2>{nl.soulmates.printTitle}</h2>
		<p>{nl.soulmates.printHow}</p>
		{@render error('print')}
		<div>
			<button class="primary" disabled={busy} onclick={print}>{nl.cards.download}</button>
		</div>
	</section>

	<section class="paper">
		<h2>{nl.soulmates.endTitle}</h2>
		<p>{nl.soulmates.endHint}</p>
		{@render error('end')}
		<div><button disabled={busy} onclick={end}>{nl.soulmates.endSubmit}</button></div>
	</section>
{/if}

<section class="paper">
	<details>
		<summary>{nl.soulmates.pairsTitle}</summary>
		<div class="stack">
			<p class="muted">{nl.soulmates.pairsHint}</p>
			<ul class="plain">
				{#each soulmates.pairs as pair (pair.word)}
					<li>
						<p><strong>{pair.word}</strong></p>
						<p>{list(pair.players.map(nameOf))}</p>
					</li>
				{/each}
			</ul>
		</div>
	</details>
	{#if soulmates.spares.length > 0}
		<details>
			<summary>{nl.soulmates.sparesTitle(soulmates.spares.length)}</summary>
			<div class="stack">
				<p class="muted">{nl.soulmates.sparesDrawnHint}</p>
				<ul class="plain">
					{#each soulmates.spares as spare (spare.word)}
						<li class="holder">
							<span class="name">{spare.word}</span>
							{#each spare.codes as code (code)}<span class="code">{code}</span>{/each}
						</li>
					{/each}
				</ul>
			</div>
		</details>
	{/if}
</section>

<UndoDraw
	title={nl.soulmates.undoTitle}
	warnings={[nl.soulmates.undoWarning]}
	gameName={game.name}
	undo={api.undoSoulmates}
	{refresh}
/>

<style>
	:global(section) + section,
	section + :global(section) {
		margin-top: 0.75rem;
	}

	.holder {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0 1rem;
		padding-block: 0.35rem;
	}

	.name {
		flex: 1 1 8rem;
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.absent {
		color: var(--muted);
		text-decoration: line-through;
	}

	.notice li:first-child {
		padding-top: 0;
		border-top: 0;
	}

	.notice .quiet {
		margin-left: -0.6rem;
	}
</style>
