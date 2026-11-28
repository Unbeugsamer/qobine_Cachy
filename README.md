# Qobine Plasma

<img src="flatpak/icon.svg" alt="Qobine Plasma" width="96" align="right">

Qobine Plasma ist ein unabhängiger Musikplayer für Qobuz unter Linux mit
Schwerpunkt auf KDE Plasma und Wayland. Technische Grundlage sind Rust, GTK4
und Libadwaita. Das Projekt basiert auf [Qobine von Sofus Addington](https://github.com/SofusA/qobine)
und ist weder eine offizielle KDE-Anwendung noch ein offizieller Qobuz-Client.
Für Streaming ist ein aktives Qobuz-Abonnement erforderlich. Die vorhandene
Streaming-Berichterstattung zur Künstlervergütung bleibt erhalten.

## Testen und installieren

Die aktuelle Testversion heißt **Qobine Plasma Secure Test** und verwendet die
eigene Flatpak-ID `io.github.unbeugsamer.QobinePlasma.SecureTest`.
Die vorhandenen Qobine-, Qobine-Cachy- und Qobine-Plasma-Profile bleiben
separat. Lade unter **Artifacts** den Build
`qobine-plasma-secure-test-x86_64` herunter.
[PR-Prüfungen](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
· [Geschütztes Testprofil](docs/PHASE-3C2.md)

[Installation, Aktualisierung, Deinstallation und optionaler Profilwechsel](gtk-module/README.md)
· [Bekannte Einschränkungen und Sicherheit](gtk-module/QA.md)

## Funktionsstand

| Stand | Umfang |
| --- | --- |
| **Implementiert** | Bibliothek, Favoriten, Warteschlange, Playlist-Aktionen und Wiedergabesteuerung. Adaptive GTK-Navigation, Vollbildplayer, System/Hell/Dunkel/AMOLED, Originalprofil, individuelle und dynamische Akzente. Cover ohne GVfs. GTK-Katalogsuche mit Titeln, Alben, Künstlern und Playlists. Tastaturkürzel für Katalog und Bibliotheksfilter. MPRIS-Fensteraktivierung und Flatpak-Standby-Sperre über das Desktop-Portal. |
| **Experimentell** | Qobuz Connect und die Entwicklungspakete des Forks. Der Connect-Status hängt von Client und Gerät ab. |
| **Geplant** | Praxistest der neuen Plasma-Integration, sicherere Speicherung und die Profile Classic, Frosted und Manga. |

Die [Roadmap](ROADMAP.md) und der [Phase-1-Vergleich](docs/PHASE-1.md) zeigen,
was bereits aus dem Original übernommen und was im Fork hinzugefügt wurde.
[Phase-2-Bericht](docs/PHASE-2.md) · [Changelog](CHANGELOG.md) · [Branding-Vorschläge](docs/BRANDING.md) · [Entwicklungsregeln](AGENTS.md)

## Weitere Frontends und Dienste

Das Repository enthält die von Qobine übernommenen [Terminal-](/tui-module),
[Web-](/web-module) und [RFID-Clients](/rfid-module), den
[Connect-Player](/connect-module) und den [Disconnect-Dienst](/disconnect-server-module).
Projektname und Flatpak-Identität dieser Phase betreffen die GTK-Anwendung.
Die CLI-Einstiegspunkte der anderen Frontends behalten ihre bisherigen Namen.

Für Linux-Builds werden ALSA-Entwicklungsdateien und pkg-config gebraucht. Für
GTK ist der dokumentierte Flatpak-Build mit GNOME SDK 50 die Referenz. Die
Weboberfläche verwendet Node.js und die eingecheckte npm-Lockdatei.
SQLx kann gegen die eingecheckten Metadaten offline bauen. Die `justfile`-Rezepte
richten bei Bedarf eine Entwicklungsdatenbank ein.

## Herkunft und Lizenz

Qobine stammt von Sofus Addington und begann als Fork von
[hifi.rs](https://github.com/iamdb/hifi.rs). Der Quellcode steht unter
[GPL-3.0-or-later](LICENSE). Die AppStream-Metadaten stehen unter CC0-1.0.
Die frühere GTK-Oberfläche ist in den historischen Upstream-Abbildungen
dokumentiert. Eigene aktuelle Screenshots gehören zur Release-Abnahme.

Das GitHub-Repository bleibt bis zur Abstimmung unter
[Unbeugsamer/qobine_Cachy](https://github.com/Unbeugsamer/qobine_Cachy).
