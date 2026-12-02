// Promobilder (docs/promo) und App-Bilder der Verkaufsseite (docs/seite/bilder) neu machen.
// Die Bilder zeigen die echte App. Vorher den Entwicklungs-Server mit Testdaten starten:
//   cargo run -p kern --bin ls-server -- --daten /tmp/ls-promo-daten
// Dann: node werkzeuge/promo/bilder.js [http://127.0.0.1:4780]
// Das Sprach-Modell und die Stimme werden nachgemacht. So braucht das Skript kein Modell und keinen Lautsprecher.
// Achtung: Das Skript ändert Einstellungen auf dem Server (Schrift, Farben, zuletzt benutzt). Nur mit Testdaten benutzen.
const fs = require('fs');
const path = require('path');

const URL = process.argv.slice(2).find((a) => !a.startsWith('--')) || 'http://127.0.0.1:4780';
const WURZEL = path.join(__dirname, '..', '..');
const { chromium } = require(require.resolve('playwright', { paths: [path.join(WURZEL, 'tests', 'barrierefreiheit')] }));
const PROMO = path.join(WURZEL, 'docs', 'promo');
const SEITE = path.join(WURZEL, 'docs', 'seite', 'bilder');
const README = path.join(WURZEL, 'docs', 'bilder');
const SCHRIFT = fs.readFileSync(path.join(WURZEL, 'app', 'ui', 'schrift', 'AtkinsonHyperlegibleNext.woff2')).toString('base64');

// Beispiel für „Mein Text“: ein Klassiker, der nicht in der Bibliothek steht. Der Anfang vom ersten Brief
// aus Goethes Roman „Die Leiden des jungen Werthers“ (1774), in 3 Teilen, dazu die Leichte Sprache.
const BRIEF = 'Wie froh bin ich, daß ich weg bin! Bester Freund, was ist das Herz des Menschen! Dich zu verlassen, den ich so liebe, von dem ich unzertrennlich war, und froh zu sein! Ich weiß, du verzeihst mir\'s.\n\nWaren nicht meine übrigen Verbindungen recht ausgesucht vom Schicksal, um ein Herz wie das meine zu ängstigen?\n\nDie arme Leonore! Und doch war ich unschuldig.';
const TEILE = [
  { original: 'Wie froh bin ich, daß ich weg bin! Bester Freund, was ist das Herz des Menschen! Dich zu verlassen, den ich so liebe, von dem ich unzertrennlich war, und froh zu sein! Ich weiß, du verzeihst mir\'s.', leicht: 'Lieber Freund!\n\nIch bin weg·gegangen.\nUnd ich bin froh darüber.\nDabei habe ich dich sehr gern.\nDas **Herz** von einem Menschen ist seltsam.\nDas Herz meint hier: die Gefühle.\nIch weiß: Du bist mir nicht böse.' },
  { original: 'Waren nicht meine übrigen Verbindungen recht ausgesucht vom Schicksal, um ein Herz wie das meine zu ängstigen?', leicht: 'Ich hatte hier auch andere Freunde.\nMit diesen Freunden hatte ich viel **Kummer**.\nKummer heißt: Man ist traurig und hat Sorgen.' },
  { original: 'Die arme Leonore! Und doch war ich unschuldig.', leicht: 'Zum Beispiel mit Leonore.\nLeonore tut mir leid.\nAber ich habe nichts Falsches gemacht.' },
];
// Nur 2 Einträge: So passt auf der Start-Seite auch das kleine Feld „Ihren Text gleich hier übersetzen“ ganz ins Bild.
const ZULETZT = [
  { art: 'werk', id: 'goethe-erlkoenig', titel: 'Erlkönig', autor: 'Johann Wolfgang von Goethe' },
  { art: 'werk', id: 'schiller-buergschaft', titel: 'Die Bürgschaft', autor: 'Friedrich Schiller' },
];
const GRUND = { warnung_gelesen: true, schrift: 100, kontrast: 'hell', zeilenabstand: 1.5, trennung: 'bindestrich', ansicht: 'nebeneinander', ansicht_davor: 'nebeneinander', erklaerungen: false, stimme: '', zuletzt: ZULETZT };

