---
title: Labẹ awọn Hood
description: Iṣagbekalẹ, ipinya, ṣiṣan igbanilaaye, netiwọki, ati awọn irinṣẹ laini aṣẹ lẹhin Deepsand.
---

# Labẹ awọn Hood

Oju-iwe yii wa fun awọn olupilẹṣẹ ti o fẹ apẹrẹ imọ-ẹrọ ti eto naa. Ti o ba n wa alaye itele, bẹrẹ pẹlu [Kini Deepsand?](./what-is-deepsand).

## Faaji

Deepsand jẹ ohun elo tabili tabili Tauri kan pẹlu awọn fẹlẹfẹlẹ akọkọ mẹta:

- **Ferese naa** ni wiwo SolidJS kan. O renders ipinle ati ki o rán intents; ko ṣe ipinnu eto imulo.
- **Layer Tauri** ṣafihan awọn aṣẹ tabili ati tumọ oju-ọna aṣẹ kanna si olupin HTTP loopback fun awọn alabara latọna jijin.
- **`deepsand-core`** ni o ni awọn ofin. Ifọwọsi ipa-ọna, ero `docker run`, alagbata igbanilaaye, aṣoju egress, ile itaja aṣiri ti paroko, ati ile itaja ipinlẹ gbogbo wọn ngbe nibẹ.

Ohun elo tabili tabili ati awakọ laini aṣẹ `deepsandctl` lo mojuto kanna, nitorinaa wọn ko le ya sọtọ lori ipinnu aabo kan.

## Awọn awotẹlẹ aṣoju

Awọn MCP Afara ṣafihan awọn irinṣẹ ifihan meji nigbati ipo ipinnu iṣẹ akanṣe naa fun wọn laaye: `deepsand_present_html` fun oju-iwe aimi ati `deepsand_show_image` fun aworan kan tabi carousel kan. `deepsand_core::presentation` ni ẹnu-ọna laarin aṣoju ati window ti o ni anfani.

Module naa sọ HTML di mimọ, kọ iwe iframe ati CSP rẹ, ṣe ipinnu awọn ọna aworan inu `/workspace` tabi ẹbun kan, ṣayẹwo ọna kika aworan ati iwọn lapapọ, ati ki o validates idahun igbese. Ferese ṣe HTML ni iframe apoti iyanrin ṣofo ati pe o ṣe awọn iṣe ni abinibi ni ita rẹ. Awọn irinṣẹ mejeeji gba awọn iṣakoso abinibi kanna: `actions` fun awọn bọtini ati awọn aaye ọrọ, ati `questions` bi kukuru fun asọye iyan kan tabi awọn ibeere lẹsẹsẹ. Idahun igbejade kan gbe awọn iye titẹ eyikeyi, atọka aworan ti o yan ati kika fun carousel kan, ati pe o jẹ data fun awoṣe dipo ipinnu igbanilaaye.

Awọn irinṣẹ ifihan jẹ awọn agbara-ipinle-mẹta fun ise agbese (Iyipada / Ṣiṣẹ / Alaabo) ati pe kii ṣe apakan ti isinyi ibeere-aṣẹ. `Default` ṣe ipinnu nipasẹ awọn aseku agbaye aṣa akọkọ ati Deepsand's-itumọ ti ni keji; aiyipada ti a ṣe sinu ifihan aworan wa ni titan ati pe awọn awotẹlẹ HTML’ wa ni pipa. Ohun fojuhan ise agbese idahun AamiEye lori awọn mejeeji. Dinamọ ọkan tọju alaabo agbara fun iṣẹ akanṣe ati dahun eyikeyi igbejade idaduro lẹsẹkẹsẹ.

