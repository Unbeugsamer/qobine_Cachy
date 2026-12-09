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

## Gestalterische Nachbesserung

Bei der Sichtprüfung von `10c910a` unter KDE Plasma mit Wayland bestätigte
der Nutzer die Floating-Richtung und die Coverfarben. Die Seitenleiste
füllte dennoch fast die ganze Höhe. Vieles an Player, Künstlern, Playlists
und Titellisten erinnerte an Classic. Die Leiste kürzte Metadaten früh,
Glasflächen wirkten deckend und ähnlich. Im Vollbild blieb das Motiv des
Covers im Hintergrund kaum erkennbar. Diese Rückmeldung war der Auftrag,
die Geometrie vor der gestalterischen Abnahme zu überarbeiten.

### Layout und Material

- Das Dock nutzt die natürliche Höhe der Navigation, sitzt vertikal
  zentriert und scrollt bei Platzmangel. Beide Navigationsgrößen behalten
  ihre gemeinsame Auswahl, Aktionen und zugänglichen Namen im statischen
  SplitView. Die Suche steht für sich. Konto und Preferences bilden eine
  separate Gruppe neben der nativen Fenstersteuerung.
- Alben verwenden quadratische Cover und ein engeres Raster. Die Galerie
  bietet runde Künstlerporträts mit mittig gesetzten Namen und breite
  Playlistkarten. Die Karten zeigen die vom Modell gelieferte Titelanzahl
  und öffnen über die Pfeilschaltfläche die vorhandene Detailansicht. Discover-
  Banner behalten ihr Format. Titellisten und Queue verwenden einzelne
  Zeilenflächen mit einer Akzentkante am aktiven Titel.
- Im Standardplayer sitzt die Zeitleiste unter dem Transport innerhalb
  der Mittelgruppe. Cover und Metadaten erhalten einen festen Mindestanteil,
  die Ausgabeaktionen stehen rechts. Compact hält nach Möglichkeit eine
  Zeile. Die Playerfläche ist auf großen Fenstern horizontal begrenzt und
  mittig. Ein höherer Platzbedarf der Regler kann bei schmalen Fenstern
  durch normalen GTK-Umbruch aufgenommen werden.
