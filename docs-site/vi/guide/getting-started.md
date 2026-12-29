---
title: Bắt đầu
description: Cài đặt Deepsand, tạo dự án đầu tiên của bạn và chạy hộp cát của nó.
---

# Bắt đầu

Deepsand giúp bạn làm việc với trợ lý mã hóa AI trong một dự án thực tế mà không cấp cho trợ lý đó quyền truy cập vào phần còn lại của máy tính của bạn. Bạn không cần phải hiểu Docker hoặc dòng lệnh để sử dụng luồng cơ bản.

Nếu bạn muốn có bức tranh lớn hơn trước, hãy đọc [Deepsand là gì?](./what-is-deepsand).

## Yêu cầu

- Docker Desktop trên Windows hoặc macOS, hoặc Docker Engine trên Linux.
- Một Windows, máy tính macOS hoặc Linux. [trang tải xuống](../download) phát hiện hệ thống và liệt kê các trình cài đặt phù hợp.
- Không cần cài đặt Node.js hoặc Rust trừ khi bạn đang xây dựng Deepsand từ nguồn.

Docker Desktop phải được cài đặt. Nếu nó dừng lại, nhấn **Chạy** sẽ khởi động nó và chờ động cơ; dải trạng thái cho biết nó đang bắt đầu thay vì yêu cầu bạn tự khởi động daemon. Nếu daemon vẫn đang khởi động, dải trạng thái sẽ thông báo như vậy và đề nghị kiểm tra lại. Docker Desktop cũng có thể chạy nhưng không phản hồi; nếu Deepsand cho biết daemon không trả lời, khởi động lại Docker Desktop. Khi Deepsand phát hiện Docker Desktop, nó hiển thị điều khiển **Khởi động lại Docker Desktop…**. Xem [phải làm gì nếu Docker Desktop không chạy hoặc đã ngừng phản hồi](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).

## Cài đặt

Mở [Deepsand trang tải xuống](../download). Nó phát hiện hệ điều hành của bạn và liệt kê Windows mới nhất, Trình cài đặt macOS và Linux từ bản phát hành GitHub hiện tại. Chọn gói cho máy tính của bạn, cài đặt nó, sau đó khởi động Deepsand.

Nếu bạn đang phát triển chính Deepsand, kho lưu trữ README có các lệnh xây dựng nguồn và tải lại nóng.

## Lần chạy đầu tiên

Bạn không cần cài đặt hoặc định cấu hình DeepCode trước khi sử dụng Deepsand. Deepsand chạy DeepCode bên trong hộp cát và đi kèm với các giá trị mặc định hợp lý cho mô hình và điểm cuối.

Thứ bạn cần là một khóa mô hình API. Phần tiếp theo giải thích cách lấy khóa DeepSeek hoặc bạn có thể sử dụng khóa từ nhà cung cấp khác. Lưu nó vào **Cài đặt → Thông tin xác thực → Khóa API**.

Nếu bạn đã sử dụng DeepCode CLI trên máy tính này, Deepsand thay vào đó có thể kế thừa mô hình, URL cơ sở và khóa từ cấu hình DeepCode hiện có của bạn. Một dự án cũng có thể ghi đè những thông tin xác thực đó trong cài đặt của chính nó.

## Nhận khóa API

Deepsand cần có khóa API từ nhà cung cấp mô hình trước khi trợ lý có thể chạy.

- **Nếu bạn không có:** theo dõi [Nhận khóa DeepSeek API](./deepseek-api). Nó hướng dẫn tạo tài khoản, thêm tín dụng, tạo khóa và quay lại Deepsand.
- **Nếu bạn đã có một cái:** mở **Cài đặt → Thông tin xác thực**, dán nó vào trường **phím API** và chọn **Lưu khóa**.
- **Nếu bạn muốn một khóa dành riêng cho dự án:** hãy mở cài đặt của dự án đó và nhập nó vào đó.

Khóa toàn ứng dụng được lưu giữ trong kho khóa của hệ điều hành của bạn chứ không phải trong tệp trạng thái của Deepsand. Cửa sổ chỉ hiển thị bốn ký tự cuối cùng sau khi lưu.

## Tạo một dự án

1. Chọn **Dự án mới** trong thanh bên.
2. Đặt tên cho dự án.
3. Chọn thư mục làm việc.
4. Tạo dự án.

Thư mục làm việc trở thành `/workspace` bên trong sandbox. Deepsand từ chối các đường dẫn như thư mục gốc của hệ thống tập tin, thư mục chính của bạn, kho lưu trữ thông tin xác thực và thư mục dữ liệu của chính nó.

## Chọn một mô hình

Sử dụng **mô hình đèn flash** cho hầu hết các tác vụ. Deepsand mặc định là `deepseek-v4-flash`, đó là sự lựa chọn rẻ hơn cho việc viết mã hàng ngày, giải thích và chỉnh sửa. Chỉ chuyển sang `deepseek-v4-pro` khi flash rõ ràng đang gặp khó khăn với một tác vụ; mô hình chuyên nghiệp tốn nhiều chi phí hơn để chạy.

