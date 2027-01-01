# Aymur

Configura o mouse Redragon M602-RGB (USB `04d9:fc38`) no Linux: DPI, cor, brilho e modo da luz, com backup e restauração. Aplicativo de computador em Rust, em português.

O nome é o de uma das duas clavas que Kothar, o artesão divino de Ugarit, faz e batiza para Baal: a que vence o mar. É uma ferramenta ajustada para quem a usa.

## Rodar

Precisa de Rust 1.97 ou mais novo e do GTK 4 com os arquivos de desenvolvimento. Só Linux.

Uma vez, para abrir o mouse sem sudo (depois, reconecte o mouse):

```sh
sudo scripts/install-access.sh
```

Com a regra, qualquer programa da sua sessão também pode configurar o mouse.

```sh
cd nsh && cargo run --release
```

Para conhecer sem mexer no mouse:

```sh
cd nsh && AYMUR_SAMPLE=1 cargo run --release
```

## Como grava

1. Lê o mouse inteiro e só continua se reconhecer tudo.
2. Salva um backup do estado atual.
3. Grava só o que foi pedido, sempre com o mesmo valor nos dois eixos.
4. Lê tudo de novo e avisa se algo além do pedido mudou.
5. Depois de reconectar o cabo, compara para provar que ficou salvo.

Fechar a janela ou apertar Ctrl+C no meio espera a gravação terminar. `kill -9` e falta de energia, não.

Os backups ficam em `~/m602-dpi-backups`, no mesmo formato e com a mesma trava do programa de terminal `m602-dpi`.

## Onde está cada coisa

| Pasta | O que é |
|---|---|
| `crates/aymur-core` | protocolo, regras de gravação, backups e escolhas da tela. Sem interface |
| `nsh` | o aplicativo, com [Native Shell](https://nsh.dev). Tem o próprio `Cargo.lock` |
| `nsh/theme.json` | todas as cores, claro e escuro |
| `docs/PROTOCOL.md` | o que se sabe do mouse, separado em medido e suposto |

## Testar

```sh
cargo test             # regras
cd nsh && cargo test   # interface, sem abrir janela, e contraste das cores
```

`scripts/screen.mjs 0 perfil.png --dark` tira a foto de uma aba sem abrir janela.

## Limites

- Muda só o perfil ativo. Botões, taxa de envio, velocidade da luz e ligar ou desligar níveis aparecem, mas não são alterados.
- O DPI é estimado pela escala dos códigos de fábrica; não foi medido.
- Só este modelo. Outros da mesma família têm endereços parecidos, e o Aymur não os abre.

Sem vínculo com a fabricante. Fonte: Commissioner, licença OFL (`nsh/assets/fonts/OFL.txt`).