const OHNE_AKTIONEN = '.paar .aktionen { display: none !important; }';

async function neueSeite(browser, { breite = 1440, hoehe = 900, skala = 2, werte = {}, stimmen = false, modell = false } = {}) {
  const s = await browser.newPage({ viewport: { width: breite, height: hoehe }, deviceScaleFactor: skala });
  // Stimme: spricht nichts. Der erste Satz bleibt hervorgehoben, bis man aufhört.
  await s.addInitScript(() => {
    const stimme = { lang: 'de-DE', name: 'Test' };
    window.SpeechSynthesisUtterance = function (t) { this.text = t; };
    Object.defineProperty(window, 'speechSynthesis', { value: { getVoices: () => [stimme], speak: () => {}, cancel: () => {} } });
  });
  if (stimmen) await s.route('**/api/start', async (r) => {
    const res = await r.fetch(); const d = await res.json();
    d.stimmen = { ...(d.stimmen || {}), programm: true, stimmen: (d.stimmen?.stimmen || []).map((x) => ({ ...x, vorhanden: true })) };
    await r.fulfill({ response: res, json: d });
  });
  if (modell) {
    await s.route('**/api/uebersetzungen', (r) => r.fulfill({ json: { grenze: 10, genutzt: 1, rest: 9, unbegrenzt: false } }));
    await s.route('**/api/modelle', async (r) => { const res = await r.fetch(); const d = await res.json(); d.programm = true; d.modelle[0].vorhanden = true; await r.fulfill({ response: res, json: d }); });
    await s.route('**/api/uebersetzen_start', (r) => r.fulfill({ json: { auftrag: 1 } }));
    await s.route('**/api/uebersetzen_stand', (r) => r.fulfill({ json: { zustand: 'fertig', fertig: 3, gesamt: 3, modell: 'test', stuecke: TEILE } }));
  }
  await s.goto(URL + '/');
  // Warten, bis die App fertig gestartet ist. Sonst kann ihr Sprung zur Start-Seite den nächsten Seiten-Wechsel überholen.
  await s.waitForSelector('main h1');
  await s.evaluate((w) => fetch('/api/einstellungen_speichern', { method: 'POST', body: JSON.stringify({ werte: w }) }), { ...GRUND, ...werte });
  return s;
}
async function oeffne(s, hash, { ausschnitt = false } = {}) {
  await s.goto(URL + '/' + hash); await s.reload();
  await s.waitForSelector('main h1'); await s.waitForLoadState('networkidle');
  // Für Ausschnitte: ohne „Zurück“-Link und ohne mitlaufende Knöpfe, Fenster ohne Rundung (die Karte ist schon rund).
  if (ausschnitt) await s.addStyleTag({ content: '.zurueck, .schwebe { visibility: hidden !important; } dialog { border-radius: 0 !important; box-shadow: none !important; } dialog::backdrop { background: transparent !important; }' });
  await s.mouse.move(0, 0); await s.waitForTimeout(400);
}
// Ausschnitt von oben links (Element a) bis unten rechts (Element b). rand: Abstand rundherum in Pixeln.
async function ausschnitt(s, a, b = a, rand = 16, extra = {}) {
  const r = await s.evaluate(([a, b]) => {
    const x = document.querySelector(a).getBoundingClientRect(), y = document.querySelector(b).getBoundingClientRect();
    return { x: Math.min(x.left, y.left), y: x.top + scrollY, r: Math.max(x.right, y.right), u: y.bottom + scrollY };
  }, [a, b]);
  const clip = { x: Math.max(0, r.x - rand), y: Math.max(0, r.y - rand), width: r.r - r.x + 2 * rand, height: (extra.hoehe || r.u - r.y) + 2 * rand };
  return s.screenshot({ clip, fullPage: true });
}
async function uebersetzt(s, optionen) {
  await oeffne(s, '#/eigen', optionen);
  await s.fill('#s-text', BRIEF);
  await s.click('#s-start');
  await s.waitForSelector('.ergebnis-text');
  await s.waitForTimeout(500);
  await s.evaluate(() => { document.activeElement?.blur(); document.querySelector('#s-text').scrollTop = 0; window.scrollTo(0, 0); });
}

