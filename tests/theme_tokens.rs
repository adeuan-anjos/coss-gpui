//! Os tokens do tema (`Theme::dark()` e `Theme::light()`) para a lei do design
//! (`tools/parity/design-rules.mjs`): "cores só do tema" precisa do tema
//! inteiro, e não só das cores que as páginas medidas do site usam (a Sidebar
//! não tem página medida). Grava `tools/parity/theme-tokens.json` (versionado,
//! lido também pelo Zapzap na cópia da tag) e reprova se ele estiver velho.
//! `COSS_THEME_TOKENS_WRITE=1 cargo test --test theme_tokens` regrava.

use coss_gpui::Theme;

#[test]
fn theme_tokens_are_current() {
    let json = format!(
        "{{\n  \"_comment\": \"Tokens do tema (Debug de Theme::dark() e Theme::light()), para a lei do design. Gerado por tests/theme_tokens.rs.\",\n  \"dark\": {:?},\n  \"light\": {:?}\n}}\n",
        format!("{:?}", Theme::dark()),
        format!("{:?}", Theme::light())
    );
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/parity/theme-tokens.json");
    if std::env::var("COSS_THEME_TOKENS_WRITE").as_deref() == Ok("1") {
        std::fs::write(&path, &json).expect("gravar os tokens");
        return;
    }
    let current = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert_eq!(
        current, json,
        "tools/parity/theme-tokens.json está velho: COSS_THEME_TOKENS_WRITE=1 cargo test --test theme_tokens"
    );
}
