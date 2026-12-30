// Apple 내장 번역(Translation)과 글자 인식(Vision). 모두 기기 안에서 처리한다.
// Rust 와는 C 문자열(JSON)로 주고받는다.
import AppKit
import Foundation
import FoundationModels
import NaturalLanguage
import Translation
import Vision

private struct Reply: Encodable {
    var translation = ""
    var original = ""
    var error: String?
    var fix: String? // 화면에서 보여줄 해결 버튼 종류
    var source: String? // 원문 언어 이름
}

/// 화면 언어에 맞는 문구를 고른다.
private struct Words: Sendable {
    let code: String

    func callAsFunction(_ ko: String, _ en: String, _ vi: String) -> String {
        code == "en" ? en : code == "vi" ? vi : ko
    }
}

private struct Failure: Error {
    let message: String
    var fix: String?
}

/// kind: 0 = UTF-8 텍스트, 1 = PNG 이미지. 반환한 문자열은 st_apple_free 로 해제한다.
@_cdecl("st_apple_translate")
public func stAppleTranslate(
    _ kind: Int32, _ data: UnsafePointer<UInt8>, _ length: Int, _ target: UnsafePointer<CChar>,
    _ ui: UnsafePointer<CChar>
) -> UnsafeMutablePointer<CChar>? {
    let input = Data(bytes: data, count: length)
    let targetCode = String(cString: target)
    let words = Words(code: String(cString: ui))
    let done = DispatchSemaphore(value: 0)
    var reply = Reply()
    let task = Task.detached {
        do {
            let original = kind == 0 ? String(decoding: input, as: UTF8.self) : try recognize(input, words)
            reply.original = original
            reply.source = (try? detect(original, words)).flatMap {
                Locale(identifier: words.code).localizedString(forIdentifier: $0.minimalIdentifier)
            }
            reply.translation = try await translate(original, to: targetCode, words)
        } catch let failure as Failure {
            reply.error = failure.message
            reply.fix = failure.fix
        } catch {
            reply.error = words("Apple 번역 실패", "Apple Translation failed", "Apple Translation thất bại")
                + ": \(error.localizedDescription)"
        }
        done.signal()
    }
    if done.wait(timeout: .now() + 60) == .timedOut {
        task.cancel()
        let message = words("Apple 번역이 응답하지 않습니다.", "Apple Translation is not responding.", "Apple Translation không phản hồi.")
        return encode(Reply(error: message))
    }
    return encode(reply)
}

private func encode(_ reply: Reply) -> UnsafeMutablePointer<CChar>? {
    let json = (try? JSONEncoder().encode(reply)) ?? Data()
    return strdup(String(decoding: json, as: UTF8.self))
}

@_cdecl("st_apple_available")
public func stAppleAvailable() -> Bool {
    if #available(macOS 26.0, *) { return true }
    return false
}

/// "en" 처럼 지역이 없는 코드는 기본 지역(en-US)의 언어팩을 뜻한다.
/// 다른 지역(영국 영어 등)만 설치한 경우가 있어, 설치된 변형이 있으면 그것을 쓴다.
@available(macOS 26.0, *)
private func resolve(_ source: Locale.Language, _ target: Locale.Language) async
    -> (source: Locale.Language, target: Locale.Language, status: LanguageAvailability.Status)
{
    let availability = LanguageAvailability()
    let status = await availability.status(from: source, to: target)
    if status == .installed { return (source, target, status) }
    let all = await availability.supportedLanguages
    let variants = { (language: Locale.Language) in
        [language] + all.filter {
            $0.languageCode == language.languageCode
                && (language.languageCode?.identifier != "zh" || $0.script == language.script)
        }.sorted { $0.maximalIdentifier < $1.maximalIdentifier }
    }
    for from in variants(source) {
        for to in variants(target) where await availability.status(from: from, to: to) == .installed {
            return (from, to, .installed)
        }
    }
    return (source, target, status)
}

private final class Box: @unchecked Sendable {
    var value: Int32 = 2
}

