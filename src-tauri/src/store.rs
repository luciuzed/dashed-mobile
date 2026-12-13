use dashed_model::{Fault, Preferences, Reply};
use rusqlite::{Connection, OptionalExtension};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

pub struct Store {
    path: PathBuf,
    connection: Mutex<Option<Connection>>,
}

fn db_error(_: rusqlite::Error) -> Fault {
    Fault::new("The local database could not complete that change.")
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            connection: Mutex::new(None),
        }
    }

    fn open(path: &Path) -> Reply<Connection> {
        Self::open_database(path).map_err(|_| {
            Fault::new(format!(
                "Could not open local data at {}. The data file was retained.",
                path.display()
            ))
        })
    }

    fn open_database(path: &Path) -> rusqlite::Result<Connection> {
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory)
                .map_err(|_| rusqlite::Error::InvalidPath(path.to_path_buf()))?;
        }
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(3))?;
        let version: i64 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
        // Check compatibility before enabling WAL or changing the schema.
        if version > 1 {
            return Err(rusqlite::Error::InvalidQuery);
        }
        db.pragma_update(None, "journal_mode", "WAL")?;
        if version == 0 {
            let tx = db.transaction()?;
            tx.execute_batch(
                "CREATE TABLE tasks (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    title TEXT NOT NULL,
                    done INTEGER NOT NULL DEFAULT 0 CHECK (done IN (0, 1))
                );
                CREATE TABLE preferences (id INTEGER PRIMARY KEY CHECK (id = 1), body TEXT NOT NULL);
                CREATE TABLE note_draft (id INTEGER PRIMARY KEY CHECK (id = 1), body TEXT NOT NULL);
                PRAGMA user_version = 1;",
            )?;
            tx.commit()?;
        }
        Ok(db)
    }

    fn access<T>(&self, operation: impl FnOnce(&Connection) -> Reply<T>) -> Reply<T> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| Fault::new("Restart Dashed to reopen local storage."))?;
        if let Some(db) = connection.as_ref() {
            return operation(db);
        }
        let db = Self::open(&self.path)?;
        operation(connection.insert(db))
    }

    pub fn preferences(&self) -> Reply<Preferences> {
        self.access(|db| read_json(db, "SELECT body FROM preferences WHERE id = 1"))
    }

    pub fn set_preferences(&self, prefs: Preferences) -> Reply<Preferences> {
        prefs.validate_layout()?;
        let sql = "INSERT INTO preferences VALUES (1, ?)
                   ON CONFLICT(id) DO UPDATE SET body = excluded.body";
        self.access(|db| write_json(db, sql, &prefs))?;
        Ok(prefs)
    }
}

fn read_json<T: Default + serde::de::DeserializeOwned>(db: &Connection, sql: &str) -> Reply<T> {
    let body: Option<String> = db
        .query_row(sql, [], |row| row.get(0))
        .optional()
        .map_err(db_error)?;
    let Some(body) = body else {
        return Ok(T::default());
    };
    serde_json::from_str(&body).map_err(|_| Fault::new("Stored data could not be read."))
}

fn write_json(db: &Connection, sql: &str, value: &impl serde::Serialize) -> Reply<()> {
    let body =
        serde_json::to_string(value).map_err(|_| Fault::new("This change could not be stored."))?;
    db.execute(sql, [body]).map_err(db_error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use dashed_model::Theme;

    #[test]
    fn appearance_survives_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("dashboard.sqlite3");
        let store = Store::new(path.clone());
        let mut preferences = store.preferences().unwrap();
        assert_eq!(preferences.theme, Theme::Dark);

        preferences.theme = Theme::Light;
        store.set_preferences(preferences).unwrap();
        drop(store);

        let reopened = Store::new(path);
        assert_eq!(reopened.preferences().unwrap().theme, Theme::Light);
    }

    #[test]
    fn a_newer_database_is_left_alone() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("dashboard.sqlite3");
        let db = Connection::open(&path).unwrap();
        db.pragma_update(None, "user_version", 2).unwrap();
        drop(db);

        let store = Store::new(path.clone());
        assert!(store.preferences().is_err());

        let reopened = Connection::open(path).unwrap();
        let version: i32 = reopened
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 2);
    }
}
