# Qobine Plasma · Manga-Layoutkonzept

## Referenzen und Recherchegrenzen

Recherchestand 30. November 2026.

Für Phase 6 sind **Dandadan** (inklusive der genannten Bildreferenz
`Manga_Ref_Dandadan.png`), **Demon Slayer**, **My Hero Academia** und
**Fullmetal Alchemist** als Vergleichspunkte vorgesehen. Die Bildreferenz
lag im Arbeitsbereich nicht vor. Die offiziellen VIZ- und MANGA-Plus-Seiten
sowie der versuchte Clip-Studio-Fachartikel waren aus der Arbeitsumgebung
nicht abrufbar. Eine belastbare Zuordnung einzelner Techniken zu diesen
Werken bleibt der späteren Sichtprüfung vorbehalten.
[Dandadan](https://www.viz.com/shonenjump/chapters/dandadan) ·
[Demon Slayer](https://www.viz.com/shonenjump/chapters/demon-slayer-kimetsu-no-yaiba) ·
[My Hero Academia](https://www.viz.com/shonenjump/chapters/my-hero-academia) ·
[Fullmetal Alchemist](https://www.viz.com/fullmetal-alchemist) ·
[MANGA Plus](https://mangaplus.shueisha.co.jp/titles/100171) ·
[Clip Studio Tips](https://tips.clip-studio.com/en-us/articles/5938)

Die öffentlich lesbare Manga109-Dokumentation beschreibt
Panelrahmen, Figuren und Sprechblasen als getrennt erfasste Elemente.
Damit lassen sich Panelgeometrie, Vordergrund und Text getrennt
untersuchen. Der Bild- und Annotationsdatensatz erfordert einen
beantragten Zugang. Für dieses Konzept wurden weder Manga-Seiten
heruntergeladen noch Bildressourcen übernommen.
[Manga109 API](https://github.com/manga109/manga109api)

## Übertragung auf eine interaktive Oberfläche

- **Panelkomposition.** Eine große ungerahmte Medienfläche, unterschiedlich
  proportionierte rechteckige und asymmetrische Nebenpanels und
  ein kleiner eingeschobener Statusbereich können eine eindeutige Hierarchie
  bilden. Weißraum trennt Funktionen. Dekorative Rahmen markieren Gruppen,
  während die Tastaturreihenfolge der Bedienaufgabe folgt.
- **Overframes und Panelbrüche.** Ein Cover kann einen Rahmen überragen
  und zwei benachbarte Konturen unterbrechen. Ein deckendes Vordergrundelement
  oder eine Maske kann Rahmenenden gezielt ausblenden. Überlagerte Panels und
  Bedienelemente brauchen reservierte Flächen, damit Fokus, Text und
  Klickbereiche auch bei langen Titeln und hoher Skalierung sichtbar bleiben.
  Ein schräger Rahmen allein erzeugt diese Ebenenwirkung kaum.
- **Text und Tonwerte.** Helle und dunkle Varianten können Tuschekontraste,
  vereinzelte Halftones, Rasterpunkte, Schraffuren oder Speedlines als
  ruhige Hintergrundtexturen einsetzen. Expressive Überschriften setzen
  Akzente. Lesbare Bibliothekszeilen, deutliche Fokuszustände und
  optionale Sprechblasen für kurze Hinweise oder Tooltips bleiben
  unabhängig davon verwendbar. Ein einzelner Akzent kann Auswahl oder
  Wiedergabe markieren.
- **Größenvarianten.** Eine breite Fassung kann mehrere Panelgrenzen
  überlagern. Eine kompakte Fassung kann ähnliche Gewichtung mit
  eingeschobenen Flächen und weniger Überlagerung bewahren. Individuelle
  Cover- und Zeilengrößen, kleine Fenster und Skalierung bestimmen die
  nutzbare Fläche. Die gemeinsame feste Navigation und die Wiedergabeaktionen
  bleiben unabhängig von der visuellen Komposition.

## GTK und spätere Schnittstelle

- **GtkOverlay.** Ein Hauptkind bestimmt die Grundfläche. Position, Clipping
  und Beitrag von Overlay-Kindern zur Messung sind getrennt steuerbar.
  Ein dekorativer Widget-Layer kann das Picking über `can-target=false`
  ausschließen. Ein Overlay misst keine voneinander abhängigen
  Panelgrößen automatisch. Die Mindestmaße und die Sichtbarkeit der
  Fokusumrisse müssen am echten Layout geprüft werden.
  [GTK 4.22.4 · GtkOverlay](https://github.com/GNOME/gtk/blob/4.22.4/gtk/gtkoverlay.c)
- **GtkLayoutManager.** Eine eigene Mess- und Allokationsregel wäre bei
  voneinander abhängigen Größen oder gestaffelten Layoutvarianten sinnvoll.
  Sie erhöht den Aufwand für Skalierung, Fokus und wiederholte Größenwechsel.
  Schon bei kleinen Fenstern kommen eingebaute GTK-/Libadwaita-Container
  mit regulären Mindestgrößen infrage. Die Playerleiste nutzt bereits
  AdwWrapBox. [GTK 4.22.4 · GtkLayoutManager](https://github.com/GNOME/gtk/blob/4.22.4/gtk/gtklayoutmanager.c) ·
  [Libadwaita 1.9.3 · AdwWrapBox](https://github.com/GNOME/libadwaita/blob/1.9.3/src/adw-wrap-box.c)
- **GSK und Ressourcen.** Masken und grafische Ebenen können Konturen
  unterbrechen, ohne interaktive Widgets abzudecken. Erzeugung bei
  Coverwechsel oder geänderter Größe, begrenzter Cache und eine statische
  Variante ohne Effekte sind mögliche Vorgaben. GPU-/Software-Rendering,
  Performance und HiDPI brauchen eine gesonderte Prüfung.
  [GTK 4.22.4 · GSK-Renderknoten](https://github.com/GNOME/gtk/blob/4.22.4/gsk/gskrendernodeimpl.c)

Bei der späteren Erweiterung der Designschnittstelle lassen sich
Hintergrund-, Bedien- und Vordergrundplätze, Ebenenreihenfolge und begrenzte
Maskenoptionen als deklarative Fähigkeiten beschreiben. Das Programm besitzt
weiterhin Aktionen, Fokus, Zugriff auf Daten und alle Widget-Instanzen.
Externe Designs erhalten höchstens geprüfte Layoutwerte, CSS und gebündelte
Grafiken innerhalb der bestehenden Größen- und Pfadgrenzen. Auswahl einer
Technik und Implementierung folgen den jeweils freigegebenen Designphasen.
[Designschnittstelle v1](DESIGN-INTERFACE.md)

## Coverfilter

Graustufen, Halftone und Palettenabbildung könnten lokal als begrenzte
Darstellungsoperation auf vorhandenen Cover-Texturen berechnet werden. Zu
prüfen sind Qualität, Latenz, Speicherkosten, Cache-Grenzen, Software-Rendering
und die Wiederverwendung beim Größenwechsel. Das Original bleibt erhalten.
Bearbeitete Cover werden ausschließlich angezeigt und weder gespeichert,
exportiert noch weiterverbreitet.

Urheberrecht und Qobuz-Nutzungsbedingungen sind separat zu bewerten.
Die Qobuz-Website war aus der Arbeitsumgebung nicht abrufbar. Bis die
Zulässigkeit geklärt ist, werden solche Filter nicht freigegeben.
[Qobuz](https://www.qobuz.com/)
