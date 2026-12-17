//! Loads a page for an import without letting a link reach the server's own
//! network. Every address a link names, and every address a redirect leads to,
//! is looked up here, refused unless it is public, and then connected to by
//! that very address, so that a second lookup cannot give another answer.
//! Time and size are limited, and the server's proxy settings are not used,
//! because a proxy would look the name up itself.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::{Duration, Instant};

use laravel::http::client::reqwest::{self, Url, redirect};

use crate::protocol::import::ImportFailure;

/// The most redirects followed.
const MAX_REDIRECTS: usize = 5;
/// The most bytes read from a page.
pub const MAX_PAGE_BYTES: usize = 2 * 1024 * 1024;
/// The time for the whole load, redirects included.
const TOTAL_TIME: Duration = Duration::from_secs(20);
const CONNECT_TIME: Duration = Duration::from_secs(5);

/// A loaded page.
#[derive(Debug)]
pub struct Page {
    /// Where the page was found, after redirects.
    pub url: String,
    pub html: String,
}

/// Whether an address is one of the whole internet's, and not a local or
/// private network, a link-local address (which holds cloud metadata services),
/// a shared or reserved range, or a multicast address.
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || a == 0
        // Shared address space (carrier grade NAT).
        || (a == 100 && (64..=127).contains(&b))
        // IETF protocol assignments.
        || (a == 192 && b == 0 && c == 0)
        // Benchmarking.
        || (a == 198 && (b == 18 || b == 19))
        // Reserved, and the rest of the old class E.
        || a >= 240)
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_public_v4(v4);
    }
    let first = ip.segments()[0];
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_multicast()
        // Unique local fc00::/7, link-local fe80::/10, site-local fec0::/10.
        || (first & 0xfe00) == 0xfc00
        || (first & 0xffc0) == 0xfe80
        || (first & 0xffc0) == 0xfec0
        // Documentation 2001:db8::/32, and the discard prefix.
        || (first == 0x2001 && ip.segments()[1] == 0x0db8)
        || (first == 0x0100 && ip.segments()[1] == 0)
        // NAT64 and 6to4 carry an IPv4 address that must be public too.
        || (first == 0x0064 && ip.segments()[1] == 0xff9b && !nat64_target_public(ip))
        || (first == 0x2002 && !six_to_four_public(ip)))
}

fn nat64_target_public(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    is_public_v4(Ipv4Addr::new(
        (s[6] >> 8) as u8,
        s[6] as u8,
        (s[7] >> 8) as u8,
        s[7] as u8,
    ))
}

fn six_to_four_public(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    is_public_v4(Ipv4Addr::new(
        (s[1] >> 8) as u8,
        s[1] as u8,
        (s[2] >> 8) as u8,
        s[2] as u8,
    ))
}

/// What may be reached. Only tests and development open the loopback.
#[derive(Debug, Clone, Copy, Default)]
pub struct Reach {
    pub allow_loopback: bool,
}

impl Reach {
    fn allows(self, ip: IpAddr) -> bool {
        is_public(ip) || (self.allow_loopback && ip.is_loopback())
    }
}

/// Looks the host up. A name that resolves to even one address that is not
/// allowed is refused whole, so that a mixed answer cannot be used.
async fn resolve(url: &Url, reach: Reach) -> Result<(String, Vec<SocketAddr>), ImportFailure> {
    let port = url
        .port_or_known_default()
        .ok_or(ImportFailure::InvalidUrl)?;
    let addrs: Vec<SocketAddr> = match url.host().ok_or(ImportFailure::InvalidUrl)? {
        url::Host::Ipv4(ip) => vec![SocketAddr::new(ip.into(), port)],
        url::Host::Ipv6(ip) => vec![SocketAddr::new(ip.into(), port)],
        url::Host::Domain(name) => tokio::net::lookup_host((name, port))
            .await
            .map_err(|_| ImportFailure::FetchFailed)?
            .collect(),
    };
    if addrs.is_empty() {
        return Err(ImportFailure::FetchFailed);
    }
    if addrs.iter().any(|a| !reach.allows(a.ip())) {
        return Err(ImportFailure::AddressNotAllowed);
    }
    let host = url.host_str().ok_or(ImportFailure::InvalidUrl)?.to_owned();
    Ok((host, addrs))
}

/// An error and its causes in one line, without the address it names.
fn describe(error: &reqwest::Error) -> String {
    use std::error::Error;
    let mut text = String::new();
    let mut next: Option<&dyn Error> = Some(&error);
    while let Some(cause) = next {
        if !text.is_empty() {
            text.push_str(": ");
        }
        text.push_str(&cause.to_string());
        next = cause.source();
    }
    // reqwest puts the address into its own message.
    match error.url() {
        Some(url) => text.replace(url.as_str(), "[address]"),
        None => text,
    }
}

/// Reads and checks the address a person typed.
pub fn parse_url(text: &str) -> Result<Url, ImportFailure> {
    let url = Url::parse(text.trim()).map_err(|_| ImportFailure::InvalidUrl)?;
    check_url(&url)?;
    Ok(url)
}

fn check_url(url: &Url) -> Result<(), ImportFailure> {
    let ok = matches!(url.scheme(), "http" | "https")
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none();
    if ok {
        Ok(())
    } else {
        Err(ImportFailure::InvalidUrl)
    }
}

/// Loads the page at `text`, following up to five redirects.
pub async fn fetch_page(text: &str, reach: Reach) -> Result<Page, ImportFailure> {
    let url = parse_url(text)?;
    tokio::time::timeout(TOTAL_TIME, follow(url, reach, Instant::now()))
        .await
        .map_err(|_| ImportFailure::TimedOut)?
}