`deepsand_show_image` tun gba `task_review: { task_id }` fun iṣẹ ṣiṣe ti nṣiṣe lọwọ. Olufọwọsi ariyanjiyan gba nikan `task_id`; awọn aami, awọn awọ, awọn aaye abajade, awọn asia ifọwọsi ati awọn iṣe bọtini lẹgbẹẹ rẹ ko kọ. Ferese n pese awọn bọtini ipari ti o ni ile-iṣẹ ti o wa titi, ati `validate_answer_with_task_review` nilo abajade ti agbalejo ti a fi ranṣẹ (`complete` tabi `not_complete`) lakoko ti o kọ id iṣẹ ti o pese oluranlowo. Olugbalejo naa lo ipinnu nipasẹ `complete_task` tabi `decline_task`, atunkọ aworan iṣẹ-ṣiṣe ati pada `task_review: { task_id, outcome }` si afara.

## Awọn iṣẹ-ṣiṣe, awọn aṣoju ati eto imulo ipari

Awọn iṣẹ akanṣe n gbe ni `crates/deepsand-core/src/tasks.rs` bi aropin `Project::tasks` atokọ pẹlu awọn ipinlẹ mẹrin ti o duro (`pending`, `submitted`, `waiting`, `done`) ati awọn aaye afikun fun nini, esi, fo ipinle, asomọ ati ipari danu. Afara MCP ṣe afihan isinyin nipasẹ `deepsand_tasks_list`, `deepsand_task_claim`, `deepsand_task_add`, `deepsand_task_complete`, `deepsand_task_skip`, `deepsand_task_ask` ati `deepsand_suggest_tasks`. Awọn irinṣẹ iṣẹ-ṣiṣe iyipada ṣe atẹjade faili iṣe labẹ `requests/tasks/`; oluṣọ alagbata jẹ ẹtọ rẹ, lo nipasẹ `Store::apply_task_action`, tun kọ `state/tasks.json` o si kọ abajade labẹ `responses/tasks/`. Iwọnyi jẹ awọn iṣẹ data: wọn ko ṣii ajọṣọrọ igbanilaaye rara, ma ṣe di apoti iyanrin ko si di igbanilaaye.

Ifọwọsi ipari jẹ ofin oniṣẹ ẹrọ pẹlu aiyipada agbaye (`AppSettings::task_completion_policy`, aiyipada `silent`) ati iyan fun iṣẹ-ṣiṣe kan danu (`TaskItem::completion_policy`, `None` jogún). `Store::apply_task_action` koja agbaye aiyipada sinu `tasks::apply_action`, eyi ti o kọ apoti iyanrin `deepsand_task_complete` nigbati eto imulo ti o munadoko jẹ `image-approval` ti o si tọka awoṣe ni `deepsand_show_image` pẹlu `task_review`. Flag `review_declined` ṣe idiwọ ipari lẹhin ipinnu **Samisi iṣẹ ko pari** titi atunyẹwo nigbamii yoo fọwọsi. Iṣe **Samisi ti ṣe** oniṣẹ ti ara rẹ ati awọn bọtini atunyẹwo iṣẹ-ṣiṣe fori eto imulo aṣoju nitori wọn jẹ awọn iṣe agbalejo. `TaskSnapshot` n gbe `default_completion_policy` pẹlu ifasilẹ iṣẹ-ṣiṣe kọọkan ki afara le fi ofin to munadoko han; yiyipada eto agbaye ṣe atunṣiṣẹpọ gbogbo aworan ise agbese.

DeepCode 0.8 nṣiṣẹ subagents bi awọn akoko inu kanna CLI ilana. `runtime/bin/patch-deepcode-agents.mjs` ṣe atẹjade igi aṣoju ati awọn kikọ sii iwe afọwọkọ aipẹ di opin si `requests/activity/agents.json` ati `requests/activity/feeds/<sessionId>.json`; agbalejo naa fọwọsi wọn bi data apoti iyanrin ti a ko gbẹkẹle. Taabu **Awọn aṣoju** ṣe igi naa ati awọn ifunni kika-nikan ati kọ ibeere idojukọ si apoti-ika-nikan `state/agents/focus.json`, eyiti CLI's oluṣọ idojukọ ifẹsẹmulẹ lodi si igi laaye. Awọn aṣoju taabu ati taabu Terminal pin ọkan CLI igba ati PTY kan; fojusi kan ti o yatọ subagent yipada wiwo kuku ju ti o bere a keji oluranlowo.

