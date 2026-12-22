# Frosted Fusion · Konsolidierung nach Referenz 1.2

Dieser historische Bericht beschreibt den Stand, bevor Frosted Fusion
eine eigene Profil-ID erhielt. Die damalige Konsolidierung gehört heute
zur stabilen Frosted-Referenz. Für die zusätzliche Designvariante gilt
die separate Freigabe mit der ursprünglichen HTML-Datei als Ziel.
[Eigenständiges Fusion-Profil](FROSTED-FUSION.md)

Diese Überarbeitung gehört zu Phase 5A. Grundlage ist
`Qobine-Frosted-1.2.html`. Untersucht wurden Stylesheets, Breakpoints,
dynamisch erzeugte Komponenten sowie das Verhalten bei Navigation,
Scrollen, Eingaben, Dialogen und Now Playing. Chromium wurde für den
lokalen Vergleich verwendet. Die GTK-Anwendung verwendet weiterhin ihre
regulären Aktionen, Datenmodelle, Wiedergabe- und Einstellungswege.
[Phasenbericht](PHASE-5A.md)

## Gemeinsame Gestaltung

| Bereich | Referenz und native Umsetzung |
| --- | --- |
| Typografie | Die Referenz verwendet Noto Sans und eine klare Folge aus Seitenüberschrift, Abschnitt und Metadaten. GTK übernimmt diese Hierarchie mit `1.72em`, `1.32em` und `0.88em` sowie der aktiven Systemschrift. |
| Raster | Quadratische Albumbilder, runde Künstlerporträts auch im Detailkopf und niedrige Playlistkarten. Die Referenz verwendet 12–24 px Abstand. Discover nutzt 12 px zwischen Karten und 18 px zwischen Kategorien. Die automatische Covergröße wächst mit der Inhaltsbreite von 150 auf 184 bzw. 224 logische Pixel. Die expliziten Größenpräferenzen behalten Vorrang. Die Redaktion erhält eine 236 × 100 px breite Bildfläche. Vollständige Anbieterbilder behalten ihr Seitenverhältnis. |
| Hauptbereiche | Navigationsdock, Kopf und Player teilen einen 14-px-Materialradius. Steuerelemente verwenden 9 px, Bilder 10 px. Standardnavigation wächst mit dem verfügbaren Platz bis 252 logische Pixel. Die explizite Kompaktnavigation und alle Playergrößen bleiben verfügbar. |
| Kopf | Eine 56–60 px hohe Werkzeugzeile bei ausreichender Breite. Discover gruppiert bei Platzmangel Titel und Aktionen oben und Tabs darunter. Die GTK-Widgets bleiben dabei eingehängt. Bibliothekswerkzeuge umbrechen mit ihrer natürlichen Mindestbreite. |
| Glas | Die Referenz nutzt 22 px Blur. Frosted verwendet 22 px für den überlagerten Kopf und die Bühnenqueue sowie 18 px für die schwebende Leiste und das Dock. Der Bibliothekskopf öffnet sich am Listenanfang und erhält beim Scrollen Materialkante, Kontrastschicht und native Unschärfe. GTK-Renderer ohne validierten Backdrop-Pfad verwenden eine stabile, deckende Kopffläche. |
| Interaktion | Die wirksame Akzentfarbe markiert aktive Tabs, Genreauswahl und Wiedergabe. Rahmenlose Pfeile bleiben links an den Discover-Überschriften. Die separate, native Scrollleiste belegt bei Überlauf Platz unter den Karten und wird in Frosted bei Zeiger- oder Tastaturinteraktion sichtbar. |
| Bühne und Einstellungen | Die bestehende adaptive GTK-Bühne, echte Streamanzeige und Queue bleiben maßgeblich. Einstellungen verwenden dieselben nativen Kategorien mit den gemeinsamen Materialwerten. Native Menüs erhalten die Materialkante. Separate Popup-Oberflächen können je nach GTK/GDK-Backend den Hintergrund der Hauptfläche nicht abtasten. Ihre hohe Materialdeckung sorgt in diesem Fall für lesbaren Kontrast. |

