---
title: Recursos da área de trabalho
description: >-
  Visualizações de agente, campos de imagem e arquivo, encerramento de uma execução, retomada e
  continuação automática de projetos, encerramento completo, comportamento de inicialização e
  bandeja, atualizações de ferramentas, recuperação e compartilhamentos Docker Desktop,
  compatibilidade Windows e acesso remoto.
---

# Recursos da área de trabalho

Esta página aborda recursos que são úteis após a instalação do Deepsand. Se você ainda estiver configurando seu primeiro projeto, comece com [Começando](./getting-started).

## Visualizações do agente

O assistente pode mostrar uma página ou imagem na própria janela do Deepsand em vez de descrevê-la apenas no terminal. O conteúdo é renderizado pelo host, não pela sandbox.

**A exibição de imagens está ativada por padrão** para novos projetos; **As visualizações HTML são opcionais**. Cada capacidade possui três respostas em **Ferramentas → Interface do agente**: **Padrão**, **Habilitado** e **Desabilitado**:

- **Visualizações HTML** — uma página estática para uma maquete, uma escolha de layout ou uma comparação visual.
- **Exibição de imagem** — uma imagem ou um carrossel de até 12 imagens do projeto ou de uma pasta compartilhada.

**Padrão** segue seu padrão global personalizado em **Configurações → Novos padrões de projeto** e, em seguida, o padrão integrado de Deepsand (imagem ativada, HTML desativado). A escolha **Habilitado** ou **Desabilitado** do próprio projeto vence. Os projetos existentes anteriores à introdução desta configuração mantêm a resposta que já tinham até que você a altere.

As ferramentas de catálogo usam a mesma resposta tripla. **Ferramentas → Configurar padrões globais…** define o padrão personalizado para cada ferramenta; novos projetos começam no Padrão, e a escolha Ativado ou Desativado do próprio projeto ainda vence.

### O que a visualização pode mostrar

Uma visualização HTML é higienizada no host. O JavaScript nunca é executado e a visualização não pode carregar páginas, formulários ou arquivos remotos do seu computador. Isso é deliberado: um agente deve ser capaz de mostrar um resultado sem receber um navegador ativo dentro da janela privilegiada.

Uma visualização de imagem aceita arquivos PNG, JPEG, GIF e WebP de `/workspace` ou de uma pasta compartilhada. O host valida o arquivo e envia os dados da imagem da janela, nunca um caminho do host. Um carrossel pode conter diversas imagens; use as setas, os pontos ou as teclas de seta esquerda e direita para navegar por eles.

### Botões, campos de texto, campos de imagem e campos de arquivo

O assistente pode adicionar botões, campos de texto, campos de imagem, campos de arquivo ou um pequeno formulário de pergunta abaixo de uma visualização. Esses controles são opcionais e o assistente escolhe seus rótulos. Um botão envia seu ID de ação; um campo de texto envia o que você digita. Uma resposta em carrossel também informa ao assistente qual imagem você estava vendo.

Um **campo de imagem** abre o seletor de imagens nativo ou aceita um arquivo PNG, JPEG, GIF ou WebP descartado. Um **campo de arquivo** aceita qualquer arquivo. Qualquer um também pode aceitar uma pasta descartada: Deepsand pergunta se deve conceder acesso de leitura à pasta, acesso de leitura/gravação ou copiá-la para a pasta de entrada temporária do sandbox. Um arquivo ou pasta dentro de `/workspace` ou uma concessão é nomeado onde o sandbox já o vê; qualquer coisa de outro lugar é copiada para `/tmp/deepsand-incoming` após a confirmação. Arquivos grandes seguem as regras do terminal: acima de 64 MiB eles vão para a pasta de anexos com suporte de disco no volume de estado persistente da sandbox em vez do `/tmp` com suporte de RAM, arquivos de 128 MiB ou maiores pedem primeiro a confirmação de tamanho, e as perguntas externas e de arquivos grandes são combinadas em uma caixa de diálogo quando ambas se aplicam. Os seletores e os bytes colados são limitados a 25 MB. Somente caminhos de sandbox são retornados ao modelo, nunca um caminho de host.

Tanto as visualizações HTML quanto as imagens também podem conter um **formulário de pergunta**: um comentário opcional ou uma pequena série de perguntas enviadas juntas. Cada pergunta recebe um rótulo nativo e um espaço reservado opcional ou campo multilinha fora da visualização. A resposta chega com o restante da resposta da apresentação; ainda são dados para o modelo, não uma decisão de permissão.

