# Phase 3F.2 · Sicherheits- und Datenschutzprüfung

Der Bericht beschreibt eine Quellcodeprüfung mit gezielten Regressionstests.
Der Schwerpunkt ist die reguläre Linux-GTK-App mit Flatpak, einschließlich
ihrer gemeinsam genutzten Module und des separaten Disconnect-v2-Servers.
Die übrigen Frontends wurden bei den gemeinsamen Pfaden und produktiven
Konsolenausgaben betrachtet. Externe Anbieter und die Host-Laufzeit bilden
eigene Vertrauensgrenzen.

## Befunde und Status

| Schweregrad | Geltungsbereich | Befund und Stand |
| --- | --- | --- |
| Hoch | Gemeinsamer Qobuz-Client | **Behoben.** Standardweiterleitungen konnten Qobuz-spezifische Header oder die OAuth-Abfrage aus der vorgesehenen Verbindung herausführen. API, Signaturprüfung und Codeaustausch verwenden jetzt HTTPS, ohne Redirects und ohne Referrer. |
| Mittel | GTK, gemeinsame Wiedergabe und Connect | **Behoben.** Normale Diagnosen enthielten Titel, IDs, Geräte- und Sitzungsdaten oder vollständige Cachepfade. Fehler von Medienbibliotheken konnten signierte URLs enthalten. Die Aufrufer protokollieren feste Texte, Fehlerkategorien oder Statuscodes. GTK, Web und der eigenständige Connect-Player lassen im Rust-Logger nur geprüfte Projektquellen zu. |
| Mittel | Gemeinsamer Audiocache | **Behoben.** Ein vorhersehbarer temporärer Dateiname konnte vorhandenen Links folgen. Beide Medienpfade öffnen zufällige private Dateien im Zielverzeichnis und veröffentlichen eine vollständige Datei durch Umbenennen. Bestandspfad und Bibliotheksdaten bleiben kompatibel. |
| Niedrig | Flatpak-Wallet | **Behoben.** Umschläge mit mehreren Hardlinks werden wie andere unzulässige Dateitypen zurückgewiesen. Ein fehlgeschlagener Zugriff überschreibt oder entfernt den gespeicherten Umschlag nicht. |
| Mittel | GTK-OAuth und Qobuz | **Teilweise behoben.** WebKit unterbindet unverschlüsselte Navigation und akzeptiert den vorgesehenen Loopback-Rücksprung mit genau einem nicht leeren Code und ohne Fragment. `state` und PKCE sind in der implementierten Anbieter-Schnittstelle nicht belegt. Die Transaktionsbindung über die kurzlebige WebKit-Sitzung und aktuelle Browserinstanz ersetzt diese OAuth-Mechanismen nicht. |
| Mittel | Externe Browseranmeldung der übrigen Frontends | **Teilweise behoben.** Der lokale Anmeldepfad bindet nur an Loopback und der Listener endet bei Erfolg oder Fehler. Headless-Anmeldung erlaubt weiterhin bewusst einen HTTP-Rücksprung von einem anderen Gerät im LAN. Das Netz, der Browser und die Aufrufumgebung sind dabei Vertrauensgrenzen. |
| Mittel | Standardhost, Flatpak-Laufzeit und manuell freigegebene Pfade | **Offen.** Ein kompromittiertes Benutzerkonto, Portal oder Secret-Service-Anbieter kann aktive Sitzungen beeinflussen. Benutzerdefinierte Cachepfade, systemweite Protokollierung von GTK/WebKit und tatsächliche Runtime-Patches unterliegen eigenen Voraussetzungen. |
| Hoch bei Altinstallationen | Qobine-Upstream, Alpha- und andere Frontend-Profile | **Außerhalb des geschützten GTK-Profils.** Frühere SQLite- oder URL-Klartextwerte und Kopien in Protokollen bleiben möglich. TUI, Web und RFID übernehmen den geschützten GTK-Speicher durch diese Phase nicht. Frühere Profile werden nicht automatisch geöffnet, importiert oder gelöscht. |

Für OAuth bleiben ein verifizierter `state`-Rundlauf und, sofern vom Server
unterstützt, S256-PKCE mit Verifier beim Austausch die vorgesehenen
Lösungsoptionen. Der vorhandene Code nutzt `ext_app_id`, `redirect_url`
und den Qobuz-spezifischen `code_autorisation`. Anbieterunterstützung für
zusätzliche Parameter, serverseitigen Tokenwiderruf oder einen anderen
Redirect muss vor einer Protokollumstellung bestätigt werden. Für
Headless-Clients kommen ein getrennt freigegebener HTTPS-Rückkanal oder
die bewusste manuelle Übergabe ohne LAN-Listener infrage. Diese
Protokollentscheidungen bleiben offen.

