import { invoke } from "@tauri-apps/api/core";
import type { DailySnapshot, Food, FoodInput, Meal, MealEntryInput, MealInput, ReplaceMealEntryFoodInput } from "./types";

export const database = {
  createFood: (input: FoodInput) => invoke<Food>("create_food", { input }),
  updateFood: (foodId: string, input: FoodInput) => invoke<Food>("update_food", { foodId, input }),
  getFood: (foodId: string) => invoke<Food>("get_food", { foodId }),
  archiveFood: (foodId: string) => invoke<void>("archive_food", { foodId }),
  listFoods: () => invoke<Food[]>("list_foods"),
  searchFoods: (query: string) => invoke<Food[]>("search_foods", { query }),
  createMeal: (input: MealInput) => invoke<string>("create_meal", { input }),
  getMeal: (mealId: string) => invoke<Meal>("get_meal", { mealId }),
  listMealsForDate: (mealDate: string) => invoke<Meal[]>("list_meals_for_date", { mealDate }),
  updateMeal: (mealId: string, input: MealInput) => invoke<void>("update_meal", { mealId, input }),
  deleteMeal: (mealId: string) => invoke<void>("delete_meal", { mealId }),
  addMealEntry: (mealId: string, input: MealEntryInput) => invoke<string>("add_meal_entry", { mealId, input }),
  updateMealEntryQuantity: (entryId: string, consumedGramsMicros: number) => invoke<void>("update_meal_entry_quantity", { entryId, consumedGramsMicros }),
  replaceMealEntryFood: (entryId: string, input: ReplaceMealEntryFoodInput) => invoke<void>("replace_meal_entry_food", { entryId, input }),
  removeMealEntry: (entryId: string) => invoke<void>("remove_meal_entry", { entryId }),
  moveMealEntry: (entryId: string, targetMealId: string) => invoke<void>("move_meal_entry", { entryId, targetMealId }),
  getDailyNutritionSnapshot: (mealDate: string) => invoke<DailySnapshot>("get_daily_nutrition_snapshot", { mealDate }),
  getNutritionHistory: (startDate: string, endDate: string) => invoke<DailySnapshot[]>("get_nutrition_history", { startDate, endDate }),
};
