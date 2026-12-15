# Qobine Plasma · Entwicklungsplan

Qobine Plasma entwickelt den unter CachyOS mit KDE Plasma und Wayland erprobten
GTK-Fork Qobine Cachy distributionsübergreifend weiter. Rust, GTK4 und
Libadwaita bleiben die Grundlage. Ziele sind eine eigenständige Oberfläche,
auswählbare Designs, geringer Ressourcenverbrauch, sichere Verarbeitung von
Benutzerdaten, hochwertige zuverlässige Wiedergabe, installierbare Flatpaks und
einfache Upstream-Übernahmen. Der Fork ist weder eine offizielle KDE-Anwendung
noch ein offizieller Qobuz-Client.

## Phase 1 · Identität und Umbenennung

**Status:** Produktidentität und Dokumentation im Branch umgesetzt. Paket und
Profilwechsel sind in der [Phase-1-Übersicht](docs/PHASE-1.md) nachvollziehbar.
Phase 2 ist freigegeben und separat dokumentiert.

- Anzeigename **Qobine Plasma**, Programmdatei `qobine-plasma`, Flatpak-ID
  `io.github.unbeugsamer.QobinePlasma`. Der zukünftige Repository-Name ist
  `qobine-plasma`. Die tatsächliche Umbenennung erfolgt nach Abstimmung.
- App-ID, Desktop-Eintrag, AppStream, MPRIS, Konfiguration, Datenbank, Cache,
  Workflowpfade und Artefakte konsistent umstellen. Ein vorläufiges Symbol
  aus eigenen Branding-Vorschlägen verwenden.
- README, Installation, Aktualisierung, Changelog und Sicherheit pflegen.
  Tatsächliche Unterschiede zu Upstream und die Status implementiert,
  experimentell und geplant dokumentieren.
- Einen optionalen, sicheren Weg von Qobine Cachy anbieten. Die frühere
  Fork-Installation und das Originalprofil erhalten. Lizenz, Copyright und
  Upstream-Verweise beibehalten.
- **Komplexität:** mittel. Identität, Paket und MPRIS müssen übereinstimmen.
  Zwei getrennt prüfbare Codex-Aufgaben für Programm/Paket und Dokumentation/
  Branding/Profile. Manuelle Abnahme mit parallelen Installationen auf Plasma.

## Phase 2 · KDE-Integration, Bilder und Suche

**Status:** Die drei Teilaufgaben sind implementiert. Build, Regressionstests
und offene Plasma-Abnahme stehen im [Phase-2-Bericht](docs/PHASE-2.md).

1. **Bildabruf.** Ein eigener reqwest-Client lädt Cover asynchron per HTTPS.
   Parallelität, Wartezeit, Transfergröße und Caches sind begrenzt. Platzhalter,
   erneute Versuche und Coverakzente bleiben erhalten. Abgebrochene Anfragen
   können bei schnellen Wechseln keine alten Cover einsetzen. Die
   GVfs-Berechtigung ist aus dem Flatpak entfernt.
2. **Suche.** Die gemeinsame GTK-Oberfläche bietet eine sichtbare globale
   Katalogsuche mit **Alle, Titel, Alben, Künstler, Playlists**. **Ctrl+K**
   fokussiert die Suche. Titel nutzen die vorhandenen Wiedergabe-, Favoriten-,
   Playlist- und Warteschlangenaktionen. **Ctrl+F** öffnet auf Bibliotheksseiten
   den lokalen Filter. Kataloganfragen werden verzögert und bei neuen Eingaben
   abgebrochen. Suchstatus und Wiederholung werden im Suchbereich angezeigt.
3. **Desktopintegration.** MPRIS kann das GTK-Fenster anzeigen. Flatpak nutzt
   für die Sperre während der Wiedergabe das Desktop-Portal. Headless-Wayland
   und X11 wurden geprüft. Die praktische Abnahme unter KDE Plasma mit
   PipeWire, Medientasten, Systemfarben, Skalierung, Dateiportal und
   Standby/Wiederaufwachen steht aus.
4. **Komplexität und Abnahme.** Hoch, auf drei getrennt geprüfte
   Codex-Aufgaben verteilt. Die wichtigsten offenen Prüfungen sind der reale
   Qobuz-Betrieb, schnelle Coverwechsel in einer großen Bibliothek und das
   Zusammenspiel von KWin, Plasma-Portalen und Audioausgabe. Phase 3 ist für Kontoverwaltung und Analyse freigegeben.

