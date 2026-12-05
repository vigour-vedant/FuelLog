# FuelLog

A local-first nutrition tracking desktop application for macOS.

FuelLog is a personal project focused on tracking daily food intake, calories, macronutrients, weight and nutrition goals. It is built to keep everything in one place, with all application data stored locally.

## Features

- **Dashboard** – Daily overview of calories, macros and logged meals.
- **Food Database** – Create, edit and manage custom food entries.
- **Meal Logging** – Add foods, select servings and track quantities.
- **Nutrition Tracking** – Monitor daily calorie and macronutrient intake.
- **Weight Tracker** – Record weight and view historical trends.
- **Goals** – Set daily nutrition targets and target weight.
- **Analytics** – View daily, weekly and monthly nutrition summaries.
- **Settings** – Manage application preferences and data.
- **Backup & Restore** – Manage local SQLite database backups.
- **CSV Export** – Export supported application data.

## Tech Stack

| Technology | Purpose |
|---|---|
| Tauri 2 | Desktop application framework |
| React 19 | Frontend |
| TypeScript | Frontend development |
| Rust | Backend and application logic |
| SQLite | Local database |
| rusqlite | Rust–SQLite integration |
| Vite | Frontend build tool |
| CSS | Styling |

## Architecture

```text
FuelLog
  |
  +-- React + TypeScript
         |
         +-- Tauri Commands
                |
                +-- Rust Backend
                       |
                       +-- SQLite
```

The frontend communicates with the Rust backend through Tauri commands. Rust handles database operations, application logic and nutrition calculations.

## Local Storage

FuelLog uses SQLite for persistent local storage.

Database location:

```text
~/Library/Application Support/FuelLog/fuellog.sqlite
```

All application data remains on the local machine. Cloud synchronization is not currently implemented.

## Getting Started

### Prerequisites

- macOS
- Node.js and npm
- Rust and Cargo
- Xcode Command Line Tools

### Installation

Clone the repository:

```bash
git clone https://github.com/vigour-vedant/FuelLog.git
```

Navigate to the project:

```bash
cd FuelLog
```

Install dependencies:

```bash
npm install
```

### Development

Start the application:

```bash
npm run tauri dev
```

Build the frontend:

```bash
npm run build
```

## Project Status

FuelLog is currently under active development.

The core application structure and major tracking features have been implemented. However, the project is not yet complete, and several features still require testing, refinement and improvements.

A standalone macOS `.app` and `.dmg` release has not yet been packaged.

### Work in Progress

- Application-wide testing and bug fixes
- Database reliability and error handling
- Improvements to backup and restore
- Completion of remaining application sections
- macOS application packaging
- First `.dmg` release

## Made by

**Vedant Salunkhe**
