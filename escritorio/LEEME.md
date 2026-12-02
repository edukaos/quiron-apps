# Tomi Pomodoro de escritorio (Windows)

App de Tauri: ventana transparente, sin bordes y siempre encima, del tamaño de la pantalla (sin la barra de tareas).
Carga Tomi desde `https://apps.quiron3d.com/pomodoro/?desk`, así **cada mejora que se publica en `pomodoro/` llega sola**
sin reinstalar. El modo escritorio de la página (`html.desk`) esconde la barra, deja a Tomi caminando sobre la barra de
tareas y muestra la píldora abajo a la derecha; con el mouse cerca se abre entera. La página deja pasar los clics salvo
sobre Tomi y la píldora. Ícono junto al reloj de Windows: clic para ocultar o mostrar; clic derecho para elegir "Siempre encima de las ventanas" (si se destilda, Tomi queda de fondo, sobre el escritorio) o salir.

## Armar el instalador (en Windows)

Requisitos una sola vez: Node, Rust (`rustup`, toolchain `stable-x86_64-pc-windows-msvc`) y las Build Tools de
Visual Studio con "Desarrollo para el escritorio con C++".

    cd escritorio
    npm install
    npm run iconos
    npm run armar

El instalador queda en `src-tauri/target/release/bundle/nsis/Tomi Pomodoro_<versión>_x64-setup.exe`.

Para probar contra la vista previa de una rama antes de publicar, armar con
`set TOMI_URL=https://<rama>.quiron-apps.pages.dev/pomodoro/?desk` (PowerShell: `$env:TOMI_URL="…"`).

Solo hace falta volver a armar el .exe si cambia algo de esta carpeta (la ventana, el ícono, los permisos).
