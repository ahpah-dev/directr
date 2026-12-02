use crate::connect::home_dir;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MODEL_REPO: &str = "Ekam/Libra-TTS";
pub const MODEL_URL: &str = "https://huggingface.co/Ekam/Libra-TTS";
pub const PKG_SPEC_ONNX: &str =
    "libra-tts[onnx] @ https://github.com/ekambrar100/Libra-TTS/archive/refs/heads/main.zip";
pub const PKG_SPEC_BASE: &str =
    "libra-tts @ https://github.com/ekambrar100/Libra-TTS/archive/refs/heads/main.zip";
pub const PKG_SPEC_CUDA: &str =
    "libra-tts[cuda] @ https://github.com/ekambrar100/Libra-TTS/archive/refs/heads/main.zip";

pub const VOICES: &[&str] = &["nina", "sofia", "aliya", "maya", "omar", "jon", "bob", "sam"];

pub const STYLES: &[&str] = &[
    "documentary",
    "warm",
    "cheerful",
    "excited",
    "sad",
    "frightened",
    "calm",
    "serious",
    "wry",
    "tender",
    "whispering",
    "dramatic",
];

pub const PACES: &[&str] = &["normal", "slow", "fast"];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TtsBackend {
    Onnx,
    Cuda,
    AppleMlx,
}

impl TtsBackend {
    pub fn default_for_host() -> Self {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            Self::AppleMlx
        }
        #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
        {
            Self::Onnx
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Onnx => "ONNX (CPU, fast & lightweight)",
            Self::Cuda => "CUDA (NVIDIA GPU PyTorch)",
            Self::AppleMlx => "MLX (Apple Silicon GPU)",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TtsJob {
    pub text: String,
    pub out: String,
    pub voice: String,
    pub style: String,
    pub pace: String,
}

#[derive(Clone, Debug)]
pub struct TtsResult {
    pub path: PathBuf,
    pub duration_secs: f32,
}

const RUNNER_PY: &str = r#"import argparse
import json
import os
import sys

def clean_pace(p):
    if not p or p == "normal":
        return None
    return p

def main():
    parser = argparse.ArgumentParser(description="Directr Libra-TTS runner")
    parser.add_argument("--warmup", action="store_true")
    parser.add_argument("--batch", type=str, default=None)
    parser.add_argument("--text", type=str, default=None)
    parser.add_argument("--out", type=str, default=None)
    parser.add_argument("--voice", type=str, default="nina")
    parser.add_argument("--style", type=str, default="documentary")
    parser.add_argument("--pace", type=str, default="normal")
    args = parser.parse_args()

    from libra_tts import LibraTTS

    print("Loading Ekam/Libra-TTS model...", flush=True)
    tts = LibraTTS()

    if args.warmup:
        print("LIBRA_TTS_READY", flush=True)
        return

    if args.batch:
        with open(args.batch, "r", encoding="utf-8") as f:
            jobs = json.load(f)
        total = len(jobs)
        for idx, job in enumerate(jobs, start=1):
            text = (job.get("text") or "").strip()
            out_path = job["out"]
            voice = job.get("voice") or "nina"
            style = job.get("style") or "documentary"
            pace = clean_pace(job.get("pace"))
            if not text:
                continue
            os.makedirs(os.path.dirname(os.path.abspath(out_path)), exist_ok=True)
            print(f"Synthesizing {idx}/{total} ({voice}, {style})...", flush=True)
            audio = tts.synthesize(text, voice=voice, style=style, pace=pace)
            tts.save(out_path, audio)
            print(f"SAVED {out_path}", flush=True)
        print("DONE", flush=True)
        return

    if not args.text or not args.out:
        print("Missing --text or --out", file=sys.stderr)
        sys.exit(2)

    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    print(f"Synthesizing ({args.voice}, {args.style})...", flush=True)
    audio = tts.synthesize(
        args.text,
        voice=args.voice,
        style=args.style,
        pace=clean_pace(args.pace),
    )
    tts.save(args.out, audio)
    print(f"SAVED {args.out}", flush=True)

if __name__ == "__main__":
    main()
"#;

pub fn base_dir() -> PathBuf {
    home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".directr")
}

pub fn venv_dir() -> PathBuf {
    base_dir().join("libra-tts-venv")
}

pub fn venv_python() -> PathBuf {
    if cfg!(windows) {
        venv_dir().join("Scripts").join("python.exe")
    } else {
        venv_dir().join("bin").join("python")
    }
}

pub fn audio_dir() -> PathBuf {
    base_dir().join("tts_audio")
}

pub fn runner_script_path() -> PathBuf {
    base_dir().join("libra_tts_runner.py")
}

fn marker_path() -> PathBuf {
    venv_dir().join(".libra_tts_ready")
}

/// Fast synchronous check suitable for per-frame UI rendering.
pub fn is_installed_fast() -> bool {
    venv_python().is_file() && marker_path().is_file()
}

/// Verifies that the managed virtualenv exists and `import libra_tts` succeeds.
pub fn verify_installed() -> bool {
    let py = venv_python();
    if !py.is_file() {
        return false;
    }
    let out = python_command(&py)
        .args(["-c", "import libra_tts; print('ok')"])
        .output();
    match out {
        Ok(o) if o.status.success() => {
            let _ = std::fs::write(marker_path(), "ok\n");
            true
        }
        _ => false,
    }
}

pub fn write_runner_script() -> Result<PathBuf, String> {
    let path = runner_script_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create dir failed: {e}"))?;
    }
    std::fs::write(&path, RUNNER_PY).map_err(|e| format!("write runner failed: {e}"))?;
    Ok(path)
}

