use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const DEFAULT_PG_PORT: u16 = 5433;
const DEFAULT_BACKEND_PORT: u16 = 8080;
const DB_USER: &str = "pos_user";
const DB_NAME: &str = "pos_cafe_resto";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DesktopConfig {
    #[serde(default = "default_mode")]
    pub mode: String, // "local" | "remote"
    #[serde(default)]
    pub remote_url: String,
    #[serde(default = "default_pg_port")]
    pub pg_port: u16,
    #[serde(default = "default_backend_port")]
    pub backend_port: u16,
    #[serde(default)]
    pub allow_lan: bool,
    #[serde(default)]
    pub db_password: String,
    #[serde(default)]
    pub webhook_secret: String,
}

fn default_mode() -> String {
    "local".to_string()
}

fn default_pg_port() -> u16 {
    DEFAULT_PG_PORT
}

fn default_backend_port() -> u16 {
    DEFAULT_BACKEND_PORT
}

impl Default for DesktopConfig {
    fn default() -> Self {
        Self {
            mode: default_mode(),
            remote_url: String::new(),
            pg_port: DEFAULT_PG_PORT,
            backend_port: DEFAULT_BACKEND_PORT,
            allow_lan: false,
            db_password: generate_hex_secret(16),
            webhook_secret: generate_hex_secret(32),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct LocalServerStatus {
    pub available: bool,
    pub mode: String,
    pub state: String, // "idle" | "initializing_db" | "starting_db" | "starting_backend" | "ready" | "remote" | "error"
    pub message: String,
    pub api_url: String,
    pub allow_lan: bool,
    pub backend_port: u16,
    pub pg_port: u16,
    pub data_dir: String,
}

#[derive(Clone, Debug)]
struct BundledPaths {
    backend_exe: PathBuf,
    pg_bin_dir: PathBuf,
}

struct RuntimeState {
    status: LocalServerStatus,
    backend_child: Option<Child>,
    pg_started_by_us: bool,
    pg_data_dir: PathBuf,
    pg_bin_dir: Option<PathBuf>,
    generation: u64,
}

#[derive(Clone)]
pub struct LocalServerManager {
    data_dir: PathBuf,
    bundled: Option<BundledPaths>,
    inner: Arc<Mutex<RuntimeState>>,
}

impl LocalServerManager {
    pub fn new(exe_dir: Option<PathBuf>, resource_dir: Option<PathBuf>) -> Self {
        let data_dir = resolve_data_dir();
        let bundled = discover_bundled_paths(exe_dir.as_deref(), resource_dir.as_deref());
        let cfg = load_or_create_config(&data_dir);
        let available = bundled.is_some();
        let initial_mode = if available {
            normalize_mode(&cfg.mode)
        } else {
            "remote".to_string()
        };
        let initial_state = if !available || initial_mode == "remote" {
            "remote"
        } else {
            "idle"
        };
        let initial_url = if initial_mode == "remote" {
            cfg.remote_url.clone()
        } else {
            format!("http://127.0.0.1:{}", cfg.backend_port)
        };
        let pg_bin_dir = bundled.as_ref().map(|b| b.pg_bin_dir.clone());
        let pg_data_dir = data_dir.join("pgdata");

        let status = LocalServerStatus {
            available,
            mode: initial_mode,
            state: initial_state.to_string(),
            message: if initial_state == "remote" {
                "Mode klien (server eksternal).".to_string()
            } else {
                "Menyiapkan server lokal...".to_string()
            },
            api_url: initial_url,
            allow_lan: cfg.allow_lan,
            backend_port: cfg.backend_port,
            pg_port: cfg.pg_port,
            data_dir: data_dir.to_string_lossy().to_string(),
        };

        Self {
            data_dir,
            bundled,
            inner: Arc::new(Mutex::new(RuntimeState {
                status,
                backend_child: None,
                pg_started_by_us: false,
                pg_data_dir,
                pg_bin_dir,
                generation: 0,
            })),
        }
    }

    pub fn status(&self) -> LocalServerStatus {
        self.inner.lock().unwrap().status.clone()
    }

    pub fn start_background(&self) {
        let gen = {
            let mut st = self.inner.lock().unwrap();
            st.generation = st.generation.wrapping_add(1);
            st.generation
        };
        let mgr = self.clone();
        std::thread::spawn(move || {
            mgr.start_sync(gen);
        });
    }

    fn is_current(&self, gen: u64) -> bool {
        self.inner.lock().unwrap().generation == gen
    }

    pub fn start_sync(&self, gen: u64) {
        let Some(bundled) = self.bundled.clone() else {
            if self.is_current(gen) {
                self.set_status("remote", "remote", "", "Server lokal tidak dibundel pada versi ini.");
            }
            return;
        };

        let cfg = load_or_create_config(&self.data_dir);
        let mode = normalize_mode(&cfg.mode);
        if mode == "remote" {
            if self.is_current(gen) {
                self.set_status(
                    "remote",
                    "remote",
                    &cfg.remote_url,
                    "Mode klien (terhubung ke server eksternal).",
                );
            }
            return;
        }

        {
            let mut st = self.inner.lock().unwrap();
            if st.generation != gen {
                return;
            }
            st.status.mode = "local".to_string();
            st.status.allow_lan = cfg.allow_lan;
            st.status.backend_port = cfg.backend_port;
            st.status.pg_port = cfg.pg_port;
            st.status.api_url = format!("http://127.0.0.1:{}", cfg.backend_port);
        }

        let res = self.boot_local_stack(&bundled, &cfg, gen);
        if !self.is_current(gen) {
            return;
        }
        let mut st = self.inner.lock().unwrap();
        if st.generation != gen {
            return;
        }
        match res {
            Ok(()) => {
                st.status.state = "ready".to_string();
                st.status.message = if cfg.allow_lan {
                    format!(
                        "Server lokal aktif (LAN/NetBird diizinkan, port {}).",
                        cfg.backend_port
                    )
                } else {
                    format!("Server lokal aktif (port {}).", cfg.backend_port)
                };
            }
            Err(err) => {
                st.status.state = "error".to_string();
                st.status.message = err;
            }
        }
    }

    fn boot_local_stack(
        &self,
        bundled: &BundledPaths,
        cfg: &DesktopConfig,
        gen: u64,
    ) -> Result<(), String> {
        let pg_data = self.data_dir.join("pgdata");
        let logs_dir = self.data_dir.join("logs");
        fs::create_dir_all(&logs_dir)
            .map_err(|e| format!("Gagal membuat folder log lokal: {e}"))?;

        let initdb_exe = bin_path(&bundled.pg_bin_dir, "initdb");
        let pg_ctl_exe = bin_path(&bundled.pg_bin_dir, "pg_ctl");
        let pg_isready_exe = bin_path(&bundled.pg_bin_dir, "pg_isready");
        let createdb_exe = bin_path(&bundled.pg_bin_dir, "createdb");

        if !self.is_current(gen) {
            return Ok(());
        }

        // 1. First-run PostgreSQL cluster initialization
        if !pg_data.join("PG_VERSION").exists() {
            self.set_progress_if_current(
                gen,
                "initializing_db",
                "Menyiapkan database lokal pertama kali...",
            );
            if pg_data.exists() {
                let _ = fs::remove_dir_all(&pg_data);
            }
            fs::create_dir_all(&pg_data)
                .map_err(|e| format!("Gagal membuat folder database lokal: {e}"))?;

            let pw_file = self.data_dir.join("pgpass.tmp");
            fs::write(&pw_file, cfg.db_password.as_bytes())
                .map_err(|e| format!("Gagal menyiapkan kredensial database: {e}"))?;

            let initdb_log = File::create(logs_dir.join("initdb.log"))
                .map_err(|e| format!("Gagal membuka log initdb: {e}"))?;
            let initdb_err = initdb_log
                .try_clone()
                .map_err(|e| format!("Gagal menyalin handle log initdb: {e}"))?;

            let mut cmd = Command::new(&initdb_exe);
            cmd.current_dir(&bundled.pg_bin_dir)
                .args([
                "-D",
                &pg_data.to_string_lossy(),
                "-U",
                DB_USER,
                &format!("--pwfile={}", pw_file.to_string_lossy()),
                "-E",
                "UTF8",
                "--no-locale",
                "-A",
                "scram-sha-256",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::from(initdb_log))
            .stderr(Stdio::from(initdb_err));
            apply_no_window(&mut cmd);

            let status = cmd.status();
            let _ = fs::remove_file(&pw_file);
            let status = status.map_err(|e| format!("Gagal menjalankan initdb PostgreSQL: {e}"))?;
            if !status.success() {
                let detail = read_log_tail(&logs_dir.join("initdb.log"));
                return Err(format!(
                    "Inisialisasi database lokal gagal (exit {}). {}",
                    status.code().unwrap_or(-1),
                    detail
                ));
            }

            let pg_conf = pg_data.join("postgresql.conf");
            if let Ok(mut f) = fs::OpenOptions::new().append(true).open(&pg_conf) {
                let _ = writeln!(
                    f,
                    "\n# Reverside POS Desktop defaults\nlisten_addresses = '127.0.0.1'\nport = {}\nmax_connections = 50\n",
                    cfg.pg_port
                );
            }
        }

        if !self.is_current(gen) {
            return Ok(());
        }

        // 2. Start PostgreSQL if not already listening on pg_port
        if !tcp_port_open("127.0.0.1", cfg.pg_port, Duration::from_millis(250)) {
            self.set_progress_if_current(
                gen,
                "starting_db",
                "Menjalankan database PostgreSQL lokal...",
            );
            let pg_log = logs_dir.join("postgres.log");
            let mut cmd = Command::new(&pg_ctl_exe);
            cmd.current_dir(&bundled.pg_bin_dir)
                .args([
                "-D",
                &pg_data.to_string_lossy(),
                "-l",
                &pg_log.to_string_lossy(),
                "-o",
                &format!("-p {} -h 127.0.0.1", cfg.pg_port),
                "-w",
                "start",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
            apply_no_window(&mut cmd);

            let status = cmd
                .status()
                .map_err(|e| format!("Gagal menjalankan pg_ctl start: {e}"))?;
            if !status.success() {
                let detail = read_log_tail(&pg_log);
                return Err(format!(
                    "PostgreSQL lokal gagal dijalankan (exit {}). {}",
                    status.code().unwrap_or(-1),
                    detail
                ));
            }
            if !self.is_current(gen) {
                stop_postgres_dir(&bundled.pg_bin_dir, &pg_data);
                return Ok(());
            }
            {
                let mut st = self.inner.lock().unwrap();
                st.pg_started_by_us = true;
            }
        }

        wait_for_postgres(&pg_isready_exe, cfg.pg_port, Duration::from_secs(30))?;

        if !self.is_current(gen) {
            return Ok(());
        }

        // 3. Ensure database exists (idempotent; ignore only "already exists")
        if createdb_exe.exists() {
            let mut cmd = Command::new(&createdb_exe);
            cmd.current_dir(&bundled.pg_bin_dir)
                .args([
                "-h",
                "127.0.0.1",
                "-p",
                &cfg.pg_port.to_string(),
                "-U",
                DB_USER,
                DB_NAME,
            ])
            .env("PGPASSWORD", &cfg.db_password)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
            apply_no_window(&mut cmd);
            let output = cmd
                .output()
                .map_err(|e| format!("Gagal menjalankan createdb PostgreSQL: {e}"))?;
            if !output.status.success() {
                let stderr_text = String::from_utf8_lossy(&output.stderr).trim().to_string();
                let _ = fs::write(logs_dir.join("createdb.log"), &stderr_text);
                if !stderr_text.to_lowercase().contains("already exists") {
                    return Err(format!(
                        "Gagal membuat database lokal '{DB_NAME}': {}",
                        if stderr_text.is_empty() {
                            format!("exit {}", output.status.code().unwrap_or(-1))
                        } else {
                            stderr_text
                        }
                    ));
                }
            }
        }

        if !self.is_current(gen) {
            return Ok(());
        }

        // 4. Start pos-backend.exe if /health is not already responding
        if !check_http_health("127.0.0.1", cfg.backend_port, Duration::from_millis(400)) {
            self.set_progress_if_current(
                gen,
                "starting_backend",
                "Menjalankan layanan backend Reverside POS...",
            );
            let backend_log = File::create(logs_dir.join("backend.log"))
                .map_err(|e| format!("Gagal membuka log backend: {e}"))?;
            let backend_err = backend_log
                .try_clone()
                .map_err(|e| format!("Gagal menyalin handle log backend: {e}"))?;

            let bind_host = if cfg.allow_lan { "0.0.0.0" } else { "127.0.0.1" };
            let database_url = build_database_url(&cfg.db_password, cfg.pg_port);

            let mut cmd = Command::new(&bundled.backend_exe);
            cmd.current_dir(&self.data_dir)
                .env("APP_ENV", "development")
                .env("DATABASE_URL", &database_url)
                .env("RUN_MIGRATIONS_ON_STARTUP", "true")
                .env("ENABLE_DEV_SEED", "false")
                .env("COOKIE_SECURE", "false")
                .env("NOTIFICATION_WORKER_ENABLED", "false")
                .env("BIND_ADDR", format!("{bind_host}:{}", cfg.backend_port))
                .env("PAYMENT_WEBHOOK_SECRET", &cfg.webhook_secret)
                .env(
                    "CORS_ALLOWED_ORIGINS",
                    "http://localhost:5173,http://127.0.0.1:5173,tauri://localhost,http://tauri.localhost,https://tauri.localhost",
                )
                .env("RUST_LOG", "info,pos_backend=info")
                .stdin(Stdio::null())
                .stdout(Stdio::from(backend_log))
                .stderr(Stdio::from(backend_err));
            apply_no_window(&mut cmd);

            let mut child = cmd
                .spawn()
                .map_err(|e| format!("Gagal menjalankan pos-backend: {e}"))?;
            if !self.is_current(gen) {
                let _ = child.kill();
                let _ = child.wait();
                return Ok(());
            }
            {
                let mut st = self.inner.lock().unwrap();
                if st.generation != gen {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Ok(());
                }
                st.backend_child = Some(child);
            }
        }

        // 5. Wait for backend /health
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline {
            if !self.is_current(gen) {
                return Ok(());
            }
            if check_http_health("127.0.0.1", cfg.backend_port, Duration::from_millis(500)) {
                return Ok(());
            }
            {
                let mut st = self.inner.lock().unwrap();
                if let Some(child) = st.backend_child.as_mut() {
                    if let Ok(Some(exit)) = child.try_wait() {
                        let detail = read_log_tail(&logs_dir.join("backend.log"));
                        return Err(format!(
                            "Backend berhenti mendadak (exit {}). {}",
                            exit.code().unwrap_or(-1),
                            detail
                        ));
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(300));
        }

        let detail = read_log_tail(&logs_dir.join("backend.log"));
        Err(format!(
            "Backend tidak merespons di port {} dalam 30 detik. {}",
            cfg.backend_port, detail
        ))
    }

    pub fn save_mode(
        &self,
        mode: String,
        remote_url: String,
        allow_lan: bool,
    ) -> Result<LocalServerStatus, String> {
        let normalized_mode = normalize_mode(&mode);
        let normalized_url = normalize_remote_url(&remote_url)?;
        if normalized_mode == "remote" && normalized_url.is_empty() {
            return Err("Alamat server API wajib diisi untuk mode Klien.".to_string());
        }
        if normalized_mode == "local" && self.bundled.is_none() {
            return Err("Installer ini tidak mem-bundle server lokal.".to_string());
        }

        let mut cfg = load_or_create_config(&self.data_dir);
        cfg.mode = normalized_mode.clone();
        cfg.remote_url = normalized_url.clone();
        cfg.allow_lan = allow_lan;
        save_config(&self.data_dir, &cfg)?;

        self.stop_all();
        if normalized_mode == "local" {
            self.set_status(
                "local",
                "idle",
                &format!("http://127.0.0.1:{}", cfg.backend_port),
                "Memulai ulang server lokal...",
            );
            {
                let mut st = self.inner.lock().unwrap();
                st.status.allow_lan = allow_lan;
            }
            self.start_background();
        } else {
            self.set_status(
                "remote",
                "remote",
                &normalized_url,
                "Mode klien aktif (server eksternal).",
            );
        }

        Ok(self.status())
    }

    pub fn restart(&self) -> Result<LocalServerStatus, String> {
        if self.bundled.is_none() {
            return Err("Installer ini tidak mem-bundle server lokal.".to_string());
        }
        self.stop_all();
        let cfg = load_or_create_config(&self.data_dir);
        if normalize_mode(&cfg.mode) == "local" {
            self.set_status(
                "local",
                "idle",
                &format!("http://127.0.0.1:{}", cfg.backend_port),
                "Memulai ulang server lokal...",
            );
            self.start_background();
        }
        Ok(self.status())
    }

    pub fn stop_all(&self) {
        let (child, pg_started, pg_bin, pg_data) = {
            let mut st = self.inner.lock().unwrap();
            st.generation = st.generation.wrapping_add(1);
            let child = st.backend_child.take();
            let pg_started = st.pg_started_by_us;
            st.pg_started_by_us = false;
            (child, pg_started, st.pg_bin_dir.clone(), st.pg_data_dir.clone())
        };

        if let Some(mut c) = child {
            let _ = c.kill();
            let _ = c.wait();
        }

        if pg_started {
            if let Some(bin_dir) = pg_bin {
                stop_postgres_dir(&bin_dir, &pg_data);
            }
        }
    }

    fn set_progress_if_current(&self, gen: u64, state: &str, message: &str) {
        let mut st = self.inner.lock().unwrap();
        if st.generation == gen {
            st.status.state = state.to_string();
            st.status.message = message.to_string();
        }
    }

    fn set_status(&self, mode: &str, state: &str, api_url: &str, message: &str) {
        let mut st = self.inner.lock().unwrap();
        st.status.mode = mode.to_string();
        st.status.state = state.to_string();
        st.status.api_url = api_url.to_string();
        st.status.message = message.to_string();
    }
}

fn stop_postgres_dir(bin_dir: &Path, pg_data: &Path) {
    let clean_bin = strip_verbatim_prefix(bin_dir);
    let clean_data = strip_verbatim_prefix(pg_data);
    let pg_ctl = bin_path(&clean_bin, "pg_ctl");
    if pg_ctl.exists() && clean_data.join("PG_VERSION").exists() {
        let mut cmd = Command::new(&pg_ctl);
        cmd.current_dir(&clean_bin)
            .args(["-D", &clean_data.to_string_lossy(), "-m", "fast", "-w", "stop"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        apply_no_window(&mut cmd);
        let _ = cmd.status();
    }
}

/// Strips Windows extended-length verbatim path prefixes (`\\?\` / `//?/`) returned by Tauri v2
/// `resource_dir()`, which break PostgreSQL `initdb.exe`/`pg_ctl.exe` when spawning `postgres.exe`.
pub fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    let stripped = if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = raw.strip_prefix("//?/UNC/") {
        format!(r"\\{rest}")
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        rest.to_string()
    } else if let Some(rest) = raw.strip_prefix("//?/") {
        rest.to_string()
    } else {
        raw.into_owned()
    };
    PathBuf::from(stripped)
}

fn resolve_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return strip_verbatim_prefix(&PathBuf::from(local).join("ReversidePOS"));
        }
        if let Ok(app) = std::env::var("APPDATA") {
            return strip_verbatim_prefix(&PathBuf::from(app).join("ReversidePOS"));
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.trim().is_empty() {
                return PathBuf::from(xdg).join("ReversidePOS");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local/share/ReversidePOS");
        }
    }
    std::env::temp_dir().join("ReversidePOS")
}

fn exe_name(base: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

fn bin_path(bin_dir: &Path, name: &str) -> PathBuf {
    bin_dir.join(exe_name(name))
}

fn discover_bundled_paths(exe_dir: Option<&Path>, resource_dir: Option<&Path>) -> Option<BundledPaths> {
    let backend_name = exe_name("pos-backend");
    let exe_clean = exe_dir.map(strip_verbatim_prefix);
    let res_clean = resource_dir.map(strip_verbatim_prefix);

    let mut backend_candidates = Vec::new();
    if let Some(ref dir) = exe_clean {
        backend_candidates.push(dir.join(&backend_name));
    }
    if let Some(ref dir) = res_clean {
        backend_candidates.push(dir.join(&backend_name));
        backend_candidates.push(dir.join("binaries").join(&backend_name));
    }
    let backend_exe = backend_candidates
        .into_iter()
        .find(|p| p.exists())
        .map(|p| strip_verbatim_prefix(&p))?;

    let mut pg_candidates = Vec::new();
    if let Some(ref dir) = exe_clean {
        pg_candidates.push(dir.join("pgsql").join("bin"));
    }
    if let Some(ref dir) = res_clean {
        pg_candidates.push(dir.join("pgsql").join("bin"));
        pg_candidates.push(dir.join("resources").join("pgsql").join("bin"));
    }
    let pg_bin_dir = pg_candidates
        .into_iter()
        .find(|d| bin_path(d, "postgres").exists() && bin_path(d, "initdb").exists())
        .map(|d| strip_verbatim_prefix(&d))?;

    Some(BundledPaths {
        backend_exe,
        pg_bin_dir,
    })
}

fn config_path(data_dir: &Path) -> PathBuf {
    data_dir.join("desktop-config.json")
}

fn load_or_create_config(data_dir: &Path) -> DesktopConfig {
    let path = config_path(data_dir);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<DesktopConfig>(&raw) {
            let mut dirty = false;
            if cfg.db_password.trim().is_empty() {
                cfg.db_password = generate_hex_secret(16);
                dirty = true;
            }
            if cfg.webhook_secret.trim().is_empty() {
                cfg.webhook_secret = generate_hex_secret(32);
                dirty = true;
            }
            if cfg.pg_port == 0 {
                cfg.pg_port = DEFAULT_PG_PORT;
                dirty = true;
            }
            if cfg.backend_port == 0 {
                cfg.backend_port = DEFAULT_BACKEND_PORT;
                dirty = true;
            }
            if dirty {
                let _ = save_config(data_dir, &cfg);
            }
            return cfg;
        }
    }
    let cfg = DesktopConfig::default();
    let _ = save_config(data_dir, &cfg);
    cfg
}

fn save_config(data_dir: &Path, cfg: &DesktopConfig) -> Result<(), String> {
    fs::create_dir_all(data_dir)
        .map_err(|e| format!("Gagal membuat folder konfigurasi lokal: {e}"))?;
    let body = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Gagal menyimpan konfigurasi lokal: {e}"))?;
    fs::write(config_path(data_dir), body)
        .map_err(|e| format!("Gagal menulis desktop-config.json: {e}"))
}

fn generate_hex_secret(bytes_len: usize) -> String {
    let mut buf = vec![0u8; bytes_len];
    if getrandom::getrandom(&mut buf).is_err() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        for (i, b) in buf.iter_mut().enumerate() {
            *b = ((nanos >> ((i % 16) * 4)) ^ (i as u128 * 37)) as u8;
        }
    }
    let mut out = String::with_capacity(bytes_len * 2);
    for b in buf {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn normalize_mode(raw: &str) -> String {
    if raw.trim().eq_ignore_ascii_case("remote") {
        "remote".to_string()
    } else {
        "local".to_string()
    }
}

pub fn normalize_remote_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err("Alamat server harus diawali https:// atau http://".to_string());
    }
    Ok(trimmed.to_string())
}

pub fn build_database_url(password: &str, port: u16) -> String {
    format!("postgres://{DB_USER}:{password}@127.0.0.1:{port}/{DB_NAME}")
}

fn apply_no_window(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}

fn tcp_port_open(host: &str, port: u16, timeout: Duration) -> bool {
    let addr: Result<SocketAddr, _> = format!("{host}:{port}").parse();
    let Ok(addr) = addr else {
        return false;
    };
    TcpStream::connect_timeout(&addr, timeout).is_ok()
}

fn wait_for_postgres(pg_isready_exe: &Path, port: u16, timeout: Duration) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if pg_isready_exe.exists() {
            let mut cmd = Command::new(pg_isready_exe);
            if let Some(parent) = pg_isready_exe.parent() {
                cmd.current_dir(parent);
            }
            cmd.args(["-h", "127.0.0.1", "-p", &port.to_string(), "-U", DB_USER])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            apply_no_window(&mut cmd);
            if cmd.status().map(|s| s.success()).unwrap_or(false) {
                return Ok(());
            }
        } else if tcp_port_open("127.0.0.1", port, Duration::from_millis(300)) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    Err(format!(
        "PostgreSQL lokal belum siap menerima koneksi di port {port}."
    ))
}

pub fn parse_http_status_line(response: &str) -> Option<u16> {
    let first_line = response.lines().next()?;
    let mut parts = first_line.split_whitespace();
    let proto = parts.next()?;
    if !proto.starts_with("HTTP/") {
        return None;
    }
    parts.next()?.parse::<u16>().ok()
}

fn check_http_health(host: &str, port: u16, timeout: Duration) -> bool {
    let Ok(addr) = format!("{host}:{port}").parse::<SocketAddr>() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let req = format!("GET /health HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\n\r\n");
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut buf = [0u8; 256];
    let Ok(n) = stream.read(&mut buf) else {
        return false;
    };
    let text = String::from_utf8_lossy(&buf[..n]);
    parse_http_status_line(&text) == Some(200)
}

fn read_log_tail(path: &Path) -> String {
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };
    let lines: Vec<&str> = content
        .lines()
        .rev()
        .take(5)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let joined = lines.join(" | ");
    if joined.len() > 280 {
        joined.chars().take(280).collect()
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_mode() {
        assert_eq!(normalize_mode("local"), "local");
        assert_eq!(normalize_mode("LOCAL"), "local");
        assert_eq!(normalize_mode("remote"), "remote");
        assert_eq!(normalize_mode(" Remote "), "remote");
        assert_eq!(normalize_mode("anything"), "local");
    }

    #[test]
    fn test_normalize_remote_url() {
        assert_eq!(normalize_remote_url("").unwrap(), "");
        assert_eq!(
            normalize_remote_url("https://pos.toko.com/").unwrap(),
            "https://pos.toko.com"
        );
        assert_eq!(
            normalize_remote_url("http://100.100.10.95:8080///").unwrap(),
            "http://100.100.10.95:8080"
        );
        assert!(normalize_remote_url("pos.toko.com").is_err());
    }

    #[test]
    fn test_build_database_url() {
        assert_eq!(
            build_database_url("abc123", 5433),
            "postgres://pos_user:abc123@127.0.0.1:5433/pos_cafe_resto"
        );
    }

    #[test]
    fn test_parse_http_status_line() {
        assert_eq!(parse_http_status_line("HTTP/1.1 200 OK\r\nContent-Length: 2"), Some(200));
        assert_eq!(parse_http_status_line("HTTP/1.0 503 Service Unavailable\r\n"), Some(503));
        assert_eq!(parse_http_status_line("GARBAGE"), None);
    }

    #[test]
    fn test_default_config_generates_unique_hex_secrets() {
        let c1 = DesktopConfig::default();
        let c2 = DesktopConfig::default();
        assert_eq!(c1.pg_port, 5433);
        assert_eq!(c1.backend_port, 8080);
        assert_eq!(c1.db_password.len(), 32);
        assert_eq!(c1.webhook_secret.len(), 64);
        assert_ne!(c1.db_password, c2.db_password);
    }

    #[test]
    fn test_strip_verbatim_prefix() {
        assert_eq!(
            strip_verbatim_prefix(Path::new(r"\\?\C:\Program Files\Reverside POS\pgsql\bin")),
            PathBuf::from(r"C:\Program Files\Reverside POS\pgsql\bin")
        );
        assert_eq!(
            strip_verbatim_prefix(Path::new("//?/C:/Program Files/Reverside POS")),
            PathBuf::from("C:/Program Files/Reverside POS")
        );
        assert_eq!(
            strip_verbatim_prefix(Path::new(r"\\?\UNC\server\share\pgsql")),
            PathBuf::from(r"\\server\share\pgsql")
        );
        assert_eq!(
            strip_verbatim_prefix(Path::new(r"C:\Program Files\Reverside POS")),
            PathBuf::from(r"C:\Program Files\Reverside POS")
        );
    }
}
