---
title: Vipengele vya Desktop
description: >-
  Muhtasari wa wakala na hakiki za kazi, foleni ya kazi na subagents, mandhari na athari za sauti,
  kusitisha kukimbia, kuanzisha tena na kuendeleza miradi kiotomatiki, kuacha kabisa, tabia ya
  kuanza na tray, sasisho, Docker Desktop kurejesha na kushiriki, Windows utangamano na ufikiaji wa
  mbali.
---

# Vipengele vya Desktop

Ukurasa huu unashughulikia vipengele ambavyo ni muhimu mara Deepsand inaposakinishwa. Ikiwa bado unasanidi mradi wako wa kwanza, anza na [Kuanza](./getting-started).

Mipangilio imepangwa katika vichupo: **Mkuu**, **Mandhari**, **Wakala**, **Sanduku la mchanga**, **Hati tambulishi**, **Athari za sauti**, **Ufikiaji wa mbali** na **Sasisho**. Sehemu zilizo hapa chini zinataja kichupo ambapo kila kidhibiti kinaishi.

## Muhtasari wa wakala

Mratibu anaweza kuonyesha ukurasa au picha katika dirisha la Deepsand badala ya kuielezea kwenye terminal pekee. Yaliyomo yanatolewa na mwenyeji, sio sanduku la mchanga.

**Onyesho la picha limewashwa kwa chaguomsingi** kwa miradi mipya; **Muhtasari wa HTML ni kuchagua kuingia**. Kila uwezo una majibu matatu katika **Zana → Kiolesura cha wakala**: **Chaguomsingi**, **Imewashwa** na **Imezimwa**:

- **Muhtasari wa HTML** — ukurasa tuli wa picha, chaguo la mpangilio au ulinganisho wa kuona.
- **Onyesho la picha** — picha moja au jukwa la hadi picha 12 kutoka kwa mradi au folda iliyoshirikiwa.

**Chaguomsingi** hufuata chaguomsingi lako maalum la kimataifa katika **Mipangilio → Wakala → Mipangilio mipya ya mradi**, kisha Deepsand chaguo-msingi iliyojengewa ndani (picha imewashwa, HTML imezimwa). Chaguo la mradi mwenyewe la **Imewashwa** au **Imezimwa** limeshinda. Miradi iliyopo kabla ya mpangilio huu kuanzishwa weka jibu ambalo tayari walikuwa nalo hadi uibadilishe.

Zana za katalogi hutumia jibu sawa la njia tatu. **Zana → Sanidi chaguomsingi za kimataifa...** huweka Chaguo-msingi maalum kwa kila zana; miradi mipya huanza kwa Chaguomsingi, na chaguo la mradi lenyewe Imewashwa au Lililozimwa bado litashinda.

### Onyesho la kuchungulia linaweza kuonyesha nini

Onyesho la kuchungulia la HTML husafishwa kwa seva pangishi. JavaScript haifanyi kazi kamwe, na onyesho la kuchungulia haliwezi kupakia kurasa za mbali, fomu au faili kutoka kwa kompyuta yako. Hili ni la makusudi: wakala anapaswa kuwa na uwezo wa kukuonyesha matokeo bila kupokea kivinjari cha moja kwa moja ndani ya dirisha la upendeleo.

Onyesho la kukagua picha linakubali faili za PNG, JPEG, GIF na WebP kutoka `/workspace` au folda iliyoshirikiwa. Mpangishi huidhinisha faili na kutuma data ya picha ya dirisha, kamwe sio njia ya mwenyeji. Jukwaa linaweza kubeba picha kadhaa; tumia mishale, vitone au vitufe vya vishale vya kushoto na kulia ili kuvinjari.

### Vifungo, sehemu za maandishi, sehemu za picha na sehemu za faili

Kwa onyesho la kukagua la kawaida, mratibu anaweza kuongeza vitufe, sehemu za maandishi, sehemu za picha, sehemu za faili au fomu ya swali fupi chini ya onyesho la kukagua. Vidhibiti hivi ni vya hiari, na msaidizi huchagua lebo zao. Kitufe hutuma kitambulisho chake cha kitendo; sehemu ya maandishi hutuma unachoandika. Jibu la jukwa pia humwambia msaidizi ni picha gani ulikuwa unatazama. Vifungo vya kukagua kazi vilivyofafanuliwa hapa chini ni vighairi pekee: Deepsand anamiliki vidhibiti hivyo.

