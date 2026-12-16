---
title: Jinsi sandbox inavyofanya kazi
description: Nini Deepsand inatekeleza, unachoamua, na kile ambacho sanduku la mchanga haliwezi kufikia.
---

# Jinsi sandbox inavyofanya kazi

Kwa maneno wazi: msaidizi anaweza kufanya kazi katika mradi uliochagua na katika folda unazoidhinisha, na hakuna mahali pengine kwenye kompyuta yako.

Ahadi ya Deepsand ni finyu na inayoweza kujaribiwa: sanduku la mchanga linaweza kufikia saraka ya mradi na saraka unazotoa wazi, na hakuna kitu kingine chochote.

## Mpaka

Chombo hakina mwonekano wa mfumo wa faili mwenyeji zaidi ya vipandikizi vya Deepsand vilivyochaguliwa. Njia zingine za seva pangishi hazipo ndani ya nafasi ya majina ya kontena, kwa hivyo hakuna faili ya seva pangishi ya kutorokea.

Kila kitu kingine kilichoelezewa hapa ni ulinzi wa kina juu ya mpaka huo.

## Nini kinatekelezwa

- Nafasi ya kazi na ruzuku zilizo wazi pekee ndizo huwekwa kutoka kwa seva pangishi.
- Spool ya majibu na saraka ya hali imewekwa kusoma tu.
- Soketi za wakati wa kutumia chombo zimekataliwa kwa jina.
- Mfumo wa faili wa mzizi wa chombo ni wa kusomeka pekee, na mifumo ya faili ya muda ya ukubwa wa `/tmp` na `/run`.
- Viungo vya ishara hutatuliwa kabla ya njia kuangaliwa, kwa hivyo kiungo hakiwezi kuficha lengo lililokatazwa.
- Mapendeleo yameachwa kabla ya DeepCode kukimbia, na `no-new-privileges` inazuia kurejeshwa.

## Njia za mtandao

| Hali | Inaruhusu nini |
| --- | --- |
| Hakuna | Mwisho wa mfano pekee kupitia proksi ya Deepsand. |
| Imeorodheshwa | Mwisho wa muundo, proksi, na seva pangishi au anwani kwenye orodha ya wanaoruhusu. |
| Mtandao | Ufikiaji wa mtandao, na safu za ndani na za kibinafsi zimezuiwa ndani ya kontena. |
| Kamili | Ufikiaji wa mtandao bila kizuizi cha mtandao wa ndani. Itumie tu wakati sanduku la mchanga linahitaji mtandao wako wa karibu. |

Jina la mpangishi lililoorodheshwa hupitia seva mbadala, ambayo hutatua jina lenyewe na kukataa tokeo katika nafasi ya anwani ya faragha. Anwani iliyoorodheshwa inaruhusiwa moja kwa moja na sheria za chombo, kwa sababu mteja wa hifadhidata au programu nyingine isiyo ya HTTP haiwezi kutumia seva mbadala. Lango lililopewa jina la ingizo pia linachapishwa kwenye mpangilio wa nyuma wa seva pangishi, kamwe kwenye kila kiolesura.

## Uhakiki ni data, sio msimbo

Mratibu anapoonyesha onyesho la kukagua HTML au picha, maudhui yanathibitishwa kwenye seva pangishi kabla ya dirisha kuiona. HTML imesafishwa, hati na viungo huondolewa, na inatolewa kwa iframe yenye sifa tupu ya `sandbox` na sera yake ya `default-src 'none'`. JavaScript haifanyiki, na onyesho la kuchungulia haliwezi kupakia rasilimali za mtandao au kusoma faili za mwenyeji.

Picha lazima iamuliwe ndani ya `/workspace` au ruzuku, iwe faili inayotambulika ya PNG, JPEG, GIF au WebP, na ipitishwe kwenye dirisha kama data badala ya njia ya seva pangishi. Jukwaa linatumia uthibitishaji sawa kwa kila slaidi na ina kikomo cha ukubwa wa jumla.

Vifungo, sehemu za maandishi, sehemu za picha, sehemu za faili na fomu za maswali zinazojibu onyesho la kukagua ni vidhibiti asili vya seva pangishi nje ya iframe. Mratibu hawezi kusambaza simu au URL. Jibu la onyesho la kukagua ni data ya modeli, kamwe sio ruzuku: haiwezi kuongeza paa, kuruhusu seva pangishi au kufichua siri. Kufunga na kuzuia ni maamuzi ya kiolesura; kuzuia huzima uwezo wa kuonyesha kwa mradi. **Sitisha uendeshaji wa wakala** ni kitendo cha waendeshaji wa ndani, si jibu au ruzuku: hufunga ombi na kutuma usumbufu wa Esc sawa na wa terminal.

Upakiaji wa sehemu ya picha na faili hupitia njia sawa ya viambatisho kama vile vituo vya mwisho: faili ambayo tayari iko ndani ya `/workspace` au ruzuku imepewa jina mahali pake, faili ya nje inahitaji uthibitisho kabla ya kunakiliwa, na njia za kisanduku cha mchanga pekee ndizo hufikia muundo. Wakati onyesho la kuchungulia linashikilia kisanduku cha mchanga kimesitishwa, seva pangishi huyeyusha kontena kwa ajili ya nakala hiyo tu na kuisitisha tena; zamu ya wakala inasalia kuzuiwa kwenye dirisha ibukizi ambalo halijajibiwa. Baiti zilizobandikwa au zilizochaguliwa zimewekewa ukubwa wa MB 25, na faili kubwa hufuata uthibitisho sawa na sheria endelevu za kuhifadhi zilizofafanuliwa hapa chini.

