---
title: Fitur desktop
description: >-
  Pratinjau agen dan tinjauan tugas, antrian tugas dan subagen, tema dan efek suara, mengakhiri
  lari, melanjutkan dan melanjutkan proyek secara otomatis, berhenti sepenuhnya, perilaku startup
  dan baki, pembaruan, Docker Desktop pemulihan dan berbagi, Windows kompatibilitas dan akses jarak
  jauh.
---

# Fitur desktop

Halaman ini mencakup fitur-fitur yang berguna setelah Deepsand diinstal. Jika Anda masih menyiapkan proyek pertama Anda, mulailah dengan [Memulai](./getting-started).

Pengaturan disusun dalam beberapa tab: **Umum**, **Tema**, **Agen**, **Bak pasir**, **Kredensial**, **Efek suara**, **Akses jarak jauh** dan **Pembaruan**. Bagian di bawah memberi nama tab tempat setiap kontrol berada.

## Pratinjau agen

Asisten dapat menampilkan halaman atau gambar di jendela Deepsand alih-alih menjelaskannya hanya di terminal. Konten dirender oleh host, bukan oleh sandbox.

**Tampilan gambar diaktifkan secara default** untuk proyek baru; **Pratinjau HTML disertakan**. Setiap kemampuan memiliki tiga jawaban di **Alat → Antarmuka agen**: **Bawaan**, **Diaktifkan** dan **Dengan disabilitas**:

- **Pratinjau HTML** — halaman statis untuk mockup, pilihan tata letak, atau perbandingan visual.
- **Tampilan gambar** — satu gambar atau carousel hingga 12 gambar dari proyek atau folder bersama.

**Bawaan** mengikuti default global khusus Anda di **Pengaturan → Agen → Default proyek baru**, lalu default bawaan Deepsand (gambar aktif, HTML tidak aktif). Pilihan proyek **Diaktifkan** atau **Dengan disabilitas** yang menang. Proyek yang ada sebelum pengaturan ini diperkenalkan akan mempertahankan jawaban yang sudah mereka miliki hingga Anda mengubahnya.

Alat katalog menggunakan jawaban tiga arah yang sama. **Alat → Konfigurasikan default global…** menetapkan Default khusus untuk setiap alat; proyek baru dimulai pada Default, dan pilihan Diaktifkan atau Dinonaktifkan milik proyek tetap menang.

### Apa yang dapat ditampilkan oleh pratinjau

Pratinjau HTML dibersihkan di host. JavaScript tidak pernah berjalan, dan pratinjau tidak dapat memuat halaman, formulir, atau file jarak jauh dari komputer Anda. Hal ini disengaja: agen harus dapat menunjukkan hasilnya kepada Anda tanpa menerima browser langsung di dalam jendela istimewa.

Pratinjau gambar menerima file PNG, JPEG, GIF dan WebP dari `/workspace` atau folder bersama. Host memvalidasi file dan mengirimkan data gambar jendela, bukan jalur host. Korsel dapat memuat beberapa gambar; gunakan panah, titik, atau tombol panah kiri dan kanan untuk menelusurinya.

### Tombol, bidang teks, bidang gambar, dan bidang file

Untuk pratinjau biasa, asisten dapat menambahkan tombol, kolom teks, kolom gambar, kolom file, atau formulir pertanyaan singkat di bawah pratinjau. Kontrol ini bersifat opsional, dan asisten memilih labelnya. Sebuah tombol mengirimkan id tindakannya; bidang teks mengirimkan apa yang Anda ketik. Jawaban carousel juga memberi tahu asisten gambar mana yang Anda lihat. Tombol peninjauan tugas yang dijelaskan di bawah ini adalah satu-satunya pengecualian: Deepsand memiliki kontrol tersebut.

