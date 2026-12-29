---
title: Bawo ni apoti iyanrin ṣe n ṣiṣẹ
description: Kini Deepsand fi agbara mu, kini o pinnu, ati kini apoti iyanrin ko le de ọdọ.
---

# Bawo ni apoti iyanrin ṣe n ṣiṣẹ

Ni awọn ofin itele: oluranlọwọ le ṣiṣẹ ninu iṣẹ akanṣe ti o yan ati ninu awọn folda ti o fọwọsi, ati pe ko si ibomiiran lori kọnputa rẹ.

DeepsandIleri dín ati idanwo: apoti iyanrin le de ọdọ itọsọna iṣẹ akanṣe ati awọn ilana ti o funni ni gbangba, kii ṣe nkan miiran.

## Ààlà

Eiyan naa ko ni wiwo ti eto faili agbalejo miiran ju awọn agbeko dè Deepsand yan. Awọn ipa-ọna agbalejo miiran ko si ninu aaye orukọ oke ti eiyan, nitorinaa ko si faili agbalejo lati salọ si.

Ohun gbogbo miiran ti a ṣalaye nibi ni aabo ni ijinle lori oke ti aala naa.

## Ohun ti a fi agbara mu

- Nikan aaye iṣẹ ati awọn ifunni ti o fojuhan ni a gbe soke lati ọdọ agbalejo naa.
- Idahun spool ati iwe ilana ipinlẹ ti wa ni gbigbe kika-nikan.
- Awọn ibọsẹ igba-akoko apoti jẹ kọ nipasẹ orukọ.
- Eto faili gbongbo eiyan jẹ kika-nikan, pẹlu awọn ọna ṣiṣe faili igba diẹ fun `/tmp` ati `/run`.
- Awọn ọna asopọ aami jẹ ipinnu ṣaaju ki o to ṣayẹwo ọna kan, nitorinaa ọna asopọ ko le ṣe iyipada ibi-afẹde eewọ.
- Awọn anfani ti lọ silẹ ṣaaju ṣiṣe DeepCode, ati `no-new-privileges` idilọwọ wọn lati a gba pada.

## Awọn ọna nẹtiwọki

| Ipo | Ohun ti o faye gba |
| --- | --- |
| Ko si | Ojuami ipari awoṣe nikan nipasẹ aṣoju Deepsand. |
| Akosile | Ojuami ipari awoṣe, aṣoju, ati awọn agbalejo tabi awọn adirẹsi lori atokọ iyọọda. |
| Ayelujara | Wiwọle Intanẹẹti, pẹlu agbegbe ati awọn sakani ikọkọ ti dina mọ inu eiyan naa. |
| Ni kikun | Wiwọle Ayelujara laisi bulọki-nẹtiwọọki agbegbe. Lo nikan nigbati apoti iyanrin nilo nitootọ nẹtiwọki agbegbe rẹ. |

Orukọ ogun ti a gba laaye lọ nipasẹ aṣoju, eyiti o pinnu orukọ funrararẹ ati kọ abajade ni aaye adirẹsi ikọkọ. Adirẹsi ti a gba laaye ni a gba laaye taara nipasẹ awọn ofin eiyan, nitori alabara data tabi eto miiran ti kii ṣe HTTP ko le lo aṣoju naa. A ibudo ti a npè ni ni ohun titẹsi ti wa ni tun atejade lori awọn ogun ká loopback, ko lori gbogbo ni wiwo.

## Awọn awotẹlẹ jẹ data, kii ṣe koodu

Nigbati oluranlọwọ ba ṣafihan awotẹlẹ HTML tabi aworan kan, akoonu naa jẹ ifọwọsi lori agbalejo ṣaaju ki window naa rii. HTML naa ti di mimọ, awọn iwe afọwọkọ ati awọn ọna asopọ kuro, ati pe o ti ṣe ni iframe pẹlu ṣofo `sandbox` abuda ati ilana `default-src 'none'` tirẹ. JavaScript ko ṣiṣẹ, ati awotẹlẹ ko le fifuye awọn orisun nẹtiwọki tabi ka awọn faili ogun.

Aworan kan gbọdọ yanju inu `/workspace` tabi ẹbun kan, jẹ PNG, JPEG, GIF tabi faili WebP ti a mọ, ki o si kọja si window bi data dipo ọna ogun. Carousel kan kan afọwọsi kanna si gbogbo ifaworanhan ati pe o ni opin iwọn lapapọ.

