// Die drei Motive ohne App-Ausschnitt verwenden dieselbe Kopfzeile, Schrift und Farbpalette wie die übrige Reihe.
module.exports = ({ akzent, papyrus, leise, karte = '#ffffff', schatten = '43, 41, 41' }) => {
  const hell = karte === '#ffffff';
  const stil = `<style>
    .beispiele, .vorteile { position: absolute; left: 70px; right: 70px; margin: 0; padding: 0; }
    .beispiele { top: 470px; }
    .beispiele section, .vorteile li { background: ${karte}; border-radius: 30px; box-shadow: 0 16px 38px rgba(${schatten}, ${hell ? '.14' : '.5'}); }
    .vorher { padding: 32px 44px; border: 3px solid ${papyrus}; }
    .beispiele h2 { font-size: 21px; line-height: 1.3; font-weight: 800; text-transform: uppercase; letter-spacing: .06em; margin: 0 0 12px; }
    .vorher h2 { color: ${leise}; }
    .beispiele p { margin: 0; font-weight: 600; }
    .vorher p { font-size: 26px; line-height: 1.5; }
    .pfeil { position: relative; height: 72px; color: ${akzent}; }
    .pfeil::before, .pfeil::after { content: ''; position: absolute; top: 50%; left: 50%; }
    .pfeil::before { width: 5px; height: 28px; background: currentColor; transform: translate(-50%, -50%); }
    .pfeil::after { width: 16px; height: 16px; border: solid currentColor; border-width: 0 5px 5px 0; transform: translate(-50%, -44%) rotate(45deg); }
    .nachher { padding: 28px 40px 34px 54px; border-left: 17px solid ${akzent}; }
    .nachher h2 { color: ${akzent}; }
    .nachher p { font-size: 34px; line-height: 1.4; }
    .grundgesetz .pfeil { height: 40px; }
    .grundgesetz .nachher p { font-size: 30px; line-height: 1.37; }
    .vorteile { top: 480px; list-style: none; display: grid; gap: 30px; }
    .vorteile li { display: grid; grid-template-columns: 54px 1fr; gap: 40px; align-items: center; padding: 24px 48px 24px 66px; min-height: 140px; }
    .vorteile strong { color: ${akzent}; font-size: 60px; line-height: 1; font-weight: 800; }
    .vorteile h2 { margin: 0 0 4px; font-size: 38px; line-height: 1.2; }
    .vorteile p { margin: 0; font-size: 26px; line-height: 1.35; color: ${leise}; font-weight: 600; }
  </style>`;

  function vergleich(original, leicht, klasse = '') {
    return `${stil}<div class="beispiele ${klasse}">
      <section class="vorher"><h2>Vorher · Original</h2><p>${original}</p></section>
      <div class="pfeil" aria-hidden="true"></div>
      <section class="nachher"><h2>Nachher · Leichte Sprache</h2><p>${leicht.join('<br>')}</p></section>
    </div>`;
  }
  const vorteile = [
    ['Offline nach der Einrichtung', 'Einmal Sprach-Modell und Stimmen laden. Danach läuft alles auf Ihrem Computer.'],
    ['Ihr Text bleibt bei Ihnen', 'Er wird nicht ins Internet geschickt.'],
    ['Schlüssel ohne Internet', 'Die Vollversion schalten Sie mit Lizenz-Schlüssel frei.'],
  ];
  return [
    ['01-leicht-gelesen.png', {
      zeile1: 'Schwer rein.', zeile2: 'Leicht raus.', unter: 'Zum Vorlesen · offline nach der Einrichtung',
      // Der Anfang vom Faust-Monolog. Die Leichte Sprache ist die aus der Bibliothek der App.
      inhalt: vergleich('Habe nun, ach! Philosophie, / Juristerey und Medicin, / Und leider auch Theologie! / Durchaus studirt, mit heißem Bemühn.', [
        'Ich habe 4 Fächer studiert:',
        'Philosophie, Recht, Medizin und Religion.',
        'Ich habe mir große Mühe gegeben.',
      ]),
    }],
    ['07-ohne-internet.png', {
      zeile1: 'Offline.', zeile2: 'Auf Ihrem PC.', unter: 'Nach der Einrichtung braucht die App kein Internet.',
      inhalt: stil + '<ol class="vorteile">' + vorteile.map(([titel, text], i) =>
        `<li><strong>${i + 1}</strong><div><h2>${titel}</h2><p>${text}</p></div></li>`).join('') + '</ol>',
    }],
    ['09-grundgesetz.png', {
      zeile1: 'Grundgesetz.', zeile2: 'Leicht gelesen.', unter: 'Der Anfang in Leichter Sprache.',
      inhalt: vergleich('Das Deutsche Volk bekennt sich darum zu unverletzlichen und unveräußerlichen Menschenrechten als Grundlage jeder menschlichen Gemeinschaft, des Friedens und der Gerechtigkeit in der Welt.', [
        'Deutschland sagt:',
        'Alle Menschen haben Menschen-Rechte.',
        'Diese Rechte darf niemand wegnehmen.',
        'Die Menschen-Rechte sind wichtig für Frieden und Gerechtigkeit auf der Welt.',
      ], 'grundgesetz'),
    }],
  ];
};
