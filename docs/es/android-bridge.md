# Android: una sola app, el launcher y el motor

Espejo en español de [docs/android-bridge.md](../android-bridge.md); cubre lo mismo
que el original. Estado (2026-11-30): **construido; los resultados en el móvil están en «Probado en el móvil».** La decisión del
cliente del 2026-11-30 es UNA app y UN APK: el paquete `org.indiemoddinggames.dwe` contiene el launcher Tauri (la Activity que
abre la pantalla de inicio) y el motor SDL (una segunda Activity). El archivo conserva su nombre antiguo porque existen enlaces a
él; antes describía el diseño de dos apps, cuyo ContentProvider («el puente») ya no existe. Lo que sustituyó está en «Lo que la
app única retiró».

## La forma

| Pieza | Dónde | Qué es |
|---|---|---|
| `MainActivity` (Kotlin, Tauri) | `apps/launcher/src-tauri/gen/android/app/src/main/java/org/indiemoddinggames/dwe` | El inicio de la app (`LAUNCHER`). La página del launcher en un WebView, la biblioteca Rust `libdwe_launcher_lib.so`, el plugin `GamePlugin.kt`. Orientación libre (vertical, horizontal, plegado, desplegado) |
| `DweActivity` (Java, SDL) | `java/game/org/indiemoddinggames/dwe` de [dw-android](https://github.com/Indie-Modding-Games/dw-android), con el Java propio de SDL en `java/sdl`; aquí llegan en el paquete del juego como `game-java/game` y `game-java/sdl` | El juego. No exportada: solo la inicia el launcher. Proceso `:game` |
| `RestartActivity` | misma carpeta | Trae el launcher al frente desde un juego que termina (proceso `:restart`) |
| `libdwe-game.so`, `libdwx.so` | `jniLibs/arm64-v8a` (preparados, sin versionar) | El motor (SDL dentro, como en todas las plataformas) y el `dwx` del móvil, que el launcher ejecuta sobre el disco del jugador |
| Los packs del equipo | `assets/packs/*.pak` (preparados, cocinados al construir) | `DweActivity.installPacks` los copia a `files/packs` cuando el APK es más nuevo que la copia |

El proyecto Gradle del launcher es la única construcción del APK: `app/build.gradle.kts` fija `applicationId` y
`namespace` a `org.indiemoddinggames.dwe` (ADR 0027: el Kotlin del launcher, el Java del juego y los nombres JNI de la
biblioteca Rust están todos en ese único paquete) y añade `src/main/game-java/game` y `src/main/game-java/sdl`, del paquete del
juego, como carpetas de fuentes Java (su tarea `checkGameJava` detiene la construcción con un mensaje claro si faltan). El
manifiesto de ese módulo declara las dos Activities (`.MainActivity`, `.DweActivity` con el intent filter `PLAY`) y
`RestartActivity`.

### De dónde viene el juego

La parte del juego del APK se construye en [dw-android](https://github.com/Indie-Modding-Games/dw-android) (su
`docs/en/android.md`): cada release de dw-android lleva `dwe-android-game-<versión>.tar.xz` y `SHA256SUMS`, con la etiqueta de la
release de dw-engine de la que se construyó el paquete. El paquete se desempaqueta en `src/main` del proyecto Gradle:

| Ruta | Qué |
|---|---|
| `jniLibs/<abi>/libdwe-game.so`, `jniLibs/<abi>/libdwx.so` | El juego y el `dwx` del móvil, sin símbolos (`arm64-v8a`, `x86_64`) |
| `assets/EXTRACTOR_VERSION` | La versión del extractor de ese motor |
| `assets/UI_ADDONS` | Las interfaces que ese juego puede abrir, un identificador por línea; si está `modern`, el lanzador ofrece [la interfaz nueva](launcher.md#la-interfaz-del-juego). Un paquete sin el archivo solo tiene la clásica |
| `assets/packs/*.pak` | Los packs del equipo y la interfaz clásica, cocinados |
| `game-java/game/`, `game-java/sdl/` | Las activities del juego y el Java de SDL, que deben coincidir con las bibliotecas |

Nada de eso se versiona aquí (`app/.gitignore`). El workflow de release descarga la release más nueva de dw-android que tenga
paquete (o la de la etiqueta de dw-engine que se le pase), la comprueba contra `SHA256SUMS` y la desempaqueta; para una
construcción local, `tools/stage_game.sh` de dw-android prepara los mismos archivos en un dw-launcher clonado a su lado. Las
pruebas de contrato del CI solo necesitan el Java: `packages/tooling/ci/game_java.sh [<ref de dw-android>]` lo trae a
`src/main/game-java`.

Una release sale en este orden: una release de dw-engine; la release de dw-android para esa etiqueta (con su submódulo movido
antes a la etiqueta); la release de este repositorio (**Actions > Release**), cuyos APK llevan ese paquete; y por último la
versión del launcher en dw-engine (`packages/tooling/package/launcher-version`), cuya siguiente release la firma y la publica.

### Por qué esta construcción y no la otra (decisión 2026-11-30)

Antes, el juego se empaquetaba a mano (`scripts/package_android.sh`: aapt2, javac, d8, zipalign, apksigner) y el launcher con
Gradle. Unirlos en un solo APK tenía dos direcciones: (1) el proyecto Gradle toma las piezas del motor como carpeta de fuentes,
jniLibs y assets; (2) el script manual aprende también a llevar el dex, los recursos y la biblioteca Rust del launcher. Se eligió
(1) porque el lado del launcher es el que tiene maquinaria real que no nos toca reproducir (el Kotlin y el Rust que genera Tauri,
la tarea de construcción de Rust, las dependencias AndroidX y Material, la fusión de manifiestos, el enlazado de recursos de una
docena de bibliotecas) y el lado del motor son solo tres entradas: un `.so`, una carpeta de `.pak` y unos 25 archivos Java
sencillos. `packages/tooling/stage_android_game.sh` prepara esas entradas (biblioteca sin símbolos, packs cocinados con un `dwx` de
escritorio; hoy `tools/stage_game.sh` de dw-android) y `packages/tooling/android.sh package` (hoy `android.sh package` de dw-android) ejecuta el CLI de Tauri (`tauri android build`), que ejecuta Gradle. Se eliminaron el
empaquetador manual y el manifiesto y los recursos propios del juego (los recursos eran un tema y el icono; el tema pasó a
`values/dwe_theme.xml` y el icono de la app es el del launcher).

### El juego en su propio proceso (`:game`)

`DweActivity` tiene `android:process=":game"`. Pruebas y motivos:

- Las dos mitades son dos runtimes nativos que nunca se diseñaron para compartir espacio de direcciones: el launcher es una
  biblioteca Rust con su propio asignador, sus hilos y un WebView; el motor es una biblioteca C++ con SDL enlazado estáticamente,
  su propio registro JNI (`SDLActivity`, `main()` en un hilo de SDL) y el dispositivo Vulkan. Un proceso por runtime evita que un
  fallo, un `abort` o un `exit()` de uno arrastre al otro.
- Un proceso de juego que termina, termina solo: `DweActivity.onDestroy` mata su propio proceso cuando la Activity está
  terminando (SDL deja atrás sus estáticos y el estado de sus hilos nativos; un proceso en caché arrancaría el siguiente juego
  encima de ellos), y `RestartActivity` (proceso `:restart`) hace lo mismo con un juego que no termina solo en 4 s y después trae
  el launcher al frente. El proceso del launcher, su página y su estado quedan como el jugador los dejó.
- Memoria: el WebView del launcher no cuenta contra el proceso del motor mientras el juego corre, y Android puede reclamarlo por
  separado.
- `RestartActivity` necesita un pid que no sea el del launcher: mata el del juego, y el launcher no debe ser ese.
- Coste: dos procesos cargan el `Application` de la app y los inicializadores de AndroidX; nada más se duplica (la biblioteca del
  launcher solo la carga `MainActivity`, la del motor solo `DweActivity`).
- El código Rust del launcher corre solo en el proceso principal: `MainActivity` fija allí `DWE_ANDROID_FILES`,
  `DWE_ANDROID_LIBS` y `DWE_ANDROID_GAME` (`android/app_env.rs`), y el proceso del juego no necesita ninguna.

Probado en el móvil, véase «Probado en el móvil» (`dumpsys activity` muestra las dos Activities en una tarea, `pidof` dos procesos).

### La tarea, Jugar, salir y reiniciar

`launchGame` (`GamePlugin.kt`) inicia `DweActivity` por el contrato de la ADR 0027 (la acción `org.indiemoddinggames.dwe.action.PLAY` de este paquete, la línea de órdenes en el extra de array de cadenas `org.indiemoddinggames.dwe.extra.ARGS`, que `DweActivity.getArguments()` entrega al juego), dentro de la app, en la tarea del launcher. El juego
arranca, copia los packs si el APK es más nuevo y **si falta el contenido o es de otra versión del extractor pide
`restartToLauncher` y termina** (`platform/PlatformShell.cpp`, `needsFirstRun`): la pantalla ImGui de primer arranque
(`first_run_screen`) no se alcanza en Android, solo en el escritorio, y el juego no tiene pantalla de launcher propia. Salir
desde el menú Pausa llama a `restartToLauncher` como antes. `RestartActivity` espera a que el proceso `:game` desaparezca e inicia
el intent de lanzamiento de la app con `FLAG_ACTIVITY_NEW_TASK | FLAG_ACTIVITY_REORDER_TO_FRONT` (no `CLEAR_TASK`: la Activity
`singleTask` del launcher está debajo del juego en la tarea y se trae al frente, así que la página de Tauri no se reconstruye).

## Dónde viven los datos (una carpeta)

La carpeta de datos del launcher en Android es el `files/` de la propia app (`settings::default_data_folder`), así que el launcher
y el juego ven la misma estructura:

| Ruta bajo `files/` | Dueño | |
|---|---|---|
| `content/` | el disco del jugador, cocinado (`base.pak`, `ui_original/`, `install.yaml`) | lo escribe el launcher, lo lee el juego |
| `packs/` | los packs del equipo | los copia `DweActivity` desde los assets del APK; los más nuevos los escribe el launcher |
| `packs.previous/` | el conjunto de packs del equipo anterior a la última escritura | lo guarda el launcher (enlaces duros) para volver atrás; el juego nunca lo lee |
| `saves/`, `custom-images/`, `disc-import/`, `cache/` | el juego | el launcher nunca los toca |
| `settings.yaml` | el juego | el launcher solo escribe su lista de claves (`game_settings::keys`: el ajuste gráfico, el inicio automático y la interfaz), nunca mientras el juego corre |
| `logs/` | ambos (`launcher.log` es del launcher) | |
| `config/indie-modding-games/dwe-launcher/` | el `settings.json` del launcher, el estado de complementos y de la clave beta | |
| `stage/`, `tmp/disc/`, `retired/` | el trabajo del launcher | se borran tras cada flujo; lo que deja un flujo que murió se resuelve en el siguiente arranque (`DirectStorage::tidy`, véase «Escritura del contenido») |
| `game.running` | el archivo de bloqueo del juego | véase abajo |

**Migración.** Existían dos paquetes anteriores: el propio del launcher (`org.indie_modding_games.dwe_launcher`) y la app única
de este trabajo, que usaba el `com.indiemoddinggames.dwe` del juego. La app tiene ahora el id de la ADR 0027,
`org.indiemoddinggames.dwe`, un paquete que el móvil no conocía: se instala junto a los otros (no sobre ellos), empieza vacía
(el jugador vuelve a leer el disco) y su `settings.json` parte de los valores por defecto. Los paquetes anteriores quedan
instalados y huérfanos (no hacen nada útil; solo los retira el usuario, el `android.sh` de dw-android nunca lo hace). La carpeta
`files/bridge` que el proveedor antiguo usaba para su etapa se borra al arrancar (`DirectStorage::tidy`: nunca `content`,
`packs` ni `saves`).

## Escritura del contenido (`DirectStorage`)

La tubería (elegir el disco, copiar, `dwx identify`/`extract`/`cook-pak`, progreso, Detener, la descarga y las comprobaciones de
los packs, requisitos, borrado) solo habla con el trait `android_content::ContentStorage`; su implementación en esta
construcción es `DirectStorage` (`android_content/direct_storage.rs`), el mismo patrón que usaba el proveedor, sin IPC:

1. El launcher cocina en `files/stage/content` (`content::extract` con la etapa como carpeta de datos).
2. `write(area, folder, ...)` se niega mientras el juego corre (`game-running`), calcula el SHA-256 de cada archivo de la etapa
   (respetando Detener) y después, para cada entrada de primer nivel de la carpeta, por orden de nombre y con `install.yaml` al
   final: renombra la entrada que está en el área a `files/retired/<n>` y renombra la nueva a su sitio (etapa y área están
   bajo `files/`, así que cada renombrado es atómico; la otra forma del base pack también se va: `base.pak` reemplaza un `base/`
   suelto y al revés), y vuelve a calcular el SHA-256 donde aterrizaron. Un renombrado fallido o un hash distinto devuelve lo
   movido, la última entrada primero (`roll_back` responde si todo volvió). Solo cuando todo está en su sitio (y el diario lo
   dice) se borran las entradas retiradas y la etapa; si el rollback no puede devolver una entrada, `files/retired` se
   **conserva**, el fallo lo dice y el registro tiene la línea: guarda la única copia del contenido viejo.
3. **El diario (`files/retired/.journal`).** Antes de cada renombrado el almacenamiento añade una línea (`<entrada retirada o
   "-">`, un tabulador, `<sitio de la entrada>`; ambas rutas relativas) y sincroniza el archivo, así que un proceso que muere a
   medias deja exactamente la lista de movimientos que pudo hacer. Cuando todos los archivos nuevos están verificados añade
   `committed`. Una línea cortada mientras se escribía (sin salto de línea) se ignora: su movimiento no se hizo.
4. **Recuperación (`recover`)**, que se ejecuta en cada arranque del launcher (`tidy`) y al comienzo de cada `write` y
   `delete_content`, antes de tocar nada: con un diario `committed` (o sin diario: el proceso murió antes de mover nada) la carpeta
   de retirados es basura y se borra; si no, se deshace cada movimiento del diario, el último primero (una entrada cuya copia
   retirada no existe nunca se movió y se queda; una entrada que no tenía anterior se elimina), y la carpeta se borra solo cuando
   todo ha vuelto. Si una entrada no se puede devolver, `retired` se conserva, `tidy` lo registra y una escritura nueva se niega a
   empezar encima (`io`). `install.yaml` sigue yendo el último, así que una instalación recuperada o interrumpida nunca describe
   un base pack que no está. Una instalación nueva tras la recuperación parte del contenido restaurado.
5. `delete_content` renombra `files/content` a `files/retired/content` de un golpe (con diario igual, y `committed` después) y lo
   borra; también se niega mientras el juego corre.
6. `tidy` también elimina los huérfanos de una instalación que murió: `files/stage` y `files/tmp/disc` (nunca `content`,
   `packs` ni `saves`).
7. **Una sola unidad de movimientos.** Una escritura, un borrado y una vuelta atrás de los packs comparten la misma unidad de
   trabajo (`Moves`, `android_content/moves.rs`): `begin` recupera y abre una carpeta de retirados nueva con su diario; cada
   movimiento se anota en el diario antes de hacerse (`vacate` retira la entrada que estorba a `retired/<n>`, o anota `-` si no
   hay ninguna; `retire_as` le da nombre a la entrada retirada); después, o `commit` y `finish` (la carpeta de retirados se va) o
   `abort`. `abort` es el único camino de fallo de los tres flujos: devuelve lo movido, lo último primero, y borra la carpeta de
   retirados solo cuando todo ha vuelto; si no, la conserva, lo registra y responde `io` («rollback incomplete, old packages/content/packs
   kept in retired»).
8. Los árboles de carpetas se recorren sin seguir enlaces: `files_of` y la copia con enlaces duros saltan los enlaces simbólicos y
   los archivos especiales, y borrar un árbol elimina el enlace mismo, nunca aquello a lo que apunta.

El mismo trait lleva los packs del equipo (área `packs`) y el estado instalado (`has_base_pack`, `install.yaml`).

### «El juego corre», de verdad

La marca antigua vivía en la memoria del proceso del proveedor. Ahora `DweActivity` escribe `files/game.running` (su pid) como
primera cosa de `onCreate` (antes de que `installPacks` reescriba `files/packs`, así el launcher nunca escribe packs debajo) y
lo borra en `onDestroy`; el `game_running(files)` del launcher es verdadero solo si el archivo existe **y** `/proc/<pid>/cmdline`
es `org.indiemoddinggames.dwe:game`, de modo que un bloqueo dejado por un proceso que el sistema mató no cuenta, ni tampoco un pid
reciclado. `DirectStorage` lo comprueba antes de cada escritura, y un hilo del launcher (`watch_game`, 0,7 s) mantiene
`AppState::game_running` al día y emite `game-exited` cuando pasa a falso, de modo que la página muestra el launcher como se
dejó. El juego, por su parte, solo arranca desde el launcher.

### Límite conocido: una instalación larga no tiene servicio en primer plano

Leer y cocinar un disco tarda minutos y corre en el proceso del launcher como un hilo normal de la app Tauri, sin servicio en
primer plano. Con el launcher en pantalla no hay problema; si el jugador sale de la app, Android puede congelar o matar el
proceso (y se aplican las reglas de Doze/standby). Los efectos están acotados: una instalación muerta deja solo `stage/`,
`tmp/disc/` (se borran en el siguiente arranque) y, si murió durante los movimientos finales, un `retired/` con diario que el
siguiente arranque restaura, así que el contenido instalado nunca queda a medio reemplazar. Hay que volver a iniciar la
instalación. Un servicio en primer plano (con su notificación y el permiso `FOREGROUND_SERVICE_DATA_SYNC`) quitaría el límite y
no está implementado: es una pieza propia (servicio, permiso, canal de notificación, puente de Tauri) y el fallo seguro de
arriba basta por ahora.

## Cómo ejecuta el launcher `dwx`

Sin cambios respecto al diseño de dos apps, ahora en la app que también es el juego: una app solo puede ejecutar programas de su
`nativeLibraryDir`, así que el `dwx` del móvil es `jniLibs/arm64-v8a/libdwx.so` (sin símbolos; `useLegacyPackaging = true` y
`extractNativeLibs="true"` hacen que Android lo extraiga), el directorio es `DWE_ANDROID_LIBS` (lo fija `MainActivity`) y `GamePlugin.environment` da a Rust la versión del extractor (`assets/EXTRACTOR_VERSION`) y las interfaces declaradas (`assets/UI_ADDONS`). El paquete del juego trae ambos (los prepara `tools/stage_game.sh` de dw-android). El uso que el propio motor hace de `libdwx.so`
(`dev_disc.cpp`) encuentra el mismo archivo. El disco llega del selector de archivos del sistema como dirección `content://`: se
copia a `files/tmp/disc` (una segunda copia del disco mientras se lee) y se borra después.

## Los packs del equipo y sus actualizaciones

Los packs se cocinan al construir en archivos `.pak` y viajan como assets del APK; `DweActivity.installPacks` los copia a
`files/packs` siempre que el `lastUpdateTime` del APK difiere de `packs/.installed`. Un APK nuevo trae siempre sus propios packs.
Para los packs más nuevos que el APK instalado, el launcher (`check_packs`, `update_packs`) descarga el archivo de la pasarela
(`android-aarch64`), comprueba tamaño, SHA-256 y firma minisign (`updates::fetch_verified`), lo descomprime en
`files/stage/packs` y lo escribe con `DirectStorage` (área `packs`). Ninguna release lleva todavía ese paquete, así que ambos
responden `no-android-pack`.

**El conjunto anterior (volver atrás).** El motor va en el APK, así que volver atrás en un móvil significa los packs anteriores del
equipo (`rollback_packs`; el contenido del jugador no entra). Escribir el área `packs` copia antes el conjunto que hay en
`files/packs.previous.new` (enlaces duros; copia normal donde se rechazan: un pack solo se reemplaza con un renombrado) y,
cuando los packs nuevos están verificados, lo deja como `files/packs.previous` y descarta el anterior: solo se guardan el actual y
el anterior. `DirectStorage::rollback_packs` intercambia los dos con el mismo diario que una escritura (copia del conjunto
anterior en `packs.swap`, `packs` a la carpeta de retirados, renombrado, verificación de la lista de archivos, confirmación; el
conjunto reemplazado pasa a ser el anterior); `tidy` borra `packs.previous.new` y `packs.swap` y deshace un intercambio
interrumpido. Se niega mientras el juego corre. Detalles del orden:

- Una escritura de packs convierte la instantánea en `packs.previous` solo después de la confirmación del diario: una muerte antes
  haría que el siguiente arranque devolviera los packs viejos cuando el conjunto anterior ya era una copia de ellos. Guardarlo es
  a mejor esfuerzo: los packs nuevos ya están en su sitio, así que un fallo ahí solo significa que no hay a dónde volver.
- Una vuelta atrás cuya confirmación falla se deshace en la misma llamada (el diario no está confirmado, así que el siguiente
  arranque devolvería igualmente los packs más nuevos): el disco y la respuesta coinciden. Ya confirmada, el conjunto del que se
  volvió pasa a ser el anterior sin ningún momento sin uno: el anterior viejo se renombra a `packs.previous.old`, el nuevo entra
  con otro renombrado y solo entonces se borra el viejo. Si antes de la vuelta atrás no había ningún conjunto en su sitio, el
  anterior viejo se queda. Un fallo en esos renombrados se registra; los packs en su sitio son correctos en cualquier caso.
- En cada arranque, con los ajustes ya cargados, `drop_unusable_previous_packs` borra un conjunto anterior registrado para otra
  versión del juego (`previous_packs_usable`). Una versión desconocida (el plugin no respondió) no prueba nada, así que el conjunto
  se queda hasta un arranque que la conozca.
- Los registros siguen a los conjuntos (`android_content/packs_records.rs`): tras un envío, el registro aplicado es la release y
  el guardado es lo que estaba aplicado antes para esta versión del juego (los packs propios de la versión si el launcher nunca
  envió ninguno); una vuelta atrás intercambia los dos registros.

Los ajustes del launcher guardan de qué versión es cada conjunto
(`packs_applied`, `packs_previous`); un conjunto guardado para otra versión del juego nunca se ofrece, porque un APK nuevo
sobrescribe `files/packs` con los suyos. Los registros, por el mismo puente: el launcher comparte un zip de `files/logs` con
`shareFile` (la misma carpeta `cache/reports/` que los reportes de bug). Detalles: docs/es/launcher.md, «Android: volver atrás y registros».

## Flujos implementados en el lado del launcher

- **Instalar desde un disco** (`install_disc`, `reextract` con ruta): la dirección `content://` del selector, abierta con
  `GamePlugin.pickedOpen`, se copia a `files/tmp/disc/` (progreso, Detener; los comandos son `install_disc` con una dirección e `install_documents` con varias). Se pueden elegir varios archivos: un `.cue` con sus `.bin` (todos se copian con su nombre; los que faltan se nombran en el error), y un `.bin`, `.iso` o `.zip`/`.7z` (se descomprime) solos también sirven. Después `identify`, `extract` y `cook-pak` con
  `libdwx.so` hacia la etapa, la copia del disco se borra y `DirectStorage::write(Content)` mueve el resultado. Un Detener o un
  error borra las carpetas de trabajo y deja el contenido como estaba. `reextract` sin ruta responde `disc-moved`. Eventos de la
  tarea: `unpack`, `identify`, `extract` (0-85 % lectura y cocinado, 85-100 % con el paso `transfer`: ahora los SHA-256 y los
  movimientos).
- **Jugar** (`play`): `missing-file` si no hay base pack; si no, escribe el preajuste gráfico de esta GPU y pantalla, y `launchGame` arranca el juego con la acción `PLAY` y la línea de órdenes del launcher de PC; `game-unavailable` cuando el APK no lleva motor.
- **Borrar los datos** (`delete_content`): `DirectStorage::delete_content`, más la etapa. Se niega mientras el juego corre.
- **Estado**: `content_installed`/`content_outdated` salen de `files/content` (`DirectStorage::installed`) contra la versión de
  extractor del `dwx` del launcher; `game` es la versión de esta app.
- **Requisitos** (`check_system`): la respuesta del propio motor sobre esta GPU. `libdwe-probe.so`, un programa pequeño que
  viaja junto a `libdwe-game.so`, ejecuta su `--check-system` como en un ordenador. El rechazo distingue «tu GPU no puede»
  (`fix: hardware`) de «tu controlador es antiguo, busca una actualización del sistema» (`fix: driver`), con la versión del
  controlador a la vista y en los detalles que se copian. A un móvil nunca se le ofrecen páginas de controladores: ahí el
  controlador llega con Android. Si el paquete no trae la sonda o no responde, solo queda el Vulkan que declara el móvil
  (`PackageManager`): menos de 1.2 se rechaza sin decir cuál de las dos cosas es, y lo demás se acepta, porque el juego
  comprueba el resto al arrancar.
- **Siguen `unsupported` en Android:**  `update_game` (un juego nuevo es un APK nuevo de esta app; lo
  instala el sistema), `convert_content`, imágenes personalizadas (`images_*`; con una sola app el contenido y los packs son
  archivos normales de `files/`, así que la sección puede activarse a continuación) y la imagen de fondo del launcher.

## Lo que la app única retiró

- El segundo paquete `org.indie_modding_games.dwe_launcher`, su `<queries>` para el juego, `GamePlugin.bridgeCall/bridgeOpen`.
- `DweContentProvider.java`, el permiso `CONTENT_BRIDGE` (de firma) y la comprobación de la clave del llamador.
- `bridge.rs` (`BridgeStorage`, los comandos `bridge_status` y `bridge_selftest` y el gancho de depuración
  `bridge-selftest.request`).
- Instalar o actualizar el APK del juego desde el launcher (no hay segundo APK).
- `scripts/package_android.sh`, `android/AndroidManifest.xml`, `android/res`: sustituidos por `packages/tooling/stage_android_game.sh` (hoy
  `tools/stage_game.sh` de dw-android) y el proyecto Gradle del launcher. `packages/tooling/android.sh` mantiene sus comandos (`doctor`, `build`, `package`, `install`, `run`, `log`,
  `all`); los alias de la época de las dos apps y el `--release` que no hacía nada ya no existen.
- `minSdk` es ahora 33 (el del juego), en lugar de 24.
- El `FileProvider` del launcher (`res/xml/file_paths.xml`, plantilla de Tauri) ya no expone `external-path "."` ni
  `cache-path "."` (todo el almacenamiento externo y toda la caché); nada llama a `getUriForFile`, así que solo lista
  `cache/shared/`.

## Fusión con upstream (PR #474, ADR 0027, fusionado el 2026-11-30)

El launcher de Android de upstream (PR #474, ADR 0027) y este trabajo se encontraron. La regla del cliente: el modelo y el id de
upstream, con las partes de este trabajo que van más allá.

| Tema | Resultado |
|---|---|
| Paquete | `org.indiemoddinggames.dwe` para `applicationId`, `namespace` y los paquetes Kotlin y Java (el nuestro era `com.indiemoddinggames.dwe`); AGP 9.3.1 |
| Contrato del juego | `DweActivity` responde a `org.indiemoddinggames.dwe.action.PLAY`; el launcher la arranca con esa acción y el array de cadenas `ARGS` (`GamePlugin.launchGame`), sin nombre de clase explícito |
| Carpetas y `dwx` | `DWE_ANDROID_FILES` / `LIBS` / `GAME` fijadas por `MainActivity` (las de upstream), `libdwx.so` en `nativeLibraryDir` con empaquetado legacy (la misma técnica en ambos) |
| Llamadas a la Activity y archivos elegidos | El plugin de Tauri `GamePlugin.kt` (el nuestro), no JNI (se retiró el crate `jni` de upstream): un solo mecanismo para `gameInfo`, `pickedOpen`, `gpuInfo`, `openedByGame` y el arranque |
| Entrada del disco | La elección de varios archivos de upstream (un CUE con sus BIN, `install_documents`) sobre nuestra escritura con `DirectStorage` |
| Datos | Los nuestros: `files/` es la carpeta de datos (contenido en `files/content`, ajustes bajo `files/config/indie-modding-games/dwe-launcher/`), no el `files/dwe/` de upstream, así launcher y juego comparten la estructura de los datos que el juego ya tenía |
| Android mínimo | 33 (el juego necesita Vulkan 1.3); el launcher solo de upstream tenía 29 |
| Juego disponible | `DWE_ANDROID_GAME` es `1` solo si la actividad PLAY se resuelve y está `libdwe-game.so`; un APK sin el juego (solo launcher y `dwx`) muestra *Aún no disponible en este dispositivo* |
| UI del launcher | La nuestra (disposición táctil, preajuste gráfico, inicio automático, pantalla de carga) con los consejos gráficos, el selector de varios archivos y los textos de fallos de upstream; las claves de ambos conjuntos están en los nueve idiomas |

Hallazgos para la siguiente persona: la ADR 0027 y `apps/docs/architecture/android.md` dicen `files/dwe/` y API 29; el código y estas
páginas dicen `files/` y API 33 por los motivos de arriba. La CI de upstream no compila la biblioteca del juego, así que su APK no
puede jugar.

## Probado en el móvil

Estas pruebas se hicieron antes de la fusión con upstream, con el paquete `com.indiemoddinggames.dwe` (ahora `org.indiemoddinggames.dwe`); tras la fusión la app no se ha vuelto a instalar en el móvil.

Pixel Fold, 2026-11-30, `packages/tooling/android.sh package` y luego `install --no-run`:

- **Actualización en el sitio:** `adb install -r` sobre la app instalada (mismo paquete y clave): antes y después, `files/content`
  273837 KB, `files/saves` 36 KB, `files/packs` 24212 KB y el mismo md5 de `settings.yaml`.
- **Launcher:** arranca (`dwe-launcher 0.1.8 starting` en logcat, WebView).
- **Jugar:** `starting the game's activity`; `dumpsys activity` muestra MainActivity y `.DweActivity` en una tarea (t2634) de
  `com.indiemoddinggames.dwe`; dos procesos, `com.indiemoddinggames.dwe` y `com.indiemoddinggames.dwe:game`; `files/game.running`
  contiene el pid de `:game` y el launcher registró `the game is running`.
- **Juego con el contenido existente:** película de apertura, título, una partida guardada cargada y jugada (campo, combate).
- **Salir del juego (segunda ronda, logcat 02:12):** salir desde el juego funcionó: `RestartActivity` (proceso `:restart`) esperó a
  que `:game` desapareciera y trajo `MainActivity` al frente, y el launcher registró `the game ended`. `RestartActivity` no está exportada, así que `adb` no puede iniciarla
  (Permission Denial): la salida hay que hacerla desde la interfaz del juego.
- **Avisos benignos en el traspaso:** el sistema registra avisos mientras la `RestartActivity` transparente inicia el launcher y
  su proceso se mata justo después de `finish()` (y la propia `RestartActivity` registra `the game's process N did not end,
  stopping it` solo si `:game` supera sus 4 s de gracia). Se juzgaron benignos (el traspaso funciona); no son un defecto.
- **Si el proceso del juego se cae** (un `abort` nativo, una muerte del sistema): nada ejecuta `RestartActivity`. Android quita la
  `DweActivity` muerta de la tarea, lo que deja a `MainActivity` como Activity superior, y el sistema puede mostrar su diálogo de
  «se ha detenido». `files/game.running` se queda, pero su pid ya no es el proceso `:game` (`/proc/<pid>/cmdline`), así que
  `game_running` es falso en 0,7 s, `watch_game` emite `game-exited` y se vuelve a poder escribir. El siguiente arranque del juego
  sobrescribe el archivo. Las partidas guardadas son las últimas que el juego escribió (guarda en sus propios momentos); este
  camino se dedujo del diseño y de la comprobación del bloqueo, no se provocó en el móvil.
- **Etiqueta del menú Pausa:** el texto crudo `gamepad:back` / `gamepad right_shoulder` del menú táctil venía de que faltaban los
  textos `prompt.family.touch.*` (`controlLabel` pide primero el texto de la familia). Ya existen en los nueve idiomas y la
  etiqueta recurre a `prompt.family.generic.<botón>` y, sin ningún texto, al nombre del botón en palabras, nunca al id crudo
  (apps/docs/architecture/ui.md, «Button prompts»). Aún sin verla en el móvil.
- **No probado:** el regreso del propio juego cuando falta contenido; instalar un disco por el selector SAF; matar el launcher a
  mitad de una instalación (cubierto solo por las pruebas de escritorio del diario: `an_interrupted_write_is_undone_at_the_next_start`
  y sus compañeras en `android_content/tests/`); el paquete antiguo (`org.indie_modding_games.dwe_launcher`) queda instalado y
  huérfano, para que lo retire solo el usuario.
