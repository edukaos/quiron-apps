// Tomi Pomodoro de escritorio: una ventana transparente, sin bordes y siempre encima, del tamaño de la pantalla
// (sin la barra de tareas). Carga Tomi desde la web, así cada mejora publicada llega sola sin reinstalar.
// La página decide dónde se puede hacer clic (Tomi y la píldora); el resto de los clics pasa a lo que esté atrás.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder,
};

const URL: &str = match option_env!("TOMI_URL") {
    Some(u) => u,
    None => "https://apps.quiron3d.com/pomodoro/?desk",
};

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
            // Hasta que la página toma el control, los clics pasan de largo.
            let _ = win.set_ignore_cursor_events(true);
            win.show()?;

            let show = MenuItem::with_id(app, "toggle", "Mostrar u ocultar a Tomi", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            TrayIconBuilder::with_id("tomi")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Tomi Pomodoro")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "quit" => app.exit(0),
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
