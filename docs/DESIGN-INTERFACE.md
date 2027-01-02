# Qobine Plasma · Designschnittstelle v1

Die GTK-Oberfläche teilt Ansichten, Modelle und Aktionen. Die
Designregistrierung liefert Metadaten, Fähigkeiten, Standardwerte und
typisierte Varianten für die Anordnung. `Appearance` setzt daraus
GTK-Stile und Layoutzustand um.
Navigation, Bibliothek, Suche, Wiedergabeleiste, Vollbildplayer, Warteschlange
und Einstellungen verwenden weiterhin ihre eigenen vorhandenen Aktionen und
Modelle.

## Profildeskriptor

`gtk-module/src/ui/design.rs` definiert den internen Vertrag und die
Registrierung. Metadaten, CSS, Ressourcennamen und Fähigkeitslisten
können eingebettet sein oder in einem Deskriptor gehalten werden. Ein integriertes Profil enthält folgende Angaben.

| Angabe | Bedeutung |
| --- | --- |
| `id` | Dauerhafte technische ID, 1 bis 64 Zeichen aus `a-z`, `0-9` und Bindestrich. Sie beginnt mit einem Buchstaben und endet alphanumerisch. Anzeigenamen können sich ändern. |
| `name`, `description`, `author` | Lesbare Metadaten, jeweils mit Inhalt. |
| `revision` | Positive Versionsnummer des Profils. Eine Profilrevision kann sich ändern, ohne die ID oder Schnittstellenversion zu ändern. |
| `interface_version` | Exakte Kompatibilität mit der aktuellen Version 1. Jede inkompatible Änderung benötigt eine eigene Version. |
| `color_mode`, `accent_mode`, `density`, `effects` | Jeweils unterstützte Werte und ein unterstützter Standardwert. |
| `glass_controls`, `motion` | Optionale Glassteuerung und Liste der Animationsstufen mit Profilstandard. |
| `navigation_default` | Standardwert für die gemeinsame Navigationsliste. Die integrierten Profile verwenden Standard. |
| `workspace` | `NavigationLayout` und `CollectionLayout` wählen unabhängig die Anordnung der Navigation und die Darstellung der Bibliothek. |
| `player` | Typisierte Anordnung der Playerleiste, Sichtbarkeit der Qualitätsanzeige in der Standard-Playerleiste und Hervorhebung der Wiedergabetaste. `player.size` definiert die Playergröße ohne explizite Benutzerwahl. Im Vollbild setzt die gemeinsame Umsetzung die Zeitleiste unter die Steuerelemente. F11 und Esc bleiben gemeinsame Aktionen. |
| `css_class`, `stylesheet` | GTK-Klasse am Fenster und optionales mit dem Programm gebündeltes CSS. Die Registrierung verwendet direkte Verweise auf die eingebetteten Ressourcen. |
| `fullscreen_icon` | Symbol für den permanent erreichbaren Zugang zu Now Playing in der aktiven Playerleiste. Die Rückkehraktion sitzt im Kopf der eigenen Ansicht. |

Die Registrierung wird über die ID abgefragt. Eine unbekannte, doppelte,
ungültige oder inkompatible ID führt zum integrierten Standard `classic`.
Ein syntaktisch fehlerhaftes Profil-CSS wird vor der Aktivierung verworfen.
Wenn das Standard-CSS ebenfalls fehlschlägt, bleibt die bisherige
Originaldarstellung mit GTK-Basisstilen verwendbar.

Die Profilauswahl unter **Preferences → Appearance → Design profile**
bezieht ihre Einträge aus der Registrierung. Sie zeigt den Namen und
eine Kurzbeschreibung der aktiven Darstellung. **Original** verwendet
GTK- und Libadwaita-Standardstile. **Classic** verwendet die bisherige
Qobine-Plasma-Gestaltung und bleibt Standard. **Frosted** (`frosted`)
verwendet Floating Glass und die Galerieansichten. **Frosted Fusion**
(`frosted-fusion`) verwendet dasselbe Materialfundament mit eigener
Präsentation nach der HTML-Referenz 1.2. Alle vier greifen auf
gemeinsame Aktionen und Datenmodelle zu. Eine zusätzliche Profil-ID
kann der v1-Vertrag ohne Änderung der Einstellungsdatei aufnehmen.

## Einstellungen und Auflösung

Die aktive Konfigurationsdatei bleibt
`$XDG_CONFIG_HOME/qobine-plasma-protected/appearance.ini`, unter dem
regulären Flatpak innerhalb seiner App-ID. Beim Start wird die Datei nur
gelesen. Fehlende und ungültige Einzelwerte verwenden den gewählten
Profilstandard. Unterstützt das Profil eine gespeicherte Option nicht,
bleibt die Option als Benutzerwunsch erhalten und wird bei einem späteren
kompatiblen Profil wieder wirksam.

