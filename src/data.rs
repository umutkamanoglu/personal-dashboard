use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskItem {
    pub title: String,
    pub done: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgendaItem {
    pub time: String,
    pub title: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HomeWidget {
    Tasks,
    QuickNote,
    Agenda,
    Focus,
    System,
}

impl HomeWidget {
    pub const ALL: [Self; 5] = [
        Self::Tasks,
        Self::QuickNote,
        Self::Agenda,
        Self::Focus,
        Self::System,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Tasks => "Görev özeti",
            Self::QuickNote => "Hızlı not",
            Self::Agenda => "Ajanda",
            Self::Focus => "Odak oturumu",
            Self::System => "Sistem durumu",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Tasks => "Bugünkü işlerini takip et.",
            Self::QuickNote => "Aklına gelenleri hemen kaydet.",
            Self::Agenda => "Günün planını gözden geçir.",
            Self::Focus => "Dikkatini topla ve ara ver.",
            Self::System => "Cihaz ve uygulama bilgileri.",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Tasks => "✓",
            Self::QuickNote => "▤",
            Self::Agenda => "▦",
            Self::Focus => "◷",
            Self::System => "◈",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ColorScheme {
    #[default]
    Default,
    Catppuccin,
    Dracula,
    Nord,
}

impl ColorScheme {
    pub const ALL: [Self; 4] = [Self::Default, Self::Catppuccin, Self::Dracula, Self::Nord];

    pub fn title(self) -> &'static str {
        match self {
            Self::Default => "GPUI varsayılanı",
            Self::Catppuccin => "Catppuccin",
            Self::Dracula => "Dracula",
            Self::Nord => "Nord",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DashboardData {
    pub dark_theme: bool,
    pub color_scheme: ColorScheme,
    pub widgets: Vec<HomeWidget>,
    pub tasks: Vec<TaskItem>,
    pub notes: Vec<String>,
    pub agenda: Vec<AgendaItem>,
}

impl Default for DashboardData {
    fn default() -> Self {
        Self {
            dark_theme: true,
            color_scheme: ColorScheme::Default,
            widgets: HomeWidget::ALL.to_vec(),
            tasks: Vec::new(),
            notes: Vec::new(),
            agenda: Vec::new(),
        }
    }
}

impl DashboardData {
    pub fn load() -> Self {
        let path = Self::storage_path();
        match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(data) => data,
                Err(error) => {
                    eprintln!("Dashboard verisi okunamadı ({}): {error}", path.display());
                    Self::default()
                }
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(error) => {
                eprintln!("Dashboard verisi açılamadı ({}): {error}", path.display());
                Self::default()
            }
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let path = Self::storage_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        fs::write(path, bytes)
    }

    fn storage_path() -> PathBuf {
        if let Some(app_data) = std::env::var_os("APPDATA") {
            return Path::new(&app_data)
                .join("PersonalDashboard")
                .join("dashboard.json");
        }

        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join(".local")
            .join("share")
            .join("personal-dashboard")
            .join("dashboard.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_workspace_starts_with_all_five_widgets() {
        let data = DashboardData::default();
        assert_eq!(data.widgets, HomeWidget::ALL);
        assert!(data.tasks.is_empty());
        assert!(data.notes.is_empty());
        assert!(data.agenda.is_empty());
    }

    #[test]
    fn workspace_data_round_trips_through_json() {
        let mut data = DashboardData::default();
        data.tasks.push(TaskItem {
            title: "İlk görev".to_string(),
            done: true,
        });
        data.agenda.push(AgendaItem {
            time: "09:30".to_string(),
            title: "Planlama".to_string(),
        });

        let encoded = serde_json::to_vec(&data).expect("serialize workspace");
        let decoded: DashboardData =
            serde_json::from_slice(&encoded).expect("deserialize workspace");
        assert_eq!(decoded.tasks, data.tasks);
        assert_eq!(decoded.agenda, data.agenda);
        assert_eq!(decoded.widgets, data.widgets);
        assert_eq!(decoded.color_scheme, data.color_scheme);
    }

    #[test]
    fn old_workspace_files_default_to_the_builtin_color_scheme() {
        let encoded = serde_json::to_vec(&DashboardData::default()).expect("serialize workspace");
        let mut value: serde_json::Value =
            serde_json::from_slice(&encoded).expect("parse workspace JSON");
        value
            .as_object_mut()
            .expect("workspace object")
            .remove("color_scheme");

        let decoded: DashboardData =
            serde_json::from_value(value).expect("deserialize older workspace");
        assert_eq!(decoded.color_scheme, ColorScheme::Default);
    }
}
