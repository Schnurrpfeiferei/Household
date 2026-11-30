use std::time::Duration;

use futures::{SinkExt, StreamExt};
use platform::{
    BoxFuture, PlatformError, Result, Socket, SocketConnection, SocketEvent, UnboundedReceiver,
    UnboundedSender, unbounded,
};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);

/// WebSockets over tokio-tungstenite. Must be polled on a tokio runtime.
#[derive(Clone, Copy, Default)]
pub struct NativeSocket;

impl Socket for NativeSocket {
    fn connect(&self, url: String) -> BoxFuture<'static, Result<SocketConnection>> {
        crate::install_tls_provider();
        Box::pin(async move {
            let (stream, _response) = tokio_tungstenite::connect_async(url)
                .await
                .map_err(|e| PlatformError::Network(e.to_string()))?;
            let (outgoing, from_core) = unbounded();
            let (to_core, incoming) = unbounded();
            tokio::spawn(pump(stream, from_core, to_core));
            Ok(SocketConnection { outgoing, incoming })
        })
    }
}

/// Moves frames between the socket and the channels until either side closes.
async fn pump(
    mut stream: WebSocketStream<MaybeTlsStream<TcpStream>>,
    mut from_core: UnboundedReceiver<String>,
    to_core: UnboundedSender<SocketEvent>,
) {
    let reason = loop {
        tokio::select! {
            outgoing = from_core.next() => match outgoing {
                Some(text) => {
                    if let Err(e) = stream.send(Message::text(text)).await {
                        break Some(e.to_string());
                    }
                }
                // The core dropped the connection.
                None => {
                    let _ = tokio::time::timeout(CLOSE_TIMEOUT, stream.close(None)).await;
                    return;
                }
            },
            incoming = stream.next() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    let event = SocketEvent::Text(text.as_str().to_owned());
                    if to_core.unbounded_send(event).is_err() {
                        return;
                    }
                }
                Some(Ok(Message::Close(frame))) => {
                    break frame.map(|f| f.reason.as_str().to_owned());
                }
                // Pings are answered by tungstenite; binary frames are unused.
                Some(Ok(_)) => {}
                Some(Err(e)) => break Some(e.to_string()),
                None => break None,
            },
        }
    };
    let _ = to_core.unbounded_send(SocketEvent::Closed(reason));
}
