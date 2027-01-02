use std::{io, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RendererChoice {
    #[default]
    Automatic,
    OpenGl,
    Vulkan,
}

impl RendererChoice {
    pub(crate) const CHOICES: [(Self, &str, &str); 3] = [
        (Self::Automatic, "automatic", "Automatic (Default)"),
        (Self::OpenGl, "gl", "OpenGL"),
        (Self::Vulkan, "vulkan", "Vulkan"),
    ];

    pub(crate) fn load(path: &Path) -> Self {
        use io::Read;

        // The entire setting is a single known identifier. Bound reads even
        // if a damaged preference file contains unrelated data.
        let mut saved = String::new();
        if std::fs::File::open(path)
            .and_then(|file| file.take(32).read_to_string(&mut saved))
            .is_err()
        {
            return Self::Automatic;
        }
        Self::CHOICES
            .iter()
            .find_map(|&(choice, id, _)| (saved == format!("{id}\n")).then_some(choice))
            .unwrap_or_default()
    }

    pub(crate) fn save(self, path: &Path) -> io::Result<()> {
        let id = match self {
            Self::Automatic => "automatic\n",
            Self::OpenGl => "gl\n",
            Self::Vulkan => "vulkan\n",
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        gtk4::glib::file_set_contents_full(
            path,
            id.as_bytes(),
            gtk4::glib::FileSetContentsFlags::CONSISTENT,
            0o600,
        )
        .map_err(io::Error::other)
    }
}

const FILE_NAME: &str = "renderer";

fn preference_path() -> std::path::PathBuf {
    gtk4::glib::user_config_dir()
        .join(crate::PROFILE_NAME)
        .join(FILE_NAME)
}

pub fn reset() -> io::Result<()> {
    match std::fs::remove_file(preference_path()) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

#[cfg(target_os = "linux")]
pub fn apply_at_startup() -> io::Result<()> {
    use std::{env, os::unix::process::CommandExt, process::Command};

    if env::var_os("GSK_RENDERER").is_some() {
        return Ok(());
    }
    let backend = match RendererChoice::load(&preference_path()) {
        RendererChoice::Automatic => return Ok(()),
        RendererChoice::OpenGl => "gl",
        RendererChoice::Vulkan => "vulkan",
    };
    // Install the environment before GTK or Tokio starts. exec keeps the
    // launcher PID, and the explicit environment ends the bootstrap path.
    Err(Command::new(env::current_exe()?)
        .args(env::args_os().skip(1))
        .env("GSK_RENDERER", backend)
        .exec())
}

#[cfg(target_os = "linux")]
pub(crate) fn preferences(
    appearance_path: &Path,
    active: Option<&gtk4::gsk::Renderer>,
) -> libadwaita::PreferencesGroup {
    use libadwaita::prelude::*;

    const RESTART: &str = "Takes effect after quitting and reopening Qobine Plasma.";
    let path = appearance_path.with_file_name(FILE_NAME);
    let model = gtk4::StringList::new(&RendererChoice::CHOICES.map(|(_, _, title)| title));
    let selected = match RendererChoice::load(&path) {
        RendererChoice::Automatic => 0,
        RendererChoice::OpenGl => 1,
        RendererChoice::Vulkan => 2,
    };
    let row = libadwaita::ComboRow::builder()
        .title("Graphics renderer")
        .subtitle(RESTART)
        .model(&model)
        .selected(selected)
        .build();
    let saved = std::cell::Cell::new(selected);
    row.connect_selected_notify(move |row| {
        let index = row.selected();
        if index == saved.get() {
            return;
        }
        if let Some(&(choice, _, _)) = usize::try_from(index)
            .ok()
            .and_then(|index| RendererChoice::CHOICES.get(index))
            && choice.save(&path).is_ok()
        {
            saved.set(index);
            row.set_subtitle(RESTART);
        } else {
            row.set_subtitle("Could not save the graphics renderer preference.");
            row.set_selected(saved.get());
        }
    });
    let group = libadwaita::PreferencesGroup::builder()
        .title("Graphics")
        .build();
    group.add(&row);
    let active = active.map(|renderer| match renderer.type_().name() {
        "GskGLRenderer" | "GskNglRenderer" => "OpenGL",
        "GskVulkanRenderer" => "Vulkan",
        "GskCairoRenderer" => "Cairo (software)",
        name => name,
    });
    let current = libadwaita::ActionRow::builder()
        .title("Active renderer")
        .subtitle(active.unwrap_or("Unavailable"))
        .build();
    group.add(&current);
    group
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renderer_config_round_trips_and_invalid_values_use_automatic() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE_NAME);
        assert_eq!(RendererChoice::load(&path), RendererChoice::Automatic);
        for (choice, _, _) in RendererChoice::CHOICES {
            choice.save(&path).unwrap();
            assert_eq!(RendererChoice::load(&path), choice);
        }
        std::fs::write(&path, "legacy\n").unwrap();
        assert_eq!(RendererChoice::load(&path), RendererChoice::Automatic);
    }
}
