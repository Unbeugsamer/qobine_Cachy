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

- Gegenüber Frosted machen sich in Fusion vor allem der kompakte
  Discover-Kopf, die horizontal gegliederten Aktionsgruppen und der
  dreigeteilte Player bemerkbar. Die gemeinsamen Materialwerte verbinden
  Reihen, Listen und Detailköpfe bei identischer Akzentfarbe.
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

Die Maße fallen im Browser und in GTK an manchen Stellen unterschiedlich
aus. Libadwaita richtet Fensteraktionen, Fokusrahmen und Eingabefelder
nach GTK-Schriftmetriken aus. Bei knapper Breite kann der Seitenkopf
lokale Werkzeuge auf eine zweite Zeile setzen. Die nativen Einstellungen
und die Wiedergabebühne bilden die Funktionen ab, die der HTML-Prototyp
nur beispielhaft zeigt. Die GTK-Bühne ersetzt den Bibliotheksinhalt und
blendet den Player bei Inaktivität ab. Im HTML bleibt das abgedunkelte
Fenster hinter der Bühne sichtbar.

## Ressourcen und praktische Abnahme

Die Bildableitung bleibt 768 × 432 groß und verwendet vorhandene
Covertexturen. Titelposition, Queue-Marker und Formularzustand bleiben
in den vorhandenen Modellen. Die Scrollmessung mit je einem Vulkan-
Softwarelauf liefert wegen Shader-Caches, unterschiedlicher
Bildschirminhalte und in einem Prozess gehaltener Renderer-Ressourcen
eine Stichprobe. Die Hardwaremessung bleibt Teil der KDE-Praxisabnahme.

| Vulkan-Softwaretest bei 1280 × 720 | Frames | Median | CPU-Ticks | PSS |
| --- | ---: | ---: | ---: | ---: |
| Fusion 1.1 | 34 | 569 ms | 6.671 | 525.198 KiB |
| Fusion · Fertigstellung | 33 | 565 ms | 6.514 | 538.758 KiB |

Beide Werte stammen aus der Discover-Scrollfixture mit derselben Strecke
und Bildgröße. Die Messung von Fusion 1.1 war vor einem Schreibfehler
beim PNG-Export bereits beendet. Die aufeinanderfolgenden Läufe teilen
sich das Laufzeit- und Renderer-Setup, wurden jedoch nicht in einem
isolierten Hardwarebenchmark wiederholt. Der PSS-Abstand von rund 13 MiB
enthält GTK-, Renderer- und Allocator-Reserven. Die hohen Framezeiten des
Software-Renderers eignen sich zum direkten Vergleich dieser Läufe.

Bei der praktischen Abnahme den bekannten hellen Hintergrund in
Now Playing mit und ohne Rotation prüfen. Queue öffnen, anheften,
einen Titel weiter unten auswählen und den Scrollanker beobachten.
Standard und Compact bei 640 × 500 sowie in einem großen Fenster
vergleichen. Fraktionale Skalierung, Hardware-GPU-Zeit und das
ursprüngliche Arknights-Motiv unter KWin bleiben Praxistests.

## Automatisierte Prüfung

- Workspace lokal mit 73 bestandenen Tests und zwei regulär
  übersprungenen Tests. Separat bestanden alle 13 Qobuz-Unit-Tests.
  Formatprüfung und Clippy für GTK sowie den übrigen Workspace bestanden.
- Die gerenderte Weston-Fixture hat die sechs Sollgrößen und zusätzlich
  2560 × 1440 erreicht. Geprüft wurden vollständige sichtbare Startkarten,
  1,8:1-Banner an der Textkante, Regler im Standardplayer, Popover im
  Kompaktplayer sowie angeheftete Suchreiter beim Scrollen.
- Die Bühnenprüfung vergleicht die Alpha-Werte am oberen und unteren
  Rand und über die Breite. Rotation und Fortschrittsänderung lassen die
  Coverableitung identisch. Bei geöffneter Queue bleibt das Vordergrundcover
  bei 1920 × 1080 an derselben Position. Glass Off und das Verlassen der
  Bühne geben die Ableitung frei.
