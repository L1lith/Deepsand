---
title: Dưới mui xe
description: Kiến trúc, cách ly, luồng quyền, kết nối mạng và các công cụ dòng lệnh đằng sau Deepsand.
---

# Dưới mui xe

Trang này dành cho các nhà phát triển muốn có hình dạng kỹ thuật của hệ thống. Nếu bạn đang tìm lời giải thích bằng ngôn ngữ đơn giản, hãy bắt đầu bằng [Deepsand là gì?](./what-is-deepsand).

## Ngành kiến trúc

Deepsand là một ứng dụng máy tính để bàn Tauri có ba lớp chính:

- **Cửa sổ** là giao diện SolidJS. Nó hiển thị trạng thái và gửi ý định; nó không quyết định chính sách.
- **Lớp Tauri** hiển thị các lệnh trên máy tính để bàn và dịch cùng một bề mặt lệnh sang máy chủ HTTP loopback cho các máy khách từ xa.
- **`deepsand-core`** sở hữu các quy tắc. Xác thực đường dẫn, gói `docker run`, nhà môi giới cấp phép, proxy đầu ra, kho lưu trữ bí mật được mã hóa và kho lưu trữ trạng thái đều nằm ở đó.

Ứng dụng dành cho máy tính để bàn và trình điều khiển dòng lệnh `deepsandctl` sử dụng cùng một lõi nên chúng không thể tách rời nhau trong một quyết định bảo mật.

## Xem trước đại lý

Cầu MCP hiển thị hai công cụ hiển thị khi chế độ giải quyết của dự án bật chúng: `deepsand_present_html` cho trang tĩnh và `deepsand_show_image` cho một hình ảnh hoặc băng chuyền. `deepsand_core::presentation` là cổng giữa tác nhân và cửa sổ đặc quyền.

Mô-đun làm sạch HTML, xây dựng tài liệu iframe và CSP của nó, giải quyết các đường dẫn hình ảnh bên trong `/workspace` hoặc một khoản trợ cấp, kiểm tra định dạng hình ảnh và tổng kích thước, và xác nhận câu trả lời hành động. Cửa sổ hiển thị HTML trong iframe hộp cát trống và hiển thị các hành động nguyên bản bên ngoài nó. Cả hai công cụ đều chấp nhận các điều khiển gốc giống nhau: `actions` cho các nút và trường văn bản, và `questions` là cách viết tắt cho một nhận xét tùy chọn hoặc một loạt câu hỏi. Câu trả lời trình bày mang bất kỳ giá trị nào được nhập, chỉ mục hình ảnh đã chọn và số lượng cho băng chuyền, và đó là dữ liệu cho mô hình chứ không phải là quyết định cấp phép.

Các công cụ hiển thị là các khả năng ba trạng thái cho mỗi dự án (Mặc định / Đã bật / Tắt) và không nằm trong hàng đợi yêu cầu cấp phép. `Default` giải quyết thông qua các giá trị mặc định chung tùy chỉnh trước tiên và các giá trị mặc định tích hợp của Deepsand thứ hai; mặc định tích hợp của màn hình hiển thị hình ảnh được bật và tính năng xem trước HTML bị tắt. Một câu trả lời dự án rõ ràng sẽ chiến thắng cả hai. Việc chặn một sẽ lưu trữ khả năng bị vô hiệu hóa của dự án và trả lời ngay lập tức mọi bản trình bày đang chờ.

`deepsand_show_image` cũng chấp nhận `task_review: { task_id }` cho một tác vụ đang hoạt động. Trình xác thực đối số chỉ chấp nhận `task_id`; nhãn, màu sắc, trường kết quả, cờ phê duyệt và các hành động nút cùng với nó đều bị từ chối. Cửa sổ hiển thị các nút hoàn thành cố định do máy chủ sở hữu, và `validate_answer_with_task_review` yêu cầu kết quả do máy chủ gửi (`complete` hoặc `not_complete`) trong khi từ chối id hành động do tác nhân cung cấp. Máy chủ áp dụng quyết định thông qua `complete_task` hoặc `decline_task`, viết lại ảnh chụp nhanh tác vụ và trả về `task_review: { task_id, outcome }` cho bridge.

## Nhiệm vụ, đại lý phụ và chính sách hoàn thành

