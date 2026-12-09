# Phase 4A.5 · Bedienung und persönliche Darstellungsgrößen

Beim praktischen Ausprobieren unter CachyOS mit KDE Plasma und Wayland
funktionierte Search My Music grundsätzlich. Die vollständige
Einzeltestmatrix von 4A.4 bleibt offen. [Phase 4A.4](PHASE-4A4.md)

## Bedienung im ersten Teststand

Die feste Seitenleiste gruppiert Discover unter Browse und Alben, Künstler,
Playlists sowie Titel unter My Music. Die Warteschlange bleibt direkt
erreichbar. Der Hauptkopf bietet kurze Wege zum Qobuz-Konto und zu
Preferences. Die Ansichten haben einen gemeinsamen Suchknopf. Innerhalb
der Suche wechselt die sichtbare Bereichsauswahl zwischen Qobuz catalog
und My Music. Der Suchtext wird übernommen, bereits verfügbare Ergebnisse
und der Bibliotheksindex bleiben je Bereich getrennt. Zurück aus einem
Trefferdetail stellt die Suche wieder her. Schließen führt zur
ursprünglichen Ansicht. Filter bleiben an die jeweilige Bibliotheksansicht
oder Playlist gebunden. Ihre Beschriftung nennt den gefilterten Inhalt.
Die gewählte Sortierung steht direkt auf dem Auswahlknopf.

Preferences teilt die vorhandenen Optionen auf **Appearance**,
**Playback** und **Storage** auf. Die Tastenkürzelübersicht im App-Menü
liest ihre Belegungen aus den GTK-Aktionen.

| Tastenkürzel | Aktion |
| --- | --- |
| Strg+K | Qobuz-Katalogsuche |
| Strg+Umschalt+F | My Music |
| Strg+F | Aktuelle Bibliotheksansicht oder Playlist filtern |
| Strg+, | Preferences |
| Strg+Umschalt+A | Qobuz Account |
| Strg+? | Tastenkürzel |
| F11 / Esc | Now Playing ein- oder ausblenden / verfügbare Suche oder Now Playing schließen |
| Strg+Q | Beenden |

**Appearance** bietet Automatic, Small, Medium und Large jeweils für
Albumkacheln, Titelzeilen und Titelcover. Explizite Werte gelten in
Original und Classic. Albumcover erhalten mindestens 112, 156 oder
224 logische Pixel, Titelcover 24, 40 oder 64. Titelzeilen wählen ein
Mindestmaß von 36, 56 oder 84 logischen Pixeln plus Innenabstand und
wachsen bei größerem Cover oder mehreren Textzeilen. Automatic verwendet
das Profil- und Größenverhalten der gemeinsamen Oberfläche. Ungültige
Werte entsprechen Automatic. Die Werte werden in der vorhandenen
`appearance.ini` des geschützten Profils gespeichert.
[Designvertrag](DESIGN-INTERFACE.md)

## Wiedergabe

Die Längen von Titel, Interpret, Album und Uhrzeit flossen vorher in die
natürliche Breite der Playergruppen ein. Jetzt hat der Metadatenbereich
eine von seinem Text unabhängige horizontale Anforderung. Die Zeiten
haben feste Spalten. Vollständige Texte sind per Tooltip zugänglich.
Die GTK-Container brechen die bestehenden Gruppen bei knapper Breite um.
Standard zeigt einen horizontalen Regler direkt bei den Ausgabeaktionen,
Compact nutzt den Lautsprecherknopf und Now Playing einen größeren
Regler. Alle drei Regler verwenden eine GTK-Adjustment und denselben
Player- und MPRIS-Lautstärkezustand. Regelung und Speicherung laufen
weiter über die bestehende App-Lautstärke. Die angezeigte Audioqualität
bleibt ein Qobuz-Katalogwert.

- **Shuffle remaining tracks** mischt wie bisher die Titel nach dem
  aktuellen Eintrag.
- **Reshuffle entire queue** startet einen neuen Durchlauf mit dem
  aktuellen Queue-Eintrag an erster Stelle. Der laufende Stream und
  seine aktuelle Position bleiben bestehen. Alle übrigen Einträge,
  einschließlich gespielter Titel und Duplikate, werden neu gemischt.
  Die kanonische Reihenfolge bleibt für Shuffle aus gespeichert. Bei
  deaktiviertem Shuffle kehrt der aktuelle Eintrag an seine Position in
  dieser Reihenfolge zurück.
