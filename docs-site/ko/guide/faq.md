---
title: 자주 묻는 질문
description: 프로젝트, 권한, 데이터 및 업데이트에 대한 짧은 답변입니다.
outline: false
aside: false
---

# 자주 묻는 질문

카테고리를 선택하여 엽니다. 모든 섹션을 다시 닫을 수 있습니다.

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">개인정보 보호, 파일 및 데이터</span>
<span class="faq-topic-copy">샌드박스에서 볼 수 있는 내용, 대화가 진행되는 위치, 부여 변경 내용.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">모델, 키 및 비밀</span>
<span class="faq-topic-copy">모델을 선택하고, 더 적은 비용을 지불하고, 생각하는 노력을 기울이고, 모델 요청에서 자격 증명을 유지합니다.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">프로젝트 및 Docker</span> 실행
<span class="faq-topic-copy">Docker 복구, 오프라인 사용 및 샌드박스 또는 Docker Desktop가 절전 모드로 전환되는 이유.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">미리보기 및 권한</span>
<span class="faq-topic-copy">어시스턴트의 미리보기, 질문 양식 및 샌드박스를 계속 유지하는 요청입니다.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">터미널 및 종료</span>
<span class="faq-topic-copy">줄바꿈, 복사 및 중단, 첨부, 숨겨진 프로세스 없이 떠나기.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">업데이트, 도구 및 보안</span>
<span class="faq-topic-copy">앱을 업데이트하고, 명령줄을 사용하고, 보안 문제를 책임감 있게 보고합니다.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">개인정보 보호, 파일 및 데이터</h2></summary>
<div class="faq-category-body">

### DeepCode는 내 홈 디렉토리를 볼 수 있나요?

아니요. 샌드박스는 `/workspace`의 프로젝트 디렉터리와 명시적으로 부여한 디렉터리를 확인합니다. 호스트 파일 시스템의 나머지 부분은 마운트되지 않습니다.

### 디렉토리 요청을 승인하면 어떻게 되나요?

Deepsand는 디렉터리를 권한 부여로 추가하고 새 마운트가 연결된 컨테이너를 다시 생성한 다음 DeepCode 세션을 재개합니다. 실행 중인 샌드박스는 다시 생성되지 않고는 바인드 마운트를 얻을 수 없습니다.

### 내 대화는 어디에 저장되나요?

대화 기록, 세션, 첨부 파일 및 생성된 기술은 프로젝트별 Docker 볼륨에 저장됩니다. 디스크의 프로젝트 폴더에는 코드와 파일만 포함됩니다.

Deepsand에서 프로젝트를 제거해도 해당 볼륨은 삭제되지 않습니다. 프로젝트의 DeepCode 데이터를 지우면 볼륨은 제거되지만 프로젝트 폴더는 그대로 유지됩니다.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">모델, 키 및 비밀</h2></summary>
<div class="faq-category-body">

### API 키와 비밀은 어디에 저장됩니까?

비밀은 운영 체제의 키 저장소에 보관된 키를 사용하여 저장 중에 암호화되며 시작될 때만 환경 변수로 샌드박스에 주입됩니다. 인터페이스에는 이름과 길이가 표시되며 저장된 값은 표시되지 않습니다.

자격 증명은 호스트 DeepCode 구성에서 상속될 수도 있습니다. 프로젝트 폴더에는 복사되지 않습니다.

### 비밀이 모델로 전송되나요?

알려진 프로젝트 비밀과 모델 API 키는 샌드박스를 떠나기 전에 모델 요청 본문에서 `[SECRET REDACTED]`로 대체됩니다. Deepsand가 복사하는 텍스트 파일은 동일한 방식으로 수정됩니다. 이는 에이전트가 토큰을 에코하거나 `.env` 파일을 첨부하는 일반적인 사고를 포착하지만 이는 보장되지 않습니다. 변환되거나 매우 짧은 값, 바이너리 또는 압축 파일, 모델 클라이언트를 통과하지 못하는 요청은 여전히 통과할 수 있습니다. 모델 요청이 입력되면 작업공간 파일 콘텐츠가 수정됩니다. 디스크의 파일은 변경되지 않으므로 로컬 도구에서 계속 사용할 수 있습니다.

### 각 프로젝트에서 다른 모델을 사용할 수 있나요?

