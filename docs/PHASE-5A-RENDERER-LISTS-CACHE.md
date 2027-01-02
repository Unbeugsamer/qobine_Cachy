# Phase 5A · Rendererwahl, Titellisten und Metadaten-Caches

Ausgangspunkt ist `342e8ca` mit begrenztem Bildcache und korrigierten
Lebenszyklen der Detailseiten. Der Nutzertest unter CachyOS, KDE Plasma,
Wayland und NVIDIA ergab nach intensiver Nutzung 1.454,96 MiB PSS mit
Vulkan und 1.259,62 MiB mit OpenGL. Private Dirty lag bei 1.252,02 bzw.
1.095,40 MiB, Anonymous bei 1.235,36 bzw. 1.070,16 MiB. OpenGL lag bei
etwa 238 MiB VRAM und wirkte beim Scrollen und Resize flüssiger.
Bibliotheksinhalte und Nutzungsverlauf waren verschieden. Diese Werte
motivieren die Wahlmöglichkeit und belegen keinen isolierten Renderer-Effekt.

## A · Rendererwahl und Startwiederherstellung

**Preferences → Appearance → Graphics** enthält **Automatic (Default)**,
**OpenGL** und **Vulkan**. Die Auswahl wird in der Datei `renderer` neben
`appearance.ini` im geschützten XDG-Konfigurationsprofil gespeichert.
Die separate Zeile **Active renderer** liest den GSK-Renderer des aktuellen
GTK-Fensters. Das kann vor einem Neustart, bei einem externen Override oder
bei einem Fallback von der gespeicherten Wahl abweichen.

