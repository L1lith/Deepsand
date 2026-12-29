---
title: Tambayoyin da ake yawan yi
description: Takaitattun amsoshi game da ayyuka, izini, bayanai da sabuntawa.
outline: false
aside: false
---

# Tambayoyin da ake yawan yi

Zaɓi nau'in don buɗe shi. Ana iya sake rufe kowane sashe.

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title"> Sirrin, fayiloli, da data</span>
<span class="faq-topic-copy">Abin da akwatin yashi ke iya gani, inda hirarku take, kuma menene tallafin ya canza.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Model, makulli, da sirri </span>
<span class="faq-topic-copy">Zabar abin ƙira, kasa biya, kokarin tunani, da kiyaye takaddun shaida daga buƙatun samfuri.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Gudun ayyukan da Docker</span>
<span class="faq-topic-copy">Docker farfadowa, offline amfani, kuma me yasa akwatin sandbox ko Docker Desktop ke bacci.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">Bincike da izini</span>
<span class="faq-topic-copy">Sabuntawa na mataimakin, siffofin tambaya, da buƙatun da ke riƙe akwatin yashi har yanzu.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal da barin </span>
<span class="faq-topic-copy">Newline, kwafa da katsewa, abubuwan da aka makala, da barin ba tare da boyayyen tsari ba.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title"> Sabuntawa, kayan aiki, da tsaro </span>
<span class="faq-topic-copy"> Ana sabunta app, ta amfani da layin umarni, da kuma bayar da rahoton matsalar tsaro bisa hakki.</span>
</a>
<a class="faq-topic" href="#tasks-agents-and-appearance">
<span class="faq-topic-number">07</span>
<span class="faq-topic-title">Tasks, wakilai, da kuma bayyanar </span>
<span class="faq-topic-copy">Aikin layi, bitar kammalawar mai masaukin baki, subagents, jigogi da tasirin sauti.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">Kerri, fayiloli, da data</h2>@</summary>
<div class="faq-category-body">

### Shin DeepCode yana ganin kundin adireshi na gida?

A'a. Akwatin yashi yana ganin kundin tsarin aiki a `/workspace` da kundayen adireshi da kuka bayar a sarari. Sauran tsarin fayil ɗin rundunar ba a hawa ba.

### Me zai faru idan na amince da buƙatun shugabanci?

Deepsand yana ƙara littafin a matsayin kyauta, yana sake ƙirƙira akwati tare da sabon dutsen da aka makala, kuma ya ci gaba da zama DeepCode. Akwatin yashi mai gudana ba zai iya samun dutsen ɗaure ba tare da an sake ƙirƙira shi ba.

### A ina ake ajiye hirara?

Tarihin tattaunawa, zama, haɗe-haɗe da ƙwarewar da aka ƙirƙira suna rayuwa a cikin kowane aikin Docker girma. Babban fayil ɗin aikin akan faifai ya ƙunshi lambar ku da fayilolinku kawai.

Cire aiki daga Deepsand baya share wannan ƙarar. Shafa bayanan aikin DeepCode yana cire ƙarar amma yana barin babban fayil ɗin aikin ba a taɓa shi ba.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Samfura, makulli, da sirrin </h2></summary>
<div class="faq-category-body">

### Ina ake adana maɓallan API da sirri?

Ana rufaffen sirri a lokacin hutu tare da maɓalli da ke riƙe da maɓallan tsarin aiki, kuma ana allura a cikin akwatin yashi azaman masu canjin yanayi kawai idan ya fara. Keɓancewar yana nuna sunaye da tsayi, ba koyaushe ana adana ƙimar ba.

Hakanan za'a iya gadon takaddun shaida daga mai masaukin ku DeepCode sanyi. Ba a kwafi su cikin babban fayil ɗin aikin.

### Ana aika asirin zuwa samfurin?

