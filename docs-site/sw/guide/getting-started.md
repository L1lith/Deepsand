---
title: Kuanza
description: Sakinisha Deepsand, unda mradi wako wa kwanza, na uendeshe sanduku lake la mchanga.
---

# Kuanza

Deepsand hukusaidia kufanya kazi na msaidizi wa usimbaji wa AI kwenye mradi halisi bila kumpa msaidizi huyo ufikiaji kwa kompyuta yako yote. Huhitaji kuelewa Docker au mstari wa amri ili kutumia mtiririko wa kimsingi.

Ikiwa unataka picha kubwa zaidi, soma [Deepsand ni nini?](./what-is-deepsand).

## Mahitaji

- Docker Desktop kwa Windows au macOS, au Docker Engine kwa Linux.
- A Windows, macOS au Linux kompyuta. [ukurasa wa kupakua](../download) hutambua mfumo na kuorodhesha visakinishi vinavyolingana.
- Hakuna Node.js au Rust usakinishaji unaohitajika isipokuwa kama unaunda Deepsand kutoka kwa chanzo.

Docker Desktop lazima isakinishwe. Ikisimamishwa, kubonyeza **Kimbia** kuiwasha na kungoja injini; ukanda wa hali unasema inaanza badala ya kukuuliza uanzishe daemoni mwenyewe. Ikiwa daemoni bado inaanza, ukanda wa hali unasema hivyo na unajitolea kuangalia tena. Docker Desktop pia inaweza kuwa inaendeshwa lakini bila kuitikia; ikiwa Deepsand anasema daemon haijibu, anzisha upya Docker Desktop. Deepsand inapogundua Docker Desktop inaonyesha **Anzisha upya Docker Desktop…** kidhibiti. Tazama [nini cha kufanya ikiwa Docker Desktop haifanyi kazi au imekoma kujibu](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).

## Sakinisha

Fungua [Deepsand ukurasa wa vipakuliwa](../download). Inatambua mfumo wako wa uendeshaji na kuorodhesha ya hivi punde Windows, macOS na Linux visakinishi kutoka kwa toleo la sasa la GitHub. Chagua kifurushi cha kompyuta yako, kisakinishe, kisha uanze Deepsand.

Ikiwa unatengeneza Deepsand yenyewe, hazina README ina amri za kujenga chanzo na kupakia upya upya.

## Kwanza kukimbia

Huhitaji DeepCode kusakinishwa au kusanidiwa kabla ya kutumia Deepsand. Deepsand inaendesha DeepCode ndani ya kisanduku cha mchanga na inakuja na chaguomsingi zinazoeleweka za modeli na sehemu ya mwisho.

Kitu kimoja unachohitaji ni ufunguo wa mfano API. Sehemu inayofuata inaelezea jinsi ya kupata ufunguo wa DeepSeek, au unaweza kutumia ufunguo kutoka kwa mtoa huduma mwingine. Ihifadhi katika **Mipangilio → Kitambulisho → API ufunguo**.

Ikiwa tayari unatumia DeepCode CLI kwenye kompyuta hii, Deepsand badala yake anaweza kurithi mfano, URL msingi na ufunguo kutoka kwa usanidi wako uliopo wa DeepCode. Mradi pia unaweza kubatilisha kitambulisho hicho katika mipangilio yake yenyewe.

## Pata kitufe cha API

Deepsand anahitaji ufunguo wa API kutoka kwa mtoa huduma wa mfano kabla ya msaidizi kufanya kazi.

- **Ikiwa huna moja:** fuata [Pata ufunguo wa DeepSeek API](./deepseek-api). Hupitia kuunda akaunti, kuongeza mkopo, kutengeneza ufunguo na kurudi kwa Deepsand.
- **Ikiwa tayari unayo:** fungua **Mipangilio → Kitambulisho**, ibandike kwenye uwanja wa **API ufunguo** na uchague **Hifadhi ufunguo**.
- **Ikiwa unataka ufunguo maalum wa mradi:** fungua mipangilio ya mradi huo na uiweke hapo badala yake.

Ufunguo mpana wa programu huwekwa kwenye duka la vitufe vya mfumo wako wa uendeshaji, si katika faili ya hali ya Deepsand. Dirisha linaonyesha tu herufi nne za mwisho baada ya kuhifadhi.

## Unda mradi

1. Chagua **Mradi mpya** katika upau wa kando.
2. Ipe mradi jina.
3. Chagua saraka ya kufanya kazi.
4. Unda mradi.

Saraka ya kufanya kazi inakuwa `/workspace` ndani ya kisanduku cha mchanga. Deepsand inakataa njia kama vile mzizi wa mfumo wa faili, saraka yako ya nyumbani, hifadhi za hati miliki na saraka yake ya data.

## Chagua mfano

