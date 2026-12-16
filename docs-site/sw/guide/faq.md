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
<span class="faq-topic-title">Faragha, faili na data</span>
<span class="faq-topic-copy">Nini sanduku la mchanga linaweza kuona, mahali ambapo mazungumzo yako yanaishi, na ruzuku inabadilika nini.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Mifano, funguo, na siri</span>
<span class="faq-topic-copy">Kuchagua kielelezo, kulipa kidogo, juhudi za kufikiri, na kuweka hati tambulishi nje ya maombi ya mfano.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Running miradi na Docker</span>
<span class="faq-topic-copy">Docker ahueni, matumizi ya nje ya mtandao, na kwa nini sandbox au Docker Desktop inalala.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">Muhtasari na ruhusa</span>
<span class="faq-topic-copy">Muhtasari wa msaidizi, fomu za maswali, na maombi ambayo yanashikilia kisanduku cha mchanga.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal na kuacha</span>
<span class="faq-topic-copy">Mipya, kunakili na kukatiza, viambatisho, na kuondoka bila mchakato uliofichwa.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">Usasisho, zana na usalama</span>
<span class="faq-topic-copy">Kusasisha programu, kwa kutumia safu ya amri, na kuripoti tatizo la usalama kwa kuwajibika.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">Faragha, faili na data</h2></summary>
<div class="faq-category-body">

### Je, DeepCode huona saraka yangu ya nyumbani?

Hapana. Sanduku la mchanga huona saraka ya mradi katika `/workspace` na saraka unazotoa kwa uwazi. Mfumo mwingine wa faili wa mwenyeji haujawekwa.

### Ni nini hufanyika ninapoidhinisha ombi la saraka?

Deepsand huongeza saraka kama ruzuku, hutengeneza tena kontena na kipachiko kipya kilichoambatishwa, na kuanzisha tena kipindi cha DeepCode. Sanduku la mchanga linaloendesha haliwezi kupata sehemu ya kufunga bila kuundwa upya.

### Mazungumzo yangu yamehifadhiwa wapi?

Historia ya mazungumzo, vipindi, viambatisho na ujuzi unaozalishwa huishi katika kiwango cha kila mradi cha Docker. Folda ya mradi kwenye diski ina msimbo na faili zako pekee.

Kuondoa mradi kutoka Deepsand hakufuti kiasi hicho. Kufuta data ya DeepCode ya mradi huondoa sauti lakini huacha folda ya mradi bila kuguswa.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Mifano, funguo na siri</h2></summary>
<div class="faq-category-body">

### Funguo na siri za API zimehifadhiwa wapi?

Siri husimbwa kwa njia fiche zikiwa zimepumzika kwa ufunguo unaoshikiliwa na hifadhi ya vitufe vya mfumo wa uendeshaji, na hudungwa kwenye kisanduku cha mchanga kama vigeuzo vya mazingira tu inapoanza. Kiolesura kinaonyesha majina na urefu, kamwe si maadili yaliyohifadhiwa.

Kitambulisho kinaweza pia kurithiwa kutoka kwa usanidi wa mwenyeji wako DeepCode. Hazijanakiliwa kwenye folda ya mradi.

### Siri hutumwa kwa mfano?

Siri za mradi zinazojulikana na ufunguo wa API hubadilishwa na `[SECRET REDACTED]` katika ombi la mfano kabla ya kuondoka kwenye sanduku la mchanga. Faili za maandishi ambazo Deepsand hunakili ndani yake zimerekebishwa kwa njia ile ile. Hii hupata ajali ya kawaida ambapo wakala anarudia ishara au kuambatisha faili ya `.env`, lakini sio hakikisho: thamani zilizobadilishwa au fupi sana, faili za binary au zilizobanwa, na maombi ambayo hayapitii kwa mteja wa mfano bado yanaweza kupitia. Maudhui ya faili ya nafasi ya kazi yanarekebishwa wakati inapoingia ombi la mfano; faili kwenye diski haijabadilishwa, kwa hivyo zana za ndani bado zinaweza kuitumia.

### Je, kila mradi unaweza kutumia modeli tofauti?

