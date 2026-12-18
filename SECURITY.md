# Privatnost i dozvole

Snimanje počinje eksplicitnom akcijom korisnika. Qt sliku prikazuje lokalno. Slanje Codexu zahteva akciju slanja ili prethodno uključenu postavku automatskog slanja. Otacon ne sluša na mrežnom portu.

Otacon pokreće lokalni Codex sa pristupom postojećoj Codex prijavi. Čita nazive konfigurisanih MCP servera da bi ih isključio u svom procesu. Pre slanja zahteva proverava konfiguraciju, spisak vidljivih MCP alata, dozvole thread-a, zabranu odobravanja i odabranog providera. Isključuje izvršavanje komandi, dodatke, hookove, podagente, browser i computer-use funkcije. Svaki turn traži prazan skup radnih okruženja. Nepoznat serverski zahtev dobija RPC grešku. Povratak u razgovor proverava lokalni otisak identiteta naloga i workspace-a. Granica poverenja uključuje instalirani Codex binarni fajl i njegov lokalni administratorski konfiguracioni sloj.

Privremeni snimak se čuva pod privatnim direktorijumom i uklanja nakon obrade, odbacivanja ili urednog izlaska. Pri narednom snimanju Otacon čisti svoje napuštene zaključane sesije sa otpuštenom bravom. Posle slanja provider može sačuvati poruku i sliku u sopstvenoj istoriji. Otacon ne zapisuje slike i odgovore u svoje logove.

ChatGPT Desktop predaja eksplicitno menja sistemski clipboard. Menadžer kao Klipper može sliku sačuvati prema korisničkim postavkama. `gtk-launch` dobija samo provereni lokalni link ili naziv aplikacije. Tekst modela prikazuje se kao običan tekst. Promena desktop naloga ili razgovora zahteva vizuelnu potvrdu korisnika pre lepljenja.

Flatpak build za direktnu distribuciju ima pristup servisu `org.freedesktop.Flatpak`, koji može da pokrene proces na hostu sa pravima trenutnog korisnika. Otacon koristi fiksne komande i argumente za Spectacle, Codex i ChatGPT Desktop. Otacon i njegovi host procesi dele snimak u privatnom direktorijumu dodeljenom Flatpak aplikaciji. Za ovu verziju poverenje u paket obuhvata i mogućnost izvršavanja na hostu.
