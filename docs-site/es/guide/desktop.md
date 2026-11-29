---
title: Funciones de escritorio
description: >-
  Vistas previas de agentes, carruseles de imágenes, cierre completo, comportamiento de inicio y
  bandeja, actualizaciones de herramientas, recursos compartidos Docker Desktop y acceso remoto.
---

# Funciones de escritorio

Esta página cubre funciones que son útiles una vez instalado Deepsand. Si todavía estás configurando tu primer proyecto, comienza con [Empezando](./getting-started).

## Vistas previas del agente

El asistente puede mostrar una página o una imagen en la propia ventana de Deepsand en lugar de describirla únicamente en el terminal. El contenido lo representa el host, no el sandbox.

Las vistas previas son **desactivado por defecto**. Actívelos para un proyecto en **Herramientas → Interfaz del agente**:

- **vistas previas HTML**: una página estática para una maqueta, una elección de diseño o una comparación visual.
- **Visualización de imágenes**: una imagen o un carrusel de hasta 12 imágenes del proyecto o una carpeta compartida.

Los nuevos proyectos pueden comenzar con cualquiera de las capacidades ya activadas. Establezca los valores predeterminados en **Configuración → Nuevos valores predeterminados del proyecto**. Los proyectos existentes mantienen sus propios interruptores.

### Lo que puede mostrar la vista previa

Se desinfecta una vista previa HTML en el host. JavaScript nunca se ejecuta y la vista previa no puede cargar páginas, formularios o archivos remotos desde su computadora. Esto es deliberado: un agente debería poder mostrarle un resultado sin recibir un navegador en vivo dentro de la ventana privilegiada.

Una vista previa de imagen acepta archivos PNG, JPEG, GIF y WebP de `/workspace` o una carpeta compartida. El host valida el archivo y envía los datos de la imagen de la ventana, nunca una ruta del host. Un carrusel puede llevar varias imágenes; utilice las flechas, los puntos o las teclas de flecha izquierda y derecha para explorarlos.

### Botones, campos de texto y respuestas.

El asistente puede agregar botones y campos de texto debajo de una vista previa. Estos controles son opcionales y el asistente elige sus etiquetas. Un botón envía su identificación de acción; un campo de texto envía lo que escribes. Una respuesta en carrusel también le indica al asistente qué imagen estabas mirando.

Las tres posibles respuestas son:

- **Enviado**: eligió un botón o envió un campo de texto. El asistente recibe la elección y cualquier texto.
- **Cerrado**: descartaste la vista previa sin elegir. Se le dice al asistente que no vuelva a abrir el mismo.
- **Obstruido**: también desactivó esta capacidad de visualización para el proyecto. Eso es definitivo para el proyecto; Vuelva a activarlo en **Herramientas** si cambia de opinión.

Una vista previa es **no es un diálogo de permiso**. Responder uno nunca otorga una carpeta, un destino de red o un secreto. Cuando el asistente necesita acceso, todavía utiliza la solicitud de permiso normal.

### Pantalla completa y bloqueo

Utilice el botón de cuatro esquinas para expandir una vista previa a toda la ventana y el botón rojo **×** para cerrarla. El menú **…** contiene **Bloque para este proyecto**. Deepsand recuerda la pantalla completa por separado para las vistas previas HTML y las imágenes, por lo que la siguiente vista previa del mismo tipo se abre como la dejó por última vez.

## Salir al escritorio y a la bandeja

El botón de encendido en la parte inferior de la barra lateral izquierda abre un pequeño menú con **Salir al escritorio**. Esa es una salida real: elimina el ícono de la bandeja, cierra la ventana y detiene las zonas de pruebas. No deja un proceso oculto en la barra de tareas.

El botón de cierre normal sigue a **Configuración → Comportamiento**:

- Con **cerca de la bandeja** desactivado, al cerrar la ventana se detiene el entorno de pruebas y se cierra.
- Con él activado, la ventana se oculta y el icono de la bandeja es el camino de regreso.

**Configuración → Iniciando** controla si Deepsand comienza, con una ventana o en segundo plano sin una. Un inicio en segundo plano mantiene el icono de la bandeja disponible para que se pueda abrir la ventana. Los entornos sandbox todavía se inician solo cuando los ejecutas.

## Actualizaciones y herramientas en caché

**Configuración → Actualizaciones** muestra la versión actual, busca una versión más reciente e instala actualizaciones firmadas. La instalación de una actualización reinicia Deepsand y detiene la ejecución de entornos sandbox.

Deepsand mantiene las herramientas que crea en un caché para que la siguiente creación de imagen pueda copiarlas en lugar de compilarlas o descargarlas nuevamente. Es seguro dejar el caché en paz:

- Una entrada se reconstruye después de dos semanas.
- La aplicación pregunta a npm y crates.io qué ofrecen para las versiones en caché poco después del inicio y cada seis horas. **Compruébalo ahora** ejecuta la misma comprobación inmediatamente.
- Una entrada de caché que sea incorrecta para la compilación se descarta y no se confía en ella. El DeepCode CLI se actualiza por separado antes de cada inicio.

## acciones Docker Desktop

Docker Desktop registra cada carpeta utilizada como montaje de enlace y no elimina las entradas cuando una carpeta desaparece. Una larga lista de entradas obsoletas puede hacer que su capa de intercambio de archivos Windows sea más lenta y tenga más probabilidades de bloquearse.

**Configuración → Recursos compartidos Docker Desktop** muestra cuántos recursos compartidos están configurados y cuántos ya no existen. **Podar acciones obsoletas** detiene Docker Desktop, realiza una copia de seguridad de su archivo de configuración, elimina solo los recursos compartidos cuyas rutas faltan, inicia Docker Desktop nuevamente y verifica que el motor responda. Los caminos existentes nunca se eliminan.

Esta es una acción de mantenimiento, no algo que haga Deepsand durante el uso normal. La poda detiene todos los contenedores de la máquina mientras se reinicia Docker Desktop.

## Acceso remoto

**Configuración → Acceso remoto** puede mostrar la ventana Deepsand a otro dispositivo a través de HTTP. Está desactivado de forma predeterminada.

Cuando está habilitado, cada oyente tiene un token de portador, un bloqueo después de repetidos intentos fallidos y una vida útil opcional entre reinicios. Mantenga desactivada la vida útil predeterminada a menos que necesite una sesión remota de larga duración: una ventana abierta durante una tarde no debería seguir abierta el próximo mes.

Los clientes remotos pueden usar el mismo proyecto y superficie de terminal, pero no pueden reemplazar la credencial del modelo del host, instalar una actualización o salir del proceso del host. Esas siguen siendo acciones sólo de escritorio.

## Páginas relacionadas

- [Usando el terminal DeepCode](./deepcode-terminal)
- [Cómo funciona la caja de arena](./security)
- [Preguntas frecuentes](./faq)
