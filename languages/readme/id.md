# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · **Bahasa Indonesia** · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo adalah framework yang menjalankan layar yang sama, ditulis dengan TypeScript, TSX, dan CSS, di iOS, Android, macOS, Windows, Linux, dan web. Seri 0.1 adalah rilis awal.

- Beri gaya dengan CSS, termasuk Flexbox, Grid, animasi, dan `@media`.
- Urutan render, tata letak, perintah gambar, dan hit testing dihitung oleh engine Rust yang dipakai bersama oleh setiap OS.
- Menjalankan aplikasi tidak memerlukan dependensi runtime npm.

## Membuat aplikasi

- Node.js 22.18 atau lebih baru (beserta npm)
- [rustup](https://rustup.rs). `ruvo dev` dan `ruvo build` mengompilasi sumber Rust untuk komputer Anda.
- Aplikasi iOS dan macOS memerlukan Mac dengan Xcode. Aplikasi Linux dan Windows memerlukan OS masing-masing.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

Ubah dan simpan `src/App.tsx` untuk melihat hasilnya. Atur `RUVO_NO_UPDATE=1` untuk mematikan pembaruan otomatis CLI.

## Menginstal dari kode sumber

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` menemukan alat yang belum ada dan memasangnya setelah meminta izin. Lihat [Penyiapan alat](../../docs/use/tool-install.md).

## Penghitung · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## Menjalankan di perangkat lain

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[Penyiapan alat](../../docs/getting-started/README.md) · [Dukungan platform](../../docs/platform-support.md)

## Memeriksa dan membangun

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` menulis keluaran yang tidak bergantung pada server dev ke `dist/<target>`. Untuk file toko aplikasi, lihat [Rilis ke toko aplikasi](../../docs/use/release.md).

## Contoh

| Fitur | CLI |
| --- | --- |
| [Animasi](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [Gestur](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [Navigasi](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [Tema](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [Salin dan haptik](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [Kamera](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [Lokasi](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [Notifikasi](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## Dokumentasi

[Ruvo](https://ruvodev.com) · [Lembar contekan](../../docs/ai-guide.md) · [Referensi API](../../docs/api/README.md) · [Dukungan CSS](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [Kinerja](../../docs/performance.md) · [Catatan rilis](../../docs/changelog.md)
