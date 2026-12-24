#include <jni.h>
#include <limits.h>
#include <stdint.h>
#include "formwright.h"

static FwModel *model(jlong handle) {
    return (FwModel *)(uintptr_t)handle;
}
JNIEXPORT jlong JNICALL Java_org_formwright_NativeModel_create(JNIEnv *env, jobject self) {
    (void)env; (void)self;
    return fw_abi_version() == 2 ? (jlong)(uintptr_t)fw_new() : 0;
}
JNIEXPORT void JNICALL Java_org_formwright_NativeModel_destroy(JNIEnv *env, jobject self, jlong handle) {
    (void)env; (void)self;
    fw_free(model(handle));
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_region(JNIEnv *env,jobject self,jint index){
    (void)env; (void)self; return fw_morph_region((uint32_t)index);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_poseRegion(JNIEnv *env,jobject self,jint index){
    (void)env; (void)self; return fw_joint_region((uint32_t)index);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_read(JNIEnv *env, jobject self, jlong handle, jint kind, jint index) {
    (void)env; (void)self;
    return fw_get(model(handle), (uint32_t)kind, (uint32_t)index);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_write(JNIEnv *env, jobject self, jlong handle, jint kind, jint index, jint value) {
    (void)env; (void)self;
    return fw_set(model(handle), (uint32_t)kind, (uint32_t)index, value);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_applyPreset(JNIEnv *env, jobject self, jlong handle, jint index) {
    (void)env; (void)self;
    return fw_preset(model(handle), (uint32_t)index);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_applyBodyPreset(JNIEnv *env, jobject self, jlong handle, jint index) {
    (void)env; (void)self;
    return fw_body_preset(model(handle), (uint32_t)index);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_applyFacePreset(JNIEnv *env, jobject self, jlong handle, jint index) {
    (void)env; (void)self;
    return fw_face_preset(model(handle), (uint32_t)index);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_applyExpressionPreset(JNIEnv *env, jobject self, jlong handle, jint index) {
    (void)env; (void)self;
    return fw_expression_preset(model(handle), (uint32_t)index);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_applyPosePreset(JNIEnv *env, jobject self, jlong handle, jint index) {
    (void)env; (void)self;
    return fw_pose_preset(model(handle), (uint32_t)index);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_compare(JNIEnv *env, jobject self, jlong handle, jint operation) {
    (void)env; (void)self;
    return fw_reference(model(handle), (uint32_t)operation);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_rigSize(JNIEnv *env,jobject self,jlong handle,jint index){
    (void)env; (void)self; return fw_rig_dimension(model(handle),(uint32_t)index);
}
JNIEXPORT jfloat JNICALL Java_org_formwright_NativeModel_faceTarget(JNIEnv *env,jobject self,jlong handle){
    (void)env; (void)self; return fw_face_view_target(model(handle));
}
JNIEXPORT jfloatArray JNICALL Java_org_formwright_NativeModel_handTarget(JNIEnv *env,jobject self,jlong handle,jboolean left){
    (void)self;
    FwHandTarget point=fw_hand_view_target(model(handle),left ? 0u : 1u);
    const jfloat xyz[]={point.x,point.y,point.z};
    jfloatArray result=(*env)->NewFloatArray(env,3);
    if(result) (*env)->SetFloatArrayRegion(env,result,0,3,xyz);
    return result;
}
JNIEXPORT jfloatArray JNICALL Java_org_formwright_NativeModel_footTarget(JNIEnv *env,jobject self,jlong handle,jboolean left){
    (void)self;
    FwHandTarget point=fw_foot_view_target(model(handle),left ? 0u : 1u);
    const jfloat xyz[]={point.x,point.y,point.z};
    jfloatArray result=(*env)->NewFloatArray(env,3);
    if(result) (*env)->SetFloatArrayRegion(env,result,0,3,xyz);
    return result;
}
JNIEXPORT jfloatArray JNICALL Java_org_formwright_NativeModel_lowerBodyTarget(JNIEnv *env,jobject self,jlong handle){
    (void)self;
    FwHandTarget point=fw_lower_body_view_target(model(handle));
    const jfloat xyz[]={point.x,point.y,point.z};
    jfloatArray result=(*env)->NewFloatArray(env,3);
    if(result) (*env)->SetFloatArrayRegion(env,result,0,3,xyz);
    return result;
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_poseEdit(JNIEnv *env,jobject self,jlong handle,jint operation){
    (void)env; (void)self;
    return fw_pose_tool(model(handle),(uint32_t)operation);
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_step(JNIEnv *env, jobject self, jlong handle, jboolean redo) {
    (void)env; (void)self;
    return redo ? fw_redo(model(handle)) : fw_undo(model(handle));
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_load(JNIEnv *env, jobject self, jlong handle, jbyteArray bytes) {
    (void)self;
    if (!bytes) return -1;
    jsize len = (*env)->GetArrayLength(env, bytes);
    if (len <= 0 || (size_t)len > fw_max_project_bytes()) return -1;
    jbyte *data = (*env)->GetByteArrayElements(env, bytes, NULL);
    if (!data) return -1;
    jint result = fw_restore(model(handle), (const uint8_t *)data, (size_t)len);
    (*env)->ReleaseByteArrayElements(env, bytes, data, JNI_ABORT);
    return result;
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_loadPose(JNIEnv *env, jobject self, jlong handle, jbyteArray bytes) {
    (void)self;
    if (!bytes) return -1;
    jsize len = (*env)->GetArrayLength(env, bytes);
    if (len <= 0 || (size_t)len > fw_max_project_bytes()) return -1;
    jbyte *data = (*env)->GetByteArrayElements(env, bytes, NULL);
    if (!data) return -1;
    jint result = fw_copy_pose(model(handle), (const uint8_t *)data, (size_t)len);
    (*env)->ReleaseByteArrayElements(env, bytes, data, JNI_ABORT);
    return result;
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_loadExpression(JNIEnv *env, jobject self, jlong handle, jbyteArray bytes) {
    (void)self;
    if (!bytes) return -1;
    jsize len = (*env)->GetArrayLength(env, bytes);
    if (len <= 0 || (size_t)len > fw_max_project_bytes()) return -1;
    jbyte *data = (*env)->GetByteArrayElements(env, bytes, NULL);
    if (!data) return -1;
    jint result = fw_copy_expression(model(handle), (const uint8_t *)data, (size_t)len);
    (*env)->ReleaseByteArrayElements(env, bytes, data, JNI_ABORT);
    return result;
}
JNIEXPORT jint JNICALL Java_org_formwright_NativeModel_loadShape(JNIEnv *env, jobject self, jlong handle, jbyteArray bytes, jint region) {
    (void)self;
    if (!bytes) return -1;
    jsize len = (*env)->GetArrayLength(env, bytes);
    if (len <= 0 || (size_t)len > fw_max_project_bytes()) return -1;
    jbyte *data = (*env)->GetByteArrayElements(env, bytes, NULL);
    if (!data) return -1;
    jint result = fw_copy_shape(model(handle), (const uint8_t *)data, (size_t)len, (uint32_t)region);
    (*env)->ReleaseByteArrayElements(env, bytes, data, JNI_ABORT);
    return result;
}
static jbyteArray copy_blob(JNIEnv *env, FwBlob *blob) {
    if (!blob) return NULL;
    size_t len = fw_blob_len(blob);
    jbyteArray bytes = len <= INT_MAX ? (*env)->NewByteArray(env, (jsize)len) : NULL;
    if (bytes) {
        (*env)->SetByteArrayRegion(env, bytes, 0, (jsize)len, (const jbyte *)fw_blob_data(blob));
    }
    fw_blob_free(blob);
    return bytes;
}

JNIEXPORT jbyteArray JNICALL Java_org_formwright_NativeModel_save(JNIEnv *env, jobject self, jlong handle, jint kind) {
    (void)self;
    return copy_blob(env, fw_export(model(handle), (uint32_t)kind));
}
JNIEXPORT jbyteArray JNICALL Java_org_formwright_NativeModel_saveCage(JNIEnv *env, jobject self, jlong handle, jint index) {
    (void)self;
    return copy_blob(env, fw_export_cage(model(handle), (uint32_t)index));
}
