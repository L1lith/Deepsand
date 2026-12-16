---
title: Kwa kutumia terminal ya DeepCode
description: Jinsi ya kutumia DeepCode CLI ndani ya Deepsand, amri zake kuu za kufyeka na mikato ya kibodi.
---

# Kwa kutumia terminal ya DeepCode

Deepsand huendesha [DeepCode CLI](https://github.com/lessweb/deepcode-cli) ndani ya kisanduku cha mchanga. Kichupo cha **Kituo** ni kipindi cha DeepCode cha moja kwa moja: charaza ombi katika lugha ya kawaida, au tumia mojawapo ya amri za kufyeka za DeepCode ili kudhibiti kipindi.

Hujasakinisha DeepCode kwenye mashine yako mwenyewe. Deepsand huanzisha CLI kwenye kontena la mradi, ambapo inaweza kuona `/workspace` na saraka ambazo umeshiriki.

Jifunze zaidi juu ya [Ukurasa wa nyumbani wa mradi wa DeepCode](https://deepcode.vegamo.cn/) au katika [Hifadhi ya DeepCode](https://github.com/lessweb/deepcode-cli).

## Anzisha kipindi

1. Chagua mradi kwenye upau wa kando.
2. Bonyeza **Kimbia**.
3. Subiri sanduku la mchanga lianze. Ikiwa picha haipo, Deepsand huijenga kwanza na kuonyesha matokeo ya ujenzi katika **Shughuli**.
4. Terminal DeepCode inaonekana wakati CLI iko tayari.

Kusimamisha sanduku la mchanga kunamaliza chombo. Kuanzisha mradi tena kunaanza tena mazungumzo ya awali ya DeepCode wakati moja yapo.

## Njia za wakala na Shell

Terminal ina njia mbili, zilizochaguliwa juu ya terminal:

- **Wakala** ni kipindi cha DeepCode kilichoelezwa kwenye ukurasa huu.
- **Shell** hufungua `bash -l` kama mtumiaji wa sandbox ndani ya chombo kinachoendesha. Inaona `/workspace` na ruzuku za mradi, na ni muhimu kwa kukagua faili au kutekeleza amri bila kuuliza mfano.

Kubadilisha kati ya modi huacha mchakato na mazungumzo ya wakala pekee. Deepsand hupaka rangi tena terminal kwenye swichi badala ya kuacha kidirisha tupu. Hali ya **Shell** bado inaendeshwa ndani ya mzizi wa kusoma pekee na mpaka wa ruhusa wa kisanduku cha mchanga; haiwezi kusakinisha vifurushi au kufikia kitu chochote ambacho chombo hakina.

## Uliza DeepCode kufanya kitu

Andika ombi la kawaida na ubonyeze **Ingiza**. Kwa mfano:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode inaweza kusoma na kuhariri faili katika nafasi ya kazi, kuendesha amri, na kutumia zana zilizochaguliwa kwa mradi. Unabaki kudhibiti: inapohitaji kitu nje ya nafasi ya kazi, Deepsand husitisha kisanduku cha mchanga na kukuuliza kwanza.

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
| `/mcp` | Onyesha hali ya seva ya MCP na zana zinazopatikana |
| `/undo` | Rejesha msimbo, mazungumzo au zote mbili kwa hatua ya awali |
| `/exit` | Acha DeepCode |

Mradi unaweza kuwa tayari una `AGENTS.md`; angalia kabla ya kutumia `/init` ili usibadilishe maagizo ambayo tayari yapo.

## Njia za mkato za kibodi

| Ufunguo | Kitendo |
| --- | --- |
| `Enter` | Tuma kidokezo |
| `Shift+Enter` | Ingiza laini mpya badala ya kuwasilisha |
| `Ctrl+J` | Weka laini mpya |
| `Ctrl+C` au `Ctrl+Shift+C` | Nakili chaguo la wastaafu |
| `Ctrl+T` | Kataza zamu ya modeli inayoendesha au mchakato |
| `Esc` | Kataza zamu ya mtindo wa sasa |
| `Ctrl+F` | Fungua au funga upau wa kutafuta wa mwisho |
| `Ctrl+Delete` | Futa neno baada ya kishale |
| `Ctrl+Backspace` | Futa neno kabla ya kishale |
| `Ctrl+V`, `Ctrl+Shift+V` au `Shift+Insert` | Bandika maandishi, picha au faili |
| `Up` / `Down` | Vinjari historia ya haraka bila kupoteza rasimu ambayo haijatumwa |
| `Ctrl+D` mara mbili | Acha DeepCode |

`Enter` hutuma. `Shift+Enter` na `Ctrl+J` huingiza mkato wa mstari, na maandishi ya mistari mingi iliyobandikwa hurekebishwa kuwa milisho ya laini kwa hivyo huweka laini zake badala ya kuwasilisha mara moja kwa kila mstari. Hii ni muhimu kwa sababu terminal haiwezi kuweka Shift kwenye byte Enter inatuma; Deepsand hutafsiri njia ya mkato katika njia ile ile ya laini mpya ambayo CLI tayari inaelewa.

`Ctrl+C` inakili uteuzi, na bila uteuzi haifanyi chochote: sio kukatiza tena. Tumia `Ctrl+T` kukatiza zamu inayoendesha au amri; `Esc` bado inakatiza zamu ya mtindo wa sasa pia. Baada ya kukatiza, unaweza kuandika ombi lingine; kisanduku cha mchanga hakijaanzishwa tena.

`Ctrl+Delete` na `Ctrl+Backspace` hufuta maneno yote kwa haraka na katika majibu ya maswali ya maandishi bila malipo. Ukianza kuandika rasimu, bonyeza `Up` ili kutazama historia, kisha ubonyeze `Down` nyuma nyuma ya ingizo jipya zaidi, rasimu yako ambayo haijatumwa itarejesha kama ulivyoichapa.

## Inatafuta terminal

Bonyeza `Ctrl+F` ili kufungua upau wa kutafuta kwenye kona ya juu kulia ya terminal. Huangazia uga wa kutafutia mara moja na kuangazia kila mlinganisho katika bafa ya terminal unapoandika, na kihesabu kinachoonyesha uwiano unaotumika na jumla.

- `Enter` inasogea hadi kwenye mechi inayofuata na `Shift+Enter` hadi iliyotangulia.
- Vifungo vya mshale hufanya vivyo hivyo wakati uwanja haujaelekezwa.
- `Esc` au kitufe cha **×** hufunga upau wa kutafuta na kufuta vivutio.

Kufungua upau wa kupata hukumbuka kile kilicholenga na kufunga anarudi kuzingatia hapo; ikiwa kipengele hicho kimeenda, lengo linarudi kwenye terminal. Upau huelea juu ya terminal, kwa hivyo kuifungua au kuifunga hakubadilishi ukubwa wa kidirisha au kutuma ishara ya kubadilisha ukubwa kwa mchakato unaoendesha. Utafutaji hufunika bafa ya kusogeza nyuma ya terminal, sio tu kile kilicho kwenye skrini kwa sasa.

## Inabandika faili na picha za skrini

`Ctrl+V` (au `Ctrl+Shift+V`, `Shift+Insert`, au **Bandika** ya menyu ya muktadha) hushughulikia maandishi, picha na faili:

- Maandishi yameingizwa kwenye kidokezo, bila kuwasilisha. Maandishi ya mistari mingi huweka mapumziko yake ya mstari.
- Picha au faili kutoka kwa ubao wa kunakili hunakiliwa kwenye kisanduku cha mchanga na njia yake inaingizwa kwenye kidokezo.
- Kagua maandishi au njia iliyoingizwa na ubonyeze `Enter` ukiwa tayari kuituma.

## Inadondosha faili na folda kwenye terminal

Buruta faili moja au zaidi kwenye terminal na njia zake zimewekwa kwenye kidokezo kama maandishi; hakuna kitu kinachotumwa hadi ubonyeze `Enter`.

- Faili iliyo ndani ya folda ya mradi, au ndani ya saraka ambayo umeshiriki na mradi, inarejelewa ambapo sanduku la mchanga tayari linaiona (`/workspace/...` au `/grants/...`). Hakuna kitu kinachonakiliwa.
- Faili ndogo kutoka popote pengine inakiliwa kwenye `/tmp/deepsand-incoming` ndani ya sandbox, na Deepsand inauliza kwanza. Folda hiyo sio sehemu ya hazina yoyote, kwa hivyo faili iliyoshuka haiwezi kuishia kwenye ahadi, na inatoweka wakati sanduku la mchanga linaundwa tena. Mazungumzo yana swichi ya **Usinionye tena**, ambayo ni mpangilio sawa na **Mipangilio → Tabia → Onya kabla ya kudondosha faili kutoka nje ya mradi**.
- Faili kubwa kuliko 64 MiB haiendi kwenye mfumo wa faili wa muda wa `/tmp` unaoungwa mkono na RAM, ambapo upakiaji mkubwa sana unaweza kumaliza kumbukumbu ya kontena. Huenda kwenye folda ya viambatisho vinavyoungwa mkono na diski ya sandbox katika hali yake inayoendelea badala yake. Faili za 128 MiB au zaidi pia huomba uthibitisho na kuonyesha ukubwa wao kabla ya kunakiliwa chochote; ikiwa faili ni kubwa na kutoka nje ya mradi, mazungumzo moja huuliza maswali yote mawili. Faili kubwa haziwekwi kamwe kwenye folda ya mradi wako.
- Folda iliyodondoshwa hufungua uamuzi badala yake: **Toa ufikiaji wa kusoma**, **Toa idhini ya kusoma/kuandika**, **Nakili ndani**, au **Ghairi**. Ruzuku huongeza folda kwenye ruhusa za mradi na inaweza kuanzisha upya sanduku la mchanga ili iweze kupachikwa; nakala huenda kwa `/tmp/deepsand-incoming` mara moja. Symlinks na faili maalum zinarukwa, na folda kubwa zimefungwa.
- Baiti zilizobandikwa au zilizochaguliwa (picha ya ubao wa kunakili au faili iliyochaguliwa na kiteuzi asili) zimefungwa kwa 25 MB; chaguo kubwa limekataliwa na ujumbe kabla ya baiti zozote kunakiliwa.
- **Ghairi** hurudi kwenye terminal au dirisha ibukizi sawa bila kuambatisha chochote, na huacha maandishi yoyote ambayo tayari yamechapishwa.
- Ikiwa faili moja haiwezi kuunganishwa, wengine bado wameingizwa na sababu inaripotiwa; tone baya haliwatupi wazuri.
- Wakati Deepsand inanakili faili ya maandishi, inachukua nafasi ya siri za mradi zinazojulikana na ufunguo wa mfano na `[SECRET REDACTED]`. Faili ambayo tayari iko kwenye mradi haiandikwi tena; maombi ya mfano yanafanywa upya kando kama sehemu ya nyuma.

## Muhtasari kutoka kwa msaidizi

Kituo sio mahali pekee DeepCode inaweza kuwasiliana. Ikiwa hali ya kiolesura cha wakala wa mradi imewashwa - onyesho la picha limewashwa kwa chaguo-msingi, huku uhakiki wa HTML ukiwa umejijumuisha - msaidizi anaweza kuonyesha onyesho la kukagua tuli la HTML, picha ya skrini, au jukwa la picha katika wekeleo juu ya terminal. Inaweza kuongeza vitufe, sehemu za maandishi, sehemu za picha, sehemu za faili au fomu ya swali fupi chini ya onyesho la kukagua, na lebo zake ni maneno yake yenyewe.

Onyesho la kuchungulia sio kidirisha cha ruhusa. Haiwezi kuendesha JavaScript, kupakia maudhui ya mbali, kusoma faili za seva pangishi au kutoa ufikiaji. **×** nyekundu huifunga, kitufe cha kona nne huifanya kuwa skrini nzima, na menyu ya **…** inaweza kuzima wakala wa sasa au kuzuia uwezo huo wa kuonyesha mradi. **Sitisha uendeshaji wa wakala** hufunga dirisha ibukizi na kutuma Esc kwa wakala; mradi unaendelea kutekelezwa. Kufunga kawaida huruhusu mtindo kuendelea na matokeo. Skrini nzima inakumbukwa kando kwa HTML na picha.

Ikiwa ombi la kuchungulia ambalo halijajibiwa au ombi la ruhusa limefunguliwa kipindi kinaposimama, programu itafungwa au Docker Desktop italala, Deepsand huihifadhi na kuifungua tena kwenye Run inayofuata. Ibukizi inasema ilirejeshwa; kujibu hurejesha uamuzi kwenye mazungumzo yaliyorejeshwa, na Deepsand huwasilisha jibu lililowekwa kwenye foleni mara tu CLI inapokosa kufanya kazi. Ingizo lililoandikwa wakati wa uwasilishaji husubiri hadi likamilike. Tazama [Vipengele vya Desktop](./desktop) kwa kidukizo kilichorejeshwa na tabia ya wakati wa kutofanya kitu.

## Kukaa hadi sasa

DeepCode CLI imewekwa ndani ya picha ya sandbox, na sandbox haiwezi kujisasisha yenyewe. Deepsand hubandika toleo la CLI kwa kila toleo katika `runtime/deepcode-version.txt`; rekodi za picha ambazo pini na lebo ya picha inajumuisha marekebisho ya wakati wa utekelezaji, kwa hivyo kubadilisha pini hujenga upya safu ya CLI kwenye Run inayofuata. Kwa hivyo terminal hufungua kwenye toleo ambalo toleo lilijaribiwa badala ya kufuata npm kila mwanzo.

## Vipindi, mifano na kutendua

- `/new` inaanza tena na mazungumzo safi. Faili za mradi hazijafutwa.
- `/resume` na `/continue` hurejesha mazungumzo ya awali.
- `/model` inabadilisha modeli, modi ya kufikiri na juhudi za hoja za kipindi. Kichwa cha mradi pia kina kichaguzi cha mfano na kitelezi cha kufikiria; **Imesawazishwa** ndio kituo cha katikati na mpangilio unaopendekezwa kwa kazi nyingi.
- `/undo` hurejesha msimbo, mazungumzo au zote mbili kwa hatua ya awali. Ndiyo njia ya haraka zaidi ya kujiondoa kwenye mabadiliko ambayo hukutaka.

Historia ya mazungumzo inaishi katika hali ya Deepsand ya mradi, sio katika hazina yako.

## Ruhusa na sanduku la mchanga

Kituo kiko ndani ya kontena, kwa hivyo kinaona mradi katika `/workspace` na saraka ulizoshiriki kwa uwazi, na hakuna kitu kingine chochote kwenye kompyuta yako.

Wakati DeepCode inauliza saraka nyingine, lengwa la mtandao, zana au nyenzo nyingine, Deepsand hugandisha kisanduku cha mchanga na kuonyesha kidirisha cha ruhusa.

- **Ruhusu ufikiaji** itatumia ombi na kuanza tena kikao.
- **Si sasa** inakataa wakati huu; DeepCode inaweza kuuliza tena baadaye.
- **Usiulize tena** inaikataa, na Deepsand kisha inakataa njia hiyo (na kila kitu chini yake) au mwenyeji huyo (na vikoa vyake) yenyewe, sio kwa maneno tu. Kila kizuizi kimeorodheshwa katika Ruhusa, ambapo unaweza kukiinua tena.
- Kuidhinisha saraka kunaunda tena kontena na kipandikizi kipya.

Soma [Jinsi sandbox inavyofanya kazi](./security) kabla ya kushiriki saraka ambayo ina faili nyeti.

## Ikiwa terminal haianza

- **Picha haipo:** Deepsand huijenga kwanza. Tazama **Shughuli** kwa maendeleo ya ujenzi.
- **Docker Desktop haifanyi kazi au imekwama:** iwashe na usubiri injini imalize kuanza. Ikiwa Docker Desktop inafanya kazi lakini injini yake haijibu, anzisha tena Docker Desktop. Tumia udhibiti wa ndani ya programu **Anzisha tena Docker Desktop...** wakati Deepsand inakionyesha. Vinginevyo, kwenye Windows bofya kulia kwenye nyangumi Docker katika eneo la taarifa na uchague **Anzisha upya**; kwenye macOS tumia ikoni ya upau wa menyu ya Docker; kwenye Linux fungua menyu ya Docker Desktop ya **Tatua**. Kuanzisha tena Docker Desktop humaliza kila kontena kwenye mashine. Tazama [Maswali Yanayoulizwa Mara kwa Mara ya Docker](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **Kitufe cha API hakipo au kimekataliwa:** fungua **Mipangilio** na uhifadhi ufunguo halali.
- **DeepCode imetoka:** bonyeza **Kimbia** tena. Kipindi kilichotangulia kinaweza kurejeshwa kwa `/resume`.

## Kurasa zinazohusiana

- [Kuanza](./getting-started)
- [Pata kitufe cha DeepSeek API](./deepseek-api)
- [Jinsi sandbox inavyofanya kazi](./security)
- [Ukurasa wa nyumbani wa mradi wa DeepCode](https://deepcode.vegamo.cn/)
