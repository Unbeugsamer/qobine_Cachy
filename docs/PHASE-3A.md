# Phase 3A · Qobuz-Kontobereich

**Qobuz Account** ist im Anwendungsmenü, über **Ctrl+Shift+A** und in
der Bibliothek ohne aktive Anmeldung erreichbar. Der Dialog zeigt den
Status und die passende Aktion. Nach einem Abbruch, einem Fehler beim
Laden oder einem fehlgeschlagenen Codeaustausch ist ein erneuter Versuch
möglich. Während eines Versuchs wird das vorhandene Fenster angezeigt.
Die App bleibt auch erreichbar, wenn die Qobuz-Anmeldeparameter beim
Start gerade nicht geladen werden können.

Nach erfolgreichem Speichern wird die laufende Sitzung aktualisiert.
Bibliothek und Entdecken laden neu. **Sign out and quit** löscht die
lokale Anmeldung in SQLite und beendet anschließend wie bisher den
Player, damit die nächste Anmeldung in einem frischen Prozess startet.
Die übrigen Daten im Profil bleiben erhalten. Der Status im Kontodialog
spiegelt die lokal vorhandene Sitzung wider.

GTK verwendet pro Versuch eine temporäre WebKit-Sitzung. Der
Loopback-Rücksprung wird über die Navigationsentscheidung abgefangen.
Die Oberfläche verwendet wie das übrige GTK-Frontend englische Meldungen
ohne URL, Codes, Antwortdaten oder
Token. Die bestehende SQLite-Speicherung und das Qobuz-Protokoll gelten
weiter. Die vorgeschlagenen Änderungen stehen im [Sicherheitskonzept](SECURITY-CONCEPT.md).

## Prüfung

- Je 11 GTK-Tests unter Xvfb/X11 und Weston/Wayland mit GNOME SDK 50
  bestanden. Synthetisch geprüft wurden Fensterabbruch und Neuöffnung,
  Doppelklickschutz, veraltete Fensterereignisse, Fehler- und
  Schaltflächenzustände sowie das Parsen des OAuth-Rücksprungs.
- GTK-Programmdatei im GNOME SDK 50 gebaut. GTK-Clippy mit allen Targets
  und `-D warnings`, Rust-Formatprüfung, 46 Linux-Workspace-Tests und
  drei Qobuz-Unit-Tests bestanden.
- Eine erste GTK-Kompilierung meldete einen Typfehler beim Fenster-Builder.
  Nach der Korrektur wurden Build und Regressionstests erneut ausgeführt.
- Offen ist der Praxistest mit realem Qobuz-Konto unter Plasma. Dazu zählen
  Anmeldung einschließlich möglicher Anbieter- und MFA-Abläufe,
  Bibliotheksaktualisierung mit realen Daten und Abmelden mit anschließendem
  Neustart. Die Tests verwenden keine echten Zugangsdaten.

Das Testpaket erscheint in den
[Prüfungen von PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
als `qobine-plasma-test-x86_64`.
