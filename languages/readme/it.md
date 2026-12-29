# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · **Italiano** · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo è un framework che esegue le stesse schermate, scritte in TypeScript, TSX e CSS, su iOS, Android, macOS, Windows, Linux e web. La serie 0.1 è una versione preliminare.

- Dai stile con il CSS, compresi Flexbox, Grid, animazioni e `@media`.
- Ordine di rendering, layout, comandi di disegno e hit testing sono calcolati da un motore Rust condiviso da tutti gli OS.
- L’esecuzione di un’app non richiede dipendenze npm a runtime.

## Creare un’app

- Node.js 22.18 o successivo (con npm)
- [rustup](https://rustup.rs). `ruvo dev` e `ruvo build` compilano i sorgenti Rust per il tuo computer.
- Le app iOS e macOS richiedono un Mac con Xcode. Le app Linux e Windows richiedono il rispettivo OS.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

Modifica e salva `src/App.tsx` per vedere i cambiamenti. Imposta `RUVO_NO_UPDATE=1` per disattivare gli aggiornamenti automatici della CLI.

## Installare dai sorgenti

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` trova gli strumenti mancanti e li installa dopo aver chiesto il permesso. Vedi [Configurazione degli strumenti](../../docs/use/tool-install.md).

## Contatore · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## Eseguire su altri dispositivi

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[Configurazione strumenti](../../docs/getting-started/README.md) · [Piattaforme supportate](../../docs/platform-support.md)

## Controllare e compilare

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` scrive in `dist/<target>` un output che non dipende dal server di sviluppo. Per i file destinati agli store vedi [Pubblicazione sugli store](../../docs/use/release.md).

## Esempi

| Funzionalità | CLI |
| --- | --- |
| [Animazione](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [Gesti](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [Navigazione](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [Temi](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [Copia e feedback aptico](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [Fotocamera](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [Posizione](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [Notifiche](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## Docs

[Ruvo](https://ruvodev.com) · [Prontuario](../../docs/ai-guide.md) · [Riferimento API](../../docs/api/README.md) · [Supporto CSS](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [Prestazioni](../../docs/performance.md) · [Note di rilascio](../../docs/changelog.md)
