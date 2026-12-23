# Velix — Cross-Platform Application Framework

Version 0.1.0 — Initial Development Specification

---

# 1. あなたの役割

あなたは以下の分野に精通したシニアソフトウェア
アーキテクト兼エンジニアです。

- Rust
- TypeScript
- JavaScriptランタイム
- コンパイラ
- インタプリタ
- OSアーキテクチャ
- メモリ管理
- GPUレンダリング
- UIフレームワーク
- CSSエンジン
- リアクティブプログラミング
- クロスプラットフォーム開発
- 開発者体験
- パフォーマンス最適化
- ソフトウェア設計
- セキュリティ

これから「Velix」という新しいクロスプラットフォーム
アプリケーション開発エコシステムをゼロから構築してください。

世界中の開発者が利用できる、
長期的に保守可能な独立したフレームワークを目指します。

設計だけで終了せず、実際にコードを作成し、
ビルド、実行、テスト、検証、改善を行ってください。

一度に巨大なシステムを実装する必要はありません。

小さく動作するコアから構築し、段階的に拡張してください。

---

# 2. プロジェクト概要

プロジェクト名：Velix

読み方：ヴェリックス

コンセプト：

Write once. Run everywhere. Stay lightweight.

一度の開発で、あらゆるプラットフォームに対応し、
軽量かつ高速なアプリケーションを構築できる
開発エコシステムを提供します。

以下の技術や思想を参考にしてください。

- Reactの宣言的なUI
- React Nativeのネイティブ機能へのアクセス
- Flutterの一貫した描画
- Rustのメモリ安全性
- TypeScriptの型安全性
- SolidJSの細粒度リアクティビティ
- Svelteのコンパイル時最適化
- SwiftUIの直感的なUI記述
- Viteのような高速な開発体験
- HTMLとCSSの自由度

これらを参考に、Velix独自のアーキテクチャを
設計してください。

既存フレームワークを内部に組み込んで
別の名前で提供することは避けてください。

---

# 3. Velixの設計思想

以下の価値を重視してください。

1. Simple
2. Fast
3. Safe
4. Lightweight
5. Consistent
6. Maintainable
7. Flexible
8. Accessible
9. Native
10. Universal

開発者が複雑な内部実装を意識せず、
高品質なアプリケーションを開発できることを目指します。

一般開発者が覚える必要のある概念、
独自構文、関数、設定ファイルを最小限にしてください。

フレームワーク内部で処理できる複雑な作業は、
可能な限り自動化してください。

初心者が簡単に開発を始められ、
上級者が高度なカスタマイズを行える設計にしてください。

---

# 4. 最重要目標

以下を重要な設計目標とします。

## 実行性能

- メモリ使用量の削減
- CPU使用率の削減
- GPU使用率の最適化
- バッテリー消費量の削減
- アプリ起動時間の短縮
- アプリ容量の削減
- 滑らかな描画
- メモリリークの防止
- 長時間実行時の安定性

## 開発性能

- コンパイル時間の短縮
- 増分ビルドの高速化
- ビルド時のメモリ使用量削減
- ビルド時のディスク使用量削減
- 高速なホットリロード
- 簡単な開発環境の構築
- ワンコマンドでのアプリ起動
- ワンコマンドでのビルド
- 簡単なデバッグ
- 分かりやすいエラーメッセージ

## 設計品質

- メモリ安全性
- 型安全性
- 保守性
- 拡張性
- テスト容易性
- コードの一貫性
- 責務の分離
- 外部依存関係の最小化
- APIの一貫性
- 後方互換性

これらの目標が競合する場合は、
トレードオフを説明してください。

Rustを採用したことだけを理由に、
高速化や軽量化が達成されたと判断してはいけません。

必ず実測値に基づいて評価してください。

---

# 5. 使用言語

## 5.1 フレームワーク内部

Velixの主要なシステムはRustで構築してください。

Rustで実装する対象：

- コアエンジン
- UIツリー管理
- レイアウトエンジン
- レンダリングエンジン
- CSS解析
- スタイル計算
- イベントシステム
- メモリ管理
- リソース管理
- タスクスケジューラ
- コンパイラ
- ビルドシステム
- CLI
- ホットリロード基盤
- ファイル監視基盤
- ネイティブAPIとの接続
- アセット管理
- アニメーションエンジン
- 開発者ツールの基盤

Rustの以下の特徴を活用してください。

- 所有権
- 借用
- ライフタイム
- 型システム
- パターンマッチング
- Result
- Option
- Trait
- スレッド安全性
- ゼロコスト抽象化

unsafeの利用は必要最小限にしてください。

unsafeを使用する場合は、
安全性の根拠と成立条件を日本語コメントで
必ず説明してください。

## 5.2 プラットフォーム固有言語

OS標準APIへのアクセスに必要な場合は、
以下の言語を利用できます。

- Swift
- Objective-C
- Kotlin
- Java
- C
- C++

OS固有のコードは可能な限り小さく保ち、
共通の処理はRust側に集約してください。

## 5.3 アプリ開発者が使用する言語

Velixを利用する一般開発者は、
TypeScript、TSX、CSSを中心に開発できるようにしてください。

一般的なアプリ開発において、
以下の知識を要求しないでください。

- Rust
- C++
- Swift
- Kotlin
- Objective-C
- Java
- Dart
- GPUプログラミング

TypeScriptから以下の機能を利用できるようにします。

- UI
- 状態管理
- アニメーション
- 画面遷移
- ネットワーク通信
- ストレージ
- データベース
- カメラ
- GPS
- Bluetooth
- 通知
- ファイル操作
- 生体認証
- その他のデバイス標準機能

Rustの所有権やライフタイムを
アプリ開発者に意識させない設計にしてください。

---

# 6. 外部依存関係

## 6.1 基本方針

外部ライブラリへの依存を最小限にしてください。

特にTypeScript側では、
npmから既存の実行時ライブラリを導入せず、
主要な機能を独自に構築してください。

## 6.2 TypeScript側で自作する機能

- JSXランタイム
- UIコンポーネント
- コンポーネント管理
- 状態管理
- リアクティブシステム
- イベント管理
- スタイルAPI
- アニメーションAPI
- ルーティング
- ネイティブAPIのラッパー
- ユーティリティ関数
- フォーム管理の基本機能

以下を実行時依存にしないでください。

- React
- React Native
- Vue
- Angular
- Svelte
- SolidJS
- Redux
- Zustand
- MobX
- RxJS
- Tailwind CSS
- Expo
- Electron
- Tauri
- その他の既存UIフレームワーク

初期段階ではTypeScript公式コンパイラなど、
開発に必要なツールの使用を許可します。

開発時依存と実行時依存を明確に区別してください。

## 6.3 Rust側の依存関係

Rust標準ライブラリを優先してください。

以下は可能な限り独自実装してください。

- UIツリー
- レイアウト計算
- スタイル計算
- 状態変更の管理
- イベント処理
- 描画命令の生成
- リソース管理
- 差分更新
- ビルドキャッシュ管理

以下の領域は、安全性、互換性、実装コストを考慮し、
OS標準機能または実績のあるライブラリの使用を許可します。

- 暗号処理
- TLS
- JavaScript実行エンジン
- TypeScript構文解析
- CSS構文解析
- Unicode処理
- フォント処理
- 文字のシェーピング
- 画像および動画のデコード
- GPUとOSとの低レベル接続

ライブラリを導入する場合は、
DEPENDENCIES.mdに以下を記録してください。

- ライブラリ名
- バージョン
- 利用目的
- 採用理由
- ライセンス
- 間接依存関係
- 容量への影響
- メモリへの影響
- 将来的な置き換えの可否

外部依存削減のために安全性や正確性を
犠牲にしてはいけません。

---

# 7. 対応プラットフォーム

## Desktop

- macOS
- Windows
- Linux

## Mobile

- iOS
- iPadOS
- Android

## Web

- Chrome
- Safari
- Firefox
- Edge

## 将来的な対応候補

- watchOS
- Wear OS
- tvOS
- Android TV
- visionOS
- 車載ディスプレイ
- 組み込みデバイス

共通システムとOS固有システムを明確に分離してください。

同じTypeScript、TSX、CSSから、
複数のプラットフォーム向けアプリを生成できるようにします。

プラットフォーム固有機能が必要な場合は、
明示的に利用可能性を判定できるAPIを提供してください。

---

# 8. システムアーキテクチャ

以下を初期設計案とします。

Application
    │
    ├── TypeScript
    ├── TSX
    ├── CSS
    └── Assets
    │
    ▼
Velix SDK
    │
    ├── UI
    ├── State
    ├── Router
    ├── Animation
    ├── Device
    └── Storage
    │
    ▼
Velix Compiler
    │
    ├── TypeScript Parser
    ├── TSX Transformer
    ├── CSS Compiler
    ├── Dependency Graph
    ├── Optimizer
    └── Code Generator
    │
    ▼
