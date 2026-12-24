---
title: Tính năng máy tính để bàn
description: >-
  Xem trước tác nhân, trường hình ảnh và tệp, chấm dứt quá trình chạy, tiếp tục và tự động tiếp tục
  dự án, thoát hoàn toàn, hoạt động khởi động và khay, cập nhật công cụ, khôi phục và chia sẻ Docker
  Desktop, khả năng tương thích Windows và truy cập từ xa.
---

# Tính năng máy tính để bàn

Trang này bao gồm các tính năng hữu ích khi Deepsand được cài đặt. Nếu bạn vẫn đang thiết lập dự án đầu tiên của mình, hãy bắt đầu với [Bắt đầu](./getting-started).

## Xem trước đại lý

Trợ lý có thể hiển thị một trang hoặc hình ảnh trong cửa sổ riêng của Deepsand thay vì chỉ mô tả nó trong thiết bị đầu cuối. Nội dung được hiển thị bởi máy chủ chứ không phải bởi sandbox.

**Hiển thị hình ảnh được bật theo mặc định** cho các dự án mới; **Xem trước HTML được chọn tham gia**. Mỗi khả năng có ba câu trả lời trong **Công cụ → Giao diện đại lý**: **Mặc định**, **Đã bật** và **Tàn tật**:

- **xem trước HTML** — một trang tĩnh dành cho mô hình mô phỏng, lựa chọn bố cục hoặc so sánh trực quan.
- **Hiển thị hình ảnh** - một hình ảnh hoặc băng chuyền gồm tối đa 12 hình ảnh từ dự án hoặc thư mục dùng chung.

**Mặc định** tuân theo mặc định chung tùy chỉnh của bạn trong **Cài đặt → Mặc định dự án mới**, sau đó là mặc định tích hợp của Deepsand (bật hình ảnh, tắt HTML). Lựa chọn **Đã bật** hoặc **Tàn tật** của dự án sẽ thắng. Các dự án hiện có từ trước khi cài đặt này được giới thiệu sẽ giữ nguyên câu trả lời mà chúng đã có cho đến khi bạn thay đổi nó.

Công cụ danh mục sử dụng cùng một câu trả lời ba chiều. **Công cụ → Định cấu hình mặc định chung…** đặt Mặc định tùy chỉnh cho từng công cụ; các dự án mới bắt đầu ở Mặc định và lựa chọn Bật hoặc Tắt của chính dự án vẫn thắng.

### Bản xem trước có thể hiển thị những gì

Bản xem trước HTML được vệ sinh trên máy chủ. JavaScript không bao giờ chạy và bản xem trước không thể tải các trang, biểu mẫu hoặc tệp từ xa từ máy tính của bạn. Điều này là có chủ ý: nhân viên sẽ có thể hiển thị cho bạn kết quả mà không cần nhận trình duyệt trực tiếp bên trong cửa sổ đặc quyền.

Bản xem trước hình ảnh chấp nhận các tệp PNG, JPEG, GIF và WebP từ `/workspace` hoặc thư mục dùng chung. Máy chủ xác thực tệp và gửi dữ liệu hình ảnh cửa sổ, không bao giờ gửi đường dẫn máy chủ. Một băng chuyền có thể chứa nhiều hình ảnh; sử dụng các mũi tên, dấu chấm hoặc phím mũi tên trái và phải để duyệt chúng.

### Nút, trường văn bản, trường hình ảnh và trường tệp

Trợ lý có thể thêm các nút, trường văn bản, trường hình ảnh, trường tệp hoặc mẫu câu hỏi ngắn bên dưới bản xem trước. Các điều khiển này là tùy chọn và trợ lý sẽ chọn nhãn của chúng. Một nút gửi id hành động của nó; một trường văn bản sẽ gửi nội dung bạn nhập. Câu trả lời dạng băng chuyền cũng cho trợ lý biết bạn đang xem hình ảnh nào.