Dirisha ibukizi iliyorejeshwa ni faili sawa ya ombi na hupitia njia sawa ya uthibitishaji na majibu. Alama ya `deferred` imeandikwa na mwenyeji katika saraka ya hali, ambayo sanduku la mchanga linaona kusoma tu; faili ya ombi haiwezi kuidai. Kurejesha jibu huambia modeli iliyorejeshwa kuikusanya na `deepsand_check_request`; haitoi chochote peke yake. Mchezo wa marudio unawasilishwa mara tu CLI inapoisha, na ingizo lililochapwa wakati huo huo husubiri hadi ikamilike.

## Folda unazoambatisha

Kuangusha folda ni uamuzi wa wazi wa mwendeshaji, sio kitu ambacho mtindo unaweza kuanzisha peke yake. Kidirisha kinatoa ruzuku ya kusoma, ruzuku ya kusoma/kuandika, nakala kwenye folda inayoingia ya muda ya sanduku la mchanga, au ghairi.

Ruzuku hupitia uhalalishaji sawa, ukaguzi wa njia zilizozuiwa na sera ya kupachika kama saraka nyingine yoyote iliyoshirikiwa, na inaweza kuwasha upya kisanduku cha mchanga ili kipachiko kipya kiongezwe. Nakala huenda kwa `/tmp/deepsand-incoming`, ambayo iko nje ya kila kitu cha kupachika na hupotea wakati kontena inapoundwa upya. Symlinks na faili maalum kurukwa, nakala imefungwa, na mfano hupokea njia za sandbox badala ya njia za mwenyeji. Kughairi hakuambatanishi chochote na kuacha kidokezo au ibukizi jinsi ilivyokuwa.

Faili moja iliyodondoshwa juu ya 64 MiB imenakiliwa hadi `/home/deepcode/.deepcode/attachments` katika kiwango cha hali inayoungwa mkono na diski ya sandbox badala ya `/tmp` inayoungwa mkono na RAM, kwa hivyo upakiaji mkubwa hauwezi kumaliza kumbukumbu ya kontena. Faili zilizo katika au zaidi ya 128 MiB pia zinahitaji uthibitisho wa ukubwa kabla ya baiti yoyote kunakiliwa, na faili ambayo ni kubwa na kutoka nje ya mradi inathibitishwa mara moja katika kidirisha sawa. Hakuna lengwa lililo ndani ya kilima cha mradi au ruzuku, na hakuna njia inayoonyesha njia ya mwenyeji kwa mfano.

## Urekebishaji wa siri

Kabla ya ombi la modeli kuondoka kwenye kisanduku cha mchanga, Deepsand hubadilisha thamani za siri za mradi zinazojulikana na ufunguo wa API wa kielelezo kwenye chombo cha ombi kwa `[SECRET REDACTED]`. Pia hurekebisha maadili hayo kutoka kwa faili za maandishi ambazo nakala za seva pangishi kwenye kisanduku cha mchanga, kwa hivyo `.env`, JSON iliyodondoshwa au logi haibebi kitambulisho kwenye mazungumzo kwa bahati mbaya. Faili ambazo tayari ziko kwenye mradi hazijaandikwa tena.

Huu ni upunguzaji wa ajali, sio mpaka wa usiri. Inalingana na thamani kamili na usimbaji wao wa kawaida wa JSON au URL; inaweza kukosa thamani ambayo iligawanywa, kubadilishwa au kusimbwa kwa njia nyingine, thamani fupi kuliko vibambo nane, faili za mfumo wa binary au zilizobanwa, na trafiki ambayo wakala hutuma kupitia mteja tofauti. Haibadilishi kichwa cha Uidhinishaji kinachothibitisha simu ya mfano.

## Unachoamua

Deepsand haitoi ufikiaji kiotomatiki. Ombi linakufikia kwa njia, seva pangishi, zana au nyenzo inayouliza, na sanduku la mchanga husalia kusitishwa hadi uamue.

Ombi la kitu ambacho sanduku la mchanga tayari linayo limekataliwa kwa maelezo, kwa sababu kibali kiotomatiki kitakuwa kibali ambacho hukutoa kamwe. Kitu chochote kisichoeleweka kinakufikia.

## Kile ambacho hakilindi dhidi yake

- Mtoa huduma wa kielelezo anaweza kuona maudhui unayotuma kwake.
- Faili unazoweka kwenye nafasi ya kazi zinaonekana kwenye kisanduku cha mchanga na zinaweza kubadilishwa au kufutwa.
- Chombo ambacho hakijaundwa vizuri au maagizo ya muundo bado yanaweza kuomba ufikiaji. Uamuzi unabaki kuwa wako.
- Docker yenyewe iko nje ya mpaka. Sasisha Docker Desktop na mfumo wa uendeshaji wa mwenyeji.

## Soma zaidi

Muundo kamili wa usalama, ikijumuisha majaribio ambayo hudai kila mali, iko katika [hati/SECURITY.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

Usanifu umeelezewa katika [hati/ARCHITECTURE.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
