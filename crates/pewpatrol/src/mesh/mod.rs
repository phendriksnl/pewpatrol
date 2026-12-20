//! Meshtastic-gateway: koppelt een LoRa-mesh aan de TAK-server via één node (USB-serieel of TCP).
//!
//! mesh → server: posities (ook van trackers zonder telefoon), ATAK-plugin-berichten (TAKPacket: positie,
//! team, rol, GeoChat) en tekstberichten worden CoT.
//! server → mesh: chat, omroep en noodmeldingen (als ATAK-plugin-chat en als tekst), posities alleen als
//! dat aan staat. Er is weinig zendtijd: een wachtrij met voorrang voor chat en een minimale pauze.

pub mod proto;

use crate::cot::{self, esc, Event};
use crate::hub::{effective_groups, shares, Envelope, Hub};
use pewpatrol_api::{MeshNode, MeshStatus, Meshtastic};
use prost::Message;
use proto::*;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, Notify};

const QUEUE_MAX: usize = 30;

pub struct Mesh {
    pub gateways: Vec<Arc<Gateway>>,
}

impl Mesh {
    pub fn new(cfgs: &[Meshtastic]) -> Arc<Mesh> {
        Arc::new(Mesh { gateways: cfgs.iter().filter(|c| c.enabled).map(|c| Arc::new(Gateway::new(c.clone()))).collect() })
    }

    pub fn spawn(&self, hub: Arc<Hub>) {
        for g in &self.gateways {
            tokio::spawn(g.clone().run(hub.clone()));
            tokio::spawn(g.clone().forward(hub.clone()));
        }
    }

    pub fn status(&self) -> Vec<MeshStatus> {
        self.gateways.iter().map(|g| g.status()).collect()
    }
}

#[derive(Default, Clone)]
struct Node {
    user: Option<User>,
    lat: Option<f64>,
    lon: Option<f64>,
    last_heard: Option<chrono::DateTime<chrono::Utc>>,
    snr: Option<f32>,
    hops: Option<u32>,
    battery: Option<u32>,
    /// ATAK-plugin: uid en callsign van de telefoon.
    atak: Option<(String, String)>,
}

struct Out {
    prio: bool,
    /// Posities: per speler maar één in de wachtrij.
    key: Option<String>,
    data: Data,
}

#[derive(Default)]
struct State {
    connected: bool,
    error: Option<String>,
    my_num: Option<u32>,
    received: u64,
    sent: u64,
}

pub struct Gateway {
    pub cfg: Meshtastic,
    state: RwLock<State>,
    nodes: RwLock<HashMap<u32, Node>>,
    queue: Mutex<VecDeque<Out>>,
    queued: Notify,
    /// Laatste positie per TAK-uid naar het mesh.
    pli_sent: Mutex<HashMap<String, Instant>>,
}

impl Gateway {
    pub fn new(cfg: Meshtastic) -> Gateway {
        Gateway {
            cfg,
            state: RwLock::default(),
            nodes: RwLock::default(),
            queue: Mutex::default(),
            queued: Notify::new(),
            pli_sent: Mutex::default(),
        }
    }

    fn sender(&self) -> String {
        format!("mesh:{}", self.cfg.name)
    }

    pub fn status(&self) -> MeshStatus {
        let st = self.state.read().unwrap();
        let mut nodes: Vec<MeshNode> = self
            .nodes
            .read()
            .unwrap()
            .iter()
            .filter(|(n, _)| Some(**n) != st.my_num)
            .map(|(n, d)| MeshNode {
                id: node_id(*n),
                long_name: d.user.as_ref().map(|u| u.long_name.clone()).unwrap_or_default(),
                short_name: d.user.as_ref().map(|u| u.short_name.clone()).unwrap_or_default(),
                callsign: d.atak.as_ref().map(|a| a.1.clone()).unwrap_or_else(|| self.callsign(*n, d).0),
                last_heard: d.last_heard.map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
                snr: d.snr,
                hops: d.hops,
                battery: d.battery,
                lat: d.lat,
                lon: d.lon,
                atak: d.atak.is_some(),
            })
            .collect();
        nodes.sort_by(|a, b| b.last_heard.cmp(&a.last_heard));
        let my = st.my_num;
        MeshStatus {
            name: self.cfg.name.clone(),
            source: self.cfg.source.clone(),
            connected: st.connected,
            error: st.error.clone(),
            my_node: my.map(node_id),
            my_name: my.and_then(|m| self.nodes.read().unwrap().get(&m).and_then(|n| n.user.as_ref().map(|u| u.long_name.clone()))),
            received: st.received,
            sent: st.sent,
            queued: self.queue.lock().unwrap().len(),
            nodes,
        }
    }

