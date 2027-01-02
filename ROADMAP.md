# Qobine Plasma · Entwicklungsplan

Qobine Plasma entwickelt den unter CachyOS mit KDE Plasma und Wayland erprobten
GTK-Fork Qobine Cachy distributionsübergreifend weiter. Rust, GTK4 und
Libadwaita bleiben die Grundlage. Ziele sind eine eigenständige Oberfläche,
auswählbare Designs, geringer Ressourcenverbrauch, sichere Verarbeitung von
Benutzerdaten, hochwertige zuverlässige Wiedergabe, installierbare Flatpaks und
einfache Upstream-Übernahmen. Der Fork ist weder eine offizielle KDE-Anwendung
noch ein offizieller Qobuz-Client.

## Phasenübersicht

| Phase | Stand | Abhängigkeit oder nächster Prüfpunkt |
| --- | --- | --- |
| 1 · Identität | Produktidentität umgesetzt | Umbenennung erst in Phase 10 |
| 2 · KDE-Integration, Bilder, Suche | Implementiert | Verbleibende Desktop-Praxistests in Phase 9 |
| 3 · Sicherheit und Datenschutz | Schutzarchitektur und Korrekturen umgesetzt | Offene Wallet-, Rollback- und Anbieterfragen bleiben getrennt |
| 4A · GTK-Designarchitektur, Player und Bedienung | Implementiert, wesentliche Bedienabläufe praktisch abgenommen | Einzelprüfungen in den Phasenberichten und in Phase 9 |
| 4B · Discover und Personalisierung | Freigegebener Umfang umgesetzt | Gemeinsame praktische Abnahme mit den Playlist- und Now-Playing-Korrekturen |
| 5A · Frosted und Frosted Fusion | Frosted als Referenz, ganzheitliche Gestaltung des separaten Fusion-Profils | Praktische Abnahme unter KDE Plasma. Hardware-, Langzeit-, Sicherheits- und Performance-Prüfungen in Phase 9 |
| 5B · Visueller Layout-Editor | Geplant | Stabile Designparameter aus 5A, separate Freigabe |
| 5C · Mini-Player | Geplant | Gemeinsames Player- und Designmodell, separate Freigabe |
| 5D · Lokalisierung und Einstellungen | Geplant | Sprachwahl und Begriffe klären, separate Freigabe |
| 6 · Manga | Konzept | Erkenntnisse aus 5A und 5B einbeziehen, separate Freigabe |
| 7 · Community-Designs | Geplant | Erfahrungen aus Frosted und Manga, gemeinsamer Layoutvertrag |
| 8 · Discord Rich Presence | Geplant | Gesonderte Freigabe und Prüfung der Discord-Schnittstelle |
| 9 · Qualitätssicherung | Geplant | Hardware, offene Praxistests, Sicherheit und Paketlebenszyklus |
| 10 · Repository und Projektauftritt | Geplant | Geprüfte Komponentenabgrenzung, Freigabe zur Umbenennung |
| 11 · Release | Geplant | Erfolgreiche Abnahme und ausdrückliche Releasefreigabe |

## Phase 1 · Identität und Umbenennung

Der Anzeigename Qobine Plasma, die Programmdatei `qobine-plasma`, die ID
`io.github.unbeugsamer.QobinePlasma` und die zugehörigen Paket-, Desktop- und
MPRIS-Einträge bilden die eigene Produktidentität. Die [Phase-1-Übersicht](docs/PHASE-1.md)
hält den Umstellungsstand fest. Frühere Installationen und Originalprofile
bleiben getrennt. Lizenz, Copyright und Upstream-Verweise bleiben erhalten.
Parallele Installationen und ein gegebenenfalls optionaler, sicherer Umstieg
werden unter den Profil- und Paketgrenzen geprüft. Die Repository-Umbenennung
ist in Phase 10 eingeordnet.

## Phase 2 · KDE-Integration, Bilder und Suche

Der [Phase-2-Bericht](docs/PHASE-2.md) dokumentiert Bildabruf, Suche und Desktopintegration.

- Bilder werden ohne GVfs asynchron per HTTPS geladen. Parallelität, Wartezeit,
  Transfergröße und Cache sind begrenzt. Platzhalter, Wiederholung, Coverakzente
  und Schutz vor verspäteten Antworten sind Teil der Bildverwaltung.
- Die Katalogsuche bietet Titel, Alben, Künstler und Playlists mit vorhandenen
  Wiedergabe- und Bibliotheksaktionen. Eingaben werden verzögert verarbeitet,
  alte Anfragen abgebrochen. Ctrl+K öffnet den Katalog, Ctrl+F filtert die
  aktuelle Ansicht.