async fn follow(mut url: Url, reach: Reach, started: Instant) -> Result<Page, ImportFailure> {
    for _ in 0..=MAX_REDIRECTS {
        check_url(&url)?;
        let (host, addrs) = resolve(&url, reach).await?;
        let client = reqwest::Client::builder()
            .redirect(redirect::Policy::none())
            .no_proxy()
            .resolve_to_addrs(&host, &addrs)
            .connect_timeout(CONNECT_TIME)
            .timeout(TOTAL_TIME.saturating_sub(started.elapsed()))
            .user_agent("Household recipe import")
            .build()
            .map_err(|_| ImportFailure::FetchFailed)?;
        let mut response = client
            .get(url.clone())
            .header("accept", "text/html,application/xhtml+xml")
            .send()
            .await
            .map_err(|error| {
                // Why the connection failed (DNS, TLS, refused) is for the
                // admin's log; the address may hold anything, so it is left out.
                tracing::info!(host = %host, error = %describe(&error), "an import page could not be reached");
                if error.is_timeout() {
                    ImportFailure::TimedOut
                } else {
                    ImportFailure::FetchFailed
                }
            })?;
        let status = response.status();
        if status.is_redirection() {
            let location = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or(ImportFailure::FetchFailed)?;
            url = url.join(location).map_err(|_| ImportFailure::FetchFailed)?;
            continue;
        }
        if !status.is_success() {
            // The host and the status help the admin; the path and query may
            // hold anything and stay out of the log.
            tracing::info!(host = %host, status = status.as_u16(), "an import page was not given");
            return Err(match status.as_u16() {
                401 | 403 | 429 => ImportFailure::Blocked,
                _ => ImportFailure::FetchFailed,
            });
        }
        let kind = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("text/html")
            .to_ascii_lowercase();
        if !(kind.contains("html") || kind.contains("xml")) {
            return Err(ImportFailure::NotAPage);
        }
        if response
            .content_length()
            .is_some_and(|n| n > MAX_PAGE_BYTES as u64)
        {
            return Err(ImportFailure::TooLarge);
        }
        let mut body: Vec<u8> = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|error| {
            if error.is_timeout() {
                ImportFailure::TimedOut
            } else {
                ImportFailure::FetchFailed
            }
        })? {
            if body.len() + chunk.len() > MAX_PAGE_BYTES {
                return Err(ImportFailure::TooLarge);
            }
            body.extend_from_slice(&chunk);
        }
        return Ok(Page {
            url: url.to_string(),
            html: String::from_utf8_lossy(&body).into_owned(),
        });
    }
    Err(ImportFailure::FetchFailed)
}

/// Loads a short text, such as the domain check of the Hub (#281), with the
/// same address checks as a page, no redirects and at most `max_bytes`.
/// `None` for any failure.
pub async fn fetch_text(text: &str, reach: Reach, max_bytes: usize) -> Option<String> {
    let url = parse_url(text).ok()?;
    let load = async {
        let (host, addrs) = resolve(&url, reach).await.ok()?;
        let client = reqwest::Client::builder()
            .redirect(redirect::Policy::none())
            .no_proxy()
            .resolve_to_addrs(&host, &addrs)
            .connect_timeout(CONNECT_TIME)
            .timeout(Duration::from_secs(10))
            .user_agent("Household Hub")
            .build()
            .ok()?;
        let mut response = client.get(url.clone()).send().await.ok()?;
        if !response.status().is_success() {
            return None;
        }
        let mut body: Vec<u8> = Vec::new();
        while let Some(chunk) = response.chunk().await.ok()? {
            if body.len() + chunk.len() > max_bytes {
                return None;
            }
            body.extend_from_slice(&chunk);
        }
        String::from_utf8(body).ok()
    };
    tokio::time::timeout(Duration::from_secs(15), load)
        .await
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_addresses_pass() {
        for ip in [
            "8.8.8.8",
            "1.1.1.1",
            "93.184.216.34",
            "2606:4700:4700::1111",
            "::ffff:8.8.8.8",
        ] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "127.0.0.1",
            "10.0.0.1",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "169.254.169.254",
            "0.0.0.0",
            "100.64.0.1",
            "192.0.0.1",
            "198.18.0.1",
            "224.0.0.1",
            "240.0.0.1",
            "255.255.255.255",
            "192.0.2.1",
            "::1",
            "::",
            "fe80::1",
            "fc00::1",
            "fd12:3456::1",
            "ff02::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "2001:db8::1",
            "64:ff9b::7f00:1",
            "2002:7f00:1::",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn a_typed_address_is_checked() {
        assert!(parse_url("https://example.com/a?b=1").is_ok());
        for bad in [
            "",
            "example.com",
            "ftp://example.com",
            "file:///etc/passwd",
            "https://u:p@example.com/",
            "javascript:alert(1)",
        ] {
            assert_eq!(
                parse_url(bad).unwrap_err(),
                ImportFailure::InvalidUrl,
                "{bad}"
            );
        }
    }

    async fn refused(url: &str) -> ImportFailure {
        fetch_page(url, Reach::default()).await.unwrap_err()
    }

    #[tokio::test]
    async fn local_and_private_addresses_are_refused() {
        for url in [
            "http://127.0.0.1/",
            "http://localhost/",
            "http://[::1]/",
            "http://10.1.2.3:8080/x",
            "http://169.254.169.254/latest/meta-data/",
            "http://192.168.0.1/",
            "http://0.0.0.0/",
            "http://2130706433/",
            "http://0x7f.1/",
            "http://[::ffff:127.0.0.1]/",
        ] {
            assert_eq!(
                refused(url).await,
                ImportFailure::AddressNotAllowed,
                "{url}"
            );
        }
    }
}
