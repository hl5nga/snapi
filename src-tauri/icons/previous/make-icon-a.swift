// 앱 아이콘(보라-검정 바탕, 흰 캡처 틀 + A/한)을 그린다. 32px 이하는 틀을 빼고 글자를 키운다.
// 실행: xcrun swift make-icon.swift  (icons 폴더에서)
import AppKit

let ink = NSColor.white
let soft = NSColor(srgbRed: 0.85, green: 0.80, blue: 1.00, alpha: 1)
let purple = NSColor(srgbRed: 0.49, green: 0.23, blue: 0.93, alpha: 1)
let black = NSColor(srgbRed: 0.04, green: 0.02, blue: 0.08, alpha: 1)

func render(_ pixels: Int) -> Data {
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels, bitsPerSample: 8,
        samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
        bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    let cg = NSGraphicsContext.current!.cgContext
    // 128 단위 좌표, 위가 0. 바탕은 macOS 아이콘 격자(1024 중 824)에 맞춘다.
    let unit = CGFloat(pixels) / 128
    cg.translateBy(x: 0, y: CGFloat(pixels))
    cg.scaleBy(x: unit, y: -unit)

    let plate = NSBezierPath(roundedRect: NSRect(x: 12.5, y: 12.5, width: 103, height: 103), xRadius: 23, yRadius: 23)
    // 왼쪽 위 보라에서 오른쪽 아래 검정으로. 좌표가 뒤집혀 있어 각도는 45도.
    NSGradient(starting: purple, ending: black)!.draw(in: plate, angle: 45)

    let small = pixels <= 32
    if !small {
        let frame = CGMutablePath()
        for (corner, dx, dy) in [(CGPoint(x: 32, y: 32), 1.0, 1.0), (CGPoint(x: 96, y: 32), -1.0, 1.0),
                                 (CGPoint(x: 96, y: 96), -1.0, -1.0), (CGPoint(x: 32, y: 96), 1.0, -1.0)] {
            frame.move(to: CGPoint(x: corner.x, y: corner.y + 13 * dy))
            frame.addArc(tangent1End: corner, tangent2End: CGPoint(x: corner.x + 13 * dx, y: corner.y), radius: 4)
            frame.addLine(to: CGPoint(x: corner.x + 13 * dx, y: corner.y))
        }
        cg.addPath(frame)
        cg.setStrokeColor(ink.cgColor)
        cg.setLineWidth(6)
        cg.setLineCap(.round)
        cg.strokePath()
    }

    // 글자는 기준선 위치를 정해 그린다.
    func draw(_ text: String, x: CGFloat, baseline: CGFloat, size: CGFloat, color: NSColor) {
        let font = NSFont.systemFont(ofSize: size, weight: .bold)
        let string = NSAttributedString(string: text, attributes: [.font: font, .foregroundColor: color])
        let line = CTLineCreateWithAttributedString(string)
        let width = CTLineGetTypographicBounds(line, nil, nil, nil)
        cg.textMatrix = CGAffineTransform(scaleX: 1, y: -1)
        cg.textPosition = CGPoint(x: x - width / 2, y: baseline)
        CTLineDraw(line, cg)
    }
    if small {
        draw("A", x: 48, baseline: 68, size: 52, color: ink)
        draw("한", x: 79, baseline: 100, size: 46, color: soft)
    } else {
        draw("A", x: 51, baseline: 64, size: 31, color: ink)
        draw("한", x: 74, baseline: 87, size: 29, color: soft)
    }
    return rep.representation(using: .png, properties: [:])!
}

func write(_ pixels: Int, _ path: String) {
    try! render(pixels).write(to: URL(fileURLWithPath: path))
}

let set = FileManager.default.temporaryDirectory.appendingPathComponent("SnapTranslate.iconset")
try! FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
for size in [16, 32, 128, 256, 512] {
    write(size, set.appendingPathComponent("icon_\(size)x\(size).png").path)
    write(size * 2, set.appendingPathComponent("icon_\(size)x\(size)@2x.png").path)
}
let iconutil = Process()
iconutil.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
iconutil.arguments = ["-c", "icns", set.path, "-o", "icon.icns"]
try! iconutil.run()
iconutil.waitUntilExit()
precondition(iconutil.terminationStatus == 0, "iconutil 실패")
try! FileManager.default.removeItem(at: set)

write(32, "32x32.png")
write(128, "128x128.png")
write(256, "128x128@2x.png")
write(512, "icon.png")
