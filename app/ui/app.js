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
  gross: 'M2.5 18l3.5-9 3.5 9M3.8 15h4.4M12 18l5-13 5 13M13.9 13.5h6.2',
  stopp: 'M7 7h10v10H7z',
  kopieren: 'M9 9h11v11H9zM5 15H4V4h11v1',
  ordner: 'M3 6.5A1.5 1.5 0 0 1 4.5 5H9l2 2.5h8.5A1.5 1.5 0 0 1 21 9v9.5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5z',
  haus: 'M3 11l9-7 9 7M5 9.5V20h5v-6h4v6h5V9.5',
  herz: 'M12 20s-8-4.8-8-10.5A4.5 4.5 0 0 1 12 7a4.5 4.5 0 0 1 8 2.5C20 15.2 12 20 12 20z',
  aufklappen: 'M6 9l6 6 6-6',
  spalten: 'M3 4h7.5v16H3zM13.5 4H21v16h-7.5zM5.5 8.5h2.5M5.5 12h2.5M16 8.5h2.5M16 12h2.5',
  haken: 'M5 12.5l4.5 4.5L19 7.5',
  hinweis: 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20zM12 7v6.5M12 16.8v.01',
  einkauf: 'M2.5 3.5h2.2l2.5 11.6a2 2 0 0 0 2 1.6h8.1a2 2 0 0 0 2-1.5L21 7.5H6M9.5 20.5h.01M17.5 20.5h.01',
  brief: 'M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM3.5 6.5l8.5 6.5 8.5-6.5',
};
function icon(name, klasse = '') {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', '0 0 24 24'); svg.setAttribute('class', 'icon' + (klasse ? ' ' + klasse : '')); svg.setAttribute('aria-hidden', 'true'); svg.setAttribute('focusable', 'false');
  const p = document.createElementNS(ns, 'path'); p.setAttribute('d', SYMBOLE[name]); svg.append(p);
  return svg;
}
// Arten von Texten für die Kacheln in der Bibliothek. Es sind die gleichen Arten wie bei „Text vereinfachen“:
// Geschichte, Gedicht und Lied. Jede Gattung gehört zu einer Art. Die Ode ist ein Gesang, darum steht sie bei „Lied“.
// Unbekannte Gattungen und Sach-Texte (zum Beispiel das Grundgesetz) kommen zu „Geschichte“.
const ARTEN = [['alle', 'alle', null],
  ['geschichte', 'geschichte', ['Erzählung', 'Novelle', 'Märchen', 'Fabel', 'Sage', 'Roman', 'Drama', 'Tragödie', 'Komödie', 'Schauspiel', 'Brief', 'Tagebuch', 'Sachtext', 'Bericht', 'Essay', 'Rede', 'Gesetz']],
  ['gedicht', 'feder', ['Gedicht', 'Hymne', 'Ballade']],
  ['lied', 'feder', ['Lied', 'Ode']]];
const artVon = (gattung) => (ARTEN.find(([, , g]) => g?.includes(gattung)) || ARTEN[1])[0];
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

// ---------- Links nach außen: Kaufen und Kontakt ----------
// Die Adressen nach außen stehen nur hier, sonst nirgends im Programm.
// `kaufen`: die Bestell-Seite (zum Beispiel bei Digistore24). `kontakt`: die E-Mail-Adresse für Fragen.
const LINKS = {
  kaufen: 'https://www.digistore24.com/product/780943', // Digistore24, Produkt 780943 (wie auf der Verkaufsseite)
  kontakt: 'yhistory.org@gmail.com',
};
// Ein Link, der den Browser oder das E-Mail-Programm öffnet. In der App über den Befehl `link_oeffnen` (nur https und mailto).
// Im Entwicklungs-Browser in einem neuen Tab.
function linkNachAussen(url, klasse, ...inhalt) {
  return h('a', { href: url, class: klasse, target: '_blank', rel: 'noopener', onclick: (e) => {
    if (!TAURI) return;
    e.preventDefault();
    TAURI.invoke('link_oeffnen', { url }).catch((f) => ansage(String(f.message || f)));
  } }, ...inhalt);
}
const kaufLink = (klasse = 'knopf haupt') => linkNachAussen(LINKS.kaufen, klasse, icon('einkauf'), t('kauf.knopf'));
const kontaktLink = (klasse) => linkNachAussen('mailto:' + LINKS.kontakt, klasse, LINKS.kontakt);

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
  desktopLayout();
}
function desktopLayout() {
  const schrift = parseFloat(getComputedStyle(document.documentElement).fontSize);
  document.body.classList.toggle('desktop', window.innerWidth >= 64 * schrift);
}
window.addEventListener('resize', desktopLayout);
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
// Gelöschte oder fehlende Texte kommen aus der Liste „Zuletzt benutzt“.
function vergissZuletzt(art, id) {
  const liste = (EIN.zuletzt || []).filter((x) => !(x.art === art && String(x.id) === String(id)));
  if (liste.length === (EIN.zuletzt || []).length) return;
  EIN.zuletzt = liste;
  api('einstellungen_speichern', { werte: { zuletzt: liste } }).catch(() => {});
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
    if (knopf) { knopf.setAttribute('aria-pressed', 'true'); knopf.beschrifte(true); }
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
    if (this.knopf) { this.knopf.setAttribute('aria-pressed', 'false'); this.knopf.beschrifte(false); }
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
  document.querySelectorAll('.text-kopf.liest').forEach((e) => { e.classList.remove('liest'); kopfHoehe(e); });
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
  // Kopf über dem Text: Die Knöpfe bleiben neben ihrer Überschrift. Die Zeile steht darunter über die ganze Breite (CSS: „liest“).
  const ort = knopf?.closest('.vorlese-steuerung, .reihe');
  if (ort?.classList.contains('text-kopf')) { ort.classList.add('liest'); ort.append(zeile); kopfHoehe(ort); }
  else if (ort) ort.after(zeile);
}

// Der Kopf über dem Text bleibt beim Scrollen oben stehen. Ist er sehr hoch (große Schrift, schmales Fenster, viele Stimmen),
// würde er den Text verdecken. Dann scrollt er mit (CSS: .hoch).
// In der Leseansicht laufen noch mehr Leisten mit. Dann prüft leistenPruefen() alle zusammen (siehe leistenMitlaufen).
function kopfHoehe(kopf = $('.text-kopf')) {
  if (leistenPruefen?.()) return;
  if (kopf) kopf.classList.toggle('hoch', kopf.offsetHeight > window.innerHeight * 0.3);
}
window.addEventListener('resize', () => kopfHoehe());

// ---------- Mitlaufende Leisten in der Leseansicht ----------
// Beim Lesen bleiben oben stehen: die Leiste mit der Ansicht und den Erklärungen, darunter der Kopf mit „Vorlesen“.
// So kann man an jeder Stelle im Text die Ansicht wechseln. Oben ist die Leiste dann etwas flacher (CSS: .klebt).
// „Zurück zur Bibliothek“ und „Nach oben“ laufen auch mit: im breiten Fenster unten in der Seiten-Leiste, sonst unten im Fenster.
// Zusammen bedecken die Leisten höchstens die Hälfte vom Fenster. Was nicht passt (sehr große Schrift, niedriges Fenster),
// steht wie früher an seinem Platz und scrollt mit: zuerst der Kopf mit „Vorlesen“, dann die Leiste unten, zuletzt die Leiste oben.
// Nur beim Vorlesen bleibt der Kopf zuerst stehen. Dann kann man das Vorlesen immer beenden.
let leistenPruefen = null;
// Sofort scrollen, ohne weiches Scrollen (html hat sonst „scroll-behavior: smooth“). Für das Halten der Lese-Stelle.
function springe(um) {
  const stil = document.documentElement.style, vorher = stil.scrollBehavior;
  stil.scrollBehavior = 'auto';
  window.scrollBy(0, um);
  stil.scrollBehavior = vorher;
}
function leistenMitlaufen(leiste, marke, kopf) {
  let oben = false;     // Die Seite ist so weit gescrollt, dass die Leiste oben am Fenster steht.
  let ganz = 0, flach = 0, laeuft = false;
  // Flacher heißt: kleiner. Damit der Text darunter dabei nicht springt, wächst der Abstand unter der Leiste um genau so viel.
  const setze = () => {
    const an = laeuft && oben;
    leiste.classList.toggle('klebt', an);
    leiste.style.marginBottom = an ? `calc(.4rem + ${ganz - flach}px)` : '';
  };
  leistenPruefen = () => {
    if (!leiste.isConnected) { leistenPruefen = null; return false; }
    const fenster = window.innerHeight, wurzel = document.documentElement, unten = $('#schwebe'), hoehe = (e) => e.getBoundingClientRect().height;
    let platz = fenster * 0.5;
    // Beim Vorlesen hat der Kopf mit „Vorlesen beenden“ Vorrang. Sonst kommt er zuletzt.
    const kopfH = hoehe(kopf), kopfPasst = kopfH <= fenster * 0.3, kopfZuerst = kopfPasst && kopf.classList.contains('liest');
    if (kopfZuerst) platz -= kopfH;
    leiste.style.marginBottom = '';
    leiste.classList.remove('klebt', 'steht'); ganz = hoehe(leiste);
    leiste.classList.add('klebt'); flach = hoehe(leiste);
    laeuft = flach <= Math.min(fenster * 0.35, platz);
    if (laeuft) platz -= flach;
    leiste.classList.toggle('steht', !laeuft);
    setze();
    let untenH = 0;
    if (unten) {
      unten.classList.add('mitlaufend');
      const breit = document.body.classList.contains('desktop');
      const h = hoehe(unten);
      // Breit: in der Seiten-Leiste, nicht über dem Text. Sonst: über dem Text, darum nur, wenn sie flach genug ist.
      const passt = breit ? h <= fenster * 0.4 : h <= Math.min(fenster * 0.15, platz);
      unten.classList.toggle('mitlaufend', passt);
      if (passt && !breit) { untenH = h; platz -= h; }
      wurzel.style.setProperty('--schwebe-h', (passt ? h : 0) + 'px');
    }
    kopf.classList.toggle('hoch', !(kopfZuerst || (kopfPasst && kopfH <= platz)));
    wurzel.style.setProperty('--leiste-h', (laeuft ? flach : 0) + 'px');
    wurzel.style.setProperty('--kopf-h', (kopf.classList.contains('hoch') ? 0 : kopfH) + 'px');
    wurzel.style.setProperty('--unten-h', untenH + 'px');
    return true;
  };
  // Die Marke steht direkt über der Leiste. Ist sie aus dem Fenster gescrollt, steht die Leiste oben.
  if (window.IntersectionObserver) new IntersectionObserver(([e]) => { oben = !e.isIntersecting && e.boundingClientRect.top < 0; setze(); }).observe(marke);
  leistenPruefen();
}

