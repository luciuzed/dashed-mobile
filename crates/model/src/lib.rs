use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub const MAX_NOTE_BYTES: usize = 2 * 1024 * 1024;

pub fn valid_note_text(text: &str) -> bool {
    text.len() <= MAX_NOTE_BYTES && !text.contains('\0')
}

pub const MAX_IMAGES: usize = 16;
pub const MAX_IMAGE_SIZE: usize = 4 * 1024 * 1024;

#[derive(Debug, Deserialize, Serialize)]
pub struct Fault {
    pub message: String,
}

impl Fault {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

pub type Reply<T> = Result<T, Fault>;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    System,
    Light,
    #[default]
    Dark,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Widget {
    Clock,
    Media,
    Tasks,
    Note,
    Calendar,
    Focus,
    Stats,
    Image(u8),
}

impl Widget {
    pub const DEFAULT: [Self; 7] = [
        Self::Clock,
        Self::Focus,
        Self::Media,
        Self::Stats,
        Self::Tasks,
        Self::Note,
        Self::Calendar,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Clock => "clock",
            Self::Media => "media",
            Self::Tasks => "tasks",
            Self::Note => "note",
            Self::Calendar => "calendar",
            Self::Focus => "focus",
            Self::Stats => "stats",
            Self::Image(_) => "image",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Clock => "Clock",
            Self::Media => "Now Playing",
            Self::Tasks => "Tasks",
            Self::Note => "Notepad",
            Self::Calendar => "Calendar",
            Self::Focus => "Focus timer",
            Self::Stats => "System stats",
            Self::Image(_) => "Image",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WidgetRect {
    pub widget: Widget,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub z: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<WidgetImage>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WidgetImage {
    pub name: String,
    pub source: Arc<str>,
    pub cropped: bool,
}

impl WidgetImage {
    fn valid(&self) -> bool {
        if self.name.trim().is_empty()
            || self.name.len() > 1024
            || self.source.len() > MAX_IMAGE_SIZE
        {
            return false;
        }
        const FORMATS: [(&str, &str); 3] = [
            ("data:image/webp;base64,", "UklGR"),
            ("data:image/png;base64,", "iVBORw0KGgo"),
            ("data:image/jpeg;base64,", "/9j/"),
        ];
        for (prefix, signature) in FORMATS {
            if let Some(data) = self.source.strip_prefix(prefix) {
                return data.starts_with(signature)
                    && data
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"+/=".contains(&byte));
            }
        }
        false
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub theme: Theme,
    pub layout: Vec<WidgetRect>,
    pub calendar_enabled: bool,
    pub calendar_ids: Option<Vec<String>>,
}

impl WidgetRect {
    fn is_valid(&self) -> bool {
        let (min_width, min_height) = match (self.widget, &self.image) {
            (Widget::Image(id), Some(image)) if usize::from(id) < MAX_IMAGES && image.valid() => {
                (84.0, 72.0)
            }
            (Widget::Image(_), _) | (_, Some(_)) => return false,
            _ => (132.0, 96.0),
        };
        (1..=Widget::DEFAULT.len() + MAX_IMAGES).contains(&self.z)
            && (0.0..=12_000.0).contains(&self.x)
            && (0.0..=12_000.0).contains(&self.y)
            && (min_width..=4_000.0).contains(&self.width)
            && (min_height..=4_000.0).contains(&self.height)
    }
}

impl Preferences {
    pub fn validate_layout(&self) -> Reply<()> {
        let mut widgets = Vec::new();
        let mut layers = Vec::new();
        for rect in &self.layout {
            if widgets.contains(&rect.widget) || layers.contains(&rect.z) || !rect.is_valid() {
                return Err(Fault::new(
                    "The arrangement contains invalid widget positions.",
                ));
            }
            widgets.push(rect.widget);
            layers.push(rect.z);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    pub cpu: Option<f64>,
    pub cpu_label: String,
    pub ram_used: u64,
    pub ram_total: u64,
    pub ram_label: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Note {
    pub text: String,
    pub name: Option<String>,
    pub dirty: bool,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DocumentAction {
    New,
    Open,
    Save,
    SaveAs,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Platform {
    Android,
    Ios,
    Desktop,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Dashboard {
    pub tasks: Vec<Task>,
    pub note: Note,
    pub preferences: Preferences,
    pub platform: Platform,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CalendarSource {
    pub id: String,
    pub title: String,
    pub account: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgendaEvent {
    pub id: String,
    pub calendar_id: String,
    pub title: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub all_day_start: Option<String>,
    pub all_day_end: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Agenda {
    pub accessible: bool,
    pub sources: Vec<CalendarSource>,
    pub events: Vec<AgendaEvent>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PlaybackAction {
    Previous,
    Play,
    Pause,
    Next,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playback {
    pub accessible: bool,
    pub session: Option<String>,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub actions: Vec<PlaybackAction>,
    pub artwork: Option<String>,
}