## Irisi ati ohun

Akori ati awọn eto ohun jẹ aropo `AppSettings` aaye pẹlu awọn aiyipada ti o tọju akori Midnight tabi ipalọlọ. Awọn akori jẹ CSS-window nikan ati awọn fẹlẹfẹlẹ kanfasi: Frutiger Aero nyoju, kanfasi T-Rex Runner ati aaye Vaporwave jẹ ohun ọṣọ, le jẹ alaabo pẹlu išipopada akori, ati pe ko ni ipa lori apoti iyanrin, awọn oke, eto imulo nẹtiwọki tabi yiyan irinṣẹ. T-Rex kanfasi naa jẹ ara rẹ si awọn piksẹli odidi ẹrọ lati grid CSS-pixel 4 ati mu awọn asẹ ẹhin duro lori agbekọja ebute ki awọn egbegbe sprite duro didasilẹ ni ida Windows igbelowọn ifihan. Awọn ipa didun ohun ni a mu ṣiṣẹ nipasẹ window lati awọn tito ti a ṣe sinu tabi ohun ti a gbejade ti a fipamọ sinu ilana data Deepsand; wọn jẹ awọn ayanfẹ ifitonileti ati pe ko kọja aala apoti iyanrin.

## Ise agbese kan, eiyan kan

Kọọkan ise agbese n ni awọn oniwe-ara Docker eiyan ati awọn oniwe-ara ipinle iwọn didun. Ilana ise agbese ti wa ni gbigbe ni `/workspace`; miiran ogun ilana nilo fojuhan igbeowosile.

`policy::plan_run` kọ awọn pipe `docker run` argv ni ibi kan. Awọn taabu aṣayan iṣẹ-ṣiṣe fihan wipe gangan ètò, pẹlu awọn gbeko, awọn agbara, nẹtiwọki mode ati kika-nikan ona.

Epo naa ti ni ihamọ mọọmọ:

- Eto faili gbongbo jẹ kika-nikan, pẹlu iwọn tmpfs gbeko fun `/tmp` ati `/run`.
- Idahun spool ati iwe ilana ipinlẹ ti wa ni gbigbe kika-nikan.
- Awọn ibọsẹ igba-akoko apoti jẹ kọ nipasẹ orukọ.
- Awọn agbara ti lọ silẹ ṣaaju ṣiṣe DeepCode, ati `no-new-privileges` ti ṣeto.
- Awọn ibọsẹ-akoko asiko apoti ati awọn agbeko eewọ miiran kuna ni pipade kuku ju iṣelọpọ ero alailagbara kan jade.

## Laiṣiṣẹ, sun ati awọn ibeere imupadabọ

Aiṣiṣẹ jẹ ipinnu orisun ni `deepsand_core::idle`, kii ṣe ọkan aabo. Iṣẹju marun ti o dakẹ daduro apoti naa; ọgbọn iṣẹju idakẹjẹ pẹlu gbogbo apoti iyanrin ti da duro duro Docker Desktop. Ipele akọkọ nilo aago idakẹjẹ ti oniṣẹ ati ijabọ iṣẹ ṣiṣe ti a kọ nipasẹ `runtime/bin/patch-deepcode-activity.mjs`. Agbejade ti o wa ni isunmọ nlo RFC 3339 `created_at` ti ibeere ti ara rẹ bi aago rẹ nigbati oniṣẹ ba ti dakẹ, ati `note_popup_activity` tun ṣeto aago lori itọka tabi awọn iṣẹlẹ bọtini inu igarun kan. Sonu, ti ko duro tabi ẹri ti o nšišẹ tumọ si pe apoti iyanrin duro asitun.