Ndiyo. Mradi unaweza kurithi usanidi wa seva pangishi au kubatilisha muundo, URL msingi na vitambulisho katika mipangilio yake yenyewe. Kiteuzi cha kichwa kinaweza pia kuchagua mfano wa mradi; **Ahirisha kusanidi** inamaanisha kuwa mradi haubandiki moja.

### Je, ni modeli gani nitumie ili kupunguza gharama?

Tumia muundo wa flash kwa kazi nyingi. Deepsand chaguomsingi hadi `deepseek-v4-flash`, ambayo ni chaguo nafuu zaidi kwa usimbaji wa kila siku, maelezo na uhariri. Hifadhi `deepseek-v4-pro` kwa kazi ambapo flash inatatizika kwa uwazi au unahitaji uwezo wake wa ziada, kwa sababu mfano wa pro unagharimu zaidi kuendesha.

Badilisha miundo kutoka kwa kichwa cha mradi au na `/model` kwenye terminal ya DeepCode. Ikiwa unajaribu Deepsand kwa mara ya kwanza, anza na flash na nenda kwa mtaalamu pekee wakati una kazi inayohitaji.

### Kitelezi cha kufikiria hufanya nini?

Kitelezi cha kufikiria kiko karibu na kiteuzi cha mfano kwenye kichwa cha mradi. Inadhibiti ni hoja ngapi za mfano kabla ya kujibu.

| Acha | Nini maana yake |
| --- | --- |
| **Imezimwa** | Usifikiri kabla ya kujibu. Haraka zaidi, lakini kwa uangalifu mdogo. |
| **Haraka** | Fikra kidogo, kwa mabadiliko madogo yaliyoainishwa vyema. |
| **Imesawazishwa** | Kufikiri kwa wastani. Kituo cha kati na chaguo-msingi cha busara kwa kazi halisi. |
| **Kina** | Fikiri kwa bidii kadri mfano unavyoweza. Polepole na ghali zaidi. |
| **Chaguomsingi** | Ahirisha kwa mwenyeji `settings.json`; ikiwa haisemi chochote, DeepCode inarudi kwa Mizani. |

Weka kitelezi kwenye **Imesawazishwa** kwa kazi nyingi. Ni mpangilio wa kati, na unatoa matokeo mazuri bila kulipia hoja za polepole na za gharama kubwa kwa kila ombi. Hamisha hadi **Kina** kwa matatizo magumu tu, na utumie **Imezimwa** au **Haraka** kwa hariri ndogo zinazoweza kutabirika.

### Je, Deepsand inafanya kazi na DeepSeek pekee?

No. DeepSeek ndiyo chaguo-msingi kwa sababu ndiyo kielelezo na sehemu ya mwisho ya meli za Deepsand zenye, lakini Deepsand husanidi DeepCode CLI kwa jina la mfano, URL msingi na ufunguo wa API. Unaweza kuielekeza kwa mtoa huduma mwingine anayefichua API ambayo CLI inaweza kupiga, kwa kawaida ni sehemu ya mwisho inayooana na OpenAI.

Weka URL msingi na modeli ya mtoa huduma katika **Mipangilio**, au katika stakabadhi za mradi mwenyewe, na uhifadhi ufunguo wa API wa mtoa huduma huyo mahali pamoja. Sera ya mtandao ya sandbox lazima pia iruhusu mwisho wa mtoa huduma.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Kuendesha miradi na Docker</h2></summary>
<div class="faq-category-body">

### Je, ikiwa Docker Desktop haifanyi kazi au imeacha kujibu?

Deepsand haiwezi kuanzisha sanduku la mchanga bila injini ya Docker. Ikiwa Docker Desktop imesimamishwa, kubonyeza **Kimbia** kuiwashe na kungoja injini; ukanda wa hali unasema inaanza badala ya kukuuliza uanzishe daemoni mwenyewe. Deepsand hukagua tena dirisha linaporejesha umakini.

Wakati mwingine Docker Desktop bado inafanya kazi lakini injini yake imekoma kujibu. Kuanzisha tena Deepsand hakurekebisha hilo; Docker Desktop yenyewe inahitaji kuanzishwa upya.

