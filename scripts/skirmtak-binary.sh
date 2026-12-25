# Te sourcen door de deploy-scripts. Zet $SKIRMTAK_BIN (x86_64-musl) en $SKIRMTAK_DEMO_PY.
#   standaard: de release uit SKIRMTAK_VERSIE van github.com/phendriksnl/skirmtak (met SHA256SUMS-controle)
#   --bron [pad]: zelf bouwen uit een checkout (standaard $SKIRMTAK_BRON, anders ../skirmtak naast deze repo),
#   voor nog niet uitgebrachte wijzigingen
skirmtak_binary() {
	local root versie
	root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
	if [ "${1:-}" = --bron ]; then
		local bron="${2:-${SKIRMTAK_BRON:-$(dirname "$root")/skirmtak}}"
		echo "-- SkirmTAK bouwen uit $bron (tests, webapp, x86_64-musl)"
		(cd "$bron" && /nix/var/nix/profiles/default/bin/nix --extra-experimental-features 'nix-command flakes' \
			shell nixpkgs#wasm-bindgen-cli_0_2_129 -c scripts/build.sh --snel >/tmp/skirmtak-build.log 2>&1) ||
			{ tail -30 /tmp/skirmtak-build.log; return 1; }
		SKIRMTAK_BIN="$bron/dist/skirmtak-x86_64"
		SKIRMTAK_DEMO_PY="$bron/scripts/demo.py"
		return 0
	fi
	versie="$(tr -d ' \n' < "$root/SKIRMTAK_VERSIE")"
	local dir="$root/.skirmtak/$versie" url="https://github.com/phendriksnl/skirmtak/releases/download/v$versie"
	if [ ! -x "$dir/skirmtak-x86_64" ]; then
		echo "-- SkirmTAK $versie downloaden"
		mkdir -p "$dir"
		curl -fsSL -o "$dir/skirmtak-x86_64" "$url/skirmtak-x86_64"
		curl -fsSL -o "$dir/SHA256SUMS" "$url/SHA256SUMS"
		(cd "$dir" && sha256sum --ignore-missing -c SHA256SUMS >/dev/null) || { echo "checksum klopt niet"; rm -rf "$dir"; return 1; }
		curl -fsSL -o "$dir/demo.py" "https://raw.githubusercontent.com/phendriksnl/skirmtak/v$versie/scripts/demo.py"
		chmod +x "$dir/skirmtak-x86_64"
	fi
	SKIRMTAK_BIN="$dir/skirmtak-x86_64"
	SKIRMTAK_DEMO_PY="$dir/demo.py"
}

# Instellingen die PewPatrol anders heeft dan de SkirmTAK-standaard; voegt alleen toe wat ontbreekt.
# Gebruik op de server: pewpatrol_instellingen /var/lib/pewpatrol/pewpatrol.toml
PEWPATROL_INSTELLINGEN='pewpatrol_instellingen() {
	local C="$1"
	grep -q "^language = " "$C" || sed -i "0,/^\[/s//language = \"nl\"\n\n[/" "$C"
	awk "/^\[web\]/{w=1;next} /^\[/{w=0} w&&/^naam = /{f=1} END{exit !f}" "$C" || sed -i "/^\[web\]\$/a naam = \"PewPatrol\"" "$C"
	grep -q "^\[mqtt\]" "$C" || printf "\n[mqtt]\nprefix = \"pewpatrol\"\n" >> "$C"
}'
