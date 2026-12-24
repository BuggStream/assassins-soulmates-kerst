/** Saves a file made by the server. */
export function download(file: Blob, name: string) {
	const url = URL.createObjectURL(file);
	const link = document.createElement('a');
	link.href = url;
	link.download = name;
	link.click();
	// Safari needs the address for a moment after the click.
	setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
