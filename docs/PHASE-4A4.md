# Phase 4A.4 · Search My Music

4A.3 wurde auf CachyOS mit KDE Plasma und Wayland mit 15 von 15
Prüfpunkten abgenommen. Die geprüfte Playlist war vollständig. Globales
Shuffle mischt weiterhin nur die Einträge nach dem aktuellen Titel.
Ergänzende Player-Anforderungen stehen in der Roadmap unter 4A.5.
[Praktische Abnahme](PHASE-4A3.md#praktische-abnahme) · [Roadmap](../ROADMAP.md)

## Bedienung

**Search Qobuz** (Ctrl+K) durchsucht den Katalog. **Search My Music**
(Ctrl+Shift+F) durchsucht die persönliche Sammlung. **Filter current view**
(Ctrl+F) filtert die aktuelle Bibliotheksansicht oder Playlist. My Music
ist in den Kopfzeilen und beim Wechsel der Suchbereiche sichtbar.
Original und Classic verwenden dieselben Widgets und Aktionen.

All, Tracks, Albums, Artists und Playlists verwenden vorhandene
Ergebnisdarstellungen. Pro Ansicht und Kategorie werden bis zu 24
Ergebnisse gleichzeitig aufgebaut. Die Suchbegriffe werden Unicode-
normalisiert und unabhängig von Groß-/Kleinschreibung als gemeinsame
Bedingungen behandelt. Titel werden per Qobuz-ID zusammengeführt. Ein
Titel kann allein über ein bestätigtes Album oder eine gespeicherte
Playlist zur Sammlung gehören. Die Diskografie eines favorisierten
Künstlers erweitert die Sammlung nicht. Die Titelzeile zeigt Favoriten
und bietet Links zu Album, Interpret und zugehörigen Playlists. Die
vorhandenen Play-, Queue- und Play-next-Aktionen gehen an den bestehenden
Player. Nicht streambare Titel bleiben als Resultate sichtbar.

## Aktualisierung und Datenschutz

Favoriten und Playlist-Mitgliedschaft werden getrennt von den begrenzten
Browse-Caches paginiert. Offset, Gesamtzahl und IDs werden geprüft.
Der vollständige Playlistabruf aus 4A.3 liefert die Titel. Albumtitel
werden eingebunden, wenn der Albumabruf Offset, Gesamtzahl und Anzahl
bestätigt. Eine fehlende Quelle, widersprüchliche Seite oder ein
erreichtes Limit wird als unvollständig angezeigt. Vorherige Ergebnisse
bleiben beim Aktualisieren verfügbar. Bei einem Fehler weist die App
auf ältere Daten hin. Ein leeres Ergebnis bei lückenhafter Abdeckung
gilt nur für die verfügbaren Daten.

Abrufgrenzen sind 50 Mitgliedschaftsseiten je Endpunkt, 200 angeforderte
Einträge pro Seite, bis zu vier gleichzeitige Detailabrufe und maximal
500 neu angeforderte Detailquellen sowie 40.000 gespeicherte
Titelzuordnungen. Nach 25 Sekunden wird ein noch laufender
Mitgliedschaftsabruf abgebrochen, nach 60 Sekunden endet die
Detailphase. Die separaten Limits des Playlistabrufs gelten weiterhin.

Die Suche lädt beim Öffnen, bei **Refresh library** oder beim erneuten
Öffnen nach fünf Minuten. Favoritenänderungen prüfen die Mitgliedschaft
erneut und verwenden bestätigte Inhaltsdaten weiter. Titeländerungen
in einer Playlist laden gezielt deren Inhalt und erneuern die betroffenen
Titelprojektionen. Reine Umsortierung ändert die Suchzuordnung nicht.
Tastatureingaben fragen den Index ab. Abruf und Suchberechnung laufen
außerhalb des GTK-Hauptthreads.

Index, Fundstellen und Suchbegriffe bleiben im Arbeitsspeicher. Ein
Sitzungswechsel bricht Abrufe ab und verwirft den Suchzustand. Normale
Diagnosen enthalten weder Bibliotheksinhalte noch Suchbegriffe. Die
Suche benötigt keine eigene Datenbank, Telemetrie oder Sandbox-Freigabe.

## Prüfung und Grenzen

Synthetische Prüfungen decken 627 Titel über mehrere Antwortseiten,
leere und widersprüchliche Antworten, Unicode, Duplikate, Album- und
Playlistzuordnungen, Ergebnisgrenzen, Abbruch, Kontowechsel sowie den
Wechsel zwischen den drei Suchbereichen ab. Linux-Workspace-Tests, 12 Qobuz-Unit-Tests, Formatprüfung und
reguläres Clippy für GTK und den Workspace bestanden. Je 24 GTK-Tests
unter X11 und headless Weston mit aktivem AT-SPI bestanden. Beim
Fenster-Resize wurden null Root-Wechsel an den beobachteten Widgets
gemessen. Der Test der Suchnavigation sendete keinen Playerbefehl.

Mit 35.000 synthetischen Titeln benötigte der Aufbau rund 154 ms,
drei Sucheingaben zusammen rund 4,8 ms. Der isolierte Testprozess
erreichte rund 92 MiB Spitzen-RSS gegenüber 55 MiB mit leerer
Bibliothek. Die normalisierte Suchtext-Kapazität lag bei 1,36 MiB.
Diese Werte umfassen weder den Qobuz-Abruf noch GTK-Rendering und
sind keine Messung auf dem Zielgerät.

Die praktische Prüfung
mit einem echten Qobuz-Konto, externen Änderungen und langsamer
Verbindung unter KDE Plasma bleibt offen. Gleichzeitige Serveränderungen
können erkannt werden, sofern sie Gesamtzahlen, Seitenpositionen oder
beobachtete Identitäten ändern. Qobuz stellt für diese Abrufe keinen
geprüften gemeinsamen Snapshot bereit. [Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)


## Rückmeldung vom Plasma-Praxistest

Die Bibliothekssuche funktionierte beim praktischen Ausprobieren unter
CachyOS mit KDE Plasma und Wayland grundsätzlich. Für die vollständige
Einzeltestmatrix liegt keine Bestätigung vor. Die geänderte Bedienung
und die nächste Abnahme stehen in [Phase 4A.5](PHASE-4A5.md).
