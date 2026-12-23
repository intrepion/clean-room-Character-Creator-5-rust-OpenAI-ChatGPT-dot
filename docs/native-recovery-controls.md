# Visible native file recovery controls

The existing native save/export row now has four separate controls:
SAVE/F5, COPY/F4, GLB/F6, and RELOAD. The window title also lists
F12 as the reload shortcut. These invoke the exact same command
handlers as the keyboard, including dirty reload refusal,
non-overwriting numbered recovery copies, conflict-safe save and
non-overwriting export. No project format, new dependencies, or
rendering geometry changes.

Test-first layout assertions initially failed because RecoveryCopy
and Reload commands were absent. All four hit regions and the three
gaps are now verified at four window sizes. Existing save/export
test coordinates stay within their respective controls. Desktop
session tests, all panel tests and strict Clippy passed; measured
panel coverage is 540/540 lines and 98/98 reported branches, session
208/208 and 18/18. The native panel smoke invokes the actual new
buttons while keyboard smoke retains F4/F12; both verify safe reload
and recovery bytes, dirty state and exact viewport restoration.

![Actual native file-control strip, enlarged without interpolation](evidence/native-recovery-controls.png)

The four labels are visible inside distinct rectangles at the
ordinary 1280×900 isolated window; SAVE and GLB retain their original
keyboard shortcuts, COPY and RELOAD share the corresponding tested
handlers. No additional third-party UI framework is used.

Both complete isolated native panel and keyboard suites passed.
The mouse-driven panel exercised all recovery and reload cases;
the keyboard suite retained the shortcuts. All 44 earlier native
project and GLB artifacts (23 panel and 21 keyboard), including
both numbered recovery files, were byte-identical. All nine
renderer tests passed as well.
