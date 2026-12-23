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
        let studio = StudioSession()
        let initial = studio.preview.data
        let revision = studio.revision
        let camera = studio.uniforms(width:384,height:384)!
        studio.orbit(horizontal:0.8,vertical:0)
        studio.zoom(factor:1.2)
        precondition(studio.revision == revision && studio.preview.data == initial)
        precondition(studio.uniforms(width:384,height:384)! != camera)
        let beforeInvalid = studio.uniforms(width:384,height:384)!
        studio.orbit(horizontal:.nan,vertical:0)
        studio.zoom(factor:-1)
        precondition(studio.uniforms(width:384,height:384)! == beforeInvalid)
        precondition(studio.uniforms(width:0,height:384) == nil)
        precondition(studio.set(0,0,350) == 1 && studio.revision == revision+1)
        let edited = studio.preview.data
        precondition(edited != initial && studio.set(0,0,350) == 0)
        precondition(studio.set(0,0,1001) == -1 && studio.revision == revision+1)
        let saved = studio.save()
        precondition(!studio.open(Data([1,2,3])) && studio.preview.data == edited)
        precondition(studio.undo() == 1 && studio.preview.data == initial)
        precondition(studio.redo() == 1 && studio.preview.data == edited)
        precondition(studio.open(saved) && studio.undo() == 0)
        let storageDir=dir.appendingPathComponent("storage-check",isDirectory:true)
        try FileManager.default.createDirectory(at:storageDir,withIntermediateDirectories:false)
        let url=storageDir.appendingPathComponent("character.formwright")
        let storage=ProjectStorage(url:url)
        precondition(storage.load(into:studio) == .missing)
        precondition(storage.save(studio))
        let original=try Data(contentsOf:url)
        let reopened=StudioSession()
        precondition(ProjectStorage(url:url).load(into:reopened) == .loaded)
        precondition(reopened.save() == studio.save())
        try Data([1,2,3]).write(to:url,options:.atomic)
        let corruptStore=ProjectStorage(url:url)
        precondition(corruptStore.load(into:reopened) == .protected)
        precondition(reopened.save() == original && !corruptStore.save(reopened))
        let invalid=try Data(contentsOf:url)
        precondition(invalid == Data([1,2,3]))
        let oversized=storageDir.appendingPathComponent("oversized")
        try Data(repeating:1,count:8192).write(to:oversized)
        let oversizedBytes=try ProjectStorage.readBounded(oversized)
        precondition(oversizedBytes.count==4096)
        let missingParent=storageDir.appendingPathComponent("absent/character.formwright")
        precondition(!ProjectStorage(url:missingParent).save(studio))
        let extended=NativeModel()
        for index in UInt32(12)..<UInt32(16) { precondition(extended.set(0,index,500)==1) }
        let v6=extended.export(0)!
        precondition(v6.count==90 && v6.prefix(8)==Data("FWRIGHT6".utf8))
        precondition(second.restore(v6) && second.export(0)==v6)
        try v6.write(to:dir.appendingPathComponent("swift-v6.formwright"))
        try extended.export(1)!.write(to:dir.appendingPathComponent("swift-v6.glb"))
        let preset=NativeModel()
        precondition(preset.set(1,0,4)==1 && preset.set(2,3,400)==1)
        let before=preset.export(0)!
        precondition(preset.preset(2)==1 && preset.preset(2)==0)
        let after=preset.export(0)!
        precondition(preset.get(1,0)==4 && preset.get(2,3)==400)
        precondition(preset.undo()==1 && preset.export(0)==before)
        precondition(preset.preset(UInt32.max)==(-1) && preset.redo()==1)
        precondition(preset.export(0)==after)
        try after.write(to:dir.appendingPathComponent("swift-preset.formwright"))
        try preset.export(1)!.write(to:dir.appendingPathComponent("swift-preset.glb"))
        let tank=NativeModel()
        let tankBefore=tank.export(0)!
        precondition(tank.set(1,3,2)==1)
        let tankAfter=tank.export(0)!
        precondition(tank.get(1,3)==2)
        try tankAfter.write(to:dir.appendingPathComponent("swift-tank.formwright"))
        try tank.export(1)!.write(to:dir.appendingPathComponent("swift-tank.glb"))
        try tank.export(2)!.write(to:dir.appendingPathComponent("swift-tank-rigged.glb"))
        try tank.preview()!.data.write(to:dir.appendingPathComponent("swift-tank.preview"))
        precondition(tank.undo()==1 && tank.export(0)==tankBefore)
        precondition(tank.redo()==1 && tank.export(0)==tankAfter)
        let comparison=StudioSession()
        let comparisonInitial=comparison.preview.data
        precondition(comparison.toggleComparison()==0)
        precondition(comparison.set(0,0,400)==1)
        let comparisonEdited=comparison.preview.data
        let comparisonWorking=comparison.save()
        let comparisonExport=comparison.export(1)!
        precondition(comparison.toggleComparison()==1 && comparison.isComparing())
        precondition(comparison.preview.data==comparisonInitial)
        precondition(comparison.save()==comparisonWorking && comparison.export(1)==comparisonExport)
        precondition(comparison.toggleComparison()==1 && !comparison.isComparing() && comparison.preview.data==comparisonEdited)
        let comparisonRevision=comparison.revision
        precondition(comparison.markReference()==1 && comparison.revision==comparisonRevision)
        precondition(comparison.undo()==1 && comparison.toggleComparison()==1)
        precondition(comparison.preview.data==comparisonEdited)
        precondition(comparison.redo()==1 && !comparison.isComparing())
        print("Swift native host smoke passed")
    }
}
