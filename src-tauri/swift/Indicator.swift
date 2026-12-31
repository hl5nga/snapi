// 음성 입력 중 화면 아래 가운데에 뜨는 표시. 말소리에 따라 선이 흐른다.
// 초점을 가져가면 받아쓴 글이 원래 입력 칸에 들어가지 않으므로, 활성화되지 않는 패널이다.
// 클릭은 기록 목록을 보여줄 때만 받는다.
import AppKit
import Carbon.HIToolbox

private let panelSize = NSSize(width: 312, height: 44)
private let listWidth: CGFloat = 380
private let rowHeight: CGFloat = 30
private let footerHeight: CGFloat = 24
/// 이만큼 아무 소리도 없으면 마이크를 확인하라고 알린다.
private let quietAfter: TimeInterval = 3

/// 음성 인식 언어: 1 한국어, 2 영어
/// fixed 는 설정에서 고정한 언어(0 이면 입력 소스를 따른다), fallback 은 입력 소스가 한·영이 아닐 때 쓴다.
private final class VoiceLanguage: @unchecked Sendable {
    var fixed: Int32 = 0
    var fallback: Int32 = 1

    /// 입력 소스 함수는 메인 스레드에서만 부른다.
    func code() -> Int32 {
        if fixed != 0 { return fixed }
        let source = TISCopyCurrentKeyboardInputSource().takeRetainedValue()
        guard let pointer = TISGetInputSourceProperty(source, kTISPropertyInputSourceLanguages),
              let first = (Unmanaged<CFArray>.fromOpaque(pointer).takeUnretainedValue() as? [String])?.first
        else { return fallback }
        return first.hasPrefix("ko") ? 1 : first.hasPrefix("en") ? 2 : fallback
    }
}

private let voiceLanguage = VoiceLanguage()

@_cdecl("st_voice_language")
public func stVoiceLanguage(_ fixed: Int32, _ fallback: Int32) {
    voiceLanguage.fixed = fixed
    voiceLanguage.fallback = fallback
}

/// 지금 받아 적을 언어
@_cdecl("st_voice_code")
public func stVoiceCode() -> Int32 {
    Thread.isMainThread ? voiceLanguage.code() : DispatchQueue.main.sync { voiceLanguage.code() }
}

enum IndicatorState: Int32 {
    case hidden, listening, working, notice, list, ending
}

/// 색은 ui/styles.css 의 테마를 따른다.
struct IndicatorColors {
    let background: [NSColor]
    let text: NSColor
    let wave: NSColor
    let border: NSColor

    static func named(_ theme: String, dark: Bool) -> IndicatorColors {
        func hex(_ value: Int, _ alpha: CGFloat = 1) -> NSColor {
            NSColor(srgbRed: CGFloat(value >> 16 & 255) / 255, green: CGFloat(value >> 8 & 255) / 255,
                    blue: CGFloat(value & 255) / 255, alpha: alpha)
        }
        switch theme == "system" ? (dark ? "dark" : "light") : theme {
        case "dark":
            return .init(background: [hex(0x2a2a2c)], text: hex(0xf2f2f7), wave: hex(0x0a84ff), border: hex(0x55555a))
        case "purple":
            return .init(background: [hex(0x2c1560), hex(0x0a0514)], text: hex(0xf4f1ff), wave: hex(0x8b5cf6), border: hex(0xffffff, 0.22))
        case "metallic":
            return .init(background: [hex(0xf4f5f7), hex(0xcfd3d9), hex(0xeceef1), hex(0xc3c8cf)], text: hex(0x1b1f25),
                         wave: hex(0x46607c), border: hex(0x3c4450, 0.3))
        case "royalblue":
            // 파란 바탕에서는 강조색이 묻혀 밝은 색을 쓴다.
            return .init(background: [hex(0x2346b8), hex(0x0d1a55)], text: hex(0xffffff), wave: hex(0x9db8ff), border: hex(0xffffff, 0.28))
        default:
            return .init(background: [hex(0xffffff)], text: hex(0x1d1d1f), wave: hex(0x007aff), border: hex(0xd1d1d6))
        }
    }
}

final class IndicatorView: NSView {
    var colors = IndicatorColors.named("light", dark: false)
    var state = IndicatorState.listening
    var label = ""
    var level: CGFloat = 0 // 0...1
    var language = "" // 받아 적을 언어: "한", "A"
    var phase: CGFloat = 0
    var rows: [String] = []
    var footer = ""
    var hover = -1
    var onPick: ((Int) -> Void)?

    var listSize: NSSize {
        NSSize(width: listWidth, height: 8 + rowHeight * CGFloat(rows.count) + footerHeight)
    }

