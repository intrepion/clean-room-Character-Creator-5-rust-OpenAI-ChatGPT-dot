# Five-axis static posing pilot

Five deterministic tenths-of-degree editing axes control head yaw, independent
left/right arm raises and independent elbow bends. They participate in the
same undo/redo, save conflict checks and canonical snapshots as shape and
appearance. Existing unposed projects retain their exact 44-byte version-1
format and replay fingerprints. A nonneutral pose uses a 54-byte canonical
version-2 snapshot; malformed bounds, checksums, and noncanonical zero poses
are rejected. Replays version 2 accept `joint` commands.

![Neutral and posed exports from front and side](evidence/static-pose-pilot.png)

The CPU deformation is evaluated across all original scene parts using one
morph-aware set of head and shoulder/elbow pivots, smoothly faded local angle
weights, and the same underlying skin anchors for fitted clothing. Neutral
pose bypasses deformation completely. Tests cover independent arm movement,
head attachments, exact saved GLB bytes, extreme morphs, normalized normals
and fitted shell anchoring. All posed and unposed static GLBs are independently
validated. They are snapshots, **not skinned or rigged GLBs**. The approximate
blend does not solve collisions or guarantee joint deformation quality in
every combination; full anatomical rigging, skinning, IK and animation are
future work. 

Use CLI `set-joint FILE left-arm-raise 600` for 60 degrees, and `inspect`
to see stored joint values. Browser sliders and native panel controls expose
all five axes; native keys 5–9 step each angle by 15 degrees, resetting when
at its upper limit. Clicking a native pose label resets it to zero.
The native panel merges adjacent glyph pixels into one rectangle, preserving
the existing vertex stream bound with the additional controls. No new runtime
dependencies.
