/** Where the players stand in the circle of the replay. */

/**
 * Spreads the players evenly for every scene, as fractions of the way around.
 * Whoever is left hardly moves when somebody disappears, but the left and right
 * half always mirror each other. Players who are out keep their last place, and
 * the last one left goes to the top.
 */
export function spread(rings: number[][], players: number): number[][] {
	let places = Array.from({ length: players }, (_, player) => player / players);
	return rings.map((ring) => {
		// A copy, because every scene has places of its own.
		places = [...places];
		if (ring.length === 1) {
			places[ring[0]] = Math.round(places[ring[0]]);
			return places;
		}
		const least =
			ring.reduce((sum, player, rank) => sum + places[player] - rank / ring.length, 0) /
			(ring.length || 1);
		const mirrored = 2 * ring.length;
		const shift = Math.round(least * mirrored) / mirrored;
		ring.forEach((player, rank) => (places[player] = shift + rank / ring.length));
		return places;
	});
}

export interface Point {
	x: number;
	y: number;
}

export interface Ring {
	/** Whether nobody is in the way of anybody else, for this many players or fewer. */
	fits(players: number): boolean;
	/** The spot at this fraction of the way around, clockwise from the top. */
	at(fraction: number): Point;
	/**
	 * Where the label of that spot starts, and in which direction it goes on from
	 * there: 1 is to the right or down, and 0 is centered. Labels of any width up
	 * to the given one stay outside the circle.
	 */
	labelAt(fraction: number): Point & { towards: Point };
}

const SAMPLES = 720;
/** How soon a label moves from above a player to beside them. */
const TURN = 4;

const clamp = (value: number) => Math.max(-1, Math.min(1, value));

/**
 * An ellipse that leaves room for labels of the given size around it, at some
 * distance from the players. Labels are wide and low, so players at the sides can
 * stand closer together than those at the top and bottom: equal fractions leave
 * equal room between labels.
 */
export function makeRing(
	width: number,
	height: number,
	label: { width: number; height: number },
	distance: number
): Ring {
	const radius = {
		x: Math.max(1, width / 2 - label.width - distance),
		y: Math.max(1, height / 2 - label.height - distance)
	};
	const spot = (angle: number): Point => ({
		x: width / 2 + radius.x * Math.sin(angle),
		y: height / 2 - radius.y * Math.cos(angle)
	});
	function labelSpot(angle: number) {
		// Straight away from the ellipse, so that a label never covers the arrows.
		const out = { x: Math.sin(angle) / radius.x, y: -Math.cos(angle) / radius.y };
		const length = Math.hypot(out.x, out.y);
		const { x, y } = spot(angle);
		return {
			x: x + (out.x / length) * distance,
			y: y + (out.y / length) * distance,
			towards: { x: clamp((TURN * out.x) / length), y: clamp((TURN * out.y) / length) }
		};
	}
	const labelCenter = (angle: number): Point => {
		const { x, y, towards } = labelSpot(angle);
		return { x: x + (towards.x * label.width) / 2, y: y + (towards.y * label.height) / 2 };
	};
	const step = (2 * Math.PI) / SAMPLES;
	// Labels don't touch as soon as they are far enough apart in one direction.
	const travelled = [0];
	for (let i = 1; i <= SAMPLES; i++) {
		const a = labelCenter((i - 1) * step);
		const b = labelCenter(i * step);
		const dx = Math.abs(a.x - b.x) / (label.width + distance / 2);
		const dy = Math.abs(a.y - b.y) / (label.height + distance / 4);
		// Labels spread out more than the players at the sides, but the players need
		// room as well: the arrow between them has to stay visible.
		const between = Math.abs(spot((i - 1) * step).y - spot(i * step).y);
		const dot = between / (label.height * 0.9);
		travelled.push(travelled[i - 1] + Math.max(dx, Math.min(dy, dot)));
	}
	const capacity = travelled[SAMPLES];

	function angle(fraction: number) {
		const wanted = (fraction - Math.floor(fraction)) * capacity;
		let low = 0;
		let high = SAMPLES;
		while (high - low > 1) {
			const middle = (low + high) >> 1;
			if (travelled[middle] <= wanted) low = middle;
			else high = middle;
		}
		const part = (wanted - travelled[low]) / (travelled[high] - travelled[low] || 1);
		return (low + part) * step;
	}

	/** Checks both ways in which this many players can mirror each other. */
	function fitsExactly(players: number) {
		return [0, 0.5].every((shift) => {
			const places = Array.from({ length: players }, (_, i) => (i + shift) / players);
			const labels = places.map((place) => labelCenter(angle(place)));
			const dots = places.map((place) => spot(angle(place)));
			return labels.every((a, i) => {
				const next = dots[(i + 1) % players];
				if (Math.hypot(dots[i].x - next.x, dots[i].y - next.y) < label.height * 0.8) return false;
				return labels
					.slice(i + 1)
					.every((b) => Math.abs(a.x - b.x) >= label.width || Math.abs(a.y - b.y) >= label.height);
			});
		});
	}

	return {
		fits(players) {
			if (players > capacity) return false;
			for (let count = players; count > 1; count--) if (!fitsExactly(count)) return false;
			return true;
		},
		at: (fraction) => spot(angle(fraction)),
		labelAt: (fraction) => labelSpot(angle(fraction))
	};
}
