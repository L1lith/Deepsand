---
title: Fitur desktop
description: >-
  Pratinjau agen, bidang gambar dan file, menghentikan proyek yang dijalankan, melanjutkan dan
  melanjutkan secara otomatis, berhenti sepenuhnya, perilaku startup dan baki, pembaruan alat,
  pemulihan dan pembagian Docker Desktop, kompatibilitas Windows dan akses jarak jauh.
---

# Fitur desktop

Halaman ini mencakup fitur-fitur yang berguna setelah Deepsand diinstal. Jika Anda masih menyiapkan proyek pertama Anda, mulailah dengan [Memulai](./getting-started).

## Pratinjau agen

Asisten dapat menampilkan halaman atau gambar di jendela Deepsand alih-alih menjelaskannya hanya di terminal. Konten dirender oleh host, bukan oleh sandbox.

**Tampilan gambar diaktifkan secara default** untuk proyek baru; **Pratinjau HTML disertakan**. Setiap kemampuan memiliki tiga jawaban di **Alat → Antarmuka agen**: **Bawaan**, **Diaktifkan** dan **Dengan disabilitas**:

- **Pratinjau HTML** — halaman statis untuk mockup, pilihan tata letak, atau perbandingan visual.
- **Tampilan gambar** — satu gambar atau carousel hingga 12 gambar dari proyek atau folder bersama.

**Bawaan** mengikuti default global khusus Anda di **Pengaturan → Default proyek baru**, lalu default bawaan Deepsand (gambar aktif, HTML nonaktif). Pilihan proyek **Diaktifkan** atau **Dengan disabilitas** yang menang. Proyek yang ada sebelum pengaturan ini diperkenalkan akan mempertahankan jawaban yang sudah mereka miliki hingga Anda mengubahnya.

Alat katalog menggunakan jawaban tiga arah yang sama. **Alat → Konfigurasikan default global…** menetapkan Default khusus untuk setiap alat; proyek baru dimulai pada Default, dan pilihan Diaktifkan atau Dinonaktifkan milik proyek tetap menang.

### Apa yang dapat ditampilkan oleh pratinjau

Pratinjau HTML dibersihkan di host. JavaScript tidak pernah berjalan, dan pratinjau tidak dapat memuat halaman, formulir, atau file jarak jauh dari komputer Anda. Hal ini disengaja: agen harus dapat menunjukkan hasilnya kepada Anda tanpa menerima browser langsung di dalam jendela istimewa.

Pratinjau gambar menerima file PNG, JPEG, GIF dan WebP dari `/workspace` atau folder bersama. Host memvalidasi file dan mengirimkan data gambar jendela, bukan jalur host. Korsel dapat memuat beberapa gambar; gunakan panah, titik, atau tombol panah kiri dan kanan untuk menelusurinya.

### Tombol, bidang teks, bidang gambar, dan bidang file

Asisten dapat menambahkan tombol, kolom teks, kolom gambar, kolom file, atau formulir pertanyaan singkat di bawah pratinjau. Kontrol ini bersifat opsional, dan asisten memilih labelnya. Sebuah tombol mengirimkan id tindakannya; bidang teks mengirimkan apa yang Anda ketik. Jawaban carousel juga memberi tahu asisten gambar mana yang Anda lihat.

**bidang gambar** membuka pemilih gambar asli atau menerima file PNG, JPEG, GIF, atau WebP. **bidang berkas** menerima file apa pun. Keduanya juga dapat menerima folder yang dihapus: Deepsand menanyakan apakah akan memberikan akses baca pada folder, memberinya akses baca/tulis, atau menyalinnya ke folder masuk sementara kotak pasir. File atau folder di dalam `/workspace` atau hibah diberi nama sesuai dengan yang sudah dilihat oleh kotak pasir; apa pun dari tempat lain disalin ke `/tmp/deepsand-incoming` setelah Anda mengonfirmasi. File besar mengikuti aturan terminal: lebih dari 64 MiB mereka masuk ke folder lampiran yang didukung disk di volume status persisten kotak pasir alih-alih `/tmp` yang didukung RAM, file 128 MiB atau lebih besar meminta konfirmasi ukuran terlebih dahulu, dan pertanyaan luar dan file besar digabungkan menjadi satu dialog ketika keduanya berlaku. Picker dan byte yang ditempel dibatasi hingga 25 MB. Hanya jalur sandbox yang dikembalikan ke model, bukan jalur host.

