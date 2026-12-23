import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [
		sveltekit({
			compilerOptions: { runes: true },
			// The Rust server serves this one page for every path that is not a file.
			adapter: adapter({ fallback: 'index.html' }),
			// Only our own files may run or load, in case someone ever manages to
			// get code into a page. The build adds the hash of its inline script.
			csp: {
				mode: 'hash',
				directives: {
					'default-src': ['none'],
					'script-src': ['self'],
					'style-src': ['self'],
					'style-src-attr': ['unsafe-inline'],
					'font-src': ['self'],
					'img-src': ['self', 'data:'],
					'connect-src': ['self'],
					'base-uri': ['none'],
					'form-action': ['none']
				}
			}
		})
	],
	server: { proxy: { '/api': 'http://localhost:8080' } }
});
