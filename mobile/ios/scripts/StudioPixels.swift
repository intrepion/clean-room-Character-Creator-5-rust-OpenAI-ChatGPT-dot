import CoreGraphics
import Foundation
import ImageIO

@main
enum StudioPixels {
    static func main() throws {
        let url=URL(fileURLWithPath:CommandLine.arguments[1])
        guard let source=CGImageSourceCreateWithURL(url as CFURL,nil),
              let image=CGImageSourceCreateImageAtIndex(source,0,nil) else { exit(1) }
        let size=192
        var rgba=[UInt8](repeating:0,count:size*size*4)
        let valid=rgba.withUnsafeMutableBytes { bytes -> Bool in
            guard let color=CGColorSpace(name:CGColorSpace.sRGB),
                  let context=CGContext(data:bytes.baseAddress,width:size,height:size,bitsPerComponent:8,
                    bytesPerRow:size*4,space:color,
                    bitmapInfo:CGImageAlphaInfo.premultipliedLast.rawValue | CGBitmapInfo.byteOrder32Big.rawValue) else { return false }
            context.interpolationQuality = .none
            context.draw(image,in:CGRect(x:0,y:0,width:size,height:size))
            return true
        }
        guard valid else { exit(1) }
        var cloth=0,skin=0,background=0
        // Ignore side margins. Require three independent image regions/colors,
        // not just an app toolbar, solid clear color, or diagnostic label.
        for y in 12..<(size-12) {
            for x in 35..<(size-35) {
                let at=(y*size+x)*4
                let r=Int(rgba[at]),g=Int(rgba[at+1]),b=Int(rgba[at+2])
                if g>r+19 && b>r+12 && g>b-8 && g>70 { cloth+=1 }
                if r>g+13 && g>b+8 && r>80 { skin+=1 }
                if abs(r-37)+abs(g-43)+abs(b-53)<18 { background+=1 }
            }
        }
        print("Metal studio samples: cloth=\(cloth) skin=\(skin) background=\(background)")
        if cloth<40 || skin<40 || background<1000 { exit(1) }
    }
}
