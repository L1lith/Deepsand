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
<span class="faq-topic-title"> Sirrin sirri, fayiloli, da bayanai</span>
<span class="faq-topic-copy">Abin da akwatin yashi zai iya gani, inda tattaunawar ku ke rayuwa, da abin da tallafi ke canzawa.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Model, maɓalli, da sirrikan </span>
<span class="faq-topic-copy">Zaban ƙira, biyan kuɗi kaɗan, ƙoƙarin tunani, da kiyaye takaddun shaida daga buƙatun ƙirar.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Running ayyukan da Docker</span>
<span class="faq-topic-copy">Docker dawo da, amfani da layi, da dalilin da yasa akwatin yashi ko Docker Desktop ke yin barci.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
Bayanin <span class="faq-topic-title"> da izini</span>
<span class="faq-topic-copy">Samfotin mataimaki, siffofin tambaya, da buƙatun da ke riƙe da akwatin yashi har yanzu.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal kuma barin </span>
<span class="faq-topic-copy">Sabuwar layi, kwafi da katsewa, haɗe-haɗe, da barin ba tare da ɓoyayyun tsari ba.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title"> Sabuntawa, kayan aiki, da tsaro</span>
<span class="faq-topic-copy"> Ana sabunta ƙa'idar, ta amfani da layin umarni, da ba da rahoton matsalar tsaro cikin haƙiƙa.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title"> Sirrin sirri, fayiloli, da bayanai</h2></summary>
<div class="faq-category-body">

### Shin DeepCode yana ganin kundin adireshi na gida?

A'a. Akwatin yashi yana ganin kundin tsarin aiki a `/workspace` da kundayen adireshi da kuka bayar a sarari. Sauran tsarin fayil ɗin rundunar ba a hawa ba.

### Me zai faru idan na amince da buƙatun shugabanci?

Deepsand yana ƙara kundin adireshi azaman kyauta, yana sake ƙirƙirar akwati tare da sabon dutsen da aka makala, kuma ya ci gaba da zama na DeepCode. Akwatin yashi mai gudana ba zai iya samun dutsen ɗaure ba tare da an sake ƙirƙira shi ba.

### A ina ake ajiye hirara?

Tarihin tattaunawa, zama, haɗe-haɗe da ƙwarewar da aka ƙirƙira suna rayuwa a cikin kowane aikin Docker girma. Babban fayil ɗin aikin akan faifai ya ƙunshi lambar ku da fayilolinku kawai.

Cire aiki daga Deepsand baya share wannan ƙarar. Shafa bayanan DeepCode na aikin yana cire ƙarar amma yana barin babban fayil ɗin aikin ba a taɓa shi ba.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Model, maɓallai, da abubuwan sirri</h2></summary>
<div class="faq-category-body">

### Ina ake adana maɓallai da sirrikan API?

Ana rufaffen sirri yayin hutawa tare da maɓalli da ke riƙe da maɓalli na tsarin aiki, kuma ana allura a cikin akwatin yashi azaman masu canjin yanayi kawai idan ya fara. Keɓancewar yana nuna sunaye da tsayi, ba za a taɓa adana ƙimar ba.

Hakanan za'a iya gadon takaddun shaida daga tsarin DeepCode mai masaukin ku. Ba a kwafi su cikin babban fayil ɗin aikin.

### Ana aika asirin zuwa samfurin?

Sirrin aikin da aka sani da ƙirar API maɓalli ana maye gurbinsu da `[SECRET REDACTED]` a cikin tsarin buƙatar samfurin kafin ya bar akwatin yashi. Fayilolin rubutu waɗanda Deepsand suka kwafa a ciki ana sake gyara su kamar haka. Wannan yana kama haɗarin gama gari inda wakilin ke amsa alama ko haɗa fayil ɗin `.env`, amma ba garanti ba: canzawa ko gajeriyar ƙima, fayilolin binary ko matsa, da buƙatun da ba su wuce ta abokin ciniki na ƙira ba har yanzu suna iya shiga. Ana sabunta abun cikin fayil ɗin sarari lokacin da ya shigar da buƙatar samfur; Fayil ɗin da ke kan faifai ba a canza shi ba, don haka kayan aikin gida har yanzu suna iya amfani da shi.

