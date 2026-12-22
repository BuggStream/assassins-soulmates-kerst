<script lang="ts">
	import { startClock } from '#lib/pixel-clock.ts';
	import { STRIP_HEIGHT, createPixelScene, type PixelScene } from '#lib/pixel-scene.ts';

	let canvas: HTMLCanvasElement;

	/** Size of one scene pixel in CSS pixels, before rounding to real pixels. */
	function pixelSize(width: number, height: number) {
		const byWidth = width < 640 ? 3 : width < 1200 ? 4 : width / 330;
		// A phone on its side is wide but has no height to spare.
		return Math.min(byWidth, Math.max(2, height / 120));
	}

	$effect(() => {
		const ctx = canvas.getContext('2d')!;
		const root = document.documentElement;
		let scene: PixelScene | undefined;
		const clock = startClock((tick) => {
			if (tick === null) scene?.drawStill(ctx);
			else scene?.draw(ctx, tick);
		});

		function resize() {
			const { clientWidth, clientHeight } = canvas.parentElement!;
			if (!clientWidth || !clientHeight) return;
			// Whole device pixels keep every scene pixel equally large.
			const ratio = devicePixelRatio || 1;
			const size = Math.round(pixelSize(clientWidth, clientHeight) * ratio) / ratio;
			const width = Math.ceil(clientWidth / size);
			const height = Math.ceil(clientHeight / size);
			root.style.setProperty('--scene-height', `${STRIP_HEIGHT * size}px`);
			canvas.style.width = `${width * size}px`;
			canvas.style.height = `${height * size}px`;
			if (scene && canvas.width === width && canvas.height === height) return;
			canvas.width = width;
			canvas.height = height;
			scene = createPixelScene(width, height);
			clock.redraw();
		}

		// The frame is as high as the screen without browser bars, so this does
		// not fire when a phone shows or hides them.
		const observer = new ResizeObserver(resize);
		observer.observe(canvas.parentElement!);
		return () => {
			observer.disconnect();
			clock.stop();
			root.style.removeProperty('--scene-height');
		};
	});
</script>

<div aria-hidden="true">
	<canvas bind:this={canvas}></canvas>
</div>

<style>
	div {
		position: fixed;
		z-index: -1;
		bottom: 0;
		left: 0;
		width: 100%;
		height: 100vh;
		height: 100lvh;
		overflow: hidden;
		pointer-events: none;
	}

	canvas {
		position: absolute;
		bottom: 0;
		left: 0;
		display: block;
		image-rendering: pixelated;
	}
</style>
