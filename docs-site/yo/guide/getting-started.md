---
title: Bibẹrẹ
description: Fi sori ẹrọ Deepsand, ṣẹda iṣẹ akanṣe akọkọ rẹ, ki o si ṣiṣẹ apoti iyanrin rẹ.
---

# Bibẹrẹ

Deepsand ṣe iranlọwọ fun ọ lati ṣiṣẹ pẹlu oluranlọwọ ifaminsi AI lori iṣẹ akanṣe gidi kan laisi fifun oluranlọwọ yẹn iwọle si iyoku kọnputa rẹ. O ko nilo lati ni oye Docker tabi laini aṣẹ lati lo sisan ipilẹ.

Ti o ba fẹ aworan nla ni akọkọ, ka [Kini Deepsand?](./what-is-deepsand).

## Awọn ibeere

- Docker Desktop lori Windows tabi macOS, tabi Docker Engine lori Linux.
- A Windows, macOS tabi Linux kọmputa. [awọn gbigba lati ayelujara iwe](../download) naa ṣe awari eto ati ṣe atokọ awọn fifi sori ẹrọ ti o baamu.
- Ko si Node.js tabi Rust fifi sori jẹ nilo ayafi ti o ba n kọ Deepsand lati orisun.

Docker Desktop gbọdọ fi sori ẹrọ. Ti o ba duro, titẹ **Ṣiṣe** bẹrẹ rẹ ati duro de ẹrọ naa; rinhoho ipo sọ pe o bẹrẹ dipo ki o beere lọwọ rẹ lati bẹrẹ daemon funrararẹ. Ti daemon ba tun bẹrẹ, ila ipo naa sọ bẹ ati pe o funni lati ṣayẹwo lẹẹkansi. Docker Desktop tun le ṣiṣẹ ṣugbọn ko dahun; ti Deepsand ba sọ pe daemon ko dahun, tun bẹrẹ Docker Desktop. Nigbati Deepsand ṣe iwari Docker Desktop o fihan iṣakoso **Tun bẹrẹ Docker Desktop…** kan. Wo [Kini lati ṣe ti Docker Desktop ko ba ṣiṣẹ tabi ti dẹkun idahun](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).

## Fi sori ẹrọ

Ṣii [Deepsand awọn gbigba lati ayelujara iwe](../download). O ṣe awari ẹrọ ṣiṣe rẹ ati ṣe atokọ tuntun Windows, macOS ati Linux insitola lati GitHub itusilẹ lọwọlọwọ. Yan package fun kọnputa rẹ, fi sii, lẹhinna bẹrẹ Deepsand.

Ti o ba n ṣe idagbasoke Deepsand funrararẹ, ibi ipamọ README ni orisun-itumọ ati awọn aṣẹ atungbejade gbona.

## Ṣiṣe akọkọ

O ko nilo DeepCode fi sori ẹrọ tabi tunto ṣaaju lilo Deepsand. Deepsand nṣiṣẹ DeepCode inu apoti iyanrin ati pe o wa pẹlu awọn aṣiṣe oye fun awoṣe ati aaye ipari.

Ohun kan ti o nilo ni awoṣe API bọtini. Abala ti o tẹle n ṣalaye bi o ṣe le gba bọtini DeepSeek, tabi o le lo bọtini kan lati ọdọ olupese miiran. Fipamọ sinu **Eto → Awọn iwe-ẹri → API bọtini**.

Ti o ba ti lo DeepCode CLI lori kọnputa yii, Deepsand le dipo jogun awoṣe, ipilẹ URL ati bọtini lati rẹ tẹlẹ DeepCode iṣeto ni. Ise agbese kan tun le yi awọn iwe-ẹri wọnyẹn pada ni awọn eto tirẹ.

## Gba bọtini API kan

Deepsand nilo bọtini API lati ọdọ olupese awoṣe ṣaaju ki oluranlọwọ le ṣiṣẹ.

- **Ti o ko ba ni ọkan:** tẹle [Gba DeepSeek API bọtini](./deepseek-api). O rin nipasẹ ṣiṣẹda akọọlẹ kan, fifi kirẹditi kun, ṣiṣe bọtini kan ati pada si Deepsand.
- **Ti o ba ti ni ọkan tẹlẹ:** ṣii **Eto → Awọn iwe-ẹri**, lẹẹmọ rẹ sinu aaye **API bọtini** ko si yan **Fi bọtini pamọ**.
- **Ti o ba fẹ bọtini iṣẹ akanṣe kan:** ṣii awọn eto iṣẹ akanṣe naa ki o tẹ sii nibẹ dipo.

