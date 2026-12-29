# native-stack

React Navigation の native-stack と同じ書き方で、画面をアプリの一番上にまとめ、どの画面からも名前で移動します。

```tsx
import { Button, Text, View } from "ruvo";
import { createNativeStackNavigator, useNavigation } from "ruvo/native-stack";
import type { NativeStackScreenProps } from "ruvo/native-stack";

type Screens = {
	Home: undefined;
	Detail: { id: string };
};

const Stack = createNativeStackNavigator<Screens>();

/** 一覧。 */
function Home() {
	const navigation = useNavigation<Screens>();

	return <Button onPress={() => navigation.navigate("Detail", { id: "a" })}>開く</Button>;
}

/** 渡した引数は `route.params` で受け取る。 */
function Detail({ route }: NativeStackScreenProps<Screens, "Detail">) {
	return <View><Text>{route.params.id}</Text></View>;
}

export default function App() {
	return (
		<Stack.Navigator initialRouteName="Home" screenOptions={{ animation: "slide_from_right" }}>
			<Stack.Screen name="Home" component={Home} options={{ title: "一覧" }} />
			<Stack.Screen name="Detail" component={Detail} options={{ animation: "fade" }} />
		</Stack.Navigator>
	);
}
```

下のタブを最初の画面の `component` にすると、開いた画面はタブの上に重なります。その画面の見出しは `headerShown: false` で隠せます。

戻ると前の画面がそのまま出るので、スクロール位置や入力中の値は残ります。`replace` は前の画面を作り直します。

## `navigation`

画面の `props.navigation`、`useNavigation()`、部品の外で使う `navigation` は同じ操作を持ちます。

| 操作 | 結果 |
|---|---|
| `navigate(name, params)` | その画面へ移る。表示中の名前なら引数を入れ替える |
| `push(name, params)` | 同じ名前でも画面を積む |
| `replace(name, params)` | 表示中の画面を入れ替える |
| `goBack()`、`popToTop()` | 一つ戻る、最初の画面まで戻る |
| `canGoBack()` | 戻れるか |
| `setOptions(options)` | 表示中の画面の指定を変える。画面の中で、`useEffect` や操作から呼ぶ |

引数は JSON にできる値にします。

## `options` と `screenOptions`

| 項目 | 意味 |
|---|---|
| `title`、`headerTitle` | 見出し。省略すると画面の名前 |
| `headerShown` | `false` で見出しを隠す |
| `headerLeft`、`headerRight` | 左右に置くものを作る関数 |
| `headerBackVisible`、`headerBackTitle` | 戻るボタンを出すか、添える文字 |
| `headerTintColor`、`headerStyle`、`headerTitleStyle`、`contentStyle` | 色とスタイル |
| `presentation` | `"modal"` で下から重ねる |
| `animation`、`animationDuration` | [画面の出し方](screen-animation.md) |
| `gestureEnabled` | 端から指を動かして戻れるか。省略すると iOS だけ |

`presentation`、`animation`、`animationDuration`、`gestureEnabled` は、関数ではなくオブジェクトで指定します。

`Stack.Screen` には `initialParams` と、URL で使う `path` (`/books/:id` など) も指定できます。

## 注意

`Navigator` は中で `Router` を使うので、アプリに一つだけ置き、ほかの `Router` と一緒には使えません。
見出しは Ruvo が描きます。iOS の UINavigationBar ではありません。
