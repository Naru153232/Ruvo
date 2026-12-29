# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · **Türkçe** · [العربية](ar.md)

Ruvo, TypeScript, TSX ve CSS ile yazılan aynı ekranları iOS, Android, macOS, Windows, Linux ve web'de çalıştıran bir framework'tür. 0.1 serisi erken bir sürümdür.

- Flexbox, Grid, animasyonlar ve `@media` dahil CSS ile biçimlendirirsiniz.
- Çizim sırası, yerleşim, çizim komutları ve isabet testi, tüm işletim sistemlerinin paylaştığı bir Rust motoru tarafından hesaplanır.
- Bir uygulamayı çalıştırmak için npm çalışma zamanı bağımlılığı gerekmez.

## Uygulama oluşturun

- Node.js 22.18 veya üstü (npm ile)
- [rustup](https://rustup.rs). `ruvo dev` ve `ruvo build`, Rust kaynaklarını bilgisayarınız için derler.
- iOS ve macOS uygulamaları için Xcode yüklü bir Mac gerekir. Linux ve Windows uygulamaları için ilgili işletim sistemi gerekir.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

Değişiklikleri görmek için `src/App.tsx` dosyasını düzenleyip kaydedin. Otomatik CLI güncellemelerini kapatmak için `RUVO_NO_UPDATE=1` ayarını kullanın.

## Kaynaktan kurulum

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` eksik araçları bulur ve izin istedikten sonra kurar. Bkz. [Araç kurulumu](../../docs/use/tool-install.md).

## Sayaç · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## Diğer cihazlarda çalıştırın

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[Araç kurulumu](../../docs/getting-started/README.md) · [Platform desteği](../../docs/platform-support.md)

## Denetleyin ve derleyin

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build`, geliştirme sunucusuna bağlı olmayan çıktıyı `dist/<target>` içine yazar. Mağaza dosyaları için bkz. [Mağazada yayınlama](../../docs/use/release.md).

## Örnekler

| Özellikler | CLI |
| --- | --- |
| [Animasyon](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [Parmak hareketleri](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [Gezinme](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [Temalar](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [Kopyalama ve dokunsal geri bildirim](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [Kamera](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [Konum](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [Bildirimler](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## Belgeler

[Ruvo](https://ruvodev.com) · [Hızlı başvuru](../../docs/ai-guide.md) · [API başvurusu](../../docs/api/README.md) · [CSS desteği](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [Performans](../../docs/performance.md) · [Sürüm notları](../../docs/changelog.md)
