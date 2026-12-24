---
title: Dưới mui xe
description: Kiến trúc, cách ly, luồng cấp phép, kết nối mạng và các công cụ dòng lệnh đằng sau Deepsand.
---

# Dưới mui xe

Trang này dành cho các nhà phát triển muốn có hình dạng kỹ thuật của hệ thống. Nếu bạn đang tìm lời giải thích bằng ngôn ngữ đơn giản, hãy bắt đầu với [Deepsand là gì?](./what-is-deepsand).

## Ngành kiến trúc

Deepsand là ứng dụng máy tính để bàn Tauri với ba lớp chính:

- **Cửa sổ** là giao diện SolidJS. Nó hiển thị trạng thái và gửi ý định; nó không quyết định chính sách.
- **Lớp Tauri** hiển thị các lệnh trên máy tính để bàn và dịch cùng một bề mặt lệnh sang máy chủ HTTP loopback cho các máy khách từ xa.
- **`deepsand-core`** sở hữu các quy tắc. Xác thực đường dẫn, gói `docker run`, nhà môi giới cấp phép, proxy đầu ra, kho lưu trữ bí mật được mã hóa và kho lưu trữ trạng thái đều tồn tại ở đó.

Ứng dụng dành cho máy tính để bàn và trình điều khiển dòng lệnh `deepsandctl` sử dụng cùng một lõi nên chúng không thể tách rời nhau trong một quyết định bảo mật.

## Xem trước đại lý

Cầu MCP hiển thị hai công cụ hiển thị khi chế độ giải quyết của dự án bật chúng: `deepsand_present_html` cho một trang tĩnh và `deepsand_show_image` cho một hình ảnh hoặc băng chuyền. `deepsand_core::presentation` là cổng giữa tác nhân và cửa sổ đặc quyền.

Mô-đun này lọc HTML, xây dựng tài liệu iframe và CSP của nó, giải quyết các đường dẫn hình ảnh bên trong `/workspace` hoặc một khoản trợ cấp, kiểm tra định dạng hình ảnh và tổng kích thước cũng như xác thực câu trả lời hành động. Cửa sổ hiển thị HTML trong iframe hộp cát trống và hiển thị các hành động nguyên bản bên ngoài nó. Cả hai công cụ đều chấp nhận các điều khiển gốc giống nhau: `actions` cho các nút và trường văn bản và `questions` dưới dạng tốc ký cho một nhận xét tùy chọn hoặc một loạt câu hỏi. Câu trả lời của bản trình bày mang bất kỳ giá trị đã nhập nào, chỉ mục hình ảnh đã chọn và số lượng cho băng chuyền, đồng thời đó là dữ liệu cho mô hình chứ không phải là quyết định cấp phép.

Các công cụ hiển thị là các khả năng ba trạng thái cho mỗi dự án (Mặc định / Đã bật / Tắt) và không nằm trong hàng đợi yêu cầu cấp phép. `Default` giải quyết thông qua các mặc định chung tùy chỉnh trước tiên và các mặc định tích hợp của Deepsand thứ hai; mặc định tích hợp của màn hình hiển thị hình ảnh được bật và tính năng xem trước HTML bị tắt. Một câu trả lời dự án rõ ràng sẽ chiến thắng cả hai. Việc chặn một sẽ lưu trữ khả năng bị vô hiệu hóa của dự án và trả lời ngay lập tức mọi bản trình bày đang chờ.

## Một dự án, một container

Mỗi dự án có vùng chứa Docker riêng và khối lượng trạng thái riêng. Thư mục dự án được gắn tại `/workspace`; các thư mục máy chủ khác yêu cầu trợ cấp rõ ràng.

`policy::plan_run` xây dựng đối số `docker run` hoàn chỉnh ở một nơi. Tab Hoạt động hiển thị gói chính xác đó, bao gồm các gắn kết, khả năng, chế độ mạng và đường dẫn chỉ đọc.

Thùng chứa bị hạn chế có chủ ý:

- Hệ thống tập tin gốc ở chế độ chỉ đọc, với các giá trị gắn tmpfs có kích thước dành cho `/tmp` và `/run`.
- Bộ đệm phản hồi và thư mục trạng thái được gắn ở chế độ chỉ đọc.
- Ổ cắm thời gian chạy vùng chứa bị từ chối theo tên.
- Khả năng bị loại bỏ trước khi DeepCode chạy và `no-new-privileges` được thiết lập.
- Các ổ cắm trong thời gian chạy vùng chứa và các giá đỡ bị cấm khác không đóng được thay vì tạo ra một kế hoạch yếu hơn.

## Yêu cầu nhàn rỗi, ngủ và khôi phục

