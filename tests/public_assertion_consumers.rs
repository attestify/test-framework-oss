//! Verifies the provider public boundary with real isolated Cargo consumers.
//!
//! Governing technical API: 1-doc/0-user/kernel-error-assertions.md,
//! SHA-256 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937,
//! "Features, re-export and hygiene", "Old-name compatibility and deprecation
//! direction", "Verification obligations" and each entry's grammar/bounds.
//! These MD tests own compiler/runtime/feature/warning and observer evidence;
//! they do not replace provider macro units or claim a release/acceptance.
//!
//! Seven profiles have independent workspaces, locks and targets beneath an
//! exclusively allocated run. The observer retains every tree, exact case source,
//! manifest/lock text and separate compiler/program streams on success, expected
//! rejection, setup failure or unwind. FNV-1a-64 is an audit checksum alongside
//! complete retained input text, not a cryptographic identity claim. Explicit
//! installed Rust 1.98 tools run offline; no fetch, install or deletion occurs.
//! The ordinary typed binaries own their SDK edges. A consumer manifest depends
//! directly only on test_framework_oss and the stated SDKs; the provider itself
//! has no normal SDK dependency.
//! Incomplete profiles remain blocked in memory even when evidence I/O fails.
//! Unsettled direct-child handles remain owned by this parent test process;
//! unknown exit state never supports a completed pass or a quiescence claim.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const NAMES: [&str; 21] = [
    "kernel_error_eq",
    "kernel_error_has_message",
    "kernel_error_starts_with",
    "kernel_error_contains",
    "kernel_error_has_no_provenance",
    "kernel_error_provenance_eq",
    "error_outer_eq",
    "error_has_message",
    "error_starts_with",
    "error_contains",
    "error_matches",
    "classification_matches",
    "error_classification_matches",
    "error_eq",
    "error_ne",
    "classification_eq",
    "error_is_user",
    "error_is_system",
    "error_has_classification",
    "is_ok",
    "is_error",
];
const PROFILES: [&str; 7] = [
    "default",
    "explicit-assertions",
    "combined-features",
    "no-default",
    "filesystem-only",
    "renamed",
    "sdk-free-selectors",
];
static RUN_ROOT: OnceLock<Result<PathBuf, String>> = OnceLock::new();
static SERIAL: Mutex<()> = Mutex::new(());
static INCOMPLETE_PROFILES: Mutex<Vec<(PathBuf, String)>> = Mutex::new(Vec::new());
static UNSETTLED_CHILDREN: Mutex<Vec<(PathBuf, Child)>> = Mutex::new(Vec::new());

fn remember_incomplete(profile: &Path, primary: &str) {
    let mut profiles = INCOMPLETE_PROFILES
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if !profiles.iter().any(|(path, _)| path == profile) {
        profiles.push((profile.to_path_buf(), primary.to_string()));
    }
}

fn incomplete_profile(profile: &Path) -> Option<String> {
    INCOMPLETE_PROFILES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|(path, _)| path == profile)
        .map(|(_, primary)| primary.clone())
}

fn io_context(action: &str, path: &Path, error: impl std::fmt::Display) -> String {
    format!("{action} at {}: {error}", path.display())
}

fn audit_checksum(bytes: &[u8]) -> String {
    let value = bytes.iter().fold(0xcbf29ce484222325_u64, |state, byte| {
        (state ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    });
    format!("fnv1a64:{value:016x}")
}

fn try_append_progress(path: &Path, text: &str) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| io_context("open observations", path, e))?;
    file.write_all(text.as_bytes())
        .map_err(|e| io_context("append observations", path, e))?;
    file.flush()
        .map_err(|e| io_context("flush observations", path, e))
}

fn try_create_owned_run(parent: &Path, id: &str) -> Result<PathBuf, String> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err("invalid owned run identifier".to_string());
    }
    fs::create_dir_all(parent).map_err(|e| io_context("create owned run parent", parent, e))?;
    let root = parent.join(id);
    fs::create_dir(&root).map_err(|e| io_context("exclusively allocate run", &root, e))?;
    Ok(root)
}

fn try_fresh_owned_run(label: &str) -> Result<PathBuf, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("clock before run allocation: {e}"))?
        .as_nanos();
    let id = format!("{label}-{}-{stamp}", std::process::id());
    let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tf-o-assertions");
    try_create_owned_run(&parent, &id)
}

fn try_shared_run() -> Result<&'static Path, String> {
    match RUN_ROOT.get_or_init(|| try_fresh_owned_run("public")) {
        Ok(path) => Ok(path),
        Err(error) => Err(error.clone()),
    }
}

fn try_selected_tools() -> Result<PathBuf, String> {
    let rustup = std::env::var_os("RUSTUP_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".rustup")))
        .ok_or_else(|| {
            "installed toolchain home is unavailable; no install attempted".to_string()
        })?;
    let bin = rustup.join("toolchains/1.98.0-aarch64-apple-darwin/bin");
    for name in ["cargo", "rustc", "rustdoc"] {
        if !bin.join(name).is_file() {
            return Err(format!(
                "required installed tool unavailable: {}; no install attempted",
                bin.join(name).display()
            ));
        }
    }
    Ok(bin)
}

fn try_controlled_command(program: &Path, cwd: &Path) -> Result<Command, String> {
    let bin = try_selected_tools()?;
    let mut command = Command::new(program);
    command
        .current_dir(cwd)
        .env("RUSTC", bin.join("rustc"))
        .env("RUSTDOC", bin.join("rustdoc"))
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_INCREMENTAL", "0")
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER");
    Ok(command)
}

fn release_child(profile: &Path, child: &mut Option<Child>) -> (bool, Vec<String>) {
    let Some(mut owned) = child.take() else {
        return (true, Vec::new());
    };
    let mut notes = Vec::new();
    let pid = owned.id();
    if let Err(error) = owned.kill() {
        notes.push(format!("direct child {pid} stop result: {error}"));
    }
    match owned.wait() {
        Ok(status) => notes.push(format!("direct child {pid} reaped: {status}")),
        Err(error) => {
            let primary = format!("direct child {pid} reap unknown: {error}");
            notes.push(primary.clone());
            remember_incomplete(profile, &primary);
            // Keep ownership when the OS has not established an exit. No later
            // source replacement may depend on the success of writing a marker.
            UNSETTLED_CHILDREN
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push((profile.to_path_buf(), owned));
            return (false, notes);
        }
    }
    (true, notes)
}

fn retain_failure(log: &Path, blocked: &Path, case: &str, primary: &str, notes: &[String]) {
    remember_incomplete(log.parent().unwrap_or(log), primary);
    let message =
        format!("\nINCOMPLETE {case}\nprimary: {primary}\nsecondary/resource facts: {notes:?}\n");
    if !blocked.exists() {
        if let Err(error) = fs::write(blocked, &message) {
            let _ = writeln!(
                std::io::stderr().lock(),
                "secondary block-marker failure at {}: {error}",
                blocked.display()
            );
        }
    }
    if let Err(error) = try_append_progress(log, &message) {
        let Some(profile) = log.parent() else {
            let _ = writeln!(
                std::io::stderr().lock(),
                "secondary recording failure without a profile parent: {error}"
            );
            return;
        };
        let fallback = profile
            .join("artifacts")
            .join(format!("{case}.secondary.txt"));
        let secondary = format!("{message}\nsecondary recording failure: {error}\n");
        if let Err(fallback_error) = fs::write(&fallback, secondary) {
            let _ = writeln!(
                std::io::stderr().lock(),
                "secondary recording failure: {error}; fallback {}: {fallback_error}",
                fallback.display()
            );
        }
    }
}

fn try_with_child_lifecycle<T: std::fmt::Debug>(
    log: &Path,
    blocked: &Path,
    case: &str,
    child: &mut Option<Child>,
    effect: impl FnOnce(&mut Option<Child>) -> Result<T, String>,
) -> Result<T, String> {
    let profile = log.parent().unwrap_or(log);
    if child.is_some() {
        let primary = format!("profile blocked before {case}: direct child active/unknown");
        remember_incomplete(profile, &primary);
        let (_, notes) = release_child(profile, child);
        retain_failure(log, blocked, case, &primary, &notes);
        return Err(primary);
    }
    if blocked.exists() || incomplete_profile(profile).is_some() {
        remember_incomplete(profile, "earlier incomplete profile outcome");
        return Err(format!(
            "profile blocked before {case}; direct child active/unknown or earlier incomplete evidence at {}",
            blocked.display()
        ));
    }
    match catch_unwind(AssertUnwindSafe(|| effect(child))) {
        Ok(Ok(value)) => {
            let (settled, notes) = release_child(profile, child);
            if !settled || !notes.is_empty() {
                let error = format!(
                    "observed result {value:?}, but required child release is incomplete: {notes:?}"
                );
                retain_failure(log, blocked, case, &error, &notes);
                return Err(error);
            }
            if let Err(error) = try_append_progress(
                log,
                &format!("COMPLETE {case}; observed result: {value:?}\n"),
            ) {
                let primary = format!(
                    "observed result {value:?}; required terminal evidence failed: {error}"
                );
                retain_failure(log, blocked, case, &primary, &[]);
                return Err(primary);
            }
            Ok(value)
        }
        Ok(Err(primary)) => {
            remember_incomplete(profile, &primary);
            let (_, notes) = release_child(profile, child);
            retain_failure(log, blocked, case, &primary, &notes);
            Err(primary)
        }
        Err(payload) => {
            let text = payload
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied())
                .unwrap_or("original non-string unwind payload");
            remember_incomplete(profile, text);
            let (_, notes) = release_child(profile, child);
            retain_failure(log, blocked, case, text, &notes);
            resume_unwind(payload)
        }
    }
}

