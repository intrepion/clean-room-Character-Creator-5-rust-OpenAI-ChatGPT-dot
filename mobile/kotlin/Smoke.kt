package org.formwright
import java.io.File

fun main(args: Array<String>) {
    NativeModel().use { model ->
        check(model.set(0, 0, 350) == 1)
        check(model.set(1, 0, 4) == 1)
        check(model.set(2, 3, 450) == 1)
        check(model.get(2, 3) == 450)
        check(model.undo() == 1 && model.get(2, 3) == 0)
        check(model.redo() == 1 && model.get(2, 3) == 450)
        val snapshot = model.export(0)!!
        NativeModel().use { second ->
            check(second.restore(snapshot))
            check(second.export(0)!!.contentEquals(snapshot))
            check(second.undo() == 0)
            check(!second.restore(byteArrayOf(1, 2, 3)))
            check(!second.restore(ByteArray(100000)))
            check(second.export(0)!!.contentEquals(snapshot))
            check(second.set(0, 0, 1001) == -1)
            check(second.export(4) == null)
        }
        val dir = File(args[0])
        File(dir, "kotlin.formwright").writeBytes(snapshot)
        File(dir, "kotlin.glb").writeBytes(model.export(1)!!)
        File(dir, "kotlin-rigged.glb").writeBytes(model.export(2)!!)
        val preview = model.preview()!!
        check(preview.vertexCount > 20_000 && preview.indexCount > 100_000)
        val packet = ByteArray(preview.data().remaining())
        preview.data().get(packet)
        check(preview.data().isReadOnly)
        check(PreviewPacket.takeOwnership(byteArrayOf(1,2,3)) == null)
        check(PreviewPacket.takeOwnership(packet.copyOf(packet.size - 1)) == null)
        check(PreviewPacket.takeOwnership(packet.copyOf().apply { this[0] = 0 }) == null)
        check(PreviewPacket.takeOwnership(packet.copyOf().apply { this[11] = -1 }) == null)
        File(dir, "kotlin.preview").writeBytes(packet)
        model.close()
        check(runCatching { model.get(0, 0) }.isFailure)
    }
    println("Kotlin JVM native host smoke passed")
}