### Shin kowane aikin zai iya amfani da samfurin daban?

Ee. Aiki na iya gaji daidaitawar mai masaukin baki ko ƙetare samfurin, URL tushe da takaddun shaida a cikin saitunan sa. Hakanan mai zaɓin taken yana iya zaɓar samfuri don aikin; **Tsara zuwa Config** yana nufin aikin baya liƙa ɗaya.

### Wane samfurin zan yi amfani da shi don rage farashi?

Yi amfani da ƙirar walƙiya don yawancin ayyuka. Deepsand ya sabawa `deepseek-v4-flash`, wanda shine mafi arha zaɓi don yin rikodin yau da kullun, bayani da gyarawa. Ajiye `deepseek-v4-pro` don aiki inda walƙiya ke fafitikar fafitika ko kuna buƙatar ƙarin ƙarfinsa, saboda ƙirar ƙirar ƙira don aiki.

Canja samfuri daga kan aikin ko tare da `/model` a cikin tashar DeepCode. Idan kuna ƙoƙarin Deepsand a karon farko, fara da walƙiya kuma kawai matsa zuwa pro lokacin da kuke da aikin da ke buƙatar sa.

### Menene ma'aunin tunani yake yi?

Madogarar tunani tana kusa da mai zaɓin ƙira a cikin taken aikin. Yana sarrafa yawan dalilan da ƙirar ke yi kafin ya ba da amsa.

| Tsaya | Abin da ake nufi |
| --- | --- |
| **Kashe** | Kar ka yi tunani kafin ka ba da amsa. Mafi sauri, amma mafi ƙarancin hankali. |
| **Mai sauri** | Tunani kaɗan, don ƙananan ƙayyadaddun gyare-gyare. |
| **Daidaitacce** | Matsakaicin tunani. Tsayawa ta tsakiya da madaidaicin ma'ana don aikin gaske. |
| **Zurfafa** | Yi tunani sosai kamar yadda samfurin zai iya. A hankali kuma mafi tsada. |
| **Default** | Tsaya zuwa ga mai watsa shiri `settings.json`; idan bai ce komai ba, DeepCode ya koma Balanced. |

Ajiye faifai akan **Daidaitacce** don yawancin ayyuka. Yana da saitin tsakiya, kuma yana ba da sakamako mai kyau ba tare da biyan kuɗi mafi hankali ba, mafi tsada dalili akan kowace bukata. Matsar zuwa **Zurfafa** kawai don matsaloli masu wuyar gaske, kuma yi amfani da **Kashe** ko **Mai sauri** don ƙarami, gyare-gyaren tsinkaya.

### Shin Deepsand yana aiki tare da DeepSeek kawai?

A'a. DeepSeek shine tsoho saboda shine samfurin da ƙarshen Deepsand jiragen ruwa tare da, amma Deepsand yana daidaita DeepCode CLI tare da sunan samfurin, URL tushe da maɓallin API. Kuna iya nuna shi zuwa wani mai badawa wanda ke fallasa API wanda CLI zai iya kira, yawanci madaidaicin buɗaɗɗen ƙarshen ƙarshen.

Saita tushen URL na mai badawa da samfurin a cikin **Saituna**, ko a cikin takaddun shaidar aikin, kuma adana maɓallin API na mai badawa a wuri guda. Dole ne manufar hanyar sadarwa ta sandbox kuma ta ba da damar ƙarshen mai samarwa.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Ring ayyukan da Docker</h2></summary>
<div class="faq-category-body">

### Idan Docker Desktop baya gudana ko ya daina amsawa fa?

Deepsand ba zai iya fara akwatin yashi ba tare da injin Docker ba. Idan an tsaya Docker Desktop, danna **Gudu** yana farawa kuma yana jiran injin; faifan matsayi ya ce yana farawa maimakon neman ku fara damon da kanku. Deepsand yana sake duba lokacin da taga ta dawo da hankali.

