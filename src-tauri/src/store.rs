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
        let title = title.map(validate_task_title).transpose()?;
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
        let sql = "INSERT INTO preferences VALUES (1, ?)
                   ON CONFLICT(id) DO UPDATE SET body = excluded.body";
        self.access(|db| write_json(db, sql, &prefs))?;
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
            // A delayed autosave can arrive after the editor flushed the same change.
            if revision == draft.note.revision && text == draft.note.text {
                return Ok(draft.note);
            }
            if revision <= draft.note.revision {
                return Err(stale_note());
            }

            draft.note.dirty |= draft.note.text != text;
            draft.note.text = text;
            draft.note.revision = revision;
            put_note(db, &draft)?;
            Ok(draft.note)
        })
    }
}

fn stale_note() -> Fault {
    Fault::new("The note changed. Try the action again.")
}

fn validate_task_title(title: String) -> Reply<String> {
    const MAX_TITLE_BYTES: usize = 1_000;
    let title = title.trim();
    if title.is_empty() || title.len() > MAX_TITLE_BYTES || title.contains(['\r', '\n', '\0']) {
        return Err(Fault::new("Enter one line of text up to 1,000 bytes."));
    }
    Ok(title.to_owned())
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

    #[test]
    fn renaming_a_completed_task_preserves_its_status() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("dashboard.sqlite3");
        let store = Store::new(path.clone());
        let added = store
            .change_task(None, Some("  Pack  ".into()), None, false)
            .unwrap();
        assert_eq!(added[0].title, "Pack");
        let id = added[0].id;

        store
            .change_task(Some(id), None, Some(true), false)
            .unwrap();
        store
            .change_task(Some(id), Some("Pack bag".into()), None, false)
            .unwrap();
        drop(store);

        let reopened = Store::new(path);
        let tasks = reopened.tasks().unwrap();
        assert_eq!(tasks[0].id, id);
        assert_eq!(tasks[0].title, "Pack bag");
        assert!(tasks[0].done);
    }

    #[test]
    fn removing_a_task_is_permanent() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("dashboard.sqlite3");
        let store = Store::new(path.clone());
        let added = store
            .change_task(None, Some("Call Sam".into()), None, false)
            .unwrap();
        let id = added[0].id;

        store.change_task(Some(id), None, None, true).unwrap();
        drop(store);

        let reopened = Store::new(path);
        assert!(reopened.tasks().unwrap().is_empty());
        assert!(
            reopened
                .change_task(Some(id), None, Some(true), false)
                .is_err()
        );
    }

    #[test]
    fn the_task_limit_counts_utf8_bytes_after_trimming() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("dashboard.sqlite3"));
        let title = "é".repeat(500);

        let padded = format!(" {title} ");
        let tasks = store.change_task(None, Some(padded), None, false).unwrap();
        assert_eq!(tasks[0].title, title);

        let too_long = format!("{title}x");
        assert!(
            store
                .change_task(Some(tasks[0].id), Some(too_long), None, false)
                .is_err()
        );
        assert_eq!(store.tasks().unwrap()[0].title, title);
    }

    #[test]
    fn titles_must_fit_on_one_line_and_within_one_thousand_bytes() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("dashboard.sqlite3"));
        for title in ["  ".into(), "A\nB".into(), "A\0B".into(), "é".repeat(501)] {
            let result = store.change_task(None, Some(title), None, false);
            assert!(result.is_err());
        }
        assert!(store.tasks().unwrap().is_empty());
    }

    #[test]
    fn retrying_the_same_draft_revision_does_not_advance_it() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("dashboard.sqlite3"));
        store.save_draft("Board at pier 6".into(), 4).unwrap();

        let retry = store.save_draft("Board at pier 6".into(), 4).unwrap();

        assert_eq!(retry.revision, 4);
        assert!(retry.dirty);
        assert_eq!(store.note().unwrap().note.text, "Board at pier 6");
    }

    #[test]
    fn a_late_save_cannot_replace_a_newer_draft() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("dashboard.sqlite3");
        let store = Store::new(path.clone());
        store.save_draft("Current".into(), 4).unwrap();

        assert!(store.save_draft("Old".into(), 3).is_err());
        assert!(store.save_draft("Different".into(), 4).is_err());
        drop(store);

        let reopened = Store::new(path);
        let saved = reopened.note().unwrap().note;
        assert_eq!(saved.text, "Current");
        assert_eq!(saved.revision, 4);
        assert!(saved.dirty);
    }

    #[test]
    fn rejects_binary_and_oversize_drafts_without_replacing_the_text() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("dashboard.sqlite3"));
        store.save_draft("Original".into(), 1).unwrap();

        assert!(store.save_draft("A\0B".into(), 2).is_err());
        let oversized = "é".repeat(1024 * 1024 + 1);
        assert!(store.save_draft(oversized, 3).is_err());

        let saved = store.note().unwrap().note;
        assert_eq!(saved.text, "Original");
    }

    #[test]
    fn rejecting_a_remote_image_keeps_the_saved_photo() {
        use dashed_model::{Widget, WidgetImage, WidgetRect};

        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("dashboard.sqlite3");
        let store = Store::new(path.clone());
        let mut prefs = Preferences::default();
        let photo = WidgetImage {
            name: "Map.webp".into(),
            source:
                "data:image/webp;base64,UklGRiIAAABXRUJQVlA4IBYAAAAwAQCdASoBAAEADsD+JaQAA3AAAAAA"
                    .into(),
            cropped: true,
        };
        prefs.layout.push(WidgetRect {
            widget: Widget::Image(0),
            x: 0.0,
            y: 120.0,
            z: 1,
            width: 180.0,
            height: 96.0,
            image: Some(photo.clone()),
        });
        store.set_preferences(prefs.clone()).unwrap();

        let changed = prefs.layout[0].image.as_mut().unwrap();
        changed.source = "https://example.org/map.webp".into();
        assert!(store.set_preferences(prefs).is_err());
        drop(store);

        let reopened = Store::new(path);
        let saved = reopened.preferences().unwrap();
        assert_eq!(saved.layout[0].image, Some(photo));
    }

    #[test]
    fn an_old_file_picker_cannot_replace_a_newer_draft() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("dashboard.sqlite3"));
        store.save_draft("New text".into(), 5).unwrap();

        let replacement = StoredNote::default();
        assert!(store.replace_note(4, &replacement).is_err());
        assert_eq!(store.note().unwrap().note.text, "New text");
    }
}
