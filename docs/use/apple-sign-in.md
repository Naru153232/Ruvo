# Apple でサインイン

`AppleSignInButton` は Apple の標準のボタンを表示し、押すとサインインの画面を開きます。

```tsx
import { Text } from "ruvo";
import { AppleSignInButton } from "ruvo/apple-sign-in";
import type { AppleCredential } from "ruvo/apple-sign-in";

export type Props = { nonce: string; send(credential: AppleCredential): void };

export default function SignIn({ nonce, send }: Props) {
	return (
		<AppleSignInButton
			scopes={["email", "fullName"]}
			nonce={nonce}
			onSignIn={send}
			onError={(error) => console.log(error.code)}
			fallback={<Text>この環境では Apple でサインインを使えません</Text>}
		/>
	);
}
```

| 属性 | 意味 |
|---|---|
| `scopes` | 求める項目。`"email"` `"fullName"` |
| `nonce` | サーバーが作った一度だけ使う値。`identityToken` にそのまま入ります |
| `type` | ボタンの文字。`"signIn"` `"continue"` `"signUp"` |
| `variant` | `"auto"` `"black"` `"white"` `"outline"`。`"auto"` は OS の配色に合わせます |
| `radius` `disabled` | 角の丸みと、押せない状態 |
| `onSignIn(credential)` `onError` | 結果と失敗。利用者がやめたときの `code` は `cancelled` |
| `fallback` | 使えない環境で表示するもの。`isAppleSignInAvailable()` で分かります |

高さを省くと 44px です。ボタンの文字と読み上げの名前は OS が端末の言語で付けます。

自分のボタンから開くときは、押下の処理の中で最初の `await` より前に `signInWithApple({ scopes, nonce })` を呼びます。

## 結果はサーバーで検証する

`credential` は `user` `identityToken` `authorizationCode` `email` `fullName` を持ちます。

- **アプリが受け取った `user` だけでログインさせないでください。** `identityToken` をサーバーに送り、Apple の公開鍵で署名を確かめ、発行元 `https://appleid.apple.com`、宛先 (アプリの ID)、期限、`nonce` を照合します。
- `email` と `fullName` は初回だけ届きます。受け取ったらすぐにサーバーに保存します。
- `authorizationCode` は短い時間だけ使えます。トークンとの交換はサーバーで行い、交換に使う鍵をアプリに入れないでください。
- 起動のたびに `appleCredentialState(user)` を呼び、`revoked` ならログアウトします。`user` は[機密情報の保存](secure-storage.md)に置きます。

## 保存した利用者の状態を確認する

`appleCredentialState(user)` は[Apple の照会](https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidprovider/getcredentialstate%28foruserid%3Acompletion%3A%29)に成功した場合だけ、`authorized`、`revoked`、`notFound`、`transferred` のいずれかを返します。

通信障害などで OS がエラーを返した場合は、`DeviceError` の `code` が `"io"` になり、Promise が失敗します。資格の有効性は未確認のままです。この失敗だけで保存済みの利用者情報を削除せず、通信の復帰後などに再照会してください。自動での再試行は行いません。

## 権限を付ける

1. Apple の開発者サイトで、アプリの App ID の「Sign in with Apple」を有効にします。
2. その App ID のプロビジョニングプロファイルを作り直して、ダウンロードします。
3. [リリースの手順](release.md) のとおり、そのプロファイルで署名します。

署名の権限 `com.apple.developer.applesignin` はプロファイルから入ります。ボタンを使うのにプロファイルに権限がないと、`ruvo build ios --release` は理由を示して止まります。

## 使える環境

iOS の `ruvo build ios` で作ったアプリだけで使えます。権限が要るので、`ruvo dev ios` の開発用アプリでは `fallback` を表示します。`--release` を付けないシミュレーター向けのアプリには権限が付かないため、サインインは実機で確かめてください。ほかの OS と Web は `fallback` です。

Swift はコンパイルしておらず、実際のサインインと画面は未確認です。
