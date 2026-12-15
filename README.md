<p align="center">
  <img src="assets/logo.png" width="96" height="96" alt="CALCULADORA-XP/MEE6 by hansuke logo" />
</p>

<h1 align="center">CALCULADORA-XP/MEE6 by hansuke</h1>

<p align="center">
  Aplicativo desktop nativo em <strong>Rust</strong> para calcular progressão e regressão reversa de XP do bot MEE6 (Discord) e exportar infográficos 1920×1080 no estilo <strong>Apple Bento Grid</strong>.
</p>

---

## Recursos

- **Binário único ultra-compacto (~4,7 MB):** 100% nativo em Rust, sem Python, sem DLLs externas e sem janela de console.
- **Leitura automática de print (`/rank`):** suporta botão **Importar Print**, **Ctrl+V** e **Drag & Drop**, usando o **Windows OCR nativo (`Windows.Media.Ocr`)** offline + recorte circular automático do avatar.
- **Fórmulas oficiais do MEE6:**
  - XP por nível: `5 * n² + 50 * n + 100`
  - XP acumulado até o nível `L`: `(5 / 6) * L * (2 * L² + 27 * L + 91)`
  - Suporte automático a **Modo Progressão** (subindo de nível) e **Modo Regressão Reversa** (excesso de XP).
- **Cenários com cooldown de 60s:** Otimista/Rápido (`25 XP/msg`), Médio (`20 XP/msg`) e Conservador/Lento (`15 XP/msg`).
- **Prazo final opcional:** gera **Cronograma Diário** com ritmo em horas e mensagens por dia.
- **Exportação 1920×1080 (PNG):** preview em tempo real, **Salvar PNG (1920×1080)** e **Copiar Imagem** direto para colar no Discord.

## Download

- **[Download direto — `CALCULADORA-XP-MEE6-by-hansuke.exe` (Última versão)](https://github.com/ASPLOKO/CALCULADORA-XP-MEE6-by-hansuke/releases/latest/download/CALCULADORA-XP-MEE6-by-hansuke.exe)**
- Ou acesse todas as versões na aba **[Releases](https://github.com/ASPLOKO/CALCULADORA-XP-MEE6-by-hansuke/releases)**

## Compilar do código-fonte (Windows)

Requisitos:
- [Rust](https://rustup.rs/) (`stable-x86_64-pc-windows-gnu` ou `msvc`)
- MinGW (`windres`/`dlltool`) ou Visual Studio Build Tools

```bat
cargo test
cargo build --release
```

Ou execute diretamente o script [`build.bat`](build.bat).

## Licença

Distribuído sob a licença **MIT**. Veja [`LICENSE`](LICENSE) para mais detalhes.
