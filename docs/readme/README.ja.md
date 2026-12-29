<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/icon-dark.png" />
    <img src="../../.github/assets/icon-light.png" alt="Nimbra" width="128" height="128" />
  </picture>

  <h1>Nimbra</h1>

  <p>
    <a href="../../README.md">English</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.pt-BR.md">Português (Brasil)</a> ·
    <a href="README.ru.md">Русский</a> ·
    <strong>日本語</strong> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <a href="README.md">その他</a>
  </p>

  <p><strong>圧倒的に速いメール。余計なものはなし。</strong></p>

  <p>
    macOS、Windows、Linux向けのネイティブなメールクライアント。Rustで書かれ、<a href="https://www.gpui.rs">GPUI</a>でGPU描画されます。<br />
    どの操作もキー1つ。メールはあなたのコンピュータに保存され、頼んでいないものは何も入っていません。
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12以降" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10および11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux：Ubuntu 24.04以降" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=flat" alt="GPL-3.0ライセンス" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">機能</a> ·
    <a href="#install">インストール</a> ·
    <a href="#keys">キー操作</a> ·
    <a href="#privacy">プライバシー</a> ·
    <a href="../../docs/guide.md">ガイド</a> ·
    <a href="../../CONTRIBUTING.md">コントリビュート</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbraのウインドウ：分割受信ボックス、メールボックス、ラベルが並ぶサイドバー、スレッド一覧、開いたメール。" width="100%" />
  </picture>
</p>

<a id="features"></a>

## 機能