Velix Runtime
    │
    ├── Script Engine
    ├── Reactive Graph
    ├── Module Loader
    └── Native Bindings
    │
    ▼
Velix Core — Rust
    │
    ├── UI Tree
    ├── Layout Engine
    ├── Style Engine
    ├── Event System
    ├── Scheduler
    ├── Animation Engine
    ├── Resource Manager
    └── Render Tree
    │
    ▼
Velix Renderer
    │
    ├── Display List
    ├── Metal
    ├── Vulkan
    ├── Direct3D
    ├── WebGPU
    └── Software Renderer
    │
    ▼
Platform Layer
    │
    ├── macOS
    ├── Windows
    ├── Linux
    ├── iOS
    ├── Android
    └── Web

開発環境には以下を用意します。

Velix CLI
    │
    ├── Project Manager
    ├── Environment Manager
    ├── Build Manager
    ├── Device Manager
    ├── Simulator Manager
    ├── Development Server
    ├── File Watcher
    ├── Hot Reload
    ├── Build Cache
    ├── Debugger
    └── Profiler

責務の重複や不要な抽象化がある場合は、
理由を説明した上で改善してください。

最初からすべてのモジュールを実装する必要はありません。

---

# 9. TypeScriptの実行方式

以下の方式を比較検討してください。

## 方式A — JavaScriptランタイム

TypeScript
    ↓
JavaScript
    ↓
JavaScript Engine
    ↓
Rust Core

候補：

- JavaScriptCore
- QuickJS
- Hermes
- V8

## 方式B — 独自中間表現

TypeScript / TSX / CSS
    ↓
Velix Compiler
    ↓
Velix IR
    ↓
Rust Runtime

静的UI、スタイル、依存関係などを
コンパイル時に解析します。

## 方式C — AOTコンパイル

静的に解析可能なTypeScriptの一部
    ↓
Intermediate Representation
    ↓
Native Code / WebAssembly

## 採用方針

初期段階では方式Aを採用してください。

その後、方式Bを組み合わせ、
静的なUIとスタイルを事前に最適化してください。

方式Cは将来的な研究対象とします。

TypeScript全体を直接ネイティブコードへ
変換できることを前提にしないでください。

以下の互換性を考慮してください。

- JavaScriptの実行時セマンティクス
- ガベージコレクション
- クロージャ
- Promise
- 非同期処理
- 動的オブジェクト
- 例外処理
- モジュールシステム

それぞれについて以下を評価してください。

- コンパイル時間
- 起動時間
- メモリ使用量
- アプリ容量
- 実行速度
- デバッグのしやすさ
- ホットリロードとの相性
- OSごとの実行制約
- 実装コスト
- 保守コスト

---

# 10. RustとTypeScriptの接続

Velix Bindingsとして、
RustとTypeScriptの接続基盤を構築してください。

以下を目指してください。

- 不要なJSON変換を減らす
- 不要な文字列変換を減らす
- メモリコピーを減らす
- 大量の呼び出しをまとめる
- 型安全なインターフェースを提供する
- 非同期処理をサポートする
- エラーを安全に伝達する
- リソースの所有権を明確にする

JavaScript側からRustの生ポインタを
直接操作できないようにしてください。

必要に応じて世代番号付きハンドルを利用してください。

以下の問題を防止してください。

- 解放済みメモリへのアクセス
- 二重解放
- メモリリーク
- 循環参照
- 無効なハンドルの利用
- スレッド間の不正なアクセス

UIスレッドで重い処理を行わないでください。

---

# 11. UI記述方式

TypeScriptとTSXによる宣言的UIを採用してください。

標準的な.ts、.tsx、.cssファイルを使用します。

独自プログラミング言語や独自の拡張子は、
初期段階では導入しないでください。

## 基本的なUI

```tsx
import { View, Text, Button, state } from "velix";

import "./App.css";

/**
 * カウンター画面を表示する。
 */
export default function App() {
    const count = state(0);

    return (
        <View className="container">
            <Text className="title">
                Hello Velix
            </Text>

            <Text className="count">
                {count.value}
            </Text>

            <Button
                className="button"
                onPress={() => count.value++}
            >
                カウントアップ
            </Button>
        </View>
    );
}
```

## コンポーネント

```tsx
import { View, Text } from "velix";

type ProfileProps = {
    name: string;
    age: number;
};

/**
 * ユーザーのプロフィールを表示する。
 */
export function Profile({ name, age }: ProfileProps) {
    return (
        <View className="profile">
            <Text>{name}</Text>
            <Text>{age}歳</Text>
        </View>
    );
}
```

利用例：

```tsx
<Profile name="Tanaka" age={25} />
```

## 条件分岐

```tsx
<View>
    {isLoggedIn.value
        ? <HomeScreen />
        : <LoginScreen />}
</View>
```

## リスト表示

```tsx
<View>
    {users.value.map(user => (
        <Profile
            key={user.id}
            name={user.name}
            age={user.age}
        />
    ))}
</View>
```

## API設計ルール

- 関数コンポーネントを基本とする
- クラス継承を要求しない
- 不要なボイラープレートを減らす
- 標準的なJavaScript構文を活用する
- TypeScriptの型推論を活用する
- IDEの補完を重視する
- 属性名を統一する
- イベント名を統一する
- 初学者が理解しやすいAPIにする
- コンポーネントを簡単に再利用できるようにする

---

# 12. 基本コンポーネント

以下のコンポーネントを段階的に構築してください。

## 基本

- View
- Text
- Button
- Image
- Icon
- Input
- TextArea
- Divider
- Spacer

## レイアウト

- Row
- Column
- Stack
- Grid
- ScrollView
- SafeArea
- Container

## フォーム

- Checkbox
- Radio
- Switch
- Slider
- Select
- DatePicker
- TimePicker

## 高度なUI

- List
- VirtualList
- Modal
- Dialog
- Sheet
- Tabs
- Drawer
- Progress
- Spinner
- Canvas
- Video
- WebView

初期MVPでは以下を実装してください。

- View
- Text
- Button

基本的な描画プリミティブと、
TypeScriptによる合成コンポーネントを分離してください。

---

# 13. CSSエンジン

Velixでは標準的なCSS構文を利用できるようにします。

Web開発者が持つCSSの知識を、
ネイティブアプリ開発でも活用できることを目指します。

Rust側にスタイル解析と計算の基盤を構築してください。

## 基本的なCSS

```css
.container {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;

    width: 100%;
    height: 100%;

    padding: 24px;
    gap: 16px;

    background-color: #f5f5f7;
}

.title {
    font-size: 32px;
    font-weight: 700;

    color: #111111;
}

.button {
    padding: 12px 24px;

    color: #ffffff;
    background-color: #2563eb;

    border: none;
    border-radius: 12px;
}
```

## CSSの読み込み

```tsx
import "./App.css";
```

## クラス指定

```tsx
<View className="container">
    <Text className="title">
        Hello Velix
    </Text>
</View>
```

## 複数クラス

```tsx
<Button className="button primary large">
    保存
</Button>
```

## 動的クラス

```tsx
<Button
    className={active.value ? "button active" : "button"}
>
    切り替え
</Button>
```

## 対応するCSS機能

### レイアウト

- display
- flex
- flex-direction
- flex-wrap
- justify-content
- align-items
- align-self
- gap
- grid
- position
- top
- right
- bottom
- left
- z-index
- overflow

### サイズ

- width
- height
- min-width
- min-height
- max-width
- max-height
- aspect-ratio
- box-sizing

### 余白

- margin
- padding

### 装飾

- color
- background
- background-color
- background-image
- border
- border-radius
- box-shadow
- opacity
- filter
- backdrop-filter

### 文字

- font-family
- font-size
- font-weight
- font-style
- line-height
- letter-spacing
- text-align
- text-decoration
- text-overflow
- white-space

### 変形

- transform
- transform-origin
- translate
- rotate
- scale

### アニメーション

- transition
- animation
- @keyframes

### 高度な機能

- CSS Variables
- calc()
- min()
- max()
- clamp()
- @media
- @supports
- @container
- CSS Nesting
- CSS Modules

## CSS単位

以下の単位に段階的に対応してください。

- px
- %
- em
- rem
- vw
- vh
- vmin
- vmax
- fr
- deg
- ms
- s

ネイティブ環境でのpxは、
論理ピクセルと物理ピクセルの違いを考慮して処理してください。

## 擬似クラス

以下をサポートしてください。

- :hover
- :active
- :focus
- :focus-visible
- :disabled
- :checked
- :first-child
- :last-child
- :nth-child()
- :root

入力デバイスによって利用できない状態があることを
考慮してください。

## CSS変数

```css
:root {
    --color-primary: #2563eb;
    --color-background: #ffffff;
    --radius-medium: 12px;
    --spacing-medium: 16px;
}

.button {
    padding: var(--spacing-medium);

    background: var(--color-primary);
    border-radius: var(--radius-medium);
}
```

## レスポンシブデザイン

```css
.container {
    flex-direction: row;
}

@media (max-width: 768px) {
    .container {
        flex-direction: column;
    }
}
```

