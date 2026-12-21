**English** · [Nederlands](README.nl.md)

# PewPatrol — a TAK server in one Rust binary

Working name **pewpatrol**. A TAK server for ATAK, iTAK and WinTAK, built for the Dutch airsoft team PewPatrol.
OpenTAKServer and FreeTAKServer served as references (behaviour, APIs, pitfalls), but the code is our own work.
Everything is in **one static binary** with no external services, with the web app (Rust → WebAssembly) built in.
The same binary runs on a server, a laptop or a Flipper One in the field.

The web app has an English/Dutch language switch (🌐 button at the top right); by default it follows the browser
language.

| OpenTAKServer needs | PewPatrol |
|---|---|
| Flask, RabbitMQ, PostgreSQL, nginx, separate eud_handler/cot_parser processes | one process, internal bus, embedded SQLite, its own TLS |
| `openssl` scripts for the CA | its own CA in Rust (rcgen), enrollment, connection packages |
| revoking certificates doesn't work | revocation takes effect immediately (checked on every connection, the connection is dropped) |
| Python venv + apt | copy `pewpatrol` and start it (x86_64 and aarch64, musl) |

![Map with players at Balls & Arrows](docs/screenshots/08-kaart.png)

The real server: **https://app.pewpatrol.nl** (team site https://pewpatrol.nl, TAK `pewpatrol.nl:8089`; deploy with `scripts/deploy-prod.sh`, team site in `site/`). Public demo: **https://pewpatrol-demo.barfu.nl** (log in with `demo` / `demo`, TAK ports 18089/18443/18446). More screens, including the setup wizard and PMR446: [docs/SCREENSHOTS.md](docs/SCREENSHOTS.md) (in Dutch).

## What it does (as of 2026-12-20)

- **CoT routing**: TCP (8088) and TLS with client certificate (8089). Groups determine who sees whom
  (e.g. Blauw/Rood — Blue/Red — kept apart; `*` = the command post sees everything). Private messages via `<dest>`
  go only to the recipient. Ping/pong. Newly connected phones receive everyone's latest state (like the official
  TAK Server).