예. 프로젝트는 호스트 구성을 상속하거나 자체 설정에서 모델, 기본 URL 및 자격 증명을 재정의할 수 있습니다. 헤더 선택기는 프로젝트의 모델을 선택할 수도 있습니다. **구성으로 연기**는 프로젝트가 하나를 고정하지 않음을 의미합니다.

### 비용을 낮추려면 어떤 모델을 사용해야 합니까?

대부분의 작업에 플래시 모델을 사용하십시오. Deepsand의 기본값은 `deepseek-v4-flash`로, 일상적인 코딩, 설명 및 편집에 가장 저렴한 선택입니다. 플래시가 확실히 어려움을 겪고 있거나 추가 기능이 필요한 작업을 위해 `deepseek-v4-pro`를 예약하세요. 프로 모델은 실행 비용이 더 많이 들기 때문입니다.

프로젝트 헤더에서 또는 DeepCode 터미널의 `/model`를 사용하여 모델을 전환하세요. Deepsand를 처음 시도하는 경우 플래시로 시작하고 필요한 작업이 있을 때만 프로로 전환하세요.

### 헤더의 최고 가격 배지는 무엇입니까?

프로젝트가 DeepSeek의 자체 API 엔드포인트(`api.deepseek.com`)를 사용하는 경우 헤더는 DeepSeek의 피크 창 동안 **DeepSeek 급증 가격**를 표시하고 그렇지 않은 경우 **DeepSeek 비수기**를 표시합니다. 피크 시간대는 평일 01:00~04:00 UTC 및 06:00~10:00 UTC입니다. 주말과 중국 공휴일은 비수기이지만 중국 공휴일 달력은 추적되지 않습니다. 다른 공급자의 기본 URL을 사용하는 프로젝트에는 배지가 표시되지 않습니다.