    private func rowRect(_ index: Int) -> NSRect {
        NSRect(x: 6, y: bounds.height - 6 - rowHeight * CGFloat(index + 1), width: bounds.width - 12, height: rowHeight)
    }

    private func row(at event: NSEvent) -> Int {
        let point = convert(event.locationInWindow, from: nil)
        return rows.indices.first { rowRect($0).contains(point) } ?? -1
    }

    // 다른 앱이 앞에 있어도 첫 클릭부터 받는다.
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    override func mouseDown(with event: NSEvent) {
        let index = row(at: event)
        if state == .list && index >= 0 { onPick?(index) }
    }

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        trackingAreas.forEach(removeTrackingArea)
        addTrackingArea(NSTrackingArea(rect: bounds, options: [.mouseMoved, .mouseEnteredAndExited, .activeAlways], owner: self))
    }

    override func mouseMoved(with event: NSEvent) {
        let index = row(at: event)
        if index != hover {
            hover = index
            needsDisplay = true
        }
    }

    override func mouseExited(with event: NSEvent) {
        hover = -1
        needsDisplay = true
    }

    private func write(_ string: String, in rect: NSRect, size: CGFloat = 12, color: NSColor, center: Bool = false) {
        let style = NSMutableParagraphStyle()
        style.lineBreakMode = .byTruncatingTail
        style.alignment = center ? .center : .left
        let text = NSAttributedString(string: string, attributes: [
            .font: NSFont.systemFont(ofSize: size, weight: .medium), .foregroundColor: color, .paragraphStyle: style,
        ])
        let height = text.size().height
        text.draw(in: NSRect(x: rect.minX, y: rect.midY - height / 2, width: rect.width, height: height))
    }

    private func drawList() {
        for (index, line) in rows.enumerated() {
            let rect = rowRect(index)
            if index == hover {
                colors.wave.withAlphaComponent(0.22).setFill()
                NSBezierPath(roundedRect: rect, xRadius: 8, yRadius: 8).fill()
            }
            write("\(index + 1)", in: NSRect(x: rect.minX + 10, y: rect.minY, width: 16, height: rect.height), color: colors.wave)
            write(line, in: NSRect(x: rect.minX + 30, y: rect.minY, width: rect.width - 40, height: rect.height), color: colors.text)
        }
        write(footer, in: NSRect(x: 12, y: 3, width: bounds.width - 24, height: footerHeight), size: 11,
              color: colors.text.withAlphaComponent(0.6), center: true)
    }

    override func draw(_ dirty: NSRect) {
        let radius = state == .list ? 14 : bounds.height / 2 - 0.5
        let shape = NSBezierPath(roundedRect: bounds.insetBy(dx: 0.5, dy: 0.5), xRadius: radius, yRadius: radius)
        if colors.background.count > 1 {
            NSGradient(colors: colors.background)?.draw(in: shape, angle: -65)
        } else {
            colors.background[0].setFill()
            shape.fill()
        }
        colors.border.setStroke()
        shape.lineWidth = 1
        shape.stroke()

        if state == .list {
            drawList()
            return
        }
        if state == .notice {
            write(label, in: bounds.insetBy(dx: 16, dy: 0), color: colors.text, center: true)
            return
        }

        let wave = NSRect(x: 18, y: bounds.midY - 12, width: 96, height: 24)
        colors.wave.setStroke()
        colors.wave.setFill()
        // 듣는 중에는 음량만큼, 정리하는 중에는 잔잔하게 흐른다.
        let height = state == .working ? 3 : 2 + level * 9
        let path = NSBezierPath()
        for step in 0...96 {
            let x = CGFloat(step)
            let edge = sin(.pi * x / 96) // 양 끝은 가라앉힌다
            let point = NSPoint(x: wave.minX + x, y: wave.midY + sin(x / 24 * .pi - phase) * height * edge)
            if step == 0 { path.move(to: point) } else { path.line(to: point) }
        }
        path.lineWidth = 2
        path.lineCapStyle = .round
        path.stroke()

        let style = NSMutableParagraphStyle()
        style.lineBreakMode = .byTruncatingTail
        let text = NSAttributedString(string: label, attributes: [
            .font: NSFont.systemFont(ofSize: 12, weight: .medium), .foregroundColor: colors.text, .paragraphStyle: style,
        ])
        let size = text.size()
        text.draw(in: NSRect(x: wave.maxX + 12, y: bounds.midY - size.height / 2, width: bounds.width - wave.maxX - 54, height: size.height))

        let badge = NSRect(x: bounds.width - 36, y: bounds.midY - 11, width: 22, height: 22)
        colors.wave.withAlphaComponent(0.2).setFill()
        NSBezierPath(roundedRect: badge, xRadius: 6, yRadius: 6).fill()
        write(language, in: badge, color: colors.text, center: true)
    }
}

