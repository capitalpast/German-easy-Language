// Oberfläche der App. Kein Framework, kein Build-Schritt.
// Alle Texte kommen aus sprachen/<sprache>.json. Alle Daten kommen über api(name, argumente) aus dem Rust-Kern.

// ---------- Verbindung zum Kern ----------
const TAURI = window.__TAURI__?.core;
async function api(name, args = {}) {
  if (TAURI) return TAURI.invoke('aufruf', { name, args });
  const a = await fetch('/api/' + name, { method: 'POST', body: JSON.stringify(args) });
  const d = await a.json();
  if (!a.ok) throw new Error(d.fehler || 'Fehler');
  return d;
}

// ---------- Texte der Oberfläche ----------
let TEXTE = {};
function t(schluessel, werte = {}) {
  let s = TEXTE[schluessel] ?? schluessel;
  for (const [k, v] of Object.entries(werte)) s = s.replaceAll(`{${k}}`, v);
  return s;
}

// ---------- kleine Helfer für HTML ----------
function h(tag, attrs = {}, ...kinder) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v === false || v == null) continue;
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else if (k === 'class') e.className = v;
    else if (k === 'value') e.value = v;
    else if (k === 'checked' || k === 'disabled' || k === 'open' || k === 'hidden') e[k] = !!v;
    else e.setAttribute(k, v === true ? '' : v);
  }
  for (const k of kinder.flat(Infinity)) if (k != null && k !== false) e.append(k.nodeType ? k : document.createTextNode(k));
  return e;
}
// replaceChildren soll wie h() leere Einträge (null, false) und verschachtelte Listen vertragen.
const ersetzeRoh = Element.prototype.replaceChildren;
Element.prototype.replaceChildren = function (...kinder) { return ersetzeRoh.apply(this, kinder.flat(Infinity).filter((k) => k != null && k !== false)); };
const $ = (s, w = document) => w.querySelector(s);

// ---------- Symbole (einfache Linien-Bilder, 24 × 24) ----------
const SYMBOLE = {
  buch: 'M4 5.5A2.5 2.5 0 0 1 6.5 3H20v15H6.5A2.5 2.5 0 0 0 4 20.5zM4 20.5A2.5 2.5 0 0 0 6.5 23H20v-5M8 7h8M8 11h6',
  amt: 'M6 2h9l5 5v15H6zM15 2v5h5M9 8h3M9 12h8M9 16h8',
  geschichte: 'M12 6C10 4.5 7 4 3 4v15c4 0 7 .5 9 2 2-1.5 5-2 9-2V4c-4 0-7 .5-9 2zM12 6v15',
  schloss: 'M6 11h12v10H6zM8.5 11V7.5a3.5 3.5 0 0 1 7 0V11M12 15v2',
  stift: 'M4 20h4L19 9a2.8 2.8 0 0 0-4-4L4 16zM13.5 6.5l4 4',
  zahnrad: 'M12 15.2a3.2 3.2 0 1 0 0-6.4 3.2 3.2 0 0 0 0 6.4zM19.4 13.5l1.6 1.2-2 3.4-1.9-.7a7 7 0 0 1-2 1.2l-.3 2h-3.9l-.3-2a7 7 0 0 1-2-1.2l-1.9.7-2-3.4 1.6-1.2a7 7 0 0 1 0-3l-1.6-1.2 2-3.4 1.9.7a7 7 0 0 1 2-1.2l.3-2h3.9l.3 2a7 7 0 0 1 2 1.2l1.9-.7 2 3.4-1.6 1.2a7 7 0 0 1 0 3z',
  hilfe: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20zM9.2 9a3 3 0 0 1 5.8 1c0 2-3 2.5-3 4.5M12 17.5v.01',
  lupe: 'M10.5 18a7.5 7.5 0 1 0 0-15 7.5 7.5 0 0 0 0 15zM16 16l5 5',
  feder: 'M20 4C12 4 6 9 5 19M5 19l-1 2M20 4c0 6-4 11-10 11H7M20 4c-2 3-5 5-9 6',
  maske: 'M4 4h9v6a4.5 4.5 0 0 1-9 0zM7 8h.01M10 8h.01M7 12c1 1 2 1 3 0M13 8h7v6a4.5 4.5 0 0 1-7.6 3.3M15.5 12h.01M18 12h.01',
  alle: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
  pfeil_links: 'M19 12H5M11 6l-6 6 6 6',
  pfeil_rechts: 'M5 12h14M13 6l6 6-6 6',
  wort: 'M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2zM8 9h8M8 13h5',
  person: 'M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8',
  werkzeug: 'M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.8-3.8a6 6 0 0 1-7.9 7.9l-6.9 6.9a2.1 2.1 0 0 1-3-3l6.9-6.9a6 6 0 0 1 7.9-7.9z',
  hand: 'M18 11V6a2 2 0 0 0-4 0M14 10V4a2 2 0 0 0-4 0v2M10 10.5V6a2 2 0 0 0-4 0v8M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.9-6-2.4l-3.6-3.6a2 2 0 0 1 2.8-2.8L7 15',
  zauber: 'M15 4V2M15 16v-2M8 9h2M20 9h2M17.8 11.8l1.2 1.2M17.8 6.2L19 5M3 21l9-9M12.2 6.2L11 5',
  wasser: 'M12 22a7 7 0 0 0 7-7c0-2-1-3.9-3-5.5S12.5 5 12 2.5C11.5 5 10 7.4 8 9s-3 3.5-3 5.5a7 7 0 0 0 7 7z',
  waage: 'M12 3v18M7 21h10M3 7h18M6 7l-3 7a3 3 0 0 0 6 0zM18 7l-3 7a3 3 0 0 0 6 0z',
  gott: 'M12 2v4M12 18v4M4.9 4.9l2.8 2.8M16.3 16.3l2.8 2.8M2 12h4M18 12h4M4.9 19.1l2.8-2.8M16.3 7.7l2.8-2.8M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8',
  wetter: 'M17.5 19H9a7 7 0 1 1 6.7-9h1.8a4.5 4.5 0 1 1 0 9z',
  schild: 'M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z',
  ort: 'M20 10c0 6-8 12-8 12s-8-6-8-12a8 8 0 0 1 16 0zM12 13a3 3 0 1 0 0-6 3 3 0 0 0 0 6',
  kleid: 'M20.4 6.6L16 4a4 4 0 0 1-8 0L3.6 6.6a2 2 0 0 0-1.3 2.3l.6 2.6c.2.6.7 1 1.4 1H6v8a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2v-8h1.7c.7 0 1.2-.4 1.4-1l.6-2.6a2 2 0 0 0-1.3-2.3z',
  glocke: 'M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.9 1.9 0 0 0 3.4 0',
  geist: 'M9 10h.01M15 10h.01M12 2a8 8 0 0 0-8 8v12l3-3 2.5 2.5L12 19l2.5 2.5L17 19l3 3V10a8 8 0 0 0-8-8z',
  weg: 'M6 19a3 3 0 1 0 0-6 3 3 0 0 0 0 6M18 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6M9 16h5.5a3.5 3.5 0 0 0 0-7H9.5a3.5 3.5 0 0 1 0-7H15',
  verbot: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20M4.9 4.9l14.2 14.2',
  telefon: 'M22 16.9v3a2 2 0 0 1-2.2 2 19.8 19.8 0 0 1-8.6-3.1 19.5 19.5 0 0 1-6-6A19.8 19.8 0 0 1 2.1 4.2 2 2 0 0 1 4.1 2h3a2 2 0 0 1 2 1.7c.1 1 .4 1.9.7 2.8a2 2 0 0 1-.5 2.1L8 9.9a16 16 0 0 0 6 6l1.3-1.3a2 2 0 0 1 2.1-.4c.9.3 1.8.6 2.8.7a2 2 0 0 1 1.7 2z',
  tanz: 'M9 18V5l12-2v13M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6M18 19a3 3 0 1 0 0-6 3 3 0 0 0 0 6',
  licht: 'M9 18h6M10 22h4M15.1 14c.2-1 .7-1.7 1.4-2.5A5 5 0 0 0 18 8 6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5',
  feuer: 'M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.4-.5-2-1-3-1.1-2.1-.2-4 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.2.4-2.3 1-3.3.4 1.6 1.3 2.8 2.5 2.8',
  engel: 'M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21l1.2-6.8-5-4.9 6.9-1z',
  pfeil_oben: 'M12 20V8M6 14l6-6 6 6M5 4h14',
  pfeil_unten: 'M12 4v12M6 10l6 6 6-6M5 20h14',
  wlan_aus: 'M2 2l20 20M8.5 16.5a5 5 0 0 1 7 0M5 13a10 10 0 0 1 5.2-2.8M19 13a10 10 0 0 0-2-1.5M12 20h.01',
  lautsprecher: 'M4 9h4l5-4v14l-5-4H4zM16.5 8.5a5 5 0 0 1 0 7M19 6a8.5 8.5 0 0 1 0 12',
  kopieren: 'M9 9h11v11H9zM5 15H4V4h11v1',
  ordner: 'M3 6.5A1.5 1.5 0 0 1 4.5 5H9l2 2.5h8.5A1.5 1.5 0 0 1 21 9v9.5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5z',
  haus: 'M3 11l9-7 9 7M5 9.5V20h5v-6h4v6h5V9.5',
  herz: 'M12 20s-8-4.8-8-10.5A4.5 4.5 0 0 1 12 7a4.5 4.5 0 0 1 8 2.5C20 15.2 12 20 12 20z',
  haken: 'M5 12.5l4.5 4.5L19 7.5',
  hinweis: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20zM12 7v6.5M12 16.8v.01',
};
function icon(name, klasse = '') {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', '0 0 24 24'); svg.setAttribute('class', 'icon' + (klasse ? ' ' + klasse : '')); svg.setAttribute('aria-hidden', 'true'); svg.setAttribute('focusable', 'false');
  const p = document.createElementNS(ns, 'path'); p.setAttribute('d', SYMBOLE[name]); svg.append(p);
  return svg;
}
// Arten von Texten für die Kacheln in der Bibliothek. Es sind die gleichen Arten wie auf der Start-Seite.
// Jede Gattung gehört zu einer Art. Unbekannte Gattungen kommen zu „Geschichte“.
const ARTEN = [['alle', 'alle', null],
  ['alltag', 'amt', ['Brief', 'Tagebuch', 'Sachtext', 'Bericht', 'Essay', 'Rede', 'Amt', 'Gesetz']],
  ['geschichte', 'geschichte', ['Erzählung', 'Novelle', 'Märchen', 'Fabel', 'Sage', 'Roman', 'Drama', 'Tragödie', 'Komödie', 'Schauspiel']],
  ['gedicht', 'feder', ['Gedicht', 'Ode', 'Hymne', 'Lied', 'Ballade']]];
const artVon = (gattung) => (ARTEN.find(([, , g]) => g?.includes(gattung)) || ARTEN[3])[0];
const symbolVon = (gattung) => ARTEN.find(([k]) => k === artVon(gattung))[1];
const main = () => $('#inhalt');
function ansage(text) { const a = $('#ansage'); a.textContent = ''; setTimeout(() => (a.textContent = text), 50); }
function fehlerKasten(e) { return h('div', { class: 'kasten fehler', role: 'alert' }, h('p', { class: 'fehler-text' }, t('allg.fehler')), h('p', {}, String(e.message || e))); }
async function versuche(ziel, fn) { try { return await fn(); } catch (e) { ziel.append(fehlerKasten(e)); ansage(t('allg.fehler') + ' ' + (e.message || e)); } }
async function kopiereText(text, ziel) {
  return versuche(ziel, async () => {
    try {
      if (!navigator.clipboard?.writeText) throw new Error();
      await navigator.clipboard.writeText(trennung(text, EIN.trennung).replaceAll('**', ''));
    } catch { throw new Error(t('eigen.kopieren.fehler')); }
    ansage(t('eigen.kopiert'));
  });
}

// ---------- Zustand ----------
let EIN = {};          // Einstellungen
let START = {};        // Antwort von „start“
let entwurf = null;    // eigener Text, der gerade bearbeitet wird

// Wort-Trennung: Die Texte speichern den Medio-Punkt. Die Anzeige richtet sich nach der Einstellung.
export function trennung(text, art) {
  if (art === 'mediopunkt') return text;
  return text.replace(/([\p{L}]+(?:·[\p{L}]+)+)/gu, (wort) => {
    const teile = wort.split('·');
    const nomen = /^\p{Lu}/u.test(teile[0]);
    return nomen ? teile.map((x, i) => (i ? x[0].toUpperCase() + x.slice(1) : x)).join('-') : teile.join('');
  });
}
// Text mit **fett** und Trennzeichen als HTML-Knoten.
function zeige(text) {
  const teile = trennung(text, EIN.trennung).split('**');
  return teile.map((x, i) => (i % 2 ? h('strong', {}, x) : x));
}
function saetze(text, klasse = 'satz') {
  return text.split('\n').map((z) => (z.trim() ? h('span', { class: klasse }, zeige(z)) : h('span', { class: 'leerzeile' })));
}
function absaetze(text) { return text.split(/\n\s*\n/).map((a) => h('p', {}, saetze(a.trim()))); }

function einstellungenAnwenden() {
  const r = document.documentElement;
  r.style.fontSize = (1.125 * (EIN.schrift || 100)) + '%';
  r.style.setProperty('--zeile', EIN.zeilenabstand || 1.5);
  r.dataset.kontrast = EIN.kontrast || 'hell';
}
async function einstellen(werte) {
  EIN = await api('einstellungen_speichern', { werte });
  einstellungenAnwenden();
}

// Zuletzt benutzte Texte (für die Start-Seite). Sie stehen in den Einstellungen, also nur auf diesem Computer.
function merkeZuletzt(eintrag) {
  const liste = (EIN.zuletzt || []).filter((x) => !(x.art === eintrag.art && String(x.id) === String(eintrag.id)));
  EIN.zuletzt = [eintrag, ...liste].slice(0, 6);
  api('einstellungen_speichern', { werte: { zuletzt: EIN.zuletzt } }).catch(() => {});
}

function schild(status) {
  return h('span', { class: 'schild ' + status }, t('status.' + status));
}
function statusKasten(status) {
  return h('div', { class: 'kasten ' + (status === 'maschinell' ? 'warnung' : status === 'bearbeitet' ? '' : 'gut') },
    h('p', {}, h('strong', {}, t('status.uebertragung')), ' ', schild(status)), h('p', {}, t('status.' + status + '.lang')));
}

