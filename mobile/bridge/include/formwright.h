#ifndef FORMWRIGHT_H
#define FORMWRIGHT_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct Model FwModel;
typedef struct Blob FwBlob;
/* Use an owned model from one serialized thread. No concurrent access,
 * double free, or stale pointers. Null handles return failure.
 * Set/get kinds: 0 morph, 1 appearance, 2 joint; index is the canonical
 * engine enum order. Mutations: 1 changed, 0 unchanged, -1 invalid.
 * Invalid get returns INT32_MIN. Restore resets history on success.
 * Export kinds: 0 snapshot, 1 static GLB, 2 skinned GLB, 3 preview packet.
 * Preview: FWVIEW02 (8 bytes), little-endian u32 vertex and index counts,
 * followed by vertex_count * 32 bytes (float32 position and normal, normalized u16 RGB and roughness),
 * then index_count * 4 bytes (u32 indices). All numbers little-endian.
 * Free returned blobs exactly once; data stays readable until free,
 * independently of the model. No host allocator crosses the ABI. */
uint32_t fw_abi_version(void);
/* Morph metadata: 0 body, 1 face, -1 invalid index. */
int32_t fw_morph_region(uint32_t index);
int32_t fw_joint_region(uint32_t index);
size_t fw_max_project_bytes(void);
FwModel *fw_new(void);
void fw_free(FwModel *model);
int32_t fw_get(const FwModel *model, uint32_t kind, uint32_t index);
/* Rest working-character rig dimensions in mm: shoulder, hip, arm, leg; INT32_MIN invalid. */
int32_t fw_rig_dimension(const FwModel *model, uint32_t index);
int32_t fw_set(FwModel *model, uint32_t kind, uint32_t index, int32_t value);
/* Shape-only presets: 0 balanced, 1 longline, 2 broad, 3 compact. */
int32_t fw_preset(FwModel *model, uint32_t index);
int32_t fw_body_preset(FwModel *model, uint32_t index);
int32_t fw_face_preset(FwModel *model, uint32_t index);
/* Joint-only presets: 0 neutral, 1 relaxed, 2 open arms, 3 step. */
int32_t fw_pose_preset(FwModel *model, uint32_t index);
int32_t fw_expression_preset(FwModel *model, uint32_t index);
/* Reference: 0 mark working model, 1 toggle preview, 2 query. Only kind 3 reflects reference. */
int32_t fw_reference(FwModel *model, uint32_t operation);
/* Face inspection target Y for displayed character (NaN for null). */
float fw_face_view_target(const FwModel *model);
/* Hand inspection center (side 0 left, 1 right); invalid inputs return NaNs. */
typedef struct { float x, y, z; } FwHandTarget;
FwHandTarget fw_hand_view_target(const FwModel *model, uint32_t side);
/* The same three-float camera-target layout is used for feet. */
FwHandTarget fw_foot_view_target(const FwModel *model, uint32_t side);
FwHandTarget fw_lower_body_view_target(const FwModel *model);
/* Pose tools: 0 mirror, 1 reset. */
int32_t fw_pose_tool(FwModel *model, uint32_t operation);
int32_t fw_undo(FwModel *model);
int32_t fw_redo(FwModel *model);
int32_t fw_restore(FwModel *model, const uint8_t *bytes, size_t len);
/* Transfer only the validated source joint pose; preserves history. */
int32_t fw_copy_pose(FwModel *model, const uint8_t *bytes, size_t len);
int32_t fw_copy_expression(FwModel *model, const uint8_t *bytes, size_t len);
/* Transfer body (0) or structural face (1) shape only, excluding expression. */
int32_t fw_copy_shape(FwModel *model, const uint8_t *bytes, size_t len, uint32_t region);
/* Export kind: 0 project, 1 static GLB, 2 rigged GLB, 3 preview, 5 expression rig. */
FwBlob *fw_export(const FwModel *model, uint32_t kind);
/* Selected shape rest cage; NULL for an invalid index or model. */
FwBlob *fw_export_cage(const FwModel *model, uint32_t index);
const uint8_t *fw_blob_data(const FwBlob *blob);
size_t fw_blob_len(const FwBlob *blob);
void fw_blob_free(FwBlob *blob);
#ifdef __cplusplus
}
#endif
#endif
