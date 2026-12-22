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
<a href="actieplan.html">Actieplan</a><a href="architectuur.html">Rapport</a><a href="veldpost.html">Klikmodel ↗</a></nav></header>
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
write('index.html', page('Actiepunten', `<small>SkirmTAK / 22 december 2026</small>
<h1>Actiepunten<span>.</span></h1>
<p class="lead">Op weg naar een speeldag die ook bij wegvallend bereik goed verloopt.</p>
<section class="feature"><small>Sprint 21 · op beta</small>
<h2>De veldpost op je telefoon</h2>
<p>Open Veld in de onderste balk. De meest recente kaartstand blijft zichtbaar bij een onderbreking. Zolang de verbinding herstelt, verschijnt er een waarschuwing.</p>
<a class="button" href="https://beta.pewpatrol.nl/">Probeer de beta →</a>
<p>Wil je zonder account een storing nabootsen of een oefenmelding afhandelen?
<a href="veldpost.html">Open het klikmodel</a>. De bevestigingsknop is alleen een simulatie.</p></section>
<section id="voortgang"><h2>Voortgang</h2>
<h3>Sprint 22 · SOS-taken</h3>
<p>De spelleiding kan een melding bevestigen en afronden. De bevestiging blijft in SQLite bewaard. De proef met drie servers staat nog open. <a href="sprint22.html">Lees de instructies voor marshals →</a></p>
<p>Handmatig bijgewerkt op 22 december 2026. <a href="sprint21.html">Bekijk de metingen en testresultaten van Sprint 21 →</a></p>
<div class="cards">
<section class="card"><small>Op beta</small><h2>Veldbediening</h2>
<ul><li>Onderaan drie vaste taken en Meer.</li><li>Meldingen bovenaan het mobiele overzicht, met een knop naar de kaart.</li>
<li>Verbindingen en spelerposities apart geteld.</li><li>Opnieuw verbinden getest met één mobiele browser. Een langdurige veldproef volgt nog.</li></ul></section>
<section class="card"><small>Lokaal getest</small><h2>Bouw en opslag</h2>
<ul><li>De vertaaltest slaagt weer.</li><li>Standaard 47,5 MB en slim 21,5 MB op Linux x86_64. Beide rooktests geslaagd.</li>
<li>De Rust-agendaproef verwerkt herhalingen, afgelastingen en verwijderingen in SurrealDB. Herstellen uit een testexport is gelukt. SQLite blijft leidend.</li>
<li>De drie Rhai-hooks zijn lokaal getest. Ze staan uit op beta.</li>
<li>De serverparser leest de positie uit de mobiele Rust-proef. Een APK volgt later.</li></ul></section>
</div>
<h2>Volgende controles</h2>
<ol><li><a href="actieplan.html#deel-02">Vijf gebruikerstests</a> met de veldpost. Let vooral op herkenning van een verbroken verbinding.</li>
<li><a href="actieplan.html#deel-03">Zeven dagen agendavergelijking</a> en een herstelproef met een reservekopie vóór een databasebesluit.</li>
<li><a href="actieplan.html#deel-04">Blijvende meldingen en drie servers</a> · 90 seconden uitval en herstart met twee teams.</li>
<li><a href="actieplan.html#deel-05">Reticulum</a> · eerst gebruiksvoorwaarden en toegevoegde waarde beoordelen.</li></ol></section>
<h2>Documenten</h2>
<div class="cards">${cards}</div>
<a href="https://beta.pewpatrol.nl/todo">Naar het testbord op beta →</a>`));