// ---------- Vorlesen ----------
// Vorlese-Art: Tempo und Pausen (in ms) nach einer Zeile und am Ende eines Abschnitts oder einer Strophe.
const VORLESEART = { sachlich: { tempo: 1, pause: 150, ende: 400 }, erzaehlend: { tempo: 0.9, pause: 500, ende: 1000 }, dichterisch: { tempo: 0.85, pause: 700, ende: 1600 } };
function abschnittsEnde(e) {
  if (/^H\d$/.test(e.tagName)) return true;
  let n = e.nextElementSibling;
  return !n || n.classList.contains('leerzeile');
}
const vorlesen = {
  laeuft: false, lauf: 0, audio: null, beiEnde: null,
  stimme() { return window.speechSynthesis?.getVoices().find((v) => v.lang.toLowerCase().startsWith('de')) || null; },
  // Die gewählte Piper-Stimme, wenn sie auf diesem Computer ist.
  piper() {
    const d = START.stimmen;
    return EIN.stimme && d?.programm && d.stimmen.some((x) => x.id === EIN.stimme && x.vorhanden) ? EIN.stimme : null;
  },
  verfuegbar() { return !!this.piper() || !!this.stimme() || START.vorlesen; },
  art() { return VORLESEART[EIN.vorleseart] || VORLESEART.sachlich; },
  tempo() { return (EIN.tempo || 1) * this.art().tempo; },
  klar(text) { return trennung(text, 'bindestrich').replaceAll('**', ''); },
  // Holt die Aufnahme von Piper. Gibt eine Adresse für das Audio-Element zurück.
  async aufnahme(text) {
    const d = await api('piper_sprich', { text: this.klar(text), stimme: this.piper(), tempo: this.tempo() });
    const bytes = Uint8Array.from(atob(d.wav), (c) => c.charCodeAt(0));
    return URL.createObjectURL(new Blob([bytes], { type: 'audio/wav' }));
  },
  abspielen(url) {
    return new Promise((ok) => {
      const a = new Audio(url);
      this.audio = a;
      const fertig = (wert) => { if (this.audio === a) this.audio = null; this.beiEnde = null; URL.revokeObjectURL(url); ok(wert); };
      this.beiEnde = () => fertig(false);
      a.onended = () => fertig(true); a.onerror = () => fertig(false);
      a.play().catch(() => fertig(false));
    });
  },
  async sprich(text, vorab) {
    if (this.piper()) return this.abspielen(await (vorab || this.aufnahme(text)));
    const klar = this.klar(text);
    const s = this.stimme();
    if (s) {
      return new Promise((ok) => {
        const u = new SpeechSynthesisUtterance(klar);
        u.voice = s; u.lang = s.lang; u.rate = this.tempo();
        u.onend = () => ok(true); u.onerror = () => ok(false);
        speechSynthesis.speak(u);
      });
    }
    return (await api('sprich', { text: klar, tempo: this.tempo() })).fertig;
  },
  warte(ms, lauf) { return new Promise((ok) => setTimeout(() => ok(lauf === this.lauf), ms)); },
  // Liest die Elemente nacheinander vor und hebt das gerade gesprochene Element hervor.
  // Mit Piper wird der nächste Satz schon vorbereitet, während der aktuelle läuft.
  async liste(elemente, knopf) {
    this.stopp();
    const lauf = ++this.lauf;
    this.laeuft = true; this.knopf = knopf;
    vorleseLeiste(true, knopf);
    if (knopf) { knopf.setAttribute('aria-pressed', 'true'); knopf.textContent = t('werk.stopp'); }
    const text = (e) => e.dataset.sprich || e.textContent;
    const art = this.art();
    const bereite = (e) => { if (!this.piper() || !e) return null; const p = this.aufnahme(text(e)); p.catch(() => {}); p.stimme = this.piper(); return p; };
    let vorab = bereite(elemente[0]);
    for (let i = 0; i < elemente.length; i++) {
      const e = elemente[i];
      if (lauf !== this.lauf) return;
      e.classList.add('spricht');
      e.scrollIntoView({ block: 'center', behavior: 'smooth' });
      // Wurde die Stimme gerade gewechselt? Dann gilt die vorbereitete Aufnahme nicht.
      const jetzt = vorab && vorab.stimme === this.piper() ? vorab : null;
      vorab = bereite(elemente[i + 1]);
      let ok = false;
      try { ok = await this.sprich(text(e), jetzt); } catch (f) { ok = false; if (lauf === this.lauf) ansage(t('allg.fehler') + ' ' + (f.message || f)); }
      e.classList.remove('spricht');
      if (!ok) break;
      if (i < elemente.length - 1 && !(await this.warte(abschnittsEnde(e) ? art.ende : art.pause, lauf))) return;
    }
    if (lauf === this.lauf) this.ende();
  },
  ende() {
    this.laeuft = false;
    vorleseLeiste(false);
    if (this.knopf) { this.knopf.setAttribute('aria-pressed', 'false'); this.knopf.textContent = this.knopf.dataset.text; }
    document.querySelectorAll('.spricht').forEach((e) => e.classList.remove('spricht'));
  },
  stopp() {
    if (!this.laeuft) return;
    this.lauf++;
    if (this.audio) { this.audio.pause(); this.beiEnde?.(); }
    window.speechSynthesis?.cancel();
    if (!this.stimme()) api('sprich_stopp').catch(() => {});
    this.ende();
  },
};
// Während des Vorlesens: eine Zeile direkt unter dem Knopf „Vorlesen“. Sie sagt, welche Stimme liest,
// und man kann eine andere Stimme wählen. Die neue Stimme gilt ab dem nächsten Satz. Das Vorlesen läuft dabei weiter.
// Der Fokus bleibt, wo er ist. So stört die Zeile Bildschirm-Leser nicht.
function vorleseLeiste(an, knopf) {
  $('#vorlese-leiste')?.remove();
  if (!an) return;
  const d = START.stimmen || {};
  const da = d.programm ? (d.stimmen || []).filter((x) => x.vorhanden) : [];
  const fehlen = d.programm && (d.stimmen || []).some((x) => !x.vorhanden);
  const gewaehlt = vorlesen.piper() || '';
  const name = (id) => { const s = id && da.find((x) => x.id === id); return s ? t('vorlesen.leiste.stimme', { name: s.name, art: t('vorlesen.leiste.' + s.art) }) : t('vorlesen.leiste.computer'); };
  const wahl = (id, text) => h('label', { class: 'stimme-chip' },
    h('input', { type: 'radio', name: 'leiste-stimme', value: id, checked: gewaehlt === id, onchange: async () => { await einstellen({ stimme: id }); ansage(name(id)); } }),
    h('span', {}, text));
  const zeile = h('fieldset', { id: 'vorlese-leiste', class: 'vorlese-zeile' },
    h('legend', {}, icon('lautsprecher'), t('vorlesen.leiste.waehlen')),
    h('div', { class: 'stimmen-chips' }, wahl('', t('ein.stimme.system')),
      da.map((x) => wahl(x.id, `${x.name} (${t('vorlesen.leiste.' + x.art)})`))),
    fehlen || !da.length ? h('a', { class: 'mehr-stimmen', href: '#/einstellungen/vorlesen', onclick: () => vorlesen.stopp() }, t('vorlesen.leiste.mehr.link')) : null);
  // Gleich nach der Zeile mit dem Knopf. Ohne Knopf (z. B. Probe in den Einstellungen): keine Zeile.
  const ort = knopf?.closest('.vorlese-steuerung, .reihe');
  if (ort) ort.after(zeile);
}

function vorleseKnopf(text, holeElemente, klasse = '') {
  const k = h('button', { type: 'button', class: klasse, 'aria-pressed': 'false', 'data-text': text, disabled: !vorlesen.verfuegbar(),
    onclick: () => (vorlesen.laeuft && vorlesen.knopf === k ? vorlesen.stopp() : vorlesen.liste(holeElemente(), k)) }, text);
  return k;
}
// Zwei Knöpfe: „Vorlesen in Leichter Sprache“ und „Original vorlesen“.
// `holePaare()` gibt [[Original-Sätze, Sätze in Leichter Sprache], …] zurück.
// `holeOriginal()`: welche Original-Sätze vorgelesen werden. Ohne Angabe: alle aus `holePaare()`. `null`: kein Knopf für das Original.
function vorleseSteuerung(holePaare, klasse = '', holeOriginal = () => holePaare().flatMap(([o]) => o)) {
  const leicht = vorleseKnopf(t('werk.vorlesen.leicht'), () => holePaare().flatMap(([, l]) => l), klasse);
  return h('div', { class: 'reihe vorlese-steuerung' }, leicht,
    holeOriginal ? vorleseKnopf(t('werk.vorlesen.original'), holeOriginal) : null);
}
// Nach einem Wechsel der Stimme: Knöpfe zum Vorlesen frei geben oder sperren.
function vorleseKnoepfePruefen() { document.querySelectorAll('button[aria-pressed][data-text]').forEach((k) => { k.disabled = !vorlesen.verfuegbar(); }); }
document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && vorlesen.laeuft) vorlesen.stopp(); });

// ---------- Dialoge ----------
function dialog(titel, inhalt, knoepfe) {
  return new Promise((ok) => {
    const d = $('#dialog');
    d.replaceChildren(h('h2', { id: 'dialog-titel' }, titel), ...inhalt,
      h('div', { class: 'reihe' }, knoepfe.map(([text, wert, haupt]) => h('button', { type: 'button', class: haupt ? 'haupt' : '', onclick: () => { d.close(); ok(wert); } }, text))));
    d.oncancel = (e) => { e.preventDefault(); };
    d.showModal();
  });
}
async function konflikteKlaeren() {
  for (const k of START.update.konflikte) {
    const wahl = await dialog(t('konf.titel'), [
      h('p', {}, t('konf.ort', { titel: k.titel || k.werk, abschnitt: k.abschnitt })),
      h('h3', {}, t('konf.eigene')), h('p', {}, saetze(k.eigene)),
      h('h3', {}, t('konf.neu')), k.neu == null ? h('p', {}, t('konf.weg')) : h('p', {}, saetze(k.neu)),
      h('p', {}, h('strong', {}, t('konf.frage'))),
    ], [[t('konf.wahl.eigene'), 'eigene'], [t('konf.wahl.neu'), 'neu']]);
    START.update = await api('konflikt_loesen', { werk: k.werk, abschnitt: k.abschnitt, wahl });
  }
  meldungen();
  route();
}

// Leiste oben: offenes Update und Konflikte. Sie bleibt auf jeder Seite sichtbar, bis der Nutzer entschieden hat.
function meldungen() {
  const m = $('#meldungen');
  m.replaceChildren();
  const u = START.update;
  if (u.offen) {
    m.append(h('div', { class: 'kasten warnung', role: 'region', 'aria-label': t('upd.titel'), style: 'margin: 1rem' },
      h('p', {}, h('strong', {}, t('upd.titel'))), h('p', {}, t('upd.text')),
      h('div', { class: 'reihe' },
        h('button', { type: 'button', class: 'haupt', id: 'upd-behalten', onclick: async () => { START.update = await api('update_bestaetigen'); meldungen(); ansage(t('upd.behalten.ok')); } }, t('upd.behalten')),
        h('button', { type: 'button', id: 'upd-zurueck', onclick: async () => { START.update = await api('update_zurueck'); meldungen(); ansage(t('upd.zurueck.ok')); route(); } }, t('upd.zurueck')))));
  }
  if (u.konflikte.length) {
    m.append(h('div', { class: 'kasten warnung', style: 'margin: 1rem' }, h('p', {}, t('konf.anzahl', { n: u.konflikte.length })),
      h('button', { type: 'button', class: 'haupt', id: 'konf-zeigen', onclick: konflikteKlaeren }, t('konf.zeigen'))));
  }
}

// ---------- Neue Fassung des Programms ----------
// Die App sucht im Release „app-neueste“ nach einer neuen Fassung. Sie spielt nur Fassungen mit gültiger Signatur ein.
async function programmUpdateSuchen() { return TAURI ? TAURI.invoke('programm_update_suchen') : null; }
function programmUpdateKasten(u) {
  const ort = h('div', { 'aria-live': 'polite' });
  const knopf = h('button', { type: 'button', class: 'haupt', id: 'programm-einspielen', onclick: async () => {
    if (!(await dialog(t('prog.frage'), [h('p', {}, t('prog.frage.text'))], [[t('allg.ja'), true], [t('allg.nein'), false, true]]))) return;
    knopf.disabled = true;
    ort.replaceChildren(h('p', {}, t('prog.laedt')));
    ansage(t('prog.laedt'));
    try { await TAURI.invoke('programm_update_einspielen'); } catch (e) { knopf.disabled = false; ort.replaceChildren(fehlerKasten(e)); ansage(t('allg.fehler') + ' ' + (e.message || e)); }
  } }, icon('pfeil_unten'), t('prog.einspielen'));
  return h('div', { class: 'kasten gut', role: 'status' }, h('p', {}, h('strong', {}, t('prog.neu', u))), h('p', {}, t('prog.hinweis')),
    h('div', { class: 'reihe' }, knopf), ort);
}

// ---------- Sprach-Modell bei Bedarf laden ----------
// Fehlt das Modell, fragt die App einmal und lädt es dann. Danach geht das Übersetzen sofort weiter.
// Gibt true zurück, wenn das Modell bereit ist.
async function modellBereit(ort) {
  let d = await api('modelle');
  if (!d.programm) { ort.replaceChildren(h('div', { class: 'kasten warnung' }, h('p', {}, t('eigen.programm.fehlt')))); return false; }
  let m = d.modelle.find((x) => x.id === d.gewaehlt);
  if (m?.vorhanden) return true;
  if (!m) return false;
  let titel = t('modell.laedt.titel');
  if (d.laden?.zustand !== 'laeuft' && d.laden?.zustand !== 'pruefen') {
    // Liegen die Teile des Modells schon im Download-Ordner? Dann baut die App sie ohne Frage ein.
    const teile = await api('modell_teile');
    if (teile.id) {
      await api('modell_teile_einbauen');
      if (teile.id !== m.id) { await einstellen({ modell: teile.id }); m = d.modelle.find((x) => x.id === teile.id); }
      titel = t('modell.teile.titel');
    }
  }
  if (d.laden?.zustand !== 'laeuft' && d.laden?.zustand !== 'pruefen' && titel === t('modell.laedt.titel')) {
    const gb = (m.groesse / 1e9).toFixed(1).replace('.', ',');
    const ja = await dialog(t('modell.frage.titel'), [1, 2, 3, 4].map((i) => h('p', {}, t('modell.frage.' + i, { gb }))), [[t('modell.frage.ja'), true, true], [t('allg.abbrechen'), false]]);
    if (!ja) { ort.replaceChildren(h('p', {}, t('modell.frage.nein'))); return false; }
    await api('modell_laden', { id: m.id });
  }
  const zeile = h('p', {}, t('modell.laedt.start'));
  const balken = h('progress', { max: m.groesse, value: 0, 'aria-label': t('modell.frage.titel') });
  ort.replaceChildren(h('div', { class: 'kasten' }, h('p', {}, h('strong', {}, titel)), zeile, balken, h('p', { class: 'leise' }, t('modell.laedt.hinweis'))));
  let schritt = 0;
  for (;;) {
    await new Promise((r) => setTimeout(r, 1000));
    d = await api('modelle');
    const l = d.laden || {};
    if (l.zustand === 'laeuft') {
      balken.max = l.gesamt; balken.value = l.geladen;
      // Die Zahl nur alle 5 Sekunden neu schreiben, damit Screenreader nicht dauernd sprechen.
      if (schritt++ % 5 === 0) zeile.textContent = t(l.quelle === 'teile' ? 'modell.teile.stand' : 'ein.modell.laedt', { mb: Math.round(l.geladen / 1e6), gesamt: Math.round(l.gesamt / 1e6) });
    } else if (l.zustand === 'pruefen') zeile.textContent = t('ein.modell.prueft');
    else if (l.zustand === 'fehler') throw new Error(l.fehler);
    else break;
  }
  m = d.modelle.find((x) => x.id === m.id);
  if (!m?.vorhanden || !ort.isConnected) return false; // ohne Modell, oder die Seite ist gewechselt
  ort.replaceChildren(h('div', { class: 'kasten gut' }, h('p', {}, t('modell.laedt.fertig'))));
  ansage(t('modell.laedt.fertig'));
  return true;
}

// ---------- Seite: Start ----------
// ---------- Nur Text ----------
// Knopf „Nur Text“: nur die Leichte Sprache, sehr groß. Noch einmal drücken: zurück zur Ansicht mit dem Original.
function nurTextKnopf(an, beiKlick) {
  return h('button', { type: 'button', class: 'nur-text-knopf', 'aria-pressed': String(!!an), onclick: beiKlick }, icon('lupe'), t('rolle.nurtext'));
}
// Nur der Text in Leichter Sprache, sehr groß. Mit Vorlesen.
// `stuecke`: [{ original, leicht }]. Hier steht nur die Leichte Sprache, darum gibt es nur den Knopf für die Leichte Sprache.
function nurTextKasten(stuecke) {
  const text = h('div', { class: 'nur-text' }, ...stuecke.map((x) => h('div', { class: 'nur-text-stueck' },
    h('div', { class: 'nur-text-leicht' }, absaetze(x.leicht)))));
  const paare = () => [...text.querySelectorAll('.nur-text-stueck')].map((s) => [[], [...s.querySelectorAll('.nur-text-leicht .satz')]]);
  return [vorleseSteuerung(paare, 'haupt gross', null), text];
}

// Der Name der App. „Deutsch“ ist hervorgehoben. Bildschirm-Leser lesen die Wörter ohne „Punkt“.
function appName() {
  const [erstes, ...rest] = t('app.name').split('.').map((x) => x.trim()).filter(Boolean);
  // Nach dem Punkt steht ein Leerzeichen. Dort darf die Zeile umbrechen (große Schrift, schmales Fenster).
  return h('span', { class: 'name' }, h('span', { class: 'unsichtbar' }, [erstes, ...rest].join(' ')),
    h('span', { 'aria-hidden': 'true' }, h('span', { class: 'name-deutsch' }, erstes), ...rest.flatMap((x) => ['. ', x]), t('app.name').trim().endsWith('.') ? '.' : ''));
}

