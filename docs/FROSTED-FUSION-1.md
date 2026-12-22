# Frosted Fusion 1

Fusion 1 setzt Variante B des [Architektur-Audits](DESIGN-ARCHITECTURE-AUDIT.md)
aus `5981027` um. Die Profil-ID bleibt `frosted-fusion`. Classic
bleibt Standard, Original und Frosted bleiben separat wählbar. Als
visuelle Grundlage dient das vom Projektinhaber bereitgestellte
`Qobine-Frosted-1.2.html`. Die erste, inzwischen historische
Profilrevision ist im [vorigen Entwicklungsbericht](FROSTED-FUSION.md)
dokumentiert.

## Native Komposition

| Bereich | Aufbau und gemeinsame Grundlagen |
| --- | --- |
| Fenster und Suche | Die Fusion-Kommandozeile verwendet einen nativen `GtkWindowHandle` mit eigener Anordnung. Marke und Rücknavigation, Suche sowie Konto, Einstellungen und GTK-Fenstersteuerung haben getrennte Plätze. Ein kontrollierter Profilwechsel übernimmt die bereits vorhandenen Suchfelder. Suchanfragen, Routen und Tastaturaktionen bleiben an dieselben Modelle gebunden. |
| Dock | Das stabile SplitView hält dieselben Seiten. Ein eigener Dock-Container übernimmt bei der Profilwahl die vorhandene Navigationsliste samt Auswahl und Scrollzustand. Die adaptive Breite und der getönte Umriss des aktiven Eintrags gehören zur Fusion-Darstellung. |
| Discover | Abschnittstitel, Tabs und Kontextfilter bilden zwei Ebenen. Die Fusion-Werkzeugzeile übernimmt den vorhandenen Switcher und die kontextbezogenen Aktionen. Das bestehende Seitenmodell hält Genre, Playlistfilter und Scrollposition. Horizontalreihen verwenden die vorhandenen Anpassungen, Navigationspfeile und Bildtexturen. |
| Player | Ein eigener nativer `GtkCenterBox`-Aufbau hält Titel und Cover, Transport sowie Ausgabeaktionen in einer gemeinsamen oberen Spur. Eine separate untere Spur verwendet die gesamte verfügbare Breite zum Suchen im Titel. Compact reduziert Cover und Bedienelementabstände. Die Spielerinstanz, Aktionen und Metadaten bleiben beim Wechsel dieselben. |
| Materialien | Gemeinsame Material- und Bewegungsfähigkeiten sind als `glass-family` verfügbar. Fusion verwendet eigene Kompositions- und Materialregeln in `fusion.css`. Alle vorhandenen Scroll- und Renderpfade, geschützte Einstellungen, Coverfarben, Drehung und reduzierte Bewegung bleiben nutzbar. |

Ein Profilwechsel kann vorhandene Controls zwischen Kompositionen
umhängen. Größenwechsel verändern die Allokation in der aktiven
Komposition. Die Fenster-Kommandozeile überlagert bei aktivem Glas
den Inhalt. Scrollflächen reservieren ihre tatsächlich gemessene Höhe.
Cairo und andere Renderer folgen der bestehenden Fähigkeitserkennung.
Die Bibliotheks- und Detailseiten, Einstellungen und Now Playing
verwenden weiter ihre bestehenden Presenter.

## Referenz und Abweichungen

Die Originaldatei wurde offline in Chromium mit den zugehörigen
Breakpoints und eingebetteten Bildern gerendert. Das HTML setzt auf eine
horizontale Marke-Suche-Aktionsleiste, ein kurzes Dock, sechs Album- und
vier Bannerplätze auf großen Fenstern, quadratische Cover und ein
Bannerformat von 2,55:1. Auf kleinen Fenstern rücken die Tabs in eine
eigene Zeile. Die native Referenzseite behält die zweite Ebene auch bei
großen Fenstern bei, damit Kontextfilter und Tabs zusammengehören.
Pfeile sitzen am Ende der jeweiligen Zeile beim optionalen Filter.
Sie verwenden dieselbe horizontale Scrollposition wie Mausrad und Rail.

Die durchgehende Player-Zeitleiste gibt bei wechselnden Metadaten
einen festen, großzügigen Bereich zum Suchen im Titel. Auf sehr
breiten Ausgaben begrenzt Fusion die maximale Breite von Player
und redaktionellem Inhalt. Ein gemeinsamer maximal 2720 Pixel breiter
Arbeitsbereich hält Dock und erste Kartenspalte auch bei 4K beieinander. GTK bewahrt native Fenstersteuerung,
Fokusführung und die bestehenden Zugänge zu Wiedergabeaktionen.
Der Browser-Prototyp verwendet eigene Gestaltungsmöglichkeiten,
etwa Sättigung des Backdrops. Die GTK-Glasfläche verwendet GSK-Blur
mit einer kontrollierten Kontrastschicht.

