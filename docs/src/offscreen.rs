//! `COSS_DOCS_OFFSCREEN`: abre a janela de testes fora da área visível dos
//! monitores, sem pegar o foco e sem botão na barra de tarefas, para os
//! roteiros de `tools/parity` não aparecerem na frente de quem está usando o
//! computador. O Windows continua desenhando a janela, e `PrintWindow`
//! captura normalmente; minimizada, ela pararia de desenhar.

/// Título único da janela de testes, para achá-la sem confundir com outra
/// instância da documentação aberta pela pessoa.
pub fn title() -> Option<String> {
    std::env::var_os("COSS_DOCS_OFFSCREEN")
        .map(|_| format!("coss-gpui-test-{}", std::process::id()))
}

/// Move a janela para fora da tela, tira da barra de tarefas e a mostra sem
/// ativar, antes do primeiro quadro.
#[cfg(windows)]
pub fn park(title: &str) {
    use std::ffi::c_void;

    type Hwnd = *mut c_void;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
        fn GetSystemMetrics(index: i32) -> i32;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
        fn SetWindowPos(
            hwnd: Hwnd,
            after: Hwnd,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
    }
    const SW_HIDE: i32 = 0;
    const SM_XVIRTUALSCREEN: i32 = 76;
    const SM_CXVIRTUALSCREEN: i32 = 78;
    const SM_YVIRTUALSCREEN: i32 = 77;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: isize = 0x80;
    const WS_EX_APPWINDOW: isize = 0x40000;
    const SWP_NOSIZE: u32 = 0x1;
    const SWP_NOACTIVATE: u32 = 0x10;
    const SWP_SHOWWINDOW: u32 = 0x40;
    const HWND_BOTTOM: Hwnd = 1 as Hwnd;

    let wide: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    // SAFETY: chamadas Win32 sobre a janela deste processo, com o título
    // terminado em zero; nenhum ponteiro sobrevive às chamadas.
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
        if hwnd.is_null() {
            eprintln!("offscreen: janela não encontrada");
            return;
        }
        // Esconde para trocar o estilo: a barra de tarefas só relê o estilo
        // de uma janela quando ela aparece de novo.
        ShowWindow(hwnd, SW_HIDE);
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            (style | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW,
        );
        // Logo à direita da área de todos os monitores.
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN) + 64;
        let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        SetWindowPos(
            hwnd,
            HWND_BOTTOM,
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

#[cfg(not(windows))]
pub fn park(_title: &str) {}