fn try_run_command(
    child: &mut Option<Child>,
    command: &mut Command,
    log: &Path,
    artifacts: &Path,
    case: &str,
    stage: &str,
) -> Result<(i32, String, String), String> {
    if child.is_some() {
        return Err(format!(
            "cannot advance {case}: owned direct child is still active/unknown"
        ));
    }
    let stdout_path = artifacts.join(format!("{case}.{stage}.stdout"));
    let stderr_path = artifacts.join(format!("{case}.{stage}.stderr"));
    try_append_progress(
        log,
        &format!(
            "COMMAND {case}/{stage}: {command:?}\nstdout={}\nstderr={}\n",
            stdout_path.display(),
            stderr_path.display()
        ),
    )?;
    let stdout = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stdout_path)
        .map_err(|e| io_context("create child stdout", &stdout_path, e))?;
    let stderr = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stderr_path)
        .map_err(|e| io_context("create child stderr", &stderr_path, e))?;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));
    *child = Some(
        command
            .spawn()
            .map_err(|e| format!("spawn {case}/{stage}: {e}"))?,
    );
    let status = child
        .as_mut()
        .expect("just-spawned child remains owned")
        .wait()
        .map_err(|e| format!("wait {case}/{stage}; child state unknown: {e}"))?;
    *child = None;
    let code = status.code().unwrap_or(-1);
    try_append_progress(
        log,
        &format!("OBSERVED {case}/{stage}: {status}; code={code}; direct child exit collected\n"),
    )
    .map_err(|error| {
        format!("observed {case}/{stage}: {status}; secondary terminal-record failure: {error}")
    })?;
    let stdout = fs::read_to_string(&stdout_path)
        .map_err(|e| io_context("read child stdout", &stdout_path, e))?;
    let stderr = fs::read_to_string(&stderr_path)
        .map_err(|e| io_context("read child stderr", &stderr_path, e))?;
    Ok((code, stdout, stderr))
}

fn toml_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn try_consumer_manifest(profile: &str) -> Result<String, String> {
    if !PROFILES.contains(&profile) {
        return Err(format!("undeclared consumer profile {profile}"));
    }
    let root = toml_string(env!("CARGO_MANIFEST_DIR"));
    let (dependency, features) = match profile {
        "default" => ("test_framework_oss", String::new()),
        "explicit-assertions" | "sdk-free-selectors" => (
            "test_framework_oss",
            ", default-features = false, features = [\"assertions\"]".to_string(),
        ),
        "combined-features" => (
            "test_framework_oss",
            ", default-features = false, features = [\"assertions\", \"nape_filesystem\"]"
                .to_string(),
        ),
        "no-default" => (
            "test_framework_oss",
            ", default-features = false, features = []".to_string(),
        ),
        "filesystem-only" => (
            "test_framework_oss",
            ", default-features = false, features = [\"nape_filesystem\"]".to_string(),
        ),
        "renamed" => (
            "framework_facade",
            ", default-features = false, features = [\"assertions\"]".to_string(),
        ),
        _ => unreachable!("profile membership checked"),
    };
    let mut manifest = format!(
        "[workspace]\n\n[package]\nname = \"tf_o_{}_consumer\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\n{dependency} = {{ package = \"test_framework_oss\", path = {root}{features} }}\n",
        profile.replace('-', "_")
    );
    if profile != "sdk-free-selectors" {
        let (old, current) = if profile == "renamed" {
            ("legacy_sdk", "current_sdk")
        } else {
            ("kernel_oss", "kernel_oss_current")
        };
        manifest.push_str(&format!("{old} = {{ package = \"kernel_oss\", git = \"https://github.com/attestify/kernel-oss.git\", tag = \"0.4.0\", version = \"=0.4.0\" }}\n{current} = {{ package = \"kernel_oss\", git = \"ssh://git@github.com/attestify/kernel-oss.git\", tag = \"0.8.0\", version = \"=0.8.0\" }}\n"));
    }
    Ok(manifest)
}

fn try_prepare_profile(
    profile: &str,
    path: &Path,
    log: &Path,
    artifacts: &Path,
    child: &mut Option<Child>,
) -> Result<(), String> {
    let source = path.join("src");
    fs::create_dir_all(&source)
        .map_err(|e| io_context("create profile source directory", &source, e))?;
    let manifest = path.join("Cargo.toml");
    let expected = try_consumer_manifest(profile)?;
    if manifest.exists() {
        if fs::read_to_string(&manifest).map_err(|e| io_context("read manifest", &manifest, e))?
            != expected
        {
            return Err(format!(
                "owned profile manifest changed unexpectedly: {}",
                manifest.display()
            ));
        }
    } else {
        fs::write(&manifest, expected)
            .map_err(|e| io_context("write profile manifest", &manifest, e))?;
    }
    let main = source.join("main.rs");
    if !main.exists() {
        fs::write(&main, "fn main() {}\n")
            .map_err(|e| io_context("write valid setup main", &main, e))?;
    }
    if path.join("Cargo.lock").is_file() {
        return Ok(());
    }
    let bin = try_selected_tools()?;
    try_append_progress(
        log,
        &format!(
            "Selected installed tool bin={}\nChild compiler overrides clear inherited flags/wrappers for independent controls; CARGO_INCREMENTAL=0 avoids the observed external-volume hard-link cache fallback warning. Inherited RUSTFLAGS={:?}, CARGO_ENCODED_RUSTFLAGS={:?}, RUSTC_WRAPPER={:?}, RUSTC_WORKSPACE_WRAPPER={:?}\n",
            bin.display(),
            std::env::var_os("RUSTFLAGS"),
            std::env::var_os("CARGO_ENCODED_RUSTFLAGS"),
            std::env::var_os("RUSTC_WRAPPER"),
            std::env::var_os("RUSTC_WORKSPACE_WRAPPER")
        ),
    )?;
    for (tool, expected) in [
        ("cargo", "cargo 1.98.0"),
        ("rustc", "rustc 1.98.0"),
        ("rustdoc", "rustdoc 1.98.0"),
    ] {
        let mut command = try_controlled_command(&bin.join(tool), path)?;
        command.arg("--version").arg("--verbose");
        let (code, stdout, stderr) =
            try_run_command(child, &mut command, log, artifacts, "setup", tool)?;
        if code != 0
            || !stdout.starts_with(expected)
            || (tool == "rustc" && !stdout.contains("host: aarch64-apple-darwin"))
        {
            return Err(format!(
                "required installed tool identity failed: {tool}; code={code}; {stdout}; {stderr}"
            ));
        }
    }
    let mut command = try_controlled_command(&bin.join("cargo"), path)?;
    command.args(["generate-lockfile", "--offline"]);
    let (code, _, stderr) = try_run_command(child, &mut command, log, artifacts, "setup", "lock")?;
    if code != 0 {
        return Err(format!(
            "offline profile lock setup failed, not an intended compiler rejection: {stderr}"
        ));
    }
    let mut command = try_controlled_command(&bin.join("cargo"), path)?;
    command
        .args(["check", "--locked", "--offline", "--target-dir"])
        .arg(artifacts.join("cargo-target"));
    let (code, _, stderr) =
        try_run_command(child, &mut command, log, artifacts, "setup", "positive")?;
    if code != 0 {
        return Err(format!(
            "valid independent profile setup failed, not an intended rejection: {stderr}"
        ));
    }
    let mut command = try_controlled_command(&bin.join("cargo"), path)?;
    command.args(["metadata", "--locked", "--offline", "--format-version", "1"]);
    let (code, _, stderr) =
        try_run_command(child, &mut command, log, artifacts, "setup", "metadata")?;
    if code != 0 {
        return Err(format!("profile metadata failed: {stderr}"));
    }
    let mut command = try_controlled_command(&bin.join("cargo"), path)?;
    command.args([
        "tree",
        "--locked",
        "--offline",
        "--edges",
        "normal",
        "--format",
        "{p} features={f}",
    ]);
    let (code, tree, stderr) =
        try_run_command(child, &mut command, log, artifacts, "setup", "features")?;
    if code != 0 {
        return Err(format!("profile normal feature graph failed: {stderr}"));
    }
    let framework_lines: Vec<_> = tree
        .lines()
        .filter(|line| line.contains("test_framework_oss v0.3.0"))
        .collect();
    if framework_lines.len() != 1 {
        return Err(format!(
            "actual local Framework 0.3 identities absent: {tree}"
        ));
    }
    let assertions = !["no-default", "filesystem-only"].contains(&profile);
    if framework_lines
        .iter()
        .any(|line| line.contains("assertions") != assertions)
    {
        return Err(format!(
            "resolved assertions features contradict profile {profile}: {tree}"
        ));
    }
    if ["filesystem-only", "combined-features"].contains(&profile)
        && framework_lines
            .iter()
            .any(|line| !line.contains("nape_filesystem"))
    {
        return Err(format!("resolved filesystem feature missing: {tree}"));
    }
    if profile == "sdk-free-selectors" && tree.contains("kernel_oss") {
        return Err(format!(
            "SDK-free consumer acquired a normal Kernel edge: {tree}"
        ));
    }
    try_append_progress(
        log,
        &format!("SETUP POSITIVE {profile}; actual normal/features graph:\n{tree}\n"),
    )
}

