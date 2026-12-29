---
title: Karkashin kaho
description: >-
  Gine-gine, keɓewa, kwararar izini, hanyar sadarwa, da kayan aikin layin umarni da ke bayan
  Deepsand.
---

# Karkashin kaho

Wannan shafin na masu haɓakawa ne waɗanda ke son siffar fasaha na tsarin. Idan kuna neman bayanin bayyanannen harshe, fara da [Menene Deepsand?](./what-is-deepsand).

## Gine-gine

Deepsand app ne na tebur na Tauri tare da manyan yadudduka uku:

- **Tagan** dubawar SolidJS ce. Yana sanya jihar kuma yana aika da niyya; ba ya yanke shawara.
- **Layer na Tauri** yana fallasa umarnin tebur kuma yana fassara saman umarni iri ɗaya zuwa uwar garken HTTP madauki don abokan ciniki na nesa.
- **`deepsand-core`** ya mallaki dokoki. Tabbatar da hanyar, shirin `docker run`, dillalin izini, wakilin egress, ɓoyayyen kantin sayar da sirri, da kantin kayan jihar duk suna zaune a wurin.

Aikace-aikacen tebur da direban layin umarni `deepsandctl` suna amfani da tushe iri ɗaya, don haka ba za su iya karkata ba akan shawarar tsaro.

## Samfotin wakili

Gadar MCP tana fallasa kayan aikin nuni guda biyu lokacin da yanayin aikin ya ba su damar: `deepsand_present_html` don shafi na tsaye da `deepsand_show_image` don hoto ɗaya ko carousel. `deepsand_core::presentation` shine kofa tsakanin wakili da taga mai gata.

Module ya san HTML, yana gina takaddar iframe da CSP, yana warware hanyoyin hoto a cikin `/workspace` ko kyauta, yana duba tsarin hoto da girman duka, kuma ya tabbatar da amsar aikin. Tagan yana sanya HTML a cikin akwatin sandbox iframe kuma yana yin ayyuka na asali a wajensa. Duk kayan aikin biyu suna karɓar sarrafawar asali iri ɗaya: `actions` don maɓalli da filayen rubutu, da `questions` a matsayin gajeriyar hannu don sharhi na zaɓi ɗaya ko jerin tambayoyi. Amsar gabatarwa tana ɗaukar kowane nau'in ƙima, fihirisar hoton da aka zaɓa da ƙidaya don carousel, kuma bayanai ne don samfurin maimakon yanke shawara.

Kayan aikin nuni suna da iyawar jihohi uku na kowane aiki (Tsoffin / An kunna / An kashe) kuma ba sa cikin layin neman izini. `Default` yana warware ta hanyar al'ada ta al'ada ta duniya ta farko da kuma Deepsand's ginannen gazawar na biyu; Tsohuwar ginannen hoton hoton yana kunne kuma an kashe samfoti na HTML. Amsar aikin bayyane ta yi nasara akan duka biyun. Toshe ɗaya yana adana nakasassu don aikin kuma yana amsa kowane gabatarwar jira nan take.

`deepsand_show_image` kuma yana karɓar `task_review: { task_id }` don aiki mai aiki. Mai tabbatar da hujja yana karɓar `task_id` kawai; Alamu, launuka, filayen sakamako, tutocin amincewa da ayyukan maɓalli tare da shi an ƙi. Tagan yana sanya kafaffen maɓallan gamawa mallakar gidan, kuma `validate_answer_with_task_review` yana buƙatar sakamakon da aka aika mai watsa shiri (`complete` ko `not_complete`) yayin ƙin amincewa da aikin da aka kawowa wakili. Mai watsa shiri yana aiwatar da shawarar ta `complete_task` ko `decline_task`, ya sake rubuta hoton aikin kuma ya dawo `task_review: { task_id, outcome }` ga gada.

## Ayyuka, masu ba da izini da manufofin kammalawa

