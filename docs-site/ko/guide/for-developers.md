---
title: 후드 아래
description: Deepsand 뒤에 있는 아키텍처, 격리, 권한 흐름, 네트워킹 및 명령줄 도구입니다.
---

# 후드 아래

이 페이지는 시스템의 기술적 형태를 원하는 개발자를 위한 것입니다. 쉬운 언어 설명을 찾고 있다면 [Deepsand이란 무엇입니까?](./what-is-deepsand)으로 시작하세요.

## 건축학

Deepsand은 세 가지 주요 레이어로 구성된 Tauri 데스크톱 앱입니다.

- **창문**은 SolidJS 인터페이스입니다. 상태를 렌더링하고 의도를 보냅니다. 그것은 정책을 결정하지 않습니다.
- **타우리층**은 데스크톱 명령을 노출하고 동일한 명령 표면을 원격 클라이언트용 루프백 HTTP 서버로 변환합니다.
- **`deepsand-core`**이 규칙을 소유합니다. 경로 유효성 검사, `docker run` 계획, 권한 브로커, 송신 프록시, 암호화된 비밀 저장소 및 상태 저장소가 모두 여기에 있습니다.

데스크톱 앱과 명령줄 드라이버 `deepsandctl`은 동일한 코어를 사용하므로 보안 결정 시 서로 분리될 수 없습니다.

## 에이전트 미리보기

MCP 브리지는 프로젝트의 해결 모드가 활성화되면 두 가지 표시 도구를 노출합니다. 정적 페이지의 경우 `deepsand_present_html`, 단일 이미지 또는 캐러셀의 경우 `deepsand_show_image`입니다. `deepsand_core::presentation`은 에이전트와 권한 있는 창 사이의 게이트입니다.

모듈은 HTML을 삭제하고, iframe 문서와 해당 CSP를 빌드합니다. `/workspace` 또는 권한 부여 내부의 이미지 경로를 확인합니다. 이미지 형식과 전체 크기를 확인하고, 그리고 액션 답변을 검증합니다. 창은 빈 샌드박스 iframe에서 HTML을 렌더링하고 기본적으로 그 외부에서 작업을 렌더링합니다. 두 도구 모두 동일한 기본 컨트롤을 허용합니다. 버튼 및 텍스트 필드의 경우 `actions` 그리고 `questions`는 하나의 선택적인 의견이나 일련의 질문에 대한 약어입니다. 프레젠테이션 답변에는 입력된 모든 값이 포함됩니다. 캐러셀에 대해 선택된 이미지 인덱스 및 개수, 이는 권한 결정이 아닌 모델에 대한 데이터입니다.

표시 도구는 프로젝트별 3가지 상태 기능(기본값/활성화/비활성화)이며 권한 요청 대기열의 일부가 아닙니다. `Default`은 사용자 정의 전역 기본값을 먼저 해결하고 Deepsand의 내장 기본값을 두 번째로 해결합니다. 이미지 표시의 내장 기본값은 켜져 있고 HTML 미리보기는 꺼져 있습니다. 명시적인 프로젝트 답변이 두 가지 모두에서 승리합니다. 하나를 차단하면 해당 프로젝트에 대해 비활성화된 기능이 저장되고 대기 중인 프레젠테이션에 즉시 응답합니다.

`deepsand_show_image`은(는) 활성 작업에 대해 `task_review: { task_id }`도 허용합니다. 인수 유효성 검사기는 `task_id`만 허용합니다. 라벨, 색상, 결과 필드, 승인 플래그 및 그에 따른 버튼 작업은 거부됩니다. 창은 고정된 호스트 소유 완료 버튼을 렌더링합니다. `validate_answer_with_task_review`에는 호스트가 보낸 결과(`complete` 또는 `not_complete`)가 필요하지만 에이전트가 제공한 작업 ID는 거부됩니다. 호스트는 `complete_task` 또는 `decline_task`을 통해 결정을 적용하고, 작업 스냅샷을 다시 작성하고 `task_review: { task_id, outcome }`을 브리지에 반환합니다.

