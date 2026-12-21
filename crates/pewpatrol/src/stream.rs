//! CoT-verbindingen van telefoons: TCP (8088, anoniem of `<auth>`-login) en TLS met clientcertificaat (8089).

use crate::cot::{self, Auth, Event, Frame, Splitter};
use crate::hub::{Envelope, Hub};
use crate::takproto;
use crate::App;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio_rustls::TlsAcceptor;

/// Zonder verkeer (ATAK pingt elke ~15 s) na deze tijd verbreken.
const IDLE: Duration = Duration::from_secs(120);

pub async fn serve_tcp(app: Arc<App>, addr: String) -> anyhow::Result<()> {
    let l = TcpListener::bind(&addr).await?;
    tracing::info!("CoT TCP op {addr} (zonder TLS)");
    loop {
        let (sock, peer) = l.accept().await?;
        let _ = sock.set_nodelay(true);
        let app = app.clone();
        tokio::spawn(async move {
            handle(app, sock, peer, "tcp", None).await;
        });
    }
}

pub async fn serve_tls(app: Arc<App>, addr: String) -> anyhow::Result<()> {
    let acceptor = TlsAcceptor::from(crate::tls::server_config(&app.ca, true, false)?);
    let l = TcpListener::bind(&addr).await?;
    tracing::info!("CoT TLS op {addr} (clientcertificaat verplicht)");
    loop {
        let (sock, peer) = l.accept().await?;
        let _ = sock.set_nodelay(true);
        let (app, acceptor) = (app.clone(), acceptor.clone());
        tokio::spawn(async move {
            let tls = match tokio::time::timeout(Duration::from_secs(15), acceptor.accept(sock)).await {
                Ok(Ok(t)) => t,
                Ok(Err(e)) => return tracing::debug!("TLS {peer}: {e}"),
                Err(_) => return tracing::debug!("TLS {peer}: handshake te traag"),
            };
            let user = crate::tls::user_for_cert(&app.db, tls.get_ref().1.peer_certificates());
            let Some(user) = user else { return };
            handle(app, tls, peer, "tls", Some(user)).await;
        });
    }
}

