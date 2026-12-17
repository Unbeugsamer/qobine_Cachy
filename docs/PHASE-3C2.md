# Phase 3C.2 · Geschützte Anmeldung im Testprofil

Historischer Teststand. Aktuelle Installation und bestätigte Praxistests
stehen im [Bericht zu Phase 3D](PHASE-3D.md).

**Qobine Plasma Secure Test** hat die Flatpak-ID
`io.github.unbeugsamer.QobinePlasma.SecureTest` und den XDG-Profilnamen
`qobine-plasma-secure-test-v1`. Die ältere Qobine-Plasma-App, Qobine Cachy
und Qobine können parallel installiert bleiben. Der neue Build öffnet
ausschließlich sein eigenes Profil und ignoriert `DATABASE_URL`.
Für vorhandene Profile ist noch kein Übergang vereinbart. Datenmigration,
Rollback-Strategie, Übernahme vorhandener Warteschlangen und die spätere
Umstellung des regulären App-Namens müssen gesondert abgestimmt werden.

## Bedienung und Fehlerverhalten

- Im Anwendungsmenü oder mit **Ctrl+Shift+A** den Bereich **Qobuz Account**
  öffnen. Die Prüfung der geschützten Speicherung startet automatisch.
  Ein bereits gespeicherter Qobuz-Login wird wiederhergestellt, sobald
  das Backend den Datensatz erfolgreich gelesen hat. Danach laden
  Bibliothek und Entdecken.
- **Stay signed in** ist bei verfügbarem Speicher voreingestellt. Wer die
  Option vor dem Login bewusst deaktiviert, verwendet die Anmeldung bis
  zum Beenden nur im Arbeitsspeicher. Bei fehlendem Backend ist auch
  dieser Anmeldeweg gesperrt. Ein Fehler startet keinen alternativen
  Speicherpfad und löscht keine Dateien oder Wallet-Einträge.
- Nach Entsperrung **Check protected storage again** wählen. Unter
  Flatpak unterscheidet der Player Abbruch, fehlende Schnittstelle und
  allgemeinen Portalfehler entsprechend den vom Portal gelieferten
  Angaben. Ein veränderter Schlüssel oder beschädigter Umschlag ergibt
  einen Integritätsfehler und bleibt für die weitere Prüfung erhalten.
- **Sign out and quit** entfernt den gespeicherten Qobuz-Datensatz vor
  dem Beenden. Wenn das Backend die Entfernung nicht bestätigt, bleibt
  der Player offen und meldet den Fehler. Die separat konfigurierte
  Disconnect-Verbindung gehört nicht zum Qobuz-Konto. Ihr Passwort lässt
  sich in **Shared playback** verwalten. Token im Speicher laufen mit dem
  Prozessende aus der lokalen Sitzung.
- Der Player stellt eine lokal gespeicherte Sitzung wieder her. Qobuz
  kann ein Token widerrufen oder ablaufen lassen. Für den manuell
  eingegebenen OAuth-Login ist kein Erneuerungsverfahren nachgewiesen.
  Die bestehende Erneuerung delegierter Connect-Token bleibt im
  Arbeitsspeicher.

## Speicherformat und Grenzen

`Database` verwendet für das Testprofil eine gemeinsame Schnittstelle mit
eigenen Records für Qobuz und Disconnect. Der Qobuz-Record enthält Token
und Benutzer-ID. Der Disconnect-Record enthält Serveradresse und
Passwort, weil auch eine URL vertrauliche Bestandteile haben kann.
Die alten SQLite-Spalten bleiben im isolierten Schema leer. Webplayer-
Signaturwerte, Stream- und Connect-Sitzungsdaten bleiben im Speicher.
Das alte Schema und die Zugriffspfade der übrigen Frontends behalten ihr
bisheriges Verhalten.

| Umgebung | Verfahren |
| --- | --- |
| Flatpak | Das Secret-Portal liefert den Masterschlüssel per Unix-Dateideskriptor. HKDF-SHA-256 leitet daraus pro App-ID und Record einen Schlüssel ab. `ring` verschlüsselt und authentifiziert mit ChaCha20-Poly1305. Der Umschlag besteht aus Formatkennung, zufälligem 96-Bit-Nonce, Ciphertext und Tag. Auf der Platte landen Umschläge und atomar geschriebene temporäre Ciphertextdateien. Der Schlüssel bleibt im Prozess. |
| Natives Linux | `libsecret` speichert jeden Datensatz direkt in einem separaten Eintrag der Default-Collection von Secret Service. Die Suche verwendet App-ID und Record-Typ als Attribute. Ein gesperrter Dienst wird gemeldet. Der Player richtet keinen eigenen Daemon ein und erzeugt keine eigene Collection. KWallet muss Secret Service in der jeweiligen Sitzung bereitstellen. |

Im Flatpak werden keine zusätzlichen Bus- oder Dateisystemrechte
vergeben. Das Portal entscheidet über Host-Backend und Entsperrverhalten.
Falls ein Backend einen zusätzlichen Fortsetzungstoken verlangt, liefert
das Programm einen Speicherfehler. Der KDE-Portaladapter allein bietet
Secret Service weiterhin nicht an. Bei Standardpfaden werden private
Verzeichnisse und reguläre Dateien geprüft. Die Zugriffssicherung setzt
ein unverändertes Betriebssystem und ein vertrauenswürdiges lokales
Benutzerkonto voraus.