| Einstellung | Schlüssel in `[Appearance]` | Bedeutung |
| --- | --- | --- |
| Profil | `profile-id` | Technische ID. Fehlt der Schlüssel, entscheidet der bisherige Schalter `original`. |
| Farbschema | `theme` | 0 System, 1 Hell, 2 Dunkel, 3 AMOLED. AMOLED erzwingt Dunkel und ergänzt das schwarze Farbschema. |
| Akzentquelle | `accent-mode` | 0 System, 1 manuelle Farbe, 2 Cover. |
| Manuelle Farbe | `accent` | GTK-Farbwert. Dient auch als Ersatz, wenn das Cover keine geeignete Farbe liefert. |
| Dichte | `compact` | `false` normal, `true` kompakt. |
| Navigation | `navigation` | `standard` oder `compact`. Der Profilwert gilt bei fehlendem Schlüssel. Unbekannte Werte verwenden Standard. |
| Playergröße | `player-size` | `standard` oder `compact`. Bei älteren Dateien ohne Wert gilt der Profilstandard, derzeit Standard. Unbekannte Werte verwenden Standard. Die Bibliotheksdichte bleibt unabhängig. |
| Albumkacheln | `album-tile-size` | `small`, `medium`, `large` oder automatisch. |
| Titelzeilen | `track-row-size` | Dieselben getrennt gespeicherten Werte für die Zeilenhöhe. |
| Titelcover | `track-cover-size` | Dieselben getrennt gespeicherten Werte für Titelcover. Die Zeile erhält bei Bedarf mehr Höhe. |
| Bisherige Effektstärke | `effects` | `off`, `subtle`, `strong`. Andere Profile können dieses Modell weiterhin verwenden. Für Frosted gilt die Zuordnung unten. |
| Glaseffekte | `glass-enabled` | Boolescher Schalter. In Frosted bei frischem Profil aktiv. |
| Hintergrundfarbwinkel | `background-angle` | Ganzzahl von 0 bis 360 Grad, Standard 136°. Frosted richtet die beiden gegenüberliegenden Hintergrundfarben gemeinsam aus. |
| Hintergrundrotation | `background-rotation` | Boolescher Schalter, standardmäßig aus. Der manuelle Winkel ist der Startpunkt. Bewegung ist bei Frosted mit aktivem Glas und Animation strength Normal oder Enhanced möglich. |
| Rotationsdauer | `background-rotation-period` | 60 bis 900 Sekunden je Umdrehung in Minutenschritten. Die Oberfläche zeigt 1 bis 15 Minuten. Der Standard sind 600 Sekunden. Gespeicherte 120, 300 und 600 Sekunden bleiben gültig. |
| Glasintensität | `glass-intensity` | Ganzzahl von 20 bis 80, Standard 55. Sie steuert Materialien und Hintergrund, auch den Anteil der maskierten Covertextur in Now Playing. |
| Animationsstärke | `motion` | `off`, `reduced`, `normal`, `enhanced`. Frosted verwendet Normal. Original und Classic lösen eigene Mikroanimationen als Off auf. |
| Lange Metadaten scrollen | `metadata-scroll` | `off`, `once` (Standard), `repeat`. Gilt für abgeschnittenen Text in der regulären Frosted-Playerleiste bei Normal und Enhanced und aktiver Systemanimation. Hover startet einen Durchlauf. |

Frosted liest bei fehlenden neuen Einträgen die bisherigen Effektwerte.
Off bleibt deaktiviert. Subtle wird zu On mit Intensität 35, Strong zu
On mit Intensität 70. Ein expliziter neuer Wert hat je Einstellung
Vorrang. Unzulässige oder fehlende Werte verwenden die kompatible
Vorgabe. Beim Profilwechsel bleiben die individuellen Werte erhalten.
Der neue Schalter und der Regler bleiben intern unabhängig von der Wahl
der Animationsstärke. Die Designschnittstelle bleibt bei Version 1.

