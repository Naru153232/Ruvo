# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · **हिन्दी** · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo एक फ़्रेमवर्क है जो TypeScript, TSX और CSS में लिखी गई एक जैसी स्क्रीनों को iOS, Android, macOS, Windows, Linux और वेब पर चलाता है। 0.1 सीरीज़ एक शुरुआती रिलीज़ है।

- CSS से स्टाइल करें, जिसमें Flexbox, Grid, एनिमेशन और `@media` शामिल हैं।
- रेंडर क्रम, लेआउट, ड्रॉ कमांड और हिट टेस्टिंग की गणना Rust इंजन करता है, जो हर OS में साझा है।
- ऐप चलाने के लिए किसी npm रनटाइम डिपेंडेंसी की ज़रूरत नहीं होती।

## ऐप बनाएँ

- Node.js 22.18 या बाद का संस्करण (npm के साथ)
- [rustup](https://rustup.rs)। `ruvo dev` और `ruvo build` आपके कंप्यूटर के लिए Rust सोर्स कंपाइल करते हैं।
- iOS और macOS ऐप्स के लिए Xcode वाला Mac चाहिए। Linux और Windows ऐप्स के लिए संबंधित OS चाहिए।

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

`src/App.tsx` में बदलाव करके फ़ाइल सहेजें और नतीजा देखें। CLI के अपने आप अपडेट होने की सुविधा बंद करने के लिए `RUVO_NO_UPDATE=1` सेट करें।

## सोर्स से इंस्टॉल करें

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` गायब टूल ढूँढता है और अनुमति माँगने के बाद उन्हें इंस्टॉल करता है। देखें [टूल सेटअप](../../docs/use/tool-install.md)।

## काउंटर · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## दूसरे डिवाइस पर चलाएँ

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[टूल सेटअप](../../docs/getting-started/README.md) · [प्लेटफ़ॉर्म सपोर्ट](../../docs/platform-support.md)

## जाँचें और बिल्ड करें

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` ऐसा आउटपुट `dist/<target>` में लिखता है जो dev सर्वर पर निर्भर नहीं होता। स्टोर की फ़ाइलों के लिए देखें [स्टोर रिलीज़](../../docs/use/release.md)।

## उदाहरण

| विशेषताएँ | CLI |
| --- | --- |
| [ऐनिमेशन](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [जेस्चर](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [नेविगेशन](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [थीम](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [कॉपी और हैप्टिक्स](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [कैमरा](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [लोकेशन](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [नोटिफ़िकेशन](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## दस्तावेज़

[Ruvo](https://ruvodev.com) · [चीट शीट](../../docs/ai-guide.md) · [API रेफ़रेंस](../../docs/api/README.md) · [CSS सपोर्ट](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [प्रदर्शन](../../docs/performance.md) · [रिलीज़ नोट्स](../../docs/changelog.md)
