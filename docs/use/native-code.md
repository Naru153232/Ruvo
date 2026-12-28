# 自分でネイティブのコードを書く (Swift、Java、Kotlin、C++)

`src` の中に置いたネイティブのコードを、拡張子を付けずに import して TS から呼べます。設定の追加はいりません。型の宣言 (`名前.d.ts`) は `ruvo dev`、`check`、`build` が隣に作ります。

| 言語 | OS | 公開する書き方 |
|---|---|---|
| Swift | iOS、macOS | ファイル名と同じ型の `public` な関数か、ファイル直下の `public func` |
| Java | Android | ファイル名と同じクラスの `public` な関数 |
| Kotlin | Android | `private` でない `fun` |
| C++ | Windows、Linux | `RUVO_EXPORT` を付けた、クラスと名前空間の外の関数 |

同じ名前のファイルを言語ごとに置くと、TS の一つの書き方で全部の OS に対応できます。実装がない OS では、呼び出しが `DeviceError` の `unavailable` になります。

## 例

ファイル名と同じ名前を import して、`クラス名.関数名()` で呼びます。

```ts
// src/App.tsx から
import { Greeter } from "./native/Greeter";

const text = await Greeter.hello("Ruvo");
const stop = Greeter.onEvent<number>("tick", (count) => console.log(count));
```

`import { hello } from "./native/Greeter"` のように、関数を一つずつ import することもできます。

## 名前が重なるとき

- 呼び出しはファイル名と関数名の組で届くので、`Greeter.hello` と `Printer.hello` は別の関数です。
- ファイル名はアプリ全体で一つにしてください。別のフォルダーでも同じ名前はエラーになります。
- 関数にファイル名と同じ名前は付けられません。
- C++ の構造体と列挙型は、別のファイルでも同じ名前を使えません (エラーになります)。

```swift
// src/native/Greeter.swift
public final class Greeter {
	public func hello(_ name: String) async throws -> String {
		Ruvo.emit("tick", 1)
		return "Hello, \(name)"
	}
}
```

```java
// src/native/Greeter.java
import dev.ruvo.Ruvo;

public class Greeter {
	public String hello(String name) {
		Ruvo.emit(Greeter.class, "tick", 1);
		return "Hello, " + name;
	}
}
```

```cpp
// src/native/Greeter.cpp
#include <ruvo.h>
#include <string>

RUVO_EXPORT std::string hello(const std::string& name) {
	ruvo::emit("tick", 1);
	return "Hello, " + name;
}
```

`ruvo.h` は CLI がコンパイルのときに渡します。エディターの補完には、一度コンパイルした後の `.ruvo/native/include` を追加してください。

## 決まり

- ファイル名は、クラス名に使える 60 文字以内の英数字にします。
- どの呼び出しも Promise を返します。ネイティブ側のエラーと例外は `ruvo/native` の `NativeCodeError` になります。
- 引数は 64 KiB、戻り値は 4 MiB までです。引数は TS から省かずに渡します。
- 受け渡せる型は、真偽値、数、文字列、配列、文字列を鍵にする辞書、省略できる値と、任意の JSON (`Any`、`Object`、`ruvo::Json`) です。
- `onEvent` の名前は英数字と `_` だけ、64 文字までです。
- Swift はメインアクターで動きます。重い処理は `async` で別のスレッドに移してください。Java、Kotlin、C++ は画面とは別の一つのスレッドで、届いた順に動きます。
- `src` の中の、import していない同じ言語のファイルと jar (Java、Kotlin) も一緒にコンパイルします。
- 利用目的の説明などを Info.plist に足すときは、`ruvo.config.ts` の `infoPlist` に書きます。

## 構造体と列挙型

同じファイルに書いた型は、TS の型 (`interface` と文字列の一覧) になります。引数にも戻り値にも使えます。

| 言語 | 使える宣言 |
|---|---|
| Swift | `struct X: Codable`、`enum X: String, Codable` |
| Kotlin | `data class X(val ...)`、`enum class X` |
| Java | `record X(...)`、`enum X` |
| C++ | 公開の項目を持つ `struct X`、`enum class X` |

