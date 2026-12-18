# Linux paketi

Sva tri formata koriste Otacon ID `io.otacon.ScreenAssistant`; za globalnu prečicu u jednoj sesiji pokreni jednu kopiju Otacona. Odredišta koriste host instalacije. Za izbor regiona i prečicu potrebni su KDE Wayland, Spectacle i KDE portal. Za Codex je potreban prijavljen host CLI sa `app-server`, a za ChatGPT Desktop host launcher `chatgpt.desktop` i `gtk-launch`. Pokretanje iz menija koristi PATH grafičke sesije.

## Arch paket, pacman repozitorijumi i AUR

```sh
python3 packaging/prepare-release.py
cd dist/arch
makepkg
```

Generator pravi ponovljiv arhiv izvora, SHA-256 u `PKGBUILD` i `.SRCINFO` iz tog recepta. Lokalni recept čita arhiv iz istog direktorijuma. Build koristi zaključane Cargo zavisnosti. Standardni izlaz je `otacon-screen-assistant-<verzija>-1-x86_64.pkg.tar.zst`.

- Za lokalnu instalaciju, korisnik može da prosledi tu datoteku komandi `pacman -U`.
- Održavalac pacman distribucije preuzima isti recept i gradi u svom chroot-u sa svojim verzijama Rust-a, Qt-a i Spectacle-a. Na Arch-u se koristi `extra-x86_64-build`. Ako distribucija pakuje Qt Wayland u odvojeni paket, recept treba da uključi i taj runtime paket. Binarni paketi napravljeni na jednoj distribuciji mogu zahtevati novije biblioteke od onih u drugoj. Održavalac u direktorijumu repozitorijuma koristi `repo-add ime-repozitorijuma.db.tar.zst <datoteka-paketa>` i potpisuje ga prema pravilima svog repozitorijuma.
- AUR korisnici dobijaju recept i grade na svojoj distribuciji. Za objavu, vlasnik prvo bira licencu, dodaje `LICENSE` i obezbeđuje javni HTTPS URL za izvorni arhiv. Pokretanjem generatora sa `--project-url`, `--source-url` i `--license` nastaje isti recept sa javnim izvorom i SHA-256 kontrolom. Na AUR idu `PKGBUILD` i `.SRCINFO`. Arhiv se poslužuje sa unetog URL-a. Proveri `makepkg --verifysource` u praznom direktorijumu pre objave.

## AppImage

Potreban je release build Otacona, `linuxdeploy` sa Qt pluginom, `appimagetool`, Qt 6 Quick sa Wayland pluginom i verifikovan Type 2 runtime za arhitekturu builda. Prosledi izvršnu datoteku za `LINUXDEPLOY` ili stavi alat u PATH. Qt plugin mora biti vidljiv linuxdeploy-u.

```sh
make
packaging/appimage/build.sh build/otacon-screen-assistant /path/to/runtime-x86_64 \
    dist/Otacon-Screen-Assistant-x86_64.AppImage
```

AppImage sadrži Qt biblioteke, potrebne platform plugine i QML module. Za pokretanje bez FUSE-a koristi `--appimage-extract-and-run`. Za globalnu prečicu koristi desktop integrator ili desktop unos sa ID-jem `io.otacon.ScreenAssistant` čiji `Exec` pokazuje na stalnu putanju samog AppImage-a. Ako koristiš postojeći checkout launcher sa istim ID-jem, njegov `Exec` i dalje pokazuje na binarni fajl iz checkouta.

Za javni build izaberi najstariju podržanu distribuciju, ponovo izgradi Otacon i Qt zavisnosti na toj osnovi, proveri pokretanje na svakoj ciljnoj distribuciji i pripremi licence i obaveštenja za biblioteke koje taj AppImage sadrži. Lokalni AppImage je namenjen proveri na build hostu.

## Flatpak

`packaging/flatpak/build.sh` pravi lokalni `.flatpak` bundle preko Flatpak CLI-ja. Koristi `org.kde.Platform//6.11`, `org.kde.Sdk//6.11`, Rust i zaključane Cargo izvore. Rust toolchain uzima iz `org.freedesktop.Sdk.Extension.rust-stable//25.08` ili iz eksplicitno prosleđenog direktorijuma kompatibilnog sa SDK-om. Cargo može preuzeti nedostajuće crate-ove pri pripremi. Sam build unutar SDK-a radi bez mreže.

```sh
packaging/flatpak/build.sh dist/Otacon-Screen-Assistant-x86_64.flatpak
flatpak install --user dist/Otacon-Screen-Assistant-x86_64.flatpak
flatpak run io.otacon.ScreenAssistant
```

Flatpak varijanta je za distribuciju korisnicima koji veruju Otacon paketu. Traži Wayland, GPU i D-Bus pristup servisu `org.freedesktop.Flatpak`. Taj servis omogućava pokretanje komandi na hostu kao trenutni korisnik. Otacon ga koristi za Spectacle, Codex, čitanje njegove konfiguracije i pokretanje ChatGPT Desktop-a. Snimak i Codex radni direktorijum ostaju u privatnom direktorijumu koji Flatpak deli sa hostom za taj ID. Prijava i istorija ostaju kod host Codexa. Flatpak prosleđuje identitet aplikacije portalima.

Za Flathub treba zasebno rešiti zavisnost od host komponenti i način pristupa hostu prema njihovim pravilima za prijavu.