// `kurz`: Der Knopf steht neben einem Schild mit dem Namen (z. B. „Übersetzung in Leichte Sprache“). Dann steht auf dem Knopf
// nur „Vorlesen“, mit Lautsprecher. Bildschirm-Leser hören immer den ganzen Namen. Ohne Platz für das Schild zeigt der Knopf den ganzen Namen (CSS).
function vorleseKnopf(text, holeElemente, klasse = '', kurz = '') {
  const k = h('button', { type: 'button', class: klasse, 'aria-pressed': 'false', 'data-text': text,
    onclick: () => (!vorlesen.verfuegbar() ? keineStimme(k) : vorlesen.laeuft && vorlesen.knopf === k ? vorlesen.stopp() : vorlesen.liste(holeElemente(), k)) });
  k.beschrifte = (laeuft) => {
    const name = laeuft ? t('werk.stopp') : text;
    if (!kurz) { k.textContent = name; return; }
    // Kurz neben dem Schild. Der ganze Name steht da, wenn kein Schild zu sehen ist oder wenn das Vorlesen läuft (CSS).
    k.setAttribute('aria-label', name);
    k.replaceChildren(icon(laeuft ? 'stopp' : 'lautsprecher'), h('span', { class: 'kurz' }, kurz), h('span', { class: 'lang' }, name));
  };
  k.beschrifte(false);
  return k;
}
// Kopf über dem Text: zu jeder Spalte ihr Name als Schild und ihr Knopf „Vorlesen“. So sieht man, welcher Text vorgelesen wird.
// `holePaare()` gibt [[Original-Sätze, Sätze in Leichter Sprache], …] zurück. `holeOriginal()`: welche Original-Sätze vorgelesen werden.
// Die Schilder sind nur für das Auge: Jeder Abschnitt nennt die Spalten noch einmal, und die Knöpfe tragen den ganzen Namen.
function textKopf(holePaare, holeOriginal) {
  const zelle = (klasse, schild, name, knopf) => h('div', { class: 'kopf-zelle ' + klasse }, h('p', { class: 'kopf-schild', 'aria-hidden': 'true' }, h('span', { class: schild }, name)), knopf);
  return h('div', { class: 'text-kopf vorlese-steuerung' },
    zelle('kopf-o', 'kopf-original', t('werk.original.kurz'), vorleseKnopf(t('werk.vorlesen.original'), holeOriginal, 'klein', t('werk.vorlesen'))),
    // Das Schild hat zwei Längen. Bei wenig Platz („eng“) steht nur „Leichte Sprache“ da.
    zelle('kopf-l', 'kopf-leicht', t('werk.leicht.kurz'),
      vorleseKnopf(t('werk.vorlesen.leicht'), () => holePaare().flatMap(([, l]) => l), 'haupt klein', t('werk.vorlesen'))));
}
// Ohne Stimme auf dem Computer: Die Knöpfe „Vorlesen“ bleiben frei. Erst der Klick zeigt den Hinweis, unter dem Knopf.
// Vorher stand der Hinweis immer über dem Text. Ohne ihn beginnt der Text weiter oben.
function keineStimme(knopf) {
  $('#vorlesen-fehlt')?.remove();
  const p = h('p', { id: 'vorlesen-fehlt', class: 'leise vorlesen-fehlt' }, t('werk.vorlesen.fehlt'), ' ', h('a', { href: '#/einstellungen/vorlesen' }, t('werk.vorlesen.fehlt.link')));
  const ort = knopf.closest('.vorlese-steuerung, .reihe');
  if (ort?.classList.contains('text-kopf')) { ort.append(p); kopfHoehe(ort); } else (ort || knopf).after(p);
  ansage(t('werk.vorlesen.fehlt'));
}
// Nach einem Wechsel der Stimme: Ist jetzt eine Stimme da, verschwindet der Hinweis.
function vorleseKnoepfePruefen() { if (vorlesen.verfuegbar()) $('#vorlesen-fehlt')?.remove(); }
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
// Der Name der App. „Deutsch“ ist hervorgehoben. Bildschirm-Leser lesen die Wörter ohne „Punkt“.
// Darunter klein der Untertitel „Klassik“.
function appName() {
  const [erstes, ...rest] = t('app.name').split('.').map((x) => x.trim()).filter(Boolean);
  const unter = t('app.untertitel');
  // Nach dem Punkt steht ein Leerzeichen. Dort darf die Zeile umbrechen (große Schrift, schmales Fenster).
  return h('span', { class: 'name' }, h('span', { class: 'unsichtbar' }, [erstes, ...rest, unter].join(' ')),
    h('span', { 'aria-hidden': 'true' }, h('span', { class: 'name-deutsch' }, erstes), ...rest.flatMap((x) => ['. ', x]), t('app.name').trim().endsWith('.') ? '.' : ''),
    h('span', { 'aria-hidden': 'true', class: 'untertitel' }, unter));
}

// Start-Seite: zwei klare Wege (einen Text lesen, einen eigenen Text vereinfachen) und die zuletzt benutzten Texte.
function seiteStart() {
  const weg = (href, symbol, titel, text) => h('a', { class: 'weg-karte', href },
    h('span', { class: 'blase' }, icon(symbol)),
    h('span', { class: 'weg-text' }, h('span', { class: 'weg-titel' }, t(titel)), h('span', { class: 'weg-hilfe' }, t(text))),
    icon('pfeil_rechts', 'weg-pfeil'));
  const zuletzt = (EIN.zuletzt || []).filter((x) => x && x.id && (x.art === 'werk' || x.art === 'eigen'));
  main().replaceChildren(h('div', { class: 'start start-text' },
    h('h1', { class: 'start-name' }, appName()),
    h('p', { class: 'motto' }, t('app.motto')),
    h('h2', { class: 'start-frage' }, t('start.frage')),
    h('div', { class: 'wege' },
      weg('#/', 'buch', 'start.weg.lesen', 'start.weg.lesen.text'),
      weg('#/eigen', 'stift', 'start.weg.eigen', 'start.weg.eigen.text')),
    h('h2', {}, t('start.zuletzt')),
    zuletzt.length
      ? h('ul', { class: 'zuletzt' }, zuletzt.map((x) => h('li', {}, h('a', { href: x.art === 'werk' ? '#/werk/' + x.id : '#/texte/' + x.id },
          h('span', { class: 'blase' }, icon(x.art === 'werk' ? 'buch' : 'stift')),
          h('span', { class: 'zuletzt-text' }, h('span', { class: 'zuletzt-titel' }, zeige(x.titel || t('eigen.ohne.titel'))),
            h('span', { class: 'leise' }, x.art === 'werk' ? x.autor || '' : t('start.zuletzt.eigen')))))))
      : h('p', { class: 'leise' }, t('start.zuletzt.leer')),
    schnellText()));
}

// Auf der Start-Seite: „Mein Text“ ganz klein. Nur das Feld und der Knopf zum Übersetzen.
// Der Knopf öffnet „Mein Text“ mit dem Text. Dort läuft die Übersetzung und dort steht das Ergebnis.
let startEntwurf = '';
function schnellText() {
  const feld = h('textarea', { id: 'start-feld', value: startEntwurf, spellcheck: 'true' });
  const meldung = h('div', { 'aria-live': 'polite' });
  const ablage = textAblage(feld, meldung, () => { startEntwurf = feld.value; if (feld.value.trim()) meldung.replaceChildren(); });
  function los() {
    const text = feld.value.trim();
    if (!text) { meldung.replaceChildren(h('div', { class: 'kasten warnung' }, h('p', {}, t('start.ue.leer')))); feld.focus(); return; }
    startText = text;
    location.hash = '#/eigen';
  }
  // „Datei öffnen“ gibt es auch hier: Nicht jeder kann eine Datei mit der Maus ziehen.
  const dateiFeld = h('input', { type: 'file', id: 'start-datei', hidden: true, tabindex: '-1', accept: '.txt,.md,.pdf,.docx,.odt,text/plain,application/pdf', onchange: async (e) => { if (e.target.files[0]) await ablage.lies(e.target.files[0]); e.target.value = ''; } });
  const dateiKnopf = h('button', { type: 'button', id: 'start-datei-knopf', onclick: () => dateiFeld.click() }, icon('ordner'), t('eigen.datei.oeffnen'));
  return h('section', { class: 'start-schnell', 'aria-labelledby': 'start-schnell-titel' },
    h('h2', { id: 'start-schnell-titel', class: 'start-schnell-titel' }, h('label', { for: 'start-feld' }, t('start.schnell'))),
    h('div', { class: 'flaeche' },
      h('div', { class: 'flaeche-inhalt' }, ablage, meldung),
      h('div', { class: 'flaeche-fuss' },
        h('button', { type: 'button', class: 'haupt', id: 'start-los', 'aria-describedby': 'start-schnell-hilfe', onclick: los }, icon('stift'), t('eigen.uebersetzen')),
        h('p', { class: 'leise', id: 'start-schnell-hilfe' }, t('start.schnell.hilfe')),
        dateiKnopf, dateiFeld)));
}

// Textarten zum Auswählen. Alle sind gleich wichtig. „Weiß nicht“ lässt die App entscheiden.
const TEXTARTEN = ['auto', 'geschichte', 'gedicht', 'lied'];
function siehtAusWieGedicht(text) {
  const zeilen = text.split(/\r?\n/).map((z) => z.trim()).filter(Boolean);
  if (zeilen.length < 4) return false;
  const kurz = zeilen.filter((z) => z.length <= 60).length;
  const schnitt = zeilen.reduce((n, z) => n + z.length, 0) / zeilen.length;
  return kurz / zeilen.length >= 0.8 && schnitt <= 50;
}
function textsorteFuer(art, text) {
  // Gedicht und Geschichte haben eigene Aufträge für das Sprach-Modell. Ein Lied hat Strophen wie ein Gedicht: gleicher Auftrag.
  // „Weiß nicht“ ist Gedicht oder allgemeiner Text.
  // Ältere gespeicherte Texte mit der Art „alltag“ zeigen „Weiß nicht“. Der Kern kennt „alltag“ weiter.
  if (art === 'auto' || !TEXTARTEN.includes(art)) return siehtAusWieGedicht(text) ? 'gedicht' : 'prosa';
  return art === 'lied' ? 'gedicht' : art;
}