## Weitere Freigaben

Fusion 2 kann Now Playing und die weiteren Präsentationen anhand
derselben funktionalen Modelle weiterentwickeln. Für Manga kann
ein eigener Presenter die Wiederverwendung von Routen, Aktionen und
geschützten Einstellungen gezielt prüfen. Ein späterer Layout-Editor
braucht dokumentierte Slots, Wertebereiche und zulässige Kombinationen.
Community-Designs brauchen die freigegebene deklarative Schnittstelle
aus Phase 7. Der aktuelle Designvertrag bleibt kompatibel.

## Gerenderter Vergleich

Die Vergleichsaufnahmen zeigen den ursprünglichen Stand `f7c2748`,
Frosted, Fusion 1 und das im Browser gerenderte HTML 1.2. Für den
HTML-Vergleich wurden die Beispielcover, Titel, Akzent und Grundfarben
der GTK-Fixture angenähert. Der Prototyp und dessen Layoutregeln
wurden dabei beibehalten. Die GTK-Ansichten verwenden synthetische
Daten in derselben laufenden Anwendung. In **Albums** sind die
Fensterkompositionen auch mit demselben Bibliotheksraster
unterscheidbar. In **Qobuz Selection** kommen die zweistufige
Werkzeugzeile, die durchgehende Tabschiene und die Reihenaktionen
am rechten Rand hinzu. In beiden Ansichten sind der Dockzustand,
die Suchform, die eigene Playerstruktur und deren Zeitleiste ohne
sichtbaren Profilnamen erkennbar. Glass Off zeigt dieselbe Geometrie.

| Logische Größe | Sichtbare Albumcover / Banner | Coverbreite | Bannerbreite |
| --- | ---: | ---: | ---: |
| 640 × 500 | 3 / 2 | 165 px | 256 px |
| 1280 × 720 | 6 / 4 | 160 px | 248 px |
| 1536 × 864 | 6 / 4 | 196 px | 302 px |
| 1920 × 1080 | 6 / 4 | 254 px | 390 px |
| 2560 × 1440 | 6 / 4 | 361 px | 550 px |
| 3840 × 2160 | 6 / 4 | 372 px | 567 px |

Die Prüfung erkannte eine zu früh gekürzte Wortmarke im kleinen
Fenster und einen zu großen Abstand zwischen Dock und Inhalt bei
3840 × 2160. Der erneute gerenderte Vergleich prüfte die korrigierten
Abstände, die Ausrichtung der ersten Karte, vollständige sichtbare
Spalten und die Playeraktionen. Am Bedienminimum bleibt der gewählte
Audiomodus sichtbar. Technische Streamdetails können im kompakten
Raum gekürzt erscheinen und sind im Qualitätsmenü zugänglich.

Der kurze Clip verwendet Frames aus der nativen GTK-Fixture für
Profilwechsel, Scrollen und die Wiedergabetaste. Die Abtastrate des
Clips ist unabhängig von der tatsächlich erreichten Bildrate.

## Ressourcen

Die Messung verwendet dieselben synthetischen Inhalte bei 1280 × 720
und 37 proportionale Scrollpositionen. Die Werte stammen aus
Software-Rendering unter Wayland mit GNOME 50 und GTK 4.22.4.
Die Stichprobe misst Prozess-Ticks, Intervalle zwischen gezeichneten
Frames und PSS nach dem Scrollen im selben Prozess.

| Renderer | Frosted · Frames / Median / CPU-Ticks / PSS | Fusion 1 · Frames / Median / CPU-Ticks / PSS |
| --- | --- | --- |
| Vulkan | 36 / 133 ms / 1.132 / 673.793 KiB | 34 / 163 ms / 1.777 / 692.381 KiB |
| OpenGL | 37 / 100 ms / 934 / 420.441 KiB | 34 / 136 ms / 1.471 / 420.481 KiB |

Die zusätzlichen Glasflächen erhöhen in diesen Stichproben die
CPU-Arbeit beim Scrollen. Der Abstand in PSS schwankt zwischen den
Durchläufen und enthält Renderer- und Allocator-Reserven. Die
verglichenen Profile verwenden dieselben Bildcaches und je eine
Sammlung von Karten, Player-Controls und Texturen. Die Umschaltung
bindet die benötigten GTK-Controls einmal um. Die Fixture prüft
Resizes ohne erneutes Einhängen der Navigation, Such-Tabs und
Player-Controls.