function seiteStart() {
  main().replaceChildren(h('div', { class: 'start' },
    h('figure', { class: 'start-bild' },
      h('img', { src: 'bilder/buecherwurm.jpg', alt: t('start.bild'), width: 680, height: 1266 }),
      h('figcaption', {}, t('start.bild.name'))),
    h('div', { class: 'start-text' },
      h('h1', { class: 'start-name' }, appName()),
      h('p', { class: 'motto' }, t('app.motto')),
      h('h2', { class: 'start-unter' }, t('start.unter')),
      h('p', {}, t('start.text')),
      h('ul', { class: 'vorteile' }, [['wlan_aus', 'start.punkt.1'], ['lautsprecher', 'start.punkt.2'], ['herz', 'start.punkt.3']].map(([s, k]) =>
        h('li', {}, icon(s), t(k)))),
      h('div', { class: 'start-knoepfe' },
        h('a', { class: 'knopf haupt gross', href: '#/' }, icon('buch'), t('start.los'), icon('pfeil_rechts'))),
      schnellUebersetzen('start'))));
}

// Textarten zum Auswählen. Alle sind gleich wichtig. „Weiß nicht“ lässt die App entscheiden.
const TEXTARTEN = ['auto', 'alltag', 'geschichte', 'gedicht'];
function siehtAusWieGedicht(text) {
  const zeilen = text.split(/\r?\n/).map((z) => z.trim()).filter(Boolean);
  if (zeilen.length < 4) return false;
  const kurz = zeilen.filter((z) => z.length <= 60).length;
  const schnitt = zeilen.reduce((n, z) => n + z.length, 0) / zeilen.length;
  return kurz / zeilen.length >= 0.8 && schnitt <= 50;
}
// Textart als Rad: „Weiß nicht“ in der Mitte, die drei Arten rundherum. Echte Radio-Knöpfe, damit Tastatur und Bildschirm-Leser gehen.
const TEXTART_SYMBOL = { auto: 'hilfe', alltag: 'amt', geschichte: 'geschichte', gedicht: 'feder' };
function textartRad(name, aktuell, beiWahl) {
  // Rad nur bei genug Platz. Schmal oder sehr große Schrift: Felder untereinander.
  const feld = h('fieldset', { class: 'rad-feld' }, h('legend', {}, t('eigen.feld.art')), h('p', { class: 'rad-hilfe' }, t('eigen.feld.art.hilfe')),
    h('div', { class: 'rad' }, TEXTARTEN.map((k) => h('label', { class: 'rad-teil rad-' + k },
      h('input', { type: 'radio', name, value: k, checked: k === aktuell, onchange: () => beiWahl && beiWahl(k) }),
      icon(TEXTART_SYMBOL[k]), h('span', {}, t('eigen.art.' + k))))));
  const pruefe = () => { const em = parseFloat(getComputedStyle(feld).fontSize) || 16; feld.classList.toggle('als-rad', feld.clientWidth >= 26.5 * em); };
  if (window.ResizeObserver) new ResizeObserver(pruefe).observe(feld);
  return feld;
}
function textsorteFuer(art, text) {
  // Gedicht, Alltag und Geschichte haben eigene Aufträge für das Sprach-Modell. „Weiß nicht“ ist Gedicht oder allgemeiner Text.
  if (art === 'auto' || !TEXTARTEN.includes(art)) return siehtAusWieGedicht(text) ? 'gedicht' : 'prosa';
  return art;
}

// Kasten auf der Start-Seite: Text hinein-kopieren oder Datei hinein-ziehen, übersetzen, Ergebnis darunter.
// `seite`: 'start' (neben dem Bild) oder 'eigen' (Seite „Mein Text“, mehr Platz für den Text).
function schnellUebersetzen(seite = 'start') {
  let textart = 'auto';
  const feld = h('textarea', { id: 's-text', rows: seite === 'eigen' ? 14 : 6 });
  const meldung = h('div', { 'aria-live': 'polite' });
  const lauf = h('div', { 'aria-live': 'polite' });
  const ergebnis = h('div', {});
  // Leeres Feld: Hinweis mit Bild in der Mitte. Er ist nur zum Sehen, das Feld hat seinen Namen über das Label.
  const ablage = h('div', { class: 'ablage leer', 'data-text': t('start.ue.loslassen') }, feld,
    h('span', { class: 'ablage-hinweis', 'aria-hidden': 'true' }, [['stift', 'start.ue.schreiben'], ['kopieren', 'start.ue.einfuegen'], ['ordner', 'start.ue.ziehen']].map(([s, k]) => h('span', { class: 'ablage-weg' }, icon(s), t(k)))));
  // Das Feld wächst mit dem Text bis zu einer festen Höhe. Ist der Text länger, zeigt eine Zeile unter dem Feld:
  // wie lang der Text ist, wie weit man gescrollt hat, und einen Knopf für das ganze Feld.
  const info = h('div', { class: 'feld-info', id: 's-text-info' });
  let ganz = false;
  feld.setAttribute('aria-describedby', 's-text-info');
  function groesse() {
    const em = parseFloat(getComputedStyle(feld).fontSize) || 16;
    const hoch = (seite === 'eigen' ? 30 : 20) * em;
    feld.style.height = 'auto';
    const voll = feld.scrollHeight;
    const zuGross = voll > hoch + 2;
    feld.style.height = (ganz || !zuGross ? voll + 4 : hoch) + 'px';
    const woerter = feld.value.trim() ? feld.value.trim().split(/\s+/).length : 0;
    const zeilen = feld.value ? feld.value.split('\n').length : 0;
    ablage.classList.toggle('voll', zuGross && !ganz);
    ablage.classList.toggle('leer', !feld.value);
    lage();
    if (!woerter) { info.replaceChildren(); return; }
    info.replaceChildren(h('span', { class: 'pille' }, t('start.ue.umfang', { w: woerter, z: zeilen })),
      zuGross ? h('span', { class: 'feld-mehr' }, icon('pfeil_unten'), t(ganz ? 'start.ue.ganz.offen' : 'start.ue.laenger')) : null,
      zuGross ? h('button', { type: 'button', class: 'klein', 'aria-expanded': String(ganz), onclick: () => { ganz = !ganz; groesse(); } }, t(ganz ? 'start.ue.ganz.zu' : 'start.ue.ganz')) : null);
  }
  // Verlauf unten im Feld, solange noch Text darunter kommt.
  function lage() {
    const rest = feld.scrollHeight - feld.clientHeight;
    const unten = rest <= 2 || feld.scrollTop >= rest - 2;
    ablage.classList.toggle('unten', unten);
  }
  feld.addEventListener('input', groesse);
  feld.addEventListener('scroll', lage);
  let breite = 0; // nur bei neuer Breite neu messen (Fenster, Schrift-Größe)
  if (window.ResizeObserver) new ResizeObserver(() => { if (ablage.clientWidth !== breite) { breite = ablage.clientWidth; groesse(); } }).observe(ablage);
  // Datei in das Feld ziehen: Text-Dateien werden gelesen. Gezogener Text kommt wie gewohnt in das Feld.
  ablage.addEventListener('dragover', (e) => { e.preventDefault(); ablage.classList.add('ueber'); });
  ablage.addEventListener('dragleave', () => ablage.classList.remove('ueber'));
  ablage.addEventListener('drop', async (e) => {
    ablage.classList.remove('ueber');
    const datei = e.dataTransfer?.files?.[0];
    e.preventDefault();
    meldung.replaceChildren();
    if (!datei) { const text = e.dataTransfer?.getData('text/plain'); if (text) feld.value = text; groesse(); feld.focus(); return; }
    await dateiLesen(datei);
  });
  async function dateiLesen(datei) {
    meldung.replaceChildren();
    // Text, PDF, Word und OpenDocument liest der Kern. Er erkennt auch Text im alten Windows-Zeichensatz.
    if (datei.size > 50e6) { meldung.replaceChildren(h('div', { class: 'kasten warnung' }, h('p', {}, t('start.ue.gross')))); return; }
    meldung.replaceChildren(h('p', {}, t('start.ue.pdf')));
    try {
      const bytes = new Uint8Array(await datei.arrayBuffer());
      let bin = ''; for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
      feld.value = (await api('datei_text', { name: datei.name, base64: btoa(bin) })).text;
      groesse(); meldung.replaceChildren(); feld.focus();
    } catch (err) { meldung.replaceChildren(h('div', { class: 'kasten warnung', role: 'alert' }, h('p', {}, String(err.message || err)))); }
  }
  const dateiFeld = h('input', { type: 'file', id: 's-datei', hidden: true, tabindex: '-1', accept: '.txt,.md,.pdf,.docx,.odt,text/plain,application/pdf', onchange: async (e) => { if (e.target.files[0]) await dateiLesen(e.target.files[0]); e.target.value = ''; } });
  const dateiKnopf = h('button', { type: 'button', class: 'klein', onclick: () => dateiFeld.click() }, icon('ordner'), t('start.ue.waehlen'));
  const art = textartRad('s-art', textart, (k) => { textart = k; });
  const knopf = h('button', { type: 'button', class: 'haupt', id: 's-start', onclick: uebersetzen }, icon('stift'), t('eigen.uebersetzen'));
  const frei = freiZeile();

  async function uebersetzen() {
    vorlesen.stopp();
    meldung.replaceChildren(); lauf.replaceChildren(); ergebnis.replaceChildren();
    const text = feld.value.trim();
    const hier = location.hash;
    if (!text) { meldung.replaceChildren(h('div', { class: 'kasten warnung' }, h('p', {}, t('start.ue.leer')))); feld.focus(); return; }
    await versuche(lauf, async () => {
      if (!(await uebersetzenErlaubt(lauf))) return;
      knopf.disabled = true;
      try { if (!(await modellBereit(lauf))) return; } finally { knopf.disabled = false; }
      const { auftrag } = await api('uebersetzen_start', { text, textsorte: textsorteFuer(textart, text), glossar: [] });
      const balken = h('progress', { max: 1, value: 0, 'aria-label': t('eigen.schritt3') });
      const zeile = h('p', {}, t('eigen.laeuft.start'));
      lauf.replaceChildren(h('div', { class: 'kasten' }, zeile, balken, h('p', { class: 'leise' }, t('eigen.laeuft.dauer')),
        h('button', { type: 'button', onclick: () => api('uebersetzen_abbrechen', { auftrag }) }, t('eigen.abbrechen'))));
      knopf.disabled = true;
      let stand, letzter = -1;
      try {
        do {
          await new Promise((r) => setTimeout(r, 700));
          stand = await api('uebersetzen_stand', { auftrag });
          if (stand.fertig !== letzter && stand.gesamt) { letzter = stand.fertig; balken.max = stand.gesamt; balken.value = stand.fertig; if (stand.fertig) zeile.textContent = t('eigen.laeuft', stand); }
        } while (stand.zustand === 'laeuft' && location.hash === hier);
      } finally { knopf.disabled = false; frei.auffrischen(); }
      if (stand.zustand === 'fehler') throw new Error(stand.fehler);
      lauf.replaceChildren(h('p', {}, h('strong', {}, t(stand.zustand === 'fertig' ? 'eigen.fertig' : 'eigen.abgebrochen'))));
      if (stand.stuecke.length) zeigeErgebnis(stand.stuecke, text, textsorteFuer(textart, text));
    });
  }
  // Das Ergebnis: Original und Leichte Sprache nebeneinander. Der Knopf „Nur Text“ zeigt nur die Leichte Sprache, sehr groß.
  function zeigeErgebnis(stuecke, original, textsorte) {
    const leicht = stuecke.map((x) => x.leicht).join('\n\n');
    let nurText = false;
    const ort = h('div', {});
    const kopieren = () => h('button', { type: 'button', onclick: () => kopiereText(leicht, ergebnis) }, t('eigen.kopieren'));
    const wechsel = () => nurTextKnopf(nurText, () => { nurText = !nurText; male(); $('#s-ergebnis').focus(); });
    function paarAnsicht() {
      const paare = h('div', { class: 'ansicht-nebeneinander ergebnis-paare' }, spaltenKopf(t('start.ue.original')), stuecke.map((x, i) => h('section', { class: 'paar', 'aria-label': t('start.ue.stueck', { n: i + 1 }) },
        h('div', { class: 'original' }, h('p', { class: 'spalte-titel' }, t('start.ue.original')), h('div', { class: 'text' }, saetze(x.original))),
        h('div', { class: 'leicht' }, h('p', { class: 'spalte-titel' }, t('werk.leicht')), h('div', { class: 'text' }, saetze(x.leicht))))));
      if (window.ResizeObserver) new ResizeObserver(() => { const em = parseFloat(getComputedStyle(paare).fontSize) || 16; paare.classList.toggle('schmal', paare.clientWidth < 40 * em); }).observe(paare);
      const pruefung = h('p', { class: 'leise' });
      api('regeln_pruefen', { text: leicht, glossar: [] }).then((b) => { pruefung.textContent = t('start.ue.pruefung', { v: b.verstoesse, h: b.befunde.length - b.verstoesse }); }).catch(() => {});
      const holePaare = () => [...paare.querySelectorAll('.paar')].map((p) => [[...p.querySelectorAll('.original .satz')], [...p.querySelectorAll('.leicht .satz')]]);
      return [vorleseSteuerung(holePaare),
        h('div', { class: 'reihe' }, kopieren(),
          h('button', { type: 'button', class: 'haupt', onclick: () => {
            entwurf = { titel: '', textsorte, original, leicht, glossar: [], status: 'maschinell', modell: '', pruefer: '' };
            location.hash = '#/eigen/bearbeiten';
          } }, icon('stift'), t('start.ue.bearbeiten'))), pruefung, paare];
    }
    function male() {
      vorlesen.stopp();
      ort.replaceChildren(h('div', { class: 'reihe' }, wechsel()), ...(nurText ? [...nurTextKasten(stuecke), h('div', { class: 'reihe' }, kopieren())] : paarAnsicht()));
    }
    male();
    // Nach dem Übersetzen: Wie lang ist das Ergebnis? Unten ein Knopf zurück zum Feld.
    const woerter = leicht.replaceAll('**', '').trim().split(/\s+/).length;
    ergebnis.replaceChildren(h('div', { class: 'kasten ergebnis' },
      h('div', { class: 'ergebnis-kopf' }, h('h3', { id: 's-ergebnis', tabindex: '-1' }, t('eigen.ergebnis')),
        h('span', { class: 'pille' }, t(stuecke.length === 1 ? 'start.ue.ergebnis.umfang.1' : 'start.ue.ergebnis.umfang', { n: stuecke.length, w: woerter }))),
      statusKasten('maschinell'), ort,
      speichernKasten(leicht, original),
      h('div', { class: 'reihe ergebnis-ende' }, h('button', { type: 'button', class: 'klein', onclick: () => { ablage.scrollIntoView({ block: 'center' }); feld.focus({ preventScroll: true }); } }, icon('pfeil_oben'), t('start.ue.zum.feld')))));
    $('#s-ergebnis').focus();
  }
  return h('section', { class: 'kasten schnell' + (seite === 'eigen' ? ' schnell-eigen' : ''), 'aria-labelledby': seite === 'eigen' ? 'eigen-titel' : 's-titel' },
    seite === 'eigen' ? null : h('h2', { id: 's-titel' }, icon('stift'), t('start.ue.titel')),
    h('p', {}, t('start.ue.hilfe')),
    h('label', { for: 's-text' }, t('start.ue.feld')), ablage, info,
    h('div', { class: 'reihe' }, knopf, dateiKnopf, dateiFeld), frei, meldung, lauf, ergebnis,
    art,
    h('p', {}, h('a', { href: '#/eigen/werkzeuge' }, t('start.ue.mehr'))));
}

