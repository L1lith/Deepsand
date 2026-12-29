---
title: Preguntas frecuentes
description: Respuestas cortas sobre proyectos, permisos, datos y actualizaciones.
outline: false
aside: false
---

# Preguntas frecuentes

Elija una categoría para abrirla. Cada sección se puede cerrar nuevamente.

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">Privacidad, archivos, y datos</span>
<span class="faq-topic-copy">Lo que puede ver el sandbox, donde viven tus conversaciones, y qué cambio de subvención.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Modelos, llaves, y secretos</span>
<span class="faq-topic-copy">Elegir un modelo, pagando menos, esfuerzo de pensamiento, y mantener las credenciales fuera de las solicitudes de modelos.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Proyectos en ejecución y Docker</span>
<span class="faq-topic-copy">Docker recuperación, uso sin conexión, y por qué una caja de arena o Docker Desktop se va a dormir.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">Vistas previas y permisos</span>
<span class="faq-topic-copy">Las vistas previas del asistente, formularios de preguntas, y las solicitudes que mantienen quieto el entorno sandbox.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal y salida</span>
<span class="faq-topic-copy">Nuevas líneas, copiar e interrumpir, archivos adjuntos, y salir sin un proceso oculto.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">Actualizaciones, herramientas, y seguridad</span>
<span class="faq-topic-copy">Actualizando la aplicación, usando la línea de comando, y reportar un problema de seguridad de manera responsable.</span>
</a>
<a class="faq-topic" href="#tasks-agents-and-appearance">
<span class="faq-topic-number">07</span>
<span class="faq-topic-title">Tareas, agentes, y apariencia</span>
<span class="faq-topic-copy">Colas de tareas, revisión de finalización controlada por el host, subagentes, temas y efectos de sonido.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">Privacidad, archivos, y datos</h2></summary>
<div class="faq-category-body">

### ¿DeepCode ve mi directorio personal?

No. El sandbox ve el directorio del proyecto en `/workspace` y los directorios que usted otorga explícitamente. El resto del sistema de archivos del host no está montado.

### ¿Qué sucede cuando apruebo una solicitud de directorio?

Deepsand agrega el directorio como una subvención, recrea el contenedor con el nuevo soporte adjunto, y reanuda la sesión DeepCode. Un sandbox en ejecución no puede obtener un montaje de enlace sin volver a crearse.

### ¿Dónde se almacenan mis conversaciones?

El historial de conversaciones, las sesiones, los archivos adjuntos y las habilidades generadas se encuentran en un volumen Docker por proyecto. La carpeta del proyecto en el disco contiene solo su código y archivos.

Eliminar un proyecto de Deepsand no elimina ese volumen. Limpiar los datos DeepCode de un proyecto elimina el volumen pero deja la carpeta del proyecto intacta.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Modelos, llaves, y secretos</h2></summary>
<div class="faq-category-body">

### ¿Dónde se almacenan las claves y los secretos de API?

Los secretos se cifran en reposo con una clave que se encuentra en el almacén de claves del sistema operativo, y se inyectan en el sandbox como variables de entorno solo cuando se inicia. La interfaz muestra nombres y longitudes, nunca los valores almacenados.

Las credenciales también se pueden heredar de la configuración de su host DeepCode. No se copian en la carpeta del proyecto.

### ¿Se envían secretos al modelo?

Los secretos del proyecto conocidos y la clave del modelo API se reemplazan con `[SECRET REDACTED]` en el cuerpo de la solicitud del modelo antes de salir del entorno de pruebas. Los archivos de texto que Deepsand copia se redactan de la misma manera. Esto detecta el accidente común en el que el agente repite un token o adjunta un archivo `.env`, pero no es una garantía: valores transformados o muy cortos, archivos binarios o comprimidos, y las solicitudes que no pasan por el cliente modelo aún pueden pasar. El contenido del archivo del espacio de trabajo se redacta cuando ingresa una solicitud de modelo; el archivo en el disco no cambia, por lo que las herramientas locales aún pueden usarlo.

### ¿Cada proyecto puede utilizar un modelo diferente?

Sí. Un proyecto puede heredar la configuración del host o anular el modelo, la URL base y las credenciales en su propia configuración. El selector de encabezado también puede elegir un modelo para el proyecto; **Aplazar la configuración** significa que el proyecto no fija ninguno.

### ¿Qué modelo debo utilizar para mantener bajos los costos?