- 省略できる項目 (`String?`、`std::optional`) は、TS でも書かなくてかまいません。
- 項目の型が読めない宣言は対象外です。Swift は `any` になり、ほかの言語はエラーになります。
- C++ の型は `RUVO_EXPORT` の引数と戻り値で使えます。`ruvo::emit` には `ruvo::Json` を渡してください。
- 値を持つ Swift の `enum` は、型が付きません。`case blue = "bl"` は、TS でも `"bl"` です。`CodingKeys` で変えた名前も、TS の型に反映します。
- 数を整数の型で受け取る関数は、端数のある数と範囲を超える数をエラーにします。
- NaN、無限大、受け渡せない型の戻り値は、理由の付いた `NativeCodeError` になります。Swift の `Ruvo.emit` では、送らずに理由をログに残します。

## OS ごとに分けて書く

Swift の `#if os(iOS)` と C++ の `#ifdef _WIN32` の枝ごとに、同じ名前の関数を書けます。引数の数はそろえてください。

## 関数を引数に渡す

値を返さない関数の型は、TS の関数を受け取れます。受け取る値は一つまでです。

| 言語 | 引数の型 |
|---|---|
| Swift | `@escaping (Double) -> Void` |
| Kotlin | `(Double) -> Unit` |
| Java | `Runnable`、`java.util.function.Consumer<Double>` |
| C++ | `std::function<void(double)>` |

```ts
await download(url, (progress) => { percent.value = progress; });
```

コールバックが届くのは、呼び出しの Promise が終わるまでです。その後も続けて受け取るときは `onEvent` を使います。

## ネイティブの UI 部品を TSX で使う

ファイル名と同じ名前のクラスを部品にすると、TSX の部品として使えます (iOS、macOS、Android、Windows)。属性は `Props`、部品が送るイベントは `Events` という型で宣言します。`Events` の `change` は `onChange` になります。

```tsx
import { Slider } from "./native/Slider";

<Slider value={volume.value} onChange={(value) => { volume.value = value; }} style="height: 40px" />
```

```swift
// src/native/Slider.swift (iOS)
import UIKit

public final class Slider: NSObject, RuvoComponent {
	public struct Props: Decodable { let value: Double }
	public struct Events { let change: Double }

	private var events: RuvoEvents?

	public override init() { super.init() }

	public func makeView(_ events: RuvoEvents) -> UIView {
		let view = UISlider()

		self.events = events
		view.addTarget(self, action: #selector(changed(_:)), for: .valueChanged)
		return view
	}

	public func updateView(_ view: UIView, _ props: Props) {
		(view as? UISlider)?.value = Float(props.value)
	}

	@objc private func changed(_ view: UISlider) {
		events?.send("change", Double(view.value))
	}
}
```

```kotlin
// src/native/Slider.kt (Android)
import android.content.Context
import android.view.View
import android.widget.SeekBar
import dev.ruvo.NativeView

class Slider : NativeView<Slider.Props>() {
	data class Props(val value: Double)
	data class Events(val change: Double)

	override fun create(context: Context, events: NativeView.Events): View = SeekBar(context)
	override fun update(view: View, props: Props) { (view as SeekBar).progress = (props.value * 100).toInt() }
}
```

Windows は、C++ でクラスを書き、`RUVO_VIEW(クラス名)` を付けます。

```cpp
// src/native/Slider.cpp (Windows)
#include <ruvo.h>
#include <commctrl.h>
#pragma comment(lib, "comctl32.lib")

struct Slider {
	struct Props { double value; };
	struct Events { double change; };

	ruvo::Events events{nullptr, 0};

	HWND create(HWND parent, ruvo::Events sender) {
		events = sender;
		InitCommonControls();
		return CreateWindowExW(0, TRACKBAR_CLASSW, L"", WS_CHILD | WS_VISIBLE, 0, 0, 0, 0,
			parent, nullptr, GetModuleHandleW(nullptr), nullptr);
	}

	void update(HWND view, const Props& props) {
		SendMessageW(view, TBM_SETPOS, TRUE, static_cast<LPARAM>(props.value * 100));
	}

	void message(HWND view, UINT message, WPARAM, LPARAM) {
		if (message == WM_HSCROLL) {
			events.send("change", SendMessageW(view, TBM_GETPOS, 0, 0) / 100.0);
		}
	}
};

RUVO_VIEW(Slider)
```

