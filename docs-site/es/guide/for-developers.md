---
title: Debajo del capó
description: >-
  Arquitectura, aislamiento, flujo de permisos, redes y herramientas de línea de comandos detrás de
  Deepsand.
---

# Debajo del capó

Esta página es para desarrolladores que desean conocer la forma técnica del sistema. Si busca una explicación en lenguaje sencillo, comience con [¿Qué es Deepsand?](./what-is-deepsand).

## Arquitectura

Deepsand es una aplicación de escritorio Tauri con tres capas principales:

- **la ventana** es una interfaz SolidJS. Representa estado y envía intenciones; no decide la política.
- **La capa Tauri** expone comandos de escritorio y traduce la misma superficie de comandos a un servidor HTTP de bucle invertido para clientes remotos.
- **`deepsand-core`** es dueño de las reglas. La validación de ruta, el plan `docker run`, el agente de permisos, el proxy de salida, el almacén de secretos cifrados y el almacén de estado se encuentran allí.

La aplicación de escritorio y el controlador de línea de comandos `deepsandctl` usan el mismo núcleo, por lo que no pueden separarse en una decisión de seguridad.

## Vistas previas del agente

El puente MCP expone dos herramientas de visualización cuando el modo resuelto del proyecto las habilita: `deepsand_present_html` para una página estática y `deepsand_show_image` para una imagen o un carrusel. `deepsand_core::presentation` es la puerta entre el agente y la ventana privilegiada.

El módulo desinfecta HTML, crea el documento iframe y su CSP, resuelve rutas de imágenes dentro de `/workspace` o una subvención, verifica el formato de la imagen y el tamaño total, y valida la respuesta a la acción. La ventana representa el HTML en un iframe de espacio aislado vacío y representa acciones de forma nativa fuera de él. Ambas herramientas aceptan los mismos controles nativos: `actions` para botones y campos de texto, y `questions` como abreviatura para un comentario opcional o una serie de preguntas. Una respuesta de presentación contiene cualquier valor escrito, el índice de la imagen seleccionada y el recuento de un carrusel, y son datos para el modelo en lugar de una decisión de permiso.

Las herramientas de visualización son capacidades de tres estados por proyecto (predeterminada/activada/desactivada) y no forman parte de la cola de solicitud de permiso. `Default` se resuelve primero a través de los valores predeterminados globales personalizados y, en segundo lugar, los valores predeterminados integrados de Deepsand; El valor predeterminado integrado de visualización de imágenes está activado y las vistas previas HTML están desactivadas. Una respuesta explícita del proyecto convence a ambos. Al bloquear uno se almacena la capacidad deshabilitada para el proyecto y se responde inmediatamente a cualquier presentación en espera.

## Un proyecto, un contenedor

Cada proyecto obtiene su propio contenedor Docker y su propio volumen de estado. El directorio del proyecto está montado en `/workspace`; otros directorios de host requieren concesiones explícitas.

`policy::plan_run` construye el argv `docker run` completo en un solo lugar. La pestaña Actividad muestra ese plan exacto, incluidos los montajes, las capacidades, el modo de red y las rutas de solo lectura.

El contenedor está deliberadamente restringido:

- El sistema de archivos raíz es de solo lectura, con montajes tmpfs de tamaño para `/tmp` y `/run`.
- El spool de respuesta y el directorio de estado están montados como de solo lectura.
- Los sockets de tiempo de ejecución de contenedor se rechazan por su nombre.
- Las capacidades se eliminan antes de que se ejecute DeepCode y se establezca `no-new-privileges`.
- Los sockets de tiempo de ejecución de contenedores y otros montajes prohibidos no se cierran en lugar de producir un plan más débil.

## Solicitudes de inactividad, suspensión y restauración

