# Phase 4A.3 · Playlist Shuffle Play und Wiedergabeverbesserungen

## Wiedergabe

- **Shuffle Play** lädt den vollständigen Inhalt über Qobuz-Seiten.
  Der Player prüft Playlist-ID, Offset, Gesamtzahl und vorhandene
  Playlist-Eintragskennungen. Doppelte Titel bleiben als eigene Einträge
  erhalten. Es gelten maximal 10.000 Einträge, 100 Abrufe und 30 Sekunden
  für den paginierten Abruf. Geprüfte vollständige Antworten können
  später auch für „Meine Musik“ verwendet werden.
- Bis zur bestätigten vollständigen Antwort wird die alte Queue nicht
  ersetzt. Fehlerhafte, leere oder ausschließlich nicht streambare
  Playlists liefern eine Meldung. Neue Wiedergabe- oder Queue-Befehle,
  Pause, Stopp, Gerätewechsel und Abmeldung beenden den noch laufenden
  Abruf. In der Detailansicht ist die Anzahl der angezeigten Einträge
  angegeben, wenn dort nur die erste Seite vorliegt. Die normale
  Queue-Ansicht erzeugt die GTK-Zeilen erst beim Anzeigen.
  Now Playing behält seine virtualisierte Queue-Liste.
- Shuffle auf der laufenden Queue mischt die Einträge nach dem aktuellen
  Titel. Beim Ausschalten kehrt die Queue zur vorherigen Reihenfolge
  zurück, der aktuelle Eintrag bleibt erhalten. Anhängen bleibt in der
  Grundreihenfolge ein Anhängen. „Als Nächstes spielen“ wird hinter dem
  gewählten Vorgänger verankert. Manuelles Umsortieren bei aktivem Shuffle
  ändert die aktuelle Abspielreihenfolge. Beim Start einer neuen Queue
  mit aktivem Shuffle kommt ein ausdrücklich gewählter Titel zuerst.
- Repeat One betrifft den automatischen Titelwechsel. Manuelle Auswahl
  sowie Vor und Zurück bleiben möglich. Repeat All läuft am Ende zur
  ersten Position und bei manuellem Zurück am Anfang zur letzten.
  „Zurück“ nach der ersten Sekunde startet zunächst den aktuellen Titel.
  Shuffle und Repeat unterdrücken in ihrem Durchlauf AutoPlay-Vorschläge.
  Repeat All behält die sichtbare Shuffle-Reihenfolge bei.
- GTK und MPRIS zeigen den bestätigten Zustand derselben Queue. Moduswechsel
  starten den aktuellen Titel nicht neu. Der Player verwirft beim Wechsel
  nur vorbereitete Folge-Audioausgabe. Ein bereits
  begonnener Übergang wird vor der Änderung abgeschlossen. Die Speicherung
  verwendet die bestehende transaktionale SQLite-Warteschlange. Vorhandene
  JSON-Daten ohne die neuen Felder öffnen mit Shuffle und Repeat aus.
  Die Abmeldung leert die Queue einschließlich der Modi.

Die Änderungen liegen in Qobuz-Client, Tracklist, Player, MPRIS und GTK.
Die vorhandene Audioausgabe und Streaming-Berichterstattung werden
weiterverwendet. Qobuz-Connect-Queues verwenden ihre vorgegebene
Reihenfolge. Die neuen Modusbefehle und privaten Reihenfolgedaten werden
über Disconnect v2 nicht übertragen. Ein anderes Gerät erhält die sichtbare
Queue-Reihenfolge. Auf einem aktiven lokalen Disconnect-Gerät können die
Modi lokal verwendet werden.

## Abnahme und CI

Die funktionale Abnahme von 4A.2c.2 auf CachyOS mit KDE Plasma und Wayland
sowie die verbleibenden Gestaltungspunkte sind im
[vorigen Phasenbericht](PHASE-4A2C2.md#praktische-abnahme) dokumentiert.

Im CI-Lauf 46496357536 waren sieben Jobs erfolgreich. Beide macOS-Jobs
wurden ohne sichtbare ausgeführte Build- oder Testschritte abgebrochen.
Ein Programmfehler ist daraus nicht ableitbar. GitHub meldete einen
Kapazitätshinweis für macOS-ARM-Runner. Der konkrete Auslöser des
Abbruchs ist aus dem öffentlichen Lauf nicht belegbar. Die reguläre
CI-Matrix umfasst gemäß Projektziel Linux x86_64 und aarch64 sowie
beide Flatpak-Architekturen. [GitHub Actions 46496357536](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/46496357536)

## Praktische Abnahme

4A.3 wurde auf CachyOS mit KDE Plasma und Wayland mit 15 von 15
bestandenen Prüfpunkten funktional abgenommen. Die Vollständigkeit
der geprüften Playlist wurde bestätigt. Globales Shuffle mischt bei
laufendem Titel weiterhin die nachfolgenden Einträge. Ein vollständiges
Reshuffle und Anpassungen an Metadaten, Zeitleiste und Lautstärke sind
für 4A.5 vorgemerkt. [Roadmap](../ROADMAP.md)

## Prüfung

Die Qobuz-Fixtures prüfen 627 Einträge über vier Seiten, doppelte
Titel, Leerdaten, einzelne Einträge, widersprüchliche Seiten,
Netzwerkfehler und das Abbrechen eines offenen Abrufs. Tracklist-Tests
prüfen einen vollständigen Shuffle-Durchlauf, Modi, Queue-Änderungen
und den JSON-Rundlauf. Der MPRIS-Test nutzt denselben Tracklist-Zustand
und prüft Befehle, Grenzen und den Reset. Der geschützte SQLite-Test
öffnet die gespeicherte Queue samt Modi erneut und prüft ihre Löschung
bei der Abmeldung.

Linux-Workspace-Tests, 10 Qobuz-Unit-Tests, reguläres Clippy für GTK
und den Linux-Workspace, Formatprüfung und Workflow-Lint bestanden.
Je 20 GTK-Tests unter X11/Xvfb und headless Weston mit aktivem AT-SPI
bestanden. Das Wiedergabemenü blieb über den Ansichtswechsel konsistent.
Beim Fenster-Resize wurden null Root-Wechsel an den beobachteten
Player- und Navigationswidgets erfasst.

Zum Zeitpunkt der automatisierten Prüfung standen die Praxistests mit
echtem Konto, Audioausgabe, großer sichtbarer Queue und Gerätewechsel
noch aus. Die spätere funktionale Abnahme ist oben festgehalten. Für
Connect- und Disconnect-Gerätewechsel wurden keine separaten
Prüfergebnisse übermittelt. Für das aktuelle
Testpaket siehe [Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks).
