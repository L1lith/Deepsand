---
title: Chini ya kofia
description: Usanifu, kutengwa, mtiririko wa ruhusa, mtandao, na zana za mstari wa amri nyuma ya Deepsand.
---

# Chini ya kofia

Ukurasa huu ni wa wasanidi programu ambao wanataka umbo la kiufundi la mfumo. Ikiwa unatafuta maelezo ya lugha rahisi, anza na [Deepsand ni nini?](./what-is-deepsand).

## Usanifu

Deepsand ni programu ya eneo-kazi ya Tauri iliyo na tabaka tatu kuu:

- **Dirisha** ni kiolesura cha SolidJS. Inatoa hali na kutuma dhamira; haiamui sera.
- **Safu ya Tauri** hufichua amri za eneo-kazi na kutafsiri sehemu ya amri sawa kwenye seva ya HTTP iliyorudishwa nyuma kwa wateja wa mbali.
- **`deepsand-core`** anamiliki sheria. Uthibitishaji wa njia, mpango `docker run`, wakala wa ruhusa, seva mbadala ya egress, hifadhi ya siri iliyosimbwa kwa njia fiche, na duka la serikali zote zinaishi humo.

Programu ya eneo-kazi na kiendeshi cha mstari wa amri `deepsandctl` hutumia msingi sawa, kwa hivyo haziwezi kutengana kwenye uamuzi wa usalama.

## Muhtasari wa wakala

Daraja la MCP hufichua zana mbili za kuonyesha wakati hali iliyotatuliwa ya mradi inawawezesha: `deepsand_present_html` kwa ukurasa tuli na `deepsand_show_image` kwa picha moja au jukwa. `deepsand_core::presentation` ni lango kati ya wakala na dirisha la upendeleo.

Moduli inasafisha HTML, huunda hati ya iframe na CSP yake, hutatua njia za picha ndani ya `/workspace` au ruzuku, huangalia muundo wa picha na saizi ya jumla, na inathibitisha jibu la kitendo. Dirisha linatoa HTML katika iframe ya kisanduku tupu na kutoa vitendo asili nje yake. Zana zote mbili zinakubali vidhibiti sawa vya asili: `actions` kwa vifungo na sehemu za maandishi, na `questions` kama mkato wa maoni moja ya hiari au mfululizo wa maswali. Jibu la uwasilishaji hubeba maadili yoyote yaliyoandikwa, faharisi ya picha iliyochaguliwa na hesabu kwa jukwa, na ni data ya modeli badala ya uamuzi wa ruhusa.

Zana za kuonyesha ni uwezo wa kila mradi wa serikali tatu (Chaguo-msingi / Imewashwa / Imezimwa) na si sehemu ya foleni ya ombi la ruhusa. `Default` hutatua kupitia chaguomsingi maalum za kimataifa kwanza na Deepsand chaguo-msingi zilizojumuishwa sekunde; chaguomsingi iliyojumuishwa ya onyesho la picha imewashwa na uhakiki wa HTML' umezimwa. Jibu la mradi wazi linashinda zote mbili. Kuzuia moja huhifadhi uwezo uliozimwa kwa mradi na hujibu wasilisho lolote linalosubiri mara moja.

## Mradi mmoja, chombo kimoja

Kila mradi hupata kontena lake la Docker na ujazo wake wa hali. Saraka ya mradi imewekwa kwa `/workspace`; saraka zingine za mwenyeji zinahitaji ruzuku wazi.

`policy::plan_run` huunda `docker run` argv kamili katika sehemu moja. Kichupo cha Shughuli kinaonyesha mpango huo kamili, ikijumuisha vipachiko, uwezo, hali ya mtandao na njia za kusoma pekee.

Chombo kimezuiwa kwa makusudi:

