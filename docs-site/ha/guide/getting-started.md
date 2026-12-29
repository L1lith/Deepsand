---
title: Farawa
description: Shigar Deepsand, ƙirƙiri aikinku na farko, kuma gudanar da akwatin yashi.
---

# Farawa

Deepsand yana taimaka muku aiki tare da mataimaki na coding AI akan wani aiki na gaske ba tare da ba wa wannan mataimakin damar zuwa sauran kwamfutarku ba. Ba kwa buƙatar fahimtar Docker ko layin umarni don amfani da kwararar asali.

Idan kuna son babban hoto da farko, karanta [Menene Deepsand?](./what-is-deepsand).

## Abubuwan bukatu

- Docker Desktop akan Windows ko macOS, ko Docker Engine akan Linux.
- A Windows, macOS ko Linux kwamfuta. The [downloads shafi](../download) yana gano tsarin kuma ya jera masu shigarwa masu dacewa.
- Babu Node.js ko Rust shigarwa da ake bukata sai dai idan kuna gina Deepsand daga tushe.

Dole ne a shigar da Docker Desktop. Idan ya tsaya, danna **Gudu** ya fara shi yana jiran injin; ma'aunin matsayi ya ce yana farawa maimakon neman ku fara damon da kanku. Idan har yanzu daemon yana farawa, matakin matsayi ya faɗi haka kuma yana ba da sake dubawa. Docker Desktop Hakanan yana iya gudana amma baya amsawa; idan Deepsand yace daemon baya amsawa, sake farawa Docker Desktop. Lokacin da Deepsand ya gano Docker Desktop yana nuna kulawar **Sake kunna Docker Desktop…**. Duba [abin da za a yi idan Docker Desktop baya gudu ko ya daina amsawa](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).

## Shigar

Bude [Deepsand downloads shafi](../download). Yana gano tsarin aikin ku kuma yana lissafin sabon Windows, macOS da Linux masu sakawa daga GitHub sakin na yanzu. Zaɓi kunshin don kwamfutarka, shigar da shi, sannan fara Deepsand.

Idan kuna haɓaka Deepsand kanta, ma'ajiyar README tana da umarnin gina tushen da zazzagewa.

## Gudu na farko

Ba ku bukata DeepCode shigar ko saita kafin amfani Deepsand. Deepsand yana gudana DeepCode a cikin akwatin yashi kuma ya zo tare da ma'auni mai ma'ana don ƙirar da ƙarshen ƙarshen.

Abu daya da kuke buƙata shine samfurin API key. Sashe na gaba yana bayanin yadda ake samun maɓallin DeepSeek, ko kuna iya amfani da maɓalli daga wani mai badawa. Ajiye shi a **Saituna → Takardun shaida → API key**.

Idan kun riga kun yi amfani da DeepCode CLI akan wannan kwamfutar, Deepsand zai iya maye gurbin samfurin, tushe URL da maɓalli daga daidaitawar ku DeepCode. Har ila yau, wani aiki na iya ƙetare waɗannan takaddun shaida a cikin saitunan sa.

## Samu maɓallin API

Deepsand yana buƙatar maɓallin API daga mai bada samfuri kafin mataimaki ya iya gudu.

- **Idan ba ku da daya:** biyo [Samun DeepSeek API key](./deepseek-api). Yana tafiya ta hanyar ƙirƙirar asusu, ƙara kuɗi, yin maɓalli da dawowa zuwa Deepsand.
- **Idan kana da daya:** bude **Saituna → Takardun shaida**, manna shi cikin filin **API key** kuma zaɓi **Ajiye maɓalli**.
- **Idan kuna son takamaiman maɓalli:** bude saitunan aikin kuma shigar da shi a can maimakon.

Ana adana maɓalli mai faɗin ƙa'idar a cikin maɓallan tsarin aikin ku, ba cikin fayil ɗin jihar Deepsand ba. Tagan kawai yana nuna haruffa huɗu na ƙarshe bayan adanawa.

## Ƙirƙiri aiki

1. Zaɓi **Sabon aikin** a cikin labarun gefe.
2. Ba wa aikin suna.
3. Zaɓi kundin adireshin aiki.
4. Ƙirƙiri aikin.

Littafin shugabanci ya zama `/workspace` a cikin akwatin yashi. Deepsand ya ƙi hanyoyi kamar tushen tsarin fayil, kundin adireshin gidan ku, shagunan shaidar shaida da kundin bayanan nasa.

## Zaɓi samfuri

Yi amfani da **flash model** don yawancin ayyuka. Deepsand ba daidai ba zuwa `deepseek-v4-flash`, wanda shine mafi arha zaɓi don coding yau da kullun, bayani da gyarawa. Canja zuwa `deepseek-v4-pro` kawai lokacin da walƙiya ke fafitikar da wani ɗawainiya; samfurin pro yana kashe ƙarin don gudu.

