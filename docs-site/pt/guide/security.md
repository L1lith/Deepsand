---
title: Como funciona a caixa de areia
description: O que Deepsand impõe, o que você decide e o que a sandbox não pode alcançar.
---

# Como funciona a caixa de areia

Resumindo: o assistente pode trabalhar no projeto que você escolher e nas pastas que você aprovar, e em nenhum outro lugar do seu computador.

A promessa de Deepsand é restrita e testável: o sandbox pode alcançar o diretório do projeto e os diretórios que você concede explicitamente, e nada mais.

## A fronteira

O contêiner não tem visão do sistema de arquivos host além das montagens de ligação que Deepsand escolheu. Outros caminhos de host não existem dentro do namespace de montagem do contêiner, portanto não há nenhum arquivo host para o qual escapar.

Todo o resto descrito aqui é uma defesa profunda além desse limite.

## O que é aplicado

- Somente o espaço de trabalho e as concessões explícitas são montadas no host.
- O spool de resposta e o diretório de estado são montados como somente leitura.
- Os soquetes de tempo de execução do contêiner são rejeitados por nome.
- O sistema de arquivos raiz do contêiner é somente leitura, com sistemas de arquivos temporários dimensionados para `/tmp` e `/run`.
- Os links simbólicos são resolvidos antes que um caminho seja verificado, portanto, um link não pode disfarçar um alvo proibido.
- Os privilégios são eliminados antes da execução de DeepCode, e `no-new-privileges` evita que eles sejam recuperados.

## Modos de rede

| Modo | O que permite |
| --- | --- |
| Nenhum | Somente o endpoint do modelo por meio do proxy Deepsand. |
| Lista de permissões | O endpoint do modelo, o proxy e os hosts ou endereços na lista de permissões. |
| Internet | Acesso à Internet, com faixas locais e privadas bloqueadas dentro do contêiner. |
| Completo | Acesso à Internet sem bloqueio de rede local. Use-o somente quando o sandbox realmente precisar da sua rede local. |

Um nome de host na lista de permissões passa pelo proxy, que resolve o próprio nome e recusa um resultado no espaço de endereço privado. Um endereço na lista de permissões é permitido diretamente pelas regras do contêiner, porque um cliente de banco de dados ou outro programa não HTTP não pode usar o proxy. Uma porta nomeada em uma entrada também é publicada no loopback do host, nunca em todas as interfaces.

## As visualizações são dados, não código

Quando o assistente mostra uma visualização HTML ou uma imagem, o conteúdo é validado no host antes que a janela o veja. O HTML é higienizado, scripts e links são removidos, e é renderizado em um iframe com um atributo `sandbox` vazio e sua própria política `default-src 'none'`. O JavaScript não é executado e a visualização não pode carregar recursos de rede nem ler arquivos host.

Uma imagem deve ser resolvida dentro de `/workspace` ou uma concessão, ser um arquivo PNG, JPEG, GIF ou WebP reconhecido e ser passada para a janela como dados em vez de um caminho de host. Um carrossel aplica a mesma validação a cada slide e tem um limite de tamanho total.

Os botões, campos de texto, campos de imagem, campos de arquivo e formulários de perguntas que respondem a uma visualização são controles de host nativos fora do iframe. O assistente não pode fornecer um retorno de chamada ou URL. Uma resposta de visualização são dados para o modelo, nunca uma concessão de permissão: ela não pode adicionar uma montagem, permitir um host ou expor um segredo. Fechar e bloquear são decisões de interface; o bloqueio desativa a capacidade de exibição do projeto. **Encerrar execução do agente** é uma ação do operador local, não uma resposta ou concessão: ela fecha a solicitação e envia a mesma interrupção Esc do terminal.

Os controles de revisão de tarefas são de propriedade do host da mesma maneira. Para uma revisão da tarefa de imagem, o assistente fornece apenas um ID de tarefa; Deepsand valida, renderiza seus próprios botões fixos **Marcar tarefa como concluída** e **Marcar tarefa como não concluída** com rótulos e cores fixas, e rejeita quaisquer rótulos, cores, campos de resultado ou ações extras de botão do assistente. O clique atualiza a lista de tarefas do projeto no host: complete marca a tarefa concluída, e não concluído o mantém aberto e recusa a ferramenta de conclusão do sandbox para essa tarefa até uma aprovação posterior. A política de conclusão de tarefas (por tarefa ou padrão global) é uma regra de fluxo de trabalho do operador aplicada pelo host, não é um recurso de sandbox; um clique de revisão de tarefa nunca concede uma pasta, um destino de rede, uma ferramenta ou um segredo.

