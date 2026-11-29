# Phase 4A.1 · Erweiterbare Designarchitektur

## Ausgangspunkt und Umsetzung

Die GTK-Oberfläche hatte eine gemeinsame Fensterhierarchie, ein
CSS-Stylesheet und separate Anpassungen in der Playerleiste. Das Layout
reagierte auf jede Änderung der Fenster-CSS-Klassen und las daraus den
Original- und Kompaktzustand. Auch bei einer neuen Coverfarbe lud die
Darstellungsverwaltung das gesamte Stylesheet.

Die Profilauswahl wird jetzt als stabile ID gespeichert. Die Registrierung
prüft Metadaten, Versionskompatibilität und Standardwerte. GTK bezieht die
Anordnung der Playerleiste aus typisierten Layoutoptionen. Dabei werden die
bereits vorhandenen Widgets verschoben. Eine neue Akzentfarbe aktualisiert
lediglich den Akzentprovider. Der Suchbereich, seine Tastenkürzel,
Bibliothek, Warteschlange und Kontobereich bleiben gemeinsame Komponenten.

Die vorhandenen Darstellungswerte werden aus `appearance.ini` im aktiven
geschützten Profil gelesen. Das geschieht beim Start ohne Schreibzugriff.
Beim nächsten Speichern wird die Profil-ID geschrieben, und frühere Builds
können die vorhandenen Schlüssel weiter lesen. App-ID, Wallet-Format,
Datenbankpfade und Flatpak-Manifest sind identisch mit Phase 3F.2. Die neuen
Pfade betreffen ausschließlich gebündelten Designcode und CSS.

[Designvertrag v1 und Sicherheitsgrenzen für spätere Pakete](DESIGN-INTERFACE.md)

## Betroffene Dateien

| Datei | Aufgabe |
| --- | --- |
| `gtk-module/src/ui/design.rs` | Metadaten, Fähigkeiten, Standards, Layoutoptionen, Registrierungsprüfung und Rückfall. Der Deskriptor kann eingebettete oder später zur Laufzeit bereitgestellte geprüfte Werte aufnehmen. |
| `gtk-module/src/ui/appearance.rs` | Anwendung von Farbschema, Dichte, Effektfähigkeit und Akzent auf GTK. Benachrichtigung der Playerleiste bei Layoutänderung. |
| `gtk-module/src/ui/appearance/settings.rs` | Unabhängige Darstellungswünsche und Übernahme der bestehenden Werte. |
| `gtk-module/src/ui/appearance.css`, `gtk-module/src/ui/appearance/plasma.css` | Basis-CSS, Profil-CSS und Token für Bibliothekskacheln. |
| `gtk-module/src/ui/now_playing_bar.rs`, `gtk-module/src/ui.rs` | Einbindung der Layoutoptionen und Registrierung des Designmoduls. |
| `ROADMAP.md`, `CHANGELOG.md`, `gtk-module/README.md`, `gtk-module/QA.md` | Entwicklungsstand, Bedienung und Prüfungen. |

## Prüfergebnisse

| Prüfung | Ergebnis |
| --- | --- |
| Linux-Workspace ohne GTK und Qobuz-Netzwerktests | Bestanden mit dem eingecheckten Lockfile und SQLx-Offline-Metadaten. |
| Qobuz-Client-Unit-Tests | 6 bestanden. Testdaten und lokale Fixtures waren synthetisch. |
| GTK im GNOME-50-SDK mit Xvfb | 20 bestanden, einschließlich Displaytest. Gemessene Kachel-Covergrößen 200, 156 und 128. Die bisherige Zeitleistenanordnung, Playeraktionen, Cover-Farbprobe, Kontobereich und Suche werden geprüft. |
| Frische und vorhandene geschützte Profile | Tests verwenden isolierte Profilpfade. Frische Einstellungen lösen die Standards auf. Alte Werte einschließlich AMOLED, Kompaktheit und Coverakzent bleiben erhalten und sind nach dem Speichern wieder lesbar. Die bestehende GTK-Regression prüft weiterhin verschlüsselte Dateien mit synthetischen Schlüsselwerten. |
| Defekte und inkompatible Designs | Tests prüfen unbekannte und doppelte IDs, eine inkompatible Version, ungültige Vorgaben, ein defektes Profil-CSS und den Rückfall. |
| Format, Clippy und Bau | Formatprüfung, Clippy für Workspace und GTK mit `-D warnings` sowie der GTK-Build im SDK bestanden. |
| GitHub Actions und x86_64-Test-Flatpak | Der CI-Lauf zum Commit in [Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks) baut das installierbare Artefakt `qobine-plasma-test-x86_64` und prüft SQLite im installierten Paket. |

