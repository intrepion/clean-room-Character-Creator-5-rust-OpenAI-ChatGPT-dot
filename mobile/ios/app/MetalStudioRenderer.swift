import MetalKit
import UIKit

/// All commands stay on the UI thread; the retained immutable upload is
/// replaced only when StudioSession.revision changes.
@MainActor
final class MetalStudioRenderer: NSObject, @preconcurrency MTKViewDelegate {
    private let session: StudioSession
    private let device: MTLDevice
    private let queue: MTLCommandQueue
    private let pipeline: MTLRenderPipelineState
    private let depth: MTLDepthStencilState
    private var uploadedRevision: UInt64?
    private var mesh: MTLBuffer?

    init?(view: MTKView, session: StudioSession) {
        guard let device=MTLCreateSystemDefaultDevice(),
              let queue=device.makeCommandQueue() else { return nil }
        let library: MTLLibrary?
        if let compiled=device.makeDefaultLibrary() {
            library=compiled
        } else if let url=Bundle.main.url(forResource:"studio",withExtension:"metal"),
                  let source=try? String(contentsOf:url,encoding:.utf8) {
            library=try? device.makeLibrary(source:source,options:nil)
        } else { library=nil }
        guard let library,
              let vertex=library.makeFunction(name:"studioVertex"),
              let fragment=library.makeFunction(name:"studioFragment") else { return nil }
        view.device=device
        view.colorPixelFormat = .bgra8Unorm_srgb
        view.depthStencilPixelFormat = .depth32Float
        view.clearColor=MTLClearColor(red:0.018,green:0.024,blue:0.036,alpha:1)
        view.clearDepth=1
        view.isPaused=true
        view.enableSetNeedsDisplay=true
        let descriptor=MTLVertexDescriptor()
        for i in 0..<3 {
            descriptor.attributes[i].format = i == 2 ? .ushort4Normalized : .float3
            descriptor.attributes[i].offset = i*12
            descriptor.attributes[i].bufferIndex = 0
        }
        descriptor.layouts[0].stride=PreviewPacket.stride
        let state=MTLRenderPipelineDescriptor()
        state.vertexDescriptor=descriptor
        state.vertexFunction=vertex
        state.fragmentFunction=fragment
        state.colorAttachments[0].pixelFormat=view.colorPixelFormat
        state.depthAttachmentPixelFormat=view.depthStencilPixelFormat
        guard let pipeline=try? device.makeRenderPipelineState(descriptor:state) else { return nil }
        let depthDescriptor=MTLDepthStencilDescriptor()
        depthDescriptor.depthCompareFunction = .less
        depthDescriptor.isDepthWriteEnabled=true
        guard let depth=device.makeDepthStencilState(descriptor:depthDescriptor) else { return nil }
        self.session=session;self.device=device;self.queue=queue;self.pipeline=pipeline;self.depth=depth
        super.init()
        view.delegate=self
    }
    func mtkView(_ view: MTKView,drawableSizeWillChange size: CGSize) {
        view.setNeedsDisplay()
    }
    func draw(in view: MTKView) {
        let packet=session.preview
        if uploadedRevision != session.revision {
            guard let updated=packet.data.withUnsafeBytes({ bytes in
                bytes.baseAddress.flatMap { device.makeBuffer(bytes:$0,length:bytes.count,options:.storageModeShared) }
            }) else { return }
            mesh=updated;uploadedRevision=session.revision
        }
        guard let mesh,
              let uniforms=session.uniforms(width:Int(view.drawableSize.width),height:Int(view.drawableSize.height)),
              let descriptor=view.currentRenderPassDescriptor,
              let drawable=view.currentDrawable,
              let command=queue.makeCommandBuffer(),
              let encoder=command.makeRenderCommandEncoder(descriptor:descriptor) else { return }
        encoder.setRenderPipelineState(pipeline)
        encoder.setDepthStencilState(depth)
        encoder.setCullMode(.back)
        encoder.setFrontFacing(.counterClockwise)
        encoder.setVertexBuffer(mesh,offset:PreviewPacket.header,index:0)
        uniforms.withUnsafeBytes { bytes in
            if let address=bytes.baseAddress { encoder.setVertexBytes(address,length:bytes.count,index:1) }
        }
        encoder.drawIndexedPrimitives(type:.triangle,indexCount:packet.indexCount,indexType:.uint32,
                                      indexBuffer:mesh,indexBufferOffset:packet.indexOffset)
        encoder.endEncoding();command.present(drawable);command.commit()
    }
}
