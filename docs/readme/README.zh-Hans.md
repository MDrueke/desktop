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
    <a href="README.ja.md">日本語</a> ·
    <strong>简体中文</strong> ·
    <a href="README.md">更多</a>
  </p>

  <p><strong>极速邮件，毫无臃肿。</strong></p>

  <p>
    适用于 macOS、Windows 和 Linux 的原生邮件客户端，用 Rust 编写，借助 <a href="https://www.gpui.rs">GPUI</a> 在 GPU 上绘制。<br />
    每个操作只需一个键，你的邮件留在你的电脑上，里面没有任何你没要求的东西。
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 或更高版本" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 和 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux：Ubuntu 24.04 或更高版本" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=flat" alt="GPL-3.0 许可证" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">功能</a> ·
    <a href="#install">安装</a> ·
    <a href="#keys">快捷键</a> ·
    <a href="#privacy">隐私</a> ·
    <a href="../../docs/guide.md">指南</a> ·
    <a href="../../CONTRIBUTING.md">参与贡献</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbra 的窗口：侧边栏里有分类收件箱、邮箱和标签，旁边是对话列表和一封打开的邮件。" width="100%" />
  </picture>
</p>

<a id="features"></a>

## 功能

- **天生就快。** 原生 Rust，GPU 绘制，不用 Electron。
- **一个键搞定一切。** `E` 完成，`H` 延后，`R` 回复，`⌘K` 任意操作。
- **所有账户，一个收件箱。** 一次搜索全部。
- **[空间](https://nimbra.me/spaces)。** 工作、个人等，各有自己的收件箱。
- **分类收件箱。** 主要、动态、推广、社交，各有计数。
- **延后和提醒，** 撤销发送和稍后发送。
- **私密。** 邮件留在你的电脑上，加密保存，离线可用。
- **[AI 写作助手](https://nimbra.me/ai)。** 用你选的模型，不开启就不用。
- **[助手](https://nimbra.me/assistants)。** Claude、Cursor 或任何 MCP App，限你允许的账户。
- **浅色和深色[主题](https://nimbra.me/themes)，** 还有[社区主题](https://themes.nimbra.me/)。
- **说你的语言，** 跟随系统设置。
- **[人人可用](https://nimbra.me/accessibility)。** 读屏软件和键盘，处处支持。

[它能做的一切](../../docs/guide.md#features)

## 主题

十套配色，每套都有浅色和深色，列表也能按你的习惯排布：放在阅读窗格旁边，或横跨整个窗口，并有三种密度可选。全部在设置 › 外观中。[在 nimbra.me/themes 上逐一试试](https://nimbra.me/themes)。

### 布局

<table>
  <tr>
    <th>列表右侧</th>
    <th>不分栏</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nimbra-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nimbra-light.webp" alt="列表位于阅读窗格旁边，密度为默认。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/layout-no-split-dark.webp" />
        <img src="https://nimbra.me/readme/themes/layout-no-split-light.webp" alt="列表横跨整个窗口，每封邮件占一行（宽松）。" width="100%" />
      </picture>
    </td>
  </tr>
</table>

### 配色

<table>
  <tr>
    <th>Nimbra</th>
    <th>Mono</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nimbra-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nimbra-light.webp" alt="Nimbra 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/mono-dark.webp" />
        <img src="https://nimbra.me/readme/themes/mono-light.webp" alt="Mono 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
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
        <img src="https://nimbra.me/readme/themes/one-light.webp" alt="One 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nord-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nord-light.webp" alt="Nord 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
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
        <img src="https://nimbra.me/readme/themes/jetbrains-light.webp" alt="JetBrains 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/meridian-dark.webp" />
        <img src="https://nimbra.me/readme/themes/meridian-light.webp" alt="Meridian 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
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
        <img src="https://nimbra.me/readme/themes/catppuccin-light.webp" alt="Catppuccin 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/tokyonight-dark.webp" />
        <img src="https://nimbra.me/readme/themes/tokyonight-light.webp" alt="Tokyo Night 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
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
        <img src="https://nimbra.me/readme/themes/gruvbox-light.webp" alt="Gruvbox 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/rosepine-dark.webp" />
        <img src="https://nimbra.me/readme/themes/rosepine-light.webp" alt="Rosé Pine 配色下的 Nimbra：边栏、列表和一封打开的简报。" width="100%" />
      </picture>
    </td>
  </tr>
</table>

还想要更多？[浏览社区主题](https://themes.nimbra.me/)，或分享你自己的主题。

## 账户

| 账户 | Nimbra 如何连接 |
| --- | --- |
| Gmail、Google Workspace | 在 Google 审核 Nimbra 期间，通过 [App 密码](https://nimbra.me/help/app-passwords#gmail)使用 IMAP 和 SMTP；之前已用 Google 登录的账户继续使用 Gmail API |
| Outlook.com、Hotmail、Microsoft 365 | IMAP 和 SMTP，用 Microsoft 登录（OAuth、XOAUTH2） |
| Fastmail、Stalwart、任何 JMAP 服务器 | JMAP，使用 API 令牌或密码 |
| iCloud、Yahoo、Zoho 及其他 | IMAP 和 SMTP，使用密码或 App 密码 |

只要服务器支持，新邮件会立即到达（IMAP IDLE、JMAP push），并且只获取有变化的内容（CONDSTORE）。密码和登录信息保存在系统的钥匙串中。暂不支持：POP3，以及通过 EWS 或 ActiveSync 连接的 Exchange 服务器。详情见[连接你的邮件](../../docs/accounts.md)。

<a id="install"></a>

## 安装

- **Mac**（macOS 12+）：[`Nimbra.dmg`](https://nimbra.me/download)，或 `brew install --cask nimbra-mail/tap/nimbra`
- **Windows**（10 和 11）：[`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest)。Windows 可能会提示发布者未知：选择**更多信息**，然后选择**仍要运行**。
- **Linux**（Ubuntu 24.04+、Debian；x86_64 和 arm64）：`sudo apt install ./nimbra_<version>_<arch>.deb`
- **Fedora 40+、openSUSE Tumbleweed：**`sudo dnf install ./nimbra-<version>-1.<arch>.rpm`（openSUSE 上用 `zypper install`）
- **Arch、Manjaro、EndeavourOS、Arch Linux ARM：**按 [nimbra.me/downloads](https://nimbra.me/downloads) 上的说明添加一次 Nimbra 的软件源，然后运行 `sudo pacman -Syu nimbra-bin`。也可以下载该版本的 `PKGBUILD`，然后运行 `makepkg -si`。
- **任意发行版，无需安装：**该版本的 AppImage（`nimbra-<version>-linux-<arch>.AppImage`，内含 WPE WebKit）：用 `chmod +x` 赋予执行权限后直接运行。需要 glibc 2.35 或更新版本（Ubuntu 22.04、Debian 12、Fedora 36 及更新版本）。
- **或者**下载该版本的 tar 压缩包，然后运行 `./install.sh`（安装到 `~/.local`，无需 root）。

Nimbra 在 Mac 和 Windows 上会自动更新，在 Linux 上则随系统更新：.deb 和 .rpm 包会添加 Nimbra 的软件源（apt、dnf、zypper），Arch 上通过 `pacman -Syu` 获取新版本，AppImage 和从 tar 压缩包安装的 Nimbra 会自动更新。所有 Linux 软件包和软件源都使用密钥 `DFD9 A1F5 CE28 3D88 4C38 6096 E9C5 9CB2 22B3 28D5` 签名。目前处于 Alpha 阶段：难免有些粗糙。[连接你的邮件](../../docs/accounts.md)介绍了 Gmail、Microsoft、IMAP 和 JMAP，[CHANGELOG.md](../../CHANGELOG.md) 列出了更新内容，[开发 Nimbra](../../docs/development.md) 说明了如何自己构建。

<a id="keys"></a>

## 快捷键

| 按键 | 操作 |
| --- | --- |
| `J` / `K` | 下一个/上一个对话 |
| `E` | 标记为完成 |
| `H` | 延后 |
| `R` / `C` | 回复/新邮件 |
| `/` | 搜索 |
| `⌘K` | 输入即可执行任何操作 |
| `?` | 所有快捷键 |

每个按键都可以在**设置 › 快捷键**中更改。完整列表见 [docs/keys.md](../../docs/keys.md)。

<a id="privacy"></a>

## 隐私

- **没有 Nimbra 服务器。** Nimbra 直接与你的邮件服务器通信。
- **数据加密存储，** 登录信息和密钥保存在钥匙串中（Windows 上为凭据管理器，Linux 上为登录密钥环）。
- **邮件严格受限：** 不运行脚本，除图片外不加载任何远程内容，在阅读器中只有你要求时才显示图片。
- **助手只在你同意时启用。** 默认关闭，仅限本地；助手读取的邮件会发送给它的提供商。
- **只有匿名使用计数：** 每天有多少台电脑打开 Nimbra，附带 App 和系统版本。不含任何关于你或你邮件的信息。可在**设置 › 隐私与安全性**中关闭；全部代码就在 [`src/usage.rs`](../../src/usage.rs) 里。

[隐私与安全](../../docs/privacy.md)包含所有细节，包括遥测事件本身。

## 文档

- [使用 Nimbra](../../docs/guide.md)：阅读、整理、延后、屏蔽、写邮件
- [键盘快捷键](../../docs/keys.md)
- [连接你的邮件](../../docs/accounts.md)
- [隐私与安全](../../docs/privacy.md)
- [助手（MCP）](../../docs/assistants.md)
- [开发 Nimbra](../../docs/development.md) 和[测试](../../docs/testing.md)

## 参与贡献

欢迎修复 bug；更大的改动请先发起讨论。[CONTRIBUTING.md](../../CONTRIBUTING.md) 介绍了如何运行项目以及好的改动是什么样子，[翻译](../../CONTRIBUTING.md#translations)介绍了如何帮忙翻译。发现安全问题？请私下报告：见 [SECURITY.md](../../SECURITY.md)。有问题或想法？来 [Discord](https://nimbra.me/discord) 和我们聊聊。

## 许可证

Nimbra 是自由软件，采用 GNU General Public License v3.0 或更高版本（[LICENSE](../../LICENSE)）授权，并附有面向应用商店的额外许可（[APP_STORE_EXCEPTION.md](../../APP_STORE_EXCEPTION.md)）：只要源代码继续以相同的许可证提供，任何人都可以通过 App Store、Google Play 或 Microsoft Store 发布 Nimbra 或其分支。此次变更之前发布的版本采用 MIT 许可证（[../license-history/MIT-LICENSE.txt](../license-history/MIT-LICENSE.txt)）。
