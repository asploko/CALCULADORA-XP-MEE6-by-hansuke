# MEE6 Dynamic Insland by hansuke

Acompanhe seu nível no Discord e veja quanto falta para a próxima meta em uma ilha flutuante para Windows.

**[Baixar para Windows x64](https://github.com/ASPLOKO/MEE6-Dynamic-Insland-by-hansuke/releases/latest/download/MEE6-Dynamic-Insland-by-hansuke.exe)** · [Histórico de versões](https://github.com/ASPLOKO/MEE6-Dynamic-Insland-by-hansuke/releases)

## Atualizações do aplicativo

**Usa a v3.1.1 ou anterior?** Feche o aplicativo e substitua o executável pelo download acima. Essa primeira atualização é manual. Mantenha o aplicativo em uma pasta na qual você possa gravar arquivos.

A partir da v3.2.0, o app consulta a release estável mais recente do GitHub ao iniciar. A partir da v3.4.4, a consulta se repete a cada 5 minutos. Da v3.2.0 à v3.4.3, o intervalo é de 3 horas. Quando há uma versão mais recente, uma seta aparece na cápsula. Abra a ilha ou o painel completo e clique em **Atualizar agora**. O botão circular ao lado do perfil continua sincronizando apenas o XP.

O app baixa o executável oficial, confere o tamanho e o SHA-256 informado pelo GitHub, salva os ajustes pendentes e reinicia no mesmo caminho. Uma cópia da versão anterior fica ao lado do executável com a extensão .bak. Se o Windows impedir o início do novo processo, o app tenta restaurar a cópia anterior. Se houver erro, tente novamente ou use o link do GitHub.

## Primeiros passos

1. Feche a versão anterior e abra o executável. Não precisa instalar.
2. Na aba **Servidor**, cole o link do ranking público do MEE6 ou o ID do servidor.
3. Informe seu nome de usuário do Discord, com ou sem @, ou seu ID numérico. Clique em **Conectar**.
4. Em **Ao vivo**, escolha o nível desejado. Marque **Atualizar a cada minuto** na aba Servidor para sincronizar automaticamente.

A consulta usa o ranking público do MEE6, sem senha ou token. A busca percorre o ranking público sem um limite fixo de posições no aplicativo. A disponibilidade dos dados depende do MEE6.

**Para acelerar a busca**, use o comando `/rank` no Discord e preencha o campo opcional **Posição** antes de conectar. Por exemplo, para a posição #500.211, digite `500211`. O aplicativo consulta primeiro essa faixa e salva a posição encontrada para as próximas sincronizações.

Sem uma posição conhecida, a primeira busca começa no topo e pode demorar em servidores grandes. O aplicativo verifica uma página primeiro e depois consulta até três páginas em paralelo. Ao localizar a conta, cancela as consultas pendentes. Se o serviço limitar os pedidos, o app desacelera e retoma o ritmo gradualmente.

O cache local guarda as 16 combinações de conta e servidor consultadas com sucesso mais recentemente. Cada entrada contém uma chave derivada dos identificadores por SHA-256 e a posição. O app consulta os dados atuais no MEE6 a cada sincronização, sem salvar páginas do ranking. Uma posição digitada manualmente tem prioridade sobre o cache.

Acompanhe o progresso na aba **Servidor** ou clique em **Cancelar**. Se sua conta não aparecer, confira o servidor, a visibilidade do ranking e seu ID.

## Como usar

- **Ao vivo** mostra avatar, posição, XP e progresso. Inicie ou cancele o lembrete de mensagens. Quando uma sincronização detectar que você subiu de nível, a ilha mostra um aviso animado.
- **Previsões** compara cenários de 15, 20 e 25 XP por mensagem. Estime o tempo total, as horas por dia ou o prazo. Use **Copiar resumo** ou **Copiar imagem** para compartilhar no Discord.
- **Ajustes** reúne oito temas, formatos, animações, sons e opções de inicialização com o Windows. Escolha o tamanho compacto, médio ou grande. O **Modo jogo** usa o sinal de tela cheia do Windows para ocultar a ilha e restaurá-la ao sair. Também pode detectar vídeos e apresentações. O painel completo permanece visível.
- **Servidor** salva os perfis sincronizados. Clique em **+ Novo** para adicionar um servidor e use as setas para alternar entre os perfis. A troca encerra a sessão e cancela o lembrete atual.
- **Progresso** permite ajustar a meta diária de cada perfil (inicialmente 1.000 XP), ver os ganhos em 7 ou 30 dias e acompanhar a sessão desde a primeira sincronização. O tempo indica quanto tempo o perfil ficou aberto.
- **Posição livre** permite arrastar a cápsula ou a barra superior da ilha aberta. A posição fica salva no monitor principal.
- **Painel completo** abre pela seta no topo. Use a roda do mouse para alternar abas na ilha aberta. Em **Ajustes**, a roda percorre a lista primeiro. No início, role para cima para voltar a **Servidor**. No fim, role para baixo para abrir **Progresso**.

### Como ler as barras de previsão

As três barras mostram a mesma porcentagem de XP acumulado desde o nível zero até a meta. O preenchimento é atualizado na sincronização com o MEE6. Ao atingir ou ultrapassar a meta, as barras permanecem em 100% até você escolher outro nível.

Os cenários estimam quantas mensagens equivalem ao XP acumulado e quantas ainda faltam, considerando 25, 20 ou 15 XP por mensagem. O símbolo ≈ indica uma estimativa. Bônus e outras fontes de XP podem alterar a relação entre XP e mensagens.

### Histórico e previsão pessoal

A primeira leitura de cada dia local estabelece a base. Os ganhos anteriores a ela não podem ser separados dos ganhos do dia anterior. O gráfico usa as diferenças positivas entre sincronizações, inclusive quando você muda de nível. Um traço indica um dia sem leitura.

A previsão pessoal usa a média dos sete dias anteriores, a partir do primeiro registro. Dias sem leitura nesse intervalo contam como zero. A estimativa aparece após o primeiro dia com ganhos registrados. O histórico fica no arquivo de configurações, separado por servidor e conta, com até 30 dias por perfil.

### Lembrete de mensagens

Abra **Ajustes → Lembrete** para escolher o modo. A escolha fica salva. Mudar de modo interrompe o ciclo atual.

- **Automático** — Clique em **▶ 01:10** na aba Ao vivo. O timer reinicia a cada 70 segundos.
- **Confirmado** (padrão para quem ainda não salvou uma preferência) — Após enviar uma mensagem no Discord, clique em **▶ 01:00** na aba **Ao vivo**. Quando o tempo acabar, clique em **Enviei mensagem** após o próximo envio. **Cancelar** encerra o ciclo e devolve o espaço da contagem ao XP. O aplicativo não lê suas mensagens.

Nos últimos 10 segundos o timer pulsa em amarelo. Ao terminar, o alerta toca uma vez se o som estiver habilitado. Clique na contagem para pausar ou retomar. Para expandir a ilha, clique fora do timer. O lembrete não confirma se o MEE6 concedeu XP.

### Menos consultas ao MEE6

- O lembrete de mensagens não dispara consultas extras de XP.
- A atualização automática consulta até três páginas próximas da última posição conhecida. Se a conta mudou de faixa, informe a posição do /rank ou inicie uma busca manual na aba **Servidor**.
- A busca manual continua percorrendo o ranking público até encontrar o perfil ou chegar ao fim.

### Limite de consultas (HTTP 429)

O aplicativo mostra a espera em minutos e segundos e guarda o prazo mesmo se você fechar e reabrir a ilha. Durante a pausa, os dados exibidos podem estar desatualizados. Quando o prazo termina, a busca retoma gradualmente o ritmo de consultas. O MEE6 ainda pode impor novas pausas.

## Dados e compatibilidade

O aplicativo salva preferências e identificadores localmente em `%APPDATA%\MEE6-Dynamic-Island-by-hansuke\settings.ini`. O caminho anterior foi mantido por compatibilidade. O app consulta o MEE6, a CDN do Discord para o avatar e o GitHub para verificar atualizações. A inicialização com o Windows vem ativada e pode ser desmarcada nos Ajustes.

Prefere a calculadora clássica com OCR e exportação PNG? [Baixe a v3.0.0](https://github.com/ASPLOKO/MEE6-Dynamic-Insland-by-hansuke/releases/tag/v3.0.0).

## Compilar no Windows

Use Rust stable x86_64-pc-windows-gnu e MinGW-w64 com `windres` no PATH. Execute `build.bat` para testar, compilar e verificar o executável com o Microsoft Defender. Com as dependências em cache, também é possível executar

```powershell
cargo test --locked --offline
cargo build --release --locked --offline
```

O binário fica em `target\release\MEE6-Dynamic-Insland-by-hansuke.exe`.

Projeto independente de hansuke, sem afiliação com o MEE6 ou o Discord. Consulte a [licença](LICENSE).
