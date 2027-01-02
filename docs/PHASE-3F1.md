# Phase 3F.1 · SQLite- und SQLx-Sicherheitsupgrade

Der gemeinsame SQLite-Pfad verwendet SQLx **0.9.1** und
`libsqlite3-sys` **0.39.0** mit gebündeltem SQLite **3.54.0**.
Phase 3E verwendete SQLx 0.8.6, `libsqlite3-sys` 0.30.1 und SQLite
3.46.0. [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459)
ist mit der neuen Kombination behoben.

Die Anwendung nutzt SQLx mit Tokio, gebündeltem SQLite, Migrationen,
Makros und JSON. Das genügt für alle Datenbank-Aufrufer des Workspace.
Die SQLx-Offline-Metadaten wurden mit SQLx CLI 0.9.1 auf einer frisch
migrierten, leeren Testdatenbank neu erzeugt und mit `prepare --check`
geprüft. Sie enthalten jetzt zusätzliche Spaltenherkunftsangaben.
Die 744 Registry-Archive und ihre Prüfsummen in `cargo-sources.json`
entsprechen `Cargo.lock`. Alle 14 neuen Archivversionen wurden
heruntergeladen und gegen die Lockdatei geprüft.

App-ID `io.github.unbeugsamer.QobinePlasma`, Profil
`qobine-plasma-protected`, Wallet-Format, Profilprüfung und
Klartext-Trigger bleiben bestehen. Der Wechsel braucht keine neue
SQLite-Migration, keinen Import und keine erneute Anmeldung.
Das Upgrade ändert keine Flatpak-Berechtigungen. Die Quellpfade für
Qobuz, Streaming und Vergütungsberichte liegen außerhalb des
Änderungsumfangs.

## Version im installierten Flatpak prüfen

Der Diagnosebefehl fragt `sqlite_version()` direkt an der im
App-Binary eingebundenen Bibliothek ab. Dazu öffnet er eine
In-Memory-Datenbank. Der Befehl benötigt kein Profil, keine Wallet,
keinen Display-Server und kein Netzwerk.

```sh
flatpak run --user --unshare=network io.github.unbeugsamer.QobinePlasma//test --sqlite-version
```

GitHub Actions installiert das gebaute x86_64-Bundle und prüft
vor dem Upload, dass die API mindestens `3.54.0` meldet. Das
installierbare Bundle liegt in den
[Prüfungen von PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks).

## RustSec-Befunde