Die coverbasierte Komposition, der einstellbare Winkel, die optionale
Rotation von 1–15 Minuten und die bisherige Bewegungssteuerung werden
weiterhin von den bestehenden GTK-Komponenten erzeugt. Die Layout-
und Materialdarstellung lädt keine Cover oder zusätzlichen Daten.
Die lokale Detailtönung läuft entlang eines linearen Verlaufs aus.

Die Funktionsschicht bleibt unabhängig vom gewählten Profil. Der
GTK-Kopf verwaltet Tabs, Aktionen und Scrollzustand. Seine Layoutvariante
berechnet die Allokation aus den Widgets und kann ohne Neuanlage von
Steuerelementen umbrechen. `frosted-tokens.css` definiert die Palette und
Materialrollen. `frosted.css` ordnet diese Werte semantischen
Widgetklassen zu. Andere Profile können dieselben funktionalen Widgets
mit eigenen Layouts und Materialwerten verwenden. Der Designvertrag v1
und die vorhandenen Erweiterungspunkte tragen die spätere Entwicklung
von Manga, Community-Designs und dem separaten Layout-Editor.
[Rollen und Designvertrag](DESIGN-INTERFACE.md)

## Lokaler Albumfilter

**All**, **Albums**, **Artists** und **Tracks** filtern die sichtbare
Album-Bibliothek. Titel- und Künstlerabgleich verwenden Unicode-
Normalisierung und Case Folding. Track-Treffer erscheinen als Quellenhinweis
auf der Albumkarte. In der Albumansicht sind passende Zeilen separat
markiert. Der erste Treffer wird nach der GTK-Allokation sichtbar gemacht.
Die Rücknavigation erhält den ausgewählten Suchbereich und die vorhandene
Bibliotheksansicht.

Die Tracksuche verwendet Titel bereits geladener Favoriten und die über
normale Detailaufrufe bzw. den bestehenden My-Music-Index geladenen
Albumtitel. Der gewichtete Albumcache bleibt auf 16 MiB und maximal etwa
1.000 Einträge begrenzt. Cache-Schlüssel enthalten die Konto-ID und die
Album-ID. Die Suche liest den Cache ohne Netzwerkabruf oder TTL-Verlängerung.
Fehlende vollständige Albummetadaten werden als teilweise Suchabdeckung
angezeigt. Der Filter speichert weder Titel noch Suchbegriffe auf der Platte.
Ein verzögerter, serialisierter Worker verarbeitet Eingaben außerhalb des
GTK-Hauptthreads. Abgebrochene Suchläufe oder spätere Kontowechsel liefern
keine veralteten Treffer an GTK.

## Abnahme

Der Vergleich verwendet synthetische Daten in GTK und die mitgelieferte
HTML-Referenz im isolierten Chromium-Profil. Beide wurden bei
640 × 500, 800 × 600, 1024 × 768, 1280 × 720, 1536 × 864 und
1920 × 1080 logischen Pixeln geprüft. Die direkten Vergleiche umfassen
die drei Discover-Ansichten, Bibliothek, Detailansichten, Einstellungen
und Now Playing. Im zweiten Durchgang wurden der Discover-Umbruch am
Bedienminimum, die Covergrößen im breiten Fenster und das runde Porträt
im Künstlerdetail nachgeprüft.

Titel, Tabs und Werkzeuge folgen der Hierarchie der Referenz. GTK verwendet
die Systemschrift und echte Kategorien, Kontoaktionen und Wiedergabedaten.
Die Standardnavigation bleibt am Bedienminimum beschriftet. Der
Kompaktmodus kann ausdrücklich gewählt werden. Die Covergröße ändert
sich an zwei Breitenstufen, während der Browser seine Beispielkacheln
gleichmäßig auf die Zeile verteilt. Je nach Bibliothek und gewähltem
Profil stehen daher unterschiedlich viele Einträge in einer Reihe.
Now Playing behält die native Queue-Bühne und den bisherigen
ausblendbaren Player. Separate GTK-Menüoberflächen zeigen das Material
in dichterer Ausführung, wenn GTK nur die Oberfläche des Pop-ups selbst
abtasten kann.

### Rendering und Ressourcen

