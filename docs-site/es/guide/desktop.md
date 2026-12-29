---
title: Funciones de escritorio
description: >-
  Vistas previas de agentes y revisiones de tareas, la cola de tareas y los subagentes, temas y
  efectos de sonido, terminar una carrera, reanudar y continuar automáticamente proyectos, dejar de
  fumar por completo, comportamiento de inicio y bandeja, actualizaciones, Docker Desktop
  recuperación y acciones, Windows compatibilidad y acceso remoto.
---

# Funciones de escritorio

Esta página cubre características que son útiles una vez que Deepsand está instalado. Si todavía estás configurando tu primer proyecto, comienza con [Empezando](./getting-started).

La configuración está organizada en pestañas: **General**, **Tema**, **Agente**, **Salvadera**, **Cartas credenciales**, **Efectos sonoros**, **Acceso remoto** y **Actualizaciones**. Las secciones siguientes nombran la pestaña donde reside cada control.

## Vistas previas del agente

El asistente puede mostrar una página o una imagen en la propia ventana de Deepsand en lugar de describirla sólo en la terminal. El contenido lo representa el host, no el sandbox.

**La visualización de imágenes está activada de forma predeterminada** para nuevos proyectos; **Las vistas previas HTML son opcionales**. Cada capacidad tiene tres respuestas en **Herramientas → Interfaz del agente**: **Por defecto**, **Activado** y **Desactivado**:

- **vistas previas HTML**: una página estática para una maqueta, una elección de diseño o una comparación visual.
- **Visualización de imágenes**: una imagen o un carrusel de hasta 12 imágenes del proyecto o una carpeta compartida.

**Por defecto** sigue su valor predeterminado global personalizado en **Configuración → Agente → Nuevos valores predeterminados del proyecto**, luego el valor predeterminado incorporado de Deepsand (imagen activada, HTML desactivado). Gana la elección del propio proyecto **Activado** o **Desactivado**. Los proyectos existentes antes de que se introdujera esta configuración conservan la respuesta que ya tenían hasta que la cambie.

Las herramientas de catálogo utilizan la misma respuesta de tres vías. **Herramientas → Configurar valores predeterminados globales…** establece el valor predeterminado personalizado para cada herramienta; Los nuevos proyectos comienzan en el valor predeterminado y la opción Habilitado o Inhabilitado del proyecto sigue prevaleciendo.

### Lo que puede mostrar la vista previa

Se desinfecta una vista previa HTML en el host. JavaScript nunca se ejecuta y la vista previa no puede cargar páginas, formularios o archivos remotos desde su computadora. Esto es deliberado: un agente debería poder mostrarle un resultado sin recibir un navegador en vivo dentro de la ventana privilegiada.

Una vista previa de imagen acepta archivos PNG, JPEG, GIF y WebP de `/workspace` o una carpeta compartida. El host valida el archivo y envía los datos de la imagen de la ventana, nunca una ruta del host. Un carrusel puede llevar varias imágenes; utilice las flechas, los puntos o las teclas de flecha izquierda y derecha para explorarlos.

### Botones, campos de texto, campos de imagen y campos de archivo

Para una vista previa normal, el asistente puede agregar botones, campos de texto, campos de imagen, campos de archivo o un formulario de pregunta breve debajo de la vista previa. Estos controles son opcionales y el asistente elige sus etiquetas. Un botón envía su identificación de acción; un campo de texto envía lo que escribes. Una respuesta en carrusel también le indica al asistente qué imagen estabas mirando. Los botones de revisión de tareas que se describen a continuación son la única excepción: Deepsand posee esos controles.

Un **campo de imagen** abre el selector de imágenes nativas o acepta un archivo PNG, JPEG, GIF o WebP soltado. Un **campo de archivo** acepta cualquier archivo. Cualquiera de los dos también puede aceptar una carpeta descartada: Deepsand pregunta si se debe dar acceso de lectura a la carpeta, darle acceso de lectura/escritura, o cópielo en la carpeta entrante temporal del sandbox. Un archivo o carpeta dentro de `/workspace` o una concesión recibe el nombre donde el sandbox ya lo ve; cualquier cosa de otro lugar se copia a `/tmp/deepsand-incoming` después de que usted confirme. Los archivos grandes siguen las reglas del terminal: a más de 64 MiB, van a la carpeta de archivos adjuntos respaldados en disco en el volumen de estado persistente del sandbox en lugar del `/tmp` respaldado por RAM, Los archivos de 128 MiB o más solicitan primero la confirmación del tamaño. y las preguntas externas y de archivo grande se combinan en un solo diálogo cuando ambas aplican. Los recolectores y los bytes pegados tienen un límite de 25 MB. Solo se devuelven al modelo las rutas de la zona de pruebas, nunca una ruta del host.

