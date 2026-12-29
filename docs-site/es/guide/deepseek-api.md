---
title: Obtenga una clave DeepSeek API
description: >-
  Regístrese en la plataforma DeepSeek API, añadir crédito, crear una clave, y guárdelo de forma
  segura en Deepsand.
---

# Obtenga una clave DeepSeek API

Deepsand necesita un proveedor de modelo para alimentar el asistente. La configuración predeterminada utiliza DeepSeek. Esta página le explica cómo crear una cuenta, agregando crédito, haciendo una clave API, y guardarlo en Deepsand.

Si ya tienes una clave API de otro proveedor, salte a [Usa una clave que ya tienes](#use-a-key-you-already-have).

## Antes de comenzar

Necesitarás:

- Una dirección de correo electrónico o una cuenta de inicio de sesión compatible.
- Un método de pago para crédito API.
- Unos minutos para crear la clave y pegarla en Deepsand.

DeepSeek API se factura por separado del sitio web de chat y la aplicación móvil de DeepSeek. Agregar crédito en la plataforma API es lo que le permite al asistente realizar solicitudes.

## 1. Crea una cuenta DeepSeek

1. Abra el [Plataforma DeepSeek API](https://platform.deepseek.com/).
2. Seleccione **Inscribirse** o **Acceso**.
3. Cree una cuenta con su dirección de correo electrónico o utilice una de las opciones de inicio de sesión admitidas.
4. Verifica tu dirección de correo electrónico o número de teléfono si la plataforma te lo pide.

## 2. Agregar crédito

1. Inicie sesión en la plataforma API.
2. Abre la sección de facturación o recarga en el panel.
3. Agregue la cantidad de crédito que desea utilizar.
4. Completa el pago.

El uso de API se deduce de este saldo. La plataforma muestra el saldo actual, el uso y los precios. Comience con una pequeña cantidad mientras prueba Deepsand; puedes agregar más más tarde.

## 3. Cree una clave API

1. Abra la sección **API claves** de la plataforma.
2. Seleccione **Crear nueva clave API** o el botón equivalente.
3. Asigne a la clave un nombre que reconozca, como **Deepsand**.
4. Cree la clave y cópiela inmediatamente.

La clave normalmente se muestra sólo una vez. Trátelo como una contraseña: cualquiera que la tenga puede gastar el crédito en su cuenta.

## 4. Guarde la clave en Deepsand

1. Abra Deepsand.
2. Abra **Configuración → Credenciales**.
3. Busque el campo **API clave** en las credenciales predeterminadas.
4. Pega la clave.
5. Seleccione **Guardar clave**.

Deepsand almacena la clave en el almacén de claves de su sistema operativo, no en su archivo de configuración. La ventana solo muestra los últimos cuatro caracteres después de guardar, por lo que puede confirmar que una clave está presente sin volver a exponerla.

La clave para toda la aplicación se utiliza cuando ni la configuración del host DeepCode ni un proyecto proporcionan su propia clave. Una clave a nivel de proyecto todavía tiene prioridad.

## Usa una clave que ya tienes

Si ya tiene una clave API, no necesita crear una cuenta DeepSeek.

- Para usarlo en cada proyecto, abre **Configuración → Credenciales**, ingrese la clave en el campo **API clave**, y guárdalo.
- Para utilizar un punto final o modelo diferente, configure también la URL base y el modelo en **Configuración → Credenciales** o en las propias credenciales del proyecto.
- Para conservar una clave solo para un proyecto, abra la configuración de ese proyecto e ingrésela allí.

El proveedor debe exponer un API al que DeepCode CLI pueda llamar. Si está utilizando un proveedor que no es de DeepSeek, ingrese su URL base y el nombre del modelo en lugar de los valores predeterminados de DeepSeek.

## Precios pico y valle

Las tarifas oficiales de las facturas API de DeepSeek alcanzan su punto máximo ("aumento") durante dos períodos de días laborables: **01:00–04:00 UTC** y **06:00–10:00 UTC**, De lunes a viernes. Todos los demás horarios, además de los fines de semana y días festivos chinos, son fuera de las horas pico.

Cuando un proyecto se resuelve en el propio punto final de DeepSeek, Deepsand muestra una insignia **Precios de aumento de DeepSeek** o **DeepSeek fuera de las horas pico** en el encabezado. Pase el cursor sobre él para ver las horas pico de cada día en su zona horaria local o haga clic para fijar el gráfico. El gráfico utiliza horarios AM/PM de 12 horas con un marcador móvil para la hora actual. Los proyectos que utilizan la URL base de otro proveedor no obtienen la insignia. No se realiza un seguimiento del calendario de días festivos chinos, por lo que el indicador sigue las ventanas de los días laborables en lugar de las excepciones de días festivos. Consulte [Funciones de escritorio](./desktop#deepseek-pricing-indicator) para conocer el comportamiento de visualización completo.

## Si algo no funciona

- **La clave es rechazada:** crea una nueva clave en la plataforma y reemplaza la almacenada.
- **El saldo está vacío:** agrega crédito a la cuenta API. Una suscripción al chat no financia automáticamente el uso de API.
- **El asistente no puede comunicarse con el proveedor:** verifique el modo de red del proyecto y la lista de permitidos. El punto final del modelo debe ser accesible.
- **Quieres eliminar la clave:** abre **Configuración → Credenciales** y selecciona **Quitar clave**.

## Páginas relacionadas

- [Empezando](./getting-started)
- [¿Qué es Deepsand?](./what-is-deepsand)
- [Cómo funciona la caja de arena](./security)
