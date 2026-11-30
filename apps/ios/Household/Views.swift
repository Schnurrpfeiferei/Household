import SwiftUI

struct RootView: View {
    @EnvironmentObject private var store: HouseholdStore

    var body: some View {
        Group {
            if let snapshot = store.snapshot {
                Group {
                    switch snapshot.connection {
                    case .loggedOut, .signingIn:
                        LoginView(snapshot: snapshot)
                    default:
                        ShellView(snapshot: snapshot)
                    }
                }
                // `nil` follows the device.
                .preferredColorScheme(colorScheme(snapshot.appearance))
            } else {
                Text(store.startError ?? "Starting…")
                    .padding()
            }
        }
        .font(Kiesel.TextStyle.body)
        .foregroundStyle(Kiesel.ink)
        .tint(Kiesel.focus)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Kiesel.paper.ignoresSafeArea())
    }

    private func colorScheme(_ appearance: Appearance) -> ColorScheme? {
        switch appearance {
        case .system: nil
        case .light: .light
        case .dark: .dark
        }
    }
}

private struct LoginView: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot
    @State private var username = ""

    var body: some View {
        KCard {
            Text("Household").font(Kiesel.TextStyle.title)
            KField(label: "User name", text: $username)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .submitLabel(.go)
                .onSubmit(signIn)
            Button(snapshot.connection == .signingIn ? "Signing in…" : "Sign in", action: signIn)
                .buttonStyle(KButtonStyle(fill: true))
                .disabled(snapshot.connection == .signingIn)
            ErrorLine(error: snapshot.error)
        }
        .frame(maxWidth: 352)
        .padding(Kiesel.Size.gutter)
        .onAppear { username = snapshot.lastUsername }
    }

    private func signIn() {
        store.send(.login(username: username))
    }
}

private struct Area: Identifiable {
    let to: Destination
    let icon: String
    let name: String
    var id: String { name }
}

private let areas = [
    Area(to: .today, icon: "today", name: "Today"),
    Area(to: .kitchen, icon: "kitchen", name: "Kitchen"),
    Area(to: .money, icon: "money", name: "Money"),
    Area(to: .home, icon: "home", name: "Home"),
]

private func title(_ destination: Destination) -> String {
    switch destination {
    case .today: "Today"
    case .kitchen: "Kitchen"
    case .money: "Money"
    case .home: "Home"
    case .settings: "Settings"
    case .components: "Design components"
    }
}

/// Tabs below the screen on a phone, a sidebar beside it on anything wider.
private struct ShellView: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot

    var body: some View {
        GeometryReader { space in
            if space.size.width < Kiesel.Size.tabletFrom {
                VStack(spacing: 0) {
                    ScreenView(snapshot: snapshot, phone: true)
                    tabBar
                }
            } else {
                HStack(spacing: 0) {
                    sidebar
                    ScreenView(snapshot: snapshot, phone: false)
                }
            }
        }
    }

    private var tabBar: some View {
        HStack {
            ForEach(areas) { area in
                let selected = area.to == snapshot.destination
                Button {
                    store.send(.navigate(to: area.to))
                } label: {
                    VStack(spacing: Kiesel.Space.s1) {
                        KIcon(name: area.icon)
                            .foregroundStyle(selected ? Kiesel.onInverse : Kiesel.inkSoft)
                            .padding(.horizontal, Kiesel.Space.s4)
                            .padding(.vertical, Kiesel.Space.s1)
                            .background(selected ? Kiesel.inverse : Color.clear, in: Capsule())
                        Text(area.name)
                            .font(Kiesel.TextStyle.meta)
                            .foregroundStyle(selected ? Kiesel.ink : Kiesel.inkSoft)
                    }
                    .frame(maxWidth: .infinity, minHeight: Kiesel.Size.control)
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityAddTraits(selected ? .isSelected : [])
            }
        }
        .padding(Kiesel.Space.s2)
        .background(Kiesel.surface.ignoresSafeArea(edges: .bottom))
    }

    private var sidebar: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Kiesel.Space.s1) {
                Text("Household")
                    .font(Kiesel.TextStyle.item)
                    .padding(.horizontal, Kiesel.Space.s3)
                    .padding(.bottom, Kiesel.Space.s4)
                ForEach(areas) { entry($0) }
                Spacer().frame(height: Kiesel.Space.s5)
                entry(Area(to: .settings, icon: "settings", name: "Settings"))
                VStack(alignment: .leading) {
                    Text(snapshot.me?.name ?? "").font(Kiesel.TextStyle.label)
                    Text(status).metaStyle()
                }
                .padding(Kiesel.Space.s3)
            }
            .padding(.horizontal, Kiesel.Space.s3)
            .padding(.vertical, Kiesel.Space.s4)
        }
        .frame(width: Kiesel.Size.sidebar)
        .background(Kiesel.sunken.ignoresSafeArea())
    }

    private func entry(_ area: Area) -> some View {
        let selected = area.to == snapshot.destination
        return Button {
            store.send(.navigate(to: area.to))
        } label: {
            HStack(spacing: Kiesel.Space.s3) {
                KIcon(name: area.icon)
                Text(area.name).font(Kiesel.TextStyle.label)
                Spacer()
            }
            .foregroundStyle(selected ? Kiesel.ink : Kiesel.inkSoft)
            .padding(.horizontal, Kiesel.Space.s3)
            .frame(minHeight: Kiesel.Size.control)
            .background(selected ? Kiesel.surface : Color.clear, in: Capsule())
            .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(selected ? .isSelected : [])
    }

    private var status: String {
        switch snapshot.connection {
        case .loggedOut: "Signed out"
        case .signingIn: "Signing in…"
        case .connecting: "Connecting…"
        case .online: "Online"
        case .reconnecting(let attempt): "Reconnecting (attempt \(attempt))…"
        case .offline: "Offline"
        case .updateRequired: "Update required"
        }
    }
}

