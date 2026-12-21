# Qobine Plasma

<img src="flatpak/icon.svg" alt="Qobine Plasma" width="96" align="right">

Qobine Plasma ist ein unabhängiger Musikplayer für Qobuz unter Linux mit
Schwerpunkt auf KDE Plasma und Wayland. CachyOS dient als praktische
Referenzplattform. Technische Grundlage sind Rust, GTK4
und Libadwaita. Das Projekt basiert auf [Qobine von Sofus Addington](https://github.com/SofusA/qobine)
und ist weder eine offizielle KDE-Anwendung noch ein offizieller Qobuz-Client.
Für Streaming ist ein aktives Qobuz-Abonnement erforderlich. Die vorhandene
Streaming-Berichterstattung zur Künstlervergütung bleibt erhalten.

## Testen und installieren

Die aktuelle Testversion heißt **Qobine Plasma** und verwendet die
reguläre Flatpak-ID `io.github.unbeugsamer.QobinePlasma`.
Die vorhandenen Qobine-, Qobine-Cachy- und Qobine-Plasma-Profile bleiben
separat. Lade unter **Artifacts** den Build
`qobine-plasma-test-x86_64` herunter.
[PR-Prüfungen](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
· [Geschützte Speicherung und Umstellung](docs/PHASE-3D.md)

[Installation, Aktualisierung, Deinstallation und optionaler Profilwechsel](gtk-module/README.md)
· [Bekannte Einschränkungen und Sicherheit](gtk-module/QA.md)

## Funktionsvergleich mit Qobine

Der Vergleich bezieht sich auf den [Upstream-Stand `c984e224`](https://github.com/SofusA/qobine/tree/c984e224).
Qobine Plasma konzentriert sich auf die grafische Linux-Desktop-Anwendung
für KDE Plasma und Wayland. Das reguläre Plasma-Flatpak liefert das
GTK-Programm samt Paketressourcen aus.

| Bereich | Qobine (Upstream) | Qobine Plasma |
| --- | --- | --- |
| Grafische Desktop-App | GTK/Libadwaita mit GNOME-Schwerpunkt, Flatpak `io.github.sofusa.qobine` auf Flathub. | GTK/Libadwaita mit Schwerpunkt KDE Plasma und Wayland, eigenes Test-Flatpak `io.github.unbeugsamer.QobinePlasma` und getrenntes Profil. |
| Bibliothek, Suche und Wiedergabe | Bibliothek, Favoriten, Wiedergabe und GTK-Katalogsuche nach Alben, Künstlern und Playlists. | Zusätzlich GTK-Titelsuche, sichtbare globale Suche, Tastaturkürzel und erweiterte Bibliotheksfilter. Die Cover laden ohne GVfs. Vollständiges Playlist Shuffle Play, lokales Shuffle und Repeat verwenden denselben Playerzustand. |
| Darstellung | Ursprüngliches Adwaita-Layout. | Original, Classic als Standard, Frosted und Frosted Fusion. Individuelle Playergröße, Now Playing und profilabhängige Farben und Glasmaterialien. Frosted Fusion ergänzt ein adaptives Dock und vollständige sichtbare Kartenreihen in Discover. [Designprofile](docs/FROSTED-FUSION.md) |
| Lokale Zugangsdaten | Das GTK-Profil des verglichenen Stands verwendet SQLite für Zugangsdaten. | Geschützte Speicherung im regulären GTK-Profil über das XDG Secret Portal unter Flatpak und Secret Service unter nativem Linux. |
| Qobuz Connect | Experimentelle Integration im GTK-Client und weiteren Frontends. Ein eigenständiger Connect-Player ist im Repository verfügbar. | Experimentell im GTK-Flatpak integriert und über **Preferences → Shared playback → Connect** aktivierbar. Praxistests mit der Qobuz-App und unterschiedlichen Geräten stehen für Plasma aus. Der eigenständige Player bleibt im Repository. |
| Disconnect | Selbst gehosteter Qobine-Dienst. Der verglichene Client verwendet das ursprüngliche Protokoll mit Zugangsdaten in der URL. | GTK-Client für Disconnect v2 mit Header-Authentifizierung über geprüftes HTTPS. Der passende Server wird separat gebaut. Upstream- und v2-Gegenstellen sind inkompatibel. |
| Terminal-App, Webserver, Web-UI und RFID-Player | Eigene Frontends beziehungsweise Dienste im Upstream-Repository. | Als Upstream-Komponenten im Repository erhalten. Außerhalb des regulären Plasma-Flatpaks. |

## Test- und Supportumfang

Paketierung, Sicherheitszusagen, Praxistests und Projekt-Support von Qobine
Plasma konzentrieren sich auf die GTK-Anwendung und ihr reguläres
Linux-Flatpak. KDE Plasma auf Wayland ist die Referenz. X11 bleibt
ein Kompatibilitätsziel. Für GNOME und andere Linux-Desktops gelten
keine eigenen Optimierungs- oder Supportzusagen. Windows und macOS
sind keine Zielplattformen. Reguläre CI prüft Linux auf x86_64 und
aarch64 sowie Flatpak. GTK-Displaytests sind unter X11 und headless
Wayland mit AT-SPI vorgesehen. Der geschützte GTK-Speicher gilt für
das reguläre GTK-Profil. Der
[Fork-Sicherheitsstand](docs/SECURITY-CONCEPT.md) hält verbleibende
Risiken fest. Workspace-CI prüft auch gemeinsam genutzten Code und weitere
Komponenten. Die Terminal-App, der Webserver mit Web-UI, der RFID-Player
und der eigenständige Connect-Player haben keine eigene Plasma-Abnahme
oder Supportzusage.

Für Qobuz Connect dokumentiert das [Connect-Modul](connect-module/README.md)
die geerbten Fähigkeiten und Grenzen, darunter fehlende Unterstützung für
Shuffle, Wiederholung und Autoplay im Connect-Modus. Disconnect v2 ist als
GTK-Client und separat betreibbarer Server implementiert. Die
[Phase-3E-Prüfungen](docs/PHASE-3E.md) decken beide Gegenstellen automatisiert
ab. Ein Mehrgeräte-Praxistest unter KDE Plasma und Wayland sowie der
Praxistest mit eigenem Reverse-Proxy stehen aus. Die Wiedergabemodi
gelten auf dem aktiven lokalen Player. Qobuz Connect steuert seine eigene
Warteschlange. Disconnect v2 verteilt die sichtbare Reihenfolge, ohne
Shuffle- und Repeat-Modi an andere Geräte zu übertragen.
[Wiedergabemodi und Grenzen](docs/PHASE-4A3.md)

[Roadmap](ROADMAP.md) · [Phase-1-Vergleich](docs/PHASE-1.md) · [Phase-2-Bericht](docs/PHASE-2.md) · [Changelog](CHANGELOG.md) · [Branding-Vorschläge](docs/BRANDING.md) · [Entwicklungsregeln](AGENTS.md)

## Weitere Frontends und Dienste

Das Repository enthält die von Qobine übernommenen [Terminal-App](tui-module),
[Webserver und Web-UI](web-module) und den [RFID-Player](rfid-module).
Der [eigenständige Connect-Player](connect-module) und der
[Disconnect-Server](disconnect-server-module) werden separat gebaut.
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
