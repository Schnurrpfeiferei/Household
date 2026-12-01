//! A real server in-process, and real cores connected to it over loopback.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use app_core::{App, Config, ConnectionState, Deps, Event, Observer, OnboardingStep, ViewModel};
use futures::StreamExt;
use platform::memory::MemoryStore as Secrets;
use platform::{
    BoxFuture, PlatformError, Result, Socket, SocketConnection, SocketEvent, UnboundedSender,
    unbounded,
};
use platform_native::{NativeClock, NativeHttp, NativeSocket, TokioSpawner};
use protocol::rest::{RegistrationMode, ServerSettings};
use protocol::{ClientMsg, ServerMsg, Uuid};
use server::HttpConfig;
use server_core::{HouseholdService, MemoryStore, PostgresStore, ServiceConfig, Store};
use tokio::net::TcpListener;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::timeout;

/// Generous, so a slow CI machine does not fail the tests.
pub const PASSWORD: &str = "correct horse";

pub const PATIENCE: Duration = Duration::from_secs(10);

pub fn step(vm: &ViewModel) -> Option<OnboardingStep> {
    vm.onboarding.map(|onboarding| onboarding.step)
}

pub fn details(handle: Option<&str>, first_name: Option<&str>) -> Event {
    Event::SaveProfile {
        handle: handle.map(str::to_owned),
        first_name: first_name.map(str::to_owned),
        middle_name: None,
        surname: None,
        birthday: None,
    }
}

pub struct TestServer {
    pub url: String,
    pub ws_url: String,
    shutdown: oneshot::Sender<()>,
    task: JoinHandle<std::io::Result<()>>,
}

/// In memory, unless `TEST_DATABASE_URL` points at Postgres. Each server then
/// gets a schema of its own.
async fn store() -> Arc<dyn Store> {
    match std::env::var("TEST_DATABASE_URL") {
        Ok(url) => {
            let schema = format!("e2e_{}", Uuid::new_v4().simple());
            Arc::new(
                PostgresStore::connect_in_schema(&url, &schema)
                    .await
                    .expect("connect to the test database"),
            )
        }
        Err(_) => Arc::new(MemoryStore::default()),
    }
}

impl TestServer {
    pub async fn start() -> Self {
        Self::with(ServiceConfig::default()).await
    }

    /// A server with an admin account and open registration, so that tests
    /// can create as many users as they need.
    pub async fn with(config: ServiceConfig) -> Self {
        let chat = HouseholdService::new(store().await, config).await.unwrap();
        let admin = chat
            .register("admin@example.org", PASSWORD, None)
            .await
            .unwrap();
        let open = ServerSettings {
            registration: RegistrationMode::Open,
        };
        chat.update_settings(&admin.token, open).await.unwrap();
        Self::serve(chat).await
    }

    /// A server nobody has registered on yet.
    pub async fn fresh() -> Self {
        let chat = HouseholdService::new(store().await, ServiceConfig::default())
            .await
            .unwrap();
        Self::serve(chat).await
    }

    async fn serve(chat: HouseholdService) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (shutdown, stop) = oneshot::channel();
        let task = tokio::spawn(server::serve(
            listener,
            chat,
            HttpConfig::default(),
            async {
                let _ = stop.await;
            },
        ));
        Self {
            url: format!("http://{addr}"),
            ws_url: format!("ws://{addr}{}", protocol::ws::PATH),
            shutdown,
            task,
        }
    }

    /// Shuts down gracefully and waits for the server to finish.
    pub async fn stop(self) {
        self.shutdown.send(()).unwrap();
        timeout(PATIENCE, self.task)
            .await
            .expect("the server did not stop")
            .unwrap()
            .unwrap();
    }
}

/// A [`Socket`] that tests can interfere with, wrapping the real one.
#[derive(Default)]
pub struct Network {
    /// Refuses new connections while set.
    offline: AtomicBool,
    /// Loses everything the server sends while set.
    deaf: Arc<AtomicBool>,
    /// Every frame the core has sent.
    sent: Arc<Mutex<Vec<ClientMsg>>>,
    /// Every frame the server has delivered.
    received: Arc<Mutex<Vec<ServerMsg>>>,
    /// Every frame lost while deaf.
    lost: Arc<Mutex<Vec<ServerMsg>>>,
    live: Mutex<Option<oneshot::Sender<()>>>,
}

impl Network {
    /// Cuts the current connection and refuses new ones.
    pub fn go_offline(&self) {
        self.offline.store(true, Ordering::SeqCst);
        self.cut();
    }

    pub fn go_online(&self) {
        self.offline.store(false, Ordering::SeqCst);
    }

    /// Cuts the current connection.
    pub fn cut(&self) {
        if let Some(kill) = self.live.lock().unwrap().take() {
            let _ = kill.send(());
        }
    }

    pub fn set_deaf(&self, deaf: bool) {
        self.deaf.store(deaf, Ordering::SeqCst);
    }

    pub fn sent(&self) -> Vec<ClientMsg> {
        self.sent.lock().unwrap().clone()
    }

    pub fn received(&self) -> Vec<ServerMsg> {
        self.received.lock().unwrap().clone()
    }

    pub fn lost(&self) -> Vec<ServerMsg> {
        self.lost.lock().unwrap().clone()
    }
}

struct TestSocket(Arc<Network>);

