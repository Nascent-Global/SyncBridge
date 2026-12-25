use std::io;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::Arc;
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
}

impl Node {
    /// Must be called from a Tokio runtime. Use port 0 to let the system pick one.
    pub fn open(
        address: SocketAddr,
        identity: &Identity,
        trusted: Vec<Fingerprint>,
    ) -> Result<Self> {
        Self::open_as(address, identity, Guests::Only(trusted), PROTOCOL)
    }

    pub(super) fn open_for_pairing(
        address: SocketAddr,
        identity: &Identity,
        guests: Guests,
        way: &[u8],
    ) -> Result<Self> {
        Self::open_as(address, identity, guests, way)
    }

    fn open_as(
        address: SocketAddr,
        identity: &Identity,
        guests: Guests,
        protocol: &[u8],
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
        let transport = Arc::new(transport);

        let server = QuicServerConfig::try_from(server).map_err(io::Error::other)?;
        let mut server = quinn::ServerConfig::with_crypto(Arc::new(server));
        server.transport_config(transport.clone());

        let client = QuicClientConfig::try_from(client).map_err(io::Error::other)?;
        let mut client = quinn::ClientConfig::new(Arc::new(client));
        client.transport_config(transport);

        let mut endpoint = quinn::Endpoint::server(server, address)?;
        endpoint.set_default_client_config(client);

        let (arrived, arrivals) = mpsc::channel(8);
        tokio::spawn(greet(endpoint.clone(), arrived));
        Ok(Self {
            endpoint,
            arrivals: Mutex::new(arrivals),
        })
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
        self.endpoint.close(0u32.into(), b"closed");
        self.endpoint.wait_idle().await;
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.endpoint.close(0u32.into(), b"closed");
    }
}

/// Checks everyone who knocks at the same time, so a slow stranger can't hold up a friend.
async fn greet(endpoint: quinn::Endpoint, arrived: mpsc::Sender<Connection>) {
    while let Some(knock) = endpoint.accept().await {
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
