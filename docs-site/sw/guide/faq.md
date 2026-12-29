---
title: Maswali yanayoulizwa mara kwa mara
description: Majibu mafupi kuhusu miradi, ruhusa, data na masasisho.
outline: false
aside: false
---

# Maswali yanayoulizwa mara kwa mara

Chagua kategoria ili kuifungua. Kila sehemu inaweza kufungwa tena.

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">Faragha, faili, na data</span>
<span class="faq-topic-copy">Kile kisanduku cha mchanga kinaweza kuona, ambapo mazungumzo yako yanaishi, na ruzuku inabadilikaje.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Mifano, funguo, na siri</span>
<span class="faq-topic-copy">Kuchagua mwanamitindo, kulipa kidogo, juhudi ya kufikiri, na kuweka kitambulisho nje ya maombi ya mfano.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Kuendesha miradi na Docker</span>
<span class="faq-topic-copy">Docker ahueni, matumizi ya nje ya mtandao, na kwa nini sanduku la mchanga au Docker Desktop linalala.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">Muhtasari na ruhusa</span>
<span class="faq-topic-copy">Muhtasari wa msaidizi, fomu za maswali, na maombi ambayo yanashikilia sanduku la mchanga.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal na kuacha</span>
<span class="faq-topic-copy">Mipya, kunakili na kukatiza, viambatisho, na kuondoka bila mchakato uliofichwa.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">Sasisho, zana, na usalama</span>
<span class="faq-topic-copy">Kusasisha programu, kwa kutumia mstari wa amri, na kuripoti tatizo la usalama kwa kuwajibika.</span>
</a>
<a class="faq-topic" href="#tasks-agents-and-appearance">
<span class="faq-topic-number">07</span>
<span class="faq-topic-title">Majukumu, mawakala, na mwonekano</span>
<span class="faq-topic-copy">foleni za kazi, ukaguzi wa kukamilisha unaodhibitiwa na mwenyeji, subagents, mandhari na athari za sauti.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">Faragha, faili, na data</h2></summary>
<div class="faq-category-body">

### Je, DeepCode huona saraka yangu ya nyumbani?

Hapana. Sanduku la mchanga huona saraka ya mradi katika `/workspace` na saraka unazotoa kwa uwazi. Mfumo mwingine wa faili wa mwenyeji haujawekwa.

### Ni nini hufanyika ninapoidhinisha ombi la saraka?

Deepsand anaongeza saraka kama ruzuku, inaunda tena kontena na mlima mpya uliowekwa, na kuanzisha tena kipindi cha DeepCode. Sanduku la mchanga linaloendesha haliwezi kupata sehemu ya kufunga bila kuundwa upya.

### Mazungumzo yangu yamehifadhiwa wapi?

Historia ya mazungumzo, vipindi, viambatisho na ujuzi uliozalishwa huishi katika kiwango cha kila mradi Docker. Folda ya mradi kwenye diski ina msimbo na faili zako pekee.

Kuondoa mradi kutoka Deepsand hakufuti kiasi hicho. Kufuta data ya mradi DeepCode huondoa sauti lakini huacha folda ya mradi bila kuguswa.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Mifano, funguo, na siri</h2></summary>
<div class="faq-category-body">

### Vifunguo na siri za API zimehifadhiwa wapi?

Siri zimesimbwa kwa mapumziko na ufunguo unaoshikiliwa na funguo za mfumo wa uendeshaji, na hudungwa kwenye kisanduku cha mchanga kama vigezo vya mazingira tu inapoanza. Kiolesura kinaonyesha majina na urefu, kamwe si maadili yaliyohifadhiwa.

Vitambulisho vinaweza pia kurithiwa kutoka kwa usanidi wako wa DeepCode. Hazijanakiliwa kwenye folda ya mradi.

### Siri hutumwa kwa mfano?

