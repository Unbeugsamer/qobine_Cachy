# Phase 3D · Geschützte Speicherung in Qobine Plasma

Die reguläre App verwendet wieder `io.github.unbeugsamer.QobinePlasma`.
Der geschützte Speicher ist der einzige Zugangsdatenpfad der GTK-Anwendung.
Die App startet mit einem eigenen XDG-Profil unter
`qobine-plasma-protected`. Sie übernimmt keine Konten, Datenbanken,
Warteschlangen oder Darstellungseinstellungen aus den Alpha-Profilen.
Die einmalige neue Qobuz-Anmeldung trennt die Profile auch auf
Geräten, auf denen frühere Testpakete eingerichtet waren.

## Installation und Betrieb

Lade in den [Prüfungen von PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
das Artefakt `qobine-plasma-test-x86_64` herunter und entpacke es. Beende
eine noch laufende reguläre Alpha-Version vor dem Paketwechsel. Für
die Erstinstallation gilt:

```sh
flatpak install --user ./qobine-plasma-x86_64.flatpak
flatpak run io.github.unbeugsamer.QobinePlasma//test
```

Falls dieselbe Testbranch bereits installiert ist, ergänze beim
Installationsbefehl `--reinstall`. Ein vorhandenes Paket mit der ID
`io.github.unbeugsamer.QobinePlasma.SecureTest` kann daneben installiert
bleiben. Öffne **Qobuz Account** mit **Ctrl+Shift+A** und melde dich im
regulären Paket neu an. Bei verfügbarem Speicher ist **Stay signed in**
standardmäßig aktiviert. Bei gesperrtem oder fehlendem Schlüsselspeicher
zeigt der Dialog den Fehler und erlaubt eine erneute Prüfung.

Flatpak verschlüsselt Konto- und Disconnect-Datensätze per ChaCha20-Poly1305.
Das Secret-Portal liefert den Schlüssel passend zur regulären App-ID.
Native Linux-Installationen verwenden die Default-Collection von
Secret Service über libsecret. Kontodaten und Disconnect verwenden
getrennte Einträge. Rechte und TLS-Einstellungen entsprechen dem
bisherigen GTK-Paket. Der in Phase 3D noch verwendete Transport wurde in
[Phase 3E](PHASE-3E.md) durch Disconnect v2 ersetzt.

## Schutz bei Updates und gegenüber älteren Builds

- Alte reguläre Builds verwenden `qobine-plasma`. Secure Test verwendet
  `qobine-plasma-secure-test-v1` und eine eigene App-ID. Aktuelle Builds
  verwenden ausschließlich `qobine-plasma-protected` für SQLite,
  Einstellungen und Cache. Diese Trennung verhindert, dass alte Builds
  das geschützte Profil über ihre normalen Pfade öffnen.
- In der geschützten SQLite-Datenbank weisen persistente Trigger Klartext
  in den alten Zugangsdaten- und Disconnect-Spalten zurück. Das gilt
  auch für direkte SQL-Schreibversuche über eine frühere API. Ein Profil
  mit bereits belegten Klartextspalten wird abgewiesen. Der Player
  kopiert oder löscht diese Werte dabei nicht. Eine bewusst wieder
  installierte alte Alpha kann in **ihrem separaten Altprofil** erneut
  Klartext speichern. Verwende frühere Alpha-Pakete daher nicht als
  Rückweg zur geschützten Anwendung.
- Reguläre Updates behalten App-ID, Datenpfade, Wallet-Schema und
  Ableitung des Portal-Schlüssels bei. SQLx-Migrationen bleiben
  aufsteigend und behalten ihre Prüfsummen. Änderungen an vertraulichen
  Datensätzen brauchen eine eigene Formatversion. Neue Migrationen
  gegen ein frisches und ein vorhandenes geschütztes Profil mit
  synthetischen Daten prüfen. Dazu gehören Wiederanlauf, abgebrochener
  Schreibvorgang, Erhalt der Ciphertextdateien und abgewiesene
  Klartext-Schreibversuche. Den Profilpfad nicht für einzelne
  Versionsupdates ändern.
- Ein älteres Paket darf nicht als sicherer Rollback gelten, wenn es das
  aktuelle Format oder die aktuelle SQLite-Migration nicht kennt.
  Eine neue Rollback-Strategie gehört zur gesonderten Freigabe.

## Alte Entwicklungsprofile manuell bereinigen

Beende die betroffenen Programme und identifiziere den Paketnamen und
den Installationsbereich zuerst. Entferne ein altes Profil erst, wenn
du seine Daten nicht mehr brauchst. Sichere benötigte alte Daten
geschützt. Frühere Sicherungen können Klartext enthalten.

| Entwicklungspfad | Typische XDG-Unterordner |
| --- | --- |
| Frühere reguläre Plasma-Alpha | `qobine-plasma` |
| Secure Test | `qobine-plasma-secure-test-v1` |
| Aktuelle reguläre App | `qobine-plasma-protected` |

Bei Flatpak liegen Daten, Einstellungen und Cache jeweils unter
`~/.var/app/<App-ID>/data`, `config` und `cache`. Für eine Bereinigung
der früheren regulären Alpha unter der **gleichen App-ID** entferne nur
die geprüften alten Unterordner `qobine-plasma`. Verwende für diese App-ID
kein `--delete-data`, wenn das neue Profil erhalten bleiben soll.
Bei einer nativen Installation liegen die Unterordner in den
entsprechenden XDG-Verzeichnissen, standardmäßig `~/.local/share`,
`~/.config` und `~/.cache`. Ein benutzerdefinierter Cachepfad muss
gesondert identifiziert werden.

Zur vollständigen Entfernung des separaten Secure-Test-Flatpaks
einschließlich seiner Sandbox-Daten dient ausdrücklich:

```sh
flatpak uninstall --user --delete-data io.github.unbeugsamer.QobinePlasma.SecureTest//test
```

Im System-Schlüsselspeicher können dazu noch Einträge verbleiben.
Entferne über die Wallet-Oberfläche ausschließlich eindeutig zugeordnete
Einträge mit der ID `io.github.unbeugsamer.QobinePlasma.SecureTest`.
Die Labels direkter nativer Einträge lauten
**Qobine Plasma Secure Test (qobuz)** und
**Qobine Plasma Secure Test (disconnect)**. Ein Portal-Backend benennt
seinen Eintrag je nach Implementierung anders. Die reguläre App-ID
und ihre neuen Wallet-Einträge bleiben erhalten. Original-Qobine und
Qobine Cachy besitzen eigene IDs und Profile.

Zur alten Datenbank gehören gegebenenfalls `data.db-wal`,
`data.db-shm` und `data.db-journal`. Entferne sie zusammen mit der
alten Datenbank, nachdem alle zugehörigen Prozesse beendet sind.
Normales Löschen garantiert keine Entfernung aus Snapshots, Backups oder
SSD-Blöcken. Bei vermuteter Offenlegung Sitzungstoken nach Möglichkeit
widerrufen und Disconnect-Geheimnisse rotieren.

## SQLite-Befund und Phase 3F

[RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459)
betrifft präparierte SQLite-/WAL-Dateipaare und die mögliche Offenlegung
von Prozessspeicher. Der aktuelle Build nutzt SQLx 0.8.6 mit
`libsqlite3-sys` 0.30.1. Dessen gebündeltes SQLite 3.46.0 ist älter als die
korrigierte Version 3.54.0. Das verfügbare GNOME-50-SDK meldete für sein
System-SQLite 3.50.4. Ein Wechsel auf diese Systembibliothek würde den
Befund nicht lösen.

SQLx SQLite 0.9.1 erlaubt unter anderem `libsqlite3-sys` ab 0.39.0 und
kann damit das korrigierte SQLite bündeln. Diese Umstellung betrifft
den gemeinsamen SQLx-Verbund, die Offline-Abfragemetadaten, die
Flatpak-Quellliste und alle Frontends. Für **Phase 3F** bleibt der
Auftrag, diese Version zu testen, die Quellen und Metadaten zu
aktualisieren und frische sowie vorhandene Profile über Migration und
Wiederanlauf zu prüfen. Bis dahin begrenzen private Dateirechte und die
fehlende Importfunktion die Exposition. Die Bibliothek bleibt ungepatcht.
Der RSA-Befund aus der Workspace-Lockdatei liegt weiterhin außerhalb
des Linux-GTK-Abhängigkeitsbaums. Der bestehende Disconnect-Transport
wird separat behandelt.

## Prüfungen

Unter CachyOS mit KDE Plasma und Wayland bestätigte der Praxistest von
**Phase 3C.2** bereits den echten Login, Wiederherstellung nach Programm-
und PC-Neustart ohne erneute Passwortabfrage, Bibliothek, Playlists,
Musikwiedergabe sowie das WalletProbe-Update. Diese Bestätigung betrifft
den damaligen **Secure-Test-Build**.

Für Phase 3D prüfen synthetische Regressionstests die geschützten
SQLite-Schreibpfade, eine versehentliche Verwendung der alten API,
Ablehnung bereits vorliegender Klartextdaten, normale Einstellungen
und den Betrieb der Kontooberfläche. Die bestehenden AEAD-Tests decken
Manipulation, geänderte Schlüssel und Löschung ab. Der Anwender hat mit der
Freigabe von Phase 3E den erfolgreichen **Praxistest der regulären Phase 3D
unter CachyOS mit KDE Plasma** bestätigt. Für einzelne Szenarien wie einen
regulären Paketwechsel, reale Abmeldung, gesperrte Wallet und Abbruch des
Entsperrdialogs wurden keine separaten Ergebnisse gemeldet.
