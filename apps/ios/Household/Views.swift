import SwiftUI

struct RootView: View {
    @EnvironmentObject private var store: HouseholdStore

    var body: some View {
        if let snapshot = store.snapshot {
            switch snapshot.connection {
            case .loggedOut, .signingIn:
                LoginView(snapshot: snapshot)
            default:
                ConversationView(snapshot: snapshot)
            }
        } else {
            Text(store.startError ?? "Starting…")
                .padding()
        }
    }
}

private struct LoginView: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot
    @State private var username = ""

    var body: some View {
        VStack(spacing: 16) {
            Text("Household").font(.largeTitle.bold())
            TextField("User name", text: $username)
                .textFieldStyle(.roundedBorder)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .submitLabel(.go)
                .onSubmit(signIn)
            Button("Sign in", action: signIn)
                .buttonStyle(.borderedProminent)
                .disabled(snapshot.connection == .signingIn)
            ErrorLine(error: snapshot.error)
        }
        .padding()
        .onAppear { username = snapshot.lastUsername }
    }

    private func signIn() {
        store.send(.login(username: username))
    }
}

private struct ConversationView: View {
    @EnvironmentObject private var store: HouseholdStore
    let snapshot: HouseholdSnapshot
    @State private var draft = ""

    var body: some View {
        NavigationStack {
            VStack(spacing: 8) {
                channels
                timeline
                if snapshot.hasNewer {
                    Button("Jump to newest") {
                        store.send(.setWindow(skipNewest: 0, limit: 50))
                    }
                }
                ErrorLine(error: snapshot.error)
                composer
            }
            .padding(.horizontal)
            .navigationTitle(status)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                Button("Sign out") { store.send(.logout) }
            }
        }
        // Replaced only when the core replaces the draft, so echoes of typing
        // never move the cursor.
        .onChange(of: snapshot.draftRevision, initial: true) {
            draft = snapshot.draft
        }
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

    private var channels: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack {
                ForEach(snapshot.channels, id: \.id) { channel in
                    Button {
                        store.send(.selectChannel(channel: channel.id))
                    } label: {
                        Text("# \(channel.name)" + (channel.unread > 0 ? " (\(channel.unread))" : ""))
                            .fontWeight(channel.selected ? .bold : .regular)
                    }
                    .buttonStyle(.bordered)
                }
            }
        }
    }

    private var timeline: some View {
        ScrollViewReader { proxy in
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 8) {
                    if snapshot.hasOlder {
                        Button(snapshot.loading ? "Loading…" : "Load older") {
                            store.send(.loadOlder)
                        }
                        .disabled(snapshot.loading)
                    }
                    ForEach(snapshot.messages, id: \.key) { row in
                        MessageView(row: row).id(row.key)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .defaultScrollAnchor(.bottom)
            // Follow new messages, not older pages added above.
            .onChange(of: snapshot.messages.last?.key) { _, newest in
                if let newest { proxy.scrollTo(newest, anchor: .bottom) }
            }
        }
    }

    private var composer: some View {
        HStack {
            TextField("Message", text: $draft)
                .textFieldStyle(.roundedBorder)
                .submitLabel(.send)
                .onSubmit(sendDraft)
                // Always report: the snapshot may lag behind the field.
                .onChange(of: draft) { _, text in
                    store.send(.setDraft(text: text))
                }
            Button("Send", action: sendDraft)
        }
        .padding(.bottom, 8)
    }

    private func sendDraft() {
        if let channel = snapshot.selectedChannel {
            store.send(.sendMessage(channel: channel, text: draft))
        }
    }
}

private struct MessageView: View {
    @EnvironmentObject private var store: HouseholdStore
    let row: MessageRow

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(row.author)
                .font(.subheadline.bold())
                .foregroundStyle(row.mine ? Color.accentColor : Color.primary)
            Text(row.text)
            switch row.status {
            case .sent:
                EmptyView()
            case .sending:
                Text("Sending…").font(.caption).foregroundStyle(.secondary)
            case .failed:
                HStack {
                    Text("Not sent").foregroundStyle(.red)
                    Button("Retry") { store.send(.retryMessage(key: row.key)) }
                    Button("Discard") { store.send(.discardMessage(key: row.key)) }
                }
                .font(.caption)
            }
        }
    }
}

private struct ErrorLine: View {
    @EnvironmentObject private var store: HouseholdStore
    let error: String?

    var body: some View {
        if let error {
            HStack {
                Text(error).foregroundStyle(.red).font(.footnote)
                Spacer()
                Button("Dismiss") { store.send(.dismissError) }
            }
        }
    }
}