## Phase 3 · Sicherheit und Datenschutz

**Status:** Phase 3A ist [umgesetzt und getestet](docs/PHASE-3A.md).
Phase 3B ist als [Sicherheitskonzept](docs/SECURITY-CONCEPT.md) dokumentiert.
Phase 3C.2 hat geschützte Speicherung im [isolierten Testprofil](docs/PHASE-3C2.md)
praktisch bestätigt. [Phase 3D](docs/PHASE-3D.md) konsolidiert den Speicher
unter der regulären App-ID mit einem dauerhaft getrennten Profil.
Der Praxistest von Phase 3D unter CachyOS mit KDE Plasma war erfolgreich.
[Phase 3E](docs/PHASE-3E.md) setzt das abgesicherte Disconnect-Protokoll um.
Die weitergehende Rollback-Strategie bleibt separat.

- **Phase 3C.1** erprobt Secret Service und XDG Secret Portal mit
  synthetischen Werten in einem [separaten Wallet-Prototyp](docs/PHASE-3C.md).
  Initialisierung und Wiederabruf sind unter CachyOS mit KDE Plasma und
  Wayland bestätigt. Der Wechsel auf einen neueren Probe-Commit ist
  ebenfalls bestätigt.
- **Phase 3D** verwendet die reguläre App-ID und ein neues dauerhaft
  geschütztes XDG-Profil. Der reguläre GTK-Build öffnet frühere
  Alpha-Profile nicht. Für die Umstellung ist eine einmalige neue
  Anmeldung vorgesehen. Die Anwendung importiert und löscht keine
  Profildaten. SQLite-Sperren schützen vor legacy Klartextschreibpfaden.
- **Phase 3E** verwendet für REST und SSE Disconnect v2 über HTTPS.
  Gruppenkennung und rotierbarer Zugangsschlüssel werden getrennt per
  Header übertragen. Der Dienst bindet standardmäßig an Loopback.
  Upstream und frühere Alpha-Gegenstellen benötigen ihr bisheriges
  Gegenstück. Ein interoperabler Übergang erfordert eigene Freigabe.
- **[Phase 3F.1](docs/PHASE-3F1.md)** behebt RUSTSEC-2026-0459 mit
  SQLx 0.9.1 und gebündeltem SQLite 3.54.0. Die SQLite-Migrationen,
  geschützte Profilidentität und Flatpak-Berechtigungen bleiben gleich.
  Der installierte x86_64-Build prüft seine tatsächlich eingebundene
  SQLite-Version in CI.
- **[Phase 3F.2](docs/PHASE-3F2.md)** prüft die implementierten
  Sicherheitsgrenzen und korrigiert den Umgang mit Weiterleitungen,
  privaten Diagnosen und temporären Cachedateien. Anbieterabhängige
  Änderungen an OAuth bleiben separat.
- Dauerhaft geschützt anmelden, eine vorhandene Sitzung nach Neustart und
  regulärem Update wiederherstellen und entsperrte System-Wallets ohne
  zusätzliche Abfragen nutzen. Token nur mit belegter Qobuz-Unterstützung
  automatisch erneuern. Sicherheits- und Anmeldestatus sichtbar machen.
- Kleinste Rechte, intakte TLS-Prüfung, etablierte Kryptografie, getrennte
  Schlüssel, redigierte Diagnosen und regelmäßige Abhängigkeitsprüfung
  vorsehen. Fehlende oder gesperrte Wallets sichtbar melden und Wiederholung
  anbieten. Ein flüchtiger Modus ist ausdrücklich freiwillig und muss
  sämtliche dauerhaften Geheimnispfade ausschließen.
- Konkrete Lösungen für Klartext-Token und Zugangsdaten, Secret Service bzw.
  KDE Wallet, sichere Migration, OAuth- und Sitzungsdaten erarbeiten.
- TLS-Zertifikatsprüfung, Flatpak-Berechtigungen, lokale Rechte und
  vertrauliche Protokolldaten auch bei künftigen Änderungen prüfen.
  Keine Telemetrie. Architektur- und Protokolländerungen vorher abstimmen.