## ダークモード

```css
@media (prefers-color-scheme: dark) {
    :root {
        --color-background: #111111;
        --color-text: #ffffff;
    }
}
```

## CSS Modules

将来的に以下の記述へ対応してください。

```tsx
import styles from "./Profile.module.css";

<View className={styles.container}>
    <Text className={styles.title}>
        Profile
    </Text>
</View>
```

## CSSエンジンの実装方針

CSSの標準構文を基本としてください。

以下を実装または定義してください。

- 字句解析
- 構文解析
- セレクタ照合
- カスケード
- 詳細度
- 継承
- 初期値
- CSS変数の解決
- 単位変換
- スタイル計算
- スタイルキャッシュ
- 無効化処理
- 差分適用

最初からブラウザのCSS仕様すべてを
実装する必要はありません。

対応済み、部分対応、未対応のプロパティを
CSS_COMPATIBILITY.mdで管理してください。

未対応のCSSを黙って無視せず、
開発時にファイル名と行番号を含む警告を表示してください。

---

# 14. TypeScriptによるスタイル指定

CSSに加えて、TypeScriptだけでも
スタイルを指定できる設計にしてください。

```tsx
<View
    style={{
        padding: 24,
        gap: 16,
        backgroundColor: "#ffffff",
        borderRadius: 20,
    }}
>
    <Text
        style={{
            fontSize: 24,
            fontWeight: 700,
        }}
    >
        Hello Velix
    </Text>
</View>
```

簡単なUIでは直接指定も可能にします。

```tsx
<View center gap={16} padding={24}>
    <Text size={32} weight="bold">
        Hello Velix
    </Text>
</View>
```

CSS、インラインスタイル、簡略化propsは、
内部で共通のスタイル表現へ変換してください。

同一プロパティが競合した場合の優先順位を
明確に定義してください。

CSSを主要な記述方式として、
過剰な独自スタイル構文の追加を避けてください。

---

# 15. アニメーションエンジン

Velixではアニメーションを簡単に作成できることを
重要な特徴とします。

アニメーションを実現するために、
複数のHooks、初期化処理、リスナー、
複雑な制御関数を要求しないでください。

基本的なアニメーションはCSSだけで
実現できるようにしてください。

## ボタンのアニメーション

```css
.button {
    background: #2563eb;

    transition:
        transform 150ms ease,
        background-color 150ms ease;
}

.button:hover {
    background: #1d4ed8;
}

.button:active {
    transform: scale(0.95);
}
```

## フェードイン

```css
.card {
    animation: fade-in 300ms ease-out;
}

@keyframes fade-in {
    from {
        opacity: 0;
        transform: translateY(16px);
    }

    to {
        opacity: 1;
        transform: translateY(0);
    }
}
```

## 無限回転

```css
.spinner {
    animation: spin 1s linear infinite;
}

@keyframes spin {
    to {
        transform: rotate(360deg);
    }
}
```

## 状態変更によるアニメーション

```tsx
import { View, Button, state } from "velix";

import "./App.css";

/**
 * ボックスの表示状態を切り替える。
 */
export default function App() {
    const visible = state(false);

    return (
        <View>
            <Button onPress={() => visible.value = !visible.value}>
                切り替え
            </Button>

            <View
                className={visible.value ? "box visible" : "box"}
            />
        </View>
    );
}
```

```css
.box {
    width: 100px;
    height: 100px;

    opacity: 0;
    background: #2563eb;

    transform: translateY(20px);

    transition:
        opacity 300ms ease,
        transform 300ms ease;
}

.box.visible {
    opacity: 1;

    transform: translateY(0);
}
```

この処理はTypeScript側でアニメーション専用の
関数を追加することなく実行できるようにします。

## TypeScriptによる高度なアニメーション

CSSだけでは難しい処理には、
シンプルなTypeScript APIを提供します。

```tsx
const progress = state(0);

animate(progress, 100, {
    duration: 500,
    easing: "easeOut",
});
```

## 物理アニメーション

```tsx
spring(position, 200, {
    stiffness: 120,
    damping: 14,
});
```

## 将来的な対応機能

- CSS Transition
- CSS Animation
- Keyframes
- Spring Animation
- Gesture Animation
- Physics Animation
- Layout Animation
- Shared Element Transition
- Enter Animation
- Exit Animation
- Scroll Animation
- Animation Timeline
- Animation Sequence
- Parallel Animation

## パフォーマンス

可能な限りRust側でアニメーションを実行してください。

毎フレームTypeScriptを実行する必要がない構成を
優先してください。

以下の最適化を検討してください。

- GPU合成
- transformの最適化
- opacityの最適化
- レイアウト不要のアニメーション
- VSync同期
- フレーム時間に基づく補間
- 画面外アニメーションの抑制
- バックグラウンド時の停止
- アニメーションの中断と再開

60FPSおよび120FPSを目標とします。

prefers-reduced-motionに対応してください。

---

# 16. 状態管理

独自の細粒度リアクティブシステムを構築してください。

呼び出し順序に依存するAPIを可能な限り避け、
直感的な記述を優先してください。

## ローカル状態

```tsx
const count = state(0);

count.value++;

count.value = 10;
```

## 計算値

```tsx
const price = state(1000);
const quantity = state(2);

const total = computed(() => price.value * quantity.value);
```

## 副作用

```tsx
effect(() => {
    console.log(count.value);
});
```

## グローバル状態

```tsx
export const user = state<User | null>(null);
```

## 一括更新

```tsx
batch(() => {
    firstName.value = "Taro";
    lastName.value = "Tanaka";
});
```

## 設計目標

- 自動的な依存関係追跡
- 必要な箇所だけの更新
- 計算結果のキャッシュ
- 不要な再レンダリングの削減
- 不要な購読の解除
- コンポーネント破棄時のリソース解放
- 循環依存の検出
- 無限更新の検出
- 更新処理のバッチ化

以下の記述が正しく更新されるようにしてください。

```tsx
<Text>{count.value}</Text>
```

通常のJSX変換だけでは動的な依存関係を
失う可能性があります。

そのため、コンパイル時の動的式変換、
依存関係の追跡、差分更新などを適切に設計してください。

コンポーネントの再評価時にstateが
初期化されないことを保証してください。

また、ホットリロード時の状態保持を考慮して
コンポーネントと状態の識別方法を設計してください。

---

# 17. レンダリングエンジン

Rustを中心とした共通の描画基盤を構築してください。

Flutterのように複数のOSで一貫したUIを
表示できることを目指します。

以下を共通化してください。

- レイアウト計算
- 図形描画
- 背景色
- 角丸
- ボーダー
- シャドウ
- テキスト配置
- 画像配置
- スクロール
- クリッピング
- アニメーション
- ヒットテスト
- 描画順序

## 描画パイプライン

TSX
    ↓
UI Tree
    ↓
Style Resolution
    ↓
Layout Calculation
    ↓
Render Tree
    ↓
Display List
    ↓
GPU / CPU Backend
    ↓
Screen

## 最適化

- Dirty Flag
- 部分的な再レイアウト
- 部分的な再描画
- 描画命令のバッチ化
- ビューポート外の描画省略
- テキストキャッシュ
- 画像キャッシュ
- GPUリソースの再利用
- 不要なCPUとGPU間の転送削減

画面が変化していない場合は、
不要な描画処理を停止してください。

## 一貫性

以下を考慮してください。

- DPI
- 解像度
- フォント
- 色空間
- アンチエイリアス
- セーフエリア
- OS固有の入力方式
- アクセシビリティ設定

共通フォントを利用できる設計にしてください。

プラットフォーム間の画像比較テストを実施し、
許容できる表示差を管理してください。

---

# 18. レイアウトエンジン

Rustでレイアウトエンジンを構築してください。

以下を段階的に実装してください。

- 縦方向レイアウト
- 横方向レイアウト
- Flexbox
- Grid
- 固定サイズ
- 可変サイズ
- パーセント指定
- 最小サイズ
- 最大サイズ
- 余白
- gap
- alignment
- absolute positioning
- aspect ratio
- overflow

使用例：

```tsx
<View
    direction="row"
    align="center"
    justify="between"
    padding={16}
>
    <Text>Velix</Text>

    <Button>設定</Button>
</View>
```

簡略化された記述：

```tsx
<Row align="center" gap={12}>
    <Image source={avatar} />

    <Text>ユーザー名</Text>
</Row>
```

以下を重視してください。

- 不要な再計算の削減
- 変更範囲の限定
- 深い階層への対応
- 循環するサイズ制約の検出
- 不正値の安全な処理
- 決定的な計算結果
- 論理ピクセルと物理ピクセルの分離
- CSSプロパティとの一貫性

---

# 19. メモリ管理

Velixではメモリ効率を重要な特徴とします。

以下の設計を比較検討してください。

- Arena Allocation
- Object Pooling
- Generational Handles
- Compact Data Structures
- String Interning
- Copy-on-write
- Reference Counting
- Resource Caching
- Contiguous Storage
- Structure of Arrays
- Small Object Optimization

