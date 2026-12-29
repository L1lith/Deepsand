---
title: Câu hỏi thường gặp
description: Câu trả lời ngắn về dự án, quyền, dữ liệu và cập nhật.
outline: false
aside: false
---

# Câu hỏi thường gặp

Chọn một danh mục để mở nó. Mỗi phần có thể được đóng lại.

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">Quyền riêng tư, tập tin, và dữ liệu</span>
<span class="faq-topic-copy">Sandbox có thể nhìn thấy những gì, nơi cuộc trò chuyện của bạn diễn ra, và khoản tài trợ sẽ thay đổi như thế nào.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Người mẫu, chìa khóa, và bí mật</span>
<span class="faq-topic-copy">Chọn mô hình, trả ít hơn, nỗ lực suy nghĩ, và loại bỏ thông tin đăng nhập khỏi các yêu cầu mô hình.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Đang chạy dự án và Docker</span>
<span class="faq-topic-copy">Docker phục hồi, sử dụng ngoại tuyến, và tại sao hộp cát hoặc Docker Desktop chuyển sang chế độ ngủ.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">Bản xem trước và quyền</span>
<span class="faq-topic-copy">Bản xem trước của trợ lý, các dạng câu hỏi, và các yêu cầu giữ nguyên hộp cát.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal và thoát</span>
<span class="faq-topic-copy">Newlines, sao chép và làm gián đoạn, tệp đính kèm, và rời đi mà không có quy trình ẩn.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">Cập nhật, công cụ, và bảo mật</span>
<span class="faq-topic-copy">Đang cập nhật ứng dụng, sử dụng dòng lệnh, và báo cáo vấn đề bảo mật một cách có trách nhiệm.</span>
</a>
<a class="faq-topic" href="#tasks-agents-and-appearance">
<span class="faq-topic-number">07</span>
<span class="faq-topic-title">Nhiệm vụ, đại lý, và ngoại hình</span>
<span class="faq-topic-copy">Hàng đợi nhiệm vụ, đánh giá hoàn thành do máy chủ kiểm soát, đại lý phụ, chủ đề và hiệu ứng âm thanh.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">Quyền riêng tư, tập tin, và dữ liệu</h2></summary>
<div class="faq-category-body">

### DeepCode có thấy thư mục chính của tôi không?

Không. Hộp cát nhìn thấy thư mục dự án tại `/workspace` và các thư mục mà bạn cấp rõ ràng. Phần còn lại của hệ thống tập tin máy chủ không được gắn kết.

### Điều gì xảy ra khi tôi chấp thuận yêu cầu thư mục?

Deepsand thêm thư mục dưới dạng trợ cấp, tạo lại thùng chứa có gắn giá đỡ mới, và tiếp tục phiên DeepCode. Hộp cát đang chạy không thể có được liên kết gắn kết nếu không được tạo lại.

### Cuộc trò chuyện của tôi được lưu trữ ở đâu?

Lịch sử hội thoại, phiên, tệp đính kèm và kỹ năng được tạo có trong tập Docker cho mỗi dự án. Thư mục dự án trên đĩa chỉ chứa mã và tệp của bạn.

Việc xóa một dự án khỏi Deepsand sẽ không xóa tập đó. Việc xóa dữ liệu DeepCode của dự án sẽ xóa ổ đĩa nhưng không ảnh hưởng đến thư mục dự án.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Người mẫu, chìa khóa, và bí mật</h2></summary>
<div class="faq-category-body">

### Khóa và bí mật API được lưu trữ ở đâu?

Các bí mật được mã hóa ở trạng thái lưu trữ bằng khóa do kho khóa của hệ điều hành nắm giữ, và chỉ được đưa vào hộp cát dưới dạng các biến môi trường khi nó khởi động. Giao diện hiển thị tên và độ dài, không bao giờ hiển thị các giá trị được lưu trữ.

Thông tin xác thực cũng có thể được kế thừa từ cấu hình máy chủ DeepCode của bạn. Chúng không được sao chép vào thư mục dự án.

### Bí mật có được gửi đến mô hình không?

