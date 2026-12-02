---
title: Tính năng máy tính để bàn
description: >-
  Xem trước tác nhân, băng chuyền hình ảnh, thoát hoàn toàn, hoạt động khởi động và khay, cập nhật
  công cụ, chia sẻ Docker Desktop và truy cập từ xa.
---

# Tính năng máy tính để bàn

Trang này bao gồm các tính năng hữu ích khi Deepsand được cài đặt. Nếu bạn vẫn đang thiết lập dự án đầu tiên của mình, hãy bắt đầu với [Bắt đầu](./getting-started).

## Xem trước đại lý

Trợ lý có thể hiển thị một trang hoặc hình ảnh trong cửa sổ riêng của Deepsand thay vì chỉ mô tả nó trong thiết bị đầu cuối. Nội dung được hiển thị bởi máy chủ chứ không phải bởi sandbox.

**Hiển thị hình ảnh được bật theo mặc định** cho các dự án mới; **Xem trước HTML được chọn tham gia**. Mỗi khả năng có ba câu trả lời trong **Công cụ → Giao diện đại lý**: **Mặc định**, **Đã bật** và **Tàn tật**:

- **xem trước HTML** — một trang tĩnh dành cho mô hình, lựa chọn bố cục hoặc so sánh trực quan.
- **Hiển thị hình ảnh** - một hình ảnh hoặc băng chuyền gồm tối đa 12 hình ảnh từ dự án hoặc thư mục dùng chung.

**Mặc định** tuân theo mặc định chung tùy chỉnh của bạn trong **Cài đặt → Mặc định dự án mới**, sau đó là mặc định tích hợp của Deepsand (bật hình ảnh, tắt HTML). Lựa chọn **Đã bật** hoặc **Tàn tật** của chính dự án sẽ thắng. Các dự án hiện có từ trước khi cài đặt này được giới thiệu sẽ giữ nguyên câu trả lời mà chúng đã có cho đến khi bạn thay đổi nó.

Công cụ danh mục sử dụng cùng một câu trả lời ba chiều. **Công cụ → Định cấu hình mặc định chung…** đặt Mặc định tùy chỉnh cho từng công cụ; các dự án mới bắt đầu ở Mặc định và lựa chọn Bật hoặc Tắt của chính dự án vẫn thắng.

### Bản xem trước có thể hiển thị những gì

Bản xem trước HTML được vệ sinh trên máy chủ. JavaScript không bao giờ chạy và bản xem trước không thể tải các trang, biểu mẫu hoặc tệp từ xa từ máy tính của bạn. Điều này là có chủ ý: nhân viên sẽ có thể hiển thị cho bạn kết quả mà không cần nhận trình duyệt trực tiếp bên trong cửa sổ đặc quyền.

Bản xem trước hình ảnh chấp nhận các tệp PNG, JPEG, GIF và WebP từ `/workspace` hoặc thư mục dùng chung. Máy chủ xác thực tệp và gửi dữ liệu hình ảnh cửa sổ, không bao giờ gửi đường dẫn máy chủ. Một băng chuyền có thể chứa nhiều hình ảnh; sử dụng các mũi tên, dấu chấm hoặc phím mũi tên trái và phải để duyệt chúng.

### Nút, trường văn bản, câu hỏi và câu trả lời

Trợ lý có thể thêm các nút, trường văn bản hoặc mẫu câu hỏi ngắn bên dưới bản xem trước. Các điều khiển này là tùy chọn và trợ lý sẽ chọn nhãn của chúng. Một nút gửi id hành động của nó; một trường văn bản sẽ gửi nội dung bạn nhập. Câu trả lời dạng băng chuyền cũng cho trợ lý biết bạn đang xem hình ảnh nào.

Cả bản xem trước và hình ảnh HTML cũng có thể mang **dạng câu hỏi**: một nhận xét tùy chọn hoặc một loạt câu hỏi ngắn được gửi cùng nhau. Mỗi câu hỏi sẽ có một nhãn gốc và phần giữ chỗ tùy chọn hoặc trường nhiều dòng bên ngoài bản xem trước. Câu trả lời đi kèm với phần còn lại của câu trả lời thuyết trình; nó vẫn là dữ liệu cho mô hình chứ không phải là quyết định cấp phép.

Ba câu trả lời có thể là:

- **Đã gửi** - bạn đã chọn một nút hoặc gửi trường văn bản. Trợ lý nhận được sự lựa chọn và bất kỳ văn bản nào.
- **Đã đóng** - bạn đã loại bỏ bản xem trước mà không chọn. Trợ lý được yêu cầu không mở lại cái tương tự.
- **Bị chặn** - bạn cũng đã tắt khả năng hiển thị này cho dự án. Đó là quyết định cuối cùng của dự án; bật lại nó trong **Công cụ** nếu bạn đổi ý.

Bản xem trước là **không phải là hộp thoại cấp phép**. Việc trả lời một người không bao giờ cấp một thư mục, đích mạng hoặc bí mật. Khi trợ lý cần quyền truy cập, trợ lý vẫn sử dụng yêu cầu cấp phép thông thường.

### Toàn màn hình và chặn

Sử dụng nút bốn góc để mở rộng bản xem trước ra toàn bộ cửa sổ và **×** màu đỏ để đóng nó. Menu **…** chứa **Chặn cho dự án này**. Deepsand ghi nhớ toàn màn hình riêng biệt cho các bản xem trước và hình ảnh HTML, do đó, bản xem trước tiếp theo cùng loại sẽ mở ra theo cách bạn đã thoát lần cuối.

### Cửa sổ bật lên được khôi phục

Yêu cầu cấp phép hoặc bản xem trước chưa được trả lời sẽ không bị loại bỏ khi phiên dừng, ứng dụng đóng hoặc Docker Desktop chuyển sang chế độ ngủ. Máy chủ lưu trữ yêu cầu; trong lần chạy tiếp theo, nó sẽ tiếp tục cuộc trò chuyện cuối cùng và mở lại cửa sổ bật lên với **"Đã khôi phục từ phiên trước. Câu trả lời của bạn sẽ tiếp tục cuộc trò chuyện."**

Việc trả lời sẽ ghi lại quyết định thông thường và đưa câu trả lời trở lại cuộc trò chuyện được tiếp tục. Lệnh gọi công cụ trong vùng chứa cũ không thể được phát lại nhưng quyết định được gửi đến mô hình thay vì bị mất khi quá trình đã dừng.

## Thời gian và trạng thái nhàn rỗi

Deepsand tạm dừng hộp cát sau năm phút yên tĩnh. Đọc hoặc điền vào cửa sổ bật lên được tính là hoạt động; một cửa sổ bật lên chưa được trả lời được coi là không hoạt động khi nó đã được mở trong cùng khoảng thời gian và yêu cầu của nó được lưu vào bộ đệm cho Lần chạy tiếp theo.

Sau ba mươi phút yên tĩnh, khi mọi hộp cát đều ở trạng thái rảnh, Deepsand sẽ dừng Docker Desktop để giải phóng bộ nhớ. Một vùng chứa mà nó không thể chiếm — của một ứng dụng khác, một phiên bản Deepsand khác hoặc một phiên bản mồ côi — giúp VM tiếp tục chạy.

Cửa sổ hiển thị trạng thái ở ba nơi:

- **Danh sách dự án:** **hỏi** cho yêu cầu đang chờ xử lý, **cầm** khi có quyết định mở và **nhàn rỗi** khi hộp cát bị tạm dừng do không hoạt động.
- **Thanh đầu cuối:** “tạm dừng khi không hoạt động - gõ để tiếp tục”, “tạm dừng trong khi chờ câu trả lời của bạn” hoặc “tiếp tục…” trong lần nhấn phím đầu tiên.
- **Trạng thái Docker:** **Docker đang ngủ** sau giai đoạn thứ hai, với nút **Bắt đầu Docker Desktop**. Hành động Docker của menu nguồn thay đổi giữa **Bắt đầu** và **Khởi động lại** theo cùng một cách.

## Thoát khỏi Desktop và khay

Nút nguồn ở cuối thanh bên trái sẽ mở ra một menu nhỏ với **Thu nhỏ vào khay**, một hành động Docker hiển thị **Bắt đầu Docker Desktop** khi nó ở chế độ ngủ và **Khởi động lại Docker Desktop** khi nó đang chạy và **Thoát khỏi máy tính để bàn**. Thoát là một lối thoát thực sự: nó loại bỏ biểu tượng trên khay, đóng cửa sổ và dừng các hộp cát. Nó không để lại một tiến trình ẩn trên thanh tác vụ.