- **Komplexität:** hoch. Getrennte Aufgaben für Bedrohungsmodell,
  Speicher-/Migrationsentwurf und Protokollvorschlag. Manuell gesperrte und
  fehlende Wallets, Rollback, native Installation und Flatpak prüfen.

## Phase 4A · Designarchitektur, Player und Bedienung

**Status:** [Phase 4A.1](docs/PHASE-4A1.md), die
[Profilauswahl aus 4A.2a](docs/PHASE-4A2A.md) und
[Navigation und Suche aus 4A.2b](docs/PHASE-4A2B.md) sind umgesetzt.
Der Nutzer hat 4A.2a unter CachyOS mit KDE Plasma und Wayland in allen
sechs Praxistests abgenommen. Er hat anschließend alle elf Praxistests
zu 4A.2b unter CachyOS mit KDE Plasma und Wayland bestanden.
[Playerleiste und Playergröße aus 4A.2c.1](docs/PHASE-4A2C1.md) sind
umgesetzt. 4A.2c.1 bestand unter CachyOS mit KDE Plasma und Wayland alle
Funktionstests. Die kompakte Playerleiste sparte weniger Platz als erwartet,
die kompakte Navigation brachte den größeren Gewinn. Jede weitere Teilphase
benötigt eine separate Freigabe.

1. **4A.1 · Erweiterbare Designarchitektur und versionierte Designschnittstelle.**
   Die [Schnittstelle v1](docs/DESIGN-INTERFACE.md) registriert Metadaten,
   Fähigkeiten, Standardwerte, eingebettete Styles und das gemeinsame
   Playerlayout. Profil, Farbschema, Akzent, Dichte und Effektstärke
   bleiben unabhängige Einstellungen. Effekte sind in den beiden
   bestehenden Ansichten deaktiviert. Die Grenzen für externe Pakete
   sind dokumentiert.
   Die Playerleiste kann umbrechen. Die zweite Nachbesserung hält
   die Navigation nach dem KWin-Praxistest in der Hauptansicht
   dauerhaft sichtbar. GTK berücksichtigt weiterhin die Eigenmaße des Inhalts.
2. **4A.2 · Integrierte Profile, Navigation, Player und Suche.**
   Die Teilphasen werden getrennt freigegeben.

   - **4A.2a · Original, Classic und Profilauswahl.** Die integrierten
     Profile verwenden die gemeinsame Architektur. Die Auswahl speichert
     die Profil-ID und zeigt die bearbeitbaren Optionen des aktiven Profils.
   - **4A.2b · Stabile, kompakte Navigation und gemeinsame Suchbedienung.**
     Die unabhängige Navigationswahl bietet Standard mit Symbolen und
     Text sowie Kompakt mit symbolischen GTK-Icons, Tooltips,
     barrierefreien Namen, Tastaturfokus und sichtbarer Auswahl.
     Beide Modi verwenden dieselbe scrollbare Liste und feste
     Seitenleiste. Profilstandards sind möglich. Der Katalog hat eine
     Lupenschaltfläche pro sichtbarer Kopfzeile. Ctrl+K führt zur
     Qobuz-Suche, Ctrl+F filtert die aktuelle Bibliotheksansicht oder
     Playlist. **Adaptiv** bleibt vorgemerkt. Ein automatischer
     Beschriftungswechsel setzt stabil nachgewiesene Hysterese und
     geeignete Größenmessung unter KWin voraus. Die Widgets und Aktionen
     sollen dabei eingehängt bleiben.
   - **4A.2c.1 · Gemeinsame Playerleiste und individuelle Playergröße.**
     Original und Classic verwenden gemeinsam gruppierte Wiedergabesteuerung,
     Lautstärke und Ausgabewahl. Tooltips zeigen vollständige Metadaten.
     Katalogqualität ist ausdrücklich gekennzeichnet. Standard und Kompakt
     ändern Covergröße und Abstände unabhängig von Bibliotheksdichte und
     Designprofil. Die Wahl bleibt beim Profilwechsel und nach Neustart erhalten.
   - **4A.2c.2 · Now Playing und abschließende Playeroptimierung.**
     [Umgesetzt und funktional unter Plasma/Wayland abgenommen](docs/PHASE-4A2C2.md).
     Original und Classic bieten einen
     eigenen Vollbildbereich mit adaptivem Cover, deutlichen Titel-,
     Interpreten- und Albumdaten, Wiedergabesteuerung, Zeitleiste, Lautstärke,
     Ausgabewahl, Favoriten und einblendbarer Warteschlange. F11 und Esc
     bleiben verfügbar. Katalogwerte sind als solche gekennzeichnet.
     Tatsächliche Ausgabequalität ausweisen, sofern sie künftig belegbar
     ist. Kontrast, Skalierung und Lesbarkeit auf Monitoren und Fernsehern
     praktisch prüfen. Profilspezifische Hintergründe und Anordnungen
     gehören zur jeweiligen Designphase.
