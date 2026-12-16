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

Las herramientas de catálogo utilizan la misma respuesta de tres vías. **Herramientas → Configurar valores predeterminados globales…** establece el valor predeterminado personalizado para cada herramienta; Los nuevos proyectos comienzan en el valor predeterminado y la opción Habilitado o Inhabilitado del proyecto sigue prevaleciendo.

### Lo que puede mostrar la vista previa





### Botones, campos de texto, campos de imagen y campos de archivo

El asistente puede agregar botones, campos de texto, campos de imagen, campos de archivo o un formulario de pregunta breve debajo de una vista previa. Estos controles son opcionales y el asistente elige sus etiquetas. Un botón envía su identificación de acción; un campo de texto envía lo que escribes. Una respuesta en carrusel también le indica al asistente qué imagen estabas mirando.







- 
- 
- 

Una vista previa es **no es un diálogo de permiso**. Responder uno nunca otorga una carpeta, un destino de red o un secreto. Cuando el asistente necesita acceso, todavía utiliza la solicitud de permiso normal.

### Pantalla completa, terminación y bloqueo

Utilice el botón de cuatro esquinas para expandir una vista previa a toda la ventana y el botón rojo **×** para cerrarla. El menú **…** contiene **Terminar la ejecución del agente** y **Bloque para este proyecto**.

**Cerca** cierra la ventana emergente y permite que el modelo continúe con el resultado. En su lugar, **Terminar la ejecución del agente** detiene el turno actual: Deepsand cierra la solicitud, descongela la zona de pruebas si la ventana emergente la contenía y envía la misma interrupción Esc que la terminal. El proyecto y su contenedor siguen ejecutándose. El bloqueo desactiva la capacidad de visualización del proyecto, y eso es definitivo hasta que la vuelva a activar en **Herramientas**.

Deepsand recuerda la pantalla completa por separado para las vistas previas HTML y las imágenes, por lo que la siguiente vista previa del mismo tipo se abre como la dejó por última vez.

### Ventanas emergentes restauradas

Una solicitud de permiso o una vista previa sin respuesta no se descarta cuando la sesión se detiene, la aplicación se cierra o Docker Desktop entra en modo de suspensión. El host almacena en caché la solicitud; en la siguiente ejecución, reanuda la última conversación y vuelve a abrir la ventana emergente con **"Restaurado desde una sesión anterior. Su respuesta reanudará la conversación".**.

Responderlo registra la decisión normal y vuelve a poner la respuesta en cola en la conversación reanudada. La antigua llamada a la herramienta en el contenedor no se puede reproducir, pero la decisión se entrega al modelo en lugar de perderse con el proceso detenido. Cuando el CLI reanudado llega a un mensaje inactivo estable, Deepsand envía el mensaje en cola; la entrada escrita espera hasta que finalice el envío en lugar de unirse a él. Una respuesta emergente restaurada no va seguida de un `/continue` automático, porque la respuesta ya es la continuación.

## Tiempos de inactividad y estados

Deepsand pausa una zona de pruebas después de cinco minutos de tranquilidad. Leer o completar una ventana emergente cuenta como actividad; una ventana emergente sin respuesta se trata como inactiva una vez que ha estado abierta durante el mismo período y su solicitud se almacena en caché para la siguiente ejecución.





- 
- 
- 

## 







- 
- 



## 



- 
- 





## 



Deepsand mantiene las herramientas que crea en un caché para que la siguiente creación de imagen pueda copiarlas en lugar de compilarlas o descargarlas nuevamente. Es seguro dejar el caché en paz:

- Una entrada se reconstruye después de dos semanas.
- La aplicación pregunta a npm y crates.io qué ofrecen para las versiones en caché poco después del inicio y cada seis horas. **Compruébalo ahora** ejecuta la misma comprobación inmediatamente.
- Una entrada de caché que sea incorrecta para la compilación se descarta y no se confía en ella. El DeepCode CLI está anclado a la versión probada de la versión y es parte de la revisión del tiempo de ejecución, por lo que al cambiar el pin se reconstruye esa capa en la siguiente ejecución.

## 

Docker Desktop registra cada carpeta utilizada como montaje de enlace y no elimina las entradas cuando una carpeta desaparece. Una larga lista de entradas obsoletas puede hacer que su capa de intercambio de archivos Windows sea más lenta y tenga más probabilidades de bloquearse.



Esta es una acción de mantenimiento, no algo que haga Deepsand durante el uso normal. La poda detiene todos los contenedores de la máquina mientras se reinicia Docker Desktop.

## 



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
