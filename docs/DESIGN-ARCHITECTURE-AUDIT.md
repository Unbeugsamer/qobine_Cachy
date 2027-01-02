# Qobine Plasma · Untersuchung der Designarchitektur

Untersucht wurde 46b14c1 auf dem Branch **codex/cachy-gtk-modernization**.
Der letzte getestete Programmstand darin ist f7c2748. Das Audit bereitet
Frosted Fusion als zweite Designgeneration vor. Frosted bleibt die
stabile Vergleichsbasis, Classic die Standardauswahl. Der Bericht
enthält eine Empfehlung zur späteren Freigabe.
[Draft-PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1) ·
[Geprüfter Programmstand](https://github.com/Unbeugsamer/qobine_Cachy/commit/f7c2748200a0bb2a6a1eed5c38bae33e1929c67c)

## Ergebnis und Beleglage

Fusion ist als gespeicherte Profil-ID eigenständig. Der Deskriptor
übernimmt Frosteds Player, Kartenvariante, Icons, Effektsteuerung und
beide Frosted-Stylesheets. Die neue Profilklasse aktiviert überlagerte
Werte und drei Layoutoptionen für Suchkopf, Dock und Discover-Reihen.
Die Praxisaufnahme zeigt erkennbare Größenunterschiede. Die Ordnung
des Fensters, das Farbverhalten und die Wiedergabeflächen bleiben dabei
unmittelbar als Frosted erkennbar. Empfohlen wird **Variante B**, eine
modulare native Oberfläche mit profilspezifischen Layouts und
gemeinsamem Zustand. Als erste vollständige Referenz eignet sich
**Qobuz Selection zusammen mit Kopf, Dock und Player**.
[Profilvererbung](../gtk-module/src/ui/design.rs#L399-L474)

- Die vollständige Originaldatei **Qobine-Frosted-1.2.html** lag vor.
  Geprüft wurden CSS, DOM-Aufbau, Breakpoints und JavaScript für Reihen,
  Navigation, Details, Player, Bühne und Dialoge. Zur visuellen
  Gegenprobe dienten die vorhandenen Chromium- und GTK-Aufnahmen.
- Die neue Praxisaufnahme dauert 1:47,7 Minuten und hat 2560 × 1440
  Aufnahmepixel bei 24 Bildern pro Sekunde. Die Profilanzeige macht
  mehrere Wechsel identifizierbar. Der Mitschnitt liefert einen
  visuellen Praxisbefund. Logische Fenstermaße, Skalierungsfaktor,
  Renderer, GPU-Last und genaue Build-ID sind daraus nicht belastbar
  zu bestimmen.
- Nach der Unterbrechung waren Arbeitsbaum, Branch, beide Referenzen
  und die Auswertungsbilder vollständig verfügbar. Der Branch stand
  weiter auf 46b14c1. Ein begonnenes Berichtsdokument lag noch nicht im
  Repository. Der Bericht verweist auf Zeitpositionen im Video. Die
  persönlichen Bibliotheksinhalte bleiben im Anhang.
- Die frühere CI belegt die damalige Funktion und Paketierung. Die
  Schlussfolgerungen zur Designabnahme beruhen auf Quellcode, Referenz
  und visueller Prüfung.
  [Frühere Sichtprüfung und CI](FROSTED-FUSION.md#automatisierte-prüfung)

## Bestehende Architektur und Grenzen

**Gemeinsame Funktion.** Controls sendet Wiedergabebefehle, der
GTK-Ereignisweg verteilt Tracklist, Status, Position, Lautstärke und
Kontowechsel. AppShell, NowPlayingBar und die Detail-Callbacks verbinden
diese Zustände mit den Widgets. Das Front-End hat damit gemeinsame
funktionale Bausteine und zugleich ansichtsgebundene Elemente wie
Detailnavigation, Filter, Scrollposition, Favoriten- und Menübindung.
[Controls](../controls-module/src/controls.rs#L128-L173) ·
[GTK-Aufbau](../gtk-module/src/lib.rs#L196-L275) ·
[Ereignisse und Abmeldung](../gtk-module/src/lib.rs#L390-L446) ·
[Detail-Callbacks](../gtk-module/src/callbacks.rs#L38-L112)

**Profilwahl.** Appearance lädt das geschützte appearance.ini und löst
die ID über die eingebaute Registry auf. Profilspezifische CSS-Provider
werden am Display aktiviert, Fensterklassen begrenzen die Regeln.
Fehlerhafte Auswahl oder CSS führen zum integrierten Fallback.
Typisierte Listener verteilen Layout- und Navigationswerte. Die Datei
speichert eine Profil-ID und gemeinsame Benutzerwerte, unter anderem
Dichte, Größen, Akzent, Glass und Motion. Effektive Optionen können
zwischen Profilen anders sein. Die gespeicherten Wünsche bleiben
verfügbar. Die v1-Schnittstelle enthält noch keinen Vertrag für
beliebige Widget-Bäume oder importierte Layouts.
[Registry und Typen](../gtk-module/src/ui/design.rs#L182-L302) ·
[CSS-Aktivierung](../gtk-module/src/ui/appearance.rs#L359-L423) ·
[Profilanwendung](../gtk-module/src/ui/appearance.rs#L433-L544) ·
[Einstellungen](../gtk-module/src/ui/appearance/settings.rs#L62-L164) ·
[Designschnittstelle v1](DESIGN-INTERFACE.md)

| Bereich | Heute gestaltbar | Fest im Code und Wirkung auf Fusion | Eigenständige Umsetzung und begründete Grenze |
| --- | --- | --- | --- |
| Fenster und Navigation | Symbole, Farben, Beschriftungen, Dichte, Dockbreite, kompakte Umschaltung. | AppShell baut einen permanenten AdwNavigationSplitView. Die gemeinsame GtkListBox hat sechs Ziele in fester Reihenfolge. Fusion verändert die Ausdehnung und Darstellung dieser Liste. | Ein anderer eingebauter Navigator kann dieselben Routen und Auswahlzustände nutzen. Die Verankerung bei Resize ist eine Stabilitätsanforderung aus der KWin-/AT-SPI-Erfahrung. |
| Kopf und lokale/globale Suche | Rahmen, Typografie, Sichtbarkeit der Kontoaktion, Suchbreite, Materialzustand beim Scrollen. | GlobalHeader zentriert das Suchfeld mit maximal 410 bzw. 640 px. AppShell baut die Bibliothekswerkzeuge. Der Discover-Layoutmanager ordnet Titel, Tabs und Aktionen in einer oder zwei Zeilen an. | Ein eigener Kopf kann die vorhandenen Such-, Rückkehr- und Kontoaktionen anbinden. Er braucht kontrollierte Fokusübergabe und dieselbe Fensterbedienbarkeit. Elternstruktur und Reihenfolge stammen aus GTK-Konstruktoren und Layoutmanagern. |
| Discover | Reihenabstand, Labelstil, Kartenbreiten, Hoch-/Querformat und Kontextsteuerung. | DiscoverPage erzeugt dieselben Stack-Seiten und Regionen. build_shelf benutzt denselben Kopf, Scroller und Pfeile. FillViewport ändert Spaltenbreiten bei gleichbleibenden Reihen und Widget-Typen. | Eine neue Anordnung der Sektionen, Karten und Werkzeuge kann die vorhandenen Daten und Aktionen nutzen. Filter, Herkunft, Tastatur und Scrollgrenzen bleiben funktionale Anforderungen. |
| Bibliothek, Tabellen und Details | Maße, Statusfarben, Albumkacheln und eingebaute Galeriekarten. | GridPage besitzt Auswahl-, Filter- und Sortiermodelle und zwei Factories. Beide Glasprofile wählen Gallery. Favoriten nutzen GtkListView, die Hauptqueue GtkListBox mit Wiederverwendung nach Queue-ID. Die Detailkonstruktoren definieren Hero, Aktionen und Inhaltsspalten gemeinsam. | Neue Kartenfactories sind direkt möglich. Anders strukturierte Titelzeilen oder Detailseiten benötigen eigene Präsentation über denselben Modellen. Virtualisierung, stabile IDs und Freigabe verdeckter Ansichten sind für große Kataloge wichtig. |
| Player und Now Playing | Zeitleistenplatzierung innerhalb der vorhandenen Gruppen, Größe, Qualitätsanzeige, Icons und Material. | Fusion übernimmt den kompletten Frosted-PlayerLayout. NowPlayingBar bindet Steuerelemente und setzt den Player in den unteren Toolbar-Slot. Dieselben Bedienelemente können für Now Playing umgehängt werden. NowPlayingView, StageColumns und die Breakpoints bestimmen Cover, Text, Queue und Footer. Die Covergrenzen von 486 bzw. 560 logischen Pixeln sind Anwendungswerte. | Ein anderer Slot, Playeraufbau oder Bühnenschnitt ist nativ möglich. Dafür muss die alternative Präsentation an denselben Wiedergabestatus und dieselben Befehle gelangen. Fokus, Position, Queue und Transport bleiben stabile Verträge. |
| Einstellungen und Menüs | Farben, Radien, Kontrast, Hervorhebung und Verfügbarkeit einzelner Optionen. | preferences_dialog verwendet dieselben Libadwaita-Seiten. Titelmenüs sind GioMenu und GtkPopoverMenu mit Zeilenaktionen. | Eine andere Gliederung ist mit denselben Aktionen und Preferences-Bindungen möglich. Backdrop-Effekte hängen von den verfügbaren Compositing-Ebenen ab. |
| Hintergrund, Glas und Animation | Thema, Akzent, Winkel, Glasintensität, Motion, Rotation und Oberflächenfarben. | Appearance verwendet für beide Profile dieselbe Palette und denselben Paintable-Weg. material_css ist an frosted-style und glass-on gebunden. Now Playing legt einen maskierten GSK-Coverhintergrund dazu. Das Profil schaltet Bewegungsstufen, die Abläufe sitzen in konkreten Komponenten. | Ein eigener dekorativer Layer ist mit GTK/GSK möglich. Native Backdrop-Unschärfe wird im aktuellen Code ab GTK 4.22 und für die erkannten Vulkan-, GL- oder Cairo-Renderer aktiviert. Rendererwahl und tatsächliche Capability bleiben getrennt. Lesbare Fallbacks, reduzierte Bewegung und eingabedurchlässige Dekoration sind funktionale Anforderungen. |

[Shell und Pane-Maße](../gtk-module/src/ui/app_shell.rs#L345-L484) ·
[Navigator](../gtk-module/src/ui/navigation.rs#L12-L125) ·
[Globaler Kopf](../gtk-module/src/ui/header.rs#L152-L269) ·
[Discover-Aufbau](../gtk-module/src/ui/discover_page.rs#L118-L234) ·
[Reihengeometrie](../gtk-module/src/ui/discover_page/shelf/sizing.rs#L20-L115) ·
[Suche](../gtk-module/src/ui/search_page.rs#L193-L250) ·
[Kartenfactories](../gtk-module/src/ui/grid_page.rs#L167-L192) ·
[Favoritenmodell](../gtk-module/src/ui/favorite_tracks_page.rs#L137-L176) ·
[Queue-Hauptansicht](../gtk-module/src/ui/queue.rs#L19-L88) ·
[Detailgrundflächen](../gtk-module/src/ui/detail_page.rs#L388-L536) ·
[Player-Slot und Bühne](../gtk-module/src/ui/now_playing_bar.rs#L604-L687) ·
[Player-Bindungen](../gtk-module/src/ui/now_playing_bar.rs#L700-L1077) ·
[Bühnenallokation](../gtk-module/src/ui/now_playing_bar/stage.rs#L213-L287) ·
[Einstellungen](../gtk-module/src/ui/preferences.rs#L160-L167) ·
[Titelmenüs](../gtk-module/src/ui/track_row.rs#L283-L430) ·
[Material, Größen und Renderer](../gtk-module/src/ui/frosted.rs#L117-L156) ·
[Blurring und Cover-Lebensdauer](../gtk-module/src/ui/frosted.rs#L377-L430)

**Zustandserhaltung.** Ein Profilwechsel lässt das Wiedergabebackend
bestehen. Viele Zustände bleiben heute erhalten, weil dieselben
Widgets, GTK-Adjustments oder Modelle aktiv bleiben. AppShell merkt
sich lokale Suchanfragen je Bibliotheksansicht. Die Details sind an
den NavigationStack und sein Pop-Signal gebunden. Bei einem
eigenständigen Layout muss diese Erhaltung ausdrücklich definiert
werden. Dazu gehören die Route, der Detailverlauf, Suchanfrage und
Scope, Filter und Sortierung, Auswahl nach ID, Scrollanker, Fokus und
Queue-/Bühnenzustand. Ein geändertes Raster sollte einen stabilen
Eintrag wieder sichtbar machen. Ein identischer Scrollwert in Pixeln
wäre dafür häufig ungeeignet.
[Filterzustand und Rückkehr](../gtk-module/src/ui/app_shell.rs#L497-L555) ·
[Detail-Lebensdauer](../gtk-module/src/lib.rs#L196-L211) ·
[Playerwechsel-Test](../gtk-module/src/ui/now_playing_bar.rs#L1669-L1686) ·
[Detail- und Speicherbefunde](PHASE-5A-NAVIGATION-MEMORY.md)

## Ursachen der bisherigen Ähnlichkeit

| Mögliche Ursache | Bewertung |
| --- | --- |
| Konservative Umsetzung und Übernahme vorhandener Layouts | **Hauptursache.** Der Auftrag gestattete einen strukturellen Eingriff. Der vorige Durchgang hat die Freigabe hauptsächlich für zusätzliche Layoutoptionen und lokale Overrides genutzt. fusion_profile übernimmt Frosted und verkettet dessen Tokens und Stylesheet. Fusion-CSS verändert überwiegend bekannte Selektoren. Große Flächen und Bedienstellen stammen aus denselben Konstruktoren. |
| Technische GTK- oder CSS-Grenze | **Teilursache auf Ebene des gewählten Ansatzes.** Farben, Schrift, Material und Maße sind per CSS gestaltbar. Player-Slots und Factories werden im GTK-Code festgelegt. Für unterschiedliche Widget-Hierarchien existiert keine allgemeine Schnittstelle in der Anwendung. Die vorhandenen Kartenfactories und der eigene Stage-Layoutmanager zeigen, dass der Toolkit-Einsatz alternative Kompositionen zulässt. |
| Projektvorgaben und frühere Abnahme | **Für die Stabilität relevant.** Das historische KWin-Problem mit update_collapsed begründet den Verzicht auf ständiges Reparenting beim Resize. AGENTS.md erlaubt ausdrücklich eigene Komponenten, Geometrien und Animationen. Die früheren Abnahmen beschreiben Frosteds Verhalten. Die Vorgabe für den dauerhaft eingehängten Navigator schützt den bestehenden Aufbau. Fusion kann mit einer separat aufgebauten, ebenfalls stabilen Hierarchie geprüft werden. |
| Visuelle Eigenkontrolle | **Für Geometrie gut, für Eigenständigkeit unzureichend.** Die vorige Fixture prüft Kartenanzahl und -breite, sichtbare Controls, Resize, getrennte Profil-IDs und Root-Wechsel. Vergleichsbilder wurden tatsächlich betrachtet. Der Abschluss hat dennoch fehlende Unterschiede bei Flächenkomposition, Player-Silhouette, Typografie und Materialhierarchie als tolerierbare Restabweichungen gewertet. |
| Nähe des HTML-Prototyps zu Frosted | **Klarer Mitfaktor.** Auch HTML 1.2 hat eine linke Leiste, einen oberen Suchkopf, drei Discover-Tabs, breite Banner, Glas und einen unteren Player. Die Zielunterschiede liegen in der Gesamtkomposition, konsistenten Größenverhältnissen, der vertikalen Informationshierarchie und besonders in Player und Bühne. |
| Gespeicherte Einstellungen | **Verstärken die Ähnlichkeit im gezeigten Fall.** Designwechsel bewahren gemeinsam gespeicherte Werte. Im Video bleibt die individuelle Akzentquelle sichtbar. Eine explizite Albumgröße deaktiviert die adaptive Geometrie für Albumreihen. Kompakte Player- und Navigationswahl können Unterschiede verkleinern. Die genaue Wirkung der Einzelwerte lässt sich aus dem Video nicht für jedes Bild isolieren. |
| SDK gegenüber realem Flatpak | **Eine Abweichung im Szenario.** Synthetische Cover, fest eingestelltes Dunkel/Mint, automatische Größen und feste Viewports begünstigen Vergleichbarkeit. Die Praxisaufnahme zeigt persönliche Inhalte, Systemtheme, eigenen Akzent und Fensterwechsel. Die frühere CI führte dieselbe GTK-Fixture in der installierten Laufzeit aus. Ein allein durch Flatpak verursachter Darstellungsunterschied ist anhand dieser Belege nicht nachgewiesen. |

[Fusion und Ausgangs-CSS](../gtk-module/src/ui/design.rs#L452-L474) ·
[Fusion-Overrides](../gtk-module/src/ui/appearance/fusion.css#L2-L188) ·
[Benutzerwerte und Kartengrößen](../gtk-module/src/ui/discover_page/shelf/sizing.rs#L167-L188) ·
[Resize-Befund unter KWin](PHASE-4A1.md) ·
[Vorherige Erwartungen und Testfixture](../gtk-module/src/ui/app_shell/resize_test/frosted_rendered/fusion.rs#L83-L285)

## Visueller Vergleich

In der Aufnahme zeigt der Profildialog um **00:27,5** Frosted. Beim
Wechsel danach wird Discover Home sichtbar. Die Albumreihe erhält
größere Kacheln und die gemeinsame Fenstersilhouette bleibt. Um
**00:42,5–00:44,5** wechselt Favorites von Fusion zu Frosted. Titel,
Filter, Aktionen, Zeilen und Player bleiben nahe beieinander. Um
**00:57,5–00:59,5** ist der umgekehrte Wechsel in Albums lesbar.
**01:22,5–01:24,5** zeigt den Wechsel zu Frosted in Queue. Der spätere
Vergleich der Bühne um **01:32,5 und 01:42,5** ist wegen des
unterschiedlichen Queue-Zustands nur qualitativ verwertbar. Die
Zeitpositionen bezeichnen Stichproben der Nutzeraufnahme.

| Merkmal | Frosted | Aktuelles Frosted Fusion | HTML 1.2 und verbleibende Differenz |
| --- | --- | --- | --- |
| Seitenaufbau und Navigation | Schwebender linker Dock, zentrales Arbeitsfeld, fester Player unten. | Dieselbe Silhouette. Fusion nutzt mehr Dockbreite auf großen Fenstern und temporär Symbole bei wenig Platz. | Auch links und unten. In der Referenz bilden Hauptspalte, navigierbare Reihen, Randzonen und Footer ein strengeres, gleichmäßigeres Raster. |
| Kopf, Suche und Werkzeuge | Globaler Suchkopf, lokaler Filter und GTK-Steuerelemente. | Breiterer Suchkopf, direkte Kontoaktion, betonter Tabzustand. Globale Suche, lokale Filter und Sortierung verwenden dieselben nativen Konstruktionen. | Relative Suchfeldbreite und kompakte Übergänge im Seitenkopf. Eine strengere visuelle Kante verbindet Seitentitel und Werkzeuge. Die native Version bleibt bei Clamps, GTK-Widgetgrößen und Umbruchregeln. |
| Typografie und Hierarchie | GTK-Systemschrift, eigene Größen für Titel und Sektionen. | Größere und kräftigere Führung, kompaktere Kacheltitel in Discover. Die Schriftrollen und Metadatenanordnung bleiben weitgehend gleich. | Noto-Sans-basierte, viewportabhängige Größen und kompakte Sekundärtexte. Das Zusammenspiel aus Titel, Abschnitt und Metadaten wurde nur teilweise übertragen. |
| Glas und Farbe | Cover-/Akzentpalette, Rotation, opale Flächen und lokale Unschärfe. | Dasselbe Hintergrundsystem, Materialmischung und dieselbe Reaktion auf die Akzentfarbe. Andere Ränder, Schatten, Blur-Werte und Dock ohne zusätzliche Unschärfe über bereits glattem Hintergrund. | Dunklere transparente Grundmaterialien, Blur und Sättigung in Browser-Ebenen, definierter mehrfarbiger Ausgangsverlauf. Der native Hintergrund folgt dem gespielten Cover und den Benutzerfarben. |
| Karten und Tabellen | Discover mit festeren Album- und Bannerbreiten, gemeinsame Bibliotheksgalerie. | Bis sechs vollständige Albumcover und vier Banner, dynamisch passend zur Reihe. Künstlerkarten und Playlist-Galerie bleiben strukturgleich, Titellisten behalten Metadaten- und Aktionsspalten. | Dynamische Breite auch im Referenzraster. Andere Größenverhältnisse von Kunst, Titel und Zwischenräumen. Tabellen und Detailkopf tragen stärkere horizontale Gliederung. |
| Player | Flache durchgehende Leiste mit nativem Transport, Lautstärke, Qualität und Zeitleiste. | Leichte Unterschiede bei Rundungen, Innenabständen und enger Geometrie. Bedienstellen und Gruppierung bleiben erhalten. | Footer mit klar abgesetzten Funktionsgruppen und höherer Präsenz von Cover und Primäraktion. Die native Mindestgröße gewichtet die vorhandenen Funktionen stärker. |
| Now Playing und Flächennutzung | Zentrierte Bühne mit Cover/Text, optionaler Queue und einblendbaren Controls. | Gleiche Bühne, Covergrenzen und Gruppen. In der breitesten synthetischen Gegenprobe bleibt mehr freie Fläche um das Cover. | Größeres Cover, breitere und räumlich enger zugeordnete offene Queue und anders gruppierter Footer. Die Rückkehr- und Queue-Funktionen brauchen beim Übertragen dieser Proportionen eigene Abnahmekriterien. |
| Einstellungen und Kontextmenüs | Native Preferences und GTK-Popover. | Dieselbe Seiten- und Menüstruktur mit wenigen Material-Overrides. | Visuell kompakteres Sheet mit unteren Kategorien. Material und Abstände lassen sich direkt variieren. Eine andere Gliederung braucht eine eigene Präsentation über denselben Einstellungen. |
| Wiedererkennbarkeit | Klarer Frosted-Gesamteindruck. | Bei gleicher Farbe und gleichem Inhalt vor allem am Raster und Suchkopf identifizierbar. | Der Gesamteindruck entsteht im Zusammenspiel von Kopf, Displayfläche, Transportrhythmus und großer Now-Playing-Komposition. Dieses Zusammenspiel wurde bislang nicht als eigener Aufbau umgesetzt. |

Bei **1920 × 1080** zeigte die GTK-Fixture für Frosted sieben sichtbare
Albumpositionen mit 236 px und sechs Bannerpositionen mit 264 px.
Die Frosted-Zählung umfasst angeschnittene Positionen. Fusion zeigte
sechs vollständige Albumcover mit 254 px und vier Banner mit 390 px.
Im Browser betrugen die entsprechenden Breiten ungefähr 249 und 382 px.
Bei **2560 × 1440** erreichte Fusion mit 361 und 550 px die Nähe zur
HTML-Referenz mit rund 356 und 542 px. Das bestätigt die geometrische
Verbesserung in Discover. Für den Gesamteindruck sind dieselben
Inhalte und Interaktionszustände notwendig, etwa gleich gefüllte
Grids und entweder jeweils eine geöffnete oder geschlossene Queue.
[Messwerte](FROSTED-FUSION.md#abgleich-mit-der-referenz) ·
[Native Vergleichsaufnahmen](https://github.com/Unbeugsamer/qobine_Cachy/actions/runs/50801734786/artifacts/17437424654)

## Zukünftige Designfähigkeit

Die Bewertung gilt für den heutigen Code. Ein struktureller Umbau
bezeichnet eine Grenze der Anwendung. Technisch problematisch meint
hier einen konkreten Konflikt mit Zustands-, Render- oder
Vertrauensgrenzen.

| Hypothetische Änderung je Profil | Einstufung | Grund |
| --- | --- | --- |
| Vollständig andere Navigation | Struktureller Umbau erforderlich | Die Zielzuordnung und Zeilenauswahl sind an ListBox, SplitView und Rückkehr zur Bibliothek gebunden. Ein gemeinsamer Routenzustand braucht eine Bindung für einen zweiten Navigator. |
| Andere Positionen und Formen des Players | Struktureller Umbau erforderlich | Materialform ist per CSS variierbar. Der Playerort ist ein gemeinsamer Toolbar-Slot. Aufteilung, Qualität, Timeline und Stage koppeln derzeit Widgets an diese Flächen. |
| Eigenständige Seitenaufteilungen | Struktureller Umbau erforderlich | Gemeinsame Discover-, Bibliotheks- und Detailcontainer bauen ihre Bereiche selbst. Eigene Layoutmanager sind bereits erprobt, doch die Auswahl einer vollständigen Komposition muss ergänzt werden. |
| Andere Karten und Tabellen | Mit kleineren Anpassungen möglich | Die Kartenfactory kann schon gewechselt werden. Eine weitere Factory über denselben Modellen ist überschaubar. Anders strukturierte Titelzeilen brauchen einen zusätzlichen Renderer für gebundene Daten und Zeilenaktionen. |
| Alternative Menüstrukturen | Mit kleineren Anpassungen möglich | Bestehende Gio-Aktionen können in einem anderen Menümodell gegliedert werden. Ein vollständig anderer Preference-Dialog braucht neben der Menügliederung eine neue Darstellung der vorhandenen Bindungen. |
| Unterschiedliche Hintergrundsysteme | Mit kleineren Anpassungen möglich | Ein zweiter begrenzter Paintable kann den vorhandenen Overlay-Platz nutzen und die bestehende Palette als Eingabe wiederverwenden. Eine Bühne mit neuen Vordergrundebenen braucht eigene Layout- und Eingabegrenzen. |
| Eigene Schriften und Typografiesysteme | Bereits möglich | Eingebaute Profile können Schriftrollen, Gewichte und installierte Schriftfamilien setzen. Gebündelte Schriften erfordern passende Lizenz, Registrierung und geprüfte Schrift-/Skalierungsfallbacks. |
| Eigenständige Animationen | Mit kleineren Anpassungen möglich | CSS-Übergänge sowie native GTK-/Adwaita-Animationen sind vorhanden. Andere Choreografien brauchen eigene Controller über den bisherigen Motion-Regeln und müssen beim Wechsel aufräumen. |
| Manga-Dekoration wie Overframes und Speedlines | Mit kleineren Anpassungen möglich | Begrenzte lokale Dekoration funktioniert über GTK Overlay oder GSK-Snapshot. Semantische Manga-Panels und eine eigenständige Lesereihenfolge benötigen zusätzlich eine eigene Komposition. |
| Unterschiedliche Widget-Hierarchien | Struktureller Umbau erforderlich | GTK kann separate Bäume rendern und Kinder alternativ anordnen. Mehrere Eltern für dasselbe Widget oder wiederholtes Aushängen beim Resize gefährden Zustand, Fokus und AT-SPI. Stabile Bäume plus explizite Bindung sind der bessere Ansatz. |
| Frei konfigurierbare Layoutbereiche | Technisch problematisch bei unbeschränkter Freiheit | Die v1-Typen bieten weder freie Slots noch einen Validator für beliebige Bäume. Beliebige Widgets, Aktionen, externe Referenzen und Überlagerungen gefährden Funktionszugang, Ressourcenbudget und Vertrauensgrenzen. Beschränkte Slots mit validierten Varianten sind als eigener Auftrag realisierbar. |

[GTK-Layoutmanager für Tabs](../gtk-module/src/ui/header/tabs.rs#L84-L154) ·
[Stage-Overlay und Breakpoints](../gtk-module/src/ui/now_playing_bar/view.rs#L309-L354) ·
[Menüaktionen](../gtk-module/src/ui/track_row.rs#L283-L430) ·
[Manga-Konzept](DESIGN-MANGA-CONCEPT.md#gtk-und-spätere-schnittstelle) ·
[Geplante Community-Grenzen](DESIGN-INTERFACE.md)

## Drei Lösungsvarianten

**A · Bestehende Architektur erweitern.** Profile wählen weitere
Layouts in den bestehenden Enums, ergänzen Größen und überschreiben
mehr CSS. Der gemeinsame Shell-Baum und seine Controller bleiben
die Basis. Diese Richtung eignet sich für zusätzliche Dichte,
Materialvarianten, Kartenfactories und vereinzelte Layoutänderungen.

**B · Designspezifische Komposition mit gemeinsamen Funktionen.**
Gezielte eingebaute Layouts für Navigation, Kopf, Seitenkörper, Player
und Bühne werden gegen dieselben Routen, Modelle und Aktionen
komponiert. Die Profile können funktional gleiche Komponenten
wiederverwenden, ihre Anordnung und bei Bedarf die Darstellung
eigenständig festlegen. Nur dort, wo der erste Referenzschnitt es
braucht, werden die nötigen Präsentationsgrenzen aus den bisherigen
Konstruktoren herausgelöst.

**C · Weitgehend eigenständige GTK-Oberflächen mit gemeinsamem
Backend.** Jede Generation besitzt ihren Shell- und Ansichtsaufbau.
Wiedergabe, Dienste und Datenmodelle bleiben gemeinsam. Die
Oberflächen übernehmen mehr Verantwortung für Bindungen, Navigation,
Dialoge, Tastaturbedienung und deren Konsistenz.

| Kriterium | A · Varianten im Bestand | B · Modulare Komposition | C · Mehrere Oberflächen |
| --- | --- | --- | --- |
| Gestalterische Freiheit | Mittel, an vorhandene Flächen gebunden. | Hoch innerhalb der bewusst getrennten Bereiche. | Sehr hoch bis zur kompletten Neuanordnung. |
| Entwicklungsaufwand | Anfangs niedrig, wächst mit Profilverzweigungen. | Mittel bis hoch für den ersten vertikalen Schnitt, danach gezielt erweiterbar. | Hoch für jede Oberfläche und ihre Abnahme. |
| Wartbarkeit | Gut bei kleinen Varianten, sinkt mit verstreuten Profilabfragen. | Gemeinsame Änderungen an Modellen und Aktionen bleiben zentral. Komponenten brauchen klare Rollen und Lebenszyklen. | Separate Bäume und Bindungen müssen bei Funktionsänderungen synchron gehalten werden. |
| Performance | Bekannte Kosten, neue CSS- und Layoutpfade können sich gegenseitig beeinflussen. | Je Profil messbar. Bindungen und aktiver Baum können schlank gehalten werden. | Stark je Oberfläche abhängig. Initialisierung und Umschaltung können teurer werden. |
| Speicherbedarf | Ein Baum und bestehende Caches. | Aktive Komposition, gemeinsame Bild-/Datencaches, alte Presenter freigeben. | Gleichzeitiges Vorhalten mehrerer Bäume wäre teuer. Ohne Vorhalten steigt der Wechselaufwand. |
| Code-Duplizierung | Anfangs gering, ähnliche Sonderpfade können wachsen. | Funktion einmal, Varianten nur für abweichende Präsentation. | Hohes Risiko doppelter Widget-Bindungen und Bedienlogik. |
| Sicherheit | Geringe Änderung an bestehenden Vertrauensgrenzen. | Stabile Aktionsgrenze. Designs erhalten Daten und deklarierte Aktionen, keine Zugangsdaten oder offenen Netzwerk-/Dateizugriffe. | Das gemeinsame Backend kann isoliert bleiben. Mehr unabhängige Eingabe- und Account-Flows erhöhen die Prüffläche. |
| Regressionen | Wenig neue Struktur, Risiko von Rückwirkungen gemeinsamer Selektoren und Verzweigungen. | Gut isolierbare Grundlayouts. Neue Übergaben von Fokus, Routen und Auswahl müssen geprüft werden. | Je Oberfläche breite Regressionstests und höheres Risiko für Funktionsdrift. |
| Wechsel zur Laufzeit | Einfach, solange die Widgets bestehen bleiben. | Stabiler Host, kontrollierter Wechsel je Bereich und Wiederherstellung semantischer Anker erforderlich. | Am schwierigsten. Vollständiges Ab- und Aufbauen oder Neustart erfordert einen expliziten Übergabevertrag. |
| Manga | Für Farben, Typografie und Dekoration geeignet. Panels und Leseführung würden viele Sonderfälle erzeugen. | Eigene Panel-Komposition und Layer über gemeinsamen Funktionen möglich. | Gestalterisch geeignet, aber teuer im Betrieb mehrerer Oberflächen. |
| Community-Designs | Geeignet für sichere Tokens und vordefinierte Varianten. | Gute Grundlage für zugelassene Slots und validierte, deklarative Varianten. | Der Freiheitsgrad eingebauter Oberflächen ist für untrusted Pakete kein sinnvoller Vertrag. |
| Späterer separater Layout-Editor | Begrenzte Vorschau der vorhandenen Parameter. | Typisierte Layoutrollen, Zustände und zulässige Werte lassen sich jeweils gezielt realistisch darstellen. | Verschiedene Vorschaupfade und ein wesentlich größerer Vertrag. |

**Empfehlung B.** Der vorhandene Stand eignet sich weiterhin als
Frosted-Referenz und als Quelle gemeinsamer Komponenten. Für Fusion
sollte eine native Komposition in einem stabilen Fensterhost entstehen,
mit eigenen Rollen für Navigation, Kopf, Inhaltsfläche sowie
Wiedergabe und Hintergrund. Der Profilwechsel soll nur die betroffenen
Presenter umbauen. Bibliotheks- und Wiedergabezustand bleiben beim
jeweils zuständigen Modell oder Controller. Gemeinsame
Der erste Schnitt bleibt bei GTK4 und den vorhandenen Datenwegen. Wo ein
vorhandenes Widget den Zielaufbau vollständig erfüllt, bleibt es
wiederverwendbar. Wo GTK bei Resize bereits stabile Allokation kann,
wird diese genutzt.

Eingebaute Layoutvarianten und die spätere Vertrauensgrenze für
Community-Pakete sind zwei getrennte Anforderungen. Ein integriertes
Rust-Profil darf eigenen GTK-Aufbau besitzen. Ein künftiges Paket würde
nur validierte, versionierte Parameter und geprüfte Ressourcen
referenzieren. Die Vorschau im separaten Editor kann auf diesen
stabilen Rollen und synthetischen Modellen aufbauen. Walker für
beliebige GTK-Hierarchien, frei registrierbare Aktionen oder
ausführbares Paketmaterial sind kein Teil dieses Vorschlags.
[Editor und deklarative Designs](../ROADMAP.md#5b--visueller-layout-editor) ·
[Sicherheitsgrenzen für externe Designs](DESIGN-INTERFACE.md#grenzen-für-zukünftige-community-designs)

## Umsetzungsvorschlag nach Freigabe

**1. Ein zusammenhängender Referenzschnitt für Qobuz Selection.**
Die zwingende Architekturänderung ist eine alternative Komposition
über bestehenden Discover-Daten und -Aktionen. Navigation, Suchkopf,
Inhaltsreihen und Player gehören zur selben Referenzfläche. Hier
existieren bereits vergleichbare Daten, beide Profile und fünf
HTML-Viewports. Der Schnitt zeigt sofort, ob neue Flächenbeziehungen
am Gesamtfenster sichtbar werden. Bestehende Route, Tabs,
Herkunftskennzeichnung, Genre- und Playlistfilter, Cover-Cache,
Wiedergabe und die zugänglichen Bezeichnungen bleiben im Testumfang.
Sinnvolle Vorbereitung sind kleine Adapter für Routenzustand,
Such-/Filterbindung und Wiedergabeaktionen, mit eindeutiger
Verantwortung für die Lebensdauer. Die kreative Arbeit umfasst
Typografierollen, Kanten und Inhaltsrhythmus, Anordnung der Kopfgruppen
und Gruppierung des Players als zusammenhängenden Entwurf.

**2. Den Ansatz mit einem zweiten Kompositionsfall absichern.**
Now Playing eignet sich dafür, weil HTML und GTK dort die größte
verbleibende Differenz in Cover-, Text- und Queue-Proportionen zeigen.
Hier bietet sich ein eigener Bühnenaufbau mit klarer Beziehung zwischen
Cover, Text, Queue und Footer an. Eine Zustandsübergabe bewahrt
Wiedergabe, Scrollanker, Queue-Öffnung und Fokus. Die Covergröße
soll bei langen Titeln und schmalen Viewports ruhig bleiben. Danach
werden Bibliotheksraster, Detailkopf, Suche und Dialoge auf dieselbe
gestalterische Grammatik gebracht. Welche Komponenten eigene
Presenter benötigen, ergibt sich aus der tatsächlichen Abweichung
bei den Vergleichsaufnahmen. Versionierte externe Formate, Manga-
Panels, frei konfigurierbare Bereiche und der Editor bleiben späteren
Freigaben vorbehalten.

### Visuelle Abnahmekriterien

- Dieselben synthetischen Inhalte in Frosted, Fusion und HTML 1.2
  verwenden. Profile in identischem Theme mit demselben Akzent,
  denselben benutzergewählten Größen und demselben Interaktionszustand
  direkt vergleichen. In der Praxisabnahme zusätzlich Systemtheme,
  einen gespeicherten individuellen Akzent und ein vorhandenes
  Profil prüfen.
- Bei 1280 × 720 und 1920 × 1080 müssen Personen ohne sichtbaren
  Profilnamen anhand des Aufbaus auf mindestens zwei Ansichten
  unterscheiden können, welche Aufnahme Fusion zeigt. Die
  nachvollziehbaren Merkmale sollen mehrere Ebenen betreffen,
  etwa Kopf-/Inhaltskomposition plus Gruppierung von Cover,
  Metadaten und Player oder Queue. Eine größere Karte oder eine
  andere Hintergrundfarbe allein erfüllt dieses Kriterium nicht.
- Pro Ansichtsgruppe dokumentieren, welche Beziehungen aus der
  HTML-Referenz übernommen wurden. Bei Discover etwa Ausrichtung
  von Titel und erster Karte, Gruppierung von Suche/Filter, vertikaler
  Rhythmus, vollständig sichtbare Reihen und die Player-Silhouette.
  Auf der Bühne etwa Coveranteil, Textführung, Position und Breite
  der offenen Queue sowie Footer im sichtbaren und ausgeblendeten
  Zustand. Technisch notwendige Abweichungen ausdrücklich
  begründen. Gespeicherte Präferenzen dürfen die Alternativen
  weiterhin bewusst beeinflussen.
- Am Bedienminimum 640 × 500, bei 1536 × 864 und 2560 × 1440 sowie
  soweit verfügbar in 4K prüfen. Kontinuierlich vergrößern und
  verkleinern. Tastaturfokus, Such-/Filterbedienung, erste und
  letzte Zeile, lange Metadaten und Queue-Zugang bleiben erreichbar.
  Die Abnahme schließt helle und dunkle Cover, Glass Off, Reduced
  Motion und eine lesbare Ersatzdarstellung ohne Backdrop ein.
- Automatisiert Routen- und Wiedergabekontinuität, Rücknavigation,
  Suchzustand, stabile Anker und keine wiederholten Root-Wechsel
  beim Resize absichern. Einstellungen erneut laden und den
  Wechsel mit laufender Wiedergabe prüfen. Verbleibende
  KDE-/KWin-Sicht- und Eingabeprüfungen separat ausweisen.
  [Vorhandene QA und Renderer-Checks](../gtk-module/QA.md)

## Risiken und offene Entscheidungen

- **KWin, AT-SPI und Fokus.** Wiederholtes Rooting beim Resize ist
  historisch konkret belegt. Ein Profilwechsel darf kontrolliert
  andere Presenter binden. Resize innerhalb desselben Profils
  sollte allokieren und sichtbare Varianten wechseln, ohne den
  Hauptbaum regelmäßig neu einzuhängen. Für Detailverlauf, Queue
  und offenen Dialog ist eine definierte Umschaltreihenfolge nötig.
  [KWin-Befund](PHASE-4A1.md)
- **Ressourcenverbrauch.** Neue Layouts nicht vorsorglich parallel
  laden. Caches, virtualisierte Listen, stornierbare Ansichtsarbeit
  und GTK-Signallaufzeiten beibehalten. Die frühere Software-Vulkan-
  Stichprobe ergab bei Fusion etwa 15–17 % mehr Prozess-Ticks und
  3–4 MiB mehr PSS beim Scrollen. Das ist ein Vergleich der alten
  Implementierungen. Für eine neue Komposition sind GPU-Last,
  Hardware-Framezeiten, Langzeit-PSS und fraktionale KWin-Skalierung
  gesondert zu messen.
  [Ressourcenmessung](FROSTED-FUSION.md#rendering-und-wiederaufnahme) ·
  [Renderer-/Cache-Befunde](PHASE-5A-RENDERER-LISTS-CACHE.md)
- **Rendergrenzen.** Ein GTK-Hintergrund innerhalb derselben
  Snapshot-Ebene ist ein anderer Fall als ein Popover oder eine
  native Dialogoberfläche. Browsermaterialien nicht pauschal als
  gleichwertig voraussetzen. Separat prüfen, welche Ebenen vom
  jeweiligen Renderer tatsächlich abgetastet werden und ob volle
  Lesbarkeit im deckenden Fallback erhalten bleibt.
  [Renderer-Auswahl](../gtk-module/src/renderer.rs#L71-L91) ·
  [Backdrop-Gate](../gtk-module/src/ui/frosted.rs#L117-L123)
- **Profiloptionen.** Gemeinsame gespeicherte Präferenzen zunächst
  unterstützen. Vor der Implementierung klären, welche Optionen
  im neuen Profil eigene Defaults brauchen und wie ein späterer
  profilbezogener Override mit bestehenden Einstellungen
  zusammenspielt. Die aktuelle ID und der Sicherheitsnamensraum
  bleiben die Grundlage für kompatible Updates.
  [Kompatibilität und Ablage](DESIGN-INTERFACE.md#einstellungen-und-auflösung) ·
  [Sicherheitskonzept](SECURITY-CONCEPT.md)
- **Gestalterischer Umfang.** HTML 1.2 bleibt das Zielbild. Zu
  bestätigen sind bei der Freigabe die konkreten, sichtbaren
  Unterschiede der Referenzkomposition unter gleichen Bedingungen
  und der gewünschte Umfang der eigenen Player-/Bühnen-Anordnung.
  Der weitere Aufwand richtet sich nach diesem Ergebnis, nicht nach
  der Zahl geänderter Stylesheet-Zeilen.