**trường hình ảnh** mở bộ chọn hình ảnh gốc hoặc chấp nhận tệp PNG, JPEG, GIF hoặc WebP bị rơi. **trường tập tin** chấp nhận bất kỳ tệp nào. Hoặc cũng có thể chấp nhận một thư mục bị xóa: Deepsand hỏi xem có cấp quyền truy cập đọc thư mục, cấp quyền truy cập đọc/ghi hay sao chép nó vào thư mục đến tạm thời của hộp cát hay không. Một tệp hoặc thư mục bên trong `/workspace` hoặc một khoản trợ cấp được đặt tên ở nơi hộp cát đã nhìn thấy nó; mọi thứ từ nơi khác sẽ được sao chép sang `/tmp/deepsand-incoming` sau khi bạn xác nhận. Các tệp lớn tuân theo quy tắc của thiết bị đầu cuối: trên 64 MiB, chúng sẽ chuyển đến thư mục tệp đính kèm được sao lưu bằng đĩa trong ổ đĩa trạng thái liên tục của hộp cát thay vì `/tmp` được hỗ trợ RAM, các tệp 128 MiB hoặc lớn hơn yêu cầu xác nhận kích thước trước và các câu hỏi bên ngoài và tệp lớn được kết hợp thành một hộp thoại khi áp dụng cả hai. Bộ chọn và byte đã dán được giới hạn ở mức 25 MB. Chỉ các đường dẫn hộp cát mới được trả về mô hình, không bao giờ là đường dẫn máy chủ.

Cả bản xem trước và hình ảnh HTML cũng có thể mang **dạng câu hỏi**: một nhận xét tùy chọn hoặc một loạt câu hỏi ngắn được gửi cùng nhau. Mỗi câu hỏi sẽ có một nhãn gốc và phần giữ chỗ tùy chọn hoặc trường nhiều dòng bên ngoài bản xem trước. Câu trả lời đi kèm với phần còn lại của câu trả lời thuyết trình; nó vẫn là dữ liệu cho mô hình chứ không phải là quyết định cấp phép.

Ba câu trả lời có thể là:

- **Đã gửi** - bạn đã chọn một nút hoặc gửi một trường. Trợ lý nhận được lựa chọn và bất kỳ đường dẫn văn bản hoặc tệp đính kèm nào.
- **Đã đóng** - bạn đã loại bỏ bản xem trước mà không chọn. Trợ lý được yêu cầu không mở lại cái tương tự.
- **Bị chặn** - bạn cũng đã tắt khả năng hiển thị này cho dự án. Đó là quyết định cuối cùng của dự án; bật lại nó trong **Công cụ** nếu bạn đổi ý.

Bản xem trước là **không phải là hộp thoại cấp phép**. Việc trả lời một người không bao giờ cấp một thư mục, đích mạng hoặc bí mật. Khi trợ lý cần quyền truy cập, trợ lý vẫn sử dụng yêu cầu cấp phép thông thường.

### Toàn màn hình, chấm dứt và chặn

Sử dụng nút bốn góc để mở rộng bản xem trước ra toàn bộ cửa sổ và **×** màu đỏ để đóng nó. Menu **…** chứa **Chấm dứt hoạt động đại lý** và **Chặn cho dự án này**.

**Đóng** loại bỏ cửa sổ bật lên và để mô hình tiếp tục với kết quả. Thay vào đó, **Chấm dứt hoạt động đại lý** dừng lượt hiện tại: Deepsand đóng yêu cầu, làm tan băng hộp cát nếu cửa sổ bật lên đang giữ nó và gửi cùng một ngắt Esc như thiết bị đầu cuối. Dự án và vùng chứa của nó tiếp tục chạy. Việc chặn sẽ tắt khả năng hiển thị của dự án và điều đó là cuối cùng cho đến khi bạn bật lại trong **Công cụ**.

Deepsand ghi nhớ toàn màn hình riêng biệt cho các bản xem trước và hình ảnh HTML, do đó, bản xem trước tiếp theo cùng loại sẽ mở ra theo cách bạn đã thoát lần cuối.

