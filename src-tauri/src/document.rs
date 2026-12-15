use crate::store::Store;
use dashed_model::{DocumentAction, Fault, Note, Reply};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use tauri::AppHandle;
#[cfg(not(target_os = "android"))]
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
enum Encoding {
    #[default]
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
enum Newline {
    #[default]
    Lf,
    CrLf,
    Cr,
}

#[derive(Default, Deserialize, Serialize)]
pub struct StoredNote {
    pub note: Note,
    encoding: Encoding,
    newline: Newline,
    #[serde(default)]
    link: Option<LinkedFile>,
}

const LIMIT: usize = 2 * 1024 * 1024;

pub fn check_text(text: &str) -> Reply<()> {
    if text.len() > LIMIT || text.contains('\0') {
        return Err(Fault::new("Use plain text smaller than 2 MiB."));
    }
    Ok(())
}

fn read_bytes(reader: impl Read) -> Reply<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .take((LIMIT * 2 + 3) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| Fault::new("The file is unavailable or cannot be read."))?;
    if bytes.len() > LIMIT * 2 + 2 {
        return Err(Fault::new("The document exceeds the size limit."));
    }
    Ok(bytes)
}

fn decode(bytes: &[u8]) -> Reply<(String, Encoding, Newline)> {
    let bad_text = || Fault::new("Open a UTF-8 or BOM-marked UTF-16 plain-text file.");
    let (text, style) = match bytes {
        [0xff, 0xfe, rest @ ..] | [0xfe, 0xff, rest @ ..] => {
            let (pairs, remainder) = rest.as_chunks::<2>();
            if !remainder.is_empty() {
                return Err(bad_text());
            }
            let little = bytes[0] == 0xff;
            let units: Vec<u16> = pairs
                .iter()
                .copied()
                .map(|pair| {
                    if little {
                        u16::from_le_bytes(pair)
                    } else {
                        u16::from_be_bytes(pair)
                    }
                })
                .collect();
            let style = if little {
                Encoding::Utf16Le
            } else {
                Encoding::Utf16Be
            };
            (String::from_utf16(&units).map_err(|_| bad_text())?, style)
        }
        [0xef, 0xbb, 0xbf, rest @ ..] => (
            String::from_utf8(rest.to_vec()).map_err(|_| bad_text())?,
            Encoding::Utf8Bom,
        ),
        _ => (
            String::from_utf8(bytes.to_vec()).map_err(|_| bad_text())?,
            Encoding::Utf8,
        ),
    };
    check_text(&text)?;
    let newline = text
        .find(['\r', '\n'])
        .map(|index| {
            if text[index..].starts_with("\r\n") {
                Newline::CrLf
            } else if text[index..].starts_with('\r') {
                Newline::Cr
            } else {
                Newline::Lf
            }
        })
        .unwrap_or(Newline::Lf);
    Ok((
        text.replace("\r\n", "\n").replace('\r', "\n"),
        style,
        newline,
    ))
}

fn encode(text: &str, style: Encoding, newline: Newline) -> Vec<u8> {
    let text = match newline {
        Newline::Lf => std::borrow::Cow::Borrowed(text),
        Newline::CrLf => text.replace('\n', "\r\n").into(),
        Newline::Cr => text.replace('\n', "\r").into(),
    };
    match style {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => [&[0xef, 0xbb, 0xbf], text.as_bytes()].concat(),
        Encoding::Utf16Le => [
            vec![0xff, 0xfe],
            text.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        ]
        .concat(),
        Encoding::Utf16Be => [
            vec![0xfe, 0xff],
            text.encode_utf16().flat_map(u16::to_be_bytes).collect(),
        ]
        .concat(),
    }
}

#[derive(Deserialize, Serialize)]
struct LinkedFile {
    uri: String,
    fingerprint: [u8; 32],
}

struct PickedFile {
    file: FilePath,
    name: Option<String>,
    writable: bool,
}

#[cfg(not(target_os = "android"))]
fn name_of(file: &FilePath) -> Option<String> {
    file.clone().into_path().ok().and_then(|path| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
    })
}

fn as_path(uri: &str) -> FilePath {
    if let Ok(url) = tauri::Url::parse(uri)
        && matches!(url.scheme(), "content" | "file")
    {
        return FilePath::Url(url);
    }
    FilePath::Path(uri.into())
}

#[cfg(target_os = "android")]
fn pick(app: &AppHandle, save: bool, name: Option<&str>) -> Reply<Option<PickedFile>> {
    use tauri::Manager;
    use tauri_plugin_dashed_device::Device;

    let selected = app.state::<Device>().pick_document(save, name)?;
    selected
        .map(|value| {
            let uri = value
                .get("path")
                .and_then(|path| path.as_str())
                .ok_or_else(|| Fault::new("The selected document has no file location."))?;
            Ok(PickedFile {
                file: as_path(uri),
                name: value
                    .get("name")
                    .and_then(|name| name.as_str())
                    .map(str::to_owned),
                writable: value
                    .get("writable")
                    .and_then(|writable| writable.as_bool())
                    .unwrap_or(false),
            })
        })
        .transpose()
}

#[cfg(not(target_os = "android"))]
fn pick(app: &AppHandle, save: bool, name: Option<&str>) -> Reply<Option<PickedFile>> {
    let dialog = app.dialog().file();
    let selected = if save {
        dialog
            .set_title("Save plain text")
            .set_file_name(name.unwrap_or("Untitled.txt"))
            .blocking_save_file()
    } else {
        dialog.set_title("Open plain text").blocking_pick_file()
    };
    Ok(selected.map(|file| PickedFile {
        name: name_of(&file),
        writable: !cfg!(target_os = "ios"),
        file,
    }))
}