- Mfumo wa faili wa mizizi ni wa kusoma tu, na viweke vya ukubwa wa tmpfs kwa `/tmp` na `/run`.
- Spool ya majibu na saraka ya hali imewekwa kwa kusoma tu.
- Soketi za wakati wa kutumia chombo zimekataliwa kwa jina.
- Uwezo hupunguzwa kabla ya DeepCode kukimbia, na `no-new-privileges` imewekwa.
- Soketi za wakati wa kutumia kontena na vipachiko vingine vilivyopigwa marufuku hushindwa kufungwa badala ya kutoa mpango dhaifu.

## Kutofanya kitu, kulala na maombi yaliyorejeshwa

Uvivu ni uamuzi wa nyenzo katika `deepsand_core::idle`, si wa usalama. Dakika tano za utulivu patisha chombo; dakika thelathini za utulivu na kila sanduku la mchanga tayari limesitishwa Docker Desktop. Hatua ya kwanza inahitaji saa tulivu ya opereta na ripoti ya shughuli iliyoandikwa na `runtime/bin/patch-deepcode-activity.mjs`. Dirisha ibukizi inayosubiri hutumia RFC 3339 `created_at` ya ombi kama saa yake wakati opereta amekuwa kimya, na `note_popup_activity` kuweka upya saa hiyo kwenye kielekezi au matukio muhimu ndani ya dirisha ibukizi. Ushahidi uliokosekana, uliochakaa au wenye shughuli nyingi unamaanisha kuwa sanduku la mchanga linakaa macho.

Njia za kuacha kutumia tena mashine sawa. `AppSettings::stop_docker_on_quit` ikiwa imewashwa — chaguo-msingi — Ondoka kwenye Kompyuta ya Mezani, Siri ya kuacha, na ombi la kweli la karibu la dirisha Docker Desktop kuacha; `shutdown_cleanup` inadai kwamba ombi mara moja, baada ya kila kikao na yatima kuondoka. na kukataa wakati uchunguzi si Docker Desktop au orodha ya chombo haina tupu, kwa sababu `docker desktop stop` humaliza kila kontena kwenye mashine. Ombi ni bendera badala ya ndoano ya kutoka, kwa hivyo uanzishaji upya wa sasisho hauwahi kuiweka. Kungoja kwa sekunde kumi na tano hufunga kituo, na `idle-docker-stopped` alama sawa hufanya ripoti inayofuata ya uzinduzi `idle_sleep` na kuanza Docker Desktop kwenye Run ya kwanza.

Kabla ya kikao kisicho na kazi kusimamishwa, `stop_broker` huandika vitambulisho vyake vya ombi ambalo halijajibiwa kwa mwenyeji pekee `deferred-requests.json` kando. Faili za ombi hukaa kwenye spool. Kwenye Run inayofuata mazungumzo ya mwisho yanaendelea tena, wakala hutangaza tena kila ombi kwa `deferred: true`, na `deepsand_check_request` inabaki kuwa mkusanyaji. Kujibu foleni ibukizi iliyorejeshwa kidokezo cha kucheza tena; punde tu CLI ikiwa kwa haraka isiyo na shughuli nyingi, mwenyeji huiwasilisha kama zamu mpya ya mtumiaji. Simu ya MCP iliyosimamishwa yenyewe haijachezwa tena. Faili ya ombi haiwezi kudai `deferred`, na gari la kando linaishi katika orodha ya hali, ambayo kisanduku cha mchanga kinaona kusoma tu.

