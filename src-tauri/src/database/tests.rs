use std::fs;
use super::{connection::{database_path_from_data_dir, open_database_at, DATABASE_DIRECTORY, DATABASE_FILENAME}, migrations};
use crate::{database::{foods, meals, snapshots, calculations::nutrient_amount_for_grams}, models::{FoodInput, MealEntryInput, MealInput, NutrientInput, ServingInput}};

#[test]
fn database_path_is_exactly_under_fuellog_in_the_data_directory() {
    let base = std::path::Path::new("/Users/example/Library/Application Support");
    assert_eq!(database_path_from_data_dir(base), base.join(DATABASE_DIRECTORY).join(DATABASE_FILENAME));
}

#[test]
fn initialization_creates_database_and_migration_table() {
    let root = std::env::temp_dir().join(format!("fuellog-db-test-{}", std::process::id()));
    let path = database_path_from_data_dir(&root);
    let connection = open_database_at(&path).expect("database initializes");
    let exists: i64 = connection.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='schema_migrations'", [], |row| row.get(0)).unwrap();
    assert_eq!(exists, 1);
    drop(connection);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failing_migration_rolls_back_its_schema_and_version() {
    let connection = rusqlite::Connection::open_in_memory().unwrap();
    let result = migrations::apply_test_migrations(&connection, &[("broken", 99, "CREATE TABLE temporary_table (id INTEGER); INVALID SQL;")]);
    assert!(result.is_err());
    let table_count: i64 = connection.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='temporary_table'", [], |row| row.get(0)).unwrap();
    let version_count: i64 = connection.query_row("SELECT COUNT(*) FROM schema_migrations WHERE version=99", [], |row| row.get(0)).unwrap();
    assert_eq!(table_count, 0);
    assert_eq!(version_count, 0);
}

#[test]
fn food_crud_preserves_source_nutrients_and_servings() {
    let connection = rusqlite::Connection::open_in_memory().unwrap();
    migrations::apply_all(&connection).unwrap();
    let food = foods::create(&connection, FoodInput { name: "Oats".into(), brand: Some("Local".into()), barcode: None, source: "custom".into(), source_provider: None, source_external_id: None, source_url: None, notes: None, nutrients: vec![NutrientInput { code: "protein_g".into(), amount_per_100g_micros: 130_000_000 }], servings: vec![ServingInput { label: "1 cup".into(), grams_per_serving_micros: 80_000_000, is_default: true }] }).unwrap();
    let stored = foods::get(&connection, &food.id).unwrap();
    assert_eq!(stored.source, "custom"); assert_eq!(stored.nutrients[0].amount_per_100g_micros, 130_000_000); assert_eq!(stored.servings[0].grams_per_serving_micros, 80_000_000);
    let updated = foods::update(&connection, &food.id, FoodInput { name:"Rolled oats".into(),brand:None,barcode:None,source:"manual".into(),source_provider:None,source_external_id:None,source_url:None,notes:None,nutrients:vec![NutrientInput { code:"protein_g".into(),amount_per_100g_micros:140_000_000 }],servings:vec![] }).unwrap();
    assert_eq!(updated.name, "Rolled oats"); assert_eq!(updated.nutrients[0].amount_per_100g_micros, 140_000_000);
    foods::archive(&connection, &food.id).unwrap();
    assert!(foods::get(&connection, &food.id).is_err());
}

#[test]
fn entry_quantity_changes_rebuild_daily_total_without_using_edited_food() {
    let connection = rusqlite::Connection::open_in_memory().unwrap(); migrations::apply_all(&connection).unwrap();
    let food = foods::create(&connection, FoodInput { name:"Milk".into(),brand:None,barcode:None,source:"manual".into(),source_provider:None,source_external_id:None,source_url:None,notes:None,nutrients:vec![NutrientInput { code:"protein_g".into(),amount_per_100g_micros:34_000_000 }],servings:vec![] }).unwrap();
    let meal = meals::create(&connection, MealInput { meal_date:"2026-11-30".into(),meal_type:"breakfast".into(),name:None,notes:None }).unwrap();
    let entry = meals::add_entry(&connection, &meal, MealEntryInput { food_id:food.id.clone(), consumed_grams_micros:200_000_000, serving_id:None }).unwrap();
    assert_eq!(snapshots::get(&connection,"2026-11-30").unwrap().nutrients[0].amount_micros,68_000_000);
    connection.execute("UPDATE food_nutrients SET amount_per_100g_micros=999000000",[]).unwrap();
    meals::update_entry_quantity(&connection,&entry,300_000_000).unwrap();
    assert_eq!(snapshots::get(&connection,"2026-11-30").unwrap().nutrients[0].amount_micros,102_000_000);
    assert_eq!(nutrient_amount_for_grams(1,50_000_000).unwrap(),1);
}

#[test]
fn failed_food_write_rolls_back_partial_records() {
    let connection = rusqlite::Connection::open_in_memory().unwrap(); migrations::apply_all(&connection).unwrap();
    let result = foods::create(&connection, FoodInput { name:"Invalid import".into(),brand:None,barcode:None,source:"imported".into(),source_provider:Some("open_food_facts".into()),source_external_id:Some("x".into()),source_url:None,notes:None,nutrients:vec![NutrientInput { code:"not_a_nutrient".into(),amount_per_100g_micros:1 }],servings:vec![] });
    assert!(result.is_err());
    let count: i64 = connection.query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
}
