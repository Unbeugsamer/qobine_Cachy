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

Dieser Abschnitt dokumentiert den ersten Korrekturversuch. Beim
darauffolgenden Praxistest blieb der Hänger bestehen. Die zweite
Nachbesserung ersetzt den größenabhängigen Navigationswechsel.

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

## Zweite Nachbesserung · Stabile Navigation

### Diagnose

Der erneute Praxistest unter CachyOS, KDE Plasma und KWin meldete den
Hänger mit teilweise noch reagierendem Navigationspfeil. Der beobachtete
Thread lag bei 72,3 Prozent CPU. Der GDB-Stack führt über Rooting,
`GtkActionMuxer`, einen GTK-Menüknopf und dessen Accessible-Kontext.
Die mehrfachen `primary_accel_changed`-Frames können durch die
Weitergabe an Beobachter in verschachtelten Aktionsgruppen entstehen.
Der Stack allein belegt weder einen Zyklus noch AT-SPI als Auslöser.

- Im vorigen Stand setzte `bind_adaptive_navigation` nach einem
  GDK-Layoutsignal im Idle-Callback `collapsed`. Die Hysterese in
  `collapse_for_width` begrenzte Breitenwechsel. Jeder tatsächliche
  Wechsel führte trotzdem durch `AdwNavigationSplitView::update_collapsed`.
  Libadwaita hängt dabei Sidebar und Inhalt aus und wechselt
  zwischen zwei Teilcontainern und einem inneren `AdwNavigationView`.
  Der äußere `AdwNavigationView` für Detailseiten bleibt bestehen.
  GTK aktualisiert beim Rooting die Eltern der Aktionsgruppen und
  verteilt Änderungen an Aktionen und Beschleunigern.
  [Libadwaita 1.9.3](https://github.com/GNOME/libadwaita/blob/1.9.3/src/adw-navigation-split-view.c) · [GTK 4.22.4](https://github.com/GNOME/gtk/blob/4.22.4/gtk/gtkactionmuxer.c)
- `connect_activated` und `connect_selected_notify` setzten zuvor
  beide `show_content`. Auch die Such- und Filteraktionen setzten
  diesen Zustand. `connect_visible_child_notify` synchronisiert
  die aktive Bibliotheksseite mit der Auswahl. Die zusätzliche
  Bindung zwischen `collapsed` und den Fensterknöpfen der Sidebar
  konnte bei einem Wechsel weitere GTK-Updates auslösen. Es gibt
  keinen Messnachweis, dass diese Signale endlos wiederholt wurden.
- Im instrumentierten Vorgänger traten mit headless Weston und
  aktivem AT-SPI 32 Root-Änderungen am Sortierknopf bei 16
  Navigationswechseln auf. Das bestätigt die betroffene
  Widget-Hierarchie. Der anhaltende Hänger ließ sich im Container
  auch mit AT-SPI nicht auslösen. Weston ersetzt weder KWin noch
  dessen interaktive Größenänderungen, Skalierung und Desktopdienste.
- GNOME Runtime 50 lud im lokalen Flatpak GTK **4.22.4** und
  Libadwaita **1.9.3**. SDK und Runtime stimmten beim Nachweis überein.
  Die geprüften Upstream-Versionshinweise nennen unter anderem
  Wayland- und Popover-Korrekturen in GTK 4.22.5 und Tab-Korrekturen
  in Libadwaita 1.9.4. Eine bestätigte Korrektur für den beobachteten
  Aktionspfad ließ sich daraus nicht ableiten. Der direkte Zugriff
  auf die GNOME-GitLab-Issues war aus dem Container gesperrt.
  [GTK 4.22.5 NEWS](https://github.com/GNOME/gtk/blob/4.22.5/NEWS) · [Libadwaita 1.9.4 NEWS](https://github.com/GNOME/libadwaita/blob/1.9.4/NEWS)
- `main.rs` ruft `gtk_module::init` in genau einem Tokio-Blocking-Task
  auf. Dieser Thread initialisiert Libadwaita, erstellt die Anwendung
  und führt deren GLib-Eventloop aus. `tokio-rt-worker` ist deshalb
  mit dem beobachteten GTK-Stack vereinbar. Die Messungen belegen
  keinen für den Hänger relevanten Threadwechsel. Für spätere
  Stacks zeigt `flatpak ps --columns=instance,pid,child-pid,application`
  die Prozess- und Kind-PID aus Host-Sicht. `NSpid` in
  `/proc/<Host-PID>/status` zeigt die Zuordnung zum PID-Namensraum.

### Änderung und Einschränkung

In der Hauptansicht bleibt das vorhandene `AdwNavigationSplitView`
ausgeklappt, mit Symbolen, Beschriftungen und markierter Auswahl.
Der GDK-Größenhandler, die Umschaltschwellen, die Fensterknopfbindung
und die Schreibpfade für `show_content` entfallen. Der normale
GTK-Messpfad berechnet die Mindestbreite aus der sichtbaren
Seitenleiste und dem aktuellen Inhalt. Der Navigationspfeil für
die eingeklappte Sidebar entfällt mit diesem Modus. Die Bibliothek,
Warteschlange, Entdecken, Suche, Kontozugang und Einstellungen
bleiben erreichbar. Detailseiten und Vollbild behalten ihre
bestehenden Aktionen. Die umbrechende Playerleiste und die
Bibliothekswerkzeuge stammen aus der ersten Nachbesserung.

Die kompakte Symbolleiste ist für 4A.2 vorgesehen. `AdwSidebarMode`
in 1.9.3 bietet Sidebar- und Seitendarstellung. Für eine Symbolleiste
wird deshalb eine gemeinsame, zugängliche Darstellung derselben
Auswahl und Aktionen benötigt. Eine spätere adaptive Einstellung
soll Beschriftungen in der bestehenden Hierarchie wechseln. Standard,
Kompakt und Adaptiv samt profilspezifischen Standardwerten sind in
der Roadmap beschrieben.

Die Laufzeitänderungen liegen in `gtk-module/src/lib.rs` und
`gtk-module/src/ui/app_shell.rs`. Der erweiterte Displaytest liegt in
`gtk-module/src/ui/app_shell/resize_test.rs`. App-ID, geschütztes Profil,
GTK-Threading, Barrierefreiheit und Flatpak-Berechtigungen behalten
ihre bisherigen Einstellungen.

### Prüfungen

| Prüfung | Ergebnis |
| --- | --- |
| GTK-Tests mit laufendem AT-SPI-Bus | Jeweils 20 bestanden unter X11/Xvfb mit EWMH-Testfenstermanager und unter headless Weston. Sortierknopf und Popover verwendeten `GtkAtSpiContext`. Der Test öffnete das Menü programmatisch ohne Zeiger-Grab. |
| Fenstergrößen, Navigation und Vollbild | Jeweils über 200 Breitenvorgaben bei simuliertem Wiedergabefortschritt, Original und Classic sowie normaler und kompakter Dichte. Die kleinste Innenbreite lag bei 467 px mit den Testdaten. Beide Seiten und der Sortierknopf meldeten während der Größenänderungen zusammen **0 Root-Wechsel**. Seitenwechsel, Bibliotheksfilter, Sortiermenü, `Ctrl+K` aus einer Detailseite und die Vollbildaktionen waren bedienbar. |
| Eventloop und CPU | Unter X11 316 Heartbeats und 1,61 s CPU-Zeit des GTK-Threads in 7,25 s Testzeit. Unter Weston 310 Heartbeats und 1,73 s GTK-Thread-CPU in 7,99 s. Die nächsten 500 ms ohne Größenänderung lagen bei 0,05 s und 0,02 s GTK-Thread-CPU. Das sind lokale Messwerte mit synthetischen Daten und Software-Rendering, ohne direkten Vergleich mit KWin. |
| Workspace-Tests, Qobuz-Unit-Tests, Format, Clippy und SDK-Build | Bestanden. |
| GitHub Actions und x86_64-Test-Flatpak | Das installierbare Artefakt und die Prüfung der gebündelten SQLite-Version gehören zum [CI-Lauf in Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks). |

Der erste Versuch, das Menü in der headless-Wayland-Fixture zu öffnen,
blieb ohne Zeigerereignis aus. Die Fixture nutzt deshalb ein
Popover ohne automatischen Grab. Das installierbare Programm
behält die üblichen Popover-Einstellungen.

Offen bleiben ein weiterer Praxistest mit KWin, echter Wiedergabe
und Plasma-Skalierung sowie der genaue Auslöser des dort gemeldeten
Hängers. Die neue Regression prüft das Entfernen des nachgewiesenen
Rooting-Pfads.
