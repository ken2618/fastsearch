import FastSearch
import Foundation
import Testing

private struct CaseError: Error, CustomStringConvertible {
    let description: String
}

private let casesDirectory = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()
    .deletingLastPathComponent()
    .deletingLastPathComponent()
    .deletingLastPathComponent()
    .appendingPathComponent("tests/cases")

private func load(_ name: String) throws -> [String: Any] {
    let data = try Data(contentsOf: casesDirectory.appendingPathComponent(name))
    guard let object = try JSONSerialization.jsonObject(with: data) as? [String: Any],
          object["format"] as? Int == 1
    else {
        throw CaseError(description: "\(name) has an unknown format")
    }
    return object
}

private func list(_ value: Any?) -> [[String: Any]] {
    value as? [[String: Any]] ?? []
}

private func number(_ value: Any?) -> UInt32? {
    (value as? NSNumber).map { UInt32(truncating: $0) }
}

private func config(_ value: [String: Any]) -> Config {
    let fields = list(value["fields"]).map { field in
        Field(name: field["name"] as? String ?? "", weight: (field["weight"] as? NSNumber)?.doubleValue ?? 0)
    }
    let typoTolerance: TypoTolerance? = switch value["typo_tolerance"] as? String {
    case "off": .off
    case "standard": .standard
    default: nil
    }
    return Config(fields: fields, typoTolerance: typoTolerance)
}

private func document(_ value: Any?) -> Document {
    let value = value as? [String: Any] ?? [:]
    return Document(
        id: value["id"] as? String ?? "",
        version: value["version"] as? String ?? "",
        fields: value["fields"] as? [String: String] ?? [:]
    )
}

private func stored(_ value: Any?) -> [StoredBlob] {
    list(value).map { blob in
        let bytes = (blob["bytes"] as? [NSNumber] ?? []).map { UInt8(truncating: $0) }
        return StoredBlob(name: blob["name"] as? String ?? "", bytes: Data(bytes))
    }
}

private func code(_ error: FastSearchError) -> String {
    switch error {
    case .InvalidConfig: "invalid_config"
    case .InvalidDocument: "invalid_document"
    case .NotAvailable: "not_available"
    }
}

private func outcome(_ body: () throws -> Void) -> String {
    do {
        try body()
        return "ok"
    } catch let error as FastSearchError {
        return code(error)
    } catch {
        return "unexpected \(error)"
    }
}

private func expected(_ value: Any?) -> String {
    (value as? [String: Any])?["error"] as? String ?? "ok"
}

private func call(_ engine: Engine, _ step: [String: Any]) throws -> String {
    let query = step["query"] as? String ?? ""
    let options = step["options"] as? [String: Any]
    switch step["method"] as? String {
    case "put":
        return outcome { try engine.put(document: document(step["document"])) }
    case "delete":
        return outcome { try engine.delete(id: step["id"] as? String ?? "") }
    case "batch":
        let operations: [BatchOperation] = list(step["operations"]).map { operation in
            if let put = operation["put"] {
                return .put(document: document(put))
            }
            return .delete(id: operation["delete"] as? String ?? "")
        }
        return outcome { try engine.batch(operations: operations) }
    case "clear":
        return outcome { try engine.clear() }
    case "commit":
        return outcome { _ = try engine.commit() }
    case "search":
        let searchOptions = options.map { SearchOptions(limit: number($0["limit"]), offset: number($0["offset"])) }
        return outcome { _ = try engine.search(query: query, options: searchOptions) }
    case "highlight":
        let highlightOptions = options.map { HighlightOptions(snippetLength: number($0["snippet_length"])) }
        let fields = step["fields"] as? [String: String] ?? [:]
        return outcome { _ = try engine.highlight(query: query, fields: fields, options: highlightOptions) }
    case "versions":
        return outcome { _ = try engine.versions() }
    case let method:
        throw CaseError(description: "unknown method \(method ?? "nil")")
    }
}

@Test func interfaceVersionIsOne() {
    #expect(interfaceVersion() == 1)
}

@Test func normalizeFoldsCaseAndAccents() {
    #expect(normalize(text: "Crème Brûlée") == "creme brulee")
}

@Test func analyzeCases() throws {
    for testCase in list(try load("analyze.json")["analyze"]) {
        let name = testCase["name"] as? String ?? ""
        let tokens = list(testCase["tokens"]).map { token in
            Token(
                term: token["term"] as? String ?? "",
                start: number(token["start"]) ?? 0,
                end: number(token["end"]) ?? 0,
                position: number(token["position"]) ?? 0
            )
        }
        #expect(analyze(text: testCase["text"] as? String ?? "") == tokens, "\(name)")
    }
}

@Test func engineCases() throws {
    for testCase in list(try load("engine.json")["engine"]) {
        let name = testCase["name"] as? String ?? ""
        let open = testCase["open"] as? [String: Any] ?? [:]
        let engine: Engine
        do {
            engine = try Engine.open(config: config(testCase["config"] as? [String: Any] ?? [:]), stored: stored(testCase["stored"]))
        } catch let error as FastSearchError {
            #expect(open["error"] as? String == code(error), "\(name)")
            continue
        }
        let status = engine.status() == .rebuildNeeded ? "rebuild_needed" : "ready"
        #expect(open["status"] as? String == status, "\(name)")
        for (index, step) in list(testCase["calls"]).enumerated() {
            #expect(try call(engine, step) == expected(step["expect"]), "\(name) call \(index)")
        }
    }
}
