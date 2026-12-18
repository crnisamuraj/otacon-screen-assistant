# Arhitektura

Otacon je jedan desktop proces. Qt Quick vodi prozor na glavnoj niti. Rust koristi Tokio za procesni I/O i D-Bus. CXX-Qt vraća događaje na Qt nit preko reda QObject-a.

| Modul | Ugovor |
|---|---|
| qml/Main.qml | Bira odredište, sakriva prozor pre regiona, prikazuje pregled i parcijalni odgovor, čuva korisnički izbor i referencu razgovora u Qt Settings. |
| src/bridge.rs | Prima korisničke akcije i upravlja jednim aktivnim zahtevom, posedovanjem snimka i signalom prekida. |
| src/capture.rs | Pokreće posebnu instancu Spectacle-a za tačno označeni region, vraća snimak ili otkazivanje, upravlja privatnim privremenim direktorijumom. |
| src/shortcuts.rs | Registruje identitet aplikacije, vezuje akciju i prati aktiviranje i promene kombinacije za sopstvenu portal sesiju. |
| src/codex.rs | Razmenjuje JSON poruke preko stdio, proverava identitet i efektivne dozvole, kreira/nastavlja thread, pridružuje odgovor thread-u i turn-u i prekida aktivni zahtev. |
| src/desktop.rs, src/native.h | Validira lokalni chat link, kopira PNG preko Qt clipboarda i aktivira desktop unos. Korisnik potvrđuje konačno odredište u ChatGPT-u. |

Codexov životni ciklus je povezivanje → provera profila → start ili resume → multimodalni turn → delovi odgovora → ishod. Svaki turn dobija svoj App Server proces, oslobođen i pri grešci. Za Desktop su stanja pregled → slika na clipboardu → zahtev za otvaranje desktop aplikacije. Svaki adapter zadržava semantiku svog protokola. Qt Settings je dovoljan za jednu zapamćenu rutu po odredištu. Mapiranja više aplikacija i njihova migracija su sledeća faza.

Referentni ugovori su [Codex App Server](https://developers.openai.com/codex/app-server/), [ChatGPT Desktop deep links](https://learn.chatgpt.com/docs/app/commands), [XDG GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html) i [CXX-Qt](https://kdab.github.io/cxx-qt/book/).
