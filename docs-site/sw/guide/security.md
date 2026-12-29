---
title: Jinsi sandbox inavyofanya kazi
description: Nini Deepsand hutekeleza, unachoamua, na kile ambacho sanduku la mchanga haliwezi kufikia.
---

# Jinsi sandbox inavyofanya kazi

Kwa maneno wazi: msaidizi anaweza kufanya kazi katika mradi uliochagua na katika folda unazoidhinisha, na hakuna mahali pengine kwenye kompyuta yako.

Ahadi ya Deepsand ni finyu na inaweza kujaribiwa: kisanduku cha mchanga kinaweza kufikia saraka ya mradi na saraka unazotoa waziwazi, na hakuna kitu kingine chochote.

## Mpaka

Chombo hakina mwonekano wa mfumo wa faili wa mwenyeji zaidi ya vipandikizi vya kuunganisha Deepsand vilivyochaguliwa. Njia zingine za seva pangishi hazipo ndani ya nafasi ya majina ya kontena, kwa hivyo hakuna faili ya seva pangishi ya kutorokea.

Kila kitu kingine kilichoelezewa hapa ni ulinzi wa kina juu ya mpaka huo.

## Nini kinatekelezwa

- Nafasi ya kazi na ruzuku zilizo wazi pekee ndizo huwekwa kutoka kwa seva pangishi.
- Spool ya majibu na saraka ya hali imewekwa kusoma tu.
- Soketi za wakati wa kutumia chombo zimekataliwa kwa jina.
- Mfumo wa faili wa mzizi wa chombo unasomwa tu, yenye ukubwa wa mifumo ya faili ya muda ya `/tmp` na `/run`.
- Viungo vya ishara hutatuliwa kabla ya njia kuangaliwa, kwa hivyo kiungo hakiwezi kuficha lengo lililokatazwa.
- Mapendeleo yameachwa kabla ya kukimbia kwa DeepCode, na `no-new-privileges` inazuia zisirejeshwe.

## Njia za mtandao

| Hali | Inaruhusu nini |
| --- | --- |
| Hakuna | Mwisho wa kielelezo pekee kupitia proksi ya Deepsand. |
| Imeorodheshwa | Mwisho wa muundo, proksi, na seva pangishi au anwani kwenye orodha ya wanaoruhusu. |
| Mtandao | Ufikiaji wa mtandao, na safu za ndani na za kibinafsi zimezuiwa ndani ya kontena. |
| Kamili | Ufikiaji wa mtandao bila kizuizi cha mtandao wa ndani. Itumie tu wakati sanduku la mchanga linahitaji mtandao wako wa karibu. |

Jina la mpangishaji lililoorodheshwa hupitia proksi, ambayo hutatua jina lenyewe na kukataa tokeo katika nafasi ya anwani ya faragha. Anwani iliyoorodheshwa inaruhusiwa moja kwa moja na sheria za chombo, kwa sababu mteja wa hifadhidata au programu nyingine isiyo ya HTTP haiwezi kutumia seva mbadala. Lango iliyotajwa katika ingizo pia inachapishwa kwenye mpangilio wa nyuma wa seva pangishi, kamwe kwenye kila kiolesura.

## Uhakiki ni data, sio msimbo

Mratibu anapoonyesha onyesho la kukagua HTML au picha, maudhui yanathibitishwa kwenye seva pangishi kabla ya dirisha kuiona. HTML imesafishwa, maandishi na viungo vinaondolewa, na inatolewa kwa iframe yenye sifa tupu ya `sandbox` na sera yake ya `default-src 'none'`. JavaScript haifanyiki, na onyesho la kuchungulia haliwezi kupakia rasilimali za mtandao au kusoma faili za mwenyeji.

Picha lazima iamuliwe ndani ya `/workspace` au ruzuku, iwe faili inayotambulika ya PNG, JPEG, GIF au WebP, na ipitishwe kwenye dirisha kama data badala ya njia ya seva pangishi. Jukwaa linatumia uthibitishaji sawa kwa kila slaidi na lina kikomo cha jumla cha ukubwa.

