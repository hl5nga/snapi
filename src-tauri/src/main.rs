// 릴리스 빌드에서 콘솔 창을 숨긴다 (Windows).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    snaptranslate_lib::run()
}
