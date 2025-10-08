import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWindow } from "@tauri-apps/api/window";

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
    toast.style.borderLeft = "4px solid var(--color-danger)";
  } else {
    toast.style.borderLeft = "4px solid var(--color-success)";
  }

  document.body.appendChild(toast);

  setTimeout(() => {
    toast.style.opacity = "0";
    toast.style.transform = "translateX(400px)";
    setTimeout(() => toast.remove(), 300);
  }, 3000);
}

// ウィンドウを閉じる
async function closeWindow(): Promise<void> {
  const window = getCurrentWindow();
  await window.hide();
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

  // イベントリスナーの設定
  selectFolderBtn.addEventListener("click", selectFolder);
  saveBtn.addEventListener("click", saveSettings);
  closeBtn.addEventListener("click", closeWindow);
  resetBtn.addEventListener("click", resetSettings);

  // 設定の読み込み
  loadSettings();
});
