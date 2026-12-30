// 녹음을 Apple 의 두 인식기로 받아 적고 틀린 글자 비율을 비교한다. 사용: swift compare.swift [마이크 이름표 또는 폴더]
import AVFoundation
import Speech

let here = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
let label = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "mac"
let folder = label.hasPrefix("/") ? URL(fileURLWithPath: label) : here.appendingPathComponent("recordings/\(label)")
let locales = ["ko": "ko-KR", "mix": "ko-KR", "en": "en-US"]
let hintWords = ["Snapi", "sprint", "login", "bug", "fix", "Slack", "API key", "keychain", "GitHub", "pull request",
    "release", "dashboard", "Zalo", "invoice", "PDF", "MacBook", "screenshot", "김민수", "하노이"]

/// 비교 전에 문장부호, 띄어쓰기, 군말을 없앤다. 인식기가 군말을 빼도 틀린 것으로 세지 않는다.
func normal(_ text: String) -> [Character] {
    let fillers: Set<String> = ["음", "어", "그", "um", "uh"]
    let words = text.precomposedStringWithCanonicalMapping.lowercased()
        .split { !$0.isLetter && !$0.isNumber }.map(String.init)
    return Array(words.filter { !fillers.contains($0) }.joined())
}

/// 고쳐야 하는 글자 수
func distance(_ a: [Character], _ b: [Character]) -> Int {
    var row = Array(0...b.count)
    for (i, x) in a.enumerated() {
        var diagonal = row[0]
        row[0] = i + 1
        for (j, y) in b.enumerated() {
            let next = min(row[j + 1] + 1, row[j] + 1, diagonal + (x == y ? 0 : 1))
            diagonal = row[j + 1]
            row[j + 1] = next
        }
    }
    return row[b.count]
}

func context(_ hints: Bool) -> AnalysisContext {
    let context = AnalysisContext()
    if hints { context.contextualStrings[.general] = hintWords }
    return context
}

func feed(_ analyzer: SpeechAnalyzer, _ url: URL) async throws {
    if let last = try await analyzer.analyzeSequence(from: AVAudioFile(forReading: url)) {
        try await analyzer.finalizeAndFinish(through: last)
    } else {
        await analyzer.cancelAndFinishNow()
    }
}

func speech(_ url: URL, _ locale: Locale, _ hints: Bool) async throws -> String {
    let module = SpeechTranscriber(locale: locale, preset: .transcription)
    try await AssetInventory.assetInstallationRequest(supporting: [module])?.downloadAndInstall()
    let analyzer = SpeechAnalyzer(modules: [module])
    try await analyzer.setContext(context(hints))
    async let text = module.results.reduce(into: "") { $0 += String($1.text.characters) }
    try await feed(analyzer, url)
    return try await text
}

func dictation(_ url: URL, _ locale: Locale, _ hints: Bool) async throws -> String {
    let module = DictationTranscriber(locale: locale, preset: .longDictation)
    try await AssetInventory.assetInstallationRequest(supporting: [module])?.downloadAndInstall()
    let analyzer = SpeechAnalyzer(modules: [module])
    try await analyzer.setContext(context(hints))
    async let text = module.results.reduce(into: "") { $0 += String($1.text.characters) }
    try await feed(analyzer, url)
    return try await text
}

let engines: [(name: String, hints: Bool, run: (URL, Locale, Bool) async throws -> String)] = [
    ("Speech", false, speech), ("Speech+용어", true, speech),
    ("Dictation", false, dictation), ("Dictation+용어", true, dictation),
]
let supported = Set(await SpeechTranscriber.supportedLocales.map { $0.identifier(.bcp47) })

struct Score { var wrong = 0, total = 0, seconds = 0.0, count = 0, failed = 0 }
var scores: [String: Score] = [:]
var details = ""

let lines = try String(contentsOf: here.appendingPathComponent("sentences.tsv"), encoding: .utf8).split(separator: "\n")
for line in lines {
    let parts = line.split(separator: "\t").map(String.init)
    let (id, group, wanted) = (parts[0], parts[1], parts[2])
    let url = folder.appendingPathComponent("\(id).wav")
    guard FileManager.default.fileExists(atPath: url.path) else { continue }
    print("\(id) ", terminator: ""); fflush(stdout)
    details += "\n### \(id) \(wanted)\n"
    let locale = Locale(identifier: locales[group]!)
    for engine in engines {
        if engine.name.hasPrefix("Speech") && !supported.contains(locales[group]!) { continue }
        let start = Date()
        do {
            let heard = try await engine.run(url, locale, engine.hints)
            let seconds = -start.timeIntervalSinceNow
            let reference = normal(wanted)
            let wrong = distance(reference, normal(heard))
            var score = scores["\(engine.name)|\(group)", default: Score()]
            score.wrong += wrong; score.total += reference.count; score.seconds += seconds; score.count += 1
            scores["\(engine.name)|\(group)"] = score
            details += "- \(engine.name) (\(wrong)자, \(String(format: "%.1f", seconds))초): \(heard)\n"
        } catch {
            details += "- \(engine.name): 실패 \(error.localizedDescription)\n"
            scores["\(engine.name)|\(group)", default: Score()].failed += 1
        }
    }
}

var report = "# 인식 비교: \(folder.lastPathComponent)\n\n틀린 글자 비율(낮을수록 좋음)과 문장당 처리 시간.\n영어를 한글로 적거나(API → 에이피아이) 금액을 다르게 적은 것도 틀린 것으로 세므로, 문장별 결과를 함께 봅니다.\n\n"
report += "| 엔진 | 한국어 | 한·영 혼용 | 영어 |\n|---|---|---|---|\n"
for engine in engines {
    let cells = ["ko", "mix", "en"].map { group -> String in
        guard let s = scores["\(engine.name)|\(group)"], s.total > 0 else { return "–" }
        let text = String(format: "%.1f%% · %.1f초", Double(s.wrong) / Double(s.total) * 100, s.seconds / Double(s.count))
        return s.failed > 0 ? "\(text) · 실패 \(s.failed)" : text
    }
    report += "| \(engine.name) | \(cells.joined(separator: " | ")) |\n"
}
let out = here.appendingPathComponent("results-\(folder.lastPathComponent).md")
try (report + details).write(to: out, atomically: true, encoding: .utf8)
print("\n\n\(report)\n문장별 결과: \(out.path)")
