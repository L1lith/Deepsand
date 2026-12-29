---
title: Sob o capô
description: >-
  Arquitetura, isolamento, fluxo de permissão, rede e ferramentas de linha de comando por trás de
  Deepsand.
---

# Sob o capô

Esta página é para desenvolvedores que desejam conhecer o formato técnico do sistema. Se você está procurando uma explicação em linguagem simples, comece com [O que é Deepsand?](./what-is-deepsand).

## Arquitetura

Deepsand é um aplicativo de desktop Tauri com três camadas principais:

- **A janela** é uma interface SolidJS. Ele renderiza o estado e envia intenções; não decide a política.
- **A camada Tauri** expõe comandos de desktop e traduz a mesma superfície de comando para um servidor HTTP de loopback para clientes remotos.
- **`deepsand-core`** é dono das regras. A validação de caminho, o plano `docker run`, o corretor de permissão, o proxy de saída, o armazenamento secreto criptografado e o armazenamento de estado residem todos lá.

O aplicativo de desktop e o driver de linha de comando `deepsandctl` usam o mesmo núcleo, portanto, não podem se separar em uma decisão de segurança.

## Visualizações do agente

A ponte MCP expõe duas ferramentas de exibição quando o modo resolvido do projeto as habilita: `deepsand_present_html` para uma página estática e `deepsand_show_image` para uma imagem ou carrossel. `deepsand_core::presentation` é a porta entre o agente e a janela privilegiada.

O módulo limpa HTML, constrói o documento iframe e seu CSP, resolve caminhos de imagem dentro de `/workspace` ou de uma concessão, verifica o formato da imagem e o tamanho total, e valida a resposta da ação. A janela renderiza o HTML em um iframe de sandbox vazio e renderiza ações nativamente fora dele. Ambas as ferramentas aceitam os mesmos controles nativos: `actions` para botões e campos de texto, e `questions` como abreviação para um comentário opcional ou uma série de perguntas. Uma resposta de apresentação carrega quaisquer valores digitados, o índice da imagem selecionada e a contagem para um carrossel, e são dados para o modelo e não uma decisão de permissão.

As ferramentas de exibição são recursos de três estados por projeto (Padrão/Ativado/Desativado) e não fazem parte da fila de solicitação de permissão. `Default` resolve primeiro através dos padrões globais personalizados e depois dos padrões integrados de Deepsand; o padrão integrado da exibição de imagens está ativado e as visualizações de HTML estão desativadas. Uma resposta explícita do projeto vence ambos. O bloqueio armazena o recurso desabilitado para o projeto e responde imediatamente a qualquer apresentação em espera.

`deepsand_show_image` também aceita `task_review: { task_id }` para uma tarefa ativa. O validador de argumentos aceita apenas `task_id`; rótulos, cores, campos de resultado, sinalizadores de aprovação e ações de botão ao lado são recusados. A janela renderiza botões fixos de conclusão de propriedade do host, e `validate_answer_with_task_review` requer o resultado enviado pelo host (`complete` ou `not_complete`) enquanto rejeita um ID de ação fornecido pelo agente. O anfitrião aplica a decisão através de `complete_task` ou `decline_task`, reescreve o instantâneo da tarefa e retorna `task_review: { task_id, outcome }` para a ponte.

## Tarefas, subagentes e política de conclusão

As tarefas do projeto residem em `crates/deepsand-core/src/tasks.rs` como uma lista `Project::tasks` limitada com quatro estados persistentes (`pending`, `submitted`, `waiting`, `done`) e campos aditivos para propriedade, resultados, pular estado, anexos e substituições de conclusão. A ponte MCP expõe a fila através de `deepsand_tasks_list`, `deepsand_task_claim`, `deepsand_task_add`, `deepsand_task_complete`, `deepsand_task_skip`, `deepsand_task_ask` e `deepsand_suggest_tasks`. As ferramentas de tarefas mutantes publicam um arquivo de ação em `requests/tasks/`; o observador do corretor o valida, aplica através de `Store::apply_task_action`, reescreve `state/tasks.json` e escreve um resultado em `responses/tasks/`. Estas são operações de dados: elas nunca abrem uma caixa de diálogo de permissão, nunca congelam a sandbox e nunca se tornam uma permissão.

