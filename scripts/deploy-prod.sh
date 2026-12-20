#!/usr/bin/env bash
# De echte server bijwerken: https://pewpatrol.nl (teamsite) en https://app.pewpatrol.nl (webapp), CT 142 op slachtedyk.
# De container zelf staat in de homelab-repo (nix/hosts.nix "pewpatrol", nix/services/pewpatrol.nix).
#   scripts/deploy-prod.sh           binary bouwen (x86_64-musl, met webapp) en uitrollen; teamsite (site/) mee
#   scripts/deploy-prod.sh --site    alleen de teamsite
# Bij de eerste keer: config aanmaken en de beheerders uit ~/.config/homelab/geheimen.env (PEWPATROL_PATRICK,
# PEWPATROL_IAN). Bestaande gebruikers en data blijven altijd staan.
# Vereist: crates/pewpatrol-ui/dist is gebouwd (scripts/build.sh).
set -euo pipefail
cd "$(dirname "$0")/.."
CT=root@10.10.20.142

echo "-- teamsite naar $CT:/var/www/pewpatrol"
tar -C site -cf - . | ssh "$CT" 'mkdir -p /var/www/pewpatrol && tar --no-same-owner -C /var/www/pewpatrol -xf -'
[ "${1:-}" = --site ] && { echo "== https://pewpatrol.nl"; exit 0; }

echo "-- bouwen (x86_64-unknown-linux-musl)"
cargo zigbuild -q --release -p pewpatrol --target x86_64-unknown-linux-musl
bin=target/x86_64-unknown-linux-musl/release/pewpatrol

echo "-- uitrollen naar $CT"
ssh "$CT" 'mkdir -p /usr/local/bin'
scp -q "$bin" "$CT:/usr/local/bin/pewpatrol.nieuw"

# wachtwoorden via stdin, niet op de commandoregel
set -a; . ~/.config/homelab/geheimen.env; set +a
{
	printf 'PW_PATRICK=%q\nPW_IAN=%q\n' "$PEWPATROL_PATRICK" "$PEWPATROL_IAN"
	cat <<'OP'
set -euo pipefail
mv /usr/local/bin/pewpatrol.nieuw /usr/local/bin/pewpatrol
chmod 755 /usr/local/bin/pewpatrol
D=/var/lib/pewpatrol
mkdir -p "$D"
if [ ! -f "$D/pewpatrol.toml" ]; then
	echo "-- config aanmaken"
	cat > "$D/pewpatrol.toml" <<'EOF'
# PewPatrol, de echte server. Wijzigen kan ook in de webapp (⚙ Instellingen).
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
