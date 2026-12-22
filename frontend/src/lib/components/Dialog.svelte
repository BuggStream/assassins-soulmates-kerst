<script lang="ts">
	import { beforeNavigate } from '$app/navigation';
	import { dialog } from '#lib/dialog.svelte.ts';
	import { nl } from '#lib/nl.ts';

	const AGREE = 'yes';
	let element = $state<HTMLDialogElement>();
	const question = $derived(dialog.question);

	$effect(() => element?.showModal());
	beforeNavigate(() => element?.close());

	function finish() {
		question?.answer(element?.returnValue === AGREE);
		dialog.question = null;
	}
</script>

{#if question}
	<dialog bind:this={element} aria-labelledby="dialog-text" onclose={finish} closedby="any">
		<form method="dialog">
			<p id="dialog-text">{question.text}</p>
			{#if question.copy}
				<input
					readonly
					value={question.copy}
					aria-labelledby="dialog-text"
					onfocus={(event) => event.currentTarget.select()}
				/>
			{/if}
			<!-- The safe choice comes first, so it gets the focus. -->
			<div class="row">
				<button>{question.confirm ? nl.cancel : nl.close}</button>
				{#if question.confirm}<button class="primary" value={AGREE}>{question.confirm}</button>{/if}
			</div>
		</form>
	</dialog>
{/if}

<style>
	dialog {
		width: min(26rem, 100% - 2rem);
		padding: 0;
		border: 0;
		border-top: 6px solid var(--red);
		border-radius: 4px;
		background: var(--paper);
		color: var(--ink);
		box-shadow: 0 1rem 3rem rgb(0 0 0 / 0.5);
	}

	dialog::backdrop {
		background: rgb(10 20 15 / 0.75);
	}

	form {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 1.25rem;
		padding: 1.25rem;
	}

	p {
		font-size: 1.05rem;
	}

	.row {
		justify-content: flex-end;
	}
</style>
