# Qualitätssicherung und Sicherheit für PR #1

Die folgenden Korrekturen betreffen die GTK-Basis des früheren Qobine Cachy.
Für den neuen Paketnamen und den getrennten Profilwechsel gilt der
[Phase-1-Bericht](../docs/PHASE-1.md). Der aktuelle Stand von Bildabruf,
Suche und Desktopintegration steht im [Phase-2-Bericht](../docs/PHASE-2.md).

## Befunde und Korrekturen der früheren GTK-Basis

| Befund | Korrektur oder Entscheidung |
| --- | --- |
| Eine fehlgeschlagene Coveranfrage sperrte dieselbe URL bis zum Titelwechsel. Anfragen konnten nach der Freigabe ihrer Widgets weiterlaufen. | Fehlgeschlagene Anfragen bleiben wiederholbar. Beim Zerstören des Bild-Widgets wird die zugehörige Anfrage abgebrochen. Im Player überschreibt ein später Callback keine neuere Anfrage. |
| Disconnect setzte den Ablauf bei HTTP 4xx oder 5xx fort. Unkodierte Gerätenamen oder Passwörter konnten zusätzliche Query-Parameter bilden. | Query-Parameter werden über den HTTP-Client kodiert. HTTP-Fehler werden vor der Auswertung des Inhalts erkannt. Fehler und SSE-Transportfehler behalten keine URL mit Zugangsdaten. Das Protokoll bleibt kompatibel. |
| Eine geerbte `DATABASE_URL` konnte das GTK-Profil auf das Original lenken. | GTK verwendet seinen eigenen Datenpfad. Andere Frontends behalten ihren bisherigen Override. Qobine Plasma verwendet `qobine-plasma` für Datenbank, Darstellung und Cache. Eine Kopie der alten SQLite-Datei ist kein Teil des optionalen Imports. Ein vom Benutzer gewählter gemeinsamer Cache oder umgebogene XDG-Verzeichnisse bleiben ausdrückliche Eingriffe. |
| Fehler beim Dekodieren einer Qobuz-Antwort konnten den gesamten Antworttext protokollieren. | Der Fehler enthält Zeile und Spalte. Ein Test prüft, dass beide Authentifizierungsheader als sensibel markiert und im Debug-Format redigiert werden. |
| Die Web-Formatprüfung verwendete auch Schreiboptionen. Filter für die SQLx-Metadaten zeigten auf den falschen Pfad. Änderungen am Manifest konnten ein Paket prüfen, aber es gab keinen klaren manuellen Testartefakt-Ablauf. | Rein lesender Web-Formatcheck, `npm ci`, Lockfile-Prüfungen, ergänzte Pfadfilter sowie ein manueller x86_64-Lauf auf der vorhandenen Workflow-Datei. Der Test-Build validiert Metadaten und führt die displayunabhängigen GTK-Tests im SDK aus. |

## Sicherheit und Rechte

- **Geschütztes GTK-Profil.** Qobuz- und Disconnect-Zugangsdaten
  liegen im geschützten Speicher. SQLite hält die Konfiguration und
  blockiert Klartextschreibversuche per Trigger. Alte Profile, Backups
  und andere Frontends haben eigene Voraussetzungen.
  [Geschützte Speicherung](../docs/PHASE-3D.md)
- **SQLite-Sicherheit.** Phase 3F.1 bündelt SQLite 3.54.0 über SQLx 0.9.1.
  Der x86_64-Paketcheck überprüft die SQLite-Version über den Diagnosebefehl
  der installierten App. Audit-Befunde und Profilprüfungen stehen im
  [Phase-3F.1-Bericht](../docs/PHASE-3F1.md).
- **Disconnect v2.** GTK-Client und separat betriebener Server
  verwenden Header-Authentifizierung über geprüftes HTTPS. Eigene
  Reverse-Proxys und echte Mehrgeräte-Setups brauchen weiterhin die
  praktische Abnahme. [Phase 3E](../docs/PHASE-3E.md)
- **Sicherheits- und Datenschutzregressionen.** Qobuz-Redirects,
  geheime Header, Cache-Dateien und der Kontobereich sind Bestandteil
  der automatisierten Prüfung. Die GTK-Konsole übernimmt geprüfte
  App-Diagnosen. Runtime und Host bleiben eigene Sicherheitsbereiche.
  [Phase 3F.2](../docs/PHASE-3F2.md)
- **Flatpak:** Kein Zugriff auf Home oder Host-Dateisystem, kein genereller D-Bus-Zugriff. Wayland ist der Standardpfad. X11-Fallback und gemeinsames IPC stützen den X11-Pfad. PulseAudio bietet den Audiopfad, DRI das Rendering, und Netzwerk wird für Qobuz und optional Connect/Disconnect benötigt. Der MPRIS-Name ist auf die Fork-ID begrenzt. Die frühere GVfs-Regel entfällt mit dem direkten HTTPS-Bildabruf in Phase 2. Die Standby-Sperre nutzt im Flatpak das Desktop-Portal. Für X11/IPC und DRI gelten die bestehenden Freigaben. Der gewählte Cacheordner kann über den Dateiportal-Dialog gezielt freigegeben werden.

## Funktions- und Ressourcenprüfung

- Die GTK-Regressionstests verwenden synthetische Daten. Sie prüfen unter anderem CSS und Originalprofil, Cover-Farbprobe, Abbruch und erneute Bildanfrage, Wiedergabeleiste und die ausbleibende Rückkopplung von Fortschritts- oder Lautstärkeupdates an den Player.
- Die Albumansicht nutzt weiterhin die vorhandene GridView und hält über noch laufende Coverabrufe keine starken Widget-Referenzen. Die Farbstichprobe begrenzt die Texturgröße auf 1024 × 1024 und prüft ein kleines Raster. Eine RSS-/CPU-Messung mit großer Qobuz-Bibliothek, langsamer Verbindung und schnellen Titelwechseln steht aus. Der direkte Abruf begrenzt komprimierte Antworten auf 8 MiB und dekodiert außerhalb des GTK-Hauptthreads.
- Manuelle Abnahme auf **CachyOS mit Plasma/Wayland:** Original und Testversion parallel starten, unter 100/125/150 Prozent Skalierung Navigation und Fenstersteuerung prüfen. Danach Anmeldung, Suche, Favoriten, Listen, Warteschlange, Gerätewechsel, Mediensteuerung, Seek, Lautstärke, F11/Esc, Ausgabe über PipeWire sowie Paketupdate mit bestehendem Fork-Profil prüfen. Diese Schritte benötigen einen realen Desktop, ein Audiogerät und ein Qobuz-Konto.


