use rusqlite::{params, Connection, OptionalExtension};
use crate::{database::{error::AppError, snapshots}, models::{AnalyticsSummary, DailyNutritionDashboard, Goals, GoalsDashboard, GoalsInput, MacroNutrients, WeightEntry, WeightEntryInput}};

fn valid_date(value: &str) -> bool { value.len() == 10 && value.as_bytes().get(4) == Some(&b'-') && value.as_bytes().get(7) == Some(&b'-') }
fn goals_from(row: &rusqlite::Row<'_>) -> rusqlite::Result<Goals> { Ok(Goals { calorie_target_micros: row.get(0)?, protein_target_micros: row.get(1)?, carbohydrate_target_micros: row.get(2)?, fat_target_micros: row.get(3)?, target_weight_kg_micros: row.get(4)? }) }
fn weight_from(row: &rusqlite::Row<'_>) -> rusqlite::Result<WeightEntry> { Ok(WeightEntry { id: row.get(0)?, entry_date: row.get(1)?, weight_kg_micros: row.get(2)? }) }

pub fn list_weights(connection: &Connection) -> Result<Vec<WeightEntry>, AppError> {
 let mut statement = connection.prepare("SELECT id,entry_date,weight_kg_micros FROM weight_entries ORDER BY entry_date ASC").map_err(AppError::database)?;
 statement.query_map([], weight_from).map_err(AppError::database)?.collect::<Result<Vec<_>,_>>().map_err(AppError::database)
}
pub fn save_weight(connection: &Connection, id: Option<&str>, input: WeightEntryInput) -> Result<WeightEntry, AppError> {
 if !valid_date(&input.entry_date) || input.weight_kg_micros <= 0 { return Err(AppError::validation("Enter a valid date and a positive weight.")); }
 let id = match id { Some(value) => value.to_owned(), None => connection.query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0)).map_err(AppError::database)? };
 if id.is_empty() { return Err(AppError::validation("A weight entry identifier is required.")); }
 let exists: Option<String> = connection.query_row("SELECT id FROM weight_entries WHERE entry_date=?1 AND id<>?2", params![input.entry_date, id], |r| r.get(0)).optional().map_err(AppError::database)?;
 if exists.is_some() { return Err(AppError::validation("There is already a weight entry for this date.")); }
 connection.execute("INSERT INTO weight_entries (id,entry_date,weight_kg_micros,created_at,updated_at) VALUES (?1,?2,?3,strftime('%Y-%m-%dT%H:%M:%fZ','now'),strftime('%Y-%m-%dT%H:%M:%fZ','now')) ON CONFLICT(id) DO UPDATE SET entry_date=excluded.entry_date,weight_kg_micros=excluded.weight_kg_micros,updated_at=excluded.updated_at", params![id, input.entry_date, input.weight_kg_micros]).map_err(AppError::database)?;
 connection.query_row("SELECT id,entry_date,weight_kg_micros FROM weight_entries WHERE id=?1", [id], weight_from).map_err(AppError::database)
}
pub fn delete_weight(connection: &Connection, id: &str) -> Result<(), AppError> { if connection.execute("DELETE FROM weight_entries WHERE id=?1", [id]).map_err(AppError::database)? == 0 { return Err(AppError::not_found("Weight entry not found.")); } Ok(()) }
pub fn get_goals(connection: &Connection) -> Result<Option<Goals>, AppError> { connection.query_row("SELECT calorie_target_micros,protein_target_micros,carbohydrate_target_micros,fat_target_micros,target_weight_kg_micros FROM goals WHERE id=1", [], goals_from).optional().map_err(AppError::database) }
pub fn save_goals(connection: &Connection, input: GoalsInput) -> Result<Goals, AppError> {
 if [input.calorie_target_micros,input.protein_target_micros,input.carbohydrate_target_micros,input.fat_target_micros].iter().any(|v| *v < 0) || input.target_weight_kg_micros.is_some_and(|v| v <= 0) { return Err(AppError::validation("Goals cannot be negative and target weight must be positive.")); }
 connection.execute("INSERT INTO goals (id,calorie_target_micros,protein_target_micros,carbohydrate_target_micros,fat_target_micros,target_weight_kg_micros,updated_at) VALUES (1,?1,?2,?3,?4,?5,strftime('%Y-%m-%dT%H:%M:%fZ','now')) ON CONFLICT(id) DO UPDATE SET calorie_target_micros=excluded.calorie_target_micros,protein_target_micros=excluded.protein_target_micros,carbohydrate_target_micros=excluded.carbohydrate_target_micros,fat_target_micros=excluded.fat_target_micros,target_weight_kg_micros=excluded.target_weight_kg_micros,updated_at=excluded.updated_at", params![input.calorie_target_micros,input.protein_target_micros,input.carbohydrate_target_micros,input.fat_target_micros,input.target_weight_kg_micros]).map_err(AppError::database)?;
 get_goals(connection)?.ok_or_else(|| AppError::database("goals were not saved"))
}
fn remaining(actual: &MacroNutrients, goal: &Goals) -> MacroNutrients { MacroNutrients { energy_kcal_micros: (goal.calorie_target_micros-actual.energy_kcal_micros).max(0), protein_g_micros:(goal.protein_target_micros-actual.protein_g_micros).max(0), carbohydrate_g_micros:(goal.carbohydrate_target_micros-actual.carbohydrate_g_micros).max(0), fat_g_micros:(goal.fat_target_micros-actual.fat_g_micros).max(0) } }
pub fn goals_dashboard(connection: &Connection, date: &str) -> Result<GoalsDashboard, AppError> { if !valid_date(date) { return Err(AppError::validation("A valid date is required.")); } let actual=snapshots::dashboard(connection,date)?.totals; let goals=get_goals(connection)?; let remaining=goals.as_ref().map(|g|remaining(&actual,g)).unwrap_or(MacroNutrients{energy_kcal_micros:0,protein_g_micros:0,carbohydrate_g_micros:0,fat_g_micros:0}); Ok(GoalsDashboard{goals,actual,remaining}) }
pub fn analytics(connection: &Connection, start: &str, end: &str) -> Result<AnalyticsSummary, AppError> {
 if !valid_date(start) || !valid_date(end) || start > end { return Err(AppError::validation("A valid bounded date range is required.")); }
 let snapshots=snapshots::history(connection,start,end)?; let days: i64=connection.query_row("SELECT CAST(julianday(?2)-julianday(?1)+1 AS INTEGER)",params![start,end],|r|r.get(0)).map_err(AppError::database)?;
 let mut sum=MacroNutrients{energy_kcal_micros:0,protein_g_micros:0,carbohydrate_g_micros:0,fat_g_micros:0}; let mut daily=Vec::new(); let mut adherent=0;
 let goals=get_goals(connection)?;
 for snapshot in snapshots { let totals=snapshots::dashboard(connection,&snapshot.meal_date)?.totals; if let Some(g)=&goals { if g.calorie_target_micros > 0 && totals.energy_kcal_micros <= g.calorie_target_micros { adherent+=1; } } sum.energy_kcal_micros+=totals.energy_kcal_micros;sum.protein_g_micros+=totals.protein_g_micros;sum.carbohydrate_g_micros+=totals.carbohydrate_g_micros;sum.fat_g_micros+=totals.fat_g_micros;daily.push(DailyNutritionDashboard{meal_date:snapshot.meal_date,totals,meals:Vec::new()}); }
 let weights={ let mut s=connection.prepare("SELECT id,entry_date,weight_kg_micros FROM weight_entries WHERE entry_date BETWEEN ?1 AND ?2 ORDER BY entry_date").map_err(AppError::database)?; s.query_map(params![start,end],weight_from).map_err(AppError::database)?.collect::<Result<Vec<_>,_>>().map_err(AppError::database)? };
 let weight_change=if weights.len()>1 { Some(weights.last().unwrap().weight_kg_micros-weights.first().unwrap().weight_kg_micros) } else { None };
 Ok(AnalyticsSummary{start_date:start.into(),end_date:end.into(),days_in_range:days,averages:MacroNutrients{energy_kcal_micros:sum.energy_kcal_micros/days,protein_g_micros:sum.protein_g_micros/days,carbohydrate_g_micros:sum.carbohydrate_g_micros/days,fat_g_micros:sum.fat_g_micros/days},daily,weights,weight_change_kg_micros:weight_change,goal_adherence_percent:goals.and_then(|g|if g.calorie_target_micros>0 {Some((adherent as f64/days as f64)*100.0)}else{None})})
}
