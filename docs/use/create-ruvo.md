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

その後は `ruvo init my-app` でフォルダーを作って初期化します。名前を省くと今いるフォルダーに作ります。

CLI 本体は `RUVO_BIN`、次に PATH の `ruvo` の順で探します。フォルダーの構成と公開の準備は [packages/README.md](../../packages/README.md) にあります。
