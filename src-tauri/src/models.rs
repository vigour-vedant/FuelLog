use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NutrientInput { pub code: String, pub amount_per_100g_micros: i64 }
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ServingInput { pub label: String, pub grams_per_serving_micros: i64, pub is_default: bool }
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FoodInput { pub name: String, pub brand: Option<String>, pub barcode: Option<String>, pub source: String, pub source_provider: Option<String>, pub source_external_id: Option<String>, pub source_url: Option<String>, pub notes: Option<String>, pub nutrients: Vec<NutrientInput>, pub servings: Vec<ServingInput> }
#[derive(Debug, Clone, Serialize)]
pub struct Food { pub id: String, pub name: String, pub brand: Option<String>, pub source: String, pub nutrients: Vec<NutrientInput>, pub servings: Vec<Serving> }
#[derive(Debug, Clone, Serialize)]
pub struct Serving { pub id: String, pub label: String, pub grams_per_serving_micros: i64, pub is_default: bool }
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MealInput { pub meal_date: String, pub meal_type: String, pub name: Option<String>, pub notes: Option<String> }
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MealEntryInput { pub food_id: String, pub consumed_grams_micros: i64, pub serving_id: Option<String> }
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReplaceMealEntryFoodInput { pub food_id: String, pub serving_id: Option<String> }
#[derive(Debug, Clone, Serialize)]
pub struct MealEntry { pub id: String, pub food_name_snapshot: String, pub consumed_grams_micros: i64 }
#[derive(Debug, Clone, Serialize)]
pub struct Meal { pub id: String, pub meal_date: String, pub meal_type: String, pub name: Option<String>, pub notes: Option<String>, pub entries: Vec<MealEntry> }
#[derive(Debug, Clone, Serialize)]
pub struct NutritionAmount { pub code: String, pub amount_micros: i64 }
#[derive(Debug, Clone, Serialize)]
pub struct DailySnapshot { pub meal_date: String, pub nutrients: Vec<NutritionAmount> }