Tumia **mfano wa flash** kwa kazi nyingi. Deepsand chaguomsingi kwa `deepseek-v4-flash`, ambayo ni chaguo la bei nafuu kwa kuweka coding kila siku, maelezo na marekebisho. Badili hadi `deepseek-v4-pro` tu wakati flash inatatizika kwa uwazi; mfano wa pro unagharimu zaidi kuendesha.

Unaweza kubadilisha mtindo katika **Mipangilio**, kutoka kwa kichwa cha mradi, au na `/model` katika terminal ya DeepCode.

## Chagua kiwango cha kufikiri

Kitelezi cha kufikiria kiko karibu na kiteuzi cha mfano kwenye kichwa cha mradi. Inadhibiti ni hoja ngapi za mfano kabla ya kujibu.

- **Imezimwa:** hakuna kufikiria. Haraka zaidi, lakini kwa uangalifu mdogo.
- **Haraka:** kufikiria kidogo, kwa mabadiliko madogo yaliyoainishwa vyema.
- **Mizani:** kufikiri kwa wastani na kituo cha kati. Huu ndio chaguo-msingi la busara kwa kazi halisi.
- **Kina:** upeo wa hoja. Polepole na ghali zaidi.
- **Chaguomsingi:** achana na mwenyeji `settings.json`; ikiwa haisemi chochote, DeepCode inarudi kwa Mizani.

Weka kitelezi kwenye **Imesawazishwa** kwa kazi nyingi. Inatoa matokeo mazuri bila kulipia hoja polepole zaidi, ya gharama kubwa zaidi kwa kila ombi. Tumia **Kina** kwa matatizo magumu tu, na **Imezimwa** au **Haraka** kwa ndogo, mabadiliko yanayotabirika.

## Endesha mradi

1. Chagua mradi.
2. Bonyeza **Kimbia**.
3. Ikiwa picha haipo, Deepsand huijenga kwanza na kuonyesha matokeo ya ujenzi kwenye kichupo cha Shughuli.
4. DeepCode CLI huanza ndani ya kontena na kuonekana kwenye terminal.

Kusimamisha sanduku la mchanga kunamaliza chombo. Kukianzisha tena huanza tena kipindi cha DeepCode kilichotangulia wakati kimoja kipo. **Mipangilio → Jumla → Tabia → Rejesha miradi inapozinduliwa** (imezimwa kwa chaguomsingi) inaweza kuanzisha miradi iliyokuwa ikiendeshwa Deepsand ilipofungwa, ilhali **Endelea kiotomatiki unapoanza** (kwa chaguomsingi) hutuma `/continue` wakati mazungumzo yanayoendelea bado yana kazi ambayo haijakamilika. Kazi iliyokamilishwa haiendelezwi; kila mradi unaweza kubatilisha mpangilio wa kimataifa wa kuendelea kiotomatiki katika **Ruhusa → Inapozinduliwa**.

## Kwa kutumia DeepCode terminal

Kichupo cha **Kituo** ndicho kipindi cha moja kwa moja cha DeepCode CLI. Andika ombi na ubonyeze **Ingiza**, au utumie amri ya kufyeka ili kudhibiti kipindi. `/new` anaanza mazungumzo mapya, `/resume` inaendelea ya awali, `/model` anabadilisha mtindo, na `/` inafungua menyu ya amri. Swichi ya **Wakala / Shell** juu ya terminal inaweza kufungua kawaida `bash` katika kisanduku cha mchanga sawa bila kumkatiza wakala.

`Shift+Enter` au `Ctrl+J` anaongeza mapumziko ya mstari. `Ctrl+C` anakili uteuzi, huku `Ctrl+T` inakatiza zamu inayoendelea. Bonyeza `Ctrl+F` kutafuta terminal, `Ctrl+Delete` au `Ctrl+Backspace` ili kufuta neno, na `Up`/`Down` ili kuvinjari historia bila kupoteza rasimu ambayo haijatumwa. Buruta faili au folda kwenye terminal au ubandike picha ya skrini na Deepsand akuwekee njia ya kisanduku cha mchanga; folda iliyodondoshwa inaweza kutolewa au kunakiliwa badala yake, na faili kubwa huuliza kabla ya kunakili.

Soma [Kwa kutumia DeepCode terminal](./deepcode-terminal) kwa amri kuu, mikato ya kibodi na hatua za urejeshaji.

