# Versioned project and replay

Project: 44 bytes, canonical, little-endian. 8 ASCII bytes FWRIGHT1, 12 signed i16 morph values in Morph::ALL order (-1000 through 1000), four u8 IDs in Appearance::ALL order (skin 0–7, eyes 0–5, hair 0–3, outfit 0–2), then a u64 FNV-1a fingerprint over the preceding 36 bytes. Offset basis 0xcbf29ce484222325, prime 0x100000001b3, wrapping multiplication. Diagnostic corruption check, not authenticity proof. Reject unsupported versions, malformed sizes, invalid ranges and mismatched checks. Presentation state and undo history are not persisted. The v1 contract is unchanged. A neutral pose with no extended morphs encodes as v1; all
existing files and replay checkpoints decode unchanged. A nonneutral pose
uses v2: magic FWRIGHT2, the same 28 bytes of morphs/appearance, followed by
five signed i16 little-endian joint angles in Joint::ALL order (tenths of a
degree), then the same fingerprint algorithm over the preceding 46 bytes,
54 bytes total. Bounds: head yaw -450..450; left/right arm raise 0..750;
left/right elbow bend 0..950. Checksum-valid out-of-bounds values and an
all-zero pose in v2 are rejected as noncanonical. Undo/redo remains session
state, and pose is part of optimistic save equality.

Replay text begins `formwright-replay 1 default`, specifying version and neutral initial state, then one `morph FIELD VALUE` or `appearance FIELD VALUE` per line. The CLI emits one ordered fingerprint per command. Invalid inputs fail without changing a project; limit 64 KiB. Replay version 2 adds `joint FIELD VALUE`; version 1 explicitly rejects joint commands. Future formats will include arbitrary initial snapshots and explicit undo/redo events. The basic replay and checkpoints fixture is an exact v1 contract.

Storage: cooperative create-new lock, expected canonical snapshot comparison before staging and publication, synced file data, same-directory atomic create-via-hardlink or rename update. Invalid files are never overwritten. No guarantee against non-cooperating external writers, malicious path changes, network filesystems, filesystem failure or power loss after publication before directory metadata becomes durable. Backups, platform-specific directory sync and stale-lock recovery are later work; v1 requires local filesystem supporting atomic publication.

Version 3 adds five more joint values after the original five: spine yaw
(-300..300), left and right hip flex (-200..600), left and right knee bend
(0..950). Magic FWRIGHT3, 64 total bytes, checksum over first 56 bytes.
It is emitted only if at least one new axis is nonzero; otherwise version 2
or 1 is preserved exactly. Replay version 3 permits all ten joint axes.
Versions 1 and 2 still reject their respective unsupported joint commands.

Version 4 adds left/right wrist flex (-450..450), left/right ankle flex
(-250..300), and spine bend (-250..350). Magic FWRIGHT4, 74 bytes, checksum
over preceding 66 bytes. Emitted only when a new axis is nonzero; otherwise
the exact older canonical format is used. Replay version 4 permits all 15 axes.

Version 5 adds left/right finger curl (0..900) and left/right thumb curl
(0..650), in that order, after the 15 v4 values. Magic FWRIGHT5, 82 bytes,
checksum over the same payload convention. If all four new values are
zero, the exact older canonical format is used. Replay v5 permits all 19 axes.


Version 6 adds four signed i16 morphs in appended Morph::ALL order:
nose projection, mouth width, ear projection, eye opening; each -1000..1000.
Magic FWRIGHT6, 90 bytes: 8-byte header, 16 morphs (32 bytes), four
appearance bytes, all 19 joint values (38 bytes), checksum over the
preceding 82 bytes. v6 is canonical only when at least one of the added
morphs is nonzero. Resetting all four added fields emits the exact legacy
v1–v5 representation as applicable; old project fingerprints are unchanged.
Replay v6 permits the four additional morph names; older replays reject them.

Version 7 appends Smile, a signed i16 in -1000..1000. Magic FWRIGHT7,
92 bytes: 8-byte header, 17 morphs (34 bytes), four appearance bytes, all
19 joint values (38 bytes), checksum over the preceding 84 bytes. v7 is
canonical only when Smile is nonzero. Resetting Smile selects the exact
older canonical format appropriate to all remaining fields. Replay v7
adds the `smile` morph name; versions 1–6 reject that command.

