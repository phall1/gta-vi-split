import AppIntents
import Foundation

// iOS Shortcuts actions for agents and automations: get today's lift, log a
// set, read history, export and import the log. Each one sends a
// split_core::Request through gvs_agent, the same API the `split` CLI and the
// phone UI use. Answers are the CLI's JSON. Nothing leaves the phone.

enum AgentError: Error, CustomLocalizedStringResourceConvertible {
    case failed(String)
    var localizedStringResource: LocalizedStringResource {
        switch self { case .failed(let message): "\(message)" }
    }
}

@MainActor
enum Agent {
    /// Send one request; returns the `ok` payload as JSON text.
    static func call(_ request: [String: Any]) throws -> String {
        let data = try JSONSerialization.data(withJSONObject: request)
        let json = String(decoding: data, as: UTF8.self)
        guard let raw = json.withCString({ gvs_agent($0) }) else { throw AgentError.failed("No answer from the log.") }
        defer { gvs_free_string(raw) }
        let answer = try JSONSerialization.jsonObject(with: Data(String(cString: raw).utf8)) as? [String: Any] ?? [:]
        if let message = answer["message"] as? String { throw AgentError.failed(message) }
        RustBridge.shared.wake()
        let ok = try JSONSerialization.data(withJSONObject: answer["ok"] ?? NSNull(), options: [.prettyPrinted, .sortedKeys, .fragmentsAllowed])
        return String(decoding: ok, as: UTF8.self)
    }
}

struct GetTodayIntent: AppIntent {
    static let title: LocalizedStringResource = "Get Today's Lift"
    static let description = IntentDescription("Today's plan and the next set, prefilled from last time, as JSON.")

    @MainActor func perform() async throws -> some IntentResult & ReturnsValue<String> {
        .result(value: try Agent.call(["cmd": "today"]))
    }
}

struct LogSetIntent: AppIntent {
    static let title: LocalizedStringResource = "Log a Set"
    static let description = IntentDescription("Log the next set of today's plan. Weight and reps default to last time.")

    @Parameter(title: "Weight (lb)") var load: Double?
    @Parameter(title: "Reps") var reps: Int?

    @MainActor func perform() async throws -> some IntentResult & ReturnsValue<String> {
        var request: [String: Any] = ["cmd": "log_set"]
        if let load { request["load"] = load }
        if let reps { request["reps"] = reps }
        return .result(value: try Agent.call(request))
    }
}

struct GetHistoryIntent: AppIntent {
    static let title: LocalizedStringResource = "Get Training History"
    static let description = IntentDescription("Finished sessions (newest first), the open one, PRs and totals, as JSON.")

    @Parameter(title: "Sessions", default: 20) var limit: Int

    @MainActor func perform() async throws -> some IntentResult & ReturnsValue<String> {
        .result(value: try Agent.call(["cmd": "history", "limit": limit]))
    }
}

struct ExportLogIntent: AppIntent {
    static let title: LocalizedStringResource = "Export Training Log"
    static let description = IntentDescription("The whole training log as split.json (schema: schema/split.schema.json).")

    @MainActor func perform() async throws -> some IntentResult & ReturnsValue<IntentFile> {
        let json = try Agent.call(["cmd": "export"])
        return .result(value: IntentFile(data: Data(json.utf8), filename: "split.json", type: .json))
    }
}

struct ImportLogIntent: AppIntent {
    static let title: LocalizedStringResource = "Import Training Log"
    static let description = IntentDescription("Replace the training log with a split.json file. Older versions are migrated.")

    @Parameter(title: "File") var file: IntentFile

    @MainActor func perform() async throws -> some IntentResult & ReturnsValue<String> {
        .result(value: try Agent.call(["cmd": "import", "json": String(decoding: file.data, as: UTF8.self)]))
    }
}

struct SplitShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(intent: LogSetIntent(), phrases: ["Log a set in \(.applicationName)"], shortTitle: "Log a Set", systemImageName: "dumbbell")
        AppShortcut(intent: GetTodayIntent(), phrases: ["What's today in \(.applicationName)"], shortTitle: "Today's Lift", systemImageName: "calendar")
        AppShortcut(intent: GetHistoryIntent(), phrases: ["Show my \(.applicationName) history"], shortTitle: "History", systemImageName: "list.bullet")
    }
}