- MPRIS zeigt das GTK-Fenster an. Flatpak nutzt das Desktop-Portal für die
  Sperre während der Wiedergabe. Die Desktop-Prüfpunkte für Phase 9 umfassen
  PipeWire, Medientasten, Systemfarben, Skalierung, Dateiportal, Standby,
  parallele Installationen, realen Qobuz-Betrieb und schnelle Coverwechsel.

## Phase 3 · Sicherheit und Datenschutz

| Teilphase | Umgesetzt oder dokumentiert |
| --- | --- |
| [3A](docs/PHASE-3A.md) | Kontobereich und erneute Anmeldung |
| [3B](docs/SECURITY-CONCEPT.md) | Sicherheitskonzept und Bedrohungsmodell |
| [3C.1](docs/PHASE-3C.md) | Wallet-Prototyp mit Secret Service und XDG Secret Portal, praktisch geprüft einschließlich Update |
| [3C.2](docs/PHASE-3C2.md) | Geschützte Speicherung im isolierten Profil praktisch bestätigt |
| [3D](docs/PHASE-3D.md) | Geschütztes Standardprofil unter regulärer App-ID, unter CachyOS mit Plasma erprobt |
| [3E](docs/PHASE-3E.md) | Disconnect v2 für REST und SSE über HTTPS, getrennte Gruppenkennung und rotierbarer Schlüssel im Header, Loopback als Standard |
| [3F.1](docs/PHASE-3F1.md) | RUSTSEC-2026-0459 mit SQLx 0.9.1 und SQLite 3.54.0 behoben, Prüfung im installierten x86_64-Paket |
| [3F.2](docs/PHASE-3F2.md) | Weiterleitungen, redigierte Diagnosen, temporäre Cachedateien und UI-Bereinigung beim Logout geprüft und korrigiert |

Der Sicherheitsvertrag gilt für alle weiteren Phasen. Kleinste Rechte,
vollständige TLS-Prüfung, etablierte Kryptografie und getrennte Schlüssel
bleiben verbindlich. Die Anwendung erhebt keine Telemetrie. Diagnosen,
Dateirechte und Flatpak-Berechtigungen werden bei Änderungen mitgeprüft.
Die Qobuz-Streaming-Berichterstattung zur Künstlervergütung bleibt erhalten.

Das GTK-Profil `qobine-plasma-protected` bleibt dauerhaft getrennt.
SQLite-Schutzmechanismen sperren alte Klartextpfade. Alpha-Profile bleiben
unangetastet. Sitzungen werden nach Neustart und Update bei gültigem Token
und entsperrtem Wallet wiederhergestellt. Fehlende oder gesperrte Wallets
werden sichtbar gemeldet und der Zugang kann erneut versucht werden. Für einen
freiwilligen flüchtigen Modus ist eine eigene Freigabe erforderlich. Voraussetzung
ist der Ausschluss aller dauerhaften Geheimnispfade.

Offen bleiben dokumentierte Rollback-Grenzen, weitere Wallet- und
Installationsprüfungen, anbieterabhängige OAuth- und Token-Erneuerung sowie
ein separat freizugebender Übergang für ältere Disconnect-Gegenstellen.
Regelmäßige Abhängigkeitsprüfung und der Paketnachweis bleiben Pflicht.

## Phase 4A · Designarchitektur, Player und Bedienung

