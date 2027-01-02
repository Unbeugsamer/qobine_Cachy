# Phase 1 · Identität und Profilwechsel

## Vergleich mit Qobine

Der Vergleich verwendet den Upstream-Stand `c984e22` und den zuletzt
verifizierten Cachy-Stand `66330b8` aus PR #1. Die Referenzen lassen sich
lokal mit `git diff --stat c984e22..66330b8` und
`git diff --name-status 66330b8..HEAD` abgleichen.

| Bereich | Änderung im Fork gegenüber dem Ausgangsstand |
| --- | --- |
| GTK-Oberfläche | Breiteres Ausgangsfenster, adaptive Navigation, kompaktere Bibliothekskacheln, neue Wiedergabeleiste mit Vollbild und Darstellungseinstellungen. Die Katalogqualität zeigt verfügbare Titelwerte. |
| Bildverwaltung | Platzhalter, Abbruch verworfener Anfragen und Schutz vor älteren Titelbildern. Netzwerkbilder gehen weiterhin über GIO/GVfs. |
| Suche und Bibliothek | Globaler GTK-Sucheinstieg und lokaler Bibliotheksfilter stammen vom Ausgangsprojekt. Die GTK-Ergebnisse enthalten weiterhin nur Alben, Künstler und Playlists, obwohl `SearchResults::tracks` im gemeinsamen Modell vorhanden ist. |
| Sicherheit | Redigierte Fehler für OAuth, Qobuz und Disconnect, geprüfte HTTP-Statuscodes und getrennte GTK-Profile. Klartextdaten in SQLite und das Disconnect-Query-Passwort sind offen. |
| Paket und Build | Eigene GTK-Identität, fest an GNOME SDK 50 gekoppelte Testpakete, prüfsummengestützte Cargo-Quellen, Offline-Build und manuelle x86_64-Artefakte. |
| Gemeinsame Komponenten | Keine Änderung der Audioengine, Streaming-Berichterstattung oder übrigen Frontend-Einstiegspunkte durch Phase 1. |

## Phase-1-Änderungen und Dateien

| Bereich | Betroffene Dateien und Änderungen |
| --- | --- |
| Programm und Profil | `gtk-module/Cargo.toml`, `gtk-module/src/{main,lib}.rs` und `gtk-module/src/ui/{appearance.rs,appearance.css,now_playing_bar.rs,preferences.rs}` verwenden Qobine Plasma, die neue App-ID und das Profil `qobine-plasma`. MPRIS übernimmt die zentral gepflegte App-ID für Bus und Desktop-Eintrag sowie den lesbaren Produktnamen. `mpris-module/src/lib.rs` unterstützt die getrennten Namen. Die TUI- und Web-Aufrufer behalten ihre bisherige Identität. Die Cargo-Repository-Metadaten verweisen auf das bestehende GitHub-Repository. |
| Desktop und Paket | `io.github.unbeugsamer.QobinePlasma.json`, Desktop-Datei, AppStream und `flatpak/icon.svg` verwenden dieselbe Identität. Das bisherige Symbol referenzierte externe Schriftressourcen. Das neue SVG ist selbstständig. Die geerbten, teils unzutreffenden Screenshot- und Release-Einträge wurden aus der Fork-Metainfo entfernt. Copyright, Lizenz und Herkunft sind weiter dokumentiert. |
| CI | Die Workflows `pull-request.yml` und `release.yml` verwenden das neue Manifest und die Plasma-Artefaktnamen. Testläufe liefern ein Bundle auf der Flatpak-Branch `test`. Das Veröffentlichen verlangt im neuen Release-Workflow einen bestätigten manuellen Lauf auf einem Versionstag. |
| Dokumentation | `README.md`, `CHANGELOG.md`, `AGENTS.md`, `ROADMAP.md`, GTK-Anleitung, QA-Bericht und Branding-Entwürfe halten Status, Grenzen und Abläufe fest. |

## Darstellung einmalig übernehmen

Schließe beide Fork-Versionen. Wähle das passende Profilpaar. Standardpfade
unter Linux:

