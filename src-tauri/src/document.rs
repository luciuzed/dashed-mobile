use dashed_model::{Fault, Note, Reply};
use serde::{Deserialize, Serialize};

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

pub fn check_text(text: &str) -> Reply<()> {
    if !dashed_model::valid_note_text(text) {
        return Err(Fault::new("Use plain text smaller than 2 MiB."));
    }
    Ok(())
}

#[derive(Deserialize, Serialize)]
struct LinkedFile {
    uri: String,
    fingerprint: [u8; 32],
}