// Unter dem Ergebnis: als PDF oder als OpenDocument-Text (.odt) speichern. Das Original kann mit hinein.
// In der App fragt das Fenster „Speichern unter“ nach dem Ort. Im Browser lädt der Browser die Datei herunter.
async function dateiSpeichern(art, leicht, original, meldung, status, titel) {
  meldung.replaceChildren();
  const heute = new Date();
  const datum = heute.toLocaleDateString('de-DE');
  const name = `Leichte-Sprache-${heute.toISOString().slice(0, 10)}.${art}`;
  const daten = { art, titel, leicht: trennung(leicht, EIN.trennung).replaceAll('**', ''),
    original, hinweis: t('export.hinweis', { datum }) + ' ' + t('status.' + status + '.lang') };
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
async function speichernFenster(leicht, original, meldung, status = 'maschinell', titel = t('export.titel')) {
  const mit = h('input', { type: 'checkbox', id: 'export-original', checked: true });
  const art = await dialog(t('export.kopf'), [h('p', {}, t('export.hilfe')),
    h('label', { class: 'wahl', for: 'export-original' }, mit, t('export.mit.original'))],
  [[t('export.pdf'), 'pdf', true], [t('export.odt'), 'odt'], [t('allg.abbrechen'), null]]);
  if (art) await dateiSpeichern(art, leicht, mit.checked ? original : '', meldung, status, titel);
}

// Kasten für gesperrte Texte: Was fehlt, und ein Knopf zum Freischalten.
// Kostenlose Übersetzungen: Zeile „Noch 7 kostenlose Übersetzungen“. Mit Lizenz-Schlüssel ohne Grenze.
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

// Zwei Wege: kaufen (öffnet die Seite zum Kaufen im Internet) oder den Schlüssel eingeben, wenn man schon gekauft hat.
function sperrKasten(titel, text) {
  return h('section', { class: 'kasten sperre', 'aria-label': titel },
    h('span', { class: 'blase' }, icon('schloss')),
    h('div', {}, h('h2', {}, titel), h('p', {}, text), h('p', {}, h('strong', {}, t('kauf.preis'))),
      h('div', { class: 'reihe' }, kaufLink(),
        h('a', { class: 'knopf', href: '#/einstellungen/lizenz' }, icon('schloss'), t('kauf.schluessel')))));
}

// ---------- Eigenen Text übersetzen: gemeinsame Teile ----------
// Datei lesen: Text, PDF, Word und OpenDocument liest der Kern. Er erkennt auch Text im alten Windows-Zeichensatz.
async function dateiAlsText(datei) {
  if (datei.size > 50e6) throw new Error(t('start.ue.gross'));
  const bytes = new Uint8Array(await datei.arrayBuffer());
  let bin = ''; for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return (await api('datei_text', { name: datei.name, base64: btoa(bin) })).text;
}
// ---------- Übersetzung im Hintergrund ----------
// Eine Übersetzung gehört nicht zu einer Seite. Sie läuft weiter, wenn man eine andere Seite öffnet.
// Es gibt höchstens 1 zur gleichen Zeit (wie im Kern). Im Menü steht dann ein kleiner Hinweis mit dem Stand und einem Link.
// `ziel`: die Seite mit dem Ergebnis. `vorher()`: läuft vor dem Link dorthin. `nachher(stand)`: legt das Ergebnis ab,
// auch wenn die Seite gerade nicht offen ist. `erledigt`: Versprechen mit dem letzten Stand, erst nach `nachher`.
let laufend = null;    // die Übersetzung, die gerade läuft
let laufFertig = null; // fertig, aber noch nicht angesehen: { ziel, vorher, entwurf, stand, fehler }
async function uebersetzungStarten({ ort, knopf, text, textsorte, glossar = [], ziel, vorher, nachher }) {
  if (!(await uebersetzenErlaubt(ort))) return null;
  knopf.disabled = true;
  try {
    if (!(await modellBereit(ort))) { knopf.disabled = false; return null; }
    const { auftrag } = await api('uebersetzen_start', { text, textsorte, glossar });
    const l = laufend = { auftrag, ziel, vorher, stand: { zustand: 'laeuft', fertig: 0, gesamt: 0, stuecke: [] }, anzeigen: new Set(), kaesten: new Set(), abbruch: false };
    laufFertig = null;
    l.erledigt = (async () => {
      do {
        await new Promise((r) => setTimeout(r, 700));
        try { l.stand = await api('uebersetzen_stand', { auftrag }); }
        catch (e) { l.stand = { zustand: 'fehler', fehler: String(e.message || e), fertig: 0, gesamt: 0, stuecke: [] }; }
        l.anzeigen.forEach((f) => f());
        laufHinweis();
      } while (l.stand.zustand === 'laeuft');
      nachher(l.stand);
      // Niemand hat das Ende gesehen (die Seite ist zu)? Dann sagt der Hinweis im Menü: fertig.
      if (![...l.kaesten].some((k) => k.isConnected)) laufFertig = { ziel, vorher, entwurf: l.entwurf, stand: l.stand, fehler: l.stand.zustand === 'fehler' };
      laufend = null;
      laufHinweis();
      return l.stand;
    })();
    return l;
  } catch (e) { knopf.disabled = false; throw e; }
}
// Kasten mit dem Fortschritt einer Übersetzung in `ort`. Er bleibt aktuell, solange er auf der Seite steht.
// „Übersetzen abbrechen“: Der Knopf sagt sofort, dass die App abbricht. Der laufende Teil wird noch fertig.
function laufZeigen(ort, l) {
  const balken = h('progress', { max: 1, value: 0, 'aria-label': t('eigen.schritt3') });
  const zeile = h('p', {});
  const knopf = h('button', { type: 'button', onclick: () => {
    if (l.abbruch) return;
    l.abbruch = true; male(); ansage(t('eigen.bricht.ab'));
    api('uebersetzen_abbrechen', { auftrag: l.auftrag }).catch(() => {});
  } }, t('eigen.abbrechen'));
  const kasten = h('div', { class: 'kasten lauf' }, zeile, balken, h('p', { class: 'leise' }, t('eigen.laeuft.dauer')),
    h('p', { class: 'leise' }, t('eigen.laeuft.weg')), knopf);
  function male() {
    const st = l.stand;
    if (st.gesamt) { balken.max = st.gesamt; balken.value = st.fertig; }
    // Schritte im Kern: vorbereiten (Modell laden), verstehen (ganzen Text lesen), uebertragen (Stück für Stück).
    const text = l.abbruch ? t('eigen.bricht.ab') : st.fertig ? t('eigen.laeuft', st)
      : st.schritt === 'verstehen' ? t('eigen.laeuft.verstehen') : st.schritt === 'uebertragen' ? t('eigen.laeuft.erstes', st) : t('eigen.laeuft.start');
    if (zeile.textContent !== text) zeile.textContent = text;
    knopf.disabled = l.abbruch;
    knopf.textContent = t(l.abbruch ? 'eigen.bricht.ab.knopf' : 'eigen.abbrechen');
  }
  const f = () => { if (kasten.isConnected) male(); else { l.anzeigen.delete(f); l.kaesten.delete(kasten); } };
  l.anzeigen.add(f); l.kaesten.add(kasten);
  ort.replaceChildren(kasten);
  male();
  laufHinweis();
}
// Hinweis im Menü: Die App übersetzt (Teil 2 von 5), oder: Die Übersetzung ist fertig. Mit Link zur Seite.
// Auf der Seite mit dem Fortschritt steht er nicht.
function laufHinweis() {
  const ort = $('#lauf-hinweis');
  if (!ort) return;
  const l = laufend, f = laufFertig;
  const zeigen = l ? ![...l.kaesten].some((k) => k.isConnected) : !!f;
  ort.hidden = !zeigen;
  if (!zeigen) { ort.dataset.text = ''; return; }
  const text = l ? (l.stand.gesamt && l.stand.fertig ? t('lauf.hinweis.teil', l.stand) : t('lauf.hinweis')) : t(f.fehler ? 'lauf.hinweis.fehler' : 'lauf.hinweis.fertig');
  if (ort.dataset.text === text) return;
  ort.dataset.text = text;
  const ziel = (l || f).ziel, vorher = (l || f).vorher;
  ort.replaceChildren(h('p', {}, icon(l ? 'stift' : f.fehler ? 'hinweis' : 'haken'), h('span', {}, text)),
    h('a', { href: ziel, onclick: () => vorher?.() }, t(l ? 'lauf.hinweis.link' : 'lauf.hinweis.ansehen'), icon('pfeil_rechts')));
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

// Das Bild „Der Bücherwurm“ von Carl Spitzweg. Es ist nur Schmuck, mit Bild-Beschreibung.
function buecherwurm(klasse) {
  return h('figure', { class: klasse },
    h('img', { src: 'bilder/buecherwurm.jpg', alt: t('start.bild'), width: 680, height: 1266 }),
    h('figcaption', {}, t('start.bild.name')));
}

// Schwere Gattungen (Ode, Hymne, Ballade, Drama) mit kurzer Erklärung. Leer: Die Gattung braucht keine.
const gattungErklaert = (g) => TEXTE['gattung.' + g] || '';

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
      h('span', { class: 'karte-fuss' }, h('span', { class: 'gattung' }, w.gattung, gattungErklaert(w.gattung) ? h('span', { class: 'gattung-erklaert' }, gattungErklaert(w.gattung)) : null),
        h('span', { class: 'lesen' }, t(w.gesperrt ? 'bib.probe' : 'bib.lesen'), icon('pfeil_rechts')))));
  }
  function zeigeWerke() {
    const auswahl = art === 'alle' ? werke : werke.filter((w) => artVon(w.gattung) === art);
    liste.replaceChildren(
      h('h2', { class: 'unsichtbar' }, t('bib.art.' + art)),
      auswahl.length ? null : h('div', { class: 'kasten' }, h('p', {}, t('bib.art.leer')), h('p', {}, h('a', { href: '#/eigen' }, t('bib.art.leer.eigen')))),
      auswahl.some((w) => w.gesperrt) && auswahl.some((w) => !w.gesperrt)
        ? [h('h2', {}, t('bib.vollstaendig')),
          h('ul', { class: 'werk-liste' }, auswahl.filter((w) => !w.gesperrt).map(karte)),
          h('h2', {}, t('bib.proben.titel')),
          h('ul', { class: 'werk-liste' }, auswahl.filter((w) => w.gesperrt).map(karte))]
        : auswahl.length ? h('ul', { class: 'werk-liste' }, auswahl.map(karte)) : null);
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
  const inhalt = h('div', {}, h('div', { class: 'seiten-kopf' }, h('h1', {}, t('bib.titel')), anzahl));
  // Im breiten Fenster hängt das Bild links in der Seiten-Leiste. Sonst steht es hier unter den Texten.
  m.replaceChildren(h('div', { class: 'bibliothek' }, inhalt, buecherwurm('bib-bild')));
  if (!START.hat_inhalt) { inhalt.append(h('div', { class: 'kasten warnung' }, h('p', {}, t('bib.leer')))); return; }
  inhalt.append(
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

// Konzentrierte Leseansicht für Bibliothekswerke und eigene Texte.
function nurTextKasten(stuecke) {
  const text = h('div', { class: 'nur-text' }, stuecke.map((x) =>
    h('div', { class: 'nur-text-stueck', id: x.id ? 'ab-' + x.id : null }, absaetze(x.leicht))));
  return [h('div', { class: 'reihe' },
    vorleseKnopf(t('werk.vorlesen.leicht'), () => [...text.querySelectorAll('.satz')], 'haupt')), text];
}

// Übersetzung: Funde der Inhalts-Prüfung und Wort-Erklärungen vom Computer zu einem Abschnitt.
// Die Erklärungen stehen nicht im Text: Sie sind oft falsch (Prüfbericht vom 3.12.2026). Darum stehen sie getrennt und zugeklappt.
function pruefTeile(x) {
  const teile = [];
  if (x.hinweise?.length) teile.push(h('div', { class: 'pruef-kasten', role: 'note' },
    h('p', { class: 'pruef-kasten-titel' }, icon('hinweis'), t('eigen.inhalt.titel')),
    h('ul', {}, x.hinweise.map((b) => h('li', {}, b.hinweis)))));
  if (x.erklaerungen?.length) teile.push(h('details', { class: 'teil-original' }, h('summary', {}, t('eigen.erklaerungen')),
    h('p', { class: 'leise' }, t('eigen.erklaerungen.hinweis')), h('ul', { class: 'text' }, x.erklaerungen.map((e) => h('li', {}, e)))));
  return teile;
}
// So hat das Programm den ganzen Text verstanden (Schritt „Verstehen“). Zugeklappt. Hilft beim Prüfen: Wer das sieht, merkt Fehler früh.
function verstandenKasten(v) {
  if (!v || (!v.inhalt && !v.personen?.length)) return null;
  return h('details', { class: 'teil-original verstanden' }, h('summary', {}, t('eigen.verstanden')),
    h('div', { class: 'text' },
      h('p', { class: 'leise' }, t('eigen.verstanden.hinweis')),
      v.art ? h('p', {}, h('strong', {}, t('eigen.verstanden.art')), ' ', v.art) : null,
      v.personen?.length ? [h('p', {}, h('strong', {}, t('eigen.verstanden.personen'))),
        h('ul', {}, v.personen.map((p) => h('li', {}, p.wer ? `${p.name}: ${p.wer}` : p.name)))] : null,
      v.inhalt ? [h('p', {}, h('strong', {}, t('eigen.verstanden.inhalt'))), h('p', {}, v.inhalt)] : null));
}

// ---------- Seite: Werk ----------
async function seiteWerk(id, abschnitt) {
  const m = main();
  m.replaceChildren(h('p', {}, t('allg.laedt')));
  let w;
  try { w = await api('werk', { id }); } catch (e) { vergissZuletzt('werk', id); m.replaceChildren(fehlerKasten(e)); return; }
  merkeZuletzt({ art: 'werk', id: w.id, titel: w.titel, autor: w.autor_name });
  // Hinweis über dem Text. In der Probe: Das ist nur der Anfang. Der Hinweis zum Auszug (z. B. „die ersten 3 Strophen“) gilt erst für den ganzen Text.
  const auszugHinweis = w.gesperrt ? t('werk.probe.hinweis') : w.auszug ? (w.auszug_hinweis || t('werk.auszug')) : null;
  // Ansicht: neben-einander, nur Leichte Sprache (groß) oder nur Original. „nurtext“ in der Adresse zeigt nur die Leichte Sprache.
  // Eine früher gespeicherte Ansicht „unter-einander“ (abwechselnd) gibt es nicht mehr. Dann zeigt die App neben-einander.
  const ANSICHTEN = ['nebeneinander', 'leicht', 'original'];
  let ansicht = abschnitt === 'nurtext' ? 'leicht' : (ANSICHTEN.includes(EIN.ansicht) ? EIN.ansicht : 'nebeneinander');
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
    // Schwere Wörter im Original: Jedes Wort aus der Liste steht in einem eigenen <span>. Sichtbar und klickbar sind sie nur,
    // wenn die Erklärung „Schwere Wörter“ offen ist (Klasse „woerter-an“ an #paare). Gesucht wird das ganze Wort, groß oder klein.
    // Kommt ein Wort so nicht vor, zählt auch eine Form mit Endung (z. B. „ächzend“ → „ächzende“).
    const wortMuster = (() => {
      const alsWort = (x) => `(?<![\\p{L}\\p{N}])(?:${x})(?![\\p{L}\\p{N}])`;
      const alles = w.abschnitte.map((a) => a.original || '').join('\n');
      const teile = (w.woerter || []).map((x, i) => {
        const roh = x.wort.trim().replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/\s+/g, '\\s+');
        const genau = new RegExp(alsWort(roh), 'iu').test(alles);
        return { i, laenge: x.wort.length, muster: `(?<w${i}>${roh}${genau ? '' : '(?:e|en|er|es|em|n|s)?'})` };
      }).filter((x) => x.laenge > 1).sort((a, b) => b.laenge - a.laenge);
      return teile.length ? new RegExp(alsWort(teile.map((x) => x.muster).join('|')), 'giu') : null;
    })();
    // Klickbar: role="button" und Tab-Taste nur, solange die Liste offen ist. Sonst ist es normaler Text.
    const wortKnopf = (x, an) => { if (an) { x.setAttribute('role', 'button'); x.tabIndex = 0; } else { x.removeAttribute('role'); x.removeAttribute('tabindex'); } return x; };
    const markiere = (zeile) => {
      if (!wortMuster) return zeile;
      const teile = []; let bis = 0;
      for (const f of zeile.matchAll(wortMuster)) {
        const nr = Object.entries(f.groups).find(([, v]) => v !== undefined)[0].slice(1);
        teile.push(zeile.slice(bis, f.index), wortKnopf(h('span', { class: 'schwer-wort', 'data-wort': nr }, f[0]), paare.classList.contains('woerter-an')));
        bis = f.index + f[0].length;
      }
      teile.push(zeile.slice(bis));
      return teile;
    };
    function paarElement(a, ganz = false) {
      const go = gruppen(a.original), gl = gruppen(a.leicht);
      const gepaart = !ganz && go.length > 1 && go.length === gl.length;
      const p = h('section', { class: 'paar' + (gepaart ? ' gruppiert' : ''), id: 'ab-' + a.id, 'aria-label': a.label, onclick: (e) => { if (e.target.closest('button, textarea, [role="button"]')) return; paare.querySelectorAll('.gewaehlt').forEach((x) => x.classList.remove('gewaehlt')); p.classList.add('gewaehlt'); } },
        h('h3', {}, a.label));
      const titelO = () => h('p', { class: 'spalte-titel' }, t('werk.original', { autor: w.autor_name }));
      const titelL = () => h('p', { class: 'spalte-titel' }, t('werk.leicht'));
      const zeilenO = (text) => h('div', { class: 'text' }, text.split('\n').map((z) => (z.trim() ? h('span', { class: 'satz' }, markiere(z)) : h('span', { class: 'leerzeile' }))));
      // In der Probe gibt es nichts zu ändern.
      const knoepfe = w.gesperrt ? null : h('div', { class: 'reihe' },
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
  const kopf = textKopf(holePaare, () => abGewaehlt().flatMap((p) => [...p.querySelectorAll('.original .satz')]));
  paare.append(kopf);
  for (const a of w.abschnitte) paare.append(paarElement(a));
  // Wenig Platz (schmales Fenster oder große Schrift): Original und Leichte Sprache untereinander.
  // Die Grenze passt so, dass bei 1280 und 1366 Pixel Breite mit offenen Erklärungen beides neben-einander bleibt.
  // „eng“: Platz für zwei Spalten, aber nicht für die langen Schilder im Kopf über dem Text.
  if (window.ResizeObserver) new ResizeObserver(() => { const em = parseFloat(getComputedStyle(paare).fontSize) || 16; paare.classList.toggle('schmal', paare.clientWidth < 34 * em); paare.classList.toggle('eng', paare.clientWidth < 50 * em); kopfHoehe(kopf); }).observe(paare);

  // Leiste über dem Text (wie Entwurf E). Links: drei gleich große Knöpfe „Nur Leichte Sprache, groß“, „Nur Original-Sprache“
  // und „Neben-einander“ (zeigt beides). Rechts: die Erklärungen mit ihren Themen.
  // „Vorlesen“ steht nicht hier, sondern direkt über dem Text (textKopf). Ein gedrückter Knopf geht beim zweiten Klick zurück zu neben-einander.
  // Wechsel mitten im Text: Dieselbe Stelle bleibt oben stehen (leseStelle).
  const waehle = (a) => { vorlesen.stopp(); const s = leseStelle(); ansicht = a; zeigeAnsicht(); zurStelle(s); einstellen({ ansicht: a }).catch(() => {}); };
  const grosserKnopf = (a, bild) => h('button', { type: 'button', class: 'gross ansicht-knopf', id: 'nur-' + a, 'data-ansicht': a, 'aria-pressed': 'false',
    onclick: () => waehle(ansicht === a ? 'nebeneinander' : a) }, icon(bild, 'bild'), icon('haken', 'haken'), t('werk.ansicht.' + a));
  const grosseKnoepfe = h('div', { class: 'ansicht-knoepfe', role: 'group', 'aria-label': t('werk.ansicht.gruppe') },
    grosserKnopf('leicht', 'gross'), grosserKnopf('original', 'buch'), grosserKnopf('nebeneinander', 'spalten'));
  function zeigeAnsicht() {
    // Nur die Klasse für die Ansicht wechselt. „schmal“ und „eng“ setzt der Beobachter oben, sie bleiben.
    paare.classList.remove(...ANSICHTEN.map((a) => 'ansicht-' + a));
    paare.classList.add('ansicht-' + ansicht);
    [...grosseKnoepfe.children].forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.ansicht === ansicht)));
    $('.kopf-o', kopf).hidden = ansicht === 'leicht';
    $('.kopf-l', kopf).hidden = ansicht === 'original';
    kopfHoehe(kopf);
  }
  // Lese-Stelle: das Stück Text, das gerade oben steht, direkt unter den mitlaufenden Leisten. Ein Stück ist eine Gruppe
  // (z. B. 2 Zeilen vom Gedicht mit ihrer Übersetzung) oder ein ganzer Abschnitt. Gemerkt wird auch, wie weit es schon oben verschwunden ist.
  // Nach einem Wechsel steht dasselbe Stück wieder so dort. Steht der Anfang vom Text noch unter den Leisten: nichts merken.
  const stuecke = () => [...paare.querySelectorAll('.paar')].flatMap((p) => {
    const n = p.classList.contains('gruppiert') ? p.querySelectorAll(':scope > .original.gruppe').length : 0;
    return n ? [...Array(n).keys()].map((i) => [p, i]) : [[p, -1]];
  });
  const flaeche = (p, i) => {
    const teile = i < 0 ? [p] : [p.querySelectorAll(':scope > .original.gruppe')[i], p.querySelectorAll(':scope > .leicht.gruppe')[i]];
    const r = teile.filter(Boolean).map((e) => e.getBoundingClientRect()).filter((x) => x.height > 0);
    return r.length ? { oben: Math.min(...r.map((x) => x.top)), unten: Math.max(...r.map((x) => x.bottom)) } : null;
  };
  // Unterkante der Leisten, die oben am Fenster stehen, wenn man im Text ist. Ohne Kopf: nur die Leiste mit der Ansicht.
  const hoeheVon = (name) => parseFloat(getComputedStyle(document.documentElement).getPropertyValue(name)) || 0;
  const leistenKante = (mitKopf = true) => hoeheVon('--leiste-h') + (mitKopf ? hoeheVon('--kopf-h') : 0);
  function leseStelle() {
    const kante = leistenKante(), alle = stuecke(), erstes = alle.length ? flaeche(...alle[0]) : null;
    if (!erstes || erstes.oben >= kante) return null;
    for (const [p, i] of alle) {
      const r = flaeche(p, i);
      if (r && r.unten > kante) return { p, i, anteil: Math.max(0, (kante - r.oben) / (r.unten - r.oben)), abstand: Math.max(0, r.oben - kante) };
    }
    return null;
  }
  function zurStelle(s) {
    if (!s?.p.isConnected) return;
    const r = flaeche(s.p, s.i);
    if (r) springe(r.oben + s.anteil * (r.unten - r.oben) - s.abstand - leistenKante());
  }

  // Seiten-Bereich mit den Erklärungen. Er ist zu, bis man ein Thema wählt. Die App merkt sich das offene Thema.
  const reiter = [['inhalt', 'werk.inhalt'], ['besonders', 'werk.besonders'], ['woerter', 'werk.woerter'], ['quelle', 'werk.quelle']]
    .filter(([k]) => !w.gesperrt || k === 'quelle');
  let thema = null;
  const themen = h('div', { class: 'themen' },
    reiter.map(([k, name]) => h('button', { type: 'button', class: 'schalter', id: 'thema-' + k, 'data-reiter': k, 'aria-expanded': 'false', 'aria-controls': 'erklaerungen',
      onclick: () => themaWechseln(thema === k ? null : k) }, icon('haken', 'haken'), t(name))));
  const bereich = h('div', { class: 'seite-inhalt' });
  const seite = h('aside', { class: 'seite', id: 'erklaerungen', 'aria-labelledby': 'erklaerungen-titel', hidden: true },
    h('div', { class: 'seite-kopf' }, h('h2', { id: 'erklaerungen-titel' }, t('werk.erklaerungen')),
      // Schließen: Der Fokus geht zurück zum Knopf vom Thema. Sonst wäre er weg.
      h('button', { type: 'button', class: 'klein', onclick: () => { const k = thema; themaWechseln(null); $('#thema-' + k)?.focus(); } }, t('werk.erklaerungen.zu'))),
    bereich);
  const raum = spaltenWennPlatz(h('div', { class: 'lese-raum' }), 52);
  // Mit der Tab-Taste durch den Text: Der Knopf mit dem Fokus verschwindet nicht unter den mitlaufenden Leisten oben oder unten.
  // Die Erklärungen neben dem Text stehen selbst fest. Über dem Text (schmales Fenster) liegt nur die Leiste oben auf ihnen.
  raum.addEventListener('focusin', (e) => {
    const imText = paare.contains(e.target) && !kopf.contains(e.target), ueberText = seite.contains(e.target) && !raum.classList.contains('zwei');
    if (!imText && !ueberText) return;
    const r = e.target.getBoundingClientRect(), oben = leistenKante(imText) + 8, unten = window.innerHeight - hoeheVon('--unten-h') - 8;
    if (r.top < oben) springe(r.top - oben);
    else if (r.bottom > unten) springe(Math.min(r.bottom - unten, r.top - oben));
  });
  // `k`: das Thema, das offen sein soll. null: Der Bereich ist zu. Ein Link direkt zu einer Erklärung öffnet nur dieses Mal (merken = false).
  function zeigeThema(k, merken = true) {
    if (vorlesen.knopf && bereich.contains(vorlesen.knopf)) vorlesen.stopp();
    thema = k;
    seite.hidden = !k;
    raum.classList.toggle('mit-seite', !!k);
    themen.querySelectorAll('button').forEach((b) => b.setAttribute('aria-expanded', String(b.dataset.reiter === k)));
    if (merken && (EIN.erklaerungen || false) !== (k || false)) { EIN.erklaerungen = k || false; api('einstellungen_speichern', { werte: { erklaerungen: k || false } }).catch(() => {}); }
    if (k) ({ inhalt: reiterInhalt, besonders: reiterBesonders, woerter: reiterWoerter, quelle: reiterQuelle })[k]();
    paare.classList.toggle('woerter-an', k === 'woerter');
    paare.querySelectorAll('.schwer-wort').forEach((x) => { x.classList.remove('aktiv'); wortKnopf(x, k === 'woerter'); });
  }
  // Thema öffnen oder schließen mitten im Text. Breites Fenster: Die Erklärungen stehen rechts, der Text wird schmaler.
  // Dieselbe Stelle bleibt oben stehen. Schmales Fenster: Die Erklärungen stehen über dem Text. Dann zeigt die App sie
  // und springt beim Schließen zurück an die Stelle im Text.
  let stelleVorThema = null;
  function themaWechseln(k) {
    const s = leseStelle();
    zeigeThema(k);
    if (raum.classList.contains('zwei')) { stelleVorThema = null; zurStelle(s); return; }
    if (!k) { zurStelle(s || stelleVorThema); stelleVorThema = null; return; }
    if (s) stelleVorThema = s;
    if (stelleVorThema) springe(seite.getBoundingClientRect().top - leistenKante(false) - 8);
  }
  // Klick (oder Eingabe-Taste) auf ein markiertes Wort im Text: Die passende Karte rechts wird hervorgehoben und ist zu sehen.
  // Der Fokus bleibt im Text. Screenreader hören das Wort und die Erklärung.
  function zeigeWort(nr) {
    const x = (w.woerter || [])[nr], karte = $('#wort-karte-' + nr, bereich);
    if (!x || !karte) return;
    bereich.querySelectorAll('.wort-karte.gezeigt').forEach((k) => k.classList.remove('gezeigt'));
    paare.querySelectorAll('.schwer-wort').forEach((m) => m.classList.toggle('aktiv', m.dataset.wort === String(nr)));
    karte.classList.add('gezeigt');
    karte.scrollIntoView({ block: 'nearest' });
    ansage(`${x.wort}: ${x.erklaerung.replace(/\s*\n\s*/g, ' ')}`);
  }
  const wortZiel = (e) => (paare.classList.contains('woerter-an') ? e.target.closest('.schwer-wort') : null);
  paare.addEventListener('click', (e) => { const m = wortZiel(e); if (m) zeigeWort(+m.dataset.wort); });
  paare.addEventListener('keydown', (e) => { const m = wortZiel(e); if (m && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); zeigeWort(+m.dataset.wort); } });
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
      // In <dl> darf ein <div> nur <dt> und <dd> enthalten. Darum steht das Bild im <dt>.
      h('dl', { class: 'wort-liste' }, w.woerter.map((x, i) => h('div', { class: 'wort-karte', id: 'wort-karte-' + i },
        h('dt', {}, h('span', { class: 'blase' }, icon(SYMBOLE[x.symbol] ? x.symbol : 'wort')), h('span', {}, zeige(x.wort))),
        h('dd', {}, saetze(x.erklaerung))))));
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
      auszugHinweis ? h('p', {}, auszugHinweis) : null,
      h('p', { class: 'leise' }, t('werk.paket', { paket: w.paket, version: w.paket_version })));
  }

  const marke = h('div', { class: 'leiste-marke', 'aria-hidden': 'true' });
  const leiste = h('div', { class: 'lese-leiste' },
    h('div', { class: 'leiste-teil' }, grosseKnoepfe),
    h('div', { class: 'leiste-teil leiste-erklaerungen', role: 'group', 'aria-labelledby': 'themen-name' },
      h('p', { class: 'unsichtbar', id: 'themen-name' }, t('werk.erklaerungen')), themen));
  raum.append(h('div', { class: 'lese-text' }, h('h2', { class: 'unsichtbar' }, t('werk.text')),
    auszugHinweis ? h('p', { class: 'leise' }, auszugHinweis) : null,
    paare,
    w.gesperrt ? sperrKasten(t('sperre.werk.titel'), t('sperre.werk.text')) : null), seite);
  m.replaceChildren(
    h('div', { class: 'werk-kopf' }, h('h1', {}, zeige(w.titel)),
      h('p', { class: 'werk-meta' }, `${w.autor_name}, ${w.jahr} · ${w.gattung}${gattungErklaert(w.gattung) ? ` (${gattungErklaert(w.gattung)})` : ''}`, ' ', schild(w.status), w.gesperrt ? h('span', { class: 'probe-marke' }, icon('schloss'), t('bib.marke.probe')) : null)),
    // Oben die Ansicht in 1 Reihe, darunter etwas eingerückt die Erklärungen. Ihr Name ist nur für Bildschirm-Leser.
    // Die Leiste läuft beim Lesen mit (leistenMitlaufen).
    marke, leiste,
    raum);
  leistenMitlaufen(leiste, marke, kopf);
  zeigeAnsicht();
  const erstes = reiter[0][0];
  const gemerkt = reiter.some(([k]) => k === EIN.erklaerungen) ? EIN.erklaerungen : erstes;
  if (abschnitt === 'ueber') zeigeThema('quelle', false);
  else if (abschnitt === 'inhaltsangabe') zeigeThema(reiter.some(([k]) => k === 'inhalt') ? 'inhalt' : erstes, false);
  else if (abschnitt === 'woerter') zeigeThema(reiter.some(([k]) => k === 'woerter') ? 'woerter' : erstes, false);
  // Im schmalen Fenster stünde der Bereich über dem Text. Dort öffnet er sich nur auf Klick, nicht von selbst.
  else if (EIN.erklaerungen && m.clientWidth >= 55 * (parseFloat(getComputedStyle(m).fontSize) || 16)) zeigeThema(gemerkt, false);
  if (abschnitt && !['ueber', 'inhaltsangabe', 'woerter', 'nurtext'].includes(abschnitt)) { const ziel = $('#ab-' + CSS.escape(abschnitt), paare); if (ziel) { ziel.classList.add('gewaehlt'); route.fokus = [m, ziel, { block: 'center' }]; } }
}

