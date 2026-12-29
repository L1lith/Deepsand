---
title: Yadda akwatin yashi ke aiki
description: >-
  Abin da Deepsand ke tilastawa, abin da kuka yanke shawara, da abin da akwatin yashi ba zai iya
  kaiwa ba.
---

# Yadda akwatin yashi ke aiki

A bayyane: mataimaki na iya aiki a cikin aikin da kuka zaɓa da kuma a cikin manyan fayilolin da kuka yarda, kuma babu wani wuri a kan kwamfutarka.

Alkawarin Deepsand kunkuntar ne kuma ana iya gwadawa: akwatin yashi na iya isa ga kundin tsarin aiki da kundayen adireshi da kuka bayar a sarari, kuma ba komai.

## Iyakar

Akwatin ba shi da ra'ayi na tsarin fayil ɗin mai masaukin baki ban da ɗaurin ɗaure Deepsand ya zaɓa. Sauran hanyoyin masaukin ba su wanzu a cikin wurin dutsen suna, don haka babu fayil ɗin rundunar da za a tsere zuwa.

Duk abin da aka kwatanta anan shine tsaro a cikin zurfin kan iyakar.

## Abin da aka tilasta

- Wurin aiki kawai da bayyanun tallafi ana hawa daga mai masaukin baki.
- An ɗora spool mai amsawa da kundin adireshi na jihohi karatu-kawai.
- An ƙi soketsan lokacin kwantena da suna.
- Tushen tsarin fayil ɗin kwantena abin karantawa ne kawai, tare da girman tsarin fayil na wucin gadi don `/tmp` da `/run`.
- Ana warware hanyoyin haɗin gwiwa kafin a bincika hanya, don haka hanyar haɗin yanar gizo ba za ta iya ɓad da abin da aka haramta ba.
- Ana barin gata kafin DeepCode gudu, kuma `no-new-privileges` ya hana a dawo dasu.

## Hanyoyin sadarwa

| Yanayin | Abin da ya halatta |
| --- | --- |
| Babu | Ƙarshen samfurin kawai ta hanyar Deepsand wakili. |
| An halatta | Ƙarshen ƙirar ƙirar, wakili, da runduna ko adireshi akan jerin izini. |
| Intanet | Samun damar Intanet, tare da toshe kewayon gida da na sirri a cikin akwati. |
| Cikakkun | Samun damar Intanet ba tare da toshe cibiyar sadarwar gida ba. Yi amfani da shi kawai lokacin da akwatin yashi yana buƙatar ainihin hanyar sadarwar ku ta gida. |

Sunan mai ba da izini yana wucewa ta hanyar wakili, wanda ke warware sunan da kansa kuma ya ƙi sakamako a sararin adireshi na sirri. Ana ba da izinin adireshin da aka ba da izini kai tsaye ta dokokin kwantena, saboda abokin ciniki na bayanai ko wasu shirye-shiryen da ba na HTTP ba zai iya amfani da wakili. Hakanan ana buga tashar jiragen ruwa mai suna a cikin shigarwa akan madaidaicin madaidaicin mai watsa shiri, ba a kan kowane ma'amala ba.

## Previews bayanai ne, ba lamba ba

Lokacin da mataimaki ya nuna samfotin HTML ko hoto, abun ciki yana inganta akan mai watsa shiri kafin taga ya gan shi. HTML yana da tsabta, an cire rubutun da mahaɗa, kuma ana yin shi a cikin iframe tare da sifa `sandbox` mara komai da nata `default-src 'none'` manufofin. JavaScript ba ya aiki, kuma samfotin ba zai iya loda albarkatun cibiyar sadarwa ko karanta fayilolin mai watsa shiri ba.

Dole ne hoto ya warware cikin `/workspace` ko kyauta, ya zama sanannen PNG, JPEG, GIF ko fayil ɗin Yanar Gizo, kuma a wuce shi zuwa taga azaman bayanai maimakon hanyar masauki. Carousel yana aiki da inganci iri ɗaya ga kowane nunin faifai kuma yana da iyakar girman jimla.

