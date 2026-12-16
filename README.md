<p align="center">
  <img src="assets/logo.png" width="96" height="96" alt="CALCULADORA-XP/MEE6 by hansuke logo" />
</p>

<h1 align="center">CALCULADORA-XP/MEE6 by hansuke</h1>

<p align="center">
  Aplicativo desktop nativo e ultra-leve em <strong>Rust</strong> para calcular progressão ou regressão reversa de XP do bot MEE6 (Discord), exportar infográficos <strong>16:9 (1920×1080)</strong> ou <strong>1:1 (1080×1080)</strong> no estilo <strong>Apple</strong> e usar o <strong>Mini-Timer de 1 minuto</strong> sempre no topo.
</p>

<p align="center">
  <a href="https://github.com/asploko/CALCULADORA-XP-MEE6-by-hansuke/releases/latest/download/CALCULADORA-XP-MEE6-by-hansuke.exe">
    <img src="https://img.shields.io/badge/Download_Direto_(.exe)-Windows_10%2F11-0A84FF?style=for-the-badge&logo=windows11&logoColor=white" alt="Download Direto Windows" />
  </a>
  <a href="https://github.com/asploko/CALCULADORA-XP-MEE6-by-hansuke/releases">
    <img src="https://img.shields.io/badge/Releases-Todas_as_Vers%C3%B5es-1C1C1E?style=for-the-badge&logo=github&logoColor=white" alt="Ver Releases" />
  </a>
</p>

---

## Download

Clique abaixo para baixar a versão mais recente pronta para usar (arquivo único, sem instalador):

> ### [⬇️ Baixar `CALCULADORA-XP-MEE6-by-hansuke.exe` (Última Versão — Windows 64-bit)](https://github.com/asploko/CALCULADORA-XP-MEE6-by-hansuke/releases/latest/download/CALCULADORA-XP-MEE6-by-hansuke.exe)

- **Não precisa instalar Python, Java nem nenhuma DLL** — basta baixar e abrir com duplo clique.
- Quer ver o histórico de versões ou notas de atualização? Acesse a página de **[Releases](https://github.com/asploko/CALCULADORA-XP-MEE6-by-hansuke/releases)**.

---

## Recursos

- **Aviso de Mensagem a cada 1 Minuto + Mini-Timer "Sempre no Topo":** cronômetro integrado de 60 segundos com **5 sons nativos** (incluindo *Apple Chime* e *Buzina Alta*), **piscar na barra de tarefas do Windows**, **Auto `+20 XP`** com virada automática de nível, botão **`+1 msg`** e **Modo Mini-Timer flutuante (`336×108`)** para deixar sobre o Discord ou jogos.
- **Leitura automática de print (`/rank`):** importe uma imagem, pressione **Ctrl+V** ou **arraste a print** na janela. Usa o **Windows OCR nativo (`Windows.Media.Ocr`)** offline + recorte circular automático e centralizado do avatar.
- **3 Modos de Cronograma:**
  - **Livre:** foca no tempo total necessário.
  - **Data:** define data/hora limite e gera o cronograma diário.
  - **Horas/Dia (Prazo Reverso):** informe quantas horas por dia você conversa e descubra a **data exata** em que vai bater a meta.
- **Metas / Cargos do Servidor:** cadastre cargos intermediários (ex.: `Nv. 30 • Veterano`, `Nv. 50 • Lendário`) e acompanhe quanto falta para o próximo cargo tanto no app quanto no PNG.
- **3 Estilos de Gráfico + 2 Formatos de Exportação (`16:9` e `1:1`):**
  - **Ultra + Anéis:** anéis duplos estilo *Apple Watch Ultra* + tipografia gigante *Keynote* + KPIs.
  - **Keynote:** pôster editorial minimalista com números gigantes.
  - **Bento Grid:** grade completa incluindo o **Cronograma Diário**.
  - Exporte em **16:9 (`1920×1080`)** ou **1:1 (`1080×1080`)**, copie a imagem direto para o Discord ou use **Copiar Texto Discord** (resumo em Markdown pronto para colar no chat).
- **Configurações (`⚙`) + Auto-Save:** 6 temas estilo Apple (`Obsidian`, `Watch Ultra`, `Desert Titanium`, `VisionOS`, `Midnight` e `Claro`), idioma instantâneo (**Português**, **English**, **Español**), formato PNG e salvamento automático em `%APPDATA%`.
- **Verificador silencioso de atualizações:** avisa discretamente na barra inferior quando houver uma nova versão nos Releases do GitHub.
- **Fórmulas oficiais do MEE6:**
  - XP por nível: `5 * n² + 50 * n + 100`
  - XP acumulado até o nível `L`: `(5 / 6) * L * (2 * L² + 27 * L + 91)`
  - Suporte automático a **Modo Progressão** (subindo de nível) e **Modo Regressão Reversa** (excesso de XP), nos cenários **25 / 20 / 15 XP/msg**.

---

<details>
<summary><strong>Para desenvolvedores: compilar do código-fonte (Windows)</strong></summary>

Requisitos:
- [Rust](https://rustup.rs/) (`stable-x86_64-pc-windows-gnu` ou `msvc`)
- MinGW (`windres` / `dlltool`) ou Visual Studio Build Tools

```bat
cargo test
cargo build --release
```

Ou execute diretamente o script [`build.bat`](build.bat).

</details>

## Licença

Distribuído sob a licença **MIT**. Veja [`LICENSE`](LICENSE) para mais detalhes.
