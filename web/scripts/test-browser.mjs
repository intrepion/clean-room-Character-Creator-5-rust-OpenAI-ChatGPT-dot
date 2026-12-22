// The browser test server always serves a disposable copy so update/recovery
// tests can simulate deployments without mutating the actual build.
import { mkdtempSync, cpSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
const directory=mkdtempSync(join(tmpdir(),'formwright-browser-test-'));
try{
  cpSync(new URL('../dist/',import.meta.url),directory,{recursive:true});
  const result=spawnSync(process.execPath,['node_modules/playwright/cli.js','test',...process.argv.slice(2)],{
    stdio:'inherit',env:{...process.env,FORMWRIGHT_TEST_DIST:directory}
  });
  if(result.error)throw result.error;
  process.exitCode=result.status??1;
}finally{rmSync(directory,{recursive:true,force:true});}