Ripoti ya shughuli pia ina `turnBusy`, tofauti na `busy`: `busy` inajumuisha michakato ya usuli, huku `turnBusy` ikiwatenga, na `promptReady`, ambayo ni kweli mara tu kipindi kinachorejeshwa kinapomaliza kupakia na ingizo la haraka ni sehemu inayotumika. Mchezo wa marudio hungoja `turnBusy` kufuta na `promptReady` (iliyopakana), kwa hivyo seva ya dev iliyoachwa ikifanya kazi haizuii jibu lililowekwa kwenye foleni na TUI iliyojaa nusu iliyojaa au fomu ya swali asili haikosei kamwe kwa kidokezo kilicho tayari. `spawn_session` hutia alama ombi lolote ambalo tayari lipo kwenye spool kuwa limeahirishwa kabla ya CLI mpya kuwepo, kwa hivyo hitilafu ambayo haijawahi kutokea `stop_broker` bado inatoa jibu la opereta kama mchezo wa marudio. Kiraka cha MCP kuisha kwa muda pia huchuja simu za Deepsand kutoka kwa DeepCode kundi linalosubiri linalofuata baada ya kuendelea, kwa hivyo kidokezo kilichorejeshwa hakitekelezwi tena na kufunguliwa tena baada ya mwendeshaji kulijibu.

## Anza, endelea kiotomatiki na usafishaji wa chombo

Iwapo mradi utaanza wakati wa kuzinduliwa (`auto_resume_on_launch` / kwa kila mradi `resume_on_launch`) na kama mwanzo utaendelea na mazungumzo yake (`auto_continue_on_start`, kwa chaguo-msingi, na ubatilishaji wa kila mradi) ni maamuzi tofauti. Wakati `--last` inatumiwa, njia ya kuanzia inasoma DeepCode's `sessions-index.json` kutoka kwa sauti ya serikali hadi `Docker::volume_session_index` (chombo cha kusoma tu `/bin/cat`), huchagua ingizo lililo bora zaidi `updateTime` na inatumika `deepsand_core::deepcode_state::auto_continue_skip`. `processing` pekee, `pending` na `failed` pata `/continue`; `completed`, `interrupted` na nchi zinazosubiri opereta hazifanyi hivyo, na faharasa isiyoweza kusomeka inaruka badala ya kubahatisha. Jibu ibukizi lililorejeshwa, ombi lililoachwa kwenye spool, au alama `manual-stop.json` (iliyowekwa na Ctrl+T, Esc, Stop, au kusimamisha kidokezo cha GUI) pia huruka kidokezo cha syntetisk. Jibu la kidokezo lililorejeshwa au ibukizi huwasilishwa mara moja tu `promptReady` kuripoti kuwa ingizo la haraka liko tayari, na maandishi na Enter imetumwa kando na kujaribu tena yenye mipaka ikiwa CLI itaziunganisha.

Usafishaji wa vyombo hupangwa kwa mfululizo dhidi ya kuanza. Anza usafishaji yatima na kufagia mara kwa mara `AppState::any_starting()` inashikilia `begin_start`, na zote mbili huchukua `AppState::cleanup_gate` kabla ya kukagua tena; njia ya kuanza inashikilia lango hilo karibu na `check_host_sharing`. Kuondoa kontena lililobandikwa huku uchunguzi wa kushiriki ukiendelea `docker create` + `docker cp` kunaweza kubana safu ya Docker Desktop ya kushiriki faili, na muda wa uchunguzi utaacha kontena lingine lililochakaa kwa uzinduzi unaofuata. `Docker::remove_container` hurejesha kama kontena limeondoka, na kuondolewa bila kushindwa husimamisha ufagiaji badala ya kutumia kamba kwa kila kontena.

## Viambatisho, afya ya mwenyeji na ingizo la wastaafu

