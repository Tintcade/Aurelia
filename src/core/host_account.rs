//! The account the running Steam client is signed in with.
//!
//! Asks the client through its public Steamworks interfaces, as a plain
//! program and never as a game. No token or password is read.

/// Hidden command that runs [`is_licensed_here`] in its own process.
pub const LICENCE_COMMAND: &str = "host-licence";

/// Exit codes of [`LICENCE_COMMAND`].
pub const LICENSED: i32 = 0;
pub const NOT_LICENSED: i32 = 10;
pub const NO_ANSWER: i32 = 11;

/// Whether the running Steam's account may play `app_id`.
///
/// `None` without a running, signed-in Steam. Valve's library starts threads
/// that do not end, so a child process loads it.
pub async fn is_licensed(app_id: u32) -> Option<bool> {
    let exe = std::env::current_exe().ok()?;
    let mut child = tokio::process::Command::new(exe)
        .args([LICENCE_COMMAND, &app_id.to_string()])
        // Otherwise Steam would take it for a game.
        .env_remove("SteamAppId")
        .env_remove("SteamGameId")
        .env_remove("SteamOverlayGameId")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    let status = tokio::time::timeout(std::time::Duration::from_secs(10), child.wait())
        .await
        .ok()?
        .ok()?;
    answer(status.code())
}

fn answer(code: Option<i32>) -> Option<bool> {
    match code {
        Some(LICENSED) => Some(true),
        Some(NOT_LICENSED) => Some(false),
        _ => None,
    }
}

/// Ask Steam from this process. Exit soon after.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
pub fn is_licensed_here(app_id: u32) -> Option<bool> {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use std::os::unix::ffi::OsStrExt;

    type Object = *mut c_void;

    /// Method `index` of a Steam interface.
    ///
    /// # Safety
    /// `object` must be a live interface with that many methods.
    unsafe fn method(object: Object, index: usize) -> *const c_void {
        unsafe { *(*object.cast::<*const *const c_void>()).add(index) }
    }

    let root = crate::core::steam_host::host_steam_client_path()?;
    let library = root.join("linux64/steamclient.so");
    let library = CString::new(library.as_os_str().as_bytes()).ok()?;
    const CLIENT: &CStr = c"SteamClient020";
    const APPS: &CStr = c"STEAMAPPS_INTERFACE_VERSION008";

    // SAFETY: the library is Valve's own, and versioned interfaces keep the
    // order and signature of their methods. Every pointer is checked.
    unsafe {
        let handle = libc::dlopen(library.as_ptr(), libc::RTLD_NOW);
        if handle.is_null() {
            return None;
        }
        let create = libc::dlsym(handle, c"CreateInterface".as_ptr());
        if create.is_null() {
            return None;
        }
        let create: unsafe extern "C" fn(*const c_char, *mut c_int) -> Object =
            std::mem::transmute(create);
        let client = create(CLIENT.as_ptr(), std::ptr::null_mut());
        if client.is_null() {
            return None;
        }
        // ISteamClient::CreateSteamPipe
        let create_pipe: unsafe extern "C" fn(Object) -> c_int =
            std::mem::transmute(method(client, 0));
        // ISteamClient::ConnectToGlobalUser
        let connect: unsafe extern "C" fn(Object, c_int) -> c_int =
            std::mem::transmute(method(client, 2));
        // ISteamClient::GetISteamApps
        let get_apps: unsafe extern "C" fn(Object, c_int, c_int, *const c_char) -> Object =
            std::mem::transmute(method(client, 15));
        let pipe = create_pipe(client);
        if pipe == 0 {
            return None;
        }
        let user = connect(client, pipe);
        if user == 0 {
            return None;
        }
        let apps = get_apps(client, user, pipe, APPS.as_ptr());
        if apps.is_null() {
            return None;
        }
        // ISteamApps::BIsSubscribedApp
        let is_subscribed: unsafe extern "C" fn(Object, u32) -> bool =
            std::mem::transmute(method(apps, 6));
        Some(is_subscribed(apps, app_id))
    }
}

#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
pub fn is_licensed_here(_app_id: u32) -> Option<bool> {
    None
}

#[cfg(test)]
mod tests;
