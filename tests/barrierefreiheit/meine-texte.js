// Mit isolierten Testdaten ausführen: node meine-texte.js [URL]
const assert = require('node:assert/strict');
const { chromium } = require('playwright');
const URL = process.argv[2] || 'http://127.0.0.1:4780';
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1200, height: 850 } });
  let id;
  try {
    await page.goto(URL);
    async function api(name, args = {}) {
      return page.evaluate(async ([name, args]) => {
        const r = await fetch('/api/' + name, { method: 'POST', body: JSON.stringify(args) });
        if (!r.ok) throw new Error(await r.text());
        return r.json();
      }, [name, args]);
    }
    await api('einstellungen_speichern', { werte: { schrift: 100, kontrast: 'hell' } });
    await page.reload();
    await page.locator('#haupt-nav a[href="#/eigen"]').click();
    await page.locator('#s-text').fill('Brief an die Schule.');
    await page.locator('#haupt-nav a[href="#/texte"]').click();
    await page.waitForSelector('main h1');
    await page.locator('#haupt-nav a[href="#/eigen"]').click();
    assert.equal(await page.locator('#s-text').inputValue(), 'Brief an die Schule.');
    await page.route('**/api/modelle', r => r.fulfill({ json: { programm: true, gewaehlt: 'test', modelle: [{ id: 'test', vorhanden: true }] } }));
    await page.route('**/api/uebersetzen_start', r => r.fulfill({ json: { auftrag: 1 } }));
    await page.route('**/api/uebersetzen_stand', r => r.fulfill({ json: { zustand: 'fertig', fertig: 1, gesamt: 1, stuecke: [{ original: 'Brief an die Schule.', leicht: 'Mein Kind ist krank.' }] } }));
    await page.locator('#s-start').click();
    await page.locator('#s-speicher-titel').fill('Schulbrief Regression');
    await page.getByRole('button', { name: 'In Meine Texte speichern', exact: true }).evaluate(button => { button.click(); button.click(); });
    await page.getByText('Der Text ist in Meine Texte gespeichert.').waitFor();
    const liste = await api('eigene_liste');
    id = liste.find(x => x.titel === 'Schulbrief Regression').id;
    assert.equal(liste.filter(x => x.titel === 'Schulbrief Regression').length, 1);
    await page.locator('#haupt-nav a[href="#/texte"]').click();
    await page.locator('#texte-suche').fill('Schulbrief Regression');
    await page.locator('#text-' + id).click();
    await page.locator('.nur-text').waitFor();
    assert.match(await page.locator('.nur-text').innerText(), /Mein Kind ist krank/);
    assert.equal(await page.locator('#haupt-nav [aria-current="page"]').getAttribute('href'), '#/texte');
    await page.getByRole('link', { name: 'Zurück zu: Meine Texte', exact: true }).first().click();
    await page.locator('#texte-suche').waitFor();
    assert.equal(await page.locator('#texte-suche').inputValue(), 'Schulbrief Regression');
    await page.waitForFunction(id => document.activeElement.id === 'text-' + id, id);
    await page.locator('#texte-status').selectOption('geprueft');
    await page.getByText('Kein passender Text gefunden.', { exact: false }).waitFor();
    console.log('PASS: Eingabe bleibt erhalten, Ergebnis speichern ohne Duplikate, Suche, Lesen, Rückweg und Prüfstand.');
    const axe = require('node:fs').readFileSync(require.resolve('axe-core/axe.min.js'), 'utf8');
    for (const kontrast of ['hell', 'dunkel', 'kontrast']) {
      for (const schrift of [100, 300]) {
        await api('einstellungen_speichern', { werte: { schrift, kontrast } });
        await page.setViewportSize({ width: schrift === 300 ? 800 : 1200, height: 850 });
        for (const route of ['texte', 'texte/' + id]) {
          await page.goto(URL + '/#/' + route);
          await page.reload();
          await page.waitForSelector(route === 'texte' ? '#texte-suche' : '.nur-text');
          await page.evaluate(axe);
          const result = await page.evaluate(() => window.axe.run(document, { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa', 'best-practice'] } }));
          assert.deepEqual(result.violations.map(v => v.id), [], route + ' / ' + kontrast + ' / ' + schrift);
          assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth + 1), 'Kein horizontales Scrollen');
        }
      }
    }
    await api('einstellungen_speichern', { werte: { schrift: 100, kontrast: 'hell' } });
    await page.goto(URL + '/#/texte');
    await page.reload();
    console.log('PASS: Beide neuen Ansichten in drei Farbschemata bei 100 und 300 Prozent Schrift.');
    await api('eigener_loeschen', { id });
    id = null;
    await page.route('**/api/eigene_liste', r => r.fulfill({ status: 500, json: { fehler: 'Testfehler' } }));
    await page.reload();
    await page.getByRole('button', { name: 'Erneut laden' }).waitFor();
    await page.unroute('**/api/eigene_liste');
    await page.getByRole('button', { name: 'Erneut laden' }).click();
    await page.getByText('Sie haben noch keinen eigenen Text gespeichert.').waitFor();
    console.log('PASS: Ladefehler, Wiederholen und leerer Zustand.');
  } finally {
    if (id) await page.evaluate(id => fetch('/api/eigener_loeschen', { method: 'POST', body: JSON.stringify({ id }) }), id).catch(() => {});
    await browser.close();
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
