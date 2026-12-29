---
title: Chini ya kofia
description: Usanifu, kutengwa, mtiririko wa ruhusa, mtandao, na zana za mstari wa amri nyuma ya Deepsand.
---

# Chini ya kofia

Ukurasa huu ni wa wasanidi programu ambao wanataka umbo la kiufundi la mfumo. Ikiwa unatafuta maelezo ya lugha rahisi, anza na [Deepsand ni nini?](./what-is-deepsand).

## Usanifu

Deepsand ni programu ya eneo-kazi ya Tauri iliyo na tabaka tatu kuu:

- **Dirisha** ni kiolesura cha SolidJS. Inatoa hali na kutuma dhamira; haiamui sera.
- **Safu ya Tauri** hufichua amri za eneo-kazi na kutafsiri uso wa amri sawa kwa seva ya HTTP iliyorudi nyuma kwa wateja wa mbali.
- **`deepsand-core`** anamiliki sheria. Uthibitishaji wa njia, mpango wa `docker run`, wakala wa ruhusa, proksi ya egress, hifadhi ya siri iliyosimbwa kwa njia fiche, na duka la serikali zote zinaishi hapo.

Programu ya eneo-kazi na kiendeshi cha mstari wa amri `deepsandctl` hutumia msingi sawa, kwa hivyo haziwezi kutengana kwenye uamuzi wa usalama.

## Muhtasari wa wakala

Daraja la MCP linafichua zana mbili za kuonyesha wakati hali iliyotatuliwa ya mradi inawawezesha: `deepsand_present_html` kwa ukurasa tuli na `deepsand_show_image` kwa picha moja au jukwa. `deepsand_core::presentation` ni lango kati ya wakala na dirisha la upendeleo.

Moduli inasafisha HTML, huunda hati ya iframe na CSP yake, hutatua njia za picha ndani ya `/workspace` au ruzuku, huangalia muundo wa picha na saizi ya jumla, na inathibitisha jibu la kitendo. Dirisha linatoa HTML katika iframe ya kisanduku tupu na kutoa vitendo nje yake. Zana zote mbili zinakubali vidhibiti sawa vya asili: `actions` kwa vitufe na sehemu za maandishi, na `questions` kama mkato wa maoni moja ya hiari au msururu wa maswali. Jibu la uwasilishaji hubeba maadili yoyote yaliyoandikwa, faharisi ya picha iliyochaguliwa na hesabu kwa jukwa, na ni data ya modeli badala ya uamuzi wa ruhusa.

Zana za kuonyesha ni uwezo wa kila mradi wa serikali tatu (Chaguo-msingi / Imewashwa / Imezimwa) na si sehemu ya foleni ya ombi la ruhusa. `Default` hutatua kupitia chaguo-msingi maalum za kimataifa kwanza na chaguo-msingi zilizojumuishwa za Deepsand pili; chaguomsingi iliyojumuishwa ya onyesho la picha imewashwa na uhakiki wa HTML' umezimwa. Jibu la mradi wazi linashinda zote mbili. Kuzuia moja huhifadhi uwezo uliozimwa kwa mradi na hujibu wasilisho lolote linalosubiri mara moja.

`deepsand_show_image` pia anakubali `task_review: { task_id }` kwa kazi inayoendelea. Mthibitishaji wa hoja anakubali tu `task_id`; lebo, rangi, sehemu za matokeo, alama za uidhinishaji na vitendo vya vitufe kando yake zimekataliwa. Dirisha hutoa vifungo vya kukamilisha vinavyomilikiwa na mwenyeji, na `validate_answer_with_task_review` inahitaji matokeo yaliyotumwa na mwenyeji (`complete` au `not_complete`) huku ikikataa kitambulisho cha kitendo kilichotolewa na wakala. Mwenyeji atatumia uamuzi kupitia `complete_task` au `decline_task`, huandika upya muhtasari wa jukumu na kurudisha `task_review: { task_id, outcome }` kwenye daraja.

## Kazi, subagents na sera ya kukamilisha