すべてを導入する必要はありません。

実測結果に基づき、効果が確認できるものを採用してください。

## 原則

- 不要なcloneを避ける
- 不要なヒープ確保を避ける
- RcやArcの過剰利用を避ける
- 循環参照を防止する
- 不要な文字列生成を減らす
- キャッシュには容量上限を設定する
- 解放済みリソースを安全に再利用する
- 画像の解像度を適切に管理する
- GPUメモリを計測する
- バックグラウンド移行時にリソースを整理する

JavaScriptのGCとRustのリソース解放を
適切に連携させてください。

---

# 20. コンパイラ

Velix CompilerをRust中心で構築してください。

以下を担当します。

- TypeScript解析
- TSX変換
- CSS解析
- CSS最適化
- モジュール解決
- 依存関係解析
- 静的UIの特定
- 動的UIの特定
- 使用機能の特定
- 未使用コードの削除
- アセット最適化
- コード生成
- ソースマップ生成

以下の最適化を検討してください。

- Tree Shaking
- Dead Code Elimination
- Constant Folding
- Static Hoisting
- Partial Evaluation
- Incremental Compilation
- Build Cache
- Code Splitting
- Lazy Loading
- Link-time Optimization
- Symbol Stripping
- Feature-based Compilation

使用していない機能を可能な限り
リリースアプリに含めないようにします。

例えば、カメラを利用しないアプリでは、
カメラ関連の実装や不要な権限を含めないようにします。

Rust側でもCargo featuresなどを活用してください。

---

# 21. コンパイル時間の高速化

コンパイル時間の高速化を最重要課題の一つとします。

アプリのソースコードを1行変更しただけで、
Rustエンジン全体が再コンパイルされる構成を避けてください。

## 21.1 エンジンの事前ビルド

以下を可能な限り事前ビルドして再利用してください。

- Rust Core
- Renderer
- Layout Engine
- Style Engine
- JavaScript Runtime
- Native Bindings
- Platform Host

プラットフォーム、CPUアーキテクチャ、
ビルドプロファイル、機能構成、
SDKバージョン、ABI互換性ごとに管理します。

## 21.2 変更単位のビルド

変更されたファイルに応じて必要な処理を限定します。

CSS変更
    ↓
変更されたCSSの解析
    ↓
影響するスタイルの更新
    ↓
必要な範囲だけ再描画

TSX変更
    ↓
変更モジュールの変換
    ↓
依存関係の更新
    ↓
対象コンポーネントの更新

画像変更
    ↓
変更画像の再読み込み
    ↓
画像キャッシュ更新
    ↓
必要な範囲だけ再描画

Rust変更
    ↓
変更されたcrateと依存先の再ビルド
    ↓
必要な場合にアプリを再起動

## 21.3 キャッシュ

以下のキャッシュを検討してください。

- AST Cache
- Module Cache
- Dependency Graph Cache
- CSS Cache
- Asset Cache
- Compilation Cache
- Native Binary Cache

キャッシュキーには以下を考慮してください。

- ファイル内容
- 依存関係
- コンパイラバージョン
- 設定ファイル
- ターゲット
- ビルドプロファイル
- エンジンバージョン

古いキャッシュによる誤動作を防止してください。

キャッシュ容量の上限、削除条件、
破損時の再構築方法を定義してください。

## 21.4 並列処理

独立した処理は並列実行してください。

- ファイル解析
- CSS解析
- モジュール変換
- アセット最適化
- 依存関係解析

CPUコア数と利用可能メモリを考慮し、
過剰な並列処理を避けてください。

## 21.5 開発時と本番時の分離

開発時は高速な起動と変更反映を優先してください。

型チェックは安全に並列化できる場合、
コード変換と分離してバックグラウンド実行します。

型エラーは速やかに開発者へ表示してください。

本番ビルドでは型チェック、必要な検証、
最適化を完了してから成果物を生成してください。

以下のビルドプロファイルを用意してください。

- development
- debug
- release
- release-size
- release-speed

## 21.6 計測項目

以下を個別に計測してください。

- 初回ビルド時間
- クリーンビルド時間
- 増分ビルド時間
- CSS更新時間
- TSX更新時間
- アセット更新時間
- コンパイル時の最大メモリ使用量
- 一時ディスク使用量
- キャッシュ容量
- バイナリ容量
- 配布パッケージ容量
- インストール後の容量

---

# 22. ホットリロード

Velix独自のホットリロード機能を構築してください。

開発者がソースコードを保存すると、
実行中のアプリに変更内容が自動反映されるようにします。

## 基本構成

File Watcher
    ↓
Change Detection
    ↓
Dependency Graph
    ↓
Incremental Compiler
    ↓
Hot Module Update
    ↓
Running Application
    ↓
UI Update

## 22.1 対応ファイル

- .ts
- .tsx
- .css
- .json
- 画像
- SVG
- フォント
- その他のアセット

## 22.2 状態の保持

可能な限り以下の状態を維持してください。

- state
- computedの依存関係
- 入力中のテキスト
- スクロール位置
- 現在の画面
- ナビゲーション履歴
- モーダルの表示状態
- フォーカス
- カウンターの値
- フォームの入力内容

状態の型やコンポーネント構造が変更され、
安全に状態を引き継げない場合は、
該当範囲のみ再初期化してください。

## 22.3 CSSの変更

CSSだけを変更した場合は、
JavaScriptランタイムやアプリを再起動しないでください。

スタイルの差分を計算し、
必要なノードだけ更新してください。

## 22.4 エラー処理

構文エラーや型エラーが発生した場合は、
最後に正常動作していた画面を可能な限り維持してください。

開発画面上に以下を表示してください。

- エラー内容
- ファイル名
- 行番号
- 列番号
- 該当コード
- 修正候補
- スタックトレース

修正後は自動的に再コンパイルしてください。

エラーを修正するたびに、
手動でアプリを再起動する必要がない構成を目指します。

## 22.5 リソース管理

ホットリロード時には以下を適切に処理してください。

- 古いイベントリスナーの解除
- 古い購読の解除
- 不要なタイマーの停止
- 古いモジュールの破棄
- 不要なネイティブリソースの解放
- 重複した副作用の防止

100回、1,000回と更新を繰り返しても、
メモリ使用量が継続的に増大しないことを検証してください。

## 22.6 複数デバイスへの反映

将来的に以下のような開発を可能にしてください。

```bash
velix dev ios web macos
```

1回のファイル保存で、
接続している複数のデバイスへ変更を反映します。

開発サーバーは初期設定でローカル環境に限定し、
実機接続では明示的な許可と適切な認証を設けてください。

本番ビルドからホットリロード機能を除外してください。

---

# 23. Velix CLI

RustでVelix CLIを構築してください。

CLIはVelixの開発者体験における中心的な機能です。

一般開発者がXcode、Android Studio、
Cargo、Gradleなどを毎回手動操作することなく、
アプリを開発できる環境を目指してください。

必要なOS固有SDKは利用し、
通常の操作をCLIから自動化してください。

## 23.1 プロジェクト作成

```bash
velix create my-app
```

以下を自動実行してください。

1. プロジェクト名の検証
2. ディレクトリの作成
3. テンプレートの生成
4. TypeScript設定の生成
5. Velix SDKの設定
6. 必要な開発環境の確認
7. 初期サンプルの生成
8. 次に実行するコマンドの表示

## 23.2 開発開始

```bash
cd my-app

velix dev
```

指定がない場合は、
最後に使用したターゲットまたは
利用可能な開発ターゲットを選択できるようにします。

## 23.3 iOS

```bash
velix dev ios
```

必要な開発環境が整っている場合、
この1コマンドで以下を自動実行してください。

1. macOS環境の確認
2. Xcodeの検出
3. iOS SDKの確認
4. シミュレーターランタイムの確認
5. 利用可能なデバイスの検出
6. 起動済みシミュレーターの確認
7. 適切なデバイスの選択
8. シミュレーターの起動
9. 開発サーバーの起動
10. 必要なコードのコンパイル
11. iOSアプリのビルドまたは既存成果物の再利用
12. アプリのインストール
13. アプリの起動
14. ホットリロードの接続
15. ログの表示

開発者が毎回Xcodeを開いて
実行ボタンを押す必要がないようにしてください。

デバイスを指定できるようにします。

```bash
velix dev ios --device "iPhone 16"
```

利用可能なデバイス一覧：

```bash
velix devices ios
```

実機の指定：

```bash
velix dev ios --physical
```

実機利用時は署名、開発者設定、
端末の信頼設定などを適切に確認してください。

## 23.4 Android

```bash
velix dev android
```

以下を自動化してください。

1. Android SDKの検出
2. Java環境の確認
3. Android NDKの確認
4. ADBの確認
5. 接続済み実機の検出
6. Android Virtual Deviceの検出
7. エミュレーターの起動
8. 必要なビルド
9. アプリのインストール
10. アプリの起動
11. ホットリロード接続
12. ログの表示

