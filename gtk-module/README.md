# Qobine Plasma

Qobine Plasma ist ein distributionsübergreifender GTK-Fork für KDE Plasma
und Wayland.
Sie basiert auf [Qobine von Sofus Addington](https://github.com/SofusA/qobine).
Der Quellcode steht unter GPL-3.0-or-later.

## Installation und Bedienung

Der reguläre Testbuild verwendet `io.github.unbeugsamer.QobinePlasma`.
Die frühere Secure-Test-Version hat die eigene ID
`io.github.unbeugsamer.QobinePlasma.SecureTest`. Auch das Original
(`io.github.sofusa.qobine`) und Qobine Cachy
(`io.github.unbeugsamer.QobineCachy`) haben getrennte IDs.

### Testversion auf Linux installieren

1. Öffne den **Actions**-Lauf von PR #1. Für einen neuen Lauf wähle den
   Workflow **Checks and test Flatpak** (auf `main` ggf. noch **On Pull
   Request To Main**) und starte **Run workflow** auf
   `codex/cachy-gtk-modernization`. Die manuelle Ausführung erzeugt nur
   das x86_64-Testpaket. Dafür sind Schreibrechte für Actions erforderlich.
2. Lade unter **Artifacts** `qobine-plasma-test-x86_64` herunter und entpacke
   das ZIP. Der Dateiname im ZIP kann einen Architekturzusatz tragen.
   Verwende beim folgenden Befehl den tatsächlichen Dateinamen.
3. Installiere Flatpak aus der Paketverwaltung deiner Distribution. Auf
   CachyOS und Arch geht das mit `sudo pacman -S flatpak`, auf Fedora mit
   `sudo dnf install flatpak` und auf Debian/Ubuntu mit `sudo apt install
   flatpak`. Installiere danach das Bundle und starte gezielt die Testbranch.

```sh
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install --user ./qobine-plasma-x86_64.flatpak
flatpak run io.github.unbeugsamer.QobinePlasma//test
```

Bei einer neuen Testversion die Datei aus dem neueren Actions-Lauf verwenden
und mit `flatpak install --user --reinstall ./qobine-plasma-x86_64.flatpak`
einspielen. Der Datenbereich gehört zur App-ID und bleibt bei einem Update
erhalten. Das Test-Flatpak ist ein GitHub-Actions-Artefakt.

### Testversion deinstallieren

```sh
flatpak uninstall --user io.github.unbeugsamer.QobinePlasma//test
```

Der Befehl behält die lokalen Fork-Daten. Wenn keine weitere Installation
dieser App-ID verwendet wird und du das Fork-Profil mitsamt Anmeldung,
Einstellungen und Cache löschen willst, kannst du bei der Deinstallation
`--delete-data` ergänzen. Der Datenordner ist
`~/.var/app/io.github.unbeugsamer.QobinePlasma`. Sichere ihn bei Bedarf vor
dem Löschen. Die separate App-ID des Originals bleibt installierbar.

### Paket selbst bauen

Der Build verwendet GNOME SDK und Platform 50 sowie die passende
Rust-Erweiterung. Installiere dazu `flatpak-builder` aus der Paketverwaltung
deiner Distribution. Flatpak Builder lädt die in `cargo-sources.json` gelisteten
Quellen mit Prüfsummen. Cargo baut und testet mit diesen Quellen und den
eingecheckten SQLx-Metadaten offline.

```sh
flatpak-builder --user --install-deps-from=flathub --force-clean --default-branch=test --repo=out/flatpak-repo out/flatpak-build io.github.unbeugsamer.QobinePlasma.json
flatpak build-bundle out/flatpak-repo out/qobine-plasma-x86_64.flatpak io.github.unbeugsamer.QobinePlasma test
```

Öffne beim ersten Start **Qobuz Account** und melde dich im integrierten
WebKit-Fenster bei Qobuz an, sobald der Kontodialog den sicheren Speicher
als verfügbar meldet. Für
Streaming ist ein aktives Qobuz-Abonnement erforderlich. Unter **Preferences →
Appearance** lassen sich Theme, Kachelabstände und Akzentquelle ändern. Die
Wiedergabeleiste öffnet mit **F11** die Vollbildansicht. **Esc** stellt die
Bibliotheksansicht wieder her. Die Angabe **Available** zeigt veröffentlichte
Titelinformationen. Die tatsächliche Stream- und Geräteausgabe kann davon
abweichen. Unter **Design profile** stehen **Original**, **Classic**
als Standard, **Frosted** und **Frosted Fusion** zur Wahl. Frosted Fusion
verwendet ein adaptives Dock und passt die Kartenbreite in Discover an
das Fenster an. Die Auswahl wird beim Neustart wiederhergestellt.
[Frosted Fusion](../docs/FROSTED-FUSION.md) · [Designschnittstelle v1](../docs/DESIGN-INTERFACE.md)

### Katalog und Bibliothek durchsuchen

Die Lupe oder **Ctrl+K** öffnet die globale Qobuz-Suche. Der Ergebnisfilter
bietet **All**, **Tracks**, **Albums**, **Artists** und **Playlists**. Aktiviere
einen abspielbaren Titel für die direkte Wiedergabe. Das Titelmenü bietet
Aktionen für Favoriten, Playlists und Warteschlange. **Ctrl+F** öffnet den
lokalen Filter auf einer Bibliotheksseite oder Playlist. **Esc** schließt die
Katalogsuche und kehrt zur vorherigen Ansicht zurück. Unter **Preferences →
Appearance → Navigation** stehen **Standard** und **Compact** zur Wahl.

Cover werden direkt per HTTPS geladen. Der separate Bildcache liegt im
XDG-Cacheverzeichnis unter `qobine-plasma/artwork-v1`. Er benötigt kein GVfs.
Unter KDE Plasma mit Wayland nutzt das Flatpak für die Standby-Sperre bei
Wiedergabe das Desktop-Portal. Die praktische Abnahme unter Plasma ist offen.
[Phase-2-Bericht](../docs/PHASE-2.md)

## Lokale Daten und Datenschutz

Das geschützte Profil verwendet dauerhafte XDG-Pfade unter
`qobine-plasma-protected`. Der Kontobereich prüft bei jedem Start die
geschützte Speicherung. Frühere SQLite-Profile werden separat verwaltet.
Vorhandene Daten aus Qobine Cachy oder der regulären Plasma-Testversion
bleiben zur manuellen Bereinigung erhalten. Details zu
Schlüsselspeicher, Offline-Fehlern, Disconnect und Profilgrenzen stehen
im [Bericht zu Phase 3D](../docs/PHASE-3D.md).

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

Vor einer Veröffentlichung gehören ein frisch installiertes Flatpak, ein
paralleler Start mit dem Vorgänger, ein Update innerhalb derselben App-ID und ein Durchlauf mit Qobuz-Anmeldung und Wiedergabe
zur Abnahme. Das Design lässt sich in den Einstellungen zurückschalten. Für
einen Versionsrollback das letzte veröffentlichte Flatpak und eine lokale
Sicherung des Fork-Profils behalten. Profil-Sicherungen gehören außerhalb des
Repositories in ein geschütztes Verzeichnis.

Stabile Veröffentlichungen erfordern in `release.yml` eine manuelle
Bestätigung auf einem freigegebenen Versionstag. Ein Testlauf veröffentlicht
ausschließlich ein Actions-Artefakt.