Pratinjau HTML dan gambar juga dapat membawa **bentuk pertanyaan**: satu komentar opsional, atau serangkaian pertanyaan singkat yang dikirimkan bersama. Setiap pertanyaan mendapat label asli dan bidang placeholder atau multibaris opsional di luar pratinjau. Jawabannya muncul bersama jawaban presentasi lainnya; ini masih berupa data untuk model, bukan keputusan izin.

Tiga kemungkinan jawaban adalah:

- **Dikirim** — Anda memilih tombol atau mengirim kolom. Asisten menerima pilihan dan teks atau jalur lampiran apa pun.
- **Tertutup** — Anda menutup pratinjau tanpa memilih. Asisten diberitahu untuk tidak membuka kembali yang sama.
- **Diblokir** — Anda juga menonaktifkan kemampuan tampilan ini untuk proyek tersebut. Itu adalah final untuk proyek ini; nyalakan kembali di **Peralatan** jika Anda berubah pikiran.

Pratinjaunya adalah **bukan dialog izin**. Menjawabnya tidak akan pernah memberikan folder, tujuan jaringan, atau rahasia. Saat asisten memerlukan akses, itu masih menggunakan permintaan izin normal.

### Layar penuh, penghentian dan pemblokiran

Gunakan tombol empat sudut untuk memperluas pratinjau ke seluruh jendela, dan **×** merah untuk menutupnya. Menu **…** berisi **Hentikan proses agen** dan **Blokir untuk proyek ini**.

**Menutup** menolak popup dan membiarkan model melanjutkan hasilnya. **Hentikan proses agen** menghentikan giliran saat ini: Deepsand menutup permintaan, mencairkan sandbox jika popup menahannya, dan mengirimkan interupsi Esc yang sama dengan terminal. Proyek dan containernya tetap berjalan. Pemblokiran mematikan kemampuan tampilan untuk proyek tersebut, dan itu bersifat final hingga Anda mengaktifkannya kembali di **Peralatan**.

Deepsand mengingat layar penuh secara terpisah untuk pratinjau HTML dan gambar, sehingga pratinjau berikutnya yang sejenis akan terbuka seperti terakhir kali Anda meninggalkannya.

### Popup yang dipulihkan

Permintaan izin atau pratinjau yang belum terjawab tidak dibuang saat sesi berhenti, aplikasi ditutup, atau Docker Desktop memasuki mode tidur. Tuan rumah menyimpan permintaan tersebut dalam cache; pada Jalankan berikutnya, ia melanjutkan percakapan terakhir dan membuka kembali popup dengan **"Dipulihkan dari sesi sebelumnya. Jawaban Anda akan melanjutkan percakapan."**

Menjawabnya akan mencatat keputusan normal dan memasukkan jawabannya kembali ke percakapan yang dilanjutkan. Panggilan alat dalam kontainer yang lama tidak pernah dijalankan ulang, sehingga dialog yang sama tidak dapat dibuka kembali setelah Anda menjawabnya; keputusan dikirimkan ke model, bukannya hilang karena proses terhenti. Setelah CLI yang dilanjutkan melaporkan bahwa sesinya telah dimuat dan masukan cepatnya sudah siap, Deepsand mengirimkan sendiri pesan yang diantri dan mencoba lagi jika pengiriman pertama digabungkan. Masukan yang diketik menunggu hingga pengiriman selesai, bukannya bergabung. Jawaban popup yang dipulihkan tidak diikuti dengan `/continue` otomatis, karena jawabannya sudah lanjutan.

## Waktu dan status menganggur

