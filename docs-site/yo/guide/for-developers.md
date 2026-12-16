---
title: Labẹ awọn Hood
description: Itumọ, ipinya, ṣiṣan igbanilaaye, netiwọki, ati awọn irinṣẹ laini aṣẹ lẹhin Deepsand.
---

# Labẹ awọn Hood

Oju-iwe yii wa fun awọn olupilẹṣẹ ti o fẹ apẹrẹ imọ-ẹrọ ti eto naa. Ti o ba n wa alaye itele, bẹrẹ pẹlu [Kini Deepsand?](./what-is-deepsand).

## Faaji

Deepsand jẹ ohun elo tabili tabili Tauri pẹlu awọn fẹlẹfẹlẹ akọkọ mẹta:

- **Ferese naa** jẹ wiwo SolidJS kan. O renders ipinle ati ki o rán intents; ko ṣe ipinnu eto imulo.
- **Layer Tauri** ṣafihan awọn aṣẹ tabili ati tumọ oju-ọna aṣẹ kanna si olupin HTTP loopback fun awọn alabara latọna jijin.
- **`deepsand-core`** ni awọn ofin. Ifọwọsi ipa-ọna, ero `docker run`, alagbata igbanilaaye, aṣoju egress, ile itaja aṣiri ti paroko, ati ile itaja ipinlẹ gbogbo wọn ngbe ibẹ.

Ohun elo tabili tabili ati awakọ laini aṣẹ `deepsandctl` lo mojuto kanna, nitorinaa wọn ko le ya sọtọ lori ipinnu aabo kan.

## Awọn awotẹlẹ aṣoju

Afara MCP ṣafihan awọn irinṣẹ ifihan meji nigbati ipo ipinnu iṣẹ akanṣe jẹ ki wọn ṣiṣẹ: `deepsand_present_html` fun oju-iwe aimi ati `deepsand_show_image` fun aworan kan tabi carousel kan. `deepsand_core::presentation` ni ẹnu-ọna laarin aṣoju ati window ti o ni anfani.

Module naa sọ HTML di mimọ, kọ iwe iframe ati CSP rẹ, ṣe ipinnu awọn ọna aworan inu `/workspace` tabi ẹbun kan, ṣayẹwo ọna kika aworan ati iwọn lapapọ, ati pe o jẹri idahun iṣe. Ferese ṣe HTML ni iframe apoti iyanrin ṣofo ati pe o ṣe awọn iṣe ni abinibi ni ita rẹ. Awọn irinṣẹ mejeeji gba awọn iṣakoso abinibi kanna: `actions` fun awọn bọtini ati awọn aaye ọrọ, ati `questions` bi kukuru fun asọye aṣayan kan tabi lẹsẹsẹ awọn ibeere. Idahun igbejade gbejade awọn iye titẹ eyikeyi, atọka aworan ti o yan ati kika fun carousel kan, ati pe o jẹ data fun awoṣe dipo ipinnu igbanilaaye.

Awọn irinṣẹ ifihan jẹ awọn agbara-ipinle-mẹta fun ise agbese (Iyipada / Ṣiṣẹ / Alaabo) ati pe kii ṣe apakan ti isinyi ibeere-aṣẹ. `Default` ṣe ipinnu nipasẹ awọn aṣiṣe agbaye ti aṣa ni akọkọ ati awọn aṣiṣe Deepsand ti a ṣe sinu keji; aiyipada ti a ṣe sinu ifihan aworan wa ni titan ati pe awọn awotẹlẹ HTML’ wa ni pipa. Ohun fojuhan ise agbese idahun AamiEye lori awọn mejeeji. Dinamọ ọkan tọju awọn alaabo agbara fun iṣẹ akanṣe ati dahun eyikeyi igbejade idaduro lẹsẹkẹsẹ.

## Ise agbese kan, eiyan kan

Ise agbese kọọkan gba eiyan Docker tirẹ ati iwọn didun ipinlẹ tirẹ. Ilana ise agbese ti wa ni gbigbe ni `/workspace`; miiran ogun ilana nilo fojuhan igbeowosile.

`policy::plan_run` kọ awọn pipe `docker run` argv ni ibi kan. Awọn taabu aṣayan iṣẹ-ṣiṣe fihan wipe gangan ètò, pẹlu awọn gbeko, awọn agbara, nẹtiwọki mode ati awọn ọna kika-nikan.

Epo naa ti ni ihamọ mọọmọ:

