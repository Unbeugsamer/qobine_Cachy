use std::{io, net::SocketAddr, path::Path, sync::Arc, time::Duration};

use axum::serve::Listener;
use tokio::{
    net::{TcpListener, TcpStream},
    task::JoinSet,
};
use tokio_rustls::{
    TlsAcceptor,
    rustls::{
        ServerConfig,
        crypto::ring,
        pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
    },
    server::TlsStream,
};

const MAX_PENDING_HANDSHAKES: usize = 64;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

pub struct HttpsListener {
    listener: TcpListener,
    acceptor: TlsAcceptor,
    pending: JoinSet<Option<(TlsStream<TcpStream>, SocketAddr)>>,
}

impl HttpsListener {
    pub fn new(listener: TcpListener, cert: &Path, key: &Path) -> Result<Self, &'static str> {
        let certs: Vec<_> = CertificateDer::pem_file_iter(cert)
            .map_err(|_| "Cannot open the TLS certificate chain.")?
            .collect::<Result<_, _>>()
            .map_err(|_| "Invalid TLS certificate chain.")?;
        let key =
            PrivateKeyDer::from_pem_file(key).map_err(|_| "Cannot load the TLS private key.")?;
        let config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_safe_default_protocol_versions()
            .map_err(|_| "Cannot configure TLS.")?
            .with_no_client_auth()
            .with_single_cert(certs, key)
            .map_err(|_| "Invalid TLS certificate or private key.")?;
        Ok(Self {
            listener,
            acceptor: TlsAcceptor::from(Arc::new(config)),
            pending: JoinSet::new(),
        })
    }
}

impl Listener for HttpsListener {
    type Io = TlsStream<TcpStream>;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            tokio::select! {
                accepted = self.pending.join_next(), if !self.pending.is_empty() => {
                    if let Some(Ok(Some(connection))) = accepted {
                        return connection;
                    }
                }
                accepted = self.listener.accept(), if self.pending.len() < MAX_PENDING_HANDSHAKES => {
                    if let Ok((stream, address)) = accepted {
                        let acceptor = self.acceptor.clone();
                        self.pending.spawn(async move {
                            let stream = tokio::time::timeout(HANDSHAKE_TIMEOUT, acceptor.accept(stream)).await.ok()?.ok()?;
                            Some((stream, address))
                        });
                    } else {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                }
            }
        }
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.listener.local_addr()
    }
}
