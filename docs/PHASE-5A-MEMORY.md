# Speicheranalyse vor Phase 5B

[Fortsetzung zur Detailnavigation](PHASE-5A-NAVIGATION-MEMORY.md) ·
[Renderer, Favoriten und Cache](PHASE-5A-RENDERER-LISTS-CACHE.md)

Die Zwischenprüfung vergleicht den Stand `300d86c` mit der Optimierung auf
demselben GTK-Testpfad. Die Messungen unter CachyOS mit KDE Plasma und
NVIDIA sind der Ausgangspunkt. Dort stieg PSS beim Bibliotheksaufbau von
234,30 auf 862,56 MiB und im selben Prozess nach vier Profilwechseln von
863,67 auf 1.314,40 MiB. Separat gestartetes Classic und Frosted lagen
bei 845,31 und 866,90 MiB. Der separat beobachtete VRAM-Wert von 115 MiB
stammt aus der Nutzermessung.

## Ursachen und Korrekturen

- **Titelmenüs.** Jede Zeile erzeugte ein eigenes GTK-Popover einschließlich
  sämtlicher Playlist-Einträge. Bei 1.200 Favoriten und 60 eigenen
  Playlists existierten vor dem Einsetzen der ersten Cover 1.203 Popovers
  im Fensterbaum. Titelzeilen teilen jetzt das unveränderliche
  Playlist-Menümodell ihres Listenaufbaus. Das GTK-Popover entsteht beim
  Öffnen und wird nach dem Schließen freigegeben. Play Next und Add to
  Queue teilen außerdem den gehaltenen Titel.
- **Cover.** Die ursprünglichen Dekodierungen behielten für alle
  Verwendungen bis zu 1.024 Pixel pro Kante. Mit passender Auflösung für
  die maximale dargestellte Größe und den Skalierungsfaktor behält ein
  64-Pixel-Titelcover bei 2× höchstens 128 Pixel auf der kurzen Kante,
  sofern die Quelle sie liefert. Kacheln reservieren 240 logische Pixel.
  Bei einer höheren Dichte bereits angeschlossener Monitore wächst die
  Auflösung bis zur bestehenden Obergrenze von 1.024 Pixeln. Detail- und
  Playercover behalten die volle Auflösung bis zu dieser Grenze.
  Seitenverhältnis und vorhandene Ausschnitte bleiben erhalten. Die
  Skalierung erfolgt im Worker nach der begrenzten Quell-Dekodierung.
- **Bildpuffer.** Ein dekodierter Cacheeintrag erzeugt genau eine
  GTK-Textur. Mehrere Bilder dieses Eintrags können denselben
  Rendercache-Schlüssel verwenden. Der 48-MiB-Cache zählt die
  dekodierten Bytes aller Größen. Ein Widget kann seine Textur über eine
  Cache-Verdrängung hinaus halten. Der komprimierte Plattencache bleibt
  größenunabhängig bei 96 MiB und höchstens 1.024 Einträgen. Verschiedene
  Größen desselben Bildes werden bei einem Cache-Miss auf denselben
  Plattencacheeintrag abgestimmt. Vier Worker begrenzen den parallelen
  Bildabruf und die Dekodierung. Größen- und Formatprüfung bleiben aktiv.
- **Ausgeblendete Ansichten.** Titelcover starten erst beim Einblenden der
  Zeilen und abbrechbare Abrufe enden beim Ausblenden. Eine
  `GtkListBox` kann dabei sämtliche Zeilen einer dargestellten Liste
  mappen. Album-, Künstler- und Playlistraster nutzen `GtkGridView`
  mit recycelten Zellen und übernehmen neue Daten in einer
  Modelloperation. Ausgeblendete Raster wechseln ihre visuelle Factory
  erst beim nächsten Anzeigen. Eine geleerte Warteschlange gibt alte
  Zeilen auch im ausgeblendeten Zustand frei.
- **Profilwechsel.** Der Wechsel entfernt den bisherigen
  CSS-Provider. Zustandsbeobachter melden Signale beim Ausblenden ab.
  Now Playing hat eine begrenzte, ereignisbasiert erzeugte Covertextur
  und gibt die abgeleitete Textur beim Ausblenden frei. In der
  Software-Messung stellte sich nach den ersten Profilwechseln ein Plateau
  ein. KWin und der NVIDIA-Treiber sind hier offen.

## Reproduzierbarer Ablauf

