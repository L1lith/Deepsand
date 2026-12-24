---
title: Funciones de escritorio
description: >-
  Vistas previas del agente, campos de imágenes y archivos, finalización de una ejecución,
  reanudación y continuación automática de proyectos, cierre completo, comportamiento de inicio y
  bandeja, actualizaciones de herramientas, recuperación y recursos compartidos de Docker Desktop,
  compatibilidad con Windows y acceso remoto.
---

# Funciones de escritorio

Esta página cubre funciones que son útiles una vez instalado Deepsand. Si todavía estás configurando tu primer proyecto, comienza con [Empezando](./getting-started).

## Vistas previas del agente

El asistente puede mostrar una página o una imagen en la propia ventana de Deepsand en lugar de describirla únicamente en el terminal. El contenido lo representa el host, no el sandbox.

**La visualización de imágenes está activada de forma predeterminada** para nuevos proyectos; **Las vistas previas HTML son opcionales**. Cada capacidad tiene tres respuestas en **Herramientas → Interfaz del agente**: **Por defecto**, **Activado** y **Desactivado**:

- **vistas previas HTML**: una página estática para una maqueta, una elección de diseño o una comparación visual.
- **Visualización de imágenes**: una imagen o un carrusel de hasta 12 imágenes del proyecto o una carpeta compartida.

**Por defecto** sigue su valor predeterminado global personalizado en **Configuración → Nuevos valores predeterminados del proyecto**, luego el valor predeterminado integrado de Deepsand (imagen activada, HTML desactivado). La elección propia del proyecto, **Activado** o **Desactivado**, gana. Los proyectos existentes antes de que se introdujera esta configuración conservan la respuesta que ya tenían hasta que la cambie.

Las herramientas de catálogo utilizan la misma respuesta de tres vías. **Herramientas → Configurar valores predeterminados globales…** establece el valor predeterminado personalizado para cada herramienta; Los nuevos proyectos comienzan en el valor predeterminado y la opción Habilitado o Inhabilitado del proyecto aún prevalece.

### Lo que puede mostrar la vista previa

Se desinfecta una vista previa HTML en el host. JavaScript nunca se ejecuta y la vista previa no puede cargar páginas, formularios o archivos remotos desde su computadora. Esto es deliberado: un agente debería poder mostrarle un resultado sin recibir un navegador en vivo dentro de la ventana privilegiada.

Una vista previa de imagen acepta archivos PNG, JPEG, GIF y WebP de `/workspace` o una carpeta compartida. El host valida el archivo y envía los datos de la imagen de la ventana, nunca una ruta del host. Un carrusel puede llevar varias imágenes; utilice las flechas, los puntos o las teclas de flecha izquierda y derecha para explorarlos.

### Botones, campos de texto, campos de imagen y campos de archivo

El asistente puede agregar botones, campos de texto, campos de imagen, campos de archivo o un formulario de pregunta breve debajo de una vista previa. Estos controles son opcionales y el asistente elige sus etiquetas. Un botón envía su identificación de acción; un campo de texto envía lo que escribes. Una respuesta en carrusel también le indica al asistente qué imagen estabas mirando.

Un **campo de imagen** abre el selector de imágenes nativas o acepta un archivo PNG, JPEG, GIF o WebP eliminado. Un **campo de archivo** acepta cualquier archivo. Cualquiera de los dos también puede aceptar una carpeta descartada: Deepsand pregunta si desea otorgarle a la carpeta acceso de lectura, acceso de lectura/escritura o copiarla en la carpeta entrante temporal del sandbox. Un archivo o carpeta dentro de `/workspace` o una concesión se nombra donde el sandbox ya lo ve; cualquier cosa de otro lugar se copia a `/tmp/deepsand-incoming` después de que usted confirme. Los archivos grandes siguen las reglas del terminal: más de 64 MiB van a la carpeta de archivos adjuntos respaldados en disco en el volumen de estado persistente del sandbox en lugar del `/tmp` respaldado por RAM, los archivos de 128 MiB o más solicitan confirmación de tamaño primero, y las preguntas externas y de archivos grandes se combinan en un cuadro de diálogo cuando ambas aplican. Los recolectores y los bytes pegados tienen un límite de 25 MB. Solo se devuelven al modelo las rutas de la zona de pruebas, nunca una ruta del host.

Tanto las vistas previas HTML como las imágenes también pueden llevar un **formulario de pregunta**: un comentario opcional o una breve serie de preguntas enviadas juntas. Cada pregunta recibe una etiqueta nativa y un marcador de posición opcional o un campo multilínea fuera de la vista previa. La respuesta llega con el resto de la respuesta de la presentación; Siguen siendo datos para el modelo, no una decisión de permiso.