Der erste Displaylauf maß nach dem Klassenwechsel die frühere GTK-Größe.
Der Test wartet nun auf die Layoutaktualisierung des dargestellten
Fensters und prüft danach die tatsächlichen Maße. Die während der
Entwicklung gemeldeten Clippy-Hinweise sind behoben.

## Abnahme und Folgeschritte

Offen ist der praktische Durchlauf unter CachyOS mit KDE Plasma und Wayland.
Dazu gehören das Update einer vorhandenen Installation, die optische
Prüfung bei 100, 125 und 150 Prozent Skalierung, Tastaturfokus, F11/Esc,
wechselnde Coverakzente und Wiedergabe mit einem realen Konto. Xvfb prüft
GTK unter X11 und simuliert weder Plasma noch ein Audiogerät. Regelwerte
und Ressourcenlimits eines importierbaren Pakets sind Abnahmepunkte
für Phase 4A.4.

Die technische Komplexität war mittel. Profilvertrag und Persistenz
ließen sich getrennt von GTK-Stilauflösung, Layout und Paketprüfung
testen. Das größte Regressionsrisiko war ein Unterschied im sichtbaren
Layout bei unveränderten Einstellungen. Der Displaytest deckt die
bisherigen Covermaße und Anordnungen ab. Die manuelle Abnahme erfordert
den realen Desktop und die bestehende Qobuz-Sitzung.

4A.2 bis 4A.4 stehen zur gesonderten Freigabe an. Discord, Frosted und
Manga haben eigene Phasen.


## Nachbesserung nach dem Plasma-Praxistest

### Befund

Der Praxistest unter CachyOS mit KDE Plasma und Wayland meldete einen
Hänger beim Verkleinern. Der frühere Libadwaita-Breakpoint am Fenster
setzte für die Größenberechnung das Minimum seines gesamten Inhalts
herab. In der synthetischen X11-Reproduktion stand das Fenster bei
350 px Innenbreite, obwohl seine Navigation mindestens 529 px und die
sichtbare Playerleiste 505 px benötigten. Libadwaita meldete, dass sein
Inhalt den verfügbaren Platz überstieg. Headless Wayland zeigte beim
Wechsel der Navigation zudem eine beobachtete Unterbrechung des
Eventloop-Heartbeats über das ursprüngliche 70-ms-Testintervall. Ein
dauerhafter Freeze mit KWin ließ sich im Container nicht nachstellen.

Der hohe Platzbedarf kam aus der Titelzeile der Navigation, den
Mindestspalten der Bibliotheksraster und der horizontalen Playerleiste.
Die Playerleiste ordnete vor dem Fix bei Profil- und Vollbildwechseln
ihre Zeitleiste um. Ein Zusammenhang der Fensterbreite mit dieser
Umordnung ließ sich beim Reproduzieren nicht feststellen.

### Korrektur

- GTK meldet das tatsächliche Minimum der Kinder wieder an den
  Compositor. Die Navigation reagiert auf die zugeteilte
  GDK-Oberflächenbreite. Ein Wechsel wird erst nach dem Layout
  angewandt. Eine ausstehende Änderung wird zusammengefasst und gegen
  die neueste Breite geprüft. Die Navigation klappt bis 760 sp ein
  und oberhalb von 784 sp wieder aus. Der Abstand verhindert
  aufeinanderfolgende Zustandswechsel nahe der Grenze.
