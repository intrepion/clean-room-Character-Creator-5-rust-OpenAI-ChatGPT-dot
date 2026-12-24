# Independent head roll

Head roll completes three-axis head orientation using the original
37-joint rig. The new axis is bounded to ±25° and rotates in the head's
local plane before pitch and yaw. Positive and negative values tilt the
head toward opposite shoulders. Mirroring changes the signs of roll and
yaw while preserving pitch. The existing head pivot and all joint IDs
are unchanged. A zero roll uses the exact original pitch/yaw quaternion.

The browser and native mobile Head & torso controls include roll; the
desktop hip/head pose page exposes it in the fourth row (key 8). Changes
participate in the same undo, redo, reset, and saved-project history.
The new [V24 format](format.md#v24-independent-head-roll) is used only
for nonzero roll. Clearing roll returns the exact older project bytes.
No third-party assets, extra rig joints, dependencies, or new material
paths are introduced.

![Original rendered front and three-quarter diagnostics](evidence/head-roll.png)

The pure signed roll endpoints and composed yaw/pitch/roll fixture
rotate the original facial components around the same pivot; lower
body vertices remain unchanged. Four independently exported static and
rigged pairs validated without errors or warnings. All measured core
and geometry line and branch coverage checks passed, including
569/569 lines and 230/230 branch outcomes in the engine, and 420/420
lines and 60/60 outcomes in the pose source. The images are diagnostic
renders of the original editable pilot, not a claim of photorealistic
anatomy or physical-GPU acceptance.

The browser passed 189 actual checks across the three hosting paths.
All 213 exported GLBs independently validated; the 207 prior GLBs and
87 prior saved-project snapshots remain byte-identical. The new direct
fixture verifies viewport change, yaw and pitch independence, V24
roll bytes, undo/redo, save and reopen. Each new rig reconstructs its
static model within 1.79e-7 position and 1.12e-7 normal components.

Both native-language hosts (Swift and Kotlin) passed, including 20
mobile bridge Rust tests, software GLES and Swift app source parsing.
All 142 host-exported GLBs independently validated without errors or
warnings. The preceding 138 GLBs, 73 projects, 32 camera packets and
55 preview packets are byte-identical. The new preview packet matches
the desktop packer exactly for 24,121 vertices and 133,596 indices.
Mobile ABI measured coverage remains 198/198 lines and 54/54 branch
outcomes, preview 57/57 and 30/30. Physical mobile acceptance is not
claimed.

Both actual isolated native desktop walkthroughs passed (panel and
keyboard). All 48 GLBs independently validate without errors or warnings;
all 44 prior GLBs and 61 prior saved projects remain byte-identical.
The new roll snapshot agrees byte-for-byte across the CLI, browser,
native desktop, Swift and Kotlin. The native static exports reproduce
the reference vertices exactly; WebAssembly differs by at most
5.97e-8 in position and 2.60e-6 in normal components. Undo restores
the original viewport. Desktop measured source coverage is 262/262
lines and 20/20 branches in the session, 654/654 and 112/112 in the panel.

The combined Pages-path rehearsal independently verified the older
23 GLBs and nine project snapshots exactly, plus the V23 pitch and
V24 three-axis pose, mirroring, single-field reset and offline reopen.
All 27 GLBs validated and all 14 rig reconstructions matched.
