//! NakarOS Store engine (`nakar store`): live mode (`listen`) and standalone commands.
mod catalog;
mod equivalences;
mod files;
mod flatpak;
mod images;
mod model;
mod nix;
mod permissions;
mod queue;
mod state;
mod system;

use anyhow::Result;
use catalog::Catalog;
use model::{
    AppCard, AppIndex, CATEGORIES, Failure, RequestJob, category_name, failure, flatpak_user_dir,
    now_secs,
};
use nakar_language::{t, tr};
use nix::NixInput;
use percent_encoding::percent_decode_str;
use serde_json::{Value as V, json};
use std::{
    collections::{HashMap, HashSet},
    env,
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

const SPACE_MARGIN_BYTES: u64 = 300 * 1024 * 1024;
const ONE_DAY_SECS: i64 = 86_400;

static OUT_LOCK: Mutex<()> = Mutex::new(());
static SIG_STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    SIG_STOP.store(true, Ordering::Relaxed);
}

fn emit(v: V) -> Result<()> {
    let _g = OUT_LOCK.lock().unwrap();
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &v)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}

fn pack(res: Result<V>, id: Option<V>) -> V {
    let mut resp = match res {
        Ok(data) => json!({"ok": true, "data": data}),
        Err(e) => {
            let (code, msg) = if let Some(f) = e.downcast_ref::<Failure>() {
                (f.0, f.1.clone())
            } else {
                ("failed", e.to_string())
            };
            json!({"ok": false, "error": msg, "code": code})
        }
    };
    if let Some(id_v) = id {
        resp["id"] = id_v;
    }
    resp
}

struct Engine {
    catalog: RwLock<Catalog>,
    nix_apps: RwLock<Vec<AppIndex>>,
    nix_inputs: RwLock<Vec<NixInput>>,
    subscribed_queue: AtomicBool,
    live_mode: bool,
}

impl Engine {
    fn new(live_mode: bool) -> Arc<Self> {
        let cat = Catalog::load();
        let (nix_apps, nix_inputs) = nix::load_index();
        Arc::new(Self {
            catalog: RwLock::new(cat),
            nix_apps: RwLock::new(nix_apps),
            nix_inputs: RwLock::new(nix_inputs),
            subscribed_queue: AtomicBool::new(false),
            live_mode,
        })
    }

    fn reload_catalog(&self) {
        let fresh = Catalog::load();
        *self.catalog.write().unwrap() = fresh;
    }

    fn ensure_queue_subscription(self: &Arc<Self>) {
        if !self.live_mode || self.subscribed_queue.swap(true, Ordering::AcqRel) {
            return;
        }
        let me = self.clone();
        thread::spawn(move || {
            let Some(mut stream) = queue::connect_if_active() else {
                me.subscribed_queue.store(false, Ordering::Release);
                return;
            };
            let _ = stream.write_all(b"{\"cmd\":\"subscribe\"}\n");
            let _ = stream.flush();
            let br = BufReader::new(stream);
            for line in br.lines().map_while(io::Result::ok) {
                if SIG_STOP.load(Ordering::Relaxed) {
                    break;
                }
                if let Ok(v) = serde_json::from_str::<V>(line.trim()) {
                    let _ = emit(v);
                }
            }
            me.subscribed_queue.store(false, Ordering::Release);
        });
    }

    fn cmd_state(&self) -> V {
        let cat = self.catalog.read().unwrap();
        let nix_n = self.nix_apps.read().unwrap().len();
        let (has_fp, has_nix, remotes) = thread::scope(|s| {
            let t_fp = s.spawn(flatpak::detect_flatpak);
            let t_nix = s.spawn(nix::detect_nix);
            let t_rem = s.spawn(flatpak::list_remotes);
            (
                t_fp.join().unwrap_or(false),
                t_nix.join().unwrap_or(false),
                t_rem.join().unwrap_or_default(),
            )
        });
        let st = state::load();
        let recup = state::detect_interrupted_operation();
        let space = system::free_space(&flatpak_user_dir());
        json!({
            "ready": !cat.apps.is_empty(),
            "flatpak": has_fp,
            "nix": has_nix,
            "remotes": remotes,
            "appsCatalog": cat.apps.len(),
            "appsNix": nix_n,
            "lastSync": cat.last_sync,
            "offline": cat.offline,
            "recovery": recup,
            "settings": st.settings,
            "measure": system::metered_connection(),
            "plugged": system::is_plugged(),
            "freeSpace": space,
        })
    }

    fn cmd_synchronize(&self, force: bool) -> Result<V> {
        let (change, offline) = catalog::download_appstream(force)?;
        if change || self.catalog.read().unwrap().apps.is_empty() {
            self.reload_catalog();
        }
        if offline {
            self.catalog.write().unwrap().offline = true;
        } else {
            let lists = catalog::request_lists();
            self.catalog.write().unwrap().set_lists(&lists);
        }
        let cat = self.catalog.read().unwrap();
        Ok(json!({
            "change": change,
            "appsCatalog": cat.apps.len(),
            "lastSync": cat.last_sync,
            "offline": cat.offline,
        }))
    }

