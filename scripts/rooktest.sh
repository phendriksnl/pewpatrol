#!/usr/bin/env bash
# Rooktest van een echte server op hoge poorten in een tijdelijke map:
# inschrijven (CSR via 8446, zoals ATAK), CoT over TLS met clientcertificaat, routering naar een
# tweede client, Marti-API met certificaat, web-API (login, chat), intrekken -> verbinding geweigerd.
#   scripts/rooktest.sh [pad/naar/pewpatrol]
set -euo pipefail
cd "$(dirname "$0")/.."
BIN=${1:-target/debug/pewpatrol}
[ -x "$BIN" ] || cargo build -q -p pewpatrol
BIN=$(realpath "$BIN")
T=$(mktemp -d /tmp/opencode/pewpatrol-rook.XXXX)
trap 'kill $PID 2>/dev/null || true; rm -rf "$T"' EXIT
cd "$T"
cat > pewpatrol.toml <<EOF
hostname = "localhost"
extra_names = ["127.0.0.1"]
data_dir = "$T/data"
[listen]
cot_tcp = "127.0.0.1:18088"
cot_tls = "127.0.0.1:18089"
marti = "127.0.0.1:18443"
enroll = "127.0.0.1:18446"
web = "127.0.0.1:18080"
EOF
ok() { echo "  ✔ $*"; }
fout() { echo "  ✘ $*"; exit 1; }

"$BIN" user add beheer --role admin --password 'beheer-geheim' >/dev/null
"$BIN" user add rick --groups Blauw --password 'rick-geheim' >/dev/null
"$BIN" user add ian --groups Blauw --password 'ian-geheim' >/dev/null
RUST_LOG=pewpatrol=debug "$BIN" serve >server.log 2>&1 &
PID=$!
for _ in $(seq 50); do curl -sf http://127.0.0.1:18080/api/status >/dev/null && break; sleep 0.2; done
CA=data/ca/ca.pem

echo "inschrijven"
for u in rick ian; do
  openssl req -new -newkey rsa:2048 -nodes -keyout $u.key -subj "/CN=$u" -out $u.csr 2>/dev/null
  code=$(curl -s -o /dev/null -w '%{http_code}' --cacert $CA -u "$u:fout" -X POST --data-binary @$u.csr "https://localhost:18446/Marti/api/tls/signClient/v2?clientUid=ANDROID-$u")
  [ "$code" = 401 ] && ok "fout wachtwoord $u geweigerd" || fout "fout wachtwoord gaf $code"
  curl -sf --cacert $CA -u "$u:$u-geheim" -H 'Accept: application/json' -X POST \
    --data-binary "$(grep -v -- ----- $u.csr)" "https://localhost:18446/Marti/api/tls/signClient/v2?clientUid=ANDROID-$u" > $u.json
  python3 -c "import json,sys;d=json.load(open('$u.json'));print('-----BEGIN CERTIFICATE-----\n'+d['signedCert']+'\n-----END CERTIFICATE-----')" > $u.pem
  openssl verify -CAfile $CA $u.pem >/dev/null && ok "certificaat $u ondertekend door CA"
done
curl -sf --cacert $CA -u rick:rick-geheim https://localhost:18446/Marti/api/tls/config | grep -q PewPatrol && ok "tls/config"

echo "CoT over TLS"
sa() { echo "<event version=\"2.0\" uid=\"ANDROID-$1\" type=\"a-f-G-U-C\" how=\"m-g\" time=\"2026-12-20T10:00:00Z\" start=\"2026-12-20T10:00:00Z\" stale=\"2099-01-01T00:00:00Z\"><point lat=\"52.53\" lon=\"5.52\" hae=\"0\" ce=\"9\" le=\"9\"/><detail><contact callsign=\"$1\" endpoint=\"*:-1:stcp\"/><__group name=\"Cyan\" role=\"Team Member\"/><takv platform=\"ATAK-CIV\" version=\"5.6\" device=\"test\" os=\"34\"/></detail></event>"; }
# ian luistert, rick stuurt
( sa ian; sleep 3 ) | timeout 5 openssl s_client -quiet -connect 127.0.0.1:18089 -CAfile $CA -cert ian.pem -key ian.key 2>/dev/null > ian.out &
IAN=$!
sleep 1
( sa rick; sleep 1; echo '<event version="2.0" uid="ping-rick" type="t-x-c-t" how="h-g-i-g-o" time="t" start="t" stale="t"><point lat="0" lon="0" hae="0" ce="0" le="0"/><detail/></event>'; sleep 1 ) \
  | timeout 4 openssl s_client -quiet -connect 127.0.0.1:18089 -CAfile $CA -cert rick.pem -key rick.key 2>/dev/null > rick.out || true
