# Phase 2 · Bilder, Suche und KDE Plasma

Entwicklungsstand auf `codex/cachy-gtk-modernization` in
[PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1). App-ID und
Profil bleiben bei `io.github.unbeugsamer.QobinePlasma` und
`qobine-plasma`. Die Warteschlange, das Streaming und seine Berichterstattung
verwenden weiterhin die gemeinsamen Player-Aktionen.

## 1 · Bildabruf und Cache

Der bisherige GIO-HTTP-Pfad setzte auf KDE-Systemen GVfs voraus. Die
GTK-Bildaufrufe verwenden jetzt eine gemeinsame, von der Qobuz-Sitzung
getrennte reqwest-Instanz. Sie sendet keine Qobuz-Header, Cookies oder
Referrer. URL-Benutzerinformationen werden abgewiesen, HTTPS-Zertifikate
normal geprüft und Weiterleitungen auf HTTPS begrenzt. URLs und
HTTP-Fehlermeldungen aus dem Bildtransport erscheinen nicht im Log.
Alte HTTP-Bildadressen werden auf HTTPS angehoben. Ein ausschließlich
per HTTP erreichbarer Server liefert daher einen Platzhalter.

| Grenze | Verhalten |
| --- | --- |
| Vier parallele Abruf- und Dekodieraufgaben | Gleiche Bilder teilen die laufende Anforderung. Dekodierung und Dateizugriffe laufen außerhalb von GTK. |
| 5 Sekunden Verbindungsaufbau, 15 Sekunden pro HTTP-Anforderung | Die Größenprüfung greift auch beim gestückelten Transfer. |
| 8 MiB komprimierte Daten, maximal 4096 Pixel je Kante | JPEG, PNG, WebP und GIF werden geprüft. GTK erhält höchstens 1024 Pixel je Kante. |
| 48 MiB gewichteter Texturcache, 96 MiB und 1024 Dateien auf der Festplatte | Der Bildcache verwendet Hash-Dateinamen, private Standardrechte unter Unix und atomare Schreibvorgänge. Bereits sichtbare GTK-Texturen zählen zusätzlich zur Cachegrenze. |

Beschädigte oder fehlende Bilder lassen den Platzhalter stehen. Beim nächsten
Anfordern ist ein neuer Versuch möglich. Beim Entfernen eines Bild-Widgets
oder Wechsel eines Titels wird sein Auftrag abgebrochen. Die Cover-Farbprobe
nutzt dieselben Texturen. Das Flatpak hat keine GVfs-Freigabe mehr.

Betroffene Dateien sind `gtk-module/src/ui/artwork.rs`, `ui.rs`,
`ui/appearance.rs`, `gtk-module/Cargo.toml`, `Cargo.lock` und
`io.github.unbeugsamer.QobinePlasma.json`.

## 2 · Globale Suche und Bibliotheksfilter

**Search** ist im gemeinsamen GTK-Navigationsbereich und im Inhaltskopf
beschriftet. **Ctrl+K** erreicht die globale Suche auch von einer Detailseite
oder aus dem Vollbildplayer. Die gemeinsame Suchseite lässt sich in künftigen
Designprofilen ohne eigene Kataloglogik weiterverwenden. Die vorhandene
Katalogschnittstelle liefert bis zu 20 Treffer pro Kategorie. Alben,
Künstler und Playlists behalten ihre Detailansichten. Titeltreffer nutzen
die vorhandenen Wiedergabe- und Menüaktionen. Nicht verfügbare Titel sind
nicht direkt abspielbar.

Die Seite wartet nach einer Eingabe 350 Millisekunden und begrenzt die
Kataloganfrage auf 15 Sekunden. Neue Eingaben brechen laufende Anfragen ab.
Eine Revisionsprüfung schützt vor verspäteten Antworten. Leere Treffer,
Ladezustand und Netzwerkfehler werden angezeigt. Netzwerkfehler bieten
einen erneuten Versuch. Die gemeinsame Katalogsuche liest die Benutzer-ID
aus ihrem bereits gehaltenen Client. Eine zweite Lesesperre hätte bei
einem gleichzeitig wartenden Schreibzugriff die Suche blockieren können.
**Ctrl+F** öffnet auf Bibliotheksseiten den lokalen Filter. Die Suche in
favorisierten Titeln schließt Albumtitel ein. Der Filter bleibt je
Bibliotheksseite während der Sitzung erhalten.

Betroffene Dateien sind `gtk-module/src/ui/search_page.rs`, `ui/app_shell.rs`,
`ui/favorite_tracks_page.rs`, `ui/grid_page.rs`, `ui/appearance.rs` und
`gtk-module/src/lib.rs`. Die Sperrkorrektur steht in
`player-module/src/client.rs`.

## 3 · Desktopintegration und Kompatibilität