Awọn ipa-ọna ifasilẹ kedere tun lo ẹrọ kanna. Pẹlu `AppSettings::stop_docker_on_quit` lori - aiyipada - Jáwọ si Ojú-iṣẹ, Atẹ naa ti jade, ati ki o kan gidi window pa ìbéèrè a Docker Desktop Duro; `shutdown_cleanup` beere ibeere yẹn lẹẹkan, lẹhin igbati gbogbo igba ati alainibaba ti lọ, o si kọ nigbati iwadii ko ba jẹ Docker Desktop tabi akojo akojo apoti ko ṣofo, nitori `docker desktop stop` pari gbogbo eiyan lori ẹrọ. Ibeere naa jẹ asia dipo kio ijade kan, nitorinaa imudojuiwọn tun bẹrẹ ko ṣeto rẹ. Idaduro iṣẹju-aaya meedogun kan de iduro naa, ati awọn kanna `idle-docker-stopped` asami mu ki awọn nigbamii ti ifilole Iroyin `idle_sleep` ati bẹrẹ Docker Desktop lori akọkọ Run.

Ṣaaju ki o to duro ni igba aiṣiṣẹ, `stop_broker` kọ awọn ids ibeere ti ko dahun si agbalejo-nikan `deferred-requests.json` sidecar. Awọn faili ibeere duro ni spool. Lori Ṣiṣe atẹle ibaraẹnisọrọ ti o kẹhin yoo tun bẹrẹ, alagbata naa tun kede ibeere kọọkan pẹlu `deferred: true`, ati `deepsand_check_request` si maa wa alakojo. Idahun igarun ti o mu pada awọn isinyi fun atunwi; ni kete ti awọn CLI wa ni kiakia ti ko nšišẹ, agbalejo fi silẹ bi olumulo titun titan. Ipe MCP ti daduro funrarẹ ko tun ṣe. Faili ìbéèrè ko le beere `deferred`, ati awọn sidecar ngbe ni ipinle liana, eyi ti awọn sandbox ri kika-nikan.

Ijabọ iṣẹ ṣiṣe tun gbe `turnBusy`, yatọ si `busy`: `busy` pẹlu awọn ilana isale, nigba ti `turnBusy` yọ wọn kuro, ati `promptReady`, eyiti o jẹ otitọ nikan ni kete ti igba ti o tun pada ti pari ikojọpọ ati titẹ sii kiakia jẹ dada ti nṣiṣe lọwọ. Atunṣe nduro fun `turnBusy` lati ko ati fun `promptReady` (ti o ni opin), nitorinaa olupin dev ti o wa ni ṣiṣiṣẹ ko da idahun ti isinyi duro ati pe TUI ti o kojọpọ idaji tabi fọọmu ibeere abinibi ko ṣe aṣiṣe fun itusilẹ titan. `spawn_session` ṣe samisi eyikeyi ibeere ti o wa tẹlẹ ninu spool bi a ti da duro ṣaaju ki tuntun CLI wa, nitorina jamba ti ko ṣiṣe `stop_broker` tun n pese idahun oniṣẹ gẹgẹbi atunwi. The MCP patch timeout tun ṣe asẹ Deepsand awọn ipe ohun elo itọsẹ jade ti DeepCode's itọpa isunmọtosi ni ibẹrẹ, nitorina atunṣe atunṣe naa ko tun ṣe ati tun ṣii lẹhin ti oniṣẹ ẹrọ ba dahun.

## Ibẹrẹ, tẹsiwaju-laifọwọyi ati mimọ eiyan

