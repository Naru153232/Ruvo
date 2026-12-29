# Ruvo

[English](../../README.md) · [日本語](ja.md) · **简体中文** · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo 是一个框架，让用 TypeScript、TSX 和 CSS 编写的同一套界面在 iOS、Android、macOS、Windows、Linux 和 Web 上运行。0.1 系列是早期版本。

- 用 CSS 编写样式，包括 Flexbox、Grid、动画和 `@media`。
- 渲染顺序、布局、绘制命令和命中测试由各个操作系统共用的 Rust 引擎计算。
- 运行应用不需要任何 npm 运行时依赖。

## 创建应用

- Node.js 22.18 或更高版本（附带 npm）
- [rustup](https://rustup.rs)。`ruvo dev` 和 `ruvo build` 会为你的电脑编译 Rust 源代码。
- iOS 和 macOS 应用需要装有 Xcode 的 Mac。Linux 和 Windows 应用需要相应的操作系统。

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

保存对 `src/App.tsx` 的修改即可预览效果。设置 `RUVO_NO_UPDATE=1` 可关闭 CLI 自动更新。

## 从源码安装

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` 会查找缺少的工具，并在征得许可后安装。参见[工具配置](../../docs/use/tool-install.md)。

## 计数器 · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## 在其他设备上运行

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[工具配置](../../docs/getting-started/README.md) · [平台支持](../../docs/platform-support.md)

## 检查和构建

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` 会把不依赖开发服务器的产物写入 `dist/<target>`。面向应用商店的文件请参见[商店发布](../../docs/use/release.md)。

## 示例

| 功能 | CLI |
| --- | --- |
| [动画](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [手势](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [导航](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [主题](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [复制与触感反馈](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [相机](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [定位](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [通知](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## 文档

[Ruvo](https://ruvodev.com) · [速查表](../../docs/ai-guide.md) · [API 参考](../../docs/api/README.md) · [CSS 支持情况](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [性能](../../docs/performance.md) · [更新说明](../../docs/changelog.md)
