pub mod database;
pub mod models;
mod commands;

use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let connection = database::connection::initialize(app.handle())
                .map_err(|error| std::io::Error::other(error.message))?;
            app.manage(database::DatabaseState { connection: std::sync::Mutex::new(connection) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, commands::create_food, commands::update_food, commands::get_food, commands::archive_food, commands::list_foods, commands::search_foods, commands::create_meal, commands::get_meal, commands::list_meals_for_date, commands::update_meal, commands::delete_meal, commands::add_meal_entry, commands::update_meal_entry_quantity, commands::replace_meal_entry_food, commands::remove_meal_entry, commands::move_meal_entry, commands::get_daily_nutrition_snapshot, commands::get_nutrition_history])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