MPRIS stellt für die vorhandene Fork-ID die Aktion `Raise` bereit. GTK
führt sie auf dem Hauptkontext aus und zeigt ein vorhandenes Fenster wieder
an. Wiederholte D-Bus-Anforderungen füllen höchstens einen Platz im Kanal.
Fällt MPRIS aus, läuft der GTK-Player weiter. Der bisherige Mediaplayerpfad
der anderen Frontends verwendet weiter seine bestehende MPRIS-Variante.

Das Flatpak fordert über die Standardschnittstelle
`org.freedesktop.portal.Inhibit` während Wiedergabe und Puffern eine
Standby- und Leerlaufsperre an. Die D-Bus-Aufrufe laufen asynchron und sind
auf fünf Sekunden begrenzt. Beim Pausieren wird die Anforderung geschlossen.
Die Sperre hängt vom Portal-Backend und der gewählten Desktop-Richtlinie ab.
Native Installationen behalten ihren bisherigen Inhibitor. Für alle
Flatpak-Änderungen waren keine zusätzlichen Sandbox-Freigaben erforderlich.
Die Einstellungen verwenden ein gängiges Anwendungssymbol. Fehlt dem
Symbolthema das Optionssymbol, wird eine Textschaltfläche angezeigt.

Betroffene Dateien sind `mpris-module/src/lib.rs` und im GTK-Modul
`src/lib.rs`, `src/main.rs`, `src/playback_inhibit.rs`, `src/ui.rs` und
`src/ui/app_shell.rs`.

## Prüfergebnisse

| Teilaufgabe | Bestanden |
| --- | --- |
| Bildabruf | Sechs GTK-Tests nach der Umstellung. Darunter URL-Prüfung, Antwortgrößenlimit, ungültige bzw. zu große Bilder, Persistenz und Aufräumen des Caches. Die ursprünglichen Akzent- und Abbruchprüfungen bleiben enthalten. |
| Suche | Neun GTK-Tests mit synthetischen Daten. Sie prüfen Kategorien, veraltete Suchrevisionen, den Albumfilter und die direkte Track-Aktion aus einer angezeigten Trefferliste. |
| Desktopintegration | Neun GTK-Tests unter Xvfb/X11 und dieselben neun unter Weston/Wayland mit GNOME SDK 50. Die GTK-Programmdatei baut offline im SDK. 46 Linux-Workspace-Tests einschließlich MPRIS sowie drei Qobuz-Client-Unit-Tests haben bestanden. Rust-Formatprüfung, Clippy für Linux und GTK, Workflow-Syntax und Desktop-/AppStream-Validierung haben bestanden. |

Ein lokales x86_64-Bundle mit der im SDK gebauten Programmdatei ließ sich
installieren und deinstallieren. Exportierte Desktopdatei und Symbol,
dynamische Bibliotheken, der begrenzte MPRIS-Busname sowie die getrennten
Profile wurden geprüft. Der reguläre Actions-Lauf baut das Release-Profil
aus dem Manifest.

Die erste SDK-Kompilierung des Bildteils hatte zwei nicht passende
Hilfs-APIs. Beide Aufrufe wurden korrigiert und der SDK-Build wiederholt.
Eine zusätzliche strenge GTK-Clippy-Prüfung fand implizite Größenumwandlungen
und einige unnötige Kopien in der Darstellungslogik. Sie wurden korrigiert.
Ein synthetischer D-Bus-Portaltest bestätigte die Anfrage beim Puffern
und Schließen nach Pause und bei Ende der Statusübertragung.
Der Headless-Durchlauf hatte keinen Plasma-Portal- oder Accessibility-Dienst.

### Offen für den Praxistest

- Frisches Test-Flatpak auf KDE Plasma mit Wayland ohne Host-GVfs starten.
  Reale Cover, Offline-/Online-Wechsel, schnelle Titelsprünge und dynamische
  Akzentfarben prüfen. In einer großen Bibliothek CPU, GPU und RSS messen.
- Mit einem Qobuz-Konto globale und lokale Suche, Favoriten, Playlists und
  Warteschlange testen. Kurzbefehle auch bei schmalem Fenster und in beiden
  vorhandenen Erscheinungsbildern bedienen.
- MPRIS-`Raise`, Medientasten, PipeWire-Ausgabe, Systemfarben, 100/125/150 %
  Skalierung, Dateiauswahl, Standby und Wiederaufwachen auf einem echten
  Plasma-Desktop prüfen. Hardware und Plasma-Portal stehen in der
  Testumgebung nicht bereit. Der Weston-Test ersetzt diese Abnahme nicht.

Das x86_64-Paket steht im jeweiligen erfolgreichen Workflowlauf als
`qobine-plasma-test-x86_64` bereit. Frühere Bundles derselben App-ID können
für einen Rollback erneut installiert werden. Anleitung und Paketquellen
sind in der [Installationsanleitung](../gtk-module/README.md#testversion-auf-linux-installieren)
und den [PR-Prüfungen](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks) verlinkt.

Die bekannten [SQLite- und Disconnect-Risiken](../gtk-module/QA.md#sicherheit-und-rechte)
sind Gegenstand der separat freizugebenden Phase 3.
