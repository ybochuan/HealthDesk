import {defineConfig} from 'vite'
import vue from '@vitejs/plugin-vue'
import {fileURLToPath} from 'node:url'
export default defineConfig({plugins:[vue()],build:{target:'es2022',outDir:'dist-hk6-a2',emptyOutDir:false,rollupOptions:{input:fileURLToPath(new URL('./hk2/a2.html',import.meta.url))}}})
