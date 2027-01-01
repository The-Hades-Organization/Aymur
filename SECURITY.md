# Security policy

**English** · [Português (Brasil)](#política-de-segurança)

Aymur writes to the memory of a mouse, and its access rule lets your session open that mouse without sudo. A bug that lets someone else use either is a security issue.

## Reporting a vulnerability

Report it privately: **Security → Report a vulnerability** on this repository ([direct link](https://github.com/The-Hades-Organization/Aymur/security/advisories/new)). If that form does not open for you, open an [issue](https://github.com/The-Hades-Organization/Aymur/issues/new) that says only that you have a security report, with no detail at all. We open a private draft advisory and invite you to it.

Do not describe the problem in a public issue, pull request or discussion. Include the version (`aymur --version`) or commit you used, the steps that reproduce the problem, what happened and what you expected.

What to expect:

- **Acknowledgement** within 7 days.
- **Assessment** (accepted, declined with a reason, or more information needed) within 14 days of the acknowledgement.
- **Fix and advisory**: we agree a fix and a date with you, aim for 90 days from the report, and credit you unless you prefer not to be named. Please keep the report private until then.

Fixes go to the `main` branch and come out in a new release. Only the latest release receives them.

## What is in scope

- The access rule (`scripts/install-access.sh`) giving access to another device, or to someone outside the local session.
- A backup file that makes Aymur write to the mouse something it should have refused, or write a file outside the backup folder.
- The installer writing where it should not.

## What is not in scope

- Another program in your session setting up the mouse: the access rule allows that, and the README says so.
- A malfunction of the mouse without a security effect: open a normal issue.
- Findings that need root or access to your own account.

---

# Política de segurança

O Aymur grava na memória de um mouse, e a regra de acesso dele deixa a sua sessão abrir esse mouse sem sudo. Um bug que deixa outra pessoa usar uma dessas coisas é um problema de segurança.

## Reportando uma vulnerabilidade

Reporte de forma privada: **Security → Report a vulnerability** neste repositório ([link direto](https://github.com/The-Hades-Organization/Aymur/security/advisories/new)). Se esse formulário não abrir para você, abra uma [issue](https://github.com/The-Hades-Organization/Aymur/issues/new) dizendo só que tem um relato de segurança, sem nenhum detalhe. Abrimos um rascunho privado de advisory e convidamos você.

Não descreva o problema em issue, pull request ou discussão pública. Inclua a versão (`aymur --version`) ou o commit usado, os passos que reproduzem o problema, o que aconteceu e o que era esperado.

O que esperar:

- **Confirmação de recebimento** em até 7 dias.
- **Avaliação** (aceito, recusado com motivo ou pedido de mais informação) em até 14 dias após a confirmação.
- **Correção e aviso**: combinamos a correção e a data com você, buscamos resolver em até 90 dias do reporte e damos o crédito a você, salvo se preferir não ser citado. Mantenha o reporte privado até lá.

As correções entram no branch `main` e saem em uma versão nova. Só a última versão as recebe.

## O que está no escopo

- A regra de acesso (`scripts/install-access.sh`) liberar outro dispositivo, ou alguém fora da sessão local.
- Um arquivo de backup que faz o Aymur gravar no mouse algo que devia recusar, ou gravar arquivo fora da pasta de backups.
- O instalador gravar onde não devia.

## O que fica fora do escopo

- Outro programa da sua sessão configurar o mouse: a regra de acesso permite isso, e o README avisa.
- Mau funcionamento do mouse sem efeito de segurança: abra uma issue comum.
- Achados que exigem root ou acesso à sua própria conta.
