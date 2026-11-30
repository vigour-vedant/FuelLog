use std::{fs, path::{Path, PathBuf}};

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use super::{error::AppError, migrations};

pub const DATABASE_DIRECTORY: &str = "FuelLog";
pub const DATABASE_FILENAME: &str = "fuellog.sqlite";

pub fn database_path_from_data_dir(data_dir: &Path) -> PathBuf {
    data_dir.join(DATABASE_DIRECTORY).join(DATABASE_FILENAME)
}

pub fn resolve_database_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let data_dir = app.path().data_dir().map_err(AppError::database)?;
    #[cfg(target_os = "macos")]
    {
        let expected = app.path().home_dir().map_err(AppError::database)?.join("Library").join("Application Support");
        if data_dir != expected { return Err(AppError::database(format!("unexpected macOS data directory: {}", data_dir.display()))); }
    }
    Ok(database_path_from_data_dir(&data_dir))
}

pub fn open_database_at(path: &Path) -> Result<Connection, AppError> {
    let parent = path.parent().ok_or_else(|| AppError::database("database path has no parent directory"))?;
    fs::create_dir_all(parent).map_err(AppError::database)?;
    let connection = Connection::open(path).map_err(AppError::database)?;
    connection.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA busy_timeout = 5000;",
    ).map_err(AppError::database)?;
    migrations::apply_all(&connection)?;
    Ok(connection)
}

pub fn initialize(app: &AppHandle) -> Result<Connection, AppError> {
    let path = resolve_database_path(app)?;
    open_database_at(&path)
}
