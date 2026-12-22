# Phase 5A · Frosted / Floating Glass

## Fusion 1 · Referenzoberfläche

Die eigenständige GTK-Komposition folgt dem Architektur-Audit aus
`5981027`. Sie deckt Fensterkopf, Dock, Discover einschließlich
Qobuz Selection und den regulären Player ab. Classic bleibt Standard.
Die praktische Abnahme der neuen Komposition steht aus.
[Entwicklungsbericht und Nachweise](FROSTED-FUSION-1.md)

## Eigenständiges Profil Frosted Fusion

`frosted` bleibt die bisherige stabile Referenz. `frosted-fusion` ist
die separate Option für eine native Umsetzung nach HTML-Referenz 1.2.
Die bisherige Konsolidierung dokumentiert die gemeinsame Ausgangsbasis.
[Architektur, Sichtvergleich und Abnahme](FROSTED-FUSION.md)

## Designkonsolidierung nach Referenz 1.2

Die gemeinsame native Gestaltung für Discover, Bibliothek, Details,
Player, Bühne und Einstellungen sowie die erweiterte lokale Albumsuche
stehen im [Konsolidierungsbericht](FROSTED-FUSION-CONSOLIDATION.md).
Die praktische Prüfung unter KDE Plasma/KWin bleibt Teil von 5A.

## Vorläufiger Abschlussstand

Der zuletzt bereitgestellte Entwicklungsstand enthält mit `5dd764b`
den Regler für eine bis 15 Minuten pro Umdrehung sowie die vereinfachte
Audioqualitätsauswahl. Der Nutzer hat die jüngsten Anpassungen praktisch
erprobt und vorerst positiv bewertet. Einzelmesswerte oder ein
vollständiges Prüfprotokoll wurden dabei nicht gemeldet. Die folgenden
Abschnitte halten die damaligen Implementierungs- und Teststände fest.
Classic bleibt Standard.

