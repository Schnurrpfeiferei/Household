//! The instance's side of the Hub (#282): the admin connects the server to a
//! Hub, and people opt in one by one. Every call to the Hub goes through
//! [`HouseholdService::hub_send`], which signs it with the instance's key.
//! When the server is its own Hub the call skips HTTP and takes the Hub's
//! checks straight away.

use std::time::Duration;

use laravel::http::client;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::hub::signing;
use crate::protocol::hub::{
    HEADER_INSTANCE, HEADER_NONCE, HEADER_SIGNATURE, HEADER_TIME, InstanceStatus, LEAVE,
    LinkPlayer, LinkedPlayer, PLAYER, PlayerRef, REGISTER, RegisterInstance, Registered, STATUS,
    VERIFY, hub_call_path,
};
use crate::protocol::online::{ConnectHub, HubConnection, JoinOnline, OnlineResponse};
use crate::protocol::{ApiError, Uuid};
use crate::repositories::{OnlinePerson, StoredConnection};

use super::hub::public_name;
use super::{HouseholdService, HubCall, Result, Secret, ServiceError, now_ms};

/// The name of the instance's signing key among the server's secrets.
const KEY_SECRET: &str = "hub_signing_key";
/// How long the Hub may take to answer.
const HUB_TIME: Duration = Duration::from_secs(20);

impl HouseholdService {
    /// Sends a signed call to the Hub and reads its answer. A refusal of the
    /// Hub comes back as [`ServiceError::HubRefused`] with the Hub's code, or
    /// as the Hub's own error when the server is its own Hub.
    pub(super) async fn hub_send<B: Serialize, R: DeserializeOwned>(
        &self,
        method: &str,
        body: &B,
    ) -> Result<R> {
        let connection = self
            .store
            .online_connection()
            .await?
            .ok_or(ServiceError::HubUnavailable)?;
        let key = self
            .secret(KEY_SECRET)
            .await?
            .ok_or(ServiceError::HubUnavailable)?;
        let body = serde_json::to_vec(body).map_err(|_| ServiceError::Internal)?;
        let time = now_ms();
        let nonce = Uuid::new_v4().simple().to_string();
        let signature = signing::sign(key.expose(), method, time, &nonce, &body)
            .ok_or(ServiceError::HubUnavailable)?;
        if connection.url.is_empty() {
            let answer = self
                .hub_call(HubCall {
                    method: method.to_owned(),
                    instance: Some(connection.instance_id.to_string()),
                    time: Some(time.to_string()),
                    nonce: Some(nonce),
                    signature: Some(signature),
                    body,
                })
                .await?;
            return serde_json::from_value(answer).map_err(|_| ServiceError::Internal);
        }
        let request = client::post(format!("{}{}", connection.url, hub_call_path(method)))
            .header(HEADER_INSTANCE, connection.instance_id.to_string())
            .header(HEADER_TIME, time.to_string())
            .header(HEADER_NONCE, nonce)
            .header(HEADER_SIGNATURE, signature)
            .body(body, "application/json");
        read_answer(request.timeout(HUB_TIME).await).await
    }

    /// The connection, for the admin. Anyone else gets
    /// [`ServiceError::NotFound`].
    pub async fn hub_connection(&self, token: &str) -> Result<HubConnection> {
        self.require_admin(token).await?;
        self.connection_view().await
    }

    async fn connection_view(&self) -> Result<HubConnection> {
        let connection = self.store.online_connection().await?;
        let status = match &connection {
            Some(_) => self
                .hub_send::<_, InstanceStatus>(STATUS, &serde_json::json!({}))
                .await
                .ok(),
            None => None,
        };
        Ok(HubConnection {
            connected: connection.is_some(),
            url: connection
                .as_ref()
                .map(|c| c.url.clone())
                .filter(|url| !url.is_empty()),
            default_url: self.config.hub.default_url.clone(),
            can_be_own_hub: self.config.hub.enabled,
            status,
        })
    }

    /// Connects the server to a Hub with a new key, and runs the domain check
    /// once. A check that does not pass yet leaves the server connected but
    /// unverified; the admin runs it again with [`Self::verify_hub`].
    pub async fn connect_hub(&self, token: &str, request: ConnectHub) -> Result<HubConnection> {
        self.require_admin(token).await?;
        if self.secrets.is_none() {
            return Err(ServiceError::SecretsKeyMissing);
        }
        let (secret, public) = signing::new_key_pair().ok_or(ServiceError::Internal)?;
        let url = request
            .url
            .as_deref()
            .map(str::trim)
            .filter(|url| !url.is_empty());
        let connection = match url {
            None => {
                let instance = self.hub_register_local(&request.name, &public).await?;
                StoredConnection {
                    url: String::new(),
                    instance_id: instance,
                    challenge: String::new(),
                }
            }
            Some(url) => {
                let url = self.hub_url(url)?;
                let register = RegisterInstance {
                    domain: request.domain.clone().unwrap_or_default(),
                    email: request.email.clone().unwrap_or_default(),
                    name: request.name.clone(),
                    public_key: public,
                };
                let request = client::post(format!("{url}{}", hub_call_path(REGISTER)))
                    .json(&register)
                    .timeout(HUB_TIME);
                let registered: Registered = read_answer(request.await).await?;
                StoredConnection {
                    url,
                    instance_id: registered.instance,
                    challenge: registered.challenge,
                }
            }
        };
        self.store_secret(KEY_SECRET, Secret::new(secret.to_string()))
            .await?;
        self.store.clear_online_connection().await?;
        self.store.set_online_connection(&connection).await?;
        if let Err(error) = self
            .hub_send::<_, InstanceStatus>(VERIFY, &serde_json::json!({}))
            .await
        {
            tracing::info!(%error, "the Hub's domain check did not pass yet");
        }
        self.connection_view().await
    }