// ---------- Vorlage für ein Promobild ----------
// Jedes Promobild gibt es hell (docs/promo) und dunkel (docs/promo/dunkel). Die Farben sind die der App:
// hell Beige mit Dunkelgrün, dunkel Anthrazit mit Rosé. Die App-Ausschnitte kommen aus demselben Farbschema.
const FARBEN = {
  hell: { grund: '#f2f0eb', text: '#2b2929', akzent: '#314f40', papyrus: '#f1ecd8', leise: '#474c48', karte: '#ffffff', schatten: '43, 41, 41', schwarz: '#000' },
  dunkel: { grund: '#1e1a1b', text: '#f2f0eb', akzent: '#e9a7b1', papyrus: '#362f31', leise: '#d9ccd6', karte: '#2b2929', schatten: '0, 0, 0', schwarz: '#8f8f8f' },
};
const ORDNER = { hell: PROMO, dunkel: path.join(PROMO, 'dunkel') };
function vorlage({ farben: FARBEN, breite = 1080, hoehe = 1080, zeile1, zeile2, unter, bild, bildBreite = 980, oben = 470, links = (breite - bildBreite) / 2, chips, quer = false, inhalt }) {
  const kreis = quer
    ? `<div class="k k1" style="left:1120px;top:-260px;width:1100px;height:1100px"></div><div class="k k2" style="left:1070px;top:850px;width:500px;height:500px"></div>`
    : `<div class="k k1" style="left:745px;top:-430px;width:710px;height:710px"></div><div class="k k2" style="left:870px;top:920px;width:520px;height:520px"></div>`;
  const kopf = quer
    ? `<div class="marke gross">Deutsch. Direkt.<span class="klassik">Klassik</span></div>`
    : `<div class="marke">Deutsch. Direkt.<span class="klassik">Klassik</span></div>`;
  return `<!doctype html><html lang="de"><head><meta charset="utf-8"><style>
    @font-face { font-family: Atkinson; src: url(data:font/woff2;base64,${SCHRIFT}) format('woff2'); font-weight: 200 800; }
    * { box-sizing: border-box; } html, body { margin: 0; }
    body { width: ${breite}px; height: ${hoehe}px; overflow: hidden; position: relative; background: ${FARBEN.grund}; font-family: Atkinson, sans-serif; color: ${FARBEN.text}; }
    .k { position: absolute; border-radius: 50%; } .k1 { background: ${FARBEN.akzent}; } .k2 { background: ${FARBEN.papyrus}; }
    .marke { position: absolute; left: 70px; top: 66px; font-size: 40px; font-weight: 800; letter-spacing: -.01em; }
    .marke::after { content: ""; position: absolute; left: 0; top: 54px; width: 154px; height: 5px; background: linear-gradient(90deg, ${FARBEN.schwarz} 0 33.3%, #dd0000 33.3% 66.6%, #ffce00 66.6%); }
    .marke.gross { left: 100px; top: 96px; font-size: 64px; } .marke.gross::after { top: 86px; width: 238px; height: 8px; }
    /* Untertitel „Klassik“ unter dem Strich in Schwarz, Rot und Gold */
    .marke .klassik { position: absolute; left: 0; top: 64px; font-size: 24px; line-height: 1; font-weight: 800; color: ${FARBEN.akzent}; letter-spacing: .02em; white-space: nowrap; }
    .marke.gross .klassik { top: 104px; font-size: 38px; }
    h1 { position: absolute; left: 70px; top: 170px; margin: 0; font-size: 92px; line-height: 1; font-weight: 800; letter-spacing: -.02em; }
    h1 span { display: block; margin-bottom: 4px; } h1 .akzent { color: ${FARBEN.akzent}; }
    .unter { position: absolute; left: 70px; top: 390px; margin: 0; font-size: 31px; font-weight: 600; color: ${FARBEN.leise}; max-width: 900px; line-height: 1.4; }
    .karte { position: absolute; left: ${links}px; top: ${oben}px; width: ${bildBreite}px; display: flex; justify-content: center; }
    .karte img { display: block; max-width: 100%; max-height: ${hoehe - oben - 30}px; width: auto; height: auto;
      background: ${FARBEN.karte}; padding: 12px; border-radius: 30px; box-shadow: 0 20px 50px rgba(${FARBEN.schatten}, ${FARBEN.karte === '#ffffff' ? '.16' : '.5'}); }
    .quer h1 { left: 100px; top: 290px; font-size: 104px; } .quer .unter { left: 100px; top: 850px; }
    .chips { position: absolute; left: 100px; top: 620px; width: 840px; display: flex; flex-wrap: wrap; gap: 16px; }
    .chips span { border: 5px solid ${FARBEN.akzent}; color: ${FARBEN.akzent}; border-radius: 999px; padding: 6px 28px; font-size: 34px; font-weight: 800; }
  </style></head><body class="${quer ? 'quer' : ''}">${kreis}${kopf}
    <h1><span>${zeile1}</span><span class="akzent">${zeile2}</span></h1>
    ${unter ? `<p class="unter">${unter}</p>` : ''}
    ${chips ? `<div class="chips">${chips.map((c) => `<span>${c}</span>`).join('')}</div>` : ''}
    ${bild ? `<div class="karte"><img src="data:image/png;base64,${bild.toString('base64')}"></div>` : ''}
    ${inhalt || ''}
  </body></html>`;
}
async function promo(browser, schema, datei, daten) {
  const s = await browser.newPage({ viewport: { width: daten.breite || 1080, height: daten.hoehe || 1080 } });
  await s.setContent(vorlage({ ...daten, farben: FARBEN[schema] }));
  await s.evaluate(() => document.fonts.ready);
  await s.waitForTimeout(200);
  fs.mkdirSync(ORDNER[schema], { recursive: true });
  await s.screenshot({ path: path.join(ORDNER[schema], datei) });
  await s.close();
  console.log('  ' + path.relative(PROMO, path.join(ORDNER[schema], datei)));
}

