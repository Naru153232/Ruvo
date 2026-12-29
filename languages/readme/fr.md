# Ruvo

[English](../../README.md) · [日本語](ja.md) · [简体中文](zh-Hans.md) · [繁體中文](zh-Hant.md) · [한국어](ko.md) · [Español](es.md) · **Français** · [Deutsch](de.md) · [Português](pt.md) · [Русский](ru.md) · [Italiano](it.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Türkçe](tr.md) · [العربية](ar.md)

Ruvo est un framework qui exécute les mêmes écrans, écrits en TypeScript, TSX et CSS, sur iOS, Android, macOS, Windows, Linux et le web. La série 0.1 est une version préliminaire.

- Mettez en forme avec CSS, y compris Flexbox, Grid, les animations et `@media`.
- L'ordre de rendu, la mise en page, les commandes de dessin et la détection des zones touchées sont calculés par un moteur Rust commun à tous les systèmes d'exploitation.
- L'exécution d'une application ne nécessite aucune dépendance npm à l'exécution.

## Créer une application

- Node.js 22.18 ou version ultérieure (avec npm)
- [rustup](https://rustup.rs). `ruvo dev` et `ruvo build` compilent des sources Rust pour votre ordinateur.
- Les applications iOS et macOS nécessitent un Mac avec Xcode. Les applications Linux et Windows nécessitent le système d'exploitation correspondant.

```sh
npm install -g @ruvodev/cli
ruvo init my-app
cd my-app
ruvo check
ruvo dev web
```

Modifiez et enregistrez `src/App.tsx` pour voir vos changements. Définissez `RUVO_NO_UPDATE=1` pour désactiver les mises à jour automatiques de la CLI.

## Installer depuis les sources

```sh
git clone https://github.com/Naru153232/Ruvo.git
cd Ruvo
node scripts/install.ts
```

`ruvo doctor` détecte les outils manquants et les installe après vous avoir demandé l'autorisation. Voir [Configuration des outils](../../docs/use/tool-install.md).

## Compteur · macOS

```sh
npm ci --prefix packages/ruvo
cargo install --locked --path crates/ruvo-cli
ruvo doctor macos
ruvo check --root examples/counter
ruvo dev macos --root examples/counter
```

[App.tsx](../../examples/counter/src/App.tsx) · [App.css](../../examples/counter/src/App.css) · [＋ / − / リセット](../../docs/tutorials/counter.md)

## Exécuter sur d'autres appareils

```sh
rustup target add wasm32-unknown-unknown
ruvo devices
ruvo dev macos ios android web --root examples/counter
```

[Configuration des outils](../../docs/getting-started/README.md) · [Plateformes prises en charge](../../docs/platform-support.md)

## Vérifier et compiler

```sh
ruvo test --root examples/counter --press ＋ --press ＋ --expect 2
ruvo test --root examples/counter --press − --press リセット --expect 0 --snapshot reset.png
ruvo build web --root examples/counter
ruvo build macos --optimize size --root examples/counter
```

`build` écrit dans `dist/<target>` une sortie qui ne dépend pas du serveur de développement. Pour les fichiers destinés aux stores d'applications, voir [Publication sur les stores](../../docs/use/release.md).

## Exemples

| Fonctionnalités | CLI |
| --- | --- |
| [Animation](../../examples/motion/) | `ruvo dev macos --root examples/motion` |
| [Gestes](../../examples/touch/src/App.tsx) | `ruvo dev ios android --root examples/touch` |
| [Navigation](../../docs/api/router.md) | `ruvo dev web --root examples/navigation` |
| [Thèmes](../../docs/api/storage.md) | `ruvo dev macos --root examples/preferences` |
| [Copie et retour haptique](../../docs/api/device.md) | `ruvo dev macos --root examples/device` |
| [Appareil photo](../../docs/api/camera.md) | `ruvo dev android web --root examples/camera` |
| [Position](../../docs/api/location.md) | `ruvo dev web --root examples/location` |

### [Notifications](../../docs/api/notifications.md)

```sh
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

## Docs

[Ruvo](https://ruvodev.com) · [Aide-mémoire](../../docs/ai-guide.md) · [Référence de l'API](../../docs/api/README.md) · [Prise en charge de CSS](../../docs/css-compatibility.md) · [CLI](../../docs/cli.md) · [Performance](../../docs/performance.md) · [Notes de version](../../docs/changelog.md)
