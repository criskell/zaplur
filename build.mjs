import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';

const file = path => new URL(path, import.meta.url);

execFileSync('cargo', ['build', '--release', '--target', 'wasm32-unknown-unknown'], {
  cwd: file('.'), stdio: 'inherit',
});
const wasm = readFileSync(file('target/wasm32-unknown-unknown/release/zaplur.wasm'));
const glue = readFileSync(file('glue.js'), 'utf8').replace('__WASM__', wasm.toString('base64'));
writeFileSync(file('extension/content.js'), glue);
console.log(`wasm: ${(wasm.length / 1024).toFixed(1)} KB`);