/// 0 = 설치됨, 1 = 내려받아야 함, 2 = 지원 안 함. 메인 스레드에서 부르지 않는다.
@_cdecl("st_apple_pack_status")
public func stApplePackStatus(_ source: UnsafePointer<CChar>, _ target: UnsafePointer<CChar>) -> Int32 {
    guard #available(macOS 26.0, *) else { return 2 }
    let from = Locale.Language(identifier: String(cString: source))
    let to = Locale.Language(identifier: String(cString: target))
    let box = Box()
    let done = DispatchSemaphore(value: 0)
    Task.detached {
        switch await resolve(from, to).status {
        case .installed: box.value = 0
        case .supported: box.value = 1
        default: box.value = 2
        }
        done.signal()
    }
    return done.wait(timeout: .now() + 10) == .timedOut ? 2 : box.value
}

/// 이미지의 글자만 읽는다. 답은 original 에 담는다.
@_cdecl("st_apple_recognize")
public func stAppleRecognize(
    _ data: UnsafePointer<UInt8>, _ length: Int, _ ui: UnsafePointer<CChar>
) -> UnsafeMutablePointer<CChar>? {
    let words = Words(code: String(cString: ui))
    var reply = Reply()
    do {
        reply.original = try recognize(Data(bytes: data, count: length), words)
    } catch let failure as Failure {
        reply.error = failure.message
    } catch {
        reply.error = error.localizedDescription
    }
    return encode(reply)
}

/// 모델만 준비하고 끝내는 실행 인자. lib.rs 의 run 이 받는다.
private let prepareFlag = "--prepare-ocr"
private let preparing = NSLock()

/// 시스템이 앱의 캐시를 비우면 켜져 있던 앱은 글자 인식이 계속 실패한다(e5rtError 13).
/// 새 프로세스가 모델을 다시 준비하면 이 프로세스도 다시 읽을 수 있다. 25초쯤 걸린다.
private func prepareModels() {
    guard !CommandLine.arguments.contains(prepareFlag), let app = Bundle.main.executableURL else { return }
    preparing.lock()
    defer { preparing.unlock() }
    let process = Process()
    process.executableURL = app
    process.arguments = [prepareFlag]
    let done = DispatchSemaphore(value: 0)
    process.terminationHandler = { _ in done.signal() }
    guard (try? process.run()) != nil else { return }
    if done.wait(timeout: .now() + 120) == .timedOut { process.terminate() }
}

private func unreadable(_ words: Words) -> Failure {
    Failure(message: words(
        "글자 인식을 준비하지 못했습니다.\nSnapi를 종료하고 다시 실행해 주세요.",
        "Text recognition could not be prepared.\nQuit Snapi and open it again.",
        "Không chuẩn bị được nhận dạng chữ.\nHãy thoát Snapi rồi mở lại."))
}

/// 새로 설치한 앱의 첫 글자 인식은 시스템이 모델을 준비하느라 수십 초 걸린다. 앱을 켤 때 미리 한 번 읽어 둔다.
@_cdecl("st_apple_warm_up")
public func stAppleWarmUp() {
    guard let context = CGContext(
        data: nil, width: 360, height: 80, bitsPerComponent: 8, bytesPerRow: 0,
        space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)
    else { return }
    context.setFillColor(.white)
    context.fill(CGRect(x: 0, y: 0, width: 360, height: 80))
    let text = NSAttributedString(string: "Hello 안녕하세요", attributes: [.font: NSFont.systemFont(ofSize: 32)])
    context.textPosition = CGPoint(x: 20, y: 28)
    CTLineDraw(CTLineCreateWithAttributedString(text), context)
    guard let image = context.makeImage(),
        let png = NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])
    else { return }
    _ = try? recognize(png, Words(code: "en"))
    png.withUnsafeBytes { bytes in
        guard let start = bytes.bindMemory(to: UInt8.self).baseAddress else { return }
        "en".withCString { stAppleFree(stAppleExtract(start, png.count, $0)) }
    }
}

