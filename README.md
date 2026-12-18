# Otacon Screen Assistant

Otacon uzima region koji označiš na KDE Wayland desktopu. Može da ga pošalje Codexu i prikaže odgovor u Qt Quick prozoru ili da ga pripremi za lepljenje u ChatGPT Desktop.

## Pokretanje

Na razvojnoj mašini pokreni `./build/otacon-screen-assistant`. Za izgradnju iz izvora pokreni `make`. Potrebni su Rust/Cargo, C++ kompajler, Qt 6 Base i Declarative sa Qt Quick Controls, qmake6 i make. Cargo koristi verzije iz Cargo.lock. Ako imaš više instalacija Qt-a, postavi `QMAKE=/usr/bin/qmake6`. Na CachyOS-u je razvoj proveren uz Rust 1.100.0 i Qt 6.12.1.

Za snimanje su potrebni Spectacle i KDE Wayland sesija. Za globalnu prečicu potrebni su portal sa GlobalShortcuts i registrovan Otacon desktop unos. `make launcher` dodaje unos u korisnički meni. Ako već imaš binarni fajl u `build/`, dovoljan je `python3 packaging/install-launcher.py`. Unos pokazuje na ovaj checkout. U aplikaciji pritisni **Poveži prečicu** i potvrdi kombinaciju u KDE dijalogu. Predlog je Ctrl+Alt+O. Stvarna kombinacija se prikazuje u prozoru. Možeš je promeniti u KDE podešavanjima prečica. Dugme **Izaberi region** radi nezavisno od prečice.

Za izradu AppImage, Flatpak i Arch paketa pogledaj [Linux pakovanje](packaging/README.md). Isti Arch recept služi za pacman repozitorijume i AUR.

## Codex

Potreban je prijavljen Codex CLI sa komandom `app-server`. Testirana verzija je 0.167.1. Otacon proverava dozvole i prijavu pre obrade. U odredištu **Codex** izaberi **Probna slika** ili **Izaberi region**, zatim **Pošalji Codexu**. Pitanje je opciono. Izbor regiona počinje kada se Otacon skloni sa ekrana. Esc u selektoru završava izbor. Opcija za automatsko slanje važi za ručno označeni region i odredište Codex.

Svaki sledeći snimak ili dopunsko pitanje ide u prikazani thread. **Novi razgovor** odvaja naredni zahtev. **Prekini** traži prekid aktivnog odgovora. Posle prekida veze proveri razgovor pre ponovnog slanja. Otacon pamti poslednji thread i otisak naloga/radnog prostora. Codex upravlja istorijom razgovora.

## ChatGPT Desktop

Potrebni su desktop unos `chatgpt.desktop` i `gtk-launch` (na Arch Linuxu je u paketu gtk3). Izaberi **ChatGPT Desktop**. Za ciljani lokalni razgovor nalepi njegov link iz komande **Copy chat deep link**, oblika `codex://threads/<uuid>`. Prazno polje znači da razgovor biraš ručno. Izaberi region ili probnu sliku, zatim pritisni **Kopiraj i otvori ChatGPT**. Otacon stavlja sliku na clipboard i poziva instaliranu desktop aplikaciju. Proveri naslov razgovora, nalepi sliku i potvrdi slanje u ChatGPT-u. Otacon prikazuje stanje pripreme priloga. Dostupnost automatskog dodavanja slike u postojeći ChatGPT razgovor ostaje otvorena.

## Provere

- `make check` proverava formatiranje, Clippy i lokalne testove. Qt test koristi pravi Qt Quick prozor i offscreen clipboard, simulirani Spectacle, lažni App Server i zamenu za desktop launcher. Obuhvata region, nastavak, dupli klik, prekid, neuspešnu proveru linka i korektne argumente za pokretanje desktop aplikacije.
- `cargo test --locked live_visual_round_trip -- --ignored` šalje dve veštačke slike preko prijavljenog Codexa u novi probni razgovor. Drugi zahtev nastavlja isti thread posle brisanja prve privremene slike i gašenja prvog App Server procesa. Test proverava sadržaj oba odgovora.
- `cargo test --locked live_portal_session -- --ignored` proverava registraciju identiteta, kreiranje i zatvaranje sesije uz čitanje prečica u aktivnom desktop portalu. Potreban je instaliran desktop unos.
- Za proveru na stvarnom desktopu označi sadržaj na svakom monitoru, ponovi izbor sa Esc, pa proveri povratak iz fullscreen igre. Za ChatGPT Desktop koristi probni razgovor i **Probna slika**. Potvrda pokretanja aplikacije i prikaz priloga u ciljnom razgovoru dva su odvojena ishoda.

### Rezultat prve provere

Na razvojnoj mašini pravi Codex 0.167.1 prepoznao je crveni krug i zatim povezao prethodni snimak sa plavim kvadratom u drugom turn-u istog thread-a. Između zahteva uklonjeni su prvi privremeni fajl i njegovo radno okruženje. Na virtuelnom KWin Wayland desktopu prikazan je Qt Quick prozor i snimljen Spectacle-om. U zasebnoj KDE sesiji portal je sa registrovanim desktop unosom prihvatio identitet aplikacije i otvorio i zatvorio GlobalShortcuts sesiju. Pritisak dodeljene prečice iz igre, fizički izbor regiona i pojavljivanje priloga u konkretnom ChatGPT razgovoru zahtevaju korisničku proveru.

## Uklanjanje

Zatvori aplikaciju. Ako si instalirao korisnički launcher, ukloni `io.otacon.ScreenAssistant.desktop` iz `$XDG_DATA_HOME/applications` (podrazumevano `~/.local/share/applications`). Izgrađeni fajl je u `build/`, a Cargo proizvodi u `target/`. Podešavanja su u Qt Settings za organizaciju `Otacon` i aplikaciju `otacon-screen-assistant`. Uklanjanje Otacona ostavlja Codex istoriju pod kontrolom korisnika.
