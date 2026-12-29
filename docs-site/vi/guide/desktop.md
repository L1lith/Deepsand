---
title: Tính năng máy tính để bàn
description: >-
  Xem trước đại lý và đánh giá nhiệm vụ, hàng đợi nhiệm vụ và các tác nhân phụ, chủ đề và hiệu ứng
  âm thanh, kết thúc một cuộc chạy, tiếp tục và tự động tiếp tục các dự án, từ bỏ hoàn toàn, hành vi
  khởi động và khay, cập nhật, Docker Desktop phục hồi và chia sẻ, Windows khả năng tương thích và
  truy cập từ xa.
---

# Tính năng máy tính để bàn

Trang này bao gồm các tính năng hữu ích khi Deepsand được cài đặt. Nếu bạn vẫn đang thiết lập dự án đầu tiên của mình, hãy bắt đầu với [Bắt đầu](./getting-started).

Cài đặt được tổ chức thành các tab: **Tổng quan**, **chủ đề**, **Đại lý**, **Hộp cát**, **Thông tin xác thực**, **Hiệu ứng âm thanh**, **Truy cập từ xa** và **Cập nhật**. Các phần bên dưới đặt tên cho tab nơi mỗi điều khiển tồn tại.

## Xem trước đại lý

Trợ lý có thể hiển thị một trang hoặc một hình ảnh trong cửa sổ riêng của Deepsand thay vì chỉ mô tả nó trong thiết bị đầu cuối. Nội dung được hiển thị bởi máy chủ chứ không phải bởi sandbox.

**Hiển thị hình ảnh được bật theo mặc định** cho các dự án mới; **Xem trước HTML được chọn tham gia**. Mỗi khả năng có ba câu trả lời trong **Công cụ → Giao diện đại lý**: **Mặc định**, **Đã bật** và **Tàn tật**:

- **xem trước HTML** — một trang tĩnh dành cho mô hình, lựa chọn bố cục hoặc so sánh trực quan.
- **Hiển thị hình ảnh** — một hình ảnh hoặc băng chuyền gồm tối đa 12 hình ảnh từ dự án hoặc thư mục dùng chung.

**Mặc định** tuân theo mặc định chung tùy chỉnh của bạn trong **Cài đặt → Tác nhân → Mặc định dự án mới**, thì mặc định tích hợp của Deepsand (bật hình ảnh, Tắt HTML). Lựa chọn **Đã bật** hoặc **Tàn tật** của chính dự án sẽ thắng. Các dự án hiện có từ trước khi cài đặt này được giới thiệu sẽ giữ nguyên câu trả lời mà chúng đã có cho đến khi bạn thay đổi nó.

Công cụ danh mục sử dụng cùng một câu trả lời ba chiều. **Công cụ → Định cấu hình mặc định chung…** đặt Mặc định tùy chỉnh cho từng công cụ; các dự án mới bắt đầu ở Mặc định và lựa chọn Bật hoặc Tắt của chính dự án vẫn thắng.

### Bản xem trước có thể hiển thị những gì

Bản xem trước HTML được vệ sinh trên máy chủ. JavaScript không bao giờ chạy và bản xem trước không thể tải các trang, biểu mẫu hoặc tệp từ xa từ máy tính của bạn. Điều này là có chủ ý: nhân viên sẽ có thể hiển thị cho bạn kết quả mà không cần nhận trình duyệt trực tiếp bên trong cửa sổ đặc quyền.

Bản xem trước hình ảnh chấp nhận các tệp PNG, JPEG, GIF và WebP từ `/workspace` hoặc thư mục dùng chung. Máy chủ xác thực tệp và gửi dữ liệu hình ảnh cửa sổ, không bao giờ gửi đường dẫn máy chủ. Một băng chuyền có thể chứa nhiều hình ảnh; sử dụng các mũi tên, dấu chấm hoặc phím mũi tên trái và phải để duyệt chúng.

### Nút, trường văn bản, trường hình ảnh và trường tệp

Đối với bản xem trước thông thường, trợ lý có thể thêm các nút, trường văn bản, trường hình ảnh, trường tệp hoặc một mẫu câu hỏi ngắn bên dưới bản xem trước. Các điều khiển này là tùy chọn và trợ lý sẽ chọn nhãn của chúng. Một nút gửi id hành động của nó; một trường văn bản sẽ gửi nội dung bạn nhập. Câu trả lời dạng băng chuyền cũng cho trợ lý biết bạn đang xem hình ảnh nào. Các nút xem lại tác vụ được mô tả bên dưới là một ngoại lệ: Deepsand sở hữu các điều khiển đó.

