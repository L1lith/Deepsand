---
title: Fasalolin Desktop
description: >-
  Abubuwan samfoti na wakilai da sake duba ayyuka, Aiki quee da subagents, jigogi da tasirin sauti,
  daina gudu, resuming da auto-ci gaba da ayyukan, barin gaba daya, farawa da tire hali, updates,
  Docker Desktop dawo da share, Windows dacewa da shiga nesa.
---

# Fasalolin Desktop

Wannan shafin yana kunshe da abubuwa masu amfani da zarar an shigar da Deepsand. Idan har yanzu kuna saita aikinku na farko, fara da [Farawa](./getting-started).

An tsara saituna zuwa shafuka: **Gabaɗaya**, **Jigo**, **Wakili**, **Sandbox**, **Takaddun shaida**, **Tasirin sauti**, **Hanya mai nisa** da **Sabuntawa**. Sassan da ke ƙasa suna sunan shafin inda kowane iko ke rayuwa.

## Samfotin wakili

Mataimakin zai iya nuna shafi ko hoto a Deepsand ta taga na kansa maimakon kwatanta shi a cikin tasha kawai. Mai watsa shiri ne ya samar da abun ciki, ba ta akwatin yashi ba.

**Nunin hoto yana kunne ta tsohuwa** don sababbin ayyuka; **Ana shigar da samfoti na HTML**. Kowane iyawa yana da amsoshi uku a **Kayan aiki → Agent dubawa**: **Tsohuwar**, **An kunna** da **An kashe**:

- **HTML previews** - shafi na tsaye don izgili, zaɓin shimfidar wuri ko kwatancen gani.
- **Nunin hoto** - hoto ɗaya ko carousel mai ɗaukar hotuna har 12 daga aikin ko babban fayil ɗin da aka raba.

**Tsohuwar** yana bin tsohowar al'ada ta duniya a cikin **Saituna → Wakili → Sabbin gazawar aikin**, sannan Deepsand's ginannen tsoho (hoton a kunne, HTML kashe). Nasa aikin **An kunna** ko **An kashe** zabin yayi nasara. Ayyukan da suka wanzu tun kafin a gabatar da wannan saitin suna kiyaye amsar da suke da ita har sai kun canza ta.

Kayan aikin kasida suna amfani da amsa ta hanyoyi uku iri ɗaya. **Kayan aiki → Sanya abubuwan da suka dace na duniya…** yana saita Default na al'ada don kowane kayan aiki; sabbin ayyuka suna farawa daga Default, kuma zaɓin da aka kunna ko nakasa har yanzu yana ci nasara.

### Abin da samfotin zai iya nunawa

Ana tsabtace samfotin HTML akan mai masaukin baki. JavaScript baya gudana, kuma samfotin ba zai iya loda shafuka masu nisa, fom ko fayiloli daga kwamfutarka ba. Wannan ganganci ne: wakili ya kamata ya iya nuna maka sakamako ba tare da karɓar mashigin bincike kai tsaye a cikin taga mai gata ba.

Siffar hoto tana karɓar fayilolin PNG, JPEG, GIF da WebP daga `/workspace` ko babban fayil da aka raba. Mai watsa shiri yana inganta fayil ɗin kuma ya aika bayanan hoton taga, ba hanyar mai masauki ba. Carousel na iya ɗaukar hotuna da yawa; yi amfani da kibiyoyi, dige-dige ko maɓallan kibiya na hagu da dama don bincika su.

### Maɓallai, filayen rubutu, filayen hoto da filayen fayil

Don samfoti na yau da kullun, mataimaki na iya ƙara maɓalli, filayen rubutu, filayen hoto, filayen fayil ko gajeriyar hanyar tambaya a ƙasan samfoti. Waɗannan abubuwan sarrafawa na zaɓi ne, kuma mataimaki ya zaɓi alamun su. Maɓalli yana aika id ɗin aikinsa; filin rubutu yana aika abin da kuke bugawa. Amsar carousel kuma tana gaya wa mataimakan wane hoton da kuke kallo. Maɓallan nazarin ɗawainiya da aka kwatanta a ƙasa sune keɓanta ɗaya: Deepsand ya mallaki waɗannan abubuwan sarrafawa.