Siri za mradi zinazojulikana na ufunguo wa API hubadilishwa na `[SECRET REDACTED]` katika ombi la muundo kabla ya kuondoka kwenye sanduku la mchanga. Faili za maandishi ambazo Deepsand hunakili zimerekebishwa kwa njia ile ile. Hili hupata ajali ya kawaida ambapo wakala anatoa mwangwi wa tokeni au kuambatisha faili ya `.env`, lakini sio dhamana: maadili yaliyobadilishwa au mafupi sana, faili za binary au zilizoshinikizwa, na maombi ambayo hayapitii kwa mteja wa mfano bado yanaweza kupitia. Maudhui ya faili ya nafasi ya kazi yanarekebishwa wakati inapoingia ombi la mfano; faili kwenye diski haijabadilishwa, kwa hivyo zana za ndani bado zinaweza kuitumia.

### Je, kila mradi unaweza kutumia modeli tofauti?

Ndiyo. Mradi unaweza kurithi usanidi wa seva pangishi au kubatilisha muundo, URL msingi na vitambulisho katika mipangilio yake yenyewe. Kiteuzi cha kichwa kinaweza pia kuchagua mfano wa mradi; **Ahirisha kusanidi** inamaanisha kuwa mradi haubandiki moja.

### Je, ni modeli gani nitumie ili kupunguza gharama?

Tumia muundo wa flash kwa kazi nyingi. Deepsand chaguomsingi kwa `deepseek-v4-flash`, ambayo ni chaguo la bei nafuu kwa kuweka coding kila siku, maelezo na marekebisho. Hifadhi `deepseek-v4-pro` kwa kazi ambapo flash inatatizika kwa uwazi au unahitaji uwezo wake wa ziada, kwa sababu muundo wa kitaalamu unagharimu zaidi kuendesha.

Badilisha miundo kutoka kwa kichwa cha mradi au kwa `/model` katika terminal ya DeepCode. Ikiwa unajaribu Deepsand kwa mara ya kwanza, anza na flash na nenda kwa mtaalamu pekee wakati una kazi inayohitaji.

### Je, ni beji gani ya bei ya juu kwenye kichwa?

Wakati mradi unatumia DeepSeek mwenyewe API endpoint (`api.deepseek.com`), kichwa kinaonyesha **Bei ya kuongezeka kwa DeepSeek** wakati wa madirisha ya kilele cha DeepSeek na **DeepSeek mbali-kilele** vinginevyo. Madirisha ya kilele ni 01:00–04:00 UTC na 06:00–10:00 UTC siku za wiki; wikendi na sikukuu za umma za Uchina hazina kilele, ingawa kalenda ya likizo ya Kichina haijafuatiliwa. Miradi inayotumia URL msingi ya mtoa huduma mwingine haionyeshi beji.