Ayyukan ayyuka suna rayuwa a `crates/deepsand-core/src/tasks.rs` a matsayin iyaka `Project::tasks` jeri tare da jahohi huɗu masu tsayi (`pending`, `submitted`, `waiting`, `done`) da kuma ƙarin filayen don mallaka, sakamako, tsallake state, haɗe-haɗe da ƙarewar ƙarewa. Gadar MCP tana fallasa jerin gwano ta `deepsand_tasks_list`, `deepsand_task_claim`, `deepsand_task_add`, `deepsand_task_complete`, `deepsand_task_skip`, `deepsand_task_ask` da `deepsand_suggest_tasks`. Canza kayan aikin ɗawainiya suna buga fayil ɗin aiki a ƙarƙashin `requests/tasks/`; dillalin kallo ya tabbatar da shi, amfani da shi ta `Store::apply_task_action`, sake rubuta `state/tasks.json` kuma ya rubuta sakamako a ƙarƙashin `responses/tasks/`. Waɗannan ayyuka ne na bayanai: ba sa buɗe maganganun izini, ba sa daskare akwatin yashi kuma ba za su taɓa zama izini ba.

Amincewa da kammala ƙa'idar aiki ce tare da tsohowar duniya (`AppSettings::task_completion_policy`, tsoho `silent`) da wani zaɓi na soke kowane ɗawainiya (`TaskItem::completion_policy`, `None` gada). `Store::apply_task_action` yana ƙaddamar da tsohowar duniya zuwa `tasks::apply_action`, wanda ya ƙi akwatin sandbox na `deepsand_task_complete` lokacin da ingantaccen manufofin shine `image-approval` kuma yana nuna samfurin a `deepsand_show_image` tare da `task_review`. Tutar `review_declined` tana toshe ƙarewa bayan an yanke shawarar **Alama aikin bai cika ba** har sai wani bita na baya ya amince da shi. Aikin na ma'aikacin **Mark ya yi** da maɓallan duba ɗawainiya sun ƙetare manufofin wakili saboda ayyuka ne na baƙi. `TaskSnapshot` yana ɗauke da `default_completion_policy` da kowane ɗawainiya ta tsallakewa don haka gada zata iya nuna ingantaccen ƙa'ida; canza saitin duniya yana sake daidaita kowane hoton aikin.

DeepCode 0.8 yana gudanar da subagents azaman zama a cikin guda ɗaya CLI tsari. `runtime/bin/patch-deepcode-agents.mjs` yana buga bishiyar wakili da kuma iyakance ciyarwar kwafin kwanan nan zuwa `requests/activity/agents.json` da `requests/activity/feeds/<sessionId>.json`; Mai watsa shiri ya inganta su azaman bayanan akwatin sandbox mara amana. Shafin **Wakilai** yana ba da itacen kuma yana ciyar da karantawa-kawai da rubuta buƙatar mayar da hankali ga akwatin-karanta-kawai `state/agents/focus.json`, wanda CLI's mai lura da hankali ya inganta akan bishiyar sa. Shafin Agents da shafin Tasha suna raba zaman CLI daya da PTY daya; mayar da hankali daban-daban subgent canza ra'ayi maimakon fara na biyu wakili.

## Bayyanar da sauti

Jigo da saitunan sauti ƙari ne filayen `AppSettings` tare da gazawar da ke adana jigon tsakar dare ko shiru. Jigogi sune CSS kawai ta taga da yaduddukan zane: Frutiger Aero kumfa, zanen T-Rex Runner da wurin Vaporwave na ado ne, ana iya kashe shi tare da motsin jigo, kuma kada ku shafi sandbox, hawa, manufofin cibiyar sadarwa ko zaɓin kayan aiki. T-Rex Canvas yana girma da kansa zuwa pixels na na'ura mai lamba daga grid CSS-pixel 4 kuma yana hana matattarar baya a kan tasha mai rufi don haka gefuna na sprite su kasance masu kaifi a juzu'i Windows sikelin nuni. Ana kunna tasirin sauti ta taga daga ginanniyar saiti ko ɗorawa mai jiwuwa da aka adana a cikin adireshin bayanan Deepsand; zaɓin sanarwa ne kuma ba za su ƙetare iyakar sandbox ba.

