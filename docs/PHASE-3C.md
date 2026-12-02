# Phase 3C.1 · Wallet-Prototyp

Der Prototyp ist ein separates Kommandozeilenprogramm mit der Flatpak-ID
`io.github.unbeugsamer.QobinePlasma.WalletProbe`. Es öffnet weder den Player
noch dessen SQLite-Datenbank. Alle Einträge gehören ausschließlich zum Test.
Die bestehende Klartextspeicherung im Player bleibt bis zur gesondert
freizugebenden Migration ein offenes Risiko.
Es nimmt keine Geheimnisse als Argument, aus der Umgebung oder von stdin
entgegen. Terminalausgaben enthalten nur Statuscodes und feste Meldungen.

## Vergleich und Empfehlung

| Ansatz | Schutz und Komfort | Verfügbarkeit, Rechte und Aufwand |
| --- | --- | --- |
| Secret Service nativ, über libsecret | Einen direkt abgelegten Kontoeintrag kann ein entsperrter Systemdienst ohne zusätzliche Anmeldung lesen. Einzelne logische Datensätze lassen sich getrennt löschen. Betrieb und Schutz hängen vom Desktop-Dienst ab. | Freedesktop-Schnittstelle, für KDE mit passendem KWallet-Secret-Service-Dienst. Der Prototyp benötigt Python, PyGObject und das Secret-1-Typelib von libsecret. Kein GNOME-Daemon erforderlich, wenn KWallet den Dienst bereitstellt. |
| KWallet-spezifisches D-Bus-API | Direkter KDE-Weg mit denselben Wallet-Dialogen. | Zusätzliche Implementierung, Daemon-Versionen und Rechtepfade. Nativ als mögliche Ausweichlösung, falls ein Zielsystem keinen Secret Service bereitstellt. Im Flatpak wäre eine direkte Dienstfreigabe gesondert zu genehmigen. |
| XDG Secret Portal | App-gebundener Schlüssel und kein direkter Zugang zu anderen Wallet-Einträgen. Ein vorhandener Schlüssel kann ohne zusätzliche Passwortabfrage geliefert werden, sofern der Host-Dienst ihn entsperrt hält. | Laufzeit und passendes Host-Backend erforderlich. Das KDE-Desktop-Portal deklariert die Secret-Schnittstelle derzeit nicht. Das Portal reicht einen Schlüssel per Unix-FD durch, bietet aber keinen allgemeinen Tresor für Kontoeinträge. |
| Direkter Secret Service im Flatpak | Könnte direkte Einträge auch im Paket ermöglichen. | Eine D-Bus-Freigabe auf den Host-Dienst würde die Isolation erweitern. Die geprüfte Paketierung verwendet sie nicht. |

**Empfehlung für eine spätere Freigabe.** Nativ zunächst direkte Einträge
über Secret Service erproben. Für kleine Datensätze spart das eine
Verschlüsselungsschicht und ein zusätzliches lokales Schlüssel-/Datenformat.
Für Flatpak zuerst das app-gebundene Portal auf dem Zielsystem verifizieren.
Bei belastbarer Unterstützung braucht der Player dort einen eigenen
AEAD-geschützten Umschlag für die Zugangsdaten, weil das Portal nur einen
Schlüssel liefert. Ein kleines gemeinsames Speicherinterface kann diese
beiden Wege kapseln. Der Prototyp verwendet für den Vergleich allein SHA-256
aus der Python-Standardbibliothek und erzeugt native Testwerte mit
`secrets`. Der Prüfwert eines zufälligen Testwerts ist weder eine Sicherung
noch ein Speicherformat für Qobuz-Zugangsdaten.

Ohne geeignetes Backend bleiben zwei Alternativen zur späteren Entscheidung.
Eine bewusst aktivierte flüchtige Anmeldung bietet Zugriff bis zum Beenden,
erfordert danach jedoch erneutes Anmelden. Sie ist erst tragfähig, wenn
Logout, Tokenwechsel, Connect, Beenden, Fehler, Export, Profile und alle
Schreibpfade nachweislich ohne dauerhafte Geheimnisse arbeiten. Eine eigene
Passphrase-Verschlüsselung wäre distributionsunabhängig, brächte jedoch
regelmäßige Rückfragen und zusätzlichen Wiederherstellungsaufwand. Bis zur
Freigabe einer Alternative gilt bei fehlendem Backend ein sichtbarer,
wiederholbarer Fehlerzustand. Einen Klartextpfad sieht das Konzept nicht vor.

## Ablauf unter CachyOS, KDE Plasma und Wayland

Initialisierung, erneuter Schlüsselabruf und der Wechsel auf einen
neueren WalletProbe-Flatpak-Commit wurden auf CachyOS mit KDE Plasma
und Wayland bestätigt. Der aktuelle [Bericht zu Phase 3D](PHASE-3D.md)
enthält die Abgrenzung zur praktischen Prüfung des regulären Players.

