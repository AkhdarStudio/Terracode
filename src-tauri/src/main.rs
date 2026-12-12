use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::thread;

use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;

static NEXT_TERMINAL_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
struct AppState {
    workspace: Mutex<Option<PathBuf>>,
    terminals: Mutex<HashMap<String, TerminalSession>>,
}

struct TerminalSession {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WorkspaceInfo {
    root: String,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FileEntry {
    path: String,
    name: String,
    is_directory: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchMatch {
    path: String,
    line_number: usize,
    line: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TerminalOutput {
    session_id: String,
    data: Vec<u8>,
}

#[tauri::command]
fn open_folder(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<WorkspaceInfo>, String> {
    let Some(selected) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let path = selected
        .into_path()
        .map_err(|error| format!("Could not open the selected folder: {error}"))?;
    let root = path
        .canonicalize()
        .map_err(|error| format!("Could not access the selected folder: {error}"))?;
    if !root.is_dir() {
        return Err("The selected workspace is not a folder.".into());
    }
    let name = root
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.display().to_string());
    *state
        .workspace
        .lock()
        .map_err(|_| "Workspace state is unavailable.".to_owned())? = Some(root.clone());
    Ok(Some(WorkspaceInfo {
        root: root.to_string_lossy().into_owned(),
        name,
    }))
}

#[tauri::command]
fn read_dir_lazy(
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<Vec<FileEntry>, String> {
    let root = workspace_root(&state)?;
    let directory = resolve_existing(&root, path.as_deref().unwrap_or(""))?;
    if !directory.is_dir() {
        return Err("The requested path is not a folder.".into());
    }

    let mut entries = Vec::new();
    for entry in fs::read_dir(&directory).map_err(|error| error.to_string())? {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };
        let relative = entry
            .path()
            .strip_prefix(&root)
            .map_err(|error| error.to_string())?
            .to_string_lossy()
            .into_owned();
        entries.push(FileEntry {
            path: relative,
            name: entry.file_name().to_string_lossy().into_owned(),
            is_directory: file_type.is_dir(),
        });
    }
    entries.sort_by(|left, right| {
        right
            .is_directory
            .cmp(&left.is_directory)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    Ok(entries)
}

#[tauri::command]
fn read_file(state: State<'_, AppState>, path: String) -> Result<String, String> {
    let root = workspace_root(&state)?;
    let file = resolve_existing(&root, &path)?;
    if !file.is_file() {
        return Err("The selected path is not a file.".into());
    }
    fs::read_to_string(file).map_err(|error| format!("Could not read file: {error}"))
}

#[tauri::command]
fn write_file(state: State<'_, AppState>, path: String, content: String) -> Result<(), String> {
    let root = workspace_root(&state)?;
    let file = resolve_existing(&root, &path)?;
    if !file.is_file() {
        return Err("The selected path is not a file.".into());
    }
    fs::write(file, content).map_err(|error| format!("Could not save file: {error}"))
}

#[tauri::command]
fn create_file(
    state: State<'_, AppState>,
    path: String,
    content: Option<String>,
) -> Result<(), String> {
    let root = workspace_root(&state)?;
    let relative = validated_relative_path(&path)?;
    let file_name = relative
        .file_name()
        .ok_or_else(|| "Choose a file name.".to_owned())?;
    let parent = relative.parent().unwrap_or_else(|| Path::new(""));
    let parent = resolve_existing(&root, &parent.to_string_lossy())?;
    if !parent.is_dir() {
        return Err("The destination folder does not exist.".into());
    }
    let destination = parent.join(file_name);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)
        .map_err(|error| format!("Could not create file: {error}"))?;
    if let Some(content) = content {
        file.write_all(content.as_bytes())
            .map_err(|error| format!("Could not write new file: {error}"))?;
    }
    Ok(())
}

#[tauri::command]
fn search_workspace(state: State<'_, AppState>, query: String) -> Result<Vec<SearchMatch>, String> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let root = workspace_root(&state)?;
    let mut results = Vec::new();
    search_directory(&root, &root, &query, &mut results)?;
    Ok(results)
}

#[tauri::command]
fn start_terminal(
    app: AppHandle,
    state: State<'_, AppState>,
    columns: Option<u16>,
    rows: Option<u16>,
) -> Result<String, String> {
    let root = workspace_root(&state)?;
    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: rows.unwrap_or(24).max(1),
            cols: columns.unwrap_or(80).max(1),
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|error| format!("Could not start terminal: {error}"))?;

    #[cfg(target_os = "windows")]
    let shell = std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".into());
    #[cfg(not(target_os = "windows"))]
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());

    let mut command = CommandBuilder::new(shell);
    command.cwd(root);
    #[cfg(not(target_os = "windows"))]
    command.arg("-i");

    let child = pair
        .slave
        .spawn_command(command)
        .map_err(|error| format!("Could not launch the shell: {error}"))?;
    let reader = pair
        .master
        .try_clone_reader()
        .map_err(|error| format!("Could not connect to terminal output: {error}"))?;
    let writer = pair
        .master
        .take_writer()
        .map_err(|error| format!("Could not connect to terminal input: {error}"))?;
    let id = format!(
        "terminal-{}",
        NEXT_TERMINAL_ID.fetch_add(1, Ordering::Relaxed)
    );
    let session = TerminalSession {
        master: pair.master,
        writer,
        child,
    };
    state
        .terminals
        .lock()
        .map_err(|_| "Terminal state is unavailable.".to_owned())?
        .insert(id.clone(), session);

    let output_app = app.clone();
    let output_id = id.clone();
    thread::spawn(move || {
        let mut reader = reader;
        let mut buffer = [0_u8; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(length) => {
                    if output_app
                        .emit(
                            "terminal-output",
                            TerminalOutput {
                                session_id: output_id.clone(),
                                data: buffer[..length].to_vec(),
                            },
                        )
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
    });
    Ok(id)
}

#[tauri::command]
fn write_terminal(
    state: State<'_, AppState>,
    session_id: String,
    data: Vec<u8>,
) -> Result<(), String> {
    let mut terminals = state
        .terminals
        .lock()
        .map_err(|_| "Terminal state is unavailable.".to_owned())?;
    let session = terminals
        .get_mut(&session_id)
        .ok_or_else(|| "Terminal session is closed.".to_owned())?;
    session
        .writer
        .write_all(&data)
        .map_err(|error| format!("Could not send terminal input: {error}"))
}

#[tauri::command]
fn resize_terminal(
    state: State<'_, AppState>,
    session_id: String,
    columns: u16,
    rows: u16,
) -> Result<(), String> {
    let terminals = state
        .terminals
        .lock()
        .map_err(|_| "Terminal state is unavailable.".to_owned())?;
    let session = terminals
        .get(&session_id)
        .ok_or_else(|| "Terminal session is closed.".to_owned())?;
    session
        .master
        .resize(PtySize {
            rows: rows.max(1),
            cols: columns.max(1),
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|error| format!("Could not resize terminal: {error}"))
}

#[tauri::command]
fn close_terminal(state: State<'_, AppState>, session_id: String) -> Result<(), String> {
    if let Some(mut session) = state
        .terminals
        .lock()
        .map_err(|_| "Terminal state is unavailable.".to_owned())?
        .remove(&session_id)
    {
        let _ = session.child.kill();
        let _ = session.child.wait();
    }
    Ok(())
}

fn workspace_root(state: &AppState) -> Result<PathBuf, String> {
    state
        .workspace
        .lock()
        .map_err(|_| "Workspace state is unavailable.".to_owned())?
        .clone()
        .ok_or_else(|| "Open a workspace folder first.".to_owned())
}

fn validated_relative_path(path: &str) -> Result<PathBuf, String> {
    let path = Path::new(path);
    if path.is_absolute()
        || path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err("The requested path is outside the current workspace.".into());
    }
    Ok(path.to_path_buf())
}

fn resolve_existing(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let relative = validated_relative_path(relative)?;
    let path = if relative.as_os_str().is_empty() {
        root.to_path_buf()
    } else {
        root.join(relative)
    };
    let path = path
        .canonicalize()
        .map_err(|error| format!("Could not access path: {error}"))?;
    if !path.starts_with(root) {
        return Err("The requested path is outside the current workspace.".into());
    }
    Ok(path)
}

fn search_directory(
    root: &Path,
    directory: &Path,
    query: &str,
    results: &mut Vec<SearchMatch>,
) -> Result<(), String> {
    if results.len() >= 500 {
        return Ok(());
    }
    for entry in fs::read_dir(directory).map_err(|error| error.to_string())? {
        if results.len() >= 500 {
            break;
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry
            .file_type()
            .map(|kind| kind.is_symlink())
            .unwrap_or(true)
        {
            continue;
        }
        if path.is_dir() {
            if !matches!(
                name.as_str(),
                ".git" | "target" | "node_modules" | "dist" | ".next"
            ) {
                search_directory(root, &path, query, results)?;
            }
            continue;
        }
        let metadata = match entry.metadata() {
            Ok(metadata) if metadata.len() <= 1_048_576 => metadata,
            _ => continue,
        };
        if !metadata.is_file() {
            continue;
        }
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(_) => continue,
        };
        let relative = path
            .strip_prefix(root)
            .map_err(|error| error.to_string())?
            .to_string_lossy()
            .into_owned();
        for (line_number, line) in content.lines().enumerate() {
            if line.to_lowercase().contains(query) {
                results.push(SearchMatch {
                    path: relative.clone(),
                    line_number: line_number + 1,
                    line: line.trim().chars().take(240).collect(),
                });
                if results.len() >= 500 {
                    break;
                }
            }
        }
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            open_folder,
            read_dir_lazy,
            read_file,
            write_file,
            create_file,
            search_workspace,
            start_terminal,
            write_terminal,
            resize_terminal,
            close_terminal
        ])
        .run(tauri::generate_context!())
        .expect("Terracode failed to launch");
}