**bidang gambar** membuka pemilih gambar asli atau menerima file PNG, JPEG, GIF, atau WebP. A **bidang berkas** menerima file apa pun. Keduanya juga dapat menerima folder yang dijatuhkan: Deepsand menanyakan apakah akan memberikan akses baca folder, berikan akses baca/tulis, atau salin ke folder masuk sementara kotak pasir. File atau folder di dalam `/workspace` atau hibah diberi nama sesuai dengan yang sudah dilihat oleh kotak pasir; apa pun dari tempat lain disalin ke `/tmp/deepsand-incoming` setelah Anda mengonfirmasi. File besar mengikuti aturan terminal: lebih dari 64 MiB mereka masuk ke folder lampiran yang didukung disk di volume status persisten kotak pasir alih-alih `/tmp` yang didukung RAM, file berukuran 128 MiB atau lebih besar minta konfirmasi ukuran terlebih dahulu, dan pertanyaan luar dan pertanyaan besar digabungkan menjadi satu dialog jika keduanya berlaku. Picker dan byte yang ditempel dibatasi hingga 25 MB. Hanya jalur sandbox yang dikembalikan ke model, bukan jalur host.

Pratinjau HTML dan gambar juga dapat berisi **bentuk pertanyaan**: satu komentar opsional, atau serangkaian pertanyaan singkat yang dikirimkan bersama. Setiap pertanyaan mendapat label asli dan bidang placeholder atau multibaris opsional di luar pratinjau. Jawabannya muncul bersama jawaban presentasi lainnya; ini masih berupa data untuk model, bukan keputusan izin.

### Tinjauan tugas yang dikendalikan host

Saat gambar menyelesaikan tugas aktif, asisten dapat meneruskan `task_review: { task_id }` ke `deepsand_show_image`. Deepsand menambahkan tombol tetap **Tandai tugas selesai** dan **Tandai tugas belum selesai** di bawah gambar, dengan label lokal dan gaya hijau/merah tetap. Asisten hanya memberikan id tugas: ia tidak dapat memilih labelnya, warna, bendera hasil atau persetujuan, dan tidak dapat menambahkan tindakan tombol di samping peninjauan tugas (masih dapat mengajukan pertanyaan masukan). Hal ini membuat kendali keputusan berada di tangan asisten.

Klik Anda memperbarui antrian tugas itu sendiri:

- **Tandai tugas selesai** menandai tugas selesai.
- **Tandai tugas belum selesai** membiarkan tugas tetap terbuka dan memblokir alat penyelesaian tugas itu sendiri milik asisten hingga Anda menyetujui peninjauan selanjutnya.

