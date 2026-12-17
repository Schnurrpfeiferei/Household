//! The Hub's side (#281): instances register, prove their domain and sign
//! every call; the Hub admin bans them. Game features hang off [`HubCaller`]
//! in the files next to this one.
//!
//! All calls arrive through [`HouseholdService::hub_call`], from the HTTP
//! route or, when this server is its own Hub, straight from the instance side,
//! so both take the same checks.

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::hub::signing;
use crate::import::fetch::{Reach, fetch_text};
use crate::protocol::hub::{
    HubInstancesResponse, InstanceStatus, LEAVE, LinkPlayer, LinkedPlayer, MAX_BAN_REASON_CHARS,
    MAX_CLOCK_SKEW_MS, MAX_INSTANCE_NAME_CHARS, MAX_NONCE_CHARS, MAX_PUBLIC_NAME_CHARS, PLAYER,
    PlayerRef, REGISTER, RegisterInstance, Registered, STATUS, VERIFY, WELL_KNOWN_PATH,
};
use crate::repositories::StoredInstance;

use super::{HouseholdService, Result, ServiceError, new_token, normalize_email, now_ms};

/// What the server knows about the Hub from its settings.
#[derive(Debug, Clone, Default)]
pub struct HubSettings {
    /// This server is a Hub.
    pub enabled: bool,
    /// The Hub an admin is offered when connecting; may be empty.
    pub default_url: String,
    /// The domain check may use plain `http` and this machine. Tests only.
    pub allow_http: bool,
    /// This server's own address (`APP_URL`).
    pub app_url: String,
}

/// A call to the Hub as it arrived: the method, the signature headers and the
/// body exactly as sent.
#[derive(Debug, Clone, Default)]
pub struct HubCall {
    pub method: String,
    pub instance: Option<String>,
    pub time: Option<String>,
    pub nonce: Option<String>,
    pub signature: Option<String>,
    pub body: Vec<u8>,
}

/// An instance whose call is signed, with the time the Hub took it.
pub struct HubCaller {
    pub instance: StoredInstance,
    /// The key that signed the call.
    pub key: String,
    pub now_ms: u64,
}

impl HubCaller {
    /// Ranked play is for instances out of probation.
    pub fn require_ranked(&self) -> Result<()> {
        if self.instance.ranked(self.now_ms) {
            Ok(())
        } else {
            Err(ServiceError::NotRanked)
        }
    }
}

/// Reads a call's body as `T`.
pub(super) fn parse<T: DeserializeOwned>(body: &[u8]) -> Result<T> {
    serde_json::from_slice(body).map_err(|_| ServiceError::BadRequest)
}

/// An answer as JSON.
pub(super) fn answer<T: Serialize>(value: &T) -> Result<serde_json::Value> {
    serde_json::to_value(value).map_err(|_| ServiceError::Internal)
}

/// A host name, with a port only where plain `http` is allowed: letters,
/// digits, dots and dashes, with at least one dot.
fn normalize_domain(domain: &str, allow_http: bool) -> Result<String> {
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    let (host, port) = match domain.rsplit_once(':') {
        Some((host, port)) if allow_http => (host, Some(port)),
        Some(_) => return Err(ServiceError::InvalidSetting),
        None => (domain.as_str(), None),
    };
    let host_ok = (1..=253).contains(&host.len())
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && !host.starts_with(['.', '-'])
        && !host.ends_with('-')
        && !host.contains("..")
        && (host.contains('.') || allow_http);
    let port_ok = port.is_none_or(|p| p.parse::<u16>().is_ok_and(|p| p > 0));
    if host_ok && port_ok {
        Ok(domain)
    } else {
        Err(ServiceError::InvalidSetting)
    }
}

fn instance_name(name: &str) -> Result<String> {
    let name = name.trim();
    let length = name.chars().count();
    if (1..=MAX_INSTANCE_NAME_CHARS).contains(&length) && !name.chars().any(char::is_control) {
        Ok(name.to_owned())
    } else {
        Err(ServiceError::InvalidName)
    }
}

/// A public name: 1 to 30 characters, no control characters.
pub(super) fn public_name(name: &str) -> Result<String> {
    let name = name.trim();
    let length = name.chars().count();
    if (1..=MAX_PUBLIC_NAME_CHARS).contains(&length) && !name.chars().any(char::is_control) {
        Ok(name.to_owned())
    } else {
        Err(ServiceError::InvalidName)
    }
}

