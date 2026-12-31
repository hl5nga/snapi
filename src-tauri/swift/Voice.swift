// 음성 입력: 마이크를 임시 파일에 녹음하고, Apple 음성 인식(macOS 26+)으로 받아 적는다.
// 모두 기기 안에서 처리하며 녹음 파일은 읽은 즉시 지운다. Rust 와는 C 문자열(JSON)로 주고받는다.
import AppKit
import AVFoundation
import Foundation
import Speech

/// 잊고 켜 둔 녹음이 끝없이 이어지지 않게 한다. 2분에 voice.rs 가 끝내며, 이 값은 그보다 조금 길다.
private let longestSeconds: TimeInterval = 122

private struct VoiceReply: Encodable {
    var text = ""
    var error: String?
    var fix: String?
}

private func encode(_ reply: VoiceReply) -> UnsafeMutablePointer<CChar>? {
    let json = (try? JSONEncoder().encode(reply)) ?? Data()
    return strdup(String(decoding: json, as: UTF8.self))
}

private func say(_ ui: String, _ ko: String, _ en: String, _ vi: String) -> String {
    ui == "en" ? en : ui == "vi" ? vi : ko
}

private final class Recording: @unchecked Sendable {
    private let lock = NSLock()
    private var recorder: AVAudioRecorder?

    func set(_ new: AVAudioRecorder?) {
        lock.lock()
        defer { lock.unlock() }
        recorder = new
    }

    /// 지금 들리는 크기(0...1). 화면 표시에만 쓴다.
    func level() -> CGFloat {
        lock.lock()
        defer { lock.unlock() }
        guard let current = recorder, current.isRecording else { return 0 }
        current.updateMeters()
        // 내장 마이크의 평소 말소리가 -35dB 안팎, 조용한 방이 -52dB 아래다.
        return CGFloat(min(max((current.averagePower(forChannel: 0) + 52) / 28, 0), 1))
    }

    /// 녹음을 멈추고 파일 위치를 돌려준다.
    func finish() -> URL? {
        lock.lock()
        defer { lock.unlock() }
        guard let current = recorder else { return nil }
        current.stop()
        recorder = nil
        return current.url
    }
}

private let recording = Recording()

/// 마지막으로 받아 적은 녹음의 길이(초)와 가장 큰 소리(0...1). 받아 적기와 같은 스레드에서 읽는다.
private final class Last: @unchecked Sendable {
    var seconds = 0.0
    var peak = 0.0
}

private let last = Last()

private func measure(_ url: URL) {
    last.seconds = 0
    last.peak = 0
    guard let file = try? AVAudioFile(forReading: url), file.length > 0,
          let buffer = AVAudioPCMBuffer(pcmFormat: file.processingFormat, frameCapacity: AVAudioFrameCount(file.length)),
          (try? file.read(into: buffer)) != nil, let samples = buffer.floatChannelData?[0] else { return }
    last.seconds = Double(file.length) / file.processingFormat.sampleRate
    last.peak = Double((0..<Int(buffer.frameLength)).reduce(Float(0)) { max($0, abs(samples[$1])) })
}

@_cdecl("st_voice_seconds")
public func stVoiceSeconds() -> Double { last.seconds }

@_cdecl("st_voice_peak")
public func stVoicePeak() -> Double { last.peak }

func voiceLevel() -> CGFloat {
    recording.level()
}

private final class Box: @unchecked Sendable {
    var reply = VoiceReply()
}

