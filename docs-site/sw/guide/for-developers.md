---
title: Chini ya kofia
description: Usanifu, kutengwa, mtiririko wa ruhusa, mitandao, na zana za mstari wa amri nyuma ya Deepsand.
---

# Chini ya kofia

Ukurasa huu ni wa wasanidi programu ambao wanataka umbo la kiufundi la mfumo. Ikiwa unatafuta maelezo ya lugha rahisi, anza na [Deepsand ni nini?](./what-is-deepsand).

## Usanifu

Deepsand ni programu ya eneo-kazi ya Tauri yenye tabaka tatu kuu:

- **Dirisha** ni kiolesura cha SolidJS. Inatoa hali na kutuma dhamira; haiamui sera.
- **Safu ya Tauri** hufichua amri za eneo-kazi na kutafsiri uso wa amri sawa kwa seva ya HTTP ya kitanzi kwa wateja wa mbali.
- **`deepsand-core`** inamiliki sheria. Uthibitishaji wa njia, mpango wa `docker run`, wakala wa ruhusa, proksi ya egress, hifadhi ya siri iliyosimbwa kwa njia fiche, na duka la serikali zote zinaishi hapo.

Programu ya eneo-kazi na kiendeshi cha mstari wa amri `deepsandctl` hutumia msingi sawa, kwa hivyo haziwezi kutengana kwenye uamuzi wa usalama.

## Muhtasari wa wakala

Daraja la MCP hufichua zana mbili za kuonyesha wakati hali iliyotatuliwa ya mradi inawawezesha: `deepsand_present_html` kwa ukurasa tuli na `deepsand_show_image` kwa picha moja au jukwa. `deepsand_core::presentation` ni lango kati ya wakala na dirisha la upendeleo.

Moduli husafisha HTML, huunda hati ya iframe na CSP yake, hutatua njia za picha ndani ya `/workspace` au ruzuku, hukagua umbizo la picha na ukubwa wa jumla, na kuthibitisha jibu la kitendo. Dirisha linatoa HTML katika iframe ya kisanduku tupu na kutoa vitendo asili nje yake. Zana zote mbili zinakubali vidhibiti sawa vya asili: `actions` kwa vitufe na sehemu za maandishi, na `questions` kama mkato wa maoni moja ya hiari au mfululizo wa maswali. Jibu la wasilisho hubeba thamani zozote zilizochapwa, faharasa ya picha iliyochaguliwa na hesabu ya jukwa, na ni data ya muundo badala ya uamuzi wa ruhusa.

Zana za kuonyesha ni uwezo wa kila mradi wa serikali tatu (Chaguo-msingi / Imewashwa / Imezimwa) na si sehemu ya foleni ya ombi la ruhusa. `Default` hutatua kupitia chaguo-msingi maalum za kimataifa kwanza na chaguo-msingi zilizojumuishwa za Deepsand pili; chaguomsingi iliyojumuishwa ya onyesho la picha imewashwa na uhakiki wa HTML' umezimwa. Jibu la mradi wazi linashinda zote mbili. Kuzuia moja huhifadhi uwezo uliozimwa kwa mradi na hujibu wasilisho lolote linalosubiri mara moja.

## Mradi mmoja, chombo kimoja

Kila mradi hupata kontena lake la Docker na ujazo wake wa hali. Saraka ya mradi imewekwa kwenye `/workspace`; saraka zingine za mwenyeji zinahitaji ruzuku wazi.

`policy::plan_run` huunda argv kamili ya `docker run` katika sehemu moja. Kichupo cha Shughuli kinaonyesha mpango huo kamili, ikijumuisha vipachiko, uwezo, hali ya mtandao na njia za kusoma pekee.

Chombo kimezuiwa kwa makusudi:

- Mfumo wa faili wa mizizi ni wa kusoma tu, na vipandikizi vya ukubwa wa tmpfs kwa `/tmp` na `/run`.
- Spool ya majibu na saraka ya hali imewekwa kusoma tu.
- Soketi za wakati wa kutumia chombo zimekataliwa kwa jina.
- Uwezo hupunguzwa kabla ya DeepCode kukimbia, na `no-new-privileges` imewekwa.
- Soketi za wakati wa kutumia kontena na vipachiko vingine vilivyopigwa marufuku hushindwa kufungwa badala ya kutoa mpango dhaifu.

## Kutofanya kitu, kulala na maombi yaliyorejeshwa

Uvivu ni uamuzi wa rasilimali katika `deepsand_core::idle`, sio wa usalama. Dakika tano za utulivu patisha chombo; dakika thelathini za utulivu na kila sanduku la mchanga tayari limesitishwa acha Docker Desktop. Hatua ya kwanza inahitaji saa tulivu ya mwendeshaji na ripoti ya shughuli iliyoandikwa na `runtime/bin/patch-deepcode-activity.mjs`. Dirisha ibukizi inayosubiri hutumia RFC 3339 `created_at` ya ombi kama saa yake wakati opereta imekuwa kimya, na `note_popup_activity` huweka upya saa hiyo kwenye pointer au matukio muhimu ndani ya kidukizo. Ushahidi uliokosekana, uliochakaa au wenye shughuli nyingi unamaanisha kuwa sanduku la mchanga linakaa macho.

Njia za kuacha kutumia tena mashine sawa. `AppSettings::stop_docker_on_quit` ikiwa imewashwa - chaguo-msingi - Ondoka kwenye Eneo-kazi, Acha trei, na dirisha halisi la ombi la kusimamisha Docker Desktop; `shutdown_cleanup` inadai kwamba ombi mara moja, baada ya kila kikao na yatima kuondoka, na inakataa wakati uchunguzi sio Docker Desktop au hesabu ya kontena sio tupu, kwa sababu `docker desktop stop` inamaliza kila kontena kwenye mashine. Ombi ni bendera badala ya ndoano ya kutoka, kwa hivyo uanzishaji upya wa sasisho hauwahi kuiweka. Kungoja kwa sekunde kumi na tano hufunga kituo, na alama hiyo hiyo ya `idle-docker-stopped` hufanya ripoti inayofuata ya uzinduzi kuwa `idle_sleep` na kuanza Docker Desktop kwenye Run ya kwanza.

Kabla ya kipindi kisicho na shughuli kusimamishwa, `stop_broker` huandika vitambulisho vyake vya ombi lisilojibiwa kwa kando ya kando ya mwenyeji pekee `deferred-requests.json`. Faili za ombi hukaa kwenye spool. Kwenye Endesha inayofuata mazungumzo ya mwisho yanarejeshwa, wakala hutangaza tena kila ombi kwa `deferred: true`, na `deepsand_check_request` hubaki kuwa mkusanyaji. Kujibu foleni ibukizi iliyorejeshwa kidokezo cha kucheza tena; mara tu CLI ikiwa kwa haraka isiyo na shughuli nyingi, mwenyeji huiwasilisha kama zamu mpya ya mtumiaji. Simu ya MCP iliyosimamishwa yenyewe haijachezwa tena. Faili ya ombi haiwezi kudai `deferred`, na gari la kando linaishi katika orodha ya hali, ambayo kisanduku cha mchanga kinaona kusoma tu.

Tazama [Vipengele vya Desktop](./desktop) kwa tabia inayomkabili mwendeshaji.

## Ruhusa

Sanduku la mchanga linaweza kuomba ufikiaji zaidi, lakini haliwezi kuiruhusu. Ombi la ruhusa limeandikwa kwa spool; wakala mwenyeji huithibitisha na kusitisha kontena. Opereta anaona ombi na kuamua.