현지 시간대의 일일 시간 차트를 보려면 배지 위로 마우스를 가져가거나 클릭하여 고정하세요. 시간은 12시간 AM/PM 형식을 사용하고, 분은 0이 아닌 경우에만 표시되며, 오늘 행의 밝은 마커는 현재 시간을 표시합니다. [데스크탑 기능](./desktop#deepseek-pricing-indicator)를 참조하세요.

### 사고 슬라이더는 무엇을 합니까?

생각 슬라이더는 프로젝트 헤더의 모델 선택기 옆에 있습니다. 모델이 응답하기 전에 얼마나 많은 추론을 수행하는지 제어합니다.

| 중지 | 의미 |
| --- | --- |
| **끄다** | 대답하기 전에 생각하지 마십시오. 가장 빠르지만 가장 조심스럽지 않습니다. |
| **빠른** | 잘 지정된 작은 편집에 대해서는 약간의 생각이 필요합니다. |
| **균형 잡힌** | 적당한 사고. 실제 작업을 위한 중간 중지 및 합리적인 기본값입니다. |
| **깊은** | 모델이 할 수 있는 한 열심히 생각하십시오. 가장 느리고 가장 비쌉니다. |
| **기본** | 호스트 `settings.json`로 연기합니다. 아무 말도 하지 않으면 DeepCode는 균형 조정으로 돌아갑니다. |

대부분의 작업에서는 슬라이더를 **균형 잡힌**에 유지하세요. 중간 설정이며 모든 요청에 대해 가장 느리고 가장 비용이 많이 드는 추론 비용을 지불하지 않고도 좋은 결과를 제공합니다. 정말 어려운 문제인 경우에만 **깊은**로 이동하고, 작고 예측 가능한 편집인 경우에는 **끄다** 또는 **빠른**를 사용하세요.

### Deepsand는 DeepSeek에서만 작동합니까?

아니요. DeepSeek은 Deepsand와 함께 제공되는 모델 및 엔드포인트이기 때문에 기본값이지만 Deepsand는 모델 이름, 기본 URL 및 API 키를 사용하여 DeepCode CLI를 구성합니다. CLI가 호출할 수 있는 API(일반적으로 OpenAI 호환 엔드포인트)를 노출하는 다른 공급자를 가리킬 수 있습니다.

**설정** 또는 프로젝트 자체 자격 증명에 공급자의 기본 URL과 모델을 설정하고 해당 공급자의 API 키를 동일한 위치에 저장합니다. 샌드박스의 네트워크 정책은 공급자의 엔드포인트도 허용해야 합니다.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">프로젝트 및 Docker 실행</h2></summary>
<div class="faq-category-body">

### Docker Desktop가 실행되지 않거나 응답을 중지하면 어떻게 되나요?

Deepsand는 Docker 엔진 없이 샌드박스를 시작할 수 없습니다. Docker Desktop가 정지된 경우 **달리다**를 누르면 시동되고 엔진이 작동될 때까지 기다립니다. 상태 표시줄에는 데몬을 직접 시작하라고 요청하는 대신 시작 중이라고 표시됩니다. Deepsand는 창이 포커스를 다시 얻었을 때 다시 확인합니다.

때로는 Docker Desktop가 계속 실행 중이지만 엔진이 응답을 멈춘 경우가 있습니다. Deepsand를 다시 시작해도 문제가 해결되지 않습니다. Docker Desktop 자체를 다시 시작해야 합니다.

Docker는 파일 공유 계층이 Deepsand의 마운트 프로브 뒤에서 `docker cp` 호출 서비스를 중지하는 동안 제어 평면(`version`, `ps`, `create`)에도 응답할 수 있습니다. 프로브는 15초 동안 기다린 후 디렉터리를 비난하는 대신 컨테이너 런타임이 응답하지 않는 것으로 보고합니다. Deepsand는 시작이 진행되는 동안 컨테이너 정리가 실행되지 않도록 유지하므로 오래된 컨테이너를 제거하면 프로브를 경주하고 동일한 레이어를 웨지할 수 없습니다.

- **인앱 컨트롤이 나타나면 사용하세요.** Deepsand가 Docker Desktop를 감지하면 상태 표시줄이나 터미널 경고에 **Docker Desktop를 다시 시작하세요…**가 표시됩니다. 해당 컨트롤은 Windows에서 사용하는 WSL 프로세스를 포함하여 Docker 엔진을 다시 시작하고 컨테이너가 다시 시작될 때까지 기다립니다.
- **Windows:** 알림 영역에서 Docker 고래를 마우스 오른쪽 버튼으로 클릭하고 **다시 시작**를 선택합니다. 해당 옵션이 없으면 Docker Desktop를 열고 **문제 해결**를 선택한 다음 **Docker Desktop 다시 시작**를 선택합니다.
- **macOS:** 메뉴 표시줄에서 Docker 고래를 클릭하고 **다시 시작**를 선택합니다.
- **Linux:**는 Docker Desktop 메뉴를 열고 **문제 해결**를 선택한 다음 **Docker Desktop 다시 시작**를 선택합니다. Docker Desktop 대신 Docker Engine를 사용하는 경우 해당 서비스(예: `sudo systemctl restart docker`)를 다시 시작하세요.

Docker Desktop를 다시 시작하면 Deepsand와 관련되지 않은 컨테이너를 포함하여 머신의 모든 컨테이너가 종료됩니다. Deepsand는 재시작을 제공하지만 자동으로 수행하지는 않습니다. 플랫폼별 메뉴는 [Docker의 문제 해결 문서](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/)를 참조하세요.

Windows에서 Docker Desktop에는 Windows 10 22H2(빌드 19044) 이상이 필요합니다. Deepsand가 이 빌드가 지원되지 않거나 호스트에 예기치 않은 종료 기록이 있다고 경고하는 경우 이는 프로젝트 실패가 아닌 호스트 문제입니다. `deepsandctl doctor`는 Windows 빌드, 최근 예기치 않은 종료 기록 및 마지막 버그 검사를 인쇄합니다. 경고는 시작을 차단하지 않으며 **설정 → 동작**에서 끌 수 있습니다.

### Deepsand가 열릴 때 프로젝트를 다시 표시하려면 어떻게 해야 하나요?

**설정 → 동작** 제어 시작에 있는 두 개의 스위치:

- **출시 시 프로젝트 재개**(기본적으로 꺼져 있음)는 Deepsand가 마지막으로 닫혔을 때 실행 중이던 프로젝트를 시작합니다. **권한**의 프로젝트별 **출시 시** 스위치는 해당 프로젝트만 시작합니다.
- **시작 시 자동으로 계속**(기본적으로 켜져 있음)는 시작 시 `--last`와의 이전 대화를 재개할 때 `/continue`를 전송하므로 완료되지 않은 작업은 프롬프트 없이 선택할 수 있습니다.

`/continue`를 보내기 전에 Deepsand는 프로젝트 볼륨에서 DeepCode의 자체 세션 상태를 읽습니다. 완료되지 않은 회전(`processing`, `pending` 또는 `failed`)만 계속됩니다. `completed` 작업은 그대로 두고, `interrupted`는 의도적인 중지를 기록하며, 응답을 기다리는 세션(`waiting_for_user`, `ask_permission`, `permission_denied`)에는 합성 차례가 제공되지 않습니다. 또한 이전 대화가 없을 때, 마지막 실행을 직접 중지했을 때(`Ctrl+T`, `Esc`, **멈추다**, **에이전트 실행 종료**), 복원된 팝업 응답이 이미 대기열에 있을 때, 세션이 복원된 GUI 프롬프트에 있을 때, 권한이나 미리보기 팝업이 사용자의 답변을 기다리고 있는 경우에도 건너뜁니다. Deepsand는 `/continue` 또는 대기 중인 답변을 제출하기 전에 재개된 CLI가 프롬프트 입력을 로드할 때까지 기다리고 해당 제출이 완료될 때까지 입력된 입력을 유지합니다. 각 프로젝트는 **권한 → 실행 시**(**전역 설정 사용**, **항상 계속** 또는 **자동으로 계속되지 않음**)의 전역 자동 계속 설정을 재정의할 수 있습니다. 자동 계속은 샌드박스를 시작하고 모델 토큰을 사용할 수 있으므로 전역 설정을 끌 수 있습니다.

### 인터넷 접속 없이 Deepsand를 사용할 수 있나요?

모델에는 끝점이 필요합니다. `none` 네트워크 모드에서는 Deepsand 프록시를 통해 해당 엔드포인트에만 연결할 수 있습니다. 필요한 호스트를 허용하지 않으면 패키지 설치 및 기타 네트워크 액세스가 실패합니다.

### 샌드박스가 일시 중지되거나 Docker Desktop가 절전 모드로 전환된 이유는 무엇입니까?

5분 후에 Deepsand는 CPU를 절약하기 위해 샌드박스를 일시 중지합니다. 30분 후에 모든 샌드박스가 이미 일시 중지되면 Docker Desktop를 중지하여 VM 메모리를 해제합니다. 팝업과의 상호 작용은 활동으로 간주되므로 팝업을 읽거나 채우는 것은 유휴 타이머를 트리거하지 않습니다. 프로젝트 목록에는 **게으른** 또는 **유지된**가 표시되고 Docker 상태에는 시작 버튼이 있는 **Docker 잠 들어**가 표시됩니다. 다음 실행에서는 자동으로 깨어납니다.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">미리보기 및 권한</h2></summary>
<div class="faq-category-body">

### HTML 미리보기 및 이미지 표시란 무엇입니까?

그들은 어시스턴트가 터미널에서만 설명하는 대신 Deepsand 창에 정적 페이지 모형, 스크린샷, 차트 또는 이미지 캐러셀 등의 내용을 표시하도록 합니다. 이미지 표시는 기본적으로 켜져 있습니다. HTML 미리보기는 기본적으로 꺼져 있습니다. 각각은 **도구 → 에이전트 인터페이스**에 **기본**, **활성화됨** 및 **장애가 있는**라는 세 가지 답변을 가지고 있습니다. **기본**는 **설정 → 새 프로젝트 기본값**의 사용자 정의 전역 기본값을 따르고 Deepsand의 내장 기본값을 따르며 프로젝트 자체의 **활성화됨** 또는 **장애가 있는** 선택이 우선합니다.

HTML 미리보기는 호스트에서 삭제되고 JavaScript를 실행하지 않으며 컴퓨터에서 원격 페이지나 파일을 로드할 수 없습니다. 이미지 미리보기는 프로젝트 또는 공유 폴더의 PNG, JPEG, GIF 및 WebP를 허용합니다. 캐러셀에는 화살표, 점 또는 화살표 키를 사용하여 탐색할 수 있는 이미지를 최대 12개까지 담을 수 있습니다.

어시스턴트는 버튼, 텍스트 필드, 이미지 필드 및 파일 필드를 추가할 수 있으며, 두 종류의 미리보기 모두 짧은 질문 형식(선택적 댓글 하나 또는 함께 제출된 일련의 질문)을 전달할 수 있습니다. 이는 선택 사항이며 해당 레이블은 어시스턴트 고유의 표현입니다. 이미지 및 파일 필드는 기본 선택기 또는 드롭을 허용합니다. 삭제된 폴더에 읽기 또는 읽기/쓰기 액세스 권한을 부여하거나 샌드박스의 임시 수신 폴더에 복사할 수 있습니다. 미리보기 답변은 권한이 아닙니다. 폴더, 네트워크 대상 또는 비밀을 부여하지 않습니다. **…** 메뉴를 사용하여 현재 에이전트 실행을 종료하거나 프로젝트의 표시 기능을 차단합니다. 도구에서 다시 켤 때까지 차단은 최종적입니다. 전체 흐름은 [데스크탑 기능](./desktop)를 참조하세요.

### HTML 미리보기 내부의 버튼이 아무 작업도 수행하지 않는 이유는 무엇입니까?

라이브 컨트롤이 아닌 정적 페이지의 일부입니다. JavaScript는 의도적으로 비활성화되어 있으므로 에이전트는 Deepsand의 권한 있는 창에서 코드를 실행할 수 없습니다. 어시스턴트가 선택을 원하는 경우 미리보기 아래에 호스트 렌더링 버튼, 텍스트 필드 또는 질문 양식을 추가해야 합니다. 이는 응답을 보내는 컨트롤입니다.

### Deepsand가 닫히면 열려 있는 미리보기 또는 권한 요청은 어떻게 되나요?

Deepsand가 이를 캐시합니다. 다음 실행에서는 마지막 대화를 재개하고 **이전 세션에서 복원됨** 메모와 함께 팝업을 다시 엽니다. 이에 응답하면 재개된 대화에 다시 결정이 반영됩니다. 이전 컨테이너 내 도구 호출은 다시 실행되지 않으므로 응답 후에 팝업이 다시 열리지 않습니다. Deepsand는 재개된 CLI가 프롬프트 입력이 준비되었다고 보고할 때까지 기다린 다음 대기열에 있는 답변을 제출하고 첫 번째 제출이 통합되면 재시도하므로 중지된 프로세스로 작업이 손실되지 않습니다. 제출 시 입력한 내용은 보관 후 추후 전달됩니다. 복원된 팝업 답변 뒤에는 자동 `/continue`가 표시되지 않습니다. 대답은 이미 계속입니다.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">터미널 및 종료</h2></summary>
<div class="faq-category-body">

### 프롬프트에 줄바꿈을 어떻게 추가하나요?

중단하려는 위치에서 `Shift+Enter` 또는 `Ctrl+J`를 누르세요. `Enter`만으로도 프롬프트가 전송됩니다. 붙여넣은 여러 줄 텍스트는 한 번에 한 줄씩 전송되지 않고 줄바꿈이 그대로 삽입됩니다.

### 이제 Ctrl+C는 무엇을 합니까?

터미널 선택을 복사합니다. 선택하지 않으면 아무 작업도 수행되지 않으며 중단되지 않습니다. 실행 중인 회전이나 명령을 중단하려면 `Ctrl+T`를 사용하십시오. `Esc`는 또한 현재 모델 회전을 중단합니다. `Ctrl+Shift+C`는 또 다른 복사 단축키입니다.

차례를 중단하면 차례가 기다리고 있던 권한 요청이나 미리보기도 철회되므로 팝업은 요청한 대화보다 오래 지속되지 않습니다.

### 터미널은 어떻게 검색하나요?

`Ctrl+F`를 누르세요. 터미널 위에 찾기 표시줄이 열리고 키보드 포커스를 받습니다. 입력하면 스크롤백의 모든 일치 항목이 강조 표시되고 현재 위치와 합계가 표시됩니다. `Enter`는 다음 일치 항목으로 이동하고, `Shift+Enter`는 이전 일치 항목으로 이동하며, `Esc`는 막대를 닫고 이전 위치로 초점을 되돌립니다. 막대를 열거나 닫아도 터미널 크기는 조정되지 않습니다.

`Ctrl+Delete` 및 `Ctrl+Backspace`는 프롬프트와 자유 텍스트 질문 답변에서 다음 또는 이전 단어를 삭제합니다. `Up`를 눌러 프롬프트 기록을 찾아본 다음 최신 항목을 지나 `Down`를 누르면 입력 중이던 전송되지 않은 초안이 복원됩니다.

### 일반 쉘을 사용할 수 있나요?

예. 터미널 위에서 **대리인**에서 **껍데기**로 전환합니다. 셸 모드는 동일한 실행 컨테이너에서 샌드박스 사용자로 `bash -l`를 열고 프로젝트는 `/workspace`에 있으며 동일한 권한을 부여합니다. 모델에게 묻지 않고 파일을 검사하거나 명령을 실행하는 데 유용합니다. 에이전트는 자체 프로세스와 대화를 유지하며, 다시 전환하면 터미널을 비워 두는 대신 터미널을 다시 그립니다. 셸은 여전히 읽기 전용 루트 및 권한 경계 내에 있으므로 패키지를 설치하거나 컨테이너에 아직 없는 항목에 접근할 수 없습니다.

### 스크린샷이나 파일을 어떻게 첨부하나요?

하나 이상의 파일이나 폴더를 터미널로 드래그하거나 `Ctrl+V`를 사용하여 스크린샷이나 파일을 붙여넣습니다. Deepsand는 샌드박스 경로를 프롬프트에 텍스트로 삽입합니다. 그것을 검토하고 `Enter`를 눌러 보내십시오. 프로젝트 내부의 파일이나 허가된 폴더는 샌드박스가 이미 볼 수 있는 위치에서 참조됩니다. 확인 후 다른 곳의 작은 파일은 임시 수신 폴더에 복사되며 **다시는 경고하지 않음** 선택은 **설정 → 동작**에 있습니다. 삭제된 폴더에서는 읽기 권한, 읽기/쓰기 권한, 복사 또는 취소 중에서 선택할 수 있습니다. 취소하면 프롬프트 텍스트가 그대로 유지됩니다.

64MiB보다 큰 파일은 RAM 지원 `/tmp` 대신 영구 상태 볼륨에 있는 샌드박스의 디스크 지원 첨부 파일 폴더로 이동합니다. 128MiB 이상의 파일은 크기를 표시하고 복사하기 전에 확인을 요청합니다. 둘 다 적용될 때 동일한 대화 상자가 프로젝트 외부 질문을 처리합니다. 붙여넣거나 선택한 파일은 25MB로 제한됩니다. 프로젝트 폴더에 있는 매우 큰 파일은 이미 `/workspace`에 표시되므로 복사본이 전혀 필요하지 않습니다.

### Deepsand를 완전히 종료하려면 어떻게 해야 합니까?

왼쪽 사이드바 하단에 있는 전원 버튼을 사용하고 **데스크탑으로 종료**를 선택합니다. **트레이에 가깝다**가 켜져 있어도 트레이 아이콘을 제거하고 창을 닫고 샌드박스를 중지합니다. 동일한 메뉴에는 **트레이로 최소화** 및 Docker Desktop를 시작하거나 다시 시작하는 Docker 작업이 있습니다. 종료하면 기본적으로 샌드박스가 중지된 후 다른 컨테이너가 실행되고 있지 않을 때만 Docker Desktop가 종료되므로 VM이 상주하지 않습니다. **설정 → 종료 → Deepsand 종료 시 Docker Desktop 종료**는 이 기능을 끕니다. 트레이의 **샌드박스 종료 및 중지**도 동일한 규칙을 따릅니다. 대신 일반 닫기 버튼은 **설정 → 닫기**를 따릅니다.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">업데이트, 도구 및 보안</h2></summary>
<div class="faq-category-body">

### Deepsand를 어떻게 업데이트하나요?

**설정**를 연 다음 **업데이트**를 열고 최신 버전을 확인하세요. 릴리스 빌드는 서명된 업데이트를 다운로드하고 설치 후 앱을 다시 시작합니다. 업데이트를 설치하면 샌드박스 실행이 중지됩니다.

### 명령줄 인터페이스가 있나요?

예. `deepsandctl`는 `doctor`, `plan`, `run`, `watch`, `requests` 및 `network`와 같은 헤드리스 명령을 제공합니다. 데스크톱 앱과 CLI는 `deepsand-core`에서 동일한 정책 코드를 공유합니다.

### 보안 문제를 어떻게 신고하나요?

보안 문제로 인해 공개 문제를 열지 마십시오. 저장소의 보안 보고 채널을 통해 관리자에게 개인적으로 연락하고 문제를 재현할 수 있는 충분한 세부 정보를 포함하십시오.

</div>
</details>

<script setup>
import { onBeforeUnmount, onMounted } from "vue";

function openHashedCategory() {
  const hash = window.location.hash;
  if (!hash) return;
  const target = document.querySelector(hash);
  const category = target?.closest?.("details.faq-category");
  if (category instanceof HTMLDetailsElement) category.open = true;
}

onMounted(() => {
  openHashedCategory();
  window.addEventListener("hashchange", openHashedCategory);
});

onBeforeUnmount(() => {
  window.removeEventListener("hashchange", openHashedCategory);
});
</script>