Deepsand menjeda sandbox setelah lima menit tenang. Membaca atau mengisi popup dihitung sebagai aktivitas; popup yang tidak terjawab dianggap menganggur setelah dibuka pada periode yang sama, dan permintaannya disimpan dalam cache untuk Proses berikutnya.

Setelah tiga puluh menit tenang, ketika setiap kotak pasir sudah tidak digunakan, Deepsand menghentikan Docker Desktop untuk mengosongkan memorinya. Sebuah container yang tidak dapat dipertanggungjawabkannya — aplikasi lain, instance Deepsand lain, atau container yatim piatu — membuat VM tetap berjalan.

Jendela menunjukkan negara bagian di tiga tempat:

- **Daftar proyek:** **meminta** untuk permintaan yang tertunda, **dipegang** saat keputusan terbuka, dan **menganggur** saat kotak pasir dijeda karena tidak ada aktivitas.
- **Bilah terminal:** “dijeda saat menganggur — ketik untuk melanjutkan”, “dijeda sambil menunggu jawaban Anda”, atau “melanjutkan…” saat penekanan tombol pertama.
- **Status Docker:** **Docker tertidur** setelah tahap kedua, dengan tombol **Mulai Docker Desktop**. Tindakan Docker menu daya berubah antara **Awal** dan **Mulai ulang** dengan cara yang sama.

## Keluar ke Desktop dan baki

Tombol daya di bagian bawah sidebar kiri membuka menu kecil dengan **Minimalkan ke Baki**, tindakan Docker yang menampilkan **Mulai Docker Desktop** saat tertidur dan **Mulai ulang Docker Desktop** saat sedang berjalan, dan **Keluar dari Desktop**. Keluar adalah jalan keluar yang sebenarnya: ia menghapus ikon baki, menutup jendela, dan menghentikan kotak pasir. Itu tidak membiarkan proses tersembunyi di taskbar.

Keluar juga akan menghentikan Docker Desktop secara default, setelah kotak pasir dihentikan, sehingga VM Docker tidak tetap ada. Docker Desktop hanya dihentikan jika tidak ada container lain yang menggunakannya, karena menghentikannya akan mengakhiri setiap container di mesin. **Pengaturan → Penutupan → Keluar dari Docker Desktop ketika Deepsand berhenti** mematikannya; **Keluar dan hentikan kotak pasir** baki mengikuti aturan yang sama.

Tombol tutup normal mengikuti **Pengaturan → Menutup**:

- Dengan **dekat dengan nampan** nonaktif, menutup jendela akan menghentikan kotak pasir dan keluar, dan pengaturan Docker Desktop berlaku seperti halnya pada menu daya.
- Jika diaktifkan, jendela akan tersembunyi dan ikon baki akan kembali; Docker Desktop dibiarkan saja.

**Pengaturan → Memulai** mengontrol apakah Deepsand dimulai, dengan jendela, atau di latar belakang tanpa jendela. Awal di latar belakang membuat ikon baki tetap tersedia sehingga jendela dapat dibuka.

## Melanjutkan proyek dan melanjutkan percakapan

Dua pengaturan terpisah di **Pengaturan → Perilaku** mengontrol apa yang terjadi saat proyek dimulai:

- **Lanjutkan proyek saat diluncurkan** (dinonaktifkan secara default) memulai setiap proyek yang berjalan saat Deepsand terakhir kali ditutup. Sakelar **Saat diluncurkan** per proyek di **Izin** tetap tersedia untuk memulai proyek tersebut saja.
- **Lanjutkan secara otomatis saat mulai** (diaktifkan secara default) mengirimkan `/continue` ketika permulaan melanjutkan percakapan sebelumnya dengan `--last`, baik Anda menekan **Berlari** atau proyek dilanjutkan saat peluncuran.

Sebelum mengirim `/continue`, Deepsand membaca indeks sesi DeepCode sendiri dari volume status proyek dan memeriksa status percakapan yang akan dibuka `--last`. Hanya belokan yang belum selesai — `processing`, `pending`, atau `failed` — yang dilanjutkan. Sesi `completed` dibiarkan saja karena tugas sudah selesai, `interrupted` mencatat penghentian yang disengaja, dan status milik jawaban operator (`waiting_for_user`, `ask_permission`, `permission_denied`) tidak diberi giliran sintetis. Status yang tidak dapat dibaca melewatkan lanjutkan otomatis daripada menebak-nebak.

