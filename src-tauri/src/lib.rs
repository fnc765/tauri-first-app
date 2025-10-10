use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};
use tauri_plugin_autostart::ManagerExt as AutostartManagerExt;
use tauri_plugin_store::StoreExt;
use self_update::cargo_crate_version;

#[cfg(target_os = "windows")]
use winreg::{enums::*, RegKey};

#[cfg(target_os = "windows")]
use tauri_winrt_notification::Toast;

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

// カスタム通知を送信（Windows専用、カスタムAUMIDを使用）
#[tauri::command]
#[cfg(target_os = "windows")]
fn send_custom_notification(title: String, body: String) -> Result<(), String> {
    const AUMID: &str = "com.vrchat-image-manager";

    Toast::new(AUMID)
        .title(&title)
        .text1(&body)
        .show()
        .map_err(|e| format!("通知の送信に失敗: {}", e))?;

    Ok(())
}

#[tauri::command]
#[cfg(not(target_os = "windows"))]
fn send_custom_notification(_title: String, _body: String) -> Result<(), String> {
    Err("この機能はWindows専用です".to_string())
}

// レジストリ管理：通知用のAppUserModelIDを登録
#[cfg(target_os = "windows")]
fn register_notification_aumid() -> Result<(), String> {
    const AUMID: &str = "com.vrchat-image-manager";
    const APP_NAME: &str = "VRChat Image Manager";

    println!("レジストリに通知用のAUMIDを登録中...");

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    // 1. PushNotifications/Backup キーを作成
    let push_path = format!(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications\Backup\{}", AUMID);
    let (push_key, _) = hkcu
        .create_subkey(&push_path)
        .map_err(|e| format!("PushNotificationsキーの作成に失敗: {}", e))?;

    push_key
        .set_value("appType", &"app:desktop")
        .map_err(|e| format!("appTypeの設定に失敗: {}", e))?;
    push_key
        .set_value("Setting", &"s:banner,s:toast,s:audio,c:toast,c:ringing")
        .map_err(|e| format!("Settingの設定に失敗: {}", e))?;
    push_key
        .set_value("wnsId", &"NonImmersivePackage")
        .map_err(|e| format!("wnsIdの設定に失敗: {}", e))?;

    // 2. AppUserModelId キーを作成
    let aumid_path = format!(r"SOFTWARE\Classes\AppUserModelId\{}", AUMID);
    let (aumid_key, _) = hkcu
        .create_subkey(&aumid_path)
        .map_err(|e| format!("AppUserModelIdキーの作成に失敗: {}", e))?;

    aumid_key
        .set_value("DisplayName", &APP_NAME)
        .map_err(|e| format!("DisplayNameの設定に失敗: {}", e))?;

    // CustomActivatorにランダムなGUIDを設定（通知センターに履歴を残すため）
    aumid_key
        .set_value("CustomActivator", &"{4742f671-9672-4857-9d6e-5857964f6b66}")
        .map_err(|e| format!("CustomActivatorの設定に失敗: {}", e))?;

    println!("AUMIDの登録が完了しました");
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn register_notification_aumid() -> Result<(), String> {
    Ok(()) // Windows以外では何もしない
}

// レジストリ管理：通知用のAppUserModelIDを削除
#[cfg(target_os = "windows")]
fn unregister_notification_aumid() -> Result<(), String> {
    const AUMID: &str = "com.vrchat-image-manager";

    println!("レジストリから通知用のAUMIDを削除中...");

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    // 1. PushNotifications/Backup キーを削除
    let push_path = format!(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications\Backup\{}", AUMID);
    match hkcu.delete_subkey_all(&push_path) {
        Ok(_) => println!("PushNotificationsキーを削除しました"),
        Err(e) => println!("PushNotificationsキーの削除に失敗（既に存在しない可能性）: {}", e),
    }

    // 2. AppUserModelId キーを削除
    let aumid_path = format!(r"SOFTWARE\Classes\AppUserModelId\{}", AUMID);
    match hkcu.delete_subkey_all(&aumid_path) {
        Ok(_) => println!("AppUserModelIdキーを削除しました"),
        Err(e) => println!("AppUserModelIdキーの削除に失敗（既に存在しない可能性）: {}", e),
    }

    println!("AUMIDの削除が完了しました");
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn unregister_notification_aumid() -> Result<(), String> {
    Ok(()) // Windows以外では何もしない
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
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
            download_and_install_update,
            send_custom_notification
        ])
        .setup(|app| {
            // 起動時にレジストリを登録（クリーンアップしてから再登録）
            let _ = unregister_notification_aumid(); // 前回の残骸を削除
            if let Err(e) = register_notification_aumid() {
                eprintln!("レジストリの登録に失敗しました: {}", e);
            }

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
                        // 終了時にレジストリをクリーンアップ
                        let _ = unregister_notification_aumid();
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