`attachments::dropped_file_dir` ni sheria moja ambapo faili iliyodondoshwa inakiliwa: faili ndogo huenda kwa RAM inayoungwa mkono `/tmp/deepsand-incoming`, wakati faili zilizo hapo juu `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) zinakwenda kwa `/home/deepcode/.deepcode/attachments` katika hali inayoendelea ili upakiaji mkubwa usiweze kumaliza kumbukumbu ya chombo. Faili zilizo na au zaidi ya 128 MiB hurejeshwa kwanza kwa uthibitisho, na onyo la mradi wa nje na faili kubwa huunganishwa kwenye kidirisha kimoja. Upakiaji kwenye kidirisha ibukizi kilichositishwa huyeyusha chombo kwa nakala ya seva pangishi pekee; baiti zilizobandikwa au zilizochaguliwa zimewekewa ukubwa wa 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` huweka rasimu ya dokezo ambayo haijatumwa katika marejeleo katika usogezaji wa historia na kuchanganua mpangilio wa Futa uliobadilishwa wa xterm ili `Ctrl+Delete` na `Ctrl+Backspace` kufuta maneno yote katika kidokezo na mwonekano wa jibu la maandishi bila malipo. Dirisha huongeza upau wa kutafuta unaoelea kwenye `Ctrl+F` na kuelekeza vitufe vilivyochapwa kwenye kifaa cha kulipia isipokuwa maandishi mengine yatamiliki kibodi.

`deepsand_core::deepseek_pricing` inamiliki hundi rasmi ya mpangishi wa DeepSeek na madirisha yake ya kilele cha siku ya kazi ya UTC; `get_deepseek_pricing` hutatua vitambulisho vya mradi kama vile mwanzo hufanya, na chati ya kichwa hubadilisha madirisha hayo kuwa saa za ndani. Alama ya kilele na uumbizaji wa saa 12 moja kwa moja kwenye dirisha, kwa hivyo hakuna kitambulisho cha ziada cha mtoa huduma au ombi la mtandao linalohusika.

Imewashwa Windows, `host_health.rs` inasoma nambari ya ujenzi, matukio ya hivi majuzi ya kuzima bila kutarajiwa na ukaguzi wa mwisho wa hitilafu. `deepsandctl doctor` inazichapisha, programu huweka maonyo inapoanzisha na huonyesha kidirisha cha onyo kisichozuia hapa chini Docker Desktop muundo unaotumika.

Angalia [Vipengele vya Desktop](./desktop) kwa tabia inayomkabili mwendeshaji.

## Ruhusa

Sandbox inaweza kuomba ufikiaji zaidi, lakini haiwezi kuiruhusu. Ombi la ruhusa limeandikwa kwa spool; wakala mwenyeji huithibitisha na kusitisha kontena. Opereta anaona ombi na kuamua.

Kuidhinisha ombi la saraka hutengeneza tena kontena kwa kipachiko kipya na kurudisha kipindi. Kukataa ni mojawapo ya majibu mawili, na mfano unaambiwa ambayo: **Usiulize tena** ni ya mwisho, huku **Si sasa** ikikataa wakati huu na kusema kwamba mtindo unaweza kuuliza tena baadaye. Kukataa kwa mwisho kunahifadhiwa kwenye mradi na kutekelezwa na mwenyeji: hakuna mlima ulioumbwa kwa ajili ya njia au kitu chochote chini yake. na mwenyeji aliyekataliwa huwa sheria ya kukataa inayofunika vikoa vidogo vyake. Vitalu vimeorodheshwa katika Ruhusa na vinaweza kuinuliwa hapo, kwa sababu uamuzi usio na njia ya kurudi nyuma ni mtego badala ya chaguo.

Ombi la kitu ambacho sanduku la mchanga tayari linayo limekataliwa kwa maelezo. Hakuna njia ya uidhinishaji wa kiotomatiki, kwa sababu kibali cha kimya kitakuwa kibali ambacho mwendeshaji hajawahi kutoa.

DeepCode kwa kawaida huweka kikomo cha sekunde 60 kwa kila MCP simu ya zana. Hoja ni mazungumzo, kwa hivyo kiraka cha wakati wa utekelezaji `runtime/bin/patch-deepcode-mcp-timeout.mjs` hakina ruhusa na zana za kukagua kutoka kwa kikomo hicho; kila simu nyingine MCP huihifadhi. Kiraka sawa huondoa zana hizo za haraka kutoka kwa `getTrailingPendingToolCallMessage`, kwa hivyo mazungumzo yanayoendelea hushughulikia simu ya haraka ambayo haikujibiwa kama imekatizwa badala ya kuiendesha tena. Daraja hungoja jibu katika simu hiyo hiyo, na zamu iliyokatizwa hutuma `notifications/cancelled`, ambayo huondoa ombi ili dirisha ibukizi lisiishi muda wake zaidi. `PENDING` na `deepsand_check_request` zinasalia kuwa njia mbadala kwa jibu la kuchelewa na kwa madirisha ibukizi yaliyorejeshwa.

