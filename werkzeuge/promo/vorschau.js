// Vorschau-Bild der Verkaufsseite für WhatsApp, Facebook und Co. (docs/seite/bilder/vorschau.jpg, 1200 × 630).
// Links der Werbe-Text, rechts ein Beispiel-Fenster wie die Lese-Ansicht der App (Erlkönig beim Vorlesen).
// Es braucht keinen App-Server: Das Bild entsteht aus docs/seite/index.html mit dem Stil der Seite.
// Das Beispiel-Fenster steht nicht mehr auf der Seite, darum steht es hier. Sein Stil (.bsp-…) ist in docs/seite/stil.css.
// Aufruf: node werkzeuge/promo/vorschau.js
const { chromium } = require('playwright');
const path = require('path');

const SEITE = path.join(__dirname, '..', '..', 'docs', 'seite');

const FENSTER = `
  <div class="bsp-fenster">
  <p class="bsp-kopf" id="bsp-titel"><span class="bsp-marke">Beispiel</span> <span><strong>Erlkönig</strong><br><span class="bsp-autor">Johann Wolfgang von Goethe, 1782 · Ballade</span></span></p>
  <div class="bsp-spalten" aria-hidden="true"><p><span class="name">Original</span><span class="k">Vorlesen</span></p><p class="l"><span class="name">Leichte Sprache</span><span class="k voll">Vorlesen beenden</span></p></div>
  <div class="bsp-strophe">
  <p class="bsp-titel">Strophe 1</p>
  <div class="bsp-zeile"><div class="o" lang="de"><span class="unsichtbar">Original: </span>Wer reitet so spät durch Nacht und Wind?</div><div class="l"><span class="unsichtbar">Leichte Sprache: </span><span class="spricht">Es ist spät in der Nacht.</span><br>Es ist windig.</div></div>
  <div class="bsp-zeile getoent"><div class="o" lang="de"><span class="unsichtbar">Original: </span>Es ist der Vater mit seinem Kind;</div><div class="l"><span class="unsichtbar">Leichte Sprache: </span>Ein Vater reitet auf einem Pferd.</div></div>
  <div class="bsp-zeile"><div class="o" lang="de"><span class="unsichtbar">Original: </span>Er hat den Knaben wohl in dem Arm,<br>Er faßt ihn sicher, er hält ihn warm.</div><div class="l"><span class="unsichtbar">Leichte Sprache: </span>Der Vater hat seinen Sohn im Arm.<br>Der Vater hält den Sohn fest.<br>So ist der Sohn sicher und warm.</div></div>
  </div>
  </div>`;

(async () => {
  const browser = await chromium.launch();
  const s = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1, colorScheme: 'light' });
  await s.route(/^https?:/, r => r.abort());
  await s.goto('file://' + path.join(SEITE, 'index.html'));
  await s.evaluate((fensterHtml) => {
    const vorlage = document.createElement('template');
    vorlage.innerHTML = fensterHtml.trim();
    const fenster = vorlage.content.firstElementChild;
    const marke = document.querySelector('header.top strong').cloneNode(true);
    const punkte = document.querySelector('.held .punkte').cloneNode(true); // dieselben Punkte wie oben auf der Seite
    document.body.replaceChildren();
    const css = document.createElement('style');
    css.textContent = `
      body { margin: 0; width: 1200px; height: 630px; overflow: hidden; background: var(--bg); }
      .og { display: grid; grid-template-columns: 520px 1fr; gap: 48px; height: 630px; box-sizing: border-box; padding: 56px 0 0 64px; }
      .og-text { display: flex; flex-direction: column; padding-bottom: 56px; }
      .og h1 { font-size: 3.4rem; line-height: 1.1; margin: .25em 0 .3em; }
      .og .lead { font-size: 1.45rem; margin: 0 0 22px; text-wrap: balance; }
      .og .punkte { margin: 0; }
      .og .punkte li { font-size: 1.15rem; padding: 6px 16px; }
      .og-fuss { margin-top: auto; display: flex; align-items: baseline; gap: 18px; font-size: 1.2rem; font-weight: 700; color: var(--leise); }
      .og-fuss strong { font-size: 1.7rem; color: var(--text); }
      .og-fuss .klassik { display: block; font-size: 1.05rem; line-height: 1.2; color: var(--akzent); letter-spacing: .02em; margin-top: 8px; }
      .og-fuss .d { border-bottom: 5px solid; border-image: linear-gradient(90deg, #000 33.3%, #d00 33.3% 66.6%, #ffce00 66.6%) 1; padding-bottom: 1px; }
      .og-bild { overflow: hidden; padding-top: 8px; }
      .og-bild .bsp-fenster { width: 600px; }`;
    document.head.append(css);
    const og = document.createElement('div');
    og.className = 'og';
    og.innerHTML = `<div class="og-text">
        <p class="unter">Deutsch für Alle – leicht &amp; einfach</p>
        <h1>Schwere Texte werden leicht.</h1>
        <p class="lead">Die App macht Vorschläge in Leichter Sprache und liest vor.</p>
        <ul class="punkte"></ul>
        <p class="og-fuss"><span class="marke"></span><span>Für Windows · kostenlos testen</span></p>
      </div><div class="og-bild"></div>`;
    og.querySelector('.marke').replaceWith(marke);
    og.querySelector('.punkte').replaceWith(punkte);
    og.querySelector('.og-bild').append(fenster);
    document.body.append(og);
  }, FENSTER);
  await s.evaluate(() => document.fonts.ready);
  await s.screenshot({ path: path.join(SEITE, 'bilder', 'vorschau.jpg'), type: 'jpeg', quality: 86 });
  console.log('docs/seite/bilder/vorschau.jpg');
  await browser.close();
})();
