use std::time::Duration;

use platform::{BoxFuture, Http, HttpRequest, HttpResponse, Method, PlatformError, Result};

const TIMEOUT: Duration = Duration::from_secs(20);

/// HTTP over reqwest. Requests must be polled on a tokio runtime.
#[derive(Clone)]
pub struct NativeHttp {
    client: reqwest::Client,
}

impl NativeHttp {
    pub fn new() -> Result<Self> {
        crate::install_tls_provider();
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .build()
            .map_err(network)?;
        Ok(Self { client })
    }
}

fn network(error: reqwest::Error) -> PlatformError {
    PlatformError::Network(error.to_string())
}

impl Http for NativeHttp {
    fn send(&self, request: HttpRequest) -> BoxFuture<'static, Result<HttpResponse>> {
        let method = match request.method {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT,
            Method::Delete => reqwest::Method::DELETE,
        };
        let mut builder = self.client.request(method, request.url);
        if let Some(token) = request.bearer {
            builder = builder.bearer_auth(token);
        }
        if let Some(body) = request.json_body {
            builder = builder
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body);
        }
        Box::pin(async move {
            let response = builder.send().await.map_err(network)?;
            let status = response.status().as_u16();
            let body = response.text().await.map_err(network)?;
            Ok(HttpResponse { status, body })
        })
    }
}