Nhiệm vụ dự án tồn tại trong `crates/deepsand-core/src/tasks.rs` dưới dạng danh sách `Project::tasks` được giới hạn với bốn trạng thái liên tục (`pending`, `submitted`, `waiting`, `done`) và các trường phụ gia cho quyền sở hữu, kết quả, bỏ qua trạng thái, phần đính kèm và ghi đè hoàn thành. Cầu MCP hiển thị hàng đợi thông qua `deepsand_tasks_list`, `deepsand_task_claim`, `deepsand_task_add`, `deepsand_task_complete`, `deepsand_task_skip`, `deepsand_task_ask` và `deepsand_suggest_tasks`. Các công cụ tác vụ đột biến xuất bản một tệp hành động trong `requests/tasks/`; người theo dõi môi giới xác nhận nó, áp dụng nó thông qua `Store::apply_task_action`, viết lại `state/tasks.json` và ghi kết quả vào `responses/tasks/`. Đây là các hoạt động dữ liệu: chúng không bao giờ mở hộp thoại cấp phép, không bao giờ đóng băng hộp cát và không bao giờ trở thành quyền.

Phê duyệt hoàn thành là quy tắc của nhà điều hành có giá trị mặc định chung (`AppSettings::task_completion_policy`, mặc định `silent`) và ghi đè tùy chọn cho mỗi tác vụ (`TaskItem::completion_policy`, `None` kế thừa). `Store::apply_task_action` chuyển giá trị mặc định chung vào `tasks::apply_action`, từ chối `deepsand_task_complete` của sandbox khi chính sách hiệu quả là `image-approval` và trỏ mô hình tới `deepsand_show_image` với `task_review`. Cờ `review_declined` chặn việc hoàn thành sau quyết định **Đánh dấu nhiệm vụ chưa hoàn thành** cho đến khi có đánh giá sau đó phê duyệt quyết định đó. Hành động **Đánh dấu là xong** của chính người vận hành và các nút xem xét nhiệm vụ bỏ qua chính sách tổng đài viên vì chúng là hành động của máy chủ. `TaskSnapshot` mang `default_completion_policy` cộng với ghi đè của từng nhiệm vụ để cầu nối có thể hiển thị quy tắc hiệu quả; việc thay đổi cài đặt chung sẽ đồng bộ hóa lại mọi ảnh chụp nhanh của dự án.

DeepCode 0,8 chạy các tác nhân phụ dưới dạng phiên trong cùng một quy trình CLI. `runtime/bin/patch-deepcode-agents.mjs` xuất bản cây tác nhân và giới hạn các nguồn cấp dữ liệu bản ghi gần đây thành `requests/activity/agents.json` và `requests/activity/feeds/<sessionId>.json`; máy chủ xác nhận chúng là dữ liệu hộp cát không đáng tin cậy. Tab **Đại lý** hiển thị cây và nguồn cấp dữ liệu chỉ đọc, đồng thời ghi yêu cầu tiêu điểm vào hộp cát chỉ đọc `state/agents/focus.json`, mà người theo dõi tiêu điểm của CLI xác thực dựa trên cây trực tiếp của nó. Tab Đại lý và tab Thiết bị đầu cuối chia sẻ một phiên CLI và một PTY; việc tập trung vào một tác nhân phụ khác sẽ chuyển chế độ xem thay vì khởi động tác nhân thứ hai.

## Ngoại hình và âm thanh

Cài đặt chủ đề và âm thanh là các trường bổ sung `AppSettings` có giá trị mặc định duy trì chủ đề Nửa đêm hoặc sự im lặng. Chủ đề là các lớp canvas và CSS chỉ có trong cửa sổ: Bong bóng Frutiger Aero, bức vẽ T-Rex Runner và khung cảnh Vaporwave mang tính chất trang trí, có thể bị vô hiệu hóa với chuyển động của chủ đề, và không ảnh hưởng đến sandbox, gắn kết, chính sách mạng hoặc lựa chọn công cụ. Canvas T-Rex tự kích thước thành các pixel thiết bị số nguyên từ lưới 4 pixel CSS và vô hiệu hóa các bộ lọc phông nền trên lớp phủ đầu cuối để các cạnh sprite luôn sắc nét ở tỷ lệ hiển thị phân số Windows. Hiệu ứng âm thanh được phát bởi cửa sổ từ các cài đặt sẵn có sẵn hoặc âm thanh được tải lên được lưu trữ trong thư mục dữ liệu của Deepsand; chúng là các tùy chọn thông báo và không bao giờ vượt qua ranh giới hộp cát.

