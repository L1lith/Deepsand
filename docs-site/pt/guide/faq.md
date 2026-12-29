---
title: Perguntas frequentes
description: Respostas curtas sobre projetos, permissões, dados e atualizações.
outline: false
aside: false
---

# Perguntas frequentes

Escolha uma categoria para abri-la. Cada seção pode ser fechada novamente.

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">Privacidade, arquivos, e dados</span>
<span class="faq-topic-copy">O que a sandbox pode ver, onde vivem suas conversas, e o que uma concessão muda.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Modelos, chaves, e segredos</span>
<span class="faq-topic-copy">Escolhendo um modelo, pagando menos, esforço de pensamento, e manter credenciais fora de solicitações de modelo.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Executando projetos e Docker</span>
<span class="faq-topic-copy">Docker recuperação, uso off-line, e por que uma caixa de areia ou Docker Desktop vai dormir.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">Prévias e permissões</span>
<span class="faq-topic-copy">As visualizações do assistente, formulários de perguntas, e as solicitações que ainda mantêm o sandbox.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal e saindo</span>
<span class="faq-topic-copy">Novas linhas, copiar e interromper, anexos, e saindo sem um processo oculto.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">Atualizações, ferramentas, e segurança</span>
<span class="faq-topic-copy">Atualizando o aplicativo, usando a linha de comando, e relatar um problema de segurança de forma responsável.</span>
</a>
<a class="faq-topic" href="#tasks-agents-and-appearance">
<span class="faq-topic-number">07</span>
<span class="faq-topic-title">Tarefas, agentes, e aparência</span>
<span class="faq-topic-copy">Filas de tarefas, revisão de conclusão controlada pelo host, subagentes, temas e efeitos sonoros.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">Privacidade, arquivos, e dados</h2></summary>
<div class="faq-category-body">

### DeepCode vê meu diretório inicial?

Não. O sandbox vê o diretório do projeto em `/workspace` e os diretórios que você concede explicitamente. O restante do sistema de arquivos host não está montado.

### O que acontece quando eu aprovo uma solicitação de diretório?

Deepsand adiciona o diretório como uma concessão, recria o contêiner com a nova montagem anexada, e retoma a sessão DeepCode. Uma sandbox em execução não pode obter uma montagem vinculada sem ser recriada.

### Onde minhas conversas são armazenadas?

O histórico de conversas, sessões, anexos e habilidades geradas vivem em um volume Docker por projeto. A pasta do projeto no disco contém apenas seu código e arquivos.

Remover um projeto de Deepsand não exclui esse volume. Limpar os dados DeepCode de um projeto remove o volume, mas deixa a pasta do projeto intacta.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Modelos, chaves, e segredos</h2></summary>
<div class="faq-category-body">

### Onde as chaves e segredos API são armazenados?

Os segredos são criptografados em repouso com uma chave mantida pelo keystore do sistema operacional, e são injetados na sandbox como variáveis de ambiente somente quando ela é iniciada. A interface mostra nomes e comprimentos, nunca os valores armazenados.

As credenciais também podem ser herdadas da configuração do seu host DeepCode. Eles não são copiados para a pasta do projeto.

### Os segredos são enviados para o modelo?

Os segredos do projeto conhecidos e a chave do modelo API são substituídos por `[SECRET REDACTED]` no corpo da solicitação do modelo antes de sair da sandbox. Os arquivos de texto copiados por Deepsand são editados da mesma maneira. Isso captura o acidente comum em que o agente repete um token ou anexa um arquivo `.env`, mas não é uma garantia: valores transformados ou muito curtos, arquivos binários ou compactados, e as solicitações que não passam pelo cliente modelo ainda podem passar. O conteúdo do arquivo do espaço de trabalho é editado quando ele insere uma solicitação de modelo; o arquivo no disco não é alterado, portanto as ferramentas locais ainda podem usá-lo.

### Cada projeto pode usar um modelo diferente?

Sim. Um projeto pode herdar a configuração do host ou substituir o modelo, o URL base e as credenciais em suas próprias configurações. O seletor de cabeçalho também pode escolher um modelo para o projeto; **Adiar para configuração** significa que o projeto não fixa um.