Wani lokaci Docker Desktop yana aiki amma injinsa ya daina amsawa. Sake kunna Deepsand baya gyara cewa; Docker Desktop kanta yana buƙatar sake kunnawa.

Docker kuma yana iya amsa jirginsa mai sarrafa kansa (`version`, `ps`, `create`) yayin da layin raba fayil ɗin sa ya daina yin hidimar kiran `docker cp` a bayan binciken dutsen Deepsand. Binciken yana jira daƙiƙa 15 sannan ya ba da rahoton lokacin aiki na ganga kamar baya amsawa maimakon zargin littafin. Deepsand yana kiyaye tsabtace kwantena daga aiki yayin farawa yana kan ci gaba, don haka cire babban akwati ba zai iya tseren binciken ba kuma ya yanke Layer iri ɗaya.

- **Yi amfani da sarrafa in-app lokacin da ya bayyana.** Idan Deepsand ya gano Docker Desktop, yana nuna **Sake kunna Docker Desktop…** a cikin matsayi ko faɗakarwa. Wannan ikon yana sake kunna injin Docker, gami da tsarin WSL da yake amfani da shi akan Windows, kuma yana jira har sai akwati ya sake farawa.
- **Windows:** dama-danna Docker whale a cikin sanarwar kuma zaɓi **Sake kunnawa**. Idan wannan zaɓi ya ɓace, buɗe Docker Desktop, zaɓi **Shirya matsala**, sannan **Sake kunna Docker Desktop**.
- **macOS:** danna Docker whale a cikin mashaya menu kuma zaɓi **Sake kunnawa**.
- **Linux:** buɗe menu na Docker Desktop, zaɓi **Shirya matsala**, sannan **Sake kunna Docker Desktop**. Idan kuna amfani da Docker Engine maimakon Docker Desktop, sake kunna sabis ɗin, misali `sudo systemctl restart docker`.

Sake kunna Docker Desktop yana ƙare kowane akwati akan injin, gami da kwantena waɗanda basu da alaƙa da Deepsand. Deepsand yana ba da sake farawa amma baya yin ta ta atomatik. Duba [Takaddun matsala na Docker](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) don takamaiman menu na dandamali.

A kan Windows, Docker Desktop yana buƙatar Windows 10 22H2 (gina 19044) ko sabo. Idan Deepsand yayi kashedin cewa wannan ginin ba shi da tallafi ko kuma mai watsa shiri yana da tarihin rufewar ba zato ba tsammani, wannan matsala ce mai masaukin baki maimakon gazawar aikin; `deepsandctl doctor` yana buga ginin Windows, bayanan rufewar da ba a zata ba da bugcheck na ƙarshe. Gargadin baya toshe farawa kuma ana iya kashe shi a cikin **Saituna → Hali**.

### Ta yaya zan sa ayyuka su dawo lokacin da Deepsand ya buɗe?

Sauyawa biyu a cikin farawa sarrafawa na **Saituna → Hali**:

- **Ci gaba da ayyukan yayin ƙaddamarwa** (kashe ta tsohuwa) yana fara ayyukan da ke gudana lokacin da Deepsand ya rufe. Canjin kowane aikin **A kan ƙaddamarwa** a cikin **Izini** yana farawa waccan aikin kawai.
- **Ci gaba ta atomatik a farawa** (a kunne ta tsohuwa) yana aika `/continue` lokacin da kowane farawa ya dawo da tattaunawar da ta gabata tare da `--last`, don haka jujjuyawar da aka katse ta ɗauka ba tare da gaggawa ba.