Boya iṣẹ akanṣe kan bẹrẹ lori ifilọlẹ (`auto_resume_on_launch` / fun iṣẹ akanṣe `resume_on_launch`) ati boya ibẹrẹ kan tẹsiwaju ibaraẹnisọrọ rẹ (`auto_continue_on_start`, lori nipasẹ aiyipada, pẹlu ifasilẹ awọn iṣẹ akanṣe) jẹ awọn ipinnu lọtọ. Nigbati `--last` ba lo, ona ibere ka DeepCodes `sessions-index.json` lati iwọn didun ipinle nipasẹ `Docker::volume_session_index` (ka-nikan `/bin/cat` apo idalẹnu), yan titẹsi pẹlu awọn ti o tobi julọ `updateTime` ati ki o waye `deepsand_core::deepcode_state::auto_continue_skip`. Nikan `processing`, `pending` ati `failed` gba `/continue`; `completed`, `interrupted` ati awọn ipinlẹ nduro oniṣẹ ko ṣe, ati awọn ẹya unreadable Ìwé skips kuku ju lafaimo. Idahun igarun ti o mu pada, ibeere ti o wa ninu spool, tabi ami ami `manual-stop.json` (ti a ṣeto nipasẹ Ctrl+T, Esc, Duro, tabi fopin si itọsi GUI) tun fo itọsi sintetiki naa. Idahun imupadabọsipo tabi idahun agbejade jẹ silẹ ni ẹẹkan `promptReady` awọn ijabọ igbewọle kiakia ti ṣetan, pẹlu ọrọ naa ati Tẹ sii ti a firanṣẹ lọtọ ati tun gbiyanju ti o ni opin ti CLI ba ṣajọpọ wọn.

Apoti nu ti wa ni serialized lodi si awọn ibere. Ipilẹṣẹ afọmọ orukan ati fo akoko igbakọọkan nigba ti `AppState::any_starting()` di `begin_start`, ati pe awọn mejeeji gba `AppState::cleanup_gate` ṣaaju atunwo; Ona ibere naa di ibode naa ni ayika `check_host_sharing`. Yiyọ a dipọ-agesin eiyan nigba ti pinpin ṣiṣe awọn `docker create` + `docker cp` le ge Docker DesktopLayer pinpin faili, ati akoko ti iwadii yoo fi apoti miiran ti o duro fun ifilọlẹ atẹle. `Docker::remove_container` pada boya awọn eiyan ti wa ni kosi lọ, ati ki o kan ti kuna yiyọ duro awọn ìgbálẹ dipo ti a na kan ìjánu fun eiyan.

## Awọn asomọ, ilera agbalejo ati igbewọle ebute

`attachments::dropped_file_dir` ni ofin kanṣoṣo fun ibiti a ti daakọ faili ti o lọ silẹ: awọn faili kekere lọ si Ramu-ti o ṣe afẹyinti `/tmp/deepsand-incoming`, nigba ti awọn faili loke `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) lọ si `/home/deepcode/.deepcode/attachments` ni iwọn didun ipo ti o tẹsiwaju nitori naa ikojọpọ nla ko le mu iranti eiyan kuro. Awọn faili ti o wa ni tabi ju 128 MiB pada fun idaniloju ni akọkọ, ati pe iṣẹ-ṣiṣe ita-ita ati ikilọ faili-nla ti wa ni idapo sinu ibaraẹnisọrọ kan. Awọn ikojọpọ sinu igarun ti o da duro yo apoti naa fun ẹda agbalejo nikan; Awọn baiti ti o lẹẹmọ tabi ti o yan ni a fi parẹ ni 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` n tọju ilana itọka ti a ko firanṣẹ ni awọn atunwo kọja lilọ kiri itan ati ṣe itupalẹ awọn ilana piparẹ xterm ti yipada ki `Ctrl+Delete` ati `Ctrl+Backspace` pa gbogbo awọn ọrọ rẹ ni kiakia ati wiwo idahun ọrọ ọfẹ. Ferese naa ṣafikun ọpa wiwa lilefoofo loju `Ctrl+F` ati awọn ipa-ọna ti a tẹ awọn bọtini si ebute ayafi ti igbewọle ọrọ miiran ni keyboard.

