---
title: Recursos da área de trabalho
description: >-
  Visualizações de agentes, campos de imagens e arquivos, encerramento de uma execução, retomada de
  projetos, encerramento completo, comportamento de inicialização e bandeja, atualizações de
  ferramentas, compartilhamentos Docker Desktop e acesso remoto.
---

# Recursos da área de trabalho

Esta página aborda recursos que são úteis após a instalação do Deepsand. Se você ainda estiver configurando seu primeiro projeto, comece com [Começando](./getting-started).

## Visualizações do agente

O assistente pode mostrar uma página ou imagem na própria janela do Deepsand em vez de descrevê-la apenas no terminal. O conteúdo é renderizado pelo host, não pela sandbox.

**A exibição de imagens está ativada por padrão** para novos projetos; **As visualizações HTML são opcionais**. Cada capacidade possui três respostas em **Ferramentas → Interface do agente**: **Padrão**, **Habilitado** e **Desabilitado**:

- **Visualizações HTML** — uma página estática para uma maquete, uma escolha de layout ou uma comparação visual.
- **Exibição de imagem** — uma imagem ou carrossel de até 12 imagens do projeto ou de uma pasta compartilhada.

**Padrão** segue seu padrão global personalizado em **Configurações → Novos padrões de projeto** e, em seguida, o padrão integrado de Deepsand (imagem ativada, HTML desativado). A escolha **Habilitado** ou **Desabilitado** do próprio projeto vence. Os projetos existentes anteriores à introdução desta configuração mantêm a resposta que já tinham até que você a altere.

As ferramentas de catálogo usam a mesma resposta tripla. **Ferramentas → Configurar padrões globais…** define o padrão personalizado para cada ferramenta; novos projetos começam no Padrão, e a escolha Ativado ou Desativado do próprio projeto ainda vence.

### O que a visualização pode mostrar

Uma visualização HTML é higienizada no host. O JavaScript nunca é executado e a visualização não pode carregar páginas, formulários ou arquivos remotos do seu computador. Isso é deliberado: um agente deve ser capaz de mostrar um resultado sem receber um navegador ativo dentro da janela privilegiada.

Uma visualização de imagem aceita arquivos PNG, JPEG, GIF e WebP de `/workspace` ou de uma pasta compartilhada. O host valida o arquivo e envia os dados da imagem da janela, nunca um caminho do host. Um carrossel pode conter diversas imagens; use as setas, os pontos ou as teclas de seta esquerda e direita para navegar por eles.

### Botões, campos de texto, campos de imagem e campos de arquivo

O assistente pode adicionar botões, campos de texto, campos de imagem, campos de arquivo ou um pequeno formulário de pergunta abaixo de uma visualização. Esses controles são opcionais e o assistente escolhe seus rótulos. Um botão envia seu ID de ação; um campo de texto envia o que você digita. Uma resposta em carrossel também informa ao assistente qual imagem você estava vendo.

Um **campo de imagem** abre o seletor de imagens nativo ou aceita um arquivo PNG, JPEG, GIF ou WebP descartado. Um **campo de arquivo** aceita qualquer arquivo. Qualquer um também pode aceitar uma pasta descartada: Deepsand pergunta se deve conceder acesso de leitura à pasta, acesso de leitura/gravação ou copiá-la para a pasta de entrada temporária do sandbox. Um arquivo ou pasta dentro de `/workspace` ou uma concessão é nomeado onde o sandbox já o vê; qualquer coisa de outro lugar é copiada para `/tmp/deepsand-incoming` após a confirmação. Somente caminhos de sandbox são retornados ao modelo, nunca um caminho de host.

Tanto as visualizações HTML quanto as imagens também podem conter um **formulário de pergunta**: um comentário opcional ou uma pequena série de perguntas enviadas juntas. Cada pergunta recebe um rótulo nativo e um espaço reservado opcional ou campo multilinha fora da visualização. A resposta chega com o restante da resposta da apresentação; ainda são dados para o modelo, não uma decisão de permissão.

As três respostas possíveis são:

- **Enviado** — você escolheu um botão ou enviou um campo. O assistente recebe a escolha e qualquer texto ou caminho de anexo.
- **Fechado** – você descartou a visualização sem escolher. O assistente é orientado a não reabrir o mesmo.
- **Bloqueado** — você também desativou esse recurso de exibição para o projeto. Isso é definitivo para o projeto; ligue-o novamente em **Ferramentas** se mudar de ideia.

Uma prévia é **não é uma caixa de diálogo de permissão**. Responder nunca concede uma pasta, um destino de rede ou um segredo. Quando o assistente precisa de acesso, ele ainda usa a solicitação de permissão normal.

### Tela cheia, encerramento e bloqueio

Use o botão de quatro cantos para expandir a visualização para toda a janela e o **×** vermelho para fechá-la. O menu **…** contém **Encerrar execução do agente** e **Bloquear para este projeto**.

**Fechar** descarta o pop-up e permite que o modelo continue com o resultado. Em vez disso, **Encerrar execução do agente** interrompe o turno atual: Deepsand fecha a solicitação, descongela a sandbox se o pop-up a estiver segurando e envia a mesma interrupção Esc do terminal. O projeto e seu contêiner continuam em execução. O bloqueio desativa o recurso de exibição do projeto, e isso é definitivo até você ativá-lo novamente no **Ferramentas**.