- Die GTK-Pixelprobe über dem tatsächlichen Scrollinhalt vergleicht den
  Streifenkontrast mit und ohne Backdrop-Filter. Beim Vulkan-Lauf sank
  der gemessene Wert im lokalen Kopf von 18,27 auf 0,27, im Filter
  von 15,59 auf 1,80 und im Player von 14,70 auf 3,40.
- Eine Wayland-Fixture mit Software-Vulkan erfasste bei deaktivierter
  Rotation 0 Neuzeichnungen und 1 Prozess-Tick über das Messintervall.
  Now Playing erzeugte im separaten Ruhetest einen Frame in 500 ms.
  Vor dieser Überarbeitung erfasste dieselbe Rotationsprobe ohne
  Rotation ebenfalls 0 Neuzeichnungen und 1 Prozess-Tick. Die gesamte
  Testlaufzeit enthielt diesmal zusätzliche Fenstergrößen und
  Szenenwechsel. Ihre PSS-Stichproben lassen keinen belastbaren
  Vorher-/Nachher-Vergleich des Speicherbedarfs zu.
- Die bestehende My-Music-Fixture mit 35.000 synthetischen Titeln bleibt
  Teil des Tests. Der neue lokale Filter arbeitet zusätzlich mit dem
  begrenzten Albumcache und einem einzelnen Such-Worker. GTK behält
  das gefilterte Rastermodell bei der Rücknavigation bei.

### Automatisierte Prüfung

| Prüfung | Lokales Ergebnis |
| --- | --- |
| Rust | 73 Workspace-Tests und 13 Qobuz-Unit-Tests bestanden. Formatprüfung sowie Clippy für GTK und den übrigen Workspace bestanden. |
| Headless Wayland mit AT-SPI | Je 34 GTK-Tests mit Vulkan, OpenGL und Cairo bestanden. Die GTK-Fixture prüft auch den deckenden Fallback ohne Backdrop-Filter. |
| X11/Xvfb mit AT-SPI | Je 34 GTK-Tests mit Vulkan bei Skalierung 1 und OpenGL bei Skalierung 2 bestanden. Bei Vulkan zusätzlich Mausrad und Umschalt+Mausrad über den Discover-Reihen geprüft. |
| Regressionen | Die Fixture prüft quadratische Cover bei allen drei automatischen Discover-Größen, stabile Tab-Positionen, Resize ohne Root-Wechsel, Track-Treffermarkierung und automatisches Scrollen im Albumdetail sowie den Erhalt des Albumfilters. |

Beim Überschreiten einzelner Breitenstufen meldete GTK 4.22.4 im
synthetischen Resize-Lauf vereinzelt einen Snapshot-Versuch vor
der Allokation einer Box. Die anschließenden Allokations- und
Aufnahmeprüfungen liefen durch.

Hardwarebeschleunigung unter KDE Plasma/KWin, fraktionale
Compositor-Skalierung und Langzeitlast auf dem Referenzsystem gehören
zur praktischen Nutzerabnahme.

### Test-Flatpak und Aufnahmen

Alle fünf CI-Jobs für `4644f3f` waren erfolgreich. CI installierte das
x86_64-Bundle, bestätigte SQLite 3.54.0 und prüfte den Renderer-Reset
mit geschütztem synthetischem Profil. Die GTK-Fixture erzeugte 14
PNGs mit synthetischen Daten unter Wayland mit AT-SPI aus genau dieser
installierten Laufzeit. Die Sichtprüfung in der Entwicklungsumgebung
verwendete dieselbe native GTK-Fixture im SDK. Der zusätzliche
Rückdownload der beiden GitHub-Artefakte aus der Cloud-Umgebung
scheiterte am Artifact-Speicher mit HTTP 403. Upload und Prüfungen
sind über die CI-Schritte und Artefakt-IDs bestätigt.

- [Geprüfter Commit](https://github.com/Unbeugsamer/qobine_Cachy/commit/4644f3fac042cfdbe307fe6f3abceedf59aa35a3)
- [CI-Lauf](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50698627357)
- [x86_64-Test-Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50698627357/artifacts/17395852622)
- [GTK-Aufnahmen](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50698627357/artifacts/17396190841)