## Một dự án, một container

Mỗi dự án có vùng chứa Docker riêng và khối lượng trạng thái riêng. Thư mục dự án được gắn tại `/workspace`; các thư mục máy chủ khác yêu cầu trợ cấp rõ ràng.

`policy::plan_run` xây dựng `docker run` argv hoàn chỉnh ở một nơi. Tab Hoạt động hiển thị gói chính xác đó, bao gồm các gắn kết, khả năng, chế độ mạng và đường dẫn chỉ đọc.

Thùng chứa bị hạn chế có chủ ý:

- Hệ thống tập tin gốc ở chế độ chỉ đọc, với các giá đỡ tmpfs có kích thước cho `/tmp` và `/run`.
- Bộ đệm phản hồi và thư mục trạng thái được gắn ở chế độ chỉ đọc.
- Ổ cắm thời gian chạy vùng chứa bị từ chối theo tên.
- Khả năng bị loại bỏ trước khi DeepCode chạy, và `no-new-privileges` được đặt.
- Các ổ cắm trong thời gian chạy vùng chứa và các giá đỡ bị cấm khác không đóng được thay vì tạo ra một kế hoạch yếu hơn.

## Yêu cầu nhàn rỗi, ngủ và khôi phục

Sự nhàn rỗi là một quyết định về tài nguyên trong `deepsand_core::idle`, không phải là một quyết định về bảo mật. Năm phút yên tĩnh tạm dừng container; ba mươi phút yên tĩnh với mọi hộp cát đã bị tạm dừng dừng Docker Desktop. Giai đoạn đầu tiên cần đồng hồ yên tĩnh của người vận hành và báo cáo hoạt động được viết bởi `runtime/bin/patch-deepcode-activity.mjs`. Cửa sổ bật lên đang chờ xử lý sử dụng RFC 3339 `created_at` của chính yêu cầu làm đồng hồ khi người vận hành im lặng, và `note_popup_activity` đặt lại đồng hồ đó trên con trỏ hoặc các sự kiện quan trọng bên trong cửa sổ bật lên. Bằng chứng bị thiếu, cũ hoặc bận có nghĩa là hộp cát vẫn hoạt động.

Các đường dẫn thoát rõ ràng sẽ sử dụng lại cùng một máy móc. Với `AppSettings::stop_docker_on_quit` bật — mặc định — Thoát về màn hình nền, khay đã thoát, và một cửa sổ thực yêu cầu đóng Docker Desktop; `shutdown_cleanup` xác nhận yêu cầu đó một lần, sau mỗi phiên và trẻ mồ côi không còn nữa, và từ chối khi thăm dò không phải là Docker Desktop hoặc kho hàng trong container không trống, vì `docker desktop stop` kết thúc mọi vùng chứa trên máy. Yêu cầu này là một lá cờ chứ không phải một cái hook thoát, vì vậy việc khởi động lại bản cập nhật sẽ không bao giờ đặt ra nó. Đợi mười lăm giây là tới điểm dừng, và cùng một điểm đánh dấu `idle-docker-stopped` tạo báo cáo khởi chạy tiếp theo `idle_sleep` và bắt đầu Docker Desktop trong lần chạy đầu tiên.

Trước khi một phiên nhàn rỗi bị dừng lại, `stop_broker` ghi id yêu cầu chưa được trả lời của nó vào sidecar `deferred-requests.json` chỉ dành cho máy chủ. Các tập tin yêu cầu vẫn còn trong bộ đệm. Trong lần Chạy tiếp theo, cuộc trò chuyện cuối cùng sẽ được tiếp tục, nhà môi giới thông báo lại từng yêu cầu với `deferred: true`, và `deepsand_check_request` vẫn là người thu thập. Việc trả lời một cửa sổ bật lên được khôi phục sẽ đưa ra lời nhắc phát lại; khi CLI ở dấu nhắc không bận, máy chủ sẽ gửi nó khi đến lượt người dùng mới. Cuộc gọi MCP bị treo sẽ không được phát lại. Tệp yêu cầu không thể yêu cầu `deferred` và sidecar nằm trong thư mục trạng thái mà hộp cát thấy ở chế độ chỉ đọc.