Sự nhàn rỗi là một quyết định về tài nguyên trong `deepsand_core::idle`, không phải là một quyết định về bảo mật. Năm phút yên tĩnh tạm dừng container; ba mươi phút yên tĩnh với mọi hộp cát đã tạm dừng, hãy dừng Docker Desktop. Giai đoạn đầu tiên cần đồng hồ yên tĩnh của người vận hành và báo cáo hoạt động do `runtime/bin/patch-deepcode-activity.mjs` viết. Cửa sổ bật lên đang chờ xử lý sử dụng RFC 3339 `created_at` của chính yêu cầu làm đồng hồ khi người vận hành im lặng và `note_popup_activity` đặt lại đồng hồ đó trên con trỏ hoặc các sự kiện quan trọng bên trong cửa sổ bật lên. Bằng chứng bị thiếu, cũ hoặc bận có nghĩa là hộp cát vẫn hoạt động.

Các đường dẫn thoát rõ ràng sẽ sử dụng lại cùng một máy móc. Khi bật `AppSettings::stop_docker_on_quit` — mặc định — Thoát sang Màn hình nền, Thoát của khay và đóng cửa sổ thực, yêu cầu dừng Docker Desktop; `shutdown_cleanup` tuyên bố rằng yêu cầu đó một lần, sau mỗi phiên và mồ côi không còn nữa, đồng thời từ chối khi đầu dò không phải là Docker Desktop hoặc kho chứa vùng chứa không trống, vì `docker desktop stop` kết thúc mọi vùng chứa trên máy. Yêu cầu này là một lá cờ chứ không phải một cái hook thoát, vì vậy việc khởi động lại bản cập nhật sẽ không bao giờ đặt ra nó. Chờ mười lăm giây sẽ giới hạn điểm dừng và cùng một điểm đánh dấu `idle-docker-stopped` sẽ tạo báo cáo khởi chạy tiếp theo `idle_sleep` và bắt đầu Docker Desktop trong Lần chạy đầu tiên.

Trước khi dừng phiên nhàn rỗi, `stop_broker` ghi các id yêu cầu chưa được trả lời của nó vào một sidecar `deferred-requests.json` chỉ dành cho máy chủ. Các tập tin yêu cầu vẫn còn trong bộ đệm. Trong lần Chạy tiếp theo, cuộc trò chuyện cuối cùng được tiếp tục, nhà môi giới thông báo lại từng yêu cầu với `deferred: true` và `deepsand_check_request` vẫn là người thu thập. Việc trả lời một cửa sổ bật lên được khôi phục sẽ đưa ra lời nhắc phát lại; khi CLI ở dấu nhắc không bận, máy chủ sẽ gửi nó khi đến lượt người dùng mới. Bản thân cuộc gọi MCP bị tạm dừng không được phát lại. Tệp yêu cầu không thể yêu cầu `deferred` và sidecar nằm trong thư mục trạng thái mà hộp cát thấy ở chế độ chỉ đọc.

Báo cáo hoạt động cũng chứa `turnBusy`, tách biệt với `busy`: `busy` bao gồm các quy trình nền, trong khi `turnBusy` loại trừ chúng và `promptReady`, điều này chỉ đúng khi phiên tiếp tục tải xong và đầu vào nhắc nhở là bề mặt hoạt động. Bản phát lại chờ `turnBusy` xóa và `promptReady` (bị giới hạn), do đó, máy chủ nhà phát triển đang chạy không dừng câu trả lời được xếp hàng đợi và TUI tải một nửa hoặc biểu mẫu câu hỏi gốc không bao giờ bị nhầm lẫn với lời nhắc sẵn sàng. `spawn_session` đánh dấu bất kỳ yêu cầu nào đã có trong bộ đệm là bị trì hoãn trước khi CLI mới tồn tại, do đó, sự cố chưa bao giờ chạy `stop_broker` vẫn gửi câu trả lời của nhà điều hành dưới dạng phát lại. Bản vá hết thời gian chờ MCP cũng lọc các cuộc gọi của công cụ nhắc nhở Deepsand ra khỏi lô đang chờ xử lý của DeepCode trong quá trình tiếp tục, do đó, lời nhắc được khôi phục sẽ không được thực thi lại và mở lại sau khi người vận hành trả lời.

## Khởi động, tự động tiếp tục và dọn dẹp vùng chứa

