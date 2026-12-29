---
title: Memulai
description: Instal Deepsand, buat proyek pertama Anda, dan jalankan sandbox-nya.
---

# Memulai

Deepsand membantu Anda bekerja dengan asisten pengkodean AI pada proyek nyata tanpa memberikan asisten tersebut akses ke seluruh komputer Anda. Anda tidak perlu memahami Docker atau baris perintah untuk menggunakan alur dasar.

Kalau mau gambaran yang lebih besar dulu, baca [Apa itu Deepsand?](./what-is-deepsand).

## Persyaratan

- Docker Desktop di Windows atau macOS, atau Docker Engine di Linux.
- Windows, macOS atau Linux komputer. [halaman unduhan](../download) mendeteksi sistem dan mencantumkan installer yang cocok.
- Tidak diperlukan instalasi Node.js atau Rust kecuali Anda membuat Deepsand dari sumber.

Docker Desktop harus diinstal. Jika dihentikan, menekan **Berlari** akan menyalakannya dan menunggu mesin; strip status mengatakan itu sedang dimulai daripada meminta Anda untuk memulai daemon sendiri. Jika daemon masih berjalan, strip status menyatakan demikian dan menawarkan untuk memeriksa lagi. Docker Desktop juga dapat berjalan tetapi tidak responsif; jika Deepsand mengatakan daemon tidak menjawab, mulai ulang Docker Desktop. Ketika Deepsand mendeteksi Docker Desktop ia menampilkan kontrol **Mulai ulang Docker Desktop…**. Lihat [apa yang harus dilakukan jika Docker Desktop tidak berjalan atau berhenti merespons](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).

## Memasang

Buka [Deepsand halaman unduhan](../download). Ini mendeteksi sistem operasi Anda dan mencantumkan Windows terbaru, Pemasang macOS dan Linux dari rilis GitHub saat ini. Pilih paket untuk komputer Anda, instal, lalu mulai Deepsand.

Jika Anda mengembangkan Deepsand sendiri, repositori README memiliki perintah source-build dan hot-reload.

## Jalankan pertama

Anda tidak perlu DeepCode diinstal atau dikonfigurasi sebelum menggunakan Deepsand. Deepsand menjalankan DeepCode di dalam kotak pasir dan dilengkapi dengan default yang masuk akal untuk model dan titik akhir.

Satu hal yang Anda perlukan adalah kunci model API. Bagian selanjutnya menjelaskan cara mendapatkan kunci DeepSeek, atau Anda dapat menggunakan kunci dari penyedia lain. Simpan di **Pengaturan → Kredensial → tombol API**.

Jika Anda sudah menggunakan DeepCode CLI di komputer ini, Deepsand malah dapat mewarisi model, URL dasar dan kunci dari konfigurasi DeepCode Anda yang ada. Sebuah proyek juga dapat mengganti kredensial tersebut dalam pengaturannya sendiri.

## Dapatkan kunci API

Deepsand memerlukan kunci API dari penyedia model sebelum asisten dapat berjalan.

- **Jika Anda tidak memilikinya:** ikuti [Dapatkan kunci DeepSeek API](./deepseek-api). Ini berjalan melalui pembuatan akun, menambahkan kredit, membuat kunci dan kembali ke Deepsand.
- **Jika Anda sudah memilikinya:** buka **Pengaturan → Kredensial**, tempelkan ke bidang **API kunci** dan pilih **Simpan kunci**.
- **Jika Anda menginginkan kunci khusus proyek:** buka pengaturan proyek itu dan masukkan di sana.

Kunci seluruh aplikasi disimpan di keystore sistem operasi Anda, bukan di file status Deepsand. Jendela hanya menampilkan empat karakter terakhir setelah disimpan.

## Buat proyek

1. Pilih **Proyek baru** di bar samping.
2. Beri nama proyek tersebut.
3. Pilih direktori kerja.
4. Buat proyek.

Direktori kerja menjadi `/workspace` di dalam kotak pasir. Deepsand menolak jalur seperti root sistem file, direktori home Anda, penyimpanan kredensial, dan direktori datanya sendiri.

## Pilih model

Gunakan **model lampu kilat** untuk sebagian besar tugas. Deepsand defaultnya adalah `deepseek-v4-flash`, yang merupakan pilihan lebih murah untuk pengkodean sehari-hari, penjelasan dan edit. Beralih ke `deepseek-v4-pro` hanya ketika flash jelas-jelas kesulitan mengerjakan suatu tugas; model pro lebih mahal untuk dijalankan.

