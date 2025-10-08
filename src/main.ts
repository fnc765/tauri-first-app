import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

interface Settings {
  vrchatFolder: string;
  autoStart: boolean;
  checkUpdates: boolean;
}

// DOM要素
let vrchatFolderInput: HTMLInputElement;
let selectFolderBtn: HTMLButtonElement;
let autoStartCheckbox: HTMLInputElement;
let checkUpdatesCheckbox: HTMLInputElement;
let saveBtn: HTMLButtonElement;
let closeBtn: HTMLButtonElement;
let resetBtn: HTMLButtonElement;
let checkUpdateBtn: HTMLButtonElement;

// 設定の読み込み
async function loadSettings(): Promise<void> {
  try {
    const settings: Settings = await invoke("load_settings");

    vrchatFolderInput.value = settings.vrchatFolder || "";
    autoStartCheckbox.checked = settings.autoStart;
    checkUpdatesCheckbox.checked = settings.checkUpdates;
  } catch (error) {
    console.error("設定の読み込みに失敗しました:", error);
  }
}

// 設定の保存
async function saveSettings(): Promise<void> {
  try {
    const settings: Settings = {
      vrchatFolder: vrchatFolderInput.value,
      autoStart: autoStartCheckbox.checked,
      checkUpdates: checkUpdatesCheckbox.checked,
    };

    await invoke("save_settings", { settings });
    showToast("設定を保存しました");
  } catch (error) {
    console.error("設定の保存に失敗しました:", error);
    showToast("設定の保存に失敗しました", true);
  }
}

// フォルダ選択ダイアログ
async function selectFolder(): Promise<void> {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      defaultPath: vrchatFolderInput.value || undefined,
    });

    if (selected && typeof selected === "string") {
      vrchatFolderInput.value = selected;
    }
  } catch (error) {
    console.error("フォルダ選択に失敗しました:", error);
  }
}

// 設定のリセット
async function resetSettings(): Promise<void> {
  if (!confirm("すべての設定をリセットしますか？")) {
    return;
  }

  try {
    await invoke("reset_settings");
    await loadSettings();
    showToast("設定をリセットしました");
  } catch (error) {
    console.error("設定のリセットに失敗しました:", error);
    showToast("設定のリセットに失敗しました", true);
  }
}

// トースト通知を表示
function showToast(message: string, isError: boolean = false): void {
  const toast = document.createElement("div");
  toast.className = "toast";
  toast.textContent = message;

  if (isError) {
    toast.style.borderTop = "4px solid var(--color-danger)";
  } else {
    toast.style.borderTop = "4px solid var(--color-success)";
  }

  document.body.appendChild(toast);

  setTimeout(() => {
    toast.style.animation = "slideUp 0.3s ease forwards";
    setTimeout(() => toast.remove(), 300);
  }, 3000);
}

// ウィンドウを閉じる
async function closeWindow(): Promise<void> {
  const window = getCurrentWindow();
  await window.hide();
}

// 更新チェック
async function checkForUpdates(): Promise<void> {
  try {
    checkUpdateBtn.disabled = true;
    checkUpdateBtn.textContent = "チェック中...";

    const update = await check();

    if (update?.available) {
      const shouldUpdate = confirm(
        `新しいバージョン ${update.version} が利用可能です。\n` +
        `現在のバージョン: ${update.currentVersion}\n\n` +
        `今すぐダウンロードしてインストールしますか？`
      );

      if (shouldUpdate) {
        checkUpdateBtn.textContent = "ダウンロード中...";

        await update.downloadAndInstall((event) => {
          switch (event.event) {
            case "Started":
              console.log(`ダウンロード開始: ${event.data.contentLength} bytes`);
              break;
            case "Progress":
              const percent = (event.data.chunkLength / (event.data.contentLength || 1)) * 100;
              checkUpdateBtn.textContent = `ダウンロード中... ${percent.toFixed(0)}%`;
              break;
            case "Finished":
              console.log("ダウンロード完了");
              break;
          }
        });

        showToast("更新をインストールしました。アプリを再起動します...");
        setTimeout(async () => {
          await relaunch();
        }, 1500);
      }
    } else {
      showToast("最新バージョンを使用しています");
    }
  } catch (error) {
    console.error("更新チェックに失敗しました:", error);
    showToast("更新チェックに失敗しました", true);
  } finally {
    checkUpdateBtn.disabled = false;
    checkUpdateBtn.textContent = "更新を確認";
  }
}

// 初期化
window.addEventListener("DOMContentLoaded", () => {
  // DOM要素の取得
  vrchatFolderInput = document.querySelector("#vrchat-folder")!;
  selectFolderBtn = document.querySelector("#select-folder-btn")!;
  autoStartCheckbox = document.querySelector("#auto-start")!;
  checkUpdatesCheckbox = document.querySelector("#check-updates")!;
  saveBtn = document.querySelector("#save-btn")!;
  closeBtn = document.querySelector("#close-btn")!;
  resetBtn = document.querySelector("#reset-btn")!;
  checkUpdateBtn = document.querySelector("#check-update-btn")!;

  // イベントリスナーの設定
  selectFolderBtn.addEventListener("click", selectFolder);
  saveBtn.addEventListener("click", saveSettings);
  closeBtn.addEventListener("click", closeWindow);
  resetBtn.addEventListener("click", resetSettings);
  checkUpdateBtn.addEventListener("click", checkForUpdates);

  // 右クリックメニューを無効化
  document.addEventListener("contextmenu", (e) => e.preventDefault());

  // 設定の読み込み
  loadSettings();
});