## Aikin daya, kwantena daya

Kowane aikin yana samun nasa akwati Docker da juzu'in sa. An ɗora adireshin aikin a `/workspace`; sauran kundayen adireshi masu masaukin baki suna buƙatar tallafin fayyace.

`policy::plan_run` yana gina cikakken `docker run` argv a wuri ɗaya. Shafin Ayyukan yana nuna ainihin shirin, gami da hawa, iyawa, yanayin cibiyar sadarwa da hanyoyin karantawa kawai.

An danne kwantena da gangan:

- Tushen tsarin fayil ana karantawa kawai, tare da girman tmpfs masu hawa don `/tmp` da `/run`.
- An ɗora spool mai amsawa da kundin adireshi na jihohi karatu-kawai.
- An ƙi soketsan lokacin kwantena da suna.
- Ana sauke iyakoki kafin DeepCode gudu, kuma an saita `no-new-privileges`.
- Kwantena-lokacin aiki na kwantena da sauran tsaunukan da aka haramta sun kasa rufe maimakon samar da tsari mai rauni.

## Rashin aiki, barci da buƙatun maidowa

Rashin zaman banza shawarar hanya ce a `deepsand_core::idle`, ba tsaro ba. Minti biyar na shiru a dakata da akwati; Mintuna talatin shiru tare da kowane akwatin yashi tuni aka dakatar Docker Desktop. Matakin farko yana buƙatar shiru na agogon mai aiki da rahoton ayyukan `runtime/bin/patch-deepcode-activity.mjs`. Buga mai jiran aiki yana amfani da nasa RFC 3339 `created_at` a matsayin agogon sa lokacin da mai aiki ya yi shiru, da `note_popup_activity` suna sake saita wannan agogon akan mai nuni ko mahimman abubuwan da ke faruwa a cikin bugu. Bace, batacce ko shaida mai aiki yana nufin akwatin yashi ya tsaya a farke.

Hannun da aka bari a bayyane suna sake amfani da injin iri ɗaya. Tare da `AppSettings::stop_docker_on_quit` akan - tsoho - Bar zuwa Desktop, Tire ya daina, da ainihin buƙatar rufe taga tasha Docker Desktop; `shutdown_cleanup` yayi iƙirarin wannan buƙatar sau ɗaya, bayan kowane zaman da maraya ya tafi. kuma ya ƙi lokacin da binciken ba Docker Desktop ko kuma kayan kwantena ba su da komai, saboda `docker desktop stop` yana ƙare kowane akwati akan injin. Buƙatun tuta ne maimakon ƙugiya ta fita, don haka sabuntawar sake kunnawa baya saita ta. Jiran dakika goma sha biyar ya daure tasha, kuma iri ɗaya `idle-docker-stopped` alamar yana yin rahoton ƙaddamarwa na gaba `idle_sleep` kuma ya fara Docker Desktop a farkon Gudu.

Kafin a daina zaman banza, `stop_broker` yana rubuta ids ɗin buƙatun sa wanda ba a amsa ba ga mai masaukin baki-kawai `deferred-requests.json` sidecar. Fayilolin buƙatun suna tsayawa a cikin spool. A Gudu na gaba za a ci gaba da tattaunawa ta ƙarshe, dillalin ya sake sanar da kowace bukata da `deferred: true`, kuma `deepsand_check_request` shine mai tarawa. Amsa bayanan da aka dawo da su yana yin layukan sake kunnawa; da zarar CLI ya kasance a cikin gaggawar da ba ta aiki ba, mai watsa shiri yana ƙaddamar da shi azaman sabon juyowar mai amfani. Kiran MCP da aka dakatar ba a sake kunna shi ba. Fayil ɗin buƙatu ba zai iya da'awar `deferred`, kuma motar gefe tana zaune a cikin kundin adireshi na jiha, wanda akwatin yashi ke gani kawai karantawa.

