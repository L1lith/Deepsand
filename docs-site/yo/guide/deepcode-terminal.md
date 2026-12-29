---
title: Lilo ebute DeepCode
description: Bii o ṣe le lo DeepCode CLI inu Deepsand, awọn pipaṣẹ idinku akọkọ rẹ ati awọn ọna abuja keyboard.
---

# Lilo ebute DeepCode

Deepsand nṣiṣẹ [DeepCode CLI](https://github.com/lessweb/deepcode-cli) inu apoti iyanrin. Taabu **Ebute** jẹ akoko ifiwe DeepCode: tẹ ibeere ni ede deede, tabi lo ọkan ninu awọn pipaṣẹ slash DeepCode lati ṣakoso igba naa.

O ko fi sori ẹrọ DeepCode lori ẹrọ ti ara rẹ. Deepsand bẹrẹ CLI ninu apoti ise agbese, nibiti o ti le rii `/workspace` ati awọn ilana ti o ti pin.

Kọ ẹkọ diẹ sii lori [DeepCode oju-iwe ile ise agbese](https://deepcode.vegamo.cn/) tabi ni [DeepCode ibi ipamọ](https://github.com/lessweb/deepcode-cli).

## Bẹrẹ igba kan

1. Yan ise agbese kan ninu awọn legbe.
2. Tẹ **Ṣiṣe**.
3. Duro fun apoti iyanrin lati bẹrẹ. Ti aworan ba sonu, Deepsand ni o kọkọ kọkọ ṣe afihan iṣelọpọ kikọ ni **Iṣẹ-ṣiṣe**.
4. ebute DeepCode yoo han nigbati CLI ba ti ṣetan.

Idekun apoti iyanrin pari opin eiyan naa. Bibẹrẹ iṣẹ akanṣe lẹẹkansi tun bẹrẹ ibaraẹnisọrọ DeepCode iṣaaju nigbati ọkan wa.

## Aṣoju ati awọn ipo Shell

Ibugbe naa ni awọn ipo meji, ti a yan loke ebute naa:

- **Aṣoju** ni DeepCode igba ti a sapejuwe lori iwe yi.
- **Ikarahun** ṣii `bash -l` bi olumulo sandbox inu apo eiyan ti nṣiṣẹ kanna. O rii `/workspace` ati awọn ifunni iṣẹ akanṣe, ati pe o wulo fun ṣiṣayẹwo awọn faili tabi ṣiṣiṣẹ aṣẹ lai beere awoṣe naa.

Yipada laarin awọn ipo fi ilana aṣoju silẹ ati ibaraẹnisọrọ nikan. Deepsand tun ṣe atunṣe ebute naa lori iyipada dipo ki o lọ kuro ni pane ti o ṣofo. Ipo **Ikarahun** tun n ṣiṣẹ ninu gbongbo kika-nikan ti apoti iyanrin ati aala igbanilaaye; ko le fi awọn idii sori ẹrọ tabi de ohunkohun ti eiyan ko ni tẹlẹ.

## Awọn iṣẹ-ṣiṣe ati awọn aṣoju

Taabu **Awọn iṣẹ-ṣiṣe** jẹ isinyi iṣẹ fun aṣoju. O le kọ iṣẹ kan, so awọn faili tabi awọn folda, yan **Firanṣẹ laifọwọyi**, ati ṣeto iṣẹ-ṣiṣe kan **Ipari** ofin. Aṣoju naa ka isinyi kanna nipasẹ awọn irinṣẹ iṣẹ-ṣiṣe rẹ, le beere awọn iṣẹ-ṣiṣe, beere awọn ibeere lori wọn (iṣẹ naa ti duro bi **Nduro fun idahun** ki oluranlowo le tẹsiwaju ni ibomiiran), ati pe o le daba awọn iṣẹ ṣiṣe atẹle ni kaadi ti kii ṣe idinamọ. Ofin ipari iṣẹ-ṣiṣe le gba ipari ipalọlọ tabi nilo ifọwọsi aworan; aiyipada agbaye wa ni **Eto → Aṣoju → Ipari iṣẹ-ṣiṣe**. Wo [Awọn iṣẹ-ṣiṣe ati ifọwọsi ipari](./desktop#tasks-and-completion-approval) fun sisan ni kikun.

DeepCode le asoju ominira iṣẹ to subagents inu awọn kanna CLI ilana. Taabu **Awọn aṣoju** n ṣe afihan igi aṣoju ati awọn iwe afọwọkọ ka-nikan fun awọn alabẹwẹ yẹn, ati pe o jẹ ki o ṣii iwe afọwọkọ kan tabi dojukọ ebute pinpin lori aṣoju kan. Ibusọ yẹn jẹ igba kanna bi **Ebute** taabu, kii ṣe aṣoju keji. Awọn olubẹwẹ pin apoti iyanrin ati awọn igbanilaaye iṣẹ akanṣe, nitorinaa wọn ko le wọle si aṣoju obi ko ni.

## Beere DeepCode lati ṣe nkan kan

Tẹ ibeere deede ki o tẹ **Wọle**. Fun apere:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode le ka ati ṣatunkọ awọn faili ni aaye iṣẹ, ṣiṣe awọn aṣẹ, ati lo awọn irinṣẹ ti a yan fun iṣẹ akanṣe naa. O duro ni iṣakoso: nigbati o nilo nkan ni ita aaye iṣẹ, Deepsand da duro apoti iyanrin o beere lọwọ rẹ ni akọkọ.

## Awọn pipaṣẹ idinku akọkọ

Awọn pipaṣẹ Slash bẹrẹ pẹlu `/`. Titẹ `/` funrararẹ ṣi akojọ aṣayan aṣẹ.

| Òfin | Ohun ti o ṣe |
| --- | --- |
| `/new` | Bẹrẹ ibaraẹnisọrọ alabapade |
| `/resume` | Yan ibaraẹnisọrọ iṣaaju lati tẹsiwaju |
| `/fork` | Orita awọn ti isiyi ibaraẹnisọrọ |
| `/continue` | Tẹsiwaju ibaraẹnisọrọ ti nṣiṣe lọwọ, tabi mu ọkan lati bẹrẹ |
| `/model` | Yipada awoṣe, ipo ero ati igbiyanju ero |
| `/raw` | Yi ipo ifihan pada: Deede, Lite tabi Aise yi lọ |
| `/init` | Ṣẹda faili `AGENTS.md` pẹlu awọn ilana iṣẹ akanṣe |
| `/skills` | Ṣe atokọ awọn ọgbọn ti o wa si DeepCode |
| `/mcp` | Ṣe afihan MCP ipo olupin ati awọn irinṣẹ to wa |
| `/undo` | Mu koodu pada, ibaraẹnisọrọ tabi awọn mejeeji si aaye iṣaaju |
| `/exit` | Jade DeepCode |

Iṣẹ akanṣe le ti ni `AGENTS.md`; ṣayẹwo ṣaaju lilo `/init` ki o maṣe rọpo awọn ilana ti o wa tẹlẹ.

## Awọn ọna abuja keyboard

| Bọtini | Igbese |
| --- | --- |
| `Enter` | Firanṣẹ kiakia |
| `Shift+Enter` | Fi titun ila dipo ti a fi |
| `Ctrl+J` | Fi titun laini |
| `Ctrl+C` tabi `Ctrl+Shift+C` | Daakọ aṣayan ebute |
| `Ctrl+T` | Idilọwọ titan awoṣe nṣiṣẹ tabi ilana |
| `Esc` | Idilọwọ awọn ti isiyi awoṣe Tan |
| `Ctrl+F` | Ṣii tabi pa ebute wiwa bar |
| `Ctrl+Delete` | Pa ọrọ rẹ lẹhin kọsọ |
| `Ctrl+Backspace` | Pa ọrọ rẹ ṣaaju ki o to kọsọ |
| `Ctrl+V`, `Ctrl+Shift+V` tabi `Shift+Insert` | Lẹẹmọ ọrọ, aworan tabi awọn faili |
| `Up` / `Down` | Ṣawakiri itan kiakia laisi sisọnu iwe kikọ ti a ko firanṣẹ |
| `Ctrl+D` lemeji | Jade DeepCode |

`Enter` rán. `Shift+Enter` ati `Ctrl+J` fi isinmi laini sii, ati ki o lẹẹ olona-ila ọrọ ti wa ni deede to awọn kikọ sii laini ki o pa awọn oniwe-ila dipo ti a silẹ ni kete ti fun ila. Eleyi ọrọ nitori a ebute ko le fi Shift sinu baiti Tẹ fi; Deepsand tumọ ọna abuja si ọna laini tuntun kan naa CLI ti loye tẹlẹ.

`Ctrl+C` daakọ yiyan, ati pẹlu ko si yiyan o ṣe ohunkohun: ko si ohun to idalọwọduro. Lo `Ctrl+T` lati da ipa-iṣiṣẹ tabi pipaṣẹ duro; `Esc` tun da gbigbi titan awoṣe lọwọlọwọ bi daradara. Lẹhin idilọwọ, o le tẹ ibeere miiran; apoti iyanrin ko tun bẹrẹ.

`Ctrl+Delete` ati `Ctrl+Backspace` pa gbogbo awọn ọrọ rẹ kuro ni kiakia ati ni awọn idahun ibeere ọrọ-ọfẹ. Ti o ba bẹrẹ titẹ iwe kikọ kan, tẹ `Up` lati wo itan-akọọlẹ, ati lẹhinna tẹ `Down` pada kọja titẹsi tuntun, Akọsilẹ rẹ ti a ko firanṣẹ yoo pada ni deede bi o ti tẹ.

## Wiwa ebute naa

Tẹ `Ctrl+F` lati ṣii ọpa wiwa lori igun apa ọtun oke ti ebute naa. O dojukọ aaye wiwa lẹsẹkẹsẹ ati ṣe afihan gbogbo ere-kere ninu ifipamọ ebute lakoko ti o tẹ, pẹlu counter kan ti n ṣafihan ibaamu ti nṣiṣe lọwọ ati lapapọ.

- `Enter` gbe lọ si baramu atẹle ati `Shift+Enter` si iṣaaju.
- Awọn bọtini itọka ṣe kanna nigbati aaye ko ni idojukọ.
- `Esc` tabi bọtini **×** tilekun igi wiwa ati ki o ko awọn ifojusi.

Šiši igi wiwa ranti ohun ti o ni idojukọ ati awọn ipadabọ ipadabọ idojukọ nibẹ; ti nkan yẹn ba lọ, idojukọ yoo pada si ebute naa. Pẹpẹ naa leefofo lori ebute naa, nitorinaa ṣiṣi tabi pipade ko ṣe iwọn pane tabi fi ami ifihan iwọn ranṣẹ si ilana ṣiṣe. Wiwa ni wiwa ifipamọ yiyipo ebute, kii ṣe ohun ti o wa loju iboju nikan.

## Lilọ awọn faili ati awọn sikirinisoti

`Ctrl+V` (tabi `Ctrl+Shift+V`, `Shift+Insert`, tabi akojọ aṣayan ọrọ **Lẹẹmọ**) mu ọrọ mu, aworan ati awọn faili:

- Ti fi ọrọ sii sinu itọka, lai fi silẹ. Ọrọ ila-pupọ ntọju awọn fifọ laini rẹ.
- Aworan tabi faili lati agekuru agekuru naa jẹ daakọ sinu apoti iyanrin ati fi ọna rẹ sii sinu itọsi naa.
- Ṣe ayẹwo ọrọ ti a fi sii tabi ọna ki o tẹ `Enter` nigbati o ba ṣetan lati firanṣẹ.

## Gbigbe awọn faili ati awọn folda sinu ebute naa

Fa ọkan tabi diẹ sii awọn faili sori ebute naa ati awọn ọna wọn ti fi sii sinu itọsi bi ọrọ; ko si ohun ti a firanṣẹ titi ti o ba tẹ `Enter`.

- Faili kan ninu folda ise agbese, tabi inu itọsọna ti o ti pin pẹlu iṣẹ akanṣe naa, tọka si ibiti apoti iyanrin ti rii tẹlẹ (`/workspace/...` tabi `/grants/...`). Ko si ohun ti a daakọ.
- Faili kekere kan lati ibikibi miiran ni a daakọ sinu `/tmp/deepsand-incoming` inu apoti iyanrin, ati Deepsand beere akọkọ. folda yẹn kii ṣe apakan ti ibi ipamọ eyikeyi, nitorinaa faili ti o lọ silẹ ko le pari ni adehun, ati pe o padanu nigbati apoti iyanrin ba tun ṣe. Ifọrọwerọ naa ni iyipada **Maṣe kilo fun mi lẹẹkansi**, eyiti o jẹ eto kanna bi **Eto → Gbogbogbo → Ihuwasi → Kilọ ṣaaju sisọ awọn faili silẹ lati ita iṣẹ naa**.
- Faili ti o tobi ju 64 MiB ko lọ sinu Ramu-ti o ṣe afẹyinti `/tmp` faili faili igba diẹ, nibiti ikojọpọ ti o tobi pupọ le mu iranti eiyan kuro. O lọ si folda awọn asomọ ti disiki ti apoti iyanrin ni iwọn didun ipo itẹramọṣẹ dipo. Awọn faili ti 128 MiB tabi tobi tun beere fun ìmúdájú ati fi iwọn wọn han ṣaaju ki o to daakọ ohunkohun; ti faili kan ba tobi ati lati ita iṣẹ naa, ibaraẹnisọrọ kan beere awọn ibeere mejeeji. Awọn faili nla ko ni gbe sinu folda iṣẹ akanṣe rẹ rara.
- folda ti o lọ silẹ ṣii ipinnu dipo: **Fun kika wiwọle**, **Fun kika / kọ wiwọle**, **Daakọ rẹ sinu**, tabi **Fagilee**. Ẹbun kan ṣafikun folda si awọn igbanilaaye iṣẹ akanṣe ati pe o le tun apoti iyanrin bẹrẹ ki o le gbe; ẹda kan lọ si `/tmp/deepsand-incoming` lẹsẹkẹsẹ. Awọn aami ati awọn faili pataki ti wa ni fo, ati awọn folda nla ti wa ni didi.
- Lẹẹmọ tabi gbe awọn baiti (aworan agekuru kan tabi faili ti a yan pẹlu oluyan abinibi) ti wa ni capped ni 25 MB; a ti kọ yiyan nla pẹlu ifiranṣẹ ṣaaju ki o to daakọ eyikeyi awọn baiti.
- **Fagilee** pada si ebute kanna tabi agbejade laisi so ohunkohun, o si fi ọrọ eyikeyi ti o ti tẹ tẹlẹ silẹ ni aye.
- Ti faili kan ko ba le somọ, awọn miiran ti wa ni ṣi fi sii ati pe idi naa ni a royin; aburu buburu ko da awon ti o dara sile.
- Nigbati Deepsand daakọ faili ọrọ sinu, o rọpo awọn aṣiri iṣẹ akanṣe ti a mọ ati bọtini awoṣe pẹlu `[SECRET REDACTED]`. Faili ti o wa tẹlẹ ninu iṣẹ naa ko tun kọ; Awọn ibeere awoṣe jẹ atunṣe lọtọ bi ẹhin ẹhin.

## Awọn awotẹlẹ lati ọdọ oluranlọwọ

Ibudo naa kii ṣe aaye nikan DeepCode le ṣe ibaraẹnisọrọ. Ti ipo wiwo-aṣoju ti iṣẹ akanṣe naa ba ṣiṣẹ - ifihan aworan wa ni titan nipasẹ aiyipada, lakoko ti awọn awotẹlẹ HTML ti yọkuro - oluranlọwọ le ṣafihan awotẹlẹ HTML aimi kan, sikirinifoto, tabi carousel ti awọn aworan ni agbekọja lori ebute naa. Fun awotẹlẹ lasan o le ṣafikun awọn bọtini, awọn aaye ọrọ, awọn aaye aworan, awọn aaye faili tabi fọọmu ibeere kukuru ni isalẹ awotẹlẹ, pẹlu awọn oniwe-ara awqn fun awon idari.

Nigbati aworan ba pari iṣẹ ṣiṣe ti nṣiṣe lọwọ, oluranlọwọ le dipo `task_review: { task_id }`. Deepsand lẹhinna ṣafikun awọn bọtini **Samisi pe iṣẹ-ṣiṣe ti pari****Samisi iṣẹ ko pari** ti o wa titi tirẹ pẹlu awọn aami agbegbe ati aṣa alawọ ewe/pupa ti o wa titi. Oluranlọwọ n pese id iṣẹ-ṣiṣe nikan: ko le ṣeto awọn aami, awọn awọ, abajade tabi asia ifọwọsi, ati pe ko le ṣafikun awọn iṣe bọtini lẹgbẹẹ atunyẹwo iṣẹ-ṣiṣe kan. Titẹ rẹ ṣe imudojuiwọn isinyi iṣẹ funrararẹ: pari iṣẹ ṣiṣe, lakoko ti ko pari o jẹ ki o ṣii ati dina fun ohun elo ipari ti arannilọwọ fun iṣẹ yẹn titi iwọ o fi fọwọsi atunyẹwo nigbamii. Iṣẹ-ṣiṣe le nilo ifọwọsi aworan fun iṣẹ-ṣiṣe tabi nipasẹ **Eto → Aṣoju → Ipari iṣẹ-ṣiṣe**. Wo [Ogun-dari-ṣiṣe awotẹlẹ](./desktop#host-controlled-task-review).

Awotẹlẹ kii ṣe ajọṣọrọ igbanilaaye. Ko le ṣiṣe JavaScript, fifuye akoonu latọna jijin, ka awọn faili ogun tabi fifun ni iwọle. Pupa **×** pa a, bọtini igun mẹrin jẹ ki o ni iboju kikun, ati akojọ **…** le fopin si ṣiṣe aṣoju lọwọlọwọ tabi dènà agbara ifihan fun iṣẹ akanṣe naa. **Pari oluranlowo run** pa igarun naa ati firanṣẹ Esc si aṣoju; ise agbese duro nṣiṣẹ. Pipade deede jẹ ki awoṣe tẹsiwaju pẹlu abajade. Iboju ni kikun jẹ iranti lọtọ fun HTML ati awọn aworan.

Ti awotẹlẹ ti ko dahun tabi ibeere igbanilaaye wa ni sisi nigbati igba ba duro, app naa tilekun tabi Docker Desktop sun, Deepsand caches o si tun ṣi i lori Ṣiṣe atẹle. Agbejade naa sọ pe o ti tun pada; didahun o jẹ ifunni ipinnu pada sinu ibaraẹnisọrọ ti o tun pada, ati Deepsand fi idahun ti o ti isinyi silẹ ni kete ti CLI ko ṣiṣẹ. Iṣagbewọle ti tẹ lakoko ifakalẹ nduro titi yoo fi pari. Wo [Awọn ẹya ara ẹrọ tabili](./desktop) fun agbejade-pada-pada ati ihuwasi-akoko laišišẹ.

## Duro titi di oni

Awọn DeepCode CLI ti fi sori ẹrọ inu aworan apoti iyanrin, ati pe apoti iyanrin ko le ṣe imudojuiwọn ararẹ. Deepsand pinni awọn CLI version fun kọọkan Tu ni `runtime/deepcode-version.txt`; awọn igbasilẹ aworan ti o pin ati aami aworan pẹlu atunyẹwo akoko asiko, ki iyipada pin tun awọn CLI Layer lori tókàn Run. Nitorinaa ebute naa ṣii lori ẹya ti idasilẹ ti ni idanwo pẹlu kuku ju atẹle npm lori gbogbo ibere.

## Awọn akoko, awọn awoṣe ati ki o tunṣe

- `/new` bẹrẹ pẹlu ibaraẹnisọrọ mimọ. Awọn faili ise agbese ko ni paarẹ.
- `/resume` ati `/continue` mu ibaraẹnisọrọ iṣaaju pada.
- `/model` ayipada awoṣe, ero mode ati idi akitiyan fun igba. Akọsori akanṣe naa tun ni yiyan awoṣe ati esun ironu; **Iwontunwonsi** jẹ iduro aarin ati eto iṣeduro fun iṣẹ pupọ julọ.
- `/undo` mu pada koodu, ibaraẹnisọrọ tabi awọn mejeeji si ohun sẹyìn ojuami. O jẹ ọna ti o yara julọ lati ṣe afẹyinti kuro ninu iyipada ti o ko fẹ.

Itan ibaraẹnisọrọ n gbe ni iwọn didun ipinlẹ Deepsand iṣẹ akanṣe, kii ṣe si ibi ipamọ rẹ.

## Awọn igbanilaaye ati apoti iyanrin

Ibusọ naa wa ninu apo eiyan, nitorinaa o rii iṣẹ akanṣe ni `/workspace` ati awọn ilana ti o pin ni gbangba, ati pe ko si ohun miiran lori kọnputa rẹ.

Nigbati DeepCode ba beere fun itọsọna miiran, ibi nẹtiwọki, ohun elo tabi ohun elo miiran, Deepsand di apoti iyanrin ati ṣafihan ifọrọwerọ igbanilaaye.

- **Ifunni wiwọle** lo ibeere naa ati tun bẹrẹ igba naa.
- **Ko bayi** kọ ni akoko yii; DeepCode le beere lẹẹkansi nigbamii.
- **Maṣe beere lẹẹkansi** kọ, ati Deepsand lẹhinna kọ ipa-ọna yẹn (ati ohun gbogbo labẹ rẹ) tabi agbalejo naa (ati awọn subdomains rẹ) funrararẹ, kii ṣe ninu awọn ọrọ nikan. Gbogbo bulọọki wa ni atokọ ni Awọn igbanilaaye, nibi ti o ti le gbe soke lẹẹkansi.
- Afọwọsi a liana recreas awọn eiyan pẹlu titun òke.

Ka [Bawo ni apoti iyanrin ṣe n ṣiṣẹ](./security) ṣaaju pinpin ilana ti o ni awọn faili ifarabalẹ ninu.

## Ti ebute ko ba bẹrẹ

- **Aworan naa sonu:** Deepsand kọ o akọkọ. Wo **Iṣẹ-ṣiṣe** fun ilọsiwaju kikọ.
- **Docker Desktop ko nṣiṣẹ tabi ti di:** bẹrẹ rẹ ki o duro fun ẹrọ lati pari ibẹrẹ. Ti Docker Desktop ba nṣiṣẹ ṣugbọn ẹrọ rẹ ko dahun, tun bẹrẹ Docker Desktop. Lo in-app **Tun bẹrẹ Docker Desktop…** Iṣakoso nigbati Deepsand fihan. Bibẹẹkọ, lori Windows ọtun-tẹ awọn Docker whale ni agbegbe iwifunni ati yan **Tun bẹrẹ**; lori macOS lo aami bar akojọ Docker; lori Linux ṣii Docker Desktop's **Laasigbotitusita** akojọ aṣayan. Titun bẹrẹ Docker Desktop pari gbogbo eiyan lori ẹrọ. Wo [awọn Docker FAQ](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **Bọtini API sonu tabi kọ:** ṣii **Eto → Awọn iwe-ẹri** ati fi bọtini to wulo pamọ.
- **DeepCode jade:** tẹ **Ṣiṣe** lẹẹkansi. Apejọ iṣaaju le tun bẹrẹ pẹlu `/resume`.

## Awọn oju-iwe ti o jọmọ

- [Bibẹrẹ](./getting-started)
- [Gba DeepSeek API bọtini](./deepseek-api)
- [Bawo ni apoti iyanrin ṣe n ṣiṣẹ](./security)
- [DeepCode oju-iwe ile ise agbese](https://deepcode.vegamo.cn/)