Version 8 adds a single hair color override byte after the four existing
appearance IDs. Magic FWRIGHT8, 93 bytes: 8-byte header, 17 morphs
(34 bytes), five appearance bytes, all 19 joint values (38 bytes),
checksum over the preceding 85 bytes. Hair color IDs: 0 style default,
1 dark, 2 brown, 3 auburn, 4 blond, 5 silver. v8 is canonical only when
the color override is nonzero. Resetting to 0 returns the exact v1–v7
format appropriate to the rest of the character. Replay v8 permits
`appearance hair-color VALUE`; older replay versions reject it.

## Publication failure regression evidence

The final create-if-absent hard-link operation has a deliberately small
private helper so its exact filesystem error handling is testable without
a timing-dependent non-cooperating-writer race. A test pre-creates an
independent destination and asserts `Conflict`, both files preserved.
A missing destination parent reproduces a different OS error and returns
`Io`; successful publication preserves the exact staged bytes. The actual
save path calls this helper after its existing second optimistic check.
No lock, validation, atomicity or format behavior changed. This is not an
assertion that arbitrary external filesystem mutations are impossible.

All three core production components now achieve full measured line and
branch coverage: engine 305/305 and 70/70; CLI 101/101 and 38/38; storage
76/76 and 12/12. Regression floors only increased. The real CLI save/reopen
checks and canonical replay fingerprints are unchanged.

## V9 lip fullness

Magic FWRIGHT9, 95 bytes: 8-byte header, 18 morphs (36 bytes),
five appearances, all 19 joints (38 bytes), and eight checksum bytes.
Signed lip fullness at offset 42 is bounded to -1000..1000. V9 is
canonical only when that field is nonzero, even if hair color is default;
clearing lip fullness returns the exact canonical v1–v8 spelling.
Replay header `formwright-replay 9 default` permits
`morph lip-fullness VALUE`; prior headers reject that command.

## V10 arm length

Magic FWRIGHTA (the eight-byte hexadecimal-style version marker for
10), 97 bytes: eight header bytes, 19 signed i16 morphs, five
appearances, 19 joint values, and the same eight checksum bytes.
Arm length at byte offset 44 is -1000..1000. V10 is canonical only
for a nonzero arm length. Clearing it selects the appropriate exact
v1–v9 snapshot, and all previous identifiers and layouts are intact.
Replay header `formwright-replay 10 default` permits
`morph arm-length VALUE`; older headers explicitly reject it.

## V11 chest depth

Magic FWRIGHTB, 99 bytes: eight header bytes, 20 signed i16 morphs,
five appearances, 19 joint values, and eight checksum bytes.
Chest depth at byte offset 46 is bounded to -1000..1000. V11 is
canonical only for a nonzero chest depth; clearing it chooses the
appropriate exact v1–v10 snapshot. Replay header
`formwright-replay 11 default` permits `morph chest-depth VALUE`; older
headers reject it.

## V12 independent garment colors

Magic FWRIGHTC, 101 bytes: eight header bytes, 20 signed i16 morphs,
seven appearances, 19 joint values, and eight checksum bytes.
Top color and trouser color at offsets 53 and 54 use palette indices
0..6 (style default, charcoal, ivory, moss, rust, cobalt, sand).
V12 is canonical only if at least one override is nonzero. Clearing
both restores the exact applicable v1–v11 encoding. Older versions
implicitly use both style defaults. Replay header
`formwright-replay 12 default` permits `appearance top-color VALUE`
and `appearance bottom-color VALUE`; older headers reject them.

## V13 signed jaw opening

Magic FWRIGHTD, 103 bytes: eight header bytes, 21 signed i16
morphs, seven appearances, 19 signed joint values, and eight
checksum bytes. Jaw opening at byte offset 48 is bounded to
-1000..1000, negative lip compression and positive opening.
V13 is canonical only when the new field is nonzero; clearing
it restores the precise applicable v1–v12 format. Replay header
`formwright-replay 13 default` permits `morph jaw-opening VALUE`;
older headers reject that command.