fn try_observe_in(
    root: &Path,
    profile: &str,
    case: &str,
    source: &str,
    mode: &str,
    required: &[&str],
) -> Result<(PathBuf, String, String), String> {
    if !PROFILES.contains(&profile)
        || !case
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("undeclared profile or invalid case identifier".to_string());
    }
    let path = root.join(profile);
    if let Some(primary) = incomplete_profile(&path) {
        return Err(format!(
            "profile blocked before source replacement: {}; first incomplete outcome: {primary}",
            path.display()
        ));
    }
    if let Err(error) = fs::create_dir_all(&path) {
        let primary = io_context("create owned profile", &path, error);
        remember_incomplete(&path, &primary);
        return Err(primary);
    }
    let artifacts = path.join("artifacts");
    let log = path.join("observations.txt");
    let blocked = artifacts.join("profile-incomplete.txt");
    if blocked.exists() {
        remember_incomplete(&path, "earlier incomplete disk marker");
        return Err(format!(
            "profile blocked before source replacement: {}",
            blocked.display()
        ));
    }
    if let Err(primary) = try_append_progress(
        &log,
        &format!(
            "\nBEGIN {case}; run={}; profile={profile}; mode={mode}\n",
            root.display()
        ),
    ) {
        retain_failure(&log, &blocked, case, &primary, &[]);
        return Err(primary);
    }
    if let Err(error) = fs::create_dir_all(&artifacts) {
        let primary = io_context("create owned artifacts", &artifacts, error);
        retain_failure(&log, &blocked, case, &primary, &[]);
        return Err(primary);
    }
    let mut child = None;
    try_with_child_lifecycle(&log, &blocked, case, &mut child, |child| {
        try_prepare_profile(profile, &path, &log, &artifacts, child)?;
        if artifacts.join(format!("{case}.compile.stdout")).exists() {
            return Err(format!(
                "case identity already used; refusing replacement: {case}"
            ));
        }
        let main = path.join("src/main.rs");
        let prior = fs::read_to_string(&main)
            .map_err(|e| io_context("read source before replacement", &main, e))?;
        try_append_progress(
            &log,
            &format!(
                "SOURCE BEFORE REPLACEMENT {}; bytes={}\n<<<prior-source\n{prior}\nprior-source>>>\n",
                audit_checksum(prior.as_bytes()),
                prior.len()
            ),
        )?;
        for file in ["Cargo.toml", "Cargo.lock"] {
            let contents = fs::read_to_string(path.join(file))
                .map_err(|e| io_context("read actual input", &path.join(file), e))?;
            try_append_progress(
                &log,
                &format!(
                    "INPUT {file} {}; bytes={}\n{contents}\n",
                    audit_checksum(contents.as_bytes()),
                    contents.len()
                ),
            )?;
        }
        try_append_progress(
            &log,
            &format!(
                "CASE SOURCE {case} {}; bytes={}\n<<<source\n{source}\nsource>>>\n",
                audit_checksum(source.as_bytes()),
                source.len()
            ),
        )?;
        fs::write(&main, source).map_err(|e| io_context("write case source", &main, e))?;
        let bin = try_selected_tools()?;
        let mut command = try_controlled_command(&bin.join("cargo"), &path)?;
        let build = mode == "run-pass" || mode == "build-pass";
        command
            .args([
                if build { "build" } else { "check" },
                "--locked",
                "--offline",
                "--target-dir",
            ])
            .arg(artifacts.join("cargo-target"));
        let (code, stdout, stderr) =
            try_run_command(child, &mut command, &log, &artifacts, case, "compile")?;
        if mode == "check-reject" {
            if code == 0 || required.iter().any(|needle| !stderr.contains(needle)) {
                return Err(format!(
                    "intended compiler cause absent for {case}; code={code}; required={required:?}; stderr={stderr}"
                ));
            }
            try_append_progress(
                &log,
                &format!("EXPECTED COMPILER REJECTION {case}; cause={required:?}\n"),
            )?;
            return Ok((path.clone(), stdout, stderr));
        }
        if code != 0 || required.iter().any(|needle| !stderr.contains(needle)) {
            return Err(format!(
                "unexpected compiler result for {case}; code={code}; required={required:?}; stderr={stderr}"
            ));
        }
        if !build {
            return Ok((path.clone(), stdout, stderr));
        }
        let executable = artifacts
            .join("cargo-target/debug")
            .join(format!("tf_o_{}_consumer", profile.replace('-', "_")));
        let bytes = fs::read(&executable)
            .map_err(|e| io_context("read actual successful-build executable", &executable, e))?;
        try_append_progress(
            &log,
            &format!(
                "EXECUTABLE {} {}; bytes={}; produced by successful current-source build\n",
                executable.display(),
                audit_checksum(&bytes),
                bytes.len()
            ),
        )?;
        if mode == "build-pass" {
            return Ok((path.clone(), executable.display().to_string(), stderr));
        }
        let mut command = try_controlled_command(&executable, &path)?;
        let (code, stdout, stderr) =
            try_run_command(child, &mut command, &log, &artifacts, case, "program")?;
        if code != 0 {
            return Err(format!(
                "unexpected program result for {case}; code={code}; stdout={stdout}; stderr={stderr}"
            ));
        }
        if !stdout.is_empty() || !stderr.is_empty() {
            return Err(format!(
                "unexpected program output for quiet public consumer {case}; stdout={stdout:?}; stderr={stderr:?}"
            ));
        }
        Ok((path.clone(), stdout, stderr))
    })
}

fn try_observe(
    profile: &str,
    case: &str,
    source: &str,
    mode: &str,
    required: &[&str],
) -> Result<(PathBuf, String, String), String> {
    let _guard = SERIAL
        .lock()
        .map_err(|_| "prior observer unwind poisoned the shared profile boundary".to_string())?;
    try_observe_in(try_shared_run()?, profile, case, source, mode, required)
}

/// Generates own-name programs; SDK aliases reflect the declared profile only.
fn public_source(
    name: &str,
    profile: &str,
    allow_old: bool,
    commas: usize,
    qualified: bool,
    strict: bool,
) -> String {
    let facade = if profile == "renamed" {
        "framework_facade"
    } else {
        "test_framework_oss"
    };
    let old = if profile == "renamed" {
        "legacy_sdk"
    } else {
        "kernel_oss"
    };
    let current = if profile == "renamed" {
        "current_sdk"
    } else {
        "kernel_oss_current"
    };
    let (imports, setup, arguments) = match name {
        "kernel_error_eq" | "error_outer_eq" => (
            format!("use {old}::error::{{Audience, Error, Kind}};"),
            "let result: Result<(), Error> = Err(Error::for_system(Kind::GatewayError, \"Read failed.\"));".to_string(),
            "&result, Kind::GatewayError, Audience::System, \"Read failed.\"",
        ),
        "kernel_error_has_message" | "error_has_message" => (
            format!("use {old}::error::{{Audience, Error, Kind}};"),
            "let result: Result<(), Error> = Err(Error::for_system(Kind::GatewayError, \"Read failed.\"));".to_string(),
            "&result, Kind::GatewayError, Audience::System",
        ),
        "kernel_error_starts_with" | "error_starts_with" => (
            format!("use {old}::error::{{Audience, Error, Kind}};"),
            "let result: Result<(), Error> = Err(Error::for_system(Kind::GatewayError, \"Read failed.\"));".to_string(),
            "&result, Kind::GatewayError, Audience::System, \"Read\"",
        ),
        "kernel_error_contains" | "error_contains" => (
            format!("use {old}::error::{{Audience, Error, Kind}};"),
            "let result: Result<(), Error> = Err(Error::for_system(Kind::GatewayError, \"Read failed.\"));".to_string(),
            "&result, Kind::GatewayError, Audience::System, \"failed\"",
        ),
        "kernel_error_has_no_provenance" => (
            format!("use {old}::error::{{Error, Kind}};"),
            "let result: Result<(), Error> = Err(Error::for_system(Kind::GatewayError, \"Read failed.\"));".to_string(),
            "&result",
        ),
        "kernel_error_provenance_eq" => (
            format!("use {old}::error::{{Error, Kind, ErrorProvenanceCode, ErrorProvenanceDescriptor, ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion}};"),
            "let namespace = ErrorProvenanceNamespace::try_new(\"example.framework\").expect(\"fixed legacy namespace\");\nlet version = ErrorProvenanceSchemaVersion::try_new(1).expect(\"fixed legacy schema\");\nlet code = ErrorProvenanceCode::try_new(\"lookup_failed\").expect(\"fixed legacy code\");\nlet descriptor = ErrorProvenanceDescriptor::new(namespace, version, code);\nlet fixture = Error::for_system(Kind::GatewayError, \"Read failed.\").try_with_attached_provenance(descriptor.clone()).expect(\"fixed legacy Err fixture requires a first attached descriptor\");\nlet result: Result<(), Error> = Err(fixture);".to_string(),
            "&result, &descriptor, None",
        ),
        "error_matches" => (
            format!("use {current}::error::{{Audience, Error, Kind}};"),
            "let error = Error::for_user(Kind::InvalidInput, \"Missing name.\");".to_string(),
            "&error, kind: Kind::InvalidInput, audience: Audience::User, message: \"Missing name.\", classification: None",
        ),
        "classification_matches" => (
            format!("use {current}::error::{{Classification, Origin, OriginCode, OriginNamespace}};"),
            "let namespace = OriginNamespace::try_new(\"example\", Origin::Kernel(\"error\")).expect(\"fixed namespace\");\nlet code = OriginCode::try_new(\"lookup_failed\").expect(\"fixed code\");\nlet pair = Classification::new(namespace.clone(), code.clone());".to_string(),
            "&pair, namespace: &namespace, code: &code",
        ),
        "error_classification_matches" => (
            format!("use {current}::error::{{Error, Kind}};"),
            "let error = Error::for_system(Kind::Unavailable, \"Variable detail\");".to_string(),
            "&error, None",
        ),
        "error_eq" => (
            format!("use {current}::error::{{Error, Kind}};"),
            "let left = Error::for_system(Kind::Unavailable, \"Read failed.\");\nlet right = Error::for_system(Kind::Unavailable, \"Read failed.\");".to_string(),
            "&left, &right",
        ),
        "error_ne" => (
            format!("use {current}::error::{{Error, Kind}};"),
            "let left = Error::for_system(Kind::Unavailable, \"Read failed.\");\nlet right = Error::for_system(Kind::NotFound, \"Read failed.\");".to_string(),
            "&left, &right",
        ),
        "classification_eq" => (
            format!("use {current}::error::{{Classification, Origin, OriginCode, OriginNamespace}};"),
            "let namespace = OriginNamespace::try_new(\"example\", Origin::Kernel(\"error\")).expect(\"fixed namespace\");\nlet code = OriginCode::try_new(\"lookup_failed\").expect(\"fixed code\");\nlet left = Classification::new(namespace.clone(), code.clone());\nlet right = Classification::new(namespace, code);".to_string(),
            "&left, &right",
        ),
        "error_is_user" => (
            format!("use {current}::error::{{Error, Kind}};"),
            "let error = Error::for_user(Kind::InvalidInput, \"Missing name.\");".to_string(),
            "&error, true",
        ),
        "error_is_system" => (
            format!("use {current}::error::{{Error, Kind}};"),
            "let error = Error::for_system(Kind::Unavailable, \"Read failed.\");".to_string(),
            "&error, true",
        ),
        "error_has_classification" => (
            format!("use {current}::error::{{Classification, Error, Kind, Origin, OriginCode, OriginNamespace}};"),
            "let namespace = OriginNamespace::try_new(\"example\", Origin::Kernel(\"error\")).expect(\"fixed namespace\");\nlet code = OriginCode::try_new(\"lookup_failed\").expect(\"fixed code\");\nlet probe = Classification::new(namespace, code);\nlet error = Error::builder().system().kind(Kind::Unavailable).message(\"Read failed.\").classification(probe.clone()).try_build().expect(\"complete valid typed fixture\");".to_string(),
            "&error, &probe, true",
        ),
        "is_ok" => (String::new(), "let result: Result<u8, ()> = Ok(7);".to_string(), "&result"),
        "is_error" => (String::new(), "let result: Result<(), u8> = Err(9);".to_string(), "&result"),
        _ => panic!("unlisted source-generation name {name}"),
    };
    let deprecation = if allow_old && name.starts_with("kernel_error_") {
        "#[allow(deprecated)]\n"
    } else {
        ""
    };
    let import = if qualified {
        String::new()
    } else {
        format!("{deprecation}use {facade}::{name};\n")
    };
    let call = if qualified {
        format!("{facade}::{name}")
    } else {
        name.to_string()
    };
    let strict = if strict { "#![deny(warnings)]\n" } else { "" };
    format!(
        "{strict}{imports}\n{import}{deprecation}fn main() {{\n{setup}\nlet _ = {call}!({arguments}{});\n}}\n",
        ",".repeat(commas)
    )
}

