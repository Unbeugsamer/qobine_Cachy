# Phase 5A · Zwischenprüfung und Stabilisierung

Ausgangspunkt war `ef57101abc946f59739e1c564adf473940b59762`, lokal und
im Draft-PR #1 identisch. Der Vergleich mit `c984e224` auf `main` und
mit den bisherigen Phasenberichten diente zur Auswahl der geprüften
Pfade. Die Zwischenprüfung ergänzt die spätere Produktabnahme in Phase 9.

## Befunde und Korrekturen

| Schwere | Beobachtung und Ursache | Änderung und Nachweis |
| --- | --- | --- |
| Sicherheitsrelevant | RustSec meldet drei Befunde für `serde_json` 1.0.154. Das Paket wird auch im GTK-Build verwendet. Die Befunde betreffen Stacküberlauf beim Einlesen bestimmter JSON-Strukturen, fehlerhafte Validierung von `RawValue` und undefiniertes Verhalten bei booleschen Map-Schlüsseln. | Nur `serde_json` auf 1.0.157 aktualisiert. `Cargo.lock` und beide Flatpak-Quelllisteneinträge enthalten die verifizierte Archivprüfsumme. Der Audit danach meldet keine bekannten Schwachstellen in der Lockdatei. |
| Mittel | MPRIS `SetPosition` ignorierte die übermittelte Track-ID und behandelte negative Positionen als positive. Ein verspäteter Seek konnte dadurch den aktuell laufenden Titel versetzen. Die Lautstärkeschnittstelle akzeptierte nicht endliche Werte. | ID und Positionsgrenzen prüfen, Mikrosekunden erhalten, Lautstärke auf den unterstützten Bereich begrenzen und nicht endliche Werte ablehnen. Der vorhandene MPRIS-Test simuliert eine alte ID, negative und zu große Positionen, einen gültigen Seek sowie NaN. [MPRIS-Implementierung](../mpris-module/src/lib.rs) |
| Mittel | Mehrere GTK-Favoritenabrufe konnten gleichzeitig laufen. Ihre Ergebnisse und ihr Ladezustand wurden ohne Zuordnung zum neuesten Abruf angewendet. | GTK bricht den vorherigen Abruf bei neuem Laden und bei Abmeldung ab. Fehlermeldungen im Protokoll verwenden einen festen Text. [Bibliotheksabruf](../gtk-module/src/ui/app_shell.rs) |
| Niedrig | Der untere Randverlauf hatte am Eintritt bereits 14 Prozent Deckkraft und war ab 57 Prozent der Leistenhöhe vollständig deckend. Die Materialschatten der oberen Leisten verstärkten die Trennlinie. Die globale Glasfläche füllte auch die freie Breite neben der Suche. | Der untere Verlauf beginnt transparent, steigt in mehreren Stufen und erreicht am Fensterrand die Grundfarbe. Oben tragen nur Suche, Aktionsgruppe und Fensterknöpfe Material. Die Kopfzeile bleibt als native Fenster-Zugfläche erhalten. Die Seitenwerkzeuge erhalten Innenkanten. Pixeltests vermessen die Unschärfe jeweils direkt an der tatsächlichen Fläche, prüfen gerundete Grenzen und prüfen die Scroll-Endpunkte. [Frosted-CSS](../gtk-module/src/ui/appearance/frosted.css) |
| Niedrig | Der breite CSS-Selektor für Playerbuttons gestaltete auch Album- und Interpretenlinks. Bei Änderungen der Queue wurden die Untertitel jedes Mal neu aufgebaut. | Die Metadatenlinks erhalten eine eigene, rahmenlose Darstellung mit sichtbarem Tastaturfokus. Unveränderte Links bleiben beim Aktualisieren der Warteschlange eingebunden. Namen ohne Detail-ID können als Text angezeigt werden. [Player](../gtk-module/src/ui/now_playing_bar.rs) |

## Lauftext im Frosted-Player

**Preferences → Appearance → Glass and motion → Scroll long metadata**
bietet **Off**, **Once** und **Repeat**. Once gilt für ältere und neue
Profile ohne gespeicherten Wert. Abgeschnittene Titel und sichtbare
Album- und Interpretenangaben bewegen sich nach 1,4 Sekunden mit 34
logischen Pixeln pro Sekunde. Das Ende bleibt 1,5 Sekunden sichtbar.
Repeat wartet nach der Rückkehr zur Ausgangsposition weitere zehn
Sekunden. Hover löst in Once und Repeat einen Durchlauf aus. Reduced,
Motion Off und deaktivierte oder reduzierte Systemanimationen sperren
die Bewegung. Vollständige Texte und Now Playing behalten ihre
statische Darstellung. Der jeweilige Playlistkontext bleibt erreichbar.

