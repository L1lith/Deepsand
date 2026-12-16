---
title: Bawo ni apoti iyanrin ṣe n ṣiṣẹ
description: Ohun ti Deepsand fi agbara mu, kini o pinnu, ati kini apoti iyanrin ko le de ọdọ.
---

# Bawo ni apoti iyanrin ṣe n ṣiṣẹ

Ni awọn ofin itele: oluranlọwọ le ṣiṣẹ ninu iṣẹ akanṣe ti o yan ati ninu awọn folda ti o fọwọsi, ati pe ko si ibomiiran lori kọnputa rẹ.

Ileri Deepsand dín ati idanwo: apoti iyanrin le de ọdọ itọsọna iṣẹ akanṣe ati awọn ilana ti o funni ni gbangba, kii ṣe nkan miiran.

## Ààlà

Awọn eiyan ni o ni ko si wo ti awọn ogun filesystem miiran ju awọn dè gbeko Deepsand yàn. Awọn ipa-ọna agbalejo miiran ko si ninu aaye orukọ oke ti apoti, nitorinaa ko si faili agbalejo lati salọ si.

Ohun gbogbo miiran ti a ṣalaye nibi ni aabo ni ijinle lori oke ti aala naa.

## Ohun ti a fi agbara mu

- Nikan aaye iṣẹ ati awọn ifunni ti o fojuhan ni a gbe soke lati ọdọ agbalejo naa.
- Idahun spool ati iwe ilana ipinle ti wa ni agesin kika-nikan.
- Awọn ibọsẹ igba-akoko apoti jẹ kọ nipasẹ orukọ.
- Eto faili gbongbo eiyan jẹ kika-nikan, pẹlu awọn eto faili igba diẹ ti iwọn fun `/tmp` ati `/run`.
- Awọn ọna asopọ aami jẹ ipinnu ṣaaju ki o to ṣayẹwo ọna kan, nitorinaa ọna asopọ ko le ṣe iyipada ibi-afẹde eewọ.
- Awọn anfani ti lọ silẹ ṣaaju ṣiṣe DeepCode, ati `no-new-privileges` ṣe idiwọ wọn lati gba pada.

## Awọn ọna nẹtiwọki

| Ipo | Ohun ti o faye gba |
| --- | --- |
| Ko si | Nikan opin awoṣe awoṣe nipasẹ aṣoju Deepsand. |
| Akosile | Ojuami ipari awoṣe, aṣoju, ati awọn agbalejo tabi awọn adirẹsi lori atokọ iyọọda. |
| Ayelujara | Wiwọle Intanẹẹti, pẹlu agbegbe ati awọn sakani ikọkọ ti dina mọ inu eiyan naa. |
| Ni kikun | Wiwọle Ayelujara laisi bulọki-nẹtiwọọki agbegbe. Lo nikan nigbati apoti iyanrin nilo nitootọ nẹtiwọki agbegbe rẹ. |

Orukọ ogun ti a gba laaye lọ nipasẹ aṣoju, eyiti o pinnu orukọ funrararẹ ati kọ abajade ni aaye adirẹsi ikọkọ. Adirẹsi ti a gba laaye ni a gba laaye taara nipasẹ awọn ofin eiyan, nitori alabara data tabi eto miiran ti kii ṣe HTTP ko le lo aṣoju naa. A ibudo ti a npè ni ni ohun titẹsi ti wa ni tun atejade lori awọn ogun ká loopback, ko lori gbogbo ni wiwo.

## Awọn awotẹlẹ jẹ data, kii ṣe koodu

Nigbati oluranlọwọ ba ṣafihan awotẹlẹ HTML tabi aworan kan, akoonu naa jẹ ifọwọsi lori agbalejo ṣaaju ki window naa rii. HTML naa ti di mimọ, awọn iwe afọwọkọ ati awọn ọna asopọ ti yọkuro, ati pe o ti ṣe ni iframe pẹlu ẹda `sandbox` ti o ṣofo ati eto imulo `default-src 'none'` tirẹ. JavaScript ko ṣiṣẹ, ati awotẹlẹ ko le fifuye awọn orisun nẹtiwọki tabi ka awọn faili ogun.