Các bí mật của dự án đã biết và khóa mô hình API được thay thế bằng `[SECRET REDACTED]` trong nội dung yêu cầu mô hình trước khi nó rời khỏi hộp cát. Các tệp văn bản mà Deepsand sao chép vào cũng được biên tập lại theo cách tương tự. Điều này phát hiện ra sự cố thường gặp khi tác nhân lặp lại mã thông báo hoặc đính kèm tệp `.env`, nhưng nó không phải là một sự đảm bảo: các giá trị được chuyển đổi hoặc rất ngắn, tập tin nhị phân hoặc nén, và các yêu cầu không vượt qua được máy khách mẫu vẫn có thể vượt qua được. Nội dung tệp không gian làm việc được sắp xếp lại khi nhập yêu cầu mô hình; tệp trên đĩa không bị thay đổi nên các công cụ cục bộ vẫn có thể sử dụng tệp đó.

### Mỗi dự án có thể sử dụng một mô hình khác nhau không?

Đúng. Dự án có thể kế thừa cấu hình máy chủ hoặc ghi đè mô hình, URL cơ sở và thông tin xác thực trong cài đặt của chính dự án đó. Bộ chọn tiêu đề cũng có thể chọn mô hình cho dự án; **Trì hoãn cấu hình** có nghĩa là dự án không ghim một cái nào.

### Tôi nên sử dụng mô hình nào để giảm chi phí?

Sử dụng mô hình flash cho hầu hết các nhiệm vụ. Deepsand mặc định là `deepseek-v4-flash`, đó là sự lựa chọn rẻ hơn cho việc viết mã hàng ngày, giải thích và chỉnh sửa. Đặt `deepseek-v4-pro` cho công việc mà đèn flash rõ ràng đang gặp khó khăn hoặc bạn cần khả năng bổ sung của nó vì mẫu chuyên nghiệp tốn nhiều chi phí hơn để chạy.

Chuyển mô hình từ tiêu đề dự án hoặc bằng `/model` trong thiết bị đầu cuối DeepCode. Nếu bạn đang thử Deepsand lần đầu tiên, hãy bắt đầu với flash và chỉ chuyển sang chuyên nghiệp khi bạn có nhiệm vụ cần đến nó.

### Huy hiệu giá cao nhất trong tiêu đề là gì?

Khi một dự án sử dụng điểm cuối API của DeepSeek (`api.deepseek.com`), tiêu đề hiển thị **Giá tăng đột biến của DeepSeek** trong thời gian cao điểm của DeepSeek và **DeepSeek ngoài giờ cao điểm** nếu không thì hiển thị. Khoảng thời gian cao nhất là 01:00–04:00 UTC và 06:00–10:00 UTC vào các ngày trong tuần; những ngày cuối tuần và ngày lễ của Trung Quốc không phải là cao điểm, mặc dù lịch nghỉ lễ của Trung Quốc không được theo dõi. Các dự án sử dụng URL cơ sở của nhà cung cấp khác sẽ không hiển thị huy hiệu.

