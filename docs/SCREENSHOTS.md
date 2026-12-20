# Screenshots

Gemaakt met de demo: `scripts/demo.py` laat 8 spelers (Blauw/Rood) over Balls & Arrows (Lelystad) lopen, en
`scripts/demo.py --pmr pmr.cu8` maakt een PMR446-testsignaal (kanaal 3 met CTCSS 88,5 Hz, kanaal 7 met CTCSS 123 Hz).
De screenshots zijn automatisch gemaakt met Playwright (headless Chromium, 1400×860).

## Installatiewizard

Bij de eerste start, zolang er nog geen beheerder is. Je hebt de code uit het log of uit `data/installatiecode` nodig.

| | |
|---|---|
| ![Welkom](screenshots/01-wizard-welkom.png) 1. Welkom en installatiecode | ![Server](screenshots/02-wizard-server.png) 2. Servernaam en adressen |
| ![Beheerder](screenshots/03-wizard-beheerder.png) 3. Beheerder aanmaken | ![Opties](screenshots/04-wizard-opties.png) 4. Opties (veld, openbaar meekijken, PMR) |
| ![Spelers](screenshots/05-wizard-spelers.png) 5. Spelers invoeren: `naam, groep` per regel | ![Klaar](screenshots/06-wizard-klaar.png) 6. Klaar: wachtwoorden en pakketten |

## Webapp

![Inloggen](screenshots/07-login.png)

**Kaart**: live posities, sporen, markers, noodmeldingen en de veldgrenzen van NL-airsoftvelden. Op PDOK-luchtfoto of BRT-kaart.

![Kaart luchtfoto](screenshots/08-kaart.png)
![Kaart BRT](screenshots/08b-kaart-brt.png)

**Commandopost**: chat (naar iedereen, een groep of een speler), omroep/alarm, actieve noodmeldingen.

![Commandopost](screenshots/09-commandopost.png)

**Verbindingen en apparaten**

![Verbindingen](screenshots/10-verbindingen.png)

**Spelers**: rol, groepen, nieuw wachtwoord, verbindingspakket. Ook meerdere spelers tegelijk toevoegen.

![Spelers](screenshots/11-spelers.png)

**Certificaten**: intrekken werkt direct, en de telefoon wordt meteen verbroken.

![Certificaten](screenshots/12-certificaten.png)

**Bestanden** (data packages)

![Bestanden](screenshots/13-bestanden.png)

**PMR446**: 16 kanalen. Groen = er wordt nu uitgezonden, 🔊 = je luistert mee. Met de herkende CTCSS-code, de activiteit en een WAV-opname per uitzending.

![PMR446](screenshots/14-pmr446.png)

**Mesh**: Meshtastic-gateway met nodes (trackers zonder telefoon en ATAK-pluginspelers), SNR, hops en batterij, en een tekstvak om een bericht het mesh in te sturen.

![Mesh](screenshots/19-mesh.png)

**Kaartpakketten** (onder Bestanden): per veld een ATAK-data package met offline luchtfoto, de geprinte veldkaart en de objecten. De objecten en spawns staan ook op de kaart in de webapp.

![Kaartpakketten](screenshots/18-kaartpakketten.png)
![Kaart met veldobjecten](screenshots/20-kaart-veldobjecten.png)

**Telefoon koppelen**: QR-codes voor ATAK en iTAK met een eenmalige koppelcode, en een link om door te sturen. De koppelpagina werkt op de telefoon zonder inloggen.

![Telefoon koppelen](screenshots/22-koppelen-atak.png)
![Koppelpagina](screenshots/21-koppelpagina.png)

**Team**: de bevestigde skirm met aanmeldingen (✔ = ingeschreven bij het veld) en carpool, de datumprikker met per teamlid een keuze en de score, en de veldenagenda die de server zelf van de websites van de velden haalt.

![Team: bevestigd](screenshots/24-team-bevestigd.png)

![Team: datumprikker](screenshots/25-team-prikker.png)

![Team: veldenagenda](screenshots/26-team-agenda.png)

**Deellink (WhatsApp)**: zonder inloggen, op de telefoon. Tik op je naam en kies; bij een bevestigde skirm ook aanmelden en meerijden.

<img src="screenshots/27-prik-naam.png" width="260"> <img src="screenshots/28-prik-skirm.png" width="260">

**Spraak**: de ingebouwde Mumble-server met kanalen per team en per PMR-kanaal. Je ziet wie er verbonden is en wie praat (🔊). Met een knop open je Mumla of Mumble op de telefoon.

![Spraak](screenshots/23-spraak.png)

**Instellingen**: alle instellingen van `pewpatrol.toml`. Na opslaan herstart je de server vanuit de webapp.

![Instellingen](screenshots/15-instellingen.png)

**API-tokens** en **Mijn account**

![API](screenshots/16-api.png)
![Account](screenshots/17-account.png)
