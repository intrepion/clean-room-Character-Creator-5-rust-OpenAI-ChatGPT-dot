# Exact mobile inspection angles

The native Swift and Kotlin editor sessions now snap to front, left
profile, back or right profile. The iOS and Android UI sources provide
an Angle menu alongside reference controls, without adding a new
control row. Selected framing, zoom and orthographic projection remain
independent. Framing resets the orientation to front; free orbit works
normally afterward. The menu is an action rather than a persistent
selection, so it cannot display a stale selected angle after a gesture.

Actual host Swift and Kotlin integration tests exercise all four views,
repeated selection, orbit/zoom and framing reset, without a new render
packet, undo entry or change to the project or GLB. A first test failed
on the missing method. The first implementation also showed slightly
different near-zero trig values on the two native language runtimes;
canonical cardinal sine/cosine pairs now produce byte-identical 48-byte
camera packets on both hosts. The four packets were independently drawn
with the original GLES shaders on software Mesa, producing distinct and
repeatable pixels from the same immutable geometry.

![Actual software GLES renders from the four mobile camera packets](evidence/mobile-view-angles.png)

All 38 project files, 72 GLBs, 33 preview packets and 16 previous
camera fixtures remained byte-for-byte identical to the prior verified
host stage. All eight new camera files also match between the final
and renderer-verified runs. Host tests verify desktop-class language
interoperability and offscreen rendering, not mobile application launch.
The Swift UI source parses, both packaging-script test suites pass, and
shell scripts are syntax-checked. Actual iOS/Android SDK compilation,
simulator/device launch and touch operation remain pending hosted and
physical-device verification. No dependencies or assets were added.