Elea juu ya beji kwa chati ya siku baada ya siku ya saa katika eneo lako la saa, au ubofye ili kuibandika. Nyakati hutumia fomu ya saa 12 AM/PM, dakika huonyeshwa tu wakati si sifuri, na kialama angavu kwenye safu mlalo ya leo huonyesha wakati wa sasa. Tazama [Vipengele vya Desktop](./desktop#deepseek-pricing-indicator).

### Kitelezi cha kufikiria hufanya nini?

Kitelezi cha kufikiria kiko karibu na kiteuzi cha mfano kwenye kichwa cha mradi. Inadhibiti ni hoja ngapi za mfano kabla ya kujibu.

| Acha | Nini maana yake |
| --- | --- |
| **Imezimwa** | Usifikiri kabla ya kujibu. Haraka zaidi, lakini kwa uangalifu mdogo. |
| **Haraka** | Fikra kidogo, kwa mabadiliko madogo yaliyoainishwa vyema. |
| **Imesawazishwa** | Kufikiri kwa wastani. Kituo cha kati na chaguo-msingi cha busara kwa kazi halisi. |
| **Kina** | Fikiri kwa bidii kadri mfano unavyoweza. Polepole na ghali zaidi. |
| **Chaguomsingi** | Ahirisha kwa mwenyeji `settings.json`; ikiwa haisemi chochote, DeepCode inarudi kwa Mizani. |

Weka kitelezi kwenye **Imesawazishwa** kwa kazi nyingi. Ni mpangilio wa kati, na unatoa matokeo mazuri bila kulipia hoja polepole zaidi na ya gharama kubwa kwa kila ombi. Hamishia kwa **Kina** kwa matatizo magumu tu, na utumie **Imezimwa** au **Haraka** kwa ndogo, mabadiliko yanayotabirika.

### Je, Deepsand hufanya kazi na DeepSeek pekee?

Hapana. DeepSeek ndio chaguomsingi kwa sababu ndio kielelezo na mwisho wa meli Deepsand na, lakini Deepsand husanidi DeepCode CLI kwa jina la mfano, URL ya msingi na kitufe cha API. Unaweza kuielekeza kwa mtoa huduma mwingine anayefichua API CLI anaweza kupiga simu, kawaida mwisho unaoendana na OpenAI.

Weka URL ya msingi ya mtoa huduma na muundo katika **Mipangilio → Kitambulisho**, au katika kitambulisho cha mradi mwenyewe, na uhifadhi ufunguo wa mtoa huduma huyo wa API mahali pamoja. Sera ya mtandao ya sandbox lazima pia iruhusu mwisho wa mtoaji.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Miradi inayoendesha na Docker</h2></summary>
<div class="faq-category-body">

### Je, ikiwa Docker Desktop haifanyi kazi au ameacha kujibu?

Deepsand haiwezi kuanzisha sanduku la mchanga bila injini ya Docker. Ikiwa Docker Desktop imesimamishwa, kubonyeza **Kimbia** kuliwasha na kungoja injini; ukanda wa hali unasema inaanza badala ya kukuuliza uanzishe daemoni mwenyewe. Deepsand hukagua tena wakati dirisha linarejesha umakini.

Wakati mwingine Docker Desktop bado inafanya kazi lakini injini yake imekoma kujibu. Kuanzisha upya Deepsand hakusuluhishi hilo; Docker Desktop yenyewe inahitaji kuanzishwa upya.

Docker pia inaweza kujibu ndege yake ya udhibiti (`version`, `ps`, `create`) huku safu yake ya kushiriki faili ikiacha kuhudumia simu ya `docker cp` nyuma ya uchunguzi wa mlima wa Deepsand. Uchunguzi unasubiri sekunde 15 na kisha kuripoti wakati wa kukimbia wa kontena kama haujibu badala ya kulaumu saraka. Deepsand huzuia usafishaji wa kontena kufanya kazi wakati mwanzo unaendelea, kwa hivyo kuondoa kontena iliyochakaa hakuwezi kuendesha uchunguzi na kuweka safu sawa.

- **Tumia kidhibiti cha ndani ya programu kinapoonekana.** Ikiwa Deepsand atagundua Docker Desktop, inaonyesha **Anzisha upya Docker Desktop…** katika ukanda wa hali au onyo la terminal. Udhibiti huo huwasha tena injini ya Docker, ikijumuisha mchakato wa WSL unaotumia kwenye Windows, na subiri hadi chombo kiweze kuanza tena.
- **Windows:** bofya-kulia Docker nyangumi katika eneo la arifa na uchague **Anzisha upya**. Ikiwa chaguo hilo halipo, fungua Docker Desktop, chagua **Tatua**, basi **Anzisha upya Docker Desktop**.
- **macOS:** bofya Docker nyangumi kwenye upau wa menyu na uchague **Anzisha upya**.
- **Linux:** fungua menyu ya Docker Desktop, chagua **Tatua**, basi **Anzisha upya Docker Desktop**. Ikiwa unatumia Docker Engine badala ya Docker Desktop, kuanzisha upya huduma yake, kwa mfano `sudo systemctl restart docker`.

Kuanzisha upya Docker Desktop kunamaliza kila kontena kwenye mashine, ikijumuisha kontena zisizohusiana na Deepsand. Deepsand inatoa kuanzisha upya lakini haifanyi moja kwa moja. Tazama [Hati za Docker za utatuzi](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) kwa menyu mahususi ya jukwaa.

Kwenye Windows, Docker Desktop inahitaji Windows 10 22H2 (jenga 19044) au mpya zaidi. Ikiwa Deepsand ataonya kuwa muundo huu hautumiki au kwamba seva pangishi ina historia ya kuzimwa bila kutarajiwa, hilo ni tatizo la mwenyeji badala ya kushindwa kwa mradi; `deepsandctl doctor` huchapisha muundo wa Windows, rekodi za hivi karibuni za kuzimwa bila kutarajiwa na ukaguzi wa mwisho wa hitilafu. Onyo hilo halizuii mwanzo na linaweza kuzimwa katika **Mipangilio → Jumla → Tabia**.

### Je, nitafanyaje miradi irudi wakati Deepsand inafunguliwa?

Swichi mbili katika **Mipangilio → Jumla → Tabia** kudhibiti uanzishaji:

- **Rejesha miradi inapozinduliwa** (zimezimwa kwa chaguomsingi) huanzisha miradi ambayo ilikuwa ikiendeshwa Deepsand ilipofungwa mara ya mwisho. Mabadiliko ya kila mradi **Katika uzinduzi** katika **Ruhusa** huanzisha mradi huo pekee.
- **Endelea kiotomatiki unapoanza** (kwa chaguomsingi) hutuma `/continue` wakati mwanzo wowote unapoanza tena mazungumzo ya awali na `--last`, kwa hivyo kazi ambayo haijakamilika inaweza kuendelea bila haraka.

Kabla ya kutuma `/continue`, Deepsand anasoma hali ya kipindi cha DeepCode kutoka kwa kiasi cha mradi. Inaendelea zamu ambayo haijakamilika (`processing`, `pending` au `failed`). Kazi ya `completed` imesalia peke yake, `interrupted` anarekodi kusimama kwa makusudi, na kipindi cha kusubiri jibu lako (`waiting_for_user`, `ask_permission`, `permission_denied`) haijapewa zamu ya sintetiki. Pia kurukwa wakati hakuna mazungumzo ya awali, uliposimamisha mchezo wa mwisho mwenyewe (`Ctrl+T`, `Esc`, **Acha**, au **Sitisha uendeshaji wa wakala**), wakati jibu ibukizi lililorejeshwa tayari limewekwa kwenye foleni, wakati kikao kimekaa kwa haraka ya GUI iliyorejeshwa, au wakati ruhusa au dirisha ibukizi la onyesho la kukagua linasubiri jibu lako. Deepsand inasubiri hadi CLI iliyorejeshwa iwe imepakia ingizo lake la haraka kabla ya kuwasilisha `/continue` au jibu lililowekwa kwenye foleni, na hushikilia ingizo lililochapwa hadi uwasilishaji huo ukamilike. Kila mradi unaweza kubatilisha mpangilio wa kimataifa wa kuendelea kiotomatiki katika **Ruhusa → Inapozinduliwa** (**Tumia mpangilio wa kimataifa**, **Endelea kila wakati** au **Kamwe usiendelee kiotomatiki**). Kuendelea kiotomatiki huanzisha visanduku vya mchanga na huenda ikatumia tokeni za kielelezo, ili mpangilio wa kimataifa uweze kuzimwa.

### Je, ninaweza kutumia Deepsand bila ufikiaji wa mtandao?

Mfano unahitaji mwisho wake. Kwa hali ya mtandao ya `none`, mwisho huo pekee ndio unaoweza kufikiwa kupitia seva mbadala ya Deepsand. Usakinishaji wa vifurushi na ufikiaji mwingine wa mtandao hautafaulu isipokuwa utaruhusu wapangishaji wanaohitaji.

### Kwa nini sanduku la mchanga lilisitishwa au Docker Desktop alilala?

Baada ya dakika tano za utulivu Deepsand husitisha kisanduku cha mchanga ili kuokoa CPU. Baada ya dakika thelathini za utulivu, wakati kila sanduku la mchanga tayari limesitishwa, husimama Docker Desktop ili kuweka kumbukumbu ya VM. Kuingiliana na kidirisha ibukizi huhesabiwa kama shughuli, kwa hivyo kusoma au kujaza moja hakusababishi kipima muda cha kutofanya kitu. Orodha ya mradi inaonyesha **bila kazi** au **uliofanyika**, na hali ya Docker inaonyesha **Docker amelala** na kitufe cha Anza; Run inayofuata inaiamsha kiotomatiki.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">Muhtasari na ruhusa</h2></summary>
<div class="faq-category-body">

### Muhtasari wa HTML na onyesho la picha ni nini?

Wanaruhusu msaidizi aonyeshe kitu kwenye dirisha la Deepsand badala ya kukielezea kwenye terminal pekee: nakala ya ukurasa tuli, picha ya skrini, chati, au jukwa la picha. Onyesho la picha limewashwa kwa chaguo-msingi; Uhakiki wa HTML umezimwa kwa chaguomsingi. Kila moja ina majibu matatu katika **Zana → Kiolesura cha wakala**: **Chaguomsingi**, **Imewashwa** na **Imezimwa**. **Chaguomsingi** inafuata chaguomsingi lako maalum la kimataifa katika **Mipangilio → Wakala → Mipangilio mipya ya mradi**, kisha Deepsand chaguo-msingi iliyojengwa ndani, na chaguo la mradi mwenyewe la **Imewashwa** au **Imezimwa** limeshinda.

Onyesho la kuchungulia la HTML husafishwa kwenye seva pangishi, halitumii JavaScript, na haliwezi kupakia kurasa za mbali au faili kutoka kwa kompyuta yako. Onyesho la kukagua picha linakubali PNG, JPEG, GIF na WebP kutoka kwa mradi au folda iliyoshirikiwa. Jukwaa linaweza kushikilia hadi picha 12, zinazoweza kuvinjariwa kwa mishale, nukta au vitufe vya mishale.

Kwa vidhibiti vya hakiki vya kawaida, msaidizi anaweza kuongeza vifungo, nyanja za maandishi, uwanja wa picha na uwanja wa faili, na aina yoyote ya hakikisho inaweza kubeba fomu fupi ya swali: maoni moja ya hiari au mfululizo wa maswali yaliyowasilishwa pamoja. Ni za hiari, na lebo zao ni maneno ya msaidizi mwenyewe. Isipokuwa ni ukaguzi wa kazi ya picha: Deepsand anatoa vibonye vyake vya kudumu vya **Tia alama kuwa kazi imekamilika** na **Tia alama kuwa kazi haijakamilika**, na msaidizi hutoa tu kitambulisho cha kazi. Sehemu za picha na faili zinakubali kiteua asili au kushuka; folda iliyodondoshwa inaweza kupewa ufikiaji wa kusoma au kusoma / kuandika, au kunakiliwa kwenye folda ya muda ya sandbox inayoingia. Jibu la onyesho la kukagua sio ruhusa: halitoi folda, mahali pa kufika mtandao au siri. Tumia menyu ya **…** ili kukomesha uendeshaji wa wakala wa sasa au kuzuia uwezo wa kuonyesha kwa mradi; kuzuia ni mwisho hadi ukiwashe tena kwenye Zana. Tazama [Vipengele vya Desktop](./desktop) kwa mtiririko kamili.

### Kwa nini vitufe ndani ya hakikisho la HTML havifanyi chochote?

Wao ni sehemu ya ukurasa tuli, si vidhibiti vya moja kwa moja. JavaScript imezimwa kimakusudi, kwa hivyo wakala hawezi kutekeleza msimbo katika dirisha la upendeleo la Deepsand. Ikiwa msaidizi anataka chaguo, lazima iongeze vitufe vinavyotolewa na mpangishaji, sehemu za maandishi au fomu ya swali chini ya hakikisho; hizo ni vidhibiti vinavyotuma jibu.

### Je, nini kitatokea kwa ombi la kuchungulia wazi au ombi la ruhusa wakati Deepsand inapofungwa?

Deepsand huihifadhi. Kwenye Run inayofuata itaendelea na mazungumzo ya mwisho na kufungua tena dirisha ibukizi kwa kidokezo cha **Imerejeshwa kutoka kwa kikao cha awali**. Kuijibu kunarudisha uamuzi kwenye mazungumzo hayo yaliyorejeshwa; simu ya zamani ya chombo cha chombo haitumiki tena, kwa hivyo dirisha ibukizi halifunguki tena baada ya kulijibu. Deepsand inasubiri hadi CLI iliyorejeshwa iripoti kwamba ingizo lake la haraka liko tayari, kisha huwasilisha jibu lililowekwa kwenye foleni na kujaribu tena ikiwa wasilisho la kwanza limeunganishwa, kwa hivyo kazi haijapotea na mchakato uliosimamishwa. Ingizo lililochapwa wakati wa uwasilishaji linashikiliwa na kuwasilishwa baadaye. Jibu ibukizi lililorejeshwa halifuatiwi na kiotomatiki `/continue`; jibu tayari ni muendelezo.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Terminal na kuacha</h2></summary>
<div class="faq-category-body">

### Je, ninawezaje kuongeza laini mpya kwa kidokezo?

Bonyeza `Shift+Enter` au `Ctrl+J` unapotaka mapumziko. `Enter` pekee ndiye anayetuma kidokezo. Maandishi yaliyobandikwa ya mistari mingi huingizwa na vipasua vyake vikiwa sawa badala ya kutumwa mstari mmoja kwa wakati mmoja.

### Ctrl+C hufanya nini sasa?

Inakili uteuzi wa terminal. Bila uteuzi haifanyi chochote, na haikatishi kamwe. Tumia `Ctrl+T` kukatiza zamu inayoendelea au amri; `Esc` pia hukatiza zamu ya mtindo wa sasa. `Ctrl+Shift+C` ni njia nyingine ya mkato ya nakala.

Kukatiza zamu pia huondoa ombi lolote la ruhusa au ombi la kukagua zamu ambayo ilikuwa imewashwa, ili dirisha ibukizi lisionyeshe mazungumzo yaliyoiomba.

### Je, ninatafutaje terminal?

Bonyeza `Ctrl+F`. Upau wa kupata hufungua juu ya terminal na kuzingatia kibodi; kuandika huangazia kila mechi katika urudishaji nyuma na huonyesha nafasi ya sasa na jumla. `Enter` inahamia kwenye mechi inayofuata, `Shift+Enter` hadi iliyotangulia, na `Esc` hufunga upau na kurudisha umakini mahali ulipokuwa hapo awali. Kufungua au kufunga bar hakubadilishi ukubwa wa terminal.

`Ctrl+Delete` na `Ctrl+Backspace` futa neno linalofuata au lililotangulia katika mukhtasari na katika majibu ya swali lisilolipishwa. Ukibonyeza `Up` ili kuvinjari historia ya haraka na kisha `Down` nyuma nyuma ya ingizo jipya zaidi, rasimu yoyote ambayo haijatumwa uliyokuwa ukiandika imerejeshwa.

### Ninaweza kutumia ganda la kawaida?

Ndiyo. Juu ya terminal, badilisha kutoka **Wakala** hadi **Shell**. Hali ya Shell hufungua `bash -l` kama mtumiaji wa sandbox kwenye chombo kinachoendesha, na mradi katika `/workspace` na ruzuku sawa. Ni muhimu kwa kukagua faili au kuendesha amri bila kuuliza mfano. Wakala huweka mchakato na mazungumzo yake mwenyewe, na kubadili nyuma hupaka rangi upya badala ya kuiacha wazi. Ganda bado liko ndani ya mzizi wa kusoma pekee na mpaka wa ruhusa, kwa hivyo hauwezi kusakinisha vifurushi au kufikia chochote ambacho chombo hakina.

### Ninaambatishaje picha ya skrini au faili?

Buruta faili moja au zaidi au folda kwenye terminal, au ubandike picha ya skrini au faili ukitumia `Ctrl+V`. Deepsand inaingiza njia ya kisanduku cha mchanga kwenye kidokezo kama maandishi; ihakiki na ubonyeze `Enter` ili kutuma. Faili iliyo ndani ya mradi au folda iliyotolewa inarejelewa ambapo sanduku la mchanga tayari linaiona. Faili ndogo kutoka popote pengine inakiliwa kwenye folda ya muda mfupi inayoingia baada ya kuthibitisha, na chaguo la **Usinionye tena** liko ndani ya **Mipangilio → Jumla → Tabia**. Folda iliyodondoshwa hufungua chaguo kati ya ruzuku ya kusoma, ruzuku ya kusoma/kuandika, kunakili ndani, au kughairi; kughairi huacha maandishi ya kidokezo mahali pake.

Faili kubwa zaidi ya 64 MiB huenda kwenye folda ya viambatisho vinavyoungwa mkono na diski ya sandbox katika hali yake ya kudumu badala ya inayoungwa mkono na RAM `/tmp`. Faili za 128 MiB au zaidi zinaonyesha ukubwa wao na kuomba uthibitisho kabla ya kunakili; mazungumzo sawa hushughulikia swali la mradi wa nje wakati zote zinatumika. Faili zilizobandikwa au zilizochaguliwa zimewekwa alama ya 25 MB. Faili kubwa sana iliyowekwa kwenye folda ya mradi tayari inaonekana kwa `/workspace` na haihitaji nakala hata kidogo.

### Je, nitaachaje Deepsand kabisa?

Tumia kitufe cha kuwasha/kuzima kilicho chini ya utepe wa kushoto na uchague **Acha kwa Kompyuta ya Mezani**. Huondoa aikoni ya trei, kufunga dirisha na kusimamisha masanduku ya mchanga, hata wakati **karibu na tray** imewashwa. Menyu sawa ina **Punguza kwa Tray** na Docker kitendo ambacho kinaanza au kuanzisha upya Docker Desktop. Kuacha pia kunaacha Docker Desktop kwa chaguomsingi, baada ya sanduku za mchanga kusimamishwa na tu wakati hakuna chombo kingine kinachoendesha, kwa hivyo VM haibaki mkazi; **Mipangilio → Jumla → Inafunga → Acha Docker Desktop Deepsand inapojiondoa** huizima. Trei ya **Acha na usimamishe masanduku ya mchanga** inafuata kanuni sawa. Kitufe cha kawaida cha kufunga kinafuata **Mipangilio → Jumla → Inafungwa** badala yake.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">Sasisho, zana, na usalama</h2></summary>
<div class="faq-category-body">

### Je, ninasasisha vipi Deepsand?

Fungua **Mipangilio**, kisha **Sasisho**, na uangalie toleo jipya zaidi. Toleo hutengeneza sasisho zilizotiwa saini za upakuaji na kuanzisha upya programu baada ya kusakinisha. Kusakinisha sasisho huacha kuendesha sandbox.

### Kuna kiolesura cha mstari wa amri?

Ndiyo. `deepsandctl` hutoa amri zisizo na kichwa kama vile `doctor`, `plan`, `run`, `watch`, `requests` na `network`. Programu ya eneo-kazi na CLI hushiriki msimbo sawa wa sera katika `deepsand-core`.

### Je, ninawezaje kuripoti suala la usalama?

Usifungue suala la umma kwa tatizo la usalama. Wasiliana na watunzaji kwa faragha kupitia kituo cha kuripoti usalama cha hazina na ujumuishe maelezo ya kutosha ili kuzaliana tatizo.

</div>
</details>

<details id="tasks-agents-and-appearance" class="faq-category">
<summary><h2 class="faq-category-title">Kazi, mawakala, na mwonekano</h2></summary>
<div class="faq-category-body">

### Je, ninapangaje foleni kazi kwa wakala?

Fungua kichupo cha **Kazi**, andika kazi katika mtunzi na uchague **Tuma kiotomatiki** ikiwa wakala anafaa kuianzisha mara tu inapotolewa. Unaweza kuambatisha faili au folda, kuhariri au kupanga upya majukumu, kujibu swali la wakala, na kukubali au kuondoa kazi za ufuatiliaji zilizopendekezwa. Foleni ni data ya wakala, si ruhusa: hakuna kitu katika kazi kinachoweza kupanua kile ambacho sanduku la mchanga linaweza kufikia. Tazama [Kazi na idhini ya kukamilisha](./desktop#tasks-and-completion-approval).

### Vifungo vya kukagua kazi na idhini ya picha ni nini?

Picha inapomaliza kazi inayoendelea, Deepsand inaweza kuonyesha vibonye vyake visivyobadilika vya **Tia alama kuwa kazi imekamilika** na **Tia alama kuwa kazi haijakamilika** chini ya picha. Lebo zao na mitindo ya kijani/nyekundu inadhibitiwa na Deepsand, si msaidizi, ambayo hutoa tu kitambulisho cha kazi. Kamilisha alama za kazi iliyofanywa; haijakamilika huifungua na kuzuia zana ya mratibu `deepsand_task_complete` kwa kazi hiyo hadi uidhinishe ukaguzi wa baadaye.

Chagua **Mipangilio → Wakala → Kukamilika kwa kazi** ili kufanya **Ruhusu kukamilika kwa kimya** (chaguo-msingi) au **Inahitaji idhini ya picha** iwe chaguomsingi ya kimataifa. Kila kazi inaweza kuibatilisha kwa kiteuzi chake **Kukamilika**. Mbofyo wa ukaguzi wa kazi kamwe sio ruzuku ya ruhusa; inasasisha tu orodha ya kazi.

### Kichupo cha Mawakala ni nini?

Inaonyesha wakala mkuu wa DeepCode na mawakala wadogo inayoendesha ndani ya mchakato sawa wa CLI. Mti huorodhesha hali na matumizi ya tokeni, na unaweza kufungua nakala za kusoma tu kwa mawakala kadhaa. Kuchagua wakala hulenga terminal iliyoshirikiwa kwenye kipindi hicho; haianzishi wakala wa pili. Subjenti hurithi kisanduku sawa cha mradi na ruhusa na haziwezi kutoa ufikiaji wa ziada.

### Je, ninabadilishaje mandhari au kuwasha athari za sauti?

Fungua **Mipangilio → Mandhari** ili kuchagua Usiku wa manane, Machweo ya Pipi, Mchana, Frutiger Aero, Sunset Ember, T-Rex Runner au Vaporwave Sunset. Mandhari hutumika mara moja, na **Mwendo wa mada** au **Kasi ya uhuishaji** inaweza kupunguza au kuondoa uhuishaji wa mapambo. Mandhari ya Vaporwave pia yana ubao, kasi ya upeo wa macho (60–160 BPM) na vidhibiti vya skanisho vya CRT.

Fungua **Mipangilio → Athari za sauti** ili kuwezesha sauti za tahadhari (zimezimwa kwa chaguomsingi), chagua sauti na sauti kwa kila tukio, pakia sauti maalum hadi MB 8 kwa kila faili, na punguza uchezaji hadi unapokuwa mbali na kibodi, wakati dirisha halijazingatiwa, au zote mbili. Mandhari na sauti ni mapendeleo ya ndani na kamwe usibadilishe kisanduku cha mchanga.

</div>
</details>

<script setup>
import { onBeforeUnmount, onMounted } from "vue";

function openHashedCategory() {
  const hash = window.location.hash;
  if (!hash) return;
  const target = document.querySelector(hash);
  const category = target?.closest?.("details.faq-category");
  if (category instanceof HTMLDetailsElement) category.open = true;
}

onMounted(() => {
  openHashedCategory();
  window.addEventListener("hashchange", openHashedCategory);
});

onBeforeUnmount(() => {
  window.removeEventListener("hashchange", openHashedCategory);
});
</script>