Awọn bọtini, awọn aaye ọrọ, awọn aaye aworan, awọn aaye faili ati awọn fọọmu ibeere ti o dahun awotẹlẹ jẹ awọn iṣakoso agbalejo abinibi ni ita iframe. Oluranlọwọ ko le pese ipe pada tabi URL kan. Idahun awotẹlẹ jẹ data fun awoṣe, kii ṣe ẹbun igbanilaaye: ko le ṣafikun oke kan, gba agbalejo kan tabi ṣafihan aṣiri kan. Pipade ati ìdènà ni awọn ipinnu wiwo; ìdènà pa agbara ifihan kuro fun iṣẹ akanṣe naa. **Pari oluranlowo run** jẹ iṣẹ oniṣẹ agbegbe, kii ṣe idahun tabi ẹbun: o tilekun ibeere naa o firanṣẹ Esc kanna ni idalọwọduro bi ebute naa.

Awọn idari-atunwo iṣẹ jẹ ohun ini-ogun ni ọna kanna. Fun atunyẹwo iṣẹ-ṣiṣe aworan, Oluranlọwọ n pese id iṣẹ-ṣiṣe nikan; Deepsand ṣe awọn bọtini ti o wa titi **Samisi pe iṣẹ-ṣiṣe ti pari** ati **Samisi iṣẹ ko pari** pẹlu awọn aami ti o wa titi ati awọn awọ, ati kọ eyikeyi aami, awọn awọ, awọn aaye abajade tabi awọn iṣe bọtini afikun lati ọdọ oluranlọwọ. Titẹ naa ṣe imudojuiwọn atokọ iṣẹ akanṣe lori agbalejo naa: pari iṣẹ ṣiṣe, ati pe ko pari o jẹ ki o ṣii ati kọ ohun elo ipari ti apoti iyanrin fun iṣẹ yẹn titi ti ifọwọsi nigbamii. Eto imulo ipari iṣẹ-ṣiṣe (fun iṣẹ-ṣiṣe tabi aiyipada agbaye) jẹ ofin iṣan-iṣẹ oniṣẹ ti a fi ipa mu nipasẹ agbalejo, ko kan sandbox agbara; Titẹ-atunyẹwo iṣẹ-ṣiṣe ko funni ni folda kan, ibi nẹtiwọki, a ọpa tabi a ìkọkọ.

Aworan ati awọn ikojọpọ aaye faili lọ nipasẹ ọna asomọ kanna bi awọn silẹ ebute: faili ti o wa ninu `/workspace` tabi fifun ni orukọ ni aaye, faili ita nilo ijẹrisi ṣaaju ki o to daakọ, ati ki o nikan sandbox ona de awoṣe. Lakoko ti awotẹlẹ kan di apoti iyanrin duro duro, agbalejo thaws awọn eiyan kan fun awọn ti ẹda ati ki o danuduro o lẹẹkansi; oluranlowo Tan si maa wa dina lori igarun ti ko dahun. Lẹẹmọ tabi awọn baiti ti o ti gbe ti wa ni capped ni 25 MB, ati awọn faili ti o tobi tẹle ìmúdájú kanna ati jubẹẹlo-fipamọ awọn ofin apejuwe ni isalẹ.

Agbejade ti o tun pada jẹ faili ibeere kanna ati lọ nipasẹ afọwọsi kanna ati ọna idahun. Awọn `deferred` asami ti kọ nipasẹ awọn ogun ni ipinle liana, eyi ti awọn sandbox ri kika-nikan; faili ìbéèrè ko le beere rẹ. Sisisẹsẹhin idahun sọ fun awoṣe ti o tun pada lati gba pẹlu `deepsand_check_request`; ko funni ni nkankan funrararẹ. Sisisẹsẹhin naa ti wa silẹ ni kete ti CLI ko ṣiṣẹ, ati titẹ titẹ sii duro titi yoo fi pari.

## Awọn folda ti o so

Sisọ folda kan jẹ ipinnu oniṣẹ ti o han gbangba, kii ṣe nkan ti awoṣe le ṣe okunfa funrararẹ. Ifọrọwerọ naa nfunni ni ẹbun kika, ẹbun kika/kikọ, ẹda kan sinu folda ti nwọle fun igba diẹ ti apoti iyanrin, tabi fagilee.