A aprovação de conclusão é uma regra do operador com um padrão global (`AppSettings::task_completion_policy`, padrão `silent`) e uma substituição opcional por tarefa (`TaskItem::completion_policy`, `None` herda). `Store::apply_task_action` passa o padrão global para `tasks::apply_action`, que recusa o `deepsand_task_complete` do sandbox quando a política efetiva é `image-approval` e aponta o modelo para `deepsand_show_image` com `task_review`. Um sinalizador `review_declined` bloqueia a conclusão após uma decisão **Marcar tarefa como não concluída** até que uma revisão posterior a aprove. A ação **Marcar como concluído** do próprio operador e os botões de revisão de tarefas ignoram a política do agente porque são ações do host. `TaskSnapshot` carrega `default_completion_policy` mais a substituição de cada tarefa para que a ponte possa mostrar a regra efetiva; alterar a configuração global ressincroniza o instantâneo de cada projeto.

DeepCode 0.8 executa subagentes como sessões dentro do mesmo processo CLI. `runtime/bin/patch-deepcode-agents.mjs` publica a árvore do agente e os feeds de transcrição recentes limitados a `requests/activity/agents.json` e `requests/activity/feeds/<sessionId>.json`; o host os valida como dados de sandbox não confiáveis. A guia **Agentes** renderiza a árvore e os feeds somente leitura e grava uma solicitação de foco no sandbox somente leitura `state/agents/focus.json`, que o observador de foco do CLI valida em sua árvore ativa. A guia Agentes e a guia Terminal compartilham uma sessão CLI e um PTY; focar um subagente diferente muda a visualização em vez de iniciar um segundo agente.

## Aparência e som

As configurações de tema e som são campos `AppSettings` aditivos com padrões que preservam o tema Midnight ou silêncio. Os temas são CSS somente para janelas e camadas de tela: Bolhas Frutiger Aero, a tela T-Rex Runner e a cena Vaporwave são decorativas, pode ser desativado com movimento do tema, e não afeta a caixa de areia, montagens, política de rede ou seleção de ferramentas. A tela do T-Rex se dimensiona para pixels inteiros do dispositivo a partir de uma grade de 4 pixels CSS e desativa os filtros de pano de fundo na sobreposição do terminal para que as bordas do sprite permaneçam nítidas na escala de exibição fracionária Windows. Os efeitos sonoros são reproduzidos pela janela a partir de predefinições integradas ou áudio carregado armazenado no diretório de dados de Deepsand; elas são preferências de notificação e nunca ultrapassam os limites da sandbox.

## Um projeto, um contêiner

Cada projeto recebe seu próprio contêiner Docker e seu próprio volume de estado. O diretório do projeto é montado em `/workspace`; outros diretórios de host exigem concessões explícitas.

`policy::plan_run` cria o argumento `docker run` completo em um só lugar. A guia Atividade mostra esse plano exato, incluindo montagens, recursos, modo de rede e caminhos somente leitura.

O contêiner é deliberadamente restrito:

- O sistema de arquivos raiz é somente leitura, com montagens tmpfs dimensionadas para `/tmp` e `/run`.
- O spool de resposta e o diretório de estado são montados como somente leitura.
- Os soquetes de tempo de execução do contêiner são rejeitados por nome.
- Os recursos são eliminados antes da execução de DeepCode, e `no-new-privileges` está definido.
- Soquetes de tempo de execução de contêiner e outras montagens proibidas falham no fechamento em vez de produzir um plano mais fraco.

## Solicitações inativas, suspensas e restauradas

