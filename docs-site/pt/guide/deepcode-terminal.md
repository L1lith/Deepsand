---
title: Usando o terminal DeepCode
description: >-
  Como usar o DeepCode CLI dentro do Deepsand, seus principais comandos de barra e atalhos de
  teclado.
---

# Usando o terminal DeepCode

Deepsand executa [DeepCode CLI](https://github.com/lessweb/deepcode-cli) dentro da sandbox. A guia **terminal** é uma sessão DeepCode ao vivo: digite uma solicitação em linguagem normal ou use um dos comandos de barra de DeepCode para controlar a sessão.

Você não instala DeepCode em sua própria máquina. Deepsand inicia o CLI no contêiner do projeto, onde pode ver `/workspace` e os diretórios que você compartilhou.

Saiba mais no [Página inicial do projeto DeepCode](https://deepcode.vegamo.cn/) ou no [Repositório DeepCode](https://github.com/lessweb/deepcode-cli).

## Iniciar uma sessão

1. Selecione um projeto na barra lateral.
2. Pressione **Correr**.
3. Aguarde o início da sandbox. Se a imagem estiver faltando, Deepsand a construirá primeiro e mostrará a saída da construção em **Atividade**.
4. O terminal DeepCode aparece quando o CLI está pronto.

Parar a sandbox encerra o contêiner. Iniciar o projeto novamente retoma a conversa DeepCode anterior, quando existir.

## Modos Agente e Shell

O terminal possui dois modos, selecionados acima do terminal:

- **Agente** é a sessão DeepCode descrita nesta página.
- **Concha** abre `bash -l` como o usuário sandbox dentro do mesmo contêiner em execução. Ele vê `/workspace` e as concessões do projeto e é útil para inspecionar arquivos ou executar um comando sem perguntar ao modelo.

Alternar entre os modos deixa o processo e a conversa do agente em paz. Deepsand redesenha o terminal em um switch em vez de deixar um painel vazio. O modo **Concha** ainda é executado dentro da raiz somente leitura e do limite de permissão do sandbox; ele não pode instalar pacotes ou acessar qualquer coisa que o contêiner ainda não possua.

## Peça a DeepCode para fazer algo

Digite uma solicitação normal e pressione **Digitar**. Por exemplo:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode pode ler e editar arquivos na área de trabalho, executar comandos e usar as ferramentas selecionadas para o projeto. Você permanece no controle: quando precisa de algo fora do espaço de trabalho, o Deepsand pausa o sandbox e pergunta primeiro.

## Comandos de barra principais

Os comandos de barra começam com `/`. Digitar `/` sozinho abre o menu de comando.

| Comando | O que faz |
| --- | --- |
| `/new` | Comece uma nova conversa |
| `/resume` | Escolha uma conversa anterior para continuar |
| `/fork` | Bifurque a conversa atual |
| `/continue` | Continue a conversa ativa ou escolha uma para retomar |
| `/model` | Mudar o modelo, o modo de pensar e o esforço de raciocínio |
| `/raw` | Alternar o modo de exibição: rolagem Normal, Lite ou Raw |
| `/init` | Crie um arquivo `AGENTS.md` com instruções do projeto |
| `/skills` | Liste as habilidades disponíveis para DeepCode |
| `/mcp` | Mostrar status do servidor MCP e ferramentas disponíveis |
| `/undo` | Restaurar o código, a conversa ou ambos para um ponto anterior |
| `/exit` | Sair do DeepCode |

Um projeto já pode ter um `AGENTS.md`; verifique antes de usar `/init` para não substituir as instruções que já estão lá.

## Atalhos de teclado

| Chave | Ação |
| --- | --- |
| `Enter` | Envie o prompt |
| `Shift+Enter` | Insira uma nova linha em vez de enviar |
| `Ctrl+J` | Insira uma nova linha |
| `Ctrl+C` ou `Ctrl+Shift+C` | Copie a seleção do terminal |
| `Ctrl+T` | Interromper a rotação ou processo do modelo em execução |
| `Esc` | Interromper a virada do modelo atual |
| `Ctrl+F` | Abra ou feche a barra de localização do terminal |
| `Ctrl+Delete` | Exclua a palavra após o cursor |
| `Ctrl+Backspace` | Exclua a palavra antes do cursor |
| `Ctrl+V`, `Ctrl+Shift+V` ou `Shift+Insert` | Colar texto, imagem ou arquivos |
| `Up`/`Down` | Navegue pelo histórico de prompts sem perder um rascunho não enviado |
| `Ctrl+D` duas vezes | Sair do DeepCode |

`Enter` envia. `Shift+Enter` e `Ctrl+J` inserem uma quebra de linha e o texto de várias linhas colado é normalizado para feeds de linha, de modo que mantém suas linhas em vez de enviar uma vez por linha. Isso é importante porque um terminal não pode colocar Shift no byte que Enter envia; Deepsand traduz o atalho no mesmo caminho de nova linha que CLI já entende.

`Ctrl+C` copia a seleção e sem seleção não faz nada: não é mais a interrupção. Use `Ctrl+T` para interromper um turno ou comando em execução; `Esc` ainda interrompe a rotação do modelo atual. Após interromper, você pode digitar outra solicitação; a sandbox não é reiniciada.

`Ctrl+Delete` e `Ctrl+Backspace` excluem palavras inteiras no prompt e nas respostas das perguntas em texto livre. Se você começar a digitar um rascunho, pressione `Up` para ver o histórico e, em seguida, pressione `Down` novamente após a entrada mais recente, o rascunho não enviado retornará exatamente como você o digitou.

## Procurando no terminal

Pressione `Ctrl+F` para abrir a barra de localização no canto superior direito do terminal. Ele foca o campo de pesquisa imediatamente e destaca cada correspondência no buffer do terminal enquanto você digita, com um contador mostrando a correspondência ativa e o total.

- `Enter` passa para a próxima partida e `Shift+Enter` para a anterior.
- Os botões de seta fazem o mesmo quando o campo não está em foco.
- `Esc` ou o botão **×** fecha a barra de localização e limpa os realces.

Abrir a barra de localização lembra o que estava em foco e fechar retorna o foco ali; se esse elemento desaparecer, o foco retornará ao terminal. A barra flutua sobre o terminal, portanto, abri-la ou fechá-la não redimensiona o painel nem envia um sinal de redimensionamento para o processo em execução. A pesquisa cobre o buffer de rolagem do terminal, não apenas o que está atualmente na tela.

## Colando arquivos e capturas de tela

`Ctrl+V` (ou `Ctrl+Shift+V`, `Shift+Insert` ou **Colar** do menu de contexto) lida com texto, imagens e arquivos:

- O texto é inserido no prompt, sem enviá-lo. O texto multilinha mantém suas quebras de linha.
- Uma imagem ou arquivo da área de transferência é copiado para a sandbox e seu caminho é inserido no prompt.
- Revise o texto ou caminho inserido e pressione `Enter` quando estiver pronto para enviá-lo.

## Soltando arquivos e pastas no terminal

Arraste um ou mais arquivos para o terminal e seus caminhos serão inseridos no prompt como texto; nada é enviado até que você pressione `Enter`.

- Um arquivo dentro da pasta do projeto, ou dentro de um diretório que você compartilhou com o projeto, é referenciado onde o sandbox já o vê (`/workspace/...` ou `/grants/...`). Nada é copiado.
- Um pequeno arquivo de qualquer outro lugar é copiado para `/tmp/deepsand-incoming` dentro da sandbox e Deepsand pergunta primeiro. Essa pasta não faz parte de nenhum repositório, portanto, um arquivo descartado não pode acabar em um commit e desaparece quando o sandbox é recriado. A caixa de diálogo possui uma opção **Não me avise novamente**, que tem a mesma configuração de **Configurações → Comportamento → Avisar antes de descartar arquivos de fora do projeto**.
- Um arquivo maior que 64 MiB não vai para o sistema de arquivos temporário `/tmp` com suporte de RAM, onde um upload muito grande pode esgotar a memória do contêiner. Em vez disso, ele vai para a pasta de anexos armazenados em disco da sandbox em seu volume de estado persistente. Arquivos de 128 MiB ou maiores também pedem confirmação e mostram seu tamanho antes de qualquer coisa ser copiada; se um arquivo for grande e de fora do projeto, uma caixa de diálogo fará as duas perguntas. Arquivos grandes nunca são colocados na pasta do projeto.
- Em vez disso, uma pasta descartada abre uma decisão: **Conceda acesso de leitura**, **Conceda acesso de leitura/gravação**, **Copie-o em** ou **Cancelar**. Uma concessão adiciona a pasta às permissões do projeto e pode reiniciar o sandbox para que possa ser montado; uma cópia vai para `/tmp/deepsand-incoming` imediatamente. Links simbólicos e arquivos especiais são ignorados e pastas grandes são limitadas.
- Bytes colados ou selecionados (uma imagem da área de transferência ou um arquivo escolhido com o seletor nativo) são limitados a 25 MB; uma seleção maior é recusada com uma mensagem antes que qualquer byte seja copiado.
- **Cancelar** retorna ao mesmo terminal ou pop-up sem anexar nada e deixa qualquer texto já digitado no lugar.
- Se um arquivo não puder ser anexado, os demais ainda serão inseridos e o motivo será informado; uma queda ruim não descarta as boas.
- Quando Deepsand copia um arquivo de texto, ele substitui os segredos do projeto conhecidos e a chave do modelo por `[SECRET REDACTED]`. Um arquivo que já esteja no projeto nunca é reescrito; as solicitações de modelo são editadas separadamente como uma barreira.

## Prévias do assistente

O terminal não é o único lugar onde DeepCode pode se comunicar. Se o modo de interface do agente do projeto estiver ativado - a exibição de imagens está ativada por padrão, enquanto as visualizações HTML são opcionais - o assistente pode mostrar uma visualização HTML estática, uma captura de tela ou um carrossel de imagens em uma sobreposição no terminal. Ele pode adicionar botões, campos de texto, campos de imagem, campos de arquivo ou um pequeno formulário de pergunta abaixo da visualização, e seus rótulos têm seu próprio texto.

Uma visualização não é uma caixa de diálogo de permissão. Ele não pode executar JavaScript, carregar conteúdo remoto, ler arquivos host ou conceder acesso. O **×** vermelho o fecha, o botão de quatro cantos o torna em tela cheia e o menu **…** pode encerrar a execução do agente atual ou bloquear esse recurso de exibição para o projeto. **Encerrar execução do agente** fecha o popup e envia Esc para o agente; o projeto continua em execução. Fechar normalmente permite que o modelo continue com o resultado. A tela inteira é lembrada separadamente para HTML e imagens.

Se uma visualização ou solicitação de permissão não respondida for aberta quando a sessão for interrompida, o aplicativo fechar ou Docker Desktop entrar em suspensão, Deepsand o armazenará em cache e o reabrirá na próxima execução. O pop-up diz que foi restaurado; respondê-la realimenta a decisão na conversa retomada e Deepsand envia a resposta na fila quando o CLI estiver ocioso. A entrada digitada durante o envio aguarda até terminar. Consulte [Recursos da área de trabalho](./desktop) para obter o comportamento do pop-up restaurado e do tempo ocioso.

## Manter-se atualizado

O DeepCode CLI está instalado dentro da imagem do sandbox e o sandbox não pode ser atualizado sozinho. Deepsand fixa a versão CLI para cada versão em `runtime/deepcode-version.txt`; os registros de imagem desse pino e a tag de imagem incluem a revisão do tempo de execução, portanto, a alteração do pino reconstrói a camada CLI na próxima execução. O terminal, portanto, abre na versão com a qual o lançamento foi testado, em vez de seguir npm em cada inicialização.

## Sessões, modelos e desfazer

- `/new` recomeça com uma conversa limpa. Os arquivos do projeto não são excluídos.
- `/resume` e `/continue` trazem de volta uma conversa anterior.
- `/model` altera o modelo, o modo de pensamento e o esforço de raciocínio da sessão. O cabeçalho do projeto também possui um seletor de modelo e um controle deslizante de pensamento; **Equilibrado** é o ponto intermediário e a configuração recomendada para a maioria dos trabalhos.
- `/undo` restaura o código, a conversa ou ambos para um ponto anterior. É a maneira mais rápida de desistir de uma mudança que você não queria.

O histórico de conversas reside no volume de estado Deepsand do projeto, não em seu repositório.

## Permissões e sandbox

O terminal está dentro do contêiner, portanto ele vê o projeto em `/workspace` e os diretórios que você compartilhou explicitamente, e nada mais no seu computador.

Quando DeepCode solicita outro diretório, um destino de rede, uma ferramenta ou outro recurso, Deepsand congela a sandbox e mostra uma caixa de diálogo de permissão.

- **Conceder acesso** aplica a solicitação e retoma a sessão.
- **Agora não** recusa desta vez; DeepCode pode perguntar novamente mais tarde.
- **Não pergunte novamente** recusa, e Deepsand então recusa esse caminho (e tudo abaixo dele) ou o próprio host (e seus subdomínios), não apenas em palavras. Cada bloco está listado em Permissões, onde você pode retirá-lo.
- A aprovação de um diretório recria o contêiner com a nova montagem.

Leia [Como funciona a caixa de areia](./security) antes de compartilhar um diretório que contenha arquivos confidenciais.

## Se o terminal não iniciar

- **A imagem está faltando:** Deepsand o constrói primeiro. Observe **Atividade** para ver o progresso da construção.
- **Docker Desktop não está em execução ou está travado:** dê partida e espere o motor terminar de dar partida. Se o Docker Desktop estiver funcionando, mas o mecanismo não estiver respondendo, reinicie o Docker Desktop. Use o controle **Reinicie Docker Desktop…** no aplicativo quando Deepsand mostrá-lo. Caso contrário, em Windows, clique com o botão direito na baleia Docker na área de notificação e escolha **Reiniciar**; em macOS use o ícone da barra de menu Docker; em Linux abra o menu **Solucionar problemas** do Docker Desktop. Reiniciar Docker Desktop encerra todos os contêineres da máquina. Consulte [as perguntas frequentes sobre Docker](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **A chave API está ausente ou foi rejeitada:** abra **Configurações** e salve uma chave válida.
- **DeepCode saiu:** pressione **Correr** novamente. A sessão anterior pode ser retomada com `/resume`.

## Páginas relacionadas

- [Começando](./getting-started)
- [Obtenha uma chave DeepSeek API](./deepseek-api)
- [Como funciona a caixa de areia](./security)
- [Página inicial do projeto DeepCode](https://deepcode.vegamo.cn/)