Aworan kan gbọdọ yanju inu `/workspace` tabi ẹbun kan, jẹ PNG, JPEG, GIF tabi faili WebP ti a mọ, ati pe o kọja si window bi data dipo ọna ogun. Carousel kan kan afọwọsi kanna si gbogbo ifaworanhan ati pe o ni opin iwọn lapapọ.

Awọn bọtini, awọn aaye ọrọ, awọn aaye aworan, awọn aaye faili ati awọn fọọmu ibeere ti o dahun awotẹlẹ jẹ awọn iṣakoso agbalejo abinibi ni ita iframe. Oluranlọwọ ko le pese ipe pada tabi URL kan. Idahun awotẹlẹ jẹ data fun awoṣe, kii ṣe ifunni igbanilaaye: ko le ṣafikun oke kan, gba agbalejo kan tabi ṣafihan aṣiri kan. Pipade ati ìdènà ni awọn ipinnu wiwo; ìdènà pa agbara ifihan kuro fun iṣẹ akanṣe naa. **Pari oluranlowo run** jẹ iṣe oniṣẹ agbegbe, kii ṣe idahun tabi ẹbun: o tilekun ibeere naa o firanṣẹ Esc kanna ni idalọwọduro bi ebute naa.

Aworan ati awọn ikojọpọ aaye faili lọ nipasẹ ọna asomọ kanna bi awọn ebute ebute silẹ: faili kan tẹlẹ inu `/workspace` tabi ẹbun kan ti wa ni orukọ ni aaye, faili ita kan nilo ijẹrisi ṣaaju ki o to daakọ, ati pe awọn ọna apoti iyanrin nikan de awoṣe naa. Lakoko ti awotẹlẹ kan di apoti iyanrin ti o da duro, agbalejo naa yo apoti naa nikan fun ẹda yẹn o si da duro lẹẹkansi; oluranlowo Tan si maa wa dina lori igarun ti ko dahun. Lẹẹmọ tabi mu awọn baiti ti wa ni capped ni 25 MB, ati awọn ti o tobi awọn faili tẹle awọn kanna ìmúdájú ati jubẹẹlo-fipamọ awọn ofin apejuwe ni isalẹ.

Agbejade ti o tun pada jẹ faili ibeere kanna ati lọ nipasẹ afọwọsi kanna ati ọna idahun. Aami `deferred` ti kọ nipasẹ agbalejo ni itọsọna ipinlẹ, eyiti apoti iyanrin n rii kika-nikan; faili ìbéèrè ko le beere rẹ. Sisisẹsẹhin idahun sọ fun awoṣe ti o tun pada lati gba pẹlu `deepsand_check_request`; ko funni ni nkankan funrararẹ. Sisisẹsẹhin naa ti wa silẹ ni kete ti CLI ko ṣiṣẹ, ati titẹ titẹ sii duro titi yoo fi pari.

## Awọn folda ti o so

Sisọ folda kan jẹ ipinnu oniṣẹ ti o han gbangba, kii ṣe nkan ti awoṣe le ṣe okunfa funrararẹ. Ifọrọwerọ naa nfunni ni ẹbun kika, ẹbun kika/kikọ, ẹda kan sinu folda ti nwọle fun igba diẹ ti apoti iyanrin, tabi fagilee.

Ẹbun kan n lọ nipasẹ isọdọkan kanna, awọn sọwedowo-ọna dina ati eto imulo fifi sori ẹrọ bi eyikeyi itọsọna pinpin miiran, ati pe o le tun apoti iyanrin bẹrẹ ki a le ṣafikun oke tuntun naa. A daakọ lọ si `/tmp/deepsand-incoming`, eyi ti o wa ni ita gbogbo òke ati ki o farasin nigbati awọn eiyan ti wa ni tun. Awọn aami aami ati awọn faili pataki ti wa ni fo, ẹda naa ni opin, ati pe awoṣe gba awọn ipa-ọna apoti iyanrin ju awọn ọna ogun lọ. Ifagile so ohunkohun ko si fi tọ tabi igarun silẹ bi o ti jẹ.

