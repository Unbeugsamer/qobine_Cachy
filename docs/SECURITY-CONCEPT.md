# Sicherheitskonzept · Phase 3B bis 3D

Entscheidungsvorlage für Qobine Plasma. Phase 3A liefert den GTK-Kontobereich.
Die hier beschriebenen Speicher- und Protokolländerungen brauchen eine
separate Freigabe. Phase 3C.1 prüft ausschließlich synthetische Testwerte.
Ergebnisse und Architekturvergleich stehen im [Wallet-Prototyp-Bericht](PHASE-3C.md).

Dauerhaft geschützte Anmeldung ist das Ziel für den Standardfall. Ein
reguläres Update oder Neustart soll eine gültige Sitzung über den bereits
entsperrten Systemdienst laden. Automatische Erneuerung muss auf belegter
Qobuz-Unterstützung beruhen. Sicherheitsstatus und Sperrgrund gehören in
den Kontobereich. Diagnosen und Exporte dürfen keine Geheimnisse
enthalten. Abhängigkeiten und Laufzeiten werden regelmäßig mit den
bekannten Advisories abgeglichen. Schlüssellose Zustände schlagen sicher
fehl und bleiben wiederholbar.

## Regulärer Stand ab Phase 3D

[Phase 3D](PHASE-3D.md) konsolidiert die beim Secure Test geprüfte
Speicheranbindung unter der regulären App-ID
`io.github.unbeugsamer.QobinePlasma`. `qobine-plasma-protected` ist der
dauerhafte XDG-Namensraum. Direkte Klartext-Schreibversuche werden in
der geschützten SQLite-Datenbank abgewiesen. Die ältere
Migrationsskizze gilt als Entwurf für einen eventuellen späteren Bedarf.
Für interne Alpha-Profile findet kein automatischer Import statt.
Stattdessen gilt die einmalige neue Anmeldung. Die Bereinigung bleibt
eine manuelle Entscheidung. Reguläre Updates erhalten App-ID, Pfade,
Wallet-Schema und Ableitungskontext. Der offene SQLite-Befund ist
Phase 3F zugeordnet.

## Umsetzungsstand im sicheren Testprofil

[Phase 3C.2](PHASE-3C2.md) verwendet nativ direkte Secret-Service-Einträge
und unter Flatpak eine versionierte ChaCha20-Poly1305-Datei pro Record.
Die SQLite-Variante aus dem Entwurf wurde für das Testprofil durch
separate atomar geschriebene Ciphertextdateien ersetzt. Der Player schreibt
Qobuz- und Disconnect-Geheimnisse im Testprofil außerhalb von SQLite.
Die Kompatibilität des App-gebundenen Portal-Schlüssels mit vollständiger
Anmeldung und wiederholten Secure-Test-Updates bleibt eine Praxisprüfung.

## Schutzbedarf und Befunde

| Priorität | Befund | Betroffene Bereiche |
| --- | --- | --- |
| Hoch | SQLite speichert Qobuz-Token samt Benutzer-ID und optionale Disconnect-Zugangsdaten im Klartext. Auch WAL, frühere Datenbankkopien und Backups können alte Werte enthalten. Webplayer-Dienstwerte werden ebenfalls lokal gespeichert. | `player-module/src/database.rs`, SQLite-Migrationen |
| Hoch | Disconnect nutzt den URL-Parameter `secret` für REST und SSE. Der Dienst bindet standardmäßig an alle IPv4-Schnittstellen und stellt selbst kein TLS bereit. Das Geheimnis dient zugleich als Gruppenkennung und wird normalisiert und gekürzt. Client-Redigierung schützt keine Proxy-, Server- oder Browser-Protokolle. | `disconnect-module/src/client.rs`, `disconnect-server-module/src/main.rs` |
| Mittel | Die GTK-Profildatenbank liegt separat in einem bei Neuanlage privaten Unix-Verzeichnis. Vorhandene Rechte, Eigentümer, Symlinks sowie Dateirechte von SQLite und seinen Nebendateien werden beim Öffnen nicht vollständig geprüft. Daten in benutzerdefinierten Cachepfaden und Backups unterliegen anderen Voraussetzungen. | `player-module/src/database.rs`, GTK-Cache-Einstellungen |
| Mittel | GTK fängt in Phase 3A den konfigurierten OAuth-Rücksprung vor dem Laden ab, nutzt temporäre WebKit-Sitzungen und zeigt feste Fehlertexte. Das bestehende Qobuz-Protokoll tauscht den Code über eine HTTPS-Query aus. Die Bindung an `state` und PKCE muss mit Qobuz verifiziert werden. Konfigurationsmodelle mit Geheimnissen sind teils als `Debug` ableitbar. In der geprüften GTK-Anmeldung werden sie nicht so ausgegeben. | `gtk-module/src/account.rs`, `qobuz-client/src/client.rs`, Datenbank- und Disconnect-Konfiguration |

