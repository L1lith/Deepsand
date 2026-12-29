---
title: Cómo funciona la caja de arena
description: Lo que Deepsand aplica, lo que tú decides y lo que el sandbox no puede alcanzar.
---

# Cómo funciona la caja de arena

En términos sencillos: el asistente puede trabajar en el proyecto que usted elija y en las carpetas que usted apruebe, y en ningún otro lugar de su computadora.

La promesa de Deepsand es limitada y comprobable: la zona de pruebas puede llegar al directorio del proyecto y a los directorios que usted otorga explícitamente, y nada más.

## El límite

El contenedor no tiene otra vista del sistema de archivos del host que los montajes de enlace que Deepsand eligió. Otras rutas de host no existen dentro del espacio de nombres de montaje del contenedor, por lo que no hay ningún archivo de host al que escapar.

Todo lo demás que se describe aquí es defensa en profundidad por encima de ese límite.

## lo que se aplica

- Desde el host solo se montan el espacio de trabajo y las concesiones explícitas.
- El spool de respuesta y el directorio de estado están montados como de solo lectura.
- Los sockets de tiempo de ejecución de contenedor se rechazan por su nombre.
- El sistema de archivos raíz del contenedor es de sólo lectura, con sistemas de archivos temporales de tamaño para `/tmp` y `/run`.
- Los enlaces simbólicos se resuelven antes de comprobar una ruta, por lo que un enlace no puede ocultar un destino prohibido.
- Los privilegios se eliminan antes de que se ejecute DeepCode, y `no-new-privileges` evita que se recuperen.

## Modos de red

| Modo | Qué permite |
| --- | --- |
| Ninguno | Solo el punto final del modelo a través del proxy Deepsand. |
| Listado permitido | El punto final del modelo, el proxy y los hosts o direcciones en la lista de permitidos. |
| Internet | Acceso a Internet, con rangos locales y privados bloqueados dentro del contenedor. |
| Completo | Acceso a Internet sin el bloqueo de la red local. Úselo sólo cuando el sandbox realmente necesite su red local. |

Un nombre de host incluido en la lista permitida pasa por el proxy, que resuelve el nombre por sí mismo y rechaza un resultado en un espacio de direcciones privado. Las reglas del contenedor permiten directamente una dirección incluida en la lista de permitidos, porque un cliente de base de datos u otro programa que no sea HTTP no puede usar el proxy. Un puerto nombrado en una entrada también se publica en el loopback del host, nunca en todas las interfaces.

## Las vistas previas son datos, no código

Cuando el asistente muestra una vista previa HTML o una imagen, el contenido se valida en el host antes de que la ventana lo vea. El HTML está desinfectado, Se eliminan scripts y enlaces. y se representa en un iframe con un atributo `sandbox` vacío y su propia política `default-src 'none'`. JavaScript no se ejecuta y la vista previa no puede cargar recursos de red ni leer archivos host.

Una imagen debe resolverse dentro de `/workspace` o una concesión, ser un archivo PNG, JPEG, GIF o WebP reconocido y pasarse a la ventana como datos en lugar de una ruta de host. Un carrusel aplica la misma validación a cada diapositiva y tiene un límite de tamaño total.

Los botones, campos de texto, campos de imagen, campos de archivo y formularios de preguntas que responden a una vista previa son controles nativos del host fuera del iframe. El asistente no puede proporcionar una devolución de llamada ni una URL. Una respuesta de vista previa son datos para el modelo, nunca una concesión de permiso: no puede agregar un montaje, permitir un host ni exponer un secreto. Cerrar y bloquear son decisiones de interfaz; el bloqueo desactiva la capacidad de visualización del proyecto. **Terminar la ejecución del agente** es una acción del operador local, no una respuesta o una concesión: cierra la solicitud y envía la misma interrupción Esc que el terminal.

Los controles de revisión de tareas son propiedad del host de la misma manera. Para una revisión de la tarea de imagen, el asistente proporciona sólo una identificación de tarea; Deepsand lo valida, representa sus propios botones fijos **Marcar tarea completa** y **Marcar tarea como no completada** con etiquetas y colores fijos, y rechaza cualquier etiqueta, bandera, campos de resultados o acciones de botones adicionales del asistente. El clic actualiza la lista de tareas del proyecto en el host: completo marca la tarea realizada, y no completo lo mantiene abierto y rechaza la herramienta de finalización del sandbox para esa tarea hasta una aprobación posterior. La política de finalización de tareas (por tarea o predeterminada global) es una regla de flujo de trabajo del operador aplicada por el host, no es una capacidad de zona de pruebas; un clic de revisión de tareas nunca otorga una carpeta, un destino de red, una herramienta o un secreto.

