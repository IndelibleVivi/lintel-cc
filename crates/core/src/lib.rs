//! Lintel's single filesystem plan/execution authority.
mod archive;
mod auth_cleanup;
#[cfg(test)]
mod auth_cleanup_tests;
mod auth_sources;
#[cfg(test)]
mod baseline_tests;
mod cleanup;
mod client_data;
mod client_workflow;
mod comparison_control;
mod components;
mod config_control;
mod context;
mod jobs;
mod keychain;
mod launch;
#[cfg(test)]
mod lifecycle_tests;
mod network;
mod observe;
mod package;
mod policy;
mod residue;
mod residue_archive;
mod service;
mod session;
mod settings;
#[cfg(test)]
mod settings_tests;
mod snapshot;
#[cfg(test)]
mod snapshot_tests;
mod storage;
mod work;
#[cfg(test)]
mod work_tests;
use fs2::FileExt;
use policy::RULE;
use serde_json::{json, Value};
use std::process::Command;
#[cfg(target_os = "macos")]
use std::process::Stdio;
use std::{
    fs::{self, OpenOptions},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};
use storage::*;

#[derive(Debug)]
pub struct Error {
    pub code: String,
    pub message: String,
    pub reason: Option<&'static str>,
}
pub type Result<T> = std::result::Result<T, Error>;
pub(crate) fn err(code: &str, message: &str) -> Error {
    Error {
        code: code.into(),
        message: message.into(),
        reason: None,
    }
}
fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}
fn id() -> String {
    uuid::Uuid::new_v4().to_string()
}
fn string<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| err("invalid_request", &format!("缺少有效的 {key}")))
}
fn safe_id(v: &Value, key: &str) -> Result<String> {
    let s = string(v, key)?;
    uuid::Uuid::parse_str(s).map_err(|_| err("invalid_id", "目标 ID 格式无效"))?;
    Ok(s.into())
}
fn valstr(v: &Value) -> Value {
    if v.is_string() {
        v.clone()
    } else {
        Value::Null
    }
}
fn find_executable(home: &Path, path: Option<&std::ffi::OsStr>) -> Option<String> {
    // Non-interactive SSH need not inherit the user's ~/.local/bin PATH.
    // PATH keeps its precedence; the native install fallback is this user's only.
    let candidates = path
        .into_iter()
        .flat_map(std::env::split_paths)
        .map(|d| d.join("claude"))
        .chain(std::iter::once(home.join(".local/bin/claude")));
    candidates
        .filter(|p| {
            fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
        .find_map(|p| p.canonicalize().ok())
        .map(|p| p.to_string_lossy().into_owned())
}

/// Direct-TTY launch used by the trusted dedicated CLI branch and, on non-macOS,
/// the headless runner. It requires a real interactive TTY, then execs the fixed
/// client with the frozen cwd/config/argv. On success `exec` replaces this
/// process, so the durable launch record stays at its "attempted/pending" state
/// rather than claiming the client completed; only a failed exec returns.
fn direct_tty_launch(
    auth_context: &Value,
    project_cwd: &Path,
    executable: &str,
    proxy_url: Option<&str>,
    extra_args: &[String],
) -> Result<Value> {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(err(
            "terminal_required",
            "此启动需要真实交互终端（stdin 与 stdout 均为 TTY）；不会在隐藏管道中启动。",
        ));
    }
    let mut command = Command::new(executable);
    command.current_dir(project_cwd);
    keychain::configure_execution(&mut command, auth_context)?;
    if let Some(url) = proxy_url {
        for key in ["HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy"] {
            command.env(key, url);
        }
    }
    command.args(extra_args);
    use std::os::unix::process::CommandExt;
    let failure = command.exec();
    Err(err(
        "launch_failed",
        &format!("无法启动客户端进程：{failure}"),
    ))
}

fn physical(path: &Path) -> Result<PathBuf> {
    if !path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(err("invalid_path", "需要不含父目录跳转的绝对路径"));
    }
    if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(err("symlink_target", "请选择实际目录，不使用符号链接"));
    }
    Ok(path.canonicalize()?)
}