- Die vollständige GTK-Suite bestand mit je 35 Tests und aktivem AT-SPI
  unter headless Wayland mit Vulkan, OpenGL und Cairo sowie unter
  X11/Xvfb mit Vulkan. Unter X11 bestand auch die Discover-Eingabeprobe
  mit Mausrad und Umschalttaste. Mit OpenGL und zweifacher Skalierung
  bestand der gezielte Fusion-Lauf. Der vollständige Lauf in dieser
  Konfiguration hatte zuvor beim Schließen der Queue im bisherigen
  Frosted-Profil seine Wartezeit überschritten.
- Der visuelle Rundgang hält dieselben synthetischen Testdaten in einem
  Vergleichsarchiv fest. Der kurze Clip zeigt GTK-Frames vom Scrollen und
  vom Öffnen der Queue. Seine Abtastrate dient der Sichtprüfung.

Die nachgelagerte Stabilisierung betrifft zwei Prüfabschnitte. Die
X11-Kontrastmessung wartet auf einen tatsächlich gezeichneten Frame und
auf den Abschluss des Materialwechsels. Die Suchprobe misst die Reiter
relativ zur Toolbar, damit der Seitenwechsel die Scrollprüfung nicht
verfälscht. Die Kontrastschwelle bleibt unverändert. Das verlinkte Paket
enthält denselben Anwendungscode wie der dokumentierte Stand.

## Test-Flatpak und Aufnahmen

Alle fünf Jobs der GitHub-Actions-Matrix für den Produktstand
`e935f19` bestanden. CI installierte das x86_64-Testpaket, prüfte die
gebündelte SQLite-Version und die Renderer-Wiederherstellung und
erzeugte 17 PNG-Aufnahmen mit der GTK-Fixture in der installierten
Laufzeit. Der nachgelagerte Artefaktspeicher verweigerte dem
Cloud-Workspace den Download des Pakets und der PNGs. Der lokale
Sichtvergleich und der Clip verwenden die GTK-Aufnahmen aus dem
GNOME-50-SDK.