// Unter dem Ergebnis: als PDF oder als OpenDocument-Text (.odt) speichern. Das Original kann mit hinein.
// In der App fragt das Fenster „Speichern unter“ nach dem Ort. Im Browser lädt der Browser die Datei herunter.
async function dateiSpeichern(art, leicht, original, meldung) {
  meldung.replaceChildren();
  const heute = new Date();
  const datum = heute.toLocaleDateString('de-DE');
  const name = `Leichte-Sprache-${heute.toISOString().slice(0, 10)}.${art}`;
  const daten = { art, titel: t('export.titel'), leicht: trennung(leicht, EIN.trennung).replaceAll('**', ''),
    original, hinweis: t('export.hinweis', { datum }) + ' ' + t('status.maschinell.lang') };
  try {
    if (TAURI) {
      const pfad = await TAURI.invoke('datei_speichern', { name, art });
      if (!pfad) return;
      await api('dokument_bauen', { ...daten, pfad });
      meldung.replaceChildren(h('div', { class: 'kasten gut' }, h('p', { style: 'overflow-wrap: anywhere' }, t('export.ok', { pfad }))));
    } else {
      const { base64 } = await api('dokument_bauen', daten);
      const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
      const url = URL.createObjectURL(new Blob([bytes], { type: art === 'pdf' ? 'application/pdf' : 'application/vnd.oasis.opendocument.text' }));
      const a = h('a', { href: url, download: name }); document.body.append(a); a.click(); a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 10000);
      meldung.replaceChildren(h('div', { class: 'kasten gut' }, h('p', {}, t('export.ok.download', { name }))));
    }
    ansage(meldung.textContent);
  } catch (e) { meldung.replaceChildren(fehlerKasten(e)); }
}
// Knopf „Speichern“ auf der Arbeits-Fläche: Ein Fenster fragt nach der Art der Datei.
async function speichernFenster(leicht, original, meldung) {
  const mit = h('input', { type: 'checkbox', id: 'export-original', checked: true });
  const art = await dialog(t('export.kopf'), [h('p', {}, t('export.hilfe')),
    h('label', { class: 'wahl', for: 'export-original' }, mit, t('export.mit.original'))],
  [[t('export.pdf'), 'pdf', true], [t('export.odt'), 'odt'], [t('allg.abbrechen'), null]]);
  if (art) await dateiSpeichern(art, leicht, mit.checked ? original : '', meldung);
}
function speichernKasten(leicht, original) {
  const meldung = h('div', { 'aria-live': 'polite' });
  const mit = h('input', { type: 'checkbox', id: 'export-original', checked: true });
  const speichern = (art) => dateiSpeichern(art, leicht, mit.checked ? original : '', meldung);
  return h('section', { class: 'export', 'aria-labelledby': 'export-titel' },
    h('h4', { id: 'export-titel' }, icon('ordner'), t('export.kopf')),
    h('p', {}, t('export.hilfe')),
    h('label', { class: 'wahl', for: 'export-original' }, mit, t('export.mit.original')),
    h('div', { class: 'reihe' },
      h('button', { type: 'button', class: 'haupt', onclick: () => speichern('pdf') }, icon('pfeil_unten'), t('export.pdf')),
      h('button', { type: 'button', onclick: () => speichern('odt') }, icon('pfeil_unten'), t('export.odt'))),
    meldung);
}

// Kasten für gesperrte Texte: Was fehlt, und ein Knopf zum Freischalten.
// Kostenlose Übersetzungen: Zeile „Noch 7 kostenlose Übersetzungen“. Mit Lizenz-Schlüssel ohne Grenze.
// Überschrift der zwei Spalten, einmal über allen Abschnitten (nur nebeneinander und mit genug Platz sichtbar).
// Jeder Abschnitt hat die Spalten-Namen noch einmal für Bildschirm-Leser und für die Ansicht untereinander.
function spaltenKopf(original) {
  return h('div', { class: 'spalten-kopf', 'aria-hidden': 'true' }, h('p', { class: 'kopf-original' }, original), h('p', { class: 'kopf-leicht' }, t('werk.leicht')));
}

function freiZeile() {
  const z = h('p', { class: 'frei-zeile', role: 'status' });
  z.auffrischen = async () => {
    try { START.uebersetzungen = await api('uebersetzungen'); } catch { /* alter Stand bleibt */ }
    const u = START.uebersetzungen;
    z.hidden = !u || u.unbegrenzt;
    // Kasten mit Zahl und 10 Punkten: volle Punkte sind noch frei.
    if (u && !u.unbegrenzt) z.replaceChildren(h('span', { class: 'frei-zahl' }, String(u.rest)),
      h('span', {}, h('strong', {}, u.rest === 0 ? t('frei.keine') : t(u.rest === 1 ? 'frei.rest.1' : 'frei.rest', { n: u.rest, g: u.grenze })),
        h('span', { class: 'frei-punkte', 'aria-hidden': 'true' }, Array.from({ length: u.grenze }, (_, i) => h('span', { class: i < u.rest ? 'voll' : '' })))));
  };
  z.auffrischen();
  return z;
}
// Vor dem Übersetzen: Sind noch kostenlose Übersetzungen da? Sonst Hinweis zum Freischalten.
async function uebersetzenErlaubt(ort) {
  const u = START.uebersetzungen = await api('uebersetzungen');
  if (u.unbegrenzt || u.rest > 0) return true;
  ort.replaceChildren(sperrKasten(t('sperre.ue.titel', { n: u.grenze }), t('sperre.ue.text')));
  $('h2', ort)?.setAttribute('tabindex', '-1'); $('h2', ort)?.focus();
  return false;
}

function sperrKasten(titel, text) {
  return h('section', { class: 'kasten sperre', 'aria-label': titel },
    h('span', { class: 'blase' }, icon('schloss')),
    h('div', {}, h('h2', {}, titel), h('p', {}, text),
      h('a', { class: 'knopf haupt', href: '#/einstellungen/lizenz' }, icon('schloss'), t('sperre.knopf'))));
}

// ---------- Eigenen Text übersetzen: gemeinsame Teile ----------
// Datei lesen: Text, PDF, Word und OpenDocument liest der Kern. Er erkennt auch Text im alten Windows-Zeichensatz.
async function dateiAlsText(datei) {
  if (datei.size > 50e6) throw new Error(t('start.ue.gross'));
  const bytes = new Uint8Array(await datei.arrayBuffer());
  let bin = ''; for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return (await api('datei_text', { name: datei.name, base64: btoa(bin) })).text;
}
// Übersetzen mit Fortschritt in `ort`. Gibt den Stand zurück. null: gesperrt oder kein Sprach-Modell.
// `weiter()`: Solange das stimmt, fragt die App nach dem Stand (false, wenn die Seite gewechselt ist).
async function uebersetzungLaufen({ ort, knopf, text, textsorte, glossar = [], weiter, frei }) {
  if (!(await uebersetzenErlaubt(ort))) return null;
  knopf.disabled = true;
  try {
    if (!(await modellBereit(ort))) return null;
    const { auftrag } = await api('uebersetzen_start', { text, textsorte, glossar });
    const balken = h('progress', { max: 1, value: 0, 'aria-label': t('eigen.schritt3') });
    const zeile = h('p', {}, t('eigen.laeuft.start'));
    ort.replaceChildren(h('div', { class: 'kasten lauf' }, zeile, balken, h('p', { class: 'leise' }, t('eigen.laeuft.dauer')),
      h('button', { type: 'button', onclick: () => api('uebersetzen_abbrechen', { auftrag }) }, t('eigen.abbrechen'))));
    let stand, letzter = -1;
    do {
      await new Promise((r) => setTimeout(r, 700));
      stand = await api('uebersetzen_stand', { auftrag });
      if (stand.fertig !== letzter && stand.gesamt) { letzter = stand.fertig; balken.max = stand.gesamt; balken.value = stand.fertig; if (stand.fertig) zeile.textContent = t('eigen.laeuft', stand); }
    } while (stand.zustand === 'laeuft' && weiter());
    if (stand.zustand === 'fehler') throw new Error(stand.fehler);
    return stand;
  } finally { knopf.disabled = false; frei?.auffrischen(); }
}
// Textart als Reihe von Schaltern. Echte Radio-Knöpfe: Pfeil-Tasten und Bildschirm-Leser gehen.
// „Weiß nicht“ ist vorgewählt. Dann entscheidet die App.
function textartWahl(name, aktuell, beiWahl) {
  return h('fieldset', { class: 'art-wahl' }, h('legend', {}, t('eigen.feld.art.kurz')),
    h('div', { class: 'schalter-gruppe' }, TEXTARTEN.map((k) => h('label', { class: 'schalter' },
      h('input', { type: 'radio', name, value: k, checked: k === aktuell, onchange: () => beiWahl && beiWahl(k) }),
      icon('haken', 'haken'), h('span', {}, t('eigen.art.' + k))))));
}
// Zwei Spalten nur, wenn genug Platz ist (Fenster breit genug und Schrift nicht zu groß).
function spaltenWennPlatz(e, ab = 50) {
  if (window.ResizeObserver) new ResizeObserver(() => { const em = parseFloat(getComputedStyle(e).fontSize) || 16; e.classList.toggle('zwei', e.clientWidth >= ab * em); }).observe(e);
  return e;
}

// ---------- Seite: Bibliothek ----------
// Oben nur die Überschrift. Gleich darunter: Suche, Filter nach Art und Sortieren. Dann die Bücher.
// Gesperrte Texte zeigen das Schloss an der Karte. Eine ruhige Zeile führt zum Freischalten.
async function seiteBibliothek() {
  const m = main();
  const sortierung = sessionStorage.getItem('sortierung') || 'titel';
  let art = sessionStorage.getItem('art') || 'alle';
  const liste = h('div', { id: 'bib-liste' });
  const hinweis = h('div', {});
  const anzahl = h('p', {});
  let stand = 0; // zählt Anfragen, damit eine langsame alte Antwort keine neuere überschreibt
  let werke = [];
  const sort = h('select', { id: 'sortierung', onchange: (e) => { sessionStorage.setItem('sortierung', e.target.value); zeichne(); } },
    ['titel', 'autor', 'jahr', 'schwierigkeit'].map((s) => h('option', { value: s, selected: s === sortierung }, t('bib.sort.' + s))));
  const feld = h('input', { type: 'search', id: 'suchfeld', autocomplete: 'off', placeholder: t('bib.suche.platzhalter') });
  const kacheln = h('ul', { class: 'schalter-gruppe arten', 'aria-labelledby': 'art-name' });
  const suchen = async (e) => {
    e?.preventDefault();
    const wort = feld.value.trim();
    if (!wort) return zeichne();
    const nr = ++stand;
    await versuche(liste, async () => {
      const treffer = await api('suche', { anfrage: wort });
      if (nr !== stand) return; // eine neuere Anfrage hat schon geantwortet
      liste.replaceChildren(
        h('div', { class: 'liste-kopf' }, h('h2', { tabindex: '-1', id: 'treffer-titel' }, treffer.length ? t('bib.suche.treffer', { n: treffer.length, wort }) : t('bib.suche.keine')),
          h('button', { type: 'button', onclick: () => { feld.value = ''; zeichne(); feld.focus(); } }, t('bib.suche.ende'))),
        h('ul', { class: 'treffer' }, treffer.map((x) => h('li', {},
          h('a', { href: `#/werk/${x.werk}${x.abschnitt ? '/' + x.abschnitt : ''}` }, `${x.titel} – ${x.autor_name}`), ' ',
          h('span', { class: 'leise' }, '(' + t('art.' + x.art) + ')'),
          h('p', {}, auszugMitMarke(x.auszug))))));
      $('#treffer-titel').focus();
    });
  };
  function zeichneKacheln() {
    kacheln.replaceChildren(ARTEN.map(([k, s]) => {
      const n = k === 'alle' ? werke.length : werke.filter((w) => artVon(w.gattung) === k).length;
      return h('li', {}, h('button', { type: 'button', class: 'schalter', 'aria-pressed': String(art === k), onclick: () => { art = k; sessionStorage.setItem('art', k); zeichneKacheln(); zeigeWerke(); } },
        icon('haken', 'haken'), h('span', {}, t('bib.art.' + k)), h('span', { class: 'anzahl', 'aria-hidden': 'true' }, String(n)),
        h('span', { class: 'unsichtbar' }, t(n === 1 ? 'bib.art.anzahl.1' : 'bib.art.anzahl', { n }))));
    }));
  }
  // Die ganze Karte ist ein Link. Gesperrt: Schloss und „Nur Probe“ direkt am Titel.
  function karte(w) {
    return h('li', {}, h('a', { class: 'werk-karte', href: '#/werk/' + w.id },
      h('span', { class: 'blase' }, icon(symbolVon(w.gattung))),
      h('h3', {}, zeige(w.titel)),
      h('p', { class: 'autor' }, `${w.autor_name}, ${w.jahr}`),
      w.gesperrt ? h('span', { class: 'probe-marke' }, icon('schloss'), t('bib.marke.probe')) : null,
      h('span', { class: 'karte-fuss' }, h('span', { class: 'gattung' }, w.gattung),
        h('span', { class: 'lesen' }, t(w.gesperrt ? 'bib.probe' : 'bib.lesen'), icon('pfeil_rechts')))));
  }
  function zeigeWerke() {
    const auswahl = art === 'alle' ? werke : werke.filter((w) => artVon(w.gattung) === art);
    liste.replaceChildren(
      h('h2', { class: 'unsichtbar' }, t('bib.art.' + art)),
      auswahl.length ? null : h('div', { class: 'kasten' }, h('p', {}, t('bib.art.leer')), h('p', {}, h('a', { href: '#/eigen' }, t('bib.art.leer.eigen')))),
      auswahl.length ? h('ul', { class: 'werk-liste' }, auswahl.map(karte)) : null);
  }
  async function zeichne() {
    const nr = ++stand;
    await versuche(liste, async () => {
      const neu = await api('bibliothek', { sortierung: sort.value });
      if (nr !== stand) return;
      werke = neu;
      if (!ARTEN.some(([k]) => k === art)) art = 'alle';
      const n = werke.filter((w) => w.gesperrt).length;
      anzahl.textContent = t(werke.length === 1 ? 'bib.art.anzahl.1' : 'bib.art.anzahl', { n: werke.length });
      hinweis.replaceChildren(n ? h('p', { class: 'probe-hinweis' }, icon('schloss'), h('span', {}, t('bib.proben', { n, frei: werke.length - n })),
        h('a', { href: '#/einstellungen/lizenz' }, t('sperre.knopf'))) : '');
      zeichneKacheln(); zeigeWerke();
    });
  }
  m.replaceChildren(h('div', { class: 'seiten-kopf' }, h('h1', {}, t('bib.titel')), anzahl));
  if (!START.hat_inhalt) { m.append(h('div', { class: 'kasten warnung' }, h('p', {}, t('bib.leer')))); return; }
  m.append(
    h('div', { class: 'bib-werkzeuge' },
      h('form', { class: 'suche', role: 'search', onsubmit: suchen },
        h('label', { for: 'suchfeld', class: 'unsichtbar' }, t('bib.suche.feld')),
        h('div', { class: 'suche-feld' }, icon('lupe'), feld, h('button', { type: 'submit', class: 'haupt' }, t('bib.suche.knopf')))),
      h('div', { class: 'sortieren' }, h('label', { for: 'sortierung' }, t('bib.sortieren')), sort)),
    h('div', { class: 'filter-art' }, h('span', { class: 'filter-name', id: 'art-name' }, t('bib.arten.kurz')), kacheln),
    hinweis,
    liste);
  await zeichne();
}
// Die Suche markiert Treffer mit [ ]. Daraus wird <mark>.
function auszugMitMarke(text) {
  return trennung(text.replaceAll('**', ''), EIN.trennung).split(/(\[[^\]]*\])/).map((x) => (x.startsWith('[') ? h('mark', {}, x.slice(1, -1)) : x));
}

