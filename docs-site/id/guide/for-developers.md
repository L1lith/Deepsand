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
- **`deepsand-core`** memiliki aturan. Validasi jalur, paket `docker run`, perantara izin, proksi jalan keluar, penyimpanan rahasia terenkripsi, dan penyimpanan negara semuanya ada di sana.

Aplikasi desktop dan driver baris perintah `deepsandctl` menggunakan inti yang sama, sehingga keduanya tidak dapat terpisah dalam pengambilan keputusan keamanan.

## Pratinjau agen

Jembatan MCP memperlihatkan dua alat tampilan ketika mode penyelesaian proyek mengaktifkannya: `deepsand_present_html` untuk halaman statis dan `deepsand_show_image` untuk satu gambar atau carousel. `deepsand_core::presentation` adalah gerbang antara agen dan jendela istimewa.

Modul ini membersihkan HTML, membangun dokumen iframe dan CSP-nya, menyelesaikan jalur gambar di dalam `/workspace` atau hibah, memeriksa format gambar dan ukuran total, dan memvalidasi jawaban tindakan. Jendela merender HTML dalam iframe kotak pasir kosong dan merender tindakan secara asli di luarnya. Kedua alat menerima kontrol asli yang sama: `actions` untuk tombol dan kolom teks, dan `questions` sebagai singkatan untuk satu komentar opsional atau serangkaian pertanyaan. Jawaban presentasi membawa nilai apa pun yang diketik, indeks gambar yang dipilih dan menghitung carousel, dan ini adalah data untuk model, bukan keputusan izin.

Alat tampilan adalah kemampuan tri-state per proyek (Default/Diaktifkan/Dinonaktifkan) dan bukan bagian dari antrean permintaan izin. `Default` diselesaikan melalui default global khusus terlebih dahulu dan default bawaan Deepsand yang kedua; Default bawaan tampilan gambar aktif dan pratinjau HTML tidak aktif. Jawaban proyek yang eksplisit memenangkan keduanya. Memblokir satu akan menyimpan kemampuan yang dinonaktifkan untuk proyek dan menjawab setiap presentasi yang menunggu dengan segera.

`deepsand_show_image` juga menerima `task_review: { task_id }` untuk tugas aktif. Validator argumen hanya menerima `task_id`; label, warna, bidang hasil, bendera persetujuan, dan tindakan tombol di sampingnya ditolak. Jendela menampilkan tombol penyelesaian milik host yang tetap, dan `validate_answer_with_task_review` memerlukan hasil yang dikirimkan host (`complete` atau `not_complete`) sambil menolak id tindakan yang diberikan agen. Tuan rumah menerapkan keputusan melalui `complete_task` atau `decline_task`, menulis ulang cuplikan tugas dan mengembalikan `task_review: { task_id, outcome }` ke jembatan.

## Tugas, subagen dan kebijakan penyelesaian

Tugas proyek ada di `crates/deepsand-core/src/tasks.rs` sebagai daftar `Project::tasks` yang dibatasi dengan empat status tetap (`pending`, `submitted`, `waiting`, `done`) dan kolom tambahan untuk kepemilikan, hasil, lewati negara bagian, lampiran dan penggantian penyelesaian. Jembatan MCP memperlihatkan antrian melalui `deepsand_tasks_list`, `deepsand_task_claim`, `deepsand_task_add`, `deepsand_task_complete`, `deepsand_task_skip`, `deepsand_task_ask` dan `deepsand_suggest_tasks`. Alat tugas yang bermutasi menerbitkan file tindakan di bawah `requests/tasks/`; pengamat broker memvalidasinya, menerapkannya melalui `Store::apply_task_action`, menulis ulang `state/tasks.json` dan menulis hasilnya di bawah `responses/tasks/`. Ini adalah operasi data: operasi tersebut tidak pernah membuka dialog izin, tidak pernah membekukan kotak pasir, dan tidak pernah menjadi izin.

