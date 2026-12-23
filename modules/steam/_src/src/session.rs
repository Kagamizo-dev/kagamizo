//! The guest side of the Steam profile: a oneshot store that takes the systemd
//! credentials the host passed through QEMU fw_cfg and leaves them in a
//! private /run file for the session, and the session wrapper that starts
//! Steam with them.
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::process::Command;

/// Where the oneshot leaves the two fields for the session (systemd's
/// `RuntimeDirectory=steam-login`, a tmpfs).
/// The guest login directory, declared (modules/steam/paths.nix) and baked
/// in by Nix: nothing derives it from an environment variable.
pub fn login_dir() -> &'static str {
    env!("STEAM_LOGIN_DIR")
}

/// Writes a value to a new/overwritten 0600 file.
pub fn write_secret(path: &Path, value: &[u8]) -> Result<(), String> {
    let mut f = fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    f.write_all(value)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    f.sync_all()
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Copies steam-account and steam-password from a credentials directory into
/// `dest`, if both exist; nothing if the VM was booted without them.
pub fn store_credentials_from(creds_dir: &Path, dest: &Path) -> Result<(), String> {
    let account = fs::read(creds_dir.join("steam-account")).ok();
    let password = fs::read(creds_dir.join("steam-password")).ok();
    let (Some(account), Some(password)) = (account, password) else {
        let _ = fs::remove_file(dest.join("account"));
        let _ = fs::remove_file(dest.join("password"));
        return Ok(());
    };
    if account.is_empty() || password.is_empty() {
        return Err("Steam credentials are empty".into());
    }
    fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    fs::set_permissions(dest, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("{}: {e}", dest.display()))?;
    write_secret(&dest.join("account"), &account)?;
    write_secret(&dest.join("password"), &password)?;
    Ok(())
}

/// Runs as the systemd oneshot (`steam-session --store`): reads the systemd
/// credentials directory `$CREDENTIALS_DIRECTORY` (populated from the QEMU
/// fw_cfg system credentials) into `/run/steam-login`.
pub fn store_credentials() -> Result<(), String> {
    let Some(creds) = std::env::var_os("CREDENTIALS_DIRECTORY") else {
        return Ok(());
    };
    store_credentials_from(Path::new(&creds), Path::new(login_dir()))
}

/// Reads and immediately unlinks the two fields, so the password lives only
/// in this process's memory (and then in Steam's arguments) after this call.
pub fn take_credentials(dir: &Path) -> Option<(String, String)> {
    let account = fs::read(dir.join("account")).ok()?;
    let password = fs::read(dir.join("password")).ok()?;
    let _ = fs::remove_file(dir.join("account"));
    let _ = fs::remove_file(dir.join("password"));
    let account = String::from_utf8(account).ok()?;
    let password = String::from_utf8(password).ok()?;
    if account.is_empty() || password.is_empty() {
        None
    } else {
        Some((account, password))
    }
}

/// The command to start Steam as the X session. The first argument is the
/// Steam executable (the NixOS profile's wrapped one); the rest are Steam's
/// own arguments (`-tenfoot -pipewire-dmabuf`). When credentials were
/// delivered, `-login ACCOUNT PASSWORD` is put first. The home directory is
/// the shared 9p mount (`/home`), so Steam's default
/// `$HOME/.local/share/Steam` is host-persistent and visible inside Steam's
/// own bubblewrap namespace (which gives `/tmp` a private tmpfs).
pub fn steam_command(
    steam: &std::ffi::OsStr,
    rest: &[OsString],
    credentials: Option<&(String, String)>,
) -> Command {
    let mut cmd = Command::new(steam);
    if let Some((account, password)) = credentials {
        cmd.arg("-login").arg(account).arg(password);
    }
    cmd.args(rest);
    cmd
}

/// The X-session entry point (`steam-session /nix/.../bin/steam -tenfoot ...`).
pub fn run_session(steam: &std::ffi::OsStr, rest: &[OsString]) -> i32 {
    let credentials = take_credentials(Path::new(login_dir()));
    let mut cmd = steam_command(steam, rest, credentials.as_ref());
    match cmd.status() {
        Ok(s) if s.success() => 0,
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("steam-session: {steam:?}: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("steam-session-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn also_nothing_without_both_credentials() {
        let base = temp("empty");
        let creds = base.join("creds");
        fs::create_dir_all(&creds).unwrap();
        fs::write(creds.join("steam-account"), b"a@b.c").unwrap();
        let dest = base.join("dest");
        store_credentials_from(&creds, &dest).unwrap();
        assert!(!dest.join("account").exists());
        assert!(!dest.join("password").exists());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn stores_takes_and_unlinks_the_two_fields() {
        let base = temp("store");
        let creds = base.join("creds");
        fs::create_dir_all(&creds).unwrap();
        fs::write(creds.join("steam-account"), b"a@b.c").unwrap();
        fs::write(creds.join("steam-password"), b"p@ss w0rd").unwrap();
        let dest = base.join("dest");
        store_credentials_from(&creds, &dest).unwrap();
        let meta = fs::metadata(dest.join("password")).unwrap();
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
        assert_eq!(
            take_credentials(&dest),
            Some(("a@b.c".to_owned(), "p@ss w0rd".to_owned()))
        );
        assert!(!dest.join("account").exists());
        assert!(!dest.join("password").exists());
        assert_eq!(take_credentials(&dest), None);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn login_arguments_come_first() {
        let base = temp("args");
        let cmd = steam_command(
            std::ffi::OsStr::new("/steam"),
            &[OsString::from("-tenfoot"), OsString::from("-pipewire-dmabuf")],
            Some(&("a@b.c".to_owned(), "secret".to_owned())),
        );
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            vec!["-login", "a@b.c", "secret", "-tenfoot", "-pipewire-dmabuf"]
        );
        assert!(cmd
            .get_envs()
            .all(|(k, _)| k != std::ffi::OsStr::new("XDG_DATA_HOME")));
        let _ = fs::remove_dir_all(&base);
    }
}