    /// Callsign en teamkleur van een node zonder ATAK: uit `names`, anders de Meshtastic-naam.
    fn callsign(&self, num: u32, n: &Node) -> (String, String) {
        let id = node_id(num);
        if let Some(v) = self.cfg.names.get(&id) {
            let mut p = v.splitn(2, ',').map(str::trim);
            let cs = p.next().filter(|s| !s.is_empty()).unwrap_or(&id).to_string();
            let team = p.next().filter(|s| !s.is_empty()).map(kleur).unwrap_or_else(|| self.cfg.team.clone());
            return (cs, team);
        }
        let cs = n
            .user
            .as_ref()
            .map(|u| if u.long_name.trim().is_empty() { u.short_name.clone() } else { u.long_name.clone() })
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(id);
        (cs, self.cfg.team.clone())
    }

    /// Tekst naar het mesh (webapp, omroep).
    pub fn send_text(&self, text: &str) {
        self.enqueue(Out { prio: true, key: None, data: Data { portnum: port::TEXT_MESSAGE, payload: clip(text, 200).into_bytes() } });
    }

    fn enqueue(&self, o: Out) {
        let mut q = self.queue.lock().unwrap();
        if let Some(k) = &o.key {
            q.retain(|x| x.key.as_ref() != Some(k));
        }
        if o.prio {
            // achter de andere voorrangsberichten, vóór posities
            let i = q.iter().position(|x| !x.prio).unwrap_or(q.len());
            q.insert(i, o);
        } else {
            q.push_back(o);
        }
        while q.len() > QUEUE_MAX {
            match q.iter().rposition(|x| !x.prio) {
                Some(i) => q.remove(i),
                None => q.pop_front(),
            };
        }
        drop(q);
        self.queued.notify_one();
    }

    // ---------------- verbinding ----------------