Persetujuan penyelesaian adalah aturan operator dengan default global (`AppSettings::task_completion_policy`, default `silent`) dan penggantian per tugas opsional (`TaskItem::completion_policy`, `None` mewarisi). `Store::apply_task_action` meneruskan default global ke `tasks::apply_action`, yang menolak `deepsand_task_complete` sandbox ketika kebijakan yang efektif adalah `image-approval` dan mengarahkan model ke `deepsand_show_image` dengan `task_review`. Tanda `review_declined` memblokir penyelesaian setelah keputusan **Tandai tugas belum selesai** hingga peninjauan berikutnya menyetujuinya. Tindakan **Tandai selesai** milik operator dan tombol peninjauan tugas mengabaikan kebijakan agen karena keduanya merupakan tindakan host. `TaskSnapshot` membawa `default_completion_policy` ditambah penggantian setiap tugas sehingga jembatan dapat menunjukkan aturan yang efektif; mengubah pengaturan global akan menyinkronkan ulang snapshot setiap proyek.

DeepCode 0.8 menjalankan subagen sebagai sesi dalam proses CLI yang sama. `runtime/bin/patch-deepcode-agents.mjs` menerbitkan pohon agen dan membatasi feed transkrip terbaru ke `requests/activity/agents.json` dan `requests/activity/feeds/<sessionId>.json`; tuan rumah memvalidasinya sebagai data kotak pasir yang tidak tepercaya. Tab **Agen** merender pohon dan umpan hanya-baca dan menulis permintaan fokus ke kotak pasir-hanya-baca `state/agents/focus.json`, yang divalidasi oleh pengamat fokus CLI terhadap pohon aktifnya. Tab Agen dan tab Terminal berbagi satu sesi CLI dan satu PTY; memfokuskan subagen yang berbeda mengalihkan pandangan daripada memulai agen kedua.

## Penampilan dan suara

Pengaturan tema dan suara adalah bidang tambahan `AppSettings` dengan default yang mempertahankan tema Tengah Malam atau keheningan. Tema adalah lapisan CSS dan kanvas khusus jendela: Gelembung Frutiger Aero, kanvas T-Rex Runner dan adegan Vaporwave bersifat dekoratif, dapat dinonaktifkan dengan gerakan tema, dan tidak mempengaruhi kotak pasir, gunung, kebijakan jaringan atau pemilihan alat. Kanvas T-Rex mengukur dirinya sendiri hingga bilangan bulat piksel perangkat dari kisi 4 piksel CSS dan menonaktifkan filter latar belakang pada hamparan terminal sehingga tepi sprite tetap tajam pada penskalaan tampilan pecahan Windows. Efek suara diputar oleh jendela dari preset bawaan atau audio yang diunggah yang disimpan di direktori data Deepsand; itu adalah preferensi notifikasi dan tidak pernah melewati batas kotak pasir.

## Satu proyek, satu kontainer

Setiap proyek mendapatkan wadah Docker dan volume statusnya sendiri. Direktori proyek dipasang di `/workspace`; direktori host lain memerlukan hibah eksplisit.

`policy::plan_run` membuat argv `docker run` lengkap di satu tempat. Tab Aktivitas menunjukkan rencana persisnya, termasuk pemasangan, kemampuan, mode jaringan, dan jalur hanya-baca.

Wadahnya sengaja dibatasi:

- Sistem file root bersifat read-only, dengan mount tmpfs berukuran untuk `/tmp` dan `/run`.
- Spool respons dan direktori status dipasang hanya-baca.
- Soket runtime container ditolak berdasarkan namanya.
- Kemampuan dihilangkan sebelum DeepCode dijalankan, dan `no-new-privileges` disetel.
- Soket waktu proses kontainer dan dudukan terlarang lainnya gagal ditutup daripada menghasilkan rencana yang lebih lemah.

## Permintaan menganggur, tidur, dan dipulihkan