### Cửa sổ bật lên được khôi phục

Yêu cầu cấp phép hoặc bản xem trước chưa được trả lời sẽ không bị loại bỏ khi phiên dừng, ứng dụng đóng hoặc Docker Desktop chuyển sang chế độ ngủ. Máy chủ lưu trữ yêu cầu; trong lần chạy tiếp theo, nó sẽ tiếp tục cuộc trò chuyện cuối cùng và mở lại cửa sổ bật lên với **"Đã khôi phục từ phiên trước. Câu trả lời của bạn sẽ tiếp tục cuộc trò chuyện."**

Việc trả lời sẽ ghi lại quyết định thông thường và đưa câu trả lời trở lại cuộc trò chuyện được tiếp tục. Lệnh gọi công cụ trong vùng chứa cũ không bao giờ được thực hiện lại, do đó, hộp thoại tương tự không thể mở lại sau khi bạn trả lời; quyết định được gửi đến mô hình thay vì bị mất khi quá trình đã dừng. Sau khi CLI được tiếp tục báo cáo rằng phiên của nó đã được tải và đầu vào nhắc nhở của nó đã sẵn sàng, Deepsand sẽ tự gửi thông báo được xếp hàng đợi và thử lại nếu lần gửi đầu tiên được kết hợp lại. Đầu vào đã nhập sẽ đợi cho đến khi quá trình gửi đó kết thúc thay vì tham gia nó. Câu trả lời bật lên được khôi phục không được theo sau bởi `/continue` tự động, vì câu trả lời đã là phần tiếp theo.

## Thời gian và trạng thái nhàn rỗi

Deepsand tạm dừng hộp cát sau năm phút yên tĩnh. Đọc hoặc điền vào cửa sổ bật lên được tính là hoạt động; một cửa sổ bật lên chưa được trả lời được coi là không hoạt động khi nó đã được mở trong cùng khoảng thời gian và yêu cầu của nó được lưu vào bộ đệm cho Lần chạy tiếp theo.

Sau ba mươi phút yên tĩnh, khi mọi hộp cát đều ở trạng thái rảnh, Deepsand sẽ dừng Docker Desktop để giải phóng bộ nhớ. Một vùng chứa mà nó không thể giải thích — của một ứng dụng khác, một phiên bản Deepsand khác hoặc một phiên bản mồ côi — giúp VM tiếp tục chạy.

Cửa sổ hiển thị trạng thái ở ba nơi:

- **Danh sách dự án:** **hỏi** cho yêu cầu đang chờ xử lý, **cầm** khi có quyết định mở và **nhàn rỗi** khi hộp cát bị tạm dừng do không hoạt động.
- **Thanh đầu cuối:** “tạm dừng khi không hoạt động - gõ để tiếp tục”, “tạm dừng trong khi chờ câu trả lời của bạn” hoặc “tiếp tục…” trong lần nhấn phím đầu tiên.
- **Trạng thái Docker:** **Docker đang ngủ** sau giai đoạn thứ hai, với nút **Bắt đầu Docker Desktop**. Hành động Docker của menu nguồn thay đổi giữa **Bắt đầu** và **Khởi động lại** theo cùng một cách.

## Thoát khỏi Desktop và khay

Nút nguồn ở cuối thanh bên trái sẽ mở ra một menu nhỏ với **Thu nhỏ vào khay**, một hành động Docker hiển thị **Bắt đầu Docker Desktop** khi nó ở chế độ ngủ và **Khởi động lại Docker Desktop** khi nó đang chạy và **Thoát khỏi máy tính để bàn**. Thoát là một lối thoát thực sự: nó loại bỏ biểu tượng trên khay, đóng cửa sổ và dừng các hộp cát. Nó không để lại một tiến trình ẩn trên thanh tác vụ.

