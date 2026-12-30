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

/// Move a janela de teste para fora da tela, com a área cliente de `width` ×
/// `height` px lógicos, fora da barra de tarefas e sem ativar, logo depois de
/// o GPUI mostrá-la.
#[cfg(windows)]
pub fn park(title: &str, width: f32, height: f32) {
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
        fn GetDpiForWindow(hwnd: Hwnd) -> u32;
        fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    }
    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    const SW_SHOWNOACTIVATE: i32 = 4;
    const SW_HIDE: i32 = 0;
    const SM_XVIRTUALSCREEN: i32 = 76;
    const SM_CXVIRTUALSCREEN: i32 = 78;
    const SM_YVIRTUALSCREEN: i32 = 77;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: isize = 0x80;
    const WS_EX_APPWINDOW: isize = 0x40000;
    const SWP_NOACTIVATE: u32 = 0x10;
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
        // Escondida para trocar o estilo: a barra de tarefas só relê o estilo
        // de uma janela quando ela aparece.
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
        // O tamanho da área cliente pedido, mais a moldura, na escala da janela.
        // `GPUI_WINDOWS_SCALE_FACTOR` (o GPUI do fork): a escala fixa das
        // capturas, que a janela usa no lugar da do monitor.
        let scale = std::env::var("GPUI_WINDOWS_SCALE_FACTOR")
            .ok()
            .and_then(|v| v.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v > 0.)
            .unwrap_or(GetDpiForWindow(hwnd) as f32 / 96.);
        let (mut outer, mut inner) = (Rect::default(), Rect::default());
        GetWindowRect(hwnd, &mut outer);
        GetClientRect(hwnd, &mut inner);
        let frame_w = (outer.right - outer.left) - (inner.right - inner.left);
        let frame_h = (outer.bottom - outer.top) - (inner.bottom - inner.top);
        let w = (width * scale).round() as i32 + frame_w;
        let h = (height * scale).round() as i32 + frame_h;
        SetWindowPos(hwnd, HWND_BOTTOM, x, y, w, h, SWP_NOACTIVATE);
        // `ShowWindow` (e não `SWP_SHOWWINDOW`): o GPUI desenha a janela ao
        // receber o `WM_SHOWWINDOW`.
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

/// Desenha e apresenta um quadro agora, sem esperar o monitor, pelo caminho do
/// sistema (`WM_PAINT`): a medida de um quadro inteiro nas bancadas. Só fora de
/// um `update`, porque o quadro usa o App.
#[cfg(windows)]
pub fn repaint(title: &str) {
    use std::ffi::c_void;
    type Hwnd = *mut c_void;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
        fn RedrawWindow(hwnd: Hwnd, rect: *const c_void, region: Hwnd, flags: u32) -> i32;
    }
    const RDW_INVALIDATE: u32 = 0x1;
    const RDW_UPDATENOW: u32 = 0x100;
    thread_local! {
        static FOUND: std::cell::RefCell<(String, Hwnd)> =
            const { std::cell::RefCell::new((String::new(), std::ptr::null_mut())) };
    }
    // SAFETY: chamadas Win32 sobre a janela deste processo, na thread dela.
    unsafe {
        let hwnd = FOUND.with_borrow_mut(|(found, hwnd)| {
            if found != title || hwnd.is_null() {
                let wide: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
                *found = title.to_string();
                *hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
            }
            *hwnd
        });
        assert!(!hwnd.is_null(), "janela não encontrada: {title}");
        RedrawWindow(
            hwnd,
            std::ptr::null(),
            std::ptr::null_mut(),
            RDW_INVALIDATE | RDW_UPDATENOW,
        );
    }
}

#[cfg(not(windows))]
pub fn repaint(_title: &str) {}

#[cfg(not(windows))]
pub fn park(_title: &str, _width: f32, _height: f32) {}