// ---------- Seite: Werk ----------
async function seiteWerk(id, abschnitt) {
  const m = main();
  m.replaceChildren(h('p', {}, t('allg.laedt')));
  let w;
  try { w = await api('werk', { id }); } catch (e) { m.replaceChildren(fehlerKasten(e)); return; }
  merkeZuletzt({ art: 'werk', id: w.id, titel: w.titel, autor: w.autor_name });
  // Ansicht: nebeneinander, untereinander oder nur Leichte Sprache (groß). „nurtext“ in der Adresse zeigt nur die Leichte Sprache.
  let ansicht = abschnitt === 'nurtext' ? 'leicht' : (EIN.ansicht || 'nebeneinander');
  const paare = h('div', { class: 'ansicht-' + ansicht, id: 'paare' });
  // Zum Vorlesen: je Gruppe (oder je Abschnitt) die Sätze vom Original und von der Leichten Sprache.
  const holePaare = () => abGewaehlt().flatMap((p) => {
    const o = [...p.querySelectorAll('.original.gruppe')], l = [...p.querySelectorAll('.leicht.gruppe')];
    if (o.length && o.length === l.length) return o.map((x, i) => [[...x.querySelectorAll('.satz')], [...l[i].querySelectorAll('.satz')]]);
    return [[[...p.querySelectorAll('.original .satz')], [...p.querySelectorAll('.leicht .satz')]]];
  });
  const abGewaehlt = () => { const g = $('.paar.gewaehlt', paare); return g ? [g, ...[...paare.querySelectorAll('.paar')].filter((p) => g.compareDocumentPosition(p) & Node.DOCUMENT_POSITION_FOLLOWING)] : [...paare.querySelectorAll('.paar')]; };
    // Leerzeilen teilen einen Abschnitt in Gruppen: Gruppe 1 links gehört zu Gruppe 1 rechts.
    // Dann stehen die Gruppen in Zeilen nebeneinander. Passen die Gruppen nicht (z. B. nach eigener Änderung), steht alles in einem Block.
    const gruppen = (text) => text.split(/\n\s*\n/).map((g) => g.trim()).filter(Boolean);
    function paarElement(a, ganz = false) {
      const go = gruppen(a.original), gl = gruppen(a.leicht);
      const gepaart = !ganz && go.length > 1 && go.length === gl.length;
      const p = h('section', { class: 'paar' + (gepaart ? ' gruppiert' : ''), id: 'ab-' + a.id, 'aria-label': a.label, onclick: (e) => { if (e.target.closest('button, textarea')) return; paare.querySelectorAll('.gewaehlt').forEach((x) => x.classList.remove('gewaehlt')); p.classList.add('gewaehlt'); } },
        h('h3', {}, a.label));
      const titelO = () => h('p', { class: 'spalte-titel' }, t('werk.original', { autor: w.autor_name }));
      const titelL = () => h('p', { class: 'spalte-titel' }, t('werk.leicht'));
      const zeilenO = (text) => h('div', { class: 'text' }, text.split('\n').map((z) => (z.trim() ? h('span', { class: 'satz' }, z) : h('span', { class: 'leerzeile' }))));
      const knoepfe = h('div', { class: 'reihe' },
        h('button', { type: 'button', class: 'klein', 'aria-label': `${t('werk.aendern')}: ${a.label}`, onclick: () => bearbeite(a, p) }, t('werk.aendern')),
        a.eigen ? h('button', { type: 'button', class: 'klein', onclick: async () => { await api('abschnitt_zuruecksetzen', { werk: w.id, abschnitt: a.id }); a.leicht = a.leicht_paket; a.eigen = false; p.replaceWith(paarElement(a)); } }, t('werk.zuruecksetzen')) : null);
      const eigen = a.eigen ? h('p', { class: 'leise' }, t('werk.eigen')) : null;
      if (!gepaart) {
        p.append(h('div', { class: 'original' }, titelO(), zeilenO(a.original)),
          h('div', { class: 'leicht' }, titelL(), h('div', { class: 'text' }, saetze(a.leicht)), eigen, knoepfe));
        return p;
      }
      // Gruppen: jede zweite Zeile leicht getönt. Zeigen oder Antippen hebt das Paar hervor.
      go.forEach((g, i) => {
        const o = h('div', { class: 'original gruppe' + (i % 2 ? ' getoent' : '') }, i === 0 ? titelO() : null, zeilenO(g));
        const l = h('div', { class: 'leicht gruppe' + (i % 2 ? ' getoent' : '') }, i === 0 ? titelL() : null, h('div', { class: 'text' }, saetze(gl[i])));
        const an = (ja) => { o.classList.toggle('zeigt', ja); l.classList.toggle('zeigt', ja); };
        for (const x of [o, l]) { x.addEventListener('mouseenter', () => an(true)); x.addEventListener('mouseleave', () => an(false)); }
        p.append(o, l);
      });
      p.append(h('div', { class: 'leicht aktionen' }, eigen, knoepfe));
      return p;
    }
    function bearbeite(a, alt) {
      // Zum Ändern steht der Abschnitt in einem Block.
      const p = paarElement(a, true); alt.replaceWith(p);
      const feld = h('textarea', { rows: Math.max(4, a.leicht.split('\n').length + 1), id: 'feld-' + a.id, value: a.leicht });
      const kasten = $('.leicht', p);
      kasten.replaceChildren(h('label', { for: 'feld-' + a.id }, t('werk.aendern.feld', { label: a.label })), feld, h('div', { class: 'reihe' },
        h('button', { type: 'button', class: 'haupt', onclick: async () => {
          await versuche(kasten, async () => { await api('abschnitt_speichern', { werk: w.id, abschnitt: a.id, text: feld.value }); const neu = (await api('werk', { id: w.id })).abschnitte.find((x) => x.id === a.id); Object.assign(a, neu); p.replaceWith(paarElement(a)); ansage(t('allg.gespeichert')); });
        } }, t('allg.speichern')),
        h('button', { type: 'button', onclick: () => p.replaceWith(paarElement(a)) }, t('allg.abbrechen'))));
      feld.focus();
    }
  paare.append(spaltenKopf(t('werk.original', { autor: w.autor_name })));
  for (const a of w.abschnitte) paare.append(paarElement(a));
  // Wenig Platz (schmales Fenster, große Schrift oder offene Erklärungen): Original und Leichte Sprache untereinander.
  if (window.ResizeObserver) new ResizeObserver(() => { const em = parseFloat(getComputedStyle(paare).fontSize) || 16; paare.classList.toggle('schmal', paare.clientWidth < 38 * em); }).observe(paare);

  // Leiste über dem Text: Vorlesen (Haupt-Aktion), Ansicht (Schalter), Erklärungen (Seiten-Bereich ein und aus).
  const steuerung = vorleseSteuerung(holePaare, 'haupt', () => abGewaehlt().flatMap((p) => [...p.querySelectorAll('.original .satz')]));
  const originalKnopf = steuerung.children[1];
  const wahl = h('div', { class: 'schalter-gruppe', role: 'group', 'aria-labelledby': 'ansicht-name' },
    ['nebeneinander', 'abwechselnd', 'leicht'].map((a) => h('button', { type: 'button', class: 'schalter klein', 'data-ansicht': a, 'aria-pressed': String(ansicht === a),
      onclick: async () => { vorlesen.stopp(); ansicht = a; await einstellen({ ansicht: a }); zeigeAnsicht(); } }, icon('haken', 'haken'), t('werk.ansicht.' + a))));
  function zeigeAnsicht() {
    paare.className = 'ansicht-' + ansicht;
    wahl.querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.ansicht === ansicht)));
    if (originalKnopf) originalKnopf.hidden = ansicht === 'leicht';
  }

  // Seiten-Bereich mit den Erklärungen. Er ist zu, bis man ihn öffnet. Die App merkt sich, ob er offen war.
  const reiter = [['inhalt', 'werk.inhalt'], ['besonders', 'werk.besonders'], ['woerter', 'werk.woerter'], ['quelle', 'werk.quelle']]
    .filter(([k]) => !w.gesperrt || k === 'quelle');
  const reiterLeiste = h('div', { class: 'reiter', role: 'group', 'aria-label': t('werk.reiter') },
    reiter.map(([k, name]) => h('button', { type: 'button', 'data-reiter': k, 'aria-pressed': 'false', onclick: () => waehle(k) }, t(name))));
  const bereich = h('div', { class: 'seite-inhalt' });
  const seite = h('aside', { class: 'seite', id: 'erklaerungen', 'aria-labelledby': 'erklaerungen-titel', hidden: true },
    h('div', { class: 'seite-kopf' }, h('h2', { id: 'erklaerungen-titel' }, t('werk.erklaerungen')),
      h('button', { type: 'button', class: 'klein', onclick: () => oeffne(false) }, t('werk.erklaerungen.zu'))),
    reiterLeiste, bereich);
  const seiteKnopf = h('button', { type: 'button', class: 'schalter', id: 'erklaerungen-knopf', 'aria-expanded': 'false', 'aria-controls': 'erklaerungen',
    onclick: () => oeffne(seite.hidden) }, icon('haken', 'haken'), icon('wort'), t('werk.erklaerungen'));
  const raum = spaltenWennPlatz(h('div', { class: 'lese-raum' }), 52);
  // Ein Link direkt zu einer Erklärung öffnet den Bereich nur dieses Mal (merken = false).
  function oeffne(an, k, merken = true) {
    seite.hidden = !an;
    raum.classList.toggle('mit-seite', an);
    seiteKnopf.setAttribute('aria-expanded', String(an));
    if (merken && !!EIN.erklaerungen !== an) { EIN.erklaerungen = an; api('einstellungen_speichern', { werte: { erklaerungen: an } }).catch(() => {}); }
    if (an) waehle(k || reiterLeiste.querySelector('[aria-pressed="true"]')?.dataset.reiter || reiter[0][0]);
  }
  function waehle(k) {
    if (vorlesen.knopf && bereich.contains(vorlesen.knopf)) vorlesen.stopp();
    reiterLeiste.querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.reiter === k)));
    ({ inhalt: reiterInhalt, besonders: reiterBesonders, woerter: reiterWoerter, quelle: reiterQuelle })[k]();
  }
  const beigabe = (art, titel) => {
    const kasten = h('div', { class: 'erklaerung' }, absaetze(w.beigaben[art] || ''));
    return [h('h3', {}, t(titel)), h('div', { class: 'reihe' }, vorleseKnopf(t('werk.vorlesen'), () => [...kasten.querySelectorAll('.satz')], 'klein')), kasten];
  };
  function reiterInhalt() { bereich.replaceChildren(...beigabe('inhaltsangabe', 'werk.inhaltsangabe')); }
  function reiterBesonders() {
    bereich.replaceChildren(...beigabe('besonderheiten', 'werk.besonderheiten'), ...beigabe('hintergrund', 'werk.hintergrund'),
      h('h3', {}, t('werk.autor')), h('p', {}, h('strong', {}, `${w.autor_name} (${w.autor_geboren}–${w.autor_gestorben})`)), h('div', { class: 'erklaerung' }, absaetze(w.autor_leicht || '')));
  }
  function reiterWoerter() {
    bereich.replaceChildren(h('h3', {}, t('werk.woerter')), h('p', {}, t('werk.woerter.einleitung')),
      // Karten: das schwere Wort groß, darunter die Erklärung. Das Bild links ist nur Schmuck.
      h('dl', { class: 'wort-liste' }, w.woerter.map((x) => h('div', { class: 'wort-karte' },
        h('span', { class: 'blase' }, icon(SYMBOLE[x.symbol] ? x.symbol : 'wort')),
        h('div', {}, h('dt', {}, zeige(x.wort)), h('dd', {}, saetze(x.erklaerung)))))));
  }
  function reiterQuelle() {
    const q = w.quelle || {};
    bereich.replaceChildren(
      h('h3', {}, t('werk.wer')), statusKasten(w.status),
      h('p', {}, t('werk.urheber', { urheber: w.ue_urheber })),
      (w.pruefungen || []).length ? h('ul', {}, w.pruefungen.map((p) => h('li', {}, t('werk.pruefung', { wer: p.wer || '', rolle: p.rolle || '', datum: p.datum || '' })))) : h('p', {}, t('werk.pruefung.keine')),
      h('p', {}, t('werk.lizenz', { lizenz: w.ue_lizenz })),
      h('h3', {}, t('werk.quelle.titel')),
      h('p', {}, t('werk.quelle.name', { name: q.name || '' })), h('p', {}, t('werk.quelle.vorlage', { vorlage: q.vorlage || '' })),
      h('p', {}, t('werk.quelle.lizenz', { lizenz: q.lizenz || '' })), h('p', {}, t('werk.quelle.abruf', { abruf: q.abruf || '' })),
      h('p', { style: 'overflow-wrap: anywhere' }, t('werk.quelle.link', { url: q.url || '' })),
      w.auszug ? h('p', {}, w.auszug_hinweis || t('werk.auszug')) : null,
      h('p', { class: 'leise' }, t('werk.paket', { paket: w.paket, version: w.paket_version })));
  }

  raum.append(h('div', { class: 'lese-text' }, h('h2', { class: 'unsichtbar' }, t('werk.text')),
    w.auszug ? h('p', { class: 'leise' }, w.auszug_hinweis || t('werk.auszug')) : null,
    paare,
    w.gesperrt ? sperrKasten(t('sperre.werk.titel'), t('sperre.werk.text')) : null), seite);
  m.replaceChildren(
    h('div', { class: 'werk-kopf' }, h('h1', {}, zeige(w.titel)),
      h('p', { class: 'werk-meta' }, `${w.autor_name}, ${w.jahr} · ${w.gattung}`, ' ', schild(w.status), w.gesperrt ? h('span', { class: 'probe-marke' }, icon('schloss'), t('bib.marke.probe')) : null),
      seiteKnopf),
    h('div', { class: 'leiste lese-leiste' }, steuerung,
      h('div', { class: 'ansicht-wahl' }, h('span', { class: 'filter-name', id: 'ansicht-name' }, t('werk.ansicht.kurz')), wahl),
      vorlesen.verfuegbar() ? null : h('p', { class: 'leise vorlesen-fehlt' }, t('werk.vorlesen.fehlt'))),
    raum);
  zeigeAnsicht();
  if (abschnitt === 'ueber') oeffne(true, 'quelle', false);
  else if (abschnitt === 'inhaltsangabe') oeffne(true, 'inhalt', false);
  // Im schmalen Fenster stünde der Bereich über dem Text. Dort öffnet er sich nur auf Klick, nicht von selbst.
  else if (EIN.erklaerungen && m.clientWidth >= 55 * (parseFloat(getComputedStyle(m).fontSize) || 16)) oeffne(true, null, false);
  if (abschnitt && !['ueber', 'inhaltsangabe', 'nurtext'].includes(abschnitt)) { const ziel = $('#ab-' + CSS.escape(abschnitt), paare); if (ziel) { ziel.classList.add('gewaehlt'); route.fokus = [m, ziel, { block: 'center' }]; } }
}

// ---------- Seite: Eigener Text ----------
// Unter dem neuen Text: die gespeicherten Texte. Oben ein Sprung-Link dorthin.
async function eigeneListeAnhaengen() {
  const m = main();
  try {
    const liste = await api('eigene_liste');
    if (!liste.length) return;
    m.append(h('section', { id: 'eigene-liste', 'aria-labelledby': 'eigene-liste-titel' },
      h('h2', { id: 'eigene-liste-titel' }, t('eigen.liste')),
      h('ul', { class: 'treffer' }, liste.map((x) => h('li', {}, h('a', { href: '#/eigen/' + x.id }, x.titel || t('eigen.ohne.titel')), ' ', schild(x.status))))));
    $('h1', m)?.after(h('p', {}, h('a', { href: '#eigene-liste', onclick: (ev) => { ev.preventDefault(); const z = $('#eigene-liste-titel'); z.setAttribute('tabindex', '-1'); z.scrollIntoView(); z.focus(); } }, t('eigen.liste.sprung', { n: liste.length }))));
  } catch { /* ohne Liste geht die Seite trotzdem */ }
}

// Vorschlag für den Titel: der erste Satz, höchstens etwa 60 Zeichen, an einer Wort-Grenze gekürzt.
function ersterSatz(text) {
  const satz = (text || '').trim().split(/(?<=[.!?:])\s|\n/)[0].trim();
  if (satz.length <= 60) return satz;
  return satz.slice(0, 60).replace(/\s+\S*$/, '') + ' …';
}

