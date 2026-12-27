# Changelog

이 프로젝트의 주요 변경 사항을 버전별로 기록합니다.

## [0.2.3] - 2026-12-27

### Changed
- 아이콘 자산 전체 내용 해시(`ICONS_HASH`) 기반 하위 폴더(`%LOCALAPPDATA%\agoo-rig\icons\<hash>\`)로 추출하도록 변경하여, 아이콘 업데이트 시 탐색기를 재시작하지 않고도 Windows 아이콘 캐시를 우회해 즉시 반영되도록 개선
- 실행 완료 시 `SHChangeNotify(SHCNE_ASSOCCHANGED)` 및 `ie4uinit.exe -show` 호출과 구버전 아이콘 폴더/파일 자동 정리 로직 추가

## [0.2.2] - 2026-12-27

### Fixed
- `Cargo.toml` 버전을 `0.2.2`로 갱신하고, GitHub Actions 릴리즈 워크플로우(`.github/workflows/release.yml`)가 빌드 전 커밋 메시지의 버전을 `Cargo.toml`에 자동 동기화하도록 수정하여 CLI 출력 버전 불일치 해결

## [0.2.1] - 2026-12-27

### Changed
- `100×100` 단일 해상도였던 아이콘 9개(`school.ico` 및 `dev_detail` 하위 `Game`, `Hardware`, `Invest`, `Lab`, `Mobile`, `Tool`, `Web`, `_Archive`)를 `256×256` 업스케일링이 포함된 9단계 멀티 해상도(`16`~`256px`, 32bpp PNG) `.ico` 규격으로 통일하여 Windows 탐색기 큰 아이콘 보기에서 사각형 테두리가 생기지 않도록 개선

## [0.2.0] - 2026-12-14

### Added
- `%USERPROFILE%\School` (`학교`) 최상위 폴더 및 전용 아이콘(`school.ico`) 추가

## [0.1.2] - 2026-12-14

### Changed
- `Develop` 하위 아카이브·임시 폴더의 실제 영문 경로명에서 언더스코어(`_`) 제거 (`_Archive` → `Archive`, `_Temp` → `Temp`)
- `README.md`의 폴더 구조 문서 업데이트

## [0.1.1] - 2026-12-14

### Changed
- `README.md` 실행 방법 섹션의 안전성 안내 문구 정리

## [0.1.0] - 2026-12-14

### Added
- Windows 워크스페이스 폴더 자동 구성 CLI(`agoo-rig`) 초기 릴리즈
  - `%USERPROFILE%\Develop` (`개발`), `%USERPROFILE%\Custom` (`커스텀`) 생성 및 커스텀 아이콘 적용
  - `Develop` 하위 10개 폴더(`Game`, `Hardware`, `Invest`, `Lab`, `Mobile`, `Support`, `Tool`, `Web`, `_Archive`(`아카이브`), `_Temp`(`임시`)) 생성 및 아이콘 적용
  - 탐색기 좌측 바(16/20/24px)와 기본 보기(32~256px)에 각각 대응하는 멀티 해상도 `dev.ico` 임베딩
- 비파괴 & 멱등성 처리: 기존 폴더 및 내부 파일을 보존하며 UTF-16 LE(BOM) `desktop.ini`와 Win32 폴더/파일 속성(`+R`, `+H +S`)만 안전하게 갱신 후 `SHChangeNotify`로 탐색기 즉시 반영
- `--dry-run` 및 `--base-dir <PATH>` 테스트용 CLI 옵션 지원
- PowerShell 원라인 실행 부트스트래퍼(`run.ps1`, 실행 후 임시 바이너리 자동 삭제)
- `main` 푸시 시 커밋 메시지의 버전(`vX.Y.Z`)으로 Windows 릴리즈 바이너리를 자동 빌드·배포하는 GitHub Actions 워크플로우(`.github/workflows/release.yml`)