/// 녹음이 시작된 뒤에 돌아온다. 메인 스레드에서 불러도 기다리는 일이 없다.
@_cdecl("st_voice_start")
public func stVoiceStart(_ ui: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>? {
    let ui = String(cString: ui)
    guard #available(macOS 26.0, *) else {
        return encode(VoiceReply(error: say(ui, "음성 입력은 macOS 26 이상에서 쓸 수 있습니다.",
            "Voice input needs macOS 26 or later.", "Nhập bằng giọng nói cần macOS 26 trở lên.")))
    }
    switch AVCaptureDevice.authorizationStatus(for: .audio) {
    case .authorized:
        break
    case .notDetermined:
        AVCaptureDevice.requestAccess(for: .audio) { _ in }
        return encode(VoiceReply(error: say(ui, "마이크 사용을 허용한 뒤 단축키를 다시 누르세요.",
            "Allow microphone access, then press the shortcut again.", "Cho phép dùng micrô rồi nhấn lại phím tắt.")))
    default:
        return encode(VoiceReply(error: say(ui,
            "마이크를 쓸 수 없습니다.\n개인정보 보호 및 보안 > 마이크에서 Snapi를 허용하세요.",
            "Can’t use the microphone.\nAllow Snapi in Privacy & Security > Microphone.",
            "Không dùng được micrô.\nHãy cho phép Snapi trong Quyền riêng tư & Bảo mật > Micrô."), fix: "microphone"))
    }
    let url = URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("snapi-voice-\(getpid()).wav")
    let format: [String: Any] = [AVFormatIDKey: kAudioFormatLinearPCM, AVSampleRateKey: 16000,
        AVNumberOfChannelsKey: 1, AVLinearPCMBitDepthKey: 16]
    guard let recorder = try? AVAudioRecorder(url: url, settings: format), recorder.record(forDuration: longestSeconds) else {
        return encode(VoiceReply(error: say(ui, "녹음을 시작하지 못했습니다. 마이크를 확인하세요.",
            "Couldn’t start recording. Check the microphone.", "Không bắt đầu ghi âm được. Hãy kiểm tra micrô.")))
    }
    recorder.isMeteringEnabled = true // 화면 표시의 음량
    recording.set(recorder)
    return encode(VoiceReply())
}

@_cdecl("st_voice_cancel")
public func stVoiceCancel() {
    if let url = recording.finish() { try? FileManager.default.removeItem(at: url) }
}