// Seite „Mein Text“: eine Arbeits-Fläche. Links Ihr Text, rechts die Leichte Sprache.
// Feste Plätze: „Datei öffnen“ oben links, „Übersetzen“ unten links, „Speichern“ unten rechts.
// Das Ergebnis heißt deutlich „Entwurf vom Computer“. So sieht es nicht aus wie geprüfte Leichte Sprache.
function seiteMeinText() {
  let textart = 'auto';
  let ergebnis = null;
  let gross = false;
  const hier = location.hash;
  const feld = h('textarea', { id: 's-text', 'aria-describedby': 's-text-info', spellcheck: 'true' });
  const ablage = h('div', { class: 'ablage leer', 'data-text': t('start.ue.loslassen') }, feld,
    h('span', { class: 'ablage-hinweis', 'aria-hidden': 'true' }, [['stift', 'start.ue.schreiben'], ['kopieren', 'start.ue.einfuegen'], ['ordner', 'start.ue.ziehen']].map(([s, k]) => h('span', { class: 'ablage-weg' }, icon(s), t(k)))));
  const umfang = h('span', { class: 'pille', id: 's-text-info', hidden: true });
  const meldung = h('div', { 'aria-live': 'polite' });
  function zaehle() {
    const woerter = feld.value.trim() ? feld.value.trim().split(/\s+/).length : 0;
    umfang.hidden = !woerter;
    umfang.textContent = t('start.ue.umfang', { w: woerter, z: feld.value.split('\n').length });
    ablage.classList.toggle('leer', !feld.value);
  }
  feld.addEventListener('input', zaehle);
  // Datei in das Feld ziehen. Oder mit dem Knopf „Datei öffnen“ wählen: Das ist der gleiche Weg mit dem Fenster von Windows.
  ablage.addEventListener('dragover', (e) => { e.preventDefault(); ablage.classList.add('ueber'); });
  ablage.addEventListener('dragleave', () => ablage.classList.remove('ueber'));
  ablage.addEventListener('drop', async (e) => {
    ablage.classList.remove('ueber');
    const datei = e.dataTransfer?.files?.[0];
    e.preventDefault();
    if (!datei) { const text = e.dataTransfer?.getData('text/plain'); if (text) feld.value = text; zaehle(); feld.focus(); return; }
    await dateiLesen(datei);
  });
  async function dateiLesen(datei) {
    meldung.replaceChildren(h('p', {}, t('start.ue.pdf')));
    try { feld.value = await dateiAlsText(datei); zaehle(); meldung.replaceChildren(); feld.focus(); ansage(t('eigen.datei.ok', { name: datei.name })); }
    catch (err) { meldung.replaceChildren(h('div', { class: 'kasten warnung', role: 'alert' }, h('p', {}, String(err.message || err)))); }
  }
  const dateiFeld = h('input', { type: 'file', id: 's-datei', hidden: true, tabindex: '-1', accept: '.txt,.md,.pdf,.docx,.odt,text/plain,application/pdf', onchange: async (e) => { if (e.target.files[0]) await dateiLesen(e.target.files[0]); e.target.value = ''; } });
  const dateiKnopf = h('button', { type: 'button', id: 's-datei-knopf', onclick: () => dateiFeld.click() }, icon('ordner'), t('eigen.datei.oeffnen'));
  const knopf = h('button', { type: 'button', class: 'haupt gross', id: 's-start', onclick: uebersetzen }, icon('stift'), t('eigen.uebersetzen'));
  const frei = freiZeile();
  frei.classList.add('kompakt');

  // Rechte Seite: Ergebnis und die Knöpfe dazu. Ohne Ergebnis sind die Knöpfe gesperrt, aber an ihrem Platz.
  const inhalt = h('div', { class: 'flaeche-inhalt ergebnis-inhalt' });
  const speicherMeldung = h('div', { class: 'fuss-meldung', 'aria-live': 'polite' });
  const vorlese = vorleseKnopf(t('werk.vorlesen'), () => [...inhalt.querySelectorAll('.ergebnis-text .satz')], 'klein');
  const kopieren = h('button', { type: 'button', onclick: () => kopiereText(ergebnis.leicht, speicherMeldung) }, t('eigen.kopieren'));
  const bearbeiten = h('button', { type: 'button', onclick: () => {
    entwurf = { titel: '', textsorte: ergebnis.textsorte, original: ergebnis.original, leicht: ergebnis.leicht, glossar: [], status: 'maschinell', modell: '', pruefer: '' };
    location.hash = '#/eigen/bearbeiten';
  } }, t('eigen.bearbeiten'));
  const speichern = h('button', { type: 'button', class: 'haupt', onclick: () => speichernFenster(ergebnis.leicht, ergebnis.original, speicherMeldung) }, t('allg.speichern'));
  const grossKnopf = h('button', { type: 'button', class: 'schalter klein', 'aria-pressed': 'false', onclick: () => {
    gross = !gross; grossKnopf.setAttribute('aria-pressed', String(gross)); $('.ergebnis-text', inhalt)?.classList.toggle('gross-text', gross);
  } }, icon('haken', 'haken'), t('eigen.gross'));
  const grossOrt = h('div', { class: 'schalter-gruppe', hidden: true }, grossKnopf);
  function knoepfe(an) {
    for (const k of [kopieren, bearbeiten, speichern]) k.disabled = !an;
    vorlese.disabled = !an || !vorlesen.verfuegbar();
    grossOrt.hidden = !an;
  }
  function leer() {
    inhalt.replaceChildren(h('div', { class: 'leer-hinweis' }, h('p', {}, h('strong', {}, t('eigen.leer.1'))), h('p', {}, t('eigen.leer.2'))));
  }

  async function uebersetzen() {
    vorlesen.stopp();
    meldung.replaceChildren(); speicherMeldung.replaceChildren();
    const text = feld.value.trim();
    if (!text) { meldung.replaceChildren(h('div', { class: 'kasten warnung' }, h('p', {}, t('start.ue.leer')))); feld.focus(); return; }
    ergebnis = null; knoepfe(false); inhalt.replaceChildren();
    const textsorte = textsorteFuer(textart, text);
    await versuche(inhalt, async () => {
      const stand = await uebersetzungLaufen({ ort: inhalt, knopf, text, textsorte, weiter: () => location.hash === hier, frei });
      if (!stand || stand.zustand === 'laeuft') return;
      if (!stand.stuecke.length) { inhalt.replaceChildren(h('p', {}, h('strong', {}, t('eigen.abgebrochen')))); return; }
      zeigeErgebnis(stand, text, textsorte);
    });
  }
  function zeigeErgebnis(stand, original, textsorte) {
    const stuecke = stand.stuecke;
    const leicht = stuecke.map((x) => x.leicht).join('\n\n');
    ergebnis = { original, textsorte, leicht };
    const woerter = leicht.replaceAll('**', '').trim().split(/\s+/).length;
    const pruefung = h('p', { class: 'leise' });
    api('regeln_pruefen', { text: leicht, glossar: [] }).then((b) => { pruefung.textContent = t('start.ue.pruefung', { v: b.verstoesse, h: b.befunde.length - b.verstoesse }); }).catch(() => {});
    // Mehrere Teile: zu jedem Teil kann man das Original aufklappen. So kann man Teil für Teil prüfen.
    const text = h('div', { class: 'ergebnis-text' + (gross ? ' gross-text' : '') }, stuecke.length === 1 ? absaetze(stuecke[0].leicht)
      : stuecke.map((x, i) => h('section', { class: 'teil', 'aria-label': t('start.ue.stueck', { n: i + 1 }) },
        h('p', { class: 'teil-name' }, t('start.ue.stueck', { n: i + 1 })), absaetze(x.leicht),
        h('details', { class: 'teil-original' }, h('summary', {}, t('eigen.teil.original', { n: i + 1 })), h('div', { class: 'text' }, saetze(x.original))))));
    inhalt.replaceChildren(h('p', { class: 'entwurf-hinweis' }, h('strong', {}, t('eigen.entwurf')), ' ', t('status.maschinell.lang')),
      stand.zustand === 'fertig' ? null : h('p', {}, h('strong', {}, t('eigen.abgebrochen'))),
      text,
      h('div', { class: 'ergebnis-ende' }, h('span', { class: 'pille' }, t(stuecke.length === 1 ? 'start.ue.ergebnis.umfang.1' : 'start.ue.ergebnis.umfang', { n: stuecke.length, w: woerter })), pruefung));
    knoepfe(true);
    inhalt.scrollTop = 0;
    $('#s-ergebnis').focus();
  }

  const arbeit = spaltenWennPlatz(h('div', { class: 'arbeit' },
    h('section', { class: 'flaeche', 'aria-labelledby': 's-titel-1' },
      h('div', { class: 'flaeche-kopf' }, h('h2', { id: 's-titel-1' }, h('span', { class: 'schritt-nr', 'aria-hidden': 'true' }, '1'), h('label', { for: 's-text' }, t('eigen.feld.original'))), dateiKnopf, dateiFeld),
      h('div', { class: 'flaeche-inhalt' }, ablage, h('p', { class: 'feld-umfang' }, umfang), meldung),
      h('div', { class: 'flaeche-fuss' }, knopf, frei)),
    h('section', { class: 'flaeche flaeche-ergebnis', 'aria-labelledby': 's-ergebnis' },
      h('div', { class: 'flaeche-kopf' }, h('h2', { id: 's-ergebnis', tabindex: '-1' }, h('span', { class: 'schritt-nr', 'aria-hidden': 'true' }, '2'), t('eigen.ergebnis.titel')),
        h('div', { class: 'kopf-knoepfe' }, h('div', { class: 'reihe' }, vorlese), grossOrt)),
      inhalt,
      h('div', { class: 'flaeche-fuss' }, h('div', { class: 'reihe' }, kopieren, bearbeiten, speichern), speicherMeldung))));
  leer(); knoepfe(false);
  main().replaceChildren(h('div', { class: 'seiten-kopf arbeit-leiste' }, h('h1', { id: 'eigen-titel' }, t('eigen.titel')), textartWahl('s-art', textart, (k) => { textart = k; })),
    arbeit,
    h('p', { class: 'arbeit-mehr' }, h('a', { href: '#/eigen/werkzeuge' }, t('start.ue.mehr'))));
}

async function seiteEigen(id) {
  const m = main();
  // 'bearbeiten': Das Ergebnis von „Mein Text“ wird hier weiter bearbeitet. Es steht schon in `entwurf`.
  if (id === 'neu' || (id === 'bearbeiten' && !entwurf)) entwurf = { titel: '', textsorte: 'auto', original: '', leicht: '', glossar: [], status: 'maschinell', modell: '', pruefer: '' };
  else if (id !== 'bearbeiten') {
    try { entwurf = await api('eigener_text', { id: Number(id) }); entwurf.glossar = JSON.parse(entwurf.glossar || '[]'); } catch (e) { m.replaceChildren(fehlerKasten(e)); return; }
  }
  const e = entwurf;
  const feldTitel = h('input', { type: 'text', id: 'e-titel', value: e.titel, size: 40, 'aria-describedby': 'e-titel-hilfe' });
  const feldText = h('textarea', { id: 'e-text', rows: 10, value: e.original });
  const woerter = h('div', { id: 'e-woerter' });
  const lauf = h('div', { id: 'e-lauf', 'aria-live': 'polite' });
  const ergebnis = h('div', { id: 'e-ergebnis' });

  let wortNummer = 0;
  function wortZeile(schwer = '', leicht = '') {
    const n = ++wortNummer;
    const z = h('div', { class: 'feld wort-zeile' },
      h('div', {}, h('label', { for: 'ws-' + n }, t('eigen.woerter.schwer')), h('input', { type: 'text', id: 'ws-' + n, class: 'w-schwer', value: schwer })),
      h('div', {}, h('label', { for: 'wl-' + n }, t('eigen.woerter.leicht')), h('input', { type: 'text', id: 'wl-' + n, class: 'w-leicht', value: leicht })),
      h('button', { type: 'button', class: 'klein', onclick: () => z.remove() }, t('eigen.woerter.weg', { n })));
    woerter.append(z);
    return z;
  }
  const glossar = () => [...woerter.querySelectorAll('.wort-zeile')].map((z) => ({ schwer: $('.w-schwer', z).value.trim(), leicht: $('.w-leicht', z).value.trim() })).filter((x) => x.schwer && x.leicht);
  const lies = () => { e.titel = feldTitel.value; e.original = feldText.value; e.textsorte = $('input[name="e-art"]:checked', m).value; e.glossar = glossar(); };
  e.glossar.forEach((x) => wortZeile(x.schwer, x.leicht));

  async function uebersetzen() {
    lies(); vorlesen.stopp();
    lauf.replaceChildren(); ergebnis.replaceChildren();
    await versuche(lauf, async () => {
      const stand = await uebersetzungLaufen({ ort: lauf, knopf, text: e.original, textsorte: textsorteFuer(e.textsorte, e.original), glossar: e.glossar, weiter: () => location.hash.startsWith('#/eigen'), frei });
      if (!stand || stand.zustand === 'laeuft') return;
      lauf.replaceChildren(h('p', {}, h('strong', {}, t(stand.zustand === 'fertig' ? 'eigen.fertig' : 'eigen.abgebrochen'))));
      if (stand.stuecke.length) {
        e.leicht = stand.stuecke.map((x) => x.leicht).join('\n\n');
        e.modell = stand.modell; e.status = 'maschinell'; e.pruefer = '';
        zeigeErgebnis();
        $('#e-ergebnis-titel').focus();
      } else zeigeErgebnis();
    });
  }

  function zeigeErgebnis() {
    if (!e.leicht) { ergebnis.replaceChildren(h('div', { class: 'leer-hinweis' }, h('p', {}, h('strong', {}, t('eigen.leer.1'))), h('p', {}, t('eigen.leer.2')))); return; }
    const feld = h('textarea', { id: 'e-leicht', rows: Math.min(30, e.leicht.split('\n').length + 2), value: e.leicht });
    const pruefung = h('div', { id: 'e-pruefung', 'aria-live': 'polite' });
    const vorschau = h('div', { class: 'kasten', id: 'e-vorschau' });
    const zeigeVorschau = () => vorschau.replaceChildren(...absaetze(feld.value));
    const status = (wert) => h('label', { class: 'wahl' }, h('input', { type: 'radio', name: 'e-status', value: wert, checked: e.status === wert, onchange: () => { e.status = wert; pruefer.hidden = wert !== 'geprueft'; schildOrt.replaceChildren(statusKasten(wert)); } }), t('eigen.status.' + wert));
    const feldPruefer = h('input', { type: 'text', id: 'e-pruefer', value: e.pruefer, size: 40 });
    const pruefer = h('div', { hidden: e.status !== 'geprueft' }, h('label', { for: 'e-pruefer' }, t('eigen.pruefer')), feldPruefer);
    const schildOrt = h('div', {}, statusKasten(e.status));
    async function pruefe() {
      await versuche(pruefung, async () => {
        const b = await api('regeln_pruefen', { text: feld.value, glossar: glossar() });
        const gruppe = (stufe, titel) => { const l = b.befunde.filter((x) => x.stufe === stufe); return l.length ? [h('p', {}, h('strong', {}, t(titel, { n: l.length }))), h('ul', { class: 'befunde' }, l.map((x) => h('li', {}, t('eigen.pruefung.zeile', x), ' ', x.hinweis)))] : []; };
        pruefung.replaceChildren(h('h3', {}, t('eigen.pruefung')), h('p', {}, t('eigen.pruefung.zahlen', { saetze: b.saetze, schnitt: String(b.woerter_pro_satz).replace('.', ','), laengster: b.laengster_satz })),
          ...(b.verstoesse ? gruppe('verstoss', 'eigen.pruefung.verstoesse') : [h('div', { class: 'kasten gut' }, h('p', {}, t('eigen.pruefung.gut')))]), ...gruppe('hinweis', 'eigen.pruefung.hinweise'));
      });
    }
    async function speichern() {
      lies(); e.leicht = feld.value; e.pruefer = feldPruefer.value;
      if (!e.titel.trim()) { e.titel = ersterSatz(e.original); feldTitel.value = e.titel; }
      await versuche(ergebnis, async () => {
        const r = await api('eigener_speichern', { text: { ...e, glossar: JSON.stringify(e.glossar) } });
        e.id = r.id; ansage(t('allg.gespeichert'));
        history.replaceState(null, '', '#/eigen/' + r.id);
        meldung.textContent = t('allg.gespeichert');
      });
    }
    const meldung = h('span', { role: 'status' });
    feld.addEventListener('input', () => { zeigeVorschau(); if (e.status === 'maschinell') { e.status = 'bearbeitet'; $('input[name="e-status"][value="bearbeitet"]', ergebnis).checked = true; schildOrt.replaceChildren(statusKasten('bearbeitet')); } });
    ergebnis.replaceChildren(schildOrt,
      h('div', { class: 'reihe' }, vorleseKnopf(t('werk.vorlesen'), () => [...vorschau.querySelectorAll('.satz')]),
        h('button', { type: 'button', onclick: () => kopiereText(feld.value, ergebnis) }, t('eigen.kopieren'))),
      vorschau, h('label', { for: 'e-leicht' }, t('eigen.ergebnis.feld')), feld,
      h('div', { class: 'reihe' }, h('button', { type: 'button', onclick: pruefe }, t('eigen.pruefen'))), pruefung,
      h('details', {}, h('summary', {}, h('strong', {}, t('eigen.liste.fragen'))), h('p', {}, t('eigen.liste.fragen.hilfe')),
        [1, 2, 3, 4, 5, 6, 7, 8].map((i) => h('label', { class: 'wahl' }, h('input', { type: 'checkbox' }), t('eigen.frage.' + i)))),
      h('fieldset', {}, h('legend', {}, t('eigen.status')), status('maschinell'), status('bearbeitet'), status('geprueft'), pruefer),
      // Titel erst beim Speichern. Vorschlag: der Anfang vom Text.
      h('label', { for: 'e-titel' }, t('eigen.feld.titel')), h('p', { class: 'leise', id: 'e-titel-hilfe' }, t('eigen.feld.titel.hilfe')), feldTitel,
      h('div', { class: 'reihe speichern-reihe' }, h('button', { type: 'button', class: 'haupt', onclick: speichern }, icon('pfeil_unten'), t('allg.speichern')), meldung,
        e.id ? h('button', { type: 'button', onclick: async () => { if (await dialog(t('eigen.loeschen.frage'), [], [[t('allg.ja'), true], [t('allg.nein'), false, true]])) { await api('eigener_loeschen', { id: e.id }); location.hash = '#/eigen'; } } }, t('allg.loeschen')) : null));
    if (!feldTitel.value.trim()) feldTitel.value = ersterSatz(feldText.value);
    zeigeVorschau();
    pruefe();
  }

  // Wie „Mein Text“: links das Original mit Textart und Wörter-Liste, rechts die Leichte Sprache mit Prüfen und Speichern.
  const knopf = h('button', { type: 'button', class: 'haupt', id: 'e-start', onclick: uebersetzen }, icon('stift'), t(e.leicht ? 'eigen.neu.uebersetzen' : 'eigen.uebersetzen'));
  const frei = freiZeile();
  m.replaceChildren(h('div', { class: 'seiten-kopf' }, h('h1', {}, id === 'neu' ? t('eigen.neu') : id === 'bearbeiten' ? t('eigen.bearbeiten') : e.titel)),
    h('p', { class: 'entwurf-hinweis' }, t('eigen.warnung')),
    spaltenWennPlatz(h('div', { class: 'arbeit arbeit-lang' },
      h('section', { class: 'flaeche', 'aria-labelledby': 'e-titel-1' },
        h('div', { class: 'flaeche-kopf' }, h('h2', { id: 'e-titel-1' }, h('span', { class: 'schritt-nr', 'aria-hidden': 'true' }, '1'), h('label', { for: 'e-text' }, t('eigen.feld.original')))),
        h('div', { class: 'flaeche-inhalt' }, feldText,
          textartWahl('e-art', TEXTARTEN.includes(e.textsorte) ? e.textsorte : 'auto'),
          h('h3', {}, t('eigen.woerter.titel')), h('p', {}, t('eigen.schritt2.hilfe')), woerter,
          h('div', { class: 'reihe' },
            h('button', { type: 'button', onclick: async () => { const da = glossar().map((x) => x.schwer.toLowerCase()); for (const wort of await api('schwere_woerter', { text: feldText.value })) if (!da.includes(wort.toLowerCase())) wortZeile(wort, ''); } }, t('eigen.woerter.suchen')),
            h('button', { type: 'button', onclick: () => $('input', wortZeile()).focus() }, t('eigen.woerter.dazu')))),
        h('div', { class: 'flaeche-fuss' }, knopf, frei)),
      h('section', { class: 'flaeche flaeche-ergebnis', 'aria-labelledby': 'e-ergebnis-titel' },
        h('div', { class: 'flaeche-kopf' }, h('h2', { id: 'e-ergebnis-titel', tabindex: '-1' }, h('span', { class: 'schritt-nr', 'aria-hidden': 'true' }, '2'), t('eigen.ergebnis.titel'))),
        h('div', { class: 'flaeche-inhalt' }, lauf, ergebnis)))));
  zeigeErgebnis();
}

