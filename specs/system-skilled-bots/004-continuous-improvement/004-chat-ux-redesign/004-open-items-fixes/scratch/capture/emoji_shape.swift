// Draws one emoji cluster through CoreText into a PNG, so a flag, a keycap, a skin tone or a joined
// family draws as the one glyph a terminal shows. The renderer's own text engine draws code points
// one at a time and cannot join a cluster into its glyph.
//
// usage: swift emoji_shape.swift <text> <out.png> <size>

import CoreGraphics
import CoreText
import Foundation
import ImageIO
import UniformTypeIdentifiers

let args = CommandLine.arguments
guard args.count == 4, let size = Double(args[3]) else {
    FileHandle.standardError.write("usage: emoji_shape.swift <text> <out.png> <size>\n".data(using: .utf8)!)
    exit(2)
}
let points = CGFloat(size)
let font = CTFontCreateWithName("AppleColorEmoji" as CFString, points, nil)
let text = NSAttributedString(
    string: args[1],
    attributes: [NSAttributedString.Key(kCTFontAttributeName as String): font])
let line = CTLineCreateWithAttributedString(text)
// A joined sequence the face cannot join draws its parts side by side, so the canvas holds four.
let width = Int(points * 4)
let height = Int(points * 1.5)
guard let space = CGColorSpace(name: CGColorSpace.sRGB),
      let context = CGContext(
          data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
          space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
else {
    FileHandle.standardError.write("emoji_shape: no bitmap context\n".data(using: .utf8)!)
    exit(1)
}
context.textPosition = CGPoint(x: 4, y: points * 0.3)
CTLineDraw(line, context)
guard let image = context.makeImage(),
      let destination = CGImageDestinationCreateWithURL(
          URL(fileURLWithPath: args[2]) as CFURL, UTType.png.identifier as CFString, 1, nil)
else {
    FileHandle.standardError.write("emoji_shape: cannot write \(args[2])\n".data(using: .utf8)!)
    exit(1)
}
CGImageDestinationAddImage(destination, image, nil)
exit(CGImageDestinationFinalize(destination) ? 0 : 1)