**trường hình ảnh** mở bộ chọn hình ảnh gốc hoặc chấp nhận tệp PNG, JPEG, GIF hoặc WebP bị rơi. **trường tập tin** chấp nhận bất kỳ tập tin nào. Hoặc cũng có thể chấp nhận một thư mục bị rơi: Deepsand hỏi có cấp quyền truy cập đọc thư mục hay không, cấp cho nó quyền truy cập đọc/ghi, hoặc sao chép nó vào thư mục đến tạm thời của hộp cát. Một tệp hoặc thư mục bên trong `/workspace` hoặc một khoản trợ cấp được đặt tên ở nơi hộp cát đã nhìn thấy nó; mọi thứ từ nơi khác sẽ được sao chép vào `/tmp/deepsand-incoming` sau khi bạn xác nhận. Các tệp lớn tuân theo quy tắc của thiết bị đầu cuối: trên 64 MiB, họ chuyển đến thư mục tệp đính kèm được hỗ trợ bằng đĩa trong ổ đĩa trạng thái liên tục của hộp cát thay vì `/tmp` được hỗ trợ bởi RAM, các tệp từ 128 MiB trở lên yêu cầu xác nhận kích thước trước, và các câu hỏi bên ngoài và tệp lớn được kết hợp thành một hộp thoại khi áp dụng cả hai. Bộ chọn và byte đã dán được giới hạn ở mức 25 MB. Chỉ các đường dẫn hộp cát mới được trả về mô hình, không bao giờ là đường dẫn máy chủ.

Cả bản xem trước và hình ảnh HTML cũng có thể mang **dạng câu hỏi**: một nhận xét tùy chọn hoặc một loạt câu hỏi ngắn được gửi cùng nhau. Mỗi câu hỏi sẽ có một nhãn gốc và phần giữ chỗ tùy chọn hoặc trường nhiều dòng bên ngoài bản xem trước. Câu trả lời đi kèm với phần còn lại của câu trả lời thuyết trình; nó vẫn là dữ liệu cho mô hình chứ không phải là quyết định cấp phép.

### Đánh giá tác vụ do máy chủ kiểm soát

Khi một hình ảnh hoàn thành một tác vụ đang hoạt động, trợ lý có thể chuyển `task_review: { task_id }` đến `deepsand_show_image`. Deepsand thêm các nút **Đánh dấu nhiệm vụ hoàn thành** và **Đánh dấu nhiệm vụ chưa hoàn thành** cố định của riêng nó bên dưới hình ảnh, với nhãn được bản địa hóa và kiểu dáng cố định màu xanh lá cây/đỏ. Trợ lý chỉ cung cấp id nhiệm vụ: nó không thể chọn nhãn của chúng, màu sắc, cờ kết quả hoặc phê duyệt, và nó không thể thêm các hành động nút cùng với việc xem xét nhiệm vụ (nó vẫn có thể đặt câu hỏi phản hồi). Điều này giữ cho việc kiểm soát quyết định nằm ngoài tầm tay của trợ lý.

Nhấp chuột của bạn sẽ tự cập nhật hàng đợi nhiệm vụ:

- **Đánh dấu nhiệm vụ hoàn thành** đánh dấu nhiệm vụ đã hoàn thành.
- **Đánh dấu nhiệm vụ chưa hoàn thành** giữ nhiệm vụ mở và chặn công cụ hoàn thành của chính trợ lý cho nhiệm vụ đó cho đến khi bạn phê duyệt đánh giá sau.

