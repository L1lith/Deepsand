---
title: Pertanyaan yang sering diajukan
description: Jawaban singkat tentang proyek, izin, data, dan pembaruan.
outline: false
aside: false
---

# Pertanyaan yang sering diajukan

Pilih kategori untuk membukanya. Setiap bagian dapat ditutup kembali.

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">Privasi, file, dan data</span>
<span class="faq-topic-copy">Apa yang dapat dilihat oleh kotak pasir, tempat percakapan Anda berlangsung, dan perubahan apa yang diberikan hibah.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Model, kunci, dan rahasia</span>
<span class="faq-topic-copy">Memilih model, membayar lebih sedikit, usaha berpikir, dan menjaga kredensial dari permintaan model.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Menjalankan proyek dan Docker</span>
<span class="faq-topic-copy">Docker pemulihan, penggunaan offline, dan mengapa kotak pasir atau Docker Desktop tertidur.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">Pratinjau dan izin</span>
<span class="faq-topic-copy">Pratinjau asisten, bentuk pertanyaan, dan permintaan yang menahan kotak pasir.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal dan berhenti</span>
<span class="faq-topic-copy">Baris baru, menyalin dan menyela, lampiran, dan pergi tanpa proses tersembunyi.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">Pembaruan, peralatan, dan keamanan</span>
<span class="faq-topic-copy">Memperbarui aplikasi, menggunakan baris perintah, dan melaporkan masalah keamanan secara bertanggung jawab.</span>
</a>
<a class="faq-topic" href="#tasks-agents-and-appearance">
<span class="faq-topic-number">07</span>
<span class="faq-topic-title">Tugas, agen, dan penampilan</span>
<span class="faq-topic-copy">Antrian tugas, tinjauan penyelesaian yang dikendalikan oleh host, subagen, tema dan efek suara.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">Privasi, file, dan data</h2></summary>
<div class="faq-category-body">

### Apakah DeepCode melihat direktori home saya?

Tidak. Sandbox melihat direktori proyek di `/workspace` dan direktori yang Anda berikan secara eksplisit. Sistem file host lainnya tidak dipasang.

### Apa yang terjadi jika saya menyetujui permintaan direktori?

Deepsand menambahkan direktori sebagai hibah, membuat ulang wadah dengan dudukan baru terpasang, dan melanjutkan sesi DeepCode. Sandbox yang sedang berjalan tidak dapat memperoleh pengikatan tanpa dibuat ulang.

### Di mana percakapan saya disimpan?

Riwayat percakapan, sesi, lampiran, dan keterampilan yang dihasilkan ada dalam volume Docker per proyek. Folder proyek pada disk hanya berisi kode dan file Anda.

Menghapus proyek dari Deepsand tidak menghapus volume tersebut. Menghapus data DeepCode proyek akan menghilangkan volume namun membiarkan folder proyek tidak tersentuh.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Model, kunci, dan rahasia</h2></summary>
<div class="faq-category-body">

### Di mana kunci dan rahasia API disimpan?

Rahasia dienkripsi saat disimpan dengan kunci yang dipegang oleh keystore sistem operasi, dan dimasukkan ke dalam kotak pasir sebagai variabel lingkungan hanya saat dimulai. Antarmuka menunjukkan nama dan panjangnya, bukan nilai yang disimpan.

Kredensial juga dapat diwarisi dari konfigurasi host DeepCode Anda. Mereka tidak disalin ke folder proyek.

### Apakah rahasia dikirimkan ke model?

Rahasia proyek yang diketahui dan kunci model API diganti dengan `[SECRET REDACTED]` di badan permintaan model sebelum meninggalkan kotak pasir. File teks yang disalin Deepsand disunting dengan cara yang sama. Ini menangkap kecelakaan umum ketika agen menggemakan token atau melampirkan file `.env`, tapi itu bukan jaminan: nilai yang diubah atau sangat pendek, file biner atau terkompresi, dan permintaan yang tidak melewati klien model masih dapat melewatinya. Konten file ruang kerja disunting saat memasukkan permintaan model; file pada disk tidak diubah, sehingga alat lokal masih dapat menggunakannya.

