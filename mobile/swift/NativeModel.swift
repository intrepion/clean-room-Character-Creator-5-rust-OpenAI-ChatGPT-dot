import Foundation
import FormwrightNative

/// Owns one Rust editor. Keep on one serialized UI thread; do not share handles.
final class NativeModel {
    private let model: OpaquePointer
    init() {
        precondition(fw_abi_version() == 2)
        model = fw_new()!
    }
    deinit { fw_free(model) }

    func morphRegion(_ index:UInt32)->Int32 { fw_morph_region(index) }
    func jointRegion(_ index:UInt32)->Int32 { fw_joint_region(index) }
    func get(_ kind: UInt32, _ index: UInt32) -> Int32 {
        fw_get(model, kind, index)
    }
    @discardableResult
    func set(_ kind: UInt32, _ index: UInt32, _ value: Int32) -> Int32 {
        fw_set(model, kind, index, value)
    }
    func preset(_ index: UInt32) -> Int32 { fw_preset(model, index) }
    func bodyPreset(_ index: UInt32) -> Int32 { fw_body_preset(model, index) }
    func facePreset(_ index: UInt32) -> Int32 { fw_face_preset(model, index) }
    func posePreset(_ index: UInt32) -> Int32 { fw_pose_preset(model, index) }
    func expressionPreset(_ index: UInt32) -> Int32 { fw_expression_preset(model,index) }
    func reference(_ operation: UInt32) -> Int32 { fw_reference(model,operation) }
    func rigDimension(_ index: UInt32) -> Int32 { fw_rig_dimension(model,index) }
    func faceViewTarget() -> Float { fw_face_view_target(model) }
    func handViewTarget(_ left:Bool) -> FwHandTarget { fw_hand_view_target(model,left ? 0 : 1) }
    func lowerBodyViewTarget() -> FwHandTarget { fw_lower_body_view_target(model) }
    func footViewTarget(_ left:Bool) -> FwHandTarget { fw_foot_view_target(model,left ? 0 : 1) }
    func poseTool(_ operation:UInt32)->Int32 { fw_pose_tool(model,operation) }
    func undo() -> Int32 { fw_undo(model) }
    func redo() -> Int32 { fw_redo(model) }

    func restore(_ data: Data) -> Bool {
        data.withUnsafeBytes { span in
            fw_restore(model, span.bindMemory(to: UInt8.self).baseAddress, span.count) == 1
        }
    }
    func copyPose(_ data: Data) -> Int32 {
        data.withUnsafeBytes { span in
            fw_copy_pose(model, span.bindMemory(to: UInt8.self).baseAddress, span.count)
        }
    }
    func copyExpression(_ data: Data) -> Int32 {
        data.withUnsafeBytes { span in
            fw_copy_expression(model, span.bindMemory(to: UInt8.self).baseAddress, span.count)
        }
    }
    func copyShape(_ data:Data,_ region:UInt32) -> Int32 {
        data.withUnsafeBytes { span in
            fw_copy_shape(model, span.bindMemory(to: UInt8.self).baseAddress, span.count, region)
        }
    }
    func preview() -> PreviewPacket? { export(3).flatMap(PreviewPacket.init) }
    func export(_ kind: UInt32) -> Data? {
        return copyBlob(fw_export(model, kind))
    }
    func exportCage(_ index: UInt32) -> Data? { copyBlob(fw_export_cage(model, index)) }
    private func copyBlob(_ value: OpaquePointer?) -> Data? {
        guard let blob = value else { return nil }
        defer { fw_blob_free(blob) }
        guard let bytes = fw_blob_data(blob) else { return nil }
        return Data(bytes: bytes, count: fw_blob_len(blob))
    }
}