Utilice un modelo flash para la mayoría de las tareas. Deepsand tiene como valor predeterminado `deepseek-v4-flash`, cuál es la opción más barata para la codificación diaria, explicaciones y ediciones. Reserve `deepseek-v4-pro` para trabajos donde el flash claramente tiene problemas o necesita su capacidad adicional, porque el modelo profesional cuesta más ejecutarlo.

Cambie de modelo desde el encabezado del proyecto o con `/model` en la terminal DeepCode. Si está probando Deepsand por primera vez, comience con flash y solo pase a pro cuando tenga una tarea que lo necesite.

### ¿Qué es la insignia de precio máximo en el encabezado?

Cuando un proyecto utiliza el propio punto final API de DeepSeek (`api.deepseek.com`), el encabezado muestra **Precios de aumento de DeepSeek** durante las ventanas pico de DeepSeek y **DeepSeek fuera de las horas pico** en caso contrario. Las ventanas de mayor actividad son de 01:00 a 04:00 UTC y de 06:00 a 10:00 UTC de lunes a viernes; los fines de semana y los días festivos chinos son de menor actividad, Aunque no se realiza un seguimiento del calendario festivo chino. Los proyectos que utilizan la URL base de otro proveedor no muestran la insignia.

Pase el cursor sobre la insignia para ver un gráfico diario de las horas en su zona horaria local o haga clic para fijarlo. Los tiempos usan el formato AM/PM de 12 horas, los minutos se muestran solo cuando son distintos de cero y un marcador brillante en la fila de hoy muestra la hora actual. Ver [Funciones de escritorio](./desktop#deepseek-pricing-indicator).

### ¿Qué hace el control deslizante de pensamiento?

El control deslizante de pensamiento está al lado del selector de modelo en el encabezado del proyecto. Controla cuánto razonamiento hace el modelo antes de responder.

| Detener | Lo que significa |
| --- | --- |
| **Apagado** | No lo pienses antes de responder. El más rápido, pero el menos cuidadoso. |
| **Rápido** | Un poco de reflexión, para pequeñas ediciones bien especificadas. |
| **Equilibrado** | Pensamiento moderado. El punto medio y el valor predeterminado sensato para el trabajo real. |
| **Profundo** | Piense lo más que pueda el modelo. El más lento y el más caro. |
| **Por defecto** | Aplazar al anfitrión `settings.json`; si no dice nada, DeepCode vuelve a Equilibrado. |

Mantenga el control deslizante en **Equilibrado** para la mayoría de las tareas. Es la configuración intermedia y da buenos resultados sin tener que pagar por el razonamiento más lento y costoso en cada solicitud. Pase a **Profundo** solo para problemas realmente difíciles. y utilice **Apagado** o **Rápido** para pequeños, ediciones predecibles.

### ¿Deepsand solo funciona con DeepSeek?

No. DeepSeek es el valor predeterminado porque es el modelo y el punto final con el que se envía Deepsand. pero Deepsand configura el DeepCode CLI con un nombre de modelo, URL base y clave API. Puede apuntar a otro proveedor que exponga un API al que CLI puede llamar, comúnmente un punto final compatible con OpenAI.

Establezca la URL base y el modelo del proveedor en **Configuración → Credenciales**, o en las propias credenciales de un proyecto, y almacene la clave API de ese proveedor en el mismo lugar. La política de red del sandbox también debe permitir el punto final del proveedor.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Proyectos en ejecución y Docker</h2></summary>
<div class="faq-category-body">

### ¿Qué pasa si Docker Desktop no se está ejecutando o ha dejado de responder?

Deepsand no puede iniciar un sandbox sin el motor Docker. Si se detiene Docker Desktop, presionando **Correr** se inicia y espera el motor; la barra de estado dice que se está iniciando en lugar de pedirle que inicie el demonio usted mismo. Deepsand vuelve a comprobar cuando la ventana recupera el foco.

A veces Docker Desktop sigue funcionando pero su motor ha dejado de responder. Reiniciar Deepsand no soluciona eso; Docker Desktop debe reiniciarse.

Docker también puede responder a su plano de control (`version`, `ps`, `create`) mientras que su capa de intercambio de archivos deja de atender la llamada `docker cp` detrás de la sonda de montaje de Deepsand. La sonda espera 15 segundos y luego informa que el tiempo de ejecución del contenedor no responde en lugar de culpar al directorio. Deepsand evita que se ejecute la limpieza del contenedor mientras se está iniciando, por lo que eliminar un contenedor obsoleto no puede acelerar la sonda y bloquear la misma capa.

- **Utilice el control en la aplicación cuando aparezca.** Si Deepsand detecta Docker Desktop, muestra **Reiniciar Docker Desktop…** en la barra de estado o advertencia del terminal. Ese control reinicia el motor Docker, incluido el proceso WSL que utiliza en Windows, y espera hasta que un contenedor pueda comenzar de nuevo.
- **Windows:** haga clic derecho en la ballena Docker en el área de notificación y elija **Reanudar**. Si falta esa opción, abre Docker Desktop, seleccione **Solucionar problemas**, luego **Reiniciar Docker Desktop**.
- **macOS:** haz clic en la ballena Docker en la barra de menú y elige **Reanudar**.
- **Linux:** abre el menú Docker Desktop, seleccione **Solucionar problemas**, luego **Reiniciar Docker Desktop**. Si usa Docker Engine en lugar de Docker Desktop, reiniciar su servicio, por ejemplo `sudo systemctl restart docker`.

Reiniciar Docker Desktop finaliza todos los contenedores de la máquina, incluidos contenedores no relacionados con Deepsand. Deepsand ofrece el reinicio pero no lo hace automáticamente. Consulte [Documentación de solución de problemas de Docker](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) para conocer el menú específico de la plataforma.

En Windows, Docker Desktop requiere Windows 10 22H2 (compilación 19044) o más reciente. Si Deepsand advierte que esta compilación no es compatible o que el host tiene un historial de apagados inesperados, se trata de un problema del anfitrión más que de un fracaso del proyecto; `deepsandctl doctor` imprime la compilación Windows, registros recientes de cierres inesperados y la última comprobación de errores. La advertencia nunca bloquea un inicio y se puede desactivar en **Configuración → General → Comportamiento**.

### ¿Cómo hago para que los proyectos regresen cuando se abre Deepsand?

Dos interruptores en **Configuración → General → Comportamiento** controlan el inicio:

- **Reanudar proyectos en el lanzamiento** (desactivado de forma predeterminada) inicia proyectos que se estaban ejecutando cuando Deepsand cerró por última vez. El modificador **En lanzamiento** por proyecto en **Permisos** inicia solo ese proyecto.
- **Continuar automáticamente al iniciar** (activado de forma predeterminada) envía `/continue` cuando cualquier inicio reanuda una conversación anterior con `--last`, para que el trabajo inacabado pueda retomarse sin previo aviso.

Antes de enviar `/continue`, Deepsand lee el propio estado de sesión de DeepCode desde el volumen del proyecto. Continúa sólo un giro inacabado (`processing`, `pending` o `failed`). Una tarea `completed` se queda sola, `interrupted` registra una parada deliberada, y una sesión esperando tu respuesta (`waiting_for_user`, `ask_permission`, `permission_denied`) no recibe un giro sintético. También se omite cuando no existe una conversación anterior, cuando detuviste la última ejecución tú mismo (`Ctrl+T`, `Esc`, **Detener**, o **Terminar la ejecución del agente**), cuando una respuesta emergente restaurada ya está en cola, cuando la sesión se encuentra en un mensaje de GUI restaurado, o cuando una ventana emergente de permiso o vista previa está esperando su respuesta. Deepsand espera hasta que el CLI reanudado haya cargado su mensaje de entrada antes de enviar `/continue` o una respuesta en cola, y retiene la entrada escrita hasta que finaliza el envío. Cada proyecto puede anular la configuración global de continuación automática en **Permisos → Al iniciar** (**Usar configuración global**, **Continuar siempre** o **Nunca continuar automáticamente**). La continuación automática inicia entornos sandbox y puede gastar tokens de modelo, por lo que la configuración global se puede desactivar.

### ¿Puedo usar Deepsand sin acceso a Internet?

El modelo necesita su punto final. Con el modo de red `none`, solo se puede acceder a ese punto final a través del proxy Deepsand. Las instalaciones de paquetes y otros accesos a la red fallarán a menos que permita los hosts que necesitan.

### ¿Por qué se detuvo el sandbox o Docker Desktop se quedó dormido?

Después de cinco minutos de tranquilidad, Deepsand pausa el sandbox para ahorrar CPU. Después de treinta minutos de tranquilidad, cuando cada zona de pruebas ya está en pausa, se detiene Docker Desktop para liberar la memoria de la VM. Interactuar con una ventana emergente cuenta como actividad, por lo que leer o completar una no activa el temporizador de inactividad. La lista de proyectos muestra **inactivo** o **sostuvo**, y el estado Docker muestra **Docker dormido** con un botón de Inicio; la siguiente ejecución lo activa automáticamente.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">Vistas previas y permisos</h2></summary>
<div class="faq-category-body">

### ¿Qué son las vistas previas HTML y la visualización de imágenes?

Dejan que el asistente muestre algo en la ventana Deepsand en lugar de describirlo solo en la terminal: una maqueta de página estática, una captura de pantalla, un gráfico, o un carrusel de imágenes. La visualización de imágenes está activada de forma predeterminada; Las vistas previas HTML están desactivadas de forma predeterminada. Cada uno tiene tres respuestas en **Herramientas → Interfaz del agente**: **Por defecto**, **Activado** y **Desactivado**. **Por defecto** sigue su valor predeterminado global personalizado en **Configuración → Agente → Nuevos valores predeterminados del proyecto**, luego el valor predeterminado incorporado de Deepsand, y gana la elección del propio proyecto **Activado** o **Desactivado**.

Una vista previa HTML se desinfecta en el host, no ejecuta JavaScript y no puede cargar páginas o archivos remotos desde su computadora. Una vista previa de imagen acepta PNG, JPEG, GIF y WebP del proyecto o de una carpeta compartida. Un carrusel puede contener hasta 12 imágenes, navegables con flechas, puntos o teclas de flecha.

Para controles de vista previa normales, el asistente puede agregar botones, campos de texto, campos de imagen y campos de archivo, y cualquier tipo de vista previa puede contener un formulario de pregunta breve: un comentario opcional o una serie de preguntas enviadas juntas. Son opcionales y sus etiquetas son redacción del propio asistente. La excepción es la revisión de una tarea de imagen: Deepsand representa sus propios botones fijos **Marcar tarea completa** y **Marcar tarea como no completada**, y el asistente proporciona solo la identificación de la tarea. Los campos de imagen y archivo aceptan un selector nativo o un drop; a una carpeta eliminada se le puede conceder acceso de lectura o lectura/escritura, o copiado en la carpeta entrante temporal del sandbox. Una respuesta de vista previa no es un permiso: nunca otorga una carpeta, un destino de red o un secreto. Utilice el menú **…** para finalizar la ejecución del agente actual o bloquear una capacidad de visualización para el proyecto; el bloqueo es definitivo hasta que lo vuelvas a activar en Herramientas. Consulte [Funciones de escritorio](./desktop) para conocer el flujo completo.

### ¿Por qué los botones dentro de una vista previa HTML no hacen nada?

Son parte de una página estática, no de controles en vivo. JavaScript está deshabilitado deliberadamente, por lo que un agente no puede ejecutar código en la ventana privilegiada de Deepsand. Si el asistente quiere elegir, debe agregar botones renderizados por el host, campos de texto o un formulario de pregunta debajo de la vista previa; esos son los controles que envían una respuesta.

### ¿Qué sucede con una vista previa abierta o una solicitud de permiso cuando Deepsand cierra?

Deepsand lo almacena en caché. En la siguiente ejecución, reanuda la última conversación y vuelve a abrir la ventana emergente con una nota **Restaurado desde una sesión anterior**. Responderlo retroalimenta la decisión en esa conversación reanudada; la antigua llamada a la herramienta en el contenedor nunca se vuelve a ejecutar, por lo que la ventana emergente no se vuelve a abrir después de responder. Deepsand espera hasta que el CLI reanudado informa que su entrada rápida está lista, luego envía la respuesta en cola y vuelve a intentarlo si el primer envío se fusiona, para que el trabajo no se pierda con el proceso detenido. Los datos ingresados durante el envío se retienen y se entregan posteriormente. Una respuesta emergente restaurada no va seguida de un `/continue` automático; la respuesta ya es la continuación.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Terminal y salida</h2></summary>
<div class="faq-category-body">

### ¿Cómo agrego una nueva línea a un mensaje?

Presione `Shift+Enter` o `Ctrl+J` donde desee el descanso. `Enter` solo envía el mensaje. El texto pegado de varias líneas se inserta con sus saltos de línea intactos en lugar de enviarse una línea a la vez.

### ¿Qué hace Ctrl+C ahora?

Copia la selección del terminal. Sin selección, no hace nada y nunca interrumpe. Utilice `Ctrl+T` para interrumpir el giro o comando en ejecución; `Esc` también interrumpe el giro del modelo actual. `Ctrl+Shift+C` es otro atajo de copia.

Interrumpir un turno también retira cualquier solicitud de permiso o vista previa del turno que estaba esperando, por lo que la ventana emergente no sobrevive a la conversación que lo solicitó.

### ¿Cómo busco en la terminal?

Presione `Ctrl+F`. Se abre una barra de búsqueda sobre la terminal y se enfoca el teclado; escribir resalta cada coincidencia en el desplazamiento hacia atrás y muestra la posición actual y el total. `Enter` pasa al siguiente partido, `Shift+Enter` al anterior, y `Esc` cierra la barra y devuelve el foco a donde estaba antes. Abrir o cerrar la barra no cambia el tamaño del terminal.

`Ctrl+Delete` y `Ctrl+Backspace` eliminan la palabra anterior o siguiente en el mensaje y en las respuestas a las preguntas de texto libre. Si presiona `Up` para explorar el historial de mensajes y luego `Down` retrocede hasta la entrada más reciente, se restaura cualquier borrador no enviado que estuviera escribiendo.

### ¿Puedo usar un caparazón normal?

Sí. Por encima de la terminal, cambiar de **Agente** a **Caparazón**. El modo Shell abre `bash -l` como usuario de sandbox en el mismo contenedor en ejecución, con el proyecto en `/workspace` y las mismas subvenciones. Es útil para inspeccionar archivos o ejecutar un comando sin preguntarle al modelo. El agente mantiene su propio proceso y conversación, y al volver a pintar el terminal en lugar de dejarlo en blanco. El shell todavía está dentro del límite de permisos y raíz de solo lectura, por lo que no puede instalar paquetes ni acceder a nada que el contenedor no tenga ya.

### ¿Cómo adjunto una captura de pantalla o un archivo?

Arrastre uno o más archivos o carpetas al terminal, o pegue una captura de pantalla o un archivo con `Ctrl+V`. Deepsand inserta la ruta de la zona de pruebas en el mensaje como texto; revíselo y presione `Enter` para enviar. Se hace referencia a un archivo dentro del proyecto o a una carpeta otorgada donde el sandbox ya lo ve. Un archivo pequeño de cualquier otro lugar se copia en una carpeta entrante efímera después de que usted confirme, y la opción **no me avises otra vez** está en **Configuración → General → Comportamiento**. Una carpeta eliminada abre la posibilidad de elegir entre una concesión de lectura, una concesión de lectura/escritura, copiarla o cancelarla; cancelar deja el texto del mensaje en su lugar.

Los archivos de más de 64 MiB van a la carpeta de archivos adjuntos respaldados en disco del sandbox en su volumen de estado persistente en lugar del `/tmp` respaldado por RAM. Los archivos de 128 MiB o más muestran su tamaño y solicitan confirmación antes de copiarlos; el mismo cuadro de diálogo maneja la pregunta externa al proyecto cuando ambas se aplican. Los archivos pegados o seleccionados tienen un límite de 25 MB. Un archivo muy grande colocado en la carpeta del proyecto ya está visible en `/workspace` y no necesita ninguna copia.

### ¿Cómo salgo de Deepsand por completo?

Utilice el botón de encendido en la parte inferior de la barra lateral izquierda y elija **Salir al escritorio**. Elimina el ícono de la bandeja, cierra la ventana y detiene las zonas de pruebas, incluso cuando **cerca de la bandeja** está activado. El mismo menú tiene **Minimizar a bandeja** y una acción Docker que inicia o reinicia Docker Desktop. Al salir también se cierra Docker Desktop de forma predeterminada, después de que se detengan los entornos sandbox y solo cuando no se esté ejecutando ningún otro contenedor, entonces la VM no permanece residente; **Configuración → General → Cerrar → Salir de Docker Desktop cuando Deepsand sale** lo apaga. El **Salir y detener las cajas de arena** de la bandeja sigue la misma regla. El botón de cierre normal sigue a **Ajustes → General → Cerrar**.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">Actualizaciones, herramientas, y seguridad</h2></summary>
<div class="faq-category-body">

### ¿Cómo actualizo Deepsand?

Abra **Ajustes**, entonces **Actualizaciones**, y busque una versión más nueva. Las versiones de lanzamiento descargan actualizaciones firmadas y reinician la aplicación después de instalar una. La instalación de una actualización detiene la ejecución de entornos sandbox.

### ¿Existe una interfaz de línea de comandos?

Sí. `deepsandctl` proporciona comandos sin cabeza como `doctor`, `plan`, `run`, `watch`, `requests` y `network`. La aplicación de escritorio y CLI comparten el mismo código de política en `deepsand-core`.

### ¿Cómo informo un problema de seguridad?

No abra una edición pública por un problema de seguridad. Comuníquese con los mantenedores de forma privada a través del canal de informes de seguridad del repositorio e incluya suficientes detalles para reproducir el problema.

</div>
</details>

<details id="tasks-agents-and-appearance" class="faq-category">
<summary><h2 class="faq-category-title">Tareas, agentes, y apariencia</h2></summary>
<div class="faq-category-body">

### ¿Cómo pongo en cola tareas para el agente?

Abra la pestaña **Tareas**, escriba una tarea en el compositor y elija **Envío automático** si el agente debe iniciarla tan pronto como se le solicite. Puede adjuntar archivos o carpetas, editar o reordenar tareas, responder la pregunta de un agente y aceptar o descartar tareas de seguimiento sugeridas. La cola son datos para el agente, no un permiso: nada en una tarea puede ampliar lo que puede alcanzar el sandbox. Ver [Tareas y aprobación de finalización.](./desktop#tasks-and-completion-approval).

### ¿Qué son los botones de revisión de tareas y aprobación de imágenes?

Cuando una imagen finaliza una tarea activa, Deepsand puede mostrar sus propios botones fijos **Marcar tarea completa** y **Marcar tarea como no completada** debajo de la imagen. Sus etiquetas y estilos verde/rojo están controlados por Deepsand, no por el asistente, que solo proporciona la identificación de la tarea. Completa marca la tarea realizada; no completo lo mantiene abierto y bloquea la herramienta `deepsand_task_complete` del asistente para esa tarea hasta que usted apruebe una revisión posterior.

Elija **Configuración → Agente → Finalización de tarea** para hacer **Permitir finalización silenciosa** (predeterminado) o **Requerir aprobación de imagen** el valor predeterminado global. Cada tarea puede anularla con su selector **Terminación**. Un clic para revisar una tarea nunca constituye una concesión de permiso; solo actualiza la lista de tareas.

### ¿Qué es la pestaña Agentes?

Muestra el agente DeepCode principal y los subagentes que ejecuta dentro del mismo proceso CLI. El árbol enumera el estado y el uso de tokens, y puede abrir transcripciones de solo lectura para varios agentes. La selección de un agente centra el terminal compartido en esa sesión; no inicia un segundo agente. Los subagentes heredan el mismo espacio aislado y los mismos permisos del proyecto y no pueden otorgar acceso adicional.

### ¿Cómo cambio el tema o activo efectos de sonido?

Abre **Configuración → Tema** para elegir Midnight, Candy Dusk, Daylight, Frutiger Aero, Sunset Ember, T-Rex Runner o Vaporwave Sunset. Los temas se aplican inmediatamente, y **Movimiento temático** o **Velocidad de animación** pueden atenuar o eliminar animaciones decorativas. El tema Vaporwave también tiene controles de paleta, velocidad del horizonte (60–160 BPM) y línea de exploración CRT.

Abra **Configuración → Efectos de sonido** para habilitar los sonidos de alerta (desactivados de forma predeterminada), elegir un sonido y volumen por evento, cargar audio personalizado de hasta 8 MB por archivo, y limitar la reproducción cuando no estés cerca del teclado, cuando la ventana está desenfocada, o ambos. Los temas y sonidos son preferencias locales y nunca cambian la zona de pruebas.

</div>
</details>

<script setup>
import { onBeforeUnmount, onMounted } from "vue";

function openHashedCategory() {
  const hash = window.location.hash;
  if (!hash) return;
  const target = document.querySelector(hash);
  const category = target?.closest?.("details.faq-category");
  if (category instanceof HTMLDetailsElement) category.open = true;
}

onMounted(() => {
  openHashedCategory();
  window.addEventListener("hashchange", openHashedCategory);
});

onBeforeUnmount(() => {
  window.removeEventListener("hashchange", openHashedCategory);
});
</script>