Las tres posibles respuestas son:

- **Enviado**: eligió un botón o envió un campo. El asistente recibe la elección y cualquier texto o ruta de archivo adjunto.
- **Cerrado**: descartaste la vista previa sin elegir. Se le dice al asistente que no vuelva a abrir el mismo.
- **Obstruido**: también desactivó esta capacidad de visualización para el proyecto. Eso es definitivo para el proyecto; Vuelva a activarlo en **Herramientas** si cambia de opinión.

Una vista previa es **no es un diálogo de permiso**. Responder uno nunca otorga una carpeta, un destino de red o un secreto. Cuando el asistente necesita acceso, todavía utiliza la solicitud de permiso normal.

### Pantalla completa, terminación y bloqueo

Utilice el botón de cuatro esquinas para expandir una vista previa a toda la ventana y el **×** rojo para cerrarla. El menú **…** contiene **Terminar la ejecución del agente** y **Bloque para este proyecto**.

**Cerca** cierra la ventana emergente y permite que el modelo continúe con el resultado. En su lugar, **Terminar la ejecución del agente** detiene el turno actual: Deepsand cierra la solicitud, descongela la zona de pruebas si la ventana emergente la contenía y envía la misma interrupción Esc que el terminal. El proyecto y su contenedor siguen ejecutándose. El bloqueo desactiva la capacidad de visualización del proyecto, y eso es definitivo hasta que la vuelva a activar en **Herramientas**.

Deepsand recuerda la pantalla completa por separado para las vistas previas HTML y las imágenes, por lo que la siguiente vista previa del mismo tipo se abre como la dejó por última vez.

### Ventanas emergentes restauradas

Una solicitud de permiso o una vista previa sin respuesta no se descarta cuando la sesión se detiene, la aplicación se cierra o Docker Desktop entra en modo de suspensión. El host almacena en caché la solicitud; en la siguiente ejecución, reanuda la última conversación y vuelve a abrir la ventana emergente con **"Restaurado desde una sesión anterior. Su respuesta reanudará la conversación".**.

Responderlo registra la decisión normal y vuelve a poner la respuesta en cola en la conversación reanudada. La antigua llamada a la herramienta en el contenedor nunca se vuelve a ejecutar, por lo que el mismo cuadro de diálogo no se puede volver a abrir después de responderlo; la decisión se entrega al modelo en lugar de perderse con el proceso detenido. Una vez que CLI reanudado informa que su sesión se ha cargado y su entrada de aviso está lista, Deepsand envía el mensaje en cola y vuelve a intentarlo si el primer envío se fusiona. La entrada escrita espera hasta que finalice el envío en lugar de unirse. Una respuesta emergente restaurada no va seguida de un `/continue` automático, porque la respuesta ya es la continuación.

## Tiempos de inactividad y estados

Deepsand pausa una zona de pruebas después de cinco minutos de tranquilidad. Leer o completar una ventana emergente cuenta como actividad; una ventana emergente sin respuesta se trata como inactiva una vez que ha estado abierta durante el mismo período y su solicitud se almacena en caché para la siguiente ejecución.

Después de treinta minutos de tranquilidad, cuando todos los entornos sandbox ya están inactivos, Deepsand detiene Docker Desktop para liberar su memoria. Un contenedor del que no puede dar cuenta (otra aplicación, otra instancia Deepsand o un huérfano) mantiene la VM en funcionamiento.

La ventana muestra el estado en tres lugares:

- **Lista de proyectos:** **preguntando** para una solicitud pendiente, **sostuvo** mientras hay una decisión abierta y **inactivo** cuando el entorno de pruebas está en pausa por inactividad.
- **Barra de terminales:** “pausado mientras está inactivo: escriba para reanudar”, “pausado mientras espera su respuesta” o “reanudando…” durante la primera pulsación de tecla.
- **Estado Docker:** **Docker dormido** después de la segunda etapa, con un botón **Iniciar Docker Desktop**. La acción Docker del menú de encendido cambia entre **Comenzar** y **Reanudar** de la misma manera.

## Salir al escritorio y a la bandeja

El botón de encendido en la parte inferior de la barra lateral izquierda abre un pequeño menú con **Minimizar a bandeja**, una acción Docker que muestra **Iniciar Docker Desktop** cuando está inactivo y **Reiniciar Docker Desktop** cuando se está ejecutando, y **Salir al escritorio**. Salir es una salida real: elimina el icono de la bandeja, cierra la ventana y detiene las zonas de pruebas. No deja un proceso oculto en la barra de tareas.

