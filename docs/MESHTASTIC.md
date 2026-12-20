# Meshtastic (LoRa) koppelen

Eén Meshtastic-node aan de server maakt het mesh onderdeel van het spel. Dat werkt ook op het veld zonder 4G.

```
 T1000-E (tracker, geen telefoon) ─┐
 telefoon + RAK + ATAK-plugin ─────┤  LoRa 868 MHz  ── node aan de server ── pewpatrol ── ATAK/iTAK (4G/wifi), webapp
 telefoon + node + Meshtastic-app ─┘                   (USB of TCP)
```

## Aansluiten

| Node | Verbinding | `source` |
|---|---|---|
| RAK4631 (WisBlock), Seeed T1000-E, Heltec, T-Beam, … | USB-kabel aan de server/laptop/Flipper | `serial:/dev/ttyACM0` (soms `/dev/ttyUSB0`) |
| Node met wifi (ESP32) of ethernet (RAK13800) | netwerk | `tcp://192.168.x.y:4403` |
| `meshtasticd` op Linux (bijv. Flipper One met SX1262, Raspberry Pi met LoRa-HAT) | lokaal | `tcp://127.0.0.1:4403` |

Bluetooth wordt niet ondersteund. De T1000-E en RAK4631 hebben geen wifi, dus gebruik daarvoor USB.
Op Linux moet de pewpatrol-gebruiker in de groep `dialout` zitten (`usermod -aG dialout pewpatrol`).

Webapp → ⚙ Instellingen → **📶 Meshtastic** → *gateway toevoegen*. Na opslaan herstart je de server. Of in `pewpatrol.toml`:

```toml
[[meshtastic]]
name = "veld"
source = "serial:/dev/ttyACM0"
channel = 0                 # kanaalindex op de node (0 = primair)
groups = ["*"]              # wie de mesh-spelers ziet / wat naar het mesh gaat
team = "Cyan"               # teamkleur voor trackers zonder ATAK
role = "Team Member"
stale_min = 30              # na 30 min zonder positie van de kaart
chat_to_mesh = true         # chat, omroep en noodmeldingen naar het mesh
chat_as_text = true         # ook als tekst (voor wie alleen de Meshtastic-app heeft)
positions_to_mesh_s = 0     # posities van TAK-spelers naar het mesh, s per speler (0 = uit)
min_gap_ms = 5000           # pauze tussen eigen uitzendingen
hop_limit = 3

[meshtastic.names]          # node → callsign en team (Nederlandse kleuren mogen)
"!a1b2c3d4" = "viper, Blauw"
"!0badf00d" = "sniper, Rood"
```

Het tabblad **📶 Mesh** toont per gateway:
- de verbinding en de eigen node;
- per node de naam, callsign, laatst gehoord, SNR, hops, batterij en positie (klik → kaart);
- een tekstvak om een bericht het mesh in te sturen.

## Wat er gebeurt

**Van het mesh naar de server:**
- **Positie van een node** (`POSITION_APP`): wordt een speler op de kaart met uid `MESH-!a1b2c3d4` en de callsign
  uit `names` of de Meshtastic-naam. Een T1000-E-kaartje in de broekzak volstaat dus.
- **ATAK-plugin** (`ATAK_PLUGIN`, TAKPacket): de echte ATAK-uid, callsign, teamkleur, rol, koers, snelheid en
  batterij. GeoChat komt in "All Chat Rooms", of privé als hij aan iemand gericht is. Van zo'n node wordt de
  gewone Meshtastic-positie genegeerd, zodat de speler niet dubbel op de kaart staat.
- **Tekstbericht** (`TEXT_MESSAGE_APP`): komt als chat in "All Chat Rooms".
- Node-info en telemetrie: naam, hardware en batterij in het Mesh-tabblad.

**Van de server naar het mesh:**
- **Chat** (niet-privé), **omroep/alarm** en **noodmeldingen**: als ATAK-plugin-chat en, met `chat_as_text`, ook als
  tekst `callsign: bericht`.
- **Posities** van TAK-spelers alleen als `positions_to_mesh_s` > 0. Kies ruim (120 s of meer).
- Wat uit een mesh komt, gaat nooit terug het mesh in. Er ontstaan dus geen lussen, ook niet met meerdere gateways.

## Zendtijd

EU 868 MHz: Meshtastic gebruikt 869,525 MHz (10% duty cycle). Met de standaard *LongFast* duurt een bericht
ongeveer 0,3–1 s. Alle nodes delen die zendtijd. Daarom:
- heeft chat voorrang in de wachtrij;
- vervangt een nieuwe positie van dezelfde speler de oude die nog wacht;
- is de wachtrij maximaal 30 berichten;
- zit er een minimale pauze (`min_gap_ms`) tussen eigen uitzendingen.

Zet posities op de trackers zelf op bijvoorbeeld 60 s (*smart position* aan).

## Blauw en Rood gescheiden

Het mesh-kanaal is gedeeld: wie het kanaal (PSK) heeft, hoort alles. Voor gescheiden teams:
- geef elk team een eigen kanaal en PSK;
- zet per team een gateway met `channel = 1` of `2` en `groups = ["Blauw"]` of `["Rood"]`.

## Getest

- **Geautomatiseerd** (`cargo test`):
  - een nagebootste node via TCP: config-uitwisseling, een tracker met naam en team uit `names`, een ATAK-pluginspeler met rol en batterij, en tekst;
  - chat van de commandopost als TAKPacket + tekst naar de node;
  - geen terugkoppeling;
  - debugtekst van de firmware tussen de frames wordt overgeslagen.
- **De publieke demo** draait met een nagebootste node (`scripts/demo.py --mesh`).
- **Nog te doen:** een test met echte RAK4631- en T1000-E-nodes en de ATAK-plugin op het veld.