Ẹbun kan lọ nipasẹ canonicalization kanna, Awọn sọwedowo ipa-ọna dina ati eto imulo bi eyikeyi itọsọna pinpin miiran, ati pe o le tun apoti iyanrin bẹrẹ ki oke tuntun le ṣafikun. Ẹda kan lọ si `/tmp/deepsand-incoming`, eyiti o wa ni ita gbogbo awọn oke ti o sọnu nigbati a ṣe atunda eiyan naa. Awọn aami aami ati awọn faili pataki ti wa ni fo, ẹda naa ni opin, ati pe awoṣe gba awọn ipa-ọna apoti iyanrin ju awọn ọna ogun lọ. Ifagile so ohunkohun ko si fi tọ tabi igarun silẹ bi o ti jẹ.

Faili kan ti o ju silẹ loke 64 MiB ni a daakọ si `/home/deepcode/.deepcode/attachments` ni iwọn didun ipinle ti o ṣe atilẹyin disk apoti iyanrin dipo ti Ramu-ti o ṣe afẹyinti `/tmp`, nitorina ikojọpọ ti o tobi pupọ ko le mu iranti eiyan kuro. Awọn faili ni tabi loke 128 MiB tun nilo ijẹrisi iwọn ṣaaju ki o to daakọ eyikeyi awọn baiti, ati faili ti o tobi mejeeji ati lati ita ise agbese na ni idaniloju lẹẹkan ni ajọṣọ kanna. Ko si ibi-ajo ti o wa ninu iṣẹ akanṣe tabi fifunni, ati pe ko ṣe afihan ọna ogun si awoṣe naa.

## Iyipada ikoko

Ṣaaju ki ibeere awoṣe kan lọ kuro ni apoti iyanrin, Deepsand rọpo awọn iye aṣiri iṣẹ akanṣe ti a mọ ati awoṣe API bọtini ninu ara ibeere pẹlu `[SECRET REDACTED]`. O tun ṣe atunṣe awọn iye wọnyẹn lati awọn faili ọrọ ti awọn ẹda agbalejo sinu apoti iyanrin, nitorinaa silẹ `.env`, JSON tabi log ko ni gbe iwe-ẹri sinu ibaraẹnisọrọ lairotẹlẹ. Awọn faili ti o wa tẹlẹ ninu iṣẹ naa ko ni tunkọ rara.

Eyi jẹ idinku ijamba, kii ṣe aala aṣiri. O baamu awọn iye deede ati wọpọ wọn JSON tabi awọn koodu koodu URL; o le padanu iye ti o pin, yipada tabi yipada ni ọna miiran, iye ti o kuru ju awọn ohun kikọ mẹjọ lọ, alakomeji tabi awọn faili fisinuirindigbindigbin, ati ijabọ oluranlowo firanṣẹ nipasẹ alabara ti o yatọ. Ko yipada akọsori Aṣẹ ti o jẹri ipe awoṣe naa.

## Ohun ti o pinnu

Deepsand ko funni ni iwọle laifọwọyi. Ibeere kan de ọdọ rẹ pẹlu ọna, agbalejo, irinṣẹ tabi orisun ti o n beere fun, ati pe apoti iyanrin duro ni idaduro titi iwọ o fi pinnu.

Ibere fun ohun kan ti apoti iyanrin ti ni tẹlẹ ni a kọ pẹlu alaye, nitori gbigba aye laifọwọyi yoo jẹ ifọwọsi ti o ko fun rara. Ohunkohun ti o ni inira ba de ọdọ rẹ.

## Ohun ti o ko ni aabo lodi si

- Olupese awoṣe le wo akoonu ti o firanṣẹ si.
- Awọn faili ti o gbe sinu aaye iṣẹ han si apoti iyanrin ati pe o le yipada tabi paarẹ.
- Ohun elo aiṣedeede tabi itọnisọna awoṣe le tun beere fun iraye si. Ipinnu naa jẹ tirẹ.
- Docker funrararẹ wa ni ita aala. Jeki Docker Desktop ati imudojuiwọn ẹrọ iṣẹ agbalejo.

## Ka siwaju

Awoṣe aabo ni kikun, pẹlu awọn idanwo ti o sọ ohun-ini kọọkan, wa ni [docs/AABO.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

Awọn faaji ti wa ni apejuwe ninu [docs/ARCHITECTURE.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