Kazi za mradi zinaishi katika `crates/deepsand-core/src/tasks.rs` kama orodha ya `Project::tasks` yenye majimbo manne yanayoendelea (`pending`, `submitted`, `waiting`, `done`) na sehemu za nyongeza za umiliki, matokeo, ruka hali, viambatisho na ukamilisho wa kubatilisha. Daraja la MCP linaonyesha foleni kupitia `deepsand_tasks_list`, `deepsand_task_claim`, `deepsand_task_add`, `deepsand_task_complete`, `deepsand_task_skip`, `deepsand_task_ask` na `deepsand_suggest_tasks`. Zana za kazi zinazobadilisha mabadiliko huchapisha faili ya kitendo chini ya `requests/tasks/`; mlinzi wa wakala anaithibitisha, inaitumia kupitia `Store::apply_task_action`, huandika tena `state/tasks.json` na kuandika matokeo chini ya `responses/tasks/`. Hizi ni shughuli za data: hazifungui kidirisha cha ruhusa, hazifungii kisanduku cha mchanga na haziwahi kuwa ruhusa.

Uidhinishaji wa kukamilisha ni sheria ya opereta iliyo na chaguomsingi ya kimataifa (`AppSettings::task_completion_policy`, chaguo-msingi `silent`) na ubatilishaji wa hiari wa kila jukumu (`TaskItem::completion_policy`, `None` arithi). `Store::apply_task_action` hupitisha chaguomsingi la kimataifa kuwa `tasks::apply_action`, ambayo inakataa `deepsand_task_complete` ya sanduku la mchanga wakati sera madhubuti ni `image-approval` na kuelekeza kielelezo kwa `deepsand_show_image` na `task_review`. Bendera ya `review_declined` inazuia kukamilika baada ya uamuzi wa **Tia alama kuwa kazi haijakamilika** hadi ukaguzi wa baadaye uidhinishe. Kitendo cha mendeshaji **Weka alama kuwa umemaliza** na vitufe vya kukagua kazi vinapita sera ya wakala kwa sababu ni vitendo vya mwenyeji. `TaskSnapshot` hubeba `default_completion_policy` pamoja na ubatilishaji wa kila jukumu ili daraja liweze kuonyesha sheria madhubuti; kubadilisha mpangilio wa kimataifa kunasawazisha upya kila muhtasari wa mradi.

DeepCode 0.8 huendesha vifaa vidogo kama vipindi ndani ya mchakato sawa wa CLI. `runtime/bin/patch-deepcode-agents.mjs` huchapisha mti wa wakala na kuweka mipasho ya nakala za hivi majuzi kwa `requests/activity/agents.json` na `requests/activity/feeds/<sessionId>.json`; mwenyeji huidhinisha kama data ya kisanduku cha mchanga isiyoaminika. Kichupo cha **Mawakala** kinaonyesha mti na milisho ya kusoma tu na kuandika ombi la kuzingatia kwa kisanduku cha kusoma-pekee `state/agents/focus.json`, ambayo mtazamaji wa CLI anaithibitisha dhidi ya mti wake wa moja kwa moja. Kichupo cha Mawakala na kichupo cha Kituo hushiriki kipindi kimoja cha CLI na PTY moja; kulenga wakala mdogo tofauti hubadilisha mwonekano badala ya kuanzisha wakala wa pili.

## Muonekano na sauti

Mipangilio ya mandhari na sauti ni sehemu za nyongeza za `AppSettings` zenye chaguo-msingi ambazo huhifadhi mandhari au kimya cha Usiku wa manane. Mandhari ni CSS ya dirisha pekee na tabaka za turubai: Frutiger Aero Bubbles, turubai ya T-Rex Runner na eneo la Vaporwave ni mapambo, inaweza kulemazwa na mwendo wa mada, na usiathiri sanduku la mchanga, vilima, sera ya mtandao au uteuzi wa zana. Turubai ya T-Rex ina ukubwa wake hadi pikseli kamili za kifaa kutoka gridi ya pikseli 4 za CSS na huzima vichujio vya mandhari kwenye sehemu ya nyuma inayowekelea ili kingo za sprite zisalie mkali katika kuongeza kiwango cha onyesho cha Windows. Athari za sauti huchezwa na dirisha kutoka kwa mipangilio ya awali iliyojengewa ndani au sauti iliyopakiwa iliyohifadhiwa katika saraka ya data ya Deepsand; ni mapendeleo ya arifa na kamwe usivuke mpaka wa kisanduku cha mchanga.

