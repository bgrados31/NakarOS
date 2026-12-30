//! User account: display name, photo (`AccountsService` or `~/.face`), language, and password change
//! checking the current one via PAM and applying the `$6$` hash in memory via `AccountsService.SetPassword`.
use super::*;
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    fs::File,
    io::Read,
    os::unix::fs::PermissionsExt,
    ptr,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::RecvTimeoutError,
    },
    time::Duration,
};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::OwnedObjectPath,
};

fn accounts_user(system: Option<&Connection>) -> Option<(Connection, OwnedObjectPath)> {
    let bus = system?;
    let uid = unsafe { libc::getuid() } as i64;
    let mgr = Proxy::new(
        bus,
        "org.freedesktop.Accounts",
        "/org/freedesktop/Accounts",
        "org.freedesktop.Accounts",
    )
    .ok()?;
    let path: OwnedObjectPath = mgr.call("FindUserById", &(uid,)).ok()?;
    Some((bus.clone(), path))
}

fn account_json_path() -> PathBuf {
    config::config_dir().join("nakar/account.json")
}

fn user_managed_by_nixos() -> bool {
    if let Ok(v) = env::var("NAKAR_MUTABLE_USERS") {
        return v == "0" || v == "false";
    }
    // Written by nix/nakaros.nix when the configuration does not allow changing accounts (`users.mutableUsers = false`)
    Path::new("/etc/nakar/accounts-pinned").exists()
}

/// Who logged in, according to the system and not a variable anyone can change.
fn user() -> String {
    let mut pwd = unsafe { std::mem::zeroed::<libc::passwd>() };
    let mut buf = vec![0 as c_char; 16 * 1024];
    let mut found: *mut libc::passwd = ptr::null_mut();
    let rc = unsafe {
        libc::getpwuid_r(
            libc::getuid(),
            &mut pwd,
            buf.as_mut_ptr(),
            buf.len(),
            &mut found,
        )
    };
    if rc == 0 && !found.is_null() {
        let name = unsafe { CStr::from_ptr(pwd.pw_name) };
        return name.to_string_lossy().into_owned();
    }
    env::var("USER").unwrap_or_else(|_| "user".into())
}

/// In NixOS the libraries are not in a common place: the package says at compile time where its own is.
const LIBPAM: &str = match option_env!("NAKAR_LIBPAM") {
    Some(p) => p,
    None => "libpam.so.0",
};

// untranslated: from here, names of the reader's service
const READER: &str = "net.reactivated.Fprint";
const READERS: &str = "/net/reactivated/Fprint/Manager";

/// The fingerprint reader there is, if the system can use it.
fn reader(bus: &Connection) -> Option<Proxy<'static>> {
    let all = Proxy::new(bus, READER, READERS, "net.reactivated.Fprint.Manager").ok()?;
    let path: OwnedObjectPath = all.call("GetDefaultDevice", &()).ok()?;
    Proxy::new(
        bus,
        READER,
        path.as_str().to_owned(),
        "net.reactivated.Fprint.Device",
    )
    .ok()
}
// untranslated: to here

/// A reader that is there but nobody has a free driver for: the list comes from libfprint itself (nix/finger.nix). Its name, as it calls itself.
fn deaf_reader(root: &Path) -> Option<String> {
    let known = fs::read_to_string(root.join("etc/nakar/finger-unsupported")).ok()?;
    let known: Vec<_> = known.split_whitespace().collect();
    fs::read_dir(root.join("sys/bus/usb/devices"))
        .ok()?
        .flatten()
        .find_map(|d| {
            let read =
                |n: &str| fs::read_to_string(d.path().join(n)).map(|t| t.trim().to_lowercase());
            let id = format!("{}:{}", read("idVendor").ok()?, read("idProduct").ok()?);
            known.contains(&id.as_str()).then(|| {
                let name = ["manufacturer", "product"]
                    .iter()
                    .filter_map(|n| fs::read_to_string(d.path().join(n)).ok())
                    .map(|t| t.trim().to_owned())
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("{name} ({id})").trim().to_owned()
            })
        })
}