fn observe_positive(name: &str) {
    for profile in ["default", "explicit-assertions", "combined-features"] {
        let source = public_source(name, profile, true, 0, false, true);
        let (path, stdout, stderr) = try_observe(
            profile,
            &format!("positive-{name}"),
            &source,
            "run-pass",
            &[],
        )
        .expect("the actual own-name public positive must build and run in each enabled profile");
        assert!(
            stdout.is_empty(),
            "unexpected program stdout at {}",
            path.display()
        );
        assert!(
            stderr.is_empty(),
            "unexpected program stderr at {}",
            path.display()
        );
    }
}

fn observe_arity(name: &str) {
    let positive = public_source(name, "explicit-assertions", true, 0, false, true);
    try_observe(
        "explicit-assertions",
        &format!("arity-{name}-positive"),
        &positive,
        "check-pass",
        &[],
    )
    .expect("valid corresponding own-name grammar must pass before arity rejection");
    let negative = positive.replace("\n}\n", &format!("\n{name}!();\n}}\n"));
    try_observe(
        "explicit-assertions",
        &format!("arity-{name}-negative"),
        &negative,
        "check-reject",
        &["unexpected end of macro invocation"],
    )
    .expect("missing operands must fail for the intended public macro grammar");
}

fn observe_absence(name: &str, profile: &str) {
    let source = public_source(name, "default", true, 0, false, true);
    try_observe(
        "default",
        &format!("absence-{profile}-{name}-positive"),
        &source,
        "check-pass",
        &[],
    )
    .expect("same source must pass with assertions enabled before feature absence");
    try_observe(
        profile,
        &format!("absence-{name}-negative"),
        &source,
        "check-reject",
        &["E0432", name],
    )
    .expect("the isolated disabled profile must reject this exact public import");
}

fn warning_note(name: &str) -> &'static str {
    match name {
        "kernel_error_eq" => "Use error_outer_eq!",
        "kernel_error_has_message" => "Use error_has_message!",
        "kernel_error_starts_with" => "Use error_starts_with!",
        "kernel_error_contains" => "Use error_contains!",
        "kernel_error_has_no_provenance" => "Migrate explicitly",
        "kernel_error_provenance_eq" => "Migrate explicitly",
        _ => panic!("not an old deprecated public name: {name}"),
    }
}

fn observe_warning(name: &str, deny: bool) {
    for (profile, qualified) in [("default", false), ("explicit-assertions", true)] {
        let mut source = public_source(name, profile, false, 0, qualified, false);
        if deny {
            source.insert_str(0, "#![deny(deprecated)]\n");
        }
        let mode = if deny { "check-reject" } else { "check-pass" };
        let tag = if deny { "deny" } else { "warn" };
        try_observe(
            profile,
            &format!(
                "{tag}-{name}-{}",
                if qualified { "qualified" } else { "named" }
            ),
            &source,
            mode,
            &["deprecated", name, warning_note(name)],
        )
        .expect("the actual unsuppressed public route must obey its selected deprecation policy");
    }
}

fn clean_family_source() -> String {
    let mut source = String::from(
        "#![deny(warnings, deprecated)]\npub use test_framework_oss::assertions;\nfn main() {\n",
    );
    for name in &NAMES[6..] {
        let program = public_source(name, "explicit-assertions", false, 0, false, false);
        let (imports, body) = program
            .split_once("fn main() {\n")
            .expect("own literal main shape");
        let body = body
            .strip_suffix("}\n")
            .expect("own literal main terminator");
        source.push_str(&format!("{{\n{imports}\n{body}\n}}\n"));
    }
    source.push_str("}\n");
    source
}

/// Verifies all thirteen new names, both selectors and the retained assertions
/// namespace under strict warnings/deprecation. Framework API "Features,
/// re-export and hygiene", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. No clean route may inherit an old-name warning.
#[test]
fn canonical_strict_success() {
    let source = clean_family_source();
    let (_, stdout, stderr) = try_observe(
        "explicit-assertions",
        "canonical-strict",
        &source,
        "run-pass",
        &[],
    )
    .expect("every clean public route must compile strictly and run");
    assert!(stdout.is_empty());
    assert!(stderr.is_empty());
}

/// Verifies each public name's own trailing-comma grammar after a valid control.
/// Framework API "Existing macros assessed individually" and "Selected
/// purpose-specific family", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Compiler rejection, rather than caught panic, proves syntax.
#[test]
fn comma_contract_success() {
    for name in NAMES {
        let optional = [
            "kernel_error_eq",
            "kernel_error_provenance_eq",
            "error_outer_eq",
        ]
        .contains(&name)
            || NAMES[10..19].contains(&name);
        let positive = public_source(
            name,
            "explicit-assertions",
            true,
            usize::from(optional),
            false,
            true,
        );
        try_observe(
            "explicit-assertions",
            &format!("comma-{name}-positive"),
            &positive,
            "check-pass",
            &[],
        )
        .expect("the named permitted comma form must pass first");
        let negative = public_source(
            name,
            "explicit-assertions",
            true,
            if optional { 2 } else { 1 },
            false,
            true,
        );
        try_observe(
            "explicit-assertions",
            &format!("comma-{name}-negative"),
            &negative,
            "check-reject",
            &["no rules expected", name],
        )
        .expect("the unsupported extra comma must be the actual rejection cause");
    }
}

/// Returns deterministic assertion-free source setup for real 0.8 type controls.
/// The literal constructs public SDK fixtures with fixed valid namespace/code text.
/// Each caller executes this source independently before its own designated mutation;
/// sharing this literal does not share a compiler result or assertion outcome.
fn typed_positive_source() -> &'static str {
    r##"#![deny(warnings)]
use kernel_oss_current::error::{Audience, Classification, Error, Kind, Origin, OriginCode, OriginNamespace};
use test_framework_oss::{classification_matches, error_has_classification, error_is_user, error_matches, is_error, is_ok};
fn main() {
    let error = Error::for_user(Kind::InvalidInput, "Missing name.");
    let text = String::from("Missing name.");
    error_matches!(&error, kind: Kind::InvalidInput, audience: Audience::User, message: "Missing name.", classification: None);
    error_matches!(&error, kind: Kind::InvalidInput, audience: Audience::User, message: text, classification: None);
    error_matches!(&error, kind: Kind::InvalidInput, audience: Audience::User, message: &text, classification: None);
    assert_eq!(text, "Missing name.");
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error")).expect("fixed namespace");
    let code = OriginCode::try_new("lookup_failed").expect("fixed code");
    let pair = Classification::new(namespace.clone(), code.clone());
    classification_matches!(&pair, namespace: &namespace, code: &code);
    error_is_user!(&error, true);
    error_has_classification!(&error, &pair, false);
    let retained: Result<Box<dyn Fn()>, Error> = Err(error);
    error_matches!(is_error!(&retained), kind: Kind::InvalidInput, audience: Audience::User, message: &text, classification: None);
    let ordinary: Result<Box<dyn Fn() -> u8>, ()> = Ok(Box::new(|| 7));
    let selected = is_ok!(ordinary);
    assert_eq!(selected(), 7);
}
"##
}

/// Verifies supported labels/types, bare None, String borrowing and ordinary payloads.
/// Technical API semantic input SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-PUBLIC-typed_bounds. Role: test. Test size: MD.
/// Expected: the complete real public program compiles and runs quietly; negative
/// compiler causes have their own independently selectable tests below.
#[test]
fn typed_bounds_success() {
    try_observe(
        "explicit-assertions",
        "typed-positive",
        typed_positive_source(),
        "run-pass",
        &[],
    )
    .expect("supported actual types and non-Clone/non-Debug ordinary payloads must pass first");
}

/// Rejects Error value where &Error is required through the real public macro.
/// Case: TFO-PUBLIC-typed_owned_error. Role: test. Test size: MD.
/// Technical API semantic input SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// The matching real 0.8 positive runs first in this test; the only mutation is
/// the designated invalid input. Expected compiler cause: E0308 mismatched types.
#[test]
fn owned_error_reference_type_error() {
    let positive = typed_positive_source();
    try_observe(
        "explicit-assertions",
        "typed-owned-error-positive",
        positive,
        "run-pass",
        &[],
    )
    .expect("this test's matching supported input must pass before its designated negative");
    let negative = positive.replacen("error_matches!(&error,", "error_matches!(error,", 1);
    try_observe(
        "explicit-assertions",
        "typed-owned-error",
        &negative,
        "check-reject",
        &["E0308"],
    )
    .expect("the designated invalid input must reject for its intended compiler cause");
}

