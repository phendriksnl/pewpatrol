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
const books = [
  ['actieplan', 'ACTIEPLAN-0.2', 'Actieplan voor SkirmTAK 0.2', 'Van de eerste bouwcontrole tot de veldproef met twee teams.'],
  ['architectuur', 'ARCHITECTUURRAPPORT-2026-12', 'Architectuurrapport', 'De metingen, ontwerpkeuzes en risico’s achter het actieplan.'],
];
let cards = '';
for (const [slug, source, title, lead] of books) {
  const [, ...parts] = fs.readFileSync(path.join(docs, source + '.md'), 'utf8').trim().split('\n## ');
  let toc = '', body = '';
  for (const part of parts) {
    const [heading, ...lines] = part.split('\n');
    const [nr, name] = heading.split(' / ');
    toc += `<li><a href="#deel-${nr}">${name}</a></li>`;
    const text = marked.parse(lines.join('\n'))
      .replace(/<table>[\s\S]*?<\/table>/g, table => {
        const labels = Array.from(table.matchAll(/<th>(.*?)<\/th>/g), m => m[1]);
        let col = 0;
        return table.replaceAll('<td>', () => `<td data-label="${labels[col++ % labels.length]}">`);
      })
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
<section class="feature"><small>Sprint 21 · ontwerp en proef</small>
<h2>Probeer de nieuwe veldpost</h2>
<p>Kies een rol, simuleer een storing en handel een oefenmelding af. Alles blijft in je browser.</p>
<a class="button" href="veldpost.html">Open het klikmodel →</a></section>
<div class="cards">${cards}</div>
<h2>Waar werken we aan?</h2>
<ul><li><strong>Sprint 21 · lokaal getest</strong> · de vertaalcontrole slaagt weer. Het rapport beschrijft de eerdere nulmeting.</li>
<li><a href="actieplan.html#deel-02">Veldbediening</a> · het dashboard onderscheidt op de ontwikkelbranch verbindingen en spelerposities.</li>
<li><a href="actieplan.html#deel-03">SurrealDB</a> · vier lokale agendaproeven geslaagd. SQLite blijft voorlopig leidend.</li>
<li><a href="actieplan.html#deel-04">Herstel en testen</a> · geplande proef met drie servers.</li>
<li><a href="actieplan.html#deel-05">Reticulum</a> · onderzoek voor later.</li></ul>`));
