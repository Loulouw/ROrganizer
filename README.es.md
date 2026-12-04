<div align="center">

<img src="resources/icons/icon.png" alt="ROrganizer" width="128" height="128">

# ROrganizer

**Gestiona tus cuentas Dofus Unity y Retro desde el teclado. Open-source. Sin telemetría.**

*¿Juegas con hasta 8 cuentas en paralelo? Cambia entre ellas **con una sola pulsación de tecla o ratón**. Sin interactuar con Dofus, sin conexión por defecto, sin complicaciones.*

Sitio web: [rorganizer.loulouw-labs.fr](https://rorganizer.loulouw-labs.fr/es/)

[![Site](https://img.shields.io/badge/site-rorganizer.loulouw--labs.fr-97c459?labelColor=1c1c1a)](https://rorganizer.loulouw-labs.fr/es/)
[![Version](https://img.shields.io/github/v/release/Loulouw/ROrganizer?display_name=tag&label=version&color=97c459)](https://github.com/Loulouw/ROrganizer/releases)
[![Descargas](https://img.shields.io/github/downloads/Loulouw/ROrganizer/total?label=descargas&color=97c459)](https://github.com/Loulouw/ROrganizer/releases)
[![License](https://img.shields.io/badge/licencia-MIT%20OR%20Apache--2.0-blue)](#licencia)
[![Platform](https://img.shields.io/badge/plataforma-Windows%2010%2B%20%C2%B7%20macOS%2011%2B-0078D6)](https://github.com/Loulouw/ROrganizer/releases)
[![Rust](https://img.shields.io/badge/rust-stable-orange?logo=rust)](https://www.rust-lang.org/)
[![Sin conexión por defecto](https://img.shields.io/badge/sin%20conexi%C3%B3n-por%20defecto-2ea44f)](#-respeto-a-tu-privacidad)

<a href="README.md"><img src="resources/flags/fr.svg" height="16" alt="FR"> Français</a> &nbsp;·&nbsp; <a href="README.en.md"><img src="resources/flags/en.svg" height="16" alt="EN"> English</a> &nbsp;·&nbsp; <img src="resources/flags/es.svg" height="16" alt="ES"> **Español**

</div>

---

> ⚠️ **Cuidado con las falsificaciones.** ROrganizer se descarga
> **únicamente** desde la
> [página de Releases de este repositorio GitHub](https://github.com/Loulouw/ROrganizer/releases),
> como **un solo archivo por sistema**: un `.exe` para Windows, un
> `.dmg` para macOS. Nunca dentro de un archivo comprimido, nunca como
> script, nunca desde un alojamiento de archivos o un enlace
> compartido en otro sitio. Cualquier archivo que lleve mi nombre y no
> corresponda a esta descripción no proviene de mí — consulta
> [SECURITY.md](SECURITY.md) para verificar tu descarga.

## Vista previa

<div align="center">
  <img src="resources/screenshots/main-dark-es.png" alt="ROrganizer con 4 cuentas Dofus detectadas" width="340">
</div>

## ¿Por qué ROrganizer?

Inspirado en **nAiO Organizer** — una herramienta que la comunidad
Dofus conoce bien — pero **totalmente open-source**. Para una
herramienta que escucha tus atajos de teclado y observa tus
ventanas Dofus, eso lo cambia todo.

- 🔍 **Código fuente público**. Cualquiera puede leerlo y verificar
  que no hay keylogger, ni telemetría, ni conexión de red oculta.
- 🔒 **Binario verificable**. Cada release la compila GitHub desde el
  código público, nunca en una máquina personal, con una atestación de
  procedencia que puedes comprobar con un solo comando. Nadie más puede
  generar una. Consulta [SECURITY.md](SECURITY.md).
- 🛠️ **Continuidad**. Si el proyecto se detiene, cualquiera puede
  retomarlo — tu herramienta no muere con un solo mantenedor.

## ✅ Respeto a tu privacidad

> **Sin conexión por defecto · Sin recolección de datos · No toca el juego**

- La app **nunca se conecta a ningún servidor**, salvo si aceptas la
  búsqueda de actualizaciones: una sola petición a GitHub al iniciar,
  no se envía nada sobre ti, no se descarga nada. Se cambia en
  Ajustes → Acerca de.
- La app **no toca Dofus** : no lo lee, no lo modifica, no le envía
  ningún comando de juego. Solo escucha tus atajos, trae la ventana
  correcta al frente y, si lo pides, la cierra.
- **No se registra ninguna pulsación de tecla**. Los atajos se
  identifican al vuelo y se olvidan al instante.
- El único archivo que la app escribe es **su propia configuración**
  (tus atajos, tu idioma, tu tema) en la carpeta AppData de Windows, o
  en `~/Library/Application Support` en Mac.

## ⚡ Rendimiento

<div align="center">
  <img src="resources/screenshots/perf-es.svg" alt="Métricas de rendimiento" width="720">
</div>

## Funcionalidades

- 🔍 **Detección automática** de tus cuentas al iniciarse, tanto si juegas
  en **Dofus**, **Dofus Retro** o **Dofus Experimental**
- 🎯 **Un atajo por cuenta** : tecla del teclado o botón del ratón
- 🔄 **Ciclo entre tus cuentas** con un atajo siguiente / anterior
- ✋ **Arrastrar y soltar** para ordenar tus cuentas a tu gusto
- 🌓 **Tema claro u oscuro**, en FR / EN / ES
- 📍 **Discreto, donde quieras**: se minimiza a la bandeja del sistema o a
  la barra de tareas (en Mac: la barra de menús o el Dock), activable con
  un clic
- 🗂️ **Barra de tareas ordenada** (Windows): un clic ordena las ventanas
  de Dofus según el orden de tus cuentas
- 👥 **Overlay de personajes** (Windows y Mac): una pequeña barra encima
  del juego con la cabeza de cada personaje, el actual resaltado. Un clic
  en una cabeza y cambias; horizontal o vertical, cabeza de clase o
  iniciales, visible con Dofus o siempre, del tamaño y en el lugar que
  quieras
- ✖️ **Cerrar un cliente**: clic derecho en su cabeza en el overlay o,
  si lo activas en los ajustes, su atajo con Ctrl (u otra tecla).
  ¿Cliente congelado? Repite antes de 5 s para forzar el cierre
- ⚙️ **A tu manera**: atajos solo en Dofus, ventana siempre visible o no,
  posición recordada de un inicio a otro

## Empieza en 3 pasos

<div align="center">

| 1️⃣ &nbsp; **Descarga** | 2️⃣ &nbsp; **Lanza** | 3️⃣ &nbsp; **Configura** |
|:--|:--|:--|
| Descarga el `.exe` (Windows) o el `.dmg` (Mac) desde [Releases](https://github.com/Loulouw/ROrganizer/releases). Sin instalador, sin dependencias. | Windows: doble clic en el `.exe`. Mac: abre el `.dmg` y arrastra ROrganizer a Aplicaciones. ROrganizer detecta automáticamente tus cuentas Dofus ya abiertas. | Haz clic en **«definir»** junto a una cuenta y pulsa la tecla o el botón del ratón que quieras asignarle. |

[![Descargar ROrganizer](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F_Descargar_ROrganizer-97c459?style=for-the-badge&labelColor=1c1c1a)](https://github.com/Loulouw/ROrganizer/releases/latest)

</div>

Compatible con Windows 10 y 11, y con macOS 11 o posterior (Mac con
Apple Silicon o Intel).

**En Mac, dos permisos en el primer arranque:**

1. macOS bloquea la app, que no está firmada por Apple (eso requiere
   una suscripción de pago). Abre **Ajustes del Sistema → Privacidad y
   seguridad**, baja hasta el mensaje sobre ROrganizer y haz clic en
   **«Abrir igualmente»**. Hay que repetirlo con cada nueva versión
   descargada.
2. ROrganizer muestra un aviso que pide el permiso de
   **Accesibilidad** (en macOS 27.2, la lista se llama **Control de
   dispositivos y acceso a datos**): sin él, no ve las ventanas de Dofus
   ni capta tus atajos. Haz clic en **«Abrir ajustes»** y activa
   ROrganizer en la lista que abre macOS. El permiso se conserva de una
   versión a otra.

> 💡 **¿Prefieres compilar desde el código fuente?**
> Con el toolchain Rust `stable-x86_64-pc-windows-msvc` (vía [rustup](https://rustup.rs)):
> ```powershell
> cargo build --release
> .\target\release\rorganizer.exe
> ```
> En Mac, con el toolchain `stable` y Xcode: `cargo build --release`,
> luego `./target/release/rorganizer` desde un terminal autorizado en
> **Accesibilidad** (**Control de dispositivos y acceso a datos** en
> macOS 27.2).

## FAQ

**¿Tengo que configurar cada cuenta una por una?**
No. ROrganizer **detecta automáticamente** todas tus cuentas Dofus
en cuanto se inician, tanto en el cliente clásico como en **Dofus
Retro** y **Dofus Experimental**. Solo tienes que asignar un atajo a
cada una haciendo clic en «definir» — y queda guardado. Las cuentas
de Retro se muestran sin icono de clase: su ventana no lo indica.

**¿Cuánto consume mientras juego?**
Muy poco: **~75 MB de RAM en Windows, ~30 MB en Mac, y 0 % de CPU en
reposo**. La app se queda silenciosa en segundo plano hasta que pulsas
un atajo.

**¿Puedo ser baneado por usarla?**
ROrganizer **no interactúa con Dofus**. No lo lee, no lo modifica, no
le envía ningún comando de juego. Solo trae una ventana al frente —
exactamente lo mismo que hace `Alt+Tab` en Windows o `Cmd+Tab` en Mac
— y la cierra cuando lo pides, como `Alt+F4` o `Cmd+Q`, forzando el
cierre si el cliente está congelado. Dicho esto, el uso de
herramientas de terceros es bajo tu propia responsabilidad respecto a
las condiciones de uso de Ankama.

**¿Funcionan los atajos cuando estoy en el juego?**
Sí. Los atajos se escuchan **a nivel global del sistema**, así que
funcionan independientemente de la ventana en primer plano (Dofus,
navegador, otra app…). Si prefieres que solo funcionen en Dofus, marca
la opción en los ajustes (el engranaje). En Windows, una salvedad: si
Dofus se ejecuta como **administrador**, lanza ROrganizer también como
administrador.

**Windows muestra una advertencia azul al primer arranque, ¿es normal?**
Sí. ROrganizer no está firmado con un **certificado de firma de
código** (que cuesta unos 300 €/año y no es justificable para un
proyecto open-source gratuito). Windows SmartScreen muestra entonces
una alerta por precaución sobre cualquier ejecutable poco conocido.
Haz clic en **«Más información»** y luego en **«Ejecutar de todos
modos»**. Para verificar que tienes el binario correcto, el
procedimiento está detallado en [SECURITY.md](SECURITY.md):
comparación del **SHA256** que GitHub muestra en la página de la
release, y **atestación de procedencia** verificable con un solo
comando a partir de la 1.3.0.

**En Mac, macOS se niega a abrir la app, ¿es normal?**
Sí. ROrganizer no está firmado por Apple, lo que requiere una
suscripción de desarrollador de pago. En el primer arranque de cada
versión descargada, abre **Ajustes del Sistema → Privacidad y
seguridad**, baja hasta el mensaje sobre ROrganizer y haz clic en
**«Abrir igualmente»**. Después, ROrganizer pide el permiso de
**Accesibilidad** (en macOS 27.2: **Control de dispositivos y acceso a
datos**): es lo que le permite ver las ventanas de Dofus, escuchar tus
atajos y traer la ventana correcta al frente. Lo concedes una vez y
sigue siendo válido para las versiones siguientes.

**Mi antivirus detecta un «troyano», ¿la app es peligrosa?**
No, es un **falso positivo**. Para activar tus atajos incluso cuando
Dofus está en primer plano, ROrganizer necesita escuchar el teclado y
el ratón a nivel global de Windows y luego traer una ventana al
frente. Un antivirus que juzga un programa por su forma, sin leer su
código, no puede distinguir ese mecanismo del de un programa espía. El
nombre que muestra (a menudo `Wacatac`) es una etiqueta genérica
asignada automáticamente, no la identificación de un virus conocido.

Lo que puedes comprobar tú mismo: el código fuente es público, **no se
registra ninguna pulsación de teclado** y la app **no se conecta a
ningún servidor** (salvo GitHub, si aceptaste la búsqueda de
actualizaciones) — verificable en el Monitor de recursos de Windows.
Cada falso positivo se notifica a Microsoft al publicar una versión,
pero la corrección tarda unos días en propagarse. Mientras tanto,
puedes añadir el `.exe` como exclusión en tu antivirus, después de
comprobar su SHA256.

**¿Cómo desinstalo la aplicación?**
En Windows, simplemente borra el `.exe`. Tus preferencias se guardan
en `%APPDATA%\rorganizer\` — puedes borrar esa carpeta para una
limpieza completa. **Sin cambios en el registro de Windows, sin
servicio instalado.** En Mac, mueve ROrganizer a la papelera desde
Aplicaciones y luego borra `~/Library/Application Support/rorganizer/`
si quieres eliminar tus preferencias.

## Aviso legal

Herramienta de terceros, sin afiliación con Ankama Games ni con el
juego Dofus. Úsala bajo tu propia responsabilidad y consulta las
condiciones de uso de Dofus antes de hacerlo.

Algunas ilustraciones mostradas en la aplicación son propiedad de
Ankama Studio. **Dofus** y las ilustraciones asociadas son marcas de
Ankama — todos los derechos reservados. Se usan aquí únicamente con
fines ilustrativos y no comerciales.

## Licencia

Distribuido bajo licencia dual, a tu elección :

- [MIT](LICENSE-MIT)
- [Apache 2.0](LICENSE-APACHE)

Cualquier contribución queda cubierta implícitamente por esta licencia
dual, salvo indicación contraria.