## V18 forearm twist

Magic FWRIGHTI, 117 bytes: eight header bytes, all 24 signed morphs
(48 bytes), seven appearances, 23 signed joint values (46 bytes), and
eight checksum bytes. Left and right forearm twist are signed tenths of
a degree in [-700, 700] at offsets 105 and 107. V18 is canonical only
if at least one twist value is nonzero. Clearing both emits the exact
appropriate older V1–V17 representation, preserving prior fingerprints.
Replay header `formwright-replay 18 default` permits
`joint left-forearm-twist VALUE` and `joint right-forearm-twist VALUE`;
older headers reject these commands.

## V19 hip abduction

Magic FWRIGHTJ, 121 bytes: eight header bytes, all 24 morphs
(48 bytes), seven appearances, 25 signed joint values (50 bytes), and
eight checksum bytes. Left/right hip abduction at offsets 109 and 111
are signed tenths of a degree in [-150, 450]. V19 is canonical only
when either value is nonzero; clearing both gives the exact appropriate
V1–V18 snapshot. Replay header `formwright-replay 19 default` permits
`joint left-hip-abduction VALUE` and `joint right-hip-abduction VALUE`;
older versions reject these commands.

## V20 thigh girth

Magic FWRIGHTK, 123 bytes: eight header bytes, 25 signed morph fields
(50 bytes), seven appearances, 25 signed joint values (50 bytes), and
eight checksum bytes. Thigh girth at offset 56 is a signed i16 in
[-1000, 1000]. V20 includes all pose fields, even when neutral, and is
canonical only when the thigh field is nonzero. Clearing it emits the
exact appropriate V1–V19 snapshot. Replay header
`formwright-replay 20 default` permits `morph thigh-girth VALUE`;
older versions reject the command.

## V21 coiled crop hairstyle

Magic FWRIGHTL, 123 bytes: same full-width layout as V20. The new Hair
appearance value 4 at offset 60 is canonical only with V21; values 0–3
continue using their exact existing V1–V20 representation. All 25 shape
and pose fields and seven appearance values remain independently editable.
Clearing the new style restores the applicable older canonical format.
Older magic with value 4 is rejected even with a repaired checksum.
Replay header `formwright-replay 21 default` permits `appearance hair 4`;
earlier replay versions reject that value. No project size cap changes.

## V22 rounded bob hairstyle

Magic FWRIGHTM, 123 bytes: the same full-width layout as V21.
Hair appearance value 5 at offset 60 is canonical only with V22.
Value 4 retains V21 and values 0–3 retain their exact earlier layouts.
The editor and replay reject a mismatched version even with a repaired
checksum. No new project fields or size limit. Replay header
`formwright-replay 22 default` permits `appearance hair 5`;
earlier versions reject that command.

## V23 independent head pitch

Magic FWRIGHTN, 125 bytes: eight header bytes, 25 signed morph fields
(50 bytes), seven appearances, 26 signed joint values (52 bytes), and
eight checksum bytes. Head pitch at offset 115 is a signed i16 in
[-300, 300] tenths of a degree. Negative values lift the chin, positive
values lower it. This last joint leaves all previous joint indices
unchanged and composes independently with head yaw. V23 is canonical
only when pitch is nonzero; clearing pitch restores the exact applicable
V1–V22 snapshot, including both newer hairstyles. Older replay headers
reject `joint head-pitch VALUE`; `formwright-replay 23 default` permits it.

## V24 independent head roll

Magic FWRIGHTO, 127 bytes: eight header bytes, 25 signed morph fields
(50 bytes), seven appearances, 27 signed joint values (54 bytes), and
eight checksum bytes. Head roll at offset 117 is a signed i16 in
[-250, 250] tenths of a degree. This appended joint preserves the indices
of every older field and allows side-to-side tilt, independent of pitch
and yaw. It mirrors by changing sign. V24 is canonical only when roll
is nonzero; clearing roll restores the exact appropriate V1–V23 snapshot.
Replay header `formwright-replay 24 default` permits `joint head-roll VALUE`;
older replay versions reject that command.