Ziel ist der Schutz vor Zugriff durch andere lokale Konten, vor offen
lesbaren Profilkopien, unverschlüsselten Verbindungen und unbeabsichtigten
Protokolleinträgen. Ein kompromittierter Player-Prozess oder ein entsperrtes,
kompromittiertes Benutzerkonto kann weiterhin auf seine aktive Sitzung
zugreifen. Wallet und Sandbox begrenzen diese Risiken nur teilweise.

## Speicherarchitektur

| Installation | Bevorzugter Zugang | Freigabekriterium |
| --- | --- | --- |
| Flatpak | `org.freedesktop.portal.Secret.RetrieveSecret` über das Desktop-Portal. Die Anwendung liest den app-gebundenen Schlüssel über einen Dateideskriptor. | Unter KDE Plasma prüfen, ob ein installiertes Backend den Schlüssel zuverlässig über App-Neustarts und Paketupdates liefert. Keine zusätzliche direkte Freigabe für KWallet oder Secret Service. |
| Nativ | Standardisierte Secret-Service-Schnittstelle. Geschützte Konto- und Disconnect-Einträge direkt in der Default-Collection speichern. | KDE Wallet nur dann über diesen Weg verwenden, wenn das installierte Backend Secret Service tatsächlich anbietet und zuverlässig entsperrt. Einen KDE-spezifischen Fallback gesondert bewerten. |

