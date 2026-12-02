import SwiftUI

@main
struct HouseholdApp: App {
    @StateObject private var store = HouseholdStore()
    @Environment(\.scenePhase) private var scenePhase

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(store)
                // A household invite link, household://join#token.
                .onOpenURL { url in store.send(.openInviteLink(link: url.absoluteString)) }
        }
        .onChange(of: scenePhase) { _, phase in
            // The app stops asking the server in the background, so check on return.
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