- **生まれつき速い。** GPU描画のネイティブRust、Electronなし。
- **すべてをキー1つで。** `E`完了、`H`スヌーズ、`R`返信、`⌘K`で何でも。
- **全アカウント一括。** Gmail、Microsoft、IMAP、JMAPを検索。
- **[スペース](https://nimbra.me/spaces)。** 仕事や個人など、それぞれ専用の受信ボックス。
- **分割受信ボックス。** メイン、新着、プロモーション、ソーシャルを件数付きで。
- **スヌーズとリマインダー、** 送信取り消し、あとで送信。
- **プライベート。** メールは暗号化して本体に保存、オフラインも可。
- **[AI作文サポート](https://nimbra.me/ai)。** 選んだモデルで。使うまではオフ。
- **[アシスタント](https://nimbra.me/assistants)。** Claude、Cursor、MCPアプリを許可したアカウントで。
- **ライトとダークの[テーマ](https://nimbra.me/themes)、** [コミュニティのテーマ](https://themes.nimbra.me/)も。
- **あなたの言語で、** システムに合わせて表示。
- **[誰にでも使いやすく](https://nimbra.me/accessibility)。** スクリーンリーダーとキーボードに対応。

[できることのすべて](../../docs/guide.md#features)

## テーマ

10種類のカラーセット（それぞれライトとダーク）と、好きなように配置できるリスト：閲覧ウインドウの横にもウインドウ全体にも置けて、表示密度は3段階です。すべて設定 › 外観にあります。[nimbra.me/themesですべて試せます](https://nimbra.me/themes)。

### レイアウト

<table>
  <tr>
    <th>リストの右</th>
    <th>分割しない</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nimbra-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nimbra-light.webp" alt="閲覧ウインドウの横に並ぶリスト（表示密度：デフォルト）。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/layout-no-split-dark.webp" />
        <img src="https://nimbra.me/readme/themes/layout-no-split-light.webp" alt="ウインドウ全体に広がるリスト、1行に1つの会話（ゆったり）。" width="100%" />
      </picture>
    </td>
  </tr>
</table>

### カラー

<table>
  <tr>
    <th>Nimbra</th>
    <th>Mono</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nimbra-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nimbra-light.webp" alt="NimbraカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/mono-dark.webp" />
        <img src="https://nimbra.me/readme/themes/mono-light.webp" alt="MonoカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
  </tr>
  <tr>
    <th>One</th>
    <th>Nord</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/one-dark.webp" />
        <img src="https://nimbra.me/readme/themes/one-light.webp" alt="OneカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nord-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nord-light.webp" alt="NordカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
  </tr>
  <tr>
    <th>JetBrains</th>
    <th>Meridian</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/jetbrains-dark.webp" />
        <img src="https://nimbra.me/readme/themes/jetbrains-light.webp" alt="JetBrainsカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/meridian-dark.webp" />
        <img src="https://nimbra.me/readme/themes/meridian-light.webp" alt="MeridianカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
  </tr>
  <tr>
    <th>Catppuccin</th>
    <th>Tokyo Night</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/catppuccin-dark.webp" />
        <img src="https://nimbra.me/readme/themes/catppuccin-light.webp" alt="CatppuccinカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/tokyonight-dark.webp" />
        <img src="https://nimbra.me/readme/themes/tokyonight-light.webp" alt="Tokyo NightカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
  </tr>
  <tr>
    <th>Gruvbox</th>
    <th>Rosé Pine</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/gruvbox-dark.webp" />
        <img src="https://nimbra.me/readme/themes/gruvbox-light.webp" alt="GruvboxカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/rosepine-dark.webp" />
        <img src="https://nimbra.me/readme/themes/rosepine-light.webp" alt="Rosé PineカラーのNimbra：サイドバー、リスト、開いたニュースレター。" width="100%" />
      </picture>
    </td>
  </tr>
</table>

もっと見たいときは、[コミュニティのテーマ](https://themes.nimbra.me/)をどうぞ。自分のテーマも共有できます。

## アカウント

| アカウント | Nimbraの接続方法 |
| --- | --- |
| Gmail、Google Workspace | GoogleによるNimbraの審査中は、[アプリパスワード](https://nimbra.me/help/app-passwords#gmail)でIMAPとSMTPを使用。以前にGoogleでサインインしたアカウントは引き続きGmail APIを使用 |
| Outlook.com、Hotmail、Microsoft 365 | IMAPとSMTP、Microsoftでサインイン（OAuth、XOAUTH2） |
| Fastmail、Stalwart、任意のJMAPサーバー | JMAP、APIトークンまたはパスワードで |
| iCloud、Yahoo、Zoho、その他すべて | IMAPとSMTP、パスワードまたはアプリパスワードで |

サーバーが対応していれば新着メールはすぐに届き（IMAP IDLE、JMAP push）、変更があった分だけを取得します（CONDSTORE）。パスワードとサインイン情報はシステムのキーチェーンに保存されます。まだ対応していないもの：POP3、およびEWSやActiveSync経由のExchangeサーバー。詳しくは[メールの接続](../../docs/accounts.md)をご覧ください。

<a id="install"></a>

## インストール

- **Mac**（macOS 12以降）：[`Nimbra.dmg`](https://nimbra.me/download)、または`brew install --cask nimbra-mail/tap/nimbra`
- **Windows**（10および11）：[`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest)。Windowsが不明な発行元について警告することがあります：**詳細情報**を選び、**実行**を選んでください。
- **Linux**（Ubuntu 24.04以降、Debian、x86_64およびarm64）：`sudo apt install ./nimbra_<version>_<arch>.deb`
- **Fedora 40以降、openSUSE Tumbleweed：**`sudo dnf install ./nimbra-<version>-1.<arch>.rpm`（openSUSEでは`zypper install`）
- **Arch、Manjaro、EndeavourOS、Arch Linux ARM：**[nimbra.me/downloads](https://nimbra.me/downloads)の手順でNimbraのリポジトリを一度追加し、`sudo pacman -Syu nimbra-bin`を実行します。または、リリースの`PKGBUILD`をダウンロードして`makepkg -si`を実行します。
- **どのディストリビューションでも、インストール不要：**リリースのAppImage（`nimbra-<version>-linux-<arch>.AppImage`、WPE WebKit内蔵）を`chmod +x`で実行可能にして起動します。glibc 2.35以降が必要です（Ubuntu 22.04、Debian 12、Fedora 36以降）。
- **または**リリースのtarballを使い、`./install.sh`を実行します（`~/.local`にインストール、root不要）。

NimbraはMacとWindowsでは自動でアップデートされ、Linuxではシステムのアップデートで更新されます：.debと.rpmはNimbraのリポジトリを追加し（apt、dnf、zypper）、Archでは`pacman -Syu`で新しいバージョンが届き、AppImageとtarball版のNimbraは自動でアップデートされます。Linuxのパッケージとリポジトリはすべて鍵`DFD9 A1F5 CE28 3D88 4C38 6096 E9C5 9CB2 22B3 28D5`で署名されています。現在はアルファ版なので、粗い部分もあります。Gmail、Microsoft、IMAP、JMAPについては[メールの接続](../../docs/accounts.md)、新機能は[CHANGELOG.md](../../CHANGELOG.md)、自分でビルドする方法は[Nimbraの開発](../../docs/development.md)をご覧ください。

<a id="keys"></a>

## キー操作

| キー | 操作 |
| --- | --- |
| `J` / `K` | 次/前のスレッド |
| `E` | 完了にする |
| `H` | スヌーズ |
| `R` / `C` | 返信/新規メッセージ |
| `/` | 検索 |
| `⌘K` | 入力してどんな操作でも |
| `?` | すべてのショートカット |

どのキーも**設定 › ショートカット**で変更できます。一覧は[docs/keys.md](../../docs/keys.md)にあります。

<a id="privacy"></a>

## プライバシー

- **Nimbraのサーバーはありません。** Nimbraはメールサーバーと直接やり取りします。
- **保存データは暗号化され、** サインイン情報と鍵はキーチェーン（Windowsでは資格情報マネージャー、Linuxではログインキーリング）に保存されます。
- **メールは厳重に制限：** スクリプトは実行せず、外部から読み込むのは画像だけ。リーダー表示では、頼んだときだけ画像を表示します。
- **アシスタントはあなたが許可したときだけ。** 初期設定はオフで、ローカルのみ。アシスタントが読んだメールは、その提供元に送られます。
- **集めるのは匿名の利用カウントだけ：** 1日に何台のコンピュータがNimbraを開いたかを、アプリとシステムのバージョンとともに。あなた自身やメールについては何も送りません。**設定 › プライバシーとセキュリティ**でオフにできます。コードは[`src/usage.rs`](../../src/usage.rs)がすべてです。

テレメトリのイベントも含め、詳細は[プライバシーとセキュリティ](../../docs/privacy.md)にまとめています。

## ドキュメント

- [Nimbraの使い方](../../docs/guide.md)：読む、整理する、スヌーズ、ブロック、書く
- [キーボードショートカット](../../docs/keys.md)
- [メールの接続](../../docs/accounts.md)
- [プライバシーとセキュリティ](../../docs/privacy.md)
- [アシスタント（MCP）](../../docs/assistants.md)
- [Nimbraの開発](../../docs/development.md)と[テスト](../../docs/testing.md)

## コントリビュート

バグ修正は歓迎します。大きな変更の場合は、まずディスカッションを始めてください。実行方法と良い変更の条件は[CONTRIBUTING.md](../../CONTRIBUTING.md)に、翻訳の手伝い方は[翻訳](../../CONTRIBUTING.md#translations)にあります。セキュリティの問題を見つけたら、非公開で報告してください：[SECURITY.md](../../SECURITY.md)をご覧ください。質問やアイデアは[Discord](https://nimbra.me/discord)でどうぞ。

## ライセンス

NimbraはGNU General Public License v3.0以降（[LICENSE](../../LICENSE)）のフリーソフトウェアで、アプリストア向けの追加の許可（[APP_STORE_EXCEPTION.md](../../APP_STORE_EXCEPTION.md)）が付いています。ソースコードが同じライセンスで公開され続ける限り、誰でもNimbraやそのフォークをApp Store、Google Play、Microsoft Storeで配布できます。この変更より前にリリースされたバージョンはMITライセンスでした（[../license-history/MIT-LICENSE.txt](../license-history/MIT-LICENSE.txt)）。