As três respostas possíveis são:

- **Enviado** — você escolheu um botão ou enviou um campo. O assistente recebe a escolha e qualquer texto ou caminho de anexo.
- **Fechado** – você descartou a visualização sem escolher. O assistente é orientado a não reabrir o mesmo.
- **Bloqueado** — você também desativou esse recurso de exibição para o projeto. Isso é definitivo para o projeto; ligue-o novamente em **Ferramentas** se mudar de ideia.

Uma prévia é **não é uma caixa de diálogo de permissão**. Responder nunca concede uma pasta, um destino de rede ou um segredo. Quando o assistente precisa de acesso, ele ainda usa a solicitação de permissão normal.

### Tela cheia, encerramento e bloqueio

Use o botão de quatro cantos para expandir a visualização para toda a janela e o **×** vermelho para fechá-la. O menu **…** contém **Encerrar execução do agente** e **Bloquear para este projeto**.

**Fechar** descarta o pop-up e permite que o modelo continue com o resultado. Em vez disso, **Encerrar execução do agente** interrompe o turno atual: Deepsand fecha a solicitação, descongela a sandbox se o pop-up a estiver segurando e envia a mesma interrupção Esc do terminal. O projeto e seu contêiner continuam em execução. O bloqueio desativa o recurso de exibição do projeto, e isso é definitivo até que você o ative novamente no **Ferramentas**.

Deepsand lembra a tela inteira separadamente para visualizações e imagens HTML, então a próxima visualização do mesmo tipo abre do jeito que você a deixou pela última vez.

### Pop-ups restaurados

Uma solicitação de permissão ou visualização não respondida não é descartada quando a sessão é interrompida, o aplicativo fecha ou Docker Desktop entra em suspensão. O host armazena a solicitação em cache; na próxima execução ele retoma a última conversa e reabre o pop-up com **"Restaurado de uma sessão anterior. Sua resposta retomará a conversa."**

Responder registra a decisão normal e coloca a resposta de volta na conversa retomada. A antiga chamada de ferramenta no contêiner nunca é executada novamente, portanto, a mesma caixa de diálogo não pode ser reaberta após você atendê-la; a decisão é entregue ao modelo em vez de perdida com o processo interrompido. Depois que o CLI retomado relata que sua sessão foi carregada e sua entrada de prompt está pronta, Deepsand envia a própria mensagem na fila e tenta novamente se o primeiro envio for consolidado. A entrada digitada espera até que o envio termine em vez de ingressar nele. Uma resposta pop-up restaurada não é seguida por um `/continue` automático, porque a resposta já é a continuação.

## Tempo ocioso e status

Deepsand pausa uma sandbox após cinco minutos de silêncio. Ler ou preencher um pop-up conta como atividade; um pop-up sem resposta é tratado como inativo depois de ter sido aberto pelo mesmo período e sua solicitação é armazenada em cache para a próxima execução.

Após trinta minutos de silêncio, quando cada sandbox já está ocioso, Deepsand interrompe Docker Desktop para liberar sua memória. Um contêiner que ele não pode contabilizar – outro aplicativo, outra instância Deepsand ou um órfão – mantém a VM em execução.

A janela mostra o estado em três locais:

- **Lista de projetos:** **perguntando** para uma solicitação pendente, **mantido** enquanto uma decisão está aberta e **parado** quando o sandbox está pausado por inatividade.
- **Barra terminal:** “pausado enquanto ocioso - digite para retomar”, “pausado enquanto aguarda sua resposta” ou “retomando…” durante o primeiro pressionamento de tecla.
- **Situação Docker:** **Docker dormindo** após o segundo estágio, com botão **Iniciar Docker Desktop**. A ação Docker do menu de energia muda entre **Começar** e **Reiniciar** da mesma maneira.

## Saia para a área de trabalho e a bandeja

O botão liga / desliga na parte inferior da barra lateral esquerda abre um pequeno menu com **Minimizar para bandeja**, uma ação Docker que mostra **Iniciar Docker Desktop** quando está em suspensão e **Reinicie Docker Desktop** quando está em execução e **Sair para a área de trabalho**. Sair é uma verdadeira saída: remove o ícone da bandeja, fecha a janela e interrompe as sandboxes. Não deixa um processo oculto na barra de tarefas.

