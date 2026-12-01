pub mod calculations;
pub mod connection;
pub mod error;
pub mod foods;
pub mod meals;
pub mod migrations;
pub mod snapshots;
pub mod tracking;
pub mod maintenance;

use std::sync::Mutex;

use rusqlite::Connection;

pub struct DatabaseState {
    pub connection: Mutex<Connection>,
}

#[cfg(test)]
mod tests;
