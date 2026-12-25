# @ruvodev/cli

Ruvo の `ruvo` コマンドです。

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo dev web
```

`ruvo init` は依存をインストールしません。最初の `ruvo dev`、`build`、`check` などが自動で入れます（`npm install` でも入ります）。

macOS（Apple Silicon、Intel）、Linux（x64、arm64）、Windows（x64、arm64）で使えます。
iOS と macOS のアプリは Mac で、Linux と Windows のアプリはそれぞれの OS でビルドします。
`ruvo dev` と `ruvo build` は Rust（rustup）で手元の PC 向けにビルドします。使うソースは `@ruvodev/source` として一緒に入ります。
