# Frosted Fusion 1.1

Die KDE-Aufnahme vom 30. Dezember zeigt die Ausgangslage mit
zweizeiligem Discover-Kopf in Fusion 1 und einer Zeitleiste über fast
die gesamte Playerbreite. Kopf, Dock und Player wirken in den
Profilwechseln visuell eng verwandt. Maßgebliche Referenz für Fusion
1.1 ist der bereitgestellte HTML-Prototyp `Qobine-Frosted-1.2.html`.
Die Aufnahme dient zur Einordnung der Praxisbefunde.

## Umsetzung

| Bereich | Fusion 1.1 |
| --- | --- |
| Fensterkopf | Native Fenstersteuerung im vorhandenen `GtkWindowHandle`, breitere rechteckig gefasste Suche in der Mitte, vergrößerte Wortmarke links und voneinander abgesetzte Aktionsgruppen rechts. |
| Discover | Die bestehende GTK-Höhenmessung setzt Discover, Tabs und Kontextfilter in eine Zeile. Bei Platzmangel rücken die Tabs darunter. Der Kopf bleibt beim Scrollen angeheftet und nimmt seine Materialfarbe aus einer eigenen, stationären Glasfläche. |
| Dock | Die Navigation nutzt ihren bestehenden, scrollbaren GTK-Host. Gruppen, einheitliche Symbole, Lichtkante und die Einfärbung der ausgewählten Route orientieren sich an der Referenz. Die vorhandene kompakte Darstellung bleibt verfügbar. |
| Qobuz Selection | Die Pfeile sitzen zwischen Kategorieüberschrift und flexiblem Abstand. Filter bleiben rechts. Die Pfeile verwenden dieselben GTK-Anpassungen wie Mausrad, Touchpad und Scrollleiste. Das Raster trägt weiterhin bis zu sechs quadratische Cover beziehungsweise vier breite Banner. |
| Player | Ein nativer GTK-Layout-Manager verteilt Cover und Metadaten, Zeit und Transport sowie Qualität und Ausgabeaktionen auf drei Spalten. Die mittlere Spalte erhält etwa 39 Prozent der verfügbaren Breite. Die Zeitleiste gehört zu dieser Spalte. Die bestehende Lautstärkeleiste wächst auf Desktopbreite weiter bis zu ihrer bisherigen Grenze. |
| Kompaktplayer | Dieselben drei Gruppen bleiben nutzbar. Kleinere Cover und kürzere vertikale Abstände sparen Höhe. Der Lautstärkeknopf öffnet das vorhandene Popover. Der Standardplayer verwendet diesen Zugang ebenfalls am schmalen Fensterende. |

Die Profil-ID `frosted-fusion` bleibt gültig. Revision 3 ergänzt die
Darstellung im vorhandenen Profilvertrag. Layout und CSS binden dieselben
Widgets und Aktionen. Fenstergrößenänderungen verwenden GTK-Allokationen
und die bestehende Fenstergrößenbeobachtung. Die Karten behalten ihre
Bild- und Datenmodelle. Profil- und Bühnenwechsel verwenden die bestehenden
Lifecycle- und Fokusregeln. Classic bleibt Standard. Die Bühnen- und
Bibliothekspräsentationen stehen weiter in ihren vorhandenen Varianten zur
Verfügung.

## Prototyp und native Grenzen

Der Referenzvergleich verwendet synthetische Cover, möglichst gleiche
Farben und den gleichen Wiedergabezustand. Die Oberflächen übernehmen
das dreispaltige Raster mit zentraler Transportachse, den einzeiligen
Discover-Kopf und die kompakte Fußleiste. GTK deckt die zusätzlichen
Fenster-, Wiedergabe- und Fokusfunktionen der Anwendung ab. In schmalen
Allokationen beanspruchen native Mindestgrößen der Tasten mehr Platz
als die HTML-Icons. Der Qualitätstitel darf dort ellipsieren und bleibt
im Popover vollständig verfügbar.

Die Glaseffekte verwenden die vorhandene native Renderer-Abfrage und
ihre Farbwerte für Intensität und Kontrast. Kopf und Player zeigen
beim Scrollen die Farben und verschwommenen Formen der Inhaltsfläche.
Das Dock liegt auf dem bereits glatten Verlauf der reservierten
Navigationsspalte. Seine Glastönung nutzt diesen Verlauf direkt.
Renderer ohne geeigneten Backdrop-Pfad verwenden die normale getönte
Materialfläche. Winkel, Coverpalette und optionale Rotation stammen
aus der vorhandenen Hintergrundkomposition.
