use serde::Serialize;
use std::path::Path;
use tauri::{AppHandle, Emitter};
use walkdir::WalkDir;

// --- 検索結果の1件 ---
#[derive(Serialize, Clone)]
pub struct SearchResult {
    pub path: String,       // フルパス
    pub name: String,       // ファイル名
    pub size: u64,          // ファイルサイズ (bytes)
    pub is_dir: bool,       // ディレクトリかどうか
    pub extension: String,  // 拡張子
}

// --- 進捗通知のペイロード ---
#[derive(Serialize, Clone)]
pub struct SearchProgress {
    pub current_dir: String,    // 現在スキャン中のディレクトリ
    pub found_count: usize,     // 現在の検索結果件数
    pub is_done: bool,          // 検索完了フラグ
}

// --- コマンド: ファイル検索 ---
#[tauri::command]
fn search_files(
    app: AppHandle,
    root: String,
    query: String,
    include_hidden: bool,
) -> Result<Vec<SearchResult>, String> {
    let query_lower = query.to_lowercase();
    let mut results: Vec<SearchResult> = Vec::new();

    for entry in WalkDir::new(&root)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        let name = match path.file_name() {
            Some(n) => n.to_string_lossy().to_string(),
            None => continue,
        };

        // 隠しファイル (ドットファイル) のスキップ
        if !include_hidden && name.starts_with('.') {
            continue;
        }

        // 進捗をフロントエンドに送信 (ディレクトリに入るたび)
        if path.is_dir() {
            let _ = app.emit(
                "search-progress",
                SearchProgress {
                    current_dir: path.to_string_lossy().to_string(),
                    found_count: results.len(),
                    is_done: false,
                },
            );
        }

        // クエリにマッチするか確認
        if !query_lower.is_empty() && !name.to_lowercase().contains(&query_lower) {
            continue;
        }

        // ルートディレクトリ自体は結果に含めない
        if path == Path::new(&root) {
            continue;
        }

        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        let extension = if metadata.is_file() {
            path.extension()
                .map(|e| e.to_string_lossy().to_string())
                .unwrap_or_default()
        } else {
            String::new()
        };

        results.push(SearchResult {
            path: path.to_string_lossy().to_string(),
            name,
            size: metadata.len(),
            is_dir: metadata.is_dir(),
            extension,
        });
    }

    // 完了通知
    let _ = app.emit(
        "search-progress",
        SearchProgress {
            current_dir: String::new(),
            found_count: results.len(),
            is_done: true,
        },
    );

    Ok(results)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![search_files])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}