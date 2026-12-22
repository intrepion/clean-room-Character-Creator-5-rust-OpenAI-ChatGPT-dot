# Offline browser studio and portable project opening

Formwright's static browser build now includes an original manifest and 192/
512-pixel icons, and a scope-relative service worker generated from the exact
build. The content-addressed version is deterministic and includes the
worker template and SHA-256 digests of every precached file, including its
WebAssembly and HTML. Fetches use reload and integrity validation; a partially
deployed or stale response cannot silently create a mixed shell. Installation
must fetch a complete matching build. The active worker serves that immutable
build; a new worker waits until old controlled tabs close. The subsequent
activation retires only older caches with this exact Formwright scope prefix.
It never clears localStorage, other applications' caches, or another
Formwright scope. Only exact entry navigations and precached same-scope GET
requests are intercepted. No general runtime or external-request cache is
created. Browser storage eviction can still remove offline files: users should
keep downloaded project backups.

The earlier editor's save-conflict detection and canonical encode bytes are
unchanged. A downloaded .formwright file can now be opened in the browser.
A strict 44-byte limit and the shared Rust checksum/value decoder reject
invalid files before affecting the model. Unsaved edits require explicit
confirmation before replacement; cancellation preserves current data. Opening
a file is not an implicit save or overwrite of a stored project. A browser
navigation guard warns on unsaved model state. A corrupt prior local project
is preserved, not silently replaced. Local project storage remains a
same-origin, single-project feature, not a transactional multi-tab database
or a cloud backup.

![Actual local editor reopened offline](evidence/browser-offline-pilot.png)

## Verification

On Omarchy ARM64, private loopback Chromium with WebGL2 software rendering,
six tests passed at both the root and /formwright/ (12 executions). A fresh
browser waited for the service worker's exact controller and then disabled
network access. After reload, real model pixels remained, edits saved locally,
and GLB download before/after another offline reopen matched. Import rejects
a corrupt checksum, asks before replacing dirty edits, preserves edits after
cancel, and opens the confirmed file. In a disposable copy of the static build,
a simulated deployment generated a changed shell version: the old tab kept
its old cached document offline, the new worker waited, a fresh tab received
the new document, and both unrelated caches and local project were preserved.
Chromium DevTools reported no manifest or installability errors in a separate
temporary non-incognito profile. No operating-system installation, actual
physical-device test or public Pages deployment was performed.

Five deterministic Node tests cover cache generation, content-derived versions,
complete installation, failed install, cache ownership/scope and exact fetch
routing. The build-generator module reaches 100% measured V8 lines, branches
and functions, enforced by the existing browser runtime workflow's new
additive cache test. Generated worker behavior is separately tested with
mocked lifecycle events and the actual browser, not claimed to have identical
V8 coverage. No application dependencies added. The tested final generated
worker was byte-identical after a generator-only refactor. TypeScript check
passes; upstream Rust model source and its coverage requirements are unchanged.

## Reproduce

Follow the browser build commands in the root README. Then:

```sh
cd web
npm run test:cache
npm run build
FORMWRIGHT_CHROMIUM=/usr/bin/chromium npm test
FORMWRIGHT_BASE=/formwright/ npm run build
FORMWRIGHT_BASE=/formwright/ FORMWRIGHT_CHROMIUM=/usr/bin/chromium npm test
```

Tests serve a temporary copy of the build on loopback; the update test does
not modify the actual build or use the user's Chromium profile. The service
worker and manifest are intentionally generated/served within the app's scope.
