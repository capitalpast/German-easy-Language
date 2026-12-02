// Automatische Barrierefreiheits-Prüfung. Vorher den Entwicklungs-Server starten:
//   cargo run -p kern --bin ls-server -- --daten /tmp/ls-test-daten
// Dann: npm install && node pruefen.js [http://127.0.0.1:4780]
// Geprüft wird: axe-core (WCAG 2.2 A und AA) auf jeder Seite in jedem Farbschema, Kontrast auch bei AAA,
// Tastaturbedienung, sichtbarer Fokus, Schrift 300 % ohne waagrechtes Scrollen, Größe der Bedienelemente.
const { chromium } = require('playwright');
const fs = require('fs');
const axe = fs.readFileSync(require.resolve('axe-core/axe.min.js'), 'utf8');
const URL = process.argv[2] || 'http://127.0.0.1:4780';
const SEITEN = [['Start', '#/start'], ['Bibliothek', '#/'], ['Werk', '#/werk/goethe-erlkoenig'], ['Werk+Erklärung', '#/werk/goethe-erlkoenig/ueber'], ['Werk+Wörter', '#/werk/goethe-erlkoenig/woerter'], ['Mein Text', '#/eigen'], ['Werkzeuge', '#/eigen/werkzeuge'], ['Nur Leichte', '#/werk/goethe-erlkoenig/nurtext'], ['Einstellungen', '#/einstellungen'], ['Hilfe', '#/hilfe']];
const FARBEN = ['hell', 'dunkel', 'kontrast'];
let fehler = 0;
const melde = (ok, text) => { console.log((ok ? '  ok      ' : '  FEHLER  ') + text); if (!ok) fehler++; };

async function api(seite, name, args = {}) { return seite.evaluate(async ([n, a]) => (await fetch('/api/' + n, { method: 'POST', body: JSON.stringify(a) })).json(), [name, args]); }
async function oeffne(seite, hash) {
  await seite.goto(URL + '/' + hash);
  await seite.reload();
  await seite.waitForSelector('main h1');
  await seite.waitForLoadState('networkidle');
}