Kichupo cha **Kazi** hukuwezesha kupanga foleni ya kazi kwa wakala, ambatisha faili au folda na uchague kutuma kiotomatiki. Picha inapomaliza kazi, Deepsand inaweza kuonyesha vitufe vinavyodhibitiwa na mpangishi **Tia alama kuwa kazi imekamilika** na **Tia alama kuwa kazi haijakamilika**; msaidizi hawezi kubadilisha lebo au rangi zao. Jukumu linaweza kuhitaji idhini ya picha kwa kila kazi au kupitia **Mipangilio → Wakala → Kukamilika kwa kazi**. Kichupo cha **Mawakala** kinaonyesha wakala mkuu na vifaa vidogo vinavyoendesha, ambavyo vinashiriki kisanduku cha mchanga sawa. Tazama [Vipengele vya Desktop](./desktop#tasks-and-completion-approval) kwa foleni ya kazi na mtiririko wa ukaguzi.

## Kujibu maombi ya ruhusa

Wakati DeepCode inahitaji saraka, kituo cha mtandao, chombo au rasilimali nyingine, Deepsand husitisha kisanduku cha mchanga na kuonyesha ombi.

- **Ruhusu ufikiaji** huruhusu ombi na kuanzisha tena kipindi.
- **Si sasa** anakataa wakati huu; mfano anaweza kuuliza tena baadaye.
- **Usiulize tena** anakataa, na Deepsand kisha anakataa njia hiyo (na kila kitu chini yake) au mwenyeji huyo (na vikoa vyake) yenyewe, si kwa maneno tu. Kila kizuizi kimeorodheshwa katika Ruhusa, ambapo unaweza kukiinua tena.
- Ruzuku ya saraka huunda tena kontena na kipachiko kipya kilichoambatishwa.

Muhtasari wa Mratibu hutumia wazo lile lile: ni maswali kwako, si ruzuku za ruhusa, na kisanduku cha mchanga hukaa kikiwa kimesitishwa huku kikiwa kimefunguliwa. Baada ya dakika tano za utulivu orodha ya mradi inaonyesha **bila kazi**; kuandika kwenye terminal kunaanza tena. Baada ya dakika thelathini za utulivu na kila sanduku la mchanga bila kazi, Docker Desktop inaweza kuonyesha **Docker amelala**; Endesha au **Anza Docker Desktop** huiamsha.

Ikiwa ombi lisilojibiwa au onyesho la kukagua litafunguliwa wakati kipindi kinasimama au programu inafungwa, Deepsand huirejesha kwenye Run inayofuata na kulisha jibu lako kwenye mazungumzo yanayoendelea. Jibu lililowekwa kwenye foleni huwasilishwa mara tu CLI halifanyiki kitu, na ingizo lililoandikwa wakati huo huo husubiri hadi imalize.

Soma [Jinsi sandbox inavyofanya kazi](./security) kabla ya kutoa ufikiaji wa saraka ambayo ina faili nyeti.

## Fanya iwe yako

Fungua **Mipangilio** ili kurekebisha programu bila kubadilisha kile ambacho sandbox inaweza kufikia:

- **Mandhari** anachagua moja ya mada saba - Usiku wa manane (chaguo-msingi), Jioni ya Pipi, Mchana, Frutiger Aero, Machweo ya Ember, T-Rex Runner au Vaporwave Sunset — na hudhibiti kasi ya uhuishaji na mwendo wa kila mandhari.
- **Athari za sauti** imezimwa kwa chaguomsingi. Iwashe ili kuchagua sauti na sauti za kila tukio, pakia sauti maalum, na punguza sauti kwa wakati uko mbali na kibodi, wakati dirisha halijazingatiwa, au zote mbili.
- **Wakala → Kukamilika kwa kazi** huweka ikiwa kazi zinaweza kumaliza kimya au zinahitaji uidhinishaji wa picha kwa chaguomsingi; kila kazi inaweza kuibatilisha katika kichupo cha Majukumu.

## Mahali pa kupata vitu

| Eneo | Inaonyesha nini |
| --- | --- |
| Kituo | Kipindi cha moja kwa moja cha DeepCode ndani ya kisanduku cha mchanga. |
| Mawakala | Mti wa wakala na nakala za kusoma tu kwa wakala mkuu na viambajengo vyake; inalenga terminal iliyoshirikiwa. |
| Kazi | Foleni ya kazi ya mradi, viambatisho, mapendekezo ya ufuatiliaji na idhini ya kukamilisha. |
| Ruhusa | Saraka zinazoshirikiwa, orodha ya ruhusa za mtandao na njia ya ukaguzi. |
| Zana | Zana zilizowekwa kwenye picha ya mradi, Uwezo uliowekwa katika vikundi, Lugha, Wasimamizi wa Vifurushi, Huduma, Uhandisi wa Kugeuza. Kila zana inaweza kuwa **Chaguomsingi**, **Imewashwa** au **Imezimwa**; **Chaguomsingi** hufuata chaguomsingi zako maalum za kimataifa na kisha chaguomsingi za programu za Deepsand. Zana za katalogi zimezimwa kwa chaguomsingi, onyesho la picha limewashwa, na kubadilisha zana hutengeneza picha upya. |
| Siri | Thamani zilizosimbwa zilizoingizwa kama vigeu vya mazingira mwanzoni. |
| Shughuli | Hoja kamili za `docker run`, logi ya ujenzi na majaribio yaliyozuiwa ya kutoka. |

## Hatua zinazofuata

- [Jinsi sandbox inavyofanya kazi](./security)
- [Maswali yanayoulizwa mara kwa mara](./faq)