Kuidhinisha ombi la saraka huunda tena kontena kwa kipachiko kipya na kurudisha kipindi. Kukataa ni mojawapo ya majibu mawili, na modeli inaambiwa ambayo: **Usiulize tena** ni ya mwisho, wakati **Si sasa** inakataa wakati huu na kusema kwamba mwanamitindo anaweza kuuliza tena baadaye. Kukataliwa kwa mwisho kunahifadhiwa kwenye mradi na kutekelezwa na mwenyeji: hakuna mlima unaowahi kuundwa kwa ajili ya njia au kitu chochote kilicho chini yake, na mwenyeji aliyekataliwa huwa sheria ya kukataa inayofunika vikoa vidogo vyake. Vitalu vimeorodheshwa katika Ruhusa na vinaweza kuinuliwa hapo, kwa sababu uamuzi usio na njia ya kurudi nyuma ni mtego badala ya chaguo.

Ombi la kitu ambacho sanduku la mchanga tayari linayo limekataliwa kwa maelezo. Hakuna njia ya uidhinishaji wa kiotomatiki, kwa sababu kibali cha kimya kitakuwa kibali ambacho mwendeshaji hajawahi kutoa.

DeepCode kwa kawaida huweka kikomo cha sekunde 60 kwa kila simu ya zana ya MCP. Kidokezo ni mazungumzo, kwa hivyo kiraka cha wakati wa utekelezaji `runtime/bin/patch-deepcode-mcp-timeout.mjs` hakina ruhusa na zana za kukagua kutoka kwa kikomo hicho; kila simu nyingine ya MCP huiweka. Daraja hungoja jibu katika simu hiyo hiyo, na zamu iliyokatizwa hutuma `notifications/cancelled`, ambayo huondoa ombi ili ibukizi isiweze kuishi zaidi ya zamu yake. `PENDING` na `deepsand_check_request` zinasalia kuwa njia mbadala kwa jibu la kuchelewa na kwa madirisha ibukizi yaliyorejeshwa.

## Urekebishaji wa siri

`deepsand_core::redaction` huunda kilinganishi cha thamani halisi kutoka kwa siri za mradi, ufunguo wa kielelezo cha programu nzima na ubatilishaji wa ufunguo wenyewe wa mradi. Inalingana na thamani ghafi, fomu yake ya JSON-iliyotoroshwa na fomu zake zilizosimbwa za URL/fomu, ndefu zaidi kwanza, na hupuuza thamani zilizo chini ya herufi nane.

Mpangishi huitumia kwa faili za maandishi ambazo hunakili kwenye kisanduku cha mchanga. Faili ambazo tayari ziko kwenye nafasi ya kazi haziandikwi tena. `runtime/bin/patch-deepcode-redact-model.mjs` ya picha hufunika OpenAI `fetch` ya `runtime/bin/patch-deepcode-redact-model.mjs`, inasoma `deepsandRedactionNames` kutoka `settings.json` iliyotengenezwa, na kuandika upya mwili wa ombi pekee kabla ya TLS. Kichwa cha Uidhinishaji hakijaguswa, kwa sababu ndicho kinachothibitisha simu ya mfano.

Hii ni kupunguza ajali, sio kikomo. Haijumuishi thamani zilizobadilishwa, thamani fupi sana, faili jozi au zilizobanwa, mteja mwingine wa HTTP, au mtoa huduma ambaye tayari aliona zamu ya awali. `PENDING` na utunzaji wa ruhusa unasalia kuwa vidhibiti tofauti.

## Mtandao

Sera ya mtandao ina njia nne:

| Hali | Tabia |
| --- | --- |
| `none` | Mwisho wa mfano pekee kupitia proksi ya egress ya Deepsand. |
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

`plan --offline` huchapisha argv halisi ya `docker run` bila kuanzisha kontena, ambayo ni muhimu kwa kukagua sera iliyobadilishwa.

## Soma zaidi

- [Mfano kamili wa usalama](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Maelezo ya usanifu](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Jinsi sandbox inavyofanya kazi](./security)
