# Speicheroptimierung II – Detailnavigation

Die Nutzermessung auf CachyOS mit KDE Plasma, Wayland und NVIDIA ergab nach
Bibliotheksaufbau und normaler Navigation einen Anstieg von 571,01 auf
1.289,61 MiB PSS. Anonymous stieg von 361,93 auf 1.041,75 MiB, Private
Dirty von 365,27 auf 1.052,04 MiB. Swap blieb bei null. Die Softwaremessung
untersucht reproduzierbare Ursachen auf Basis von `74a0e41`. Ein Anteil
am konkreten NVIDIA-Messwert lässt sich erst mit derselben Plattform und
Bibliothek beziffern.

## Befunde und Korrekturen

- **Eigene Playlists.** Eine Titelzeile besitzt ihren Entfernen-Button und
  ihre Drag-and-drop-Controller. Deren Signal-Closures hielten die
  Zeile selbst oder ihre übergeordnete `GtkListBox`. Die Liste wiederum
  hielt sämtliche eingefügten Zeilen. Der Speichertest weist nach dem Pop
  freigegebene `AdwNavigationPage`-Objekte, aber weiterhin lebende Zeilen
  und von ihnen gehaltene Bildtexturen nach. Drei Runden hinterließen vor
  der Korrektur 2.160 Zeilen. Die Controller verwenden jetzt schwache
  Widget-Referenzen. Playlist-Schreiboperationen arbeiten mit der stabilen
  Playlist-Eintrags-ID. Nach der Antwort prüfen sie, ob die betroffene
  Zeile noch zur Liste gehört und der Eintrag am erwarteten Platz steht.
  Beim Löschen einer ganzen Playlist kann eine verspätete Antwort nur die
  weiterhin sichtbare zugehörige Seite schließen.
- **Historie und Besitzer.** Produktionsdetailseiten werden mit
  `AdwNavigationView.push` hinzugefügt. Das Ereignis `popped` entfernt
  ihren Rust-Handle, auch bei einem Sprung über mehrere Seiten. Einträge
  im aktiven Navigationsstapel bleiben für Zurücknavigation und laufende
  Titelmarkierung verfügbar. Kindaktionen halten jetzt schwache Referenzen
  auf NavigationView und die Sammlung der Detail-Handles. Die
  Warteschlangencontroller verwenden eine schwache Referenz auf das
  Zeilenregister, damit das Register bei der Freigabe der Ansicht weder
  seine eigenen Zeilen noch deren Modelle zurückhält.
- **Asynchrone Lesevorgänge.** Der Detail-Handle besitzt den GLib-Task und
  bricht einen noch laufenden Lesevorgang beim Entfernen von der Historie ab.
  Ein Favoriten-Snapshot pro Detailseite bedient Favoritenstatus,
  Playlist-Untermenü und Titelaktionen. Zuvor konnten drei getrennte Abrufe
  die Bibliotheksdaten klonen. Albumdetails geben das Titelmodell nach dem
  Zeilenaufbau frei, während der Info-Dialog seine Anzeigefelder hält.
  Ein bereits ausgelöster Schreibvorgang darf enden. Seine nachgelagerte
  UI-Arbeit greift über schwache Referenzen auf noch vorhandene Ziele zu.
- **Bildpuffer.** Die 48 MiB beziehen sich auf dekodierte Einträge im
  Bildcache. Ein Widget kann seine Textur nach einer Cache-Verdrängung
  weiter halten. Die Messung trennt Texturen an verfolgten Detailbildern
  von lediglich noch lebenden GDK-Objekten. Detailcover nutzen die
  bestehende volle Auflösung bis zur Obergrenze von 1.024 Pixeln.
  Der Speicherbedarf des Renderers und VRAM sind davon getrennt zu
  beurteilen. Die Metadaten-Caches des Players halten je bis zu 1.000
  Alben, Künstler, Playlists oder Albumvorschlagslisten nach Eintragszahl.
  Sie enthalten keine GTK-Objekte. Die Navigationstestdaten umgehen
  den Katalogabruf, sodass diese Caches hier nicht dimensioniert werden.

## Reproduzierbare Messung

Der Test verwendet dieselben GTK-Detailkonstruktoren, den echten
Navigationsstapel und den produktiven Zeilenaufbau einschließlich der
Bearbeitungs-Controller für eigene Playlists. Synthetische Inhalte
ersetzen die Qobuz-Antworten. Die Cover werden aus einem vorgefüllten
Datenträgercache durch die produktive Artwork-Pipeline geladen.
Pro Profil startet ein frischer Prozess mit 120 Favoriten und
24 synthetischen Warteschlangeneinträgen. Der Ablauf besucht pro Runde
dieselben 60 Detailseiten. Je 20 sind Alben, Künstler und Playlists,
darunter zehn eigene und zehn fremde Playlists. Jede Playlist enthält
72 Titel. Jede Runde nutzt Vorwärtsnavigation, einzelne Rücksprünge,
Sprünge zur Startseite und die Titelmenüs. Nach jeder von drei Runden
folgen fünf Sekunden Ruhe. Der letzte Ruhepunkt liegt bei 30 Sekunden.

