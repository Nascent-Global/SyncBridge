use std::io;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use quinn::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use rustls::client::Resumption;
use rustls::pki_types::CertificateDer;
use rustls::server::NoServerSessionStorage;
use rustls::version::TLS13;
use tokio::sync::{Mutex, mpsc};

use super::trust::{Guests, Trust};
use super::{Error, Fingerprint, Identity, Result};

/// Both sides must speak the same version.
const PROTOCOL: &[u8] = b"syncbridge/2";
/// Pairing lets strangers knock, so it's kept completely apart from everything else.
pub(super) const BY_CODE: &[u8] = b"syncbridge-pair-code/1";
pub(super) const BY_NUMBER: &[u8] = b"syncbridge-pair-number/1";

/// How long to wait for a device to answer.
const PATIENCE: Duration = Duration::from_secs(5);

/// Pairing lets strangers in, so they may not take much. What two devices say while pairing fits in
/// far less than this, and the rest isn't even received.
const PAIRING_WINDOW: u32 = 16 * 1024;
/// The most connections a pairing node has at once, with those that are still being set up. More
/// are refused.
const PAIRING_CONNECTIONS: usize = 128;

/// Closing a QUIC connection carries a number that says why. This one is for every ordinary reason,
/// like quitting, and also what older versions always send. QUIC itself uses it too, when a program
/// lets go of a connection without a word.
pub(super) const GOODBYE: u32 = 0;
/// Someone disconnected the two devices. Only `Link::disconnect` sends this.
const FORGOTTEN: u32 = 1;

/// This computer's address on the local network.
pub fn local_address() -> io::Result<IpAddr> {
    // Nothing is sent. This only asks the system which address it would use to get out.
    let socket = UdpSocket::bind(("0.0.0.0", 0))?;
    socket.connect(("192.0.2.1", 9))?;
    Ok(socket.local_addr()?.ip())
}

/// This device on the network. It can connect to others and be connected to.
pub struct Node {
    endpoint: quinn::Endpoint,
    arrivals: Mutex<mpsc::Receiver<Connection>>,
    /// Whether closing means that this device forgets the others.
    is_forgetting: Arc<AtomicBool>,
}

impl Node {
    /// Must be called from a Tokio runtime. Use port 0 to let the system pick one.
    pub fn open(
        address: SocketAddr,
        identity: &Identity,
        trusted: Vec<Fingerprint>,
    ) -> Result<Self> {
        Self::open_as(address, identity, Guests::Only(trusted), PROTOCOL, false)
    }

    pub(super) fn open_for_pairing(
        address: SocketAddr,
        identity: &Identity,
        guests: Guests,
        way: &[u8],
    ) -> Result<Self> {
        Self::open_as(address, identity, guests, way, true)
    }

    fn open_as(
        address: SocketAddr,
        identity: &Identity,
        guests: Guests,
        protocol: &[u8],
        is_for_pairing: bool,
    ) -> Result<Self> {
        let crypto = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let trust = Arc::new(Trust {
            guests,
            algorithms: crypto.signature_verification_algorithms,
        });
        let certificate = vec![identity.certificate.clone()];

        // Remembered sessions would skip the trust check, so they're off on both sides.
        let mut server = rustls::ServerConfig::builder_with_provider(crypto.clone())
            .with_protocol_versions(&[&TLS13])
            .map_err(io::Error::other)?
            .with_client_cert_verifier(trust.clone())
            .with_single_cert(certificate.clone(), identity.key().into())
            .map_err(io::Error::other)?;
        server.alpn_protocols = vec![protocol.to_vec()];
        server.session_storage = Arc::new(NoServerSessionStorage {});
        server.send_tls13_tickets = 0;

        let mut client = rustls::ClientConfig::builder_with_provider(crypto)
            .with_protocol_versions(&[&TLS13])
            .map_err(io::Error::other)?
            .dangerous()
            .with_custom_certificate_verifier(trust)
            .with_client_auth_cert(certificate, identity.key().into())
            .map_err(io::Error::other)?;
        client.alpn_protocols = vec![protocol.to_vec()];
        client.resumption = Resumption::disabled();

        let mut transport = quinn::TransportConfig::default();
        // Notices a lost phone within 15 seconds, without dropping one that's just quiet.
        transport.keep_alive_interval(Some(Duration::from_secs(5)));
        transport.max_idle_timeout(Some(
            Duration::from_secs(15)
                .try_into()
                .map_err(io::Error::other)?,
        ));
        if is_for_pairing {
            // Pairing is one conversation. Without these, a stranger could send a lot more than
            // that, and it would all wait in memory for someone to read it.
            transport.max_concurrent_uni_streams(0u32.into());
            transport.max_concurrent_bidi_streams(1u32.into());
            transport.stream_receive_window(PAIRING_WINDOW.into());
            transport.receive_window(PAIRING_WINDOW.into());
            transport.datagram_receive_buffer_size(None);
        }
        let transport = Arc::new(transport);

        let server = QuicServerConfig::try_from(server).map_err(io::Error::other)?;
        let mut server = quinn::ServerConfig::with_crypto(Arc::new(server));
        server.transport_config(transport.clone());
        if is_for_pairing {
            server.max_incoming(PAIRING_CONNECTIONS);
        }

        let client = QuicClientConfig::try_from(client).map_err(io::Error::other)?;
        let mut client = quinn::ClientConfig::new(Arc::new(client));
        client.transport_config(transport);

        let mut endpoint = quinn::Endpoint::server(server, address)?;
        endpoint.set_default_client_config(client);

        let (arrived, arrivals) = mpsc::channel(8);
        let most = if is_for_pairing {
            PAIRING_CONNECTIONS
        } else {
            usize::MAX
        };
        tokio::spawn(greet(endpoint.clone(), arrived, most));
        Ok(Self {
            endpoint,
            arrivals: Mutex::new(arrivals),
            is_forgetting: Arc::default(),
        })
    }