// Ausschnitte aus der App für die Promobilder, im Farbschema „hell“ oder „dunkel“.
async function aufnahmen(browser, kontrast) {
  // Lese-Ansicht: Titel, Leiste (drei große Knöpfe, Erklärungen), Kopf über dem Text, Strophe 1.
  let s = await neueSeite(browser, { hoehe: 1100, stimmen: true, werte: { kontrast } });
  await oeffne(s, '#/werk/goethe-erlkoenig', { ausschnitt: true });
  // Ohne „Text ändern“: Der Knopf wäre am Rand vom Bild halb abgeschnitten.
  await s.addStyleTag({ content: OHNE_AKTIONEN });
  const zeilen = await ausschnitt(s, '.werk-kopf', '#ab-a01');
  // Vorlesen läuft: Knöpfe über dem Text, Stimmen-Zeile, gelber Satz.
  await s.click('.text-kopf .kopf-l button');
  await s.waitForSelector('.leicht .satz.spricht');
  await s.mouse.move(0, 0); await s.waitForTimeout(300);
  const hoeren = await ausschnitt(s, '.text-kopf', '#ab-a01');
  await s.close();

  // Ansicht „Nur Leichte Sprache, groß“.
  s = await neueSeite(browser, { werte: { ansicht: 'leicht', kontrast } });
  await oeffne(s, '#/werk/goethe-erlkoenig/nurtext', { ausschnitt: true });
  await s.addStyleTag({ content: OHNE_AKTIONEN });
  const ruhe = await ausschnitt(s, '#ab-a01', '#ab-a01', -3);
  await s.close();

  // Bibliothek und Start-Seite.
  s = await neueSeite(browser, { hoehe: 1000, werte: { kontrast } });
  await oeffne(s, '#/', { ausschnitt: true });
  const bibliothek = await ausschnitt(s, '.bibliothek', '.werk-liste li:nth-child(4)');
  await oeffne(s, '#/start', { ausschnitt: true });
  const start = await ausschnitt(s, '.start-text', '.start-text', 24);
  await s.close();

  // Text vereinfachen: leer, mit Ergebnis und Dialog für den Datei-Export.
  s = await neueSeite(browser, { breite: 1600, hoehe: 1020, modell: true, werte: { kontrast } });
  await oeffne(s, '#/eigen', { ausschnitt: true });
  const leer = await ausschnitt(s, '.arbeit-leiste', '.arbeit');
  await uebersetzt(s, { ausschnitt: true });
  const ergebnis = await ausschnitt(s, '.arbeit', '.arbeit', 6);
  await s.getByRole('button', { name: 'Als Datei speichern', exact: true }).click();
  await s.waitForSelector('dialog[open]'); await s.waitForTimeout(300);
  const speichern = await s.locator('dialog[open]').screenshot();
  await s.close();
  return { zeilen, hoeren, ruhe, bibliothek, start, leer, ergebnis, speichern };
}