Gemessen wurde mit GNOME SDK 50, headless Weston, Software-Vulkan und
aktivem AT-SPI. Das Fenster misst 1.100 × 720 logische Pixel. Classic und
Frosted verwenden dieselben Inhalte und Größen. Frosted verwendet
Glasintensität 60. Die Messvorrichtung deaktiviert ausschließlich
die Navigationsanimation, damit jeder Messpunkt hinter dem Pop liegt.
Die normale GTK-Suite prüft Navigation mit aktivierten Übergängen.

Für jede Kombination aus Profil und Stand einen frischen Cache im SDK
oder in einer vergleichbaren GTK-Umgebung mit Wayland und aktivem AT-SPI
verwenden. Der Messpfad auf dem unveränderten Anwendungscode ist Commit
`c231b85`.

```bash
fixture_cache="$(mktemp -d)"
XDG_CACHE_HOME="$fixture_cache" GTK_A11Y=atspi GDK_BACKEND=wayland \
  QOBINE_MEMORY_NAVIGATION=frosted \
  cargo test --locked -p gtk-module --lib \
    theme_and_original_profile_resolve_without_css_errors \
    -- --include-ignored --nocapture
```

Für Classic `QOBINE_MEMORY_NAVIGATION=classic` setzen. Der zusätzliche
Schalter `QOBINE_EXPECT_DETAIL_RELEASE=1` prüft auf dem reparierten Stand,
dass nach dem Ruhepunkt keine verfolgten Seiten, Zeilen, Popovers oder
Bild-Widgets mehr leben.

`MEMORY` liefert die Werte aus `smaps_rollup` in KiB sowie die
Ressourcenzahlen des aktuellen Fensterbaums. `DETAILS` zählt verfolgte
Seiten, Titelzeilen, Popovers, Texturen in noch lebenden Detailbildern
und über schwache Referenzen noch beobachtbare GDK-Texturen. Diese letzte
Zahl enthält z. B. Cache-Einträge oder Texturen, die auch in der
Bibliothek genutzt werden. Sie ist kein Maß für GPU-Speicher.

Für die Heap-Stichprobe auf glibc/Linux einen temporären Probe-Build
erstellen und beim Start des GTK-Testprogramms per `LD_PRELOAD` laden.

```bash
probe="$(mktemp -d)/memory-probe.so"
cc -shared -fPIC gtk-module/qa/memory-probe.c -o "$probe" -ldl
```

Der Probe-Code erfasst ohne Speicherbereinigung `malloc_info` an den
`smaps_rollup`-Messpunkten. In den Gesamtwerten der XML-Ausgabe gilt
als Näherung `system/current + total/mmap − total/fast − total/rest`.
Freie Arena-Blöcke sind `total/fast + total/rest`. Thread-Caches und
Allocator-Metadaten gehören zur Schätzung. Direkte Renderer-Mappings,
Grafiktreiber und VRAM liegen außerhalb dieser Erfassung.

## Messergebnisse

Alle Speicherwerte in MiB. Der letzte Ruhepunkt folgt auf 180 Besuche
von 60 unterschiedlichen Seiten.

| Profil nach 30 Sekunden Ruhe | PSS vorher → nachher | Anonymous vorher → nachher | Private Dirty vorher → nachher | Belegter Heap, geschätzt | Freie Allocator-Blöcke |
| --- | ---: | ---: | ---: | ---: | ---: |
| Classic | 658,3 → 472,8 | 512,1 → 326,6 | 541,5 → 356,0 | 481,5 → 297,4 | 47,8 → 46,7 |
| Frosted | 644,4 → 550,8 | 540,6 → 385,9 | 559,4 → 412,7 | 512,0 → 357,6 | 46,0 → 45,9 |

| Zeitpunkt | Classic Anonymous vorher → nachher | Frosted Anonymous vorher → nachher |
| --- | ---: | ---: |
| Bibliothek geladen | 235,3 → 227,2 | 309,0 → 310,5 |
| Nach Runde 1 und 5 Sekunden Ruhe | 382,1 → 321,7 | 432,9 → 380,6 |
| Nach Runde 2 und 5 Sekunden Ruhe | 446,9 → 326,7 | 486,8 → 384,6 |
| Nach Runde 3 und 5 Sekunden Ruhe | 512,2 → 326,7 | 540,8 → 386,0 |

Vor der Korrektur waren nach jeder Runde 720 zusätzliche Titelzeilen
aus eigenen Playlists erreichbar. Die Detailseiten selbst und die
Titelmenü-Popovers waren nach dem Pop bereits freigegeben. Nach Runde 3
hielten die verbliebenen Zeilen 48 verschiedene Texturen. Danach
meldeten beide optimierten Läufe ab Runde 1 an den Ruhepunkten null
Detailseiten, Titelzeilen, Popovers und Texturen an verfolgten
Detailbildern. Rund 80 verschiedene zuvor auf Detailseiten beobachtete
GDK-Texturen waren in beiden Varianten noch auffindbar. Zu diesem Wert
tragen der begrenzte Bildcache und überlappende Bibliothekscover bei.

