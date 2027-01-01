<p align="center">
  <img src="assets/banner.svg" alt="Aymur: ajuste seu Redragon Griffin no Linux. Projeto independente. DPI, cor e luz do M602-RGB, com backup." width="100%">
</p>

# Aymur

Aplicativo independente que ajusta o mouse Redragon Griffin (M602-RGB, USB `04d9:fc38`) no Linux: DPI, cor, brilho e modo da luz, com backup e restauração. Feito em Rust, em português.

O nome é o de uma das duas clavas que Kothar, o artesão divino de Ugarit, faz e batiza para Baal: a que vence o mar. É uma ferramenta ajustada para quem a usa.

## Instalar

Precisa de Rust 1.97 ou mais novo e do GTK 4 com os arquivos de desenvolvimento. Só Linux.

```sh
scripts/install.sh                # compila e instala; rode de novo para atualizar
sudo scripts/install-access.sh    # uma vez: abre o mouse sem sudo. Depois, reconecte o mouse
```

Depois é só `aymur`, em qualquer pasta, ou o Aymur no menu de aplicativos. O instalador põe o programa em `~/.local/bin` e, se essa pasta não estiver no `PATH`, a acrescenta à configuração do seu shell (fish, zsh ou bash). `scripts/install.sh --remove` desfaz a instalação e mantém os backups.

Com a regra de acesso, qualquer programa da sua sessão também pode configurar o mouse.

Para conhecer sem mexer no mouse: `AYMUR_SAMPLE=1 aymur`. Direto do código, sem instalar:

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

- Grava na memória do mouse por um caminho não oficial. Há risco de mau funcionamento, e a fabricante pode recusar a garantia. Use por sua conta.
- Muda só o perfil ativo. Botões, taxa de envio, velocidade da luz e ligar ou desligar níveis aparecem, mas não são alterados.
- O DPI é estimado pela escala dos códigos de fábrica; não foi medido.
- Só este modelo. Outros da mesma família têm endereços parecidos, e o Aymur não os abre.

## Créditos e licença

O protocolo foi entendido com a ajuda do [mouse_m908](https://github.com/dokutan/mouse_m908) (GPL-3.0), de capturas USB publicadas na [issue 25](https://github.com/dokutan/mouse_m908/issues/25) dele e de leituras no próprio mouse. Nenhum código dele foi incluído.

Projeto independente, sem vínculo, patrocínio ou aprovação da Redragon. Redragon e Griffin são citados só para indicar compatibilidade; as marcas são de seus donos.

Código sob a licença [MIT](LICENSE). Fontes: Commissioner, no app (`nsh/assets/fonts/OFL.txt`), e Marcellus SC, no nome do banner, ambas com licença OFL.
