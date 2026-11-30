use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct AppError {
    pub code: String,
    pub message: String,
}

impl AppError {
    pub fn database(error: impl std::fmt::Display) -> Self {
        eprintln!("database error: {error}");
        Self { code: "database".into(), message: "The local database operation could not be completed.".into() }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self { code: "validation".into(), message: message.into() }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self { code: "not_found".into(), message: message.into() }
    }
}

impl From<AppError> for String {
    fn from(error: AppError) -> Self { format!("{}: {}", error.code, error.message) }
}
