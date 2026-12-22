<script lang="ts">
	import { startClock } from '#lib/pixel-clock.ts';
	import { VICTORY_HEIGHT, createVictoryScene, type VictoryScene } from '#lib/pixel-victory.ts';

	let canvas: HTMLCanvasElement;

	$effect(() => {
		const ctx = canvas.getContext('2d')!;
		let scene: VictoryScene | undefined;
		const clock = startClock((tick) => scene?.draw(ctx, tick));

		function resize() {
			const { clientWidth, clientHeight } = canvas.parentElement!;
			if (!clientWidth || !clientHeight) return;
			// Whole device pixels keep every scene pixel equally large.
			const ratio = devicePixelRatio || 1;
			const size = Math.max(1, Math.floor((clientHeight * ratio) / VICTORY_HEIGHT)) / ratio;
			const width = Math.floor(clientWidth / size);
			canvas.style.width = `${width * size}px`;
			canvas.style.height = `${VICTORY_HEIGHT * size}px`;
			if (scene && canvas.width === width) return;
			canvas.width = width;
			canvas.height = VICTORY_HEIGHT;
			scene = createVictoryScene(width);
			clock.redraw();
		}

		const observer = new ResizeObserver(resize);
		observer.observe(canvas.parentElement!);
		return () => {
			observer.disconnect();
			clock.stop();
		};
	});
</script>

<div aria-hidden="true">
	<canvas bind:this={canvas}></canvas>
</div>

<style>
	div {
		position: relative;
		height: 6.6em;
		overflow: hidden;
	}

	canvas {
		/* Out of the layout, so that the canvas cannot widen its own frame. */
		position: absolute;
		bottom: 0;
		left: 0;
		display: block;
		image-rendering: pixelated;
	}
</style>