// ---------- Seite: Eigener Text ----------
const texteAnsicht = { suche: '', status: '', gewaehlt: null };
// Die Vorschau kommt mit 180 Zeichen aus dem Kern. Ist sie gekürzt, endet sie an einer Wort-Grenze mit „…“.
const vorschau = (v) => (v.length >= 180 ? v.replace(/\s+\S*$/, '') + ' …' : v);
async function seiteMeineTexte() {
  const m = main();
  m.replaceChildren(h('h1', {}, t('nav.texte')), h('p', {}, t('texte.hilfe')),
    h('p', {}, h('a', { class: 'knopf haupt', href: '#/eigen' }, t('nav.eigen'))));
  const ort = h('div', {}, h('p', {}, t('allg.laedt')));
  m.append(ort);
  try {
    const liste = await api('eigene_liste');
    if (!liste.length) { ort.replaceChildren(h('p', {}, t('eigen.liste.leer'))); return; }
    const suche = h('input', { id: 'texte-suche', type: 'search', value: texteAnsicht.suche });
    const filter = h('select', { id: 'texte-status' },
      ['', 'maschinell', 'bearbeitet', 'geprueft'].map((status) =>
        h('option', { value: status, selected: status === texteAnsicht.status }, status ? t('status.' + status) : t('texte.alle'))));
    const anzahl = h('p', { role: 'status' });
    const treffer = h('ul', { class: 'treffer eigene-texte' });
    function zeichne() {
      texteAnsicht.suche = suche.value;
      texteAnsicht.status = filter.value;
      const wort = suche.value.trim().toLocaleLowerCase('de');
      const auswahl = liste.filter((x) => (!filter.value || x.status === filter.value)
        && (x.titel + ' ' + x.vorschau).toLocaleLowerCase('de').includes(wort));
      anzahl.textContent = auswahl.length ? t(auswahl.length === 1 ? 'texte.anzahl.1' : 'texte.anzahl', { n: auswahl.length }) : t('texte.keine');
      treffer.replaceChildren(...auswahl.map((x) => h('li', {},
        h('h2', {}, h('a', { id: 'text-' + x.id, href: '#/texte/' + x.id,
          onclick: () => { texteAnsicht.gewaehlt = x.id; } }, x.titel || t('eigen.ohne.titel'))),
        h('p', { class: 'leise' }, t('texte.datum', { datum: new Date(x.geaendert).toLocaleString('de-DE', { dateStyle: 'medium', timeStyle: 'short' }) })),
        schild(x.status), h('p', {}, zeige(vorschau(x.vorschau || ''))))));
    }
    suche.addEventListener('input', zeichne);
    filter.addEventListener('change', zeichne);
    ort.replaceChildren(h('div', { class: 'feld' },
      h('div', {}, h('label', { for: 'texte-suche' }, t('texte.suche')), suche),
      h('div', {}, h('label', { for: 'texte-status' }, t('texte.filter')), filter)), anzahl, treffer);
    zeichne();
    const zurueck = document.getElementById('text-' + texteAnsicht.gewaehlt);
    if (zurueck) route.fokus = [zurueck, zurueck, { block: 'nearest' }];
  } catch (e) {
    ort.replaceChildren(fehlerKasten(e), h('button', { type: 'button', onclick: route }, t('texte.erneut')));
  }
}