Wani **filin hoto** yana buɗe mai ɗaukar hoto na asali ko karɓar fayil ɗin PNG, JPEG, GIF ko WebP da aka sauke. A **filin fayil** yana karɓar kowane fayil. Ko wanne kuma yana iya karɓar babban fayil ɗin da aka sauke: Deepsand yana tambaya ko a ba wa babban fayil damar karantawa, ba shi damar karantawa/rubutu, ko kwafa shi cikin babban fayil mai shigowa na wucin gadi na sandbox. Fayil ko babban fayil a cikin `/workspace` ko tallafi suna suna inda akwatin yashi ya riga ya gan shi; Ana kwafin wani abu daga wani wuri zuwa `/tmp/deepsand-incoming` bayan kun tabbatar. Manyan fayiloli suna bin ka'idodin tashar: sama da 64 MiB suna zuwa babban fayil ɗin haɗe-haɗe masu goyon bayan faifai a cikin madaidaicin ƙarar yanayin sandbox maimakon RAM mai goyan baya `/tmp`, fayiloli na 128 MiB ko mafi girma tambayi don tabbatar da girman farko, kuma tambayoyi na waje da manyan fayil ana haɗa su cikin magana ɗaya lokacin duka biyun suna aiki. Masu zaɓe da liƙa na bytes an rufe su akan 25 MB. Hannun akwatin sandbox ne kawai ana mayar da su zuwa ƙirar, ba za a taɓa hanyar mai masauki ba.

Duk samfotin HTML da hotuna kuma suna iya ɗaukar **form tambaya**: sharhi ɗaya na zaɓi, ko gajeriyar jerin tambayoyin da aka gabatar tare. Kowace tambaya tana samun lakabin asali da mai riƙe da zaɓi ko filin layi mai yawa a wajen samfoti. Amsar ta zo tare da sauran amsar gabatarwa; har yanzu bayanai ne don samfurin, ba yanke shawara ba.

### Binciken ɗawainiya mai sarrafa mai watsa shiri

Lokacin da hoto ya gama aiki mai aiki, mataimaki na iya wuce `task_review: { task_id }` zuwa `deepsand_show_image`. Deepsand yana ƙara nasa kafaffen **Alama kammala aikin** da **Alama aikin bai cika ba** maɓallan da ke ƙasan hoton, tare da tambura na gida da kafaffen kore/ja salo. Mataimakin yana ba da id ɗin ɗawainiya kawai: ba zai iya zabar lakabin su ba, launuka, sakamako ko amincewa tuta, kuma ba zai iya ƙara ayyukan maɓalli tare da bita na ɗawainiya ba (har yanzu yana iya yin tambayoyin amsawa). Wannan yana kiyaye ikon yanke shawara daga hannun mataimaki.

Dannan ku yana sabunta jerin ayyukan da kanta:

- **Alama kammala aikin** alamar aikin da aka yi.
- **Alama aikin bai cika ba** yana buɗe aikin kuma yana toshe kayan aikin mataimaki na kammala wannan aikin har sai kun amince da sake dubawa na gaba.