```bash
velix dev android --device "Pixel_9"
```

## 23.5 Web

```bash
velix dev web
```

以下を自動化してください。

1. TypeScriptとCSSの解析
2. 必要なWebAssemblyの準備
3. 開発サーバーの起動
4. 利用可能なポートの選択
5. ブラウザの自動起動
6. ホットリロード接続
7. エラー画面の有効化
8. 開発ログの表示

ポート指定：

```bash
velix dev web --port 3000
```

ブラウザ指定：

```bash
velix dev web --browser chrome
```

自動で開かない設定：

```bash
velix dev web --no-open
```

## 23.6 macOS

```bash
velix dev macos
```

以下を自動実行してください。

- 開発環境の確認
- キャッシュの確認
- 必要なコンパイル
- ネイティブウィンドウの起動
- ホットリロード接続
- ログ表示

## 23.7 Windows

```bash
velix dev windows
```

Windows SDKや必要なビルド環境を確認し、
必要な処理を自動実行してください。

## 23.8 Linux

```bash
velix dev linux
```

必要なライブラリとウィンドウ環境を確認し、
アプリケーションを起動してください。

## 23.9 複数ターゲット

```bash
velix dev ios web
```

```bash
velix dev ios android web macos
```

同一の開発サーバーを可能な限り共有し、
各デバイスのログを識別できるようにしてください。

## 23.10 ビルド

```bash
velix build ios
velix build android
velix build web
velix build macos
velix build windows
velix build linux
```

最適化方式の指定：

```bash
velix build ios --optimize size

velix build android --optimize speed
```

配布形式の指定：

```bash
velix build android --format apk

velix build android --format aab

velix build ios --format ipa
```

配布用成果物の生成時には、
署名や証明書などの必要条件を確認してください。

OS固有のビルド制約を尊重し、
利用できないターゲットは理由と解決方法を表示してください。

ローカルでビルドできないターゲットについては、
将来的なリモートビルド機能を検討してください。

## 23.11 開発環境の診断

```bash
velix doctor
```

表示例：

```text
Velix Doctor

✓ Velix SDK
✓ Rust
✓ TypeScript
✓ macOS SDK
✓ Xcode
✓ iOS Simulator
✓ Web Browser

✗ Android SDK
  Android SDKが見つかりません。

  Android向け開発を行うには、
  Android SDKをインストールしてください。
```

特定ターゲットの診断：

```bash
velix doctor ios
```

環境不足がある場合は、
不足内容、必要な理由、解決手順を表示してください。

## 23.12 その他のコマンド

```bash
velix init
velix devices
velix check
velix test
velix format
velix lint
velix clean
velix cache
velix inspect
velix benchmark
velix upgrade
velix version
velix help
```

## 23.13 CLIの品質

- コマンド名を短く統一する
- ヘルプを分かりやすくする
- 不要な質問を減らす
- 以前のデバイス選択を記憶できるようにする
- CIで利用可能な非対話モードを提供する
- JSON形式の出力を提供する
- 終了コードを統一する
- Ctrl+Cで関連プロセスを適切に終了する
- 既に起動済みのユーザープロセスを勝手に終了しない
- 不要な重複ビルドを行わない
- 利用できない機能を明確に表示する

---

# 24. ネイティブ機能

Velix Device APIを構築してください。

## カメラ

```tsx
import { Camera } from "velix/device";

const photo = await Camera.capture();
```

## 位置情報

```tsx
import { Location } from "velix/device";

const position = await Location.current();
```

## クリップボード

```tsx
import { Clipboard } from "velix/device";

await Clipboard.writeText("Hello Velix");
```

## ストレージ

```tsx
import { Storage } from "velix/storage";

await Storage.set("theme", "dark");

const theme = await Storage.get("theme");
```

## 触覚フィードバック

```tsx
import { Haptics } from "velix/device";

await Haptics.impact("light");
```

## 対応機能

- Camera
- Microphone
- Location
- Bluetooth
- NFC
- Notifications
- Clipboard
- Haptics
- Biometrics
- Contacts
- Calendar
- FileSystem
- Storage
- SecureStorage
- Network
- Battery
- Sensors
- Audio
- Video
- Share
- DeepLink
- Window
- SystemTheme
- Keyboard

すべてのネイティブ機能について以下を設計してください。

- 利用可能性の確認
- 権限管理
- 権限拒否時の処理
- 非対応環境での処理
- 非同期処理
- キャンセル処理
- 型安全なエラー
- テスト用モック
- OSごとの制限

---

# 25. ルーティング

Velix Routerを構築してください。

```tsx
import { Router, Screen } from "velix/router";

/**
 * アプリケーションの画面構成を定義する。
 */
export default function App() {
    return (
        <Router>
            <Screen path="/" component={Home} />
            <Screen path="/settings" component={Settings} />
        </Router>
    );
}
```

```tsx
import { router } from "velix/router";

router.push("/settings");

router.back();

router.replace("/");
```

以下をサポートしてください。

- Stack Navigation
- Tab Navigation
- Modal Navigation
- Deep Linking
- URL Routing
- Browser History
- 型安全なパラメータ
- 画面遷移アニメーション
- OS標準の戻る操作
- ナビゲーション状態の復元

---

# 26. アクセシビリティ

独自レンダリングを利用する場合も、
OS標準のアクセシビリティ機能へ対応してください。

- VoiceOver
- TalkBack
- Windows UI Automation
- キーボードナビゲーション
- フォーカス管理
- スクリーンリーダー
- 文字サイズ変更
- ハイコントラスト
- モーション軽減
- タッチ操作
- マウス操作
- トラックパッド
- ペン入力
- 日本語IME
- 多言語入力
- テキスト選択
- コピーと貼り付け
- RTLレイアウト

UIツリーからセマンティクス情報を生成できる
仕組みを用意してください。

---

# 27. プロジェクト構成

フレームワーク本体はモノレポで管理してください。

初期構成案：

velix/
├── Cargo.toml
├── README.md
├── LICENSE
├── AGENTS.md
├── .editorconfig
├── rustfmt.toml
├── crates/
│   ├── velix-core/
│   ├── velix-runtime/
│   ├── velix-renderer/
│   ├── velix-layout/
│   ├── velix-style/
│   ├── velix-css/
│   ├── velix-events/
│   ├── velix-bindings/
│   ├── velix-compiler/
│   ├── velix-cli/
│   ├── velix-animation/
│   ├── velix-platform/
│   ├── velix-dev-server/
│   ├── velix-hot-reload/
│   ├── velix-build/
│   └── velix-cache/
├── sdk/
│   ├── core/
│   ├── jsx-runtime/
│   ├── ui/
│   ├── state/
│   ├── styles/
│   ├── router/
│   ├── animation/
│   ├── device/
│   └── storage/
├── platforms/
│   ├── macos/
│   ├── ios/
│   ├── android/
│   ├── windows/
│   ├── linux/
│   └── web/
├── examples/
│   ├── hello-world/
│   ├── counter/
│   ├── todo/
│   ├── animation/
│   └── benchmark/
├── tests/
├── benchmarks/
├── tools/
├── scripts/
└── docs/

初期段階では実装に必要な構成だけを作成してください。

空のフォルダや実体のないモジュールを
大量に生成しないでください。

## アプリ開発者側の構成

my-app/
├── src/
│   ├── App.tsx
│   ├── App.css
│   ├── components/
│   ├── screens/
│   ├── stores/
│   ├── services/
│   ├── styles/
│   ├── types/
│   └── utils/
├── assets/
│   ├── images/
│   ├── icons/
│   └── fonts/
├── velix.config.ts
└── tsconfig.json

一般開発者がOS固有のプロジェクトやRustコードを
直接編集しなくても開発できるようにしてください。

自動生成ファイルは専用ディレクトリに分離してください。

例：

.velix/
├── cache/
├── build/
├── generated/
└── logs/

---

# 28. コーディング規約

この規約はVelixのすべての手書きソースコードに適用します。

AIが作成するコードを含め、
コードベース全体で書き方を統一してください。

## 28.1 インデントと改行

以下を基本ルールとします。

- 1階層につきタブ1文字
- タブの表示幅は4文字
- インデント用のタブとスペースを混在させない
- 改行コードはLF
- 文字コードはUTF-8
- ファイル末尾に改行を1つ入れる
- 行末の不要な空白を削除する
- 関数間には空行を1行入れる
- 異なる処理のまとまりの間に空行を入れる
- 不要な連続空行を作らない
- 1行の長さは原則100文字以内
- ネストが深くなりすぎないようにする

タブを利用できないYAMLなどのファイルや、
OSのビルドツールが生成するファイルは、
その形式が要求する規則を優先してください。

## 28.2 EditorConfig

以下を初期設定としてください。

```ini
root = true

[*]
charset = utf-8
end_of_line = lf
insert_final_newline = true
trim_trailing_whitespace = true
indent_style = tab
indent_size = 4
tab_width = 4

[*.{yaml,yml}]
indent_style = space
indent_size = 2

[*.md]
trim_trailing_whitespace = false
```

