# beta-gateway

La pasarela de la beta: un Worker de Cloudflare (`apps/beta-gateway/worker.js`, un solo fichero de JavaScript sin
dependencias) entre el [lanzador](launcher.md) y las versiones del repositorio en GitHub. El lanzador nunca
habla con GitHub: pide las versiones, los paquetes del juego y sus propias actualizaciones a la pasarela, con la
**clave de la beta** en la cabecera. Sin clave, o con otra, la pasarela no enseña nada.

La clave va compilada dentro del lanzador (`release.yml`, desde el secreto del repositorio `DWE_BETA_KEY`, con el
mismo valor que `BETA_KEY`): el probador nunca la escribe. Es una barrera ligera, no un secreto: el repositorio y sus
versiones son públicos y quien tenga el lanzador puede sacarla.

Cómo desplegarla, crear el token, generar y cambiar la clave: el
[README de la pasarela](../../apps/beta-gateway/README.md).

```text
lanzador ──(Authorization: Bearer <clave>)──► pasarela ──(token de solo lectura)──► API de GitHub
    ▲                                            │
    └──── 302 a un enlace firmado y corto ◄──────┘   (los paquetes no pasan por el Worker)
```

## Qué contesta

Las peticiones de la API de releases de GitHub que usan el lanzador y su actualizador, para un solo repositorio:

| Petición | Respuesta |
|---|---|
| `GET /repos/<repo>/releases` | Las versiones publicadas (sin borradores), solo con los campos que lee el lanzador, `prerelease` incluido |
| `GET /repos/<repo>/releases/latest` | La versión estable más nueva (GitHub nunca da aquí una prerelease) |
| `GET /repos/<repo>/releases/tags/<tag>` | Una versión por su tag |
| `GET /repos/<repo>/releases/assets/<id>` | Un archivo: los JSON pequeños (`game-manifest.json`, `latest.json`) los sirve la pasarela; cualquier otro es un `302` al enlace firmado de GitHub |
| `GET /repos/<repo>/releases/download/<tag>/<nombre>` | Lo mismo, por versión y nombre |

Los dos canales del lanzador salen de estas respuestas: «Pruebas» toma la versión más nueva de la lista, prerelease o
no; «Estable», la estable más nueva de la lista o, si no está entre las 20 primeras, `releases/latest` (`404`
mientras no hay ninguna). Cada fusión en `main` de dw-engine publica una prerelease y su flujo de promoción la convierte en
estable sin compilar nada ([versiones](launcher.md#versiones)).

## Reglas

- **La clave** se compara en tiempo constante con el secreto `BETA_KEY` y, si está puesto, con `BETA_KEY_PREVIOUS`,
  la clave anterior durante un cambio, para que los lanzadores ya repartidos sigan funcionando hasta actualizarse
  (las dos de 24 caracteres como mínimo; con menos, la pasarela lo rechaza todo). Sin ella: `401`, que el lanzador
  enseña como «El servidor de la beta ya no acepta este lanzador. Actualiza el lanzador o vuelve a instalarlo desde
  la última versión publicada.».
- **Las URL** de los archivos (también las de dentro de `latest.json`) se reescriben para apuntar a la pasarela. El
  lanzador rechaza un archivo de otro servidor, así que la clave nunca sale hacia otro sitio.
- **Las descargas grandes** no pasan por el Worker: la pasarela pide el archivo a GitHub sin seguir la redirección y
  devuelve ese `302`. Al seguirlo, el cliente HTTP del lanzador quita la cabecera `Authorization` porque cambia de
  servidor.
- **El token de GitHub** (secreto `GITHUB_TOKEN`, solo lectura del contenido) nunca aparece en una respuesta.
- **Caché:** listas y descripciones se guardan 60 s.
- **Errores:** si GitHub rechaza el token de la pasarela, el lanzador recibe `503` («no se pudo conectar»), no «clave
  incorrecta»: el problema es de la pasarela, no del probador.

## El repositorio de contenido

Con `GITHUB_CONTENT_REPO` puesto, las mismas rutas sirven un segundo repositorio, privado: las ilustraciones de cartas y
las especies propias que el lanzador instala solo ([lanzador](launcher.md#contenido-propio)). Responde con el nombre fijo
`own/content` (`GET /repos/own/content/releases`), con la misma clave y el mismo token, que también necesita permiso de
lectura en él. Su nombre real no sale en ninguna respuesta: pedirlo, o pedir `own/content` sin la variable, da `404`.

Solo sirve las versiones publicadas cuya etiqueta es un número de versión (`v1.2.0`, también las de prueba) y sus
archivos. Los borradores y cualquier otra publicación, como las `maps-*` de las que su workflow toma los mapas, dan `404`
en todas las rutas, también al pedir un archivo por su id. Una versión retirada deja de servirse en 60 s como mucho.

Sus archivos se cifran antes de publicarse. El Worker, GitHub y el enlace firmado del `302` solo llevan texto cifrado, y
ni el Worker ni una versión publicada tienen la clave del contenido.

## Ajustes

| Nombre | Tipo | Qué es |
|---|---|---|
| `BETA_KEY` | Secreto | La clave de la beta; el mismo valor que el secreto `DWE_BETA_KEY` del repositorio |
| `BETA_KEY_PREVIOUS` | Secreto, opcional | La clave anterior, solo mientras dura un cambio de clave |
| `GITHUB_TOKEN` | Secreto | El token de GitHub de solo lectura |
| `GITHUB_REPO` | Texto | `Indie-Modding-Games/dw-engine` |
| `GITHUB_CONTENT_REPO` | Texto, opcional | `dueño/repo` del repositorio privado de contenido cifrado |
| `GITHUB_API` | Texto | Solo en las pruebas locales: la URL del servidor que hace de GitHub |

El lanzador lleva compilada la URL de la pasarela: `DWE_LAUNCHER_GATEWAY` al compilarlo a mano y la variable del
repositorio `DWE_BETA_GATEWAY` en `release.yml`, que no compila sin ella. Sin URL apunta a
`https://beta-gateway.invalid`, que no existe. `DWE_LAUNCHER_API` la cambia para una ejecución. La clave, igual:
`DWE_LAUNCHER_BETA_KEY` al compilar (en `release.yml`, el secreto `DWE_BETA_KEY`, sin el que no publica) y
`DWE_LAUNCHER_BETA_KEY` al ejecutar para una ejecución.

## Tests

```bash
node --test apps/beta-gateway/     # el Worker con fetch simulado (worker.test.js)
packages/tooling/launcher.sh test               # incluye through_the_beta_gateway, de punta a punta
```

`through_the_beta_gateway` (`apps/launcher/src-tauri/tests/fake_release/beta_gateway.rs`) arranca un servidor que hace de GitHub
(`apps/launcher/tools/fake_release_server.py`), la pasarela delante con `dev/serve.js` y el cliente del lanzador
contra ella: sin clave, con otra, con la anterior, la lista de versiones, la instalación del juego y `latest.json`.
La CI corre las dos cuando un pull request toca el lanzador, la pasarela o los scripts de publicación.

## Pendiente

- Frenar por IP los intentos con una clave incorrecta. En una dirección `workers.dev` hace falta un *binding* de
  límite de peticiones, que este Worker no tiene; con un dominio propio basta una regla de la zona.
