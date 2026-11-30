Cross-Platform Rust App: GPUI + Shared Core Architecture

Date: 2026-11-30

Summary

We build one Rust core that holds all app logic, and thin UI shells on top: GPUI for desktop, SwiftUI for iOS, Jetpack Compose for Android, and a web UI over wasm. An axum server shares the same protocol crate with every client.

This follows the direction Discord has described for its rewrite: GPUI on desktop, native views on mobile, and a shared Rust core. GPUI itself does not officially support web or mobile, so mobile and web use native or web-based UI over the shared logic.

The goal is to try the idea cheaply: a walking skeleton (login, connect, send one message, see it on every client) before any real UI work. Chat messaging is the stand-in product.

Goals and non-goals

Goals

All business logic, state and networking live in Rust once and are tested headlessly.
Desktop (macOS, Windows, Linux) is pure Rust with GPUI, with no FFI layer.
iOS and Android use native UI over bindings generated from the core.
Web runs the core compiled to wasm behind a normal browser UI.
Client and server share message types, so a protocol change fails at compile time everywhere.

Non-goals (first try)

One UI codebase for all platforms. GPUI has no official mobile or web support, so we do not depend on it there.
Pixel-identical screens across platforms.
Offline-first sync, push notifications, end-to-end encryption.
Architecture
text
 Desktop (GPUI)   iOS (SwiftUI)   Android (Compose)   Web (TypeScript)
       |                |                |                  |
 direct Rust call   UniFFI Swift/Kotlin bindings        wasm-bindgen
       |                |                |                  |
 +-----------------------------------------------------------------+
 | Rust core: events in, view models out                           |
 | state machine, business logic, reconnect + resume               |
 | Http, Storage, Socket, Clock, Keychain injected per platform    |
 +-----------------------------------------------------------------+
        |  REST + WebSocket                      ^ compiled into the core
        v                                        |
 Server (axum, Postgres)  <----------------  protocol crate (shared message types)

The core is the only place logic lives: shells send events down and draw the view models that come back up. The server shares the protocol crate with the core.

Repository layout

One Cargo workspace. crates/ holds shared Rust libraries with no UI toolkit dependencies. apps/ holds the deliverables, each with its own native build system.

text
myapp/
├─ Cargo.toml                 # workspace
├─ rust-toolchain.toml
├─ crates/
│  ├─ protocol/               # request/response + WebSocket message types, versions, error codes
│  ├─ core/                   # client state machine, events, view models
│  ├─ platform/               # traits: Http, Storage, Socket, Clock, Keychain
│  ├─ server-core/            # server business logic + DB access, no HTTP types (optional)
│  ├─ ffi-mobile/             # UniFFI wrapper -> Swift and Kotlin bindings
│  └─ ffi-web/                # wasm-bindgen wrapper -> TypeScript bindings
├─ apps/
│  ├─ desktop/                # Rust binary, GPUI (macOS, Windows, Linux)
│  ├─ ios/                    # Xcode project, SwiftUI
│  ├─ android/                # Gradle project, Jetpack Compose
│  ├─ web/                    # Vite + TypeScript, consumes ffi-web wasm package
│  └─ server/                 # axum binary: REST + WebSocket gateway
├─ migrations/                # SQL migrations (sqlx)
├─ xtask/                     # build orchestration
└─ .github/workflows/         # CI matrix: linux, windows, macos, ios, android

Dependencies point one way: desktop, ffi-mobile, ffi-web and server depend on core or server-core, which depend on protocol and platform. core never depends on gpui, UniFFI, or a specific async runtime's types.

ffi-mobile and ffi-web stay separate crates because the binding tools differ (UniFFI for Swift and Kotlin, wasm-bindgen for the browser).

Core design

The core takes events in and emits view-model snapshots out; shells only forward input and draw the latest snapshot. Because all I/O sits behind traits, the core is testable with fakes and compiles to wasm.