(async () => {
  const browser = await chromium.launch();
  const seite = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await seite.goto(URL);
  await api(seite, 'einstellungen_speichern', { werte: { warnung_gelesen: true, original_dazu: false, schrift: 100, kontrast: 'hell', ansicht: 'nebeneinander', erklaerungen: false } });

  console.log('\n1. axe-core: WCAG 2.2 A und AA, dazu Kontrast nach AAA (7:1)');
  for (const farbe of FARBEN) {
    await api(seite, 'einstellungen_speichern', { werte: { kontrast: farbe } });
    for (const [name, hash] of SEITEN) {
      await oeffne(seite, hash);
      await seite.evaluate(axe);
      const r = await seite.evaluate(() => window.axe.run(document, { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'] }, rules: { 'color-contrast-enhanced': { enabled: true } } }));
      const liste = r.violations.map((v) => `${v.id} (${v.nodes.length}×): ${v.nodes[0].target} – ${v.nodes[0].failureSummary.split('\n')[1] || ''}`);
      melde(liste.length === 0, `${farbe.padEnd(8)} ${name.padEnd(14)} ${r.passes.length} Regeln bestanden` + (liste.length ? '\n            ' + liste.join('\n            ') : ''));
    }
  }
  await api(seite, 'einstellungen_speichern', { werte: { kontrast: 'hell' } });

  console.log('\n2. Kein Hinweis-Fenster beim Start');
  await api(seite, 'einstellungen_speichern', { werte: { warnung_gelesen: false } });
  await oeffne(seite, '#/');
  await seite.waitForTimeout(500);
  melde(!(await seite.$('dialog[open]')), 'Beim Start öffnet sich kein Fenster');

  console.log('\n3. Bedienung nur mit der Tastatur');
  await oeffne(seite, '#/');
  await seite.keyboard.press('Tab');
  melde(await seite.evaluate(() => document.activeElement.id === 'sprung'), 'Erster Tab-Schritt: Sprung-Link „Zum Inhalt springen“');
  const besucht = [];
  for (let i = 0; i < 40; i++) {
    await seite.keyboard.press('Tab');
    const e = await seite.evaluate(() => { const a = document.activeElement; const s = getComputedStyle(a); return { text: (a.getAttribute('aria-label') || a.textContent || a.id).trim().slice(0, 40), tag: a.tagName, rahmen: s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) >= 2 }; });
    if (e.tag === 'BODY') break;
    besucht.push(e);
  }
  melde(besucht.every((e) => e.rahmen), `Alle ${besucht.length} erreichten Elemente zeigen einen sichtbaren Fokus-Rahmen`);
  const erwartet = await seite.evaluate(() => [...document.querySelectorAll('a[href], button, input, select, textarea')].filter((e) => e.id !== 'sprung' && e.offsetParent !== null && !e.disabled).length);
  melde(besucht.length === erwartet, `Tab erreicht alle ${erwartet} Bedienelemente der Bibliothek (erreicht: ${besucht.length})`);
  await seite.focus('a[href="#/werk/goethe-erlkoenig"]');
  await seite.keyboard.press('Enter');
  await seite.waitForSelector('.paar');
  melde(await seite.evaluate(() => document.activeElement.id === 'inhalt'), 'Nach dem Seitenwechsel liegt der Fokus auf dem Inhalt');
  melde((await seite.title()).startsWith('Erlkönig'), 'Der Fenstertitel nennt die neue Seite: ' + (await seite.title()));
  melde(await seite.locator('#erklaerungen').isHidden(), 'Die Erklärungen sind zu Beginn zu, der Text steht oben');
  await seite.focus('#thema-inhalt');
  await seite.keyboard.press('Enter');
  melde(await seite.locator('#erklaerungen').isVisible() && await seite.getAttribute('#thema-inhalt', 'aria-expanded') === 'true', 'Knopf „Worum geht es?“ öffnet die Erklärungen, Zustand ist für Screenreader erkennbar');
  await seite.focus('#thema-woerter');
  await seite.keyboard.press('Space');
  melde(await seite.locator('dl.wort-liste').count() === 1 && await seite.getAttribute('#thema-woerter', 'aria-expanded') === 'true' && await seite.getAttribute('#thema-inhalt', 'aria-expanded') === 'false', 'Thema „Schwere Wörter“ mit Leertaste wählbar, Zustand ist für Screenreader erkennbar');
  await seite.keyboard.press('Enter');
  melde(await seite.locator('#erklaerungen').isHidden() && await seite.getAttribute('#thema-woerter', 'aria-expanded') === 'false', 'Derselbe Knopf schließt die Erklärungen wieder');
  await seite.focus('[data-ansicht="leicht"]');
  await seite.keyboard.press('Space');
  melde(await seite.getAttribute('[data-ansicht="leicht"]', 'aria-pressed') === 'true' && await seite.locator('#ab-a01 .original').first().isHidden(), '„Nur Leichte Sprache“ per Leertaste: der Zustand ist für Screenreader erkennbar, das Original ist weg');
  await seite.focus('[data-ansicht="nebeneinander"]');
  await seite.keyboard.press('Space');
  melde(await seite.getAttribute('[data-ansicht="nebeneinander"]', 'aria-pressed') === 'true' && await seite.locator('#ab-a01 .original').first().isVisible() && await seite.evaluate(() => document.activeElement.dataset.ansicht === 'nebeneinander'), '„Neben-einander“ zeigt wieder beide Texte, der Fokus bleibt auf dem gewählten Knopf');
  await seite.focus('#ab-a01 button'); await seite.keyboard.press('Enter');
  melde(await seite.evaluate(() => document.activeElement.tagName === 'TEXTAREA' && !!document.querySelector(`label[for="${document.activeElement.id}"]`)), '„Text ändern“ öffnet ein beschriftetes Textfeld und setzt den Fokus hinein');

  console.log('\n4. Schrift 300 %: kein waagrechtes Scrollen, kein abgeschnittener Text');
  await api(seite, 'einstellungen_speichern', { werte: { schrift: 300 } });
  for (const breite of [1280, 800]) {
    await seite.setViewportSize({ width: breite, height: 900 });
    for (const [name, hash] of SEITEN) {
      await oeffne(seite, hash);
      const m = await seite.evaluate(() => ({ breit: document.documentElement.scrollWidth, sicht: document.documentElement.clientWidth,
        raus: [...document.querySelectorAll('main *, header *')].filter((e) => e.offsetParent && e.getBoundingClientRect().right > document.documentElement.clientWidth + 1).map((e) => e.tagName + ':' + e.textContent.trim().slice(0, 25)).slice(0, 3) }));
      melde(m.breit <= m.sicht + 1 && m.raus.length === 0, `${breite}px ${name.padEnd(14)} Inhalt ${m.breit}px in Fenster ${m.sicht}px` + (m.raus.length ? ' – ragt hinaus: ' + m.raus.join(' | ') : ''));
    }
  }
  await seite.screenshot({ path: 'schrift-300.png' });
  await api(seite, 'einstellungen_speichern', { werte: { schrift: 100 } });
  await seite.setViewportSize({ width: 1280, height: 900 });

  console.log('\n5. Größe der Bedienelemente (WCAG 2.5.8: mindestens 24 × 24 Pixel)');
  for (const [name, hash] of SEITEN) {
    await oeffne(seite, hash);
    const klein = await seite.evaluate(() => [...document.querySelectorAll('button, a.knopf, select, input, textarea, summary')].filter((e) => e.offsetParent).map((e) => { const r = e.getBoundingClientRect(); return { t: (e.textContent || e.id).trim().slice(0, 20), w: Math.round(r.width), h: Math.round(r.height) }; }).filter((x) => x.w < 24 || x.h < 24));
    melde(klein.length === 0, `${name}` + (klein.length ? ': zu klein: ' + JSON.stringify(klein) : ''));
  }

  console.log('\n6. Aufbau für Screenreader');
  for (const [name, hash] of SEITEN) {
    await oeffne(seite, hash);
    const a = await seite.evaluate(() => {
      const stufen = [...document.querySelectorAll('h1, h2, h3, h4')].filter((e) => e.offsetParent).map((e) => +e.tagName[1]);
      return { h1: stufen.filter((s) => s === 1).length, sprung: stufen.some((s, i) => i && s - stufen[i - 1] > 1), lang: document.documentElement.lang,
        marken: ['header', 'nav', 'main'].every((s) => document.querySelector(s)), live: !!document.querySelector('[aria-live]') };
    });
    melde(a.h1 === 1 && !a.sprung && a.lang === 'de' && a.marken && a.live, `${name.padEnd(14)} 1 Hauptüberschrift, keine übersprungene Stufe, Sprache „de“, Bereiche header/nav/main, Ansage-Bereich`);
  }

  console.log('\n7. Vorlesen: Hervorhebung und Abbruch mit Escape');
  await seite.addInitScript(() => {
    // Der Test-Browser hat keine Stimmen. Diese Attrappe spricht nichts, verhält sich aber wie die Sprachausgabe.
    const stimme = { lang: 'de-DE', name: 'Test' };
    let lauf = null;
    window.SpeechSynthesisUtterance = function (t) { this.text = t; };
    Object.defineProperty(window, 'speechSynthesis', { value: { getVoices: () => [stimme], speak: (u) => { window.__gesprochen = (window.__gesprochen || []).concat(u.text); lauf = setTimeout(() => u.onend(), 400); }, cancel: () => clearTimeout(lauf) } });
  });
  await oeffne(seite, '#/werk/goethe-erlkoenig');
  await seite.click('.text-kopf .kopf-l button');
  await seite.waitForSelector('.leicht .satz.spricht');
  melde(true, 'Der gesprochene Satz ist hervorgehoben');
  melde(await seite.evaluate(() => window.__gesprochen[0] === 'Es ist spät in der Nacht.'), 'Gesprochen wird der Text in Leichter Sprache ab dem ersten Satz');
  await seite.keyboard.press('Escape');
  await seite.waitForTimeout(600);
  melde(await seite.locator('.spricht').count() === 0 && await seite.evaluate(() => window.__gesprochen.length <= 2), 'Escape beendet das Vorlesen');
  await seite.goto(URL + '/#/werk/schiller-buergschaft'); await seite.reload(); await seite.waitForSelector('.paar');
  await api(seite, 'einstellungen_speichern', { werte: { trennung: 'bindestrich' } });
  await seite.click('.text-kopf .kopf-l button');
  await seite.waitForSelector('.satz.spricht');
  melde(await seite.evaluate(() => !window.__gesprochen.join(' ').includes('·') && !window.__gesprochen.join(' ').includes('**')), 'Trennzeichen und Fett-Marken werden nicht mitgesprochen');
  await seite.keyboard.press('Escape');

  await browser.close();
  console.log(fehler ? `\n${fehler} Prüfungen sind fehlgeschlagen.` : '\nAlle Prüfungen bestanden.');
  process.exit(fehler ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(2); });