| Teilphase | Ergebnis und Prüfpunkte |
| --- | --- |
| [4A.1](docs/PHASE-4A1.md) | Versionierte [Designschnittstelle v1](docs/DESIGN-INTERFACE.md), unabhängige Darstellungsparameter und nach KWin-Nachbesserung fest eingehängte Navigation |
| [4A.2a](docs/PHASE-4A2A.md) | Original, Classic und persistente Profilauswahl, sechs praktische Prüfungen bestanden |
| [4A.2b](docs/PHASE-4A2B.md) | Standard- und Kompaktnavigation, gemeinsame Suchbedienung, elf praktische Prüfungen bestanden |
| [4A.2c.1](docs/PHASE-4A2C1.md) | Gemeinsame Playerleiste mit unabhängiger Playergröße, praktisch geprüft |
| [4A.2c.2](docs/PHASE-4A2C2.md) | Now Playing, adaptive Cover, vollständige Steuerung und kompakter Player, funktional abgenommen |
| [4A.3](docs/PHASE-4A3.md) | Vollständiger paginierter Playlistabruf, Shuffle, Reshuffle, Repeat und MPRIS, 15 praktische Prüfpunkte bestanden |
| [4A.4](docs/PHASE-4A4.md) | My Music mit aktualisierbarem In-Memory-Index, zusammengefassten Fundstellen und Hinweisen zur Datenvollständigkeit. Grundfunktion bestätigt, Einzeltestmatrix offen |
| [4A.5](docs/PHASE-4A5.md#abschluss-nach-der-plasma-abnahme) | Sichtbarer Sucheinstieg, lokale Filter, erkennbare Navigation, Sortierung, Direktlautstärke und individuelle Cover- und Zeilengrößen. Praktische Abschlussabnahme bestanden |

Adaptive Navigationsbeschriftung bleibt vorgemerkt. Sie setzt überprüfte
Hysterese und stabile Allokation unter KWin voraus. Aktionen, Auswahl,
Tooltips und zugängliche Namen bleiben in beiden vorhandenen Varianten
erhalten. Die globale Suche und der lokale Ansichtsfilter behalten ihre
getrennten Datenwege. Für die Bedienung gelten das gemeinsame Fensterminimum,
Tastaturkürzel, eine stabile Player-Geometrie und vollständige Metadaten.
Shuffle, Repeat und Reshuffle erhalten die gespeicherte Playlist-Reihenfolge
und berücksichtigen aktuelle Queue-ID, Duplikate und MPRIS.

Offen bleiben Spezialtests zu Screenreadern, Skalierung und Lesbarkeit auf
Monitoren und Fernsehern. Der Player weist den gewählten Streaminggrenzwert
und bekannte lokale Streamdaten aus. Die Katalogqualität steht im Popup.
Das Format am physischen Ausgang bleibt ein eigener Prüfpunkt.

## Phase 4B · Discover und Personalisierung

**Status:** Der freigegebene Umfang einschließlich Discover-Feinschliff
ist umgesetzt. Die praktische Abnahme steht zusammen mit den bisherigen
Playlist- und Now-Playing-Korrekturen aus.
[Phasenbericht und Machbarkeitsmatrix](docs/PHASE-4B.md)

- **Home:** Eigene Playlistkarten, Lieblingsalben und Lieblingskünstler
  sowie ausgewählte redaktionelle Neuerscheinungen. Die Seitenleiste
  bleibt der Zugang zu den vollständigen Bibliotheksansichten.
- **Qobuz Selection:** Bestehende Neuerscheinungen, redaktionelle Playlists,
  Genres, Essential Discography und weitere vorhandene Kategorien erhalten.
- **For You:** Objektbezogene Qobuz-Vorschläge, lokale Vorauswahl nach
  Lieblingskünstlern, Bibliothekswiederentdeckung und freiwillige,
  kontogebunden gespeicherte Genrevorlieben. DailyQ, WeeklyQ, Release-Radar,
  persönliche Radios und Synchronisierung erfordern belegte, autorisierte
  Datenzugänge und eine separate Freigabe. Ein lokaler Hörverlauf
  bleibt separat vorgemerkt.
- Discover bleibt ein gemeinsamer Navigationseinstieg für Frosted Fusion,
  Classic und Original. Frosted zeigt eine Akzentlinie für den aktiven
  Tab. For You hält die Genres im Kopf erreichbar und kennzeichnet
  die Herkunft direkt an den Reihen. Bestehende Detailaktionen, horizontale Reihen,
  bedarfsgesteuerte Abrufe, Kontoisolation und zugängliche Bedienung sind
  Voraussetzungen. Die sichere Präsentationskonfiguration durch den
  eigenständigen Layout-Editor bleibt ein späterer Arbeitspunkt aus 5B.

## Phase 5 · Frosted und individuelle Gestaltung

### 5A · Frosted / Floating Glass

[**Frosted Fusion**](docs/design-concepts/frosted-fusion/) verbindet
Editorial-Bibliothek, festes schwebendes Dock, getönte Bedienelemente und
eine zentrierte, coverbasierte Now-Playing-Bühne. Das Profil verwendet
lokale Symbole, optionale Glasflächen und Mikroanimationen. Glass intensity
ist auf 20–80 begrenzt. Die getrennte Animation strength bietet Off,
Reduced, Normal und Enhanced und respektiert die Systemeinstellung.
Die Blur-Effekte bleiben im Fenster und haben eine deckende Ersatzdarstellung.
Coververarbeitung ist begrenzt und ereignisbasiert. Die langsame Drehung
der Hintergrundfarben ist optional und standardmäßig ausgeschaltet.

Die [Designkonsolidierung nach Referenz 1.2](docs/FROSTED-FUSION-CONSOLIDATION.md)
vereinheitlicht Discover, Bibliothek und Detailansichten über gemeinsame
GTK-Köpfe und Materialwerte. Die lokale Albumsuche erhält kontoabhängige
Track-Treffer und zeigt ihre Suchabdeckung an. Die praktische Abnahme bleibt
Teil von 5A. Manga, Community-Designs und die Entwicklung des separaten
Layout-Editors gehören zu ihren jeweils freizugebenden Phasen.

Frosted Fusion ergänzt die Konsolidierung um ein eigenes wählbares Profil
mit der verbindlichen HTML-Referenz 1.2, vollständigen sichtbaren Karten
in Discover und einem adaptiven Kopf und Dock. Die bisherige ID
`frosted` bleibt der stabilen Referenz zugeordnet. Die gestalterische
Freigabe für Fusion gilt unabhängig von früheren Frosted-Abnahmen.
Fusion 1 setzt die Empfehlung des Architektur-Audits um. Der native
Fensterkopf, die Discover-Werkzeugzeile und der Player verwenden eigene
Kompositionen. Die bestehenden Routen und Datenquellen dienen beiden
Designgenerationen. Der Nutzer hat Fusion 1.1 unter CachyOS und KDE
Plasma praktisch erprobt und als gestalterische Grundlage bestätigt.
Die ganzheitliche Fertigstellung erweitert die gemeinsame Gestaltung auf
die Wiedergabebühne, alle Discover-Bereiche, Bibliothek, Suche,
Detailseiten und Dialoge. Die praktische Endabnahme bleibt offen.
[Der Abschlusskandidat](docs/FROSTED-FUSION-COMPLETION.md#abschlusskandidat-mit-angeheftetem-detailkopf)
ergänzt den mitlaufenden Detailkopf für Album, Künstler und Playlist.
[Ganzheitlicher Entwicklungsbericht](docs/FROSTED-FUSION-COMPLETION.md) ·
[Entwicklungsbericht Fusion 1.1](docs/FROSTED-FUSION-1.1.md) ·
[Historischer Stand Fusion 1](docs/FROSTED-FUSION-1.md) ·
[Historisches Fusion-Profil](docs/FROSTED-FUSION.md)

**Vorläufiger Abschlussstand.** Die adaptive Bühne und Queue aus `148458c`
wurden im KDE-Vollbild praktisch bestätigt. Die geditherten Farbverläufe und
die optionale Rotation wurden praktisch erprobt. Der Nutzer hat auch die
jüngsten Anpassungen der Bedieneinstellungen erprobt und vorerst positiv
bewertet. Die Rückmeldung ist eine praktische Einschätzung des Stands.
Sie enthält keine Einzelprotokolle zur Streamingqualität, zur
schnellsten Rotation oder zu Discover und erweiterbaren Top Tracks.
Diese Punkte sowie Fenster-, Größen- und Titelwechsel auf realer Hardware
bleiben als Teil der [offenen Prüfungen in Phase 9](#phase-9--qualitätssicherung-performance-und-sicherheit)
nachvollziehbar. Hardwarebeschleunigung auf einem zeitgemäßen
Mittelklasse-PC ist die Referenz. Software-Rendering dient der
Regressionsprüfung. Moderater Aufwand beim Scrollen und bei Übergängen
ist vertretbar, dauerhaft hohe Last während der Wiedergabe und im Stillstand
bleibt ein Prüfpunkt. Classic bleibt Standard. Ein späterer Wechsel erfordert
eine Freigabe und respektiert gespeicherte Präferenzen.

- [Vereinfachung der Bedieneinstellungen](docs/PHASE-5A.md#vereinfachung-der-bedieneinstellungen),
  [Abschließender Feinschliff](docs/PHASE-5A.md#abschließender-feinschliff),
  [Farbgestaltung und Audioqualität](docs/PHASE-5A.md#farbgestaltung-und-audioqualität),
  [Hintergrund- und Bedienungsfeinschliff](docs/PHASE-5A.md#hintergrund--und-bedienungsfeinschliff),
  [Abschließende Detailkorrekturen](docs/PHASE-5A.md#abschließende-detailkorrekturen),
  [Phasenbericht](docs/PHASE-5A.md) mit
  [Bedienkonsistenz](docs/PHASE-5A.md#bedienkonsistenz-und-immersive-now-playing),
  [Interaktionskorrekturen](docs/PHASE-5A.md#interaktionskorrekturen-und-materialstabilität)
  und [Bühnenzentrierung](docs/PHASE-5A.md#bühnenzentrierung-und-adaptive-proportionen).
- [Zwischenprüfung](docs/PHASE-5A-STABILITY.md), [Speicheranalyse](docs/PHASE-5A-MEMORY.md),
  [Detailnavigation und Ressourcenlebenszyklen](docs/PHASE-5A-NAVIGATION-MEMORY.md)
  und [Renderer, Favoriten und Cache](docs/PHASE-5A-RENDERER-LISTS-CACHE.md).
  Weitere virtuelle Titellisten setzen die Abnahme des Favoriten-Piloten
  und eine gesonderte Freigabe voraus.

### 5B · Visueller Layout-Editor

**Status:** geplant, separat freizugeben.

- Mögliche Parameter für Frosted sind Background intensity und
  Accent influence. Vor der Umsetzung ihre Wechselwirkung mit
  Glass intensity, AMOLED und Kontrast prüfen.
- [Sammlung](docs/design-concepts/frosted-fusion/02-sammlung.png) bleibt eine
  mögliche spätere Layoutvariante mit parallelem Bibliotheksraster und
  Detailvorschau. Vor einer Umsetzung Fokus, Auswahl, Rücknavigation und
  Ressourcenbindung prüfen. Eine separate Freigabe ist erforderlich.
- Der visuelle Layout-Editor wird als eigenständige Anwendung entwickelt.
  Die Vorschau zeigt Material, Kontrast, Layout und Größenwechsel mit
  synthetischen Covern und realistischen Zuständen. Sichere typisierte
  Parameter begrenzen Werte und erlaubte Varianten. Qobine Plasma validiert
  und rendert kompatible Definitionen. Austauschformat, Unterstützung
  je Profil und Umfang werden gesondert abgestimmt.
- Einstellbarkeit von Künstlerbildern, Playlistcovern, Abständen,
  Informationsdichte, Playercover und Metadatenfläche, Schriftgrößen im
  Player, unterstützten Anordnungen, Sichtbarkeit optionaler Angaben,
  Zeitleiste und Wiedergabesteuerung prüfen. Transportknöpfe und Zeitleiste
  müssen bei wechselnden Metadaten ihre Positionsstabilität behalten.
- Glas, Materialintensität, Animationsstärke und profilbezogene
  Symbolvarianten in den visuellen Layout-Editor einbinden, soweit das
  aktive Profil diese Parameter anbietet.

### 5C · Mini-Player

**Status:** geplant, separat freizugeben.

- Ausdrücklich aktivierbarer Wiedergabemodus mit Cover,
  Titel, Interpret, Transportsteuerung, Zeitleiste und optionaler Lautstärke.
  Er verwendet dieselbe Wiedergabeinstanz und denselben Zustand, unterstützt
  das aktive Design, lässt sich im Layout-Editor anpassen und bietet die
  Rückkehr zur Hauptansicht. Immer im Vordergrund nur anbieten, wenn KDE
  und Wayland das für diesen Modus zuverlässig unterstützen.
- **Komplexität:** hoch. Aufgaben für Layout, GSK-Effekte und Profilabnahme.
  Editor und Mini-Player separat prüfen. Risiken sind Kontrast,
  Rendererunterschiede, GPU-/RAM-Kosten und konsistente Vorschauzustände.

### 5D · Lokalisierung und Einstellungsorganisation

**Status:** geplant, separat freizugeben.

- Lokalisierungsarchitektur für Anwendungsbeschriftungen, dynamische Texte
  und pluralisierte Angaben festlegen. Einheitliche Sprachwahl einschließlich
  Systemvorgabe und geeignetem Fallback vorsehen. Übersetzungen prüfen und
  Arbeitsablauf für Beiträge dokumentieren.
- Kategorien, Beschriftungen und Auffindbarkeit der Einstellungen mit neuen
  Nutzern prüfen. Basisoptionen verständlich gruppieren. Gestaltungsvorschauen
  für erweiterte Layoutparameter bleiben Teil des eigenständigen Editors aus 5B.
- Übersetzte und lange Beschriftungen mit Tastatur, Skalierung und kleinen
  Fenstern prüfen.

## Phase 6 · Manga

**Status:** visuelle Konzepte geplant. Vollständige Umsetzung nach Abstimmung.

- Eigenständige helle und dunkle Manga-Layouts mit optionalem Einzelakzent.
  Unterschiedlich proportionierte, rechteckige, asymmetrische und rahmenlose
  Panels, eingeschobene Panels, Overframes und unterbrochene Rahmen bilden
  eine eigene Leseführung. Cover oder Bedienelemente können Panelgrenzen
  überschreiten, Vordergrundgrafiken benachbarte Rahmen überlagern.
- Tuschekonturen, Rasterpunkte, Schraffuren, Speedlines, expressive
  Typografie, Weißraum, klare Kontraste und optionale Sprechblasen für Hinweise
  und Tooltips unterstützen die Hierarchie. Bei Skalierung und knapper
  Fläche bleiben Aktionen, Fokus und Beschriftungen sichtbar und erreichbar.
  Grafiken stammen aus eigenen oder passend lizenzierten Quellen.
- Separate Hintergrund-, Bedien- und Vordergrundebenen, kontrollierte
  Überlagerungen und Maskierungen sowie profilspezifische Layoutvarianten
  für Fenstergröße und persönliche Maße prüfen. Dekoration bleibt
  durchlässig für Eingaben. Die spätere Designschnittstelle wahrt die
  Sicherheitsgrenzen für Community-Pakete.
- Designspezifische Anpassungen der eigenständigen Manga-Panels im visuellen
  Layout-Editor prüfen. Auswahl, Vorschau und zulässige Parameter verwenden
  dessen gemeinsames Einstellungsmodell.
- Lokale Graustufen-, Halftone- und Palettenfilter für Cover nur nach
  Prüfung von Technik, Urheberrecht und Qobuz-Nutzungsbedingungen
  freigeben. Originalcover bleiben erhalten. Export, dauerhafte Änderung
  und Weiterverbreitung sind ausgeschlossen.
  [Manga-Konzept und Recherche](docs/DESIGN-MANGA-CONCEPT.md)
- **Komplexität:** hoch. Erst mehrere Konzeptentwürfe, anschließend
  eigenständig prüfbare Profilaufgaben. Manuell Fokus, Lesbarkeit, Abstände
  und Überlagerungen auf kleinen und großen Displays prüfen.

## Phase 7 · Community-Designs

**Status:** geplant nach Frosted und Manga. Erfahrungen aus beiden
Profilen fließen in die versionierte externe Designschnittstelle ein.

Eine flexible, versionierte Schnittstelle für deklarative Community-Designs
definieren. Designpakete vor dem Anwenden validieren. Zulässig sind dokumentierte Parameter und
Layoutoptionen sowie kontrollierte CSS- und Grafikressourcen.
Pakete dürfen weder Plugins noch Skripte ausführen, externe Ressourcen
abrufen oder auf Zugangsdaten zugreifen. Größen begrenzen, Pfade und
Archivbestandteile validieren und bei Fehlern auf ein integriertes Design
zurückfallen. Format, Ressourcenregeln und Erstellung eigener Designs
für Autorinnen und Autoren dokumentieren.
Der eigenständige Layout-Editor bietet deklarative Anpassungsparameter
innerhalb derselben Größen-, Ressourcen- und Zugriffsgrenzen an, die
Qobine Plasma bei der Validierung durchsetzt.

### Langfristige Option · Design Studio

Ein mögliches separates Teilprojekt soll die Erstellung vollständiger
Designprofile mit eigenen Symbolen, Layoutstrukturen, Fenstergestaltungen,
Materialien und Animationen ermöglichen. Die Community-Designschnittstelle
liefert dafür die Grundlage. Architektur, Umfang und Zeitpunkt werden
gesondert abgestimmt.

## Phase 8 · Optionale Discord Rich Presence

**Status:** geplant. Discord Rich Presence wartet auf eigene Freigabe.

- Integration freiwillig und standardmäßig deaktiviert anbieten.
  Aktuellen Titel, Interpret, Album und Wiedergabefortschritt anzeigen.
  Albumcover und öffentlicher Qobuz-Titellink sind jeweils optional.
  Verhalten bei pausierter Wiedergabe einstellbar machen.
- Vorhandene Wiedergabemetadaten wiederverwenden. Die Funktion steht
  allen Designprofilen gemeinsam zur Verfügung. Lokale Dateipfade,
  Zugangsdaten und private URLs aus der Ausgabe ausschließen.
- Über lokale Discord-IPC ohne Discord-Benutzertoken kommunizieren.
  Native und Flatpak-basierte Discord-Installationen erproben und
  die Sandbox-Rechte auf den erforderlichen IPC-Zugriff begrenzen.
- Ereignisbasiert und mit geringem Ressourcenverbrauch aktualisieren.
  Die App übernimmt die Integration ohne zusätzlichen Hintergrunddienst.
  Fehlendes, geschlossenes oder neu gestartetes Discord behandeln.
  Den Status bei Deaktivierung und Programmende entfernen.
- Vor Umsetzung die unterstützten Discord-Schnittstellen,
  Bibliotheksoptionen, Lizenzierung und tatsächliche Darstellung
  mit beiden Installationsarten prüfen.
- **Komplexität:** mittel bis hoch. Die IPC- und Sandbox-Prüfung
  geht der Implementierung voraus. Manuell den Übergang zwischen
  Wiedergabe, Pause, Deaktivierung und Discord-Neustart abnehmen.

## Phase 9 · Qualitätssicherung, Performance und Sicherheit

**Status:** geplant. Die vorherige GTK-Basis wurde bereits separat geprüft.

- Unabhängig Wartbarkeit, Regressionen, Datenschutz, Speicherverwaltung,
  CPU/GPU/RAM, große Bibliotheken, Netzunterbrechungen, schnelle Titelwechsel,
  Auflösungen, fraktionale Skalierung, Barrierefreiheit und Kontraste
  unabhängig prüfen. Offene KDE-/KWin-Praxistests aus den Phasenberichten
  abarbeiten. Hardware- und Langzeittests schließen Speicherdruck,
  Standby, Wiedergabe, verschiedene Renderer und Fokuswechsel ein.
- Offene Nachweise aus [Phase 5A](docs/PHASE-5A.md#vorläufiger-abschlussstand)
  getrennt dokumentieren. Dazu gehören reale KWin-/Wayland-Renderer und
  Skalierung, Langzeitwiedergabe mit Ruhe-, Fokus- und Standby-Phasen,
  CPU-/GPU-/VRAM- und Speichermessungen sowie ein erneuter Sicherheitscheck
  für Abhängigkeiten, Wallet, TLS und den geschützten Flatpak-Profilzyklus.
  Die Live-Prüfung der Qobuz-Qualitätsstufen in beiden Streamingverfahren,
  einschließlich MP3 im Session-Modus, bleibt offen.
- Vollständige Flatpak-Paketierung, Installation, Aktualisierung,
  Deinstallation und Trennung vom Original testen. Verpflichtende
  GitHub-Statusprüfungen dürfen nicht wegen Dateipfadfiltern ausbleiben.
  Bestanden, fehlgeschlagen und nicht durchgeführt ausdrücklich dokumentieren.
- Eine adaptive automatische Rendererwahl prüfen. Lokale, repräsentative
  Benchmarks sollen die Eignung von OpenGL und Vulkan für Hardware und
  Design ermitteln. Ergebnisse lokal speichern und bei relevanten
  Hardware- oder Treiberänderungen neu bewerten. Frosted, Manga und
  Community-Designs können unterschiedliche Anforderungen haben.
  Die manuelle Wahl bleibt verfügbar. Die Prüfung umfasst weder
  Telemetrie noch externe Benchmarkskripte aus Designpaketen.
- **Komplexität:** hoch wegen Testmatrix und Praxishardware. Separate
  Funktions-, Last-, Sicherheits- und Paketchecks.

## Phase 10 · Repository-Bereinigung und GitHub-Projektauftritt

**Status:** geplant. Umbenennung und Branch-Löschungen benötigen eine
separate Freigabe.

- Ungenutzten Code, veraltete Prototypen, Abhängigkeiten, Ressourcen,
  Buildskripte und CI prüfen. Dokumentation konsolidieren und historische
  Berichte archivieren. Sicherheits- und Regressionstests erhalten.
  Alte Branches und Artefakte vor einer möglichen Entfernung prüfen.
  Keine pauschalen Löschungen, History-Rewrites oder Force-Pushes.
- Geplanten Repositorynamen `qobine-plasma`, README, Beschreibung,
  Projektidentität, aktuelle Screenshots der tatsächlich verfügbaren
  Designs, Installationsanleitung, Release-Dokumentation,
  Sicherheitsinformationen und Issue-Vorlagen vorbereiten. Lizenz,
  Copyright, Credits und Fork-Herkunft beibehalten.
- Den [Funktionsvergleich in der README](README.md#funktionsvergleich-mit-qobine)
  bei der Release-Abnahme gegen einen benannten Upstream-Stand und das
  aktuelle Plasma-Flatpak prüfen. Der Fork konzentriert sich auf die
  grafische Linux-Desktop-Anwendung für KDE Plasma und Wayland. Terminal-App,
  Webserver, Web-UI und RFID-Player bleiben als Upstream-Komponenten im
  Repository erhalten und liegen außerhalb des regulären Plasma-Flatpaks.
  Lizenz, Urheberrechtshinweise und Upstream-Verweise beibehalten.
- Den integrierten experimentellen Qobuz-Connect-Modus und den
  Disconnect-v2-Client getrennt nach Funktionsstand, Grenzen und Praxistests
  dokumentieren. Den separat bereitzustellenden Disconnect-v2-Server und
  die Protokollgrenze zu Upstream ausweisen.
- Den Geltungsbereich von Sicherheitsverbesserungen, Funktionstests und
  Supportzusagen benennen. Im Fokus stehen die GTK-Anwendung und das reguläre
  Linux-Flatpak. Gezielte Prüfungen gemeinsamer Komponenten und des separaten
  Disconnect-v2-Servers als solche ausweisen. Für die übernommenen
  Frontends keine Plasma-Abnahme oder Supportzusage aus Workspace-CI ableiten.
## Phase 11 · Release

**Status:** geplant. Stabile Veröffentlichung nach erfolgreicher
Praxiserprobung und ausdrücklicher Freigabe.

- Installationsanleitung, Versionshistorie, bekannte Einschränkungen
  und dokumentierte Upstream-Abweichungen in die Release-Dokumentation
  übernehmen. Funktionsvergleich und Geltungsbereich der Zusagen
  gegen den tatsächlich ausgelieferten Build bestätigen.
- Reproduzierbare Flatpaks, Aktualisierung und Rollback belegen. Eine
  nachvollziehbare Strategie für Upstream-Updates festlegen.
- **Komplexität:** mittel bis hoch. Aufgaben für Release-Dokumentation,
  reproduzierbaren Build und Ende-zu-Ende-Abnahme.

## Langfristige Optionen nach dem ersten Release

Eine erweiterbare Layoutengine kann freie Anordnung per Drag-and-drop,
individuell skalierbare Bereiche, eigene Layoutprofile mit Import und Export
und Anpassung an unterschiedliche Fenstergrößen ermöglichen. Ein separates
KDE-Plasma-Widget ist eine mögliche Ergänzung. Die eigenständige
Editor-Anwendung und Qobine Plasma können dafür den Validierungsvertrag
und kompatible GTK-Komponenten nutzen. Die vollständige Layoutengine bleibt eine Option
für die Zeit nach dem ersten Release.

## Zuordnung zur früheren Roadmap

| Früherer Planungspunkt | Aktuelle Zuordnung |
| --- | --- |
| 4A.2d · Meine Musik | 4A.4 |
| 4A.2e · Benutzerfreundlichkeit | 4A.5 |
| 4A.4 · Community-Designs | Phase 7 |
| 4B · Discord Rich Presence | Phase 8 |
| Phase 7 · Qualitätssicherung | Phase 9 |
| Phase 8 · Stabiles Release vorbereiten | Phasen 10 und 11 |

Historische Berichte behalten den damaligen Stand und ihre Phasennummern.
Der frühere Planungspunkt 4B für Discord ist weiterhin Phase 8 zugeordnet.
Die aktuelle Phase 4B behandelt Discover und Personalisierung.

## Zielplattform und CI

KDE Plasma auf Wayland bildet die primäre Entwicklungs- und Testplattform.
CachyOS ist die praktische Referenz. X11 bleibt ein Kompatibilitätsziel.
Andere Linux-Desktops können funktionieren. Windows und macOS gehören
nicht zur verpflichtenden Plasma-CI. Reguläre Prüfungen decken Linux
x86_64 und aarch64, Flatpak sowie GTK-Regressionen auf X11 und headless
Wayland mit AT-SPI ab. Der plattformübergreifende Upstream-Bestand
bleibt für seine eigenen Einsatzpfade erhalten.

## Gemeinsamer Ablauf

Die [Entwicklungsregeln](AGENTS.md) gelten in jeder Phase. Aktueller Ort
ist `Unbeugsamer/qobine_Cachy`, Branch `codex/cachy-gtk-modernization` und
[PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1). Keine zusätzlichen
PRs, Merges, Umgehung von Branch-Schutzregeln oder automatischen Releases.
Nach jeder implementierten Phase ein separat installierbares x86_64-Test-Flatpak
erzeugen, die Befunde und Grenzen festhalten und die nächste Phase freigeben
lassen.