Kemalasan adalah keputusan sumber daya di `deepsand_core::idle`, bukan keputusan keamanan. Lima menit tenang jeda wadah; tiga puluh menit tenang dengan setiap kotak pasir sudah dijeda, berhenti Docker Desktop. Tahap pertama memerlukan jam tenang operator dan laporan aktivitas yang ditulis oleh `runtime/bin/patch-deepcode-activity.mjs`. Popup yang tertunda menggunakan RFC 3339 `created_at` milik permintaan sebagai jamnya ketika operator sedang diam, dan `note_popup_activity` menyetel ulang jam pada penunjuk atau peristiwa penting di dalam popup. Bukti yang hilang, basi, atau sibuk berarti kotak pasir tetap aktif.

Jalur keluar yang eksplisit menggunakan kembali mesin yang sama. Dengan `AppSettings::stop_docker_on_quit` aktif — default — Keluar ke Desktop, baki itu Berhenti, dan penutupan jendela nyata meminta Docker Desktop berhenti; `shutdown_cleanup` mengklaim permintaan itu satu kali, setelah setiap sesi dan anak yatim piatu hilang, dan menolak bila pemeriksaannya tidak Docker Desktop atau inventaris kontainer tidak kosong, karena `docker desktop stop` mengakhiri setiap container di mesin. Permintaannya adalah sebuah tanda dan bukan sebuah kaitan keluar, sehingga pembaruan yang dimulai ulang tidak akan pernah menyetelnya. Penantian selama lima belas detik mengakhiri perhentian, dan penanda `idle-docker-stopped` yang sama membuat laporan peluncuran berikutnya `idle_sleep` dan memulai Docker Desktop pada Proses pertama.

Sebelum sesi idle dihentikan, `stop_broker` menulis id permintaannya yang belum terjawab ke sespan `deferred-requests.json` khusus host. File permintaan tetap berada di spul. Pada Jalankan berikutnya, percakapan terakhir dilanjutkan, broker mengumumkan kembali setiap permintaan dengan `deferred: true`, dan `deepsand_check_request` tetap menjadi kolektor. Menjawab antrian popup yang dipulihkan akan meminta pemutaran ulang; setelah CLI berada pada prompt non-sibuk, host mengirimkannya sebagai giliran pengguna baru. Panggilan MCP yang ditangguhkan itu sendiri tidak diputar ulang. File permintaan tidak dapat diklaim `deferred`, dan sespan berada di direktori status, yang dilihat oleh kotak pasir sebagai hanya-baca.

Laporan kegiatan juga memuat `turnBusy`, terpisah dari `busy`: `busy` mencakup proses latar belakang, sementara `turnBusy` mengecualikannya, dan `promptReady`, yang benar hanya setelah sesi yang dilanjutkan selesai dimuat dan masukan yang cepat adalah permukaan aktif. Pemutaran ulang menunggu `turnBusy` selesai dan `promptReady` (dibatasi), jadi server dev yang dibiarkan berjalan tidak menghentikan jawaban yang antri dan TUI yang setengah terisi atau formulir pertanyaan asli tidak pernah disalahartikan sebagai prompt siap. `spawn_session` menandai permintaan apa pun yang sudah ada di spool sebagai ditangguhkan sebelum CLI baru ada, jadi crash yang tidak pernah berjalan `stop_broker` tetap memberikan jawaban operator sebagai tayangan ulang. Patch batas waktu MCP juga memfilter panggilan alat prompt Deepsand dari kumpulan tertunda DeepCode yang tertunda pada resume, jadi prompt yang dipulihkan tidak dijalankan kembali dan dibuka kembali setelah operator menjawabnya.

## Startup, lanjutkan otomatis, dan pembersihan kontainer

