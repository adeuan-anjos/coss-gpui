//! Portão sem janela da documentação (`coss_gpui::headless`): todos os
//! roteiros de `gate.rs` num `TestAppContext` do GPUI, com o relógio simulado
//! e o texto do DirectWrite, vários ao mesmo tempo. Os passos que medem
//! pixels (`ink`) ficam com o portão de janela.
//!
//! Rodar pelo portão: `tools/dev.ps1 quick` (só o que o
//! diff afeta) ou completo; à mão:
//! `cargo test -p coss-gpui-docs headless_gate -- --ignored --nocapture`
//! (`GATE_SCENARIOS=a,b` escolhe; `GATE_JOBS` linhas de execução).

use std::path::Path;
use std::rc::Rc;

use coss_gpui::headless::{Host, Scenario, run_all, selection, write};
use coss_gpui::kit::{AppContext as _, px, size};
use gpui::TestAppContext;

/// A documentação no laço sem janela: o exemplo do `reset ID` à vista (a
/// cena corta o que fica fora da tela) e o foco por ponto (`focus X Y`).
fn docs_host() -> Host {
    Host {
        init: Rc::new(|_| coss_gpui::headless::set_focus_at(crate::script::focus_at())),
        build: Rc::new(|reveal, window, cx| {
            crate::script::set_reveal(reveal);
            cx.new(|cx| crate::app::DocsApp::new(window, cx)).into()
        }),
        size: size(px(1440.), px(900.)),
    }
}

/// A comparação numérica com o site do coss (`tools/parity/numbers.mjs`):
/// roda os roteiros de `NUMBERS_SCENARIOS` (um por linha: nome, página, tema,
/// passos, separados por tabulação) e grava a saída em `NUMBERS_OUT`.
#[gpui_kit::test]
#[ignore = "comparação numérica: tools/parity/numbers.mjs"]
fn numbers_scenes(_cx: &mut TestAppContext) {
    let file = std::env::var("NUMBERS_SCENARIOS").expect("NUMBERS_SCENARIOS");
    let out = std::env::var("NUMBERS_OUT").expect("NUMBERS_OUT");
    let text = std::fs::read_to_string(&file).expect("ler os roteiros");
    let list: Vec<Scenario> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let f: Vec<&str> = line.splitn(4, '\t').collect();
            Scenario {
                name: f[0].into(),
                script: f.get(3).copied().unwrap_or("").into(),
                vars: vec![
                    (
                        "COSS_DOCS_PAGE".into(),
                        f.get(1).copied().unwrap_or("").into(),
                    ),
                    (
                        "COSS_DOCS_THEME".into(),
                        f.get(2).copied().unwrap_or("dark").into(),
                    ),
                ],
            }
        })
        .collect();
    let jobs = std::env::var("GATE_JOBS")
        .ok()
        .and_then(|j| j.parse().ok())
        .unwrap_or(8);
    let runs = run_all(&list, jobs, docs_host);
    write(Path::new(&out), &runs).expect("gravar o resultado");
}

/// A lista dos roteiros (`gate::listing`) gravada em `GATE_LIST_OUT`, para o
/// teste de um componente (`tools/gate/component.mjs`) escolher os dele sem
/// compilar o executável da documentação à parte.
#[test]
#[ignore = "lista dos roteiros: tools/gate/component.mjs"]
fn gate_listing() {
    let out = std::env::var("GATE_LIST_OUT").expect("GATE_LIST_OUT");
    std::fs::write(out, crate::gate::listing()).expect("gravar a lista");
}

#[gpui_kit::test]
#[ignore = "portão sem janela: tools/gate/gate.ps1"]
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
    let runs = run_all(&list, jobs, docs_host);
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