fn io_error() -> Fault {
    Fault::new("Could not save to that location. Your draft is still available.")
}

fn conflict() -> Fault {
    Fault::new(
        "The linked document changed, moved, or became unreachable. Choose Save As to keep your draft.",
    )
}

fn read(app: &AppHandle, file: &FilePath) -> Reply<Vec<u8>> {
    let mut options = OpenOptions::new();
    options.read(true);
    let input = app
        .fs()
        .open(file.clone(), options)
        .map_err(|_| Fault::new("Could not access the selected document."))?;
    read_bytes(input)
}

fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn link_file(file: &PickedFile, bytes: &[u8]) -> Option<LinkedFile> {
    file.writable.then(|| LinkedFile {
        uri: file.file.to_string(),
        fingerprint: digest(bytes),
    })
}

fn write(app: &AppHandle, file: &FilePath, bytes: &[u8]) -> Reply<()> {
    if let FilePath::Path(path) = file {
        let parent = path.parent().ok_or_else(io_error)?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(|_| io_error())?;
        temporary
            .write_all(bytes)
            .and_then(|()| temporary.as_file().sync_all())
            .map_err(|_| io_error())?;
        temporary.persist(path).map_err(|_| io_error())?;
    } else {
        let mut options = OpenOptions::new();
        options.write(true).truncate(true);
        let mut output = app
            .fs()
            .open(file.clone(), options)
            .map_err(|_| io_error())?;
        output
            .write_all(bytes)
            .and_then(|()| output.flush())
            .map_err(|_| io_error())?;
    }
    Ok(())
}

#[cfg(not(target_os = "ios"))]
fn export(
    app: &AppHandle,
    name: &str,
    bytes: &[u8],
) -> Reply<Option<(String, Option<LinkedFile>)>> {
    let Some(selected) = pick(app, true, Some(name))? else {
        return Ok(None);
    };
    write(app, &selected.file, bytes)?;
    let reference = link_file(&selected, bytes);
    Ok(Some((
        selected.name.unwrap_or_else(|| name.to_owned()),
        reference,
    )))
}

#[cfg(target_os = "ios")]
fn export(
    app: &AppHandle,
    filename: &str,
    bytes: &[u8],
) -> Reply<Option<(String, Option<LinkedFile>)>> {
    use tauri::Manager;
    use tauri_plugin_dashed_device::Device;

    let directory = tempfile::tempdir().map_err(|_| io_error())?;
    let path = directory.path().join(filename);
    std::fs::write(&path, bytes).map_err(|_| io_error())?;
    let path = path.to_str().ok_or_else(io_error)?;
    let exported = app.state::<Device>().export_document(path)?;
    Ok(exported.then(|| (filename.to_owned(), None)))
}

pub fn action(
    app: &AppHandle,
    store: &Store,
    action: DocumentAction,
    revision: u64,
    discard: bool,
) -> Reply<Option<Note>> {
    let mut draft = store.note()?;
    if draft.note.revision != revision {
        return Err(Fault::new("The note changed. Try the action again."));
    }
    if draft.note.dirty && matches!(action, DocumentAction::New | DocumentAction::Open) && !discard
    {
        return Err(Fault::new("Confirm before replacing the current draft."));
    }

    match action {
        DocumentAction::New => draft = StoredNote::default(),
        DocumentAction::Open => {
            let Some(selected) = pick(app, false, None)? else {
                return Ok(None);
            };
            let bytes = read(app, &selected.file)?;
            let (text, encoding, newline) = decode(&bytes)?;
            let link = link_file(&selected, &bytes);
            draft = StoredNote {
                note: Note {
                    text,
                    name: Some(
                        selected
                            .name
                            .unwrap_or_else(|| "Imported text.txt".to_owned()),
                    ),
                    ..Note::default()
                },
                encoding,
                newline,
                link,
            };
        }
        DocumentAction::Save | DocumentAction::SaveAs => {
            let bytes = encode(&draft.note.text, draft.encoding, draft.newline);
            if matches!(action, DocumentAction::Save)
                && let Some(link) = &mut draft.link
            {
                let file = as_path(&link.uri);
                let current = read(app, &file).map_err(|_| conflict())?;
                if digest(&current) != link.fingerprint {
                    return Err(conflict());
                }
                write(app, &file, &bytes)?;
                link.fingerprint = digest(&bytes);
            } else {
                let name = draft
                    .note
                    .name
                    .as_deref()
                    .filter(|name| {
                        !name.is_empty()
                            && *name != "."
                            && *name != ".."
                            && !name.contains(['/', '\\', '\0'])
                    })
                    .unwrap_or("Untitled.txt");
                let Some((name, link)) = export(app, name, &bytes)? else {
                    return Ok(None);
                };
                draft.note.name = Some(name);
                draft.link = link;
            }
            draft.note.dirty = false;
        }
    }

    draft.note.revision = revision + 1;
    store.replace_note(revision, &draft)?;
    Ok(Some(draft.note))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_bom_and_crlf() {
        for encoding in [
            Encoding::Utf8,
            Encoding::Utf8Bom,
            Encoding::Utf16Le,
            Encoding::Utf16Be,
        ] {
            let text = "Dashed 🎵\nNotes\n";
            let bytes = encode(text, encoding, Newline::CrLf);
            let (decoded, format, newline) = decode(&bytes).unwrap();
            assert_eq!(decoded, text);
            assert_eq!(encode(&decoded, format, newline), bytes);
        }
        assert!(decode(&[0xff, 0xfe, 0]).is_err());
        assert!(decode(b"binary\0").is_err());
    }
}