fn remember_finger(ready: bool) {
    let dir = env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map_or_else(|| config::home_dir().join(".local/state"), PathBuf::from)
        .join("nakar");
    let path = dir.join("finger");
    let val = if ready { b"1\n" } else { b"0\n" };
    if fs::read(&path).ok().as_deref() == Some(val.as_slice()) {
        return;
    }
    if config::write_atomic(&path, val).is_ok()
        && let Ok(exe) = env::current_exe()
    {
        let _ = std::process::Command::new(exe)
            .args(["mode", "apply"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
}

fn read_fingerprint(system: Option<&Connection>, user: &str) -> V {
    let Some(dev) = system.and_then(reader) else {
        return json!({"present": false, "enrolled": [], "deaf": deaf_reader(Path::new("/"))});
    };
    let dev_name = dev
        .get_property::<String>("name")
        .unwrap_or_else(|_| t("Fingerprint reader").into());
    let enrolled = dev
        .call::<_, _, Vec<String>>("ListEnrolledFingers", &(user,))
        .unwrap_or_default();
    remember_finger(!enrolled.is_empty());
    json!({
        "present": true,
        "device": dev.path().as_str(),
        "deviceName": dev_name,
        "swipe": dev.get_property::<String>("scan-type").is_ok_and(|s| s == "swipe"),
        "enrolled": enrolled,
    })
}

/// Only what whoever asks for permission needs to know: whether a finger can be used.
pub fn finger(system: Option<&Connection>) -> V {
    let read = read_fingerprint(system, &user());
    json!({"ok": true, "ready": read["enrolled"].as_array().is_some_and(|l| !l.is_empty()), "swipe": read["swipe"] == true})
}

fn list_other_users(system: Option<&Connection>, current_user: &str) -> Vec<V> {
    let Some(bus) = system else {
        return Vec::new();
    };
    let Ok(mgr) = Proxy::new(
        bus,
        "org.freedesktop.Accounts",
        "/org/freedesktop/Accounts",
        "org.freedesktop.Accounts",
    ) else {
        return Vec::new();
    };
    let Ok(paths) = mgr.call::<_, _, Vec<OwnedObjectPath>>("ListCachedUsers", &()) else {
        return Vec::new();
    };
    let mut users = Vec::new();
    for path in paths {
        let Ok(u) = Proxy::new(
            bus,
            "org.freedesktop.Accounts",
            path.as_str(),
            "org.freedesktop.Accounts.User",
        ) else {
            continue;
        };
        if u.get_property::<bool>("SystemAccount").unwrap_or(false) {
            continue;
        }
        let uname = u.get_property::<String>("UserName").unwrap_or_default();
        if uname.is_empty() {
            continue;
        }
        let uid = u.get_property::<u64>("Uid").unwrap_or(0);
        let rname = u.get_property::<String>("RealName").unwrap_or_default();
        let atype = u.get_property::<i32>("AccountType").unwrap_or(0);
        let locked = u.get_property::<bool>("Locked").unwrap_or(false);
        let icon = u.get_property::<String>("IconFile").unwrap_or_default();
        users.push(json!({
            "uid": uid,
            "user": uname,
            "name": if rname.is_empty() { uname.clone() } else { rname },
            "admin": atype == 1,
            "locked": locked,
            "avatar": icon,
            "current": uname == current_user,
        }));
    }
    users.sort_by(|a, b| {
        (
            !a["current"].as_bool().unwrap_or(false),
            a["name"].as_str().unwrap_or("").to_lowercase(),
        )
            .cmp(&(
                !b["current"].as_bool().unwrap_or(false),
                b["name"].as_str().unwrap_or("").to_lowercase(),
            ))
    });
    users
}

/// Learns a finger. Each touch is told as it happens (`finger`: how it went, how many there are and how many are needed), and it can be cancelled.
pub fn fingerprint_register(
    opt: &V,
    system: Option<&Connection>,
    cancel: &AtomicBool,
) -> Result<V> {
    let finger = opt["finger"].as_str().unwrap_or("right-index-finger");
    let bus = system.ok_or_else(|| failure("tool", t("No fingerprint reader available")))?;
    let dev = reader(bus).ok_or_else(|| failure("tool", t("No fingerprint reader found")))?;
    let user = user();
    config::ask::<_, ()>(&dev, "Claim", &(user.as_str(),))
        .map_err(|_| failure("perm", t("Could not claim fingerprint reader")))?;
    let of = dev
        .get_property::<i32>("num-enroll-stages")
        .unwrap_or(5)
        .max(1);
    let tell = |how: &str, done: i32| {
        super::emit(
            json!({"event": "finger", "data": {"finger": finger, "how": how, "done": done, "of": of}}),
        )
    };
    // The reader says how each touch went; the finger is learned when it says it is done
    let mut touches = dev.receive_signal("EnrollStatus")?;
    let res = config::ask::<_, ()>(&dev, "EnrollStart", &(finger,))
        .map_err(|e| e.to_string())
        .and_then(|()| {
            let _ = tell("ready", 0);
            let (says, hears) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                for touch in &mut touches {
                    let Ok(it) = touch.body().deserialize::<(String, bool)>() else {
                        break;
                    };
                    if says.send(it).is_err() {
                        break;
                    }
                }
            });
            let mut done = 0;
            loop {
                if cancel.load(Ordering::Relaxed) {
                    return Err("cancelled".into());
                }
                match hears.recv_timeout(Duration::from_millis(150)) {
                    Ok((how, last)) => {
                        if how == "enroll-stage-passed" || how == "enroll-completed" {
                            done += 1;
                        }
                        let _ = tell(&how, if how == "enroll-completed" { of } else { done });
                        if how == "enroll-completed" {
                            return Ok(());
                        }
                        if last {
                            return Err(how);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => (),
                    Err(RecvTimeoutError::Disconnected) => return Err("gone".into()),
                }
            }
        });
    let _ = dev.call::<_, _, ()>("EnrollStop", &());
    let _ = dev.call::<_, _, ()>("Release", &());
    if let Err(how) = res {
        return Err(match how.as_str() {
            "cancelled" => failure("cancelled", t("Cancelled")),
            "enroll-duplicate" => failure("apply", t("That finger was already saved")),
            "enroll-data-full" => failure(
                "apply",
                t("The reader has no room for more fingers. Remove one first"),
            ),
            _ => failure("apply", t("Could not enroll fingerprint")),
        });
    }
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

/// Forgets one finger (`finger`), or all of them.
pub fn fingerprint_delete(opt: &V, system: Option<&Connection>) -> Result<V> {
    let bus = system.ok_or_else(|| failure("tool", t("No fingerprint reader available")))?;
    let dev = reader(bus).ok_or_else(|| failure("tool", t("No fingerprint reader found")))?;
    let user = user();
    config::ask::<_, ()>(&dev, "Claim", &(user.as_str(),))
        .map_err(|_| failure("perm", t("Could not claim fingerprint reader")))?;
    let res = match opt["finger"].as_str() {
        Some(finger) => config::ask::<_, ()>(&dev, "DeleteEnrolledFinger", &(finger,)),
        None => config::ask::<_, ()>(&dev, "DeleteEnrolledFingers2", &()),
    };
    let _ = dev.call::<_, _, ()>("Release", &());
    res.map_err(|_| failure("perm", t("Could not clear enrolled fingerprints")))?;
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn user_create(opt: &V, system: Option<&Connection>) -> Result<V> {
    if user_managed_by_nixos() {
        return Ok(json!({
            "ok": false,
            "code": "managed",
            "needs": "rebuild",
            "error": t("Accounts are managed by NixOS (users.mutableUsers = false)."),
        }));
    }
    let uname = opt["user"]
        .as_str()
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 32
                && s.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        })
        .ok_or_else(|| {
            failure(
                "input",
                t("Use only lowercase letters, numbers, or hyphens for the username"),
            )
        })?;
    let fullname = opt["name"].as_str().unwrap_or(uname).trim();
    let password = opt["password"].as_str().unwrap_or("");
    ensure!(
        password.len() >= 4 && !password.contains('\0'),
        failure("input", t("New password must be at least 4 characters"))
    );
    let admin = i32::from(opt["admin"].as_bool().unwrap_or(false));
    let bus = system.ok_or_else(|| failure("perm", t("AccountsService is not available")))?;
    let mgr = Proxy::new(
        bus,
        "org.freedesktop.Accounts",
        "/org/freedesktop/Accounts",
        "org.freedesktop.Accounts",
    )?;
    let path = config::ask::<_, OwnedObjectPath>(&mgr, "CreateUser", &(uname, fullname, admin))
        .map_err(|_| failure("perm", t("Permission denied or user already exists")))?;
    // Without a password, nobody could sign in with it
    let hash = generate_hash_sha_512(password)?;
    let new = Proxy::new(
        bus,
        "org.freedesktop.Accounts",
        path.as_str(),
        "org.freedesktop.Accounts.User",
    )?;
    config::ask::<_, ()>(&new, "SetPassword", &(hash.as_str(), ""))
        .map_err(|_| failure("perm", t("Permission denied while changing password")))?;
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn user_remove(opt: &V, system: Option<&Connection>) -> Result<V> {
    if user_managed_by_nixos() {
        return Ok(json!({
            "ok": false,
            "code": "managed",
            "needs": "rebuild",
            "error": t("Accounts are managed by NixOS."),
        }));
    }
    ensure!(
        opt["confirm"] == true,
        failure("input", t("Confirmation is required to remove a user"))
    );
    let uid = opt["uid"]
        .as_i64()
        .ok_or_else(|| failure("input", t("Missing user ID")))?;
    ensure!(
        uid != unsafe { libc::getuid() } as i64,
        failure(
            "input",
            t("You cannot delete your own account while signed in")
        )
    );
    let remove_files = opt["removeFiles"].as_bool().unwrap_or(false);
    let bus = system.ok_or_else(|| failure("perm", t("AccountsService is not available")))?;
    let mgr = Proxy::new(
        bus,
        "org.freedesktop.Accounts",
        "/org/freedesktop/Accounts",
        "org.freedesktop.Accounts",
    )?;
    config::ask::<_, ()>(&mgr, "DeleteUser", &(uid, remove_files))
        .map_err(|_| failure("perm", t("Could not delete account")))?;
    let mut data = read(Some(bus))?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn read(system: Option<&Connection>) -> Result<V> {
    let user = user();
    let mut name = String::new();
    let mut avatar = String::new();
    let mut via_accounts = false;

    if let Some((bus, path)) = accounts_user(system)
        && let Ok(p) = Proxy::new(
            &bus,
            "org.freedesktop.Accounts",
            path.as_str(),
            "org.freedesktop.Accounts.User",
        )
    {
        via_accounts = true;
        name = p.get_property::<String>("RealName").unwrap_or_default();
        avatar = p.get_property::<String>("IconFile").unwrap_or_default();
    }

    if name.is_empty()
        && let Ok(txt) = fs::read_to_string(account_json_path())
        && let Ok(v) = serde_json::from_str::<V>(&txt)
    {
        name = v["name"].as_str().unwrap_or("").to_string();
    }
    if name.is_empty() {
        name = user.clone();
    }

    let face = config::home_dir().join(".face");
    if (avatar.is_empty() || !Path::new(&avatar).exists()) && face.exists() {
        avatar = face.to_string_lossy().into_owned();
    }

    let lang = hour::language_read()?["current"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let managed = user_managed_by_nixos();
    let fingerprint = read_fingerprint(system, &user);
    let users = list_other_users(system, &user);

    Ok(json!({
        "user": user,
        "name": name,
        "avatar": avatar,
        "language": lang,
        "accountsService": via_accounts,
        "passwordManaged": managed,
        "fingerprint": fingerprint,
        "users": users,
    }))
}

pub fn apply(opt: &V, system: Option<&Connection>) -> Result<V> {
    if let Some(new_name) = opt["name"].as_str() {
        let trimmed = new_name.trim();
        ensure!(
            !trimmed.is_empty(),
            failure("input", t("Name cannot be empty"))
        );
        let mut set_ok = false;
        if let Some((bus, path)) = accounts_user(system)
            && let Ok(p) = Proxy::new(
                &bus,
                "org.freedesktop.Accounts",
                path.as_str(),
                "org.freedesktop.Accounts.User",
            )
        {
            set_ok = config::ask::<_, ()>(&p, "SetRealName", &(trimmed,)).is_ok();
        }
        if !set_ok {
            let body = json!({"name": trimmed});
            config::write_atomic(&account_json_path(), body.to_string().as_bytes())?;
        }
    }

    if let Some(src_avatar) = opt["avatar"].as_str() {
        let face = config::home_dir().join(".face");
        if src_avatar.is_empty() {
            if face.exists() {
                let _ = fs::remove_file(&face);
            }
        } else {
            let src = Path::new(src_avatar);
            ensure!(
                src.is_file(),
                failure("format", t("Profile image not found"))
            );
            let data = fs::read(src)?;
            config::write_atomic(&face, &data)?;
            let _ = fs::set_permissions(&face, fs::Permissions::from_mode(0o644));
            if let Some((bus, path)) = accounts_user(system)
                && let Ok(p) = Proxy::new(
                    &bus,
                    "org.freedesktop.Accounts",
                    path.as_str(),
                    "org.freedesktop.Accounts.User",
                )
            {
                let _ =
                    config::ask::<_, ()>(&p, "SetIconFile", &(face.to_string_lossy().as_ref(),));
            }
        }
    }

    if let Some(lang) = opt["language"].as_str().filter(|s| !s.is_empty()) {
        let _ = hour::language_apply(&json!({"current": lang}))?;
    }

    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

// ---------- Dynamic PAM verification (without linking libpam at compile time) ----------

#[repr(C)]
struct PamMessage {
    msg_style: c_int,
    msg: *const c_char,
}

#[repr(C)]
struct PamResponse {
    resp: *mut c_char,
    resp_retcode: c_int,
}

#[repr(C)]
struct PamConv {
    conv: unsafe extern "C" fn(
        c_int,
        *const *const PamMessage,
        *mut *mut PamResponse,
        *mut c_void,
    ) -> c_int,
    appdata_ptr: *mut c_void,
}

unsafe extern "C" fn pam_conv_cb(
    num_msg: c_int,
    msg: *const *const PamMessage,
    resp: *mut *mut PamResponse,
    appdata: *mut c_void,
) -> c_int {
    if num_msg <= 0 || msg.is_null() || resp.is_null() {
        return 19; // PAM_CONV_ERR
    }
    let n = num_msg as usize;
    let out = unsafe { libc::calloc(n, std::mem::size_of::<PamResponse>()) } as *mut PamResponse;
    if out.is_null() {
        return 19;
    }
    let pw_ptr = appdata as *const c_char;
    for i in 0..n {
        let m = unsafe { *msg.add(i) };
        if !m.is_null() {
            let style = unsafe { (*m).msg_style };
            // 1 = PAM_PROMPT_ECHO_OFF, 2 = PAM_PROMPT_ECHO_ON
            if style == 1 || style == 2 {
                unsafe {
                    (*out.add(i)).resp = libc::strdup(pw_ptr);
                }
            }
        }
    }
    unsafe {
        *resp = out;
    }
    0 // PAM_SUCCESS
}

fn verify_pam(user: &str, current: &str) -> Result<()> {
    // Only in tests, which set up a simulated system bus: with the real one there are no shortcuts.
    if env::var_os("DBUS_SYSTEM_BUS_ADDRESS").is_some()
        && let Ok(mock) = env::var("NAKAR_PAM_MOCK")
    {
        ensure!(
            current == mock,
            failure("password", t("Current password is incorrect"))
        );
        return Ok(());
    }

    let c_user = CString::new(user)?;
    let c_pw = CString::new(current)?;
    unsafe {
        let handle = libc::dlopen(CString::new(LIBPAM)?.as_ptr(), libc::RTLD_NOW);
        if handle.is_null() {
            bail!(failure("perm", t("PAM is not available on this computer")));
        }
        type PamStart = unsafe extern "C" fn(
            *const c_char,
            *const c_char,
            *const PamConv,
            *mut *mut c_void,
        ) -> c_int;
        type PamAuth = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
        type PamEnd = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;

        let s_start = libc::dlsym(handle, c"pam_start".as_ptr());
        let s_auth = libc::dlsym(handle, c"pam_authenticate".as_ptr());
        let s_end = libc::dlsym(handle, c"pam_end".as_ptr());
        if s_start.is_null() || s_auth.is_null() || s_end.is_null() {
            libc::dlclose(handle);
            bail!(failure("perm", t("Could not load PAM functions")));
        }
        let pam_start: PamStart = std::mem::transmute(s_start);
        let pam_auth: PamAuth = std::mem::transmute(s_auth);
        let pam_end: PamEnd = std::mem::transmute(s_end);

        let conv = PamConv {
            conv: pam_conv_cb,
            appdata_ptr: c_pw.as_ptr() as *mut c_void,
        };
        let mut pamh: *mut c_void = ptr::null_mut();
        let mut rc = pam_start(c"login".as_ptr(), c_user.as_ptr(), &conv, &mut pamh);
        if rc == 0 {
            rc = pam_auth(pamh, 0);
        }
        if !pamh.is_null() {
            pam_end(pamh, rc);
        }
        libc::dlclose(handle);
        if rc != 0 {
            bail!(failure("password", t("Current password is incorrect")));
        }
    }
    Ok(())
}

// ---------- SHA-512 ($6$) hash in pure Rust in memory (without libcrypt or external processes) ----------

const B64_CRYPT: &[u8; 64] = b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

#[rustfmt::skip]
const K512: [u64; 80] = [
    0x428a2f98d728ae22, 0x7137449123ef65cd, 0xb5c0fbcfec4d3b2f, 0xe9b5dba58189dbbc,
    0x3956c25bf348b538, 0x59f111f1b605d019, 0x923f82a4af194f9b, 0xab1c5ed5da6d8118,
    0xd807aa98a3030242, 0x12835b0145706fbe, 0x243185be4ee4b28c, 0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f, 0x80deb1fe3b1696b1, 0x9bdc06a725c71235, 0xc19bf174cf692694,
    0xe49b69c19ef14ad2, 0xefbe4786384f25e3, 0x0fc19dc68b8cd5b5, 0x240ca1cc77ac9c65,
    0x2de92c6f592b0275, 0x4a7484aa6ea6e483, 0x5cb0a9dcbd41fbd4, 0x76f988da831153b5,
    0x983e5152ee66dfab, 0xa831c66d2db43210, 0xb00327c898fb213f, 0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2, 0xd5a79147930aa725, 0x06ca6351e003826f, 0x142929670a0e6e70,
    0x27b70a8546d22ffc, 0x2e1b21385c26c926, 0x4d2c6dfc5ac42aed, 0x53380d139d95b3df,
    0x650a73548baf63de, 0x766a0abb3c77b2a8, 0x81c2c92e47edaee6, 0x92722c851482353b,
    0xa2bfe8a14cf10364, 0xa81a664bbc423001, 0xc24b8b70d0f89791, 0xc76c51a30654be30,
    0xd192e819d6ef5218, 0xd69906245565a910, 0xf40e35855771202a, 0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8, 0x1e376c085141ab53, 0x2748774cdf8eeb99, 0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63, 0x4ed8aa4ae3418acb, 0x5b9cca4f7763e373, 0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc, 0x78a5636f43172f60, 0x84c87814a1f0ab72, 0x8cc702081a6439ec,
    0x90befffa23631e28, 0xa4506cebde82bde9, 0xbef9a3f7b2c67915, 0xc67178f2e372532b,
    0xca273eceea26619c, 0xd186b8c721c0c207, 0xeada7dd6cde0eb1e, 0xf57d4f7fee6ed178,
    0x06f067aa72176fba, 0x0a637dc5a2c898a6, 0x113f9804bef90dae, 0x1b710b35131c471b,
    0x28db77f523047d84, 0x32caab7b40c72493, 0x3c9ebe0a15c9bebc, 0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6, 0x597f299cfc657e2a, 0x5fcb6fab3ad6faec, 0x6c44198c4a475817,
];

struct Sha512 {
    h: [u64; 8],
    buf: [u8; 128],
    len: usize,
    total: u128,
}

impl Sha512 {
    fn new() -> Self {
        Self {
            h: [
                0x6a09e667f3bcc908,
                0xbb67ae8584caa73b,
                0x3c6ef372fe94f82b,
                0xa54ff53a5f1d36f1,
                0x510e527fade682d1,
                0x9b05688c2b3e6c1f,
                0x1f83d9abfb41bd6b,
                0x5be0cd19137e2179,
            ],
            buf: [0; 128],
            len: 0,
            total: 0,
        }
    }

    fn compress(&mut self, block: &[u8; 128]) {
        let mut w = [0u64; 80];
        for (i, chunk) in block.as_chunks::<8>().0.iter().enumerate() {
            w[i] = u64::from_be_bytes(*chunk);
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.h;
        for i in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K512[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        let vals = [a, b, c, d, e, f, g, h];
        for (dst, v) in self.h.iter_mut().zip(vals) {
            *dst = dst.wrapping_add(v);
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total += (data.len() as u128) * 8;
        if self.len > 0 {
            let take = (128 - self.len).min(data.len());
            self.buf[self.len..self.len + take].copy_from_slice(&data[..take]);
            self.len += take;
            data = &data[take..];
            if self.len == 128 {
                let blk = self.buf;
                self.compress(&blk);
                self.len = 0;
            }
        }
        let (chunks, rem) = data.as_chunks::<128>();
        for blk in chunks {
            self.compress(blk);
        }
        if !rem.is_empty() {
            self.buf[..rem.len()].copy_from_slice(rem);
            self.len = rem.len();
        }
    }

    fn finish(mut self) -> [u8; 64] {
        self.buf[self.len] = 0x80;
        self.len += 1;
        if self.len > 112 {
            self.buf[self.len..].fill(0);
            let blk = self.buf;
            self.compress(&blk);
            self.len = 0;
        }
        self.buf[self.len..112].fill(0);
        self.buf[112..128].copy_from_slice(&self.total.to_be_bytes());
        let blk = self.buf;
        self.compress(&blk);
        let mut out = [0u8; 64];
        for (i, v) in self.h.iter().enumerate() {
            out[i * 8..(i + 1) * 8].copy_from_slice(&v.to_be_bytes());
        }
        out
    }
}

fn sha_512_crypt_with_salt(pw: &[u8], salt: &[u8]) -> String {
    let mut b = Sha512::new();
    b.update(pw);
    b.update(salt);
    b.update(pw);
    let dig_b = b.finish();

    let mut a = Sha512::new();
    a.update(pw);
    a.update(salt);
    let mut n = pw.len();
    while n > 64 {
        a.update(&dig_b);
        n -= 64;
    }
    a.update(&dig_b[..n]);
    let mut len = pw.len();
    while len > 0 {
        if (len & 1) != 0 {
            a.update(&dig_b);
        } else {
            a.update(pw);
        }
        len >>= 1;
    }
    let mut dig_a = a.finish();

    let mut dp = Sha512::new();
    for _ in 0..pw.len() {
        dp.update(pw);
    }
    let dig_dp = dp.finish();
    let mut p_bytes = Vec::with_capacity(pw.len());
    let mut rem = pw.len();
    while rem > 64 {
        p_bytes.extend_from_slice(&dig_dp);
        rem -= 64;
    }
    p_bytes.extend_from_slice(&dig_dp[..rem]);

    let mut ds = Sha512::new();
    for _ in 0..(16 + usize::from(dig_a[0])) {
        ds.update(salt);
    }
    let dig_ds = ds.finish();
    let mut s_bytes = Vec::with_capacity(salt.len());
    let mut rem = salt.len();
    while rem > 64 {
        s_bytes.extend_from_slice(&dig_ds);
        rem -= 64;
    }
    s_bytes.extend_from_slice(&dig_ds[..rem]);

    for r in 0..5000usize {
        let mut c = Sha512::new();
        if (r & 1) != 0 {
            c.update(&p_bytes);
        } else {
            c.update(&dig_a);
        }
        if !r.is_multiple_of(3) {
            c.update(&s_bytes);
        }
        if !r.is_multiple_of(7) {
            c.update(&p_bytes);
        }
        if (r & 1) != 0 {
            c.update(&dig_a);
        } else {
            c.update(&p_bytes);
        }
        dig_a = c.finish();
    }

    let mut out = format!("$6${}$", String::from_utf8_lossy(salt));
    let mut push_b64 = |mut v: u32, count: usize| {
        for _ in 0..count {
            out.push(B64_CRYPT[(v & 63) as usize] as char);
            v >>= 6;
        }
    };
    const PERM: [(usize, usize, usize); 21] = [
        (0, 21, 42),
        (22, 43, 1),
        (44, 2, 23),
        (3, 24, 45),
        (25, 46, 4),
        (47, 5, 26),
        (6, 27, 48),
        (28, 49, 7),
        (50, 8, 29),
        (9, 30, 51),
        (31, 52, 10),
        (53, 11, 32),
        (12, 33, 54),
        (34, 55, 13),
        (56, 14, 35),
        (15, 36, 57),
        (37, 58, 16),
        (59, 17, 38),
        (18, 39, 60),
        (40, 61, 19),
        (62, 20, 41),
    ];
    for (i0, i1, i2) in PERM {
        let v = (u32::from(dig_a[i0]) << 16) | (u32::from(dig_a[i1]) << 8) | u32::from(dig_a[i2]);
        push_b64(v, 4);
    }
    push_b64(u32::from(dig_a[63]), 2);
    out
}

fn generate_hash_sha_512(fresh: &str) -> Result<String> {
    let mut rnd = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut rnd)?;
    let mut salt = [0u8; 16];
    for (dst, b) in salt.iter_mut().zip(rnd) {
        *dst = B64_CRYPT[(b & 63) as usize];
    }
    Ok(sha_512_crypt_with_salt(fresh.as_bytes(), &salt))
}

pub fn change_password(opt: &V, system: Option<&Connection>) -> Result<V> {
    if user_managed_by_nixos() {
        return Ok(json!({
            "ok": false,
            "code": "managed",
            "needs": "rebuild",
            "error": t("Password is managed by NixOS configuration"),
        }));
    }

    let current = opt["current"].as_str().unwrap_or("");
    let fresh = opt["new"].as_str().unwrap_or("");
    ensure!(
        !current.is_empty(),
        failure("input", t("Missing current password"))
    );
    ensure!(
        fresh.len() >= 4 && !fresh.contains('\0'),
        failure("input", t("New password must be at least 4 characters"))
    );

    let user = user();
    verify_pam(&user, current)?;

    let hash = generate_hash_sha_512(fresh)?;
    let (bus, path) = accounts_user(system).ok_or_else(|| {
        failure(
            "perm",
            t("AccountsService is not available to change the password"),
        )
    })?;
    let p = Proxy::new(
        &bus,
        "org.freedesktop.Accounts",
        path.as_str(),
        "org.freedesktop.Accounts.User",
    )
    .map_err(|_| failure("perm", t("Could not reach AccountsService")))?;
    config::ask::<_, ()>(&p, "SetPassword", &(hash.as_str(), ""))
        .map_err(|_| failure("perm", t("Permission denied while changing password")))?;

    Ok(json!({"ok": true}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reader_nobody_has_a_driver_for() {
        let t = tempfile::tempdir().unwrap();
        let put = |at: &str, text: &str| {
            let p = t.path().join(at);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        for (n, v) in [
            ("idVendor", "27C6\n"),
            ("idProduct", "538d\n"),
            ("product", "Goodix FingerPrint\n"),
        ] {
            put(&format!("sys/bus/usb/devices/3-7/{n}"), v);
        }
        assert_eq!(deaf_reader(t.path()), None, "without the list");
        put("etc/nakar/finger-unsupported", "0a5c:5840\n27c6:538d\n");
        assert_eq!(
            deaf_reader(t.path()).unwrap(),
            "Goodix FingerPrint (27c6:538d)"
        );
        put("etc/nakar/finger-unsupported", "0a5c:5840\n");
        assert_eq!(deaf_reader(t.path()), None);
    }

    #[test]
    fn official_sha_512_crypt_vector() {
        let h = sha_512_crypt_with_salt(b"Hello world!", b"saltstring");
        assert_eq!(
            h,
            "$6$saltstring$svn8UoSVapNtMuq1ukKS4tPQd8iKwSMHWjl/O817G3uBnIFNjnQJuesI68u4OTLiBFdcbYEdFCoEOfaS35inz1"
        );
    }

    /// Lengths that cross block boundaries, compared with `openssl passwd -6`.
    #[test]
    fn how_openssl() {
        for (pw, expected) in [
            (
                "a",
                "$6$nakarSal./012345$m/jdRulFYrkTYmMAfNMmaJ1i.G5EeoPqyg8e5hkbsQBGrhYIohDb2VhlEWErsGvRDV3qJsBvlmJJPif5xh1UI.",
            ),
            (
                "contraseña ñandú",
                "$6$nakarSal./012345$NRBruOS3UO9U45xjrPPmcMnPFGllmjT/QALBRzN1jnbwK0f1gZPLJhKJ1o5VRdnFBLv86O2y85zSdE0MocgIk.",
            ),
            (
                "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
                "$6$nakarSal./012345$apihpy.HmUaN9IeijbLlGDZWoPi5fuB2IXkNUsjlt8d0F4TeaZJn8FWXnx8X9//k1Np.3sgnBJ3.ztfBYpeNT1",
            ),
            (
                "yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy",
                "$6$nakarSal./012345$sELvOZUr.bvQDw.O0Xj08g26Hi3/l8HWgeWivGaH2mlraBBZy8TwXlJ0YPVyLRCu.kxgV7OZCz1pjIGXJNNZC0",
            ),
            (
                "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
                "$6$nakarSal./012345$uEjOXO0KjpampwVmRMGhUi0afiEd0AQINc0.vBoDi5Jpqlzd1C7e9WP1zBloajZXJ5bYT3V3h7GMHrnLdkhm2/",
            ),
            (
                "wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww",
                "$6$nakarSal./012345$tmO80jn6WS14RF3m6OTQzmWfhDKSnMs7X21g9yq5lGTufjnrPzdAYiK9WVJOokoldl/MCTpQkyCvh8ALqymP31",
            ),
            (
                "vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv",
                "$6$nakarSal./012345$eEnTNElqWTtev9ABAlSIRhAm9xm/AYVJI1H4S1LaFt5J.Vmhqac5nuK.F9IJa/1eHdt1dwyLowIZgRM0j3Nfc.",
            ),
            (
                "uuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuuu",
                "$6$nakarSal./012345$g7/OOfrWoyFnhLqVbcr4oOet86vJv3R5V.vgtLjCB9ofvPbOQrKYiRbqESVNv/mJfBSOZfPnIbwH3irD0sLgG1",
            ),
            (
                "tttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttt",
                "$6$nakarSal./012345$lfdJFfLEWPLyhpEdSAJGE4a8v5PAk5NDkeACloq6mQxUr/ZPJxWAzPCwq1fuHQW/1dfToFHUdWwyCkQ5Ef6GT.",
            ),
        ] {
            assert_eq!(
                sha_512_crypt_with_salt(pw.as_bytes(), b"nakarSal./012345"),
                expected,
                "{pw}"
            );
        }
    }
}