    fn cmd_cover(&self, collections_in: Option<&V>) -> V {
        let cat = self.catalog.read().unwrap();
        let mut cont_cat: HashMap<&str, usize> = HashMap::new();
        for a in &cat.apps {
            if !a.category.is_empty() {
                *cont_cat.entry(a.category.as_str()).or_insert(0) += 1;
            }
        }
        let categories: Vec<V> = CATEGORIES
            .iter()
            .map(|(key, _, icon)| {
                json!({
                    "key": key,
                    "name": category_name(key),
                    "icon": icon,
                    "total": cont_cat.get(key).copied().unwrap_or(0),
                })
            })
            .collect();

        // Real popular apps (if received from the API); otherwise verified apps with screenshots (no fake numbers)
        let popular: Vec<AppCard> = if !cat.popular_ids.is_empty() {
            cat.popular_ids
                .iter()
                .filter_map(|id| cat.obtain(id))
                .take(16)
                .map(|a| a.to_card(None))
                .collect()
        } else {
            let mut sel: Vec<&AppIndex> = cat
                .apps
                .iter()
                .filter(|a| a.verified && !a.summary.is_empty())
                .collect();
            sel.sort_by(|a, b| {
                b.cover_capture
                    .is_empty()
                    .cmp(&a.cover_capture.is_empty())
                    .then_with(|| b.version_date.cmp(&a.version_date))
                    .then_with(|| a.name.cmp(&b.name))
            });
            sel.into_iter().take(16).map(|a| a.to_card(None)).collect()
        };

        let recent: Vec<AppCard> = if !cat.recent_ids.is_empty() {
            cat.recent_ids
                .iter()
                .filter_map(|id| cat.obtain(id))
                .take(12)
                .map(|a| a.to_card(None))
                .collect()
        } else {
            let mut rec: Vec<&AppIndex> = cat.apps.iter().filter(|a| a.version_date > 0).collect();
            rec.sort_by_key(|a| std::cmp::Reverse(a.version_date));
            rec.into_iter().take(12).map(|a| a.to_card(None)).collect()
        };

        // Featured: up to 5 apps with screenshots
        let featured: Vec<AppCard> = popular
            .iter()
            .filter(|a| !a.capture.is_empty())
            .take(5)
            .cloned()
            .collect();
        let featured = if featured.is_empty() {
            popular.iter().take(5).cloned().collect()
        } else {
            featured
        };

        // Resolve editorial collections (stored in apps/store/data/collections.json)
        let mut resolved_collections = Vec::new();
        if let Some(arr) = collections_in.and_then(V::as_array) {
            for col in arr {
                let mut apps_col = Vec::new();
                if let Some(ids) = col.get("apps").and_then(V::as_array) {
                    for entry in ids {
                        let (aid, note) = if let Some(s) = entry.as_str() {
                            (s, None)
                        } else {
                            (
                                entry.get("id").and_then(V::as_str).unwrap_or(""),
                                entry.get("note").and_then(V::as_str).map(str::to_string),
                            )
                        };
                        if let Some(a) = cat.obtain(aid) {
                            apps_col.push(a.to_card(note));
                        }
                    }
                }
                if !apps_col.is_empty() {
                    let mut obj = col.clone();
                    obj["items"] = json!(apps_col);
                    resolved_collections.push(obj);
                }
            }
        }

        json!({
            "featured": featured,
            "collections": resolved_collections,
            "popular": popular,
            "recent": recent,
            "categories": categories,
            "totalCatalog": cat.apps.len(),
            "offline": cat.offline,
        })
    }

    fn cmd_category(
        &self,
        key: &str,
        origin: &str,
        verified_only: bool,
        order: &str,
        offset: usize,
        limit: usize,
    ) -> V {
        let cat = self.catalog.read().unwrap();
        let nix_apps = self.nix_apps.read().unwrap();
        let mut list: Vec<&AppIndex> = Vec::new();

        if origin != "nix" {
            for a in &cat.apps {
                if verified_only && !a.verified {
                    continue;
                }
                if key == "all"
                    || key.is_empty()
                    || a.category == key
                    || a.categories.iter().any(|c| c == key)
                {
                    list.push(a);
                }
            }
        }
        if origin == "nix" || origin == "all" {
            for a in nix_apps.iter() {
                if verified_only {
                    continue;
                }
                if key == "all" || key.is_empty() || a.category == key {
                    list.push(a);
                }
            }
        }

        match order {
            "recent" => list.sort_unstable_by(|a, b| {
                b.version_date
                    .cmp(&a.version_date)
                    .then_with(|| a.name.cmp(&b.name))
            }),
            "name" => list.sort_unstable_by(|a, b| a.p_name.cmp(&b.p_name)),
            _ => list.sort_unstable_by(|a, b| {
                b.popularity
                    .cmp(&a.popularity)
                    .then_with(|| b.verified.cmp(&a.verified))
                    .then_with(|| a.p_name.cmp(&b.p_name))
            }),
        }

        let total = list.len();
        let cap = limit.clamp(1, 300);
        let items: Vec<AppCard> = list
            .into_iter()
            .skip(offset)
            .take(cap)
            .map(|a| a.to_card(None))
            .collect();

        json!({
            "key": key,
            "name": if key == "all" || key.is_empty() { t("All apps") } else { category_name(key) },
            "items": items,
            "total": total,
        })
    }

    fn cmd_search(&self, q: &str, origin: &str, verified_only: bool, limit: usize) -> V {
        let cat = self.catalog.read().unwrap();
        let nix_apps = self.nix_apps.read().unwrap();
        let res = equivalences::search(&cat.apps, &nix_apps, q, origin, verified_only, limit);
        json!(res)
    }