/// Rejects audience label in the required kind position through the real public macro.
/// Case: TFO-PUBLIC-typed_label_order. Role: test. Test size: MD.
/// Technical API semantic input SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// The matching real 0.8 positive runs first in this test; the only mutation is
/// the designated invalid input. Expected compiler cause: macro grammar rejects audience.
#[test]
fn kind_audience_label_order_error() {
    let positive = typed_positive_source();
    try_observe(
        "explicit-assertions",
        "typed-label-order-positive",
        positive,
        "run-pass",
        &[],
    )
    .expect("this test's matching supported input must pass before its designated negative");
    let negative = positive.replacen(
        "kind: Kind::InvalidInput",
        "audience: Kind::InvalidInput",
        1,
    );
    try_observe(
        "explicit-assertions",
        "typed-label-order",
        &negative,
        "check-reject",
        &["no rules expected", "audience"],
    )
    .expect("the designated invalid input must reject for its intended compiler cause");
}

/// Rejects Code supplied in the Namespace position through the real public macro.
/// Case: TFO-PUBLIC-typed_namespace. Role: test. Test size: MD.
/// Technical API semantic input SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// The matching real 0.8 positive runs first in this test; the only mutation is
/// the designated invalid input. Expected compiler cause: OriginNamespace versus OriginCode.
#[test]
fn code_in_namespace_position_error() {
    let positive = typed_positive_source();
    try_observe(
        "explicit-assertions",
        "typed-namespace-positive",
        positive,
        "run-pass",
        &[],
    )
    .expect("this test's matching supported input must pass before its designated negative");
    let negative = positive.replace(
        "namespace: &namespace, code: &code",
        "namespace: &code, code: &code",
    );
    try_observe(
        "explicit-assertions",
        "typed-namespace",
        &negative,
        "check-reject",
        &["OriginNamespace", "OriginCode"],
    )
    .expect("the designated invalid input must reject for its intended compiler cause");
}

/// Rejects string supplied instead of expected bool through the real public macro.
/// Case: TFO-PUBLIC-typed_bool. Role: test. Test size: MD.
/// Technical API semantic input SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// The matching real 0.8 positive runs first in this test; the only mutation is
/// the designated invalid input. Expected compiler cause: E0308 bool mismatch.
#[test]
fn nonbool_expected_value_error() {
    let positive = typed_positive_source();
    try_observe(
        "explicit-assertions",
        "typed-bool-positive",
        positive,
        "run-pass",
        &[],
    )
    .expect("this test's matching supported input must pass before its designated negative");
    let negative = positive.replace(
        "error_is_user!(&error, true)",
        "error_is_user!(&error, \"true\")",
    );
    try_observe(
        "explicit-assertions",
        "typed-bool",
        &negative,
        "check-reject",
        &["E0308", "bool"],
    )
    .expect("the designated invalid input must reject for its intended compiler cause");
}

/// Rejects Option supplied instead of &Classification probe through the real public macro.
/// Case: TFO-PUBLIC-typed_probe. Role: test. Test size: MD.
/// Technical API semantic input SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// The matching real 0.8 positive runs first in this test; the only mutation is
/// the designated invalid input. Expected compiler cause: E0308 expected reference / Option<_>.
#[test]
fn option_classification_probe_type_error() {
    let positive = typed_positive_source();
    try_observe(
        "explicit-assertions",
        "typed-probe-positive",
        positive,
        "run-pass",
        &[],
    )
    .expect("this test's matching supported input must pass before its designated negative");
    let negative = positive.replace(
        "error_has_classification!(&error, &pair, false)",
        "error_has_classification!(&error, None, false)",
    );
    try_observe(
        "explicit-assertions",
        "typed-probe",
        &negative,
        "check-reject",
        &["E0308", "Option<_>", "expected reference"],
    )
    .expect("the designated invalid input must reject for its intended compiler cause");
}

/// Rejects a non-Debug Err payload for is_ok!, even when the value is Ok.
/// Case: TFO-PUBLIC-bound_ok_debug. Role: test. Test size: MD.
/// Technical API semantic input SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Expected: the SDK-free Result<(), ()> positive compiles first, then the same
/// selector rejects Result<(), Box<dyn Fn()>> for E0277 / Debug.
#[test]
fn is_ok_requires_err_debug_error() {
    let positive = "#![deny(warnings)]\nfn main() { let value: Result<(), ()> = Ok(()); test_framework_oss::is_ok!(value); }\n";
    try_observe(
        "sdk-free-selectors",
        "bound-ok-positive",
        positive,
        "check-pass",
        &[],
    )
    .expect("valid generic selector bound control");
    let negative = "fn main() { let value: Result<(), Box<dyn Fn()>> = Ok(()); test_framework_oss::is_ok!(value); }\n";
    try_observe(
        "sdk-free-selectors",
        "bound-ok-negative",
        negative,
        "check-reject",
        &["E0277", "Debug"],
    )
    .expect("is_ok retains its real Err Debug requirement");
}

/// Rejects a non-Debug ordinary Ok payload for the inherited outer helper.
/// Case: TFO-PUBLIC-bound_outer_debug. Role: test. Test size: MD.
/// Technical API semantic input SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Expected: the real 0.8 Result<(), Error> Err positive compiles first, then
/// changing only its Ok type to Box<dyn Fn()> rejects for E0277 / Debug.
#[test]
fn outer_helper_requires_ok_debug_error() {
    let positive = "#![deny(warnings)]\nuse kernel_oss_current::error::{Audience, Error, Kind};\nfn main() { let result: Result<(), Error> = Err(Error::for_system(Kind::Unavailable, \"Read failed.\")); test_framework_oss::error_outer_eq!(&result, Kind::Unavailable, Audience::System, \"Read failed.\"); }\n";
    try_observe(
        "explicit-assertions",
        "bound-outer-positive",
        positive,
        "check-pass",
        &[],
    )
    .expect("actual supported outer-input bound control");
    let negative = positive.replace("Result<(), Error>", "Result<Box<dyn Fn()>, Error>");
    try_observe(
        "explicit-assertions",
        "bound-outer-negative",
        &negative,
        "check-reject",
        &["E0277", "Debug"],
    )
    .expect("inherited outer helper still imposes ordinary Ok Debug");
}

/// Verifies real dependency/import renaming, qualified calls and caller collisions.
/// Framework API "Features, re-export and hygiene", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. The intentional renamed macro import is a hygiene control only.
#[test]
fn renamed_shadowing_success() {
    for name in NAMES {
        let source = public_source(name, "renamed", true, 0, true, true);
        try_observe(
            "renamed",
            &format!("renamed-{name}"),
            &source,
            "run-pass",
            &[],
        )
        .expect("each qualified public route must work with real renamed dependencies");
    }
    let source = r##"#![deny(warnings)]
mod core { pub const TOKEN: u8 = 1; }
mod std { pub const TOKEN: u8 = 2; }
type Option = u8;
type Result = u8;
macro_rules! panic { ($($tt:tt)*) => { ::std::process::exit(97) }; }
macro_rules! format { ($($tt:tt)*) => { ::std::process::exit(96) }; }
macro_rules! assert_eq { ($($tt:tt)*) => { ::std::process::exit(95) }; }
use framework_facade::error_matches as inspect_error;
fn main() {
    if ::std::hint::black_box(false) { panic!("mark deliberate collision used"); }
    if ::std::hint::black_box(false) { let _ = format!("mark deliberate collision used"); }
    if ::std::hint::black_box(false) { assert_eq!(1, 1); }
    let _: Option = 3;
    let _: Result = 4;
    let __error = 11;
    let __kind = 13;
    let __message_value = "caller";
    ::core::assert_eq!(core::TOKEN + std::TOKEN, 3);
    let subject = current_sdk::error::Error::for_user(current_sdk::error::Kind::InvalidInput, "Missing name.");
    inspect_error!(&subject, kind: current_sdk::error::Kind::InvalidInput, audience: current_sdk::error::Audience::User, message: "Missing name.", classification: ::core::option::Option::None);
    let old_hook = ::std::panic::take_hook();
    ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
    let failure = ::std::panic::catch_unwind(|| framework_facade::error_matches!(&subject, kind: current_sdk::error::Kind::InvalidInput, audience: current_sdk::error::Audience::User, message: "Different.", classification: ::core::option::Option::None));
    ::std::panic::set_hook(old_hook);
    ::core::assert!(failure.is_err());
    ::core::assert_eq!((__error, __kind, __message_value), (11, 13, "caller"));
}
"##;
    try_observe(
        "renamed",
        "renamed-caller-collisions",
        source,
        "run-pass",
        &[],
    )
    .expect("new public expansion must preserve caller names and hygienic standard paths");
}

/// Verifies successful macros emit no program stdout/stderr after a separate build.
/// Framework API "Diagnostics and failure precedence", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Cargo diagnostics are recorded in different files.
#[test]
fn quiet_runtime_success() {
    let source = clean_family_source();
    let (path, stdout, stderr) = try_observe("default", "quiet-runtime", &source, "run-pass", &[])
        .expect("the independently launched successful consumer must exit normally");
    assert!(stdout.is_empty(), "program stdout at {}", path.display());
    assert!(stderr.is_empty(), "program stderr at {}", path.display());
    assert!(
        path.join("artifacts/quiet-runtime.compile.stderr")
            .is_file()
    );
    assert!(
        path.join("artifacts/quiet-runtime.program.stderr")
            .is_file()
    );
    let readme = include_str!("../README.md");
    let (_, body) = readme
        .split_once("```rust\n")
        .expect("README has a complete Rust example");
    let (program, _) = body
        .split_once("\n```")
        .expect("README example has its closing fence");
    let (_, stdout, stderr) = try_observe("default", "readme-example", program, "run-pass", &[])
        .expect("the exact current README program must compile and run independently");
    assert!(stdout.is_empty() && stderr.is_empty());
}

