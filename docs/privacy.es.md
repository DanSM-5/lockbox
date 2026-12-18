# Política de privacidad de Lockbox

*Última actualización: 18 de diciembre de 2026* · [English](privacy.md)

Lockbox bloquea (cifra) y desbloquea archivos en tu dispositivo. Está hecho para familias que
quieren mantener sus documentos a salvo, y es de código abierto:
<https://github.com/DanSM-5/lockbox>.

## Qué datos recopila Lockbox

**Ninguno.** Lockbox no tiene cuentas, analíticas, publicidad ni informes de errores. No le
envía nada a su desarrollador ni a nadie más.

## La red

Lockbox nunca usa internet. En Android ni siquiera tiene permiso para hacerlo: el teléfono
bloquea cualquier acceso a la red, y así lo indica la página de la aplicación en Ajustes y en
Google Play.

## Tus archivos y claves

- Los archivos que bloqueas o desbloqueas se quedan en tu dispositivo, en los lugares que tú
  eliges. Lockbox no guarda copias; las copias temporales que hace mientras trabaja se borran
  al terminar.
- Tu clave secreta se guarda en tu dispositivo, cifrada con tu frase de contraseña. Lockbox no
  puede recuperar una frase de contraseña olvidada.
- Las claves públicas que guardas y tus ajustes (idioma, tema) se guardan en tu dispositivo.

## Copia de seguridad de Android

Android puede hacer una copia de seguridad de los datos de las aplicaciones en tu cuenta de
Google y restaurarlos en un teléfono nuevo. Lockbox lo permite para su clave y sus ajustes,
así un teléfono nuevo recupera tu clave. En esa copia tu clave sigue cifrada con tu frase de
contraseña, así que la copia por sí sola no puede abrir tus archivos. Puedes desactivar las
copias de seguridad en los ajustes de Android. Esta copia la gestiona Google, según su propia
política de privacidad.

## Cámara

En Android, Lockbox usa la cámara solo mientras escaneas el código QR de una clave, y solo si
lo permites. Las imágenes se leen en tu dispositivo y nunca se guardan ni se envían.

## Huella y bloqueo de pantalla

Antes de mostrar o cambiar tu clave secreta, Lockbox le pide a tu dispositivo que confirme que
eres tú (huella, rostro, bloqueo de pantalla, Windows Hello o Touch ID). La comprobación la hace
tu dispositivo; Lockbox solo sabe si salió bien, nunca tu huella, tu rostro ni tu PIN.

## Compartir

Cuando usas Compartir o imprimes, el archivo o el texto va a la aplicación o a la impresora que
elijas, y se aplica la política de privacidad de esa aplicación.

## Menores

Lockbox no recopila datos de nadie, tampoco de menores.

## Cambios

Si esta política cambia, la nueva versión se publicará en esta dirección, con una fecha nueva.

## Contacto

Preguntas: abre un issue en <https://github.com/DanSM-5/lockbox/issues>, o usa el correo de
contacto de la página de Lockbox en Google Play.