Tanto las vistas previas HTML como las imágenes también pueden llevar un **formulario de pregunta**: un comentario opcional o una breve serie de preguntas enviadas juntas. Cada pregunta recibe una etiqueta nativa y un marcador de posición opcional o un campo multilínea fuera de la vista previa. La respuesta llega con el resto de la respuesta de la presentación; Siguen siendo datos para el modelo, no una decisión de permiso.

### Revisión de tareas controlada por el host

Cuando una imagen finaliza una tarea activa, el asistente puede pasar `task_review: { task_id }` a `deepsand_show_image`. Deepsand agrega sus propios botones fijos **Marcar tarea completa** y **Marcar tarea como no completada** debajo de la imagen, con etiquetas localizadas y estilo fijo verde/rojo. El asistente proporciona sólo la identificación de la tarea: no puede elegir sus etiquetas, bandera, bandera de resultado o aprobación, y no puede agregar acciones de botones junto con la revisión de una tarea (aún puede hacer preguntas de retroalimentación). Esto mantiene los controles de decisión fuera del alcance del asistente.

Su clic actualiza la cola de tareas:

- **Marcar tarea completa** marca la tarea realizada.
- **Marcar tarea como no completada** mantiene la tarea abierta y bloquea la propia herramienta de finalización del asistente para esa tarea hasta que usted apruebe una revisión posterior.