| Installation | Quelle | Ziel |
| --- | --- | --- |
| Flatpak | `~/.var/app/io.github.unbeugsamer.QobineCachy/config/qobine-cachy/appearance.ini` | `~/.var/app/io.github.unbeugsamer.QobinePlasma/config/qobine-plasma/appearance.ini` |
| Nativ | `${XDG_CONFIG_HOME:-$HOME/.config}/qobine-cachy/appearance.ini` | `${XDG_CONFIG_HOME:-$HOME/.config}/qobine-plasma/appearance.ini` |

Für Flatpak, in Bash ausführen. Für native Installation die beiden
Pfadzuweisungen gemäß Tabelle austauschen. Der Block kopiert nur die
Darstellungsdatei. Er erzeugt das Ziel per Hardlink auf eine geschützte
temporäre Kopie im selben Verzeichnis. Ein vorhandenes Ziel bleibt unangetastet.

```bash
(
  set -e
  umask 077
  source_file="$HOME/.var/app/io.github.unbeugsamer.QobineCachy/config/qobine-cachy/appearance.ini"
  destination="$HOME/.var/app/io.github.unbeugsamer.QobinePlasma/config/qobine-plasma/appearance.ini"
  test -f "$source_file" || { printf '%s\n' 'Keine Cachy-Darstellungseinstellungen gefunden.' >&2; exit 1; }
  mkdir -p -- "${destination%/*}"
  import_file=$(mktemp -- "${destination%/*}/.appearance-import.XXXXXX")
  trap 'rm -f -- "$import_file"' EXIT
  cat -- "$source_file" > "$import_file"
  ln -T -- "$import_file" "$destination"
)
```

Wenn das Ziel schon existiert, schlägt `ln` fehl. Die Quelle und die
vorhandenen Einstellungen bleiben erhalten. Beim Start von Qobine Plasma
erneut anmelden und lokale Audio- oder Geräteoptionen bei Bedarf neu wählen.
SQLite, WAL-Dateien, OAuth-Daten, Disconnect-Passwörter und Cache bewusst
nicht kopieren. Qobine und Qobine Cachy behalten ihre Profile. Der Rückweg
besteht im Start der früheren Installation. Eine Deinstallation mit
Datenlöschung bleibt eine ausdrückliche Entscheidung.

## Prüfnachweise

- Native Linux-Auswahl: 45 Tests bestanden. Qobuz-Unit-Tests: 3 bestanden.
  Rust-Formatierung, Linux-Clippy und actionlint haben ebenfalls bestanden.
- Manifest, Desktop-Eintrag, AppStream, Startprogramm und MPRIS-Busname
  wurden gegeneinander geprüft. Die neuen SVGs lassen sich ohne Netz- oder
  Schriftressourcen rendern. Desktop-Datei und AppStream wurden im GNOME-50-
  Container validiert.
- Die dokumentierte Profilkopie wurde für native und Flatpak-Pfade mit
  synthetischen Daten geprüft. Fehlende Quellen hinterlassen kein Ziel.
  Erfolgreiche Kopien haben Modus `0600`. Ein Wiederholungsversuch erhält
  Quelle, bestehendes Ziel und einen Marker der Originalinstallation.

## Abnahme und offene Punkte

- [Checks des aktuellen PR-Stands](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
  zeigen die CI-Prüfungen. Der Build veröffentlicht
  `qobine-plasma-test-x86_64` auf der Actions-Seite des Laufs.
- Aktualisierte, echte Anwendungsbilder sowie der endgültige Branding-Entscheid
  stehen aus. Die Umbenennung des GitHub-Repositorys ist separat abzustimmen.
- Der Wechsel der App-ID braucht eine neue Installation. Für den Praxistest
  Qobine Plasma, Qobine Cachy und Qobine unter Plasma/Wayland vergleichen.
  Launcher, Mediensteuerung, Anmeldung, Ausgabe und Profilübernahme mit
  realen Nutzerdaten sind manuelle Prüfungen.
- GVfs-Abhängigkeit und GTK-Suche mit Titelergebnissen gehören zu Phase 2.
  SQLite-Klartext, Wallet-Migration und Disconnect-Protokoll sind in der
  [Sicherheitsdokumentation](../gtk-module/QA.md) erfasst.
