---
title: Amfani da tashar DeepCode
description: Yadda ake amfani da DeepCode CLI ciki Deepsand, babban slash umarni da gajerun hanyoyin keyboard.
---

# Amfani da tashar DeepCode

Deepsand yana gudanar da [DeepCode CLI](https://github.com/lessweb/deepcode-cli) cikin akwatin yashi. Shafin **Tasha** zama DeepCode zama: rubuta request a cikin al'ada harshe, ko yi amfani da ɗayan DeepCode's slash umarni don sarrafa zaman.

Baka sanya DeepCode akan na'urarka ba. Deepsand yana farawa CLI a cikin kwandon aikin, inda zai iya ganin `/workspace` da kundin adireshi da kuka raba.

Ƙara koyo akan [DeepCode gidan aikin](https://deepcode.vegamo.cn/) ko a cikin [DeepCode wurin ajiya](https://github.com/lessweb/deepcode-cli).

## Fara zama

1. Zaɓi wani aiki a cikin labarun gefe.
2. Latsa **Gudu**.
3. Jira akwatin yashi ya fara. Idan hoton ya ɓace, Deepsand ya fara gina shi kuma yana nuna aikin ginin a **Ayyuka**.
4. The DeepCode Terminal yana bayyana lokacin da CLI ya shirya

Tsayawa akwatin yashi yana ƙare kwandon. Fara aikin yana sake komawa DeepCode tattaunawar da ta gabata lokacin da akwai.

## Yanayin Agent da Shell

Tashar yana da hanyoyi guda biyu, waɗanda aka zaɓa sama da tasha:

- **Wakili** shine zaman DeepCode da aka bayyana akan wannan shafin.
- **Shell** yana buɗewa `bash -l` a matsayin mai amfani da akwatin sandbox a cikin akwati guda ɗaya. Yana ganin `/workspace` da tallafin aikin, kuma yana da amfani don bincika fayiloli ko gudanar da umarni ba tare da tambayar ƙirar ba.

Canjawa tsakanin hanyoyin yana barin tsarin wakili da tattaunawa kadai. Deepsand yana gyara tashar tashar akan maɓalli maimakon barin komai. Yanayin **Shell** har yanzu yana gudana a cikin tushen kawai karantawa da iyakar izini; ba zai iya shigar da fakiti ko isa ga wani abu da kwandon bai riga ya samu ba.

## Ayyuka da wakilai

Shafin **Ayyuka** layin aiki ne na wakili. Kuna iya rubuta aiki, haɗa fayiloli ko manyan fayiloli, zabi **Aika ta atomatik**, kuma saita kowane aiki **Kammalawa** doka. Wakilin yana karanta jerin gwano iri ɗaya ta kayan aikin sa, iya da'awar ayyuka, yi tambayoyi a kansu (aikin yana fakin kamar **Ana jiran amsa** don haka wakilin zai iya ci gaba a wani wuri), kuma zai iya ba da shawarar ayyukan biyo baya a cikin katin da ba tare da toshewa ba. Dokar kammala aikin na iya ba da izinin kammala shiru ko buƙatar amincewar hoto; tsohowar duniya tana cikin **Saituna → Wakili → Kammala ayyuka**. Duba [Ayyuka da amincewar kammalawa](./desktop#tasks-and-completion-approval) don cikakken kwarara.

DeepCode zai iya ba da aiki mai zaman kansa ga wakilai a cikin guda ɗaya CLI tsari. Shafin **Wakilai** yana nuna bishiyar wakili da rubuce-rubucen karantawa-kawai na waɗancan wakilai, kuma yana ba ku damar buɗe maƙallan rubutun ko mayar da hankali kan tashar da aka raba akan wakili ɗaya. Wannan tasha shine zama ɗaya da shafin **Tasha**, ba wakili na biyu ba. Masu ba da izini suna raba akwatin yashi da izini na aikin, don haka ba za su iya samun dama ga wakilin iyaye ba.

## Tambayi DeepCode don yin wani abu

Buga buƙatun al'ada kuma danna **Shiga**. Misali:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode zai iya karantawa da shirya fayiloli a cikin wurin aiki, gudanar da umarni, da amfani da kayan aikin da aka zaɓa don aikin. Kuna ci gaba da sarrafawa: lokacin da yake buƙatar wani abu a wajen wurin aiki, Deepsand yana dakatar da akwatin yashi kuma ya fara tambayar ku.

## Babban umarnin yanke hukunci

Umarnin Slash suna farawa da `/`. Buga `/` da kansa yana buɗe menu na umarni.

| Umurni | Abin da yake yi |
| --- | --- |
| `/new` | Fara sabon tattaunawa |
| `/resume` | Zaɓi tattaunawar da ta gabata don ci gaba |
| `/fork` | cokali mai yatsa hirar yanzu |
| `/continue` | Ci gaba da tattaunawar aiki, ko zaɓi ɗaya don ci gaba |
| `/model` | Canja samfurin, yanayin tunani da ƙoƙarin tunani |
| `/raw` | Juya yanayin nuni: Na al'ada, Lite ko Raw gungurawa |
| `/init` | Ƙirƙiri fayil `AGENTS.md` tare da umarnin aiki |
| `/skills` | Jera basirar da ke akwai ga DeepCode |
| `/mcp` | Nuna MCP matsayin uwar garken da akwai kayan aikin |
| `/undo` | Mayar da lambar, tattaunawar ko duka zuwa wani batu na baya |
| `/exit` | Dakata DeepCode |

Wataƙila wani aikin yana da `AGENTS.md`; duba kafin amfani `/init` don kada ku maye gurbin umarnin da ke can.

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
| `Ctrl+D` sau biyu | Dakata DeepCode |

`Enter` ya aiko. `Shift+Enter` da `Ctrl+J` saka hutun layi, kuma rubutun layukan da aka liƙa an daidaita su zuwa ciyarwar layi don haka yana kiyaye layinsa maimakon ƙaddamarwa sau ɗaya a kowane layi. Wannan yana da mahimmanci saboda tashar tashar ba zata iya sanya Shift cikin byte Enter ba; Deepsand yana fassara gajeriyar hanyar zuwa hanyar sabon layi iri ɗaya CLI ya riga ya fahimta.

`Ctrl+C` yana kwafin zaɓin, kuma ba tare da zaɓin ba, ba ya yin komai: ba shine katsewa ba. Yi amfani da `Ctrl+T` don katse juyawa ko umarni mai gudana; `Esc` har yanzu yana katse jujjuyawar samfurin na yanzu shima. Bayan katsewa, zaku iya rubuta wani buƙatun; Ba a sake kunna akwatin yashi ba.

`Ctrl+Delete` da `Ctrl+Backspace` sun goge gabaɗayan kalmomi cikin faɗakarwa da kuma cikin amsoshin tambayoyin rubutu kyauta. Idan ka fara buga daftarin aiki, danna `Up` don duba tarihi, sannan danna `Down` baya bayan sabuwar shigarwa, Daftarin da ba a aika ba yana dawowa daidai kamar yadda kuka buga shi.

## Neman tashar tashar

Danna `Ctrl+F` don buɗe sandar nema a saman kusurwar dama-dama na tashar. Yana mayar da hankali kan filin bincike nan da nan kuma yana haskaka kowane wasa a cikin ma'ajin tasha yayin da kake bugawa, tare da ma'ajin da ke nuna wasan mai aiki da jimillar.

- `Enter` yana matsawa zuwa wasa na gaba da `Shift+Enter` zuwa na baya.
- Maɓallin kibiya suna yin haka lokacin da filin ba a mai da hankali ba.
- `Esc` ko maɓallin **×** yana rufe sandar nema kuma yana share manyan abubuwan.

Bude mashaya nemo yana tunawa da abin da aka mayar da hankali da dawo da mayar da hankali a wurin; idan wannan kashi ya tafi, mayar da hankali zai koma tashar tashar. Bar yana yawo a kan tasha, don haka buɗewa ko rufewa baya canza girman aikin ko aika sigina mai girman zuwa tsarin aiki. Bincike yana rufe madaidaicin gungurawa ta tashar, ba kawai abin da ke kan allo ba.

## Manna fayiloli da hotunan kariyar kwamfuta

`Ctrl+V` (ko `Ctrl+Shift+V`, `Shift+Insert`, ko mahallin menu na **Manna**) yana sarrafa rubutu, hotuna da fayiloli:

- Ana shigar da rubutu a cikin hanzari, ba tare da ƙaddamar da shi ba. Rubutun layi da yawa yana kiyaye layin sa.
- Ana kwafin hoto ko fayil daga allo a cikin akwatin yashi kuma ana shigar da hanyarsa cikin hanzari.
- Bincika rubutun da aka saka ko hanyar kuma danna `Enter` lokacin da kuke shirye don aika shi.

## Zazzage fayiloli da manyan fayiloli zuwa cikin tasha

Jawo ɗaya ko fiye fayiloli zuwa tashar tashar kuma ana shigar da hanyoyin su cikin hanzari azaman rubutu; ba a aika komai ba sai kun danna `Enter`.

- Fayil a cikin babban fayil ɗin aikin, ko a cikin kundin adireshin da kuka raba tare da aikin, ana nufin inda akwatin yashi ya riga ya gan shi (`/workspace/...` ko `/grants/...`). Babu wani abu da aka kwafi.
- Ana kwafin ƙaramin fayil daga ko'ina zuwa `/tmp/deepsand-incoming` cikin akwatin yashi, kuma Deepsand ya fara tambaya. Wannan babban fayil ɗin baya cikin kowane ma'ajiya, don haka fayil ɗin da aka sauke ba zai iya ƙarewa cikin alƙawarin ba, kuma yana ɓacewa lokacin da aka sake ƙirƙirar akwatin yashi. Maganar tana da canjin **Kar ku sake gargadeni**, wanda shine saitin iri ɗaya da **Saituna → Gaba ɗaya → Halayyar → Gargaɗi kafin zubar da fayiloli daga wajen aikin**.
- Fayil mafi girma fiye da 64 MiB baya shiga cikin tsarin fayil na wucin gadi `/tmp` RAM mai goyan baya, inda babban loda zai iya ƙare ƙwaƙwalwar ajiyar kwantena. Yana zuwa babban fayil ɗin haɗe-haɗe masu goyan bayan faifai sandbox a cikin ƙarar yanayin sa na dindindin maimakon. Fayilolin 128 MiB ko mafi girma kuma suna neman tabbaci kuma suna nuna girmansu kafin a kwafi wani abu; idan fayil yana da girma kuma daga wajen aikin, magana ɗaya yayi tambayoyi biyu. Ba a taɓa sanya manyan fayiloli a cikin babban fayil ɗin aikinku ba.
- Babban fayil da aka sauke yana buɗe yanke shawara maimakon: **Bada damar karatu**, **Bada damar karantawa/rubutu**, **Kwafi shi a ciki**, ko **Soke**. Tallafin yana ƙara babban fayil ɗin zuwa izinin aikin kuma yana iya sake kunna akwatin yashi don a iya hawa shi; kwafin yana zuwa `/tmp/deepsand-incoming` nan take. An tsallake alamomin alamomi da fayiloli na musamman, kuma manyan manyan fayiloli suna da iyaka.
- Manna ko zaɓaɓɓun bytes (hoton allo ko fayil ɗin da aka zaɓa tare da mai ɗaukar ɗan ƙasa) an rufe shi a 25 MB; An ƙi babban zaɓi tare da saƙo kafin a kwafi kowane bytes.
- **Soke** yana komawa zuwa tashar tashar ko bugu ɗaya ba tare da haɗa komai ba, kuma ya bar kowane rubutu da aka riga aka buga a wurin.
- Idan fayil ɗaya ba za a iya haɗa shi ba, sauran ana saka su kuma an ba da rahoton dalilin; mugun digo ba ya watsar da masu kyau.
- Lokacin da Deepsand ya kwafi fayil ɗin rubutu a ciki, yana maye gurbin sanannun sirrin aikin da maɓallin ƙirar tare da `[SECRET REDACTED]`. Ba a taɓa sake rubuta fayil ɗin da ke cikin aikin ba; Ana sake gyara buƙatun ƙira daban a matsayin tasha.

## Previews daga mataimaki

Tashar ba ita ce kawai wurin DeepCode ke iya sadarwa ba. Idan yanayin mu'amalar wakilin aikin ya kunna - nunin hoto yana kunne ta tsohuwa, yayin da samfotin HTML ke ficewa - mataimaki na iya nuna samfoti na HTML, screenshot, ko carousel na hotuna a cikin abin rufewa a kan tasha. Don samfoti na yau da kullun yana iya ƙara maɓalli, filayen rubutu, filayen hoto, filayen fayil ko gajeriyar hanyar tambaya a ƙasan samfoti, tare da nasa kalmomin ga waɗanda controls.

Lokacin da hoto ya gama aiki mai aiki, mataimakin zai iya wucewa `task_review: { task_id }`. Deepsand sannan ya kara gyarawa kansa **Alama kammala aikin** kuma **Alama aikin bai cika ba** maɓallai tare da alamomin gida da kafaffen salo kore/ja. Mataimakin yana ba da id ɗin ɗawainiya kawai: ba zai iya saita alamun, launuka, sakamako ko tutar amincewa ba, kuma ba zai iya ƙara ayyukan maɓalli tare da bitar ɗawainiya ba. Dannan ku yana sabunta jerin ayyukan da kanta: cika alamar aikin da aka yi, yayin da bai cika ba yana buɗewa kuma yana toshe kayan aikin mataimakin nasa don wannan aikin har sai kun amince da sake dubawa na gaba. Aiki na iya buƙatar amincewar hoto kowane ɗawainiya ko ta **Saituna → Wakili → Kammala ayyuka**. Duba [Binciken ɗawainiya mai sarrafa mai watsa shiri](./desktop#host-controlled-task-review).

Samfoti ba maganganun izini ba ne. Ba zai iya gudanar da JavaScript ba, ɗaukar abun ciki mai nisa, karanta fayilolin mai watsa shiri ko ba da damar shiga. Jan **×** ya rufe, maballin kusurwa huɗu yana sa shi cikakken allo, kuma menu na **…** zai iya ƙare aikin wakili na yanzu ko toshe ikon nunin don aikin. **Kashe aikin wakili** yana rufe popup kuma ya aika Esc ga wakili; aikin ya tsaya yana gudana. Rufewa yawanci yana barin ƙirar ta ci gaba da sakamakon. Ana tunawa da cikakken allo daban don HTML da hotuna.

Idan samfoti ko buƙatar izini ba a buɗe ba lokacin da zaman ya tsaya, app ɗin yana rufe ko Docker Desktop yayi barci, Deepsand ya adana shi kuma ya sake buɗe shi a Gudu na gaba. Bugawa ya ce an dawo da shi; amsawa yayi yana maida hukuncin komawa cikin hirar da aka dawo, kuma Deepsand sallama da cewa jere amsa sau ɗaya da CLI ba shi da aiki. Shigar da aka buga yayin ƙaddamarwa yana jira har sai ta ƙare. Dubi [Fasalolin Desktop](./desktop) don dawo da-popup da halayen zaman banza.

## Ci gaba da sabuntawa

The DeepCode CLI an shigar a cikin hoton sandbox, kuma akwatin yashi ba zai iya sabunta kanta ba. Deepsand suna saka nau'in CLI don kowane saki a cikin `runtime/deepcode-version.txt`; faifan hoton da ke rubutu da alamar hoton ya haɗa da bita na lokacin aiki, don haka canza fil yana sake gina CLI Layer akan Gudu na gaba. Don haka tashar tasha tana buɗewa akan sigar da aka gwada sakin maimakon biyo baya npm a kowane farawa.

## Zama, samfuri kuma gyara

- `/new` yana farawa da tattaunawa mai tsafta. Ba a share fayilolin aikin ba.
- `/resume` da `/continue` sun dawo da tattaunawa ta farko.
- `/model` yana canza ƙirar, yanayin tunani da ƙoƙarin tunani don zaman. Har ila yau, taken aikin yana da zaɓin ƙira da maɗaurin tunani; **Daidaitacce** shine tasha ta tsakiya da kuma shawarar saitin don yawancin aiki.
- `/undo` yana dawo da lamba, tattaunawar ko duka biyun zuwa wani batu da ya gabata. Ita ce hanya mafi sauri don ficewa daga canjin da ba ku so.

Tarihin taɗi yana zaune a cikin aikin Deepsand ƙarar jihar, ba cikin ma'ajiyar ku ba.

## Izini da akwatin yashi

Tashar yana cikin akwati, don haka yana ganin aikin a `/workspace` da kundayen adireshi da kuka rabawa a bayyane, kuma babu wani abu akan kwamfutarka.

Lokacin da DeepCode ya nemi wani kundin adireshi, hanyar sadarwa, kayan aiki ko wani kayan aiki, Deepsand yana daskare akwatin yashi kuma yana nuna maganganun izini.

- **Bada damar shiga** ya nemi buƙatar kuma ya ci gaba da zama.
- **Ba yanzu** ya ƙi wannan lokacin; DeepCode na iya sake tambaya daga baya.
- **Kar a sake tambaya** ya ki, da kuma Deepsand sannan ya ƙi wannan hanyar (da duk abin da ke ƙarƙashinsa) ko kuma mai masaukin (da subdomains) kanta, ba kawai a cikin kalmomi ba. Ana jera kowane shinge a cikin Izini, inda zaku iya sake ɗaga shi.
- Amincewa da kundin adireshi yana sake ƙirƙirar akwati tare da sabon dutsen.

Karanta [Yadda akwatin yashi ke aiki](./security) kafin raba kundin adireshi wanda ya ƙunshi fayiloli masu mahimmanci.

## Idan tashar ba ta fara ba

- **Hoton ya ɓace:** Deepsand ya fara gina shi. Kalli **Ayyuka** don samun ci gaba.
- **Docker Desktop ba ya gudu ko ya makale:** fara shi kuma jira injin ya gama farawa. Idan Docker Desktop yana gudana amma injinsa baya amsawa, sake farawa Docker Desktop. Yi amfani da in-app **Sake kunna Docker Desktop…** sarrafawa lokacin da Deepsand ya nuna shi. In ba haka ba, akan Windows dama-danna Docker whale a cikin wurin sanarwa kuma zaɓi **Sake kunnawa**; akan macOS yi amfani da gunkin menu na Docker; kan Linux bude Docker Desktop's **Shirya matsala** menu. Sake kunnawa Docker Desktop yana ƙare kowane akwati akan injin. Duba [da Docker FAQ](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **Maɓallin API ya ɓace ko ƙi:** bude **Saituna → Takardun shaida** kuma ajiye ingantaccen maɓalli.
- **DeepCode fita:** sake danna **Gudu**. Za a iya ci gaba da zaman da ya gabata tare da `/resume`.

## Shafukan da ke da alaƙa

- [Farawa](./getting-started)
- [Samun DeepSeek API key](./deepseek-api)
- [Yadda akwatin yashi ke aiki](./security)
- [DeepCode gidan aikin](https://deepcode.vegamo.cn/)
