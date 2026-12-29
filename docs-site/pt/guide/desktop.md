---
title: Recursos da área de trabalho
description: >-
  Visualizações de agentes e revisões de tarefas, a fila de tarefas e subagentes, temas e efeitos
  sonoros, encerrando uma corrida, retomando e continuando automaticamente projetos, desistir
  completamente, comportamento de inicialização e bandeja, atualizações, Docker Desktop recuperação
  e compartilhamentos, Compatibilidade Windows e acesso remoto.
---

# Recursos da área de trabalho

Esta página aborda recursos que serão úteis após a instalação do Deepsand. Se você ainda está configurando seu primeiro projeto, comece com [Começando](./getting-started).

As configurações são organizadas em guias: **Em geral**, **Tema**, **Agente**, **Caixa de areia**, **Credenciais**, **Efeitos sonoros**, **Acesso remoto** e **Atualizações**. As seções abaixo nomeiam a guia onde cada controle reside.

## Visualizações do agente

O assistente pode mostrar uma página ou imagem na própria janela do Deepsand em vez de descrevê-la apenas no terminal. O conteúdo é renderizado pelo host, não pela sandbox.

**A exibição de imagens está ativada por padrão** para novos projetos; **As visualizações HTML são opcionais**. Cada capacidade tem três respostas em **Ferramentas → Interface do agente**: **Padrão**, **Habilitado** e **Desabilitado**:

- **Visualizações HTML** — uma página estática para uma maquete, uma escolha de layout ou uma comparação visual.
- **Exibição de imagem** — uma imagem ou um carrossel de até 12 imagens do projeto ou de uma pasta compartilhada.

**Padrão** segue seu padrão global personalizado em **Configurações → Agente → Novos padrões de projeto**, então o padrão integrado de Deepsand (imagem ativada, HTML desativado). A escolha **Habilitado** ou **Desabilitado** do projeto vence. Os projetos existentes anteriores à introdução desta configuração mantêm a resposta que já tinham até que você a altere.

As ferramentas de catálogo usam a mesma resposta tripla. **Ferramentas → Configurar padrões globais…** define o padrão personalizado para cada ferramenta; novos projetos começam no Padrão, e a escolha Ativado ou Desativado do próprio projeto ainda vence.

### O que a visualização pode mostrar

Uma visualização HTML é higienizada no host. O JavaScript nunca é executado e a visualização não pode carregar páginas, formulários ou arquivos remotos do seu computador. Isso é deliberado: um agente deve ser capaz de mostrar um resultado sem receber um navegador ativo dentro da janela privilegiada.

Uma visualização de imagem aceita arquivos PNG, JPEG, GIF e WebP de `/workspace` ou de uma pasta compartilhada. O host valida o arquivo e envia os dados da imagem da janela, nunca um caminho do host. Um carrossel pode conter diversas imagens; use as setas, os pontos ou as teclas de seta esquerda e direita para navegar por eles.

### Botões, campos de texto, campos de imagem e campos de arquivo

Para uma visualização normal, o assistente pode adicionar botões, campos de texto, campos de imagem, campos de arquivo ou um pequeno formulário de pergunta abaixo da visualização. Esses controles são opcionais e o assistente escolhe seus rótulos. Um botão envia seu ID de ação; um campo de texto envia o que você digita. Uma resposta em carrossel também informa ao assistente qual imagem você estava vendo. Os botões de revisão de tarefas descritos abaixo são a única exceção: Deepsand possui esses controles.

Um **campo de imagem** abre o seletor de imagens nativo ou aceita um arquivo PNG, JPEG, GIF ou WebP descartado. Um **campo de arquivo** aceita qualquer arquivo. Qualquer um também pode aceitar uma pasta descartada: Deepsand pergunta se deve conceder acesso de leitura à pasta, conceda acesso de leitura/gravação, ou copie-o para a pasta de entrada temporária do sandbox. Um arquivo ou pasta dentro de `/workspace` ou uma concessão é nomeado onde o sandbox já o vê; qualquer coisa de outro lugar é copiada para `/tmp/deepsand-incoming` após a confirmação. Arquivos grandes seguem as regras do terminal: acima de 64 MiB, eles vão para a pasta de anexos com suporte de disco no volume de estado persistente da sandbox, em vez de `/tmp` com suporte de RAM, arquivos de 128 MiB ou maiores solicitam primeiro a confirmação do tamanho, e as perguntas externas e de arquivo grande são combinadas em uma caixa de diálogo quando ambas se aplicam. Os seletores e os bytes colados são limitados a 25 MB. Somente caminhos de sandbox são retornados ao modelo, nunca um caminho de host.

