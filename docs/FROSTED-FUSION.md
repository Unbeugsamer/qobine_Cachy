# Frosted Fusion · Eigenständiges Profil

Dieser Bericht dokumentiert die erste Profilrevision bis einschließlich
`f7c2748`. Die eigenständige Referenzoberfläche der zweiten Revision
ist in [Fusion 1](FROSTED-FUSION-1.md) dokumentiert.

**Preferences → Appearance → Design profile** führt Classic, Original,
Frosted und Frosted Fusion. Classic ist die Standardauswahl. Der
bisherige Stand aus `d7e334e` bleibt unter `frosted` auswählbar.
Frosted Fusion hat die ID `frosted-fusion`. Ein vorhandenes
`appearance.ini` braucht keine Migration. Der Profilwechsel bewahrt die
gespeicherten Farb-, Größen-, Glas- und Wiedergabeeinstellungen.

Die Originaldatei `Qobine-Frosted-1.2.html` bestimmt die visuelle
Zielrichtung für Fusion. Frühere Frosted-Abnahmen gelten für dessen
eigenes Profil. Die gemeinsame GTK-Logik, Datenmodelle, Wiedergabe,
Sicherheitsanforderungen und Performanceziele gelten weiterhin für
beide Profile. Die frühere Konsolidierung beschreibt ihre Ausgangsbasis.
[Historischer Konsolidierungsbericht](FROSTED-FUSION-CONSOLIDATION.md)

## Umsetzung

- `DesignProfile` registriert Profil-ID, CSS-Selektor und gemeinsame
  Materialfamilie getrennt von den typisierten Layoutvarianten.
  `fusion.css` enthält die zusätzlichen Material-, Abstands- und
  Typorollen. Das Profil lädt die vorhandenen GTK-Aktionen und Modelle
  für Discover, Bibliothek, Suche, Filter, Sortierung und Wiedergabe.
- `WideEditorial` nutzt den globalen GTK-Kopf mit breiterem Suchfeld,
  Kontoschaltfläche, Rücknavigation und nativer Fenstersteuerung.
  Discover ordnet Titel, Tabs und Kontextfilter in einer Zeile an und
  bricht sie bei Platzmangel um. Im `AdaptiveDock` werden bei kleinen
  Fenstern die Symbole mit ihren zugänglichen Namen angezeigt.
  Die gespeicherte Wahl für das Dock bleibt erhalten.
- `FillViewport` bestimmt anhand des sichtbaren Bereichs und der
  Referenzbreiten von 160 und 240 Pixeln die Zahl der Spalten. Das
  automatische Layout verteilt bis zu sechs Albumcover und vier
  Playlistbanner über die vollständige Breite. Die Restpixel bleiben
  am Ende der Reihe frei. Albumcover bleiben quadratisch, Banner
  haben eine Bildfläche mit ungefähr 2,55:1 und Künstlerporträts
  verwenden 76 Prozent der Spaltenbreite. Individuelle Albumgrößen
  bleiben auswählbar. Normal verwendet 16 Pixel Abstand.
- Reihenberechnung und Dockmodus reagieren auf Größen- und
  Profiländerungen. Die Breitenänderung wird nach der GTK-Allokation
  zusammengefasst. Scrollen und Wiedergabefortschritt erzeugen keine
  zusätzlichen Berechnungen der Kartengeometrie. Bilder verwenden
  weiterhin die vorhandenen Texturen und den begrenzten Bildcache.
- Fusion verwendet die coverbasierten, linearen Hintergründe, die
  Rotationslogik und das gemeinsame Glasmaterial. Über Scrollinhalten
  nutzt das Material GSK-Unschärfe. Hinter dem seitlichen Dock liegt
  ein bereits glatter Farbverlauf. Renderer ohne Backdrop-Funktion
  verwenden die deckende Ersatzdarstellung. Bei inaktiven Fenstern,
  reduzierter Bewegung und deaktivierter Rotation gelten die
  bestehenden Regeln.
- Manga und Community-Designs können später dieselben Rollen,
  typisierten Layoutvarianten und Komponenten verwenden. Der getrennte
  Layout-Editor kann diese Parameter später sicher vorschauen.
  [Designvertrag](DESIGN-INTERFACE.md)

## Abgleich mit der Referenz

Der Prototyp wurde einschließlich eingebetteter Bilder, CSS, JS,
Layoutlogik, Breakpoints und Bedienzuständen gelesen und lokal in
Chromium gerendert. Die native Oberfläche nutzt Systemschrift,
Daten aus der Anwendung, native Fenstersteuerung und die vorhandenen
Aktionen. Die Testaufnahme verwendet synthetische Cover. Banner
erhalten das Seitenverhältnis des Anbieterbildes. GTK hält
Zeitleiste, Lautstärke, Streamdetails und Queue auch bei knappen
Abmessungen erreichbar. Deshalb kann der Player am Bedienminimum
mehr Platz einnehmen. Bibliotheksraster und Einstellungen verwenden
die nativen virtualisierten und zugänglichen GTK-Komponenten.

| Logische Größe | HTML Alben / Banner | Fusion Alben / Banner | Coverbreite HTML / GTK | Bannerbreite HTML / GTK |
| --- | ---: | ---: | ---: | ---: |
| 640 × 500 | 3 / 2 | 3 / 2 | 169 / 165 | 262 / 256 |
| 1280 × 720 | 6 / 4 | 6 / 4 | 154 / 160 | 239 / 248 |
| 1536 × 864 | 6 / 4 | 6 / 4 | 190 / 196 | 293 / 302 |
| 1920 × 1080 | 6 / 4 | 6 / 4 | 249 / 254 | 382 / 390 |
| 2560 × 1440 | 6 / 4 | 6 / 4 | 356 / 361 | 542 / 550 |