async function promobilder(browser, schema) {
  console.log(`Promobilder (${schema})`);
  const { zeilen, hoeren, ruhe, bibliothek, start, leer, ergebnis, speichern } = await aufnahmen(browser, schema);
  await promo(browser, schema, '02-zeile-fuer-zeile.png', { zeile1: 'Original und', zeile2: 'Leichte Sprache.', unter: 'Zeile für Zeile.', bild: zeilen, oben: 500 });
  await promo(browser, schema, '03-zum-anhoeren.png', { zeile1: 'Lesen und', zeile2: 'Hören.', unter: 'Der Text wird vorgelesen. Zeile für Zeile.', bild: hoeren });
  await promo(browser, schema, '04-ihr-text.png', { zeile1: 'Ihr Text.', zeile2: 'In Leichter Sprache.', unter: 'Links Ihr Text. Rechts der Entwurf in Leichter Sprache. Zum Prüfen, Vorlesen und Speichern.', oben: 520, bild: ergebnis });
  await promo(browser, schema, '05-querformat.png', { breite: 1920, hoehe: 1080, quer: true, zeile1: 'Deutsch für Alle.', zeile2: 'Leicht &amp; einfach.', chips: ['Offline nach der Einrichtung', 'Eigene Texte', 'Mit Vorlesen', 'Klassiker-Bibliothek'], unter: 'Windows-Programm · 10 Übersetzungen gratis', bild: start, bildBreite: 880, links: 960, oben: 230 });
  await promo(browser, schema, '06-eigener-text.png', { zeile1: 'Eigener Text.', zeile2: 'Leichte Sprache.', unter: 'Text schreiben. Text einfügen. Datei öffnen.', bild: leer });
  await promo(browser, schema, '08-klassiker.png', { zeile1: 'Klassiker.', zeile2: 'Leicht gelesen.', unter: 'Goethe, Schiller und mehr. Mit Vorlesen.', bild: bibliothek });
  await promo(browser, schema, '10-nur-text.png', { zeile1: 'Leichte Sprache.', zeile2: 'Groß und in Ruhe.', unter: 'Zum Lesen und Vorlesen. Ohne Ablenkung.', bild: ruhe, oben: 500 });
  await promo(browser, schema, '11-speichern.png', { zeile1: 'Speichern.', zeile2: 'Als PDF oder ODT.', unter: 'Mit dem Original oder ohne.', bild: speichern, bildBreite: 860, oben: 500 });
  for (const [datei, daten] of require('./textmotive')(FARBEN[schema])) await promo(browser, schema, datei, daten);
}

