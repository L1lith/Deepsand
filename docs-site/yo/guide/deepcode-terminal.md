---
title: Lilo ebute DeepCode
description: Bii o ṣe le lo DeepCode CLI inu Deepsand, awọn pipaṣẹ idinku akọkọ rẹ ati awọn ọna abuja keyboard.
---

# Lilo ebute DeepCode

Deepsand nṣiṣẹ [DeepCode CLI](https://github.com/lessweb/deepcode-cli) inu apoti iyanrin. Taabu **Ebute** jẹ igba DeepCode laaye: tẹ ibeere kan ni ede deede, tabi lo ọkan ninu awọn pipaṣẹ slash DeepCode lati ṣakoso igba naa.

O ko fi DeepCode sori ẹrọ ti ara rẹ. Deepsand bẹrẹ CLI ninu apo eiyan ise agbese, nibiti o ti le rii `/workspace` ati awọn ilana ti o ti pin.

Kọ ẹkọ diẹ sii lori [Oju-iwe ile ise agbese DeepCode](https://deepcode.vegamo.cn/) tabi ni [DeepCode ibi ipamọ](https://github.com/lessweb/deepcode-cli).

## Bẹrẹ igba kan

1. Yan ise agbese kan ninu awọn legbe.
2. Tẹ **Ṣiṣe**.
3. Duro fun apoti iyanrin lati bẹrẹ. Ti aworan naa ba nsọnu, Deepsand kọ ọ ni akọkọ ati ṣafihan iṣelọpọ kikọ ni **Iṣẹ-ṣiṣe**.
4. DeepCode ebute yoo han nigbati CLI ti šetan.

Idekun apoti iyanrin pari opin eiyan naa. Bibẹrẹ iṣẹ akanṣe lẹẹkansi tun bẹrẹ ibaraẹnisọrọ DeepCode ti tẹlẹ nigbati ọkan wa.

## Aṣoju ati awọn ipo Shell

Ibugbe naa ni awọn ipo meji, ti a yan loke ebute naa:

- **Aṣoju** ni igba DeepCode ti a sapejuwe lori oju-iwe yii.
- **Ikarahun** ṣii `bash -l` bi olumulo sandbox inu apo eiyan ti nṣiṣẹ kanna. O rii `/workspace` ati awọn ifunni iṣẹ akanṣe, ati pe o wulo fun ṣayẹwo awọn faili tabi ṣiṣe aṣẹ kan laisi ibeere awoṣe.

Yipada laarin awọn ipo fi ilana aṣoju silẹ ati ibaraẹnisọrọ nikan. Deepsand ṣe atunṣe ebute naa lori iyipada dipo ki o lọ kuro ni pane ti o ṣofo. Ipo **Ikarahun** tun nṣiṣẹ ni inu gbongbo kika-nikan ti apoti iyanrin ati aala igbanilaaye; ko le fi awọn idii sori ẹrọ tabi de ohunkohun ti eiyan ko ni tẹlẹ.

## Beere DeepCode lati ṣe nkan kan

Tẹ ibeere deede ki o tẹ **Wọle**. Fun apere:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode le ka ati ṣatunkọ awọn faili ni aaye iṣẹ, ṣiṣe awọn aṣẹ, ati lo awọn irinṣẹ ti a yan fun iṣẹ akanṣe naa. O duro ni iṣakoso: nigbati o nilo ohunkan ni ita aaye iṣẹ, Deepsand da duro apoti iyanrin ati beere lọwọ rẹ ni akọkọ.

## Awọn pipaṣẹ idinku akọkọ

Awọn pipaṣẹ Slash bẹrẹ pẹlu `/`. Titẹ `/` lori tirẹ ṣii akojọ aṣayan aṣẹ.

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
| `/mcp` | Ṣe afihan ipo olupin MCP ati awọn irinṣẹ to wa |
| `/undo` | Mu koodu pada, ibaraẹnisọrọ tabi awọn mejeeji si aaye iṣaaju |
| `/exit` | Jade DeepCode |

Ise agbese kan le ti ni `AGENTS.md` tẹlẹ; ṣayẹwo ṣaaju lilo `/init` ki o maṣe rọpo awọn ilana ti o wa tẹlẹ.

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

`Enter` rán. `Shift+Enter` ati `Ctrl+J` fi opin si ila kan, ati awọn ọrọ ila-pupọ ti a fiweranṣẹ jẹ deede si awọn kikọ sii laini ki o tọju awọn ila rẹ dipo ki o fi silẹ ni ẹẹkan fun laini. Eleyi ọrọ nitori a ebute ko le fi Shift sinu baiti Tẹ fi; Deepsand tumọ ọna abuja si ọna ila tuntun kanna ti CLI ti loye tẹlẹ.

`Ctrl+C` daakọ yiyan, ati pẹlu ko si yiyan o ṣe ohunkohun: ko si ohun to da gbigbi. Lo `Ctrl+T` lati da idaduro ṣiṣiṣẹ tabi pipaṣẹ; `Esc` tun da gbigbi titan awoṣe lọwọlọwọ bi daradara. Lẹhin idilọwọ, o le tẹ ibeere miiran; apoti iyanrin ko tun bẹrẹ.

`Ctrl+Delete` ati `Ctrl+Backspace` pa gbogbo awọn ọrọ rẹ ni kiakia ati ni awọn idahun ibeere ọrọ-ọfẹ. Ti o ba bẹrẹ titẹ iwe kikọ kan, tẹ `Up` lati wo itan-akọọlẹ, lẹhinna tẹ `Down` sẹhin ti o kọja titẹsi tuntun, iwe afọwọṣe rẹ yoo pada ni deede bi o ti tẹ.

## Wiwa ebute

Tẹ `Ctrl+F` lati ṣii igi wiwa lori igun apa ọtun oke ti ebute naa. O dojukọ aaye wiwa lẹsẹkẹsẹ ati ṣe afihan gbogbo ere-kere ninu ifipamọ ebute lakoko ti o tẹ, pẹlu counter kan ti n ṣafihan ibaamu ti nṣiṣe lọwọ ati lapapọ.

- `Enter` gbe lọ si ere-kere ti o tẹle ati `Shift+Enter` si iṣaaju.
- Awọn bọtini itọka ṣe kanna nigbati aaye naa ko ni idojukọ.
- `Esc` tabi bọtini **×** tilekun igi wiwa ati ki o ṣalaye awọn ifojusi.

Šiši igi wiwa ranti ohun ti o ni idojukọ ati awọn ipadabọ ipadabọ idojukọ nibẹ; ti nkan yẹn ba lọ, idojukọ yoo pada si ebute naa. Pẹpẹ naa leefofo lori ebute naa, nitorinaa ṣiṣi tabi pipade ko ṣe iwọn pane tabi fi ami ifihan iwọn ranṣẹ si ilana ṣiṣe. Wiwa ni wiwa ifipamọ yi lọ ebute, kii ṣe ohun ti o wa loju iboju nikan.

## Lilọ awọn faili ati awọn sikirinisoti

`Ctrl+V` (tabi `Ctrl+Shift+V`, `Shift+Insert`, tabi akojọ aṣayan ọrọ **Lẹẹmọ**) n ṣakoso ọrọ, awọn aworan ati awọn faili:

- Ti fi ọrọ sii sinu itọka, lai fi silẹ. Ọrọ ila-pupọ ntọju awọn fifọ laini rẹ.
- Aworan tabi faili lati agekuru agekuru naa jẹ daakọ sinu apoti iyanrin ati fi ọna rẹ sii sinu itọsi naa.
- Ṣe ayẹwo ọrọ ti a fi sii tabi ọna ati tẹ `Enter` nigbati o ba ṣetan lati firanṣẹ.

## Gbigbe awọn faili ati awọn folda sinu ebute naa

Fa ọkan tabi diẹ sii awọn faili sori ebute naa ati awọn ọna wọn ti fi sii sinu itọsi bi ọrọ; ohunkohun ti wa ni rán titi ti o ba tẹ `Enter`.

- Faili ti o wa ninu folda ise agbese, tabi inu itọsọna ti o ti pin pẹlu iṣẹ akanṣe naa, ni a tọka si ibiti apoti iyanrin ti rii tẹlẹ (`/workspace/...` tabi `/grants/...`). Ko si ohun ti a daakọ.
- Faili kekere kan lati ibikibi miiran ni a daakọ sinu `/tmp/deepsand-incoming` inu apoti iyanrin, ati Deepsand beere lọwọ akọkọ. folda yẹn kii ṣe apakan ti ibi ipamọ eyikeyi, nitorinaa faili ti o lọ silẹ ko le pari ni adehun, ati pe o padanu nigbati apoti iyanrin ba tun ṣe. Ifọrọwerọ naa ni iyipada **Maṣe kilo fun mi lẹẹkansi**, eyiti o jẹ eto kanna bi **Eto → Ihuwasi → Kilọ ṣaaju sisọ awọn faili silẹ lati ita iṣẹ naa**.
- Faili ti o tobi ju 64 MiB ko lọ sinu eto faili igba diẹ ti o ni atilẹyin Ramu `/tmp`, nibiti ikojọpọ nla kan le mu iranti eiyan kuro. O lọ si folda awọn asomọ disiki ti o ṣe afẹyinti apoti iyanrin ni iwọn didun ipo itẹramọṣẹ dipo. Awọn faili ti 128 MiB tabi tobi tun beere fun ìmúdájú ati fi iwọn wọn han ṣaaju ki o to daakọ ohunkohun; ti faili ba tobi ati lati ita iṣẹ akanṣe, ibaraẹnisọrọ kan beere awọn ibeere mejeeji. Awọn faili nla ko ni gbe sinu folda iṣẹ akanṣe rẹ rara.
- Fọọmu ti o lọ silẹ ṣii ipinnu dipo: **Fun kika wiwọle**, **Fun kika / kọ wiwọle**, **Daakọ rẹ sinu**, tabi **Fagilee**. Ẹbun kan ṣafikun folda si awọn igbanilaaye iṣẹ akanṣe ati pe o le tun apoti iyanrin bẹrẹ ki o le gbe; a daakọ lọ si `/tmp/deepsand-incoming` lẹsẹkẹsẹ. Awọn aami ati awọn faili pataki ti wa ni fo, ati awọn folda nla ti wa ni didi.
- Lẹẹmọ tabi gbe awọn baiti (aworan agekuru kan tabi faili ti a yan pẹlu oluyan abinibi) ti wa ni capped ni 25 MB; a ti kọ yiyan nla pẹlu ifiranṣẹ ṣaaju ki o to daakọ eyikeyi awọn baiti.
- **Fagilee** pada si ebute kanna tabi agbejade laisi so ohunkohun, o si fi eyikeyi ọrọ ti o ti tẹ tẹlẹ silẹ ni aye.
- Ti faili kan ko ba le somọ, awọn miiran ti wa ni ṣi fi sii ati pe idi naa ni a royin; aburu buburu ko da awon ti o dara sile.
- Nigbati Deepsand daakọ faili ọrọ sinu, o rọpo awọn aṣiri iṣẹ akanṣe ti a mọ ati bọtini awoṣe pẹlu `[SECRET REDACTED]`. Faili ti o wa tẹlẹ ninu iṣẹ naa ko tun kọ; Awọn ibeere awoṣe jẹ atunṣe lọtọ bi ẹhin ẹhin.

## Awọn awotẹlẹ lati ọdọ oluranlọwọ

Ibudo naa kii ṣe aaye nikan ti DeepCode le ṣe ibaraẹnisọrọ. Ti ipo wiwo oluranlọwọ iṣẹ akanṣe naa ba ṣiṣẹ - ifihan aworan wa ni titan nipasẹ aiyipada, lakoko ti awọn awotẹlẹ HTML ti yọkuro - oluranlọwọ le ṣe afihan awotẹlẹ HTML aimi kan, sikirinifoto, tabi carousel ti awọn aworan ni agbekọja lori ebute naa. O le ṣafikun awọn bọtini, awọn aaye ọrọ, awọn aaye aworan, awọn aaye faili tabi fọọmu ibeere kukuru ni isalẹ awotẹlẹ, ati awọn aami wọn jẹ ọrọ tirẹ.

Awotẹlẹ kii ṣe ajọṣọrọ igbanilaaye. Ko le ṣiṣe JavaScript, fifuye akoonu latọna jijin, ka awọn faili ogun tabi fifun ni iwọle. **×** pupa ti pa a, bọtini igun mẹrin jẹ ki o ni kikun iboju, ati **…** akojọ aṣayan le fopin si ṣiṣe aṣoju lọwọlọwọ tabi dènà agbara ifihan fun iṣẹ naa. **Pari oluranlowo run** tilekun igarun ati firanṣẹ Esc si oluranlowo; ise agbese duro nṣiṣẹ. Pipade deede jẹ ki awoṣe tẹsiwaju pẹlu abajade. Iboju ni kikun jẹ iranti lọtọ fun HTML ati awọn aworan.

Ti awotẹlẹ ti ko dahun tabi ibeere igbanilaaye ba wa ni sisi nigbati igba ba duro, ohun elo naa tilekun tabi Docker Desktop sun, Deepsand ṣaṣe rẹ ki o tun ṣii ni Ṣiṣe atẹle. Agbejade naa sọ pe o ti tun pada; didahun o jẹ ifunni ipinnu pada sinu ibaraẹnisọrọ ti o tun pada, ati Deepsand fi idahun ti o wa ni ila silẹ ni kete ti CLI ko ṣiṣẹ. Iṣagbewọle ti tẹ lakoko ifakalẹ nduro titi yoo fi pari. Wo [Awọn ẹya ara ẹrọ tabili](./desktop) fun agbejade-pada-pada ati ihuwasi-akoko laišišẹ.

## Duro titi di oni

DeepCode CLI ti fi sori ẹrọ inu aworan iyanrin, ati pe apoti iyanrin ko le ṣe imudojuiwọn ararẹ. Deepsand pinni ẹya CLI fun idasilẹ kọọkan ni `runtime/deepcode-version.txt`; awọn igbasilẹ aworan ti o pin ati aami aworan pẹlu atunyẹwo akoko asiko, nitorinaa yiyipada pin tun ṣe Layer CLI lori Ṣiṣe atẹle. Nitorinaa ebute naa ṣii lori ẹya ti idasilẹ ti ni idanwo pẹlu kuku ju atẹle npm ni gbogbo ibẹrẹ.

## Awọn igba, awọn awoṣe ati ki o tunṣe

- `/new` bẹrẹ pẹlu ibaraẹnisọrọ mimọ. Awọn faili ise agbese ko ni paarẹ.
- `/resume` ati `/continue` mu ibaraẹnisọrọ iṣaaju pada.
- `/model` yipada awoṣe, ipo ero ati igbiyanju ero fun igba naa. Akọsori akanṣe naa tun ni yiyan awoṣe ati esun ironu; **Iwontunwonsi** jẹ iduro aarin ati eto iṣeduro fun iṣẹ pupọ julọ.
- `/undo` mu koodu pada, ibaraẹnisọrọ tabi mejeeji si aaye iṣaaju. O jẹ ọna ti o yara julọ lati ṣe afẹyinti kuro ninu iyipada ti o ko fẹ.

Itan ibaraẹnisọrọ n gbe ni iwọn ipo Deepsand ti iṣẹ akanṣe, kii ṣe si ibi ipamọ rẹ.

## Awọn igbanilaaye ati apoti iyanrin

Ibusọ naa wa ninu apo eiyan, nitorinaa o rii iṣẹ akanṣe ni `/workspace` ati awọn ilana ti o pin ni gbangba, ati pe ko si ohun miiran lori kọnputa rẹ.

Nigbati DeepCode ba beere fun itọsọna miiran, opin irin ajo nẹtiwọọki kan, ọpa kan tabi orisun miiran, Deepsand di apoti iyanrin ati ṣafihan ifọrọwerọ igbanilaaye.

- **Ifunni wiwọle** kan ibeere naa ati tun bẹrẹ igba naa.
- **Ko bayi** kọ ni akoko yii; DeepCode le beere lẹẹkansi nigbamii.
- **Maṣe beere lẹẹkansi** kọ ọ, ati Deepsand lẹhinna kọ ọna naa (ati ohun gbogbo labẹ rẹ) tabi ogun naa (ati awọn subdomains) funrararẹ, kii ṣe ni awọn ọrọ nikan. Gbogbo bulọọki wa ni atokọ ni Awọn igbanilaaye, nibi ti o ti le gbe soke lẹẹkansi.
- Ifọwọsi iwe-itọsọna kan tun ṣe eiyan pẹlu oke tuntun.

Ka [Bawo ni apoti iyanrin ṣe n ṣiṣẹ](./security) ṣaaju pinpin ilana ti o ni awọn faili ifarabalẹ ninu.

## Ti ebute ko ba bẹrẹ

- **Aworan naa sonu:** Deepsand kọ o akọkọ. Wo **Iṣẹ-ṣiṣe** fun ilọsiwaju kikọ.
- **Docker Desktop ko nṣiṣẹ tabi ti di:** bẹrẹ rẹ ki o duro fun ẹrọ lati pari ibẹrẹ. Ti Docker Desktop ba nṣiṣẹ ṣugbọn ẹrọ rẹ ko dahun, tun bẹrẹ Docker Desktop. Lo iṣakoso **Tun Docker Desktop bẹrẹ…** in-app nigbati Deepsand fihan. Bibẹẹkọ, lori Windows tẹ-ọtun Docker whale ni agbegbe iwifunni ati yan **Tun bẹrẹ**; lori macOS lo aami igi akojọ aṣayan Docker; lori Linux ṣii akojọ aṣayan **Laasigbotitusita** ti Docker Desktop. Tun bẹrẹ Docker Desktop dopin gbogbo eiyan lori ẹrọ naa. Wo [Docker FAQ](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **Bọtini API sonu tabi kọ:** ṣii **Eto** ati fi bọtini to wulo pamọ.
- **DeepCode jade:** tẹ **Ṣiṣe** lẹẹkansi. Igba iṣaaju le tun bẹrẹ pẹlu `/resume`.

## Awọn oju-iwe ti o jọmọ

- [Bibẹrẹ](./getting-started)
- [Gba DeepSeek API bọtini](./deepseek-api)
- [Bawo ni apoti iyanrin ṣe n ṣiṣẹ](./security)
- [Oju-iwe ile ise agbese DeepCode](https://deepcode.vegamo.cn/)
