// 앱 아이콘: 투명 바탕, 검정 단색의 굵은 둥근 모서리와 "a 汉".
// 메뉴 막대용은 같은 모양의 단색(검정 템플릿 tray.png, 흰색 tray-white.png).
// 실행: xcrun swift make-icon.swift  (icons 폴더에서)
import AppKit

enum Style { case color, mono(NSColor) }

let black = NSColor.black

/// 모양은 128 단위 좌표(위가 0)로 그린다. inset 은 바깥 여백, line 은 모서리 선 굵기.
func render(_ pixels: Int, _ style: Style, inset: CGFloat, line: CGFloat) -> Data {
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels, bitsPerSample: 8,
        samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
        bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    let cg = NSGraphicsContext.current!.cgContext
    let unit = CGFloat(pixels) / 128
    cg.translateBy(x: 0, y: CGFloat(pixels))
    cg.scaleBy(x: unit, y: -unit)

    let low = inset + line / 2
    let high = 128 - low
    let side = high - low
    let arm = side * 0.30
    let radius = side * 0.17
    let frame = CGMutablePath()
    for (x, y, dx, dy) in [(low, low, 1.0, 1.0), (high, low, -1.0, 1.0),
                           (high, high, -1.0, -1.0), (low, high, 1.0, -1.0)] {
        frame.move(to: CGPoint(x: x, y: y + arm * dy))
        frame.addArc(tangent1End: CGPoint(x: x, y: y), tangent2End: CGPoint(x: x + arm * dx, y: y), radius: radius)
        frame.addLine(to: CGPoint(x: x + arm * dx, y: y))
    }
    let ink: NSColor
    let bold: Bool // 앱 아이콘은 더 굵고 크게, 메뉴 막대는 그대로
    switch style {
    case .color: (ink, bold) = (black, true)
    case .mono(let color): (ink, bold) = (color, false)
    }
    cg.addPath(frame)
    cg.setStrokeColor(ink.cgColor)
    cg.setLineWidth(line)
    cg.setLineCap(.round)
    cg.strokePath()

    // 글자는 실제 획의 가운데를 (x, y) 에 맞춘다.
    func draw(_ text: String, _ x: CGFloat, _ y: CGFloat, _ size: CGFloat) {
        let font = NSFont.systemFont(ofSize: size, weight: bold ? .heavy : .bold)
        let string = NSAttributedString(string: text, attributes: [.font: font, .foregroundColor: ink])
        let ctLine = CTLineCreateWithAttributedString(string)
        cg.textMatrix = .identity
        cg.textPosition = .zero
        let box = CTLineGetImageBounds(ctLine, cg)
        cg.textMatrix = CGAffineTransform(scaleX: 1, y: -1)
        cg.textPosition = CGPoint(x: x - box.midX, y: y + box.midY)
        if bold { // 획을 덧그려 더 두껍게
            cg.setTextDrawingMode(.fillStroke)
            cg.setStrokeColor(ink.cgColor)
            cg.setLineWidth(1.4)
        }
        CTLineDraw(ctLine, cg)
    }
    let scale = (128 - 2 * inset) / 104
    if bold {
        draw("a", 64 - 18 * scale, 64 - 16 * scale, 55 * scale)
        draw("汉", 64 + 16 * scale, 64 + 16 * scale, 43 * scale)
    } else {
        draw("a", 64 - 17 * scale, 64 - 10 * scale, 52 * scale)
        draw("汉", 64 + 15 * scale, 64 + 13 * scale, 40 * scale)
    }
    return rep.representation(using: .png, properties: [:])!
}

func write(_ data: Data, _ path: String) {
    try! data.write(to: URL(fileURLWithPath: path))
}

func app(_ pixels: Int) -> Data {
    // 작은 크기에서는 선이 사라지지 않게 굵게, 여백은 좁게
    pixels <= 32
        ? render(pixels, .color, inset: 3, line: 13)
        : render(pixels, .color, inset: 8, line: 10.5)
}

let set = FileManager.default.temporaryDirectory.appendingPathComponent("SnapTranslate.iconset")
try! FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
for size in [16, 32, 128, 256, 512] {
    write(app(size), set.appendingPathComponent("icon_\(size)x\(size).png").path)
    write(app(size * 2), set.appendingPathComponent("icon_\(size)x\(size)@2x.png").path)
}
let iconutil = Process()
iconutil.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
iconutil.arguments = ["-c", "icns", set.path, "-o", "icon.icns"]
try! iconutil.run()
iconutil.waitUntilExit()
precondition(iconutil.terminationStatus == 0, "iconutil 실패")
try! FileManager.default.removeItem(at: set)

write(app(32), "32x32.png")
write(app(128), "128x128.png")
write(app(256), "128x128@2x.png")
write(app(512), "icon.png")
write(render(44, .mono(.black), inset: 5, line: 8), "tray.png")
write(render(44, .mono(.white), inset: 5, line: 8), "tray-white.png")
