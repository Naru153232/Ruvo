# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · **繁體中文** · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo 是一個框架，可讓以 TypeScript、TSX 與 CSS 撰寫的同一套畫面，在 iOS、Android、macOS、Windows、Linux 與網頁上執行。0.1 系列為早期版本。

- 以 CSS 設定樣式，包括 Flexbox、Grid、動畫與 `@media`。
- 繪製順序、版面配置、繪圖指令與點擊判定，皆由各作業系統共用的 Rust 引擎計算。
- 執行應用程式不需要任何 npm 執行期相依套件。

## 建立應用程式

- Node.js 22.18 以上版本（含 npm）
- [rustup](https://rustup.rs)。`ruvo dev` 與 `ruvo build` 會在你的電腦上編譯 Rust 原始碼。
- iOS 與 macOS 應用程式需要安裝 Xcode 的 Mac。Linux 與 Windows 應用程式需要各自對應的作業系統。

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

儲存對 `src/App.tsx` 的修改即可預覽結果。設定 `RUVO_NO_UPDATE=1` 可關閉 CLI 自動更新。

## 從原始碼安裝

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` 會找出缺少的工具，並在徵得你同意後安裝。請參閱[工具設定](../../docs/use/tool-install.md)。

## 計數器 · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## 在其他裝置上執行

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[工具設定](../../docs/getting-started/README.md) · [平台支援](../../docs/platform-support.md)

## 檢查與建置

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` 會將不依賴開發伺服器的輸出寫入 `dist/<target>`。上架商店用的檔案請參閱[商店發行](../../docs/use/release.md)。

## 範例

| 功能特色 | CLI |
| --- | --- |
| [動畫](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [手勢](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [導覽](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [主題](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [複製與觸覺回饋](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [相機](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [位置](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [通知](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## 文件

[Ruvo](https://ruvodev.com) · [速查表](../../docs/ai-guide.md) · [API 參考](../../docs/api/README.md) · [CSS 支援](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [效能](../../docs/performance.md) · [版本資訊](../../docs/changelog.md)
