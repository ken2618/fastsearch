import { execFileSync } from 'node:child_process';
import { rm } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const out = fileURLToPath(new URL('../dist/', import.meta.url));
const built = `${root}target/wasm32-unknown-unknown/release/fastsearch_wasm.wasm`;

execFileSync('cargo', ['build', '--release', '--locked', '-p', 'fastsearch-wasm', '--target', 'wasm32-unknown-unknown'], {
	cwd: root,
	stdio: 'inherit'
});
await rm(out, { recursive: true, force: true });
execFileSync('wasm-bindgen', ['--target', 'web', '--out-dir', out, '--out-name', 'fastsearch', built], { stdio: 'inherit' });
console.log('fastsearch: wrote npm/dist');