## Mradi mmoja, chombo kimoja

Kila mradi hupata kontena lake la Docker na ujazo wake wa hali. Saraka ya mradi imewekwa kwenye `/workspace`; saraka zingine za mwenyeji zinahitaji ruzuku wazi.

`policy::plan_run` huunda `docker run` argv kamili katika sehemu moja. Kichupo cha Shughuli kinaonyesha mpango huo kamili, ikijumuisha vipachiko, uwezo, hali ya mtandao na njia za kusoma pekee.

Chombo kimezuiwa kwa makusudi:

- Mfumo wa faili wa mizizi ni wa kusoma tu, na tmpfs za ukubwa wa kupachika kwa `/tmp` na `/run`.
- Spool ya majibu na saraka ya hali imewekwa kusoma tu.
- Soketi za wakati wa kutumia chombo zimekataliwa kwa jina.
- Uwezo umepunguzwa kabla ya kukimbia kwa DeepCode, na `no-new-privileges` imewekwa.
- Soketi za wakati wa kutumia kontena na vipachiko vingine vilivyopigwa marufuku hushindwa kufungwa badala ya kutoa mpango dhaifu.

## Kutofanya kitu, kulala na maombi yaliyorejeshwa

Uvivu ni uamuzi wa nyenzo katika `deepsand_core::idle`, sio wa usalama. Dakika tano za utulivu patisha chombo; dakika thelathini za utulivu huku kila sanduku la mchanga likiwa tayari limesitishwa acha Docker Desktop. Hatua ya kwanza inahitaji saa tulivu ya mhudumu na ripoti ya shughuli iliyoandikwa na `runtime/bin/patch-deepcode-activity.mjs`. Dirisha ibukizi inayosubiri hutumia RFC 3339 `created_at` ya ombi kama saa yake wakati opereta amekuwa kimya, na `note_popup_activity` huweka upya saa hiyo kwenye kielekezi au matukio muhimu ndani ya dirisha ibukizi. Ushahidi uliokosekana, uliochakaa au wenye shughuli nyingi unamaanisha kuwa sanduku la mchanga linakaa macho.

Njia za kuacha kutumia tena mashine sawa. Na `AppSettings::stop_docker_on_quit` imewashwa - chaguo-msingi - Ondoka kwa Kompyuta ya Mezani, Siri ya kuacha, na dirisha halisi la ombi la kuacha Docker Desktop; `shutdown_cleanup` anadai ombi hilo mara moja, baada ya kila kikao na yatima kuondoka. na kukataa wakati uchunguzi si Docker Desktop au orodha ya kontena haina tupu, kwa sababu `docker desktop stop` humaliza kila kontena kwenye mashine. Ombi ni bendera badala ya ndoano ya kutoka, kwa hivyo uanzishaji upya wa sasisho hauwahi kuiweka. Kungoja kwa sekunde kumi na tano hufunga kituo, na alama hiyo hiyo ya `idle-docker-stopped` inatoa ripoti inayofuata ya uzinduzi `idle_sleep` na kuanza Docker Desktop kwenye Mbio ya kwanza.

Kabla ya kikao kisicho na kazi kusimamishwa, `stop_broker` huandika vitambulisho vyake vya ombi ambalo halijajibiwa kwa mwenyeji pekee `deferred-requests.json` sidecar. Faili za ombi hukaa kwenye spool. Kwenye Run inayofuata mazungumzo ya mwisho yanaendelea tena, wakala hutangaza tena kila ombi kwa `deferred: true`, na `deepsand_check_request` anabaki kuwa mkusanyaji. Kujibu foleni ibukizi iliyorejeshwa kidokezo cha kucheza tena; mara tu CLI ikiwa kwa haraka isiyo na shughuli nyingi, mwenyeji huiwasilisha kama zamu mpya ya mtumiaji. Simu ya MCP iliyosimamishwa yenyewe haijachezwa tena. Faili ya ombi haiwezi kudai `deferred`, na gari la kando linaishi katika orodha ya hali, ambayo kisanduku cha mchanga kinaona kusoma tu.