Vifungo, sehemu za maandishi, sehemu za picha, sehemu za faili na fomu za maswali zinazojibu onyesho la kukagua ni vidhibiti asili vya seva pangishi nje ya iframe. Mratibu hawezi kusambaza simu au URL. Jibu la onyesho la kukagua ni data ya modeli, kamwe sio ruzuku: haiwezi kuongeza paa, kuruhusu seva pangishi au kufichua siri. Kufunga na kuzuia ni maamuzi ya kiolesura; kuzuia huzima uwezo wa kuonyesha kwa mradi. **Sitisha uendeshaji wa wakala** ni kitendo cha waendeshaji wa ndani, sio jibu au ruzuku: hufunga ombi na kutuma usumbufu sawa wa Esc kama wa kituo.

Vidhibiti vya kukagua kazi vinamilikiwa na mwenyeji kwa njia sawa. Kwa ukaguzi wa kazi ya picha, msaidizi hutoa tu kitambulisho cha kazi; Deepsand inaithibitisha, inatoa vibonye vyake vilivyowekwa vya **Tia alama kuwa kazi imekamilika** na **Tia alama kuwa kazi haijakamilika** vyenye lebo na rangi zisizobadilika, na kukataa lebo zozote, rangi, sehemu za matokeo au vitendo vya kitufe cha ziada kutoka kwa mratibu. Kubofya kunasasisha orodha ya kazi ya mradi kwenye seva pangishi: kamilisha kazi iliyofanywa, na haijakamilika huiweka wazi na inakataa zana ya kukamilisha ya kisanduku cha mchanga kwa kazi hiyo hadi uidhinishaji wa baadaye. Sera ya kukamilisha kazi (kwa kila kazi au chaguo-msingi la kimataifa) ni sheria ya mtiririko wa kazi inayotekelezwa na seva pangishi, sio uwezo wa sanduku la mchanga; kubofya kwa ukaguzi wa kazi kamwe haitoi folda, kituo cha mtandao, chombo au siri.

Upakiaji wa sehemu ya picha na faili hupitia njia sawa ya kiambatisho kama matone ya terminal: faili ambayo tayari iko ndani ya `/workspace` au ruzuku imetajwa mahali, faili ya nje inahitaji uthibitisho kabla ya kunakiliwa, na njia za sanduku la mchanga pekee hufikia mfano. Wakati onyesho la kuchungulia linashikilia kisanduku cha mchanga kimesitishwa, mwenyeji huyeyusha chombo kwa ajili ya nakala hiyo tu na kuisimamisha tena; zamu ya wakala inasalia kuzuiwa kwenye dirisha ibukizi ambalo halijajibiwa. Baiti zilizobandikwa au zilizochaguliwa zimewekewa ukubwa wa MB 25, na faili kubwa hufuata uthibitisho sawa na sheria endelevu za kuhifadhi zilizofafanuliwa hapa chini.

Dirisha ibukizi iliyorejeshwa ni faili sawa ya ombi na hupitia njia sawa ya uthibitishaji na majibu. Alama ya `deferred` imeandikwa na seva pangishi katika orodha ya hali, ambayo kisanduku cha mchanga kinaona kusomeka pekee; faili ya ombi haiwezi kuidai. Kucheza tena jibu huambia mtindo uliorejeshwa kuikusanya na `deepsand_check_request`; haitoi chochote peke yake. Mchezo wa marudio unawasilishwa mara tu CLI inapotumika, na ingizo lililoandikwa wakati huo huo husubiri hadi likamilike.

## Folda unazoambatisha

Kuangusha folda ni uamuzi wa wazi wa mwendeshaji, sio kitu ambacho mfano unaweza kuanzisha peke yake. Kidirisha kinatoa ruzuku ya kusoma, ruzuku ya kusoma/kuandika, nakala kwenye folda ya muda inayoingia ya sanduku la mchanga au ghairi.

