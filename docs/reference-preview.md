# Non-destructive reference comparison

Set reference (F8 in the native editor) captures the working shape,
appearance and pose as a session-only reference. Compare (F9) switches
the viewport to that reference at the same camera position. The next
toggle returns to the working character. Loading a project initializes
the reference to the loaded character. Reopening does not persist
comparison state.

![Actual isolated native editor showing the marked reference](evidence/reference-view-native.png)

![The same working character before comparison](evidence/reference-working-native.png)

The working controls, undo history, dirty state, project save and
both static and rigged GLB exports always address the working character.
Successful edits, undo or redo leave the reference view automatically;
a failed edit or no-op does not. Capturing a reference does not enter
history or alter the project. Comparing identical states is a no-op.
The shared editor owns just one additional bounded Character and a
boolean, while each renderer retains one displayed mesh; only switching
to a different view needs a different mesh. No new dependency, schema,
file or network operation.

The test-first engine regression fails against the previous API and
passes after the new comparison state. Core coverage is 252/252 lines
and 56/56 branch outcomes; desktop session 135/135 and 6/6, panel
344/344 and 50/50, browser bridge 77/77 and 8/8, mobile ABI
107/107 and 28/28. Existing geometry, renderer, storage and preview
floors pass. Original replay fingerprints are unchanged.

Both actual Chromium routes pass all 17 tests, including pixel-exact
comparison and return, saving and downloading the working project and
GLB from the reference view, and reopening in the working view.
The isolated desktop smoke exercises panel and keyboard toggles,
checks the save while comparing contains the working value, then undoes
and verifies both exact saved bytes and matching viewport pixels.
The actual Swift and Kotlin host adapters prove unchanged save and
export bytes, identical initial and edited preview packets when
toggled, unchanged revision/packet when marking the current reference,
and fresh edit history. Native app sources expose both comparison
buttons but SDK/device builds are still pending.

All previously exported Kotlin project, native static/skinned GLB
and preview fixtures are byte-identical to the preceding shoulder
revision, and the mobile GLES rendering checks pass.

Both actual native panel and keyboard passed the comparison checks,
including unchanged viewport after restoring working view; offscreen
wgpu and Clippy pass. Shared desktop preview matches the mobile tank
packet exactly. See [baseline CPU measurements](benchmarks.md#reference-comparison-controls).
