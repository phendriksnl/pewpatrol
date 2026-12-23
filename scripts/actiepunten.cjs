// NODE_PATH=<map met marked@12>/node_modules node scripts/actiepunten.cjs <uitvoermap>
// Publiceer alleen de uitvoermap; geen bronbestanden of overige teamgegevens.
const fs = require('node:fs');
const path = require('node:path');
const { marked } = require('marked');
const docs = path.resolve(__dirname, '../../skirmtak/docs/nl');
const out = process.argv[2];
fs.mkdirSync(out, { recursive: true });
const copy = (file, dest) => fs.copyFileSync(path.join(docs, file), path.join(out, dest));
const write = (file, text) => fs.writeFileSync(path.join(out, file), text);
copy('VELDPOST-CONCEPT.html', 'veldpost.html');
copy('ACTIEPLAN-0.2.pdf', 'actieplan.pdf');
copy('ARCHITECTUURRAPPORT-2026-12.pdf', 'architectuur.pdf');
fs.copyFileSync(path.join(__dirname, 'actiepunten.css'), path.join(out, 'stijl.css'));

function page(title, content) {
  return `<!doctype html><html lang="nl"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="theme-color" content="#11181e"><title>${title} · PewPatrol</title>
<link rel="stylesheet" href="stijl.css"></head><body id="boven">
<header><a href="./" class="brand">PEW<span>PATROL</span></a><nav>
<a href="actieplan.html">Actieplan</a><a href="architectuur.html">Rapport</a><a href="veldpost.html">Klikmodel ↗</a><a href="https://veldlab.pewpatrol.nl/">Veldlab ↗</a></nav></header>
<main>${content}</main><footer><a href="./">Alle actiepunten</a>
<a href="#boven">Terug naar boven ↑</a></footer></body></html>`;
}
function mobileTables(html) {
  return html.replace(/<table>[\s\S]*?<\/table>/g, table => {
    const labels = Array.from(table.matchAll(/<th[^>]*>(.*?)<\/th>/g), m => m[1]);
    let col = 0;
    return table.replace(/<td[^>]*>/g, () => `<td data-label="${labels[col++ % labels.length]}">`);
  });
}
const sprint = fs.readFileSync(path.join(docs, 'SPRINT21.md'), 'utf8')
  .replace('[RHAI.md](RHAI.md)', 'de technische handleiding')
  .replace('[Rust-agendaproef](../../experiments/surrealdb-poc/README.md)', 'Rust-agendaproef')
  .replace('TESTGIDS-BETA.md', 'actieplan.html#deel-02');