Bạn có thể thay đổi mô hình trong **Cài đặt**, từ tiêu đề dự án, hoặc với `/model` trong thiết bị đầu cuối DeepCode.

## Chọn mức độ tư duy

Thanh trượt tư duy nằm bên cạnh bộ chọn mô hình trong tiêu đề dự án. Nó kiểm soát mức độ suy luận của mô hình trước khi trả lời.

- **Tắt:** không cần suy nghĩ. Nhanh nhất nhưng ít cẩn thận nhất.
- **Nhanh:** suy nghĩ một chút đối với những chỉnh sửa nhỏ được chỉ định rõ ràng.
- **Cân bằng:** suy nghĩ vừa phải và dừng lại ở giữa. Đây là mặc định hợp lý cho công việc thực tế.
- **Sâu:** lý luận tối đa. Chậm nhất và đắt nhất.
- **Mặc định:** trì hoãn với chủ nhà `settings.json`; nếu nó không nói gì, DeepCode quay lại trạng thái Cân bằng.

Giữ thanh trượt **Cân bằng** cho hầu hết các tác vụ. Nó mang lại kết quả tốt mà không phải trả tiền cho lý do chậm nhất, tốn kém nhất cho mọi yêu cầu. Chỉ sử dụng **Sâu** cho những vấn đề thực sự khó khăn, và **Tắt** hoặc **Nhanh** đối với trường hợp nhỏ, những chỉnh sửa có thể đoán trước được.

## Chạy một dự án

1. Chọn dự án.
2. Nhấn **Chạy**.
3. Nếu hình ảnh bị thiếu, Deepsand sẽ tạo hình ảnh đó trước và hiển thị kết quả của bản dựng trong tab Hoạt động.
4. DeepCode CLI bắt đầu bên trong vùng chứa và xuất hiện trong thiết bị đầu cuối.

Việc dừng hộp cát sẽ kết thúc vùng chứa. Bắt đầu lại nó sẽ tiếp tục phiên DeepCode trước đó khi có phiên. **Cài đặt → Chung → Hành vi → Tiếp tục dự án khi khởi chạy** (tắt theo mặc định) có thể bắt đầu các dự án đang chạy khi Deepsand đóng, trong khi **Tự động tiếp tục khi bắt đầu** (bật theo mặc định) gửi `/continue` khi cuộc trò chuyện được tiếp tục vẫn còn công việc chưa hoàn thành. Một nhiệm vụ đã hoàn thành không được tiếp tục; mỗi dự án có thể ghi đè cài đặt tự động tiếp tục chung trong **Quyền → Khi khởi chạy**.

## Sử dụng thiết bị đầu cuối DeepCode

Tab **Phần cuối** là phiên DeepCode CLI trực tiếp. Nhập yêu cầu và nhấn **Đi vào** hoặc sử dụng lệnh gạch chéo để kiểm soát phiên. `/new` bắt đầu một cuộc trò chuyện mới, `/resume` tiếp tục phần trước đó, `/model` thay đổi mô hình, và `/` mở menu lệnh. Công tắc **Đại lý / Vỏ** phía trên thiết bị đầu cuối có thể mở `bash` bình thường trong cùng một hộp cát mà không làm gián đoạn tác nhân.

`Shift+Enter` hoặc `Ctrl+J` thêm ngắt dòng. `Ctrl+C` sao chép vùng chọn, trong khi `Ctrl+T` làm gián đoạn lượt chạy. Nhấn `Ctrl+F` để tìm kiếm thiết bị đầu cuối, `Ctrl+Delete` hoặc `Ctrl+Backspace` để xóa một từ, và `Up`/`Down` để duyệt lịch sử mà không làm mất bản nháp chưa gửi. Kéo tệp hoặc thư mục vào thiết bị đầu cuối hoặc dán ảnh chụp màn hình và Deepsand chèn đường dẫn hộp cát cho bạn; thay vào đó, một thư mục bị xóa có thể được cấp hoặc sao chép vào, và các tập tin lớn hãy hỏi trước khi sao chép.

Đọc [Sử dụng thiết bị đầu cuối DeepCode](./deepcode-terminal) để biết các lệnh chính, phím tắt và các bước khôi phục.

