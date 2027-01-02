# Phase 4A.2c.1 · Gemeinsame Playerleiste und individuelle Playergröße

Phase 4A.2b wurde laut Nutzer unter CachyOS mit KDE Plasma und Wayland
in allen elf Praxistests abgenommen. Deren Testgegenstand war die
stabile Navigation und gemeinsame Suchbedienung.
[Phase 4A.2b](PHASE-4A2B.md)

## Playerleiste

Unter **Preferences → Appearance → Player size** steht in Original und
Classic **Standard** oder **Compact** zur Wahl. Compact verwendet kleinere
Cover und engere Abstände. Die Wahl wird als `player-size` im geschützten
`appearance.ini` gespeichert. Ältere Dateien ohne Schlüssel verwenden
den Profilstandard, derzeit Standard. Kompakte Bibliotheksdichte
bestimmt die Playergröße ab dieser Phase nicht mehr. Andere gespeicherte
Darstellungswerte gelten weiterhin. [Designschnittstelle](DESIGN-INTERFACE.md)

Beide Größen verwenden dieselben Widgets und Aktionen. Die Umstellung
ändert Abmessungen und Abstände. Transport und Ausgabe bilden getrennte
Gruppen. Play, Pause und Buffering sind per Symbol, Tooltip und
zugänglichem Namen erkennbar. Der Titeltooltip enthält zusätzlich
Interpret und Album, soweit diese Metadaten vorliegen. Classic zeigt
Bittiefe und Abtastrate aus dem Qobuz-Katalog. Die tatsächliche Ausgabe
kann die vorhandene GTK-Schnittstelle nicht bestimmen. Die bestehenden
Shuffle-Play-Aktionen in den jeweiligen Bibliotheksansichten bleiben
erreichbar. Die Playerleiste hatte keine globalen Shuffle-/Repeat-Schalter.

F11 und Esc steuern weiterhin die bisherige Vollbildfunktion mit eigener
Covergröße. Die eigenständige Now-Playing-Ansicht folgt in 4A.2c.2.
Die GTK-Seitenleiste bleibt fest eingehängt.

## Dateien

- `gtk-module/src/ui/design.rs` und `appearance.rs` für Profilstandard,
  unabhängige Auflösung und Weitergabe der Größe.
- `gtk-module/src/ui/appearance/settings.rs` und `preferences.rs` für
  Speicherung und Auswahl.
- `gtk-module/src/ui/now_playing_bar.rs` für Anordnung, Größen und Tooltips.
- `gtk-module/src/ui/app_shell/resize_test.rs`, die Appearance- und
  Player-Tests für Größen, Maße, Fokus, Status und Regressionen.
- Roadmap, Changelog, [GTK-QA](../gtk-module/QA.md), Designschnittstelle
  und [Manga-Konzept](DESIGN-MANGA-CONCEPT.md) für Planung und Prüfumfang.

## Prüfungen

- Linux-Workspace- und Qobuz-Unit-Tests, Formatprüfung sowie Clippy
  für Workspace und GTK bestanden. GTK-Build mit dem GNOME SDK 50 bestanden.
  Ein zusätzlicher strikter GTK-Clippy-Lauf mit `--all-targets` meldet
  weiterhin vorhandene Lints in Test-Fixtures, darunter `unwrap()`
  und ein `assert!` mit Gleichheitsvergleich.
- Je 20 GTK-Tests unter X11/Xvfb mit EWMH und headless Weston mit jeweils
  aktivem AT-SPI. Die Test-Fixture deckt beide Größen und Profile,
  Wechsel bei simulierter Wiedergabe, unveränderte Wiedergabebefehle,
  Titel, Position und Lautstärke sowie ältere und ungültige Einstellwerte
  ab. Die Tests prüfen Tooltips, zugängliche Namen, fokussierbare Steuerung,
  F11/Esc, Suche, Bibliotheksfilter, Größenänderungen mit offenem
  Sortiermenü sowie null Root-Wechsel der beobachteten Navigations-
  und Playerwidgets beim Resize. Die geringste Fensterbreite war
  350 px unter X11 und 360 px unter Weston. Der Größenwechsel der
  Playerleiste selbst änderte ihren Root ebenfalls nicht. Profilwechsel
  mit anderer Zeitleistenposition hängten weiterhin die Zeitleiste um.
- Der Displaytest verwendet GTK 4.22.4 und Libadwaita 1.9.3. Mesa-,
  IBus- und Portalwarnungen der isolierten Testumgebung traten mit
  Software-Rendering und ohne regulären Flatpak-Portal-Dienst auf.
  Sie führten zu keinem fehlgeschlagenen Test.
- Das lokale x86_64-Paket mit dem SDK-Build wurde über die isolierte
  4A.2b-Fixture installiert. Frisches und vorhandenes geschütztes Profil
  starteten offline und die SQLite-Integritätsprüfung bestand. SQLite 3.54.0
  war eingebunden. Der Hash von `appearance.ini` mit `player-size=compact`
  und die Hashes der synthetischen versiegelten Qobuz- und Disconnect-Datensätze
  blieben gleich. Die Datensätze waren mit dem Test-Secret-Portal weiterhin lesbar.
- Für das reguläre x86_64-Testpaket prüft der Flatpak-Job die beibehaltene
  SQLite-Version vor dem Upload. [Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

## Praktische Abnahme

Die neue Playerleiste wurde in dieser Phase mit synthetischen Daten
geprüft. Die manuelle Abnahme unter KWin mit echtem Qobuz-Konto,
echter Wiedergabe, Hardware-Rendering und verschiedenen
Plasma-Skalierungen steht aus. Die aktualisierte Roadmap hält
Now Playing, die unveränderte Planung für „Meine Musik“, die spätere
Bedienprüfung sowie Frosted und Manga als eigene Vorhaben fest.