async function seiteGespeicherterText(id) {
  const m = main();
  m.replaceChildren(h('h1', {}, t('nav.texte')), h('p', {}, t('allg.laedt')));
  try {
    const text = await api('eigener_text', { id: Number(id) });
    const titel = text.titel || t('eigen.ohne.titel');
    merkeZuletzt({ art: 'eigen', id: text.id, titel });
    const meldung = h('div', { role: 'status' });
    m.replaceChildren(h('h1', {}, titel), statusKasten(text.status),
      h('h2', {}, t('eigen.ergebnis.titel')), ...nurTextKasten([{ leicht: text.leicht, original: text.original }]),
      h('details', {}, h('summary', {}, t('texte.original')), absaetze(text.original)),
      h('div', { class: 'reihe' }, h('a', { class: 'knopf', href: '#/eigen/' + text.id }, t('texte.bearbeiten')),
        h('button', { type: 'button', onclick: () => speichernFenster(text.leicht, text.original, meldung, text.status, titel) }, t('texte.exportieren'))), meldung);
  } catch (e) { m.replaceChildren(h('h1', {}, t('nav.texte')), fehlerKasten(e)); }
}

// Vorschlag für den Titel: der erste Satz, höchstens etwa 60 Zeichen, an einer Wort-Grenze gekürzt.
// Bei Briefen: Steht dort „Betreff:“, dann der Betreff. Die Anrede („Sehr geehrte …“, „Liebe …“, „Hallo“) zählt nicht.
// Ein Punkt nach einer Tag-Zahl („12. Oktober“) beendet den Satz nicht.
const ANREDE = /^(sehr geehrte[rs]?|liebe[rs]?|hallo|guten (tag|morgen|abend)|moin|servus)\b/i;
function ersterSatz(text) {
  const zeilen = (text || '').split('\n').map((z) => z.trim()).filter(Boolean);
  const betreff = zeilen.find((z) => /^(betreff|betr\.|thema)\s*:/i.test(z));
  let zeile = betreff ? betreff.replace(/^[^:]*:\s*/, '') : '';
  if (!zeile) {
    // Die Anrede überspringen. Steht nach dem Komma noch Text in der Zeile, dann gilt der.
    const i = zeilen.findIndex((z) => !ANREDE.test(z) || z.replace(/^[^,]*,?/, '').trim());
    zeile = i < 0 ? zeilen[0] || '' : ANREDE.test(zeilen[i]) ? zeilen[i].replace(/^[^,]*,\s*/, '') : zeilen[i];
  }
  let satz = zeile.split(/(?<!(?:^|\D)\d{1,2}[.])(?<=[.!?:])\s/)[0].trim();
  satz = satz.charAt(0).toLocaleUpperCase('de') + satz.slice(1);
  if (satz.length <= 60) return satz;
  return satz.slice(0, 60).replace(/\s+\S*$/, '') + ' …';
}