pub fn make_output_wav_path(stem: &str) -> Result<PathBuf, String> {
    let dir = audio_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create tts_audio dir failed: {e}"))?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let clean: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .take(28)
        .collect();
    let clean = clean.trim_matches('_');
    let name = if clean.is_empty() {
        format!("voice_{ts}.wav")
    } else {
        format!("voice_{clean}_{ts}.wav")
    };
    Ok(dir.join(name))
}

pub fn wav_duration(path: &Path) -> Result<f32, String> {
    let reader =
        hound::WavReader::open(path).map_err(|e| format!("open wav {}: {e}", path.display()))?;
    let spec = reader.spec();
    let rate = spec.sample_rate.max(1) as f32;
    let secs = reader.duration() as f32 / rate;
    Ok(secs.max(0.1))
}

fn find_uv() -> Option<PathBuf> {
    let candidates = if cfg!(windows) {
        let mut v = vec![PathBuf::from("uv.exe"), PathBuf::from("uv")];
        if let Some(h) = home_dir() {
            v.push(h.join(".local").join("bin").join("uv.exe"));
            v.push(h.join(".cargo").join("bin").join("uv.exe"));
        }
        v
    } else {
        let mut v = vec![PathBuf::from("uv")];
        if let Some(h) = home_dir() {
            v.push(h.join(".local").join("bin").join("uv"));
            v.push(h.join(".cargo").join("bin").join("uv"));
        }
        v
    };

    for c in candidates {
        let ok = Command::new(&c)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Some(c);
        }
    }
    None
}

fn find_system_python() -> Option<String> {
    let candidates = if cfg!(windows) {
        vec!["python", "python3", "py"]
    } else {
        vec!["python3", "python"]
    };
    for c in candidates {
        let ok = Command::new(c)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Some(c.to_string());
        }
    }
    None
}

fn python_command(py: &Path) -> Command {
    let mut cmd = Command::new(py);
    cmd.env("PYTHONUTF8", "1");
    cmd.env("PYTHONIOENCODING", "utf-8");
    cmd.env("HF_HUB_DISABLE_TELEMETRY", "1");
    cmd.env("HF_HUB_DISABLE_SYMLINKS_WARNING", "1");
    cmd
}

