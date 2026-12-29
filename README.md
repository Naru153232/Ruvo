# Ruvo

**English** · [日本語](languages/readme/ja.md) · [简体中文](languages/readme/zh-Hans.md) · [繁體中文](languages/readme/zh-Hant.md) · [한국어](languages/readme/ko.md) · [Español](languages/readme/es.md) · [Français](languages/readme/fr.md) · [Deutsch](languages/readme/de.md) · [Português](languages/readme/pt.md) · [Русский](languages/readme/ru.md) · [Italiano](languages/readme/it.md) · [हिन्दी](languages/readme/hi.md) · [Bahasa Indonesia](languages/readme/id.md) · [Tiếng Việt](languages/readme/vi.md) · [ไทย](languages/readme/th.md) · [Türkçe](languages/readme/tr.md) · [العربية](languages/readme/ar.md)

Build native and web apps from the same TypeScript, TSX and CSS. Ruvo uses platform APIs for native windows and a shared Rust engine for layout, drawing order, rendering commands and hit testing. Apps have no runtime npm dependencies.

Ruvo 0.1 is in early development. Try it on macOS, the iOS Simulator, an Android emulator or the web. See [platform support](docs/platform-support.md) for Linux, Windows, device support and distribution limits.

## Create an app with npm

Install Node.js 22.18 or later, npm and [rustup](https://rustup.rs/), then run the following commands.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo dev web
```

Open `src/App.tsx` and edit “Hello Ruvo”. Save the file to see the change.

`ruvo init` adds the matching SDK to `package.json` as `ruvo` and installs dependencies. If installation fails, commands such as `dev`, `build` and `check` retry it. Once installed, you can work offline. The CLI bundles the matching Ruvo source and can download it again if needed. See [automatic updates and offline use](docs/cli.md#自動更新とオフライン).

## Install from a checkout

If you have access to this repository, you can build the CLI locally. Install Node.js 22.18 or later with npm. The installer asks before installing Rust if it is missing.

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

From the directory where you want to create an app, run these commands.

```sh
ruvo init my-app
cd my-app
ruvo dev web
```

Omit the name to initialize the current directory. Initialization stops if it finds an existing `src`, `tsconfig.json` or `package.json`. Run `ruvo doctor` to check for [missing tools](docs/use/tool-install.md).

Keep the checkout available. The CLI uses it to build the platform hosts. If you move it, set `RUVO_SOURCE` to the new root. To update, run `git pull` followed by `node scripts/install.ts`.

## Run the counter on macOS

From the repository root, make sure you have [rustup](https://rustup.rs/), Node.js, npm and Xcode Command Line Tools. The Rust version is pinned in [rust-toolchain.toml](rust-toolchain.toml). Development builds are tested with Node.js 24.

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

Try **＋**, **−** and **リセット** (reset). Change the blue in `examples/counter/src/App.css` and edit the heading in `App.tsx`. Saving redraws the screen and preserves compatible state. Close the window or press Ctrl+C to quit. The first build takes longer because subsequent runs reuse the cached host.

## Run the same app on multiple platforms

In your app directory, add the WebAssembly target and launch macOS and the web together.

```sh
rustup target add wasm32-unknown-unknown
ruvo dev macos web
```

The web host uses Canvas and WebAssembly. For mobile development, [set up the SDKs and virtual devices](docs/getting-started/README.md).

```sh
ruvo devices
ruvo dev ios
ruvo dev android
ruvo dev macos ios android web
```

You can select a virtual device by name. All selected platforms share one development server.

## Test and build

Run the counter tests from the repository root. Run the build commands from your app directory.

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
```

`ruvo test` runs the app with QuickJS and the Rust renderer. It finds buttons by their displayed labels.

```sh
ruvo build web
ruvo build macos --optimize size
```

Builds in `dist/<target>` run independently of the development server. Apple app bundles and Android APKs are intended for local testing. Review the [distribution limits](docs/platform-support.md) before shipping.

## Explore the examples

Run these commands from the repository root. The examples use Japanese labels.

| Example | Command | What to try |
| --- | --- | --- |
| [Motion](examples/motion/) | `ruvo dev macos --root examples/motion` | Press 再生. The blue bar stops on time and the orange bar overshoots and settles. With reduced motion enabled, both jump to the end. |
| [Touch](examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` | Touch with several fingers to connect stars. Lift a finger to reconnect the remaining stars. Drag with a mouse on macOS or the web. |
| [Navigation](docs/api/router.md) | `ruvo dev web --root examples/navigation` | Choose a book, add a note and go back. Where [file storage](docs/api/files.md) is supported, reopen the app and look under メモ. |
| [Preferences](docs/api/storage.md) | `ruvo dev macos --root examples/preferences` | Choose ダーク, wait for the save, then reopen. Select 初期設定に戻す to follow the system theme. |
| [Clipboard and haptics](docs/api/device.md) | `ruvo dev macos --root examples/device` | Press 数値を見る to [load](docs/compiler.md) RGB and HSL calculations. Pick a color and press 色コードをコピー. Supported mobile devices also give haptic feedback. |
| [Camera](examples/camera/src/App.tsx) | `ruvo dev android web --root examples/camera` | Capture or select a photo. The preview is at most 640 pixels on its longest side. The web and iOS Simulator use a picker. See the [camera guide](docs/api/camera.md) for testing without photos. |
| [Location](examples/location/src/App.tsx) | `ruvo dev web --root examples/location` | Press the button to request one position. The [location guide](docs/api/location.md) covers simulated denials and timeouts. |

To try [notifications](examples/notifications/src/App.tsx), build and open the macOS app.

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

The app reads notification settings on launch. Request permission and send a notification separately. The [notifications guide](docs/api/notifications.md) also shows how to test without sending one.

## Documentation

The [Ruvo website](https://ruvodev.com) offers multilingual guides. The following repository documents are in Japanese.

| Topic | Guides |
| --- | --- |
| Getting started | [Setup](docs/getting-started/README.md) · [Counter tutorial](docs/tutorials/counter.md) · [Examples](docs/examples/README.md) |
| Writing apps | [Quick reference](docs/ai-guide.md) · [SDK and events](docs/api/README.md) · [CSS support](docs/css-compatibility.md) · [Files](docs/api/files.md) · [Configuration](docs/api/configuration.md) |
| Developer tools | [CLI](docs/cli.md) · [Setup and caches](docs/setup-and-cache.md) · [Updates and recovery](docs/dev-update-flow.md) |
| Implementation | [Architecture](docs/architecture.md) · [Design decisions](docs/decisions/README.md) · [Dependencies](DEPENDENCIES.md) |
| Testing and performance | [Results](docs/verification.md) · [Contributing](docs/contributing.md) · [Release checklist](docs/release-check.md) · [Performance](docs/performance.md) · [Benchmarks](docs/benchmarks.md) · [Security](docs/security.md) |
| Project status | [Roadmap](docs/roadmap.md) · [Changelog](docs/changelog.md) · [Original specification](docs/initial-specification.md) |