## Urekebishaji wa siri

`deepsand_core::redaction` huunda kilinganishi cha thamani halisi kutoka kwa siri za mradi, ufunguo wa kielelezo cha programu nzima na ubatilishaji wa ufunguo wenyewe wa mradi. Inalingana na thamani ghafi, fomu yake JSON-iliyotoroka na fomu zake za URL/fomu zilizosimbwa, ndefu zaidi kwanza, na hupuuza thamani zilizo chini ya vibambo nane.

Mpangishi huitumia kwa faili za maandishi ambazo hunakili kwenye kisanduku cha mchanga. Faili ambazo tayari ziko kwenye nafasi ya kazi haziandikwi tena. Picha `runtime/bin/patch-deepcode-redact-model.mjs` inafunika DeepCode OpenAI `fetch`, inasoma `deepsandRedactionNames` kutoka kwa `settings.json` iliyotolewa, na kuandika upya bodi ya ombi pekee mbele ya TLS. Kichwa cha Uidhinishaji hakijaguswa, kwa sababu ndicho kinachothibitisha simu ya mfano.

Hii ni kupunguza ajali, sio kikomo. Haijumuishi thamani zilizobadilishwa, thamani fupi sana, faili jozi au zilizobanwa, mteja mwingine wa HTTP, au mtoa huduma ambaye tayari aliona zamu ya awali. `PENDING` na ushughulikiaji wa ruhusa husalia kuwa vidhibiti tofauti.

## Mtandao

Sera ya mtandao ina njia nne:

| Hali | Tabia |
| --- | --- |
| `none` | Mwisho wa modeli pekee kupitia seva mbadala ya Deepsand egress. |
| `allowlisted` | Mwisho wa mfano, proksi, na seva pangishi zilizotajwa, anwani na bandari. |
| `internet` | Ufikiaji wa mtandao, na safu za ndani na za kibinafsi zimezuiwa ndani ya kontena. |
| `full` | Ufikiaji wa mtandao bila kizuizi cha mtandao wa ndani. |

Ingizo la jina la mpangishaji linatatuliwa na seva mbadala, ambayo inakataa matokeo ya faragha, ya kurudi nyuma, ya kiungo-ya karibu na yaliyohifadhiwa. Ingizo la anwani linatekelezwa moja kwa moja na kontena, ambalo ndilo huruhusu mteja wa hifadhidata au programu nyingine isiyo ya HTTP kuunganishwa. Lango iliyotajwa huchapishwa kwenye mpangilio wa nyuma wa seva pangishi pekee.

## Siri na sasisho

Siri husimbwa kwa njia fiche wakati wa kupumzika na ufunguo unaoshikiliwa na duka la vitufe vya mfumo wa uendeshaji. Zinapitishwa kwa kontena kupitia faili ya mazingira, kamwe kama dhamana ya safu ya amri, na hudungwa tu wakati sanduku la mchanga linapoanza.

Toleo hutengeneza thibitisha masasisho yaliyotiwa saini kabla ya kuyasakinisha. Ufunguo wa kusaini hauhifadhiwi kamwe kwenye hazina.

## Mstari wa amri

`deepsandctl` hutoa uso usio na kichwa:

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` huchapisha `docker run` argv bila kuanzisha kontena, ambayo ni muhimu kwa kukagua sera iliyobadilishwa.

## Soma zaidi

- [Mfano kamili wa usalama](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Maelezo ya usanifu](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Jinsi sandbox inavyofanya kazi](./security)
