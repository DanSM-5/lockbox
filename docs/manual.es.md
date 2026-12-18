# Manual de Lockbox

Lockbox guarda archivos y carpetas en **un solo archivo bloqueado (cifrado)**, y los vuelve a
sacar. Solo las personas que tú elijas pueden abrir un archivo bloqueado. Tus archivos
originales nunca se modifican ni se borran.

- [Inicio rápido](#inicio-rápido)
- [Tu clave](#tu-clave)
- [Compartir claves con códigos QR](#compartir-claves-con-códigos-qr)
- [Bloquear archivos](#bloquear-archivos)
- [Desbloquear un archivo](#desbloquear-un-archivo)
- [La clave de recuperación familiar](#la-clave-de-recuperación-familiar)
- [Frases de contraseña](#frases-de-contraseña)
- [Compresión](#compresión)
- [Ajustes](#ajustes)
- [Abrir archivos sin Lockbox](#abrir-archivos-sin-lockbox)
- [Preguntas y problemas](#preguntas-y-problemas)

## Inicio rápido

1. Abre **Claves** y elige **Crear mi clave**. Escoge una frase de contraseña que vayas a
   recordar.
2. **Imprime la página de respaldo** que aparece después y guárdala con tus documentos
   importantes.
3. En **Claves guardadas**, agrega la **clave de recuperación familiar** que te dieron. Deja
   marcada la opción *Usar en cada archivo nuevo*.
4. Ve a **Bloquear**, agrega archivos o carpetas y pulsa **Bloquear**. Junto a tus archivos
   aparece un archivo nuevo que termina en `.age`.
5. Para recuperar tus archivos, ve a **Desbloquear**, elige el archivo `.age`, escribe tu frase
   de contraseña y pulsa **Desbloquear**.

También puedes **arrastrar y soltar** archivos en la ventana de Lockbox: un archivo `.age` se
abre para desbloquearlo, y cualquier otra cosa se agrega a la lista de lo que vas a bloquear.
Al hacer doble clic en un archivo `.age` también se abre en Lockbox.

## Tu clave

Tu clave tiene dos mitades:

| Parte | Qué es | ¿Puedo compartirla? |
|---|---|---|
| **Clave pública** (empieza con `age1pq1`) | Permite que otras personas bloqueen archivos *para ti* | Sí, sin problema |
| **Clave secreta** | Abre los archivos bloqueados para ti | **Nunca**: guárdala solo en papel |

Lockbox guarda tu clave secreta en esta computadora, protegida con tu **frase de contraseña**.
Sin la frase, la clave guardada no le sirve a nadie que la encuentre.

En la página **Claves** puedes:

- **Mostrar como código QR**, **Copiar** (en un teléfono: **Compartir**) tu clave pública
  para dársela a alguien. Consulta [Compartir claves con códigos QR](#compartir-claves-con-códigos-qr).
- **Pasar mi clave a otro dispositivo**: muestra tu clave como código QR para tu propio
  teléfono o computadora nuevos.
- **Hacer un respaldo**: muestra una página con tu clave secreta e instrucciones de
  recuperación. Imprímela. Cualquiera que tenga ese papel puede abrir tus archivos, así que
  guárdalo como si fuera un pasaporte.
- **Guardar copia protegida**: guarda el archivo de la clave protegida con tu frase de
  contraseña, por ejemplo en una memoria USB. Para usarla sigue haciendo falta tu frase.
- **Cambiar frase de contraseña**.
- **Reemplazar mi clave**: importa una clave desde un respaldo, por ejemplo en una computadora
  nueva. Los archivos bloqueados solo para la clave anterior no se pueden abrir con la nueva,
  así que primero haz un respaldo.

Antes de mostrar tu clave secreta, pasarla a otro dispositivo, guardar una copia protegida o
cambiar la frase de contraseña, Lockbox primero le pide al dispositivo que confirme que eres
tú: tu huella, tu rostro o el bloqueo de pantalla en un teléfono, Windows Hello en Windows,
Touch ID o tu contraseña en una Mac, y la contraseña de tu cuenta en Linux (si lo instalaste
desde el `.deb` o el `.rpm`). Después te pide tu frase de contraseña como siempre. Si el
dispositivo no tiene nada de esto configurado, solo se pide la frase, y Lockbox te avisa una
vez de que configurar uno añade protección.

Lockbox usa claves **poscuánticas**: están diseñadas para seguir siendo seguras incluso frente
a las computadoras cuánticas del futuro, lo cual importa para archivos que se guardan muchos
años.

### Computadora nueva

Instala Lockbox, abre **Claves** y, en **Ya tengo una clave**, pega la clave secreta de tu
página de respaldo, o toca **Elegir un archivo de clave…** y elige una copia protegida que
hayas guardado (por ejemplo `lockbox-key.age` en una memoria USB). En un teléfono también
puedes escanear el código QR de la página de respaldo, o pasar la clave desde tu otro
dispositivo con un código QR (consulta
[Pasar tu clave a tu dispositivo nuevo](#pasar-tu-clave-a-tu-dispositivo-nuevo)). Elige una
frase de contraseña para el dispositivo nuevo. Todo lo que bloqueaste antes se vuelve a abrir.

## Compartir claves con códigos QR

Las claves son largas, así que Lockbox puede mostrarlas como códigos QR para que otro
dispositivo las lea.

### Darle a alguien tu clave pública

En **Claves**, toca **Mostrar como código QR**. En su teléfono, la otra persona abre
Lockbox, va a **Claves → Claves guardadas → Agregar una clave** y toca **Escanear un código
QR**. Lockbox completa la clave; esa persona le pone un nombre y toca **Guardar clave**. La clave pública
se puede compartir sin problema, así que también puedes enviarla con **Compartir** (teléfono)
o **Copiar** (computadora).

Cada clave guardada también tiene un botón QR, así puedes pasar la clave de otra persona, como
la clave de recuperación familiar, de la misma manera.

### Pasar tu clave a tu dispositivo nuevo

1. En el dispositivo que tiene tu clave, abre **Claves → Pasar mi clave a otro dispositivo**.
   Confirma que eres tú, escribe tu frase de contraseña y Lockbox muestra un código QR con un
   **código de transferencia** debajo, como `K7QM-2XRA-9PTF`.
2. En el dispositivo nuevo, abre **Claves → Ya tengo una clave** y toca **Escanear un código
   QR** (o **Leer un código QR de una imagen**).
3. Elige una frase de contraseña para el dispositivo nuevo y toca **Importar clave**. Cuando
   se te pida, escribe el código de transferencia. Las mayúsculas, los espacios y los guiones
   no importan.

El código QR se cierra solo después de 2 minutos, y los teléfonos no permiten hacerle capturas
de pantalla. Escanéalo solo con tu propio dispositivo: con el código QR y el código de
transferencia, cualquiera podría abrir tus archivos. Cada vez se crea un código nuevo.

### Leer un código QR de una imagen

Si tienes una foto o una captura de pantalla de un código QR, toca **Leer un código QR de una
imagen** y elígela. Esto también funciona en computadoras, que no escanean con la cámara.
Lockbox reconoce lo que contiene el código: la clave pública de otra persona va a **Claves
guardadas**, una clave para ti va a **Ya tengo una clave**, y cualquier otra cosa se indica
como que no es una clave de Lockbox.

La cámara solo se usa mientras escaneas, solo en tu dispositivo, y no se guarda ni se envía
nada.

## Bloquear archivos

1. **Qué bloquear**: pulsa **Agregar archivos** o **Agregar carpetas** todas las veces que
   quieras, o suéltalos en la ventana. Quita lo que no quieras con ✕. Si agregas una carpeta,
   lo que ya habías agregado de dentro de ella queda incluido automáticamente.
2. **Quién puede abrirlo**: marca a las personas cuyas claves pueden abrir el archivo. *Yo* es
   tu propia clave. O elige **Cualquiera que sepa una frase de contraseña** (consulta
   [Frases de contraseña](#frases-de-contraseña)).
3. **Compresión**: *Estándar* es casi siempre lo correcto (consulta
   [Compresión](#compresión)).
4. **Guardar como**: Lockbox sugiere un nombre junto a tus archivos, como
   `Photos.tar.gz.age`. Pulsa **Cambiar…** para elegir otro nombre u otra carpeta.
5. Pulsa **Bloquear**. Puedes **Cancelar** en cualquier momento; no queda nada a medias.

El archivo bloqueado solo aparece cuando todo salió bien. Lockbox nunca reemplaza un archivo
que ya existe: si el nombre está ocupado, sugiere `Photos (2).tar.gz.age`.

## Desbloquear un archivo

1. **Qué archivo**: elige un archivo `.age` (o suéltalo en la ventana). Lockbox te dice si
   necesita **tu clave** o una **frase de contraseña**.
2. **Desbloquéalo**: escribe la frase de contraseña de tu clave, o la frase del archivo.
3. **Dónde poner los archivos**: de forma predeterminada, junto al archivo bloqueado. Lockbox
   siempre crea una **carpeta nueva** con el nombre del archivo (por ejemplo `Photos`), así que
   no se reemplaza nada.
4. Pulsa **Desbloquear** y luego **Abrir carpeta**.

**Ver qué contiene** muestra el contenido sin sacar nada. También revisa el archivo completo,
así que es una buena forma de confirmar que un respaldo está intacto.

Si un archivo está dañado, o se modificó después de bloquearlo, Lockbox te lo dice y **no
desbloquea nada**: nunca te quedas con una carpeta recuperada a medias.

## La clave de recuperación familiar

La gente olvida frases de contraseña y las computadoras se descomponen. La clave de
recuperación familiar es una red de seguridad:

- Una persona de confianza de la familia crea una clave y guarda su página de respaldo en un
  lugar seguro.
- Comparte la mitad **pública** con los demás, que la agregan en **Claves → Claves guardadas**
  con *Usar en cada archivo nuevo* marcado.
- Así, cada archivo que bloquees también se puede abrir con la clave de recuperación. Si
  pierdes tu clave, esa persona todavía puede abrir tus archivos.

Si lo necesitas, puedes desmarcar la clave de recuperación para un archivo en particular en la
pantalla Bloquear.

## Frases de contraseña

- Usa al menos 10 caracteres. Una frase corta es más fácil de recordar y más difícil de
  adivinar que una palabra corta con símbolos: `nuestra perrita Pepa ama la playa`.
- Las frases de contraseña distinguen mayúsculas de minúsculas. Si te rechaza una, revisa Bloq
  Mayús.
- **Nadie puede recuperar una frase de contraseña olvidada**: ni Lockbox ni la familia. Para tu
  clave, lo que te salva es la página de respaldo impresa y la clave de recuperación.
- Cuando bloqueas un archivo **con una frase de contraseña** en lugar de claves, cualquiera que
  sepa esa frase puede abrirlo, y la clave de recuperación no. Úsalo para enviarle un archivo a
  alguien que no usa Lockbox.

## Compresión

La compresión hace que los archivos bloqueados ocupen menos. No afecta a la seguridad.

| Opción | Terminación | Cuándo usarla |
|---|---|---|
| **Estándar** | `.tar.gz.age` | Casi siempre. Se abre con cualquier herramienta, en cualquier computadora. |
| **Más pequeño** | `.tar.xz.age` | Documentos y texto que quieras lo más pequeños posible. Más lento. |
| **Más rápido** | `.tar.zst.age` | Grandes cantidades de datos cuando importa la velocidad. |
| **Sin compresión** | `.tar.age` | Fotos, videos y música: ya están comprimidos. |
| bzip2 (en *Más*) | `.tar.bz2.age` | Solo si alguien te lo pide. |

La opción predeterminada se elige en la página [Ajustes](#ajustes); aun así puedes escoger otra
para cada archivo.

## Ajustes

La página **Ajustes** tiene:

- **Idioma**: inglés o español. *Igual que el sistema* usa el idioma de tu computadora si
  Lockbox lo tiene, y si no, inglés.
- **Tema**: claro u oscuro. *Igual que el sistema* sigue a tu computadora y cambia cuando ella
  cambia.
- **Compresión predeterminada**: la que usan los archivos bloqueados nuevos, salvo que elijas
  otra.

Los cambios se guardan al momento. La página también muestra la versión de Lockbox y dónde se
guardan tu clave y tus ajustes.

## Abrir archivos sin Lockbox

Los archivos de Lockbox usan estándares abiertos, [age](https://age-encryption.org) y tar, así
que se pueden abrir en cualquier computadora con esas herramientas, aunque Lockbox ya no
exista. Para las claves poscuánticas necesitas **age versión 1.3 o posterior**.

1. Escribe la clave secreta de tu página de respaldo en un archivo llamado `key.txt`.
2. Ejecuta el comando que corresponda a la terminación del archivo:

| El archivo termina en | Comando |
|---|---|
| `.tar.gz.age` | `age -d -i key.txt NOMBRE.tar.gz.age \| tar -xzf -` |
| `.tar.xz.age` | `age -d -i key.txt NOMBRE.tar.xz.age \| tar -xJf -` |
| `.tar.zst.age` | `age -d -i key.txt NOMBRE.tar.zst.age \| tar --zstd -xf -` |
| `.tar.bz2.age` | `age -d -i key.txt NOMBRE.tar.bz2.age \| tar -xjf -` |
| `.tar.age` | `age -d -i key.txt NOMBRE.tar.age \| tar -xf -` |

Para un archivo bloqueado con frase de contraseña, quita `-i key.txt`; `age` te pide la frase.
Una *copia protegida* de tu clave también funciona directamente: `age -d -i lockbox-key.age …`
primero te pide su frase de contraseña.

Lockbox también tiene una herramienta de línea de comandos, `lockbox`, para usuarios
avanzados: ejecuta `lockbox --help`.

## Preguntas y problemas

**«Esa frase de contraseña no es correcta».** Revisa Bloq Mayús y el idioma del teclado. Para
un archivo bloqueado con clave, lo que hace falta es la frase de contraseña de *tu clave*.

**«Tu clave no puede abrir este archivo».** El archivo se bloqueó para otras personas. Pídele
a quien lo hizo que también lo bloquee para tu clave pública.

**«Este archivo está dañado o se modificó».** El archivo se corrompió (por ejemplo, por una
memoria USB que está fallando) o alguien lo alteró. Lockbox se niega a desbloquearlo. Usa otra
copia.

**«Este no es un archivo de Lockbox».** El archivo no está cifrado con age.

**Algunos elementos «necesitaron atención» al desbloquear.** Lockbox omitió o cambió el nombre
de elementos que no serían seguros o que no se pueden crear, como accesos directos que apuntan
fuera de la carpeta o nombres que Windows no permite. Todo lo demás se desbloqueó.

**¿Dónde se guarda mi clave?** En la carpeta de ajustes de Lockbox:
`%APPDATA%\io.github.DanSM-5.lockbox` en Windows, `~/.config/io.github.DanSM-5.lockbox` en
Linux. El archivo `identity.age` es tu clave protegida con frase de contraseña.

**¿Bloquear borra mis originales?** No. Bórralos tú cuando hayas revisado el archivo bloqueado
(por ejemplo con **Ver qué contiene**). Ten en cuenta que los archivos borrados a veces se
pueden recuperar del disco.