Der opt-in GTK-Test verwendet das echte Fenster, Ansichten und Aktionen.
Er erzeugt pro Lauf eine frische synthetische Bibliothek samt
600 × 600 Pixel großen Coverdateien in einem isolierten, vorgefüllten
Plattencache. Er verwendet 120 oder 1.200 Favoriten, halb so viele Alben,
ein Zehntel so viele Künstler, 60 eigene Playlists sowie 24 Einträge in
der Wiedergabewarteschlange. Die Messumgebung ist GNOME SDK 50 mit
headless Weston, aktivem AT-SPI, Software-Vulkan und 1.100 × 720 logischen
Fensterpixeln. Frosted verwendet Intensität 60.

Startmessung und Bibliotheksaufbau werden getrennt erfasst. Der Test
wechselt dreimal zwischen sechs Hauptansichten, anschließend 24-mal
zwischen Classic und Frosted bei geöffneten Favoriten und zwölfmal
zwischen Standard- und Kompaktvarianten für Navigation und Player.
Now Playing erhält 30 Sekunden lang simulierte Fortschrittsmeldungen.
Nach 5 und 30 Sekunden Ruhe sowie nach dem Leeren der Modelle folgen
weitere Messpunkte. Je Build und Bibliotheksgröße läuft ein frischer Prozess.

Im SDK oder einer gleichwertigen GTK-Umgebung mit aktiver
Wayland-Sitzung und funktionierendem AT-SPI:

```bash
fixture_cache="$(mktemp -d)"
XDG_CACHE_HOME="$fixture_cache" GTK_A11Y=atspi GDK_BACKEND=wayland \
  QOBINE_MEMORY_LIBRARY=1200 \
  cargo test --locked -p gtk-module --lib \
    theme_and_original_profile_resolve_without_css_errors \
    -- --include-ignored --nocapture
```

Für den kleinen Lauf `QOBINE_MEMORY_LIBRARY=120` und einen neuen
Cachepfad verwenden. Für die Referenz denselben Testpfad in `300d86c`
einsetzen. Die `MEMORY`-Zeilen enthalten Messpunkt, RSS, PSS,
Anonymous und Private Dirty in KiB, Titelzeilen, Popovers sowie Anzahl
und RGBA-Nennumfang der unterschiedlichen GTK-Texturobjekte. Der
Nennumfang ist ein Indikator. Gemeinsam genutzte Pixelpuffer und
Rendererkopien können ihn vom realen Speicherbedarf unterscheiden.

Die Auswertung trennt residente Seiten von aktiv belegtem Heap und
Allocator-Reserve. RSS zählt gemeinsam genutzte Seiten vollständig,
PSS anteilig. Anonymous und Private Dirty überlappen sich. Die
zusätzliche Stichprobe über glibc `malloc_info` schätzt Allokationen
als aktuelle Arena-Größe abzüglich freier Blöcke plus separat gemappte
malloc-Blöcke. Thread-Caches und Allocator-Metadaten gehören zur
Schätzung. Direkte Renderer-Mappings und VRAM erfasst sie nicht. Die
Messung löst keine Speicherbereinigung aus.

## Gemessene Ergebnisse

Die Tabelle zeigt PSS in MiB. Bei gleichzeitigen Testprozessen verteilt
Linux gemeinsam genutzte Mapping-Seiten unterschiedlich. Der RSS beim
Start lag in allen vier Läufen zwischen 365 und 370 MiB, Anonymous
zwischen 220 und 223 MiB. Der Bibliotheksanstieg in Anonymous und
Private Dirty bestätigt die Einsparung unabhängig von der PSS-Verteilung.

| Messpunkt | 120 vorher | 120 optimiert | 1.200 vorher | 1.200 optimiert |
| --- | ---: | ---: | ---: | ---: |
| Leeres Fenster | 357,6 | 305,9 | 358,0 | 291,2 |
| Bibliothek nach zehn Sekunden | 615,6 | 431,3 | 2.505,1 | 438,8 |
| Nach drei Runden durch die Ansichten | 778,6 | 526,6 | 2.703,4 | 712,6 |
| Nach 24 Profilwechseln, Frosted aktiv | 639,0 | 516,2 | 2.733,9 | 797,6 |
| Nach zwölf Wechseln von Navigation und Playergröße | 652,3 | 521,5 | 2.739,0 | 748,0 |
| Now Playing | 763,3 | 633,5 | 2.847,5 | 854,3 |
| Nach 30 Sekunden Ruhe | 772,7 | 589,0 | 2.803,3 | 862,6 |
| Fünf Sekunden nach Leeren der Modelle | 720,7 | 584,3 | 2.687,1 | 861,2 |