## 작업, 하위 에이전트 및 완료 정책

프로젝트 작업은 다음 위치에 있습니다. `crates/deepsand-core/src/tasks.rs` 제한된 것으로 `Project::tasks` 4가지 지속 상태가 있는 목록(`pending`, `submitted`, `waiting`, `done`) 및 소유권에 대한 추가 필드, 결과, 상태를 건너뛰고, 첨부 파일 및 완료 재정의. MCP 브리지는 `deepsand_tasks_list`을 통해 대기열을 노출합니다. `deepsand_task_claim`, `deepsand_task_add`, `deepsand_task_complete`, `deepsand_task_skip`, `deepsand_task_ask` 및 `deepsand_suggest_tasks`. 작업 도구를 변경하면 `requests/tasks/` 아래에 작업 파일이 게시됩니다. 브로커 감시자가 이를 검증하고, `Store::apply_task_action`을 통해 적용하고, `state/tasks.json`을 다시 쓰고 `responses/tasks/` 아래에 결과를 씁니다. 이는 데이터 작업입니다. 권한 대화 상자를 열거나 샌드박스를 동결하거나 권한이 되지 않습니다.

완료 승인은 전역 기본값(`AppSettings::task_completion_policy`, 기본값 `silent`) 및 선택적 작업별 재정의(`TaskItem::completion_policy`, `None`이 상속됨). `Store::apply_task_action`은 전역 기본값을 `tasks::apply_action`에 전달합니다. 유효 정책이 `image-approval`인 경우 샌드박스의 `deepsand_task_complete`을 거부하고 `task_review`을 사용하여 모델을 `deepsand_show_image`으로 지정합니다. `review_declined` 플래그는 **작업이 완료되지 않음으로 표시** 결정 후 이후 검토에서 승인될 때까지 완료를 차단합니다. 운영자 고유의 **완료로 표시** 작업과 작업 검토 버튼은 호스트 작업이므로 에이전트 정책을 우회합니다. `TaskSnapshot`에는 `default_completion_policy`과 각 작업의 재정의가 포함되어 브리지가 효과적인 규칙을 표시할 수 있습니다. 전역 설정을 변경하면 모든 프로젝트의 스냅샷이 다시 동기화됩니다.

DeepCode 0.8은 동일한 CLI 프로세스 내의 세션으로 하위 에이전트를 실행합니다. `runtime/bin/patch-deepcode-agents.mjs`은 에이전트 트리와 제한된 최근 성적표 피드를 `requests/activity/agents.json` 및 `requests/activity/feeds/<sessionId>.json`에 게시합니다. 호스트는 이를 신뢰할 수 없는 샌드박스 데이터로 확인합니다. **자치령 대표** 탭은 트리 및 읽기 전용 피드를 렌더링하고 샌드박스 읽기 전용 `state/agents/focus.json`에 포커스 요청을 씁니다. CLI의 포커스 감시자는 라이브 트리에 대해 유효성을 검사합니다. 상담원 탭과 터미널 탭은 하나의 CLI 세션과 하나의 PTY를 공유합니다. 다른 하위 에이전트에 초점을 맞추면 두 번째 에이전트를 시작하는 대신 보기가 전환됩니다.

## 외관과 소리

테마 및 사운드 설정은 자정 테마 또는 무음을 유지하는 기본값을 갖는 추가 `AppSettings` 필드입니다. 테마는 창 전용 CSS 및 캔버스 레이어입니다. 프루티거 에어로 버블, T-Rex Runner 캔버스와 Vaporwave 장면은 장식적입니다. 테마 모션으로 비활성화할 수 있습니다. 샌드박스에 영향을 주지 않으며, 마운트, 네트워크 정책 또는 도구 선택. T-Rex 캔버스는 4 CSS 픽셀 그리드에서 정수 장치 픽셀로 크기를 조정하고 터미널 오버레이에서 배경 필터를 비활성화하여 스프라이트 가장자리가 분수 Windows 디스플레이 크기 조정에서 선명하게 유지됩니다. 사운드 효과는 내장된 사전 설정이나 Deepsand의 데이터 디렉터리에 저장된 업로드된 오디오의 창에서 재생됩니다. 이는 알림 기본 설정이며 샌드박스 경계를 넘지 않습니다.

