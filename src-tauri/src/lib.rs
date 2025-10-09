use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};
use tauri_plugin_autostart::ManagerExt as AutostartManagerExt;
use tauri_plugin_store::StoreExt;
use self_update::cargo_crate_version;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Settings {
    vrchat_folder: String,
    auto_start: bool,
    check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            vrchat_folder: String::new(),
            auto_start: false,
            check_updates: true,
        }
    }
}

// 設定の読み込み
#[tauri::command]
fn load_settings(app: tauri::AppHandle) -> Result<Settings, String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;

    let vrchat_folder = store
        .get("vrchat_folder")
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default();

    let auto_start = store
        .get("auto_start")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let check_updates = store
        .get("check_updates")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    let settings = Settings {
        vrchat_folder,
        auto_start,
        check_updates,
    };

    Ok(settings)
}

// 設定の保存
#[tauri::command]
async fn save_settings(app: tauri::AppHandle, settings: Settings) -> Result<(), String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;

    store.set("vrchat_folder", serde_json::json!(settings.vrchat_folder));
    store.set("auto_start", serde_json::json!(settings.auto_start));
    store.set("check_updates", serde_json::json!(settings.check_updates));

    store.save().map_err(|e| e.to_string())?;

    // 自動起動の設定を適用
    if settings.auto_start {
        let _ = app.autolaunch().enable();
    } else {
        let _ = app.autolaunch().disable();
    }

    Ok(())
}

// 設定のリセット
#[tauri::command]
async fn reset_settings(app: tauri::AppHandle) -> Result<(), String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;

    store.clear();
    store.save().map_err(|e| e.to_string())?;

    // 自動起動を無効化
    let _ = app.autolaunch().disable();

    Ok(())
}

// アップデート確認
#[tauri::command]
async fn check_update() -> Result<Option<String>, String> {
    let current_version = cargo_crate_version!();
    println!("現在のバージョン: {}", current_version);

    // reqwestを使って非同期でGitHub APIを呼び出す
    let client = reqwest::Client::builder()
        .user_agent("tauri-first-app")
        .build()
        .map_err(|e| format!("HTTPクライアントの作成に失敗: {}", e))?;

    let url = "https://api.github.com/repos/fnc765/tauri-first-app/releases/latest";
    println!("GitHub APIを呼び出し中: {}", url);

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("GitHubへのリクエストに失敗: {}", e))?;

    println!("レスポンスステータス: {}", response.status());

    let release: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("JSONのパースに失敗: {}", e))?;

    if let Some(tag_name) = release["tag_name"].as_str() {
        let latest_version = tag_name.trim_start_matches('v');
        println!("最新バージョン: {} (現在: {})", latest_version, current_version);

        if latest_version != current_version {
            println!("新しいバージョンを検出!");
            return Ok(Some(latest_version.to_string()));
        }
    }

    println!("最新バージョンを使用中");
    Ok(None)
}

// アップデートのダウンロードとインストール
#[tauri::command]
async fn download_and_install_update() -> Result<(), String> {
    // ブロッキング操作を別スレッドで実行
    tauri::async_runtime::spawn_blocking(|| {
        let status = self_update::backends::github::Update::configure()
            .repo_owner("fnc765")
            .repo_name("tauri-first-app")
            .bin_name("tauri-first-app.exe")
            .target("x86_64-pc-windows-msvc")
            .bin_path_in_archive("tauri-first-app.exe")
            .current_version(cargo_crate_version!())
            .no_confirm(true)
            .build()
            .map_err(|e| format!("アップデーターの設定に失敗: {}", e))?
            .update()
            .map_err(|e| format!("アップデートに失敗: {}", e))?;

        println!("バージョン {} に更新しました", status.version());
        Ok(())
    })
    .await
    .map_err(|e| format!("タスク実行エラー: {}", e))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            reset_settings,
            check_update,
            download_and_install_update
        ])
        .setup(|app| {
            // 設定ウィンドウの取得
            let settings_window = app.get_webview_window("main").unwrap();

            // トレイメニューの作成
            let settings_i = MenuItem::with_id(app, "settings", "設定", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "終了", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&settings_i, &quit_i])?;

            // トレイアイコンの作成
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "settings" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                            let _ = window.center();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                            let _ = window.center();
                        }
                    }
                })
                .build(app)?;

            // ウィンドウを閉じてもアプリを終了しない
            let window_clone = settings_window.clone();
            settings_window.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    // ウィンドウを閉じる代わりに非表示にする
                    window_clone.hide().unwrap();
                    api.prevent_close();
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
