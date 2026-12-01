pub const SCALE: i64 = 1_000_000;

pub fn nutrient_amount_for_grams(amount_per_100g_micros: i64, grams_micros: i64) -> Result<i64, &'static str> {
    if amount_per_100g_micros < 0 || grams_micros < 0 { return Err("nutrition values cannot be negative"); }
    let denominator = 100_i128 * SCALE as i128;
    let numerator = amount_per_100g_micros as i128 * grams_micros as i128;
    let rounded = (numerator + denominator / 2) / denominator;
    i64::try_from(rounded).map_err(|_| "nutrition value is too large")
}

pub fn grams_for_servings(quantity_micros: i64, grams_per_serving_micros: i64) -> Result<i64, &'static str> {
    if quantity_micros <= 0 || grams_per_serving_micros <= 0 { return Err("serving quantity must be positive"); }
    let value = quantity_micros as i128 * grams_per_serving_micros as i128;
    let rounded = (value + SCALE as i128 / 2) / SCALE as i128;
    i64::try_from(rounded).map_err(|_| "serving quantity is too large")
}