A ociosidade é uma decisão de recursos em `deepsand_core::idle`, não de segurança. Cinco minutos tranquilos pausam o contêiner; trinta minutos tranquilos com cada sandbox já pausada Docker Desktop. A primeira etapa necessita do relógio silencioso do operador e do relatório de atividades escrito por `runtime/bin/patch-deepcode-activity.mjs`. Um pop-up pendente usa o próprio RFC 3339 `created_at` da solicitação como relógio quando o operador está quieto, e `note_popup_activity` redefine o relógio no ponteiro ou nos eventos principais dentro de um pop-up. Evidências ausentes, obsoletas ou ocupadas significam que a sandbox permanece ativa.

Os caminhos de saída explícitos reutilizam o mesmo mecanismo. Com `AppSettings::stop_docker_on_quit` ativado - o padrão - Sair para a área de trabalho, a bandeja está encerrada, e um fechamento de janela real solicita uma parada Docker Desktop; `shutdown_cleanup` afirma que solicita uma vez, depois de cada sessão e o órfão se foi, e recusa quando a sonda não está Docker Desktop ou o inventário do contêiner não está vazio, porque `docker desktop stop` encerra todos os contêineres da máquina. A solicitação é um sinalizador em vez de um gancho de saída, portanto, uma reinicialização da atualização nunca a define. Uma espera de quinze segundos limita a parada, e o mesmo marcador `idle-docker-stopped` faz o próximo relatório de lançamento `idle_sleep` e inicia Docker Desktop na primeira execução.

Antes de uma sessão inativa ser interrompida, `stop_broker` grava seus ids de solicitação não respondidos em um arquivo secundário `deferred-requests.json` somente de host. Os arquivos de solicitação permanecem no spool. Na próxima execução, a última conversa é retomada, o corretor anuncia novamente cada solicitação com `deferred: true`, e `deepsand_check_request` continua sendo o coletor. Responder a um pop-up restaurado coloca um prompt de repetição na fila; uma vez que CLI está em um prompt de não ocupado, o host o envia como um novo usuário. A chamada MCP suspensa em si não é reproduzida. Um arquivo de solicitação não pode reivindicar `deferred`, e o arquivo secundário reside no diretório de estado, que o sandbox vê como somente leitura.

O relatório de atividades também traz `turnBusy`, separado de `busy`: `busy` inclui processos em segundo plano, enquanto `turnBusy` os exclui, e `promptReady`, o que é verdade apenas quando uma sessão retomada termina de carregar e a entrada do prompt é a superfície ativa. Um replay aguarda `turnBusy` para limpar e `promptReady` (limitado), portanto, um servidor de desenvolvimento deixado em execução não interrompe a resposta na fila e um TUI carregado pela metade ou um formulário de pergunta nativo nunca é confundido com um prompt pronto. `spawn_session` marca qualquer solicitação já no spool como adiada antes que o novo CLI exista, portanto, uma falha que nunca foi executada `stop_broker` ainda fornece a resposta do operador como uma repetição. O patch de tempo limite MCP também filtra as chamadas da ferramenta de prompt Deepsand do lote pendente final de DeepCode na retomada, portanto, o prompt restaurado não é executado novamente e reaberto após o operador respondê-lo.

## Inicialização, continuação automática e limpeza de contêiner

Se um projeto começa no lançamento (`auto_resume_on_launch` / por projeto `resume_on_launch`) e se um início continua sua conversa (`auto_continue_on_start`, ativado por padrão, com uma substituição por projeto) são decisões separadas. Quando `--last` é usado, o caminho inicial lê DeepCode `sessions-index.json` do volume de estado através de `Docker::volume_session_index` (um contêiner descartável `/bin/cat` somente leitura), seleciona a entrada com maior `updateTime` e aplica `deepsand_core::deepcode_state::auto_continue_skip`. Somente `processing`, `pending` e `failed` obtêm `/continue`; `completed`, `interrupted` e os estados de espera do operador não, e um índice ilegível pula em vez de adivinhar. Uma resposta pop-up restaurada, uma solicitação deixada no spool, ou um marcador `manual-stop.json` (definido por Ctrl+T, Esc, Parar, ou encerrar um prompt da GUI) também ignora o prompt sintético. Um prompt restaurado ou resposta pop-up é enviado apenas quando `promptReady` relata que a entrada do prompt está pronta, com o texto e Enter enviados separadamente e uma nova tentativa limitada se CLI os unir.