La inactividad es una decisión de recursos en `deepsand_core::idle`, no de seguridad. Cinco minutos de tranquilidad pausan el contenedor; Treinta minutos tranquilos con cada sandbox ya en pausa, detén Docker Desktop. La primera etapa necesita el reloj silencioso del operador y el informe de actividad escrito por `runtime/bin/patch-deepcode-activity.mjs`. Una ventana emergente pendiente utiliza el propio RFC 3339 `created_at` de la solicitud como su reloj cuando el operador ha estado en silencio, y `note_popup_activity` restablece ese reloj en el puntero o eventos clave dentro de una ventana emergente. La evidencia faltante, obsoleta o ocupada significa que la zona de pruebas permanece activa.

Las rutas explícitas para dejar de fumar reutilizan la misma maquinaria. Con `AppSettings::stop_docker_on_quit` activado (el valor predeterminado), Salir al escritorio, Salir de la bandeja y un cierre de ventana real solicitan una detención de Docker Desktop; `shutdown_cleanup` reclama esa solicitud una vez, después de que cada sesión y huérfano desaparezca, y la rechaza cuando la sonda no es Docker Desktop o el inventario de contenedores no está vacío, porque `docker desktop stop` finaliza todos los contenedores en la máquina. La solicitud es una bandera en lugar de un gancho de salida, por lo que un reinicio de la actualización nunca la establece. Una espera de quince segundos limita la parada, y el mismo marcador `idle-docker-stopped` hace que el siguiente lanzamiento informe `idle_sleep` e inicie Docker Desktop en la primera ejecución.

Antes de detener una sesión inactiva, `stop_broker` escribe sus identificadores de solicitud sin respuesta en un sidecar `deferred-requests.json` exclusivo del host. Los archivos de solicitud permanecen en el spool. En la siguiente ejecución, se reanuda la última conversación, el corredor vuelve a anunciar cada solicitud con `deferred: true` y `deepsand_check_request` sigue siendo el recopilador. Responder a una ventana emergente restaurada pone en cola un mensaje de repetición; una vez que CLI se encuentra en un mensaje de no ocupado, el host lo envía como un nuevo turno de usuario. La llamada MCP suspendida no se reproduce. Un archivo de solicitud no puede reclamar `deferred` y el sidecar se encuentra en el directorio de estado, que el sandbox considera de solo lectura.

El informe de actividad también incluye `turnBusy`, separado de `busy`: `busy` incluye procesos en segundo plano, mientras que `turnBusy` los excluye, y `promptReady`, que es cierto solo una vez que una sesión reanudada ha terminado de cargarse y la entrada del mensaje es la superficie activa. Una repetición espera a que `turnBusy` se borre y `promptReady` (limitado), por lo que un servidor de desarrollo que se deja en funcionamiento no detiene la respuesta en cola y una TUI a medio cargar o un formulario de pregunta nativo nunca se confunde con un mensaje listo. `spawn_session` marca cualquier solicitud que ya esté en el spool como diferida antes de que exista el nuevo CLI, por lo que una falla que nunca ejecutó `stop_broker` aún entrega la respuesta del operador como una repetición. El parche de tiempo de espera de MCP también filtra las llamadas de la herramienta de aviso Deepsand del lote pendiente final de DeepCode en la reanudación, por lo que el aviso restaurado no se vuelve a ejecutar ni se vuelve a abrir después de que el operador lo responda.

## Inicio, continuación automática y limpieza de contenedores

Si un proyecto comienza en el lanzamiento (`auto_resume_on_launch`/`resume_on_launch` por proyecto) y si un inicio continúa su conversación (`auto_continue_on_start`, activado de forma predeterminada, con una anulación por proyecto) son decisiones independientes. Cuando se utiliza `--last`, la ruta de inicio lee el `sessions-index.json` de DeepCode desde el volumen de estado hasta `Docker::volume_session_index` (un contenedor desechable `/bin/cat` de solo lectura), selecciona la entrada con el mayor `updateTime` y aplica `deepsand_core::deepcode_state::auto_continue_skip`. Sólo `processing`, `pending` y `failed` obtienen `/continue`; `completed`, `interrupted` y los estados de espera del operador no lo hacen, y un índice ilegible se salta en lugar de adivinar. Una respuesta emergente restaurada, una solicitud dejada en el spool o un marcador `manual-stop.json` (establecido mediante Ctrl+T, Esc, Detener o finalizar un mensaje GUI) también omite el mensaje sintético. Un mensaje restaurado o una respuesta emergente se envía solo una vez que `promptReady` informa que la entrada del mensaje está lista, con el texto y Enter enviados por separado y un reintento limitado si el CLI los fusiona.