Docker pia inaweza kujibu ndege yake ya udhibiti (`version`, `ps`, `create`) huku safu yake ya kushiriki faili ikiacha kutoa huduma ya simu ya `docker cp` nyuma ya uchunguzi wa mlima wa Deepsand. Uchunguzi unasubiri sekunde 15 na kisha kuripoti wakati wa kukimbia wa kontena kama haujibu badala ya kulaumu saraka. Deepsand huzuia usafishaji wa kontena usifanye kazi wakati mwanzo unaendelea, kwa hivyo kuondoa kontena iliyochakaa hakuwezi kuendesha uchunguzi na kuweka safu sawa.

- **Tumia kidhibiti cha ndani ya programu kinapoonekana.** Ikiwa Deepsand itatambua Docker Desktop, inaonyesha **Anzisha tena Docker Desktop...** katika ukanda wa hali au onyo la terminal. Udhibiti huo huwasha tena injini ya Docker, ikijumuisha mchakato wa WSL inaotumia kwenye Windows, na kusubiri hadi kontena lianze tena.
- **Windows:** bofya kulia nyangumi Docker katika eneo la arifa na uchague **Anzisha upya**. Ikiwa chaguo hilo halipo, fungua Docker Desktop, chagua **Tatua**, kisha **Anzisha tena Docker Desktop**.
- **macOS:** bofya nyangumi Docker kwenye upau wa menyu na uchague **Anzisha upya**.
- **Linux:** fungua menyu ya Docker Desktop, chagua **Tatua**, kisha **Anzisha tena Docker Desktop**. Ikiwa unatumia Docker Engine badala ya Docker Desktop, anzisha upya huduma yake, kwa mfano `sudo systemctl restart docker`.

Kuanzisha tena Docker Desktop humaliza kila kontena kwenye mashine, ikijumuisha kontena zisizohusiana na Deepsand. Deepsand inatoa kuanzisha upya lakini haifanyi moja kwa moja. Tazama [Hati za utatuzi wa Docker](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) kwa menyu mahususi ya jukwaa.

Kwenye Windows, Docker Desktop inahitaji Windows 10 22H2 (kujenga 19044) au mpya zaidi. Ikiwa Deepsand itaonya kuwa muundo huu hautumiki au kwamba seva pangishi ina historia ya kuzimwa bila kutarajiwa, hilo ni tatizo la mwenyeji badala ya kushindwa kwa mradi; `deepsandctl doctor` huchapisha muundo wa Windows, rekodi za hivi majuzi za kuzima bila kutarajiwa na ukaguzi wa mwisho wa hitilafu. Onyo halizuii mwanzo na linaweza kuzimwa katika **Mipangilio → Tabia**.

### Je, nitafanyaje miradi irudi wakati Deepsand inafunguliwa?

Swichi mbili katika uanzishaji wa udhibiti wa **Mipangilio → Tabia**:

- **Rejesha miradi inapozinduliwa** (zimezimwa kwa chaguo-msingi) huanza miradi ambayo ilikuwa ikiendeshwa wakati Deepsand ilipofungwa mara ya mwisho. Swichi ya **Katika uzinduzi** kwa kila mradi katika **Ruhusa** huanzisha mradi huo pekee.
- **Endelea kiotomatiki unapoanza** (imewashwa kwa chaguo-msingi) hutuma `/continue` wakati mwanzo wowote unaporejelea mazungumzo ya awali na `--last`, kwa hivyo zamu iliyokatizwa huanza bila kuuliza.