    /// Whether `SECRETS_KEY` is set, which connecting needs.
    pub fn secrets_key_set(&self) -> bool {
        self.secrets.is_some()
    }

    /// Runs the domain check again. Its failure is the answer.
    pub async fn verify_hub(&self, token: &str) -> Result<HubConnection> {
        self.require_admin(token).await?;
        self.hub_send::<_, InstanceStatus>(VERIFY, &serde_json::json!({}))
            .await?;
        self.connection_view().await
    }

    /// Disconnects. Nothing is sent to the Hub any more, and the people who
    /// opted in must opt in again at the next Hub.
    pub async fn disconnect_hub(&self, token: &str) -> Result<HubConnection> {
        self.require_admin(token).await?;
        self.store.clear_online_connection().await?;
        self.clear_secret(KEY_SECRET).await?;
        self.connection_view().await
    }

    /// What `/.well-known/household-hub` serves: the Hub's challenge.
    pub async fn hub_challenge(&self) -> Result<Option<String>> {
        Ok(self
            .store
            .online_connection()
            .await?
            .map(|c| c.challenge)
            .filter(|c| !c.is_empty()))
    }

    /// A Hub's address: `https` (or `http` where allowed), no user or
    /// password, no trailing slash.
    fn hub_url(&self, text: &str) -> Result<String> {
        let url = url::Url::parse(text).map_err(|_| ServiceError::InvalidSetting)?;
        let scheme_ok =
            url.scheme() == "https" || (self.config.hub.allow_http && url.scheme() == "http");
        if !scheme_ok
            || url.host().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
        {
            return Err(ServiceError::InvalidSetting);
        }
        Ok(url.as_str().trim_end_matches('/').to_owned())
    }

    /// The person's opt-in.
    pub async fn online(&self, token: &str) -> Result<OnlineResponse> {
        let user = self.authenticate(token).await?;
        let available = self.store.online_connection().await?.is_some();
        let person = self.store.online_person(user.id).await?;
        Ok(OnlineResponse {
            available,
            opted_in: person.is_some(),
            share_stats: person.as_ref().is_some_and(|p| p.share_stats),
            public_name: person.as_ref().map(|p| p.public_name.clone()),
            friend_code: person.map(|p| p.friend_code),
        })
    }

    /// Opts the person in under a public name, or changes it.
    pub async fn join_online(&self, token: &str, request: JoinOnline) -> Result<OnlineResponse> {
        let user = self.authenticate(token).await?;
        let name = public_name(&request.public_name)?;
        let linked: LinkedPlayer = self
            .hub_send(
                PLAYER,
                &LinkPlayer {
                    player: user.id.0,
                    name: name.clone(),
                    share_stats: request.share_stats,
                },
            )
            .await?;
        self.store
            .set_online_person(&OnlinePerson {
                user: user.id,
                public_name: name,
                share_stats: request.share_stats,
                hub_player: linked.id,
                friend_code: linked.friend_code,
            })
            .await?;
        self.online(token).await
    }

    /// Opts the person out: the Hub forgets them. Opting out works even when
    /// the Hub cannot be reached, so nothing more is sent.
    pub async fn leave_online(&self, token: &str) -> Result<OnlineResponse> {
        let user = self.authenticate(token).await?;
        if self.store.online_person(user.id).await?.is_some()
            && let Err(error) = self
                .hub_send::<_, serde_json::Value>(LEAVE, &PlayerRef { player: user.id.0 })
                .await
        {
            tracing::warn!(%error, "the Hub could not be told that a person left");
        }
        self.store.remove_online_person(user.id).await?;
        self.online(token).await
    }
}

/// The Hub's answer as `R`, or its refusal.
async fn read_answer<R: DeserializeOwned>(
    sent: std::result::Result<client::Response, client::Error>,
) -> Result<R> {
    let response = sent.map_err(|error| {
        tracing::info!(%error, "the Hub could not be reached");
        ServiceError::HubUnavailable
    })?;
    if response.successful() {
        return response.json().map_err(|_| ServiceError::HubUnavailable);
    }
    match response.json::<ApiError>() {
        Ok(error) => Err(ServiceError::HubRefused {
            code: error.code,
            message: error.message,
        }),
        Err(_) => Err(ServiceError::HubUnavailable),
    }
}