Die GTK-Werte sind logische Pixel im headless Wayland-Test.
Die verfügbare Breite hängt vom nativen Dock, den Rahmen und dem
Scrollbereich ab. Interne Vergleiche überprüften tatsächlich sichtbare
Karten und führten zur Korrektur der Banner-Innenabstände, des
Kompaktdocks und der Größe des Suchkopfs.

Now Playing behält die native Begrenzung der Covergröße, die
bedienbare Queue und die eigene Vollbildsteuerung. Das Albumcover
belegt deshalb auf sehr breiten Fenstern weniger Fläche als im
Prototyp. Die GTK-Farbgebung folgt dem tatsächlich gespielten
Cover und der gespeicherten Akzentfarbe. Der Vergleich verwendet
dieselben logischen Größen und vergleichbare Szenen.

## Rendering und Wiederaufnahme

Arbeitsbaum, Referenz und Branch ließen sich nach der Unterbrechung
vollständig wieder aufnehmen. Der erste Resize-Test zählte den
einmaligen Transfer des Kopfes aus Classic mit. Die Messung beginnt
jetzt mit eingebundenem Frosted-Kopf und prüft den Wechsel zwischen
Frosted und Fusion ohne erneutes Einhängen. Unter X11 konnte die
Breitenanforderung beim ersten Bild noch aus Frosted stammen. Die
Berechnung läuft jetzt mit GTK-Idle-Priorität vor dem nächsten
Bildaufbau. Der Test prüft die tatsächliche Kartenbreite für den
zugehörigen Viewport.

Bei 1280 × 720 nutzte die lokale Software-Vulkan-Fixture mit aktivem
Glas und denselben Inhalten dieselbe Folge aus 37 proportionalen
Scrollpositionen. Die Werte sind Prozessstichproben in zwei
synthetischen Vergleichsläufen.

| Lauf und Profil | Gezeichnete Frames | Median der Frame-Intervalle | CPU-Ticks | PSS |
| --- | ---: | ---: | ---: | ---: |
| Sichtprüfung · Frosted | 34 | 117 ms | 1.300 | 503.326 KiB |
| Sichtprüfung · Fusion | 36 | 102 ms | 1.493 | 507.026 KiB |
| Nach X11-Korrektur · Frosted | 32 | 167 ms | 1.247 | 396.339 KiB |
| Nach X11-Korrektur · Fusion | 33 | 183 ms | 1.459 | 399.369 KiB |

Fusion benötigte in diesen Vergleichsläufen etwa 15 bis 17 Prozent mehr
Prozess-Ticks und rund 3 bis 4 MiB mehr PSS. Die Frame-Intervalle
variierten zwischen den Läufen. Für GPU-Auslastung, dauerhaft
erreichbare Bildraten und Langzeit-PSS braucht es die praktische
Prüfung. GTK 4.22.4 meldete bei einzelnen Breitenwechseln einen
Snapshot-Versuch vor der Allokation einer Box.

## Automatisierte Prüfung

- Je 35 GTK-Tests mit AT-SPI unter headless Wayland mit Vulkan,
  OpenGL und Cairo sowie unter X11 mit Vulkan und mit OpenGL bei
  Skalierung 2. Der skalierte Lauf verwendete eine virtuelle Ausgabe
  von 4096 × 2400 Pixeln. Der X11-Lauf prüfte zusätzlich das Mausrad
  und Umschalt+Mausrad über den Discover-Reihen.
- GTK-Clippy mit `-D warnings` und Formatprüfung bestanden.
  Die Linux-CI prüfte Workspace, Qobuz-Unit-Tests und optionale
  Features auf x86_64 und aarch64. Das aarch64-Test-Flatpak wurde
  gebaut.
- Die Fixture überprüft die getrennte Profilauswahl nach Neustart,
  unveränderte gespeicherte Präferenzen beim Profilwechsel,
  sichtbare Bedienelemente, vollständige Karten am Scrollanfang
  sowie Resize und Profilwechsel zwischen Frosted und Fusion ohne
  erneutes Einhängen des Discover-Kopfes.

Alle fünf GitHub-Actions-Jobs für `f7c2748` waren erfolgreich. CI
installierte das x86_64-Test-Flatpak, prüfte SQLite 3.54.0 und den
Renderer-Reset mit geschütztem synthetischem Profil. In derselben
installierten Laufzeit wurden 13 PNGs erzeugt und die fünf
Viewportgrößen einschließlich 2560 × 1440 geprüft. Der
Rückdownload der GitHub-Artefakte aus der Cloud-Umgebung erhielt
HTTP 403. Die lokale visuelle Eigenkontrolle verwendete die native
GTK-Fixture im SDK und legte den HTML-/GTK-Vergleich sowie den
fünfsekündigen Scroll- und Tabwechsel-Clip im Workspace ab.

- [Geprüfter Commit](https://github.com/Unbeugsamer/qobine_Cachy/commit/f7c2748200a0bb2a6a1eed5c38bae33e1929c67c)
- [CI-Lauf](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50801734786)
- [Installierbares x86_64-Test-Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50801734786/artifacts/17438439282)
- [GTK-Aufnahmen aus dem installierten Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50801734786/artifacts/17437424654)

## Praktische Abnahme

Unter KDE Plasma/KWin empfiehlt sich der direkte Profilwechsel in
derselben Discover-Ansicht. Prüfpunkte sind die Kartenbreiten in
Qobuz Selection, Scrollen unter dem Kopf, der Zugriff auf Konto und
Fenstersteuerung, der Profilwechsel während der Wiedergabe und das
Bedienminimum. Hardware-GPU, fraktionale KWin-Skalierung und
Langzeitlast gehören zur praktischen Nutzerabnahme.