/// 모두 메인 스레드에서 다룬다.
private final class Indicator: @unchecked Sendable {
    private var panel: NSPanel?
    private let view = IndicatorView(frame: NSRect(origin: .zero, size: panelSize))
    private var timer: Timer?
    private var shown = 0 // 사라지는 중에 다시 켜지면 앞의 사라지기를 무시한다
    private var started = Date()
    private var heard = false
    private var label = ""
    private var quiet = ""
    private var ends = Date()
    var pick: (@convention(c) (Int32) -> Void)?

    private func make() -> NSPanel {
        let panel = NSPanel(contentRect: NSRect(origin: .zero, size: panelSize), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = true
        panel.level = .statusBar
        panel.ignoresMouseEvents = true
        panel.hidesOnDeactivate = false
        panel.canHide = false // 원래 앱에 초점을 돌려주려고 Snapi 를 숨겨도 남는다
        panel.isReleasedWhenClosed = false
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .transient]
        panel.contentView = view
        return panel
    }

    func apply(_ state: IndicatorState, theme: String, label: String, quiet: String) {
        if state == .hidden {
            hide()
            return
        }
        let panel = self.panel ?? make()
        self.panel = panel
        shown += 1
        let dark = NSApp.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
        view.colors = .named(theme, dark: dark)
        view.state = state
        view.rows = state == .list ? label.components(separatedBy: "\n") : []
        view.footer = state == .list ? quiet : ""
        view.hover = -1
        view.onPick = { [weak self] index in self?.pick?(Int32(index)) }
        panel.ignoresMouseEvents = state != .list
        view.label = state == .ending ? label.replacingOccurrences(of: "{}", with: "10") : label
        if state == .ending { ends = Date().addingTimeInterval(10) }
        self.label = label
        self.quiet = quiet
        // 듣는 동안에는 tick 이 갱신하고, 처리 중에는 마지막 값을 둔다.
        if state == .listening || state == .ending { view.language = voiceLanguage.code() == 1 ? "한" : "A" }
        if state == .listening {
            started = Date()
            heard = false
            view.level = 0
        }
        let size = state == .list ? view.listSize : panelSize
        if !panel.isVisible || panel.alphaValue < 1 || panel.frame.size != size {
            place(panel, size: size)
        }
        view.needsDisplay = true
        timer?.invalidate()
        timer = nil
        if state == .notice {
            let current = shown
            DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { [weak self] in
                if self?.shown == current { self?.hide() }
            }
        }
        if state == .notice || state == .list { return }
        let tick = Timer(timeInterval: 1.0 / 30, repeats: true) { [weak self] _ in self?.tick() }
        RunLoop.main.add(tick, forMode: .common) // 메뉴가 열려 있어도 움직인다
        timer = tick
    }

    /// 마우스가 있는 화면의 아래 가운데에, 살짝 올라오며 나타난다.
    private func place(_ panel: NSPanel, size: NSSize) {
        let mouse = NSEvent.mouseLocation
        guard let screen = NSScreen.screens.first(where: { $0.frame.contains(mouse) }) ?? NSScreen.main else { return }
        let area = screen.visibleFrame
        let target = NSRect(x: area.midX - size.width / 2, y: area.minY + 24, width: size.width, height: size.height)
        let still = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        panel.alphaValue = 0
        panel.setFrame(still ? target : target.offsetBy(dx: 0, dy: -8), display: false)
        panel.orderFrontRegardless()
        NSAnimationContext.runAnimationGroup { context in
            context.duration = 0.16
            panel.animator().alphaValue = 1
            panel.animator().setFrame(target, display: true)
        }
    }

    private func tick() {
        if view.state == .listening || view.state == .ending {
            let level = voiceLevel()
            view.language = voiceLanguage.code() == 1 ? "한" : "A" // 말하는 중에 입력 소스를 바꿀 수 있다
            // 시작 효과음이 마이크에 들어간 것은 말소리로 치지 않는다.
            heard = heard || (level > 0.08 && Date().timeIntervalSince(started) > 0.5)
            // 커질 때는 바로, 작아질 때는 천천히
            view.level = max(level, view.level * 0.85)
            if view.state == .ending {
                view.label = label.replacingOccurrences(of: "{}", with: String(max(Int(ends.timeIntervalSinceNow.rounded(.up)), 0)))
            } else {
                view.label = !heard && Date().timeIntervalSince(started) > quietAfter ? quiet : label
            }
        }
        if !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            view.phase += 0.3
        }
        view.needsDisplay = true
    }

    private func hide() {
        timer?.invalidate()
        timer = nil
        guard let panel, panel.isVisible else { return }
        shown += 1
        let current = shown
        NSAnimationContext.runAnimationGroup({ context in
            context.duration = 0.16
            panel.animator().alphaValue = 0
        }, completionHandler: { [weak self] in
            if self?.shown == current { panel.orderOut(nil) }
        })
    }
}

