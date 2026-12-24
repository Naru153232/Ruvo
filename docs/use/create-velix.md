# 新しいアプリを作る (create-velix)

npm に公開した後は、次のどちらかでアプリを作れるようにします。中身は `velix create my-app` と同じです。

```sh
bun create velix my-app
npm create velix my-app
```

**今はまだ公開していません。** Velix のリポジトリでは次のように試します。

```sh
cargo install --locked --path crates/velix-cli
node packages/create-velix/bin/create-velix.mjs my-app
```

CLI 本体は `VELIX_BIN`、次に PATH の `velix` の順で探します。フォルダーの構成と公開の準備は [packages/README.md](../../packages/README.md) にあります。
