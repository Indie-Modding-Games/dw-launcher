# launcher

El lanzador de escritorio de `dwe` (`apps/launcher`): lee el disco del jugador, mantiene el juego al día con las
versiones publicadas del repositorio y lo arranca. Es un programa aparte del motor, hecho con
[Tauri 2](https://v2.tauri.app/): el backend en Rust (`src-tauri/`) y la interfaz en HTML, CSS y JavaScript sin
framework (`ui/`). Se prueba en Linux; para Windows hay instalador (compilado desde Linux) y paquete del juego
probado con Wine, y macOS está preparado sin probar ([beta para Windows y macOS](guides/beta-windows-macos.md)).

## Qué ve el jugador

El lanzador es una ventana con una barra lateral y una sección abierta cada vez; solo las confirmaciones cortas y los
mensajes de error son diálogos. Con el tema predeterminado, Inicio enseña el logo del proyecto sobre una imagen de una isla
que sigue el reloj del ordenador (ver Apariencia); los demás temas conservan su fondo liso y, en Inicio, una imagen del
propio contenido extraído del jugador, desenfocada y oscurecida hacia la izquierda (solo local; antes de extraer, el arte
abstracto del lanzador).

- **Barra lateral**, con nombres, en tres grupos: «Inicio» y «Juegos»; «Imágenes», «Especies», «Expansiones» y
  «Complementos» (con el número de los que están encendidos); «Novedades» (con un punto cuando hay una versión nueva) y
  «Ajustes». Debajo, las páginas que añaden los complementos. Abajo del todo, «Acerca de». Por debajo de 1080 px de
  ancho se queda solo con los iconos, cuyo nombre aparece al pasar el ratón, al llegar con teclado o mando, o al mantenerlos
  pulsados en una pantalla táctil. En un móvil es una barra inferior con Inicio, Juegos, Novedades y Ajustes, y «Más» para el
  resto.
- **Arriba, las píldoras de estado:** la versión instalada (con «Vista previa» mientras las
  versiones sean 0.x), «En juego» mientras el juego corre, la descarga o la lectura del disco en curso con su barra, o
  «Versión nueva: X» (abre las novedades).
- **En el centro a la izquierda:** el título grande, una descripción corta y dos botones. **El botón con acento**
  cambia según el estado: «Instalar» → «Descargando…»/«Extrayendo…» (con «Detener» al lado) → «Actualizar (n MB)»
  cuando hay una versión nueva (con «Jugar sin actualizar» debajo) → «Jugar». **Configurar** (fantasma) abre un menú:
  Ajustes, volver a leer el disco, volver a la versión anterior (pregunta antes) y abrir los registros. En Android las dos últimas dicen «Volver a los packs anteriores» y «Compartir los registros» (véase la sección de Android).
- **Primer arranque:** el mismo hueco dice «Bienvenido», «Instalar» elige el disco y debajo se explica qué formatos se
  leen y que todo es local (el disco se procesa en el ordenador del jugador y no se sube nada). Se puede soltar el
  disco en cualquier parte de la ventana.
- **En Inicio, la tarjeta de novedades:** las primeras líneas de las notas de la última versión y «Ver todo», que abre
  Novedades. Deja su sitio a un aviso cuando lo hay.
- **Abajo a la derecha:** «Únete al Discord», que abre en el navegador la invitación al Discord del proyecto (la URL
  es `DISCORD_INVITE` en `ui/js/views/community.js`, el único sitio donde está escrita; el mismo botón está en
  Novedades y en Acerca de), y hasta tres enlaces con iconos genéricos (repositorio, comunidad y
  web). Los enlaces se fijan al compilar con `DWE_LAUNCHER_LINKS`, un objeto JSON con una URL `https` por tipo
  (`{"repo": "https://…", "community": "https://…", "web": "https://…"}`; en el flujo de publicación, la variable del
  repositorio `DWE_LAUNCHER_LINKS`). El tipo que falta no se enseña y, sin la variable, no hay ninguno: no se
  enlaza nada por defecto.
- **Imágenes:** exportar las imágenes del disco del jugador, cargar versiones mejoradas en bloque (carpeta o `.zip`)
  o una a una en la lista de mapas e imágenes, y encenderlas o apagarlas (ver
  [Imágenes personalizadas](#imágenes-personalizadas)).
- **Especies:** instalar paquetes de especies desde un `.zip` (botón o arrastrar y soltar), encenderlas o apagarlas,
  cambiar su orden de carga, quitarlas y leer lo que el juego dejó fuera la última vez que las cargó (ver
  [Especies](#especies)).
- **Expansiones:** las del equipo, que llegan solas, y las que se instalan desde un `.zip` (empiezan desactivadas):
  activarlas o desactivarlas, cambiar su orden y quitarlas (ver [Expansiones](#expansiones)).
- **Juegos:** cuatro tarjetas, cada una en el estado que le da el backend (`src-tauri/src/games.rs`, enviado en el
  estado como `games`) según el contenido instalado: el juego base, que abre Inicio; la expansión de cartas,
  «Disponible» con «Jugar» cuando su paquete está en `<datos>/content/` y «Necesita el disco» si no, con una línea que
  explica que necesita el disco de cartas del jugador y «Leer el disco de cartas», la misma lectura de disco que la del
  juego base ([El disco de cartas](#el-disco-de-cartas)); y la expansión de mazmorras y el Continente Folder
  en gris con «Próximamente». «Jugar» en la expansión de cartas arranca el mismo juego con `--mode cards` ([Modos de
  juego](https://docs.project-folder.com/es/modules/game/modes#modos-que-empiezan-fuera-del-campo)); un
  juego demasiado antiguo para `--mode` (no lo lista en `--launcher-flags`) se rechaza con `mode-unsupported` en vez de
  arrancar el juego base.
- **Complementos:** instalar, la lista de instalados (abrir, encender, apagar, quitar) y los ajustes de cada uno (ver
  [Complementos](#complementos)). La página de un complemento ocupa el centro de la pantalla cuando se abre desde la barra
  lateral o desde aquí.
- **Novedades:** las notas de la última versión enteras, las tarjetas de los complementos y la invitación al Discord.
- **Acerca de:** versiones, enlaces, lo que se queda en el ordenador y los atajos de teclado.
- **Ajustes**, por pestañas (lista vertical a la izquierda; ↑/↓ en la lista, Ctrl+Tab y Ctrl+Mayús+Tab o
  Ctrl+AvPág/RePág desde cualquier sitio de la sección):
  - **General:** idioma, la [interfaz del juego](#la-interfaz-del-juego), carpeta de datos y requisitos del equipo. La lista de idiomas tiene English, Español, Português
    (Brasil), Português (Portugal), Français, Deutsch, Italiano, Català, Nederlands, Polski, Türkçe, Русский,
    Українська, 简体中文, 繁體中文, 한국어, 日本語, Tiếng Việt, Bahasa Indonesia, Bahasa Melayu, Filipino, Svenska, Dansk, Norsk
    bokmål, Suomi, Ελληνικά, Srpski, ไทย y العربية (los idiomas del juego). Una instalación nueva (sin idioma guardado)
    toma el del sistema si es uno de ellos (zh-Hant, zh-TW, zh-HK y zh-MO eligen 繁體中文, pt-PT Português (Portugal), no y
    nn Norsk bokmål, tl Filipino), si no inglés, y lo guarda; una elección guardada no se cambia nunca.
    Los textos son un módulo por idioma en `ui/js/i18n/` (`en.js` es la referencia: los demás
    tienen las mismas claves y `{marcadores}`); una clave que le falte a un idioma sale en inglés, y
    `node apps/launcher/tools/i18n_check.mjs [código]` (lo corre CI) falla con claves que faltan, claves de más o
    marcadores cambiados. El ruso sigue `apps/docs/guides/ru-glossary.md` y pone las cantidades tras dos puntos («Карт: {count}»),
    porque el lanzador no tiene formas de plural. Los códigos están en dos listas que deben coincidir: `LANGUAGES` en `ui/js/i18n.js`
    (con los nombres nativos) y en `src-tauri/src/settings/`.
  - **Actualizaciones:** buscar al abrir, buscar ahora, las actualizaciones automáticas, las versiones
    instaladas y volver a la anterior.
  - **Disco:** el disco recordado y volver a leerlo.
  - **Avanzado:** la carpeta de registros y el modo seguro.

Las cuatro tarjetas, los iconos, el logo y los fondos son arte propio (`ui/js/art.js`, `ui/art/`; las ilustraciones de
las tres expansiones están en `ui/art/expansions/`); ningún
texto, nombre ni imagen de la interfaz viene del juego original. Con el disco ya leído, detrás se ve además un fondo
de mapa del contenido del propio jugador (nunca incluido ni subido): lo lee de `content/base/` si el paquete está
suelto o de `content/base.pak` (`src-tauri/src/pak.rs` lee una entrada, la descomprime con zstd y comprueba su SHA-1);
los fondos de mapa siguen en PNG dentro del `.pak`. La interfaz se maneja entera con teclado (Tab y
Mayús+Tab; ↑/↓ en la barra lateral y en el menú de «Configurar», que también se abre con ↓; Esc cierra menús y
diálogos, y desde una sección vuelve a Inicio), tiene anillo de foco visible, contraste AA y respeta «reducir movimiento». Se adapta de 960×600 a
2560×1440: el texto crece con el ancho de la ventana.

**Apariencia.** Ajustes › Apariencia elige un tema, un acento y un fondo de pantalla, y cada cambio se ve al instante:

- Temas: Isla (el predeterminado), Sistema (Oscuro o Claro según el `prefers-color-scheme` del sistema), Oscuro, Claro,
  Medianoche, Bosque, Brasa, Sakura y Alto contraste. Un aspecto guardado antes de que existiera Isla se conserva. Cada uno es un archivo de tokens de color sobre
  `[data-theme="<id>"]` en `ui/css/themes/` más una línea en `THEMES` (`ui/js/appearance-boot.js`); añadir un tema no pide
  nada más, aparte de su nombre en todos los idiomas (`appearance.themes`). Los tokens comunes a todos (espaciado, el velo
  del fondo, los suelos de oscurecido) siguen en `ui/css/base.css`. Las capas translúcidas usan tokens de canales
  (`rgb(var(--ink-rgb) / 0.08)`), así que una sola regla sirve a todos los temas. Las vistas previas del selector son esos
  mismos tokens dibujados en un elemento pequeño con su propio `data-theme`.
- Isla: cuatro imágenes (`ui/art/island/`), una por parte del día: amanecer desde las 5:00, día desde las 8:00, atardecer
  desde las 17:00 y noche desde las 20:00. `dayPart`, en `appearance-boot.js`, convierte la hora en `<html data-day-part>`
  antes del primer pintado y vuelve a mirar el reloj cada minuto y cuando la ventana vuelve. Inicio enseña la imagen nítida;
  las demás secciones, una copia pequeña ya desenfocada, así que no se desenfoca nada con el lanzador en marcha. Un fondo de
  pantalla elegido la sustituye.
- Acento: el del tema o uno de seis predefinidos (`ui/css/themes/accents.css`), con un tono claro para los temas oscuros y
  uno oscuro para los claros. Alto contraste conserva sus colores.
- Fondo de pantalla: el fondo del tema, uno de cuatro incluidos (degradados CSS hechos con los colores del propio tema, sin
  archivos) o la imagen PNG, JPEG o WebP del jugador. La imagen se copia junto a los ajustes del launcher
  (`<config>/indie-modding-games/dwe-launcher/wallpaper`, 20 MB como mucho), así que mover el original no cambia nada;
  «Quitar fondo de pantalla» borra la copia. Los deslizadores de oscurecer y desenfocar valen para cualquier fondo y para
  todo el launcher (no por tema). El oscurecido nunca baja del suelo del tema (`--wallpaper-floor` sobre una imagen,
  `--pattern-floor` sobre uno incluido), así que el texto se lee igual sobre una imagen toda blanca o toda negra. Una copia
  que falta o no se puede leer vuelve al fondo del tema con un aviso breve.

`node apps/launcher/tools/theme_contrast.mjs` (lo ejecuta la CI) revisa cada tema y cada acento sobre él: pares de texto
con WCAG AA (4,5:1), AAA (7:1) en Alto contraste, anillos de foco e indicadores a 3:1, los dos suelos de oscurecido y el
velo de Isla sobre sus imágenes (`--picture-floor`). También falla si un archivo de tema no está en `THEMES`.

La elección vive en el `settings.json` del propio launcher (`appearance`: `theme`, `accent`, `wallpaper`, `dim`, `blur`;
se omite mientras es la predeterminada), nunca en el `settings.yaml` del juego. `set_appearance` acepta los nombres solo por
su forma (minúsculas, dígitos y guiones), así que el backend nunca lista los temas; un nombre desconocido muestra Sistema.
`status.appearance` añade `wallpaper_missing` y `wallpaper_stamp` (presente mientras hay copia; cambia con la imagen).
`appearance-boot.js` corre en `<head>`: escribe los enlaces de las hojas de los temas (enlaces analizados, así que el primer
pintado los espera) y aplica la última elección y una copia pequeña de la imagen guardadas en `localStorage`, así que no hay
destello del tema equivocado (la propia ventana empieza con el tono del tema, `first_tone` en `src-tauri/src/appearance/`); después ganan los ajustes del backend. Las páginas de los complementos son documentos propios y
conservan sus colores (los marcos solo declaran `color-scheme`).

**Entrada.** `ui/js/input/` sigue el último dispositivo usado (`<html data-input="touch|pointer|pad">`): el anillo de foco y
las ayudas del pie (A, B, LB RB, Y, X) se ven con mando o teclado, y la píldora «Mando conectado» aparece mientras hay un
mando. Con la API Gamepad (mapa estándar) la cruceta y el stick izquierdo mueven el foco al control más cercano en esa dirección
dentro del diálogo o menú abierto (y desplazan una lista si no hay nada más allá), A pulsa, B vuelve (cierra el diálogo o el
menú, o va a Inicio), LB/RB cambian la pestaña de Ajustes o la sección de la barra lateral, Y abre
«Configurar» en Inicio y X las Novedades. Las flechas del teclado (y una cruceta que llegue a la página como teclas) hacen lo mismo fuera
de menús, listas de pestañas y la barra lateral, que conservan sus flechas. Táctil y mando se pueden alternar en cualquier
momento. Mantener pulsado medio segundo un icono de la barra lateral o de los enlaces muestra su nombre (en una pantalla táctil
no hay hover).

## El disco

El lanzador hace lo mismo que la pantalla de primer arranque del juego ([beta para Linux](guides/beta-linux.md#primer-arranque)),
con el `dwx` del juego instalado:

1. Clasifica lo que eligió el jugador (`src-tauri/src/disc.rs`). `dwx` lee `.cue` (con sus `.bin`), `.bin` e
   `.iso`. Un `.zip` o un `.7z` se descomprime antes en `<datos>/tmp/disc` (con límite de tamaño y sin rutas que
   salgan de la carpeta) y se usa el `.cue`, el `.iso` o el `.bin` que traiga. ECM, PBP, RAR, CHD, MDF/MDS, CCD/IMG,
   NRG, CDI, CSO y `.gz` **no** se leen: el lanzador dice qué formato es y que hay que convertirlo antes, en vez de
   fingir que lo soporta.
2. Comprueba los archivos que nombra la hoja CUE y ejecuta `dwx identify`: `supported` sigue; otra región y otro
   juego se le explican al jugador.
3. Ejecuta `dwx extract --progress --out <datos>/content.partial/base` y muestra el porcentaje y el paso. Si
   falla, el aviso muestra el error de `dwx` con cada archivo que nombra (en un recuadro que se desplaza; sin línea
   `dwx: `, sus últimas líneas), y `launcher.log` guarda el código de salida y las últimas 60 líneas de `dwx`.
4. Ejecuta `dwx cook-pak <datos>/content.partial/base -o <datos>/content.partial/base.pak --progress`, que cocina el
   paquete base en un solo `base.pak` y comprueba que cada entrada se relee y que el motor abre cada asset
   ([`dwx cook-pak`](dwx.md#cocinar-a-un-pak-de-una-vez-dwx-cook-pak)). La barra da el 20 % a la extracción y el 80 % a
   esto, que es lo largo, con los pasos «cocinando», «empaquetando» y «comprobando». Solo si acaba bien se borra la
   carpeta `base/` de `content.partial`. Un juego cuyo `dwx` no tiene `cook-pak` (anterior a `base.pak`; el lanzador lo
   mira en el uso que `dwx` imprime sin argumentos) se salta este paso y deja el paquete suelto, como antes.
5. Mueve los paquetes a `<datos>/content/` (cada uno sustituye al del mismo nombre, y después se quita la otra forma
   del mismo paquete: el `base/` suelto de una instalación anterior cuando llega `base.pak`, renombrado fuera de un
   golpe y luego borrado, así el juego nunca monta medio paquete) y escribe `install.yaml` con la
   `ExtractorVersion` del juego instalado y la ruta del disco elegido, con las mismas claves que el juego, así que el
   juego monta el resultado sin preguntar. El lanzador recuerda además el archivo que eligió el jugador
   (`disc_source`, puede ser el `.zip`).

Una instalación desde cero acaba con `<datos>/content/` así: `base.pak`, `ui_original/` e `install.yaml`.

### El disco de cartas

Cualquier elección de disco (Inicio, Ajustes → Disco o la tarjeta de la expansión de cartas) pasa por los mismos
pasos. `dwx identify` dice qué juego es un disco compatible con una tercera palabra (`supported <versión> duel` para
el juego de cartas; ninguna para el juego base), y el launcher la lee en `DiscGame` (`content/dwx.rs`). Un disco de
cartas se extrae y se cocina igual en su propio paquete, `duel_base` (`duel_base.pak`, o un `duel_base/` suelto), junto
al del juego base: no reescribe `install.yaml` ni el `disc_source` recordado, que siguen siendo los del juego base. La
expansión de cartas cuenta como instalada cuando ese paquete está (`content::has_card_pack`; en Android, los mismos
nombres en la carpeta de contenido). Un disco que no es de ninguno de los dos juegos se rechaza con `not-the-game`. El
modo de cartas sigue funcionando sobre el contenido del juego base, así que «Jugar» pide antes el disco base como
siempre.

### Instalaciones con el paquete base suelto

Las instalaciones de antes de `base.pak` tienen `<datos>/content/base/` suelto. Al abrirse, el lanzador lo cocina a
`base.pak` sin volver a leer el disco (`convert_content`, `content::convert`), con la tarea «Preparando el contenido…»
y su porcentaje en la píldora de estado y el botón Detener:

1. Nada que hacer si no hay juego instalado, si el contenido está desactualizado (la siguiente lectura del disco ya
   deja `base.pak`), si el `dwx` del juego no sabe cocinar un archivo o si faltan 1,5 GB libres: el paquete suelto se
   sigue jugando y se intenta en la siguiente apertura.
2. `dwx cook-pak <datos>/content/base -o <datos>/content.convert/base.pak --progress`. El trabajo va en
   `content.convert/`, fuera de `content/`, porque la carpeta cocinada es un paquete con el mismo id.
3. Con el archivo comprobado, lo mueve a `content/base.pak` y solo entonces renombra `content/base/` a
   `content.convert/base.retired` (de un golpe) y borra `content.convert/`.

`install.yaml` no cambia: la lectura del disco es la misma, solo cambia la forma del paquete. Un fallo o un Detener en
cualquier punto deja `content/` con un paquete base entero: el suelto hasta que `base.pak` está en su sitio, y después
`base.pak` (mientras haya los dos, la carpeta gana, como en el juego). Si se paró justo entre los dos pasos del punto 3,
la siguiente apertura termina de quitar la carpeta. Lo prueban los tests de `content/tests.rs` con un `dwx` falso.

Si no hay juego instalado todavía, antes del paso 2 descarga la última versión publicada.

## Las actualizaciones

Cada versión del repositorio (GitHub Releases de `Indie-Modding-Games/dw-engine`) lleva lo
de abajo. Mientras la beta sea cerrada, el lanzador no habla con GitHub: habla con la
[pasarela de la beta](../../apps/beta-gateway/README.md), que pide la clave de la beta y contesta como la API
de GitHub para ese único repositorio.

| Archivo | Qué es |
|---|---|
| `dwe-game-<versión>-<ordenador>.tar.xz` | El paquete del juego de cada ordenador (`linux-x86_64` de `packages/tooling/package_linux.sh`, `windows-x86_64` de `packages/tooling/package_windows.sh`, `darwin-aarch64` y `darwin-x86_64` de `packages/tooling/package_macos.sh`): juego, `dwx`, paquetes del equipo; ningún dato del disco. |
| `dwe-game-<versión>-android-aarch64.tar.xz` | Los paquetes del equipo para el móvil, y nada más (el motor va dentro del APK): una carpeta con `game.pak` y los `.pak` de las traducciones, tomados del paquete de Linux de la misma compilación (los paquetes cocinados son los mismos bytes en cualquier sistema) por `packages/tooling/package/android_packs.sh`. El launcher en Android lo descomprime (sin la carpeta superior) y envía cada entrada a `files/packs` del juego. No tiene instalador del launcher: `latest.json` no lo nombra. |
| `game-manifest.json` | Versión semántica, commit, `extractor_version` y, por ordenador (y `android-aarch64`), el nombre, tamaño, SHA-256 y firma del paquete. |
| `latest.json`, `*.AppImage`, `*.deb`, `*-setup.exe`, `*.app.tar.gz` y sus `.sig` | El lanzador mismo, para el actualizador de Tauri; además el `.dmg` para instalarlo a mano. `latest.json` nombra el AppImage con `linux-x86_64` y `linux-x86_64-appimage`, y el `.deb` con `linux-x86_64-deb`: el actualizador busca primero la clave de su forma de instalación, así que un lanzador instalado desde el `.deb` se actualiza con otro `.deb` (con el AppImage fallaría con «invalid updater binary format»). |
| `dwe-launcher_<versión del lanzador>_android-arm64.apk`, `..._android-x86_64.apk` y sus `.sig` | La app de Android, un APK por ABI (los construye la release de este repositorio alrededor del paquete del juego de dw-android), firmados con el keystore de release para que cada uno se instale encima del anterior (apps/docs/es/architecture/android.md). Se instalan a mano; `latest.json` no los nombra. |

El lanzador pide `GET <servidor>/repos/<repo>/releases` y toma la versión más nueva cuyo `game-manifest.json` tenga paquete para su ordenador, con la clave `<sistema>-<procesador>` de
`latest.json` (`manifest::platform_key`: macOS se llama `darwin`); una versión hecha solo para otros ordenadores se
salta, y también una que aún se está completando: una cuyo manifiesto aún no se subió, o que nombra este ordenador
sin que su paquete esté ya. El lanzador se queda entonces en la versión más nueva que tiene su paquete
([versiones](https://docs.project-folder.com/es/modules/apps/launcher): cada ordenador se une a una versión cuando está listo).
La compara con la instalada (semver) y nunca instala una más vieja. Para actualizar:

1. Descarga el paquete por su URL en la pasarela (`Accept: application/octet-stream`; la pasarela contesta con un
   302 a un enlace firmado de GitHub), a `<datos>/downloads/*.part`.
2. Comprueba el tamaño, el SHA-256 y la firma minisign con la clave pública del lanzador. Si algo no cuadra, lo
   borra y el juego se queda como estaba.
3. Lo descomprime en `<datos>/game/versions/.staging-<versión>`, comprueba que trae `bin/dwe-game` y `bin/dwx`
   (`.exe` en Windows; en macOS dentro de `dwe-game.app/Contents/MacOS/`), lo
   renombra a `versions/<versión>` y reescribe `<datos>/game/state.json` (actual y anterior) con un solo `rename`.
   Se conservan solo la versión actual y la anterior; «Volver a la versión anterior» las intercambia.
4. Si la `ExtractorVersion` del juego nuevo es otra (el archivo `EXTRACTOR_VERSION` del paquete o el manifiesto),
   vuelve a leer el disco recordado sin preguntar. Si el disco ya no está, lo dice y pide elegirlo de nuevo.
   Volver a la versión anterior hace lo mismo.

El lanzador se actualiza a sí mismo con el actualizador de Tauri (`latest.json`, la misma clave de firma); en Linux
solo funciona cuando corre como AppImage, en Windows con el instalador NSIS y en macOS con la aplicación. El actualizador pide `latest.json` y el AppImage a la pasarela con la clave
de la beta en la cabecera (nunca en la URL); la pasarela apunta la URL de `latest.json` a sí misma y el lanzador se
niega a descargar una que esté en otro servidor.

### Un solo canal

Todo el mundo recibe las mismas versiones: la más nueva de la lista (las 50 más nuevas) con paquete para el ordenador,
tanto del juego como del lanzador (su `latest.json` es el de la misma versión). No hay nada que elegir en Ajustes, y lo
que un lanzador anterior guardó (`update_channel`) se olvida.

Una **prerelease** no se ofrece nunca: así se retira una versión mala. Al marcarla como prerelease en GitHub sale de
todos los lanzadores en la siguiente búsqueda; quien ya la tiene se queda con ella hasta que salga una más nueva, o
vuelve a la anterior con Volver atrás.

El lanzador guarda la lista de versiones de la última búsqueda para la actualización que sigue. Si una descarga con esa
lista falla de una forma que puede venir de una lista vieja (red, «no encontrado», `latest.json` sin actualización),
vuelve a leer la lista una vez y repite antes de mostrar el error: un archivo subido otra vez tiene otra dirección.

### Actualizaciones automáticas

En Ajustes → Actualizaciones hay tres interruptores, guardados en `settings.json`:

| Opción | Por defecto | Qué hace |
|---|---|---|
| Buscar actualizaciones al abrir (`check_updates`) | sí | Busca al abrir el lanzador. «Buscar ahora» busca en cualquier momento. |
| Actualizar el lanzador automáticamente (`auto_update_launcher`) | sí | Descarga el lanzador nuevo, comprueba su firma y lo instala sin preguntar. Aparece el aviso «El lanzador se actualizó a X.Y.Z» con «Reiniciar ahora» y «Al cerrar»: la versión nueva se abre al reiniciar, ahora o la próxima vez. |
| Actualizar el juego automáticamente (`auto_update_game`) | sí | Descarga, comprueba e instala el juego nuevo (el cambio atómico de arriba) y vuelve a leer el disco si cambia la `ExtractorVersion`. |

Qué hace cada búsqueda con lo que encuentra lo decide `src-tauri/src/auto_update.rs` (`plan`), por separado para el
lanzador y para el juego:

- Nada nuevo: nada.
- Con la opción apagada, o si esta copia no puede instalarlo sola (una compilación sin clave de firma, un lanzador
  que no se abrió desde su AppImage, un juego que aún no se instaló desde el disco): se ofrece con el botón de
  siempre («Actualizar el lanzador», «Actualizar (n MB)»).
- Con la opción encendida, si el juego está en marcha (o hay otra tarea): espera a que termine y entonces lo instala.
  Nunca interrumpe una partida ni reinicia el lanzador mientras se juega.
- Si no: lo instala.
- Un lanzador ya instalado en esta sesión no se vuelve a descargar: queda el aviso de reiniciar.

Si una actualización falla (red, firma, SHA-256, espacio), se queda la versión actual: el juego solo cambia con el
`rename` final y el lanzador solo se reemplaza tras comprobar la firma. Un fallo automático no abre ningún diálogo:
sale un aviso breve y el botón «Actualizar» sigue ahí para reintentar. La pestaña enseña la hora de la última
búsqueda y su resultado («Al día», «Hay una versión nueva», «Actualizado a…» o el error con «Reintentar»); se guarda
en `settings.json` (`last_check`).

Probado de punta a punta en Linux (AppImage): un lanzador 0.1.0 encuentra el 0.1.1 en el servidor falso, lo
descarga, comprueba la firma, reemplaza su AppImage y, con «Reiniciar ahora», arranca como 0.1.1. Para repetirlo
hace falta una clave de firma desechable (`tauri signer generate`), dos AppImages firmadas con ella
(`packages/tooling/launcher.sh bundle --bundles appimage` con `DWE_LAUNCHER_PUBKEY` y `TAURI_SIGNING_PRIVATE_KEY`) y, solo en
esa compilación de prueba, `--config '{"plugins":{"updater":{"dangerousInsecureTransportProtocol":true}}}'`, porque el
actualizador de Tauri pide `https` y el servidor falso es `http`. La configuración del repositorio no lo lleva.

En Windows el instalador del lanzador cierra el programa al ejecutarse, así que el lanzador lo descarga y comprueba en
el momento y lo ejecuta al reiniciar o al cerrar.

El servidor es la URL de la pasarela con la que se compiló el lanzador (`DWE_LAUNCHER_GATEWAY` al compilar; en el
flujo de publicación, la variable del repositorio `DWE_BETA_GATEWAY`). Sin ella apunta a
`https://beta-gateway.invalid`, que no existe. `DWE_LAUNCHER_API` lo cambia para una ejecución (pruebas); no se guarda
en `settings.json`. Solo se acepta `https`, o `http` a este mismo ordenador (para las pruebas). La clave nunca se
envía a otra dirección que la del servidor: un archivo cuya URL apunte a otro sitio se rechaza, y al redirigir una
descarga a otro servidor `reqwest` quita la cabecera `Authorization` (lo prueba `tests/fake_release/`).

### La clave de la beta

Los probadores no necesitan cuenta de GitHub ni escribir nada: el lanzador lleva **dentro** la única clave compartida
de la beta y la envía a la pasarela (cómo crearla y cambiarla:
[pasarela de la beta](../../apps/beta-gateway/README.md)). No hay
campo, aviso ni pestaña para pegarla. La clave solo abre las versiones: no da ningún permiso en el repositorio.

**Es una barrera ligera, no un secreto.** El repositorio y sus versiones son públicos y la clave va en el programa que
se reparte: quien tenga el lanzador puede sacarla. Sirve para que la pasarela no conteste a cualquiera, nada más.

- **De dónde sale:** `release.yml` la compila dentro desde el secreto del repositorio `DWE_BETA_KEY`, que tiene el
  **mismo valor** que el secreto `BETA_KEY` de la pasarela (24 caracteres o más, sin espacios). El paso de
  comprobación del plan falla si falta o es más corta, y cada lanzador comprueba que su programa la lleva; ninguno de
  los dos la escribe en el registro. A mano: `DWE_LAUNCHER_BETA_KEY=<clave> packages/tooling/launcher.sh build` (el contenedor
  la recibe por nombre, nunca en la línea de órdenes) (o `packages/tooling/release_local.sh` de dw-engine con esa variable puesta).
- **Cuál envía**, la primera que haya: `DWE_LAUNCHER_BETA_KEY` en el entorno al ejecutarlo (pruebas, como
  `DWE_LAUNCHER_API`), la compilada dentro y, solo en una compilación a mano sin clave, la que un lanzador antiguo
  guardó en el llavero del sistema (servicio `dwe-launcher`, cuenta `beta-key`). Un lanzador con la clave dentro
  borra esa entrada del llavero una vez, sin avisar (`old_beta_key_removed` en `settings.json`).
- **Nunca se muestra:** no llega a la página, no se escribe en el registro y, si apareciera en un mensaje de error,
  se cambia por `[beta key]`.
- **Si la pasarela contesta `401`** (la clave cambió y este lanzador es de antes), el lanzador dice «El servidor de la
  beta ya no acepta este lanzador. Actualiza el lanzador o vuelve a instalarlo desde la última versión publicada.» y
  no pide ninguna clave. Para que no pase, al cambiar la clave la anterior sigue valiendo un tiempo
  (`BETA_KEY_PREVIOUS` en la pasarela), mientras los lanzadores se actualizan solos.
- **Cambiarla:** ver «Cambiar la clave» en el README de la pasarela. En corto: nueva clave en `DWE_BETA_KEY` y en
  `BETA_KEY`, la vieja en `BETA_KEY_PREVIOUS`, publicar una versión y, cuando los probadores ya tengan el lanzador
  nuevo, borrar `BETA_KEY_PREVIOUS`.

### La clave de firma

El repositorio **no** tiene ninguna clave secreta; `tauri.conf.json` trae un marcador y una compilación sin clave
pública rechaza todas las actualizaciones (lo dice en los ajustes). Para crear la clave de verdad, una vez y fuera del
repositorio:

```bash
packages/tooling/launcher.sh shell "tauri signer generate -w /ruta/fuera/del/repo/dwe.key"
```

Pide una contraseña. Guarda `dwe.key` y la contraseña en un gestor de contraseñas: si se pierden, los lanzadores ya
repartidos no aceptarán más actualizaciones. Después:

- en GitHub, el secreto `DWE_SIGNING_KEY` con el texto de `dwe.key`, `DWE_SIGNING_KEY_PASSWORD` con la contraseña y la
  variable `DWE_SIGNING_PUBKEY` con el texto de `dwe.key.pub`;
- para compilar a mano, `DWE_LAUNCHER_PUBKEY="$(cat dwe.key.pub)" packages/tooling/launcher.sh build` y, para firmar,
  `TAURI_SIGNING_PRIVATE_KEY="$(cat dwe.key)" TAURI_SIGNING_PRIVATE_KEY_PASSWORD=...` (el texto, no la ruta: el
  contenedor solo ve el repositorio).

Los tests crean su propia clave de usar y tirar en cada ejecución.

## Jugar

«Jugar» ejecuta `bin/dwe-game --content <datos>/content` desde la carpeta de la versión instalada (el juego encuentra
sus paquetes en `packs/` junto a `bin/`), con la salida en `<datos>/logs/game.log`, y oculta el lanzador. En Windows
lo arranca sin ventana de consola. Si el jugador eligió otra carpeta de datos, añade
`--saves <datos>/saves --reports <datos>/reports`; con la de por defecto las partidas quedan en la carpeta del juego. Cuando el juego
termina, el lanzador vuelve; si terminó con error, muestra las últimas 30 líneas de su registro.
Dos códigos de salida tienen su propio mensaje. El 113 (desde 0.1.0-beta.1133, o una compilación que no es una versión)
significa que la tarjeta gráfica dejó de responder: pide actualizar el controlador y, cuando aplican, sugiere el modo
Vulkan 1.2 (apagado y conocido por ese juego) y el controlador por software del paquete (no usado en esa partida). El 113
de un juego anterior recibe el mensaje genérico, porque nunca lo devolvía a propósito. El 0xCFFFFFFF
significa que Windows cerró el juego porque se colgó.
El 114 significa que ninguna ruta de Vulkan de la tarjeta pudo crear el dispositivo ([rhi](https://docs.project-folder.com/es/modules/engine/rhi)). El
diálogo muestra una explicación sencilla; el final del registro queda bajo «Mostrar detalles técnicos», cerrado de
entrada, y «Copiar detalles» lo copia igual para un reporte. Ningún código de Vulkan forma parte del mensaje; todo
diálogo de salida con registro funciona así.

**Pasos gráficos.** En el modo de arranque automático, un arranque que falla por los gráficos baja el siguiente un
paso sin preguntar (`graphics_step.rs`): la tarjeta como la elige el juego (1.4 o 1.3), la tarjeta en 1.3
(`--vulkan13`, solo cuando la tarjeta ofrece 1.4 y el juego conoce el flag, desde 0.1.0-beta.1136), la tarjeta en el
modo compatible 1.2 (`--compatible`) y, por último, el controlador por software del paquete. Un arranque falla por los
gráficos cuando sale con 114, o con 113 o un cuelgue de Windows en sus primeros 90 s; un dispositivo perdido después es
un cierre durante la partida y conserva el paso. El diálogo dice qué paso usará el siguiente arranque y dónde volver
atrás. El paso se guarda en `settings.json` (`graphics_step`, con la tarjeta y el controlador en que pasó,
`graphics_step_gpu`); Ajustes › General › Requisitos del equipo lo muestra con «Volver a usar la tarjeta gráfica», y
una comprobación que encuentra otra tarjeta u otro controlador (una actualización) lo devuelve a la tarjeta sola. Los
modos de arranque manuales lo ignoran.

## Informes de cierres

Cuando el juego se cierra con un error, o el ordenador se apaga mientras se juega, el lanzador guarda un informe y, si el
jugador acepta, lo envía al servidor del equipo ([informes de cierres](../../apps/crash-reports/README.md)), que mantiene una
incidencia por fallo distinto en un repositorio privado.

- **Se pregunta una sola vez**, en el mensaje del primer fallo. La respuesta es `crash_reports` en `settings.json` y se cambia
  con el interruptor de Ajustes → General. Sin un sí, nada sale del ordenador. Los informes que esperaban salen con el sí.
- **El código** del mensaje (como `K7F3`) es el del informe: el jugador se lo da al equipo y el equipo encuentra el informe.
- **Qué se envía:** cómo terminó el juego, el final de `game.log`, la tarjeta gráfica y su controlador, el sistema, las
  versiones, el mapa y lo que el sistema anotó del fallo. Antes se quitan los nombres de las carpetas, la ruta de la carpeta
  de datos, las claves y los tokens. `crash_player` es un número al azar, solo para contar una vez cada ordenador.
- **El ordenador se apagó:** `logs/session.json` existe mientras corre un juego. Si sigue ahí en el siguiente arranque, el
  ordenador se ha reiniciado desde entonces y no se apagó en orden, también es un informe. En Windows el motivo sale del
  registro de eventos (pantalla azul, corte de luz, fallos del controlador o del equipo); en Linux, del diario del arranque
  anterior.
- **La caja negra:** el juego recibe `DWE_BLACK_BOX=<datos>/logs/black-box.log` y escribe ahí qué está haciendo cada pocos
  segundos, para que quede algo cuando se va la luz. Un juego que no conoce la variable la ignora.
- **En disco:** `logs/crashes/<fecha>-<código>/` tiene `report.json`, `game.log` y, cuando el servidor lo recibió, `sent`. Se
  guardan los diez últimos.
- **Adónde va:** la dirección incluida al compilar con `DWE_LAUNCHER_CRASH_REPORTS` (`release.yml` la toma de la variable
  `DWE_CRASH_REPORTS`); el mismo nombre en el entorno la cambia para una ejecución. Una compilación sin ella, y Android, ni
  preguntan ni envían.

## La interfaz del juego

Ajustes › General › Interfaz elige los menús con los que abre el juego: **Orion** (la nueva; la interfaz
`modern` del juego) o la **Clásica** (`default`), que conserva sus skins, elegidas dentro del juego. Es la opción del propio
juego (`ui_addon` en su `settings.yaml`), así que el lanzador y el juego muestran siempre lo mismo y vale la última elección
hecha en cualquiera de los dos. Las dos imágenes pequeñas son dibujos propios (`ui/art/interface/`), sin palabras.

**Cuándo se ofrece.** Solo si el juego instalado dice que puede abrir la nueva (`game_interface/package.rs`); si no, la
tarjeta no está y no se escribe nada. El paquete del juego tiene que traer las dos cosas:

- `UI_ADDONS` en su raíz, junto a `EXTRACTOR_VERSION`: los identificadores de las interfaces que esa compilación puede
  abrir, uno por línea, con `modern` entre ellos. El empaquetado lo escribe solo cuando el backend de esa interfaz está
  enlazado en el programa; el paquete de la interfaz por sí solo no prueba nada, porque sin el backend el juego vuelve a la suya.
- `packs/ui_modern.pak` (o la carpeta suelta `packs/ui_modern/`); en macOS, en `Resources/packs/` de la aplicación.

En Android basta el asset `assets/UI_ADDONS` del APK, porque el juego copia los paquetes del APK al arrancar.

**La predeterminada** es la clásica: no se escribe nada hasta que el jugador elige. Un solo interruptor, `PRESET_FOR` en
`game_interface/constants.rs`, puede repartir la nueva más adelante: justo antes de Jugar, el lanzador escribiría
`ui_addon: modern` si el juego la trae y el jugador nunca eligió. La línea escrita es la propia marca, así que pasaría una
sola vez: volver a la clásica, aquí o en el juego, se respeta.

| `PRESET_FOR` | Conserva lo que tiene | Recibe la nueva, una vez |
|---|---|---|
| `Nobody` (ahora) | Todo | Nadie |
| `WhoNeverPicked` | `ui_addon`, o una skin de la clásica (`ui_skin`; el juego la pregunta en su primer arranque) | Un archivo sin ninguna de las dos, o sin archivo |
| `EverybodyOnce` | `ui_addon` | Todos los demás, también con una skin elegida |

Una interfaz que no es ninguna de las dos (la de otra persona) se conserva y la tarjeta lo dice. Se escribe con las reglas de
las demás claves ([cuándo se escribe](#android-ajuste-gráfico-e-inicio-automático)): el resto de líneas queda igual, una copia
la primera vez y nunca mientras el juego corre. Un archivo que no se lee como texto no se toca.

**Al volver a una versión que no la trae.** La tarjeta desaparece y `ui_addon: modern` queda en el archivo: el juego no
encuentra esa interfaz, abre con la suya y lo avisa unos segundos en cada arranque. La siguiente actualización devuelve la elección.

## Requisitos del equipo

El jugador no instala nada: el paquete del juego trae lo que necesita y el lanzador comprueba el equipo antes de que
haga falta (`src-tauri/src/system_check/`). Lo mira al abrirse, después de cada tarea (instalar, actualizar, volver a
la versión anterior), antes de leer el disco y antes de jugar, y cuando el jugador pulsa «Comprobar de nuevo» en
Ajustes › General › Requisitos del equipo.

| Qué | Cómo se comprueba | Qué ve el jugador |
|---|---|---|
| Espacio libre | El del disco donde está `<datos>` (la carpeta existente más cercana): `statvfs` en Linux y macOS, `GetDiskFreeSpaceExW` en Windows. Leer el disco necesita unos 3 GB (la copia parcial, el archivo descomprimido y la descarga del juego); jugar, unos 200 MB. | Si falta, «Falta espacio en el disco» en el inicio con cuánto hace falta, dónde y cuánto hay, y los botones «Comprobar de nuevo» y «Elegir otra carpeta». Leer el disco y «Jugar» se niegan con `no-space` en vez de fallar a medias. |
| Tarjeta gráfica | `dwe-game --check-system` del juego instalado (abajo), primero con los controladores del equipo. | Si sirve, la tarjeta, su controlador y la versión de Vulkan que informa (`api`); el juego mismo elige la ruta 1.3 o 1.4 al arrancar. Si la tarjeta solo sirve en el modo compatible 1.2 (un controlador antiguo), el juego usa ese modo por su cuenta: un aviso «Modo gráfico compatible» que dice que no hay que cambiar nada y ofrece la página de controladores del fabricante, y una etiqueta «Gráficos compatibles» arriba. Si ninguna tarjeta sirve, el juego arranca igual **sin tarjeta gráfica** (abajo): un aviso que se cierra con «Entendido», una etiqueta «Sin tarjeta gráfica» arriba y el botón del controlador del fabricante. |
| Nada puede mover el juego | Ni las tarjetas del equipo ni el controlador por software del paquete (o el paquete no lo trae: macOS por ahora). | «Tu tarjeta gráfica no puede mover el juego»: qué hacer, el botón de la página de controladores del fabricante (NVIDIA, AMD o Intel, según el `vendor` de la tarjeta; las tres si no se sabe), en Windows también «Abrir Windows Update», y «Comprobar de nuevo». Pulsar «Jugar» sigue intentando arrancar: el juego escribe el motivo en su registro y el lanzador muestra el final. |

**El porqué, en palabras del jugador.** Todos los avisos gráficos, la página de requisitos y el diálogo tras un
arranque fallido muestran el [diagnóstico gráfico](https://docs.project-folder.com/es/architecture/graphics-diagnosis) en vez de un texto
general: la razón exacta con los nombres reales (tarjeta, controlador instalado y necesario, el overlay que estorba, la
tarjeta dedicada sin usar de un portátil), si lo arregla un controlador o la tarjeta no puede, pasos numerados con
botones a la página correcta (controladores del fabricante, Windows Update, configuración de gráficos de Windows), qué
hace el juego mientras tanto, las otras razones encontradas y los detalles técnicos tras «Mostrar detalles técnicos»
con «Copiar detalles» para un informe listo. Una tarjeta que funciona pero es integrada, con poca memoria o no es la
dedicada del portátil recibe una vez por tarjeta el aviso «Tu tarjeta gráfica funciona, con un consejo». Lo llevan la
línea `diagnosis=<json>` de la sonda y la línea `dwe-diagnosis 1 <json>` del registro del juego; `DWE_GRAPHICS_REASON`
pasa la primera razón al aviso del propio juego.

**Tarjetas débiles o antiguas.** Con tarjeta gráfica el juego necesita Vulkan 1.3, o Vulkan 1.2 con dynamic rendering
y synchronization2 (el modo compatible, casi todos los controladores desde 2020). Una tarjeta integrada o en modo
compatible arranca con el ajuste Equilibrado y la calidad automática encendida, y baja sola a Rendimiento cuando los
fotogramas siguen lentos; Opciones › Gráficos muestra el modo, la tarjeta y por qué se eligió el nivel
([modo software](https://docs.project-folder.com/es/architecture/software-mode#tarjetas-gráficas-poco-potentes-y-ajustes-gráficos)). Una
tarjeta potente arranca como antes. Sin tarjeta, el mínimo es un procesador de 64 bits con 4 hilos a 3 GHz y AVX2 y
4 GB de memoria.

**`dwe-game --check-system`** (`packages/engine/rhi/src/SystemCheck.hpp`) crea una instancia de Vulkan y elige
GPU con la misma versión (1.3) y las mismas funciones que `Device::create` (`renderer_requirements.hpp`), sin ventana,
sin contenido y sin crear el dispositivo; tarda menos de un segundo con un controlador normal. Escribe en la salida
estándar líneas `clave=valor` bajo la cabecera `dwe-check-system 1`: `result` (`ok`, `no-vulkan`, `no-device`,
`unsuitable`), `detail`, `devices` y, si hay GPU, `gpu`, `vendor` (id PCI), `kind` (`discrete`, `integrated`,
`virtual`, `software`, `other`), `api` y `driver`; sale con 0 solo si es `ok`. Cuando ninguna sirve nombra la mejor de
las que hay, para saber de qué fabricante es el controlador. La rama que limita las opciones de las compilaciones de
distribución tiene que dejar pasar `--check-system`. El lanzador le da 20 s; sin respuesta (un juego anterior a la
opción, que dice «bad argument») juega como antes. Con `--compatible` acepta Vulkan 1.2 cuando el controlador tiene
las extensiones de renderizado dinámico y synchronization2. Sin él, una GPU que no pasa el mínimo 1.3 se comprueba otra
vez con ese, como el propio juego cae a él: `result=ok` con `floor=1.2` (y el fallo de 1.3 en `detail`) significa que
la tarjeta sirve en el modo compatible. Para un juego anterior a ese respaldo el lanzador prueba `--compatible` por su
cuenta y, si pasa, añade el flag a «Jugar»: la tarjeta en modo 1.2 va antes que el controlador por software.

**Sin tarjeta gráfica.** El paquete trae el cargador de Vulkan (en Linux, `lib/libvulkan.so.1`, que el juego
busca primero; en Windows, `bin/vulkan-1.dll`) y el controlador de Vulkan por software de Mesa, lavapipe, en
`lib/lavapipe/` ([guía de la beta en Linux](guides/beta-linux.md), [guía de Windows y
macOS](guides/beta-windows-macos.md)). Si la primera comprobación no encuentra GPU que sirva, el lanzador
repite `--check-system` con `VK_DRIVER_FILES` (y `VK_ICD_FILENAMES`) apuntando al manifest de lavapipe:
`lvp_icd.json` en Linux, `lvp_icd.x86_64.json` en Windows. En Linux añade `LD_LIBRARY_PATH` con esa carpeta; en
Windows, `PATH`. Si así sirve, arranca el juego con ese mismo entorno. Va más lento (lo dibuja el procesador),
pero el juego arranca en una máquina virtual o con un controlador viejo o ausente. Los scripts del paquete
(`dwe` en Linux, `dwe.cmd` en Windows) hacen lo mismo para quien juega sin lanzador. Un equipo cuyo único Vulkan
es uno por software del sistema (llvmpipe) también ve el aviso, sin cambiar de controlador. Dentro del juego sigue el
[modo software](https://docs.project-folder.com/es/architecture/software-mode): un ajuste ligero, calidad automática, su propio aviso y los
requisitos mínimos medidos con lavapipe.

**Interruptores gráficos.** Ajustes › General › Requisitos del equipo tiene dos interruptores, apagados por defecto,
que añaden un flag del juego a cada arranque:

| Interruptor | Flag | Qué hace |
|---|---|---|
| Modo Vulkan 1.2 | `--compatible` | Fuerza el modo compatible 1.2 en cada arranque, también en una tarjeta que mueve 1.3. Ya no hace falta para una tarjeta antigua: el juego y el lanzador eligen ese modo por su cuenta cuando solo ese sirve. |
| Modo de bajo rendimiento | `--low-performance` | Cada arranque empieza con el preset gráfico más ligero; las opciones del juego pueden cambiar cada una durante la partida. |

Un juego anterior a un flag rechaza toda la línea de órdenes («bad argument»), así que el lanzador solo pasa cada flag
a los juegos que lo conocen: los dos desde 0.1.0-beta.1127 (una compilación de desarrollo los recibe). Volver a la
versión anterior no rompe «Jugar». Los lanzadores antiguos pueden seguir pasando `--rdna2-safe`, que el juego acepta e
ignora; este lanzador ya no tiene ese interruptor, y un `rdna2_safe_mode` que quede en `settings.json` se conserva
pero no se usa.

**Opciones manuales de arranque.** En Ajustes › Avanzado › Arranque del juego se puede dejar de depender de esa
comprobación: «Modo de arranque» elige Automático (el de arriba), Sin comprobar (arranca con el controlador del
sistema, sin sondeo y sin cambiar de controlador) o el controlador por software del paquete (usa lavapipe sin sondeo,
para probar aunque la detección diga otra cosa; un paquete sin lavapipe, como el de macOS, arranca con el del
sistema). También se pueden escribir argumentos extra del juego y variables de entorno (`NOMBRE=valor`, una por línea,
hasta 32 de cada); las del jugador se aplican después de las del controlador por software, así que pueden corregir un
`VK_DRIVER_FILES` mal detectado. Las líneas que no se entienden se ignoran, nunca impiden jugar, y nada de esto se pasa
al sondeo: solo cambia el arranque del juego. Se guarda en `settings.json`, que conserva los campos que escribió un
lanzador más nuevo, y un modo de arranque desconocido ahí se lee como Automático.

**AppImage.** El arranque de la AppImage pone sus carpetas delante de `XDG_DATA_DIRS`, donde el cargador de Vulkan
busca los controladores del equipo; el lanzador las quita del entorno de `--check-system` y del juego
(`outside_appimage`).

**.deb.** Recomienda `mesa-vulkan-drivers | vulkan-icd`, que apt instala por defecto: en un equipo con tarjeta AMD o
Intel sin el controlador de Vulkan de Mesa, así se juega con la tarjeta y no sin ella. La AppImage no
puede instalar nada y se apoya en jugar sin tarjeta gráfica.

**Windows.** El instalador trae WebView2 y el paquete del juego `vulkan-1.dll`; los controladores de las tarjetas no
se pueden instalar con seguridad desde el lanzador. El paquete trae lavapipe en `lib/lavapipe/`, así que sin una
tarjeta que sirva se juega sin tarjeta gráfica (más lento) y se ve el aviso de arriba. Actualizar el
controlador de la tarjeta (o Windows) devuelve el rendimiento. No se reparte `dzn`: la compilación disponible no
ofrece `descriptorIndexing` ni `bufferDeviceAddress`, que el juego exige incluso en ese modo.

`DWE_LAUNCHER_FREE_BYTES=<bytes>` finge el espacio libre, para ver las pantallas de espacio sin llenar un disco; con
`VK_DRIVER_FILES=/no/existe.json` en el entorno del lanzador la primera comprobación no encuentra GPU (sin tarjeta
gráfica si el juego trae `lib/lavapipe`; si no, aviso e intento de arranque, o arranque directo con el modo
manual «Sin comprobar»).

## Carpetas

| Ruta | Qué es |
|---|---|
| `~/.config/indie-modding-games/dwe-launcher/settings.json` | Ajustes del lanzador (carpeta de datos, idioma, disco recordado). Nunca la clave ni el servidor. En Windows `%APPDATA%\indie-modding-games\dwe-launcher\`, en macOS `~/Library/Application Support/indie-modding-games/dwe-launcher/`. |
| `<datos>` | Por defecto la del juego, `~/.local/share/indie-modding-games/dwe` (`$XDG_DATA_HOME`; en macOS `~/Library/Application Support/indie-modding-games/dwe`), así que el juego arrancado sin lanzador ve lo mismo. En Windows, `%LOCALAPPDATA%\indie-modding-games\dwe`: lo instalado no va al perfil itinerante, y las partidas siguen en la carpeta del juego (`%APPDATA%\indie-modding-games\dwe`). |
| `<datos>/game/versions/`, `state.json` | Las versiones instaladas del juego. |
| `<datos>/content/` | Lo leído del disco, como lo deja la pantalla de primer arranque: `base.pak`, `ui_original/` e `install.yaml`. |
| `<datos>/content.partial/`, `content.convert/` | Trabajo de una lectura del disco y de la conversión de un paquete base suelto; se borran al acabar. |
| `<datos>/logs/launcher.log`, `game.log` | El registro del lanzador y la salida de la última partida. |
| `<datos>/logs/crashes/`, `session.json`, `black-box.log` | [Informes de cierres](#informes-de-cierres): los diez últimos fallos, el juego en marcha y qué estaba haciendo. |
| `<datos>/addons/<id>/`, `addons.json` | Los complementos instalados y su estado (activo, permisos aceptados). |
| `<datos>/addon-storage/<id>.json` | El almacén de cada complemento (256 KB como mucho). |
| `<datos>/custom-images/originals/`, `originals.stamp` | Las imágenes del disco que escribe `dwx export-images`, y de qué versión del juego y lectura del disco salen. |
| `<datos>/custom-images/pack/`, `state.json` | El paquete de imágenes del jugador (capa `user`) y si está encendido. `incoming/` es la carpeta de paso al copiar. |
| `<datos>/extras/` | Los paquetes propios del equipo, su registro (`state.json`) y lo que se está descargando ([Contenido propio](#contenido-propio)). |
| `<datos>/species/<autor.nombre>/`, `load_order.yaml`, `load_report.yaml` | Las especies instaladas, las encendidas en orden de carga (las escribe el launcher) y lo que el juego dejó fuera (lo escribe el juego). `.staging/` es la carpeta de paso al instalar. |

`DWE_LAUNCHER_GAME_DIR=<carpeta>` usa un paquete ya descomprimido (por ejemplo el de `package_linux.sh`) en vez de
las versiones instaladas: sirve para probar sin publicar nada.

## Compilar y probar

Todo corre en la imagen `dwe-launcher-dev` (`.devcontainer/launcher.Dockerfile`: Rust estable, Node LTS con la CLI
de Tauri, WebKitGTK 4.1 y libsoup 3); el host solo ejecuta el resultado.

```bash
packages/tooling/launcher.sh image    # la imagen
packages/tooling/launcher.sh test     # cargo test (unidad y servidor falso) y clippy
packages/tooling/launcher.sh build    # build/launcher/release/dwe-launcher
packages/tooling/launcher.sh bundle   # AppImage, .deb y sus firmas (necesita la clave privada)
packages/tooling/launcher.sh bundle-windows   # el instalador de Windows (NSIS) y su firma, compilado desde Linux
```

El `.dmg` de macOS solo se compila en un Mac (el flujo de publicación).

Con `DWE_BUILD_SLOTS=<carpeta de cerrojos>` cada compilación espera uno de los dos huecos de compilación de la
máquina, compartidos con las demás compilaciones pesadas. Las fuentes se copian del paquete del juego (`engine/packages/content/packs/game/ui/fonts`) al compilar.

Cada paquete del lanzador lleva `LICENSE` (la licencia MIT del proyecto) y `THIRD_PARTY_NOTICES.txt`: las licencias
de los crates de Rust con los que se compila (los de `cargo metadata` para ese sistema, con sus archivos `LICENSE*`,
`COPYING*` y `NOTICE*`) y la de la fuente. `packages/tooling/launcher.sh` los escribe en `src-tauri/notices/` (fuera de git)
antes de compilar, con `engine/packages/tooling/package/third_party_notices.py`, y Tauri los copia al paquete
(`bundle.resources`: junto al programa en Windows y Linux, en `Contents/Resources` en macOS). La interfaz no usa
paquetes de npm. El flujo de publicación falla si un paquete no los lleva.

La interfaz no se minifica: sus HTML, CSS y JavaScript ocupan unos 200 KB (55 KB con gzip), Tauri los mete en el
programa comprimidos con brotli y los sirve desde memoria, así que minificar ahorraría unos pocos KB de un instalador
de varios MB y obligaría a añadir npm y un empaquetador, y a depurar código ilegible en las herramientas del
navegador. Se revisará si la interfaz crece mucho.

Los tests de Rust cubren el manifiesto, la comparación de versiones, el SHA-256 y la firma, la instalación con
cambio atómico y vuelta atrás, el desempaquetado de `.zip` y `.7z`, la hoja CUE, el registro `install.yaml` (con el
formato del juego) y una extracción con un `dwx` falso; `tests/fake_release/` levanta un servidor que contesta como
la pasarela y prueba la descarga sin clave, con clave, con un archivo alterado, con otra firma y redirigida a otro
servidor (que no recibe la clave); `through_the_beta_gateway` hace lo mismo a través de la pasarela de verdad
(`apps/beta-gateway` con node) delante de `fake_release_server.py` como GitHub. `tests/addons_bridge.rs` prueba
que un complemento no alcanza ningún comando con privilegios ni la clave. La pasarela tiene sus propias pruebas
(`node --test apps/beta-gateway/`).

`node --test 'apps/launcher/tests/ui/*.test.mjs'` abre la interfaz en un Chrome sin ventana (`CHROME` elige otro
ejecutable) con un backend inventado (`tests/ui/fake-backend.js`): cada camino que lleva a una sección, el foco, el teclado
y el mando, la imagen de cada hora, y que ningún nombre se corte en ningún idioma en una ventana, una ventana estrecha y un
móvil. En cinco formas de teléfono, de pie, de lado y plegado, comprueba también que cada sección cabe, que lo que se
pulsa mide al menos 44 px, y que el botón atrás del sistema cierra lo que esté abierto y luego vuelve a Inicio. Necesita
Node 22 o posterior y ningún paquete.

Para probar a mano, `apps/launcher/tools/fake_release_server.py <carpeta> --port 8765` sirve como versiones las
subcarpetas de `<carpeta>` (sus archivos y `notes.md`; un archivo llamado `withdrawn` la vuelve prerelease); se arranca el lanzador con
`DWE_LAUNCHER_API=http://127.0.0.1:8765`, o la pasarela delante (ver su README, «Probar en local»).

## Versiones

Este repositorio compila el lanzador; las versiones de [dw-engine](https://github.com/Indie-Modding-Games/dw-engine) lo
publican. Los lanzadores instalados leen el juego y sus propias actualizaciones de las versiones de dw-engine (a través
de la pasarela de la beta). Los APK llevan el paquete del juego de una release de
[dw-android](https://github.com/Indie-Modding-Games/dw-android), que se construye a partir de una versión de dw-engine,
así que una versión sale en este orden: dw-engine, dw-android, este repositorio y luego el `launcher-version` de
dw-engine. Paso a paso:

0. Una versión de dw-engine y luego la release de dw-android para su etiqueta (con el submódulo de dw-android movido
   antes a la etiqueta; su **Actions > Release** publica `dwe-android-game-<versión>.tar.xz` y `SHA256SUMS` con esa
   misma etiqueta).
1. Sube la versión del lanzador (`tauri.conf.json`, `Cargo.toml` y `Cargo.lock` a la vez; el `launcher-version` del CI
   comprueba que está por encima de toda versión ya publicada) y fusiona.
2. Corre **Actions > Release** aquí. Compila el AppImage y el `.deb`, el instalador de Windows, el paquete universal de
   macOS y un APK por ABI de Android, sin firmar, y los publica como la versión `v<versión>`. Los APK llevan el paquete
   del juego de la release más nueva de dw-android que tenga `dwe-android-game-<versión>.tar.xz` (comprobado contra su
   `SHA256SUMS`), o el de la etiqueta de dw-engine que se pase en la entrada `engine_release` de la ejecución. La versión
   sale sin esperar al Mac: sus archivos se suman cuando acaba ese trabajo, y **Re-run failed jobs** los añade si GitHub
   no tenía ninguno libre.
3. En dw-engine, pon esa versión en `packages/tooling/package/launcher-version` y fusiona. Su siguiente versión trae
   estos archivos, los firma con la clave de las versiones (y los APK con el keystore), escribe `latest.json` y los
   publica con el juego. Los lanzadores instalados se actualizan desde ahí.

[MIGRATION.md](../../MIGRATION.md) explica por qué los archivos siguen saliendo por las versiones de dw-engine, y la
[página del lanzador](https://docs.project-folder.com/es/modules/apps/launcher) de dw-engine explica su
workflow de versiones (las versiones, y cómo se retira una mala).

## Puntos de montaje de la interfaz

La interfaz se organiza en cuatro ranuras con nombre (`ui/js/slots.js`): `sidebar` (la barra lateral), `tabs` (las
páginas que ocupan el centro: hoy, las de los complementos), `news` (las tarjetas de la sección Novedades) y `settings` (las secciones de ajustes). Las piezas del lanzador se
registran ahí igual que lo hará un complemento. Las órdenes con privilegios (disco, descargas, extracción,
arrancar programas) están solo en `ui/js/api.js` y en los comandos de Rust (`src-tauri/src/commands/`); lo que una
pieza recibe para pintarse (`slotContext()`) no lleva ni la clave de la beta ni la ruta del disco.

## Complementos

Los complementos de la comunidad usan esas mismas ranuras. Cómo se hace uno, la API v1 y sus límites están en la
guía [Complementos del lanzador](guides/launcher-addons.md); aquí, cómo los aloja el lanzador:

- **Backend** (`src-tauri/src/addons/`): el manifiesto (`manifest.rs`), el desempaquetado seguro de carpetas y `.zip`
  (`package.rs`: rutas que salen, enlaces, tamaño y número de archivos), la instalación en dos pasos con el aviso de
  permisos (`mod.rs`, con los comandos en `src/addon_commands.rs`: `addon_inspect` prepara y enseña,
  `addon_install` instala solo si el jugador acepta), el
  almacén (`storage.rs`), `net.fetch` (`net.rs`, un cliente aparte sin clave ni cookies) y el puente (`bridge.rs`),
  que solo conoce las llamadas de la API v1 y vuelve a comprobar en cada una que el complemento esté activo y tenga
  el permiso.
- **Esquema propio** `dweaddon` (`protocol.rs`): sirve solo la carpeta de cada complemento activo, con una CSP
  estricta por complemento. La CSP del lanzador solo deja cargar marcos de ese esquema.
- **Interfaz** (`ui/js/addons.js`): cada complemento corre en `<iframe sandbox="allow-scripts">` (origen opaco, sin
  IPC de Tauri, que solo existe en la página principal). Sus mensajes se reconocen por el marco que los manda, se
  limitan a 40 por segundo y solo pasan al backend las llamadas de la API. Los marcos nunca se mueven en el DOM (eso
  los recargaría): las pestañas y secciones se ocultan y muestran.
- **Modo seguro:** `--safe-mode`, Ajustes → Avanzado o el aviso que aparece si el lanzador no se cerró bien la última
  vez con complementos activos (lo detecta un archivo `running` en la carpeta de ajustes que se borra al salir).
- Los ejemplos: `apps/launcher/addons/example-notes/` («Notes») y `apps/launcher/addons/test-fetch/` (prueba de
  `net.fetch` y del aislamiento contra el servidor falso). El cliente del puente está en `apps/launcher/addons/sdk/`.

## Imágenes personalizadas

La sección Imágenes (`src-tauri/src/custom_images/`, `src/image_commands.rs`, `ui/js/custom-images.js`) gestiona un
único paquete de la capa `user` en `<datos>/custom-images/pack`. Mientras está encendido y tiene imágenes, «Jugar»
arranca el juego con `--mods` apuntando a él. Las reglas, los nombres y cómo las dibuja el juego están en la guía
[Imágenes personalizadas](https://docs.project-folder.com/es/guides/custom-images).

- **Preparar:** la primera vez que se abre la sección, o cuando cambian la versión del juego o el disco leído,
  `images_prepare` ejecuta `dwx export-images` sobre el contenido (con los paquetes del equipo, para los nombres en
  el idioma del lanzador) hacia `originals/`. Pide 400 MB libres.
- **Comprobar:** cada archivo se reconoce por su ruta desde la primera carpeta `map/` o `texture/` (sin distinguir
  mayúsculas, `\` vale como `/`) y tiene que ser una de las originales. Se lee solo la cabecera del PNG: la misma
  proporción, de 1 a 8 veces, y una sola escala por mapa. Lo que no es PNG se ignora en la carga en bloque; lo que es
  igual a la original se omite. Las rutas que salen de la carpeta se rechazan.
- **Cargar:** `images_inspect` enseña el resumen sin escribir nada; `images_apply` copia por `incoming/`. Una carpeta
  se recorre hasta 16 niveles y 20000 archivos; un `.zip` solo con nombres que no salen de él; 256 MB por archivo.
- **La lista:** `images_overview` agrupa los mapas por las letras de su id (el juego no tiene datos de zonas) con el
  nombre más repetido del grupo, y las imágenes por carpeta. Las miniaturas son URL `data:` de `images_thumbnail`.
- **Exportar:** copia `originals/` en una carpeta nueva `dwe-images` (o `-2`, `-3`...) con `README.txt`
  (`src-tauri/src/custom_images/readme_es.txt` en español, `readme_en.txt` en cualquier otro idioma) y `maps.tsv`.

Los tests: `custom_images/tests.rs` y `the_players_images_are_mounted_while_they_are_on` en `launch.rs`.

## Especies

La sección Especies (`src-tauri/src/species/`, `src/species_commands.rs`, `ui/js/species/`) gestiona las carpetas de
especies de `<datos>/species/`. Cuando esa carpeta existe, «Jugar» añade `--species <datos>/species` si el juego lo acepta:
antes de jugar el launcher le pregunta con `--launcher-flags`, que lista las opciones que acepta
(`src-tauri/src/game_flags.rs`, `LauncherFlags` en `apps/game/src/options.hpp`). Un juego más viejo rechaza la pregunta y
no recibe `--species`; una compilación que no es una versión y el juego incluido en Android aceptan todas las opciones.

- **Instalar:** `species_install` toma un `.zip` con la carpeta de la especie en su raíz o como su única carpeta. Se
  descomprime en `.staging/` con los límites y comprobaciones de los complementos (`src/safe_zip.rs`: ninguna ruta
  que salga de la carpeta, ni enlaces ni barras invertidas) más los del juego: solo `.yaml`, `.glb`, `.png` y `.ogg`,
  64 MB y 256 archivos como máximo. Después `species.yaml` debe tener `format: 1`, un id `autor.nombre` igual al nombre
  de la carpeta y un nivel de 0 a 6, y deben estar `model.glb` (glTF binario), `contract.yaml` y `text/en.yaml`. Un PNG
  de `model.glb` mayor que 2048 × 2048 se rechaza con `species-texture-too-big` y su tamaño (`src/species/glb.rs` lee
  las cabeceras PNG). La carpeta reemplaza a una anterior con el mismo id y el id va el último en `load_order.yaml`.
- **Orden de carga:** `load_order.yaml` (`format: 1`, `enabled: [...]`) lista las especies encendidas, en orden; una
  carpeta que no aparece está instalada pero apagada. Sin el archivo el juego carga todas las carpetas por nombre, así
  que la primera escritura las deja todas encendidas. `species_set_enabled`, `species_move` y `species_remove` lo
  cambian.
- **La lista:** `species_list` da de cada especie el nombre en el idioma del launcher (`text/<idioma>.yaml`, si no
  inglés), el nivel, su lugar en el orden, `requires`, lo que requiere y está apagado o falta, y qué especies instaladas
  la necesitan; quitar o apagar una que otras necesitan pregunta antes y las nombra.
- **Informe de carga:** el launcher arranca el juego con `--load-report <datos>/load_report.yaml` junto a `--species`;
  el juego lo escribe cada vez que arranca (formato 2: `notes` con referencia, tipo, qué, por qué y plan B, y
  `essentials`, [Contenido opcional](https://docs.project-folder.com/es/architecture/optional-content)). La sección muestra las notas con su plan
  B; una especie que el informe marca como imprescindible lleva la etiqueta «Necesaria para el juego» y no se puede
  quitar ni apagar (`species-essential`). Se sigue leyendo un informe en `<datos>/species/` de un juego anterior.
- **Guía:** «Guía paso a paso», junto al botón de instalar, abre [una especie nueva, paso a paso](https://docs.project-folder.com/es/modding/new-species)
  en el navegador, en español si el launcher está en español y en inglés si no. Al cerrarse el juego la sección vuelve
  a leer la lista y el informe (`forgetSpecies`), así que el informe de la partida recién jugada ya está.
- **Android:** el selector de archivos da una dirección `content://`; `species_install` la copia antes a la carpeta de
  especies (`android::open_picked`) y borra la copia tras instalar.

Los tests: `species/tests/` y `the_species_folder_is_mounted_with_its_load_report_when_there_is_one_and_the_game_knows_the_flags` en
`launch.rs`.

## Expansiones

La sección Expansiones (`src-tauri/src/expansions/`, `src/expansion_commands.rs`, `ui/js/expansions/`) gestiona las
[expansiones](https://docs.project-folder.com/es/modding/expansions) de `<datos>/expansions/<id>/`, cada una un paquete de la capa `mods`.

- **Instalar:** `expansion_install` toma un `.zip` con la carpeta del paquete, con el nombre de su id, como única
  carpeta (o sus archivos en la raíz del zip), o varias carpetas de paquetes y nada más. Se prepara y se mueve a su sitio como una especie
  (`safe_zip::install_staged`), con límites más grandes: 1 GB y 20000 archivos, 10 carpetas de profundidad y solo los
  tipos de archivo que carga el juego. `pack.yaml` debe tener un id de paquete, una versión `MAYOR.MENOR.PARCHE` y
  `layer: mods`; todo archivo fuera de `species/` debe dar un id de asset, toda carpeta de `species/` debe llamarse
  `autor.nombre` y el archivo de `license` que nombra debe estar. Una expansión nueva queda desactivada; una
  reinstalación conserva su lugar.
- **Orden de carga:** `load_order.yaml` (`format: 1`, `enabled: [...]`) como el de especies, pero sin el archivo no
  hay ninguna activada (`LoadOrder::opt_in`). `expansion_set_enabled`, `expansion_move` y `expansion_remove` lo
  cambian; quitar pregunta antes.
- **Lo que necesita cada una:** las `dependencies` de `pack.yaml`. Al activar una expansión se activa lo que necesita;
  al desactivarla o quitarla se desactivan las que la necesitan, y la página dice cuáles antes de hacerlo. Si algo
  falta o es demasiado viejo la fila lo dice, porque el juego deja fuera esa expansión, y no se monta.
- **La lista:** `expansions_list` da el `name`, la `description` y los `credits` de cada expansión en el idioma del
  launcher (si no, en inglés), su versión, la primera línea de su archivo de `license`, cuántas carpetas de especie
  trae y su lugar en el orden. Los botones ↑/↓ que cambian el orden solo se muestran con más de una expansión
  activada. La marca de cada fila es el icono de Expansiones con los colores del tema (una expansión no trae icono
  propio), con su lugar en el orden en una insignia mientras está activada (`css/components/expansions.css`).
- **Jugar:** «Jugar» añade un `--mods <datos>/expansions/<id>` por cada expansión activada, en orden, antes del
  `--mods` de las imágenes personalizadas. Todo juego acepta `--mods`; un juego anterior a las especies en paquetes
  rechaza una expansión con carpeta `species/` y la deja fuera con el motivo en su registro.
- **Android:** una dirección `content://` elegida se copia antes a la carpeta de expansiones, como para las especies
  (`species_commands::install_picked`).

Los tests: `expansions/tests.rs` y `the_expansions_that_are_on_are_mounted_in_order_before_the_images` en
`launch.rs`.

## Contenido propio

Las ilustraciones de cartas, las especies y las expansiones del equipo llegan solas, cifradas, desde un repositorio privado y a
través de la [pasarela](beta-gateway.md#el-repositorio-de-contenido). El código está en `src-tauri/src/extras/`,
`src/commands/extras.rs` y `ui/js/extras/`.

**Qué ve el jugador.** No tiene que pulsar nada. Después de instalar el juego, y en cada búsqueda de actualizaciones,
el lanzador descarga lo nuevo e Inicio muestra el avance en la fila de estado, donde salen las demás descargas.
Mientras tanto se puede jugar. Sin conexión, sin espacio o si el servidor no contesta no sale ningún aviso: queda una
línea en el registro y se intenta otra vez en la próxima búsqueda.

- **Qué se elige:** una versión del repositorio de contenido tiene `content-manifest.json` (firmado) y un archivo
  cifrado por paquete. Un paquete se toma cuando el juego instalado es su `min_game` o más nuevo y está lo que
  necesita (`needs`: el paquete del disco de cartas). Un juego más viejo no lo recibe, tampoco al volver a la versión
  anterior.
- **Qué se comprueba:** la firma del manifiesto, que no sea más viejo que uno ya visto, y el tamaño, el SHA-256 y la
  firma de cada archivo, con la misma clave pública que las actualizaciones. Luego se descifra (AES-256-GCM en trozos
  de 1 MiB), se desempaqueta al lado de su sitio y se cambia con un renombrado. Una descarga cortada sigue donde se
  quedó. Un paquete que falla tres veces se deja en paz hasta que cambie él o el lanzador.
- **Con el juego abierto** se descarga pero espera: entra cuando el juego se cierra.
- **Los paquetes** van a `<datos>/extras/packs/<id>/` y se montan debajo de las expansiones del jugador, que mandan.
- **Las especies** van con las del jugador en `<datos>/species/`, encendidas, y salen en la sección Especies como las
  demás. Una que el jugador apagó sigue apagada tras una actualización, una que quitó no vuelve, y una que instaló o
  cambió a mano no se toca (lo dice el registro).
- **Las expansiones** van con las del jugador en `<datos>/expansions/`, activadas, con las mismas reglas que las
  especies. Un paquete puede traer varios: la sección los muestra en una sola fila, «Incluye: …», y se activan,
  desactivan y quitan juntos. «Recuperar las quitadas» sale cuando se quitó alguna. No se descarga nada de una
  expansión que el jugador quitó o cambió a mano.
- **Con las actualizaciones automáticas apagadas** no llega nada solo; lo trae «Buscar ahora», en los ajustes.
- **`<datos>/extras/state.json`** guarda lo instalado; `downloads/` y `staging/` quedan vacías al terminar.

**La clave.** `DWE_LAUNCHER_CONTENT_KEY` (32 bytes en base64) se compila dentro, como la clave de la beta;
`release.yml` la toma del secreto `DWE_CONTENT_KEY`, avisa si falta y nunca la muestra. Una compilación sin ella no
pide nada y funciona como antes. Para cambiarla: poner la nueva en los dos repositorios, publicar un lanzador y después
el contenido. Un lanzador viejo conserva lo que tiene e ignora lo que no puede abrir. Para un APK hace falta además
`DWE_LAUNCHER_GAME_VERSION`, la versión del juego que lleva: sin ella no se instala contenido.

**Hasta dónde protege.** Los archivos del servidor no sirven sin la clave, y uno cambiado o más viejo se rechaza. Pero
la clave viaja dentro del programa y, una vez instalados, las imágenes y los modelos son archivos normales de la
carpeta de datos: alguien decidido puede sacarlos. Es una barrera fuerte, no un secreto.

Las pruebas: `tests/fake_release/extras/` recorre todo el camino contra un GitHub de mentira y el código real de la
pasarela. A mano: `apps/launcher/tools/fake_release_server.py --content-root <versiones>`.

## Pendiente

- Probar el lanzador en un Windows de verdad y todo en un Mac (el llavero, rutas y el instalador de cada sistema).
- Probar los complementos en Windows (allí el esquema es `http://dweaddon.localhost/`) y macOS.

## Capacidades por plataforma

El launcher es un solo programa para todas las plataformas. Las funciones oficiales (actualizaciones,
comprobar ahora, volver atrás, registros, disco, complementos, idioma, requisitos del equipo, reportes de bug) existen en todas y
cada plataforma las hace a su manera; en Android solo falta lo que existe únicamente para un ordenador. Donde las maneras difieren
hay **una sola tabla**, `capabilities_for(platform)` en `src-tauri/src/capabilities/` (probada para Windows, Linux, macOS y
Android), que `status` envía como `status.capabilities`. La página pregunta `can(nombre)` (`ui/js/platform/capabilities.js`) en lugar de
preguntar en qué plataforma corre; `isAndroid()` queda solo para las secciones que existen únicamente en un móvil (Calidad
gráfica, Inicio automático, Reportes de bug, los textos de primer uso y de «Acerca de»). Windows, Linux y macOS comparten una
fila: se diferencian en cómo se hace algo, no en si se ofrece.
La tabla se elige por la primera parte de la clave de plataforma (`manifest::platform_key`: `windows-x86_64`, `linux-x86_64`,
`darwin-aarch64`; también vale un `macos` o `windows` a secas): `android` recibe la fila de Android y todo lo demás es un ordenador.

| Capacidad | Windows, Linux, macOS | Android | Qué hace la página con ella |
|---|---|---|---|
| `drag_drop_disc` | sí | no | Las pistas de soltar, la capa de soltar y el texto «suelta tu disco aquí»; si no, «Toca para elegir tu disco». |
| `disc_from_documents` | no | sí | El disco viene del selector de documentos del sistema (URIs de contenido) en lugar de un diálogo de archivos. |
| `launcher_self_replace` | sí | no | El interruptor «Actualizar el launcher automáticamente» y su nota. Un APK no puede reemplazarse a sí mismo: la comprobación sigue visible. |
| `game_package_update` | sí | no | La comprobación del paquete del juego, «Actualizar el juego automáticamente» y volver al juego anterior. |
| `team_packs` | no | sí | Las actualizaciones son los packs del equipo (comprobar ahora, descargar al avisar, tarjeta de novedades) y «volver atrás» devuelve el conjunto anterior. |
| `desktop_requirements` | sí | no | Los pasos del diagnóstico gráfico, las páginas de controladores del fabricante, Windows Update, el rescate 1.2 y el reinicio del escalón gráfico. La fila Gráficos (GPU del móvil y Vulkan) se mantiene. |
| `data_folder_change` | sí | no | Los botones de cambiar y restablecer la carpeta de datos; en Android solo se muestra la ruta. |
| `open_logs_folder` | sí | no | «Registros» abre la carpeta; en Android comparte un zip con los registros. |
| `custom_images` | sí | no | La vista Imágenes; en Android un aviso dice que aún no está disponible. |

`game_package_update` y `team_packs` son siempre opuestas: un juego es o un paquete en la carpeta de datos o parte de la app.
Los comandos de una función que una plataforma no tiene siguen respondiendo `unsupported` (los cuerpos por defecto de los traits de plataforma, ver [Módulos del backend](#modulos-del-backend)), como segunda guarda.

## Android (Tauri 2 móvil, experimental)

En Android el launcher y el motor son **una sola app** (paquete `org.indiemoddinggames.dwe`, decisión del 2026-11-30, ADR 0027): el
launcher es la Activity que abre la pantalla de inicio y el juego (`DweActivity`, proceso `:game`) es una segunda Activity del
mismo APK ([android-bridge.md](android-bridge.md)). La parte del juego vive en [dw-android](https://github.com/Indie-Modding-Games/dw-android):
su `android.sh all` compila el motor, lo prepara con los packs del equipo y el Java del juego en el Gradle de este proyecto
(`tools/stage_game.sh`, en un dw-launcher clonado a su lado), construye el APK debug arm64 con ese Gradle, lo instala sobre la app del
móvil (mismo paquete y clave: `files/content`, partidas y packs se conservan; el paquete cambió con la fusión de la ADR 0027, así que la primera instalación es una app nueva) y lo arranca; `package`, `install`, `run` y `log`
hacen cada paso; `doctor` revisa las herramientas. Diferencias con el escritorio:

- Jugar abre la Activity del juego dentro de la app (`GamePlugin.kt`, la acción `PLAY` y el array `ARGS` de la ADR 0027, con el preajuste gráfico escrito antes); se niega con `game-unavailable` si el APK no lleva motor (una ejecución a mano de la CI cuya compilación del juego falló); responde `missing-file` si no hay contenido, y el propio
  juego vuelve al launcher si le falta. Salir del juego (o Reiniciar) trae el launcher de vuelta. `game_running` es el estado
  real del juego: un archivo de bloqueo de su proceso, vigilado por el launcher.
- Instalar desde el disco, leer el disco otra vez, borrar el contenido, los packs del equipo y los requisitos funcionan con el
  `dwx` propio del launcher (`libdwx.so` en su paquete) (apps/docs/architecture/android-launcher-bridge.md, "Flows implemented on
  the launcher side"): el disco viene del selector de archivos del sistema (`.bin`, `.iso`, `.zip`, `.7z`, o un `.cue` elegido junto con sus `.bin`: `install_documents`), se copia a la carpeta de la app, se extrae y cuece allí y la capa de almacenamiento lo mueve a
  `files/content` y `files/packs` (`android_content::ContentStorage`, `DirectStorage`: SHA-256 antes y después, renombrados
  atómicos con carpeta de retirados y un diario de escritura previa: si el proceso muere a medias, el siguiente arranque del
  launcher devuelve el contenido viejo y borra los `stage/` y `tmp/disc/` huérfanos; la carpeta de retirados solo se borra cuando
  el contenido es coherente, y se conserva si no se puede restaurar). Una instalación larga no tiene servicio en primer plano:
  hay que repetirla si Android mata la app mientras tanto (véase «Límite conocido» del puente). La carpeta de datos en Android es `files/` de la app, la del juego. Comandos nuevos: `delete_content`, `check_packs`, `update_packs` (`no-android-pack` con una release sin el paquete
  `android-aarch64`; las releases publicadas desde este cambio llevan
  `dwe-game-<versión>-android-aarch64.tar.xz`, construido y firmado por `release.yml` como los demás paquetes). `update_game`, `convert_content` y las imágenes personalizadas siguen respondiendo `unsupported`; los complementos no los limita la plataforma (sin probar en el móvil). No hay un segundo APK que instalar: un juego nuevo es una versión nueva de esta app. Como el juego solo cambia con el APK, los packs de una release
  solo se toman con el nombre `android-aarch64-<versión del juego>` del juego que lleva este APK (`packs_for_game`); el paquete `android-aarch64`
  a secas es el que buscan los launchers hasta el 0.1.35, y se queda en los packs del juego que ellos llevan.
- Requisitos: espacio libre de la carpeta de datos del launcher y, en lugar de la sonda del juego, la versión de Vulkan que
  declara el móvil (hace falta 1.3) con el nombre de la GPU que da el controlador (fila Gráficos); véase «Android: ajuste gráfico e
  inicio automático» más abajo.
- Sin plugin de actualización; la clave beta vive en un archivo de la carpeta privada (sin llavero), un compromiso del sandbox
  documentado; la copia de seguridad de Android está desactivada para que ni la clave ni los ajustes salgan del móvil.
- Táctil: todo control interactivo mide al menos 48 px css (dp) con `pointer: coarse` sea cual sea el tamaño de letra raíz (el
  último bloque `@media (pointer: coarse)` de `css/platform-touch.css` usa píxeles, porque los tamaños en rem se encogen en el viewport
  corto). Diseños: un bloque `max-height: 460px` ajusta la pantalla exterior plegada (unos 800×345 px css: solo iconos en la
  barra lateral, la cuadrícula de juegos se reduce), el interior plegado (unos 840×700) usa el diseño de escritorio,
  y por debajo de 640 px de ancho (vertical) la barra lateral pasa a barra inferior con nombres (cuatro secciones y «Más») y Ajustes es una columna con
  sus pestañas encima. La página usa el tema elegido en Ajustes › Apariencia (Isla por defecto). Lo que aún no está disponible en Android (las imágenes personalizadas,
  preparar contenido antiguo y descargar un paquete de juego entero) se muestra en su sitio con su motivo en lugar de fallar, y toda otra respuesta
  `unsupported` abre un diálogo «Aún no disponible en Android» (claves `android.*` de `ui/js/i18n`). El código de fallo `no-android-pack` tiene texto propio. Las actualizaciones, comprobar ahora, Volver atrás y Registros funcionan (decisión del 2026-11-30), a su manera: véase «Capacidades por plataforma» y «Android: volver atrás y registros».

### Android: reportes de bug

El juego escribe sus reportes de bug (F12, o Select + Start mantenidos un segundo) en la carpeta de datos del usuario del
juego, que en Android es `files/` de la app: `files/reports/<AAAAMMDD-HHMMSS>-<mapa>/` (las partidas están en `files/saves`;
es la misma carpeta que la de datos del launcher, `DWE_ANDROID_FILES`). El jugador no puede llegar a esa carpeta, así que
Ajustes › General tiene una tarjeta **Reportes de bug** (solo Android, `ui/js/settings/sections/bug-reports.js`): dice cuántos
reportes hay y la fecha y el tamaño del más reciente, qué contiene un reporte (una partida guardada de ese momento, una
captura, el final del log y la ruta; no se envía nada por sí solo) y un botón **Compartir el último reporte** (objetivo de
48 px; desactivado si no hay reportes, mientras se prepara y mientras corre el juego). Sin reportes dice «Aún no hay informes.
En una partida, mantén Select + Start durante un segundo.»; un fallo se muestra bajo el botón con su texto `failure.*`
(`no-reports`, `io`).

Dos comandos (`src-tauri/src/commands/reports.rs` sobre `platform/android/sharing.rs` y `reports/`, solo Android; en otros sistemas responden `unsupported`): `list_reports` (del más
nuevo al más viejo: nombre, fecha leída del nombre, bytes, ficheros) y `share_report` (`name` opcional, por defecto el más
nuevo; se rechaza un nombre con separador de ruta, `..` o `:`, y la carpeta debe existir dentro de `reports/`).
`share_report` comprime la carpeta con el crate `zip` (deflate; entradas `<nombre>/<fichero>`) en
`<cache>/reports/<nombre>.<ms unix>.zip` (`DWE_ANDROID_CACHE`, que pone `MainActivity`; un zip de más de 10 minutos se borra antes de escribir otro y en cada arranque del launcher, así que no se corta uno recién compartido) y llama al `shareFile` del plugin Kotlin (`GamePlugin.kt`): un URI de `FileProvider` (autoridad
`${applicationId}.fileprovider`, el provider que el manifiesto ya tenía; `res/xml/file_paths.xml` ahora expone solo
`cache/reports/`) en un selector `ACTION_SEND` con `FLAG_GRANT_READ_URI_PERMISSION`. El plugin rechaza cualquier fichero que
no esté directamente en `cache/reports/`. Los reportes siguen en `files/reports` después de compartirlos. Pruebas:
`reports/tests/` (orden y tamaños de la lista, validación del nombre, entradas del zip, borrado de zips anteriores, un zip que falla a medias).

### Android: volver atrás y registros

Las dos son funciones oficiales del launcher (menú Configurar y Ajustes) y funcionan en Android, pero ninguna puede ser la del
escritorio (no hay carpeta del juego que intercambiar ni carpeta de registros que abrir).

**Volver atrás = el conjunto anterior de packs del equipo** (`rollback_packs`, `platform/android/packs.rs` sobre `android_content/`). El motor va dentro del APK,
así que lo que cambia entre versiones en un móvil son los packs del equipo; el contenido leído del disco del jugador no entra.
Cuando `update_packs` escribe packs nuevos, `DirectStorage::write(Area::Packs)` copia antes el conjunto que hay en
`files/packs.previous.new` (enlaces duros, o una copia donde el sistema de archivos los rechaza: un pack solo se reemplaza con un
renombrado, nunca se escribe en sitio) y, cuando los packs nuevos están verificados, lo deja como `files/packs.previous` (el
anterior se borra: solo se guardan el actual y el anterior, como en escritorio). Una escritura fallida o detenida conserva el
conjunto anterior que había; sin packs en su sitio no queda ningún conjunto viejo. `rollback_packs` (responde `game-running` con
el juego en marcha, `busy` durante otra tarea y `no-previous` si no hay ninguno) intercambia los dos conjuntos: copia el anterior
a `files/packs.swap`, mueve `packs` a la carpeta de retirados (primero en el diario, como todo movimiento de este
almacenamiento), renombra la copia a `packs`, comprueba la lista de archivos y tamaños, confirma el diario y deja el conjunto
reemplazado como nuevo anterior, de modo que volver atrás se puede deshacer. Una interrupción en cualquier punto se deshace al
siguiente arranque (`tidy` también borra `packs.previous.new` y `packs.swap`). Los ajustes guardan los dos registros
(`packs_applied`, `packs_previous`: versión del juego y de los packs); un conjunto guardado para otra versión del juego (un APK
nuevo trae sus packs) no se ofrece, y `check_packs` no vuelve a ofrecer la versión de la que el jugador volvió hasta que aparezca
una más nueva (`packs_update_needed`). `status.has_previous` es verdadero cuando hay un conjunto anterior utilizable, así que la
misma entrada de Configurar y el bloque de Ajustes › Actualizaciones (botón, texto, diálogo de confirmación) funcionan con textos
propios de Android (`android.rollback*`, `cfg.rollbackPacks`); sin ninguno dice «Todavía no hay una versión anterior guardada.».

**Registros = compartirlos** (`share_logs`, `platform/android/sharing.rs`). No hay carpeta que abrir, así que la misma entrada dice «Compartir los
registros» (`cfg.logsShare`) en el menú Configurar y en Ajustes › Avanzado: comprime los archivos que están directamente en la
carpeta de registros (`launcher.log`, `launcher.old.log`, la salida del juego; entradas `logs/<archivo>`) en
`<cache>/reports/dwe-logs.<ms unix>.zip`, con la misma carpeta de compartir de los reportes de bug (los zips viejos se borran como arriba)
y la misma llamada `shareFile`; el FileProvider y el plugin no cambian (`file_paths.xml` sigue exponiendo solo `cache/reports/`).
Sin archivos da `no-logs`. Los registros nunca llevan la clave beta ni un token (`log::redact`). Pruebas: `reports/tests/` (entradas
del zip, nombres únicos, retención de 10 minutos, sin registros) y `android_content/tests/` (conjunto anterior guardado y reemplazado, intercambio y
deshacer, interrupción, registros).

### Android: ajuste gráfico e inicio automático

Dos cosas que el lanzador hace en un móvil y que el lanzador ImGui anterior del juego hacía (o no podía): lee la GPU y la pantalla del
móvil y ajusta las opciones gráficas del juego para ellas, y puede iniciar el juego solo.

**La GPU y la pantalla: cómo se leen (decisión de 2026-11-30).** El lanzador necesita el nombre de la GPU antes de que el juego haya
corrido nunca, así que la sonda del propio juego (`dwe-game --check-system`, `system_check.cpp`) no puede ser la fuente: en un
móvil no hay proceso del juego en la vida del lanzador, y arrancar uno solo para preguntar costaría una instancia de Vulkan y un
proceso por una etiqueta. Opciones sopesadas:

| Opción | Veredicto |
|---|---|
| Una instancia de Vulkan desde Rust (`ash`, `ndk`) | Da el nombre y el controlador, pero añade una dependencia y un cargador cargado en el proceso del lanzador; el nombre que da Vulkan es el mismo que el controlador da a GLES. No hace falta. |
| La característica de `PackageManager` `android.hardware.vulkan.version` | Sin nombre de GPU, solo la versión de Vulkan declarada. Se conserva para la versión y el requisito de 1.3 (ya estaba). |
| Que el juego escriba su GPU detectada en un archivo que lee el lanzador | Solo sirve después de la primera ejecución, y la primera ejecución es cuando hace falta el ajuste. |
| **Un contexto OpenGL ES fuera de pantalla en el plugin de Kotlin (`GamePlugin.kt`, `gpuInfo`) y `GL_RENDERER`** | **Elegida.** Sin dependencias nuevas, sin permisos, sin proceso del juego, unos milisegundos; el controlador da el mismo nombre a GLES y a Vulkan (en el Pixel Fold, `Mali-G710`). El contexto con un pbuffer de 1×1 se crea y se libera al instante; la pantalla EGL compartida no se termina (la usa el WebView). |

`gpuInfo` devuelve además `GL_VENDOR`, la pantalla en la que está la ventana ahora (píxeles, densidad, ancho mínimo en dp,
frecuencia) y si el móvil tiene sensor de bisagra (`android.hardware.sensor.hinge_angle`, un plegable). `src-tauri/src/graphics_preset/` lo
convierte en la **familia** (`mali`, `adreno`, `other`, `unknown`), el modelo y el **tipo de pantalla**: `inner` (un plegable
abierto, ancho mínimo ≥ 600 dp, donde Android empieza a llamar a una pantalla de tableta), `outer` (un plegable cerrado), `phone`
y `tablet`. La familia sale de `GL_RENDERER` y `GL_VENDOR` juntos: `mali` o `immortalis` es `mali`, `adreno` o `qualcomm` es
`adreno`, sin ningún nombre es `unknown` y cualquier otra cosa `other`. El modelo es `GL_RENDERER` sin el `(TM)` que añaden
algunos controladores. Para la fila Gráficos la familia se convierte en el id de fabricante de Vulkan (`0x13b5` ARM, `0x5143`
Qualcomm, 0 en otro caso), así el fabricante se lee como en un ordenador. La fila Gráficos de Ajustes › General ›
Requisitos del equipo muestra `Mali-G710 · ARM Mali · Vulkan 1.4`; `check_system` la responde en `graphics.gpu` y, más completa,
en `phone`.

**El ajuste.** El juego **no tiene opción de resolución ni de escala de render**: lo que lee en `settings.yaml` y el lanzador puede
fijar son sus opciones gráficas (`packages/field_scene/src/GraphicsOptions.hpp`), `hd_scenery`, `fps_limit` y `low_power`
(`apps/game/src/core/settings/UserSettings.hpp`). Un ajuste es un conjunto fijo de esas nueve claves:

| Clave | Alto | Equilibrado | Ligero |
|---|---|---|---|
| `shadows` | `sun` | `round` | `round` |
| `enhanced_lighting`, `vivid_colors` | sí | sí | no |
| `scenery_quality`, `texture_filter` | `upscaled` | `smooth` | `smooth`, `nearest` |
| `antialiasing` | sí | no | no |
| `hd_scenery` | sí | sí | no |
| `fps_limit` | 0 (sin límite) | 60 | 30 |
| `low_power` | no | no | sí |

*Alto* son los valores por defecto del juego. Los tres conjuntos de opciones son constantes (`graphics_preset/constants.rs`) y cada
clave que el lanzador puede escribir en el `settings.yaml` del juego (estas nueve más `ui_addon`, `launcher_auto_start` y
`launcher_download_on_notice`) se nombra una sola vez en `game_settings::keys`. La selección (`graphics_preset::choose`, un solo
match por *GPU verificada*, *GPU con nombre* y *pantalla mayor que 2208×1840*) es deliberadamente pequeña, porque la única
evidencia es un móvil:

- **Evidencia.** El juego se ha ejecutado y jugado en una sola GPU, la Mali-G710 del Pixel Fold (Tensor G2), en su pantalla interior
  (2208×1840) con todo activado, que es *Alto*. No se midió nada más: ni tiempos de fotograma ni otra GPU.
- `Mali-G710` con una pantalla de no más píxeles que 2208×1840 (la interior y la exterior del Fold) → *Alto*, **no**
  provisional. Con una pantalla mayor → *Equilibrado*, provisional.
- Cualquier otra GPU (otra Mali, una Adreno, cualquier otra, o ninguna nombrada) → *Equilibrado*, **provisional**; *Ligero* si la
  pantalla tiene más píxeles que 2208×1840, porque las opciones de nitidez cuestan más cuantos más píxeles cubren. Son estimaciones
  prudentes, no resultados, y la página lo dice («Provisional: …») junto a la elección. No se afirma ningún rendimiento para ellas.
- La página redacta el motivo que recibe con la sugerencia: `verified-gpu`, `verified-gpu-big-screen`, `untested-gpu`,
  `untested-gpu-big-screen` o `unknown-gpu` (sin nombre de GPU, sea cual sea la pantalla).

**Cuándo se escribe.** El lanzador lee el móvil al abrirse (`check_system`) y otra vez justo antes de Jugar, y escribe el ajuste en el
`settings.yaml` del juego (el de la carpeta de datos, el `files/` del propio juego) solo cuando `graphics_preset::needs_write` lo
dice: la primera ejecución, otra GPU u otra pantalla en «automático» (la huella es familia, modelo, versión de Vulkan, tipo y
tamaño de pantalla, sea cual sea la orientación) o otra elección del jugador. Lo que el jugador cambie dentro del juego después
se queda hasta que ocurra una de esas cosas. La mezcla conserva todas las demás líneas del archivo
(`game_settings::merge_settings`): el archivo del juego es plano (`clave: valor`), así que no se interpreta como YAML; una clave
solo cuenta al principio de una línea (una sangrada pertenece a otra clave), una clave que ya está se sustituye en su sitio, las
demás se añaden al final y un archivo con finales de línea CRLF los conserva. Escribir los mismos valores dos veces no cambia
nada. La primera vez se copia el archivo a `settings.yaml.launcher-backup`. Nunca se escribe mientras el juego corre (el juego guarda ese archivo).
La elección (`graphics_mode`: `auto`, `high`, `balanced`, `light`, leída con los mismos nombres serde que envía la página) y lo último escrito (`graphics_applied`) viven en el
`settings.json` del lanzador. Ajustes › General › Calidad gráfica cambia el modo (`set_graphics_mode`); «Volver a automático»
vuelve a la elección del móvil y la escribe al momento.

**Inicio automático** (`src-tauri/src/autostart/`, `commands::auto_start`, `ui/js/autostart/`; Ajustes › Actualizaciones ›
«Inicio automático», apagado hasta que el jugador lo enciende, como `AppSettings::launcherAutoStart` del lanzador anterior del
juego, que el lanzador también escribe en `settings.yaml` como `launcher_auto_start`, con `launcher_download_on_notice`). Al
abrir la app:

1. Las reglas (`autostart::plan`) dicen si corre: el interruptor está activado, el contenido del juego está instalado, el juego no
   está en marcha, ninguna tarea está en marcha, no ha corrido ya en este proceso (una vez por apertura de la app) y la página
   **no** la abrió el juego devolviendo al jugador (`RestartActivity` trae el lanzador al frente con
   `FLAG_ACTIVITY_REORDER_TO_FRONT`, que lee `GamePlugin.openedByGame`): nunca se manda al jugador de vuelta al juego que acaba de
   dejar. Las comprobaciones son una sola tabla ordenada y la primera que se cumple es el motivo que muestra la página, en este
   orden: apagado, ya corrió, vuelta del juego, juego en marcha, tarea en marcha, sin contenido (así, con el interruptor apagado,
   la página nombra el interruptor). Una ejecución y una vuelta del juego cuentan las dos como ya corrido (`Plan::marks_ran`): el
   lanzador se queda hasta que la app se vuelva a abrir.
2. Una página a pantalla completa muestra los tres pasos (buscar, descargar, entrar al juego) y un botón **Cancelar y abrir el
   lanzador** de 48 px, con el foco, que también responde a Esc y a la B del mando.
   La pantalla se mantiene al menos 2,5 s (`MIN_SCREEN`) antes de *Entrar*, así que una búsqueda rápida o fallida deja tiempo para
   leerla y pulsar Cancelar. La página es una pantalla de carga: se mantiene durante *Entrar* hasta que el juego toma la pantalla (y desaparece cuando el
   juego termina o el lanzador vuelve a mostrarse), así que el inicio del lanzador no parpadea entre ambos. Cancelar funciona hasta el momento en que se pide el juego (los 2,5 s
   de arriba); después el juego ya está arrancando y la página solo desaparece cuando el juego termina.
3. *Buscar*: `check_packs`, 10 s como máximo. *Descargar*: solo si hay paquetes del equipo más nuevos, `update_packs` (tamaño,
   SHA-256 y firma comprobados como en un paquete del juego). *Entrar*: `play`.
4. **La red nunca bloquea el juego.** Sin respuesta, un error del servidor, una versión sin paquetes para el móvil
   (`no-android-pack`, el caso de hoy), un tiempo agotado o una descarga fallida acaban entrando al juego con los paquetes que ya
   tiene. Solo Cancelar lo detiene y deja al jugador en el lanzador; una descarga cancelada la detiene su propia bandera de
   cancelación, nunca se abandona a mitad de escribir los paquetes del juego.
5. Los pasos son una pequeña máquina de estados (`autostart/machine.rs`): `Step::next(evento)` da el paso siguiente, o ninguno
   para quedarse en el lanzador, y una nota para el registro. *Buscar* pasa a *Descargar* solo con paquetes más nuevos y a
   *Entrar* si está al día, sin respuesta o con tiempo agotado; *Descargar* pasa a *Entrar* si termina o falla y se detiene si se
   cancela; un Cancelar en cualquier paso detiene. Los tiempos (`SEARCH_TIMEOUT` 10 s, `MIN_SCREEN` 2,5 s y los 100 ms de
   `CANCEL_POLL` con que un paso que solo lee mira si se pulsó Cancelar) están en `autostart/constants.rs`.

**Descargar al avisar** (activado por defecto): con el lanzador abierto, si `check_packs` encuentra paquetes más nuevos, los
descarga solo salvo que el juego o una tarea estén en marcha (`autostart::download_on_notice`); desactivado, el panel de novedades
ofrece un botón Descargar. El botón «Comprobar ahora» del boceto busca paquetes.

`play` responde `busy` mientras hay una tarea en marcha (una instalación o una descarga de paquetes está escribiendo los archivos
del juego).

**Probado (2026-11-30, Pixel Fold, Mali-G710, Android, compilación de depuración).** La fila Gráficos muestra
`Mali-G710 · ARM Mali · Vulkan 1.4`; en la primera ejecución el lanzador escribió *Alto* en el `settings.yaml` del juego (las nueve
claves, el resto de líneas intactas, el original copiado a `settings.yaml.launcher-backup`) y `graphics_applied`
(`Mali|Mali-G710|vk1.4|Inner|2208x1840`) en el `settings.json` del lanzador; la página dice «Pantalla interior, 2208×1840 · 60 Hz»,
«En uso: Alto» y «Probado». Con el Inicio automático activado y el servidor de versiones sin respuesta («error sending request»), el
lanzador registró `automatic start: no answer (network: ...), entering the game` y el juego arrancó en menos de un segundo.
**Sin probar:** cualquier GPU que no sea la Mali-G710 (Adreno, otra Mali, la pantalla exterior, una tableta), así que esos ajustes
siguen siendo provisionales; el botón Cancelar en un móvil real (la búsqueda fallida termina antes de poder pulsarlo); una búsqueda
que tarde de verdad; una descarga real de paquetes (hoy `no-android-pack`); el regreso desde el juego (`openedByGame`) más allá de la
línea `launcher intent flags 0x10000000` de un arranque normal; tema claro y foco con mando en el móvil.

## Módulos del backend

La parte de Rust (`apps/launcher/src-tauri/src/`) tiene una carpeta por función: `mod.rs` solo declara y reexporta,
`types.rs` y `constants.rs` guardan los datos, y las pruebas van junto al código (`tests.rs` o `tests/` con un
`test_support.rs`). Todo lo que toca el disco, la red u otros programas es un comando; la página solo enseña el estado y los
pide.

**Comandos y plataformas.** `commands/` tiene un fichero por función (`status`, `install`, `updates`, `launcher_update`, `play`,
`requirements`, `settings`, `game_interface`, `packs`, `phone_graphics`, `autostart`, `reports`, `tasks`) y `types.rs` con lo que responden
(`Status`, `UpdateInfo`, `Requirements`, `PacksInfo`, `PhoneGraphics`...). Un comando es un adaptador fino: llama a
`platform::current()` y arma la respuesta. `platform/` es una estrategia elegida al compilar: `DesktopPlatform` (Windows, Linux,
macOS) o `AndroidPlatform`, y cada una implementa traits pequeños (`Install`, `Play`, `AutoStart`, `GamePackage`,
`LauncherUpdate`, `TeamPacks`, `PhoneGraphicsPreset`, `Sharing`, `Startup`). Una función que solo existe en una plataforma
tiene un cuerpo por defecto que responde `unsupported` con el detalle de la función (`failure::Feature`: `android` para el
paquete del juego, `launcher update`, `packs`, `graphics`, `reports`, `logs`), así que la otra plataforma simplemente no lo
sobrescribe. `Play` lista las comprobaciones antes de arrancar (`PLAY_CHECKS`: en marcha, ocupado, juego, contenido, espacio);
`commands/play.rs` recorre esa lista para las dos. El inicio automático de Android es un bucle sobre `autostart::Step` que pide
a la máquina de estados el siguiente paso tras cada evento.

| Módulo | Qué contiene |
|---|---|
| `state/` | `AppState` (ajustes, marca de ocupado, marca de cancelar, versión guardada, clave beta, estado de los complementos, comprobación de GPU guardada) y sus ayudas: `begin()` (una tarea a la vez), `change_settings`, `require_space`, la búsqueda de versiones y la clave de firma de la compilación. |
| `failure/` | `Failure` (`código: detalle`), cada código que conoce la página (`code.rs`), los detalles con nombre (`detail.rs`) y `Feature`. |
| `settings/` | `settings.json`: el modelo, su lectura tolerante (una clave desconocida se conserva, un valor erróneo vuelve al de por defecto), el grupo de Android (`AndroidSettings`, aplanado para que el fichero guarde sus claves de antes), idiomas, opciones de arranque y la carpeta de datos. |
| `appearance/`, `commands/appearance.rs` | El aspecto (ver Apariencia): el grupo `appearance` de `settings.json`, revisado por forma, y la copia del fondo de pantalla (PNG, JPEG o WebP por sus primeros bytes, 20 MB como mucho, una dirección de contenido en Android). |
| `content.rs`, `content/` | El contenido del jugador (`record.rs` el registro de instalación, `dwx.rs` las ejecuciones de dwx, `packs.rs` el movimiento de los paquetes): `dwx identify`, `dwx extract --progress` en `<data>/content.partial`, `dwx cook-pak` en `base.pak`, y los packs pasan a `<data>/content` con un registro `install.yaml`, como hace la pantalla de primer arranque del juego. `convert()` cocina la carpeta base suelta de una instalación antigua sin volver a leer el disco (ADR 0017). |
| `disc.rs` | Lo que elige el jugador: una imagen que lee `dwx` (`.cue` con su `.bin`, `.bin`, `.iso`), un archivo que la contiene (`.zip`, `.7z`, se descomprime antes) o un formato que `dwx` no lee, que se nombra. |
| `store.rs` | El juego instalado: cada versión en `<data>/game/versions/<versión>/` y `state.json` con la actual y la anterior; una actualización reemplaza el fichero de estado con un solo renombrado, así que el juego siempre es el viejo o el nuevo. |
| `releases.rs`, `manifest.rs`, `updates.rs`, `verify.rs` | Las versiones a través de la pasarela beta (la clave solo va a la pasarela: `reqwest` la quita al redirigir a otro host), `game-manifest.json` y la descarga, comprobada por tamaño, SHA-256 y firma minisign (el formato de clave del actualizador de Tauri, así una clave firma el launcher y el juego) antes de descomprimir nada. |
| `auto_update.rs`, `beta_key.rs` | Lo que hace el launcher solo cuando una búsqueda encuentra algo (nunca con el juego u otra tarea en marcha) y el resultado de la última búsqueda; la clave beta (entorno, incluida en la compilación, o la del llavero de un launcher anterior, que se borra una vez), nunca en el registro ni enviada a la página. |
| `launch.rs`, `graphics_step.rs`, `diagnosis.rs`, `system_check/` | Arrancar `dwe-game` con su salida en `<data>/logs/game.log`; el paso gráfico que baja tras un fallo temprano; el diagnóstico gráfico del juego como pasos de la página; espacio libre, la sonda de GPU y las páginas de controladores de los fabricantes. |
| `game_flags.rs`, `program_answer.rs` | Las opciones que acepta el juego instalado (`--launcher-flags`), preguntadas antes de jugar; la corrida corta de un programa del paquete para leer su respuesta, compartida con la comprobación del sistema. |
| `android/`, `android_content/` | El puente con el plugin Kotlin (solo se compila para Android: entorno, documentos elegidos, dispositivo, menú de compartir, arrancar la Activity del juego) y el almacenamiento del juego (`DirectStorage`, movimientos con diario, volver atrás de los packs). |
| `graphics_preset/`, `game_settings/`, `autostart/`, `capabilities/` | El preajuste del móvil, las claves del `settings.yaml` del juego, las reglas y la máquina de estados del inicio automático y la tabla de capacidades. |
| `game_interface/` | [La interfaz del juego](#la-interfaz-del-juego): si el juego instalado trae la nueva, qué eligió ya el jugador y la regla de la predeterminada (`PRESET_FOR`). |
| `reports/` | Los reportes de bug del juego y los registros del launcher comprimidos para el menú de compartir (`cache/reports/`, 10 minutos). |
| `crash/`, `commands/crash.rs` | [Informes de cierres](#informes-de-cierres): el archivo de sesión, el informe sin datos personales, lo que anotó el sistema y el envío. |
| `addons/`, `addon_commands.rs` | Complementos de la comunidad (apps/docs/guides/launcher-addons.md): `addon.json`, descompresión segura, almacenamiento, `net.fetch` solo a los hosts declarados, el esquema `dweaddon` con una CSP estricta y el puente versionado. Un complemento nunca llega a un comando: sus iframes están aislados en otro origen. |
| `custom_images/`, `image_commands.rs`, `pak.rs` | Las imágenes propias del jugador (apps/docs/guides/custom-images.md) y el lector de un fichero de `.pak` que usa el fondo. |
| `expansions/`, `expansion_commands.rs` | Las expansiones instaladas ([Expansiones](#expansiones)): instalar desde un `.zip`, `load_order.yaml` y la lista. |
| `extras/`, `commands/extras.rs` | El [contenido propio](#contenido-propio) del equipo: el manifiesto firmado, el sobre en que viaja, lo instalado y la sincronización. |
| `species/`, `species_commands.rs`, `safe_zip.rs` | Las especies instaladas ([Especies](#especies)): instalar desde un `.zip`, `load_order.yaml`, la lista con sus dependencias y el `load_report.yaml` del juego; `safe_zip.rs` es el desempaquetado seguro que comparten los complementos. |
| `log.rs`, `links.rs`, `events/`, `layout.rs`, `blocking.rs` | El registro del launcher (nunca un token), los enlaces incluidos (`DWE_LAUNCHER_LINKS`), los eventos que se envían a la página, los nombres de carpetas y `blocking()`, que saca el trabajo de disco del runtime asíncrono. |

## Módulos de la página

La página (`apps/launcher/ui/`) son módulos ES sin empaquetador, una carpeta por funcionalidad. Cada carpeta guarda sus
constantes en `constants.js`, aparte del estado y la lógica. `ui/js/app.js` es solo la entrada: registra los elementos de ranura
propios, monta las ranuras, conecta los controles, arranca la entrada y los oyentes del backend, y luego ejecuta
`boot-sequence.js` (estado, requisitos, inicio automático, complementos, contenido suelto y, al final, las comprobaciones de
actualizaciones y paquetes).

| Carpeta o archivo | Qué contiene |
|---|---|
| `contract/` | Los nombres compartidos con Rust: `FAILURE` (cada código de `failure/code.rs`), `EVENT`, `TASK`, `TASK_STEP`, `AUTOSTART_STEP`, `GRAPHICS_MODE`, `GAME_INTERFACE` y `CAPABILITY`. Una entrada por línea, así un código nuevo del backend es un diff de una línea. |
| `platform/` | `can(nombre)` sobre `status.capabilities`, `isAndroid()` y las fachadas `byCapability(cap, {on, off})`, `byDevice({android, other})` e `ifCan(cap, build)`. Lo que cambia por plataforma elige una entrada de tabla en vez de ramificar (por ejemplo `ROLLBACK` en `rollback/`, `LOGS` en `logs/`, `UPDATES` en Ajustes). |
| `state/` | El único objeto `state` de la página y los selectores que lo leen (`isBusy`, `isReady`, `discNeeded`, `slotContext`...). `slotContext()` es la copia pública con la que se pinta un elemento de ranura: nunca la ruta del disco ni nada secreto. |
| `appearance-boot.js`, `appearance/` | Las listas de temas, acentos y fondos y el paso previo al primer pintado (un script clásico en `<head>`, `window.dweAppearance`); `sync.js` aplica `status.appearance`, carga la imagen del jugador y guarda su copia pequeña. El selector está en `settings/sections/theme.js` y `wallpaper.js`. |
| `rules.js` | `firstMatch(reglas, ...args)`: la cadena de responsabilidad detrás de cada tabla de reglas (`{when, build}` o `{when, run}`, gana la primera, `always` cierra la cadena). |
| `redraw.js` | `redraw()`, un mediador para que una funcionalidad pida redibujar todo sin importar las vistas. |
| `controls.js`, `dom.js` | Piezas compartidas (`button`, `row`, `chip`, `switchRow`, `labeledRow`, `statusLine`, `pathLine`; `el`, `add`, `reconcile`, `toast`, `ask`, `topDialog`). `reconcile` mantiene un hijo por clave y nunca mueve uno existente, así el iframe de un complemento no se recarga. |
| `messages/` | El diálogo de mensajes y las tablas de fallos: `onCode(código, run)`, `otherwise(run)`, `handleFailure(reglas, fallo)` y `showFailureUnless(...códigos)`. |
| `status/` | `refresh()` y `settingCall()`, que guarda un ajuste y redibuja. |
| `tasks/` | Instalar y releer el disco, convertir contenido suelto, `play` y `runTask` con su tabla de fallos. |
| `updates/`, `packs/`, `reports/`, `rollback/`, `logs/` | Una funcionalidad cada uno; la línea de la última comprobación y la de paquetes son tablas de reglas. |
| `requirements/` | La comprobación del sistema, los textos de la GPU, los botones de controladores, el bloque de consejos (superposiciones, arreglos) y `REQUIREMENT_NOTICES`, la parte de requisitos de la cadena de avisos de Inicio. |
| `game-exit/` | `exitText(salida)`: tabla de reglas del mensaje al terminar el juego (consejos, siguiente paso, arranque gráfico, dispositivo perdido, cuelgue de Windows, código de fallo). |
| `crash/` | La parte del mensaje de fallo con el código y la pregunta, y el aviso tras apagarse el ordenador. |
| `autostart/` | El inicio automático de Android: la pantalla, la ejecución y la marca recordada. La clave de almacenamiento se define una vez, como `data-storage-key` en `#autostart` de `index.html`; `boot.js` la lee antes de cargar los módulos para que la pantalla salga en el primer fotograma. |
| `input/` | `mode.js` (táctil, puntero o mando, reflejado en `<html data-input>`), `keyboard.js`, `spatial-nav.js` (el control más cercano en una dirección: distancia hacia delante más 3 veces la lateral, al menos 2 px por delante; desplaza 140 px si no hay nada más allá), `gamepad.js` (sondeo con zona muerta 0,55, primera repetición a 380 ms y luego cada 130 ms), `pad-actions.js` (la tabla `PRESS`: A, B, LB/RB, Y, X y las direcciones), `touch-hold.js` (mantener 500 ms muestra el nombre de un icono durante 2,2 s) y `hints.js`. |
| `views/` | `home/` (cadena de avisos, tabla del botón principal, barra de acciones, píldoras, zona de soltar), `popups/` (un registro: el menú Configurar y el «Más» de la barra del móvil; un clic fuera o Esc los cierra), `news/` (la sección y la tarjeta de Inicio), `about.js`, `addons-section.js`, `community.js` (la invitación al Discord y su botón), `sidebar.js` y `nav-badges.js` (el número de complementos y el punto de versión nueva), las páginas de juegos y de complementos, `navigation.js` (`selectView`, `renderViews` y adónde va el foco), `drag-drop.js` (tabla de destinos al soltar: Complementos, Imágenes, Especies, Expansiones, el disco) y `render-all.js`. |
| `settings/sections/` | Un archivo por tarjeta de Ajustes (`{id, tab, order, title, fill, available?, shown?}`); `index.js` las registra en orden. `settings.js` lleva la sección (`openSettings(pestaña)` lleva a ella desde cualquier sitio), la lista de pestañas y sus teclas. |
| `extras/` | La sincronización del [contenido propio](#contenido-propio) y su avance en Inicio. |
| `species/` | La vista Especies: la caja de instalar, las filas (interruptor, orden, quitar con las especies que la necesitan) y el informe de carga. |
| `expansions/` | La vista Expansiones: la caja de instalar y las filas (interruptor, orden, quitar, créditos y licencia). |
| `api.js`, `addons.js`, `addon-library.js`, `custom-images.js`, `slots.js`, `i18n.js` | Las llamadas privilegiadas, el anfitrión y el puente de complementos, la biblioteca de complementos, la vista Imágenes, las ranuras y los textos. Un elemento de ranura es `{id, order, label?(), render(contenedor, contexto), disabled?}`: la barra lateral usa `label()` e `icon()`, una pestaña o una sección de Ajustes rellena su panel y una novedad rellena una tarjeta (devolver `false` la oculta). |

Los estilos se dividen igual y `index.html` los enlaza en el orden de cascada que tenía la hoja única anterior:
`css/base.css` (las fuentes, los tokens comunes a todos los temas, el tamaño raíz que escala con la ventana), `css/themes/*.css`
(un archivo por tema, los acentos y los fondos; ver Apariencia), `css/layout.css`
(fondo, barra lateral, descripciones emergentes, el escenario y sus píldoras), `css/components/*.css` (un archivo por parte de la
página), `css/layout-compact.css` (ventanas bajas y estrechas) y, al final, `css/platform-touch.css` (objetivos táctiles, los
diseños del móvil plegado y en vertical y la pantalla de inicio automático). La fuente del texto es la Noto Sans del juego,
copiada del paquete del juego al compilar (latino y cirílico); chino, coreano y japonés usan las fuentes CJK del sistema
(`--cjk-fonts`, elegidas por `lang`), así que no se descarga nada. Los componentes solo usan los tokens.

El aviso sobre el botón principal, el botón principal, las píldoras, los textos de tareas, los destinos al soltar y el mensaje
de salida son tablas que recorre `firstMatch`, así un caso nuevo es una entrada. Las notas de versión se pintan como DOM
(`notes.js`), nunca se interpretan como HTML. A los marcos de complementos se les envía con destino `"*"` porque su origen es
opaco; nunca se envía nada secreto.
