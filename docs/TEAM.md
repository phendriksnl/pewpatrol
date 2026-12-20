# Team: skirmkalender, datumprikker en carpool

Tabblad **📅 Team** in de webapp (ook voor gewone spelers). Hiermee spreekt het team af wanneer en waar het gaat
spelen, wie er komt en wie met wie meerijdt. Geïnspireerd op de escalatieplanner (beschikbaarheid, uitjes,
ja/misschien/nee), maar dan voor airsoft en met dezelfde accounts als ATAK en Mumble.

## Zo werkt het

1. **📆 Veldenagenda.** De server haalt elke 6 uur de open skirms op van de velden:

   | Veld | Bron | Wat komt mee |
   |---|---|---|
   | Balls & Arrows Lelystad | forms.skirmincontrol.nl (inschrijfformulier) | datum, entree, beschikbaarheid (tijd 10:00–16:00 vast) |
   | Combat City Leiderdorp | onecheckin (kalenderdata in de pagina) | datum, tijd, prijs, vrije plekken; gratis privéfeestjes niet |
   | Blood Bounds Lutjebroek | WooCommerce Store API | datum (uit de productnaam), prijs, vrije plekken |
   | Gladiator Almere | vaste regel | laatste zondag van de maand (geen online kalender; check de site) |

   Filter per veld en op "alleen weekend". Een beheerder kan **🔄 nu ophalen** en skirms verbergen (✖).
2. **📌 In de prikker.** Iedereen kan een datum uit de agenda in de datumprikker zetten, of onder **➕ Eigen datum**
   een privéskirm of training toevoegen.
3. **🗳 Datumprikker.** Een tabel met per datum de keuze van elk teamlid: ⭐ voorkeur (1,5), ✅ kan (1),
   ❔ misschien (0,4), ❌ kan niet (−1). De hoogste score is groen.
4. **✅ Bevestigen** (beheerder). Dan gebeurt automatisch:
   - een bericht naar alle verbonden telefoons in de ATAK-chat;
   - het kaartpakket van het veld komt op de server (ATAK: Data Package Manager);
   - de avond ervoor om 19:00 een herinnering in de chat, met wie er gaan en de carpool.
5. **Aanmelden:** ✅ ik ga / ❔ misschien / ❌ ik ga niet, en een vinkje "ingeschreven en betaald bij het veld"
   (inschrijven gaat bij het veld zelf, via de link). In het overzicht zie je wie nog niet gereageerd heeft.
6. **🚗 Carpool:** wie rijdt geeft het aantal vrije plekken en de vertrekplaats/-tijd op; anderen tikken op
   **🙋 meerijden**. Een volle auto wordt geweigerd; als iemand toch niet rijdt, moeten de meerijders een andere
   auto kiezen. Met **🧭 route** open je Google Maps naar het veld.

**Afgelasten** (beheerder) stuurt ook een bericht. Kijkers zien alles maar kunnen niets kiezen.

## API

| | |
|---|---|
| `GET /api/team` | agenda, prikker en bevestigde skirms vanaf gisteren, met stemmen, rijders en score |
| `POST /api/team/skirms` | eigen datum (`SkirmNieuw`), komt in de prikker |
| `POST /api/team/skirms/{id}/status` | `{"status": "kandidaat" \| "agenda" \| "bevestigd" \| "afgelast", "melden": true}` |
| `POST /api/team/skirms/{id}/stem` | eigen keuze: `beschikbaar`, `aanmelding`, `ingeschreven`, `rijdt_mee`, `opmerking` |
| `POST /api/team/skirms/{id}/rijder` | `{"plekken": 3, "vertrek": "Hoorn 8:30"}` (0 = niet meer rijden) |
| `DELETE /api/team/skirms/{id}` | beheerder: eigen datum verwijderen, opgehaalde skirm verbergen |
| `POST /api/team/ophalen` | beheerder: veldenagenda nu ophalen |

## Een veld toevoegen

In `crates/pewpatrol/src/team.rs` staat de lijst `BRONNEN`. Een veld met skirmincontrol, onecheckin of
WooCommerce is één regel extra (url, inschrijfpagina, slug van het kaartpakket). De parsers worden getest
op opgeslagen pagina's in `crates/pewpatrol/tests/skirm/`. Verandert een site, dan geeft de agenda een ⚠ met
de fout en blijven de andere velden gewoon werken.
