//! The real application, served on a loopback port, and real cores talking to
//! it over HTTP.

use std::sync::Arc;
use std::time::Duration;

use app::HouseholdService;
use app_core::{App, Config, ConnectionState, Deps, Event, Observer, OnboardingStep, ViewModel};
use laravel::Application;
use platform::memory::MemoryStore as Secrets;
use platform_native::{NativeClock, NativeHttp, TokioSpawner};
use protocol::rest::{RegistrationMode, ServerSettings};
use tokio::net::TcpListener;
use tokio::sync::watch;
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
    serving: JoinHandle<()>,
}

impl TestServer {
    /// A server with an admin account and open registration, so that tests
    /// can create as many users as they need.
    pub async fn start(app: Application) -> Self {
        let chat = app.resolve::<HouseholdService>().await;
        let admin = chat
            .register("admin@example.org", PASSWORD, None)
            .await
            .unwrap();
        let open = ServerSettings {
            registration: RegistrationMode::Open,
        };
        chat.update_settings(&admin.token, open).await.unwrap();
        Self::serve(app).await
    }

    /// A server nobody has registered on yet.
    pub async fn fresh(app: Application) -> Self {
        Self::serve(app).await
    }

    async fn serve(app: Application) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let router = app.into_router();
        let serving = tokio::spawn(async move {
            laravel::axum::serve(listener, router).await.unwrap();
        });
        Self {
            url: format!("http://{addr}"),
            serving,
        }
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.serving.abort();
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
    views: watch::Receiver<ViewModel>,
}

pub fn client_config(server: &TestServer) -> Config {
    Config {
        poll_interval: Duration::from_millis(100),
        backoff_base: Duration::from_millis(20),
        backoff_max: Duration::from_millis(100),
        ..Config::new(&server.url)
    }
}

impl Client {
    pub fn new(config: Config) -> Self {
        let secrets = Secrets::default();
        let app = App::new(
            Deps {
                http: Arc::new(NativeHttp::new().unwrap()),
                storage: Arc::new(secrets.clone()),
                keychain: Arc::new(secrets),
                clock: Arc::new(NativeClock),
                spawner: Arc::new(TokioSpawner(tokio::runtime::Handle::current())),
            },
            config,
        );
        let (tx, views) = watch::channel(ViewModel::default());
        app.subscribe(Arc::new(Watch(tx)));
        Self { app, views }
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