Sair também encerra o Docker Desktop por padrão, depois que os sandboxes são interrompidos, para que a VM do Docker não permaneça residente. Docker Desktop só é interrompido quando nenhum outro contêiner o está usando, porque interrompê-lo encerra todos os contêineres da máquina. **Configurações → Fechando → Sair do Docker Desktop quando o Deepsand for encerrado** desativa isso; o **Saia e pare os sandboxes** da bandeja segue a mesma regra.

O botão fechar normal segue **Configurações → Fechando**:

- Com **perto da bandeja** desativado, fechar a janela interrompe os sandboxes e sai, e a configuração Docker Desktop se aplica da mesma forma que para o menu de energia.
- Com ele ativado, a janela fica oculta e o ícone da bandeja fica no caminho de volta; Docker Desktop é deixado sozinho.

**Configurações → Iniciando** controla se Deepsand inicia com uma janela ou em segundo plano sem ela. Uma inicialização em segundo plano mantém o ícone da bandeja disponível para que a janela possa ser aberta.

## Retomando projetos e continuando conversas

Duas configurações separadas em **Configurações → Comportamento** controlam o que acontece quando um projeto é iniciado:

- **Retomar projetos no lançamento** (desativado por padrão) inicia todos os projetos que estavam em execução quando Deepsand foi fechado pela última vez. O switch **No lançamento** por projeto em **Permissões** permanece disponível para iniciar apenas esse projeto.
- **Continuar automaticamente no início** (ativado por padrão) envia `/continue` quando um início retoma uma conversa anterior com `--last`, independentemente de você ter pressionado **Correr** ou o projeto ter sido retomado na inicialização.

Antes de enviar `/continue`, Deepsand lê o próprio índice de sessão de DeepCode do volume de estado do projeto e verifica o status da conversa que `--last` será aberta. Apenas os turnos inacabados — `processing`, `pending` ou `failed` — continuam. Uma sessão `completed` é deixada sozinha porque a tarefa já foi concluída, `interrupted` registra uma parada deliberada e os estados que pertencem a uma resposta do operador (`waiting_for_user`, `ask_permission`, `permission_denied`) não recebem um turno sintético. Um estado ilegível ignora a continuação automática em vez de adivinhar.

Uma nova sessão nunca recebe `/continue`. Ele também é ignorado quando uma resposta pop-up restaurada já está na fila, quando a sessão está em um prompt da GUI restaurada (responder a esse prompt é a continuação), ou quando um pop-up de permissão ou visualização aparece primeiro, ou quando você mesmo interrompeu a execução anterior com `Ctrl+T`, `Esc`, **Parar** ou **Encerrar execução do agente**. Deepsand espera que o CLI retomado relate que sua entrada de prompt está pronta antes de enviar `/continue` ou uma resposta na fila, tenta novamente um envio que foi unido ao prompt e retém a entrada digitada até que o envio termine, em vez de permitir que ela se junte à mensagem. A continuação automática gasta tokens de modelo sem um novo prompt, portanto, pode ser desativada globalmente ou substituída por projeto em **Permissões → No lançamento** (**Usar configuração global**, **Continuar sempre** ou **Nunca continue automaticamente**).

## Indicador de preços DeepSeek

Quando o modelo resolvido do projeto selecionado API é o próprio endpoint do DeepSeek (`api.deepseek.com`, incluindo seus caminhos versionados), o cabeçalho mostra um emblema **Preços dinâmicos do DeepSeek** ou **DeepSeek fora do pico**. Os projetos apontados para outro provedor não recebem nenhum selo, mesmo que nomeiem um modelo DeepSeek.

O API oficial da DeepSeek cobra taxas de pico durante duas janelas da semana – **01h00-04h00 UTC** e **06h00 às 10h00 UTC**, de segunda a sexta-feira. Fins de semana e feriados chineses não são de pico; o indicador não acompanha o calendário de feriados chinês, e o gráfico diz isso.

- **Passe o mouse** sobre o emblema para mostrar o gráfico semanal enquanto o ponteiro permanece no emblema ou gráfico.
- **Clique** para fixar o gráfico aberto até você clicar no emblema novamente, clicar em outro lugar ou pressionar Escape.
- O gráfico é organizado por dia em seu fuso horário local, com os intervalos de pico no formato AM/PM de 12 horas. Os minutos são mostrados somente quando são diferentes de zero, portanto `11PM` é mostrado em vez de `11:00PM`, enquanto uma zona de meia hora mostra `6:30AM`.
- Um marcador vertical brilhante na linha de hoje mostra a hora local atual e se move com o relógio, inclusive para a linha do dia seguinte depois da meia-noite.

## Atualizações e ferramentas em cache

