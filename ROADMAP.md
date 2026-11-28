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
Die Freigabe für Phase 2 ist ausstehend.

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

**Status:** geplant. Cover benötigen derzeit GVfs. Die GTK-Katalogsuche zeigt
Alben, Künstler und Playlists. Das gemeinsame Qobuz-Suchmodell liefert bereits
Titel.

- Bilder zentral und asynchron mit dem bestehenden reqwest abrufen. Einen
  begrenzten lokalen Cache, Deduplizierung und Grenzen für Parallelität, Größe
  und Wartezeit einführen. Netzwerk- und Dekodierfehler behandeln, Platzhalter,
  Wiederholbarkeit und Coverakzente erhalten, alte Ergebnisse bei schnellen
  Titelwechseln verwerfen. GTK-Hauptthread, sensible URL-Parameter und
  Authentifizierungsdaten vom Bildtransport beziehungsweise Logging freihalten.
  Nach Abnahme GVfs-Berechtigung erneut bewerten.
- Plasma und Wayland, PipeWire, MPRIS, Medientasten, Systemfarben/Akzentfarben,
  Auflösung/Skalierung, Portale und Dateiauswahl, Standby/Wiederaufwachen und
  Desktopintegration prüfen. GNOME-Hintergrunddienste vermeiden, Audioengine
  nur bei technischer Notwendigkeit anfassen.
- Globale Suche dauerhaft sichtbar und in allen Profilen erreichbar machen.
  Symbolverfügbarkeit unter Plasma prüfen. Vorhandene Qobuz-Schnittstelle
  wiederverwenden. Ergebnisse in **Alle, Titel, Alben, Künstler, Playlists**
  gliedern. Titel direkt abspielen sowie Favoriten, Playlists und Warteschlange
  unterstützen. Lokalen Bibliotheksfilter verbessern. **Ctrl+K** öffnet
  die globale Suche, **Ctrl+F** den lokalen Filter. Anfragen verzögern und
  veraltete abbrechen. Ladezustand, Fehler und leere Treffer berücksichtigen.
- **Komplexität:** hoch. Unabhängige Codex-Aufgaben für Bildpipeline, Suche
  und Desktopabnahme. Risiken sind falsche Cover, veraltete Suchergebnisse
  und fehlende Portale. Regressionstests mit künstlichen Netzwerkfehlern,
  schnellen Wechseln und realen Plasma-/Qobuz-Abläufen.

## Phase 3 · Sicherheit und Datenschutz