@_cdecl("st_apple_free")
public func stAppleFree(_ pointer: UnsafeMutablePointer<CChar>?) {
    free(pointer)
}

private func translate(_ text: String, to targetCode: String, _ words: Words) async throws -> String {
    guard #available(macOS 26.0, *) else {
        throw Failure(message: words(
            "Apple 번역은 macOS 26 이상에서 쓸 수 있습니다.\n설정에서 번역 방식을 AI 모델로 바꾸세요.",
            "Apple Translation needs macOS 26 or later.\nChoose AI model in Settings.",
            "Apple Translation cần macOS 26 trở lên.\nTrong Cài đặt, đổi Công cụ dịch thành Mô hình AI."), fix: "settings")
    }
    let target = Locale.Language(identifier: targetCode)
    let source = try detect(text, words)
    let sameChinese = source.script == target.script || source.languageCode?.identifier != "zh"
    if source.languageCode == target.languageCode && sameChinese { return text }

    let pair = await resolve(source, target)
    switch pair.status {
    case .installed:
        break
    case .supported:
        let name = { (language: Locale.Language) in
            Locale(identifier: words.code).localizedString(forIdentifier: language.minimalIdentifier)
                ?? language.minimalIdentifier
        }
        let languages = "\(name(source)), \(name(target))"
        throw Failure(message: words(
            "언어팩이 필요합니다: \(languages)\n시스템 설정 > 일반 > 언어 및 지역 > 번역 언어에서 내려받은 뒤 다시 시도하세요.",
            "Languages needed: \(languages)\nDownload them in System Settings > General > Language & Region > Translation Languages, then try again.",
            "Cần gói ngôn ngữ: \(languages)\nTải tại Cài đặt hệ thống > Cài đặt chung > Ngôn ngữ & Vùng > Ngôn ngữ dịch rồi thử lại."), fix: "language")
    default:
        throw Failure(message: words(
            "Apple 번역이 지원하지 않는 언어 조합입니다.\n설정에서 번역 엔진을 AI 모델로 바꾸세요.",
            "Apple Translation does not support this language pair.\nIn Settings, set Translation engine to AI model.",
            "Apple Translation không hỗ trợ cặp ngôn ngữ này.\nTrong Cài đặt, đổi Công cụ dịch thành Mô hình AI."), fix: "settings")
    }

    // 줄 단위로 번역해 문단과 목록 모양을 유지한다.
    var lines = text.components(separatedBy: "\n")
    let requests = lines.enumerated().compactMap { index, line in
        line.trimmingCharacters(in: .whitespaces).isEmpty
            ? nil
            : TranslationSession.Request(sourceText: line, clientIdentifier: String(index))
    }
    let session = TranslationSession(installedSource: pair.source, target: pair.target)
    for response in try await session.translations(from: requests) {
        if let index = response.clientIdentifier.flatMap(Int.init) {
            lines[index] = response.targetText
        }
    }
    return lines.joined(separator: "\n")
}

/// ID, 비밀값, 주소처럼 말이 아닌 글자를 뺀다. 남겨 두면 짧은 영어를 네덜란드어나 폴란드어로 잘못 안다.
private func wordsOnly(_ text: String) -> String {
    let kept = text.split(whereSeparator: \.isWhitespace).filter { token in
        guard token.allSatisfy(\.isASCII) else { return true }
        let core = token.trimmingCharacters(in: .punctuationCharacters)
        if core.contains(where: { !($0.isLetter || $0 == "'" || $0 == "-") }) { return false }
        return !zip(core, core.dropFirst()).contains { $0.isLowercase && $1.isUppercase }
    }.joined(separator: " ")
    return kept.contains(where: \.isLetter) ? kept : text
}