Di chuột qua huy hiệu để xem biểu đồ giờ theo ngày theo múi giờ địa phương của bạn hoặc nhấp để ghim huy hiệu. Thời gian sử dụng dạng AM/PM 12 giờ, số phút chỉ được hiển thị khi khác 0 và điểm đánh dấu sáng trên hàng hôm nay hiển thị thời gian hiện tại. Xem [Tính năng máy tính để bàn](./desktop#deepseek-pricing-indicator).

### Thanh trượt suy nghĩ làm gì?

Thanh trượt tư duy nằm bên cạnh bộ chọn mô hình trong tiêu đề dự án. Nó kiểm soát mức độ suy luận của mô hình trước khi trả lời.

| Dừng lại | Ý nghĩa của nó |
| --- | --- |
| **Tắt** | Đừng suy nghĩ trước khi trả lời. Nhanh nhất nhưng ít cẩn thận nhất. |
| **Nhanh** | Suy nghĩ một chút về những chỉnh sửa nhỏ được chỉ định rõ ràng. |
| **Cân bằng** | Suy nghĩ vừa phải. Điểm dừng ở giữa và mặc định hợp lý cho công việc thực tế. |
| **Sâu** | Hãy suy nghĩ kỹ càng nhất có thể. Chậm nhất và đắt nhất. |
| **Mặc định** | Trì hoãn chủ nhà `settings.json`; nếu nó không nói gì, DeepCode quay lại trạng thái Cân bằng. |

Giữ thanh trượt **Cân bằng** cho hầu hết các tác vụ. Đây là cài đặt ở mức trung bình và nó mang lại kết quả tốt mà không phải trả tiền cho lý do chậm nhất, tốn kém nhất cho mọi yêu cầu. Chỉ chuyển sang **Sâu** đối với những vấn đề thực sự khó khăn, và sử dụng **Tắt** hoặc **Nhanh** cho nhỏ, những chỉnh sửa có thể đoán trước được.

### Deepsand chỉ hoạt động với DeepSeek phải không?

KHÔNG. DeepSeek là mặc định vì đây là mô hình và điểm cuối Deepsand đi kèm với, nhưng Deepsand định cấu hình DeepCode CLI bằng tên kiểu máy, URL cơ sở và khóa API. Bạn có thể trỏ nó vào một nhà cung cấp khác hiển thị API mà CLI có thể gọi, thường là điểm cuối tương thích với OpenAI.

Đặt URL cơ sở và mô hình của nhà cung cấp trong **Cài đặt → Thông tin xác thực**, hoặc trong thông tin xác thực của chính dự án, và lưu trữ khóa API của nhà cung cấp đó ở cùng một nơi. Chính sách mạng của sandbox cũng phải cho phép điểm cuối của nhà cung cấp.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Đang chạy các dự án và Docker</h2></summary>
<div class="faq-category-body">

### Điều gì sẽ xảy ra nếu Docker Desktop không chạy hoặc đã ngừng phản hồi?

Deepsand không thể khởi động hộp cát nếu không có động cơ Docker. Nếu Docker Desktop bị dừng, nhấn **Chạy** khởi động nó và chờ động cơ; dải trạng thái cho biết nó đang bắt đầu thay vì yêu cầu bạn tự khởi động daemon. Deepsand kiểm tra lại khi cửa sổ lấy lại tiêu điểm.

Đôi khi Docker Desktop vẫn chạy nhưng động cơ của nó đã ngừng phản hồi. Khởi động lại Deepsand không khắc phục được điều đó; Bản thân Docker Desktop cần được khởi động lại.

Docker cũng có thể trả lời mặt phẳng điều khiển của nó (`version`, `ps`, `create`) trong khi lớp chia sẻ tệp của nó ngừng phục vụ lệnh gọi `docker cp` đằng sau đầu dò gắn kết của Deepsand. Đầu dò đợi 15 giây rồi báo cáo thời gian chạy vùng chứa là không trả lời thay vì đổ lỗi cho thư mục. Deepsand giữ cho quá trình dọn dẹp vùng chứa không chạy trong khi quá trình khởi động đang diễn ra, do đó, việc loại bỏ vùng chứa cũ không thể chạy đua đầu dò và nêm cùng một lớp.

- **Sử dụng điều khiển trong ứng dụng khi nó xuất hiện.** Nếu Deepsand phát hiện Docker Desktop, nó hiển thị **Khởi động lại Docker Desktop…** trong dải trạng thái hoặc cảnh báo thiết bị đầu cuối. Bộ điều khiển đó khởi động lại động cơ Docker, bao gồm cả quy trình WSL mà nó sử dụng trên Windows, và đợi cho đến khi vùng chứa có thể bắt đầu lại.
- **Windows:** nhấp chuột phải vào cá voi Docker trong vùng thông báo và chọn **Khởi động lại**. Nếu tùy chọn đó bị thiếu, mở Docker Desktop, chọn **Khắc phục sự cố**, thì **Khởi động lại Docker Desktop**.
- **macOS:** nhấp vào cá voi Docker trên thanh menu và chọn **Khởi động lại**.
- **Linux:** mở menu Docker Desktop, chọn **Khắc phục sự cố**, thì **Khởi động lại Docker Desktop**. Nếu bạn sử dụng Docker Engine thay vì Docker Desktop, khởi động lại dịch vụ của nó, ví dụ `sudo systemctl restart docker`.

Khởi động lại Docker Desktop sẽ kết thúc mọi vùng chứa trên máy, bao gồm các vùng chứa không liên quan đến Deepsand. Deepsand đề nghị khởi động lại nhưng không tự động thực hiện. Xem [Tài liệu khắc phục sự cố của Docker](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) để biết menu dành riêng cho nền tảng.

Trên Windows, Docker Desktop yêu cầu Windows 10 22H2 (bản dựng 19044) hoặc mới hơn. Nếu Deepsand cảnh báo rằng bản dựng này không được hỗ trợ hoặc máy chủ có lịch sử tắt máy đột ngột, đó là vấn đề của máy chủ chứ không phải là lỗi dự án; `deepsandctl doctor` in bản dựng Windows, hồ sơ tắt máy bất ngờ gần đây và lần kiểm tra lỗi cuối cùng. Cảnh báo không bao giờ chặn quá trình khởi động và có thể tắt trong **Cài đặt → Chung → Hành vi**.

### Làm cách nào để khiến dự án quay trở lại khi Deepsand mở?

Hai công tắc khi khởi động điều khiển **Cài đặt → Chung → Hành vi**:

- **Tiếp tục các dự án khi ra mắt** (tắt theo mặc định) bắt đầu các dự án đang chạy khi Deepsand đóng lần cuối. Công tắc **Khi ra mắt** cho mỗi dự án trong **Quyền** chỉ bắt đầu dự án đó.
- **Tự động tiếp tục khi bắt đầu** (bật theo mặc định) gửi `/continue` khi bất kỳ sự bắt đầu nào tiếp tục cuộc trò chuyện trước đó với `--last`, nên công việc còn dang dở có thể được thực hiện mà không cần nhắc nhở.

Trước khi gửi `/continue`, Deepsand đọc trạng thái phiên riêng của DeepCode từ khối lượng dự án. Nó chỉ tiếp tục một lượt chưa hoàn thành (`processing`, `pending` hoặc `failed`). Nhiệm vụ `completed` được để yên, `interrupted` ghi lại hành động dừng có chủ ý, và một phiên chờ câu trả lời của bạn (`waiting_for_user`, `ask_permission`, `permission_denied`) không có lượt tổng hợp. Nó cũng bị bỏ qua khi không có cuộc trò chuyện nào trước đó, khi bạn tự mình dừng lần chạy cuối cùng (`Ctrl+T`, `Esc`, **Dừng lại**, hoặc **Chấm dứt hoạt động đại lý**), khi một câu trả lời bật lên được khôi phục đã được xếp hàng đợi, khi phiên đang ở trên dấu nhắc GUI được khôi phục, hoặc khi cửa sổ bật lên xem trước quyền hoặc bản xem trước đang chờ câu trả lời của bạn. Deepsand đợi cho đến khi CLI được tiếp tục tải dữ liệu đầu vào nhắc nhở trước khi gửi `/continue` hoặc câu trả lời được xếp hàng đợi, và giữ đầu vào đã nhập cho đến khi quá trình gửi đó kết thúc. Mỗi dự án có thể ghi đè cài đặt tự động tiếp tục chung trong **Quyền → Khi khởi chạy** (**Sử dụng cài đặt chung**, **Luôn tiếp tục** hoặc **Không bao giờ tự động tiếp tục**). Tự động tiếp tục khởi động hộp cát và có thể sử dụng mã thông báo mô hình, do đó có thể tắt cài đặt chung.

### Tôi có thể sử dụng Deepsand mà không cần truy cập internet không?

Mô hình cần điểm cuối của nó. Với chế độ mạng `none`, chỉ điểm cuối đó mới có thể truy cập được thông qua proxy Deepsand. Cài đặt gói và truy cập mạng khác sẽ không thành công trừ khi bạn cho phép các máy chủ mà chúng cần.

### Tại sao hộp cát tạm dừng hoặc Docker Desktop chuyển sang chế độ ngủ?

Sau năm phút yên tĩnh Deepsand tạm dừng sandbox để tiết kiệm CPU. Sau ba mươi phút yên tĩnh, khi mọi hộp cát đã bị tạm dừng, nó sẽ dừng Docker Desktop để giải phóng bộ nhớ của VM. Tương tác với cửa sổ bật lên được tính là hoạt động, vì vậy việc đọc hoặc điền vào cửa sổ bật lên sẽ không kích hoạt bộ hẹn giờ nhàn rỗi. Danh sách dự án hiển thị **nhàn rỗi** hoặc **cầm**, và trạng thái Docker hiển thị **Docker đang ngủ** bằng nút Bắt đầu; lần chạy tiếp theo sẽ tự động đánh thức nó.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">Xem trước và quyền</h2></summary>
<div class="faq-category-body">

### Xem trước HTML và hiển thị hình ảnh là gì?

Họ để trợ lý hiển thị nội dung nào đó trong cửa sổ Deepsand thay vì chỉ mô tả nó trong terminal: một mô hình trang tĩnh, một ảnh chụp màn hình, một biểu đồ, hoặc một băng chuyền hình ảnh. Hiển thị hình ảnh được bật theo mặc định; Theo mặc định, tính năng xem trước HTML bị tắt. Mỗi câu có ba câu trả lời trong **Công cụ → Giao diện đại lý**: **Mặc định**, **Đã bật** và **Tàn tật**. **Mặc định** tuân theo mặc định chung tùy chỉnh của bạn trong **Cài đặt → Tác nhân → Mặc định dự án mới**, thì mặc định tích hợp của Deepsand, và lựa chọn **Đã bật** hoặc **Tàn tật** của chính dự án sẽ thắng.

Bản xem trước HTML được làm sạch trên máy chủ, không chạy JavaScript và không thể tải các trang hoặc tệp từ xa từ máy tính của bạn. Bản xem trước hình ảnh chấp nhận PNG, JPEG, GIF và WebP từ dự án hoặc thư mục dùng chung. Băng chuyền có thể chứa tối đa 12 hình ảnh, có thể duyệt bằng mũi tên, dấu chấm hoặc phím mũi tên.

Đối với các điều khiển xem trước thông thường, trợ lý có thể thêm các nút, trường văn bản, trường hình ảnh và trường tệp, và cả hai loại bản xem trước đều có thể chứa một dạng câu hỏi ngắn: một nhận xét tùy chọn hoặc một loạt câu hỏi được gửi cùng nhau. Chúng là tùy chọn và nhãn của chúng là cách diễn đạt riêng của trợ lý. Ngoại lệ là đánh giá nhiệm vụ hình ảnh: Deepsand hiển thị các nút **Đánh dấu nhiệm vụ hoàn thành** và **Đánh dấu nhiệm vụ chưa hoàn thành** cố định của riêng nó, và trợ lý chỉ cung cấp id nhiệm vụ. Các trường hình ảnh và tệp chấp nhận bộ chọn gốc hoặc thả; một thư mục bị xóa có thể được cấp quyền truy cập đọc hoặc đọc/ghi, hoặc sao chép vào thư mục đến tạm thời của hộp cát. Câu trả lời xem trước không phải là quyền: nó không bao giờ cấp thư mục, đích mạng hoặc bí mật. Sử dụng menu **…** để chấm dứt quá trình chạy tác nhân hiện tại hoặc chặn khả năng hiển thị cho dự án; việc chặn là cuối cùng cho đến khi bạn bật lại tính năng này trong Công cụ. Xem [Tính năng máy tính để bàn](./desktop) để biết toàn bộ quy trình.

### Tại sao các nút bên trong bản xem trước HTML không có tác dụng gì?

Chúng là một phần của trang tĩnh, không phải trang điều khiển trực tiếp. JavaScript bị vô hiệu hóa một cách có chủ ý, do đó tác nhân không thể chạy mã trong cửa sổ đặc quyền của Deepsand. Nếu trợ lý muốn lựa chọn, nó phải thêm các nút do máy chủ kết xuất, trường văn bản hoặc mẫu câu hỏi bên dưới bản xem trước; đó là những điều khiển gửi câu trả lời.

### Điều gì xảy ra với bản xem trước mở hoặc yêu cầu cấp phép khi Deepsand đóng?

Deepsand lưu trữ nó. Trong lần chạy tiếp theo, nó sẽ tiếp tục cuộc trò chuyện cuối cùng và mở lại cửa sổ bật lên với ghi chú **Đã khôi phục từ phiên trước đó**. Việc trả lời sẽ đưa quyết định trở lại cuộc trò chuyện được tiếp tục đó; lệnh gọi công cụ trong vùng chứa cũ không bao giờ được thực hiện lại, vì vậy cửa sổ bật lên không mở lại sau khi bạn trả lời. Deepsand đợi cho đến khi CLI được tiếp tục báo cáo rằng đầu vào nhắc của nó đã sẵn sàng, sau đó gửi câu trả lời được xếp hàng đợi và thử lại nếu lần gửi đầu tiên được kết hợp lại, để công việc không bị mất khi quá trình đã dừng. Đầu vào được nhập trong quá trình gửi sẽ được giữ lại và gửi sau đó. Câu trả lời bật lên được khôi phục không được theo sau bởi `/continue` tự động; câu trả lời đã là sự tiếp tục.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Thiết bị đầu cuối và thoát</h2></summary>
<div class="faq-category-body">

### Làm cách nào để thêm dòng mới vào lời nhắc?

Nhấn `Shift+Enter` hoặc `Ctrl+J` nơi bạn muốn ngắt quãng. `Enter` một mình gửi lời nhắc. Văn bản nhiều dòng đã dán được chèn với các ngắt dòng nguyên vẹn thay vì được gửi từng dòng một.

### Ctrl + C làm gì bây giờ?

Nó sao chép lựa chọn thiết bị đầu cuối. Không có lựa chọn, nó không làm gì cả và không bao giờ gián đoạn. Sử dụng `Ctrl+T` để ngắt lượt hoặc lệnh đang chạy; `Esc` cũng làm gián đoạn lượt mô hình hiện tại. `Ctrl+Shift+C` là một phím tắt sao chép khác.

Việc làm gián đoạn một lượt cũng sẽ rút lại mọi yêu cầu cấp quyền hoặc bản xem trước mà lượt đó đang chờ, do đó, cửa sổ bật lên không tồn tại lâu hơn cuộc trò chuyện đã yêu cầu điều đó.

### Làm cách nào để tìm kiếm thiết bị đầu cuối?

Nhấn `Ctrl+F`. Thanh tìm kiếm mở ra trên thiết bị đầu cuối và lấy tiêu điểm bàn phím; gõ đánh dấu mọi trận đấu trong cuộn lùi và hiển thị vị trí và tổng số hiện tại. `Enter` chuyển sang trận đấu tiếp theo, `Shift+Enter` đến phần trước, và `Esc` đóng thanh và trả tiêu điểm về vị trí trước đó. Việc mở hoặc đóng thanh không thay đổi kích thước thiết bị đầu cuối.

`Ctrl+Delete` và `Ctrl+Backspace` xóa từ tiếp theo hoặc từ trước đó trong lời nhắc và trong câu trả lời câu hỏi dạng văn bản tự do. Nếu bạn nhấn `Up` để duyệt lịch sử lời nhắc và sau đó `Down` quay lại mục nhập mới nhất, mọi bản nháp chưa gửi mà bạn đang gõ đều được khôi phục.

### Tôi có thể sử dụng vỏ bình thường không?

Đúng. Phía trên thiết bị đầu cuối, chuyển từ **Đại lý** sang **Vỏ bọc**. Chế độ Shell mở `bash -l` với tư cách là người dùng hộp cát trong cùng một vùng chứa đang chạy, với dự án tại `/workspace` và các khoản tài trợ tương tự. Nó rất hữu ích để kiểm tra các tập tin hoặc chạy lệnh mà không cần hỏi mô hình. Tác nhân giữ quy trình và cuộc trò chuyện của riêng mình, đồng thời chuyển lại sẽ sơn lại thiết bị đầu cuối thay vì để trống. Shell vẫn nằm trong ranh giới quyền và quyền gốc chỉ đọc, vì vậy nó không thể cài đặt các gói hoặc tiếp cận bất cứ thứ gì mà vùng chứa chưa có.

### Làm cách nào để đính kèm ảnh chụp màn hình hoặc tệp?

Kéo một hoặc nhiều tệp hoặc thư mục vào thiết bị đầu cuối hoặc dán ảnh chụp màn hình hoặc tệp có `Ctrl+V`. Deepsand chèn đường dẫn hộp cát vào dấu nhắc dưới dạng văn bản; xem lại và nhấn `Enter` để gửi. Một tệp bên trong dự án hoặc một thư mục được cấp sẽ được tham chiếu ở nơi hộp cát đã nhìn thấy nó. Một tệp nhỏ từ bất kỳ nơi nào khác sẽ được sao chép vào một thư mục đến tạm thời sau khi bạn xác nhận, và lựa chọn **Đừng cảnh báo tôi nữa** nằm trong **Cài đặt → Chung → Hành vi**. Một thư mục bị loại bỏ sẽ mở ra lựa chọn giữa cấp phép đọc, cấp phép đọc/ghi, sao chép vào hoặc hủy; việc hủy bỏ sẽ giữ nguyên văn bản của lời nhắc.

Các tệp lớn hơn 64 MiB sẽ chuyển đến thư mục tệp đính kèm được hỗ trợ bằng đĩa của hộp cát ở ổ đĩa trạng thái liên tục thay vì `/tmp` được hỗ trợ bởi RAM. Các tệp từ 128 MiB trở lên hiển thị kích thước của chúng và yêu cầu xác nhận trước khi sao chép; cùng một hộp thoại xử lý câu hỏi bên ngoài dự án khi áp dụng cả hai. Các tệp được dán hoặc chọn được giới hạn ở mức 25 MB. Một tệp rất lớn được đặt trong thư mục dự án đã hiển thị tại `/workspace` và không cần sao chép gì cả.

### Làm cách nào để thoát hoàn toàn Deepsand?

Sử dụng nút nguồn ở cuối thanh bên trái và chọn **Thoát khỏi máy tính để bàn**. Nó loại bỏ biểu tượng khay, đóng cửa sổ và dừng hộp cát, ngay cả khi **gần khay** được bật. Menu tương tự có **Thu nhỏ vào khay** và hành động Docker bắt đầu hoặc khởi động lại Docker Desktop. Thoát cũng thoát Docker Desktop theo mặc định, sau khi hộp cát bị dừng và chỉ khi không có vùng chứa nào khác đang chạy, vì vậy VM không tồn tại thường trú; **Cài đặt → Cài đặt chung → Đóng → Thoát Docker Desktop khi Deepsand thoát** tắt nó đi. **Thoát và dừng sandbox** của khay cũng tuân theo quy tắc tương tự. Thay vào đó, nút đóng bình thường sẽ theo sau **Cài đặt → Chung → Đóng**.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">Cập nhật, công cụ, và bảo mật</h2></summary>
<div class="faq-category-body">

### Làm cách nào để cập nhật Deepsand?

Mở **Cài đặt**, thì **Cập nhật**, và kiểm tra phiên bản mới hơn. Bản phát hành tải xuống các bản cập nhật đã ký và khởi động lại ứng dụng sau khi cài đặt bản cập nhật. Việc cài đặt bản cập nhật sẽ ngừng chạy hộp cát.

### Có giao diện dòng lệnh không?

Đúng. `deepsandctl` cung cấp các lệnh không có đầu như `doctor`, `plan`, `run`, `watch`, `requests` và `network`. Ứng dụng dành cho máy tính để bàn và CLI có chung mã chính sách trong `deepsand-core`.

### Làm cách nào để báo cáo vấn đề bảo mật?

Không mở một vấn đề công khai vì vấn đề bảo mật. Liên hệ riêng với người bảo trì thông qua kênh báo cáo bảo mật của kho lưu trữ và đưa ra đủ chi tiết để tái tạo sự cố.

</div>
</details>

<details id="tasks-agents-and-appearance" class="faq-category">
<summary><h2 class="faq-category-title">Nhiệm vụ, đại lý, và ngoại hình</h2></summary>
<div class="faq-category-body">

### Làm cách nào để xếp hàng nhiệm vụ cho tổng đài viên?

Mở tab **Nhiệm vụ**, viết một tác vụ trong trình soạn thảo và chọn **Tự động gửi** nếu tác nhân nên bắt đầu tác vụ đó ngay khi được nhắc. Bạn có thể đính kèm tệp hoặc thư mục, chỉnh sửa hoặc sắp xếp lại các nhiệm vụ, trả lời câu hỏi của tổng đài viên và chấp nhận hoặc loại bỏ các nhiệm vụ tiếp theo được đề xuất. Hàng đợi là dữ liệu dành cho tác nhân chứ không phải quyền: không có gì trong tác vụ có thể mở rộng phạm vi mà hộp cát có thể tiếp cận. Xem [Nhiệm vụ và phê duyệt hoàn thành](./desktop#tasks-and-completion-approval).

### Nút xem xét nhiệm vụ và phê duyệt hình ảnh là gì?

Khi một hình ảnh hoàn thành một tác vụ đang hoạt động, Deepsand có thể hiển thị các nút **Đánh dấu nhiệm vụ hoàn thành** và **Đánh dấu nhiệm vụ chưa hoàn thành** cố định của riêng nó bên dưới hình ảnh. Nhãn và kiểu dáng xanh/đỏ của họ được kiểm soát bởi Deepsand chứ không phải trợ lý, vốn chỉ cung cấp id tác vụ. Hoàn thành đánh dấu nhiệm vụ đã hoàn thành; chưa hoàn thành sẽ giữ nó mở và chặn công cụ `deepsand_task_complete` của trợ lý cho nhiệm vụ đó cho đến khi bạn phê duyệt đánh giá sau.

Chọn **Cài đặt → Tác nhân → Hoàn thành nhiệm vụ** để đặt **Cho phép hoàn thành im lặng** (mặc định) hoặc **Yêu cầu phê duyệt hình ảnh** làm mặc định chung. Mỗi tác vụ có thể ghi đè tác vụ đó bằng bộ chọn **Hoàn thành**. Một cú nhấp chuột để xem xét nhiệm vụ không bao giờ là một sự cấp phép; nó chỉ cập nhật danh sách nhiệm vụ.

### Tab Đại lý là gì?

Nó hiển thị tác nhân DeepCode chính và các tác nhân phụ mà nó chạy trong cùng một quy trình CLI. Cây liệt kê trạng thái và cách sử dụng mã thông báo, đồng thời bạn có thể mở bản ghi chỉ đọc cho một số tổng đài viên. Việc chọn một tác nhân sẽ tập trung thiết bị đầu cuối dùng chung vào phiên đó; nó không bắt đầu một tác nhân thứ hai. Các đại lý phụ kế thừa cùng hộp cát và các quyền của dự án và không thể cấp thêm quyền truy cập.

### Làm cách nào để thay đổi chủ đề hoặc bật hiệu ứng âm thanh?

Mở **Cài đặt → Chủ đề** để chọn Midnight, Candy Dusk, Daylight, Frutiger Aero, Sunset Ember, T-Rex Runner hoặc Vaporwave Sunset. Chủ đề áp dụng ngay lập tức, và **Chủ đề chuyển động** hoặc **Tốc độ hoạt ảnh** có thể giảm tông màu hoặc loại bỏ hoạt ảnh trang trí. Chủ đề Vaporwave cũng có bảng màu, tốc độ đường chân trời (60–160 BPM) và điều khiển đường quét CRT.

Mở **Cài đặt → Hiệu ứng âm thanh** để bật âm thanh cảnh báo (tắt theo mặc định), chọn âm thanh và âm lượng cho mỗi sự kiện, tải lên âm thanh tùy chỉnh lên tới 8 MB mỗi tệp, và giới hạn phát lại khi bạn không ở gần bàn phím, khi cửa sổ không tập trung, hoặc cả hai. Chủ đề và âm thanh là tùy chọn cục bộ và không bao giờ thay đổi hộp cát.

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
