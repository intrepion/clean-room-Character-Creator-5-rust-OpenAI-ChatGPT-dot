# Fine adjustments on mobile

The native iOS and Android studio toolbars have a Coarse/Fine switch.
The default preserves the prior 50-unit shape and pose increments;
Fine changes those to one stored unit (0.1° for a joint). Appearance
choices always move by one palette entry. Pose values are shown in
degrees with one decimal place, including imported off-grid values.

The Swift and Kotlin host sessions use the same bounded Rust setters
as before. Out-of-range edits leave data and history unchanged. The
precision setting is session-only: switching it does not edit the
character, reset the undo/redo stack, refresh the render packet, or
change the file format or mobile ABI. There are no new dependencies.

The red test exposed the missing session operations. The final real
Swift and Kotlin/JNI host tests verify 51 units of lip fullness,
−0.1° head yaw, appearance selection, mode switching with redo intact,
reopen, invalid indices and directions, and limit preservation. The
four precise project/GLB/rigged GLB/preview files match byte-for-byte
between the languages; all 53 previous mobile artifacts are unchanged.

The precise preview matches the desktop renderer exactly (24,546
vertices and 136,632 indices). The software GLES fixture passes with
repeatable pixels, and all four independently checked GLBs have zero
errors/warnings; the precise skin reconstruction matches within
0.14 micrometers. The native Swift app source parses. Android SDK
compilation, iOS SDK compilation and actual device UI acceptance
remain outstanding; the Linux host tests do not claim them.
