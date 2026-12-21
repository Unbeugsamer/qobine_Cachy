# Phase 4B · Discover und Personalisierung

Die hier dokumentierten Discover-Funktionen werden von allen vier
Profilen gemeinsam verwendet. Das zusätzliche Profil Frosted Fusion
hat eine eigene Layoutvariante für Reihen und Navigation.
[Eigenständiges Fusion-Profil](FROSTED-FUSION.md)

Die Implementierung des bestätigten und lokal realisierbaren Umfangs ist
freigegeben. Die [Roadmap](../ROADMAP.md#phase-4b--discover-und-personalisierung)
führt Phase 4B eigenständig. Die praktische Abnahme unter KDE Plasma
umfasst den Discover-Feinschliff sowie die bisherigen
[Playlist- und Now-Playing-Korrekturen](PHASE-5A.md#playlist--und-now-playing-korrekturen).

## Discover-Feinschliff und Playlist-Übersicht

Die Aufnahme der praktischen Sichtprüfung zeigte eine optisch schwere
Bereichsauswahl, doppelte Bibliothekszugänge auf Home und zu viele
Statusmeldungen in For You. Bei horizontal überlaufenden eigenen
Playlists reichten die Karten bis an den unteren Rand des
Scrollbereichs. Dadurch fehlte Platz für Kartenkanten und für die
eingeblendete GTK-Scrollleiste. Die Playlist-Übersicht zeigte ein
sichtbares Plus in einer auffallend breiten Schaltfläche.
GTK 4.22 rechnet bei automatischer Scrollleistenanzeige die Höhe
der Leiste nicht in die Größenanforderung ein. Discover platziert
eine GTK-Scrollleiste mit demselben Scrollzustand separat unter der
Reihe und blendet sie bei tatsächlichem Überlauf ein.
[GTK 4.22.4, `GtkScrolledWindow`](https://github.com/GNOME/gtk/blob/4.22.4/gtk/gtkscrolledwindow.c#L1938)

- Frosted markiert den aktiven Discover-Tab mit einer schmalen
  Akzentlinie. Die Tab-Leiste bleibt im bestehenden Discover-Kopf
  erreichbar. Sie verwendet die reguläre GTK-Auswahl und die
  vorhandene Bewegungssteuerung.
- Home beginnt mit kompakten eigenen Playlistkarten. Es folgen
  quadratische Albumcover, runde Künstlerporträts und redaktionelle
  Neuerscheinungen. Die Hauptnavigation behält die Bibliothekszugänge.
- Überlaufende Reihen lassen GTK die horizontale Scrollleiste
  unter den Karten anordnen. Ein kleiner Innenabstand hält die
  Kartenkanten bei Hover vollständig sichtbar. Qobuz Selection
  übernimmt dieselben Reihenabstände und behält die Filter sowie
  die redaktionellen Quellen.
- For You öffnet bevorzugte Genres über ein Filtersymbol. Kurze
  Quellenangaben unterscheiden Qobuz-Ähnlichkeit, redaktionelle
  Auswahl und lokale Bibliotheksvorschläge. Leere Empfehlungsreihen
  belegen keinen Platz. Bei fehlenden Empfehlungen erscheint ein
  gemeinsamer Hinweis. Fehler behalten ihre jeweilige Retry-Aktion.
- Die Playlist-Übersicht zeigt das vorhandene Symbol in einer
  kompakten Schaltfläche mit Tooltip und zugänglichem Namen
  „Create playlist“. Die Akzentfarbe hebt die Interaktion hervor.

Die Präsentation verwendet dieselben Discover-Bereichs- und Reihen-IDs.
Die geschützte Speicherung der Genrevorlieben, Abrufgrenzen und
Kontoisolation liegen weiterhin in ihren bisherigen Komponenten.

### Sichtprüfung und Regressionstests

Die synthetische GTK-Fixture wurde im GNOME-50-SDK gerendert und
bei 640 × 500, 1280 × 720, 1536 × 864 und 1920 × 1080 logischen
Pixeln geprüft. Die Sichtprüfung umfasste helle und dunkle Flächen,
zwei Akzentfarben, lange Playlist-, Album- und Künstlernamen,
quadratische Cover, runde Porträts und die Abstände der Karten
zur horizontalen Scrollleiste. Lange Beschriftungen sind auf ihren
Textbereich begrenzt und bleiben über einen Tooltip vollständig
lesbar. Bei 640 × 500 erschließt die horizontale Navigation auch
die an der seitlichen Viewportgrenze teilweise sichtbaren Karten.
Auf X11 wurde dieselbe Größenfolge zusätzlich bei Skalierung 2
mit Cairo geprüft.

Formatierung, 72 Workspace-Tests, 13 Qobuz-Unit-Tests und Clippy
mit `-D warnings` bestanden. Alle 33 GTK-Tests bestanden in
headless Wayland mit Software-Vulkan, in X11/Xvfb mit Software-Vulkan
und im Cairo-Fallback mit aktivem AT-SPI. Die X11-Prüfung verwendete
zusätzlich echte Mausradereignisse für vertikales Scrollen sowie
Umschalt+Mausrad auf der Discover-Scrollleiste. Die neuen
Prüfungen decken den fest eingehängten Umschalter, begrenzte
Kartenbreiten, den gemeinsamen Leerzustand, die Retry-Aktion
und das sichtbare Playlist-Plus ab.

GitHub Actions hat für `82ecc44` alle fünf Prüfjobs bestanden.
Der x86_64-Job prüfte im installierten Paket SQLite 3.54.0 und
die Renderer-Wiederherstellung. Die GTK-Fixture der installierten
Testlaufzeit erzeugte vier synthetische PNGs für Home, Qobuz
Selection, For You und die Playlist-Übersicht. Die visuelle
Eigenkontrolle erfolgte mit lokalen GTK-Aufnahmen desselben
Code-Stands. Der Cloud-Proxy blockierte den direkten ZIP-Abruf
über `productionresultssa5.blob.core.windows.net`. GitHub Actions
bestätigte den separaten Upload aller vier Aufnahmen.
[Code-Commit](https://github.com/Unbeugsamer/qobine_Cachy/commit/82ecc448a8c9270487a2169072943457cb8303b4) ·
[CI-Lauf](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50665086717) ·
[x86_64-Test-Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50665086717/artifacts/17381953937) ·
[GTK-Aufnahmen](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50665086717/artifacts/17381828647)

Die praktische Endabnahme unter KDE Plasma/KWin, fraktionale
Compositor-Skalierung und die Darstellung mit einer bestehenden
Live-Qobuz-Bibliothek bleiben offen.

## Implementierungsstand

- **Home** verwendet die Bibliotheksübersicht aus demselben Abruf wie
  die Bibliotheksansichten. Es zeigt je bis zu acht eigene Playlists,
  Lieblingsalben und Lieblingskünstler sowie redaktionelle Neuheiten.
  Für das Dashboard werden keine
  Playlist-Inhalte nachgeladen oder Titel im Hintergrund indexiert.
- **Qobuz Selection** übernimmt alle bisherigen redaktionellen Reihen
  und Filter. Index, Genre-Taxonomie und Playlist-Reihe haben getrennte
  Lade- und Fehlerzustände. Der Endpunkt für redaktionelle Playlists
  liefert wie bisher die erste Seite mit bis zu 20 Einträgen.
- **For You** verwendet je ein Lieblingsalbum und einen
  Lieblingskünstler als Ausgangspunkt für die objektbezogenen
  Qobuz-Abfragen. Aus den vorhandenen Vorschlägen zeigt die Ansicht
  jeweils bis zu acht Einträge. Zusätzlich erscheinen lokale Ausschnitte
  aus Favoriten und eigenen Playlists sowie Treffer aus der
  redaktionellen Neuheiten-Auswahl anhand geladener Künstlerfavoriten.
  Letzteres ist eine begrenzte Auswahl nach Künstler-ID. Ein zeitlich
  vollständiger Feed und Bewertungen anhand eines Hörverlaufs sind
  außerhalb dieses Umfangs.
- **Preferred genres** erlaubt eine zunächst leere Mehrfachauswahl aus
  der Genre-Taxonomie. **Clear selection** und **Save** setzen die
  Einstellung zurück. Die Ansicht zeigt die gewählten Genres als lokale
  Schnellzugriffe. Nur beim bewussten Öffnen eines Genres geht dessen
  einzelne ID als regulärer Katalogfilter an Qobuz. Die gespeicherte
  Auswahl wird nicht als Profil übertragen.
- Der Genre-Datensatz ist nach Konto-ID zugeordnet und nutzt den
  bestehenden Secret-Service-Speicher bzw. unter Flatpak den mit
  Portal-Schlüssel authentifiziert verschlüsselten Profilspeicher.
  Es gibt keinen Klartextpfad. Logout gibt die Daten der Ansicht frei.
  Beim erneuten Anmelden mit demselben Konto ist dessen gespeicherte
  Auswahl wieder verfügbar. Zurücksetzen löscht den Eintrag dieses
  Kontos. Anderen Konten zugeordnete Präferenzen bleiben getrennt.
- Beim App-Shell-Start wird Discover erst beim Aufrufen der Ansicht
  geladen. Ein Abschnitt startet bei Bedarf höchstens
  einen laufenden Abruf. Wechselnde Filter brechen überholte Tasks ab.
  Geschützte Account-Wechsel verwerfen sämtliche Ansichtsantworten und
  lokale GTK-Daten. Qobuz-Index und redaktionelle Playlists werden nach
  Konto und Filter zwischengespeichert, laufende identische Abrufe
  werden zusammengefasst. Die Eintragsgrenzen sind 32 bzw. 48. Die
  Bibliothekskarte hält höchstens 16 Zusammenfassungen pro Objektart
  für Home und Wiederentdeckung. Bereits aufgerufene Ansichten behalten
  ihre Scrollbereiche und nutzen die gemeinsame Detailnavigation.
- Ausstehend sind DailyQ, WeeklyQ, offizieller Release-Radar,
  personalisierte Qobuz-Radios, Qobuz-Kontosynchronisierung und
  Erfassung eines Hörverlaufs. Es wurden keine zusätzlichen
  Anbieter-Endpunkte oder Flatpak-Berechtigungen eingeführt.

## Prüfungen der Erstimplementierung

- Formatprüfung, 72 Workspace-Tests außerhalb der getrennten GTK- und
  Qobuz-Suiten und 13 Qobuz-Unit-Tests bestanden. Clippy mit
  `-D warnings` bestand für den Workspace mit GPIO und für GTK im
  GNOME-50-SDK. Die Tests für den Metadaten-Cache verwenden den
  kontobezogenen Schlüssel und prüfen, dass ein fremdes Konto
  dieselbe Album-ID nicht aus dem Cache erhält.
- Alle 33 GTK-Tests bestanden in drei Läufen mit aktivem AT-SPI.
  Geprüft wurden headless Wayland mit Software-Vulkan, X11/Xvfb mit
  Software-Vulkan und der Cairo-Fallback auf headless Wayland.
  Die Fixture prüft unter anderem
  doppelte und abgebrochene Anfragen, den Kontowechsel, die
  Discover-Ansicht am Bedienminimum, die vorhandenen Pfeile
  und erhaltene Scrollposition nach einem Bereichswechsel.
- Zwei zusätzliche lokale GTK-Prüfungen im isolierten SDK prüften
  eine leere Übersicht und 45.000 synthetische Bibliotheksobjekte.
  Die Discover-Vorschau hielt 48 Zusammenfassungen. Im geschlossenen
  Discover startete kein Abschnitt einen Abruf. Beim Logout wurden
  die Vorschauen freigegeben. Eine synthetische Albumdetailseite
  prüfte außerdem, dass Zurück den ausgewählten Discover-Bereich,
  die Scrollposition und den Tastaturfokus auf der Albumkarte
  wiederherstellt.
- Aus dem synthetischen GTK-Gesamtlauf unter GNOME 50 und Software-Vulkan
  wurden beim nacheinander erfolgten Öffnen der drei Bereiche rund
  566 MiB PSS für Home, 580 MiB für Qobuz Selection und 583 MiB für
  For You erfasst. Der Prozess enthielt den Player, die bereits
  ausgeführten anderen Fixture-Ansichten, GTK und den Renderer.
  Die Stichproben mit X11/Xvfb lagen zwischen 628 und 630 MiB, mit
  Cairo bei rund 189 MiB. Diese Gesamtwerte hängen auch vom Renderer
  und von vorangegangenen Teilen der GTK-Suite ab. Der isolierte
  Metadaten-Benchmark mit 1.200 Einträgen hielt den bestehenden
  Vorschlagscache bei 828 Einträgen und unter 8 MiB Gewicht.
  Reale Abrufzahlen und der Speicherverlauf nach wiederholten
  Wechseln und Ruhephasen mit großer Bibliothek unter KWin bleiben offen.
- GitHub Actions prüfte den Code-Commit `1603011` auf Linux x86_64
  und aarch64. Alle fünf Jobs bestanden. Das x86_64-Test-Flatpak
  wurde installiert und auf SQLite und den Renderer-Fallback geprüft.
  Die drei PNGs für Home, Qobuz Selection und For You entstanden
  mit synthetischen Daten in der installierten Testlaufzeit.
  [CI-Lauf](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50088536988) ·
  [x86_64-Test-Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50088536988/artifacts/17132842457) ·
  [Discover-Aufnahmen](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50088536988/artifacts/17133229255)
- Der erste CI-Lauf scheiterte in den Linux-Tests. Der vorherige
  Cache-Test verwendete noch Zeichenketten als Schlüssel. Der
  Folgestand prüft den neuen Schlüssel mit Konto-ID auch im Test
  sowie die Trennung zweier Konten. Ein Live-Qobuz-Konto und
  die reale Wallet-Interaktion wurden in diesen Prüfungen nicht genutzt.

## Technische Voruntersuchung

Stand vom 17. Dezember 2026 auf Basis von `5dd764b`. Die folgenden
Befunde beschreiben die Ausgangslage vor der Implementierung.

## Befund

**Qobuz Selection und ein erstes Home sind mit bestehenden Daten machbar.**
Qobuz Selection übernimmt die redaktionellen Reihen. Home kann eigene
Playlists und Favoriten direkt verlinken und ausgewählte Neuerscheinungen
anzeigen. Ähnliche Alben und Künstler lassen sich über die bereits
genutzten Objekt-Schnittstellen erschließen. Ein persönlicher Verlauf oder
Empfehlungen aus dem eigenen Hörverhalten setzen eine ausdrückliche
Entscheidung über lokale Speicherung und Nutzung voraus.

**Die offiziellen Qobuz-Oberflächen belegen personalisierte Produkte.** Für
DailyQ, WeeklyQ, Release-Radar, persönliche Radio-Reihen, die Kontohistorie
und die Übernahme der in der Qobuz-App gewählten Präferenzen fehlt im
vorhandenen Client und in den untersuchten öffentlichen Quellen ein
belegter und für Qobine autorisierter Datenzugang. Die Anmeldung zur
Wiedergabe oder Bibliothek begründet für sich keine Berechtigung dafür.

## Quellen und Beleggrenzen

- Die erste vom Nutzer bereitgestellte **Android-Aufnahme** zeigt unter
  Discover die Bereiche Home, „Qobuz’ Auswahl“ und „Ihre Auswahl“. Im
  aktiven Home stehen persönliche Schnellzugriffe auf Playlists und einen
  Künstler vor der redaktionellen Reihe „Neuheiten“. Die Aufnahme zeigt
  weder, wie die Schnellzugriffe gewählt werden, noch den Inhalt des
  Einstellungsmenüs oder den aktiven Bereich „Qobuz’ Auswahl“.
- Die zweite **Android-Aufnahme** zeigt unter „Ihre Auswahl“
  DailyQ, eine seitlich angeschnittene Weekly-Kachel mit Freitags-Hinweis,
  Release-Radar für gefolgte Künstler, empfohlene Radios mit Künstler-
  bzw. Release-Bezug, eine albumbezogene Ähnlichkeitsreihe sowie
  „Durchstöbern Sie Ihre Bibliothek“. Die Aufnahmen belegen die sichtbare
  Bedienstruktur in diesem Konto. Sie geben keinen Aufschluss über
  Datenzugang, Kontoberechtigungen, plattformübergreifende Synchronisierung
  oder Ranking. Persönliche Bibliotheksinhalte und die Bilder werden
  hier nicht archiviert.
- Qobuz beschreibt zuletzt gehörte Musik, personalisierte Mixes,
  Ähnlichkeitsvorschläge und Release Watch. Die Hinweise zu gefolgten
  Labels und zur Anzeige von Freitag bis Sonntag gelten für die
  dokumentierte Apple-TV-Oberfläche. Die Android-Aufnahme belegt
  Release-Radar für Künstler. Die verfügbaren Beschreibungen geben
  keine verlässliche Grundlage für eine Gleichsetzung der Feeds oder
  eine feste Aktualisierungsfrequenz in Qobine.
  [Qobuz Help · Home auf Apple TV](https://help.qobuz.com/en/articles/909191-what-will-i-find-on-the-home-page)
- Die Apple-TV-Hilfe dokumentiert Künstler- und Label-Follows sowie
  Radios zu einzelnen Ausgangsobjekten. Die allgemeine Hilfe
  beschreibt Redaktion, Neuheiten, Ideal Discography und
  genrebezogenes Entdecken. Qobuz unterscheidet automatisierte Mixe,
  Autoplay und Albumvorschläge von redaktionellen Inhalten.
  [Künstler-, Album- und Labelseiten](https://help.qobuz.com/en/articles/909194-what-can-i-do-on-artist-album-and-label-pages) ·
  [The Qobuz Experience](https://help.qobuz.com/en/articles/10127-the-qobuz-experience) ·
  [Automatisierung in Empfehlungen](https://help.qobuz.com/en/articles/843339-could-i-hear-ai-in-my-recommendations-my-playlists-or-the-editorial-selections)
- Die öffentliche Discover-Seite zeigt redaktionelle Angebote. Der
  öffentliche Webplayer-Einstieg lieferte keinen Zugriff auf die
  untersuchten Kontodaten. Die Datenschutzerklärung beschreibt die
  Personalisierung des Dienstes als Zweck der Datenverarbeitung.
  Daraus ergibt sich keine dokumentierte Lese- oder Schreibschnittstelle.
  Community- und Store-Seiten waren teilweise über den Netzwerkproxy
  gesperrt. Die Recherche nutzte öffentliche Seiten, die beiden
  Nutzeraufnahmen und den vorhandenen Quellcode. Sie umfasste keinen
  authentifizierten Live-Test und keine Untersuchung privater
  App-Schnittstellen.
  [Discover](https://www.qobuz.com/de-de/discover) ·
  [Webplayer](https://play.qobuz.com/) ·
  [Datenschutzerklärung](https://www.qobuz.com/gb-en/discover/legals/privacy) ·
  [Geräte und Apps](https://www.qobuz.com/us-en/discover/apps-partners)

## Vorhandene Datenwege und Grenzen

1. **Redaktion.** `genre/list`, `discover/index` und `discover/playlists`
   laufen schon über den bestehenden Qobuz-Client. Die Listen unterstützen
   Genre und redaktionelle Playlist-Tags. Der Playlistabruf dieser Ansicht
   nutzt aktuell die erste Seite mit bis zu 20 Einträgen. Der Shell-Start
   lädt Discover bereits bei Anmeldung. Die Ansicht lädt Discover,
   Genres und Playlists nacheinander, behandelt Fehler der Quellen im
   Hauptladepfad gemeinsam und zeigt nach Filterwechseln keine Absicherung
   durch eine Anfragegeneration. Bedarfsgesteuerter Abruf, getrennte
   Fehlerzustände und Schutz vor verspäteten Ergebnissen sind sinnvolle
   erste Arbeitspunkte.
   [Qobuz-Client](../qobuz-client/src/client.rs) ·
   [GTK Discover](../gtk-module/src/ui/discover_page.rs) ·
   [App-Shell](../gtk-module/src/ui/app_shell.rs)
2. **Bibliothek.** `favorite/getUserFavorites` und
   `playlist/getUserPlaylists` liefern die vorhandene Bibliotheksübersicht.
   Der aktuelle Übersichtsabruf ist begrenzt, mit einem Limit von 1.000
   für Favoriten und einer ersten Seite mit bis zu 500 Playlists. Eigene
   Playlists sind über die Kontozuordnung bestimmbar. Die Übersicht reicht
   für eine Auswahl. Vollständigkeit darf nur aus einem dafür ausgelegten
   paginierten Abruf abgeleitet werden. Der separat aufgebaute, flüchtige
   My-Music-Index liefert ein Muster für Generationen, Abbruch, Teilzustände
   und Kontoisolation. Home braucht keine Vollindexierung aller Titel.
   [StreamClient](../player-module/src/client.rs) ·
   [Gemeinsame Modelle](../controls-module/src/models.rs) ·
   [My Music](PHASE-4A4.md)
3. **Ähnlichkeit und Autoplay.** `album/suggest` und
   `artist/getSimilarArtists` werden auf Detailseiten verwendet. Sie sind
   jeweils objektbezogen. Der Autoplay-Pfad am Queue-Ende verwendet
   `dynamic/suggest` und übergibt dafür Queue-bezogene Titel-IDs und
   Metadaten. Eine chronologische Hörhistorie, ein gespeicherter
   persönlicher Mix oder ein eigener Radio-Feed ergeben sich daraus
   nicht. Auch die gespeicherte Queue ist kein chronologischer Verlauf.
   Die Streaming-Berichterstattung dient ihrem bestehenden Zweck und
   liefert keine Grundlage für ein lokales Empfehlungsprofil.
   [Albumdetails](../gtk-module/src/ui/album_detail_page.rs) ·
   [Künstlerdetails](../gtk-module/src/ui/artist_detail_page.rs) ·
   [Qobuz-Client](../qobuz-client/src/client.rs) ·
   [Wiedergabesteuerung](../player-module/src/player.rs)
4. **Ressourcen und Kontogrenze.** Die redaktionellen Caches haben
   Ablaufzeiten und Eintragsgrenzen, etwa bis zu 1.000 Einträge je
   Discover- bzw. Playlist-Cache mit 24 Stunden Laufzeit. Schlüssel
   verwenden Genre oder Genre/Tag und enthalten keine Kontogeneration.
   Die aufbereiteten Daten können über `is_owned` kontobezogene
   Kennzeichnungen enthalten. Vor einer Wiederverwendung für Home bzw.
   vor einem künftigen Kontowechsel im selben Prozess sind Cache-Geltung,
   Deduplizierung laufender Abrufe und das Verwerfen alter Antworten
   explizit abzusichern. Daraus folgt kein nachgewiesener Datenübertritt
   beim regulären „Sign out and quit“.
   [StreamClient](../player-module/src/client.rs) ·
   [Kontobedienung](../gtk-module/src/account.rs) ·
   [Sicherheitskonzept](SECURITY-CONCEPT.md)

## Machbarkeitsmatrix

Die Einstufung gilt für den **Zugang in Qobine**. **Bestätigt verfügbar**
heißt im vorhandenen Client nachweisbar genutzt. **Technisch wahrscheinlich
verfügbar, aber unbestätigt** heißt, ein konkreter Feed oder eine Einstellung
ist in der offiziellen App belegt, der autorisierte Datenzugang in Qobine
bleibt offen. **Lokal realisierbar** heißt, die Funktion kann mit vorhandenem
oder freiwillig lokal erfasstem Material gebaut werden. **Derzeit nicht
verfügbar** heißt, der benötigte Zugriff oder die Fähigkeit ist für Qobine
aktuell nicht belegt und kein gleichwertiger lokaler Ersatz liegt vor.
Eine unbestätigte Funktion ist keine Implementierungszusage.

**Aufwand** je Arbeitspaket grob in Entwicklungstagen, bezogen auf einen
kleinen produktionsfähigen Umfang einschließlich automatisierter Tests.
Gering (G) etwa 1–2, mittel (M) 3–5, hoch (H) 6–10 oder mehr. Gemeinsame
Grundlagen überschneiden sich. Bei blockierten Anbieterfunktionen ist
der Aufwand erst nach Klärung der Schnittstelle belastbar.

### Home

| Funktion | Machbarkeit und Grundlage | Modelle, Grenzen und Abhängigkeiten | Datenschutz, Last und Aufwand |
| --- | --- | --- | --- |
| Persönliches Dashboard | Lokal realisierbar. Die bestehende Shell hat einen Discover-Einstieg, ohne Dashboard-Zustand. | Begrenzte Reihen aus `AlbumSimple`, `Artist` und Playlist-Zusammenfassungen. Jede Reihe hat Lade-, Leer-, Teil- und Fehlerzustände. Bedienoberfläche zeigt den jeweiligen Datenursprung. | Abrufe bei Bedarf, kontogebundener flüchtiger Zustand. M. |
| Zuletzt gehört | Lokal realisierbar. Die offizielle Home-Historie ist belegt, für Qobine unbestätigt. Queue und gespeicherter Wiedergabestand bilden keinen Verlauf. | Optionaler `ListenEvent` mit Objekt-ID und Zeitpunkt aus bestätigter Wiedergabe. Kurze Starts und Duplikate nach festgelegter Regel behandeln. Titel, Album oder Playlist über bestehende Aktionen öffnen. | Zunächst standardmäßig aus und flüchtig. Dauerhafte Historie, Löschung und Aufbewahrung gesondert bewerten. H mit Speicherung. |
| Eigene Playlists | Bestätigt verfügbar. `playlist/getUserPlaylists` und vorhandene Bibliotheksaktionen. | Playlist-ID, Titel, Cover und `is_owned`. Fremde abonnierte Playlists beim Filtern abgrenzen. Kein Abruf aller enthaltenen Titel für die Kachel. | Kontogebundene Auswahl aus dem Bestand, kein zweiter Index. G. |
| Lieblingsalben und Lieblingskünstler | Bestätigt verfügbar. Beide Objektarten liegen in `Favorites` vor. | `AlbumSimple` und `Artist` anhand stabiler IDs, Bibliotheksänderungen aktualisieren die Auswahl. Favorit und Qobuz-Follow bleiben eigene Zustände. | Dieselbe Bibliotheksübersicht verwenden. G. |
| Relevante Neuerscheinungen | Lokal realisierbar. Redaktionelle Neuheiten stehen bereit und lassen sich mit gewählten Genres oder Künstlerfavoriten abgleichen. | `Genre.id`, `AlbumSimple.artist.id`. Das Modell bietet ein Erscheinungsjahr, jedoch kein tagesgenaues Datum und keine Genre-ID je Album. Eine Auswahl aus vorhandenen Neuheiten ist möglich. Ein zeitgenauer und vollständiger Radar benötigt weitere verifizierte Daten. | Lokal sortieren, keine Präferenzlisten hochladen, keine Abrufserie pro Favorit. M. |

### Qobuz Selection

| Funktion | Machbarkeit und Grundlage | Modelle, Grenzen und Abhängigkeiten | Datenschutz, Last und Aufwand |
| --- | --- | --- | --- |
| Bestehende redaktionelle Discover-Ansicht und Neuerscheinungen | Bestätigt verfügbar über `discover/index`, direkt aus der bestehenden Ansicht übernehmbar. | `DiscoverPage`, `AlbumSimple`; Katalogverfügbarkeit und Reihenfolge stammen aus der Antwort. | Ausgewählte Redaktion bei Erstbesuch laden. Gemeinsame Navigation und Abschnittszustände M. |
| Redaktionelle Playlists | Bestätigt verfügbar über `discover/playlists` und die Tags des Index. | `PlaylistSimple`, `PlaylistTag`. Genre und Tags weiter anbieten. „Alle anzeigen“ erfordert einen nachweislich vollständigen Abruf oder eine klare Begrenzung auf geladene Einträge. | Gezielt nach Filter und Bedarf laden, keine Playlist-Titel im Hintergrund lesen. G für die Bestandsreihe. |
| Genrebasierte Inhalte | Bestätigt verfügbar über `genre/list` und `genre_ids`. | `Genre`, serverseitiger Filter für unterstützte Reihen. Genreauswahl für Discover ist unabhängig von Kontopräferenzen. | Genreübersicht wiederverwenden, alte Filteranfragen abbrechen oder deren Ergebnisse verwerfen. G. |
| Essential Discography und weitere bestehende Kategorien | Bestätigt verfügbar. Essential Discography stammt aus `ideal_discography`. Qobuzissime, Album of the week, Press Accolades und Most streamed werden bereits gerendert. | Vorhandene Reihen aus `DiscoverPage`; fehlende oder leere Kategorien getrennt behandeln. Weitere in offiziellen Apps sichtbare Reihen brauchen einen eigenen Nachweis. | Vorhandene Index-Antwort wiederverwenden. G. |

### For You

| Funktion | Machbarkeit und Grundlage | Modelle, Grenzen und Abhängigkeiten | Datenschutz, Last und Aufwand |
| --- | --- | --- | --- |
| DailyQ | Technisch wahrscheinlich verfügbar, aber unbestätigt für Qobine. Die Android-Aufnahme zeigt DailyQ namentlich. | Bei autorisiertem Zugang stabile Mix-ID, Titelreihenfolge, Verfügbarkeit und serverseitigen Aktualisierungszeitpunkt bestimmen. | Personalisierter Abruf nur im entsprechenden Bereich und kontogebunden. Blockiert. |
| WeeklyQ | Technisch wahrscheinlich verfügbar, aber unbestätigt für Qobine. Die Android-Aufnahme zeigt die angeschnittene Wochenmix-Kachel mit Freitags-Hinweis. | Mix-Zusammenfassung und vollständige Titelliste wie bei DailyQ, separat validieren. Die Anzeige aktualisiert sich nach belegtem Serverzustand. | Keine Vorababrufe und keine Annahme eines festen Cache-Intervalls. Blockiert. |
| Release-Radar | Technisch wahrscheinlich verfügbar, aber unbestätigt für Qobine. Android zeigt neue Releases gefolgter Künstler, die Apple-TV-Hilfe beschreibt Release Watch. | Native Feed-ID oder datierte Releases und Follow-Bezug wären zu belegen. „Neu bei deinen Favoriten“ ist als getrennte lokale Auswahl aus Home möglich. | Eigener kontogebundener Feed. Keine regelmäßigen Anfragen je Künstler. Blockiert nativ, M lokal begrenzt. |
| Personalisierte Radios | Technisch wahrscheinlich verfügbar, aber unbestätigt für Qobine. Android zeigt empfohlene Radios nach Ausgangsobjekt, die Apple-TV-Hilfe bestätigt Radios zu Titeln, Alben und Künstlern. | Empfohlene Stationen, Radio-Start und Fortsetzung samt Rechten und Fehlermodell separat belegen. Vorhandenes Queue-Autoplay liefert dafür keinen vollständigen Bedien- oder Datenvertrag. | Start erst nach Nutzeraktion, Folgeabrufe begrenzen. Blockiert. |
| Ähnliche Alben und Künstler | Bestätigt verfügbar für einzelne Ausgangsobjekte über `album/suggest` und `artist/getSimilarArtists`. Eine personalisierte Zusammenstellung wie im offiziellen Feed bleibt unbestätigt. | `AlbumSimple`, `Artist`, je Reihe eindeutige Ausgangs-ID. Bestehende Detaildaten und Aktionen wiederverwenden. | Wenige explizite Ausgangsobjekte, keine Lookup-Serie über die Bibliothek. Für Qobuz-Vorschläge Quelle und Ausgangsobjekt zeigen. M. |
| Empfehlungen aus Hörgewohnheiten | Lokal realisierbar. Native Empfehlungen für Konten sind im Produkt belegt, in Qobine unbestätigt. | Nach Freigabe opt-in Verlauf, optional Künstler-ID und Album-ID, einfache Gewichtung nach Häufigkeit und Aktualität. Lücken bei unvollständigen Daten sichtbar behandeln. | Hörverhalten lokal verarbeiten. Keine Übertragung von Historie oder abgeleiteten Interessen über bestehendes Autoplay oder Reporting. H. |
| Eigene Musik wiederentdecken | Lokal realisierbar. Android zeigt eine entsprechende Reihe, der lokale Ansatz braucht nur verfügbare Favoriten und eigene Playlists. | Begrenzte Auswahl nach stabilen IDs, Rotation auf Anforderung. „Länger nicht gehört“ nur bei ausreichender lokaler Verlaufserfassung. | Keine Hintergrundindexierung, keine Übermittlung. G ohne Verlauf. |

### Musikalische Vorlieben und Kontosynchronisierung

| Daten bzw. Funktion | Machbarkeit und Evidenz | Bedingungen für eine spätere Freigabe |
| --- | --- | --- |
| Bevorzugte Genres und musikalische Interessen | Lokal realisierbar. `genre/list` liefert die Taxonomie. Qobuz belegt geschmacksbezogenes Entdecken, aber keinen auslesbaren Kontodatensatz dafür. | Freiwillige lokale Auswahl stabiler Genre-IDs, leer als Standard, jederzeit zurücksetzbar. Kein Rückschluss aus Titeltexten. G für Genre-Auswahl, M für ihre Verwendung. |
| Gefolgte Künstler | Technisch wahrscheinlich verfügbar, aber unbestätigt für Qobine. Android-Radar und Apple-TV-Hilfe belegen Produkt-Follows. Der Client kennt favorisierte Künstler. | Lesen und Schreiben separat belegen. Stabile Künstler-IDs und eindeutige Zustände für Favorit, Follow und ggf. eigene Vormerkung. Kontobezogene Daten freigeben, bevor sie eingebunden werden. |
| Kontohistorie und serverseitige Empfehlungen | Technisch wahrscheinlich verfügbar, aber unbestätigt für Qobine. Offizielle Produktflächen liefern den sichtbaren Nachweis. | Autorisierte Lesewege, Datenumfang, Paginierung, Reihenfolge, Löschverhalten und Verfügbarkeit je Konto dokumentieren. Lokaler Verlauf und lokale Empfehlung bleiben unabhängig. |
| Individuelle Mixe | Technisch wahrscheinlich verfügbar, aber unbestätigt für Qobine. Die beiden Produktquellen zeigen personalisierte Mixe. | Verträge für Liste, Inhalt und Aktualisierung prüfen. Rechte für Anzeige und Wiedergabe sowie Behandlung nicht verfügbarer Titel belegen. |
| Offizielle Personalisierungseinstellungen übernehmen oder synchronisieren | Derzeit nicht verfügbar für Qobine. Aus den Screenshots, der Datenschutzinformation und dem Quellcode lässt sich weder ein Schema noch ein autorisierter Lese- oder Schreibweg ableiten. | Schriftlich belegte Schnittstelle mit Berechtigungsumfang. Zuerst lesender Zugriff und klare Datenherkunft. Schreibender Abgleich erfordert eigene Freigabe, Lösch-, Konflikt- und Einwilligungsregeln. Lokale Einstellungen werden als solche angezeigt. |

## Design- und Ladeentwurf

- **Eine Discover-Navigation, drei Ansichten.** Die bestehende Seitenleiste
  behält ihren Discover-Eintrag. Ein zugänglicher Ansichtsumschalter steht
  in der Discover-Ansicht. Er nennt Home, Qobuz Selection und For You.
  Solange ein Bereich keinen nutzbaren Inhalt hat, ist Qobuz Selection
  ein vollständiger Einstieg. For You kann eigenständig mit objektbezogenen
  Vorschlägen und nachvollziehbaren lokalen Reihen starten. DailyQ und
  weitere Qobuz-Produktnamen erscheinen erst mit nutzbarem Datenzugang.
  Native Feeds, redaktionelle Inhalte, objektbezogene Qobuz-Vorschläge und
  lokale Auswahl erhalten verständliche Herkunftsangaben.
- **Bekannte Inhalte und Zurücknavigation.** Die Kurzliste in Home
  verlinkt auf vorhandene Album-, Künstler- und Playlistansichten.
  Horizontale Inhaltsreihen nutzen die vorhandenen GTK-Karten und
  Discover-Pfeile. Beim Zurückkehren bleiben Bereich, Filter, sichtbare
  Stelle und Fokus im aktuellen Konto erhalten. Die globale Suche und
  der lokale Filter behalten ihre Funktion.
- **Gemeinsame Semantik in allen Profilen.** Frosted Fusion übernimmt
  seinen schwebenden Player und die bestehende Discover-Werkzeugzone.
  Classic und Original verwenden ihre vorhandenen GTK-Flächen und
  Header. Bei wenig Platz, auch am Bedienminimum 640 × 500, darf der
  Umschalter kompakter werden und Home-Kacheln dürfen einspaltig
  umbrechen. Pfeile, Tastatur und Scrollen müssen die Reihen vollständig
  erschließen. Player und Dock bleiben erreichbar. Resize verändert
  die Allokation innerhalb derselben Widget-Hierarchie. Für den
  eigenständigen Layout-Editor eignen sich stabile Bereichs- und
  Reihenkennungen wie `discover.home`, `discover.selection` und
  `discover.for-you`. Größen, Abstände und Varianten sind
  typisierbare Präsentationsparameter. Ausgelieferte Designs erhalten
  keine Kontodaten und steuern keine Datenabrufe.
  [Designschnittstelle](DESIGN-INTERFACE.md) · [GTK-QA](../gtk-module/QA.md)
- **Bedarf und Ressourcengrenzen.** Kontogebundene Daten nur für
  aufgerufene Bereiche oder sichtbare Reihen laden. Laufende Requests
  je Quelle und Filter zusammenfassen. Überholte Antworten verwerfen.
  Eine fehlgeschlagene Reihe beeinträchtigt die übrigen nicht.
  Vorhandenen Bildcache, größenabhängige Dekodierung und begrenzte
  Parallelität nutzen. Beim Entwurf explizite Eintrags-, Speicher-
  und Abrufgrenzen vorsehen. Keine neuen periodischen Hintergrundjobs.
  [Speicheranalyse](PHASE-5A-MEMORY.md) ·
  [Renderer, Listen und Cache](PHASE-5A-RENDERER-LISTS-CACHE.md)
- **Lokale Daten bleiben kontrollierbar.** Optionaler Verlauf und
  Präferenzen gehören zum geschützten Konto und sind getrennt löschbar.
  Bei Logout, Kontowechsel oder Widerruf Arbeit abbrechen, flüchtige
  Daten freigeben und alte Ergebnisse ausschließen. Dauerhafte Speicherung
  braucht einen definierten Zweck, begrenzte Aufbewahrung, sichere Rechte
  und Kontotrennung. Diagnosen enthalten keine Hörhistorie, Tokens oder
  signierten URLs. TLS-Prüfung, Redirect-Grenzen, Wallet und
  Streaming-Berichterstattung zur Künstlervergütung bleiben verbindlich.
  [Sicherheitskonzept](SECURITY-CONCEPT.md)

## Vorgeschlagene Umsetzung nach Freigabe

1. **Bestand sichern und Selection auskoppeln.** Bestehende Reihen an
   gemeinsame, bedarfsgesteuerte Abschnittszustände anschließen. Eindeutige
   Konto- und Anfragegeneration, getrennte Wiederholaktionen und Tests
   für leere, verspätete und fehlerhafte Antworten ergänzen. Redaktionelle
   Inhalte und Genres müssen wie bisher erreichbar bleiben.
2. **Home mit vorhandenen Daten.** Eigene Playlists, Favoriten und
   redaktionelle Neuheiten über dieselben Modelle und Navigationsaktionen
   anzeigen. Wiederverwendete Bibliotheksdaten auf Aktualität und ihre
   Grenzen prüfen. Vor einem vollständigen „Alle anzeigen“ Paginierung
   und Katalogrechte verifizieren.
3. **For You in erreichbare Bausteine teilen.** Objektbezogene
   Qobuz-Ähnlichkeit und lokale Bibliothekswiederentdeckung mit
   Herkunftsangaben anbieten. Genrepräferenzen und einen optionalen
   Verlauf erst nach Abnahme der Regeln für Speicherung, Löschung und
   Datengrenzen einbeziehen.
4. **Anbieterabhängige Funktionen separat prüfen.** Für DailyQ, WeeklyQ,
   Radar, Radios und Synchronisierung zunächst autorisierte
   Schnittstellendokumentation und die zulässigen Rechte beschaffen.
   Danach mit einem dafür freigegebenen Testkonto Verfügbarkeit,
   leere Feeds, Fehlermeldungen, Quoten und Katalogrechte prüfen. Eine
   fehlende Schnittstellenfreigabe belässt den jeweiligen Anbieter-
   Baustein außerhalb der Implementierung.
5. **Abnahme absichern.** Synthetische Bibliotheken und Antworten für
   Teilbestände, Kontoisolation, Logout während eines Abrufs, Abbruch,
   Neuladen und Deduplizierung verwenden. GTK und AT-SPI bei kleinen
   und großen Fenstern, Fokus nach Zurück, Scrollposition sowie
   Classic, Original und Frosted Fusion prüfen. Mit großen Bibliotheken
   Oberfläche, Speicher und Abrufe gegen den bestehenden Discover-Stand
   messen. Für echte Qobuz-Daten und KDE/KWin folgt eine getrennte
   Praxisprüfung.

Die Voruntersuchung umfasst keine Funktionsänderung und keinen Testbuild.
Die ausstehenden Prüfungen zum Abschlussstand von Frosted stehen im
[Phase-5A-Bericht](PHASE-5A.md#vorläufiger-abschlussstand) und in
[Phase 9](../ROADMAP.md#phase-9--qualitätssicherung-performance-und-sicherheit).