Maɓallai, filayen rubutu, filayen hoto, filayen fayil da sifofin tambaya waɗanda ke amsa samfoti ne masu sarrafa masaukin baƙi na asali a wajen iframe. Mataimakin ba zai iya ba da sake kira ko URL ba. Amsar samfoti ita ce bayanai don ƙirar, ba za ta taɓa ba da izini ba: ba za ta iya ƙara tudu ba, ba da izinin mai watsa shiri ko fallasa asiri. Rufewa da toshewa shine yanke shawara; tarewa yana kashe ikon nuni don aikin. **Kashe aikin wakili** aiki ne na ma'aikaci na gida, ba amsa ko kyauta ba: yana rufe buƙatun kuma yana aika katsewar Esc iri ɗaya da tasha.

Ikon duba ɗawainiya mallakar mai masaukin baki ne kamar haka. Don duba aikin hoto, Mataimakin yana ba da id ɗawainiya kawai; Deepsand tabbatar da shi, yana mai da nasa kafaffen maɓallan **Alama kammala aikin** da **Alama aikin bai cika ba** tare da ƙayyadaddun alamomi da launuka, kuma ya ƙi kowane tambari, launuka, filayen sakamako ko ƙarin ayyukan maɓalli daga mataimaki. Dannawa yana sabunta jerin ayyuka na aikin akan mai watsa shiri: cika alamar aikin da aka yi, kuma bai cika ba yana buɗewa kuma ya ƙi kayan aikin sandbox don wannan aikin har sai an amince da shi daga baya. Manufar kammala ɗawainiya (kowace ɗawainiya ko tsohowar duniya) ƙa'idar aiki ce ta mai aiki da mai watsa shiri ta aiwatar, ba iyawar akwatin yashi ba; danna bita na ɗawainiya baya ba da babban fayil ba, hanyar sadarwa, kayan aiki ko sirri.

Loda hotuna da filin fayil suna tafiya ta hanyar haɗe-haɗe iri ɗaya kamar faɗuwar tasha: fayil riga a ciki `/workspace` ko tallafi yana suna a wurin, fayil ɗin waje yana buƙatar tabbaci kafin a kwafi shi, kuma kawai hanyoyin sandbox sun isa samfurin. Yayin da samfoti ke riƙe da akwatin yashi, Mai gida ya narke akwati don wannan kwafin kuma ya sake dakatar da shi; juyowar wakili ya kasance a toshe akan bututun da ba a amsa ba. Ana liƙa ko zaɓin bytes akan 25 MB, kuma manyan fayiloli suna bin tabbaci iri ɗaya da ka'idojin adanawa da aka bayyana a ƙasa.

Fayil ɗin da aka dawo da shi shine fayil ɗin buƙata iri ɗaya kuma yana tafiya ta hanyar tabbatarwa ɗaya da hanyar amsawa. Alamar `deferred` mai masaukin baki ne ya rubuta shi a cikin kundin adireshi na jihar, wanda akwatin yashi ke ganin karantawa kawai; fayil ɗin nema ba zai iya da'awar shi ba. Sake kunna amsa yana gaya wa samfurin da aka ci gaba don tattara shi da `deepsand_check_request`; ba ta ba da kome da kanta. Ana ƙaddamar da sake kunnawa da zarar CLI ba shi da aiki, kuma shigar da aka buga yana jira har sai ya ƙare.

## Jakunkuna da kuka haɗa

Zubar da babban fayil ƙudirin mai aiki ne bayyananne, ba wani abu da samfurin zai iya jawowa da kansa ba. Maganganun suna ba da tallafin karatu, kyautar karantawa/rubutu, kwafi cikin babban fayil mai shigowa na wucin gadi, ko soke.