Al salir también se cierra Docker Desktop de forma predeterminada, después de que se detienen los entornos sandbox, por lo que la VM de Docker no permanece residente. Docker Desktop solo se detiene cuando ningún otro contenedor lo está utilizando, porque al detenerlo finalizan todos los contenedores de la máquina. **Configuración → Cerrar → Salir de Docker Desktop cuando se cierra Deepsand** desactiva esto; El **Salir y detener las cajas de arena** de la bandeja sigue la misma regla.

El botón de cierre normal sigue a **Ajustes → Cerrar**:

- Con **cerca de la bandeja** desactivado, al cerrar la ventana se detiene el entorno de pruebas y se cierra, y la configuración Docker Desktop se aplica como lo hace para el menú de encendido.
- Con él activado, la ventana se oculta y el icono de la bandeja vuelve a aparecer; Docker Desktop se queda solo.

**Configuración → Iniciando** controla si Deepsand comienza, con una ventana o en segundo plano sin una. Un inicio en segundo plano mantiene el icono de la bandeja disponible para que se pueda abrir la ventana.

## Reanudar proyectos y continuar conversaciones.

Dos configuraciones separadas en **Configuración → Comportamiento** controlan lo que sucede cuando se inicia un proyecto:

- **Reanudar proyectos en el lanzamiento** (desactivado de forma predeterminada) inicia todos los proyectos que se estaban ejecutando cuando Deepsand se cerró por última vez. El conmutador **En lanzamiento** por proyecto en **Permisos** permanece disponible para iniciar solo ese proyecto.
- **Continuar automáticamente al iniciar** (activado de forma predeterminada) envía `/continue` cuando un inicio reanuda una conversación anterior con `--last`, ya sea que presionó **Correr** o que el proyecto se reanudó en el inicio.

Antes de enviar `/continue`, Deepsand lee el índice de sesión propio de DeepCode del volumen de estado del proyecto y verifica el estado de la conversación que abrirá `--last`. Sólo se continúan los giros inacabados (`processing`, `pending` o `failed`). Una sesión `completed` se deja sola porque la tarea ya finalizó, `interrupted` registra una parada deliberada y a los estados que pertenecen a una respuesta del operador (`waiting_for_user`, `ask_permission`, `permission_denied`) no se les da turno sintético. Un estado ilegible omite la continuación automática en lugar de adivinar.

Una sesión nueva nunca recibe `/continue`. También se omite cuando una respuesta emergente restaurada ya está en cola, cuando la sesión se encuentra en un mensaje de GUI restaurado (responder ese mensaje es la continuación), o cuando aparece primero un permiso o una ventana emergente de vista previa, o cuando usted mismo detuvo la ejecución anterior con `Ctrl+T`, `Esc`, **Detener** o **Terminar la ejecución del agente**. Deepsand espera a que el CLI reanudado informe que su mensaje de entrada está listo antes de enviar `/continue` o una respuesta en cola, vuelve a intentar un envío que se fusionó con el mensaje y retiene la entrada escrita hasta que finaliza el envío en lugar de permitir que se una al mensaje. La continuación automática gasta tokens de modelo sin un nuevo mensaje, por lo que se puede desactivar globalmente o anular por proyecto en **Permisos → Al iniciar** (**Usar configuración global**, **Continuar siempre** o **Nunca continuar automáticamente**).

## Indicador de precios de DeepSeek

Cuando el modelo resuelto API del proyecto seleccionado es el propio punto final de DeepSeek (`api.deepseek.com`, incluidas sus rutas versionadas), el encabezado muestra una insignia **Precios de aumento de DeepSeek** o **DeepSeek fuera de las horas pico**. Los proyectos dirigidos a otro proveedor no obtienen ninguna insignia, incluso si mencionan un modelo de DeepSeek.

El API oficial de DeepSeek cobra tarifas máximas durante dos períodos de días laborables: **01:00–04:00 UTC** y **06:00–10:00 UTC**, de lunes a viernes. Los fines de semana y días festivos chinos no son de gran actividad; el indicador no sigue el calendario festivo chino, y el gráfico así lo dice.

- **Flotar** sobre la insignia para mostrar el gráfico semanal mientras el puntero permanece en la insignia o el gráfico.
- **Hacer clic** para fijar el gráfico abierto hasta que vuelva a hacer clic en la insignia, haga clic en otro lugar o presione Escape.
- El gráfico está organizado por día en su zona horaria local, con los rangos máximos en formato de 12 horas AM/PM. Los minutos se muestran solo cuando no son cero, por lo que se muestra `11PM` en lugar de `11:00PM`, mientras que una zona de media hora muestra `6:30AM`.
- Un marcador vertical brillante en la fila de hoy muestra la hora local actual y se mueve con el reloj, incluso a la fila del día siguiente después de la medianoche.

