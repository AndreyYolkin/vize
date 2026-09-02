use tower_lsp::lsp_types::{Diagnostic, NumberOrString, Url};

use super::DiagnosticService;
use crate::server::ServerState;

#[test]
fn collect_lints_configured_project_local_rule_options() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(
        dir.path().join("vize.config.json"),
        r##"{
            "lsp": { "lint": true },
            "linter": {
                "preset": "incremental",
                "ruleOptions": {
                    "script/no-restricted-members": {
                        "members": [
                            {
                                "object": "window",
                                "property": "localStorage",
                                "message": "Use appStorage."
                            }
                        ]
                    },
                    "musea/prefer-design-tokens": {
                        "tokens": [
                            {
                                "path": "color.primary",
                                "value": "#3b82f6"
                            }
                        ]
                    }
                }
            }
        }"##,
    )
    .unwrap();

    let state = ServerState::new();
    state.load_lsp_config(dir.path());

    let app_uri = Url::from_file_path(dir.path().join("src/App.vue")).unwrap();
    let app_source = r#"<script setup lang="ts">
window.localStorage.getItem("token")
</script>
<template><main></main></template>
"#;
    state.documents.open(
        app_uri.clone(),
        app_source.to_string(),
        1,
        "vue".to_string(),
    );

    let art_uri = Url::from_file_path(dir.path().join("src/Button.art.vue")).unwrap();
    let art_source = r##"<art title="Button" component="./Button.vue">
  <variant name="default"><button class="button">Save</button></variant>
</art>

<style scoped>
.button {
  background: #3b82f6;
}
</style>
"##;
    state.documents.open(
        art_uri.clone(),
        art_source.to_string(),
        1,
        "vue".to_string(),
    );

    let app_codes = diagnostic_codes(&DiagnosticService::collect_lint_only(&state, &app_uri));
    let art_codes = diagnostic_codes(&DiagnosticService::collect_lint_only(&state, &art_uri));

    assert_eq!(
        app_codes,
        ["script/no-restricted-members"],
        "configured restricted members must run through the LSP lint path"
    );
    assert_eq!(
        art_codes,
        ["musea/prefer-design-tokens"],
        "configured Musea design tokens must run through the Art LSP lint path"
    );
}

fn diagnostic_codes(diagnostics: &[Diagnostic]) -> Vec<String> {
    diagnostics
        .iter()
        .filter_map(|diagnostic| match diagnostic.code.as_ref() {
            Some(NumberOrString::String(code)) => Some(code.clone()),
            _ => None,
        })
        .collect()
}
