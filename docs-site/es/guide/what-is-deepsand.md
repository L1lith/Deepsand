---
title: ¿Qué es Deepsand?
description: >-
  Una guía en lenguaje sencillo sobre lo que hace Deepsand, para quién es y por qué es más seguro
  que entregarle toda su computadora a un asistente de IA.
---

# ¿Qué es Deepsand?

Deepsand es una aplicación de escritorio que permite a un asistente de codificación de IA ayudar con un proyecto dentro de su propio espacio de trabajo independiente.

Piense en ello como un banco de trabajo en otra habitación. Traes el proyecto con el que quieres ayuda. El asistente puede utilizar esa mesa de trabajo y los materiales que le entregues, pero no puede deambular por el resto de tu casa.

## Para que sirve

- Corregir un error en un sitio web o programa pequeño.
- Agregar una característica a un proyecto existente.
- Explicando el código que heredaste o no reconoces.
- Redacción de pruebas, documentación o un primer borrador.
- Explorar un repositorio desconocido sin darle acceso a un asistente a todo lo demás en su máquina.
- Revisar una página generada, una captura de pantalla o un conjunto de imágenes y elegir qué cambiar.

No necesita saber cómo funciona Docker y no necesita ser un desarrollador profesional para comenzar. Si puede elegir una carpeta y presionar un botón, puede usar el flujo básico.

## ¿Por qué no utilizar simplemente una ventana de chat?

Una ventana de chat puede sugerir código, pero no puede ejecutar su proyecto, leer los archivos que lo rodean ni comprobar si su sugerencia realmente funciona.

Deepsand le brinda al asistente un proyecto real y herramientas reales. Puede ejecutar comandos, editar archivos y probar el resultado, mientras que el espacio de trabajo mantiene ese trabajo alejado del resto de su computadora.

## Viendo lo que hizo el asistente

Cuando las vistas previas están habilitadas, el asistente puede mostrar una maqueta de página, una captura de pantalla o un carrusel de imágenes en la ventana de Deepsand. Para vistas previas normales también puede agregar botones, campos de texto o un formulario de pregunta breve, para que puedas elegir una opción o describir un cambio en lugar de escribirlo en la terminal.

Cuando una imagen termina una tarea, puedes revisarlo con los botones **Marcar tarea completa** y **Marcar tarea como no completada** de Deepsand. Deepsand elige esas etiquetas y su estilo verde/rojo, no el asistente, y un clic actualiza la lista de tareas directamente. Puede solicitar la aprobación de la imagen para una tarea o como valor predeterminado para nuevas tareas.

Esta es una forma de ver el resultado, no un navegador en vivo. Las páginas de vista previa no pueden ejecutar JavaScript, cargar contenido remoto ni acceder a sus archivos, y responder una nunca otorga acceso a nada. Si ya no desea la capacidad, abra el menú **…** en la vista previa y bloquéelo para el proyecto.

Si deja una vista previa o una solicitud de permiso sin respuesta cuando se detiene la sesión, Deepsand lo restaura en la siguiente ejecución y envía su respuesta a la conversación reanudada.

## Una lista de tareas y ayudantes.

La pestaña **Tareas** le permite anotar el trabajo para el asistente, adjuntar archivos o carpetas y elegir si cada tarea se envía automáticamente. El asistente puede leer la cola, hacer preguntas sobre una tarea y sugerir tareas de seguimiento para que las acepte o rechace. También puede decidir que una tarea debe aprobarse a partir de una imagen revisada antes de poder marcarla como completada.

Para trabajos más grandes, DeepCode puede ejecutar subagentes junto con el asistente principal. La pestaña **Agentes** muestra el árbol de agentes y las transcripciones de solo lectura, para que pueda ver qué ayudante está trabajando en qué manteniendo la misma zona de pruebas y los mismos permisos.

## Qué significa "un espacio de trabajo separado"

El asistente ve la carpeta del proyecto que elige y las carpetas que comparte deliberadamente. No ve automáticamente sus documentos, fotos, descargas, otros proyectos, contraseñas ni el resto de su disco.

Cuando necesita algo fuera del espacio de trabajo, tiene que preguntar. Deepsand pausa el asistente y le muestra la solicitud. No se comparte nada hasta que lo apruebes.

## para quien es

- **Personas que son nuevas en la codificación:** obtenga ayuda con un proyecto pequeño sin aprender primero una herramienta contenedora.
- **Desarrolladores experimentados:** le da a un agente de IA un entorno limitado, inspeccionar el comando Docker exacto, y controlar el acceso a la red y a las herramientas.
- **Cualquiera que quiera un segundo par de manos:** mantenga al asistente concentrado en un proyecto en lugar de exponer una máquina completa.

## De qué tienes el control

- Qué carpeta utiliza cada proyecto.
- A qué carpetas adicionales, si corresponde, puede acceder el asistente.
- Con qué sitios web puede contactar.
- Qué herramientas están instaladas en el espacio de trabajo.
- Qué modelo y credenciales se utilizan.
- Cuando el espacio de trabajo comienza y se detiene.
- Si las tareas pueden finalizar en silencio o requerir su aprobación de una imagen revisada.

## Más información

- [Instala Deepsand y crea tu primer proyecto](./getting-started)
- [Cómo funciona la caja de arena](./security)
- [Debajo del capó](./for-developers) por el diseño técnico
- [Preguntas frecuentes](./faq)