Ripoti ya shughuli pia ina `turnBusy`, tofauti na `busy`: `busy` inajumuisha michakato ya usuli, huku `turnBusy` akiwatenga, na `promptReady`, ambayo ni kweli mara tu kipindi kinachorejeshwa kinapomaliza kupakia na ingizo la haraka ni sehemu inayotumika. Mchezo wa marudio unasubiri `turnBusy` kufuta na kwa `promptReady` (imepakana), kwa hivyo seva ya dev iliyoachwa ikifanya kazi haizuii jibu lililowekwa kwenye foleni na TUI iliyojaa nusu iliyojaa au fomu ya swali asili haikosei kamwe kwa kidokezo kilicho tayari. `spawn_session` anatia alama ombi lolote ambalo tayari lipo kwenye spool kama limeahirishwa kabla ya CLI mpya kuwepo, kwa hivyo ajali ambayo haijawahi kutokea `stop_broker` bado inatoa jibu la mtoa huduma kama mchezo wa marudio. Kiraka cha MCP kuisha kwa muda pia huchuja simu za Deepsand kutoka kwa kundi linalosubiri la DeepCode baada ya kuanza tena, kwa hivyo kidokezo kilichorejeshwa hakitekelezwi tena na kufunguliwa tena baada ya mwendeshaji kulijibu.

## Anza, endelea kiotomatiki na usafishaji wa chombo

Iwapo mradi utaanza wakati wa kuzinduliwa (`auto_resume_on_launch` / per-project `resume_on_launch`) na kama mwanzo utaendelea na mazungumzo yake (`auto_continue_on_start`, kwa chaguo-msingi, na ubatilishaji wa kila mradi) ni maamuzi tofauti. Wakati `--last` inatumika, njia ya kuanzia inasomeka DeepCode's `sessions-index.json` kutoka kwa sauti ya serikali kupitia `Docker::volume_session_index` (chombo cha kusoma pekee `/bin/cat`), huchagua ingizo kwa kutumia bora zaidi `updateTime` na inatumika `deepsand_core::deepcode_state::auto_continue_skip`. `processing` pekee, `pending` na `failed` pata `/continue`; `completed`, `interrupted` na majimbo ya waendeshaji-kungoja hayafanyi, na faharasa isiyoweza kusomeka inaruka badala ya kubahatisha. Jibu ibukizi lililorejeshwa, ombi lililobaki kwenye spool, au alama ya `manual-stop.json` (imewekwa na Ctrl+T, Esc, Acha, au kusitisha kidokezo cha GUI) pia huruka haraka ya syntetisk. Kidokezo kilichorejeshwa au jibu ibukizi huwasilishwa mara moja tu `promptReady` kuripoti kwamba ingizo la haraka liko tayari, kwa maandishi na Enter imetumwa kando na kujaribu tena yenye mipaka ikiwa CLI itaziunganisha.

Usafishaji wa vyombo hupangwa kwa mfululizo dhidi ya kuanza. Anzisha usafishaji wa watoto yatima na kufagia mara kwa mara huku `AppState::any_starting()` akishikilia `begin_start`, na wote wawili wachukue `AppState::cleanup_gate` kabla ya kuangalia tena; njia ya kuanzia inashikilia lango hilo karibu na `check_host_sharing`. Kuondoa kontena lililobandikwa huku uchunguzi wa kushiriki ukitumia `docker create` + `docker cp` unaweza kubana safu ya Docker Desktop ya kushiriki faili, na muda wa uchunguzi utaisha utaacha kontena lingine lililochakaa kwa uzinduzi unaofuata. `Docker::remove_container` hurejesha kama kontena limeenda, na uondoaji usiofanikiwa husimamisha ufagiaji badala ya kutumia leash kwa kila kontena.

## Viambatisho, afya ya mwenyeji na ingizo la wastaafu

