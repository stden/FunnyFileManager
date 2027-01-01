//! Report local model manifests and weight files without reading the weights.
use crate::mcp_clients::Host;
use std::{
    collections::BTreeSet,
    io,
    path::{Path, PathBuf},
};

const ROOTS: &[(&str, &str)] = &[
    ("Ollama", ".ollama/models/manifests"),
    ("LM Studio", ".lmstudio/models"),
    ("LM Studio", ".cache/lm-studio/models"),
    ("Hugging Face", ".cache/huggingface/hub"),
    ("llama.cpp", ".cache/llama.cpp"),
    ("GPT4All", "AppData/Local/nomic.ai/GPT4All"),
    ("GPT4All", ".local/share/nomic.ai/GPT4All"),
    ("Jan", ".jan/models"),
];

#[derive(Default)]
struct Inventory {
    entries: BTreeSet<String>,
    visited: usize,
    skipped: usize,
}

pub(super) fn inventory(host: &Host) -> Vec<String> {
    let mut results = Inventory::default();
    if let Some(home) = &host.home {
        for &(name, relative) in ROOTS {
            results.scan(name, &home.join(relative));
        }
        results.custom();
    }
    let mut lines = vec![format!(
        "Local model files and manifests: {}",
        results.entries.len()
    )];
    lines.extend(results.entries);
    if results.skipped > 0 || results.visited >= 10000 {
        lines.push(format!(
            "Partial inventory: {} entries skipped or inaccessible, limit 10000",
            results.skipped
        ));
    }
    lines.push("Set FFM_LLM_DIRS to include other model folders.".to_owned());
    lines
}

impl Inventory {
    fn custom(&mut self) {
        for (key, name, tail) in [
            ("OLLAMA_MODELS", "Ollama", "manifests"),
            ("HF_HOME", "Hugging Face", "hub"),
            ("HF_HUB_CACHE", "Hugging Face", ""),
        ] {
            if let Some(root) = std::env::var_os(key) {
                self.scan(name, &PathBuf::from(root).join(tail));
            }
        }
        if let Some(paths) = std::env::var_os("FFM_LLM_DIRS") {
            for path in std::env::split_paths(&paths).take(16) {
                self.scan("Custom", &path);
            }
        }
    }

    fn scan(&mut self, source: &str, root: &Path) {
        self.scan_with(source, root, fs_entries);
    }

    fn scan_with(
        &mut self,
        source: &str,
        root: &Path,
        mut list: impl FnMut(&Path) -> io::Result<Vec<io::Result<PathBuf>>>,
    ) {
        if !root.is_absolute() || !root.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return;
        }
        let mut pending = vec![(root.to_path_buf(), 0)];
        while let Some((dir, depth)) = pending.pop() {
            let Ok(entries) = list(&dir) else {
                self.skipped += 1;
                continue;
            };
            self.visit(entries, source, root, depth, &mut pending);
        }
    }

    fn visit(
        &mut self,
        entries: Vec<io::Result<PathBuf>>,
        source: &str,
        root: &Path,
        depth: u8,
        pending: &mut Vec<(PathBuf, u8)>,
    ) {
        for entry in entries {
            if self.visited >= 10000 {
                return;
            }
            self.visited += 1;
            let Ok(path) = entry else {
                self.skipped += 1;
                continue;
            };
            let Ok(meta) = path.symlink_metadata() else {
                self.skipped += 1;
                continue;
            };
            if meta.is_dir() && depth < 8 {
                pending.push((path, depth + 1));
            } else if meta.is_file() {
                self.record(source, root, &path);
            } else {
                self.skipped += 1;
            }
        }
    }
    fn record(&mut self, source: &str, root: &Path, path: &Path) {
        let relative = path.strip_prefix(root).unwrap_or(path);
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let model = match source {
            "Ollama" => relative,
            "Hugging Face" if path.ends_with("refs/main") => {
                let Some(repo) = relative.ancestors().find(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("models--"))
                }) else {
                    return;
                };
                repo
            }
            _ if matches!(extension.as_str(), "gguf" | "safetensors" | "ggml" | "onnx") => relative,
            _ => return,
        };
        self.entries
            .insert(format!("  {source:<14} {}", model.display()));
    }
}

#[cfg(test)]
mod tests;

fn fs_entries(dir: &Path) -> io::Result<Vec<io::Result<PathBuf>>> {
    Ok(dir
        .read_dir()?
        .map(|entry| entry.map(|item| item.path()))
        .collect())
}
