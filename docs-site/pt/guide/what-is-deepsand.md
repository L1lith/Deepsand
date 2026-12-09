---
title: O que é Deepsand?
description: >-
  Um guia em linguagem simples sobre o que o Deepsand faz, para quem se destina e por que é mais
  seguro do que fornecer todo o computador a um assistente de IA.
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

Você não precisa saber como funciona o Docker e não precisa ser um desenvolvedor profissional para começar. Se você puder escolher uma pasta e pressionar um botão, poderá usar o fluxo básico.

## Por que não usar apenas uma janela de bate-papo?

Uma janela de bate-papo pode sugerir código, mas não pode executar seu projeto, ler os arquivos ao seu redor ou verificar se sua sugestão realmente funciona.

Deepsand dá ao assistente um projeto real e ferramentas reais. Ele pode executar comandos, editar arquivos e testar o resultado, enquanto o espaço de trabalho mantém esse trabalho longe do resto do computador.

## Vendo o que o assistente fez

Quando as visualizações estão habilitadas, o assistente pode mostrar um modelo de página, uma captura de tela ou um carrossel de imagens na janela do Deepsand. Ele também pode adicionar botões, campos de texto ou um formulário de pergunta curta, para que você possa escolher uma opção ou descrever uma alteração em vez de digitá-la no terminal.

Esta é uma forma de ver o resultado, não um navegador ativo. As páginas de visualização não podem executar JavaScript, carregar conteúdo remoto ou acessar seus arquivos, e responder nunca concede acesso a nada. Se você não quiser mais esse recurso, abra o menu **…** na visualização e bloqueie-o para o projeto.

Se você deixar uma solicitação de visualização ou permissão sem resposta quando a sessão for interrompida, Deepsand a restaurará na próxima execução e alimentará sua resposta na conversa retomada.

## O que significa "um espaço de trabalho separado"

O assistente vê a pasta do projeto que você escolhe e as pastas que você compartilha deliberadamente. Ele não vê automaticamente seus documentos, fotos, downloads, outros projetos, senhas ou o restante do disco.

Quando precisa de algo fora do espaço de trabalho, tem que pedir. Deepsand pausa o assistente e mostra a solicitação. Nada é compartilhado até que você aprove.

## Para quem é

- **Pessoas que são novas em codificação:** obtém ajuda com um projeto pequeno sem primeiro aprender uma ferramenta de contêiner.
- **Desenvolvedores experientes:** fornece a um agente de IA um ambiente limitado, inspeciona o comando Docker exato e controla o acesso à rede e às ferramentas.
- **Quem quiser um segundo par de mãos:** mantém o assistente focado em um projeto em vez de expor uma máquina inteira.

## O que você mantém no controle

- Qual pasta cada projeto usa.
- Quais pastas extras, se houver, o assistente pode acessar.
- Quais sites ele pode contatar.
- Quais ferramentas estão instaladas no espaço de trabalho.
- Qual modelo e credenciais são usados.
- Quando o espaço de trabalho inicia e para.

## Saber mais

- [Instale Deepsand e crie seu primeiro projeto](./getting-started)
- [Como funciona a caixa de areia](./security)
- [Sob o capô](./for-developers) para o projeto técnico
- [Perguntas frequentes](./faq)