- Eto faili gbongbo jẹ kika-nikan, pẹlu iwọn tmpfs gbeko fun `/tmp` ati `/run`.
- Idahun spool ati iwe ilana ipinle ti wa ni agesin kika-nikan.
- Awọn ibọsẹ igba-akoko apoti jẹ kọ nipasẹ orukọ.
- Awọn agbara ti lọ silẹ ṣaaju ṣiṣe DeepCode, ati `no-new-privileges` ti ṣeto.
- Awọn ibọsẹ-akoko asiko eiyan ati awọn agbeko eewọ miiran kuna ni pipade kuku ju iṣelọpọ ero alailagbara kan jade.

## Laiṣiṣẹ, sun ati awọn ibeere imupadabọ

Idleness jẹ ipinnu orisun ni `deepsand_core::idle`, kii ṣe ọkan aabo. Iṣẹju marun ti o dakẹ daduro apoti naa; ọgbọn iṣẹju idakẹjẹ pẹlu gbogbo apoti iyanrin tẹlẹ ti da duro duro Docker Desktop. Ipele akọkọ nilo aago idakẹjẹ ti oniṣẹ ati ijabọ iṣẹ ṣiṣe ti a kọ nipasẹ `runtime/bin/patch-deepcode-activity.mjs`. Agbejade ti o wa ni isunmọ nlo RFC 3339 `created_at` ti ibeere naa bi aago rẹ nigbati oniṣẹ ba ti dakẹ, ati pe `note_popup_activity` tun aago yẹn ṣe lori itọka tabi awọn iṣẹlẹ bọtini inu agbejade kan. Sonu, ti ko duro tabi ẹri ti o nšišẹ tumọ si pe apoti iyanrin duro asitun.

Awọn ipa-ọna ifasilẹ kedere tun lo ẹrọ kanna. Pẹlu `AppSettings::stop_docker_on_quit` on — aiyipada — Jáwọ si Ojú-iṣẹ, awọn atẹ ká Quit, ati ki o kan gidi window sunmọ ìbéèrè kan Duro Docker Desktop; `shutdown_cleanup` nperare pe ibeere naa ni ẹẹkan, lẹhin igbati gbogbo igba ati ọmọ alainibaba ti lọ, o kọ nigbati iwadi naa kii ṣe Docker Desktop tabi akojo eiyan ko ṣofo, nitori `docker desktop stop` pari gbogbo eiyan lori ẹrọ naa. Ibeere naa jẹ asia dipo kio ijade kan, nitorinaa imudojuiwọn tun bẹrẹ ko ṣeto rẹ. Idaduro mẹdogun-aaya kan ni opin idaduro naa, ati ami `idle-docker-stopped` kanna ṣe ijabọ ifilọlẹ atẹle `idle_sleep` ati bẹrẹ Docker Desktop lori Run akọkọ.

Ṣaaju ki o to duro igba aiṣiṣẹ, `stop_broker` ko awọn ids ibeere ti a ko dahun si ọkọ ayọkẹlẹ ẹgbe `deferred-requests.json`-ogun nikan. Awọn faili ibeere duro ni spool. Lori tókàn Run awọn ti o kẹhin ibaraẹnisọrọ ti wa ni tun, awọn alagbata tun-kede kọọkan ìbéèrè pẹlu `deferred: true`, ati `deepsand_check_request` si maa wa awọn-odè. Idahun igarun ti a mu pada si awọn isinyi a tun ṣe; ni kete ti CLI ba wa ni kiakia ti ko nšišẹ, agbalejo naa fi silẹ bi iyipada olumulo titun kan. Ipe MCP ti daduro funrarẹ ko tun ṣe. Faili ìbéèrè ko le beere `deferred`, ati awọn sidecar ngbe ni ipinle liana, eyi ti sandbox ri kika-nikan.

Ijabọ iṣẹ naa tun gbe `turnBusy`, lọtọ lati `busy`: `busy` pẹlu awọn ilana isale, lakoko ti `turnBusy` yọkuro wọn. Atunse duro fun `turnBusy` lati ko (opin), nitorinaa olupin dev ti o fi silẹ ṣiṣiṣẹ ko da idahun ti isinyi duro, ati pe ṣiṣiṣẹ gidi kan n duro de kuku ju asise fun laišišẹ. `spawn_session` samisi eyikeyi ibeere ti o wa tẹlẹ ninu spool bi a ti da duro ṣaaju CLI tuntun wa, nitorinaa jamba ti ko ṣiṣẹ `stop_broker` tun n funni ni idahun oniṣẹ bi atunṣe.