Kafin aika `/continue`, Deepsand yana karanta yanayin zaman DeepCode daga girman aikin. Yana ci gaba da juyowar da ba a gama ba (`processing`, `pending`, `interrupted` ko `failed`). Ana barin ɗawainiyar `completed` ita kaɗai, kuma zaman jiran amsar ku (`waiting_for_user`, `ask_permission`, `permission_denied`) ba a ba shi juyi na roba ba. Hakanan ana tsallake shi lokacin da ba a taɓa yin magana ta farko ba, lokacin da aka riga aka yi jerin gwano da aka mayar da martani, ko lokacin da izini ko fitowar samfoti ke jiran amsar ku. Kowane aikin zai iya ƙetare saitin ci gaba da kai tsaye na duniya a cikin **Izini → Lokacin ƙaddamarwa** (**Yi amfani da saitin duniya**, **Koyaushe ci gaba** ko **Kar a ci gaba da atomatik**). Ci gaba ta atomatik yana farawa akwatunan yashi kuma yana iya kashe alamun ƙira, don haka ana iya kashe saitin duniya.

### Zan iya amfani da Deepsand ba tare da shiga intanet ba?

Samfurin yana buƙatar ƙarshen ƙarshensa. Tare da yanayin hanyar sadarwa na `none`, ƙarshen ƙarshen kawai ana iya kaiwa ta hanyar wakili na Deepsand. Shigar da fakitin da sauran damar hanyar sadarwa ba za su gaza ba sai dai idan kun ƙyale rundunonin da suke buƙata.

### Me yasa akwatin yashi ya tsaya ko Docker Desktop yayi barci?

Bayan mintuna biyar shiru Deepsand ya tsayar da akwatin yashi don ajiye CPU. Bayan mintuna talatin na shiru, lokacin da kowane akwatin yashi ya riga ya tsaya, yana dakatar da Docker Desktop don yantar da ƙwaƙwalwar VM. Yin hulɗa tare da bugu yana ƙidaya azaman aiki, don haka karantawa ko cika ɗaya baya haifar da mai ƙidayar lokaci. Jerin aikin yana nuna **zaman banza** ko **gudanar**, kuma matsayin Docker yana nuna **Docker barci** tare da maɓallin Fara; Gudu na gaba yana tada shi kai tsaye.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">Bincike da izini</h2></summary>
<div class="faq-category-body">

### Menene samfotin HTML da nunin hoto?

Sun bar mataimaki ya nuna wani abu a cikin taga Deepsand maimakon kwatanta shi kawai a cikin tashar tashar: madaidaicin shafi na izgili, hoton allo, ginshiƙi, ko carousel na hotuna. Nunin hoto yana kunne ta tsohuwa; An kashe samfotin HTML ta tsohuwa. Kowannensu yana da amsoshi uku a cikin **Kayan aiki → Agent dubawa**: **Default**, **An kunna** da **An kashe**. **Default** yana bin tsohowar al'ada ta duniya a cikin **Saituna → Sabbin gazawar aikin**, sannan Deepsand ta ginanniyar tsoho, kuma zaɓi na **An kunna** ko **An kashe** na aikin yayi nasara.

Ana tsabtace samfotin HTML akan mai watsa shiri, baya gudanar da JavaScript, kuma ba zai iya loda shafuka masu nisa ko fayiloli daga kwamfutarka ba. Duban hoto yana karɓar PNG, JPEG, GIF da WebP daga aikin ko babban fayil ɗin da aka raba. Carousel na iya ɗaukar hotuna har 12, ana iya lilo da kibau, dige ko maɓallan kibiya.

Mataimakin yana iya ƙara maɓalli, filayen rubutu, filayen hoto da filayen fayil, kuma kowane nau'in samfoti na iya ɗaukar gajeriyar hanyar tambaya: sharhi ɗaya na zaɓi ko jerin tambayoyin da aka gabatar tare. Ba na zaɓi ba ne, kuma tambarin su shine kalmomin mataimaki. Filayen hoto da fayil suna karɓar ɗan zaɓin ɗan ƙasa ko digo; babban fayil da aka sauke za a iya ba da damar karantawa ko karantawa/rubutu, ko kwafi cikin babban fayil mai shigowa na wucin gadi. Amsar samfoti ba izini ba ce: ba ta taɓa ba da babban fayil, wurin cibiyar sadarwa ko sirri. Yi amfani da menu na **…** don ƙare aikin wakili na yanzu ko toshe damar nuni don aikin; toshewa shine ƙarshe har sai kun kunna shi a cikin Kayan aiki. Duba [Fasalolin Desktop](./desktop) don cikakken kwarara.