A limpeza do contêiner é serializada em relação às inicializações. A limpeza órfã de inicialização e a varredura periódica são ignoradas enquanto `AppState::any_starting()` mantém `begin_start`, e ambos usam `AppState::cleanup_gate` antes de verificar novamente; o caminho inicial mantém esse portão em torno de `check_host_sharing`. Remover um contêiner montado em bind enquanto a sonda de compartilhamento executa `docker create` + `docker cp` pode bloquear a camada de compartilhamento de arquivos de Docker Desktop, e o tempo limite da sonda deixaria outro contêiner obsoleto para o próximo lançamento. `Docker::remove_container` retorna se o contêiner realmente desapareceu e uma remoção com falha interrompe a varredura em vez de gastar uma trela por contêiner.

## Anexos, integridade do host e entrada do terminal

`attachments::dropped_file_dir` é a única regra para onde um arquivo descartado é copiado: arquivos pequenos vão para `/tmp/deepsand-incoming` com suporte de RAM, enquanto os arquivos acima de `TMPFS_ATTACHMENT_MAX_BYTES` (64 MiB) vão para `/home/deepcode/.deepcode/attachments` no volume de estado persistente para que um upload grande não possa esgotar a memória do contêiner. Arquivos com 128 MiB ou mais são retornados para confirmação primeiro, e um aviso de projeto externo e de arquivo grande são combinados em uma caixa de diálogo. Carregamentos em um pop-up pausado descongelam o contêiner apenas para a cópia do host; bytes colados ou selecionados são limitados a 25 MB.

`runtime/bin/patch-deepcode-prompt-input.mjs` mantém um rascunho de prompt não enviado nas referências na navegação do histórico e analisa as sequências de exclusão modificadas do xterm para que `Ctrl+Delete` e `Ctrl+Backspace` excluam palavras inteiras no prompt e na visualização de resposta de texto livre. A janela adiciona uma barra de localização flutuante em `Ctrl+F` e roteia as teclas digitadas para o terminal, a menos que outra entrada de texto possua o teclado.

`deepsand_core::deepseek_pricing` possui a verificação de host oficial do DeepSeek e suas janelas de pico UTC nos dias da semana; `get_deepseek_pricing` resolve as credenciais de um projeto da mesma forma que um início, e o gráfico de cabeçalho converte essas janelas para a hora local. O marcador de pico e a formatação de 12 horas ficam na janela, portanto, nenhuma credencial extra do provedor ou solicitação de rede está envolvida.

Em Windows, `host_health.rs` lê o número da compilação, eventos recentes de desligamento inesperado e a última verificação de bug. `deepsandctl doctor` imprime-os, o aplicativo registra avisos na inicialização e mostra uma caixa de diálogo de aviso sem bloqueio abaixo da versão suportada de Docker Desktop.

Consulte [Recursos da área de trabalho](./desktop) para saber o comportamento voltado para o operador.

## Permissões

A sandbox pode solicitar mais acesso, mas não pode concedê-lo. Uma solicitação de permissão é gravada em um spool; o host broker o valida e pausa o contêiner. O operador vê a solicitação e decide.

A aprovação de uma solicitação de diretório recria o contêiner com a nova montagem de ligação e retoma a sessão. Uma recusa é uma de duas respostas, e o modelo é informado qual: **Não pergunte novamente** é final, enquanto **Agora não** recusa desta vez e diz que a modelo pode perguntar novamente mais tarde. Uma recusa final é armazenada no projeto e aplicada pelo host: nenhuma montagem é criada para o caminho ou qualquer coisa abaixo dele, e um host recusado torna-se uma regra de negação que cobre seus subdomínios. Os bloqueios estão listados em Permissões e podem ser removidos lá, porque uma decisão sem caminho de volta é uma armadilha e não uma escolha.