Deepsand lembra a tela inteira separadamente para visualizações e imagens HTML, então a próxima visualização do mesmo tipo abre do jeito que você a deixou pela última vez.

### Pop-ups restaurados

Uma solicitação de permissão ou visualização não respondida não é descartada quando a sessão é interrompida, o aplicativo fecha ou Docker Desktop entra em suspensão. O host armazena a solicitação em cache; na próxima execução retoma a última conversa e reabre o popup com **"Restaurado de uma sessão anterior. Sua resposta retomará a conversa."**

Responder registra a decisão normal e coloca a resposta de volta na conversa retomada. A antiga chamada de ferramenta no contêiner não pode ser reproduzida, mas a decisão é entregue ao modelo em vez de perdida com o processo interrompido. Quando o CLI retomado atinge um prompt de inatividade estável, o Deepsand envia a própria mensagem na fila; a entrada digitada espera até que o envio termine em vez de ingressar nele. Uma resposta pop-up restaurada não é seguida por um `/continue` automático, porque a resposta já é a continuação.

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

O botão de fechamento normal segue **Configurações → Fechando**:

- Com **perto da bandeja** desativado, fechar a janela interrompe os sandboxes e sai, e a configuração Docker Desktop se aplica da mesma forma que para o menu de energia.
- Com ele ativado, a janela fica oculta e o ícone da bandeja fica no caminho de volta; Docker Desktop é deixado sozinho.

**Configurações → Iniciando** controla se Deepsand inicia com uma janela ou em segundo plano sem ela. Uma inicialização em segundo plano mantém o ícone da bandeja disponível para que a janela possa ser aberta.

## Retomar projetos no lançamento

**Configurações → Comportamento → Retomar projetos no lançamento** é uma configuração global, desativada por padrão. Ele inicia todos os projetos que estavam em execução quando Deepsand foi fechado pela última vez. O switch **No lançamento** por projeto em **Permissões** permanece disponível para iniciar apenas esse projeto; a configuração global amplia a mesma aceitação para todos os projetos em execução.

Quando um projeto é retomado com `--last`, Deepsand espera que o CLI alcance um prompt de inatividade estável e envia `/continue`, de modo que uma curva interrompida seja iniciada sem que você digite nada. Ele não envia `/continue` quando não há conversa anterior, quando uma resposta pop-up restaurada já está na fila ou quando um pop-up de permissão ou visualização aparece primeiro: a resposta do pop-up é o que retoma aquele turno.

A entrada digitada enquanto `/continue` está sendo enviado é retida e entregue posteriormente. A retomada automática inicia sandboxes e pode gastar tokens de modelo sem um novo prompt, portanto, é uma escolha explícita; desligue-o para retornar aos projetos iniciais somente quando você pressionar **Correr**.

## Atualizações e ferramentas em cache

**Configurações → Atualizações** mostra a versão atual, verifica uma versão mais recente e instala atualizações assinadas. A instalação de uma atualização reinicia Deepsand e interrompe a execução de sandboxes.

Deepsand mantém as ferramentas que constrói em um cache para que a próxima imagem construída possa copiá-las em vez de compilá-las ou baixá-las novamente. É seguro deixar o cache sozinho:

- Uma entrada é reconstruída após duas semanas.
- O aplicativo pergunta ao npm e ao crates.io o que eles oferecem para as versões em cache logo após a inicialização e a cada seis horas. **Verifique agora** executa a mesma verificação imediatamente.
- Uma entrada de cache errada para a construção é descartada e não é confiável. O DeepCode CLI é atualizado separadamente antes de cada inicialização.

## Ações Docker Desktop

Docker Desktop registra todas as pastas usadas como montagem de ligação e não remove entradas quando uma pasta desaparece. Uma longa lista de entradas obsoletas pode tornar sua camada de compartilhamento de arquivos Windows mais lenta e com maior probabilidade de travar.

**Configurações → Compartilhamentos Docker Desktop** mostra quantos compartilhamentos estão configurados e quantos não existem mais. **Podar compartilhamentos obsoletos** para Docker Desktop, faz backup de seu arquivo de configurações, remove apenas compartilhamentos cujos caminhos estão faltando, inicia Docker Desktop novamente e verifica se o mecanismo responde. Os caminhos existentes nunca são removidos.

Esta é uma ação de manutenção, não algo que o Deepsand faz durante o uso normal. A remoção interrompe todos os contêineres na máquina enquanto Docker Desktop é reiniciado.

## Acesso remoto

**Configurações → Acesso remoto** pode servir a janela Deepsand para outro dispositivo por HTTP. Está desativado por padrão.

Quando ativado, cada ouvinte possui um token de portador, um bloqueio após repetidas tentativas fracassadas e um tempo de vida opcional entre reinicializações. Mantenha o tempo de vida padrão desativado, a menos que você precise de uma sessão remota de longa duração: uma janela aberta durante uma tarde não deve continuar aberta no mês seguinte.

Os clientes remotos podem usar o mesmo projeto e superfície de terminal, mas não podem substituir a credencial do modelo do host, instalar uma atualização ou encerrar o processo do host. Essas permanecem ações apenas para desktop.

## Páginas relacionadas

- [Usando o terminal DeepCode](./deepcode-terminal)
- [Como funciona a caixa de areia](./security)
- [Perguntas frequentes](./faq)