`attachments::dropped_file_dir` ndio kanuni moja ya faili iliyodondoshwa inakiliwa: faili ndogo huenda kwa RAM-backed `/tmp/deepsand-incoming`, huku faili zilizo juu ya `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) zikienda kwa `/home/deepcode/.deepcode/attachments` katika hali inayoendelea ili upakiaji mkubwa usiweze kumaliza kumbukumbu ya kontena. Faili zilizo na au zaidi ya 128 MiB hurejeshwa kwanza kwa uthibitisho, na onyo la mradi wa nje na faili kubwa huunganishwa kwenye kidirisha kimoja. Upakiaji kwenye kidukizo kilichositishwa huyeyusha chombo kwa nakala ya seva pangishi pekee; baiti zilizobandikwa au zilizochaguliwa zimewekewa ukubwa wa 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` huweka rasimu ya kidokezo ambayo haijatumwa katika marejeleo katika usogezaji wa historia na huchanganua mpangilio wa Futa wa xterm ili `Ctrl+Delete` na `Ctrl+Backspace` kufuta maneno yote katika kidokezo na mwonekano wa jibu la maandishi bila malipo. Dirisha huongeza upau wa kutafuta unaoelea kwenye `Ctrl+F` na njia za funguo zilizochapwa kwenye kituo isipokuwa maandishi mengine yanamiliki kibodi.

`deepsand_core::deepseek_pricing` anamiliki ukaguzi rasmi wa mwenyeji wa DeepSeek na madirisha yake ya kilele cha siku za wiki za UTC; `get_deepseek_pricing` hutatua vitambulisho vya mradi kama vile mwanzo hufanya, na chati ya kichwa hubadilisha madirisha hayo kuwa saa za ndani. Alama ya kilele na uumbizaji wa saa 12 moja kwa moja kwenye dirisha, kwa hivyo hakuna kitambulisho cha ziada cha mtoa huduma au ombi la mtandao linalohusika.

Kwenye Windows, `host_health.rs` anasoma nambari ya ujenzi, matukio ya hivi majuzi ya kuzima bila kutarajiwa na ukaguzi wa mwisho wa hitilafu. `deepsandctl doctor` anazichapisha, programu huweka maonyo inapoanzisha na huonyesha kidirisha cha onyo kisichozuia hapa chini muundo unaotumika wa Docker Desktop.

Tazama [Vipengele vya Desktop](./desktop) kwa tabia inayomkabili mwendeshaji.

## Ruhusa

Sanduku la mchanga linaweza kuomba ufikiaji zaidi, lakini haliwezi kutoa. Ombi la ruhusa limeandikwa kwa spool; wakala mwenyeji huithibitisha na kusitisha kontena. Opereta anaona ombi na kuamua.

Kuidhinisha ombi la saraka huunda tena kontena kwa kipachiko kipya na kurudisha kipindi. Kukataa ni mojawapo ya majibu mawili, na mfano unaambiwa ambayo: **Usiulize tena** ni ya mwisho, huku **Si sasa** akikataa wakati huu na kusema kuwa mwanamitindo anaweza kuuliza tena baadaye. Kukataa kwa mwisho kunahifadhiwa kwenye mradi na kutekelezwa na mwenyeji: hakuna mlima ulioumbwa kwa ajili ya njia au kitu chochote chini yake. na mwenyeji aliyekataliwa huwa sheria ya kukataa inayofunika vikoa vyake vidogo. Vitalu vimeorodheshwa katika Ruhusa na vinaweza kuinuliwa hapo, kwa sababu uamuzi usio na njia ya kurudi nyuma ni mtego badala ya chaguo.

Ombi la kitu ambacho sanduku la mchanga tayari linayo limekataliwa kwa maelezo. Hakuna njia ya uidhinishaji wa kiotomatiki, kwa sababu kibali cha kimya kitakuwa kibali ambacho mwendeshaji hajawahi kutoa.