Sesi baru tidak pernah menerima `/continue`. Itu juga dilewati ketika jawaban popup yang dipulihkan sudah masuk antrean, ketika sesi berada pada prompt GUI yang dipulihkan (menjawab prompt itu adalah kelanjutan), atau ketika popup izin atau pratinjau muncul pertama kali, atau ketika Anda menghentikan proses sebelumnya sendiri dengan `Ctrl+T`, `Esc`, **Berhenti**, atau **Hentikan proses agen**. Deepsand menunggu CLI yang dilanjutkan untuk melaporkan bahwa input cepatnya sudah siap sebelum mengirimkan `/continue` atau jawaban antrean, mencoba kembali pengiriman yang digabungkan dengan perintah, dan menahan input yang diketik hingga pengiriman selesai alih-alih membiarkannya bergabung dengan pesan. Lanjutan otomatis menggunakan token model tanpa perintah baru, sehingga dapat dimatikan secara global atau diganti per proyek di **Izin → Saat peluncuran** (**Gunakan pengaturan global**, **Selalu lanjutkan**, atau **Jangan pernah melanjutkan secara otomatis**).

## Indikator harga DeepSeek

Ketika model terselesaikan API dari proyek yang dipilih adalah titik akhir DeepSeek sendiri (`api.deepseek.com`, termasuk jalur berversinya), header menampilkan lencana **Harga lonjakan DeepSeek** atau **DeepSeek di luar jam sibuk**. Proyek yang diarahkan ke penyedia lain tidak mendapatkan lencana, meskipun mereka menamai model DeepSeek.

API resmi DeepSeek membebankan tarif puncak selama dua jendela hari kerja — **01:00–04:00 UTC** dan **06:00–10:00 UTC**, Senin hingga Jumat. Akhir pekan dan hari libur nasional Tiongkok berada di luar jam sibuk; indikatornya tidak melacak kalender hari libur Tiongkok, dan grafiknya menyatakan demikian.

- **Arahkan kursor** di atas lencana untuk menampilkan grafik mingguan sementara penunjuk tetap berada di lencana atau grafik.
- **Klik** untuk menyematkan bagan hingga terbuka hingga Anda mengeklik lencananya lagi, klik di tempat lain, atau tekan Escape.
- Grafik disusun berdasarkan hari di zona waktu lokal Anda, dengan rentang puncak dalam bentuk 12 jam AM/PM. Menit hanya ditampilkan jika bukan nol, sehingga `11PM` ditampilkan, bukan `11:00PM`, sedangkan zona setengah jam menampilkan `6:30AM`.
- Penanda vertikal terang pada baris hari ini menunjukkan waktu setempat saat ini dan bergerak mengikuti jam, termasuk ke baris hari berikutnya setelah tengah malam.

## Pembaruan dan alat yang di-cache

**Pengaturan → Pembaruan** menampilkan versi saat ini, memeriksa rilis yang lebih baru, dan menginstal pembaruan yang ditandatangani. Menginstal pembaruan akan memulai ulang Deepsand dan berhenti menjalankan kotak pasir.

Deepsand menyimpan alat yang dibuatnya dalam cache sehingga pembuatan gambar berikutnya dapat menyalinnya alih-alih mengkompilasi atau mengunduhnya lagi. Cache aman untuk dibiarkan saja:

- Entri dibuat ulang setelah dua minggu.
- Aplikasi ini menanyakan npm dan crates.io apa yang mereka tawarkan untuk versi cache segera setelah startup dan setiap enam jam. **Periksa sekarang** segera menjalankan pemeriksaan yang sama.
- Entri cache yang salah untuk build akan dibuang, tidak dipercaya. DeepCode CLI disematkan ke versi uji rilis dan merupakan bagian dari revisi runtime, jadi mengubah pin akan membangun kembali lapisan tersebut pada Proses berikutnya.