Tab **Nhiệm vụ** cho phép bạn xếp hàng công việc cho tổng đài viên, đính kèm tệp hoặc thư mục và chọn tự động gửi. Khi một hình ảnh hoàn thành một nhiệm vụ, Deepsand có thể hiển thị các nút **Đánh dấu nhiệm vụ hoàn thành** và **Đánh dấu nhiệm vụ chưa hoàn thành** do máy chủ kiểm soát; trợ lý không thể thay đổi nhãn hoặc màu sắc của họ. Một tác vụ có thể yêu cầu phê duyệt hình ảnh cho mỗi tác vụ hoặc thông qua **Cài đặt → Tác nhân → Hoàn thành nhiệm vụ**. Tab **Đại lý** hiển thị tác nhân chính và mọi tác nhân phụ mà nó chạy, có chung hộp cát. Xem [Tính năng máy tính để bàn](./desktop#tasks-and-completion-approval) để biết hàng đợi nhiệm vụ và luồng đánh giá.

## Trả lời yêu cầu cấp phép

Khi DeepCode cần một thư mục, một điểm đến mạng, một công cụ hoặc tài nguyên khác, Deepsand tạm dừng hộp cát và hiển thị yêu cầu.

- **Cấp quyền truy cập** cho phép yêu cầu và tiếp tục phiên.
- **Không phải bây giờ** từ chối lần này; người mẫu có thể hỏi lại sau.
- **Đừng hỏi lại** từ chối, và Deepsand sau đó từ chối đường dẫn đó (và mọi thứ bên trong nó) hoặc chính máy chủ đó (và tên miền phụ của nó), không chỉ bằng lời nói. Mọi khối đều được liệt kê trong Quyền, nơi bạn có thể nâng lại khối đó.
- Cấp thư mục sẽ tạo lại vùng chứa có gắn kết mới.

Bản xem trước của Trợ lý sử dụng ý tưởng tương tự: chúng là những câu hỏi dành cho bạn chứ không phải cấp quyền và hộp cát vẫn bị tạm dừng khi một hộp cát được mở. Sau năm phút yên tĩnh, danh sách dự án hiển thị **nhàn rỗi**; gõ vào thiết bị đầu cuối sẽ tiếp tục nó. Sau ba mươi phút yên tĩnh khi mọi hộp cát đều ở trạng thái rảnh, Docker Desktop có thể hiển thị **Docker đang ngủ**; Chạy hoặc **Bắt đầu Docker Desktop** đánh thức nó.

Nếu một yêu cầu hoặc bản xem trước chưa được trả lời được mở khi phiên dừng hoặc ứng dụng đóng, Deepsand khôi phục nó trong lần chạy tiếp theo và đưa câu trả lời của bạn trở lại cuộc trò chuyện được tiếp tục. Câu trả lời được xếp hàng đợi sẽ được gửi sau khi CLI không hoạt động và dữ liệu nhập được nhập trong khi chờ cho đến khi kết thúc.

Đọc [Cách hộp cát hoạt động](./security) trước khi cấp quyền truy cập vào thư mục chứa các tệp nhạy cảm.

## Biến nó thành của bạn

Mở **Cài đặt** để điều chỉnh ứng dụng mà không thay đổi phạm vi mà hộp cát có thể tiếp cận:

- **chủ đề** chọn một trong bảy chủ đề — Nửa đêm (mặc định), Kẹo hoàng hôn, Ánh sáng ban ngày, Frutiger Aero, Hoàng hôn ember, T-Rex Runner hoặc Vaporwave Sunset — và kiểm soát tốc độ hoạt ảnh cũng như chuyển động theo chủ đề.
- **Hiệu ứng âm thanh** bị tắt theo mặc định. Bật nó lên để chọn âm thanh và âm lượng cho mỗi sự kiện, tải lên âm thanh tùy chỉnh, và giới hạn âm thanh khi bạn rời xa bàn phím, khi cửa sổ không được lấy nét, hoặc cả hai.
- **Đại lý → Hoàn thành nhiệm vụ** đặt xem các tác vụ có thể hoàn thành một cách im lặng hay yêu cầu phê duyệt hình ảnh theo mặc định; mỗi tác vụ có thể ghi đè lên nó trong tab Nhiệm vụ.

## Tìm đồ vật ở đâu

| Khu vực | Nó hiển thị những gì |
| --- | --- |
| Nhà ga | Phiên DeepCode trực tiếp bên trong hộp cát. |
| Đại lý | Cây tác nhân và bản ghi chỉ đọc cho tác nhân chính và các tác nhân phụ của nó; tập trung vào thiết bị đầu cuối được chia sẻ. |
| Nhiệm vụ | Hàng đợi nhiệm vụ của dự án, tệp đính kèm, đề xuất tiếp theo và phê duyệt hoàn thành. |
| Quyền | Thư mục được chia sẻ, danh sách cho phép mạng và đường dẫn kiểm tra. |
| Công cụ | Các công cụ được đưa vào hình ảnh dự án, được nhóm Khả năng, Ngôn ngữ, Trình quản lý gói, Tiện ích, Kỹ thuật đảo ngược. Mỗi công cụ có thể là **Mặc định**, **Đã bật** hoặc **Tàn tật**; **Mặc định** tuân theo các giá trị mặc định chung tùy chỉnh của bạn và sau đó là các giá trị mặc định của ứng dụng Deepsand. Theo mặc định, các công cụ danh mục bị tắt, tính năng hiển thị hình ảnh được bật và việc thay đổi công cụ sẽ xây dựng lại hình ảnh. |
| Bí mật | Các giá trị được mã hóa được đưa vào dưới dạng biến môi trường khi bắt đầu. |
| Hoạt động | Các đối số `docker run` chính xác, nhật ký xây dựng và các lần thử đi ra bị chặn. |

## Các bước tiếp theo

- [Cách hộp cát hoạt động](./security)
- [Câu hỏi thường gặp](./faq)