Der bestehende Disconnect-Transport ist unverändert und kann das Passwort
weiter als URL-Parameter übermitteln. TLS- und Protokollumstellung stehen
aus. Vorhandene Klartext-DBs, WAL-Dateien und Sicherungen liegen außerhalb
dieses Tests und behalten ihr bekanntes Risiko. Ausgaben und
Fehlerdiagnosen des neuen Speicherpfads verwenden feste Texte. Vollständig
kompromittierte Prozesse, Swap, Crash-Dumps und historische Sicherungen
benötigen gegebenenfalls Schutz auf Systemebene.

## Installation und Prüfungen

Das Paket `qobine-plasma-secure-test-x86_64` aus dem
[PR-Workflow](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
herunterladen und entpacken.

```sh
flatpak install --user ./qobine-plasma-secure-test-x86_64.flatpak
flatpak run io.github.unbeugsamer.QobinePlasma.SecureTest//test
```

Für den Portal-Update-Test das neuere **WalletProbe**-Paket derselben
Probe-ID über das Paket aus Phase 3C.1 installieren und dort **check**
ausführen. Die Anleitung und der Vergleich der Flatpak-Commits stehen im
[Probe-Bericht](PHASE-3C.md#ablauf-unter-cachyos-kde-plasma-und-wayland).

Die automatisierten Tests verwenden synthetische Qobuz- und
Disconnect-Werte. Sie prüfen AEAD, veränderte Schlüssel, Manipulation an
Header, Nonce, Inhalt oder Tag, Dateirechte, atomare Speicherung, Löschen,
Abbruch ohne Datenverlust und leere Klartextspalten einschließlich
Webplayer-Material. Zusätzlich laufen die vorhandenen GTK- und
Workspace-Regressionstests. Ein lokal gepacktes x86_64-Bundle mit
simuliertem Portal bestätigte Wiederabruf in einem neuen Prozess, nach
Wechsel auf einen zweiten Flatpak-Commit und die Entfernung des Umschlags
beim Abmelden. Der synthetische Token erschien in keiner Datei des
Testprofils. Ein separates Markierungsprofil überstand Installation
und Deinstallation. Für reale Prüfung unter KDE Plasma bleiben
Login, Verhalten bei gesperrter Wallet, Abbruch des Systemdialogs, Neustart
und späterer Update-Wechsel des Secure-Test-Pakets offen. Die erfolgreiche
Initialisierung und der Wiederabruf des separaten Wallet-Prototyps unter
CachyOS sind bereits bestätigt.

Neue Registry-Pakete sind `libsecret` und `libsecret-sys` 0.9.0.
`ring`, `zeroize` und `async-trait` wurden aus der bestehenden Lockdatei
übernommen. Der native Speicher-Rundlauf wurde über einen isolierten Secret-Service-
Testdienst mit synthetischen Werten geprüft. Der Portal-Rundlauf verwendete
einen privaten D-Bus mit simuliertem Portal.

Das native Linux-Paket benötigt libsecret und einen
Secret-Service-Anbieter. Flatpak bringt die Bibliothek im GNOME-50-Runtime-Stack
mit und wählt das Desktop-Portal.

## Abhängigkeitsprüfung

Die folgenden Befunde beschreiben die damalige Lockdatei. Der aktuelle
Audit und die Behebung des SQLite-Befunds stehen im [Phase-3F.1-Bericht](PHASE-3F1.md).

`cargo-audit` meldete vier Schwachstellen in der Workspace-Lockdatei.
Die kompatiblen Aktualisierungen auf `url` 2.5.9 und `cookie` 0.18.3
beheben zwei davon. Es bleiben zwei Befunde und fünf Wartungshinweise
für `chrono`, `paste`, `zbus_names`, `zvariant` und
`zvariant_derive`. Die Prüfung umfasst die Rust-Lockdatei. Der
Sicherheitsstand der Betriebssystem- und Flatpak-Runtime-Pakete braucht
eine eigene Prüfung.

- `libsqlite3-sys` 0.30.1 ist im GTK-Build aktiv. Der Befund zum Lesen
  präparierter SQLite- und WAL-Dateien bleibt offen. Die kompatible
  SQLx-Version fixiert die Version. Das isolierte Profil begrenzt den
  Zugriff über Eigentümer- und Rechteprüfungen und importiert keine
  Datenbankdateien. Diese Maßnahmen ersetzen den Bibliothekspatch nicht.
  [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459)
- `rsa` 0.9.10 steht in der Workspace-Lockdatei. Der Abhängigkeitsbaum
  des Linux-GTK-Builds enthält das Paket nicht.
  [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071)

## CI-Läufe

Ein Zwischenlauf nach den Abhängigkeitsupdates scheiterte in x86_64 und
aarch64 im Flatpak-Schritt. Die öffentliche Ansicht meldete Exitcode 1
und eine gegenseitige Matrix-Stornierung. Der x86_64-Lauf wird jetzt
unabhängig von aarch64 ausgeführt. Bei erfolgreicher Metadatenprüfung
wird das separate WalletProbe-Bundle auch nach einem Fehler im
Secure-Test-Build versucht. Ein weiterer Runner meldete in beiden
Flatpak-Schritten Exitcode 139. Der x86_64-Test verwendet deshalb
Ubuntu 24.04, dieselbe Runner-Version wie der Flatpak-Release-Workflow.
Die detaillierte Ausgabe des unabhängigen x86_64-Builds wies danach einen
HTTP-404 beim Abruf der Build-Quellen aus. Die drei durch das Audit
aktualisierten Cargo-Archive werden mit den Lockdatei-Prüfsummen
[im Repository bereitgestellt](../flatpak/vendor-patches/README.md).
Die veröffentlichten Testartefakte
gehören zum jeweiligen Commit in PR #1.