Liệu một dự án có bắt đầu khi khởi chạy hay không (`auto_resume_on_launch` / mỗi dự án `resume_on_launch`) và liệu một khởi đầu có tiếp tục cuộc trò chuyện của nó hay không (`auto_continue_on_start`, được bật theo mặc định, có ghi đè cho mỗi dự án) là những quyết định riêng biệt. Khi `--last` được sử dụng, đường dẫn bắt đầu sẽ đọc `sessions-index.json` của DeepCode từ ổ đĩa trạng thái thông qua `Docker::volume_session_index` (vùng chứa `/bin/cat` chỉ đọc), chọn mục nhập có `updateTime` lớn nhất và áp dụng `deepsand_core::deepcode_state::auto_continue_skip`. Chỉ `processing`, `pending` và `failed` nhận được `/continue`; `completed`, `interrupted` và các trạng thái chờ của nhà điều hành thì không, và một chỉ mục không thể đọc được sẽ bỏ qua thay vì đoán. Câu trả lời bật lên được khôi phục, yêu cầu còn lại trong bộ đệm hoặc điểm đánh dấu `manual-stop.json` (được đặt bằng Ctrl+T, Esc, Stop hoặc chấm dứt lời nhắc GUI) cũng bỏ qua lời nhắc tổng hợp. Lời nhắc được khôi phục hoặc câu trả lời bật lên chỉ được gửi khi `promptReady` báo cáo đầu vào lời nhắc đã sẵn sàng, với văn bản và Enter được gửi riêng và giới hạn thử lại nếu CLI kết hợp chúng.

Việc dọn dẹp vùng chứa được tuần tự hóa khi bắt đầu. Khởi động dọn dẹp mồ côi và bỏ qua quá trình quét định kỳ trong khi `AppState::any_starting()` giữ `begin_start` và cả hai đều lấy `AppState::cleanup_gate` trước khi kiểm tra lại; đường dẫn bắt đầu giữ cổng đó xung quanh `check_host_sharing`. Việc xóa vùng chứa được gắn liên kết trong khi thăm dò chia sẻ chạy `docker create` + `docker cp` có thể chèn lớp chia sẻ tệp của Docker Desktop và thời gian chờ của thăm dò sẽ để lại một vùng chứa cũ khác cho lần khởi chạy tiếp theo. `Docker::remove_container` trả về xem vùng chứa có thực sự biến mất hay không và việc xóa không thành công sẽ dừng quá trình quét thay vì tốn một dây buộc cho mỗi vùng chứa.

## Tệp đính kèm, tình trạng máy chủ và đầu vào thiết bị đầu cuối

`attachments::dropped_file_dir` là quy tắc duy nhất về nơi sao chép tệp bị rơi: các tệp nhỏ sẽ chuyển đến `/tmp/deepsand-incoming` được hỗ trợ RAM, trong khi các tệp trên `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) sẽ chuyển đến `/home/deepcode/.deepcode/attachments` ở ổ đĩa trạng thái liên tục để tải lên lớn không thể làm cạn kiệt bộ nhớ của vùng chứa. Các tệp ở mức 128 MiB trở lên sẽ được trả về để xác nhận trước tiên và cảnh báo tệp lớn và tệp lớn được kết hợp thành một hộp thoại. Tải lên một cửa sổ bật lên bị tạm dừng chỉ làm tan băng vùng chứa cho bản sao máy chủ; byte được dán hoặc chọn được giới hạn ở mức 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` giữ một bản nháp lời nhắc chưa gửi trong các tham chiếu trên toàn bộ điều hướng lịch sử và phân tích các chuỗi Xóa đã sửa đổi của xterm để `Ctrl+Delete` và `Ctrl+Backspace` xóa toàn bộ các từ trong cả chế độ xem lời nhắc và câu trả lời văn bản tự do. Cửa sổ thêm thanh tìm kiếm nổi trên `Ctrl+F` và định tuyến các phím đã nhập đến thiết bị đầu cuối trừ khi một kiểu nhập văn bản khác sở hữu bàn phím.

`deepsand_core::deepseek_pricing` sở hữu cơ chế kiểm tra máy chủ chính thức của DeepSeek và khung thời gian cao điểm các ngày trong tuần theo giờ UTC; `get_deepseek_pricing` giải quyết thông tin xác thực của dự án giống như cách bắt đầu và biểu đồ tiêu đề chuyển đổi các cửa sổ đó thành giờ địa phương. Điểm đánh dấu cao nhất và định dạng 12 giờ trực tiếp trong cửa sổ, do đó không có yêu cầu mạng hoặc thông tin xác thực nhà cung cấp bổ sung nào được yêu cầu.

Trên Windows, `host_health.rs` đọc số bản dựng, các sự kiện tắt máy đột ngột gần đây và lần kiểm tra lỗi cuối cùng. `deepsandctl doctor` in chúng, ứng dụng ghi lại cảnh báo khi khởi động và hiển thị hộp thoại cảnh báo không chặn bên dưới bản dựng được hỗ trợ của Docker Desktop.

