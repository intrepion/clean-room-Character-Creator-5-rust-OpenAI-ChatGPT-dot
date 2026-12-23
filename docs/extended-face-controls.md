# Independent facial shape controls

Nose projection, mouth width, ear projection and eye opening now have their
own bounded sliders. They affect the original procedural cage, lip surface,
pinna relief and eyelid aperture respectively, rather than changing a single
whole-face scale. The editor now exposes 16 shape controls. Neutral values
preserve the preceding geometry and static GLB byte for byte.

![Original procedural face, neutral and extended controls at their upper bounds](evidence/extended-face-controls.png)

Project and replay version 6 add these four controls. Older v1–v5 project
bytes and replay fingerprints are preserved; resetting the added controls to
zero restores the exact applicable older canonical representation. The
v6 length is 90 bytes, including its bounded 16 shape values, four appearance
values, 19 pose values and checksum. See [format](format.md).

The original 16-control editor geometry remains stylized, not a claim of
photorealism. Test-first fixtures verify independent landmark measurements,
combined extrema, serialization, invalid file rejection, undo and redo.

* Core engine production lines 201/201, branch outcomes 50/50; CLI 93/93 and
  34/34; storage remains 71/73 and 10/12.
* Geometry lib 197/197 and 6/6, scene 744/744 and 60/60. All existing
  geometry floors pass. The desktop panel has 314/314 and 42/42; session,
  renderer, browser bridge (63/63 and 8/8), and mobile ABI/preview floors pass.
* Actual isolated native panel and keyboard tests pass, including the four
  newly added panel controls, v6 save and undo back to identical legacy bytes.
  Both browser routes pass 15/15 tests with v6 export, save/reload and import.
* Swift and Kotlin/JNI host smoke export identical v6 project and static GLB.
  Browser v6 static/rigged export independently reconstructs 23,883 vertices
  within 0.09 micrometres; zero GLB validation warnings or errors. The prior
  edited mobile preview still matches desktop and GLB exactly and software
  GLES renders changed pixels, with identical return-to-front pixels.
* All local Rust formatting and lint checks pass; Swift source parses. Native
  Android and iOS platform SDK builds and device tests remain unverified.

See [release CPU benchmarks](benchmarks.md#independent-facial-controls).
