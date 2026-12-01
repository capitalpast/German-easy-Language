// Funktionale Browser-Regressionen. Vorher ls-server mit separaten Testdaten starten.
// Aufruf: node regressionen.js [http://127.0.0.1:4780]
// Modell und Zwischenablage werden gezielt simuliert; es werden keine Nutzerdaten gespeichert.
const assert = require('node:assert/strict');
const { chromium } = require('playwright');
const URL = process.argv[2] || 'http://127.0.0.1:4780';
const LEICHT = 'Der **Erl·könig** kommt.';
let anzahl = 0;
function bestanden(text) { anzahl++; console.log('  ok      ' + text); }

(async () => {
  const browser = await chromium.launch();
  try {
    const seite = await browser.newPage({ viewport: { width: 1280, height: 900 } });
    const fehler = [];
    seite.on('pageerror', (e) => fehler.push(e.message));
    let schrift = 100;
    await seite.route('**/api/start', async (route) => {
      const response = await route.fetch();
      const daten = await response.json();
      daten.einstellungen = { ...daten.einstellungen, schrift, kontrast: 'hell', trennung: 'bindestrich', ansicht: 'nebeneinander' };
      await route.fulfill({ response, json: daten });
    });
    async function oeffne(hash) {
      await seite.goto(URL + '/' + hash);
      await seite.reload();
      await seite.waitForSelector('main h1');
      await seite.waitForLoadState('networkidle');
    }

    for (const breite of [1280, 800]) {
      await seite.setViewportSize({ width: breite, height: 900 });
      for (schrift of [100, 300]) {
        await oeffne('#/start');
        const grenzen = await seite.locator('.weg-karte').evaluateAll((karten) => karten.map((karte) => {
          const r = karte.getBoundingClientRect();
          return { links: r.left, rechts: r.right, breite: document.documentElement.clientWidth };
        }));
        assert.equal(grenzen.length, 2);
        assert.ok(grenzen.every((g) => g.links >= 0 && g.rechts <= g.breite + 1), JSON.stringify(grenzen));
        bestanden(`Start: beide Wege bei ${breite}px und ${schrift}% Schrift im Fenster`);
      }
    }

    schrift = 100;
    await oeffne('#/werk/schiller-buergschaft');
    await oeffne('#/start');
    assert.equal(await seite.locator('.zuletzt a').first().getAttribute('href'), '#/werk/schiller-buergschaft');
    assert.match(await seite.locator('.zuletzt a').first().textContent(), /Bürgschaft/);
    bestanden('Start: zuletzt gelesener Text steht oben in „Zuletzt benutzt“');

    // Sprung-Links in den Einstellungen: Der Bereich steht danach oben und hat den Fokus (auch ohne neues Laden der Seite).
    await oeffne('#/einstellungen');
    await seite.getByRole('navigation', { name: 'Auf dieser Seite:' }).getByRole('link', { name: 'Übersetzen', exact: true }).click();
    await seite.waitForFunction(() => document.activeElement?.id === 'uebersetzen');
    await seite.waitForFunction(() => { const r = document.querySelector('#uebersetzen').getBoundingClientRect(); return r.top >= 0 && r.top < 200; });
    bestanden('Einstellungen: Sprung-Link setzt Fokus und scrollt zum Bereich');

    await oeffne('#/eigen/werkzeuge');
    for (let i = 0; i < 3; i++) await seite.getByRole('button', { name: 'Wort tauschen', exact: true }).click();
    await seite.getByRole('button', { name: 'Wort 2 entfernen', exact: true }).click();
    await seite.getByRole('button', { name: 'Wort tauschen', exact: true }).click();
    const ids = await seite.locator('#e-woerter input').evaluateAll((felder) => felder.map((f) => f.id));
    assert.equal(ids.length, 6);
    assert.equal(new Set(ids).size, ids.length, 'Feld-IDs müssen nach Löschen und Hinzufügen eindeutig bleiben');
    assert.ok(await seite.locator('#e-woerter .wort-zeile').evaluateAll((zeilen) => zeilen.every((z) =>
      [...z.querySelectorAll('label')].every((label) => z.contains(label.control)))));
    const letztesLabel = seite.locator('#e-woerter .wort-zeile').last().locator('label').first();
    await letztesLabel.click();
    assert.ok(await seite.locator('#e-woerter .wort-zeile').last().locator('input').first().evaluate((feld) => document.activeElement === feld));
    bestanden('Wörter-Liste: eindeutige IDs und richtige Label-Zuordnung nach Entfernen/Hinzufügen');

    // Ein gespeicherter Text und ein fertiger Modellauftrag machen beide Kopierwege erreichbar.
    await seite.route('**/api/eigener_text', (route) => route.fulfill({ json: {
      id: 42, titel: 'Regressionstest', original: 'Original.', leicht: LEICHT,
      textsorte: 'prosa', glossar: '[]', status: 'maschinell', modell: '', pruefer: '',
    } }));
    await seite.route('**/api/uebersetzungen', (route) => route.fulfill({ json: { grenze: 10, genutzt: 0, rest: 10, unbegrenzt: false } }));
    await seite.route('**/api/modelle', (route) => route.fulfill({ json: { programm: true, gewaehlt: 'test', modelle: [{ id: 'test', vorhanden: true }] } }));
    await seite.route('**/api/uebersetzen_start', (route) => route.fulfill({ json: { auftrag: 1 } }));
    await seite.route('**/api/uebersetzen_stand', (route) => route.fulfill({ json: {
      zustand: 'fertig', fertig: 1, gesamt: 1, modell: 'test', stuecke: [{ original: 'Original.', leicht: LEICHT }],
    } }));

    // Start-Seite: Text im kleinen Feld. Der Knopf öffnet „Mein Text“ mit dem Text und übersetzt gleich.
    await oeffne('#/start');
    await seite.locator('#start-los').click();
    await seite.locator('.start-schnell .kasten.warnung').waitFor();
    assert.equal(await seite.evaluate(() => document.activeElement.id), 'start-feld', 'Leeres Feld: Fokus zurück ins Feld');
    await seite.getByRole('textbox', { name: 'Ihren Text gleich hier übersetzen' }).fill('Original vom Start.');
    await seite.locator('#start-los').click();
    await seite.waitForFunction(() => location.hash === '#/eigen');
    await seite.locator('.ergebnis-text').waitFor();
    assert.equal(await seite.locator('#s-text').inputValue(), 'Original vom Start.');
    await seite.waitForFunction(() => document.activeElement?.id === 's-ergebnis');
    bestanden('Start: kleines Feld gibt den Text an „Mein Text“ und übersetzt gleich');

    for (const weg of ['Bearbeitung', 'Schnellübersetzung']) {
      await oeffne(weg === 'Bearbeitung' ? '#/eigen/42' : '#/eigen');
      if (weg === 'Schnellübersetzung') {
        await seite.locator('#s-text').fill('Original.');
        await seite.locator('#s-start').click();
      }
      const kopieren = seite.getByRole('button', { name: 'Text kopieren', exact: true });
      await kopieren.waitFor();
      for (const fall of ['erlaubt', 'fehlt', 'verweigert']) {
        await seite.evaluate((fall) => {
          document.querySelectorAll('.kasten.fehler').forEach((e) => e.remove());
          document.querySelector('#ansage').textContent = '';
          window.kopierterText = null;
          Object.defineProperty(navigator, 'clipboard', { configurable: true, value: fall === 'fehlt' ? undefined : {
            writeText: (text) => {
              if (fall === 'verweigert') return Promise.reject(new DOMException('Clipboard denied', 'NotAllowedError'));
              window.kopierterText = text;
              return new Promise((resolve) => { window.kopierenFertig = resolve; });
            },
          } });
        }, fall);
        await kopieren.click();
        if (fall === 'erlaubt') {
          await seite.waitForFunction(() => window.kopierterText !== null);
          assert.equal(await seite.evaluate(() => window.kopierterText), 'Der Erl-König kommt.');
          assert.equal(await seite.locator('#ansage').textContent(), '', 'Erfolg erst nach abgeschlossenem Kopieren melden');
          await seite.evaluate(() => window.kopierenFertig());
          await seite.waitForFunction(() => document.querySelector('#ansage').textContent === 'Der Text ist kopiert.');
        } else {
          await seite.waitForFunction(() => document.querySelector('#ansage').textContent.includes('Der Text konnte nicht kopiert werden.'));
          assert.match(await seite.locator('[role="alert"]').last().textContent(), /Der Text konnte nicht kopiert werden\./);
          assert.doesNotMatch(await seite.locator('#ansage').textContent(), /Der Text ist kopiert\./);
        }
        bestanden(`${weg}: Zwischenablage ${fall}`);
      }
    }
    assert.deepEqual(fehler, [], 'Keine unbehandelten Browserfehler');
    console.log(`\nAlle ${anzahl} Regressionen bestanden.`);
  } finally {
    await browser.close();
  }
})().catch((e) => { console.error(e); process.exitCode = 1; });