(async () => {
  const browser = await chromium.launch();
  try {
    // Nur die Promobilder: node werkzeuge/promo/bilder.js [Adresse] --nur-promo
    for (const schema of ['hell', 'dunkel']) await promobilder(browser, schema);
    if (process.argv.includes('--nur-promo')) { await (await neueSeite(browser, { skala: 1 })).close(); return; }

    let s;
    console.log('Bilder für die Verkaufsseite');
    const jpg = async (s, datei, opt = {}) => { await s.screenshot({ path: path.join(SEITE, datei), type: 'jpeg', quality: 84, ...opt }); console.log('  ' + datei); };
    // Die Bilder der Verkaufsseite sind so breit wie ein Laptop (1366 Pixel). Auf der Seite wird die App so größer und besser lesbar.
    // Skala 1,5: scharf auch auf Bildschirmen mit hoher Auflösung.
    // Lese-Ansicht mit offener Liste „Schwere Wörter“: Die Wörter sind im Original markiert. „Hexenmeister“ ist angeklickt.
    // Etwas höher als die anderen Bilder: So ist die Karte „Hexenmeister“ rechts ganz zu sehen.
    s = await neueSeite(browser, { skala: 1.5, breite: 1366, hoehe: 1200 });
    await oeffne(s, '#/werk/goethe-zauberlehrling/woerter');
    await s.locator('#paare .schwer-wort', { hasText: 'Hexenmeister' }).first().click();
    await s.evaluate(() => { document.activeElement?.blur(); window.scrollTo(0, 0); });
    await s.mouse.move(0, 0); await s.waitForTimeout(300);
    await jpg(s, 'woerter.jpg');
    await s.close();
    // Vorlesen: Die Leichte Sprache wird vorgelesen. „Vorlesen beenden“ steht neben der Überschrift, der Satz ist gelb.
    s = await neueSeite(browser, { skala: 1.5, breite: 1366, hoehe: 860, stimmen: true });
    await oeffne(s, '#/werk/goethe-erlkoenig');
    await s.click('.text-kopf .kopf-l button');
    await s.waitForSelector('.leicht .satz.spricht');
    await s.evaluate(() => window.scrollTo(0, document.querySelector('.werk-kopf').getBoundingClientRect().top + scrollY - 16));
    await s.mouse.move(0, 0); await s.waitForTimeout(400);
    await jpg(s, 'vorlesen.jpg');
    await s.close();
    s = await neueSeite(browser, { skala: 1.5, breite: 1366, hoehe: 860, modell: true });
    await uebersetzt(s); await jpg(s, 'eigener-text.jpg');
    await s.close();

    // Alte Dateien: Die Verkaufsseite zeigt die Grundrechte, die Start-Seite und die Bibliothek nicht mehr als eigenes Bild.
    for (const alt of ['grundgesetz.jpg', 'start.jpg', 'bibliothek.jpg']) fs.rmSync(path.join(SEITE, alt), { force: true });

    console.log('Bilder für die README');
    const png = async (s, datei, opt = {}) => { await s.screenshot({ path: path.join(README, datei), ...opt }); console.log('  ' + datei); };
    s = await neueSeite(browser, { skala: 1, breite: 1280, hoehe: 900 });
    await oeffne(s, '#/'); await png(s, 'buecherei.png');
    await oeffne(s, '#/werk/goethe-erlkoenig'); await s.evaluate(() => window.scrollTo(0, 420)); await s.waitForTimeout(600); await png(s, 'parallelansicht.png');
    await s.close();
    s = await neueSeite(browser, { skala: 1, breite: 1280, hoehe: 900, werte: { kontrast: 'kontrast', schrift: 150 } });
    await oeffne(s, '#/werk/goethe-erlkoenig');
    await s.locator('.text-kopf').evaluate((kopf) => kopf.scrollIntoView());
    await png(s, 'kontrast-gross.png');
    await s.close();
    s = await neueSeite(browser, { skala: 1, breite: 1280, hoehe: 900, modell: true });
    await uebersetzt(s); await png(s, 'eigener-text.png');
    await s.close();

    // Einstellungen zurück auf den Grund-Stand.
    s = await neueSeite(browser, { skala: 1 }); await s.close();
  } finally {
    await browser.close();
  }
})().catch((e) => { console.error(e); process.exit(1); });