rust
// crates/core/src/lib.rs (sketch, not compiled)
pub enum Event {
    Init,
    SelectChannel(ChannelId),
    SendMessage { channel: ChannelId, text: String },
}

#[derive(Clone, PartialEq)]
pub struct ViewModel {
    pub channels: Vec<ChannelRow>,
    pub messages: Vec<MessageRow>,
    pub draft: String,
}

pub trait Observer: Send + Sync {
    fn changed(&self, vm: ViewModel);
}

pub struct App { /* state + Arc<dyn Http>, Arc<dyn Storage>, Arc<dyn Socket> */ }

impl App {
    pub fn new(deps: Deps) -> Self { todo!() }
    pub fn dispatch(&self, e: Event) { todo!() }      // never blocks
    pub fn subscribe(&self, o: std::sync::Arc<dyn Observer>) { todo!() }
    pub fn view(&self) -> ViewModel { todo!() }
}

Rules:

View models are plain data (strings, numbers, enums, vectors). No GPUI types, no callbacks. This keeps them cheap across FFI and easy to snapshot-test.
Platform traits (Http, Storage, Socket, Clock, Keychain) are implemented once per platform and injected at startup.
The core owns its async work. Callbacks into shells can arrive on any thread, so each shell hops to its UI thread before touching UI state.
Large lists are not sent whole on every change. The core sends diffs or windows, and the shell asks for ranges.
Crux uses this same pattern and is worth evaluating before hand-rolling the effect system.
Protocol and server

The protocol crate defines every message once; both the server and the client core depend on it, so a breaking change fails compilation instead of failing at runtime. It must stay free of server and UI dependencies (only serde and small utilities) so it compiles to wasm and mobile.

rust
// crates/protocol/src/ws.rs (sketch)
#[derive(Serialize, Deserialize)]
pub enum ClientMsg {
    Hello { token: String, version: u32, resume_from: Option<u64> },
    Send { channel: ChannelId, text: String, nonce: Uuid },
    Ping,
}

#[derive(Serialize, Deserialize)]
pub enum ServerMsg {
    Ready { user: User, seq: u64 },
    MessageCreated { seq: u64, msg: Message },
    Ack { nonce: Uuid },
    Error { code: ErrorCode },
}

Server stack: axum on tokio for REST and WebSocket upgrades, sqlx with Postgres and migrations in migrations/, tracing for logs, tower middleware for auth and rate limiting. Add Redis or NATS only once more than one server instance must fan out messages.

Design decisions that are cheap now and costly later:

Sequence numbers on server events, so a reconnecting client sends resume_from and gets only what it missed, with a full resync as the fallback.
Client nonces on sends, so a retry after a dropped connection does not create a duplicate.
A protocol version in the handshake, because old mobile builds stay in use for months.
REST for request/response work (login, history pages, uploads) and WebSocket for realtime events, using the same protocol types.
JSON first for easy debugging. Switching to postcard or protobuf later is a localized change because the types are shared.

Client side: the core drives the connection (reconnect with backoff, resume, event reduction), and only the Socket trait implementation differs per platform. Native shells use tokio-tungstenite; web uses the browser WebSocket via web-sys or gloo-net. Mobile shells must reconnect when the app returns to the foreground, since the OS kills background sockets.

Platform shells

Desktop is the only pure-Rust app; the others reach the core through generated bindings. Each shell does the same three things: forward input as events, subscribe to the core, render the latest view model.

App	UI toolkit	Reaches core via	Build host
Desktop	GPUI (pinned git revision or a fork)	Direct Rust dependency	Linux, Windows; macOS needs a Mac (Metal + Xcode)
iOS	SwiftUI	UniFFI Swift bindings in an XCFramework	macOS only
Android	Jetpack Compose	UniFFI Kotlin bindings + .so via cargo-ndk	Any OS
Web	Vite + TypeScript	wasm-bindgen package from ffi-web	Any OS
Server	axum	Direct Rust dependency on protocol	Any OS

