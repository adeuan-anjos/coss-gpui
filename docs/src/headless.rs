//! Portão sem janela da documentação (`coss_gpui::headless`): todos os
//! roteiros de `gate.rs` num `TestAppContext` do GPUI, com o relógio simulado
//! e o texto do DirectWrite, vários ao mesmo tempo. Os passos que medem
//! pixels (`ink`) ficam com o portão de janela.
//!
//! Rodar pelo portão: `tools/parity/extension-gate.ps1 -Changed` (só o que o
//! diff afeta) ou completo; à mão:
//! `cargo test -p coss-gpui-docs headless_gate -- --ignored --nocapture`
//! (`GATE_SCENARIOS=a,b` escolhe; `GATE_JOBS` linhas de execução).

use std::path::Path;
use std::rc::Rc;

use coss_gpui::headless::{Host, Scenario, run_all, selection, write};
use coss_gpui::kit::{AppContext as _, px, size};
use gpui::TestAppContext;

#[gpui_kit::test]
#[ignore = "portão sem janela: tools/parity/extension-gate.ps1"]
fn headless_gate(_cx: &mut TestAppContext) {
    let all: Vec<Scenario> = crate::gate::scenarios()
        .iter()
        .map(|s| Scenario {
            name: s.name.clone(),
            script: s.script.clone(),
            vars: crate::gate::vars(s),
        })
        .collect();
    let (list, jobs) = selection(all);
    let runs = run_all(&list, jobs, || Host {
        init: Rc::new(|_| {}),
        build: Rc::new(|_reveal, window, cx| {
            cx.new(|cx| crate::app::DocsApp::new(window, cx)).into()
        }),
        size: size(px(1440.), px(900.)),
    });
    // Na pasta `target` do repositório (o teste roda dentro de `docs/`).
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/gate/headless-docs");
    write(&dir, &runs).expect("gravar o resultado");
    let mut failed = Vec::new();
    for run in &runs {
        println!(
            "headless {}: {:.1} s ({:.1} s simulados){}",
            run.name,
            run.wall.as_secs_f32(),
            run.simulated.as_secs_f32(),
            if run.timed_out {
                " — prazo estourado"
            } else {
                ""
            }
        );
        for line in run.failures() {
            println!("  {line}");
            failed.push(format!("{}: {line}", run.name));
        }
        if run.timed_out {
            failed.push(format!("{}: prazo estourado", run.name));
        }
    }
    assert!(failed.is_empty(), "{} falha(s)", failed.len());
}
