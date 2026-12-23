//! The SDK, built into the compiler so that apps need no `node_modules` to run.

use std::path::Path;

use crate::{Module, script};

pub(crate) fn modules() -> Vec<Module> {
    [
        (
            "velix",
            "index.ts",
            include_str!("../../../packages/velix/src/index.ts"),
        ),
        (
            "velix/jsx-runtime",
            "jsx-runtime.ts",
            include_str!("../../../packages/velix/src/jsx-runtime.ts"),
        ),
    ]
    .into_iter()
    .map(|(id, file, source)| {
        // The SDK only imports itself by id, so no project root is needed.
        let compiled = script::compile(Path::new(""), file, source)
            .unwrap_or_else(|e| panic!("velix SDK {file}: {e:?}"));
        Module {
            id: id.to_string(),
            code: compiled.code,
            map: compiled.map,
        }
    })
    .collect()
}
