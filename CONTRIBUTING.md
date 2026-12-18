# Razvoj

Koristi `Cargo.lock` i proveri izmenu komandom `make check`. Lokalni testni server treba da reprodukuje redosled i oblik stvarnih App Server poruka. Za promenu protokola generiši šemu iz verzije koju testiraš pomoću `codex app-server generate-json-schema --experimental --out <privremeni-direktorijum>`.

Promene u desktop adapteru proveri sa neispravnim linkom, ručnim izborom i uspešnim pokretanjem lažnog launchera. Za test na stvarnom nalogu koristi novu probnu konverzaciju i sintetičku sliku. Rezultate testova označi prema tome da li su korišćeni simulirani procesi, pravi backend ili fizička desktop sesija.