**Configurações → Atualizações** mostra a versão atual, verifica uma versão mais recente e instala atualizações assinadas. A instalação de uma atualização reinicia Deepsand e interrompe a execução de sandboxes.

Deepsand mantém as ferramentas que constrói em um cache para que a próxima imagem construída possa copiá-las em vez de compilá-las ou baixá-las novamente. É seguro deixar o cache sozinho:

- Uma entrada é reconstruída após duas semanas.
- O aplicativo pergunta ao npm e ao crates.io o que eles oferecem para as versões em cache logo após a inicialização e a cada seis horas. **Verifique agora** executa a mesma verificação imediatamente.
- Uma entrada de cache errada para a construção é descartada e não é confiável. O DeepCode CLI é fixado na versão testada da versão e faz parte da revisão do tempo de execução, portanto, a alteração do pino reconstrói essa camada na próxima execução.

## Ações Docker Desktop

Docker Desktop registra todas as pastas usadas como montagem de ligação e não remove entradas quando uma pasta desaparece. Uma longa lista de entradas obsoletas pode tornar sua camada de compartilhamento de arquivos Windows mais lenta e com maior probabilidade de travar.

**Configurações → Compartilhamentos Docker Desktop** mostra quantos compartilhamentos estão configurados e quantos não existem mais. **Podar compartilhamentos obsoletos** para Docker Desktop, faz backup de seu arquivo de configurações, remove apenas compartilhamentos cujos caminhos estão faltando, inicia Docker Desktop novamente e verifica se o mecanismo responde. Os caminhos existentes nunca são removidos.

Esta é uma ação de manutenção, não algo que o Deepsand faz durante o uso normal. A remoção interrompe todos os contêineres na máquina enquanto Docker Desktop é reiniciado.

## Quando Docker Desktop para de atender

Antes de iniciar um sandbox, Deepsand executa uma investigação de leitura limitada em cada diretório de host que está prestes a montar. Docker Desktop ainda pode responder ao seu plano de controle (`version`, `ps`, `create`) enquanto sua camada de compartilhamento de arquivos para de atender a chamada `docker cp` por trás dessa investigação. A análise aguarda 15 segundos e, em seguida, relata que o tempo de execução do contêiner não está respondendo, em vez de culpar o diretório, e a faixa de status e a caixa de erro oferecem **Reinicie Docker Desktop** e tenta novamente.

Deepsand não reinicia Docker Desktop automaticamente, porque isso encerra todos os contêineres da máquina. Ele também evita que a limpeza do contêiner seja executada durante uma inicialização: a varredura órfã de inicialização e a varredura periódica são ignoradas enquanto uma inicialização está em andamento, e uma limpeza já em andamento termina antes do início do teste de montagem, portanto, a exclusão de um contêiner obsoleto montado em ligação não pode acelerar o teste.

## Aviso de compatibilidade Windows

Docker Desktop requer Windows 10 22H2 (compilação 19044) ou mais recente. Em uma versão Windows mais antiga ou quando o host tem um histórico de desligamentos inesperados ou verificações de bugs, Deepsand mostra um aviso após a abertura da janela. Ele nunca bloqueia uma inicialização: **Continuar mesmo assim** descarta-o para esse lançamento e **Não mostre isso de novo** desativa-o em **Configurações → Comportamento → Avisar quando esta compilação Windows não é suportada por Docker Desktop**. Um congelamento de host em uma compilação não suportada é um problema de host; `deepsandctl doctor` imprime a compilação Windows, registros recentes de desligamento inesperado e a última verificação de bug para que possa ser diagnosticado após uma reinicialização.

## Acesso remoto

**Configurações → Acesso remoto** pode servir a janela Deepsand para outro dispositivo por HTTP. Está desativado por padrão.

Quando ativado, cada ouvinte possui um token de portador, um bloqueio após repetidas tentativas fracassadas e um tempo de vida opcional entre reinicializações. Mantenha o tempo de vida padrão desativado, a menos que você precise de uma sessão remota de longa duração: uma janela aberta durante uma tarde não deve continuar aberta no mês seguinte.

Os clientes remotos podem usar o mesmo projeto e superfície de terminal, mas não podem substituir a credencial do modelo do host, instalar uma atualização ou encerrar o processo do host. Essas permanecem ações apenas para desktop.

## Páginas relacionadas

- [Usando o terminal DeepCode](./deepcode-terminal)
- [Como funciona a caixa de areia](./security)
- [Perguntas frequentes](./faq)