## 하나의 프로젝트, 하나의 컨테이너

각 프로젝트는 자체 Docker 컨테이너와 자체 상태 볼륨을 갖습니다. 프로젝트 디렉터리는 `/workspace`에 마운트됩니다. 다른 호스트 디렉터리에는 명시적인 권한 부여가 필요합니다.

`policy::plan_run`은 완전한 `docker run` argv를 한 곳에서 빌드합니다. 활동 탭에는 마운트, 기능, 네트워크 모드 및 읽기 전용 경로를 포함한 정확한 계획이 표시됩니다.

컨테이너는 의도적으로 제한됩니다.

- 루트 파일 시스템은 읽기 전용입니다. `/tmp` 및 `/run`에 대한 크기의 tmpfs 마운트를 사용합니다.
- 응답 스풀과 상태 디렉터리는 읽기 전용으로 마운트됩니다.
- 컨테이너 런타임 소켓은 이름으로 거부됩니다.
- DeepCode 실행 전에 기능이 삭제됩니다. `no-new-privileges`이 설정되었습니다.
- 컨테이너 런타임 소켓 및 기타 금지된 마운트는 더 약한 계획을 생성하는 대신 페일클로즈됩니다.

## 유휴, 절전 및 복원 요청

유휴 상태는 보안 결정이 아닌 `deepsand_core::idle`의 리소스 결정입니다. 5분 동안 컨테이너를 일시 중지합니다. 모든 샌드박스가 이미 일시 중지된 상태에서 30분 동안 Docker Desktop을 중지하세요. 첫 번째 단계에는 운영자의 조용한 시계와 `runtime/bin/patch-deepcode-activity.mjs`이 작성한 활동 보고서가 필요합니다. 보류 중인 팝업은 운영자가 조용할 때 요청 자체 RFC 3339 `created_at`을 시계로 사용합니다. `note_popup_activity`은 팝업 내부의 포인터 또는 키 이벤트에서 해당 시계를 재설정합니다. 누락되거나 오래되었거나 바쁜 증거는 샌드박스가 계속 깨어 있음을 의미합니다.

명시적인 종료 경로는 동일한 메커니즘을 재사용합니다. `AppSettings::stop_docker_on_quit` 켜짐 - 기본값 - 데스크탑으로 종료, 트레이가 종료되었습니다. 실제 창을 닫으면 Docker Desktop 중지를 요청합니다. `shutdown_cleanup`은 한 번만 요청한다고 주장하며, 세션이 끝날 때마다 고아가 사라지고 프로브가 Docker Desktop이 아니거나 컨테이너 인벤토리가 비어 있지 않으면 거부합니다. `docker desktop stop`은 머신의 모든 컨테이너를 종료하기 때문입니다. 요청은 종료 후크가 아닌 플래그이므로 업데이트를 다시 시작해도 설정되지 않습니다. 15초 정도 기다리면 정류장에 도착합니다. 동일한 `idle-docker-stopped` 마커가 다음 실행 보고서 `idle_sleep`을 만들고 첫 번째 실행에서 Docker Desktop을 시작합니다.

유휴 세션이 중지되기 전에 `stop_broker`은 응답되지 않은 요청 ID를 호스트 전용 `deferred-requests.json` 사이드카에 기록합니다. 요청 파일은 스풀에 유지됩니다. 다음 실행 시 마지막 대화가 재개됩니다. 브로커는 `deferred: true`으로 각 요청을 다시 공지합니다. `deepsand_check_request`은 수집기로 유지됩니다. 복원된 팝업에 응답하면 재생 프롬프트가 대기열에 추가됩니다. CLI이 바쁘지 않은 프롬프트에 도달하면 호스트는 이를 새로운 사용자 차례로 제출합니다. 일시 중단된 MCP 통화 자체는 재생되지 않습니다. 요청 파일은 `deferred`을 요구할 수 없으며 사이드카는 샌드박스가 읽기 전용으로 보는 상태 디렉터리에 있습니다.