Bọtini jakejado app naa wa ni ipamọ bọtini ẹrọ ẹrọ rẹ, kii ṣe si faili ipinlẹ Deepsand. Ferese nikan fihan awọn ohun kikọ mẹrin ti o kẹhin lẹhin fifipamọ.

## Ṣẹda ise agbese

1. Yan **New ise agbese** ninu ẹgbe ẹgbẹ.
2. Fun ise agbese orukọ kan.
3. Yan itọsọna iṣẹ.
4. Ṣẹda ise agbese.

Itọsọna iṣẹ naa di `/workspace` inu apoti iyanrin. Deepsand kọ awọn ipa-ọna gẹgẹbi gbongbo eto faili, ilana ile rẹ, awọn ile itaja ijẹrisi ati ilana ilana data tirẹ.

## Yan awoṣe kan

Lo **filasi awoṣe** fun awọn iṣẹ ṣiṣe pupọ julọ. Deepsand aiyipada si `deepseek-v4-flash`, eyiti o jẹ yiyan ti o din owo fun ifaminsi lojoojumọ, awọn alaye ati awọn atunṣe. Yipada si `deepseek-v4-pro` nikan nigbati filaṣi ba n tiraka pẹlu iṣẹ-ṣiṣe kan; awoṣe pro jẹ diẹ sii lati ṣiṣẹ.

O le yi awoṣe pada ni **Eto**, lati akọle ise agbese, tabi pẹlu `/model` ni DeepCode ebute.

## Yan ipele ironu

Awọn ero esun ni tókàn si awọn awoṣe selector ni ise agbese akọsori. O ṣakoso iye ero ti awoṣe ṣe ṣaaju idahun.

- **Paa:** ko si ero. Yara ju, ṣugbọn o kere julọ ṣọra.
- **Yara:** ironu diẹ, fun awọn atunṣe to ni pato daradara.
- **Iwontunwonsi:** ironu dede ati iduro aarin. Eyi jẹ aifọwọyi ti oye fun iṣẹ gidi.
- **Jin:** o pọju ero. O lọra ati gbowolori julọ.
- **Aiyipada:** da duro si agbalejo `settings.json`; ti ko ba sọ nkankan, DeepCode ṣubu pada si Iwontunws.funfun.

Jeki esun lori **Iwontunwonsi** fun awọn iṣẹ ṣiṣe pupọ julọ. O funni ni awọn abajade to dara laisi isanwo fun ero ti o lọra, gbowolori julọ lori gbogbo ibeere. Lo **Jin** nikan fun awọn iṣoro ti o nira nitootọ, ati **Paa** tabi **Iyara** fun kekere, awọn atunṣe asọtẹlẹ.

## Ṣiṣe ise agbese kan

1. Yan ise agbese na.
2. Tẹ **Ṣiṣe**.
3. Ti aworan naa ba sonu, Deepsand ni o kọkọ kọkọ ṣe afihan iṣelọpọ iṣẹ ni taabu Iṣẹ-ṣiṣe.
4. Awọn DeepCode CLI bẹrẹ inu awọn eiyan ati ki o han ni ebute.

Idekun apoti iyanrin pari opin eiyan naa. Bibẹrẹ lẹẹkansi tun bẹrẹ igba DeepCode ti tẹlẹ nigbati ọkan wa. **Eto → Gbogbogbo → Ihuwasi → Bẹrẹ awọn iṣẹ akanṣe lori ifilọlẹ** (pa nipasẹ aiyipada) le bẹrẹ awọn iṣẹ akanṣe ti o nṣiṣẹ nigbati Deepsand ni pipade, nigba ti **Tẹsiwaju laifọwọyi ni ibẹrẹ** (lori aiyipada) firanṣẹ `/continue` nigbati ibaraẹnisọrọ ti o tun pada ni iṣẹ ti ko pari. Iṣẹ-ṣiṣe ti o pari ko tẹsiwaju; iṣẹ akanṣe kọọkan le fopin si eto idojukọ-tẹsiwaju agbaye ni **Awọn igbanilaaye → Lori ifilọlẹ**.