/// Eight letters and digits that are easy to read out: no 0, O, 1 or I.
fn friend_code() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut bytes = [0_u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        bytes = *crate::protocol::Uuid::new_v4()
            .as_bytes()
            .first_chunk()
            .unwrap_or(&[0; 8]);
    }
    bytes
        .iter()
        .map(|b| ALPHABET[usize::from(*b) % ALPHABET.len()] as char)
        .collect()
}

pub(super) fn status_of(instance: &StoredInstance, now: u64) -> InstanceStatus {
    InstanceStatus {
        instance: instance.id,
        domain: instance.domain.clone(),
        name: instance.name.clone(),
        verified: instance.verified_at_ms.is_some(),
        probation_until_ms: instance.probation_until_ms(),
        ranked: instance.ranked(now),
    }
}

impl HouseholdService {
    /// Takes one call to the Hub. A server that is not a Hub answers as for a
    /// path that does not exist.
    pub async fn hub_call(&self, call: HubCall) -> Result<serde_json::Value> {
        if !self.config.hub.enabled {
            return Err(ServiceError::NotFound);
        }
        if call.method == REGISTER {
            let request: RegisterInstance = parse(&call.body)?;
            return answer(&self.hub_register(request).await?);
        }
        let caller = self.hub_authenticate(&call).await?;
        self.hub_dispatch(&caller, &call.method, &call.body).await
    }

    async fn hub_dispatch(
        &self,
        caller: &HubCaller,
        method: &str,
        body: &[u8],
    ) -> Result<serde_json::Value> {
        match method {
            VERIFY => answer(&self.hub_verify(caller).await?),
            STATUS => answer(&status_of(&caller.instance, caller.now_ms)),
            PLAYER => {
                let request: LinkPlayer = parse(body)?;
                let name = public_name(&request.name)?;
                let code = friend_code();
                let player = self
                    .store
                    .hub_link_player(
                        caller.instance.id,
                        request.player,
                        &name,
                        &code,
                        request.share_stats,
                    )
                    .await?;
                answer(&LinkedPlayer {
                    id: player.id,
                    friend_code: player.friend_code,
                })
            }
            LEAVE => {
                let request: PlayerRef = parse(body)?;
                self.store
                    .hub_remove_player(caller.instance.id, request.player)
                    .await?;
                answer(&serde_json::json!({}))
            }
            _ => {
                if let Some(answer) = self.hub_pvp_call(caller, method, body).await? {
                    return Ok(answer);
                }
                if let Some(answer) = self.hub_league_call(caller, method, body).await? {
                    return Ok(answer);
                }
                if let Some(answer) = self.hub_social_call(caller, method, body).await? {
                    return Ok(answer);
                }
                if let Some(answer) = self.hub_world_call(caller, method, body).await? {
                    return Ok(answer);
                }
                Err(ServiceError::NotFound)
            }
        }
    }

    async fn hub_register(&self, request: RegisterInstance) -> Result<Registered> {
        let allow_http = self.config.hub.allow_http;
        let domain = normalize_domain(&request.domain, allow_http)?;
        let email = normalize_email(&request.email)?;
        let name = instance_name(&request.name)?;
        if !signing::valid_public_key(&request.public_key) {
            return Err(ServiceError::BadRequest);
        }
        if !self.hub_registrations.allow(domain.clone()) {
            return Err(ServiceError::RateLimited);
        }
        if self.store.hub_banned(&domain, &email).await? {
            return Err(ServiceError::InstanceBanned);
        }
        let challenge = new_token();
        let instance = self
            .store
            .hub_register(&domain, &email, &name, &request.public_key, &challenge)
            .await?;
        Ok(Registered {
            instance,
            challenge,
        })
    }

