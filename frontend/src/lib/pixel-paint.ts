/**
 * A small brush set for pixel art. Characters are built from ovals, limbs and
 * polygons with moonlight from the top left, and a dark outline around each part.
 *
 * Coordinates are relative to the point between the feet: x to the right, y
 * down, so everything above the ground has a negative y.
 */

/** Colours of one material: outline, shadow, base and light. */
type Ramp = readonly [edge: string, shadow: string, base: string, light: string];

export const INK = '#1a0f10';
export const RAMPS = {
	fur: ['#301a10', '#6b4128', '#94603b', '#b98455'],
	cream: ['#6b4a35', '#d9bd98', '#f7e6c9', '#fff7e6'],
	hoof: ['#07090c', '#151a21', '#262e38', '#434f5d'],
	antler: ['#4a3420', '#a98456', '#d2ae7c', '#ecd2a6'],
	red: ['#4d0f17', '#9c1f2c', '#d13a45', '#ef6a66'],
	green: ['#0f3222', '#226040', '#3a9560', '#6cc486'],
	pine: ['#0b281b', '#1b5237', '#2c7a4e', '#4fa46a'],
	fox: ['#4d1c0a', '#b84a1a', '#e87a30', '#ffa65c'],
	gold: ['#6a430b', '#c98e1f', '#f4c95d', '#ffeaa0'],
	white: ['#46586a', '#b9cad3', '#eef4f2', '#ffffff']
} as const satisfies Record<string, Ramp>;

type Point = readonly [x: number, y: number];
interface Pixel {
	x: number;
	y: number;
	color: string;
	edge: string;
	/** Part of an outline already, so it gets none of its own. */
	outline: boolean;
}

export const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
export const clamp = (value: number) => Math.min(1, Math.max(0, value));

const key = (x: number, y: number) => (y + 128) * 256 + x + 128;

export class Drawing {
	readonly pixels = new Map<number, Pixel>();

	dot(x: number, y: number, color: string, edge: string = INK) {
		x = Math.round(x);
		y = Math.round(y);
		this.pixels.set(key(x, y), { x, y, color, edge, outline: false });
	}

	/** Draws a character map, where a character without a colour is transparent. */
	map(rows: string[], x: number, y: number, colors: Record<string, string>, edge?: string) {
		rows.forEach((row, j) =>
			[...row].forEach((ink, i) => {
				if (ink in colors) this.dot(x + i, y + j, colors[ink], edge);
			})
		);
	}

	/** `light` runs from -1 (dark) to 1 (bright), or is null outside the shape. */
	private fill(from: Point, to: Point, ramp: Ramp, light: (x: number, y: number) => number | null) {
		for (let y = Math.floor(from[1]); y <= Math.ceil(to[1]); y++) {
			for (let x = Math.floor(from[0]); x <= Math.ceil(to[0]); x++) {
				const value = light(x + 0.5, y + 0.5);
				if (value === null) continue;
				this.dot(x, y, value > 0.58 ? ramp[3] : value < -0.42 ? ramp[1] : ramp[2], ramp[0]);
			}
		}
	}

	oval(cx: number, cy: number, rx: number, ry: number, ramp: Ramp) {
		this.fill([cx - rx, cy - ry], [cx + rx, cy + ry], ramp, (x, y) => {
			const nx = (x - cx) / rx;
			const ny = (y - cy) / ry;
			return nx * nx + ny * ny > 1 ? null : -(nx * 0.45 + ny * 0.85);
		});
	}