활동 보고서에는 `turnBusy`도 포함됩니다. `busy`과 별개: `busy`에는 백그라운드 프로세스가 포함됩니다. `turnBusy`은 이를 제외하지만, 그리고 `promptReady`, 이는 재개된 세션이 로드를 완료하고 프롬프트 입력이 활성 표면인 경우에만 해당됩니다. 재생은 `turnBusy`이 지워지고 `promptReady`(제한됨)이 완료될 때까지 기다립니다. 따라서 실행 중인 개발 서버는 대기 중인 답변을 중지하지 않으며 절반만 로드된 TUI 또는 기본 질문 양식은 결코 준비 프롬프트로 오인되지 않습니다. `spawn_session`은 새 CLI이 존재하기 전에 이미 스풀에 있는 모든 요청을 연기된 것으로 표시합니다. 따라서 `stop_broker`을 실행하지 않은 충돌은 여전히 운영자의 답변을 재생으로 전달합니다. MCP 시간 초과 패치는 또한 재개 시 DeepCode의 후속 보류 중인 배치에서 Deepsand 프롬프트 도구 호출을 필터링합니다. 따라서 복원된 프롬프트는 운영자가 응답한 후에 다시 실행되거나 다시 열리지 않습니다.

## 시작, 자동 계속 및 컨테이너 정리

프로젝트가 시작 시 시작되는지 여부(`auto_resume_on_launch` / 프로젝트별 `resume_on_launch`) 및 시작 시 대화가 계속되는지 여부(`auto_continue_on_start`, 기본적으로 켜져 있으며, 프로젝트별 재정의 포함)은 별도의 결정입니다. `--last`을 사용하는 경우 시작 경로는 `Docker::volume_session_index`(읽기 전용 `/bin/cat` 일회용 컨테이너)을 통해 상태 볼륨에서 DeepCode의 `sessions-index.json`을 읽습니다. `updateTime`이 가장 큰 항목을 선택하고 `deepsand_core::deepcode_state::auto_continue_skip`을 적용합니다. `processing`만, `pending` 및 `failed`은 `/continue`을 얻습니다. `completed`, `interrupted` 및 교환원 대기 상태는 그렇지 않습니다. 읽을 수 없는 인덱스는 추측하는 대신 건너뜁니다. 복원된 팝업 답변, 스풀에 남겨진 요청, 또는 `manual-stop.json` 마커(Ctrl+T로 설정, Esc, 멈추다, 또는 GUI 프롬프트 종료)도 합성 프롬프트를 건너뜁니다. 복원된 프롬프트 또는 팝업 응답은 `promptReady`이 프롬프트 입력이 준비되었다고 보고한 경우에만 제출됩니다. 텍스트와 Enter가 별도로 전송되고 CLI이 이를 통합하는 경우 제한적인 재시도가 수행됩니다.

컨테이너 정리는 시작 시 직렬화됩니다. `AppState::any_starting()`이 `begin_start`을 보유하는 동안 시작 고아 정리 및 주기적인 스윕 건너뛰기, 다시 확인하기 전에 둘 다 `AppState::cleanup_gate`를 취합니다. 시작 경로는 `check_host_sharing` 주위에 해당 게이트를 보유합니다. 공유 프로브가 `docker create` + `docker cp` 실행되는 동안 바인드 마운트된 컨테이너를 제거하면 Docker Desktop의 파일 공유 레이어가 고정될 수 있습니다. 프로브 시간 초과로 인해 다음 실행을 위해 또 다른 오래된 컨테이너가 남게 됩니다. `Docker::remove_container`은 컨테이너가 실제로 사라졌는지 여부를 반환하며, 제거에 실패하면 컨테이너당 가죽끈을 소비하는 대신 청소가 중지됩니다.