3. **4A.3 · Playlist Shuffle Play und Wiedergabeverbesserungen.**
   [Umgesetzt](docs/PHASE-4A3.md). Vollständiger geprüfter Playlistabruf
   mit Paginierung, lokale Shuffle- und Repeat-Modi, gemeinsames GTK-Menü
   und MPRIS. Unter CachyOS mit KDE Plasma und Wayland wurden 15 von
   15 Prüfpunkten bestanden. Gespeicherte Qobuz-Playlistreihenfolgen
   bleiben erhalten.
4. **4A.4 · Bibliotheksübergreifende Suche „My Music“.**
   [Umgesetzt](docs/PHASE-4A4.md). Favorisierte und gespeicherte Inhalte
   einschließlich bestätigter Playlist- und Albumtitel durchsuchen.
   Fundstellen nach Titel-ID zusammenfassen. Die Suchansicht zeigt
   Ladezustand, Fehler und belegte Vollständigkeitsgrenzen und arbeitet
   mit einem aktualisierbaren Index im Arbeitsspeicher. Unter CachyOS mit
   KDE Plasma und Wayland wurde die grundlegende Funktion bestätigt.
   Die vollständige Einzeltestmatrix bleibt offen.
5. **4A.5 · Benutzerfreundlichkeit und individuelle Darstellungsgrößen.**
   [Praktische Abschlussabnahme für `1dd2ec1` bestanden](docs/PHASE-4A5.md#abschluss-nach-der-plasma-abnahme).
   Die Nachbesserung liefert ein direktes Suchfeld, sichtbare Suchoptionen,
   lokale Filterfelder und gerenderte Gruppenüberschriften. Die kompakte
   Navigation und der Player bleiben gemeinsame Komponenten.
   Für das Hauptfenster gilt ein gemeinsames Bedienminimum. Discover
   zeigt redaktionelle Playlistbilder in einem Breitformatbereich.
   Albumkacheln richten Bilder und Beschriftungen zeilenweise aus.
   Vollständige Screenreader- und Skalierungsspezialtests bleiben offen.
   Alle Ansichten aus Sicht neuer Nutzer prüfen. Bestehende Bedienelemente
   verständlicher gruppieren und Einstellungen, Konto, Suche, Filter und
   Sortierung leichter auffindbar machen. Aktive Filter und Sortierung
   kennzeichnen. Einheitliche Symbole, Bezeichnungen und Tooltips einsetzen
   und eine zentrale Übersicht der Tastenkürzel anbieten. Albumcovergröße,
   Titelzeilenhöhe und Covergröße in Titellisten unabhängig vom Design
   einstellbar machen. Flexible Layoutvarianten für spätere Profile
   berücksichtigen. Bei gleichbleibender Fenstergröße sollen
   Player-Schaltflächen und Zeitleistenbreite trotz wechselnder Titel-,
   Interpreten- und Albumtexte stabil bleiben. Metadatenbereiche begrenzen
   und vollständige Tooltips vorsehen. Die App-Lautstärke leichter
   erreichbar machen und direkt sichtbare Regler für Standard und
   Now Playing prüfen. Compact bleibt platzsparend.
   Eine Aktion zum erneuten Mischen der ganzen Queue, einschließlich
   gespielter Titel, soll den laufenden Titel erhalten. Shuffle der
   verbleibenden Titel, vollständiges Reshuffle und Playlist Shuffle
   Play verständlich benennen und ihre Zustände sichtbar machen.
   Auswirkungen des Reshuffle auf Duplikate, ursprüngliche Reihenfolge,
   Repeat und MPRIS prüfen.

Komplexität mittel bis hoch. Die Schnittstelle und ihre Sicherheitsgrenzen
bilden die Grundlage für die späteren Teilaufgaben.

## Phase 5 · Frosted und individuelle Gestaltung

### 5A · Frosted / Floating Glass

**Status:** Das bestehende Frosted-Profil verbindet unter dem internen
Arbeitsnamen [Frosted Fusion](docs/design-concepts/frosted-fusion/) die
Editorial-Struktur mit dem schwebenden Dock und der atmosphärischen
Now-Playing-Ansicht. Die praktische und gestalterische Abnahme steht aus.
Frosted ist als Hauptdesign und als Standard für Neuinstallationen nach
ausdrücklicher Freigabe vorgesehen. Classic ist der aktuelle Standard
und bleibt die zurückhaltende Alternative. Original bietet die native
GTK-Gestaltung. Manga ist als experimentelles Spezialdesign vorgesehen.
Community-Designs bleiben separat geplant. Gespeicherte Präferenzen
haben auch bei einem späteren Wechsel der Standardvorgabe Vorrang.
[Phasenbericht](docs/PHASE-5A.md)

Die Zwischenprüfung vor 5B umfasst die weicheren Fensterränder, die
getrennten Kopfgruppen, rahmenlose Player-Metadaten und optionalen
Lauftext. Sie dokumentiert zusätzlich die Korrekturen an Rust-Abhängigkeiten,
MPRIS und Bibliotheksabrufen sowie die verbleibenden Prüfpunkte.
[Zwischenprüfung](docs/PHASE-5A-STABILITY.md)

Die Ressourcenprüfung vor 5B misst Bibliotheksaufbau und Profilwechsel
getrennt. Sie reduziert den Speicherbedarf von Titelmenüs und Covertexturen
und prüft die Freigabe von Ressourcen bei ausgeblendeten Ansichten.
[Speicheranalyse](docs/PHASE-5A-MEMORY.md)

Die anschließende Ressourcenprüfung verfolgt Detailseiten, Titelzeilen
und Texturen über wiederholte Navigationsrunden. Sie behebt Haltezyklen
und bewertet die mögliche Virtualisierung der Titellisten.
[Detailnavigation und Ressourcenlebenszyklen](docs/PHASE-5A-NAVIGATION-MEMORY.md)

Die anschließende Optimierung ergänzt eine profilunabhängige Rendererwahl,
virtualisiert Favorite Tracks als Pilot und begrenzt die Speichergewichte
der Katalog-Caches. Weitere Titellisten folgen nach der praktischen Abnahme
des Favoriten-Piloten und gesonderter Freigabe.
[Renderer, Favoriten und Cache](docs/PHASE-5A-RENDERER-LISTS-CACHE.md)

Ein zeitgemäßer Mittelklasse-PC mit Hardwarebeschleunigung bildet die
Referenz für Frosted und vergleichbar aufwendige Profile. Hochwertige
Glasmaterialien, Hintergrundunschärfe und kurzzeitige Animationen dürfen
bei Interaktionen moderat mehr CPU, GPU und Speicher beanspruchen.
Wiedergabe und Stillstand sollen dauerhaft wenig Ressourcen benötigen.
Softwaremessungen dienen der Regressionsprüfung. Flüssigkeit und visuelle
Qualität werden auf Referenzhardware abgenommen. Original, Classic sowie
abschaltbare Glas- und Bewegungseffekte bieten sparsame Optionen.

- Eigenes Musikclient-Design, inspiriert von Tidal und Apple Music. Eine
  schwebende Navigation, kompakte Titellisten, dezente Hover-/Auswahlzustände,
  weniger Trennlinien, konsistente Typografie, klare Hierarchie und effiziente
  Flächennutzung. Titel links, zentrale Wiedergabe, Lautstärke und Extras rechts.
  Suche gut erreichbar halten. Album- und Playlistköpfe dynamisch gestalten.
- Halbtransparente Playerleiste, sanfte Kanten, coverbasierte Verläufe,
  subtile Effekte in Menüs und Navigation sowie weichgezeichneter Coverhintergrund
  im Vollbild. **Glass effects** schaltet die Effekte ein oder aus.
  **Glass intensity** begrenzt die Materialstärke auf 20 bis 80.
  GTK und GSK rendern innerhalb des Fensters.
  Hintergrundarbeit bei Coverwechseln cachen. Eine voll funktionsfähige
  Darstellung ohne Blur bereitstellen, ohne permanente Animationen oder
  aufwendige Lichtbrechung.
- **Animation strength** bietet unabhängig vom Glas Off, Reduced, Normal
  und Enhanced. Systemseitig reduzierte oder deaktivierte Bewegung hat
  Vorrang. Frosted bezieht seine Navigations- und Transportsymbole aus
  lokal eingebetteten SVG-Ressourcen.
- Die fensterbreite Leiste hält Identität, Suche, Konto, Einstellungen
  und Fenstersteuerung stabil. Seitentitel und Werkzeuge gehören zum
  jeweiligen Inhalt. GTK begrenzt die Unschärfe auf die überlagernden
  Seitenwerkzeuge und den Player. Die gemessenen Scrollabstände halten
  die ersten und letzten Einträge frei. Kopfaktionen und Player reagieren
  mit kurzen Hover- und Druckanimationen. Der Player übernimmt die wirksame
  Akzentfarbe in getönten Flächen, Lichtkanten und Reglerständen. Optionaler
  Lauftext für abgeschnittene Metadaten hat einen sanften Rücklauf.
  Native GTK-/Libadwaita-Preferences gruppieren Darstellung, Farben,
  Navigation und Player, Bibliothek sowie Glas und Bewegung.

Frosted verwendet ein oben ausgerichtetes, bei Bedarf scrollbares Dock.
Die Strukturen des Editorial-Entwurfs prägen die fensterbreite Kopfzeile,
die Bibliotheksüberschriften, die adaptive Albumspalte und die breite
Playerleiste mit Transport in der Mitte. Now Playing verwendet die
maskierte Covertextur und eine gemeinsame untere Steuerfläche. Allgemeine
Aktionen und Schließverhalten stehen unter Preferences → General.
Ein gemeinsames Abstands-, Typografie- und Materialsystem stimmt Dock,
Bibliothek, Detailseiten und Player aufeinander ab. Die Effekte bleiben
anwendungsintern. Die gestalterische Abnahme steht aus.

Discover verwendet in Frosted denselben festen Werkzeugbereich wie die
Bibliothek. Die Einstellungen gliedern sich in General, Appearance,
Layout, Playback, Storage und Graphics. Now Playing ergänzt die Bühne
um einen zentrierten Player mit sichtbaren Idle-Bedienelementen und
eine einblendbare, anheftbare Warteschlange.
[Bedienkonsistenz und Immersive Now Playing](docs/PHASE-5A.md#bedienkonsistenz-und-immersive-now-playing)

Die anschließenden Interaktionskorrekturen stabilisieren Cover und
Metadaten bei Titelwechseln, trennen Maus- und Tastaturfokus und
reservieren der sichtbaren Queue eigenen Platz. Gemischte deutsche
und englische Beschriftungen bleiben ein Punkt für die spätere
einheitliche Lokalisierung.
[Interaktionskorrekturen und Materialstabilität](docs/PHASE-5A.md#interaktionskorrekturen-und-materialstabilität)

Die Coverhöhe stabilisiert die vertikal zentrierte Bühne. Auf breiten
Fenstern wächst das Standarddock innerhalb fester Grenzen. Favorite
Tracks und Queue teilen sich mit ihrem Seitenkopf eine begrenzte
Inhaltsspalte. Die Raster nutzen weiterhin die verfügbare Breite.
[Bühnenzentrierung und adaptive Proportionen](docs/PHASE-5A.md#bühnenzentrierung-und-adaptive-proportionen)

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
  Dort werden unterstützte Layoutparameter bearbeitet und mit
  synthetischen Inhalten vorab dargestellt. Qobine Plasma verarbeitet,
  validiert und rendert kompatible Design- und Layoutdefinitionen.
  Die gemeinsame Designschnittstelle definiert die zulässigen Parameter
  und Grenzen. Austauschformat und Umfang werden gesondert abgestimmt.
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
  Auflösungen, Plasma/Wayland, Barrierefreiheit und Kontraste überprüfen.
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
