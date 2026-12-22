# Entwicklungsregeln für Qobine Plasma

## Auftrag und Projektgrenzen

- Prüfe zu Beginn den Git-Stand, bestehende Änderungen, `ROADMAP.md`, diese Datei und die betroffene Dokumentation.
- Arbeite innerhalb der ausdrücklich freigegebenen Phase. Teile größere Änderungen in unabhängig prüfbare Aufgaben auf. Beginne keine weitere Phase ohne Freigabe.
- Verwende derzeit das Repository `Unbeugsamer/qobine_Cachy`, den Branch `codex/cachy-gtk-modernization` und PR #1. Eine Repository-Umbenennung, weitere PRs, Merges oder stabile Releases erfordern eine Freigabe. Respektiere Branch-Schutzregeln.
- Qobine Plasma ist ein unabhängiger Linux-Fork für KDE Plasma und Wayland. KDE Plasma unter Wayland ist die primäre Entwicklungs- und
  Testplattform. CachyOS ist die Praxisreferenz. Halte die Bereitstellung
  distributionsübergreifend und erhalte die X11-Kompatibilität nach
  Möglichkeit. Andere Linux-Desktops können funktionieren. Windows und
  macOS gehören außerhalb der Plasma-Zielplattformen zum geerbten Bestand. Behalte Rust, GTK4 und Libadwaita sowie die Lizenz und Upstream-Attributionen bei.

## Implementierung

- Erhalte die vorhandenen Funktionen und ihre normalen Einstiegspunkte. Halte frontend-spezifische Änderungen möglichst im GTK-Modul und übernimm bestehende Komponenten, Modelle und APIs.
- Ändere Audioengine, Streamingqualität, Authentifizierung und Qobuz-Kommunikation nur bei technischer Notwendigkeit. Die Streaming-Berichterstattung zur Künstlervergütung muss erhalten bleiben. Vermeide unnötige Abhängigkeiten und ungeprüfte Upstream-Merges.
- Gemeinsame Anwendungslogik, Datenmodelle, Aktionen und sinnvoll wiederverwendbare Komponenten bilden die Grundlage aller Designprofile. Designprofile dürfen eigenständige visuelle Komponenten, Layoutstrukturen, Symbolressourcen, Materialien und Animationen besitzen. Eine gemeinsame visuelle Widget-Geometrie ist nicht verpflichtend. Verwende unterstützte GTK-/GSK-Funktionen und eigene oder entsprechend lizenzierte Grafiken. Berücksichtige Kontrast, Tastaturbedienung, Skalierung und geringe CPU-, GPU- und Speicherlast.
- Der Stand der Frosted-Konsolidierung bleibt die Referenz für das Profil `frosted`. Für das separate Profil `frosted-fusion` gilt die vom Nutzer bereitgestellte Originaldatei `Qobine-Frosted-1.2.html` als verbindliches visuelles Ziel. Frühere Frosted-Abnahmen begrenzen die Fusion-Geometrie nicht. Die Anwendung bleibt nativ und verwendet ihre bestehenden Funktionen und Sicherheitsmechanismen.
- Bewerte Frosted und andere anspruchsvolle Profile auf einem zeitgemäßen Mittelklasse-PC mit Hardwarebeschleunigung. Ein moderater zusätzlicher CPU-, GPU- und Speicherbedarf für hochwertige Glasflächen, Unschärfe, Überlagerungen und kurze Animationen ist akzeptabel. Nutze geeignete GTK-/GSK-Funktionen. Einzelne Software-Rendering-Messungen liefern Hinweise für die Regressionsprüfung. Entscheidungen über die Darstellungsqualität brauchen eine Bewertung auf der Referenzhardware.
- Priorisiere geringe dauerhafte Last bei der Wiedergabe und im Stillstand, flüssige Bedienung, stabile Audioausgabe und kontrollierte Freigabe von Ressourcen. Führe Berechnungen und Animationen ereignisbasiert aus. Erhalte Original und Classic sowie abschaltbare Glas- und Animationseffekte als ressourcenschonende Optionen. Erfülle die Sicherheits-, Datenschutz- und Stabilitätsvorgaben in jeder Darstellung.
- Gib eine unvollständige Lösung nicht als fertige Funktion aus. Behebe festgestellte Fehler, bevor du den davon abhängigen Entwicklungsschritt beginnst.

