# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · **Português** · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo é um framework que executa as mesmas telas, escritas em TypeScript, TSX e CSS, no iOS, Android, macOS, Windows, Linux e web. A série 0.1 é uma versão inicial.

- Estilize com CSS, incluindo Flexbox, Grid, animações e `@media`.
- A ordem de renderização, o layout, os comandos de desenho e a detecção de toques são calculados por um motor em Rust compartilhado por todos os sistemas operacionais.
- Executar um app não exige nenhuma dependência npm em tempo de execução.

## Criar um app

- Node.js 22.18 ou posterior (com npm)
- [rustup](https://rustup.rs). `ruvo dev` e `ruvo build` compilam código-fonte Rust para o seu computador.
- Apps iOS e macOS precisam de um Mac com Xcode. Apps Linux e Windows precisam do respectivo sistema operacional.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

Edite e salve `src/App.tsx` para ver as mudanças. Defina `RUVO_NO_UPDATE=1` para desativar as atualizações automáticas da CLI.

## Instalar a partir do código-fonte

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` encontra as ferramentas ausentes e as instala depois de pedir permissão. Veja [Configuração de ferramentas](../../docs/use/tool-install.md).

## Contador · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## Executar em outros dispositivos

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[Configuração de ferramentas](../../docs/getting-started/README.md) · [Suporte por plataforma](../../docs/platform-support.md)

## Verificar e compilar

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` escreve em `dist/<target>` uma saída que não depende do servidor de desenvolvimento. Para os arquivos das lojas, veja [Publicação nas lojas](../../docs/use/release.md).

## Exemplos

| Recursos | CLI |
| --- | --- |
| [Animação](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [Gestos](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [Navegação](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [Temas](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [Copiar e resposta tátil](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [Câmera](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [Localização](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [Notificações](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## Docs

[Ruvo](https://ruvodev.com) · [Guia rápido](../../docs/ai-guide.md) · [Referência da API](../../docs/api/README.md) · [Suporte a CSS](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [Desempenho](../../docs/performance.md) · [Notas da versão](../../docs/changelog.md)