write('sprint21.html', page('Sprint 21', `<article>${mobileTables(marked.parse(sprint))}</article>`));
const books = [
  ['actieplan', 'ACTIEPLAN-0.2', 'Actieplan voor SkirmTAK 0.2', 'Van de eerste bouwcontrole tot de veldproef met twee teams.'],
  ['architectuur', 'ARCHITECTUURRAPPORT-2026-12', 'Architectuurrapport', 'De metingen, ontwerpkeuzes en risico’s achter het actieplan.'],
];
write('sprint22.html', page('Sprint 22', `<article>${marked.parse(fs.readFileSync(path.join(docs,'SPRINT22.md'),'utf8'))}</article>`));
let cards = '';
for (const [slug, source, title, lead] of books) {
  const [, ...parts] = fs.readFileSync(path.join(docs, source + '.md'), 'utf8').trim().split('\n## ');
  let toc = '', body = '';
  for (const part of parts) {
    const [heading, ...lines] = part.split('\n');
    const [nr, name] = heading.split(' / ');
    toc += `<li><a href="#deel-${nr}">${name}</a></li>`;
    const text = mobileTables(marked.parse(lines.join('\n')))
      .replaceAll('VELDPOST-CONCEPT.html', 'veldpost.html')
      .replaceAll('ARCHITECTUURRAPPORT-2026-12.md', 'architectuur.html');
    body += `<section id="deel-${nr}"><h2><span>${nr}</span> ${name}</h2>${text}<a href="#inhoud">↑ Inhoud</a></section>`;
  }
  write(slug + '.html', page(title, `<article><small>22 december 2026 · SkirmTAK</small>
<h1>${title}</h1><a href="${slug}.pdf" download>Download als pdf ↓</a>
<aside id="inhoud"><h2>Inhoud</h2><ol>${toc}</ol></aside>${body}</article>`));
  cards += `<section class="card"><small>${parts.length} hoofdstukken</small><h2>${title}</h2><p>${lead}</p>
<div><a class="button" href="${slug}.html">Lees online →</a><a download href="${slug}.pdf">Pdf ↓</a></div></section>`;
}
write('index.html', page('Actiepunten', `<small>SkirmTAK / bijgewerkt 23 december 2026 · v0.2.1 / Sprint 37</small>
<h1>Actiepunten &amp; ideeën<span>.</span></h1>
<p class="lead">Op weg naar een betrouwbare speeldag met live kaarten, 3D-veldscans, off-grid mesh en spraak — ook bij wegvallend bereik.</p>
<section class="feature"><small>Nieuw · 23 december 2026</small>
<h2>Veldlab: 3D-scans, referentiefoto’s &amp; ATAK</h2>
<p>Alle veldbevindingen staan nu samen op <b>veldlab.pewpatrol.nl</b>: Blood Bounds (3D-viewer, AHN-uitlijning, gatenkaart, 2D-baseline opvulling, 7 klikbare zomerpins en ATAK Data Package) én de POC voor Balls &amp; Arrows Lelystad (50 GeoJSON-objecten + video-analyse).</p>
<a class="button" href="https://veldlab.pewpatrol.nl/">Open Veldlab →</a>
<p><small>Beveiligd met wachtwoord (<code>noindex</code>).</small></p></section>
<section id="voortgang"><h2>Actuele voortgang (Sprints 34–37)</h2>
<div class="cards">
<section class="card"><small>Live op prod &amp; beta</small><h2>Spraak &amp; PMR (Sprints 35–36)</h2>
<ul><li>Live schakelaar <i>Spraak aan / Alleen luisteren</i> per PMR-kanaal (<code>/api/mumble/pmr_spreken</code>).</li>
<li>Mumble-codecfix voor Mumla (<code>9d8476b</code>): tweerichtings-Opus bevestigd door Patrick en Ian.</li>
<li><code>pmr-tx.service</code> USB-afspeelconflict op <code>bee</code> opgelost met <code>flock</code> (<code>ed95c51</code>).</li></ul></section>
<section class="card"><small>Klaar op beta (MCTest)</small><h2>MeshCore Open TAK (Sprint 37)</h2>
<ul><li>Opt-in TLS-gateway per team, aparte objecten <code>MC.&lt;event&gt;.&lt;groep&gt;.&lt;key4&gt;</code>, strenge invoercontrole.</li>
<li>90 servertests + <code>scripts/meshcore-e2e.sh</code> groen. Synthetische positie via beta geslaagd.</li>
<li>Wacht op echte Android-telefoon met MeshCore Open TAK en twee companion-radio’s.</li></ul></section>
<section class="card"><small>Veldlab · CT 143</small><h2>3D-veldscans &amp; ATAK</h2>
<ul><li>Blood Bounds Area: 74 M splats, 6.633 m² op AHN/PDOK, CPU-opschoonmeting (6,1–6,3% weg), 2D-baseline opvulling met masker.</li>
<li>7 klikbare zomer-referentiepins (<i>@FoggyGogglesNL</i>, met toestemming) in de 3D-viewer en <code>bloodbounds-atak-concept.zip</code>.</li>
<li>Balls &amp; Arrows Lelystad: POC met 50 GeoJSON-objecten + wintervideo-analyse (<i>@airsoft-imre-nl</i>).</li></ul></section>
<section class="card"><small>Basis (Sprints 21–33)</small><h2>Veldpost, SOS &amp; FastFrame</h2>
<ul><li>Blijvende SOS-taken in SQLite (<a href="sprint22.html">instructies →</a>) en mobiele veldpost (<a href="sprint21.html">Sprint 21 →</a>).</li>
<li>Wallboards, LifeState, MAVLink drone-brug, checklists, browser-GPS en PDOK/Esri-kaarten in elke connectie-zip.</li>
<li><a href="veldpost.html">Open het klikmodel (simulatie) →</a></li></ul></section>
</div>
<h2>Ideeën &amp; projecttoekomst</h2>
<ol>
<li><b>3D-veldscans in SkirmTAK (<code>/3d/{veld}</code>):</b> gestreamde viewer achter de login, gekoppeld aan de kaart, MBTiles-export voor ATAK, 3D-replay en briefingvlucht op de Wallboard.</li>
<li><b>Geo-getagde foto’s &amp; Mission Packages:</b> foto’s met GPS-coördinaat (zomer/winter) en 1-klik <code>.zip</code>-export voor ATAK (<code>/api/missions</code>).</li>
<li><b>MeshCore Sprints 38–39 &amp; <i>meshtolk</i>:</b> na de beta-proef verder met pins, oefen-SOS en teamchat; later eventueel een zelfstandige Rust-gateway en gecombineerde LoRa-stack.</li>
<li><b>Drie-serveruitvalproef &amp; schaaltest:</b> 90 seconden uitval en herstart met twee teams; metingen bij 30/150/300 toestellen.</li>
<li><b>UI &amp; Wallboard:</b> Commandopost <code>SplitView</code>, gekoppelde tabel-werkbalken en rijkere Vertoon-editor integratie.</li>
<li><b>Verder onderzoek:</b> DJI-koppelingen (RTMP, Remote ID, Cloud API), mobiele app (UniFFI), zeven dagen SQLite vs. SurrealDB en Reticulum-licentiecontrole.</li>
</ol></section>
<h2>Documenten</h2>
<div class="cards">${cards}</div>
<a href="https://beta.pewpatrol.nl/todo">Naar het testbord op beta →</a>`));
