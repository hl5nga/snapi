// source/ 의 확정 로고 세 장에서 모든 아이콘을 만든다.
//   color.png    : 파란 바탕의 컬러 로고 → 앱 아이콘(128px 이상)
//   gradient.png : 바탕 없는 그라데이션 로고 → 작은 아이콘(64px 이하)
//   mono.png     : 검정 단색 로고 → 메뉴 막대(검정 템플릿 tray.png, 흰색 tray-white.png)
// 원본의 흰 바탕은 투명하게 지운다.
// 실행: xcrun swift make-icon.swift  (icons 폴더에서)
import AppKit

let space = CGColorSpace(name: CGColorSpace.sRGB)!

/// 곱해진 알파(RGBA, 위에서 아래) 버퍼
struct Bitmap {
    let width: Int, height: Int
    var pixels: [UInt8]

    init(_ width: Int, _ height: Int) {
        (self.width, self.height) = (width, height)
        pixels = [UInt8](repeating: 0, count: width * height * 4)
    }

    init(path: String) {
        let data = try! Data(contentsOf: URL(fileURLWithPath: path))
        let image = NSBitmapImageRep(data: data)!.cgImage!
        self.init(image.width, image.height)
        let (w, h) = (width, height)
        pixels.withUnsafeMutableBytes {
            let context = CGContext(data: $0.baseAddress, width: w, height: h, bitsPerComponent: 8,
                                    bytesPerRow: w * 4, space: space,
                                    bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
            // 원본이 투명 바탕이어도 같게 처리되도록 흰색 위에 얹는다.
            context.setFillColor(CGColor(red: 1, green: 1, blue: 1, alpha: 1))
            context.fill(CGRect(x: 0, y: 0, width: w, height: h))
            context.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
        }
    }

    var image: CGImage {
        let provider = CGDataProvider(data: Data(pixels) as CFData)!
        return CGImage(width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32,
                       bytesPerRow: width * 4, space: space,
                       bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
                       provider: provider, decode: nil, shouldInterpolate: true,
                       intent: .defaultIntent)!
    }

    mutating func set(_ i: Int, _ r: Double, _ g: Double, _ b: Double, _ alpha: Double) {
        for (k, v) in [r, g, b].enumerated() {
            pixels[i * 4 + k] = UInt8(max(0, min(255, v * alpha)).rounded())
        }
        pixels[i * 4 + 3] = UInt8((alpha * 255).rounded())
    }

    /// 보이는 부분을 감싸는 사각형
    var bounds: CGRect {
        var (x0, y0, x1, y1) = (width, height, 0, 0)
        for y in 0..<height {
            for x in 0..<width where pixels[(y * width + x) * 4 + 3] > 40 {
                (x0, y0, x1, y1) = (min(x0, x), min(y0, y), max(x1, x), max(y1, y))
            }
        }
        return CGRect(x: x0, y: y0, width: x1 - x0 + 1, height: y1 - y0 + 1)
    }
}

/// 컬러 로고: 바깥에서 이어진 흰색·회색(그림자)만 지운다. 안쪽의 흰 그림은 남는다.
func cutOutTile(_ source: Bitmap) -> Bitmap {
    let (w, h) = (source.width, source.height)
    func isBackground(_ i: Int) -> Bool {
        let p = source.pixels[(i * 4)..<(i * 4 + 3)]
        return Int(p.max()!) - Int(p.min()!) < 60
    }
    var outside = [Bool](repeating: false, count: w * h)
    var stack = [0, w - 1, w * (h - 1), w * h - 1]
    while let i = stack.popLast() {
        if outside[i] || !isBackground(i) { continue }
        outside[i] = true
        let (x, y) = (i % w, i / w)
        if x > 0 { stack.append(i - 1) }
        if x < w - 1 { stack.append(i + 1) }
        if y > 0 { stack.append(i - w) }
        if y < h - 1 { stack.append(i + w) }
    }
    // 흰색이 섞인 가장자리를 2px 깎고 1px 부드럽게 한다.
    var keep = outside.map { !$0 }
    for _ in 0..<2 {
        let before = keep
        for y in 1..<(h - 1) {
            for x in 1..<(w - 1) {
                let i = y * w + x
                keep[i] = before[i] && before[i - 1] && before[i + 1] && before[i - w] && before[i + w]
            }
        }
    }
    var out = Bitmap(w, h)
    for y in 1..<(h - 1) {
        for x in 1..<(w - 1) {
            let i = y * w + x
            var count = 0
            for dy in -1...1 {
                for dx in -1...1 where keep[i + dy * w + dx] { count += 1 }
            }
            if count > 0 && !outside[i] {
                let p = source.pixels
                out.set(i, Double(p[i * 4]), Double(p[i * 4 + 1]), Double(p[i * 4 + 2]), Double(count) / 9)
            }
        }
    }
    return out
}

/// 흰 바탕의 그림에서 잉크만 남긴다. ink 를 주면 그 색 하나로 칠한다.
func cutOutInk(_ source: Bitmap, ink: (Double, Double, Double)?) -> Bitmap {
    var out = Bitmap(source.width, source.height)
    for i in 0..<(source.width * source.height) {
        let r = Double(source.pixels[i * 4]), g = Double(source.pixels[i * 4 + 1])
        let b = Double(source.pixels[i * 4 + 2])
        // 빨강 값이 흰색에서 멀수록 진하다. (검정 0, 파랑·보라 80 이하)
        var alpha = min(1, (255 - r) / (ink == nil ? 180 : 235))
        if alpha < 0.08 { alpha = 0 } // 바탕의 옅은 얼룩
        if alpha == 0 { continue }
        if let (ir, ig, ib) = ink {
            out.set(i, ir, ig, ib, alpha)
        } else {
            let original = { (c: Double) in max(0, (c - (1 - alpha) * 255) / alpha) }
            out.set(i, original(r), original(g), original(b), alpha)
        }
    }
    return out
}

/// crop 영역을 pixels 크기 캔버스의 가운데 box 크기로 줄여 PNG 로 만든다.
func png(_ source: Bitmap, crop: CGRect, pixels: Int, box: CGFloat) -> Data {
    let side = max(crop.width, crop.height)
    let square = CGRect(x: crop.midX - side / 2, y: crop.midY - side / 2, width: side, height: side)
    let cut = source.image.cropping(to: square.integral)!
    let context = CGContext(data: nil, width: pixels, height: pixels, bitsPerComponent: 8,
                            bytesPerRow: 0, space: space,
                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    context.interpolationQuality = .high
    let margin = (CGFloat(pixels) - box) / 2
    context.draw(cut, in: CGRect(x: margin, y: margin, width: box, height: box))
    return NSBitmapImageRep(cgImage: context.makeImage()!).representation(using: .png, properties: [:])!
}

func write(_ data: Data, _ path: String) {
    try! data.write(to: URL(fileURLWithPath: path))
}

let tile = cutOutTile(Bitmap(path: "source/color.png"))
let glyph = cutOutInk(Bitmap(path: "source/gradient.png"), ink: nil)
let black = cutOutInk(Bitmap(path: "source/mono.png"), ink: (0, 0, 0))
let white = cutOutInk(Bitmap(path: "source/mono.png"), ink: (255, 255, 255))
let (tileBounds, glyphBounds, monoBounds) = (tile.bounds, glyph.bounds, black.bounds)
print("tile \(tileBounds)\nglyph \(glyphBounds)\nmono \(monoBounds)")

func app(_ pixels: Int) -> Data {
    let size = CGFloat(pixels)
    // 작은 크기는 바탕 없는 로고를 꽉 차게, 큰 크기는 macOS 아이콘 여백(824/1024)에 맞춘다.
    return pixels <= 64
        ? png(glyph, crop: glyphBounds, pixels: pixels, box: size * 0.92)
        : png(tile, crop: tileBounds, pixels: pixels, box: size * 824 / 1024)
}

let set = FileManager.default.temporaryDirectory.appendingPathComponent("Snapi.iconset")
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
write(app(64), "64x64.png")
write(app(128), "128x128.png")
write(app(256), "128x128@2x.png")
write(app(512), "icon.png")
write(png(black, crop: monoBounds, pixels: 44, box: 36), "tray.png")
write(png(white, crop: monoBounds, pixels: 44, box: 36), "tray-white.png")

// Windows 용 .ico (PNG 를 그대로 담는다)
let sizes = [16, 32, 48, 64, 128, 256]
let images = sizes.map(app)
var ico = Data([0, 0, 1, 0, UInt8(sizes.count), 0])
var offset = 6 + 16 * sizes.count
func little(_ value: Int, _ bytes: Int) -> [UInt8] { (0..<bytes).map { UInt8((value >> (8 * $0)) & 255) } }
for (size, image) in zip(sizes, images) {
    ico.append(contentsOf: [UInt8(size % 256), UInt8(size % 256), 0, 0, 1, 0, 32, 0])
    ico.append(contentsOf: little(image.count, 4) + little(offset, 4))
    offset += image.count
}
images.forEach { ico.append($0) }
write(ico, "icon.ico")