fn run_streaming(mut cmd: Command, on_log: &mut impl FnMut(&str)) -> Result<(), String> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("failed to spawn command: {e}"))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let (tx, rx) = std::sync::mpsc::channel::<String>();
    if let Some(out) = stdout {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(out);
            for line in reader.lines().map_while(Result::ok) {
                let t = line.trim().to_string();
                if !t.is_empty() {
                    let _ = tx.send(t);
                }
            }
        });
    }
    if let Some(err) = stderr {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(err);
            for line in reader.lines().map_while(Result::ok) {
                let t = line.trim().to_string();
                if !t.is_empty() {
                    let _ = tx.send(t);
                }
            }
        });
    }
    drop(tx);

    let mut tail = Vec::new();
    for line in rx {
        on_log(&line);
        tail.push(line);
        if tail.len() > 24 {
            tail.remove(0);
        }
    }

    let status = child.wait().map_err(|e| format!("wait failed: {e}"))?;
    if !status.success() {
        let snippet = tail.join("\n");
        return Err(format!("command failed (exit {}):\n{}", status, snippet));
    }
    Ok(())
}

/// Automatically installs Ekam/Libra-TTS into `~/.directr/libra-tts-venv`,
/// creates the runner script, and warms up the Hugging Face model checkpoint.
pub fn install_with_progress(
    backend: TtsBackend,
    mut on_log: impl FnMut(&str),
) -> Result<PathBuf, String> {
    let dir = base_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let venv = venv_dir();
    let _ = std::fs::remove_file(marker_path());

    on_log(&format!("Preparing managed environment at {}", venv.display()));

    if let Some(uv) = find_uv() {
        on_log(&format!("Found uv ({}); creating Python 3.12 virtualenv...", uv.display()));
        let mut venv_cmd = Command::new(&uv);
        venv_cmd.args([
            "venv",
            &venv.to_string_lossy(),
            "--python",
            "3.12",
            "--clear",
        ]);
        if let Err(e) = run_streaming(venv_cmd, &mut on_log) {
            on_log(&format!("Python 3.12 venv failed ({e}); retrying with default Python..."));
            let mut fallback = Command::new(&uv);
            fallback.args(["venv", &venv.to_string_lossy(), "--clear"]);
            run_streaming(fallback, &mut on_log)?;
        }

        let py = venv_python();
        let py_str = py.to_string_lossy().to_string();

        if backend == TtsBackend::Cuda {
            on_log("Installing PyTorch CUDA 12.6 runtime...");
            let mut torch_cmd = Command::new(&uv);
            torch_cmd.args([
                "pip",
                "install",
                "--python",
                &py_str,
                "torch",
                "--index-url",
                "https://download.pytorch.org/whl/cu126",
            ]);
            run_streaming(torch_cmd, &mut on_log)?;
        }

        let pkg = match backend {
            TtsBackend::Onnx => PKG_SPEC_ONNX,
            TtsBackend::Cuda => PKG_SPEC_CUDA,
            TtsBackend::AppleMlx => PKG_SPEC_BASE,
        };
        on_log(&format!("Installing {pkg} ..."));
        let mut pip_cmd = Command::new(&uv);
        pip_cmd.args(["pip", "install", "--python", &py_str, pkg]);
        run_streaming(pip_cmd, &mut on_log)?;
    } else if let Some(sys_py) = find_system_python() {
        on_log(&format!("uv not found; using {sys_py} -m venv ..."));
        let mut venv_cmd = Command::new(&sys_py);
        venv_cmd.args(["-m", "venv", &venv.to_string_lossy()]);
        run_streaming(venv_cmd, &mut on_log)?;

        let py = venv_python();
        if backend == TtsBackend::Cuda {
            on_log("Installing PyTorch CUDA 12.6 runtime...");
            let mut torch_cmd = python_command(&py);
            torch_cmd.args([
                "-m",
                "pip",
                "install",
                "torch",
                "--index-url",
                "https://download.pytorch.org/whl/cu126",
            ]);
            run_streaming(torch_cmd, &mut on_log)?;
        }

        let pkg = match backend {
            TtsBackend::Onnx => PKG_SPEC_ONNX,
            TtsBackend::Cuda => PKG_SPEC_CUDA,
            TtsBackend::AppleMlx => PKG_SPEC_BASE,
        };
        on_log(&format!("Installing {pkg} ..."));
        let mut pip_cmd = python_command(&py);
        pip_cmd.args(["-m", "pip", "install", "--upgrade", "pip", pkg]);
        run_streaming(pip_cmd, &mut on_log)?;
    } else {
        return Err(
            "Neither `uv` nor Python 3.10+ was found on PATH. Install Python or uv and retry."
                .into(),
        );
    }

    let runner = write_runner_script()?;
    let py = venv_python();

    on_log("Downloading & warming up Ekam/Libra-TTS checkpoint from Hugging Face...");
    let mut warm_cmd = python_command(&py);
    warm_cmd.arg(&runner).arg("--warmup");
    run_streaming(warm_cmd, &mut on_log)?;

    std::fs::write(marker_path(), "ok\n")
        .map_err(|e| format!("failed to write ready marker: {e}"))?;
    on_log("Libra-TTS is installed and ready.");
    Ok(venv)
}

