package org.formwright

import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

/** Cardinal inspection views in the original model coordinate system. */
enum class ViewAngle(val title: String,val sine:Float,val cosine:Float) {
    FRONT("Front view",0f,1f), LEFT("Left profile",1f,0f), BACK("Back view",0f,-1f), RIGHT("Right profile",-1f,0f)
}

/** UI-thread owned model, immutable render packet, and camera-only state. */
class StudioSession : AutoCloseable {
    private val model = NativeModel()
    var preview: PreviewPacket = checkNotNull(model.preview())
        private set
    private var exactAngle:ViewAngle?=ViewAngle.FRONT
    var yaw = 0f
        private set
    var pitch = 0f
        private set
    var distance = 3.4f
        private set
    var orthographic=false
        private set
    fun toggleProjection() { orthographic=!orthographic }
    var studioLight=0
        private set
    fun cycleLight() { studioLight=(studioLight+1)%3 }

    private enum class Framing { BODY, FACE, LEFT_HAND, RIGHT_HAND, LEFT_FOOT, RIGHT_FOOT, LOWER_BODY }
    private var framing=Framing.BODY
    fun frameFace(face: Boolean) { framing=if(face) Framing.FACE else Framing.BODY; orient(ViewAngle.FRONT); distance=if(face) .95f else 3.4f }
    fun frameHand(left: Boolean) { framing=if(left) Framing.LEFT_HAND else Framing.RIGHT_HAND; orient(ViewAngle.FRONT); distance=.60f }

    fun frameLowerBody() { framing=Framing.LOWER_BODY; orient(ViewAngle.FRONT); distance=1.9f }
    fun frameFoot(left: Boolean) { framing=if(left) Framing.LEFT_FOOT else Framing.RIGHT_FOOT; orient(ViewAngle.FRONT); distance=.60f }

    fun orient(angle:ViewAngle) {
        yaw=angle.ordinal*PI.toFloat()/2f; pitch=0f; exactAngle=angle
    }
    fun orbit(horizontal: Float, vertical: Float) {
        if (!horizontal.isFinite() || !vertical.isFinite()) return
        val priorYaw=yaw; val priorPitch=pitch
        yaw = (yaw + horizontal % (2 * PI.toFloat())) % (2 * PI.toFloat())
        pitch = (pitch + vertical.coerceIn(-3f, 3f)).coerceIn(-1.45f, 1.45f)
        if(priorYaw!=yaw || priorPitch!=pitch) exactAngle=null
    }

    fun zoom(factor: Float) {
        if (!factor.isFinite() || factor <= 0f) return
        distance = (distance / factor).coerceIn(.18f, 8f)
    }

    /** Uniforms are small and may change without rebuilding or uploading the mesh. */
    fun uniforms(width: Int, height: Int): FloatArray? {
        if(width<=0 || height<=0) return null
        val camera=floatArrayOf(exactAngle?.sine ?: sin(yaw),exactAngle?.cosine ?: cos(yaw),sin(pitch),cos(pitch),
            distance,.90f,width.toFloat()/height,2.4142137f,0f,0f,if(orthographic) 1f else 0f,studioLight.toFloat())
        when(framing) {
            Framing.BODY -> Unit
            Framing.FACE -> camera[5]=model.faceViewTarget()
            Framing.LEFT_HAND,Framing.RIGHT_HAND -> {
                val point=model.handViewTarget(framing==Framing.LEFT_HAND)
                camera[8]=point[0];camera[5]=point[1];camera[9]=point[2]
            }
            Framing.LOWER_BODY -> {
                val point=model.lowerBodyViewTarget()
                camera[8]=point[0];camera[5]=point[1];camera[9]=point[2]
            }
            Framing.LEFT_FOOT,Framing.RIGHT_FOOT -> {
                val point=model.footViewTarget(framing==Framing.LEFT_FOOT)
                camera[8]=point[0];camera[5]=point[1];camera[9]=point[2]
            }
        }
        return camera
    }

    var fineMode=false
        private set
    fun toggleFine() { fineMode=!fineMode }
    fun rigDimensions():List<Int> = (0 until 4).map { model.rigDimension(it) }
    fun text(kind:Int,index:Int):String {
        val value=get(kind,index)
        if(value==Int.MIN_VALUE) return "—"
        if(kind==1 && index==2) return listOf("Short crop","Side sweep","Full sweep","Close crop","Coiled crop","Rounded bob")[value]
        if(kind==1 && (index==5 || index==6)) return listOf("Auto","Coal","Ivory","Moss","Rust","Cobalt","Sand")[value]
        return if(kind==2) "${value / 10.0}°" else value.toString()
    }
    fun adjust(kind:Int,index:Int,direction:Int):Int {
        if(direction != -1 && direction != 1) return -1
        val value=get(kind,index)
        if(value==Int.MIN_VALUE) return -1
        val step=if(kind==1 || fineMode) 1 else 50
        return set(kind,index,value+direction*step)
    }
    fun morphRegion(index:Int):Int = model.morphRegion(index)
    fun jointRegion(index:Int):Int = model.jointRegion(index)
    fun get(kind: Int, index: Int): Int = model.get(kind, index)
    fun set(kind: Int, index: Int, value: Int): Int = update(model.set(kind,index,value))
    fun preset(index: Int): Int = update(model.preset(index))
    fun bodyPreset(index: Int): Int = update(model.bodyPreset(index))
    fun facePreset(index: Int): Int = update(model.facePreset(index))
    fun posePreset(index: Int): Int = update(model.posePreset(index))
    fun expressionPreset(index: Int): Int = update(model.expressionPreset(index))
    fun isComparing(): Boolean = model.reference(2)==1
    fun markReference(): Int {
        val wasComparing=isComparing()
        val result=model.reference(0)
        if(wasComparing && result==1) refresh()
        return result
    }
    fun toggleComparison(): Int = update(model.reference(1))
    fun poseTool(operation: Int): Int = update(model.poseTool(operation))
    fun copyPose(bytes: ByteArray): Int = update(model.copyPose(bytes))
    fun copyExpression(bytes: ByteArray): Int = update(model.copyExpression(bytes))
    fun copyShape(bytes:ByteArray,region:Int):Int = update(model.copyShape(bytes,region))
    fun undo(): Int = update(model.undo())
    fun redo(): Int = update(model.redo())
    fun export(kind: Int): ByteArray? = model.export(kind)
    fun exportCage(index: Int): ByteArray? = model.exportCage(index)
    /** Document picker operation codes, not the preview ABI codes. */
    fun documentExport(kind: Int, cageIndex: Int): ByteArray? = when(kind) {
        1, 2, 5 -> export(kind)
        3 -> save()
        6 -> exportCage(cageIndex)
        else -> null
    }
    fun save(): ByteArray = checkNotNull(model.export(0))
    private var baseline=save()
    fun hasUnsavedEdits(): Boolean = !save().contentEquals(baseline)
    fun markSaved() { baseline=save() }
    fun savedBaseline(): ByteArray = baseline.copyOf()
    fun restoreSavedBaseline(bytes: ByteArray) { baseline=bytes.copyOf() }

    fun open(bytes: ByteArray): Boolean {
        if (!model.restore(bytes)) return false
        refresh()
        return true
    }
    private fun update(result: Int): Int {
        if (result == 1) refresh()
        return result
    }
    private fun refresh() {
        preview = checkNotNull(model.preview()) { "Unable to prepare model preview" }
    }
    override fun close() { model.close() }
}
