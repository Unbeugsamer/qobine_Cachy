# Changelog

## 0.1.0-alpha.1 · Phase 1 · 2026-11-28

Entwicklungsstand für Test-Flatpaks.

- Qobine Plasma erhält den Programmdateinamen `qobine-plasma`, die
  Flatpak-ID `io.github.unbeugsamer.QobinePlasma`, ein eigenes vorläufiges
  SVG-Symbol und einen eigenen Desktop- und MPRIS-Eintrag.
- Datenbank, Konfiguration und Standardcache verwenden das neue Profil.
  Darstellungseinstellungen aus Qobine Cachy können optional und ohne
  Überschreiben eines bestehenden Plasma-Profils übernommen werden.
- CI erzeugt Artefakte mit Plasma-Namen. Das Veröffentlichen eines stabilen
  Releases erfordert eine manuell bestätigte Ausführung auf einem Versionstag.
- Projektbeschreibung, Roadmap, Entwicklungsregeln und Upstream-Vergleich
  dokumentieren den Fork als Linux-Anwendung für KDE Plasma.

## Vorläufer · Qobine Cachy

- Adaptives GTK-Layout, Wiedergabeleiste, Vollbild und Erscheinungsbild.
- Getrennte Qobine-Cachy-App-ID und Profilpfade, erste x86_64-Test-Flatpaks.
- QA-Korrekturen für Coverabruf, Authentifizierungsdiagnosen und Disconnect.

Die frühere Phasenübersicht und die Build-Historie liegen in
[PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1).
Die Versionsgeschichte des Ausgangsprojekts liegt in den
[Upstream-Releases](https://github.com/SofusA/qobine/releases).