Xem [Tính năng máy tính để bàn](./desktop) để biết hành vi hướng tới người vận hành.

## Quyền

Hộp cát có thể yêu cầu thêm quyền truy cập nhưng không thể cấp quyền truy cập đó. Một yêu cầu cấp phép được ghi vào một ống chỉ; nhà môi giới máy chủ xác nhận nó và tạm dừng vùng chứa. Người điều hành nhìn thấy yêu cầu và quyết định.

Việc phê duyệt yêu cầu thư mục sẽ tạo lại vùng chứa có liên kết gắn kết mới và tiếp tục phiên. Từ chối là một trong hai câu trả lời và mô hình được thông báo: **Đừng hỏi lại** là câu trả lời cuối cùng, trong khi **Không phải bây giờ** từ chối lần này và cho biết mô hình có thể hỏi lại sau. Lời từ chối cuối cùng được lưu trữ trong dự án và được thực thi bởi máy chủ: không có giá trị gắn kết nào được tạo cho đường dẫn hoặc bất kỳ thứ gì bên dưới nó và máy chủ bị từ chối sẽ trở thành quy tắc từ chối bao trùm các tên miền phụ của nó. Các lệnh chặn được liệt kê trong Quyền và có thể được dỡ bỏ ở đó, bởi vì một quyết định không còn đường quay lại là một cái bẫy hơn là một sự lựa chọn.

Yêu cầu về thứ gì đó mà hộp cát đã có sẽ bị từ chối kèm theo lời giải thích. Không có đường dẫn phê duyệt tự động, bởi vì phê duyệt im lặng sẽ là sự đồng ý mà nhà điều hành không bao giờ đưa ra.

DeepCode thường đặt giới hạn 60 giây cho mỗi lệnh gọi công cụ MCP. Lời nhắc là một cuộc trò chuyện, do đó, bản vá thời gian chạy `runtime/bin/patch-deepcode-mcp-timeout.mjs` miễn trừ các công cụ cấp phép và xem trước khỏi giới hạn đó; mọi cuộc gọi MCP khác đều giữ nguyên. Bản vá tương tự sẽ loại bỏ các công cụ nhắc đó khỏi `getTrailingPendingToolCallMessage`, do đó, cuộc trò chuyện được tiếp tục sẽ coi cuộc gọi nhắc chưa được trả lời trước đó là bị gián đoạn thay vì chạy lại. Cây cầu chờ câu trả lời trong cùng một cuộc gọi và một lượt bị gián đoạn sẽ gửi `notifications/cancelled`, yêu cầu này sẽ rút lại yêu cầu để cửa sổ bật lên không thể tồn tại lâu hơn lượt của nó. `PENDING` và `deepsand_check_request` vẫn là phương án dự phòng cho câu trả lời muộn và cho các cửa sổ bật lên được khôi phục.

## Biên tập bí mật

`deepsand_core::redaction` xây dựng trình so khớp giá trị chính xác từ các bí mật của dự án, khóa mô hình trên toàn ứng dụng và ghi đè khóa riêng của dự án. Nó khớp với giá trị thô, biểu mẫu thoát JSON và biểu mẫu được mã hóa URL/biểu mẫu, dài nhất đầu tiên và bỏ qua các giá trị ngắn hơn tám ký tự.

Máy chủ áp dụng nó cho các tệp văn bản mà nó sao chép vào hộp cát. Các tập tin đã có trong không gian làm việc sẽ không bao giờ được ghi lại. `runtime/bin/patch-deepcode-redact-model.mjs` của hình ảnh bao bọc OpenAI `fetch` của DeepCode, đọc `deepsandRedactionNames` từ `settings.json` được tạo và chỉ viết lại phần thân yêu cầu trước TLS. Tiêu đề Ủy quyền không bị ảnh hưởng vì đó là tiêu đề xác thực lệnh gọi mô hình.

Đây là sự giảm thiểu tai nạn, không phải là một ranh giới. Nó không bao gồm các giá trị được chuyển đổi, giá trị rất ngắn, tệp nhị phân hoặc tệp nén, ứng dụng khách HTTP khác hoặc nhà cung cấp đã thấy lượt trước đó. `PENDING` và xử lý quyền vẫn là các biện pháp kiểm soát riêng biệt.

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

`plan --offline` in đối số `docker run` chính xác mà không cần khởi động vùng chứa, điều này rất hữu ích để xem lại chính sách đã thay đổi.

## Đọc thêm

- [Mô hình bảo mật đầy đủ](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [ghi chú kiến trúc](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Cách hộp cát hoạt động](./security)