### Bisakah setiap proyek menggunakan model yang berbeda?

Ya. Sebuah proyek dapat mewarisi konfigurasi host atau mengganti model, URL dasar, dan kredensial dalam pengaturannya sendiri. Pemilih header juga dapat memilih model untuk proyek tersebut; **Tunda Konfigurasi** berarti proyek tidak menyematkannya.

### Model mana yang harus saya gunakan untuk menekan biaya?

Gunakan model flash untuk sebagian besar tugas. Deepsand defaultnya adalah `deepseek-v4-flash`, yang merupakan pilihan lebih murah untuk pengkodean sehari-hari, penjelasan dan edit. Cadangan `deepseek-v4-pro` untuk pekerjaan di mana flash jelas bermasalah atau Anda memerlukan kemampuan ekstra, karena model pro lebih mahal untuk dijalankan.

Ganti model dari header proyek atau dengan `/model` di terminal DeepCode. Jika Anda mencoba Deepsand untuk pertama kalinya, mulailah dengan flash dan hanya beralih ke pro ketika Anda memiliki tugas yang memerlukannya.

### Apa yang dimaksud dengan lencana harga puncak di header?

Ketika sebuah proyek menggunakan titik akhir API milik DeepSeek (`api.deepseek.com`), header menunjukkan **Harga lonjakan DeepSeek** selama jendela puncak DeepSeek dan **DeepSeek di luar jam sibuk** sebaliknya. Periode puncak adalah pukul 01:00–04:00 UTC dan 06:00–10:00 UTC pada hari kerja; akhir pekan dan hari libur nasional Tiongkok berada di luar jam sibuk, meskipun kalender hari libur Tiongkok tidak dilacak. Proyek yang menggunakan URL dasar penyedia lain tidak menampilkan lencana.

