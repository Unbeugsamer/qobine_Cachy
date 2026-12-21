# Frosted Fusion 1

Fusion 1 setzt Variante B des [Architektur-Audits](DESIGN-ARCHITECTURE-AUDIT.md)
aus `5981027` um. Die Profil-ID bleibt `frosted-fusion`. Classic
bleibt Standard, Original und Frosted bleiben separat wählbar. Als
visuelle Grundlage dient das vom Projektinhaber bereitgestellte
`Qobine-Frosted-1.2.html`. Die erste, inzwischen historische
Profilrevision ist im [vorigen Entwicklungsbericht](FROSTED-FUSION.md)
dokumentiert.

## Native Komposition

| Bereich | Aufbau und gemeinsame Grundlagen |
| --- | --- |
| Fenster und Suche | Die Fusion-Kommandozeile verwendet einen nativen `GtkWindowHandle` mit eigener Anordnung. Marke und Rücknavigation, Suche sowie Konto, Einstellungen und GTK-Fenstersteuerung haben getrennte Plätze. Ein kontrollierter Profilwechsel übernimmt die bereits vorhandenen Suchfelder. Suchanfragen, Routen und Tastaturaktionen bleiben an dieselben Modelle gebunden. |
| Dock | Das stabile SplitView hält dieselben Seiten. Ein eigener Dock-Container übernimmt bei der Profilwahl die vorhandene Navigationsliste samt Auswahl und Scrollzustand. Die adaptive Breite und der getönte Umriss des aktiven Eintrags gehören zur Fusion-Darstellung. |
| Discover | Abschnittstitel, Tabs und Kontextfilter bilden zwei Ebenen. Die Fusion-Werkzeugzeile übernimmt den vorhandenen Switcher und die kontextbezogenen Aktionen. Das bestehende Seitenmodell hält Genre, Playlistfilter und Scrollposition. Horizontalreihen verwenden die vorhandenen Anpassungen, Navigationspfeile und Bildtexturen. |
| Player | Ein eigener nativer `GtkCenterBox`-Aufbau hält Titel und Cover, Transport sowie Ausgabeaktionen in einer gemeinsamen oberen Spur. Eine separate untere Spur verwendet die gesamte verfügbare Breite zum Suchen im Titel. Compact reduziert Cover und Bedienelementabstände. Die Spielerinstanz, Aktionen und Metadaten bleiben beim Wechsel dieselben. |
| Materialien | Gemeinsame Material- und Bewegungsfähigkeiten sind als `glass-family` verfügbar. Fusion verwendet eigene Kompositions- und Materialregeln in `fusion.css`. Alle vorhandenen Scroll- und Renderpfade, geschützte Einstellungen, Coverfarben, Drehung und reduzierte Bewegung bleiben nutzbar. |

Ein Profilwechsel kann vorhandene Controls zwischen Kompositionen
umhängen. Größenwechsel verändern die Allokation in der aktiven
Komposition. Die Fenster-Kommandozeile überlagert bei aktivem Glas
den Inhalt. Scrollflächen reservieren ihre tatsächlich gemessene Höhe.
Cairo und andere Renderer folgen der bestehenden Fähigkeitserkennung.
Die Bibliotheks- und Detailseiten, Einstellungen und Now Playing
verwenden weiter ihre bestehenden Presenter.

## Referenz und Abweichungen

Die Originaldatei wurde offline in Chromium mit den zugehörigen
Breakpoints und eingebetteten Bildern gerendert. Das HTML setzt auf eine
horizontale Marke-Suche-Aktionsleiste, ein kurzes Dock, sechs Album- und
vier Bannerplätze auf großen Fenstern, quadratische Cover und ein
Bannerformat von 2,55:1. Auf kleinen Fenstern rücken die Tabs in eine
eigene Zeile. Die native Referenzseite behält die zweite Ebene auch bei
großen Fenstern bei, damit Kontextfilter und Tabs zusammengehören.
Pfeile sitzen am Ende der jeweiligen Zeile beim optionalen Filter.
Sie verwenden dieselbe horizontale Scrollposition wie Mausrad und Rail.

Die durchgehende Player-Zeitleiste gibt bei wechselnden Metadaten
einen festen, großzügigen Bereich zum Suchen im Titel. Auf sehr
breiten Ausgaben begrenzt Fusion die maximale Breite von Player
und redaktionellem Inhalt. Ein gemeinsamer maximal 2720 Pixel breiter
Arbeitsbereich hält Dock und erste Kartenspalte auch bei 4K beieinander. GTK bewahrt native Fenstersteuerung,
Fokusführung und die bestehenden Zugänge zu Wiedergabeaktionen.
Der Browser-Prototyp verwendet eigene Gestaltungsmöglichkeiten,
etwa Sättigung des Backdrops. Die GTK-Glasfläche verwendet GSK-Blur
mit einer kontrollierten Kontrastschicht.

## Weitere Freigaben

Fusion 2 kann Now Playing und die weiteren Präsentationen anhand
derselben funktionalen Modelle weiterentwickeln. Für Manga kann
ein eigener Presenter die Wiederverwendung von Routen, Aktionen und
geschützten Einstellungen gezielt prüfen. Ein späterer Layout-Editor
braucht dokumentierte Slots, Wertebereiche und zulässige Kombinationen.
Community-Designs brauchen die freigegebene deklarative Schnittstelle
aus Phase 7. Der aktuelle Designvertrag bleibt kompatibel.