Kabla ya kutuma `/continue`, Deepsand inasoma hali ya kikao cha DeepCode kutoka kwa kiasi cha mradi. Inaendelea zamu ambayo haijakamilika (`processing`, `pending`, `interrupted` au `failed`). Jukumu la `completed` limesalia peke yake, na kipindi cha kusubiri jibu lako (`waiting_for_user`, `ask_permission`, `permission_denied`) hakipewi zamu ya sintetiki. Pia kurukwa wakati hakuna mazungumzo ya awali, wakati jibu ibukizi lililorejeshwa tayari limewekwa kwenye foleni, au wakati ruhusa au dirisha ibukizi la onyesho la kukagua linasubiri jibu lako. Kila mradi unaweza kubatilisha mpangilio wa kimataifa wa kuendelea kiotomatiki katika **Ruhusa → Inapozinduliwa** (**Tumia mpangilio wa kimataifa**, **Endelea kila wakati** au **Kamwe usiendelee kiotomatiki**). Kuendelea kiotomatiki huanzisha visanduku vya mchanga na huenda ikatumia tokeni za kielelezo, ili mpangilio wa kimataifa uweze kuzimwa.

### Je, ninaweza kutumia Deepsand bila ufikiaji wa mtandao?

Mfano unahitaji mwisho wake. Ukiwa na hali ya mtandao ya `none`, mwisho huo pekee ndio unaoweza kufikiwa kupitia proksi ya Deepsand. Usakinishaji wa vifurushi na ufikiaji mwingine wa mtandao hautafaulu isipokuwa utaruhusu wapangishaji wanaohitaji.

### Kwa nini sanduku la mchanga lilisitishwa au Docker Desktop ililala?

Baada ya dakika tano za utulivu Deepsand inasitisha kisanduku cha mchanga ili kuokoa CPU. Baada ya dakika thelathini za utulivu, wakati kila sanduku la mchanga tayari limesitishwa, husimamisha Docker Desktop ili kuachilia kumbukumbu ya VM. Kuingiliana na kidirisha ibukizi huhesabiwa kama shughuli, kwa hivyo kusoma au kujaza moja hakusababishi kipima muda cha kutofanya kitu. Orodha ya mradi inaonyesha **bila kazi** au **uliofanyika**, na hali ya Docker inaonyesha **Docker amelala** na kifungo cha Mwanzo; Run inayofuata inaiamsha kiotomatiki.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">Muhtasari na ruhusa</h2></summary>
<div class="faq-category-body">

### Muhtasari wa HTML na onyesho la picha ni nini?

Huruhusu msaidizi aonyeshe kitu kwenye dirisha la Deepsand badala ya kukielezea kwenye terminal pekee: nakala ya ukurasa tuli, picha ya skrini, chati, au jukwa la picha. Onyesho la picha limewashwa kwa chaguo-msingi; Uhakiki wa HTML umezimwa kwa chaguomsingi. Kila moja ina majibu matatu katika **Zana → Kiolesura cha wakala**: **Chaguomsingi**, **Imewashwa** na **Imezimwa**. **Chaguomsingi** hufuata chaguomsingi lako maalum la kimataifa katika **Mipangilio → Mipangilio mipya ya mradi**, kisha chaguomsingi iliyojengewa ndani ya Deepsand, na chaguo la mradi la **Imewashwa** au **Imezimwa** hushinda.

Onyesho la kuchungulia la HTML husafishwa kwenye seva pangishi, halitumii JavaScript, na haliwezi kupakia kurasa za mbali au faili kutoka kwa kompyuta yako. Onyesho la kukagua picha linakubali PNG, JPEG, GIF na WebP kutoka kwa mradi au folda iliyoshirikiwa. Jukwaa linaweza kushikilia hadi picha 12, zinazoweza kuvinjariwa kwa mishale, nukta au vitufe vya mishale.

Mratibu anaweza kuongeza vitufe, sehemu za maandishi, sehemu za picha na sehemu za faili, na aina yoyote ya onyesho la kukagua inaweza kubeba fomu ya swali fupi: maoni moja ya hiari au mfululizo wa maswali yaliyowasilishwa pamoja. Ni za hiari, na lebo zao ni maneno ya msaidizi mwenyewe. Sehemu za picha na faili zinakubali kiteua asili au kushuka; folda iliyodondoshwa inaweza kupewa ufikiaji wa kusoma au kusoma/kuandika, au kunakiliwa kwenye folda inayoingia ya muda ya sanduku la mchanga. Jibu la onyesho la kukagua sio ruhusa: haitoi kamwe folda, lengwa la mtandao au siri. Tumia menyu ya **…** ili kukomesha uendeshaji wa wakala wa sasa au kuzuia uwezo wa kuonyesha kwa mradi; kuzuia ni mwisho hadi ukiwashe tena kwenye Zana. Tazama [Vipengele vya Desktop](./desktop) kwa mtiririko kamili.

