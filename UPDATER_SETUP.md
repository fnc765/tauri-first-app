# Tauri Updater セットアップガイド

このドキュメントでは、Tauriアプリの自動更新機能をGitHub Releasesで実現する方法を説明します。

## 📋 実装済みの内容

### 1. プラグインのインストール
- `@tauri-apps/plugin-updater`（フロントエンド）
- `@tauri-apps/plugin-process`（再起動用）
- `tauri-plugin-updater`（Rust側）

### 2. 署名鍵の生成
プロジェクトルートに以下のファイルが生成されています：
- `tauri-first-app.key`（秘密鍵）⚠️ **絶対にコミットしないこと！**
- `tauri-first-app.key.pub`（公開鍵）

### 3. 設定ファイル
- `tauri.conf.json`: updater設定と公開鍵を追加
- `src-tauri/capabilities/desktop.json`: 必要な権限を追加
- `.gitignore`: 秘密鍵を除外

### 4. フロントエンド実装
設定画面に「更新を確認」ボタンを追加し、以下の機能を実装：
- 手動での更新チェック
- ダウンロード進捗表示
- インストール後の自動再起動

### 5. GitHub Actions ワークフロー
`.github/workflows/release.yml`を作成し、以下をサポート：
- Windows、macOS、Linuxのクロスプラットフォームビルド
- 自動署名とupdater artifactsの生成
- GitHub Releasesへの自動アップロード

## 🚀 GitHub Releasesでの配信設定

### ステップ1: GitHubシークレットの設定

リポジトリの`Settings` → `Secrets and variables` → `Actions`で以下を追加：

1. **TAURI_SIGNING_PRIVATE_KEY**
   ```bash
   # Windows PowerShellの場合
   Get-Content tauri-first-app.key | Set-Clipboard
   # 秘密鍵の内容をクリップボードにコピーして、GitHubシークレットに貼り付け
   ```

2. **TAURI_SIGNING_PRIVATE_KEY_PASSWORD**（パスワードを設定した場合のみ）
   - 鍵生成時にパスワードを設定しなかった場合は、このシークレットは不要です

### ステップ2: tauri.conf.jsonの確認

updater設定とバージョン管理：

```json
{
  // versionフィールドは削除済み - Cargo.tomlから自動取得
  "plugins": {
    "updater": {
      "endpoints": [
        "https://github.com/your-username/your-repo/releases/latest/download/latest.json"
      ]
    }
  }
}
```

> **ポイント**: `tauri.conf.json`に`version`フィールドがない場合、Tauriは自動的に`Cargo.toml`のバージョンを使用します。これにより、バージョン管理が一元化されます。

### ステップ3: リリースの作成

1. **バージョンの更新**
   以下のファイルのバージョン番号を更新：
   - `src-tauri/Cargo.toml` → `version = "0.2.0"`（**メインのバージョン管理**）
   - `package.json` → `"version": "0.2.0"`（開発ツール用）

   > **注意**: `tauri.conf.json`の`version`フィールドは削除されており、`Cargo.toml`のバージョンが自動的に使用されます。

2. **コミットとタグの作成**
   ```bash
   git add .
   git commit -m "Release v0.2.0"
   git tag v0.2.0
   git push origin main
   git push origin v0.2.0
   ```

3. **自動ビルドの実行**
   - タグをプッシュすると、GitHub Actionsが自動的にビルドを開始
   - 各プラットフォームのインストーラーと`latest.json`が生成される
   - ドラフトリリースが自動作成される

4. **リリースの公開**
   - GitHub Releasesページでドラフトを確認
   - 必要に応じてリリースノートを編集
   - 「Publish release」をクリックして公開

## 🔄 更新の仕組み

### updater artifactsの生成

`tauri.conf.json`で`"createUpdaterArtifacts": true`を設定すると、ビルド時に以下が生成されます：

1. **latest.json** - 最新バージョン情報
   ```json
   {
     "version": "0.2.0",
     "notes": "リリースノート",
     "pub_date": "2025-01-15T12:00:00Z",
     "platforms": {
       "windows-x86_64": {
         "signature": "署名データ",
         "url": "ダウンロードURL"
       }
     }
   }
   ```

2. **署名ファイル** (`.sig`)
   - 各インストーラーに対応する署名ファイル
   - 更新の安全性を保証

### クライアント側の動作

```typescript
import { check } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';

// 更新チェック
const update = await check();

if (update?.available) {
  // 新バージョンが利用可能
  console.log(`新バージョン: ${update.version}`);
  console.log(`現在のバージョン: ${update.currentVersion}`);

  // ダウンロードとインストール
  await update.downloadAndInstall((progress) => {
    console.log(`進捗: ${progress.event}`);
  });

  // 再起動
  await relaunch();
}
```

## 🔐 セキュリティのベストプラクティス

1. **秘密鍵の管理**
   - ✅ `.gitignore`に追加済み
   - ✅ GitHubシークレットに保存
   - ❌ 絶対にコミットしない
   - ❌ 公開リポジトリに含めない

2. **パスワード保護**（推奨）
   ```bash
   pnpm tauri signer generate -w tauri-first-app.key -p "your-secure-password"
   ```
   パスワードを設定した場合は、`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`シークレットに追加

3. **鍵の紛失時**
   - 秘密鍵やパスワードを紛失すると、既存ユーザーに更新を配信できなくなります
   - 鍵のバックアップを安全な場所に保管してください

## 🧪 テスト方法

### ローカルでの動作確認

1. **開発モードで起動**
   ```bash
   pnpm tauri:dev
   ```

2. **更新チェックボタンをクリック**
   - まだリリースがない場合は「更新チェックに失敗しました」と表示される
   - これは正常な動作です

3. **本番ビルドでテスト**
   ```bash
   pnpm tauri:build
   ```
   - `src-tauri/target/release/bundle/`にインストーラーが生成される
   - `latest.json`と`.sig`ファイルも確認できる

### 更新フローのテスト

1. バージョン0.1.0でリリースを作成
2. アプリをインストール
3. バージョン0.2.0でリリースを作成
4. アプリで「更新を確認」をクリック
5. 更新通知が表示され、ダウンロード→インストール→再起動が実行される

## 📚 追加リソース

- [Tauri Updater公式ドキュメント](https://v2.tauri.app/plugin/updater/)
- [GitHub Actions設定例](https://github.com/tauri-apps/tauri-action)
- [署名とセキュリティ](https://v2.tauri.app/plugin/updater/#signing-updates)

## ⚠️ 注意事項

1. **初回リリース**
   - v0.1.0には更新機能が含まれていないため、手動インストールが必要
   - v0.2.0以降は自動更新が利用可能

2. **エンドポイントの設定**
   - `tauri.conf.json`のエンドポイントは、リポジトリをGitHubにプッシュする前に確認
   - プライベートリポジトリの場合は、認証が必要な独自エンドポイントを検討

3. **プラットフォーム別の制約**
   - macOS: コード署名が必要な場合がある
   - Windows: SmartScreen警告が表示される可能性がある
   - Linux: 配布方法によっては追加設定が必要

4. **起動時の自動チェック**
   - 設定で「起動時にアップデートを確認」を有効にすると、アプリ起動時に自動チェックが実行される
   - この機能は将来的に実装予定（現在は手動チェックのみ）

## 🎉 完了！

これで、TauriアプリにGitHub Releasesを使った自動更新機能が実装されました。
