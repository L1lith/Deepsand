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
- **La capa Tauri** expone los comandos del escritorio y traduce la misma superficie de comandos a un servidor HTTP de bucle invertido para clientes remotos.
- **`deepsand-core`** es dueño de las reglas. La validación de ruta, el plan `docker run`, el agente de permisos, el proxy de salida, el almacén secreto cifrado y el almacén de estado se encuentran allí.

La aplicación de escritorio y el controlador de línea de comandos `deepsandctl` usan el mismo núcleo, por lo que no pueden separarse en una decisión de seguridad.

## Vistas previas del agente

El puente MCP expone dos herramientas de visualización cuando el modo resuelto del proyecto las habilita: `deepsand_present_html` para una página estática y `deepsand_show_image` para una imagen o un carrusel. `deepsand_core::presentation` es la puerta entre el agente y la ventana privilegiada.

El módulo desinfecta HTML, construye el documento iframe y su CSP, resuelve rutas de imágenes dentro de `/workspace` o una concesión, comprueba el formato de la imagen y el tamaño total, y valida la respuesta a la acción. La ventana representa el HTML en un iframe de espacio aislado vacío y representa acciones de forma nativa fuera de él. Ambas herramientas aceptan los mismos controles nativos: `actions` para botones y campos de texto, y `questions` como abreviatura de un comentario opcional o una serie de preguntas. Una respuesta de presentación lleva cualquier valor escrito, el índice de la imagen seleccionada y el recuento para un carrusel, y son datos para el modelo en lugar de una decisión de permiso.

Las herramientas de visualización son capacidades de tres estados por proyecto (predeterminada/activada/desactivada) y no forman parte de la cola de solicitud de permiso. `Default` se resuelve primero a través de los valores predeterminados globales personalizados y en segundo lugar los valores predeterminados integrados de Deepsand; El valor predeterminado integrado de visualización de imágenes está activado y las vistas previas HTML están desactivadas. Una respuesta explícita del proyecto convence a ambos. Al bloquear uno se almacena la capacidad deshabilitada para el proyecto y se responde inmediatamente a cualquier presentación en espera.

`deepsand_show_image` también acepta `task_review: { task_id }` para una tarea activa. El validador de argumentos acepta sólo `task_id`; Se rechazan las etiquetas, colores, campos de resultados, indicadores de aprobación y acciones de botones junto a ellos. La ventana muestra botones fijos de finalización propiedad del host, y `validate_answer_with_task_review` requiere el resultado enviado por el host (`complete` o `not_complete`) mientras rechaza una identificación de acción proporcionada por el agente. El anfitrión aplica la decisión a través de `complete_task` o `decline_task`, reescribe la instantánea de la tarea y devuelve `task_review: { task_id, outcome }` al puente.

## Tareas, subagentes y política de finalización.

Las tareas del proyecto viven en `crates/deepsand-core/src/tasks.rs` como una lista `Project::tasks` limitada con cuatro estados persistentes (`pending`, `submitted`, `waiting`, `done`) y campos aditivos para propiedad, resultados, saltar estado, archivos adjuntos y anulaciones de finalización. El puente MCP expone la cola a través de `deepsand_tasks_list`, `deepsand_task_claim`, `deepsand_task_add`, `deepsand_task_complete`, `deepsand_task_skip`, `deepsand_task_ask` y `deepsand_suggest_tasks`. Las herramientas de tareas mutantes publican un archivo de acción en `requests/tasks/`; el observador del corredor lo valida, lo aplica a través de `Store::apply_task_action`, reescribe `state/tasks.json` y escribe un resultado en `responses/tasks/`. Estas son operaciones de datos: nunca abren un cuadro de diálogo de permiso, nunca congelan la zona de pruebas y nunca se convierten en un permiso.

La aprobación de finalización es una regla del operador con un valor predeterminado global (`AppSettings::task_completion_policy`, predeterminado `silent`) y una anulación opcional por tarea (`TaskItem::completion_policy`, `None` hereda). `Store::apply_task_action` pasa el valor predeterminado global a `tasks::apply_action`, que rechaza el `deepsand_task_complete` del sandbox cuando la política efectiva es `image-approval` y apunta el modelo a `deepsand_show_image` con `task_review`. Una marca `review_declined` bloquea la finalización después de una decisión **Marcar tarea como no completada** hasta que una revisión posterior la apruebe. La acción **Marcar hecho** del operador y los botones de revisión de tareas omiten la política del agente porque son acciones del host. `TaskSnapshot` lleva `default_completion_policy` más la anulación de cada tarea para que el puente pueda mostrar la regla efectiva; cambiar la configuración global resincroniza la instantánea de cada proyecto.