// ---------- Seite: Einstellungen ----------
async function seiteEinstellungen(sprung) {
  const m = main();
  const radio = (name, wert, text, aktuell, fn) => h('label', { class: 'wahl' }, h('input', { type: 'radio', name, value: wert, checked: String(aktuell) === String(wert), onchange: () => fn(wert) }), text);
  const schriftText = h('p', { id: 'schrift-wert', role: 'status' }, t('ein.schrift.wert', { n: EIN.schrift }));
  const schrift = async (d) => { await einstellen({ schrift: Math.min(300, Math.max(100, (EIN.schrift || 100) + d)) }); schriftText.textContent = t('ein.schrift.wert', { n: EIN.schrift }); };
  const modellOrt = h('div', { id: 'modell-ort' });
  const paketOrt = h('div', { id: 'paket-ort' });
  const paketMeldung = h('div', { id: 'paket-meldung', 'aria-live': 'polite' });

  const stimmenOrt = h('div', { id: 'stimmen-ort' });
  async function zeigeStimmen() {
    await versuche(stimmenOrt, async () => {
      const d = await api('stimmen');
      START.stimmen = d;
      const laden = d.laden || {};
      const laeuft = laden.zustand === 'laeuft' || laden.zustand === 'pruefen';
      const gewaehlt = vorlesen.piper() || '';
      const zeile = (id, name, art, extra) => h('div', { class: 'stimme-zeile' },
        h('label', { class: 'wahl' }, h('input', { type: 'radio', name: 'stimme', value: id, checked: gewaehlt === id, disabled: extra.gesperrt,
          onchange: async () => { await einstellen({ stimme: id }); zeigeStimmen(); } }),
          h('span', {}, h('strong', {}, name), h('br'), h('span', { class: 'leise' }, art))), extra.knopf || null);
      stimmenOrt.replaceChildren(
        h('fieldset', {}, h('legend', {}, t('ein.stimme')),
          zeile('', t('ein.stimme.system'), t('ein.stimme.system.hilfe'), {}),
          d.stimmen.map((x) => zeile(x.id, x.name, t('ein.stimme.' + x.art) + ' · ' + (x.vorhanden ? t('ein.stimme.da') : t('ein.stimme.fehlt', { mb: Math.round(x.groesse / 1e6) })), {
            gesperrt: !x.vorhanden || !d.programm,
            knopf: !d.programm ? null : x.vorhanden
              ? h('button', { type: 'button', class: 'klein', onclick: async () => {
                  if (!(await dialog(t('ein.stimme.entfernen.frage', { name: x.name }), [], [[t('allg.ja'), true], [t('allg.nein'), false, true]]))) return;
                  if (EIN.stimme === x.id) await einstellen({ stimme: '' });
                  await versuche(stimmenOrt, () => api('stimme_entfernen', { id: x.id })); zeigeStimmen();
                } }, t('ein.stimme.entfernen', { name: x.name }))
              : h('button', { type: 'button', disabled: laeuft, onclick: async () => { await versuche(stimmenOrt, () => api('stimme_laden', { id: x.id })); zeigeStimmen(); } },
                  icon('pfeil_unten'), t('ein.stimme.laden', { name: x.name, mb: Math.round(x.groesse / 1e6) })),
          }))),
        d.programm ? null : h('p', { class: 'kasten' }, t('ein.stimme.ohne.programm')),
        laden.zustand === 'laeuft' ? h('div', { class: 'kasten', role: 'status' }, h('p', {}, t('ein.stimme.laedt', { mb: Math.round(laden.geladen / 1e6), gesamt: Math.round(laden.gesamt / 1e6) })),
          h('progress', { max: laden.gesamt, value: laden.geladen, 'aria-label': t('ein.stimme.laedt.kurz') })) : null,
        laden.zustand === 'pruefen' ? h('p', { role: 'status' }, t('ein.stimme.prueft')) : null,
        laden.zustand === 'fehler' ? h('div', { class: 'kasten fehler', role: 'alert' }, h('p', { class: 'fehler-text' }, laden.fehler)) : null,
        d.programm ? h('p', { class: 'leise' }, t('ein.stimme.laden.hinweis')) : null);
      vorleseKnoepfePruefen();
      if (laeuft) setTimeout(() => { if (location.hash.startsWith('#/einstellungen')) zeigeStimmen(); }, 1200);
    });
  }

  async function zeigeModelle() {
    await versuche(modellOrt, async () => {
      const d = await api('modelle');
      const laden = d.laden || {};
      const teile = laden.zustand === 'laeuft' || laden.zustand === 'pruefen' ? {} : await api('modell_teile');
      modellOrt.replaceChildren(
        teile.id ? h('div', { class: 'kasten gut' }, h('p', {}, t('modell.teile.gefunden', { name: teile.name, ordner: teile.ordner })),
          h('button', { type: 'button', class: 'haupt', onclick: async () => { await versuche(modellOrt, () => api('modell_teile_einbauen')); zeigeModelle(); } }, t('modell.teile.einbauen'))) : null,
        d.programm ? null : h('div', { class: 'kasten warnung' }, h('p', {}, t('eigen.programm.fehlt'))),
        laden.zustand === 'laeuft' ? h('div', { class: 'kasten' }, h('p', {}, t('ein.modell.laedt', { mb: Math.round(laden.geladen / 1e6), gesamt: Math.round(laden.gesamt / 1e6) })), h('progress', { max: laden.gesamt, value: laden.geladen })) : null,
        laden.zustand === 'pruefen' ? h('p', {}, t('ein.modell.prueft')) : null,
        laden.zustand === 'fehler' ? h('div', { class: 'kasten fehler' }, h('p', { class: 'fehler-text' }, laden.fehler)) : null,
        ...d.modelle.map((x) => h('div', { class: 'kasten' },
          h('h4', {}, x.name, ' ', x.empfohlen ? h('span', { class: 'schild' }, t('ein.modell.empfohlen')) : null),
          h('p', {}, t('ein.modell.daten', { gb: (x.groesse / 1e9).toFixed(1).replace('.', ','), ram: String(x.ram_gb).replace('.', ','), lizenz: x.lizenz, hersteller: x.hersteller })),
          h('p', {}, h('strong', {}, t(x.vorhanden ? 'ein.modell.da' : 'ein.modell.fehlt')), x.id === d.gewaehlt && x.vorhanden ? ' ' + t('ein.modell.gewaehlt') : ''),
          h('div', { class: 'reihe' },
            x.vorhanden && x.id !== d.gewaehlt ? h('button', { type: 'button', onclick: async () => { await einstellen({ modell: x.id }); zeigeModelle(); } }, t('ein.modell.waehlen', { name: x.name })) : null,
            x.vorhanden ? null : h('button', { type: 'button', disabled: laden.zustand === 'laeuft', onclick: async () => { await versuche(modellOrt, () => api('modell_laden', { id: x.id })); zeigeModelle(); } }, t('ein.modell.laden', { name: x.name })),
            x.vorhanden ? null : h('button', { type: 'button', onclick: async () => {
              const pfad = TAURI ? await TAURI.invoke('datei_waehlen', { art: 'modell' }) : prompt(t('ein.modell.pfad'));
              if (pfad) { await versuche(modellOrt, async () => { await api('modell_importieren', { pfad, id: x.id }); ansage(t('ein.modell.fertig')); }); zeigeModelle(); }
            } }, t('ein.modell.importieren'))))),
        h('p', { class: 'leise' }, t('ein.modell.laden.hinweis')), h('p', { class: 'leise', style: 'overflow-wrap: anywhere' }, t('ein.modell.ordner', { ordner: d.ordner })));
      if (laden.zustand === 'laeuft' || laden.zustand === 'pruefen') setTimeout(() => { if (location.hash.startsWith('#/einstellungen')) zeigeModelle(); }, 1500);
    });
  }
  function zeigePakete() {
    paketOrt.replaceChildren(h('ul', { class: 'paket-liste' }, START.update.pakete.map((p) => h('li', {},
      h('span', { class: 'blase' }, icon(p.typ === 'modell' ? 'zahnrad' : 'buch')),
      h('span', {}, h('strong', {}, t('ein.pakete.typ.' + (p.typ === 'modell' ? 'modell' : 'inhalt'))), h('br'), h('span', { class: 'leise' }, t('ein.pakete.zeile', p)))))));
  }
  async function nachInstallation(r) {
    START.update = r.stand; START.hat_inhalt = true;
    paketMeldung.replaceChildren(h('div', { class: 'kasten gut' }, h('p', {}, r.schon_installiert ? t('ein.pakete.schon') : t('ein.pakete.ok', r))));
    ansage(r.schon_installiert ? t('ein.pakete.schon') : t('ein.pakete.ok', r));
    zeigePakete(); meldungen(); zeigeModelle();
    if (START.update.konflikte.length) konflikteKlaeren();
  }
  const programmMeldung = h('div', { 'aria-live': 'polite' });
  const dateiFeld = h('input', { type: 'file', id: 'paket-datei', hidden: true, tabindex: '-1', accept: '.lspaket,.zip', onchange: async (e) => {
    const datei = e.target.files[0];
    if (!datei) return;
    paketMeldung.replaceChildren();
    await versuche(paketMeldung, async () => {
      const bytes = new Uint8Array(await datei.arrayBuffer());
      let bin = ''; for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
      await nachInstallation(await api('paket_installieren_daten', { name: datei.name, base64: btoa(bin) }));
    });
    e.target.value = '';
  } });
  async function imInternetSuchen() {
    paketMeldung.replaceChildren(h('p', {}, t('allg.laedt')));
    try {
      const neu = await api('update_suchen');
      paketMeldung.replaceChildren(neu.length ? h('ul', {}, neu.map((p) => h('li', {}, t('ein.pakete.neu', p), ' ', p.beschreibung || '', ' ',
        h('button', { type: 'button', onclick: async () => { paketMeldung.replaceChildren(h('p', {}, t('allg.laedt'))); await versuche(paketMeldung, async () => nachInstallation(await api('update_laden', { name: p.name }))); } }, t('ein.pakete.holen', p))))) : h('p', {}, t('ein.pakete.keine')));
    } catch (e) { paketMeldung.replaceChildren(fehlerKasten(e)); }
  }

  // Lizenz-Schlüssel für die volle Bibliothek. Die App prüft ihn ohne Internet.
  const lizenzOrt = h('div', { class: 'kasten', 'aria-live': 'polite' });
  function zeigeLizenz(stand, meldung) {
    START.lizenz = stand;
    if (stand.aktiv) {
      lizenzOrt.replaceChildren(meldung || '', h('p', { class: 'schloss-offen' }, h('strong', {}, t('lizenz.aktiv'))), h('p', {}, t('lizenz.nr', { nr: stand.nr })),
        h('div', { class: 'reihe' }, h('button', { type: 'button', class: 'klein', onclick: async () => {
          if (!(await dialog(t('lizenz.entfernen.frage'), [], [[t('allg.ja'), true], [t('allg.nein'), false, true]]))) return;
          zeigeLizenz(await api('lizenz_entfernen'));
        } }, t('lizenz.entfernen'))));
      return;
    }
    const feld = h('textarea', { id: 'lizenz-feld', rows: 3, spellcheck: 'false', autocomplete: 'off', placeholder: 'KD1-…' });
    const fehler = h('div', {});
    lizenzOrt.replaceChildren(h('p', {}, t('lizenz.hilfe')),
      h('label', { for: 'lizenz-feld' }, t('lizenz.feld')), feld, fehler,
      h('div', { class: 'reihe' }, h('button', { type: 'button', class: 'haupt', id: 'lizenz-los', onclick: async () => {
        fehler.replaceChildren();
        if (!feld.value.trim()) { fehler.replaceChildren(h('div', { class: 'kasten warnung', role: 'alert' }, h('p', {}, t('lizenz.leer')))); feld.focus(); return; }
        try {
          const neu = await api('lizenz_eingeben', { schluessel: feld.value });
          zeigeLizenz(neu, h('div', { class: 'kasten gut' }, h('p', {}, t('lizenz.ok'))));
          ansage(t('lizenz.ok'));
        } catch (e) { fehler.replaceChildren(h('div', { class: 'kasten warnung', role: 'alert' }, h('p', {}, String(e.message || e)))); feld.focus(); }
      } }, icon('schloss'), t('lizenz.knopf'))));
  }

  // „Kann ich jetzt übersetzen?“ Eine klare Antwort. Wenn nein: was ist zu tun?
  const uebersetzenOrt = h('div', { id: 'uebersetzen-ort' });
  async function zeigeUebersetzen() {
    await versuche(uebersetzenOrt, async () => {
      const [d, u] = await Promise.all([api('modelle'), api('uebersetzungen')]);
      START.uebersetzungen = u;
      const m = d.modelle.find((x) => x.id === d.gewaehlt);
      const laden = d.laden || {};
      // Das Sprach-Modell lädt gerade: Fortschritt zeigen. Nicht darauf warten, damit die Seite fertig wird.
      if (d.programm && (laden.zustand === 'laeuft' || laden.zustand === 'pruefen')) {
        const ort = h('div');
        uebersetzenOrt.replaceChildren(h('h3', {}, t('ein.ue.frage')), ort);
        modellBereit(ort).then(() => { if (uebersetzenOrt.isConnected) zeigeUebersetzen(); }, (e) => ort.append(fehlerKasten(e)));
        return;
      }
      let art = 'gut', antwort = t('ein.ue.ja'), zeilen = [t('ein.ue.ja.text')], knoepfe = [];
      if (!d.programm) { art = 'warnung'; antwort = t('ein.ue.nein'); zeilen = [t('ein.ue.programm')]; }
      else if (!m?.vorhanden) {
        art = 'warnung'; antwort = t('ein.ue.nein');
        zeilen = [t('ein.ue.modell.fehlt', { gb: ((m?.groesse || 0) / 1e9).toFixed(1).replace('.', ',') }), t('ein.ue.modell.einmal')];
        knoepfe = [h('button', { type: 'button', class: 'haupt', id: 'modell-jetzt', onclick: async () => {
          const ort = h('div');
          uebersetzenOrt.replaceChildren(h('h3', {}, t('ein.ue.frage')), ort);
          try { await modellBereit(ort); } catch (e) { ort.append(fehlerKasten(e)); return; }
          if (uebersetzenOrt.isConnected) { zeigeUebersetzen(); zeigeModelle(); }
        } }, icon('pfeil_unten'), t('ein.ue.modell.laden')),
        h('a', { href: '#/einstellungen/modell' }, t('ein.ue.usb'))];
      } else if (!u.unbegrenzt && u.rest === 0) {
        art = 'warnung'; antwort = t('ein.ue.nein'); zeilen = [t('ein.ue.aufgebraucht')];
        knoepfe = [h('a', { class: 'knopf haupt', href: '#/einstellungen/lizenz' }, icon('schloss'), t('sperre.knopf'))];
      } else zeilen.push(u.unbegrenzt ? t('ein.ue.unbegrenzt') : t(u.rest === 1 ? 'frei.rest.1' : 'frei.rest', { n: u.rest, g: u.grenze }));
      uebersetzenOrt.replaceChildren(h('div', { class: 'kasten antwort ' + art },
        h('h3', {}, t('ein.ue.frage')),
        h('p', { class: 'antwort-zeile' }, icon(art === 'gut' ? 'haken' : 'hinweis'), h('strong', {}, antwort)),
        zeilen.map((z) => h('p', {}, z)),
        knoepfe.length ? h('div', { class: 'reihe' }, knoepfe) : null));
    });
  }

  const bereich = (id, titel, ...inhalt) => h('section', { class: 'ein-bereich', 'aria-labelledby': id }, h('h2', { id, tabindex: '-1' }, t(titel)), ...inhalt);
  const karte = (titel, ...inhalt) => h('section', { class: 'kasten' }, h('h3', {}, t(titel)), ...inhalt);
  const gruppe = (legende, ...inhalt) => h('fieldset', {}, h('legend', {}, t(legende)), ...inhalt);
  const probe = h('div', { hidden: true }, saetze(t('ein.probe.text')));

  m.replaceChildren(h('h1', {}, t('ein.titel')),
    // Sprung-Links zu den Bereichen. Sie sehen aus wie Links, nicht wie Knöpfe.
    h('nav', { class: 'sprung-leiste', 'aria-label': t('ein.bereiche') }, h('span', { class: 'filter-name' }, t('ein.bereiche')),
      [['lesen', 'ein.lesen'], ['vorlesen', 'ein.vorlesen'], ['uebersetzen', 'ein.ue'], ['lizenz', 'lizenz.titel'], ['technik', 'ein.technik']]
        .map(([id, name]) => h('a', { href: '#/einstellungen/' + id }, t(name)))),

    // 1. Lesen: Schrift, Zeilen, Farben, Trennung. Das braucht man am häufigsten.
    bereich('lesen', 'ein.lesen', h('div', { class: 'karten-reihe breit' },
      karte('ein.schrift', h('div', { class: 'reihe' },
        h('button', { type: 'button', id: 'schrift-kleiner', onclick: () => schrift(-25) }, 'A−  ', t('ein.schrift.kleiner')),
        h('button', { type: 'button', id: 'schrift-groesser', onclick: () => schrift(25) }, 'A+  ', t('ein.schrift.groesser'))), schriftText),
      gruppe('ein.farben', ['hell', 'dunkel', 'kontrast'].map((k) => radio('kontrast', k, t('ein.farben.' + k), EIN.kontrast, (w) => einstellen({ kontrast: w })))),
      gruppe('ein.zeile', [1.5, 1.8, 2.1].map((z) => radio('zeile', z, t('ein.zeile.' + z), EIN.zeilenabstand, (w) => einstellen({ zeilenabstand: w })))),
      gruppe('ein.trennung', ['bindestrich', 'mediopunkt'].map((k) => radio('trennung', k, t('ein.trennung.' + k), EIN.trennung, (w) => einstellen({ trennung: w })))))),

    // 2. Vorlesen: Stimme, Art, Tempo. „Probe hören“ ist die Haupt-Aktion.
    bereich('vorlesen', 'ein.vorlesen', h('div', { class: 'karten-reihe breit' },
      stimmenOrt,
      h('div', { class: 'stapel' },
        gruppe('ein.art', ['sachlich', 'erzaehlend', 'dichterisch'].map((k) =>
          h('label', { class: 'wahl' }, h('input', { type: 'radio', name: 'vorleseart', value: k, checked: (EIN.vorleseart || 'sachlich') === k, onchange: () => einstellen({ vorleseart: k }) }),
            h('span', {}, h('strong', {}, t('ein.art.' + k)), h('br'), h('span', { class: 'leise' }, t('ein.art.' + k + '.hilfe')))))),
        gruppe('ein.tempo', [0.7, 1, 1.3].map((k) => radio('tempo', k, t('ein.tempo.' + k), EIN.tempo, (w) => einstellen({ tempo: w })))))),
      h('div', { class: 'reihe' }, vorleseKnopf(t('ein.probe'), () => [...probe.querySelectorAll('.satz')], 'haupt'), probe)),

    // 3. Übersetzen: nur die Antwort. Die Einzelheiten zum Sprach-Modell stehen unten bei Technik.
    bereich('uebersetzen', 'ein.ue', uebersetzenOrt),

    // 4. Vollversion
    bereich('lizenz', 'lizenz.titel', lizenzOrt),

    // 5. Technik: Updates, Pakete, Sprach-Modelle, Version. Eigener Bereich, ruhiger gestaltet.
    h('section', { class: 'ein-bereich technik', 'aria-labelledby': 'technik' },
      h('h2', { id: 'technik', tabindex: '-1' }, t('ein.technik')), h('p', {}, t('ein.technik.hilfe')),
      h('h3', { id: 'pakete', tabindex: '-1' }, t('ein.pakete')), h('p', {}, t('ein.pakete.hilfe')),
      h('div', { class: 'karten-reihe' },
        h('section', { class: 'kasten', 'aria-labelledby': 'pakete-upd' }, h('h4', { id: 'pakete-upd' }, t('ein.pakete.updates')),
          h('p', {}, t('ein.pakete.internet.hinweis')),
          h('div', { class: 'reihe' }, h('button', { type: 'button', id: 'update-suchen', onclick: imInternetSuchen }, icon('lupe'), t('ein.pakete.internet'))),
          h('label', { class: 'wahl' }, h('input', { type: 'checkbox', id: 'auto-update', checked: !!EIN.auto_update, onchange: (e) => einstellen({ auto_update: e.target.checked }) }), t('ein.pakete.auto')),
          paketMeldung),
        h('section', { class: 'kasten', 'aria-labelledby': 'pakete-datei' }, h('h4', { id: 'pakete-datei' }, t('ein.pakete.datei')),
          h('p', {}, t('ein.pakete.datei.hilfe')),
          h('div', { class: 'reihe' }, h('button', { type: 'button', onclick: () => dateiFeld.click() }, icon('ordner'), t('ein.pakete.datei.feld')), dateiFeld)),
        TAURI ? h('section', { class: 'kasten', 'aria-labelledby': 'programm-upd' }, h('h4', { id: 'programm-upd' }, t('prog.titel')),
          h('p', {}, t('prog.hilfe')),
          h('div', { class: 'reihe' }, h('button', { type: 'button', id: 'programm-suchen', onclick: async () => {
            programmMeldung.replaceChildren(h('p', {}, t('allg.laedt')));
            try { const u = await programmUpdateSuchen(); programmMeldung.replaceChildren(u ? programmUpdateKasten(u) : h('p', {}, t('prog.keine', { version: START.app_version }))); }
            catch (e) { programmMeldung.replaceChildren(fehlerKasten(e)); }
          } }, icon('lupe'), t('prog.suchen'))),
          programmMeldung) : '',
        h('section', { class: 'kasten', 'aria-labelledby': 'pakete-da' }, h('h4', { id: 'pakete-da' }, t('ein.pakete.da')), paketOrt)),
      h('h3', { id: 'modell', tabindex: '-1' }, t('ein.modell')), h('p', {}, t('ein.modell.hilfe')), modellOrt,
      h('h3', {}, t('ein.daten')), h('p', {}, t('ein.daten.text')), h('p', { class: 'leise' }, t('ein.version', { version: START.app_version }))));
  zeigeLizenz(START.lizenz || { aktiv: false });
  zeigePakete();
  await Promise.all([zeigeStimmen(), zeigeModelle(), zeigeUebersetzen()]);
  // Sprung zu einem Bereich: Fokus und Scrollen macht zeigeSeite() am Ende (route.fokus).
  const ziel = sprung && $('#' + CSS.escape(sprung));
  if (ziel) route.fokus = [sprung === 'lizenz' && !START.lizenz?.aktiv ? $('#lizenz-feld') : ziel, ziel];
}

