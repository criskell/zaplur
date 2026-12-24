# Zaplur

Português | [English](README.en.md)

Extensão do Chrome que cobre nomes, fotos e mensagens no WhatsApp Web.

Ao ativar, o que já estava na conversa fica coberto. O que chegar depois aparece.

| Desligado | Ligado |
|---|---|
| ![Conversa visível](docs/off.png) | ![Conversa coberta](docs/on.png) |

As imagens são de uma página de demonstração.

## Instalar

1. Abra `chrome://extensions` e ligue o Modo do desenvolvedor.
2. Clique em "Carregar sem compactação" e escolha a pasta `extension`.
3. Recarregue o WhatsApp Web.

## Usar

Controle pelo ícone na barra do Chrome ou pelos atalhos:

| Atalho | Ação |
|---|---|
| Alt+Z | liga e desliga |
| Alt+B | cobre e mostra a lista |
| Alt+M | cobre a conversa inteira |

O botão de olho mostra uma mensagem por vez.

<img src="docs/popup.png" alt="Controles na barra do Chrome" width="270">

## Limites

- Protege prints e tela compartilhada. O texto continua na página.
- Não cobre notificações nem mídia em tela cheia.
- Pode parar de funcionar se o WhatsApp mudar a página.

## Desenvolver

```sh
cargo test
node build.mjs
```

Precisa de Node e Rust com o alvo `wasm32-unknown-unknown`.
