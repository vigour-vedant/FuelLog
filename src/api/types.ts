export type FoodSource = "manual" | "imported" | "custom";
export interface NutrientInput { code: string; amount_per_100g_micros: number; }
export interface ServingInput { label: string; grams_per_serving_micros: number; is_default: boolean; }
export interface FoodInput { name: string; brand?: string; barcode?: string; source: FoodSource; source_provider?: string; source_external_id?: string; source_url?: string; notes?: string; nutrients: NutrientInput[]; servings: ServingInput[]; }
export interface Food { id: string; name: string; brand?: string; source: FoodSource; nutrients: NutrientInput[]; servings: Array<ServingInput & { id: string }>; }
export interface MealInput { meal_date: string; meal_type: string; name?: string; notes?: string; }
export interface MealEntryInput { food_id: string; consumed_grams_micros: number; serving_id?: string; }
export interface ReplaceMealEntryFoodInput { food_id: string; serving_id?: string; }
export interface MealEntry { id: string; food_name_snapshot: string; consumed_grams_micros: number; }
export interface Meal { id: string; meal_date: string; meal_type: string; name?: string; notes?: string; entries: MealEntry[]; }
export interface DailySnapshot { meal_date: string; nutrients: Array<{ code: string; amount_micros: number }>; }