Suatu tugas dapat memerlukan persetujuan gambar per tugas, atau melalui default global di **Pengaturan → Agen → Penyelesaian tugas**. Lihat [Persetujuan tugas dan penyelesaian](#tasks-and-completion-approval). Jawaban tinjauan tugas masih berupa data untuk model dan tidak pernah memberikan akses, folder, tujuan jaringan, atau rahasia.

Tiga kemungkinan jawaban adalah:

- **Dikirim** — Anda memilih tombol atau mengirimkan kolom. Asisten menerima pilihan dan teks atau jalur lampiran apa pun. Dengan tinjauan tugas, jawabannya membawa keputusan tugas Anda dan tuan rumah telah memperbarui tugas tersebut.
- **Tertutup** — Anda menutup pratinjau tanpa memilih. Asisten diberitahu untuk tidak membuka kembali yang sama.
- **Diblokir** — Anda juga menonaktifkan kemampuan tampilan ini untuk proyek tersebut. Itu adalah final untuk proyek ini; aktifkan kembali di **Peralatan** jika Anda berubah pikiran.

Pratinjaunya adalah **bukan dialog izin**. Menjawabnya tidak akan pernah memberikan folder, tujuan jaringan, atau rahasia. Saat asisten memerlukan akses, itu masih menggunakan permintaan izin normal.

### Layar penuh, penghentian dan pemblokiran

Gunakan tombol empat sudut untuk memperluas pratinjau ke seluruh jendela, dan tombol merah **×** untuk menutupnya. Menu **…** berisi **Hentikan proses agen** dan **Blokir untuk proyek ini**.

**Menutup** menutup popup dan membiarkan model melanjutkan hasilnya. **Hentikan proses agen** malah menghentikan belokan saat ini: Deepsand menutup permintaan, mencairkan kotak pasir jika popup menahannya, dan mengirimkan interupsi Esc yang sama dengan terminal. Proyek dan containernya tetap berjalan. Pemblokiran akan menonaktifkan kemampuan tampilan untuk proyek, dan ini bersifat final hingga Anda mengaktifkannya kembali di **Peralatan**.

Deepsand mengingat layar penuh secara terpisah untuk pratinjau HTML dan gambar, sehingga pratinjau berikutnya yang sejenis akan terbuka seperti terakhir kali Anda meninggalkannya.

### Popup yang dipulihkan

Permintaan izin atau pratinjau yang belum terjawab tidak dibuang saat sesi berhenti, aplikasi ditutup, atau Docker Desktop masuk ke mode tidur. Tuan rumah menyimpan permintaan tersebut dalam cache; pada Jalankan berikutnya, ia melanjutkan percakapan terakhir dan membuka kembali popup dengan **"Dipulihkan dari sesi sebelumnya. Jawaban Anda akan melanjutkan percakapan."**

Menjawabnya akan mencatat keputusan normal dan memasukkan jawabannya kembali ke percakapan yang dilanjutkan. Panggilan alat dalam kontainer yang lama tidak pernah dijalankan kembali, jadi dialog yang sama tidak dapat dibuka kembali setelah Anda menjawabnya; keputusan dikirimkan ke model, bukannya hilang karena proses terhenti. Setelah CLI yang dilanjutkan melaporkan bahwa sesinya telah dimuat dan masukan cepatnya sudah siap, Deepsand mengirimkan pesan antrean itu sendiri dan mencoba lagi jika pengiriman pertama digabungkan. Masukan yang diketik menunggu hingga pengiriman selesai, bukannya bergabung. Jawaban popup yang dipulihkan tidak diikuti dengan `/continue` otomatis, karena jawabannya sudah merupakan lanjutan.

## Persetujuan tugas dan penyelesaian

Tab **Tugas** menyimpan antrian tugas untuk proyek tersebut. Tulis tugas di komposer, lampirkan file atau folder secara opsional, dan pilih apakah **Kirim otomatis** harus mengirimkannya segera setelah agen diminta. Lampiran disalin atau diselesaikan ke dalam kotak pasir ketika tugas dikirim, dan agen menerima jalur kotak pasir, bukan jalur host. Antrian yang sama diekspos ke agen melalui alat tugasnya (`deepsand_tasks_list`, `deepsand_task_claim`, dan alat terkait).

Sebuah tugas dapat berupa **Tertunda**, **Terkirim**, **Menunggu jawaban**, atau **Selesai**, dan dapat ditandai **Dilewati**. Anda dapat mengedit, menyusun ulang, menandai selesai, membuka kembali, atau menghapus tugas dari barisnya. Ketika agen mengajukan pertanyaan tentang suatu tugas, tugas tersebut diparkir sebagai **Menunggu jawaban** sehingga agen dapat melanjutkan tugas lainnya; jawablah di tab Tugas dan tugas tersebut menjadi tertunda lagi. Agen juga dapat mengusulkan tugas tindak lanjut dalam kartu saran non-pemblokiran; entri yang diterima ditambahkan sebagai tugas yang tertunda dengan pengiriman otomatis. Antrean adalah data untuk agen, bukan izin: tidak ada apa pun di dalamnya yang memperluas jangkauan kotak pasir.

### Persetujuan penyelesaian

Setiap tugas memiliki aturan penyelesaian:

- **Pengaturan → Agen → Penyelesaian tugas** menyetel default seluruh aplikasi: **Izinkan penyelesaian diam-diam** (default) memungkinkan agen menyelesaikan dengan `deepsand_task_complete`; **Memerlukan persetujuan gambar** menolak alat itu.
- Setiap tugas dapat mengambil alih tugas default dari pemilih **Penyelesaian** di barisnya atau di pembuat tugas baru: **Gunakan default global**, **Izinkan penyelesaian diam-diam**, atau **Memerlukan persetujuan gambar**. Pengaturan per tugas lebih unggul daripada default global.

Saat tugas memerlukan persetujuan gambar, agen harus menyelesaikannya dengan tinjauan tugas gambar (`deepsand_show_image` dengan `task_review: { task_id }`), yang memerlukan tampilan gambar diaktifkan, atau Anda dapat menandai sendiri tugas yang telah selesai di tab Tugas. `deepsand_task_complete` ditolak oleh tuan rumah untuk tugas tersebut. Setelah Anda memilih **Tandai tugas belum selesai** dalam ulasan, tuan rumah menolak alat penyelesaian agen untuk tugas tersebut hingga Anda menyetujui ulasan selanjutnya. Menandai tugas selesai dan tombol tinjauan tugas adalah tindakan operator; mereka bukan pemberi izin dan tidak pernah memperluas kotak pasir.

## Agen dan subagen

Tab **Agen** memperlihatkan pohon agen dan panel transkrip hanya baca untuk proyek aktif. DeepCode dapat menjalankan subagen di dalam proses CLI yang sama, memberikan konteksnya sendiri kepada setiap anak sambil menjaga kotak pasir dan izin tetap dibagikan. Pohon tersebut mencantumkan agen utama dan subagennya dengan status dan jumlah token; **Buka agen aktif** memungkinkan Anda menonton beberapa transkrip secara berdampingan.

Memilih agen memfokuskan terminal bersama pada sesi itu, dan terminal dock di tab Agen menggunakan terminal yang sama dengan tab **Terminal**: agen peralihan mengubah tampilan, bukan proses agen yang mendasarinya. Subagen berguna untuk tugas independen dalam antrian; mereka mewarisi kotak pasir proyek yang sama dan tidak dapat memberikannya sendiri, atau agen induk, akses tambahan apa pun.

## Tema dan efek suara

**Pengaturan → Tema** mengubah tampilan jendela dan terminal. Tema segera diterapkan dan disimpan dengan pengaturan Anda:

- **Tengah malam** — tema gelap asli dan default.
- **Permen Senja** — tema ungu tua dengan aksen merah muda.
- **Siang hari** — tema terang dan bersih.
- **Buah Aero** — gradien biru dan hijau mengkilap dengan animasi gelembung opsional.
- **Ember Matahari Terbenam** — gradien kuning tua dan mawar yang hangat.
- **Pelari T-Rex** — tema kertas hangat dengan pixel runner yang dapat diputar sendiri di belakang panel. Tekan `W`, `↑` atau `Space` untuk mengambil alih dan melompat; autopilot dilanjutkan setelah beberapa detik. Matikan gerakan untuk menghilangkan pelari seluruhnya.
- **Gelombang Uap Matahari Terbenam** — pemandangan matahari terbenam neon prosedural dengan tiga palet (**Matahari Terbenam Magenta**, **Miami Aqua** dan **Chrome Tengah Malam**), penggeser **Kecepatan cakrawala** dari 60 hingga 160 BPM (default 112) dan opsional **garis pindaian CRT**.

**Gerakan tema** dapat dimatikan secara global untuk menghilangkan lapisan dekoratif seperti gelembung Frutiger Aero, pelari T-Rex, dan adegan Vaporwave. **Kecepatan animasi** menskalakan gerakan tema yang dipilih; 100% adalah hal biasa. Pengaturan tema dan animasi adalah preferensi jendela lokal dan tidak mengubah kotak pasir, izin, atau kebijakan jaringan.

**Pengaturan → Efek suara** memutar suara pendek ketika Deepsand membutuhkan perhatian Anda. Efek suara tidak aktif secara default. Saat diaktifkan, Anda dapat memilih suara dan volume untuk setiap acara — agen meminta izin atau memerlukan jawaban, agen menunjukkan presentasi, pembuatan gambar runtime selesai, atau kotak pasir berhenti tiba-tiba atau gagal dimulai. Acara apa pun dapat menggunakan preset bawaan atau file audio khusus yang Anda unggah (MP3, WAV, OGG, M4A, AAC, FLAC atau WebM, masing-masing hingga 8 MB). Volume adalah persentase volume normal dan dapat ditingkatkan hingga 1000%. Dua kondisi opsional membatasi kapan suara diputar: hanya ketika Anda sudah jauh dari keyboard selama waktu yang dipilih (30 detik hingga 15 menit), dan/atau hanya ketika jendela Deepsand tidak fokus. Jika keduanya aktif, keduanya pasti benar. **Putar suara tes** memutar suara meskipun efek suara mati. Suara adalah fitur UI lokal; mereka tidak memengaruhi perilaku agen atau kotak pasir.

## Waktu dan status menganggur

Deepsand menjeda sandbox setelah lima menit tenang. Membaca atau mengisi popup dihitung sebagai aktivitas; popup yang tidak terjawab dianggap menganggur setelah dibuka pada periode yang sama, dan permintaannya di-cache untuk Proses berikutnya.

Setelah tiga puluh menit tenang, ketika setiap kotak pasir sudah menganggur, Deepsand berhenti Docker Desktop untuk mengosongkan memorinya. Sebuah container yang tidak dapat diperhitungkan — aplikasi lain, instance Deepsand lain, atau yang tidak ada lagi — membuat VM tetap berjalan.

Jendela menunjukkan negara bagian di tiga tempat:

- **Daftar proyek:** **meminta** untuk permintaan yang tertunda, **dipegang** ketika keputusan masih terbuka, dan **menganggur** ketika kotak pasir dijeda karena tidak ada aktivitas.
- **Bilah terminal:** “dijeda saat menganggur — ketik untuk melanjutkan”, “dijeda sambil menunggu jawaban Anda”, atau “melanjutkan…” saat penekanan tombol pertama.
- **Docker status:** **Docker tertidur** setelah tahap kedua, dengan tombol **Mulai Docker Desktop**. Tindakan Docker menu daya berubah antara **Awal** dan **Mulai ulang** dengan cara yang sama.

## Keluar ke Desktop dan baki

Tombol daya di bagian bawah sidebar kiri membuka menu kecil dengan **Minimalkan ke Baki**, tindakan Docker yang menampilkan **Mulai Docker Desktop** saat sedang tidur dan **Mulai ulang Docker Desktop** saat sedang berjalan, dan **Keluar dari Desktop**. Keluar adalah jalan keluar yang sebenarnya: ia menghapus ikon baki, menutup jendela, dan menghentikan kotak pasir. Itu tidak membiarkan proses tersembunyi di taskbar.

Keluar juga akan menghentikan Docker Desktop secara default, setelah kotak pasir dihentikan, jadi VM Docker tidak tetap ada. Docker Desktop hanya dihentikan jika tidak ada container lain yang menggunakannya, karena menghentikannya akan mengakhiri setiap container di mesin. **Pengaturan → Umum → Penutupan → Keluar dari Docker Desktop ketika Deepsand berhenti** mematikannya; **Keluar dan hentikan kotak pasir** baki mengikuti aturan yang sama.

Tombol tutup normal mengikuti **Pengaturan → Umum → Penutupan**:

- Dengan **dekat dengan nampan** nonaktif, menutup jendela menghentikan kotak pasir dan berhenti, dan pengaturan Docker Desktop berlaku seperti halnya pada menu daya.
- Jika diaktifkan, jendela akan tersembunyi dan ikon baki akan kembali; Docker Desktop ditinggal sendirian.

**Pengaturan → Umum → Memulai** mengontrol apakah Deepsand dimulai, dengan jendela, atau di latar belakang tanpanya. Awal di latar belakang membuat ikon baki tetap tersedia sehingga jendela dapat dibuka.

## Melanjutkan proyek dan melanjutkan percakapan

Dua pengaturan terpisah di **Pengaturan → Umum → Perilaku** mengontrol apa yang terjadi saat proyek dimulai:

- **Lanjutkan proyek saat diluncurkan** (dinonaktifkan secara default) memulai setiap proyek yang berjalan saat Deepsand terakhir kali ditutup. Peralihan **Saat diluncurkan** per proyek di **Izin** tetap tersedia untuk memulai proyek itu saja.
- **Lanjutkan secara otomatis saat mulai** (diaktifkan secara default) mengirim `/continue` ketika permulaan melanjutkan percakapan sebelumnya dengan `--last`, apakah Anda menekan **Berlari** atau proyek dilanjutkan saat peluncuran.

Sebelum mengirim `/continue`, Deepsand membaca indeks sesi DeepCode sendiri dari volume status proyek dan memeriksa status percakapan `--last` akan terbuka. Hanya belokan yang belum selesai — `processing`, `pending` atau `failed` — dilanjutkan. Sesi `completed` dibiarkan saja karena tugas sudah selesai, `interrupted` merekam penghentian yang disengaja, dan menyatakan milik jawaban operator (`waiting_for_user`, `ask_permission`, `permission_denied`) tidak diberi giliran sintetis. Status yang tidak dapat dibaca melewatkan lanjutkan otomatis daripada menebak-nebak.

Sesi baru tidak pernah menerima `/continue`. Itu juga dilewati ketika jawaban popup yang dipulihkan sudah dimasukkan ke dalam antrian, ketika sesi sedang berlangsung pada prompt GUI yang dipulihkan (menjawab prompt itu adalah kelanjutannya), atau ketika popup izin atau pratinjau muncul pertama kali, atau saat Anda menghentikan proses sebelumnya dengan `Ctrl+T`, `Esc`, **Berhenti**, atau **Hentikan proses agen**. Deepsand menunggu CLI yang dilanjutkan untuk melaporkan bahwa input cepatnya sudah siap sebelum mengirimkan `/continue` atau jawaban yang antri, mencoba kembali kiriman yang digabungkan dengan perintah, dan menahan masukan yang diketik hingga pengiriman selesai alih-alih membiarkannya bergabung dengan pesan. Otomatis melanjutkan pembelanjaan token model tanpa perintah baru, sehingga dapat dimatikan secara global atau diganti per proyek di **Izin → Saat diluncurkan** (**Gunakan pengaturan global**, **Selalu lanjutkan**, atau **Jangan pernah melanjutkan secara otomatis**).

## Indikator harga DeepSeek

Ketika model penyelesaian proyek yang dipilih API adalah titik akhir DeepSeek (`api.deepseek.com`, termasuk jalur berversinya), header menunjukkan lencana **Harga lonjakan DeepSeek** atau **DeepSeek di luar jam sibuk**. Proyek yang diarahkan ke penyedia lain tidak mendapatkan lencana, meskipun mereka menamai model DeepSeek.

API resmi DeepSeek membebankan tarif puncak selama dua jendela hari kerja — **01:00–04:00 UTC** dan **06:00–10:00 UTC**, Senin sampai Jumat. Akhir pekan dan hari libur nasional Tiongkok berada di luar jam sibuk; indikatornya tidak melacak kalender hari libur Tiongkok, dan grafiknya menyatakan demikian.

- **Arahkan kursor** di atas lencana untuk menampilkan grafik mingguan sementara penunjuk tetap berada di lencana atau grafik.
- **Klik** untuk menyematkan bagan hingga terbuka hingga Anda mengeklik lagi lencananya, klik di tempat lain, atau tekan Escape.
- Grafik disusun berdasarkan hari di zona waktu lokal Anda, dengan rentang puncak dalam bentuk 12 jam AM/PM. Menit hanya ditampilkan bila bukan nol, jadi `11PM` yang ditampilkan, bukan `11:00PM`, sementara zona setengah jam menunjukkan `6:30AM`.
- Penanda vertikal terang pada baris hari ini menunjukkan waktu setempat saat ini dan bergerak mengikuti jam, termasuk ke baris hari berikutnya setelah tengah malam.

## Pembaruan dan alat yang di-cache

**Pengaturan → Pembaruan** menampilkan versi saat ini, memeriksa rilis yang lebih baru, dan menginstal pembaruan yang ditandatangani. Menginstal pembaruan akan memulai ulang Deepsand dan menghentikan pengoperasian kotak pasir.

Deepsand menyimpan alat yang dibuatnya dalam cache sehingga pembuatan gambar berikutnya dapat menyalinnya alih-alih mengkompilasi atau mengunduhnya lagi. Cache aman untuk dibiarkan saja:

- Entri dibuat ulang setelah dua minggu.
- Aplikasi menanyakan npm dan crates.io apa yang mereka tawarkan untuk versi cache segera setelah startup dan setiap enam jam. **Periksa sekarang** segera menjalankan pemeriksaan yang sama.
- Entri cache yang salah untuk build akan dibuang, tidak dipercaya. DeepCode CLI disematkan ke versi rilis yang diuji dan merupakan bagian dari revisi waktu proses, jadi mengubah pin akan membangun kembali lapisan tersebut pada Proses berikutnya.

## Docker Desktop berbagi

Docker Desktop mencatat setiap folder yang digunakan sebagai pengikatan pengikatan dan tidak menghapus entri ketika folder hilang. Daftar panjang entri basi dapat membuat lapisan berbagi file Windows lebih lambat dan lebih mungkin macet.

**Pengaturan → Kotak Pasir → Docker Desktop berbagi** menunjukkan berapa banyak share yang dikonfigurasi dan berapa banyak yang sudah tidak ada lagi. **Pangkas bagian yang sudah basi** berhenti Docker Desktop, mencadangkan file pengaturannya, hanya menghapus bagian yang jalurnya hilang, mulai Docker Desktop lagi dan memverifikasi bahwa mesin menjawab. Jalur yang ada tidak pernah dihapus.

Ini adalah tindakan pemeliharaan, bukan sesuatu yang dilakukan Deepsand selama penggunaan normal. Pemangkasan menghentikan setiap kontainer pada mesin saat Docker Desktop dimulai ulang.

## Ketika Docker Desktop berhenti menjawab

Sebelum sandbox dimulai, Deepsand menjalankan pemeriksaan baca terbatas pada setiap direktori host yang akan dipasang. Docker Desktop masih dapat menjawab bidang kendalinya (`version`, `ps`, `create`) sementara lapisan berbagi file berhenti melayani panggilan `docker cp` di belakang probe tersebut. Probe menunggu 15 detik, kemudian melaporkan runtime container sebagai tidak menjawab daripada menyalahkan direktori, dan strip status dan kotak kesalahan menawarkan **Mulai ulang Docker Desktop** dan coba lagi.

Deepsand tidak memulai ulang Docker Desktop secara otomatis, karena itu mengakhiri setiap kontainer di mesin. Itu juga membuat pembersihan kontainer tidak berjalan saat permulaan: sapuan yatim piatu startup dan lompatan sapuan berkala saat start sedang dalam penerbangan, dan pembersihan yang sedang berlangsung selesai sebelum pemeriksaan pemasangan dimulai, jadi menghapus kontainer yang sudah basi dan terpasang di pengikat tidak dapat mempercepat penyelidikan.

## Windows peringatan kompatibilitas

Docker Desktop memerlukan Windows 10 22H2 (build 19044) atau lebih baru. Pada build Windows yang lebih lama, atau ketika host memiliki riwayat penghentian atau pemeriksaan bug yang tidak terduga, Deepsand menampilkan peringatan setelah jendela terbuka. Itu tidak pernah menghalangi permulaan: **Lanjutkan saja** menolaknya untuk peluncuran itu, dan **Jangan tampilkan ini lagi** mematikannya di **Pengaturan → Umum → Perilaku → Peringatkan ketika build Windows ini tidak didukung oleh Docker Desktop**. Pembekuan host pada build yang tidak didukung adalah masalah host; `deepsandctl doctor` mencetak build Windows, catatan penutupan tak terduga baru-baru ini dan pemeriksaan bug terakhir sehingga dapat didiagnosis setelah reboot.

## Akses jarak jauh

**Pengaturan → Akses jarak jauh** dapat menyajikan jendela Deepsand ke perangkat lain melalui HTTP. Ini dinonaktifkan secara default.

Jika diaktifkan, setiap pendengar memiliki token pembawa, penguncian setelah upaya gagal berulang kali, dan masa pakai opsional saat dimulai ulang. Nonaktifkan masa pakai default kecuali Anda memerlukan sesi jarak jauh yang berjalan lama: jendela yang dibuka untuk suatu sore tidak akan tetap terbuka bulan depan.

Klien jarak jauh dapat menggunakan proyek dan permukaan terminal yang sama, namun mereka tidak dapat mengganti kredensial model host, menginstal pembaruan, atau keluar dari proses host. Itu tetap merupakan tindakan desktop saja.

## Halaman terkait

- [Menggunakan terminal DeepCode](./deepcode-terminal)
- [Cara kerja kotak pasir](./security)
- [Pertanyaan yang sering diajukan](./faq)
