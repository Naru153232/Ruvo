# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · **ไทย** · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo เป็นเฟรมเวิร์กที่รันหน้าจอชุดเดียวกัน ซึ่งเขียนด้วย TypeScript, TSX และ CSS บน iOS, Android, macOS, Windows, Linux และเว็บ เวอร์ชันซีรีส์ 0.1 เป็นรุ่นเผยแพร่ช่วงแรก

- จัดสไตล์ด้วย CSS รวมถึง Flexbox, Grid, แอนิเมชัน และ `@media`
- ลำดับการเรนเดอร์ เลย์เอาต์ คำสั่งวาด และการตรวจจับตำแหน่งที่แตะ (hit testing) คำนวณโดยเอนจิน Rust ที่ทุก OS ใช้ร่วมกัน
- การรันแอปไม่ต้องใช้ npm runtime dependencies ใด ๆ

## สร้างแอป

- Node.js 22.18 ขึ้นไป (พร้อม npm)
- [rustup](https://rustup.rs) โดย `ruvo dev` และ `ruvo build` จะคอมไพล์ซอร์ส Rust สำหรับคอมพิวเตอร์ของคุณ
- แอป iOS และ macOS ต้องใช้ Mac ที่มี Xcode ส่วนแอป Linux และ Windows ต้องใช้ OS นั้น ๆ

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

แก้ไขและบันทึก `src/App.tsx` เพื่อดูผล ตั้งค่า `RUVO_NO_UPDATE=1` เพื่อปิดการอัปเดต CLI อัตโนมัติ

## ติดตั้งจากซอร์สโค้ด

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` จะค้นหาเครื่องมือที่ขาดและติดตั้งให้หลังจากขออนุญาตก่อน ดู [การตั้งค่าเครื่องมือ](../../docs/use/tool-install.md)

## ตัวนับ · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## รันบนอุปกรณ์อื่น

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[ตั้งค่าเครื่องมือ](../../docs/getting-started/README.md) · [การรองรับแพลตฟอร์ม](../../docs/platform-support.md)

## ตรวจสอบและบิลด์

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` จะเขียนผลลัพธ์ที่ไม่ต้องพึ่ง dev server ลงใน `dist/<target>` สำหรับไฟล์ที่ใช้ส่งขึ้นสโตร์ ดู [การเผยแพร่ขึ้นสโตร์](../../docs/use/release.md)

## ตัวอย่าง

| ฟีเจอร์ | CLI |
| --- | --- |
| [ภาพเคลื่อนไหว](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [ท่าทางสัมผัส](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [การนำทาง](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [ธีม](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [การคัดลอกและการสั่นตอบสนอง](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [กล้อง](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [ตำแหน่ง](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [การแจ้งเตือน](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## เอกสาร

[Ruvo](https://ruvodev.com) · [สรุปย่อ](../../docs/ai-guide.md) · [เอกสารอ้างอิง API](../../docs/api/README.md) · [การรองรับ CSS](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [ประสิทธิภาพ](../../docs/performance.md) · [บันทึกประจำรุ่น](../../docs/changelog.md)
