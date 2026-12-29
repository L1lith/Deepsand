---
title: O que é Deepsand?
description: >-
  Um guia em linguagem simples sobre o que Deepsand faz, para quem se destina e por que é mais
  seguro do que dar todo o seu computador a um assistente de IA.
---

# O que é Deepsand?

Deepsand é um aplicativo de desktop que permite que um assistente de codificação de IA ajude em um projeto dentro de seu próprio espaço de trabalho separado.

Pense nisso como uma bancada em outra sala. Você traz o projeto para o qual deseja ajuda. O auxiliar pode usar aquela bancada e os materiais que você entregar, mas não pode vagar pelo resto da casa.

## Para que é útil

- Corrigindo um bug em um site ou programa pequeno.
- Adicionando um recurso a um projeto existente.
- Explicando o código que você herdou ou não reconhece.
- Escrever testes, documentação ou um primeiro rascunho.
- Explorar um repositório desconhecido sem dar a um assistente acesso a todo o resto da sua máquina.
- Revendo uma página gerada, captura de tela ou conjunto de imagens e escolhendo o que alterar.

Você não precisa saber como Docker funciona e não precisa ser um desenvolvedor profissional para começar. Se você puder escolher uma pasta e pressionar um botão, poderá usar o fluxo básico.

## Por que não usar apenas uma janela de bate-papo?

Uma janela de bate-papo pode sugerir código, mas não pode executar seu projeto, ler os arquivos ao seu redor ou verificar se sua sugestão realmente funciona.

Deepsand dá ao assistente um projeto real e ferramentas reais. Ele pode executar comandos, editar arquivos e testar o resultado, enquanto o espaço de trabalho mantém esse trabalho longe do resto do computador.

## Vendo o que o assistente fez

Quando as visualizações estão habilitadas, o assistente pode mostrar um modelo de página, uma captura de tela ou um carrossel de imagens na janela de Deepsand. Para visualizações comuns também pode adicionar botões, campos de texto ou um pequeno formulário de pergunta, então você pode escolher uma opção ou descrever uma alteração em vez de digitá-la no terminal.

Quando uma imagem termina uma tarefa, você pode revisá-lo com os botões **Marcar tarefa como concluída** e **Marcar tarefa como não concluída** do próprio Deepsand. Deepsand escolhe esses rótulos e seu estilo verde/vermelho, não o assistente, e um clique atualiza a lista de tarefas diretamente. Você pode exigir aprovação de imagem para uma tarefa ou como padrão para novas tarefas.

Esta é uma maneira de ver o resultado, não um navegador ativo. As páginas de visualização não podem executar JavaScript, carregar conteúdo remoto ou acessar seus arquivos, e responder nunca concede acesso a nada. Se você não quiser mais o recurso, abra o menu **…** na visualização e bloqueie-o para o projeto.

Se você deixar uma solicitação de visualização ou permissão sem resposta quando a sessão for interrompida, Deepsand restaura-o na próxima execução e alimenta sua resposta na conversa retomada.

## Uma lista de tarefas e ajudantes

A aba **Tarefas** permite anotar trabalhos para o assistente, anexar arquivos ou pastas e escolher se cada tarefa será enviada automaticamente. O assistente pode ler a fila, fazer perguntas sobre uma tarefa e sugerir tarefas de acompanhamento para você aceitar ou dispensar. Você também pode decidir que uma tarefa deve ser aprovada a partir de uma imagem revisada antes de ser marcada como concluída.

Para trabalhos maiores, DeepCode pode executar subagentes junto com o assistente principal. A guia **Agentes** mostra a árvore do agente e as transcrições somente leitura, para que você possa ver qual auxiliar está trabalhando em quê, mantendo a mesma sandbox e permissões.

## O que significa "um espaço de trabalho separado"

O assistente vê a pasta do projeto que você escolhe e as pastas que você compartilha deliberadamente. Ele não vê automaticamente seus documentos, fotos, downloads, outros projetos, senhas ou o restante do disco.

Quando precisa de algo fora do espaço de trabalho, tem que pedir. Deepsand pausa o assistente e mostra a solicitação. Nada é compartilhado até que você aprove.

## Para quem é

- **Pessoas que são novas em codificação:** obtenha ajuda com um projeto pequeno sem primeiro aprender uma ferramenta de contêiner.
- **Desenvolvedores experientes:** fornece a um agente de IA um ambiente limitado, inspecione o comando Docker exato, e controlar o acesso à rede e às ferramentas.
- **Quem quiser um segundo par de mãos:** mantém o assistente focado em um projeto em vez de expor uma máquina inteira.

## O que você mantém no controle

- Qual pasta cada projeto usa.
- Quais pastas extras, se houver, o assistente pode acessar.
- Quais sites ele pode contatar.
- Quais ferramentas estão instaladas no espaço de trabalho.
- Qual modelo e credenciais são usados.
- Quando o espaço de trabalho inicia e para.
- Se as tarefas podem ser concluídas silenciosamente ou exigir a aprovação de uma imagem revisada.

## Saber mais

- [Instale Deepsand e crie seu primeiro projeto](./getting-started)
- [Como funciona a caixa de areia](./security)
- [Sob o capô](./for-developers) pelo projeto técnico
- [Perguntas frequentes](./faq)