### Kwa nini vitufe ndani ya hakikisho la HTML havifanyi chochote?

Wao ni sehemu ya ukurasa tuli, si vidhibiti vya moja kwa moja. JavaScript imezimwa kimakusudi, kwa hivyo wakala hawezi kutekeleza msimbo katika dirisha la upendeleo la Deepsand. Ikiwa msaidizi anataka chaguo, ni lazima aongeze vitufe vinavyoonyeshwa na seva pangishi, sehemu za maandishi au fomu ya swali chini ya onyesho la kukagua; hizo ni vidhibiti vinavyotuma jibu.

### Je! ni nini hufanyika kwa ombi la kuchungulia wazi au ombi la ruhusa Deepsand inapofungwa?

Deepsand huihifadhi. Kwenye Run inayofuata inaanza tena mazungumzo ya mwisho na kufungua tena dirisha ibukizi kwa noti ya **Imerejeshwa kutoka kwa kikao cha awali**. Kuijibu hurejesha uamuzi katika mazungumzo hayo yaliyorejeshwa, na Deepsand huwasilisha jibu lililowekwa kwenye foleni mara tu CLI inapofanya kazi, kwa hivyo kazi haipotei na mchakato uliosimamishwa. Ingizo lililochapwa wakati wa uwasilishaji linashikiliwa na kuwasilishwa baadaye. Jibu ibukizi lililorejeshwa halifuatiwi na `/continue` otomatiki; jibu tayari ni muendelezo.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Terminal na kuacha</h2></summary>
<div class="faq-category-body">

### Je, ninawezaje kuongeza laini mpya kwa kidokezo?

Bonyeza `Shift+Enter` au `Ctrl+J` unapotaka mapumziko. `Enter` pekee hutuma arifa. Maandishi ya mistari mingi yaliyobandikwa huingizwa na vipasua vyake vikiwa shwari badala ya kutumwa mstari mmoja kwa wakati mmoja.

### Ctrl+C hufanya nini sasa?

Inakili uteuzi wa terminal. Bila uteuzi haifanyi chochote, na haikatishi kamwe. Tumia `Ctrl+T` kukatiza zamu inayoendesha au amri; `Esc` pia hukatiza zamu ya mtindo wa sasa. `Ctrl+Shift+C` ni njia ya mkato ya nakala.

Kukatiza zamu pia huondoa ombi lolote la ruhusa au ombi la kukagua zamu ambayo ilikuwa imewashwa, ili dirisha ibukizi lisionyeshe mazungumzo yaliyoiomba.

### Je, ninatafutaje terminal?

Bonyeza `Ctrl+F`. Upau wa kupata hufungua juu ya terminal na kuzingatia kibodi; kuandika huangazia kila mechi katika urudishaji nyuma na huonyesha nafasi ya sasa na jumla. `Enter` inasogea hadi kwenye mechi inayofuata, `Shift+Enter` hadi ile ya awali, na `Esc` inafunga upau na kurudisha umakini pale ilipokuwa hapo awali. Kufungua au kufunga bar hakubadilishi ukubwa wa terminal.

`Ctrl+Delete` na `Ctrl+Backspace` hufuta neno linalofuata au lililotangulia katika haraka na katika majibu ya maswali ya maandishi bila malipo. Ukibonyeza `Up` ili kuvinjari historia ya arifa na kisha `Down` nyuma nyuma ya ingizo jipya zaidi, rasimu yoyote ambayo haijatumwa uliyokuwa ukiandika itarejeshwa.

### Ninaweza kutumia ganda la kawaida?