- Off verwendet deckende Flächen. Subtle ergänzt zurückhaltende Lichtkanten,
  milde Transparenz und einen Coververlauf. Strong lässt mehr Hintergrund
  durch Materialflächen erkennen. Steuerungsgruppen erhalten dichtere
  Kontrastflächen. Die Geometrie und Komponentenwahl folgen unabhängig
  davon der typisierten Designschnittstelle.
  [Designschnittstelle](DESIGN-INTERFACE.md#css-und-layout-erweiterungen)

Apple beschreibt Liquid Glass als visuelle Ebene für Navigation und
Bedienung. Microsoft beschreibt Acrylic als Kombination aus Kontrastlage,
Tint und Hintergrund. Daraus folgen getrennte Materialstufen für Dock,
Bedienung und Hintergrund. Die durchscheinenden GTK-Flächen simulieren
Glas über Deckkraft, Farbverlauf, Kante und Schatten. Die tatsächliche
Weichzeichnung liegt in der Now-Playing-Covertextur und wird innerhalb
des Anwendungsfensters gerendert.
[Apple Liquid Glass](https://developer.apple.com/documentation/technologyoverviews/liquid-glass) ·
[WWDC 2025](https://developer.apple.com/videos/play/wwdc2025/219/) ·
[Microsoft Acrylic](https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic)

### Auslaufendes Cover in Now Playing

Strong leitet aus der vorhandenen Textur ein 320 × 320 Pixel großes Bild
ab. Der mittige Ausschnitt erhält die Proportionen. Ein kleinerer
Blur von 7,5 Pixeln lässt grobe Motivformen sichtbar. Eine GSK-Alpha-Maske
führt das Bild zur Umgebung hin stufenlos auf transparent zurück.
Die Abmessungen begrenzen die Ableitung und den Arbeitsbereich der
Weichzeichnung. Dunkle, helle und AMOLED-Oberflächen verwenden getrennte
Deckkraftwerte für das Hintergrundmotiv. Über der Dekoration bleiben
Cover, Text und Aktionen scharf und bedienbar. In einem breiten Fenster
kann das Vordergrundcover mitwachsen. Bei Platzmangel übernimmt GTK
den Umbruch innerhalb derselben Widget-Hierarchie.

Die aktuelle Textur bleibt für Fortschrittsänderungen im Speicher.
Bei Coverwechsel, Deaktivierung und Verlassen der Ansicht wird sie
ersetzt oder freigegeben. Bei fehlendem Bild oder Renderer bleibt die
Grundfläche nutzbar. `GtkSnapshot.push_mask` und `GskMaskNode` gibt
es seit GTK 4.10. Das GNOME-50-SDK meldete GTK 4.22.4 und Libadwaita
1.9.3. Das Coverbild bleibt innerhalb der Anwendung und die dekorativen
Ebenen nehmen keinen Fokus und keine Eingaben an.
[GTK Snapshot](https://docs.gtk.org/gtk4/class.Snapshot.html) ·
[GTK Alpha-Maske](https://docs.gtk.org/gtk4/method.Snapshot.push_mask.html) ·
[GSK MaskNode](https://docs.gtk.org/gsk4/class.MaskNode.html)

### Vergleich mit den Konzepten

Die ZIP-Aufnahmen enthalten Classic, `10c910a` und die Nachbesserung
aus laufenden GTK-Testfenstern. Die Albumübersichten lassen sich bei
gleicher Fenstergröße und mit denselben Titeln vergleichen. **Frosted
besitzt auch mit Off eine eigenständige visuelle Identität.** Das
mittig platzierte Dock endet oberhalb des Players, Suche und App-Aktionen
stehen als getrennte Gruppen, und unter den offenen Kachelreihen
bleibt die Playerleiste seitlich sichtbar vom Fenster abgesetzt.
In einem 1110 Pixel breiten Fenster maß das Compact-Dock 66 × 349
und das Standard-Dock 184 × 394 logische Pixel. Bei 640 × 500 lässt sich
Queue durch Scrollen erreichen. Beide Playergrößen setzen bei diesem Maß
die Ausgabegruppe auf die nächste Zeile. Der Kompaktplayer bleibt durch
die Inline-Zeitleiste niedriger. Im breiten Fenster stehen beim
Kompaktplayer alle Gruppen auf einer Zeile.

Die Bibliotheksskizzen finden sich in den runden Porträts, horizontalen
Playlistkarten und separat hervorgehobenen Titelzeilen wieder. Im
gerenderten Künstlerfenster passten sieben Porträts in die erste Reihe.
Die aktive Titelzeile hat eine Akzentkante. Im direkten Vergleich mit
der Now-Playing-Skizze sind Rückkehr und Queue seitlich angeordnet,
die Metadaten stehen neben dem Vordergrundcover und die Ausgabegruppe
liegt unter dem Transport. Auf dunklen und kontrastreichen Testmotiven
bleiben die großen Bildformen im Hintergrund sichtbar. Sehr helle
Motive bleiben in Light zurückhaltender. AMOLED begrenzt die Helligkeit.

### Leistung und Regressionstests

Der Vergleich verwendet Xvfb und Software-Rendering, 1.200 Alben, 24
gekoppelte Resize-, Scroll- und Coverwechsel, acht Sekunden simulierte
Wiedergabe und zwei Sekunden Stillstand. Classic läuft als Referenz
in beiden Durchgängen. Die Zahlen sind Prozess-Ticks aus `/proc/self/stat`.

| Profil und Effekte | CPU-Ticks bei Resize, Scrollen und Coverwechsel | CPU-Ticks bei 8 s Wiedergabe | Frames bei 2 s Stillstand |
| --- | ---: | ---: | ---: |
| `10c910a`, Classic Off | 216 | 42 | 0 |
| `10c910a`, Frosted Off | 228 | 48 | 0 |
| `10c910a`, Frosted Subtle | 392 | 61 | 0 |
| `10c910a`, Frosted Strong | 331 | 62 | 0 |
| Nachbesserung, Classic Off | 206 | 63 | 0 |
| Nachbesserung, Frosted Off | 209 | 46 | 0 |
| Nachbesserung, Frosted Subtle | 296 | 63 | 0 |
| Nachbesserung, Frosted Strong | 314 | 65 | 0 |

Der schnelle Wechseltest mit Effekten benötigt weiterhin mehr CPU-Arbeit
als Off. Die neue Materialfarbe liegt auf den dekorativen GTK-Blättern.
Bei System- oder manueller Akzentwahl erfordert ein Coverwechsel daher
keinen Austausch des globalen CSS-Providers. Coverakzente müssen die
globale Akzentfarbe weiterhin aktualisieren. Die Einzelmessung erfasst
Coverwechsel, Scrollen und Resize zusammen. Sie zeigt weniger CPU-Ticks
für die neue Subtle- und Strong-Darstellung, erlaubt aber keine Zuordnung
der Einsparung zu einer einzelnen Funktion.

Der Prozess-RSS lag nach den neuen Renderaufnahmen bei 654.380 bis
655.064 KiB, klassischer Referenzlauf eingeschlossen. Der frühere
Durchgang lag bei 572.852 bis 573.800 KiB.
Die neue Sichtprüfung erfasst mehr Ansichten und Maskentexturen vor
der Messung. Die Gesamtdifferenz enthält den kumulierten Test- und
Renderer-Speicher. Innerhalb des neuen Durchgangs lagen alle Profile
weniger als 1 MiB auseinander. Die tatsächliche GPU-Last, der absolute
Speicherbedarf einer realen Sitzung und Langzeitwiedergabe bleiben
offene Praxismessungen.

- Je 24 GTK-Tests unter X11/Xvfb und headless Weston mit aktivem AT-SPI.
  Der Vulkan-Renderer renderte die Maske in beiden Sitzungen. Zusätzlich
  bestanden 24 Tests unter X11 mit dem Cairo-Renderer. Der Maskentest
  prüft die Alpha-Ränder, die Wiederverwendung beim Fortschrittsupdate
  und die Freigabe beim Schließen. Resize verursachte in den beobachteten
  Bereichen null Root-Wechsel.
- Workspace-Tests, 12 Qobuz-Unit-Tests, Format und reguläres Clippy
  für Workspace und GTK bestanden. Der Displaytest übt Suche, Filter,
  Sortierung, Galerieaktion, F11, Esc und Fortschrittsupdates.
- Ein lokales x86_64-Testpaket mit simuliertem Secret Portal startete
  offline mit frischem Profil und nach der Installation über dem
  synthetischen Testpaket von `10c910a`. SQLite meldete 3.54.0.
  Datenbankintegrität, beide verschlüsselten Zugangsdaten-Dateien und
  `appearance.ini` bestanden die Integritätsprüfung. Ein erneuter
  Start mit gespeicherten Frosted-Größen und Strong war erfolgreich.
- Die praktische KWin-Abnahme umfasst fraktionale Skalierung, echte
  Wiedergabe, Kontrast mit persönlichen Covern und Screenreader-Bedienung.
  Die automatisierten Displayprüfungen decken diese Hardware- und
  Desktop-Konfigurationen nur teilweise ab.
[CI und Testpakete im Draft-PR](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
