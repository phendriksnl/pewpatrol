# Roadmap

Volgorde is een voorstel; zie ook de vergelijking in [ARCHITECTUUR.md](ARCHITECTUUR.md).

## 1. In gebruik nemen (eerst)
- [ ] Testen met echte telefoons: ATAK-CIV (inschrijven via 8446, QR quick connect, verbindingspakket), iTAK, WinTAK.
  Let op: ATAK vertrouwt de eigen CA op 8446 niet vanzelf. Daarom eerst het pakket, of `ca.public_cert`
  (Let's Encrypt) op 8446.
- [ ] Data package "send to server" en ophalen door een andere telefoon (op een toestel testen).
- [x] Vanuit de webapp naar iedereen pushen (CoT `b-f-t-r` fileshare), voor kaartpakketten.
- [ ] Deploy op CT 142 `pewpatrol` (of nieuwe CT) naast/in plaats van OTS op CT 141; leden en Meshtastic-kanaal
  overnemen. systemd-unit staat in `deploy/`.
- [x] Kaartpakketten per veld (luchtfoto MBTiles, veldkaart-overlay, objecten, kaartbronnen) downloaden/op server/pushen.
- [ ] Testen op een toestel of de MBTiles uit het pakket automatisch onder de kaartlagen komt.
- [ ] Meer veldkits (Emmeloord, Gladiator, …) met hun veldkaarten.

## 2. Flipper One (veldmodus)
Flipper One (crowdfunding nov 2026): RK3576 (4×A72 + 4×A53), 4–16 GB, Linux (mainline), wifi 6E,
2× gigabit, M.2-modules: **LoRa** (SX1262, Meshtastic/MeshCore/Reticulum), **SDR** (24–1700 MHz,
10 MHz bandbreedte, nog niet definitief), **5G** (Quectel RM520N-GL, sub-6, nano-SIM/eSIM).
- [x] Statische aarch64-musl-binary (`scripts/build.sh` → `dist/pewpatrol-aarch64`), geen C-afhankelijkheden.
- [x] PMR446-ontvanger (SDR) met live kanalen en opnames.
- [ ] **Veldmodus**: Flipper als hotspot, telefoons verbinden met de Flipper (geen 4G nodig op het veld).
- [ ] **Uplink**: de veld-pewpatrol verbindt via 5G als client met de centrale server (CoT over TLS met een
  servercertificaat) en stuurt alles door, in beide richtingen. Lussen voorkomen met een `<_flow-tags_>`/uid-cache.
  Valt 5G weg, dan blijft het veld gewoon werken; daarna wordt de laatste stand gesynchroniseerd.
- [x] **Meshtastic-gateway**: USB-serieel (RAK4631, T1000-E) en TCP-API (4403, ook `meshtasticd` op de Flipper).
  Posities, ATAK-plugin (TAKPacket), tekst; chat/omroep naar het mesh. Vervangt de MQTT-route van OTS.
- [ ] Testen met echte nodes (RAK4631/T1000-E) en de ATAK-Meshtastic-plugin; privéberichten mesh ↔ TAK.
- [ ] Statusscherm op het LCD van de Flipper (256×144): verbonden spelers, PMR-activiteit, uplink. Wacht op de MCU-API.
- [ ] SDR-extra's: ADS-B (readsb/dump1090 → CoT `a-n-A`), AIS (AIS-catcher), en "RF-activiteit" als
  spelelement (welk PMR-kanaal en welke CTCSS-code een team gebruikt).

## Team (afspreken)
- [x] Veldenagenda (skirmincontrol, onecheckin, WooCommerce, vaste regel), datumprikker, bevestigen met
  ATAK-bericht en kaartpakket, herinnering, aanmelden, carpool. Zie docs/TEAM.md.
- [ ] iCal-feed per speler (bevestigde skirms in de telefoonagenda).
- [ ] Uitrusting en chrono: replica's met joule per speler, naast de limiet van het veld; wie neemt wat mee.
- [ ] Prikbord met "alert iedereen" (ATAK-chat, eventueel WhatsApp via CallMeBot of e-mail).
- [ ] Pot: entree, BB's en benzine verdelen ("wie betaalt wie").

## 3. Spraak ("Mumble-achtig")
- [x] PMR-kanalen live in de webapp (WebSocket PCM, WebAudio).
- [x] Ingebouwde Mumble-server met login via de pewpatrol-accounts: kanalen per team, commandopost, en per
  PMR-kanaal een bot die de ontvangen audio uitzendt (Opus). Zie docs/SPRAAK.md.
- [ ] Testen met Mumla/Mumble op echte telefoons en met de ATAK-Mumble-plugin.
- [ ] Fluisteren naar doelen (VoiceTarget), bijv. HQ naar alle teamleiders.
- [ ] Spraak in de webapp (push-to-talk vanuit de commandopost, WebAudio + Opus).
- [ ] Terugspreken van de commandopost naar PMR via een zender, alleen als het wettelijk mag (PMR446:
  vergunningvrij, maar alleen met goedgekeurde portofoons met vaste antenne). Dus waarschijnlijk niet via de SDR.

## 4. TAK-functies
- [ ] Data Sync / missies (`/Marti/api/missions/*`): aanmaken, abonneren, content, CoT per missie.
- [ ] TAK-protocol v1 (protobuf, `0xbf`-framing) naast XML: zuiniger op 4G/LoRa.
- [ ] Video: MediaMTX-koppeling (zoals takdash: alleen `drone*`-streams publiek), of eigen RTSP/HLS-proxy.
- [ ] Federatie met andere TAK-servers (federation v2, 9001).
- [ ] Device profiles (`/Marti/api/device/profile/connection`): kaartbronnen en instellingen automatisch naar
  nieuwe telefoons.
- [ ] Spoor terugkijken in de webapp (after-action review) en export naar KML/GPX.

## 5. Dashboard (takdash) samenvoegen
- [ ] De publieke vertraagde kaart (`takdash.barfu.nl`) en de HQ-functies uit `atak/dashboard` zitten nu in pewpatrol
  (`/api/public/live`, Commandopost). Nog: publieke kijkpagina zonder login in de webapp, en `/api/leden` voor de teamsite.
