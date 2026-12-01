use rusqlite::{params, Connection};
use crate::{models::{DailyNutritionDashboard, DailySnapshot, MacroNutrients, NutritionAmount}, database::meals};
use super::error::AppError;

pub fn rebuild(connection: &Connection, meal_date: &str) -> Result<(), AppError> {
    connection.execute("INSERT INTO daily_nutrition_snapshots (meal_date,calculated_at) VALUES (?1,strftime('%Y-%m-%dT%H:%M:%fZ','now')) ON CONFLICT(meal_date) DO UPDATE SET calculated_at=excluded.calculated_at", [meal_date]).map_err(AppError::database)?;
    connection.execute("DELETE FROM daily_nutrition_snapshot_nutrients WHERE meal_date=?1", [meal_date]).map_err(AppError::database)?;
    connection.execute("INSERT INTO daily_nutrition_snapshot_nutrients (meal_date,nutrient_id,amount_micros) SELECT ?1, men.nutrient_id, SUM(men.amount_micros) FROM meal_entry_nutrients men JOIN meal_entries me ON me.id=men.meal_entry_id JOIN meals m ON m.id=me.meal_id WHERE m.meal_date=?1 GROUP BY men.nutrient_id", [meal_date]).map_err(AppError::database)?;
    Ok(())
}
pub fn get(connection: &Connection, meal_date: &str) -> Result<DailySnapshot, AppError> {
    let mut statement = connection.prepare("SELECT n.code, d.amount_micros FROM daily_nutrition_snapshot_nutrients d JOIN nutrients n ON n.id=d.nutrient_id WHERE d.meal_date=?1 ORDER BY n.display_order").map_err(AppError::database)?;
    let rows = statement.query_map(params![meal_date], |r| Ok(NutritionAmount { code:r.get(0)?, amount_micros:r.get(1)? })).map_err(AppError::database)?;
    let mut nutrients = Vec::new(); for row in rows { nutrients.push(row.map_err(AppError::database)?); }
    Ok(DailySnapshot { meal_date: meal_date.into(), nutrients })
}
pub fn history(connection: &Connection, start: &str, end: &str) -> Result<Vec<DailySnapshot>, AppError> {
    if start.len() != 10 || end.len() != 10 || start > end { return Err(AppError::validation("A valid bounded date range is required.")); }
    let mut statement = connection.prepare("SELECT meal_date FROM daily_nutrition_snapshots WHERE meal_date BETWEEN ?1 AND ?2 ORDER BY meal_date").map_err(AppError::database)?;
    let rows = statement.query_map(params![start, end], |row| row.get::<_, String>(0)).map_err(AppError::database)?;
    let mut result = Vec::new(); for row in rows { result.push(get(connection, &row.map_err(AppError::database)?)?); } Ok(result)
}
pub fn dashboard(connection: &Connection, meal_date: &str) -> Result<DailyNutritionDashboard, AppError> {
    let snapshot = get(connection, meal_date)?;
    let mut totals = MacroNutrients { energy_kcal_micros: 0, protein_g_micros: 0, carbohydrate_g_micros: 0, fat_g_micros: 0 };
    for nutrient in snapshot.nutrients { match nutrient.code.as_str() { "energy_kcal" => totals.energy_kcal_micros = nutrient.amount_micros, "protein_g" => totals.protein_g_micros = nutrient.amount_micros, "carbohydrate_g" => totals.carbohydrate_g_micros = nutrient.amount_micros, "fat_g" => totals.fat_g_micros = nutrient.amount_micros, _ => {} } }
    Ok(DailyNutritionDashboard { meal_date: meal_date.into(), totals, meals: meals::list(connection, meal_date)? })
}