Sanannun sirrin aikin da ƙirar API maɓalli ana maye gurbinsu da `[SECRET REDACTED]` a cikin tsarin buƙatar samfurin kafin ya bar akwatin yashi. Fayilolin rubutu waɗanda Deepsand kwafin su ana gyara su ta hanya ɗaya. Wannan yana kama haɗari na gama gari inda wakilin ke amsa alama ko haɗa fayil `.env`, amma ba garanti ba ne: chanja ko gajerun dabi'u, binary ko matsa fayiloli, kuma buƙatun da ba su wuce ta hanyar abokin ciniki na ƙirar ba har yanzu suna iya shiga. Ana sabunta abun cikin fayil ɗin sarari lokacin da ya shigar da buƙatar samfur; Ba a canza fayil ɗin da ke kan faifai ba, don haka kayan aikin gida har yanzu suna iya amfani da shi.

### Shin kowane aikin zai iya amfani da samfurin daban?

Ee. Aiki na iya gaji daidaitawar mai masaukin baki ko ƙetare samfurin, URL tushe da takaddun shaida a cikin saitunan sa. Hakanan mai zaɓin taken yana iya zaɓar samfuri don aikin; **Tsara zuwa Config** yana nufin aikin baya saka ɗaya.

### Wane samfurin zan yi amfani da shi don rage farashi?

Yi amfani da samfurin walƙiya don yawancin ayyuka. Deepsand ba daidai ba zuwa `deepseek-v4-flash`, wanda shine mafi arha zaɓi don coding yau da kullun, bayani da gyarawa. Ajiye `deepseek-v4-pro` don aiki inda walƙiya ke fafutuka a fili ko kuna buƙatar ƙarin ƙarfinsa, saboda ƙirar ƙirar tana da ƙarin kuɗi don aiki.

Canja samfuri daga kan aikin ko tare da `/model` a cikin DeepCode tasha. Idan kuna ƙoƙarin Deepsand a karon farko, fara da walƙiya kuma matsa zuwa pro kawai lokacin da kuke da aikin da ke buƙatar sa.

### Menene alamar farashi mafi girma a cikin taken?

Lokacin da aikin yayi amfani da DeepSeek na kansa API ƙarshen (`api.deepseek.com`), taken yana nuna **Farashin hauhawar farashin DeepSeek** yayin taga kololuwar DeepSeek da **DeepSeek kashe kololuwa** in ba haka ba. Manyan tagogi sune 01:00 – 04:00 UTC da 06:00 – 10:00 UTC a ranakun mako; karshen mako da hutun jama'a na kasar Sin ba su da kololuwa, ko da yake ba a bin kalandar hutu ta kasar Sin. Ayyukan da ke amfani da URL tushe na wani mai bada ba sa nuna alamar.

