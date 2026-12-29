---
title: Cách hộp cát hoạt động
description: Những gì Deepsand thực thi, những gì bạn quyết định và những gì hộp cát không thể tiếp cận.
---

# Cách hộp cát hoạt động

Nói một cách dễ hiểu: trợ lý có thể làm việc trong dự án bạn đã chọn và trong các thư mục bạn phê duyệt chứ không phải ở nơi nào khác trên máy tính của bạn.

Lời hứa của Deepsand rất hẹp và có thể kiểm tra được: hộp cát có thể tiếp cận thư mục dự án và các thư mục mà bạn cấp rõ ràng, ngoài ra không có gì khác.

## ranh giới

Vùng chứa không có chế độ xem hệ thống tệp máy chủ ngoài các liên kết gắn kết Deepsand đã chọn. Các đường dẫn máy chủ khác không tồn tại bên trong không gian tên gắn kết của vùng chứa, do đó không có tệp máy chủ nào để thoát tới.

Mọi thứ khác được mô tả ở đây là phòng thủ theo chiều sâu trên ranh giới đó.

## Những gì được thi hành

- Chỉ có không gian làm việc và các khoản trợ cấp rõ ràng mới được gắn kết từ máy chủ.
- Bộ đệm phản hồi và thư mục trạng thái được gắn ở chế độ chỉ đọc.
- Ổ cắm thời gian chạy vùng chứa bị từ chối theo tên.
- Hệ thống tập tin gốc của vùng chứa ở chế độ chỉ đọc, với các hệ thống tệp tạm thời có kích thước cho `/tmp` và `/run`.
- Các liên kết tượng trưng được giải quyết trước khi đường dẫn được kiểm tra, do đó liên kết không thể ngụy trang mục tiêu bị cấm.
- Các đặc quyền sẽ bị loại bỏ trước khi DeepCode chạy, và `no-new-privileges` ngăn không cho chúng được lấy lại.

## Chế độ mạng

| Chế độ | Nó cho phép những gì |
| --- | --- |
| Không có | Chỉ điểm cuối của mô hình thông qua proxy Deepsand. |
| Được phép | Điểm cuối của mô hình, proxy và máy chủ hoặc địa chỉ trong danh sách cho phép. |
| Internet | Truy cập Internet, với phạm vi cục bộ và riêng tư bị chặn bên trong vùng chứa. |
| Đầy đủ | Truy cập Internet mà không bị chặn mạng cục bộ. Chỉ sử dụng nó khi hộp cát thực sự cần mạng cục bộ của bạn. |

Tên máy chủ có trong danh sách cho phép sẽ đi qua proxy, proxy này sẽ tự phân giải tên đó và từ chối kết quả trong không gian địa chỉ riêng tư. Quy tắc của vùng chứa cho phép trực tiếp một địa chỉ trong danh sách cho phép vì máy khách cơ sở dữ liệu hoặc chương trình không phải HTTP khác không thể sử dụng proxy. Cổng có tên trong một mục cũng được xuất bản trên loopback của máy chủ, không bao giờ có trên mọi giao diện.

## Bản xem trước là dữ liệu, không phải mã

Khi trợ lý hiển thị bản xem trước HTML hoặc hình ảnh, nội dung sẽ được xác thực trên máy chủ trước khi cửa sổ nhìn thấy nội dung đó. HTML đã được làm sạch, tập lệnh và liên kết bị xóa, và nó được hiển thị trong iframe có thuộc tính `sandbox` trống và chính sách `default-src 'none'` của chính nó. JavaScript không chạy và bản xem trước không thể tải tài nguyên mạng hoặc đọc tệp máy chủ.

Hình ảnh phải phân giải bên trong `/workspace` hoặc một khoản trợ cấp, là tệp PNG, JPEG, GIF hoặc WebP được công nhận và được chuyển đến cửa sổ dưới dạng dữ liệu chứ không phải đường dẫn máy chủ. Băng chuyền áp dụng cùng một xác thực cho mọi trang trình bày và có tổng giới hạn kích thước.