pub struct Engine {
    home: PathBuf,
    state: PathBuf,
    accept_hook: Option<fn(&Value)>,
    // The runner's factual selected execution context for this submission. It is
    // set only through the internal builder below, never from request JSON, so a
    // caller cannot forge a systemd-grade survival claim.
    execution_context: Option<Value>,
    // Internal direct-TTY launch mode, set only by the trusted runner CLI
    // interactive branch (never from request JSON or an environment variable), so
    // a JSON/pipe caller can never select a direct exec in place of the App's
    // macOS Terminal opener.
    interactive_direct: bool,
    #[cfg(test)]
    service_fixture: Option<PathBuf>,
    #[cfg(test)]
    settings_write_hook: Option<fn(&str)>,
    #[cfg(test)]
    executable_search_path: Option<std::ffi::OsString>,
    // Test-only fixed opener: intercepts the App macOS Terminal script so unit
    // tests never spawn a real Terminal. Never present in production.
    #[cfg(test)]
    launch_opener: Option<fn(&Path, &str) -> Result<Value>>,
    // Test-only fault-injection seam for the resume window. Invoked with a phase
    // name after the full decrypt and package/digest validation but BEFORE the
    // post-decrypt identity/startup recheck ("pre_intent"), and after the
    // verified private copy plus staging cleanup but before the final pre-launch
    // recheck ("pre_launch"). Lets a synthetic test model a real external writer
    // that mutates settings/MCP during the decrypt or copy window. Never present
    // in production.
    #[cfg(test)]
    resume_window_hook: Option<fn(&str)>,
    // Test-only synthetic host network adapter. When present, unit tests read
    // and mutate only the in-memory fixture; when absent, a unit-test Engine
    // refuses host network access rather than touching the real machine.
    #[cfg(test)]
    network_fixture: Option<Box<dyn crate::network::HostNetwork>>,
    // Test-only probe substitution: returns the shaped `lintel.network-probe/1`
    // value for a frozen spec. Never present in production, where the real
    // egress probe runs.
    #[cfg(test)]
    network_probe_hook: Option<fn(&crate::network::ProbeSpec, &str, &str) -> Result<Value>>,
}
impl Engine {
    pub fn new(home: PathBuf, state: PathBuf) -> Result<Self> {
        let home = physical(&home)?;
        if !state.exists() {
            fs::create_dir_all(&state)?;
        }
        let state = physical(&state)?;
        private_dir(&state)?;
        for name in ["plans", "jobs", "environments", "archives", "baselines"] {
            private_dir(&state.join(name))?;
        }
        Ok(Self {
            home,
            state,
            accept_hook: None,
            execution_context: None,
            interactive_direct: false,
            #[cfg(test)]
            service_fixture: None,
            #[cfg(test)]
            settings_write_hook: None,
            #[cfg(test)]
            executable_search_path: None,
            #[cfg(test)]
            launch_opener: None,
            #[cfg(test)]
            resume_window_hook: None,
            #[cfg(test)]
            network_fixture: None,
            #[cfg(test)]
            network_probe_hook: None,
        })
    }
    fn executable(&self) -> Option<String> {
        #[cfg(test)]
        if let Some(path) = &self.executable_search_path {
            return find_executable(&self.home, Some(path));
        }
        find_executable(&self.home, std::env::var_os("PATH").as_deref())
    }
    fn path(&self, dir: &str, id: &str) -> PathBuf {
        self.state.join(dir).join(format!("{id}.json"))
    }
    pub fn request(&self, r: Value) -> Value {
        let result = (|| {
            // These readers already support atomic journal snapshots while
            // a writer is active. Do not let a long scan occupy the writer lock.
            if matches!(r["command"].as_str(), Some("jobs_page" | "job_detail_page")) {
                return self.dispatch(&r);
            }
            let lock_path = self.state.join("operation.lock");
            guard(&lock_path)?;
            let lock = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .mode(0o600)
                .custom_flags(libc::O_NOFOLLOW)
                .open(lock_path)?;
            if lock.try_lock_exclusive().is_err() {
                match r["command"].as_str() {
                    Some("jobs") => return self.dispatch(&r),
                    Some("job") => {
                        let key = if r.get("job_id").is_some() {
                            "job_id"
                        } else {
                            "plan_id"
                        };
                        let jid = safe_id(&r, key)?;
                        let path = self.path("jobs", &jid);
                        if !path.exists() {
                            return Err(err("job_not_found", "任务尚未持久接收"));
                        }
                        return self.load_job(&path, &jid); // Atomic journal snapshots while the actual writer owns the lock.
                    }
                    _ => {
                        return Err(err(
                            "target_busy",
                            "另一个 Lintel 操作正在执行，请查询原任务",
                        ))
                    }
                }
            }
            let response = self.dispatch(&r);
            // Release explicitly: a concurrent subprocess fork may briefly retain
            // the open file description until exec closes inherited descriptors.
            fs2::FileExt::unlock(&lock)?;
            response
        })();
        match result {
            Ok(data) => json!({"ok":true,"data":data}),
            Err(e) => {
                let mut error = json!({"code":e.code,"message":e.message});
                if let Some(reason) = e.reason {
                    error["reason"] = json!(reason);
                }
                json!({"ok":false,"error":error})
            }
        }
    }
    fn inventory(&self) -> Result<Vec<Value>> {
        let p = self.state.join("inventory.json");
        if !p.exists() {
            return Ok(vec![]);
        }
        load(&p)?
            .as_array()
            .cloned()
            .ok_or_else(|| err("invalid_inventory", "环境登记文件损坏"))
    }
    fn env(&self, r: &Value) -> Result<Value> {
        let eid = safe_id(r, "environment_id")?;
        self.inventory()?
            .into_iter()
            .find(|e| e["id"] == eid)
            .ok_or_else(|| err("environment_missing", "没有找到此环境"))
    }
    fn register(&self, name: &str, root: &Path, owned: bool) -> Result<Value> {
        self.register_with_id(name, root, owned, &id())
    }
    fn register_with_id(
        &self,
        name: &str,
        root: &Path,
        owned: bool,
        environment_id: &str,
    ) -> Result<Value> {
        let root = physical(root)?;
        guard(&root)?;
        if !root.is_dir() || root == Path::new("/") || root == self.home {
            return Err(err("invalid_root", "请选择专用配置目录"));
        }
        let mut all = self.inventory()?;
        if let Some(e) = all
            .iter()
            .find(|e| e["root"] == root.to_string_lossy().as_ref())
        {
            return Ok(e.clone());
        }
        let env = policy::environment(
            json!({"id":environment_id,"name":name,"host":"local","surface":"claude-code","root":root,"ownership":if owned{"lintel"}else{"registered"},"status":"discovered","credential_scope":"unverified"}),
            self.executable(),
        );
        all.push(env.clone());
        save(&self.state.join("inventory.json"), &json!(all))?;
        Ok(env)
    }
    fn create(&self, name: &str, journal: Option<(&mut Value, &Path)>) -> Result<Value> {
        let root = self.state.join("environments").join(id());
        let environment_id = id();
        if let Some((receipt, path)) = journal {
            receipt["new_environment_id"] = json!(environment_id);
            receipt["new_root"] = json!(root);
            // These are intent until registration succeeds. A failed journal
            // prevents creation; a failed registration retains the exact path.
            save(path, receipt)?;
        }
        private_dir(&root)?;
        self.register_with_id(name, &root, true, &environment_id)
    }
    /// Create the exact environment frozen at preview time. Rechecks the frozen
    /// parent identity and the absence of the planned root before any creation,
    /// so a plan can never silently land on a different/newer root.
    fn create_frozen(
        &self,
        name: &str,
        frozen: &Value,
        journal: Option<(&mut Value, &Path)>,
    ) -> Result<Value> {
        let plan = json!({"extra":{"frozen_target":frozen}});
        let root = work::check_frozen_target(&plan)?;
        let environment_id = string(frozen, "new_environment_id")?.to_string();
        if let Some((receipt, path)) = journal {
            receipt["new_environment_id"] = json!(environment_id);
            receipt["new_root"] = json!(root);
            save(path, receipt)?;
        }
        private_dir(&root)?;
        let root = physical(&root)?;
        self.register_with_id(name, &root, true, &environment_id)
    }
    fn settings(&self, e: &Value) -> Result<(PathBuf, Value, Value)> {
        let root = PathBuf::from(string(e, "root")?);
        guard(&root)?;
        let path = root.join("settings.json");
        let snap = snapshot(&path)?;
        let doc = if snap.is_null() {
            json!({})
        } else {
            load(&path)?
        };
        if !doc.is_object() || doc.get("env").is_some_and(|x| !x.is_object()) {
            return Err(err(
                "unsupported_settings",
                "settings.json 或 env 必须是 JSON 对象；原文件未改动",
            ));
        }
        for (key, _) in policy::fields() {
            if doc["env"].get(key).is_some_and(|v| !v.is_string()) {
                return Err(err(
                    "unsupported_settings",
                    "外发设置包含非字符串值，需要先修复该来源",
                ));
            }
        }
        Ok((path, doc, snap))
    }
    fn warnings(&self, e: &Value) -> Vec<String> {
        let mut out=vec!["这里只检查已登记 root 的 user settings；项目、组织策略、IDE 与已有进程的生效状态尚未确认。".into(),"独立配置目录不是 OS sandbox；某类 Console 登录位于目录外。".into()];
        if e["executable"].is_null() {
            out.push("没有在 PATH 中找到 Claude Code；可先准备环境，安装后重新发现。".into())
        }
        out
    }
    fn block_managed(&self, e: &Value) -> Result<()> {
        let root = PathBuf::from(string(e, "root")?);
        let candidates = [
            root.join("managed-settings.json"),
            self.home.join(".claude/managed-settings.json"),
            PathBuf::from("/Library/Application Support/ClaudeCode/managed-settings.json"),
            PathBuf::from("/etc/claude-code/managed-settings.json"),
        ];
        if candidates.iter().any(|p| p.exists()) {
            return Err(err(
                "managed_settings",
                "发现组织管理配置；当前适配器不能可靠解释控制权，未生成覆盖操作",
            ));
        }
        Ok(())
    }
    /// Read back a deeply frozen plan for CLI display. The private raw snapshot,
    /// root identity and internal `extra` are stripped exactly as a preview
    /// would strip them; no passphrase or other secret is ever stored in a plan,
    /// so none can leak here. A missing or damaged plan is a specific error.
    fn plan_show(&self, r: &Value) -> Result<Value> {
        let pid = safe_id(r, "plan_id")?;
        let path = self.path("plans", &pid);
        if !path.exists() {
            return Err(err("plan_not_found", "没有找到这份计划"));
        }
        let p = load(&path)?;
        if !p.is_object() || !p["hash"].is_string() {
            return Err(err("invalid_plan", "保存的计划损坏，无法读取"));
        }
        let mut unhashed = p.clone();
        unhashed.as_object_mut().unwrap().remove("hash");
        if p["hash"] != digest(&serde_json::to_vec(&unhashed)?) {
            return Err(err("plan_changed", "保存的计划已变化，无法据此读取"));
        }
        public_plan(p)
    }
    fn plan(
        &self,
        e: &Value,
        kind: &str,
        title: &str,
        changes: Value,
        preserves: Vec<&str>,
        actions: Value,
        extra: Value,
    ) -> Result<Value> {
        let mut extra = extra;
        if matches!(kind, "launch" | "resume") {
            extra["lightweight_changes"] = self
                .dispatch(&json!({"command":"drift","environment_id":e["id"],"lightweight":true}))
                .unwrap_or_else(
                    |error| json!({"status":"incomplete","changes":[],"error":{"code":error.code}}),
                );
        }
        // Freeze the raw settings bytes and root identity without parsing:
        // plans that never write settings (rebuild/cleanup/import) must not be
        // gated on a parseable settings file. Settings-writing plans parse
        // separately in their dispatch arm before calling this.
        let root = PathBuf::from(string(e, "root")?);
        guard(&root)?;
        let settings_path = if kind == "config_edit" {
            PathBuf::from(string(&extra, "config_path")?)
        } else {
            root.join("settings.json")
        };
        let snap = auth_cleanup::settings_binding(&settings_path, &extra)?;
        let rm = fs::metadata(&root)?;
        use std::os::unix::fs::MetadataExt;
        // Archive-only preserves the source environment and never launches a
        // client or edits configuration. Configuration/OS-isolation caveats
        // would describe a different operation in this approval.
        let mut warnings = if kind == "archive" {
            vec![]
        } else {
            self.warnings(e)
        };
        if kind == "config_edit" {
            warnings[0] =
                "只修改预览内明确选择的配置来源；静态配置、真实加载与运行效果分别核对。".into();
        } else if kind == "cleanup" && extra["authentication"]["schema"] == "lintel.auth-cleanup/1"
        {
            warnings[0] = "按预览选择精确移除本地认证来源；来源存在不等于正在使用，其他执行上下文与服务端撤销仍需独立核对。".into();
        }
        if extra["policy"]["keep_remote_control"] == true {
            warnings.push(
                extra["policy"]["remote_control"]["summary"]
                    .as_str()
                    .unwrap()
                    .into(),
            );
        }
        if kind != "config_edit"
            && extra["policy"].is_object()
            && changes
                .as_array()
                .is_some_and(|v| v.iter().any(|change| change["after"].is_null()))
        {
            warnings.push("仅删除预览中显式选择的 user settings 字段；删除后此来源不再提供该开关，不保证功能开启。外部 shell/项目/组织配置不受修改，已有进程中的变量需重新启动才会重新读取。".into());
        }
        let mut p = json!({"id":id(),"environment_id":e["id"],"kind":kind,"title":title,"changes":changes,"preserves":preserves,"warnings":warnings,"actions":actions,"created_at":now(),"status":"planned","rule_version":RULE,"root":e["root"],"root_identity":[rm.dev(),rm.ino()],"snapshot":snap,"extra":extra});
        if kind == "service_quiesce" {
            self.freeze_service_hold(&mut p)?;
        }
        p["hash"] = json!(digest(&serde_json::to_vec(&p)?));
        save(&self.path("plans", string(&p, "id")?), &p)?;
        public_plan(p)
    }
    fn dispatch(&self, r: &Value) -> Result<Value> {
        match string(r, "command")? {
            "discover" => {
                let root = self.home.join(".claude");
                if root.is_dir() {
                    let _ = self.register("Claude Code · 默认环境", &root, false);
                }
                let mut all = self.inventory()?;
                let exe = self.executable();
                for e in &mut all {
                    *e = policy::environment(e.clone(), exe.clone());
                }
                save(&self.state.join("inventory.json"), &json!(all))?;
                Ok(
                    json!({"environments":all,"capabilities":[{"name":"Claude Code 配置","status":"available","reason":"精确字段预览、读回与恢复；运行时效果另行验证"},{"name":"工作内容迁入","status":"available","reason":"加密归档与选择性迁入；不会注销共享凭据"},{"name":"浏览器伴随扩展","status":"separate_module","reason":"需要安装并配对对应 profile"},{"name":"IPv4 / IPv6 路径","status":"available","reason":"显式四格 HTTPS 出口实测与 Lintel 连接地址族控制"},{"name":"宿主 IPv6 配置","status":if cfg!(target_os="macos"){"requires_explicit_approval"}else{"not_supported"},"reason":"macOS 完整预览、系统授权、读回与原配置恢复；Linux 只读；真实系统验收独立"},{"name":"网络强约束","status":"not_delivered","reason":"未安装或验证平台高权限组件"},{"name":"Linux systemd service","status":if cfg!(target_os="linux"){"requires_explicit_target"}else{"linux_runner_only"},"reason":"精确 root 绑定、独立批准暂停/恢复与持久 blocker；user manager/logout 与 reboot 需实时复查"},{"name":"Claude Desktop / IDE","status":"not_delivered","reason":"当前不修改这些入口"}]}),
                )
            }
            "register" => self.register(string(r, "name")?, Path::new(string(r, "root")?), false),
            "create_environment" => self.create(string(r, "name")?, None),
            "inspect_components" => self.inspect_components(r),
            "config_inspect" => self.config_inspect(r),
            "config_read" => self.config_read(r),
            "plan_config_edit" => self.plan_config_edit(r),
            "plan_config_apply" => self.plan_config_apply(r),
            "config_restore_inspect" => self.config_restore_inspect(r),
            "plan_config_restore" => self.plan_config_restore(r),
            "inspect" => {
                let e = policy::environment(self.env(r)?, self.executable());
                let (path, doc, _) = self.settings(&e)?;
                let settings:Vec<Value>=policy::fields().map(|(key,label)|{let masked=config_control::masked_setting(key,&doc["env"][key]);json!({"key":key,"label":label,"value":if masked{Value::Null}else{valstr(&doc["env"][key])},"masked":masked,"source":path,"effect_timing":"next_launch","runtime_verified":false,"status":policy::setting_status(key,&doc["env"][key])})}).collect();
                let assets = work::summaries(Path::new(string(&e, "root")?))?;
                Ok(
                    json!({"environment":e,"settings":settings,"assets":assets,"policy":policy::assessment(&doc,&e["product_evidence"],policy::trusted_devices(r)?),"warnings":self.warnings(&e)}),
                )
            }
            // Read-only capacity preflight: metadata only, no content read, no
            // digest, no Claude, no credential. It does not mutate the
            // environment, its work, or Lintel state beyond the operation lock.
            "work_preflight" => {
                let e = self.env(r)?;
                let categories = work::categories(r)?;
                if categories.is_empty() {
                    return Err(err(
                        "invalid_categories",
                        "容量预检需要至少选择一种工作类别；空选择不会被当作通过",
                    ));
                }
                let root = PathBuf::from(string(&e, "root")?);
                let report = work::preflight(string(&e, "id")?, &root, &categories, r)?;
                Ok(report)
            }
            // Read-only bounded metadata inventory for the finite work-selection
            // UI. Metadata only: no content, digest of content, Claude, or state.
            "work_inventory" => {
                let e = self.env(r)?;
                let categories = work::categories(r)?;
                if categories.is_empty() {
                    return Err(err(
                        "invalid_categories",
                        "工作原件清单需要至少选择一种工作类别；空选择不会被当作通过",
                    ));
                }
                let root = PathBuf::from(string(&e, "root")?);
                let report = work::inventory(string(&e, "id")?, &root, &categories, r)?;
                Ok(report)
            }
            "plan_policy" => {
                if r.get("config_path").is_some() {
                    return self.plan_config_policy(r);
                }
                let e = policy::environment(self.env(r)?, self.executable());
                self.block_managed(&e)?;
                let (path, doc, _) = self.settings(&e)?;
                let preset = string(r, "preset")?;
                let (changes, assessment) = policy::plan(&doc, &e["product_evidence"], r, &path)?;
                // A masked public diff cannot carry restoration bytes. Use the
                // existing encrypted configuration path before changing such a
                // field, preserving the exact original for selected restoration.
                if changes
                    .as_array()
                    .is_some_and(|items| items.iter().any(|change| change["masked"] == true))
                {
                    let mut request = r.clone();
                    request["config_path"] = json!(path);
                    return self.plan_config_policy(&request);
                }
                let p = self.plan(
                    &e,
                    "policy",
                    match preset {
                        "reduce" => "减少外发",
                        "custom" => "自定义保护",
                        _ => "保持功能",
                    },
                    changes,
                    vec![
                        "登录与凭据",
                        "会话、指令与记忆",
                        "未选择的配置字段与通用代理",
                        "其他环境与运行中的客户端会话",
                    ],
                    json!([{"id":"settings","label":"应用明确的外发设置并读回","reversible":true}]),
                    json!({"preset":preset,"product":e["product_evidence"],"policy":assessment}),
                )?;
                Ok(p)
            }
            "plan_restore" => {
                let jid = safe_id(r, "job_id")?;
                let job = self.dispatch(&json!({"command":"job","job_id":jid}))?;
                // A network task restores host-shared configuration, not
                // settings; route it to the finite network restore path before
                // any settings/root assumption.
                if !job["network_change"].is_null() {
                    return self.plan_network_restore(r);
                }
                if job["restorable"] != true {
                    return Err(err("not_restorable", "此任务没有可恢复的配置改动"));
                }
                let old = load(&self.path("plans", string(&job, "plan_id")?))?;
                if !old.is_object() || !old["hash"].is_string() {
                    return Err(err("invalid_plan", "保存的计划损坏，无法据此恢复"));
                }
                let mut unhashed = old.clone();
                unhashed.as_object_mut().unwrap().remove("hash");
                if old["hash"] != digest(&serde_json::to_vec(&unhashed)?) {
                    return Err(err("plan_changed", "保存的计划已变化，无法据此恢复"));
                }
                let old = if old["kind"] == "client_workflow" {
                    client_workflow::config_step(&old)
                        .ok_or_else(|| err("not_restorable", "组合没有配置步骤"))?
                } else {
                    old
                };
                if old["kind"] == "config_edit" {
                    let selected: Vec<_> = old["extra"]["config_patches"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|patch| patch["key"].clone())
                        .collect();
                    return self.plan_config_restore(&json!({"environment_id":old["environment_id"],"job_id":jid,"selected_keys":selected}));
                }
                let e = self.settings_plan_environment(&old)?;
                let (path, doc, _) = self.settings(&e)?;
                let mut changes = vec![];
                for c in old["changes"]
                    .as_array()
                    .ok_or_else(|| err("invalid_plan", "计划损坏"))?
                {
                    if c["masked"] == true {
                        return Err(err("not_restorable","原保护任务没有记录遮蔽原值，不能把空值当作恢复材料；请使用加密配置备份或重新编辑"));
                    }
                    let k = string(c, "key")?;
                    if valstr(&doc["env"][k]) != c["after"] {
                        return Err(err(
                            "restore_conflict",
                            "相关设置在任务后被修改，保留后续编辑；请重新查看来源并选择方案",
                        ));
                    }
                    changes.push(json!({"key":k,"label":c["label"],"before":c["after"],"after":c["before"],"path":path}));
                }
                self.plan(
                    &e,
                    "restore",
                    "恢复配置",
                    json!(changes),
                    vec!["任务后修改的其他字段", "当前登录与工作内容"],
                    json!([{"id":"settings","label":"恢复仍属于本工具的字段","reversible":true}]),
                    json!({"original_job":jid}),
                )
            }
            "plan_reset" => self.plan_rebuild(r),
            "plan_archive" => self.plan_archive(r),
            "plan_preserve" => self.plan_preserve(r),
            "plan_show" => self.plan_show(r),
            "network_inspect" => self.network_inspect(r),
            "network_probe" => self.network_probe(r),
            "plan_network_ipv6" => self.plan_network_ipv6(r),
            "plan_network_restore" => self.plan_network_restore(r),
            "plan_launch" => self.plan_launch(r),
            "launch_request" => self.launch_request(r),
            "plan_resume" => self.plan_resume(r),
            "resume_request" => self.resume_request(r),
            "launch_query" => self.launch_query(r),
            "launches" => self.launches(),
            "service_inspect" => self.service_inspect(r),
            "plan_service_quiesce" => self.plan_service_quiesce(r),
            "plan_service_resume" => self.plan_service_resume(r),
            "cleanup_inspect" => self.cleanup_inspect(r),
            "residue_inventory" => self.residue_inventory(r),
            "identity_inspect" => self.identity_inspect(r),
            "snapshot_save" => self.snapshot_save(r),
            "snapshot_list" => self.snapshot_list(r),
            "snapshot_compare" => self.snapshot_compare(r),
            "snapshot_accept" => self.snapshot_accept(r),
            "env_compare" => self.env_compare(r),
            "auth_probe" => self.auth_probe(r),
            "auth_inventory" => self.auth_inventory(r),
            "auth_verify" => self.auth_verify(r),
            "plan_cleanup" => self.plan_cleanup(r),
            "plan_identity_reset" => self.plan_identity_reset(r),
            "plan_client_workflow" => self.plan_client_workflow(r),
            "residue_archive_inspect" => self.residue_archive_inspect(r),
            "plan_residue_restore" => self.plan_residue_restore(r),
            "reactivate_environment" => {
                let e = self.env(r)?;
                let mut all = self.inventory()?;
                for item in &mut all {
                    if item["id"] == e["id"] {
                        item["status"] = json!("discovered");
                    }
                }
                save(&self.state.join("inventory.json"), &json!(all))?;
                Ok(json!({"status":"reactivated","environment_id":e["id"]}))
            }
            "archive_inspect" => self.archive_inspect(r),
            "archive_read" => self.archive_read(r),
            "session_read" => self.session_read(r),
            "plan_import" => self.plan_import(r),
            "execute" => self.execute(r),
            "jobs" => self.list_jobs(),
            "jobs_page" => self.jobs_page(r),
            "job_detail_page" => self.job_detail_page(r),
            "job" => {
                let key = if r.get("job_id").is_some() {
                    "job_id"
                } else {
                    "plan_id"
                };
                let jid = safe_id(r, key)?;
                let p = self.path("jobs", &jid);
                if !p.exists() {
                    return Err(err("job_not_found", "任务尚未持久接收；没有执行证据"));
                }
                let mut j = self.load_job(&p, &jid)?;
                let settings_reconciled = self.reconcile_settings_write(&mut j);
                let network_reconciled = self.reconcile_network_job(&mut j);
                let reconciled = settings_reconciled || network_reconciled;
                if ["accepted", "executing", "verifying"]
                    .iter()
                    .any(|s| j["status"] == *s)
                {
                    j["status"] = json!("needs_reconciliation");
                    j["warnings"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!("先前执行被中断；不要重试破坏性步骤。"));
                    save(&p, &j)?;
                } else if reconciled {
                    save(&p, &j)?;
                }
                // Recompute the structured result so a queried receipt always
                // carries it even if it was written by an earlier version.
                if let Some(plan_id) = j["plan_id"].as_str() {
                    if let Ok(plan) = load(&self.path("plans", plan_id)) {
                        if plan["kind"] != "launch" && plan["kind"] != "resume" {
                            j["task_result"] = task_result(&plan, &j);
                        }
                    }
                }
                Ok(j)
            }
            "drift" => {
                let e = self.env(r)?;
                if let Some(result) = self.semantic_drift(&e)? {
                    return Ok(result);
                }
                let (_, doc, _) = self.settings(&e)?;
                let p = self.path("baselines", string(&e, "id")?);
                if !p.exists() {
                    return Ok(json!({"changes":[],"status":"no_baseline"}));
                }
                let base = load(&p)?;
                let mut changes = vec![];
                for (key, label) in policy::fields() {
                    if base.get(key).is_some() && base[key] != valstr(&doc["env"][key]) {
                        let masked = config_control::masked_setting(key, &doc["env"][key]);
                        changes.push(json!({"key":key,"label":label,"value":if masked{Value::Null}else{valstr(&doc["env"][key])},"masked":masked,"source":"user_settings","effect_timing":"next_launch","status":"changed"}))
                    }
                }
                Ok(
                    json!({"status":if changes.is_empty(){"unchanged"}else{"changed"},"changes":changes}),
                )
            }
            "accept_drift" => {
                let e = self.env(r)?;
                if self.snapshot_baseline_id(&e)?.is_some() {
                    return Err(err("semantic_baseline_selection_required", "此环境已使用逐项语义基线；请保存新快照并通过 snapshot_accept 选择准确差异，旧字段 baseline 不会覆盖它"));
                }
                if let Some(keys) = r.get("selected_keys") {
                    let list = keys
                        .as_array()
                        .filter(|k| !k.is_empty())
                        .ok_or_else(|| err("invalid_selection", "请选择至少一个字段"))?;
                    let (_, doc, _) = self.settings(&e)?;
                    let path = self.path("baselines", string(&e, "id")?);
                    let mut base = if path.exists() {
                        load(&path)?
                    } else {
                        json!({})
                    };
                    let mut seen = std::collections::HashSet::new();
                    for key in list {
                        let key = key
                            .as_str()
                            .filter(|k| {
                                policy::fields().any(|(known, _)| known == *k) && seen.insert(*k)
                            })
                            .ok_or_else(|| err("invalid_selection", "字段无效或重复"))?;
                        if config_control::masked_setting(key, &doc["env"][key]) {
                            return Err(err(
                                "private_setting_not_trackable",
                                "遮蔽值不能作为普通 baseline 值保存",
                            ));
                        }
                        base[key] = valstr(&doc["env"][key]);
                    }
                    save(&path, &base)?;
                } else {
                    self.baseline(&e)?;
                }
                Ok(json!({"status":"accepted"}))
            }
            "launch_context" => {
                let e = self.env(r)?;
                if e["status"] == "retired" {
                    return Err(err("environment_retired", "请先恢复此环境登记再启动"));
                }
                let root = PathBuf::from(string(&e, "root")?);
                guard(&root)?;
                let exe = self
                    .executable()
                    .ok_or_else(|| err("executable_missing", "没有找到 Claude Code"))?;
                let authentication_context = keychain::execution_context(&self.home, &root)?;
                Ok(
                    json!({"root":root,"executable":exe,"authentication_context":authentication_context}),
                )
            }
            "launch" => self.launch(&self.env(r)?, r.get("proxy_url").and_then(Value::as_str)),
            "export_support" => {
                let all = self.inventory()?;
                Ok(
                    json!({"product":"Lintel","version":env!("CARGO_PKG_VERSION"),"platform":std::env::consts::OS,"architecture":std::env::consts::ARCH,"rule_version":RULE,"environment_count":all.len(),"capabilities":["user_settings","field_restore","encrypted_archive","new_root"],"omitted":["paths","names","accounts","settings values","conversation content","network destinations"],"uploaded":false}),
                )
            }
            _ => Err(err("unknown_command", "此版本不支持该操作")),
        }
    }
    fn baseline(&self, e: &Value) -> Result<()> {
        let (_, doc, _) = self.settings(e)?;
        let mut b = json!({});
        for (key, _) in policy::fields() {
            // The credential-carrying headers key is never persisted, so drift
            // simply does not track it (snapshot v2 handles it masked).
            if config_control::masked_setting(key, &doc["env"][key]) {
                continue;
            }
            b[key] = valstr(&doc["env"][key])
        }
        save(&self.path("baselines", string(e, "id")?), &b)
    }
    fn execute(&self, r: &Value) -> Result<Value> {
        let pid = safe_id(r, "plan_id")?;
        let p = load(&self.path("plans", &pid))?;
        if !p.is_object() || !p["hash"].is_string() {
            return Err(err("invalid_plan", "保存的计划损坏，请重新预览"));
        }
        if r["approval"] != p["hash"] {
            return Err(err("approval_mismatch", "授权与当前预览不一致"));
        }
        let mut unhashed = p.clone();
        unhashed.as_object_mut().unwrap().remove("hash");
        if p["hash"] != digest(&serde_json::to_vec(&unhashed)?) {
            return Err(err("plan_changed", "保存的计划已变化，需要重新预览"));
        }
        let jp = self.path("jobs", &pid);
        if jp.exists() {
            return self.dispatch(&json!({"command":"job","job_id":pid}));
        }
        if p.get("internal_parent_id").is_some() {
            return Err(err("internal_plan", "组合步骤只能通过原组合计划批准与执行"));
        }
        // Host-scoped network plans carry no Claude environment, root or
        // settings snapshot. Handle them on their own finite path before any
        // environment/settings assumption, and never weaken unknown kinds.
        if matches!(p["kind"].as_str(), Some("network_ipv6" | "network_restore")) {
            return self.execute_network_plan(&p, &pid, &jp);
        }
        // This executor owns only these mutation plans. Launch/resume have
        // separate frozen request/TTY entry points; unknown kinds must never
        // fall through to settings or acquire a durable job/runner ACK. Keep
        // existing original jobs query-only above this new-intent admission.
        match p["kind"].as_str() {
            Some(
                "residue_restore" | "client_workflow" | "policy" | "restore" | "config_edit"
                | "rebuild" | "preserve" | "archive" | "cleanup" | "import" | "service_quiesce"
                | "service_resume",
            ) => {}
            _ => {
                return Err(err(
                    "invalid_plan_kind",
                    "此计划不能通过通用 execute 执行；启动/续聊须使用各自的批准请求入口",
                ))
            }
        }
        let e = self.env(&json!({"environment_id":p["environment_id"]}))?;
        if e["root"] != p["root"] {
            return Err(err("stale_plan", "环境目标已经变化"));
        }
        let root = PathBuf::from(string(&e, "root")?);
        guard(&root)?;
        use std::os::unix::fs::MetadataExt;
        let m = fs::metadata(&root)?;
        if json!([m.dev(), m.ino()]) != p["root_identity"] {
            return Err(err("stale_plan", "配置目录的实际对象已变化"));
        }
        // Preconditions follow the plan's actual write scope. Plans that never
        // touch settings (rebuild/cleanup/import) freeze and compare the raw
        // settings bytes; an unparseable settings file must not block them.
        // Settings-writing plans still require a fully parsed document.
        let (path, mut doc, snap) = match p["kind"].as_str() {
            Some(
                "residue_restore" | "client_workflow" | "rebuild" | "preserve" | "archive"
                | "cleanup" | "import" | "service_quiesce" | "service_resume",
            ) => {
                let path = root.join("settings.json");
                let snap = auth_cleanup::settings_binding(&path, &p["extra"])?;
                (path, Value::Null, snap)
            }
            Some("policy" | "restore") => self.settings(&e)?,
            Some("config_edit") => self.config_plan_settings(&e, &p)?,
            _ => {
                return Err(err(
                    "invalid_plan_kind",
                    "此计划不属于配置写入或通用执行范围",
                ))
            }
        };
        if snap != p["snapshot"] {
            return Err(err("stale_plan", "预览后配置被修改，请重新预览"));
        }
        if p["kind"] == "policy" {
            if p["rule_version"] != RULE {
                return Err(err("rule_changed", "策略规则已更新，请重新预览"));
            }
            if p["extra"]["product"] != policy::product(self.executable().as_deref()) {
                return Err(err(
                    "stale_product",
                    "目标程序或产品版本在预览后改变，请重新预览",
                ));
            }
        }
        // New-environment plans freeze their planned root/identity at preview.
        // Reject an occupied or externally-changed target before any side effect,
        // and fail a pre-freeze legacy plan as stale_plan.
        if ["rebuild", "preserve"].contains(&p["kind"].as_str().unwrap_or("")) {
            work::check_frozen_target(&p)?;
        }
        // reset_client creates a fresh root too: recheck its frozen target before
        // any source read, archive publication or removal.
        if p["kind"] == "cleanup" && p["extra"]["recipe"] == "reset_client" {
            work::check_frozen_target(&p)?;
        }
        if p["kind"] == "rebuild" {
            work::check_passphrase(r)?;
            let manifest = work::frozen_manifest(&root, &p["extra"])?;
            if json!(manifest) != p["extra"]["manifest"] {
                return Err(err("stale_plan", "预览后工作内容发生变化，请重新预览"));
            }
        } else if p["kind"] == "archive" || p["kind"] == "preserve" {
            work::check_passphrase(r)?;
            let manifest = work::frozen_manifest(&root, &p["extra"])?;
            if json!(manifest) != p["extra"]["manifest"] {
                return Err(err(
                    "stale_plan",
                    "预览后所选工作内容发生变化（选中原件增加、消失或内容改变）；未选文件的变化不影响精确计划。请重新预览。",
                ));
            }
            if p["kind"] == "archive" {
                // Explicit output must remain free in the same approved directory.
                // The private state path is chosen fresh per plan.
                work::check_output_path(&p)?;
            }
        } else if p["kind"] == "cleanup" {
            match p["extra"]["recipe"].as_str() {
                Some(client_data::CLEAR_RESIDUE_RECIPE) => self.check_residue_clear(&p, r)?,
                Some(client_data::IDENTITY_RESET_RECIPE) => self.check_identity_reset(&p, r)?,
                _ => {
                    self.block_managed(&e)?;
                    self.check_cleanup(&e, &p, r)?;
                }
            }
        } else if p["kind"] == "import" {
            work::check_passphrase(r)?;
        } else if p["kind"] == "service_quiesce" || p["kind"] == "service_resume" {
            self.check_service_plan(&p)?;
        } else if p["kind"] == "residue_restore" {
            self.check_residue_restore(&p, r)?;
        } else if p["kind"] == "client_workflow" {
            self.check_client_workflow(&e, &p, r)?;
        } else if p["kind"] == "config_edit" {
            if p["extra"]["archive_passphrase_required"] == true {
                work::check_passphrase(r)?;
            }
            if p["extra"]["policy"].is_object() && p["rule_version"] != RULE {
                return Err(err("rule_changed", "策略规则已变化，请重新预览"));
            }
            if p["extra"]["policy"].is_object()
                && p["extra"]["policy"]["product"] != policy::product(self.executable().as_deref())
            {
                return Err(err("stale_product", "产品版本在预览后改变，请重新预览"));
            }
        } else {
            self.block_managed(&e)?;
        }
        let mut j = json!({"id":pid,"plan_id":pid,"environment_id":e["id"],"title":p["title"],"status":"accepted","created_at":now(),"restorable":false,"warnings":p["warnings"],"steps":[]});
        if p["extra"]["policy"].is_object() {
            j["policy"] = p["extra"]["policy"].clone();
        }
        // Persist the runner's factual selected execution context (mode/manager/
        // unit/continuation) before the durable ACK hook fires, so every later
        // query/reopen reports the same facts without re-deriving them.
        if let Some(context) = &self.execution_context {
            j["execution"] = context.clone();
        }
        save(&jp, &j)?;
        if let Some(hook) = self.accept_hook {
            hook(&j);
        }
        j["status"] = json!("executing");
        save(&jp, &j)?;
        let result = (|| -> Result<()> {
            if p["kind"] == "residue_restore" {
                return self.execute_residue_restore(&e, &p, r, &mut j, &jp);
            }
            if p["kind"] == "client_workflow" {
                return self.execute_client_workflow(&e, &p, r, &mut j, &jp);
            }
            if p["kind"] == "config_edit" {
                return self.execute_config_edit(&e, &p, r, &mut j, &jp);
            }
            if p["kind"] == "service_quiesce" || p["kind"] == "service_resume" {
                return self.execute_service(&p, &mut j, &jp);
            }
            if p["kind"] == "rebuild" {
                self.rebuild(&e, &p, r, &mut j, &jp)?;
                return Ok(());
            }
            if p["kind"] == "archive" {
                let dest = match p["extra"]["output_path"].as_str() {
                    Some(raw) => PathBuf::from(raw),
                    None => self.state.join("archives").join(format!("{pid}.age")),
                };
                crate::Engine::write_archive(self, &e, &p, r, &dest, &mut j, &jp)?;
                j["outcome"] = json!("archive_only");
                j["coverage"] = json!({
                    "categories": p["extra"]["categories"],
                    "file_count": p["extra"]["manifest"].as_array().map_or(0, Vec::len),
                });
                j["next_steps"] = json!([
                    "妥善保管归档口令；Lintel 不保存，遗失后无法解锁此包。",
                    "原环境、旧登录与运行进程未被注销或删除；如需清理请另选独立配方。"
                ]);
                j["status"] = json!("completed");
                return Ok(());
            }
            if p["kind"] == "preserve" {
                self.preserve(&e, &p, r, &mut j, &jp)?;
                j["status"] = json!("completed");
                return Ok(());
            }
            if p["kind"] == "cleanup" {
                return match p["extra"]["recipe"].as_str() {
                    Some(client_data::CLEAR_RESIDUE_RECIPE) => {
                        self.clear_residue(&e, &p, r, &mut j, &jp)
                    }
                    Some(client_data::IDENTITY_RESET_RECIPE) => {
                        self.identity_reset(&e, &p, r, &mut j, &jp)
                    }
                    _ => self.cleanup(&e, &p, r, &mut j, &jp),
                };
            }
            if p["kind"] == "import" {
                return self.import_work(&e, &p, r, &mut j, &jp);
            }
            if !matches!(p["kind"].as_str(), Some("policy" | "restore")) {
                return Err(err("invalid_plan_kind", "此计划不属于配置写入范围"));
            }
            if p["kind"] == "policy"
                && p["extra"]["policy"]["preset"] == "custom"
                && p["changes"].as_array().is_some_and(Vec::is_empty)
            {
                self.baseline(&e)?;
                j["steps"] = json!([{"id":"settings","label":"精确字段检查","status":"completed","message":"所选字段无需修改；原文件和权限保持不变，运行效果尚未验证。"}]);
                j["status"] = json!("completed");
                return Ok(());
            }
            if doc.get("env").is_none() {
                doc["env"] = json!({});
            }
            for c in p["changes"]
                .as_array()
                .ok_or_else(|| err("invalid_plan", "计划变更列表缺失"))?
            {
                let key = string(c, "key")?;
                if !policy::fields().any(|(k, _)| k == key) {
                    return Err(err("invalid_action", "计划包含不受支持的字段"));
                }
                if c["after"].is_null() {
                    doc["env"].as_object_mut().unwrap().remove(key);
                } else {
                    doc["env"][key] = c["after"].clone();
                }
            }
            if snapshot(&path)? != snap {
                return Err(err("stale_plan", "写入前发现配置变化"));
            }
            let mode = if path.exists() {
                // Never preserve a group/other-writable mode on rewrite; that
                // would keep the file open to unsupervised local writers.
                fs::metadata(&path)?.permissions().mode() & 0o777 & !0o022
            } else {
                0o600
            };
            atomic_recorded(&path, &serde_json::to_vec_pretty(&doc)?, mode, |staged| {
                if snapshot(&path)? != snap {
                    return Err(err("stale_plan", "发布前发现配置变化"));
                }
                j["settings_write"] = json!({"state":"prepared","plan_hash":p["hash"],"before":snap,"after":snapshot(staged)?});
                save(&jp, &j)?;
                #[cfg(test)]
                if let Some(hook) = self.settings_write_hook {
                    hook("prepared");
                }
                Ok(())
            })?;
            #[cfg(test)]
            if let Some(hook) = self.settings_write_hook {
                hook("published");
            }
            j["settings_write"]["state"] = json!("written");
            j["status"] = json!("verifying");
            j["restorable"] = json!(true);
            save(&jp, &j)?;
            if load(&path)? != doc {
                return Err(err("readback_failed", "写后读回不同，请核对其他写入者"));
            }
            self.baseline(&e)?;
            j["steps"] = json!([{"id":"settings","label":"精确字段写入与读回","status":"completed","message":"配置已写入；新启动及网络效果尚未验证。"}]);
            j["status"] = json!("completed");
            Ok(())
        })();
        if let Err(failure) = result {
            // Record the real receipt status the failure happened in (for a
            // settings write this is `verifying`), before overwriting it with the
            // reconciliation state. A caller must not have to infer the phase.
            let phase = j["status"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("executing")
                .to_string();
            j["status"] = json!("needs_reconciliation");
            // A structured machine-readable failure in addition to the human
            // warning, so a caller never has to parse Chinese free text to learn
            // the code/phase or what to do next. Recovery always points at the
            // original job query; completed steps and their artifacts are kept.
            let uncertain = phase == "verifying"
                // `prepared` is persisted before publishing settings. A rename
                // can succeed and its parent fsync fail before we can record
                // `written` or enter verification. Preserve that uncertainty
                // for the original-job recovery path.
                || matches!(
                    j["settings_write"]["state"].as_str(),
                    Some("prepared" | "written")
                )
                || j["steps"].as_array().is_some_and(|steps| {
                    steps.iter().any(|step| {
                        matches!(step["status"].as_str(), Some("running" | "executing"))
                    })
                });
            let step_id = j["steps"]
                .as_array()
                .and_then(|steps| {
                    steps.iter().rev().find(|step| {
                        matches!(step["status"].as_str(), Some("running" | "executing"))
                    })
                })
                .map(|step| step["id"].clone());
            j["error"] = json!({"code":failure.code,"message":failure.message,"phase":phase,"step_id":step_id,"uncertain_side_effects":uncertain,"recovery":"查询此任务的原始记录（同一 ID），查看已完成步骤与产物；不要重复提交，已完成步骤不会自动重做。"});
            if let Some(reason) = failure.reason {
                j["error"]["reason"] = json!(reason);
            }
            j["warnings"]
                .as_array_mut()
                .unwrap()
                .push(json!(failure.message));
        }
        j["task_result"] = task_result(&p, &j);
        save(&jp, &j)?;
        Ok(j)
    }
    /// The one macOS Terminal/PTY entry used by both the plain `launch` and the
    /// finite launch-request path. It writes a frozen script that sets cwd to the
    /// project directory and preserves the selected authentication namespace, then asks
    /// Terminal to open it. No prompt, no hidden pipe, no remote path.
    fn terminal_launch(
        &self,
        label: &str,
        config_root: &Path,
        project_cwd: &Path,
        executable: &str,
        proxy_url: Option<&str>,
    ) -> Result<Value> {
        self.terminal_launch_args(
            label,
            config_root,
            project_cwd,
            executable,
            proxy_url,
            &[],
            None,
        )
    }

    /// The same Terminal/PTY entry with a finite extra argv (for native resume:
    /// `--resume <abs-copy> --fork-session`). Extra argv is never user text; the
    /// caller passes fixed flags and an already-validated absolute path.
    fn terminal_launch_args(
        &self,
        _label: &str,
        config_root: &Path,
        project_cwd: &Path,
        executable: &str,
        proxy_url: Option<&str>,
        extra_args: &[String],
        frozen_auth_context: Option<&Value>,
    ) -> Result<Value> {
        let auth_context = keychain::execution_context(&self.home, config_root)?;
        if let Some(frozen) = frozen_auth_context {
            if frozen != &auth_context {
                return Err(err(
                    "stale_auth_context",
                    "客户端认证目录选择已变化；未启动，请核对原请求",
                ));
            }
        }
        // Direct-TTY mode is selected only by the trusted runner CLI interactive
        // branch. It requires a real TTY and execs the fixed client with the
        // frozen cwd/config/argv on every Unix platform.
        if self.interactive_direct {
            return direct_tty_launch(
                &auth_context,
                project_cwd,
                executable,
                proxy_url,
                extra_args,
            );
        }
        // App/legacy path: macOS opens a Terminal with a frozen script. On other
        // platforms (headless runner) the same direct-TTY requirement applies.
        #[cfg(target_os = "macos")]
        {
            let path = self.state.join(format!("{_label}.command"));
            let quote = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
            let proxy_args = proxy_url
                .map(|url| {
                    format!(
                        " HTTP_PROXY={} HTTPS_PROXY={} http_proxy={} https_proxy={}",
                        quote(url),
                        quote(url),
                        quote(url),
                        quote(url)
                    )
                })
                .unwrap_or_default();
            let extra = extra_args
                .iter()
                .map(|arg| format!(" {}", quote(arg)))
                .collect::<String>();
            let content = format!(
                "#!/bin/sh\ncd {} || exit 1\nexec env {}{} {}{}\n",
                quote(&project_cwd.to_string_lossy()),
                keychain::execution_shell_args(&auth_context)?,
                proxy_args,
                quote(executable),
                extra
            );
            atomic(&path, content.as_bytes(), 0o700)?;
            // Test-only fixed-opener fixture: never spawns a real Terminal.
            #[cfg(test)]
            if let Some(opener) = &self.launch_opener {
                return opener(&path, &content);
            }
            let status = Command::new("/usr/bin/open")
                .arg("-a")
                .arg("Terminal")
                .arg(&path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()?;
            if !status.success() {
                return Err(err("launch_failed", "Terminal 未接受启动请求"));
            }
            Ok(
                json!({"status":"launch_requested","message":"已请求在 Terminal 打开指定项目目录与配置目录；未声称当前进程或凭据完全隔离。"}),
            )
        }
        #[cfg(not(target_os = "macos"))]
        {
            direct_tty_launch(
                &auth_context,
                project_cwd,
                executable,
                proxy_url,
                extra_args,
            )
        }
    }
    fn launch(&self, e: &Value, proxy_url: Option<&str>) -> Result<Value> {
        if e["status"] == "retired" {
            return Err(err("environment_retired", "请先恢复此环境登记再启动"));
        }
        let route = if let Some(url) = proxy_url {
            let raw = url
                .strip_prefix("http://")
                .ok_or_else(|| err("invalid_proxy", "只接受 loopback HTTP 通道"))?;
            let addr: std::net::SocketAddr = raw
                .parse()
                .map_err(|_| err("invalid_proxy", "通道地址无效"))?;
            if !addr.ip().is_loopback() || addr.port() == 0 {
                return Err(err("invalid_proxy", "只接受已监听的 loopback 通道"));
            }
            Some(format!("http://{addr}"))
        } else {
            None
        };
        let exe = self.executable().ok_or_else(|| {
            err(
                "executable_missing",
                "没有找到 Claude Code，请安装后重新检查",
            )
        })?;
        let root = PathBuf::from(string(e, "root")?);
        guard(&root)?;
        let label = format!("launch-{}", string(e, "id")?);
        let proxy = route.as_deref();
        self.terminal_launch(&label, &root, &root, &exe, proxy)
    }
}

/// A structured, message-independent task result. It states what the selected
/// steps actually did, which scopes were not requested/checked/verified, and
/// which next action entry applies. Legacy `status`/`steps`/`coverage` stay.
fn task_result(plan: &Value, receipt: &Value) -> Value {
    let outcome = match receipt["status"].as_str().unwrap_or("") {
        "completed" => "completed",
        "partially_completed" => "partial",
        "needs_reconciliation" => "uncertain",
        "failed" => "failed",
        "" => "unknown",
        _ => "in_progress",
    };
    let selected_steps: Vec<Value> = receipt["steps"]
        .as_array()
        .map(|steps| {
            steps
                .iter()
                .map(|step| {
                    json!({
                        "id": step["id"],
                        "done": matches!(step["status"].as_str(), Some("completed" | "preserved")),
                        "note": step["message"],
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let mut coverage = vec![];
    let kind = plan["kind"].as_str().unwrap_or("");
    let logout = plan["extra"]["official_logout"] == true;
    // Did every selected step actually complete? Message text is never
    // consulted; only per-step status counts, and an empty step list is not a
    // success (a receipt accepted but not yet executed has no completed step).
    let steps_array = receipt["steps"].as_array();
    let has_steps = steps_array.is_some_and(|steps| !steps.is_empty());
    let selected_done = has_steps
        && steps_array.unwrap().iter().all(|step| {
            matches!(
                step["status"].as_str(),
                Some("completed" | "preserved" | "skipped")
            )
        });
    // A specific step status, so coverage never claims a target was produced
    // just because a plan froze it.
    let step_done = |id: &str| {
        steps_array
            .and_then(|steps| steps.iter().find(|step| step["id"] == id))
            .and_then(|step| step["status"].as_str())
            .is_some_and(|status| matches!(status, "completed" | "preserved"))
    };
    if kind == "cleanup" && plan["extra"]["authentication"].is_null() {
        let logout_state = if !logout {
            "not_requested"
        } else if step_done("logout") {
            "done"
        } else {
            "unverified"
        };
        coverage.push(json!({
            "scope": "official_logout",
            "state": logout_state,
            "detail": match logout_state {
                "done" => "官方注销步骤已完成并读回；服务端撤销未独立验证",
                "not_requested" => "未请求官方注销",
                _ => "官方注销步骤未确认完成；未继续删除",
            },
        }));
        coverage.push(json!({
            "scope": "server_state",
            "state": "not_checked",
            "detail": "服务端 token 撤销与 Keychain 状态未独立核验",
        }));
        coverage.push(json!({
            "scope": "scope",
            "state": "not_checked",
            "detail": "仅覆盖预览列出的 Claude Code 状态；浏览器、Desktop/IDE 与目录外 profile 不在本次范围",
        }));
    }
    if receipt["auth_verification"].is_object() {
        let v = &receipt["auth_verification"];
        let local_done = receipt["local_cleanup"] == "completed";
        let no_selection = v["local_sources"].as_array().is_some_and(Vec::is_empty);
        coverage.push(json!({"scope":"authentication_local_sources","state":if no_selection{"not_requested"}else if local_done{"done"}else{"unverified"},"detail":"按原选择重新读取；未选择或无法检查的来源继续单列"}));
        coverage.push(json!({"scope":"authentication_runtime","state":v["runtime"]["state"],"detail":"仅当前 Lintel 执行器与目标 root；不代表原 Terminal、IDE 或 SSH 会话"}));
        coverage.push(json!({"scope":"authentication_other_contexts","state":"unverified","detail":"运行中进程、未选择的 Keychain 来源、共享 profiles 与其他机器需独立核对"}));
        coverage.push(json!({"scope":"authentication_server_revocation","state":"unverified","detail":"本机来源移除不会证明服务端 token 已撤销"}));
    }
    if plan["extra"]["network"].is_object() {
        // Configuration change and the post-write probe are separate facts. A
        // completed write never implies a successful probe, and a failed probe
        // never retroactively un-does a verified configuration write.
        let configuration_done = step_done("network_write")
            && receipt["network_change"]["configuration_verified"] == true;
        let probe_done = step_done("network_reprobe");
        coverage.push(json!({
            "scope": "host_shared_network",
            "state": if configuration_done { "done" } else if receipt["status"] == "needs_reconciliation" { "unverified" } else { "not_checked" },
            "detail": "配置写入与读回的状态；宿主共享，不随 Claude 环境或 App 退出而撤销",
        }));
        coverage.push(json!({
            "scope": "post_change_probe",
            "state": if probe_done { "done" } else { "not_checked" },
            "detail": "读回后用相同目标与路径复测的独立结果；失败不等于配置回滚或出口安全",
        }));
    }
    if plan["extra"]["frozen_target"].is_object() {
        // The frozen mapping is a *plan* fact. Only report the target as done
        // when create/import completed. Independent import journals each exact
        // frozen file only after no-replace publication, parent sync and digest
        // readback; all manifest entries must have that completed fact. Neither
        // receipt status nor a currently readable destination proves completion.
        let imported_files_done = kind == "import" && {
            let completed_files: std::collections::BTreeSet<&str> = steps_array
                .into_iter()
                .flatten()
                .filter(|step| step["status"] == "completed")
                .filter_map(|step| step["id"].as_str())
                .collect();
            plan["extra"]["manifest"].as_array().is_some_and(|files| {
                !files.is_empty()
                    && files.iter().all(|file| {
                        file["path"]
                            .as_str()
                            .is_some_and(|path| completed_files.contains(path))
                    })
            })
        };
        let target_done = if kind == "import" {
            imported_files_done
        } else {
            step_done("create") || step_done("import")
        };
        let target_state = if target_done {
            "done"
        } else if receipt["status"] == "needs_reconciliation" {
            "unverified"
        } else {
            "not_checked"
        };
        coverage.push(json!({
            "scope": "planned_target",
            "state": target_state,
            "detail": format!("计划目标 {}；执行时按冻结映射复查，冻结本身不代表已创建或已迁入", plan["extra"]["frozen_target"]["new_root"]),
        }));
    }
    let primary = if kind == "cleanup"
        && plan["extra"]["authentication"]["sources"]
            .as_array()
            .is_some_and(Vec::is_empty)
        && plan["extra"]["recipe"] == "repair_login"
        && receipt["status"] != "needs_reconciliation"
    {
        "未选择可移除的认证来源；没有执行删除，请核对仍存在与未知的来源"
    } else if kind == "cleanup" && plan["extra"]["official_logout"] != true {
        // The selected local steps are the whole requested scope here; report
        // them as completed and state the unrequested/unchecked scopes separately.
        if selected_done && receipt["status"] != "needs_reconciliation" {
            "所选本地清理已完成"
        } else {
            "所选的本地清理尚未全部完成；请查看步骤"
        }
    } else if receipt["status"] == "completed" {
        "所选步骤已完成"
    } else if receipt["status"] == "partially_completed" {
        "部分阶段已完成，其余需独立处理"
    } else if receipt["status"] == "needs_reconciliation" {
        "结果不确定；请查询原任务，不要重新提交"
    } else {
        "请查看原任务记录"
    };
    let mut next_actions = vec![];
    if receipt["status"] == "needs_reconciliation" {
        next_actions.push(json!({"label": "查询原任务", "entry": format!("job {}", receipt["id"].as_str().unwrap_or(""))}));
    }
    if kind == "cleanup"
        && plan["extra"]["official_logout"] != true
        && plan["extra"]["authentication"].is_null()
    {
        next_actions.push(json!({"label": "需要时另选官方注销配方", "entry": "plan_cleanup(recipe=repair_login|reset_client, official_logout=true)"}));
    }
    if let Some(steps) = receipt["next_steps"].as_array() {
        for step in steps {
            next_actions.push(json!({"label": step, "entry": "see_original_job"}));
        }
    }
    json!({
        "outcome": outcome,
        "title": receipt["title"],
        "primary": primary,
        "selected_steps": selected_steps,
        "coverage": coverage,
        "next_actions": next_actions,
    })
}

fn public_plan(mut p: Value) -> Result<Value> {
    if p["extra"]["authentication"]["schema"] == "lintel.auth-cleanup/1" {
        let a = &p["extra"]["authentication"];
        p["authentication"] = json!({"schema":"lintel.auth-cleanup/1","selected_sources":a["sources"],"local_source_count":a["sources"].as_array().map_or(0,Vec::len),"context":a["context"],"runtime_verification_requested":a["runtime_verification_requested"],"boundaries":["selected_local_sources_only","existing_process_environment_unchanged","unselected_keychain_and_external_profiles_unverified","server_revocation_unverified","no_credential_backup","official_logout_scope_unsafe"]});
    }
    if p["extra"]["lightweight_changes"].is_object() {
        p["lightweight_changes"] = p["extra"]["lightweight_changes"].clone();
    }
    if p["kind"] == "residue_restore" {
        p["residue_restore"] = json!({"files":p["extra"]["manifest"]});
    }
    if p["kind"] == "client_workflow" {
        p["workflow"] = json!(p["extra"]["workflow"]
            .as_array()
            .unwrap()
            .iter()
            .cloned()
            .map(public_plan)
            .collect::<Result<Vec<_>>>()?);
        p["file_count"] = p["extra"]["file_count"].clone();
    }
    if p["extra"]["recipe"] == client_data::CLEAR_RESIDUE_RECIPE {
        p["residue_selection"] = json!({"files":p["extra"]["files"].as_array().map(|files|files.iter().map(|f|json!({"path":f["path"],"bytes":f["bytes"]})).collect::<Vec<_>>()),"archive_before_clear":p["extra"]["archive_before_clear"]});
    }
    if p["extra"]["recipe"] == client_data::IDENTITY_RESET_RECIPE {
        p["identity_reset"] = json!({"path":p["extra"]["identity"]["path"],"remove_keys":["userID"],"retained_keys":p["extra"]["identity"]["retained_keys"],"backup_paths":p["extra"]["backups"].as_array().map(|files|files.iter().map(|f|f["path"].clone()).collect::<Vec<_>>()),"logout":false});
    }
    if p["kind"] == "config_edit" {
        p["configuration"] = json!({"path":p["extra"]["config_path"],"scope":p["extra"]["config_scope"],"field_count":p["extra"]["config_patches"].as_array().map_or(0,Vec::len),"private_values_masked":true});
    }
    if p["kind"] == "import" {
        // `import_manifest` keeps its historical relative `destination` (the
        // path inside the frozen root) for existing callers. The absolute final
        // location is published separately under `planned_target.files`.
        let root = PathBuf::from(string(&p, "root")?);
        let root_str = root.to_string_lossy().into_owned();
        let entries = p["extra"]["manifest"]
            .as_array()
            .ok_or_else(|| err("invalid_plan", "缺少迁入清单"))?
            .clone();
        let files: Vec<Value> = entries
            .iter()
            .map(|entry| {
                let absolute = string(entry, "destination")?;
                let relative = absolute
                    .strip_prefix(&root_str)
                    .map(|tail| tail.trim_start_matches('/'))
                    .unwrap_or(absolute);
                Ok(json!({"source":entry["path"],"destination":relative,"category":entry["category"],"size":entry["bytes"],"sha256":entry["digest"]}))
            })
            .collect::<Result<_>>()?;
        p["import_manifest"] = json!({"package":{"format":p["extra"]["package_format"].as_str().unwrap_or("lintel.work/1"),"generator":p["extra"]["package_generator"],"sha256":p["extra"]["archive_digest"]},"files":files});
    }
    if p["extra"]["service"].is_object() {
        p["service"] =
            service::public_service(&p["extra"]["service"], p["kind"] == "service_resume");
    }
    // Host-shared network plans publish their frozen allowlist projection. The
    // private `extra` (raw state paths, internal handles) stays stripped below.
    if p["extra"]["network"].is_object() {
        let network = &p["extra"]["network"];
        p["network"] = json!({
            "scope": "host_shared",
            "service_id": network["service_id"],
            "service_name": network["service_name"],
            "interface": network["interface"],
            "service_enabled": network["service_enabled"],
            "before": network["before"],
            "after": network["after"],
            "probe": network["probe"],
            "before_probe": network["before_probe"],
        });
    }
    if p["extra"]["policy"].is_object() {
        p["policy"] = p["extra"]["policy"].clone();
    }
    for key in ["snapshot", "root_identity", "root"] {
        p.as_object_mut().unwrap().remove(key);
    }
    if p["extra"]["archive_passphrase_required"] == true {
        p["archive_passphrase_required"] = json!(true);
        p["file_count"] = json!(if p["kind"] == "client_workflow" {
            p["extra"]["file_count"].as_u64().unwrap_or(0) as usize
        } else if p["kind"] == "config_edit" {
            1
        } else if p["extra"]["recipe"] == client_data::CLEAR_RESIDUE_RECIPE {
            p["extra"]["files"].as_array().map_or(0, Vec::len)
        } else if p["extra"]["recipe"] == client_data::IDENTITY_RESET_RECIPE {
            1 + p["extra"]["backups"].as_array().map_or(0, Vec::len)
        } else {
            p["extra"]["manifest"].as_array().map_or(0, Vec::len)
        });
    }
    // Publish the finite work-selection description (mode + exact paths) so the
    // App and CLI show exactly what was chosen; the private extra stays hidden.
    if p["extra"]["work_selection"].is_object() {
        p["work_selection"] = work::work_selection(&work::selection(&p["extra"])?);
    }
    // Frozen new-target/import mapping, published for the same allowlist the App
    // and CLI render. The private raw snapshot and root identity stay stripped.
    let frozen_target = p["extra"]["frozen_target"].clone();
    if frozen_target.is_object() {
        let frozen = &frozen_target;
        let files: Vec<Value> = frozen["import_manifest"]
            .as_array()
            .map(|entries| {
                entries
                    .iter()
                    .map(|entry| {
                        json!({
                            "source": entry["path"],
                            "category": entry["category"],
                            "size": entry["bytes"],
                            "sha256": entry["digest"],
                            "destination": entry["destination"],
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut counts = serde_json::Map::new();
        for category in ["instructions", "memory", "sessions"] {
            let count = files.iter().filter(|f| f["category"] == category).count();
            counts.insert(category.into(), json!(count));
        }
        p["plan_revision"] = frozen["plan_revision"].clone();
        p["planned_target"] = json!({
            "new_environment_id": frozen["new_environment_id"],
            "new_root": frozen["new_root"],
            "create": frozen["new_environment_id"].is_string(),
            "files": files,
            "counts": Value::Object(counts),
            "purposes": p["extra"]["work_purpose"],
            "activation": p["extra"]["activate"],
        });
    }
    if p["extra"]["outcome"].is_string() {
        p["outcome"] = p["extra"]["outcome"].clone();
    }
    // Finite launch/resume plans publish their frozen request at the top level so
    // the App and CLI resolve one immutable ID; the private `extra` stays hidden.
    if p["extra"]["launch_request"].is_object() {
        p["launch_request"] = p["extra"]["launch_request"].clone();
    }
    if p["extra"]["resume"].is_object() {
        p["resume"] = p["extra"]["resume"].clone();
    }
    if p["extra"]["output_path"].is_string() {
        p["output_path"] = p["extra"]["output_path"].clone();
    }
    p.as_object_mut().unwrap().remove("extra");
    Ok(p)
}

/// Canonical runner/core configuration paths, including the platform default.
/// Workers preserve the caller environment and working directory.
fn runtime_paths() -> Result<(PathBuf, PathBuf)> {
    let home = std::env::var_os("LINTEL_TEST_HOME")
        .or_else(|| std::env::var_os("HOME"))
        .ok_or_else(|| err("home_missing", "找不到用户目录"))?;
    let home = PathBuf::from(home);
    let state = std::env::var_os("LINTEL_STATE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if cfg!(target_os = "macos") {
                home.join("Library/Application Support/Lintel")
            } else {
                home.join(".local/share/lintel")
            }
        });
    Ok((home, state))
}

pub fn handle_request(request: Value) -> Value {
    handle_request_inner(request, None, None)
}

#[cfg(test)]
mod telemetry_catalog_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn telemetry_catalog_is_static_state_free_and_rejects_unknown_fields() {
        let response = handle_request(json!({"command":"telemetry_catalog"}));
        assert_eq!(response["ok"], true);
        assert_eq!(
            response["data"]["schema"],
            "lintel.telemetry-destinations/1"
        );
        assert_eq!(
            response["data"]["destinations"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|entry| entry["blockable"] == true)
                .count(),
            2
        );
        for request in [
            json!({"command":"telemetry_catalog","host":"api.anthropic.com"}),
            json!({"command":"telemetry_catalog","path":"/etc/hosts"}),
            json!({"command":"telemetry_catalog","ids":["datadog_logs_intake"]}),
        ] {
            let response = handle_request(request);
            assert_eq!(response["ok"], false, "{response}");
            assert_eq!(response["error"]["code"], "invalid_request");
        }
    }
}
/// Runner-only entry point that carries the runner's factual selected execution
/// context into the accepted receipt. `context` is trusted internal data chosen
/// by the runner (never request JSON), so a caller cannot forge a survival claim;
/// `hook` runs only after the context is durably written with the receipt.
pub fn handle_request_with_execution(
    request: Value,
    context: Option<Value>,
    hook: Option<fn(&Value)>,
) -> Value {
    handle_request_inner(request, context, hook)
}
fn handle_request_inner(request: Value, context: Option<Value>, hook: Option<fn(&Value)>) -> Value {
    // Static, state-free commands are answered before any Engine::new(), so a
    // `context`/`tasks` request never creates the state directory.
    if let Some(command) = request["command"].as_str() {
        match command {
            "context" => return json!({"ok":true,"data":context::context_value()}),
            "tasks" => return json!({"ok":true,"data":lintel_operations::tasks()}),
            // The static telemetry-destination catalog is served by the shared
            // egress crate (one embedded contract file). It must be answerable
            // without creating a state directory or touching any target.
            "telemetry_catalog" => {
                if lintel_operations::validate(&request).is_err() {
                    return json!({"ok":false,"error":{"code":"invalid_request","message":"telemetry_catalog 不接受其他字段"}});
                }
                return lintel_egress::telemetry::catalog_envelope();
            }
            _ => {}
        }
    }
    let result = (|| {
        let (home, state) = runtime_paths()?;
        Engine::new(home, state)
    })();
    match result {
        Ok(mut engine) => {
            engine.accept_hook = hook;
            engine.execution_context = context;
            engine.request(request)
        }
        Err(e) => json!({"ok":false,"error":{"code":e.code,"message":e.message}}),
    }
}
pub fn decode_request(bytes: &[u8]) -> Result<Value> {
    parse(bytes)
}

/// Trusted entry used ONLY by the dedicated runner CLI interactive branch
/// (`lintel launch request|resume <ID> <HASH>`). It enables the internal
/// direct-TTY mode so the frozen client is exec'd in the caller's real terminal.
/// It is deliberately a separate function — never reachable from request JSON or
/// an environment variable — so a pipe/JSON caller cannot select direct exec.
pub fn handle_interactive_launch(request: Value) -> Value {
    let result = (|| {
        let (home, state) = runtime_paths()?;
        Engine::new(home, state)
    })();
    match result {
        Ok(mut engine) => {
            engine.interactive_direct = true;
            engine.request(request)
        }
        Err(e) => json!({"ok":false,"error":{"code":e.code,"message":e.message}}),
    }
}

/// Apply the finite authentication-directory descriptor returned by the Core's
/// `launch_context` to a trusted client's Command. The plain CLI/TUI launcher
/// uses this same implementation as planned launches and explicit auth status.
pub fn configure_client_authentication(command: &mut Command, context: &Value) -> Result<()> {
    keychain::configure_execution(command, context)
}

/// Readonly execution-context descriptor. Constructs no `Engine`, so the CLI
/// can describe state/executable facts before any state directory exists.
pub fn execution_context() -> Value {
    context::context_value()
}

pub fn parse_request(bytes: &[u8]) -> Value {
    match parse(bytes) {
        Ok(v) => handle_request(v),
        Err(e) => json!({"ok":false,"error":{"code":e.code,"message":e.message}}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    fn setup() -> (TempDir, Engine, Value, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        let home = base.join("home");
        fs::create_dir(&home).unwrap();
        let root = home.join("cc");
        fs::create_dir(&root).unwrap();
        let engine = Engine::new(home, base.join("state")).unwrap();
        let e = engine.register("fixture", &root, false).unwrap();
        (temp, engine, e, root)
    }
    fn plan(engine: &Engine, e: &Value) -> Value {
        engine.request(json!({"command":"plan_policy","environment_id":e["id"],"preset":"reduce","keep_remote_control":false}))["data"].clone()
    }
    #[test]
    fn finite_io_reason_survives_acceptance_and_reopen() {
        for (errno, reason) in [
            (libc::ENOSPC, "storage_full"),
            (libc::EACCES, "permission_denied"),
            (libc::EROFS, "read_only_filesystem"),
        ] {
            for accepted in [false, true] {
                let (_temp, engine, e, root) = setup();
                let p = plan(&engine, &e);
                let journal = engine.path("jobs", p["id"].as_str().unwrap());
                storage::io_fault::arm(
                    if accepted {
                        root.join("settings.json")
                    } else {
                        journal.clone()
                    },
                    errno,
                );
                let response = engine
                    .request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}));
                let error = if accepted {
                    &response["data"]["error"]
                } else {
                    &response["error"]
                };
                assert_eq!(error["code"], "io_error", "{response}");
                assert_eq!(error["reason"], reason, "{response}");
                assert!(!error.to_string().contains(root.to_str().unwrap()));
                if accepted {
                    let persisted = load(&journal).unwrap();
                    assert_eq!(persisted["error"], *error);
                    let reopened = Engine::new(engine.home.clone(), engine.state.clone()).unwrap();
                    let query = reopened.request(json!({"command":"job","job_id":p["id"]}));
                    assert_eq!(query["data"]["error"], *error, "{query}");
                    let replay = reopened.request(
                        json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}),
                    );
                    assert_eq!(replay["data"]["error"], *error);
                    let mut legacy = persisted;
                    legacy["error"].as_object_mut().unwrap().remove("reason");
                    save(&journal, &legacy).unwrap();
                    assert_eq!(
                        reopened.request(json!({"command":"job","job_id":p["id"]}))["ok"],
                        true
                    );
                } else {
                    assert!(!journal.exists());
                }
            }
        }
    }
    #[test]
    fn corrupt_job_query_returns_error_without_rewriting_original() {
        let (_t, engine, _e, _root) = setup();
        let jid = id();
        let path = engine.path("jobs", &jid);
        let valid = json!({"id":jid,"title":"synthetic","created_at":now(),"status":"executing","warnings":[],"steps":[]});
        let mut missing_steps = valid.clone();
        missing_steps.as_object_mut().unwrap().remove("steps");
        let mut missing_warnings = valid.clone();
        missing_warnings.as_object_mut().unwrap().remove("warnings");
        let mut cases = vec![missing_steps, missing_warnings, json!(["not a job"])];
        for (key, value) in [
            ("warnings", json!({})),
            ("status", json!("invented")),
            ("id", json!(id())),
            ("title", json!({})),
            ("created_at", json!({})),
            ("environment_id", json!({})),
            (
                "steps",
                json!([{"id":"synthetic","status":"completed","label":{}}]),
            ),
            (
                "steps",
                json!([{"id":"synthetic","status":"completed","message":{}}]),
            ),
        ] {
            let mut record = valid.clone();
            record[key] = value;
            cases.push(record);
        }
        for record in cases {
            save(&path, &record).unwrap();
            let original = fs::read(&path).unwrap();
            let result = engine.request(json!({"command":"job","job_id":jid}));
            assert_eq!(result["error"]["code"], "invalid_job_record", "{result}");
            let listed = engine.request(json!({"command":"jobs"}));
            assert_eq!(listed["data"]["jobs"], json!([]));
            assert_eq!(
                listed["data"]["record_errors"][0]["code"],
                "invalid_job_record"
            );
            assert_eq!(fs::read(&path).unwrap(), original);
        }
        save(&path, &valid).unwrap();
        assert_eq!(
            engine.request(json!({"command":"job","job_id":jid}))["ok"],
            true
        );
    }
    #[test]
    fn corrupt_job_list_retains_healthy_receipts_and_reports_each_bad_id() {
        let (_t, engine, e, _root) = setup();
        let p = plan(&engine, &e);
        let receipt =
            engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}));
        assert_eq!(receipt["ok"], true, "{receipt}");
        let broken = id();
        let invalid = id();
        fs::write(engine.path("jobs", &broken), b"{").unwrap();
        save(
            &engine.path("jobs", &invalid),
            &json!({"id":invalid,"status":"executing","warnings":null}),
        )
        .unwrap();
        let response = engine.request(json!({"command":"jobs"}));
        assert_eq!(response["ok"], true, "{response}");
        assert_eq!(response["data"]["jobs"].as_array().unwrap().len(), 1);
        assert_eq!(response["data"]["jobs"][0]["id"], p["id"]);
        assert_eq!(response["data"]["records_complete"], false);
        let errors = response["data"]["record_errors"].as_array().unwrap();
        assert_eq!(errors.len(), 2);
        assert!(errors
            .iter()
            .any(|v| v["job_id"] == broken && v["code"] == "invalid_json"));
        assert!(errors
            .iter()
            .any(|v| v["job_id"] == invalid && v["code"] == "invalid_job_record"));
        assert_eq!(fs::read(engine.path("jobs", &broken)).unwrap(), b"{");
    }
    #[test]
    fn duplicate_json_kept() {
        let (_t, engine, e, root) = setup();
        let raw = r#"{"env":{"DISABLE_TELEMETRY":"0","DISABLE_TELEMETRY":"1"}}"#;
        fs::write(root.join("settings.json"), raw).unwrap();
        let r = engine
            .request(json!({"command":"plan_policy","environment_id":e["id"],"preset":"reduce"}));
        assert_eq!(r["error"]["code"], "invalid_json");
        assert_eq!(fs::read_to_string(root.join("settings.json")).unwrap(), raw);
    }
    #[test]
    fn approval_stale_and_field_restore() {
        let (_t, engine, e, root) = setup();
        fs::write(
            root.join("settings.json"),
            r#"{"env":{"UNRELATED":"keep"},"permissions":{"allow":["Read"]}}"#,
        )
        .unwrap();
        let p = plan(&engine, &e);
        let bad = engine.request(json!({"command":"execute","plan_id":p["id"],"approval":"no"}));
        assert_eq!(bad["error"]["code"], "approval_mismatch");
        let j = engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}));
        assert_eq!(j["data"]["status"], "completed", "{j}");
        let mut d = load(&root.join("settings.json")).unwrap();
        d["new_field"] = json!("later");
        save(&root.join("settings.json"), &d).unwrap();
        let restore = engine.request(json!({"command":"plan_restore","job_id":p["id"]}));
        assert_eq!(restore["ok"], true, "{restore}");
        let rp = &restore["data"];
        let result =
            engine.request(json!({"command":"execute","plan_id":rp["id"],"approval":rp["hash"]}));
        assert_eq!(result["data"]["status"], "completed");
        let d = load(&root.join("settings.json")).unwrap();
        assert_eq!(d["new_field"], "later");
        assert!(d["env"].get("DISABLE_TELEMETRY").is_none());
        assert_eq!(d["env"]["UNRELATED"], "keep");
    }
    #[test]
    fn restore_does_not_overwrite_new_owner() {
        let (_t, engine, e, root) = setup();
        let p = plan(&engine, &e);
        engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}));
        let mut d = load(&root.join("settings.json")).unwrap();
        d["env"]["DISABLE_TELEMETRY"] = json!("external");
        save(&root.join("settings.json"), &d).unwrap();
        let r = engine.request(json!({"command":"plan_restore","job_id":p["id"]}));
        assert_eq!(r["error"]["code"], "restore_conflict");
        assert_eq!(load(&root.join("settings.json")).unwrap(), d);
    }
    #[test]
    fn staleness_prevents_execution() {
        let (_t, engine, e, root) = setup();
        let p = plan(&engine, &e);
        fs::write(root.join("settings.json"), "{\"changed\":true}").unwrap();
        let r = engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}));
        assert_eq!(r["error"]["code"], "stale_plan");
    }
    #[test]
    fn custom_apply_receipt_and_restore_preserve_unrelated_values() {
        let (_t, engine, e, root) = setup();
        let path = root.join("settings.json");
        let original = json!({"env":{
            "DISABLE_TELEMETRY":"false", "DISABLE_ERROR_REPORTING":"0",
            "DISABLE_FEEDBACK_COMMAND":"false", "CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY":"原字节值",
            "DO_NOT_TRACK":"off", "DISABLE_GROWTHBOOK":"yes", "UNRELATED":"keep"
        },"permissions":{"allow":["Read"]},"hooks":{"synthetic":"keep"}});
        save(&path, &original).unwrap();
        let choices = json!({"DISABLE_TELEMETRY":"disable","DISABLE_ERROR_REPORTING":"disable",
            "DISABLE_FEEDBACK_COMMAND":"disable","DO_NOT_TRACK":"remove","DISABLE_GROWTHBOOK":"remove"});
        let response = engine.request(json!({"command":"plan_policy","environment_id":e["id"],"preset":"custom","custom_settings":choices}));
        assert_eq!(response["ok"], true, "{response}");
        let p = &response["data"];
        assert_eq!(p["title"], "自定义保护");
        assert_eq!(
            load(&path).unwrap(),
            original,
            "preview must not mutate settings"
        );
        let j = engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}));
        assert_eq!(j["data"]["status"], "completed", "{j}");
        assert_eq!(j["data"]["policy"], p["policy"]);
        assert_eq!(j["data"]["policy"]["custom_settings"], choices);
        let mut expected = original.clone();
        expected["env"]["DISABLE_FEEDBACK_COMMAND"] = json!("1");
        expected["env"]
            .as_object_mut()
            .unwrap()
            .remove("DO_NOT_TRACK");
        expected["env"]
            .as_object_mut()
            .unwrap()
            .remove("DISABLE_GROWTHBOOK");
        assert_eq!(load(&path).unwrap(), expected);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        expected["env"]["UNRELATED_LATER"] = json!("preserve");
        save(&path, &expected).unwrap();
        let restored = engine.request(json!({"command":"plan_restore","job_id":p["id"]}));
        assert_eq!(restored["ok"], true, "{restored}");
        let rp = &restored["data"];
        let result =
            engine.request(json!({"command":"execute","plan_id":rp["id"],"approval":rp["hash"]}));
        assert_eq!(result["data"]["status"], "completed", "{result}");
        let mut final_doc = original;
        final_doc["env"]["UNRELATED_LATER"] = json!("preserve");
        assert_eq!(load(&path).unwrap(), final_doc);
    }
    #[test]
    fn custom_noop_keeps_original_bytes_mode_and_drift_baseline() {
        let (_t, engine, e, root) = setup();
        let path = root.join("settings.json");
        let raw = b"{ \"env\": { \"DISABLE_TELEMETRY\": \"false\", \"UNRELATED\": \"keep\" } }\n";
        fs::write(&path, raw).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        let response = engine.request(
            json!({"command":"plan_policy","environment_id":e["id"],"preset":"custom",
            "custom_settings":{"DISABLE_TELEMETRY":"disable","DO_NOT_TRACK":"remove"}}),
        );
        assert_eq!(response["ok"], true, "{response}");
        let p = &response["data"];
        assert!(p["changes"].as_array().unwrap().is_empty());
        let result =
            engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}));
        assert_eq!(result["data"]["status"], "completed", "{result}");
        assert_eq!(result["data"]["restorable"], false);
        assert_eq!(fs::read(&path).unwrap(), raw);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o640
        );
        assert_eq!(
            engine.request(json!({"command":"drift","environment_id":e["id"]}))["data"]["status"],
            "unchanged"
        );
        let mut doc = load(&path).unwrap();
        doc["env"]["DISABLE_TELEMETRY"] = json!("");
        save(&path, &doc).unwrap();
        assert_eq!(
            engine.request(json!({"command":"drift","environment_id":e["id"]}))["data"]["status"],
            "changed"
        );
        let absent = engine.create("absent settings", None).unwrap();
        let response = engine.request(
            json!({"command":"plan_policy","environment_id":absent["id"],"preset":"custom"}),
        );
        let p = &response["data"];
        let result =
            engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}));
        assert_eq!(result["data"]["status"], "completed", "{result}");
        assert!(!Path::new(absent["root"].as_str().unwrap())
            .join("settings.json")
            .exists());
    }
    #[test]
    fn policy_plan_from_old_rule_requires_new_preview() {
        let (_t, engine, e, root) = setup();
        let p = plan(&engine, &e);
        let path = engine.path("plans", string(&p, "id").unwrap());
        let mut saved = load(&path).unwrap();
        saved["rule_version"] = json!("claude-privacy-v2-2026-10-03");
        saved.as_object_mut().unwrap().remove("hash");
        saved["hash"] = json!(digest(&serde_json::to_vec(&saved).unwrap()));
        save(&path, &saved).unwrap();
        let response = engine
            .request(json!({"command":"execute","plan_id":saved["id"],"approval":saved["hash"]}));
        assert_eq!(response["error"]["code"], "rule_changed", "{response}");
        assert!(!root.join("settings.json").exists());
    }
    #[test]
    fn symlink_target_not_changed() {
        let (_t, engine, e, root) = setup();
        let outside = root.parent().unwrap().join("outside.json");
        fs::write(&outside, "{}").unwrap();
        std::os::unix::fs::symlink(&outside, root.join("settings.json")).unwrap();
        let r = engine.request(json!({"command":"inspect","environment_id":e["id"]}));
        assert_eq!(r["error"]["code"], "symlink_target");
        assert_eq!(fs::read_to_string(outside).unwrap(), "{}");
    }
    #[test]
    fn replay_never_reapplies_and_crash_is_unknown() {
        let (_t, engine, e, root) = setup();
        let p = plan(&engine, &e);
        let r = json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]});
        let first = engine.request(r.clone());
        fs::write(root.join("settings.json"), "{\"new_login\":\"synthetic\"}").unwrap();
        let second = engine.request(r.clone());
        assert_eq!(first, second);
        assert!(fs::read_to_string(root.join("settings.json"))
            .unwrap()
            .contains("new_login"));
        let jp = engine.path("jobs", string(&p, "id").unwrap());
        let mut job = load(&jp).unwrap();
        job["status"] = json!("executing");
        save(&jp, &job).unwrap();
        let third = engine.request(r);
        assert_eq!(third["data"]["status"], "needs_reconciliation");
        assert!(fs::read_to_string(root.join("settings.json"))
            .unwrap()
            .contains("new_login"));
    }
    #[test]
    fn live_journal_query_is_not_misclassified_as_interrupted() {
        let (_t, engine, e, _root) = setup();
        let p = plan(&engine, &e);
        let jid = string(&p, "id").unwrap();
        let jp = engine.path("jobs", jid);
        save(&jp, &json!({"id":jid,"title":"synthetic","created_at":now(),"status":"executing","warnings":[],"steps":[]})).unwrap();
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .open(engine.state.join("operation.lock"))
            .unwrap();
        lock.lock_exclusive().unwrap();
        let live = engine.request(json!({"command":"job","job_id":jid}));
        assert_eq!(live["data"]["status"], "executing");
        assert_eq!(
            engine.request(json!({"command":"inspect","environment_id":e["id"]}))["error"]["code"],
            "target_busy"
        );
        drop(lock);
        let orphan = engine.request(json!({"command":"job","job_id":jid}));
        assert_eq!(orphan["data"]["status"], "needs_reconciliation");
    }
    #[test]
    fn executable_discovery_uses_current_user_native_install_without_running_it() {
        let t = TempDir::new().unwrap();
        let home = t.path().join("home");
        let native = home.join(".local/bin/claude");
        fs::create_dir_all(native.parent().unwrap()).unwrap();
        fs::write(&native, "not executed").unwrap();
        fs::set_permissions(&native, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(find_executable(&home, None).is_none());
        fs::set_permissions(&native, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            find_executable(&home, None),
            Some(
                native
                    .canonicalize()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            )
        );
        let bin = t.path().join("bin");
        fs::create_dir(&bin).unwrap();
        fs::write(bin.join("claude"), "PATH first").unwrap();
        fs::set_permissions(bin.join("claude"), fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            find_executable(&home, Some(bin.as_os_str())),
            Some(
                bin.join("claude")
                    .canonicalize()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            )
        );
        assert!(find_executable(&t.path().join("other-user"), None).is_none());
    }
    #[test]
    fn launch_rejects_non_loopback_proxy_before_starting_any_process() {
        let (_t, engine, e, _root) = setup();
        for url in [
            "http://example.com:8080",
            "http://192.0.2.1:443",
            "http://127.0.0.1:0",
            "socks5://127.0.0.1:9000",
        ] {
            let result = engine
                .request(json!({"command":"launch","environment_id":e["id"],"proxy_url":url}));
            assert_eq!(result["error"]["code"], "invalid_proxy");
        }
    }
    #[test]
    fn managed_policy_blocks_override() {
        let (_t, engine, e, root) = setup();
        fs::write(root.join("managed-settings.json"), "{}").unwrap();
        let r = engine
            .request(json!({"command":"plan_policy","environment_id":e["id"],"preset":"reduce"}));
        assert_eq!(r["error"]["code"], "managed_settings");
    }
    #[test]
    fn drift_acceptance_and_export_redaction() {
        let (_t, engine, e, root) = setup();
        let p = plan(&engine, &e);
        engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"]}));
        fs::write(root.join("settings.json"), "{}").unwrap();
        let r = engine.request(json!({"command":"drift","environment_id":e["id"]}));
        assert_eq!(r["data"]["status"], "changed");
        engine.request(json!({"command":"accept_drift","environment_id":e["id"]}));
        let r = engine.request(json!({"command":"drift","environment_id":e["id"]}));
        assert_eq!(r["data"]["status"], "unchanged");
        let s = engine
            .request(json!({"command":"export_support"}))
            .to_string();
        assert!(!s.contains(root.to_str().unwrap()));
    }
    #[test]
    fn encrypted_archive_and_inert_migration() {
        let (_t, engine, e, root) = setup();
        fs::write(root.join("CLAUDE.md"), "synthetic instruction").unwrap();
        fs::create_dir_all(root.join("projects/example/memory")).unwrap();
        fs::write(
            root.join("projects/example/memory/MEMORY.md"),
            "synthetic memory",
        )
        .unwrap();
        fs::write(
            root.join("projects/example/session.jsonl"),
            "{\"text\":\"synthetic session\"}\n",
        )
        .unwrap();
        fs::write(
            root.join(".credentials.json"),
            "SYNTHETIC_CREDENTIAL_DO_NOT_COPY",
        )
        .unwrap();
        fs::write(
            root.join("settings.json"),
            "{\"hooks\":{\"sentinel\":\"do-not-run\"}}",
        )
        .unwrap();
        let p=engine.request(json!({"command":"plan_reset","environment_id":e["id"],"recipe":"rebuild","categories":["instructions","memory","sessions"]}))["data"].clone();
        let j=engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"],"archive_passphrase":"synthetic passphrase for testing only"}));
        assert_eq!(j["data"]["status"], "partially_completed", "{j}");
        let new = PathBuf::from(j["data"]["new_root"].as_str().unwrap());
        assert!(new.join("CLAUDE.md").exists());
        assert!(!new.join("settings.json").exists());
        assert!(!new.join(".credentials.json").exists());
        assert!(new
            .join("lintel-imports/projects/example/session.jsonl")
            .exists());
        assert!(root.join(".credentials.json").exists());
        let encrypted = fs::read(j["data"]["archive_path"].as_str().unwrap()).unwrap();
        assert!(encrypted.starts_with(b"age-encryption.org/"));
        assert!(!String::from_utf8_lossy(&encrypted).contains("synthetic instruction"));
        let decryptor = age::Decryptor::new(encrypted.as_slice()).unwrap();
        let identity = age::scrypt::Identity::new(age::secrecy::SecretString::from(
            "synthetic passphrase for testing only".to_string(),
        ));
        let mut reader = decryptor
            .decrypt(std::iter::once(&identity as &dyn age::Identity))
            .unwrap();
        let mut plain = String::new();
        use std::io::Read;
        reader.read_to_string(&mut plain).unwrap();
        assert!(!plain.contains("SYNTHETIC_CREDENTIAL_DO_NOT_COPY"));
        assert!(!plain.contains("do-not-run"));
        let parsed: Value = serde_json::from_str(&plain).unwrap();
        assert_eq!(parsed["files"].as_array().unwrap().len(), 3);
    }
    fn rebuild_once(engine: &Engine, env_id: &Value) -> Value {
        let p = engine.request(json!({"command":"plan_reset","environment_id":env_id,"recipe":"rebuild","categories":["instructions","memory","sessions"]}))["data"].clone();
        let j = engine.request(json!({"command":"execute","plan_id":p["id"],"approval":p["hash"],"archive_passphrase":"synthetic passphrase for testing only"}));
        assert_eq!(j["data"]["status"], "partially_completed", "{j}");
        j["data"].clone()
    }
    fn unseal_work(path: &str) -> Value {
        let encrypted = fs::read(path).unwrap();
        let decryptor = age::Decryptor::new(encrypted.as_slice()).unwrap();
        let identity = age::scrypt::Identity::new(age::secrecy::SecretString::from(
            "synthetic passphrase for testing only".to_string(),
        ));
        let mut reader = decryptor
            .decrypt(std::iter::once(&identity as &dyn age::Identity))
            .unwrap();
        let mut plain = String::new();
        use std::io::Read;
        reader.read_to_string(&mut plain).unwrap();
        serde_json::from_str(&plain).unwrap()
    }
    #[test]
    fn second_rebuild_retains_previously_imported_work() {
        let (_t, engine, e, root) = setup();
        fs::write(root.join("CLAUDE.md"), "synthetic instruction").unwrap();
        fs::create_dir_all(root.join("projects/example/memory")).unwrap();
        fs::write(
            root.join("projects/example/memory/MEMORY.md"),
            "synthetic memory",
        )
        .unwrap();
        fs::write(
            root.join("projects/example/session.jsonl"),
            "{\"text\":\"synthetic session\"}\n",
        )
        .unwrap();
        let first = rebuild_once(&engine, &e["id"]);
        let second = rebuild_once(&engine, &first["new_environment_id"]);
        let new2 = PathBuf::from(second["new_root"].as_str().unwrap());
        assert!(new2.join("CLAUDE.md").exists());
        assert!(new2
            .join("lintel-imports/projects/example/session.jsonl")
            .exists());
        assert!(new2
            .join("lintel-imports/projects/example/memory/MEMORY.md")
            .exists());
        assert!(!new2.join("lintel-imports/lintel-imports").exists());
        let package = unseal_work(second["archive_path"].as_str().unwrap());
        let digests: std::collections::HashSet<String> = package["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["digest"].as_str().unwrap().to_string())
            .collect();
        for content in [
            "synthetic instruction",
            "synthetic memory",
            "{\"text\":\"synthetic session\"}\n",
        ] {
            assert!(
                digests.contains(&digest(content.as_bytes())),
                "second archive lost earlier work: {content}"
            );
        }
    }
    #[test]
    fn oversized_work_does_not_break_inspection() {
        let (_t, engine, e, root) = setup();
        fs::write(
            root.join("settings.json"),
            r#"{"env":{"DISABLE_ERROR_REPORTING":"1"}}"#,
        )
        .unwrap();
        fs::create_dir_all(root.join("projects/demo")).unwrap();
        // One sparse file just over the 256 MiB single-file limit: inspection
        // reads metadata only, while a destructive plan must still refuse it.
        let big = fs::File::create(root.join("projects/demo/session.jsonl")).unwrap();
        big.set_len(256 * 1024 * 1024 + 1).unwrap();
        drop(big);
        let r = engine.request(json!({"command":"inspect","environment_id":e["id"]}));
        assert_eq!(r["ok"], true, "{r}");
        let assets = r["data"]["assets"].as_array().unwrap();
        let sessions = assets.iter().find(|a| a["category"] == "sessions").unwrap();
        assert_eq!(sessions["count"], 1);
        assert_eq!(sessions["complete"], true);
        // The destructive plan still enforces its own admission limit in full.
        let p = engine.request(json!({"command":"plan_reset","environment_id":e["id"],"recipe":"rebuild","categories":["sessions"]}));
        assert_eq!(p["ok"], false);
        assert!(
            ["file_limit", "archive_limit"].contains(&p["error"]["code"].as_str().unwrap()),
            "{p}"
        );
    }
    #[test]
    fn malformed_settings_allows_work_preservation_plan_and_execution() {
        let (_t, engine, e, root) = setup();
        let damaged = r#"{"env":{"DISABLE_TELEMETRY":"1",}}"#;
        fs::write(root.join("settings.json"), damaged).unwrap();
        fs::write(root.join("CLAUDE.md"), "preservable instructions").unwrap();
        let policy = engine
            .request(json!({"command":"plan_policy","environment_id":e["id"],"preset":"reduce"}));
        assert_eq!(policy["error"]["code"], "invalid_json");
        let p = engine.request(json!({"command":"plan_reset","environment_id":e["id"],"recipe":"rebuild","categories":["instructions"]}));
        assert_eq!(p["ok"], true, "{p}");
        let j = engine.request(json!({"command":"execute","plan_id":p["data"]["id"],"approval":p["data"]["hash"],"archive_passphrase":"synthetic passphrase for testing only"}));
        assert_eq!(j["data"]["status"], "partially_completed", "{j}");
        assert_eq!(
            fs::read_to_string(root.join("settings.json")).unwrap(),
            damaged
        );
        let new = PathBuf::from(j["data"]["new_root"].as_str().unwrap());
        assert_eq!(
            fs::read_to_string(new.join("CLAUDE.md")).unwrap(),
            "preservable instructions"
        );
    }
}
