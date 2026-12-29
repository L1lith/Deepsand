---
title: Usando el terminal DeepCode
description: >-
  Cómo utilizar DeepCode CLI dentro de Deepsand, sus principales comandos de barra diagonal y atajos
  de teclado.
---

# Usando el terminal DeepCode

Deepsand ejecuta [DeepCode CLI](https://github.com/lessweb/deepcode-cli) dentro del sandbox. La pestaña **Terminal** es una sesión DeepCode en vivo: escriba una solicitud en lenguaje normal, o utilice uno de los comandos de barra diagonal de DeepCode para controlar la sesión.

No instala DeepCode en su propia máquina. Deepsand inicia CLI en el contenedor del proyecto, donde puede ver `/workspace` y los directorios que ha compartido.

Obtenga más información en [DeepCode página de inicio del proyecto](https://deepcode.vegamo.cn/) o en [DeepCode repositorio](https://github.com/lessweb/deepcode-cli).

## Iniciar una sesión

1. Seleccione un proyecto en la barra lateral.
2. Presione **Correr**.
3. Espere a que se inicie la zona de pruebas. Si falta la imagen, Deepsand lo construye primero y muestra el resultado de la compilación en **Actividad**.
4. El terminal DeepCode aparece cuando el CLI está listo.

Detener la caja de arena finaliza el contenedor. Al iniciar el proyecto nuevamente se reanuda la conversación DeepCode anterior, cuando exista.

## Modos Agente y Shell

El terminal tiene dos modos, seleccionados encima del terminal:

- **Agente** es la sesión DeepCode descrita en esta página.
- **Caparazón** abre `bash -l` como usuario de la zona de pruebas dentro del mismo contenedor en ejecución. Ve `/workspace` y las subvenciones del proyecto, y es útil para inspeccionar archivos o ejecutar un comando sin preguntarle al modelo.

Al cambiar entre modos, se deja en paz el proceso y la conversación del agente. Deepsand vuelve a pintar el terminal en un conmutador en lugar de dejar un panel vacío. El modo **Caparazón** aún se ejecuta dentro de la raíz de solo lectura y el límite de permisos del sandbox; no puede instalar paquetes ni acceder a nada que el contenedor no tenga ya.

## Tareas y agentes

La pestaña **Tareas** es una cola de trabajo para el agente. Puedes escribir una tarea, adjuntar archivos o carpetas, elige **Envío automático**, y establezca una regla **Terminación** por tarea. El agente lee la misma cola a través de sus herramientas de tareas, puede reclamar tareas, hacer preguntas sobre ellos (la tarea se estaciona como **esperando respuesta** para que el agente pueda continuar en otro lugar), y puede sugerir tareas de seguimiento en una tarjeta sin bloqueo. La regla de finalización de una tarea puede permitir la finalización silenciosa o requerir la aprobación de la imagen; el valor predeterminado global está en **Configuración → Agente → Finalización de tarea**. Consulte [Tareas y aprobación de finalización.](./desktop#tasks-and-completion-approval) para conocer el flujo completo.

DeepCode puede delegar trabajo independiente a subagentes dentro del mismo proceso CLI. La pestaña **Agentes** muestra el árbol de agentes y las transcripciones de solo lectura para esos subagentes. y le permite abrir un panel de transcripción o enfocar la terminal compartida en un agente. Esa terminal es la misma sesión que la pestaña **Terminal**, no un segundo agente. Los subagentes comparten la zona de pruebas y los permisos del proyecto, por lo que no pueden obtener acceso que el agente principal no tiene.

## Pídele a DeepCode que haga algo

Escriba una solicitud normal y presione **Ingresar**. Por ejemplo:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode puede leer y editar archivos en el espacio de trabajo, ejecutar comandos y usar las herramientas seleccionadas para el proyecto. Usted mantiene el control: cuando necesita algo fuera del espacio de trabajo, Deepsand detiene el entorno de pruebas y le pregunta a usted primero.

## Comandos de barra principal

Los comandos de barra diagonal comienzan con `/`. Al escribir `/` solo se abre el menú de comandos.

| Comando | Qué hace |
| --- | --- |
| `/new` | Iniciar una nueva conversación |
| `/resume` | Elija una conversación anterior para continuar |
| `/fork` | Bifurca la conversación actual |
| `/continue` | Continúe la conversación activa o elija una para reanudarla |
| `/model` | Cambiar el modelo, el modo de pensar y el esfuerzo de razonamiento |
| `/raw` | Alternar el modo de visualización: desplazamiento hacia atrás Normal, Lite o Raw |
| `/init` | Cree un archivo `AGENTS.md` con instrucciones del proyecto |
| `/skills` | Enumere las habilidades disponibles para DeepCode |
| `/mcp` | Mostrar el estado del servidor MCP y las herramientas disponibles |
| `/undo` | Restaurar el código, la conversación o ambos a un punto anterior |
| `/exit` | Salir DeepCode |

Es posible que un proyecto ya tenga un `AGENTS.md`; verifique antes de usar `/init` para no reemplazar las instrucciones que ya están ahí.

## Atajos de teclado

| Clave | Acción |
| --- | --- |
| `Enter` | Enviar el mensaje |
| `Shift+Enter` | Inserte una nueva línea en lugar de enviar |
| `Ctrl+J` | Insertar una nueva línea |
| `Ctrl+C` o `Ctrl+Shift+C` | Copie la selección del terminal |
| `Ctrl+T` | Interrumpir el turno o proceso del modelo en ejecución |
| `Esc` | Interrumpir el giro del modelo actual |
| `Ctrl+F` | Abrir o cerrar la barra de búsqueda del terminal |
| `Ctrl+Delete` | Eliminar la palabra después del cursor |
| `Ctrl+Backspace` | Eliminar la palabra delante del cursor |
| `Ctrl+V`, `Ctrl+Shift+V` o `Shift+Insert` | Pegar texto, una imagen o archivos |
| `Up` / `Down` | Explore el historial de mensajes sin perder un borrador no enviado |
| `Ctrl+D` dos veces | Salir DeepCode |

`Enter` envía. `Shift+Enter` y `Ctrl+J` insertan un salto de línea, y el texto de varias líneas pegado se normaliza para cambios de línea, por lo que mantiene sus líneas en lugar de enviarse una vez por línea. Esto es importante porque un terminal no puede poner Shift en el byte que envía Enter; Deepsand traduce el acceso directo a la misma ruta de nueva línea que CLI ya entiende.

`Ctrl+C` copia la selección, y sin selección no hace nada: ya no es la interrupción. Utilice `Ctrl+T` para interrumpir un giro o comando en ejecución; `Esc` también interrumpe el giro del modelo actual. Después de interrumpir, puede escribir otra solicitud; la zona de pruebas no se reinicia.

`Ctrl+Delete` y `Ctrl+Backspace` eliminan palabras completas en el mensaje y en las respuestas a las preguntas de texto libre. Si empiezas a escribir un borrador, presione `Up` para ver el historial, y luego presione `Down` más allá de la entrada más reciente, su borrador no enviado regresa exactamente como lo escribió.

## Buscando en la terminal

Presione `Ctrl+F` para abrir la barra de búsqueda en la esquina superior derecha de la terminal. Enfoca el campo de búsqueda inmediatamente y resalta cada coincidencia en el búfer del terminal mientras escribe, con un contador que muestra la coincidencia activa y el total.

- `Enter` pasa al siguiente partido y `Shift+Enter` al anterior.
- Los botones de flecha hacen lo mismo cuando el campo no está enfocado.
- `Esc` o el botón **×** cierra la barra de búsqueda y borra los aspectos destacados.

Al abrir la barra de búsqueda se recuerda qué tenía el foco y al cerrarla se devuelve el foco allí; si ese elemento desaparece, el foco vuelve a la terminal. La barra flota sobre el terminal, por lo que abrirla o cerrarla no cambia el tamaño del panel ni envía una señal de cambio de tamaño al proceso en ejecución. La búsqueda cubre el búfer de desplazamiento hacia atrás del terminal, no solo lo que está actualmente en la pantalla.

## Pegar archivos y capturas de pantalla

`Ctrl+V` (o `Ctrl+Shift+V`, `Shift+Insert`, o **Pasta** del menú contextual) maneja texto, imágenes y archivos:

- El texto se inserta en el mensaje, sin enviarlo. El texto de varias líneas mantiene sus saltos de línea.
- Una imagen o archivo del portapapeles se copia en la zona de pruebas y su ruta se inserta en el mensaje.
- Revise el texto o la ruta insertada y presione `Enter` cuando esté listo para enviarlo.

## Colocar archivos y carpetas en la terminal

Arrastre uno o más archivos al terminal y sus rutas se insertarán en el mensaje como texto; no se envía nada hasta que presiona `Enter`.

- Un archivo dentro de la carpeta del proyecto, o dentro de un directorio que hayas compartido con el proyecto, se hace referencia a donde el sandbox ya lo ve (`/workspace/...` o `/grants/...`). No se copia nada.
- Un archivo pequeño de cualquier otro lugar se copia en `/tmp/deepsand-incoming` dentro del entorno sandbox, y Deepsand pregunta primero. Esa carpeta no forma parte de ningún repositorio, por lo que un archivo eliminado no puede terminar en una confirmación y desaparece cuando se vuelve a crear la zona de pruebas. El diálogo tiene un interruptor **no me avises otra vez**, que es la misma configuración que **Configuración → General → Comportamiento → Advertir antes de soltar archivos desde fuera del proyecto**.
- Un archivo de más de 64 MiB no ingresa al sistema de archivos temporal `/tmp` respaldado por RAM, donde una carga muy grande podría agotar la memoria del contenedor. En su lugar, va a la carpeta de archivos adjuntos respaldados en disco del sandbox en su volumen de estado persistente. Los archivos de 128 MiB o más también solicitan confirmación y muestran su tamaño antes de copiar algo; si un archivo es grande y está fuera del proyecto, un diálogo plantea ambas preguntas. Los archivos grandes nunca se colocan en la carpeta de su proyecto.
- En su lugar, una carpeta soltada abre una decisión: **Dar acceso de lectura**, **Dar acceso de lectura/escritura**, **Cópialo en**, o **Cancelar**. Una concesión agrega la carpeta a los permisos del proyecto y puede reiniciar el entorno limitado para que se pueda montar; una copia va a `/tmp/deepsand-incoming` inmediatamente. Se omiten los enlaces simbólicos y los archivos especiales y se limitan las carpetas grandes.
- Los bytes pegados o seleccionados (una imagen del portapapeles o un archivo elegido con el selector nativo) tienen un límite de 25 MB; una selección mayor se rechaza con un mensaje antes de copiar los bytes.
- **Cancelar** regresa a la misma terminal o ventana emergente sin adjuntar nada y deja el texto ya escrito en su lugar.
- Si no se puede adjuntar un archivo, los demás se insertan igualmente y se informa el motivo; una mala gota no descarta las buenas.
- Cuando Deepsand copia un archivo de texto, reemplaza los secretos del proyecto conocidos y la clave del modelo con `[SECRET REDACTED]`. Un archivo que ya está en el proyecto nunca se reescribe; las solicitudes de modelos se redactan por separado como respaldo.

## Vistas previas del asistente

La terminal no es el único lugar donde DeepCode puede comunicarse. Si el modo de interfaz de agente del proyecto está habilitado, la visualización de imágenes está activada de forma predeterminada, mientras que las vistas previas HTML son opcionales: el asistente puede mostrar una vista previa HTML estática, una captura de pantalla, o un carrusel de imágenes superpuestas sobre el terminal. Para una vista previa normal, puede agregar botones, campos de texto, campos de imagen, campos de archivo o un breve formulario de preguntas debajo de la vista previa, con su propia redacción para dichos controles.

Cuando una imagen finaliza una tarea activa, el asistente puede pasar `task_review: { task_id }`. Deepsand luego agrega sus propios botones fijos **Marcar tarea completa** y **Marcar tarea como no completada** con etiquetas localizadas y estilo fijo verde/rojo. El asistente solo proporciona la identificación de la tarea: no puede configurar las etiquetas, los colores, el resultado o el indicador de aprobación, y no puede agregar acciones de botones junto con una revisión de la tarea. Su clic actualiza la cola de tareas: completo marca la tarea realizada, mientras no está completo, lo mantiene abierto y bloquea la propia herramienta de finalización del asistente para esa tarea hasta que usted apruebe una revisión posterior. Una tarea puede requerir aprobación de imagen por tarea o a través de **Configuración → Agente → Finalización de tarea**. Ver [Revisión de tareas controlada por el host](./desktop#host-controlled-task-review).

Una vista previa no es un cuadro de diálogo de permiso. No puede ejecutar JavaScript, cargar contenido remoto, leer archivos host ni otorgar acceso. El **×** rojo lo cierra, el botón de cuatro esquinas lo convierte en pantalla completa, y el menú **…** puede finalizar la ejecución del agente actual o bloquear esa capacidad de visualización para el proyecto. **Terminar la ejecución del agente** cierra la ventana emergente y envía Esc al agente; el proyecto sigue funcionando. Cerrar normalmente permite que el modelo continúe con el resultado. La pantalla completa se recuerda por separado para HTML e imágenes.

Si hay una vista previa sin respuesta o una solicitud de permiso abierta cuando se detiene la sesión, la aplicación se cierra o Docker Desktop duerme, Deepsand lo almacena en caché y lo vuelve a abrir en la siguiente ejecución. La ventana emergente dice que fue restaurada; responderlo retroalimenta la decisión en la conversación reanudada, y Deepsand envía esa respuesta en cola una vez que CLI está inactivo. La entrada escrita durante el envío espera hasta que finaliza. Consulte [Funciones de escritorio](./desktop) para conocer el comportamiento de la ventana emergente restaurada y del tiempo de inactividad.

## Mantenerse actualizado

DeepCode CLI está instalado dentro de la imagen de la zona de pruebas y la zona de pruebas no puede actualizarse por sí sola. Deepsand fija la versión CLI para cada versión en `runtime/deepcode-version.txt`; los registros de imagen que fijan y la etiqueta de imagen incluyen la revisión del tiempo de ejecución, por lo que cambiar el pin reconstruye la capa CLI en la siguiente ejecución. Por lo tanto, la terminal se abre en la versión con la que se probó la versión en lugar de seguir a npm en cada inicio.

## Sesiones, modelos y deshacer

- `/new` comienza de nuevo con una conversación limpia. Los archivos del proyecto no se eliminan.
- `/resume` y `/continue` recuperan una conversación anterior.
- `/model` cambia el modelo, el modo de pensamiento y el esfuerzo de razonamiento de la sesión. El encabezado del proyecto también tiene un selector de modelo y un control deslizante de pensamiento; **Equilibrado** es el punto medio y la configuración recomendada para la mayoría de los trabajos.
- `/undo` restaura el código, la conversación o ambos a un punto anterior. Es la forma más rápida de echarse atrás en un cambio que no deseaba.

El historial de conversaciones se encuentra en el volumen de estado Deepsand del proyecto, no en su repositorio.

## Permisos y sandbox

La terminal está dentro del contenedor, por lo que ve el proyecto en `/workspace` y los directorios que compartiste explícitamente, y nada más en tu computadora.

Cuando DeepCode solicita otro directorio, un destino de red, una herramienta u otro recurso, Deepsand congela la zona de pruebas y muestra un cuadro de diálogo de permiso.

- **Conceder acceso** aplica la solicitud y reanuda la sesión.
- **Ahora no** lo rechaza esta vez; DeepCode puede volver a preguntar más tarde.
- **no vuelvas a preguntar** lo rechaza, y Deepsand luego rechaza esa ruta (y todo lo que hay debajo de ella) o ese host (y sus subdominios), no sólo en palabras. Cada bloque aparece en Permisos, donde puedes eliminarlo nuevamente.
- Al aprobar un directorio se recrea el contenedor con el nuevo montaje.

Lea [Cómo funciona la caja de arena](./security) antes de compartir un directorio que contenga archivos confidenciales.

## Si el terminal no arranca

- **Falta la imagen:** Deepsand lo construye primero. Mire a **Actividad** para ver el progreso de la construcción.
- **Docker Desktop no se está ejecutando o está bloqueado:** arrancalo y espera a que el motor termine de arrancar. Si Docker Desktop está funcionando pero su motor no responde, reinicie Docker Desktop. Utilice el control **Reiniciar Docker Desktop…** en la aplicación cuando Deepsand lo muestre. De lo contrario, en Windows, haga clic derecho en la ballena Docker en el área de notificación y elija **Reanudar**; en macOS utilice el icono de la barra de menú Docker; en Linux abre el menú **Solucionar problemas** de Docker Desktop. Reiniciar Docker Desktop finaliza todos los contenedores de la máquina. Ver [las preguntas frecuentes de Docker](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **La clave API falta o es rechazada:** abre **Configuración → Credenciales** y guarda una clave válida.
- **DeepCode salió:** presione **Correr** nuevamente. La sesión anterior se puede reanudar con `/resume`.

## Páginas relacionadas

- [Empezando](./getting-started)
- [Obtenga una clave DeepSeek API](./deepseek-api)
- [Cómo funciona la caja de arena](./security)
- [DeepCode página de inicio del proyecto](https://deepcode.vegamo.cn/)