Các nút, trường văn bản, trường hình ảnh, trường tệp và biểu mẫu câu hỏi trả lời bản xem trước là các điều khiển máy chủ gốc bên ngoài iframe. Trợ lý không thể cung cấp lệnh gọi lại hoặc URL. Câu trả lời xem trước là dữ liệu cho mô hình, không bao giờ là cấp quyền: nó không thể thêm giá trị gắn kết, cho phép máy chủ lưu trữ hoặc tiết lộ bí mật. Đóng và chặn là các quyết định về giao diện; chặn sẽ tắt khả năng hiển thị cho dự án. **Chấm dứt hoạt động đại lý** là một hành động của người vận hành cục bộ, không phải là một câu trả lời hay một sự trợ giúp: nó đóng yêu cầu và gửi cùng một ngắt Esc như thiết bị đầu cuối.

Các biện pháp kiểm soát đánh giá tác vụ đều thuộc quyền sở hữu của máy chủ theo cách tương tự. Để xem xét nhiệm vụ hình ảnh, trợ lý chỉ cung cấp id nhiệm vụ; Deepsand xác thực nó, hiển thị các nút **Đánh dấu nhiệm vụ hoàn thành** và **Đánh dấu nhiệm vụ chưa hoàn thành** cố định của riêng nó với nhãn và màu cố định, và từ chối mọi nhãn hiệu, màu sắc, trường kết quả hoặc hành động nút bổ sung từ trợ lý. Nhấp chuột cập nhật danh sách nhiệm vụ của dự án trên máy chủ: hoàn thành đánh dấu nhiệm vụ đã hoàn thành, và chưa hoàn thành sẽ giữ nó ở trạng thái mở và từ chối công cụ hoàn thành của hộp cát cho tác vụ đó cho đến khi được phê duyệt sau. Chính sách hoàn thành nhiệm vụ (mỗi nhiệm vụ hoặc mặc định chung) là quy tắc quy trình làm việc của người vận hành được thực thi bởi máy chủ, không phải là khả năng hộp cát; một cú nhấp chuột xem xét nhiệm vụ không bao giờ cấp một thư mục, một điểm đến mạng, một công cụ hoặc một bí mật.

Việc tải lên trường hình ảnh và tệp sẽ đi qua cùng một đường dẫn đính kèm khi thả thiết bị đầu cuối: một tệp đã có sẵn trong `/workspace` hoặc một khoản trợ cấp được đặt tên tại chỗ, một tập tin bên ngoài cần được xác nhận trước khi nó được sao chép, và chỉ có đường dẫn hộp cát mới tiếp cận được mô hình. Trong khi bản xem trước tạm dừng hộp cát, máy chủ rã đông vùng chứa chỉ dành cho bản sao đó và tạm dừng nó lần nữa; lượt đại lý vẫn bị chặn trên cửa sổ bật lên chưa được trả lời. Các byte được dán hoặc chọn được giới hạn ở mức 25 MB và các tệp lớn tuân theo cùng các quy tắc xác nhận và lưu trữ liên tục được mô tả bên dưới.

Cửa sổ bật lên được khôi phục là cùng một tệp yêu cầu và đi qua cùng một đường dẫn xác thực và trả lời. Điểm đánh dấu `deferred` được máy chủ ghi trong thư mục trạng thái mà hộp cát xem ở chế độ chỉ đọc; một tập tin yêu cầu không thể yêu cầu nó. Việc phát lại câu trả lời sẽ yêu cầu mô hình được tiếp tục thu thập câu trả lời đó bằng `deepsand_check_request`; bản thân nó không cấp gì cả. Bản phát lại được gửi sau khi CLI không hoạt động và dữ liệu đầu vào được nhập trong khi chờ cho đến khi kết thúc.

## Thư mục bạn đính kèm

Việc loại bỏ một thư mục là một quyết định rõ ràng của người vận hành, không phải là điều mà mô hình có thể tự kích hoạt. Hộp thoại cung cấp quyền đọc, quyền đọc/ghi, bản sao vào thư mục đến tạm thời của hộp cát hoặc hủy.

