[English](README.md) · **Nederlands**

# PewPatrol — TAK-server in één Rust-binary

Werknaam **pewpatrol**. Een TAK-server voor ATAK, iTAK en WinTAK, gebouwd voor de airsoftgroep PewPatrol.
OpenTAKServer en FreeTAKServer zijn als voorbeeld gebruikt (gedrag, API's, valkuilen), maar de code is eigen werk.
Alles zit in **één statische binary** zonder externe diensten, met de webapp (Rust → WebAssembly) erin.
Dezelfde binary draait op een server, een laptop of een Flipper One in het veld.

| OpenTAKServer heeft nodig | PewPatrol |
|---|---|
| Flask, RabbitMQ, PostgreSQL, nginx, losse eud_handler/cot_parser-processen | één proces, interne bus, ingebakken SQLite, eigen TLS |
| `openssl`-scripts voor de CA | eigen CA in Rust (rcgen), inschrijving, verbindingspakketten |
| certificaten intrekken werkt niet | intrekken werkt direct (controle bij elke verbinding, verbinding wordt verbroken) |
| Python-venv + apt | `pewpatrol` kopiëren en starten (x86_64 en aarch64, musl) |

![Kaart met spelers op Balls & Arrows](docs/screenshots/08-kaart.png)

De echte server: **https://app.pewpatrol.nl** (teamsite https://pewpatrol.nl, TAK `pewpatrol.nl:8089`; uitrollen met `scripts/deploy-prod.sh`, teamsite in `site/`). Publieke demo: **https://pewpatrol-demo.barfu.nl** (inloggen met `demo` / `demo`, TAK-poorten 18089/18443/18446). Meer schermen, waaronder de installatiewizard en PMR446: [docs/SCREENSHOTS.md](docs/SCREENSHOTS.md).

## Wat het kan (stand 2026-12-20)

- **CoT-routering**: TCP (8088) en TLS met clientcertificaat (8089). Groepen bepalen wie elkaar ziet
  (bijv. Blauw/Rood gescheiden; `*` = commandopost ziet alles). Privéberichten via `<dest>` gaan alleen naar
  de ontvanger. Ping/pong. Nieuwe telefoons krijgen bij verbinden de laatste stand van iedereen (zoals de officiële TAK Server).
- **Eigen CA**: servercertificaat met eigen namen/IP's, **inschrijving** (`/Marti/api/tls/signClient/v2`, ATAK + iTAK),
  **verbindingspakketten** (.zip met truststore + clientcertificaat + instellingen, openen in ATAK en klaar),
  **QR quick connect** (`tak://com.atakmap.app/enroll?...`), en **intrekken** van certificaten.
  Optioneel een publiek certificaat (Let's Encrypt) op de inschrijfpoort.
- **Marti-API** (8443): data packages (upload, search, content, missionquery), clientEndPoints, contacts, groups,
  version, `cot/xml/<uid>`, spoorexport als KML (`ExportMissionKML`).
- **Webapp** (8080): installatiewizard, live kaart (PDOK luchtfoto/BRT, 39 NL-airsoftvelden met veldgrenzen),
  verbindingen, spelers (ook in bulk, met QR en welkomstbericht), certificaten, bestanden, commandopost
  (chat naar iedereen/groep/speler, markers via rechtsklik, omroep/alarm), PMR446, alle instellingen met
  opslaan en herstarten, API-tokens.
- **REST-API** met tokens, ook **compatibel met FreeTAKServer** (`/ManageChat/postChatToAll`, `/ManageGeoObject/postGeoObject`,
  `/ManageEmergency/*`, `/ManagePresence/postPresence`).
- **Events en koppelingen**: live events (posities, chat, noodmeldingen, verbindingen, PMR) via SSE
  (`/api/events`), webhooks met HMAC-handtekening, en een **ingebouwde MQTT-broker** met opdrachten terug
  (`pewpatrol/cmd/chat`, `…/marker`, `…/emergency`). Rechtstreeks bruikbaar met Node-RED, Home Assistant, ESP32-props;
  Zenoh via zenoh-bridge-mqtt. Zie [docs/API.md](docs/API.md), met Node-RED-voorbeelden.
- **PMR446-ontvanger** via SDR (rtl_tcp, `rx_sdr`/SoapySDR of bestand). De binary splitst alle 16 kanalen,
  doet FM-demodulatie, squelch en CTCSS-herkenning, en biedt per kanaal live meeluisteren in de webapp,
  WAV-opnames per uitzending en activiteitsmeldingen.
- **Meshtastic-gateway** (LoRa): een node via USB (RAK4631, T1000-E, Heltec, T-Beam), TCP (wifi, `meshtasticd` op
  Linux/Flipper One) of via MQTT (telefoons met de Meshtastic-app als gateway). Leest de oude ATAK-plugin (V1) en de
  lokale TAK-server van de Meshtastic-app 2.8 (TAKPacketV2, ook gecomprimeerd). Spelers met 5G én LoRa komen er één
  keer uit, en LoRa neemt het over als 5G wegvalt. Zie [docs/MESHTASTIC.md](docs/MESHTASTIC.md).
- **Kaartpakketten per veld** als ATAK-data package: offline luchtfoto (PDOK 8 cm), de geprinte veldkaart als overlay,
  objecten en spawns. Downloaden, op de server zetten of naar alle telefoons pushen. Zie [docs/KAARTEN.md](docs/KAARTEN.md).
- **Team (📅)**: veldenagenda met de open skirms van B&A, Combat City, Blood Bounds en Gladiator (automatisch
  opgehaald), een datumprikker, bevestigen met bericht naar alle telefoons en kaartpakket, aanmelden en carpool.
  Zie [docs/TEAM.md](docs/TEAM.md).
- **Spraak (ingebouwde Mumble-server)**: Mumla/Mumble loggen in met het PewPatrol-account; kanalen per team, een
  commandopost-kanaal en de PMR446-kanalen live mee te luisteren (Opus). Zie [docs/SPRAAK.md](docs/SPRAAK.md).
- **Video**: drones en bodycams live (RTMP/RTSP in, WebRTC in de webapp, RTSP voor ATAK) via MediaMTX, met de
  pewpatrol-accounts. Zie [docs/VIDEO.md](docs/VIDEO.md).
- **Federatie**: een veldserver (bijv. Flipper One met hotspot, SDR, LoRa en 5G) koppelt zich met één WebSocket aan de
  centrale server: kaart, chat, accounts, certificaten, spraak en video, met opsparen als 5G wegvalt. Zie
  [docs/FEDERATIE.md](docs/FEDERATIE.md).
- **ATAK-plugins (updateserver)**: plugin-APK's in de webapp slepen (📦 Bestanden); pewpatrol leest naam, versie,
  ATAK-versie en icoon uit de APK en biedt ze ATAK aan via `https://<host>:8443/api/packages` (`product.infz`, met
  clientcertificaat). Verbindingspakketten zetten de updateserver in ATAK vanzelf aan.
- **Teamsite**: handleiding voor nieuwe spelers (`site/atak.html`) en een overzicht van ATAK-plugins en ideeën met een
  gedeeld stembord (`site/atak-overzicht.html`, API `/api/public/ideeen/<bord>`).
- **Telefoon koppelen met QR of link**: eenmalige koppelcode (24 uur, 3×). QR voor ATAK en iTAK, een aparte
  pakketvorm voor iTAK, en een koppelpagina om naar de telefoon te sturen. Rekening gehouden met wat iOS anders doet
  (certificaatduur, p12-formaat, JSON bij inschrijven). Zie [docs/TELEFOONS.md](docs/TELEFOONS.md).
- **Rol kijker**: alles zien in de webapp, niets wijzigen (toeschouwers, demo).
- **TAK Protocol v1 (protobuf)** op de CoT-streams: ATAK schakelt na verbinden over (kleinere berichten, minder data
  en accu). Zelf geschreven naar de openbare protocolbeschrijving; uit te zetten met `cot.protobuf = false`.
- **Apparaatprofielen**: teamkleur, rol en callsign per speler (of telefoon) in de webapp zetten; ATAK haalt ze op bij
  elke verbinding (`/Marti/api/device/profile/connection`) en bij inschrijven, of meteen met "nu toepassen".
- **Terugkijken**: een speldag opnieuw afspelen op de kaart (tijdlijn, snelheid, chat van dat moment) en de sporen als GPX.
- **Kaartgereedschap commandopost**: meten (afstand en richting), digitale aanwijzer naar alle telefoons, speler
  volgen, MIL-STD-2525-kaders voor markers, teller voor ongelezen chat.
- **Beheer**: telefoon blokkeren op uid (verbinding dicht, inschrijven geweigerd), welkomstbericht per groep,
  Prometheus-metrics (`/metrics`), eigen positie van de (veld)server via gpsd.
- **Openbaar meekijken** met vertraging (WebSocket `/api/public/live`, zonder chat en privéberichten).

## Snel starten

```sh
pewpatrol init --hostname tak.example.nl      # maakt pewpatrol.toml
pewpatrol serve                                # CA, servercertificaat en database worden aangemaakt
# open http://<server>:8080 → installatiewizard (code staat in het log en in data/installatiecode)
```

Zonder webapp kan het ook via de CLI:

```sh
pewpatrol user add patrick --role admin --groups '*'
pewpatrol user add rick --groups Blauw
pewpatrol user rename glen glenn   # naam wijzigen; telefoons en teamgegevens gaan mee (ook: Spelers → ✏)
pewpatrol cert package rick                   # pewpatrol-rick.zip → openen in ATAK
pewpatrol cert list | pewpatrol cert revoke <serie>
pewpatrol token node-red                      # API-token
```

Telefoon koppelen: ATAK/iTAK → server `<hostname>`, poort 8089, SSL, "enroll for client certificate" met
gebruikersnaam/wachtwoord; of de QR-code uit de webapp (Quick Connect); of het verbindingspakket.

## Bouwen

```sh
nix shell nixpkgs#wasm-bindgen-cli_0_2_129 -c scripts/build.sh   # tests, webapp, dist/pewpatrol-{x86_64,aarch64}
cargo test -p pewpatrol                                          # unit-tests (CoT, CA, routering, PMR-DSP)
scripts/rooktest.sh                                              # end-to-end met echte TLS, openssl en curl
cargo run -p pewpatrol-ui -- http://127.0.0.1:8080               # webapp native, om te ontwikkelen
```

## Structuur

| Map | Inhoud |
|---|---|
| `crates/pewpatrol` | de server: `stream` (CoT TCP/TLS), `hub` (routering), `cot`, `ca`, `tls`, `marti`, `web`, `package`, `pmr/` (SDR-DSP), `db` |
| `crates/pewpatrol-api` | gedeelde types (instellingen en JSON-API) voor server en webapp |
| `crates/pewpatrol-ui` | webapp (egui/eframe → wasm), wordt in de server ingebakken |
| `kaarten/` | onderzoek airsoftvelden NL (VELDEN.md, GeoJSON, KML), ATAK-kaartbronnen (PDOK), veldkits (`velden/<veld>/`) |
| `docs/` | [ARCHITECTUUR.md](docs/ARCHITECTUUR.md), [ROADMAP.md](docs/ROADMAP.md), [SCREENSHOTS.md](docs/SCREENSHOTS.md), [KAARTEN.md](docs/KAARTEN.md), [MESHTASTIC.md](docs/MESHTASTIC.md), [TELEFOONS.md](docs/TELEFOONS.md), [SPRAAK.md](docs/SPRAAK.md), [TEAM.md](docs/TEAM.md), [VIDEO.md](docs/VIDEO.md), [FEDERATIE.md](docs/FEDERATIE.md) |
| `deploy/` | systemd-unit en voorbeeldconfig |
| `scripts/` | `build.sh`, `rooktest.sh`, `demo.py` (gesimuleerde spelers en PMR-testsignaal) |

## Licentie / License

PewPatrol mag je gebruiken onder **MIT** of **Apache-2.0**, naar keuze ([LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE)). Bijdragen vallen onder dezelfde twee licenties, tenzij anders vermeld.

Licensed under either of MIT or Apache-2.0 at your option. Unless you explicitly state otherwise, any contribution
you submit is dual licensed as above, without additional terms.

Gegevens van anderen: veldgrenzen uit OpenStreetMap (ODbL); luchtfoto's en kaarten van Kadaster/PDOK worden pas
tijdens gebruik opgehaald. De geprinte veldkaarten van de velden en de Meshtastic-woordenboeken (GPL-3.0) staan
niet in deze repo: de veldkaarten zijn van de velden zelf (zie [docs/KAARTEN.md](docs/KAARTEN.md)), de
woordenboeken downloadt pewpatrol zelf.

English: see <https://pewpatrol.nl/en/> for the background of this project.