DeepCode 0.8 ejecuta subagentes como sesiones dentro del mismo proceso CLI. `runtime/bin/patch-deepcode-agents.mjs` publica el árbol de agentes y las transmisiones de transcripciones recientes limitadas a `requests/activity/agents.json` y `requests/activity/feeds/<sessionId>.json`; el host los valida como datos de zona de pruebas que no son de confianza. La pestaña **Agentes** representa el árbol y los feeds de solo lectura y escribe una solicitud de enfoque en el `state/agents/focus.json` de solo lectura del sandbox, que el observador de enfoque del CLI valida contra su árbol en vivo. La pestaña Agentes y la pestaña Terminal comparten una sesión CLI y un PTY; enfocar un subagente diferente cambia la vista en lugar de iniciar un segundo agente.

## Apariencia y sonido

Las configuraciones de tema y sonido son campos `AppSettings` aditivos con valores predeterminados que conservan el tema de medianoche o el silencio. Los temas son capas de lienzo y CSS de solo ventana: Burbujas Frutiger Aero, el lienzo T-Rex Runner y la escena Vaporwave son decorativos, se puede desactivar con el movimiento del tema, y no afecta a la caja de arena, monturas, política de red o selección de herramientas. El lienzo del T-Rex se dimensiona a píxeles enteros del dispositivo a partir de una cuadrícula de 4 píxeles CSS y desactiva los filtros de fondo en la superposición del terminal para que los bordes de los sprites se mantengan nítidos en una escala de visualización fraccionaria Windows. Los efectos de sonido se reproducen en la ventana desde ajustes preestablecidos integrados o audio cargado almacenado en el directorio de datos de Deepsand; son preferencias de notificación y nunca cruzan el límite de la zona de pruebas.

## Un proyecto, un contenedor

Cada proyecto tiene su propio contenedor Docker y su propio volumen de estado. El directorio del proyecto está montado en `/workspace`; otros directorios de host requieren concesiones explícitas.

`policy::plan_run` construye el argv `docker run` completo en un solo lugar. La pestaña Actividad muestra ese plan exacto, incluidos los montajes, las capacidades, el modo de red y las rutas de solo lectura.

El contenedor está deliberadamente restringido:

- El sistema de archivos raíz es de sólo lectura, con montajes tmpfs de tamaño para `/tmp` y `/run`.
- El spool de respuesta y el directorio de estado están montados como de solo lectura.
- Los sockets de tiempo de ejecución de contenedor se rechazan por su nombre.
- Las capacidades se eliminan antes de que se ejecute DeepCode, y `no-new-privileges` está configurado.
- Los sockets de tiempo de ejecución de contenedores y otros montajes prohibidos no se cierran en lugar de producir un plan más débil.

## Solicitudes de inactividad, suspensión y restauración

La inactividad es una decisión de recursos en `deepsand_core::idle`, no de seguridad. Cinco minutos de tranquilidad pausan el contenedor; Treinta minutos de tranquilidad con cada zona de pruebas ya en pausa, parada Docker Desktop. La primera etapa necesita el reloj silencioso del operador y el informe de actividad escrito por `runtime/bin/patch-deepcode-activity.mjs`. Una ventana emergente pendiente utiliza el propio RFC 3339 `created_at` de la solicitud como reloj cuando el operador ha estado en silencio, y `note_popup_activity` restablece ese reloj en el puntero o eventos clave dentro de una ventana emergente. La evidencia faltante, obsoleta o ocupada significa que la zona de pruebas permanece activa.

Las rutas explícitas para dejar de fumar reutilizan la misma maquinaria. Con `AppSettings::stop_docker_on_quit` activado, el valor predeterminado, Salir al escritorio, la bandeja está abandonada, y un cierre de ventana real solicita una parada Docker Desktop; `shutdown_cleanup` reclama esa solicitud una vez, después de cada sesión y el huérfano se va, y se niega cuando la sonda no es Docker Desktop o el inventario del contenedor no está vacío, porque `docker desktop stop` finaliza todos los contenedores de la máquina. La solicitud es una bandera en lugar de un gancho de salida, por lo que un reinicio de la actualización nunca la establece. Una espera de quince segundos delimita la parada, y el mismo marcador `idle-docker-stopped` genera el siguiente informe de lanzamiento `idle_sleep` y comienza Docker Desktop en la primera ejecución.

