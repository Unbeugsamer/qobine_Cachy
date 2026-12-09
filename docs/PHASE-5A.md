# Phase 5A · Frosted / Floating Glass

Frosted ist als integriertes Profil unter **Preferences → Appearance → Design
profile** verfügbar. Classic bleibt Standard, die letzte Profilauswahl und
alle persönlichen Größen behalten ihre bisherigen Einstellungen. Die
Abschlusskorrekturen von 4A.5 hat der Nutzer auf Basis von `1dd2ec1`
unter KDE Plasma und Wayland abgenommen. [Phase 4A.5](PHASE-4A5.md#abschluss-nach-der-plasma-abnahme)

## Gestaltung

Die bereitgestellten SVGs und die Referenz zur Effektstärke bestimmen die
Anordnung. Ein gemeinsamer Hintergrund bleibt zwischen dem linken Dock,
der oberen Werkzeugleiste und dem eingerückten Player sichtbar. Titel und
kontextbezogene Werkzeuge der Bibliothek bilden zwei Zeilen. Die Verläufe
bleiben hinter den Inhalten sichtbar, Titellisten verwenden hauptsächlich
Abstände und Auswahlfarben zur Gliederung. Standard behält Browse und My
Music mit Beschriftungen, Compact verwendet dieselbe scrollbare Navigation
mit Symbolen, Tooltips und zugänglichen Namen. Auch Off behält die Geometrie.

Album-, Playlist- und Künstlerseiten behalten die vorhandenen Titel,
Metadaten und Aktionen. Ihre aufgehellten oder abgedunkelten Kopfbereiche
verwenden das jeweilige Cover als lokale Farbquelle. Now Playing setzt das
Cover und die Informationen nebeneinander, bündelt Transport und Zeitleiste
und gruppiert Lautstärke und Ausgabeoptionen separat. Katalogwerte bleiben
als Katalogwerte gekennzeichnet. Die Warteschlange bleibt im Kopfbereich
von Now Playing erreichbar. Das Hauptfenster behält Account, Preferences,
Fenstersteuerung, Suche und den getrennten lokalen Filter.

Die öffentlichen Apple-Music-Seiten zeigen eine klare Trennung von
Navigation, Suchfunktion und Inhaltsfläche. TIDALs Desktop-Anleitung zeigt
die zentrale Rolle der Katalogsuche. Die KDE-Richtlinien stützen
kontextbezogene Leisten, sichtbaren Fokus und verständliche Gruppierung.
Für Glasflächen nutze ich GTK-Hintergründe und abgestufte Deckkraft. GSK
zeichnet ausschließlich den anwendungsinternen Coverhintergrund. Die
Einbettung in bestehende GTK-Container erhält native Tastaturbedienung und
Größenberechnung. [Apple Music](https://music.apple.com/us/new) ·
[TIDAL Desktop](https://support.tidal.com/hc/en-us/articles/201314931-Search-and-Share-on-Desktop) ·
[KDE HIG](https://develop.kde.org/hig/layout_and_nav/) ·
[GTK-Snapshot](https://docs.gtk.org/gtk4/method.Snapshot.push_blur.html) ·
[Libadwaita WrapBox](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.WrapBox.html) ·
[gtk-rs](https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/struct.Snapshot.html)

### Weitere technische Referenzen

- **Amberol** speichert zum Cover eine Palette. Bei geänderten Songs
  setzt es CSS-Farbvariablen und zeichnet Cover mit dem GTK-Snapshot unter
  Berücksichtigung der Skalierung. Seine schmale Ansicht verwendet einen
  kollabierten SplitView. Qobine Plasma nutzt den vorhandenen Coverfarbwert
  und behält die unter KWin erprobte feste Widget-Hierarchie.
  [Cover-Cache](https://gitlab.gnome.org/World/amberol/-/blob/main/src/audio/cover_cache.rs) ·
  [Fenster und Layout](https://gitlab.gnome.org/World/amberol/-/blob/main/src/gtk/window.blp)
- **Gapless/G4Music** setzt den Hintergrund bei Änderungen des Covers oder
  der Blur-Einstellung. Es erzeugt aus einem GTK-Snapshot eine Textur mit
  512 Pixeln Kantenlänge und verwendet sie als Hintergrund-Paintable.
  Das bestätigt die Eignung von GSK für lokale, ereignisbasierte Texturen.
  Die Frosted-Implementierung verwendet die vorhandenen Qobine-Texturen,
  eine eigene 96-Pixel-Ableitung und den Effekt nur in Now Playing.
  [Hintergrund](https://gitlab.gnome.org/neithern/g4music/-/blob/master/src/ui/window.vala) ·
  [Snapshot](https://gitlab.gnome.org/neithern/g4music/-/blob/master/src/ui/paintables.vala)
- **High Tide** steuert die Deckkraft über CSS. Sein optionales
  `backdrop-filter` für den Desktop-Hintergrund setzt laut Quellcode
  GTK 4.24 und Compositor-Unterstützung voraus. Für schmale Fenster
  verwendet es Breakpoints und eine `AdwMultiLayoutView`. Frosted hält
  seine Ebenen innerhalb des Fensters und verwendet normale GTK-Umbrüche.
  [CSS](https://github.com/Nokse22/high-tide/blob/a14ba46e76f08a3e71f333e917fdb2be65ae145e/data/style.css) ·
  [Fensterlayout](https://github.com/Nokse22/high-tide/blob/a14ba46e76f08a3e71f333e917fdb2be65ae145e/data/ui/window.blp)
- **Resonance** berechnet die Palette beim Laden des Pixbufs und speichert
  die zuletzt angewandte Cover-ID, damit dasselbe Bild die CSS-Farben nur
  einmal aktualisiert. Der Vergleich motiviert die Unterscheidung zwischen
  Bildwechseln und Wiedergabefortschritt. Frosted prüft dafür die aktuelle
  Textur und den wirksamen Farbwert.
  [Cover-Loader](https://github.com/nate-xyz/resonance/blob/97826093e22418c0efdb4e61cc75d981bb82c120/src/model/cover_art_pixbuf_loader.rs) ·
  [Farbanwendung](https://github.com/nate-xyz/resonance/blob/97826093e22418c0efdb4e61cc75d981bb82c120/src/views/window.rs)
- **Apple HIG zu Materialien** empfiehlt transparentes Material gezielt
  für Navigation und Steuerung sowie dichtere Flächen für Text und
  kontrastkritische Elemente. Frosted verwendet dafür begrenzte
  Transparenz und eine deckende Variante bei unveränderter Anordnung.
  [Apple HIG · Materials](https://developer.apple.com/design/human-interface-guidelines/materials)

Die betrachteten Projekte verwenden GPLv3-Quellcodelizenzen, teilweise
ausdrücklich GPL-3.0-or-later. Qobine Plasma steht unter GPL-3.0-or-later.
Fremdcode würde vor einer Übernahme eine Prüfung der konkret betroffenen
Datei, ihrer Lizenzhinweise und der Weitergabepflichten erfordern. In 5A
wurden die Techniken verglichen und mit vorhandenen GTK-Schnittstellen
eigenständig umgesetzt. Quellcode, Grafiken und Audioengines der Referenzen
wurden nicht übernommen.

## Umsetzung und Effekte

Die vorhandene Registrierung lädt das eingebettete Frosted-CSS anhand der
ID `frosted`. Die definierten GTK-Bereiche bleiben eingebunden, wenn sich
Fensterbreite oder -höhe ändern. Spielergruppen verwenden nach wie vor
ihre gemeinsamen Aktionen und den gemeinsamen Zustand. Die Ausgestaltung
von dekorativen Flächen und die Anordnung für Now Playing hängen vom
Profil ab. Die stabilen Bereiche für einen späteren Layout-Editor stehen
in der [Designschnittstelle](DESIGN-INTERFACE.md#css-und-layout-erweiterungen).

| Stufe | Verhalten |
| --- | --- |
| Off | Statische Grundfläche und deckende Panels. Die abgesetzte Anordnung bleibt verfügbar. |
| Subtle | Zurückhaltender Coververlauf, leicht transparente Panels und lokaler Farbton in Detailköpfen. Profilstandard bei fehlender gespeicherter Effektstärke. |
| Strong | Kräftigerer Coververlauf und ein weichgezeichneter Hintergrund in Now Playing. AMOLED begrenzt Verlaufs- und Bildhelligkeit. |

System, Light, Dark und AMOLED verwenden dieselben Layoutbereiche. Manuelle,
coverbasierte und Systemakzente wirken weiterhin auf interaktive Elemente.
Für Hintergrundfarben wird der vorhandene Coverfarbwert wiederverwendet.
Die Detailtönung speichert pro sichtbarer Fläche höchstens eine abgeleitete
Farbe. Für Strong berechnet GSK aus dem bereits geladenen Cover einmal pro
Bildwechsel eine 96 × 96 Textur. Vorhandene Texturen werden bis zum nächsten
Cover oder Effektwechsel wiederverwendet. Ohne Cover oder Renderer bleibt
der Grundhintergrund sichtbar. Die Ebenen nehmen keine Eingaben entgegen.
Sie verwenden die bestehende Bildquelle und legen keine Bilddateien ab.

## Praktische Abnahme

- Unter KWin bei 100, 125, 150 und 200 Prozent Skalierung das Hauptfenster
  bis 640 × 500 logische Pixel verkleinern. Suche, Filter, Scrollflächen,
  vollständige Tooltips, Tastaturfokus und Playeraktionen prüfen.
- Original, Classic und Frosted während der Wiedergabe wechseln und die
  gespeicherten Varianten des Players und der Navigation erneut prüfen.
- Light, Dark und AMOLED mit Off, Subtle und Strong vergleichen. Helle,
  dunkle und fehlende Cover sowie kontrastarme Motive berücksichtigen.
- Auf Album-, Künstler- und Playlistseiten vorhandene Aktionen ausführen.
  Now Playing mit F11 öffnen, Zeitleiste und Warteschlange verwenden und mit
  Esc zum vorigen Inhalt und Tastaturfokus zurückkehren.
- Mit echter Wiedergabe und Hardwarebeschleunigung länger laufen lassen.
  GPU-Last, Stromverbrauch und Screenreader-Bedienung praktisch prüfen.

## Visuelle Prüfung und Regressionen

Die Vorschauaufnahmen stammen aus GTK mit synthetischen Bibliotheksdaten.
Sie zeigen Discover, Album- und Künstlerbibliothek, Favoriten, Queue,
Suche, Künstler-, Album- und Playlistdetails und Now Playing. Die Reihe
enthält Light, Dark und AMOLED, die drei Effektstufen, beide Navigations-
und Playergrößen sowie die Mindestgröße. Ein Classic-Bild verwendet
vergleichbare Daten. Bei der ersten Sichtprüfung wurde ein abgeschnittener
Detailkopf sichtbar. Die Farbtönung liegt jetzt direkt auf der normalen
GTK-Kopffläche. Dadurch messen die normalen Container Cover, Metadaten und
Aktionen gemeinsam. Die Mindestansicht verwendet kompaktere Aktionstasten
im Detailkopf. Scrollen erschließt bei geringer Fensterhöhe die restliche
Navigation und die Titelliste.

Die Anzeigeprüfungen kontrollieren die allokierten Bedienelemente, das
Öffnen und Schließen der Katalogsuche aus Detailseiten, die Profil- und
Effektwahl, Titelwechsel, F11/Esc und die stabilen Transportpositionen.
Sie prüfen das Wiederverwenden des Blur-Paintables bei Fortschrittsupdates
sowie den Wegfall des Bildes in Off. Der Rendervergleich in headless
Umgebungen ersetzt die praktische Prüfung unter KWin, insbesondere für
fraktionale Skalierung, Screenreader und reales Streaming.

Die Flatpak-Berechtigungen, Audioengine, Qobuz-Protokolle und der geschützte
Speicher behalten ihre bestehenden Schnittstellen. Testdaten sind
synthetisch. Es kommen keine zusätzlichen Bibliotheken hinzu.
[CI-Prüfungen zum Teststand](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

## Messungen und Paketprüfung

Der Vergleich verwendet Xvfb und denselben GTK-Testprozess mit 1.200
synthetischen Albumeinträgen. Pro Profil wurden 24 Scroll-, Resize- und
Coverwechsel gemeinsam ausgeführt. Danach folgten acht Sekunden mit einem
Fortschrittsupdate pro Sekunde und zwei Sekunden ohne Änderungen.
CPU-Werte sind Prozess-Ticks aus `/proc/self/stat` und RSS ist der am
Ende gemessene Prozessspeicher, einschließlich Laufzeit und Testdaten.
Die Profilzeit misst die Anwendung der Einstellungen im bereits gestarteten
Prozess. Der Test eignet sich zum Vergleich der Varianten, aber nicht als
Hardware- oder Kaltstart-Benchmark.

| Profil und Effekte | Profilanwendung | Resize, Scrollen und Coverwechsel | CPU-Ticks bei 8 s Wiedergabe | Prozess-RSS | Frames bei 2 s Stillstand |
| --- | ---: | ---: | ---: | ---: | ---: |
| Classic, Off | 85 ms | 213 CPU-Ticks | 45 | 571.780 KiB | 0 |
| Frosted, Off | 135 ms | 216 CPU-Ticks | 54 | 571.984 KiB | 0 |
| Frosted, Subtle | 98 ms | 357 CPU-Ticks | 61 | 572.036 KiB | 0 |
| Frosted, Strong | 86 ms | 336 CPU-Ticks | 76 | 572.152 KiB | 0 |

Die aktiven Coververläufe erhöhten im schnellen Wechseltest die CPU-Arbeit.
Im Stillstand wurden bei allen vier Varianten null zusätzliche Frames
gezählt. Der GTK-Test für Strong bestätigte außerdem die Wiederverwendung
der Blur-Textur in Now Playing bei Fortschrittsänderungen. Die Messreihe
berichtet keine Hardware-GPU-Werte und keine Ergebnisse zur längerfristigen
realen Wiedergabe.

- Je 24 GTK-Tests unter X11/Xvfb und headless Weston mit aktivem AT-SPI.
  Standard- und Kompaktplayer behielten bei 640 × 500 Pixeln die gemessenen
  Transportpositionen bei wechselnden Metadaten. Die Navigation blieb bei
  Größenänderungen ohne Root-Wechsel.
- Workspace-Tests, 12 Qobuz-Unit-Tests, Formatprüfung und reguläres Clippy
  für Workspace und GTK bestanden.
- Das lokale x86_64-Testpaket startete offline mit frischem Profil und
  nach dem Update eines synthetischen 4A.5-Profils. SQLite 3.54.0 und
  die Datenbankintegrität wurden geprüft. Darstellungseinstellungen und
  beide verschlüsselten Zugangsdaten-Dateien blieben bytegenau erhalten.
  Ein weiterer Start mit gespeichertem Frosted und Strong war erfolgreich.
