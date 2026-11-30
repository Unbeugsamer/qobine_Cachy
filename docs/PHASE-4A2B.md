# Phase 4A.2b · Stabile, kompakte Navigation und Suche

## Navigation

Unter **Preferences → Appearance → Navigation** stehen **Standard**
mit Symbolen und Text sowie **Kompakt** mit Symbolen zur Wahl. Beide
Modi verwenden dieselbe scrollbare GTK-Liste, Auswahl und Bibliotheksseiten.
Zeilen behalten ihre zugänglichen Namen, Tooltips und Tastaturbedienung.
Kontozugang und Einstellungen stehen oberhalb der scrollbaren Liste.
Das tatsächliche Inhaltsminimum bestimmt die mögliche Fenstergröße.

Das bestehende SplitView bleibt dauerhaft ausgeklappt. Der gemeinsame
Navigationsstapel für Bibliothek, Suche und Details liegt im Inhaltsbereich.
Die Seitenleiste bleibt damit auch bei der Suche erreichbar. Ein Moduswechsel
ändert Beschriftungssichtbarkeit, Ausrichtung und Seitenleistenbreite.
Die Widgets bleiben eingehängt und es gibt keine breitenabhängige Umschaltung.
Adaptiv bleibt vorgemerkt, bis eine automatische Variante einschließlich
Inhaltsmindestgrößen und Skalierung unter KWin abgenommen werden kann.
Die bestehende Vollbildfunktion behält ihren Zugriff auf den Player.

Das v1-Designregister liefert den Profilstandard. Die individuelle Wahl
steht in `appearance.ini` unter `navigation` und überdauert Profilwechsel.
Ältere Dateien verwenden bei den integrierten Profilen Standard. Unbekannte
Werte verwenden ebenfalls Standard. [Designvertrag](DESIGN-INTERFACE.md)

## Suchbereiche

- **Qobuz-Katalog.** Eine Lupenschaltfläche in der sichtbaren Kopfzeile
  oder Ctrl+K öffnet das fokussierte Suchfeld. Die vorhandene Katalogsuche
  liefert Titel, Alben, Künstler und Playlists. Ergebnisdetails liegen
  oberhalb der Suche im selben Navigationsstapel. Beim Zurückkehren sind
  Ergebnis und Kategorie noch vorhanden. Esc oder Schließen beendet
  die Suche und stellt die vorherige Bibliotheks- oder Detailseite wieder
  her. Dabei wird die aktuelle Eingabe verworfen. Suchdaten bleiben im Speicher.
- **Aktuelle Ansicht.** Ctrl+F öffnet den lokalen Filter der aktiven
  Bibliotheksseite oder Playlist. Aus dem Katalog gibt es einen sichtbaren
  Wechsel zum Filter der vorherigen Ansicht, sofern dort ein Filter
  verfügbar ist. Der lokale Filter verwendet die geladenen Daten.
  Playlistzeilen behalten beim Filtern ihre Indizes und Aktionen.
  Filtern löst keine neue Qobuz-Kataloganfrage aus.
- **Meine Musik.** `StreamClient::favorites()` verwendet einen Cache
  für bereits geladene Favoriten und Playlist-Antworten. Die Abfragen
  sind begrenzt. Die Liste der Benutzerplaylists verwendet
  `limit=500` und `extra=tracks`. `parse_playlist` akzeptiert fehlende
  Titel und die separate Playlistabfrage ist ebenfalls begrenzt.
  Für vollständige Treffer innerhalb aller eigenen Playlists fehlen
  ein vollständiger Seitenabruf und ein belastbarer Ladezustand.
  Phase 4A.2d soll dies mit wiederverwendbaren Daten und ohne Synchronisierung
  bei jeder Eingabe prüfen. [Roadmap](../ROADMAP.md)

## Umfang und Abnahme

Der Nutzer hat 4A.2a in allen sechs Praxistests unter CachyOS mit KDE Plasma
und Wayland abgenommen, einschließlich Profilwechsel während der
Wiedergabe und Fenstergrößenänderungen. Die Playerdarstellung und
Now Playing gehören zu 4A.2c.

Änderungen liegen im GTK-Modul und in der Dokumentation. Geschützter
Namensraum, Zugangsdaten, Wallet, Datenbank, Audiopfad, Warteschlange,
MPRIS, Streaming-Reporting und Sandbox behalten ihre Implementierung.
Die Paketprüfung baut ein reguläres x86_64-Test-Flatpak. [Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)

## Testergebnisse

- Workspace- und Qobuz-Unit-Tests, GTK-Build, Formatprüfung und Clippy
  für Workspace und GTK bestanden.
- Jeweils 20 GTK-Tests bestanden mit aktivem AT-SPI unter X11/Xvfb
  mit EWMH-Testfenstermanager und unter headless Weston. Die Tests
  wechselten Standard und Kompakt mit Original und Classic. Sie prüften
  Icons, Tooltips, zugängliche Labels, Auswahl und den Tastaturfokus
  auf dem letzten Eintrag bei geringer Höhe. Das Scrollen wurde geprüft,
  wenn der Inhalt den sichtbaren Bereich überstieg.
- Bei rund 200 Breitenvorgaben plus separaten Höhenänderungen und
  geöffnetem Sortier-Popover meldeten beide Backends null Root-Wechsel.
  Die kleinste gemessene Innenbreite lag bei 350 px unter X11 und
  360 px unter Weston. X11 lieferte 330 Heartbeats und 2,02 s
  GTK-Thread-CPU in 8,10 s. Weston lieferte 340 Heartbeats und
  1,90 s GTK-Thread-CPU in 8,55 s. Die CPU-Werte stammen aus lokalen
  Tests mit Software-Rendering und synthetischem Wiedergabefortschritt.
- Der Displaytest prüfte die Rückkehr aus der Suche zu Bibliothek
  und Detailansicht, den Wechsel zum lokalen Filter und die
  Wiederverwendung derselben Suchseite bei Ctrl+K in einem Ergebnisdetail.
  Die Playlist-Fixture bestätigte Filterwirkung und unveränderte
  Zeilenindizes. Neustart- und Ladeprüfungen deckten auch profilunabhängige
  Speicherung und ältere Konfigurationen ab.

Ein früher Displaylauf erkannte das bisherige Entdecken-Symbol im
SDK-Icon-Theme nicht. Es wurde durch ein vorhandenes symbolisches
Raster-Icon ersetzt. Die Höhenprüfung berücksichtigt, dass GTK
je nach Inhaltsminimum einige Breiten- und Höhenwünsche begrenzen kann.

Die Headless-Tests verwenden einen eigenen AT-SPI-Bus und öffnen das
Test-Popover ohne Zeiger-Grab. Sie prüfen keine manuellen Resize-Gesten,
KWin-Fokus-/Eingabeverhalten, Plasma-Skalierungsstufen oder echte
Qobuz-Wiedergabe. Der Nutzer bestätigte anschließend elf bestandene
Praxistests zu 4A.2b unter CachyOS mit KDE Plasma und Wayland.
[Phase 4A.2c.1](PHASE-4A2C1.md)
