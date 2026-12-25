# 新しいアプリを作る (create-ruvo)

npm に公開した後は、次のどちらかでアプリを作れるようにします。中身は `ruvo create my-app` と同じです。

```sh
bun create ruvo my-app
npm create ruvo my-app
```

**今はまだ公開していません。** Ruvo をクローンして次を実行すると、`ruvo` コマンドが使えるようになります。

```sh
node scripts/install.ts
```

その後は、空のフォルダーで `ruvo init`、または新しいフォルダーを作る `ruvo create my-app` を実行します。

CLI 本体は `RUVO_BIN`、次に PATH の `ruvo` の順で探します。フォルダーの構成と公開の準備は [packages/README.md](../../packages/README.md) にあります。
