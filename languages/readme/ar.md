# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · **العربية**

Ruvo إطار عمل يشغّل الشاشات نفسها، المكتوبة بـ TypeScript وTSX وCSS، على iOS وAndroid وmacOS وWindows وLinux والويب. سلسلة 0.1 إصدار مبكر.

- نسّق باستخدام CSS، بما في ذلك Flexbox وGrid والرسوم المتحركة و`@media`.
- يحسب محرك مكتوب بلغة Rust ومشترك بين جميع أنظمة التشغيل ترتيب الرسم والتخطيط وأوامر الرسم وتحديد العنصر المنقور (hit testing).
- لا يحتاج تشغيل التطبيق إلى أي اعتماديات npm وقت التشغيل.

## إنشاء تطبيق

- Node.js 22.18 أو أحدث (مع npm)
- [rustup](https://rustup.rs). يقوم `ruvo dev` و`ruvo build` بتصريف مصادر Rust لحاسوبك.
- تطبيقات iOS وmacOS تحتاج إلى جهاز Mac مع Xcode. وتطبيقات Linux وWindows تحتاج إلى نظام التشغيل المقابل.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

عدّل ملف `src/App.tsx` واحفظه لرؤية التغييرات. لتعطيل التحديث التلقائي لأداة CLI اضبط `RUVO_NO_UPDATE=1`.

## التثبيت من المصدر

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

يعثر `ruvo doctor` على الأدوات الناقصة ويثبّتها بعد طلب الإذن. راجع [إعداد الأدوات](../../docs/use/tool-install.md).

## العدّاد · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## التشغيل على أجهزة أخرى

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[إعداد الأدوات](../../docs/getting-started/README.md) · [دعم المنصات](../../docs/platform-support.md)

## الفحص والبناء

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

يكتب `build` في `dist/<target>` مخرجات لا تعتمد على خادم التطوير. لملفات المتاجر راجع [النشر في المتاجر](../../docs/use/release.md).

## أمثلة

| الميزات | CLI |
| --- | --- |
| [الحركة](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [الإيماءات](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [التنقل](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [السمات](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [النسخ والاهتزاز](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [الكاميرا](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [الموقع](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [الإشعارات](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## الوثائق

[Ruvo](https://ruvodev.com) · [ورقة مرجعية](../../docs/ai-guide.md) · [مرجع API](../../docs/api/README.md) · [دعم CSS](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [أداء](../../docs/performance.md) · [ملاحظات الإصدار](../../docs/changelog.md)