Một tác vụ có thể yêu cầu phê duyệt hình ảnh cho mỗi tác vụ hoặc thông qua mặc định chung trong **Cài đặt → Tác nhân → Hoàn thành nhiệm vụ**. Xem [Nhiệm vụ và phê duyệt hoàn thành](#tasks-and-completion-approval). Câu trả lời đánh giá nhiệm vụ vẫn là dữ liệu cho mô hình và không bao giờ cấp quyền truy cập, thư mục, đích mạng hoặc bí mật.

Ba câu trả lời có thể là:

- **Đã gửi** — bạn đã chọn một nút hoặc gửi một trường. Trợ lý nhận được lựa chọn và bất kỳ đường dẫn văn bản hoặc tệp đính kèm nào. Với việc xem xét nhiệm vụ, câu trả lời sẽ đưa ra quyết định về nhiệm vụ của bạn và người tổ chức đã cập nhật nhiệm vụ đó.
- **Đã đóng** — bạn đã loại bỏ bản xem trước mà không chọn. Trợ lý được yêu cầu không mở lại cái tương tự.
- **Bị chặn** — bạn cũng đã tắt khả năng hiển thị này cho dự án. Đó là quyết định cuối cùng của dự án; hãy bật lại trong **Công cụ** nếu bạn đổi ý.

Bản xem trước là **không phải là hộp thoại cấp phép**. Việc trả lời một người không bao giờ cấp một thư mục, đích mạng hoặc bí mật. Khi trợ lý cần quyền truy cập, trợ lý vẫn sử dụng yêu cầu cấp phép thông thường.

### Toàn màn hình, chấm dứt và chặn

Sử dụng nút bốn góc để mở rộng bản xem trước ra toàn bộ cửa sổ và **×** màu đỏ để đóng nó. Menu **…** chứa **Chấm dứt hoạt động đại lý** và **Chặn cho dự án này**.

**Đóng** loại bỏ cửa sổ bật lên và để mô hình tiếp tục với kết quả. **Chấm dứt hoạt động đại lý** dừng lượt hiện tại thay vào đó: Deepsand đóng yêu cầu, làm tan băng hộp cát nếu cửa sổ bật lên đang giữ nó, và gửi cùng một ngắt Esc như thiết bị đầu cuối. Dự án và vùng chứa của nó tiếp tục chạy. Việc chặn sẽ tắt khả năng hiển thị của dự án và điều đó là cuối cùng cho đến khi bạn bật lại trong **Công cụ**.

Deepsand ghi nhớ toàn màn hình riêng biệt đối với các bản xem trước và hình ảnh HTML, do đó, bản xem trước tiếp theo cùng loại sẽ mở ra theo cách lần cuối bạn rời khỏi nó.

### Cửa sổ bật lên được khôi phục

Yêu cầu cấp phép hoặc bản xem trước chưa được trả lời sẽ không bị loại bỏ khi phiên dừng, ứng dụng đóng hoặc Docker Desktop chuyển sang chế độ ngủ. Máy chủ lưu trữ yêu cầu; trong lần chạy tiếp theo, nó sẽ tiếp tục cuộc trò chuyện cuối cùng và mở lại cửa sổ bật lên với **"Đã khôi phục từ phiên trước. Câu trả lời của bạn sẽ tiếp tục cuộc trò chuyện."**

Việc trả lời sẽ ghi lại quyết định thông thường và đưa câu trả lời trở lại cuộc trò chuyện được tiếp tục. Lệnh gọi công cụ trong vùng chứa cũ không bao giờ được thực hiện lại, vì vậy hộp thoại tương tự không thể mở lại sau khi bạn trả lời nó; quyết định được gửi đến mô hình thay vì bị mất khi quá trình đã dừng. Khi CLI được tiếp tục báo cáo rằng phiên của nó đã được tải và đầu vào nhắc nhở của nó đã sẵn sàng, Deepsand tự gửi tin nhắn được xếp hàng đợi và thử lại nếu lần gửi đầu tiên được hợp nhất. Đầu vào đã nhập sẽ đợi cho đến khi quá trình gửi đó kết thúc thay vì tham gia nó. Câu trả lời bật lên được khôi phục không được theo sau bởi `/continue` tự động, vì câu trả lời đã là phần tiếp theo.

## Nhiệm vụ và phê duyệt hoàn thành

Tab **Nhiệm vụ** chứa hàng đợi nhiệm vụ cho dự án. Viết một tác vụ trong trình soạn thảo, tùy ý đính kèm các tệp hoặc thư mục và chọn xem **Tự động gửi** có nên gửi nó ngay khi nhân viên được nhắc hay không. Các tệp đính kèm được sao chép hoặc phân giải vào hộp cát khi tác vụ được gửi đi và tác nhân nhận được đường dẫn hộp cát thay vì đường dẫn máy chủ. Hàng đợi tương tự được hiển thị cho tác nhân thông qua các công cụ tác vụ của nó (`deepsand_tasks_list`, `deepsand_task_claim`, và các công cụ liên quan).

Một tác vụ có thể là **Chưa giải quyết**, **Đã gửi**, **Đang chờ câu trả lời**, hoặc **Xong**, và có thể được đánh dấu **Đã bỏ qua**. Bạn có thể chỉnh sửa, sắp xếp lại, đánh dấu là xong, mở lại hoặc xóa một tác vụ khỏi hàng của nó. Khi người đại diện đặt câu hỏi về một nhiệm vụ, nhiệm vụ được đặt ở dạng **Đang chờ câu trả lời** để tổng đài viên có thể tiếp tục với nhiệm vụ khác; hãy trả lời nó trong tab Nhiệm vụ và nhiệm vụ sẽ lại chuyển sang trạng thái chờ xử lý. Đại lý cũng có thể đề xuất các nhiệm vụ tiếp theo trong thẻ gợi ý không chặn; các mục được chấp nhận sẽ được thêm dưới dạng các tác vụ đang chờ xử lý với tính năng tự động gửi đi. Hàng đợi là dữ liệu dành cho tác nhân, không bao giờ là quyền: không có gì trong đó mở rộng phạm vi mà hộp cát có thể tiếp cận.

### Phê duyệt hoàn thành

Mọi nhiệm vụ đều có quy tắc hoàn thành:

- **Cài đặt → Tác nhân → Hoàn thành nhiệm vụ** đặt mặc định cho toàn ứng dụng: **Cho phép hoàn thành im lặng** (mặc định) cho phép tác nhân kết thúc bằng `deepsand_task_complete`; **Yêu cầu phê duyệt hình ảnh** từ chối công cụ đó.
- Mỗi tác vụ có thể ghi đè giá trị mặc định từ bộ chọn **Hoàn thành** trong hàng của nó hoặc trong trình soạn thảo tác vụ mới: **Sử dụng mặc định chung**, **Cho phép hoàn thành im lặng**, hoặc **Yêu cầu phê duyệt hình ảnh**. Cài đặt theo từng tác vụ sẽ vượt qua mặc định chung.

Khi một tác vụ yêu cầu phê duyệt hình ảnh, nhân viên hỗ trợ phải hoàn thành việc đánh giá nhiệm vụ bằng hình ảnh (`deepsand_show_image` với `task_review: { task_id }`), cần kích hoạt hiển thị hình ảnh, hoặc bạn có thể tự đánh dấu nhiệm vụ đã thực hiện trong tab Nhiệm vụ. `deepsand_task_complete` bị máy chủ từ chối thực hiện các nhiệm vụ đó. Sau khi bạn chọn **Đánh dấu nhiệm vụ chưa hoàn thành** trong bài đánh giá, máy chủ sẽ từ chối công cụ hoàn thành của tổng đài viên cho nhiệm vụ đó cho đến khi bạn phê duyệt bài đánh giá sau. Đánh dấu một nhiệm vụ đã hoàn thành và các nút xem lại nhiệm vụ là các thao tác của người vận hành; chúng không được cấp phép và không bao giờ mở rộng hộp cát.

## Đại lý và đại lý phụ

Tab **Đại lý** hiển thị cây tác nhân và bảng ghi chỉ đọc cho dự án đang hoạt động. DeepCode có thể chạy các tác nhân phụ trong cùng một quy trình CLI, cung cấp cho mỗi đứa trẻ bối cảnh riêng trong khi vẫn chia sẻ hộp cát và các quyền. Cây liệt kê tác nhân chính và các tác nhân phụ của nó cùng với trạng thái và số lượng mã thông báo; **Mở đại lý hoạt động** cho phép bạn xem nhiều bản ghi cạnh nhau.

Việc chọn một tác nhân sẽ tập trung thiết bị đầu cuối dùng chung vào phiên đó, và dock thiết bị đầu cuối trong tab Đại lý sử dụng thiết bị đầu cuối giống như tab **Phần cuối**: đại lý chuyển đổi thay đổi quan điểm, không phải là quá trình tác nhân cơ bản. Các tác nhân phụ rất hữu ích cho các tác vụ độc lập trong hàng đợi; họ kế thừa cùng một hộp cát dự án và không thể tự cấp, hoặc đại lý mẹ, bất kỳ quyền truy cập bổ sung nào.

## Chủ đề và hiệu ứng âm thanh

**Cài đặt → Chủ đề** thay đổi giao diện của cửa sổ và thiết bị đầu cuối. Chủ đề áp dụng ngay lập tức và được lưu cùng với cài đặt của bạn:

- **Nửa đêm** — giao diện tối ban đầu và mặc định.
- **Kẹo Chạng vạng** — chủ đề màu tím đậm với các điểm nhấn màu hồng.
- **Ánh sáng ban ngày** — một chủ đề ánh sáng trong trẻo.
- **Frutiger Aero** — độ dốc màu xanh lam và xanh lục bóng với hoạt ảnh bong bóng tùy chọn.
- **hoàng hôn ember** — độ dốc màu hổ phách đậm và hoa hồng ấm áp.
- **Á hậu T-Rex** — một chủ đề giấy ấm áp với trình chạy pixel tự phát đằng sau các tấm kính. Nhấn `W`, `↑` hoặc `Space` để tiếp quản và nhảy; chế độ lái tự động sẽ tiếp tục sau vài giây. Tắt chuyển động để loại bỏ hoàn toàn người chạy.
- **Hoàng hôn sóng hơi** — cảnh hoàng hôn neon theo quy trình với ba bảng màu (**Hoàng hôn màu đỏ tươi**, **Miami Aqua** và **Nửa đêm Chrome**), thanh trượt **Tốc độ chân trời** từ 60 đến 160 BPM (mặc định 112) và **đường quét CRT** tùy chọn.

**Chủ đề chuyển động** có thể được tắt trên toàn cầu để loại bỏ các lớp trang trí như bong bóng Frutiger Aero, Á hậu T-Rex và cảnh Vaporwave. **Tốc độ hoạt ảnh** chia tỷ lệ chuyển động của chủ đề đã chọn; 100% là bình thường. Cài đặt chủ đề và hoạt ảnh là tùy chọn cửa sổ cục bộ và không thay đổi hộp cát, quyền hoặc chính sách mạng.

**Cài đặt → Hiệu ứng âm thanh** phát ra âm thanh ngắn khi Deepsand cần bạn chú ý. Hiệu ứng âm thanh bị tắt theo mặc định. Khi được kích hoạt, bạn có thể chọn âm thanh và âm lượng cho từng sự kiện - nhân viên xin phép hoặc cần câu trả lời, người đại diện trình bày một bài thuyết trình, quá trình xây dựng hình ảnh thời gian chạy hoàn tất, hoặc hộp cát dừng đột ngột hoặc không khởi động được. Bất kỳ sự kiện nào cũng có thể sử dụng tệp âm thanh cài sẵn hoặc tệp âm thanh tùy chỉnh mà bạn tải lên (MP3, WAV, OGG, M4A, AAC, FLAC hoặc WebM, mỗi tệp có dung lượng tối đa 8 MB). Âm lượng là tỷ lệ phần trăm của âm lượng bình thường và có thể được tăng lên tới 1000%. Hai điều kiện tùy chọn giới hạn khi âm thanh phát: chỉ khi bạn rời khỏi bàn phím trong khoảng thời gian đã chọn (30 giây đến 15 phút), và/hoặc chỉ khi cửa sổ Deepsand không được lấy nét. Nếu cả hai đều bật thì cả hai đều phải đúng. **Phát âm thanh thử nghiệm** phát âm thanh ngay cả khi hiệu ứng âm thanh tắt. Âm thanh là một tính năng giao diện người dùng cục bộ; chúng không ảnh hưởng đến hành vi của tác nhân hoặc hộp cát.

## Thời gian và trạng thái nhàn rỗi

Deepsand tạm dừng hộp cát sau năm phút yên tĩnh. Đọc hoặc điền vào cửa sổ bật lên được tính là hoạt động; một cửa sổ bật lên chưa được trả lời sẽ được coi là không hoạt động khi nó đã được mở trong cùng khoảng thời gian, và yêu cầu của nó được lưu vào bộ đệm cho lần chạy tiếp theo.

Sau ba mươi phút yên tĩnh, khi mọi hộp cát đều ở trạng thái rảnh, Deepsand dừng Docker Desktop để giải phóng bộ nhớ. Một vùng chứa mà nó không thể giải thích — một ứng dụng khác, một phiên bản Deepsand khác hoặc một phiên bản mồ côi — giúp VM tiếp tục chạy.

Cửa sổ hiển thị trạng thái ở ba nơi:

- **Danh sách dự án:** **hỏi** đối với yêu cầu đang chờ xử lý, **cầm** trong khi quyết định được mở, và **nhàn rỗi** khi hộp cát bị tạm dừng do không hoạt động.
- **Thanh đầu cuối:** “tạm dừng khi không hoạt động - gõ để tiếp tục”, “tạm dừng trong khi chờ câu trả lời của bạn” hoặc “tiếp tục…” trong lần nhấn phím đầu tiên.
- **trạng thái Docker:** **Docker đang ngủ** sau giai đoạn thứ hai, bằng nút **Bắt đầu Docker Desktop**. Hành động Docker của menu nguồn thay đổi giữa **Bắt đầu** và **Khởi động lại** theo cùng một cách.

## Thoát khỏi Desktop và khay

Nút nguồn ở cuối thanh bên trái sẽ mở ra một menu nhỏ có **Thu nhỏ vào khay**, một hành động Docker hiển thị **Bắt đầu Docker Desktop** khi nó đang ngủ và **Khởi động lại Docker Desktop** khi nó đang chạy, và **Thoát khỏi máy tính để bàn**. Thoát là một lối thoát thực sự: nó loại bỏ biểu tượng trên khay, đóng cửa sổ và dừng các hộp cát. Nó không để lại một tiến trình ẩn trên thanh tác vụ.

Thoát cũng thoát Docker Desktop theo mặc định, sau khi hộp cát dừng lại, vì vậy VM của Docker không tồn tại thường trú. Docker Desktop chỉ bị dừng khi không có vùng chứa nào khác đang sử dụng nó, vì việc dừng nó sẽ kết thúc mọi vùng chứa trên máy. **Cài đặt → Cài đặt chung → Đóng → Thoát Docker Desktop khi Deepsand thoát** tắt cái này đi; **Thoát và dừng sandbox** của khay cũng tuân theo quy tắc tương tự.

Nút đóng bình thường theo **Cài đặt → Chung → Đóng**:

- Khi tắt **gần khay**, đóng cửa sổ sẽ dừng hộp cát và thoát, và cài đặt Docker Desktop được áp dụng giống như đối với menu nguồn.
- Khi bật nó, cửa sổ sẽ ẩn và biểu tượng khay sẽ quay trở lại; Docker Desktop bị bỏ lại một mình.

**Cài đặt → Cài đặt chung → Khởi động** kiểm soát xem Deepsand có bắt đầu hay không, với một cửa sổ, hoặc ở chế độ nền mà không có ai. Khởi động ở chế độ nền giúp biểu tượng khay luôn sẵn có để có thể mở cửa sổ.

## Tiếp tục dự án và tiếp tục cuộc trò chuyện

Hai cài đặt riêng biệt trong **Cài đặt → Chung → Hành vi** kiểm soát những gì xảy ra khi dự án bắt đầu:

- **Tiếp tục các dự án khi ra mắt** (tắt theo mặc định) bắt đầu mọi dự án đang chạy khi Deepsand đóng lần cuối. Công tắc **Khi ra mắt** cho mỗi dự án trong **Quyền** vẫn khả dụng để chỉ bắt đầu dự án đó.
- **Tự động tiếp tục khi bắt đầu** (bật theo mặc định) gửi `/continue` khi bắt đầu tiếp tục cuộc trò chuyện trước đó với `--last`, cho dù bạn đã nhấn **Chạy** hay dự án vẫn tiếp tục khi khởi chạy.

Trước khi gửi `/continue`, Deepsand đọc chỉ mục phiên riêng của DeepCode từ khối lượng trạng thái của dự án và kiểm tra trạng thái của cuộc hội thoại `--last` sẽ mở ra. Chỉ những lượt chưa hoàn thành — `processing`, `pending` hoặc `failed` — vẫn được tiếp tục. Phiên `completed` được giữ nguyên vì tác vụ đã hoàn thành, `interrupted` ghi lại hành động dừng có chủ ý, và các trạng thái thuộc về câu trả lời của nhà điều hành (`waiting_for_user`, `ask_permission`, `permission_denied`) không được đưa ra lượt tổng hợp. Trạng thái không thể đọc được bỏ qua việc tự động tiếp tục thay vì đoán.

Phiên mới không bao giờ nhận được `/continue`. Nó cũng bị bỏ qua khi một câu trả lời bật lên được khôi phục đã được xếp hàng đợi, khi phiên đang ở trên dấu nhắc GUI được khôi phục (trả lời lời nhắc đó là sự tiếp tục), hoặc khi cửa sổ bật lên về quyền hoặc bản xem trước xuất hiện đầu tiên, hoặc khi bạn tự dừng lần chạy trước bằng `Ctrl+T`, `Esc`, **Dừng lại**, hoặc **Chấm dứt hoạt động đại lý**. Deepsand đợi CLI được tiếp tục báo cáo rằng đầu vào nhắc nhở của nó đã sẵn sàng trước khi gửi `/continue` hoặc một câu trả lời được xếp hàng đợi, thử lại một lần gửi đã được kết hợp với lời nhắc, và giữ nội dung đã nhập cho đến khi quá trình gửi kết thúc thay vì để nó tham gia vào tin nhắn. Tự động tiếp tục sử dụng mã thông báo mô hình mà không cần lời nhắc mới, vì vậy nó có thể bị tắt trên toàn cầu hoặc bị ghi đè cho mỗi dự án trong **Quyền → Khi khởi chạy** (**Sử dụng cài đặt chung**, **Luôn tiếp tục**, hoặc **Không bao giờ tự động tiếp tục**).

## Chỉ báo giá DeepSeek

Khi mô hình đã giải quyết của dự án đã chọn API là điểm cuối của chính DeepSeek (`api.deepseek.com`, bao gồm cả các đường dẫn được phiên bản của nó), tiêu đề hiển thị huy hiệu **Giá tăng đột biến của DeepSeek** hoặc **DeepSeek ngoài giờ cao điểm**. Các dự án nhắm đến nhà cung cấp khác sẽ không nhận được huy hiệu, ngay cả khi họ đặt tên cho mô hình DeepSeek.

API chính thức của DeepSeek tính phí cao nhất trong hai khoảng thời gian các ngày trong tuần — **01:00–04:00 UTC** và **06:00–10:00 UTC**, Thứ Hai đến thứ Sáu. Cuối tuần và ngày lễ của Trung Quốc là thời gian thấp điểm; chỉ báo không theo dõi lịch nghỉ lễ của Trung Quốc và biểu đồ cho biết như vậy.

- **Di chuột** phía trên huy hiệu để hiển thị biểu đồ hàng tuần trong khi con trỏ vẫn ở trên huy hiệu hoặc biểu đồ.
- **nhấp chuột** để ghim biểu đồ mở cho đến khi bạn nhấp lại vào huy hiệu, nhấp vào nơi khác hoặc nhấn Escape.
- Biểu đồ được sắp xếp theo ngày theo múi giờ địa phương của bạn, với phạm vi cao nhất ở dạng sáng/chiều 12 giờ. Phút chỉ được hiển thị khi chúng khác 0, vì vậy `11PM` được hiển thị thay vì `11:00PM`, trong khi vùng nửa giờ hiển thị `6:30AM`.
- Điểm đánh dấu dọc sáng trên hàng hôm nay hiển thị giờ địa phương hiện tại và di chuyển theo đồng hồ, bao gồm cả hàng của ngày hôm sau sau nửa đêm.

## Cập nhật và công cụ được lưu vào bộ nhớ đệm

**Cài đặt → Cập nhật** hiển thị phiên bản hiện tại, kiểm tra bản phát hành mới hơn và cài đặt các bản cập nhật đã ký. Quá trình cài đặt bản cập nhật sẽ khởi động lại Deepsand và ngừng chạy hộp cát.

Deepsand giữ các công cụ mà nó xây dựng trong bộ đệm để bản dựng hình ảnh tiếp theo có thể sao chép chúng thay vì biên dịch hoặc tải xuống lại. Bộ nhớ đệm có thể an toàn khi để yên:

- Một mục được xây dựng lại sau hai tuần.
- Ứng dụng hỏi npm và Crates.io xem họ cung cấp những gì cho các phiên bản được lưu trong bộ nhớ đệm ngay sau khi khởi động và sáu giờ một lần. **Kiểm tra ngay** chạy kiểm tra tương tự ngay lập tức.
- Mục nhập bộ nhớ đệm không đúng cho bản dựng sẽ bị loại bỏ, không đáng tin cậy. DeepCode CLI được ghim vào phiên bản thử nghiệm của bản phát hành và là một phần của bản sửa đổi thời gian chạy, do đó việc thay đổi mã pin sẽ xây dựng lại lớp đó trong lần chạy tiếp theo.

## Docker Desktop chia sẻ

Docker Desktop ghi lại mọi thư mục được sử dụng làm liên kết gắn kết và không xóa các mục khi thư mục biến mất. Một danh sách dài các mục cũ có thể làm cho lớp chia sẻ tệp Windows của nó chậm hơn và dễ bị treo hơn.

**Cài đặt → Hộp cát → Docker Desktop chia sẻ** hiển thị số lượng chia sẻ được định cấu hình và số lượng chia sẻ không còn tồn tại. **Cắt tỉa cổ phiếu cũ** dừng Docker Desktop, sao lưu tập tin cài đặt của nó, chỉ xóa những chia sẻ có đường dẫn bị thiếu, khởi động lại Docker Desktop và xác minh rằng động cơ đã phản hồi. Các đường dẫn hiện tại không bao giờ bị xóa.

Đây là hành động bảo trì, không phải hành động Deepsand thực hiện trong quá trình sử dụng bình thường. Quá trình cắt tỉa sẽ dừng mọi vùng chứa trên máy trong khi Docker Desktop khởi động lại.

## Khi Docker Desktop ngừng trả lời

Trước khi hộp cát bắt đầu, Deepsand chạy một thăm dò đọc giới hạn đối với mọi thư mục máy chủ mà nó sắp gắn kết. Docker Desktop vẫn có thể trả lời mặt phẳng điều khiển của nó (`version`, `ps`, `create`) trong khi lớp chia sẻ tệp của nó ngừng phục vụ lệnh gọi `docker cp` đằng sau đầu dò đó. Đầu dò chờ 15 giây, sau đó báo cáo thời gian chạy vùng chứa là không trả lời thay vì đổ lỗi cho thư mục, và dải trạng thái cũng như hộp lỗi cung cấp **Khởi động lại Docker Desktop** và thử lại.

Deepsand không tự động khởi động lại Docker Desktop, bởi vì điều đó kết thúc mọi container trên máy. Nó cũng giúp việc dọn dẹp container không chạy trong khi khởi động: quá trình quét mồ côi khi khởi động và quá trình quét định kỳ bị bỏ qua khi đang khởi động, và quá trình dọn dẹp đang diễn ra sẽ kết thúc trước khi quá trình gắn đầu dò bắt đầu, vì vậy việc xóa một thùng chứa được gắn kết cũ không thể chạy đua với đầu dò.

## Cảnh báo tương thích Windows

Docker Desktop yêu cầu Windows 10 22H2 (bản dựng 19044) hoặc mới hơn. Trên bản dựng Windows cũ hơn, hoặc khi máy chủ có lịch sử tắt máy hoặc kiểm tra lỗi bất ngờ, Deepsand hiển thị cảnh báo sau khi cửa sổ mở ra. Nó không bao giờ chặn sự khởi đầu: **Vẫn tiếp tục** loại bỏ nó trong lần ra mắt đó, và **Đừng hiển thị lại điều này** tắt nó trong **Cài đặt → Chung → Hành vi → Cảnh báo khi bản dựng Windows này không được Docker Desktop hỗ trợ**. Việc máy chủ bị treo trên bản dựng không được hỗ trợ là sự cố về máy chủ; `deepsandctl doctor` in bản dựng Windows, các bản ghi tắt máy bất ngờ gần đây và lần kiểm tra lỗi cuối cùng để có thể chẩn đoán lỗi sau khi khởi động lại.

## Truy cập từ xa

**Cài đặt → Truy cập từ xa** có thể phục vụ cửa sổ Deepsand tới một thiết bị khác qua HTTP. Nó được tắt theo mặc định.

Khi được bật, mỗi trình nghe sẽ có mã thông báo mang, khóa sau nhiều lần thử không thành công và thời gian tồn tại tùy chọn khi khởi động lại. Tắt thời gian tồn tại mặc định trừ khi bạn cần một phiên từ xa chạy dài: một cửa sổ được mở trong một buổi chiều sẽ không còn mở vào tháng tới.

Máy khách từ xa có thể sử dụng cùng một dự án và bề mặt thiết bị đầu cuối, nhưng chúng không thể thay thế thông tin xác thực mô hình của máy chủ, cài đặt bản cập nhật hoặc thoát khỏi quá trình lưu trữ. Những hành động đó vẫn chỉ dành cho máy tính để bàn.

## Các trang liên quan

- [Sử dụng thiết bị đầu cuối DeepCode](./deepcode-terminal)
- [Cách hộp cát hoạt động](./security)
- [Câu hỏi thường gặp](./faq)
