use tauri::{AppHandle, State};

use crate::{database::{self, DatabaseState}, models::{AddMealEntryWithQuantityInput, AnalyticsSummary, DatabaseInfo, DailyNutritionDashboard, DailySnapshot, FoodDetail, FoodInput, FoodSummary, Goals, GoalsDashboard, GoalsInput, Meal, MealEntryInput, MealEntryPreview, MealInput, PreviewMealEntryQuantityInput, ReplaceMealEntryFoodInput, ServingQuantityInput, WeightEntry, WeightEntryInput}};

fn connection(state: &DatabaseState) -> Result<std::sync::MutexGuard<'_, rusqlite::Connection>, String> {
    state.connection.lock().map_err(|_| "database: The local database is unavailable.".into())
}

#[tauri::command]
pub fn create_food(state: State<'_, DatabaseState>, input: FoodInput) -> Result<FoodDetail, String> { let db = connection(&state)?; database::foods::create(&db, input).map_err(Into::into) }
#[tauri::command]
pub fn update_food(state: State<'_, DatabaseState>, food_id: String, input: FoodInput) -> Result<FoodDetail, String> { let db = connection(&state)?; database::foods::update(&db, &food_id, input).map_err(Into::into) }
#[tauri::command]
pub fn get_food(state: State<'_, DatabaseState>, food_id: String) -> Result<FoodDetail, String> { let db = connection(&state)?; database::foods::get(&db, &food_id).map_err(Into::into) }
#[tauri::command]
pub fn archive_food(state: State<'_, DatabaseState>, food_id: String) -> Result<(), String> { let db = connection(&state)?; database::foods::archive(&db, &food_id).map_err(Into::into) }
#[tauri::command]
pub fn list_foods(state: State<'_, DatabaseState>) -> Result<Vec<FoodSummary>, String> { let db = connection(&state)?; database::foods::list(&db, None).map_err(Into::into) }
#[tauri::command]
pub fn search_foods(state: State<'_, DatabaseState>, query: String) -> Result<Vec<FoodSummary>, String> { let db = connection(&state)?; database::foods::list(&db, Some(&query)).map_err(Into::into) }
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
pub fn add_meal_entry_with_quantity(state: State<'_, DatabaseState>, meal_id: String, input: AddMealEntryWithQuantityInput) -> Result<String, String> { let db = connection(&state)?; database::meals::add_entry_with_quantity(&db, &meal_id, input).map_err(Into::into) }
#[tauri::command]
pub fn preview_meal_entry_quantity(state: State<'_, DatabaseState>, input: PreviewMealEntryQuantityInput) -> Result<MealEntryPreview, String> { let db = connection(&state)?; database::meals::preview_entry_quantity(&db, input).map_err(Into::into) }
#[tauri::command]
pub fn update_meal_entry_quantity(state: State<'_, DatabaseState>, entry_id: String, consumed_grams_micros: i64) -> Result<(), String> { let db = connection(&state)?; database::meals::update_entry_quantity(&db, &entry_id, consumed_grams_micros).map_err(Into::into) }
#[tauri::command]
pub fn update_meal_entry_quantity_with_quantity(state: State<'_, DatabaseState>, entry_id: String, quantity: ServingQuantityInput) -> Result<(), String> { let db = connection(&state)?; database::meals::update_entry_quantity_with_quantity(&db, &entry_id, quantity).map_err(Into::into) }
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
#[tauri::command]
pub fn get_daily_nutrition_dashboard(state: State<'_, DatabaseState>, meal_date: String) -> Result<DailyNutritionDashboard, String> { let db = connection(&state)?; database::snapshots::dashboard(&db, &meal_date).map_err(Into::into) }
#[tauri::command]
pub fn list_weight_entries(state: State<'_, DatabaseState>) -> Result<Vec<WeightEntry>, String> { let db = connection(&state)?; database::tracking::list_weights(&db).map_err(Into::into) }
#[tauri::command]
pub fn save_weight_entry(state: State<'_, DatabaseState>, entry_id: Option<String>, input: WeightEntryInput) -> Result<WeightEntry, String> { let db = connection(&state)?; database::tracking::save_weight(&db, entry_id.as_deref(), input).map_err(Into::into) }
#[tauri::command]
pub fn delete_weight_entry(state: State<'_, DatabaseState>, entry_id: String) -> Result<(), String> { let db = connection(&state)?; database::tracking::delete_weight(&db, &entry_id).map_err(Into::into) }
#[tauri::command]
pub fn get_goals(state: State<'_, DatabaseState>) -> Result<Option<Goals>, String> { let db = connection(&state)?; database::tracking::get_goals(&db).map_err(Into::into) }
#[tauri::command]
pub fn save_goals(state: State<'_, DatabaseState>, input: GoalsInput) -> Result<Goals, String> { let db = connection(&state)?; database::tracking::save_goals(&db, input).map_err(Into::into) }
#[tauri::command]
pub fn get_goals_dashboard(state: State<'_, DatabaseState>, meal_date: String) -> Result<GoalsDashboard, String> { let db = connection(&state)?; database::tracking::goals_dashboard(&db, &meal_date).map_err(Into::into) }
#[tauri::command]
pub fn get_analytics(state: State<'_, DatabaseState>, start_date: String, end_date: String) -> Result<AnalyticsSummary, String> { let db = connection(&state)?; database::tracking::analytics(&db, &start_date, &end_date).map_err(Into::into) }
#[tauri::command]
pub fn get_database_info(app: AppHandle) -> Result<DatabaseInfo, String> { database::maintenance::info(&app).map_err(Into::into) }
#[tauri::command]
pub fn backup_database(state: State<'_, DatabaseState>, destination: String) -> Result<(), String> { database::maintenance::backup(&state, &destination).map_err(Into::into) }
#[tauri::command]
pub fn restore_database(app: AppHandle, state: State<'_, DatabaseState>, source: String) -> Result<String, String> { database::maintenance::restore(&app, &state, &source).map_err(Into::into) }
#[tauri::command]
pub fn export_data(state: State<'_, DatabaseState>, kind: String, destination: String) -> Result<(), String> { database::maintenance::export(&state, &kind, &destination).map_err(Into::into) }
#[tauri::command]
pub fn choose_save_path(app: AppHandle, filename: String, extension: String) -> Result<Option<String>, String> { use tauri_plugin_dialog::DialogExt; Ok(app.dialog().file().set_file_name(&filename).add_filter("FuelLog", &[&extension]).blocking_save_file().and_then(|file| file.into_path().ok()).map(|path| path.display().to_string())) }
#[tauri::command]
pub fn choose_restore_file(app: AppHandle) -> Result<Option<String>, String> { use tauri_plugin_dialog::DialogExt; Ok(app.dialog().file().add_filter("FuelLog backup", &["sqlite", "db"]).blocking_pick_file().and_then(|file| file.into_path().ok()).map(|path| path.display().to_string())) }
