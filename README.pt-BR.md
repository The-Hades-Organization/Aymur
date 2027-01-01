<p align="center">
  <img src="assets/banner.svg" alt="Aymur: ajuste seu Redragon Griffin no Linux. Projeto independente. DPI, cor e luz do M602-RGB, com backup." width="100%">
</p>

# Aymur

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust 1.97+](https://img.shields.io/badge/rust-1.97%2B-orange.svg)
![Linux](https://img.shields.io/badge/platform-Linux-informational.svg)

[English](README.md) · **Português (Brasil)**

O Aymur ajusta o DPI e a luz RGB do mouse gamer Redragon M602 Griffin (M602-RGB, USB `04d9:fc38`) no Linux. É um aplicativo de computador não oficial, em Rust: salva um backup antes de cada mudança e relê o mouse inteiro depois dela.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/screenshot-dark.png">
    <img src="assets/screenshot-light.png" alt="A tela principal: um desenho do mouse, os cinco níveis de DPI do perfil ativo e uma régua para escolher o DPI." width="800">
  </picture>
</p>

## É o seu mouse?

```sh
lsusb -d 04d9:fc38
```

Se sair uma linha, o ID USB é o que o Aymur abre. Antes de gravar, ele também confere se entende a memória inteira do mouse, e se recusa a gravar se não entender. Outras ferramentas listam esse ID como M607.

## O que faz

| | |
|---|---|
| DPI | cada um dos cinco níveis do perfil ativo, de 100 a 4300, e 7200 |
| Luz | cor, brilho e modo: fixo, respirando, arco-íris, onda ou desligado |
| Backup | salvo antes de cada mudança; compare com o mouse ou restaure quando quiser |
| Perfis | os cinco lado a lado, com botões e taxa de envio (só leitura) |
| Idioma | português do Brasil ou inglês, trocado no alto da janela |

Os ajustes ficam no mouse: valem em qualquer computador, sem o Aymur aberto.

## Instalar

Baixe o `aymur-<versão>-x86_64-linux.tar.gz` da [última versão](https://github.com/The-Hades-Organization/Aymur/releases/latest). Precisa de um computador Intel ou AMD de 64 bits, glibc 2.39 e GTK 4.14 ou mais novos: Ubuntu 24.04, Debian 13 ou um sistema mais recente (`libgtk-4-1` no Debian e no Ubuntu, `gtk4` no Arch e no Fedora).

```sh
tar -xzf aymur-*-x86_64-linux.tar.gz
cd aymur-*-x86_64-linux
scripts/install.sh                # instala para o seu usuário; sem sudo
sudo scripts/install-access.sh    # uma vez: abre o mouse sem sudo. Depois, reconecte o mouse
```

Depois é só `aymur`, em qualquer pasta, ou o Aymur no menu de aplicativos. O instalador põe o programa em `~/.local/bin` e, se essa pasta não estiver no `PATH`, a acrescenta à configuração do seu shell (fish, zsh ou bash). `scripts/install.sh --remove` desfaz a instalação e mantém os backups.

Com a regra de acesso, qualquer programa da sua sessão também pode configurar o mouse.

Para conhecer sem um mouse: `AYMUR_SAMPLE=1 aymur`. O Aymur começa no idioma do sistema; `AYMUR_LANG=pt-BR` ou `AYMUR_LANG=en` escolhe um só para aquela vez.

### A partir do código

Precisa do [rustup](https://rustup.rs), que traz a versão do Rust usada no projeto, e do GTK 4.14 ou mais novo com os arquivos de desenvolvimento (`libgtk-4-dev` e `libudev-dev` no Debian e no Ubuntu, `gtk4` no Arch).

```sh
git clone https://github.com/The-Hades-Organization/Aymur
cd Aymur
scripts/install.sh                # compila e instala; rode de novo para atualizar
sudo scripts/install-access.sh    # uma vez, como acima
```

## Como grava

1. Lê o mouse inteiro e só continua se reconhecer tudo.
2. Salva um backup do estado atual.
3. Grava só o que foi pedido, sempre com o mesmo valor nos dois eixos.
4. Lê tudo de novo e avisa se algo além do pedido mudou.
5. Depois de reconectar o cabo, compara para provar que ficou salvo.

Fechar a janela ou apertar Ctrl+C no meio espera a gravação terminar. `kill -9` e falta de energia, não.

Os backups ficam em `~/m602-dpi-backups`.

## Limites

- Grava na memória do mouse por um caminho não oficial. Há risco de mau funcionamento, e a fabricante pode recusar a garantia. Use por sua conta.
- Muda só o perfil ativo. Botões, taxa de envio, velocidade da luz e ligar ou desligar níveis aparecem, mas não são alterados.
- O DPI é estimado pela escala dos códigos de fábrica; não foi medido.
- Só este modelo. Outros da mesma família têm endereços parecidos, e o Aymur não os abre.

## Onde está cada coisa

| Pasta | O que é |
|---|---|
| `crates/aymur-core` | protocolo, regras de gravação, backups e escolhas da tela. Sem interface |
| `nsh` | o aplicativo, com [Native Shell](https://nsh.dev). Tem o próprio `Cargo.lock` |
| `nsh/theme.json` | todas as cores, claro e escuro |
| [`docs/PROTOCOL.md`](docs/PROTOCOL.md) | o protocolo HID do mouse, em inglês, separado em medido e suposto |

Como rodar os testes e mandar uma mudança está no [CONTRIBUTING.md](CONTRIBUTING.md#contribuindo-com-o-aymur). O que mudou está no [CHANGELOG.md](CHANGELOG.md), em inglês.

## O nome

Nos mitos de Ugarit, na Síria antiga, o deus artesão Kothar faz duas clavas para Baal e dá nome a cada uma. Aymur é a que vence o mar.

## Créditos e licença

O protocolo foi entendido com a ajuda do [mouse_m908](https://github.com/dokutan/mouse_m908) (GPL-3.0), de capturas USB publicadas na [issue 25](https://github.com/dokutan/mouse_m908/issues/25) dele e de leituras no próprio mouse. Nenhum código dele foi incluído.

Projeto independente, sem vínculo, patrocínio ou aprovação da Redragon. Redragon e Griffin são citados só para indicar compatibilidade; as marcas são de seus donos.

Código sob a licença [MIT](LICENSE). Fontes: Commissioner, no app (`nsh/assets/fonts/OFL.txt`), e Marcellus SC, no nome do banner, ambas com licença OFL.
