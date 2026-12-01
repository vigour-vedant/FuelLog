use std::{fs, path::{Path, PathBuf}, time::Duration};
use rusqlite::{backup::Backup, Connection};
use crate::{database::{connection, error::AppError, DatabaseState}, models::DatabaseInfo};

fn backup_connection(source: &Connection, destination: &Path) -> Result<(), AppError> {
    if destination.exists() { return Err(AppError::validation("The selected file already exists. Choose a new filename.")); }
    let mut target = Connection::open(destination).map_err(AppError::database)?;
    Backup::new(source, &mut target).map_err(AppError::database)?.run_to_completion(256, Duration::from_millis(10), None).map_err(AppError::database)
}
fn timestamp() -> String { chrono_like_now() }
fn chrono_like_now() -> String { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs().to_string()).unwrap_or_else(|_| "backup".into()) }
fn validate_database(path: &Path) -> Result<(), AppError> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|_| AppError::validation("The selected file is not a readable SQLite database."))?;
    let integrity: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0)).map_err(AppError::database)?;
    if integrity != "ok" { return Err(AppError::validation("The selected database failed SQLite integrity validation.")); }
    let exists: i64 = db.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='schema_migrations'", [], |r| r.get(0)).map_err(AppError::database)?;
    if exists != 1 { return Err(AppError::validation("The selected database is not a FuelLog backup.")); } Ok(())
}
pub fn info(app: &tauri::AppHandle) -> Result<DatabaseInfo, AppError> { let path=connection::resolve_database_path(app)?; Ok(DatabaseInfo { path:path.display().to_string(), size_bytes:fs::metadata(&path).map(|m|m.len()).unwrap_or(0), app_version:env!("CARGO_PKG_VERSION").into() }) }
pub fn backup(state: &DatabaseState, destination: &str) -> Result<(), AppError> { let path=Path::new(destination); if path.extension().and_then(|e|e.to_str()) != Some("sqlite") { return Err(AppError::validation("Backups must use a .sqlite filename.")); } let guard=state.connection.lock().map_err(|_|AppError::database("database unavailable"))?; backup_connection(&guard,path) }
pub fn restore(app: &tauri::AppHandle, state: &DatabaseState, source: &str) -> Result<String, AppError> {
    let source=Path::new(source); validate_database(source)?; let target=connection::resolve_database_path(app)?; let parent=target.parent().ok_or_else(||AppError::database("database path has no parent"))?;
    let automatic=parent.join(format!("fuellog-pre-restore-{}.sqlite",timestamp())); let staged=parent.join(format!(".fuellog-restore-{}.sqlite",timestamp()));
    let mut guard=state.connection.lock().map_err(|_|AppError::database("database unavailable"))?;
    backup_connection(&guard,&automatic)?;
    { let source_connection=Connection::open_with_flags(source, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(AppError::database)?; backup_connection(&source_connection,&staged)?; }
    guard.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").map_err(AppError::database)?;
    let old=std::mem::replace(&mut *guard, Connection::open_in_memory().map_err(AppError::database)?); drop(old);
    for suffix in ["", "-wal", "-shm"] { let candidate=PathBuf::from(format!("{}{}",target.display(),suffix)); if candidate.exists() { fs::remove_file(candidate).map_err(AppError::database)?; } }
    fs::rename(&staged,&target).map_err(AppError::database)?;
    *guard=connection::open_database_at(&target)?;
    Ok(automatic.display().to_string())
}
fn csv(value: impl AsRef<str>) -> String { format!("\"{}\"", value.as_ref().replace('"', "\"\"")) }
pub fn export(state: &DatabaseState, kind: &str, destination: &str) -> Result<(), AppError> {
    let path=Path::new(destination); if path.extension().and_then(|e|e.to_str()) != Some("csv") { return Err(AppError::validation("Exports must use a .csv filename.")); }
    let db=state.connection.lock().map_err(|_|AppError::database("database unavailable"))?; let mut out=String::new();
    match kind {
        "foods" => { out.push_str("id,name,brand,barcode,source,notes\n"); let mut q=db.prepare("SELECT id,name,COALESCE(brand,''),COALESCE(barcode,''),source,COALESCE(notes,'') FROM foods WHERE deleted_at IS NULL ORDER BY name").map_err(AppError::database)?; let rows=q.query_map([],|r|Ok(vec![r.get::<_,String>(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?])).map_err(AppError::database)?; for row in rows { out.push_str(&row.map_err(AppError::database)?.iter().map(csv).collect::<Vec<_>>().join(","));out.push('\n'); } }
        "meals" => { out.push_str("meal_id,meal_date,meal_type,meal_name,entry_id,food_name,consumed_grams\n"); let mut q=db.prepare("SELECT m.id,m.meal_date,m.meal_type,COALESCE(m.name,''),e.id,e.food_name_snapshot,printf('%.6f',e.consumed_grams_micros/1000000.0) FROM meals m LEFT JOIN meal_entries e ON e.meal_id=m.id ORDER BY m.meal_date,m.created_at,e.created_at").map_err(AppError::database)?; let rows=q.query_map([],|r|Ok(vec![r.get::<_,String>(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?])).map_err(AppError::database)?; for row in rows { out.push_str(&row.map_err(AppError::database)?.iter().map(csv).collect::<Vec<_>>().join(","));out.push('\n'); } }
        "weights" => { out.push_str("date,weight_kg\n"); let mut q=db.prepare("SELECT entry_date,printf('%.6f',weight_kg_micros/1000000.0) FROM weight_entries ORDER BY entry_date").map_err(AppError::database)?; let rows=q.query_map([],|r|Ok(vec![r.get::<_,String>(0)?,r.get(1)?])).map_err(AppError::database)?; for row in rows { out.push_str(&row.map_err(AppError::database)?.iter().map(csv).collect::<Vec<_>>().join(","));out.push('\n'); } }
        "goals" => { out.push_str("calorie_target,protein_target_g,carbohydrate_target_g,fat_target_g,target_weight_kg\n"); let mut q=db.prepare("SELECT printf('%.6f',calorie_target_micros/1000000.0),printf('%.6f',protein_target_micros/1000000.0),printf('%.6f',carbohydrate_target_micros/1000000.0),printf('%.6f',fat_target_micros/1000000.0),CASE WHEN target_weight_kg_micros IS NULL THEN '' ELSE printf('%.6f',target_weight_kg_micros/1000000.0) END FROM goals WHERE id=1").map_err(AppError::database)?; let rows=q.query_map([],|r|Ok(vec![r.get::<_,String>(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?])).map_err(AppError::database)?; for row in rows { out.push_str(&row.map_err(AppError::database)?.iter().map(csv).collect::<Vec<_>>().join(","));out.push('\n'); } }
        _ => return Err(AppError::validation("Unknown export type.")),
    } fs::write(path,out).map_err(AppError::database)
}
