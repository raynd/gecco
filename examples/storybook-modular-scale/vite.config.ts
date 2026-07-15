import react from '@vitejs/plugin-react-swc';
import { defineConfig } from 'vite';
import path from 'path';

export default defineConfig({
	resolve: {
		alias: {
			'@': path.resolve(__dirname, './'),
			'@components': path.resolve(__dirname, './components'),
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
