use crate::document::{StoredNote, check_text};
use dashed_model::{Fault, Note, Preferences, Reply, Task};
use rusqlite::{Connection, OptionalExtension, params};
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
        let initialize = || -> rusqlite::Result<Connection> {
            if let Some(directory) = path.parent() {
                std::fs::create_dir_all(directory)
                    .map_err(|_| rusqlite::Error::InvalidPath(path.to_path_buf()))?;
            }
            let mut db = Connection::open(path)?;
            db.busy_timeout(Duration::from_secs(3))?;
            let version: i64 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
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
        };

        initialize().map_err(|_| {
            Fault::new(format!(
                "Could not open local data at {}. The data file was retained.",
                path.display()
            ))
        })
    }

    fn access<T>(&self, operation: impl FnOnce(&Connection) -> Reply<T>) -> Reply<T> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| Fault::new("Restart Dashed to reopen local storage."))?;
        if connection.is_none() {
            *connection = Some(Self::open(&self.path)?);
        }
        operation(connection.as_ref().expect("initialized connection"))
    }

    pub fn tasks(&self) -> Reply<Vec<Task>> {
        self.access(read_tasks)
    }

    pub fn change_task(
        &self,
        id: Option<i64>,
        title: Option<String>,
        done: Option<bool>,
        remove: bool,
    ) -> Reply<Vec<Task>> {
        let title = title.map(|title| title.trim().to_owned());
        if let Some(title) = &title
            && (title.is_empty() || title.len() > 1000 || title.contains(['\r', '\n', '\0']))
        {
            return Err(Fault::new("Enter one line of text up to 1,000 bytes."));
        }
        self.access(|db| {
            let changed = match (id, title, done, remove) {
                (None, Some(title), None, false) => {
                    db.execute("INSERT INTO tasks (title) VALUES (?)", [title])
                }
                (Some(id), Some(title), None, false) => db.execute(
                    "UPDATE tasks SET title = ? WHERE id = ?",
                    params![title, id],
                ),
                (Some(id), None, Some(done), false) => {
                    db.execute("UPDATE tasks SET done = ? WHERE id = ?", params![done, id])
                }
                (Some(id), None, None, true) => db.execute("DELETE FROM tasks WHERE id = ?", [id]),
                _ => return Err(Fault::new("Choose a valid task action.")),
            }
            .map_err(db_error)?;
            if changed == 0 {
                return Err(Fault::new("This task no longer exists."));
            }
            read_tasks(db)
        })
    }

    pub fn preferences(&self) -> Reply<Preferences> {
        self.access(|db| read_json(db, "SELECT body FROM preferences WHERE id = 1"))
    }

    pub fn set_preferences(&self, prefs: Preferences) -> Reply<Preferences> {
        prefs.validate_layout()?;
        self.access(|db| write_json(db, "INSERT INTO preferences VALUES (1, ?) ON CONFLICT(id) DO UPDATE SET body = excluded.body", &prefs))?;
        Ok(prefs)
    }

    pub fn note(&self) -> Reply<StoredNote> {
        self.access(read_note)
    }

    pub fn replace_note(&self, revision: u64, note: &StoredNote) -> Reply<()> {
        self.access(|db| {
            if read_note(db)?.note.revision != revision {
                return Err(stale_note());
            }
            put_note(db, note)
        })
    }

    pub fn save_draft(&self, text: String, revision: u64) -> Reply<Note> {
        check_text(&text)?;
        self.access(|db| {
            let mut draft = read_note(db)?;
            if revision < draft.note.revision
                || (revision == draft.note.revision && text != draft.note.text)
            {
                return Err(stale_note());
            }
            if revision > draft.note.revision {
                draft.note.dirty |= draft.note.text != text;
                draft.note.text = text;
                draft.note.revision = revision;
                put_note(db, &draft)?;
            }
            Ok(draft.note)
        })
    }
}

fn stale_note() -> Fault {
    Fault::new("The note changed. Try the action again.")
}

fn read_tasks(db: &Connection) -> Reply<Vec<Task>> {
    let mut query = db
        .prepare("SELECT id, title, done FROM tasks ORDER BY id DESC")
        .map_err(db_error)?;
    query
        .query_map([], |row| {
            Ok(Task {
                id: row.get(0)?,
                title: row.get(1)?,
                done: row.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error)
}

fn read_note(db: &Connection) -> Reply<StoredNote> {
    read_json(db, "SELECT body FROM note_draft WHERE id = 1")
}

fn put_note(db: &Connection, draft: &StoredNote) -> Reply<()> {
    write_json(
        db,
        "INSERT INTO note_draft VALUES (1, ?) ON CONFLICT(id) DO UPDATE SET body = excluded.body",
        draft,
    )
}

fn read_json<T: Default + serde::de::DeserializeOwned>(db: &Connection, sql: &str) -> Reply<T> {
    let body: Option<String> = db
        .query_row(sql, [], |row| row.get(0))
        .optional()
        .map_err(db_error)?;
    body.map(|value| {
        serde_json::from_str(&value).map_err(|_| Fault::new("Stored data could not be read."))
    })
    .transpose()
    .map(Option::unwrap_or_default)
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

    #[test]
    fn keeps_latest_draft_and_tasks_after_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("mobile.sqlite3");
        let store = Store::new(path.clone());
        let tasks = store
            .change_task(None, Some("  Pack charger  ".into()), None, false)
            .unwrap();
        let id = tasks[0].id;
        store
            .change_task(Some(id), None, Some(true), false)
            .unwrap();
        store.save_draft("Current".into(), 4).unwrap();
        assert!(store.save_draft("Stale".into(), 3).is_err());
        assert!(store.replace_note(3, &StoredNote::default()).is_err());
        let mut prefs = store.preferences().unwrap();
        prefs.theme = dashed_model::Theme::Light;
        store.set_preferences(prefs).unwrap();
        drop(store);
        let reopened = Store::new(path.clone());
        assert_eq!(reopened.note().unwrap().note.text, "Current");
        assert_eq!(reopened.tasks().unwrap()[0].title, "Pack charger");
        assert!(reopened.tasks().unwrap()[0].done);
        assert_eq!(
            reopened.preferences().unwrap().theme,
            dashed_model::Theme::Light
        );
    }
}