Kuna iya canza samfurin a **Saituna**, daga kan aikin, ko tare da `/model` a cikin DeepCode tasha.

## Zaɓi matakin tunani

Madogarar tunani tana kusa da mai zaɓin ƙira a cikin taken aikin. Yana sarrafa yawan dalilan da ƙirar ke yi kafin amsawa.

- **A kashe:** babu tunani. Mafi sauri, amma mafi ƙarancin hankali.
- **Mai sauri:** ɗan tunani, don ƙananan ƙayyadaddun gyare-gyare.
- **Ma'auni:** madaidaicin tunani da tsayawa ta tsakiya. Wannan shi ne madaidaicin tsoho don aiki na gaske.
- **Zurfi:** mafi girman dalili. A hankali kuma mafi tsada.
- **Na baya:** jinkirta zuwa ga mai watsa shiri `settings.json`; idan bai ce komai ba, DeepCode ya koma Balanced.

Ajiye madaidaicin akan **Daidaitacce** don yawancin ayyuka. Yana ba da sakamako mai kyau ba tare da biyan kuɗi mafi hankali ba, dalili mafi tsada akan kowace buƙata. Yi amfani da **Zurfafa** kawai don matsalolin gaske masu wahala, da **Kashe** ko **Mai sauri** na kanana, iya gyarawa.

## Gudanar da aiki

1. Zaɓi aikin.
2. Latsa **Gudu**.
3. Idan hoton ya ɓace, Deepsand ya fara gina shi kuma yana nuna kayan aikin ginin a cikin Ayyukan Ayyuka.
4. The DeepCode CLI yana farawa a cikin akwati kuma ya bayyana a cikin tasha.

Tsayawa akwatin yashi yana ƙare kwandon. Farawa kuma yana dawo da zaman DeepCode baya lokacin da akwai. **Saituna → Gaba ɗaya → Halayyar → Ci gaba da ayyuka akan ƙaddamarwa** (kashe ta tsohuwa) na iya fara ayyukan da ke gudana lokacin Deepsand rufe, yayin da **Ci gaba ta atomatik a farawa** (akan tsohuwa) yana aika `/continue` lokacin da tattaunawar da aka ci gaba ke da aikin da ba a gama ba. Ba a ci gaba da aikin da aka kammala ba; kowane aikin zai iya ƙetare saitin ci gaba ta atomatik a cikin **Izini → Lokacin ƙaddamarwa**.

## Amfani da tashar DeepCode

Shafin **Tasha** shine zaman DeepCode CLI live. Buga buƙatun kuma latsa **Shiga**, ko amfani da slash umarni don sarrafa zaman. `/new` fara sabon hira, `/resume` ya ci gaba a baya, `/model` yana canza samfurin, kuma `/` yana buɗe menu na umarni. Maɓallin **Agent / Shell** sama da tasha na iya buɗe `bash` na al'ada a cikin akwatin yashi ɗaya ba tare da katse wakilin ba.

`Shift+Enter` ko `Ctrl+J` suna ƙara hutun layi. `Ctrl+C` ya kwafi zaɓin, yayin da `Ctrl+T` ke katse juyawa da gudu. Danna `Ctrl+F` don bincika tashar, `Ctrl+Delete` ko `Ctrl+Backspace` don share kalma, da `Up`/`Down` don bincika tarihi ba tare da rasa daftarin da ba a aika ba. Jawo fayiloli ko manyan fayiloli zuwa tashar tashar ko liƙa hoton allo kuma Deepsand ya saka muku hanyar akwatin yashi; babban fayil da aka sauke za a iya ba da ko kwafi a maimakon haka, kuma manyan fayiloli suna tambaya kafin kwafi.

Karanta [Amfani da tashar DeepCode](./deepcode-terminal) don manyan umarni, gajerun hanyoyin madannai da matakan dawowa.