private func dominantLanguage(_ text: String) -> NLLanguage? {
    // 짧은 글은 여러 언어로 보이므로 자주 쓰는 언어에 무게를 둔다. 뚜렷한 문장의 결과는 바뀌지 않는다.
    let common: [NLLanguage] = [.korean, .vietnamese, .japanese, .simplifiedChinese, .traditionalChinese]
    let others: [NLLanguage] = [
        .thai, .indonesian, .french, .german, .spanish, .italian, .portuguese, .russian,
        .arabic, .hindi, .dutch, .polish, .turkish, .ukrainian,
    ]
    var hints: [NLLanguage: Double] = [.english: 0.4]
    common.forEach { hints[$0] = 0.08 }
    others.forEach { hints[$0] = 0.2 / Double(others.count) }
    let recognizer = NLLanguageRecognizer()
    recognizer.languageConstraints = Array(hints.keys)
    recognizer.languageHints = hints
    recognizer.processString(wordsOnly(text))
    return recognizer.dominantLanguage
}

/// 테스트용. 알아낸 언어 코드를 돌려준다.
@_cdecl("st_apple_detect")
public func stAppleDetect(_ text: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>? {
    strdup(dominantLanguage(String(cString: text))?.rawValue ?? "")
}

private func detect(_ text: String, _ words: Words) throws -> Locale.Language {
    guard let language = dominantLanguage(text) else {
        throw Failure(message: words(
            "원문 언어를 알 수 없습니다. 조금 더 긴 문장을 선택하세요.",
            "Could not detect the source language. Select a longer sentence.",
            "Không nhận ra ngôn ngữ nguồn. Hãy chọn câu dài hơn."))
    }
    return Locale.Language(identifier: language.rawValue)
}

/// 이미지에서 글자를 읽는다. 화면 폭 때문에 넘어간 줄은 이어 붙인다.
private func recognize(_ png: Data, _ words: Words) throws -> String {
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .accurate
    request.automaticallyDetectsLanguage = true
    do {
        try VNImageRequestHandler(data: png).perform([request])
    } catch {
        prepareModels()
        do { try VNImageRequestHandler(data: png).perform([request]) } catch { throw unreadable(words) }
    }
    let lines = (request.results ?? []).compactMap { observation in
        observation.topCandidates(1).first.map { (text: $0.string, box: observation.boundingBox) }
    }
    guard !lines.isEmpty else {
        throw Failure(message: words(
            "이미지에서 읽을 수 있는 글자를 찾지 못했습니다.",
            "No readable text found in the image.",
            "Không tìm thấy chữ đọc được trong ảnh."))
    }
    let right = lines.map(\.box.maxX).max() ?? 1
    var text = ""
    var previous: CGRect?
    for line in lines {
        if let last = previous {
            // Vision 좌표는 아래가 0 이다.
            let wrapped = last.minY - line.box.maxY < line.box.height * 0.7
                && last.minY > line.box.minY
                && abs(last.minX - line.box.minX) < line.box.height
                && last.maxX > right * 0.9
                && !"•-·*".contains(line.text.first ?? " ")
            if !wrapped {
                text += "\n"
            } else if !(isUnspaced(text.last) && isUnspaced(line.text.first)) {
                text += " "
            }
        }
        text += line.text
        previous = line.box
    }
    return text
}

/// 띄어쓰기 없이 이어 쓰는 글자 (일본어, 중국어)
private func isUnspaced(_ character: Character?) -> Bool {
    guard let scalar = character?.unicodeScalars.first?.value else { return false }
    return (0x3000...0x30FF).contains(scalar) || (0x4E00...0x9FFF).contains(scalar)
}

// MARK: - 화면 영역의 글자 복사 (표는 칸을 나눠서)

private struct Block: Encodable {
    var text: String?
    var rows: [[String]]?
}

/// 좌표는 0~1, 왼쪽 위가 0
private struct Line: Encodable {
    var text: String
    var left, right, top, bottom: CGFloat
}

private struct Extracted: Encodable {
    var blocks: [Block] = []
    var lines: [Line] = [] // 표를 찾지 못했을 때만. 목록형 화면을 찾는 데 쓴다
    var error: String?
}

private final class Result26: @unchecked Sendable {
    var value = Extracted()
}

private struct Barcode: Encodable {
    var symbology: String
    var value: String
}

/// PNG 안의 QR·바코드를 JSON 배열로 돌려준다. 반환한 문자열은 st_apple_free 로 해제한다.
@_cdecl("st_apple_codes")
public func stAppleCodes(_ data: UnsafePointer<UInt8>, _ length: Int) -> UnsafeMutablePointer<CChar>? {
    let request = VNDetectBarcodesRequest()
    request.symbologies = [.qr, .ean13, .ean8, .code128, .code39, .dataMatrix, .pdf417]
    try? VNImageRequestHandler(data: Data(bytes: data, count: length)).perform([request])
    var found: [Barcode] = []
    // 위에서 아래, 왼쪽에서 오른쪽 순서로. 같은 코드는 한 번만.
    let ordered = (request.results ?? []).sorted {
        ($0.boundingBox.maxY, $1.boundingBox.minX) > ($1.boundingBox.maxY, $0.boundingBox.minX)
    }
    for observation in ordered {
        guard let value = observation.payloadStringValue, !value.isEmpty,
              !found.contains(where: { $0.value == value }) else { continue }
        found.append(Barcode(symbology: observation.symbology.rawValue, value: value))
    }
    let json = (try? JSONEncoder().encode(found)) ?? Data("[]".utf8)
    return strdup(String(decoding: json, as: UTF8.self))
}

/// PNG 에서 글과 표를 읽는 순서대로 돌려준다. 반환한 문자열은 st_apple_free 로 해제한다.
@_cdecl("st_apple_extract")
public func stAppleExtract(_ data: UnsafePointer<UInt8>, _ length: Int, _ ui: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>? {
    let input = Data(bytes: data, count: length)
    let words = Words(code: String(cString: ui))
    let done = DispatchSemaphore(value: 0)
    let result = Result26()
    let task = Task.detached {
        do {
            if #available(macOS 26.0, *) {
                do {
                    (result.value.blocks, result.value.lines) = try await document(input)
                } catch {
                    prepareModels()
                    do {
                        (result.value.blocks, result.value.lines) = try await document(input)
                    } catch { throw unreadable(words) }
                }
            }
            // 이전 macOS 이거나 문서 인식이 아무것도 못 찾으면 일반 글자 인식을 쓴다.
            if result.value.blocks.isEmpty {
                result.value.blocks = [Block(text: try recognize(input, words))]
            }
        } catch let failure as Failure {
            result.value.error = failure.message
        } catch {
            result.value.error = words("글자 인식 실패", "Text recognition failed", "Không nhận dạng được chữ")
                + ": \(error.localizedDescription)"
        }
        done.signal()
    }
    // 처음 한 번은 인식 모델 준비에 1분 가까이 걸릴 수 있다.
    if done.wait(timeout: .now() + 180) == .timedOut {
        task.cancel()
        result.value = Extracted(error: words("글자 인식이 응답하지 않습니다.", "Text recognition is not responding.", "Nhận dạng chữ không phản hồi."))
    }
    let json = (try? JSONEncoder().encode(result.value)) ?? Data()
    return strdup(String(decoding: json, as: UTF8.self))
}

@available(macOS 26.0, *)
private func document(_ png: Data) async throws -> ([Block], [Line]) {
    var request = RecognizeDocumentsRequest()
    request.textRecognitionOptions.automaticallyDetectLanguage = true
    var found: [(top: CGFloat, block: Block)] = []
    var lines: [Line] = []
    for observation in try await request.perform(on: png) {
        let document = observation.document
        var areas: [CGRect] = []
        for table in document.tables {
            let area = table.boundingRegion.boundingBox.cgRect
            areas.append(area)
            found.append((area.maxY, Block(rows: grid(table, png))))
        }
        lines += document.text.lines.map {
            let box = $0.boundingBox.cgRect
            return Line(text: $0.transcript, left: box.minX, right: box.maxX, top: 1 - box.maxY, bottom: 1 - box.minY)
        }
        // 표 안의 글은 표에 이미 들어 있다.
        for paragraph in document.paragraphs {
            let box = paragraph.boundingRegion.boundingBox.cgRect
            if areas.contains(where: { $0.contains(CGPoint(x: box.midX, y: box.midY)) }) { continue }
            found.append((box.maxY, Block(text: paragraph.transcript)))
        }
    }
    // Vision 좌표는 아래가 0 이므로 위에서부터 늘어놓는다.
    let blocks = found.sorted { $0.top > $1.top }.map(\.block)
    return (blocks, blocks.contains { $0.rows != nil } ? [] : lines)
}

@available(macOS 26.0, *)
private func grid(_ table: DocumentObservation.Container.Table, _ png: Data) -> [[String]] {
    let cells = table.rows.flatMap { $0 }
    let height = (cells.map(\.rowRange.upperBound).max() ?? -1) + 1
    let width = (cells.map(\.columnRange.upperBound).max() ?? -1) + 1
    var rows = Array(repeating: Array(repeating: "", count: width), count: height)
    var covered = Array(repeating: Array(repeating: false, count: width), count: height)
    var rowSpan: [Int: (CGFloat, CGFloat)] = [:]
    var columnSpan: [Int: (CGFloat, CGFloat)] = [:]
    for cell in cells {
        let text = cell.content.text.transcript
        rows[cell.rowRange.lowerBound][cell.columnRange.lowerBound] = text
        if text.isEmpty { continue }
        for r in cell.rowRange { for c in cell.columnRange { covered[r][c] = true } }
        let box = cell.content.text.boundingRegion.boundingBox.cgRect
        if cell.rowRange.count == 1 {
            let old = rowSpan[cell.rowRange.lowerBound] ?? (box.minY, box.maxY)
            rowSpan[cell.rowRange.lowerBound] = (min(old.0, box.minY), max(old.1, box.maxY))
        }
        if cell.columnRange.count == 1 {
            let old = columnSpan[cell.columnRange.lowerBound] ?? (box.minX, box.maxX)
            columnSpan[cell.columnRange.lowerBound] = (min(old.0, box.minX), max(old.1, box.maxX))
        }
    }
    // 한 글자짜리 숫자는 빠지는 일이 있어, 빈 칸은 그 자리만 잘라 다시 읽는다.
    dropLogos(cells, &rows)
    guard let image = NSBitmapImageRep(data: png)?.cgImage else { return rows }
    for r in 0..<height {
        for c in 0..<width where rows[r][c].isEmpty && !covered[r][c] {
            guard let y = rowSpan[r], let x = columnSpan[c] else { continue }
            let area = CGRect(
                x: x.0 * CGFloat(image.width), y: (1 - y.1) * CGFloat(image.height),
                width: (x.1 - x.0) * CGFloat(image.width), height: (y.1 - y.0) * CGFloat(image.height)
            ).insetBy(dx: -6, dy: -6)
            if let crop = image.cropping(to: area) { rows[r][c] = readCell(crop) }
        }
    }
    return rows
}

/// 목록의 이름 왼쪽에 있는 로고 속 작은 글자를 뺀다. 여러 행에서 같은 자리에 되풀이될 때만 로고로 본다.
@available(macOS 26.0, *)
private func dropLogos(_ cells: [DocumentObservation.Container.Table.Cell], _ rows: inout [[String]]) {
    for column in Set(cells.map(\.columnRange.lowerBound)) {
        var logoRight: CGFloat = 0
        var nameLeft: CGFloat = 1
        var kept: [(row: Int, text: String)] = []
        for cell in cells where cell.columnRange.lowerBound == column {
            let lines = cell.content.text.lines.map { (text: $0.transcript, box: $0.boundingBox.cgRect) }
            guard let name = lines.max(by: { $0.box.height < $1.box.height }) else { continue }
            let logos = lines.filter {
                $0.box.maxX < name.box.minX && $0.box.height < name.box.height * 0.75
                    && name.box.minY < $0.box.midY && $0.box.midY < name.box.maxY
            }
            nameLeft = min(nameLeft, name.box.minX)
            if logos.isEmpty { continue }
            logoRight = max(logoRight, logos.map(\.box.maxX).max() ?? 0)
            let rest = lines.filter { line in !logos.contains { $0.box == line.box } }
            kept.append((cell.rowRange.lowerBound, rest.map(\.text).joined(separator: "\n")))
        }
        guard kept.count >= 3, logoRight < nameLeft else { continue }
        for item in kept { rows[item.row][column] = item.text }
    }
}

/// 작은 조각은 흰 여백을 두고 키워야 글자 하나도 읽힌다.
private func readCell(_ image: CGImage) -> String {
    let scale = 3
    let size = (w: image.width * scale + 120, h: image.height * scale + 120)
    guard let context = CGContext(
        data: nil, width: size.w, height: size.h, bitsPerComponent: 8, bytesPerRow: 0,
        space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
    else { return "" }
    // 바탕색은 조각의 가장자리 색을 그대로 늘린 것으로 맞춘다.
    if let corner = image.cropping(to: CGRect(x: 0, y: 0, width: 1, height: 1)) {
        context.draw(corner, in: CGRect(x: 0, y: 0, width: size.w, height: size.h))
    }
    context.interpolationQuality = .high
    context.draw(image, in: CGRect(x: 60, y: 60, width: image.width * scale, height: image.height * scale))
    guard let padded = context.makeImage() else { return "" }
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .accurate
    request.usesLanguageCorrection = false
    try? VNImageRequestHandler(cgImage: padded).perform([request])
    return (request.results ?? []).compactMap { $0.topCandidates(1).first?.string }.joined(separator: " ")
}

// MARK: - 기기 내 모델 (Apple Intelligence)

/// 0 = 쓸 수 있음, 1 = Apple Intelligence 꺼짐, 2 = 모델 준비 중, 3 = 지원 안 함
@_cdecl("st_apple_model_status")
public func stAppleModelStatus() -> Int32 {
    guard #available(macOS 26.0, *) else { return 3 }
    switch SystemLanguageModel.default.availability {
    case .available: return 0
    case .unavailable(.appleIntelligenceNotEnabled): return 1
    case .unavailable(.modelNotReady): return 2
    default: return 3
    }
}

private final class ReplyBox: @unchecked Sendable {
    var value = Reply()
}

/// 글(prompt)을 지시(instructions)대로 다룬다. structured 면 할 일 목록 JSON 으로 답한다.
@_cdecl("st_apple_respond")
public func stAppleRespond(
    _ instructions: UnsafePointer<CChar>, _ prompt: UnsafePointer<UInt8>, _ length: Int, _ structured: Bool,
    _ ui: UnsafePointer<CChar>
) -> UnsafeMutablePointer<CChar>? {
    let words = Words(code: String(cString: ui))
    guard #available(macOS 26.0, *) else { return encode(Reply(error: "macOS 26")) }
    let system = String(cString: instructions)
    let text = String(decoding: Data(bytes: prompt, count: length), as: UTF8.self)
    let done = DispatchSemaphore(value: 0)
    let box = ReplyBox()
    let task = Task.detached {
        do {
            // 화면 글을 정리하는 일이라, 글에 거친 표현이 있어도 다루게 한다.
            let model = SystemLanguageModel(guardrails: .permissiveContentTransformations)
            let session = LanguageModelSession(model: model, instructions: system)
            let options = GenerationOptions(sampling: .greedy)
            if structured {
                box.value.translation = try await session.respond(to: text, schema: todoSchema(), options: options).content.jsonString
            } else {
                box.value.translation = try await session.respond(to: text, options: options).content
            }
        } catch {
            box.value.error = words(
                "기기 내 모델이 이 글을 처리하지 못했습니다. 다른 AI 를 고르거나 더 짧은 글로 시도하세요.",
                "The on-device model couldn’t handle this text. Choose another AI or try a shorter text.",
                "Mô hình trên máy không xử lý được văn bản này. Hãy chọn AI khác hoặc thử văn bản ngắn hơn.")
        }
        done.signal()
    }
    if done.wait(timeout: .now() + 90) == .timedOut {
        task.cancel()
        return encode(Reply(error: words("기기 내 모델이 응답하지 않습니다.", "The on-device model is not responding.", "Mô hình trên máy không phản hồi.")))
    }
    return encode(box.value)
}

@available(macOS 26.0, *)
private func todoSchema() throws -> GenerationSchema {
    let text = DynamicGenerationSchema(type: String.self)
    let item = DynamicGenerationSchema(name: "Item", properties: [
        .init(name: "task", description: "What to do, in one line", schema: text),
        .init(name: "when", description: "The due wording copied from the material", schema: text, isOptional: true),
        .init(name: "due", description: "YYYY-MM-DD or YYYY-MM-DDTHH:MM", schema: text, isOptional: true),
        .init(name: "owner", description: "The responsible person, copied from the material", schema: text, isOptional: true),
        .init(name: "quote", description: "The sentence copied from the material", schema: text, isOptional: true),
    ])
    let list = DynamicGenerationSchema(name: "List", properties: [
        .init(name: "tasks", schema: DynamicGenerationSchema(arrayOf: item))
    ])
    return try GenerationSchema(root: list, dependencies: [])
}

/// 할 일 형식이 이 macOS 에서 유효한지 (테스트용)
@_cdecl("st_apple_schema_ok")
public func stAppleSchemaOk() -> Bool {
    guard #available(macOS 26.0, *) else { return true }
    return (try? todoSchema()) != nil
}

/// 번역 한 낱말에서 영어 낱말 하나만 남긴다. 관사는 떼고, 맞춤법 검사기에 없는 말("majihae")은 버린다.
private func englishWord(_ translated: String, language: String) -> String {
    var word = translated.trimmingCharacters(in: CharacterSet(charactersIn: " .!?,"))
    for article in ["A ", "An ", "The "] where word.hasPrefix(article) { word = String(word.dropFirst(article.count)) }
    guard !word.isEmpty, word.allSatisfy({ $0.isASCII && ($0.isLetter || $0 == "-") }) else { return "" }
    let real = { (w: String) in
        NSSpellChecker.shared.checkSpelling(
            of: w, startingAt: 0, language: language, wrap: false, inSpellDocumentWithTag: 0, wordCount: nil
        ).location == NSNotFound
    }
    // "Sprint"는 "sprint"로, "GitHub"처럼 대문자가 섞였거나 고유 이름이면 그대로 둔다.
    let lower = word.lowercased()
    if word.dropFirst() == lower.dropFirst() && real(lower) { return lower }
    return real(word) ? word : ""
}

private final class EnglishBox: @unchecked Sendable {
    var value: [String]?
}

/// 한글 낱말 목록(JSON)을 영어 낱말 목록으로 바꾼다. 언어팩이 없거나 늦으면 NULL.
@_cdecl("st_apple_english")
public func stAppleEnglish(_ json: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>? {
    guard #available(macOS 26.0, *),
        let words = try? JSONDecoder().decode([String].self, from: Data(String(cString: json).utf8))
    else { return nil }
    let done = DispatchSemaphore(value: 0)
    let box = EnglishBox()
    let task = Task.detached {
        defer { done.signal() }
        let pair = await resolve(Locale.Language(identifier: "ko"), Locale.Language(identifier: "en"))
        guard pair.status == .installed else { return }
        let requests = words.enumerated().map { TranslationSession.Request(sourceText: $1, clientIdentifier: String($0)) }
        let session = TranslationSession(installedSource: pair.source, target: pair.target)
        guard let responses = try? await session.translations(from: requests) else { return }
        var english = [String](repeating: "", count: words.count)
        for response in responses {
            if let index = response.clientIdentifier.flatMap(Int.init), english.indices.contains(index) {
                english[index] = englishWord(response.targetText, language: "en")
            }
        }
        box.value = english
    }
    if done.wait(timeout: .now() + 5) == .timedOut {
        task.cancel()
        return nil
    }
    guard let english = box.value, let data = try? JSONEncoder().encode(english) else { return nil }
    return strdup(String(decoding: data, as: UTF8.self))
}