- [Geprüfter Produktstand e935f19](https://github.com/Unbeugsamer/qobine_Cachy/commit/e935f19d2ba4c9b6233603989adb5c33b8cbcf80)
- [Erfolgreicher CI-Lauf für x86_64 und aarch64](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/53171429458)
- [Installierbares x86_64-Test-Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/53171429458/artifacts/18413783695)
- [Aufnahmen aus der installierten Testlaufzeit](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/53171429458/artifacts/18414632554)

## Abschlusskandidat mit angeheftetem Detailkopf

Die Praxisaufnahme vom 1. Januar um 23:58 zeigt den bisherigen
großen Kopf und den Verlust der Identität beim Scrollen durch
Titel und Diskografien. Die zweite Nutzerskizze zeigt die gewünschte
Reihenfolge der Elemente im kompakten Kopf. In Fusion teilen sich
Album, Künstler und Playlist jetzt denselben nativen Detailkopf.
Der große Kopf bleibt am Anfang der Ansicht. Beim Scrollen erscheint
kleines Bild, Name und Aktionsgruppe in einer begrenzten Glasleiste.
Der kompakte Albumkopf zeigt auch den Interpreten. Die Playlist-Suche
bleibt als eigene Werkzeugzeile mit demselben Textfeld und Fokus
oberhalb des kompakten Kopfs erreichbar.

Die Scrollfläche behält den Platz des großen Kopfs. Die fixierte
Leiste liegt darüber und ändert den Bereich der Scrollpositionen
beim Umschalten nicht. Die Schwellen für das Ein- und Ausblenden
liegen acht logische Pixel auseinander. Der GTK-Stack blendet den
großen Kopf einschließlich seiner Fokusziele aus. Wiedergabe und
Favorit verwenden die vorhandenen Aktionen. Das kompakte Menü
übernimmt auch Zusatzaktionen wie Albuminformationen und Shuffle.
Das Menü wird beim Öffnen erzeugt. Das kleine Bild verwendet die
vorhandene Textur. Der Kopf hat keinen eigenen Animationstimer.

Die gemeinsame Detailseite bleibt für Daten, Navigation und Aktionen
zuständig. `detail_page/sticky.rs` bindet diese an die kompakte
Darstellung. Andere Designs können einen eigenen Presenter verwenden.
Der reguläre Player bleibt an seinen Toolbar-Slot und Now Playing an
seine gesonderte native Komposition gebunden. Die Playerlogik bleibt
von der Anordnung des Detailkopfs unabhängig.

Im gerenderten Vergleich behalten alle drei Seiten ihre Cover- und
Titelidentität. Die Playlist-Aufnahmen zeigen den aktiven Filter mit
dem synthetischen Begriff `Harbor`. Bei 640 × 500 kürzt der kompakte
Kopf einen langen Namen und hält Cover, Play, Favorit und Menü im
Fenster. Die Titel werden vollständig im Tooltip angeboten.
Die Glasleiste schließt bündig an den Fensterkopf an. Der schmale
Zwischenraum aus der ersten Sichtprobe entfällt.

Auf der Bühne wurden helle, dunkle und gesättigte Testcover mit
25°, 135° und 295° aufgenommen. In diesen Aufnahmen war kein
künstlicher Lichtkern sichtbar. Die Pixelprobe bestätigt den
seitlichen Alpha-Verlauf und die Wiederverwendung der Coverableitung
beim Winkelwechsel. Die Bühnenimplementierung verwendet weiterhin
die Korrektur des vorherigen Stands.

Die vollständigen GTK-Regressionsläufe während der Implementierung
bestanden unter Wayland und X11 mit Vulkan und aktivem AT-SPI mit je
35 Tests. Der gezielte OpenGL-Lauf prüfte danach die bündige Kante, den
Rückweg zum großen Detailkopf und das Menü im kompakten Playlistkopf.
Die synthetische Menüprobe deaktiviert den impliziten Wayland-Grab am
Test-Popover, weil der programmatische Aufruf keinen Eingabeserial
vom Compositor erhält. Reguläre Menüs behalten den GTK-Standard.

Die abschließenden Läufe mit Cairo unter Wayland und Vulkan unter X11
bestanden mit je 35 Tests und aktivem AT-SPI. Unter X11 wurden senkrechte
Mausradereignisse und Umschalt-Mausrad über einer Discover-Reihe mit
unverändertem Mauszeiger auch nativ ausgelöst. Der gemeinsame
Discover-Controller ordnete sie dem richtigen Scrollbereich zu.
73 Workspace-Tests und
13 separate Qobuz-Unit-Tests bestanden. Zwei regulär übersprungene
Workspace-Tests blieben übersprungen. Die Formatprüfung sowie Clippy
mit `-D warnings` für Produktionsziele bestanden. Der zusätzliche
strenge Lauf mit `--tests` meldete im Testcode unter anderem erwartete
Abbrüche bei verletzten Fixture-Annahmen durch `unwrap` und `panic`.

Die Praxisabnahme unter CachyOS mit KDE Plasma bleibt offen. Dazu
gehören Hardwarebeschleunigung, fraktionale Skalierung, echte
Kontodaten und die Darstellung mit dem ursprünglich aufgefallenen
Cover unter KWin. Classic bleibt Standard, PR #1 bleibt Draft.

### Testpaket und visuelle Nachweise des Abschlusskandidaten

Alle fünf CI-Jobs für `3c05065` bestanden. Der x86_64-Job prüfte im
installierten Test-Flatpak die gebündelte SQLite-Version, den
Renderer-Rückfall und die gerenderte GTK-Fixture. Die Vergleichsserie
enthält 14 PNG-Aufnahmen einschließlich der drei Detailseiten oben
und gescrollt sowie der gefilterten Playlist bei 640 × 500. Der
Artefaktschritt sammelt auch den kurzen Scrollclip. Die WebM-Kodierung
mit VP9 wurde im gleichen Flathub-Build-Image geprüft.

Der Cloud-Workspace konnte beide GitHub-Artefakte wegen HTTP 403 am
nachgelagerten Speicher `productionresultssa7.blob.core.windows.net`
nicht erneut herunterladen. Die persönliche Sichtprüfung der
Vergleichsbilder und des Scrollclips erfolgte lokal mit demselben
Anwendungscode und synthetischen Testdaten.

- [Build-Commit 3c05065](https://github.com/Unbeugsamer/qobine_Cachy/commit/3c050656fe90505b41d561dc4dc593d04dbdba07)
- [Vollständiger CI-Lauf für x86_64 und aarch64](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/53222320307)
- [Installierbares x86_64-Test-Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/53222320307/artifacts/18434263716)
- [GTK-Aufnahmen und Scrollsequenz aus dem installierten Test-Flatpak](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/53222320307/artifacts/18435296389)
