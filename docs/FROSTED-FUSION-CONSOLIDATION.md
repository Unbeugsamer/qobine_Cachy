# Frosted Fusion · Konsolidierung nach Referenz 1.2

Diese Überarbeitung gehört zu [Phase 5A](PHASE-5A.md). Grundlage ist
`Qobine-Frosted-1.2.html`. Untersucht wurden Stylesheets, Breakpoints,
dynamisch erzeugte Komponenten sowie das Verhalten bei Navigation,
Scrollen, Eingaben, Dialogen und Now Playing. Chromium wurde für den
lokalen Vergleich verwendet. Die GTK-Anwendung verwendet weiterhin ihre
regulären Aktionen, Datenmodelle, Wiedergabe- und Einstellungswege.

## Gemeinsame Gestaltung

| Bereich | Referenz und native Umsetzung |
| --- | --- |
| Typografie | Die Referenz verwendet Noto Sans und eine klare Folge aus Seitenüberschrift, Abschnitt und Metadaten. GTK übernimmt diese Hierarchie mit `1.72em`, `1.32em` und `0.88em` sowie der aktiven Systemschrift. |
| Raster | Quadratische Albumbilder, runde Künstlerporträts und niedrige Playlistkarten. Die Referenz verwendet 12–24 px Abstand. Discover nutzt 12 px zwischen Karten und 18 px zwischen Kategorien. Albumcover in Discover wachsen mit der Inhaltsbreite von 150 auf 184 bzw. 224 logische Pixel. Die Redaktion erhält eine 236 × 100 px breite Bildfläche. Vollständige Anbieterbilder behalten ihr Seitenverhältnis. |
| Hauptbereiche | Navigationsdock, Kopf und Player teilen einen 14-px-Materialradius. Steuerelemente verwenden 9 px, Bilder 10 px. Standardnavigation wächst mit dem verfügbaren Platz bis 252 logische Pixel. Die explizite Kompaktnavigation und alle Playergrößen bleiben verfügbar. |
| Kopf | Eine 56–60 px hohe Werkzeugzeile bei ausreichender Breite. Discover gruppiert bei Platzmangel Titel und Aktionen oben und Tabs darunter. Die GTK-Widgets bleiben dabei eingehängt. Bibliothekswerkzeuge umbrechen mit ihrer natürlichen Mindestbreite. |
| Glas | Die Referenz nutzt 22 px Blur. Frosted verwendet 22 px für den überlagerten Kopf und die Bühnenqueue sowie 18 px für die schwebende Leiste und das Dock. Der Bibliothekskopf öffnet sich am Listenanfang und erhält beim Scrollen Materialkante, Kontrastschicht und native Unschärfe. GTK-Renderer ohne validierten Backdrop-Pfad verwenden eine stabile, deckende Kopffläche. |
| Interaktion | Die wirksame Akzentfarbe markiert aktive Tabs, Genreauswahl und Wiedergabe. Rahmenlose Pfeile bleiben links an den Discover-Überschriften. Die separate, native Scrollleiste belegt bei Überlauf Platz unter den Karten und wird in Frosted bei Zeiger- oder Tastaturinteraktion sichtbar. |
| Bühne und Einstellungen | Die bestehende adaptive GTK-Bühne, echte Streamanzeige und Queue bleiben maßgeblich. Einstellungen verwenden dieselben nativen Kategorien mit den gemeinsamen Materialwerten. Native Menüs erhalten die Materialkante. Separate Popup-Oberflächen können je nach GTK/GDK-Backend den Hintergrund der Hauptfläche nicht abtasten. Ihre hohe Materialdeckung sorgt in diesem Fall für lesbaren Kontrast. |

Die coverbasierte Komposition, der einstellbare Winkel, die optionale
Rotation von 1–15 Minuten und die bisherige Bewegungssteuerung werden
weiterhin von den bestehenden GTK-Komponenten erzeugt. Die Layout-
und Materialdarstellung lädt keine Cover oder zusätzlichen Daten.
Die lokale Detailtönung läuft entlang eines linearen Verlaufs aus.

Die Funktionsschicht bleibt unabhängig vom gewählten Profil. Der
GTK-Kopf verwaltet Tabs, Aktionen und Scrollzustand. Seine Layoutvariante
berechnet die Allokation aus den Widgets und kann ohne Neuanlage von
Steuerelementen umbrechen. `frosted-tokens.css` definiert die Palette und
Materialrollen. `frosted.css` ordnet diese Werte semantischen
Widgetklassen zu. Andere Profile können dieselben funktionalen Widgets
mit eigenen Layouts und Materialwerten verwenden. Der Designvertrag v1
und die vorhandenen Erweiterungspunkte tragen die spätere Entwicklung
von Manga, Community-Designs und dem separaten Layout-Editor.
[Rollen und Designvertrag](DESIGN-INTERFACE.md)

## Lokaler Albumfilter

**All**, **Albums**, **Artists** und **Tracks** filtern die sichtbare
Album-Bibliothek. Titel- und Künstlerabgleich verwenden Unicode-
Normalisierung und Case Folding. Track-Treffer erscheinen als Quellenhinweis
auf der Albumkarte. In der Albumansicht sind passende Zeilen separat
markiert. Der erste Treffer wird nach der GTK-Allokation sichtbar gemacht.
Die Rücknavigation erhält den ausgewählten Suchbereich und die vorhandene
Bibliotheksansicht.

Die Tracksuche verwendet Titel bereits geladener Favoriten und die über
normale Detailaufrufe bzw. den bestehenden My-Music-Index geladenen
Albumtitel. Der gewichtete Albumcache bleibt auf 16 MiB und maximal etwa
1.000 Einträge begrenzt. Cache-Schlüssel enthalten die Konto-ID und die
Album-ID. Die Suche liest den Cache ohne Netzwerkabruf oder TTL-Verlängerung.
Fehlende vollständige Albummetadaten werden als teilweise Suchabdeckung
angezeigt. Der Filter speichert weder Titel noch Suchbegriffe auf der Platte.
Ein verzögerter, serialisierter Worker verarbeitet Eingaben außerhalb des
GTK-Hauptthreads. Abgebrochene Suchläufe oder spätere Kontowechsel liefern
keine veralteten Treffer an GTK.

## Abnahme

Der Vergleich verwendet synthetische Daten in der GTK-Testlaufzeit und
die mitgelieferte HTML-Referenz im isolierten Browser. Die wichtigsten
Bildnachweise betreffen die drei Discover-Ansichten, Bibliothek, Albumfilter,
Detailansichten, Einstellungen und Now Playing. Hardwarebeschleunigung
unter KDE Plasma/KWin, fraktionale Compositor-Skalierung und Langzeitlast
auf dem Referenzsystem gehören zur praktischen Nutzerabnahme.