Una tarea puede requerir aprobación de imagen por tarea o mediante el valor predeterminado global en **Configuración → Agente → Finalización de tarea**. Ver [Tareas y aprobación de finalización.](#tasks-and-completion-approval). Una respuesta de revisión de tareas sigue siendo información para el modelo y nunca otorga acceso, una carpeta, un destino de red o un secreto.

Las tres posibles respuestas son:

- **Enviado**: elegiste un botón o enviaste un campo. El asistente recibe la elección y cualquier texto o ruta de archivo adjunto. Con una revisión de la tarea, la respuesta conlleva la decisión de la tarea y el anfitrión ya ha actualizado la tarea.
- **Cerrado**: descartaste la vista previa sin elegir. Se le dice al asistente que no vuelva a abrir el mismo.
- **Obstruido**: también desactivaste esta capacidad de visualización para el proyecto. Eso es definitivo para el proyecto; Vuelve a activarlo en **Herramientas** si cambias de opinión.

Una vista previa es **no es un diálogo de permiso**. Responder uno nunca otorga una carpeta, un destino de red o un secreto. Cuando el asistente necesita acceso, todavía utiliza la solicitud de permiso normal.

### Pantalla completa, terminación y bloqueo

Utilice el botón de cuatro esquinas para expandir una vista previa a toda la ventana y el **×** rojo para cerrarla. El menú **…** contiene **Terminar la ejecución del agente** y **Bloque para este proyecto**.

**Cerca** cierra la ventana emergente y deja que el modelo continúe con el resultado. **Terminar la ejecución del agente** detiene el turno actual: Deepsand cierra la solicitud, descongela la caja de arena si la ventana emergente la contenía, y envía la misma interrupción Esc que el terminal. El proyecto y su contenedor siguen ejecutándose. El bloqueo desactiva la capacidad de visualización del proyecto, y eso es definitivo hasta que la vuelva a activar en **Herramientas**.

Deepsand recuerda la pantalla completa por separado para las vistas previas HTML y las imágenes, por lo que la siguiente vista previa del mismo tipo se abre como la dejó por última vez.

### Ventanas emergentes restauradas

Una solicitud de permiso o una vista previa sin respuesta no se descarta cuando la sesión se detiene, la aplicación se cierra o Docker Desktop entra en modo de suspensión. El host almacena en caché la solicitud; en la siguiente ejecución, reanuda la última conversación y vuelve a abrir la ventana emergente con **"Restaurado desde una sesión anterior. Su respuesta reanudará la conversación".**.

Responderlo registra la decisión normal y vuelve a poner la respuesta en cola en la conversación reanudada. La antigua llamada a la herramienta en el contenedor nunca se vuelve a ejecutar, por lo que el mismo cuadro de diálogo no se puede volver a abrir después de responder; la decisión se entrega al modelo en lugar de perderse con el proceso detenido. Una vez que el CLI reanudado informa que su sesión se ha cargado y su entrada de aviso está lista, Deepsand envía el mensaje en cola y lo vuelve a intentar si el primer envío se fusiona. La entrada escrita espera hasta que finalice el envío en lugar de unirse. Una respuesta emergente restaurada no va seguida de un `/continue` automático, porque la respuesta ya es la continuación.

## Tareas y aprobación de finalización.

La pestaña **Tareas** contiene una cola de tareas para el proyecto. Escriba una tarea en el compositor, opcionalmente adjunte archivos o carpetas y elija si **Envío automático** debe enviarla tan pronto como el agente lo solicite. Los archivos adjuntos se copian o resuelven en el entorno sandbox cuando se distribuye la tarea y el agente recibe rutas del sandbox en lugar de rutas del host. La misma cola está expuesta al agente a través de sus herramientas de tareas (`deepsand_tasks_list`, `deepsand_task_claim`, y herramientas relacionadas).

Una tarea puede ser **Pendiente**, **Enviado**, **esperando respuesta**, o **Hecho**, y puede estar marcado como **Saltado**. Puede editar, reordenar, marcar como finalizada, reabrir o eliminar una tarea de su fila. Cuando el agente hace una pregunta sobre una tarea, la tarea se estaciona como **esperando respuesta** para que el agente pueda continuar con otra tarea; respóndala en la pestaña Tareas y la tarea volverá a quedar pendiente. El agente también puede proponer tareas de seguimiento en una tarjeta de sugerencias sin bloqueo; las entradas aceptadas se agregan como tareas pendientes con envío automático. La cola son datos para el agente, nunca un permiso: nada en ella amplía lo que el sandbox puede alcanzar.

### Aprobación de finalización

Cada tarea tiene una regla de finalización:

- **Configuración → Agente → Finalización de tarea** establece el valor predeterminado para toda la aplicación: **Permitir finalización silenciosa** (el valor predeterminado) permite que el agente termine con `deepsand_task_complete`; **Requerir aprobación de imagen** rechaza esa herramienta.
- Cada tarea puede anular el valor predeterminado del selector **Terminación** en su fila o en el compositor de nuevas tareas: **Usar valor predeterminado global**, **Permitir finalización silenciosa**, o **Requerir aprobación de imagen**. Una configuración por tarea supera al valor predeterminado global.

Cuando una tarea requiere aprobación de imagen, el agente debe finalizarla con una revisión de la tarea de imagen (`deepsand_show_image` con `task_review: { task_id }`), que necesita visualización de imágenes habilitada, o puede marcar la tarea realizada usted mismo en la pestaña Tareas. `deepsand_task_complete` es rechazado por el anfitrión para esas tareas. Después de elegir **Marcar tarea como no completada** en una revisión, el anfitrión rechaza la herramienta de finalización del agente para esa tarea hasta que usted apruebe una revisión posterior. Marcar una tarea como realizada y los botones de revisión de tareas son acciones del operador; no son concesiones de permisos y nunca amplían la zona de pruebas.

## Agentes y subagentes

La pestaña **Agentes** muestra el árbol de agentes y los paneles de transcripción de solo lectura para el proyecto activo. DeepCode puede ejecutar subagentes dentro del mismo proceso CLI, dando a cada niño su propio contexto mientras se mantiene la zona de pruebas y los permisos compartidos. El árbol enumera el agente principal y sus subagentes con estado y recuento de tokens; **Agentes activos abiertos** te permite ver varias transcripciones una al lado de la otra.

La selección de un agente centra el terminal compartido en esa sesión, y el terminal de acoplamiento en la pestaña Agentes usa el mismo terminal que la pestaña **Terminal**: cambiar de agente cambia la vista, no el proceso del agente subyacente. Los subagentes son útiles para tareas independientes en la cola; heredan la misma zona de pruebas del proyecto y no pueden otorgarse a sí mismos, o el agente matriz, cualquier acceso extra.

## Temas y efectos de sonido.

**Configuración → Tema** cambia el aspecto de la ventana y la terminal. Los temas se aplican inmediatamente y se guardan con su configuración:

- **Medianoche**: el tema oscuro original y el predeterminado.
- **Anochecer de caramelo**: un tema de color violeta oscuro con detalles en rosa.
- **Luz** — un tema de luz limpia.
- **Frutiger Aero**: degradados azules y verdes brillantes con animación de burbujas opcional.
- **Ascua del atardecer**: cálidos degradados de color ámbar oscuro y rosa.
- **Corredor T-Rex**: un tema de papel cálido con un corredor de píxeles que se reproduce automáticamente detrás de los paneles. Presione `W`, `↑` o `Space` para tomar el control y saltar; El piloto automático se reanuda después de unos segundos. Apague el movimiento para quitar el corredor por completo.
- **Puesta de sol de onda de vapor** — una escena procedimental de puesta de sol de neón con tres paletas (**Puesta de sol magenta**, **Miami Aqua** y **Cromo medianoche**), un control deslizante **Velocidad del horizonte** de 60 a 160 BPM (predeterminado 112) y **Líneas de exploración CRT** opcional.

**Movimiento temático** se puede desactivar globalmente para eliminar capas decorativas como las burbujas Frutiger Aero, el corredor T-Rex y la escena Vaporwave. **Velocidad de animación** escala el movimiento del tema seleccionado; 100% es normal. Los temas y la configuración de animación son preferencias de ventana local y no cambian la zona de pruebas, los permisos ni la política de red.

**Configuración → Efectos de sonido** reproduce un sonido corto cuando Deepsand necesita su atención. Los efectos de sonido están desactivados de forma predeterminada. Cuando está habilitado, puede elegir un sonido y volumen para cada evento: el agente solicita permiso o necesita una respuesta, el agente muestra una presentación, finaliza la creación de una imagen en tiempo de ejecución, o un sandbox se detiene inesperadamente o no se inicia. Cualquier evento puede utilizar un ajuste preestablecido incorporado o un archivo de audio personalizado que usted cargue (MP3, WAV, OGG, M4A, AAC, FLAC o WebM, hasta 8 MB cada uno). Los volúmenes son porcentajes del volumen normal y se pueden aumentar hasta un 1000%. Dos condiciones opcionales limitan la reproducción de sonidos: sólo cuando haya estado alejado del teclado durante el tiempo elegido (de 30 segundos a 15 minutos), y/o sólo cuando la ventana Deepsand no está enfocada. Si ambos están activados, ambos deben ser verdaderos. **Reproducir sonido de prueba** reproduce un sonido incluso cuando los efectos de sonido están desactivados. Los sonidos son una característica de la interfaz de usuario local; no afectan el comportamiento del agente ni el entorno sandbox.

## Tiempos de inactividad y estados

Deepsand pausa una zona de pruebas después de cinco minutos de tranquilidad. Leer o completar una ventana emergente cuenta como actividad; una ventana emergente sin respuesta se considera inactiva una vez que ha estado abierta durante el mismo período, y su solicitud se almacena en caché para la próxima ejecución.

Después de treinta minutos de tranquilidad, cuando todos los sandbox ya están inactivos, Deepsand detiene a Docker Desktop para liberar su memoria. Un contenedor del que no puede dar cuenta (otra aplicación, otra instancia Deepsand o un huérfano) mantiene la máquina virtual en funcionamiento.

La ventana muestra el estado en tres lugares:

- **Lista de proyectos:** **preguntando** para una solicitud pendiente, **sostuvo** mientras esté abierta una decisión, y **inactivo** cuando el sandbox está en pausa por inactividad.
- **Barra de terminales:** “en pausa mientras está inactivo: escriba para reanudar”, “en pausa mientras espera su respuesta” o “reanudando…” durante la primera pulsación de tecla.
- **Docker estado:** **Docker dormido** después de la segunda etapa, con un botón **Iniciar Docker Desktop**. La acción Docker del menú de encendido cambia entre **Comenzar** y **Reanudar** de la misma manera.

## Salir al escritorio y a la bandeja

El botón de encendido en la parte inferior de la barra lateral izquierda abre un pequeño menú con **Minimizar a bandeja**, una acción Docker que muestra **Iniciar Docker Desktop** cuando está dormido y **Reiniciar Docker Desktop** cuando está ejecutándose, y **Salir al escritorio**. Salir es una salida real: elimina el icono de la bandeja, cierra la ventana y detiene las zonas de pruebas. No deja un proceso oculto en la barra de tareas.

Al salir también se cierra Docker Desktop de forma predeterminada, después de que se detengan las cajas de arena, por lo que la máquina virtual de Docker no permanece residente. Docker Desktop solo se detiene cuando ningún otro contenedor lo está usando, porque al detenerlo finalizan todos los contenedores de la máquina. **Configuración → General → Cerrar → Salir de Docker Desktop cuando Deepsand sale** desactiva esto; el **Salir y detener las cajas de arena** de la bandeja sigue la misma regla.

El botón de cierre normal sigue a **Ajustes → General → Cerrar**:

- Con **cerca de la bandeja** apagado, cerrar la ventana detiene las zonas de pruebas y sale, y la configuración Docker Desktop se aplica como lo hace para el menú de encendido.
- Con él activado, la ventana se oculta y el icono de la bandeja vuelve a aparecer; Docker Desktop se queda solo.

**Ajustes → General → Iniciando** controla si Deepsand comienza, con una ventana, o en segundo plano sin uno. Un inicio en segundo plano mantiene el icono de la bandeja disponible para que se pueda abrir la ventana.

## Reanudar proyectos y continuar conversaciones.

Dos configuraciones separadas en **Configuración → General → Comportamiento** controlan lo que sucede cuando se inicia un proyecto:

- **Reanudar proyectos en el lanzamiento** (desactivado de forma predeterminada) inicia todos los proyectos que se estaban ejecutando cuando Deepsand se cerró por última vez. El interruptor **En lanzamiento** por proyecto en **Permisos** permanece disponible para iniciar solo ese proyecto.
- **Continuar automáticamente al iniciar** (activado de forma predeterminada) envía `/continue` cuando un inicio reanuda una conversación anterior con `--last`, ya sea que presionó **Correr** o que el proyecto se reanudó al iniciarlo.

Antes de enviar `/continue`, Deepsand lee el propio índice de sesión de DeepCode del volumen de estado del proyecto y verifica el estado de la conversación que `--last` abrirá. Sólo giros sin terminar — `processing`, `pending` o `failed` — continúan. Una sesión `completed` se queda sola porque la tarea ya terminó, `interrupted` registra una parada deliberada, y estados que pertenecen a una respuesta del operador (`waiting_for_user`, `ask_permission`, `permission_denied`) no reciben un giro sintético. Un estado ilegible omite la continuación automática en lugar de adivinar.

Una sesión nueva nunca recibe `/continue`. También se omite cuando una respuesta emergente restaurada ya está en cola. cuando la sesión se encuentra en un mensaje de GUI restaurado (responder ese mensaje es la continuación), o cuando aparece primero una ventana emergente de permiso o vista previa, o cuando detuviste la ejecución anterior tú mismo con `Ctrl+T`, `Esc`, **Detener**, o **Terminar la ejecución del agente**. Deepsand espera a que CLI reanudado informe que su entrada rápida está lista antes de enviar `/continue` o una respuesta en cola, vuelve a intentar un envío que se fusionó con el mensaje, y retiene la entrada escrita hasta que finaliza el envío en lugar de permitir que se una al mensaje. La continuación automática gasta tokens de modelo sin un nuevo aviso, por lo que se puede desactivar globalmente o anular por proyecto en **Permisos → Al iniciar** (**Usar configuración global**, **Continuar siempre**, o **Nunca continuar automáticamente**).

## Indicador de precios de DeepSeek

Cuando el modelo resuelto del proyecto seleccionado API es el propio punto final de DeepSeek (`api.deepseek.com`, incluyendo sus rutas versionadas), el encabezado muestra una insignia **Precios de aumento de DeepSeek** o **DeepSeek fuera de las horas pico**. Los proyectos dirigidos a otro proveedor no obtienen ninguna insignia, incluso si mencionan un modelo de DeepSeek.

El API oficial de DeepSeek cobra tarifas máximas durante dos períodos de días laborables: **01:00–04:00 UTC** y **06:00–10:00 UTC**. De lunes a viernes. Los fines de semana y días festivos chinos no son de máxima actividad; el indicador no sigue el calendario festivo chino, y el gráfico así lo dice.

- **Flotar** sobre la insignia para mostrar el gráfico semanal mientras el puntero permanece en la insignia o el gráfico.
- **Hacer clic** para fijar el gráfico abierto hasta que vuelva a hacer clic en la insignia, haga clic en otro lugar o presione Escape.
- El gráfico está organizado por día en su zona horaria local, con los rangos máximos en formato de 12 horas AM/PM. Los minutos se muestran sólo cuando son distintos de cero, entonces se muestra `11PM` en lugar de `11:00PM`, mientras que una zona de media hora muestra `6:30AM`.
- Un marcador vertical brillante en la fila de hoy muestra la hora local actual y se mueve con el reloj, incluso a la fila del día siguiente después de la medianoche.

## Actualizaciones y herramientas en caché

**Configuración → Actualizaciones** muestra la versión actual, busca una versión más reciente e instala actualizaciones firmadas. La instalación de una actualización reinicia Deepsand y detiene la ejecución de entornos sandbox.

Deepsand mantiene las herramientas que crea en un caché para que la siguiente imagen pueda copiarlas en lugar de compilarlas o descargarlas nuevamente. Es seguro dejar el caché en paz:

- Una entrada se reconstruye después de dos semanas.
- La aplicación pregunta a npm y crates.io qué ofrecen para las versiones en caché poco después del inicio y cada seis horas. **Compruébalo ahora** ejecuta la misma comprobación inmediatamente.
- Una entrada de caché que sea incorrecta para la compilación se descarta y no se confía en ella. El DeepCode CLI está anclado a la versión probada de la versión y es parte de la revisión del tiempo de ejecución, por lo que cambiar el pin reconstruye esa capa en la siguiente ejecución.

## Docker Desktop comparte

Docker Desktop registra cada carpeta utilizada como montaje de enlace y no elimina las entradas cuando una carpeta desaparece. Una larga lista de entradas obsoletas puede hacer que su capa de intercambio de archivos Windows sea más lenta y tenga más probabilidades de bloquearse.

**Configuración → Sandbox → Docker Desktop comparte** muestra cuántos recursos compartidos están configurados y cuántos ya no existen. **Podar acciones obsoletas** detiene a Docker Desktop, realiza una copia de seguridad de su archivo de configuración, elimina solo los recursos compartidos cuyas rutas faltan, inicia Docker Desktop nuevamente y verifica que el motor responde. Los caminos existentes nunca se eliminan.

Esta es una acción de mantenimiento, no algo que Deepsand haga durante el uso normal. La poda detiene todos los contenedores de la máquina mientras Docker Desktop se reinicia.

## Cuando Docker Desktop deja de responder

Antes de que se inicie un sandbox, Deepsand ejecuta una sonda de lectura limitada en cada directorio de host que está a punto de montar. Docker Desktop todavía puede responder a su plano de control (`version`, `ps`, `create`) mientras que su capa de intercambio de archivos deja de atender la llamada `docker cp` detrás de esa sonda. La sonda espera 15 segundos, luego informa que el tiempo de ejecución del contenedor no responde en lugar de culpar al directorio, y la barra de estado y el cuadro de error ofrecen **Reiniciar Docker Desktop** y vuelve a intentarlo.

Deepsand no reinicia Docker Desktop automáticamente, porque eso termina con todos los contenedores de la máquina. También evita que se ejecute la limpieza del contenedor durante un inicio: el barrido huérfano de inicio y el salto de barrido periódico mientras un inicio está en vuelo, y una limpieza que ya está en progreso finaliza antes de que comience la sonda de montaje, por lo tanto, eliminar un contenedor obsoleto montado en enlace no puede acelerar la sonda.

## Windows advertencia de compatibilidad

Docker Desktop requiere Windows 10 22H2 (compilación 19044) o más reciente. En una compilación Windows anterior, o cuando el host tiene un historial de apagados inesperados o comprobaciones de errores, Deepsand muestra una advertencia después de que se abre la ventana. Nunca bloquea un comienzo: **Continuar de todos modos** lo descarta para ese lanzamiento, y **No vuelvas a mostrar esto** lo apaga en **Configuración → General → Comportamiento → Advertir cuando esta compilación Windows no es compatible con Docker Desktop**. Una congelación del host en una compilación no compatible es un problema del host; `deepsandctl doctor` imprime la compilación Windows, registros recientes de apagados inesperados y la última verificación de errores para que pueda diagnosticarse después de un reinicio.

## Acceso remoto

**Configuración → Acceso remoto** puede servir la ventana Deepsand a otro dispositivo a través de HTTP. Está desactivado de forma predeterminada.

Cuando está habilitado, cada oyente tiene un token de portador, un bloqueo después de repetidos intentos fallidos y una vida útil opcional entre reinicios. Mantenga desactivada la vida útil predeterminada a menos que necesite una sesión remota de larga duración: una ventana abierta durante una tarde no debería seguir abierta el próximo mes.

Los clientes remotos pueden usar el mismo proyecto y superficie de terminal, pero no pueden reemplazar la credencial del modelo del host, instalar una actualización o salir del proceso del host. Esas siguen siendo acciones sólo de escritorio.

## Páginas relacionadas

- [Usando el terminal DeepCode](./deepcode-terminal)
- [Cómo funciona la caja de arena](./security)
- [Preguntas frecuentes](./faq)