## Abmeldung und Neustart

Für die Plasma-Abnahme mit einem Testkonto Wiedergabe starten, eine
Warteschlange füllen und Album, Bibliothek und Vollbild öffnen. Bei
erfolgreichem „Abmelden und beenden“ prüfen, dass Wiedergabe endet
und KDE-Mediensteuerung keine alten Metadaten mehr anzeigt. Nach dem
Start muss die lokale Warteschlange leer sein. Mit einem Konto erneut
anmelden und prüfen, dass alte Inhalte und Fortschritt ausbleiben.
Lautstärke, Darstellung und der separat hinterlegte Disconnect-Eintrag
müssen erhalten sein. Einen Fehler beim Wallet-Zugriff gesondert prüfen.
[Praxistest und Regressionen](../docs/PHASE-3F2.md#nachbesserung-nach-dem-cachyos-praxistest)

## Designarchitektur

- Die GTK-Tests prüfen Standardwerte in einem frischen geschützten Profil,
  Übernahme und Speichern bisheriger Darstellungswerte sowie registrierte,
  inkompatible und fehlerhafte Designs. Dazu gehören unabhängige
  Einstellungen und der Rückfall auf die integrierte Ansicht.
- Der Displaytest prüft die tatsächlich gemessenen Covergrößen 200, 156
  und 128, CSS-Profile, das Verschieben derselben Zeitleiste und das
  Ausbleiben einer Layout-Benachrichtigung bei einem Akzentwechsel.
  Die vorhandenen Such-, Kontobereichs- und Playerregressionen laufen
  im selben Test.
- Für die manuelle Abnahme unter Plasma/Wayland ein reguläres Testpaket
  aktualisieren, gespeicherte Darstellung prüfen und Profilauswahl,
  Coverakzente, Tastaturfokus, F11/Esc und Skalierung ausprobieren.
  [Phase 4A.1](../docs/PHASE-4A1.md)


### Fenstergrößen und Vollbild

Der GTK-Displaytest verwendet die gemeinsame Shell und Playerleiste mit
synthetischer Bibliothek, langen Titel- und Interpretennamen, ausgewähltem
Titel und laufenden Positionsupdates. Er fährt die Breite mehrfach herunter
und wieder hoch. Dabei prüft er die sichtbare Seitenleiste, das
Inhaltsminimum und die Auswahl aller Navigationsbereiche. Er zählt
Root-Wechsel der Seiten und des Sortierknopfs, öffnet und schließt das
Sortiermenü und beobachtet einen Eventloop-Heartbeat. Er prüft Original
und Classic, normale und kompakte Dichte, Farbschemata und wechselnde
Coverakzente. Der Displaytest lässt sich mit echtem AT-SPI-Bus ausführen.
Er prüft dann auch den AT-SPI-Kontext von Sortierknopf und Menü.

F11 und Esc sind als Beschleuniger an die bestehenden Fensteraktionen
gebunden. Der Displaytest prüft den Wechsel in beide Richtungen, wenn
der Window-Manager Vollbild unterstützt. Die Abnahme am realen Desktop
umfasst zusätzlich das Ziehen der Fensterkante unter KWin bei
Wiedergabe und bei 100, 125 und 150 Prozent Skalierung. Die Seitenleiste
muss beim Ziehen sichtbar bleiben. Nach dem Verkleinern Bibliotheksbereiche
wechseln, zum Detail navigieren, zurückkehren und das Sortiermenü bedienen.
[Zweite Nachbesserung zu Phase 4A.1](../docs/PHASE-4A1.md#zweite-nachbesserung-stabile-navigation)


### Profilauswahl

Der Displaytest schaltet Original und Classic über die Profilauswahl
mehrfach bei simulierter Wiedergabe um. Er prüft verfügbare Einstellfelder,
erhaltene individuelle Werte, Titel, Zeitleiste, Lautstärke, ausbleibende
Playerbefehle und das erneute Laden des gespeicherten Profils.
[Phase 4A.2a](../docs/PHASE-4A2A.md)


### Navigation und Suche

Die Display-Fixture wechselt Standard und Kompakt mit Original und Classic
und prüft die dauerhaft eingehängte Navigation bei getrennten Änderungen
von Fensterbreite und -höhe, den fokussierbaren letzten Eintrag, Icons,
Tooltips, Auswahl und zugängliche Namen. Sie prüft Größenwechsel bei
geöffnetem Sortiermenü sowie die Rückkehr aus Suche und Ergebnisdetails.
Der Playlist-Filter testet unveränderte Titelindizes. Der Neustarttest
lädt die gespeicherte Navigationsdarstellung erneut.
[Phase 4A.2b](../docs/PHASE-4A2B.md)


### Playergröße

Unter **Preferences → Appearance → Player size** während der
Wiedergabe mehrfach zwischen Standard und Compact wechseln. In beiden
Profilen auf kleinere Cover und vertikale Abstände, lesbare Titel,
vollständige Tooltips und erreichbare Transport- und Ausgabeaktionen
achten. Die Bibliotheksdichte unabhängig umstellen. Einen langen Titel
bei geringer Fensterbreite sowie F11 und Esc prüfen. Nach Profilwechsel,
Neustart und Flatpak-Update sollten die gespeicherte Playergröße und das
geschützte Profil verfügbar sein.

Die Display-Fixture prüft Standard und Compact in beiden Profilen,
die GTK-Mindesthöhe, Widget-Rooting, Play/Pause-Zustand und Fokus.
Sie berücksichtigt schmale und niedrige Fenster, laufende synthetische
Positionsupdates, Suche und Filter. Der Konfigurationstest lädt eine
ältere Datei ohne `player-size` sowie einen ungültigen Wert.
[Phase 4A.2c.1](../docs/PHASE-4A2C1.md)


### Now Playing

In Original und Classic einen Titel abspielen. Now Playing über die
Playerleiste und F11 öffnen, per Rücktaste und Esc zur vorherigen Ansicht
zurückkehren. Titel, Wiedergabestatus, Position und Lautstärke beobachten.
Mit Tab die Steuerung erreichen, die Warteschlange öffnen und einen Titel
wählen. Einen Favoriten hinzufügen und wieder entfernen. Bei langer
Metadatenanzeige die Tooltips, Anordnungen bei kleinen Fenstern und die
Lesbarkeit bei hoher Skalierung prüfen. Im Kompaktmodus die reale Höhe
mit Standard vergleichen. Abmeldung aus Now Playing muss den Player und
seine kontobezogenen Inhalte zurücksetzen.
[Phase 4A.2c.2](../docs/PHASE-4A2C2.md)


### Vollständige Playlists und Wiedergabemodi

Eine lange Playlist mit doppelten Einträgen über **Shuffle Play** starten.
Die Warteschlange mit der Quellreihenfolge vergleichen und den Durchlauf
ohne Repeat verfolgen. Eine leere Playlist und einen abgebrochenen bzw.
fehlgeschlagenen Abruf bei laufender Musik prüfen. Der laufende Titel
soll bei einem Ladefehler weiterlaufen.

Shuffle an und aus sowie Repeat Off, All und One über **Playback modes**
in Original, Classic, Compact, Now Playing und MPRIS prüfen. Position
und Titel müssen beim bloßen Moduswechsel erhalten bleiben. Bei Repeat
One einen Titel manuell überspringen, bei Repeat All die Queue-Grenzen
in beide Richtungen prüfen. Beim Wiederöffnen einer geschützten Sitzung
müssen Reihenfolge und Modi verfügbar sein. Abmeldung muss beides leeren.
Bei Connect oder entferntem Disconnect bleiben die lokalen Modi als
nicht verfügbar gekennzeichnet.

Die Display-Fixture läuft mit echtem AT-SPI unter X11 und headless
Wayland. Native Abnahme erfolgt unter KDE Plasma/Wayland. Die regulären
GitHub-Prüfungen decken Linux x86_64 und aarch64 sowie Flatpak ab.
[Phase 4A.3](../docs/PHASE-4A3.md)


### Search My Music

Ctrl+Shift+F und den sichtbaren My-Music-Einstieg prüfen. Zwischen
Katalogsuche, My Music und Ansichtsfilter wechseln. Beim Öffnen eines
Trefferdetails und Zurücknavigieren müssen Suchbegriff, Kategorie und
Ergebnisse verfügbar bleiben. Einen Titel suchen, der nur in einem
gespeicherten Album oder einer Playlist vorkommt. Mehrere Fundstellen
öffnen und gleichnamige Aufnahmen unterscheiden.

Eine Aktualisierung bei gültigen Treffern starten, dann während eines
Abrufs abmelden und mit einer anderen Testbibliothek neu anmelden.
Vorübergehend Netzwerkverbindungen trennen und die Anzeige unvollständiger
bzw. älterer Daten prüfen. Lokale Playliständerungen und manuelle
Aktualisierung nach einer externen Qobuz-Änderung testen. Bei großen
Bibliotheken CPU und Speicher auf der Zielplattform beobachten.
[Phase 4A.4](../docs/PHASE-4A4.md)


### Bedienung, persönliche Maße und Reshuffle

Die Abnahme von 4A.5 umfasst das Suchfeld im Hauptfenster, die Bereichsauswahl
mit einer beibehaltenen Anfrage, den lokalen Filter, Sortierzustände,
Tastenkürzel, Profile und Größenvarianten. Die Resize-Suite misst
x-Koordinaten und Breiten der Player-Steuerung bei stark wechselnden
Metadaten und prüft Fokus, AT-SPI und Root-Signale. Lautstärkeregler
verwenden dieselbe Einstellung und senden keine Rückkopplung bei
Backend-Updates. Testfälle prüfen vollständiges Reshuffle mit Duplikaten,
SQLite-Wiederherstellung, Repeat und Abmeldung.
[Praktischer Testplan und Ergebnisse](../docs/PHASE-4A5.md#prüfung)


### Gerenderte GTK-Oberfläche von 4A.5

Die Display-Suite prüft zusätzlich gemappte und allokierte
Navigationsüberschriften, das direkt nutzbare Kopf-Suchfeld, sichtbare
Suchoptionen und lokale Filter. Sie misst quadratische Cover sowie
sichtbare Spalten in Small und Large. Das schmale Suchfenster muss den
ersten Treffer oberhalb der Playerleiste zeigen. Mit aktivem AT-SPI
bleiben die vorhandenen X11- und Wayland-Resize-Prüfungen erhalten.

Für reproduzierbare PNG-Aufnahmen `QOBINE_UI_SCREENSHOTS` auf ein
existierendes Ausgabeverzeichnis im GTK-Testprozess setzen und
`cargo test -p gtk-module --lib -- --include-ignored` unter einem
Display ausführen. Bilder verwenden ausschließlich synthetische Daten.
[Ergebnisse und offene praktische Abnahme](../docs/PHASE-4A5.md#nachbesserung-der-sichtbaren-benutzeroberfläche)

### Mindestfenster und Artwork nach der Plasma-Abnahme

Der Displaytest startet mit einer Größenvorgabe unter 640 × 500 logischen
Pixeln, prüft die tatsächliche Hauptfläche und fordert während simulierter
Wiedergabe erneut kleinere Maße an. Er vermisst Suche, Filter und Player
in den Bibliotheksansichten und kontrolliert die Erreichbarkeit von Queue.
Der Discover-Test verwendet ein Banner, ein quadratisches Bild und zwei
Ersatzfälle. Der Albumtest vergleicht quadratische Cover sowie die
Ausrichtung der Beschriftungen bei kurzen und langen Metadaten.
[Ergebnisse der Abschlussprüfung](../docs/PHASE-4A5.md#abschluss-nach-der-plasma-abnahme)

### Frosted und Floating Glass

Die Display-Suite prüft Profilauswahl und Effektpräferenz, normale und
kompakte Wiedergabe, die Suchfeldübergabe aus Detailseiten sowie die
Bildtönung und den zwischengespeicherten GSK-Hintergrund. Standard und
Kompakt bleiben bis zum Bedienminimum geprüft. Der PNG-Ausgabepfad
`QOBINE_UI_SCREENSHOTS` erfasst die produktive Hierarchie mit synthetischen
Daten. `QOBINE_FROSTED_BENCH=1` ergänzt den Vergleich mit Classic anhand
von Profilanwendung, Resize, Scrollen, Coverwechseln und simuliertem
Wiedergabefortschritt. Hardware- und KWin-Prüfungen stehen im Phasenbericht.
[Phase 5A](../docs/PHASE-5A.md)

Die erweiterten Frosted-Anzeigeprüfungen vermessen Dock, Porträts,
Playlistkarten und die begrenzte Playerbreite. Sie prüfen die tatsächliche
Playlistaktion, die Filterung der Galerie, die Markierung der Wiedergabe,
die Alpha-Ränder der maskierten Covertextur und deren Wiederverwendung.
Der Test rendert Fenster- und Vollbildansichten mit synthetischen
hellen, dunklen und kontrastreichen Covern.
[Gestalterische Nachbesserung](../docs/PHASE-5A.md#gestalterische-nachbesserung)

### Material und Mikroanimationen

Die GTK-Suite prüft den Glas-Schalter, den Altwertimport, getrennte
Animations- und Materialeinstellungen sowie die Profilsymbole. Die
Anzeigetests schalten zwischen Off, Reduced, Normal und Enhanced und
testen beide systemseitigen Varianten für reduzierte Bewegung. Sie
prüfen den Stillstand nach einem Übergang, den Renderer-Fallback und
die Freigabe der Covertextur beim Ausblenden. Für Now Playing werden
lange Metadaten einschließlich der sichtbaren Elternallokation geprüft.

Der Test prüft gerenderte Glasflächen, ihre Ersatzdarstellung, Light,
Dark, AMOLED und die GTK-Backdrop-Farben im inaktiven Fensterzustand.
`QOBINE_FROSTED_BENCH=1` protokolliert Frame-Intervalle
im kombinierten Scroll- und Coverwechseltest sowie Prozess-Ticks
beim Wechsel des Wiedergabesymbols.
[Material und Mikroanimationen](../docs/PHASE-5A.md#materialgestaltung-und-mikroanimationen)

### Abschlussnachbesserung

Der Frosted-Anzeigetest prüft Scroll-Endabstände am produktiven GridView,
die Glasüberlagerung und die Erreichbarkeit von Preferences und App-Menü.
Ein kontrastreiches Testcover liegt unter den tatsächlichen Glasflächen.
Der Test vergleicht die lokalen Pixelkanten unter Seitentitel, lokalen
Werkzeugen und Player im nativen Renderer mit der Materialdarstellung
ohne Filter. Er prüft die gerundeten Clipkanten und den unteren Fensterrand.
Die Bewegungstests prüfen die Geometrie beim Hover und Drücken, Profilwechsel,
Systemvorrang und Stillstand nach den Übergängen.

Die x86_64-GitHub-Action lädt unter `qobine-frosted-ui-x86_64` gerenderte
PNG-Dateien und WebM-Sequenzen aus headless Weston mit AT-SPI hoch. Das
Artefakt verwendet eine separat ausgeführte GTK-Testbinärdatei mit
synthetischen Inhalten. Diese Binärdatei gehört zum Test und fehlt im
installierbaren Paket. `QOBINE_UI_CAPTURE` beschränkt bei gesetztem
`QOBINE_UI_SCREENSHOTS` die Ausgaben auf kommagetrennte Namen. Die
visuellen Nachweise umfassen wenige repräsentative Aufnahmen der
geänderten Bereiche und bei Bedarf einen kurzen Animationsclip.
Weitere Bilder dienen konkreten technischen Prüfungen. Die vollständigen
automatisierten Funktions-, Sicherheits- und Regressionstests laufen
bei jeder Auswahl.
[Glaskanten und Bedienelemente](../docs/PHASE-5A.md#glaskanten-und-bedienelemente)

### Gestalterischer Feinschliff

Der Pixeltest prüft die Glasgrenzen von Bibliothekswerkzeugen und Player. Im Now-Playing-Test behalten die
sichtbaren Kopf- und Wiedergabeaktionen beim Hover und Drücken ihre
Klickflächen. Die Aufnahmen zeigen repräsentative Seitenwerkzeuge und
die getönten Playeraktionen mit synthetischen Metadaten.
[Gestalterischer Feinschliff](../docs/PHASE-5A.md#gestalterischer-feinschliff)

### Stabilisierung vor 5B

Der GTK-Test vermisst Backdrop-Blur und Clipkanten getrennt an der Suche,
den Seitenwerkzeugen und dem Player. Der Lauftexttest prüft Titel,
Album und Interpret, unveränderte Transportpositionen, Fortschritts-
und Queue-Updates, Hover, Systemvorrang, Reduced und Wechsel zu Now
Playing. Kürzere Texte bleiben unbewegt. Der Lauftexttest misst Lesepause,
Rücklauf und Stillstand.
[Zwischenprüfung und Stabilisierung](../docs/PHASE-5A-STABILITY.md)

### Frosted Fusion

- Die Fixture protokolliert am breiten Albumdetail die logischen
  Allokationen von Dock, Cover, Titelzeile, Player und Titelzeile ohne
  Cover. Für den Vergleich dieselben Fenstermaße, Cover und denselben
  Renderer verwenden.
- Standard-Dock und Presets auf lesbare Beschriftungen prüfen. Lange
  Playlistnamen müssen ihre Wortgrenze behalten. Now Playing mit
  langem Titel bei voller Breite und am Bedienminimum prüfen. Favorit
  und Queue bleiben in der unteren Leiste erreichbar.
- Bei hellen, dunklen und gesättigten Motiven die Akzentfarbe wechseln.
  Verläufe im Hintergrund und Glasmaterial getrennt beurteilen. GTK-Backdrop,
  Scroll-Endpunkte, echten Fokuswechsel und Spectacle unter KWin
  separat prüfen.

- Das Frosted-Dock beginnt unter der globalen Leiste. Es enthält die
  Musikbereiche ohne App-Menü. Die native Dekorationsreihenfolge kann
  links oder rechts festgelegt sein. Ein zusätzlicher icon/menu-Slot
  darf im Frosted-Header kein zweites Anwendungssymbol anzeigen.
- In Preferences → General Shortcuts, About und Quit aufrufen.
  Beide Schließoptionen mit Neustart, Ctrl+Q und erneuter Anzeige über
  Desktop-Aktivierung oder MPRIS Raise prüfen. Die automatisierte
  Variante verwendet einen synthetischen Profileintrag und die echte
  Close-Request-Verbindung mit Exit-Ereignis.
- Die Albumspalte ist in Frosted ab 890 sp **Inhaltsbreite** gemappt.
  Darunter die vorhandenen Daten über More info aufrufen. Bei
  Größenwechsel bleiben Titelliste, Metadaten und Player im Baum.
- Die Fokuszustände getrennt prüfen. Der GTK-Test setzt das Backdrop-Flag
  und prüft Header, Player und Filterzustand. Auf KWin zusätzlich das
  aktive Fenster, tatsächlichen Fokusverlust und den Einfluss von
  Spectacle vergleichen. Die Rendererprüfung mit Software-GL, Vulkan
  und Cairo deckt die Anwendungskomposition ab.

- Die GTK-Prüfung misst die gemappte globale Leiste über beiden Spalten,
  die Suchbreite, lokale Überschriften und Werkzeuge in den Hauptansichten
  sowie die Rückkehr aus Suche und Details. Die dynamischen Pixelproben
  liegen nur unter tatsächlich überlagerten Flächen.
- Bei 640 × 500 das Dock bis Queue scrollen, Katalog und My Music
  umschalten und mit Esc zurückkehren. Bei langen Playlisttiteln die
  Breite des Inhalts über und unter 680 sp ändern. Titelumbruch,
  Erreichbarkeit von Shuffle Play und unveränderte Widget-Roots prüfen.
- Auf KDE zusätzlich Fensterziehen, native Fensteraktionen, Tastaturfokus,
  fraktionale Skalierung, Live-Wiedergabe und Now Playing mit F11/Esc prüfen.
  Die Software-Renderer der Cloud ersetzen keine NVIDIA-Messung.
- Die x86_64-Prüfung läuft auch ohne Bildexport. Eine eigene Zeile
  `[ui-capture]` in der letzten Commitnachricht des PR oder der manuelle
  Workflow mit `capture_visuals` aktiviert die aktuell ausgewählten
  synthetischen PNGs und den kurzen Clip aus der installierten Laufzeit. Die vier
  eigenen JPEG-Motive unter `gtk-module/qa/fusion` sind nur im Testprogramm
  enthalten. Die Pixelvergleiche verwenden weiterhin das Streifenmuster.
  [Frosted Fusion](../docs/PHASE-5A.md#frosted-fusion)

### Immersive Stage und Preferences

- Discover scrollen und Lage von Genre-Selektor und Titel vergleichen.
  Die Abschnitte folgen der Scrollposition.
- Alle sechs Preferences-Kategorien öffnen. Nach einem Profilupgrade
  Werte und Verfügbarkeit von Appearance, Layout, Playback, Storage
  und Graphics prüfen.
- Player ohne Fokus beobachten, mit Tastatur und Maus aktivieren, Regler
  und Ausgabemenü bedienen. Bei Idle muss der Rahmen verschwinden.
  GTK darf den Mausfokus behalten. Nur sichtbarer Tastaturfokus hält
  den Player aktiv. Transport und Zeitleiste bleiben sichtbar und
  behalten ihre Allokation bei Fokus- und Queue-Wechsel.
- Queue per Hover und per Schaltfläche öffnen. Ein- und Ausblendfrist,
  Pin, Escape und Tastaturfokus mit den verbundenen GTK-Ereignissen
  prüfen. Escape darf die Queue bei gehaltenem Hover nicht erneut
  öffnen. In beiden Queue-Zuständen kurze und lange Titel vergleichen.
  Cover und Metadaten behalten ihre Ankerpunkte. Mit Queue bleiben
  sie vollständig außerhalb der Listenspalte. Bei 640 × 500 müssen
  Liste und Transport erreichbar bleiben. Glass Off, Renderer-Fallback
  und reduzierte Systembewegung gesondert prüfen.
- Die GTK-Fixture kann aus der installierten x86_64-Testlaufzeit
  synthetische Aufnahmen der jeweiligen Änderung erzeugen.
  Der Layouttest misst die Covermitte
  relativ zur Bühne, vergleicht Ankerpunkte, prüft die breite Queue
  und behält denselben Widget-Root über die Größenstufen.
  Die Pixelprobe vergleicht den lokalen Header auch bei Backdrop.
  Reale Scroll- und GPU-Leistung sowie Touch, Fokuswechsel und
  Spectacle unter KWin bleiben Teil der praktischen Abnahme.

### Abschließende UI/UX-Verfeinerung

- Now Playing mit 640 × 500, 1120 × 710 und 1920 × 1080 logischen Pixeln
  öffnen. Bei offenem und geschlossenem Panel die Grenzwerte überschreiten.
  Überlagerung, vertikale Lage und Positionsänderung der Bühne prüfen.
  Glaseffekt, Idle-Rahmen und Folgeverhalten bei reduzierter Bewegung
  prüfen.
- Per Hover, Tastatur und Pin öffnen und schließen. Spielen, Auswahl,
  Fokus und Hover getrennt beobachten. Beim Titelwechsel Queue-Markierung,
  Titel und Zeitleiste zusammen prüfen. Ein langsamer Qobuz-Start wird
  zusätzlich praktisch geprüft.
- F11, Esc, Zurück und Logout aus dem echten Vollbild prüfen. Die Fixture
  wartet auf den vom Fenstersystem gemeldeten Zustand. Unter KWin bleiben
  die tatsächlich gezeigten Zwischenframes und die Rückkehr zur vorherigen
  Fensterposition manuell zu prüfen.
- Die Discover-Pfeile müssen bei Überlauf reagieren und am jeweiligen
  Rand deaktiviert sein. Fehlende Künstlerporträts verwenden lokale
  Initialen. Alle sechs Einstellungen am Bedienminimum öffnen.
- Der x86_64-Bildexport verwendet wenige Szenarien aus der
  installierten Testlaufzeit und bei Bedarf einen kurzen Queue-Clip
  mit synthetischen Inhalten. Rendererprüfungen und KDE-Endabnahme
  bleiben separate Prüfschritte.

### Abschließende Detailkorrekturen

- Die GTK-Fixture misst Cover und Text zusätzlich bei 1536 × 864
  angeforderter Fenstergröße. Diese logische Größe entspricht einem
  1080p-Ausgabebereich bei 125 Prozent. Sie prüft Coverposition und
  Covergröße in Frames beim Öffnen und Schließen. Randdekorationen können
  die tatsächliche GTK-Innenfläche um einige Pixel verringern.
- Jetzt auch in der regulären Queue das Wiedergabesymbol und die getrennte
  Auswahl prüfen. Am Randpfeil von Now Playing muss der Tooltip beim
  Öffnen zu „Close playback queue“ wechseln. Hover, Pin und Esc prüfen.
- Rote, helle und kontrastreiche Cover mit Glass On beobachten. Das Motiv
  soll erkennbar bleiben und ohne sichtbaren Kreis in den Fenstergrund
  übergehen. Glass Off und Verlassen der Ansicht geben die abgeleitete
  Textur frei. Progress-Updates wiederholen die Ableitung nicht.
- In Discover vom Anfang bis zum Ende und zurück blättern. Prüfen, ob
  bei Zwischenschritten die erste Karte vollständig sichtbar bleibt.
  Am Listenende und bei manuellem Scrollen ist ein Teilanschnitt möglich.
  Im Normalmodus, mit Reduced Motion und mit deaktivierter
  Systemanimation prüfen. Das optionale CI-Artefakt enthält zwei
  Bühnenbilder, einen Discover-Ausschnitt und einen kurzen Queue-Clip.
- Unter KWin die tatsächliche fraktionale Skalierung, Hardwarelast und
  den kurzzeitig schwarzen Desktopbereich nach dem Vollbildwechsel
  prüfen. Die Beobachtung ist bisher keiner Anwendungskomponente
  eindeutig zugeordnet.

### Hintergrund- und Bedienungsfeinschliff

- Mit kräftigem Cover und davon abweichender manueller Akzentfarbe
  den Verlauf in Discover, Bibliothek, Künstlerdetails und Now
  Playing vergleichen. Bei AMOLED bleibt der Verlauf dunkler.
  Glass Off deaktiviert die Farbkomposition. Die vier PNG-Aufnahmen
  stammen aus der GTK-Fixture in der installierten Testlaufzeit.
- In Discover die Pfeile am Kategorietitel und den Playlistfilter
  am rechten Rand prüfen. Bei schmalem Fenster zurück und weiter
  blättern und den Fokus mit Tab verfolgen.
- Den Zeiger fest auf einer horizontalen Zeile lassen und vertikal
  weiterdrehen, bis sich die Scrollleiste unter den Zeiger bewegt.
  Die Vertikalposition muss weiterlaufen und die Horizontalposition
  unverändert bleiben. Danach Umschalt+Mausrad und eine horizontale
  Touchpad-Geste testen. Die GTK-Fixture prüft die Weiterleitung,
  optional auch mit echten X11-Mausradereignissen aus
  `qa/fusion/discover-wheel.c`. Den Helfer nur im isolierten Xvfb
  mit `cc discover-wheel.c -lX11 -lXtst -o discover-wheel` bauen.
  `QOBINE_X11_DISCOVER_WHEEL` verweist auf den ausführbaren Helfer.
- Bei Künstlern mit höchstens zehn Top Tracks fehlt „Show more“.
  Weitere Titel erscheinen in Zehnerschritten in der erhaltenen
  Qobuz-Reihenfolge. Einen erweiterten Titel starten, in die Queue
  übernehmen und mit „Show less“ zur Kurzliste zurückkehren.

### Farbgestaltung und Audioqualität

- Unter Appearance die Hintergrundrotation zunächst ausgeschaltet
  prüfen. Aktivieren, Startwinkel ändern und den Regler auf 1 und
  15 Minuten stellen. Beim Wechsel soll der aktuelle Winkel erhalten
  bleiben. Bei 359° den Übergang zu 0° beobachten. Gespeicherte
  2, 5 und 10 Minuten müssen nach einem Update erhalten bleiben.
  In Bibliothek und Now Playing sollen nur die Farbbereiche
  rotieren. Die Vorschau auch mit AMOLED und zwei stark
  unterschiedlichen Akzent- und Coverfarben vergleichen.
- Fenster minimieren, ausblenden und wieder öffnen. Die Rotation
  soll pausieren und an derselben Stelle weiterlaufen. GTK Reduced
  Motion, Animation strength Reduced/Off und Glass Off prüfen.
  Rotationswunsch und Geschwindigkeit nach einem Neustart kontrollieren.
- Den Standard-Player bei 640 × 500 und ab 1360 logischen Pixeln
  vergleichen. Der Lautstärkeregler soll schmal bleiben oder auf
  rund 132 Pixel wachsen. Transport, Zeitleiste, Compact und Now
  Playing auf unveränderte Bedienbarkeit prüfen.
- Den Winkel zwischen 0°, 90°, 180° und 360° wechseln, zurücksetzen
  und nach Neustart wieder prüfen. Kräftige Cover- und Akzentfarben
  getrennt ändern. Light, Dark, AMOLED, Glasabschaltung, Vollbild
  und 640 × 500 prüfen. Vorher und nachher dieselbe verlustfreie
  Fixture und dieselben Farbwerte vergleichen. Referenz ist das
  Bildartefakt von `45d2fcc`.
- Die Qualitätsauswahl in regulärer und kompakter Leiste sowie in
  Now Playing öffnen. Min, Mid und Max wählen. In **Playback →
  Advanced audio** 96 kHz setzen und die Kennzeichnung des
  individuellen Grenzwerts im Player prüfen. Die Auswahl muss
  mit Preferences synchron
  bleiben und nach Neustart erhalten sein. Das Hauptlabel muss den
  bestätigten Grenzwert anzeigen. Die Katalogangaben stehen im
  Popup. Bei laufendem Audio
  prüfen, dass ein Grenzwertwechsel die Position und den aktuellen
  Stream erhält. Den nächsten neu angeforderten Titel sowie einen
  nahe am Titelende bereits vorgepufferten Titel prüfen.
- Beim selben Titel unterschiedliche Qualitätsgrenzen anfordern.
  Cache-Dateien müssen auch bei derselben gemeldeten Samplerate
  der passenden Anforderung zugeordnet bleiben. Die Kennzeichnung
  des Quellenformats darf nur gemeldete Felder zeigen. Das
  Ausgabegerät und ein fremder Connect-Renderer liefern hierzu
  keine verlässlichen Daten im GTK-Modell.
- Die [Qobuz-Praxisprüfung](../docs/PHASE-5A.md#qobuz-praxisprüfung)
  für beide Streamingverfahren durchführen. Connect-Renderer und
  die Farbdarstellung auf KDE/Wayland und Zielhardware separat
  praktisch prüfen. Die automatisierten Tests verwenden synthetische
  Metadaten und isolierte Profile.

### Speicher und Ressourcen

Für **Preferences → Appearance → Graphics** Automatic, OpenGL und Vulkan
jeweils nach vollständigem Beenden und erneutem Start prüfen. Die gespeicherte
Wahl und der Renderer des aktuellen Fensters dürfen sich vor dem Neustart
unterscheiden. Eine externe `GSK_RENDERER`-Vorgabe hat Vorrang. Der installierte
x86_64-Build prüft die CLI-Wiederherstellung mit isolierter Konfiguration.
[Wiederherstellung und Messanleitung](../docs/PHASE-5A-RENDERER-LISTS-CACHE.md)

Der Display-Test lädt 1.200 Favoriten, prüft die begrenzte Widgetzahl, springt
mit Fokus und Auswahl zum letzten gefilterten Eintrag und vergleicht die
Kontextaktion sowie den Wiedergabeindex mit den tatsächlichen Modell-IDs.
Nach Entfernen des Filters muss die Reihenfolge nach Hinzufügedatum vollständig
wiederhergestellt sein. Beim manuellen Test schnell scrollen, Titelmenüs nach
Wiederverwendung öffnen und den ausgewählten Titel per Tastatur aktivieren.
AT-SPI bleibt aktiv. Screenreader-Sprachausgabe auf der Zielplattform separat
prüfen.

Der GTK-Test öffnet ein Titelmenü bei Bedarf, prüft das Playlistziel
und kontrolliert die Freigabe nach dem Schließen. Eine ausgeblendete,
geleerte Queue gibt ihre Titelzeilen sofort frei. Der Bildtest prüft
auflösungsabhängige Dekodierung, Seitenverhältnis und unveränderte
Auflösung für Detail- und Playercover. Der opt-in Speichertest erfasst
den GTK-Prozess über `smaps_rollup` mit einem isolierten synthetischen
Profil. [Messanleitung und Ergebnisse](../docs/PHASE-5A-MEMORY.md)

Die GTK-Suite prüft zusätzlich die Freigabe von NavigationView,
Playlistzeilen und Queue-Zeilen sowie den Abbruch eines länger laufenden
Detail-Ladetasks. Die opt-in Navigationsmessung wiederholt eine Route mit
60 unterschiedlichen Album-, Künstler- und Playlistdetails und zählt
über schwache Referenzen die verbliebenen Objekte. [Navigationsmessung](../docs/PHASE-5A-NAVIGATION-MEMORY.md)

Der x86_64-Workflow führt den GTK-Test im installierten Laufzeitprofil
aus. Für visuelle Prüfungen lässt sich beim manuellen Start zusätzlich
`capture_visuals` aktivieren.

## Phase 4B · Discover und Personalisierung

- Unter Home, Qobuz Selection und For You per Tastatur wechseln. Bei
  640 × 500, 1280 × 720, 1536 × 864 und 1920 × 1080 die Ansichts- und Filterwahl,
  horizontale Pfeile und Erreichbarkeit aller Kategorien prüfen.
  In Classic, Original und Frosted Fusion prüfen. Detailseite öffnen
  und zurückkehren. Bereich, Scrollposition und Fokus beobachten.
- In Frosted bei hellem und dunklem Material die aktive Akzentlinie,
  Tastaturfokus und fest erreichbare Tabs prüfen. Auf Home prüfen,
  ob der Hoverzustand der horizontalen Playlistkarten mit
  eingeblendeter Scrollleiste vollständig sichtbar ist. Runde
  Künstlerbilder sowohl mit Bild als auch mit Initialen prüfen.
- Mit leerer und großer Bibliothek eigene Playlists von abonnierten
  unterscheiden. Einen Favoriten und eine eigene Playlist ändern.
  Home und For You sollen dieselbe aktualisierte Übersicht verwenden.
- „Preferred genres“ im Kopf von For You ohne Vorauswahl öffnen.
  Zwei Genres speichern,
  Anwendung neu starten, eines öffnen und die redaktionelle Reihe
  prüfen. In einem anderen Konto dürfen die zuvor gewählten Genres
  nicht erscheinen. Auswahl mit **Clear selection** und **Save**
  zurücksetzen. Bei gesperrtem Speicher muss die Änderung sichtbar
  fehlschlagen. Auf Qobuz wird nur der ausdrücklich geöffnete
  Genrefilter angewendet.
- For You mit leeren Antworten und einzelnen fehlgeschlagenen Quellen
  testen. Leere Empfehlungsreihen verschwinden. Ohne Empfehlungen ist
  der gemeinsame Leerhinweis sichtbar, solange kein Lade- oder
  Fehlerstatus angezeigt wird. Bei einem Fehler bleibt Retry erreichbar.
- Netzwerkfehler getrennt für Index, Genre-Taxonomie, Playlists und
  objektbezogene Vorschläge prüfen. Mit schnell wechselnden Filtern
  und Logout während eines Abrufs auf veraltete Inhalte achten.
  Bei wiederholten Besuchen des gleichen Bereichs Zahl der Anfragen
  sowie Speicher nach Ruhephase beobachten.
- Die GTK-Fixture prüft verspätete und doppelte Aufgaben mit
  synthetischen Ergebnissen. Der CI-Bildexport verwendet
  `phase4b-home`, `phase4b-qobuz-selection`, `phase4b-for-you` und
  `playlist-create`.
  Live-Qobuz, KDE/KWin und reale Speichermessungen bleiben Gegenstand
  der praktischen Prüfung.

### Playlist- und Now-Playing-Korrekturen

- Im Playlist-Kopf in Classic, Original und Frosted das beinahe
  quadratische Plus mit Maus und Tastatur prüfen. Tooltip und
  zugänglicher Name lauten „Create playlist“. Mit 640 × 500 und
  normaler Fenstergröße testen.
- In Now Playing und in der regulären Queue weit nach unten scrollen,
  einen sichtbaren Titel starten und den automatischen Wechsel abwarten.
  Scrollposition, Fokus und Auswahl bleiben erhalten. Die
  Wiedergabemarkierung folgt dem neuen Titel. Anschließend die Queue
  durch eine andere Liste ersetzen.
- Frosted mit einem langen Titel bei 640 × 500, 1120 × 710,
  1536 × 864 und 1920 × 1080 testen. Die Queue öffnen und schließen.
  Prüfen, dass der Zeilenumbruch während des Slides stabil bleibt
  und die Metadaten das Panel freihalten. Stern und Randpfeil vor
  hellen und dunklen Covern prüfen.
- Der frühere Bildexport dokumentiert die Queue-Korrekturen mit drei
  PNGs und einem GIF. Der aktuelle Bildexport deckt Discover und das
  Playlist-Plus ab. Die praktische Abnahme umfasst beide Bereiche.

## Frosted Fusion · Designkonsolidierung

- Discover und Bibliothek bei 640 × 500, 800 × 600, 1024 × 768,
  1280 × 720, 1536 × 864 und 1920 × 1080 logischen Pixeln prüfen.
  Tabs behalten ihre Lage beim Wechsel zwischen Home, Selection und
  For You. Bei schmaler Inhaltsfläche stehen Titel und Aktionen über
  den Tabs. Native Fenstersteuerung und explizite Navigationsgröße
  bleiben bedienbar.
- Beim Scrollen unter dem Bibliothekskopf farbige Motive und dessen
  Materialkante beobachten. Bei aktivem Backdrop-Renderer bleiben
  die Tasten scharf. Bei Cairo und Glass Off auf Kontrast und freie
  Endpunkte achten. Vertikales Mausrad, Umschalt+Mausrad,
  horizontale Touchpad-Geste und Pfeile an den Reihen prüfen.
- Im Albumfilter alle vier Modi, Unicode-Schreibweisen, einen
  Track-Treffer und teilweise verfügbare Albumdaten prüfen. Nach dem
  Öffnen des Albums den Treffer und die Rücknavigation kontrollieren.
  Mit schneller Eingabe und Kontowechsel prüfen, dass späte
  Ergebnisse verworfen werden und der Filter im Cache bleibt.
- Die UI-Fixture erzeugt GTK-Aufnahmen aus der installierten
  x86_64-Testlaufzeit. Visuelle Abweichungen und Plattformgrenzen
  sind im [Konsolidierungsbericht](../docs/FROSTED-FUSION-CONSOLIDATION.md)
  dokumentiert.

## Eigenständiges Profil Frosted Fusion

- Profile Classic, Original, Frosted und Frosted Fusion wechseln und
  erneut öffnen. Die gespeicherten IDs `frosted` und `frosted-fusion`
  müssen getrennt gelesen werden. Gespeicherte Einzeloptionen bleiben
  bei der Wiederauswahl wirksam.
- In Discover bei 640 × 500 und bis 2560 × 1440 logischen Pixeln die
  sichtbaren Album- und Bannerkarten zählen. Die erste Karte liegt am
  Anfang der Reihe, alle sichtbaren Karten der Ausgangsposition sind
  vollständig und horizontale Aktionen navigieren zu weiteren Titeln.
  Temporäres Kompaktdock, Kontextfilter und fokussierbare
  Kontoaktion sind auch beim Resize erreichbar.
- Die Vergleichsfixture verwendet für beide Profile dieselben
  synthetischen Inhalte und misst Scrollintervalle, CPU-Ticks und PSS.
  Software-Rendering und reale Hardwaremessungen werden getrennt
  ausgewertet. Details und visuelle Ergebnisse stehen im
  [Fusion-Bericht](../docs/FROSTED-FUSION.md).

### Fusion 1.1 · Kopfbereich und Player

- Mit denselben Daten zwischen Frosted und Fusion wechseln. Vor dem
  Wechsel den aktiven Discover-Tab, den Filter, die vertikale
  Scrollposition und den laufenden Titel prüfen. Die horizontalen
  Kartenreihen behalten ihre vorhandenen GTK-Anpassungen.
- Discover von 640 × 500 bis 1920 × 1080 prüfen. Auf Desktopbreite
  stehen Titel, Tabs und Genre in einer Zeile. Bei geringer Breite
  dürfen die Tabs in eine zweite Zeile wechseln. Bei New releases und
  Playlists stehen die Pfeile direkt neben der Überschrift.
- Bei 640 × 500 zwischen Standard- und Kompaktplayer wechseln und
  Suchfeld, Fenstersteuerung, Queue, Lautstärke und Qualitätsmenü
  bedienen. Beim schmalen Standardplayer und beim Kompaktplayer
  öffnet der Lautstärkeknopf den Regler. Auf Desktopbreite bleiben
  Transport und Zeitleiste unabhängig von der Länge der Metadaten
  in der mittleren Spalte.
- Im Scrollanfang, in der Mitte und am Ende auf Kopf, Karten und
  Player achten. Mit Glass Off muss der Kopf Platz im Layout
  reservieren. Testweise Reduced Motion und den deckenden Fallback
  wählen. Resizes dürfen Routen und Player-Steuerelemente nicht
  neu einhängen.
- Für KDE/KWin denselben Vergleich mit Hardwarebeschleunigung,
  inaktivem Fenster und fraktionaler Skalierung ausführen.
  [Fusion-1.1-Bericht](../docs/FROSTED-FUSION-1.1.md)

### Frosted Fusion · vollständige Präsentation

- Bei 640 × 500 sowie bei 900, 1024, 1280, 1536 und 1920 logischen Pixeln
  Breite Kartenränder, Standardlautstärke, den Lautstärkeknopf des
  Kompaktplayers sowie sichtbare Filter und Fokusränder prüfen.
- Beide Suchbereiche öffnen. Durch Ergebnisse scrollen und die
  sichtbaren Kategorien mit Tastatur und Maus wechseln. Suchkopf und
  Bibliothekskopf mit Glass Off und dem deckenden Fallback vergleichen.
- Auf der Bühne helle, dunkle, einfarbige und kontrastreiche Cover
  testen. Die Alpha-Probe misst die Überblendung an mehreren Höhen.
  Fortschrittsupdates und Farbrotation dürfen die Covertextur weder
  neu erzeugen noch mitdrehen. Beim Verlassen wird sie freigegeben.
- Die Bühne in kleinem Fenster und Vollbild bedienen. Auf Desktopbreite
  die Coverposition beim Öffnen der Queue vergleichen. Hover, Anheften,
  Esc, Zeitleiste, Popover und Tastaturfokus prüfen. Die gesetzte
  Scrollposition der Queue bei Titelwechseln beobachten.
- Die installierte Testlaufzeit mit denselben synthetischen Inhalten
  wie Frosted, Fusion 1.1 und dem HTML-Prototyp vergleichen.
  [Abschlussbericht](../docs/FROSTED-FUSION-COMPLETION.md)

### Frosted Fusion · angehefteter Detailkopf

- Album, Künstler und Playlist im großen Kopf öffnen. Am Übergang vor und
  zurück scrollen. Nur eine Darstellung und ihre Fokusziele sollen sichtbar
  sein. Den letzten Titel vollständig über den Player scrollen.
- Weiter unten eine weitere Seite öffnen und zurückkehren. Scrollposition
  und kompakter Kopf sollen erhalten bleiben. Play, Favorit und Menü mit
  der Tastatur erreichen. Bei Playlist die lokale Suche fokussieren und
  beim Scrollen Text, Filterwirkung und Tastaturfokus prüfen.
- Die Prüfung bei 1536 × 864 und 640 × 500 logischen Pixeln mit unabhängig
  gewählter Navigation und Playergröße durchführen. Lange Namen, fehlende
  Bilder, Glass Off und reduzierte Bewegung berücksichtigen.
