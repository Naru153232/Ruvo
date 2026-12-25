# 新しいアプリを作る (create-velix)

npm に公開した後は、次のどちらかでアプリを作れるようにします。中身は `velix create my-app` と同じです。

```sh
bun create velix my-app
npm create velix my-app
```

**今はまだ公開していません。** Velix をクローンして次を実行すると、`velix` コマンドが使えるようになります。

```sh
node scripts/install.ts
```

その後は、空のフォルダーで `velix init`、または新しいフォルダーを作る `velix create my-app` を実行します。

CLI 本体は `VELIX_BIN`、次に PATH の `velix` の順で探します。フォルダーの構成と公開の準備は [packages/README.md](../../packages/README.md) にあります。