Ruzuku inapitia uhalalishaji sawa, ukaguzi wa njia iliyozuiwa na sera ya kuweka kama saraka nyingine yoyote iliyoshirikiwa, na inaweza kuanzisha upya sandbox ili mlima mpya uweze kuongezwa. Nakala huenda kwa `/tmp/deepsand-incoming`, ambayo iko nje ya kila sehemu ya kupachika na kutoweka wakati kontena inapoundwa upya. Symlinks na faili maalum kurukwa, nakala imefungwa, na mfano hupokea njia za sandbox badala ya njia za mwenyeji. Kughairi hakuambatanishi chochote na kuacha kidokezo au ibukizi jinsi ilivyokuwa.

Faili moja iliyodondoshwa juu ya 64 MiB imenakiliwa kwa `/home/deepcode/.deepcode/attachments` katika kiwango cha hali inayoungwa mkono na diski ya sandbox badala ya inayoungwa mkono na RAM `/tmp`, kwa hivyo upakiaji mkubwa sana hauwezi kumaliza kumbukumbu ya kontena. Faili zilizo katika au zaidi ya 128 MiB pia zinahitaji uthibitisho wa ukubwa kabla ya baiti yoyote kunakiliwa, na faili ambayo ni kubwa na kutoka nje ya mradi inathibitishwa mara moja katika mazungumzo sawa. Hakuna lengwa lililo ndani ya kilima cha mradi au ruzuku, na hakuna njia inayoonyesha njia ya mwenyeji kwa mfano.

## Urekebishaji wa siri

Kabla ya ombi la mfano kuondoka kwenye sanduku la mchanga, Deepsand hubadilisha thamani za siri za mradi zinazojulikana na kibodi API katika chombo cha ombi na `[SECRET REDACTED]`. Pia hurekebisha maadili hayo kutoka kwa faili za maandishi ambazo nakala za mwenyeji kwenye sanduku la mchanga, kwa hivyo imeshuka `.env`, JSON au logi haibebi kitambulisho kwenye mazungumzo kwa bahati mbaya. Faili ambazo tayari ziko kwenye mradi hazijaandikwa tena.

Huu ni upunguzaji wa ajali, sio mpaka wa usiri. Inalingana na thamani kamili na usimbaji wao wa kawaida wa JSON au URL; inaweza kukosa thamani ambayo iligawanywa, kubadilishwa au kusimbwa kwa njia nyingine, thamani fupi kuliko vibambo nane, faili za binary au zilizoshinikizwa, na trafiki ambayo wakala hutuma kupitia mteja tofauti. Haibadilishi kichwa cha Uidhinishaji kinachothibitisha simu ya mfano.

## Unachoamua

Deepsand haitoi ufikiaji kiotomatiki. Ombi linakufikia kwa njia, seva pangishi, zana au nyenzo inayouliza, na sanduku la mchanga hukaa kusimamishwa hadi uamue.

Ombi la kitu ambacho sanduku la mchanga tayari linayo limekataliwa kwa maelezo, kwa sababu kibali kiotomatiki kitakuwa kibali ambacho hukutoa kamwe. Kitu chochote kisichoeleweka kinakufikia.

## Kile ambacho hakilindi dhidi yake

- Mtoa huduma wa kielelezo anaweza kuona maudhui unayotuma kwake.
- Faili unazoweka kwenye nafasi ya kazi zinaonekana kwenye kisanduku cha mchanga na zinaweza kubadilishwa au kufutwa.
- Chombo ambacho hakijaundwa vizuri au maagizo ya muundo bado yanaweza kuomba ufikiaji. Uamuzi unabaki kuwa wako.
- Docker yenyewe iko nje ya mpaka. Weka Docker Desktop na mfumo wa uendeshaji wa seva pangishi usasishwe.

## Soma zaidi

Muundo kamili wa usalama, ikijumuisha majaribio ambayo yanadai kila mali, iko katika [hati/SECURITY.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

Usanifu umeelezewa katika [hati/ARCHITECTURE.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
