import { readFile } from 'node:fs/promises';
import validator from 'gltf-validator';
const files = process.argv.slice(2);
if (!files.length) throw new Error('Usage: node validate.mjs PATH.glb [...]');
for (const path of files) {
  const bytes = await readFile(path);
  const report = await validator.validateBytes(new Uint8Array(bytes), { uri: path });
  console.log(JSON.stringify({ file: path, issues: report.issues, info: report.info }, null, 2));
  if (report.issues.numErrors || report.issues.numWarnings) process.exitCode = 1;
}
