---
title: Empezando
description: Instale Deepsand, cree su primer proyecto y ejecute su zona de pruebas.
---

# Empezando

Deepsand te ayuda a trabajar con un asistente de codificación de IA en un proyecto real sin darle acceso a ese asistente al resto de tu computadora. No es necesario comprender Docker ni la línea de comando para utilizar el flujo básico.

Si primero quieres tener una visión más amplia, lee [¿Qué es Deepsand?](./what-is-deepsand).

## Requisitos

- Docker Desktop en Windows o macOS, o Docker Engine en Linux.
- Windows, macOS o Linux computadora. [pagina de descargas](../download) detecta el sistema y enumera los instaladores coincidentes.
- No se necesita instalación de Node.js o Rust a menos que esté compilando Deepsand desde el código fuente.

Docker Desktop debe estar instalado. Si está parado, al presionar **Correr** se pone en marcha y se espera el motor; la barra de estado dice que se está iniciando en lugar de pedirle que inicie el demonio usted mismo. Si el demonio aún se está iniciando, la barra de estado lo indica y ofrece verificarlo nuevamente. Docker Desktop también puede estar ejecutándose pero no responde; si Deepsand dice que el demonio no responde, reinicie Docker Desktop. Cuando Deepsand detecta Docker Desktop muestra un control **Reiniciar Docker Desktop…**. Ver [qué hacer si Docker Desktop no se está ejecutando o ha dejado de responder](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).

## Instalar

Abra el [Deepsand página de descargas](../download). Detecta su sistema operativo y enumera el último Windows, Instaladores macOS y Linux de la versión actual GitHub. Elija el paquete para su computadora, instálelo y luego inicie Deepsand.

Si está desarrollando Deepsand, el repositorio README tiene los comandos source-build y hot-reload.

## Primera carrera

No necesita DeepCode instalado o configurado antes de usar Deepsand. Deepsand ejecuta DeepCode dentro del entorno sandbox y viene con valores predeterminados razonables para el modelo y el punto final.

Lo único que necesitas es una clave modelo API. La siguiente sección explica cómo obtener una clave DeepSeek, o puede usar una clave de otro proveedor. Guárdalo en **Configuración → Credenciales → tecla API**.

Si ya utiliza DeepCode CLI en esta computadora, Deepsand puede heredar el modelo, URL base y clave de su configuración DeepCode existente. Un proyecto también puede anular esas credenciales en su propia configuración.

## Obtener una clave API

Deepsand necesita una clave API de un proveedor de modelos antes de que el asistente pueda ejecutarse.

- **Si no tienes uno:** sigue a [Obtenga una clave DeepSeek API](./deepseek-api). Le explica cómo crear una cuenta, agregar crédito, crear una clave y regresar a Deepsand.
- **Si ya tienes uno:** abre **Configuración → Credenciales**, péguelo en el campo **API clave** y seleccione **Guardar clave**.
- **Si desea una clave específica del proyecto:** abre la configuración de ese proyecto e ingrésala allí.

La clave de toda la aplicación se guarda en el almacén de claves de su sistema operativo, no en el archivo de estado de Deepsand. La ventana solo muestra los últimos cuatro caracteres después de guardar.

## Crear un proyecto

1. Seleccione **Nuevo proyecto** en la barra lateral.
2. Dale un nombre al proyecto.
3. Elija el directorio de trabajo.
4. Crea el proyecto.

El directorio de trabajo se convierte en `/workspace` dentro del entorno limitado. Deepsand rechaza rutas como la raíz del sistema de archivos, su directorio de inicio, almacenes de credenciales y su propio directorio de datos.

## Elige un modelo

Utilice un **modelo flash** para la mayoría de las tareas. Deepsand tiene como valor predeterminado `deepseek-v4-flash`, cuál es la opción más barata para la codificación diaria, explicaciones y ediciones. Cambie a `deepseek-v4-pro` sólo cuando Flash claramente tenga dificultades con una tarea; el modelo profesional cuesta más de ejecutar.

