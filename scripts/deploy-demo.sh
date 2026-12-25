#!/usr/bin/env bash
# Publieke demo bijwerken: https://pewpatrol-demo.barfu.nl (NixOS).
# TAK-poorten van de demo: 18089/18443/18446, Mumble 18738 (de standaardpoorten zijn voor de echte server, pewpatrol.nl).
#   scripts/deploy-demo.sh                         SkirmTAK-release uit SKIRMTAK_VERSIE uitrollen
#   scripts/deploy-demo.sh --opnieuw               ook de demo-data wissen en opnieuw opzetten
#   scripts/deploy-demo.sh [--opnieuw] --bron [pad] SkirmTAK zelf bouwen uit $SKIRMTAK_BRON, ../skirmtak (of pad)
# Doel uit de omgeving of uit ~/.config/pewpatrol/deploy.env (zie deploy.env.example): PEWPATROL_DEMO_SSH en
# optioneel PEWPATROL_DEMO_BEHEERDER (beheeraccount bij een nieuwe demo, standaard `beheer`).
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/deploy-config.sh
deploy_vereist PEWPATROL_DEMO_SSH
CT=$PEWPATROL_DEMO_SSH
beheerder=${PEWPATROL_DEMO_BEHEERDER:-beheer}
[[ $beheerder =~ ^[a-z0-9_-]+$ ]] || { echo "fout: PEWPATROL_DEMO_BEHEERDER '$beheerder' is geen geldige gebruikersnaam" >&2; exit 1; }
. scripts/skirmtak-binary.sh
opnieuw=""
[ "${1:-}" = --opnieuw ] && { opnieuw=--opnieuw; shift; }
skirmtak_binary "$@"
bin="$SKIRMTAK_BIN"
"$bin" --version

echo "-- uitrollen naar $CT"
ssh "$CT" 'mkdir -p /usr/local/bin /usr/local/share/pewpatrol'
scp -q "$bin" "$CT:/usr/local/bin/pewpatrol.nieuw"
scp -q "$SKIRMTAK_DEMO_PY" "$CT:/usr/local/share/pewpatrol/demo.py"

{ echo "OPNIEUW=$opnieuw"; echo "BEHEERDER=$beheerder"; echo "$PEWPATROL_INSTELLINGEN"; cat <<'OP'
set -euo pipefail
mv /usr/local/bin/pewpatrol.nieuw /usr/local/bin/pewpatrol
chmod 755 /usr/local/bin/pewpatrol
D=/var/lib/pewpatrol
systemctl stop pewpatrol-spelers pewpatrol-mesh-sim pewpatrol 2>/dev/null || true
if [ "$OPNIEUW" = --opnieuw ]; then rm -rf "$D/data" "$D/pewpatrol.toml"; fi
mkdir -p "$D"
if [ ! -f "$D/pewpatrol.toml" ]; then
	cat > "$D/pewpatrol.toml" <<'EOF'
hostname = "pewpatrol-demo.barfu.nl"
data_dir = "/var/lib/pewpatrol/data"

[listen]
cot_tcp = "127.0.0.1:8088"
cot_tls = "0.0.0.0:18089"
marti = "0.0.0.0:18443"
enroll = "0.0.0.0:18446"
web = "0.0.0.0:8080"

[web]
public_view = true
public_delay_s = 30
login_hint = "Demo: log in met  demo / demo  (alleen kijken)"

[[web.fields]]
name = "Balls & Arrows, Lelystad"
lat = 52.52905
lon = 5.5287
zoom = 18.0

[pmr]
enabled = true
source = "file:/var/lib/pewpatrol/pmr.cu8"
format = "cu8"
EOF
fi
# sinds 2026-12-20 eigen poorten (de standaardpoorten zijn voor pewpatrol.nl)
sed -i 's/^cot_tls = "0.0.0.0:8089"/cot_tls = "0.0.0.0:18089"/; s/^marti = "0.0.0.0:8443"/marti = "0.0.0.0:18443"/; s/^enroll = "0.0.0.0:8446"/enroll = "0.0.0.0:18446"/' "$D/pewpatrol.toml"
# spraak (Mumble) op een eigen poort: 64738 is voor de echte server
if ! grep -q '^\[mumble\]' "$D/pewpatrol.toml"; then
	cat >> "$D/pewpatrol.toml" <<'EOF'

[mumble]
listen = "0.0.0.0:18738"
welcome = "Welkom bij de PewPatrol-demo. Onder PMR446 hoor je nagebootste portofoons; als demo-gebruiker kun je alleen luisteren."
EOF
fi
if ! grep -q '^\[\[meshtastic\]\]' "$D/pewpatrol.toml"; then
	cat >> "$D/pewpatrol.toml" <<'EOF'

# nagebootste node (demo.py --mesh): twee T1000-E-trackers en een telefoon met de ATAK-plugin
[[meshtastic]]
name = "veld-demo"
source = "tcp://127.0.0.1:4403"
team = "Cyan"
min_gap_ms = 2000

[meshtastic.names]
"!c0ffee01" = "sniper-lora, Rood"
"!c0ffee02" = "medic-lora, Blauw"
EOF
fi
pewpatrol_instellingen "$D/pewpatrol.toml"
[ -f "$D/pmr.cu8" ] || python3 /usr/local/share/pewpatrol/demo.py --pmr "$D/pmr.cu8"
chown -R pewpatrol:pewpatrol "$D"
pp() { runuser -u pewpatrol -- /usr/local/bin/pewpatrol --config "$D/pewpatrol.toml" "$@"; }
if ! pp user list 2>/dev/null | grep -q '^demo\b'; then
	echo "-- gebruikers aanmaken"
	pw=$(head -c 18 /dev/urandom | base64 | tr -dc 'a-zA-Z0-9' | head -c 16)
	echo -n "$pw" > "$D/beheer-wachtwoord"; chmod 600 "$D/beheer-wachtwoord"; chown pewpatrol "$D/beheer-wachtwoord"
	pp user add "$BEHEERDER" --role admin --groups '*' --password "$pw" >/dev/null
	pp user add demo --role kijker --groups '*' --password demo >/dev/null
	for n in viper hawk raven ghost; do pp user add $n --groups Blauw --password "$(head -c 12 /dev/urandom | base64)" >/dev/null; done
	for n in wolf cobra bear fox; do pp user add $n --groups Rood --password "$(head -c 12 /dev/urandom | base64)" >/dev/null; done
fi
systemctl start pewpatrol-mesh-sim pewpatrol pewpatrol-spelers
sleep 3
systemctl is-active pewpatrol pewpatrol-spelers pewpatrol-mesh-sim
OP
} | ssh "$CT" bash -s
echo "== https://pewpatrol-demo.barfu.nl"