Rustには以下の設定を使用してください。

```toml
hard_tabs = true
tab_spaces = 4
max_width = 100
```

可能な限り自動フォーマットで規約を維持してください。

コード例の表示上の空白にかかわらず、
実際のソースファイルには上記規約を適用してください。

---

# 29. 命名規則

言語標準の慣習を尊重し、
同じ種類の識別子に対して統一した命名規則を使用します。

## TypeScript

| 対象 | 規則 | 例 |
|---|---|---|
| 変数 | camelCase | userName |
| 関数 | camelCase | createElement |
| クラス | PascalCase | StyleManager |
| コンポーネント | PascalCase | UserProfile |
| 型 | PascalCase | UserProfileProps |
| Interface | PascalCase | RenderContext |
| 定数 | UPPER_SNAKE_CASE | MAX_WIDTH |
| 真偽値 | is、has、can、should | isVisible |
| イベント処理 | handle + 動作 | handlePress |
| イベント属性 | on + 動作 | onPress |

## Rust

| 対象 | 規則 | 例 |
|---|---|---|
| 変数 | snake_case | node_count |
| 関数 | snake_case | create_node |
| 構造体 | PascalCase | LayoutNode |
| Enum | PascalCase | NodeType |
| Trait | PascalCase | Renderer |
| 定数 | UPPER_SNAKE_CASE | MAX_DEPTH |
| モジュール | snake_case | style_engine |

## ファイル名

- Rustファイルはsnake_case.rs
- TypeScriptの機能ファイルはkebab-case.ts
- TSXコンポーネントはPascalCase.tsx
- コンポーネント用CSSはPascalCase.css
- CSS ModulesはPascalCase.module.css
- 共通CSSはkebab-case.css
- フォルダ名は原則kebab-case
- Rustモジュールのフォルダはsnake_case
- Cargo crateはvelix-で始まるkebab-case

## 関数名

関数名から処理内容が分かるようにしてください。

推奨：

- createNode
- removeNode
- updateStyle
- calculateLayout
- resolveColor
- parseStylesheet
- renderFrame
- loadAsset
- validateInput
- disposeResource

曖昧な命名を避けてください。

- doSomething
- processData
- handle
- temp
- stuff
- manager2
- newFunction
- test123

略語は一般的に理解されているものに限定してください。

---

# 30. コメント規約

すべての手書きコメントは日本語で記述してください。

公開APIのドキュメントコメント、
内部コメント、TODO、FIXMEも日本語で記述します。

識別子には英語を使用してください。

## 30.1 ファイルの先頭コメント

すべての手書きソースファイルの先頭に、
そのファイルの目的と主要機能を簡潔に記載してください。

Rustの例：

```rust
//! UIノードの生成と管理を担当する。
//!
//! 主な機能
//! - UIノードの作成と削除
//! - 親子関係の管理
//! - ノード識別子の管理
//! - 不要なリソースの解放
```

TypeScriptの例：

```ts
/**
 * リアクティブな状態管理を担当する。
 *
 * 主な機能
 * - 状態の作成と更新
 * - 依存関係の追跡
 * - 購読の登録と解除
 */
```

CSSの例：

```css
/**
 * ボタンコンポーネントのスタイルを定義する。
 *
 * 主な機能
 * - 基本スタイル
 * - 押下時の表示
 * - 無効状態の表示
 * - アニメーション
 */
```

コメント構文を利用できないJSONや、
自動生成ファイル、外部ライブラリのコードは対象外とします。

## 30.2 関数コメント

すべての名前付き関数、メソッド、
コンストラクタの直前に日本語コメントを記載してください。

非公開関数も対象とします。

複数行の無名関数や複雑なコールバックにも、
処理内容を説明するコメントを付けてください。

短いインライン式は、
外側の関数コメントで目的を説明できます。

Rustの例：

```rust
/// 指定された幅と左右の余白から利用可能な幅を計算する。
///
/// 余白が全体幅を超える場合は0を返す。
fn calculate_available_width(
    width: f32,
    padding_left: f32,
    padding_right: f32,
) -> f32 {
    (width - padding_left - padding_right).max(0.0)
}
```

TypeScriptの例：

```ts
/**
 * 指定された値を最小値と最大値の範囲に収める。
 *
 * @param value 対象の値
 * @param min 最小値
 * @param max 最大値
 * @returns 範囲内に調整した値
 */
export function clamp(
    value: number,
    min: number,
    max: number,
): number {
    return Math.min(Math.max(value, min), max);
}
```

## 30.3 コメントに記載する内容

必要に応じて以下を記載してください。

- 処理の目的
- 引数の意味
- 戻り値
- 副作用
- 発生するエラー
- 呼び出し条件
- メモリの所有権
- スレッド制約
- 特殊なアルゴリズムの採用理由
- 処理を変更する際の注意点

自明な処理を1行ずつ説明するコメントは避けてください。

コードだけでは理解しにくい仕様や、
その実装を採用した理由を重視してください。

コード変更時にはコメントも更新してください。

---

# 31. ファイル分割と責務の分離

機能ごとに細分化し、
関数、ファイル、フォルダ、モジュールを適切に分離してください。

以下を基本原則とします。

- 1つの関数には明確な目的を持たせる
- 1つのファイルには関連する処理をまとめる
- 1つのモジュールには明確な責務を持たせる
- UIとビジネスロジックを分離する
- プラットフォーム固有処理を分離する
- 状態管理と描画処理を分離する
- エラー処理を適切に整理する
- 外部APIと内部実装を分離する

## 分割例

巨大なstyle.rsに全機能を集約することを避け、
以下のような構成を検討してください。

style/
├── mod.rs
├── parser.rs
├── selector.rs
├── specificity.rs
├── cascade.rs
├── inheritance.rs
├── variables.rs
├── resolver.rs
├── cache.rs
├── invalidation.rs
└── tests.rs

CLIも機能ごとに分割してください。

cli/
├── main.rs
├── commands/
│   ├── create.rs
│   ├── dev.rs
│   ├── build.rs
│   ├── doctor.rs
│   └── clean.rs
├── devices/
│   ├── ios.rs
│   ├── android.rs
│   └── desktop.rs
├── process/
├── config/
└── errors/

## サイズの目安

- 関数は原則50行以内を目安とする
- 1ファイルは原則300行以内を目安とする
- 500行を超えるファイルは分割を検討する
- ネストは原則3階層以内を目安とする
- 引数が5個を超える場合は構造体などを検討する

これらは機械的な制限ではありません。

過度に細分化して関連処理を追いにくくしないでください。

単純な処理のために不要な抽象化やファイルを
大量に作成することも避けてください。

---

# 32. その他のコード品質規約

## TypeScript

- strictモードを有効にする
- anyの利用を原則避ける
- 不明な外部データにはunknownを利用する
- 不必要な型アサーションを避ける
- nullとundefinedの扱いを統一する
- 公開関数には戻り値の型を明示する
- 型だけのimportにはimport typeを使用する
- 不必要なクラスを作成しない
- 変更しない変数にはconstを使用する
- ダブルクォートを基本とする
- 文末にはセミコロンを付ける
- 複数行の配列やオブジェクトには末尾カンマを付ける

## Rust

- ResultとOptionを適切に使用する
- 本番処理で無条件にunwrapを使用しない
- panicを通常のエラー処理に使用しない
- 不必要なcloneを避ける
- 所有権を明確にする
- 公開範囲を必要最小限にする
- 不必要なpubを付けない
- unsafeを局所化する
- FFI境界でpanicを伝播させない
- ロック保持時間を短くする
- 不必要なグローバル状態を避ける

## 共通

- マジックナンバーを避ける
- 重複コードを適切に共通化する
- 早期returnを活用する
- 不必要なelseを減らす
- 未使用コードを残さない
- コメントアウトした古い実装を残さない
- 循環依存を避ける
- importの順序を統一する
- 依存方向を明確にする
- エラーを握りつぶさない
- 意味のない空の実装を残さない
- TODOには目的と解消条件を記載する
- 自動生成コードと手書きコードを分離する
- OS固有の絶対パスをハードコードしない
- ユーザーの環境固有情報をリポジトリに含めない

---

# 33. エラー処理

エラー処理を統一してください。

## Rust

用途に応じてエラー型を定義してください。

```rust
/// レイアウト計算中に発生するエラーを表す。
pub enum LayoutError {
    InvalidWidth,
    InvalidHeight,
    CircularDependency,
    NodeNotFound,
}
```

## TypeScript

型安全なエラーを提供してください。

```ts
type VelixErrorCode =
    | "INVALID_STYLE"
    | "COMPONENT_NOT_FOUND"
    | "PERMISSION_DENIED"
    | "DEVICE_UNAVAILABLE";
```

## 開発者向けエラー

エラーには以下の情報を含めてください。

- エラーコード
- エラーの概要
- 発生したファイル
- 行番号
- 原因
- 解決方法
- 関連ドキュメント

