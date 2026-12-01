import SwiftUI

@main
struct HouseholdApp: App {
    @StateObject private var store = HouseholdStore()
    @Environment(\.scenePhase) private var scenePhase

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(store)
        }
        .onChange(of: scenePhase) { _, phase in
            // The OS kills sockets of background apps, so reconnect on return.
            switch phase {
            case .active:
                // The distance from UTC may have changed while away.
                store.send(HouseholdStore.deviceRegion())
                store.send(.foreground)
            case .background: store.send(.background)
            default: break
            }
        }
    }
}
