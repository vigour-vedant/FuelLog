use std::fs;
use tauri_appfuellog_lib::{database::{connection::{database_path_from_data_dir, open_database_at}, foods, meals, snapshots}, models::{FoodInput, MealEntryInput, MealInput, NutrientInput, ReplaceMealEntryFoodInput}};

fn food_input(name: &str, protein: i64) -> FoodInput { FoodInput { name:name.into(),brand:None,barcode:None,source:"manual".into(),source_provider:None,source_external_id:None,source_url:None,notes:None,nutrients:vec![NutrientInput{code:"protein_g".into(),amount_per_100g_micros:protein}],servings:vec![] } }

#[test]
fn sqlite_pragmas_and_full_meal_lifecycle_rebuild_snapshots() {
    let root=std::env::temp_dir().join(format!("fuellog-integration-{}",std::process::id())); let path=database_path_from_data_dir(&root); let connection=open_database_at(&path).unwrap();
    assert_eq!(connection.query_row("PRAGMA foreign_keys",[],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(connection.query_row("PRAGMA journal_mode",[],|r|r.get::<_,String>(0)).unwrap(),"wal");
    let first=foods::create(&connection,food_input("First",100_000_000)).unwrap(); let second=foods::create(&connection,food_input("Second",200_000_000)).unwrap();
    assert_eq!(foods::list(&connection,Some("sec")).unwrap().len(),1);
    let a=meals::create(&connection,MealInput{meal_date:"2026-12-01".into(),meal_type:"lunch".into(),name:None,notes:None}).unwrap(); let b=meals::create(&connection,MealInput{meal_date:"2026-12-02".into(),meal_type:"dinner".into(),name:None,notes:None}).unwrap();
    let entry=meals::add_entry(&connection,&a,MealEntryInput{food_id:first.id,consumed_grams_micros:100_000_000,serving_id:None}).unwrap(); assert_eq!(snapshots::get(&connection,"2026-12-01").unwrap().nutrients[0].amount_micros,100_000_000);
    meals::update(&connection,&a,MealInput{meal_date:"2026-12-03".into(),meal_type:"lunch".into(),name:None,notes:None}).unwrap(); assert!(snapshots::get(&connection,"2026-12-01").unwrap().nutrients.is_empty()); assert_eq!(snapshots::get(&connection,"2026-12-03").unwrap().nutrients[0].amount_micros,100_000_000);
    meals::replace_entry_food(&connection,&entry,ReplaceMealEntryFoodInput{food_id:second.id,serving_id:None}).unwrap(); assert_eq!(snapshots::get(&connection,"2026-12-03").unwrap().nutrients[0].amount_micros,200_000_000);
    meals::move_entry(&connection,&entry,&b).unwrap(); assert!(snapshots::get(&connection,"2026-12-03").unwrap().nutrients.is_empty()); assert_eq!(snapshots::get(&connection,"2026-12-02").unwrap().nutrients[0].amount_micros,200_000_000);
    assert_eq!(meals::list(&connection,"2026-12-02").unwrap().len(),1); meals::remove_entry(&connection,&entry).unwrap(); assert!(snapshots::get(&connection,"2026-12-02").unwrap().nutrients.is_empty());
    meals::delete(&connection,&b).unwrap(); assert!(snapshots::history(&connection,"2026-12-01","2026-12-31").unwrap().len() >= 2); drop(connection); fs::remove_dir_all(root).unwrap();
}
