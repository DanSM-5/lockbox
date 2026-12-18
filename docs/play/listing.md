# Google Play listing

Text for Play Console → Grow users → Store presence → Main store listing (D-040). English is the
default language; add Spanish (Latin America, `es-419`) as a translation with the Spanish text.
Limits: title 30, short description 80, full description 4000 characters
(`node --test scripts/play.test.mjs` checks them).

- **App category:** Tools
- **Tags:** Security, File management
- **Privacy policy:** <https://github.com/DanSM-5/lockbox/blob/master/docs/privacy.md>
- **Website:** <https://github.com/DanSM-5/lockbox>
- **Contact email:** entered in Play Console only, never in this repository.
- **Graphics:** [`icon-512.png`](icon-512.png), feature graphic [English](feature-graphic.en.png) and [Spanish](feature-graphic.es.png) (sources in [`src/`](src), rendered with `rsvg-convert` from `shell.nix`),
  screenshots in [`screenshots/en`](screenshots/en) and [`screenshots/es`](screenshots/es):
  1080×2160 (Play allows at most 2:1), light theme, in this order: home, Lock (files), Lock (who
  can open it), Unlock, What's inside, Keys, public key QR. They show only test keys and made-up
  sample files, taken over DevTools from a debug build.

## English (default)

### Title

<!-- title:en -->
Lockbox Encrypt
<!-- /title:en -->

### Short description

<!-- short:en -->
Lock files and folders in one encrypted file. Private, offline and open source.
<!-- /short:en -->

### Full description

<!-- full:en -->
Lockbox keeps your family's important documents safe: IDs, deeds, medical records, photos. It puts any files and folders into one locked (encrypted) file that only the people you choose can open.

SIMPLE
• Lock: choose files or folders, choose who can open them, press Lock.
• Unlock: open the locked file and choose where to put the contents.
• Share to Lockbox from WhatsApp, Gmail or your file manager.

SAFE FOR YEARS
• Post-quantum encryption, designed to resist future quantum computers.
• A family recovery key, so a lost phone or forgotten passphrase doesn't mean lost files.
• A printable backup page for your key.
• Your fingerprint or screen lock is asked before your secret key is shown.

EASY TO SHARE KEYS
• Show your public key as a QR code; family members scan it with their phone.
• Move your key to a new phone with a QR code and a one-time code.

PRIVATE
• No accounts, no ads, no tracking.
• Lockbox has no internet permission: nothing ever leaves your device.
• The camera is used only while you scan a QR code.

OPEN
• Locked files use the standard age format: they open on Windows, macOS and Linux with Lockbox, or with the free age tool, even without Lockbox.
• Open source (MIT licence): https://github.com/DanSM-5/lockbox

In English and Spanish, with light and dark themes.
<!-- /full:en -->

## Español (es-419)

### Título

<!-- title:es -->
Lockbox Encrypt
<!-- /title:es -->

### Descripción breve

<!-- short:es -->
Bloquea archivos y carpetas en un archivo cifrado. Privado, sin internet, libre.
<!-- /short:es -->

### Descripción completa

<!-- full:es -->
Lockbox mantiene a salvo los documentos importantes de tu familia: identificaciones, escrituras, expedientes médicos, fotos. Guarda cualquier archivo o carpeta en un solo archivo bloqueado (cifrado) que solo pueden abrir las personas que tú elijas.

SENCILLO
• Bloquear: elige archivos o carpetas, elige quién puede abrirlos y toca Bloquear.
• Desbloquear: abre el archivo bloqueado y elige dónde dejar su contenido.
• Comparte con Lockbox desde WhatsApp, Gmail o tu administrador de archivos.

SEGURO POR AÑOS
• Cifrado poscuántico, diseñado para resistir las computadoras cuánticas del futuro.
• Una clave de recuperación familiar, para que un teléfono perdido o una frase olvidada no signifiquen archivos perdidos.
• Una página de respaldo de tu clave para imprimir.
• Se pide tu huella o tu bloqueo de pantalla antes de mostrar tu clave secreta.

COMPARTIR CLAVES ES FÁCIL
• Muestra tu clave pública como código QR; tu familia la escanea con su teléfono.
• Pasa tu clave a un teléfono nuevo con un código QR y un código de un solo uso.

PRIVADO
• Sin cuentas, sin anuncios, sin rastreo.
• Lockbox no tiene permiso de internet: nada sale nunca de tu dispositivo.
• La cámara solo se usa mientras escaneas un código QR.

ABIERTO
• Los archivos bloqueados usan el formato estándar age: se abren en Windows, macOS y Linux con Lockbox, o con la herramienta gratuita age, incluso sin Lockbox.
• Código abierto (licencia MIT): https://github.com/DanSM-5/lockbox

En español e inglés, con temas claro y oscuro.
<!-- /full:es -->