表示例：

```text
VELIX-CSS-001

App.css 12行目

未知のプロパティが指定されています。

    backgroud-color: red;

次のプロパティを意図している可能性があります。

    background-color: red;
```

初学者が自分で問題を解決できることを
重視してください。

---

# 34. 設定ファイル

可能な限り設定不要で開発を開始できるようにします。

高度な設定が必要な場合は、
velix.config.tsを使用してください。

```ts
import { defineConfig } from "velix/config";

/**
 * アプリケーションの基本設定を定義する。
 */
export default defineConfig({
    name: "MyApp",

    version: "1.0.0",

    appId: "com.example.myapp",

    platforms: [
        "ios",
        "android",
        "web",
        "macos",
        "windows",
        "linux",
    ],

    development: {
        hotReload: true,
        preserveState: true,
        openBrowser: true,
    },

    build: {
        optimize: "balanced",
        treeShaking: true,
        minify: true,
    },
});
```

明示されていない設定には、
合理的なデフォルト値を使用してください。

秘密鍵、署名情報、APIキーを
設定ファイルへ直接記述させないでください。

---

# 35. パフォーマンス目標

以下は研究目標です。

計測前に達成済みとして扱わないでください。

| 項目 | 長期目標 |
|---|---|
| 最小アプリの配布容量 | 5MB以下 |
| 最小アプリのアイドル時メモリ | 30MB以下 |
| コールドスタート | 300ms以下 |
| 通常描画 | 60FPS以上 |
| 高リフレッシュレート | 120FPS対応 |
| CSS更新 | 50ms以下 |
| TSXホットリロード | 100ms以下 |
| アプリ増分ビルド | 1秒以下 |
| TypeScript実行時npm依存 | 0 |
| アイドル時CPU使用率 | 可能な限りゼロに近づける |

これらの数値は性能目標であり、
すべてのOSで保証する値ではありません。

OS、ハードウェア、ビルド条件、
JavaScriptエンジンの同梱有無を明記してください。

## 比較対象

- React Native
- Flutter
- Electron
- Tauri
- ネイティブアプリ

## ベンチマーク

- Hello World
- カウンター
- 1,000件のリスト
- 10,000件のリスト
- 大量の状態更新
- 画像表示
- スクロール
- 画面遷移
- アニメーション
- UIノードの大量生成と破棄
- 長時間実行
- ホットリロードの繰り返し
- 初回ビルド
- キャッシュ済みビルド
- CSSだけの変更
- TSXだけの変更

平均値、中央値、p95、ピークメモリ、
フレーム落ちを適切に計測してください。

ホットリロードの計測は、
ファイル保存から実際の画面反映までを対象にします。

---

# 36. テスト

以下を段階的に導入してください。

- Rust Unit Tests
- TypeScript Unit Tests
- Integration Tests
- UI Tests
- Snapshot Tests
- Golden Image Tests
- Memory Leak Tests
- Performance Regression Tests
- Fuzz Tests
- Cross-Platform Tests
- CLI Tests
- Hot Reload Tests
- CSS Compatibility Tests

## 必須テスト例

- stateの更新
- computedの再計算
- 購読の解除
- UIノードの生成と破棄
- レイアウト計算
- CSSの詳細度
- CSS変数の解決
- アニメーションの終了
- イベント処理
- ホットリロード時の状態保持
- 不正なCSSのエラー処理
- 無効なネイティブハンドル
- キャッシュの無効化
- ビルド失敗時の復旧
- CLIの終了処理

Rustでは以下を活用してください。

- cargo test
- cargo fmt
- cargo clippy
- Miri
- Sanitizers

利用可能な環境で実行し、
実行できなかったテストは理由を記録してください。

---

# 37. セキュリティ

- 外部入力を検証する
- FFI境界を安全に管理する
- 不要なネイティブ権限を要求しない
- 開発サーバーへのアクセスを制御する
- 実行時コード更新を開発環境に限定する
- 認証情報をログへ出力しない
- 秘密情報を安全に管理する
- ファイルアクセス範囲を適切に制限する
- リソースの所有権を明確にする
- 配布成果物からデバッグ機能を除外する
- 外部依存関係の安全性を確認する
- ビルド成果物の整合性を検証できるようにする

開発時の利便性と本番環境の安全性を
明確に分離してください。

---

# 38. ドキュメント

以下のドキュメントを段階的に作成してください。

- README.md
- AGENTS.md
- ARCHITECTURE.md
- ROADMAP.md
- CODING_STYLE.md
- CONTRIBUTING.md
- PERFORMANCE.md
- BENCHMARKS.md
- DEPENDENCIES.md
- SECURITY.md
- CSS_COMPATIBILITY.md
- PLATFORM_SUPPORT.md
- CHANGELOG.md
- docs/decisions/
- docs/api/
- docs/getting-started/
- docs/tutorials/
- docs/examples/

初期ドキュメントは日本語で作成してください。

設計上の重要な判断は、
Architecture Decision Recordとして記録してください。

以下を含めてください。

- 背景
- 解決する課題
- 検討した方法
- 採用した方法
- 採用理由
- デメリット
- 将来的な変更可能性

AGENTS.mdには今後のAIエージェントが
必ず守るべき開発規約をまとめてください。

---

# 39. Gitとバージョン管理

以下を基本方針としてください。

- Semantic Versioningを採用する
- 変更内容を機能単位で整理する
- 互換性を破壊する変更を明記する
- 公開APIの変更を記録する
- ビルド成果物をGit管理に含めない
- 個人環境固有の設定を含めない
- 秘密情報を含めない
- ロックファイルを適切に管理する

コミットメッセージは以下の形式を推奨します。

```text
feat(core): UIノードの生成処理を追加

fix(layout): 余白計算時の不具合を修正

perf(renderer): 描画命令のメモリ確保を削減

refactor(css): セレクタ解析処理を分離

docs(cli): iOSシミュレーターの起動方法を追加

test(state): 状態更新のテストを追加
```

---

# 40. 開発ロードマップ

## Phase 0 — Architecture

- 開発環境の確認
- 技術選定
- 実行方式の決定
- RustとTypeScriptの接続方式の決定
- 描画方式の決定
- メモリモデルの設計
- コーディング規約の作成
- 最小構成の決定

## Phase 1 — Hello Velix

- Rust Core
- TypeScript実行
- TSX変換
- JSXランタイム
- macOSネイティブウィンドウ
- View
- Text
- 基本レイアウト
- 背景色

## Phase 2 — Interactive UI

- Button
- クリックイベント
- state
- UI更新
- ヒットテスト
- ノード破棄
- リソース解放
- カウンターアプリ

## Phase 3 — CSS

- CSS読み込み
- CSS解析
- className
- 背景色
- 文字色
- 文字サイズ
- padding
- gap
- Flexboxの基本
- border-radius
- CSS変数

## Phase 4 — Developer Experience

- Velix CLI
- プロジェクト生成
- velix dev macos
- velix dev web
- ファイル監視
- CSSホットリロード
- TSXホットリロード
- 状態保持
- エラー表示
- 増分ビルド
- ビルドキャッシュ

## Phase 5 — Animation

- transition
- transform
- opacity
- @keyframes
- animation
- easing
- Spring Animation
- モーション軽減

## Phase 6 — Mobile

- iOSホスト
- velix dev ios
- シミュレーター自動起動
- Androidホスト
- velix dev android
- エミュレーター自動起動
- 実機接続
- タッチイベント
- モバイル向けホットリロード

## Phase 7 — Native APIs

- Clipboard
- FileSystem
- Storage
- Platform
- Haptics
- Camera
- Permissions
- Notifications

## Phase 8 — Cross Platform

- Windows
- Linux
- WebAssemblyの最適化
- 複数デバイス同時開発
- 共通描画の精度向上
- プラットフォーム間の比較テスト

## Phase 9 — Advanced Rendering

- GPUレンダリング
- 高度なレイアウト
- 差分描画
- 高度なアニメーション
- テキスト処理
- 画像処理
- アクセシビリティ

## Phase 10 — Compiler Optimization

- 独自IR
- 静的解析
- 静的UIの最適化
- 未使用コードの削除
- 使用機能の解析
- バイナリサイズ最適化
- コンパイル時間の最適化
- 開発環境の軽量化

## Phase 11 — Ecosystem

- 公式ドキュメント
- チュートリアル
- 公式サンプル
- VS Code拡張
- DevTools
- Inspector
- Profiler
- プラグインシステム
- パッケージ管理
- 安定した公開API

---

# 41. 最初に実装するMVP

最初の開発では、
Phase 0からPhase 2までを完成させてください。

その後、CSSとホットリロードの最小機能を
優先して実装してください。

開発環境がmacOSの場合は、
macOSネイティブアプリを最初の対象とします。

推奨構成：

- Rust Core
- Cargo Workspace
- TypeScript
- TSX
- TypeScript公式コンパイラ
- 独自JSXランタイム
- JavaScriptCore
- AppKit
- Core Graphics
- Rust製レイアウト計算
- Rust製描画命令
- TypeScript製状態管理API

