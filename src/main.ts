import { invoke } from "@tauri-apps/api/core";
import { open, ask } from "@tauri-apps/plugin-dialog";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { relaunch } from "@tauri-apps/plugin-process";
import { getVersion } from "@tauri-apps/api/app";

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
let appVersionElement: HTMLParagraphElement;

// 起動時に検出された新バージョン情報を保持
let detectedNewVersion: string | null = null;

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
  const shouldReset = await ask(
    "すべての設定をリセットしますか？",
    {
      title: "設定のリセット",
      kind: "warning"
    }
  );

  if (!shouldReset) {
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

    const newVersion = await invoke<string | null>("check_update");

    // まずボタンを元に戻す（ダイアログ表示時にUIが固まらないように）
    checkUpdateBtn.disabled = false;
    checkUpdateBtn.textContent = "更新を確認";

    if (newVersion) {
      console.log("新しいバージョンを検出:", newVersion);

      // 検出されたバージョンを保存してUIを更新
      detectedNewVersion = newVersion;
      updateVersionDisplay();

      // 確認ダイアログを表示
      const shouldUpdate = await ask(
        `新しいバージョン ${newVersion} が利用可能です。\n\n` +
        `今すぐダウンロードしてインストールしますか？\n` +
        `（ダウンロード後、アプリが自動的に再起動します）`,
        {
          title: "VRChat Image Manager - アップデートの確認",
          kind: "info"
        }
      );
      console.log("ユーザーの選択:", shouldUpdate);

      if (shouldUpdate) {
        // ユーザーが承認した場合のみダウンロード開始
        checkUpdateBtn.disabled = true;
        checkUpdateBtn.textContent = "ダウンロード中...";

        try {
          await invoke("download_and_install_update");

          showToast("更新が完了しました。アプリを再起動します...");
          setTimeout(async () => {
            await relaunch();
          }, 1500);
        } catch (error) {
          console.error("アップデートに失敗しました:", error);
          showToast(`アップデートに失敗しました: ${error}`, true);
          checkUpdateBtn.disabled = false;
          checkUpdateBtn.textContent = "更新を確認";
        }
      } else {
        // ユーザーがキャンセルした場合
        showToast("アップデートをキャンセルしました");
      }
    } else {
      // 最新バージョンを使用している場合、保存されているバージョン情報をクリア
      detectedNewVersion = null;
      updateVersionDisplay();
      showToast("最新バージョンを使用しています");
    }
  } catch (error) {
    console.error("更新チェックに失敗しました:", error);
    showToast(`更新チェックに失敗しました: ${error}`, true);
    checkUpdateBtn.disabled = false;
    checkUpdateBtn.textContent = "更新を確認";
  }
}

// 起動時の自動更新チェック（トースト通知を使用）
async function checkForUpdatesOnStartup(): Promise<void> {
  try {
    console.log("起動時の自動更新チェックを開始...");
    const newVersion = await invoke<string | null>("check_update");

    if (newVersion) {
      console.log("新しいバージョンを検出:", newVersion);

      // 検出されたバージョンをグローバル変数に保存
      detectedNewVersion = newVersion;

      // トースト通知で更新を通知（システムトレイから設定を開くよう案内）
      try {
        await invoke("send_custom_notification", {
          title: "VRChat Image Manager - アップデート",
          body: `新しいバージョン ${newVersion} が利用可能です。\nシステムトレイアイコンをクリックして設定画面から更新してください。`
        });
      } catch (error) {
        console.error("トースト通知の送信に失敗:", error);
        // フォールバック：トーストが失敗した場合はアプリ内トーストを表示
        showToast(`新しいバージョン ${newVersion} が利用可能です`);
      }
    } else {
      console.log("最新バージョンを使用中");
    }
  } catch (error) {
    console.error("起動時の更新チェックに失敗しました:", error);
    // 起動時のチェックはサイレントに失敗させる（トーストを表示しない）
  }
}

// バージョン表示の更新
async function updateVersionDisplay(): Promise<void> {
  try {
    const version = await getVersion();

    // 新バージョンが検出されている場合は通知を表示
    if (detectedNewVersion) {
      appVersionElement.innerHTML = `Version ${version} <span style="color: var(--color-primary); font-weight: bold;">(v${detectedNewVersion} 利用可能)</span>`;
    } else {
      appVersionElement.textContent = `Version ${version}`;
    }
  } catch (error) {
    console.error("バージョン取得に失敗しました:", error);
    appVersionElement.textContent = "Version 不明";
  }
}

// 初期化
window.addEventListener("DOMContentLoaded", async () => {
  // DOM要素の取得
  vrchatFolderInput = document.querySelector("#vrchat-folder")!;
  selectFolderBtn = document.querySelector("#select-folder-btn")!;
  autoStartCheckbox = document.querySelector("#auto-start")!;
  checkUpdatesCheckbox = document.querySelector("#check-updates")!;
  saveBtn = document.querySelector("#save-btn")!;
  closeBtn = document.querySelector("#close-btn")!;
  resetBtn = document.querySelector("#reset-btn")!;
  checkUpdateBtn = document.querySelector("#check-update-btn")!;
  appVersionElement = document.querySelector("#app-version")!;

  // イベントリスナーの設定
  selectFolderBtn.addEventListener("click", selectFolder);
  saveBtn.addEventListener("click", saveSettings);
  closeBtn.addEventListener("click", closeWindow);
  resetBtn.addEventListener("click", resetSettings);
  checkUpdateBtn.addEventListener("click", checkForUpdates);

  // 右クリックメニューを無効化
  document.addEventListener("contextmenu", (e) => e.preventDefault());

  // バージョン表示の更新
  updateVersionDisplay();

  // 設定の読み込み
  await loadSettings();

  // 起動時の自動更新チェック（設定が有効な場合のみ）
  if (checkUpdatesCheckbox.checked) {
    checkForUpdatesOnStartup();
  }

  // ウィンドウが表示されるたびにバージョン表示を更新
  const currentWindow = getCurrentWindow();
  await currentWindow.listen("tauri://focus", () => {
    updateVersionDisplay();
  });
});