Việc thoát cũng sẽ thoát Docker Desktop theo mặc định, sau khi các hộp cát bị dừng, do đó VM của Docker không tồn tại thường trú. Docker Desktop chỉ dừng khi không có vùng chứa nào khác đang sử dụng nó, vì việc dừng nó sẽ kết thúc mọi vùng chứa trên máy. **Cài đặt → Đóng → Thoát Docker Desktop khi Deepsand thoát** tắt tính năng này; **Thoát và dừng sandbox** của khay cũng tuân theo quy tắc tương tự.

Nút đóng thông thường tuân theo **Cài đặt → Đóng**:

- Khi **gần khay** tắt, việc đóng cửa sổ sẽ dừng hộp cát và thoát, đồng thời cài đặt Docker Desktop sẽ áp dụng giống như đối với menu nguồn.
- Khi bật nó, cửa sổ sẽ ẩn và biểu tượng khay sẽ quay trở lại; Docker Desktop bị bỏ lại một mình.

**Cài đặt → Khởi động** kiểm soát việc Deepsand khởi động, có cửa sổ hay ở chế độ nền không có cửa sổ. Khởi động ở chế độ nền giúp biểu tượng khay luôn sẵn có để có thể mở cửa sổ.

## Tiếp tục dự án và tiếp tục cuộc trò chuyện

Hai cài đặt riêng biệt trong **Cài đặt → Hành vi** kiểm soát những gì xảy ra khi dự án bắt đầu:

- **Tiếp tục các dự án khi ra mắt** (tắt theo mặc định) khởi động mọi dự án đang chạy khi Deepsand đóng lần cuối. Công tắc **Khi ra mắt** cho mỗi dự án trong **Quyền** vẫn khả dụng để chỉ bắt đầu dự án đó.
- **Tự động tiếp tục khi bắt đầu** (bật theo mặc định) gửi `/continue` khi bắt đầu tiếp tục cuộc trò chuyện trước đó với `--last`, cho dù bạn đã nhấn **Chạy** hay dự án đã tiếp tục khi khởi chạy.

Trước khi gửi `/continue`, Deepsand đọc chỉ mục phiên riêng của DeepCode từ khối lượng trạng thái của dự án và kiểm tra trạng thái của cuộc hội thoại `--last` sẽ mở. Chỉ những lượt chưa hoàn thành - `processing`, `pending` hoặc `failed` - mới được tiếp tục. Phiên `completed` bị bỏ lại vì nhiệm vụ đã hoàn thành, `interrupted` ghi lại việc dừng có chủ ý và các trạng thái thuộc về câu trả lời của người vận hành (`waiting_for_user`, `ask_permission`, `permission_denied`) không được đưa ra một lượt tổng hợp. Trạng thái không thể đọc được bỏ qua việc tự động tiếp tục thay vì đoán.

Phiên mới không bao giờ nhận được `/continue`. Nó cũng bị bỏ qua khi một câu trả lời bật lên được khôi phục đã được xếp hàng đợi, khi phiên đang nằm trên lời nhắc GUI được khôi phục (câu trả lời lời nhắc đó là sự tiếp tục) hoặc khi một cửa sổ bật lên xem trước hoặc quyền xuất hiện trước tiên hoặc khi bạn tự dừng lần chạy trước đó với `Ctrl+T`, `Esc`, **Dừng lại** hoặc **Chấm dứt hoạt động đại lý**. Deepsand đợi CLI được tiếp tục để báo cáo rằng đầu vào lời nhắc của nó đã sẵn sàng trước khi gửi `/continue` hoặc một câu trả lời được xếp hàng đợi, thử lại một lần gửi đã được kết hợp với lời nhắc và giữ đầu vào đã nhập cho đến khi quá trình gửi kết thúc thay vì để nó tham gia vào tin nhắn. Tự động tiếp tục chi tiêu mã thông báo mô hình mà không cần lời nhắc mới, do đó, nó có thể bị tắt trên toàn cầu hoặc bị ghi đè cho mỗi dự án trong **Quyền → Khi khởi chạy** (**Sử dụng cài đặt chung**, **Luôn tiếp tục** hoặc **Không bao giờ tự động tiếp tục**).

