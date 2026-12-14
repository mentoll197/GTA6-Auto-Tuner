// Скрывает консольное окно в релизной сборке под Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    gta6_auto_tuner_lib::run();
}
