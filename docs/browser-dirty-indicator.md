# Persistent browser edit status

A separate text badge in the studio header reports whether the
canonical working snapshot differs from the last accepted saved
baseline. It does not claim a never-edited new project has been
written to disk. The badge has explicit text as well as a contrasting
border for unsaved edits, and is announced as a status.

The existing operation message continues to report exports, reference
view, save conflicts and errors. Exporting a recovery project or a GLB
does not change the save baseline or this badge. Camera moves, reference
comparison and a clean undo do not make the project's working bytes
dirty. Successful saves update the baseline, while failed saves leave
the badge unchanged. Existing unload protection remains active
whenever the working bytes differ from the baseline.

Test-first browser run failed on the absent badge. Direct Chromium
verification then passed export (unsaved badge preserved), reference
comparison, undo, redo, successful save, camera movement, exact
project download and reload. No Rust, GLB, project schema, dependency
or storage transaction changes.

![Actual browser badge before and after successful save](evidence/browser-dirty-indicator.png)

The complete direct Chromium suite passed 38 tests at both the root
and project-hosting subpath (76 total). All 108 prior exported GLB
and project artifacts were byte-for-byte identical. The same-origin
save-conflict test verifies the blocked writer keeps its unsaved-edits
badge. TypeScript checked without emitting code.

The integrated transactional-storage build passed 43 tests at root
and 43 at the project subpath. All 110 direct browser project/GLB
files were byte-for-byte identical to the transactional build;
the explicit successful-save waits and storage safety tests were
retained. The badge does not introduce a parallel persistence path.