Tsaya akan alamar don jadawalin sa'o'i na rana-da-rana a yankin lokaci na gida, ko danna don saka shi. Lokutan suna amfani da fom na awa 12 na AM/PM, ana nuna mintuna ne kawai lokacin da ba sifili ba, kuma alama mai haske akan layin yau yana nuna lokacin yanzu. Duba [Fasalolin Desktop](./desktop#deepseek-pricing-indicator).

### Menene ma'aunin tunani yake yi?

Madogarar tunani tana kusa da mai zaɓin ƙira a cikin taken aikin. Yana sarrafa yawan dalilan da ƙirar ke yi kafin ya ba da amsa.

| Tsaya | Abin da ake nufi |
| --- | --- |
| **Kashe** | Kar ka yi tunani kafin ka ba da amsa. Mafi sauri, amma mafi ƙarancin hankali. |
| **Mai sauri** | Tunani kaɗan, don ƙananan ƙayyadaddun gyare-gyare. |
| **Daidaitacce** | Matsakaicin tunani. Tsayawa ta tsakiya da madaidaicin ma'ana don aikin gaske. |
| **Zurfafa** | Yi tunani sosai kamar yadda samfurin zai iya. A hankali kuma mafi tsada. |
| **Tsohuwar** | Tsaya zuwa ga mai watsa shiri `settings.json`; idan bai ce komai ba, DeepCode ya koma Balanced. |

Ajiye madaidaicin akan **Daidaitacce** don yawancin ayyuka. Yana da saitin tsakiya, kuma yana ba da sakamako mai kyau ba tare da biyan kuɗi mafi hankali ba, mafi tsada dalili akan kowace bukata. Matsa zuwa **Zurfafa** kawai don matsaloli masu wahala na gaske, kuma amfani **Kashe** ko **Mai sauri** don ƙarami, iya gyarawa.

### Shin Deepsand kawai yana aiki tare da DeepSeek?

A'a. DeepSeek shine tsoho saboda shine samfurin kuma ƙarshen Deepsand jiragen ruwa tare da, amma Deepsand yana saita DeepCode CLI tare da sunan samfurin, tushe URL da API key. Kuna iya nuna shi ga wani mai badawa wanda ke fallasa wani API da CLI iya kira, yawanci madaidaicin buɗaɗɗen ƙarshen ƙarshen.

Saita tushen URL na mai badawa da samfurin a **Saituna → Takardun shaida**, ko a cikin takardun shaidar aikin, kuma adana maɓallin API mai badawa a wuri guda. Dole ne manufar hanyar sadarwa ta sandbox kuma ta ba da damar ƙarshen mai samarwa.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Gudun ayyukan da Docker</h2></summary>
<div class="faq-category-body">

### Idan Docker Desktop baya gudu ko ya daina amsawa?

Deepsand ba zai iya fara akwatin yashi ba tare da Docker inji. Idan Docker Desktop an tsaya, danna **Gudu** ya fara shi yana jiran injin; ma'aunin matsayi ya ce yana farawa maimakon neman ku fara damon da kanku. Deepsand sake dubawa lokacin da taga ta dawo da hankali.

Wani lokaci Docker Desktop har yanzu yana gudana amma injinsa ya daina amsawa. Sake kunna Deepsand baya gyara hakan; Docker Desktop ita kanta tana buƙatar sake kunnawa.

Docker kuma zai iya amsa jirgin da yake sarrafa shi (`version`, `ps`, `create`) yayin da layin raba fayil ɗin sa ya daina yin hidimar `docker cp` kira a baya Deepsand's mount binciken. Binciken yana jira daƙiƙa 15 sannan ya ba da rahoton lokacin aiki na ganga ba ya amsawa maimakon zargin littafin. Deepsand yana kiyaye tsaftace ganga daga aiki yayin da farawa ke gudana, don haka cire babban akwati ba zai iya tseren binciken ba kuma ya yanke Layer iri ɗaya.

- **Yi amfani da sarrafa in-app lokacin da ya bayyana.** Idan Deepsand ganowa Docker Desktop, yana nuna **Sake kunna Docker Desktop…** a cikin matsayi ko faɗakarwa. Wannan ikon yana sake kunna injin Docker, gami da tsarin WSL da yake amfani da shi akan Windows, kuma yana jira har sai kwantena zai iya sake farawa.
- **Windows:** dama-danna Docker whale a cikin wurin sanarwa kuma zaɓi **Sake kunnawa**. Idan wannan zaɓi ya ɓace, bude Docker Desktop, zaɓi **Shirya matsala**, sai **Sake kunna Docker Desktop**.
- **macOS:** danna Docker whale a cikin mashaya menu kuma zaɓi **Sake kunnawa**.
- **Linux:** bude Docker Desktop menu, zabi **Shirya matsala**, sai **Sake kunna Docker Desktop**. Idan kuna amfani da Docker Engine maimakon Docker Desktop, ya sake fara hidimarsa, misali `sudo systemctl restart docker`.

Sake kunnawa Docker Desktop yana ƙare kowane akwati akan injin, gami da kwantena marasa alaƙa da Deepsand. Deepsand yana ba da sake kunnawa amma baya yin ta ta atomatik. Duba [Takardun matsala Docker](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) don takamaiman menu na dandamali.

Na Windows, Docker Desktop yana buƙatar Windows 10 22H2 (gina 19044) ko kuma sabo. Idan Deepsand yayi gargadin cewa wannan ginin ba shi da tallafi ko kuma mai masaukin yana da tarihin rufewar ba zato ba tsammani, wannan matsala ce mai masaukin baki maimakon gazawar aikin; `deepsandctl doctor` yana buga ginin Windows, bayanan rufe ba zato ba tsammani da bugcheck na ƙarshe. Gargadin baya toshe farawa kuma ana iya kashe shi a **Saituna → Gaba ɗaya → Halayyar**.

### Ta yaya zan sa ayyuka su dawo idan Deepsand ya buɗe?

Sauyawa biyu a cikin **Saituna → Gaba ɗaya → Halayyar** farawa sarrafawa:

- **Ci gaba da ayyukan yayin ƙaddamarwa** (kashe ta tsohuwa) yana farawa ayyukan da ke gudana lokacin da Deepsand aka rufe. Canjin kowane aikin **A kan ƙaddamarwa** a cikin **Izini** yana farawa waccan aikin ne kawai.
- **Ci gaba ta atomatik a farawa** (a kan ta tsohuwa) yana aika `/continue` lokacin da kowane farawa ya dawo da tattaunawar da ta gabata tare da `--last`, don haka aikin da ba a gama ba zai iya ɗauka ba tare da gaggawa ba.

Kafin aika `/continue`, Deepsand yana karanta DeepCode yanayin zaman kansa daga ƙarar aikin. Yana ci gaba da juyowar da ba a gama ba (`processing`, `pending` ko `failed`). An bar aikin `completed` shi kaɗai, `interrupted` ya rubuta tasha da gangan, da zaman jiran amsar ku (`waiting_for_user`, `ask_permission`, `permission_denied`) ba a ba shi jujjuyawar roba ba. Hakanan ana tsallake shi lokacin da ba a yi magana da farko ba, lokacin da ka tsayar da gudu na ƙarshe da kanka (`Ctrl+T`, `Esc`, **Tsaya**, ko **Kashe aikin wakili**), lokacin da aka riga aka yi jerin gwano da mayar da martani, lokacin da zaman yake zaune akan saurin GUI da aka dawo dashi, ko lokacin da izini ko samfoti bugu ke jiran amsar ku. Deepsand yana jira har sai an ci gaba CLI ya loda shigar da sauri kafin aika `/continue` ko amsa jerin gwano, kuma yana riƙe shigarwar da aka buga har sai wannan ƙaddamarwar ta ƙare. Kowane aikin zai iya ƙetare saitin ci gaba ta atomatik a cikin **Izini → Lokacin ƙaddamarwa** (**Yi amfani da saitin duniya**, **Koyaushe ci gaba** ko **Kar a ci gaba da atomatik**. Ci gaba ta atomatik yana farawa akwatunan yashi kuma yana iya kashe alamun ƙira, don haka ana iya kashe saitin duniya.

### Zan iya amfani da Deepsand ba tare da shiga intanet ba?

Samfurin yana buƙatar ƙarshen ƙarshensa. Tare da yanayin hanyar sadarwa `none`, kawai wannan ƙarshen ƙarshen ana iya kaiwa ta hanyar Deepsand wakili. Shigar da fakitin da sauran damar hanyar sadarwa ba za su gaza ba sai dai idan kun ƙyale rundunonin da suke buƙata.

### Me yasa akwatin yashi ya tsaya ko Docker Desktop yayi barci?

Bayan mintuna biyar shiru Deepsand yana dakatar da akwatin sandbox don ajiye CPU. Bayan mintuna talatin na shiru, lokacin da kowane akwatin yashi ya riga ya tsaya, yana tsayawa Docker Desktop don 'yantar da ƙwaƙwalwar VM. Yin hulɗa tare da bugu yana ƙidaya azaman aiki, don haka karantawa ko cika ɗaya baya haifar da mai ƙidayar lokaci. Jerin aikin yana nuna **zaman banza** ko **gudanar**, kuma matsayin Docker yana nuna **Docker barci** tare da maɓallin Fara; Gudu na gaba yana tada shi kai tsaye.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary>@<h2 class="faq-category-title">Bincike da izini</h2></summary>
<div class="faq-category-body">

### Menene samfotin HTML da nunin hoto?

Sun bar mataimaki ya nuna wani abu a cikin Deepsand taga maimakon kwatanta shi kawai a cikin tashar: ba'a a tsaye shafi, screenshot, tsarin, ko carousel na hotuna. Nunin hoto yana kunne ta tsohuwa; Ana kashe samfotin HTML ta tsohuwa. Kowannensu yana da amsoshi guda uku a **Kayan aiki → Agent dubawa**: **Tsohuwar**, **An kunna** da **An kashe**. **Tsohuwar** yana bin tsohowar al'ada ta duniya a cikin **Saituna → Wakili → Sabbin gazawar aikin**, sannan Deepsand's ginannen tsoho, kuma aikin **An kunna** ko **An kashe** zabin yayi nasara.

Ana tsabtace samfotin HTML akan mai watsa shiri, baya gudanar da JavaScript, kuma baya iya loda shafuka masu nisa ko fayiloli daga kwamfutarka. Duban hoto yana karɓar PNG, JPEG, GIF da WebP daga aikin ko babban fayil ɗin da aka raba. Carousel na iya ɗaukar hotuna har 12, ana iya lilo da kibau, dige ko maɓallan kibiya.

Don sarrafa samfoti na yau da kullun, mataimaki na iya ƙara maɓalli, filayen rubutu, filayen hoto da filayen fayil, kuma kowane irin samfoti na iya ɗaukar gajeriyar hanyar tambaya: sharhi na zaɓi ɗaya ko jerin tambayoyin da aka gabatar tare. Ba na zaɓi ba ne, kuma tambarin su shine nasa kalmomin mataimaki. Banda shi ne nazarin aikin hoto: Deepsand yana mayar da nasa kafaffen maɓallan **Alama kammala aikin** da **Alama aikin bai cika ba**, kuma mataimakin yana ba da id ɗin ɗawainiya kawai. Filayen hoto da fayil suna karɓar ɗan zaɓin ɗan ƙasa ko digo; babban fayil da aka sauke za a iya ba da damar karantawa ko karantawa/rubutu, ko kwafi cikin babban fayil mai shigowa na wucin gadi. Amsar samfoti ba izini ba ce: ba ta taɓa ba da babban fayil, wurin cibiyar sadarwa ko sirri. Yi amfani da **…** menu don ƙare aikin wakili na yanzu ko toshe damar nuni don aikin; toshewa shine ƙarshe har sai kun kunna shi a cikin Kayan aiki. Duba [Fasalolin Desktop](./desktop) don cikakken kwarara.

### Me yasa maɓallai a cikin samfotin HTML ba sa yin komai?

Sun kasance wani ɓangare na shafi na tsaye, ba masu sarrafawa ba. An kashe JavaScript da gangan, don haka wakili ba zai iya gudanar da lamba a Deepsand ta taga mai gata ba. Idan mataimaki na son zabi, dole ne ya ƙara maɓallai waɗanda aka yi amfani da su, filayen rubutu ko takardar tambaya a ƙasan samfoti; waɗancan ne ma'aikatan da ke aika amsa.

### Me zai faru da buɗaɗɗen samfoti ko neman izini lokacin Deepsand ya rufe?

Deepsand ya caje shi. A Gudu na gaba zai dawo magana ta ƙarshe kuma ta sake buɗe buɗaɗɗen tare da bayanin **An dawo daga zaman farko**. Amsa shi yana ciyar da shawarar komawa cikin waccan tattaunawar da aka dawo; tsohon kayan aikin cikin kwantena ba a sake aiwatar da shi ba, don haka buɗaɗɗen baya buɗewa bayan kun amsa shi. Deepsand yana jira har sai an ci gaba CLI rahoton cewa an shirya shigar da sauri, sannan ya gabatar da amsar da aka yi layi sannan ya sake gwadawa idan aka gama gabatar da farko, don haka aikin ba a rasa ba tare da dakatarwar tsari. Ana gudanar da shigarwar da aka buga yayin ƙaddamarwa kuma ana isar da shi daga baya. Amsar da aka dawo da ita ba ta bin ta atomatik `/continue`; amsar ta riga ta ci gaba.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Terminal kuma barin </h2></summary>
<div class="faq-category-body">

### Ta yaya zan ƙara sabon layi zuwa faɗakarwa?

Danna `Shift+Enter` ko `Ctrl+J` inda kuke son hutu. `Enter` kadai ke aika sakon. Ana shigar da rubutun layukan da aka liƙa tare da tsinkewar layinsa ba tare da aika layi ɗaya lokaci ɗaya ba.

### Me Ctrl+C ke yi yanzu?

Yana kwafin zaɓin tasha. Ba tare da zaɓe ba ya yin komai, kuma ba ya katsewa. Yi amfani da `Ctrl+T` don katse juyawa ko umarni da ke gudana; `Esc` kuma yana katse jujjuyawar ƙirar yanzu. `Ctrl+Shift+C` wata gajeriyar hanya ce ta kwafi.

Katse juyi yana kuma janye duk wani buƙatun izini ko samfoti da aka jira a kunna, don haka buɗaɗɗen baya wuce tattaunawar da ta nemi ta.

### Ta yaya zan bincika tashar?

Latsa `Ctrl+F`. Wurin nema yana buɗewa akan tashar tashar kuma yana ɗaukar mayar da hankali kan maɓalli; Buga yana haskaka kowane wasa a cikin gungurawa kuma yana nuna matsayi na yanzu da jimlar. `Enter` ya koma wasa na gaba, `Shift+Enter` zuwa na baya, kuma `Esc` ya rufe mashaya kuma ya mayar da hankali ga inda yake a da. Bude ko rufe mashaya baya canza girman tashar.

`Ctrl+Delete` da `Ctrl+Backspace` sun goge kalma ta gaba ko ta baya a cikin saƙon kuma cikin amsoshin tambayoyin rubutu kyauta. Idan ka danna `Up` don bincika tarihin gaggawa sannan `Down` baya bayan sabuwar shigarwa, duk wani daftarin da ba a aika ba da kuke bugawa an dawo dashi.

### Zan iya amfani da harsashi na al'ada?

Ee. Sama da tashar, canza daga **Wakili** zuwa **Shell**. Yanayin Shell yana buɗe `bash -l` azaman mai amfani da akwatin sandbox a cikin akwati guda ɗaya mai gudana, tare da aikin a `/workspace` da kuma tallafi iri ɗaya. Yana da amfani don bincika fayiloli ko gudanar da umarni ba tare da tambayar ƙirar ba. Wakilin yana kiyaye nasa tsari da tattaunawa, kuma juyawa baya yana gyara tashar maimakon barin ta babu komai. Har yanzu harsashi yana cikin tushen karantawa kawai da iyakar izini, don haka ba zai iya shigar da fakiti ko isa ga wani abu da kwandon bai riga ya samu ba.

### Ta yaya zan haɗa hoton allo ko fayil?

Jawo ɗaya ko fiye fayiloli ko manyan fayiloli zuwa tashar tashar, ko liƙa hoton allo ko fayil tare da `Ctrl+V`. Deepsand yana shigar da hanyar akwatin sandbox cikin hanzari azaman rubutu; duba shi kuma danna `Enter` don aikawa. Fayil ɗin da ke cikin aikin ko babban fayil ɗin da aka ba shi ana nusar da shi inda akwatin yashi ya riga ya gan shi. Ana kwafin ƙaramin fayil daga ko'ina zuwa cikin babban fayil mai shigowa na ephemeral bayan kun tabbatar, kuma zabin **Kar ku sake gargadeni** yana cikin **Saituna → Gaba ɗaya → Halayyar**. Babban fayil da aka sauke yana buɗe zaɓi tsakanin tallafin karatu, tallafin karantawa/rubutu, kwafa a ciki, ko sokewa; sokewa yana barin rubutun gaggawa a wurin.

Fayilolin da suka fi girma MiB 64 suna zuwa babban fayil ɗin haɗe-haɗe masu goyon bayan faifai na sandbox a cikin juriyar juriyar sa maimakon RAM mai goyan baya `/tmp`. Fayilolin 128 MiB ko mafi girma suna nuna girman su kuma nemi tabbaci kafin kwafi; Magana iri ɗaya tana ɗaukar tambayar aikin waje lokacin da duka biyun suka yi aiki. Fayilolin da aka liƙa ko zaɓaɓɓu an rufe su akan 25 MB. An riga an ga babban fayil ɗin da aka sanya a cikin babban fayil ɗin aikin a `/workspace` kuma baya buƙatar kwafi kwata-kwata.

### Ta yaya zan bar Deepsand gaba daya?

Yi amfani da maɓallin wuta a kasan mashin labarun hagu kuma zaɓi **Bar zuwa Desktop**. Yana cire alamar tire, yana rufe taga kuma yana dakatar da akwatunan yashi, ko da an kunna **kusa da tire**. Menu iri ɗaya yana da **Rage girman zuwa Tray** da aikin Docker wanda zai fara ko sake farawa Docker Desktop. Barin kuma barin Docker Desktop ta tsohuwa, bayan an dakatar da akwatunan yashi kuma kawai lokacin da babu wani akwati da ke gudana, don haka VM baya zama mazaunin; **Saituna → Gaba ɗaya → Rufewa → Bar Docker Desktop lokacin da Deepsand ya daina** yana kashe shi. Tire ɗin **Tsaya kuma dakatar da akwatunan yashi** yana bin ka'ida ɗaya. Maɓallin rufewa na al'ada yana bin **Saituna → Gaba ɗaya → Rufewa** maimakon.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">updates, kayan aiki, da tsaro </h2>@</summary>
<div class="faq-category-body">

### Ta yaya zan sabunta Deepsand?

Bude **Saituna**, sai **Sabuntawa**, kuma duba sabon sigar. Sakin yana gina sabbin abubuwan da aka sanya hannu a zazzage kuma sake kunna app bayan shigar da ɗaya. Shigar da sabuntawa yana dakatar da gudanar da akwatunan yashi.

### Akwai layin umarni?

Ee. `deepsandctl` yana bada umarni marasa kai kamar `doctor`, `plan`, `run`, `watch`, `requests` da `network`. Aikace-aikacen tebur da CLI suna raba lambar manufofin iri ɗaya a cikin `deepsand-core`.

### Ta yaya zan bayar da rahoton batun tsaro?

Kar a bude batun jama'a don matsalar tsaro. Tuntuɓi masu kula a keɓance ta tashar bayar da rahoton tsaro na ma'ajiyar kuma haɗa da cikakkun bayanai don sake haifar da matsalar.

</div>
</details>

<details id="tasks-agents-and-appearance" class="faq-category">
<summary><h2 class="faq-category-title">Ayyuka, wakilai, da kuma bayyanar </h2></summary>
<div class="faq-category-body">

### Ta yaya zan yi layi na ayyuka ga wakili?

Bude shafin **Ayyuka**, rubuta ɗawainiya a cikin mawaƙi kuma zaɓi **Aika ta atomatik** idan wakili zai fara shi da zaran ya yi sauri. Kuna iya haɗa fayiloli ko manyan fayiloli, gyara ko sake tsara ayyuka, amsa tambayar wakili, da karɓa ko korar ayyukan da aka ba da shawarar. Jerin layi shine bayanai don wakili, ba izini ba: babu wani abu a cikin ɗawainiya da zai iya faɗaɗa abin da akwatin yashi zai iya kaiwa. Duba [Ayyuka da amincewar kammalawa](./desktop#tasks-and-completion-approval).

### Menene maɓallan duba ɗawainiya da amincewar hoto?

Lokacin da hoto ya gama aiki mai aiki, Deepsand na iya nuna nasa kafaffen **Alama kammala aikin** da **Alama aikin bai cika ba** maɓallan da ke ƙasan hoton. Takaddun su da kuma salon kore/ja Deepsand ne ke sarrafa su, ba mataimaki ba, wanda ke ba da id ɗin ɗawainiya kawai. Cikakkun alamun aikin da aka yi; bai cika ba yana buɗewa kuma yana toshe kayan aikin `deepsand_task_complete` mataimaki na wannan aikin har sai kun amince da sake dubawa na gaba.

Zaɓi **Saituna → Wakili → Kammala ayyuka** don sanya **Bada izinin kammala shiru** (tsoho) ko **Bukatar amincewar hoto** tsohowar duniya. Kowane ɗawainiya na iya soke shi da mai zaɓensa **Kammalawa**. Danna-bita-bita ba kyauta ba ce; kawai yana sabunta lissafin ɗawainiya.

### Menene shafin Agents?

Yana nuna babban DeepCode wakili da subagents da yake gudanar a cikin guda CLI tsari. Bishiyar tana lissafin matsayi da amfani da alamar, kuma zaku iya buɗe rubutattun rubutu-kawai don wakilai da yawa. Zaɓin wakili yana mai da hankali kan tashar da aka raba akan wancan zaman; ba ya fara wakili na biyu. Masu ba da izini sun gaji akwatin sandbox guda ɗaya da izini kuma ba za su iya ba da ƙarin damar shiga ba.

### Ta yaya zan canza jigon ko kunna tasirin sauti?

Bude **Saituna → Jigo** don zaɓar Tsakar dare, Candy Dusk, Hasken Rana, Frutiger Aero, Faɗuwar rana, T-Rex Runner ko Faɗuwar Faɗuwar rana. Ana aiwatar da jigogi nan da nan, da **Jigon motsi** ko **Gudun motsin rai** zasu iya rage sautin murya ko cire abubuwan raye-raye na ado. Jigon Vaporwave kuma yana da palette, saurin sararin sama (60-160 BPM) da sarrafa sikanin CRT.

Bude **Saituna → Tasirin Sauti** don kunna sautin faɗakarwa (kashe ta tsohuwa), zaɓi sauti da ƙara kowane taron, loda audio na al'ada har zuwa 8 MB kowane fayil, kuma iyakance sake kunnawa zuwa lokacin da ba ku da madannai, lokacin taga bata maida hankali ba. ko duka biyun. Jigogi da sautuna zaɓin gida ne kuma ba za su taɓa canza akwatin yashi ba.

</div>
</details>

<script setup>
import { onBeforeUnmount, onMounted } from "vue";

function openHashedCategory() {
  const hash = window.location.hash;
  if (!hash) return;
  const target = document.querySelector(hash);
  const category = target?.closest?.("details.faq-category");
  if (category instanceof HTMLDetailsElement) category.open = true;
}

onMounted(() => {
  openHashedCategory();
  window.addEventListener("hashchange", openHashedCategory);
});

onBeforeUnmount(() => {
  window.removeEventListener("hashchange", openHashedCategory);
});
</script>