### Qual modelo devo usar para manter os custos baixos?

Use um modelo flash para a maioria das tarefas. Deepsand padrão é `deepseek-v4-flash`, que é a escolha mais barata para codificação diária, explicações e edições. Reserve `deepseek-v4-pro` para trabalhos onde o flash está claramente com dificuldades ou você precisa de sua capacidade extra, porque o modelo profissional custa mais para ser executado.

Troque de modelo no cabeçalho do projeto ou com `/model` no terminal DeepCode. Se você está experimentando Deepsand pela primeira vez, comece com flash e só passe para profissional quando tiver uma tarefa que precise dele.

### Qual é o selo de preço máximo no cabeçalho?

Quando um projeto usa o próprio endpoint API do DeepSeek (`api.deepseek.com`), o cabeçalho mostra **Preços dinâmicos do DeepSeek** durante as janelas de pico do DeepSeek e **DeepSeek fora do pico** caso contrário. As janelas de pico são das 01h00 às 04h00 UTC e das 06h00 às 10h00 UTC durante a semana; fins de semana e feriados chineses estão fora de pico, embora o calendário de feriados chinês não seja rastreado. Projetos que usam URL base de outro provedor não mostram o selo.

Passe o mouse sobre o selo para obter um gráfico diário das horas em seu fuso horário local ou clique para fixá-lo. Os horários usam o formato AM/PM de 12 horas, os minutos são mostrados apenas quando diferentes de zero e um marcador brilhante na linha de hoje mostra a hora atual. Consulte [Recursos da área de trabalho](./desktop#deepseek-pricing-indicator).

### O que o controle deslizante de pensamento faz?

O controle deslizante de pensamento está próximo ao seletor de modelo no cabeçalho do projeto. Ele controla quanto raciocínio o modelo faz antes de responder.

| Pare | O que significa |
| --- | --- |
| **Desligado** | Não pense antes de responder. O mais rápido, mas o menos cuidadoso. |
| **Rápido** | Um pouco de reflexão, para pequenas edições bem especificadas. |
| **Equilibrado** | Pensamento moderado. A parada intermediária e o padrão sensato para trabalho real. |
| **Profundo** | Pense o máximo que o modelo puder. Mais lento e mais caro. |
| **Padrão** | Adiar para o host `settings.json`; se não disser nada, DeepCode volta para Balanceado. |

Mantenha o controle deslizante em **Equilibrado** para a maioria das tarefas. É a configuração intermediária e dá bons resultados sem pagar pelo raciocínio mais lento e caro em cada solicitação. Mude para **Profundo** apenas para problemas genuinamente difíceis, e use **Desligado** ou **Rápido** para pequenos, edições previsíveis.

### Deepsand só funciona com DeepSeek?

Não. DeepSeek é o padrão porque é o modelo e o endpoint que Deepsand acompanha, mas Deepsand configura DeepCode CLI com um nome de modelo, URL base e chave API. Você pode apontá-lo para outro provedor que expõe um API que o CLI pode chamar, geralmente um endpoint compatível com OpenAI.

Defina o URL base e o modelo do provedor em **Configurações → Credenciais**, ou nas próprias credenciais de um projeto, e armazene a chave API desse provedor no mesmo lugar. A política de rede do sandbox também deve permitir o endpoint do provedor.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Executando projetos e Docker</h2></summary>
<div class="faq-category-body">

### E se Docker Desktop não estiver em execução ou parar de responder?

Deepsand não pode iniciar um sandbox sem o mecanismo Docker. Se Docker Desktop estiver parado, pressionando **Correr** dá partida e espera o motor; a faixa de status diz que está iniciando, em vez de solicitar que você mesmo inicie o daemon. Deepsand verifica novamente quando a janela recupera o foco.

Às vezes, Docker Desktop ainda está funcionando, mas seu mecanismo parou de responder. Reiniciar Deepsand não resolve isso; O próprio Docker Desktop precisa ser reiniciado.

Docker também pode responder ao seu plano de controle (`version`, `ps`, `create`) enquanto sua camada de compartilhamento de arquivos para de atender a chamada `docker cp` por trás do teste de montagem de Deepsand. O probe aguarda 15 segundos e depois relata que o tempo de execução do contêiner não está respondendo, em vez de culpar o diretório. Deepsand impede que a limpeza do contêiner seja executada enquanto uma inicialização está em andamento, portanto, a remoção de um contêiner obsoleto não pode acelerar a sonda e bloquear a mesma camada.

- **Use o controle no aplicativo quando ele aparecer.** Se Deepsand detectar Docker Desktop, mostra **Reinicie Docker Desktop…** na faixa de status ou aviso do terminal. Esse controle reinicia o motor Docker, incluindo o processo WSL que ele usa em Windows, e espera até que um contêiner possa ser iniciado novamente.
- **Windows:** clique com o botão direito na baleia Docker na área de notificação e escolha **Reiniciar**. Se essa opção estiver faltando, abra Docker Desktop, selecione **Solucionar problemas**, então **Reinicie Docker Desktop**.
- **macOS:** clique na baleia Docker na barra de menu e escolha **Reiniciar**.
- **Linux:** abra o menu Docker Desktop, selecione **Solucionar problemas**, então **Reinicie Docker Desktop**. Se você usar Docker Engine em vez de Docker Desktop, reinicie seu serviço, por exemplo `sudo systemctl restart docker`.

Reiniciar Docker Desktop encerra todos os contêineres da máquina, incluindo contêineres não relacionados a Deepsand. Deepsand oferece o reinício, mas não o faz automaticamente. Consulte [Documentação de solução de problemas de Docker](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) para obter o menu específico da plataforma.

Em Windows, Docker Desktop requer Windows 10 22H2 (compilação 19044) ou mais recente. Se Deepsand avisar que esta compilação não é suportada ou que o host tem um histórico de desligamentos inesperados, isso é um problema do anfitrião e não uma falha do projeto; `deepsandctl doctor` imprime a compilação Windows, registros recentes de desligamento inesperado e a última verificação de bug. O aviso nunca bloqueia uma partida e pode ser desativado em **Configurações → Geral → Comportamento**.

### Como faço para que os projetos voltem quando Deepsand abrir?

Dois interruptores em **Configurações → Geral → Comportamento** controlam a inicialização:

- **Retomar projetos no lançamento** (desativado por padrão) inicia projetos que estavam em execução quando Deepsand foi fechado pela última vez. A opção **No lançamento** por projeto em **Permissões** inicia apenas esse projeto.
- **Continuar automaticamente no início** (ativado por padrão) envia `/continue` quando qualquer início retoma uma conversa anterior com `--last`, para que o trabalho inacabado possa ser retomado sem aviso prévio.

Antes de enviar `/continue`, Deepsand lê o próprio estado da sessão de DeepCode no volume do projeto. Continua apenas um turno inacabado (`processing`, `pending` ou `failed`). Uma tarefa `completed` é deixada sozinha, `interrupted` registra uma parada deliberada, e uma sessão aguardando sua resposta (`waiting_for_user`, `ask_permission`, `permission_denied`) não recebe uma curva sintética. Também é ignorado quando não há conversa anterior, quando você mesmo interrompeu a última execução (`Ctrl+T`, `Esc`, **Parar**, ou **Encerrar execução do agente**), quando uma resposta pop-up restaurada já está na fila, quando a sessão está em um prompt da GUI restaurado, ou quando um pop-up de permissão ou visualização está aguardando sua resposta. Deepsand espera até que o CLI retomado tenha carregado sua entrada de prompt antes de enviar `/continue` ou uma resposta na fila, e retém a entrada digitada até que o envio termine. Cada projeto pode substituir a configuração global de continuação automática em **Permissões → No lançamento** (**Usar configuração global**, **Continuar sempre** ou **Nunca continue automaticamente**). A continuação automática inicia sandboxes e pode gastar tokens de modelo, portanto a configuração global pode ser desativada.

### Posso usar Deepsand sem acesso à internet?

O modelo precisa de seu ponto final. Com o modo de rede `none`, somente esse endpoint pode ser acessado por meio do proxy Deepsand. As instalações de pacotes e outros acessos à rede falharão, a menos que você permita os hosts necessários.

### Por que o sandbox pausou ou Docker Desktop foi dormir?

Após cinco minutos de silêncio, Deepsand pausa a sandbox para economizar CPU. Após trinta minutos de silêncio, quando cada sandbox já está pausado, ele para Docker Desktop para liberar memória da VM. Interagir com um pop-up conta como atividade, portanto, ler ou preencher um pop-up não aciona o cronômetro de inatividade. A lista de projetos mostra **parado** ou **mantido**, e o status Docker mostra **Docker dormindo** com um botão Iniciar; a próxima execução o ativa automaticamente.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">Prévias e permissões</h2></summary>
<div class="faq-category-body">

### O que são visualizações HTML e exibição de imagens?

Eles permitem que o assistente mostre algo na janela Deepsand em vez de descrevê-lo apenas no terminal: uma maquete de página estática, uma captura de tela, um gráfico, ou um carrossel de imagens. A exibição de imagens está ativada por padrão; As visualizações HTML estão desativadas por padrão. Cada um tem três respostas em **Ferramentas → Interface do agente**: **Padrão**, **Habilitado** e **Desabilitado**. **Padrão** segue seu padrão global personalizado em **Configurações → Agente → Novos padrões de projeto**, então o padrão integrado de Deepsand, e a escolha **Habilitado** ou **Desabilitado** do projeto vence.

Uma visualização HTML é higienizada no host, não executa JavaScript e não pode carregar páginas ou arquivos remotos do seu computador. Uma visualização de imagem aceita PNG, JPEG, GIF e WebP do projeto ou de uma pasta compartilhada. Um carrossel pode conter até 12 imagens, navegáveis com setas, pontos ou teclas de seta.

Para controles de visualização comuns, o assistente pode adicionar botões, campos de texto, campos de imagem e campos de arquivo, e qualquer tipo de visualização pode conter um breve formulário de pergunta: um comentário opcional ou uma série de perguntas enviadas em conjunto. Eles são opcionais e seus rótulos são do próprio assistente. A exceção é uma revisão de tarefa de imagem: Deepsand renderiza seus próprios botões fixos **Marcar tarefa como concluída** e **Marcar tarefa como não concluída**, e o assistente fornece apenas o ID da tarefa. Os campos de imagem e arquivo aceitam um seletor nativo ou um drop; uma pasta descartada pode receber acesso de leitura ou leitura/gravação, ou copiado para a pasta de entrada temporária do sandbox. Uma resposta de visualização não é uma permissão: ela nunca concede uma pasta, destino de rede ou segredo. Use o menu **…** para encerrar a execução do agente atual ou bloquear um recurso de exibição para o projeto; o bloqueio é definitivo até que você o ative novamente em Ferramentas. Consulte [Recursos da área de trabalho](./desktop) para ver o fluxo completo.

### Por que os botões dentro de uma visualização HTML não fazem nada?

Eles fazem parte de uma página estática, não de controles ativos. O JavaScript é desativado deliberadamente, portanto, um agente não pode executar código na janela privilegiada de Deepsand. Se o assistente quiser uma escolha, ele deve adicionar botões renderizados pelo host, campos de texto ou um formulário de pergunta abaixo da visualização; esses são os controles que enviam uma resposta.

### O que acontece com uma visualização aberta ou solicitação de permissão quando Deepsand fecha?

Deepsand armazena em cache. Na próxima execução, ele retoma a última conversa e reabre o pop-up com uma nota **Restaurado de uma sessão anterior**. Respondê-la realimenta a decisão na conversa retomada; a antiga chamada de ferramenta no contêiner nunca é executada novamente, portanto, o pop-up não reabre depois que você atende. Deepsand espera até que o CLI retomado relate que sua entrada de prompt está pronta, em seguida, envia a resposta na fila e tenta novamente se o primeiro envio for consolidado, para que o trabalho não seja perdido com o processo interrompido. A entrada digitada durante o envio é retida e entregue posteriormente. Uma resposta pop-up restaurada não é seguida por um `/continue` automático; a resposta já é a continuação.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Terminal e saindo</h2></summary>
<div class="faq-category-body">

### Como adiciono uma nova linha a um prompt?

Pressione `Shift+Enter` ou `Ctrl+J` onde deseja a pausa. `Enter` sozinho envia o prompt. O texto de várias linhas colado é inserido com as quebras de linha intactas, em vez de ser enviado uma linha por vez.

### O que Ctrl+C faz agora?

Ele copia a seleção do terminal. Sem seleção, ele não faz nada e nunca interrompe. Use `Ctrl+T` para interromper o turno ou comando em execução; `Esc` também interrompe a rotação do modelo atual. `Ctrl+Shift+C` é outro atalho de cópia.

Interromper um turno também retira qualquer solicitação de permissão ou visualização que o turno estava aguardando, de forma que o pop-up não sobreviva à conversa que o solicitou.

### Como faço para pesquisar no terminal?

Pressione `Ctrl+F`. Uma barra de localização é aberta no terminal e recebe o foco do teclado; a digitação destaca cada correspondência na rolagem e mostra a posição atual e o total. `Enter` passa para a próxima partida, `Shift+Enter` ao anterior, e `Esc` fecha a barra e retorna o foco para onde estava antes. Abrir ou fechar a barra não redimensiona o terminal.

`Ctrl+Delete` e `Ctrl+Backspace` excluem a palavra seguinte ou anterior no prompt e nas respostas das perguntas em texto livre. Se você pressionar `Up` para navegar pelo histórico de prompts e depois `Down` voltar para a entrada mais recente, qualquer rascunho não enviado que você estava digitando será restaurado.

### Posso usar um shell normal?

Sim. Acima do terminal, mude de **Agente** para **Concha**. O modo Shell abre `bash -l` como o usuário sandbox no mesmo contêiner em execução, com o projeto em `/workspace` e as mesmas bolsas. É útil para inspecionar arquivos ou executar um comando sem perguntar ao modelo. O agente mantém seu próprio processo e conversa, e a troca de volta redesenha o terminal em vez de deixá-lo em branco. O shell ainda está dentro da raiz somente leitura e do limite de permissão, portanto, ele não pode instalar pacotes ou acessar qualquer coisa que o contêiner ainda não tenha.

### Como anexei uma captura de tela ou um arquivo?

Arraste um ou mais arquivos ou pastas para o terminal ou cole uma captura de tela ou arquivo com `Ctrl+V`. Deepsand insere o caminho da sandbox no prompt como texto; revise-o e pressione `Enter` para enviar. Um arquivo dentro do projeto ou uma pasta concedida é referenciado onde o sandbox já o vê. Um pequeno arquivo de qualquer outro lugar é copiado para uma pasta de entrada efêmera após a confirmação, e a escolha **Não me avise novamente** está em **Configurações → Geral → Comportamento**. Uma pasta descartada abre uma escolha entre uma concessão de leitura, uma concessão de leitura/gravação, cópia ou cancelamento; o cancelamento deixa o texto do prompt no lugar.

Arquivos maiores que 64 MiB vão para a pasta de anexos com suporte em disco da sandbox em seu volume de estado persistente, em vez de `/tmp` com suporte em RAM. Arquivos de 128 MiB ou maiores mostram seu tamanho e pedem confirmação antes de serem copiados; a mesma caixa de diálogo trata da questão externa ao projeto quando ambas se aplicam. Os arquivos colados ou selecionados têm um limite de 25 MB. Um arquivo muito grande colocado na pasta do projeto já está visível em `/workspace` e não precisa de nenhuma cópia.

### Como faço para sair do Deepsand completamente?

Use o botão liga / desliga na parte inferior da barra lateral esquerda e escolha **Sair para a área de trabalho**. Ele remove o ícone da bandeja, fecha a janela e interrompe os sandboxes, mesmo quando **perto da bandeja** está ativado. O mesmo menu possui **Minimizar para bandeja** e uma ação Docker que inicia ou reinicia Docker Desktop. Sair também encerra Docker Desktop por padrão, depois que os sandboxes forem interrompidos e somente quando nenhum outro contêiner estiver em execução, então a VM não permanece residente; **Configurações → Geral → Fechamento → Sair Docker Desktop quando Deepsand sair** desliga. O **Saia e pare os sandboxes** da bandeja segue a mesma regra. O botão fechar normal segue **Configurações → Geral → Fechamento**.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">Atualizações, ferramentas, e segurança</h2></summary>
<div class="faq-category-body">

### Como faço para atualizar Deepsand?

Abra **Configurações**, então **Atualizações**, e verifique se há uma versão mais recente. As compilações de versão baixam atualizações assinadas e reiniciam o aplicativo após instalar uma. A instalação de uma atualização interrompe a execução de sandboxes.

### Existe uma interface de linha de comando?

Sim. `deepsandctl` fornece comandos sem cabeça, como `doctor`, `plan`, `run`, `watch`, `requests` e `network`. O aplicativo de desktop e o CLI compartilham o mesmo código de política em `deepsand-core`.

### Como faço para relatar um problema de segurança?

Não abra uma edição pública por um problema de segurança. Contate os mantenedores em particular através do canal de relatórios de segurança do repositório e inclua detalhes suficientes para reproduzir o problema.

</div>
</details>

<details id="tasks-agents-and-appearance" class="faq-category">
<summary><h2 class="faq-category-title">Tarefas, agentes, e aparência</h2></summary>
<div class="faq-category-body">

### Como enfileirar tarefas para o agente?

Abra a guia **Tarefas**, escreva uma tarefa no compositor e escolha **Envio automático** se o agente deve iniciá-la assim que for solicitado. Você pode anexar arquivos ou pastas, editar ou reordenar tarefas, responder à pergunta de um agente e aceitar ou descartar tarefas de acompanhamento sugeridas. A fila são dados para o agente, não uma permissão: nada em uma tarefa pode ampliar o alcance do sandbox. Consulte [Tarefas e aprovação de conclusão](./desktop#tasks-and-completion-approval).

### O que são botões de revisão de tarefas e aprovação de imagens?

Quando uma imagem termina uma tarefa ativa, Deepsand pode mostrar seus próprios botões fixos **Marcar tarefa como concluída** e **Marcar tarefa como não concluída** abaixo da imagem. Seus rótulos e estilo verde/vermelho são controlados por Deepsand, não pelo assistente, que fornece apenas o ID da tarefa. Concluído marca a tarefa concluída; não concluído o mantém aberto e bloqueia a ferramenta `deepsand_task_complete` do assistente para essa tarefa até que você aprove uma revisão posterior.

Escolha **Configurações → Agente → Conclusão da tarefa** para tornar **Permitir conclusão silenciosa** (padrão) ou **Exigir aprovação de imagem** o padrão global. Cada tarefa pode substituí-la por seu seletor **Conclusão**. Um clique de revisão de tarefa nunca é uma concessão de permissão; ele apenas atualiza a lista de tarefas.

### O que é a guia Agentes?

Mostra o agente DeepCode principal e os subagentes que ele executa dentro do mesmo processo CLI. A árvore lista o status e o uso de token, e você pode abrir transcrições somente leitura para vários agentes. A seleção de um agente concentra o terminal compartilhado naquela sessão; não inicia um segundo agente. Os subagentes herdam o mesmo sandbox e permissões do projeto e não podem conceder acesso extra.

### Como mudo o tema ou ativo os efeitos sonoros?

Abra **Configurações → Tema** para escolher Midnight, Candy Dusk, Daylight, Frutiger Aero, Sunset Ember, T-Rex Runner ou Vaporwave Sunset. Os temas se aplicam imediatamente, e **Movimento do tema** ou **Velocidade de animação** podem suavizar ou remover animações decorativas. O tema Vaporwave também possui paleta, velocidade do horizonte (60–160 BPM) e controles de linha de varredura CRT.

Abra **Configurações → Efeitos sonoros** para ativar sons de alerta (desativado por padrão), escolha um som e volume por evento, fazer upload de áudio personalizado de até 8 MB por arquivo, e limite a reprodução quando você estiver longe do teclado, quando a janela está fora de foco, ou ambos. Temas e sons são preferências locais e nunca mudam a sandbox.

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