Báo cáo hoạt động cũng có `turnBusy`, tách biệt khỏi `busy`: `busy` bao gồm các tiến trình nền, trong khi `turnBusy` loại trừ chúng, và `promptReady`, điều này chỉ đúng khi phiên tiếp tục tải xong và đầu vào nhắc nhở là bề mặt hoạt động. Bản phát lại chờ `turnBusy` xóa và `promptReady` (bị giới hạn), do đó, máy chủ nhà phát triển đang chạy không dừng câu trả lời được xếp hàng đợi và TUI được tải một nửa hoặc biểu mẫu câu hỏi gốc không bao giờ bị nhầm lẫn với lời nhắc sẵn sàng. `spawn_session` đánh dấu mọi yêu cầu đã có trong bộ đệm là bị trì hoãn trước khi CLI mới tồn tại, do đó, một sự cố chưa bao giờ chạy `stop_broker` vẫn đưa ra câu trả lời của người vận hành dưới dạng phát lại. Bản vá thời gian chờ MCP cũng lọc các lệnh gọi của công cụ nhắc Deepsand ra khỏi lô đang chờ xử lý của DeepCode trong sơ yếu lý lịch, vì vậy lời nhắc được khôi phục sẽ không được thực thi lại và mở lại sau khi người vận hành trả lời.

## Khởi động, tự động tiếp tục và dọn dẹp vùng chứa

Liệu một dự án có bắt đầu khi khởi động hay không (`auto_resume_on_launch` / mỗi dự án `resume_on_launch`) và liệu một sự khởi đầu có tiếp tục cuộc trò chuyện hay không (`auto_continue_on_start`, bật theo mặc định, với ghi đè cho mỗi dự án) là các quyết định riêng biệt. Khi `--last` được sử dụng, đường dẫn bắt đầu đọc DeepCode's `sessions-index.json` từ ổ đĩa trạng thái thông qua `Docker::volume_session_index` (một thùng chứa bỏ đi `/bin/cat` chỉ đọc), chọn mục có `updateTime` lớn nhất và áp dụng `deepsand_core::deepcode_state::auto_continue_skip`. Chỉ có `processing`, `pending` và `failed` nhận được `/continue`; `completed`, `interrupted` và trạng thái chờ của nhà điều hành thì không, và một chỉ mục không thể đọc được bỏ qua thay vì đoán. Một câu trả lời bật lên được khôi phục, một yêu cầu còn lại trong ống chỉ, hoặc điểm đánh dấu `manual-stop.json` (được đặt bởi Ctrl+T, Thoát ra, Dừng lại, hoặc chấm dứt dấu nhắc GUI) cũng bỏ qua dấu nhắc tổng hợp. Lời nhắc được khôi phục hoặc câu trả lời bật lên chỉ được gửi khi `promptReady` báo cáo rằng đầu vào lời nhắc đã sẵn sàng, với văn bản và Enter được gửi riêng và thử lại có giới hạn nếu CLI kết hợp chúng lại.

Việc dọn dẹp vùng chứa được tuần tự hóa khi bắt đầu. Khởi động dọn dẹp mồ côi và bỏ qua quá trình quét định kỳ trong khi `AppState::any_starting()` giữ `begin_start`, và cả hai đều lấy `AppState::cleanup_gate` trước khi kiểm tra lại; đường dẫn bắt đầu giữ cổng đó xung quanh `check_host_sharing`. Việc xóa vùng chứa được gắn liên kết trong khi thăm dò chia sẻ chạy `docker create` + `docker cp` có thể kết hợp lớp chia sẻ tệp của Docker Desktop, và thời gian chờ thăm dò sẽ để lại một thùng chứa cũ khác cho lần phóng tiếp theo. `Docker::remove_container` trả về xem vùng chứa có thực sự biến mất hay không và việc xóa không thành công sẽ dừng quá trình quét thay vì tốn một dây xích cho mỗi vùng chứa.

## Tệp đính kèm, tình trạng máy chủ và đầu vào thiết bị đầu cuối