- `ruvo::Events` は引数なしで作れないので、上のように `{nullptr, 0}` で始めます。
- `Props` だけをクラスの中に書きます。ほかの構造体と列挙型はクラスの外に書きます。
- Android の `create` の第二引数は `NativeView.Events` です。`events.send("change", 0.5)` で送ります。
- SwiftUI は、`UIHostingController` か `NSHostingView` に入れたビューを返し、`updateView` で `rootView` を入れ替えます。
- 大きさは CSS で指定します。指定しないと高さがなく、見えません。
- 同じ名前の Swift と Kotlin (または Java) を置くと、両方の OS で使えます。実装がない OS では何も表示しません。
- 子の要素は置けません。部品は描画面より手前に出るので、重なる固定の要素 (`Modal` など) があるときは隠れます。
- Jetpack Compose は使えません (Gradle の依存が必要なため)。Linux と Web の部品は未対応です。WinUI は使えません (Win32 のコントロールを使います)。

## 外部ライブラリを使う

`ruvo.config.ts` に書いたアプリだけが取得します。書かないアプリの道具、容量、ビルド時間は変わりません。

```ts
export default defineConfig({
	dependencies: {
		android: ["com.squareup.okhttp3:okhttp:4.12.0"],
		windows: { "nlohmann.json": "3.11.3" },
	},
});
```

- Android は Gradle (`gradle` が `PATH` にあること) で、依存の依存まで取得します。自分の Java か Kotlin を import しているアプリで使えます。
- リソースか `.so` を持つ aar (Jetpack Compose など) は、まだ使えません。aar の権限やマニフェストの項目は加えません。
- Windows は `nuget.exe` で取得し、ヘッダーと静的ライブラリを C++ に渡します。dll を持つパッケージは、まだ使えません。自分の C++ を import しているアプリで使えます。
- 取得した内容は `.ruvo/native` に保存し、一覧を変えるまで使い回します。

## 開発中の動き

ネイティブのコードを保存すると、そのアプリ専用の開発用ホストを作り直し、アプリを起動し直します (状態は最初からになります)。コンパイルに失敗したときは、前のアプリが動き続けます。結果は `.ruvo/native` に保存します。

## 必要な道具

| OS | 道具 |
|---|---|
| iOS、macOS | Xcode |
| Android | ホストを作るときと同じ JDK と SDK。Kotlin は `kotlinc` (`KOTLIN_HOME`、`PATH`、Android Studio の順に探す) |
| Windows | Visual Studio Build Tools の C++ (Rust の準備で入れるもの) |
| Linux | `g++` か `clang++` |

## 制限

- SwiftPM の依存は追加できません。Linux では C++ の追加のライブラリを指定できません。
- macOS は 12 以降です。iOS の実機向けは `ruvo build ios --release` で作ります。
- Android の開発用アプリは、後から権限を増やせません。配布版は、コードに書いた `Manifest.permission.名前` の権限を追加します。
- Kotlin の `suspend` は呼べます。終わるまで、画面とは別のスレッドで待ちます。
- Swift では `Bridge`、`Reply`、`Args`、`Arguments`、`Ruvo` という型名を使えません。

## Web のカスタム要素を TSX で使う

Web では、ブラウザのカスタム要素を TSX の部品にできます。TS の中で要素を登録してから `webElement` に名前を渡します。

```tsx
import { webElement } from "ruvo/native";

if (typeof customElements !== "undefined") {
	customElements.define("my-rating", class extends HTMLElement {
		set value(next: number) {
			this.textContent = "★".repeat(next);
			this.onclick = () => this.dispatchEvent(new CustomEvent("change", { detail: next + 1 }));
		}
	});
}

const Rating = webElement("my-rating", ["change"]);

<Rating value={stars.value} onChange={(next) => { stars.value = next; }} style="height: 32px" />
```

属性は要素のプロパティに渡り、`events` に書いたイベントの `detail` が `on...` に届きます。Web 以外では何も表示しません。
