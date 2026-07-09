import react from '@vitejs/plugin-react-swc';
import { defineConfig } from 'vite';
import path from 'path';

export default defineConfig({
	resolve: {
		alias: {
			'@': path.resolve(__dirname, './packages/components'),
			'@packages': path.resolve(__dirname, './packages'),
			'@root': path.resolve(__dirname, './'),
			'@build': path.resolve(__dirname, './build'),
		},
	},
	plugins: [react()],
	css: {
		modules: {
			localsConvention: 'camelCase',
		},
	},
});
