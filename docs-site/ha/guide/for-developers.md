---
title: Karkashin kaho
description: >-
  Gine-gine, keɓewa, kwararar izini, sadarwar sadarwar, da kayan aikin layin umarni da ke bayan
  Deepsand.
---

# Karkashin kaho

Wannan shafin na masu haɓakawa ne waɗanda ke son siffar fasaha na tsarin. Idan kuna neman bayanin bayyanannen harshe, fara da [Menene Deepsand?](./what-is-deepsand).

## Gine-gine

Deepsand app ne na tebur na Tauri tare da manyan yadudduka uku:

- **Tagan** sigar SolidJS ce. Yana sanya jihar kuma yana aika da niyya; ba ya yanke shawara.
- **Layer na Tauri** yana fallasa umarnin tebur kuma yana fassara saman umarni iri ɗaya zuwa uwar garken HTTP madauki don abokan ciniki masu nisa.
- **Saukewa: `deepsand-core`** ya mallaki dokoki. Tabbatar da hanyar, shirin `docker run`, dillali mai izini, wakili na egress, ɓoyayyen kantin sayar da sirri, da kantin kayan jihar duk suna zaune a wurin.

Aikace-aikacen tebur da direban layin umarni `deepsandctl` suna amfani da mahimmanci iri ɗaya, don haka ba za su iya karkata ba akan shawarar tsaro.

## Abubuwan samfoti na wakili

Gadar MCP tana fallasa kayan aikin nuni guda biyu lokacin da tsarin aikin ya ba su damar: `deepsand_present_html` don shafi mai tsayi da `deepsand_show_image` don hoto ɗaya ko carousel. `deepsand_core::presentation` ita ce kofa tsakanin wakili da taga mai gata.

Tsarin yana tsabtace HTML, yana gina takaddar iframe da CSP ɗin sa, yana warware hanyoyin hoto a cikin `/workspace` ko kyauta, duba tsarin hoton da jimillar girman, kuma yana tabbatar da amsar aikin. Tagan yana sanya HTML a cikin akwatin sandbox iframe kuma yana yin ayyuka na asali a wajensa. Duk kayan aikin biyu suna karɓar iko na asali iri ɗaya: `actions` don maɓalli da filayen rubutu, da `questions` azaman gajeriyar hannu don sharhin zaɓi ɗaya ko jerin tambayoyi. Amsar gabatarwa tana ɗaukar kowane nau'i nau'i, fihirisar hoto da aka zaɓa da ƙidaya don carousel, kuma bayanai ne don ƙirar maimakon yanke shawarar izini.

Kayan aikin nuni suna da iyawar jihohi uku na kowane aiki (Tsoffin / An kunna / An kashe) kuma ba sa cikin layin neman izini. `Default` yana warwarewa ta hanyar al'ada ta al'ada ta duniya ta farko da kuma na biyu na Deepsand da aka gina a ciki; Tsohuwar ginannen hoton hoton yana kunne kuma an kashe samfoti na HTML. Amsar aikin bayyane ta yi nasara akan duka biyun. Toshe ɗaya yana adana nakasassu don aikin kuma yana amsa kowane gabatarwar jira nan take.

## Aikin daya, kwantena daya

Kowane aikin yana samun nasa akwati Docker da juzu'in jiharsa. An ɗora littafin aikin a `/workspace`; sauran kundayen adireshi masu masaukin baki suna buƙatar tallafin fayyace.

`policy::plan_run` yana gina cikakken `docker run` argv a wuri guda. Shafin Ayyukan yana nuna ainihin shirin, gami da masu hawa, iyawa, yanayin cibiyar sadarwa da hanyoyin karantawa kawai.

An danne kwantena da gangan:

- Tushen tsarin fayil ana karantawa kawai, tare da girman tmpfs masu hawa don `/tmp` da `/run`.
- An ɗora spool mai amsawa da kundin adireshi na jihohi karatu-kawai.
- An ƙi soketsan lokacin kwantena da suna.
- Ana sauke iyakoki kafin DeepCode ya gudana, kuma an saita `no-new-privileges`.
- Wuraren lokacin kwantena da sauran tsaunukan da aka haramta sun kasa rufe maimakon samar da tsari mara ƙarfi.

## Rashin aiki, barci da buƙatun maidowa

Rashin zaman banza yanke shawara ne na albarkatu a cikin `deepsand_core::idle`, ba na tsaro ba. Minti biyar na shiru a dakata da akwati; Mintuna talatin shiru tare da kowane akwatin yashi da aka riga an dakatar da Docker Desktop. Matakin farko yana buƙatar shuruwar agogon mai aiki da rahoton ayyukan da `runtime/bin/patch-deepcode-activity.mjs` ya rubuta. Buga mai jiran aiki yana amfani da nasa RFC 3339 `created_at` a matsayin agogon sa lokacin da mai aiki yayi shuru, kuma `note_popup_activity` yana sake saita wannan agogon akan mai nuni ko abubuwan da suka faru a cikin popup. Rasa, datti ko shaida mai aiki yana nufin akwatin yashi ya tsaya a farke.

