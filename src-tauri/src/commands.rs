use tauri::State;

use crate::{database::{self, DatabaseState}, models::{DailySnapshot, Food, FoodInput, Meal, MealEntryInput, MealInput, ReplaceMealEntryFoodInput}};

fn connection(state: &DatabaseState) -> Result<std::sync::MutexGuard<'_, rusqlite::Connection>, String> {
    state.connection.lock().map_err(|_| "database: The local database is unavailable.".into())
}

#[tauri::command]
pub fn create_food(state: State<'_, DatabaseState>, input: FoodInput) -> Result<Food, String> { let db = connection(&state)?; database::foods::create(&db, input).map_err(Into::into) }
#[tauri::command]
pub fn update_food(state: State<'_, DatabaseState>, food_id: String, input: FoodInput) -> Result<Food, String> { let db = connection(&state)?; database::foods::update(&db, &food_id, input).map_err(Into::into) }
#[tauri::command]
pub fn get_food(state: State<'_, DatabaseState>, food_id: String) -> Result<Food, String> { let db = connection(&state)?; database::foods::get(&db, &food_id).map_err(Into::into) }
#[tauri::command]
pub fn archive_food(state: State<'_, DatabaseState>, food_id: String) -> Result<(), String> { let db = connection(&state)?; database::foods::archive(&db, &food_id).map_err(Into::into) }
#[tauri::command]
pub fn list_foods(state: State<'_, DatabaseState>) -> Result<Vec<Food>, String> { let db = connection(&state)?; database::foods::list(&db, None).map_err(Into::into) }
#[tauri::command]
pub fn search_foods(state: State<'_, DatabaseState>, query: String) -> Result<Vec<Food>, String> { let db = connection(&state)?; database::foods::list(&db, Some(&query)).map_err(Into::into) }
#[tauri::command]
pub fn create_meal(state: State<'_, DatabaseState>, input: MealInput) -> Result<String, String> { let db = connection(&state)?; database::meals::create(&db, input).map_err(Into::into) }
#[tauri::command]
pub fn get_meal(state: State<'_, DatabaseState>, meal_id: String) -> Result<Meal, String> { let db = connection(&state)?; database::meals::get(&db, &meal_id).map_err(Into::into) }
#[tauri::command]
pub fn list_meals_for_date(state: State<'_, DatabaseState>, meal_date: String) -> Result<Vec<Meal>, String> { let db = connection(&state)?; database::meals::list(&db, &meal_date).map_err(Into::into) }
#[tauri::command]
pub fn update_meal(state: State<'_, DatabaseState>, meal_id: String, input: MealInput) -> Result<(), String> { let db = connection(&state)?; database::meals::update(&db, &meal_id, input).map_err(Into::into) }
#[tauri::command]
pub fn delete_meal(state: State<'_, DatabaseState>, meal_id: String) -> Result<(), String> { let db = connection(&state)?; database::meals::delete(&db, &meal_id).map_err(Into::into) }
#[tauri::command]
pub fn add_meal_entry(state: State<'_, DatabaseState>, meal_id: String, input: MealEntryInput) -> Result<String, String> { let db = connection(&state)?; database::meals::add_entry(&db, &meal_id, input).map_err(Into::into) }
#[tauri::command]
pub fn update_meal_entry_quantity(state: State<'_, DatabaseState>, entry_id: String, consumed_grams_micros: i64) -> Result<(), String> { let db = connection(&state)?; database::meals::update_entry_quantity(&db, &entry_id, consumed_grams_micros).map_err(Into::into) }
#[tauri::command]
pub fn replace_meal_entry_food(state: State<'_, DatabaseState>, entry_id: String, input: ReplaceMealEntryFoodInput) -> Result<(), String> { let db = connection(&state)?; database::meals::replace_entry_food(&db, &entry_id, input).map_err(Into::into) }
#[tauri::command]
pub fn remove_meal_entry(state: State<'_, DatabaseState>, entry_id: String) -> Result<(), String> { let db = connection(&state)?; database::meals::remove_entry(&db, &entry_id).map_err(Into::into) }
#[tauri::command]
pub fn move_meal_entry(state: State<'_, DatabaseState>, entry_id: String, target_meal_id: String) -> Result<(), String> { let db = connection(&state)?; database::meals::move_entry(&db, &entry_id, &target_meal_id).map_err(Into::into) }
#[tauri::command]
pub fn get_daily_nutrition_snapshot(state: State<'_, DatabaseState>, meal_date: String) -> Result<DailySnapshot, String> { let db = connection(&state)?; database::snapshots::get(&db, &meal_date).map_err(Into::into) }
#[tauri::command]
pub fn get_nutrition_history(state: State<'_, DatabaseState>, start_date: String, end_date: String) -> Result<Vec<DailySnapshot>, String> { let db = connection(&state)?; database::snapshots::history(&db, &start_date, &end_date).map_err(Into::into) }