Puedes cambiar el modelo en **Ajustes**, desde el encabezado del proyecto, o con `/model` en la terminal DeepCode.

## Elige un nivel de pensamiento

El control deslizante de pensamiento está al lado del selector de modelo en el encabezado del proyecto. Controla cuánto razonamiento hace el modelo antes de responder.

- **Apagado:** sin pensar. El más rápido, pero el menos cuidadoso.
- **Rápido:** un poco de reflexión, para pequeñas ediciones bien especificadas.
- **Equilibrado:** pensamiento moderado y parada intermedia. Este es el valor predeterminado sensato para el trabajo real.
- **Profundo:** razonamiento máximo. El más lento y el más caro.
- **Por defecto:** difiere al anfitrión `settings.json`; si no dice nada, DeepCode vuelve a Equilibrado.

Mantenga el control deslizante en **Equilibrado** para la mayoría de las tareas. Da buenos resultados sin tener que pagar por el razonamiento más lento y costoso en cada solicitud. Utilice **Profundo** sólo para problemas realmente difíciles. y **Apagado** o **Rápido** para pequeños, ediciones predecibles.

## ejecutar un proyecto

1. Seleccione el proyecto.
2. Presione **Correr**.
3. Si falta la imagen, Deepsand la compila primero y muestra el resultado de la compilación en la pestaña Actividad.
4. El DeepCode CLI comienza dentro del contenedor y aparece en la terminal.

Detener la caja de arena finaliza el contenedor. Al iniciarlo de nuevo, se reanuda la sesión DeepCode anterior, cuando exista una. **Configuración → General → Comportamiento → Reanudar proyectos al iniciar** (desactivado de forma predeterminada) puede iniciar proyectos que se estaban ejecutando cuando Deepsand cerró, mientras que **Continuar automáticamente al iniciar** (activado de forma predeterminada) envía `/continue` cuando una conversación reanudada todavía tiene trabajo sin terminar. Una tarea completada no continúa; cada proyecto puede anular la configuración global de continuación automática en **Permisos → Al iniciar**.

## Usando el terminal DeepCode

La pestaña **Terminal** es la sesión DeepCode CLI en vivo. Escriba una solicitud y presione **Ingresar**, o use un comando de barra diagonal para controlar la sesión. `/new` inicia una nueva conversación, `/resume` continúa uno anterior, `/model` cambia el modelo, y `/` abre el menú de comandos. El interruptor **Agente / Shell** encima del terminal puede abrir un `bash` normal en el mismo sandbox sin interrumpir al agente.

`Shift+Enter` o `Ctrl+J` agrega un salto de línea. `Ctrl+C` copia la selección, mientras que `Ctrl+T` interrumpe el giro en carrera. Presione `Ctrl+F` para buscar el terminal, `Ctrl+Delete` o `Ctrl+Backspace` para eliminar una palabra, y `Up`/`Down` para explorar el historial sin perder un borrador no enviado. Arrastre archivos o carpetas al terminal o pegue una captura de pantalla y Deepsand insertará la ruta de la zona de pruebas por usted; en su lugar, se puede otorgar o copiar una carpeta descartada, y los archivos grandes preguntan antes de copiar.

Lea [Usando el terminal DeepCode](./deepcode-terminal) para conocer los comandos principales, los atajos de teclado y los pasos de recuperación.

