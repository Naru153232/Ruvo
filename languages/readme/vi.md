# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · **Tiếng Việt** · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo là một framework chạy cùng các màn hình, viết bằng TypeScript, TSX và CSS, trên iOS, Android, macOS, Windows, Linux và web. Dòng 0.1 là bản phát hành sớm.

- Tạo kiểu bằng CSS, gồm Flexbox, Grid, hoạt ảnh và `@media`.
- Thứ tự render, bố cục, lệnh vẽ và kiểm tra va chạm được tính bằng một engine Rust dùng chung cho mọi hệ điều hành.
- Chạy ứng dụng không cần phụ thuộc runtime nào từ npm.

## Tạo ứng dụng

- Node.js 22.18 trở lên (kèm npm)
- [rustup](https://rustup.rs). `ruvo dev` và `ruvo build` biên dịch mã nguồn Rust cho máy tính của bạn.
- Ứng dụng iOS và macOS cần máy Mac có Xcode. Ứng dụng Linux và Windows cần hệ điều hành tương ứng.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

Chỉnh sửa và lưu `src/App.tsx` để xem thay đổi. Đặt `RUVO_NO_UPDATE=1` để tắt tính năng tự động cập nhật CLI.

## Cài đặt từ mã nguồn

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` tìm các công cụ còn thiếu và cài đặt chúng sau khi xin phép. Xem [Thiết lập công cụ](../../docs/use/tool-install.md).

## Bộ đếm · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## Chạy trên thiết bị khác

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[Thiết lập công cụ](../../docs/getting-started/README.md) · [Hỗ trợ nền tảng](../../docs/platform-support.md)

## Kiểm tra và build

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` ghi đầu ra không phụ thuộc vào máy chủ dev vào `dist/<target>`. Với tệp cho cửa hàng, xem [Phát hành lên cửa hàng](../../docs/use/release.md).

## Ví dụ

| Tính năng | CLI |
| --- | --- |
| [Hoạt ảnh](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [Cử chỉ](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [Điều hướng](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [Theme](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [Sao chép và phản hồi rung](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [Camera](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [Vị trí](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [Thông báo](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## Tài liệu

[Ruvo](https://ruvodev.com) · [Bảng tra cứu nhanh](../../docs/ai-guide.md) · [Tham khảo API](../../docs/api/README.md) · [Hỗ trợ CSS](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [Hiệu suất](../../docs/performance.md) · [Ghi chú phát hành](../../docs/changelog.md)