    fn cmd_entry(&self, id: &str, origin_hint: &str) -> Result<V> {
        let cat = self.catalog.read().unwrap();
        let nix_apps = self.nix_apps.read().unwrap();
        let nix_ent = self.nix_inputs.read().unwrap();
        let st = state::load();

        // 1. System app ("system:...")
        if id.starts_with("system:") {
            let sys = system::system_programs(&st);
            let Some(app) = sys.into_iter().find(|a| a.id == id) else {
                return Err(failure("not_found", t("That system app was not found")));
            };
            return Ok(json!({
                "id": app.id,
                "name": app.name,
                "summary": app.summary,
                "description": t("This app is built into NakarOS and stays updated with the system."),
                "origin": "system",
                "remote": "nakaros",
                "category": app.category,
                "nameCategory": category_name(&app.category),
                "icon": app.icon,
                "developer": "NakarOS",
                "license": "",
                "freeLicense": true,
                "verified": true,
                "verifiedBy": "NakarOS",
                "version": app.version,
                "age": null,
                "download": 0,
                "installedBytes": 0,
                "popularity": null,
                "captures": [],
                "versions": [],
                "web": "",
                "bugsUrl": "",
                "donateUrl": "",
                "installed": app,
                "update": null,
                "permissions": null,
                "similar": [],
                "guarded": true,
                "originNote": t("Included with NakarOS. No need to install and cannot be uninstalled from the Store."),
                "notFree": false,
                "insecure": false,
                "insecureNotice": "",
                "runtimeEol": false,
            }));
        }

        // 2. App installed from file ("file:...")
        if id.starts_with("file:") {
            let files = files::list_installed(&st);
            let Some(app) = files.into_iter().find(|a| a.id == id) else {
                return Err(failure(
                    "not_found",
                    t("That file-installed app was not found"),
                ));
            };
            return Ok(json!({
                "id": app.id,
                "name": app.name,
                "summary": app.summary,
                "description": tr!("Installed from an AppImage file at {path}. Can be cleanly removed from here.", path = app.file_path),
                "origin": "file",
                "remote": "file",
                "category": app.category,
                "nameCategory": category_name(&app.category),
                "icon": app.icon,
                "developer": t("From file"),
                "license": "",
                "freeLicense": false,
                "verified": false,
                "verifiedBy": "",
                "version": app.version,
                "age": null,
                "download": 0,
                "installedBytes": app.size,
                "popularity": null,
                "captures": [],
                "versions": [],
                "web": "",
                "bugsUrl": "",
                "donateUrl": "",
                "installed": app,
                "update": null,
                "permissions": null,
                "similar": [],
                "guarded": false,
                "originNote": t("Installed from an AppImage file in your home folder. No permission sandboxing."),
                "notFree": false,
                "insecure": false,
                "insecureNotice": "",
                "runtimeEol": false,
            }));
        }

        // 3. Programa Nix ("nix:..." u origin_hint == "nix")
        if id.starts_with("nix:") || origin_hint == "nix" {
            let full_id = if id.starts_with("nix:") {
                id.to_string()
            } else {
                format!("nix:{id}")
            };
            let Some(app) = nix_apps.iter().find(|a| a.id == full_id) else {
                return Err(failure(
                    "not_found",
                    t("That package was not found in the local Nix index"),
                ));
            };
            let extra = nix::nix_extra_detail(&nix_ent, &full_id);
            let inst_list = nix::installed(&nix_ent, &st);
            let installed = inst_list.into_iter().find(|a| a.id == full_id);
            let similar = equivalences::similar(&nix_apps, app, 6);
            return Ok(json!({
                "id": app.id,
                "name": app.name,
                "summary": app.summary,
                "description": extra.description,
                "origin": "nix",
                "remote": "nixpkgs",
                "category": app.category,
                "nameCategory": category_name(&app.category),
                "icon": "",
                "developer": app.developer,
                "license": app.license,
                "freeLicense": app.free_license,
                "verified": false,
                "verifiedBy": "",
                "version": app.version,
                "age": null,
                "download": 0,
                "installedBytes": 0,
                "popularity": null,
                "captures": [],
                "versions": [],
                "web": extra.web,
                "bugsUrl": "",
                "donateUrl": "",
                "installed": installed,
                "update": null,
                "permissions": null,
                "similar": similar,
                "guarded": false,
                "originNote": nix::note_nix(),
                "notFree": app.not_free,
                "insecure": app.insecure,
                "insecureNotice": app.insecure_notice,
                "runtimeEol": false,
            }));
        }

        // 4. Flatpak / Flathub
        let installed = flatpak::list_installed(&cat, &st)
            .into_iter()
            .find(|a| a.id == id);
        let app_opt = cat.obtain(id).cloned();
        let app_opt = app_opt.as_ref();
        if app_opt.is_none() && installed.is_none() {
            return Err(failure(
                "not_found",
                t("That app was not found in the catalog"),
            ));
        }

        let extra = app_opt
            .map(|a| cat.read_detail_extra(a))
            .unwrap_or_default();
        let similar = app_opt
            .map(|a| equivalences::similar(&cat.apps, a, 6))
            .unwrap_or_default();
        // what follows uses the internet: drop the catalog lock so searches are not blocked
        drop((cat, nix_apps, nix_ent));
        let api_summary = catalog::obtain_summary_api(id);

        let mut download = app_opt.map_or(0, |a| a.download);
        let mut installed_bytes = installed.as_ref().map_or(0, |i| i.size);
        let mut runtime_eol = false;
        let mut perms_api = None;

        if let Some(ref s) = api_summary {
            if let Some(d) = s.get("download_size").and_then(V::as_u64) {
                download = d;
            }
            if installed_bytes == 0
                && let Some(sz) = s.get("installed_size").and_then(V::as_u64)
            {
                installed_bytes = sz;
            }
            runtime_eol = s
                .get("metadata")
                .and_then(|m| m.get("runtimeIsEol"))
                .and_then(V::as_bool)
                .unwrap_or(false);
            perms_api = permissions::from_summary_api(s);
        }

        let verified = app_opt.is_some_and(|a| a.verified);
        let summary_permissions = if installed.is_some() {
            let (base, over) = permissions::read_flatpak_permissions(id).unwrap_or_default();
            let base_eff = if base.shared.is_empty()
                && base.sockets.is_empty()
                && base.filesystems.is_empty()
                && base.devices.is_empty()
            {
                perms_api.unwrap_or(base)
            } else {
                base
            };
            let editable = installed.as_ref().is_some_and(|i| i.scope == "user");
            Some(permissions::parse(
                &base_eff,
                &over,
                verified,
                runtime_eol,
                editable,
            ))
        } else {
            perms_api
                .map(|p| permissions::parse(&p, &Default::default(), verified, runtime_eol, false))
        };

        let name = app_opt
            .map(|a| a.name.clone())
            .or_else(|| installed.as_ref().map(|i| i.name.clone()))
            .unwrap_or_else(|| id.into());
        let icon = app_opt
            .map(|a| {
                if !a.icon_local.is_empty() {
                    a.icon_local.clone()
                } else {
                    a.icon.clone()
                }
            })
            .unwrap_or_default();
        let category = app_opt.map_or_else(String::new, |a| a.category.clone());
        let pop = app_opt.map_or(0, |a| a.popularity);

        Ok(json!({
            "id": id,
            "name": name,
            "summary": app_opt.map_or_else(String::new, |a| a.summary.clone()),
            "description": extra.description,
            "origin": app_opt.map_or_else(
                || installed.as_ref().map_or_else(|| "flathub".into(), |i| i.origin.clone()),
                |a| a.origin.clone()
            ),
            "remote": app_opt.map_or_else(
                || installed.as_ref().map_or_else(|| "flathub".into(), |i| i.remote.clone()),
                |a| a.remote.clone()
            ),
            "category": category,
            "nameCategory": category_name(&category),
            "icon": icon,
            "developer": app_opt.map_or_else(String::new, |a| a.developer.clone()),
            "license": app_opt.map_or_else(String::new, |a| a.license.clone()),
            "freeLicense": app_opt.is_some_and(|a| a.free_license),
            "verified": verified,
            "verifiedBy": app_opt.map_or_else(String::new, |a| a.verified_by.clone()),
            "version": app_opt.map_or_else(
                || installed.as_ref().map_or_else(String::new, |i| i.version.clone()),
                |a| a.version.clone()
            ),
            "age": app_opt.and_then(|a| a.age.clone()),
            "download": download,
            "installedBytes": installed_bytes,
            "popularity": (pop > 0).then_some(pop),
            "captures": extra.captures,
            "versions": extra.versions,
            "web": extra.web,
            "bugsUrl": extra.bugs_url,
            "donateUrl": extra.donate_url,
            "installed": installed,
            "update": null,
            "permissions": summary_permissions,
            "similar": similar,
            "guarded": installed.as_ref().is_some_and(|i| i.guarded),
            "originNote": "",
            "notFree": false,
            "insecure": false,
            "insecureNotice": "",
            "runtimeEol": runtime_eol,
        }))
    }