Os uploads de campos de imagens e arquivos passam pelo mesmo caminho de anexo que os terminais: um arquivo já dentro de `/workspace` ou uma concessão é nomeada no local, um arquivo externo precisa de confirmação antes de ser copiado, e apenas caminhos de sandbox alcançam o modelo. Enquanto uma visualização mantém o sandbox pausado, o host descongela o contêiner apenas para essa cópia e o pausa novamente; o turno do agente permanece bloqueado no popup sem resposta. Os bytes colados ou selecionados são limitados a 25 MB e os arquivos grandes seguem as mesmas regras de confirmação e armazenamento persistente descritas abaixo.

Um pop-up restaurado é o mesmo arquivo de solicitação e passa pelo mesmo caminho de validação e resposta. O marcador `deferred` é gravado pelo host no diretório de estado, que o sandbox vê como somente leitura; um arquivo de solicitação não pode reivindicá-lo. A repetição de uma resposta diz ao modelo retomado para coletá-la com `deepsand_check_request`; não concede nada por si só. A repetição é enviada quando CLI está ocioso e a entrada digitada aguarda até terminar.

## Pastas que você anexa

Descartar uma pasta é uma decisão explícita do operador, não algo que o modelo possa acionar por conta própria. A caixa de diálogo oferece uma concessão de leitura, uma concessão de leitura/gravação, uma cópia na pasta de entrada temporária do sandbox ou cancelamento.

Uma bolsa passa pela mesma canonização, verificações de caminho bloqueado e política de montagem como qualquer outro diretório compartilhado, e pode reiniciar o sandbox para que a nova montagem possa ser adicionada. Uma cópia vai para `/tmp/deepsand-incoming`, que fica fora de cada montagem e desaparece quando o contêiner é recriado. Links simbólicos e arquivos especiais são ignorados, a cópia é limitada e o modelo recebe caminhos de sandbox em vez de caminhos de host. O cancelamento não anexa nada e deixa o prompt ou pop-up como estava.

Um único arquivo descartado acima de 64 MiB é copiado para `/home/deepcode/.deepcode/attachments` no volume de estado apoiado em disco da sandbox em vez do `/tmp` apoiado em RAM, portanto, um upload muito grande não pode esgotar a memória do contêiner. Arquivos iguais ou superiores a 128 MiB também exigem uma confirmação de tamanho antes que qualquer byte seja copiado, e um arquivo grande e de fora do projeto é confirmado uma vez na mesma caixa de diálogo. Nenhum dos destinos está dentro da montagem ou concessão do projeto e nenhum expõe um caminho de host ao modelo.

## Redação secreta

Antes de uma solicitação de modelo sair do sandbox, Deepsand substitui os valores secretos do projeto conhecidos e a chave do modelo API no corpo da solicitação por `[SECRET REDACTED]`. Ele também edita esses valores dos arquivos de texto que o host copia para a sandbox, então caiu `.env`, JSON ou log não carrega uma credencial na conversa por acidente. Os arquivos que já estão no projeto nunca são reescritos.

Isto é uma redução de acidentes, não um limite de confidencialidade. Corresponde aos valores exatos e às suas codificações comuns JSON ou URL; pode perder um valor que foi dividido, transformado ou codificado de outra maneira, um valor menor que oito caracteres, arquivos binários ou compactados, e o tráfego que o agente envia por meio de um cliente diferente. Isso não altera o cabeçalho Authorization que autentica a chamada do modelo.

## O que você decide

Deepsand nunca concede acesso automaticamente. Uma solicitação chega até você com o caminho, host, ferramenta ou recurso solicitado, e o sandbox permanece pausado até você decidir.

Uma solicitação de algo que o sandbox já possui é recusada com uma explicação, porque uma permissão automática seria um consentimento que você nunca deu. Qualquer coisa ambígua chega até você.

## Contra o que não protege

- O provedor do modelo pode ver o conteúdo que você envia para ele.
- Os arquivos que você coloca na área de trabalho ficam visíveis na sandbox e podem ser alterados ou excluídos.
- Uma ferramenta ou instrução de modelo malformada ainda pode solicitar acesso. A decisão continua sendo sua.
- O próprio Docker está fora do limite. Mantenha Docker Desktop e o sistema operacional host atualizados.

## Leia mais

O modelo de segurança completo, incluindo os testes que afirmam cada propriedade, está em [documentos/SEGURANÇA.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

A arquitetura é descrita em [docs/ARQUITETURA.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
