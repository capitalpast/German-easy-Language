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
    let ansichtStart = 'nebeneinander';
    await seite.route('**/api/start', async (route) => {
      const response = await route.fetch();
      const daten = await response.json();
      daten.einstellungen = { ...daten.einstellungen, schrift, kontrast: 'hell', trennung: 'bindestrich', ansicht: ansichtStart };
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

    // Leseansicht als flache Leiste (siehe stil.css bei .lese-leiste): oben die drei großen Knöpfe „Nur Leichte Sprache, groß“,
    // „Nur Original-Sprache“ und „Neben-einander“ in 1 Reihe. Darunter die Themen der Erklärungen.
    // Eine früher gespeicherte Ansicht „unter-einander“ gibt es nicht mehr: Die App zeigt dann neben-einander.
    await seite.setViewportSize({ width: 1280, height: 900 });
    ansichtStart = 'abwechselnd';
    await oeffne('#/werk/goethe-erlkoenig');
    await seite.waitForSelector('#paare.ansicht-nebeneinander');
    ansichtStart = 'nebeneinander';
    assert.equal(await seite.getByRole('button', { name: 'Unter-einander', exact: true }).count(), 0);
    const leicht = seite.getByRole('button', { name: 'Nur Leichte Sprache, groß', exact: true });
    const original = seite.getByRole('button', { name: 'Nur Original-Sprache', exact: true });
    const beide = seite.getByRole('button', { name: 'Neben-einander', exact: true });
    const knopfL = await leicht.boundingBox();
    const erkl = await seite.locator('.leiste-erklaerungen').boundingBox();
    assert.ok(erkl.y >= knopfL.y + knopfL.height, 'Erklärungen unter den großen Knöpfen');
    // „Neben-einander“ ist der dritte große Knopf: gleich hoch wie die anderen, in derselben Reihe, ohne Wort „Ansicht:“ davor.
    const knopfB = await beide.boundingBox();
    assert.equal(await beide.getAttribute('class'), await leicht.getAttribute('class'));
    assert.ok(Math.abs(knopfB.height - knopfL.height) < 1 && Math.abs(knopfB.y - knopfL.y) < 1 && knopfB.x > knopfL.x, '„Neben-einander“ so hoch wie die anderen, in derselben Reihe');
    assert.equal(await beide.getAttribute('aria-pressed'), 'true');
    assert.ok(await beide.locator('.haken').isVisible());
    assert.equal(await seite.getByText('Ansicht:', { exact: true }).count(), 0);
    assert.equal(await seite.getByRole('group', { name: 'Ansicht', exact: true }).getByRole('button').count(), 3);
    // Nur Leichte Sprache, groß
    await leicht.click();
    await seite.waitForSelector('#paare.ansicht-leicht');
    assert.equal(await leicht.getAttribute('aria-pressed'), 'true');
    assert.ok(await seite.locator('#ab-a01 .original').first().isHidden());
    assert.ok(await seite.locator('.text-kopf .kopf-o').isHidden());
    // „nurtext“ in der Adresse öffnet dieselbe Ansicht, mit dem Schild zum Prüfstand beim Titel.
    await oeffne('#/werk/goethe-erlkoenig/nurtext');
    await seite.waitForSelector('#paare.ansicht-leicht');
    assert.ok(await seite.locator('.werk-kopf .schild').isVisible());
    // Nur Original-Sprache: ohne Leichte Sprache und ohne „Text ändern“
    await original.click();
    await seite.waitForSelector('#paare.ansicht-original');
    assert.equal(await original.getAttribute('aria-pressed'), 'true');
    assert.equal(await leicht.getAttribute('aria-pressed'), 'false');
    assert.ok(await seite.locator('#ab-a01 .original').first().isVisible());
    assert.ok(await seite.locator('#ab-a01 .leicht').first().isHidden());
    assert.ok(await seite.locator('.text-kopf .kopf-l').isHidden());
    // Ein zweiter Klick auf den gedrückten Knopf geht zurück zu neben-einander. „Neben-einander“ geht auch.
    await original.click();
    await seite.waitForSelector('#paare.ansicht-nebeneinander');
    assert.equal(await beide.getAttribute('aria-pressed'), 'true');
    await leicht.click();
    await seite.waitForSelector('#paare.ansicht-leicht');
    await beide.click();
    await seite.waitForSelector('#paare.ansicht-nebeneinander');
    assert.ok(await seite.locator('#ab-a01 .original').first().isVisible());
    assert.ok(await seite.locator('#ab-a01 .leicht').first().isVisible());
    bestanden('Lese-Ansicht: drei große Knöpfe „Nur Leichte Sprache, groß“, „Nur Original-Sprache“, „Neben-einander“, Erklärungen darunter');

    // Kleiner Laptop (1366 × 768): Das Bild „Der Bücherwurm“ steht links unter dem Menü. Die Seiten-Leiste scrollt nicht.
    // In der Bibliothek steht es dann nicht noch einmal. Bei 125 % Anzeige (1093 × 614) gibt es keine Seiten-Leiste: Das Bild steht unter den Texten.
    await seite.setViewportSize({ width: 1366, height: 768 });
    await oeffne('#/');
    const leiste = await seite.evaluate(() => {
      const kopf = document.querySelector('header');
      const bild = document.querySelector('.seiten-bild img').getBoundingClientRect();
      const menue = document.querySelector('#haupt-nav').getBoundingClientRect();
      return { scrollt: kopf.scrollHeight > kopf.clientHeight, unterMenue: bild.top >= menue.bottom, hoehe: bild.height };
    });
    assert.ok(!leiste.scrollt && leiste.unterMenue && leiste.hoehe > 150, JSON.stringify(leiste));
    assert.ok(await seite.locator('.bib-bild').isHidden());
    await seite.setViewportSize({ width: 1093, height: 614 });
    await oeffne('#/');
    assert.ok(await seite.locator('.seiten-bild').isHidden());
    assert.ok(await seite.locator('.bib-bild img').isVisible());
    await seite.setViewportSize({ width: 1280, height: 900 });
    bestanden('Bücherwurm: links in der Seiten-Leiste, bei wenig Platz unter den Texten');
    await oeffne('#/werk/goethe-erlkoenig');

    // Erklärungen: Jedes Thema hat einen Knopf. „Schließen“ gibt den Fokus an den Knopf vom Thema zurück.
    await seite.getByRole('button', { name: 'Schwere Wörter', exact: true }).click();
    assert.ok(await seite.locator('#erklaerungen dl.wort-liste').isVisible());
    await seite.getByRole('button', { name: 'Über den Text', exact: true }).click();
    assert.equal(await seite.locator('#erklaerungen dl.wort-liste').count(), 0);
    assert.equal(await seite.locator('.themen [aria-expanded="true"]').count(), 1);
    await seite.locator('#erklaerungen').getByRole('button', { name: 'Schließen', exact: true }).click();
    assert.ok(await seite.locator('#erklaerungen').isHidden());
    assert.equal(await seite.evaluate(() => document.activeElement.id), 'thema-quelle');
    bestanden('Lese-Ansicht: Themen der Erklärungen öffnen, wechseln und schließen');

    // Schwere Wörter: Bei offener Liste sind die Wörter im Original markiert und klickbar. Klick zeigt die passende Karte.
    // „ächzend“ steht im Text nur als „ächzende“: Diese Form zählt auch. In der Leichten Sprache wird nichts markiert.
    const marken = seite.locator('#paare .original .schwer-wort');
    assert.ok(await marken.count() >= 5);
    assert.equal(await seite.locator('#paare .leicht .schwer-wort').count(), 0);
    assert.equal(await seite.locator('#paare .schwer-wort[role="button"]').count(), 0);
    assert.equal(await marken.first().evaluate((x) => getComputedStyle(x).backgroundColor), 'rgba(0, 0, 0, 0)');
    await seite.getByRole('button', { name: 'Schwere Wörter', exact: true }).click();
    assert.equal(await seite.locator('#paare .schwer-wort[role="button"]').count(), await marken.count());
    const aechzend = marken.filter({ hasText: /^ächzende$/ });
    assert.equal(await aechzend.count(), 1);
    await aechzend.click();
    assert.match(await seite.locator('.wort-karte.gezeigt dt').textContent(), /ächzend/);
    assert.ok(await seite.locator('.wort-karte.gezeigt').isVisible());
    assert.equal(await aechzend.evaluate((x) => x.classList.contains('aktiv')), true);
    // Mit der Tastatur: Tab zum Wort, Eingabe-Taste zeigt die Karte. Der Fokus bleibt im Text.
    const schweif = marken.filter({ hasText: /^Schweif$/ });
    await schweif.focus();
    await seite.keyboard.press('Enter');
    assert.match(await seite.locator('.wort-karte.gezeigt dt').textContent(), /Schweif/);
    assert.equal(await seite.evaluate(() => document.activeElement.textContent), 'Schweif');
    await seite.locator('#erklaerungen').getByRole('button', { name: 'Schließen', exact: true }).click();
    assert.equal(await seite.locator('#paare .schwer-wort[role="button"], #paare .schwer-wort.aktiv').count(), 0);
    bestanden('Schwere Wörter: im Original markiert, Klick oder Eingabe-Taste zeigt die Erklärung');

    // Vorlesen steht über dem Text, bei jeder Spalte neben ihrer Überschrift. Läuft das Vorlesen, bleibt alles an seinem Platz:
    // Der laufende Knopf heißt „Vorlesen beenden“ und steht neben der Überschrift der Spalte, die vorgelesen wird. Darunter die Zeile für die Stimme.
    // Die Stimme ist nachgemacht: Sie liest nie zu Ende. So bleibt der Zustand „liest gerade“ prüfbar.
    await seite.addInitScript(() => {
      window.SpeechSynthesisUtterance = function (text) { this.text = text; };
      Object.defineProperty(window, 'speechSynthesis', { configurable: true, value: { getVoices: () => [{ lang: 'de-DE', name: 'Test' }], speak: () => {}, cancel: () => {} } });
    });
    await oeffne('#/werk/goethe-erlkoenig');
    const kopfKnoepfe = (wert) => seite.locator('.text-kopf button').evaluateAll((knoepfe, wert) => knoepfe.map((k) => (wert === 'name' ? k.getAttribute('aria-label') : k.innerText.trim())), wert);
    assert.deepEqual(await kopfKnoepfe('name'), ['Original vorlesen', 'Vorlesen in Leichter Sprache']);
    assert.deepEqual(await kopfKnoepfe('text'), ['Vorlesen', 'Vorlesen']);
    const lesen = seite.getByRole('button', { name: 'Vorlesen in Leichter Sprache', exact: true });
    await lesen.click();
    const beenden = seite.locator('.text-kopf').getByRole('button', { name: 'Vorlesen beenden', exact: true });
    await beenden.waitFor();
    assert.deepEqual(await kopfKnoepfe('text'), ['Vorlesen', 'Vorlesen beenden']);
    assert.equal(await seite.locator('.kopf-l').getByRole('button', { name: 'Vorlesen beenden', exact: true }).count(), 1, '„Vorlesen beenden“ neben „Leichte Sprache“');
    assert.ok(await seite.locator('.kopf-l .kopf-schild').isVisible(), 'Die Überschrift bleibt sichtbar');
    assert.ok(await seite.locator('.text-kopf #vorlese-leiste').isVisible(), 'Die Zeile für die Stimme steht im Kopf über dem Text');
    assert.ok(await beenden.evaluate((k) => document.activeElement === k), 'Der Fokus bleibt auf dem gedrückten Knopf');
    await beenden.click();
    await lesen.waitFor();
    assert.deepEqual(await kopfKnoepfe('name'), ['Original vorlesen', 'Vorlesen in Leichter Sprache']);
    assert.equal(await seite.locator('#vorlese-leiste').count(), 0);
    assert.ok(await lesen.evaluate((k) => document.activeElement === k), 'Nach dem Beenden bleibt der Fokus auf dem Knopf');
    // Das Original vorlesen: Der gedrückte Knopf heißt „Vorlesen beenden“ und behält den Fokus.
    await seite.getByRole('button', { name: 'Original vorlesen', exact: true }).click();
    await beenden.waitFor();
    assert.deepEqual(await kopfKnoepfe('text'), ['Vorlesen beenden', 'Vorlesen']);
    assert.equal(await seite.locator('.kopf-o').getByRole('button', { name: 'Vorlesen beenden', exact: true }).count(), 1, '„Vorlesen beenden“ neben „Original“');
    assert.ok(await beenden.evaluate((k) => document.activeElement === k));
    await seite.keyboard.press('Escape');
    await lesen.waitFor();
    bestanden('Lese-Ansicht: „Vorlesen beenden“ steht neben der Überschrift der Spalte, die vorgelesen wird');

    // Mitlaufende Leisten: Mitten im Text bleiben oben die Leiste mit der Ansicht und darunter der Kopf mit „Vorlesen“ stehen.
    // „Zurück zur Bibliothek“ und „Nach oben“ bleiben zu sehen: breit unten in der Seiten-Leiste, sonst unten im Fenster.
    // Ein Wechsel der Ansicht behält die Stelle im Text. Großer Bildschirm und Laptop mit 125 % Anzeige (ohne Seiten-Leiste).
    for (const [breite, hoehe] of [[1280, 900], [1093, 550]]) {
      await seite.setViewportSize({ width: breite, height: hoehe });
      await oeffne('#/werk/goethe-erlkoenig');
      await seite.evaluate(() => window.scrollTo({ top: document.querySelector('#ab-a04').getBoundingClientRect().top + scrollY - 150, behavior: 'instant' }));
      await seite.waitForSelector('.lese-leiste.klebt');
      const lage = () => seite.evaluate(() => {
        const r = (s) => document.querySelector(s).getBoundingClientRect();
        const kante = r('.text-kopf').bottom;
        const gruppe = [...document.querySelectorAll('.paar .leicht.gruppe, .ansicht-original .paar .original.gruppe')].find((g) => g.offsetParent && g.getBoundingClientRect().bottom > kante + 1);
        return { leiste: r('.lese-leiste'), kopf: r('.text-kopf'), schwebe: r('#schwebe'), main: r('main'), y: scrollY,
          stelle: gruppe && `${gruppe.closest('.paar').id}/${[...gruppe.parentNode.querySelectorAll(':scope > .gruppe.' + (gruppe.classList.contains('leicht') ? 'leicht' : 'original'))].indexOf(gruppe)}` };
      });
      const a = await lage();
      assert.ok(Math.abs(a.leiste.top) <= 1 && a.leiste.height < hoehe * 0.35, 'Leiste oben: ' + JSON.stringify(a.leiste));
      assert.ok(Math.abs(a.kopf.top - a.leiste.bottom) <= 2, 'Kopf direkt unter der Leiste');
      assert.ok(a.leiste.bottom + a.kopf.height + (breite < 1152 ? a.schwebe.height : 0) <= hoehe * 0.5, 'Die Leisten bedecken höchstens die Hälfte');
      assert.ok(a.schwebe.top >= 0 && a.schwebe.bottom <= hoehe + 1, '„Zurück“ und „Nach oben“ im Fenster: ' + JSON.stringify(a.schwebe));
      if (breite >= 1152) assert.ok(a.schwebe.right <= a.main.left + 1, 'Breit: in der Seiten-Leiste, nicht über dem Text');
      assert.ok(await seite.locator('#schwebe').getByRole('link', { name: 'Zurück zur Bibliothek' }).isVisible());
      for (const [name, klasse] of [['Nur Leichte Sprache, groß', 'leicht'], ['Neben-einander', 'nebeneinander'], ['Nur Original-Sprache', 'original'], ['Neben-einander', 'nebeneinander']]) {
        await seite.getByRole('button', { name, exact: true }).click();
        await seite.waitForSelector('#paare.ansicht-' + klasse);
        const b = await lage();
        assert.equal(b.stelle, a.stelle, `${name}: dieselbe Stelle oben (${breite} × ${hoehe})`);
        assert.ok(Math.abs(b.leiste.top) <= 1, `${name}: Die Leiste bleibt oben`);
      }
      // Mit der Tab-Taste zu einem Knopf im Text: Er steht danach nicht unter den Leisten.
      const knopf = seite.locator('#ab-a05 .aktionen button').first();
      await seite.evaluate(() => { const k = document.querySelector('#ab-a05 .aktionen button'); window.scrollBy({ top: k.getBoundingClientRect().top - 60, behavior: 'instant' }); });
      await knopf.focus();
      const fokus = await knopf.boundingBox(), kopf = await lage();
      assert.ok(fokus.y >= kopf.kopf.bottom - 1 && fokus.y + fokus.height <= (breite < 1152 ? kopf.schwebe.top : hoehe) + 1, 'Fokus nicht verdeckt: ' + JSON.stringify(fokus));
      await seite.getByRole('button', { name: 'Nach oben', exact: true }).click();
      await seite.waitForFunction(() => scrollY === 0);
      assert.ok(await seite.locator('.lese-leiste:not(.klebt)').isVisible(), 'Oben: Die Leiste steht wieder an ihrem Platz');
    }
    // Sehr große Schrift im kleinen Fenster: Die Leiste läuft nicht mit, sie würde zu viel Text verdecken.
    schrift = 300;
    await seite.setViewportSize({ width: 800, height: 600 });
    await oeffne('#/werk/goethe-erlkoenig');
    await seite.evaluate(() => window.scrollTo({ top: 3000, behavior: 'instant' }));
    assert.ok(await seite.locator('.lese-leiste.steht').count() === 1 && (await seite.locator('.lese-leiste').boundingBox()).y < 0);
    assert.equal(await seite.locator('#schwebe').evaluate((e) => getComputedStyle(e).position), 'static');
    schrift = 100;
    await seite.setViewportSize({ width: 1280, height: 900 });
    bestanden('Lese-Ansicht: Leisten laufen mit, Wechsel der Ansicht behält die Stelle, „Zurück“ und „Nach oben“ immer da');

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

    // Seite verlassen, während die Übersetzung läuft: Die Übersetzung läuft weiter (seit „Übersetzung im Hintergrund“).
    // Sie wird nicht abgebrochen. Im Menü steht ein Hinweis mit Link zurück zu „Mein Text“.
    const abbrueche = [];
    await seite.route('**/api/uebersetzen_stand', (route) => route.fulfill({ json: { zustand: 'laeuft', fertig: 0, gesamt: 3, modell: 'test', stuecke: [] } }));
    await seite.route('**/api/uebersetzen_abbrechen', (route) => { abbrueche.push(JSON.parse(route.request().postData())); route.fulfill({ json: { ok: true } }); });
    await oeffne('#/eigen');
    await seite.locator('#s-text').fill('Ein langer Text.');
    await seite.locator('#s-start').click();
    await seite.locator('.kasten.lauf').waitFor();
    await seite.evaluate(() => { location.hash = '#/hilfe'; });
    await seite.waitForFunction(() => document.querySelector('main h1')?.textContent === 'Hilfe');
    await seite.waitForTimeout(1200);
    assert.deepEqual(abbrueche, []);
    assert.ok(await seite.locator('#lauf-hinweis').isVisible(), 'Hinweis im Menü: Die App übersetzt');
    assert.equal(await seite.locator('#lauf-hinweis a').getAttribute('href'), '#/eigen');
    bestanden('Mein Text: Seite verlassen lässt die Übersetzung weiterlaufen, mit Hinweis im Menü');
    await seite.unroute('**/api/uebersetzen_abbrechen');
    await seite.unroute('**/api/uebersetzen_stand');
    await seite.route('**/api/uebersetzen_stand', (route) => route.fulfill({ json: {
      zustand: 'fertig', fertig: 1, gesamt: 1, modell: 'test', stuecke: [{ original: 'Original.', leicht: LEICHT }],
    } }));

    // Kaputte Adresse: Die App bleibt bedienbar und zeigt eine Seite, kein Fehler im Browser.
    await seite.evaluate(() => { location.hash = '#/%E0%A4%A'; });
    await seite.waitForFunction(() => document.querySelector('main h1')?.textContent === 'Bibliothek');
    bestanden('Kaputte Adresse: Die App zeigt die Bibliothek statt eines Fehlers');

    // Laptop mit 1366 × 768 (Fenster etwa 700 hoch): Knöpfe und Speicher-Feld verdeckten das Ergebnis fast ganz.
    // Das Ergebnis braucht immer Platz zum Lesen, auch wenn die Seite dafür scrollt.
    await seite.setViewportSize({ width: 1366, height: 700 });
    await oeffne('#/eigen');
    await seite.locator('#s-text').fill('Original.');
    await seite.locator('#s-start').click();
    await seite.locator('.ergebnis-text').waitFor();
    const platz = await seite.evaluate(() => {
      const inhalt = document.querySelector('.flaeche-ergebnis .flaeche-inhalt').getBoundingClientRect();
      const fuss = document.querySelector('.flaeche-ergebnis .flaeche-fuss').getBoundingClientRect();
      return { hoehe: inhalt.height, ueberlappt: inhalt.bottom > fuss.top + 1, em: parseFloat(getComputedStyle(document.documentElement).fontSize) };
    });
    assert.ok(platz.hoehe >= 17 * platz.em, JSON.stringify(platz));
    assert.equal(platz.ueberlappt, false);
    await seite.setViewportSize({ width: 1280, height: 900 });
    bestanden('Text vereinfachen: Auf einem Laptop bleibt Platz für das Ergebnis');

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
