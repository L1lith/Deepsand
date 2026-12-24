---
title: Di bawah tenda
description: Arsitektur, isolasi, aliran izin, jaringan, dan alat baris perintah di belakang Deepsand.
---

# Di bawah tenda

Halaman ini diperuntukkan bagi pengembang yang menginginkan bentuk teknis sistem. Jika Anda mencari penjelasan dalam bahasa sederhana, mulailah dengan [Apa itu Deepsand?](./what-is-deepsand).

## Arsitektur

Deepsand adalah aplikasi desktop Tauri dengan tiga lapisan utama:

- **Jendela** adalah antarmuka SolidJS. Itu membuat status dan mengirimkan maksud; itu tidak memutuskan kebijakan.
- **Lapisan Tauri** memaparkan perintah desktop dan menerjemahkan permukaan perintah yang sama ke server HTTP loopback untuk klien jarak jauh.
- **`deepsand-core`** memiliki aturan. Validasi jalur, paket `docker run`, broker izin, proksi jalan keluar, penyimpanan rahasia terenkripsi, dan penyimpanan negara semuanya ada di sana.

Aplikasi desktop dan driver baris perintah `deepsandctl` menggunakan inti yang sama, sehingga keduanya tidak dapat terpisah dalam keputusan keamanan.

## Pratinjau agen

Jembatan MCP memperlihatkan dua alat tampilan ketika mode penyelesaian proyek mengaktifkannya: `deepsand_present_html` untuk halaman statis dan `deepsand_show_image` untuk satu gambar atau carousel. `deepsand_core::presentation` adalah gerbang antara agen dan jendela istimewa.

Modul ini membersihkan HTML, membuat dokumen iframe dan CSP-nya, menyelesaikan jalur gambar di dalam `/workspace` atau hibah, memeriksa format gambar dan ukuran total, dan memvalidasi jawaban tindakan. Jendela merender HTML dalam iframe kotak pasir kosong dan merender tindakan secara asli di luarnya. Kedua alat menerima kontrol asli yang sama: `actions` untuk tombol dan bidang teks, dan `questions` sebagai singkatan untuk satu komentar opsional atau serangkaian pertanyaan. Jawaban presentasi membawa nilai apa pun yang diketik, indeks gambar yang dipilih, dan jumlah carousel, serta merupakan data untuk model, bukan keputusan izin.

Alat tampilan adalah kemampuan tri-state per proyek (Default/Diaktifkan/Dinonaktifkan) dan bukan bagian dari antrean permintaan izin. `Default` diselesaikan melalui default global kustom terlebih dahulu dan default bawaan Deepsand kedua; Default bawaan tampilan gambar aktif dan pratinjau HTML tidak aktif. Jawaban proyek yang eksplisit memenangkan keduanya. Memblokir satu akan menyimpan kemampuan yang dinonaktifkan untuk proyek dan menjawab setiap presentasi yang menunggu dengan segera.

## Satu proyek, satu kontainer

Setiap proyek mendapatkan wadah Docker dan volume statusnya sendiri. Direktori proyek dipasang di `/workspace`; direktori host lain memerlukan hibah eksplisit.

`policy::plan_run` membangun argv `docker run` lengkap di satu tempat. Tab Aktivitas menunjukkan rencana persisnya, termasuk pemasangan, kemampuan, mode jaringan, dan jalur hanya-baca.

Wadahnya sengaja dibatasi:

- Sistem file root bersifat read-only, dengan ukuran tmpfs yang dipasang untuk `/tmp` dan `/run`.
- Spool respons dan direktori status dipasang hanya-baca.
- Soket runtime container ditolak berdasarkan namanya.
- Kemampuan dihilangkan sebelum DeepCode dijalankan, dan `no-new-privileges` disetel.
- Soket waktu proses kontainer dan dudukan terlarang lainnya gagal ditutup daripada menghasilkan rencana yang lebih lemah.

## Permintaan menganggur, tidur, dan dipulihkan