Việc thoát cũng sẽ thoát Docker Desktop theo mặc định, sau khi các hộp cát bị dừng, do đó VM của Docker không tồn tại thường trú. Docker Desktop chỉ dừng khi không có vùng chứa nào khác đang sử dụng nó, vì việc dừng nó sẽ kết thúc mọi vùng chứa trên máy. **Cài đặt → Đóng → Thoát Docker Desktop khi Deepsand thoát** tắt tính năng này; **Thoát và dừng sandbox** của khay cũng tuân theo quy tắc tương tự.

Nút đóng thông thường tuân theo **Cài đặt → Đóng**:

- Khi **gần khay** tắt, việc đóng cửa sổ sẽ dừng các hộp cát và thoát, đồng thời cài đặt Docker Desktop sẽ áp dụng giống như đối với menu nguồn.
- Khi bật nó, cửa sổ sẽ ẩn và biểu tượng khay sẽ quay trở lại; Docker Desktop bị bỏ lại một mình.

**Cài đặt → Khởi động** kiểm soát việc Deepsand khởi động, có cửa sổ hay ở chế độ nền không có cửa sổ. Khởi động ở chế độ nền giúp biểu tượng khay luôn sẵn có để có thể mở cửa sổ. Hộp cát vẫn chỉ khởi động khi bạn chạy chúng.

## Cập nhật và công cụ được lưu vào bộ nhớ đệm

**Cài đặt → Cập nhật** hiển thị phiên bản hiện tại, kiểm tra bản phát hành mới hơn và cài đặt các bản cập nhật đã ký. Việc cài đặt bản cập nhật sẽ khởi động lại Deepsand và ngừng chạy hộp cát.

Deepsand giữ các công cụ mà nó xây dựng trong bộ đệm để bản dựng hình ảnh tiếp theo có thể sao chép chúng thay vì biên dịch hoặc tải xuống lại. Bộ nhớ đệm có thể an toàn khi để yên:

- Một mục được xây dựng lại sau hai tuần.
- Ứng dụng hỏi npm và Crate.io xem họ cung cấp những gì cho các phiên bản được lưu trong bộ nhớ đệm ngay sau khi khởi động và sáu giờ một lần. **Kiểm tra ngay** chạy kiểm tra tương tự ngay lập tức.
- Mục nhập bộ nhớ đệm không đúng cho bản dựng sẽ bị loại bỏ, không đáng tin cậy. DeepCode CLI được làm mới riêng trước mỗi lần bắt đầu.

## Cổ phiếu Docker Desktop

Docker Desktop ghi lại mọi thư mục được sử dụng làm liên kết gắn kết và không xóa các mục nhập khi thư mục biến mất. Một danh sách dài các mục cũ có thể làm cho lớp chia sẻ tệp Windows của nó chậm hơn và có nhiều khả năng bị treo hơn.

**Cài đặt → Chia sẻ Docker Desktop** hiển thị số lượng chia sẻ được định cấu hình và số lượng chia sẻ không còn tồn tại. **Cắt tỉa cổ phiếu cũ** dừng Docker Desktop, sao lưu tệp cài đặt của nó, chỉ xóa các chia sẻ có đường dẫn bị thiếu, khởi động lại Docker Desktop và xác minh rằng công cụ phản hồi. Các đường dẫn hiện tại không bao giờ bị xóa.

Đây là hành động bảo trì, không phải thao tác Deepsand thực hiện trong quá trình sử dụng bình thường. Việc cắt tỉa dừng mọi vùng chứa trên máy trong khi Docker Desktop khởi động lại.

## Truy cập từ xa

**Cài đặt → Truy cập từ xa** có thể phục vụ cửa sổ Deepsand tới một thiết bị khác qua HTTP. Nó được tắt theo mặc định.

Khi được bật, mỗi trình nghe sẽ có mã thông báo mang, khóa sau nhiều lần thử không thành công và thời gian tồn tại tùy chọn khi khởi động lại. Tắt thời gian tồn tại mặc định trừ khi bạn cần một phiên từ xa chạy dài: một cửa sổ được mở trong một buổi chiều sẽ không còn mở vào tháng tới.

Máy khách từ xa có thể sử dụng cùng một dự án và bề mặt thiết bị đầu cuối, nhưng chúng không thể thay thế thông tin xác thực mô hình của máy chủ, cài đặt bản cập nhật hoặc thoát khỏi quá trình lưu trữ. Những hành động đó vẫn chỉ dành cho máy tính để bàn.

## Các trang liên quan

- [Sử dụng thiết bị đầu cuối DeepCode](./deepcode-terminal)
- [Cách hộp cát hoạt động](./security)
- [Câu hỏi thường gặp](./faq)
