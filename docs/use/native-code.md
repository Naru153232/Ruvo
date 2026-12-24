# 自分でネイティブのコードを書く (Swift、Java、Kotlin、C++)

`src` の中に置いたネイティブのコードを、拡張子を付けずに import して TS から呼べます。設定の追加はいりません。型の宣言 (`名前.d.ts`) は `velix dev`、`check`、`build` が隣に作ります。

| 言語 | OS | 公開する書き方 |
|---|---|---|
| Swift | iOS、macOS | ファイル名と同じ型の `public` な関数か、ファイル直下の `public func` |
| Java | Android | ファイル名と同じクラスの `public` な関数 |
| Kotlin | Android | `private` でない `fun` |
| C++ | Windows、Linux | `VELIX_EXPORT` を付けた、クラスと名前空間の外の関数 |

同じ名前のファイルを言語ごとに置くと、TS の一つの書き方で全部の OS に対応できます。実装がない OS では、呼び出しが `DeviceError` の `unavailable` になります。

## 例

```ts
// src/App.tsx から
import { hello, onEvent } from "./native/Greeter";

const text = await hello("Velix");
const stop = onEvent<number>("tick", (count) => console.log(count));
```

```swift
// src/native/Greeter.swift
public final class Greeter {
	public func hello(_ name: String) async throws -> String {
		Velix.emit("tick", 1)
		return "Hello, \(name)"
	}
}
```

```java
// src/native/Greeter.java
import dev.velix.Velix;

public class Greeter {
	public String hello(String name) {
		Velix.emit(Greeter.class, "tick", 1);
		return "Hello, " + name;
	}
}
```

```cpp
// src/native/Greeter.cpp
#include <velix.h>
#include <string>

VELIX_EXPORT std::string hello(const std::string& name) {
	velix::emit("tick", 1);
	return "Hello, " + name;
}
```

`velix.h` は CLI がコンパイルのときに渡します。エディターの補完には、一度コンパイルした後の `.velix/native/include` を追加してください。

## 決まり

- ファイル名は、クラス名に使える 60 文字以内の英数字にします。
- どの呼び出しも Promise を返します。ネイティブ側のエラーと例外は `velix/native` の `NativeCodeError` になります。
- 引数は 64 KiB、戻り値は 4 MiB までです。引数は TS から省かずに渡します。
- 受け渡せる型は、真偽値、数、文字列、配列、文字列を鍵にする辞書、省略できる値と、任意の JSON (`Any`、`Object`、`velix::Json`) です。
- `onEvent` の名前は英数字と `_` だけ、64 文字までです。
- Swift はメインアクターで動きます。重い処理は `async` で別のスレッドに移してください。Java、Kotlin、C++ は画面とは別の一つのスレッドで、届いた順に動きます。
- `src` の中の、import していない同じ言語のファイルと jar (Java、Kotlin) も一緒にコンパイルします。
- 利用目的の説明などを Info.plist に足すときは、`velix.config.ts` の `infoPlist` に書きます。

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
- C++ の型は `VELIX_EXPORT` の引数と戻り値で使えます。`velix::emit` には `velix::Json` を渡してください。
- 値を持つ Swift の `enum` は、型が付きません。

## 開発中の動き

ネイティブのコードを保存すると、そのアプリ専用の開発用ホストを作り直し、アプリを起動し直します (状態は最初からになります)。コンパイルに失敗したときは、前のアプリが動き続けます。結果は `.velix/native` に保存します。

## 必要な道具

| OS | 道具 |
|---|---|
| iOS、macOS | Xcode |
| Android | ホストを作るときと同じ JDK と SDK。Kotlin は `kotlinc` (`KOTLIN_HOME`、`PATH`、Android Studio の順に探す) |
| Windows | Visual Studio Build Tools の C++ (Rust の準備で入れるもの) |
| Linux | `g++` か `clang++` |

## 制限

- Gradle と SwiftPM の依存は追加できません。C++ の追加のライブラリは、Windows では `#pragma comment(lib, "...")` で指定できます。Linux では指定できません。
- macOS は 12 以降です。iOS の実機向けは `velix build ios --release` で作ります。
- Android の開発用アプリは、後から権限を増やせません。配布版は、コードに書いた `Manifest.permission.名前` の権限を追加します。
- Kotlin の `suspend` には対応していません。
- Swift では `Bridge`、`Reply`、`Args`、`Arguments`、`Velix` という型名を使えません。
- ビルド、テスト、どの OS での実行もまだしていません。