async fn handle<S>(app: Arc<App>, stream: S, peer: SocketAddr, transport: &str, user: Option<String>)
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let groups = user.as_deref().and_then(|u| app.db.user(u)).map(|u| u.groups).unwrap_or_default();
    let hub: &Arc<Hub> = &app.hub;
    let (id, mut rx) = hub.register(peer, transport, user.clone(), groups);
    tracing::info!("verbinding {id} van {peer} ({transport}, {})", user.as_deref().unwrap_or("anoniem"));
    let (mut rd, mut wr) = tokio::io::split(stream);

    // Stuurberichten van deze verbinding zelf (protocol-onderhandeling): altijd als XML, `true` = daarna protobuf.
    let (ctl_tx, mut ctl_rx) = mpsc::unbounded_channel::<(String, bool)>();
    let mut writer = tokio::spawn(async move {
        let mut proto = false;
        loop {
            let ok = tokio::select! {
                biased;
                c = ctl_rx.recv() => match c {
                    Some((xml, schakel)) => {
                        let ok = wr.write_all(xml.as_bytes()).await.is_ok();
                        proto |= schakel;
                        ok
                    }
                    None => false,
                },
                m = rx.recv() => match m {
                    Some(xml) if proto => match takproto::naar_proto(&xml) {
                        Some(b) => wr.write_all(&b).await.is_ok(),
                        None => true,
                    },
                    Some(xml) => wr.write_all(xml.as_bytes()).await.is_ok(),
                    None => false,
                },
            };
            if !ok {
                break;
            }
        }
        let _ = wr.shutdown().await;
    });

    let mut user = user;
    let mut split = Splitter::default();
    let mut lezer = takproto::Lezer::default();
    let mut proto = false;
    let protobuf = app.cfg.cot.protobuf;
    let requires_auth = app.cfg.cot.tcp_requires_auth;
    // TLS: meteen aanbieden. TCP: na het eerste bericht (een eventuele <auth> moet eerst, in XML).
    let mut aangeboden = false;
    if protobuf && transport == "tls" {
        let _ = ctl_tx.send((takproto::aankondiging(), false));
        aangeboden = true;
    }
    let mut buf = vec![0u8; 64 * 1024];
    let max = app.cfg.cot.max_message;
    'lees: loop {
        let n = tokio::select! {
            r = tokio::time::timeout(IDLE, rd.read(&mut buf)) => match r {
                Ok(Ok(0)) | Ok(Err(_)) | Err(_) => break,
                Ok(Ok(n)) => n,
            },
            // schrijfkant klaar: uit de hub gegooid (achterstand, ingetrokken, verbroken door beheer)
            _ = &mut writer => break,
        };
        if proto {
            lezer.push(&buf[..n]);
        } else {
            split.push(&buf[..n]);
            if split.buffered() > max {
                tracing::warn!("verbinding {id}: bericht groter dan {max} bytes, verbreken");
                break;
            }
            while let Some(frame) = split.next_frame() {
                match frame {
                    Frame::Auth(x) => {
                        let Some(a) = Auth::parse(&x) else { continue };
                        if user.is_some() {
                            continue; // al bekend via certificaat
                        }
                        match app.db.verify(&a.username, &a.password).filter(|u| !u.is_viewer()) {
                            Some(u) => {
                                tracing::info!("verbinding {id}: ingelogd als {}", u.username);
                                hub.set_user(id, &u.username, u.groups);
                                user = Some(u.username);
                            }
                            None => {
                                tracing::warn!("verbinding {id}: login {} geweigerd", a.username);
                                if requires_auth {
                                    break 'lees;
                                }
                            }
                        }
                    }
                    Frame::Event(x) => {
                        if user.is_none() && requires_auth {
                            continue;
                        }
                        if x.contains("t-x-takp-") {
                            let Some(ev) = Event::parse(&x) else { continue };
                            if ev.cot_type == "t-x-takp-q" {
                                let ja = protobuf && takproto::verzoek(&x) == Some(1);
                                let _ = ctl_tx.send((takproto::antwoord(&ev.uid, ja), ja));
                                if ja {
                                    tracing::info!("verbinding {id}: TAK Protocol v1 (protobuf)");
                                    proto = true;
                                    lezer.push(&split.rest());
                                    break;
                                }
                            }
                            continue; // onderhandeling is per verbinding, nooit doorsturen
                        }
                        verwerk(&app, id, &user, x);
                    }
                }
            }
            if protobuf && !aangeboden && !proto && (user.is_some() || !requires_auth) {
                let _ = ctl_tx.send((takproto::aankondiging(), false));
                aangeboden = true;
            }
        }
        if proto {
            loop {
                match lezer.volgende(max) {
                    Ok(Some(m)) => {
                        if let Some(x) = takproto::naar_xml(&m) {
                            if !x.contains("t-x-takp-") {
                                verwerk(&app, id, &user, x);
                            }
                        }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        tracing::warn!("verbinding {id}: ongeldig protobuf-bericht ({e:?}), verbreken");
                        break 'lees;
                    }
                }
            }
        }
    }
    hub.unregister(id);
    writer.abort();
    tracing::info!("verbinding {id} gesloten");
}

/// Eén binnengekomen CoT-bericht (XML) afhandelen.
fn verwerk(app: &App, id: u64, user: &Option<String>, x: String) {
    let Some(ev) = Event::parse(&x) else {
        tracing::debug!("verbinding {id}: ongeldig CoT");
        return;
    };
    if ev.is_ping() {
        app.hub.send_to(id, cot::pong(&ev.uid).into());
        return;
    }
    let groups = app.hub.client(id).map(|c| c.groups).unwrap_or_default();
    app.hub.publish(Envelope { from: Some(id), sender: user.clone(), groups, event: ev, xml: x.into() });
}