impl Socket for TestSocket {
    fn connect(&self, url: String) -> BoxFuture<'static, Result<SocketConnection>> {
        let network = self.0.clone();
        Box::pin(async move {
            if network.offline.load(Ordering::SeqCst) {
                return Err(PlatformError::Network("offline".into()));
            }
            let real = NativeSocket.connect(url).await?;
            let (outgoing, mut from_core) = unbounded::<String>();
            let (to_core, incoming) = unbounded();
            let (kill, mut killed) = oneshot::channel();
            *network.live.lock().unwrap() = Some(kill);

            let deaf = network.deaf.clone();
            let sent = network.sent.clone();
            let received = network.received.clone();
            let lost = network.lost.clone();
            let SocketConnection {
                outgoing: to_server,
                incoming: mut from_server,
            } = real;
            let forward = |to: &UnboundedSender<SocketEvent>, event| {
                let _ = to.unbounded_send(event);
            };
            tokio::spawn(async move {
                loop {
                    tokio::select! {
                        // Also fires when a newer connection replaces `live`.
                        _ = &mut killed => break,
                        text = from_core.next() => {
                            let Some(text) = text else { return };
                            sent.lock().unwrap().push(serde_json::from_str(&text).unwrap());
                            let _ = to_server.unbounded_send(text);
                        }
                        event = from_server.next() => match event {
                            Some(SocketEvent::Text(text)) => {
                                let frame = serde_json::from_str(&text).unwrap();
                                if deaf.load(Ordering::SeqCst) {
                                    lost.lock().unwrap().push(frame);
                                } else {
                                    received.lock().unwrap().push(frame);
                                    forward(&to_core, SocketEvent::Text(text));
                                }
                            }
                            Some(closed) => {
                                forward(&to_core, closed);
                                return;
                            }
                            None => break,
                        },
                    }
                }
                forward(&to_core, SocketEvent::Closed(None));
            });
            Ok(SocketConnection { outgoing, incoming })
        })
    }
}

struct Watch(watch::Sender<ViewModel>);

impl Observer for Watch {
    fn changed(&self, vm: ViewModel) {
        self.0.send_replace(vm);
    }
}

/// A real core wired to the native platform implementations.
pub struct Client {
    pub app: App,
    pub network: Arc<Network>,
    views: watch::Receiver<ViewModel>,
}

pub fn client_config(server: &TestServer) -> Config {
    Config {
        backoff_base: Duration::from_millis(20),
        backoff_max: Duration::from_millis(100),
        ..Config::new(&server.url)
    }
}

impl Client {
    pub fn new(config: Config) -> Self {
        let network = Arc::new(Network::default());
        let secrets = Secrets::default();
        let app = App::new(
            Deps {
                http: Arc::new(NativeHttp::new().unwrap()),
                socket: Arc::new(TestSocket(network.clone())),
                storage: Arc::new(secrets.clone()),
                keychain: Arc::new(secrets),
                clock: Arc::new(NativeClock),
                spawner: Arc::new(TokioSpawner(tokio::runtime::Handle::current())),
            },
            config,
        );
        let (tx, views) = watch::channel(ViewModel::default());
        app.subscribe(Arc::new(Watch(tx)));
        Self {
            app,
            network,
            views,
        }
    }

    /// Signs in and waits for the first channel to load.
    pub async fn sign_in(server: &TestServer, name: &str) -> Self {
        let mut client = Self::new(client_config(server));
        client.app.dispatch(Event::Register {
            email: format!("{name}@example.org"),
            password: PASSWORD.to_owned(),
        });
        client
            .wait("sign in", |vm| {
                vm.connection == ConnectionState::Online
                    && vm.selected_channel.is_some()
                    && !vm.loading
            })
            .await;
        client.fill_in_profile(name).await;
        client
    }

    /// Goes through the wizard with `name` as the handle.
    async fn fill_in_profile(&mut self, name: &str) {
        self.wait("be welcomed", |vm| {
            step(vm) == Some(OnboardingStep::Welcome)
        })
        .await;
        self.app.dispatch(Event::OnboardingNext);
        self.app.dispatch(details(Some(name), None));
        self.wait("claim the handle", |vm| {
            step(vm) == Some(OnboardingStep::Name)
        })
        .await;
        self.app.dispatch(details(None, Some(name)));
        self.wait("give a name", |vm| step(vm) == Some(OnboardingStep::Region))
            .await;
        for _ in 0..3 {
            self.app.dispatch(Event::OnboardingSkip);
        }
        self.app.dispatch(Event::OnboardingNext);
        self.wait("enter the app", |vm| vm.onboarding.is_none())
            .await;
    }

    /// Waits until the view model satisfies `ready` and returns it.
    pub async fn wait(&mut self, what: &str, ready: impl Fn(&ViewModel) -> bool) -> ViewModel {
        let result = timeout(PATIENCE, self.views.wait_for(|vm| ready(vm))).await;
        match result {
            Ok(Ok(vm)) => vm.clone(),
            _ => panic!("timed out waiting to {what}; view: {:#?}", self.app.view()),
        }
    }

    pub fn send(&self, text: &str) {
        let channel = self.app.view().selected_channel.unwrap();
        self.app.dispatch(Event::SendMessage {
            channel,
            text: text.to_owned(),
        });
    }

    /// Waits until the view holds exactly these confirmed messages, in order.
    pub async fn wait_for_messages(&mut self, expected: &[(&str, u64)]) -> ViewModel {
        self.wait(&format!("show {expected:?}"), |vm| {
            vm.messages.len() == expected.len()
                && vm
                    .messages
                    .iter()
                    .zip(expected)
                    .all(|(m, &(text, seq))| m.text == text && m.seq == Some(seq))
        })
        .await
    }
}
