# Phase 4A.5 · Bedienung und persönliche Darstellungsgrößen

Beim praktischen Ausprobieren unter CachyOS mit KDE Plasma und Wayland
funktionierte Search My Music grundsätzlich. Die vollständige
Einzeltestmatrix von 4A.4 bleibt offen. [Phase 4A.4](PHASE-4A4.md)

## Bedienung

Die feste Seitenleiste gruppiert Discover unter Browse und Alben, Künstler,
Playlists sowie Titel unter My Music. Die Warteschlange bleibt direkt
erreichbar. Der Hauptkopf bietet kurze Wege zum Qobuz-Konto und zu
Preferences. Die Ansichten haben einen gemeinsamen Suchknopf. Innerhalb
der Suche wechselt die sichtbare Bereichsauswahl zwischen Qobuz catalog
und My Music. Der Suchtext wird übernommen, bereits verfügbare Ergebnisse
und der Bibliotheksindex bleiben je Bereich getrennt. Zurück aus einem
Trefferdetail stellt die Suche wieder her. Schließen führt zur
ursprünglichen Ansicht. Filter bleiben an die jeweilige Bibliotheksansicht
oder Playlist gebunden. Ihre Beschriftung nennt den gefilterten Inhalt.
Die gewählte Sortierung steht direkt auf dem Auswahlknopf.

Preferences teilt die vorhandenen Optionen auf **Appearance**,
**Playback** und **Storage** auf. Die Tastenkürzelübersicht im App-Menü
liest ihre Belegungen aus den GTK-Aktionen.

| Tastenkürzel | Aktion |
| --- | --- |
| Strg+K | Qobuz-Katalogsuche |
| Strg+Umschalt+F | My Music |
| Strg+F | Aktuelle Bibliotheksansicht oder Playlist filtern |
| Strg+, | Preferences |
| Strg+Umschalt+A | Qobuz Account |
| Strg+? | Tastenkürzel |
| F11 / Esc | Now Playing ein- oder ausblenden / verfügbare Suche oder Now Playing schließen |
| Strg+Q | Beenden |

**Appearance** bietet Automatic, Small, Medium und Large jeweils für
Albumkacheln, Titelzeilen und Titelcover. Explizite Werte gelten in
Original und Classic. Albumcover erhalten mindestens 112, 156 oder
224 logische Pixel, Titelcover 24, 40 oder 64. Titelzeilen wählen ein
Mindestmaß von 36, 56 oder 84 logischen Pixeln plus Innenabstand und
wachsen bei größerem Cover oder mehreren Textzeilen. Automatic verwendet
das Profil- und Größenverhalten der gemeinsamen Oberfläche. Ungültige
Werte entsprechen Automatic. Die Werte werden in der vorhandenen
`appearance.ini` des geschützten Profils gespeichert.
[Designvertrag](DESIGN-INTERFACE.md)

## Wiedergabe

Die Längen von Titel, Interpret, Album und Uhrzeit flossen vorher in die
natürliche Breite der Playergruppen ein. Jetzt hat der Metadatenbereich
eine von seinem Text unabhängige horizontale Anforderung. Die Zeiten
haben feste Spalten. Vollständige Texte sind per Tooltip zugänglich.
Die GTK-Container brechen die bestehenden Gruppen bei knapper Breite um.
Standard zeigt einen horizontalen Regler direkt bei den Ausgabeaktionen,
Compact nutzt den Lautsprecherknopf und Now Playing einen größeren
Regler. Alle drei Regler verwenden eine GTK-Adjustment und denselben
Player- und MPRIS-Lautstärkezustand. Regelung und Speicherung laufen
weiter über die bestehende App-Lautstärke. Die angezeigte Audioqualität
bleibt ein Qobuz-Katalogwert.

- **Shuffle remaining tracks** mischt wie bisher die Titel nach dem
  aktuellen Eintrag.
- **Reshuffle entire queue** startet einen neuen Durchlauf mit dem
  aktuellen Queue-Eintrag an erster Stelle. Der laufende Stream und
  seine aktuelle Position bleiben bestehen. Alle übrigen Einträge,
  einschließlich gespielter Titel und Duplikate, werden neu gemischt.
  Die kanonische Reihenfolge bleibt für Shuffle aus gespeichert. Bei
  deaktiviertem Shuffle kehrt der aktuelle Eintrag an seine Position in
  dieser Reihenfolge zurück.
- **Playlist Shuffle Play** lädt weiterhin die vollständige Playlist und
  startet ihre zufällige Wiedergabe. Die gespeicherte Playlist bleibt
  erhalten.