`attachments::dropped_file_dir` là quy tắc duy nhất cho việc sao chép tệp bị rơi: các tệp nhỏ sẽ được chuyển đến `/tmp/deepsand-incoming` được hỗ trợ bởi RAM trong khi các tệp ở trên `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) chuyển đến `/home/deepcode/.deepcode/attachments` ở âm lượng trạng thái liên tục để tải lên lớn không thể làm cạn kiệt bộ nhớ của vùng chứa. Các tệp ở mức 128 MiB trở lên sẽ được trả về để xác nhận trước tiên và cảnh báo tệp lớn và tệp lớn được kết hợp thành một hộp thoại. Tải lên một cửa sổ bật lên bị tạm dừng chỉ làm tan băng vùng chứa cho bản sao máy chủ; byte được dán hoặc chọn được giới hạn ở mức 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` giữ một bản nháp lời nhắc chưa gửi trong các tham chiếu trên toàn bộ điều hướng lịch sử và phân tích các chuỗi Xóa đã sửa đổi của xterm để `Ctrl+Delete` và `Ctrl+Backspace` xóa toàn bộ các từ trong cả chế độ xem lời nhắc và câu trả lời văn bản tự do. Cửa sổ thêm một thanh tìm kiếm nổi trên `Ctrl+F` và định tuyến các phím đã nhập đến thiết bị đầu cuối trừ khi một kiểu nhập văn bản khác sở hữu bàn phím.

`deepsand_core::deepseek_pricing` sở hữu cơ chế kiểm tra máy chủ chính thức của DeepSeek và khung thời gian cao điểm các ngày trong tuần theo giờ UTC; `get_deepseek_pricing` giải quyết thông tin xác thực của dự án giống như cách bắt đầu, và biểu đồ tiêu đề chuyển đổi các cửa sổ đó thành giờ địa phương. Điểm đánh dấu cao nhất và định dạng 12 giờ trực tiếp trong cửa sổ, do đó không có yêu cầu mạng hoặc thông tin xác thực nhà cung cấp bổ sung nào được yêu cầu.

Trên Windows, `host_health.rs` đọc số bản dựng, các sự kiện tắt máy bất ngờ gần đây và lần kiểm tra lỗi cuối cùng. `deepsandctl doctor` in chúng, ứng dụng ghi lại cảnh báo khi khởi động và hiển thị hộp thoại cảnh báo không chặn bên dưới bản dựng được hỗ trợ của Docker Desktop.

Xem [Tính năng máy tính để bàn](./desktop) để biết hành vi tương tác với người vận hành.

## Quyền

Hộp cát có thể yêu cầu thêm quyền truy cập nhưng không thể cấp quyền truy cập đó. Một yêu cầu cấp phép được ghi vào một ống chỉ; nhà môi giới máy chủ xác nhận nó và tạm dừng vùng chứa. Người điều hành nhìn thấy yêu cầu và quyết định.

Việc phê duyệt yêu cầu thư mục sẽ tạo lại vùng chứa có liên kết gắn kết mới và tiếp tục phiên. Từ chối là một trong hai câu trả lời, và mô hình được cho biết: **Đừng hỏi lại** là cuối cùng, trong khi **Không phải bây giờ** lần này từ chối và cho biết mô hình có thể hỏi lại sau. Lời từ chối cuối cùng được lưu trữ trong dự án và được thực thi bởi máy chủ: không có mount nào được tạo cho đường dẫn hoặc bất cứ thứ gì bên dưới nó, và máy chủ bị từ chối sẽ trở thành quy tắc từ chối áp dụng cho các tên miền phụ của nó. Các lệnh chặn được liệt kê trong Quyền và có thể được dỡ bỏ ở đó, bởi vì một quyết định không còn đường quay lại là một cái bẫy hơn là một sự lựa chọn.

Yêu cầu về thứ gì đó mà hộp cát đã có sẽ bị từ chối kèm theo lời giải thích. Không có đường dẫn phê duyệt tự động, bởi vì phê duyệt im lặng sẽ là sự đồng ý mà nhà điều hành không bao giờ đưa ra.

