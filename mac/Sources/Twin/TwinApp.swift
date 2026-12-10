import SwiftUI
import TwinPro

final class AppDelegate: NSObject, NSApplicationDelegate {
    var onTerminate: (() -> Void)?
    func applicationWillTerminate(_ notification: Notification) { onTerminate?() }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

@main
struct TwinApp: App {
    @State private var state = AppState()
    /// Twin Pro, from a Polar licence key. Asks Polar only when a key is on this Mac.
    @StateObject private var pro = Pro(config: .twin)
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate

    var body: some Scene {
        WindowGroup("Twin") {
            RootView()
                .environment(state)
                .frame(width: 760, height: 500)
                .task { state.onLaunch(); delegate.onTerminate = { [state] in state.shutdown() } }
                .task { pro.startChecking() }
        }
        .windowResizability(.contentSize)
        .windowStyle(.hiddenTitleBar)
        .commands { CommandGroup(replacing: .newItem) {} }

        // Twin › Settings… (⌘,): the Twin Pro licence, ProKit's activation screen. Twin has
        // no language setting, so it follows the system's language, English or Arabic.
        Settings {
            ProActivationView(pro: pro)
        }
    }
}
