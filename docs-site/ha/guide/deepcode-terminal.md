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
| `Ctrl+V`, `Ctrl+Shift+V` ko `Shift+Insert` | Manna rubutu, hoto ko fayiloli |
| `Ctrl+D` sau biyu | Bar DeepCode |

`Enter` ya aika. `Shift+Enter` da `Ctrl+J` sun saka hutun layi, kuma liƙa rubutun layuka da yawa an daidaita shi zuwa ciyarwar layi don haka yana kiyaye layinsa maimakon ƙaddamarwa sau ɗaya a kowane layi. Wannan yana da mahimmanci saboda tashar tashar ba zata iya sanya Shift cikin byte Enter ba; Deepsand yana fassara gajeriyar hanyar zuwa sabon layin da CLI ya riga ya fahimta.

`Ctrl+C` yana kwafin zaɓin, kuma ba tare da zaɓin ba, ba ya yin komai: ba shine katsewa ba. Yi amfani da `Ctrl+T` don katse juyawa ko umarni mai gudana; `Esc` har yanzu yana katse jujjuyawar ƙirar yanzu kuma. Bayan katsewa, zaku iya rubuta wani buƙatun; Ba a sake kunna akwatin yashi ba.

## Manna fayiloli da hotunan kariyar kwamfuta

`Ctrl+V` (ko `Ctrl+Shift+V`, `Shift+Insert`, ko **Manna** menu na mahallin) yana sarrafa rubutu, hotuna da fayiloli:

- Ana shigar da rubutu a cikin hanzari, ba tare da ƙaddamar da shi ba. Rubutun layi da yawa yana kiyaye layin sa.
- Ana kwafin hoto ko fayil daga allon allo a cikin akwatin yashi kuma ana shigar da hanyarsa cikin hanzari.
- Yi bitar rubutun da aka saka ko hanyar kuma danna `Enter` lokacin da kuke shirin aika shi.

## Zazzage fayiloli zuwa cikin tasha

Jawo ɗaya ko fiye fayiloli zuwa tashar tashar kuma ana shigar da hanyoyin su cikin hanzari azaman rubutu; ba a aika kome ba sai kun danna `Enter`.

- Fayil ɗin da ke cikin babban fayil ɗin aikin, ko cikin kundin adireshi da kuka raba tare da aikin, ana nufin inda akwatin yashi ya riga ya gan shi (`/workspace/...` ko `/grants/...`). Babu wani abu da aka kwafi.
- Ana kwafin fayil daga ko'ina zuwa `/tmp/deepsand-incoming` a cikin akwatin yashi, kuma Deepsand ya fara tambaya. Wannan babban fayil ɗin baya cikin kowane ma'ajiya, don haka fayil ɗin da aka sauke ba zai iya ƙarewa cikin alƙawarin ba, kuma yana ɓacewa lokacin da aka sake ƙirƙirar akwatin yashi. Maganar tana da maɓallin **Kar ku sake gargadeni**, wanda shine saiti ɗaya da **Saituna → Halayyar → Gargaɗi kafin zubar da fayiloli daga wajen aikin**.
- Idan fayil ɗaya ba zai iya haɗawa ba, sauran har yanzu ana saka su kuma an ba da rahoton dalilin; mugun digo ba ya watsar da masu kyau.
- Lokacin da Deepsand ke kwafin fayil ɗin rubutu a ciki, yana maye gurbin sanannun sirrin aikin da maɓallin ƙirar tare da `[SECRET REDACTED]`. Ba a taɓa sake rubuta fayil ɗin da ke cikin aikin ba; Ana sake gyara buƙatun ƙira daban a matsayin tasha.

## Previews daga mataimaki

Tashar ba ita ce kawai wurin da DeepCode ke iya sadarwa ba. Idan yanayin mu'amalar wakilin aikin ya kunna - nunin hoto yana kunne ta tsohuwa, yayin da samfotin HTML ke ficewa - mataimaki na iya nuna samfotin HTML a tsaye, hoton allo, ko carousel na hotuna a cikin mai rufi a kan tasha. Yana iya ƙara maɓallai, filayen rubutu ko gajeriyar hanyar tambaya a ƙasan samfoti, kuma alamun su shine nasa kalmomin.

Samfoti ba maganganun izini ba ne. Ba zai iya gudanar da JavaScript ba, ɗaukar abun ciki mai nisa, karanta fayilolin mai watsa shiri ko ba da damar shiga. Jajayen **×** yana rufe shi, maɓallin kusurwa huɗu yana sa shi cikakken allo, kuma menu na **…** na iya toshe ƙarfin nunin don aikin. Ana tunawa da cikakken allo daban don HTML da hotuna.

Idan preview ko neman izini ba a amsa ba yana buɗe lokacin da zaman ya tsaya, app ɗin yana rufe ko Docker Desktop yayi barci, Deepsand yana adana shi kuma ya sake buɗe shi a Gudu na gaba. Bugawa ya ce an dawo da shi; amsa shi yana ciyar da shawarar komawa cikin tattaunawar da aka ci gaba. Dubi [Fasalolin Desktop](./desktop) don dawo da buguwa da halayen zaman banza.

## Ci gaba da sabuntawa

An shigar da DeepCode CLI a cikin hoton yashi, kuma akwatin yashi ba zai iya sabunta kansa ba. Kafin kowane farawa Deepsand ya tambayi npm menene sabon sakin kuma, idan hoton yana da tsoho, yana sake gina wannan ɓangaren hoton da farko - don haka tashar ba ta buɗe akan sigar da ta riga ta nemi sabuntawa. Ana tunawa da amsar na kwata na awa daya, don haka wannan buƙatu ɗaya ce maimakon ɗaya a kowace gudu, kuma idan npm ba za a iya isa ga akwatin yashi yana farawa akan sigar da ta rigaya yake da ita ba.

## Zama, samfuri kuma gyara

- `/new` yana farawa tare da tattaunawa mai tsafta. Ba a share fayilolin aikin ba.
- `/resume` da `/continue` sun dawo da tattaunawa ta farko.
- `/model` yana canza samfurin, yanayin tunani da ƙoƙarin tunani don zaman. Har ila yau, taken aikin yana da zaɓin ƙira da maɗaurin tunani; **Daidaitacce** ita ce tasha ta tsakiya kuma saitin da aka ba da shawarar don yawancin aiki.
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
