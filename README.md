# agoo-rig

Windows 초기 세팅 시 PowerShell 한 줄로 개인 워크스페이스 폴더 구조와 커스텀 아이콘·한글 표시명을 자동 구성하는 단일 바이너리 CLI.

## 실행 방법

```powershell
irm https://raw.githubusercontent.com/agradra/agoo-rig/main/run.ps1 | iex
```

## 생성되는 폴더 구조

- `%USERPROFILE%\Develop` (`개발`)
  - `Game`, `Hardware`, `Invest`, `Lab`, `Mobile`, `Support`, `Tool`, `Web`
  - `Archive` (`아카이브`)
  - `Temp` (`임시`)
- `%USERPROFILE%\Custom` (`커스텀`)
- `%USERPROFILE%\School` (`학교`)

## 로컬 빌드 및 테스트

```powershell
# 드라이런 (변경 없이 미리보기)
mise exec -- cargo run -- --dry-run

# 임시 폴더에서 테스트
mise exec -- cargo run -- --base-dir "$env:TEMP\agoo-rig-test"

# 릴리즈 빌드
mise exec -- cargo build --release

# Git 훅 활성화 (다른 PC에서 클론 후 1회 실행)
git config core.hooksPath .githooks
```
