use rusqlite::{Connection, OptionalExtension};

use super::error::AppError;

struct Migration { version: i64, name: &'static str, sql: &'static str }

const INITIAL_SCHEMA: &str = r#"
CREATE TABLE nutrients (
  id INTEGER PRIMARY KEY,
  code TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  unit TEXT NOT NULL,
  category TEXT NOT NULL,
  display_order INTEGER NOT NULL,
  is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1))
);
CREATE TABLE foods (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL CHECK (length(trim(name)) > 0),
  brand TEXT,
  barcode TEXT,
  source TEXT NOT NULL CHECK (source IN ('manual', 'imported', 'custom')),
  source_provider TEXT,
  source_external_id TEXT,
  source_url TEXT,
  default_serving_id TEXT,
  notes TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE UNIQUE INDEX idx_foods_barcode ON foods(barcode) WHERE barcode IS NOT NULL;
CREATE INDEX idx_foods_name ON foods(name);
CREATE INDEX idx_foods_source ON foods(source, source_provider);
CREATE TABLE food_nutrients (
  food_id TEXT NOT NULL REFERENCES foods(id),
  nutrient_id INTEGER NOT NULL REFERENCES nutrients(id),
  amount_per_100g_micros INTEGER NOT NULL CHECK (amount_per_100g_micros >= 0),
  PRIMARY KEY (food_id, nutrient_id)
);
CREATE INDEX idx_food_nutrients_nutrient ON food_nutrients(nutrient_id);
CREATE TABLE food_servings (
  id TEXT PRIMARY KEY,
  food_id TEXT NOT NULL REFERENCES foods(id),
  label TEXT NOT NULL CHECK (length(trim(label)) > 0),
  grams_per_serving_micros INTEGER NOT NULL CHECK (grams_per_serving_micros > 0),
  sort_order INTEGER NOT NULL DEFAULT 0,
  is_default INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0, 1)),
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX idx_food_servings_food ON food_servings(food_id);
CREATE TABLE meals (
  id TEXT PRIMARY KEY,
  meal_date TEXT NOT NULL CHECK (length(meal_date) = 10),
  meal_type TEXT NOT NULL,
  name TEXT,
  notes TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX idx_meals_date ON meals(meal_date);
CREATE TABLE meal_entries (
  id TEXT PRIMARY KEY,
  meal_id TEXT NOT NULL REFERENCES meals(id) ON DELETE CASCADE,
  food_id TEXT REFERENCES foods(id) ON DELETE SET NULL,
  food_name_snapshot TEXT NOT NULL,
  food_brand_snapshot TEXT,
  serving_id TEXT REFERENCES food_servings(id) ON DELETE SET NULL,
  serving_label_snapshot TEXT,
  grams_per_serving_snapshot_micros INTEGER,
  consumed_grams_micros INTEGER NOT NULL CHECK (consumed_grams_micros > 0),
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX idx_meal_entries_meal ON meal_entries(meal_id);
CREATE INDEX idx_meal_entries_food ON meal_entries(food_id);
CREATE TABLE meal_entry_nutrients (
  meal_entry_id TEXT NOT NULL REFERENCES meal_entries(id) ON DELETE CASCADE,
  nutrient_id INTEGER NOT NULL REFERENCES nutrients(id),
  amount_per_100g_snapshot_micros INTEGER NOT NULL CHECK (amount_per_100g_snapshot_micros >= 0),
  amount_micros INTEGER NOT NULL CHECK (amount_micros >= 0),
  PRIMARY KEY (meal_entry_id, nutrient_id)
);
CREATE INDEX idx_meal_entry_nutrients_entry ON meal_entry_nutrients(meal_entry_id);
CREATE TABLE daily_nutrition_snapshots (
  meal_date TEXT PRIMARY KEY,
  calculated_at TEXT NOT NULL
);
CREATE TABLE daily_nutrition_snapshot_nutrients (
  meal_date TEXT NOT NULL REFERENCES daily_nutrition_snapshots(meal_date) ON DELETE CASCADE,
  nutrient_id INTEGER NOT NULL REFERENCES nutrients(id),
  amount_micros INTEGER NOT NULL CHECK (amount_micros >= 0),
  PRIMARY KEY (meal_date, nutrient_id)
);
CREATE INDEX idx_daily_snapshot_nutrients_nutrient ON daily_nutrition_snapshot_nutrients(nutrient_id);
INSERT INTO nutrients (code, name, unit, category, display_order) VALUES
 ('energy_kcal', 'Energy', 'kcal', 'macronutrient', 1),
 ('protein_g', 'Protein', 'g', 'macronutrient', 2),
 ('carbohydrate_g', 'Carbohydrate', 'g', 'macronutrient', 3),
 ('fat_g', 'Fat', 'g', 'macronutrient', 4),
 ('fiber_g', 'Fiber', 'g', 'macronutrient', 5),
 ('sugar_g', 'Sugar', 'g', 'macronutrient', 6),
 ('sodium_mg', 'Sodium', 'mg', 'mineral', 7);
"#;

const TRACKING_SCHEMA: &str = r#"
CREATE TABLE weight_entries (
  id TEXT PRIMARY KEY, entry_date TEXT NOT NULL UNIQUE CHECK (length(entry_date) = 10),
  weight_kg_micros INTEGER NOT NULL CHECK (weight_kg_micros > 0), created_at TEXT NOT NULL, updated_at TEXT NOT NULL
);
CREATE INDEX idx_weight_entries_date ON weight_entries(entry_date);
CREATE TABLE goals (
  id INTEGER PRIMARY KEY CHECK (id = 1), calorie_target_micros INTEGER NOT NULL CHECK (calorie_target_micros >= 0),
  protein_target_micros INTEGER NOT NULL CHECK (protein_target_micros >= 0), carbohydrate_target_micros INTEGER NOT NULL CHECK (carbohydrate_target_micros >= 0),
  fat_target_micros INTEGER NOT NULL CHECK (fat_target_micros >= 0), target_weight_kg_micros INTEGER CHECK (target_weight_kg_micros > 0), updated_at TEXT NOT NULL
);
"#;
const MIGRATIONS: &[Migration] = &[Migration { version: 1, name: "initial_schema", sql: INITIAL_SCHEMA }, Migration { version: 2, name: "weight_entries_and_goals", sql: TRACKING_SCHEMA }];

pub fn apply_all(connection: &Connection) -> Result<(), AppError> {
    connection.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, name TEXT NOT NULL, applied_at TEXT NOT NULL);").map_err(AppError::database)?;
    apply_migrations(connection, MIGRATIONS)
}

fn apply_migrations(connection: &Connection, migrations: &[Migration]) -> Result<(), AppError> {
    for migration in migrations {
        let applied: Option<i64> = connection.query_row("SELECT version FROM schema_migrations WHERE version = ?1", [migration.version], |row| row.get(0)).optional().map_err(AppError::database)?;
        if applied.is_some() { continue; }
        let transaction = connection.unchecked_transaction().map_err(AppError::database)?;
        transaction.execute_batch(migration.sql).map_err(AppError::database)?;
        transaction.execute("INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))", (migration.version, migration.name)).map_err(AppError::database)?;
        transaction.commit().map_err(AppError::database)?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn apply_test_migrations(connection: &Connection, migrations: &[(&'static str, i64, &'static str)]) -> Result<(), AppError> {
    connection.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, name TEXT NOT NULL, applied_at TEXT NOT NULL);").map_err(AppError::database)?;
    let owned: Vec<Migration> = migrations.iter().map(|(name, version, sql)| Migration { name, version: *version, sql }).collect();
    apply_migrations(connection, &owned)
}