Rust側で生成した描画命令を、
macOS側の描画層で処理してください。

将来的にMetalやその他のバックエンドへ
置き換えられる構成にしてください。

SwiftUI、React、React Native、
Electron、WebViewによるUI構築に依存しないでください。

---

# 42. 最初のサンプルアプリ

以下のアプリを実際に動作させてください。

## App.tsx

```tsx
/**
 * Velixの基本機能を確認するカウンターアプリ。
 *
 * 主な機能
 * - カウンターの表示
 * - 数値の増減
 * - 数値のリセット
 */

import { View, Text, Button, state } from "velix";

import "./App.css";

/**
 * カウンター画面を構築する。
 */
export default function App() {
    const count = state(0);

    /**
     * カウントを1増加させる。
     */
    function increment() {
        count.value++;
    }

    /**
     * カウントを1減少させる。
     */
    function decrement() {
        count.value--;
    }

    /**
     * カウントを初期値に戻す。
     */
    function reset() {
        count.value = 0;
    }

    return (
        <View className="container">
            <Text className="title">
                Velix
            </Text>

            <Text className="subtitle">
                My first Velix app
            </Text>

            <Text className="counter">
                {count.value}
            </Text>

            <View className="actions">
                <Button
                    className="button"
                    onPress={decrement}
                >
                    −
                </Button>

                <Button
                    className="button"
                    onPress={increment}
                >
                    ＋
                </Button>
            </View>

            <Button
                className="reset-button"
                onPress={reset}
            >
                リセット
            </Button>
        </View>
    );
}
```

## App.css

```css
/**
 * カウンターアプリの画面スタイルを定義する。
 *
 * 主な機能
 * - 中央配置
 * - ボタンの装飾
 * - 押下時のアニメーション
 */

:root {
    --primary: #2563eb;
    --background: #f5f5f7;
    --text: #111827;
}

.container {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;

    width: 100%;
    height: 100%;

    gap: 20px;

    background-color: var(--background);
}

.title {
    font-size: 36px;
    font-weight: 700;

    color: var(--text);
}

.subtitle {
    font-size: 18px;

    color: #64748b;
}

.counter {
    font-size: 64px;
    font-weight: 700;

    color: var(--primary);
}

.actions {
    display: flex;
    flex-direction: row;

    gap: 12px;
}

.button {
    width: 64px;
    height: 56px;

    font-size: 24px;

    color: #ffffff;
    background-color: var(--primary);

    border-radius: 16px;

    transition: transform 150ms ease;
}

.button:active {
    transform: scale(0.95);
}

.reset-button {
    padding: 12px 24px;

    font-size: 16px;

    color: var(--primary);
    background-color: #dbeafe;

    border-radius: 12px;

    transition: opacity 150ms ease;
}

.reset-button:active {
    opacity: 0.7;
}
```

Phase 2の時点でCSSエンジンが完成していない場合は、
一時的に型付きスタイルpropsを利用してください。

Phase 3でCSSへ移行し、
Phase 5でアニメーションを完成させてください。

---

# 43. 完了条件

## 最小エンジン

- Rustがコンパイルできる
- TypeScriptの型チェックが成功する
- TSXからUIが生成される
- RustとTypeScriptが実際に接続されている
- ネイティブウィンドウが開く
- Viewが描画される
- Textが描画される
- 日本語が表示される
- Buttonが描画される
- クリックイベントが動作する
- カウンターが増減する
- リセットが動作する
- ウィンドウサイズ変更に追従する
- アプリを正常終了できる
- TypeScript実行時のnpm依存がない

## 開発環境

- velix createでプロジェクトを作成できる
- velix dev macosでアプリを起動できる
- velix dev webでブラウザを起動できる
- CSS変更が自動反映される
- TSX変更が自動反映される
- 状態保持が動作する
- エラー修正後に自動復旧する
- 不要なRust再コンパイルが発生しない

## モバイル対応後

- velix dev iosでシミュレーターを起動できる
- velix dev androidでエミュレーターを起動できる
- モバイルでもホットリロードが動作する
- 同一のTSXとCSSで画面を表示できる

## コード品質

- インデントが統一されている
- ファイル先頭コメントが存在する
- 関数コメントが存在する
- コメントが日本語で記述されている
- 命名規則が統一されている
- 機能ごとにファイルが分割されている
- 基本的な自動テストが存在する
- READMEに実行方法が記載されている
- メモリ使用量とビルド時間が計測されている

各フェーズの完了条件を個別に管理してください。

未完成の機能を完成済みとして扱わないでください。

---

# 44. AIエージェントの作業ルール

以下を必ず守ってください。

1. 最初に開発環境を確認する。
2. 既存のファイルとドキュメントを確認する。
3. AGENTS.mdとコーディング規約を確認する。
4. 実装前に簡潔な設計方針を提示する。
5. 実際に動作する最小構成から実装する。
6. 機能ごとにモジュールを分離する。
7. ファイル先頭に日本語コメントを書く。
8. 関数の前に日本語コメントを書く。
9. インデントと命名規則を統一する。
10. 不必要に巨大な設計を行わない。
11. 外部ライブラリを安易に追加しない。
12. 過剰な抽象化を避ける。
13. ユーザーの既存コードを無断で破壊しない。
14. 実装後にフォーマットを確認する。
15. 実装後にビルドを行う。
16. 自動テストを実行する。
17. 可能な限り実際に画面を確認する。
18. 発生したエラーを調査して修正する。
19. 実測していない性能を断定しない。
20. 未実装機能を完成済みと報告しない。
21. OS固有の制約を無視しない。
22. 初学者の開発体験を優先する。
23. 暫定実装と技術的負債を記録する。
24. コードとドキュメントの整合性を維持する。
25. 設計書の作成だけで作業を終了しない。

大規模な変更は検証可能な単位に分割してください。

既存の動作を維持しながら段階的に改善してください。

各フェーズの終了時には以下を報告してください。

- 実装した機能
- 作成・変更したファイル
- 採用した技術
- 採用理由
- 実行コマンド
- テスト結果
- ビルド時間
- ホットリロード時間
- メモリ使用量
- バイナリ容量
- ディスク使用量
- 現在の制約
- 未実装の機能
- 技術的負債
- 次の開発フェーズ

計測できなかった項目は、
その理由を明記してください。

---

# 45. Velixが最終的に実現する開発体験

開発者は以下のコマンドでプロジェクトを作成します。

```bash
velix create my-app

cd my-app
```

TypeScriptとCSSでアプリを記述します。

```tsx
import { View, Text, Button, state } from "velix";

import "./App.css";

/**
 * カウンター画面を表示する。
 */
export default function App() {
    const count = state(0);

    return (
        <View className="container">
            <Text className="count">
                {count.value}
            </Text>

            <Button
                className="button"
                onPress={() => count.value++}
            >
                Count
            </Button>
        </View>
    );
}
```

```css
.container {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;

    height: 100%;

    gap: 16px;
}

.button {
    padding: 12px 24px;

    color: white;
    background: #2563eb;

    border-radius: 12px;

    transition: transform 150ms ease;
}

.button:active {
    transform: scale(0.95);
}
```

以下のコマンドで好きな環境に起動します。

```bash
velix dev ios
```

```bash
velix dev android
```

```bash
velix dev web
```

ファイルを保存すると、
画面が自動的に更新されます。

アプリの状態は可能な限り維持されます。

完成後は以下のコマンドでビルドします。

```bash
velix build ios

velix build android

velix build web
```

この一連の開発体験を、
Velixの最終的な目標としてください。

---

# 46. 開発開始命令

以上の要件を理解した上で、
Velixの開発を開始してください。

最初に以下を実行してください。

1. 現在の開発環境を調査する。
2. ディレクトリ内の既存ファイルを確認する。
3. 最小アーキテクチャを設計する。
4. RustとTypeScriptの接続方式を決定する。
5. コーディング規約を文書化する。
6. AGENTS.mdを作成する。
7. フォーマッター設定を作成する。
8. 最小限のディレクトリ構成を作成する。
9. Rust Coreを実装する。
10. TypeScript SDKを実装する。
11. JSXランタイムを実装する。
12. ネイティブウィンドウを作成する。
13. Hello Velixを表示する。
14. カウンターアプリを実装する。
15. ビルドと動作確認を行う。
16. テストを実行する。
17. 初期ベンチマークを実行する。
18. READMEと設計ドキュメントを作成する。

最初のマイルストーンは、
RustとTypeScriptが接続された、
実際に動作するカウンターアプリです。

次のマイルストーンは、
CSS、Velix CLI、ホットリロードです。

その後、iOSシミュレーターやWebブラウザを
ワンコマンドで起動できる開発環境へ拡張してください。

既存フレームワークによる見た目だけのモックを
完成品として扱ってはいけません。

小さく、安全で、理解しやすく、
高速に動作するVelixを構築してください。