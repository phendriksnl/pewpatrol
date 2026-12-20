#!/usr/bin/env python3
"""Demo/simulator: spelers in twee teams die over Balls & Arrows (Lelystad) lopen, via CoT TCP (8088).
Met markers, een noodmelding en chat. Voor screenshots en om de server te testen zonder telefoons.
   python3 scripts/demo.py [host:poort] [seconden]
Daarnaast: python3 scripts/demo.py --pmr bestand.cu8   maakt een synthetisch PMR446-signaal (rtl_sdr-formaat)."""
import math, random, socket, sys, threading, time, datetime, struct

LAT, LON = 52.52905, 5.52870  # midden van het veld (Balls & Arrows, Lelystad)


def ts(plus=0):
    t = datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(seconds=plus)
    return t.strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"


def event(uid, typ, lat, lon, detail, stale=120, how="m-g"):
    return (f'<event version="2.0" uid="{uid}" type="{typ}" how="{how}" time="{ts()}" start="{ts()}" stale="{ts(stale)}">'
            f'<point lat="{lat:.7f}" lon="{lon:.7f}" hae="0" ce="5" le="5"/><detail>{detail}</detail></event>')


def speler(addr, naam, team, rol, duur, extra=None):
    host, port = addr.split(":")
    s = socket.create_connection((host, int(port)))
    uid = f"ANDROID-demo-{naam}"
    hoek, r = random.uniform(0, 2 * math.pi), random.uniform(0.0002, 0.0005)
    lat0 = LAT + (0.00025 if team == "Blue" else -0.00025)
    eind = time.time() + duur
    stap = 0
    while time.time() < eind:
        hoek += random.uniform(0.05, 0.25)
        lat = lat0 + r * math.sin(hoek)
        lon = LON + 1.3 * r * math.cos(hoek)
        d = (f'<takv device="Pixel 8" platform="ATAK-CIV" os="34" version="5.6.0"/><contact callsign="{naam}" endpoint="*:-1:stcp"/>'
             f'<__group name="{team}" role="{rol}"/><track course="{(math.degrees(hoek) + 90) % 360:.0f}" speed="1.4"/>')
        s.sendall(event(uid, "a-f-G-U-C", lat, lon, d).encode())
        if extra and stap in extra:
            for x in extra[stap](uid, naam, lat, lon):
                s.sendall(x.encode())
        stap += 1
        time.sleep(1)
    s.close()


def chat(uid, naam, tekst):
    mid = random.randint(1, 1 << 30)
    d = (f'<__chat parent="RootContactGroup" groupOwner="false" messageId="{mid}" chatroom="All Chat Rooms" id="All Chat Rooms" senderCallsign="{naam}">'
         f'<chatgrp uid0="{uid}" uid1="All Chat Rooms" id="All Chat Rooms"/></__chat><link uid="{uid}" type="a-f-G-U-C" relation="p-p"/>'
         f'<remarks source="BAO.F.ATAK.{uid}" to="All Chat Rooms" time="{ts()}">{tekst}</remarks>')
    return event(f"GeoChat.{uid}.All Chat Rooms.{mid}", "b-t-f", 0, 0, d, 3600, "h-g-i-g-o")


def demo(addr, duur):
    blauw = ["viper", "hawk", "raven", "ghost"]
    rood = ["wolf", "cobra", "bear", "fox"]
    extra = {
        "viper": {3: lambda u, n, la, lo: [chat(u, n, "Blauw op positie bij de bunker"),
                                           event("demo-vijand-1", "a-h-G", LAT - 0.0002, LON + 0.0011, '<contact callsign="Sluipschutter"/><remarks>op de toren</remarks>', 3600, "h-g-i-g-o")]},
        "wolf": {5: lambda u, n, la, lo: [chat(u, n, "Rood rukt op naar de SAM-site")]},
        "hawk": {4: lambda u, n, la, lo: [event("demo-doel", "b-m-p-s-m", LAT + 0.0001, LON - 0.0012, '<contact callsign="Doel: raketsilo"/>', 3600, "h-g-i-g-o")]},
        "cobra": {6: lambda u, n, la, lo: [event(f"{u}-9-1-1", "b-a-o-tbl", la, lo, f'<contact callsign="{n}-Alert"/><emergency type="911 Alert">{n}</emergency>', 600, "h-e")]},
    }
    ts_ = []
    for i, n in enumerate(blauw + rood):
        team = "Blue" if n in blauw else "Red"
        rol = "Team Lead" if i % 4 == 0 else ("Medic" if i % 4 == 2 else "Team Member")
        t = threading.Thread(target=speler, args=(addr, n, team, rol, duur, extra.get(n)))
        t.start()
        ts_.append(t)
    for t in ts_:
        t.join()


def pmr(path, secs=8.0, rate=1_024_000, center=445_850_000):
    """Uitzendingen op kanaal 3 (CTCSS 88,5 Hz) en kanaal 7 (CTCSS 123 Hz), cu8."""
    zend = [(3, 0.5, 2.5, 88.5, 700.0), (7, 3.5, 6.0, 123.0, 1100.0)]
    out = bytearray()
    phase = [0.0] * len(zend)
    rnd = random.Random(1)
    for i in range(int(rate * secs)):
        t = i / rate
        re, im = rnd.gauss(0, 0.03), rnd.gauss(0, 0.03)
        for k, (ch, a, b, ct, toon) in enumerate(zend):
            if a <= t < b:
                off = 446_006_250 + (ch - 1) * 12_500 - center
                m = 2000 * math.sin(2 * math.pi * toon * t) * (0.5 + 0.5 * math.sin(2 * math.pi * 3 * t)) + 300 * math.sin(2 * math.pi * ct * t)
                phase[k] += 2 * math.pi * (off + m) / rate
                re += 0.5 * math.cos(phase[k])
                im += 0.5 * math.sin(phase[k])
        out += bytes((max(0, min(255, int(re * 127.5 + 127.5))), max(0, min(255, int(im * 127.5 + 127.5)))))
    open(path, "wb").write(out)


if __name__ == "__main__":
    if len(sys.argv) > 2 and sys.argv[1] == "--pmr":
        pmr(sys.argv[2])
    else:
        demo(sys.argv[1] if len(sys.argv) > 1 else "127.0.0.1:8088", int(sys.argv[2]) if len(sys.argv) > 2 else 600)