## Saham Docker Desktop

Docker Desktop mencatat setiap folder yang digunakan sebagai pengikatan pengikatan dan tidak menghapus entri ketika folder hilang. Daftar panjang entri basi dapat membuat lapisan berbagi file Windows lebih lambat dan lebih mungkin macet.

**Pengaturan → Berbagi Docker Desktop** menunjukkan berapa banyak share yang dikonfigurasi dan berapa banyak yang sudah tidak ada lagi. **Pangkas bagian yang sudah basi** menghentikan Docker Desktop, mencadangkan file pengaturannya, hanya menghapus share yang jalurnya hilang, memulai Docker Desktop lagi dan memverifikasi bahwa mesin menjawab. Jalur yang ada tidak pernah dihapus.

Ini adalah tindakan pemeliharaan, bukan sesuatu yang dilakukan Deepsand selama penggunaan normal. Pemangkasan menghentikan setiap kontainer pada mesin saat Docker Desktop dimulai ulang.

## Ketika Docker Desktop berhenti menjawab

Sebelum sandbox dimulai, Deepsand menjalankan pemeriksaan baca terbatas terhadap setiap direktori host yang akan dipasang. Docker Desktop masih dapat menjawab bidang kontrolnya (`version`, `ps`, `create`) sementara lapisan berbagi file berhenti melayani panggilan `docker cp` di belakang probe tersebut. Penyelidikan menunggu 15 detik, kemudian melaporkan runtime kontainer sebagai tidak menjawab daripada menyalahkan direktori, dan strip status dan kotak kesalahan menawarkan **Mulai ulang Docker Desktop** dan coba lagi.

Deepsand tidak memulai ulang Docker Desktop secara otomatis, karena hal itu mengakhiri setiap container di mesin. Hal ini juga membuat pembersihan kontainer tidak berjalan selama start: sapuan yatim piatu startup dan lompatan sapuan periodik saat start sedang dalam penerbangan, dan pembersihan yang sudah berlangsung selesai sebelum probe pemasangan dimulai, jadi menghapus kontainer yang sudah terpasang dengan pengikat tidak dapat memacu probe.

## Peringatan kompatibilitas Windows

Docker Desktop memerlukan Windows 10 22H2 (build 19044) atau lebih baru. Pada versi Windows yang lebih lama, atau ketika host memiliki riwayat pematian atau pemeriksaan bug yang tidak terduga, Deepsand menampilkan peringatan setelah jendela terbuka. Itu tidak pernah memblokir permulaan: **Lanjutkan saja** menolaknya untuk peluncuran itu, dan **Jangan tampilkan ini lagi** mematikannya di **Pengaturan → Perilaku → Peringatkan ketika build Windows ini tidak didukung oleh Docker Desktop**. Pembekuan host pada build yang tidak didukung adalah masalah host; `deepsandctl doctor` mencetak build Windows, catatan penghentian tak terduga terbaru, dan pemeriksaan bug terakhir sehingga dapat didiagnosis setelah reboot.

## Akses jarak jauh

**Pengaturan → Akses jarak jauh** dapat menyajikan jendela Deepsand ke perangkat lain melalui HTTP. Ini dinonaktifkan secara default.

Jika diaktifkan, setiap pendengar memiliki token pembawa, penguncian setelah upaya gagal berulang kali, dan masa pakai opsional saat dimulai ulang. Nonaktifkan masa pakai default kecuali Anda memerlukan sesi jarak jauh yang berjalan lama: jendela yang dibuka untuk suatu sore tidak akan tetap terbuka bulan depan.

Klien jarak jauh dapat menggunakan proyek dan permukaan terminal yang sama, namun mereka tidak dapat mengganti kredensial model host, menginstal pembaruan, atau keluar dari proses host. Itu tetap merupakan tindakan desktop saja.

## Halaman terkait

- [Menggunakan terminal DeepCode](./deepcode-terminal)
- [Cara kerja kotak pasir](./security)
- [Pertanyaan yang sering diajukan](./faq)
