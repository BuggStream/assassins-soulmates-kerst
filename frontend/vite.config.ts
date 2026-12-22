import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [
		sveltekit({
			compilerOptions: { runes: true },
			// The Rust server serves this one page for every path that is not a file.
			adapter: adapter({ fallback: 'index.html' })
		})
	],
	server: { proxy: { '/api': 'http://localhost:8080' } }
});