Arahkan kursor ke lencana untuk melihat grafik jam harian di zona waktu lokal Anda, atau klik untuk memasang pin pada lencana tersebut. Waktu menggunakan formulir AM/PM 12 jam, menit hanya ditampilkan jika bukan nol, dan penanda terang pada baris hari ini menunjukkan waktu saat ini. Lihat [Fitur desktop](./desktop#deepseek-pricing-indicator).

### Apa yang dilakukan penggeser berpikir?

Penggeser berpikir berada di sebelah pemilih model di header proyek. Ini mengontrol seberapa banyak alasan yang dilakukan model sebelum memberikan jawaban.

| Hentikan | Artinya |
| --- | --- |
| **Mati** | Jangan berpikir sebelum menjawab. Tercepat, tapi paling tidak hati-hati. |
| **Cepat** | Sedikit berpikir, untuk pengeditan kecil yang ditentukan dengan baik. |
| **Seimbang** | Pemikiran moderat. Perhentian tengah dan standar yang masuk akal untuk pekerjaan nyata. |
| **Dalam** | Berpikirlah sekeras yang bisa dilakukan model. Paling lambat dan paling mahal. |
| **Bawaan** | Tunduk pada tuan rumah `settings.json`; jika tidak tertulis apa-apa, DeepCode kembali ke Seimbang. |

Pertahankan penggeser pada **Seimbang** untuk sebagian besar tugas. Ini adalah pengaturan tengah, dan memberikan hasil yang baik tanpa membayar alasan paling lambat dan paling mahal pada setiap permintaan. Pindah ke **Dalam** hanya untuk masalah yang benar-benar sulit, dan gunakan **Mati** atau **Cepat** untuk yang kecil, pengeditan yang dapat diprediksi.

### Apakah Deepsand hanya berfungsi dengan DeepSeek?

TIDAK. DeepSeek adalah default karena merupakan model dan titik akhir Deepsand yang disertakan, tetapi Deepsand mengkonfigurasi DeepCode CLI dengan nama model, URL dasar dan kunci API. Anda dapat mengarahkannya ke penyedia lain yang memperlihatkan API yang dapat dihubungi oleh CLI, biasanya merupakan titik akhir yang kompatibel dengan OpenAI.

Tetapkan URL dan model dasar penyedia di **Pengaturan → Kredensial**, atau dalam kredensial proyek itu sendiri, dan simpan kunci API penyedia tersebut di tempat yang sama. Kebijakan jaringan sandbox juga harus mengizinkan titik akhir penyedia.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Menjalankan proyek dan Docker</h2></summary>
<div class="faq-category-body">

### Bagaimana jika Docker Desktop tidak berjalan atau berhenti merespons?

Deepsand tidak dapat memulai sandbox tanpa mesin Docker. Jika Docker Desktop dihentikan, menekan **Berlari** akan memulainya dan menunggu mesin; strip status mengatakan itu sedang dimulai daripada meminta Anda untuk memulai daemon sendiri. Deepsand memeriksa ulang kapan jendela kembali fokus.

Terkadang Docker Desktop masih berjalan tetapi mesinnya berhenti merespons. Memulai ulang Deepsand tidak memperbaikinya; Docker Desktop sendiri perlu di-restart.

Docker juga dapat menjawab bidang kendalinya (`version`, `ps`, `create`) sementara lapisan berbagi filenya berhenti melayani panggilan `docker cp` di belakang probe pemasangan Deepsand. Penyelidikan menunggu 15 detik dan kemudian melaporkan runtime kontainer sebagai tidak menjawab daripada menyalahkan direktori. Deepsand membuat pembersihan kontainer tidak berjalan saat permulaan sedang berlangsung, sehingga menghapus kontainer yang sudah usang tidak dapat mempercepat probe dan mengganjal lapisan yang sama.

- **Gunakan kontrol dalam aplikasi saat muncul.** Jika Deepsand mendeteksi Docker Desktop, itu menunjukkan **Mulai ulang Docker Desktop…** di strip status atau peringatan terminal. Kontrol itu menghidupkan ulang mesin Docker, termasuk proses WSL yang digunakan pada Windows, dan menunggu hingga container dapat dijalankan kembali.
- **Windows:** klik kanan ikon Docker di area notifikasi dan pilih **Mulai ulang**. Jika opsi itu tidak ada, buka Docker Desktop, pilih **Memecahkan masalah**, lalu **Mulai ulang Docker Desktop**.
- **macOS:** klik paus Docker di bilah menu dan pilih **Mulai ulang**.
- **Linux:** buka menu Docker Desktop, pilih **Memecahkan masalah**, lalu **Mulai ulang Docker Desktop**. Jika Anda menggunakan Docker Engine dan bukan Docker Desktop, mulai ulang layanannya, misalnya `sudo systemctl restart docker`.

Memulai ulang Docker Desktop mengakhiri setiap container di mesin, termasuk kontainer yang tidak terkait dengan Deepsand. Deepsand menawarkan restart tetapi tidak melakukannya secara otomatis. Lihat [Docker dokumentasi pemecahan masalah](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) untuk menu khusus platform.

Pada Windows, Docker Desktop memerlukan Windows 10 22H2 (build 19044) atau lebih baru. Jika Deepsand memperingatkan bahwa build ini tidak didukung atau host memiliki riwayat penghentian yang tidak terduga, itu adalah masalah tuan rumah dan bukan kegagalan proyek; `deepsandctl doctor` mencetak build Windows, catatan penutupan tak terduga baru-baru ini dan pemeriksaan bug terakhir. Peringatan tidak pernah menghalangi permulaan dan dapat dimatikan di **Pengaturan → Umum → Perilaku**.

### Bagaimana cara membuat proyek muncul kembali ketika Deepsand dibuka?

Dua sakelar di **Pengaturan → Umum → Perilaku** mengontrol permulaan:

- **Lanjutkan proyek saat diluncurkan** (dinonaktifkan secara default) memulai proyek yang berjalan saat Deepsand terakhir kali ditutup. Peralihan **Saat diluncurkan** per proyek di **Izin** hanya memulai proyek itu.
- **Lanjutkan secara otomatis saat mulai** (diaktifkan secara default) mengirim `/continue` ketika permulaan melanjutkan percakapan sebelumnya dengan `--last`, jadi pekerjaan yang belum selesai dapat diselesaikan tanpa diminta.

Sebelum mengirim `/continue`, Deepsand membaca status sesi DeepCode dari volume proyek. Ini hanya melanjutkan putaran yang belum selesai (`processing`, `pending` atau `failed`). Tugas `completed` dibiarkan saja, `interrupted` merekam penghentian yang disengaja, dan sesi menunggu jawaban Anda (`waiting_for_user`, `ask_permission`, `permission_denied`) tidak diberi giliran sintetis. Itu juga dilewati ketika tidak ada percakapan sebelumnya, ketika Anda menghentikan lari terakhir Anda sendiri (`Ctrl+T`, `Esc`, **Berhenti**, atau **Hentikan proses agen**), ketika jawaban popup yang dipulihkan sudah dimasukkan dalam antrean, ketika sesi sedang berlangsung pada prompt GUI yang dipulihkan, atau ketika popup izin atau pratinjau menunggu jawaban Anda. Deepsand menunggu hingga CLI yang dilanjutkan memuat masukan cepatnya sebelum mengirimkan `/continue` atau jawaban antri, dan menahan masukan yang diketik hingga pengiriman selesai. Setiap proyek dapat mengganti pengaturan lanjutkan otomatis global di **Izin → Saat diluncurkan** (**Gunakan pengaturan global**, **Selalu lanjutkan** atau **Jangan pernah melanjutkan secara otomatis**). Lanjutan otomatis memulai kotak pasir dan mungkin menggunakan token model, sehingga pengaturan global dapat dinonaktifkan.

### Bisakah saya menggunakan Deepsand tanpa akses internet?

Model ini membutuhkan titik akhirnya. Dengan mode jaringan `none`, hanya titik akhir tersebut yang dapat dijangkau melalui proksi Deepsand. Penginstalan paket dan akses jaringan lainnya akan gagal kecuali Anda mengizinkan host yang mereka perlukan.

### Mengapa sandbox dijeda atau Docker Desktop tertidur?

Setelah lima menit tenang Deepsand menjeda sandbox untuk menghemat CPU. Setelah tiga puluh menit tenang, ketika setiap sandbox sudah dijeda, sandbox berhenti Docker Desktop untuk mengosongkan memori VM. Berinteraksi dengan popup dihitung sebagai aktivitas, jadi membaca atau mengisi popup tidak memicu timer idle. Daftar proyek menunjukkan **menganggur** atau **dipegang**, dan status Docker menunjukkan **Docker tertidur** dengan tombol Start; Run berikutnya akan membangunkannya secara otomatis.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">Pratinjau dan izin</h2></summary>
<div class="faq-category-body">

### Apa itu pratinjau HTML dan tampilan gambar?

Mereka membiarkan asisten menampilkan sesuatu di jendela Deepsand alih-alih mendeskripsikannya hanya di terminal: mockup halaman statis, tangkapan layar, sebuah bagan, atau carousel gambar. Tampilan gambar diaktifkan secara default; Pratinjau HTML dinonaktifkan secara default. Masing-masing memiliki tiga jawaban di **Alat → Antarmuka agen**: **Bawaan**, **Diaktifkan** dan **Dengan disabilitas**. **Bawaan** mengikuti default global khusus Anda di **Pengaturan → Agen → Default proyek baru**, lalu default bawaan Deepsand, dan pilihan proyek **Diaktifkan** atau **Dengan disabilitas** menang.

Pratinjau HTML dibersihkan di host, tidak menjalankan JavaScript, dan tidak dapat memuat halaman atau file jarak jauh dari komputer Anda. Pratinjau gambar menerima PNG, JPEG, GIF dan WebP dari proyek atau folder bersama. Korsel dapat menampung hingga 12 gambar, dapat dijelajahi dengan panah, titik, atau tombol panah.

Untuk kontrol pratinjau biasa, asisten dapat menambahkan tombol, bidang teks, bidang gambar dan bidang file, dan pratinjau apa pun dapat memuat bentuk pertanyaan singkat: satu komentar opsional atau serangkaian pertanyaan yang diajukan bersama. Itu opsional, dan labelnya merupakan kata-kata asisten sendiri. Pengecualian adalah tinjauan tugas gambar: Deepsand merender tombol **Tandai tugas selesai** dan **Tandai tugas belum selesai** tetapnya sendiri, dan asisten hanya memberikan id tugas. Bidang gambar dan file menerima pemilih asli atau drop; folder yang dijatuhkan dapat diberikan akses baca atau baca/tulis, atau disalin ke folder masuk sementara kotak pasir. Jawaban pratinjau bukanlah izin: jawaban pratinjau tidak pernah memberikan folder, tujuan jaringan, atau rahasia. Gunakan menu **…** untuk menghentikan proses agen saat ini atau memblokir kemampuan tampilan untuk proyek; pemblokiran bersifat final hingga Anda mengaktifkannya kembali di Alat. Lihat [Fitur desktop](./desktop) untuk alur selengkapnya.

### Mengapa tombol di dalam pratinjau HTML tidak melakukan apa pun?

Mereka adalah bagian dari halaman statis, bukan kontrol langsung. JavaScript sengaja dinonaktifkan, sehingga agen tidak dapat menjalankan kode di jendela istimewa Deepsand. Jika asisten menginginkan pilihan, itu harus menambahkan tombol yang dirender oleh host, bidang teks atau formulir pertanyaan di bawah pratinjau; itulah kontrol yang mengirimkan jawaban.

### Apa yang terjadi pada pratinjau terbuka atau permintaan izin ketika Deepsand ditutup?

Deepsand menyimpannya dalam cache. Pada Jalankan berikutnya, percakapan terakhir akan dilanjutkan dan membuka kembali popup dengan catatan **Dipulihkan dari sesi sebelumnya**. Menjawabnya akan mengembalikan keputusan tersebut ke dalam percakapan yang dilanjutkan; panggilan alat dalam wadah yang lama tidak pernah dijalankan kembali, jadi popupnya tidak terbuka kembali setelah anda menjawabnya. Deepsand menunggu hingga CLI yang dilanjutkan melaporkan bahwa input cepatnya sudah siap, lalu kirimkan jawaban yang antri dan coba lagi jika pengiriman pertama digabungkan, sehingga pekerjaan tidak hilang dengan terhentinya proses. Input yang diketik pada saat penyerahan ditahan dan dikirimkan sesudahnya. Jawaban popup yang dipulihkan tidak diikuti dengan `/continue` otomatis; jawabannya sudah lanjutannya.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Terminal dan berhenti</h2></summary>
<div class="faq-category-body">

### Bagaimana cara menambahkan baris baru ke prompt?

Tekan `Shift+Enter` atau `Ctrl+J` di tempat yang Anda inginkan jeda. `Enter` sendiri yang mengirimkan prompt. Teks multi-baris yang ditempelkan disisipkan dengan jeda baris utuh, bukan dikirim satu baris dalam satu waktu.

### Apa yang dilakukan Ctrl+C sekarang?

Ini menyalin pilihan terminal. Tanpa adanya pilihan, ia tidak melakukan apa pun, dan tidak pernah menyela. Gunakan `Ctrl+T` untuk menghentikan giliran atau perintah yang sedang berjalan; `Esc` juga mengganggu pergantian model saat ini. `Ctrl+Shift+C` adalah pintasan penyalinan lainnya.

Mengganggu giliran juga membatalkan permintaan izin atau pratinjau apa pun yang menunggu giliran, sehingga popup tidak bertahan lebih lama dari percakapan yang memintanya.

### Bagaimana cara mencari di terminal?

Tekan `Ctrl+F`. Bilah pencarian terbuka di terminal dan mengambil fokus keyboard; mengetik menyorot setiap kecocokan di scrollback dan menunjukkan posisi saat ini dan total. `Enter` pindah ke pertandingan berikutnya, `Shift+Enter` ke yang sebelumnya, dan `Esc` menutup bilah dan mengembalikan fokus ke posisi sebelumnya. Membuka atau menutup bilah tidak mengubah ukuran terminal.

`Ctrl+Delete` dan `Ctrl+Backspace` menghapus kata berikutnya atau sebelumnya dalam prompt dan jawaban pertanyaan teks bebas. Jika Anda menekan `Up` untuk menelusuri riwayat prompt dan kemudian `Down` kembali melewati entri terbaru, draf apa pun yang belum terkirim yang Anda ketikkan akan dipulihkan.

### Bisakah saya menggunakan cangkang biasa?

Ya. Di atas terminal, beralih dari **Agen** ke **Kerang**. Mode shell terbuka `bash -l` sebagai pengguna sandbox di container berjalan yang sama, dengan proyek di `/workspace` dan hibah yang sama. Berguna untuk memeriksa file atau menjalankan perintah tanpa menanyakan modelnya. Agen mempertahankan proses dan percakapannya sendiri, dan beralih kembali akan mengecat ulang terminal alih-alih membiarkannya kosong. Shell masih berada di dalam batas root dan izin read-only, sehingga tidak dapat menginstal paket atau menjangkau apa pun yang belum dimiliki oleh container.

### Bagaimana cara melampirkan tangkapan layar atau file?

Seret satu atau lebih file atau folder ke terminal, atau tempel tangkapan layar atau file dengan `Ctrl+V`. Deepsand menyisipkan jalur kotak pasir ke dalam prompt sebagai teks; tinjau dan tekan `Enter` untuk mengirim. File di dalam proyek atau folder tertentu direferensikan di tempat yang sudah dilihat oleh kotak pasir. File kecil dari mana pun disalin ke folder masuk sementara setelah Anda mengonfirmasi, dan pilihan **Jangan peringatkan aku lagi** ada di **Pengaturan → Umum → Perilaku**. Folder yang dijatuhkan membuka pilihan antara izin baca, izin baca/tulis, menyalinnya, atau membatalkan; membatalkan akan membiarkan teks perintah tetap di tempatnya.

File yang lebih besar dari 64 MiB masuk ke folder lampiran yang didukung disk sandbox dalam volume status persistennya, bukan `/tmp` yang didukung RAM. File berukuran 128 MiB atau lebih besar menunjukkan ukurannya dan meminta konfirmasi sebelum disalin; dialog yang sama menangani pertanyaan proyek luar ketika keduanya berlaku. File yang ditempel atau diambil dibatasi hingga 25 MB. File berukuran sangat besar yang ditempatkan di folder proyek sudah terlihat di `/workspace` dan tidak memerlukan salinan sama sekali.

### Bagaimana cara saya keluar dari Deepsand sepenuhnya?

Gunakan tombol daya di bagian bawah sidebar kiri dan pilih **Keluar dari Desktop**. Ini menghilangkan ikon baki, menutup jendela dan menghentikan kotak pasir, bahkan ketika **dekat dengan nampan** diaktifkan. Menu yang sama memiliki **Minimalkan ke Baki** dan tindakan Docker yang memulai atau memulai ulang Docker Desktop. Keluar juga akan menghentikan Docker Desktop secara default, setelah kotak pasir dihentikan dan hanya ketika tidak ada penampung lain yang berjalan, jadi VM tidak tinggal di sana; **Pengaturan → Umum → Penutupan → Keluar dari Docker Desktop ketika Deepsand berhenti** mematikannya. **Keluar dan hentikan kotak pasir** baki mengikuti aturan yang sama. Tombol tutup normal mengikuti **Pengaturan → Umum → Penutupan** sebagai gantinya.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">Pembaruan, peralatan, dan keamanan</h2></summary>
<div class="faq-category-body">

### Bagaimana cara memperbarui Deepsand?

Buka **Pengaturan**, lalu **Pembaruan**, dan periksa versi yang lebih baru. Rilis build mengunduh pembaruan yang ditandatangani dan memulai ulang aplikasi setelah menginstalnya. Menginstal pembaruan akan menghentikan pengoperasian kotak pasir.

### Apakah ada antarmuka baris perintah?

Ya. `deepsandctl` menyediakan perintah tanpa kepala seperti `doctor`, `plan`, `run`, `watch`, `requests` dan `network`. Aplikasi desktop dan CLI berbagi kode kebijakan yang sama di `deepsand-core`.

### Bagaimana cara melaporkan masalah keamanan?

Jangan membuka isu publik untuk masalah keamanan. Hubungi pengelola secara pribadi melalui saluran pelaporan keamanan repositori dan sertakan detail yang cukup untuk mereproduksi masalah.

</div>
</details>

<details id="tasks-agents-and-appearance" class="faq-category">
<summary><h2 class="faq-category-title">Tugas, agen, dan penampilan</h2></summary>
<div class="faq-category-body">

### Bagaimana cara mengantri tugas untuk agen?

Buka tab **Tugas**, tulis tugas di komposer dan pilih **Kirim otomatis** jika agen harus memulainya segera setelah diminta. Anda dapat melampirkan file atau folder, mengedit atau menyusun ulang tugas, menjawab pertanyaan agen, dan menerima atau menolak tugas tindak lanjut yang disarankan. Antrian adalah data untuk agen, bukan izin: tidak ada tugas yang dapat memperluas jangkauan sandbox. Lihat [Persetujuan tugas dan penyelesaian](./desktop#tasks-and-completion-approval).

### Apa yang dimaksud dengan tombol tinjauan tugas dan persetujuan gambar?

Saat gambar menyelesaikan tugas aktif, Deepsand dapat menampilkan tombol tetap **Tandai tugas selesai** dan **Tandai tugas belum selesai** di bawah gambar. Label dan gaya hijau/merahnya dikontrol oleh Deepsand, bukan asisten, yang hanya menyediakan id tugas. Selesai menandai tugas selesai; tidak lengkap biarkan tetap terbuka dan memblokir alat `deepsand_task_complete` asisten untuk tugas tersebut hingga Anda menyetujui peninjauan selanjutnya.

Pilih **Pengaturan → Agen → Penyelesaian tugas** untuk menjadikan **Izinkan penyelesaian diam-diam** (default) atau **Memerlukan persetujuan gambar** sebagai default global. Setiap tugas dapat menimpanya dengan pemilih **Penyelesaian**-nya. Klik tinjauan tugas tidak pernah merupakan pemberian izin; itu hanya memperbarui daftar tugas.

### Apa itu tab Agen?

Ini menunjukkan agen utama DeepCode dan subagen yang dijalankannya dalam proses CLI yang sama. Pohon mencantumkan status dan penggunaan token, dan Anda dapat membuka transkrip hanya baca untuk beberapa agen. Memilih agen memfokuskan terminal bersama pada sesi itu; itu tidak memulai agen kedua. Subagen mewarisi sandbox dan izin proyek yang sama dan tidak dapat memberikan akses tambahan.

### Bagaimana cara mengubah tema atau mengaktifkan efek suara?

Buka **Pengaturan → Tema** untuk memilih Midnight, Candy Dusk, Daylight, Frutiger Aero, Sunset Ember, T-Rex Runner atau Vaporwave Sunset. Tema segera diterapkan, dan **Gerakan tema** atau **Kecepatan animasi** dapat mengurangi atau menghapus animasi dekoratif. Tema Vaporwave juga memiliki palet, kecepatan horizon (60–160 BPM) dan kontrol garis pindai CRT.

Buka **Pengaturan → Efek suara** untuk mengaktifkan suara peringatan (dinonaktifkan secara default), pilih suara dan volume per acara, unggah audio khusus hingga 8 MB per file, dan batasi pemutaran saat Anda jauh dari keyboard, ketika jendela tidak fokus, atau keduanya. Tema dan suara adalah preferensi lokal dan tidak pernah mengubah kotak pasir.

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