Rahoton ayyukan kuma yana ɗaukar `turnBusy`, daban daga `busy`: `busy` ya haɗa da tsarin baya, yayin da `turnBusy` ke cire su, kuma `promptReady`, wanda yake gaskiya ne kawai da zarar an ci gaba da zama ya gama lodi kuma abin shigar da sauri shine saman aiki. Sake kunnawa yana jiran `turnBusy` don sharewa kuma don `promptReady` (daure), don haka sabar dev da ta bar aiki baya dakatar da amsar layin da aka ɗora kuma TUI da aka ɗora rabi ko sigar tambaya ta asali ba ta taɓa yin kuskure ga shirye-shiryen gaggawa ba. `spawn_session` yana alamar duk wani buƙatun riga a cikin spool kamar yadda aka jinkirta kafin sabon CLI ya wanzu, don haka haɗarin da bai taɓa gudana `stop_broker` har yanzu yana ba da amsar ma'aikacin azaman sake kunnawa. The MCP patch ɗin lokacin ƙarewa shima yana tace Deepsand kayan aikin gaggawar kiran kira daga DeepCode's batch na jiran aiki akan ci gaba, don haka ba a sake aiwatar da gaggawar da aka dawo ba kuma a sake buɗewa bayan mai aiki ya amsa shi.

## Farawa, ci gaba ta atomatik da tsaftace akwati

Ko aikin yana farawa akan ƙaddamarwa (`auto_resume_on_launch` / per-project `resume_on_launch`) da kuma ko farawa ya ci gaba da tattaunawa (`auto_continue_on_start`, ta hanyar tsoho, tare da soke kowane aikin) yanke shawara daban-daban. Lokacin da aka yi amfani da `--last`, hanyar farawa tana karanta DeepCode's `sessions-index.json` daga juzu'in jihar ta `Docker::volume_session_index` (karanta-kawai `/bin/cat` kwandon jefawa), ya zaɓi shigarwa tare da mafi girma `updateTime` kuma ya shafi `deepsand_core::deepcode_state::auto_continue_skip`. Kawai `processing`, `pending` da `failed` samu `/continue`; `completed`, `interrupted` kuma jihohi masu jiran aiki ba sa, kuma fihirisar da ba za a iya karantawa ta tsallake ba maimakon zato. Amsar da aka dawo da ita, roƙon da ya bar a cikin spool, ko alamar `manual-stop.json` (Ctrl+T ta saita, Esc, Tsaya, ko ƙarewar GUI) kuma ya tsallake saƙon roba. An ƙaddamar da amsawar gaggawa ko buguwa sau ɗaya kawai `promptReady` rahoton an shirya shigar da sauri, tare da rubutun da Shigar da aka aika daban da iyakacin sake gwadawa idan CLI ya haɗa su.

Ana jera tsabtace kwantena daga farawa. Fara tsaftace marayu da tsalle-tsalle na lokaci-lokaci yayin da `AppState::any_starting()` ke riƙe `begin_start`, kuma duka biyun suna ɗaukar `AppState::cleanup_gate` kafin a sake dubawa; hanyar farawa tana riƙe wannan ƙofar a kusa da `check_host_sharing`. Cire akwati mai ɗaure yayin da binciken raba ke gudana `docker create` + `docker cp` na iya jujjuya layin raba fayil ɗin Docker Desktop, kuma lokacin binciken zai bar wani rumbun da ba ya da kyau don farawa na gaba. `Docker::remove_container` yana dawowa ko kwandon ya ɓace da gaske, kuma cirewar da ba ta yi nasara ba ta dakatar da sharewa maimakon kashe leash a kowace akwati.

## Haɗe-haɗe, lafiya mai masaukin baki da shigarwar tasha