## Ibẹrẹ, tẹsiwaju-laifọwọyi ati mimọ eiyan

Boya iṣẹ akanṣe kan bẹrẹ lori ifilọlẹ (`auto_resume_on_launch` / fun iṣẹ akanṣe `resume_on_launch`) ati boya ibẹrẹ kan tẹsiwaju ibaraẹnisọrọ rẹ (`auto_continue_on_start`, lori aiyipada, pẹlu ifasilẹ fun iṣẹ akanṣe) jẹ awọn ipinnu lọtọ. Nigba ti `--last` ti lo, awọn ibere ona Say DeepCode ká `sessions-index.json` lati ipinle iwọn didun nipasẹ `Docker::volume_session_index` (a kika-nikan `/bin/cat` throwaway eiyan), yan awọn Akọsilẹ pẹlu awọn ti o tobi `updateTime` ati ki o kan `deepsand_core::deepcode_state::status_allows_auto_continue`. Nikan `processing`, `pending`, `interrupted` ati `failed` gba `/continue`; `completed` ati awọn ipinlẹ nduro onišẹ ko ṣe, ati pe atọka ti a ko le ka ti fo kuku ju lafaimo. Idahun igarun ti o mu pada tabi igarun ti o nduro si tun bori lori itọsi sintetiki.

Apoti nu ti wa ni serialized lodi si awọn ibere. Ibẹrẹ afọmọ orukan ati awọn igbafẹfẹ igbakọọkan nigba ti `AppState::any_starting()` di `begin_start` mu, ati awọn mejeeji mu `AppState::cleanup_gate` ṣaaju ki o to tun-ṣayẹwo; ona ibere di ti ibode ni ayika `check_host_sharing`. Yiyọ apo-ipamọ ti a fi dipọ kuro lakoko ti iwadii pinpin n ṣiṣẹ `docker create` + `docker cp` le gbe Layer pinpin faili Docker Desktop, ati pe akoko iwadii yoo fi eiyan stale miiran silẹ fun ifilọlẹ atẹle. `Docker::remove_container` pada boya apo eiyan ti lọ nitootọ, ati yiyọ kuro ti o kuna duro ni gbigba dipo lilo idọti fun eiyan kan.

## Awọn asomọ, ilera agbalejo ati igbewọle ebute

`attachments::dropped_file_dir` jẹ ofin ẹyọkan fun ibiti a ti daakọ faili ti o lọ silẹ: awọn faili kekere lọ si `/tmp/deepsand-incoming` ti Ramu ti o ṣe afẹyinti, lakoko ti awọn faili loke `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) lọ si `/home/deepcode/.deepcode/attachments` ni iwọn ipo itẹramọṣẹ nitorina ikojọpọ nla ko le mu iranti eiyan kuro. Awọn faili ti o wa ni tabi ju 128 MiB pada fun idaniloju ni akọkọ, ati pe iṣẹ-ṣiṣe ita-ita ati ikilọ faili-nla ti wa ni idapo sinu ibaraẹnisọrọ kan. Awọn ikojọpọ sinu igarun ti o da duro yo apoti naa fun ẹda agbalejo nikan; Awọn baiti ti o lẹẹmọ tabi ti o yan ni a fi parẹ ni 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` n tọju ilana itọka ti a ko firanṣẹ ni awọn atunwo kọja lilọ kiri itan ati sọ asọye xterm's títúnṣe Awọn ilana Parẹ ki `Ctrl+Delete` ati `Ctrl+Backspace` pa gbogbo awọn ọrọ rẹ. Ferese naa ṣafikun ọpa wiwa lilefoofo lori `Ctrl+F` ati awọn ipa-ọna ti a tẹ awọn bọtini si ebute ayafi ti titẹ ọrọ miiran ba ni keyboard.

Lori Windows, `host_health.rs` ka nọmba kikọ, awọn iṣẹlẹ tiipa airotẹlẹ aipẹ ati ayẹwo bugcheck to kẹhin. `deepsandctl doctor` ṣe atẹjade wọn, ohun elo naa ṣe igbasilẹ awọn ikilọ ni ibẹrẹ ati ṣafihan ifọrọwerọ ikilọ ti kii ṣe idilọwọ ni isalẹ itumọ atilẹyin Docker Desktop.

Wo [Awọn ẹya ara ẹrọ tabili](./desktop) fun iwa ti nkọju si oniṣẹ.

## Awọn igbanilaaye