DeepCode kwa kawaida huweka kikomo cha sekunde 60 kwa kila simu ya MCP. Hoja ni mazungumzo, kwa hivyo kiraka cha wakati wa utekelezaji `runtime/bin/patch-deepcode-mcp-timeout.mjs` hakina ruhusa na zana za kukagua kutoka kwa kikomo hicho; kila simu nyingine ya MCP huihifadhi. Kiraka sawa huondoa zana hizo za haraka kutoka kwa `getTrailingPendingToolCallMessage`, kwa hivyo mazungumzo yanayoendelea hushughulikia simu ya haraka ambayo haikujibiwa kama imekatizwa badala ya kuiendesha tena. Daraja hungoja jibu katika simu hiyo hiyo, na zamu iliyokatizwa hutuma `notifications/cancelled`, ambayo huondoa ombi ili dirisha ibukizi lisiishi zaidi ya zamu yake. `PENDING` na `deepsand_check_request` zinasalia kuwa njia mbadala kwa jibu la kuchelewa na kwa madirisha ibukizi yaliyorejeshwa.

## Urekebishaji wa siri

`deepsand_core::redaction` huunda kilinganishi cha thamani halisi kutoka kwa siri za mradi, ufunguo wa kielelezo cha programu nzima na ubatilishaji wa ufunguo wenyewe wa mradi. Inalingana na thamani ghafi, fomu yake ya JSON-iliyotoroka na fomu zake za URL/fomu zilizosimbwa, ndefu zaidi kwanza, na hupuuza thamani zilizo chini ya herufi nane.

Mpangishi huitumia kwa faili za maandishi ambazo hunakili kwenye kisanduku cha mchanga. Faili ambazo tayari ziko kwenye nafasi ya kazi haziandikwi tena. Picha ya `runtime/bin/patch-deepcode-redact-model.mjs` inafunga OpenAI ya DeepCode `fetch`, inasoma `deepsandRedactionNames` kutoka kwa `settings.json` iliyotolewa, na huandika tu shirika la ombi mbele ya TLS. Kichwa cha Uidhinishaji hakijaguswa, kwa sababu ndicho kinachothibitisha simu ya mfano.

Hii ni kupunguza ajali, sio kikomo. Haijumuishi thamani zilizobadilishwa, thamani fupi sana, faili jozi au zilizobanwa, mteja mwingine wa HTTP, au mtoa huduma ambaye tayari aliona zamu ya awali. `PENDING` na ushughulikiaji wa ruhusa unasalia kuwa vidhibiti tofauti.

## Mtandao

Sera ya mtandao ina njia nne:

| Hali | Tabia |
| --- | --- |
| `none` | Mwisho wa kielelezo pekee kupitia proksi ya Deepsand egress. |
| `allowlisted` | Mwisho wa mfano, proksi, na seva pangishi zilizotajwa, anwani na bandari. |
| `internet` | Ufikiaji wa mtandao, na safu za ndani na za kibinafsi zimezuiwa ndani ya kontena. |
| `full` | Ufikiaji wa mtandao bila kizuizi cha mtandao wa ndani. |

Ingizo la jina la mpangishaji linatatuliwa na seva mbadala, ambayo inakataa matokeo ya faragha, ya kurudi nyuma, ya kiungo-ya karibu na yaliyohifadhiwa. Ingizo la anwani linatekelezwa moja kwa moja na kontena, ambalo ndilo huruhusu mteja wa hifadhidata au programu nyingine isiyo ya HTTP kuunganishwa. Lango iliyotajwa huchapishwa kwenye mpangilio wa nyuma wa seva pangishi pekee.

## Siri na sasisho

Siri husimbwa kwa njia fiche wakati wa kupumzika na ufunguo unaoshikiliwa na duka la vitufe vya mfumo wa uendeshaji. Zinapitishwa kwa kontena kupitia faili ya mazingira, kamwe kama dhamana ya safu ya amri, na hudungwa tu wakati sanduku la mchanga linapoanza.

Toleo huunda thibitisha masasisho yaliyotiwa saini kabla ya kuyasakinisha. Ufunguo wa kusaini hauhifadhiwi kwenye hazina.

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

`plan --offline` huchapisha `docker run` argv kamili bila kuanzisha kontena, ambayo ni muhimu kwa kukagua sera iliyobadilishwa.

## Soma zaidi

- [Mfano kamili wa usalama](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Maelezo ya usanifu](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Jinsi sandbox inavyofanya kazi](./security)