Um pedido de algo que o sandbox já possui é recusado com uma explicação. Não existe um caminho de aprovação automático, porque uma aprovação silenciosa seria um consentimento que o operador nunca deu.

DeepCode normalmente coloca um limite de 60 segundos em cada chamada de ferramenta MCP. Um prompt é uma conversa, portanto, o patch de tempo de execução `runtime/bin/patch-deepcode-mcp-timeout.mjs` isenta as ferramentas de permissão e visualização desse limite; todas as outras chamadas MCP a mantêm. O mesmo patch remove essas ferramentas de prompt de `getTrailingPendingToolCallMessage`, portanto, uma conversa retomada trata uma chamada de prompt não atendida anteriormente como interrompida, em vez de executá-la novamente. A ponte aguarda o atendimento na mesma chamada, e um turno interrompido envia `notifications/cancelled`, que retira a solicitação para que o pop-up não sobreviva ao seu turno. `PENDING` e `deepsand_check_request` continuam sendo o substituto para uma resposta tardia e para pop-ups restaurados.

## Redação secreta

`deepsand_core::redaction` cria uma correspondência de valor exato a partir dos segredos do projeto, da chave de modelo de todo o aplicativo e da substituição de chave do próprio projeto. Ele corresponde ao valor bruto, seu formato de escape JSON e seus formulários codificados em URL/formulário, o mais longo primeiro, e ignora valores menores que oito caracteres.

O host aplica-o aos arquivos de texto que copia para a sandbox. Os arquivos que já estão na área de trabalho nunca são reescritos. O `runtime/bin/patch-deepcode-redact-model.mjs` da imagem envolve o OpenAI `fetch` de DeepCode, lê `deepsandRedactionNames` do `settings.json` gerado, e reescreve apenas o corpo da solicitação antes do TLS. O cabeçalho Authorization permanece intacto, porque é o que autentica a chamada do modelo.

Isto é redução de acidentes, não um limite. Não cobre valores transformados, valores muito curtos, arquivos binários ou compactados, outro cliente HTTP ou um provedor que já tenha visto uma mudança anterior. `PENDING` e o tratamento de permissões permanecem controles separados.

## Rede

A política de rede tem quatro modos:

| Modo | Comportamento |
| --- | --- |
| `none` | Somente o endpoint do modelo por meio do proxy de saída Deepsand. |
| `allowlisted` | O endpoint do modelo, o proxy e hosts, endereços e portas nomeados. |
| `internet` | Acesso à Internet, com faixas locais e privadas bloqueadas dentro do contêiner. |
| `full` | Acesso à Internet sem bloqueio de rede local. |

Uma entrada de nome de host é resolvida pelo proxy, que recusa resultados privados, de loopback, de link local e reservados. Uma entrada de endereço é imposta diretamente pelo contêiner, que é o que permite a conexão de um cliente de banco de dados ou outro programa não HTTP. Uma porta nomeada é publicada somente no loopback do host.

## Segredos e atualizações

Os segredos são criptografados em repouso com uma chave mantida pelo keystore do sistema operacional. Eles são passados para o contêiner por meio de um arquivo de ambiente, nunca como um valor de linha de comando, e são injetados somente quando o sandbox é iniciado.

As compilações de versão verificam as atualizações assinadas antes de instalá-las. A chave de assinatura nunca é armazenada no repositório.

## Linha de comando

`deepsandctl` fornece a superfície sem cabeça:

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` imprime o argumento `docker run` exato sem iniciar um contêiner, o que é útil para revisar uma política alterada.

## Leia mais

- [O modelo de segurança completo](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Notas de arquitetura](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Como funciona a caixa de areia](./security)
