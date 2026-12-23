package org.formwright

import java.nio.ByteBuffer
import java.nio.ByteOrder

/** One immutable upload, reused for camera redraws without a Rust call. */
class PreviewPacket private constructor(
    private val bytes: ByteArray,
    val vertexCount: Int,
    val indexCount: Int
) {
    val indexOffset: Int get() = HEADER + vertexCount * STRIDE
    fun data(): ByteBuffer = ByteBuffer.wrap(bytes).asReadOnlyBuffer().order(ByteOrder.LITTLE_ENDIAN)
    companion object {
        const val STRIDE = 32
        const val HEADER = 16
        private val magic = "FWVIEW02".encodeToByteArray()

        /** Consumes the newly allocated native export; do not retain/modify input. */
        internal fun takeOwnership(bytes: ByteArray): PreviewPacket? {
            if (bytes.size < HEADER || magic.indices.any { bytes[it] != magic[it] }) return null
            val header = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
            val vertices = header.getInt(8)
            val indices = header.getInt(12)
            if (vertices !in 1..1_000_000 || indices !in 1..6_000_000 ||
                indices % 3 != 0 || bytes.size != HEADER + vertices * STRIDE + indices * 4) return null
            return PreviewPacket(bytes, vertices, indices)
        }
    }
}