    async fn run(self: Arc<Self>, hub: Arc<Hub>) {
        loop {
            tracing::info!("Meshtastic {}: verbinden met {}", self.cfg.name, self.cfg.source);
            let r = match connect(&self.cfg.source).await {
                Ok(link) => self.session(&hub, link).await,
                Err(e) => Err(e),
            };
            {
                let mut st = self.state.write().unwrap();
                st.connected = false;
                if let Err(e) = &r {
                    st.error = Some(format!("{e:#}"));
                }
            }
            if let Err(e) = r {
                tracing::warn!("Meshtastic {}: {e:#}", self.cfg.name);
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }

    async fn session(&self, hub: &Hub, mut link: Link) -> anyhow::Result<()> {
        if link.serial {
            // de node wakker maken en in API-modus zetten
            link.tx.send(vec![START2; 32]).await?;
        }
        let config_id: u32 = rand::random::<u32>() | 1;
        link.tx.send(frame(&ToRadio { want_config_id: Some(config_id), ..Default::default() })).await?;
        let mut deframer = Deframer::default();
        let mut heartbeat = tokio::time::interval(Duration::from_secs(60));
        heartbeat.tick().await;
        let mut ready = false;
        let mut last_tx = Instant::now() - Duration::from_secs(3600);
        let gap = Duration::from_millis(self.cfg.min_gap_ms as u64);
        let mut silent_since = Instant::now();
        loop {
            // wanneer mag het volgende bericht de lucht in?
            let wait = gap.saturating_sub(last_tx.elapsed());
            let has_queue = ready && !self.queue.lock().unwrap().is_empty();
            tokio::select! {
                b = link.rx.recv() => {
                    let Some(b) = b else { anyhow::bail!("verbinding verbroken") };
                    deframer.push(&b);
                    while let Some(f) = deframer.next_frame() {
                        silent_since = Instant::now();
                        match FromRadio::decode(&f[..]) {
                            Ok(m) => {
                                if m.config_complete_id == Some(config_id) {
                                    ready = true;
                                    let n = self.nodes.read().unwrap().len();
                                    let my = self.state.read().unwrap().my_num.map(node_id).unwrap_or_default();
                                    tracing::info!("Meshtastic {}: verbonden met node {my}, {n} nodes bekend", self.cfg.name);
                                    let mut st = self.state.write().unwrap();
                                    st.connected = true;
                                    st.error = None;
                                }
                                if m.rebooted == Some(true) {
                                    anyhow::bail!("node herstart");
                                }
                                self.handle(hub, m);
                            }
                            Err(e) => tracing::debug!("Meshtastic {}: onleesbaar frame: {e}", self.cfg.name),
                        }
                    }
                }
                _ = heartbeat.tick() => {
                    link.tx.send(frame(&ToRadio { heartbeat: Some(Heartbeat {}), ..Default::default() })).await?;
                    if !ready && silent_since.elapsed() > Duration::from_secs(30) {
                        anyhow::bail!("node antwoordt niet (verkeerde poort, of draait er geen Meshtastic?)");
                    }
                }
                _ = self.queued.notified(), if !has_queue => {}
                _ = tokio::time::sleep(wait), if has_queue => {
                    let o = self.queue.lock().unwrap().pop_front();
                    if let Some(o) = o {
                        let p = MeshPacket {
                            to: BROADCAST,
                            channel: self.cfg.channel,
                            decoded: Some(o.data),
                            id: rand::random::<u32>() | 1,
                            hop_limit: self.cfg.hop_limit,
                            ..Default::default()
                        };
                        link.tx.send(frame(&ToRadio { packet: Some(p), ..Default::default() })).await?;
                        last_tx = Instant::now();
                        self.state.write().unwrap().sent += 1;
                    }
                }
            }
        }
    }

    // ---------------- mesh → server ----------------

    fn handle(&self, hub: &Hub, m: FromRadio) {
        if let Some(i) = m.my_info {
            self.state.write().unwrap().my_num = Some(i.my_node_num);
        }
        if let Some(ni) = m.node_info {
            let stale = chrono::Duration::minutes(self.cfg.stale_min as i64);
            let heard = (ni.last_heard > 0).then(|| chrono::DateTime::from_timestamp(ni.last_heard as i64, 0)).flatten();
            let pos = ni.position.as_ref().and_then(latlon);
            let node = {
                let mut nodes = self.nodes.write().unwrap();
                let n = nodes.entry(ni.num).or_default();
                if ni.user.is_some() {
                    n.user = ni.user;
                }
                n.last_heard = heard.or(n.last_heard);
                n.snr = (ni.snr != 0.0).then_some(ni.snr).or(n.snr);
                n.hops = ni.hops_away.or(n.hops);
                n.battery = ni.device_metrics.and_then(|d| d.battery_level).or(n.battery);
                if let Some((la, lo)) = pos {
                    n.lat = Some(la);
                    n.lon = Some(lo);
                }
                n.clone()
            };
            // nodes met een recente positie meteen op de kaart
            let recent = heard.is_some_and(|t| chrono::Utc::now() - t < stale);
            if recent && pos.is_some() && Some(ni.num) != self.state.read().unwrap().my_num {
                self.publish_position(hub, ni.num, &node, None);
            }
        }
        let Some(p) = m.packet else { return };
        let Some(d) = p.decoded else { return }; // versleuteld voor een ander kanaal
        if Some(p.from) == self.state.read().unwrap().my_num {
            return;
        }
        self.state.write().unwrap().received += 1;
        let node = {
            let mut nodes = self.nodes.write().unwrap();
            let n = nodes.entry(p.from).or_default();
            n.last_heard = Some(chrono::Utc::now());
            if p.rx_snr != 0.0 {
                n.snr = Some(p.rx_snr);
            }
            if p.hop_start >= p.hop_limit && p.hop_start > 0 {
                n.hops = Some(p.hop_start - p.hop_limit);
            }
            n.clone()
        };
        match d.portnum {
            port::NODEINFO => {
                if let Ok(u) = User::decode(&d.payload[..]) {
                    self.nodes.write().unwrap().entry(p.from).or_default().user = Some(u);
                }
            }
            port::TELEMETRY => {
                if let Some(b) = Telemetry::decode(&d.payload[..]).ok().and_then(|t| t.device_metrics).and_then(|m| m.battery_level) {
                    self.nodes.write().unwrap().entry(p.from).or_default().battery = Some(b);
                }
            }
            port::POSITION => {
                let Some((la, lo)) = Position::decode(&d.payload[..]).ok().as_ref().and_then(latlon) else { return };
                let node = {
                    let mut nodes = self.nodes.write().unwrap();
                    let n = nodes.entry(p.from).or_default();
                    n.lat = Some(la);
                    n.lon = Some(lo);
                    n.clone()
                };
                // telefoons met de ATAK-plugin sturen hun positie al als TAKPacket
                if node.atak.is_none() {
                    let pos = Position::decode(&d.payload[..]).ok();
                    self.publish_position(hub, p.from, &node, pos.as_ref());
                }
            }
            port::TEXT_MESSAGE => {
                let text = String::from_utf8_lossy(&d.payload).to_string();
                let (cs, _) = node.atak.clone().map(|a| (a.1, String::new())).unwrap_or_else(|| self.callsign(p.from, &node));
                let uid = node.atak.as_ref().map(|a| a.0.clone()).unwrap_or_else(|| format!("MESH-{}", node_id(p.from)));
                let text = if p.to != BROADCAST { format!("[privé aan gateway] {text}") } else { text };
                tracing::info!("Meshtastic {}: tekst van {cs}: {text}", self.cfg.name);
                self.publish(hub, cot::chat(&uid, &cs, "All Chat Rooms", "All Chat Rooms", &text));
            }
            port::ATAK_PLUGIN => match TakPacket::decode(&d.payload[..]) {
                Ok(t) => self.handle_tak(hub, p.from, t),
                Err(e) => tracing::debug!("Meshtastic {}: TAKPacket onleesbaar: {e}", self.cfg.name),
            },
            _ => {}
        }
    }

    fn handle_tak(&self, hub: &Hub, from: u32, t: TakPacket) {
        if t.is_compressed {
            tracing::debug!("Meshtastic {}: gecomprimeerd TAKPacket (oude firmware?) overgeslagen", self.cfg.name);
            return;
        }
        let Some(c) = t.contact else { return };
        let uid = if c.device_callsign.is_empty() { format!("MESH-{}", node_id(from)) } else { c.device_callsign.clone() };
        let cs = if c.callsign.is_empty() { uid.clone() } else { c.callsign.clone() };
        self.nodes.write().unwrap().entry(from).or_default().atak = Some((uid.clone(), cs.clone()));
        if let Some(pli) = t.pli {
            let (la, lo) = (pli.latitude_i as f64 * 1e-7, pli.longitude_i as f64 * 1e-7);
            if la == 0.0 && lo == 0.0 {
                return;
            }
            {
                let mut nodes = self.nodes.write().unwrap();
                let n = nodes.entry(from).or_default();
                n.lat = Some(la);
                n.lon = Some(lo);
                if let Some(s) = &t.status {
                    n.battery = Some(s.battery);
                }
            }
            let team = t.group.as_ref().and_then(|g| team_name(g.team)).unwrap_or(&self.cfg.team).to_string();
            let role = t.group.as_ref().and_then(|g| role_name(g.role)).unwrap_or(&self.cfg.role).to_string();
            let status = t.status.map(|s| format!(r#"<status battery="{}"/>"#, s.battery)).unwrap_or_default();
            let d = format!(
                r#"<contact callsign="{cs}"/><__group name="{team}" role="{role}"/><uid Droid="{cs}"/><takv platform="ATAK via Meshtastic" device="{id}" os="" version=""/><track course="{course}" speed="{speed}"/>{status}<remarks>via Meshtastic {id}</remarks>"#,
                cs = esc(&cs),
                team = esc(&team),
                role = esc(&role),
                id = node_id(from),
                course = pli.course,
                speed = pli.speed,
            );
            let stale = self.cfg.stale_min as i64 * 60;
            let mut xml = cot::event(&uid, "a-f-G-U-C", "m-g", la, lo, stale, &d);
            xml = xml.replacen(r#"hae="0""#, &format!(r#"hae="{}""#, pli.altitude), 1);
            self.publish(hub, xml);
        }
        if let Some(chat) = t.chat {
            let to = chat.to.filter(|t| !t.is_empty() && t != "All Chat Rooms");
            tracing::info!("Meshtastic {}: ATAK-chat van {cs}: {}", self.cfg.name, chat.message);
            let xml = match (&to, &chat.to_callsign) {
                (Some(to_uid), Some(to_cs)) => cot::with_dest(&cot::chat(&uid, &cs, to_cs, to_uid, &chat.message), to_cs),
                _ => cot::chat(&uid, &cs, "All Chat Rooms", "All Chat Rooms", &chat.message),
            };
            self.publish(hub, xml);
        }
    }

    fn publish_position(&self, hub: &Hub, num: u32, n: &Node, pos: Option<&Position>) {
        let (Some(la), Some(lo)) = (n.lat, n.lon) else { return };
        let (cs, team) = self.callsign(num, n);
        let id = node_id(num);
        let track = pos
            .and_then(|p| p.ground_speed.map(|s| (s, p.ground_track.unwrap_or(0))))
            .map(|(s, t)| format!(r#"<track course="{:.0}" speed="{s}"/>"#, t as f64 * 1e-5))
            .unwrap_or_default();
        let status = n.battery.map(|b| format!(r#"<status battery="{b}"/>"#)).unwrap_or_default();
        let snr = n.snr.map(|s| format!(", SNR {s:.1} dB")).unwrap_or_default();
        let hw = n.user.as_ref().map(|u| u.hw_model.to_string()).unwrap_or_default();
        let d = format!(
            r#"<contact callsign="{cs}"/><__group name="{team}" role="{role}"/><uid Droid="{cs}"/><takv platform="Meshtastic" device="hw {hw}" os="" version=""/>{track}{status}<remarks>Meshtastic {id}{snr}</remarks>"#,
            cs = esc(&cs),
            team = esc(&team),
            role = esc(&self.cfg.role),
        );
        let mut xml = cot::event(&format!("MESH-{id}"), "a-f-G-U-C", "m-g", la, lo, self.cfg.stale_min as i64 * 60, &d);
        if let Some(alt) = pos.and_then(|p| p.altitude) {
            xml = xml.replacen(r#"hae="0""#, &format!(r#"hae="{alt}""#), 1);
        }
        self.publish(hub, xml);
    }

    fn publish(&self, hub: &Hub, xml: String) {
        let Some(event) = Event::parse(&xml) else {
            tracing::error!("Meshtastic: zelfgemaakt CoT ongeldig: {xml}");
            return;
        };
        hub.publish(Envelope { from: None, sender: Some(self.sender()), groups: effective_groups(&self.cfg.groups), event, xml: xml.into() });
    }

    // ---------------- server → mesh ----------------

    async fn forward(self: Arc<Self>, hub: Arc<Hub>) {
        let mut rx = hub.subscribe();
        loop {
            let env = match rx.recv().await {
                Ok(e) => e,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => return,
            };
            self.consider(&env);
        }
    }

    /// Bepaalt of (en hoe) een CoT-bericht van de server het mesh in gaat.
    fn consider(&self, env: &Envelope) {
        if env.sender.as_deref().is_some_and(|s| s.starts_with("mesh:")) {
            return; // komt zelf uit een mesh: niet terugsturen (geen lussen)
        }
        let groups = effective_groups(&self.cfg.groups);
        if !shares(&env.groups, &groups) {
            return;
        }
        let e = &env.event;
        let private = e.dests.iter().any(|d| !matches!(d, cot::Dest::Mission(_)));
        if self.cfg.chat_to_mesh && !private {
            if let Some(c) = &e.chat {
                let text = e.remarks.trim();
                if text.is_empty() {
                    return;
                }
                let cs = if c.sender.is_empty() { e.callsign.clone().unwrap_or_else(|| "?".into()) } else { c.sender.clone() };
                let uid = e.links.first().cloned().unwrap_or_else(|| e.uid.clone());
                let t = TakPacket {
                    contact: Some(Contact { callsign: cs.clone(), device_callsign: uid }),
                    chat: Some(GeoChat { message: clip(text, 180), to: None, to_callsign: None }),
                    ..Default::default()
                };
                self.enqueue(Out { prio: true, key: None, data: Data { portnum: port::ATAK_PLUGIN, payload: t.encode_to_vec() } });
                if self.cfg.chat_as_text {
                    self.send_text(&format!("{cs}: {text}"));
                }
                return;
            }
            if let Some((kind, cancel)) = &e.emergency {
                let cs = e.callsign.clone().unwrap_or_default();
                let cs = cs.trim_end_matches("-Alert");
                let text = if *cancel { format!("✓ opgeheven: {cs}") } else { format!("⚠ {kind}: {cs} {}", e.remarks.trim()) };
                self.send_text(text.trim());
                return;
            }
        }
        if self.cfg.positions_to_mesh_s > 0 && e.is_sa() && !private && e.how != "m-g-mesh" {
            let every = Duration::from_secs(self.cfg.positions_to_mesh_s as u64);
            {
                let mut last = self.pli_sent.lock().unwrap();
                if last.get(&e.uid).is_some_and(|t| t.elapsed() < every) {
                    return;
                }
                last.insert(e.uid.clone(), Instant::now());
            }
            let (team, role) = e.group.clone().unwrap_or_default();
            let t = TakPacket {
                contact: Some(Contact { callsign: e.callsign.clone().unwrap_or_default(), device_callsign: e.uid.clone() }),
                group: Some(Group { role: role_num(&role), team: team_num(&team) }),
                pli: Some(Pli {
                    latitude_i: (e.lat * 1e7) as i32,
                    longitude_i: (e.lon * 1e7) as i32,
                    altitude: e.hae as i32,
                    speed: e.speed.unwrap_or(0.0).max(0.0) as u32,
                    course: e.course.unwrap_or(0.0).max(0.0) as u32,
                }),
                ..Default::default()
            };
            self.enqueue(Out { prio: false, key: Some(e.uid.clone()), data: Data { portnum: port::ATAK_PLUGIN, payload: t.encode_to_vec() } });
        }
    }
}

fn latlon(p: &Position) -> Option<(f64, f64)> {
    let (la, lo) = (p.latitude_i? as f64 * 1e-7, p.longitude_i? as f64 * 1e-7);
    (la != 0.0 || lo != 0.0).then_some((la, lo))
}

/// Teamkleur in het Nederlands of Engels → ATAK-kleur.
fn kleur(s: &str) -> String {
    let k = match s.trim().to_lowercase().as_str() {
        "blauw" => "Blue",
        "donkerblauw" => "Dark Blue",
        "rood" => "Red",
        "groen" => "Green",
        "donkergroen" => "Dark Green",
        "geel" => "Yellow",
        "oranje" => "Orange",
        "paars" => "Purple",
        "wit" => "White",
        "bruin" => "Brown",
        "cyaan" => "Cyan",
        "kastanje" => "Maroon",
        _ => return TEAMS.iter().find(|t| t.eq_ignore_ascii_case(s.trim())).map(|t| t.to_string()).unwrap_or_else(|| "Cyan".into()),
    };
    k.to_string()
}

/// Inkorten op hele tekens (Meshtastic-berichten zijn maximaal ~230 bytes).
fn clip(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &s[..end])
}

// ---------------- transport ----------------

pub struct Link {
    rx: mpsc::Receiver<Vec<u8>>,
    tx: mpsc::Sender<Vec<u8>>,
    serial: bool,
}

async fn connect(source: &str) -> anyhow::Result<Link> {
    if let Some(addr) = source.strip_prefix("tcp://") {
        let addr = if addr.contains(':') { addr.to_string() } else { format!("{addr}:4403") };
        let s = tokio::time::timeout(Duration::from_secs(10), tokio::net::TcpStream::connect(&addr)).await??;
        s.set_nodelay(true)?;
        let (mut r, mut w) = s.into_split();
        let (in_tx, in_rx) = mpsc::channel(64);
        let (out_tx, mut out_rx) = mpsc::channel::<Vec<u8>>(64);
        tokio::spawn(async move {
            use tokio::io::AsyncReadExt;
            let mut buf = vec![0u8; 2048];
            while let Ok(n) = r.read(&mut buf).await {
                if n == 0 || in_tx.send(buf[..n].to_vec()).await.is_err() {
                    break;
                }
            }
        });
        tokio::spawn(async move {
            use tokio::io::AsyncWriteExt;
            while let Some(b) = out_rx.recv().await {
                if w.write_all(&b).await.is_err() {
                    break;
                }
            }
        });
        return Ok(Link { rx: in_rx, tx: out_tx, serial: false });
    }
    if let Some(path) = source.strip_prefix("serial:") {
        let path = path.to_string();
        let port = tokio::task::spawn_blocking(move || serialport::new(&path, 115_200).timeout(Duration::from_millis(200)).open()).await??;
        let mut reader = port.try_clone()?;
        let mut writer = port;
        let (in_tx, in_rx) = mpsc::channel(64);
        let (out_tx, mut out_rx) = mpsc::channel::<Vec<u8>>(64);
        std::thread::Builder::new().name("mesh-lezen".into()).spawn(move || {
            let mut buf = vec![0u8; 1024];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if in_tx.blocking_send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
                        if in_tx.is_closed() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        })?;
        std::thread::Builder::new().name("mesh-schrijven".into()).spawn(move || {
            while let Some(b) = out_rx.blocking_recv() {
                if writer.write_all(&b).and_then(|_| writer.flush()).is_err() {
                    break;
                }
            }
        })?;
        return Ok(Link { rx: in_rx, tx: out_tx, serial: true });
    }
    anyhow::bail!("onbekende bron {source:?} (serial:/dev/ttyACM0 of tcp://host:4403)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn pakket(from: u32, portnum: i32, payload: Vec<u8>) -> FromRadio {
        FromRadio {
            packet: Some(MeshPacket { from, to: BROADCAST, decoded: Some(Data { portnum, payload }), rx_snr: 6.5, hop_start: 3, hop_limit: 2, ..Default::default() }),
            ..Default::default()
        }
    }

    /// Nagebootste node op TCP: config-uitwisseling, een tracker (T1000-E) met positie, een telefoon met
    /// de ATAK-plugin, en daarna kijken of chat van de server als TAKPacket + tekst bij de node aankomt.
    #[tokio::test]
    async fn gateway_met_nagebootste_node() {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        let hub = Hub::new(crate::db::Db::memory(), None, true);
        let mut cfg = Meshtastic { source: format!("tcp://{addr}"), min_gap_ms: 50, ..Default::default() };
        cfg.names.insert("!00000022".into(), "viper, Blauw".into());
        let mesh = Mesh::new(&[cfg]);
        mesh.spawn(hub.clone());

        let (mut s, _) = l.accept().await.unwrap();
        // want_config_id lezen
        let mut d = Deframer::default();
        let mut buf = [0u8; 512];
        let want = loop {
            let n = s.read(&mut buf).await.unwrap();
            d.push(&buf[..n]);
            if let Some(f) = d.next_frame() {
                break ToRadio::decode(&f[..]).unwrap().want_config_id.unwrap();
            }
        };
        let now = chrono::Utc::now().timestamp() as u32;
        let mut out = vec![];
        out.extend(from_frame(&FromRadio { my_info: Some(MyNodeInfo { my_node_num: 0x11 }), ..Default::default() }));
        out.extend(from_frame(&FromRadio {
            node_info: Some(NodeInfo {
                num: 0x22,
                user: Some(User { id: "!00000022".into(), long_name: "T1000 viper".into(), short_name: "VIP".into(), hw_model: 71 }),
                position: Some(Position { latitude_i: Some(525290500), longitude_i: Some(55287000), ..Default::default() }),
                last_heard: now,
                ..Default::default()
            }),
            ..Default::default()
        }));
        out.extend(from_frame(&FromRadio { config_complete_id: Some(want), ..Default::default() }));
        out.extend(b"INFO | debugtekst tussendoor\r\n");
        // telefoon met ATAK-plugin
        let tak = TakPacket {
            contact: Some(Contact { callsign: "hawk".into(), device_callsign: "ANDROID-hawk".into() }),
            group: Some(Group { role: 5, team: 9 }),
            status: Some(Status { battery: 77 }),
            pli: Some(Pli { latitude_i: 525300000, longitude_i: 55290000, altitude: 3, speed: 1, course: 90 }),
            ..Default::default()
        };
        out.extend(from_frame(&pakket(0x33, port::ATAK_PLUGIN, tak.encode_to_vec())));
        out.extend(from_frame(&pakket(0x22, port::TEXT_MESSAGE, b"contact bij de bunker".to_vec())));
        s.write_all(&out).await.unwrap();

        // even wachten tot alles verwerkt is
        for _ in 0..50 {
            if mesh.status()[0].connected && hub.snapshot(&["*".into()]).len() >= 2 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let snap = hub.snapshot(&["*".into()]);
        let viper = snap.iter().find(|c| c.uid == "MESH-!00000022").expect("tracker op de kaart");
        assert_eq!(viper.callsign.as_deref(), Some("viper"));
        assert_eq!(viper.team.as_deref(), Some("Blue"));
        assert!((viper.lat - 52.52905).abs() < 1e-6);
        let hawk = snap.iter().find(|c| c.uid == "ANDROID-hawk").expect("ATAK-plugin-speler op de kaart");
        assert_eq!(hawk.team.as_deref(), Some("Blue"));
        assert_eq!(hawk.role.as_deref(), Some("Medic"));
        let st = &mesh.status()[0];
        assert_eq!(st.my_node.as_deref(), Some("!00000011"));
        assert!(st.nodes.iter().any(|n| n.id == "!00000033" && n.atak && n.battery == Some(77)));

        // chat van de commandopost → mesh
        let xml = cot::chat("PEWPATROL-HQ", "HQ", "All Chat Rooms", "All Chat Rooms", "Iedereen terug naar de basis");
        let ev = Event::parse(&xml).unwrap();
        hub.publish(Envelope { from: None, sender: Some("patrick".into()), groups: vec!["*".into()], event: ev, xml: xml.into() });
        let mut ports = vec![];
        let mut d = Deframer::default();
        let t0 = Instant::now();
        while ports.len() < 2 && t0.elapsed() < Duration::from_secs(5) {
            let n = tokio::time::timeout(Duration::from_secs(2), s.read(&mut buf)).await.unwrap().unwrap();
            d.push(&buf[..n]);
            while let Some(f) = d.next_frame() {
                let m = ToRadio::decode(&f[..]).unwrap();
                if let Some(p) = m.packet {
                    let data = p.decoded.unwrap();
                    assert_eq!(p.to, BROADCAST);
                    if data.portnum == port::ATAK_PLUGIN {
                        let t = TakPacket::decode(&data.payload[..]).unwrap();
                        assert_eq!(t.chat.unwrap().message, "Iedereen terug naar de basis");
                        assert_eq!(t.contact.unwrap().callsign, "HQ");
                    } else {
                        assert_eq!(String::from_utf8(data.payload).unwrap(), "HQ: Iedereen terug naar de basis");
                    }
                    ports.push(data.portnum);
                }
            }
        }
        assert_eq!(ports, vec![port::ATAK_PLUGIN, port::TEXT_MESSAGE]);

        // wat uit het mesh kwam, gaat niet terug het mesh in
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(mesh.status()[0].queued, 0);
    }

    #[test]
    fn kleuren_en_inkorten() {
        assert_eq!(kleur("Blauw"), "Blue");
        assert_eq!(kleur("dark green"), "Dark Green");
        assert_eq!(kleur("onzin"), "Cyan");
        assert_eq!(clip("ééé", 3), "é…");
    }
}
