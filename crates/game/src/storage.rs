// The live checkpoint remains available even when persistent storage is read-only.
use simulation::Session;

pub fn load() -> Option<Session> {
    Session::load(&platform::read()?)
}

pub fn store(session: &Session) -> bool {
    session.save().is_ok_and(|text| platform::write(&text))
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use std::{env, fs, path::PathBuf};

    fn path() -> Option<PathBuf> {
        let base = env::var_os("XDG_DATA_HOME")
            .or_else(|| env::var_os("LOCALAPPDATA"))
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
        Some(base.join("les-ecluses/station.ron"))
    }

    pub fn read() -> Option<String> {
        fs::read_to_string(path()?).ok()
    }

    pub fn write(text: &str) -> bool {
        let Some(file) = path() else {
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
    const KEY: &str = "les-ecluses.station";
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }
    pub fn read() -> Option<String> {
        storage()?.get_item(KEY).ok()?
    }
    pub fn write(text: &str) -> bool {
        storage().is_some_and(|s| s.set_item(KEY, text).is_ok())
    }
}
