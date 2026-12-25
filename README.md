[English below](#english)

# PewPatrol: teamrepo

Dit is de repo van **PewPatrol**, een airsoftteam uit Nederland: de teamsite, onze velden en hoe we onze server uitrollen.

De TAK-server zelf is **[SkirmTAK](https://skirmtak.com)** ([GitHub](https://github.com/phendriksnl/skirmtak)). Die is in
december 2026 uit deze repo afgesplitst als algemeen open-sourceproduct voor airsoftteams. De geschiedenis van de code tot
dat moment staat hier nog in git.

| | |
|---|---|
| https://pewpatrol.nl | teamsite (`site/`), Engelse pagina op https://pewpatrol.nl/en/ |
| https://app.pewpatrol.nl | onze SkirmTAK-server (TAK: `pewpatrol.nl:8089`) |
| https://pewpatrol-demo.barfu.nl | publieke demo (log in met `demo` / `demo`) |

## Wat staat hier

| | |
|---|---|
| `site/` | teamsite: `index.html`, ATAK-uitleg (`atak.html`), ideeënbord (`atak-overzicht.html`, `sessie.html`), `en/` |
| `velden/<slug>/` | onze veldkits: `veld.toml`, `objecten.geojson` en de geprinte veldkaart `veldkaart.png` (niet in git, auteursrecht van het veld) |
| `scripts/deploy-prod.sh` | server bijwerken: SkirmTAK-release, teamsite en velden |
| `scripts/deploy-demo.sh` | demo bijwerken |
| `scripts/skirmtak-binary.sh` | haalt de SkirmTAK-versie uit `SKIRMTAK_VERSIE` op (met checksumcontrole), of bouwt hem met `--bron` |
| `scripts/veldkits/` | gereedschap om veldkaarten te georefereren en veldkits te maken |
| `SKIRMTAK_VERSIE` | welke SkirmTAK-release we draaien |

## Uitrollen

```sh
scripts/deploy-prod.sh             # SkirmTAK uit SKIRMTAK_VERSIE, plus teamsite en velden
scripts/deploy-prod.sh --site      # alleen de teamsite
scripts/deploy-prod.sh --bron      # SkirmTAK zelf bouwen uit $SKIRMTAK_BRON of ../skirmtak (nog niet uitgebrachte wijzigingen)
```

Waar de scripts naartoe uitrollen staat niet in de repo: zet de SSH-doelen, het pad naar het geheimenbestand en de
beheerders in de omgeving of in `~/.config/pewpatrol/deploy.env` (voorbeeld: [`deploy.env.example`](deploy.env.example)).

Nieuwe SkirmTAK-versie: zet het nummer in `SKIRMTAK_VERSIE` en draai `scripts/deploy-prod.sh`. Terug naar de vorige
binary kan op de server met `mv /usr/local/bin/pewpatrol.vorig /usr/local/bin/pewpatrol && systemctl restart pewpatrol`.

De server heet op de container nog `pewpatrol` (service, gebruiker, `/var/lib/pewpatrol`, `pewpatrol.toml`,
`data/pewpatrol.db`). SkirmTAK leest die database gewoon; zo bleven de CA en alle gekoppelde telefoons werken. Onze
eigen instellingen staan in de config: `language = "nl"` (teksten naar telefoons en Mumble), `web.naam = "PewPatrol"`
en `mqtt.prefix = "pewpatrol"`; het deploy-script vult ze aan als ze ontbreken.

Velden: SkirmTAK leest eigen veldkits uit `data/velden/<slug>/`. Het deploy-script zet `velden/` daar neer, dus ook de
veldkaarten die niet in git staan. Een nieuw veld: map in `velden/`, zie de
[SkirmTAK-docs over kaarten](https://github.com/phendriksnl/skirmtak/blob/main/docs/nl/KAARTEN.md).

---

## English

This is the repository of **PewPatrol**, an airsoft team from the Netherlands: our team site, our fields and how we deploy
our server. The TAK server itself is **[SkirmTAK](https://skirmtak.com)**, which was split off from this repository in
December 2026 as a general open-source product for airsoft teams. See https://pewpatrol.nl/en/ for the story.
