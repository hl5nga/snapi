// 문장을 보여주고 녹음한다. 사용: swift record.swift [마이크 이름표]  예) swift record.swift airpods
import AVFoundation

let here = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
let label = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "mac"
let folder = here.appendingPathComponent("recordings/\(label)")
try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)

guard await AVCaptureDevice.requestAccess(for: .audio) else {
    print("마이크 권한이 없습니다. 시스템 설정 > 개인정보 보호 및 보안 > 마이크에서 터미널을 허용하세요.")
    exit(1)
}
print("마이크: \(AVCaptureDevice.default(for: .audio)?.localizedName ?? "?")  ·  저장: recordings/\(label)")
print("문장을 적힌 그대로 읽습니다. '음', '아니' 도 읽어 주세요.\n")

let lines = try String(contentsOf: here.appendingPathComponent("sentences.tsv"), encoding: .utf8).split(separator: "\n")
let format: [String: Any] = [AVFormatIDKey: kAudioFormatLinearPCM, AVSampleRateKey: 16000, AVNumberOfChannelsKey: 1, AVLinearPCMBitDepthKey: 16]

/// 가장 큰 소리(0~1). 말이 담기지 않은 녹음은 0.03 아래다.
func peak(_ url: URL) -> Float {
    guard let file = try? AVAudioFile(forReading: url),
        let buffer = AVAudioPCMBuffer(pcmFormat: file.processingFormat, frameCapacity: AVAudioFrameCount(file.length)),
        (try? file.read(into: buffer)) != nil, let samples = buffer.floatChannelData?[0]
    else { return 0 }
    return (0..<Int(buffer.frameLength)).reduce(0) { max($0, abs(samples[$1])) }
}

for (index, line) in lines.enumerated() {
    let parts = line.split(separator: "\t").map(String.init)
    let url = folder.appendingPathComponent("\(parts[0]).wav")
    if peak(url) >= 0.03 { continue }
    while true {
        print("[\(index + 1)/\(lines.count)] \(parts[2])")
        print("  Enter 녹음 시작 · s 건너뛰기 · q 끝내기 > ", terminator: "")
        let answer = readLine() ?? "q"
        if answer == "q" { exit(0) }
        if answer == "s" { break }
        let recorder = try AVAudioRecorder(url: url, settings: format)
        guard recorder.record() else { print("녹음을 시작하지 못했습니다."); exit(1) }
        print("  ● 녹음 중. 다 읽었으면 Enter > ", terminator: "")
        _ = readLine()
        recorder.stop()
        if peak(url) < 0.03 { print("  ⚠ 소리가 거의 담기지 않았습니다. r 을 눌러 다시 녹음해 주세요.") }
        print("  Enter 다음 · r 다시 녹음 > ", terminator: "")
        if readLine() == "r" { try? FileManager.default.removeItem(at: url); continue }
        break
    }
}
print("\n끝났습니다. 비교: swift compare.swift \(label)")
