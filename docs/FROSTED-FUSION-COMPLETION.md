# Frosted Fusion · ganzheitliche Fertigstellung

Der praktisch erprobte Ausgangsstand ist Fusion 1.1. Die Aufnahme vom
1. Januar dokumentiert vorwiegend das Kompaktdock und den Kompaktplayer.
Sie zeigt auf der Wiedergabebühne bei etwa 02:40 bis 03:05 eine
bogenförmig auslaufende helle Fläche hinter dem Cover. Der bereitgestellte
HTML-Prototyp `Qobine-Frosted-1.2.html` ist die visuelle Referenz. Die
native GTK-Anwendung bestimmt Funktionsumfang und Bedienung.

## Gemeinsame Gestaltung

| Bereich | Umsetzung |
| --- | --- |
| Fenster und Discover | Zentrierte globale Suche, kompaktes Dock und einzeiliger Kopf bleiben die Grundlage. Die Reihenpfeile haben größere Eingabeflächen und kontrastreichere Symbole. Editorial-Banner werden proportional zum Anfang der Karte ausgerichtet. Persönliche und redaktionelle Reihen verwenden dieselben Karten-, Kopf- und Glaswerte. |
| Player | Die drei Gruppen bleiben erhalten. Standard zeigt auch bei geringer Fensterbreite den Lautstärkeregler. Compact hält ihn hinter dem Lautsprechersymbol erreichbar. |
| Bibliothek und Suche | Das Material der angehefteten Köpfe, Suchfelder, Filter, Aktionen, Listen und Wiedergabemarkierungen verwendet gemeinsame Werte. Die Suchbereiche und Ergebniskategorien bleiben in Fusion beim Scrollen sichtbar. Die globale Suche und die lokalen Filter behalten ihre getrennten Modelle. |
| Details | Album, Künstler und Playlist verwenden den gemeinsamen nativen Detailkopf mit freier Textfläche neben dem Cover, einheitlichen Aktionen und ruhigen Listen. Die vorhandenen Daten und Aktionen bleiben an ihre Presenter gebunden. |
| Bühne und Queue | Die Bühne übernimmt die Material- und Akzentwerte des Players. Die Breite des Footers und die Lautstärkeleiste sind für die Bühne abgestimmt. Das Queue-Panel verwendet denselben Akzent für den laufenden Titel wie die reguläre Liste. Die vorhandenen Modelle, Fokus- und Ausblendregeln bleiben aktiv. |
| Einstellungen und Menüs | Die vollständigen nativen Einstellungen, Popover und Dialoge verwenden die Fusion-Leseflächen und Kontrastwerte. Systemdialoge behalten ihren eigenen Darstellungsweg. |

Die Stylingrollen in `fusion-surfaces.css` ergänzen die internen Tokens
und die vorhandenen GTK-Kompositionen. Profilwechsel übernehmen vorhandene
Controls und Zustände. Größenänderungen allokieren dieselben Hierarchien.
Die Profil-ID `frosted-fusion` bleibt gültig. Revision 4 verwendet
die kompatible Designschnittstelle. Classic bleibt Standard. Manga,
externe Designpakete und der separate Layout-Editor bleiben eigene Vorhaben.

## Hintergrund von Now Playing

Fusion 1.1 kombiniert zwei weiche Alpha-Verläufe in horizontaler und
vertikaler Richtung. Ihr Produkt wird in der Mitte am stärksten und
fällt zu allen vier Rändern ab. Ein helles, weichgezeichnetes Motiv kann
dadurch trotz des rechteckigen Renderziels eine geschlossene helle Kontur
bilden. Die Kombination mit der vollflächigen Farbgrundlage verstärkt
diesen Eindruck. Die Stichprobe hängt auch vom Motiv und der
Videokompression ab.

In Fusion wechselt dieselbe 768 × 432 große Coverableitung zu einer
gerichteten, über die Bildhöhe offenen Alpha-Überblendung. Das Motiv
behält sein Seitenverhältnis. Ein Sample-Rand außerhalb des Bildausschnitts
verhindert sichtbare Unschärferänder der Quelle. Die vorhandene geditherte
Grundfläche liegt darunter. Wenn sie rotiert, bleibt die Covertextur
unverändert. Die Überblendung benötigt weder einen weiteren Tick-Callback
noch eine zweite hochauflösende Covertextur. Die Ableitung wird beim
Verlassen der Bühne freigegeben. Die Frosted-Referenz behält ihre
bisherige Maske.

## Visueller Abgleich

Die Vergleichsserie verwendet synthetische Cover und Titel. Im Browser
bleiben die Layoutregeln des Originalprototyps erhalten. Die Aufnahmen
zeigen Qobuz Selection bei gleichen Fenstermaßen neben Frosted und der
vorigen Fusion-Revision. Die Bühne, Titellisten, Details und Einstellungen
wurden zusätzlich als zusammenhängende GTK-Oberfläche betrachtet.

- Discover behält die in Fusion 1.1 bestätigte Geometrie. Die Kopfzeile,
  die Reihenpfeile und die mittlere Playerachse bleiben auch bei kleinen
  Fenstern sichtbar. Schmalere Editorial-Motive enden früher auf der Karte
  und behalten dabei die gemeinsame Startkante mit ihrer Beschriftung.
- Favoriten und die große Queue verwenden ruhige Reihen mit weniger
  Trennlinien. Die Suche behält ihre Bedienfelder beim Scrollen. Die
  Einstellungen behalten die nativen Kategorien und Funktionen des
  Programms. Der Browserprototyp enthält vereinfachte Beispieloptionen.
- Die Bühne nutzt einen zentrierten Cover- und Textbereich. Das Motiv
  läuft seitlich in die Grundfläche über. Der Hintergrund bleibt im
  Queue- und Coverbereich erkennbar. Bei Glass Off entfallen der
  dekorative Coverhintergrund und die Farbgrundfläche. Das scharfe
  Vordergrundcover bleibt mit den Metadaten und der Steuerung sichtbar.

## Ressourcen und praktische Abnahme

Die Bildableitung bleibt 768 × 432 groß und verwendet vorhandene
Covertexturen. Titelposition, Queue-Marker und Formularzustand bleiben
in den vorhandenen Modellen. Die Scrollmessung mit je einem Vulkan-
Softwarelauf liefert wegen Shader-Caches, unterschiedlicher
Bildschirminhalte und in einem Prozess gehaltener Renderer-Ressourcen
eine Stichprobe. Die Hardwaremessung bleibt Teil der KDE-Praxisabnahme.

Bei der praktischen Abnahme den bekannten hellen Hintergrund in
Now Playing mit und ohne Rotation prüfen. Queue öffnen, anheften,
einen Titel weiter unten auswählen und den Scrollanker beobachten.
Standard und Compact bei 640 × 500 sowie in einem großen Fenster
vergleichen. Fraktionale Skalierung, Hardware-GPU-Zeit und das
ursprüngliche Arknights-Motiv unter KWin bleiben Praxistests.
