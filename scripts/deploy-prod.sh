#!/usr/bin/env bash
# De echte server bijwerken: https://pewpatrol.nl (teamsite) en https://app.pewpatrol.nl (SkirmTAK), CT 142 op slachtedyk.
# De container zelf staat in de homelab-repo (nix/hosts.nix "pewpatrol", nix/services/pewpatrol.nix).
#   scripts/deploy-prod.sh                SkirmTAK-release uit SKIRMTAK_VERSIE + teamsite + velden uitrollen
#   scripts/deploy-prod.sh --bron [pad]   SkirmTAK zelf bouwen uit ~/projecten/skirmtak (of pad)
#   scripts/deploy-prod.sh --site         alleen de teamsite
# De service heet nog `pewpatrol` (binary /usr/local/bin/pewpatrol, data /var/lib/pewpatrol): zo blijven database,
# CA en alle telefoons gewoon werken. De vorige binary blijft staan als /usr/local/bin/pewpatrol.vorig.
# Bij de eerste keer: config aanmaken en de beheerders uit ~/.config/homelab/geheimen.env (PEWPATROL_PATRICK,
# PEWPATROL_IAN). Bestaande gebruikers en data blijven altijd staan.
set -euo pipefail
cd "$(dirname "$0")/.."
CT=root@10.10.20.142
. scripts/skirmtak-binary.sh

echo "-- teamsite naar $CT:/var/www/pewpatrol"
tar -C site -cf - . | ssh "$CT" 'mkdir -p /var/www/pewpatrol && tar --no-same-owner -C /var/www/pewpatrol -xf -'
[ "${1:-}" = --site ] && { echo "== https://pewpatrol.nl"; exit 0; }

skirmtak_binary "$@"
"$SKIRMTAK_BIN" --version

echo "-- velden (met de veldkaarten die niet in git staan) naar $CT:/var/lib/pewpatrol/data/velden"
tar -C velden -cf - . | ssh "$CT" 'mkdir -p /var/lib/pewpatrol/data/velden && tar --no-same-owner -C /var/lib/pewpatrol/data/velden -xf -'

echo "-- uitrollen naar $CT"
ssh "$CT" 'mkdir -p /usr/local/bin'
scp -q "$SKIRMTAK_BIN" "$CT:/usr/local/bin/pewpatrol.nieuw"

# wachtwoorden via stdin, niet op de commandoregel
set -a; . ~/.config/homelab/geheimen.env; set +a
{
	printf 'PW_PATRICK=%q\nPW_IAN=%q\n' "$PEWPATROL_PATRICK" "$PEWPATROL_IAN"
	echo "$PEWPATROL_INSTELLINGEN"
	cat <<'OP'
set -euo pipefail
[ -x /usr/local/bin/pewpatrol ] && cp -p /usr/local/bin/pewpatrol /usr/local/bin/pewpatrol.vorig
mv /usr/local/bin/pewpatrol.nieuw /usr/local/bin/pewpatrol
chmod 755 /usr/local/bin/pewpatrol
D=/var/lib/pewpatrol
mkdir -p "$D"
if [ ! -f "$D/pewpatrol.toml" ]; then
	echo "-- config aanmaken"
	cat > "$D/pewpatrol.toml" <<'EOF'
# PewPatrol, de echte server (SkirmTAK). Wijzigen kan ook in de webapp (⚙ Instellingen).
hostname = "pewpatrol.nl"
extra_names = ["tak.pewpatrol.nl", "app.pewpatrol.nl"]
data_dir = "/var/lib/pewpatrol/data"

[listen]
cot_tcp = "127.0.0.1:8088"
cot_tls = "0.0.0.0:8089"
marti = "0.0.0.0:8443"
enroll = "0.0.0.0:8446"
web = "0.0.0.0:8080"

[ca]
organization = "PewPatrol"
org_unit = "TAK"

[web]
public_view = false

[[web.fields]]
name = "Balls & Arrows, Lelystad"
lat = 52.52905
lon = 5.5287
zoom = 18.0
EOF
fi
pewpatrol_instellingen "$D/pewpatrol.toml"
chown -R pewpatrol:pewpatrol "$D"
pp() { runuser -u pewpatrol -- /usr/local/bin/pewpatrol --config "$D/pewpatrol.toml" "$@"; }
for u in patrick ian; do
	if ! pp user list 2>/dev/null | grep -q "^$u\b"; then
		pw=PW_${u^^}
		echo "-- beheerder $u aanmaken"
		pp user add "$u" --role admin --groups '*' --password "${!pw}" >/dev/null
	fi
done
systemctl restart pewpatrol
sleep 3
systemctl is-active pewpatrol
OP
} | ssh "$CT" bash -s
echo "== https://app.pewpatrol.nl (TAK: pewpatrol.nl:8089)"
