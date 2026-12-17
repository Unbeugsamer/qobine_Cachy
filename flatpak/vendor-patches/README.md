# Prüfgesicherte Cargo-Quellen für den Flatpak-Build

Diese drei unveränderten Quellarchive stammen aus der öffentlichen
crates.io-Registry. Sie enthalten die Lizenztexte des jeweiligen Projekts.
`Cargo.lock` und `cargo-sources.json` enthalten dieselben SHA-256-Prüfsummen.
Der GitHub-Runner meldete beim Abruf von Build-Quellen nach den RustSec-Updates
HTTP 404. Für diese drei aktualisierten Pakete verwendet Flatpak Builder deshalb
lokale Archivpfade.

| Paket | Ursprüngliche Quelle |
| --- | --- |
| cookie 0.18.3 | [crates.io-Archiv](https://static.crates.io/crates/cookie/cookie-0.18.3.crate) |
| form_urlencoded 1.2.3 | [crates.io-Archiv](https://static.crates.io/crates/form_urlencoded/form_urlencoded-1.2.3.crate) |
| url 2.5.9 | [crates.io-Archiv](https://static.crates.io/crates/url/url-2.5.9.crate) |

Beim Erneuern von `cargo-sources.json` dürfen die lokalen Einträge nach
erfolgreich nachgewiesenem Download im GitHub-Runner auf Registry-URLs
zurückgestellt werden. Solange die Einträge lokal bleiben, die Archive
gegen die Lockdatei prüfen. Nach einem Versionswechsel nicht mehr
referenzierte Archive entfernen.
