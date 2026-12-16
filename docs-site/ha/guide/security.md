---
title: Yadda akwatin yashi ke aiki
description: >-
  Abin da Deepsand ke tilastawa, abin da kuka yanke shawara, da abin da akwatin yashi ba zai iya
  kaiwa ba.
---

# Yadda akwatin yashi ke aiki

A bayyane: mataimaki na iya aiki a cikin aikin da kuka zaɓa da kuma a cikin manyan fayilolin da kuka yarda, kuma babu wani wuri a kan kwamfutarka.

Alkawarin Deepsand kunkuntar ne kuma abin iya gwadawa: akwatin yashi na iya isa ga kundin tsarin aiki da kundayen adireshi da kuka bayar a sarari, kuma ba komai ba.

## Iyakar

Kwanin ba shi da ra'ayi na tsarin fayil ɗin mai watsa shiri ban da ɗaurin ɗaure Deepsand ya zaɓa. Sauran hanyoyin masaukin ba su wanzu a cikin wurin tudun sunaye na kwantena, don haka babu fayil ɗin masaukin da zai tsere zuwa.

Duk abin da aka kwatanta anan shine tsaro a cikin zurfin kan iyakar.

## Abin da aka tilasta

- Wurin aiki kawai da bayyanun tallafi ana hawa daga mai masaukin baki.
- An ɗora spool mai amsawa da kundin adireshi na jihohi karatu-kawai.
- An ƙi soketsan lokacin kwantena da suna.
- Tushen tsarin fayil ɗin ganga ana karantawa kawai, tare da girman tsarin fayil na wucin gadi don `/tmp` da `/run`.
- Ana warware hanyoyin haɗin gwiwa kafin a bincika hanya, don haka hanyar haɗin yanar gizo ba za ta iya ɓad da abin da aka haramta ba.
- Ana watsi da gata kafin DeepCode ya gudana, kuma `no-new-privileges` yana hana a dawo dasu.

## Hanyoyin sadarwa

| Yanayin | Abin da ya halatta |
| --- | --- |
| Babu | Ƙarshen ƙirar ƙirar kawai ta hanyar wakili na Deepsand. |
| An halatta | Ƙarshen ƙirar ƙirar, wakili, da runduna ko adireshi akan jerin izini. |
| Intanet | Samun damar Intanet, tare da toshe kewayon gida da na sirri a cikin akwati. |
| Cikakkun | Samun damar Intanet ba tare da toshe cibiyar sadarwar gida ba. Yi amfani da shi kawai lokacin da akwatin yashi yana buƙatar ainihin hanyar sadarwar ku ta gida. |

Sunan mai ba da izini yana wucewa ta hanyar wakili, wanda ke warware sunan da kansa kuma ya ƙi sakamako a sararin adireshi na sirri. Ana ba da izinin adireshin da aka ba da izini kai tsaye ta dokokin kwantena, saboda abokin ciniki na bayanai ko wasu shirye-shiryen da ba na HTTP ba zai iya amfani da wakili. Hakanan ana buga tashar jiragen ruwa mai suna a cikin shigarwa akan madaidaicin madaidaicin mai watsa shiri, ba a kan kowane ma'amala ba.

## Previews bayanai ne, ba lamba ba

Lokacin da mataimaki ya nuna samfotin HTML ko hoto, abun ciki yana inganta akan mai watsa shiri kafin taga ya gan shi. An tsabtace HTML, an cire rubutun da hanyoyin haɗin gwiwa, kuma ana yin shi a cikin iframe tare da sifa `sandbox` mara komai da manufofinta na `default-src 'none'`. JavaScript ba ya aiki, kuma samfotin ba zai iya loda albarkatun cibiyar sadarwa ko karanta fayilolin mai watsa shiri ba.

Dole ne hoto ya warware a cikin `/workspace` ko kyauta, ya zama sanannen PNG, JPEG, GIF ko fayil ɗin WebP, kuma a wuce shi zuwa taga azaman bayanai maimakon hanyar masauki. Carousel yana aiki da inganci iri ɗaya ga kowane nunin faifai kuma yana da iyakar girman jimla.

Maɓallai, filayen rubutu, filayen hoto, filayen fayil da siffofin tambaya waɗanda ke amsa samfoti ne na ƙasan ikon sarrafawa a wajen iframe. Mataimakin ba zai iya ba da sake kira ko URL ba. Amsar samfoti ita ce bayanai don ƙirar, ba za ta taɓa ba da izini ba: ba za ta iya ƙara tudu ba, ba da izinin mai watsa shiri ko fallasa asiri. Rufewa da toshewa shine yanke shawara; tarewa yana kashe ikon nuni don aikin. **Kashe aikin wakili** aiki ne na ma'aikaci na gida, ba amsa ko tallafi ba: yana rufe buƙatar kuma yana aika katsewar Esc iri ɗaya da tasha.

Loda hotuna da filin fayil suna tafiya ta hanyar haɗin kai ɗaya kamar yadda tashar tasha ta faɗo: fayil riga a cikin `/workspace` ko kuma ana ba da suna a wurin, fayil ɗin waje yana buƙatar tabbatarwa kafin a kwafi, kuma kawai hanyoyin sandbox sun isa samfurin. Yayin da samfoti ke riƙe akwatin yashi ya tsaya, mai watsa shiri yana narke akwati don kwafin ɗin kawai kuma ya sake dakatar da shi; juyowar wakili ya kasance a toshe akan bututun da ba a amsa ba. Ana liƙa ko zaɓin bytes akan 25 MB, kuma manyan fayiloli suna bin tabbaci iri ɗaya da ka'idojin adanawa da aka bayyana a ƙasa.