Kemalasan adalah keputusan sumber daya di `deepsand_core::idle`, bukan keputusan keamanan. Lima menit tenang jeda wadah; tiga puluh menit tenang dengan setiap kotak pasir sudah dijeda, hentikan Docker Desktop. Tahap pertama memerlukan jam tenang operator dan laporan aktivitas yang ditulis oleh `runtime/bin/patch-deepcode-activity.mjs`. Popup yang tertunda menggunakan RFC 3339 `created_at` milik permintaan sebagai jamnya ketika operator diam, dan `note_popup_activity` menyetel ulang jam tersebut pada penunjuk atau peristiwa penting di dalam popup. Bukti yang hilang, basi, atau sibuk berarti kotak pasir tetap aktif.

Jalur keluar yang eksplisit menggunakan kembali mesin yang sama. Dengan `AppSettings::stop_docker_on_quit` aktif — default — Keluar ke Desktop, Keluar dari baki, dan penutupan jendela sebenarnya meminta penghentian Docker Desktop; `shutdown_cleanup` mengklaim permintaan itu satu kali, setelah setiap sesi dan anak yatim piatu hilang, dan menolak ketika penyelidikan bukan Docker Desktop atau inventaris kontainer tidak kosong, karena `docker desktop stop` mengakhiri setiap kontainer di mesin. Permintaannya adalah sebuah tanda dan bukan sebuah kaitan keluar, sehingga pembaruan yang dimulai ulang tidak akan pernah menyetelnya. Penantian selama lima belas detik membatasi perhentian, dan penanda `idle-docker-stopped` yang sama membuat laporan peluncuran berikutnya menjadi `idle_sleep` dan memulai Docker Desktop pada Proses pertama.

Sebelum sesi idle dihentikan, `stop_broker` menulis id permintaannya yang belum terjawab ke sidecar `deferred-requests.json` khusus host. File permintaan tetap berada di spul. Pada Jalankan berikutnya, percakapan terakhir dilanjutkan, broker mengumumkan kembali setiap permintaan dengan `deferred: true`, dan `deepsand_check_request` tetap menjadi kolektor. Menjawab antrian popup yang dipulihkan akan meminta pemutaran ulang; setelah CLI berada pada prompt tidak sibuk, host mengirimkannya sebagai giliran pengguna baru. Panggilan MCP yang ditangguhkan itu sendiri tidak diputar ulang. File permintaan tidak dapat mengklaim `deferred`, dan sespan berada di direktori status, yang dilihat oleh kotak pasir sebagai hanya-baca.

Laporan aktivitas juga membawa `turnBusy`, terpisah dari `busy`: `busy` menyertakan proses latar belakang, sementara `turnBusy` mengecualikannya, dan `promptReady`, yang berlaku hanya setelah sesi yang dilanjutkan selesai dimuat dan input cepat adalah permukaan aktif. Pemutaran ulang menunggu `turnBusy` untuk dihapus dan untuk `promptReady` (dibatasi), sehingga server dev yang dibiarkan berjalan tidak menghentikan jawaban yang antri dan TUI atau formulir pertanyaan asli yang terisi setengah tidak pernah disalahartikan sebagai prompt siap. `spawn_session` menandai permintaan apa pun yang sudah ada di spul sebagai ditangguhkan sebelum CLI baru ada, sehingga kerusakan yang tidak pernah dijalankan `stop_broker` masih memberikan jawaban operator sebagai tayangan ulang. Patch batas waktu MCP juga memfilter panggilan alat prompt Deepsand dari batch tertunda DeepCode di resume, sehingga prompt yang dipulihkan tidak dijalankan ulang dan dibuka kembali setelah operator menjawabnya.

## Startup, lanjutkan otomatis, dan pembersihan kontainer

Apakah proyek akan dimulai saat peluncuran (`auto_resume_on_launch` / `resume_on_launch` per proyek) dan apakah proyek akan melanjutkan percakapannya (`auto_continue_on_start`, diaktifkan secara default, dengan penggantian per proyek) merupakan keputusan yang berbeda. Saat `--last` digunakan, jalur awal membaca `sessions-index.json` DeepCode dari volume status melalui `Docker::volume_session_index` (wadah sekali pakai `/bin/cat` yang hanya dapat dibaca), memilih entri dengan `updateTime` terbesar, dan menerapkan `deepsand_core::deepcode_state::auto_continue_skip`. Hanya `processing`, `pending` dan `failed` yang mendapatkan `/continue`; `completed`, `interrupted` dan status menunggu operator tidak, dan indeks yang tidak dapat dibaca melompati daripada menebak-nebak. Jawaban popup yang dipulihkan, permintaan yang tersisa di spool, atau penanda `manual-stop.json` (diatur dengan Ctrl+T, Esc, Stop, atau menghentikan prompt GUI) juga melewatkan prompt sintetis. Jawaban prompt atau popup yang dipulihkan dikirimkan hanya setelah `promptReady` melaporkan bahwa input prompt sudah siap, dengan teks dan Enter dikirim secara terpisah dan percobaan ulang terbatas jika CLI menggabungkannya.

