use tauri::{path::BaseDirectory, AppHandle, Manager};

const DATA_FILES: [&str; 2] = ["zzlepuh-data.json", "zzlepuh-data.bak.json"];
const EMPTY_JSON_LEN: u64 = 2;

#[tauri::command]
pub fn stored_data_present(app: AppHandle) -> Result<bool, String> {
    for name in DATA_FILES {
        let path = app
            .path()
            .resolve(name, BaseDirectory::AppData)
            .map_err(|e| e.to_string())?;
        match std::fs::metadata(&path) {
            Ok(meta) if meta.len() > EMPTY_JSON_LEN => return Ok(true),
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Ok(false)
}