Tanto as visualizações HTML quanto as imagens também podem conter um **formulário de pergunta**: um comentário opcional ou uma pequena série de perguntas enviadas juntas. Cada pergunta recebe um rótulo nativo e um espaço reservado opcional ou campo multilinha fora da visualização. A resposta chega com o restante da resposta da apresentação; ainda são dados para o modelo, não uma decisão de permissão.

### Revisão de tarefa controlada pelo host

Quando uma imagem termina uma tarefa ativa, o assistente pode passar `task_review: { task_id }` para `deepsand_show_image`. Deepsand adiciona seus próprios botões fixos **Marcar tarefa como concluída** e **Marcar tarefa como não concluída** abaixo da imagem, com rótulos localizados e estilo fixo verde/vermelho. O assistente fornece apenas o ID da tarefa: não pode escolher seus rótulos, cores, resultado ou sinalizador de aprovação, e não pode adicionar ações de botão junto com uma revisão de tarefa (ainda pode fazer perguntas de feedback). Isto mantém os controles de decisão fora do alcance do assistente.

Seu clique atualiza a própria fila de tarefas:

- **Marcar tarefa como concluída** marca a tarefa concluída.
- **Marcar tarefa como não concluída** mantém a tarefa aberta e bloqueia a ferramenta de conclusão do próprio assistente para essa tarefa até que você aprove uma revisão posterior.