/// Verifies a child-local hook observes the real assertion invocation file/line.
/// Framework API "Diagnostics and failure precedence", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. The parent test process never changes a global panic hook.
#[test]
fn caller_location_success() {
    let source = r##"#![deny(warnings)]
use kernel_oss_current::error::{Audience, Error, Kind};
use std::sync::{Arc, Mutex};
fn main() {
    let actual = Error::for_user(Kind::InvalidInput, "Observed.");
    let observed = Arc::new(Mutex::new(None));
    let captured = Arc::clone(&observed);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let (Some(location), Ok(mut slot)) = (info.location(), captured.lock()) {
            *slot = Some((location.file().to_string(), location.line()));
        }
    }));
    let expected_line = line!() + 1;
    let failure = std::panic::catch_unwind(|| test_framework_oss::error_matches!(&actual, kind: Kind::InvalidInput, audience: Audience::User, message: "Expected.", classification: None));
    std::panic::set_hook(previous);
    assert!(failure.is_err());
    let slot = observed.lock().expect("child-local observer lock");
    let (file, line) = slot.as_ref().expect("actual assertion hook location");
    assert!(file.ends_with("src/main.rs"), "{file}");
    assert_eq!(*line, expected_line);
}
"##;
    try_observe("default", "caller-location", source, "run-pass", &[])
        .expect("the actual invocation location and child-local hook restoration must hold");
}

/// Verifies filesystem exports without executing filesystem behavior.
/// Framework API "Features, re-export and hygiene", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Filesystem-only and combined are independently resolved.
#[test]
fn filesystem_positive_success() {
    let source = "#![deny(warnings)]\nfn main() { let _: fn() -> std::path::PathBuf = test_framework_oss::nape_filesystem::nape_testing_dir; }\n";
    for profile in ["filesystem-only", "combined-features"] {
        try_observe(profile, "filesystem-item-positive", source, "run-pass", &[])
            .expect("the existing public filesystem function item must remain reachable");
    }
}