- **Playlist Shuffle Play** lädt weiterhin die vollständige Playlist und
  startet ihre zufällige Wiedergabe. Die gespeicherte Playlist bleibt
  erhalten.

Die normale Vor-/Zurück-Regel und Repeat-Modi gelten für den neuen
Durchlauf. Repeat One wiederholt nur beim automatischen Wechsel.
Repeat All springt vom Ende zum Anfang und umgekehrt. Bei einem regulären
Neustart bleiben die Queue, der gewählte Eintrag und die Modi erhalten.
Die laufende Audiozeit wird wie bisher nicht über den Prozessneustart
gespeichert. Abmelden entfernt den aktiven Queue-Zustand. Für vorbereitete
Folge-Audioausgabe verwendet Reshuffle den bestehenden Mechanismus:
vorbereiteten Folgetitel verwerfen oder einen bereits begonnenen Übergang
abschließen. Der neue Befehl ist lokal. Qobuz-Connect-Queues und die
Steuerung eines entfernten Disconnect-Geräts unterstützen ihn nicht.
MPRIS zeigt den bestätigten Shuffle-/Repeat-Zustand über Standardfelder.

## Prüfung

Automatisierte Prüfungen verwenden synthetische Daten. GTK-Tests decken
Original und Classic, beide Navigationen, beide Playergrößen, Fenster-
und Profilwechsel, Now Playing, aktive Filter und Sortierung sowie
Größenwerte ab. Der Warteschlangentest prüft 10.000 Einträge, Duplikate,
REST/SSE-Abgrenzung des Befehls, den aktiven Eintrag und Repeat. Der
SQLite-/Player-Test simuliert eine laufende Wiedergabe, prüft die
unveränderte Position während Reshuffle und kontrolliert die Abmeldung.
Die Katalogsuche und der nach Konto getrennte My-Music-Index behalten
ihre eigenen Ergebnis- und Ladezustände.
[CI und Testpakete](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

Linux-Workspace-Tests, 12 Qobuz-Unit-Tests, Formatprüfung und
reguläres Clippy für GTK und den Workspace bestanden. Je 24 GTK-Tests
unter X11/Xvfb und headless Weston mit aktivem AT-SPI bestanden.
Zwischen 375 und 970 logischen Pixeln blieben die gemessenen
X-Positionen der drei Transporttasten sowie Position und Breite der
Zeitleiste bei den getesteten Metadatenwechseln für beide Profile und
Playergrößen gleich. Die Resize-Tests zählten null Root-Wechsel.
Das Library-Fixture mit 35.000 Titeln benötigte rund 211–293 ms Aufbauzeit
und insgesamt rund 4–7 ms für drei Suchen. Die Messwerte stammen aus der
Testumgebung und umfassen keinen Netzabruf.

### Praktische Abnahme auf KDE Plasma und Wayland

1. Im bestehenden geschützten Profil aktualisieren. Anmeldung, Bibliothek
   und gespeicherte Einstellungen prüfen. In Original und Classic alle
   drei Größen unabhängig ändern und nach einem Neustart kontrollieren.
2. In Standard- und Kompaktnavigation den Suchknopf, Strg+K, Strg+Umschalt+F
   und Strg+F verwenden. Mit derselben Anfrage den Bereich wechseln,
   ein Detail öffnen und zurückkehren. Bei unterbrochenem Netz den
   Bibliotheksstatus prüfen. Konto, Preferences, Sortierung und
   Tastenkürzel mit der Tastatur öffnen.
3. Bei schmalem und breitem Fenster sehr kurze und lange Titel wechseln.
   Die Transportknöpfe und die Zeitleiste sollen am selben Ort bleiben.
   Fenster während der Wiedergabe und bei geöffneten Menüs mehrfach
   verkleinern. Lautstärke auf Standard, Compact und in Now Playing
   prüfen. Mit F11 öffnen und mit Esc zur vorherigen Ansicht zurückkehren.
4. Eine Queue mit Duplikaten bis zu einem späteren Eintrag abspielen.
   Verbleibende Titel mischen, dann die ganze Queue neu mischen.
   Titel und Audiozeit müssen während des Neumischens erhalten bleiben.
   Gespielte Einträge müssen wieder folgen können. Shuffle aus, Repeat,
   Wiederanlauf und Abmelden prüfen.

Praktische Wiedergabe mit echter Qobuz-Anmeldung, maßstabsabhängige
KWin-Darstellung, gleichzeitige externe Bibliotheksänderungen sowie
Qobuz Connect und Disconnect auf realen Geräten bleiben offen.
Stummschaltung mit Wiederherstellung ist zurückgestellt, weil der
gemeinsame Playerzustand derzeit nur einen Lautstärkewert führt.
Die normale Queue verwendet weiterhin eine ListBox. Der Test mit
10.000 Einträgen misst das Modell. Die Anzeigeleistung einer Queue
dieser Größe auf realer Hardware bleibt offen. Raster-/Listenwechsel,
Anheften und zusätzliche Seitenleisten sind mögliche spätere Aufgaben.

## Nachbesserung der sichtbaren Benutzeroberfläche

Der Nutzer beobachtete auf CachyOS mit KDE Plasma und Wayland bei
`219d27f` weiterhin eine reine Suchlupe, Dropdowns für Suchbereich und
Kategorien, einen Filterknopf in der globalen Suche und lokale Filter
hinter Schaltflächen. Queue stand zuerst. Die Gruppenüberschriften
fehlten, und Favorite Tracks wiederholte den Seitentitel. Eine
vollständige Deinstallation einschließlich Profildaten und anschließende
Neuinstallation ließ diese Befunde bestehen. Baseline-Aufnahmen des
gerenderten GTK-Fensters bestätigten den Befund unabhängig vom Profil.

GTK verwaltet die Zuordnung und Einhängung von ListBox-Headern über
`set_header_func`. Der vorige Code setzte Header direkt nach dem Anfügen
der Zeilen. Der GTK-Aktualisierungspfad ohne Header-Funktion entfernt sie
wieder. Mit einer Header-Funktion werden Browse, My Music und die
Trennung vor Queue beim Layout korrekt zugeordnet. Die kompakte
Darstellung blendet die Überschriften zugunsten von Trennlinien aus.
Die feste Seitenleiste bleibt in derselben Hierarchie. [GTK-API](https://docs.gtk.org/gtk4/method.ListBox.set_header_func.html) · [GTK 4.22.4 im Quellcode](https://github.com/GNOME/gtk/blob/4.22.4/gtk/gtklistbox.c#L2328)

### Referenzvergleich

Die öffentliche Recherche wurde am 3. Dezember 2026 nach Freigabe der
Anbieterdomains wiederholt. Produktseiten, Dokumentation und öffentlich
ausgeliefertes Webplayer-HTML wurden ohne Anmeldung ausgewertet. Das
interaktive Browser-Rendering war in der Testumgebung nicht verfügbar.
Die Aussagen zur Positionierung in Apple Music beziehen sich auf die
offizielle Bedienungsanleitung. Die aktuelle Oberfläche eines
angemeldeten Kontos sowie Responsive-Zustände der Referenzdienste wurden
nicht praktisch geprüft.

| Referenz | Beobachtung und Auswirkung |
| --- | --- |
| Spotify | Der öffentliche Webplayer weist Suche und „Your Library“ separat aus und enthält mehrere Empfehlungsregale. Die Dokumentation zeigt Bibliotheksfilter am oberen Rand, Playlistfilter und Sortierung über Spaltenköpfe. Qobine Plasma hält Filter an der Ansicht und die aktive Sortierung sichtbar. Die Startseite übernimmt keine weiteren Empfehlungsregale. [Webplayer](https://open.spotify.com/) · [Bibliothek](https://support.spotify.com/us/article/your-library/) · [Sortierung und Filter](https://support.spotify.com/us/article/sort-and-filter/) |
| TIDAL | Die Desktop-Hilfe beschreibt einen Lupeneinstieg, „My Collection“ für Favoriten und seltenere Freigabeaktionen im Titelmenü. Die Suchanleitung stammt von 2019. Der aktuelle interaktive Player war nicht verifizierbar. In Qobine Plasma ist das Textfeld direkt sichtbar, während seltenere Titelaktionen im Kontextmenü bleiben. [Desktop-Suche](https://support.tidal.com/hc/en-us/articles/201314931-Search-and-Share-on-Desktop) · [Favoriten](https://support.tidal.com/hc/en-us/articles/115005840629-Favorite-Tracks-Albums-Artists-and-Playlists-Using-the-Desktop-App) |
| Deezer | Die Produktseite und die Hilfe lieferten nach erneuter Prüfung weiterhin HTTP 403 beim Verbindungsaufbau. Damit konnten Suchfeld, Bibliotheksnavigation, Filter und responsive Darstellung nicht zuverlässig verglichen werden. Eine spätere Sichtprüfung benötigt funktionierenden Zugriff auf diese Hosts. [Produktseite](https://www.deezer.com/en/) · [Hilfe](https://support.deezer.com/hc/en-gb) |
| Apple Music | Mac- und Web-Handbuch beschreiben eine Suche mit expliziter Wahl zwischen Katalog und persönlicher Bibliothek. Für die Webfassung dokumentiert Apple ein Suchfeld oben in der Mitte. Qobine Plasma verwendet dieselbe klare Bereichswahl und behält die Anfrage beim Wechsel im Arbeitsspeicher. Verlauf, Store und zusätzliche Inhaltsbereiche entfallen. [Mac-Handbuch](https://support.apple.com/guide/music/search-for-music-mus896f20db7/mac) · [Web-Handbuch](https://support.apple.com/guide/music-web/search-for-music-apdmca22e054/web) · [Öffentliche Webansicht](https://music.apple.com/us/new) |
| Qobuz | Die öffentliche Playlistseite stellt Titel, Anzahl, Dauer und Startaktion vor die Titelliste. Die Startseite trennt kuratierte Inhalte und Playlists. Die Webplayer-Startseite lieferte eine App-Hülle, daher ist die Suche dort kein visueller Beleg. Für Plasma bleiben Metadaten und Hauptaktionen im Detailkopf über der Liste. [Öffentliche Playlist](https://www.qobuz.com/be-fr/playlists/hi-res-masters-electronic-essentials/5742828) · [Discover](https://www.qobuz.com/be-fr/discover) · [Webplayer](https://play.qobuz.com/) |

KDE empfiehlt Gruppen über Nähe und dezente Trennung, kontextbezogene
Werkzeugleisten und erkennbare Fokuszustände. Plasma übernimmt diese
Prinzipien. Die Seitenleiste bleibt entsprechend dem KWin-Befund
dauerhaft eingehängt. GtkSearchEntry stellt die Textlöschung bereit.
Libadwaitas WrapBox bricht die vorhandenen Bedienelemente bei geringer
Breite um. [KDE zu Layout und Navigation](https://develop.kde.org/hig/layout_and_nav/) · [KDE zu Barrierefreiheit](https://develop.kde.org/hig/accessibility/) · [GTK SearchEntry](https://docs.gtk.org/gtk4/class.SearchEntry.html) · [Libadwaita WrapBox](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.WrapBox.html)

### Änderungen und Sichtprüfung

- Das Hauptfenster zeigt **Search music…** im Kopfbereich. Die Eingabe
  öffnet die Katalogsuche mit dem eingegebenen Text. Die vorhandenen
  Kürzel öffnen weiterhin Katalog beziehungsweise My Music. Die beiden
  Bereiche und alle fünf Kategorien sind als sichtbare Gruppen bedienbar.
  Der lokale Filter liegt ausschließlich in den zugehörigen Ansichten.
  Die Suchergebnisse und der My-Music-Index verwenden weiterhin ihre
  getrennten Datenpfade.
- Browse steht vor My Music mit Favorite Tracks, Albums, Artists und
  Playlists. Queue steht hinter der Bibliothek. Standard zeigt ganze
  Beschriftungen mit der natürlichen Mindestbreite. Kompakt zeigt
  Symbole, Tooltips und Trennlinien. Kontozugang und Preferences bleiben
  im Hauptkopf und im festen App-Menü erreichbar.
- Bibliothek und Playlist zeigen unmittelbar nutzbare Filterfelder mit
  Löschfunktion. Sortierung und relevante Aktionen sitzen in derselben
  kontextbezogenen Werkzeugleiste. Favorite Tracks hat eine gemeinsame
  Überschrift. Die Detailansichten gruppieren Play, Shuffle Play oder
  Info sichtbar. Artist-Details verlieren einen festen 50-Pixel-Abstand.
  Detail- und Discover-Ansichten verwenden engere Innenränder.
- Die Albumgröße wirkt sich auf den tatsächlich sichtbaren Inhalt aus.
  Bei rund 1110 logischen Pixeln Fensterbreite passten im selben Classic-
  Profil sechs Small- oder drei Large-Kacheln pro Zeile. Beide Größen
  behielten quadratische Cover. Original verwendet die gleiche
  Größenauflösung. Titelzeilen und Titelcover bleiben getrennt einstellbar.

Die GTK-Testfenster wurden mit den produktiven Komponenten und
synthetischen Albumtiteln, Titeln, Playlists und Covertexturen gerendert.
Die PNGs decken den Ausgangsstand sowie Standard und Kompakt,
Favorite Tracks, Small und Large, beide Suchbereiche, Original und Classic
und das schmale Suchfenster ab. Bei 420 × 470 Pixeln blieben Bereich,
umgebrochene Kategorien, Bibliotheksstatus und der erste Treffer sichtbar.
Die visuelle Prüfung umfasste Auswahl, Abstände und mögliche Überlappungen.
Bei sehr geringer Höhe ist der restliche Suchinhalt scrollbar. Die
Test-Fixtures prüfen Mapping und Allokation zusätzlich zur Existenz der
Widgets.

### Regressionen und offene Abnahme

Formatprüfung, Linux-Workspace-Tests, 12 Qobuz-Unit-Tests und reguläres
Clippy für den Workspace und GTK bestanden. Je 24 GTK-Tests unter
X11/Xvfb und headless Weston mit aktivem AT-SPI bestanden. Beim Resize
wurden null Root-Wechsel an Navigation und Player beobachtet.
Ein erster Weston-Lauf erfasste das Suchfeld während der Seitenanimation
außerhalb des sichtbaren Fensters. Der Test wartet jetzt auf die sichtbare
Allokation der Suchseite und prüft das Suchfeld anschließend vollständig.
Der zusätzliche GTK-Clippy-Lauf mit `--all-targets -D warnings` scheiterte
an Warnungen in Testcode, unter anderem zu `unwrap` und Testarithmetik in
bestehenden und neuen Fixtures. Die reguläre Clippy-Prüfung bestand.
Die neue Sucheingabe, der Wechsel über die sichtbare Bereichswahl,
Suchtextübernahme, Fokus des lokalen Filters, aktiver Filter, Sortierung
und Rückkehr über Esc wurden im GTK-Fenster geprüft. Die bestehende
Queue-, Player- und Sicherheits-Testabdeckung bleibt erhalten.

Das lokal gebaute x86_64-Test-Flatpak startete offline sowohl mit einem
frischen Profil als auch nach Aktualisierung von `219d27f`. Geprüft wurden
SQLite 3.54.0, Datenbankintegrität sowie die bytegenau erhaltene
`appearance.ini` und die verschlüsselten Qobuz- und Disconnect-Datensätze
in einem isolierten synthetischen Testprofil.

Offen bleiben der Praxistest unter KWin mit einem echten Qobuz-Konto,
die vollständige Interaktion mit einem Screenreader und der
End-to-End-Test der angemeldeten Album-, Künstler- und Playlistdetailseiten.
Die Arbeitsumgebung unter Xvfb und Weston ersetzt diese Abnahme nicht.
[Draft-PR und CI](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

## Abschluss nach der Plasma-Abnahme

Der Nutzer bestätigte unter CachyOS mit KDE Plasma und Wayland **11 von
12 Prüfpunkten** für `3a714b5`. Suche, Navigation, lokale Filter,
persönliche Größen und die bestehenden Wiedergabefunktionen bestanden.
Bei der Fensterprüfung ließ der GTK-Inhaltsmindestwert eine so kleine
Ansicht zu, dass der Player zu viel Höhe beanspruchte und Suche und
Bibliothek nur eingeschränkt bedienbar waren. Zusätzlich meldete der
Nutzer quadratische Rahmen um breite Discover-Playlistbilder und
kleine Ausrichtungsunterschiede benachbarter Albumkacheln.

### Mindestgröße und Layout

Die gemeinsame Hauptansicht fordert **640 × 500 logische Pixel** an.
Das ist eine Untergrenze zusätzlich zu den natürlichen GTK-Mindestmaßen.
Der Wert sitzt an der normalen Fläche mit Seitenleiste, Inhalt und
Player und gilt für beide Profile und Größenvarianten. Now Playing
verwendet seine eigene Größenberechnung. Auch eine kleinere Vorgabe
vor dem Anzeigen des Fensters wird beim ersten Layout angehoben.
Qobine Plasma speichert in diesem Stand keine Fenstermaße im Profil.
[GTK-Mindestmaß](https://docs.gtk.org/gtk4/method.Widget.set_size_request.html)

Bei 640 × 500 sind in der gerenderten Standardansicht die Bibliotheks-
navigation, der Sucheinstieg, der lokale Filter und mehrere Titelzeilen
oberhalb des Players gleichzeitig erreichbar. Die Classic-Playerleiste
belegte bei 640 Pixeln Breite in der Testmatrix 127 Pixel, die Original-
Standardleiste 85 Pixel. Bei der Variante mit Kompaktnavigation passt
zusätzlich mehr Inhalt in die Zeile. Die statischen Ansichtsüberschriften
bleiben lesbar, indem die Werkzeugleiste ihre Aktionen umbrechen kann.
Längere Inhaltslisten bleiben scrollbar. Die Profile wechseln beim
Verkleinern weder Navigationsmodus noch Playergröße.
Am Mindestmaß hat der Original-Standardplayer eine kurze Zeitleiste.
Im Displaytest blieben Zeitangaben und Regler erreichbar.

### Discover und Albumkacheln

Discover verwendet für redaktionelle Playlists eine einheitliche
232 × 132 Pixel große Bildfläche. GTK zeigt Banner und quadratische
Bilder proportional mit `Contain`. Bei fehlenden Bildern und bei
Seitenverhältnissen außerhalb von 1:2 bis 4:1 erscheint ein Playlist-Symbol
in derselben Fläche. Fehlt im Qobuz-Datensatz eine Banner-URL, kann das
erste verfügbare Bild aus dem bereits gelieferten Coverfeld verwendet werden.
Bibliotheksplaylists behalten ihre quadratischen Kacheln.
[GTK-Bildskalierung](https://docs.gtk.org/gtk4/enum.ContentFit.html)

Albumcover bestimmen die Maße ihrer Kachel. Titel und Interpret stehen
jeweils einzeilig an derselben vertikalen Position. Überlange Zeilen
erhalten Auslassungspunkte und vollständige Tooltips. Die Cover bleiben
quadratisch, und die vorhandenen Größenprofile bleiben wählbar.

### Abschlussprüfung

Die gerenderten GTK-Aufnahmen zeigen das Mindestformat mit Original und
Classic, den sichtbaren Suchbereich und Discover mit breitem, quadratischem,
fehlendem und ungewöhnlich proportioniertem Motiv. Die Darstellung verwendet
synthetische Inhalte. Der Displaytest vermisst die tatsächlich allokierten
Widgets, die Cover und die Positionen von Titeln und Interpreten. Unter
X11/Xvfb und headless Weston bestanden bei 100 und 200 Prozent Skalierung
je 24 GTK-Tests mit aktivem AT-SPI. Das kleinste gerenderte Hauptfenster
maß jeweils 640 × 500 logische Pixel. Bei der Größenänderung mit simulierter
Wiedergabe wurden null Root-Wechsel beobachtet. Die Linux-Workspace-Tests
einschließlich der Coverauswahl, alle 12 Qobuz-Unit-Tests, Formatprüfung
und reguläres Clippy für GTK und den Workspace bestanden.
Ein lokales x86_64-Flatpak mit Testportal startete offline mit frischem
Profil und nach dem Update eines synthetischen geschützten Profils vom
vorigen 4A.5-Stand. Geprüft wurden SQLite 3.54.0, Datenbankintegrität,
beide verschlüsselten Zugangsdaten-Dateien und die Darstellungseinstellungen.
Die Dateien des vorhandenen Testprofils blieben bytegenau erhalten.
Der Nutzer bestätigte anschließend die Abschlusskorrekturen von `1dd2ec1`
im praktischen KWin-Test unter CachyOS. Vollständige Screenreader- und
Skalierungsspezialtests, insbesondere eine dokumentierte Matrix für
fraktionale Skalierung, wurden dabei nicht einzeln bestätigt.
[GitHub-Actions-Prüfungen](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