Một khoản trợ cấp cũng trải qua quá trình chuẩn hóa tương tự, kiểm tra đường dẫn bị chặn và chính sách gắn kết như mọi thư mục dùng chung khác, và có thể khởi động lại hộp cát để có thể thêm giá treo mới. Một bản sao sẽ được chuyển đến `/tmp/deepsand-incoming`, nằm ngoài mọi thú cưỡi và biến mất khi vùng chứa được tạo lại. Các liên kết tượng trưng và các tệp đặc biệt bị bỏ qua, bản sao bị giới hạn và mô hình nhận được các đường dẫn hộp cát thay vì đường dẫn máy chủ. Việc hủy không đính kèm gì và để lại lời nhắc hoặc cửa sổ bật lên như cũ.

Một tệp bị rớt trên 64 MiB sẽ được sao chép vào `/home/deepcode/.deepcode/attachments` trong ổ đĩa trạng thái được hỗ trợ bằng đĩa của hộp cát thay vì `/tmp` được hỗ trợ bởi RAM, vì vậy tải lên rất lớn không thể làm cạn kiệt bộ nhớ của vùng chứa. Các tệp có kích thước từ 128 MiB trở lên cũng yêu cầu xác nhận kích thước trước khi sao chép bất kỳ byte nào, và một tệp vừa lớn vừa từ bên ngoài dự án sẽ được xác nhận một lần trong cùng một hộp thoại. Cả hai đích đến đều không nằm trong phạm vi gắn kết hoặc trợ cấp của dự án và cũng không hiển thị đường dẫn máy chủ đến mô hình.

## Biên tập bí mật

Trước khi yêu cầu mô hình rời khỏi hộp cát, Deepsand thay thế các giá trị bí mật của dự án đã biết và khóa mô hình API trong nội dung yêu cầu bằng `[SECRET REDACTED]`. Nó cũng sắp xếp lại các giá trị đó từ các tệp văn bản mà máy chủ sao chép vào hộp cát, vậy là `.env` bị rớt, JSON hoặc nhật ký vô tình không mang thông tin xác thực vào cuộc trò chuyện. Các tập tin đã có trong dự án không bao giờ được viết lại.

Đây là sự giảm thiểu tai nạn, không phải là ranh giới bảo mật. Nó khớp với các giá trị chính xác và mã hóa JSON hoặc URL phổ biến của chúng; nó có thể bỏ lỡ một giá trị đã được chia, được biến đổi hoặc mã hóa theo cách khác, một giá trị ngắn hơn tám ký tự, tập tin nhị phân hoặc nén, và lưu lượng truy cập mà đại lý gửi qua một khách hàng khác. Nó không thay đổi tiêu đề Ủy quyền xác thực cuộc gọi mô hình.

## Những gì bạn quyết định

Deepsand không bao giờ tự động cấp quyền truy cập. Một yêu cầu sẽ đến với bạn bằng đường dẫn, máy chủ, công cụ hoặc tài nguyên mà nó yêu cầu và hộp cát sẽ bị tạm dừng cho đến khi bạn quyết định.

Yêu cầu về thứ gì đó mà hộp cát đã có sẽ bị từ chối kèm theo lời giải thích, bởi vì sự cho phép tự động sẽ là sự đồng ý mà bạn chưa bao giờ đưa ra. Bất cứ điều gì mơ hồ đều đến với bạn.

## Những gì nó không bảo vệ chống lại

- Nhà cung cấp mô hình có thể xem nội dung bạn gửi cho nó.
- Các tệp bạn đặt trong không gian làm việc sẽ hiển thị trong hộp cát và có thể bị thay đổi hoặc xóa.
- Một công cụ hoặc hướng dẫn mô hình không đúng định dạng vẫn có thể yêu cầu quyền truy cập. Quyết định vẫn là của bạn.
- Docker chính nó nằm ngoài ranh giới. Luôn cập nhật Docker Desktop và hệ điều hành máy chủ.

## Đọc thêm

Mô hình bảo mật đầy đủ, bao gồm các thử nghiệm xác nhận từng thuộc tính, nằm trong [docs/SECURITY.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

Kiến trúc được mô tả trong [docs/ARCHITECTURE.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