wait $IAN || true
grep -q 'uid="ANDROID-rick"' ian.out && ok "positie rick kwam bij ian (zelfde groep)" || fout "ian kreeg niets: $(cat ian.out)"
grep -q 't-x-c-t-r' rick.out && ok "pong op ping" || fout "geen pong"
grep -q 'uid="ANDROID-ian"' rick.out && ok "rick kreeg bij verbinden de laatste positie van ian (replay)" || fout "geen replay"

echo "zonder certificaat"
out=$(echo x | timeout 3 openssl s_client -quiet -connect 127.0.0.1:18089 -CAfile $CA 2>&1 || true)
echo "$out" | grep -qi 'alert\|error\|certificate required' && ok "8089 weigert zonder clientcertificaat" || fout "8089 zonder cert: $out"

echo "Marti-API met certificaat"
curl -sf --cacert $CA --cert rick.pem --key rick.key https://localhost:18443/Marti/api/clientEndPoints | grep -q ANDROID-rick && ok "clientEndPoints"
curl -sf --cacert $CA --cert rick.pem --key rick.key https://localhost:18443/Marti/api/groups/all | grep -q Blauw && ok "groups/all: Blauw"
echo "test-data-package" > dp.zip
url=$(curl -sf --cacert $CA --cert rick.pem --key rick.key -F assetfile=@dp.zip "https://localhost:18443/Marti/sync/missionupload?filename=dp.zip&creatorUid=ANDROID-rick")
hash=${url##*=}
curl -sf --cacert $CA --cert ian.pem --key ian.key "https://localhost:18443/Marti/sync/content?hash=$hash" | grep -q test-data-package && ok "data package uploaden en ophalen"
curl -sf --cacert $CA --cert ian.pem --key ian.key "https://localhost:18443/Marti/sync/search" | grep -q dp.zip && ok "sync/search"

echo "web-API"
curl -sf -c jar -H 'Content-Type: application/json' -d '{"username":"beheer","password":"beheer-geheim"}' http://127.0.0.1:18080/api/login >/dev/null && ok "login"
curl -sf -b jar http://127.0.0.1:18080/api/users | grep -q '"rick"' && ok "gebruikerslijst"
code=$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:18080/api/users); [ "$code" = 401 ] && ok "zonder login 401"
curl -sf -b jar -H 'Content-Type: application/json' -d '{"username":"nieuw","groups":["Rood"]}' http://127.0.0.1:18080/api/users | grep -q quick_connect && ok "gebruiker aanmaken geeft wachtwoord + quick connect"
curl -sf -b jar -o pakket.zip http://127.0.0.1:18080/api/users/rick/package && python3 -c "import zipfile;n=zipfile.ZipFile('pakket.zip').namelist();assert 'certs/rick.p12' in n and 'MANIFEST/manifest.xml' in n" && ok "verbindingspakket (.zip)"
TOKEN=$("$BIN" token rooktest 2>/dev/null)
curl -sf -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' -d '{"message":"cease fire","sender":"HQ"}' http://127.0.0.1:18080/ManageChat/postChatToAll >/dev/null && ok "FTS-REST postChatToAll met API-token"

echo "intrekken"
serial=$(curl -sf -b jar http://127.0.0.1:18080/api/certs | python3 -c "import json,sys;print([c['serial'] for c in json.load(sys.stdin) if c['username']=='ian' and c['uid']][0])")
curl -sf -b jar -X POST http://127.0.0.1:18080/api/certs/$serial/revoke >/dev/null && ok "certificaat ian ingetrokken"
( sa ian; sleep 1 ) | timeout 3 openssl s_client -quiet -connect 127.0.0.1:18089 -CAfile $CA -cert ian.pem -key ian.key >/dev/null 2>&1 || true
sleep 0.3
grep -q "geweigerd: onbekend, ingetrokken" server.log && ok "ingetrokken certificaat geweigerd" || fout "ingetrokken certificaat niet geweigerd"
echo "alles goed"