`deepsand_core::deepseek_pricing` ti o ni DeepSeek ká osise ogun ayẹwo ati awọn oniwe-UTC weekday tente windows; `get_deepseek_pricing` pinnu awọn iwe-ẹri iṣẹ akanṣe ni ọna kanna ti ibẹrẹ kan ṣe, ati chart akọsori ṣe iyipada awọn window wọnyẹn si akoko agbegbe. Aami ti o ga julọ ati ọna kika wakati 12 n gbe ni window, nitorinaa ko si iwe eri olupese afikun tabi ibeere nẹtiwọọki kan.

Lori Windows, `host_health.rs` ka nọmba kikọ, aipẹ airotẹlẹ-tiipa iṣẹlẹ ati awọn ti o kẹhin bugcheck. `deepsandctl doctor` tẹ wọn jade, ìṣàfilọ́lẹ̀ náà ṣàkọsílẹ̀ àwọn ìkìlọ̀ ní ìbẹ̀rẹ̀, ó sì ṣàfihàn ìbánisọ̀rọ̀ ìkìlọ̀ tí kò ní ìdènà nísàlẹ̀ Docker Desktop's ni atilẹyin Kọ.

Wo [Awọn ẹya ara ẹrọ tabili](./desktop) fun iwa ti nkọju si oniṣẹ.

## Awọn igbanilaaye

Apoti iyanrin le beere fun iraye si diẹ sii, ṣugbọn ko le fun ni. A fun igbanilaaye ìbéèrè ti kọ si a spool; alagbata agbalejo fọwọsi rẹ ati da duro eiyan naa. Oniṣẹ n wo ibeere naa o pinnu.

Gbigba ibeere itọsọna kan tun ṣe eiyan naa pẹlu oke dipọ tuntun ati tun bẹrẹ igba naa. Kiko jẹ ọkan ninu awọn idahun meji, ati awọn awoṣe ti wa ni so fun eyi ti: **Maṣe beere lẹẹkansi** ni ipari, nigba ti **Ko bayi** kọ akoko yii o sọ pe awoṣe le beere lẹẹkansi nigbamii. Kiko ikẹhin ti wa ni ipamọ lori iṣẹ akanṣe ati fi agbara mu nipasẹ agbalejo: Ko si oke ti a ṣẹda fun ọna tabi ohunkohun labẹ rẹ, ati ki o kan kọ ogun di a sẹ ofin ibora ti awọn oniwe-subdomains. Awọn ohun amorindun ti wa ni atokọ ni Awọn igbanilaaye ati pe o le gbe soke nibẹ, nitori ipinnu ti ko si ọna pada jẹ ẹgẹ ju yiyan lọ.

Ibere fun nkan ti apoti iyanrin ti ni tẹlẹ ni a kọ pẹlu alaye kan. Ko si ipa-ọna alafọwọsi aifọwọyi, nitori ifọwọsi ipalọlọ yoo jẹ ifọwọsi oniṣẹ ẹrọ ko funni.

DeepCode deede fi opin si 60-aaya lori gbogbo MCP ipe irinṣẹ. Ibanujẹ jẹ ibaraẹnisọrọ, nitorina patch asiko asiko `runtime/bin/patch-deepcode-mcp-timeout.mjs` yọkuro igbanilaaye ati awọn irinṣẹ awotẹlẹ lati opin yẹn; gbogbo miiran MCP ipe ntọju o. Patch kanna yọkuro awọn irinṣẹ to tọ wọnyẹn lati `getTrailingPendingToolCallMessage`, nitorina ibaraẹnisọrọ tun ṣe itọju ipe kiakia ti a ko dahun tẹlẹ bi idilọwọ dipo ṣiṣiṣẹ rẹ lẹẹkansi. Afara naa nduro fun idahun ni ipe kanna, ati iyipada ti o da duro yoo firanṣẹ `notifications/cancelled`, eyiti o yọ ibeere naa kuro ki igarun ko ba le pẹ to akoko rẹ. `PENDING` ati `deepsand_check_request` jẹ ipadabọ fun idahun pẹ ati fun awọn agbejade ti o mu pada.