Ndiyo. Juu ya terminal, badilisha kutoka **Wakala** hadi **Shell**. Hali ya Shell hufungua `bash -l` kama mtumiaji wa kisanduku cha mchanga kwenye kontena moja linaloendeshwa, mradi ukiwa `/workspace` na ruzuku sawa. Ni muhimu kwa kukagua faili au kuendesha amri bila kuuliza mfano. Wakala huweka mchakato na mazungumzo yake mwenyewe, na kubadili nyuma hupaka rangi upya badala ya kuiacha wazi. Ganda bado liko ndani ya mzizi wa kusoma pekee na mpaka wa ruhusa, kwa hivyo hauwezi kusakinisha vifurushi au kufikia chochote ambacho chombo hakina.

### Je, ninaambatishaje picha ya skrini au faili?

Buruta faili moja au zaidi au folda kwenye terminal, au ubandike picha ya skrini au faili ukitumia `Ctrl+V`. Deepsand inaingiza njia ya kisanduku cha mchanga kwenye dodoso kama maandishi; ihakiki na ubonyeze `Enter` ili kutuma. Faili iliyo ndani ya mradi au folda iliyotolewa inarejelewa ambapo sanduku la mchanga tayari linaiona. Faili ndogo kutoka popote pengine inakiliwa kwenye folda ya muda mfupi inayoingia baada ya kuthibitisha, na chaguo la **Usinionye tena** liko katika **Mipangilio → Tabia**. Folda iliyodondoshwa hufungua chaguo kati ya ruzuku ya kusoma, ruzuku ya kusoma/kuandika, kunakili ndani, au kughairi; kughairi huacha maandishi ya kidokezo mahali pake.

Faili kubwa zaidi ya 64 MiB huenda kwenye folda ya viambatisho vinavyoungwa mkono na diski ya sandbox katika hali yake inayoendelea badala ya `/tmp` inayoungwa mkono na RAM. Faili za 128 MiB au zaidi zinaonyesha ukubwa wao na kuomba uthibitisho kabla ya kunakili; mazungumzo sawa hushughulikia swali la mradi wa nje wakati zote zinatumika. Faili zilizobandikwa au zilizochaguliwa zimewekwa alama ya 25 MB. Faili kubwa sana iliyowekwa kwenye folda ya mradi tayari inaonekana kwenye `/workspace` na haihitaji nakala hata kidogo.

### Ninawezaje kuacha Deepsand kabisa?

Tumia kitufe cha kuwasha/kuzima kilicho chini ya utepe wa kushoto na uchague **Acha kwa Kompyuta ya Mezani**. Inaondoa icon ya tray, inafunga dirisha na inasimamisha masanduku ya mchanga, hata wakati **karibu na tray** imewashwa. Menyu sawa ina **Punguza kwa Tray** na kitendo cha Docker ambacho huanza au kuanzisha upya Docker Desktop. Kuacha pia huacha Docker Desktop kwa chaguo-msingi, baada ya sanduku za mchanga kusimamishwa na tu wakati hakuna chombo kingine kinachoendesha, hivyo VM haibaki mkazi; **Mipangilio → Inafungwa → Acha Docker Desktop Deepsand inapojiondoa** huizima. **Acha na usimamishe masanduku ya mchanga** ya tray inafuata sheria hiyo hiyo. Kitufe cha kawaida cha kufunga kinafuata **Mipangilio → Kufungwa** badala yake.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">Usasisho, zana na usalama</h2></summary>
<div class="faq-category-body">

### Jinsi ya kusasisha Deepsand?

Fungua **Mipangilio**, kisha **Sasisho**, na uangalie toleo jipya zaidi. Toleo hutengeneza sasisho zilizotiwa saini za upakuaji na kuanzisha upya programu baada ya kusakinisha. Kusakinisha sasisho huacha kuendesha sandbox.

### Kuna kiolesura cha mstari wa amri?

Ndiyo. `deepsandctl` hutoa amri zisizo na kichwa kama vile `doctor`, `plan`, `run`, `watch`, `requests` na `network`. Programu ya eneo-kazi na CLI hushiriki msimbo sawa wa sera katika `deepsand-core`.

### Je, ninawezaje kuripoti suala la usalama?

Usifungue suala la umma kwa tatizo la usalama. Wasiliana na watunzaji kwa faragha kupitia kituo cha kuripoti usalama cha hazina na ujumuishe maelezo ya kutosha ili kuzaliana tatizo.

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