Das GTK-Label behält Text, Tooltip und Allokation. Während des Laufs
zeichnet ein geclippter GTK-Snapshot ein Pango-Layout. Warteschleifen
verwenden einzelne GLib-Timer. Ein Frame-Callback läuft nur während
der Bewegung. Medienwechsel, Größenänderungen und Unmap brechen den
Lauf ab. Positionsupdates lösen keinen Neustart aus. Album- und
Künstleraktionen behalten ihre bisherigen Ziele. [Metadaten-Widget](../gtk-module/src/ui/now_playing_bar/metadata.rs)

## Geprüfte Pfade und offene Punkte

- **Phase 1 und Paketierung.** App-ID, XDG-Namensraum, MPRIS-Busname,
  Flatpak-Finish-Argumente und SQLite-Migrationspfad wurden mit den
  früheren Berichten verglichen. Die Testpaketierung behält den isolierten
  Profilpfad und ihre bisherigen Rechte. [Flatpak-Manifest](../io.github.unbeugsamer.QobinePlasma.json)
- **Phasen 2 und 4A.4 · Bibliothek, Suche und Netzwerk.** Katalogsuche
  prüft Anfragegeneration und Abbruch. My Music unterscheidet vollständige
  und partielle Ergebnisse sowie Konto- und Playliständerungen. Bildabrufe
  laufen über einen separaten HTTPS-Client ohne Kontocookies und Referer,
  mit Zeit-, Parallelitäts- und Transfergrenzen. Der dekodierte Speicher-
  und Festplatten-Cache sind begrenzt. Die normalen Bibliotheksansichten
  verwenden weiterhin die geerbte erste Favoriten-/Playlist-Antwort.
  Bei großen Konten kann diese Ansicht Teilmengen anzeigen. Eine eigene
  Anbindung der paginierten Antworten einschließlich sichtbarer
  Vollständigkeitsanzeige braucht gezielte Funktionsabnahme. [Bibliotheksclient](../player-module/src/client.rs) · [My Music](../gtk-module/src/ui/search_page/library.rs) · [Bilder](../gtk-module/src/ui/artwork.rs)
- **Phase 3 · Konto und Datenschutz.** Geprüft wurden Speicherwahl,
  verschlüsselte und atomar geschriebene Portaldatensätze, Secret-Service-
  Zugriffe, Link- und Eigentümerprüfung, SQLite-Klartexttrigger, Logout und
  Trennung der Qobuz-, Cover- und Disconnect-Clients. Disconnect v2 lässt
  keine Weiterleitungen zu und verwendet die reguläre TLS-Prüfung.
  Historische Profile bleiben separat. Die Grenzen bei OAuth-State und
  PKCE sowie die Kompatibilität zum alten Disconnect-Protokoll gelten
  wie dokumentiert. Ein realer Wallet-, Anbieter- und Netzwerktest bleibt
  Teil der praktischen Abnahme. [Sicherheitskonzept](SECURITY-CONCEPT.md)
- **Phase 4A.3 · Wiedergabe.** Warteschlangen-IDs, Durchläufe mit doppelten
  Titeln, Repeat, Volume und MPRIS wurden an den gemeinsamen Controls und
  am Player verglichen. Der vollständige Playlistabruf erhält die
  bisherige Wiedergabe bei Fehler oder Abbruch. Der eindeutige MPRIS-Pfad
  bezeichnet weiterhin den Katalogtitel. Zwei Vorkommen derselben
  Titel-ID lassen sich dadurch auf D-Bus nicht als getrennte Positionen
  adressieren. Eine mögliche Umstellung auf Queue-IDs braucht eine
  gesonderte Prüfung mit KDE und anderen MPRIS-Clients.
  [Warteschlange](../controls-module/src/tracklist.rs) · [Wiedergabe](../player-module/src/player.rs)
- **Phasen 4A.1–4A.5 und 5A · GTK.** Geprüft wurden Remapping und
  Weak-Referenzen der Fensterbeobachter, die Pfade für Standard/Compact,
  Now Playing und Profilwechsel sowie die Bindungen von Such- und
  Detailaktionen. Der Lauftext hält die Labels und Hit-Flächen an ihrer
  Stelle. Software-Renderer eignen sich für Regressionen. Praktisch
  offen bleiben KWin, künstlich hohe DPI, reale Gerätewechsel und
  Hardwaremessungen bei längerer Wiedergabe. [GTK-QA](../gtk-module/QA.md)

## Abhängigkeiten und Systemgrenzen