private struct ScreenView: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot
    let phone: Bool

    var body: some View {
        // A new identity per screen, so each opens at its top.
        ScrollView { column }
            .id(title(snapshot.destination))
        .frame(maxWidth: .infinity)
    }

    private var column: some View {
        VStack(alignment: .leading, spacing: Kiesel.Space.s4) {
            header
            ErrorLine(error: snapshot.error)
            screen
        }
        .padding(Kiesel.Size.gutter)
        .frame(maxWidth: Kiesel.Size.column)
    }

    private var header: some View {
        let destination = snapshot.destination
        let isArea = areas.contains { $0.to == destination }
        return HStack(spacing: Kiesel.Space.s3) {
            if destination == .components {
                KIconButton(icon: "back", label: "Back to settings") {
                    store.send(.navigate(to: .settings))
                }
            }
            Text(title(destination))
                .font(isArea
                    ? (phone ? Kiesel.TextStyle.displayPhone : Kiesel.TextStyle.display)
                    : Kiesel.TextStyle.title)
                .frame(maxWidth: .infinity, alignment: .leading)
                .accessibilityAddTraits(.isHeader)
            if phone {
                KIconButton(icon: "settings", label: "Settings") {
                    store.send(.navigate(to: .settings))
                }
            }
        }
    }

    @ViewBuilder
    private var screen: some View {
        switch snapshot.destination {
        case .today:
            empty("Nothing for today yet", "Things that are due will show up here. No feature adds any yet.")
        case .kitchen:
            empty("The kitchen is empty", "Recipes, meal plans and shopping are not built yet.")
        case .money:
            empty("No money matters yet", "Expenses, budgets and bills are not built yet.")
        case .home:
            empty("Nothing at home yet", "Tasks, the calendar and notes are not built yet.")
        case .settings:
            SettingsView(appearance: snapshot.appearance)
        case .components:
            GalleryView()
        }
    }

    private func empty(_ headline: String, _ detail: String) -> some View {
        KCard(flat: true) {
            Text(headline).font(Kiesel.TextStyle.item)
            Text(detail).noteStyle()
        }
    }
}

private struct SettingsView: View {
    @EnvironmentObject private var store: HouseholdStore
    let appearance: Appearance
    @State private var showLicences = false

    private let choices: [(Appearance, String)] = [(.system, "System"), (.light, "Light"), (.dark, "Dark")]

    var body: some View {
        KCard {
            Text("Appearance").font(Kiesel.TextStyle.label)
            KTrack {
                ForEach(choices, id: \.1) { item in
                    KChoice(
                        selected: appearance == item.0,
                        action: { store.send(.setAppearance(appearance: item.0)) }
                    ) {
                        Text(item.1)
                            .font(Kiesel.TextStyle.label)
                            .padding(.horizontal, Kiesel.Space.s4)
                    }
                }
            }
            Text("Saved on this device.").metaStyle()
        }
        KCard {
            Text("More").font(Kiesel.TextStyle.label)
            Flow {
                Button("Design components") { store.send(.navigate(to: .components)) }
                    .buttonStyle(KButtonStyle(kind: .outline))
                Button(showLicences ? "Hide font licences" : "Font licences") { showLicences.toggle() }
                    .buttonStyle(KButtonStyle(kind: .outline))
                Button("Sign out") { store.send(.logout) }
                    .buttonStyle(KButtonStyle(kind: .quiet))
            }
        }
        if showLicences {
            ForEach(["newsreader-OFL", "figtree-OFL"], id: \.self) { file in
                Text(licence(file)).metaStyle()
            }
        }
    }

    private func licence(_ file: String) -> String {
        guard let url = Bundle.main.url(forResource: file, withExtension: "txt"),
              let text = try? String(contentsOf: url, encoding: .utf8)
        else { return "The licence text \(file) is missing from this build." }
        return text
    }
}

struct ErrorLine: View {
    @EnvironmentObject private var store: HouseholdStore
    let error: String?

    var body: some View {
        if let error {
            HStack {
                KIcon(name: "warn").foregroundStyle(Kiesel.danger)
                Text(error).font(Kiesel.TextStyle.label).foregroundStyle(Kiesel.danger)
                Spacer()
                Button("Dismiss") { store.send(.dismissError) }
                    .buttonStyle(KButtonStyle(kind: .quiet, small: true))
            }
        }
    }
}