Desktop (GPUI). Wrap the core in a GPUI entity. A channel observer receives view models from the core and a spawned task updates the entity and calls cx.notify(). Views read the latest view model in render() and call dispatch from click and key handlers. Native platform trait implementations live in apps/desktop. GPUI is pre-1.0, so pin a revision and keep all GPUI code inside this app.

iOS and Android. Define events, view models and callback traits with UniFFI's proc-macro API. In SwiftUI wrap the observer in an ObservableObject; in Compose expose the view model as StateFlow.

Web. Compile the core to wasm and render with a normal browser UI, which gives native text input, accessibility and find. The alternative is GPUI's community wasm forks, which would let desktop and web share views but are less mature; we start with the TypeScript shell.

Build and CI

Building for iOS and macOS requires Apple's toolchain, so CI needs macOS runners. Everything else can be developed on Linux or Windows.

xtask wraps every multi-step build: cargo xtask ios, cargo xtask android, cargo xtask web.
iOS: build aarch64-apple-ios and aarch64-apple-ios-sim, run uniffi-bindgen in library mode for the Swift bindings, package an XCFramework with xcodebuild, then build and sign the SwiftUI app.
Android: build with cargo-ndk for the target ABIs (such as arm64-v8a), copy the .so files into jniLibs, generate the Kotlin bindings, then run Gradle.
Web: build ffi-web with wasm-pack or wasm-bindgen, then bundle with Vite.
Server: build a small container image with a health endpoint and graceful shutdown that drains WebSockets.

Without a Mac: the iOS Simulator only runs on macOS, so test on a real device or TestFlight, or use a hosted or rented Mac. Hosted runners (GitHub Actions macos-*, Codemagic, Bitrise, Xcode Cloud) build iOS from any dev machine. The paid Apple Developer Program is needed for device installs and TestFlight. The macOS desktop build also needs a Mac or macOS runner, because GPUI renders with Metal and compiles with Xcode.

CI matrix: Linux (core tests, server, Linux desktop, web, Android), Windows (desktop), macOS (macOS desktop, iOS). Integration tests start the real server in-process against a test database and connect the real core over a loopback socket.

Milestones

Build the walking skeleton first: login, connect, send one message, see it on every client.

Workspace and protocol. Cargo workspace, protocol types for login, send and receive, and a stub core with unit tests against fake platform implementations.
Server. An axum app with login, a WebSocket endpoint, storage, sequence numbers, nonces and resume. Integration test: real server in-process plus the real core over loopback.
Desktop shell. A GPUI window that shows channels and messages and sends one.
First mobile shell. Add ffi-mobile and one of iOS or Android. Fix whatever is awkward at the FFI boundary in the core API now.
Web shell. Add ffi-web and a minimal TypeScript UI with the browser Socket implementation.
Second mobile shell and full CI. The other mobile platform, macOS runners, signing, and the build matrix.

Success: a message sent on any one client appears on the other clients within a second, and the core's logic tests run without any UI or network.

Risks and open questions
Risk	Impact	Mitigation
Four UIs to build and maintain	Shared logic does not remove duplicated screens	Keep screens thin; behavior lives in the core; start with one mobile platform
GPUI is pre-1.0 with breaking changes	Upgrades can break the desktop app	Pin a revision; keep all GPUI code in apps/desktop
FFI boundary cost	Large lists or frequent updates feel slow on mobile	Send diffs or paged windows, not full lists
Async and threading across FFI	Callbacks arrive on arbitrary threads	Decide the runtime up front; shells hop to the UI thread
Native-feel gaps in GPUI	IME, accessibility and system integration are less mature	Budget time; test text input early
No Mac available	Cannot build or simulate iOS and macOS locally	Hosted macOS runners; real-device testing

Open questions

[ ] Hand-roll the event/effect layer or adopt Crux?
[ ] Web: TypeScript shell over wasm (recommended) or GPUI's community wasm forks?
[ ] Wire format: JSON first, or postcard or protobuf from the start?
[ ] Which mobile platform goes first, iOS or Android?
[ ] Which GPUI source: upstream git revision, or a maintained fork?