Pembersihan kontainer diserialisasikan saat dimulai. Memulai pembersihan yatim piatu dan lompatan sapuan berkala saat `AppState::any_starting()` menahan `begin_start`, dan keduanya mengambil `AppState::cleanup_gate` sebelum memeriksa ulang; jalur awal menahan gerbang di sekitar `check_host_sharing`. Menghapus kontainer yang dipasang di pengikat saat probe berbagi berjalan `docker create` + `docker cp` dapat mengganggu lapisan berbagi file Docker Desktop, dan waktu tunggu probe habis akan meninggalkan kontainer basi lainnya untuk peluncuran berikutnya. `Docker::remove_container` mengembalikan apakah kontainer benar-benar hilang, dan penghapusan yang gagal akan menghentikan penyisiran alih-alih menghabiskan tali per kontainer.

## Lampiran, kesehatan host, dan input terminal

`attachments::dropped_file_dir` adalah aturan tunggal tempat file yang dihapus disalin: file kecil akan disimpan di `/tmp/deepsand-incoming` yang didukung RAM, sedangkan file di atas `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) akan disimpan di `/home/deepcode/.deepcode/attachments` dalam volume status persisten sehingga unggahan besar tidak dapat menghabiskan memori penampung. File pada atau di atas 128 MiB dikembalikan untuk konfirmasi terlebih dahulu, dan peringatan proyek luar dan file besar digabungkan menjadi satu dialog. Mengunggah ke popup yang dijeda mencairkan penampung hanya untuk salinan host; byte yang ditempel atau dipilih dibatasi hingga 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` menyimpan draf prompt yang belum terkirim dalam referensi di seluruh navigasi riwayat dan mem-parsing urutan Hapus xterm yang dimodifikasi sehingga `Ctrl+Delete` dan `Ctrl+Backspace` menghapus seluruh kata dalam tampilan prompt dan jawaban teks bebas. Jendela menambahkan bilah pencarian mengambang di `Ctrl+F` dan merutekan tombol yang diketik ke terminal kecuali input teks lain memiliki keyboard.

`deepsand_core::deepseek_pricing` memiliki pemeriksaan host resmi DeepSeek dan jendela puncak hari kerja UTC; `get_deepseek_pricing` menyelesaikan kredensial proyek dengan cara yang sama seperti saat memulai, dan diagram header mengubah jendela tersebut menjadi waktu lokal. Penanda puncak dan pemformatan 12 jam ada di jendela, jadi tidak ada kredensial penyedia tambahan atau permintaan jaringan yang terlibat.

Di Windows, `host_health.rs` membaca nomor build, kejadian penghentian tak terduga terkini, dan pemeriksaan bug terakhir. `deepsandctl doctor` mencetaknya, aplikasi mencatat peringatan saat startup dan menampilkan dialog peringatan non-pemblokiran di bawah build Docker Desktop yang didukung.

Lihat [Fitur desktop](./desktop) untuk perilaku yang dihadapi operator.

## Izin

Sandbox dapat meminta akses lebih banyak, namun tidak dapat memberikannya. Permintaan izin ditulis ke spool; broker tuan rumah memvalidasinya dan menghentikan sementara container. Operator melihat permintaan tersebut dan memutuskan.

Menyetujui permintaan direktori akan membuat ulang kontainer dengan pengikatan pengikatan baru dan melanjutkan sesi. Penolakan adalah salah satu dari dua jawaban, dan model diberi tahu yang mana: **Jangan bertanya lagi** adalah final, sedangkan **Tidak sekarang** menolak kali ini dan mengatakan bahwa model mungkin akan bertanya lagi nanti. Penolakan terakhir disimpan di proyek dan diterapkan oleh host: tidak ada mount yang dibuat untuk jalur atau apa pun di bawahnya, dan host yang ditolak menjadi aturan penolakan yang mencakup subdomainnya. Pemblokiran tercantum dalam Izin dan dapat dicabut di sana, karena keputusan tanpa jalan kembali adalah jebakan, bukan pilihan.

