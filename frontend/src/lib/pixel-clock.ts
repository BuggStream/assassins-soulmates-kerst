import { TICKS_PER_SECOND } from './pixel-scene.ts';

/**
 * Runs a pixel animation while someone can see it. `draw` gets the tick number,
 * or null for a still picture when the visitor prefers no motion.
 */
export function startClock(draw: (tick: number | null) => void) {
	const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
	let timer: ReturnType<typeof setInterval> | undefined;
	let tick = 0;

	const redraw = () => draw(reducedMotion.matches ? null : tick);

	function schedule() {
		clearInterval(timer);
		redraw();
		if (reducedMotion.matches || document.hidden) return;
		timer = setInterval(() => {
			tick++;
			redraw();
		}, 1000 / TICKS_PER_SECOND);
	}

	document.addEventListener('visibilitychange', schedule);
	reducedMotion.addEventListener('change', schedule);
	schedule();
	return {
		redraw,
		stop() {
			clearInterval(timer);
			document.removeEventListener('visibilitychange', schedule);
			reducedMotion.removeEventListener('change', schedule);
		}
	};
}