	/** A rounded line, `startWidth` and `endWidth` pixels to each side. */
	limb([x1, y1]: Point, [x2, y2]: Point, startWidth: number, ramp: Ramp, endWidth = startWidth) {
		const dx = x2 - x1;
		const dy = y2 - y1;
		const reach = Math.max(startWidth, endWidth);
		this.fill(
			[Math.min(x1, x2) - reach, Math.min(y1, y2) - reach],
			[Math.max(x1, x2) + reach, Math.max(y1, y2) + reach],
			ramp,
			(x, y) => {
				const along = clamp(((x - x1) * dx + (y - y1) * dy) / (dx * dx + dy * dy || 1));
				const px = x - x1 - dx * along;
				const py = y - y1 - dy * along;
				const width = lerp(startWidth, endWidth, along);
				if (px * px + py * py > width * width) return null;
				return reach < 1.2 ? 0 : (-(px * 0.6 + py * 0.7) / width) * 0.85;
			}
		);
	}

	polygon(points: Point[], ramp: Ramp, light: (x: number, y: number) => number = () => 0) {
		const xs = points.map(([x]) => x);
		const ys = points.map(([, y]) => y);
		const inside = (x: number, y: number) =>
			points.reduce((within, [ax, ay], i) => {
				const [bx, by] = points[(i + points.length - 1) % points.length];
				const crosses = ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax;
				return crosses ? !within : within;
			}, false);
		this.fill(
			[Math.min(...xs), Math.min(...ys)],
			[Math.max(...xs), Math.max(...ys)],
			ramp,
			(x, y) => (inside(x, y) ? light(x, y) : null)
		);
	}

	/** Changes the colour of what is there already, outlines excepted. */
	recolor(color: (x: number, y: number) => string | false) {
		for (const pixel of this.pixels.values()) {
			if (!pixel.outline) pixel.color = color(pixel.x, pixel.y) || pixel.color;
		}
	}

	/** Draws something with an outline of its own on top of the rest. */
	part(draw: (part: Drawing) => void) {
		const part = new Drawing();
		draw(part);
		part.outline();
		this.add(part);
	}

	add(other: Drawing, dx = 0, dy = 0) {
		for (const pixel of other.pixels.values()) {
			const x = pixel.x + dx;
			const y = pixel.y + dy;
			this.pixels.set(key(x, y), { ...pixel, x, y });
		}
	}

	outline() {
		for (const { x, y, edge, outline } of [...this.pixels.values()]) {
			if (outline) continue;
			for (const [nx, ny] of [
				[x + 1, y],
				[x - 1, y],
				[x, y + 1],
				[x, y - 1]
			]) {
				if (this.pixels.has(key(nx, ny))) continue;
				this.pixels.set(key(nx, ny), { x: nx, y: ny, color: edge, edge, outline: true });
			}
		}
	}
}

export type Facing = 'left' | 'right';

/** A finished drawing in both directions, that remembers where its feet are. */
export class Sprite {
	private readonly images: Record<Facing, HTMLCanvasElement>;
	private readonly left: Record<Facing, number>;
	private readonly top: number;

	constructor(draw: (drawing: Drawing) => void) {
		const drawing = new Drawing();
		draw(drawing);
		drawing.outline();
		const pixels = [...drawing.pixels.values()];
		const minX = Math.min(...pixels.map(({ x }) => x));
		const maxX = Math.max(...pixels.map(({ x }) => x));
		const minY = Math.min(...pixels.map(({ y }) => y));
		const maxY = Math.max(...pixels.map(({ y }) => y));
		const paint = (mirrored: boolean) => {
			const canvas = document.createElement('canvas');
			canvas.width = maxX - minX + 1;
			canvas.height = maxY - minY + 1;
			const ctx = canvas.getContext('2d')!;
			for (const { x, y, color } of pixels) {
				ctx.fillStyle = color;
				ctx.fillRect(mirrored ? maxX - x : x - minX, y - minY, 1, 1);
			}
			return canvas;
		};
		this.images = { right: paint(false), left: paint(true) };
		this.left = { right: minX, left: -maxX - 1 };
		this.top = minY;
	}

	/** Puts the feet at (`x`, `y`) on the canvas. */
	draw(ctx: CanvasRenderingContext2D, x: number, y: number, facing: Facing = 'right') {
		ctx.drawImage(this.images[facing], Math.round(x) + this.left[facing], Math.round(y) + this.top);
	}
}