La limpieza de contenedores se serializa respecto de los inicios. Inicie la limpieza huérfana y el salto de barrido periódico mientras `AppState::any_starting()` mantiene `begin_start`, y ambos toman `AppState::cleanup_gate` antes de volver a verificar; el camino de inicio mantiene esa puerta alrededor de `check_host_sharing`. Quitar un contenedor montado en enlace mientras se ejecuta la sonda de uso compartido `docker create` + `docker cp` puede afectar la capa de intercambio de archivos de Docker Desktop, y el tiempo de espera de la sonda dejaría otro contenedor obsoleto para el próximo lanzamiento. `Docker::remove_container` devuelve si el contenedor realmente desapareció y una eliminación fallida detiene el barrido en lugar de gastar una correa por contenedor.

## Archivos adjuntos, estado del host y entrada del terminal

`attachments::dropped_file_dir` es la única regla sobre dónde se copia un archivo descartado: los archivos pequeños van al `/tmp/deepsand-incoming` respaldado por RAM, mientras que los archivos superiores a `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) van a `/home/deepcode/.deepcode/attachments` en el volumen de estado persistente, por lo que una carga grande no puede agotar la memoria del contenedor. Los archivos de 128 MiB o más se devuelven primero para su confirmación, y una advertencia de proyecto externo y de archivo grande se combinan en un solo cuadro de diálogo. Las cargas en una ventana emergente en pausa descongelan el contenedor solo para la copia del host; los bytes pegados o seleccionados tienen un límite de 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` mantiene un borrador de mensaje no enviado en las referencias a lo largo del historial de navegación y analiza las secuencias de eliminación modificadas de xterm para que `Ctrl+Delete` y `Ctrl+Backspace` eliminen palabras completas tanto en la vista de mensaje como en la de respuesta de texto libre. La ventana agrega una barra de búsqueda flotante en `Ctrl+F` y dirige las teclas escritas al terminal a menos que otra entrada de texto posea el teclado.

`deepsand_core::deepseek_pricing` posee la verificación de host oficial de DeepSeek y sus ventanas pico de días laborables UTC; `get_deepseek_pricing` resuelve las credenciales de un proyecto de la misma manera que lo hace un inicio y el gráfico de encabezado convierte esas ventanas a la hora local. El marcador de pico y el formato de 12 horas se encuentran en la ventana, por lo que no está involucrada ninguna credencial de proveedor adicional ni solicitud de red.

En Windows, `host_health.rs` lee el número de compilación, los eventos recientes de apagado inesperado y la última comprobación de errores. `deepsandctl doctor` los imprime, la aplicación registra advertencias al inicio y muestra un cuadro de diálogo de advertencia sin bloqueo debajo de la compilación compatible de Docker Desktop.

Consulte [Funciones de escritorio](./desktop) para conocer el comportamiento de cara al operador.

## Permisos

El sandbox puede solicitar más acceso, pero no puede concedérselo. Una solicitud de permiso se escribe en un spool; el intermediario host lo valida y pausa el contenedor. El operador ve la solicitud y decide.

Al aprobar una solicitud de directorio se vuelve a crear el contenedor con el nuevo montaje de enlace y se reanuda la sesión. Un rechazo es una de dos respuestas, y se le dice al modelo cuál: **no vuelvas a preguntar** es definitiva, mientras que **Ahora no** rechaza esta vez y dice que el modelo puede volver a preguntar más tarde. Un rechazo final se almacena en el proyecto y el host lo aplica: nunca se crea ningún montaje para la ruta ni nada debajo de él, y un host rechazado se convierte en una regla de denegación que cubre sus subdominios. Los bloqueos se enumeran en Permisos y pueden eliminarse allí, porque una decisión sin vuelta atrás es una trampa más que una elección.