// ---------- Seite: Hilfe ----------
function seiteHilfe() {
  const kasten = h('div', {}, TEXTE['hilfe.inhalt'].map(([titel, zeilen]) => [h('h2', {}, titel), h('p', {}, zeilen.map((z) => h('span', { class: 'satz' }, z)))]));
  main().replaceChildren(h('h1', {}, t('hilfe.titel')), h('div', { class: 'reihe' }, vorleseKnopf(t('werk.vorlesen'), () => [...kasten.querySelectorAll('h2, .satz')])), kasten);
}

// ---------- Navigation ----------
const NAV = [['#/', 'nav.bibliothek', 'buch'], ['#/eigen', 'nav.eigen', 'stift'], ['#/einstellungen', 'nav.einstellungen', 'zahnrad'], ['#/hilfe', 'nav.hilfe', 'hilfe']];
// Seitenwechsel laufen nacheinander. So kann ein langsamer Wechsel keinen späteren überschreiben.
function route() { return (route.kette = (route.kette || Promise.resolve()).then(zeigeSeite, zeigeSeite)); }
// Beim Scrollen: Unten links ein mitlaufender Knopf „Zurück“, unten rechts „Nach oben“.
// Sie erscheinen erst, wenn der „Zurück“-Knopf oben nicht mehr zu sehen ist. So muss man nicht weit hoch-scrollen.
let schwebeBeobachter = null;
function schwebeKnoepfe(oben, ziel, text) {
  schwebeBeobachter?.disconnect(); schwebeBeobachter = null;
  $('#schwebe')?.remove();
  if (!oben || !window.IntersectionObserver) return;
  const leiste = h('div', { id: 'schwebe', class: 'schwebe', hidden: true },
    h('a', { class: 'knopf zurueck schwebe-zurueck', href: ziel }, icon('pfeil_links'), text),
    h('button', { type: 'button', class: 'schwebe-oben', onclick: () => {
      window.scrollTo({ top: 0, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
      oben.focus({ preventScroll: true });
    } }, icon('pfeil_oben'), t('allg.nach.oben')));
  document.body.append(leiste);
  schwebeBeobachter = new IntersectionObserver(([e]) => { leiste.hidden = e.isIntersecting; });
  schwebeBeobachter.observe(oben);
}

async function zeigeSeite() {
  vorlesen.stopp();
  route.fokus = null;
  const [, seite = '', a, b] = (location.hash || '#/').slice(1).split('/').map(decodeURIComponent);
  const aktiv = seite === 'werk' ? '#/' : '#/' + seite;
  document.querySelectorAll('#haupt-nav a').forEach((l) => (l.getAttribute('href') === aktiv ? l.setAttribute('aria-current', 'page') : l.removeAttribute('aria-current')));
  if (seite === 'werk' && a) await seiteWerk(a, b);
  // „Mein Text“ öffnet gleich das Feld für einen neuen Text. Die gespeicherten Texte stehen darunter.
  // 'werkzeuge': alle Werkzeuge (Wörter-Liste, Regel-Prüfung, Speichern). 'bearbeiten': ein Ergebnis weiter bearbeiten.
  else if (seite === 'eigen' && a === 'werkzeuge') await seiteEigen('neu');
  else if (seite === 'eigen' && a && a !== 'neu') await seiteEigen(a);
  else if (seite === 'eigen') { seiteMeinText(); await eigeneListeAnhaengen(); }
  else if (seite === 'einstellungen') await seiteEinstellungen(a);
  else if (seite === 'hilfe') seiteHilfe();
  else if (seite === 'start') seiteStart();
  else await seiteBibliothek();
  // Jede Seite außer dem Start hat oben links einen Weg zurück. Er führt eine Ebene nach oben und sagt, wohin.
  if (seite !== 'start') {
    const [ziel, name] = seite === 'werk' && a ? ['#/', 'zurueck.bibliothek'] : seite === 'eigen' && a && a !== 'neu' ? ['#/eigen', 'zurueck.eigen'] : ['#/start', 'zurueck.start'];
    const oben = h('a', { class: 'knopf zurueck', href: ziel }, icon('pfeil_links'), t(name));
    main().prepend(oben);
    schwebeKnoepfe(oben, ziel, t(name));
  } else schwebeKnoepfe(null);
  const titel = $('h1', main());
  document.title = (titel && !$('.name', titel) ? titel.textContent + ' – ' : '') + t('app.name');
  // Neue Seite: Fokus auf den Inhalt, nach oben scrollen. Will die Seite zu einer Stelle springen, steht das in route.fokus.
  // Erst der Fokus (ohne Scrollen), dann das Scrollen. Sonst bricht der Fokus das weiche Scrollen ab.
  const [fokus, stelle, wie] = route.fokus || [];
  route.fokus = null;
  if (stelle) { fokus.focus({ preventScroll: true }); stelle.scrollIntoView(wie); }
  else if (route.schon) { main().focus(); window.scrollTo(0, 0); }
  route.schon = true;
}

async function start() {
  try {
    START = await api('start');
    EIN = START.einstellungen;
    TEXTE = await (await fetch(`sprachen/${EIN.sprache || 'de-LS'}.json`)).json();
  } catch (e) { main().replaceChildren(h('p', {}, 'Die App kann nicht starten: ' + (e.message || e))); return; }
  einstellungenAnwenden();
  $('#sprung').textContent = t('app.sprung');
  $('#app-name').replaceChildren(h('a', { href: '#/start', title: t('nav.start') }, h('span', { class: 'logo' }, icon('buch')), appName()));
  $('#haupt-nav').setAttribute('aria-label', t('nav.name'));
  $('#haupt-nav').replaceChildren(...NAV.map(([ziel, name, s]) => h('a', { class: 'knopf', href: ziel }, icon(s), t(name))));
  window.speechSynthesis?.getVoices(); // Stimmen laden an
  meldungen();
  if (!location.hash) history.replaceState(null, '', '#/start'); // Beim Öffnen der App kommt zuerst die Start-Seite.
  window.addEventListener('hashchange', route);
  await route();
  if (START.update.konflikte.length) konflikteKlaeren();
  if (EIN.auto_update) {
    api('update_suchen').then((neu) => {
      if (!neu.length) return;
      $('#meldungen').append(h('div', { class: 'kasten gut', role: 'status', style: 'margin: 1rem' }, h('p', {}, h('strong', {}, t('upd.neu', { n: neu.length }))),
        h('a', { class: 'knopf haupt', href: '#/einstellungen/pakete' }, t('upd.neu.zeigen'))));
    }).catch(() => {}); // ohne Internet: still bleiben
    programmUpdateSuchen().then((u) => {
      if (!u) return;
      $('#meldungen').append(h('div', { style: 'margin: 1rem' }, programmUpdateKasten(u)));
    }).catch(() => {}); // ohne Internet: still bleiben
  }
}
start();