## 첨부 파일, 호스트 상태 및 터미널 입력

`attachments::dropped_file_dir`은 삭제된 파일이 복사되는 위치에 대한 단일 규칙입니다. 작은 파일은 RAM 지원 `/tmp/deepsand-incoming`으로 이동합니다. `TMPFS_ATTACHMENT_MAX_BYTES`(64MiB) 이상의 파일은 영구 상태 볼륨에서 `/home/deepcode/.deepcode/attachments`으로 이동하므로 대규모 업로드로 인해 컨테이너의 메모리가 소진되지 않습니다. 확인을 위해 128MiB 이상의 파일이 먼저 반환되고, 프로젝트 외부 및 대용량 파일 경고가 하나의 대화 상자로 결합됩니다. 일시 중지된 팝업에 업로드하면 호스트 복사본에 대해서만 컨테이너가 해동됩니다. 붙여넣거나 선택한 바이트는 25MB로 제한됩니다.

`runtime/bin/patch-deepcode-prompt-input.mjs`은 내역 탐색 전반에 걸쳐 참조에 전송되지 않은 프롬프트 초안을 유지하고 xterm의 수정된 삭제 시퀀스를 구문 분석하므로 `Ctrl+Delete` 및 `Ctrl+Backspace`는 프롬프트 및 자유 텍스트 답변 보기 모두에서 전체 단어를 삭제합니다. 창은 `Ctrl+F`에 부동 찾기 표시줄을 추가하고 다른 텍스트 입력이 키보드를 소유하지 않는 한 입력된 키를 터미널로 라우팅합니다.

`deepsand_core::deepseek_pricing`은 DeepSeek의 공식 호스트 확인과 UTC 주중 피크 시간대를 소유하고 있습니다. `get_deepseek_pricing`은 시작과 동일한 방식으로 프로젝트의 자격 증명을 확인합니다. 헤더 차트는 해당 기간을 현지 시간으로 변환합니다. 피크 표시와 12시간 형식이 창에 표시되므로 추가 공급자 자격 증명이나 네트워크 요청이 필요하지 않습니다.

Windows에서, `host_health.rs`은 빌드 번호를 읽고, 최근 예상치 못한 종료 이벤트 및 마지막 버그 체크. `deepsandctl doctor` 인쇄하고, 앱은 시작 시 경고를 기록하고 Docker Desktop의 지원되는 빌드 아래에 비차단 경고 대화 상자를 표시합니다.

운영자 측 동작은 [데스크탑 기능](./desktop)을 참조하세요.

## 권한

샌드박스는 추가 액세스를 요청할 수 있지만 이를 승인할 수는 없습니다. 권한 요청은 스풀에 기록됩니다. 호스트 브로커는 이를 검증하고 컨테이너를 일시 중지합니다. 운영자는 요청을 보고 결정합니다.

디렉터리 요청을 승인하면 새 바인드 마운트로 컨테이너가 다시 생성되고 세션이 재개됩니다. 거절은 두 가지 대답 중 하나입니다. 그리고 모델은 다음을 알려줍니다. **다시 묻지 마세요**이 최종입니다. **지금은 아님**은 이번에는 거절하고 모델이 나중에 다시 요청할 수 있다고 말합니다. 최종 거부는 프로젝트에 저장되고 호스트에 의해 시행됩니다. 경로나 그 아래에 있는 어떤 마운트도 생성되지 않습니다. 거부된 호스트는 해당 하위 도메인에 대한 거부 규칙이 됩니다. 차단은 권한에 나열되어 있으며 거기에서 해제할 수 있습니다. 왜냐하면 되돌릴 수 없는 결정은 선택이 아니라 함정이기 때문입니다.

샌드박스에 이미 있는 항목에 대한 요청은 설명과 함께 거부됩니다. 자동 승인 경로는 없습니다. 자동 승인은 운영자가 제공하지 않은 동의이기 때문입니다.