Anda dapat mengubah model di **Pengaturan**, dari header proyek, atau dengan `/model` di terminal DeepCode.

## Pilih tingkat berpikir

Penggeser berpikir berada di sebelah pemilih model di header proyek. Ini mengontrol seberapa banyak alasan yang dilakukan model sebelum menjawab.

- **Mati:** tanpa berpikir. Tercepat, tapi paling tidak hati-hati.
- **Cepat:** sedikit berpikir, untuk pengeditan kecil yang ditentukan dengan baik.
- **Seimbang:** pemikiran moderat dan titik tengah. Ini adalah standar yang masuk akal untuk pekerjaan nyata.
- **Dalam:** penalaran maksimal. Paling lambat dan paling mahal.
- **Bawaan:** tunduk pada tuan rumah `settings.json`; jika tidak tertulis apa-apa, DeepCode kembali ke Seimbang.

Pertahankan penggeser pada **Seimbang** untuk sebagian besar tugas. Ini memberikan hasil yang baik tanpa membayar alasan paling lambat dan paling mahal pada setiap permintaan. Gunakan **Dalam** hanya untuk soal yang benar-benar sulit, dan **Mati** atau **Cepat** untuk kecil, pengeditan yang dapat diprediksi.

## Jalankan sebuah proyek

1. Pilih proyek.
2. Tekan **Berlari**.
3. Jika gambar tidak ada, Deepsand buatlah terlebih dahulu dan tampilkan output build di tab Aktivitas.
4. DeepCode CLI dimulai di dalam wadah dan muncul di terminal.

Menghentikan kotak pasir akan mengakhiri wadah. Memulainya kembali akan melanjutkan sesi DeepCode sebelumnya jika ada. **Pengaturan → Umum → Perilaku → Lanjutkan proyek saat diluncurkan** (dinonaktifkan secara default) dapat memulai proyek yang sedang berjalan ketika Deepsand ditutup, sementara **Lanjutkan secara otomatis saat mulai** (diaktifkan secara default) mengirim `/continue` ketika percakapan yang dilanjutkan masih memiliki pekerjaan yang belum selesai. Tugas yang sudah selesai tidak dilanjutkan; setiap proyek dapat mengganti pengaturan lanjutkan otomatis global di **Izin → Saat diluncurkan**.

## Menggunakan terminal DeepCode

Tab **Terminal** adalah sesi langsung DeepCode CLI. Ketik permintaan dan tekan **Memasuki**, atau gunakan perintah garis miring untuk mengontrol sesi. `/new` memulai percakapan baru, `/resume` melanjutkan yang sebelumnya, `/model` mengubah model, dan `/` membuka menu perintah. Sakelar **Agen / Cangkang** di atas terminal dapat membuka `bash` normal di kotak pasir yang sama tanpa mengganggu agen.

`Shift+Enter` atau `Ctrl+J` menambahkan jeda baris. `Ctrl+C` menyalin pilihan, sementara `Ctrl+T` menyela putaran lari. Tekan `Ctrl+F` untuk mencari terminal, `Ctrl+Delete` atau `Ctrl+Backspace` untuk menghapus sebuah kata, dan `Up`/`Down` untuk menelusuri riwayat tanpa kehilangan draf yang belum terkirim. Seret file atau folder ke terminal atau tempel tangkapan layar dan Deepsand sisipkan jalur kotak pasir untuk Anda; folder yang dijatuhkan dapat diberikan atau disalin sebagai gantinya, dan file besar bertanya sebelum menyalin.

Baca [Menggunakan terminal DeepCode](./deepcode-terminal) untuk perintah utama, pintasan keyboard, dan langkah pemulihan.