## Verifizierte Sicherheitsgrenzen

- **Konto und Disconnect.** Natives Linux sucht separate Records über
  libsecret in der Default-Collection von Secret Service. Flatpak fordert
  den app-gebundenen Schlüssel per Unix-FD beim XDG Secret Portal an.
  Der Portal-Pfad prüft App-ID, Antwort und Größenrahmen. Eine gesperrte
  oder fehlende Wallet führt zu einem sichtbaren Fehler mit Wiederholung.
  Der Code wechselt nicht auf Klartext. Logout entfernt den aktiven lokalen
  Qobuz-Record vor dem Beenden. Ein Fehler beim Entfernen lässt die
  Anmeldung sichtbar bestehen. Der separat konfigurierte Disconnect-Record
  bleibt erhalten. Alte Sicherungskopien und serverseitige Sitzungen werden
  durch lokales Logout nicht gelöscht.
- **Schlüssel und private Dateien.** HKDF-SHA-256 verwendet App-ID,
  Formatversion und Record-Typ. ChaCha20-Poly1305 authentifiziert den
  Umschlag mit frischem 96-Bit-Nonce. Der Schlüssel bleibt im Prozess.
  Die App schreibt nur Ciphertext
  in private temporäre Dateien, synchronisiert und ersetzt atomar.
  Die SQLite-Prüfung kontrolliert Besitzer, Dateityp, Linkzahl und
  Rechte der Datenbank samt vorhandenen Begleitdateien. Die bestehenden
  Trigger verweigern Klartext in den geschützten Tabellen. Das
  Profil setzt vertrauenswürdige XDG-Vorfahrpfade voraus. Die Prüfungen
  verhindern keinen gleichzeitigen Eingriff durch dasselbe Benutzerkonto.
- **TLS.** Die API verwendet die reguläre Vertrauenskette und
  Hostnamenprüfung. Medien verwenden getrennte HTTPS-Clients ohne
  Qobuz-Authentifizierungsheader. Sie können CDN-Weiterleitungen über
  HTTPS benutzen. Das Cover-Subsystem verwendet einen eigenen Client
  mit URL-Prüfung und begrenzten Weiterleitungen und Antwortgrößen.
  HTML- und Medienanfragen werden nicht als Telemetrie erweitert.
  Die Aufrufe für Qobuz-Streamingberichte zur Künstlervergütung und
  ihre Nutzdaten bleiben erhalten.
- **Disconnect v2.** Gruppenkennung und Bearer-Secret sind getrennt.
  REST und SSE prüfen denselben Gruppenverifier. Der HTTPS-Listener
  bindet standardmäßig an Loopback und akzeptiert keine Legacy-URLs.
  Ein Gruppenschlüssel vertraut allen Gruppenmitgliedern. Geteilte
  Schlüssel sind keine individuellen Geräteidentitäten. Proxy-Logregeln
  und TLS am Backend bleiben Aufgabe des Betreibers.
- **Sandbox.** Das ursprüngliche Manifest dieser Phase ermöglicht
  Netzwerk, Wayland mit X11-Fallback, IPC, Audio, DRI und den eigenen
  MPRIS-Busnamen. Der Secret-Service-Dienst des Hosts wird dem Flatpak
  nicht direkt freigegeben. Gespeicherte Daten bleiben im Profil
  `qobine-plasma-protected` unter der regulären App-ID.

## RustSec und Laufzeit

