package org.formwright

/** Owns Rust editor state. Access is serialized; close at lifecycle end. */
class NativeModel : AutoCloseable {
    private var model: Long = create()
    init { check(model != 0L) }
    private fun live(): Long = model.also { check(it != 0L) { "Editor closed" } }

    fun morphRegion(index:Int):Int = region(index)
    fun jointRegion(index:Int):Int = poseRegion(index)
    @Synchronized fun get(kind: Int, index: Int): Int = read(live(), kind, index)
    @Synchronized fun set(kind: Int, index: Int, value: Int): Int =
        write(live(), kind, index, value)
    @Synchronized fun preset(index: Int): Int = applyPreset(live(), index)
    @Synchronized fun bodyPreset(index: Int): Int = applyBodyPreset(live(), index)
    @Synchronized fun facePreset(index: Int): Int = applyFacePreset(live(), index)
    @Synchronized fun posePreset(index: Int): Int = applyPosePreset(live(), index)
    @Synchronized fun expressionPreset(index: Int): Int = applyExpressionPreset(live(),index)
    @Synchronized fun reference(operation: Int): Int = compare(live(), operation)
    @Synchronized fun rigDimension(index:Int):Int = rigSize(live(),index)
    @Synchronized fun faceViewTarget(): Float = faceTarget(live())
    @Synchronized fun handViewTarget(left: Boolean): FloatArray = handTarget(live(),left)
    @Synchronized fun lowerBodyViewTarget(): FloatArray = lowerBodyTarget(live())
    @Synchronized fun footViewTarget(left: Boolean): FloatArray = footTarget(live(),left)
    @Synchronized fun poseTool(operation: Int): Int = poseEdit(live(),operation)
    @Synchronized fun undo(): Int = step(live(), false)
    @Synchronized fun redo(): Int = step(live(), true)
    @Synchronized fun copyPose(bytes:ByteArray):Int = loadPose(live(),bytes)
    @Synchronized fun copyExpression(bytes:ByteArray):Int = loadExpression(live(),bytes)
    @Synchronized fun copyShape(bytes:ByteArray,region:Int):Int = loadShape(live(),bytes,region)
    @Synchronized fun restore(bytes: ByteArray): Boolean = load(live(), bytes) == 1
    @Synchronized fun preview(): PreviewPacket? = save(live(), 3)?.let(PreviewPacket::takeOwnership)
    @Synchronized fun export(kind: Int): ByteArray? = save(live(), kind)
    @Synchronized fun exportCage(index: Int): ByteArray? = saveCage(live(), index)
    @Synchronized override fun close() {
        if (model != 0L) {
            destroy(model)
            model = 0
        }
    }

    private external fun create(): Long
    private external fun destroy(handle: Long)
    private external fun region(index:Int):Int
    private external fun poseRegion(index:Int):Int
    private external fun read(handle: Long, kind: Int, index: Int): Int
    private external fun write(handle: Long, kind: Int, index: Int, value: Int): Int
    private external fun applyPreset(handle: Long, index: Int): Int
    private external fun applyBodyPreset(handle: Long, index: Int): Int
    private external fun applyFacePreset(handle: Long, index: Int): Int
    private external fun applyPosePreset(handle: Long, index: Int): Int
    private external fun applyExpressionPreset(handle: Long, index: Int): Int
    private external fun compare(handle: Long, operation: Int): Int
    private external fun rigSize(handle:Long,index:Int):Int
    private external fun faceTarget(handle: Long): Float
    private external fun handTarget(handle: Long,left:Boolean): FloatArray
    private external fun lowerBodyTarget(handle: Long): FloatArray
    private external fun footTarget(handle: Long,left:Boolean): FloatArray
    private external fun poseEdit(handle: Long, operation: Int): Int
    private external fun step(handle: Long, redo: Boolean): Int
    private external fun load(handle: Long, bytes: ByteArray): Int
    private external fun loadPose(handle: Long, bytes: ByteArray): Int
    private external fun loadExpression(handle: Long, bytes: ByteArray): Int
    private external fun loadShape(handle: Long, bytes: ByteArray, region:Int): Int
    private external fun save(handle: Long, kind: Int): ByteArray?
    private external fun saveCage(handle: Long, index: Int): ByteArray?

    companion object {
        init { System.loadLibrary("formwright_jni") }
    }
}