Die aktuelle KDE-Backend-Definition meldet das Secret-Portal nicht selbst
an. Unter Plasma ist deshalb ein zusätzliches kompatibles Backend mit
passender Portal-Konfiguration zu verifizieren. Die Verfügbarkeit von
KWallet oder des KDE-Inhibit-Portals allein belegt keinen funktionsfähigen
Secret-Portal-Pfad. Bei fehlendem Backend greift derselbe sichtbare
Fehlerzustand wie bei fehlender Wallet. Eine direkte D-Bus-Freigabe für
den Host-Schlüsseldienst wäre eine eigene Sicherheitsentscheidung, weil
sie den Zugriff über den app-gebundenen Portalpfad hinaus erweitert.
[KDE-Backend-Definition](https://github.com/KDE/xdg-desktop-portal-kde/blob/master/data/kde.portal)
· [Secret-Portal-Schnittstelle](https://github.com/flatpak/xdg-desktop-portal/blob/main/data/org.freedesktop.portal.Secret.xml)

Für das Portal auch die asynchrone `Request.Response` und einen eventuell
zurückgegebenen Wiederaufruf-Token auswerten. Ein erwartetes vorhandenes
Profil mit abweichendem Schlüssel ist ein Fehlerfall. Die Portal-Zusage
für denselben Schlüssel gilt während der Installation. Neuinstallation,
Backend-Wechsel und Wechsel zwischen nativer und Flatpak-Installation
brauchen deshalb gesonderte Wiederherstellungstests.

Die GTK-Kontoverwaltung erhält eine gemeinsame, typisierte Schnittstelle
für das Öffnen des Speichers. Sie unterscheidet **bereit**, **gesperrt**,
**nicht verfügbar**, **Entsperrung abgebrochen** und **Lesefehler**. Eine
verschlossene oder fehlende Wallet darf weder neue Klartextschreibvorgänge
auslösen noch als leere Wallet behandelt werden. Der Kontobereich bietet
eine Wiederholung nach Entsperrung oder Einrichtung. Ohne Schlüssel bleibt
dauerhaftes Anmelden gesperrt. Ein ausdrücklich gewählter reiner
Sitzungsmodus ist eine getrennte spätere Entscheidung und müsste alle
Persistenzpfade einschließlich Fehler- und Shutdownpfade ausschließen.

Die frühere Empfehlung für einen einheitlichen SQLite-Umschlag wird
präzisiert. Nativ sind direkte Einträge in einem funktionsfähigen Secret
Service die bevorzugte, einfachere Variante. Für das Secret-Portal im
Flatpak bleibt ein versionierter, authentifiziert verschlüsselter
lokaler AEAD-Umschlag die bevorzugte Variante, da das Portal ausschließlich
einen app-gebundenen Schlüssel liefert. Kontodaten und Disconnect
getrennt ablegen.
Eine etablierte AEAD-Implementierung mit frischem Nonce pro Schreibvorgang
nutzen. Schlüssel per HKDF für Anwendung, Profil und Datentyp ableiten.
Formatversion und Datentyp authentifizieren. Kontotoken und zugehörige ID
atomar schreiben. Abgeleitete Schlüssel und aktive Token möglichst kurz
im Prozess halten. Flüchtige Sitzungstoken bleiben im Prozessspeicher.
Webplayer-Dienstwerte getrennt klassifizieren und bei Migration bevorzugt
erneut vom Dienst laden. Fehlercodes und Diagnosen enthalten keine
Geheimnisse, Entschlüsselungsdaten oder HTTP-Antwortinhalte.

Beim Logout die lokale Sitzung aus dem dauerhaften Speicher entfernen und
aktive Clientzustände verwerfen. Prüfen, ob Qobuz eine dokumentierte
Revocation anbietet. Ein Schlüsselverlust darf zu einer deutlichen
Fehlermeldung und einem bewusst bestätigten Neuanmelden führen. Vorhandene
verschlüsselte Daten werden nicht implizit durch eine neu erzeugte Wallet
überschrieben.

## Migration und Rückkehr

1. Ausschließlich das aktive Plasma-Profil bearbeiten. Bei aktiven
   Altfassungen oder fehlerhafter Profilprüfung abbrechen. Vorab Wallet
   entsperren, Schlüssel abrufen und einen verschlüsselten Prüfeintrag
   schreiben und wieder lesen. Bei einem Fehler bleibt das Altprofil
   unverändert und der Vorgang kann wiederholt werden.
2. Den alten konsistenten SQLite-Stand einschließlich WAL lesen. Ein
   frisches, privates Profil im gleichen Dateisystem vorbereiten und nur
   benötigte Fachdaten plus authentifiziert verschlüsselte Geheimnisse
   übertragen. Kein Kopieren freier SQLite-Seiten oder alter Nebendateien.
   Verzeichnisse unter Unix auf `0700`, Dateien auf `0600` begrenzen. Den
   Wechsel mit einem geheimnisfreien Fortschrittsmarker und einem bewusst
   absturzsicheren Austausch durchführen. Schreiber vor dem Umschalten
   stoppen. Verfahren gegen Stromausfall, volle Platte, zweiten Start und
   unterbrochenen Wallet-Zugriff testen.
3. Das neue Profil erneut öffnen, Integrität prüfen und die Geheimnisse
   lesend verifizieren. Danach einen getrennten Schritt für die geprüfte
   Bereinigung alter DB-, WAL- und Journal-Dateien anbieten. Historische
   Backups, Snapshots und SSD-Blöcke lassen sich dadurch nicht rückwirkend
   sicher löschen. Bei Verdacht auf Offenlegung Sitzungen und
   Disconnect-Geheimnisse rotieren.
4. Rollback bevorzugt zu einem Build, der beide Profilformate lesen kann,
   aber nur das neue sicher beschreibt. Für ältere Klartext-Builds ein
   separates Profil aus exportierten, nicht geheimen Fachdaten bereitstellen
   und erneut anmelden. Keine automatische Rückkonvertierung von Token,
   kein automatisches Wiederherstellen alter Klartextdateien. Die Profile
   von Qobine und Qobine Cachy bleiben getrennt.

## Disconnect und Netzwerk

Ein versionierter Serverpfad sollte REST- und SSE-Aufrufe einheitlich über
`Authorization` authentifizieren. Eine öffentliche Gruppen-ID von einem
zufälligen, rotierbaren Geheimnis trennen. Auf dem Server nur einen
Prüfwert speichern und die Prüfung konstantzeitlich durchführen. Die
Zuordnung jeder Geräteoperation zur authentifizierten Gruppe und
Verbindungsgrenzen testen. Fehler-, Rate-Limit- und Proxy-Logs enthalten
keine Authentifizierungswerte oder identifizierenden URLs.

HTTPS mit normaler Zertifikatsprüfung voraussetzen. Kein Redirect für
authentifizierte Requests, insbesondere kein Host- oder Protokollwechsel.
Einen konfigurierbaren Bind-Endpunkt mit loopback als Standard und eine
dokumentierte TLS-Termination vorsehen. Für den Übergang einen ausdrücklich
aktivierten, zeitlich begrenzten Legacy-Pfad erwägen. Der neue Client fällt
bei Authentifizierungsfehlern nicht auf Query-Parameter zurück. Welche
Upstream-Clients davon betroffen sind, wird vor einer Freigabe der
Protokollumstellung geprüft.

Für Qobuz vorhandene URL- und Header-Redigierung als Regression absichern.
OAuth-Rücksprünge, TLS-Fehler und Abbrüche mit synthetischen Fixtures prüfen.
Anbieterabhängige Anpassungen des OAuth-Protokolls und der
Streaming-Berichterstattung nur anhand belegter Schnittstellen vornehmen.

## Berechtigungen und Abnahme

- Der aktuelle Flatpak-Standard umfasst Netzwerk für Qobuz und
  Disconnect, Wayland, X11-Fallback und IPC, Audio über PulseAudio/PipeWire,
  DRI und genau den Plasma-MPRIS-Busnamen. Dateiangebote laufen über das
  Portal. Keine pauschale Home-, Host- oder Sitzungsbus-Freigabe ergänzen.
  X11/IPC nur nach Abnahme eines separaten Tests mit Plasma und WebKit
  streichen.
- Neue und vorhandene Pfade auf Dateityp, Eigentümer, Verzeichnisgrenzen
  und Rechte prüfen. Benutzerausgewählte Cacheordner gehören nicht in den
  Geheimnisspeicher. Vorhandene problematische Pfade melden und keine
  fremden Verzeichnisse automatisch umberechtigen. SQLite-Journale,
  sichere temporäre Dateien, Logrotation und Sicherheitskopien in die
  Freigabeprüfung einbeziehen.
- Umsetzung in drei getrennten Codex-Aufgaben bewerten. Zuerst
  Backend-Prototyp mit Flatpak/Plasma-Nachweis und nativem Secret Service,
  dann Speicherformat und Migration mit Crash- und Rollback-Tests, danach
  versionierte Disconnect-Authentifizierung mit Kompatibilitätsmatrix.
  Komplexität hoch wegen Host-Backends, SQLite-Zustandswechsel und
  unabhängig aktualisierter Clients und Server.
- Vor Abnahme manuell Flatpak und natives Paket mit vorhandener,
  fehlender, gesperrter und abgebrochener Wallet, Wiederanmeldung,
  Verlust des Schlüssels, Neuinstallation und Rollback testen. Mit
  synthetischen Markern nach Klartext in DB, WAL, Export und Logs suchen.
  Disconnect mit ungültigem Zertifikat, alten und neuen Paaren sowie
  Reverse Proxy abgleichen. Diese Konzeptprüfungen stehen aus.

Schnittstellenreferenzen [Secret-Portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Secret.html),
[Secret Service](https://specifications.freedesktop.org/secret-service/latest/),
[Flatpak-Sandbox](https://docs.flatpak.org/en/latest/sandbox-permissions.html).