Apoti iyanrin le beere fun iraye si diẹ sii, ṣugbọn ko le fun ni. A fun igbanilaaye ìbéèrè ti kọ si a spool; alagbata ile-iṣẹ fọwọsi rẹ ati da duro eiyan naa. Oniṣẹ n wo ibeere naa o pinnu.

Gbigba ibeere itọsọna kan tun ṣe eiyan naa pẹlu oke dipọ tuntun ati tun bẹrẹ igba naa. A aigba jẹ ọkan ninu awọn meji idahun, ati awọn awoṣe ti wa ni so fun eyi ti: **Maṣe beere lẹẹkansi** ni ik, nigba ti **Ko bayi** kọ akoko yi o si wi pe awọn awoṣe le beere lẹẹkansi nigbamii. Ijẹkẹlẹ ikẹhin ti wa ni ipamọ lori iṣẹ akanṣe ati fi agbara mu nipasẹ agbalejo: ko si oke ti a ṣẹda lailai fun ọna tabi ohunkohun labẹ rẹ, ati pe agbalejo ti a kọ di ofin sẹ ti o bo awọn subdomains rẹ. Awọn ohun amorindun ti wa ni atokọ ni Awọn igbanilaaye ati pe o le gbe soke nibẹ, nitori ipinnu ti ko si ọna pada jẹ ẹgẹ ju yiyan lọ.

Ibere ​​fun nkan ti apoti iyanrin ti ni tẹlẹ ni a kọ pẹlu alaye kan. Ko si ipa-ọna alafọwọsi aifọwọyi, nitori ifọwọsi ipalọlọ yoo jẹ ifọwọsi oniṣẹ ẹrọ ko funni.

DeepCode deede fi opin si iṣẹju-aaya 60 lori gbogbo ipe irinṣẹ MCP. Itọkasi jẹ ibaraẹnisọrọ kan, nitorinaa patch asiko-akoko `runtime/bin/patch-deepcode-mcp-timeout.mjs` yọkuro igbanilaaye ati awọn irinṣẹ awotẹlẹ lati opin yẹn; gbogbo ipe MCP miiran ntọju o. Afara naa nduro fun idahun ni ipe kanna, ati iyipada ti o da duro firanṣẹ `notifications/cancelled`, eyiti o yọ ibeere naa kuro ki igarun ko le yọkuro akoko rẹ. `PENDING` ati `deepsand_check_request` wa idapada fun idahun pẹ ati fun awọn agbejade ti a mu pada.

## Iyipada ikoko

`deepsand_core::redaction` ṣe agbero iye-ibaramu deede lati awọn aṣiri iṣẹ akanṣe, bọtini awoṣe jakejado app ati ifasilẹ bọtini tirẹ ti iṣẹ akanṣe. O baamu iye aise, fọọmu ti o salọ JSON rẹ ati URL/awọn fọọmu ti a fi sii fọọmu, ti o gunjulo ni akọkọ, o si kọju awọn iye kuru ju awọn kikọ mẹjọ lọ.

Agbalejo naa lo si awọn faili ọrọ ti o daakọ sinu apoti iyanrin. Awọn faili ti o wa tẹlẹ ninu aaye iṣẹ ko ni tunkọ rara. Aworan naa `runtime/bin/patch-deepcode-redact-model.mjs` murasilẹ DeepCode's OpenAI `fetch`, ka `deepsandRedactionNames` lati inu `settings.json` ti ipilẹṣẹ, o si tun tunkọ ara ibeere nikan ṣaaju TLS. Akọsori Aṣẹ ko ni ọwọ, nitori pe o jẹ ohun ti o jẹri ipe awoṣe naa.

Eyi jẹ idinku ijamba, kii ṣe aala. Ko bo awọn iye ti a yipada, awọn iye kukuru pupọ, alakomeji tabi awọn faili fisinuirindigbindigbin, alabara HTTP miiran, tabi olupese ti o ti rii iyipada iṣaaju tẹlẹ. `PENDING` ati mimu igbanilaaye wa awọn idari lọtọ.

## Nẹtiwọki

Ilana nẹtiwọki ni awọn ọna mẹrin:

| Ipo | Iwa |
| --- | --- |
| `none` | Nikan aaye ipari awoṣe nipasẹ aṣoju egress Deepsand. |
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

`plan --offline` tẹjade gangan `docker run` argv lai bẹrẹ eiyan kan, eyiti o wulo fun atunyẹwo eto imulo ti o yipada.

## Ka siwaju

- [Awọn ni kikun aabo awoṣe](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Awọn akọsilẹ faaji](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Bawo ni apoti iyanrin ṣe n ṣiṣẹ](./security)