// Feld für Ihren Text: schreiben, einfügen oder eine Datei hineinziehen. Leer zeigt es diese drei Wege.
// `geaendert()` läuft nach jeder Änderung. `ablage.lies(datei)` liest eine Datei in das Feld.
function textAblage(feld, meldung, geaendert = () => {}) {
  const ablage = h('div', { class: 'ablage leer', 'data-text': t('start.ue.loslassen') }, feld,
    h('span', { class: 'ablage-hinweis', 'aria-hidden': 'true' }, [['stift', 'start.ue.schreiben'], ['kopieren', 'start.ue.einfuegen'], ['ordner', 'start.ue.ziehen']].map(([s, k]) => h('span', { class: 'ablage-weg' }, icon(s), t(k)))));
  ablage.auffrischen = () => { ablage.classList.toggle('leer', !feld.value); geaendert(); };
  feld.addEventListener('input', ablage.auffrischen);
  ablage.addEventListener('dragover', (e) => { e.preventDefault(); ablage.classList.add('ueber'); });
  ablage.addEventListener('dragleave', () => ablage.classList.remove('ueber'));
  ablage.addEventListener('drop', async (e) => {
    ablage.classList.remove('ueber');
    const datei = e.dataTransfer?.files?.[0];
    e.preventDefault();
    if (!datei) { const text = e.dataTransfer?.getData('text/plain'); if (text) feld.value = text; ablage.auffrischen(); feld.focus(); return; }
    await ablage.lies(datei);
  });
  ablage.lies = async (datei) => {
    meldung.replaceChildren(h('p', {}, t('start.ue.pdf')));
    try { feld.value = await dateiAlsText(datei); ablage.auffrischen(); meldung.replaceChildren(); feld.focus(); ansage(t('eigen.datei.ok', { name: datei.name })); }
    catch (err) { meldung.replaceChildren(h('div', { class: 'kasten warnung', role: 'alert' }, h('p', {}, String(err.message || err)))); }
  };
  return ablage;
}
// Text von der Start-Seite: „Mein Text“ übernimmt ihn und übersetzt gleich.
let startText = null;
// `stand`: der letzte Stand der Übersetzung (auch abgebrochen oder mit Fehler). `ergebnis`: das Ergebnis, wenn es eins gibt.
const schnelleArbeit = { text: '', textart: 'auto', ergebnis: null, stand: null };

// Seite „Mein Text“: eine Arbeits-Fläche. Links Ihr Text, rechts die Leichte Sprache.
// Feste Plätze: „Datei öffnen“ oben links, „Übersetzen“ unten links, „Speichern“ unten rechts.
// Das Ergebnis heißt deutlich „Entwurf vom Computer“. So sieht es nicht aus wie geprüfte Leichte Sprache.
function seiteMeinText() {
  let textart = schnelleArbeit.textart;
  let ergebnis = schnelleArbeit.ergebnis;
  let gross = false;
  const feld = h('textarea', { id: 's-text', value: schnelleArbeit.text, 'aria-describedby': 's-text-info', spellcheck: 'true' });
  const umfang = h('span', { class: 'pille', id: 's-text-info', hidden: true });
  const meldung = h('div', { 'aria-live': 'polite' });
  const veraltet = h('div', { class: 'kasten warnung', role: 'status', hidden: true },
    h('p', {}, t('eigen.veraltet')),
    h('button', { type: 'button', onclick: uebersetzen }, t('eigen.erneut')));
  function pruefeErgebnis() {
    veraltet.hidden = !ergebnis || feld.value.trim() === ergebnis.original;
  }

  function zaehle() {
    schnelleArbeit.text = feld.value;
    pruefeErgebnis();
    const woerter = feld.value.trim() ? feld.value.trim().split(/\s+/).length : 0;
    umfang.hidden = !woerter;
    umfang.textContent = t('start.ue.umfang', { w: woerter, z: feld.value.split('\n').length });
  }
  // Datei in das Feld ziehen. Oder mit dem Knopf „Datei öffnen“ wählen: Das ist der gleiche Weg mit dem Fenster von Windows.
  const ablage = textAblage(feld, meldung, zaehle);
  const dateiLesen = ablage.lies;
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
    if (ergebnis.id) { location.hash = '#/eigen/' + ergebnis.id; return; }
    entwurf = { titel: ergebnis.titel, textsorte: ergebnis.textsorte, original: ergebnis.original, leicht: ergebnis.leicht, glossar: [], status: 'maschinell', modell: '', pruefer: '' };
    location.hash = '#/eigen/bearbeiten';
  } }, t('eigen.bearbeiten'));
  const speichern = h('button', { type: 'button', onclick: () => speichernFenster(ergebnis.leicht, ergebnis.original, speicherMeldung) }, t('texte.exportieren'));
  const titelFeld = h('input', { id: 's-speicher-titel', type: 'text', oninput: () => { ergebnis.titel = titelFeld.value; } });
  const sichern = h('button', { type: 'button', class: 'haupt', onclick: async () => {
    const e = ergebnis;
    if (!e || e.id || e.speichert) return;
    e.speichert = true;
    sichereAnzeige();
    try {
      const titel = e.titel.trim() || ersterSatz(e.original);
      const antwort = await api('eigener_speichern', { text: {
        titel, original: e.original, leicht: e.leicht, textsorte: e.textsorte, modell: e.stand.modell || '',
        status: 'maschinell', glossar: '[]', pruefer: ''
      } });
      e.id = antwort.id; e.titel = titel;
      merkeZuletzt({ art: 'eigen', id: e.id, titel });
    } catch (err) { if (ergebnis === e) speicherMeldung.replaceChildren(fehlerKasten(err)); }
    finally {
      e.speichert = false;
      window.dispatchEvent(new Event('textspeicherung'));
    }
  } }, t('texte.speichern'));
  const aufbewahren = h('div', { class: 'aufbewahren', hidden: true }, h('label', { for: 's-speicher-titel' }, t('eigen.feld.titel')), titelFeld, sichern);
  function sichereAnzeige() {
    aufbewahren.hidden = !ergebnis || !!ergebnis.id;
    if (!ergebnis) return;
    titelFeld.value = ergebnis.titel;
    sichern.disabled = titelFeld.disabled = !!ergebnis.speichert;
    if (ergebnis.id) speicherMeldung.replaceChildren(t('texte.gespeichert'), ' ', h('a', { href: '#/texte/' + ergebnis.id }, t('texte.oeffnen')));
  }
  window.addEventListener('textspeicherung', sichereAnzeige);
  window.addEventListener('hashchange', () => window.removeEventListener('textspeicherung', sichereAnzeige), { once: true });
  const grossKnopf = h('button', { type: 'button', class: 'schalter klein', 'aria-pressed': 'false', onclick: () => {
    gross = !gross; grossKnopf.setAttribute('aria-pressed', String(gross)); $('.ergebnis-text', inhalt)?.classList.toggle('gross-text', gross);
  } }, icon('haken', 'haken'), t('eigen.gross'));
  const grossOrt = h('div', { class: 'schalter-gruppe', hidden: true }, grossKnopf);
  function knoepfe(an) {
    for (const k of [kopieren, bearbeiten, speichern]) k.disabled = !an;
    vorlese.disabled = !an || !vorlesen.verfuegbar();
    grossOrt.hidden = !an;
    sichereAnzeige();
  }
  function leer() {
    inhalt.replaceChildren(h('div', { class: 'leer-hinweis' }, h('p', {}, h('strong', {}, t('eigen.leer.1'))), h('p', {}, t('eigen.leer.2'))));
  }

  // Die Übersetzung läuft weiter, wenn man die Seite wechselt. Das Ergebnis liegt dann in `schnelleArbeit`.
  async function uebersetzen() {
    vorlesen.stopp();
    meldung.replaceChildren(); speicherMeldung.replaceChildren();
    const text = feld.value.trim();
    if (!text) { meldung.replaceChildren(h('div', { class: 'kasten warnung' }, h('p', {}, t('start.ue.leer')))); feld.focus(); return; }
    ergebnis = schnelleArbeit.ergebnis = schnelleArbeit.stand = null; pruefeErgebnis(); knoepfe(false); inhalt.replaceChildren();
    const textsorte = textsorteFuer(textart, text);
    await versuche(inhalt, async () => {
      const l = await uebersetzungStarten({ ort: inhalt, knopf, text, textsorte, ziel: '#/eigen', nachher: (stand) => {
        schnelleArbeit.stand = stand;
        schnelleArbeit.ergebnis = stand.stuecke.length ? { stand, original: text, textsorte, titel: ersterSatz(text),
          leicht: stand.stuecke.map((x) => x.leicht).join('\n\n') } : null;
      } });
      if (l) folge(l, true);
    });
  }
  // Fortschritt zeigen und danach das Ergebnis. `fokus`: Danach geht der Fokus zum Ergebnis (nur wenn man auf der Seite geblieben ist).
  function folge(l, fokus) {
    knopf.disabled = true; knoepfe(false);
    laufZeigen(inhalt, l);
    l.erledigt.then((stand) => {
      if (!inhalt.isConnected) return;
      knopf.disabled = false; frei.auffrischen();
      zeigeStand(stand);
      if (fokus && ergebnis) $('#s-ergebnis').focus();
    });
  }
  function zeigeStand(stand) {
    ergebnis = schnelleArbeit.ergebnis;
    if (ergebnis) zeigeErgebnis();
    else if (stand?.zustand === 'fehler') inhalt.replaceChildren(fehlerKasten(new Error(stand.fehler)));
    else if (stand) inhalt.replaceChildren(h('p', {}, h('strong', {}, t('eigen.abgebrochen'))));
    else { leer(); knoepfe(false); }
  }
  function zeigeErgebnis() {
    pruefeErgebnis();
    const { stand, leicht } = ergebnis;
    const stuecke = stand.stuecke;
    const woerter = leicht.replaceAll('**', '').trim().split(/\s+/).length;
    const pruefung = h('p', { class: 'leise' });
    api('regeln_pruefen', { text: leicht, glossar: [] }).then((b) => { pruefung.textContent = t('start.ue.pruefung', { v: b.verstoesse, h: b.befunde.length - b.verstoesse }); }).catch(() => {});
    // Mehrere Abschnitte: Der Text steht ohne Überschriften „Teil 1, Teil 2“ da. Unter jedem Abschnitt kann man leise das Original
    // aufklappen. So kann man Abschnitt für Abschnitt prüfen.
    // Unter jedem Abschnitt stehen auch die Funde der Inhalts-Prüfung („Bitte prüfen“) und die Wort-Erklärungen vom Computer.
    const text = h('div', { class: 'ergebnis-text' + (gross ? ' gross-text' : '') }, stuecke.length === 1 ? [absaetze(stuecke[0].leicht), ...pruefTeile(stuecke[0])]
      : stuecke.map((x, i) => h('section', { class: 'teil', 'aria-label': t('start.ue.stueck', { n: i + 1 }) },
        absaetze(x.leicht), ...pruefTeile(x),
        h('details', { class: 'teil-original' }, h('summary', {}, t('eigen.teil.original', { n: i + 1 })), h('div', { class: 'text' }, saetze(x.original))))));
    const funde = stuecke.reduce((n, x) => n + (x.hinweise?.length || 0), 0);
    inhalt.replaceChildren(h('p', { class: 'entwurf-hinweis' }, h('strong', {}, t('eigen.entwurf')), ' ', t('status.maschinell.lang')),
      stand.zustand === 'fertig' ? null : h('p', {}, h('strong', {}, t('eigen.abgebrochen'))),
      ...(stand.warnungen || []).map((w) => h('div', { class: 'pruef-kasten' }, h('p', {}, t('eigen.warnung.' + w)))),
      verstandenKasten(stand.verstaendnis),
      text,
      h('div', { class: 'ergebnis-ende' }, h('span', { class: 'pille' }, t(stuecke.length === 1 ? 'start.ue.ergebnis.umfang.1' : 'start.ue.ergebnis.umfang', { n: stuecke.length, w: woerter })), pruefung,
        stuecke.some((x) => x.hinweise) ? h('p', { class: 'leise' }, funde ? t(funde === 1 ? 'eigen.inhalt.funde.1' : 'eigen.inhalt.funde', { n: funde }) : t('eigen.inhalt.keine')) : null));
    knoepfe(true);
    inhalt.scrollTop = 0;
  }

  const arbeit = spaltenWennPlatz(h('div', { class: 'arbeit' },
    h('section', { class: 'flaeche flaeche-eingabe', 'aria-labelledby': 's-titel-1' },
      h('div', { class: 'flaeche-kopf' }, h('h2', { id: 's-titel-1' }, h('span', { class: 'schritt-nr', 'aria-hidden': 'true' }, '1'), h('label', { for: 's-text' }, t('eigen.feld.original'))), dateiKnopf, dateiFeld),
      h('div', { class: 'flaeche-inhalt' }, ablage, h('p', { class: 'feld-umfang' }, umfang), meldung),
      h('div', { class: 'flaeche-fuss' }, knopf, frei)),
    h('section', { class: 'flaeche flaeche-ergebnis', 'aria-labelledby': 's-ergebnis' },
      h('div', { class: 'flaeche-kopf' }, h('h2', { id: 's-ergebnis', tabindex: '-1' }, h('span', { class: 'schritt-nr', 'aria-hidden': 'true' }, '2'), t('eigen.ergebnis.titel')),
        h('div', { class: 'kopf-knoepfe' }, h('div', { class: 'reihe' }, vorlese), grossOrt)),
      veraltet, inhalt,
      h('div', { class: 'flaeche-fuss' }, h('div', { class: 'reihe' }, kopieren, bearbeiten, speichern), aufbewahren, speicherMeldung))));
  if (laufend?.ziel === '#/eigen') folge(laufend, false); else zeigeStand(schnelleArbeit.stand);
  ablage.auffrischen();
  main().replaceChildren(h('div', { class: 'seiten-kopf arbeit-leiste' }, h('h1', { id: 'eigen-titel' }, t('eigen.titel')), textartWahl('s-art', textart, (k) => { textart = schnelleArbeit.textart = k; })),
    arbeit,
    h('p', { class: 'arbeit-mehr' }, h('a', { href: '#/eigen/werkzeuge' }, t('start.ue.mehr'))));
  // Text von der Start-Seite: ins Feld schreiben und gleich übersetzen. Der Fokus geht zum Ergebnis, dort läuft die Übersetzung.
  if (startText) {
    feld.value = startText; startText = null;
    ablage.auffrischen();
    // Schmales Fenster: Das Ergebnis steht unter dem Feld. Dann nach unten zum Ergebnis scrollen.
    const em = parseFloat(getComputedStyle(main()).fontSize) || 16;
    route.fokus = [$('#s-ergebnis'), $('#s-ergebnis'), { block: main().clientWidth >= 50 * em ? 'nearest' : 'start' }];
    uebersetzen();
  }
}