Tab **Tugas** memungkinkan Anda mengantri pekerjaan untuk agen, melampirkan file atau folder, dan memilih kirim otomatis. Ketika sebuah gambar menyelesaikan tugas, Deepsand dapat menampilkan tombol **Tandai tugas selesai** dan **Tandai tugas belum selesai** yang dikontrol host; asisten tidak dapat mengubah label atau warnanya. Suatu tugas dapat memerlukan persetujuan gambar per tugas atau melalui **Pengaturan → Agen → Penyelesaian tugas**. Tab **Agen** menampilkan agen utama dan subagen apa pun yang dijalankannya, yang berbagi kotak pasir yang sama. Lihat [Fitur desktop](./desktop#tasks-and-completion-approval) untuk antrean tugas dan alur peninjauan.

## Menjawab permintaan izin

Ketika DeepCode membutuhkan direktori, tujuan jaringan, alat atau sumber daya lainnya, Deepsand menjeda kotak pasir dan menampilkan permintaan.

- **Berikan akses** mengizinkan permintaan dan melanjutkan sesi.
- **Tidak sekarang** menolaknya kali ini; model mungkin bertanya lagi nanti.
- **Jangan bertanya lagi** menolaknya, dan Deepsand kemudian menolak jalur tersebut (dan semua yang ada di bawahnya) atau host tersebut (dan subdomainnya) itu sendiri, tidak hanya dalam kata-kata. Setiap blok tercantum dalam Izin, di mana Anda dapat mengangkatnya kembali.
- Hibah direktori membuat ulang kontainer dengan mount baru terpasang.

Pratinjau Asisten menggunakan ide yang sama: ini adalah pertanyaan untuk Anda, bukan pemberian izin, dan kotak pasir tetap dijeda saat ada yang terbuka. Setelah lima menit tenang, daftar proyek menampilkan **menganggur**; mengetik di terminal akan melanjutkannya. Setelah tiga puluh menit tenang dengan setiap kotak pasir menganggur, Docker Desktop dapat menampilkan **Docker tertidur**; Jalankan atau **Mulai Docker Desktop** bangunkan.

Jika permintaan atau pratinjau yang belum terjawab terbuka saat sesi berhenti atau aplikasi ditutup, Deepsand memulihkannya pada Proses berikutnya dan memasukkan jawaban Anda kembali ke percakapan yang dilanjutkan. Jawaban yang diantri dikirimkan setelah CLI menganggur, dan masukan yang diketik menunggu hingga selesai.

Baca [Cara kerja kotak pasir](./security) sebelum memberikan akses ke direktori yang berisi file sensitif.

## Jadikan itu milikmu

Buka **Pengaturan** untuk menyesuaikan aplikasi tanpa mengubah jangkauan sandbox:

- **Tema** memilih salah satu dari tujuh tema — Tengah Malam (default), Permen Senja, Siang hari, Buah Aero, bara matahari terbenam, T-Rex Runner atau Vaporwave Sunset — dan mengontrol kecepatan animasi dan gerakan per tema.
- **Efek suara** tidak aktif secara default. Aktifkan untuk memilih suara dan volume per acara, unggah audio khusus, dan batasi suara saat Anda jauh dari keyboard, ketika jendela tidak fokus, atau keduanya.
- **Agen → Penyelesaian tugas** menyetel apakah tugas dapat diselesaikan secara diam-diam atau memerlukan persetujuan gambar secara default; setiap tugas dapat menimpanya di tab Tugas.

## Di mana menemukan sesuatu

| Daerah | Apa yang ditunjukkannya |
| --- | --- |
| Terminal | Sesi DeepCode langsung di dalam sandbox. |
| Agen | Pohon agen dan transkrip hanya baca untuk agen utama dan subagennya; memfokuskan terminal bersama. |
| Tugas | Antrian tugas proyek, lampiran, saran tindak lanjut, dan persetujuan penyelesaian. |
| Izin | Direktori bersama, daftar jaringan yang diizinkan, dan jejak audit. |
| Alat | Alat dimasukkan ke dalam gambar proyek, mengelompokkan Kemampuan, Bahasa, Manajer paket, Utilitas, Rekayasa Terbalik. Setiap alat dapat berupa **Bawaan**, **Diaktifkan** atau **Dengan disabilitas**; **Bawaan** mengikuti default global khusus Anda dan kemudian default aplikasi Deepsand. Alat katalog tidak aktif secara default, tampilan gambar aktif, dan mengubah alat akan membangun kembali gambar. |
| Rahasia | Nilai terenkripsi dimasukkan sebagai variabel lingkungan di awal. |
| Aktivitas | Argumen `docker run` yang tepat, log build, dan upaya jalan keluar yang diblokir. |

## Langkah selanjutnya

- [Cara kerja kotak pasir](./security)
- [Pertanyaan yang sering diajukan](./faq)