## Lilo ebute DeepCode

Awọn **Ebute** taabu ni ifiwe DeepCode CLI igba. Tẹ ibeere kan tẹ **Wọle**, tabi lo pipaṣẹ slash lati ṣakoso igba naa. `/new` bẹrẹ ibaraẹnisọrọ tuntun, `/resume` tẹsiwaju ni iṣaaju, `/model` yipada awoṣe, ati `/` ṣi akojọ aṣayan aṣẹ. Yipada **Aṣoju / ikarahun** loke ebute naa le ṣii deede `bash` ninu apoti iyanrin kanna laisi idilọwọ aṣoju naa.

`Shift+Enter` tabi `Ctrl+J` ṣe afikun isinmi laini kan. `Ctrl+C` daakọ yiyan, nigba ti `Ctrl+T` da idaduro ṣiṣiṣẹ. Tẹ `Ctrl+F` lati wa ebute naa, `Ctrl+Delete` tabi `Ctrl+Backspace` lati pa ọrọ kan rẹ, ati `Up`/`Down` lati ṣawari itan-akọọlẹ laisi sisọnu iwe kikọ ti a ko firanṣẹ. Fa awọn faili tabi awọn folda sori ebute tabi lẹẹmọ sikirinifoto kan ati Deepsand fi ọna apoti iyanrin si ọ; folda ti o lọ silẹ le jẹ fifun tabi daakọ ni dipo, ati awọn faili nla beere ṣaaju didakọ.

Ka [Lilo ebute DeepCode](./deepcode-terminal) fun awọn aṣẹ akọkọ, awọn ọna abuja keyboard ati awọn igbesẹ imularada.

