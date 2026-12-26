import Foundation

@main struct MenuChecks {
    static func main() throws {
        let id = "bbbbbbbb-0000-4000-8000-000000000002"
        let space = "aaaaaaaa-0000-4000-8000-000000000001"
        let files = FileManager.default
        let folder = files.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try files.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? files.removeItem(at: folder) }
        let program = folder.appendingPathComponent("worker fixture")
        let script = """
        #!/bin/sh
        set -eu
        cd "$(dirname "$0")"
        case "$*" in
            activity) cat status ;;
            down|'up --background') echo "$*" >> requests ;;
            *) exit 1 ;;
        esac
        """
        try Data(script.utf8).write(to: program)
        try files.setAttributes([.posixPermissions: 0o700], ofItemAtPath: program.path)
        let runtime = Runtime(executable: program)
        func snapshot(running: Bool, paused: Bool, hosted: Bool = true, installed: Bool = true) throws -> Activity {
            let json = """
            {"name":"My computer","node":"\(id)","workspace":"\(space)","hosted":\(hosted),
             "running":\(running),"connected":\(running),"paused":\(paused),"installed":\(installed),"tasks":1}
            """
            try Data(json.utf8).write(to: folder.appendingPathComponent("status"))
            return try runtime.read()
        }
        let serving = try snapshot(running: true, paused: false)
        precondition(serving.label == "Connected" && serving.count == "1 active task")
        precondition(serving.canChange && runtime.change(serving))
        precondition(serving.dashboard?.absoluteString == "https://app.awf808.com/workspace/#/w/\(space)/nodes?record=\(id)")
        let draining = try snapshot(running: true, paused: true)
        precondition(!draining.canChange && draining.label == "Finishing work")
        precondition(!runtime.change(serving))
        let paused = try snapshot(running: false, paused: true)
        precondition(paused.canChange && paused.label == "Paused" && runtime.change(paused))
        let custom = try snapshot(running: true, paused: false, hosted: false, installed: false)
        precondition(custom.dashboard == nil && !custom.canChange && !runtime.change(custom))
        let requests = try String(contentsOf: folder.appendingPathComponent("requests"), encoding: .utf8)
        precondition(requests == "down\nup --background\n")
        print("Menu checks passed")
    }
}
