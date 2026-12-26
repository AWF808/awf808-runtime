import AppKit

@MainActor final class NodeMenu: NSObject {
    private let runtime: Runtime
    private let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
    private let name = NSMenuItem()
    private let state = NSMenuItem()
    private let count = NSMenuItem()
    private let control = NSMenuItem()
    private let dashboard = NSMenuItem()
    private let hint = NSMenuItem()
    private var current: Activity?
    private var busy = false
    private var problem: String?

    init(_ runtime: Runtime) {
        self.runtime = runtime
        super.init()
        let menu = NSMenu()
        menu.autoenablesItems = false
        for info in [name, state, count, hint] { info.isEnabled = false }
        control.target = self
        control.action = #selector(change)
        dashboard.target = self
        dashboard.action = #selector(open)
        dashboard.title = "Open node in dashboard"
        let quit = NSMenuItem(title: "Quit menu only", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        for row in [name, state, count, NSMenuItem.separator(), control, dashboard, hint, .separator(), quit] {
            menu.addItem(row)
        }
        item.menu = menu
        item.button?.imagePosition = .imageLeading
        show(nil)
        refresh()
        let timer = Timer(timeInterval: 5, target: self, selector: #selector(refresh), userInfo: nil, repeats: true)
        RunLoop.main.add(timer, forMode: .common)
    }

    private func show(_ activity: Activity?) {
        current = activity
        let label = activity?.label ?? "Runtime unavailable"
        let symbol = activity?.paused == true ? "pause.circle" :
            (activity?.connected == true ? "checkmark.circle" : "circle.dashed")
        item.button?.image = NSImage(systemSymbolName: symbol, accessibilityDescription: label)
        item.button?.title = " AWF"
        name.title = activity?.name ?? "AWF808"
        state.title = label
        count.title = activity?.count ?? "Check awf-runtime status"
        item.button?.toolTip = "\(name.title) · \(label) · \(count.title)"
        control.title = activity?.action ?? "Resume node"
        control.isEnabled = activity?.canChange == true
        dashboard.isEnabled = activity?.dashboard != nil
        hint.title = problem ?? (activity?.installed == true ? "Quitting keeps the service running" : "Set up with awf-runtime up --background")
    }

    @objc private func open() {
        if let url = current?.dashboard { NSWorkspace.shared.open(url) }
    }

    @objc private func change() {
        guard let old = current, old.canChange, !busy else { return }
        control.isEnabled = false
        control.title = old.running ? "Pausing…" : "Resuming…"
        busy = true
        Task {
            let success = await Task.detached { [runtime] in
                runtime.change(old)
            }.value
            problem = success ? nil : "Action failed. Check awf-runtime status."
            busy = false
            refresh()
        }
    }

    @objc private func refresh() {
        guard !busy else { return }
        busy = true
        Task {
            let activity = await Task.detached { [runtime] in try? runtime.read() }.value
            show(activity)
            busy = false
        }
    }
}

guard CommandLine.arguments.count == 2, CommandLine.arguments[1].hasPrefix("/") else {
    FileHandle.standardError.write(Data("Usage: awf-menu /absolute/path/to/awf-runtime\n".utf8))
    exit(2)
}
let application = NSApplication.shared
application.setActivationPolicy(.accessory)
let controller = NodeMenu(Runtime(executable: URL(fileURLWithPath: CommandLine.arguments[1])))
application.run()