### Me yasa maɓallai a cikin samfotin HTML ba sa yin komai?

Sun kasance wani ɓangare na shafi na tsaye, ba masu sarrafawa ba. An kashe JavaScript da gangan, don haka wakili ba zai iya gudanar da lamba a cikin gatataccen taga Deepsand ba. Idan mataimaki yana son zaɓi, dole ne ya ƙara maɓallai da aka yi amfani da su, filayen rubutu ko fam ɗin tambaya a ƙasan samfoti; waɗancan ne ma'aikatan da ke aika amsa.

### Me zai faru da buɗaɗɗen samfoti ko buƙatar izini lokacin da Deepsand ya rufe?

Deepsand yana adana shi. A Gudu na gaba yana dawo da magana ta ƙarshe kuma ta sake buɗe buɗaɗɗen tare da bayanin **An dawo daga zaman farko**. Amsa shi yana ciyar da shawarar komawa cikin waccan tattaunawar da aka dawo, kuma Deepsand ta gabatar da amsar da aka yi layi da zarar CLI ba ta aiki, don haka ba a rasa aikin ba tare da tsayawar tsari. Ana gudanar da shigarwar da aka buga yayin ƙaddamarwa kuma ana isar da shi daga baya. Amsar da aka dawo da ita ba ta bin `/continue` ta atomatik; amsar ta riga ta ci gaba.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Terminal kuma barin </h2></summary>
<div class="faq-category-body">

### Ta yaya zan ƙara sabon layi zuwa faɗakarwa?

Danna `Shift+Enter` ko `Ctrl+J` inda kake son hutu. `Enter` shi kadai ke aika sakon. Ana shigar da rubutun layukan da aka liƙa tare da tsinkewar layinsa ba tare da aika layi ɗaya lokaci ɗaya ba.

### Me Ctrl+C ke yi yanzu?

Yana kwafin zaɓin tasha. Ba tare da zaɓe ba ya yin komai, kuma ba ya katsewa. Yi amfani da `Ctrl+T` don katse juyawa ko umarni mai gudana; `Esc` kuma yana katse jujjuyawar ƙirar yanzu. `Ctrl+Shift+C` wata gajeriyar hanya ce ta kwafi.

Katse juyi yana kuma janye duk wani buƙatun izini ko samfoti da aka jira a kunne, don haka buɗaɗɗen baya wuce tattaunawar da ta nemi ta.

### Ta yaya zan bincika tashar?

Danna `Ctrl+F`. Wurin nema yana buɗewa akan tashar tashar kuma yana ɗaukar mayar da hankali kan madannai; Buga yana haskaka kowane wasa a cikin gungurawa kuma yana nuna matsayi na yanzu da jimlar. `Enter` yana matsawa zuwa wasa na gaba, `Shift+Enter` zuwa na baya, kuma `Esc` ya rufe mashaya kuma ya mayar da hankali ga inda yake a da. Bude ko rufe mashaya baya canza girman tashar.

`Ctrl+Delete` da `Ctrl+Backspace` suna share kalma ta gaba ko ta baya a cikin hanzari kuma cikin amsoshin tambayoyin rubutu kyauta. Idan ka danna `Up` don bincika tarihin gaggawa sannan kuma `Down` baya wuce sabon shigarwar, duk wani daftarin da ba a aika ba da kake bugawa yana dawowa.

### Zan iya amfani da harsashi na al'ada?

Ee. Sama da tasha, canzawa daga **Wakili** zuwa **Shell**. Yanayin Shell yana buɗe `bash -l` azaman mai amfani da akwatin sandbox a cikin akwati guda ɗaya, tare da aikin a `/workspace` da tallafi iri ɗaya. Yana da amfani don bincika fayiloli ko gudanar da umarni ba tare da tambayar ƙirar ba. Wakilin yana kiyaye nasa tsari da tattaunawa, kuma juyawa baya yana gyara tashar maimakon barin ta babu komai. Har yanzu harsashi yana cikin tushen karantawa kawai da iyakar izini, don haka ba zai iya shigar da fakiti ko isa ga wani abu da kwandon bai riga ya samu ba.

