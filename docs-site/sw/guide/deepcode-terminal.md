---
title: Kwa kutumia DeepCode terminal
description: Jinsi ya kutumia DeepCode CLI ndani ya Deepsand, amri zake kuu za kufyeka na mikato ya kibodi.
---

# Kwa kutumia DeepCode terminal

Deepsand huendesha [DeepCode CLI](https://github.com/lessweb/deepcode-cli) ndani ya kisanduku cha mchanga. Kichupo cha **Kituo** ni kipindi cha moja kwa moja cha DeepCode: andika ombi kwa lugha ya kawaida, au tumia mojawapo ya amri za DeepCode ili kudhibiti kipindi.

Husakinishi DeepCode kwenye mashine yako mwenyewe. Deepsand anaanza CLI katika kontena la mradi, ambapo inaweza kuona `/workspace` na saraka ambazo umeshiriki.

Pata maelezo zaidi kwenye [DeepCode ukurasa wa nyumbani wa mradi](https://deepcode.vegamo.cn/) au katika [DeepCode hazina](https://github.com/lessweb/deepcode-cli).

## Anzisha kipindi

1. Chagua mradi kwenye upau wa kando.
2. Bonyeza **Kimbia**.
3. Subiri sanduku la mchanga lianze. Ikiwa picha haipo, Deepsand huijenga kwanza na inaonyesha matokeo ya ujenzi katika **Shughuli**.
4. DeepCode terminal inaonekana wakati CLI iko tayari.

Kusimamisha sanduku la mchanga kunamaliza chombo. Kuanzisha mradi tena kurudisha mazungumzo ya awali ya DeepCode wakati kunakuwepo.

## Njia za wakala na Shell

Terminal ina njia mbili, zilizochaguliwa juu ya terminal:

- **Wakala** ndicho kipindi cha DeepCode kilichoelezwa kwenye ukurasa huu.
- **Shell** hufungua `bash -l` kama mtumiaji wa sandbox ndani ya kontena moja linaloendeshwa. Inaona `/workspace` na ruzuku za mradi, na ni muhimu kwa kukagua faili au kutekeleza amri bila kuuliza mfano.

Kubadilisha kati ya modi huacha mchakato na mazungumzo ya wakala pekee. Deepsand hupaka rangi tena terminal kwenye swichi badala ya kuacha kidirisha tupu. **Shell** mode bado inaendeshwa ndani ya mzizi wa kusoma pekee na mpaka wa ruhusa wa kisanduku cha mchanga; haiwezi kusakinisha vifurushi au kufikia kitu chochote ambacho chombo hakina.

## Kazi na mawakala

Kichupo cha **Kazi** ni foleni ya kazi kwa wakala. Unaweza kuandika kazi, ambatisha faili au folda, chagua **Tuma kiotomatiki**, na uweke sheria ya kila kazi **Kukamilika**. Wakala husoma foleni sawa kupitia zana zake za kazi, anaweza kudai kazi, waulize maswali (jukumu limeegeshwa kama **Kusubiri jibu** ili wakala aendelee mahali pengine), na inaweza kupendekeza kazi za ufuatiliaji katika kadi isiyozuia. Sheria ya kukamilisha kazi inaweza kuruhusu kukamilika kwa kimya au kuhitaji uidhinishaji wa picha; chaguomsingi ya kimataifa iko katika **Mipangilio → Wakala → Kukamilika kwa kazi**. Tazama [Kazi na idhini ya kukamilisha](./desktop#tasks-and-completion-approval) kwa mtiririko kamili.

DeepCode anaweza kukabidhi kazi huru kwa mawakala wadogo ndani ya mchakato sawa wa CLI. Kichupo cha **Mawakala** kinaonyesha mti wa wakala na nakala za kusoma pekee kwa vifaa hivyo vidogo, na hukuruhusu kufungua kidirisha cha manukuu au kulenga terminal iliyoshirikiwa kwa wakala mmoja. Kituo hicho ni kipindi sawa na kichupo cha **Kituo**, sio wakala wa pili. Subjenti hushiriki kisanduku cha mchanga na ruhusa za mradi, kwa hivyo haziwezi kupata ufikiaji ambao wakala mzazi hana.

## Uliza DeepCode kufanya kitu

Andika ombi la kawaida na ubonyeze **Ingiza**. Kwa mfano:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode anaweza kusoma na kuhariri faili katika nafasi ya kazi, kutekeleza amri, na kutumia zana zilizochaguliwa kwa mradi. Unadhibiti: inapohitaji kitu nje ya nafasi ya kazi, Deepsand husitisha kisanduku cha mchanga na kukuuliza kwanza.

## Amri kuu za kufyeka

Amri za kufyeka huanza na `/`. Kuandika `/` peke yake hufungua menyu ya amri.

| Amri | Inafanya nini |
| --- | --- |
| `/new` | Anzisha mazungumzo mapya |
| `/resume` | Chagua mazungumzo ya awali ili kuendelea |
| `/fork` | Zuia mazungumzo ya sasa |
| `/continue` | Endelea na mazungumzo yanayoendelea, au chagua moja ili kuendelea |
| `/model` | Badili kielelezo, modi ya kufikiri na juhudi za hoja |
| `/raw` | Geuza hali ya kuonyesha: Kawaida, Nyepesi au Ghafi ya kusogeza nyuma |
| `/init` | Unda faili ya `AGENTS.md` na maagizo ya mradi |
| `/skills` | Orodhesha ujuzi unaopatikana kwa DeepCode |
| `/mcp` | Onyesha MCP hali ya seva na zana zinazopatikana |
| `/undo` | Rejesha msimbo, mazungumzo au zote mbili kwa hatua ya awali |
| `/exit` | Acha DeepCode |

Mradi unaweza kuwa tayari una `AGENTS.md`; angalia kabla ya kutumia `/init` ili usibadilishe maagizo ambayo tayari yapo.

## Njia za mkato za kibodi

| Ufunguo | Kitendo |
| --- | --- |
| `Enter` | Tuma kidokezo |
| `Shift+Enter` | Ingiza laini mpya badala ya kuwasilisha |
| `Ctrl+J` | Weka laini mpya |
| `Ctrl+C` au `Ctrl+Shift+C` | Nakili uteuzi wa wastaafu |
| `Ctrl+T` | Kataza zamu ya modeli inayoendesha au mchakato |
| `Esc` | Kataza zamu ya mtindo wa sasa |
| `Ctrl+F` | Fungua au funga upau wa kutafuta wa mwisho |
| `Ctrl+Delete` | Futa neno baada ya kishale |
| `Ctrl+Backspace` | Futa neno kabla ya kishale |
| `Ctrl+V`, `Ctrl+Shift+V` au `Shift+Insert` | Bandika maandishi, picha au faili |
| `Up` / `Down` | Vinjari historia ya haraka bila kupoteza rasimu ambayo haijatumwa |
| `Ctrl+D` mara mbili | Acha DeepCode |

`Enter` inatuma. `Shift+Enter` na `Ctrl+J` ingiza mapumziko ya mstari, na maandishi ya mistari mingi iliyobandikwa hurekebishwa kuwa milisho ya laini kwa hivyo huweka laini zake badala ya kuwasilisha mara moja kwa kila mstari. Hii ni muhimu kwa sababu terminal haiwezi kuweka Shift kwenye byte Enter inatuma; Deepsand inatafsiri njia ya mkato kuwa njia ile ile ya laini mpya ambayo CLI tayari inaelewa.

`Ctrl+C` inakili uteuzi, na bila uteuzi haifanyi chochote: sio kukatiza tena. Tumia `Ctrl+T` kukatiza zamu inayoendeshwa au amri; `Esc` bado inakatiza zamu ya mtindo wa sasa pia. Baada ya kukatiza, unaweza kuandika ombi lingine; kisanduku cha mchanga hakijaanzishwa tena.

`Ctrl+Delete` na `Ctrl+Backspace` hufuta maneno yote katika dodoso na katika majibu ya swali lisilolipishwa. Ukianza kuandika rasimu, bonyeza `Up` kutazama historia, na kisha bonyeza `Down` nyuma nyuma ya ingizo jipya zaidi, rasimu yako ambayo haijatumwa inarejesha jinsi ulivyoiandika.

## Inatafuta terminal

Bonyeza `Ctrl+F` ili kufungua upau wa kutafuta juu ya kona ya juu kulia ya terminal. Huangazia uga wa kutafutia mara moja na kuangazia kila mlinganisho katika bafa ya terminal unapoandika, na kihesabu kinachoonyesha uwiano unaotumika na jumla.

- `Enter` inasogezwa hadi kwenye mechi inayofuata na `Shift+Enter` hadi iliyotangulia.
- Vifungo vya mshale hufanya vivyo hivyo wakati uwanja haujaelekezwa.
- `Esc` au kitufe cha **×** hufunga upau wa kutafuta na kufuta vivutio.

Kufungua upau wa kupata hukumbuka kile kilicholenga na kufunga anarudi kuzingatia hapo; ikiwa kipengele hicho kimeenda, lengo linarudi kwenye terminal. Upau huelea juu ya terminal, kwa hivyo kuifungua au kuifunga hakubadilishi ukubwa wa kidirisha au kutuma ishara ya kubadilisha ukubwa kwenye mchakato unaoendesha. Utafutaji hufunika bafa ya kusogeza nyuma ya terminal, sio tu kile kilicho kwenye skrini kwa sasa.

## Inabandika faili na picha za skrini

`Ctrl+V` (au `Ctrl+Shift+V`, `Shift+Insert`, au menyu ya muktadha **Bandika**) hushughulikia maandishi, picha na faili:

- Maandishi yameingizwa kwenye kidokezo, bila kuwasilisha. Maandishi ya mistari mingi huweka mapumziko yake ya mstari.
- Picha au faili kutoka kwa ubao wa kunakili hunakiliwa kwenye kisanduku cha mchanga na njia yake inaingizwa kwenye kidokezo.
- Kagua maandishi au njia iliyoingizwa na ubonyeze `Enter` ukiwa tayari kuituma.

## Inadondosha faili na folda kwenye terminal

Buruta faili moja au zaidi kwenye terminal na njia zake zimewekwa kwenye kidokezo kama maandishi; hakuna kitu kinachotumwa hadi ubonyeze `Enter`.

- Faili ndani ya folda ya mradi, au ndani ya saraka ambayo umeshiriki na mradi huo, inarejelewa ambapo kisanduku cha mchanga tayari kinaiona (`/workspace/...` au `/grants/...`). Hakuna kitu kinachonakiliwa.
- Faili ndogo kutoka popote pengine imenakiliwa kwenye `/tmp/deepsand-incoming` ndani ya sanduku la mchanga, na Deepsand anauliza kwanza. Folda hiyo sio sehemu ya hazina yoyote, kwa hivyo faili iliyoshuka haiwezi kuishia kwenye ahadi, na inatoweka wakati sanduku la mchanga linaundwa tena. Mazungumzo yana swichi ya **Usinionye tena**, ambayo ni mpangilio sawa na **Mipangilio → Jumla → Tabia → Onya kabla ya kudondosha faili kutoka nje ya mradi**.
- Faili kubwa kuliko 64 MiB haiendi katika mfumo wa faili unaoungwa mkono na RAM wa `/tmp`, ambapo upakiaji mkubwa sana unaweza kumaliza kumbukumbu ya kontena. Huenda kwenye folda ya viambatisho vinavyoungwa mkono na diski ya sandbox katika hali yake inayoendelea badala yake. Faili za 128 MiB au zaidi pia huomba uthibitisho na kuonyesha ukubwa wao kabla ya kunakiliwa chochote; ikiwa faili ni kubwa na kutoka nje ya mradi, mazungumzo moja huuliza maswali yote mawili. Faili kubwa haziwekwi kamwe kwenye folda ya mradi wako.
- Folda iliyodondoshwa hufungua uamuzi badala yake: **Toa ufikiaji wa kusoma**, **Toa idhini ya kusoma/kuandika**, **Nakili ndani**, au **Ghairi**. Ruzuku huongeza folda kwenye ruhusa za mradi na inaweza kuanzisha upya sanduku la mchanga ili liweze kupachikwa; nakala huenda kwa `/tmp/deepsand-incoming` mara moja. Symlinks na faili maalum zinarukwa, na folda kubwa zimefungwa.
- Baiti zilizobandikwa au zilizochaguliwa (picha ya ubao wa kunakili au faili iliyochaguliwa na kiteuzi asili) zimefungwa kwa 25 MB; chaguo kubwa limekataliwa na ujumbe kabla ya baiti zozote kunakiliwa.
- **Ghairi** inarudi kwa terminal au dirisha ibukizi sawa bila kuambatisha chochote, na huacha maandishi yoyote ambayo tayari yamechapwa.
- Ikiwa faili moja haiwezi kuunganishwa, wengine bado wameingizwa na sababu inaripotiwa; tone baya haliwatupi wazuri.
- Wakati Deepsand anakili faili ya maandishi ndani, inachukua nafasi ya siri za mradi zinazojulikana na ufunguo wa mfano na `[SECRET REDACTED]`. Faili ambayo tayari iko kwenye mradi haiandikwi tena; maombi ya mfano yanafanywa upya kando kama sehemu ya nyuma.

## Muhtasari kutoka kwa msaidizi

Kituo sio mahali pekee DeepCode kinaweza kuwasiliana. Ikiwa hali ya kiolesura cha wakala wa mradi imewezeshwa - onyesho la picha huwashwa kwa chaguo-msingi, wakati mapitio ya HTML yanajijumuisha - msaidizi anaweza kuonyesha onyesho la kukagua tuli la HTML, picha ya skrini, au jukwa la picha katika wekeleo juu ya terminal. Kwa hakikisho la kawaida inaweza kuongeza vifungo, nyanja za maandishi, uwanja wa picha, sehemu za faili au fomu ya swali fupi chini ya hakikisho, na maneno yake kwa vidhibiti hivyo.

Picha inapomaliza kazi inayoendelea, msaidizi anaweza badala yake kupita `task_review: { task_id }`. Deepsand kisha anaongeza vibonye vyake visivyobadilika vya **Tia alama kuwa kazi imekamilika** na **Tia alama kuwa kazi haijakamilika** vilivyo na lebo zilizojanibishwa na mitindo ya kijani/nyekundu isiyobadilika. Mratibu hutoa tu kitambulisho cha kazi: haiwezi kuweka lebo, rangi, matokeo au alama ya uidhinishaji, na haiwezi kuongeza vitendo vya kitufe pamoja na ukaguzi wa kazi. Mbofyo wako husasisha foleni ya kazi yenyewe: kamilisha kazi iliyofanywa, wakati haijakamilika huifungua na kuzuia zana ya kukamilisha ya mratibu kwa kazi hiyo hadi uidhinishe ukaguzi wa baadaye. Jukumu linaweza kuhitaji idhini ya picha kwa kila kazi au kupitia **Mipangilio → Wakala → Kukamilika kwa kazi**. Tazama [Ukaguzi wa kazi inayodhibitiwa na mwenyeji](./desktop#host-controlled-task-review).

Onyesho la kuchungulia sio kidirisha cha ruhusa. Haiwezi kuendesha JavaScript, kupakia maudhui ya mbali, kusoma faili za seva pangishi au kutoa ufikiaji. Nyekundu **×** inaifunga, kitufe cha pembe nne kinaifanya kuwa skrini nzima, na menyu ya **…** inaweza kuzima wakala wa sasa au kuzuia uwezo wa kuonyesha mradi. **Sitisha uendeshaji wa wakala** hufunga dirisha ibukizi na kutuma Esc kwa wakala; mradi unaendelea kutekelezwa. Kufunga kawaida huruhusu mtindo kuendelea na matokeo. Skrini nzima inakumbukwa kando kwa HTML na picha.

Ikiwa ombi la kuchungulia lisilojibiwa au ombi la ruhusa limefunguliwa wakati kipindi kinasimama, programu inafunga au Docker Desktop inalala, Deepsand huihifadhi na kuifungua tena kwenye Run inayofuata. Ibukizi inasema ilirejeshwa; kujibu kunarudisha uamuzi kwenye mazungumzo yaliyorejeshwa, na Deepsand atawasilisha jibu lililowekwa kwenye foleni mara tu CLI inapofanya kazi. Ingizo lililochapwa wakati wa uwasilishaji husubiri hadi likamilike. Tazama [Vipengele vya Desktop](./desktop) kwa kidukizo kilichorejeshwa na tabia ya wakati wa kutofanya kitu.

## Kukaa hadi sasa

DeepCode CLI imesakinishwa ndani ya picha ya sandbox, na sandbox haiwezi kujisasisha. Deepsand anabandika toleo la CLI kwa kila toleo katika `runtime/deepcode-version.txt`; rekodi za picha zinazobandika na lebo ya picha ni pamoja na marekebisho ya wakati wa utekelezaji, kwa hivyo kubadilisha pini huunda tena safu ya CLI kwenye Run inayofuata. Kwa hivyo terminal hufungua kwenye toleo ambalo toleo lilijaribiwa badala ya kufuata npm kila mwanzo.

## Vipindi, mifano na kutendua

- `/new` anaanza upya kwa mazungumzo safi. Faili za mradi hazijafutwa.
- `/resume` na `/continue` wanarudisha mazungumzo ya awali.
- `/model` hubadilisha mtindo, hali ya kufikiri na juhudi za hoja za kipindi. Kichwa cha mradi pia kina kichaguzi cha mfano na kitelezi cha kufikiria; **Imesawazishwa** ndio kituo cha katikati na mpangilio unaopendekezwa kwa kazi nyingi.
- `/undo` hurejesha msimbo, mazungumzo au zote mbili hadi hatua ya awali. Ndiyo njia ya haraka zaidi ya kujiondoa kwenye mabadiliko ambayo hukutaka.

Historia ya mazungumzo inaishi katika sauti ya mradi ya Deepsand, sio katika hazina yako.

## Ruhusa na sanduku la mchanga

Kituo kiko ndani ya kontena, kwa hivyo kinaona mradi huo kwa `/workspace` na saraka ulizoshiriki kwa uwazi, na hakuna kitu kingine chochote kwenye kompyuta yako.

Wakati DeepCode anauliza saraka nyingine, kituo cha mtandao, chombo au rasilimali nyingine, Deepsand husimamisha kisanduku cha mchanga na kuonyesha kidirisha cha ruhusa.

- **Ruhusu ufikiaji** atatumia ombi na kuanzisha tena kipindi.
- **Si sasa** anakataa wakati huu; DeepCode anaweza kuuliza tena baadaye.
- **Usiulize tena** anakataa, na Deepsand kisha anakataa njia hiyo (na kila kitu chini yake) au mwenyeji huyo (na vikoa vyake) yenyewe, si kwa maneno tu. Kila kizuizi kimeorodheshwa katika Ruhusa, ambapo unaweza kukiinua tena.
- Kuidhinisha saraka kunaunda tena kontena na kipandikizi kipya.

Soma [Jinsi sandbox inavyofanya kazi](./security) kabla ya kushiriki saraka ambayo ina faili nyeti.

## Ikiwa terminal haianza

- **Picha haipo:** Deepsand huijenga kwanza. Tazama **Shughuli** kwa maendeleo ya ujenzi.
- **Docker Desktop haifanyi kazi au imekwama:** iwashe na usubiri injini imalize kuwasha. Ikiwa Docker Desktop inafanya kazi lakini injini yake haijibu, anzisha upya Docker Desktop. Tumia udhibiti wa ndani ya programu **Anzisha upya Docker Desktop…** wakati Deepsand unaonyesha. Vinginevyo, kwenye Windows bofya kulia kwa nyangumi Docker katika eneo la arifa na uchague **Anzisha upya**; kwenye macOS tumia ikoni ya upau wa menyu Docker; kwenye Linux fungua menyu ya Docker Desktop ya **Tatua**. Kuwasha upya Docker Desktop huisha kila kontena kwenye mashine. Tazama [Maswali Yanayoulizwa Mara kwa Mara ya Docker](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **Kitufe cha API hakipo au kukataliwa:** fungua **Mipangilio → Kitambulisho** na uhifadhi ufunguo halali.
- **DeepCode ametoka:** bonyeza **Kimbia** tena. Kipindi kilichotangulia kinaweza kuendelezwa kwa kutumia `/resume`.

## Kurasa zinazohusiana

- [Kuanza](./getting-started)
- [Pata ufunguo wa DeepSeek API](./deepseek-api)
- [Jinsi sandbox inavyofanya kazi](./security)
- [DeepCode ukurasa wa nyumbani wa mradi](https://deepcode.vegamo.cn/)