## Iyipada ikoko

`deepsand_core::redaction` ṣe agbero iye-ibaramu deede lati awọn aṣiri iṣẹ akanṣe, bọtini awoṣe jakejado app ati ifasilẹ bọtini iṣẹ akanṣe tirẹ. O baamu iye aise, fọọmu ti o salọ JSON-fọọmu rẹ ati URL/fọọmu ti a fi sinu koodu, ti o gunjulo ni akọkọ, o si kọju awọn iye kuru ju awọn kikọ mẹjọ lọ.

Agbalejo naa lo si awọn faili ọrọ ti o daakọ sinu apoti iyanrin. Awọn faili ti o wa tẹlẹ ninu aaye iṣẹ ko ni tunkọ rara. Aworan naa `runtime/bin/patch-deepcode-redact-model.mjs` murasilẹ DeepCodeOpenAI `fetch`, ka `deepsandRedactionNames` lati ipilẹṣẹ `settings.json`, ati atunkọ nikan ara ibeere ṣaaju TLS. Akọsori Aṣẹ ko ni ọwọ, nitori pe o jẹ ohun ti o jẹri ipe awoṣe naa.

Eyi jẹ idinku ijamba, kii ṣe aala. Ko bo awọn iye ti a yipada, awọn iye kukuru pupọ, alakomeji tabi awọn faili fisinuirindigbindigbin, alabara HTTP miiran, tabi olupese ti o ti rii iyipada iṣaaju tẹlẹ. `PENDING` ati mimu igbanilaaye wa awọn idari lọtọ.

## Nẹtiwọki

Ilana nẹtiwọki ni awọn ọna mẹrin:

| Ipo | Iwa |
| --- | --- |
| `none` | Ojuami ipari awoṣe nikan nipasẹ aṣoju egress Deepsand. |
| `allowlisted` | Ojuami ipari awoṣe, aṣoju, ati awọn ogun ti a npè ni, awọn adirẹsi ati awọn ebute oko oju omi. |
| `internet` | Wiwọle Intanẹẹti, pẹlu agbegbe ati awọn sakani ikọkọ ti dina mọ inu eiyan naa. |
| `full` | Wiwọle Ayelujara laisi bulọki-nẹtiwọọki agbegbe. |

Titẹwọle orukọ olupin ni ipinnu nipasẹ aṣoju, eyiti o kọ ikọkọ, loopback, ọna asopọ-agbegbe ati awọn abajade ti a fi pamọ. Titẹ sii adirẹsi kan ni ipa taara nipasẹ apo eiyan, eyiti o jẹ ki alabara data data tabi eto miiran ti kii ṣe HTTP sopọ. A ti a npè ni ibudo ti wa ni atejade lori ogun loopback nikan.

## Asiri ati awọn imudojuiwọn

Awọn aṣiri ti wa ni fifi ẹnọ kọ nkan ni isinmi pẹlu bọtini ti o waye nipasẹ ibi ipamọ ẹrọ ẹrọ. Wọn ti kọja si apo eiyan nipasẹ faili ayika, kii ṣe bi iye laini aṣẹ, ati pe wọn jẹ itasi nikan nigbati apoti iyanrin ba bẹrẹ.

Itusilẹ kọ ṣe idaniloju awọn imudojuiwọn fowo si ṣaaju fifi wọn sii. Bọtini ibuwọlu ko ni ipamọ rara si ibi ipamọ.

## Laini aṣẹ

`deepsandctl` n pese oju ti ko ni ori:

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` ṣe atẹjade gangan `docker run` argv laisi bẹrẹ eiyan kan, eyi ti o wulo fun atunyẹwo eto imulo ti o yipada.

## Ka siwaju

- [Awọn ni kikun aabo awoṣe](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Awọn akọsilẹ faaji](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Bawo ni apoti iyanrin ṣe n ṣiṣẹ](./security)
