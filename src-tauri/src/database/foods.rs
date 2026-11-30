use rusqlite::{params, Connection, OptionalExtension};
use crate::models::{Food, FoodInput, NutrientInput, Serving};
use super::error::AppError;

fn id(connection: &Connection) -> Result<String, AppError> { connection.query_row("SELECT lower(hex(randomblob(16)))", [], |row| row.get(0)).map_err(AppError::database) }
fn valid_food(input: &FoodInput) -> Result<(), AppError> {
    if input.name.trim().is_empty() { return Err(AppError::validation("Food name is required.")); }
    if !matches!(input.source.as_str(), "manual" | "imported" | "custom") { return Err(AppError::validation("Food source must be manual, imported, or custom.")); }
    if input.nutrients.iter().any(|n| n.amount_per_100g_micros < 0) || input.servings.iter().any(|s| s.label.trim().is_empty() || s.grams_per_serving_micros <= 0) { return Err(AppError::validation("Nutrient and serving values must be valid positive amounts.")); }
    Ok(())
}
pub fn create(connection: &Connection, input: FoodInput) -> Result<Food, AppError> {
    valid_food(&input)?;
    let tx = connection.unchecked_transaction().map_err(AppError::database)?;
    let food_id = id(&tx)?;
    tx.execute("INSERT INTO foods (id,name,brand,barcode,source,source_provider,source_external_id,source_url,notes,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,strftime('%Y-%m-%dT%H:%M:%fZ','now'),strftime('%Y-%m-%dT%H:%M:%fZ','now'))", params![food_id,input.name.trim(),input.brand,input.barcode,input.source,input.source_provider,input.source_external_id,input.source_url,input.notes]).map_err(AppError::database)?;
    for nutrient in &input.nutrients { let nutrient_id: i64 = tx.query_row("SELECT id FROM nutrients WHERE code=?1", [&nutrient.code], |row| row.get(0)).map_err(|_| AppError::validation(format!("Unknown nutrient: {}", nutrient.code)))?; tx.execute("INSERT INTO food_nutrients (food_id,nutrient_id,amount_per_100g_micros) VALUES (?1,?2,?3)", params![food_id,nutrient_id,nutrient.amount_per_100g_micros]).map_err(AppError::database)?; }
    let mut servings = Vec::new();
    for (position, serving) in input.servings.iter().enumerate() { let serving_id = id(&tx)?; tx.execute("INSERT INTO food_servings (id,food_id,label,grams_per_serving_micros,sort_order,is_default,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,strftime('%Y-%m-%dT%H:%M:%fZ','now'),strftime('%Y-%m-%dT%H:%M:%fZ','now'))", params![serving_id,food_id,serving.label.trim(),serving.grams_per_serving_micros,position as i64,serving.is_default as i64]).map_err(AppError::database)?; servings.push(Serving { id: serving_id, label: serving.label.clone(), grams_per_serving_micros: serving.grams_per_serving_micros, is_default: serving.is_default }); }
    tx.commit().map_err(AppError::database)?;
    Ok(Food { id: food_id, name: input.name.trim().into(), brand: input.brand, source: input.source, nutrients: input.nutrients, servings })
}
pub fn update(connection: &Connection, food_id: &str, input: FoodInput) -> Result<Food, AppError> {
    valid_food(&input)?;
    let tx = connection.unchecked_transaction().map_err(AppError::database)?;
    let changed = tx.execute("UPDATE foods SET name=?1,brand=?2,barcode=?3,source=?4,source_provider=?5,source_external_id=?6,source_url=?7,notes=?8,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id=?9 AND deleted_at IS NULL", params![input.name.trim(),input.brand,input.barcode,input.source,input.source_provider,input.source_external_id,input.source_url,input.notes,food_id]).map_err(AppError::database)?;
    if changed == 0 { return Err(AppError::not_found("Food was not found.")); }
    tx.execute("DELETE FROM food_nutrients WHERE food_id=?1", [food_id]).map_err(AppError::database)?;
    tx.execute("DELETE FROM food_servings WHERE food_id=?1", [food_id]).map_err(AppError::database)?;
    for nutrient in &input.nutrients { let nutrient_id: i64 = tx.query_row("SELECT id FROM nutrients WHERE code=?1", [&nutrient.code], |row| row.get(0)).map_err(|_| AppError::validation(format!("Unknown nutrient: {}", nutrient.code)))?; tx.execute("INSERT INTO food_nutrients (food_id,nutrient_id,amount_per_100g_micros) VALUES (?1,?2,?3)", params![food_id,nutrient_id,nutrient.amount_per_100g_micros]).map_err(AppError::database)?; }
    for (position, serving) in input.servings.iter().enumerate() { let serving_id = id(&tx)?; tx.execute("INSERT INTO food_servings (id,food_id,label,grams_per_serving_micros,sort_order,is_default,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,strftime('%Y-%m-%dT%H:%M:%fZ','now'),strftime('%Y-%m-%dT%H:%M:%fZ','now'))", params![serving_id,food_id,serving.label.trim(),serving.grams_per_serving_micros,position as i64,serving.is_default as i64]).map_err(AppError::database)?; }
    tx.commit().map_err(AppError::database)?;
    get(connection, food_id)
}
pub fn get(connection: &Connection, food_id: &str) -> Result<Food, AppError> {
    let (id, name, brand, source): (String,String,Option<String>,String) = connection.query_row("SELECT id,name,brand,source FROM foods WHERE id=?1 AND deleted_at IS NULL", [food_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional().map_err(AppError::database)?.ok_or_else(|| AppError::not_found("Food was not found."))?;
    let mut nutrients = Vec::new(); let mut statement = connection.prepare("SELECT n.code, fn.amount_per_100g_micros FROM food_nutrients fn JOIN nutrients n ON n.id=fn.nutrient_id WHERE fn.food_id=?1 ORDER BY n.display_order").map_err(AppError::database)?; let rows = statement.query_map([&id], |r| Ok(NutrientInput { code:r.get(0)?, amount_per_100g_micros:r.get(1)? })).map_err(AppError::database)?; for row in rows { nutrients.push(row.map_err(AppError::database)?); }
    let mut servings = Vec::new(); let mut statement = connection.prepare("SELECT id,label,grams_per_serving_micros,is_default FROM food_servings WHERE food_id=?1 ORDER BY sort_order").map_err(AppError::database)?; let rows = statement.query_map([&id], |r| Ok(Serving { id:r.get(0)?, label:r.get(1)?, grams_per_serving_micros:r.get(2)?, is_default:r.get::<_,i64>(3)? != 0 })).map_err(AppError::database)?; for row in rows { servings.push(row.map_err(AppError::database)?); }
    Ok(Food { id,name,brand,source,nutrients,servings })
}
pub fn archive(connection: &Connection, food_id: &str) -> Result<(), AppError> { let changed = connection.execute("UPDATE foods SET deleted_at=strftime('%Y-%m-%dT%H:%M:%fZ','now'),updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id=?1 AND deleted_at IS NULL", [food_id]).map_err(AppError::database)?; if changed == 0 { return Err(AppError::not_found("Food was not found.")); } Ok(()) }
pub fn list(connection: &Connection, query: Option<&str>) -> Result<Vec<Food>, AppError> {
    let pattern = query.filter(|value| !value.trim().is_empty()).map(|value| format!("%{}%", value.trim()));
    let mut statement = connection.prepare("SELECT id FROM foods WHERE deleted_at IS NULL AND (?1 IS NULL OR name LIKE ?1 COLLATE NOCASE OR brand LIKE ?1 COLLATE NOCASE) ORDER BY name COLLATE NOCASE, id").map_err(AppError::database)?;
    let rows = statement.query_map([pattern], |row| row.get::<_, String>(0)).map_err(AppError::database)?;
    let mut foods = Vec::new(); for row in rows { foods.push(get(connection, &row.map_err(AppError::database)?)?); } Ok(foods)
}