Zehn Sekunden nach Bibliotheksaufbau sank RSS bei 1.200 Favoriten von
2.515,6 auf 521,9 MiB, Anonymous von 2.336,1 auf 348,0 MiB und
Private Dirty von 2.391,6 auf 394,2 MiB. Der reine Zeilenaufbau vor
Einsetzen der Bilder lag bei 2.445,4 gegenüber 351,3 MiB PSS.
Die Zahl der Popovers sank an diesem Punkt von 1.203 auf 3.
Nach 24 Profilwechseln wurden 504 statt 1.570 unterschiedliche
GTK-Texturen im Fensterbaum gezählt.

Im großen optimierten Lauf lag Anonymous ab dem sechsten Profilwechsel
bis zum 24. zwischen 650,0 und 650,3 MiB. Now Playing hatte eine Textur
mehr. Über 30 Fortschrittsmeldungen blieb ihre Zahl konstant. Nach der
Rückkehr zur Bibliothek und 5 bzw. 30 Sekunden Ruhe lag PSS bei 864,1
bzw. 862,6 MiB, gegenüber 2.821,2 bzw. 2.803,3 MiB in der Referenz.
Der glibc-Stichprobenwert für belegte Blöcke fiel beim Leeren von 655,9
auf 356,9 MiB. Freie Bereiche im Allocator stiegen zugleich von 133,4
auf 431,4 MiB. Die Titelzeilen und Widget-Texturen fielen auf null.
PSS bewegte sich von 862,6 auf 861,2 MiB. Das erklärt den hohen
Restwert dieses Laufs nach tatsächlicher Freigabe. Der Bildcache und
Renderer-Ressourcen können zusätzlich resident bleiben.

Das Software-Rendering reproduzierte den fortgesetzten Anstieg der
CachyOS-Messung nicht. Bei sehr großen geöffneten Titellisten bleiben
durch `GtkListBox` alle Zeilen materialisiert. Eine mögliche Umstellung
auf `GtkListView` würde sichtbare Zeilen recyceln. Sie berührt
Auswahl, Filter, Tastaturbedienung und Play-Aktionen und benötigt eine
separate Abstimmung. Zuerst steht der Vergleich auf KWin mit
NVIDIA-Hardwarebeschleunigung, echten Bibliotheksdaten,
VRAM-Aufzeichnung und längerer Audiowiedergabe aus.

## Prüfungen

Die Linux-Workspace-Tests meldeten 67 bestandene Fälle. Der separate
Qobuz-Client meldete zwölf bestandene Unit-Tests. Formatprüfung und
Clippy für Workspace und GTK waren erfolgreich. Das lokal installierte
x86_64-Testpaket startete offline mit frischem und aktualisiertem
geschütztem Profil. SQLite meldete 3.54.0, beide Datenbanken bestanden
die Integritätsprüfung. Einstellungen sowie die verschlüsselten Qobuz-
und Disconnect-Datensätze blieben beim Update bytegenau erhalten.

Der GTK-Test prüft das wiederholte Öffnen des Titelmenüs, das richtige
Playlistziel und die Freigabe des Popovers. In headless Wayland gibt es
für das programmatische Öffnen keine Eingabeseriennummer für den
Popup-Grab. Die Testvorrichtung verwendet deshalb dasselbe synthetische
Öffnen wie der bestehende App-Menü-Test. Im Produktivbetrieb verwendet
GTK den normalen Popup-Grab. Frühe X11-Läufe mit parallelem Speicherprofiling
erreichten beim Animationsübergang einer Detailseite das Zeitlimit. Der
Scrolltest prüft inzwischen den tatsächlich letzten Albumeintrag bei der
jeweils aktuellen Scrollgrenze. GTK kann die geschätzte Scrollhöhe beim
erneuten Binden von Rasterzellen korrigieren. Unter X11/Xvfb bestanden
danach alle 27 GTK-Tests mit aktivem AT-SPI. Das Resize meldete null
Root-Wechsel. Die GTK-Suite unter headless Wayland bestand mit dem
optimierten Anwendungscode ebenfalls alle 27 Fälle.