**uwanja wa picha** hufungua kiteua picha asili au inakubali faili ya PNG, JPEG, GIF au WebP iliyodondoshwa. A **uga wa faili** inakubali faili yoyote. Aidha inaweza kukubali folda iliyodondoshwa: Deepsand anauliza ikiwa itaipa folda ufikiaji wa kusoma, ipe ufikiaji wa kusoma / kuandika, au unakili kwenye folda ya muda ya sandbox inayoingia. Faili au folda ndani ya `/workspace` au ruzuku inaitwa ambapo sanduku la mchanga tayari linaiona; kitu chochote kutoka mahali pengine kinakiliwa kwa `/tmp/deepsand-incoming` baada ya kuthibitisha. Faili kubwa hufuata sheria za terminal: zaidi ya 64 MiB huenda kwenye folda ya viambatisho vinavyoungwa mkono na diski katika hali ya kudumu ya kisanduku cha mchanga badala ya inayoungwa mkono na RAM `/tmp`, faili za 128 MiB au zaidi omba uthibitisho wa saizi kwanza, na maswali ya nje na faili kubwa yanajumuishwa katika mazungumzo moja yanapotumika. Viteua na baiti zilizobandikwa zimewekewa ukubwa wa 25 MB. Njia za kisanduku cha mchanga pekee ndizo zinazorejeshwa kwa modeli, kamwe sio njia ya mwenyeji.

Onyesho la kuchungulia la HTML na picha pia zinaweza kubeba **fomu ya swali**: maoni moja ya hiari, au msururu mfupi wa maswali yaliyowasilishwa pamoja. Kila swali hupata lebo asilia na kishikilia nafasi cha hiari au uga wa mistari mingi nje ya onyesho la kukagua. Jibu linakuja na majibu mengine ya uwasilishaji; bado ni data ya modeli, sio uamuzi wa ruhusa.

### Ukaguzi wa kazi inayodhibitiwa na mwenyeji

Picha inapomaliza kazi inayoendelea, msaidizi anaweza kupita `task_review: { task_id }` kwa `deepsand_show_image`. Deepsand inaongeza vibonye vyake vya kudumu vya **Tia alama kuwa kazi imekamilika** na **Tia alama kuwa kazi haijakamilika** chini ya picha, na lebo zilizojanibishwa na mitindo thabiti ya kijani/nyekundu. Mratibu hutoa tu kitambulisho cha kazi: haiwezi kuchagua lebo zao, rangi, matokeo au bendera ya idhini, na haiwezi kuongeza vitendo vya kitufe pamoja na ukaguzi wa kazi (bado inaweza kuuliza maswali ya maoni). Hii huzuia vidhibiti vya uamuzi kutoka mikononi mwa msaidizi.

Mbofyo wako husasisha foleni ya kazi yenyewe:

- **Tia alama kuwa kazi imekamilika** huashiria kazi iliyofanywa.
- **Tia alama kuwa kazi haijakamilika** huweka kazi wazi na huzuia zana ya kukamilisha ya mratibu kwa kazi hiyo hadi uidhinishe ukaguzi wa baadaye.