Shafin **Ayyuka** yana ba ku damar yin layi ga wakili, haɗa fayiloli ko manyan fayiloli kuma zaɓi aika atomatik. Lokacin da hoto ya gama aiki, Deepsand na iya nuna maɓallan da aka sarrafa **Alama kammala aikin** da **Alama aikin bai cika ba**; Mataimakin ba zai iya canza tambarin su ko launukansa ba. Aiki na iya buƙatar amincewar hoto kowane ɗawainiya ko ta **Saituna → Wakili → Kammala ayyuka**. Shafin **Wakilai** yana nuna babban wakili da duk wani kayan aikin da yake gudanarwa, waɗanda ke raba akwatin yashi iri ɗaya. Duba [Fasalolin Desktop](./desktop#tasks-and-completion-approval) don jerin gwanon ɗawainiya da kwararar bita.

## Amsa buƙatun izini

Lokacin DeepCode yana buƙatar kundin adireshi, hanyar sadarwa, kayan aiki ko wani kayan aiki, Deepsand yana dakatar da akwatin yashi kuma yana nuna buƙatar.

- **Bada damar shiga** yana ba da damar buƙatar kuma ci gaba da zama.
- **Ba yanzu** ya ƙi wannan lokacin; samfurin na iya sake tambaya daga baya.
- **Kar a sake tambaya** ya ki, da kuma Deepsand sannan ya ƙi wannan hanyar (da duk abin da ke ƙarƙashinsa) ko kuma mai masaukin (da subdomains) kanta, ba kawai a cikin kalmomi ba. Ana jera kowane shinge a cikin Izini, inda zaku iya sake ɗaga shi.
- Tallafin kundin adireshi yana sake ƙirƙirar akwati tare da sabon dutsen da aka makala.

Samfonnin mataimaka suna amfani da ra'ayi iri ɗaya: tambayoyi ne a gare ku, ba tallafin izini ba, kuma akwatin yashi yana tsayawa yayin buɗewa. Bayan mintuna biyar shuru jerin ayyukan suna nuna **zaman banza**; bugawa a cikin tashar ya dawo da shi. Bayan mintuna talatin na shuru tare da kowane akwatin sandbox mara amfani, Docker Desktop na iya nunawa **Docker barci**; Gudu ko **Fara Docker Desktop** ya farka.

Idan buƙatu ko samfoti ba a buɗe ba lokacin da zaman ya tsaya ko app ɗin ya rufe, Deepsand ya dawo da shi a Gudu na gaba kuma ya ba da amsar ku a cikin tattaunawar da aka ci gaba. Ana ƙaddamar da amsar da aka yi layi da zarar CLI ba ta aiki, kuma shigar da aka buga yana jira har sai ya ƙare.

Karanta [Yadda akwatin yashi ke aiki](./security) kafin bada damar yin amfani da kundin adireshi wanda ya ƙunshi fayiloli masu mahimmanci.

## Maida shi naku

Bude **Saituna** don daidaita ƙa'idar ba tare da canza abin da akwatin yashi zai iya kaiwa ba:

- **Jigo** ya zaɓi ɗayan jigogi bakwai - Tsakar dare (tsoho), Candy Dusk, Hasken rana, Frutiger Aero, Faɗuwar rana Ember, T-Rex Runner ko Vaporwave Faɗuwar rana - kuma yana sarrafa saurin raye-raye da motsin jigo.
- **Tasirin sauti** an kashe ta tsohuwa. Kunna shi don zaɓar sautunan kowane lokaci da juzu'i, loda audio custom, kuma iyakance sauti zuwa lokacin da ba ku da maɓalli, lokacin taga bata maida hankali ba. ko duka biyun.
- **Wakili → Kammala aiki** yana saita ko ayyuka na iya ƙarewa shiru ko buƙatar izinin hoto ta tsohuwa; kowane ɗawainiya na iya soke shi a cikin Tasks tab.

## Inda za a sami abubuwa

| Yanki | Abin da yake nunawa |
| --- | --- |
| Tashar | Zaman DeepCode live a cikin akwatin yashi. |
| Wakilai | Itacen wakili da rubuce-rubucen karantawa kawai don babban wakili da masu sa hannun sa; mayar da hankali a raba tasha. |
| Ayyuka | Jerin ayyuka na aikin, haɗe-haɗe, shawarwarin biyo baya da amincewar kammalawa. |
| Izini | Kundin adireshi da aka raba, jerin izinin hanyar sadarwa da hanyar duba. |
| Kayan aiki | Kayan aikin da aka toya a cikin hoton aikin, Ƙarfafan Rukuni, Harsuna, Manajan Kunshin, Abubuwan Utilities, Injiniyan Baya. Kowane kayan aiki na iya zama **Tsohuwar**, **An kunna** ko **An kashe**; **Tsohuwar** yana bin abubuwan da kuka saba na duniya sannan kuma Deepsand's app Predefinition. Kayan aikin kasida suna kashe ta tsohuwa, nunin hoto yana kunne, kuma canza kayan aiki yana sake gina hoton. |
| Sirri | Ƙimar rufaffiyar allura azaman masu canjin yanayi a farkon. |
| Ayyuka | Madaidaicin muhawara `docker run`, log log da katange yunƙurin egress. |

## Matakai na gaba

- [Yadda akwatin yashi ke aiki](./security)
- [Tambayoyin da ake yawan yi](./faq)
