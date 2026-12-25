# 新しいアプリを作る (create-ruvo)

`create-ruvo` を公開した後は、次のどちらかでもアプリを作れるようにします。中身は `ruvo init my-app` と同じです。

```sh
bun create ruvo my-app
npm create ruvo my-app
```

**`create-ruvo` はまだ公開していません。** 今は CLI を入れてから `ruvo init` を使います。

```sh
npm install -g @ruvodev/cli
ruvo init my-app
```

`ruvo init my-app` はフォルダーを作って初期化します。名前を省くと今いるフォルダーに作ります。依存は最初の `ruvo dev` などで自動的に入ります。クローンから入れる場合は `node scripts/install.ts` を実行します。

CLI 本体は `RUVO_BIN`、次に PATH の `ruvo` の順で探します。フォルダーの構成と公開の準備は [packages/README.md](../../packages/README.md) にあります。
