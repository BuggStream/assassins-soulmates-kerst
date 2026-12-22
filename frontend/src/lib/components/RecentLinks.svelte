<script lang="ts">
	import { ask } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';
	import { forgetLink, recentLinks, type RecentLink } from '#lib/recent.ts';

	let links = $state.raw(recentLinks());
	const reload = () => (links = recentLinks());

	async function forget({ token, game }: RecentLink) {
		if (!(await ask(nl.recent.confirmForget(game), nl.remove))) return;
		forgetLink(token);
		reload();
	}
</script>

<!-- Another tab may open or rename a game. -->
<svelte:window onstorage={reload} />

{#if links.length > 0}
	<section class="paper">
		<h2>{nl.recent.title}</h2>
		<ul class="plain">
			{#each links as link (link.token)}
				<li class="split">
					<a href="/{link.kind}/{link.token}">
						<span class="game">{link.game}</span>
						<span class="muted">
							{link.player
								? nl.recent.role(link.player.name, link.player.isOrganiser)
								: nl.recent.dashboard}
						</span>
					</a>
					<button class="quiet" onclick={() => forget(link)}>{nl.remove}</button>
				</li>
			{/each}
		</ul>
		<p class="muted">{nl.recent.hint}</p>
	</section>
{/if}

<style>
	section {
		margin-bottom: 1rem;
	}

	a {
		display: grid;
		flex: 1;
		min-width: 0;
		color: inherit;
		text-decoration: none;
		overflow-wrap: anywhere;
	}

	.game {
		font-weight: 600;
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	a:hover .game {
		color: var(--red);
	}
</style>
