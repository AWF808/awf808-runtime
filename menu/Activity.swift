// A menu only reads this small, local projection. No node credential is needed.
import Foundation

struct Activity: Decodable, Sendable {
    let name: String
    let node: UUID
    let workspace: UUID
    let hosted: Bool
    let connected: Bool
    let running: Bool
    let paused: Bool
    let tasks: Int
    let installed: Bool

    var dashboard: URL? {
        guard hosted else { return nil }
        let space = workspace.uuidString.lowercased()
        let registration = node.uuidString.lowercased()
        return URL(string: "https://app.awf808.com/workspace/#/w/\(space)/nodes?record=\(registration)")
    }

    var label: String {
        if paused { return running ? "Finishing work" : "Paused" }
        if !running { return "Stopped" }
        return connected ? "Connected" : "Waiting for workspace"
    }

    var count: String { tasks == 1 ? "1 active task" : "\(tasks) active tasks" }
    var canChange: Bool { installed && !(paused && running) }
    var action: String { running ? "Pause after current tasks" : "Resume node" }
    var command: [String] { running ? ["down"] : ["up", "--background"] }
}

struct Runtime: Sendable {
    let executable: URL

    func invoke(_ arguments: [String]) throws -> Data {
        let task = Process()
        task.executableURL = executable
        task.arguments = arguments
        task.standardInput = FileHandle.nullDevice
        task.standardError = FileHandle.nullDevice
        let pipe = Pipe()
        task.standardOutput = pipe
        try task.run()
        let output = pipe.fileHandleForReading.readDataToEndOfFile()
        task.waitUntilExit()
        guard task.terminationStatus == 0 else { throw CocoaError(.executableLoad) }
        return output
    }

    func change(_ selected: Activity) -> Bool {
        // Recheck the selected node before acting on a stale menu.
        guard let fresh = try? read(), fresh.node == selected.node, fresh.workspace == selected.workspace,
              fresh.canChange, fresh.command == selected.command else { return false }
        return (try? invoke(fresh.command)) != nil
    }

    func read() throws -> Activity {
        try JSONDecoder().decode(Activity.self, from: invoke(["activity"]))
    }
}