/// Synthesizes a single speech clip into `out_path` using Ekam/Libra-TTS.
/// Automatically installs Libra-TTS first if `auto_install` is true.
pub fn synthesize_to_wav(
    text: &str,
    out_path: &Path,
    voice: &str,
    style: &str,
    pace: &str,
    auto_install: bool,
    mut on_log: impl FnMut(&str),
) -> Result<TtsResult, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("TTS text is empty".into());
    }

    if !verify_installed() {
        if auto_install {
            on_log("Libra-TTS not installed yet; running auto-install...");
            install_with_progress(TtsBackend::default_for_host(), &mut on_log)?;
        } else {
            return Err("Libra-TTS is not installed. Run auto-install first.".into());
        }
    }

    let runner = write_runner_script()?;
    let py = venv_python();
    let voice = if VOICES.contains(&voice) { voice } else { "nina" };
    let style = if STYLES.contains(&style) { style } else { "documentary" };
    let pace = if PACES.contains(&pace) { pace } else { "normal" };

    let mut cmd = python_command(&py);
    cmd.arg(&runner)
        .args(["--text", trimmed])
        .arg("--out")
        .arg(out_path)
        .args(["--voice", voice, "--style", style, "--pace", pace]);
    run_streaming(cmd, &mut on_log)?;

    let duration_secs = wav_duration(out_path)?;
    Ok(TtsResult {
        path: out_path.to_path_buf(),
        duration_secs,
    })
}

/// Synthesizes multiple clips in a single Python/model process to avoid reloading weights.
pub fn synthesize_batch(
    jobs: &[TtsJob],
    auto_install: bool,
    mut on_log: impl FnMut(&str),
) -> Result<Vec<TtsResult>, String> {
    if jobs.is_empty() {
        return Ok(vec![]);
    }

    if !verify_installed() {
        if auto_install {
            on_log("Libra-TTS not installed yet; running auto-install...");
            install_with_progress(TtsBackend::default_for_host(), &mut on_log)?;
        } else {
            return Err("Libra-TTS is not installed. Run auto-install first.".into());
        }
    }

    let runner = write_runner_script()?;
    let py = venv_python();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let manifest_path = base_dir().join(format!("tts_batch_{ts}.json"));
    let json = serde_json::to_string_pretty(jobs).map_err(|e| format!("serialize jobs: {e}"))?;
    std::fs::write(&manifest_path, json).map_err(|e| format!("write batch manifest: {e}"))?;

    let mut cmd = python_command(&py);
    cmd.arg(&runner).arg("--batch").arg(&manifest_path);
    let res = run_streaming(cmd, &mut on_log);
    let _ = std::fs::remove_file(&manifest_path);
    res?;

    let mut results = Vec::with_capacity(jobs.len());
    for job in jobs {
        let p = PathBuf::from(&job.out);
        let dur = wav_duration(&p)?;
        results.push(TtsResult {
            path: p,
            duration_secs: dur,
        });
    }
    Ok(results)
}
