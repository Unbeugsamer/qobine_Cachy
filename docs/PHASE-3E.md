# Phase 3E · Sichere Disconnect-Kommunikation

Disconnect v2 verbindet Geräte unter einem getrennten Gruppennamen und
einem zufällig erzeugten 256-Bit-Zugangsschlüssel. REST und SSE verwenden
`X-Disconnect-Group` und `Authorization: Bearer`. Den Gerätenamen überträgt
der Client bei Bedarf in `X-Disconnect-Device`. Der SSE-Pfad akzeptiert
als optionalen URL-Parameter nur `stream_type=device` oder
`stream_type=listener`. Jeder Wiedergabezugriff bleibt in der
authentifizierten Gruppe. Andere Gruppen erhalten einen eigenen Schlüssel.

## Server einrichten

Baue den separaten Server aus demselben Branch wie den Client.

```sh
cargo build --locked --release -p disconnect-server-module
umask 077
mkdir -p ./disconnect-verifiers
./target/release/disconnect-server issue wohnzimmer --verifiers ./disconnect-verifiers
```

Der Befehl zeigt einmalig `<gruppe>.<zugangsschlüssel>` auf dem
interaktiven Terminal an. Verwende dafür ein vertrauenswürdiges Terminal
ohne Sitzungsaufzeichnung und übertrage den Zugangsschlüssel in einen
Passwortmanager oder direkt in die GTK-Anwendung. Der Server speichert
nur den SHA-256-Prüfwert in der Datei mit dem Namen der Gruppe.
Halte das Verzeichnis schreibgeschützt gegenüber anderen Systemkonten.
Schütze den TLS-Privatschlüssel mit privaten Dateirechten.

```sh
./target/release/disconnect-server serve \
  --cert ./tls-fullchain.pem --key ./tls-key.pem \
  --verifiers ./disconnect-verifiers
```

Standardmäßig bindet der Server an `127.0.0.1:3000`. Für den Zugriff von
anderen Geräten erfordert ein direkter Listener beispielsweise
`--bind 192.0.2.10:3000` mit einer tatsächlich vorhandenen Adresse und
einer entsprechend begrenzten Firewall. Alternativ kann ein separater
TCP-Proxy TLS unverändert weiterleiten. Bei einem bewusst eingesetzten
HTTP-Reverse-Proxy muss auch die Backend-Verbindung verifiziertes HTTPS
verwenden. Reiche die Header unverändert weiter, deaktiviere das
Antwort-Buffering für SSE und halte Authorization, Gruppenkennung,
Gerätenamen und Request-Bodies aus Zugriffslogs, Tracing und Diagnosen.
Der Proxy darf keine Redirects für v2 ausliefern.

## Client einrichten

Öffne in Qobine Plasma **Preferences → Shared playback → Disconnect**.
Trage die **HTTPS server URL** ohne `/v2`, den eigenen Gerätenamen und den
vollständigen **Disconnect v2 access key** aus dem Terminal ein. Der
Client ergänzt den Versionspfad. Der Servername muss im Zertifikat
enthalten und die Zertifikatskette für den Client vertrauenswürdig sein.
Bei eigener CA muss das Betriebssystem beziehungsweise die Flatpak-
Laufzeit dieser CA vertrauen. Für Web- und RFID-Startargumente ist
`--disconnect-password-file` mit einem privaten Laufzeitpfad verfügbar,
etwa für einen von systemd zur Laufzeit entschlüsselten Dienst-Credential.
Das vermeidet den Zugangsschlüssel in der Befehlszeile. Die vorhandene
TUI-Datenbank speichert über ihr Einstellungsmenü eingegebene Werte
weiterhin im bisherigen Profilformat. Das geschützte GTK-Profil ist
davon getrennt.

## Rotation und Versionswechsel

1. Erzeuge mit `issue` im Terminal einen Ersatzschlüssel für dieselbe
   Gruppe in einem neuen, privaten Verzeichnis. Die Ausgabe wird nur
   an autorisierte Mitglieder verteilt.
2. Beende den Disconnect-Server, ersetze nur die Verifier-Datei dieser
   Gruppe und starte den Server erneut. Dabei werden auch offene SSE-
   Sitzungen beendet. Der neue Prozess akzeptiert ausschließlich den
   geladenen Prüfwert.
3. Hinterlege den neuen Zugangsschlüssel in den Clients. Ein vorheriger
   Alpha-Build versteht v2 nicht. Für den Rückweg beide Komponenten
   gemeinsam auswählen und Disconnect deaktiviert lassen, wenn der
   Rückweg das alte URL-Verfahren voraussetzt.

| Client | Server | Ergebnis |
| --- | --- | --- |
| Qobine Plasma v2 | Qobine Plasma v2 | REST und SSE über geprüftes HTTPS |
| Aktuelles Upstream-Qobine oder frühere Plasma-Alpha | Qobine Plasma v2 | Alte Pfade fehlen. URL-Schlüssel können nicht authentifizieren. |
| Qobine Plasma v2 | Upstream oder frühere Plasma-Alpha | v2-Endpunkte fehlen. Der Client versucht keine Legacy-Verbindung. |

Upstream-Stand der Codeprüfung war `c984e224`. Der bestehende
öffentliche Upstream-Server ist daher kein Ziel für den Plasma-v2-Client.
Fremde Server wurden für diese Prüfung nicht kontaktiert.

## Prüfungen und offene Punkte

- Die Linux-Workspace-Suite meldete 52 bestandene Tests. Die drei
  Qobuz-Client-Unit-Tests, Formatprüfung und Clippy mit Warnungen als Fehler
  waren erfolgreich. Der lokale HTTPS-Integrationstest lief unabhängig
  davon mit einem synthetischen Schlüssel und einer temporären Test-CA.
- Der HTTPS-Test benutzte das gebaute Serverprogramm und den Rust-Client.
  Er prüfte REST, SSE, Wechsel des Schlüssels, Ablehnung von HTTP, eine
  nicht vertrauenswürdige Kette, einen unpassenden Hostnamen und
  schlüsselfreie Diagnosen.
- Die automatisierten Serverregressionen decken fehlende, doppelte und
  falsche Header, alte URLs, Gruppentrennung, Gerätezugriff, Wiederverbinden,
  Failover und Snapshot nach dem Wiederverbinden ab. Es wurden
  ausschließlich synthetische Daten verwendet.
- Der Praxistest von Disconnect v2 mit mehreren Geräten unter
  KDE Plasma/Wayland und mit eigenem Reverse-Proxy sowie der Paketwechsel
  bei konfiguriertem Disconnect stehen aus.
- Frühere Klartext- oder Proxy-Kopien sind außerhalb dieser Umstellung zu
  behandeln. [Phase 3F.1](PHASE-3F1.md) dokumentiert die Behebung
  des SQLite-Befunds.
