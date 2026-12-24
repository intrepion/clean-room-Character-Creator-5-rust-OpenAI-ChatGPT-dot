import Foundation

/// Cardinal inspection views in the original model coordinate system.
enum ViewAngle: Int, CaseIterable {
    case front,left,back,right
    var title: String { ["Front view","Left profile","Back view","Right profile"][rawValue] }
    var rotation: (Float,Float) {
        switch self {
        case .front: (0,1)
        case .left: (1,0)
        case .back: (0,-1)
        case .right: (-1,0)
        }
    }
}

/// UI-thread-owned state. Keep the render packet until a model change succeeds.
final class StudioSession {
    private let model = NativeModel()
    private(set) var preview: PreviewPacket
    private(set) var revision: UInt64 = 0
    private var exactAngle:ViewAngle? = .front
    private(set) var yaw: Float = 0
    private(set) var pitch: Float = 0
    private(set) var distance: Float = 3.4
    private(set) var orthographic=false
    private(set) var studioLight=0
    func cycleLight() { studioLight=(studioLight+1)%3 }

    func toggleProjection() { orthographic.toggle() }
    private enum Framing { case body,face,leftHand,rightHand,leftFoot,rightFoot,lowerBody }
    private var framing=Framing.body
    func frameFace(_ face:Bool) { framing=face ? .face : .body; orient(.front); distance=face ? 0.95 : 3.4 }
    func frameHand(_ left:Bool) { framing=left ? .leftHand : .rightHand; orient(.front); distance=0.60 }

    func frameLowerBody() { framing = .lowerBody; orient(.front); distance=1.9 }
    func frameFoot(_ left:Bool) { framing=left ? .leftFoot : .rightFoot; orient(.front); distance=0.60 }

    private var savedBaseline: Data
    init() {
        preview = model.preview()!
        savedBaseline = model.export(0)!
    }
    func hasUnsavedEdits() -> Bool { save() != savedBaseline }
    func markSaved() { savedBaseline = save() }

    func orient(_ angle:ViewAngle) {
        yaw=Float(angle.rawValue)*Float.pi/2; pitch=0; exactAngle=angle
    }
    func orbit(horizontal: Float, vertical: Float) {
        guard horizontal.isFinite, vertical.isFinite else { return }
        let turn = 2 * Float.pi
        let prior=(yaw,pitch)
        yaw = (yaw + horizontal.truncatingRemainder(dividingBy: turn)).truncatingRemainder(dividingBy: turn)
        pitch = min(1.45,max(-1.45,pitch+min(3,max(-3,vertical))))
        if prior != (yaw,pitch) { exactAngle=nil }
    }
    func zoom(factor: Float) {
        guard factor.isFinite, factor > 0 else { return }
        distance = min(8,max(0.18,distance/factor))
    }
    func uniforms(width: Int,height: Int) -> [Float]? {
        guard width > 0, height > 0 else { return nil }
        let x:Float, y:Float, z:Float
        switch framing {
        case .body: (x,y,z)=(0,0.9,0)
        case .face: (x,y,z)=(0,model.faceViewTarget(),0)
        case .leftHand,.rightHand:
            let p=model.handViewTarget(framing == .leftHand)
            (x,y,z)=(p.x,p.y,p.z)
        case .lowerBody:
            let p=model.lowerBodyViewTarget()
            (x,y,z)=(p.x,p.y,p.z)
        case .leftFoot,.rightFoot:
            let p=model.footViewTarget(framing == .leftFoot)
            (x,y,z)=(p.x,p.y,p.z)
        }
        let rotation=exactAngle?.rotation ?? (sin(yaw),cos(yaw))
        return [rotation.0,rotation.1,sin(pitch),cos(pitch),distance,y,Float(width)/Float(height),2.4142137,x,z,orthographic ? 1 : 0,Float(studioLight)]
    }

    private(set) var fineMode=false
    func toggleFine() { fineMode.toggle() }
    func rigDimensions() -> [Int32] { (0..<4).map { model.rigDimension(UInt32($0)) } }
    func text(_ kind:UInt32,_ index:UInt32)->String {
        let value=get(kind,index)
        guard value != Int32.min else { return "—" }
        if kind==1 && index==2 { return ["Short crop","Side sweep","Full sweep","Close crop","Coiled crop","Rounded bob"][Int(value)] }
        if kind==1 && (index==5 || index==6) { return ["Auto","Coal","Ivory","Moss","Rust","Cobalt","Sand"][Int(value)] }
        return kind==2 ? String(format:"%.1f°",Double(value)/10) : String(value)
    }
    @discardableResult func adjust(_ kind:UInt32,_ index:UInt32,_ direction:Int32)->Int32 {
        guard direction == -1 || direction == 1 else { return -1 }
        let value=get(kind,index)
        guard value != Int32.min else { return -1 }
        let step:Int32 = kind==1 || fineMode ? 1 : 50
        return set(kind,index,value+direction*step)
    }
    func morphRegion(_ index:UInt32)->Int32 { model.morphRegion(index) }
    func jointRegion(_ index:UInt32)->Int32 { model.jointRegion(index) }
    func get(_ kind: UInt32,_ index: UInt32) -> Int32 { model.get(kind,index) }
    @discardableResult func set(_ kind: UInt32,_ index: UInt32,_ value: Int32) -> Int32 {
        update(model.set(kind,index,value))
    }
    @discardableResult func preset(_ index: UInt32) -> Int32 { update(model.preset(index)) }
    @discardableResult func bodyPreset(_ index: UInt32) -> Int32 { update(model.bodyPreset(index)) }
    @discardableResult func facePreset(_ index: UInt32) -> Int32 { update(model.facePreset(index)) }
    @discardableResult func posePreset(_ index: UInt32) -> Int32 { update(model.posePreset(index)) }
    @discardableResult func expressionPreset(_ index: UInt32) -> Int32 { update(model.expressionPreset(index)) }
    func isComparing() -> Bool { model.reference(2)==1 }
    @discardableResult func markReference() -> Int32 {
        let wasComparing=isComparing()
        let result=model.reference(0)
        if wasComparing && result==1 { refresh() }
        return result
    }
    @discardableResult func toggleComparison() -> Int32 { update(model.reference(1)) }
    @discardableResult func poseTool(_ operation:UInt32)->Int32 { update(model.poseTool(operation)) }
    @discardableResult func copyPose(_ bytes:Data)->Int32 { update(model.copyPose(bytes)) }
    @discardableResult func copyExpression(_ bytes:Data)->Int32 { update(model.copyExpression(bytes)) }
    @discardableResult func copyShape(_ bytes:Data,_ region:UInt32)->Int32 { update(model.copyShape(bytes,region)) }
    @discardableResult func undo() -> Int32 { update(model.undo()) }
    @discardableResult func redo() -> Int32 { update(model.redo()) }
    func save() -> Data { model.export(0)! }
    func export(_ kind: UInt32) -> Data? { model.export(kind) }
    func exportCage(_ index: UInt32) -> Data? { model.exportCage(index) }
    func open(_ bytes: Data) -> Bool {
        guard model.restore(bytes) else { return false }
        refresh()
        return true
    }
    private func update(_ result: Int32) -> Int32 {
        if result == 1 { refresh() }
        return result
    }
    private func refresh() {
        preview = model.preview()!
        revision &+= 1
    }
}