Der erneute Audit mit [RustSec-Stand `3eebb90`](https://github.com/RustSec/advisory-db/commit/3eebb903ba6c43f60c57dc0e15fa61eef06231d1)
meldete **keine bekannten Schwachstellen** in der geprüften Workspace-
Lockdatei und fünf Hinweise auf fehlende Wartung. Es wurden keine
Advisories ausgeblendet. SQLite ist weiterhin auf der korrigierten
Version. Der frühere RSA-Pfad fehlt weiterhin im aufgelösten Workspace.
Die Prüfung trennt die GTK-Paketauflösung von der Feature-Vereinigung
eines vollständigen Workspace-Builds.

| Hinweis | Geltungsbereich und Bewertung |
| --- | --- |
| [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543) · `chrono` 0.4.45 | Laufzeitcode im GTK-Build über `tokio_schedule`. Beobachtungsbedarf im gemeinsamen Zeitplanungs-Pfad. Aktuell gibt es keinen korrigierten kompatiblen Drop-in-Stand laut Advisory. |
| [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436) · `paste` 1.0.15 | Proc-Makro im breiteren Workspace, unter anderem über Bildformatfunktionen. Der separat aufgelöste GTK-Flatpak-Build zieht es nicht ein. Die Feature-Vereinigung im Workspace kann den Bildpfad erweitern. |
| [RUSTSEC-2026-0371](https://rustsec.org/advisories/RUSTSEC-2026-0371) · `zbus_names` 4.3.5 | Laufzeit- und Build-Abhängigkeit im D-Bus-Verbund von GTK. Künftige zbus-Updates gemeinsam mit Namensvalidierung, MPRIS und Portalen prüfen. |
| [RUSTSEC-2026-0370](https://rustsec.org/advisories/RUSTSEC-2026-0370) · `zvariant` 5.15.1 | D-Bus-Serialisierung im Build und zur Laufzeit. Fehlerhafte Eingaben an D-Bus-Schnittstellen bleiben Teil künftiger Regressionen beim Aktualisieren des Verbunds. |
| [RUSTSEC-2026-0372](https://rustsec.org/advisories/RUSTSEC-2026-0372) · `zvariant_derive` 5.15.1 | Proc-Makro im GTK-Build. Der generierte Code wird verwendet. Das Makro wird nicht als eigene Laufzeitkomponente ausgeliefert. |

Diese Hinweise begründen eine Weiterbeobachtung. Ein isolierter Austausch
würde kompatible D-Bus- und Zeitplanungs-APIs berühren. GNOME Platform 50
liefert eigene Systembibliotheken, insbesondere WebKitGTK, GTK, GLib und
TLS-Bibliotheken. Hostseitig sind Kernel, Treiber, Flatpak, D-Bus, Portal
und Keyring vom Systemstand abhängig. RustSec bewertet diese
Komponenten nicht. Im lokalen Test lief die GNOME-Platform-Ref mit
Commit `47406407f781`. Das ist ein Testnachweis für die verwendete
Laufzeit, keine Bewertung aller Runtime- oder Hostpakete.

## Tests und Rollback

- Ein lokales x86_64-Bundle wurde über das synthetische 3F.1-Profil
  installiert. Die App meldete SQLite 3.54.0. Ohne Portal schlugen
  Lesen und Entfernen fehl und beide Umschläge blieben bytegleich.
  Nach Start des simulierten Secret-Portals waren Konto, Disconnect
  und Lautstärke erneut lesbar. Beim Offline-Start bis zum GTK-Kontodialog
  erschienen die synthetischen Konto- und Gerätewerte nicht im Log.
  Die lokale Abmeldeoperation entfernte nur den Qobuz-Record.
  Disconnect und vier isolierte Altprofil-Marker blieben bytegleich.
- 56 Linux-Workspace-Tests, sechs Qobuz-Client-Tests und 14 GTK-Tests
  einschließlich Displaytest im GNOME-50-SDK. Ein separater lokaler
  Disconnect-Test mit temporärer CA bestätigte TLS, abgewiesene
  Zertifikate, REST, SSE und Schlüsselrotation. Formatprüfung,
  Workspace-Clippy, GTK-Clippy und Workflow-Validierung wurden ausgeführt.
- Neu abgesichert sind HTTP- und Redirect-Ablehnung an der Qobuz-API,
  redigierte Medienfehler, temporäre Cachedateien gegenüber Links,
  Ablehnung von Hardlinks im Wallet-Pfad, sichtbare Retry-Zustände
  und der exakte OAuth-Rücksprung. Die Qobuz-Unit-Tests laufen jetzt
  auch in der PR-Matrix. Das installierte x86_64-Paket prüft weiterhin
  `--sqlite-version` vor Upload. [PR-Prüfungen](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
- Vor dem unten dokumentierten Anwender-Praxistest waren echte Qobuz-Anmeldung und
  Vergütungsberichte mit realer Wiedergabe, Plasma/Wayland auf
  Benutzerhardware, KWallet-Dialoge und natives Secret Service in
  einer echten Benutzersitzung, Disconnect hinter einem Betreiberproxy
  sowie eine Prüfung sämtlicher Schwachstellen von GNOME-Runtime und Host
  noch ausstehend.

Ein regulärer Rollback setzt ein kompatibles Paket mit den aktuellen
Sicherheitskorrekturen voraus. App-ID, Schema, Portal-Ableitung und
Umschlagformat sind für 3F.1 und 3F.2 identisch. Der ältere 3F.1-Build
enthält die hier korrigierten Transport- und Diagnosepfade. Phase 3E
enthält zusätzlich die verwundbare SQLite-Version. Für produktive Nutzung
kommt ein erneut gebauter, korrigierter Stand infrage. Eine geschützte
Sicherung eines konsistenten Profils ist getrennt zu behandeln.
Ein Profil oder Backup allein garantiert keinen späteren Wallet-Schlüssel.


## Nachbesserung nach dem CachyOS-Praxistest

Der Anwender bestätigte Anmeldung, Bibliothek, Wiedergabe und redigierte
Terminalausgaben unter CachyOS mit KDE Plasma. Bei der Abmeldung blieben
Titel, Interpret und Cover sichtbar. Der bisherige Ablauf löschte den
lokalen Qobuz-Eintrag, beendete die Anwendung und behielt die in SQLite
gespeicherte Warteschlange. Beim nächsten Start war deren Inhalt bereits
vor der Kontowiederherstellung sichtbar. MPRIS hatte zudem für eine leere
Warteschlange kein Signal mit leeren Metadaten gesendet.

Nach erfolgreicher Entfernung des Qobuz-Eintrags setzt GTK Playerleiste
und Vollbild zurück und trennt die alte Bibliotheks- und Detailansicht
vom Fenster. Anschließend endet der GTK-Eventloop. Verspätete Antworten
können damit keine alte Ansicht erneut sichtbar machen. Der Hauptprozess
bricht den laufenden Playerloop und die gemeinsame Wiedergabe ab, stoppt
die Audioausgabe und löscht die gespeicherte Warteschlange. Damit sich
Abbruch und Löschen nicht mit einem halbfertigen Warteschlangenschreibvorgang
überschneiden, laufen die beiden SQL-Schritte zum Speichern als Transaktion.
MPRIS veröffentlicht leere Metadaten und `Stopped` und stellt Position null
bereit.

„Abmelden und beenden“ bleibt die Aktion. Nach erneutem Start beginnt GTK
mit leerer Wiedergabe. Nur ein erfolgreich wiederhergestelltes gespeichertes
Konto kann seine Warteschlange laden. Eine erneute interaktive Anmeldung
übernimmt keine vorherige Warteschlange. Automatisch wiederaufgenommene
Verbindungen zu Connect und Disconnect warten auf die Kontoaktivierung.
Fehler beim Entfernen des Wallet-Eintrags lassen das Konto wie bisher aktiv. Einstellungen,
Audiocaches, Profile und der getrennte Disconnect-Eintrag bleiben erhalten.

Die Quellcode- und Fixture-Prüfungen der Nachbesserung sind vom bestätigten
Praxistest des vorigen Pakets getrennt. Eine echte erneute Anmeldung und
Abmeldung mit dem korrigierten Paket auf CachyOS bleibt ein Praxistest.


Die synthetischen Regressionen prüfen leere Metadaten und `Stopped`
für MPRIS, Löschung der gespeicherten Warteschlange und erneuten Zugriff
mit einem anderen Testkonto. Die GTK-Fixtures prüfen den abgebrochenen
Wallet-Löschversuch, das Abmeldeereignis sowie leere Titel-, Cover- und
Fortschrittsansichten. Ein später wiederhergestelltes Profil überschreibt
keine bereits aktive Warteschlange. 58 Linux-Workspace-Tests, sechs
Qobuz-Client-Tests und 15 GTK-Tests einschließlich Displaytest bestanden.
Formatprüfung und Clippy waren erfolgreich.

Ein isoliertes x86_64-Bundle mit simuliertem Secret-Portal wurde unter
Xvfb installiert. Eine Testaktion löste den regulären GTK-Abmeldehandler
aus. Der D-Bus-Mitschnitt zeigte leere MPRIS-Metadaten und `Stopped`
vor dem Ende des Dienstes. SQLite enthielt keine Warteschlange mehr.
Der Qobuz-Umschlag war entfernt. Lautstärke und Prüfsumme des
Disconnect-Umschlags blieben erhalten. Beim anschließenden Neustart ohne
Konto blieb eine absichtlich hinterlegte Altwarteschlange verborgen.
Auch eine erneut gespeicherte synthetische Sitzung startete mit leerer
Warteschlange.