`attachments::dropped_file_dir` ita ce doka ɗaya don inda aka kwafi fayil ɗin da aka sauke: ƙananan fayiloli suna zuwa ga RAM mai goyan bayan `/tmp/deepsand-incoming`, yayin da fayilolin da ke sama `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) je zuwa `/home/deepcode/.deepcode/attachments` a cikin juriyar juzu'i don haka babban abin lodawa ba zai iya ƙare ƙwaƙwalwar ajiyar kwantena ba. Ana dawo da fayiloli a ko sama da 128 MiB don tabbatarwa da farko, kuma ana haɗa aikin waje da faɗakarwar babban fayil zuwa tattaunawa ɗaya. Ana lodawa cikin buɗaɗɗen da aka dakatar yana narke akwati kawai don kwafin mai masaukin; an liƙa ko zaɓaɓɓun bytes akan 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` yana adana daftarin gaggawar da ba a aika ba a cikin refs a cikin kewayawa na tarihi kuma yana yin la'akari da gyare-gyaren xterm's Share jerin don haka `Ctrl+Delete` da `Ctrl+Backspace` share dukan kalmomi a cikin sauri da duban amsar rubutu kyauta. Tagar tana ƙara mashaya nemo mai iyo akan `Ctrl+F` da hanyoyin da aka buga maɓalli zuwa tashar sai dai idan wani shigar da rubutu ya mallaki madannai.

`deepsand_core::deepseek_pricing` ya mallaki rajistan rundunar DeepSeek na hukuma da manyan tagogin UTC na ranar mako; `get_deepseek_pricing` yana warware takaddun aikin aiki kamar yadda farawa ke yi, kuma ginshiƙi na kai yana canza waɗannan windows zuwa lokacin gida. Alamar kololuwa da tsarar sa'o'i 12 suna zaune a cikin taga, don haka babu wani ƙarin takaddun shaida ko buƙatar hanyar sadarwa da ke ciki.

Na Windows, `host_health.rs` yana karanta lambar ginin, abubuwan da suka faru na rufe ba zato ba tsammani da bugcheck na ƙarshe. `deepsandctl doctor` ya buga su, app ɗin yana yin rikodin faɗakarwa a farawa kuma yana nuna maganganun faɗakarwa mara toshewa ƙasa Docker Desktop's goyan bayan ginin.

Duba [Fasalolin Desktop](./desktop) don halayen da ke fuskantar mai aiki.

## Izini

Akwatin yashi na iya neman ƙarin damar shiga, amma ba zai iya ba da shi ba. Ana rubuta buƙatar izini zuwa spool; dillalin mai masaukin baki ya inganta shi kuma ya dakatar da akwati. Mai aiki yana ganin buƙatar kuma ya yanke shawara.

Amincewa da buƙatun kundin adireshi yana sake ƙirƙirar akwati tare da sabon ɗaurin ɗaure kuma ya ci gaba da zama. Qin daya ce daga cikin amsa guda biyu, Kuma model ya bayyana cewa: **Kar a sake tambaya** shine karshe, yayin da **Ba yanzu** ya ƙi wannan lokacin kuma ya ce samfurin na iya sake tambaya daga baya. Ana adana ƙima ta ƙarshe akan aikin kuma mai watsa shiri ya aiwatar da shi: ba a taɓa halitta wani dutse ga hanya ko wani abu a ƙarƙashinsa ba. kuma rundunar da aka ƙi ta zama ƙaƙƙarfar ƙa'idar da ta rufe reshen yanki. An jera tubalan a cikin Izini kuma ana iya ɗaga su a can, saboda yanke shawara ba tare da wata hanya ba tarko ce maimakon zaɓi.

An ƙi buƙatar wani abu da akwatin yashi ya riga ya kasance tare da bayani. Babu hanyar amincewa ta atomatik, saboda amincewar shiru zai zama yarda mai aiki bai taɓa bayarwa ba.

