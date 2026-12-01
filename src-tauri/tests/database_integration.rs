use std::fs;
use tauri_appfuellog_lib::{database::{connection::{database_path_from_data_dir, open_database_at}, foods, meals, snapshots}, models::{AddMealEntryWithQuantityInput, FoodInput, MealEntryInput, MealInput, NutrientInput, PreviewMealEntryQuantityInput, ReplaceMealEntryFoodInput, ServingInput, ServingQuantityInput}};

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

#[test]
fn detail_serving_conversion_and_dashboard_use_rust_snapshots() {
    let root=std::env::temp_dir().join(format!("fuellog-read-models-{}",std::process::id())); let path=database_path_from_data_dir(&root); let connection=open_database_at(&path).unwrap();
    let food=foods::create(&connection,FoodInput{name:"Yogurt".into(),brand:Some("Fuel".into()),barcode:Some("123".into()),source:"manual".into(),source_provider:None,source_external_id:None,source_url:None,notes:Some("Plain".into()),nutrients:vec![NutrientInput{code:"energy_kcal".into(),amount_per_100g_micros:60000000},NutrientInput{code:"protein_g".into(),amount_per_100g_micros:5000000}],servings:vec![ServingInput{label:"1 cup".into(),grams_per_serving_micros:200000000,is_default:true}]}).unwrap();
    assert_eq!(food.barcode.as_deref(),Some("123")); assert_eq!(food.notes.as_deref(),Some("Plain")); assert_eq!(food.macros_per_100g.energy_kcal_micros,60000000);
    let meal=meals::create(&connection,MealInput{meal_date:"2026-12-04".into(),meal_type:"breakfast".into(),name:None,notes:None}).unwrap(); let entry=meals::add_entry_with_quantity(&connection,&meal,AddMealEntryWithQuantityInput{food_id:food.id.clone(),quantity:ServingQuantityInput{quantity_micros:1_500_000,unit:"serving".into(),serving_id:None}}).unwrap();
    let loaded=meals::get(&connection,&meal).unwrap(); assert_eq!(loaded.entries[0].consumed_grams_micros,300000000); assert_eq!(loaded.entries[0].totals.energy_kcal_micros,180000000);
    meals::update_entry_quantity_with_quantity(&connection,&entry,ServingQuantityInput{quantity_micros:500000,unit:"serving".into(),serving_id:None}).unwrap(); let dashboard=snapshots::dashboard(&connection,"2026-12-04").unwrap(); assert_eq!(dashboard.totals.energy_kcal_micros,60000000); assert_eq!(dashboard.meals[0].totals.protein_g_micros,5000000);
    drop(connection); fs::remove_dir_all(root).unwrap();
}

#[test]
fn preview_is_read_only_and_resolves_grams_default_and_custom_servings() {
    let root=std::env::temp_dir().join(format!("fuellog-preview-{}",std::process::id())); let path=database_path_from_data_dir(&root); let connection=open_database_at(&path).unwrap();
    let food=foods::create(&connection,FoodInput{name:"Preview food".into(),brand:None,barcode:None,source:"manual".into(),source_provider:None,source_external_id:None,source_url:None,notes:None,nutrients:vec![NutrientInput{code:"energy_kcal".into(),amount_per_100g_micros:100000000},NutrientInput{code:"protein_g".into(),amount_per_100g_micros:10000000}],servings:vec![ServingInput{label:"1 scoop".into(),grams_per_serving_micros:60000000,is_default:true},ServingInput{label:"1 piece".into(),grams_per_serving_micros:40000000,is_default:false}]}).unwrap();
    let entries_before:i64=connection.query_row("SELECT COUNT(*) FROM meal_entries",[],|r|r.get(0)).unwrap();
    let grams=meals::preview_entry_quantity(&connection,PreviewMealEntryQuantityInput{food_id:food.id.clone(),quantity:ServingQuantityInput{quantity_micros:250000000,unit:"grams".into(),serving_id:None}}).unwrap(); assert_eq!(grams.consumed_grams_micros,250000000); assert_eq!(grams.totals.energy_kcal_micros,250000000);
    let default_preview=meals::preview_entry_quantity(&connection,PreviewMealEntryQuantityInput{food_id:food.id.clone(),quantity:ServingQuantityInput{quantity_micros:1500000,unit:"serving".into(),serving_id:None}}).unwrap(); assert_eq!(default_preview.consumed_grams_micros,90000000); assert_eq!(default_preview.totals.protein_g_micros,9000000);
    let custom_preview=meals::preview_entry_quantity(&connection,PreviewMealEntryQuantityInput{food_id:food.id.clone(),quantity:ServingQuantityInput{quantity_micros:2500000,unit:"serving".into(),serving_id:Some(food.servings[1].id.clone())}}).unwrap(); assert_eq!(custom_preview.consumed_grams_micros,100000000);
    assert!(meals::preview_entry_quantity(&connection,PreviewMealEntryQuantityInput{food_id:food.id.clone(),quantity:ServingQuantityInput{quantity_micros:1000000,unit:"serving".into(),serving_id:Some("missing".into())}}).is_err());
    assert!(meals::preview_entry_quantity(&connection,PreviewMealEntryQuantityInput{food_id:food.id,quantity:ServingQuantityInput{quantity_micros:0,unit:"grams".into(),serving_id:None}}).is_err());
    let entries_after:i64=connection.query_row("SELECT COUNT(*) FROM meal_entries",[],|r|r.get(0)).unwrap(); assert_eq!(entries_before,entries_after); drop(connection); fs::remove_dir_all(root).unwrap();
}