Aiki na iya buƙatar amincewar hoto kowane ɗawainiya, ko ta hanyar tsohowar duniya a **Saituna → Wakili → Kammala ayyuka**. Duba [Ayyuka da amincewar kammalawa](#tasks-and-completion-approval). Amsar nazarin ɗawainiya har yanzu bayanai ce don ƙirar kuma baya ba da damar shiga, babban fayil, wurin cibiyar sadarwa ko sirri.

Amsoshin guda uku masu yiwuwa su ne:

- **An ƙaddamar** - kun zaɓi maɓalli ko aika fili. Mataimakin yana karɓar zaɓi da kowane rubutu ko hanyoyin haɗin gwiwa. Tare da bita na ɗawainiya, amsar tana ɗaukar shawarar aikin ku kuma mai watsa shiri ya riga ya sabunta aikin.
- **An rufe** - kun yi watsi da samfotin ba tare da zaɓi ba. An gaya wa mataimaki kada ya sake buɗe ɗaya.
- **An katange** - kun kuma kashe wannan ikon nuni don aikin. Wannan shine karshen aikin; kunna shi a **Kayan aiki** idan kun canza ra'ayin ku.

Dubawa shine **ba maganganun izini ba**. Amsa mutum baya ba da babban fayil, wurin sadarwa ko sirri. Lokacin da mataimaki na buƙatar samun dama, wannan har yanzu yana amfani da buƙatar izini na yau da kullun.

### Cikakken allo, ƙarewa da tarewa

Yi amfani da maɓallin kusurwa huɗu don faɗaɗa samfoti zuwa gabaɗayan taga, da ja **×** don rufe shi. Menu na **…** ya ƙunshi **Kashe aikin wakili** da **Toshe don wannan aikin**.

**Kusa** yana watsar da fitowar kuma ya bar samfurin ya ci gaba da sakamakon. **Kashe aikin wakili** yana dakatar da juyawa na yanzu maimakon: Deepsand ya rufe bukatar, narke akwatin yashi idan bugu yana riƙe da shi, kuma yana aika katsewar Esc iri ɗaya kamar tashar tashar. Aikin da kwantenansa suna ci gaba da gudana. Toshewa yana kashe ikon nuni don aikin, kuma hakan shine ƙarshe har sai kun kunna shi a **Kayan aiki**.

Deepsand yana tunawa da cikakken allo daban don samfoti da hotuna na HTML, don haka samfoti na gaba iri ɗaya yana buɗe hanyar da kuka bar ta ƙarshe.

### Abubuwan da aka dawo dasu

Ba a zubar da buƙatar izini ko samfoti da ba a amsa ba lokacin da zaman ya tsaya, ƙa'idar ta rufe, ko Docker Desktop ya tafi barci. Mai watsa shiri yana adana buƙatar; a Gudu na gaba zai dawo magana ta ƙarshe kuma ya sake buɗe popup tare da **"An dawo daga zaman farko. Amsar ku za ta ci gaba da tattaunawar."**

Amsa shi yana rikodin yanke shawara na yau da kullun kuma ya yi layi da amsa a cikin tattaunawar da aka ci gaba. Ba a sake aiwatar da tsohon kayan aikin cikin kwantena ba, don haka maganganun guda ɗaya ba zai iya sake buɗewa ba bayan kun amsa shi; an ba da shawarar zuwa samfurin maimakon rasa tare da dakatarwar tsari. Da zarar an ci gaba CLI ya ba da rahoton cewa zaman sa ya loda kuma an shirya shigar da sauri, Deepsand yana ƙaddamar da saƙon da aka yi layi da kansa kuma ya sake gwadawa idan ƙaddamarwar farko ta haɗu. Shigar da aka buga yana jira har sai ƙaddamarwar ta ƙare maimakon haɗa shi. Amsar da aka mayar ba ta bin ta atomatik `/continue`, saboda amsar ta riga ta ci gaba.

## Ayyuka da amincewar kammalawa

Shafin **Ayyuka** yana riƙe da layin ɗawainiya don aikin. Rubuta ɗawainiya a cikin mawaƙin, zaɓin haɗe fayiloli ko manyan fayiloli, kuma zaɓi ko **Aika ta atomatik** ya kamata ya ƙaddamar da shi da zaran wakili ya kai ga gaggawa. Ana kwafi ko warware haɗe-haɗe a cikin akwatin yashi lokacin da aka aika aikin, kuma wakilin yana karɓar hanyoyin akwatin sandbox maimakon hanyoyin masauki. Ana fallasa jerin gwano iri ɗaya ga wakili ta kayan aikin sa (`deepsand_tasks_list`, `deepsand_task_claim`, da makamantansu).

Aiki na iya zama **Ana jiran**, **An aika**, **Ana jiran amsa**, ko **Anyi**, kuma ana iya yiwa alama **An tsallake**. Kuna iya shirya, sake tsarawa, yiwa alama da aka yi, sake buɗewa ko share ɗawainiya daga jeren sa. Lokacin da wakili yayi tambaya akan wani aiki, an ajiye aikin azaman **Ana jiran amsa** don haka wakilin zai iya ci gaba da wani aiki; amsa shi a cikin Ɗawainiya shafin kuma aikin ya sake zama yana jiran aiki. Wakilin kuma zai iya ba da shawarar ayyukan biyo baya a cikin katin ba da shawara mara toshewa; Ana ƙara shigarwar da aka karɓa azaman ayyuka masu jiran aiki tare da kashewa ta atomatik. Jerin layi shine bayanai don wakili, ba izini ba: babu wani abu a ciki da ke faɗaɗa abin da akwatin yashi zai iya kaiwa.

### Amincewar kammalawa

Kowane ɗawainiya yana da ƙa'idar kammalawa:

- **Saituna → Wakili → Kammala ayyuka** yana saita tsohowar app: **Bada izinin kammala shiru** (tsoho) yana barin wakili ya gama da `deepsand_task_complete`; **Bukatar amincewar hoto** ya ƙi wannan kayan aikin.
- Kowane ɗawainiya na iya soke tsoho daga mai zaɓin **Kammalawa** a jerensa ko a cikin sabon mawaƙin aiki: **Yi amfani da tsohowar duniya**, **Bada izinin kammala shiru**, ko **Bukatar amincewar hoto**. Saitin kowane ɗawainiya yana cin nasara akan tsohowar duniya.

Lokacin da aiki yana buƙatar amincewar hoto, dole ne wakili ya gama shi da aikin bitar hoto (`deepsand_show_image` tare da `task_review: { task_id }`), wanda ke buƙatar kunna nunin hoto, ko za ka iya yiwa aikin da aka yi da kanka a cikin Tasks tab. Mai watsa shiri ya ƙi `deepsand_task_complete` don waɗannan ayyuka. Bayan kun zaɓi **Alama aikin bai cika ba** a cikin bita, mai watsa shiri ya ƙi kayan aikin wakilin don wannan aikin har sai kun amince da sake dubawa na gaba. Alamar aikin da aka yi da maɓallan duba ɗawainiya ayyukan ma'aikata ne; ba tallafin izini ba ne kuma ba za su taɓa faɗaɗa akwatin yashi ba.

## Agents da subagents

Shafin **Wakilai** yana nuna bishiyar wakili da fatunan rubutu-kawai don aikin mai aiki. DeepCode na iya gudanar da subagents cikin tsari iri ɗaya CLI, baiwa kowane yaro mahallinsa yayin da ake ajiye akwatin yashi da izini ana rabawa. Bishiyar ta lissafa babban wakili da masu ba da izini tare da matsayi da ƙididdiga; **Buɗe wakilai masu aiki** yana ba ku damar kallon rubuce-rubuce da yawa gefe da gefe.

Zaɓin wakili yana mai da hankali kan tashar da aka raba akan wancan zaman, kuma tashar tashar tashar ta Agents shafin tana amfani da tasha iri ɗaya kamar shafin **Tasha**: masu canzawa suna canza ra'ayi, ba tsarin wakili na asali ba. Subagents suna da amfani ga ayyuka masu zaman kansu a cikin jerin gwano; Sun gaji akwatin sandbox iri ɗaya kuma ba za su iya ba da kansu ba, ko wakilin iyaye, kowane ƙarin damar shiga.

## Jigogi da tasirin sauti

**Saituna → Jigo** yana canza yadda taga da tasha suka kasance. Ana aiwatar da jigogi nan da nan kuma ana ajiye su tare da saitunanku:

- **Tsakar dare** - ainihin jigon duhu da tsoho.
- **Candy Dusk** - jigo mai duhu shuɗi mai launin ruwan hoda.
- **Hasken rana** - jigon haske mai tsabta.
- **Farashin Aero** - shuɗi mai shuɗi da kore gradients tare da raye-rayen kumfa na zaɓi.
- **Faɗuwar rana Ember** - dumi duhu amber da fure gradients.
- **T-Rex Runner** - jigon takarda mai dumi tare da mai gudu pixel mai wasa da kai a bayan fafutuka. Latsa `W`, `↑` ko `Space` don ɗauka da tsalle; autopilot ya dawo bayan yan dakiku. Kashe motsi don cire mai gudu gaba ɗaya.
- **Vaporwave Faɗuwar rana** - yanayin faɗuwar faɗuwar rana tare da palettes uku (**Magenta Faɗuwar rana**, **Miami Aqua** da **Chrome Tsakar dare**), a **Gudun Horizon** slider daga 60 zuwa 160 BPM (tsoho 112) da kuma na zaɓi **Farashin CRT**.

**Jigon motsi** za a iya kashe shi a duniya don cire kayan ado kamar su Frutiger Aero kumfa, mai gudu T-Rex da wurin Vaporwave. **Gudun motsin rai** yana daidaita motsin jigon da aka zaɓa; 100% al'ada ne. Jigogi da saitunan rayarwa zaɓin taga na gida ne kuma basa canza akwatin yashi, izini ko manufofin cibiyar sadarwa.

**Saituna → Tasirin Sauti** yana kunna ɗan gajeren sauti lokacin Deepsand yana bukatar kulawar ku. An kashe tasirin sauti ta tsohuwa. Lokacin da aka kunna, za ku iya zaɓar sauti da ƙara don kowane taron - wakilin yana neman izini ko yana buƙatar amsa, Wakilin ya nuna gabatarwa, an gama gina hoton runtime, ko akwatin yashi ya tsaya ba zato ba tsammani ko ya kasa farawa. Duk wani abin da ya faru zai iya amfani da ginanniyar saiti ko fayil ɗin sauti na al'ada wanda kuka ɗora (MP3, WAV, OGG, M4A, AAC, FLAC ko WebM, har zuwa 8 MB kowane). Juzu'i shine kashi na al'ada girma kuma ana iya haɓakawa har zuwa 1000%. Sharuɗɗa na zaɓi biyu sun iyakance lokacin da sauti ke kunna: kawai lokacin da kuka yi nisa daga madannai don lokacin da aka zaɓa (daƙiƙa 30 zuwa mintuna 15), da/ko kawai lokacin da Deepsand taga bata maida hankali ba. Idan duka suna kunne, duka biyu dole ne su zama gaskiya. **Kunna sautin gwaji** yana kunna sauti koda an kashe tasirin sauti. Sauti sune fasalin UI na gida; ba sa shafar halayen wakili ko akwatin yashi.

## Zaman banza da matsayi

Deepsand yana dakatar da akwatin sandbox bayan mintuna biyar shuru. Karatu ko cikowa a cikin bugu yana ƙidaya azaman aiki; buɗaɗɗen da ba a amsa ba ana ɗaukar shi azaman aiki ne da zarar an buɗe shi tsawon lokaci guda, kuma buqatar sa tana cache don Gudun na gaba.

Bayan mintuna talatin shiru. lokacin da kowane akwatin yashi ya riga ya zama mara amfani, Deepsand yana tsayawa Docker Desktop don yantar da ƙwaƙwalwar ajiyarsa. Akwatin da ba zai iya lissafinsa ba - wani app, wani Deepsand misali ko maraya - yana riƙe VM yana gudana.

Tagan yana nuna halin da ake ciki a wurare uku:

- **Jerin ayyukan:** **tambaya** don buƙatun da ake jira, **gudanar** yayin da yanke shawara ke buɗe, da **zaman banza** lokacin da akwatin yashi ya tsaya saboda rashin aiki.
- **Bar tasha:** "an dakata yayin zaman banza - rubuta don ci gaba", "an dakata yayin jiran amsar ku", ko "ci gaba da ci gaba..." yayin maɓallin farko.
- **Docker hali:** **Docker barci** bayan mataki na biyu, tare da maɓallin **Fara Docker Desktop**. Menu na wutar lantarki na Docker aikin yana canzawa tsakanin **Fara** da **Sake kunnawa** kamar haka.

## Bar zuwa Desktop da tray

Maɓallin wutar lantarki a ƙasan gefen hagu yana buɗe ƙaramin menu tare da **Rage girman zuwa Tray**, wani aikin Docker wanda ke nuna **Fara Docker Desktop** lokacin barci yake da kuma **Sake kunna Docker Desktop** lokacin yana gudana, kuma **Bar zuwa Desktop**. Barin fita ne na gaske: yana cire alamar tire, yana rufe taga kuma yana dakatar da akwatunan yashi. Ba ya barin tsari a ɓoye a cikin taskbar.

Barin kuma barin Docker Desktop ta tsohuwa, bayan an dakatar da akwatunan yashi, haka DockerVM ba ya zama. Docker Desktop ana tsayawa ne kawai lokacin da babu wani akwati da ke amfani da shi, saboda dakatar da shi yana ƙare kowane akwati a kan injin. **Saituna → Gaba ɗaya → Rufewa → Bar Docker Desktop lokacin da Deepsand ya daina** yana kashe wannan; tiren **Tsaya kuma dakatar da akwatunan yashi** yana bin ka'ida iri ɗaya.

Maɓallin rufewa na al'ada yana biye da **Saituna → Gaba ɗaya → Rufewa**:

- Tare da **kusa da tire** kashe, rufe taga yatsaya akwatin yashi sannan ya fice, kuma saitin Docker Desktop yana aiki kamar yadda ake yi don menu na wuta.
- Tare da shi, taga yana ɓoye kuma alamar tire shine hanyar dawowa; Docker Desktop an bar shi kadai.

**Saituna → Gaba ɗaya → Farawa** yana sarrafa ko Deepsand ya fara, da taga, ko a baya babu daya. Farawar bango tana kiyaye alamar tire don a iya buɗe taga.

## Ci gaba da ayyuka da ci gaba da tattaunawa

Saituna daban-daban guda biyu a cikin **Saituna → Gaba ɗaya → Halayyar** sarrafa abin da ke faruwa lokacin da aikin ya fara:

- **Ci gaba da ayyukan yayin ƙaddamarwa** (kashe ta tsohuwa) yana farawa kowane aikin da ke gudana lokacin Deepsand karshe rufe. Mai sauya aikin **A kan ƙaddamarwa** a cikin **Izini** yana nan don farawa kawai wannan aikin.
- **Ci gaba ta atomatik a farawa** (a kunne ta tsohuwa) yana aika `/continue` lokacin da farawa ya dawo tattaunawa ta farko tare da `--last`, ko kun danna **Gudu** ko aikin ya ci gaba da farawa.

Kafin aika `/continue`, Deepsand yana karanta DeepCode fihirisar zaman kansa daga juzu'in aikin kuma duba matsayin tattaunawar `--last` za ta buɗe. Juyin da ba a gama ba kawai - `processing`, `pending` ko `failed` - ana ci gaba. An bar zaman `completed` shi kaɗai saboda an riga an gama aikin, `interrupted` ya rubuta tasha da gangan, da kuma jihohin da ke cikin amsar mai aiki (`waiting_for_user`, `ask_permission`, `permission_denied`) ba a ba su jujjuyawar roba ba. Jihar da ba za a iya karantawa ta tsallake ci gaba ta atomatik maimakon zato.

Sabon zama baya samun `/continue`. Hakanan ana tsallake shi lokacin da aka riga aka je layi na amsawar da aka mayar, lokacin da zaman yake zaune akan saurin GUI da aka dawo dashi (amsar wannan tambayar shine ci gaba), ko lokacin da izini ko samfoti ya bayyana farko, ko kuma lokacin da kuka tsayar da baya sai kuyi da kanku `Ctrl+T`, `Esc`, **Tsaya**, ko **Kashe aikin wakili**. Deepsand yana jiran ci gaba CLI don bayar da rahoton cewa an shirya shigar da sauri kafin a ƙaddamar da `/continue` ko amsa jerin gwano, sake gwada sallama wanda aka haɗa tare da faɗakarwa, kuma yana riƙe shigarwar da aka buga har sai an gama ƙaddamarwa maimakon barin shi ya shiga saƙon. Ci gaba da kashe alamun ƙira ta atomatik ba tare da sabon saƙo ba, don haka ana iya kashe shi a duniya ko kuma a soke shi a kowane aiki a cikin **Izini → Lokacin ƙaddamarwa** (**Yi amfani da saitin duniya**, **Koyaushe ci gaba**, ya da **Kar a ci gaba da atomatik**).

## DeepSeek farashin nuna alama

Lokacin da samfurin da aka zaɓa ya warware API shine DeepSeek na kansa ƙarshen (`api.deepseek.com`, ciki har da hanyoyin da aka tsara), taken yana nuna alamar **Farashin hauhawar farashin DeepSeek** ko **DeepSeek kashe kololuwa** lamba. Ayyukan da aka nuna a wani mai bada ba su sami lamba ba, ko da sun ambaci ƙirar DeepSeek.

Babban jami'in DeepSeek API yana cajin ƙimar kololuwa yayin tagogin sati biyu - **01:00-04:00 UTC** da **06:00-10:00 UTC**, Litinin zuwa Juma'a. Karshen mako da hutun jama'a na kasar Sin ba su kai kololuwa ba; mai nuna alamar ba ta bin kalandar hutu ta kasar Sin, kuma ginshiƙi ya faɗi haka.

- **Tsayawa** sama da alamar don nuna taswirar mako-mako yayin da mai nuni ya tsaya akan lamba ko ginshiƙi.
- **Danna** don kunna ginshiƙi har sai kun sake danna alamar, danna wani wuri, ko danna Escape.
- Ana shirya ginshiƙi da rana a cikin yankin lokaci na gida, tare da mafi girman jeri a cikin sa'o'i 12 AM/PM. Ana nuna mintuna ne kawai lokacin da ba sifili bane, don haka ana nuna `11PM` maimakon `11:00PM`, yayin da yankin rabin awa ya nuna `6:30AM`.
- Alamar tsaye mai haske a jere na yau yana nuna lokacin gida na yanzu kuma yana motsawa tare da agogo, gami da kan layin gobe bayan tsakar dare.

## Sabuntawa da kayan aikin da aka adana

**Saituna → Sabuntawa** yana nuna sigar yanzu, bincika sabon saki da shigar da sabuntawar sa hannu. Shigar da sabuntawa yana sake farawa Deepsand kuma yana dakatar da gudanar da akwatunan yashi.

Deepsand yana adana kayan aikin da yake ginawa a cikin ma'ajiya ta yadda ginin hoto na gaba zai iya kwafa su maimakon haɗawa ko sake zazzage su. Cache yana da aminci don barin shi kaɗai:

- Ana sake gina shigarwa bayan makonni biyu.
- Aikace-aikacen yana tambayar npm da crates.io abin da suke bayarwa don sigar da aka adana jim kaɗan bayan farawa da kowane awa shida. **Duba yanzu** yana gudanar da cak guda nan da nan.
- An yi watsi da shigarwar ma'ajin da ba daidai ba don ginin, ba amintacce ba. The DeepCode CLI An rataye shi zuwa sigar gwajin da aka yi na sakin kuma wani bangare ne na sake fasalin lokacin aiki, don haka canza fil ɗin yana sake gina wannan Layer akan Gudu na gaba.

## Docker Desktop hannun jari

Docker Desktop yana rikodin kowane babban fayil da aka yi amfani da shi azaman ɗaure kuma baya cire shigarwar lokacin da babban fayil ya ɓace. Dogayen jeri na shigar da ba a gama ba na iya sanya shi Windows Layer raba fayil ɗin a hankali da yuwuwar ratayewa.

**Saituna → Sandbox → Docker Desktop hannun jari** yana nuna adadin hannun jari da aka saita da nawa ba su wanzu. **Prune stale hannun jari** tsayawa Docker Desktop, yana adana fayil ɗin saitin sa, yana cire hannun jari kawai waɗanda hanyoyinsu suka ɓace, sake farawa Docker Desktop kuma ya tabbatar da cewa injin ya amsa. Ba a taɓa cire hanyoyin da suka wanzu.

Wannan aikin kulawa ne, ba wani abu Deepsand yake yi ba yayin amfani na yau da kullun. Yanke yana dakatar da kowane akwati a kan injin yayin da Docker Desktop sake farawa.

## Lokacin da Docker Desktop ya daina amsawa

Kafin akwatin yashi ya fara, Deepsand yana gudanar da binciken karantawa mai iyaka akan kowane kundin adireshin da yake shirin hawa. Docker Desktop har yanzu yana iya amsa jirgin da yake sarrafa shi (`version`, `ps`, `create`) yayin da layin raba fayil ɗin sa ya daina yin hidimar `docker cp` kiran bayan wannan binciken. Binciken yana jira 15 seconds, sannan ya ba da rahoton lokacin aikin kwantena kamar yadda bai amsa ba maimakon zargin littafin, da tsiri matsayi da akwatin kuskure **Sake kunna Docker Desktop** kuma sake gwadawa.

Deepsand baya sake kunnawa Docker Desktop kai tsaye, saboda wannan yana ƙare kowane akwati a kan injin. Hakanan yana kiyaye tsabtace kwantena daga aiki yayin farawa: Maraya mai farawa da sharewar lokaci-lokaci yayin da farawa ke cikin jirgi, kuma tuni an gama tsaftacewa kafin fara binciken dutsen, don haka share babban akwati mai ɗaure ba zai iya tseren binciken ba.

## Windows gargadin dacewa

Docker Desktop yana buƙatar Windows 10 22H2 (gina 19044) ko kuma sabo. A kan ginawa mai girma Windows, ko kuma lokacin da mai watsa shiri yana da tarihin rufewar ba zata ko bugchecks, Deepsand yana nuna gargadi bayan buɗe taga. Ba zai taɓa toshe farawa ba: **Ci gaba ko ta yaya** yayi watsi da wannan ƙaddamarwa, kuma **Kar a sake nuna wannan** yana kashe shi a cikin **Saituna → Gabaɗaya → Halaye → Gargaɗi lokacin da wannan ginin Windows ba ya goyan bayan Docker Desktop**. Daskare mai masaukin baki akan ginin da ba a goyan baya ba shine matsalar mai masaukin baki; `deepsandctl doctor` yana buga ginin Windows, Bayanan rufewa ba zato ba tsammani da bugcheck na ƙarshe don a iya gano shi bayan sake yin aiki.

## Hanya mai nisa

**Saituna → Samun nisa** na iya amfani da taga Deepsand zuwa wata na'ura akan HTTP. An kashe ta ta tsohuwa.

Lokacin da aka kunna, kowane mai sauraro yana da alamar mai ɗaukar hoto, kullewa bayan yunƙurin rashin nasarar da aka yi akai-akai da kuma tsawon rayuwa na zaɓi a cikin sake farawa. A kashe tsohowar rayuwar sai dai idan kuna buƙatar dogon zama mai nisa: taga da aka buɗe na rana ɗaya bai kamata a buɗe wata mai zuwa ba.

Abokan ciniki masu nisa za su iya amfani da aikin iri ɗaya da farfajiyar tasha, amma ba za su iya maye gurbin ƙirar ƙirar mai watsa shiri ba, shigar da sabuntawa ko barin tsarin mai watsa shiri. Waɗancan sun rage ayyukan tebur kawai.

## Shafukan da ke da alaƙa

- [Amfani da tashar DeepCode](./deepcode-terminal)
- [Yadda akwatin yashi ke aiki](./security)
- [Tambayoyin da ake yawan yi](./faq)