## Actualizaciones y herramientas en caché

**Configuración → Actualizaciones** muestra la versión actual, busca una versión más reciente e instala actualizaciones firmadas. La instalación de una actualización reinicia Deepsand y detiene la ejecución de entornos sandbox.

Deepsand mantiene las herramientas que crea en un caché para que la siguiente creación de imagen pueda copiarlas en lugar de compilarlas o descargarlas nuevamente. Es seguro dejar el caché en paz:

- Una entrada se reconstruye después de dos semanas.
- La aplicación pregunta a npm y crates.io qué ofrecen para las versiones en caché poco después del inicio y cada seis horas. **Compruébalo ahora** ejecuta la misma comprobación inmediatamente.
- Una entrada de caché que sea incorrecta para la compilación se descarta y no se confía en ella. El DeepCode CLI está anclado a la versión probada de la versión y es parte de la revisión del tiempo de ejecución, por lo que cambiar el pin reconstruye esa capa en la siguiente ejecución.

## acciones Docker Desktop

Docker Desktop registra cada carpeta utilizada como montaje de enlace y no elimina las entradas cuando una carpeta desaparece. Una larga lista de entradas obsoletas puede hacer que su capa de intercambio de archivos Windows sea más lenta y tenga más probabilidades de bloquearse.

**Configuración → Recursos compartidos Docker Desktop** muestra cuántos recursos compartidos están configurados y cuántos ya no existen. **Podar acciones obsoletas** detiene Docker Desktop, realiza una copia de seguridad de su archivo de configuración, elimina solo los recursos compartidos cuyas rutas faltan, inicia Docker Desktop nuevamente y verifica que el motor responda. Los caminos existentes nunca se eliminan.

Esta es una acción de mantenimiento, no algo que haga Deepsand durante el uso normal. La poda detiene todos los contenedores de la máquina mientras se reinicia Docker Desktop.

## Cuando Docker Desktop deja de responder

Antes de que se inicie un sandbox, Deepsand ejecuta una sonda de lectura limitada en cada directorio de host que está a punto de montar. Docker Desktop aún puede responder a su plano de control (`version`, `ps`, `create`) mientras su capa de intercambio de archivos deja de atender la llamada `docker cp` detrás de esa sonda. La sonda espera 15 segundos, luego informa que el tiempo de ejecución del contenedor no responde en lugar de culpar al directorio, y la barra de estado y el cuadro de error ofrecen **Reiniciar Docker Desktop** y reintento.

Deepsand no reinicia Docker Desktop automáticamente, porque eso finaliza todos los contenedores de la máquina. También evita que la limpieza del contenedor se ejecute durante un inicio: el barrido huérfano de inicio y el barrido periódico se saltan mientras un inicio está en curso, y una limpieza que ya está en progreso finaliza antes de que comience la sonda de montaje, por lo que eliminar un contenedor montado en enlace obsoleto no puede acelerar la sonda.

## Advertencia de compatibilidad Windows

Docker Desktop requiere Windows 10 22H2 (compilación 19044) o posterior. En una compilación Windows anterior, o cuando el host tiene un historial de apagados inesperados o comprobaciones de errores, Deepsand muestra una advertencia después de que se abre la ventana. Nunca bloquea un inicio: **Continuar de todos modos** lo descarta para ese lanzamiento y **No vuelvas a mostrar esto** lo desactiva en **Configuración → Comportamiento → Advertir cuando esta compilación Windows no es compatible con Docker Desktop**. Una congelación del host en una compilación no compatible es un problema del host; `deepsandctl doctor` imprime la compilación Windows, los registros recientes de apagados inesperados y la última verificación de errores para que pueda diagnosticarse después de reiniciar.

## Acceso remoto

**Configuración → Acceso remoto** puede mostrar la ventana Deepsand a otro dispositivo a través de HTTP. Está desactivado de forma predeterminada.

Cuando está habilitado, cada oyente tiene un token de portador, un bloqueo después de repetidos intentos fallidos y una vida útil opcional entre reinicios. Mantenga desactivada la vida útil predeterminada a menos que necesite una sesión remota de larga duración: una ventana abierta durante una tarde no debería seguir abierta el próximo mes.

Los clientes remotos pueden usar el mismo proyecto y superficie de terminal, pero no pueden reemplazar la credencial del modelo del host, instalar una actualización o salir del proceso del host. Esas siguen siendo acciones sólo de escritorio.

## Páginas relacionadas

- [Usando el terminal DeepCode](./deepcode-terminal)
- [Cómo funciona la caja de arena](./security)
- [Preguntas frecuentes](./faq)