Hardwarebeschleunigte Framezeiten, GPU-Last, Langzeit-PSS und
fraktionale KWin-Skalierung bleiben offen. Die virtuelle 4K-Ausgabe
und X11 mit Skalierung 2 prüfen davon getrennt die Layoutgeometrie.
GTK kann beim Umschalten einer Ansicht im Headless-Test vereinzelt
einen Snapshot vor der nächsten Allokation melden.

Die Vulkan-Regression prüft auch den Frosted-Kopf. Ein zunächst
gemeinsam eingebauter Größencontainer veränderte dessen Deckungs-
und Unschärfeprobe. Der Arbeitsbereich verwendet jetzt
profilabhängige Randabstände. Die bisherige Frosted-Renderhierarchie
liefert damit wieder die erwartete Pixelprobe. Die Fusion-Fixture
prüft zusätzlich den freigegebenen Kopfrand nach Glass Off.

## Teststand

| Prüfung | Ergebnis |
| --- | --- |
| Headless Wayland mit AT-SPI | Je 35 Tests mit Vulkan, OpenGL und Cairo bestanden. |
| X11/Xvfb mit AT-SPI | Je 35 Tests mit Vulkan bei Skalierung 1 und OpenGL bei Skalierung 2 bestanden. Bei Vulkan zusätzlich natives Mausrad und Umschalt+Mausrad über Discover geprüft. |
| Visuelle GTK-Fixture | Logische Auflösungen bis 3840 × 2160, heller Modus mit Glass Off sowie Standard- und Kompaktplayer mit aktiven Steuerungen geprüft. |
| GTK-Clippy und Format | Clippy mit `-D warnings` sowie `cargo fmt --all --check` bestanden. |
| Linux-CI | Workspace- und Qobuz-Unit-Tests, Clippy und Build mit optionalen Features für x86_64 und aarch64 erfolgreich. |

Die GTK-Fixture prüft die bestehende Auswahl, Wiedergabezustand,
Zeitleiste und Scrollposition beim Wechsel der Komposition. Sie
prüft vollständige Startkarten, Resize ohne Root-Wechsel, den
Play/Pause-Befehl der regulären Leiste und die bestehenden
Such-, Favoriten- und Now-Playing-Pfade. Die Probe im GTK-Renderer
trennt native Unschärfe, eine deaktivierte Filterregel und den
deckenden Ersatzpfad.

## Test-Flatpak und Aufnahmen

Alle fünf GitHub-Actions-Jobs für `a7e9c8b` waren erfolgreich.
CI installierte das x86_64-Test-Flatpak, prüfte die gebündelte
SQLite-Version und die Renderer-Wiederherstellung mit einem
geschützten synthetischen Profil. Die GTK-Fixture erzeugte aus
der installierten Laufzeit zwölf PNG-Aufnahmen und lud sie als
eigenes Artefakt hoch. Der Rückdownload vom GitHub-Artefaktspeicher
`productionresultssa11.blob.core.windows.net` wurde aus der
Entwicklungsumgebung mit HTTP 403 abgewiesen. Die visuelle
Eigenkontrolle und der Vergleichsclip verwenden die lokalen
GTK-Aufnahmen aus dem GNOME-50-SDK.

- [Geprüfter Commit](https://github.com/Unbeugsamer/qobine_Cachy/commit/a7e9c8b5d9edf3cc2ecd5cae95c46ad089fddf56)
- [CI-Lauf](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50873573618)
- [Installierbares x86_64-Test-Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50873573618/artifacts/17469258474)
- [GTK-Aufnahmen aus der installierten Testlaufzeit](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50873573618/artifacts/17469772626)

## Praktische Abnahme unter KDE Plasma

1. Im Test-Flatpak während der Wiedergabe zwischen Frosted und
   Frosted Fusion wechseln. Qobuz Selection und Albums mit den
   gleichen Filtern und gleichbleibendem Track vergleichen.
2. In einem kleinen und in einem breiten Fenster durch Discover
   scrollen. Suche mit Ctrl+K und Ctrl+Shift+F, Genres, Playlistfilter,
   horizontale Navigation und den Standard- und Kompaktplayer
   bedienen. Den Zugang zu Queue und Now Playing prüfen.
3. Dasselbe mit Glass Off und Reduced Motion wiederholen.
   Bei aktiven Effekten auf den Kopf und den Player über bewegten
   Coverreihen achten. KWin-Skalierung und Hardware-Framezeiten
   gehören zur Nutzerabnahme.