Antes de detener una sesión inactiva, `stop_broker` escribe sus ID de solicitud sin respuesta en un sidecar `deferred-requests.json` exclusivo del host. Los archivos de solicitud permanecen en el spool. En la siguiente ejecución se reanuda la última conversación. el corredor vuelve a anunciar cada solicitud con `deferred: true`, y `deepsand_check_request` sigue siendo el coleccionista. Responder a una ventana emergente restaurada pone en cola un mensaje de repetición; una vez que CLI está en un aviso de no ocupado, el anfitrión lo envía como un nuevo turno de usuario. La llamada MCP suspendida no se reproduce. Un archivo de solicitud no puede reclamar `deferred` y el sidecar se encuentra en el directorio estatal, que el sandbox considera de solo lectura.

El informe de actividad también lleva `turnBusy`, separado de `busy`: `busy` incluye procesos en segundo plano, mientras que `turnBusy` los excluye, y `promptReady`, lo cual es cierto solo una vez que una sesión reanudada ha terminado de cargarse y la entrada del mensaje es la superficie activa. Una repetición espera a que `turnBusy` se borre y a `promptReady` (limitado), por lo tanto, un servidor de desarrollo que se deja en ejecución no detiene la respuesta en cola y una TUI a medio cargar o un formulario de pregunta nativo nunca se confunde con un mensaje listo. `spawn_session` marca cualquier solicitud que ya esté en el spool como diferida antes de que exista el nuevo CLI, por lo que un fallo que nunca se ejecutó `stop_broker` todavía entrega la respuesta del operador como una repetición. El parche de tiempo de espera MCP también filtra las llamadas de la herramienta de aviso Deepsand del lote pendiente final de DeepCode en el currículum. por lo que el mensaje restaurado no se vuelve a ejecutar ni se vuelve a abrir después de que el operador lo responda.

## Inicio, continuación automática y limpieza de contenedores

Si un proyecto comienza en el lanzamiento (`auto_resume_on_launch`/por proyecto `resume_on_launch`) y si un inicio continúa su conversación (`auto_continue_on_start`, activado de forma predeterminada, con una anulación por proyecto) son decisiones separadas. Cuando se utiliza `--last`, la ruta de inicio lee el `sessions-index.json` de DeepCode desde el volumen de estado hasta `Docker::volume_session_index` (un contenedor desechable `/bin/cat` de solo lectura), selecciona la entrada con el mayor `updateTime` y aplica `deepsand_core::deepcode_state::auto_continue_skip`. Sólo `processing`, `pending` y `failed` obtienen `/continue`; `completed`, `interrupted` y los estados de espera del operador no lo hacen, y un índice ilegible se salta en lugar de adivinar. Una respuesta emergente restaurada, una petición dejada en el carrete, o un marcador `manual-stop.json` (establecido por Ctrl+T, ESC, Detener, o finalizar un mensaje GUI) también omite el mensaje sintético. Un mensaje restaurado o una respuesta emergente se envía solo una vez que `promptReady` informa que la entrada del mensaje está lista, con el texto y Enter enviados por separado y un reintento limitado si CLI los fusiona.

La limpieza de contenedores se serializa respecto de los inicios. Inicie la limpieza huérfana y omita el barrido periódico mientras `AppState::any_starting()` mantiene a `begin_start`, y ambos toman `AppState::cleanup_gate` antes de volver a verificar; el camino de inicio mantiene esa puerta alrededor de `check_host_sharing`. Quitar un contenedor montado en enlace mientras se ejecuta la sonda de intercambio `docker create` + `docker cp` puede afectar la capa de intercambio de archivos de Docker Desktop, y el tiempo de espera de la sonda dejaría otro contenedor obsoleto para el próximo lanzamiento. `Docker::remove_container` devuelve si el contenedor realmente desapareció y una eliminación fallida detiene el barrido en lugar de gastar una correa por contenedor.

## Archivos adjuntos, estado del host y entrada del terminal

`attachments::dropped_file_dir` es la única regla para saber dónde se copia un archivo caído: los archivos pequeños van al `/tmp/deepsand-incoming` respaldado por RAM, mientras que los archivos superiores a `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) van a `/home/deepcode/.deepcode/attachments` en el volumen de estado persistente, por lo que una carga grande no puede agotar la memoria del contenedor. Los archivos de 128 MiB o más se devuelven primero para su confirmación, y una advertencia de proyecto externo y de archivo grande se combinan en un solo cuadro de diálogo. Las cargas en una ventana emergente en pausa descongelan el contenedor solo para la copia del host; los bytes pegados o seleccionados tienen un límite de 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` mantiene un borrador de mensaje no enviado en las referencias a lo largo del historial de navegación y analiza las secuencias de eliminación modificadas de xterm para que `Ctrl+Delete` y `Ctrl+Backspace` eliminen palabras completas tanto en la vista de mensaje como en la de respuesta de texto libre. La ventana agrega una barra de búsqueda flotante en `Ctrl+F` y dirige las teclas escritas al terminal a menos que otra entrada de texto posea el teclado.