Audit am 12. Dezember 2026 mit 759 Lockdatei-Abhängigkeiten und
[RustSec `9af89d8`](https://github.com/RustSec/advisory-db/commit/9af89d8dc6de67777f9d58b78106c8add835ea2b).
Behoben sind [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649),
[RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650) und
[RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659).
Die Reichweite der einzelnen Parserpfade in Qobuz wurde ohne Live-Daten
bewertet. Eine ausnutzbare Eingabe wurde in dieser Prüfung nicht nachgewiesen.
Die fünf unveränderten Wartungshinweise zu `chrono`, `paste`, `zbus_names`,
`zvariant` und `zvariant_derive` haben die bereits dokumentierten Rollen
im Workspace. Es wurden keine Hinweise ausgeblendet. [Phase 3F.2](PHASE-3F2.md#rustsec-und-laufzeit)

Der lokale GNOME-50-SDK meldete GTK 4.22.4, Libadwaita 1.9.3, WebKitGTK
2.54.0 und GLib 2.88.3. Die GNOME-50-Quellliste nennt inzwischen WebKitGTK
2.54.4. Der installierte Stand und der Upstream-Stand wurden getrennt
geprüft. Für den Einsatz ist eine aktualisierte Laufzeit wichtig.
RustSec erfasst diese Systembibliotheken ebenso wenig wie Host-Portale,
Kernel und Treiber. [GNOME-50-Quellliste](https://gitlab.gnome.org/GNOME/gnome-build-meta/-/blob/gnome-50/elements/sdk/webkitgtk.inc)

Der npm-Audit der optionalen Web-Werkzeuge meldet zehn betroffene
Entwicklungsabhängigkeiten, davon neun moderat und eine kritisch.
`cross-spawn` 7.0.6 betrifft hier Windows-Aufrufe aus der Node-Toolchain.
`npm audit --omit=dev` meldete null Befunde. Die Werkzeuge gehören
außerhalb des Linux-Auslieferungspfads des Plasma-Flatpaks zur
geerbten Web-Entwicklung. Den kleinen `cross-spawn`-Pfad ab 7.1.1 und
die Abhängigkeiten des PWA-Generators beim nächsten gezielten
Toolchain-Update prüfen. Der automatische Vorschlag für den Generator
wäre ein Hauptversions-Downgrade. [Windows-Advisory](https://github.com/advisories/GHSA-ghv9-86vm-4v8m)

## Prüfnachweise

- 67 Workspace-Tests und zwölf Qobuz-Unit-Tests bestanden lokal.
  Der separat ausgeführte Disconnect-Test bestand mit lokalem
  Testserver und eigener CA. Er prüfte REST, SSE, Gruppen- und
  Schlüsselwechsel, abgelehntes HTTP, Zertifikatsprüfung und
  redigierte Fehler.
- GTK mit aktivem AT-SPI prüft die Profile, die Größenwechsel bis
  640 × 500, Shader-Ersatz, die Suche, Metadaten und den Stillstand.
  Der Resize-Test registriert null Root-Wechsel. Der Lauftexttest
  prüft das Erreichen des Textendes und den Rücksprung in Once. Die
  Prüfung der unteren Kante vergleicht dieselben Pixel vor und nach
  Austausch der Cover. So zählt das Cairo-Dithering der statischen
  Randfläche nicht als durchscheinendes Cover.
- Formatprüfung und produktives Clippy mit `-D warnings` liefen
  erfolgreich. Die zusätzliche Workspace-Prüfung mit `--all-targets`
  meldete in `controls-module` sechs Fehler aus Testcode. Sie betreffen
  gezielte `unreachable!`-Kontrollen und Assertions in Testfunktionen,
  die `Result` zurückgeben. Die Lints bleiben aktiv.
  Der entsprechende GTK-Testtarget-Lauf meldete unter anderem direkte
  Indizes, `unwrap` und Testassertionen. Die produktive GTK-Prüfung bestand.
- Das lokal gebaute x86_64-Prüfbundle startete offline mit frischem und
  mit aktualisiertem synthetischem Profil. SQLite meldete 3.54.0.
  Ein Integritätstest für beide Datenbanken sowie Prüfsummen für
  die Konfiguration und die beiden verschlüsselten Datensätze bestanden.
- Die CI rendert in der Benutzerinstallation des aktuellen x86_64-
  Test-Flatpaks mit synthetischen Inhalten. Das separate visuelle Artefakt
  umfasst drei PNGs und einen kurzen Lauftextclip. Die installierte App
  wird außerdem auf ihre eingebundene SQLite-Version geprüft.
  [CI und Testpakete im Draft-PR](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
