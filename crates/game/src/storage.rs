// The live checkpoint remains available even when persistent storage is read-only.
use crate::controls::Settings;
use simulation::Session;

pub fn settings() -> Settings {
    platform::read("options")
        .and_then(|s| ron::from_str::<Settings>(&s).ok())
        .filter(Settings::valid)
        .unwrap_or_default()
}

pub fn save_settings(settings: &Settings) -> bool {
    ron::to_string(settings).is_ok_and(|text| platform::write("options", &text))
}

pub fn load() -> Option<Session> {
    Session::load(&platform::read("station")?)
}

pub fn store(session: &Session) -> bool {
    session
        .save()
        .is_ok_and(|text| platform::write("station", &text))
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use std::{env, fs, path::PathBuf};

    fn path(name: &str) -> Option<PathBuf> {
        let base = env::var_os("XDG_DATA_HOME")
            .or_else(|| env::var_os("LOCALAPPDATA"))
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
        Some(base.join("les-ecluses").join(format!("{name}.ron")))
    }

    pub fn read(name: &str) -> Option<String> {
        fs::read_to_string(path(name)?).ok()
    }

    pub fn write(name: &str, text: &str) -> bool {
        let Some(file) = path(name) else {
            return false;
        };
        let tmp = file.with_extension("tmp");
        fs::create_dir_all(file.parent().unwrap())
            .and_then(|_| fs::write(&tmp, text))
            .and_then(|_| fs::rename(tmp, file))
            .is_ok()
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }
    pub fn read(name: &str) -> Option<String> {
        storage()?.get_item(&format!("les-ecluses.{name}")).ok()?
    }
    pub fn write(name: &str, text: &str) -> bool {
        storage().is_some_and(|s| s.set_item(&format!("les-ecluses.{name}"), text).is_ok())
    }
}