- **Own CA**: server certificate with your own names/IPs, **enrollment** (`/Marti/api/tls/signClient/v2`, ATAK + iTAK),
  **connection packages** (.zip with truststore + client certificate + settings; open it in ATAK and you're done),
  **QR quick connect** (`tak://com.atakmap.app/enroll?...`), and **revocation** of certificates.
  Optionally a public certificate (Let's Encrypt) on the enrollment port.
- **Marti API** (8443): data packages (upload, search, content, missionquery), clientEndPoints, contacts, groups,
  version, `cot/xml/<uid>`, track export as KML (`ExportMissionKML`).
- **Web app** (8080): setup wizard, live map (PDOK aerial imagery/BRT — PDOK is the Dutch government's open map
  service; 39 Dutch airsoft fields with field boundaries), Connections, Players (also in bulk, with QR and welcome
  message), certificates, Files, Command post (chat to everyone/group/player, markers via right-click,
  broadcast/alert), PMR446, all settings with save and restart, API tokens.
- **REST API** with tokens, also **compatible with FreeTAKServer** (`/ManageChat/postChatToAll`, `/ManageGeoObject/postGeoObject`,
  `/ManageEmergency/*`, `/ManagePresence/postPresence`).
- **Events and integrations**: live events (positions, chat, emergencies, connections, PMR) via SSE
  (`/api/events`), webhooks with HMAC signature, and a **built-in MQTT broker** that also accepts commands
  (`pewpatrol/cmd/chat`, `…/marker`, `…/emergency`). Usable directly with Node-RED, Home Assistant, ESP32 props;
  Zenoh via zenoh-bridge-mqtt. See [docs/en/API.md](docs/en/API.md), with Node-RED examples.
- **PMR446 receiver** via SDR (rtl_tcp, `rx_sdr`/SoapySDR or file). The binary splits out all 16 channels,
  does FM demodulation, squelch and CTCSS detection, and offers live listening per channel in the web app,
  WAV recordings per transmission and activity notifications.
- **Meshtastic gateway** (LoRa): a node via USB (RAK4631, T1000-E, Heltec, T-Beam), TCP (wifi, `meshtasticd` on
  Linux/Flipper One) or via MQTT (phones running the Meshtastic app as gateway). Reads the old ATAK plugin (V1) and the
  local TAK server of Meshtastic app 2.8 (TAKPacketV2, compressed too). Players with both 5G and LoRa show up only
  once, and LoRa takes over when 5G drops out. See [docs/en/MESHTASTIC.md](docs/en/MESHTASTIC.md).
- **Map packages per field** as ATAK data packages: offline aerial imagery (PDOK 8 cm), the printed field map as an
  overlay, objectives and spawns. Download, put on the server or push to all phones. See [docs/en/MAPS.md](docs/en/MAPS.md).
- **Team (📅)**: field calendar with the open games (skirmishes) of B&A, Combat City, Blood Bounds and Gladiator
  (fetched automatically), a date poll, confirmation with a message to all phones plus the map package, sign-up and
  carpooling. See [docs/en/TEAM.md](docs/en/TEAM.md).
- **Voice (built-in Mumble server)**: Mumla/Mumble log in with the PewPatrol account; channels per team, a
  command post channel and the PMR446 channels for live listening (Opus). See [docs/en/VOICE.md](docs/en/VOICE.md).
- **Video**: drones and bodycams live (RTMP/RTSP in, WebRTC in the web app, RTSP for ATAK) via MediaMTX, with the
  pewpatrol accounts. See [docs/en/VIDEO.md](docs/en/VIDEO.md).
- **Federation**: a field server (e.g. a Flipper One with hotspot, SDR, LoRa and 5G) links to the central server with
  a single WebSocket: map, chat, accounts, certificates, voice and video, with buffering when 5G drops out. See
  [docs/en/FEDERATION.md](docs/en/FEDERATION.md).
- **ATAK plugins (update server)**: drag plugin APKs into the web app (📦 Files); pewpatrol reads the name, version,
  ATAK version and icon from the APK and offers them to ATAK via `https://<host>:8443/api/packages` (`product.infz`,
  with client certificate). Connection packages turn on the update server in ATAK automatically.
- **Team site**: a guide for new players (`site/atak.html`) and an overview of ATAK plugins and ideas with a
  shared voting board (`site/atak-overzicht.html`, API `/api/public/ideeen/<bord>`).
- **Pair a phone with QR or link**: one-time pairing code (24 hours, 3×). QR for ATAK and iTAK, a separate
  package format for iTAK, and a pairing page to send to the phone. Takes into account what iOS does differently
  (certificate lifetime, p12 format, JSON on enrollment). See [docs/en/PHONES.md](docs/en/PHONES.md).
- **Viewer role**: see everything in the web app, change nothing (spectators, demo).
- **TAK Protocol v1 (protobuf)** on the CoT streams: ATAK switches over after connecting (smaller messages, less data
  and battery). Written from scratch based on the public protocol description; can be turned off with
  `cot.protobuf = false`.
- **Device profiles**: set team colour, role and callsign per player (or phone) in the web app; ATAK fetches them on
  every connection (`/Marti/api/device/profile/connection`) and on enrollment, or immediately with "apply now".
- **Replay**: play back a game day on the map (timeline, speed, chat from that moment) and export the tracks as GPX.
- **Command post map tools**: measure (distance and bearing), digital pointer to all phones, follow a player,
  MIL-STD-2525 frames for markers, unread chat counter.
- **Administration**: block a phone by uid (connection closed, enrollment refused), welcome message per group,
  Prometheus metrics (`/metrics`), the (field) server's own position via gpsd.
- **Public viewing** with a delay (WebSocket `/api/public/live`, without chat and private messages).

## Quick start

```sh
pewpatrol init --hostname tak.example.nl      # creates pewpatrol.toml
pewpatrol serve                                # CA, server certificate and database are created
# open http://<server>:8080 → setup wizard (the code is in the log and in data/installatiecode)
```

Without the web app you can also use the CLI:

```sh
pewpatrol user add patrick --role admin --groups '*'
pewpatrol user add rick --groups Blauw
pewpatrol user rename glen glenn   # rename; phones and team data move along (also: Players → ✏)
pewpatrol cert package rick                   # pewpatrol-rick.zip → open in ATAK
pewpatrol cert list | pewpatrol cert revoke <serial>
pewpatrol token node-red                      # API token
```

Pairing a phone: ATAK/iTAK → server `<hostname>`, port 8089, SSL, "enroll for client certificate" with
username/password; or the QR code from the web app (Quick Connect); or the connection package.

## Building

```sh
nix shell nixpkgs#wasm-bindgen-cli_0_2_129 -c scripts/build.sh   # tests, web app, dist/pewpatrol-{x86_64,aarch64}
cargo test -p pewpatrol                                          # unit tests (CoT, CA, routing, PMR DSP)
scripts/rooktest.sh                                              # end-to-end smoke test with real TLS, openssl and curl
cargo run -p pewpatrol-ui -- http://127.0.0.1:8080               # native web app, for development
```

## Structure

| Directory | Contents |
|---|---|
| `crates/pewpatrol` | the server: `stream` (CoT TCP/TLS), `hub` (routing), `cot`, `ca`, `tls`, `marti`, `web`, `package`, `pmr/` (SDR DSP), `db` |
| `crates/pewpatrol-api` | shared types (settings and JSON API) for server and web app |
| `crates/pewpatrol-ui` | web app (egui/eframe → wasm), embedded in the server |
| `kaarten/` | research on Dutch airsoft fields (VELDEN.md, GeoJSON, KML), ATAK map sources (PDOK), field kits (`velden/<veld>/`) |
| `docs/` | [ARCHITECTURE.md](docs/en/ARCHITECTURE.md), [ROADMAP.md](docs/ROADMAP.md) (Dutch), [SCREENSHOTS.md](docs/SCREENSHOTS.md) (Dutch), [MAPS.md](docs/en/MAPS.md), [MESHTASTIC.md](docs/en/MESHTASTIC.md), [PHONES.md](docs/en/PHONES.md), [VOICE.md](docs/en/VOICE.md), [TEAM.md](docs/en/TEAM.md), [VIDEO.md](docs/en/VIDEO.md), [FEDERATION.md](docs/en/FEDERATION.md); Dutch originals in `docs/`, English translations in `docs/en/` |
| `deploy/` | systemd unit and example config |
| `scripts/` | `build.sh`, `rooktest.sh`, `demo.py` (simulated players and PMR test signal) |

## License

Licensed under either of **MIT** or **Apache-2.0** at your option ([LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE)). Unless you explicitly state otherwise, any contribution you submit is dual
licensed as above, without additional terms.

Third-party data: field boundaries from OpenStreetMap (ODbL); aerial imagery and maps from Kadaster/PDOK (the Dutch
land registry and its open map service) are only fetched at runtime. The printed field maps of the fields and the
Meshtastic dictionaries (GPL-3.0) are not in this repo: the field maps belong to the fields themselves (see
[docs/en/MAPS.md](docs/en/MAPS.md)), and pewpatrol downloads the dictionaries itself.

See <https://pewpatrol.nl/en/> for the background of this project.