Hannun da aka bari a bayyane suna sake amfani da injin iri ɗaya. Tare da `AppSettings::stop_docker_on_quit` a kunne - tsoho - Bar zuwa Desktop, dakatar da tire, da ainihin taga kusa da buƙatar tsayawa Docker Desktop; `shutdown_cleanup` ya yi iƙirarin wannan buƙatar sau ɗaya, bayan kowane zama kuma maraya ya tafi, kuma ya ƙi lokacin da binciken ba Docker Desktop ba ne ko kuma kayan kwantena ba su da komai, saboda `docker desktop stop` yana ƙare kowane akwati a kan injin. Buƙatun tuta ne maimakon ƙugiya ta fita, don haka sabuntawa ba zai taɓa saita ta ba. Jiran daƙiƙa goma sha biyar ya ɗaure tasha, kuma alamar `idle-docker-stopped` iri ɗaya ta sanya rahoton ƙaddamarwa na gaba `idle_sleep` kuma ya fara Docker Desktop akan Gudun farko.

Kafin a dakatar da zaman zaman banza, `stop_broker` yana rubuta ids ɗin buƙatun sa wanda ba a amsa ba zuwa ga motar gefe `deferred-requests.json` mai masaukin baki kawai. Fayilolin buƙatun suna tsayawa a cikin spool. A Gudu na gaba za a ci gaba da tattaunawa ta ƙarshe, dillali ya sake sanar da kowace buƙata tare da `deferred: true`, kuma `deepsand_check_request` ya kasance mai tarawa. Amsa bayanan da aka dawo da su yana yin layukan sake kunnawa; da zarar CLI ya kasance a cikin gaggawar da ba ta aiki ba, mai watsa shiri yana ƙaddamar da shi azaman sabon juyowar mai amfani. Ba a sake kunna kiran MCP da aka dakatar ba. Fayil ɗin buƙata ba zai iya da'awar `deferred` ba, kuma motar gefe tana zaune a cikin kundin jaha, wanda akwatin yashi ke gani kawai karantawa.

Dubi [Fasalolin Desktop](./desktop) don yanayin fuskantar mai aiki.

## Izini

Akwatin yashi na iya neman ƙarin shiga, amma ba zai iya ba da shi ba. Ana rubuta buƙatar izini zuwa spool; dillalin mai watsa shiri ya inganta shi kuma ya dakatar da akwati. Mai aiki yana ganin buƙatar kuma ya yanke shawara.

Amincewa da buƙatun kundin adireshi yana sake ƙirƙirar akwati tare da sabon ɗaurin ɗaure kuma ya ci gaba da zama. Ƙi yana ɗaya daga cikin amsoshi biyu, kuma an gaya wa samfurin wanda: **Kar a sake tambaya** shine ƙarshe, yayin da **Ba yanzu** ya ƙi wannan lokacin kuma ya ce samfurin na iya sake tambaya daga baya. Ana adana ƙima ta ƙarshe akan aikin kuma mai watsa shiri ya aiwatar da shi: ba a taɓa yin wani dutse don hanya ko wani abu a ƙarƙashinsa ba, kuma wanda aka ƙi ya zama ƙa'idar ƙin yarda da ke rufe reshen yanki. An jera tubalan a cikin Izini kuma ana iya ɗaga su a can, saboda shawarar da ba ta da hanyar dawowa tarko ce maimakon zaɓi.

An ƙi buƙatar wani abu da akwatin yashi ya riga ya kasance tare da bayani. Babu hanyar amincewa ta atomatik, saboda amincewar shiru zai zama yarda mai aiki bai taɓa bayarwa ba.

DeepCode yawanci yana sanya iyakacin daƙiƙa 60 akan kowane kiran kayan aikin MCP. Mai sauri shine tattaunawa, don haka facin lokacin aiki `runtime/bin/patch-deepcode-mcp-timeout.mjs` yana keɓance izini da kayan aikin samfoti daga wannan iyaka; kowane kiran MCP yana kiyaye shi. Gadar tana jiran amsa a cikin kiran guda ɗaya, kuma juyowar da aka katse ta aika `notifications/cancelled`, wanda ya janye buƙatar don haka fitowar ba zai iya wuce lokacinsa ba. `PENDING` da `deepsand_check_request` sun kasance jagororin baya don jinkirin amsa da kuma abubuwan da aka dawo dasu.

## Gyaran sirri

`deepsand_core::redaction` yana gina madaidaicin ma'auni daga sirrin aikin, maɓalli mai faɗin ƙa'idar da mabuɗin aikin kansa. Ya dace da ɗanyen ƙimarsa, sigar sa ta tserewa JSON da sifofin URL/rubuɗe-haɗe, mafi tsayi da farko, kuma yayi watsi da ƙimar ƙasa da haruffa takwas.

Mai watsa shiri yana amfani da shi zuwa fayilolin rubutu da ya kwafi cikin akwatin yashi. Fayilolin da ke cikin filin aiki ba su taɓa sake rubutawa ba. Hoton `runtime/bin/patch-deepcode-redact-model.mjs` yana nannade DeepCode's OpenAI `fetch`, yana karanta `deepsandRedactionNames` daga `settings.json` da aka samar, kuma yana sake rubutawa kawai jikin buƙatar kafin TLS. Ba a taɓa taken izini ba, saboda shine abin da ke tabbatar da kiran ƙirar.

Wannan rage haɗari ne, ba iyaka ba. Baya rufe dabi'u da aka canza, gajerun dabi'u, fayilolin binary ko matsawa, wani abokin ciniki na HTTP, ko mai bayarwa wanda ya riga ya ga juyi a baya. `PENDING` da ikon sarrafa izini sun kasance daban-daban sarrafawa.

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

`deepsandctl` yana ba da saman mara kai:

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

- Saukewa: [Cikakken samfurin tsaro](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- Saukewa: [Bayanan gine-gine](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- Saukewa: [Yadda akwatin yashi ke aiki](./security)
