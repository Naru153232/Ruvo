# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · **Español** · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo es un framework que ejecuta las mismas pantallas, escritas en TypeScript, TSX y CSS, en iOS, Android, macOS, Windows, Linux y la web. La serie 0.1 es una versión temprana.

- Estiliza con CSS, incluidos Flexbox, Grid, animaciones y `@media`.
- El orden de renderizado, el diseño, los comandos de dibujo y la detección de toques los calcula un motor Rust compartido por todos los sistemas.
- Ejecutar una app no requiere ninguna dependencia de npm en tiempo de ejecución.

## Crear una app

- Node.js 22.18 o posterior (con npm)
- [rustup](https://rustup.rs). `ruvo dev` y `ruvo build` compilan fuentes de Rust para tu ordenador.
- Las apps de iOS y macOS necesitan un Mac con Xcode. Las apps de Linux y Windows necesitan su sistema operativo respectivo.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

Edita y guarda `src/App.tsx` para ver los cambios. Define `RUVO_NO_UPDATE=1` para desactivar las actualizaciones automáticas de la CLI.

## Instalar desde el código fuente

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` detecta las herramientas que faltan y las instala tras pedir permiso. Consulta [Preparar herramientas](../../docs/use/tool-install.md).

## Contador · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## Ejecutar en otros dispositivos

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[Preparar herramientas](../../docs/getting-started/README.md) · [Plataformas compatibles](../../docs/platform-support.md)

## Comprobar y compilar

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` escribe en `dist/<target>` una salida que no depende del servidor de desarrollo. Para los archivos de las tiendas consulta [Publicar en tiendas](../../docs/use/release.md).

## Ejemplos

| Características | CLI |
| --- | --- |
| [Animación](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [Gestos](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [Navegación](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [Temas](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [Copiar y vibración](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [Cámara](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [Ubicación](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [Notificaciones](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## Docs

[Ruvo](https://ruvodev.com) · [Guía rápida](../../docs/ai-guide.md) · [Referencia de la API](../../docs/api/README.md) · [Compatibilidad CSS](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [Rendimiento](../../docs/performance.md) · [Notas de versión](../../docs/changelog.md)
