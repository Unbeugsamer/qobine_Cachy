# Phase 4A.2a · Original, Classic und Profilauswahl

Unter **Preferences → Appearance → Design profile** zeigt Libadwaita
den Namen und die Kurzbeschreibung des aktiven Profils. **Original**
verwendet native GTK-/Libadwaita-Stile und die bisherige Anordnung der
Zeitleiste. **Classic** verwendet die bisherige Plasma-Gestaltung.
Der Wechsel ist sofort sichtbar. Beide Profile nutzen dieselbe
Navigation, Bibliothek, Wiedergabe und Warteschlange.

Die Liste stammt aus dem v1-Designregister. Ungültige oder doppelte
Einträge werden ausgefiltert. Eine unbekannte gespeicherte ID fällt auf
Classic zurück. Änderungen an den Eingabefeldern aktualisieren jeweils
nur den bearbeiteten Wunsch. Die Profilfähigkeiten
bestimmen die sichtbaren Felder und die Werte in ihren Listen.
Original verwendet Systemfarben und Normaldichte. Classic bietet die
bisherigen Farbschemata, normale und kompakte Abstände sowie System-,
manuelle und Coverakzente. Die integrierten Profile verwenden keine
zusätzlichen Effekte. Gespeicherte Effektwünsche bleiben erhalten.

Das bestehende `appearance.ini`-Format bleibt kompatibel. Ältere
Dateien ohne Profil-ID werden über `original` gelesen. Die App
schreibt beim nächsten Speichern weiterhin ID und Kompatibilitätswert.
Der Profilwechsel verwendet die vorhandenen Widgets. Die Zeitleiste
wechselt den Einhängepunkt, wenn sich ihre Position zwischen den
beiden Darstellungen unterscheidet. Titel, Lautstärke und Fortschritt
bleiben im Player erhalten.

Die feste Seitenleiste aus 4A.1 und die umbrechende Playerleiste gelten
für beide Profile. Der Nutzer bestätigte flüssige Fenstergrößenänderungen
mit der zweiten Nachbesserung von 4A.1 unter CachyOS, KDE Plasma und
Wayland. Die Beobachtungen zu doppelter Suche, Seitenleistenbreite,
Navigation in niedrigen Fenstern sowie Platzbedarf und gekürzten
Metadaten der Playerleiste sind 4A.2b und 4A.2c zugeordnet. Beide benötigen
eine eigene Freigabe. [Roadmap](../ROADMAP.md)

## Betroffene Dateien und Grenzen

Die Profildeskriptoren liegen in `gtk-module/src/ui/design.rs`. Der Aufbau
der Profilauswahl und ihrer Felder liegt in `ui/appearance/preferences.rs`.
`ui/appearance.rs` bindet das Einstellungsmodell und die GTK-Stile an.
Die Displaytests prüfen zusätzlich den bestehenden Player in
`ui/now_playing_bar.rs`. Datenpfade, Anwendungs-ID, Datenbank,
Schlüsselspeicher, Wiedergabelogik und Flatpak-Manifest behalten
ihre bisherigen Implementierungen.

## Prüfungen

- Der GTK-Displaytest verwendet die tatsächliche Profilauswahl. Er
  schaltet bei simulierter Wiedergabe wiederholt um und prüft Titel,
  Play/Pause-Anzeige, Position, Lautstärke und ausbleibende Playerbefehle.
  Er prüft sichtbare Optionen, gespeicherte manuelle und Coverakzente,
  die Wiederherstellung des Profils beim Laden der Datei sowie den
  Rückfall auf Classic. Die vorhandenen Fixtures prüfen ältere
  Konfigurationsdateien, Fenstergrößenänderungen und die stabile Navigation.
- Jeweils 20 GTK-Tests bestanden unter X11 und headless Wayland mit
  aktivem AT-SPI. Der Resize-Test meldete auf beiden Backends null
  Root-Wechsel. Workspace-Tests, Qobuz-Unit-Tests, Formatprüfung, Clippy
  und der GTK-SDK-Build bestanden ebenfalls.
- Der erste Rundlauftest verwendete Farbwerte zwischen zwei darstellbaren
  RGB-Bytewerten. Er verglich sie mit der kanonischen GTK-Serialisierung.
  Der korrigierte Test verwendet dieselbe 8-Bit-Repräsentation wie die
  bestehende Konfigurationsdatei.
- Die Abnahme des neuen Pakets auf dem realen Plasma-Desktop mit
  laufendem Qobuz-Stream bleibt offen. Die synthetischen Tests umgehen
  weder die geschützte Speicherung noch die vorhandenen Berechtigungen.
