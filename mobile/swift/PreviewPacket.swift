import Foundation

/// One immutable upload, shared by all camera redraws.
struct PreviewPacket {
    static let stride = 32
    static let header = 16
    let data: Data
    let vertexCount: Int
    let indexCount: Int
    var indexOffset: Int { Self.header + vertexCount * Self.stride }

    init?(_ data: Data) {
        guard data.count >= Self.header, data.prefix(8) == Data("FWVIEW02".utf8) else { return nil }
        let counts = data.withUnsafeBytes { raw in
            (Int(UInt32(littleEndian: raw.loadUnaligned(fromByteOffset: 8, as: UInt32.self))),
             Int(UInt32(littleEndian: raw.loadUnaligned(fromByteOffset: 12, as: UInt32.self))))
        }
        guard (1...1_000_000).contains(counts.0), (1...6_000_000).contains(counts.1),
              counts.1 % 3 == 0, data.count == Self.header + counts.0 * Self.stride + counts.1 * 4
        else { return nil }
        self.data = data
        vertexCount = counts.0
        indexCount = counts.1
    }
}
