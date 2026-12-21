# Frosted Fusion · Eigenständiges Profil

**Preferences → Appearance → Design profile** führt Classic, Original,
Frosted und Frosted Fusion. Classic ist die Standardauswahl. Der
bisherige Stand aus `d7e334e` bleibt unter `frosted` auswählbar.
Frosted Fusion hat die ID `frosted-fusion`. Ein vorhandenes
`appearance.ini` braucht keine Migration. Der Profilwechsel bewahrt die
gespeicherten Farb-, Größen-, Glas- und Wiedergabeeinstellungen.

Die Originaldatei `Qobine-Frosted-1.2.html` bestimmt die visuelle
Zielrichtung für Fusion. Frühere Frosted-Abnahmen gelten für dessen
eigenes Profil. Die gemeinsame GTK-Logik, Datenmodelle, Wiedergabe,
Sicherheitsanforderungen und Performanceziele gelten weiterhin für
beide Profile. Die frühere Konsolidierung beschreibt ihre Ausgangsbasis.
[Historischer Konsolidierungsbericht](FROSTED-FUSION-CONSOLIDATION.md)

## Umsetzung

- `DesignProfile` registriert Profil-ID, CSS-Selektor und gemeinsame
  Materialfamilie getrennt von den typisierten Layoutvarianten.
  `fusion.css` enthält die zusätzlichen Material-, Abstands- und
  Typorollen. Das Profil lädt die vorhandenen GTK-Aktionen und Modelle
  für Discover, Bibliothek, Suche, Filter, Sortierung und Wiedergabe.
- `WideEditorial` nutzt den globalen GTK-Kopf mit breiterem Suchfeld,
  Kontoschaltfläche, Rücknavigation und nativer Fenstersteuerung.
  Discover ordnet Titel, Tabs und Kontextfilter in einer Zeile an und
  bricht sie bei Platzmangel um. Im `AdaptiveDock` werden bei kleinen
  Fenstern die Symbole mit ihren zugänglichen Namen angezeigt.
  Die gespeicherte Wahl für das Dock bleibt erhalten.
- `FillViewport` bestimmt anhand des sichtbaren Bereichs und der
  Referenzbreiten von 160 und 240 Pixeln die Zahl der Spalten. Das
  automatische Layout verteilt bis zu sechs Albumcover und vier
  Playlistbanner über die vollständige Breite. Die Restpixel bleiben
  am Ende der Reihe frei. Albumcover bleiben quadratisch, Banner
  haben eine Bildfläche mit ungefähr 2,55:1 und Künstlerporträts
  verwenden 76 Prozent der Spaltenbreite. Individuelle Albumgrößen
  bleiben auswählbar. Normal verwendet 16 Pixel Abstand.
- Reihenberechnung und Dockmodus reagieren auf Größen- und
  Profiländerungen. Die Breitenänderung wird nach der GTK-Allokation
  zusammengefasst. Scrollen und Wiedergabefortschritt erzeugen keine
  zusätzlichen Berechnungen der Kartengeometrie. Bilder verwenden
  weiterhin die vorhandenen Texturen und den begrenzten Bildcache.
- Fusion verwendet die coverbasierten, linearen Hintergründe, die
  Rotationslogik und das gemeinsame Glasmaterial. Über Scrollinhalten
  nutzt das Material GSK-Unschärfe. Hinter dem seitlichen Dock liegt
  ein bereits glatter Farbverlauf. Renderer ohne Backdrop-Funktion
  verwenden die deckende Ersatzdarstellung. Bei inaktiven Fenstern,
  reduzierter Bewegung und deaktivierter Rotation gelten die
  bestehenden Regeln.
- Manga und Community-Designs sind künftige Nutzer der gemeinsamen
  Rollen, typisierten Layoutvarianten und Komponenten. Der getrennte
  Layout-Editor kann diese Parameter später sicher vorschauen.
  [Designvertrag](DESIGN-INTERFACE.md)

## Abgleich mit der Referenz

Der Prototyp wurde einschließlich eingebetteter Bilder, CSS, JS,
Layoutlogik, Breakpoints und Bedienzuständen gelesen und lokal in
Chromium gerendert. Die native Oberfläche nutzt Systemschrift,
Daten aus der Anwendung, native Fenstersteuerung und die vorhandenen
Aktionen. Die Testaufnahme verwendet synthetische Cover. Banner
erhalten das Seitenverhältnis des Anbieterbildes. GTK hält
Zeitleiste, Lautstärke, Streamdetails und Queue auch bei knappen
Abmessungen erreichbar. Deshalb kann der Player am Bedienminimum
mehr Platz einnehmen. Bibliotheksraster und Einstellungen verwenden
die nativen virtualisierten und zugänglichen GTK-Komponenten.

| Logische Größe | HTML Alben / Banner | Fusion Alben / Banner | Coverbreite HTML / GTK | Bannerbreite HTML / GTK |
| --- | ---: | ---: | ---: | ---: |
| 640 × 500 | 3 / 2 | 3 / 2 | 169 / 165 | 262 / 256 |
| 1280 × 720 | 6 / 4 | 6 / 4 | 154 / 160 | 239 / 248 |
| 1536 × 864 | 6 / 4 | 6 / 4 | 190 / 196 | 293 / 302 |
| 1920 × 1080 | 6 / 4 | 6 / 4 | 249 / 254 | 382 / 390 |
| 2560 × 1440 | 6 / 4 | 6 / 4 | 356 / 361 | 542 / 550 |

Die GTK-Werte sind logische Pixel im headless Wayland-Test.
Die verfügbare Breite hängt vom nativen Dock, den Rahmen und dem
Scrollbereich ab. Interne Vergleiche überprüften tatsächlich sichtbare
Karten und führten zur Korrektur der Banner-Innenabstände, des
Kompaktdocks und der Größe des Suchkopfs.

## Praktische Abnahme

Unter KDE Plasma/KWin empfiehlt sich der direkte Profilwechsel in
derselben Discover-Ansicht. Prüfpunkte sind die Kartenbreiten in
Qobuz Selection, Scrollen unter dem Kopf, der Zugriff auf Konto und
Fenstersteuerung, der Profilwechsel während der Wiedergabe und das
Bedienminimum. Hardware-GPU, fraktionale KWin-Skalierung und
Langzeitlast gehören zur praktischen Nutzerabnahme.
