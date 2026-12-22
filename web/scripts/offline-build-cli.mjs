import { fileURLToPath } from 'node:url';
import { generate } from './offline-build.mjs';
await generate(fileURLToPath(new URL('../dist/',import.meta.url)));