    fn cmd_installed(&self, order: &str, filter: &str) -> V {
        let cat = self.catalog.read().unwrap();
        let nix_ent = self.nix_inputs.read().unwrap();
        let st = state::load();

        let mut all = flatpak::list_installed(&cat, &st);
        let nix_list = nix::installed(&nix_ent, &st);
        let file_list = files::list_installed(&st);
        let sys_list = system::system_programs(&st);

        let mut seen: HashSet<String> = all.iter().map(|a| a.id.clone()).collect();
        for list in [nix_list, file_list, sys_list] {
            for a in list {
                if seen.insert(a.id.clone()) {
                    all.push(a);
                }
            }
        }

        let mut c_flathub = 0usize;
        let mut c_nix = 0usize;
        let mut c_file = 0usize;
        let mut c_system = 0usize;
        let mut c_unused = 0usize;
        let mut total_bytes = 0u64;

        for a in &all {
            total_bytes = total_bytes.saturating_add(a.size);
            match a.origin.as_str() {
                "nix" => c_nix += 1,
                "file" => c_file += 1,
                "system" => c_system += 1,
                _ => c_flathub += 1,
            }
            if a.unused && !a.guarded {
                c_unused += 1;
            }
        }

        let mut filtered: Vec<_> = all
            .into_iter()
            .filter(|a| match filter {
                "flathub" => !matches!(a.origin.as_str(), "nix" | "file" | "system"),
                "nix" => a.origin == "nix",
                "file" => a.origin == "file",
                "system" => a.origin == "system",
                "unused" => a.unused && !a.guarded,
                _ => true,
            })
            .collect();

        match order {
            "size" => filtered.sort_by(|a, b| {
                b.size
                    .cmp(&a.size)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
            "usage" => filtered.sort_by(|a, b| {
                b.last_usage
                    .cmp(&a.last_usage)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
            "date" => filtered.sort_by(|a, b| {
                b.installed_in
                    .cmp(&a.installed_in)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
            _ => filtered.sort_by_key(|a| a.name.to_lowercase()),
        }

        json!({
            "items": filtered,
            "totalBytes": total_bytes,
            "counters": {
                "all": c_flathub + c_nix + c_file + c_system,
                "flathub": c_flathub,
                "nix": c_nix,
                "file": c_file,
                "system": c_system,
                "unused": c_unused,
            }
        })
    }

    fn cmd_updates(&self, check: bool) -> V {
        if check {
            state::register_check();
        }
        let text = flatpak::request_updates();
        let cat = self.catalog.read().unwrap();
        let st = state::load();
        let inst = flatpak::list_installed(&cat, &st);
        let items = flatpak::list_updates(&text, &cat, &inst);
        json!({
            "items": items,
            "lastCheck": st.settings.last_check,
            "autoUpdate": st.settings.auto_update,
            "verifyDaily": st.settings.verify_daily,
            "plugged": system::is_plugged(),
            "measure": system::metered_connection(),
        })
    }

    /// Validates free space, metered connection, and Nix policy before queueing an operation.
    fn validate_and_enqueue(self: &Arc<Self>, pet: RequestJob) -> Result<V> {
        let download_ops = matches!(
            pet.op.as_str(),
            "install" | "update" | "update_all" | "rollback" | "file_install"
        );

        // 1. Nix policy (unfree / insecure): never bypass it silently
        if pet.op == "install" && pet.origin == "nix" {
            let nix_ent = self.nix_inputs.read().unwrap();
            nix::check_policy(&nix_ent, &pet.id, pet.allow_unfree, pet.allow_insecure)?;
        }

        // 2. Free space pre-check
        if download_ops {
            let free = system::free_space(&flatpak_user_dir());
            let mut necessary = SPACE_MARGIN_BYTES;
            if pet.op == "install" && pet.origin != "nix" {
                if let Some(s) = catalog::obtain_summary_api(&pet.id)
                    && let Some(sz) = s.get("installed_size").and_then(V::as_u64)
                {
                    necessary = sz.saturating_add(SPACE_MARGIN_BYTES);
                }
            } else if pet.op == "file_install"
                && let Ok(m) = std::fs::metadata(&pet.path)
            {
                necessary = m.len().saturating_mul(2).saturating_add(50 * 1024 * 1024);
            }
            if free < necessary {
                let missing_mb = (necessary / (1024 * 1024)).max(1);
                let free_mb = free / (1024 * 1024);
                return Err(failure(
                    "space",
                    tr!(
                        "Not enough disk space ({free_mb} MB free, about {missing_mb} MB needed). Free up space before continuing.",
                        free_mb = free_mb,
                        missing_mb = missing_mb
                    ),
                ));
            }
        }

        // 3. Advance warning if the connection is metered
        let uses_network = matches!(
            pet.op.as_str(),
            "install" | "update" | "update_all" | "rollback" | "synchronize"
        ) || (pet.op == "file_install" && pet.path.ends_with(".flatpakref"));
        if uses_network && !pet.accept_measure && system::metered_connection() {
            return Err(failure(
                "metered",
                t("You are on a metered connection. Are you sure you want to download now?"),
            ));
        }

        // 4. Prevent uninstalling system apps
        if pet.op == "remove" && pet.origin == "system" {
            return Err(failure(
                "protected",
                t("This app comes with NakarOS and cannot be uninstalled from the Store"),
            ));
        }

        let res = queue::enqueue(&pet)?;
        self.ensure_queue_subscription();
        Ok(res)
    }

    fn cmd_permissions(&self, id: &str) -> Result<V> {
        let cat = self.catalog.read().unwrap();
        let st = state::load();
        let inst = flatpak::list_installed(&cat, &st);
        let es_inst = inst.iter().find(|a| a.id == id);
        let verified = cat.obtain(id).is_some_and(|a| a.verified);
        let editable = es_inst.is_some_and(|i| i.scope == "user");

        let (base, over) = if es_inst.is_some() {
            permissions::read_flatpak_permissions(id)?
        } else if let Some(s) = catalog::obtain_summary_api(id) {
            (
                permissions::from_summary_api(&s).unwrap_or_default(),
                Default::default(),
            )
        } else {
            return Err(failure(
                "not_found",
                t("No permission information available for this app"),
            ));
        };
        let res = permissions::parse(&base, &over, verified, false, editable);
        Ok(json!(res))
    }

    fn cmd_open(&self, id: &str, origin: &str) -> Result<V> {
        state::register_usage(id);
        if id.starts_with("file:") || origin == "file" {
            files::open_appimage(id)?;
        } else if id.starts_with("system:") || origin == "system" {
            let st = state::load();
            let sys = system::system_programs(&st);
            let Some(app) = sys.into_iter().find(|a| a.id == id) else {
                return Err(failure("not_found", t("That system app was not found")));
            };
            // For NakarOS's own apps (`org.nakar.<name>`), launch directly with `nakar app`
            if let Some(stem) = Path::new(&app.desktop).file_stem().and_then(|s| s.to_str())
                && let Some(nakar_app) = stem.strip_prefix("org.nakar.")
            {
                let bin = env::var_os("NAKAR_BIN")
                    .map_or_else(env::current_exe, |b| Ok(PathBuf::from(b)))?;
                Command::new(bin)
                    .args(["app", nakar_app])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()?;
            } else {
                Command::new("gtk-launch")
                    .arg(Path::new(&app.desktop).file_name().unwrap_or_default())
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .or_else(|_| {
                        Command::new("xdg-open")
                            .arg(&app.desktop)
                            .stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .spawn()
                    })?;
            }
        } else if id.starts_with("nix:") || origin == "nix" {
            nix::open(&self.nix_inputs.read().unwrap(), &state::load(), id)?;
        } else {
            flatpak::open(id)?;
        }
        Ok(json!({"ok": true}))
    }

    fn cmd_resolve_input(&self, value: &str) -> Result<V> {
        let v = value.trim();
        if v.is_empty() {
            return Ok(json!({"action": "start"}));
        }
        if let Some(q) = v.strip_prefix("search:") {
            let dec = percent_decode_str(q).decode_utf8_lossy().into_owned();
            return Ok(json!({"action": "search", "q": dec}));
        }
        if let Some(rest) = v.strip_prefix("appstream:") {
            let clean = rest
                .trim_start_matches('/')
                .trim_end_matches(".desktop")
                .to_string();
            return Ok(json!({"action": "entry", "id": clean}));
        }
        if let Some(rest) = v.strip_prefix("flatpak+https://") {
            let https = format!("https://{rest}");
            // If it points to a Flathub .flatpakref with a known ID, open its card or download the ref
            if let Some(fname) = rest.rsplit('/').next()
                && let Some(id_cand) = fname.strip_suffix(".flatpakref")
                && self.catalog.read().unwrap().obtain(id_cand).is_some()
            {
                return Ok(json!({"action": "entry", "id": id_cand}));
            }
            // Download the .flatpakref temporarily to inspect it
            let tmp = model::cache_dir().join(format!("link-{}.flatpakref", std::process::id()));
            let _ = std::fs::create_dir_all(model::cache_dir());
            let ok = !catalog::offline_mode()
                && Command::new("curl")
                    .args(["-fsSL", "--max-time", "15", "-A", "nakar", "-o"])
                    .arg(&tmp)
                    .arg(&https)
                    .status()
                    .is_ok_and(|s| s.success());
            if ok {
                let cat = self.catalog.read().unwrap();
                let nix_apps = self.nix_apps.read().unwrap();
                if let Ok(insp) = files::inspect(&tmp, &cat, &nix_apps) {
                    return Ok(json!({"action": "file", "inspection": insp}));
                }
            }
            return Err(failure(
                "network",
                t("Could not open the Flatpak install link"),
            ));
        }

        // Local path or file://
        let local_str = if let Some(r) = v.strip_prefix("file://") {
            percent_decode_str(r.strip_prefix("localhost").unwrap_or(r))
                .decode_utf8_lossy()
                .into_owned()
        } else {
            v.to_string()
        };
        let p = Path::new(&local_str);
        if p.is_file() {
            let cat = self.catalog.read().unwrap();
            let nix_apps = self.nix_apps.read().unwrap();
            let insp = files::inspect(p, &cat, &nix_apps)?;
            return Ok(json!({"action": "file", "inspection": insp}));
        }

        // Direct app identifier (Flatpak, Nix, or system)
        Ok(json!({"action": "entry", "id": v}))
    }

    fn cmd_recover(self: &Arc<Self>, action: &str) -> Result<V> {
        state::delete_active_operation();
        if action == "repair" {
            let pet = RequestJob {
                op: "repair".into(),
                id: "flatpak:repair".into(),
                name: t("Repair Flatpak").into(),
                origin: "flathub".into(),
                remote: String::new(),
                icon: String::new(),
                commit: String::new(),
                path: String::new(),
                delete_data: false,
                allow_unfree: false,
                allow_insecure: false,
                accept_measure: true,
            };
            let res = queue::enqueue(&pet)?;
            self.ensure_queue_subscription();
            Ok(
                json!({"ok": true, "message": t("Repairing interrupted installations…"), "queue": res}),
            )
        } else {
            Ok(json!({"ok": true, "message": t("Notice dismissed")}))
        }
    }

    fn serve(self: &Arc<Self>, op: &str, body: &V) -> Result<V> {
        let app_id = || -> &str {
            body["appId"]
                .as_str()
                .or_else(|| body["id"].as_str())
                .unwrap_or("")
        };
        match op {
            "state" => Ok(self.cmd_state()),
            "synchronize" => self.cmd_synchronize(body["force"].as_bool().unwrap_or(false)),
            "cover" => Ok(self.cmd_cover(body.get("collections"))),
            "category" => Ok(self.cmd_category(
                body["key"].as_str().unwrap_or("all"),
                body["origin"].as_str().unwrap_or("flathub"),
                body["verifiedOnly"].as_bool().unwrap_or(false),
                body["order"].as_str().unwrap_or("popular"),
                body["offset"].as_u64().unwrap_or(0) as usize,
                body["limit"].as_u64().unwrap_or(120) as usize,
            )),
            "search" => Ok(self.cmd_search(
                body["q"].as_str().unwrap_or(""),
                body["origin"].as_str().unwrap_or("all"),
                body["verifiedOnly"].as_bool().unwrap_or(false),
                body["limit"].as_u64().unwrap_or(80) as usize,
            )),
            "entry" => self.cmd_entry(app_id(), body["origin"].as_str().unwrap_or("")),
            "installed" => Ok(self.cmd_installed(
                body["order"].as_str().unwrap_or("name"),
                body["filter"].as_str().unwrap_or("all"),
            )),
            "updates" => Ok(self.cmd_updates(body["check"].as_bool().unwrap_or(false))),
            "enqueue" => {
                let mut obj = body.clone();
                if let Some(m) = obj.as_object_mut() {
                    if let Some(aid) = m.get("appId").and_then(V::as_str).map(str::to_string) {
                        m.insert("id".into(), json!(aid));
                    } else if !m.get("id").is_some_and(V::is_string) {
                        m.insert("id".into(), json!(""));
                    }
                }
                let pet: RequestJob = serde_json::from_value(obj)
                    .map_err(|_| failure("input", t("Missing data to start the operation")))?;
                self.validate_and_enqueue(pet)
            }
            "cancel_job" => queue::cancel(body["jobId"].as_u64().unwrap_or(0)),
            "retry_job" => {
                let tid = body["jobId"].as_u64().unwrap_or(0);
                let hist = state::load().history;
                let Some(pet) = hist
                    .into_iter()
                    .find(|t| t.job_id == tid)
                    .and_then(|t| t.request_detail)
                else {
                    return Err(failure("not_found", t("That job was not found to retry")));
                };
                self.validate_and_enqueue(pet)
            }
            "state_queue" => {
                self.ensure_queue_subscription();
                Ok(queue::queue_state())
            }
            "clean_history" => {
                state::clean_history();
                Ok(json!({"ok": true, "queue": queue::queue_state()}))
            }
            "versions" => {
                let list =
                    flatpak::list_versions(app_id(), body["remote"].as_str().unwrap_or("flathub"))?;
                Ok(json!({"commits": list}))
            }
            "permissions" => self.cmd_permissions(app_id()),
            "change_permission" => {
                let id = app_id();
                let key = body["key"].as_str().unwrap_or("");
                let active = body["active"].as_bool().unwrap_or(false);
                permissions::change_override(id, key, active)?;
                self.cmd_permissions(id)
            }
            "reset_permissions" => {
                let id = app_id();
                permissions::reset_overrides(id)?;
                self.cmd_permissions(id)
            }
            "origins" => Ok(json!({"remotes": flatpak::list_remotes()})),
            "origin_add" => {
                flatpak::add_remote(
                    body["name"].as_str().unwrap_or(""),
                    body["url"].as_str().unwrap_or(""),
                )?;
                Ok(json!({"remotes": flatpak::list_remotes()}))
            }
            "origin_remove" => {
                flatpak::remove_remote(body["name"].as_str().unwrap_or(""))?;
                Ok(json!({"remotes": flatpak::list_remotes()}))
            }
            "origin_activate" => {
                flatpak::activate_remote(
                    body["name"].as_str().unwrap_or(""),
                    body["active"].as_bool().unwrap_or(true),
                )?;
                Ok(json!({"remotes": flatpak::list_remotes()}))
            }
            "inspect_file" => {
                let path = body["path"].as_str().unwrap_or("");
                let cat = self.catalog.read().unwrap();
                let nix_apps = self.nix_apps.read().unwrap();
                let insp = files::inspect(Path::new(path), &cat, &nix_apps)?;
                Ok(json!(insp))
            }
            "open" => self.cmd_open(app_id(), body["origin"].as_str().unwrap_or("")),
            "image" => {
                let path = images::obtain_image(body["url"].as_str().unwrap_or(""))?;
                Ok(json!({"path": path}))
            }
            "settings" => {
                let saved = state::save_settings(
                    body.get("autoUpdate").and_then(V::as_bool),
                    body.get("verifyDaily").and_then(V::as_bool),
                );
                Ok(json!(saved))
            }
            "recover" => self.cmd_recover(body["action"].as_str().unwrap_or("discard")),
            "resolve_input" => self.cmd_resolve_input(body["value"].as_str().unwrap_or("")),
            _ => Err(failure("input", tr!("Unrecognized command: {op}", op = op))),
        }
    }
}

fn listen() -> i32 {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        libc::signal(libc::SIGTERM, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as *const () as libc::sighandler_t);
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
    }
    let engine = Engine::new(true);
    // If a job manager was already running (from a previous window), reconnect immediately.
    engine.ensure_queue_subscription();

    let cancelled: Arc<Mutex<HashSet<String>>> = Arc::new(Mutex::new(HashSet::new()));
    let img_slots = Arc::new((Mutex::new(0usize), std::sync::Condvar::new()));

    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(io::Result::ok) {
        if SIG_STOP.load(Ordering::Relaxed) {
            break;
        }
        let txt = line.trim();
        if txt.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<V>(txt) else {
            let _ = emit(json!({"ok": false, "code": "input", "error": t("Invalid JSON")}));
            continue;
        };
        if v["cancel"] == true {
            if let Some(id_v) = v.get("id") {
                cancelled.lock().unwrap().insert(id_v.to_string());
            }
            continue;
        }
        let id = v.get("id").cloned();
        let id_key = id.as_ref().map(ToString::to_string);
        let op = v["do"].as_str().unwrap_or("").to_string();

        // Ultra-fast local queries are resolved immediately (< 30 ms).
        if matches!(op.as_str(), "search" | "category" | "cover" | "settings") {
            let res = engine.serve(&op, &v);
            let _ = emit(pack(res, id));
            continue;
        }

        // I/O or network operations run on light threads so searches are never stalled.
        let m = engine.clone();
        let canc = cancelled.clone();
        let slots = img_slots.clone();
        thread::spawn(move || {
            let es_img = op == "image";
            if es_img {
                let (lock, cvar) = &*slots;
                let mut g = lock.lock().unwrap();
                while *g >= 4 {
                    g = cvar.wait(g).unwrap();
                }
                *g += 1;
            }
            let omitted = id_key
                .as_ref()
                .is_some_and(|k| canc.lock().unwrap().remove(k));
            let resp = if omitted {
                pack(Err(failure("cancelled", t("Operation cancelled"))), id)
            } else {
                let res = m.serve(&op, &v);
                pack(res, id)
            };
            if es_img {
                let (lock, cvar) = &*slots;
                let mut g = lock.lock().unwrap();
                *g = g.saturating_sub(1);
                cvar.notify_one();
            }
            let _ = emit(resp);
        });
    }
    0
}

/// Quiet daily check and automatic update if plugged in and not on a metered connection.
fn watch(force: bool) -> Result<V> {
    let st = state::load();
    let now = now_secs();
    if !force && !st.settings.verify_daily {
        return Ok(json!({"action": "disabled", "updates": 0}));
    }
    if !force && st.settings.last_check > 0 && now - st.settings.last_check < ONE_DAY_SECS {
        return Ok(json!({"action": "recent", "updates": 0}));
    }
    let engine = Engine::new(false);
    let _ = engine.cmd_synchronize(false);
    let upd = engine.cmd_updates(true);
    let total = upd["items"].as_array().map_or(0, Vec::len);
    let plugged = system::is_plugged();
    let measure = system::metered_connection();

    if total > 0 && st.settings.auto_update && plugged && !measure {
        let pet = RequestJob {
            op: "update_all".into(),
            id: "all".into(),
            name: t("Automatic updates").into(),
            origin: "flathub".into(),
            remote: String::new(),
            icon: String::new(),
            commit: String::new(),
            path: String::new(),
            delete_data: false,
            allow_unfree: false,
            allow_insecure: false,
            accept_measure: false,
        };
        let _ = engine.validate_and_enqueue(pet);
        return Ok(json!({
            "action": "auto_updating",
            "updates": total,
            "plugged": plugged,
            "measure": measure,
        }));
    }

    Ok(json!({
        "action": "checked",
        "updates": total,
        "plugged": plugged,
        "measure": measure,
        "autoUpdate": st.settings.auto_update,
    }))
}

fn wait_job_cli(job_id: u64) -> Result<V> {
    let lim = std::time::Instant::now() + Duration::from_secs(600);
    while std::time::Instant::now() < lim {
        let snap = queue::queue_state();
        if let Some(hist) = snap["history"].as_array()
            && let Some(done) = hist.iter().find(|t| t["jobId"].as_u64() == Some(job_id))
        {
            if done["state"].as_str() == Some("done") {
                return Ok(done.clone());
            }
            let code = done["code"].as_str().unwrap_or("failed");
            let msg = done["error"]
                .as_str()
                .unwrap_or(t("The operation did not complete successfully"));
            let static_code: &'static str = match code {
                "network" => "network",
                "space" => "space",
                "cancelled" => "cancelled",
                "unfree" => "unfree",
                "insecure" => "insecure",
                _ => "failed",
            };
            return Err(failure(static_code, msg));
        }
        thread::sleep(Duration::from_millis(80));
    }
    Err(failure("failed", t("Timed out")))
}

pub fn main(args: &[String]) -> i32 {
    let sub = args.first().map_or("", String::as_str);
    if sub == "listen" {
        return listen();
    }
    if sub == "queue" {
        return queue::serve_queue();
    }

    let engine = Engine::new(false);
    let rest = args.get(1..).unwrap_or_default();
    let has_flag = |f: &str| rest.iter().any(|a| a == f);
    let flag_val =
        |f: &str| -> Option<String> { rest.windows(2).find(|w| w[0] == f).map(|w| w[1].clone()) };
    let pos: Vec<&str> = {
        let mut out = Vec::new();
        let mut skip = false;
        for a in rest {
            if skip {
                skip = false;
                continue;
            }
            if matches!(
                a.as_str(),
                "--origin" | "--remote" | "--name" | "--order" | "--filter"
            ) {
                skip = true;
                continue;
            }
            if !a.starts_with("--") {
                out.push(a.as_str());
            }
        }
        out
    };

    let res: Result<V> = match sub {
        "state" => Ok(engine.cmd_state()),
        "synchronize" => engine.cmd_synchronize(has_flag("--force")),
        "search" => {
            let q = pos.join(" ");
            let origin = flag_val("--origin").unwrap_or_else(|| "all".into());
            Ok(engine.cmd_search(&q, &origin, has_flag("--verified"), 60))
        }
        "entry" => engine.cmd_entry(
            pos.first().copied().unwrap_or(""),
            &flag_val("--origin").unwrap_or_default(),
        ),
        "installed" => Ok(engine.cmd_installed(
            &flag_val("--order").unwrap_or_else(|| "name".into()),
            &flag_val("--filter").unwrap_or_else(|| "all".into()),
        )),
        "updates" => Ok(engine.cmd_updates(has_flag("--check"))),
        "install" => {
            let id = pos.first().copied().unwrap_or("");
            if id.is_empty() {
                Err(failure("input", t("Specify the app identifier")))
            } else {
                let origin = flag_val("--origin").unwrap_or_else(|| {
                    if id.starts_with("nix:") {
                        "nix".into()
                    } else {
                        "flathub".into()
                    }
                });
                let pet = RequestJob {
                    op: "install".into(),
                    id: id.into(),
                    name: id.into(),
                    origin,
                    remote: flag_val("--remote").unwrap_or_else(|| "flathub".into()),
                    icon: String::new(),
                    commit: String::new(),
                    path: String::new(),
                    delete_data: false,
                    allow_unfree: has_flag("--allow-unfree"),
                    allow_insecure: has_flag("--allow-insecure"),
                    accept_measure: has_flag("--force-data"),
                };
                engine.validate_and_enqueue(pet).and_then(|v| {
                    if has_flag("--wait") {
                        wait_job_cli(v["jobId"].as_u64().unwrap_or(0))
                    } else {
                        Ok(v)
                    }
                })
            }
        }
        "remove" => {
            let id = pos.first().copied().unwrap_or("");
            let origin = flag_val("--origin").unwrap_or_else(|| {
                if id.starts_with("nix:") {
                    "nix".into()
                } else if id.starts_with("file:") {
                    "file".into()
                } else if id.starts_with("system:") {
                    "system".into()
                } else {
                    "flathub".into()
                }
            });
            let pet = RequestJob {
                op: "remove".into(),
                id: id.into(),
                name: id.into(),
                origin,
                remote: String::new(),
                icon: String::new(),
                commit: String::new(),
                path: String::new(),
                delete_data: has_flag("--delete-data"),
                allow_unfree: false,
                allow_insecure: false,
                accept_measure: true,
            };
            engine.validate_and_enqueue(pet).and_then(|v| {
                if has_flag("--wait") {
                    wait_job_cli(v["jobId"].as_u64().unwrap_or(0))
                } else {
                    Ok(v)
                }
            })
        }
        "update" => {
            let target = pos.first().copied().unwrap_or("all");
            let op = if target == "all" {
                "update_all"
            } else {
                "update"
            };
            let pet = RequestJob {
                op: op.into(),
                id: target.into(),
                name: target.into(),
                origin: "flathub".into(),
                remote: String::new(),
                icon: String::new(),
                commit: String::new(),
                path: String::new(),
                delete_data: false,
                allow_unfree: false,
                allow_insecure: false,
                accept_measure: has_flag("--force-data"),
            };
            engine.validate_and_enqueue(pet).and_then(|v| {
                if has_flag("--wait") {
                    wait_job_cli(v["jobId"].as_u64().unwrap_or(0))
                } else {
                    Ok(v)
                }
            })
        }
        "versions" => flatpak::list_versions(
            pos.first().copied().unwrap_or(""),
            &flag_val("--remote").unwrap_or_else(|| "flathub".into()),
        )
        .map(|c| json!({"commits": c})),
        "rollback" => {
            let id = pos.first().copied().unwrap_or("");
            let commit = pos.get(1).copied().unwrap_or("");
            let pet = RequestJob {
                op: "rollback".into(),
                id: id.into(),
                name: id.into(),
                origin: "flathub".into(),
                remote: String::new(),
                icon: String::new(),
                commit: commit.into(),
                path: String::new(),
                delete_data: false,
                allow_unfree: false,
                allow_insecure: false,
                accept_measure: has_flag("--force-data"),
            };
            engine.validate_and_enqueue(pet).and_then(|v| {
                if has_flag("--wait") {
                    wait_job_cli(v["jobId"].as_u64().unwrap_or(0))
                } else {
                    Ok(v)
                }
            })
        }
        "repair" => {
            let pet = RequestJob {
                op: "repair".into(),
                id: "flatpak:repair".into(),
                name: t("Repair Flatpak").into(),
                origin: "flathub".into(),
                remote: String::new(),
                icon: String::new(),
                commit: String::new(),
                path: String::new(),
                delete_data: false,
                allow_unfree: false,
                allow_insecure: false,
                accept_measure: true,
            };
            engine.validate_and_enqueue(pet).and_then(|v| {
                if has_flag("--wait") {
                    wait_job_cli(v["jobId"].as_u64().unwrap_or(0))
                } else {
                    Ok(v)
                }
            })
        }
        "permissions" => engine.cmd_permissions(pos.first().copied().unwrap_or("")),
        "permission" => {
            let id = pos.first().copied().unwrap_or("");
            let key = pos.get(1).copied().unwrap_or("");
            let active = matches!(pos.get(2).copied(), Some("1" | "true" | "si" | "sí" | "on")); // untranslated
            permissions::change_override(id, key, active).and_then(|()| engine.cmd_permissions(id))
        }
        "permissions-reset" => {
            let id = pos.first().copied().unwrap_or("");
            permissions::reset_overrides(id).and_then(|()| engine.cmd_permissions(id))
        }
        "origins" => Ok(json!({"remotes": flatpak::list_remotes()})),
        "origin-add" => flatpak::add_remote(
            pos.first().copied().unwrap_or(""),
            pos.get(1).copied().unwrap_or(""),
        )
        .map(|()| json!({"remotes": flatpak::list_remotes()})),
        "origin-remove" => flatpak::remove_remote(pos.first().copied().unwrap_or(""))
            .map(|()| json!({"remotes": flatpak::list_remotes()})),
        "origin-state" => flatpak::activate_remote(
            pos.first().copied().unwrap_or(""),
            matches!(pos.get(1).copied(), Some("1" | "true" | "si" | "sí" | "on")), // untranslated
        )
        .map(|()| json!({"remotes": flatpak::list_remotes()})),
        "file-inspect" => {
            let cat = engine.catalog.read().unwrap();
            let nix_apps = engine.nix_apps.read().unwrap();
            files::inspect(
                Path::new(pos.first().copied().unwrap_or("")),
                &cat,
                &nix_apps,
            )
            .map(|i| json!(i))
        }
        "file-install" => {
            let path = pos.first().copied().unwrap_or("");
            let pet = RequestJob {
                op: "file_install".into(),
                id: format!("file:{}", model::clean_slug(path)),
                name: flag_val("--name").unwrap_or_default(),
                origin: "file".into(),
                remote: String::new(),
                icon: String::new(),
                commit: String::new(),
                path: path.into(),
                delete_data: false,
                allow_unfree: false,
                allow_insecure: false,
                accept_measure: has_flag("--force-data"),
            };
            engine.validate_and_enqueue(pet).and_then(|v| {
                if has_flag("--wait") {
                    wait_job_cli(v["jobId"].as_u64().unwrap_or(0))
                } else {
                    Ok(v)
                }
            })
        }
        "file-remove" => {
            files::remove_appimage(pos.first().copied().unwrap_or("")).map(|()| json!({"ok": true}))
        }
        "settings" => Ok(json!(state::load().settings)),
        "settings-save" => {
            let raw = pos.first().copied().unwrap_or("{}");
            serde_json::from_str::<V>(raw)
                .map_err(|_| failure("input", t("Invalid settings JSON")))
                .map(|v| {
                    json!(state::save_settings(
                        v.get("autoUpdate").and_then(V::as_bool),
                        v.get("verifyDaily").and_then(V::as_bool),
                    ))
                })
        }
        "watch" => watch(has_flag("--force")),
        "open" => engine.cmd_open(
            pos.first().copied().unwrap_or(""),
            &flag_val("--origin").unwrap_or_default(),
        ),
        "queue-state" => Ok(queue::queue_state()),
        _ => Err(failure(
            "input",
            "Usage: nakar store listen | state | synchronize | search | entry | installed | updates | install | remove | update | versions | rollback | repair | permissions | origins | file-inspect | file-install | watch",
        )),
    };

    let ok = res.is_ok();
    let _ = emit(pack(res, None));
    if ok { 0 } else { 1 }
}

/// Lightweight helper shared with `rust/finder`: suggests searching the Store with a note if there is a Windows equivalent.
pub fn finder_suggestion(query: &str) -> Option<(String, String, String)> {
    let q = query.trim();
    if q.len() < 2 {
        return None;
    }
    // Do not suggest the Store for obvious URLs or plain numbers
    if q.starts_with("http://")
        || q.starts_with("https://")
        || q.bytes().all(|b| {
            b.is_ascii_digit()
                || matches!(
                    b,
                    b' ' | b'+' | b'-' | b'*' | b'/' | b'.' | b',' | b'%' | b'(' | b')'
                )
        })
    {
        return None;
    }
    let pleg = model::fold(q);
    let q_eff = equivalences::correct_typo(&pleg).unwrap_or(&pleg);
    if let Some(eq) = equivalences::search_equivalence(q_eff) {
        return Some((
            tr!("Search \"{q}\" in Store", q = q),
            eq.explanation.to_string(),
            format!("search:{q}"),
        ));
    }
    Some((
        tr!("Search \"{q}\" in Store", q = q),
        t("Install apps from Flathub or Nix").into(),
        format!("search:{q}"),
    ))
}