Für die umfassende Prüfung in [Phase 9](../ROADMAP.md#phase-9--qualitätssicherung-performance-und-sicherheit)
bleiben getrennte Nachweise offen.

- **Hardware und Bedienung:** KDE/KWin mit realer GPU, OpenGL, Vulkan und
  Cairo-Fallback sowie unterschiedliche Skalierungen. Die schnellste
  Rotation, Discover-Bedienung, erweiterbare Top Tracks sowie Fenster-,
  Größen-, Fokus- und Titelwechsel gezielt nachprüfen.
- **Langzeit und Performance:** Wiedergabe und Ruhezustand über längere
  Zeit, Suspend/Resume, große Bibliotheken und wiederholte Profil- und
  Rendererwechsel. CPU, GPU, VRAM und Speicher für vergleichbare Lasten
  dokumentieren.
- **Sicherheit und Paketlebenszyklus:** Abhängigkeitsadvisories, TLS-
  und Redirect-Regeln, Wallet, Logout, Trennung des geschützten Profils
  sowie Installation, Update und Deinstallation erneut prüfen.
- **Streaming:** Die tatsächlich gelieferten Formate für Min, Mid, Max
  und die 96-kHz-Grenze in Datei- und Session-Wiedergabe prüfen.
  Die praktische MP3-Prüfung im Session-Modus bleibt offen. Der
  nachfolgende Abschnitt enthält die Testanleitung.

## Playlist- und Now-Playing-Korrekturen

Der Playlist-Kopf verwendete ein flaches Steuerelement mit
`list-add-symbolic`. Eine GTK-Probe im GNOME-50-SDK bestätigte,
dass das nachträgliche Setzen der CSS-Klassen die von GTK gesetzte
Klasse `image-button` entfernte. Das System-Icon war im SDK verfügbar.
Auf dem gemeldeten Plasma-System steht die genaue Darstellung zur
praktischen Nachprüfung aus. Die Schaltfläche erhält die GTK-Klasse,
verwendet ein eigenes symbolisches Plus aus der App-Ressource und
hat eine sichtbare Frosted-Fläche. Status von Tooltip, zugänglichem
Namen und Breite nach der praktischen Sichtprüfung steht im
[Discover-Feinschliff](PHASE-4B.md#discover-feinschliff-und-playlist-übersicht).

Die Queue in Now Playing verglich zuvor auch die Wiedergabemarkierung
als Bestandteil ihres ListStore-Inhalts. Jeder Wechsel ersetzte damit
alle Einträge. Jetzt aktualisiert der Titelwechsel nur die Markierung
der zuvor und aktuell wiedergegebenen Zeile, sofern sie sichtbar sind.
Neu eingeblendete Zeilen erhalten die bestätigte Markierung beim Binden.
Die reguläre Queue behält ihre nach Eintrags-ID verwalteten Zeilen und
aktualisiert deren Status bei tatsächlichen Änderungen.

Die Frosted-Bühne verwendet beim Öffnen der Queue die volle Zielbreite
des Panels und gibt sie nach dem Ausblenden wieder frei. So bleibt
die Textbreite während des Slides konstant. Breite Fenster nutzen den
seitlichen Freiraum. Auf kleinen Fenstern wird die Bühne einmalig
an den freien Platz angepasst. Favoritenstern und Randpfeil erhalten
kräftigere Symbolfarben und eine kompakte Frosted-Fläche. Frosted
verwendet für unmarkierte Titel eine eigene Sternkontur mit voller
Deckkraft. Das im SDK geprüfte Adwaita-Symbol hat für diese Kontur eine
Deckkraft von rund 35 Prozent. Der gefüllte Stern zeigt weiterhin
gespeicherte Favoriten an.

Die GTK-Prüfung deckt alle drei Profile und Fenstergrößen von
640 × 500 bis 1920 × 1080 ab. Die Queue-Fixture mit 64 synthetischen
Titeln prüft manuellen und automatischen Titelwechsel, Scrollposition,
Auswahl, Fokus, Wiedergabemarkierung und das Ersetzen der Queue.
Die Titelmessung beobachtet Öffnen und Schließen pro Frame. Ein
Cairo-Zwischenlauf zeigte, dass die Bühnenallokation nach dem
Ausblenden einen zusätzlichen Layoutschritt brauchen kann. Seitdem
fordern die Revealer-Zustandswechsel das Layout gezielt erneut an.
Die X11-Fixture wartet auf die wiederhergestellte Endposition. Die
Discover-Prüfung wartet ebenfalls auf das errechnete Scrollziel.

Alle 33 GTK-Tests bestanden mit AT-SPI unter X11/Xvfb und headless
Wayland, zusätzlich mit Cairo-Fallback. Lokal bestanden 72
Workspace-Tests und 13 Qobuz-Tests. GitHub Actions meldete für
`dfc22c5` fünf erfolgreiche Jobs einschließlich beider Flatpak-Architekturen.
Die x86_64-Prüfung installierte das Paket und prüfte SQLite, den
Renderer-Fallback und die GTK-Fixture. Die installierte Testlaufzeit
erzeugte drei synthetische Aufnahmen und einen etwa drei Sekunden
langen GIF-Clip.
[CI-Lauf](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50162739428) ·
[x86_64-Test-Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50162739428/artifacts/17168490435) ·
[Aufnahmen und Clip](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50162739428/artifacts/17167266491)

[GTK-Prüfung](../gtk-module/QA.md#playlist--und-now-playing-korrekturen) ·
[Gemeinsame praktische Abnahme mit Phase 4B](PHASE-4B.md)

## Frosted Fusion

### Vereinfachung der Bedieneinstellungen

Farbgestaltung und Hintergrundrotation des Stands `e3ce607`
wurden auf KDE Plasma erfolgreich erprobt. **Time per rotation**
zeigt nun 1–15 Minuten und lässt sich in ganzen Minutenschritten
einstellen. Die Einstellungsdatei verwendet weiterhin Sekunden.
Die bisherigen 2, 5 und 10 Minuten, der Standardwert 10 Minuten
und der ausgeschaltete Standardzustand bleiben erhalten.
Ein Wechsel der Dauer wirkt beim nächsten Rotationsschritt.
Der aktuelle Winkel und die wiederverwendete Textur bleiben
erhalten. Bei 1 Minute je Umdrehung bewegt sich die Fläche mit
6° pro Sekunde, also rund 0,4° pro Bild bei 15 Hz. Der Test
prüft diese Schrittgröße, die langsamere 15-Minuten-Stufe,
den Übergang über 360° und die Pause bei ausgeblendetem Fenster
oder reduzierter Bewegung. Die praktische Beurteilung der
schnellsten Stufe erfolgt mit dem neuen Flatpak unter KDE.

Player und Now Playing verwenden dieselbe Auswahl mit Min
(MP3), Mid (CD Lossless, 16 Bit / 44,1 kHz) und Max (Hi-Res bis
24 Bit / 192 kHz). Unter **Playback → Advanced audio** bleibt
die individuelle 96-kHz-Grenze auswählbar. Bei einem vorhandenen
96-kHz-Wert meldet das Popup die individuelle Grenze. Die
Auswahl eines der drei Presets ersetzt sie. Der bestätigte
Grenzwert und die bekannten Streamdaten haben getrennte
Beschriftungen. Das Popup zeigt außerdem die Katalogqualität.

| Auswahl | `format_id` der Anfrage |
| --- | --- |
| Min | 5 |
| Mid | 6 |
| Individuelle 96-kHz-Grenze | 7 |
| Max | 27 |

Der Loopback-Test erfasst die tatsächlichen HTTP-Abfragen an
`file/url` (Session) und `track/getFileUrl` (Datei) mit allen
vier Werten. Er prüft die übernommenen Antwortfelder und einen
Testfall, in dem eine Max-Anfrage eine CD-Antwort erhält.
Der Dateipfad kann Codec, Bittiefe und Abtastrate aus vorhandenen
Antwortdaten ausweisen. Der Session-Pfad verifiziert FLAC beim
Entpacken des segmentierten Streams. Seine API liefert im
bestehenden Modell keine Bittiefe. Fehlende Werte bleiben leer.
Insbesondere erwartet der Session-Decoder FLAC-Segmente. Ob
der Server bei der MP3-Anfrage im Session-Modus einen nutzbaren
Stream bereitstellt, ist praktisch zu prüfen.

Neue Anfragen übernehmen die bestätigte Qualitätsgrenze. Der
Cache berücksichtigt angeforderten Wert, Backend und gemeldetes
Format. Beim Umschalten spielt der laufende Stream weiter. Ein
wartender Prefetch wird verworfen. Ein bereits vom Sink
übernommener Übergang behält seine Quelle. Die vorhandenen
automatisierten Tests prüfen den Cache-Schlüssel und das
Wiederöffnen der geschützten Qualitätskonfiguration. Der
Serverentscheid für ein reales Konto bleibt offen.

Lokal bestanden 71 Workspace-Tests, 13 Qobuz-Tests und
33 GTK-Tests unter headless Wayland mit Software-Vulkan und
aktivem AT-SPI. Die Vulkan-Fixture beobachtete die Rotation mit
der kürzesten Dauer beim Übergang über 360° und bestätigte bei
15 Minuten dieselbe Textur und den erhaltenen Winkel.

#### Qobuz-Praxisprüfung

1. Je einmal mit **Use file based streaming** aus (Session)
   und an (Datei) prüfen. Einen Hi-Res-Titel und einen CD-Titel
   bereithalten.
2. Min, Mid und Max jeweils vor einer neuen Wiedergabe desselben
   Hi-Res-Titels wählen. Nach dem Start Grenzwert, lokalen Codec,
   gemeldete Bittiefe und Abtastrate im Popup vergleichen.
   Dasselbe bei Max mit dem CD-Titel wiederholen. Fehlende
   Werte, abweichende Serverformate und Wiedergabefehler
   zusammen mit dem Streamingverfahren festhalten.
3. Während der Wiedergabe die Stufe wechseln und auf die
   fortlaufende Position und den bisherigen Stream achten.
   Den nächsten Titel starten und seine Quelle erneut prüfen.
   Den Versuch kurz vor Titelende für den Prefetch wiederholen.
4. Unter **Advanced audio** die 96-kHz-Grenze einstellen,
   Qobine vollständig beenden und neu starten. Die individuelle
   Grenze im Player prüfen, anschließend bewusst Max wählen.
   Für die Rückmeldung reichen Stufe, Formatwerte und
   beobachtetes Verhalten. Zugangsdaten und signierte URLs
   bleiben privat.

### Abschließender Feinschliff

Die korrigierten statischen Farbverläufe wurden unter KDE Plasma
praktisch abgenommen. Die Rückmeldung zur Audioqualität zeigte
eine korrekt gewählte CD-Grenze bei sichtbarer Katalogbeschriftung
mit 24 Bit / 48 kHz. Der Button nennt jetzt den bestätigten
Grenzwert als „Max“. Bekannte lokale Streamdaten stehen in der
Standardleiste und in Now Playing separat daneben. Der Compact
Player zeigt das kurze Qualitätskürzel. Tooltip und Popup enthalten
den vollständigen Grenzwert. Das Popup behält die Katalogqualität
als eigene Zeile.

Der segmentierte Qobuz-Stream liefert einen FLAC-Header, den der
vorhandene Session-Reader vor dem Abspielen geprüft und aus dem
Container extrahiert hat. Der Cache des Session-Readers enthält
dieselben FLAC-Daten. Die frühere Anzeige betrachtete allein den
MIME-Typ der äußeren Antwort. Der Player veröffentlicht FLAC für
diesen Pfad nach erfolgreicher Annahme durch den Sink. Für
direkte Dateien verwendet die Anzeige gemeldete MIME-Typen und
ignoriert Unterschiede in Großschreibung und MIME-Parameter.
Fehlende Bittiefen und Audioausgabeformate bleiben unbekannt.

Qualitätswechsel verwenden die bestehende Aktualisierung der
SQLite-Einstellung, der folgenden Streamanfragen und des
Connect-Qualitätsberichts. Noch wartendes Prefetch-Audio wird
verworfen. Ein bereits vom Sink übernommener Übergang behält
seine bisherigen Daten. Die Zuordnung des Audio-Caches verwendet
weiterhin die angeforderte Qualität, den Backendtyp und die
ursprünglichen Antwortdaten.

Der Lautstärkeregler der Standardleiste wächst schrittlos mit der
Fensterbreite. Am Fensterminimum nutzt er die kurze Einstellung.
Bei breiten Fenstern erhält er rund 132 logische Pixel. Die
eigens angeordneten Regler in Compact und Now Playing verwenden
ihre bestehenden Maße.

Die optionale Hintergrundrotation verwendet 10, 5 oder 2 Minuten
pro Umdrehung. Sie startet am gespeicherten manuellen Winkel und
ist in einem frischen Profil ausgeschaltet. Beide Frosted-Ansichten
teilen sich bei aktiver Rotation eine 640 × 640 große geditherte
RGB-Textur mit 1,17 MiB Nutzdaten. GSK normalisiert und dreht
die Farbfläche mit einer räumlichen Transformation. Die gerenderte
Fläche bleibt am Fensterrechteck abgeschnitten. Bei einer neuen
Palette wird die Textur neu erstellt. Der Frame-Callback begrenzt
Neuzeichnungen auf rund 15 pro Sekunde. Die schnellste Stufe dreht
die Farbfläche in dieser Zeit um rund 0,2° pro Bild.
Bei „Glass effects“ aus oder reduzierter Bewegung ruht der Verlauf.
Ausgeblendete und suspendierte Fenster pausieren den Callback.
Bei ausgeschalteter Rotation gilt weiterhin die statische,
geditherte 640 × 360-Textur.

In der GTK-Fixture bei 1120 × 710 logischen Pixeln meldete
headless Wayland mit Software-Vulkan nach dem Einpendeln in
je einer Sekunde 0 gegenüber 19 gezeichnete Frames und 2
gegenüber 268 CPU-Zeittakte des gesamten Prozesses
(100 Takte pro CPU-Sekunde). Die PSS-Stichproben lagen bei
587.291 und 589.263 KiB. Der Test umfasst Glasflächen und
Software-Rendering. Er liefert keine Hardware-GPU-Zeiten.
Die Rotation nutzt dieselbe Textur über die gesamte Messung.
Der GL- und Cairo-Fallback wird ebenfalls in der GTK-Fixture
geprüft.

Automatisierte Prüfungen nutzen synthetische Titel und geschützte
Profile. Reale Qobuz-Streams, Connect mit einem zweiten Gerät,
Hardware-GPU- und VRAM-Werte sowie die visuelle Endabnahme unter
KDE/KWin bleiben praktische Prüfpunkte.

### Farbgestaltung und Audioqualität

Die Aufnahme vom 16. Dezember und der Start-Screenshot zeigen
Farbstufen auch außerhalb der Covertextur. Die H.264-Aufnahme kann
Banding verstärken. Der gleiche Effekt lässt sich in verlustfreien
GTK-Pixeln des bisherigen Verlaufs nachvollziehen. In einem freien
AMOLED-Ausschnitt bei 1120 × 710 logischen Pixeln sank die mediane
horizontale Folge identischer RGB-Pixel von 26 auf 2 Pixel
(95. Perzentil 71 → 9). Verglichen wurden dieselben synthetischen
Cover- und Akzentfarben, Zeilen 254 bis 299 und Spalten 650 bis 969.
Das prüft quantisierte Plateaus im gerenderten Bild. Die genaue
Beteiligung von KWin, Display und Farbmanagement bleibt vor Ort
zu beurteilen.

- Die beiden gegenüberliegenden Farbbereiche überblenden sich über
  eine breite gekrümmte Fläche. Die Cover- und Akzentfarben werden
  getrennt gemischt, mit stärkerem Akzentanteil und mit schwächeren
  Gewichten in AMOLED. Der Hintergrundfarbwinkel ist in Appearance
  von 0 bis 360 Grad einstellbar. Reset stellt 136° wieder her.
  `appearance.ini` speichert den Wert profilübergreifend, wirksam
  ist er bei Frosted mit aktivem Glas.
- Die Fläche wird in Gleitkommapräzision berechnet und mit
  deterministischer, räumlich verteilter Rundung auf 8 Bit
  übertragen. Pro Kanal liegt die Abweichung unter einem
  8-Bit-Schritt. Beide Ansichten teilen eine 640 × 360 RGB-Textur
  mit 675 KiB Nutzdaten. GSK-Upload und Renderer-Zwischenflächen
  kommen je nach Backend hinzu. Die Berechnung läuft bei einer
  geänderten Palette, Winkel- oder Farbschemawahl. Progress,
  Queue und Fenstergröße verwenden die vorhandene Textur weiter.
  Die weichgezeichnete Covertextur bildet weiterhin ihre eigene
  Ebene in Now Playing.
- Die Qualitätsanzeige im Player öffnet eine Auswahl mit MP3, CD,
  Hi-Res bis 96 kHz und Hi-Res bis 192 kHz. Die bestätigte maximale
  Qualität stammt aus der bestehenden SQLite-Konfiguration.
  Player und Preferences übernehmen denselben bestätigten Stand.
  Bei einem anderen aktiven Ausgabegerät bleibt der lokale
  Grenzwert einstellbar. In der schmalen Original-Leiste kann
  das zusätzliche Qualitätssymbol einen früheren Umbruch auslösen.
  Der Dialog unterscheidet Katalogmetadaten und den lokalen
  Stream. Codec und vorhandene Werte des Streams stammen aus der
  tatsächlich akzeptierten Qobuz-Antwort. Die Session-Schnittstelle
  liefert im vorhandenen Modell keine verlässliche Bittiefe.
  Das Format am physischen Audioausgang und entfernte Streamdaten
  bleiben in der Anzeige als unverfügbar gekennzeichnet.
- Ein Qualitätswechsel wirkt auf neue Streamanfragen. Der laufende
  Titel spielt weiter. Noch wartendes vorgepuffertes Audio wird
  verworfen. Einen vom Sink bereits übernommenen Übergang
  verarbeitet der Player regulär. Die Cache-Zuordnung enthält die
  angeforderte Qualität, Streamingart und gemeldete Formatdaten.
  Die bisherigen Cache-Dateien bleiben der bisherigen
  Ablaufbereinigung überlassen.
- Qobuz Connect übernimmt bestätigte Änderungen in der laufenden
  Sitzung über seinen bestehenden Qualitätsbericht. Die bei
  Start publizierten LAN-Discovery-Daten werden bei einer neuen
  Registrierung aktualisiert. Der tatsächlich verfügbare Stream
  bleibt vom Katalog, Konto und Server abhängig. Serverfehler
  werden über die gemeinsame Wiedergabefehlerbehandlung angezeigt.

Eine titelspezifische Qualität benötigt eine persistente oder
ausdrücklich einmalige Zuordnung zur Queue-ID, eine Regel für
Wiederholungen, Vorpufferung und den nächsten Titel sowie eine
Connect-seitige Darstellung der Überschreibung. Qobuz bietet im
vorhandenen Clientschema Kataloghöchstwerte und eine Antwort auf
eine konkrete Streamanfrage. Daraus lässt sich keine zuverlässige
Liste aller am Konto verfügbaren Formate eines Titels ableiten.
Die titelspezifische Auswahl bleibt eine separate Erweiterung.

Die bisherige Debug-Integration benötigte für einen Winkelwechsel
unter headless Wayland mit Software-Vulkan rund 89 ms. Der isolierte
Pixelalgorithmus mit Rust-Optimierung benötigte bei 300 Winkeln und
Paletten im Median 7,8 ms (95. Perzentil 24,4 ms bei paralleler
Systemlast). GTK-Upload und Bildaufbau sind im zweiten Wert nicht
enthalten. Die GTK-Prüfung kontrolliert außerdem, dass nur eine
Textur für beide Ansichten vorliegt und die Winkelwerte 0° und 360°
denselben Hintergrund erzeugen. Ein früher OpenGL-Lauf erfasste
beim Größenwechsel das alte Albumraster. Die Test-Fixture wartet
jetzt auf den Frame, bevor sie die Spalten zählt.

Hardware-Renderer unter KWin, realer Qobuz-Streamwechsel und
Connect mit einem zweiten Gerät bleiben Teil der praktischen
Abnahme. Die automatisierten Prüfungen verwenden synthetische
Metadaten und Profile.

### Hintergrund- und Bedienungsfeinschliff

Der Vollbildtest unter KDE Plasma bestätigte beim Stand `148458c`
die adaptive Bühnenposition, Queue-Darstellung und Covergröße.
Der nun bearbeitete Lichteffekt stammt aus den radialen Farbverläufen
des gemeinsamen Fensterhintergrunds.

- Frosted mischt die getrennten Cover- und Akzentfarben in einen
  durchgehenden diagonalen Verlauf über die Fensterfläche. Die
  Endpunkte behalten die bisherigen Mischanteile von 27 und 14
  Prozent, in AMOLED 13 und 6 Prozent. Damit bleibt der Schwarzwert
  bei Glass Off erhalten und die farbige AMOLED-Fläche zurückhaltend.
  Der Verlauf reagiert auf die bestehende Farbauswahl und fügt
  keine laufende Animation hinzu. Now Playing legt weiterhin dieselbe
  weichgezeichnete 768 × 432 Covertextur darüber.
- Frosted setzt die vorhandene Discover-Pfeilgruppe links neben den
  Kategorietitel. Der Playlistfilter bleibt rechts. Classic und
  Original behalten ihre Anordnung. Scrollziele, Zustände und
  Bewegungsdauer entsprechen der vorigen Implementierung.
- GTK verarbeitet vertikales Scrollen über einem horizontalen
  Scrollbar-Regler sonst entlang der Achse des Reglers. Discover
  leitet vertikal dominierende Eingaben in der Capture-Phase an die
  vertikale Seitenposition weiter. Horizontale Gesten und
  Umschalt+Mausrad bleiben bei GTK. Der Eingriff betrifft nur die
  horizontalen Discover-Scrollleisten. Drag, Pfeile und Tastatur
  verwenden weiterhin die bestehenden Steuerelemente.
- `artist/page` liefert `top_tracks` als geordnete Liste. Der
  bestehende Aufruf und der Mapper begrenzen sie nicht. Für Top
  Tracks ist in dieser Schnittstelle keine Pagination vorgesehen.
  Ein Abruf ohne Konto lieferte HTTP 401. Die tatsächliche
  Antwortlänge und eine mögliche Obergrenze des Dienstes bleiben
  ohne Sitzung unbestätigt. Das GTK-
  Detail zeigt bis zu zehn Einträge und blendet weitere in
  Zehnerschritten bis zu 100 sichtbaren Titeln ein. „Show less“
  reduziert auf zehn. Beide Aktionen arbeiten auf der vorhandenen
  Antwort. Die Zeilen behalten die Qobuz-Reihenfolge, den
  ursprünglichen Wiedergabeindex und die bestehende Queue-Aktion.


Die GTK-Fixture vergleicht die getrennte Wirkung von Cover- und
Akzentwechseln im gerenderten Verlauf sowie die dunklere AMOLED-
Mischung. Unter Xvfb blieb der Zeiger während echter Mausradereignisse
stehen, bis die Leiste darunter lag. Dann scrollte die Seite weiter,
während Umschalt+Mausrad die Kategorie bewegte. Mit synthetischen
Antworten aus sieben und 23 Titeln prüft die Fixture das Ausblenden
der Aktion, die Schritte 10 → 20 → 23 → 10, den Wiedergabeindex und
die Track-ID beim Einreihen des letzten Titels. Farbwahrnehmung,
Touchpad-Gesten und reale Qobuz-Künstlerdaten bleiben Punkte der
praktischen Abnahme.

### Abschließende Detailkorrekturen

Die praktische Prüfung von `8e22f9b` zeigte beim Öffnen der Floating
Queue einen Versatz von etwa 160 Bildpixeln und eine leichte Änderung
der Covergröße. Die Aufnahme zeigte außerdem einen kreisförmigen Saum
im Now-Playing-Hintergrund und angeschnittene Karten nach Pfeilklicks
in Discover. Das übrige Frosted-Layout wurde positiv bewertet.

- Die äußere Bühnenallokation orientiert sich am vollständigen Fenster.
  Die tatsächliche Breite des Queue-Revealers setzt die rechte Grenze
  der inneren Spalten. Die Spalten verwenden den sichtbaren Platzbedarf
  der Metadaten bis zu einer begrenzten Umbruchbreite. Breite und Abstand
  der Textspalte geben zuerst nach. Falls nötig nutzt die Bühne Platz
  links und verkleinert bei schmalen Fenstern das Cover. Die Position
  des unabhängigen Players bleibt stabil. Temporäres Öffnen und Pin
  greifen auf dieselbe Geometrie zu.
- Die alte quadratische Textur mit radialer Maske wird durch eine
  weichgezeichnete Querformatkomposition ersetzt. Horizontale und vertikale
  Alphaverläufe mit asymmetrischen Übergängen mischen das erkennbare
  Covermotiv großflächig in den Fenstergrund. Das Motiv behält sein
  Seitenverhältnis. Der PNG-Vergleich dient der Beurteilung farbiger
  Übergänge unabhängig von der H.264-Kompression.
- Discover blättert entlang tatsächlich zugeteilter Kartenkanten. Am
  Listenende wird die letzte Karte vollständig erreichbar, auch wenn
  links eine Karte angeschnitten bleibt. Normal und Enhanced erlauben
  einen Übergang von 180 ms, sofern GTK Systemanimationen zulässt.
  Direkte Scrollinteraktion bleibt bei GTK. Beide Queue-Darstellungen
  nutzen in Frosted dasselbe Wiedergabesymbol. Die reguläre Queue setzt
  die Auswahl bei einem Titelwechsel nicht erneut auf den aktuellen
  Titel. Der Randpfeil benennt und bedient den tatsächlichen Queue-Zustand.

Die Blur-Ableitung bleibt auf eine sichtbare Textur begrenzt. Die Größe
steigt von 320 × 320 auf 768 × 432 Pixel. Rechnerisch erhöht sich der
unverdichtete RGBA-Inhalt von 0,39 auf 1,27 MiB (+0,88 MiB). Das ist
keine Messung des GPU-Speichers oder temporärer Renderziele. Austausch
des Covers, Glasabschaltung und Unmap lösen Aktualisierung oder Freigabe
aus. Progress-Updates lassen die abgeleitete Textur unverändert.

An der GTK-Fixture mit X11/Xvfb und Software-OpenGL wurden jeweils
die linke Coverkante und die sichtbare quadratische Coverbreite
gemessen. Der Kurztext „Along the Harbor“ blieb für den Vergleich
derselbe, die Fensterdekoration zog von beiden angeforderten Maßen
jeweils zehn Pixel ab.

| GTK-Innenfläche | `8e22f9b` Cover-x und Breite, geschlossen → offen | Detailkorrektur, geschlossen → offen |
| --- | --- | --- |
| 630 × 490 | x 16 → 16, Breite 267 → 132 | x 16 → 16, Breite 287 → 154 |
| 1110 × 700 | x 35 → 16, Breite 468 → 372 | x 43 → 43, Breite 474 → 474 |
| 1526 × 854 | x 220 → 101, Breite 483 → 480 | x 205 → 205, Breite 485 → 485 |
| 1910 × 1070 | x 352 → 311, Breite 540 → 533 | x 327 → 327, Breite 548 → 548 |

Beim Schließen erreicht das Cover wieder seine Ausgangsgeometrie.
Die Fixture erfasst einzelne GTK-Frames beider Übergänge und prüft
auch lange Metadaten, Hover, Pin, Fokus und den separaten Player.
Ein erster Durchlauf mit parallel belasteten Software-Renderern lief
in eine zu frühe Prüfung des geschlossenen Panels. Die Fixture wartet
auf den vollständigen Zustandswechsel des Revealers.
Die Werte sind logische Pixel. Die 160 Pixel aus der Praxisaufnahme
sind Bildpixel. 1526 × 854 erfasst hier die Inhaltsfläche eines
angeforderten 1536 × 864 Fensters als Annäherung an die logischen
Maße eines 1080p-Desktops bei 125 Prozent.

Die Ableitung wurde in derselben OpenGL-Fixture mit 15 synthetischen
Coverwechseln gemessen, ohne die Erzeugung der Eingabebilder. Die
mediane synchrone Laufzeit stieg von rund 6,1 auf 23,5 ms
(4,97–7,22 bzw. 19,48–34,64 ms). Die Verläufe teilen sich eine
wiederverwendete neutrale 128 × 72 Alpha-Textur von etwa 9 KiB, damit
pro Cover nur eine Maskenkomposition nötig ist. Die gemessene
Mehrarbeit fällt beim Coverwechsel an. Der Test prüft die
Wiederverwendung bei Wiedergabefortschritt und die Freigabe bei
Glass Off sowie beim Verlassen von Now Playing.

Der kurz schwarze Bereich auf dem Desktop nach Verlassen des Vollbilds
bleibt eine offene KWin-Beobachtung. Die bisherige Zuordnung zu
Anwendung, KWin oder Bildschirmaufnahme ist unklar. Fraktionale
KWin-Skalierung und GPU-Last unter realer Wiedergabe bleiben
Praxistests. Phase 5A bleibt bis zur ausdrücklichen Abnahme offen.
Classic bleibt Standard.

### Abschließende UI/UX-Verfeinerung

Die Videoanalyse bestätigte das Floating-Dock, die stabile Abfolge von
globaler Suche und lokalen Filtern sowie den farblichen Bezug zur
Wiedergabe. Die Korrekturen konzentrieren sich auf Queue, Vollbild und
erkennbare Bedienzustände. Classic bleibt Standard. Die praktische
Endabnahme unter KDE Plasma und Wayland steht aus.

- Die Floating Queue heißt „Queue“. Laufende Wiedergabe erhält ein
  kompaktes Symbol, eine Akzentkante und eine zugängliche Beschriftung.
  Auswahl, Hover und sichtbarer Tastaturfokus haben eigene Zustände.
  Die Reihenfolge und der aktuelle Eintrag stammen weiterhin aus dem
  gemeinsamen Wiedergabemodell. Beim Wechsel der Queue-ID setzt die GTK-
  Oberfläche die Zeitleiste mit den Metadaten zurück. Ladezeit und Timing
  unter einer realen langsamen Qobuz-Verbindung bleiben praktische Prüfpunkte.
- Die Bühne nutzt den seitlichen Freiraum bis zur Queue. Bei engerem
  Platz verschiebt oder verkleinert die Allokation die Bühne nur so
  weit, wie der aktuelle Queue-Platz es erfordert. Die Coverhöhe
  bestimmt weiterhin die vertikale Zentrierung. Hover, Schließfrist,
  Pin und der verblassende Player verwenden die bestehenden Zustände.
- Der Ansichtswechsel folgt GTKs bestätigtem Vollbildstatus. Ein
  erneuter Unfullscreen-Aufruf nach dem ersten Frame deckt den
  bereits bekannten Fall früher Abmeldung oder Rückkehr ab.
  Der Test mit Weston und X11 prüft Rückkehr und Fokus. Die sichtbare
  Präsentation der Zwischenframes unter KWin bleibt Gegenstand der Abnahme.
- Frosted verwendet getönte Primär- und Sekundäraktionen in Bibliothek und
  Detailköpfen. Die Detailnavigation zeigt Zurück vor der Wortmarke.
  Für fehlende Porträts werden lokal Initialen und eine begrenzte Palette
  aus der Künstler-ID verwendet. Discover ergänzt bei überlaufenden
  Reihen bedienbare Pfeile. Lokale Filter erhalten ein Trichtersymbol.
  Der Frosted-Player zeigt den Interpreten vor Album bzw. Sammlung.
  Der Player behält seine festen Transportpositionen.
- Die vorhandenen sechs Einstellungskategorien bleiben erhalten. Die
  GTK-Prüfung prüft ihre Darstellung und die allgemeinen Aktionen am
  Bedienminimum. Sprachwahl und Organisation sind für 5D vorgemerkt.
  Die Vorschau typisierter Parameter bleibt Teil des externen Editors in 5B.

[Prüfanleitung](../gtk-module/QA.md#abschließende-uiux-verfeinerung)
und [GitHub Actions](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks).

### Bühnenzentrierung und adaptive Proportionen

Die KDE-Praxisaufnahmen zu `d8e92b2` zeigten eine zu hoch angeordnete
Bühne und viel freien Raum unter dem Cover. Dieser Stand richtete die
gesamte Zeile am oberen Rand aus, um sie gegen wechselnde Titellängen
zu stabilisieren. Die Zentrierung orientiert sich wieder an `3fa8a78`.
Die Coverhöhe bestimmt die Zeilenhöhe. Der Metadatenbereich hat einen
eigenen Scrollbereich, sodass die Höhe des Titels die Coverposition
auch mit eingeblendeter Queue nicht beeinflusst.

| Bereich | Adaptive Grenze |
| --- | --- |
| Frosted-Standarddock | 11,3 Prozent der verfügbaren Split-View-Breite, begrenzt auf 152–192 logische Einheiten |
| Kompaktdock | Höchstens 56 logische Einheiten |
| Favorite Tracks und Queue im Arbeitsbereich | Zentrierte gemeinsame Pane für Kopf, Filter und Liste, ab 1.200 logischen Pixeln weich auf höchstens 1.360 begrenzt |
| Album- und Künstlerraster | Verfügbare Pane-Breite entsprechend dem vorhandenen Raster |
| Now Playing | Bei mindestens 1.560 × 820 logischen Pixeln wachsen Bühne, Cover und Queue moderat |
| Bühne, Cover und sichtbare Queue | Normal höchstens 1.270, 486 und 270 logische Pixel, groß höchstens 1.420, 560 und 310 |
| Metadaten | Beginn bei 30 Prozent der Coverhöhe, mit eigener vertikaler Scrollfläche |
| Floating Player | Höchstens 900 logische Pixel in eigener Zeile |

Hover, Idle, Pin und explizites Schließen verwenden die bestätigte
Interaktionslogik. Die KDE-Aufnahmen dienten als geometrische
Referenz. Der Einfluss von Spectacle auf den Fokus und die
Glaswirkung bleibt ein separater Hardware-Praxistest. Der visuelle
Layout-Editor ist als eigenständige Anwendung eingeordnet.

Die Wayland-Prüfung mit AT-SPI misst bei 1.120 und 1.920 logischen
Pixeln Fensterbreite 940 und 1.360 Pixel für die Listenpane.
Das sichtbare Standarddock misst dabei 138 und 178 Pixel.
Das Cover wächst in der großen Ansicht von 470 auf 548 Pixel.
Die breite Queue misst 310 Pixel. Der Test vergleicht dieselben
Ankerpunkte mit kurzen und langen Titeln, prüft die scrollbaren
Metadaten bei sichtbarer Queue am Bedienminimum und registriert
keine Root-Wechsel bei den Größenänderungen.

[GitHub Actions](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

### Interaktionskorrekturen und Materialstabilität

Dieser Abschnitt dokumentiert die Interaktionskorrekturen bis `d8e92b2`.

Ausgangspunkt ist `3fa8a78`. Im Praxistest verschob die Titellänge die
Bühne, der Mausfokus hielt den Player sichtbar und die Queue überdeckte
Metadaten. Die Glaswirkung änderte sich bei Fensterfokusverlust. In den
Preferences war die untere Navigation zu schwach hervorgehoben.

Die Bühne verwendet zwei gleichmäßig belegte GTK-Spalten mit festen
oberen Ankerpunkten. Ausschlaggebend ist die verfügbare Breite.
Titel umbrechen in der Metadatenspalte und bleiben vertikal scrollbar.
Die Queue reserviert rechts eigene Breite, während der Player unabhängig
davon zentriert bleibt. Das Cover behält seine Maske und die Bühne
behält die aus dem Cover abgeleitete Farbgebung. Die zusätzliche
Beschriftung oberhalb des Titels entfällt. Der inaktive Favorit ist
schlichter dargestellt.

GTK kann den Widget-Fokus und seinen sichtbaren Fokuszustand nach einem
Mausklick behalten. Die Bühne erfasst Zeiger- und Tastatureingaben über
GTK-Controller und prüft zusätzlich das tatsächlich fokussierte Widget.
Der Player wertet Tastaturfokus, Hover, gedrückte Bedienelemente,
Regleränderungen und das geöffnete Ausgabemenü aus. Ein einziger
CSS-Zustand blendet Material und Bedienelemente ein. Außerhalb der
Interaktion beginnt nach zwei Sekunden die Rückkehr zum Idle-Zustand.
Ein Klick auf den Queue-Hinweis überträgt den Fokus nur bei
Tastaturbedienung. Hover, Interaktion und Pin halten das Panel offen.
Nach dem Verlassen schließt es nach 800 ms. Eine explizite Aktivierung
ohne Hover gewährt zwei Sekunden zum Weiterbedienen. Nach Escape oder
Schließen muss der Zeiger den Bereich verlassen, bevor Hover ihn
erneut öffnen kann. Die Queue verwendet dieselbe virtuelle Liste wie
der bisherige Popover. Ihr Material ist dezenter. Songtitel, Interpret
und Laufzeit haben getrennte Schriftstile. Die Laufzeit behält ihren
Platz auch bei gekürzten Interpretennamen. Der laufende Titel erhält
eine Akzentkante.
[GTK-Fokuszustand](https://docs.gtk.org/gtk4/method.Window.get_focus_visible.html)

Das GTK-Flag `:backdrop` ändert die Text- und Steuerelementdarstellung.
Frosted verwendet dafür dieselben lesbaren Materialfarben. Die
Auswahl der nativen Filter bleibt an den Renderer gebunden. Bei
fehlender Unterstützung bleibt das deckende Material verfügbar.
Die Pixelprüfung verwendet synthetische Streifen hinter dem
Bibliothekskopf und schaltet den GTK-Backdrop-Zustand gezielt um.
Damit lässt sich die Anwendungskomposition isolieren. Die praktische
Prüfung unter KWin mit Spectacle und Hardwarebeschleunigung steht aus.

Die sechs Preferences-Kategorien bleiben zugänglich, legen mehr
Gewicht auf die aktive Registerkarte und sind optisch vom Inhalt
getrennt. Das Kontosymbol in Frosteds globalem Kopf entfällt. Der
Kontozugriff bleibt unter General. Das Dock zeigt „Favorites“,
während Tooltip und zugänglicher Name „Favorite Tracks“ lauten.
Discover verwendet bei Bedarf einen zweizeiligen Albumtitel und
gerundete Playlistbanner. Der Sichtbarkeitstest prüft das erste Cover
am horizontalen Scrollursprung und bei versetzter Scrollposition.
Eine einheitliche Lokalisierung bleibt ein eigener späterer Arbeitspunkt.
[Libadwaita ViewSwitcherBar](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.ViewSwitcherBar.html)

**Prüfung.** 69 Workspace-Tests und zwölf separate Qobuz-Tests liefen
lokal erfolgreich. Zwei optionale Workspace-Tests bleiben deaktiviert.
In headless Weston mit Software-Vulkan lagen die Streifenkontraste des
Bibliothekskopfs mit und ohne Backdrop jeweils bei 4,07. Die ungefilterte
Referenz lag bei 16,57. Der Test verwendete Controller-Ereignisse für
Mausmodus, Tastaturmodus, Hover und Escape sowie GTK-Aktionen für
Warteschlange und Pin. Das Testpaket und die sechs Aufnahmen aus
seiner installierten Laufzeit stehen im CI-Lauf des Draft-PR.
[GitHub Actions](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

### Bedienkonsistenz und Immersive Now Playing

Dieser Abschnitt dokumentiert die Einführung der Bühne bis `3fa8a78`.

In Frosted gehören der Discover-Titel und der Genre-Selektor zum
fixierten Bibliothekskopf. Redaktionelle Überschriften bleiben Teil
des Scrollinhalts. Der Profilwechsel kann die bestehende Werkzeugzeile
zwischen Seite und gemeinsamem Kopf versetzen. Normales Scrollen und
Resize behalten die Widget-Hierarchie bei.

Die nativen Preferences bieten General, Appearance, Layout, Playback,
Storage und Graphics. Der allgemeine Bereich umfasst die bisherigen
Anwendungsaktionen und das Konto. Rendererwahl und aktiver Renderer
haben eine eigene Seite. Das Reorganisieren der Gruppen verwendet
die bestehenden Modelle, Zugriffsprüfungen und gespeicherten Schlüssel.

Now Playing behält scharfes Cover, Covermaske und gegliederte Metadaten.
Favorit steht beim Titel. Die untere Leiste ist mit AdwClamp auf
900 logische Pixel begrenzt. Die Lautstärke steht links, Shuffle,
Transport und Repeat mit Zeitleiste in der Mitte, Ausgabe und Queue
rechts. Die Leiste nutzt PlaybackModes und die vorhandenen Regler
und Transportaktionen. Die Materialebene ist im Leerlauf
vollständig transparent. Bedienelemente behalten 63 Prozent Deckkraft.
Hover, Fokus, Bedienung und offene Ausgabemenüs halten die aktive
Darstellung. Nach Ende der Bedienung blendet die Leiste nach zwei
Sekunden aus. Die Materialebene benötigt keinen Backdrop-Filter.

Die Queue öffnet sich rechts über dem scrollenden Bühnenbereich.
Der Player bleibt auf einer eigenen Zeile erreichbar. Der Randhinweis
reagiert nach 250 ms auf Hover. Nach 800 ms ohne Hover oder Fokus
schließt die Queue, sofern sie ungepinnt ist. Das Queue-Symbol und
der Randhinweis sind auch bedienbare Schaltflächen. Escape schließt
eine sichtbare ungepinnte Queue vor dem Verlassen von Now Playing.
Bei kleinen Fenstern erhält die Liste ihre Breite als Überlagerung.
Die Queue verwendet dieselbe virtuelle Liste und denselben
Wiedergabepfad wie der bisherige Popover. Dauer und Interpret stehen
unter dem Titel. Die Queue-Kopfzeile enthält die vorhandenen
Wiedergabemodi einschließlich Reshuffle.

GTK-Revealer kombiniert Schieben und Verblassen bei der Queue.
Bei Reduced und Off sowie bei deaktivierten Systemanimationen
erfolgt der Zustandswechsel ohne Bewegung. Native Unschärfe ist
auf die sichtbare Queue beschränkt. Der Fallback zeigt eine
deckende Fläche. Die verzögerten Zustandswechsel verwenden
einmalige GLib-Quellen, die beim Ausblenden abgeräumt werden.

**Prüfung.** Im Software-Rendering wurden bei einer ruhenden Bühne
nach Ende der Übergänge null Frames in 500 ms gemessen. Der
Profilupdate-Test bestätigte den Offline-Start, SQLite 3.54.0 und
den Erhalt der Einstellungen und verschlüsselten Datensätze.
Die GTK-Regression wartet auf einen gezeichneten Frame, bevor sie
nach einem Profilwechsel Player- und Headermaße vergleicht. Am
Bedienminimum prüft sie auch die Queue mit Glass Off und Reduced.
Die sechs Motive zeigen den fixierten Discover-Kopf
nach Scrollen, die Layout-Kategorie der Preferences, den ruhenden
und fokussierten Player, die eingeblendete Queue sowie die Bühne
am Bedienminimum. Hardware-GPU, Touchgeräte und der Fokuswechsel
mit Spectacle unter KWin bleiben Praxistests.

### Designsystem und Proportionen

Der Vergleich mit `ba62607` verwendet dieselbe synthetische Albumseite
mit Standardnavigation und Standardplayer. Beide Aufnahmen entstanden in
headless Weston mit Software-Vulkan und AT-SPI bei 1260 × 770 logischen
Pixeln. Gemessen wurden GTK-Allokationen und die Pango-Höhe der Titelzeile.

| Element | `ba62607` | Überarbeitung |
| --- | ---: | ---: |
| Standard-Dock, Breite | 176 | 138 |
| Detailcover, Breite | 246 | 208 |
| Albumtitel, Zeilenhöhe | 49 | 37 |
| Standardplayer, Höhe | 94 | 66 |
| Titellistenzeile ohne Cover | 56 | 42 |

Die gemessene Playerfläche belegt 8,6 Prozent der Fensterhöhe und liegt
damit nahe am Editorial-Entwurf. Das kleinere Cover gibt in der
Testansicht Platz für sechs statt fünf sichtbare Titel. Die
Albumspalte blieb bei beiden Aufnahmen sichtbar. Die Schwelle für ihre
Anzeige gilt weiterhin für die Inhaltsbreite nach Abzug des Docks.

**Gestaltung.** Das Editorial-Raster bleibt mit oben ausgerichtetem Dock
und Albumspalte erkennbar. Schriftgewichte, Abstände und Rundungen folgen
einer feineren Abstufung. Im Standard-Dock können Beschriftungen auf
zwei Zeilen umbrechen. Filter und Sortierung stehen kompakt
am Inhaltsanfang. Die Albumüberschrift kann bis zu drei Zeilen belegen.
Ein längerer Titel bleibt im Tooltip zugänglich. Die Albuminformationen
sind bei geringer Breite über More info erreichbar. Playlistnamen werden
wortweise umgebrochen und am Ende gekürzt, falls der Platz knapp wird.
Die vordefinierten Zeilen- und Covergrößen bleiben verfügbar.

Die Auswahl in Tracklisten verwendet eine dezente Flächentönung. Der
laufende Titel erhält zusätzlich eine Akzentkante. Im breiten Player
bleiben die Transportpositionen bei Metadatenwechsel stabil. In Now
Playing wurden Favorit und Queue vom Kopf links in die gemeinsame
untere Leiste versetzt. Der Transport liegt in der Mitte. Lange Titel
haben einen vollständigen Zeilenumbruch und können bei knappem Platz
mit dem Inhalt gescrollt werden. Der scharfe Vordergrund und das
maskierte Bühnenmotiv bleiben erhalten. Die Queue öffnet sich als Popover.

**Material.** Coverfarbe und wirksame Akzentfarbe werden in eigenen
weichen Verläufen mit begrenzten Farbanteilen über der Grundfläche
gemischt. AMOLED verwendet geringere Beiträge. Glasintensität steuert
weiterhin Tönung, Lichtkante, Reflexion und Bühnenmotiv. Die
Hintergrundmischung verwendet davon unabhängige Werte. Native
Blur-Flächen, deckender Fallback, Überlagerungen und Scrollgrenzen
bleiben erhalten. Die GTK-Prüfung umfasst den Backdrop-Zustand und
Farbmotive mit unterschiedlichen Helligkeiten und Farbsättigungen.
Das Spectacle-Verhalten unter KWin bleibt Gegenstand der Praxisprüfung.

**Prüfung.** Die Favoriten verwenden weiterhin virtualisierte Zeilen.
Bild- und Metadaten-Caches, Profildaten und Wiedergabewege behalten ihre
bisherige Architektur. Im isolierten lokalen Flatpak-Update blieben
die Einstellungen und verschlüsselten Datensätze unverändert.
Frische und bestehende synthetische Profile starteten offline.
Die SQLite-Integritätsprüfung mit 3.54.0 war erfolgreich.
Die Aufnahmen zeigen Discover, Alben mit
Standardnavigation, Favoriten, die vermessene Albumseite, Now Playing
mit langem Titel und die Suche bei 640 × 500. Die visuelle Abnahme, GPU-Messungen und der Fokuswechsel
unter realem KWin bleiben Praxistests.

### Layoutüberarbeitung nach `da020ea`

Die Nutzerprüfung bestätigte Unschärfe am aktiven Fenster. Aufnahmen mit
Spectacle zeigten teilweise deutlichere Motive hinter Glas. Das Handyfoto
des aktiven Fensters erlaubt daraus keinen Rückschluss auf einen
Layoutfehler. Der automatisierte Test vergleicht den Clientbereich mit
aktivem GTK-Backdrop-Filter und mit abgeschaltetem Filter. Er prüft auch
den gemappten Kopf, die Playerfläche und den wirksamen Rendererzustand
mit gesetztem GTK-Backdrop-Flag. Das Verhalten von Spectacle und KWin bei
echtem Fokuswechsel gehört zur praktischen Abnahme.

| Konzeptmerkmal | Umsetzung und Abweichung |
| --- | --- |
| Editorial · Fensterkopf und Dock | Flache native Kopfzeile mit Wellensymbol, differenziertem Schriftgewicht für Qobine und Plasma, zentrierter Suche und zurückhaltenden Aktionen. Der Header filtert `menu` und `icon` aus seinem nativen Layout und belässt die übrigen Fensteraktionen in der Systemreihenfolge. Das Dock steht nun am Anfang der Inhaltsfläche und enthält die sechs Musikbereiche, mit demselben Auswahlmodell und bei Bedarf scrollbar. |
| Editorial · Bibliothek | Eigene Titelzeile über Filter, Sortierung und Aktionen. Discover behält die redaktionellen Abschnitte. Porträts, Cover und Playlistkarten verwenden dieselben Größenoptionen. Dezente Trennlinien und dichteres automatisches Zeilenmaß unterstützen die Inhaltspriorität. |
| Editorial · Albumdetail | Cover und Metadaten stehen auf einer gemeinsamen Zeile mit größerer Titeltypografie. Albumdaten stehen ab 890 sp Inhaltsbreite neben den Titeln. Aus dem vorhandenen Modell stammen Veröffentlichungsjahr, Label und Katalogqualität. Leere Felder entfallen. Auf engem Raum zeigt More info dieselben Daten. Künstler und Playlist verwenden den gemeinsamen Detailkopf. |
| Editorial · Floating Player | Die Leiste läuft bis auf den umlaufenden Rand über die Fensterbreite. Gleich breit bemessene Seiten halten den Transport im breiten Standardlayout mittig. Rechts stehen Katalogqualität, Lautstärke und Aktionen. Die Zeitleiste sitzt unter dem Transport. Bei wenig Platz kann die Bediengruppe umbrechen. Compact verwendet kleinere Elemente. |
| Bühne · Now Playing | Größeres Cover, Titel und Künstler bilden die Bühne. Die weich maskierte Covertextur bleibt erkennbar. Transport, Zeitleiste und Ausgabeaktionen sitzen zusammen in einer unteren Glasleiste. Die View nutzt die vorhandenen Player-Widgets. Der Queue-Popover bleibt der Einstieg zur Warteschlange. Eine zusätzliche Spalte würde die Bühne am Bedienminimum weiter einengen und mehr Fokuspfade benötigen. |

Die sechs CI-Motive zeigen Discover, Alben, Favoriten in Light ohne Glas,
Albumdetails mit der Zusatzspalte, Now Playing und die Suche bei
640 × 500. Das synthetische Cover der Editorial- und Bühne-Entwürfe
dient als gemeinsames Vergleichsmotiv. Im direkten visuellen Vergleich
entsprechen Ausrichtung von Dock, Cover, Metadatenspalte und Player dem
Editorial-Raster. Detailtitel dürfen je nach Text und Breite in einer
Zeile bleiben. Now Playing setzt die untere Steuerung aus Bühne um und
behält den Referenzcharakter durch das scharfe Cover vor der maskierten
Textur. Materiallichtkanten und der Blur unter Scrollflächen bleiben
sichtbar. Die große Untergrundfärbung ist schwächer.

**Preferences → General** enthält die bisherigen Aktionen des
Frosted-Dockmenüs und die Schließoption. Standard bleibt **Keep playing
in background**. **Quit application** sendet dasselbe Exit-Ereignis wie
Ctrl+Q. Der optionale Schlüssel `[General] quit-on-close` wird im
vorhandenen geschützten `appearance.ini` atomar gespeichert. Beide
Wege behalten gespeicherte Anmeldedaten. Sammlung bleibt eine mögliche
spätere Layoutvariante.

**Nachweis.** Der GTK-Test prüft das Weglassen des nativen Icons bei
synthetischer KDE-Dekorationsreihenfolge, Position und Scrollbarkeit des
Docks, die sichtbare Albumspalte beim Größenwechsel, die Preferences-Aktionen
und beide Schließpfade. Die CI baut die Pakete für beide Linux-Architekturen.
Die sechs Aufnahmen werden im getrennten Artefakt des installierten
x86_64-Testpakets erzeugt. Software-Fallback und KWin-Hardwareprüfung
sind in der [GTK-QA](../gtk-module/QA.md#frosted-fusion) beschrieben.

## Frosted Fusion vor der Layoutüberarbeitung

Auf Basis von `f0f0395` führt das bestehende Profil `frosted` die
[Designstudie](design-concepts/frosted-fusion/) fort. Fusion ist der
interne Arbeitsname. Classic bleibt Standard. Die praktische Abnahme
unter KDE Plasma und Wayland steht aus.

**Editorial.** Eine fensterbreite AdwHeaderBar verbindet das eigene
Wellensymbol und den App-Namen mit Search Qobuz (maximal 410 logische
Pixel), Konto, Preferences und nativen Fensteraktionen. Beim Navigieren
wechselt der sichtbare Suchbereich im Stack. Nur der Wechsel zwischen
Kopflayouts versetzt die Eingabefelder. Filter, Sortierung und
Wiedergabeaktionen stehen beim jeweiligen Inhalt. Discover und die
Suchergebnisse tragen ihre Gruppen direkt in der Seite. Das feste Dock
bleibt scrollbar. Die globale Leiste liegt außerhalb des Scrollbereichs.
Die lokalen Werkzeuge und der Floating Player filtern den unter ihnen
scrollenden Inhalt. Das spart eine zusätzliche fensterbreite Filterebene.
Glass Off und der deckende Fallback bleiben verfügbar.

Cover, Objektart, Titel und Aktionen bilden den Detailkopf. Bei knappem
Platz verwendet Frosted kleinere Titel und ein Cover mit 108 statt 214
logischen Pixeln Mindestmaß. Entscheidend sind 680 sp Platz neben dem
Dock. Ein lokaler AdwBreakpoint ändert nur eine CSS-Klasse. Bei einem
langen Playlistnamen ragte Shuffle Play im X11-Versuch über den
Fensterrand. Der Test prüft deshalb Umbruch, Lage der Aktion und
Widget-Root beim Verkleinern. Albuminformationen bleiben über More info
erreichbar. Eine dauerhafte Zusatzspalte würde die Titelliste verkürzen.

**Bühne.** Now Playing gewichtet den Titel stärker und reduziert die
Umrandungen der Steuerung. Die 320-Pixel-Maske, das scharfe Vordergrundcover,
die getönten Aktionen und der Lauftext mit Rücklauf im regulären Player
bleiben erhalten. Die Queue öffnet sich weiterhin als Popover. Eine
zusätzliche Spalte bräuchte eine weitere Einbindung der Liste mit eigener
Fokus- und Größenlogik. Auch **Sammlung** mit parallelem Inspektor bleibt
eine Option für eine spätere Freigabe des Layout-Editors.

**Prüfung.** 69 Workspace-Tests und 12 Qobuz-Unit-Tests bestanden.
Die separate Disconnect-TLS-Umgebung und der optionale Cache-Benchmark
blieben ausgelassen. Clippy für GTK und den übrigen Workspace sowie der
isolierte Renderer-Neustart mit Rücksetzung und SQLite 3.54.0 bestanden.
Die Virtualisierung der Favoriten, Cachegrenzen und die ereignisbasierte
Coververarbeitung bleiben unverändert. Vier eigene Motive der Studie
sind ausschließlich im GTK-Testprogramm eingebettet.

Unter headless Weston mit AT-SPI und Software-Vulkan überschritten
einzelne Übergänge zunächst die dreisekündige Testfrist. Die Detailprüfung
wartet begrenzt auf das tatsächliche Shown-Signal (Album im Folgelauf
3,72 s). Die Suche bestand separat mit unveränderter Frist. Beim Resize
blieben die beobachteten Widgets eingehängt. Der Kontrast der Teststreifen
sank im lokalen Titelbereich von 18,27 auf 0,52 und im Player von 13,62
auf 2,72. Das prüft die Weichzeichnung im gerenderten Bild. Fraktionale
Skalierung, echte Wiedergabe, NVIDIA-Treiber, VRAM und das Verhalten unter
KWin bleiben praktisch zu prüfen. Die sechs Motive der CI sind in der
[GTK-QA](../gtk-module/QA.md#frosted-fusion) beschrieben.

**Messgrenzen und Nachprüfung.** Unter X11 erfasste der Pixeltest mit
Cairo und OpenGL an einer einzelnen Pixelreihe die Fensterdekoration.
Der Test zeichnet nun den vollständigen Clientbereich in den Koordinaten
der gemessenen Widgets auf. Grenzwert und Material sind unverändert.
Je 28 GTK-Tests bestanden mit Xvfb/Cairo und Weston/Vulkan mit AT-SPI.
Im separaten OpenGL-Softwaretest mit 1.200 Alben betrugen die
Scrollintervalle (Median / 95. Perzentil) für Classic 117 / 161 ms,
Frosted ohne Glas 121 / 167 ms und bei hoher Intensität 167 / 262 ms.
In zwei Sekunden Stillstand wurden jeweils null Frames gemessen.
Der Prozess lag bei etwa 511–514 MiB RSS. Diese kurzen Cloud-Messungen
mit parallelem Paketbau sind kein Leistungsnachweis für Desktop-GPUs.

Ein isoliertes lokales Testpaket mit dem neuen GTK-Binary startete
offline mit frischem und aktualisiertem synthetischem Profil.
SQLite-Integrität und Prüfsummen von Einstellungen und beiden
verschlüsselten Datensätzen blieben erhalten. Der separate Updateversuch
meldete einen fehlenden Barrierefreiheitsbus im Container. Die
Displaytests nutzen eine eigene geprüfte AT-SPI-Sitzung.

### Bisherige Entwicklungsstände

[Gemeinsamer Frosted-Header und Lauftext](#gemeinsamer-frosted-header-und-lauftext)
[Zwischenprüfung und Stabilisierung](PHASE-5A-STABILITY.md)
[Speicheranalyse vor Phase 5B](PHASE-5A-MEMORY.md)
[Gestalterischer Feinschliff](#gestalterischer-feinschliff)

Classic bleibt der Standard. Frosted ist als zukünftiger Standard für
Neuinstallationen nach ausdrücklicher Freigabe vorgesehen. Gespeicherte
Profil- und Darstellungspräferenzen behalten Vorrang.

## Gemeinsamer Frosted-Header und Lauftext

Historischer Kopfaufbau vor Fusion. Der Lauftext gilt weiterhin.

Nach dem Praxistest von `8d1c0e5` ersetzt Frosted die isolierten
Blur-Flächen und den dunklen oberen Randverlauf durch einen gemeinsamen
Toolbar-Container. Ein GTK-Backdrop-Filter zeichnet auf dessen gesamter
Fläche. Die erste Zeile enthält links den Seitentitel, in der Mitte
**Search Qobuz** und rechts Konto, Einstellungen und native
Fenstersteuerung. Die Suche ist auf 360 logische Pixel begrenzt.
Lange Detailtitel werden gekürzt und bleiben im Tooltip lesbar.

Bibliotheksfilter, Sortierung und Ansichtsaktionen nutzen bei Bedarf
eine zweite Zeile. Dort sitzen auch die Auswahlgruppen der Katalogsuche
und von My Music sowie der Filter in Playlistdetails. Discover und Queue
kommen mit einer Zeile aus. Genre- und Playlist-Auswahl stehen in ihrem
jeweiligen Discover-Abschnitt. Wiedergabeaktionen in den Detailköpfen
bleiben beim Cover. Das native `AdwHeaderBar` behält seine Zugfläche und
die Fensterknöpfe. Ein Größenwechsel passt nur die Allokation an.

`AdwToolbarView` begrenzt den scrollenden Inhalt an denselben gerundeten
oberen Ecken wie das Material. Die Materialtönung läuft an der gerundeten
Unterkante aus. GTK begrenzt die Unschärfe an der Außenkante. Die
gemessene Höhe des gesamten Kopfbereichs hält den Scrollanfang
frei. Am unteren Rand der Bibliothek gilt weiterhin der Abstand zum
Floating Player. Der Renderer-Fallback und Glass Off verwenden eine
deckende Kopfoberfläche. Now Playing bleibt eine separate Ansicht.

Nach der Lesepause am Ende scrollen lange Metadaten zur Ausgangsposition
zurück. Die durchschnittliche Rücklaufgeschwindigkeit beträgt das
1,4-Fache der Hinlaufgeschwindigkeit. Eine kubische Kurve beschleunigt und bremst
den Rücklauf sanft. Während der Lesepausen und nach dem Durchlauf in
Once bleiben die Frame-Callbacks aus. Repeat, Hover, Reduced Motion
und Abbruch bei Titelwechsel oder Ausblenden gelten weiterhin.

Der gerenderte Test vergleicht dieselbe Materialfläche bei unveränderter
Anordnung mit und ohne Backdrop-Filter. Unter headless Wayland mit
Software-Vulkan sank der mittlere Streifenkontrast zwischen Titel und Suche
von 13,05 auf 0,26, in den Seitenwerkzeugen von 15,35 auf 0,59 und im
Player von 12,50 auf 2,37. Der Resize-Test registrierte null Root-Wechsel.
Ergänzende Prüfungen decken den ersten und letzten Eintrag, Glass Off,
die deckende Ersatzdarstellung und den Lauftext nach der Lesepause ab.
Lokal bestanden 67 Workspace-Tests, zwölf Qobuz-Unit-Tests und jeweils
26 GTK-Tests unter headless Wayland mit Software-Vulkan sowie X11 mit
Software-Vulkan und Cairo. AT-SPI war in den GTK-Suiten aktiv.
Formatprüfung und Clippy waren erfolgreich. Ein lokales x86_64-Testpaket
meldete SQLite 3.54.0 und startete offline mit frischem und aktualisiertem
geschütztem Testprofil. Integrität, Einstellungen und beide verschlüsselten
Datensätze blieben beim Update erhalten. Drei Szenen wurden visuell
geprüft, der Lauftextrücklauf liegt als kurzer WebM-Clip bei.
Die Praxisabnahme der Fenster-Zugfläche, der fraktionalen Skalierung und
der Darstellung mit Hardwarebeschleunigung unter KWin steht aus.

## Erster Implementierungsstand bis `10c910a`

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

## Gestalterische Nachbesserung bis `31c7bef`

Dieser Stand ersetzte die ursprüngliche 96-Pixel-Textur durch den
320-Pixel-Hintergrund mit Alpha-Maske.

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

## Materialgestaltung und Mikroanimationen

Historischer Stand bis `da89ffa`.

Der Nutzer bestätigte an `31c7bef` unter Plasma und Wayland das Dock,
die Galerieansichten und den Hintergrund von Now Playing. Die übrigen
Flächen sollten mehr Glaswirkung erhalten. Der Vergleich mit den
Entwürfen legte den Schwerpunkt auf eine hellere obere Materialkante,
einen auslaufenden Reflex und erkennbare Symbole bei 16 Pixeln.

Der gerenderte Streifentest verwendete GTK 4.22.4 im GNOME-50-SDK
und in der GNOME-50-Runtime. Die Helligkeitsstreuung der feinen
Schwarz-Weiß-Streifen sank von 127,3 außerhalb des Glases auf 1,7
unter dem Blur in Vulkan und GL und auf 1,1 in Cairo. Die gemessenen
Renderer verwendeten in dieser Umgebung Software. GTKs 4.21-Zweig
führte `backdrop-filter` und die zugrundeliegenden GSK-Knoten ein.
Qobine Plasma nutzt die Funktion ab dem getesteten Stand 4.22.
[GTK 4.22.4 NEWS](https://github.com/GNOME/gtk/blob/4.22.4/NEWS) ·
[GTK CSS](https://docs.gtk.org/gtk4/css-properties.html) ·
[GTK Snapshot](https://docs.gtk.org/gtk4/class.Snapshot.html) ·
[GSK BlurNode](https://docs.gtk.org/gsk4/class.BlurNode.html)

Backdrop-Blur mit 7 Pixeln liegt auf den kleinen Flächen für Suche
und App-Aktionen im Kopfbereich. GTK zeichnet Text und Symbole vor der
gefilterten Ebene. Dock, Player, Detailköpfe, Galerien und Titelzeilen
verwenden Deckkraft,
Materialkanten und Farbüberblendung mit begrenzten Abständen. Geeignete
Playlistkarten leiten ihren Ton aus dem bereits geladenen kleinen
Bild ab. Die Layouts, Aktionen und Daten kommen aus dem bisherigen
GTK-Frontend. Bei einem unbestätigten Renderer verwendet dasselbe
Layout Tönung, Lichtkante und Schatten. Off erhält die Anordnung mit
deckenden Flächen. In AMOLED ist die Hintergrundhelligkeit begrenzt.

Now Playing behält die weich auslaufende 320-Pixel-Covertextur. Die
quadratische Vordergrundfläche hat ihre eigene Kante; größerer
Metadatentext wird direkt durch die äußere Scrollfläche mitgemessen.
Die Covertextur wird bei Coverwechseln erneuert. Fortschrittsupdates
verwenden die vorhandene Textur, ebenso ein Wechsel der Intensität.
Beim Ausblenden wird die abgeleitete Textur freigegeben.

Der bestehende Profilvertrag wurde um optionale Materialwerte und
Animationsstufen ergänzt. Die bisherigen Werte Off, Subtle und Strong
werden beim Lesen kompatibel auf Aus, On/35 und On/70 abgebildet.
Das integrierte Icon-Set verwendet zehn eigens gezeichnete symbolische
SVGs aus einer GResource. GLib kompiliert sie mit dem vorhandenen
SDK-Werkzeug. GTK färbt die Konturen mit der wirksamen Vordergrundfarbe.

Reduced bietet eine CSS-Transition von 105 ms für Materialzustände.
Normal verwendet 150 ms für diese feinen Übergänge und ergänzt
kurze AdwTimedAnimations beim Seiten-, Transport- und Coverwechsel.
Enhanced setzt die CSS-Dauer auf 205 ms, hebt dekorative Bilder um
bis zu zwei Pixel und verlängert die Fades um 65 ms. Der längste
Cover-Fade dauert 255 ms. AdwTimedAnimation liefert kontrollierte
Laufzeiten, so dass hier weder Federschwingung noch scrollgebundene
Parallaxe benötigt wird. CSS-Transformationen bewegen nur Bilder
innerhalb bestehender Klickflächen. Reduced Motion und ausgeschaltete
GTK-Animationen unterbinden die zusätzlichen Übergänge. Laufende Fades
enden bei Profilwechsel, Abschaltung oder Ausblenden.
[Libadwaita Animation](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.Animation.html) ·
[TimedAnimation](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.TimedAnimation.html) ·
[SpringAnimation](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.SpringAnimation.html)

### Messung und Sichtprüfung

Der Vergleich nutzt dieselben 1.200 synthetischen Albumeinträge und 24
gekoppelte Resize-, Scroll- und Coverwechsel. Der separate Scrolltest
verändert 48-mal die Position bei einem Zielabstand von 18 ms, mit
gleichbleibenden Fenstermaßen und Cover. Das 95. Perzentil misst die
Abstände zwischen GTK-Zeichenvorgängen, also inklusive Testschleife,
Layout und Software-Rendering. Es ist keine GPU-Zeitmessung.

| Stand und Profil | CPU-Ticks beim kombinierten Wechsel | CPU-Ticks bei 8 s Fortschritt | Frame-Intervall im Scrolltest, p95 | Frames bei 2 s Stillstand |
| --- | ---: | ---: | ---: | ---: |
| `31c7bef`, Classic | 186 | 37 | – | 0 |
| `31c7bef`, Frosted Off | 218 | 63 | – | 0 |
| `31c7bef`, Frosted Subtle | 307 | 82 | – | 0 |
| `31c7bef`, Frosted Strong | 308 | 85 | – | 0 |
| Aktuell, Classic | 213 | 40 | 166 ms | 0 |
| Aktuell, Frosted Off | 204 | 46 | 133 ms | 0 |
| Aktuell, Frosted On/35 | 384 | 121 | 192 ms | 0 |
| Aktuell, Frosted On/70 | 337 | 82 | 183 ms | 0 |

Der erste Versuch mit Live-Blur auf großen Flächen benötigte im
kombinierten Test bei On/35 und On/70 665 bzw. 558 CPU-Ticks. Beim
Fortschritt waren es 277 bzw. 152. Deshalb sitzt der Live-Blur in der
Endfassung nur im Kopfbereich. Aktive Materialien kosten weiterhin
CPU-Zeit. Zehn Play/Pause-Symbolwechsel benötigten in einem separaten
Fünf-Sekunden-Durchgang 33 CPU-Ticks in Classic. In Frosted waren es
41 mit Off, 34 mit Normal und 47 mit Enhanced. Diese einzelne
Software-Messung liefert Größenordnungen. Nach Abschluss der
Übergänge meldete die statische Prüfung null zusätzliche Frames.

Der direkte Vergleich mit Classic und `31c7bef` zeigt die stärkere
Lichtkante, abgestufte Deckkraft und die feinen lokalen Navigation-
und Transportsymbole. In Now Playing war die Interpretenzeile bei
einer ersten Sichtprüfung trotz gewachsener Textallokation durch die
innere GTK-Viewport-Kante abgeschnitten. Sie verwendet jetzt die
äußere Scrollfläche mit dem vollständigen Metadatenblock. Das
Albumcover sitzt ohne überbreite rechteckige Umrandung daneben.
Die Aufnahmen zeigen auch die überblendete Materialvariante beim
Renderer-Fallback und den explizit gesetzten GTK-Backdrop-Zustand.
Die GIFs bestehen aus aufeinanderfolgenden GTK-Aufnahmen des
Seiten-/Transportwechsels und des Coverübergangs in Now Playing.

Workspace-Tests, 12 Qobuz-Unit-Tests, Formatprüfung und reguläres
Clippy für Workspace und GTK liefen erfolgreich. Je 26 GTK-Tests
bestanden unter X11 und headless Weston mit aktivem AT-SPI. Unter X11
bestand die Suite zusätzlich mit GL und Cairo. Die Anzeigetests
prüften 640 × 500 logische Pixel, lange Metadaten, den Material-Fallback,
beide systemseitigen Varianten für reduzierte Bewegung und das Ende
der Renderaktivität nach einem Übergang. Der Resize-Test registrierte
null Root-Wechsel.

Ein lokales
x86_64-Testpaket startete offline mit frischem Profil und nach dem
Update eines synthetischen Profils von `31c7bef` mit Testportal.
SQLite 3.54.0 und Datenbankintegrität wurden geprüft. Die
Darstellungseinstellungen und beide verschlüsselten Records blieben
beim Update bytegenau erhalten.

Die praktische Prüfung unter echtem KWin, inklusive fraktionaler
Skalierung, Hardware-GPU, Screenreader und längerer Wiedergabe mit
echten Covern, bleibt offen.
[Draft-PR und CI](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

## Abschlussnachbesserung

Dieser Abschnitt beschreibt den Stand bis `0fefe01`.

Die Sichtprüfung unter KDE Plasma und Wayland bestätigte für `da89ffa`
die Bibliotheksdarstellung, Karten, Symbole und Floating-Geometrie. Beim
Scrollen endeten Inhalte ober- und unterhalb der Bedienelemente. Das
Milchglas lag deshalb überwiegend vor einer gleichmäßigen Farbfläche.
Die Bewegung war im Alltag kaum sichtbar. Die Preferences wirkten noch
wie ein herkömmlicher Libadwaita-Dialog.

Bei Glass On erweitern zwei `AdwToolbarView` die Workspace- und
Bibliotheksfläche unter die Bedienelemente. Eine lokale CSS-Einrückung
führt die tatsächlich gemessenen Leistenhöhen an GridView und Viewport
weiter. Dadurch bleiben erster und letzter Eintrag an den Scroll-Endpunkten
vor den Leisten sichtbar. Das Grid behält sein virtuelles Zellenmodell.
Die Seitenleiste bleibt fest eingebunden und scrollbar. Die bekannte
weiße Kante gehört zu den nativen `overshoot`- und `undershoot`-Knoten
des ScrolledWindow. Frosted blendet diese Dekoration an den betroffenen
Scrollflächen aus.

GTK filtert den bereits gezeichneten Inhalt hinter Suche, Kopfaktionen
und einem 42 logische Pixel hohen Band im Player. Die übrige Playerfläche
verwendet abgestufte Deckkraft für Kontrast. Die Köpfe der Bibliothek
laufen zum Inhalt weich aus. Dock, Playlistkarten, Detailköpfe, Menüs
und Preferences verwenden Tönung, Lichtkanten und Schatten. Das breite
Playerband bleibt begrenzt, damit kein Vollflächenfilter pro Widget
entsteht. Bei einem Renderer ohne nativen Filter bleibt das Layout
mit Materialüberblendung nutzbar. GTK und GSK berechnen alle Ebenen
im Anwendungsfenster.

Die Navigation, Albumcover, Künstlerporträts und Playlistcover reagieren
auf Hover, Auswahl und Druck. Normal bewegt die dekorativen Teile um
bis zu 2 px und skaliert auf 103 Prozent. Enhanced verwendet 3 px und
104 Prozent. Reduced begrenzt sich auf 110 ms lange Materialwechsel.
Normal und Enhanced animieren CSS-Zustände in 155 und 220 ms und ergänzen
endliche Seiten-, Wiedergabe- und Coverübergänge. Off und die GTK-Vorgaben
für reduzierte Bewegung beenden die zusätzlichen Übergänge. Die
Wiedergabeaktion und die Allokation der Klickflächen bleiben unabhängig
von der Animation. Glas und Bewegung sind weiterhin getrennte Einstellungen.

Die vorhandenen Preferences verwenden die Gruppen Design, Colors,
Navigation and player, Library und Glass and motion. Frosted gestaltet
die Karten, Regler und Menüs mit denselben Materialfarben wie die
Hauptoberfläche. Native Dialoge, Menüaktionen und Einstellungsdateien
bleiben die Grundlage.

### Visuelle Prüfung und Regressionen

Die synthetische GTK-Suite vergleicht dieselben gestreiften Cover mit
aktivem Backdrop-Filter und mit ungefilterter Materialüberblendung. Sie
misst die Änderung der lokalen Pixelkanten unter der tatsächlichen Suche
und dem Playerband. Die Aufnahmen zeigen Anfang, Überlagerung und Ende
der Bibliotheksfläche sowie die nativen Bedienelemente. Zur Prüfung der
Bewegung kommen Framefolgen für Scrollen, Hover, Druck, Transport und
Ansichtswechsel hinzu. Die Hover- und Druckfolgen setzen die GTK-Zustände
im Test gezielt. Alle darin sichtbaren Inhalte sind synthetisch.

Die lokale Sichtprüfung verglich den Frosted-Stand `da89ffa` und die
aktuelle GTK-Oberfläche mit denselben synthetischen Albumcovern. Der
neue Stand zeigt die Cover hinter Suche und Player. Farbflächen bleiben
durch das Material sichtbar. Die Schrift und die Symbole des Players
stehen im Vordergrund. Die Preferences und das App-Menü wurden im
gerenderten Zustand geprüft. Der Weston-Aufnahmelauf erzeugte 51 PNGs
und zehn WebM-Sequenzen. Dort wird das Menü für die Aufnahme ohne
impliziten Eingabe-Grab geöffnet, weil dem Testcompositor echte
Zeigerereignisse fehlen.

| Gerenderter Streifentest | Suche gefiltert / ungefiltert | Player gefiltert / ungefiltert |
| --- | ---: | ---: |
| X11, Vulkan | 2,66 / 13,51 | 0,27 / 3,12 |
| X11, OpenGL | 2,66 / 13,51 | 0,27 / 3,12 |
| X11, Cairo | 2,84 / 13,81 | 0,32 / 3,19 |
| Weston, Vulkan | 3,28 / 7,17 | 7,41 / 13,55 |

Die Werte messen die mittlere Rotkanaldifferenz benachbarter Pixel
in den abgedeckten Streifenregionen. Sie messen die Weichzeichnung
für denselben Bildausschnitt je Backend. Zwischen den Backends können
die Stichprobenflächen und Positionen der Strukturen abweichen.

Workspace-Tests, 12 Qobuz-Unit-Tests, Formatprüfung und reguläres
Clippy für Workspace und GTK wurden lokal abgeschlossen. Unter X11
mit Vulkan, GL und Cairo sowie headless Weston mit aktivem AT-SPI
bestanden je 26 GTK-Tests. Der Resize-Test registrierte null Root-Wechsel.
Der zusätzliche strenge Clippy-Aufruf für sämtliche GTK-Testtargets
meldete Test-Lints, unter anderem zu `unwrap` und direkter Indexierung.

Ein lokales x86_64-Flatpak startete offline mit frischem Profil und
nach Update eines synthetischen geschützten Profils von `da89ffa`.
SQLite meldete 3.54.0 und beide Datenbanken bestanden die Integritätsprüfung.
Die Profil-INI und beide verschlüsselten Zugangsdaten blieben bytegenau erhalten.

### GitHub-Aufnahme mit zwei Flatpak-Installationen

Der Screenshot-Schritt startete zunächst GNOME SDK 50 ohne Angabe der
Installation. Der Runner hatte denselben SDK-Ref systemweit und im
Benutzerbereich. Flatpak forderte eine Auswahl an und brach den
unbeaufsichtigten Job beim Start ab. Paketbau, Installation und die
SQLite-Prüfung waren in diesem Lauf erfolgreich.

Die Aufnahme startet jetzt explizit `flatpak run --user` mit
`io.github.unbeugsamer.QobinePlasma//test`. Damit rendert der
synthetische GTK-Test innerhalb des zuvor installierten Test-Flatpaks
und mit dessen GNOME-Runtime. Cargo liefert die Testbinärdatei aus dem
gleichen Build. Sie wird für den Aufnahmeschritt getrennt eingebunden.
Die Bild- und Videodateien haben ein eigenes Actions-Artefakt. Die
installierte Paketierung behält ihre regulären Berechtigungen.

Im isolierten Testcontainer waren zwei verschiedene Builds derselben
App-ID und des Branches `test` parallel installiert. Der Start mit
geschlossener Standardeingabe und `--user` verwendete laut SHA-256-Vergleich
die aktuelle Programmdatei aus der Benutzerinstallation.

Der GTK-Anzeigetest bestand auch im GitHub-Runner. Beim anschließenden
Videoexport wählte FFmpeg automatisch `gbrap`, das dort vom VP9-Encoder
abgelehnt wurde. Die WebM-Dateien werden explizit in `yuv420p` kodiert.
Ein Kodierfehler lässt die gerenderten PNG-Dateien und Rohframes für
den separaten Upload verfügbar.

### Vergleich des Rendering-Aufwands

Je ein X11/Xvfb-Lauf mit Software-Vulkan und 1.200 synthetischen Alben.
Der kombinierte Lauf umfasst 24 Scroll-, Resize- und Coverwechsel.
Jede Zelle zeigt `da89ffa → Abschlussnachbesserung`. Die CPU-Zeit wird
in Prozess-Ticks aus `/proc` gemessen. Die Werte für Scrollen verwenden
das 95. Perzentil der GTK-Frame-Intervalle.

| Darstellung | Kombinierte CPU-Ticks | Scrollen p95 | 8 s Fortschritt, CPU-Ticks |
| --- | ---: | ---: | ---: |
| Classic | 213 → 195 | 166 → 266 ms | 40 → 59 |
| Frosted, Glas aus | 204 → 244 | 133 → 154 ms | 46 → 71 |
| Frosted, Intensität 35 | 384 → 444 | 192 → 266 ms | 121 → 175 |
| Frosted, Intensität 70 | 337 → 470 | 183 → 231 ms | 82 → 144 |

Der Testprozess lag zuletzt bei ungefähr 732 bis 756 MiB RSS, zuvor bei
705 bis 723 MiB. Bei zehn Symbolwechseln benötigte die aktuelle Fassung
28 Prozess-Ticks in Classic und in Frosted 94 mit Animation Off, 84 mit
Normal und 104 mit Enhanced. Diese einzelnen Stichproben variieren
bereits im Classic-Kontrolllauf. Das gerenderte Live-Glas erhöht in
dieser Softwareumgebung den Aufwand während der Interaktion. Im
folgenden statischen Intervall zeichnete jede Darstellung null Frames.

Die visuelle Abnahme unter KWin mit realen Covern, Hardware-GPU, realer
Skalierung, Screenreader und der Langzeittest stehen aus. Die aktuelle
Phase 5A liefert weiterhin ein Testpaket. Phase 5B, 5C und Manga sind
separat freizugeben. [Draft-PR und CI](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

## Glaskanten und Bedienelemente

Die Praxisrückmeldung bestätigte die Bewegung in der Seitenleiste und die
Hover-Reaktion der Bibliothekskacheln. Bei der Überlagerung liefen scharfe
Cover am Kopfbereich und am unteren Rand über die sichtbaren Glasflächen
hinaus. Der frühere Aufbau filterte einzelne Kopfaktionen und ein schmales
Band im Player. Direkte Transparenz ließ dazwischen auch Text und
Coverkonturen durchscheinen.

Kopfbereich und Player bildeten in `1e8eb56` jeweils eine gemeinsame
gerundete Glasfläche mit GTK-Backdrop-Filter. Der Kopf umfasste Suche,
Kopfaktionen, Titel und lokale Werkzeugleiste. GTK zeichnet die Bedienelemente über dem gefilterten
Hintergrund. Randverläufe beruhigen die Übergänge um die gerundeten Kanten
und lassen die Bibliothek an den Fensterrändern auslaufen. Die Position der
Scroll-Endpunkte folgt weiterhin den gemessenen Leistenhöhen.

Die Kopf- und Playeraktionen reagieren auf Hover mit einer Lichtkante und
einem leichten Vergrößern des Symbols. Beim Drücken verkleinert sich das
Symbol. Das Einstellungszahnrad dreht sich beim Hover kurz ein. Der
Play/Pause-Wechsel blendet die betroffene Schaltfläche ein. Die Klickflächen
behalten Position und Größe. Reduzierte und ausgeschaltete Animationen sowie
die GTK-Systemvorgaben gelten weiterhin.

Der Pixeltest prüft gefilterte Streifen hinter Kopfbereich, lokaler
Werkzeugleiste und Player. Er vergleicht außerdem Pixel außerhalb der
gerundeten Kanten und kontrolliert den unteren Fensterrand. Unter headless
Wayland mit Software-Vulkan sank der mittlere Streifenkontrast durch den
Filter im Kopf von 4,97 auf 1,18, in der Werkzeugleiste von 12,00 auf 0,39
und im Player von 5,97 auf 0,31. Als visuelle Nachweise erfasst die CI zwei
PNG-Dateien zum Scrollen und zur Maskierung sowie eine kurze WebM-Aufnahme
der Kopf- und Playeranimationen. Die vollständigen automatisierten Prüfungen
laufen bei jeder Auswahl. Die Aufnahmen stammen aus dem installierten
x86_64-Test-Flatpak.

Workspace-Tests, zwölf Qobuz-Unit-Tests, Formatprüfung und reguläres
Clippy für Workspace und GTK liefen lokal erfolgreich. Das lokale
x86_64-Testpaket meldete SQLite 3.54.0 und startete offline mit frischem
und bereits vorhandenem synthetischem Profil. Einstellungen und beide
verschlüsselten Datensätze blieben beim Update bytegenau erhalten.
Die Praxisabnahme erfolgt auf einem zeitgemäßen Mittelklasse-PC mit
Hardwarebeschleunigung unter KWin. Für das Material ist ein moderater
Mehrbedarf während Interaktionen akzeptabel. Bei ruhender Oberfläche
und während der Wiedergabe gilt geringe dauerhafte Last. Software-Vulkan
liefert Vergleichswerte für die Regressionsprüfung. Die Hardwaremessung
und die praktische Endabnahme stehen aus.

## Gestalterischer Feinschliff

Im Praxistest von `1e8eb56` gefiel die Glaswirkung. Globale Suche,
Fensteraktionen, Seitentitel und Filter wirkten in der gemeinsamen
Kopffläche zu weit verstreut. Die Rückmeldung wünschte außerdem
einheitlichere Bewegungsreaktionen und eine weichere Akzentfarbe im Player.

- Die globale Leiste und die kompakte Bibliotheksleiste haben jeweils
  eigene Glasgrenzen. Titel, Filter, Sortierung und vorhandene Aktionen
  teilen sich eine Gruppe, die bei Bedarf umbricht. Discover und die
  Suchergebnisse gestalten ihre bereichsspezifischen Werkzeuge im
  scrollbaren Inhalt. Album-, Künstler- und Playlistdetails verwenden
  dieselbe Kopfgestaltung. Die Playlistfilterleiste bleibt erreichbar.
  GTK berechnet die Scroll-Endabstände anhand der vorhandenen Leisten.
- Playerleiste und Now Playing verwenden die aktive Akzentfarbe
  als Tönung der Materialfläche und an Reglern und Lichtkanten.
  Play/Pause hat die kräftigste Tönung. Sekundäre Aktionen, der aktive
  Favorit und geöffnete Menüs nutzen eigene Abstufungen. Die Symbolfarbe
  folgt der hellen oder dunklen Materialpalette.
- In Now Playing reagieren Kopfaktionen, Transport und Ausgabe auf
  Hover und Drücken. Der Zurückpfeil bewegt sich leicht zur Seite.
  Die gemeinsamen CSS-Übergänge verändern die Symbolzeichnung und
  das Material. Die Klickflächen behalten ihre Position. Aktionen
  werden unmittelbar ausgelöst. Der Systemvorrang für reduzierte oder
  deaktivierte Animationen gilt weiterhin.

Die visuellen Nachweise zeigen fünf repräsentative Szenen aus dem
installierten Test-Flatpak. Sie decken den überlagerten Album-Scroll,
Discover, die Suche am Bedienminimum, das Playlistdetail und Now
Playing mit langen Metadaten ab. Ein kurzer Clip zeigt die neuen
Now-Playing-Reaktionen. Alle Aufnahmen verwenden synthetische Daten.

Der GTK-Test vergleicht die gerenderten Play/Pause-Flächen mit zwei
stark unterschiedlichen manuellen Akzentfarben, jeweils in Light und
Dark. Er prüft die sichtbare Tönung und mindestens 3:1 Kontrast zum
Symbol. Der native Backdrop-Filter senkte im headless Wayland-Test den
mittleren Streifenkontrast in der Kopfzeile von 0,67 auf 0,20, in den
Bibliothekswerkzeugen von 12,59 auf 0,51 und im Player von 5,81 auf 0,82
gegenüber dem Material ohne Filter. Alle drei Rundungen werden auf
unveränderte Eckpixel außerhalb der gefilterten Fläche geprüft.

Lokal bestanden 67 Workspace-Tests, zwölf Qobuz-Unit-Tests und
je 26 GTK-Tests in headless Weston mit Software-Vulkan sowie Xvfb
mit Software-Vulkan und Cairo. AT-SPI war aktiv. Der automatische
Resize-Test registrierte null Root-Wechsel. Formatprüfung und
Clippy für Workspace und GTK waren erfolgreich. Die fünf gerenderten
Szenen wurden visuell geprüft. Der kurze Clip wurde als VP9/WebM
kodiert.

Die praktische Endabnahme unter KWin mit Hardwarebeschleunigung steht
aus. Classic bleibt Standard. Die Preview für vorhandene Designs in
Phase 5B, die validierte Community-Schnittstelle in Phase 7 und die
langfristige Option eines eigenständigen Design Studios sind getrennt
in der Roadmap beschrieben.