Faili kan ti o ju silẹ loke 64 MiB ni a daakọ si `/home/deepcode/.deepcode/attachments` ni iwọn didun ipinlẹ ti o ni atilẹyin disk apoti iyanrin dipo `/tmp` ti Ramu ti o ṣe afẹyinti, nitorina ikojọpọ ti o tobi pupọ ko le mu iranti eiyan kuro. Awọn faili ni tabi loke 128 MiB tun nilo ìmúdájú iwọn ṣaaju ki o to daakọ eyikeyi awọn baiti, ati pe faili ti o tobi mejeeji ati lati ita iṣẹ akanṣe ni a fi idi mulẹ lẹẹkan ni ajọṣọrọsọ kanna. Ko si opin irin ajo ti o wa ninu oke iṣẹ akanṣe tabi ẹbun kan, ati pe ko ṣe afihan ọna ogun si awoṣe naa.

## Iyipada ikoko

Ṣaaju ki ibeere awoṣe kan lọ kuro ni apoti iyanrin, Deepsand rọpo awọn iye aṣiri iṣẹ akanṣe ti a mọ ati bọtini API awoṣe ninu ara ibeere pẹlu `[SECRET REDACTED]`. O tun ṣe atunṣe awọn iye wọnyẹn lati awọn faili ọrọ ti awọn ẹda agbalejo sinu apoti iyanrin, nitorinaa `.env` ti o lọ silẹ, JSON tabi log ko gbe iwe-ẹri sinu ibaraẹnisọrọ nipasẹ ijamba. Awọn faili ti o wa tẹlẹ ninu iṣẹ naa ko ni tunkọ rara.

Eyi jẹ idinku ijamba, kii ṣe aala aṣiri. O baamu awọn iye deede ati JSON ti o wọpọ tabi awọn koodu URL; o le padanu iye kan ti o pin, yipada tabi koodu ni ọna miiran, iye ti o kuru ju awọn kikọ mẹjọ lọ, alakomeji tabi awọn faili fisinuirindigbindigbin, ati ijabọ ti oluranlowo firanṣẹ nipasẹ alabara miiran. Ko yipada akọsori Aṣẹ ti o jẹri ipe awoṣe naa.

## Ohun ti o pinnu

Deepsand ko funni ni iwọle laifọwọyi. Ibeere kan de ọdọ rẹ pẹlu ọna, agbalejo, irinṣẹ tabi orisun ti o n beere fun, ati pe apoti iyanrin duro ni idaduro titi iwọ o fi pinnu.

Ibere ​​fun nkan ti apoti iyanrin ti ni tẹlẹ ni a kọ pẹlu alaye kan, nitori gbigba aye laifọwọyi yoo jẹ ifọwọsi ti o ko fun rara. Ohunkohun ti o ni inira ba de ọdọ rẹ.

## Ohun ti o ko ni aabo lodi si

- Olupese awoṣe le wo akoonu ti o firanṣẹ si.
- Awọn faili ti o gbe sinu aaye iṣẹ han si apoti iyanrin ati pe o le yipada tabi paarẹ.
- Ohun elo aiṣedeede tabi itọnisọna awoṣe le tun beere fun iraye si. Ipinnu naa jẹ tirẹ.
- Docker funrararẹ wa ni ita aala. Jeki Docker Desktop ati ẹrọ ṣiṣe ẹrọ imudojuiwọn.

## Ka siwaju

Awoṣe aabo ni kikun, pẹlu awọn idanwo ti o sọ ohun-ini kọọkan, wa ni [docs/AABO.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

Awọn faaji ti wa ni apejuwe ninu [docs/ARCHITECTURE.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
