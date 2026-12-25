# CLAUDE.md / AGENTS.md: pewpatrol

Instructies voor AI-agents (Claude Code, opencode, …) en voor mensen die hier werken.
`AGENTS.md` is een symlink naar dit bestand.

## In één alinea

Teamrepo van het Nederlandse airsoftteam PewPatrol: de statische teamsite (`site/`, pewpatrol.nl), de veldkits van
onze velden (`velden/`) en de scripts waarmee we onze server uitrollen. De TAK-server zelf is
[SkirmTAK](https://github.com/phendriksnl/skirmtak); die is in december 2026 uit deze repo afgesplitst en wordt hier
alleen nog als release gepind (`SKIRMTAK_VERSIE`). Er is geen Rust-code meer in deze repo. Licentie MIT OR Apache-2.0.

## Taal en stijl

- README, site, commentaar en commitberichten in het **Nederlands** (de README heeft ook een Engels deel,
  `site/en/` is de Engelse pagina). Volg wat er in het bestand staat.
- Site is handgeschreven HTML/CSS zonder bouwstap; scripts zijn bash (`set -euo pipefail`) en Python.
- Veldkits volgen het formaat van SkirmTAK (`veld.toml` + `objecten.geojson`), zie `docs/nl/KAARTEN.md` in de
  SkirmTAK-repo.

## Harde regels

1. **Deze repo is publiek** (GitHub). Zet er geen interne IP-adressen, hostnamen van privé-infrastructuur,
   containernummers, SSH-doelen, thuispaden, persoonsgegevens van spelers (echte namen, e-mail, telefoonnummers),
   wachtwoorden, tokens of verwijzingen naar geheimenbestanden in, ook niet in commitberichten.
2. **Andere sessies en mensen werken hier ook.** Eerst `git pull --ff-only` en de branch controleren met
   `git rev-parse --abbrev-ref HEAD`. Werk aan SkirmTAK zelf hoort in de SkirmTAK-repo (met eigen branches zoals
   `ian`, `drone`, `surrealdb`, `berichtstromen`), niet hier.
3. **Niet uitrollen** (`scripts/deploy-*.sh`) zonder expliciete opdracht: die raken de echte teamserver en de
   publieke demo. Niet committen of pushen zonder opdracht.
4. Veldkaarten van anderen (`velden/*/veldkaart.png`) staan bewust niet in git (auteursrecht): niet toevoegen.
   `/.skirmtak/` (gedownloade releases) en `/data` blijven ook buiten git.
5. Wachtwoorden gaan naar de server via stdin vanuit een bestand buiten de repo, nooit als argument of in een
   bestand in de repo.

## Kaart

| Pad | Wat |
|---|---|
| `site/` | teamsite: `index.html`, `atak.html` (ATAK-uitleg), `atak-overzicht.html/.json` en `sessie.html` (ideeënbord), `evenement.html`, `veldnode.html`, `roadmap/`, `en/`, `img/`, `leden.json` (callsigns en rollen) |
| `velden/<slug>/` | veldkits: `veld.toml`, `objecten.geojson`; `veldkaart.png` alleen lokaal |
| `SKIRMTAK_VERSIE` | welke SkirmTAK-release de deploy-scripts ophalen |
| `scripts/skirmtak-binary.sh` | wordt gesourcet: haalt de release uit `SKIRMTAK_VERSIE` op met SHA256SUMS-controle, of bouwt met `--bron [pad]` uit een SkirmTAK-checkout |
| `scripts/deploy-prod.sh` | teamsite, velden en SkirmTAK naar de echte server (`--site`: alleen de site; `--bron`) |
| `scripts/deploy-demo.sh` | publieke demo bijwerken (`--opnieuw` wist de demo-data) |
| `scripts/deploy-config.sh`, `deploy.env.example` | doelen, geheimenpad en beheerders uit de omgeving of het lokale `~/.config/pewpatrol/deploy.env` (niet in git) |
| `scripts/actiepunten.cjs`, `actiepunten.css` | genereert de actiepuntenpagina uit docs van een naastgelegen SkirmTAK-checkout (Node + `marked`) |
| `scripts/veldkits/` | veldkaarten georefereren en veldkits maken (`georef/`, `veldkit-ba-lelystad.py`) |

## Bouwen, testen, uitrollen

Er is geen build. De site bekijk je lokaal met bijvoorbeeld `python3 -m http.server -d site`.

```sh
scripts/deploy-prod.sh            # SkirmTAK uit SKIRMTAK_VERSIE + teamsite + velden (alleen op verzoek)
scripts/deploy-prod.sh --site     # alleen de teamsite
scripts/deploy-demo.sh            # demo (alleen op verzoek)
```

Nieuwe SkirmTAK-versie: nummer in `SKIRMTAK_VERSIE` zetten (de release moet op GitHub bestaan met `SHA256SUMS`),
daarna uitrollen. De service op de server heet nog `pewpatrol`; de vorige binary blijft als `.vorig` staan.

## Controleren voor je klaar bent

```sh
bash -n scripts/*.sh                       # syntaxis van de scripts
python3 -m json.tool site/leden.json >/dev/null && python3 -m json.tool site/atak-overzicht.json >/dev/null
git status --short && git diff --stat      # alleen bedoelde bestanden, geen veldkaarten of .skirmtak/
```

Loop `git diff` na op interne adressen, namen en geheimen (regel 1) voordat iemand commit.
