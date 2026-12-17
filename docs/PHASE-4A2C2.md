# Phase 4A.2c.2 · Now Playing und Playerleiste

Die Praxistests zu 4A.2c.1 unter CachyOS, KDE Plasma und Wayland waren
funktional erfolgreich. Die kompakte Playerleiste sparte weniger Platz als
erwartet. Der größere Platzgewinn kam von der kompakten Navigation.
[Phase 4A.2c.1](PHASE-4A2C1.md)

## Umsetzung

- In Original und Classic öffnet die Playerleiste **Now Playing** über das
  Vollbildsymbol oder F11. Die Rücktaste, Esc oder nochmals F11 führen
  zur zuvor geöffneten Ansicht zurück. Bibliothek, Suche und Seitenstapel
  bleiben dabei erhalten.
- Der eigene Vollbildbereich zeigt ein adaptives Cover, Titel, Interpret,
  Album, Transport, Zeitleiste, Lautstärke und vorhandene Ausgabegeräte.
  Die Aufnahmequalität stammt aus dem Qobuz-Katalog. Die tatsächliche
  Audioausgabe wird von der vorhandenen GTK-Schnittstelle nicht gemessen.
- Die Warteschlange bleibt der bestehende Tracklist-Zustand. Ihre
  einblendbare Liste stellt die aktuelle Reihenfolge dar, markiert den
  aktuellen Titel und nutzt für die Auswahl den vorhandenen Sprungbefehl.
  Die Favoriten verwenden die bestehende Bibliotheksabfrage und dieselben
  Aktionen wie die Titelzeilen. Ohne geladenen Favoritenstatus bleibt
  die Aktion deaktiviert.
- Compact verwendet eine horizontale Anordnung und bricht bei
  schmalen Fenstern um. Die Qualitätszeile zieht in den Titeltooltip.
  GTK steuert den Umbruch ohne Root-Wechsel. Ein ausdrücklicher Wechsel
  von Ansicht oder Playergröße kann die gemeinsam genutzten Widgets
  umhängen. Das geschützte Profil und der Speicherschlüssel
  `player-size` bleiben durch reguläre Updates kompatibel.
- Globale Shuffle- und Repeat-Zustände fehlen im gemeinsamen
  Wiedergabepfad. Ihre Prüfung gehört zusammen mit vollständigem
  Playlist Shuffle Play zu 4A.3. [Roadmap](../ROADMAP.md)

Die wesentlichen Änderungen liegen in `gtk-module/src/ui/now_playing_bar.rs`
und `now_playing_bar/view.rs`. `lib.rs`, `ui.rs` und `app_shell.rs`
verbinden die bestehenden Wiedergabe- und Favoritenaktionen damit.
[Designschnittstelle](DESIGN-INTERFACE.md)

## Messwerte und Prüfung

Die frühere Compact-Ansicht verkleinerte Cover und Randabstände. Die
Zeitleistenanordnung und zusätzliche Metadatenzeile in Classic blieben
davon unberührt. Der neue Umbruch spart am meisten, wenn Metadaten,
Steuerung und Zeitleiste auf eine Zeile passen.

| X11 mit langen Metadaten | Standard | Compact |
| --- | ---: | ---: |
| Classic, 930–970 px Fensterbreite | 127 px | 63 px |
| Original, 930 px Fensterbreite | 85 px | 63 px |
| Classic, 350–361 px Fensterbreite | 179 px | 153 px |
| Original, 350–381 px Fensterbreite | 147 px | 101–139 px |

Das sind zugeteilte GTK-Höhen mit synthetischen Daten, keine KWin-
Praxismessungen. Bei sehr schmalen Fenstern benötigen die vollständigen
Bedienelemente weiterhin mehrere Zeilen.

- Linux-Workspace- und Qobuz-Unit-Tests, Formatprüfung, reguläres
  Workspace- und GTK-Clippy sowie GTK-Build im GNOME SDK 50 bestanden.
- Je 20 GTK-Tests unter X11/Xvfb und headless Weston mit aktivem AT-SPI.
  Die Display-Fixture prüft die Rückkehr zur Suche samt Fokus,
  synthetische Wiedergabe, Warteschlange, Favoriten-Erfolg und -Fehler
  sowie die Abmeldung aus Now Playing. Fenster-Resize verursachte
  bei den beobachteten Navigations- und Playerwidgets null Root-Wechsel.
- Beim sehr schnellen Vollbildwechsel konnte Weston die erste
  Unfullscreen-Anfrage vor dem ersten Vollbild-Frame verwerfen.
  Die Bibliothek wird sofort wieder eingeblendet. Bestätigt der
  Compositor den Austritt bis zum nächsten Frame noch nicht, fragt
  GTK einmal erneut an, sofern Now Playing geschlossen bleibt.
- Das lokale x86_64-Update über die 4A.2c.1-Fixture bestand mit vorhandenen
  und frischen geschützten Profilen. SQLite 3.54.0 und Datenbankintegrität
  wurden verifiziert. `appearance.ini` mit `player-size=compact` und die
  versiegelten synthetischen Qobuz- und Disconnect-Daten blieben bytegleich
  und mit dem Test-Secret-Portal lesbar. Beide Profile starteten offline.
- Der frühere strikte GTK-Clippy-Lauf mit `--all-targets` meldete
  bestehende Test-Fixture-Lints. Diese verbleiben für Phase 9.

## Praktische Abnahme

Der Nutzer hat 4A.2c.2 unter CachyOS mit KDE Plasma und Wayland
funktional abgenommen. Die kompakte Playerleiste spart deutlich mehr
Platz und Now Playing funktioniert in Original und Classic. Die beiden
Profile unterscheiden sich optisch weiterhin geringfügig. Albumcover
lassen sich in Original bislang nicht individuell verkleinern. Bei sehr
kleinen Fenstern bleibt die Lesbarkeit eingeschränkt, Tooltips sind
verfügbar. Neue Stabilitätsprobleme wurden nicht gemeldet.

Individuelle Größen und Platzverteilung gehören zu 4A.5. Eigene
Now-Playing-Gestaltungen folgen in Frosted und Manga. Für Connect mit
mehreren Geräten, unterschiedliche TV-Größen und Skalierungen sowie
Updates mit einer echten Wallet-Sitzung wurden in der Rückmeldung
keine separaten Ergebnisse genannt.
[GTK-QA](../gtk-module/QA.md) ·
[Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