Der geschätzte belegte Frosted-Heap lag nach den drei Runden bei
355,4, 358,2 und 357,7 MiB. Die Referenz wuchs auf 406,5, 459,7 und
512,0 MiB. Die freien Allocator-Blöcke blieben in derselben Größenordnung.
Das Ausbleiben des Wachstums deckt sich mit den freigegebenen
Zeilenobjekten. PSS schwankt zusätzlich mit dem Rendering und der
anteiligen Zählung gemeinsam genutzter Seiten. Der verbleibende Abstand
zum geladenen Startbild umfasst unter anderem die aufgewärmten
Bibliotheks- und Renderer-Ressourcen.

## Bewertung einer GtkListView-Migration

`GtkListBox` baut alle Zeilen der geöffneten Liste auf. `GtkListView`
mit `GListModel` und einer `SignalListItemFactory` würde sichtbare und
vorgehaltene Zeilen recyceln. Ein gemeinsamer Zeilenbinder kann Text,
Bild, Metadaten und Kontextaktionen in `bind` setzen. In `unbind` löst
er alte Action-Ziele, bricht den Bildabruf ab und setzt Auswahlzustände
zurück. `setup` verbindet Bedien- und Zugänglichkeitssignale einmal.
Die Auswahl läuft über ein `GtkSingleSelection`-Modell. Aktivierung
und Kontextaktionen ermitteln die aktuelle fachliche ID statt einer
bei Widget-Erstellung gespeicherten Listenposition.

| Liste | Umsetzung und Abnahmepunkte |
| --- | --- |
| Favoriten | Geeigneter Pilot. Filter und Sortierung über `GtkFilterListModel` und `GtkSortListModel`. Aktivierung und Shuffle verwenden die sichtbare Reihenfolge, die gesamte Favoritenmenge bleibt modelliert. |
| Albumtitel | Überschaubare zweite Verwendung. Nummern, verfügbare Titel und der Index im Album bleiben für Play und die aktuelle Titelmarkierung erhalten. |
| Künstlertitel | Die vorhandenen bis zu zehn Top-Titel begrenzen den Nutzen. Wiederverwendung des Zeilenbinders genügt, wenn Favoriten und Albumtitel stabil sind. |
| Playlists | Größter Nutzen bei langen Listen. Playlist-Eintrags-ID kennzeichnet Duplikate eindeutig. Filterposition, Position für die Wiedergabe und serverseitige Position für Entfernen und Drag-and-drop bleiben getrennt. Shuffle Play lädt weiterhin die vollständige Playlist. |
| Warteschlange | Zuletzt migrieren. Stabile Queue-ID für Duplikate, inkrementelle Wiedergabemarkierung und konsistente Auswahl. Drag-and-drop muss Datenmodell und Playeroperation gemeinsam aktualisieren. |

Vor der Umstellung einer Liste sind Aktivierung mit Maus und Tastatur,
Navigation mit Tab und Pfeiltasten, Fokus bei neu gebundenen Zeilen,
Screenreader-Namen, Kontextmenüs, Mehrfacheinträge, Filter und
Wiedergabeposition zu prüfen. Für Listen mit Drag-and-drop kommen
abgebrochene und veraltete Ziehvorgänge sowie Änderungen während der
Wiedergabe hinzu. Die umfassende Migration erfordert eine separate
Freigabe. Die aktuellen Korrekturen beheben die Haltezyklen unabhängig
von einer späteren Virtualisierung.

Die separat freigegebene Umsetzung startet mit Favorite Tracks. Der
Folgebericht erfasst den Favoriten-Piloten und misst die zuvor ausgeklammerte
Metadaten-Cache-Verwaltung. [Renderer, Favoriten und Cache](PHASE-5A-RENDERER-LISTS-CACHE.md)

## Prüfungen und offene Plattformmessung

Vier Navigationsmessungen liefen bis zum Ende. Die Prüfungen der
Ressourcenfreigabe waren in Classic und Frosted erfolgreich. Die
Workspace-Suite meldete 67 bestandene Fälle, die separate Qobuz-Suite
zwölf. Formatprüfung, Clippy und der Test-Build der optionalen
Allocator-Probe waren erfolgreich. In einem parallelen Testlauf
erreichte der grafische X11-Vergleich einen abweichenden Blur-Messwert.
Der Offline-Pakettest erreichte bei gleichzeitiger Last das Zeitlimit.
Beide Prüfungen wurden für die Wiederholung vom Profiling getrennt.

Die GitHub-Prüfung testet das installierte Test-Flatpak im headless
Wayland-Laufzeitprofil mit aktivem AT-SPI. Visuelle Dateien entstehen
bei der separat wählbaren Workflow-Eingabe `capture_visuals`.
[Prüfungen im Draft-PR](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

Offen sind der Vergleich auf CachyOS/KWin mit NVIDIA und realer Bibliothek,
die dortige VRAM-Messung, echte Audiowiedergabe während langer Navigation
und bestätigte Playlist-Schreiboperationen mit einem realen Konto.