`deepsand_core::deepseek_pricing` posee la verificación de host oficial de DeepSeek y sus ventanas pico de días laborables UTC; `get_deepseek_pricing` resuelve las credenciales de un proyecto de la misma manera que lo hace un inicio, y el gráfico de encabezado convierte esas ventanas a la hora local. El marcador de pico y el formato de 12 horas se encuentran en la ventana, por lo que no está involucrada ninguna credencial de proveedor adicional ni solicitud de red.

En Windows, `host_health.rs` lee el número de compilación, eventos recientes de cierre inesperado y la última verificación de errores. `deepsandctl doctor` los imprime, la aplicación registra advertencias al inicio y muestra un cuadro de diálogo de advertencia sin bloqueo debajo de la compilación compatible de Docker Desktop.

Consulte [Funciones de escritorio](./desktop) para conocer el comportamiento de cara al operador.

## Permisos

El sandbox puede solicitar más acceso, pero no puede concedérselo. Una solicitud de permiso se escribe en un spool; el intermediario host lo valida y pausa el contenedor. El operador ve la solicitud y decide.

Al aprobar una solicitud de directorio se vuelve a crear el contenedor con el nuevo montaje de enlace y se reanuda la sesión. Una negativa es una de dos respuestas, y se le dice al modelo cuál: **no vuelvas a preguntar** es definitivo, mientras que **Ahora no** se niega esta vez y dice que el modelo puede volver a preguntar más tarde. Un rechazo final se almacena en el proyecto y el anfitrión lo aplica: nunca se crea ninguna montura para el camino ni nada debajo de él, y un host rechazado se convierte en una regla de denegación que cubre sus subdominios. Los bloqueos se enumeran en Permisos y pueden eliminarse allí, porque una decisión sin vuelta atrás es una trampa más que una elección.

Una solicitud de algo que el sandbox ya tiene se rechaza con una explicación. No existe una ruta de aprobación automática, porque una aprobación silenciosa sería un consentimiento que el operador nunca dio.

DeepCode normalmente pone un límite de 60 segundos en cada llamada a la herramienta MCP. Un mensaje es una conversación, por lo que el parche de tiempo de ejecución `runtime/bin/patch-deepcode-mcp-timeout.mjs` exime el permiso y las herramientas de vista previa de ese límite; cada otra llamada MCP lo conserva. El mismo parche elimina esas herramientas de aviso de `getTrailingPendingToolCallMessage`, por lo tanto, una conversación reanudada trata una llamada rápida no respondida anteriormente como interrumpida en lugar de ejecutarla nuevamente. El puente espera la respuesta en la misma llamada y un turno interrumpido envía `notifications/cancelled`, que retira la solicitud para que la ventana emergente no pueda sobrevivir a su turno. `PENDING` y `deepsand_check_request` siguen siendo el recurso alternativo para una respuesta tardía y para ventanas emergentes restauradas.

## Redacción secreta

`deepsand_core::redaction` crea un comparador de valor exacto a partir de los secretos del proyecto, la clave del modelo de toda la aplicación y la anulación de clave propia del proyecto. Coincide con el valor sin formato, su forma con escape JSON y sus formas codificadas en URL/formulario, la más larga primero, e ignora los valores de menos de ocho caracteres.

El anfitrión lo aplica a los archivos de texto que copia en el entorno limitado. Los archivos que ya están en el espacio de trabajo nunca se reescriben. El `runtime/bin/patch-deepcode-redact-model.mjs` de la imagen envuelve el OpenAI `fetch` de DeepCode, lee `deepsandRedactionNames` del `settings.json` generado, y reescribe solo el cuerpo de la solicitud antes de TLS. El encabezado Autorización no se modifica porque es lo que autentica la llamada del modelo.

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

`plan --offline` imprime el argumento `docker run` exacto sin iniciar un contenedor, lo cual es útil para revisar una política modificada.

## Leer más

- [El modelo de seguridad total](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Notas de arquitectura](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Cómo funciona la caja de arena](./security)