### Ta yaya zan haɗa hoton allo ko fayil?

Jawo ɗaya ko fiye fayiloli ko manyan fayiloli zuwa tashar tashar, ko liƙa hoton allo ko fayil tare da `Ctrl+V`. Deepsand yana shigar da hanyar akwatin sandbox cikin gaggawa azaman rubutu; duba shi kuma danna `Enter` don aikawa. Fayil ɗin da ke cikin aikin ko babban fayil ɗin da aka ba shi ana nusar da shi inda akwatin yashi ya riga ya gan shi. Ana kwafin ƙaramin fayil daga ko'ina cikin babban fayil mai shigowa ephemeral bayan kun tabbatar, kuma zaɓin **Kar ku sake gargadeni** yana cikin **Saituna → Hali**. Babban fayil da aka sauke yana buɗe zaɓi tsakanin tallafin karatu, tallafin karantawa/rubutu, kwafa a ciki, ko sokewa; sokewa yana barin rubutun gaggawa a wurin.

Fayilolin da suka fi girma 64 MiB suna zuwa babban fayil ɗin haɗe-haɗe masu goyon bayan faifai a cikin ƙarar yanayin sa na dindindin maimakon `/tmp` mai samun RAM. Fayilolin 128 MiB ko mafi girma suna nuna girman su kuma nemi tabbaci kafin kwafi; Magana iri ɗaya tana ɗaukar tambayar aikin waje lokacin da duka biyun suka yi aiki. Fayilolin da aka liƙa ko zaɓaɓɓu an lissafta su akan 25 MB. An riga an ga babban fayil ɗin da aka sanya a cikin babban fayil ɗin aikin a `/workspace` kuma baya buƙatar kwafi kwata-kwata.

### Ta yaya zan bar Deepsand gaba daya?

Yi amfani da maɓallin wuta a kasan mashin labarun hagu kuma zaɓi **Bar zuwa Desktop**. Yana cire alamar tire, rufe taga kuma yana dakatar da akwatunan yashi, koda an kunna **kusa da tire**. Menu iri ɗaya yana da **Rage girman zuwa Tray** da aikin Docker wanda zai fara ko sake farawa Docker Desktop. Tsayawa kuma yana barin Docker Desktop ta tsohuwa, bayan an dakatar da akwatunan yashi kuma kawai lokacin da babu wani akwati da ke gudana, don haka VM baya zama mazaunin; **Saituna → Rufewa → Bar Docker Desktop lokacin da Deepsand yayi murabus** yana kashe shi. **Tsaya kuma dakatar da akwatunan yashi** na tire yana bin ka'ida ɗaya. Maɓallin rufewa na al'ada yana bin **Saituna → Rufewa** maimakon.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title"> Sabuntawa, kayan aiki, da tsaro</h2></summary>
<div class="faq-category-body">

### Ta yaya zan sabunta Deepsand?

Bude **Saituna**, sannan **Sabuntawa**, kuma duba sabon sigar. Sakin yana gina sabbin abubuwan da aka sanya hannu a zazzage kuma a sake kunna app bayan shigar da ɗaya. Shigar da sabuntawa yana dakatar da gudanar da akwatunan yashi.

### Akwai layin umarni?

Ee. `deepsandctl` yana ba da umarni marasa kai kamar `doctor`, `plan`, `run`, `watch`, `requests` da `network`. Aikace-aikacen tebur da CLI suna raba lambar manufofin iri ɗaya a cikin `deepsand-core`.

### Ta yaya zan bayar da rahoton batun tsaro?

Kar a bude batun jama'a don matsalar tsaro. Tuntuɓi masu kula a keɓance ta tashar bayar da rahoton tsaro na ma'ajiyar kuma haɗa da cikakkun bayanai don sake haifar da matsalar.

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