**Status:** Analyse und Entscheidung geplant. Der [Sicherheitsstand](gtk-module/QA.md#sicherheit-und-rechte)
hält die bisherigen Redigierungen und verbleibende SQLite- und Disconnect-Risiken fest.

- Konkrete Lösungen für Klartext-Token und Zugangsdaten, Secret Service bzw.
  KDE Wallet, sichere Migration, OAuth- und Sitzungsdaten erarbeiten.
- Query-Passwort bei Disconnect und Authentifizierungsheader mit
  Upstream-Kompatibilität untersuchen. TLS-Zertifikatsprüfung,
  Flatpak-Berechtigungen, lokale Rechte und vertrauliche Protokolldaten prüfen.
  Keine Telemetrie. Architektur- und Protokolländerungen vorher abstimmen.
- **Komplexität:** hoch. Getrennte Aufgaben für Bedrohungsmodell,
  Speicher-/Migrationsentwurf und Protokollvorschlag. Manuell gesperrte und
  fehlende Wallets, Rollback, native Installation und Flatpak prüfen.

## Phase 4 · Modulare Designarchitektur

**Status:** geplant. Originalprofil und die bisher modernisierte Oberfläche
sind vorhanden. Eine unabhängige Profilauswahl steht aus.

- **Original, Classic, Frosted und Manga** auf gemeinsamen Widgets, Layouts,
  zentralen Designparametern, profilbezogenem CSS, eigenen SVGs sowie
  konsistenten Abstands- und Typografieregeln aufbauen. Gemeinsame Funktionen
  und Anwendungslogik erhalten.
- Profil, System/Hell/Dunkel, kompatibles AMOLED, manuelle bzw. dynamische
  Akzente, Kompaktheit und Effektstärke unabhängig einstellbar machen.
- **Komplexität:** mittel bis hoch. Aufgaben für Einstellungsmodell,
  grundlegende Profile und Vergleichstests. Manuell Profilwechsel und
  Kontrast unter unterschiedlichen Farbschemata prüfen.

## Phase 5 · Frosted

**Status:** geplant. Standard erst nach Abnahme.

- Eigenes Musikclient-Design, inspiriert von Tidal und Apple Music. Schmale
  adaptive Navigation, kompakte Titellisten, dezente Hover-/Auswahlzustände,
  weniger Trennlinien, konsistente Typografie, klare Hierarchie und effiziente
  Flächennutzung. Titel links, zentrale Wiedergabe, Lautstärke und Extras rechts.
  Suche gut erreichbar halten. Album- und Playlistköpfe dynamisch gestalten.
- Halbtransparente Playerleiste, sanfte Kanten, coverbasierte Verläufe,
  subtile Effekte in Menüs und Navigation sowie weichgezeichneter Coverhintergrund
  im Vollbild. Effektstufen **Aus, Dezent, Intensiv**. GTK-/GSK-Unterstützung
  nutzen, KWin-Weichzeichnung und Desktop-Transparenz nicht voraussetzen.
  Hintergrundarbeit bei Coverwechseln cachen. Eine voll funktionsfähige
  Darstellung ohne Blur bereitstellen, ohne permanente Animationen oder
  aufwendige Lichtbrechung.
- **Komplexität:** hoch. Aufgaben für Layout, GSK-Effekte und Profilabnahme.
  Risiken sind Kontrast, Rendererunterschiede und GPU-/RAM-Kosten.

## Phase 6 · Manga

**Status:** visuelle Konzepte geplant. Vollständige Umsetzung nach Abstimmung.

- Eigenständige helle und dunkle Manga-Variante mit Schwarz-Weiß, optionalem
  Einzelakzent, Tuschekonturen, variablen Rahmen, Halftone, Schraffuren,
  Überschriften, Negativflächen, optional monochromen Covern und dezenten
  Speedlines.
- Asymmetrische Panels, Ausbrüche, Overframes, überstehende Cover und
  überlagerte Wiedergabeelemente erproben. Optionale Sprechblasen für Hinweise.
  Dynamik und Alltagstauglichkeit verbinden. Dekoration verdeckt keine
  Bedienelemente. Eigene oder passend lizenzierte Ressourcen einsetzen,
  keine fremden Manga-Seiten einbetten.
- **Komplexität:** hoch. Erst mehrere Konzeptentwürfe, anschließend
  eigenständig prüfbare Profilaufgaben. Manuell Fokus, Lesbarkeit, Abstände
  und Überlagerungen auf kleinen und großen Displays prüfen.

## Phase 7 · Qualitätssicherung

**Status:** geplant. Die vorherige GTK-Basis wurde bereits separat geprüft.

- Unabhängig Wartbarkeit, Regressionen, Datenschutz, Speicherverwaltung,
  CPU/GPU/RAM, große Bibliotheken, Netzunterbrechungen, schnelle Titelwechsel,
  Auflösungen, Plasma/Wayland, Barrierefreiheit und Kontraste überprüfen.
- Vollständige Flatpak-Paketierung, Installation, Aktualisierung,
  Deinstallation und Trennung vom Original testen. Verpflichtende
  GitHub-Statusprüfungen dürfen nicht wegen Dateipfadfiltern ausbleiben.
  Bestanden, fehlgeschlagen und nicht durchgeführt ausdrücklich dokumentieren.
- **Komplexität:** hoch wegen Testmatrix und Praxishardware. Separate
  Funktions-, Last-, Sicherheits- und Paketchecks.

## Phase 8 · Stabiles Release vorbereiten

**Status:** geplant. Veröffentlichung nach Praxistest und ausdrücklicher Freigabe.

- Aktuelle Screenshots der echten Anwendung, eine eigenständige
  GitHub-Präsentation, Installationsanleitung, Versionshistorie, bekannte
  Einschränkungen und Unterschiede zu Upstream pflegen.
- Reproduzierbare Flatpaks, Aktualisierung und Rollback belegen. Eine
  nachvollziehbare Strategie für Upstream-Updates festlegen.
- **Komplexität:** mittel bis hoch. Aufgaben für Release-Dokumentation,
  reproduzierbaren Build und Ende-zu-Ende-Abnahme.

## Gemeinsamer Ablauf

Die [Entwicklungsregeln](AGENTS.md) gelten in jeder Phase. Aktueller Ort
ist `Unbeugsamer/qobine_Cachy`, Branch `codex/cachy-gtk-modernization` und
[PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1). Keine zusätzlichen
PRs, Merges, Umgehung von Branch-Schutzregeln oder automatischen Releases.
Nach jeder implementierten Phase ein separat installierbares x86_64-Test-Flatpak
erzeugen, die Befunde und Grenzen festhalten und die nächste Phase freigeben
lassen.