DeepCode은 일반적으로 모든 MCP 도구 호출에 60초 제한을 둡니다. 프롬프트는 대화입니다. 따라서 런타임 패치 `runtime/bin/patch-deepcode-mcp-timeout.mjs`은 해당 제한에서 권한 및 미리 보기 도구를 면제합니다. 다른 모든 MCP 호출은 이를 유지합니다. 동일한 패치는 `getTrailingPendingToolCallMessage`에서 해당 프롬프트 도구를 제거합니다. 따라서 재개된 대화는 이전에 응답하지 않은 프롬프트 통화를 다시 실행하는 대신 중단된 것으로 처리합니다. 브리지는 동일한 호출에서 응답을 기다리고, 중단된 차례는 `notifications/cancelled`을 보내 요청을 철회하므로 팝업이 해당 차례보다 오래 지속될 수 없습니다. `PENDING` 및 `deepsand_check_request`은 답변 지연 및 복원된 팝업에 대한 대체 수단으로 남아 있습니다.

## 비밀 편집

`deepsand_core::redaction`은 프로젝트 비밀, 앱 전체 모델 키 및 프로젝트 자체 키 재정의를 통해 정확한 값 일치자를 빌드합니다. 원시 값, JSON 이스케이프된 형식 및 URL/양식으로 인코딩된 형식과 가장 긴 값이 먼저 일치하고 8자보다 짧은 값은 무시됩니다.

호스트는 샌드박스에 복사한 텍스트 파일에 이를 적용합니다. 작업공간에 이미 있는 파일은 다시 작성되지 않습니다. 이미지의 `runtime/bin/patch-deepcode-redact-model.mjs`은 DeepCode의 OpenAI `fetch`을 래핑합니다. 생성된 `settings.json`에서 `deepsandRedactionNames`을 읽습니다. TLS 이전의 요청 본문만 다시 작성합니다. Authorization 헤더는 모델 호출을 인증하는 것이므로 그대로 유지됩니다.

이는 경계가 아닌 사고 감소입니다. 변환된 값, 매우 짧은 값, 바이너리 또는 압축 파일, 다른 HTTP 클라이언트 또는 이미 이전 단계를 본 공급자는 다루지 않습니다. `PENDING` 및 권한 처리는 별도의 제어로 유지됩니다.

## 네트워킹

네트워크 정책에는 네 가지 모드가 있습니다.

| 모드 | 행동 |
| --- | --- |
| `none` | Deepsand 송신 프록시를 통한 모델 엔드포인트만. |
| `allowlisted` | 모델 엔드포인트, 프록시, 명명된 호스트, 주소 및 포트. |
| `internet` | 컨테이너 내부에서 로컬 및 개인 범위가 차단된 인터넷 액세스. |
| `full` | 로컬 네트워크 차단 없이 인터넷에 액세스할 수 있습니다. |

호스트 이름 항목은 비공개, 루프백, 링크 로컬 및 예약된 결과를 거부하는 프록시에 의해 확인됩니다. 주소 항목은 컨테이너에 의해 직접 적용되며, 이를 통해 데이터베이스 클라이언트 또는 기타 HTTP가 아닌 프로그램이 연결할 수 있습니다. 명명된 포트는 호스트 루프백에만 게시됩니다.

## 비밀 및 업데이트

비밀은 운영 체제 키 저장소에 보관된 키를 사용하여 저장 중에 암호화됩니다. 명령줄 값이 아닌 환경 파일을 통해 컨테이너에 전달되며 샌드박스가 시작될 때만 삽입됩니다.

릴리스 빌드는 서명된 업데이트를 설치하기 전에 확인합니다. 서명 키는 저장소에 저장되지 않습니다.

## 명령줄

`deepsandctl`은 헤드리스 표면을 제공합니다.

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline`은 컨테이너를 시작하지 않고 정확한 `docker run` argv를 인쇄합니다. 이는 변경된 정책을 검토하는 데 유용합니다.

## 더 읽어보세요

- [완전한 보안 모델](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [아키텍처 노트](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [샌드박스 작동 방식](./security)
