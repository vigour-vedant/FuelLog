use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)] pub struct NutrientInput { pub code: String, pub amount_per_100g_micros: i64 }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct ServingInput { pub label: String, pub grams_per_serving_micros: i64, pub is_default: bool }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct FoodInput { pub name: String, pub brand: Option<String>, pub barcode: Option<String>, pub source: String, pub source_provider: Option<String>, pub source_external_id: Option<String>, pub source_url: Option<String>, pub notes: Option<String>, pub nutrients: Vec<NutrientInput>, pub servings: Vec<ServingInput> }
#[derive(Debug, Clone, Serialize)] pub struct Serving { pub id: String, pub label: String, pub grams_per_serving_micros: i64, pub is_default: bool }
#[derive(Debug, Clone, Serialize)] pub struct MacroNutrients { pub energy_kcal_micros: i64, pub protein_g_micros: i64, pub carbohydrate_g_micros: i64, pub fat_g_micros: i64 }
#[derive(Debug, Clone, Serialize)] pub struct FoodSummary { pub id: String, pub name: String, pub brand: Option<String>, pub macros_per_100g: MacroNutrients }
#[derive(Debug, Clone, Serialize)] pub struct FoodDetail { pub id: String, pub name: String, pub brand: Option<String>, pub barcode: Option<String>, pub source: String, pub source_provider: Option<String>, pub source_external_id: Option<String>, pub source_url: Option<String>, pub notes: Option<String>, pub nutrients: Vec<NutrientInput>, pub servings: Vec<Serving>, pub macros_per_100g: MacroNutrients }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct MealInput { pub meal_date: String, pub meal_type: String, pub name: Option<String>, pub notes: Option<String> }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct MealEntryInput { pub food_id: String, pub consumed_grams_micros: i64, pub serving_id: Option<String> }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct ServingQuantityInput { pub quantity_micros: i64, pub unit: String, pub serving_id: Option<String> }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct AddMealEntryWithQuantityInput { pub food_id: String, pub quantity: ServingQuantityInput }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct PreviewMealEntryQuantityInput { pub food_id: String, pub quantity: ServingQuantityInput }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct ReplaceMealEntryFoodInput { pub food_id: String, pub serving_id: Option<String> }
#[derive(Debug, Clone, Serialize)] pub struct NutritionAmount { pub code: String, pub amount_micros: i64 }
#[derive(Debug, Clone, Serialize)] pub struct MealEntry { pub id: String, pub food_name_snapshot: String, pub food_brand_snapshot: Option<String>, pub serving_label_snapshot: Option<String>, pub grams_per_serving_snapshot_micros: Option<i64>, pub consumed_grams_micros: i64, pub nutrients: Vec<NutritionAmount>, pub totals: MacroNutrients }
#[derive(Debug, Clone, Serialize)] pub struct MealEntryPreview { pub food_name_snapshot: String, pub food_brand_snapshot: Option<String>, pub serving_id: Option<String>, pub serving_label_snapshot: Option<String>, pub grams_per_serving_snapshot_micros: Option<i64>, pub consumed_grams_micros: i64, pub nutrients: Vec<NutritionAmount>, pub totals: MacroNutrients }
#[derive(Debug, Clone, Serialize)] pub struct Meal { pub id: String, pub meal_date: String, pub meal_type: String, pub name: Option<String>, pub notes: Option<String>, pub entries: Vec<MealEntry>, pub totals: MacroNutrients }
#[derive(Debug, Clone, Serialize)] pub struct DailySnapshot { pub meal_date: String, pub nutrients: Vec<NutritionAmount> }
#[derive(Debug, Clone, Serialize)] pub struct DailyNutritionDashboard { pub meal_date: String, pub totals: MacroNutrients, pub meals: Vec<Meal> }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct WeightEntryInput { pub entry_date: String, pub weight_kg_micros: i64 }
#[derive(Debug, Clone, Serialize)] pub struct WeightEntry { pub id: String, pub entry_date: String, pub weight_kg_micros: i64 }
#[derive(Debug, Clone, Deserialize, Serialize)] pub struct GoalsInput { pub calorie_target_micros: i64, pub protein_target_micros: i64, pub carbohydrate_target_micros: i64, pub fat_target_micros: i64, pub target_weight_kg_micros: Option<i64> }
#[derive(Debug, Clone, Serialize)] pub struct Goals { pub calorie_target_micros: i64, pub protein_target_micros: i64, pub carbohydrate_target_micros: i64, pub fat_target_micros: i64, pub target_weight_kg_micros: Option<i64> }
#[derive(Debug, Clone, Serialize)] pub struct GoalsDashboard { pub goals: Option<Goals>, pub actual: MacroNutrients, pub remaining: MacroNutrients }
#[derive(Debug, Clone, Serialize)] pub struct AnalyticsSummary { pub start_date: String, pub end_date: String, pub days_in_range: i64, pub averages: MacroNutrients, pub daily: Vec<DailyNutritionDashboard>, pub weights: Vec<WeightEntry>, pub weight_change_kg_micros: Option<i64>, pub goal_adherence_percent: Option<f64> }
#[derive(Debug, Clone, Serialize)] pub struct DatabaseInfo { pub path: String, pub size_bytes: u64, pub app_version: String }
