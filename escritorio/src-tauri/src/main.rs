// Tomi Pomodoro de escritorio: una ventana transparente, sin bordes y siempre encima, del tamaño de la pantalla
// (sin la barra de tareas). Carga Tomi desde la web, así cada mejora publicada llega sola sin reinstalar.
// La página decide dónde se puede hacer clic (Tomi y la píldora); el resto de los clics pasa a lo que esté atrás.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder,
};

const URL: &str = match option_env!("TOMI_URL") {
    Some(u) => u,
    None => "https://apps.quiron3d.com/pomodoro/?desk",
};

// "Siempre encima" (por defecto) o "de fondo": Tomi queda detrás de las ventanas, sobre el escritorio.
// Se guarda en un archivo chiquito para que la elección se mantenga al volver a abrir.
fn setting_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("encima.txt"))
}
fn load_on_top(app: &AppHandle) -> bool {
    setting_path(app).and_then(|p| std::fs::read_to_string(p).ok()).map(|v| v.trim() != "0").unwrap_or(true)
}
fn apply_on_top(app: &AppHandle, on_top: bool) {
    if let Some(w) = app.get_webview_window("tomi") {
        if on_top {
            let _ = w.set_always_on_bottom(false);
            let _ = w.set_always_on_top(true);
        } else {
            let _ = w.set_always_on_top(false);
            let _ = w.set_always_on_bottom(true);
        }
    }
    if let Some(p) = setting_path(app) {
        if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
        let _ = std::fs::write(p, if on_top { "1" } else { "0" });
    }
}

fn toggle(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("tomi") {
        if w.is_visible().unwrap_or(false) {
            let _ = w.hide();
        } else {
            let _ = w.show();
        }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("tomi") {
                let _ = w.show();
            }
        }))
        .setup(|app| {
            let win = WebviewWindowBuilder::new(app, "tomi", WebviewUrl::External(URL.parse().unwrap()))
                .title("Tomi Pomodoro")
                .transparent(true)
                .decorations(false)
                .shadow(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .resizable(false)
                .visible(false)
                .build()?;
            if let Some(m) = win.primary_monitor()? {
                let wa = m.work_area();
                win.set_position(tauri::Position::Physical(wa.position))?;
                win.set_size(tauri::Size::Physical(wa.size))?;
            }
            let on_top = load_on_top(app.handle());
            apply_on_top(app.handle(), on_top);
            // Hasta que la página toma el control, los clics pasan de largo.
            let _ = win.set_ignore_cursor_events(true);
            win.show()?;

            let show = MenuItem::with_id(app, "toggle", "Mostrar u ocultar a Tomi", true, None::<&str>)?;
            let top = CheckMenuItem::with_id(app, "top", "Siempre encima de las ventanas", true, on_top, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &top, &quit])?;
            let top_item = top.clone();
            TrayIconBuilder::with_id("tomi")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Tomi Pomodoro")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, e| match e.id.as_ref() {
                    "quit" => app.exit(0),
                    "top" => apply_on_top(app, top_item.is_checked().unwrap_or(true)),
                    "toggle" => toggle(app),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        toggle(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("no se pudo abrir Tomi");
}