private let indicator = Indicator()

/// 효과음은 직접 만든다. 음마다 부드럽게 시작해 종처럼 잦아든다.
/// notes: (주파수, 시작 시각, 길이)
func toneData(_ notes: [(Double, Double, Double)], volume: Double) -> Data {
    let rate = 44100.0
    let total = notes.map { $0.1 + $0.2 }.max() ?? 0
    var samples = [Double](repeating: 0, count: Int(total * rate))
    for (pitch, start, length) in notes {
        for i in 0..<Int(length * rate) {
            let at = Int(start * rate) + i
            if at >= samples.count { break }
            let t = Double(i) / rate
            let envelope = min(t / 0.012, 1) * exp(-4 * t / length) * min((length - t) / 0.02, 1)
            samples[at] += sin(2 * .pi * pitch * t) * envelope * volume
        }
    }
    var data = Data()
    func put<T: FixedWidthInteger>(_ value: T) { withUnsafeBytes(of: value.littleEndian) { data.append(contentsOf: $0) } }
    let bytes = UInt32(samples.count * 2)
    data.append(contentsOf: Array("RIFF".utf8)); put(36 + bytes); data.append(contentsOf: Array("WAVEfmt ".utf8))
    put(UInt32(16)); put(UInt16(1)); put(UInt16(1)); put(UInt32(rate)); put(UInt32(rate * 2)); put(UInt16(2)); put(UInt16(16))
    data.append(contentsOf: Array("data".utf8)); put(bytes)
    for sample in samples { put(Int16(max(-1, min(1, sample)) * 32767)) }
    return data
}

/// 0 시작(올라가는 두 음), 1 완료(맑은 두 음), 2 시간 임박(띵띵)
private final class Sounds: @unchecked Sendable {
    private lazy var all: [NSSound?] = [
        NSSound(data: toneData([(587.33, 0, 0.22), (880, 0.09, 0.32)], volume: 0.16)),
        NSSound(data: toneData([(1046.5, 0, 0.18), (783.99, 0.08, 0.36)], volume: 0.14)),
        NSSound(data: toneData([(1318.5, 0, 0.22), (1318.5, 0.24, 0.3)], volume: 0.24)),
    ]

    func play(_ kind: Int) {
        guard all.indices.contains(kind), let sound = all[kind] else { return }
        sound.stop()
        sound.play()
    }
}

private let sounds = Sounds()

@_cdecl("st_sound")
public func stSound(_ kind: Int32) {
    DispatchQueue.main.async { sounds.play(Int(kind)) }
}

@_cdecl("st_indicator_picks")
public func stIndicatorPicks(_ callback: @escaping @convention(c) (Int32) -> Void) {
    DispatchQueue.main.async { indicator.pick = callback }
}

/// state: 0 숨김, 1 듣는 중, 2 처리 중, 3 알림, 4 목록, 5 시간 임박(label 의 {} 는 남은 초)
@_cdecl("st_indicator")
public func stIndicator(_ state: Int32, _ theme: UnsafePointer<CChar>, _ label: UnsafePointer<CChar>, _ quiet: UnsafePointer<CChar>) {
    let state = IndicatorState(rawValue: state) ?? .hidden
    let theme = String(cString: theme), label = String(cString: label), quiet = String(cString: quiet)
    DispatchQueue.main.async {
        indicator.apply(state, theme: theme, label: label, quiet: quiet)
    }
}

private var menuBadge: (title: String, badge: String)?
private var menuWatch: NSObjectProtocol?

/// 메뉴가 열릴 때 이름이 title 인 항목의 오른쪽(단축키 자리)에 badge 를 적는다. badge 가 비면 적지 않는다.
/// 메뉴 막대의 메뉴는 누를 때만 붙으므로 미리 찾아 둘 수 없다.
@_cdecl("st_menu_badge")
public func stMenuBadge(_ title: UnsafePointer<CChar>, _ badge: UnsafePointer<CChar>) {
    let wanted = String(cString: title), text = String(cString: badge)
    DispatchQueue.main.async {
        menuBadge = text.isEmpty ? nil : (wanted, text)
        guard menuWatch == nil else { return }
        menuWatch = NotificationCenter.default.addObserver(forName: NSMenu.didBeginTrackingNotification, object: nil, queue: nil) { note in
            guard #available(macOS 14.0, *), let menu = note.object as? NSMenu, let wanted = menuBadge else { return }
            menu.items.first { $0.title == wanted.title }?.badge = NSMenuItemBadge(string: wanted.badge)
        }
    }
}