Apakah suatu proyek dimulai saat peluncuran (`auto_resume_on_launch` / per proyek `resume_on_launch`) dan apakah suatu permulaan melanjutkan percakapannya (`auto_continue_on_start`, aktif secara default, dengan penggantian per proyek) adalah keputusan yang terpisah. Ketika `--last` digunakan, jalur awal membaca DeepCode `sessions-index.json` dari volume status melalui `Docker::volume_session_index` (kontainer sekali pakai `/bin/cat` yang hanya dapat dibaca), memilih entri dengan `updateTime` terbesar dan menerapkan `deepsand_core::deepcode_state::auto_continue_skip`. Hanya `processing`, `pending` dan `failed` dapatkan `/continue`; `completed`, `interrupted` dan status menunggu operator tidak, dan indeks yang tidak dapat dibaca melompati daripada menebak-nebak. Jawaban popup yang dipulihkan, permintaan tertinggal di gulungan, atau penanda `manual-stop.json` (diatur dengan Ctrl+T, Esc, Berhenti, atau menghentikan prompt GUI) juga melewatkan prompt sintetis. Jawaban prompt atau popup yang dipulihkan dikirimkan hanya setelah `promptReady` melaporkan bahwa input prompt sudah siap, dengan teks dan Enter dikirim secara terpisah dan percobaan ulang terbatas jika CLI menggabungkannya.

Pembersihan kontainer diserialisasikan saat dimulai. Startup pembersihan yatim piatu dan lompatan penyisiran berkala sementara `AppState::any_starting()` menahan `begin_start`, dan keduanya mengambil `AppState::cleanup_gate` sebelum memeriksa ulang; jalur awal menahan gerbang itu di sekitar `check_host_sharing`. Menghapus wadah yang dipasang di ikatan saat probe berbagi berjalan `docker create` + `docker cp` dapat mengganggu lapisan berbagi file Docker Desktop, dan batas waktu penyelidikan akan meninggalkan wadah lain yang basi untuk peluncuran berikutnya. `Docker::remove_container` mengembalikan apakah kontainer benar-benar hilang, dan penghapusan yang gagal akan menghentikan penyisiran alih-alih menghabiskan tali per kontainer.

## Lampiran, kesehatan host, dan input terminal

`attachments::dropped_file_dir` adalah aturan tunggal tempat file yang dijatuhkan disalin: file kecil masuk ke `/tmp/deepsand-incoming` yang didukung RAM, sementara file di atas `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) masuk ke `/home/deepcode/.deepcode/attachments` dalam volume status persisten sehingga unggahan besar tidak dapat menghabiskan memori penampung. File pada atau di atas 128 MiB dikembalikan untuk konfirmasi terlebih dahulu, dan peringatan proyek luar dan file besar digabungkan menjadi satu dialog. Mengunggah ke popup yang dijeda mencairkan penampung hanya untuk salinan host; byte yang ditempel atau dipilih dibatasi hingga 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` menyimpan draf prompt yang belum terkirim dalam referensi di seluruh navigasi riwayat dan mem-parsing urutan Hapus xterm yang dimodifikasi sehingga `Ctrl+Delete` dan `Ctrl+Backspace` menghapus seluruh kata dalam tampilan prompt dan jawaban teks bebas. Jendela menambahkan bilah pencarian mengambang di `Ctrl+F` dan merutekan tombol yang diketik ke terminal kecuali input teks lain memiliki keyboard.

`deepsand_core::deepseek_pricing` memiliki pemeriksaan host resmi DeepSeek dan jendela puncak hari kerja UTC; `get_deepseek_pricing` menyelesaikan kredensial proyek dengan cara yang sama seperti saat memulai, dan bagan header mengubah jendela tersebut menjadi waktu lokal. Penanda puncak dan pemformatan 12 jam ada di jendela, jadi tidak ada kredensial penyedia tambahan atau permintaan jaringan yang terlibat.

Pada Windows, `host_health.rs` membaca nomor build, peristiwa penutupan tak terduga baru-baru ini dan pemeriksaan bug terakhir. `deepsandctl doctor` mencetaknya, aplikasi mencatat peringatan saat startup dan menampilkan dialog peringatan non-pemblokiran di bawah build yang didukung Docker Desktop.