- Die Bibliotheksseiten bestimmen ihren Platzbedarf einzeln.
  Katalogsuche und Fenstersteuerung bleiben in der Kopfzeile.
  Filter, Sortierung und Playlist-Erstellung stehen in einer
  Werkzeugzeile. Lange Bibliothekstitel können umbrechen, und die
  Raster kommen mit einer Spalte aus.
- Die Playerleiste nutzt Adwaitas umbrechendes Layout. Ihre
  Bedienelemente einschließlich Lautstärke, Gerätewahl und Zeitleiste
  bleiben bei schmalen Fenstern verfügbar. Titel und Metadaten lassen
  sich kürzen. Die Zeitleiste wird durch das Ziehen der Fensterkante
  nicht neu eingehängt.
- Der bestehende Vollbildmodus wird über F11 und Esc bedient. Der
  Ausbau zur funktional eigenständigen Now-Playing-Ansicht ist in
  Phase 4A.2 eingeordnet. Die jeweiligen Profile gestalten die Ansicht
  später visuell.

Betroffen sind der Aufbau des GTK-Fensters in `gtk-module/src/lib.rs`,
Navigation und Bibliothekswerkzeuge in `ui/app_shell.rs`, Playerleiste in
`ui/now_playing_bar.rs`, die Bibliotheks- und Detailansichten sowie der
Displaytest unter `ui/app_shell/resize_test.rs`. App-ID, geschütztes Profil,
Zugangsdaten und Flatpak-Berechtigungen werden aus dem bestehenden
Paketstand übernommen.

### Prüfungen der Nachbesserung

- Alle 20 GTK-Tests liefen im GNOME-50-SDK unter X11/Xvfb. Der
  Resize-Test lief zusätzlich unter headless Weston und in Xvfb mit
  einem EWMH-Testfenstermanager. Beide Vollbildläufe prüften die
  F11-/Esc-Bindungen und aktivierten die zugehörigen Fensteraktionen
  mit bestätigtem Vollbild- und Rückkehrzustand.
- Der Resize-Test wiederholt das Verkleinern und Vergrößern über
  200 Breitenvorgaben mit aktivem Filter und Positionsupdates.
  Er prüft beide bisherigen Designs, Normal- und Kompaktdichte,
  Farbschemata, Coverakzente und den Zugriff auf die Bibliotheksaktionen.
  Die schmale Innenbreite lag bei höchstens 365 px. Der Eventloop
  lieferte in jeder Testreihe weiter Heartbeats. Nach den Größenwechseln
  blieb der Zustand der Navigation stabil.
- Die Prozess-CPU unter Software-Rendering beanspruchte während der
  Testreihe 5,10 Sekunden in 8,28 Sekunden unter X11 und 6,60 Sekunden
  in 8,81 Sekunden unter Weston. Die Messung erfasst den GTK-Prozess
  einschließlich Renderer und synthetischer Positionsupdates. Sie
  belegt keinen CPU-Wert für KWin oder ein reales Audiowiedergabeszenario.
- Workspace- und Qobuz-Unit-Tests, Formatprüfung, Clippy und der
  GTK-SDK-Build waren erfolgreich. Der [CI-Lauf in Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
  baut das x86_64-Test-Flatpak und prüft SQLite im installierten Bundle.

Der Displaytest zeigte während der Entwicklung einen weiteren
GTK-Messhinweis für leere Künstler- und Playlistcover. Die Kacheln
geben dem Platzhalter jetzt eine quadratische Fläche. Der Hinweis
trat in den abschließenden Durchläufen nicht erneut auf. Beim direkten
Sprung von sehr breit auf sehr schmal musste der Test die schmale
Größenvorgabe nach dem Einklappen erneut senden. GTK hatte die erste
Vorgabe anhand der vorherigen Seitenleistenbreite begrenzt.

Offen bleiben manuelles Ziehen der Fensterkante unter KWin,
Plasma-Skalierung und der Durchlauf mit tatsächlicher Audiowiedergabe.
