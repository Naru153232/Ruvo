# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · **Deutsch** · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo ist ein Framework, das dieselben in TypeScript, TSX und CSS geschriebenen Bildschirme auf iOS, Android, macOS, Windows, Linux und im Web ausführt. Die 0.1-Reihe ist eine frühe Version.

- Gestalte mit CSS, einschließlich Flexbox, Grid, Animationen und `@media`.
- Renderreihenfolge, Layout, Zeichenbefehle und Treffertests berechnet eine Rust-Engine, die alle Betriebssysteme gemeinsam nutzen.
- Das Ausführen einer App erfordert keine npm-Laufzeitabhängigkeiten.

## Eine App erstellen

- Node.js 22.18 oder neuer (mit npm)
- [rustup](https://rustup.rs). `ruvo dev` und `ruvo build` kompilieren Rust-Quellen für deinen Computer.
- Für iOS- und macOS-Apps brauchst du einen Mac mit Xcode. Für Linux- und Windows-Apps das jeweilige Betriebssystem.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

Bearbeite und speichere `src/App.tsx`, um die Änderungen zu sehen. Mit `RUVO_NO_UPDATE=1` deaktivierst du automatische CLI-Updates.

## Aus dem Quellcode installieren

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` findet fehlende Werkzeuge und installiert sie, nachdem es um Erlaubnis gefragt hat. Siehe [Werkzeuge einrichten](../../docs/use/tool-install.md).

## Zähler · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## Auf anderen Geräten ausführen

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[Werkzeuge einrichten](../../docs/getting-started/README.md) · [Plattformunterstützung](../../docs/platform-support.md)

## Prüfen und bauen

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` schreibt eine Ausgabe, die nicht vom Dev-Server abhängt, nach `dist/<target>`. Zu den Store-Dateien siehe [Store-Veröffentlichung](../../docs/use/release.md).

## Beispiele

| Funktionen | CLI |
| --- | --- |
| [Animation](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [Gesten](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [Navigation](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [Themes](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [Kopieren und Haptik](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [Kamera](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [Standort](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [Benachrichtigungen](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## Doku

[Ruvo](https://ruvodev.com) · [Spickzettel](../../docs/ai-guide.md) · [API-Referenz](../../docs/api/README.md) · [CSS-Unterstützung](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [Leistung](../../docs/performance.md) · [Versionshinweise](../../docs/changelog.md)