DeepCode thường đặt giới hạn 60 giây cho mỗi lệnh gọi công cụ MCP. Lời nhắc là một cuộc trò chuyện, vì vậy, bản vá thời gian chạy `runtime/bin/patch-deepcode-mcp-timeout.mjs` miễn trừ các công cụ cấp phép và xem trước khỏi giới hạn đó; mọi cuộc gọi MCP khác đều giữ nguyên. Bản vá tương tự sẽ xóa các công cụ nhắc nhở đó khỏi `getTrailingPendingToolCallMessage`, do đó, cuộc trò chuyện được tiếp tục sẽ coi cuộc gọi nhắc chưa được trả lời trước đó là bị gián đoạn thay vì chạy lại cuộc gọi đó. Cây cầu chờ câu trả lời trong cùng một cuộc gọi và một lượt bị gián đoạn sẽ gửi `notifications/cancelled`, yêu cầu này sẽ rút lại yêu cầu để cửa sổ bật lên không thể tồn tại lâu hơn lượt của nó. `PENDING` và `deepsand_check_request` vẫn là phương án dự phòng cho câu trả lời muộn và cho các cửa sổ bật lên được khôi phục.

## Biên tập bí mật

`deepsand_core::redaction` xây dựng trình so khớp giá trị chính xác từ các bí mật của dự án, khóa mô hình trên toàn ứng dụng và ghi đè khóa riêng của dự án. Nó khớp với giá trị thô, biểu mẫu thoát JSON và biểu mẫu được mã hóa URL/biểu mẫu, dài nhất trước tiên và bỏ qua các giá trị ngắn hơn tám ký tự.

Máy chủ áp dụng nó cho các tệp văn bản mà nó sao chép vào hộp cát. Các tập tin đã có trong không gian làm việc sẽ không bao giờ được ghi lại. Hình ảnh của `runtime/bin/patch-deepcode-redact-model.mjs` kết thúc tốt đẹp DeepCodeOpenAI của `fetch`, đọc `deepsandRedactionNames` từ `settings.json` được tạo, và chỉ viết lại phần thân yêu cầu trước TLS. Tiêu đề Ủy quyền không bị ảnh hưởng vì đó là tiêu đề xác thực lệnh gọi mô hình.

Đây là sự giảm thiểu tai nạn, không phải là một ranh giới. Nó không bao gồm các giá trị được chuyển đổi, giá trị rất ngắn, tệp nhị phân hoặc tệp nén, ứng dụng khách HTTP khác hoặc nhà cung cấp đã thấy lượt trước đó. `PENDING` và việc xử lý quyền vẫn là các biện pháp kiểm soát riêng biệt.

## Mạng

Chính sách mạng có bốn chế độ:

| Chế độ | Hành vi |
| --- | --- |
| `none` | Chỉ điểm cuối của mô hình thông qua proxy đầu ra Deepsand. |
| `allowlisted` | Điểm cuối của mô hình, proxy và các máy chủ, địa chỉ và cổng được đặt tên. |
| `internet` | Truy cập Internet, với phạm vi cục bộ và riêng tư bị chặn bên trong vùng chứa. |
| `full` | Truy cập Internet mà không bị chặn mạng cục bộ. |

Mục nhập tên máy chủ được giải quyết bằng proxy, từ chối các kết quả riêng tư, lặp lại, liên kết cục bộ và dành riêng. Một mục nhập địa chỉ được thực thi trực tiếp bởi vùng chứa, đây là mục nhập cho phép máy khách cơ sở dữ liệu hoặc chương trình không phải HTTP khác kết nối. Một cổng được đặt tên chỉ được xuất bản trên vòng lặp ngược của máy chủ.

## Bí mật và cập nhật

Các bí mật được mã hóa ở trạng thái lưu trữ bằng khóa do kho khóa của hệ điều hành nắm giữ. Chúng được chuyển đến vùng chứa thông qua tệp môi trường, không bao giờ dưới dạng giá trị dòng lệnh và chỉ được đưa vào khi hộp cát khởi động.

Bản phát hành xác minh các bản cập nhật đã ký trước khi cài đặt chúng. Khóa ký không bao giờ được lưu trữ trong kho lưu trữ.

## Dòng lệnh

`deepsandctl` cung cấp bề mặt không đầu:

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` in chính xác `docker run` argv mà không cần khởi động vùng chứa, rất hữu ích cho việc xem xét một chính sách đã thay đổi.

## Đọc thêm

- [Mô hình bảo mật đầy đủ](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [ghi chú kiến trúc](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Cách hộp cát hoạt động](./security)