`cargo-audit` wurde mit dem [RustSec-Datenbankstand
`3eebb90`](https://github.com/RustSec/advisory-db/commit/3eebb903ba6c43f60c57dc0e15fa61eef06231d1)
für beide Lockdateien ausgeführt. Es gab keine Ausnahmen oder
unterdrückten Befunde. Die neue Workspace-Lockdatei enthält **keine
gemeldeten Schwachstellen** und fünf unveränderte Wartungshinweise.

| Befund | Ergebnis und Geltungsbereich |
| --- | --- |
| [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459) | Behoben. `libsqlite3-sys` 0.39.0 bündelt die korrigierte SQLite-Version im gemeinsamen Kompilierpfad, einschließlich Linux-GTK. |
| [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071) | Der alte Workspace enthielt `rsa` 0.9.10 über das optionale SQLx-MySQL-Backend. Linux-GTK nutzte es bereits vorher nicht. Der RSA-Pfad entfällt mit der neuen Feature-Auswahl vollständig aus der Lockdatei. Es gibt keinen separaten Patch an RSA. |
| [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543) | Wartungshinweis für `chrono` 0.4.45, im Linux-GTK-Abhängigkeitsbaum. |
| [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436) | Wartungshinweis für `paste` 1.0.15, im Workspace und außerhalb des Linux-GTK-Abhängigkeitsbaums. |
| [RUSTSEC-2026-0371](https://rustsec.org/advisories/RUSTSEC-2026-0371), [RUSTSEC-2026-0370](https://rustsec.org/advisories/RUSTSEC-2026-0370), [RUSTSEC-2026-0372](https://rustsec.org/advisories/RUSTSEC-2026-0372) | Wartungshinweise für `zbus_names` 4.3.5, `zvariant` und `zvariant_derive` 5.15.1. Im Linux-GTK-Abhängigkeitsbaum. `zvariant_derive` ist ein Makro für den Build. |

Optionale SQLx-Backends können im Workspace-Lockfile stehen.
Der Linux-GTK-Build aktiviert SQLite. Die Prüfung des Rust-Baums
deckt eigene Bibliotheken der GNOME-Runtime und des Hosts nicht ab.

## Regressionstests

- Linux-Workspace mit SQLx-Offline-Metadaten, 55 bestandene Tests.
  Der separat aktivierbare Disconnect-HTTPS-Fixture gehört zu Phase 3E.
  Die drei Qobuz-Client-Unit-Tests nutzten synthetische Daten.
- GTK im GNOME-50-SDK, zwölf reguläre Tests und der separat ausgeführte
  grafische Profiltest unter Xvfb bestanden.
- Frische Datenbank, Klartext-Sperren, Fehler beim Öffnen einer
  beschädigten Datei und SQL-Fehler bei einer ausstehenden Migration
  sind automatisiert abgedeckt. Eine beschädigte Datei blieb erhalten.
  Nach Wiederherstellung der Testdatei waren Einstellung und
  `PRAGMA integrity_check` korrekt. Der fehlgeschlagene Migrationsversuch
  änderte weder die Einstellung noch die Klartext-Sperren.
- Formatprüfung, Linux-Clippy mit GPIO, Player-Clippy einschließlich
  Testzielen, Workflow-Validierung und `git diff --check` bestanden.
  Clippy wurde nach der Regeneration der Metadaten wiederholt.
- Ausstehende Praxistests am realen Desktop umfassen den Paketwechsel
  unter KDE Plasma/Wayland, tatsächliches Entsperren der Wallet,
  Online-Sitzungswiederherstellung mit Qobuz und Wiedergabe über
  echte Audiohardware.

## Flatpak-Profilwechsel mit synthetischen Daten

Zwei lokale x86_64-Testbundles enthielten jeweils das reguläre GTK-Programm
und ein separates Prüfprogramm. Das erste Bundle wurde aus Phase 3E
(`6b56c9c`) und mit SQLx 0.8.6 gebaut. Es legte ein reguläres
geschütztes Profil mit synthetischen Qobuz- und Disconnect-Daten und
einer Lautstärkeeinstellung an. Das zweite Bundle aktualisierte dieselbe
Flatpak-Ref und meldete über die installierte App SQLite **3.54.0**.

Das Prüfprogramm öffnete das Profil nach dem Update in zwei neuen
Prozessen. Beide Geheimnisse waren über ein simuliertes Secret-Portal
lesbar. Die verschlüsselten Dateien blieben bytegleich.
`PRAGMA integrity_check` meldete `ok`. Alle 18 Migrationseinträge samt
Prüfsummen, vier Schutz-Trigger und die Lautstärke blieben erhalten.
Die Klartextspalten waren leer und der synthetische Marker erschien
in keiner Profildatei. Die App startete mit deaktiviertem Netzwerk
unter Xvfb bis zum Kontodialog. Markierungsdateien in vier getrennten
Altprofilen behielten ihre Prüfsummen.

## Rückwärtskompatibilität

Der Rückwechsel auf das Testbundle aus Phase 3E konnte dasselbe
synthetische Profil offline öffnen. Der erneute Wechsel auf 3F.1
erhielt auch die Prüfsummen der verschlüsselten Dateien. Diese Prüfung
belegt die Kompatibilität für das geprüfte Profil und dessen Schema.
Phase 3E
verwendet eine von RUSTSEC-2026-0459 betroffene SQLite-Version und
eignet sich deshalb nicht als regulärer sicherer Rollback. Ältere
Alpha-Pakete nutzen getrennte Profile und Schlüsselnamensräume.
Dieser Stand enthält keine automatische Rückmigration.