## Datenschutz und Sicherheit

- Halte Zugangsdaten, Token, Sitzungsschlüssel und persönliche Benutzerdaten aus Repository, Artefakten und Protokollen heraus. Verwende synthetische Testdaten.
- Erhalte TLS-Zertifikatsprüfung, Prüfsummen und die engstmöglichen Flatpak-Berechtigungen. Ergänze keine Telemetrie oder Tracking-Funktionen.
- Gestalte Sicherheit und Datenschutz von Anfang an mit geringsten Rechten, ausfallsicherer Ablehnung und mehreren Schutzschichten. Verwende etablierte kryptografische Bibliotheken und halte Schlüssel getrennt von verschlüsselten Daten. Speichere Passwörter, Token und Sitzungsschlüssel niemals dauerhaft im Klartext. Prüfe bekannte Schwachstellen der Abhängigkeiten und der Laufzeit regelmäßig.
- Plane dauerhaft geschützte Anmeldung als Standard. Stelle eine vorhandene Sitzung nach Neustart oder regulärem Update ohne erneute Eingabe wieder her, sofern der Schlüsselspeicher entsperrt und das Token gültig ist. Automatische Token-Erneuerung setzt dokumentierte Anbieterunterstützung voraus.
- Halte Status und Fehler des Schlüsselspeichers im Kontobereich sichtbar. Ermögliche einen erneuten Versuch nach Entsperrung. Bei fehlender Wallet gibt es keinen Klartext-Fallback. Eine freiwillige flüchtige Anmeldung braucht separate Freigabe und muss alle dauerhaften Geheimnispfade ausschließen.
- Trenne Datenpfade, App-ID und Desktop-Integration von Qobine und dem früheren Qobine Cachy. Migrationen sind optional. Überschreibe oder lösche keine bestehenden Benutzerprofile automatisch.
- Verwende für reguläres Qobine Plasma die App-ID `io.github.unbeugsamer.QobinePlasma` und den dauerhaften XDG-Namensraum `qobine-plasma-protected`. Das GTK-Profil öffnet ausschließlich geschützte Speicherpfade. Frühere Alpha-Profile werden weder automatisch migriert noch gelöscht. Erhalte bei regulären Updates den Schlüssel- und Profilnamensraum. Prüfe Datenbanksperren und Schemaänderungen mit synthetischen frischen und vorhandenen Profilen.
- Dokumentiere Sicherheitsbefunde und Risiken. Stoppe bei grundlegenden Architektur- oder Sicherheitsproblemen und erläutere die tragfähigen Optionen. Stimme größere sicherheitsrelevante Architekturänderungen und Protokolländerungen vor der Umsetzung ab.

## Prüfung und Übergabe

- Reguläre CI umfasst Linux x86_64, Linux aarch64 und Flatpak. Erhalte
  GTK-Display-Regressionstests unter X11 und headless Wayland mit aktivem
  AT-SPI. Das Entfernen anderer Plattformen aus der regulären Matrix
  ist unabhängig von der Pflege des plattformübergreifenden Upstream-Codes.
- Prüfe nach jeder Änderung die Auswirkungen auf bestehendes Verhalten. Führe passende Regressionstests und relevante Build-Prüfungen aus. Halte Ergebnisse, Fehlversuche und nicht praktisch ausgeführte Prüfungen getrennt fest.
- Begrenze visuelle Nachweise auf die tatsächlich geänderten Bereiche. Wähle wenige repräsentative Aufnahmen aus dem installierten Test-Flatpak. Ergänze einen kurzen Clip bei relevanten Animationsänderungen und weitere Aufnahmen bei konkretem technischem Bedarf. Die automatisierten Funktions-, Sicherheits- und Regressionstests behalten ihren Umfang.
- Führe nachvollziehbare, getrennte Commits. Aktualisiere Roadmap, relevante Dokumentation und Versionshistorie. Bewerte den Aufwand anhand von Komplexität, Abhängigkeiten, Fehlerrisiko, Codex-Aufgaben und manueller Abnahme.
- Erstelle nach jeder abgeschlossenen Implementierungsphase ein überprüfbares, separat installierbares x86_64-Test-Flatpak und verlinke das Artefakt. Ein stabiler Release setzt erfolgreiche Praxistests und ausdrückliche Freigabe voraus.