    /// Lets someone else decide, before this node closes, that it closes for good.
    pub(super) fn forgetting_when(mut self, is_forgetting: Arc<AtomicBool>) -> Self {
        self.is_forgetting = is_forgetting;
        self
    }

    pub fn address(&self) -> Result<SocketAddr> {
        Ok(self.endpoint.local_addr()?)
    }

    pub async fn connect(&self, address: SocketAddr) -> Result<Connection> {
        // The name is required but not checked. The fingerprint is what counts.
        let connecting = self
            .endpoint
            .connect(address, "syncbridge")
            .map_err(|error| Error::Connection(error.to_string()))?;
        let connected = tokio::time::timeout(PATIENCE, connecting).await;
        Ok(Connection(connected.map_err(|_| Error::NoAnswer)??))
    }

    /// Waits for a trusted device to connect. Others are turned away without a word.
    /// `None` means this node was closed.
    pub async fn accept(&self) -> Option<Connection> {
        self.arrivals.lock().await.recv().await
    }

    /// Ends every connection and tells the other devices.
    pub async fn close(&self) {
        self.say_goodbye();
        self.endpoint.wait_idle().await;
    }

    fn say_goodbye(&self) {
        let why = if self.is_forgetting.load(Ordering::Relaxed) {
            FORGOTTEN
        } else {
            GOODBYE
        };
        self.endpoint.close(why.into(), b"closed");
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.say_goodbye();
    }
}

/// Checks everyone who knocks at the same time, so a slow stranger can't hold up a friend.
/// With `most` connections open, the next ones are refused.
async fn greet(endpoint: quinn::Endpoint, arrived: mpsc::Sender<Connection>, most: usize) {
    while let Some(knock) = endpoint.accept().await {
        if endpoint.open_connections() >= most {
            knock.refuse();
            continue;
        }
        let arrived = arrived.clone();
        tokio::spawn(async move {
            if let Ok(connection) = knock.await {
                let _ = arrived.send(Connection(connection)).await;
            }
        });
    }
}

/// A connection to a trusted device. Cloning it doesn't open another one.
#[derive(Clone)]
pub struct Connection(pub(super) quinn::Connection);

impl Connection {
    pub fn address(&self) -> SocketAddr {
        self.0.remote_address()
    }

    /// Which device this really is. It has proved that it owns this fingerprint.
    pub(super) fn fingerprint(&self) -> Option<Fingerprint> {
        let shown = self.0.peer_identity()?;
        let certificates = shown.downcast::<Vec<CertificateDer>>().ok()?;
        certificates.first().map(Fingerprint::of)
    }

    /// Whether this connection ended because the other device forgot us. The answer is no while
    /// it's open, and for every other end: silence, an error, or an ordinary goodbye. The number
    /// arrives encrypted, so nobody else can make it up.
    pub(super) fn was_forgotten(&self) -> bool {
        match self.0.close_reason() {
            Some(quinn::ConnectionError::ApplicationClosed(why)) => {
                why.error_code == FORGOTTEN.into()
            }
            _ => false,
        }
    }

    /// Waits until the connection ends, for whatever reason.
    pub async fn closed(&self) {
        self.0.closed().await;
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    pub const HERE: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 0);