Las cargas de campos de imágenes y archivos pasan por la misma ruta de archivos adjuntos que las descargas del terminal: un archivo ya está dentro de `/workspace` o una subvención está nombrada en su lugar, un archivo externo necesita confirmación antes de ser copiado, y solo los caminos de la zona de pruebas llegan al modelo. Mientras una vista previa mantiene la zona de pruebas en pausa, el anfitrión descongela el contenedor sólo para esa copia y lo pausa nuevamente; el turno del agente permanece bloqueado en la ventana emergente sin respuesta. Los bytes pegados o seleccionados tienen un límite de 25 MB y los archivos grandes siguen las mismas reglas de confirmación y almacenamiento persistente que se describen a continuación.

Una ventana emergente restaurada es el mismo archivo de solicitud y pasa por la misma ruta de validación y respuesta. El marcador `deferred` lo escribe el host en el directorio de estado, que el sandbox considera de solo lectura; un archivo de solicitud no puede reclamarlo. Reproducir una respuesta le dice al modelo reanudado que la recopile con `deepsand_check_request`; no concede nada por sí solo. La repetición se envía una vez que CLI está inactivo y la entrada escrita espera hasta que finaliza.

## Carpetas que adjuntas

Dejar caer una carpeta es una decisión explícita del operador, no algo que el modelo pueda activar por sí solo. El cuadro de diálogo ofrece una concesión de lectura, una concesión de lectura/escritura, una copia a la carpeta entrante temporal del entorno de pruebas o cancelar.

Una subvención pasa por la misma canonicalización, comprobaciones de rutas bloqueadas y política de montaje como cualquier otro directorio compartido, y puede reiniciar la zona de pruebas para que se pueda agregar la nueva montura. Una copia va a `/tmp/deepsand-incoming`, que está fuera de cada montaje y desaparece cuando se recrea el contenedor. Los enlaces simbólicos y los archivos especiales se omiten, la copia está limitada y el modelo recibe rutas de espacio aislado en lugar de rutas de host. La cancelación no adjunta nada y deja el mensaje o la ventana emergente como estaba.

Un único archivo descartado de más de 64 MiB se copia en `/home/deepcode/.deepcode/attachments` en el volumen de estado respaldado por disco del sandbox en lugar del `/tmp` respaldado por RAM. por lo que una carga muy grande no puede agotar la memoria del contenedor. Los archivos de 128 MiB o más también requieren una confirmación de tamaño antes de copiar cualquier byte. y un archivo que es grande y ajeno al proyecto se confirma una vez en el mismo cuadro de diálogo. Ninguno de los destinos está dentro del montaje del proyecto o de una concesión, y ninguno expone una ruta de host al modelo.

## Redacción secreta

Antes de que una solicitud de modelo salga del sandbox, Deepsand reemplaza los valores secretos del proyecto conocidos y la clave del modelo API en el cuerpo de la solicitud con `[SECRET REDACTED]`. También redacta esos valores de los archivos de texto que el host copia en el sandbox, entonces un `.env` caído, JSON o el registro no incluyen una credencial en la conversación por accidente. Los archivos que ya están en el proyecto nunca se reescriben.

Esto es una reducción de accidentes, no un límite de confidencialidad. Coincide con valores exactos y sus codificaciones JSON o URL comunes; puede omitir un valor que se dividió, transformado o codificado de otra manera, un valor de menos de ocho caracteres, archivos binarios o comprimidos, y el tráfico que el agente envía a través de un cliente diferente. No cambia el encabezado de Autorización que autentica la llamada del modelo.

## lo que tu decidas

Deepsand nunca otorga acceso automáticamente. Le llega una solicitud con la ruta, el host, la herramienta o el recurso que solicita y el entorno de pruebas permanece en pausa hasta que usted decida.

Una solicitud para algo que el entorno de pruebas ya tiene se rechaza con una explicación, porque una autorización automática sería un consentimiento que usted nunca dio. Cualquier cosa ambigua te llega.

## Contra qué no protege

- El proveedor del modelo puede ver el contenido que le envía.
- Los archivos que coloque en el espacio de trabajo son visibles en la zona de pruebas y pueden modificarse o eliminarse.
- Una herramienta o instrucción de modelo con formato incorrecto aún puede solicitar acceso. La decisión sigue siendo tuya.
- Docker está fuera del límite. Mantenga Docker Desktop y el sistema operativo del host actualizados.

## Leer más

El modelo de seguridad completo, incluidas las pruebas que afirman cada propiedad, se encuentra en [documentos/SEGURIDAD.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

La arquitectura se describe en [docs/ARQUITECTURA.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
