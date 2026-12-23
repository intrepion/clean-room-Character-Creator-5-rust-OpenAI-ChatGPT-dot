import Foundation

@main struct Smoke {
    static func main() throws {
        let model = NativeModel()
        precondition(model.set(0, 0, 350) == 1)
        precondition(model.set(1, 0, 4) == 1)
        precondition(model.set(2, 3, 450) == 1)
        precondition(model.get(2, 3) == 450)
        precondition(model.undo() == 1 && model.get(2, 3) == 0)
        precondition(model.redo() == 1 && model.get(2, 3) == 450)
        let snapshot = model.export(0)!
        let second = NativeModel()
        precondition(second.restore(snapshot))
        precondition(second.export(0) == snapshot)
        precondition(second.undo() == 0)
        precondition(!second.restore(Data([1,2,3])))
        precondition(second.export(0) == snapshot)
        precondition(second.set(0, 0, 1001) == -1)
        let dir = URL(fileURLWithPath: CommandLine.arguments[1])
        try snapshot.write(to: dir.appendingPathComponent("swift.formwright"))
        try model.export(1)!.write(to: dir.appendingPathComponent("swift.glb"))
        try model.export(2)!.write(to: dir.appendingPathComponent("swift-rigged.glb"))
        let preview = model.preview()!
        precondition(preview.vertexCount > 20_000 && preview.indexCount > 100_000)
        precondition(second.preview()!.data == preview.data)
        precondition(PreviewPacket(Data([1,2,3])) == nil)
        precondition(PreviewPacket(Data(preview.data.dropLast())) == nil)
        var bad = preview.data
        bad[0] ^= 1
        precondition(PreviewPacket(bad) == nil)
        bad = preview.data
        bad[11] = 255
        precondition(PreviewPacket(bad) == nil)
        try preview.data.write(to: dir.appendingPathComponent("swift.preview"))
        print("Swift native host smoke passed")
    }
}
