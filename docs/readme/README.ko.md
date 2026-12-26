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
    <a href="README.zh-Hans.md">简体中文</a> ·
    <strong>한국어</strong> ·
    <a href="README.md">더 보기</a>
  </p>

  <p><strong>눈부시게 빠른 메일. 군더더기 없이.</strong></p>

  <p>
    macOS, Windows, Linux용 네이티브 이메일 클라이언트로, Rust로 작성되었고 <a href="https://www.gpui.rs">GPUI</a>로 GPU에서 그려집니다.<br />
    모든 동작은 키 하나로, 메일은 내 컴퓨터에 머물고, 요청하지 않은 것은 하나도 들어 있지 않습니다.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 이상" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 및 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 이상" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=flat" alt="GPL-3.0 라이선스" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">기능</a> ·
    <a href="#install">설치</a> ·
    <a href="#keys">단축키</a> ·
    <a href="#privacy">개인정보 보호</a> ·
    <a href="../../docs/guide.md">가이드</a> ·
    <a href="../../CONTRIBUTING.md">기여하기</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbra 창: 분할 받은 편지함, 메일함, 라벨이 있는 사이드바, 스레드 목록, 열려 있는 이메일." width="100%" />
  </picture>
</p>

<a id="features"></a>

## 기능

- **본래 빠릅니다.** GPU 네이티브 Rust, Electron 없음.
- **모든 것을 키 하나로.** `E` 완료, `H` 알림, `R` 답장, `⌘K` 전체.
- **모든 계정을 한 곳에.** 한 번에 검색.
- **[스페이스](https://nimbra.me/spaces).** 업무, 개인 등마다 자체 받은 편지함.
- **분할 받은 편지함.** 기본, 업데이트, 프로모션, 소셜을 개수와 함께.
- **다시 알림과 리마인더,** 보내기 취소, 나중에 보내기.
- **프라이버시.** 메일은 내 컴퓨터에 암호화되어 오프라인에서도 작동.
- **[AI 글쓰기 도우미](https://nimbra.me/ai).** 고른 모델로, 원할 때까지 꺼짐.
- **[어시스턴트](https://nimbra.me/assistants).** Claude, Cursor, MCP 앱을 허용한 계정에서.
- **라이트와 다크 [테마](https://nimbra.me/themes),** 그리고 [커뮤니티 테마](https://themes.nimbra.me/).
- **내 언어로,** 시스템 언어를 따릅니다.
- **[모두를 위한 접근성](https://nimbra.me/accessibility).** 스크린 리더와 키보드, 어디서나.

[모든 기능 보기](../../docs/guide.md#features)

## 테마

밝은 모드와 어두운 모드를 모두 갖춘 열 가지 색 조합, 그리고 원하는 대로 배치하는 목록: 읽기 패널 옆에 두거나 창 전체에 펼칠 수 있고, 밀도는 세 가지입니다. 모두 설정 › 화면 모드에 있습니다. [nimbra.me/themes에서 모두 써 보세요](https://nimbra.me/themes).

### 레이아웃

<table>
  <tr>
    <th>목록 오른쪽</th>
    <th>분할 안 함</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nimbra-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nimbra-light.webp" alt="읽기 패널 옆의 목록, 기본 밀도." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/layout-no-split-dark.webp" />
        <img src="https://nimbra.me/readme/themes/layout-no-split-light.webp" alt="창 전체에 펼친 목록, 한 줄에 대화 하나(여유 있게)." width="100%" />
      </picture>
    </td>
  </tr>
</table>

### 색상

<table>
  <tr>
    <th>Nimbra</th>
    <th>Mono</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nimbra-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nimbra-light.webp" alt="Nimbra 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/mono-dark.webp" />
        <img src="https://nimbra.me/readme/themes/mono-light.webp" alt="Mono 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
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
        <img src="https://nimbra.me/readme/themes/one-light.webp" alt="One 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nord-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nord-light.webp" alt="Nord 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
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
        <img src="https://nimbra.me/readme/themes/jetbrains-light.webp" alt="JetBrains 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/meridian-dark.webp" />
        <img src="https://nimbra.me/readme/themes/meridian-light.webp" alt="Meridian 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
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
        <img src="https://nimbra.me/readme/themes/catppuccin-light.webp" alt="Catppuccin 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/tokyonight-dark.webp" />
        <img src="https://nimbra.me/readme/themes/tokyonight-light.webp" alt="Tokyo Night 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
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
        <img src="https://nimbra.me/readme/themes/gruvbox-light.webp" alt="Gruvbox 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/rosepine-dark.webp" />
        <img src="https://nimbra.me/readme/themes/rosepine-light.webp" alt="Rosé Pine 색상의 Nimbra: 사이드바, 목록, 열어 둔 뉴스레터." width="100%" />
      </picture>
    </td>
  </tr>
</table>

더 많은 테마를 원하시나요? [커뮤니티 테마를 둘러보거나](https://themes.nimbra.me/) 직접 만든 테마를 공유해 보세요.

## 계정

| 계정 | Nimbra의 연결 방식 |
| --- | --- |
| Gmail, Google Workspace | Google이 Nimbra를 검토하는 동안 [앱 암호](https://nimbra.me/help/app-passwords#gmail)로 IMAP 및 SMTP 사용. 이전에 Google로 로그인한 계정은 계속 Gmail API 사용 |
| Outlook.com, Hotmail, Microsoft 365 | IMAP 및 SMTP, Microsoft로 로그인(OAuth, XOAUTH2) |
| Fastmail, Stalwart, 모든 JMAP 서버 | JMAP, API 토큰 또는 암호 사용 |
| iCloud, Yahoo, Zoho, 그 밖의 모든 서비스 | IMAP 및 SMTP, 암호 또는 앱 암호 사용 |

서버가 지원하면 새 메일이 바로 도착하고(IMAP IDLE, JMAP push), 바뀐 부분만 가져옵니다(CONDSTORE). 암호와 로그인 정보는 시스템의 키체인에 보관됩니다. 아직 지원하지 않는 것: POP3, 그리고 EWS나 ActiveSync를 통한 Exchange 서버. 자세한 내용은 [메일 연결하기](../../docs/accounts.md)에 있습니다.

<a id="install"></a>

## 설치

- **Mac**(macOS 12 이상): [`Nimbra.dmg`](https://nimbra.me/download) 또는 `brew install --cask nimbra-mail/tap/nimbra`
- **Windows**(10 및 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows가 알 수 없는 게시자에 대해 경고할 수 있습니다. **추가 정보**를 누른 다음 **실행**을 누르세요.
- **Linux**(Ubuntu 24.04 이상, Debian, x86_64 및 arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`
- **Fedora 40 이상, openSUSE Tumbleweed:** `sudo dnf install ./nimbra-<version>-1.<arch>.rpm`(openSUSE에서는 `zypper install`)
- **Arch, Manjaro, EndeavourOS, Arch Linux ARM:** [nimbra.me/downloads](https://nimbra.me/downloads)에 나온 대로 Nimbra 저장소를 한 번 추가한 다음 `sudo pacman -Syu nimbra-bin`을 실행하세요. 또는 릴리스의 `PKGBUILD`를 내려받아 `makepkg -si`를 실행하세요.
- **어떤 배포판이든, 설치 없이:** 릴리스의 AppImage(`nimbra-<version>-linux-<arch>.AppImage`, WPE WebKit 내장): `chmod +x`로 실행 권한을 준 다음 실행하세요. glibc 2.35 이상이 필요합니다(Ubuntu 22.04, Debian 12, Fedora 36 이상).
- **또는** 릴리스의 tarball을 받은 다음 `./install.sh`(`~/.local`에 설치, root 불필요).

Nimbra는 Mac과 Windows에서는 스스로 업데이트되고, Linux에서는 시스템 업데이트로 업데이트됩니다. .deb와 .rpm은 Nimbra 저장소를 추가하고(apt, dnf, zypper), Arch에서는 `pacman -Syu`로 새 버전을 받으며, AppImage와 tarball로 설치한 Nimbra는 스스로 업데이트됩니다. 모든 Linux 패키지와 저장소는 `DFD9 A1F5 CE28 3D88 4C38 6096 E9C5 9CB2 22B3 28D5` 키로 서명됩니다. 알파 단계이므로 다듬어지지 않은 부분이 있을 수 있습니다. Gmail, Microsoft, IMAP, JMAP 연결은 [메일 연결하기](../../docs/accounts.md)에서, 새로운 내용은 [CHANGELOG.md](../../CHANGELOG.md)에서, 직접 빌드하는 방법은 [Nimbra 개발하기](../../docs/development.md)에서 확인하세요.

<a id="keys"></a>

## 단축키

| 키 | 동작 |
| --- | --- |
| `J` / `K` | 다음 / 이전 스레드 |
| `E` | 완료로 표시 |
| `H` | 다시 알림 |
| `R` / `C` | 답장 / 새로운 메시지 |
| `/` | 검색 |
| `⌘K` | 입력해서 어떤 동작이든 |
| `?` | 모든 단축키 |

모든 키는 **설정 › 단축키**에서 바꿀 수 있습니다. 전체 목록은 [docs/keys.md](../../docs/keys.md)에 있습니다.

<a id="privacy"></a>

## 개인정보 보호

- **Nimbra 서버는 없습니다.** Nimbra는 메일 서버와 직접 통신합니다.
- **저장된 데이터는 암호화되며,** 로그인 정보와 키는 키체인(Windows에서는 자격 증명 관리자, Linux에서는 로그인 키링)에 보관됩니다.
- **철저히 제한된 이메일:** 스크립트는 실행하지 않고, 외부에서 불러오는 것은 이미지뿐이며, 읽기 도우미에서는 요청할 때만 이미지를 표시합니다.
- **어시스턴트는 내가 원할 때만.** 기본으로 꺼져 있고 로컬에서만 작동하며, 어시스턴트가 읽은 메일은 해당 제공업체로 전달됩니다.
- **익명 사용 횟수만:** 하루에 몇 대의 컴퓨터가 Nimbra를 여는지를 앱과 시스템 버전과 함께 보냅니다. 사용자나 메일에 관한 정보는 전혀 없습니다. **설정 › 개인정보 보호 및 보안**에서 끌 수 있으며, 코드는 [`src/usage.rs`](../../src/usage.rs)가 전부입니다.

텔레메트리 이벤트를 포함한 모든 세부 사항은 [개인정보 보호 및 보안](../../docs/privacy.md)에 있습니다.

## 문서

- [Nimbra 사용하기](../../docs/guide.md): 읽기, 정리하기, 다시 알림, 차단, 작성하기
- [키보드 단축키](../../docs/keys.md)
- [메일 연결하기](../../docs/accounts.md)
- [개인정보 보호 및 보안](../../docs/privacy.md)
- [어시스턴트(MCP)](../../docs/assistants.md)
- [Nimbra 개발하기](../../docs/development.md) 및 [테스트](../../docs/testing.md)

## 기여하기

버그 수정은 언제든 환영합니다. 더 큰 변경이라면 먼저 토론을 시작해 주세요. 실행 방법과 좋은 변경의 기준은 [CONTRIBUTING.md](../../CONTRIBUTING.md)에, 번역을 돕는 방법은 [번역](../../CONTRIBUTING.md#translations)에 있습니다. 보안 문제를 발견하셨나요? 비공개로 알려 주세요. [SECURITY.md](../../SECURITY.md)를 참고하세요. 질문이나 아이디어가 있다면 [Discord](https://nimbra.me/discord)에서 이야기해 주세요.

## 라이선스

Nimbra는 GNU General Public License v3.0 이상([LICENSE](../../LICENSE))에 따른 자유 소프트웨어이며, 앱 스토어를 위한 추가 허가([APP_STORE_EXCEPTION.md](../../APP_STORE_EXCEPTION.md))가 있습니다. 소스 코드가 같은 라이선스로 계속 공개되는 한, 누구나 App Store, Google Play 또는 Microsoft Store를 통해 Nimbra나 그 포크를 배포할 수 있습니다. 이 변경 이전에 출시된 버전은 MIT 라이선스였습니다([../license-history/MIT-LICENSE.txt](../license-history/MIT-LICENSE.txt)).