Una solicitud de algo que ya tiene el sandbox se rechaza con una explicación. No existe una ruta de aprobación automática, porque una aprobación silenciosa sería un consentimiento que el operador nunca dio.

DeepCode normalmente pone un límite de 60 segundos en cada llamada a la herramienta MCP. Un mensaje es una conversación, por lo que el parche de tiempo de ejecución `runtime/bin/patch-deepcode-mcp-timeout.mjs` exime el permiso y las herramientas de vista previa de ese límite; cada dos llamadas MCP lo conserva. El mismo parche elimina esas herramientas de aviso de `getTrailingPendingToolCallMessage`, por lo que una conversación reanudada trata una llamada de aviso no respondida anteriormente como interrumpida en lugar de ejecutarla nuevamente. El puente espera la respuesta en la misma llamada y un turno interrumpido envía `notifications/cancelled`, que retira la solicitud para que la ventana emergente no pueda sobrevivir a su turno. `PENDING` y `deepsand_check_request` siguen siendo el recurso alternativo para una respuesta tardía y ventanas emergentes restauradas.

## Redacción secreta

`deepsand_core::redaction` crea un comparador de valores exactos a partir de los secretos del proyecto, la clave del modelo de toda la aplicación y la anulación de clave propia del proyecto. Coincide con el valor sin formato, su formato con escape JSON y sus formularios codificados en URL/formulario, el más largo primero, e ignora los valores de menos de ocho caracteres.

El anfitrión lo aplica a los archivos de texto que copia en el entorno limitado. Los archivos que ya están en el espacio de trabajo nunca se reescriben. El `runtime/bin/patch-deepcode-redact-model.mjs` de la imagen envuelve el OpenAI `fetch` de DeepCode, lee `deepsandRedactionNames` del `settings.json` generado y reescribe solo el cuerpo de la solicitud antes de TLS. El encabezado Autorización no se modifica porque es lo que autentica la llamada del modelo.

Esto es una reducción de accidentes, no un límite. No cubre valores transformados, valores muy cortos, archivos binarios o comprimidos, otro cliente HTTP o un proveedor que ya haya visto un giro anterior. `PENDING` y el manejo de permisos siguen siendo controles separados.

## Redes

La política de red tiene cuatro modos:

| Modo | Comportamiento |
| --- | --- |
| `none` | Solo el punto final del modelo a través del proxy de salida Deepsand. |
| `allowlisted` | El punto final del modelo, el proxy y los hosts, direcciones y puertos nombrados. |
| `internet` | Acceso a Internet, con rangos locales y privados bloqueados dentro del contenedor. |
| `full` | Acceso a Internet sin el bloqueo de la red local. |

El proxy resuelve una entrada de nombre de host y rechaza resultados privados, de bucle invertido, de enlace local y reservados. El contenedor aplica directamente una entrada de dirección, que es lo que permite que un cliente de base de datos u otro programa que no sea HTTP se conecte. Un puerto con nombre se publica únicamente en el loopback del host.

## Secretos y actualizaciones

Los secretos se cifran en reposo con una clave que se encuentra en el almacén de claves del sistema operativo. Se pasan al contenedor a través de un archivo de entorno, nunca como un valor de línea de comando, y se inyectan solo cuando se inicia el entorno limitado.

Las versiones de lanzamiento verifican las actualizaciones firmadas antes de instalarlas. La clave de firma nunca se almacena en el repositorio.

## línea de comando

`deepsandctl` proporciona la superficie sin cabeza:

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` imprime el argv `docker run` exacto sin iniciar un contenedor, lo cual es útil para revisar una política modificada.

## Leer más

- [El modelo de seguridad total](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Notas de arquitectura](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Cómo funciona la caja de arena](./security)