Permintaan untuk sesuatu yang sudah dimiliki sandbox ditolak dengan penjelasan. Tidak ada jalur persetujuan otomatis, karena persetujuan diam-diam merupakan persetujuan yang tidak pernah diberikan oleh operator.

DeepCode biasanya memberikan batas 60 detik pada setiap panggilan alat MCP. Prompt adalah sebuah percakapan, sehingga patch runtime `runtime/bin/patch-deepcode-mcp-timeout.mjs` mengecualikan izin dan alat pratinjau dari batas tersebut; setiap panggilan MCP lainnya menyimpannya. Patch yang sama menghapus alat prompt tersebut dari `getTrailingPendingToolCallMessage`, sehingga percakapan yang dilanjutkan menganggap panggilan prompt yang sebelumnya tidak terjawab sebagai terputus alih-alih menjalankannya lagi. Bridge menunggu jawaban dalam panggilan yang sama, dan giliran yang terputus mengirimkan `notifications/cancelled`, yang menarik permintaan sehingga popup tidak dapat bertahan lebih lama dari gilirannya. `PENDING` dan `deepsand_check_request` tetap menjadi cadangan untuk jawaban yang terlambat dan untuk popup yang dipulihkan.

## Redaksi rahasia

`deepsand_core::redaction` membuat pencocokan nilai tepat dari rahasia proyek, kunci model seluruh aplikasi, dan penggantian kunci proyek itu sendiri. Ini cocok dengan nilai mentah, formulir yang lolos JSON dan formulir yang disandikan URL/formulirnya, yang terpanjang terlebih dahulu, dan mengabaikan nilai yang lebih pendek dari delapan karakter.

Tuan rumah menerapkannya ke file teks yang disalin ke kotak pasir. File yang sudah ada di ruang kerja tidak pernah ditulis ulang. `runtime/bin/patch-deepcode-redact-model.mjs` gambar membungkus OpenAI `fetch` DeepCode, membaca `deepsandRedactionNames` dari `settings.json` yang dihasilkan, dan hanya menulis ulang isi permintaan sebelum TLS. Header Otorisasi tidak disentuh, karena itulah yang mengautentikasi panggilan model.

Ini adalah pengurangan kecelakaan, bukan batasan. Ini tidak mencakup nilai yang diubah, nilai yang sangat pendek, file biner atau terkompresi, klien HTTP lain, atau penyedia yang telah mengalami perubahan sebelumnya. `PENDING` dan penanganan izin tetap merupakan kontrol yang terpisah.

## Jaringan

Kebijakan jaringan memiliki empat mode:

| Modus | Perilaku |
| --- | --- |
| `none` | Hanya titik akhir model yang melalui proksi jalan keluar Deepsand. |
| `allowlisted` | Titik akhir model, proksi, dan host bernama, alamat, dan port. |
| `internet` | Akses internet, dengan rentang lokal dan pribadi diblokir di dalam wadah. |
| `full` | Akses internet tanpa blok jaringan lokal. |

Entri nama host diselesaikan oleh proxy, yang menolak hasil pribadi, loopback, link-local, dan hasil yang dicadangkan. Entri alamat diterapkan langsung oleh kontainer, yang memungkinkan klien database atau program non-HTTP lainnya terhubung. Port bernama dipublikasikan pada loopback host saja.

## Rahasia dan pembaruan

Rahasia dienkripsi saat disimpan dengan kunci yang dipegang oleh keystore sistem operasi. Nilai tersebut diteruskan ke kontainer melalui file lingkungan, tidak pernah sebagai nilai baris perintah, dan hanya dimasukkan saat kotak pasir dimulai.

Versi rilis memverifikasi pembaruan yang ditandatangani sebelum menginstalnya. Kunci penandatanganan tidak pernah disimpan di repositori.

## Baris perintah

`deepsandctl` menyediakan permukaan tanpa kepala:

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` mencetak argv `docker run` yang tepat tanpa memulai container, yang berguna untuk meninjau kebijakan yang diubah.

## Baca selengkapnya

- [Model keamanan penuh](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Catatan arsitektur](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Cara kerja kotak pasir](./security)
