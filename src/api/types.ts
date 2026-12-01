export type FoodSource = "manual" | "imported" | "custom";
export interface NutrientInput { code: string; amount_per_100g_micros: number; }
export interface ServingInput { label: string; grams_per_serving_micros: number; is_default: boolean; }
export interface Serving extends ServingInput { id: string; }
export interface MacroNutrients { energy_kcal_micros: number; protein_g_micros: number; carbohydrate_g_micros: number; fat_g_micros: number; }
export interface FoodInput { name: string; brand?: string; barcode?: string; source: FoodSource; source_provider?: string; source_external_id?: string; source_url?: string; notes?: string; nutrients: NutrientInput[]; servings: ServingInput[]; }
export interface FoodSummary { id: string; name: string; brand?: string; macros_per_100g: MacroNutrients; }
export interface FoodDetail extends FoodSummary { barcode?: string; source: FoodSource; source_provider?: string; source_external_id?: string; source_url?: string; notes?: string; nutrients: NutrientInput[]; servings: Serving[]; }
export interface MealInput { meal_date: string; meal_type: string; name?: string; notes?: string; }
export interface MealEntryInput { food_id: string; consumed_grams_micros: number; serving_id?: string; }
export interface ServingQuantityInput { quantity_micros: number; unit: "grams" | "serving"; serving_id?: string; }
export interface AddMealEntryWithQuantityInput { food_id: string; quantity: ServingQuantityInput; }
export interface PreviewMealEntryQuantityInput { food_id: string; quantity: ServingQuantityInput; }
export interface ReplaceMealEntryFoodInput { food_id: string; serving_id?: string; }
export interface NutritionAmount { code: string; amount_micros: number; }
export interface MealEntry { id: string; food_name_snapshot: string; food_brand_snapshot?: string; serving_label_snapshot?: string; grams_per_serving_snapshot_micros?: number; consumed_grams_micros: number; nutrients: NutritionAmount[]; totals: MacroNutrients; }
export interface MealEntryPreview { food_name_snapshot: string; food_brand_snapshot?: string; serving_id?: string; serving_label_snapshot?: string; grams_per_serving_snapshot_micros?: number; consumed_grams_micros: number; nutrients: NutritionAmount[]; totals: MacroNutrients; }
export interface Meal { id: string; meal_date: string; meal_type: string; name?: string; notes?: string; entries: MealEntry[]; totals: MacroNutrients; }
export interface DailySnapshot { meal_date: string; nutrients: NutritionAmount[]; }
export interface DailyNutritionDashboard { meal_date: string; totals: MacroNutrients; meals: Meal[]; }
export interface WeightEntryInput { entry_date: string; weight_kg_micros: number; }
export interface WeightEntry extends WeightEntryInput { id: string; }
export interface GoalsInput { calorie_target_micros: number; protein_target_micros: number; carbohydrate_target_micros: number; fat_target_micros: number; target_weight_kg_micros?: number; }
export interface Goals extends GoalsInput {}
export interface GoalsDashboard { goals?: Goals; actual: MacroNutrients; remaining: MacroNutrients; }
export interface AnalyticsSummary { start_date: string; end_date: string; days_in_range: number; averages: MacroNutrients; daily: DailyNutritionDashboard[]; weights: WeightEntry[]; weight_change_kg_micros?: number; goal_adherence_percent?: number; }
export interface DatabaseInfo { path: string; size_bytes: number; app_version: string; }