Uma tarefa pode exigir aprovação de imagem por tarefa ou por meio do padrão global em **Configurações → Agente → Conclusão da tarefa**. Consulte [Tarefas e aprovação de conclusão](#tasks-and-completion-approval). Uma resposta de revisão de tarefa ainda é um dado para o modelo e nunca concede acesso, uma pasta, um destino de rede ou um segredo.

As três respostas possíveis são:

- **Enviado** — você escolheu um botão ou enviou um campo. O assistente recebe a escolha e qualquer texto ou caminho de anexo. Com uma revisão de tarefa, a resposta traz sua decisão de tarefa e o host já atualizou a tarefa.
- **Fechado** — você descartou a visualização sem escolher. O assistente é orientado a não reabrir o mesmo.
- **Bloqueado** — você também desativou esse recurso de exibição para o projeto. Isso é definitivo para o projeto; ligue-o novamente em **Ferramentas** se mudar de ideia.

Uma prévia é **não é uma caixa de diálogo de permissão**. Responder nunca concede uma pasta, um destino de rede ou um segredo. Quando o assistente precisa de acesso, ele ainda usa a solicitação de permissão normal.

### Tela cheia, encerramento e bloqueio

Use o botão de quatro cantos para expandir uma visualização para toda a janela e o vermelho **×** para fechá-la. O menu **…** contém **Encerrar execução do agente** e **Bloquear para este projeto**.

**Fechar** descarta o pop-up e deixa o modelo continuar com o resultado. **Encerrar execução do agente** para a curva atual: Deepsand fecha a solicitação, descongela a sandbox se o pop-up a estiver segurando, e envia a mesma interrupção Esc do terminal. O projeto e seu contêiner continuam em execução. O bloqueio desativa o recurso de exibição do projeto, e isso é definitivo até você ativá-lo novamente em **Ferramentas**.

Deepsand lembra a tela inteira separadamente para visualizações e imagens HTML, então a próxima visualização do mesmo tipo abre do jeito que você a deixou pela última vez.

### Pop-ups restaurados

Uma solicitação de permissão ou visualização não respondida não é descartada quando a sessão é interrompida, o aplicativo fecha ou Docker Desktop entra em suspensão. O host armazena a solicitação em cache; na próxima execução ele retoma a última conversa e reabre o pop-up com **"Restaurado de uma sessão anterior. Sua resposta retomará a conversa."**

Responder registra a decisão normal e coloca a resposta de volta na conversa retomada. A antiga chamada de ferramenta no contêiner nunca é executada novamente, portanto, a mesma caixa de diálogo não pode ser reaberta após você respondê-la; a decisão é entregue ao modelo em vez de perdida com o processo interrompido. Assim que o CLI retomado relatar que sua sessão foi carregada e sua entrada de prompt está pronta, Deepsand envia a própria mensagem na fila e tenta novamente se o primeiro envio for consolidado. A entrada digitada espera até que o envio termine em vez de ingressar nele. Uma resposta pop-up restaurada não é seguida por um `/continue` automático, porque a resposta já é a continuação.

## Tarefas e aprovação de conclusão

A guia **Tarefas** contém uma fila de tarefas para o projeto. Escreva uma tarefa no compositor, opcionalmente anexe arquivos ou pastas e escolha se **Envio automático** deve enviá-la assim que o agente receber seu prompt. Os anexos são copiados ou resolvidos no sandbox quando a tarefa é despachada, e o agente recebe caminhos de sandbox em vez de caminhos de host. A mesma fila é exposta ao agente através de suas ferramentas de tarefa (`deepsand_tasks_list`, `deepsand_task_claim`, e ferramentas relacionadas).

Uma tarefa pode ser **Pendente**, **Enviado**, **Esperando por resposta**, ou **Feito**, e pode ser marcado como **Ignorado**. Você pode editar, reordenar, marcar como concluída, reabrir ou excluir uma tarefa de sua linha. Quando o agente faz uma pergunta sobre uma tarefa, a tarefa é estacionada como **Esperando por resposta** para que o agente possa continuar com outra tarefa; responda na guia Tarefas e a tarefa ficará pendente novamente. O agente também pode propor tarefas de acompanhamento em um cartão de sugestões sem bloqueio; entradas aceitas são adicionadas como tarefas pendentes com envio automático. A fila são dados para o agente, nunca uma permissão: nada nela amplia o alcance do sandbox.

### Aprovação de conclusão

Cada tarefa tem uma regra de conclusão:

- **Configurações → Agente → Conclusão da tarefa** define o padrão para todo o aplicativo: **Permitir conclusão silenciosa** (o padrão) permite que o agente termine com `deepsand_task_complete`; **Exigir aprovação de imagem** recusa essa ferramenta.
- Cada tarefa pode substituir o padrão do seletor **Conclusão** em sua linha ou no compositor de nova tarefa: **Usar padrão global**, **Permitir conclusão silenciosa**, ou **Exigir aprovação de imagem**. Uma configuração por tarefa vence o padrão global.

Quando uma tarefa requer aprovação de imagem, o agente deve finalizar com uma revisão da tarefa de imagem (`deepsand_show_image` com `task_review: { task_id }`), que precisa de exibição de imagem ativada, ou você pode marcar a tarefa como concluída na guia Tarefas. `deepsand_task_complete` é recusado pelo host para essas tarefas. Depois que você escolher **Marcar tarefa como não concluída** em uma revisão, o organizador recusará a ferramenta de conclusão do agente para essa tarefa até que você aprove uma revisão posterior. Marcar uma tarefa como concluída e os botões de revisão da tarefa são ações do operador; elas não são concessões de permissão e nunca ampliam a área restrita.

## Agentes e subagentes

A guia **Agentes** mostra a árvore do agente e os painéis de transcrição somente leitura do projeto ativo. DeepCode pode executar subagentes dentro do mesmo processo CLI, dando a cada criança seu próprio contexto, mantendo a sandbox e as permissões compartilhadas. A árvore lista o agente principal e seus subagentes com status e contagem de tokens; **Abrir agentes ativos** permite assistir a várias transcrições lado a lado.

A seleção de um agente concentra o terminal compartilhado naquela sessão, e o dock do terminal na guia Agentes usa o mesmo terminal da guia **terminal**: trocar de agente muda a visão, não o processo do agente subjacente. Os subagentes são úteis para tarefas independentes na fila; eles herdam o mesmo sandbox do projeto e não podem conceder a si mesmos, ou o agente pai, qualquer acesso extra.

## Temas e efeitos sonoros

**Configurações → Tema** altera a aparência da janela e do terminal. Os temas são aplicados imediatamente e salvos com suas configurações:

- **Meia-noite** — o tema escuro original e o padrão.
- **Crepúsculo Doce** — um tema roxo escuro com detalhes em rosa.
- **Luz do dia** — um tema de luz limpa.
- **Frutiger Aero** — gradientes azuis e verdes brilhantes com animação de bolha opcional.
- **Brasa do pôr do sol** — gradientes quentes de âmbar escuro e rosa.
- **Corredor T-Rex** — um tema de papel quente com um pixel runner de reprodução automática atrás dos painéis. Pressione `W`, `↑` ou `Space` para assumir e pular; o piloto automático é retomado após alguns segundos. Desligue o movimento para remover totalmente o corredor.
- **Pôr do sol vaporwave** — uma cena processual do pôr do sol em neon com três paletas (**Pôr do sol magenta**, **Miami Aqua** e **Meia-noite cromada**), um controle deslizante **Velocidade do horizonte** de 60 a 160 BPM (padrão 112) e opcional **Linhas de varredura CRT**.

**Movimento do tema** pode ser desativado globalmente para remover camadas decorativas, como as bolhas Frutiger Aero, o corredor T-Rex e a cena Vaporwave. **Velocidade de animação** dimensiona o movimento do tema selecionado; 100% é normal. As configurações de temas e animação são preferências locais da janela e não alteram a sandbox, as permissões ou a política de rede.

**Configurações → Efeitos sonoros** reproduz um som curto quando Deepsand precisa de sua atenção. Os efeitos sonoros estão desativados por padrão. Quando ativado, você pode escolher um som e volume para cada evento — o agente pede permissão ou precisa de uma resposta, o agente mostra uma apresentação, uma compilação de imagem em tempo de execução é concluída, ou um sandbox para inesperadamente ou falha ao iniciar. Qualquer evento pode usar uma predefinição integrada ou um arquivo de áudio personalizado que você carrega (MP3, WAV, OGG, M4A, AAC, FLAC ou WebM, até 8 MB cada). Os volumes são porcentagens do volume normal e podem ser aumentados em até 1000%. Duas condições opcionais limitam quando os sons são reproduzidos: somente quando você estiver longe do teclado pelo tempo escolhido (30 segundos a 15 minutos), e/ou somente quando a janela Deepsand não estiver focada. Se ambos estiverem ativados, ambos deverão ser verdadeiros. **Reproduzir som de teste** reproduz um som mesmo quando os efeitos sonoros estão desligados. Os sons são um recurso local da interface do usuário; eles não afetam o comportamento do agente ou o sandbox.

## Tempo ocioso e status

Deepsand pausa uma sandbox após cinco minutos de silêncio. Ler ou preencher um pop-up conta como atividade; um pop-up sem resposta é tratado como inativo depois de permanecer aberto pelo mesmo período, e sua solicitação é armazenada em cache para a próxima execução.

Depois de trinta minutos de silêncio, quando cada sandbox já está ociosa, Deepsand para Docker Desktop para liberar memória. Um contêiner que ele não pode contabilizar — outro aplicativo, outra instância Deepsand ou um órfão — mantém a VM em execução.

A janela mostra o estado em três locais:

- **Lista de projetos:** **perguntando** para uma solicitação pendente, **mantido** enquanto uma decisão estiver aberta, e **parado** quando o sandbox está pausado por inatividade.
- **Barra terminal:** “pausado enquanto ocioso - digite para retomar”, “pausado enquanto aguarda sua resposta” ou “retomando…” durante o primeiro pressionamento de tecla.
- **Docker estado:** **Docker dormindo** após a segunda etapa, com um botão **Iniciar Docker Desktop**. A ação Docker do menu de energia muda entre **Começar** e **Reiniciar** da mesma maneira.

## Saia para a área de trabalho e a bandeja

O botão liga / desliga na parte inferior da barra lateral esquerda abre um pequeno menu com **Minimizar para bandeja**, uma ação Docker que mostra **Iniciar Docker Desktop** quando está dormindo e **Reinicie Docker Desktop** quando está em execução, e **Sair para a área de trabalho**. Sair é uma verdadeira saída: remove o ícone da bandeja, fecha a janela e interrompe as sandboxes. Não deixa um processo oculto na barra de tarefas.

Sair também encerra Docker Desktop por padrão, depois que as sandboxes forem interrompidas, então a VM de Docker não permanece residente. Docker Desktop só é interrompido quando nenhum outro contêiner o está usando, porque pará-lo encerra todos os contêineres da máquina. **Configurações → Geral → Fechamento → Sair Docker Desktop quando Deepsand sair** desliga isso; o **Saia e pare os sandboxes** da bandeja segue a mesma regra.

O botão fechar normal segue **Configurações → Geral → Fechamento**:

- Com **perto da bandeja** desligado, fechar a janela interrompe os sandboxes e sai, e a configuração Docker Desktop se aplica da mesma forma que para o menu de energia.
- Com ele ativado, a janela fica oculta e o ícone da bandeja fica no caminho de volta; Docker Desktop é deixado sozinho.

**Configurações → Geral → Inicialização** controla se Deepsand inicia, com uma janela, ou em segundo plano sem um. Uma inicialização em segundo plano mantém o ícone da bandeja disponível para que a janela possa ser aberta.

## Retomando projetos e continuando conversas

Duas configurações separadas em **Configurações → Geral → Comportamento** controlam o que acontece quando um projeto é iniciado:

- **Retomar projetos no lançamento** (desativado por padrão) inicia todos os projetos que estavam em execução quando Deepsand foi fechado pela última vez. A opção **No lançamento** por projeto em **Permissões** permanece disponível para iniciar apenas esse projeto.
- **Continuar automaticamente no início** (ativado por padrão) envia `/continue` quando um start retoma uma conversa anterior com `--last`, se você pressionou **Correr** ou o projeto foi retomado no lançamento.

Antes de enviar `/continue`, Deepsand lê o próprio índice de sessão de DeepCode no volume de estado do projeto e verifica o status da conversa que `--last` será aberta. Apenas turnos inacabados — `processing`, `pending` ou `failed` — continuam. Uma sessão `completed` é deixada sozinha porque a tarefa já foi concluída, `interrupted` registra uma parada deliberada, e estados que pertencem a uma resposta do operador (`waiting_for_user`, `ask_permission`, `permission_denied`) não recebem uma curva sintética. Um estado ilegível ignora a continuação automática em vez de adivinhar.

Uma nova sessão nunca recebe `/continue`. Também é ignorado quando uma resposta pop-up restaurada já está na fila, quando a sessão está em um prompt da GUI restaurado (responder a esse prompt é a continuação), ou quando um pop-up de permissão ou visualização aparece primeiro, ou quando você mesmo interrompeu a execução anterior com `Ctrl+T`, `Esc`, **Parar**, ou **Encerrar execução do agente**. Deepsand espera que o CLI retomado relate que sua entrada de prompt está pronta antes de enviar `/continue` ou uma resposta na fila, tenta novamente um envio que foi combinado com o prompt, e retém a entrada digitada até que o envio termine, em vez de permitir que ela se junte à mensagem. A continuação automática gasta tokens de modelo sem um novo aviso, para que possa ser desativado globalmente ou substituído por projeto em **Permissões → No lançamento** (**Usar configuração global**, **Continuar sempre**, ou **Nunca continue automaticamente**).

## Indicador de preços DeepSeek

Quando o modelo resolvido do projeto selecionado API for o próprio endpoint do DeepSeek (`api.deepseek.com`, incluindo seus caminhos versionados), o cabeçalho mostra um emblema **Preços dinâmicos do DeepSeek** ou **DeepSeek fora do pico**. Os projetos apontados para outro provedor não recebem nenhum selo, mesmo que nomeiem um modelo DeepSeek.

O API oficial da DeepSeek cobra taxas de pico durante duas janelas de dias da semana - **01h00-04h00 UTC** e **06h00 às 10h00 UTC**, De segunda a sexta. Fins de semana e feriados chineses não são de pico; o indicador não acompanha o calendário de feriados chinês, e o gráfico diz isso.

- **Passe o mouse** sobre o emblema para mostrar o gráfico semanal enquanto o ponteiro permanece no emblema ou gráfico.
- **Clique** para fixar o gráfico aberto até clicar no emblema novamente, clicar em outro lugar ou pressionar Escape.
- O gráfico é organizado por dia em seu fuso horário local, com os intervalos de pico no formato AM/PM de 12 horas. Os minutos são mostrados apenas quando são diferentes de zero, então `11PM` é mostrado em vez de `11:00PM`, enquanto uma zona de meia hora mostra `6:30AM`.
- Um marcador vertical brilhante na linha de hoje mostra a hora local atual e se move com o relógio, inclusive para a linha do dia seguinte depois da meia-noite.

## Atualizações e ferramentas em cache

**Configurações → Atualizações** mostra a versão atual, verifica se há uma versão mais recente e instala atualizações assinadas. A instalação de uma atualização reinicia Deepsand e interrompe a execução de sandboxes.

Deepsand mantém as ferramentas que constrói em um cache para que a próxima imagem construída possa copiá-las em vez de compilá-las ou baixá-las novamente. É seguro deixar o cache sozinho:

- Uma entrada é reconstruída após duas semanas.
- O aplicativo pergunta a npm e crates.io o que eles oferecem para as versões em cache logo após a inicialização e a cada seis horas. **Verifique agora** executa a mesma verificação imediatamente.
- Uma entrada de cache errada para a construção é descartada e não é confiável. O DeepCode CLI é fixado na versão testada da versão e faz parte da revisão do tempo de execução, portanto, a alteração do pino reconstrói essa camada na próxima execução.

## Docker Desktop ações

Docker Desktop registra todas as pastas usadas como montagem de ligação e não remove entradas quando uma pasta desaparece. Uma longa lista de entradas obsoletas pode tornar sua camada de compartilhamento de arquivos Windows mais lenta e com maior probabilidade de travar.

**Configurações → Sandbox → Docker Desktop compartilhamentos** mostra quantos compartilhamentos estão configurados e quantos não existem mais. **Podar compartilhamentos obsoletos** para Docker Desktop, faz backup de seu arquivo de configurações, remove apenas compartilhamentos cujos caminhos estão faltando, inicia Docker Desktop novamente e verifica se o motor responde. Os caminhos existentes nunca são removidos.

Esta é uma ação de manutenção, não algo que Deepsand faz durante o uso normal. A remoção interrompe todos os contêineres da máquina enquanto Docker Desktop reinicia.

## Quando Docker Desktop para de responder

Antes de iniciar um sandbox, Deepsand executa uma investigação de leitura limitada em cada diretório de host que está prestes a montar. Docker Desktop ainda pode responder ao seu plano de controle (`version`, `ps`, `create`) enquanto sua camada de compartilhamento de arquivos para de atender a chamada `docker cp` por trás dessa investigação. A sonda espera 15 segundos, em seguida, relata que o tempo de execução do contêiner não está respondendo, em vez de culpar o diretório, e a faixa de status e a caixa de erro oferecem **Reinicie Docker Desktop** e tente novamente.

Deepsand não reinicia Docker Desktop automaticamente, porque isso encerra todos os contêineres da máquina. Ele também evita que a limpeza do contêiner seja executada durante a inicialização: a varredura órfã de inicialização e a varredura periódica pulam enquanto uma partida está em vôo, e uma limpeza já em andamento termina antes do início do teste de montagem, portanto, excluir um contêiner obsoleto montado em bind não pode acelerar o teste.

## Windows aviso de compatibilidade

Docker Desktop requer Windows 10 22H2 (compilação 19044) ou mais recente. Em uma versão Windows mais antiga, ou quando o host tem um histórico de desligamentos inesperados ou verificações de bugs, Deepsand mostra um aviso após a janela ser aberta. Nunca bloqueia um começo: **Continuar mesmo assim** dispensa esse lançamento, e **Não mostre isso de novo** desliga em **Configurações → Geral → Comportamento → Avisar quando esta compilação Windows não for suportada por Docker Desktop**. Um congelamento de host em uma compilação não suportada é um problema de host; `deepsandctl doctor` imprime a compilação Windows, registros recentes de desligamento inesperado e a última verificação de bug para que possa ser diagnosticado após uma reinicialização.

## Acesso remoto

**Configurações → Acesso remoto** pode servir a janela Deepsand para outro dispositivo por HTTP. Está desativado por padrão.

Quando ativado, cada ouvinte possui um token de portador, um bloqueio após repetidas tentativas fracassadas e um tempo de vida opcional entre reinicializações. Mantenha o tempo de vida padrão desativado, a menos que você precise de uma sessão remota de longa duração: uma janela aberta durante uma tarde não deve continuar aberta no mês seguinte.

Os clientes remotos podem usar o mesmo projeto e superfície de terminal, mas não podem substituir a credencial do modelo do host, instalar uma atualização ou encerrar o processo do host. Essas permanecem ações apenas para desktop.

## Páginas relacionadas

- [Usando o terminal DeepCode](./deepcode-terminal)
- [Como funciona a caixa de areia](./security)
- [Perguntas frequentes](./faq)
