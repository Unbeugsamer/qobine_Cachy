# Qobine Cachy

Qobine Cachy ist die GTK-Oberfläche des Qobine-Forks für CachyOS und KDE Plasma.
Sie basiert auf [Qobine von Sofus Addington](https://github.com/SofusA/qobine).
Der Quellcode steht unter GPL-3.0-or-later. Das Bild unten zeigt die Oberfläche
des Ausgangsprojekts.

![GTK-Oberfläche des Ausgangsprojekts](/assets/qobine-gtk.png)

## Installation und Bedienung

Das Fork-Paket verwendet die App-ID `io.github.unbeugsamer.QobineCachy`.
Das Original verwendet weiterhin `io.github.sofusa.qobine`.

### Testversion unter CachyOS installieren

1. Öffne den **Actions**-Lauf von PR #1. Für einen neuen Lauf wähle den
   Workflow **Checks and test Flatpak** (auf `main` ggf. noch **On Pull
   Request To Main**) und starte **Run workflow** auf
   `codex/cachy-gtk-modernization`. Die manuelle Ausführung erzeugt nur
   das x86_64-Testpaket. Dafür sind Schreibrechte für Actions erforderlich.
2. Lade unter **Artifacts** `qobine-cachy-test-x86_64` herunter und entpacke
   das ZIP. Der Dateiname im ZIP kann einen Architekturzusatz tragen.
   Verwende beim folgenden Befehl den tatsächlichen Dateinamen.
3. Installiere das Bundle und starte gezielt die Testbranch.

```sh
sudo pacman -S flatpak
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install --user ./qobine-cachy-x86_64.flatpak
flatpak run io.github.unbeugsamer.QobineCachy//test
```

Bei einer neuen Testversion die Datei aus dem neueren Actions-Lauf verwenden
und mit `flatpak install --user --reinstall ./qobine-cachy-x86_64.flatpak`
einspielen. Der Datenbereich gehört zur App-ID und bleibt bei einem Update
erhalten. Das Test-Flatpak ist ein GitHub-Actions-Artefakt.

### Testversion deinstallieren

```sh
flatpak uninstall --user io.github.unbeugsamer.QobineCachy//test
```

Der Befehl behält die lokalen Fork-Daten. Wenn keine weitere Installation
dieser App-ID verwendet wird und du das Fork-Profil mitsamt Anmeldung,
Einstellungen und Cache löschen willst, kannst du bei der Deinstallation
`--delete-data` ergänzen. Der Datenordner ist
`~/.var/app/io.github.unbeugsamer.QobineCachy`. Sichere ihn bei Bedarf vor
dem Löschen. Die separate App-ID des Originals bleibt installierbar.

### Paket selbst bauen

Der Build verwendet GNOME SDK und Platform 50 sowie die passende
Rust-Erweiterung. Flatpak Builder lädt die in `cargo-sources.json` gelisteten
Quellen mit Prüfsummen. Cargo baut und testet mit diesen Quellen und den
eingecheckten SQLx-Metadaten offline.

```sh
sudo pacman -S flatpak-builder
flatpak-builder --user --install-deps-from=flathub --force-clean --default-branch=test --repo=out/flatpak-repo out/flatpak-build io.github.unbeugsamer.QobineCachy.json
flatpak build-bundle out/flatpak-repo out/qobine-cachy-x86_64.flatpak io.github.unbeugsamer.QobineCachy test
```

Melde dich beim ersten Start im integrierten WebKit-Fenster bei Qobuz an. Für
Streaming ist ein aktives Qobuz-Abonnement erforderlich. Unter **Preferences →
Appearance** lassen sich Theme, Kachelabstände und Akzentquelle ändern. Die
Wiedergabeleiste öffnet mit **F11** die Vollbildansicht. **Esc** stellt die
Bibliotheksansicht wieder her. Die Angabe **Available** zeigt veröffentlichte
Titelinformationen. Die tatsächliche Stream- und Geräteausgabe kann davon
abweichen. **Original appearance** stellt die Libadwaita-Standardstile und die
ursprüngliche Anordnung der Zeitleiste wieder her. Die schmale Navigation und
die getrennte Paketidentität bleiben dabei erhalten.

## Lokale Daten und Datenschutz

Der native GTK-Fork verwendet eigene XDG-Standardpfade für die SQLite-Datenbank
(`qobine-cachy/data.db`), den Audiocache (`qobine-cachy/audio`) und die
Darstellung (`qobine-cachy/appearance.ini`). Flatpak führt diese Pfade im
anwendungseigenen Datenbereich. Das GTK-Profil ignoriert `DATABASE_URL`
zur Laufzeit. Der Cargo-/SQLx-Build und die übrigen Frontends können die
Variable weiterhin nutzen. Ein manuell gewählter Cachepfad hat Vorrang.
Wähle dafür einen eigenen Ordner für die Testversion.

OAuth-Codes, Token, Sitzungsdaten, Anfrageparameter und ein Streaming-Rohpayload
wurden aus konkreten Protokollstellen entfernt. Sensible HTTP-Header sind als
solche markiert. Die vorhandene SQLite-Speicherung von Qobuz-Token,
anwendungsbezogenen Dienstwerten und optionalen Disconnect-Passwörtern erfolgt
weiterhin im Klartext. Behandle die Datenbank und Sicherungen als vertraulich.
Neue Standard-Datenverzeichnisse werden unter Unix mit Zugriff für den
Eigentümer angelegt. Bestehende Dateirechte und benutzerdefinierte Pfade müssen
bei einer Sicherheitsprüfung gesondert betrachtet werden. Eine Migration zu
Secret Service oder KWallet würde einen eigenen, abzustimmenden Entwurf für
native und Flatpak-Profile erfordern. Das Disconnect-Protokoll transportiert
sein gemeinsames Passwort in URL-Parametern. Server und Reverse Proxies können
diese Parameter protokollieren. Der Client entfernt die URL aus
HTTP-Fehlern und protokolliert keine Tracklisten oder Gerätenamen. Diese Protokolleigenschaft betrifft den
bestehenden Client und Server und wird separat bewertet.

## Entwicklung und Freigabe

| Prüfbare Aufgabe | Komplexität und Abhängigkeiten | Manuelle Abnahme |
| --- | --- | --- |
| GTK-/Flatpak-Basis und Identität | Mittel. GNOME SDK, Cargo-Quellen, Desktop-ID, MPRIS und lokale Datenpfade. | Original und Fork nebeneinander starten. Launcher-Zuordnung, Datenpfade, Mediensteuerung und Paketupdate prüfen. |
| Darstellung und Bibliothek | Mittel. CSS, gespeicherte Einstellungen, GTK-Breakpoint und Coverladen. | Hell, Dunkel, AMOLED und Originalprofil sowie 100/125/150 Prozent Skalierung unter Plasma/Wayland prüfen. Große Bibliothek mit Tastatur und Maus nutzen. |
| Playerleiste und Vollbild | Mittel. Vorhandene Aktionen und wechselndes Fensterlayout. | Play/Pause, Seek, Lautstärke, Warteschlange, Gerätewechsel, F11 und Esc bei Titelsprüngen und schmalen Fenstern prüfen. |
| Tatsächliche Streamdaten | Hoch. Erfordert einen an den aktiven Titel gebundenen lesenden Status. Datei-, Session- und Remote-Wiedergabe liefern unterschiedliche Daten. | Katalogqualität, Streamformat und Geräteausgabe mit realen Titeln getrennt kontrollieren. |

Die Linux-CI-Tests und der GTK-Test lassen sich getrennt prüfen. Der zweite
Befehl braucht GTK/Libadwaita aus GNOME 50 und einen grafischen Display-Server
wie Xvfb. Er verwendet synthetische Testdaten.

```sh
cargo test --locked --workspace --exclude qobuz-client --exclude gtk-module
cargo test --locked -p gtk-module --lib -- --include-ignored
```

Details zu Fehlern, Rechteprüfung, verbleibenden Risiken und Teststatus stehen
im [QA-Bericht](QA.md).

Vor einer Veröffentlichung gehören ein frisch installiertes Flatpak, ein Update
vom vorherigen Fork-Paket und ein Durchlauf mit Qobuz-Anmeldung und Wiedergabe
zur Abnahme. Das Design lässt sich in den Einstellungen zurückschalten. Für
einen Versionsrollback das letzte veröffentlichte Flatpak und eine lokale
Sicherung des Fork-Profils behalten. Profil-Sicherungen gehören außerhalb des
Repositories in ein geschütztes Verzeichnis.