/// 녹음을 끝내고 받아 적는다. 메인 스레드에서 부르지 않는다.
@_cdecl("st_voice_stop")
public func stVoiceStop(_ language: UnsafePointer<CChar>, _ ui: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>? {
    let identifier = String(cString: language)
    let ui = String(cString: ui)
    guard #available(macOS 26.0, *), let url = recording.finish() else { return encode(VoiceReply()) }
    measure(url)
    let box = Box()
    let done = DispatchSemaphore(value: 0)
    let task = Task.detached {
        defer {
            try? FileManager.default.removeItem(at: url)
            done.signal()
        }
        do {
            box.reply.text = try await transcribe(url, Locale(identifier: identifier))
        } catch {
            box.reply.error = say(ui, "말을 글자로 바꾸지 못했습니다", "Couldn’t transcribe the speech", "Không chuyển được giọng nói thành chữ")
                + ": \(error.localizedDescription)"
        }
    }
    if done.wait(timeout: .now() + 60) == .timedOut {
        task.cancel()
        return encode(VoiceReply(error: say(ui, "음성 인식이 응답하지 않습니다.",
            "Speech recognition is not responding.", "Nhận dạng giọng nói không phản hồi.")))
    }
    return encode(box.reply)
}

@available(macOS 26.0, *)
private func transcribe(_ url: URL, _ locale: Locale) async throws -> String {
    // 누르자마자 끝낸 빈 녹음은 말이 없는 것과 같다.
    if let file = try? AVAudioFile(forReading: url), file.length == 0 { return "" }
    let module = SpeechTranscriber(locale: locale, preset: .transcription)
    try await AssetInventory.assetInstallationRequest(supporting: [module])?.downloadAndInstall()
    let analyzer = SpeechAnalyzer(modules: [module])
    async let text = module.results.reduce(into: "") { $0 += String($1.text.characters) }
    if let last = try await analyzer.analyzeSequence(from: AVAudioFile(forReading: url)) {
        try await analyzer.finalizeAndFinish(through: last)
    } else {
        await analyzer.cancelAndFinishNow()
    }
    return try await text.trimmingCharacters(in: .whitespacesAndNewlines)
}

// MARK: - Fn(지구본) 키

/// Fn 은 단축키 등록 방식으로는 잡을 수 없어 키 상태를 지켜본다(손쉬운 사용 권한).
/// 0: Fn 을 눌렀다, 1: 뗐다, 2: 누른 채 다른 키를 눌렀다(Fn+방향키 같은 조합).
private let fnKey: UInt16 = 63
private let globeKey: UInt16 = 179
private let translateKey: UInt16 = 17 // T: Fn 을 누른 채 눌러도 녹음을 버리지 않는다
private var fnDown = false
private var fnWatching = false

@_cdecl("st_fn_watch")
public func stFnWatch(_ callback: @escaping @convention(c) (Int32) -> Void) {
    DispatchQueue.main.async {
        guard !fnWatching else { return }
        fnWatching = true
        let handle: (NSEvent) -> Void = { event in
            let others = !event.modifierFlags.intersection([.command, .option, .control, .shift]).isEmpty
            if event.type == .flagsChanged && event.keyCode == fnKey {
                let pressed = event.modifierFlags.contains(.function)
                if pressed && !fnDown && !others {
                    fnDown = true
                    callback(0)
                } else if !pressed && fnDown {
                    fnDown = false
                    callback(1)
                }
            } else if fnDown && (event.type == .keyDown ? event.keyCode != globeKey && event.keyCode != translateKey : others) {
                callback(2)
            }
        }
        _ = NSEvent.addGlobalMonitorForEvents(matching: [.flagsChanged, .keyDown], handler: handle)
        _ = NSEvent.addLocalMonitorForEvents(matching: [.flagsChanged, .keyDown]) { event in
            handle(event)
            return event
        }
    }
}

// MARK: - 발음 연습의 듣기

// 화면(webview)의 음성 기능은 내려받은 고급·프리미엄 음성을 보여주지 않아 AVSpeechSynthesizer 를 쓴다.
private final class Speaker: @unchecked Sendable {
    let synthesizer = AVSpeechSynthesizer() // 메인 스레드에서만 다룬다
}

private let speaker = Speaker()

private struct SpeechVoice: Encodable {
    let id: String
    let name: String
    let language: String
    let quality: Int // 1 기본, 2 고급, 3 프리미엄
}

/// language("ko", "en")의 음성 목록(JSON). 효과음 같은 음성과 기계음은 뺀다.
@_cdecl("st_tts_voices")
public func stTtsVoices(_ language: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>? {
    let prefix = String(cString: language) + "-"
    let voices = AVSpeechSynthesisVoice.speechVoices()
        .filter { $0.language.hasPrefix(prefix) && !$0.identifier.contains("eloquence") && !$0.identifier.contains("speech.synthesis") }
        .map { SpeechVoice(id: $0.identifier, name: $0.name, language: $0.language, quality: $0.quality.rawValue) }
    let json = (try? JSONEncoder().encode(voices)) ?? Data("[]".utf8)
    return strdup(String(decoding: json, as: UTF8.self))
}

/// rate 는 보통을 1 로 본다.
@_cdecl("st_tts_speak")
public func stTtsSpeak(_ text: UnsafePointer<CChar>, _ voice: UnsafePointer<CChar>, _ rate: Float) {
    let text = String(cString: text), voice = String(cString: voice)
    DispatchQueue.main.async {
        speaker.synthesizer.stopSpeaking(at: .immediate)
        let utterance = AVSpeechUtterance(string: text)
        utterance.voice = AVSpeechSynthesisVoice(identifier: voice)
        // 기본값(0.5) 근처에서는 값이 조금만 달라도 빠르기가 크게 달라진다.
        let speed = AVSpeechUtteranceDefaultSpeechRate * (rate < 1 ? 0.5 + rate / 2 : 1 + (rate - 1) / 2)
        utterance.rate = min(max(speed, AVSpeechUtteranceMinimumSpeechRate), AVSpeechUtteranceMaximumSpeechRate)
        speaker.synthesizer.speak(utterance)
    }
}

@_cdecl("st_tts_stop")
public func stTtsStop() {
    DispatchQueue.main.async { speaker.synthesizer.stopSpeaking(at: .immediate) }
}