## Chỉ báo giá DeepSeek

Khi mô hình API đã phân giải của dự án đã chọn là điểm cuối của chính DeepSeek (`api.deepseek.com`, bao gồm cả các đường dẫn được phiên bản của nó), tiêu đề sẽ hiển thị huy hiệu **Giá tăng đột biến của DeepSeek** hoặc **DeepSeek ngoài giờ cao điểm**. Các dự án nhắm đến nhà cung cấp khác sẽ không nhận được huy hiệu, ngay cả khi họ đặt tên cho mô hình DeepSeek.

API chính thức của DeepSeek tính phí cao nhất trong hai khoảng thời gian các ngày trong tuần - **01:00–04:00 UTC** và **06:00–10:00 UTC**, từ thứ Hai đến thứ Sáu. Cuối tuần và ngày lễ của Trung Quốc là thời gian thấp điểm; chỉ báo không theo dõi lịch nghỉ lễ của Trung Quốc và biểu đồ cho biết như vậy.

- **Di chuột** trên huy hiệu để hiển thị biểu đồ hàng tuần trong khi con trỏ vẫn ở trên huy hiệu hoặc biểu đồ.
- **nhấp chuột** để ghim biểu đồ mở cho đến khi bạn nhấp lại vào huy hiệu, nhấp vào nơi khác hoặc nhấn Escape.
- Biểu đồ được sắp xếp theo ngày theo múi giờ địa phương của bạn, với phạm vi cao nhất ở dạng sáng/chiều 12 giờ. Số phút chỉ được hiển thị khi chúng khác 0, do đó `11PM` được hiển thị thay vì `11:00PM`, trong khi vùng nửa giờ hiển thị `6:30AM`.
- Điểm đánh dấu dọc sáng trên hàng hôm nay hiển thị giờ địa phương hiện tại và di chuyển theo đồng hồ, bao gồm cả hàng của ngày hôm sau sau nửa đêm.

## Cập nhật và công cụ được lưu vào bộ nhớ đệm

**Cài đặt → Cập nhật** hiển thị phiên bản hiện tại, kiểm tra bản phát hành mới hơn và cài đặt các bản cập nhật đã ký. Việc cài đặt bản cập nhật sẽ khởi động lại Deepsand và ngừng chạy hộp cát.

Deepsand giữ các công cụ mà nó xây dựng trong bộ đệm để bản dựng hình ảnh tiếp theo có thể sao chép chúng thay vì biên dịch hoặc tải xuống lại. Bộ nhớ đệm có thể an toàn khi để yên:

- Một mục được xây dựng lại sau hai tuần.
- Ứng dụng hỏi npm và Crate.io xem họ cung cấp những gì cho các phiên bản được lưu trong bộ nhớ đệm ngay sau khi khởi động và sáu giờ một lần. **Kiểm tra ngay** chạy kiểm tra tương tự ngay lập tức.
- Mục nhập bộ nhớ đệm không đúng cho bản dựng sẽ bị loại bỏ, không đáng tin cậy. DeepCode CLI được ghim vào phiên bản thử nghiệm của bản phát hành và là một phần của bản sửa đổi thời gian chạy, do đó việc thay đổi mã pin sẽ xây dựng lại lớp đó trong Lần chạy tiếp theo.

## Cổ phiếu Docker Desktop

Docker Desktop ghi lại mọi thư mục được sử dụng làm liên kết gắn kết và không xóa các mục nhập khi thư mục biến mất. Một danh sách dài các mục cũ có thể làm cho lớp chia sẻ tệp Windows của nó chậm hơn và có nhiều khả năng bị treo hơn.

**Cài đặt → Chia sẻ Docker Desktop** hiển thị số lượng chia sẻ được định cấu hình và số lượng chia sẻ không còn tồn tại. **Cắt tỉa cổ phiếu cũ** dừng Docker Desktop, sao lưu tệp cài đặt của nó, chỉ xóa các chia sẻ có đường dẫn bị thiếu, khởi động lại Docker Desktop và xác minh rằng công cụ phản hồi. Các đường dẫn hiện tại không bao giờ bị xóa.