async function seiteEigen(id) {
  const m = main();
  // 'bearbeiten': Das Ergebnis von „Mein Text“ wird hier weiter bearbeitet. Es steht schon in `entwurf`.
  // Läuft hier noch eine Übersetzung (oder ist sie fertig, aber noch nicht angesehen)? Dann zeigt „Neuer Text“ diesen Text weiter.
  const imLauf = laufend?.entwurf || laufFertig?.entwurf;
  if (id === 'neu' && imLauf) entwurf = imLauf;
  else if (id === 'neu' || (id === 'bearbeiten' && !entwurf)) entwurf = { titel: '', textsorte: 'auto', original: '', leicht: '', glossar: [], status: 'maschinell', modell: '', pruefer: '' };
  else if (id !== 'bearbeiten') {
    try { entwurf = await api('eigener_text', { id: Number(id) }); entwurf.glossar = JSON.parse(entwurf.glossar || '[]'); } catch (e) { vergissZuletzt('eigen', id); m.replaceChildren(fehlerKasten(e)); return; }
    merkeZuletzt({ art: 'eigen', id: entwurf.id, titel: entwurf.titel });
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

  // Wie bei „Text vereinfachen“: Die Übersetzung läuft weiter, wenn man die Seite wechselt. Das Ergebnis kommt in diesen Entwurf.
  async function uebersetzen() {
    lies(); vorlesen.stopp();
    lauf.replaceChildren(); ergebnis.replaceChildren();
    await versuche(lauf, async () => {
      const l = await uebersetzungStarten({ ort: lauf, knopf, text: e.original, textsorte: textsorteFuer(e.textsorte, e.original), glossar: e.glossar,
        ziel: '#/eigen/bearbeiten', vorher: () => { entwurf = e; }, nachher: (stand) => {
          if (stand.stuecke.length) { e.leicht = stand.stuecke.map((x) => x.leicht).join('\n\n'); e.modell = stand.modell; e.status = 'maschinell'; e.pruefer = ''; }
        } });
      if (l) { l.entwurf = e; folge(l); }
    });
  }
  function folge(l) {
    knopf.disabled = true; ergebnis.replaceChildren();
    laufZeigen(lauf, l);
    l.erledigt.then((stand) => {
      if (!lauf.isConnected) return;
      knopf.disabled = false; frei.auffrischen();
      zeigeLauf(stand);
      zeigeErgebnis();
      if (stand.stuecke.length) $('#e-ergebnis-titel').focus();
    });
  }
  const zeigeLauf = (stand) => lauf.replaceChildren(stand.zustand === 'fehler' ? fehlerKasten(new Error(stand.fehler))
    : h('p', {}, h('strong', {}, t(stand.zustand === 'fertig' ? 'eigen.fertig' : 'eigen.abgebrochen'))));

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
        merkeZuletzt({ art: 'eigen', id: e.id, titel: e.titel });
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
        e.id ? h('button', { type: 'button', onclick: async () => { if (await dialog(t('eigen.loeschen.frage'), [], [[t('allg.ja'), true], [t('allg.nein'), false, true]])) { await api('eigener_loeschen', { id: e.id }); vergissZuletzt('eigen', e.id); if (schnelleArbeit.ergebnis?.id === e.id) schnelleArbeit.ergebnis = schnelleArbeit.stand = null; location.hash = '#/texte'; } } }, t('allg.loeschen')) : null));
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
  // Läuft die Übersetzung von diesem Text noch? Dann den Fortschritt zeigen. Ist sie fertig, aber noch nicht angesehen? Dann das Ende sagen.
  if (laufend?.entwurf === e) folge(laufend);
  else {
    if (laufFertig?.entwurf === e) { zeigeLauf(laufFertig.stand); laufFertig = null; }
    zeigeErgebnis();
  }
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
        } }, t('lizenz.entfernen'))), kontaktZeile());
      return;
    }
    const feld = h('textarea', { id: 'lizenz-feld', rows: 3, spellcheck: 'false', autocomplete: 'off', placeholder: 'KD1-…' });
    const fehler = h('div', {});
    // Zwei Schritte nebeneinander: 1. kaufen (im Internet), 2. den Schlüssel aus der E-Mail eingeben. Darunter: Kontakt für Fragen.
    const schritt = (nr, titel) => h('h3', { class: 'kauf-titel' }, h('span', { class: 'schritt-nr', 'aria-hidden': 'true' }, String(nr)), t(titel));
    lizenzOrt.replaceChildren(h('div', { class: 'kauf-schritte' },
      h('div', { class: 'kauf-schritt' }, schritt(1, 'kauf.titel'), h('p', {}, t('kauf.text')), h('p', { class: 'kauf-preis' }, t('kauf.preis')),
        h('div', { class: 'reihe' }, kaufLink()), h('p', { class: 'leise' }, t('kauf.hinweis'))),
      h('div', { class: 'kauf-schritt' }, schritt(2, 'kauf.schritt2'), h('p', {}, t('lizenz.hilfe')),
      h('label', { for: 'lizenz-feld' }, t('lizenz.feld')), feld, fehler,
      h('div', { class: 'reihe' }, h('button', { type: 'button', class: 'haupt', id: 'lizenz-los', onclick: async () => {
        fehler.replaceChildren();
        if (!feld.value.trim()) { fehler.replaceChildren(h('div', { class: 'kasten warnung', role: 'alert' }, h('p', {}, t('lizenz.leer')))); feld.focus(); return; }
        try {
          const neu = await api('lizenz_eingeben', { schluessel: feld.value });
          zeigeLizenz(neu, h('div', { class: 'kasten gut' }, h('p', {}, t('lizenz.ok'))));
          ansage(t('lizenz.ok'));
        } catch (e) { fehler.replaceChildren(h('div', { class: 'kasten warnung', role: 'alert' }, h('p', {}, String(e.message || e)))); feld.focus(); }
      } }, icon('schloss'), t('lizenz.knopf'))))),
      kontaktZeile());
  }
  const kontaktZeile = () => h('p', { class: 'kontakt-zeile' }, icon('brief'), h('span', {}, t('kontakt.frage'), ' ', kontaktLink()));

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
        knoepfe = [kaufLink(), h('a', { class: 'knopf', href: '#/einstellungen/lizenz' }, icon('schloss'), t('kauf.schluessel'))];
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
      [['lizenz', 'lizenz.titel'], ['lesen', 'ein.lesen'], ['vorlesen', 'ein.vorlesen'], ['uebersetzen', 'ein.ue'], ['technik', 'ein.technik']]
        .map(([id, name]) => h('a', { href: '#/einstellungen/' + id }, t(name)))),

    // 1. Vollversion freischalten: ganz oben, damit man den Lizenz-Schlüssel nach dem Kauf gleich findet.
    bereich('lizenz', 'lizenz.titel', lizenzOrt),

    // 2. Lesen: Schrift, Zeilen, Farben, Trennung. Das braucht man am häufigsten.
    bereich('lesen', 'ein.lesen', h('div', { class: 'karten-reihe breit' },
      karte('ein.schrift', h('div', { class: 'reihe' },
        h('button', { type: 'button', id: 'schrift-kleiner', onclick: () => schrift(-25) }, 'A−  ', t('ein.schrift.kleiner')),
        h('button', { type: 'button', id: 'schrift-groesser', onclick: () => schrift(25) }, 'A+  ', t('ein.schrift.groesser'))), schriftText),
      gruppe('ein.farben', ['hell', 'dunkel', 'kontrast'].map((k) => radio('kontrast', k, t('ein.farben.' + k), EIN.kontrast, (w) => einstellen({ kontrast: w })))),
      gruppe('ein.zeile', [1.5, 1.8, 2.1].map((z) => radio('zeile', z, t('ein.zeile.' + z), EIN.zeilenabstand, (w) => einstellen({ zeilenabstand: w })))),
      gruppe('ein.trennung', ['bindestrich', 'mediopunkt'].map((k) => radio('trennung', k, t('ein.trennung.' + k), EIN.trennung, (w) => einstellen({ trennung: w })))))),

    // 3. Vorlesen: Stimme, Art, Tempo. „Probe hören“ ist die Haupt-Aktion.
    bereich('vorlesen', 'ein.vorlesen', h('div', { class: 'karten-reihe breit' },
      stimmenOrt,
      h('div', { class: 'stapel' },
        gruppe('ein.art', ['sachlich', 'erzaehlend', 'dichterisch'].map((k) =>
          h('label', { class: 'wahl' }, h('input', { type: 'radio', name: 'vorleseart', value: k, checked: (EIN.vorleseart || 'sachlich') === k, onchange: () => einstellen({ vorleseart: k }) }),
            h('span', {}, h('strong', {}, t('ein.art.' + k)), h('br'), h('span', { class: 'leise' }, t('ein.art.' + k + '.hilfe')))))),
        gruppe('ein.tempo', [0.7, 1, 1.3].map((k) => radio('tempo', k, t('ein.tempo.' + k), EIN.tempo, (w) => einstellen({ tempo: w })))))),
      h('div', { class: 'reihe' }, vorleseKnopf(t('ein.probe'), () => [...probe.querySelectorAll('.satz')], 'haupt'), probe)),

    // 4. Übersetzen: nur die Antwort. Die Einzelheiten zum Sprach-Modell stehen unten bei Technik.
    bereich('uebersetzen', 'ein.ue', uebersetzenOrt),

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
// Hilfe: Fragen in Gruppen. Jede Frage klappt auf. Darin: Schritte mit Nummern, „Gut zu wissen“, „Bitte beachten“,
// ein Knopf zum Vorlesen und ein Weg zur passenden Seite. Die Texte stehen in sprachen/<sprache>.json unter „hilfe.gruppen“.
function seiteHilfe() {
  // {email} im Text: die E-Mail-Adresse für Fragen (siehe LINKS oben).
  const satz = (z) => h('span', { class: 'satz' }, z.replaceAll('{email}', LINKS.kontakt));
  // Weg zur passenden Seite. „kaufen“ und „kontakt“ öffnen den Browser oder das E-Mail-Programm.
  const weg = ([ziel, text]) => ziel === 'kaufen' ? linkNachAussen(LINKS.kaufen, 'knopf klein', icon('einkauf'), text)
    : ziel === 'kontakt' ? linkNachAussen('mailto:' + LINKS.kontakt, 'knopf klein', icon('brief'), text)
      : h('a', { class: 'knopf klein', href: ziel }, text, icon('pfeil_rechts'));
  const kasten = (art, titel, zeilen) => zeilen?.length ? h('div', { class: 'hilfe-kasten ' + art },
    h('p', { class: 'hilfe-kasten-titel' }, icon(art === 'achtung' ? 'hinweis' : 'haken'), satz(t(titel))), h('ul', {}, zeilen.map((z) => h('li', {}, satz(z))))) : null;
  const antwort = (f) => {
    const teil = h('div', { class: 'hilfe-antwort' },
      f.punkte ? h('ul', { class: 'hilfe-punkte' }, f.punkte.map((z) => h('li', {}, satz(z)))) : null,
      f.schritte ? h('ol', { class: 'hilfe-schritte' }, f.schritte.map((z, i) => h('li', {}, h('span', { class: 'schritt-nr', 'aria-hidden': 'true' }, String(i + 1)), satz(z)))) : null,
      f.schilder ? h('ul', { class: 'hilfe-schilder' }, f.schilder.map((k) => h('li', {}, schild(k), satz(t('status.' + k + '.lang'))))) : null,
      f.tasten ? h('dl', { class: 'hilfe-tasten' }, f.tasten.map(([taste, was]) => h('div', {}, h('dt', {}, h('kbd', {}, taste)), h('dd', {}, satz(was))))) : null,
      kasten('achtung', 'hilfe.achtung', f.achtung),
      kasten('gut', 'hilfe.gut', f.gut));
    teil.prepend(h('div', { class: 'reihe' }, vorleseKnopf(t('werk.vorlesen'), () => [...teil.querySelectorAll('.satz')], 'klein'),
      f.ziel ? weg(f.ziel) : null));
    return teil;
  };
  main().replaceChildren(h('h1', {}, t('hilfe.titel')), h('p', { class: 'hilfe-einleitung' }, t('hilfe.einleitung')),
    ...TEXTE['hilfe.gruppen'].map((g, i) => h('section', { class: 'hilfe-gruppe', 'aria-labelledby': 'hilfe-g' + i },
      h('h2', { id: 'hilfe-g' + i }, g.titel),
      g.fragen.map((f) => h('details', { class: 'hilfe-frage', ontoggle: (e) => { if (!e.target.open) vorlesen.stopp(); } },
        h('summary', {}, h('span', { class: 'blase', 'aria-hidden': 'true' }, icon(f.symbol)), h('span', { class: 'hilfe-frage-text' }, f.frage), icon('aufklappen', 'hilfe-pfeil')),
        antwort(f))))));
}

