interface Question {
	text: string;
	/** Label of the button that agrees. Without it, the dialog can only be closed. */
	confirm?: string;
	/** Text to select and copy by hand. */
	copy?: string;
	answer: (agreed: boolean) => void;
}

/** The question that `Dialog.svelte` is showing. */
export const dialog = $state<{ question: Question | null }>({ question: null });

const show = (question: Omit<Question, 'answer'>) =>
	new Promise<boolean>((answer) => (dialog.question = { ...question, answer }));

/** Asks for confirmation. Closing the dialog in any other way counts as a no. */
export const ask = (text: string, confirm: string) => show({ text, confirm });

/** Shows text that the user has to copy by hand. */
export const showCopyable = (text: string, copy: string) => show({ text, copy });