Automatic überlässt die Auswahl GTK. Eine manuelle Einstellung führt unter
Linux vor Tokio und GTK genau einen `exec` mit `GSK_RENDERER=gl` oder
`GSK_RENDERER=vulkan` aus. Ein explizit gesetztes `GSK_RENDERER` gewinnt.
Dadurch bleibt eine Vorgabe wie `cairo` für Diagnosezwecke verfügbar.
Der Prozess behält seine PID. Der neue Prozess erkennt die gesetzte Variable
und startet regulär. GTK 4.22.4 kennt `gl` und kennzeichnet `ngl` als alten
Namen. Die lokal installierten GNOME-50-SDK- und Runtime-Umgebungen
verwenden GTK 4.22.4 und Libadwaita 1.9.3. Cargo löst gtk4-rs 0.11.5 und
libadwaita-rs 0.9.2 auf.
[GTK-Laufzeitoptionen](https://docs.gtk.org/gtk4/running.html#gsk_renderer) ·
[GTK 4.22.4 Renderer-Auswahl](https://github.com/GNOME/gtk/blob/4.22.4/gsk/gskrenderer.c)

Für GTK 4.22.4 gibt es einen offenen Bericht zu einem hybriden NVIDIA-System,
bei dem selbst der GL-Renderer für eine DMA-BUF-Textur Vulkan initialisiert.
Ein weiterer Bericht beschreibt teure Bildpräsentation mit beiden Renderern
auf Intel Gen9 unter Wayland mit GTK 4.22.5. GTK dokumentiert außerdem Grenzen
von Backdrop-Filtern bei zusätzlichen Opazitätsschichten. Diese Berichte
betreffen andere Konfigurationen. Die Beobachtungen liefern Gründe für die
wählbare Einstellung und herstellerneutrale Vorgabe. Ein Ursprung der im
CachyOS-Test beobachteten Ruckler ist damit offen.
[GTK #8550](https://gitlab.gnome.org/GNOME/gtk/-/work_items/8550) ·
[GTK #8450](https://gitlab.gnome.org/GNOME/gtk/-/work_items/8450) ·
[GTK #7903](https://gitlab.gnome.org/GNOME/gtk/-/work_items/7903)

Bei Startproblemen die laufende App beenden und die Rendererwahl im
installierten Test-Flatpak zurücksetzen.

```bash
flatpak run --user io.github.unbeugsamer.QobinePlasma//test --reset-renderer
```

Für eine systemweite Installation `--system` verwenden. Bei nativer
Installation gilt `qobine-plasma --reset-renderer`. Der Befehl entfernt
ausschließlich die Rendererdatei und endet vor GTK, Datenbank oder Wallet.
Wiederholte Aufrufe sind möglich. Eine ungültige oder unlesbare Auswahl
ergibt beim nächsten Start Automatic. Eine reguläre Aktualisierung behält
die gültige Auswahl im XDG-Profil. Der Neustart beendet die Wiedergabe wie
beim üblichen Beenden der Anwendung. Die Anwendung schreibt keine
Flatpak-Overrides.

### Software-Renderer im Vergleich

Je ein Lauf mit headless Weston, 1.280 × 800 Compositorfläche und aktivem
AT-SPI bestätigte `GskGLRenderer` bzw. `GskVulkanRenderer`. Der gemeinsame
Lastpfad kombinierte 24 Größenänderungen, Scrollpositionen und Coverwechsel.
Der zweite Pfad änderte 48 Scrollpositionen ohne Resize. Die Tabelle zeigt
Median, 95. Perzentil und längstes Intervall zwischen GTK-Paints in ms.

| Ansicht | OpenGL mit Resize/Covern | Vulkan mit Resize/Covern | OpenGL nur Scrollen | Vulkan nur Scrollen |
| --- | ---: | ---: | ---: | ---: |
| Classic | 88 / 151 / 163 | 104 / 147 / 182 | 50 / 72 / 133 | 67 / 100 / 133 |
| Frosted Off | 111 / 185 / 223 | 109 / 189 / 218 | 50 / 70 / 133 | 68 / 98 / 133 |
| Frosted Subtle | 270 / 323 / 411 | 316 / 560 / 606 | 192 / 259 / 283 | 267 / 533 / 600 |
| Frosted Strong | 274 / 396 / 470 | 273 / 314 / 500 | 220 / 370 / 485 | 202 / 250 / 309 |

Die Budgets bei 60 und 120 Hz liegen bei 16,7 bzw. 8,3 ms. In der
Software-Messung lagen 23 von 23 Intervallen je kombiniertem Lauf über
16,7 ms. Beim Scrollen waren es 46–47 von 47. Die gemessenen Intervalle
zeigen die Arbeit zwischen Paints. Verpasste Compositor-Frames lassen sich
daraus ohne Präsentationszeitstempel nicht zählen. In zwei Sekunden
Stillstand wurden in beiden Renderern null neue Frames und drei bis fünf
Prozess-CPU-Ticks erfasst. Der Vulkan-Lauf hielt im selben Messpunkt mehr
RSS. Die Reihenfolge der Renderzeiten wechselte je nach Glasstufe. Aus den
beiden Software-Läufen folgt keine Wahl für andere Hardware.

Für die Wiederholung im selben SDK `QOBINE_FROSTED_BENCH=1` sowie
`GSK_RENDERER=gl` oder `GSK_RENDERER=vulkan` mit dem unten genannten
GTK-Test setzen. Die Bezeichnungen Subtle und Strong in der Messung stehen
für die vorhandenen niedrigen und hohen Intensitätswerte.

## B · Favorite Tracks

`GListStore → GtkFilterListModel → GtkSortListModel → GtkSingleSelection`
enthält alle geladenen Favoriten. Das Modell hält jeden Titel einmal. Die
Suche normalisiert Titel, Interpret und Album
einmal je Eintrag. Alphabetische Sortierung verwendet Titel und Interpret.
Ohne Sortierer gilt die ursprüngliche Reihenfolge nach Hinzufügedatum.
Play, Shuffle und Zeilenaktivierung lesen den vollständigen Modellstand
einschließlich außerhalb des Sichtbereichs liegender Einträge.

Der `GtkSignalListItemFactory` gehört je materialisiertem Eintrag ein
Zeilenbinder. Setup baut Widgets und Aktionen auf. Bind setzt die aktuellen
Daten und Ziele. Unbind schließt ein geöffnetes Titelmenü, bricht den
Coverabruf ab und entfernt alte Metadaten und Texturen. Der asynchrone
Bildpfad prüft den Abbruch vor dem Einsetzen der Textur. Wiedergabe- und
Playlistaktionen lesen die gebundene fachliche ID beim Auslösen. Album und
Künstler lassen sich über das Titelmenü öffnen, wenn eine ID vorliegt.
Die Favoritenansicht verwendet die GTK-Auswahl und einen zugänglichen
Zeilennamen aus Titel und Interpret. Ausstehende Bildanfragen bleiben
begrenzt durch die GTK-Materialisierung und die vorhandene Artwork-Pipeline.

Die übrigen Titellisten verwenden weiterhin ihre bisherigen
`GtkListBox`-Modelle und teilen die Zeilenkomponente. Sie behalten ihre
bisherigen Drag-and-drop-, Index- und Wiedergabesemantiken. GTK verwaltet
den Materialisierungspuffer. Die Bildanfragen starten beim Mapping. Die
vorhandenen Bildcache-Grenzen, Detailcover-Auflösungen, Glasqualität,
Scrollabstände und Animationen gelten weiter.

### Vergleich mit `342e8ca`

Die GTK-Messung lief pro Variante in einem frischen Prozess mit headless
Weston, Software-Vulkan, aktivem AT-SPI und 1.100 × 720 logischen Pixeln.
Frosted verwendete Glasintensität 60. Synthetische Cover starteten aus
dem vorgefüllten Datenträgercache. Gemessen wurden Bibliotheksaufbau,
Scrollen vor und zurück, Filterung, Sortierung, drei Navigationsrunden,
24 Profilwechsel, zwölf Wechsel von Navigation und Playergröße, Now Playing,
30 Fortschrittsupdates und zwei Ruhepunkte. Die Favoritenmessung läuft
mit denselben Messpunkten auf beiden Ständen.

| Zeitpunkt mit 1.200 Favoriten | PSS vorher → nachher | Anonymous vorher → nachher | Private Dirty vorher → nachher | Belegter Heap, geschätzt | Materialisierte Titelzeilen |
| --- | ---: | ---: | ---: | ---: | ---: |
| Start | 359,1 → 358,5 | 221,6 → 220,9 | 247,6 → 226,7 | 199,2 → 199,0 | 0 → 0 |
| Unmittelbar nach Aufbau | 416,5 → 378,8 | 277,4 → 239,8 | 305,0 → 245,6 | 274,8 → 234,3 | 1.200 → 205 |
| Nach Favoritenscrollen | 762,8 → 654,6 | 606,5 → 510,4 | 646,2 → 516,2 | 557,3 → 491,2 | 1.200 → 205 |
| Nach Now Playing und 30 s Ruhe | 1.020,9 → 899,0 | 876,1 → 754,5 | 887,3 → 765,6 | 758,0 → 644,2 | 1.224 → 229 |
| Nach Leeren der Modelle und 5 s Ruhe | 1.005,2 → 731,7 | 860,8 → 588,2 | 868,3 → 594,9 | 380,5 → 367,8 | 0 → 0 |

Speicherwerte in MiB. Ab Now Playing enthält der Zeilenzähler zusätzlich
24 Queue-Einträge. Die PSS-Spanne der 24 Profilwechsel lag bei 901,0–982,7
bzw. 833,3–860,4 MiB. RSS lag nach dem Scrollen bei 776,8 bzw. 668,6 MiB.
RSS zählt residente gemeinsame Seiten vollständig, PSS anteilig. Nach
Leeren der Modelle liegen aktiver Heap und PSS weiter auseinander. Die
PSS-Werte enthalten Allocator-Reserven und Abbildungen des Renderers. Der
Heap-Wert ist die Näherung aus `malloc_info`.

Bei 1.200 Favoriten sanken der synchrone Filterwechsel von 228 auf 85 ms
und die alphabetische Sortierung von 1.398 auf 2,5 ms. Das Entfernen des
Filters dauerte 253 statt 167 ms. Dabei bindet GTK wieder viele Zeilen.
Beim Scrollen lagen Median, 95. Perzentil und längstes Intervall zwischen
Paints bei 370 / 649 / 3.433 ms vorher und 277 / 389 / 1.433 ms nachher.
Die 98 bzw. 138 beobachteten Intervalle lagen sämtlich über 17 ms im
Software-Renderer. Für das erste sichtbare Cover lief das Drei-Sekunden-
Fenster in beiden Läufen ab. Ein sichtbares Cover am aufgewärmten
Startpunkt wurde nach 81 bzw. 320 ms erfasst. Diese Stichproben enthalten
Bilddekodierung, Mapping und Software-Rendering. Die Zeiten sind keine
isolierten Cover- oder Hardware-Benchmarks.

Mit 30 Favoriten materialisierten beide Stände 30 Zeilen. Unmittelbar nach
dem Aufbau lagen beide bei rund 364 MiB PSS. Nach dem Scrollen lagen die
Werte bei 443 bzw. 445 MiB. Der erste sichtbare Cover-Messpunkt lag bei
919 bzw. 555 ms, der warme Messpunkt bei beiden unter 1 ms. Die Sortierung
sank von etwa 102 auf unter 1 ms. Filter setzen und entfernen dauerte
nachher etwa 9 und 26 ms gegenüber rund 1 ms vorher. Der hauptsächliche
Speichergewinn entsteht in Listen, die den Materialisierungspuffer von GTK
überschreiten.

Für eine Wiederholung unter GNOME SDK 50 mit einem frischen Cache pro
Prozess `QOBINE_MEMORY_LIBRARY=1200` oder `QOBINE_MEMORY_LIBRARY=30`
setzen. Der Referenzlauf verwendet den Listenstand `342e8ca` mit derselben
ergänzten Messfunktion aus `gtk-module/src/ui/app_shell/resize_test/memory.rs`.
Die getrennte Renderer-Einstellung war bereits im Test-Build. Der
GTK-Test startet den Renderer direkt und öffnet in diesem Lauf keine
Preferences.

```bash
XDG_CACHE_HOME="$(mktemp -d)" GTK_A11Y=atspi GDK_BACKEND=wayland \
  GSK_RENDERER=vulkan QOBINE_MEMORY_LIBRARY=1200 \
  cargo test --locked -p gtk-module --lib \
    theme_and_original_profile_resolve_without_css_errors \
    -- --include-ignored --nocapture
```

## C · Katalog-Metadaten

Der frühere Grenzwert zählte ein Album mit 14 Titeln und eine Playlist
mit 500 Titeln jeweils als einen Eintrag. Die synthetischen Testmodelle
belegen etwa 16, 94 und 393 KiB pro Playlist mit 20, 120 und 500 Titeln.
Das gewöhnliche Album mit 14 Einträgen belegt etwa 12 KiB, das Beispiel mit
180 Titeln etwa 142 KiB. Künstlerseiten und Vorschläge liegen im Test bei
etwa 27–61 bzw. 10 KiB. Gezählt werden String- und Vektorkapazitäten,
inline gespeicherte Modelle sowie ein Zuschlag für die Indexdaten des Caches.
Dekodierte Bilder, GTK-Texturen, Grafiktreiber und andere aktive
Modellkopien liegen außerhalb dieser Gewichte.

Moka 0.12.16 begrenzt Alben und Künstler auf je 16 MiB, Playlists auf
24 MiB und Albumvorschläge auf 8 MiB. Ein Mindestgewicht je Eintrag
erhält die bisherige Obergrenze von 1.000 Einträgen pro Cache. Die
Lebensdauer von einem Tag für Künstler und Playlists sowie sieben Tagen
für Alben und Vorschläge bleibt erhalten. Die Werte sind Zielgrenzen nach
der internen Cache-Wartung. Ein kurzzeitig benutztes Modell kann zusätzlich
neben seinem Cache-Eintrag leben. APIs, die ihre Modelle verarbeiten und
einzelne Felder übernehmen, erhalten weiter eigene Werte.

LRU räumt den Speicher für neu besuchte Seiten frei und hält häufig
wiederbesuchte Seiten durch ihre Aktualität. Die bisherige TinyLFU-Zulassung
ließ im synthetischen Vergleich einige neu besuchte Seiten bis zum zweiten
Abruf außerhalb des Caches. LRU verdrängt dafür einen größeren Anteil älterer
Seiten. Schreiboperationen behalten die bisherige Invalidierung. Löschen
einer Playlist invalidiert jetzt auch ihren Playlist-Detailcache. Die
vollständige Playlist-Paginierung für Shuffle bleibt unabhängig vom
begrenzten Browse-Cache. Favoriten-, Such-, Discover- und Genrecaches
werden weiterhin separat verwaltet. [Moka Cache 0.12.16](https://docs.rs/moka/0.12.16/moka/future/struct.Cache.html)

### Messung der produktiven Cache-Verwaltung

Die Testvorrichtung befüllt die produktiven Moka-Caches nach denselben
Lookups wie im Client. Sie erzeugt 1.200 Einträge je Kategorie aus
synthetischen, bereits geparsten Modellen. Zwölf regelmäßig gelesene
Einträge modellieren häufige Rücknavigation. Die Referenz verwendet
dieselben Modelle und den alten Aufbau mit je 1.000 Einträgen und TinyLFU.
Beide Prozesse starten mit leeren Caches. Dieser Test umfasst die
Cache-Operationen und Modellklone. Ein Live-Katalogabruf, SQLite, GTK und
der Renderer gehören nicht zum Messprozess.

```bash
cargo test --locked -p player-module catalog_cache_measurement -- --ignored --nocapture
QOBINE_CATALOG_LEGACY=1 cargo test --locked -p player-module \
  catalog_cache_measurement -- --ignored --nocapture
```

Mit dem optionalen `LD_PRELOAD`-Probe aus dem
[Bericht zur Detailnavigation](PHASE-5A-NAVIGATION-MEMORY.md#reproduzierbare-messung)
liefert die Ausgabe zusätzlich `malloc_info`. PSS, Anonymous und Private Dirty
stammen aus `smaps_rollup`. Alle Werte in MiB.

| Eingefügte Einträge je Kategorie | PSS vorher → nachher | Anonymous vorher → nachher | Private Dirty vorher → nachher | Geschätzter aktiver Heap vorher → nachher |
| --- | ---: | ---: | ---: | ---: |
| 200 | 46,4 → 46,5 | 33,3 → 33,3 | 44,9 → 45,0 | 30,8 → 30,8 |
| 600 | 107,1 → 74,1 | 94,0 → 60,9 | 105,7 → 72,6 | 91,5 → 57,6 |
| 1.200, nach 5 s Ruhe | 169,6 → 79,2 | 156,4 → 65,9 | 168,2 → 77,7 | 152,3 → 62,1 |

| Wiederbesuch | Treffer vorher (Alben / Künstler / Playlists / Vorschläge) | Treffer nachher |
| --- | --- | --- |
| 12 häufige IDs | 12 / 12 / 12 / 12 | 12 / 12 / 12 / 12 |
| 50 zuletzt besuchte IDs | 0 / 50 / 50 / 0 | 50 / 50 / 50 / 50 |
| 50 ältere IDs | 50 / 50 / 50 / 50 | 50 / 4 / 0 / 50 |

Nach dem letzten Messpunkt hält die gewichtete Variante 722 / 566 / 256 /
829 Einträge. Damit waren gegenüber den 4.000 Einträgen der Referenz
1.627 weitere Einträge verdrängt oder wegen der Kapazität nicht gehalten.
Die 6,3 bzw. 7,4 Sekunden für die gesamte optimierte bzw. alte Einfüge-
und Zugriffsserie enthalten die Erzeugung und das Klonen synthetischer
Modelle. Die Messung liefert keinen Netzwerkdurchsatz.

## Technische Referenzen

- Die GTK-Dokumentation und das gtk4-rs-Buch beschreiben den
  Factory-Lebenszyklus und die Kombination aus ListModel, Sorter, Filter
  und Auswahl. Amberol verwendet `GtkListView` für seine Queue. Recordbox
  trennt Bibliotheksliste und Zeilenkomponente.
  [GTK Listen](https://docs.gtk.org/gtk4/section-list-widget.html) ·
  [gtk4-rs](https://gtk-rs.org/gtk4-rs/git/book/list_widgets.html) ·
  [Amberol](https://gitlab.gnome.org/World/amberol/-/blob/main/src/playlist_view.rs) ·
  [Recordbox](https://codeberg.org/edestcroix/Recordbox/src/branch/main/src/library_view)
- Gapless/G4Music verwaltet eine eigene Zuordnung von Coverquellen.
  Resonance hält Pixbuf und Farbpalette für Cover getrennt bereit.
  Qobine Plasma nutzt dafür seine bereits vorhandene gemeinsame
  Artwork-Pipeline und behält die Größenstaffelung. Die Quellen dienten
  zur technischen Einordnung. Es wurde kein Fremdcode oder fremdes
  Material übernommen.
  [Gapless/G4Music](https://github.com/neithern/g4music/blob/master/src/utils/cover-cache.vala) ·
  [Resonance](https://github.com/nate-xyz/resonance/blob/main/src/model/cover_art_pixbuf_loader.rs)

## Prüfungen und offene Abnahme

- 69 Linux-Workspace-Tests und zwölf separate Qobuz-Unit-Tests bestanden.
  Die optionale Cache-Messung und der synthetische Disconnect-v2-Test liefen
  separat. Letzterer prüfte TLS, Hostnamen, REST/SSE, Schlüsselwechsel und
  redigierte Protokolle mit lokalem Testserver und eigener CA.
- Die GTK-Suiten unter X11/Xvfb und headless Weston mit aktivem AT-SPI
  bestanden je 28 Tests. Mit explizitem Cairo-Renderer bestanden unter X11
  ebenfalls 28 Tests. Der Pilot springt zum letzten gefilterten Eintrag,
  prüft den Fokus- und Auswahlpfad, dessen Kontextaktion und die vollständige
  Wiedergabereihenfolge. Ein anfänglicher Versuch, den GTK-Auswahlwrapper
  direkt als typisierten Iterator zu lesen, schlug fehl. Der produktive
  Handler prüft jetzt die tatsächlichen Elemente. Ein zeitkritischer
  Resize-Test schlug unter paralleler Last fehl und bestand isoliert.
- Die gestartete lokale Anwendung übernahm `gl` und `vulkan` jeweils beim
  Neustart. Ein externer `cairo`-Override gewann. Die Anwendung startete nach
  einer ungültigen Wahl mit regulärer GTK-Auswahl. Zweifaches Zurücksetzen
  entfernte nur die Rendererdatei. Die Prüfung verwendete ein isoliertes
  XDG-Profil und lief offline.
- Formatprüfung und Clippy mit `-D warnings` bestanden im Linux-Workspace
  und im GTK-SDK. Die CI baut x86_64 und aarch64 und prüft beim installierten
  x86_64-Test-Flatpak die Renderer-Wiederherstellung, GTK und SQLite 3.54.0.
- Bei der lokalen Flatpak-Aktualisierung startete die App offline mit einem
  frischen und einem vorhandenen synthetischen Profil. SQLite meldete
  intakte Datenbanken. Vorhandene Einstellungen und beide verschlüsselten
  Datensätze behielten ihre Prüfsummen. Für den lokalen Versionswechsel
  wurde ein SDK-Testpaket verwendet. Der Cloud-Abruf des GitHub-ZIP-Archivs
  wurde vom Artefaktspeicher abgewiesen. GitHub Actions prüfte sein eigenes
  Paket in der installierten Laufzeit.
- RustSec meldete für den unveränderten Workspace-Lockfile null bekannte
  Schwachstellen und fünf bestehende Wartungshinweise zu `chrono`, `paste`,
  `zbus_names`, `zvariant` und `zvariant_derive`. Laufzeit und Hosttreiber
  liegen außerhalb dieses Audits. App-ID, Flatpak-Berechtigungen und
  geschützter Profilpfad sind identisch zum Ausgangsstand.
  [RustSec-Datenbank](https://github.com/RustSec/advisory-db/commit/9af89d8dc6de67777f9d58b78106c8add835ea2b) ·
  [Einordnung der Hinweise](PHASE-3F2.md#rustsec-und-laufzeit)

KWin mit NVIDIA, VRAM, reale Bildserver-Latenz und länger laufende
Audiowiedergabe auf der Zielhardware bleiben praktisch zu prüfen. Der
Screenreader im Desktop und Zugriffe mit einem echten Konto waren ebenfalls
kein Teil der synthetischen Testläufe. Die regulären Checks und das aktuelle
Test-Flatpak stehen im bestehenden Draft-PR bereit.
[Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