    /// Two devices that trust each other, connected.
    pub async fn pair() -> (Node, Node, Connection, Connection) {
        let (a, b) = (Identity::create().unwrap(), Identity::create().unwrap());
        let node_a = Node::open(HERE, &a, vec![b.fingerprint()]).unwrap();
        let node_b = Node::open(HERE, &b, vec![a.fingerprint()]).unwrap();
        let address = node_b.address().unwrap();
        let (to_b, to_a) = tokio::join!(node_a.connect(address), node_b.accept());
        (node_a, node_b, to_b.unwrap(), to_a.unwrap())
    }

    /// Sends as much as the other side lets in, up to a megabyte, and says how much that was.
    async fn flood(connection: &Connection) -> usize {
        const PLENTY: usize = 1024 * 1024;
        let (mut to, _from) = connection.0.open_bi().await.unwrap();
        let mut sent = 0;
        let quick = Duration::from_millis(300);
        while sent < PLENTY {
            match tokio::time::timeout(quick, to.write(&[7; 4096])).await {
                Ok(length) => sent += length.unwrap(),
                Err(_) => break,
            }
        }
        sent
    }

    /// Whether anyone gets to open this many two-way streams, without a word from the other side.
    async fn can_open(connection: &Connection, count: usize) -> bool {
        let open = async {
            for _ in 0..count {
                let (mut to, from) = connection.0.open_bi().await.unwrap();
                to.write_all(&[1]).await.unwrap();
                // Dropping them would end them, and make room for the next.
                std::mem::forget((to, from));
            }
        };
        let quick = Duration::from_millis(300);
        tokio::time::timeout(quick, open).await.is_ok()
    }

    #[tokio::test]
    async fn strangers_cannot_fill_the_memory_while_pairing() {
        let (a, b) = (Identity::create().unwrap(), Identity::create().unwrap());
        let open = |me| Node::open_for_pairing(HERE, me, Guests::Anyone, BY_NUMBER).unwrap();
        let (stranger, waiting) = (open(&a), open(&b));
        let address = waiting.address().unwrap();
        // Nobody reads any of this.
        let connection = stranger.connect(address).await.unwrap();
        assert_eq!(flood(&connection).await, PAIRING_WINDOW as usize);
        let quick = Duration::from_millis(300);
        let one_way = tokio::time::timeout(quick, connection.0.open_uni()).await;
        assert!(one_way.is_err());
        assert!(connection.0.send_datagram(vec![7; 100].into()).is_err());
        let connection = stranger.connect(address).await.unwrap();
        assert!(can_open(&connection, 1).await);
        assert!(!can_open(&connection, 1).await);

        // The link between paired devices keeps its room.
        let (_a, _b, to_b, _to_a) = pair().await;
        assert_eq!(flood(&to_b).await, 1024 * 1024);
        assert!(can_open(&to_b, 50).await);
    }

    #[tokio::test]
    async fn only_so_many_strangers_at_once() {
        let (a, b) = (Identity::create().unwrap(), Identity::create().unwrap());
        let open = |me| Node::open_for_pairing(HERE, me, Guests::Anyone, BY_CODE).unwrap();
        let (strangers, waiting) = (open(&a), open(&b));
        let address = waiting.address().unwrap();
        let mut inside = Vec::new();
        for _ in 0..PAIRING_CONNECTIONS {
            inside.push(strangers.connect(address).await.unwrap());
        }
        assert!(strangers.connect(address).await.is_err());

        // There's room again when they leave.
        for connection in inside {
            connection.0.close(0u32.into(), b"");
        }
        let start = std::time::Instant::now();
        while strangers.connect(address).await.is_err() {
            assert!(start.elapsed() < Duration::from_secs(5), "still full");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    #[tokio::test]
    async fn trusted_devices_connect() {
        let (node_a, _node_b, _to_b, to_a) = pair().await;
        assert_eq!(to_a.address(), node_a.address().unwrap());
    }

    #[tokio::test]
    async fn strangers_cannot_connect() {
        let (a, b) = (Identity::create().unwrap(), Identity::create().unwrap());
        for (a_trusts, b_trusts) in [
            (vec![], vec![a.fingerprint()]),
            (vec![b.fingerprint()], vec![]),
            (vec![a.fingerprint()], vec![b.fingerprint()]),
        ] {
            let node_a = Node::open(HERE, &a, a_trusts).unwrap();
            let node_b = Node::open(HERE, &b, b_trusts).unwrap();
            let address = node_b.address().unwrap();

            let attempt = async {
                let connection = node_a.connect(address).await?;
                // The far side checks us last, so its refusal can arrive after we've connected.
                Err::<(), Error>(connection.0.closed().await.into())
            };
            tokio::select! {
                result = attempt => assert!(matches!(result, Err(Error::NotTrusted)), "{result:?}"),
                _ = node_b.accept() => panic!("a stranger got in"),
            }
        }
    }
}
