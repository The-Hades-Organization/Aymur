# Contributing to Aymur

**English** · [Português (Brasil)](#contribuindo-com-o-aymur)

Issues and pull requests are welcome in English or Brazilian Portuguese.

## Before you start

- For a bug, open an issue with what you did, what you got and what you expected. Add the distribution and the output of `lsusb -d 04d9:fc38`.
- For a new feature, or support for another mouse, open an issue first so we can agree on the design before you write code.
- Report security problems as [SECURITY.md](SECURITY.md) says. Never describe one in a public issue.

## Development

`rust-toolchain.toml` pins the Rust version. The app also needs GTK 4.14 or newer with its development files: `libgtk-4-dev` and `libudev-dev` on Debian and Ubuntu. The commands CI runs:

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cd nsh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

No test opens a window or a real mouse. To run the app without a mouse, set `AYMUR_SAMPLE=1`.

## Rules for writing to the mouse

- A new kind of write starts with a test against the sample mouse, and goes through the same steps as the others: read everything, back up, write, read everything again.
- Never write an address that the app does not understand.
- In [docs/PROTOCOL.md](docs/PROTOCOL.md), keep what was measured on a real mouse apart from what is assumed.
- Do not copy code from `mouse_m908`: it is GPL-3.0, and Aymur is MIT.
- Test data is fictitious. Do not commit captures or backups of a real mouse.

## Pull requests

- Keep each pull request to one change, with tests for the behavior it adds or fixes.
- Update both READMEs (`README.md` and `README.pt-BR.md`) when you change something they describe, and add a line to `CHANGELOG.md` under `Unreleased`.
- Write code, comments and tests in English. Every text of the screens comes in English and Brazilian Portuguese, side by side: `words!("Level {n}", "Nível {n}")`.
- Every color is a name in `nsh/theme.json`, and the main ones are those of the banner. A test checks both.
- A release is a `v*` tag with the version of `nsh/Cargo.toml` and its section in `CHANGELOG.md`.
- Commit messages follow `<type>: <description>`, with `type` one of `feat`, `fix`, `refactor`, `test`, `docs`, `chore` or `ci`.

By contributing you agree that your contribution is licensed under the MIT license (see [LICENSE](LICENSE)).

---

# Contribuindo com o Aymur

Issues e pull requests são bem-vindos em português ou inglês.

- **Bug:** abra uma issue com o que você fez, o que saiu e o que era esperado. Inclua a distribuição e a saída de `lsusb -d 04d9:fc38`.
- **Funcionalidade nova ou outro mouse:** abra uma issue antes, para combinarmos o desenho antes do código.
- **Segurança:** como o [SECURITY.md](SECURITY.md#política-de-segurança) diz. Nunca descreva o problema numa issue pública.
- **Desenvolvimento:** o `rust-toolchain.toml` fixa a versão do Rust. O app precisa do GTK 4.14 ou mais novo, com os arquivos de desenvolvimento. Os comandos que a CI roda estão na seção em inglês acima. Nenhum teste abre janela nem mouse real; para rodar o app sem mouse, use `AYMUR_SAMPLE=1`.
- **Gravação no mouse:** todo tipo novo de gravação começa por um teste com o mouse de exemplo e segue os mesmos passos: ler tudo, salvar backup, gravar, reler tudo. Nunca grave um endereço que o app não entende. No `docs/PROTOCOL.md`, separe o medido do suposto. Não copie código do `mouse_m908`, que é GPL-3.0. Não envie capturas nem backups de um mouse real.
- **Pull request:** uma mudança por PR, com testes. Atualize os dois READMEs quando mexer no que eles descrevem e acrescente uma linha ao `CHANGELOG.md` em `Unreleased`. Código, comentários e testes são em inglês; os textos da tela vêm em inglês e português, lado a lado: `words!("Level {n}", "Nível {n}")`.

Ao contribuir, você concorda que a sua contribuição sai sob a licença MIT (veja [LICENSE](LICENSE)).