DeepCode yawanci yana sanya iyaka na daƙiƙa 60 akan kowane kiran kayan aiki MCP. Tambayar ita ce tattaunawa, don haka facin lokacin aiki `runtime/bin/patch-deepcode-mcp-timeout.mjs` yana keɓance izini da kayan aikin samfoti daga wannan iyaka; duk wani kira na MCP yana kiyaye shi. Faci iri ɗaya yana cire waɗannan kayan aikin gaggawa daga `getTrailingPendingToolCallMessage`, don haka tattaunawar da aka dawo tana ɗaukar kiran gaggawar da ba a amsa a baya kamar yadda aka katse ba maimakon sake gudanar da shi. Gadar tana jiran amsa a cikin kiran guda ɗaya, sai juyowar da aka katse ta aika `notifications/cancelled`, wanda ya janye buƙatar don haka buɗaɗɗen ba zai iya wuce lokacinsa ba. `PENDING` da `deepsand_check_request` sun kasance faɗuwar baya don jinkirin amsa da kuma abubuwan da aka dawo dasu.

## Gyaran sirri

`deepsand_core::redaction` yana gina madaidaicin ma'auni daga sirrin aikin, maɓalli mai faɗin ƙa'idar da mabuɗin aikin kansa. Ya yi daidai da ɗanyen ƙimarsa, sigar sa ta JSON-cece da sifofin URL/rubutun sa, mafi tsayi da farko, kuma yayi watsi da ƙimar da ta gaza haruffa takwas.

Mai watsa shiri yana amfani da shi zuwa fayilolin rubutu da ya kwafa cikin akwatin yashi. Fayilolin da ke cikin filin aiki ba su taɓa sake rubutawa ba. Hoton `runtime/bin/patch-deepcode-redact-model.mjs` nannade DeepCodeOpenAI `fetch`, karanta `deepsandRedactionNames` daga abin da aka samar `settings.json`, kuma yana sake rubutawa kawai jikin buƙatar kafin TLS. Ba a taɓa taken izini ba, saboda shine abin da ke tabbatar da kiran ƙirar.

Wannan rage haɗari ne, ba iyaka ba. Ba ya rufe dabi'u da aka canza, gajerun dabi'u, fayilolin binary ko matsawa, wani abokin ciniki na HTTP, ko mai bayarwa wanda ya riga ya ga juyi a baya. `PENDING` da ikon sarrafa izini sun kasance daban-daban sarrafawa.

## Sadarwar sadarwa

Manufar hanyar sadarwa tana da hanyoyi guda huɗu:

| Yanayin | Hali |
| --- | --- |
| `none` | Ƙarshen ƙirar ƙirar kawai ta hanyar Deepsand egress proxy. |
| `allowlisted` | Ƙarshen ƙirar ƙirar, wakili, da runduna mai suna, adireshi da tashoshin jiragen ruwa. |
| `internet` | Samun damar Intanet, tare da toshe kewayon gida da na sirri a cikin akwati. |
| `full` | Samun damar Intanet ba tare da toshe cibiyar sadarwar gida ba. |

Ana warware shigarwar sunan mai masauki ta hanyar wakili, wanda ya ƙi masu zaman kansu, madauki, hanyar haɗin gida da sakamakon da aka tanada. Ana aiwatar da shigar da adireshi kai tsaye ta kwantena, wanda shine abin da ke barin abokin ciniki na bayanai ko wasu shirye-shiryen da ba na HTTP ba. Ana buga tashar jiragen ruwa mai suna akan madaidaicin madaidaicin kawai.

## Sirri da sabuntawa

Ana rufaffen sirri yayin hutawa tare da maɓalli da ke riƙe da maɓallan tsarin aiki. Ana wuce su zuwa akwati ta hanyar fayil ɗin yanayi, ba a matsayin ƙimar layin umarni ba, kuma ana allura kawai lokacin da akwatin yashi ya fara.

Sakin yana gina tabbatar da sabunta sa hannu kafin saka su. Ba a taɓa adana maɓallin sa hannu a ma'ajiyar.

## Layin umarni

`deepsandctl` yana samar da saman mara kai:

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` yana buga ainihin `docker run` argv ba tare da fara akwati ba, wanda ke da amfani don sake duba tsarin da aka canza.

## Kara karantawa

- [Cikakken samfurin tsaro](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Bayanan gine-gine](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Yadda akwatin yashi ke aiki](./security)