Lihat [Fitur desktop](./desktop) untuk mengetahui perilaku yang dihadapi operator.

## Izin

Sandbox dapat meminta akses lebih banyak, namun tidak dapat memberikannya. Permintaan izin ditulis ke spool; broker tuan rumah memvalidasinya dan menghentikan sementara container. Operator melihat permintaan tersebut dan memutuskan.

Menyetujui permintaan direktori akan membuat ulang kontainer dengan pengikatan pengikatan baru dan melanjutkan sesi. Penolakan adalah salah satu dari dua jawaban, dan modelnya diberitahu yang mana: **Jangan bertanya lagi** sudah final, sementara **Tidak sekarang** kali ini menolak dan mengatakan bahwa model mungkin akan bertanya lagi nanti. Penolakan terakhir disimpan di proyek dan dilaksanakan oleh tuan rumah: tidak ada mount yang dibuat untuk jalur atau apa pun di bawahnya, dan host yang ditolak menjadi aturan penolakan yang mencakup subdomainnya. Pemblokiran tercantum dalam Izin dan dapat dicabut di sana, karena keputusan tanpa jalan kembali adalah jebakan, bukan pilihan.

Permintaan untuk sesuatu yang sudah dimiliki sandbox ditolak dengan penjelasan. Tidak ada jalur persetujuan otomatis, karena persetujuan diam-diam merupakan persetujuan yang tidak pernah diberikan oleh operator.

DeepCode biasanya memberikan batas 60 detik pada setiap panggilan alat MCP. Prompt adalah percakapan, jadi patch runtime `runtime/bin/patch-deepcode-mcp-timeout.mjs` mengecualikan izin dan alat pratinjau dari batas itu; setiap panggilan MCP lainnya menyimpannya. Patch yang sama menghapus alat prompt tersebut dari `getTrailingPendingToolCallMessage`, jadi percakapan yang dilanjutkan menganggap panggilan cepat yang sebelumnya tidak terjawab sebagai panggilan terputus, bukan menjalankannya lagi. Bridge menunggu jawaban dalam panggilan yang sama, dan giliran yang terputus mengirimkan `notifications/cancelled`, yang menarik permintaan sehingga popup tidak dapat bertahan lebih lama dari gilirannya. `PENDING` dan `deepsand_check_request` tetap menjadi pengganti untuk jawaban yang terlambat dan untuk popup yang dipulihkan.

## Redaksi rahasia

`deepsand_core::redaction` membuat pencocokan nilai persis dari rahasia proyek, kunci model seluruh aplikasi, dan penggantian kunci proyek itu sendiri. Ini cocok dengan nilai mentah, formulir yang di-escape JSON dan formulir yang disandikan URL/formulirnya, yang terpanjang terlebih dahulu, dan mengabaikan nilai yang lebih pendek dari delapan karakter.

Tuan rumah menerapkannya ke file teks yang disalin ke kotak pasir. File yang sudah ada di ruang kerja tidak pernah ditulis ulang. `runtime/bin/patch-deepcode-redact-model.mjs` gambar membungkus OpenAI `fetch` DeepCode, membaca `deepsandRedactionNames` dari `settings.json` yang dihasilkan, dan hanya menulis ulang isi permintaan sebelum TLS. Header Otorisasi tidak disentuh, karena itulah yang mengautentikasi panggilan model.

Ini adalah pengurangan kecelakaan, bukan batasan. Ini tidak mencakup nilai yang diubah, nilai yang sangat pendek, file biner atau terkompresi, klien HTTP lain, atau penyedia yang telah melihat perubahan sebelumnya. `PENDING` dan penanganan izin tetap merupakan kontrol terpisah.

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

`plan --offline` mencetak `docker run` argv yang tepat tanpa memulai wadah, yang berguna untuk meninjau kebijakan yang diubah.

## Baca selengkapnya

- [Model keamanan penuh](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Catatan arsitektur](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Cara kerja kotak pasir](./security)