    /// Checks the signature, time and nonce of a call, and that its instance
    /// is not banned. The domain check may be signed with a key that waits for
    /// it; every other call needs the instance's own key.
    async fn hub_authenticate(&self, call: &HubCall) -> Result<HubCaller> {
        let bad = || ServiceError::BadSignature;
        let id: u64 = call
            .instance
            .as_deref()
            .and_then(|v| v.parse().ok())
            .ok_or_else(bad)?;
        let time: u64 = call
            .time
            .as_deref()
            .and_then(|v| v.parse().ok())
            .ok_or_else(bad)?;
        let nonce = call.nonce.as_deref().ok_or_else(bad)?;
        let signature = call.signature.as_deref().ok_or_else(bad)?;
        if nonce.is_empty()
            || nonce.len() > MAX_NONCE_CHARS
            || !nonce.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(bad());
        }
        let now = now_ms();
        if now.abs_diff(time) > MAX_CLOCK_SKEW_MS {
            return Err(bad());
        }
        let instance = self.store.hub_instance(id).await?.ok_or_else(bad)?;
        let mut keys: Vec<&String> = Vec::new();
        if call.method == VERIFY
            && let Some(pending) = &instance.pending_key
        {
            keys.push(pending);
        }
        if let Some(key) = &instance.public_key {
            keys.push(key);
        }
        let key = keys
            .into_iter()
            .find(|key| signing::verify(key, &call.method, time, nonce, &call.body, signature))
            .cloned()
            .ok_or_else(bad)?;
        if instance.banned {
            return Err(ServiceError::InstanceBanned);
        }
        if !self.hub_calls.allow(id) {
            return Err(ServiceError::RateLimited);
        }
        if !self.store.hub_use_nonce(id, nonce).await? {
            return Err(bad());
        }
        Ok(HubCaller {
            instance,
            key,
            now_ms: now,
        })
    }

    /// Reads the challenge from the instance's domain. Passing makes the key
    /// that signed this call the instance's key.
    async fn hub_verify(&self, caller: &HubCaller) -> Result<InstanceStatus> {
        let instance = &caller.instance;
        if !instance.local {
            let allow_http = self.config.hub.allow_http;
            let scheme = if allow_http { "http" } else { "https" };
            let url = format!("{scheme}://{}{WELL_KNOWN_PATH}", instance.domain);
            let reach = Reach {
                allow_loopback: allow_http,
            };
            let served = fetch_text(&url, reach, 1024).await;
            if served.as_deref().map(str::trim) != Some(instance.challenge.as_str()) {
                return Err(ServiceError::DomainCheckFailed);
            }
        }
        self.store
            .hub_mark_verified(instance.id, &caller.key)
            .await?;
        let updated = self
            .store
            .hub_instance(instance.id)
            .await?
            .ok_or(ServiceError::Internal)?;
        Ok(status_of(&updated, now_ms()))
    }

    /// Registers this server with itself as the Hub's own instance, verified
    /// and with no probation. For a friends-only server that is its own Hub.
    pub(super) async fn hub_register_local(&self, name: &str, public_key: &str) -> Result<u64> {
        if !self.config.hub.enabled {
            return Err(ServiceError::HubUnavailable);
        }
        let domain = self.local_domain();
        Ok(self
            .store
            .hub_register_local(&domain, &instance_name(name)?, public_key)
            .await?)
    }

    /// This server's host, from `APP_URL`.
    pub(super) fn local_domain(&self) -> String {
        let url = &self.config.hub.app_url;
        let rest = url.split_once("://").map_or(url.as_str(), |(_, rest)| rest);
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        if host.is_empty() {
            "localhost".to_owned()
        } else {
            host.to_ascii_lowercase()
        }
    }

    /// Every instance, for the Hub admin. Anyone else gets
    /// [`ServiceError::NotFound`], as on a server that is not a Hub.
    pub async fn hub_instances(&self, token: &str) -> Result<HubInstancesResponse> {
        self.require_admin(token).await?;
        if !self.config.hub.enabled {
            return Err(ServiceError::NotFound);
        }
        Ok(HubInstancesResponse {
            instances: self.store.hub_instances().await?,
        })
    }

    /// Bans an instance with a reason, or lifts the ban with none.
    pub async fn hub_set_ban(&self, token: &str, id: u64, reason: Option<&str>) -> Result<()> {
        self.require_admin(token).await?;
        if !self.config.hub.enabled {
            return Err(ServiceError::NotFound);
        }
        let reason = match reason.map(str::trim) {
            Some(r) if r.is_empty() || r.chars().count() > MAX_BAN_REASON_CHARS => {
                return Err(ServiceError::InvalidSetting);
            }
            other => other,
        };
        if self.store.hub_set_ban(id, reason).await? {
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domains_are_host_names() {
        assert_eq!(
            normalize_domain(" Home.Example.org. ", false).unwrap(),
            "home.example.org"
        );
        for bad in [
            "",
            "localhost",
            "http://a.b",
            "a.b/x",
            "a..b",
            "-a.b",
            "a.b:80",
            "a b.c",
        ] {
            assert!(normalize_domain(bad, false).is_err(), "{bad}");
        }
        assert_eq!(
            normalize_domain("127.0.0.1:8080", true).unwrap(),
            "127.0.0.1:8080"
        );
        assert!(normalize_domain("a.b:0", true).is_err());
    }
}
