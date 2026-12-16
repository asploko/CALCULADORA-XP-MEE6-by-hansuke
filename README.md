<p align="center">
  <img src="assets/logo.png" width="96" height="96" alt="CALCULADORA-XP/MEE6 by hansuke logo" />
</p>

<h1 align="center">CALCULADORA-XP/MEE6 by hansuke</h1>

<p align="center">
  Aplicativo desktop nativo e ultra-leve em <strong>Rust</strong> para calcular progressão ou regressão reversa de XP do bot MEE6 (Discord), exportar infográficos <strong>1920×1080</strong> no estilo <strong>Apple</strong> e receber avisos automáticos a cada <strong>1 minuto</strong> de cooldown.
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

- **Aviso de Mensagem a cada 1 Minuto (Cooldown MEE6):** cronômetro integrado de 60 segundos com **Iniciar/Pausar**, **Reiniciar**, **alerta sonoro nativo**, **banner visual** e **contador de ciclos** para nunca perder o tempo do XP no Discord.
- **Leitura automática de print (`/rank`):** importe uma imagem, pressione **Ctrl+V** ou **arraste a print** na janela. Usa o **Windows OCR nativo (`Windows.Media.Ocr`)** offline + recorte circular automático e centralizado do avatar.
- **3 Estilos de Gráfico (PNG 1920×1080):**
  - **Ultra + Anéis:** anéis duplos de progresso estilo *Apple Watch Ultra* + tipografia gigante *Keynote* + KPIs.
  - **Keynote:** pôster editorial minimalista com números gigantes.
  - **Bento Grid:** grade completa incluindo o **Cronograma Diário** quando houver prazo definido.
- **6 Temas Estilo Apple (App + PNG independentes):** `Obsidian` (padrão), `Watch Ultra`, `Desert Titanium`, `VisionOS`, `Midnight` e `Claro`.
- **Multi-idioma instantâneo:** alterne em 1 clique entre **Português (`PT`)**, **English (`EN`)** e **Español (`ES`)** — traduzindo tanto o app quanto o PNG exportado.
- **Fórmulas oficiais do MEE6:**
  - XP por nível: `5 * n² + 50 * n + 100`
  - XP acumulado até o nível `L`: `(5 / 6) * L * (2 * L² + 27 * L + 91)`
  - Suporte automático a **Modo Progressão** (subindo de nível) e **Modo Regressão Reversa** (excesso de XP), nos cenários **25 / 20 / 15 XP/msg**.
- **Exportação rápida e baixo uso de RAM:** preview em tempo real otimizado em memória, **Salvar PNG (1920×1080)** e **Copiar Imagem** direto para colar no Discord.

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
