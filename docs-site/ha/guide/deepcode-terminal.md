---
title: Amfani da tashar DeepCode
description: >-
  Yadda ake amfani da DeepCode CLI a cikin Deepsand, babban umarnin slash da gajerun hanyoyin
  madannai.
---

# Amfani da tashar DeepCode

Deepsand yana gudanar da [Saukewa: DeepCode CLI](https://github.com/lessweb/deepcode-cli) a cikin akwatin yashi. Shafin **Tasha** shine zaman DeepCode mai rai: rubuta buƙatu a cikin yare na al'ada, ko amfani da ɗayan umarnin slash na DeepCode don sarrafa zaman.

Baka shigar da DeepCode akan injinka ba. Deepsand yana fara CLI a cikin kwandon aikin, inda zai iya ganin `/workspace` da kundin adireshi da kuka raba.

Ƙara koyo akan [DeepCode shafin gida na aikin](https://deepcode.vegamo.cn/) ko a cikin [Bayanan Bayani na DeepCode](https://github.com/lessweb/deepcode-cli).

## Fara zama

1. Zaɓi wani aiki a cikin labarun gefe.
2. Latsa **Gudu**.
3. Jira akwatin yashi ya fara. Idan hoton ya ɓace, Deepsand ya fara gina shi kuma yana nuna aikin ginin a cikin **Ayyuka**.
4. Tashar DeepCode tana bayyana lokacin da aka shirya CLI.

Tsayawa akwatin yashi yana ƙare kwandon. Fara aikin yana sake dawo da zancen DeepCode da ya gabata lokacin da akwai.

## Yanayin Agent da Shell

Tashar yana da hanyoyi guda biyu, waɗanda aka zaɓa sama da tasha:

- **Wakili** shine zaman DeepCode da aka bayyana akan wannan shafin.
- **Shell** yana buɗe `bash -l` azaman mai amfani da akwatin sandbox a cikin akwati guda ɗaya mai gudana. Yana ganin `/workspace` da tallafin aikin, kuma yana da amfani don bincika fayiloli ko gudanar da umarni ba tare da tambayar ƙirar ba.

Canjawa tsakanin hanyoyin yana barin tsarin wakili da tattaunawa kadai. Deepsand yana gyara tashar tashar akan maɓalli maimakon barin komai. Yanayin **Shell** har yanzu yana gudana a cikin tushen kawai karantawa da iyakar izini na akwatin sandbox; ba zai iya shigar da fakiti ko isa ga wani abu da kwandon bai riga ya samu ba.

## Tambayi DeepCode don yin wani abu

Buga buƙatun al'ada kuma latsa **Shiga**. Misali:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode na iya karantawa da shirya fayiloli a cikin wurin aiki, gudanar da umarni, da amfani da kayan aikin da aka zaɓa don aikin. Kuna zama cikin iko: lokacin da yake buƙatar wani abu a wajen wurin aiki, Deepsand yana dakatar da akwatin yashi kuma ya fara tambayar ku.

## Babban umarnin yanke hukunci

Dokokin Slash suna farawa da `/`. Buga `/` da kansa yana buɗe menu na umarni.

| Umurni | Abin da yake yi |
| --- | --- |
| `/new` | Fara sabon tattaunawa |
| `/resume` | Zaɓi tattaunawar da ta gabata don ci gaba |
| `/fork` | cokali mai yatsa hirar yanzu |
| `/continue` | Ci gaba da tattaunawar aiki, ko zaɓi ɗaya don ci gaba |
| `/model` | Canja samfurin, yanayin tunani da ƙoƙarin tunani |
| `/raw` | Juya yanayin nuni: Na al'ada, Lite ko Raw gungurawa |
| `/init` | Ƙirƙiri fayil na `AGENTS.md` tare da umarnin aiki |
| `/skills` | Lissafin basirar da ke samuwa ga DeepCode |
| `/mcp` | Nuna matsayin uwar garken MCP da samuwan kayan aikin |
| `/undo` | Mayar da lambar, tattaunawar ko duka biyu zuwa wani batu na baya |
| `/exit` | Bar DeepCode |

Wataƙila wani aikin yana da `AGENTS.md`; duba kafin amfani da `/init` don kada ku maye gurbin umarnin da ke can.

## Gajerun hanyoyin allo

| Maɓalli | Aiki |
| --- | --- |
| `Enter` | Aika sakon |
| `Shift+Enter` | Saka sabon layi maimakon ƙaddamarwa |
| `Ctrl+J` | Saka sabon layi |
| `Ctrl+C` ko `Ctrl+Shift+C` | Kwafi zaɓin tasha |
| `Ctrl+T` | Katse jujjuyawar ƙira ko tsari |
| `Esc` | Katse jujjuyawar ƙirar yanzu |
| `Ctrl+F` | Buɗe ko rufe tashar nemo mashaya |
| `Ctrl+Delete` | Share kalmar bayan siginan kwamfuta |
| `Ctrl+Backspace` | Share kalmar a gaban siginan kwamfuta |
| `Ctrl+V`, `Ctrl+Shift+V` ko `Shift+Insert` | Manna rubutu, hoto ko fayiloli |
| `Up` / `Down` | Bincika tarihin gaggawa ba tare da rasa daftarin da ba a aika ba |
| `Ctrl+D` sau biyu | Bar DeepCode |

`Enter` ya aika. `Shift+Enter` da `Ctrl+J` sun saka hutun layi, kuma liƙa rubutun layuka da yawa an daidaita shi zuwa ciyarwar layi don haka yana kiyaye layinsa maimakon ƙaddamar da sau ɗaya akan kowane layi. Wannan yana da mahimmanci saboda tashar tashar ba zata iya sanya Shift cikin byte Enter ba; Deepsand yana fassara gajeriyar hanyar zuwa sabon layin da CLI ya riga ya fahimta.

`Ctrl+C` yana kwafin zaɓin, kuma ba tare da zaɓin ba, ba ya yin komai: ba shine katsewa ba. Yi amfani da `Ctrl+T` don katse juyawa ko umarni mai gudana; `Esc` har yanzu yana katse jujjuyawar ƙirar yanzu kuma. Bayan katsewa, zaku iya rubuta wani buƙatun; Ba a sake kunna akwatin yashi ba.

`Ctrl+Delete` da `Ctrl+Backspace` suna goge gabaɗayan kalmomi a cikin gaggawar kuma a cikin amsoshin tambayoyin rubutu kyauta. Idan ka fara buga daftarin aiki, danna `Up` don duba tarihi, sannan ka danna `Down` baya bayan sabuwar shigarwa, daftarin da ba a aika ba zai dawo daidai kamar yadda ka buga shi.

## Neman tashar tashar

Latsa `Ctrl+F` don buɗe sandar nema a saman kusurwar dama-dama na tasha. Yana mayar da hankali kan filin bincike nan da nan kuma yana haskaka kowane wasa a cikin ma'ajin tasha yayin da kake bugawa, tare da ma'ajin da ke nuna wasan mai aiki da jimillar.

- `Enter` yana matsawa zuwa wasa na gaba kuma `Shift+Enter` zuwa na baya.
- Maɓallan kibiya suna yin daidai lokacin da filin ba a mai da hankali ba.
- `Esc` ko maɓallin **×** yana rufe mashigin nema kuma yana share manyan abubuwan.

Buɗe mashaya nemo yana tunawa da abin da ke da mayar da hankali da dawo da mayar da hankali a can; idan wannan kashi ya tafi, mayar da hankali zai koma tashar tashar. Bar yana yawo a kan tashar tashar, don haka buɗewa ko rufe shi baya canza girman aikin ko aika sigina mai girma zuwa tsarin aiki. Bincike yana rufe madaidaicin gungurawa ta tashar, ba kawai abin da ke kan allo ba.

## Manna fayiloli da hotunan kariyar kwamfuta

`Ctrl+V` (ko `Ctrl+Shift+V`, `Shift+Insert`, ko **Manna** menu na mahallin) yana sarrafa rubutu, hotuna da fayiloli:

- Ana shigar da rubutu a cikin hanzari, ba tare da ƙaddamar da shi ba. Rubutun layi da yawa yana kiyaye layin sa.
- Ana kwafin hoto ko fayil daga allon allo a cikin akwatin yashi kuma ana shigar da hanyarsa cikin hanzari.
- Yi bitar rubutun da aka saka ko hanyar kuma danna `Enter` lokacin da kuke shirin aika shi.

## Zazzage fayiloli da manyan fayiloli zuwa cikin tasha

Jawo ɗaya ko fiye fayiloli zuwa tashar tashar kuma ana shigar da hanyoyin su cikin hanzari azaman rubutu; ba a aika kome ba sai kun danna `Enter`.

- Fayil ɗin da ke cikin babban fayil ɗin aikin, ko cikin kundin adireshi da kuka raba tare da aikin, ana nufin inda akwatin yashi ya riga ya gan shi (`/workspace/...` ko `/grants/...`). Babu wani abu da aka kwafi.
- Ana kwafin ƙaramin fayil daga ko'ina zuwa cikin `/tmp/deepsand-incoming` a cikin akwatin yashi, kuma Deepsand ya fara tambaya. Wannan babban fayil ɗin baya cikin kowane ma'ajiya, don haka fayil ɗin da aka sauke ba zai iya ƙarewa cikin alƙawarin ba, kuma yana ɓacewa lokacin da aka sake ƙirƙirar akwatin yashi. Maganar tana da maɓallin **Kar ku sake gargadeni**, wanda shine saiti ɗaya da **Saituna → Halayyar → Gargaɗi kafin zubar da fayiloli daga wajen aikin**.
- Fayil mafi girma fiye da 64 MiB baya shiga cikin tsarin fayil na wucin gadi na `/tmp` mai goyan bayan RAM, inda babban kaya zai iya ƙare ƙwaƙwalwar ajiyar kwantena. Yana zuwa babban fayil ɗin haɗe-haɗe mai goyan bayan faifai sandbox a cikin ƙarar yanayin sa na dindindin maimakon. Fayilolin 128 MiB ko mafi girma kuma suna neman tabbaci kuma suna nuna girmansu kafin a kwafi wani abu; idan fayil yana da girma kuma daga wajen aikin, magana ɗaya yana yin tambayoyi biyu. Ba a taɓa sanya manyan fayiloli a cikin babban fayil ɗin aikinku ba.
- Babban fayil da aka sauke yana buɗe yanke shawara maimakon: **Bada damar karatu**, **Bada damar karantawa/rubutu**, **Kwafi shi a ciki**, ko **Soke**. Tallafin yana ƙara babban fayil ɗin zuwa izinin aikin kuma yana iya sake kunna akwatin yashi don a iya hawa shi; kwafin yana zuwa `/tmp/deepsand-incoming` nan take. An tsallake alamomin alamomi da fayiloli na musamman, kuma manyan manyan fayiloli suna da iyaka.
- Manna ko zaɓaɓɓun bytes (hoton allo ko fayil ɗin da aka zaɓa tare da mai ɗaukar ɗan ƙasa) an rufe shi a 25 MB; An ƙi babban zaɓi tare da saƙo kafin a kwafi kowane bytes.
- **Soke** yana komawa wuri ɗaya ko bugu ɗaya ba tare da haɗa komai ba, kuma yana barin kowane rubutu da aka riga aka buga a wurin.
- Idan fayil ɗaya ba za a iya haɗa shi ba, sauran ana saka su kuma an ba da rahoton dalilin; mugun digo ba ya watsar da masu kyau.
- Lokacin da Deepsand ke kwafin fayil ɗin rubutu a ciki, yana maye gurbin sanannun sirrin aikin da maɓallin ƙirar tare da `[SECRET REDACTED]`. Ba a taɓa sake rubuta fayil ɗin da ke cikin aikin ba; Ana sake gyara buƙatun ƙira daban a matsayin tasha.

## Previews daga mataimaki

Tashar ba ita ce kawai wurin da DeepCode ke iya sadarwa ba. Idan yanayin mu'amalar wakilin aikin ya kunna - nunin hoto yana kunne ta tsohuwa, yayin da samfotin HTML ke ficewa - mataimaki na iya nuna samfoti na HTML, hoton allo, ko carousel na hotuna a cikin mai rufi a kan tasha. Yana iya ƙara maɓallai, filayen rubutu, filayen hoto, filayen fayil ko gajeriyar hanyar tambaya a ƙasan samfoti, kuma alamun su shine nasa kalmomin.

Samfoti ba maganganun izini ba ne. Ba zai iya gudanar da JavaScript ba, ɗaukar abun ciki mai nisa, karanta fayilolin mai watsa shiri ko ba da damar shiga. Jajayen **×** yana rufe shi, maɓallin kusurwa huɗu yana sa shi cikakken allo, kuma menu na **…** na iya ƙare aikin wakili na yanzu ko toshe ikon nuni don aikin. **Kashe aikin wakili** yana rufe popup kuma aika Esc zuwa wakili; aikin ya tsaya yana gudana. Rufewa yawanci yana barin ƙirar ta ci gaba da sakamakon. Ana tunawa da cikakken allo daban don HTML da hotuna.

Idan preview ko neman izini ba a amsa ba yana buɗe lokacin da zaman ya tsaya, app ɗin yana rufe ko Docker Desktop yayi barci, Deepsand yana adana shi kuma ya sake buɗe shi a Gudu na gaba. Bugawa ya ce an dawo da shi; Amsa shi yana ciyar da shawarar komawa cikin tattaunawar da aka ci gaba, kuma Deepsand ta gabatar da wannan amsan da aka yi layi da zarar CLI ba ta da aiki. Shigar da aka buga yayin ƙaddamarwa yana jira har sai ta ƙare. Dubi [Fasalolin Desktop](./desktop) don dawo da buguwa da halayen marasa aiki.

## Ci gaba da sabuntawa

An shigar da DeepCode CLI a cikin hoton yashi, kuma akwatin yashi ba zai iya sabunta kansa ba. Deepsand yana sanya nau'in CLI don kowane saki a cikin `runtime/deepcode-version.txt`; hoton yana rikodin fil ɗin da alamar hoton ya haɗa da bita na lokacin aiki, don haka canza fil ɗin yana sake gina layin CLI akan Gudu na gaba. Don haka tashar tashar tana buɗewa akan sigar da aka gwada sakin maimakon bin npm akan kowane farawa.

## Zama, samfuri kuma gyara

- `/new` yana farawa tare da tattaunawa mai tsafta. Ba a share fayilolin aikin ba.
- `/resume` da `/continue` sun dawo da tattaunawa ta farko.
- `/model` yana canza samfurin, yanayin tunani da ƙoƙarin tunani don zaman. Har ila yau, taken aikin yana da zaɓin samfuri da maɗaurin tunani; **Daidaitacce** ita ce tasha ta tsakiya kuma saitin da aka ba da shawarar don yawancin aiki.
- `/undo` yana mayar da lamba, tattaunawar ko duka biyun zuwa wani batu na baya. Ita ce hanya mafi sauri don ficewa daga canjin da ba ku so.

Tarihin taɗi yana rayuwa a cikin ƙarar jihar Deepsand na aikin, ba cikin ma'ajiyar ku ba.

## Izini da akwatin yashi

Tashar yana cikin akwati, don haka yana ganin aikin a `/workspace` da kundayen adireshi da kuka raba a sarari, kuma babu wani abu akan kwamfutarka.

Lokacin da DeepCode ya nemi wani kundin adireshi, wurin sadarwa, kayan aiki ko wata hanya, Deepsand yana daskare akwatin yashi kuma yana nuna maganganun izini.

- **Bada damar shiga** ya yi amfani da buƙatar kuma ya ci gaba da zama.
- **Ba yanzu** ya ƙi shi a wannan lokacin; DeepCode na iya sake tambaya daga baya.
- **Kar a sake tambaya** ya ƙi shi, kuma Deepsand ya ƙi wannan hanya (da duk abin da ke ƙarƙashinsa) ko kuma mai masaukin (da ƙananan yanki) kanta, ba kawai a cikin kalmomi ba. Ana jera kowane shinge a cikin Izini, inda zaku iya sake ɗaga shi.
- Amincewa da kundin adireshi yana sake ƙirƙirar akwati tare da sabon dutsen.

Karanta [Yadda akwatin yashi ke aiki](./security) kafin raba kundin adireshi wanda ya ƙunshi fayiloli masu mahimmanci.

## Idan tashar ba ta fara ba

- **Hoton ya ɓace:** Deepsand ya fara gina shi. Kalli **Ayyuka** don gina ci gaba.
- **Docker Desktop baya gudu ko makale:** fara shi kuma jira injin ya gama farawa. Idan Docker Desktop yana gudana amma injinsa baya amsawa, sake kunna Docker Desktop. Yi amfani da in-app **Sake kunna Docker Desktop…** iko lokacin da Deepsand ya nuna shi. In ba haka ba, a kan Windows dama-danna Docker whale a cikin sanarwar yankin kuma zaɓi **Sake kunnawa**; akan macOS yi amfani da gunkin menu na Docker; akan Linux bude menu na **Shirya matsala** na Docker Desktop. Sake kunna Docker Desktop yana ƙare kowane akwati akan injin. Duba [Bayanan Bayani na Docker](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **Maɓallin API ya ɓace ko ƙi:** yana buɗe **Saituna** kuma ya adana maɓalli mai aiki.
- **DeepCode ya fita:** sake danna **Gudu**. Za a iya ci gaba da zaman da ya gabata tare da `/resume`.

## Shafukan da ke da alaƙa

- Saukewa: [Farawa](./getting-started)
- Saukewa: [Samu maɓallin DeepSeek API](./deepseek-api)
- Saukewa: [Yadda akwatin yashi ke aiki](./security)
- Saukewa: [DeepCode shafin gida na aikin](https://deepcode.vegamo.cn/)