Fayil ɗin da aka dawo da shi shine fayil ɗin buƙata iri ɗaya kuma yana tafiya ta hanyar tabbatarwa ɗaya da hanyar amsawa. Alamar `deferred` an rubuta ta mai watsa shiri a cikin kundin tsarin mulki, wanda akwatin yashi yana ganin karantawa kawai; fayil ɗin nema ba zai iya da'awar shi ba. Sake kunna amsa yana gaya wa samfurin da aka dawo don tattara shi tare da `deepsand_check_request`; ba ta ba da kome da kanta. Ana ƙaddamar da sake kunnawa da zarar CLI ba ta aiki, kuma shigar da aka buga yana jira har sai ya ƙare.

## Jakunkuna da kuka haɗa

Zubar da babban fayil ƙudirin mai aiki ne bayyananne, ba wani abu da samfurin zai iya jawowa da kansa ba. Maganganun suna ba da tallafin karatu, kyautar karantawa/rubutu, kwafi cikin babban fayil mai shigowa na wucin gadi, ko soke.

Taimako yana tafiya ta hanyar canonicalization iri ɗaya, toshe-hanyoyin bincike-hanyoyi da tsarin hawa kamar kowane adireshi da aka raba, kuma yana iya sake kunna akwatin yashi don a iya ƙara sabon dutsen. Kwafi yana zuwa `/tmp/deepsand-incoming`, wanda ke waje da kowane dutse kuma yana ɓacewa lokacin da aka sake ƙirƙirar akwati. Alamun alamomi da fayiloli na musamman an tsallake su, kwafin yana da iyaka, kuma samfurin yana karɓar hanyoyin sandbox maimakon hanyoyin masauki. Sokewa bai haɗa komai ba kuma ya bar faɗakarwa ko bugu kamar yadda yake.

Fayil guda ɗaya da aka sauke sama da 64 MiB ana kwafin zuwa `/home/deepcode/.deepcode/attachments` a cikin ƙarar jihar mai goyon bayan faifai a maimakon RAM mai goyan bayan `/tmp`, don haka babban kaya ba zai iya ƙyale ƙwaƙwalwar ajiyar kwandon ba. Fayilolin da ke sama da 128 MiB kuma suna buƙatar tabbatar da girman girman kafin a kwafi kowane bytes, kuma fayil ɗin da yake babba kuma daga wajen aikin ana tabbatar da shi sau ɗaya a cikin magana ɗaya. Babu inda aka nufa da ke cikin tsaunin aikin ko tallafi, kuma ba ya fallasa hanyar da za ta iya zuwa ga samfurin.

## Gyaran sirri

Kafin buƙatun ƙira ya bar akwatin yashi, Deepsand ya maye gurbin sanannun ƙimar sirrin aikin da maɓallin API a jikin buƙatun tare da `[SECRET REDACTED]`. Hakanan yana sake canza waɗancan dabi'u daga fayilolin rubutu mai watsa shirye-shiryen kwafin zuwa cikin akwatin yashi, don haka jefar da `.env`, JSON ko log baya ɗaukar takaddun shaida cikin zance ta bazata. Fayilolin da ke cikin aikin ba a taɓa sake rubuta su ba.

Wannan rage haɗari ne, ba iyaka na sirri ba. Ya dace da madaidaicin ƙima da maƙasudin su na JSON ko URL; zai iya rasa ƙimar da aka raba, canzawa ko aka sanya ta ta wata hanya, ƙimar da ta fi guntu haruffa takwas, fayilolin binary ko matsa, da zirga-zirgar da wakili ke aikawa ta wani abokin ciniki na daban. Ba ya canza taken izini wanda ke tabbatar da kiran ƙirar.

## Abin da kuka yanke shawara

Deepsand baya bada dama ta atomatik. Buƙatar ta isa gare ku da hanya, mai masaukin baki, kayan aiki ko albarkatun da ake nema, kuma akwatin yashi yana tsayawa har sai kun yanke shawara.

An ƙi buƙatar wani abu da akwatin yashi ya rigaya ya samu tare da bayani, saboda izini ta atomatik zai zama izinin da ba ku taɓa bayarwa ba. Duk wani abu mai ban sha'awa ya isa gare ku.

## Abin da ba ya karewa

- Mai bada samfurin zai iya ganin abun ciki da ka aika masa.
- Fayilolin da kuka sanya a cikin filin aiki suna bayyane ga akwatin yashi kuma ana iya canza su ko share su.
- Kayan aiki mara kyau ko koyarwar ƙira na iya neman shiga. Hukuncin ya kasance naku.
- Docker kanta tana wajen iyaka. Ci gaba da sabunta Docker Desktop da tsarin aiki mai watsa shiri.

## Kara karantawa

Cikakken samfurin tsaro, gami da gwaje-gwajen da ke tabbatar da kowane kadara, yana cikin [docs/TSARO.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

An kwatanta gine-ginen a cikin [docs/ARCHITECTURE.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