// ---------- Navigation ----------
const NAV = [['#/eigen', 'nav.eigen', 'stift'], ['#/texte', 'nav.texte', 'ordner'], ['#/', 'nav.bibliothek', 'buch'], ['#/einstellungen', 'nav.einstellungen', 'zahnrad'], ['#/hilfe', 'nav.hilfe', 'hilfe']];
// Seitenwechsel laufen nacheinander. So kann ein langsamer Wechsel keinen späteren überschreiben.
function route() { return (route.kette = (route.kette || Promise.resolve()).then(zeigeSeite, zeigeSeite)); }
// Am Seitenende führen „Zurück“ und „Nach oben“ weiter. Sie verdecken den Inhalt auch bei großer Schrift nicht.
function schwebeKnoepfe(oben, ziel, text) {
  $('#schwebe')?.remove();
  if (!oben) return;
  const leiste = h('nav', { 'aria-label': t('nav.seite'), id: 'schwebe', class: 'schwebe' },
    h('a', { class: 'knopf zurueck schwebe-zurueck', href: ziel }, icon('pfeil_links'), text),
    h('button', { type: 'button', class: 'schwebe-oben', onclick: () => {
      window.scrollTo({ top: 0, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
      oben.focus({ preventScroll: true });
    } }, icon('pfeil_oben'), t('allg.nach.oben')));
  document.body.append(leiste);

}

async function zeigeSeite() {
  vorlesen.stopp();
  route.fokus = null;
  // Eine kaputte Adresse (z. B. „%E0“) wirft beim Entschlüsseln einen Fehler. Dann gilt sie, wie sie ist.
  const [, seite = '', a, b] = (location.hash || '#/').slice(1).split('/').map((x) => { try { return decodeURIComponent(x); } catch { return x; } });
  const aktiv = seite === 'werk' ? '#/' : '#/' + seite;
  document.querySelectorAll('#haupt-nav a').forEach((l) => (l.getAttribute('href') === aktiv ? l.setAttribute('aria-current', 'page') : l.removeAttribute('aria-current')));
  if (seite === 'werk' && a) await seiteWerk(a, b);
  else if (seite === 'texte' && a) await seiteGespeicherterText(a);
  else if (seite === 'texte') await seiteMeineTexte();
  // 'werkzeuge': alle Werkzeuge (Wörter-Liste, Regel-Prüfung, Speichern). 'bearbeiten': ein Ergebnis weiter bearbeiten.
  else if (seite === 'eigen' && a === 'werkzeuge') await seiteEigen('neu');
  else if (seite === 'eigen' && a && a !== 'neu') await seiteEigen(a);
  else if (seite === 'eigen') seiteMeinText();
  else if (seite === 'einstellungen') await seiteEinstellungen(a);
  else if (seite === 'hilfe') seiteHilfe();
  else if (seite === 'start') seiteStart();
  else await seiteBibliothek();
  // Jede Seite außer dem Start hat oben links einen Weg zurück. Er führt eine Ebene nach oben und sagt, wohin.
  if (seite !== 'start') {
    const [ziel, name] = seite === 'werk' && a ? ['#/', 'zurueck.bibliothek'] : seite === 'texte' && a ? ['#/texte', 'zurueck.texte'] : seite === 'eigen' && /^\d+$/.test(a) ? ['#/texte/' + a, 'zurueck.text'] : seite === 'eigen' && a && a !== 'neu' ? ['#/eigen', 'zurueck.eigen'] : ['#/start', 'zurueck.start'];
    const oben = h('a', { class: 'knopf zurueck', href: ziel }, icon('pfeil_links'), t(name));
    main().prepend(oben);
    schwebeKnoepfe(oben, ziel, t(name));
    // Leseansicht: „Zurück zur Bibliothek“ und „Nach oben“ laufen mit (leistenMitlaufen). Auf den anderen Seiten stehen sie am Ende.
    leistenPruefen?.();
  } else schwebeKnoepfe(null);
  // Die Seite mit dem Ergebnis ist offen: Der Hinweis „Ihre Übersetzung ist fertig“ ist erledigt.
  if (laufFertig && location.hash === laufFertig.ziel) laufFertig = null;
  laufHinweis();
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
  $('#sprung').addEventListener('click', (e) => {
    e.preventDefault();
    main().focus();
    main().scrollIntoView({ block: 'start' });
  });
  $('#app-name').replaceChildren(h('a', { href: '#/start', title: t('nav.start') }, h('span', { class: 'logo' }, icon('buch')), appName()));
  $('#haupt-nav').setAttribute('aria-label', t('nav.name'));
  $('#haupt-nav').replaceChildren(...NAV.map(([ziel, name, s]) => h('a', { class: 'knopf', href: ziel }, icon(s), t(name))));
  // Im breiten Fenster: das Bild in der Seiten-Leiste unter dem Menü, auf jeder Seite.
  $('header').append(h('div', { id: 'lauf-hinweis', class: 'lauf-hinweis', role: 'status', hidden: true }), buecherwurm('seiten-bild'));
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
