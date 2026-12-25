# @ruvodev/cli

Ruvo の `ruvo` コマンドです。

```sh
npm install -g @ruvodev/cli
ruvo init my-app
```

macOS（Apple Silicon、Intel）、Linux（x64、arm64）、Windows（x64、arm64）で使えます。
iOS と macOS のアプリは Mac で、Linux と Windows のアプリはそれぞれの OS でビルドします。
`ruvo dev` と `ruvo build` には Ruvo のソースが必要で、このパッケージには含まれません。場所は `--source` か `RUVO_SOURCE` で指定します。