Tallafin yana tafiya ta hanyar canonicalization iri ɗaya, bincikar toshe-hannu da ɗaga manufofin kamar kowane kundin adireshi da aka raba, kuma yana iya sake kunna akwatin yashi domin a iya ƙara sabon dutsen. Kwafi yana zuwa `/tmp/deepsand-incoming`, wanda ke wajen kowane dutsen kuma yana ɓacewa lokacin da aka sake ƙirƙirar akwati. Alamun alamomi da fayiloli na musamman an tsallake su, kwafin yana da iyaka, kuma samfurin yana karɓar hanyoyin sandbox maimakon hanyoyin masauki. Sokewa bai haɗa komai ba kuma ya bar faɗakarwa ko bugu kamar yadda yake.

Fayil da aka sauke guda ɗaya sama da 64 MiB ana kwafin zuwa `/home/deepcode/.deepcode/attachments` a cikin ƙarar jihar mai goyon bayan faifai a cikin akwatin yashi maimakon RAM mai goyan baya `/tmp`, don haka babban kaya ba zai iya ƙyale ƙwaƙwalwar ajiyar kwandon ba. Fayiloli a sama ko sama da 128 MiB kuma suna buƙatar tabbatar da girman girma kafin a kwafi kowane bytes, kuma fayil ɗin da yake babba kuma daga wajen aikin an tabbatar da shi sau ɗaya a cikin magana ɗaya. Babu inda aka nufa da ke cikin tsaunin aikin ko tallafi, kuma ba ya fallasa hanyar da za ta iya zuwa ga samfurin.

## Gyaran sirri

Kafin neman samfurin ya bar akwatin yashi, Deepsand ya maye gurbin sanannun ƙimar sirrin aikin da ƙirar API maɓalli a jikin buƙatun tare da `[SECRET REDACTED]`. Hakanan yana sake canza waɗannan dabi'u daga fayilolin rubutu da mai watsa shiri ya kwafi cikin akwatin yashi, don haka an sauke `.env`, JSON ko log baya ɗauke da takaddun shaida a cikin tattaunawar ta bazata. Fayilolin da ke cikin aikin ba su taɓa sake rubutawa ba.

Wannan rage haɗari ne, ba iyaka na sirri ba. Ya yi daidai da madaidaitan dabi'u da na gama-gari JSON ko adireshin URL; yana iya rasa ƙimar da aka raba, canza ko canza su ta wata hanya, darajar da ta gaza haruffa takwas, binary ko matsa fayiloli, da zirga-zirgar da wakili ya aika ta wani abokin ciniki na daban. Ba ya canza taken izini wanda ke tabbatar da kiran ƙirar.

## Abin da kuka yanke shawara

Deepsand baya bada damar shiga ta atomatik. Buƙatar ta isa gare ku da hanya, mai masaukin baki, kayan aiki ko albarkatun da ake nema, kuma akwatin yashi yana tsayawa har sai kun yanke shawara.

An ƙi buƙatar wani abu da akwatin yashi ya rigaya ya samu tare da bayani, saboda izini ta atomatik zai zama izinin da ba ku taɓa bayarwa ba. Duk wani abu mai ban sha'awa ya isa gare ku.

## Abin da ba ya karewa

- Mai bada samfurin zai iya ganin abun ciki da ka aika masa.
- Fayilolin da kuka sanya a cikin filin aiki suna bayyane ga akwatin yashi kuma ana iya canza su ko share su.
- Kayan aiki mara kyau ko koyarwar ƙira na iya neman shiga. Hukuncin ya kasance naku.
- Docker ita kanta tana wajen iyaka. A kiyaye Docker Desktop da sabunta tsarin aikin mai watsa shiri.

## Kara karantawa

Cikakken samfurin tsaro, gami da gwaje-gwajen da ke tabbatar da kowace kadara, tana cikin [docs/TSARO.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

An kwatanta gine-ginen a [docs/ARCHITECTURE.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
