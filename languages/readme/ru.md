# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · **Русский** · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo — это фреймворк, запускающий одни и те же экраны, написанные на TypeScript, TSX и CSS, на iOS, Android, macOS, Windows, Linux и в вебе. Серия 0.1 — это ранняя версия.

- Оформляйте с помощью CSS, включая Flexbox, Grid, анимации и `@media`.
- Порядок рендера, макет, команды отрисовки и определение касаний вычисляются движком на Rust, общим для всех ОС.
- Для запуска приложения не нужны зависимости среды выполнения из npm.

## Создание приложения

- Node.js 22.18 или новее (с npm)
- [rustup](https://rustup.rs). `ruvo dev` и `ruvo build` компилируют исходники на Rust для вашего компьютера.
- Для приложений iOS и macOS нужен Mac с Xcode. Для приложений Linux и Windows нужна соответствующая ОС.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

Измените и сохраните `src/App.tsx`, чтобы увидеть результат. Чтобы отключить автоматическое обновление CLI, задайте `RUVO_NO_UPDATE=1`.

## Установка из исходного кода

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` находит недостающие инструменты и устанавливает их после запроса разрешения. См. [Настройка инструментов](../../docs/use/tool-install.md).

## Счётчик · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## Запуск на других устройствах

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[Настройка инструментов](../../docs/getting-started/README.md) · [Поддержка платформ](../../docs/platform-support.md)

## Проверка и сборка

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` записывает в `dist/<target>` результат, не зависящий от сервера разработки. О файлах для магазинов см. [Выпуск в магазины](../../docs/use/release.md).

## Примеры

| Возможности | CLI |
| --- | --- |
| [Анимация](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [Жесты](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [Навигация](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [Темы](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [Копирование и вибрация](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [Камера](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [Геолокация](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [Уведомления](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## Документация

[Ruvo](https://ruvodev.com) · [Шпаргалка](../../docs/ai-guide.md) · [Справочник API](../../docs/api/README.md) · [Поддержка CSS](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [Производительность](../../docs/performance.md) · [Примечания к выпуску](../../docs/changelog.md)