Taabu **Awọn iṣẹ-ṣiṣe** n jẹ ki o ṣiṣẹ isinyi fun aṣoju, so awọn faili tabi awọn folda somọ ki o yan firanṣẹ aifọwọyi. Nigbati aworan ba pari iṣẹ kan, Deepsand le ṣe afihan iṣakoso-ogun **Samisi pe iṣẹ-ṣiṣe ti pari** ati awọn bọtini **Samisi iṣẹ ko pari**; Oluranlọwọ ko le yi awọn aami tabi awọn awọ wọn pada. Iṣẹ-ṣiṣe le nilo ifọwọsi aworan fun iṣẹ-ṣiṣe tabi nipasẹ **Eto → Aṣoju → Ipari iṣẹ-ṣiṣe**. Awọn taabu **Awọn aṣoju** ṣe afihan aṣoju akọkọ ati eyikeyi awọn alabẹwẹ ti o nṣiṣẹ, eyiti o pin apoti iyanrin kanna. Wo [Awọn ẹya ara ẹrọ tabili](./desktop#tasks-and-completion-approval) fun isinyi iṣẹ-ṣiṣe ati sisan atunyẹwo.

## Ndahun awọn ibeere igbanilaaye

Nigbati DeepCode nilo itọsọna kan, ibi nẹtiwọki, ohun elo tabi ohun elo miiran, Deepsand danuduro apoti iyanrin ati ṣafihan ibeere naa.

- **Ifunni wiwọle** gba ibeere naa laaye ati tun bẹrẹ igba naa.
- **Ko bayi** kọ ni akoko yii; awoṣe le beere lẹẹkansi nigbamii.
- **Maṣe beere lẹẹkansi** kọ, ati Deepsand lẹhinna kọ ipa-ọna yẹn (ati ohun gbogbo labẹ rẹ) tabi agbalejo naa (ati awọn subdomains rẹ) funrararẹ, kii ṣe ninu awọn ọrọ nikan. Gbogbo bulọọki wa ni atokọ ni Awọn igbanilaaye, nibi ti o ti le gbe soke lẹẹkansi.
- Ẹbun liana tun ṣe eiyan pẹlu oke tuntun ti a so.

Awọn awotẹlẹ oluranlọwọ lo ero kanna: wọn jẹ awọn ibeere fun ọ, kii ṣe awọn ifunni igbanilaaye, ati pe apoti iyanrin duro ni idaduro lakoko ọkan ṣi silẹ. Lẹhin iṣẹju marun idakẹjẹ akojọ akanṣe fihan **laišišẹ**; titẹ ni ebute tun bẹrẹ rẹ. Lẹhin ọgbọn iṣẹju idakẹjẹ pẹlu gbogbo apoti iyanrin laišišẹ, Docker Desktop le fihan **Docker sun oorun**; Ṣiṣe tabi **Bẹrẹ Docker Desktop** ji.

Ti ibeere ti ko dahun tabi awotẹlẹ ba wa ni sisi nigbati igba ba duro tabi app naa tilekun, Deepsand mu pada lori Ṣiṣe atẹle ati ifunni idahun rẹ pada sinu ibaraẹnisọrọ ti o tun bẹrẹ. Idahun ti o wa ni ila ni a fi silẹ ni kete ti CLI ko ṣiṣẹ, ati pe titẹ sii duro ni akoko kan titi yoo fi pari.

Ka [Bawo ni apoti iyanrin ṣe n ṣiṣẹ](./security) ṣaaju ki o to fun ni iraye si itọsọna ti o ni awọn faili ifarabalẹ ninu.

## Ṣe tirẹ

Ṣii **Eto** lati ṣatunṣe app laisi iyipada ohun ti apoti iyanrin le de:

- **Akori** yan ọkan ninu awọn akori meje - Midnight (aiyipada), Suwiti Dusk, Ojumomo, Frutiger Aero, Iwọoorun Ember, T-Rex Runner tabi Vaporwave Iwọoorun - ati iṣakoso iyara ere idaraya ati išipopada akori-kọọkan.
- **Awọn ipa didun ohun** wa ni pipa nipasẹ aiyipada. Tan-an lati yan awọn ohun iṣẹlẹ ati iwọn didun, gbejade ohun aṣa, ki o si fi opin si awọn ohun si nigbati o ko ba wa ni keyboard, nigbati window ko ba ni idojukọ, tabi mejeeji.
- **Aṣoju → Ipari iṣẹ-ṣiṣe** ṣeto boya awọn iṣẹ-ṣiṣe le pari ni ipalọlọ tabi nilo ifọwọsi aworan nipasẹ aiyipada; Iṣẹ-ṣiṣe kọọkan le bori rẹ ni taabu Awọn iṣẹ-ṣiṣe.

## Nibo ni lati wa nkan

| Agbegbe | Ohun ti o fihan |
| --- | --- |
| Ebute | Akoko ifiwe DeepCode inu apoti iyanrin. |
| Awọn aṣoju | Igi aṣoju ati awọn iwe afọwọkọ kika-nikan fun aṣoju akọkọ ati awọn abẹrẹ rẹ; fojusi ebute pín. |
| Awọn iṣẹ-ṣiṣe | Ti isinyi iṣẹ-ṣiṣe ti iṣẹ akanṣe, awọn asomọ, awọn imọran atẹle ati ifọwọsi ipari. |
| Awọn igbanilaaye | Awọn ilana ti o pin, atokọ iyọọda nẹtiwọki ati itọpa iṣayẹwo. |
| Awọn irinṣẹ | Awọn irinṣẹ ti a yan sinu aworan iṣẹ akanṣe, Awọn agbara akojọpọ, Awọn ede, Awọn alakoso Package, Awọn ohun elo, Imọ-ẹrọ Yiyipada. Ohun elo kọọkan le jẹ **Aiyipada**, **Ti ṣiṣẹ** tabi **Alaabo**; **Aiyipada** tẹle awọn aseku agbaye aṣa rẹ ati lẹhinna Deepsand's aifọwọyi app. Awọn irinṣẹ katalogi wa ni pipa nipasẹ aiyipada, ifihan aworan wa ni titan, ati iyipada ọpa kan tun ṣe aworan naa. |
| Asiri | Awọn iye ti paroko ti abẹrẹ bi awọn oniyipada ayika ni ibẹrẹ. |
| aṣayan iṣẹ-ṣiṣe | Awọn ariyanjiyan `docker run` gangan, akọọlẹ kikọ ati idinamọ awọn igbiyanju egress. |

## Next awọn igbesẹ

- [Bawo ni apoti iyanrin ṣe n ṣiṣẹ](./security)
- [Awọn ibeere ti a beere nigbagbogbo](./faq)
