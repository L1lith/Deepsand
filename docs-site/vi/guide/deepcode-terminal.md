---
title: Sử dụng thiết bị đầu cuối DeepCode
description: Cách sử dụng DeepCode CLI bên trong Deepsand, các lệnh gạch chéo chính và phím tắt.
---

# Sử dụng thiết bị đầu cuối DeepCode

Deepsand chạy [DeepCode CLI](https://github.com/lessweb/deepcode-cli) bên trong hộp cát. Tab **Phần cuối** là phiên DeepCode trực tiếp: nhập yêu cầu bằng ngôn ngữ bình thường hoặc sử dụng một trong các lệnh gạch chéo của DeepCode để điều khiển phiên.

Bạn không cài đặt DeepCode trên máy của chính mình. Deepsand khởi động CLI trong vùng chứa của dự án, nơi nó có thể thấy `/workspace` và các thư mục bạn đã chia sẻ.

Tìm hiểu thêm trên [Trang chủ dự án DeepCode](https://deepcode.vegamo.cn/) hoặc trong [Kho lưu trữ DeepCode](https://github.com/lessweb/deepcode-cli).

## Bắt đầu một phiên

1. Chọn một dự án trong thanh bên.
2. Nhấn **Chạy**.
3. Đợi hộp cát bắt đầu. Nếu hình ảnh bị thiếu, Deepsand sẽ tạo hình ảnh đó trước và hiển thị đầu ra bản dựng trong **Hoạt động**.
4. Thiết bị đầu cuối DeepCode xuất hiện khi CLI sẵn sàng.

Việc dừng hộp cát sẽ kết thúc vùng chứa. Bắt đầu lại dự án sẽ tiếp tục cuộc trò chuyện DeepCode trước đó khi có cuộc trò chuyện đó.

## Chế độ Đại lý và Shell

Thiết bị đầu cuối có hai chế độ, được chọn phía trên thiết bị đầu cuối:

- **Đại lý** là phiên DeepCode được mô tả trên trang này.
- **Vỏ bọc** mở `bash -l` với tư cách là người dùng hộp cát bên trong cùng một vùng chứa đang chạy. Nó thấy `/workspace` và các khoản trợ cấp của dự án, đồng thời rất hữu ích để kiểm tra tệp hoặc chạy lệnh mà không cần hỏi mô hình.

Việc chuyển đổi giữa các chế độ sẽ chỉ để lại quy trình và cuộc trò chuyện của tổng đài viên. Deepsand sơn lại thiết bị đầu cuối trên một công tắc thay vì để lại một khung trống. Chế độ **Vỏ bọc** vẫn chạy bên trong ranh giới quyền và quyền gốc chỉ đọc của hộp cát; nó không thể cài đặt các gói hoặc tiếp cận bất cứ thứ gì mà vùng chứa chưa có.

## Yêu cầu DeepCode làm điều gì đó

Nhập một yêu cầu bình thường và nhấn **Đi vào**. Ví dụ:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode có thể đọc và chỉnh sửa các tệp trong không gian làm việc, chạy lệnh và sử dụng các công cụ được chọn cho dự án. Bạn luôn nắm quyền kiểm soát: khi nó cần thứ gì đó bên ngoài không gian làm việc, Deepsand sẽ tạm dừng hộp cát và hỏi bạn trước.

## Các lệnh gạch chéo chính

Các lệnh gạch chéo bắt đầu bằng `/`. Tự gõ `/` sẽ mở menu lệnh.

| Lệnh | Nó làm gì |
| --- | --- |
| `/new` | Bắt đầu một cuộc trò chuyện mới |
| `/resume` | Chọn cuộc trò chuyện trước đó để tiếp tục |
| `/fork` | Ngã ba cuộc trò chuyện hiện tại |
| `/continue` | Tiếp tục cuộc trò chuyện đang diễn ra hoặc chọn một cuộc trò chuyện để tiếp tục |
| `/model` | Chuyển đổi mô hình, phương thức tư duy và nỗ lực suy luận |
| `/raw` | Chuyển đổi chế độ hiển thị: Cuộn ngược bình thường, Lite hoặc Raw |
| `/init` | Tạo tệp `AGENTS.md` có hướng dẫn dự án |
| `/skills` | Liệt kê các kỹ năng có sẵn của DeepCode |
| `/mcp` | Hiển thị trạng thái máy chủ MCP và các công cụ có sẵn |
| `/undo` | Khôi phục mã, cuộc trò chuyện hoặc cả hai về điểm trước đó |
| `/exit` | Thoát khỏi DeepCode |

Một dự án có thể đã có `AGENTS.md`; kiểm tra trước khi sử dụng `/init` để không thay thế các hướng dẫn đã có sẵn.

## Phím tắt

| Chìa khóa | Hành động |
| --- | --- |
| `Enter` | Gửi lời nhắc |
| `Shift+Enter` | Chèn dòng mới thay vì gửi |
| `Ctrl+J` | Chèn một dòng mới |
| `Ctrl+C` hoặc `Ctrl+Shift+C` | Sao chép lựa chọn thiết bị đầu cuối |
| `Ctrl+T` | Làm gián đoạn quá trình hoặc lượt mô hình đang chạy |
| `Esc` | Ngắt lượt mô hình hiện tại |
| `Ctrl+F` | Mở hoặc đóng thanh tìm thiết bị đầu cuối |
| `Ctrl+Delete` | Xóa từ sau con trỏ |
| `Ctrl+Backspace` | Xóa từ trước con trỏ |
| `Ctrl+V`, `Ctrl+Shift+V` hoặc `Shift+Insert` | Dán văn bản, hình ảnh hoặc tập tin |
| `Up` / `Down` | Duyệt lịch sử nhắc nhở mà không làm mất bản nháp chưa gửi |
| `Ctrl+D` hai lần | Thoát khỏi DeepCode |

`Enter` gửi. `Shift+Enter` và `Ctrl+J` chèn ngắt dòng và văn bản nhiều dòng được dán được chuẩn hóa thành nguồn cấp dữ liệu dòng để nó giữ nguyên các dòng thay vì gửi một lần trên mỗi dòng. Điều này quan trọng vì thiết bị đầu cuối không thể đặt Shift vào byte Enter gửi; Deepsand dịch phím tắt thành cùng một đường dẫn dòng mới mà CLI đã hiểu.

`Ctrl+C` sao chép lựa chọn và không có lựa chọn nào thì nó không làm gì cả: nó không còn là sự gián đoạn nữa. Sử dụng `Ctrl+T` để làm gián đoạn lượt hoặc lệnh đang chạy; `Esc` vẫn làm gián đoạn lượt mô hình hiện tại. Sau khi ngắt, bạn có thể gõ yêu cầu khác; hộp cát không được khởi động lại.

`Ctrl+Delete` và `Ctrl+Backspace` xóa toàn bộ các từ trong lời nhắc và câu trả lời câu hỏi dạng văn bản tự do. Nếu bạn bắt đầu nhập bản nháp, hãy nhấn `Up` để xem lịch sử, sau đó nhấn `Down` quay lại mục nhập mới nhất, bản nháp chưa gửi của bạn sẽ trả về chính xác như bạn đã nhập.

## Tìm kiếm thiết bị đầu cuối

Nhấn `Ctrl+F` để mở thanh tìm kiếm ở góc trên bên phải của thiết bị đầu cuối. Nó tập trung vào trường tìm kiếm ngay lập tức và đánh dấu mọi kết quả khớp trong bộ đệm đầu cuối khi bạn nhập, với bộ đếm hiển thị kết quả khớp và tổng số đang hoạt động.

- `Enter` chuyển sang trận đấu tiếp theo và `Shift+Enter` chuyển sang trận đấu trước đó.
- Các nút mũi tên thực hiện tương tự khi trường không được tập trung.
- Nút `Esc` hoặc **×** sẽ đóng thanh tìm kiếm và xóa phần nổi bật.

Mở thanh tìm kiếm sẽ ghi nhớ những gì đã có tiêu điểm và đóng sẽ trả về tiêu điểm ở đó; nếu phần tử đó không còn nữa, tiêu điểm sẽ quay trở lại thiết bị đầu cuối. Thanh nổi trên thiết bị đầu cuối, do đó việc mở hoặc đóng nó không thay đổi kích thước khung hoặc gửi tín hiệu thay đổi kích thước đến quy trình đang chạy. Tìm kiếm bao gồm bộ đệm cuộn ngược của thiết bị đầu cuối, không chỉ những gì hiện có trên màn hình.

## Dán tập tin và ảnh chụp màn hình

`Ctrl+V` (hoặc `Ctrl+Shift+V`, `Shift+Insert` hoặc **Dán** của menu ngữ cảnh) xử lý văn bản, hình ảnh và tệp:

- Văn bản được chèn vào lời nhắc mà không cần gửi nó. Văn bản nhiều dòng giữ nguyên ngắt dòng.
- Một hình ảnh hoặc tệp từ bảng ghi tạm được sao chép vào hộp cát và đường dẫn của nó được chèn vào dấu nhắc.
- Xem lại văn bản hoặc đường dẫn đã chèn và nhấn `Enter` khi bạn sẵn sàng gửi nó.

## Thả tập tin và thư mục vào thiết bị đầu cuối

Kéo một hoặc nhiều tệp vào thiết bị đầu cuối và đường dẫn của chúng được chèn vào dấu nhắc dưới dạng văn bản; không có gì được gửi cho đến khi bạn nhấn `Enter`.

- Một tệp bên trong thư mục dự án hoặc bên trong thư mục bạn đã chia sẻ với dự án sẽ được tham chiếu đến nơi hộp cát đã nhìn thấy nó (`/workspace/...` hoặc `/grants/...`). Không có gì được sao chép.
- Một tệp nhỏ từ bất kỳ nơi nào khác được sao chép vào `/tmp/deepsand-incoming` bên trong hộp cát và Deepsand sẽ hỏi trước. Thư mục đó không phải là một phần của bất kỳ kho lưu trữ nào, do đó, tệp bị rơi không thể nằm trong một cam kết và nó sẽ biến mất khi hộp cát được tạo lại. Hộp thoại có công tắc **Đừng cảnh báo tôi nữa**, có cùng cài đặt với **Cài đặt → Hành vi → Cảnh báo trước khi thả tệp từ bên ngoài dự án**.
- Tệp lớn hơn 64 MiB không đi vào hệ thống tệp tạm thời `/tmp` được hỗ trợ bởi RAM, nơi tải lên rất lớn có thể làm cạn kiệt bộ nhớ của vùng chứa. Thay vào đó, nó sẽ chuyển đến thư mục tệp đính kèm được hỗ trợ bằng đĩa của hộp cát trong ổ đĩa trạng thái liên tục. Các tệp từ 128 MiB trở lên cũng yêu cầu xác nhận và hiển thị kích thước của chúng trước khi sao chép bất kỳ thứ gì; nếu một tệp vừa lớn và nằm ngoài dự án, một hộp thoại sẽ hỏi cả hai câu hỏi. Các tệp lớn không bao giờ được đặt trong thư mục dự án của bạn.
- Thay vào đó, một thư mục bị xóa sẽ mở ra một quyết định: **Cấp quyền truy cập đọc**, **Cấp quyền truy cập đọc/ghi**, **Sao chép nó vào** hoặc **Hủy bỏ**. Một khoản trợ cấp sẽ thêm thư mục vào các quyền của dự án và có thể khởi động lại hộp cát để có thể gắn nó; một bản sao sẽ được chuyển tới `/tmp/deepsand-incoming` ngay lập tức. Các liên kết tượng trưng và các tệp đặc biệt bị bỏ qua và các thư mục lớn bị giới hạn.
- Các byte được dán hoặc chọn (hình ảnh clipboard hoặc tệp được chọn bằng bộ chọn gốc) được giới hạn ở mức 25 MB; lựa chọn lớn hơn sẽ bị từ chối kèm theo thông báo trước khi bất kỳ byte nào được sao chép.
- **Hủy bỏ** quay lại cùng một thiết bị đầu cuối hoặc cửa sổ bật lên mà không đính kèm bất kỳ thứ gì và để lại bất kỳ văn bản nào đã được nhập tại chỗ.
- Nếu không đính kèm được một file thì các file còn lại vẫn được chèn vào và báo lý do; một giọt xấu không loại bỏ những cái tốt.
- Khi Deepsand sao chép một tệp văn bản vào, nó sẽ thay thế các bí mật dự án đã biết và khóa mô hình bằng `[SECRET REDACTED]`. Một tập tin đã có trong dự án sẽ không bao giờ được viết lại; các yêu cầu mô hình được xử lý lại riêng biệt dưới dạng điểm dừng.

## Bản xem trước từ trợ lý

Thiết bị đầu cuối không phải là nơi duy nhất DeepCode có thể giao tiếp. Nếu chế độ giao diện tác nhân của dự án được bật — hiển thị hình ảnh được bật theo mặc định, trong khi bản xem trước HTML được chọn tham gia — thì trợ lý có thể hiển thị bản xem trước HTML tĩnh, ảnh chụp màn hình hoặc băng chuyền hình ảnh trong lớp phủ trên thiết bị đầu cuối. Nó có thể thêm các nút, trường văn bản, trường hình ảnh, trường tệp hoặc một mẫu câu hỏi ngắn bên dưới bản xem trước và nhãn của chúng là cách diễn đạt riêng.

Bản xem trước không phải là hộp thoại cấp phép. Nó không thể chạy JavaScript, tải nội dung từ xa, đọc tệp máy chủ hoặc cấp quyền truy cập. **×** màu đỏ đóng nó lại, nút bốn góc làm cho nó ở chế độ toàn màn hình và menu **…** có thể chấm dứt quá trình chạy tác nhân hiện tại hoặc chặn khả năng hiển thị đó cho dự án. **Chấm dứt hoạt động đại lý** đóng cửa sổ bật lên và gửi Esc cho đại lý; dự án vẫn chạy. Việc đóng bình thường cho phép mô hình tiếp tục với kết quả. Toàn màn hình được ghi nhớ riêng cho HTML và hình ảnh.

Nếu bản xem trước chưa được trả lời hoặc yêu cầu cấp phép được mở khi phiên dừng, ứng dụng sẽ đóng hoặc Docker Desktop ở chế độ ngủ, Deepsand sẽ lưu vào bộ nhớ đệm và mở lại vào lần chạy tiếp theo. Cửa sổ bật lên cho biết nó đã được khôi phục; việc trả lời nó sẽ đưa quyết định trở lại cuộc trò chuyện được tiếp tục và Deepsand gửi câu trả lời được xếp hàng đợi đó sau khi CLI không hoạt động. Đầu vào được nhập trong quá trình gửi sẽ đợi cho đến khi nó hoàn thành. Xem [Tính năng máy tính để bàn](./desktop) để biết hành vi bật lên và thời gian rảnh được khôi phục.

## Luôn cập nhật

DeepCode CLI được cài đặt bên trong hình ảnh hộp cát và hộp cát không thể tự cập nhật. Deepsand ghim phiên bản CLI cho mỗi bản phát hành trong `runtime/deepcode-version.txt`; hình ảnh ghi lại mã pin đó và thẻ hình ảnh bao gồm bản sửa đổi thời gian chạy, do đó việc thay đổi mã pin sẽ xây dựng lại lớp CLI trong lần chạy tiếp theo. Do đó, thiết bị đầu cuối sẽ mở trên phiên bản mà bản phát hành đã được thử nghiệm thay vì tuân theo npm mỗi lần bắt đầu.

## Phiên, mô hình và hoàn tác

- `/new` bắt đầu lại bằng một cuộc trò chuyện rõ ràng. Các tập tin dự án không bị xóa.
- `/resume` và `/continue` gợi lại cuộc trò chuyện trước đó.
- `/model` thay đổi mô hình, phương thức tư duy và nỗ lực suy luận cho buổi học. Tiêu đề dự án cũng có bộ chọn mô hình và thanh trượt tư duy; **Cân bằng** là điểm dừng giữa và cài đặt được đề xuất cho hầu hết công việc.
- `/undo` khôi phục mã, cuộc trò chuyện hoặc cả hai về điểm trước đó. Đó là cách nhanh nhất để thoát khỏi sự thay đổi mà bạn không mong muốn.

Lịch sử hội thoại nằm trong ổ trạng thái Deepsand của dự án chứ không phải trong kho lưu trữ của bạn.

## Quyền và hộp cát

Thiết bị đầu cuối nằm bên trong vùng chứa, do đó, nó nhìn thấy dự án tại `/workspace` và các thư mục mà bạn đã chia sẻ rõ ràng và không có gì khác trên máy tính của bạn.

Khi DeepCode yêu cầu một thư mục khác, đích mạng, công cụ hoặc tài nguyên khác, Deepsand sẽ đóng băng hộp cát và hiển thị hộp thoại cấp phép.

- **Cấp quyền truy cập** áp dụng yêu cầu và tiếp tục phiên.
- **Không phải bây giờ** từ chối lần này; DeepCode có thể hỏi lại sau.
- **Đừng hỏi lại** từ chối nó và Deepsand sau đó từ chối đường dẫn đó (và mọi thứ bên dưới nó) hoặc chính máy chủ đó (và các tên miền phụ của nó), không chỉ bằng lời nói. Mọi khối đều được liệt kê trong Quyền, nơi bạn có thể nâng lại khối đó.
- Việc phê duyệt một thư mục sẽ tạo lại vùng chứa có giá trị gắn kết mới.

Đọc [Cách hộp cát hoạt động](./security) trước khi chia sẻ thư mục chứa các tệp nhạy cảm.

## Nếu thiết bị đầu cuối không khởi động

- **Hình ảnh bị thiếu:** Deepsand xây dựng nó trước. Xem **Hoạt động** để biết tiến độ xây dựng.
- **Docker Desktop không chạy hoặc bị kẹt:** khởi động nó và đợi động cơ khởi động xong. Nếu Docker Desktop đang chạy nhưng động cơ của nó không phản hồi, hãy khởi động lại Docker Desktop. Sử dụng điều khiển **Khởi động lại Docker Desktop…** trong ứng dụng khi Deepsand hiển thị nó. Nếu không, trên Windows nhấp chuột phải vào cá voi Docker trong vùng thông báo và chọn **Khởi động lại**; trên macOS sử dụng biểu tượng thanh menu Docker; trên Linux mở menu **Khắc phục sự cố** của Docker Desktop. Khởi động lại Docker Desktop sẽ kết thúc mọi vùng chứa trên máy. Xem [Câu hỏi thường gặp về Docker](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **Khóa API bị thiếu hoặc bị từ chối:** mở **Cài đặt** và lưu khóa hợp lệ.
- **DeepCode đã thoát:** nhấn lại **Chạy**. Phiên trước đó có thể được tiếp tục với `/resume`.

## Các trang liên quan

- [Bắt đầu](./getting-started)
- [Nhận khóa DeepSeek API](./deepseek-api)
- [Cách hộp cát hoạt động](./security)
- [Trang chủ dự án DeepCode](https://deepcode.vegamo.cn/)