Die [Prüfungen von PR #1](https://github.com/Unbeugsamer/qobine_Cachy/pull/1/checks)
liefern zwei x86_64-Artefakte. Für diesen Test
`qobine-wallet-probe-test-x86_64` herunterladen und entpacken. Die gewöhnliche
Qobine-Plasma-Testversion nutzt weiterhin ihr eigenes Profil.

```sh
flatpak install --user ./qobine-wallet-probe-x86_64.flatpak
flatpak run io.github.unbeugsamer.QobinePlasma.WalletProbe//test initialize
flatpak run io.github.unbeugsamer.QobinePlasma.WalletProbe//test check
```

Ein vorhandener Prüfnachweis wird nie überschrieben. Bei `READY` den
PC oder die Plasma-Sitzung neu starten und `check` erneut ausführen. Für
einen Update-Test ein neueres WalletProbe-Bundle **derselben App-ID**
mit `flatpak install --user --reinstall ./qobine-wallet-probe-x86_64.flatpak`
einspielen. `flatpak info --user --show-commit
io.github.unbeugsamer.QobinePlasma.WalletProbe//test` muss vor und nach dem
Update verschiedene Commits anzeigen. Anschließend erneut `check` ausführen.
Ein wiederholtes Installieren desselben Bundles prüft nur eine Neuinstallation.

Optional den nativen Weg aus dem Checkout testen. Unter CachyOS liefern
`python-gobject` und `libsecret` die benötigten Python-Bindings. Der
entsperrte Default-Schlüsselspeicher muss in derselben Sitzung als Secret
Service verfügbar sein.

```sh
python flatpak/wallet-probe/wallet_probe.py initialize
python flatpak/wallet-probe/wallet_probe.py check
python flatpak/wallet-probe/wallet_probe.py unlock
```

`unlock` ist nativ der ausdrückliche Auftrag, den Systemdialog aufzurufen.
Für die Abnahme die Wallet zuerst über ihre Oberfläche sperren, `check`
erneut starten und danach einen möglichen Entsperrdialog abbrechen. Zum
Prüfen von Schlüsselverlust ausschließlich den synthetischen WalletProbe-
Eintrag löschen und `check` wiederholen. Ein optionales
Portal-Backend kann beim Abruf automatisch einen Ersatzschlüssel erzeugen.
Der lokale Vergleich meldet dann `KEY_LOST` und behält den bisherigen
Nachweis. Die Test-App niemals zum Prüfen von Produktionskonten verwenden.

| Ausgabe | Bedeutung |
| --- | --- |
| `READY`, 0 | Testschlüssel abgerufen und Prüfnachweis erstellt oder bestätigt. Bei `unlock` wurde die Wallet freigegeben. |
| `LOCKED`, 10 | Secret Service hat die Sperre erkannt. |
| `MISSING`, 11 | Der benötigte Dienst, die Schnittstelle, Bibliothek oder Default-Collection fehlt. |
| `CANCELLED`, 12 | Explizite Portal-Stornierung oder nativer Entsperrversuch ohne freigegebene Collection. |
| `READ`, 13 / `WRITE`, 14 | Lese- bzw. Schreibfehler. Ein allgemeiner Portalfehler enthält keinen zuverlässigen Sperrgrund. |
| `KEY_LOST`, 15 / `UNINITIALIZED`, 16 | Der frühere Schlüssel fehlt oder hat sich geändert bzw. es gab noch keinen Prüfnachweis. |
| `IDENTITY`, 17 / `CONTINUATION`, 18 / `PORTAL_UNLOCK`, 19 | Falsche Paket-ID, vom Backend verlangter zusätzlicher Fortsetzungstoken oder im Portal unzulässiger separater Entsperraufruf. Der Prototyp speichert den optionalen undurchsichtigen Token nicht. |

Der Flatpak-Nachweis liegt unter
`~/.var/app/io.github.unbeugsamer.QobinePlasma.WalletProbe/data/`.
Der native Nachweis liegt im XDG-Datenverzeichnis unter der WalletProbe-ID.
Beide enthalten nur Prüfsumme und Sperrdatei. Nach dem Test entfernt
`flatpak uninstall --user --delete-data
io.github.unbeugsamer.QobinePlasma.WalletProbe//test` das separate Paket
und dessen Daten. Ob der Host auch einen Wallet-Schlüssel entfernt,
bestimmt sein Backend. Falls nötig, ausschließlich den Eintrag für die
WalletProbe-ID im System-Schlüsselspeicher entfernen. Der native
Testeintrag heißt **Qobine Plasma WalletProbe (synthetic)**.

## Prüfumfang und Grenzen

- Sechs automatisierte Tests für Zustände, Dateirechte, unveränderten
  Nachweis und GIO-Signal plus Unix-FD am privaten simulierten D-Bus.
  Die fünf dienstunabhängigen Tests laufen auch beim Flatpak-Build.
- Für den ersten lokalen Sandbox-Durchlauf wurde ein Parameterfehler
  am Portaladapter gefunden und korrigiert. Die Wiederholung wurde mit
  installierbaren x86_64-Probe-Bundles durchgeführt. Initialisieren,
  erneutes Prüfen in einem neuen Prozess und Prüfen nach Wechsel auf
  einen anderen Flatpak-Commit gelangen über den simulierten Portalbus.
- Offene Praxisprüfung mit einem tatsächlichen Plasma-Wallet und dem
  produktiven Portal-Backend auf CachyOS. Dazu gehören Entsperrdialog,
  Neustart der Plasma-Sitzung, Wallet-Wechsel und das Einspielen einer
  zweiten Testversion. Der simulierte Bus prüft keine Datenhaltung eines
  echten Wallets. Das optionale Portal-Fortsetzungsverfahren bleibt
  gesondert zu bewerten.
- Zusätzliche Berechtigungen sind im Probe-Manifest leer. Das Paket
  verwendet Python und PyGObject aus dem bestehenden GNOME-50-Runtime-
  Stack. Host-Portal und Wallet werden von der Distribution bereitgestellt.
  Es wurden keine Rust- oder PyPI-Abhängigkeiten ergänzt. Eine Prüfung
  der installierten Host-/Runtime-Paketversionen gegen Advisories gehört
  weiterhin zur Abnahme und wurde hier nicht als vollständiger
  Schwachstellen-Audit durchgeführt.

Lokal reproduzierbar aus `flatpak/wallet-probe`:

```sh
dbus-run-session -- env QOBINE_PROBE_PRIVATE_BUS=1 PYTHONDONTWRITEBYTECODE=1 \
  python3 -m unittest -v wallet_probe_test
```