La pestaña **Tareas** le permite poner en cola el trabajo del agente, adjuntar archivos o carpetas y elegir el envío automático. Cuando una imagen termina una tarea, Deepsand puede mostrar los botones **Marcar tarea completa** y **Marcar tarea como no completada** controlados por el host; el asistente no puede cambiar sus etiquetas ni colores. Una tarea puede requerir aprobación de imagen por tarea o a través de **Configuración → Agente → Finalización de tarea**. La pestaña **Agentes** muestra el agente principal y los subagentes que ejecuta, que comparten el mismo entorno limitado. Consulte [Funciones de escritorio](./desktop#tasks-and-completion-approval) para conocer la cola de tareas y el flujo de revisión.

## Responder solicitudes de permiso

Cuando DeepCode necesita un directorio, un destino de red, una herramienta u otro recurso, Deepsand pausa el sandbox y muestra la solicitud.

- **Conceder acceso** permite la solicitud y reanuda la sesión.
- **Ahora no** lo rechaza esta vez; El modelo puede volver a preguntar más tarde.
- **no vuelvas a preguntar** lo rechaza, y Deepsand luego rechaza esa ruta (y todo lo que hay debajo de ella) o ese host (y sus subdominios), no sólo en palabras. Cada bloque aparece en Permisos, donde puedes eliminarlo nuevamente.
- Una concesión de directorio recrea el contenedor con el nuevo montaje adjunto.

Las vistas previas del asistente utilizan la misma idea: son preguntas para usted, no concesiones de permisos, y la zona de pruebas permanece en pausa mientras hay una abierta. Después de cinco minutos de tranquilidad, la lista de proyectos muestra **inactivo**; escribir en la terminal lo reanuda. Después de treinta minutos de tranquilidad con todos los sandbox inactivos, Docker Desktop puede mostrar **Docker dormido**; Ejecute o **Iniciar Docker Desktop** lo activa.

Si una solicitud o vista previa sin respuesta está abierta cuando se detiene la sesión o se cierra la aplicación, Deepsand lo restaura en la siguiente ejecución y envía su respuesta a la conversación reanudada. La respuesta en cola se envía una vez que CLI está inactivo y la entrada escrita mientras tanto espera hasta que finaliza.

Lea [Cómo funciona la caja de arena](./security) antes de otorgar acceso a un directorio que contenga archivos confidenciales.

## Hazlo tuyo

Abra **Ajustes** para ajustar la aplicación sin cambiar lo que puede alcanzar la zona de pruebas:

- **Tema** elige uno de los siete temas: Medianoche (predeterminado), anochecer de caramelo, Luz, Frutiger Aero, ascua del atardecer, T-Rex Runner o Vaporwave Sunset, y controla la velocidad de la animación y el movimiento por tema.
- **Efectos sonoros** está desactivado de forma predeterminada. Actívelo para elegir sonidos y volúmenes por evento, subir audio personalizado, y limitar los sonidos cuando estás lejos del teclado, cuando la ventana no está enfocada, o ambos.
- **Agente → Finalización de tarea** establece si las tareas pueden finalizar en silencio o requerir la aprobación de la imagen de forma predeterminada; cada tarea puede anularla en la pestaña Tareas.

## donde encontrar cosas

| Área | Lo que muestra |
| --- | --- |
| Terminales | La sesión DeepCode en vivo dentro del sandbox. |
| Agentes | El árbol de agentes y las transcripciones de solo lectura para el agente principal y sus subagentes; enfoca el terminal compartido. |
| Tareas | La cola de tareas del proyecto, archivos adjuntos, sugerencias de seguimiento y aprobación de finalización. |
| Permisos | Directorios compartidos, la lista de permitidos de la red y la pista de auditoría. |
| Herramientas | Herramientas integradas en la imagen del proyecto, capacidades agrupadas, idiomas, administradores de paquetes, utilidades, ingeniería inversa. Cada herramienta puede ser **Por defecto**, **Activado** o **Desactivado**; **Por defecto** sigue sus valores predeterminados globales personalizados y luego los valores predeterminados de la aplicación de Deepsand. Las herramientas del catálogo están desactivadas de forma predeterminada, la visualización de imágenes está activada y al cambiar una herramienta se reconstruye la imagen. |
| Secretos | Valores cifrados inyectados como variables de entorno al inicio. |
| Actividad | Los argumentos `docker run` exactos, el registro de compilación y los intentos de salida bloqueados. |

## Próximos pasos

- [Cómo funciona la caja de arena](./security)
- [Preguntas frecuentes](./faq)