/// Verifies both selectors on ordinary non-Clone/non-Debug values without an SDK edge.
/// Framework API "Existing macros assessed individually" and "Features,
/// re-export and hygiene", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Actual setup metadata and normal graph establish SDK absence.
#[test]
fn sdk_free_selectors_success() {
    let source = r##"#![deny(warnings)]
use test_framework_oss::{is_error, is_ok};
fn main() {
    let ok: Result<Box<dyn Fn() -> u8>, ()> = Ok(Box::new(|| 7));
    assert_eq!(is_ok!(&ok)(), 7);
    assert_eq!(is_ok!(ok)(), 7);
    let error: Result<Box<dyn Fn()>, Box<dyn Fn() -> u8>> = Err(Box::new(|| 9));
    assert_eq!(is_error!(&error)(), 9);
    assert_eq!(is_error!(error)(), 9);
}

"##;
    try_observe(
        "sdk-free-selectors",
        "sdk-free-selectors",
        source,
        "run-pass",
        &[],
    )
    .expect("both generic selectors must work in the real SDK-free consumer");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_eq_positive_success() {
    observe_positive("kernel_error_eq");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_eq_arity_error() {
    observe_arity("kernel_error_eq");
}

/// Same source-specific kernel_error_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_eq_no_default_error() {
    observe_absence("kernel_error_eq", "no-default");
}

/// Same source-specific kernel_error_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_eq_filesystem_only_error() {
    observe_absence("kernel_error_eq", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_message_positive_success() {
    observe_positive("kernel_error_has_message");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_message_arity_error() {
    observe_arity("kernel_error_has_message");
}

/// Same source-specific kernel_error_has_message import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_message_no_default_error() {
    observe_absence("kernel_error_has_message", "no-default");
}

/// Same source-specific kernel_error_has_message import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_message_filesystem_only_error() {
    observe_absence("kernel_error_has_message", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_starts_with_positive_success() {
    observe_positive("kernel_error_starts_with");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_starts_with_arity_error() {
    observe_arity("kernel_error_starts_with");
}

/// Same source-specific kernel_error_starts_with import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_starts_with_no_default_error() {
    observe_absence("kernel_error_starts_with", "no-default");
}

/// Same source-specific kernel_error_starts_with import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_starts_with_filesystem_only_error() {
    observe_absence("kernel_error_starts_with", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_contains_positive_success() {
    observe_positive("kernel_error_contains");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_contains_arity_error() {
    observe_arity("kernel_error_contains");
}

/// Same source-specific kernel_error_contains import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_contains_no_default_error() {
    observe_absence("kernel_error_contains", "no-default");
}

/// Same source-specific kernel_error_contains import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_contains_filesystem_only_error() {
    observe_absence("kernel_error_contains", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_no_provenance_positive_success() {
    observe_positive("kernel_error_has_no_provenance");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_no_provenance_arity_error() {
    observe_arity("kernel_error_has_no_provenance");
}

/// Same source-specific kernel_error_has_no_provenance import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_no_provenance_no_default_error() {
    observe_absence("kernel_error_has_no_provenance", "no-default");
}

/// Same source-specific kernel_error_has_no_provenance import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_no_provenance_filesystem_only_error() {
    observe_absence("kernel_error_has_no_provenance", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_provenance_eq_positive_success() {
    observe_positive("kernel_error_provenance_eq");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_provenance_eq_arity_error() {
    observe_arity("kernel_error_provenance_eq");
}

/// Same source-specific kernel_error_provenance_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_provenance_eq_no_default_error() {
    observe_absence("kernel_error_provenance_eq", "no-default");
}

/// Same source-specific kernel_error_provenance_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_provenance_eq_filesystem_only_error() {
    observe_absence("kernel_error_provenance_eq", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_outer_eq_positive_success() {
    observe_positive("error_outer_eq");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_outer_eq_arity_error() {
    observe_arity("error_outer_eq");
}

/// Same source-specific error_outer_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_outer_eq_no_default_error() {
    observe_absence("error_outer_eq", "no-default");
}

/// Same source-specific error_outer_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_outer_eq_filesystem_only_error() {
    observe_absence("error_outer_eq", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_has_message_positive_success() {
    observe_positive("error_has_message");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_has_message_arity_error() {
    observe_arity("error_has_message");
}

/// Same source-specific error_has_message import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_has_message_no_default_error() {
    observe_absence("error_has_message", "no-default");
}

/// Same source-specific error_has_message import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_has_message_filesystem_only_error() {
    observe_absence("error_has_message", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_starts_with_positive_success() {
    observe_positive("error_starts_with");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_starts_with_arity_error() {
    observe_arity("error_starts_with");
}

/// Same source-specific error_starts_with import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_starts_with_no_default_error() {
    observe_absence("error_starts_with", "no-default");
}

/// Same source-specific error_starts_with import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_starts_with_filesystem_only_error() {
    observe_absence("error_starts_with", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_contains_positive_success() {
    observe_positive("error_contains");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_contains_arity_error() {
    observe_arity("error_contains");
}

/// Same source-specific error_contains import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_contains_no_default_error() {
    observe_absence("error_contains", "no-default");
}

/// Same source-specific error_contains import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_contains_filesystem_only_error() {
    observe_absence("error_contains", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_matches_positive_success() {
    observe_positive("error_matches");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_matches_arity_error() {
    observe_arity("error_matches");
}

/// Same source-specific error_matches import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_matches_no_default_error() {
    observe_absence("error_matches", "no-default");
}

/// Same source-specific error_matches import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_matches_filesystem_only_error() {
    observe_absence("error_matches", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn classification_matches_positive_success() {
    observe_positive("classification_matches");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn classification_matches_arity_error() {
    observe_arity("classification_matches");
}

/// Same source-specific classification_matches import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn classification_matches_no_default_error() {
    observe_absence("classification_matches", "no-default");
}

/// Same source-specific classification_matches import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn classification_matches_filesystem_only_error() {
    observe_absence("classification_matches", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_classification_matches_positive_success() {
    observe_positive("error_classification_matches");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_classification_matches_arity_error() {
    observe_arity("error_classification_matches");
}

/// Same source-specific error_classification_matches import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_classification_matches_no_default_error() {
    observe_absence("error_classification_matches", "no-default");
}

/// Same source-specific error_classification_matches import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_classification_matches_filesystem_only_error() {
    observe_absence("error_classification_matches", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_eq_positive_success() {
    observe_positive("error_eq");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_eq_arity_error() {
    observe_arity("error_eq");
}

/// Same source-specific error_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_eq_no_default_error() {
    observe_absence("error_eq", "no-default");
}

/// Same source-specific error_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_eq_filesystem_only_error() {
    observe_absence("error_eq", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_ne_positive_success() {
    observe_positive("error_ne");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_ne_arity_error() {
    observe_arity("error_ne");
}

/// Same source-specific error_ne import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_ne_no_default_error() {
    observe_absence("error_ne", "no-default");
}

/// Same source-specific error_ne import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_ne_filesystem_only_error() {
    observe_absence("error_ne", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn classification_eq_positive_success() {
    observe_positive("classification_eq");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn classification_eq_arity_error() {
    observe_arity("classification_eq");
}

/// Same source-specific classification_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn classification_eq_no_default_error() {
    observe_absence("classification_eq", "no-default");
}

/// Same source-specific classification_eq import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn classification_eq_filesystem_only_error() {
    observe_absence("classification_eq", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_is_user_positive_success() {
    observe_positive("error_is_user");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_is_user_arity_error() {
    observe_arity("error_is_user");
}

/// Same source-specific error_is_user import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_is_user_no_default_error() {
    observe_absence("error_is_user", "no-default");
}

/// Same source-specific error_is_user import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_is_user_filesystem_only_error() {
    observe_absence("error_is_user", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_is_system_positive_success() {
    observe_positive("error_is_system");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_is_system_arity_error() {
    observe_arity("error_is_system");
}

/// Same source-specific error_is_system import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_is_system_no_default_error() {
    observe_absence("error_is_system", "no-default");
}

/// Same source-specific error_is_system import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_is_system_filesystem_only_error() {
    observe_absence("error_is_system", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_has_classification_positive_success() {
    observe_positive("error_has_classification");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_has_classification_arity_error() {
    observe_arity("error_has_classification");
}

/// Same source-specific error_has_classification import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_has_classification_no_default_error() {
    observe_absence("error_has_classification", "no-default");
}

/// Same source-specific error_has_classification import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn error_has_classification_filesystem_only_error() {
    observe_absence("error_has_classification", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn is_ok_positive_success() {
    observe_positive("is_ok");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn is_ok_arity_error() {
    observe_arity("is_ok");
}

/// Same source-specific is_ok import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn is_ok_no_default_error() {
    observe_absence("is_ok", "no-default");
}

/// Same source-specific is_ok import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn is_ok_filesystem_only_error() {
    observe_absence("is_ok", "filesystem-only");
}

/// Own public name imports/invokes with supported grammar through actual package.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn is_error_positive_success() {
    observe_positive("is_error");
}

/// Own public name rejects unsupported arity after corresponding valid positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn is_error_arity_error() {
    observe_arity("is_error");
}

/// Same source-specific is_error import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn is_error_no_default_error() {
    observe_absence("is_error", "no-default");
}

/// Same source-specific is_error import absent after actual assertions-enabled positive.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn is_error_filesystem_only_error() {
    observe_absence("is_error", "filesystem-only");
}

/// Unsuppressed actual public warn control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_eq_warn_success() {
    observe_warning("kernel_error_eq", false);
}

/// Unsuppressed actual public deny control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_eq_deny_error() {
    observe_warning("kernel_error_eq", true);
}

/// Unsuppressed actual public warn control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_message_warn_success() {
    observe_warning("kernel_error_has_message", false);
}

/// Unsuppressed actual public deny control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_message_deny_error() {
    observe_warning("kernel_error_has_message", true);
}

/// Unsuppressed actual public warn control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_starts_with_warn_success() {
    observe_warning("kernel_error_starts_with", false);
}

/// Unsuppressed actual public deny control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_starts_with_deny_error() {
    observe_warning("kernel_error_starts_with", true);
}

/// Unsuppressed actual public warn control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_contains_warn_success() {
    observe_warning("kernel_error_contains", false);
}

/// Unsuppressed actual public deny control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_contains_deny_error() {
    observe_warning("kernel_error_contains", true);
}

/// Unsuppressed actual public warn control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_no_provenance_warn_success() {
    observe_warning("kernel_error_has_no_provenance", false);
}

/// Unsuppressed actual public deny control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_has_no_provenance_deny_error() {
    observe_warning("kernel_error_has_no_provenance", true);
}

/// Unsuppressed actual public warn control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_provenance_eq_warn_success() {
    observe_warning("kernel_error_provenance_eq", false);
}

/// Unsuppressed actual public deny control identifies this deprecated macro and exact replacement or semantic migration; no assumed warning count/site.
/// Uses the Framework API "Features, re-export and hygiene" and its own grammar;
/// deprecation controls also use "Old-name compatibility and deprecation direction".
/// Exact API SHA-256:
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Only actual compiler/program observations establish the outcome.
#[test]
fn kernel_error_provenance_eq_deny_error() {
    observe_warning("kernel_error_provenance_eq", true);
}

/// Verifies exclusive allocation rejects an existing owned run without touching its evidence.
/// Uses the accepted observer lifecycle method and Framework API "Verification
/// obligations", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. No collision is permission to reuse, truncate or delete a tree.
#[test]
fn consumer_run_rejects_existing_run_directory_error() {
    let root = try_fresh_owned_run("collision").expect("allocate a new observer-owned run");
    let profile = root.join("default");
    fs::create_dir_all(profile.join("src")).expect("create owned collision fixture source");
    fs::write(profile.join("src/main.rs"), "sentinel-source").expect("retain collision source");
    fs::write(profile.join("observations.txt"), "sentinel-evidence")
        .expect("retain collision evidence");
    let id = root
        .file_name()
        .expect("allocated run has an ID")
        .to_str()
        .expect("ASCII run ID");
    let error = try_create_owned_run(
        root.parent().expect("allocated run has an owned parent"),
        id,
    )
    .expect_err("exclusive allocation must reject the existing run");
    assert!(error.contains("exclusively allocate run"));
    assert_eq!(
        fs::read_to_string(profile.join("src/main.rs")).expect("source retained"),
        "sentinel-source"
    );
    assert_eq!(
        fs::read_to_string(profile.join("observations.txt")).expect("evidence retained"),
        "sentinel-evidence"
    );
}

/// Verifies two successful variants retain the first exact source/outcome before replacement.
/// Uses the accepted observer lifecycle method and Framework API "Verification
/// obligations", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Independent lock and distinct compiler/program streams remain.
#[test]
fn consumer_run_retains_completed_evidence_success() {
    let root = try_fresh_owned_run("retention").expect("allocate a new owned retention run");
    let first = "fn main() { let result: Result<u8, ()> = Ok(7); assert_eq!(test_framework_oss::is_ok!(result), 7); }\n";
    let second = "fn main() { let result: Result<(), u8> = Err(9); assert_eq!(test_framework_oss::is_error!(result), 9); }\n";
    let (path, stdout, stderr) =
        try_observe_in(&root, "default", "retention-first", first, "run-pass", &[])
            .expect("first real public consumer must compile and run");
    assert!(stdout.is_empty() && stderr.is_empty());
    try_observe_in(
        &root,
        "default",
        "retention-second",
        second,
        "run-pass",
        &[],
    )
    .expect("second variant follows collected first child and retained evidence");
    let log = fs::read_to_string(path.join("observations.txt")).expect("retained observations");
    assert!(log.contains(first));
    assert!(log.contains(second));
    assert!(
        log.find("COMPLETE retention-first")
            .expect("first outcome retained")
            < log
                .find("BEGIN retention-second")
                .expect("second start retained")
    );
    assert_eq!(
        fs::read_to_string(path.join("src/main.rs")).expect("current source"),
        second
    );
    assert!(path.join("Cargo.lock").is_file());
    for case in ["retention-first", "retention-second"] {
        for suffix in [
            "compile.stdout",
            "compile.stderr",
            "program.stdout",
            "program.stderr",
        ] {
            assert!(
                path.join("artifacts")
                    .join(format!("{case}.{suffix}"))
                    .is_file()
            );
        }
    }
    assert!(!path.join("artifacts/profile-incomplete.txt").exists());
}

/// Verifies a real positive-first arity rejection retains exact inputs and its compiler cause.
/// Uses the accepted observer lifecycle method and Framework API "Verification
/// obligations", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Missing setup is never counted as the intended rejection.
#[test]
fn consumer_run_retains_expected_rejection_evidence_success() {
    let root =
        try_fresh_owned_run("expected-rejection").expect("allocate owned compiler-control run");
    let positive = "fn main() { let result: Result<u8, ()> = Ok(7); let _ = test_framework_oss::is_ok!(result); }\n";
    let negative = "fn main() { test_framework_oss::is_ok!(); }\n";
    try_observe_in(
        &root,
        "explicit-assertions",
        "rejection-positive",
        positive,
        "check-pass",
        &[],
    )
    .expect("actual valid public grammar must compile first");
    let (path, _, stderr) = try_observe_in(
        &root,
        "explicit-assertions",
        "rejection-negative",
        negative,
        "check-reject",
        &["unexpected end of macro invocation"],
    )
    .expect("the designated real grammar rejection is an expected outcome");
    assert!(stderr.contains("unexpected end of macro invocation"));
    let log = fs::read_to_string(path.join("observations.txt"))
        .expect("retained expected-rejection evidence");
    assert!(log.contains(positive) && log.contains(negative));
    assert!(log.contains("EXPECTED COMPILER REJECTION rejection-negative"));
    assert!(log.contains("INPUT Cargo.lock") && log.contains("Selected installed tool bin="));
    assert!(
        path.join("artifacts/rejection-negative.compile.stderr")
            .is_file()
    );
    assert!(!path.join("artifacts/profile-incomplete.txt").exists());
}

/// Verifies deterministic setup failure preserves partial progress and launches no child.
/// Uses the accepted observer lifecycle method and Framework API "Verification
/// obligations", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. An owned file at src blocks directory creation without SDK fakery.
#[test]
fn consumer_run_retains_partial_setup_error() {
    let root = try_fresh_owned_run("setup-failure").expect("allocate owned setup-failure run");
    let path = root.join("default");
    fs::create_dir(&path).expect("create owned profile directory");
    fs::write(path.join("src"), "owned-path-conflict")
        .expect("create deterministic setup conflict");
    let error = try_observe_in(
        &root,
        "default",
        "setup-failure",
        "fn main() {}\n",
        "run-pass",
        &[],
    )
    .expect_err("an existing src file must block source-directory setup");
    assert!(error.contains("create profile source directory"));
    assert_eq!(
        fs::read_to_string(path.join("src")).expect("conflicting file retained"),
        "owned-path-conflict"
    );
    let log = fs::read_to_string(path.join("observations.txt")).expect("partial setup evidence");
    assert!(log.contains("BEGIN setup-failure") && log.contains("INCOMPLETE setup-failure"));
    assert!(!log.contains("COMMAND "));
    assert!(!path.join("Cargo.lock").exists());
    assert!(path.join("artifacts/profile-incomplete.txt").is_file());
    let next = try_observe_in(
        &root,
        "default",
        "setup-next-unrun",
        "fn main() {}\n",
        "run-pass",
        &[],
    )
    .expect_err("failed setup blocks dependent source replacement and commands");
    assert!(next.contains("profile blocked before source replacement"));
}

/// Verifies an unexpected real child exit preserves first failure and prevents case advance.
/// Uses the accepted observer lifecycle method and Framework API "Verification
/// obligations", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. No stale executable or intended-negative label can turn it into a pass.
#[test]
fn consumer_run_stops_after_unexpected_command_failure_error() {
    let root = try_fresh_owned_run("command-failure").expect("allocate owned controlled-child run");
    let source = "fn main() { println!(\"owned controlled child\"); std::process::exit(19); }\n";
    let error = try_observe_in(
        &root,
        "default",
        "unexpected-child",
        source,
        "run-pass",
        &[],
    )
    .expect_err("real controlled exit nineteen is unexpected for run-pass");
    assert!(error.contains("unexpected program result") && error.contains("code=19"));
    let path = root.join("default");
    assert_eq!(
        fs::read_to_string(path.join("src/main.rs")).expect("attempted source retained"),
        source
    );
    assert_eq!(
        fs::read_to_string(path.join("artifacts/unexpected-child.program.stdout"))
            .expect("raw child output retained"),
        "owned controlled child\n"
    );
    let next = try_observe_in(
        &root,
        "default",
        "unrun-after-command-failure",
        "fn main() {}\n",
        "run-pass",
        &[],
    )
    .expect_err("the next variant must remain unrun after unexpected failure");
    assert!(next.contains("profile blocked before source replacement"));
    assert!(
        !path
            .join("artifacts/unrun-after-command-failure.compile.stdout")
            .exists()
    );
    assert_eq!(
        fs::read_to_string(path.join("src/main.rs")).expect("source not replaced"),
        source
    );
}

/// Verifies actual observer unwind retains progress, stops/reaps its immediate child,
/// and resumes the identical original payload. Uses the accepted lifecycle method
/// and Framework API "Verification obligations", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. No descendant-termination or hard-abort durability claim is made.
#[test]
fn consumer_run_retains_progress_and_resumes_original_unwind_error() {
    let root = try_fresh_owned_run("unwind").expect("allocate owned unwind run");
    let sleeping = "fn main() { std::thread::sleep(std::time::Duration::from_secs(30)); }\n";
    let (path, executable, _) = try_observe_in(
        &root,
        "default",
        "unwind-build",
        sleeping,
        "build-pass",
        &[],
    )
    .expect("build the controlled ordinary child without running it yet");
    let log = path.join("observations.txt");
    let blocked = path.join("artifacts/profile-incomplete.txt");
    try_append_progress(
        &log,
        "recorded progress before deliberate observer unwind\n",
    )
    .expect("retain actual pre-unwind progress");
    let marker = std::sync::Arc::new(23_u8);
    let transferred = std::sync::Arc::clone(&marker);
    let mut child = None;
    let caught = catch_unwind(AssertUnwindSafe(|| {
        try_with_child_lifecycle::<()>(&log, &blocked, "observer-unwind", &mut child, |owned| {
            let mut command = try_controlled_command(Path::new(&executable), &path)?;
            let stdout = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path.join("artifacts/observer-unwind.program.stdout"))
                .map_err(|e| e.to_string())?;
            let stderr = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path.join("artifacts/observer-unwind.program.stderr"))
                .map_err(|e| e.to_string())?;
            *owned = Some(
                command
                    .stdout(Stdio::from(stdout))
                    .stderr(Stdio::from(stderr))
                    .spawn()
                    .map_err(|e| e.to_string())?,
            );
            try_append_progress(
                &log,
                "owned direct child started before deliberate unwind\n",
            )?;
            std::panic::panic_any(transferred);
        })
    }))
    .expect_err("the lifecycle boundary must resume the original observer unwind");
    let original = caught
        .downcast_ref::<std::sync::Arc<u8>>()
        .expect("original Arc panic payload retained");
    assert!(std::sync::Arc::ptr_eq(original, &marker));
    assert!(
        child.is_none(),
        "the immediate child exit/reap must be collected"
    );
    let text = fs::read_to_string(&log).expect("earlier progress and unwind notes retained");
    assert!(text.contains("recorded progress before deliberate observer unwind"));
    assert!(text.contains("INCOMPLETE observer-unwind") && text.contains("reaped:"));
    assert!(blocked.is_file());
    assert_eq!(
        fs::read_to_string(path.join("src/main.rs")).expect("last actual source retained"),
        sleeping
    );
    assert!(
        try_observe_in(
            &root,
            "default",
            "unrun-after-unwind",
            "fn main() {}\n",
            "run-pass",
            &[]
        )
        .is_err()
    );
}

/// Verifies real recording failure cannot replace a primary failure/payload or
/// credit an otherwise observed success with incomplete evidence; an active
/// owned child also blocks advance. Uses the accepted observer lifecycle method
/// and Framework API "Verification obligations", SHA-256
/// 6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Test size: MD. Source inspection covers unforced OS stop/reap error branches.
#[test]
fn consumer_run_preserves_primary_failure_on_secondary_error_error() {
    let root =
        try_fresh_owned_run("secondary-error").expect("allocate owned recording-failure run");
    let path = root.join("default");
    let artifacts = path.join("artifacts");
    fs::create_dir_all(&artifacts).expect("create owned secondary-error artifacts");
    let log = path.join("observations.txt");
    try_append_progress(&log, "earlier progress retained\n").expect("retain earlier progress");
    fs::rename(&log, artifacts.join("earlier-progress.txt"))
        .expect("retain progress before deterministic I/O conflict");
    fs::create_dir(&log).expect("an owned directory at log path causes a real recording error");
    let blocked = artifacts.join("profile-incomplete.txt");
    let mut child = None;
    let primary =
        try_with_child_lifecycle::<()>(&log, &blocked, "secondary-primary", &mut child, |_| {
            Err("original controlled observer failure".to_string())
        })
        .expect_err("recording failure cannot replace the existing primary failure");
    assert_eq!(primary, "original controlled observer failure");
    let fallback = fs::read_to_string(artifacts.join("secondary-primary.secondary.txt"))
        .expect("secondary recording cause and primary fact retained in existing artifact family");
    assert!(
        fallback.contains("original controlled observer failure")
            && fallback.contains("secondary recording failure")
    );
    assert_eq!(
        fs::read_to_string(artifacts.join("earlier-progress.txt")).expect("earlier bytes retained"),
        "earlier progress retained\n"
    );

    let marker_root =
        try_fresh_owned_run("marker-write-failure").expect("allocate an owned marker-I/O control");
    let marker_profile = marker_root.join("default");
    let marker_artifacts = marker_profile.join("artifacts");
    fs::create_dir_all(&marker_artifacts).expect("create owned marker-control artifacts");
    fs::create_dir(marker_profile.join("src")).expect("create owned sentinel source directory");
    fs::write(
        marker_profile.join("src/main.rs"),
        "sentinel-before-marker-failure",
    )
    .expect("retain source before the secondary marker write fails");
    let marker_log = marker_profile.join("observations.txt");
    try_append_progress(&marker_log, "marker-write control begins\n")
        .expect("record the control before the intentional I/O error");
    let parent_file = marker_artifacts.join("marker-parent-is-a-file");
    fs::write(&parent_file, "retained marker conflict")
        .expect("create real marker-parent I/O conflict");
    let unavailable_marker = parent_file.join("profile-incomplete.txt");
    let mut child = None;
    let primary = try_with_child_lifecycle::<()>(
        &marker_log,
        &unavailable_marker,
        "marker-write-control",
        &mut child,
        |_| Err("original failure before marker I/O".to_string()),
    )
    .expect_err("the real secondary marker write must not replace the original failure");
    assert_eq!(primary, "original failure before marker I/O");
    assert!(!unavailable_marker.exists());
    let next = try_observe_in(
        &marker_root,
        "default",
        "unrun-after-marker-io",
        "fn main() {}\n",
        "run-pass",
        &[],
    )
    .expect_err("memory must block advance even without any usable disk marker");
    assert!(next.contains("original failure before marker I/O"));
    assert_eq!(
        fs::read_to_string(marker_profile.join("src/main.rs")).expect("source retained"),
        "sentinel-before-marker-failure"
    );
    assert!(
        !marker_artifacts
            .join("unrun-after-marker-io.compile.stdout")
            .exists()
    );

    let success_root = try_fresh_owned_run("secondary-success")
        .expect("allocate separate owned successful-result control");
    let (success_path, executable, _) = try_observe_in(
        &success_root,
        "default",
        "secondary-success-build",
        "fn main() {}\n",
        "build-pass",
        &[],
    )
    .expect("build the ordinary successful child first");
    let success_log = success_path.join("observations.txt");
    let success_artifacts = success_path.join("artifacts");
    let success_blocked = success_artifacts.join("profile-incomplete.txt");
    let observed = std::cell::Cell::new(false);
    let mut child = None;
    let error = try_with_child_lifecycle(
        &success_log,
        &success_blocked,
        "secondary-after-success",
        &mut child,
        |owned| {
            let mut command = try_controlled_command(Path::new(&executable), &success_path)?;
            let outcome = try_run_command(
                owned,
                &mut command,
                &success_log,
                &success_artifacts,
                "secondary-after-success",
                "program",
            )?;
            observed.set(outcome.0 == 0);
            fs::rename(
                &success_log,
                success_artifacts.join("retained-success-progress.txt"),
            )
            .map_err(|e| e.to_string())?;
            fs::create_dir(&success_log).map_err(|e| e.to_string())?;
            Ok(outcome)
        },
    )
    .expect_err("observed success with failed required evidence is an incomplete verification");
    assert!(observed.get() && child.is_none());
    assert!(
        error.contains("observed result (0,")
            && error.contains("required terminal evidence failed")
    );
    assert!(success_blocked.is_file());

    let active_root =
        try_fresh_owned_run("secondary-active").expect("allocate owned direct-child entry control");
    let (active_path, executable, _) = try_observe_in(
        &active_root,
        "default",
        "secondary-active-build",
        "fn main() { std::thread::sleep(std::time::Duration::from_secs(30)); }\n",
        "build-pass",
        &[],
    )
    .expect("build controlled active-child fixture");
    let mut command = try_controlled_command(Path::new(&executable), &active_path)
        .expect("selected actual child command");
    let mut active = Some(
        command
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start owned immediate child"),
    );
    let advanced = std::cell::Cell::new(false);
    let error = try_with_child_lifecycle(
        &active_path.join("observations.txt"),
        &active_path.join("artifacts/profile-incomplete.txt"),
        "active-before-entry",
        &mut active,
        |_| {
            advanced.set(true);
            Ok(())
        },
    )
    .expect_err("an active/unknown child must block the next operation before it starts");
    assert!(!advanced.get() && active.is_none());
    assert!(error.contains("direct child active/unknown"));
    assert!(
        active_path
            .join("artifacts/profile-incomplete.txt")
            .is_file()
    );
}