Jukumu linaweza kuhitaji uidhinishaji wa picha kwa kila kazi, au kupitia chaguomsingi la kimataifa katika **Mipangilio → Wakala → Kukamilika kwa kazi**. Tazama [Kazi na idhini ya kukamilisha](#tasks-and-completion-approval). Jibu la ukaguzi wa kazi bado ni data ya modeli na haitoi ufikiaji, folda, mahali pa mtandao au siri.

Majibu matatu yanayowezekana ni:

- **Imewasilishwa** — umechagua kitufe au ulituma sehemu. Msaidizi hupokea chaguo na njia yoyote ya maandishi au viambatisho. Kwa ukaguzi wa kazi, jibu hubeba uamuzi wako wa kazi na mwenyeji tayari ameshasasisha kazi.
- **Imefungwa** — umetupilia mbali onyesho la kukagua bila kuchagua. Msaidizi anaambiwa asifungue tena hiyo hiyo.
- **Imezuiwa** — pia ulizima uwezo huu wa kuonyesha kwa mradi. Hiyo ni ya mwisho kwa mradi; iwashe tena katika **Zana** ukibadilisha nia yako.

Onyesho la kukagua ni **si kidirisha cha ruhusa**. Kujibu moja hakutoi folda, mahali pa kufikia mtandao au siri. Wakati msaidizi anahitaji ufikiaji, hiyo bado hutumia ombi la ruhusa ya kawaida.

### Skrini nzima, kusimamisha na kuzuia

Tumia kitufe cha kona nne kupanua onyesho la kukagua dirisha zima, na nyekundu **×** kuifunga. Menyu ya **…** ina **Sitisha uendeshaji wa wakala** na **Zuia kwa mradi huu**.

**Funga** anaondoa dirisha ibukizi na kuruhusu kielelezo kiendelee na matokeo. **Sitisha uendeshaji wa wakala** husimamisha zamu ya sasa badala yake: Deepsand hufunga ombi, huyeyusha kisanduku cha mchanga ikiwa kidukizo kilikuwa kikishikilia, na hutuma usumbufu sawa wa Esc kama terminal. Mradi na chombo chake kinaendelea kufanya kazi. Kuzuia huzima uwezo wa kuonyesha kwa mradi, na hiyo ni ya mwisho hadi utakapoiwasha tena katika **Zana**.

Deepsand anakumbuka skrini nzima kando kwa onyesho la kukagua kwanza na picha za HTML, kwa hivyo onyesho la kukagua linalofuata la aina kama hiyo litafungua jinsi ulivyoiacha mara ya mwisho.

### Ibukizi zilizorejeshwa

Ombi la ruhusa ambalo halijajibiwa au onyesho la kuchungulia halitupiwi wakati kipindi kinasimama, programu inafungwa, au Docker Desktop inalala. Mwenyeji huhifadhi ombi; kwenye Run inayofuata itaendelea na mazungumzo ya mwisho na kufungua tena dirisha ibukizi kwa **"Imerejeshwa kutoka kwa kipindi cha awali. Jibu lako litarejesha mazungumzo."**

Kujibu hurekodi uamuzi wa kawaida na kupanga jibu kwenye foleni kwenye mazungumzo yanayoendelea. Simu ya zamani ya chombo cha ndani haitumiki tena, kwa hivyo mazungumzo sawa hayawezi kufungua tena baada ya kujibu; uamuzi hutolewa kwa mfano badala ya kupotea na mchakato uliosimamishwa. Mara baada ya CLI kuripoti kuwa kipindi chake kimepakia na ingizo lake la haraka liko tayari, Deepsand huwasilisha ujumbe uliowekwa kwenye foleni na kujaribu tena ikiwa uwasilishaji wa kwanza umeunganishwa. Ingizo lililoandikwa husubiri hadi uwasilishaji huo ukamilike badala ya kuiunganisha. Jibu ibukizi lililorejeshwa halifuatiwi na kiotomatiki `/continue`, kwa sababu jibu tayari ni mwendelezo.

## Kazi na idhini ya kukamilisha

Kichupo cha **Kazi** kinashikilia foleni ya kazi kwa mradi huo. Andika kazi katika mtunzi, kwa hiari ambatisha faili au folda, na uchague kama **Tuma kiotomatiki** ataiwasilisha mara tu wakala anapoulizwa. Viambatisho vinanakiliwa au kutatuliwa kwenye kisanduku cha mchanga wakati kazi inatumwa, na wakala hupokea njia za kisanduku cha mchanga badala ya njia za seva pangishi. Foleni hiyo hiyo inaonyeshwa kwa wakala kupitia zana zake za kazi (`deepsand_tasks_list`, `deepsand_task_claim`, na zana zinazohusiana).

Jukumu linaweza kuwa **Inasubiri**, **Imetumwa**, **Kusubiri jibu**, au **Imekamilika**, na inaweza kuwekwa alama **Imerukwa**. Unaweza kuhariri, kupanga upya, kuweka alama kuwa umekamilika, kufungua upya au kufuta kazi kutoka safu mlalo yake. Wakati wakala anauliza swali juu ya kazi, kazi imeegeshwa kama **Kusubiri jibu** ili wakala aendelee na kazi nyingine; jibu kwenye kichupo cha Majukumu na kazi inakuwa inasubiri tena. Wakala anaweza pia kupendekeza kazi za ufuatiliaji katika kadi ya pendekezo isiyo ya kuzuia; maingizo yanayokubalika huongezwa kama kazi zinazosubiri na utumaji kiotomatiki. Foleni ni data ya wakala, kamwe ruhusa: hakuna kitu ndani yake kinachopanua kile sanduku la mchanga linaweza kufikia.

### Idhini ya kukamilika

Kila kazi ina sheria ya kukamilisha:

- **Mipangilio → Wakala → Kukamilika kwa kazi** huweka chaguo-msingi la programu nzima: **Ruhusu kukamilika kwa kimya** (chaguo-msingi) huruhusu wakala kumaliza na `deepsand_task_complete`; **Inahitaji idhini ya picha** anakataa chombo hicho.
- Kila kazi inaweza kubatilisha chaguo-msingi kutoka kwa kiteuzi **Kukamilika** katika safu mlalo yake au katika mtunzi wa kazi mpya: **Tumia chaguomsingi la kimataifa**, **Ruhusu kukamilika kwa kimya**, au **Inahitaji idhini ya picha**. Mpangilio wa kila kazi hushinda chaguomsingi la kimataifa.

Wakati kazi inahitaji idhini ya picha, lazima wakala amalize kwa mapitio ya kazi ya picha (`deepsand_show_image` na `task_review: { task_id }`), ambayo inahitaji kuonyesha picha kuwezeshwa, au unaweza kuweka alama kwenye kazi uliyofanya mwenyewe kwenye kichupo cha Majukumu. `deepsand_task_complete` imekataliwa na mwenyeji kwa kazi hizo. Baada ya kuchagua **Tia alama kuwa kazi haijakamilika** katika ukaguzi, mwenyeji anakataa zana ya kukamilisha ya wakala kwa kazi hiyo hadi uidhinishe ukaguzi wa baadaye. Kuashiria kazi iliyofanywa na vifungo vya ukaguzi wa kazi ni vitendo vya waendeshaji; sio ruzuku za ruhusa na kamwe usipanue sanduku la mchanga.

## Mawakala na subagents

Kichupo cha **Mawakala** kinaonyesha mti wa wakala na vidirisha vya nukuu vya kusoma pekee kwa mradi unaotumika. DeepCode inaweza kuendesha mawakala ndani ya mchakato sawa wa CLI, kumpa kila mtoto muktadha wake huku kisanduku cha mchanga na ruhusa zikishirikiwa. Mti huorodhesha wakala mkuu na wasaidizi wake wenye hadhi na hesabu za ishara; **Fungua mawakala amilifu** inakuwezesha kutazama nakala kadhaa bega kwa bega.

Kuchagua wakala huzingatia terminal iliyoshirikiwa kwenye kikao hicho, na kituo cha mwisho kwenye kichupo cha Mawakala hutumia terminal sawa na kichupo cha **Kituo**: mawakala wa kubadili hubadilisha mtazamo, sio mchakato wa wakala wa msingi. Subagents ni muhimu kwa kazi za kujitegemea kwenye foleni; wanarithi sanduku la mchanga la mradi na hawawezi kujitolea wenyewe, au wakala wa mzazi, ufikiaji wowote wa ziada.

## Mandhari na athari za sauti

**Mipangilio → Mandhari** hubadilisha jinsi dirisha na terminal inavyoonekana. Mandhari hutumika mara moja na huhifadhiwa kwa mipangilio yako:

- **Usiku wa manane** — mandhari asilia meusi na chaguomsingi.
- **Jioni ya Pipi** — mandhari ya zambarau iliyokolea yenye lafudhi ya waridi.
- **Mwangaza wa mchana** - mandhari safi ya mwanga.
- **Frutiger Aero** — rangi ya bluu na kijani inayong'aa yenye uhuishaji wa viputo vya hiari.
- **Sunset Ember** — kaharabu iliyokolea na mikunjo ya waridi.
- **Mkimbiaji wa T-Rex** — mandhari ya karatasi ya joto yenye kikimbiaji cha pikseli inayojicheza nyuma ya vidirisha. Bonyeza `W`, `↑` au `Space` kuchukua nafasi na kuruka; otomatiki huanza tena baada ya sekunde chache. Zima mwendo ili kuondoa kikimbiaji kabisa.
- **Jua la mvuke** — onyesho la utaratibu la neon la machweo yenye vibao vitatu (**Magenta Sunset**, **Miami Aqua** na **Chrome Usiku wa manane**), kitelezi cha **Kasi ya upeo wa macho** kutoka 60 hadi 160 BPM (chaguo-msingi 112) na hiari **Michanganyiko ya CRT**.

**Mwendo wa mada** inaweza kuzimwa duniani kote ili kuondoa safu za mapambo kama vile viputo vya Frutiger Aero, kikimbiaji cha T-Rex na tukio la Vaporwave. **Kasi ya uhuishaji** hukadiria mwendo wa mada iliyochaguliwa; 100% ni kawaida. Mipangilio ya mandhari na uhuishaji ni mapendeleo ya dirisha la ndani na haibadilishi sandbox, ruhusa au sera ya mtandao.

**Mipangilio → Athari za sauti** hucheza sauti fupi wakati Deepsand anahitaji umakini wako. Athari za sauti zimezimwa kwa chaguomsingi. Ikiwezeshwa, unaweza kuchagua sauti na sauti kwa kila tukio - wakala anaomba ruhusa au anahitaji jibu, wakala anaonyesha wasilisho, taswira ya wakati wa kukimbia inakamilika, au sanduku la mchanga linasimama bila kutarajia au kushindwa kuanza. Tukio lolote linaweza kutumia uwekaji awali uliojengewa ndani au faili maalum ya sauti unayopakia (MP3, WAV, OGG, M4A, AAC, FLAC au WebM, hadi MB 8 kila moja). Kiasi ni asilimia ya sauti ya kawaida na inaweza kuongezwa hadi 1000%. Masharti mawili ya hiari huweka kikomo wakati sauti zinapocheza: tu wakati umekuwa mbali na kibodi kwa muda uliochaguliwa (sekunde 30 hadi dakika 15), na/au tu wakati dirisha la Deepsand halijaangaziwa. Ikiwa zote mbili zimewashwa, zote mbili lazima ziwe kweli. **Cheza sauti ya jaribio** hucheza sauti hata madoido ya sauti yakiwa yamezimwa. Sauti ni kipengele cha ndani cha UI; haziathiri tabia ya wakala au sanduku la mchanga.

## Muda wa kutofanya kitu na hali

Deepsand anasitisha kisanduku cha mchanga baada ya dakika tano za utulivu. Kusoma au kujaza kidirisha ibukizi kama shughuli; dirisha ibukizi ambalo halijajibiwa linachukuliwa kuwa halina kitu mara tu likiwa limefunguliwa kwa muda huo huo, na ombi lake limehifadhiwa kwa Run inayofuata.

Baada ya dakika thelathini za utulivu, wakati kila sanduku la mchanga tayari halifanyi kazi, Deepsand inasimamisha Docker Desktop ili kuweka kumbukumbu yake. Chombo ambacho hakiwezi kuhesabu - mfano wa programu nyingine, mwingine Deepsand au yatima - huweka VM ikiendelea.

Dirisha linaonyesha hali katika sehemu tatu:

- **Orodha ya mradi:** **kuuliza** kwa ombi ambalo halijashughulikiwa, **uliofanyika** wakati uamuzi uko wazi, na **bila kazi** wakati sanduku la mchanga limesitishwa kwa kutotumika.
- **Upau wa kituo:** "imesitishwa wakati bila kufanya kitu - andika ili kuendelea", "umesitishwa wakati unangojea jibu lako", au "rejelea..." wakati wa mibofyo ya kwanza.
- **Docker hali:** **Docker amelala** baada ya hatua ya pili, kwa kitufe cha **Anza Docker Desktop**. Menyu ya nguvu ya Docker hubadilika kati ya **Anza** na **Anzisha upya** kwa njia ile ile.

## Acha kwenye Desktop na tray

Kitufe cha kuwasha/kuzima kilicho chini ya utepe wa kushoto hufungua menyu ndogo na **Punguza kwa Tray**, kitendo cha Docker kinachoonyesha **Anza Docker Desktop** wakati kimelala na **Anzisha upya Docker Desktop** kinapoendelea, na **Acha kwa Kompyuta ya Mezani**. Kuacha ni kutoka kwa kweli: huondoa ikoni ya trei, hufunga dirisha na kusimamisha masanduku ya mchanga. Haiachi mchakato uliofichwa kwenye upau wa kazi.

Kuacha pia kunaacha Docker Desktop kwa chaguo-msingi, baada ya sanduku kusimamishwa, kwa hivyo VM ya Docker haibaki mkazi. Docker Desktop husimamishwa tu wakati hakuna kontena nyingine inayoitumia, kwa sababu kuisimamisha huisha kila kontena kwenye mashine. **Mipangilio → Jumla → Inafunga → Acha Docker Desktop Deepsand inapojiondoa** huzima hii; trei ya **Acha na usimamishe masanduku ya mchanga** inafuata kanuni hiyo hiyo.

Kitufe cha kawaida cha kufunga kinafuata **Mipangilio → Jumla → Inafungwa**:

- Na **karibu na tray** imezimwa, kufunga dirisha huzuia sanduku za mchanga na kuacha, na mpangilio wa Docker Desktop unatumika kama inavyofanya kwa menyu ya nishati.
- Pamoja nayo, dirisha linaficha na icon ya tray ni njia ya kurudi; Docker Desktop ameachwa peke yake.

**Mipangilio → Jumla → Kuanzisha** inadhibiti ikiwa Deepsand inaanza, na dirisha, au nyuma bila moja. Mwanzo wa mandharinyuma huweka ikoni ya trei inapatikana ili dirisha liweze kufunguliwa.

## Kuanzisha tena miradi na mazungumzo yanayoendelea

Mipangilio miwili tofauti katika **Mipangilio → Jumla → Tabia** kudhibiti kinachotokea mradi unapoanza:

- **Rejesha miradi inapozinduliwa** (zimezimwa kwa chaguo-msingi) huanza kila mradi uliokuwa ukiendeshwa Deepsand ilipofungwa mara ya mwisho. Mabadiliko ya kila mradi **Katika uzinduzi** katika **Ruhusa** yanaendelea kupatikana kwa kuanzisha mradi huo pekee.
- **Endelea kiotomatiki unapoanza** (kwa chaguo-msingi) hutuma `/continue` mwanzo unapoanza tena mazungumzo ya awali na `--last`, kama ulibonyeza **Kimbia** au mradi ulianza tena wakati wa uzinduzi.

Kabla ya kutuma `/continue`, Deepsand husoma faharasa ya kipindi cha DeepCode kutoka kwa kiasi cha hali ya mradi na kuangalia hali ya mazungumzo ambayo `--last` yatafunguliwa. Zamu ambazo hazijakamilika pekee — `processing`, `pending` au `failed` - zinaendelea. Kipindi cha `completed` kimesalia peke yake kwa sababu kazi tayari imekamilika, `interrupted` anarekodi kusimama kwa makusudi, na majimbo ambayo ni ya jibu la mwendeshaji (`waiting_for_user`, `ask_permission`, `permission_denied`) hazipewi zamu ya sintetiki. Hali isiyoweza kusomeka huruka kuendelea kiotomatiki badala ya kubahatisha.

Kipindi kipya hakipokei `/continue`. Pia inarukwa wakati jibu ibukizi lililorejeshwa tayari limewekwa kwenye foleni, wakati kikao kimekaa kwenye haraka ya GUI iliyorejeshwa (kujibu haraka hiyo ni mwendelezo), au wakati ruhusa au dirisha ibukizi la onyesho linapoonekana kwanza, au uliposimamisha uliopita kimbia mwenyewe na `Ctrl+T`, `Esc`, **Acha**, au **Sitisha uendeshaji wa wakala**. Deepsand inasubiri CLI iliyorejeshwa ili kuripoti kuwa ingizo lake la haraka liko tayari kabla ya kuwasilisha `/continue` au jibu lililowekwa kwenye foleni, inajaribu tena wasilisho ambalo liliunganishwa na arifa, na hushikilia ingizo lililoandikwa hadi uwasilishaji ukamilike badala ya kuiruhusu iunganishe na ujumbe. Kuendelea kiotomatiki hutumia tokeni za modeli bila arifa mpya, kwa hivyo inaweza kuzimwa kimataifa au kubatilishwa kwa kila mradi katika **Ruhusa → Inapozinduliwa** (**Tumia mpangilio wa kimataifa**, **Endelea kila wakati**, au **Kamwe usiendelee kiotomatiki**).

## Kiashiria cha bei cha DeepSeek

Wakati muundo uliotatuliwa wa mradi uliochaguliwa API ni mwisho wa DeepSeek (`api.deepseek.com`, pamoja na njia zake za toleo), kichwa kinaonyesha beji ya **Bei ya kuongezeka kwa DeepSeek** au **DeepSeek mbali-kilele**. Miradi inayoelekezwa kwa mtoa huduma mwingine haipati beji, hata kama itataja muundo wa DeepSeek.

Rasmi wa DeepSeek API hutoza viwango vya juu katika madirisha ya siku mbili za wiki - **01:00–04:00 UTC** na **06:00–10:00 UTC**, Jumatatu hadi Ijumaa. Mwishoni mwa wiki na sikukuu za umma za Kichina hazina kilele; kiashiria hakifuatilii kalenda ya likizo ya Kichina, na chati inasema hivyo.

- **Elea juu** juu ya beji ili kuonyesha chati ya kila wiki huku kielekezi kikisalia kwenye beji au chati.
- **Bofya** kubandika chati ifunguke hadi ubofye beji tena, ubofye mahali pengine, au ubonyeze Escape.
- Chati hupangwa kwa siku katika saa za eneo lako, na upeo wa juu katika fomu ya saa 12 AM/PM. Dakika huonyeshwa tu wakati sio sifuri, kwa hivyo `11PM` inaonyeshwa badala ya `11:00PM`, wakati eneo la nusu saa linaonyesha `6:30AM`.
- Alama ya wima angavu kwenye safu mlalo ya leo huonyesha saa ya sasa ya ndani na husogea pamoja na saa, ikijumuisha kwenye safu mlalo ya siku inayofuata baada ya saa sita usiku.

## Masasisho na zana zilizoakibishwa

**Mipangilio → Sasisho** huonyesha toleo la sasa, hutafuta toleo jipya zaidi na kusasisha masasisho yaliyotiwa saini. Kusakinisha sasisho kunaanza upya Deepsand na kuacha kuendesha visanduku vya mchanga.

Deepsand huweka zana inazounda kwenye kache ili muundo unaofuata wa picha uweze kuzinakili badala ya kuzikusanya au kuzipakua tena. Cache ni salama kuondoka peke yake:

- Kiingilio kinajengwa upya baada ya wiki mbili.
- Programu inauliza npm na crates.io wanachotoa kwa matoleo yaliyohifadhiwa muda mfupi baada ya kuanza na kila saa sita. **Angalia sasa** huendesha hundi sawa mara moja.
- Ingizo la akiba ambalo si sahihi kwa muundo linatupwa, haliaminiki. DeepCode CLI imebandikwa kwenye toleo lililojaribiwa la toleo na ni sehemu ya masahihisho ya wakati wa utekelezaji, kwa hivyo kubadilisha pini hutengeneza upya safu hiyo kwenye Run inayofuata.

## Docker Desktop hisa

Docker Desktop hurekodi kila folda inayotumika kama sehemu ya kufunga na haiondoi maingizo folda inapopotea. Orodha ndefu ya maingizo ya zamani inaweza kufanya safu yake ya Windows ya kushiriki faili polepole na uwezekano wa kuning'inia.

**Mipangilio → Sanduku la mchanga → Docker Desktop hisa** inaonyesha ni hisa ngapi zimesanidiwa na ngapi hazipo tena. **Punguza hisa za zamani** ataacha Docker Desktop, inahifadhi faili ya mipangilio yake, huondoa tu hisa ambazo njia zake hazipo, inaanza Docker Desktop tena na kuthibitisha kuwa injini inajibu. Njia zilizopo haziondolewi kamwe.

Hiki ni kitendo cha matengenezo, si kitu ambacho Deepsand hufanya wakati wa matumizi ya kawaida. Kupogoa husimamisha kila kontena kwenye mashine huku Docker Desktop ikiwashwa tena.

## Wakati Docker Desktop anaacha kujibu

Kabla ya kisanduku cha mchanga kuanza, Deepsand huendesha uchunguzi ulio na mipaka wa kusoma dhidi ya kila saraka ya mwenyeji ambayo inakaribia kuwekwa. Docker Desktop bado anaweza kujibu ndege yake ya udhibiti (`version`, `ps`, `create`) huku safu yake ya kushiriki faili ikiacha kuhudumia simu ya `docker cp` nyuma ya uchunguzi huo. Uchunguzi unasubiri sekunde 15, kisha inaripoti wakati wa kukimbia wa kontena kama haujibu badala ya kulaumu saraka, na ukanda wa hali na kisanduku cha hitilafu toa **Anzisha upya Docker Desktop** na ujaribu tena.

Deepsand haiwanzishi tena Docker Desktop kiotomatiki, kwa sababu hiyo inaisha kila kontena kwenye mashine. Pia huzuia usafishaji wa chombo kufanya kazi wakati wa kuanza: kufagia yatima wa mwanzo na kufagia mara kwa mara kuruka wakati wa kuanza kukimbia, na usafishaji ambao tayari unaendelea kukamilika kabla ya uchunguzi wa mlima kuanza, kwa hivyo kufuta kontena iliyopitwa na wakati iliyopachikwa hakuwezi kuendesha uchunguzi.

## Windows onyo la uoanifu

Docker Desktop inahitaji Windows 10 22H2 (jenga 19044) au mpya zaidi. Kwenye jengo la zamani la Windows, au wakati mwenyeji ana historia ya kuzima au kukagua hitilafu zisizotarajiwa, Deepsand inaonyesha onyo baada ya dirisha kufunguliwa. Kamwe haizuii mwanzo: **Endelea hata hivyo** anaikataa kwa uzinduzi huo, na **Usionyeshe hii tena** huizima katika **Mipangilio → Jumla → Tabia → Onya wakati muundo huu wa Windows haukubaliwi na Docker Desktop**. Kuganda kwa seva pangishi kwenye jengo lisilotumika ni tatizo la mwenyeji; `deepsandctl doctor` huchapisha muundo wa Windows, rekodi za hivi majuzi za kuzima bila kutarajiwa na hitilafu ya mwisho ili iweze kutambuliwa baada ya kuwasha upya.

## Ufikiaji wa mbali

**Mipangilio → Ufikiaji wa mbali** inaweza kutumika Deepsand dirisha kwa kifaa kingine kupitia HTTP. Imezimwa kwa chaguo-msingi.

Inapowashwa, kila msikilizaji ana tokeni ya mpokeaji, kufungia nje baada ya majaribio yasiyofaulu ya mara kwa mara na maisha ya hiari katika kuwashwa tena. Zima maisha chaguomsingi isipokuwa unahitaji kipindi cha mbali cha muda mrefu: dirisha lililofunguliwa kwa mchana mmoja bado halipaswi kufunguliwa mwezi ujao.

Wateja wa mbali wanaweza kutumia mradi sawa na sehemu ya awali, lakini hawawezi kuchukua nafasi ya kitambulisho cha mfano wa mwenyeji, kusakinisha sasisho au kuacha mchakato wa seva pangishi. Hizo zinasalia kuwa vitendo vya kompyuta ya mezani pekee.

## Kurasa zinazohusiana

- [Kwa kutumia DeepCode terminal](./deepcode-terminal)
- [Jinsi sandbox inavyofanya kazi](./security)
- [Maswali yanayoulizwa mara kwa mara](./faq)