Đây là hành động bảo trì, không phải thao tác Deepsand thực hiện trong quá trình sử dụng bình thường. Việc cắt tỉa dừng mọi vùng chứa trên máy trong khi Docker Desktop khởi động lại.

## Khi Docker Desktop ngừng trả lời

Trước khi hộp cát khởi động, Deepsand chạy thăm dò đọc giới hạn đối với mọi thư mục máy chủ mà nó sắp gắn kết. Docker Desktop vẫn có thể trả lời mặt phẳng điều khiển của nó (`version`, `ps`, `create`) trong khi lớp chia sẻ tệp của nó dừng phục vụ lệnh gọi `docker cp` đằng sau đầu dò đó. Đầu dò đợi 15 giây, sau đó báo cáo thời gian chạy vùng chứa là không trả lời thay vì đổ lỗi cho thư mục, đồng thời dải trạng thái và hộp lỗi cung cấp **Khởi động lại Docker Desktop** và thử lại.

Deepsand không tự động khởi động lại Docker Desktop vì điều đó sẽ kết thúc mọi vùng chứa trên máy. Nó cũng giúp quá trình dọn dẹp vùng chứa không diễn ra trong khi khởi động: quá trình quét mồ côi khi khởi động và bỏ qua quá trình quét định kỳ trong khi quá trình khởi động đang diễn ra và quá trình dọn dẹp đang diễn ra sẽ kết thúc trước khi đầu dò gắn kết bắt đầu, do đó, việc xóa một vùng chứa gắn trên liên kết cũ không thể chạy đua với đầu dò.

## Cảnh báo tương thích Windows

Docker Desktop yêu cầu Windows 10 22H2 (bản dựng 19044) hoặc mới hơn. Trên bản dựng Windows cũ hơn hoặc khi máy chủ có lịch sử tắt máy hoặc kiểm tra lỗi đột ngột, Deepsand hiển thị cảnh báo sau khi cửa sổ mở ra. Nó không bao giờ chặn quá trình khởi động: **Vẫn tiếp tục** loại bỏ nó trong lần khởi chạy đó và **Đừng hiển thị lại điều này** tắt nó trong **Cài đặt → Hành vi → Cảnh báo khi bản dựng Windows này không được Docker Desktop hỗ trợ**. Việc máy chủ bị treo trên một bản dựng không được hỗ trợ là một vấn đề về máy chủ; `deepsandctl doctor` in bản dựng Windows, các bản ghi tắt máy đột xuất gần đây và lần kiểm tra lỗi cuối cùng để có thể chẩn đoán sau khi khởi động lại.

## Truy cập từ xa

**Cài đặt → Truy cập từ xa** có thể phục vụ cửa sổ Deepsand tới một thiết bị khác qua HTTP. Nó được tắt theo mặc định.

Khi được bật, mỗi trình nghe sẽ có mã thông báo mang, khóa sau nhiều lần thử không thành công và thời gian tồn tại tùy chọn khi khởi động lại. Tắt thời gian tồn tại mặc định trừ khi bạn cần một phiên từ xa chạy dài: một cửa sổ được mở trong một buổi chiều sẽ không còn mở vào tháng tới.

Máy khách từ xa có thể sử dụng cùng một dự án và bề mặt thiết bị đầu cuối, nhưng chúng không thể thay thế thông tin xác thực mô hình của máy chủ, cài đặt bản cập nhật hoặc thoát khỏi quá trình lưu trữ. Những hành động đó vẫn chỉ dành cho máy tính để bàn.

## Các trang liên quan

- [Sử dụng thiết bị đầu cuối DeepCode](./deepcode-terminal)
- [Cách hộp cát hoạt động](./security)
- [Câu hỏi thường gặp](./faq)