Die normale Vor-/Zurück-Regel und Repeat-Modi gelten für den neuen
Durchlauf. Repeat One wiederholt nur beim automatischen Wechsel.
Repeat All springt vom Ende zum Anfang und umgekehrt. Bei einem regulären
Neustart bleiben die Queue, der gewählte Eintrag und die Modi erhalten.
Die laufende Audiozeit wird wie bisher nicht über den Prozessneustart
gespeichert. Abmelden entfernt den aktiven Queue-Zustand. Für vorbereitete
Folge-Audioausgabe verwendet Reshuffle den bestehenden Mechanismus:
vorbereiteten Folgetitel verwerfen oder einen bereits begonnenen Übergang
abschließen. Der neue Befehl ist lokal. Qobuz-Connect-Queues und die
Steuerung eines entfernten Disconnect-Geräts unterstützen ihn nicht.
MPRIS zeigt den bestätigten Shuffle-/Repeat-Zustand über Standardfelder.

## Prüfung

Automatisierte Prüfungen verwenden synthetische Daten. GTK-Tests decken
Original und Classic, beide Navigationen, beide Playergrößen, Fenster-
und Profilwechsel, Now Playing, aktive Filter und Sortierung sowie
Größenwerte ab. Der Warteschlangentest prüft 10.000 Einträge, Duplikate,
REST/SSE-Abgrenzung des Befehls, den aktiven Eintrag und Repeat. Der
SQLite-/Player-Test simuliert eine laufende Wiedergabe, prüft die
unveränderte Position während Reshuffle und kontrolliert die Abmeldung.
Die Katalogsuche und der nach Konto getrennte My-Music-Index behalten
ihre eigenen Ergebnis- und Ladezustände.
[CI und Testpakete](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

Linux-Workspace-Tests, 12 Qobuz-Unit-Tests, Formatprüfung und
reguläres Clippy für GTK und den Workspace bestanden. Je 24 GTK-Tests
unter X11/Xvfb und headless Weston mit aktivem AT-SPI bestanden.
Zwischen 375 und 970 logischen Pixeln blieben die gemessenen
X-Positionen der drei Transporttasten sowie Position und Breite der
Zeitleiste bei den getesteten Metadatenwechseln für beide Profile und
Playergrößen gleich. Die Resize-Tests zählten null Root-Wechsel.
Das Library-Fixture mit 35.000 Titeln benötigte rund 211–293 ms Aufbauzeit
und insgesamt rund 4–7 ms für drei Suchen. Die Messwerte stammen aus der
Testumgebung und umfassen keinen Netzabruf.

### Praktische Abnahme auf KDE Plasma und Wayland

1. Im bestehenden geschützten Profil aktualisieren. Anmeldung, Bibliothek
   und gespeicherte Einstellungen prüfen. In Original und Classic alle
   drei Größen unabhängig ändern und nach einem Neustart kontrollieren.
2. In Standard- und Kompaktnavigation den Suchknopf, Strg+K, Strg+Umschalt+F
   und Strg+F verwenden. Mit derselben Anfrage den Bereich wechseln,
   ein Detail öffnen und zurückkehren. Bei unterbrochenem Netz den
   Bibliotheksstatus prüfen. Konto, Preferences, Sortierung und
   Tastenkürzel mit der Tastatur öffnen.
3. Bei schmalem und breitem Fenster sehr kurze und lange Titel wechseln.
   Die Transportknöpfe und die Zeitleiste sollen am selben Ort bleiben.
   Fenster während der Wiedergabe und bei geöffneten Menüs mehrfach
   verkleinern. Lautstärke auf Standard, Compact und in Now Playing
   prüfen. Mit F11 öffnen und mit Esc zur vorherigen Ansicht zurückkehren.
4. Eine Queue mit Duplikaten bis zu einem späteren Eintrag abspielen.
   Verbleibende Titel mischen, dann die ganze Queue neu mischen.
   Titel und Audiozeit müssen während des Neumischens erhalten bleiben.
   Gespielte Einträge müssen wieder folgen können. Shuffle aus, Repeat,
   Wiederanlauf und Abmelden prüfen.

Praktische Wiedergabe mit echter Qobuz-Anmeldung, maßstabsabhängige
KWin-Darstellung, gleichzeitige externe Bibliotheksänderungen sowie
Qobuz Connect und Disconnect auf realen Geräten bleiben offen.
Stummschaltung mit Wiederherstellung ist zurückgestellt, weil der
gemeinsame Playerzustand derzeit nur einen Lautstärkewert führt.
Die normale Queue verwendet weiterhin eine ListBox. Der Test mit
10.000 Einträgen misst das Modell. Die Anzeigeleistung einer Queue
dieser Größe auf realer Hardware bleibt offen. Raster-/Listenwechsel,
Anheften und zusätzliche Seitenleisten sind mögliche spätere Aufgaben.
