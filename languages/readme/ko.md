# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · **한국어** · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo는 TypeScript, TSX, CSS로 작성한 같은 화면을 iOS, Android, macOS, Windows, Linux, 웹에서 실행하는 프레임워크입니다. 0.1 시리즈는 초기 릴리스입니다.

- Flexbox, Grid, 애니메이션, `@media`를 포함한 CSS로 스타일을 지정합니다.
- 렌더 순서, 레이아웃, 그리기 명령, 히트 테스트는 모든 OS가 공유하는 Rust 엔진이 계산합니다.
- 앱을 실행하는 데 npm 런타임 의존성이 필요 없습니다.

## 앱 만들기

- Node.js 22.18 이상(npm 포함)
- [rustup](https://rustup.rs). `ruvo dev`와 `ruvo build`는 컴퓨터에서 Rust 소스를 컴파일합니다.
- iOS와 macOS 앱에는 Xcode가 설치된 Mac이 필요합니다. Linux와 Windows 앱에는 각각 해당 OS가 필요합니다.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

변경 사항을 보려면 `src/App.tsx`를 수정하고 저장하세요. CLI 자동 업데이트를 끄려면 `RUVO_NO_UPDATE=1`을 설정하세요.

## 소스에서 설치

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor`는 빠진 도구를 찾아 허락을 받은 뒤 설치합니다. [도구 설정](../../docs/use/tool-install.md)을 참고하세요.

## 카운터 · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## 다른 기기에서 실행

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[도구 설정](../../docs/getting-started/README.md) · [플랫폼 지원](../../docs/platform-support.md)

## 검사와 빌드

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build`는 개발 서버에 의존하지 않는 출력물을 `dist/<target>`에 만듭니다. 스토어용 파일은 [스토어 배포](../../docs/use/release.md)를 참고하세요.

## 예제

| 기능 | CLI |
| --- | --- |
| [애니메이션](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [제스처](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [내비게이션](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [테마](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [복사와 햅틱](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [카메라](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [위치](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [알림](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## 문서

[Ruvo](https://ruvodev.com) · [치트 시트](../../docs/ai-guide.md) · [API 레퍼런스](../../docs/api/README.md) · [CSS 지원](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [성능](../../docs/performance.md) · [릴리스 노트](../../docs/changelog.md)