Beim nächsten Speichern wird `profile-id` gesetzt und `original` als
Kompatibilitätswert geschrieben. Frühere Builds lesen weiterhin dieselben
Zahlen und booleschen Werte. Ein früherer Build kann beim eigenen Speichern
zusätzliche Schlüssel verwerfen. Daraus folgt keine Empfehlung zum
Paketrollback. Die Grenzen dafür stehen im [Sicherheitskonzept](SECURITY-CONCEPT.md#migration-und-rückkehr).

Die moderne Ansicht verwendet ohne individuelle Werte Systemfarben,
Systemakzent, Normaldichte und keine zusätzlichen Effekte. Die bisherige
Originalansicht akzeptiert Systemfarben, Systemakzent und Normaldichte.
Die individuellen Einstellungen werden beim Wechsel der Profile
beibehalten. Die Auswahllisten zeigen unterstützte Werte.
Eine Einstellung mit nur einem wirksamen Wert bleibt ausgeblendet.
Die manuelle Farbauswahl erscheint bei manueller Akzentquelle.
Ein Profilwechsel speichert die ID und erhält die gespeicherten
individuellen Wünsche einschließlich derzeit unwirksamer Werte.

Eine gewählte Navigationsdarstellung bleibt beim Profilwechsel erhalten.
Beide Modi verwenden dieselbe GTK-Auswahl, Aktionen und Seiten.
Der Modus ändert die Sichtbarkeit der Beschriftungen, Ausrichtung und
Seitenleistenbreite. Die ListBox-Header-Funktion ordnet den
bestehenden Zeilen die Gruppen zu. Standard zeigt Browse und My Music,
Kompakt zeigt Trennlinien. Profil- und Fenstergrößenwechsel lassen die
Navigation eingehängt. Adaptiv bleibt für eine spätere Abnahme vorgemerkt.

Für die normale Hauptansicht gilt ein gemeinsames Bedienminimum von
640 × 500 logischen Pixeln. GTK berücksichtigt weiterhin größere natürliche
Mindestmaße der sichtbaren Inhalte. Der Grenzwert gilt unabhängig von
Profil, Navigation und Playergröße. Now Playing hat seine eigene
Größenberechnung. Seitenleiste und Inhaltslisten behalten ihre Scrollflächen.

**Preferences → Appearance → Graphics** speichert den GTK-Renderer
anwendungsweit im geschützten XDG-Profil. Der Neustart übernimmt die Wahl,
und die Zeile **Active renderer** zeigt den Renderer des aktuellen Fensters.
Parameter und Version des Designvertrags bleiben davon unabhängig.
Favorite Tracks verwendet ein gemeinsames virtualisiertes Listenmodell.
Profile gestalten dessen wiederverwendbare Zeilen und behalten die gemeinsamen
Aktionen, Größenparameter und Scrollabstände.
[Rendererwahl und Listeneigenschaften](PHASE-5A-RENDERER-LISTS-CACHE.md)

**Preferences → Appearance → Player size** gilt in allen Profilen und bleibt
bei Profilwechseln erhalten. Die Einstellung wirkt auf Cover und Abstände der
Playerleiste und verwendet dieselben Widgets und Aktionen. Compact
kann auf einer Zeile stehen und bei beengtem Platz umbrechen.
Now Playing verwendet eine eigene Fläche mit adaptivem Cover,
Favoritenzugang und Warteschlangen-Popover.
Die Wiedergabemodi verwenden einen gemeinsamen Menüknopf in Standard,
Compact und Now Playing. Anzeige und Aktionen beziehen sich auf den
bestätigten Zustand des Players. Die Modi gehören zur Warteschlange
des aktiven Kontos, unabhängig von Darstellung und Profil.
[Wiedergabeverhalten](PHASE-4A3.md)

Search Qobuz und Search My Music teilen Sucheingabe, Ergebnisbereiche
und Aktionen, verwenden aber getrennte Suchdaten. Die Bereichsauswahl übernimmt den aktuellen Suchbegriff, während
Ergebnisse und Aktualisierung pro Bereich getrennt bleiben. Der Filter der
aktuellen Ansicht bleibt ein eigenes Eingabefeld in Bibliotheksansichten
und Playlistdetails. Die Hauptkopfzeile startet die gemeinsame Suche mit
dem eingegebenen Begriff. Sichtbare Schaltflächengruppen für Suchbereich
und Kategorien brechen bei kleinem Fenster innerhalb ihrer Hierarchie
um. Die drei Suchmöglichkeiten sind in allen Designs verfügbar. [Bibliothekssuche](PHASE-4A4.md)

Discover verwendet einen gemeinsamen Ansichtsumschalter für Home,
Qobuz Selection und For You. Die drei Scrollflächen bleiben beim
Wechsel in derselben GTK-Hierarchie eingehängt. Frosted
integriert die gemeinsame Discover-Werkzeuggruppe in die Materialfläche
der Bibliothek. Die Klasse `discover-tabs` gestaltet dabei die
GTK-Tab-Auswahl mit Akzentlinie und der vorhandenen Bewegungsdauer.
Original und Classic zeigen die gemeinsame Werkzeuggruppe im
Inhaltsbereich in ihrer jeweiligen Designsprache. For You platziert
die Genre-Schaltfläche und ihren Popover im zugehörigen Kopfbereich.
Die CSS-Bereichs-IDs `discover-home`, `discover-selection` und
`discover-for-you` sowie Reihen wie `discover-favorite-albums`,
`discover-editorial-playlists` und `discover-similar-artists` können
für eine spätere Layoutvorschau verwendet werden. Die Auswahl der
Genres ist eine geschützte Kontoeinstellung außerhalb des Designvertrags.
[Phase 4B](PHASE-4B.md#discover-feinschliff-und-playlist-übersicht)

### Gemeinsame Rollen nach Frosted Fusion 1.2

Funktionsmodelle, Aktionen, Zugänglichkeit und persistente Einstellungen
gehören zur GTK-Funktionsschicht. Die Auswahl der Layoutvariante liegt
bei den typisierten Profilbeschreibungen. Layouts können vorhandene
Widgets einbinden und veröffentlichen semantische Klassen für Werkzeugzeilen,
aktive Bereiche, Karten, Texte und Materialflächen. Die native
Höhen-für-Breiten-Messung der Discover-Tabs verwendet dieselben Kinder in
beiden Zeilenvarianten. Der aktive Scrollbereich liefert den Zustand
`scrolled-tools` unabhängig von der Farbe oder Unschärfe des Materials.

Die Glasprofile beziehen Maße, Typorollen, Akzentmischungen und
Glaswerte aus `appearance/glass-tokens.css`. Gemeinsame Komponenten
verwenden `appearance/glass-components.css`. Das sind interne Gestaltungswerte,
keine Freigabe beliebiger CSS-Eingaben. Ein separater Editor kann später
unterstützte Werte und Layoutvarianten auswählen. Manga und validierte
Community-Designs können dieselben semantischen Rollen und Aktionen mit
eigenen typisierten Präsentationsvarianten verwenden.
[Referenzabgleich und native Grenzen](FROSTED-FUSION-CONSOLIDATION.md)

Fusion 1.1 (Profil-ID `frosted-fusion`, Revision 3) wählt den
nativen Fensterkopf über `HeaderLayout::Fusion` und den regulären
Player über `PlayerComposition::Console`. Beide Presenter setzen
vorhandene Bedienelemente in eigene Layouts ein. Bei der Dockvariante
`AdaptiveDock` ändern sich nur Allokation und Sichtbarkeit von
Beschriftungen. `FillViewport` bleibt die typisierte automatische
Discover-Regel. Eine feste Maximalbreite begrenzt die redaktionelle
Inhaltsfläche auf sehr breiten Ausgaben. Fenstergröße und Abspielstatus
ändern keine Profilparameter.

Die CSS-Klasse `glass-family` kennzeichnet gemeinsame Material-
und Bewegungsfähigkeiten. Frosted und Fusion besitzen getrennte
Profilklassen. Fusion verwendet einen eigenen Style für die
Kommandoleiste, die Referenzseite und den Player. Gemeinsame Material-
und Komponentenregeln bedienen unter anderem Bibliothek, Detailseiten,
Dialoge und Now Playing. Technische Eigenschaften dürfen über
gemeinsame Fähigkeiten abgefragt werden. Die Profil-ID bleibt für
die Auswahl und Persistenz vorgesehen.

Ein expliziter Profil- oder Bühnenwechsel setzt die vorhandenen
Controls in die passende Hierarchie ein. Adaptive Breiten und
Playergrößen benötigen innerhalb der Fusion-Komposition keine
Umhängung. Routen, Datenanforderungen und Scrollanpassungen gehören
weiterhin den vorhandenen Seiten. Aktivierte Glasflächen verwenden
den Renderer-Fallback und die für beide Profile gespeicherten
Bewegungs- und Glaspräferenzen.
Beim regulären Player reserviert die Fusion-Komposition eine mittlere
Spalte für Transport und Zeitleiste. Discover verwendet den adaptiven
GTK-Layout-Manager für Titel, Tabs und Kontextaktion. Die bestehenden
Slots für Modelle, Aktionen und Größenpräferenzen bleiben gültig.
[Entwicklungsbericht Fusion 1.1](FROSTED-FUSION-1.1.md)

Revision 4 ergänzt gemeinsame Fusion-Rollen für Leseflächen, Fokus,
Auswahl, Primäraktionen, Menüs und Dialoge. Die intern eingebetteten
Werte in `fusion-surfaces.css` verwenden dieselben Akzent-, Kontrast-
und Unschärfeparameter wie Fensterkopf und Player. GTK bindet die
Suchwerkzeuge in Fusion an den angehefteten Suchkopf. Reiter,
Filterzustand und vorhandene Ergebnisansichten werden dabei
wiederverwendet. Playlistbanner behalten ihre Bildproportionen und
beginnen in Fusion an der Textkante. Standardplayer und Kompaktplayer
behalten getrennte Lautstärkezugänge.

Die Wiedergabebühne verwendet die bestehende Grundfläche mit ihrem
Farbwinkel und der optionalen Rotation. Fusion mischt eine weichgezeichnete
Covertextur seitlich in diese Grundfläche. Die Textur ist unabhängig vom
Winkel und wird beim Profil- und Coverwechsel neu aufgelöst. Die bestehenden
Queue-, Fokus- und Ausblendregeln gelten weiterhin. Die Profilkennung und
die Version des Designvertrags bleiben kompatibel.
[Ganzheitliche Fertigstellung](FROSTED-FUSION-COMPLETION.md)

## CSS und Layout-Erweiterungen

Der gemeinsame CSS-Provider lädt `ui/appearance.css` einmal. Der
Profilprovider lädt beim Profilwechsel das eingebettete Stylesheet des
gewählten Profils. Für Classic ist dies `ui/appearance/plasma.css`
unter `.plasma-style`. Ein separater Akzentprovider
aktualisiert nur `--accent-bg-color` und `--accent-fg-color`, wenn sich die
wirksame Akzentfarbe ändert. Der kontrastierende Vordergrund und die
vorhandene Cover-Farbprobe bleiben erhalten.

| Anknüpfungspunkt | Verwendung in v1 |
| --- | --- |
| `--qobine-tile-margin`, `--qobine-tile-padding`, `--qobine-cover-size` | Gemeinsame Gestaltung der Bibliothekskacheln. Normal und Kompakt überschreiben Werte innerhalb des Profilbereichs. |
| `--qobine-user-album-size`, `--qobine-track-row-height`, `--qobine-track-inset`, `--qobine-track-cover-size` | Persönliche Größen überschreiben die Automatik. Die typisierten Presets ändern nur CSS-Klassen am Fenster. |
| `.track-row-content`, `.track-list-cover` | Gemeinsame Zeile und quadratische Coverfläche. Mehrzeiliger Text und größere Covers tragen zum Platzbedarf bei. |
| `.library-tile`, `.library-cover`, `.now-playing-view`, `.player-bar`, `.player-cover`, `.player-primary`, `.player-quality`, `.player-timeline` | Definierte Gestaltungsbereiche vorhandener Widgets. |
| `.discover-playlist-artwork` | Gleich große Fläche für redaktionelle Playlistbilder in Discover. Die Bilddarstellung erhält das Seitenverhältnis. |
| `.compact`, `.amoled`, `.glass-on`, `.native-glass`, `.motion-*` | Wirksame Optionen am Fenster. Glass On ohne Native Glass verwendet die Materialüberblendung als Fallback. |
| `NavigationLayout` | `Sidebar` verwendet die reguläre Seitenleiste. `Dock` begrenzt die Höhe auf den natürlichen Bedarf, richtet die Fläche am oberen Inhaltsrand aus und nutzt bei knappem Platz dieselbe Scrollfläche. In Frosted liegen die allgemeinen Aktionen in Preferences. Standard und Compact regeln davon unabhängig die Beschriftung. |
| `CollectionLayout` | `Tiles` verwendet die gemeinsamen Kacheln. `Gallery` schaltet die sichtbaren GridView-Zellen der Künstler- und Playlistbibliothek auf Porträts bzw. horizontale Karten um. Filter-, Sortier- und Aktivierungsmodelle bleiben beim Profilwechsel eingebunden. Albumgrößen gelten in beiden Varianten, Discover-Banner haben einen eigenen Darstellungsvertrag. |
| `PlayerLayout` | Die Zeitleiste kann inline, unter der kompletten Leiste oder innerhalb der zentralen Transportgruppe liegen. Floating verwendet die verfügbare Breite mit Seitenabstand und ausgeglichenen Seitengruppen für den Standardtransport. In Now Playing teilen sich Cover und Text mit GTK-Umbruch den Platz. Ein expliziter Ansichtswechsel kann gemeinsame Bedienelemente umhängen. Beim Resize bleiben sie eingebunden. |
| `IconSet` | Die Workspace- und Playerdeskriptoren wählen symbolische Icons passend zur Rolle. Frosted verwendet ein in GResource eingebettetes Set und für weitere Aktionen die GTK-Icons. |
| `WorkspaceLayout.header` | `HeaderLayout::Page` ist der Standard für Original und Classic. `Editorial` wählt in Frosted eine fensterbreite `.editorial-header` mit nativer Fenstersteuerung oberhalb beider Spalten. Die vorhandenen Suchfelder wechseln zwischen Seitenkopf und globalem Stack. Bibliotheksüberschrift und lokale Werkzeuge teilen sich eine adaptive Gruppe. Discover ordnet Titel, Tabs und Kontextaktionen anhand der vorhandenen Breite an. |
| `.design-page-title`, `.design-header-tools`, `.search-tools` | Seitentitel und lokale Werkzeuge im Inhaltsbereich. Suchbereich, Erklärung und Kategorien bleiben beim Suchergebnis. |
| `.design-detail-hero`, `.design-detail-cover`, `.design-detail-metadata`, `.detail-wide` | Objektart, Cover, Metadaten und Aktionen bilden eine Einheit. Ab 680 sp **Inhaltsbreite** erhält der Kopf mehr Platz für Motiv und Typografie. Der lokale Breakpoint ändert eine CSS-Klasse. Ab 890 sp kann die Albummetadatenspalte mit vorhandenen Werten sichtbar werden. Beide Spalten teilen sich die Scrollfläche. |
| `.fusion-detail-pinned`, `.fusion-detail-sticky` | Fusion kann den großen Detailkopf beim Scrollen durch einen fixierten kompakten Presenter ersetzen. Der Scrollbereich behält das Maß des großen Kopfs. Die Leiste bindet Name, Bild, Wiedergabe und Menü an dieselben Daten und Aktionen. Die Playlist-Suche behält ihren Toolbar-Slot. |
| `.glass-scroll`, `.glass-top-toolbar`, `.design-header-surface`, `.player-toolbar-view`, `.player-bar` | Gemessene Leistenhöhen halten die Scroll-Endpunkte frei. Der Filter liegt auf der lokalen Materialfläche und dem Player. |
| `.album-facts`, `.detail-columns`, `.now-playing-footer` | Metadaten und Titelliste nebeneinander sowie eine gemeinsame untere Steuerfläche für Now Playing. Der reguläre Player und Now Playing verwenden dieselben Transport-, Zeitleisten- und Ausgabe-Widgets. |
| `.player-controls`, `.player-primary`, `.player-selected`, `.player-metadata-link` | Playerleiste und Now Playing mischen die wirksame Akzentfarbe in dasselbe abgestufte Material. Aktive Schaltflächen, Regler und Fokusindikatoren verwenden eigene Mischungen mit der Material- bzw. Vordergrundfarbe. Metadatenlinks bilden einen eigenen typografischen Bereich. |
| `.appearance-preferences`, `.plasma-preferences`, `.plasma-app-menu` | Material für die vorhandenen GTK-/Libadwaita-Preferences und App-Menüs. Einstellungsmodell, Aktionen und Fokus bleiben in den nativen Steuerelementen. |

Reduced animiert Materialänderungen in 110 ms. Normal und Enhanced
ergänzen 155 bzw. 220 ms lange CSS-Übergänge sowie kurze Fades für
Navigation, Wiedergabesymbole und Now Playing. Interaktive Kacheln und
Bedienelemente behalten ihre Allokation. Kopf- und Playeraktionen animieren
Material und Symbole beim Hover und Drücken. Das Einstellungszahnrad dreht
sich beim Hover, der Zurück-Pfeil in Now Playing rückt seitlich und
Play/Pause blendet die betroffene Schaltfläche ein.
`gtk-enable-animations=false` und `gtk-interface-reduced-motion=reduce`
schalten Frosteds zusätzliche Animationen vollständig ab. Zeitgesteuerte
Übergänge werden beim Ausblenden oder Abschalten beendet. Die getroffenen
Einstellungen bleiben gespeichert. Material, Bewegung und Icons sind
Anknüpfungspunkte für den späteren Layout-Editor.

Die Schnittstelle bleibt bei v1. Die typisierte Kopfanordnung gehört zum
Profil. Die profilübergreifende Schließoption steht separat als optionaler
Schlüssel `[General] quit-on-close` in `appearance.ini`. Beim
Navigieren wechselt der Stack zwischen Sucheinstieg, Katalog und My Music.
Die globale Suche ist auf 410 logische Pixel begrenzt. Die Fensterleiste
liegt außerhalb der Scrollfläche und braucht keinen eigenen Blur.
Bei Glass On filtert GTK innerhalb der lokalen Werkzeugfläche auch die
Zwischenräume. Discover behält die Filter in seinen Abschnitten. Der
Renderer-Fallback verwendet eine deckende lokale Fläche. Dock,
Bibliothekskarten, Detailköpfe und Dialoge verwenden die Materialfarben
ohne eigenen Backdrop-Filter. Now Playing verwendet die begrenzte,
maskierte Textur des aktuellen Covers. Zwei asymmetrische Verläufe
blenden die weichgezeichnete Querformattextur in den Fenstergrund ein.
Die Textur wird bei Bedarf ereignisbasiert erzeugt und beim Verlassen
der Ansicht oder bei Glass Off freigegeben. Glass Off verwendet regulär
getrennte Scroll- und Bedienbereiche mit der Frosted-Geometrie. Leistenhöhe
und Rendererwahl sind Laufzeitwerte und keine gespeicherten Designparameter.

Lauftext bewegt sich nach der Lesepause mit sanftem Rücklauf zur
Ausgangsposition. Das Tempo von 34 logischen Pixeln pro Sekunde für den
Hinlauf, der Faktor 1,4 für die durchschnittliche Rücklaufgeschwindigkeit
und die Pausen sind Laufzeitparameter. Die Einstellung `metadata-scroll`
bleibt kompatibel.

Frosteds gemeinsame Fläche `design-backdrop` verwendet eine
statisch geditherte, begrenzte Textur mit gegenüberliegenden Cover-
und Akzentfarben. Der gespeicherte Hintergrundfarbwinkel dreht
beide Bereiche. AMOLED mischt beide Farben schwächer ein.
Hauptansicht und Now Playing verwenden dieselbe Textur. Die
weichgezeichnete Covertextur bildet eine zusätzliche Ebene.
Glass Off zeigt die neutrale Grundfarbe.

Die Rotation transformiert ein gemeinsames, quadratisches GSK-Texturbild
mit derselben Farbprojektion. Winkel und Skalierung ändern sich beim
Zeichnen. Eine feststehende Fensterbegrenzung schneidet die Überzeichnung
an den Kanten ab. Minimierte und ausgeblendete Fenster pausieren die
Frame-Callbacks. Reduzierte Bewegung und ausgeschaltete Effekte verwenden
die jeweilige statische Darstellung.

Die Beschriftung der Qualitätsauswahl in Playerleiste und Now Playing
zeigt denselben bestätigten Grenzwert wie Preferences und kennzeichnet
bekannte Daten des lokalen Streams separat. Im Popup stehen zusätzlich
Katalogqualität und der Status der Ausgabeinformationen. Diese Werte betreffen das
Wiedergabemodell und gehören nicht zu den Designparametern.
Min, Mid und Max stehen für MP3, CD Lossless und Hi-Res bis 192 kHz.
Die individuelle 96-kHz-Grenze ist unter **Playback → Advanced audio**
einstellbar und wird in der Qualitätsanzeige entsprechend gekennzeichnet.

In Frosted Now Playing bleibt die Bühnenbreite an das ganze Fenster
gebunden. Die Floating Queue belegt ihren eigenen Bereich. Bei wenig
Platz werden erst die Metadatenbreite und der Spaltenabstand angepasst.
Der Platz für die Queue bleibt bis zum Ende ihrer Schließanimation
reserviert. Der Player bleibt unabhängig davon zentriert. Die Pfeile in
Discover nutzen die GTK-Allokationen der Karten als Scrollziele, mit
einem kurzen Übergang bei Normal oder Enhanced und aktiver
Systemanimation. In Frosted folgt die Pfeilgruppe direkt auf den
Kategorietitel. Am Listenende hat vollständige Erreichbarkeit Vorrang
vor einer links bündigen Karte. Beide Verhaltensweisen sind Laufzeitlogik
und ergänzen keine neuen gespeicherten Designparameter.

Stabile Bereichs-IDs für die spätere Vorschau sind die Klassen
`design-workspace` für die Hauptfläche, `design-navigation` und
`design-toolbar` für Navigation und Werkzeugleisten, `design-library` für
den Bibliotheksinhalt, `design-detail-hero` für Detailköpfe, `player-bar`
für den normalen Player, `now-playing-view` für Now Playing sowie
`design-now-playing-transport` und `design-now-playing-actions` für dessen
Funktionsflächen. `design-backdrop`, `design-toolbar-actions`,
`gallery-portrait`, `gallery-playlist`, `player-control-group`,
`player-output-group` und `media-track-row` benennen die ergänzten
Gestaltungsbereiche. Die Klassen adressieren produktive Widgets.
Der spätere Editor kann die Bereichs-IDs zu typisierten Einstellungen
zuordnen. Relevante Anpassungsparameter stehen in der Roadmap zu 5B.

Weitere Profile können andere geprüfte Layoutwerte und CSS-Token verwenden.
Neue Layoutplätze werden in den gemeinsamen Widgets umgesetzt und in der
Schnittstelle dokumentiert. Die adaptiven Größenregeln, Fokusreihenfolge
und Aktionen bleiben Aufgabe der Anwendung.

Gemeinsame Aktionen, Modelle und Komponenten können künftig in
unterschiedlichen Profilanordnungen erscheinen. Als Erweiterung kommen
typisierte Layoutplätze für Hintergrund, Bedienung und Vordergrund infrage.
Zulässige Überlagerungen, Maskierungen und Größenvarianten müssen
Eingabedurchlässigkeit der Dekoration, sichtbaren Fokus, Lesbarkeit und
vorhersehbare Mindestgrößen erhalten. Die technische Machbarkeit und die
Auswirkungen auf die Versionierung werden vor einem zusätzlichen
Schnittstellenvertrag geprüft. [Manga-Konzept](DESIGN-MANGA-CONCEPT.md)

### Frosted-Proportionen und Material

`frosted.css` definiert die gemeinsamen Abstände (4, 8, 12 und 16
logische Pixel), Radien, Textrollen, Akzenttönungen und Konturen.
`frosted.rs` enthält Maße für GTK-Container, etwa Dockbreite,
Detailcovergrenze und Standardplayer. Die v1-Profil- und
Einstellungsstruktur gilt weiter. Individuelle Größenpräferenzen haben
Vorrang vor der automatischen Frosted-Zeilenhöhe. Breite und Höhe
des Players ergeben sich aus den vorhandenen Gruppen und der Allokation
des Fensters.

Die Verläufe der Grundfläche verwenden Cover- und Akzentfarbe mit
begrenztem Anteil. Glasintensität steuert die Materialparameter und die
Bühnenmaske. Die vorhandenen Regler für Glas und Animationen gelten
weiter. Der Layout-Editor kann später getrennte Werte für
Background intensity und Accent influence anbieten.

### Immersive Now Playing

Das Frosted-Spielerprofil verwendet eine zentrierte, größenbegrenzte
untere Leiste mit getrennten Bereichen für Lautstärke, Transport und
Ausgabe. Das Material reagiert auf Bedienzustände unabhängig von
Größe und Position. Die vorhandenen Fenster- und Profilaktionen
wählen die Bühne. Die bisherigen Controls und PlaybackModes bleiben
die gemeinsame Quelle für Wiedergabezustand und Aktionen.

Die Bühne verwendet gleich breite Spalten für Cover und Metadaten.
Die Coverhöhe bestimmt die vertikal zentrierte Zeile zwischen Kopf
und Player. Der Text beginnt mit einem definierten Abstand zum
Coveranfang. Ein eigener GTK-Scrollbereich hält auch lange Metadaten
erreichbar. Die
Floating Queue reserviert beim Öffnen ihre Zielbreite neben der Bühne
und gibt sie am Ende des Schließens frei. Die Textbreite bleibt
während des Slides stabil.
Die Allokation nutzt zuerst freien Platz neben der begrenzten Bühne
und reduziert dann den Versatz oder die Bühnenbreite bis zur
überschneidungsfreien Grenze. Der Player hat seine eigene Zeile. Scrollen und Resize behalten die
Widget-Hierarchie bei. Bei explizitem Wechsel zur Frosted-Bühne
verwendet die Queue dieselbe ListView wie der Popover. Ein Titelwechsel
aktualisiert die Wiedergabemarkierung anhand der Queue-ID im bestehenden
Modell. Scrollposition, Auswahl und Fokus bleiben erhalten.

Hover, Tastaturfokus, aktive Bedienung und Anheftung bestimmen die
Darstellung. GTK-Controller unterscheiden Zeiger- und Tastatureingaben.
Nach einem Mausklick gespeicherter Widget-Fokus hält die Fläche
erst bei erneuter Tastaturbedienung offen. Eine explizite
Queue-Schließung unterdrückt erneutes Hover bis zum Verlassen des
Bereichs. Die Queue-Zustände sind flüchtig. Eigene Einstellungsschlüssel
sind dafür unnötig. Renderer ohne Backdrop-Filter verwenden deckendes
Material. Das GTK-Flag `:backdrop` lässt die Renderer-Auswahl bestehen.

Die Grenzen für Dock, Listenpane, Bühne, Cover und Queue stehen in
`frosted.rs`. Die Listenbegrenzung gilt in Frosted für Favorite Tracks
und Queue samt Seitenkopf und Werkzeugen. Das Dock verwendet die
Allokation des Navigationsbereichs. Der Bühnen-Breakpoint verwendet
die verfügbare logische Breite und Höhe. Die Bedienelemente behalten
die bestehenden Schrift- und Systemskalierungsregeln.

### Eigenständiger Layout-Editor

Der visuelle Layout-Editor ist als eigenständige Anwendung für die
Bearbeitung und Vorschau vorgesehen. Qobine Plasma verarbeitet,
validiert und rendert kompatible Design- und Layoutdefinitionen.
Der interne GTK-Layoutvertrag beschreibt die verwendeten Parameter
und Größenregeln. Die Vorschau soll diese Grenzen und Materialzustände
an synthetischen Beispielen abbilden. Deckende Renderer-Fallbacks,
feste Anker und Erreichbarkeit von Bedienelementen bleiben verbindlich.
Die Typen und zulässigen Bereiche werden gemeinsam für Editor und
Anwendung abgestimmt. Das externe Dateiformat wird separat festgelegt.

## Grenzen für zukünftige Community-Designs

Der Import und das Paketformat folgen in Phase 7 nach Frosted und Manga. Die obigen Angaben beschreiben
den internen Vertrag, den dann ein eigener Validator aus einem
deklarativen Paket erzeugen kann. Die Laufzeit erhält nur geprüfte Profile,
CSS und gezielt gebundene Ressourcen. Für den späteren Import gelten
folgende Grenzen.

- Zulässig sind deklarative Metadaten, freigegebene Farb- und Größenwerte,
  geprüfte Layoutoptionen und gebundene Grafikplätze. Ausführbare Dateien,
  Skripte, Bibliotheken, Widgets und Registrierung von App-Aktionen sind ausgeschlossen.
- Externes CSS braucht eine Beschränkung auf dokumentierte Selektoren und
  Eigenschaften. Erlaubte Regeln werden geprüft oder aus typisierten
  Werten erzeugt. Ein erfolgreicher GTK-Parse reicht als Validierung nicht
  aus. Externe URLs, `@import`, beliebige `url()`-Ausdrücke und Zugriffe
  auf lokale Dateien sind ausgeschlossen.
- Grafiken stammen aus einer begrenzten Paketliste und werden unter einem
  eigenen Ressourcennamensraum registriert. Zulässige Grafikformate und
  deren Grenzen werden vor der Freigabe festgelegt. Aktive SVG-Inhalte,
  externe Referenzen und eingebettete Skripte sind ausgeschlossen.
- Paketgröße, entpackte Gesamtgröße, Dateianzahl, Einzeldateigröße,
  Bildmaße, CSS-Regeln und zulässige Designparameter erhalten feste
  Obergrenzen. Pfade müssen relativ sein. Pfadtraversalen, absolute Pfade,
  Links, mehrdeutige Namen und Sonderdateien werden abgewiesen.
- Das Paket hat keinen Zugang zu Netzwerk, Schlüsselspeicher, Profil,
  Datenbank oder Benutzerdateien. Fehler, inkompatible Versionen und
  Ressourcenüberschreitungen lassen die sichere integrierte Ansicht
  verfügbar. Aktivierung erfolgt erst nach vollständiger Prüfung.
