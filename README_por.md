<!-- =============================================================================
EH3D-TOOL-MANAGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-TOOL-MANAGER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-TOOL-MANAGER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### O armazém de ferramentas da EH3D Fabrication Suite: ferramentas, desgaste, avanços e velocidades

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-FFB020.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que funciona hoje:** uma biblioteca Rust e um programa de linha de comandos (`eh3d-tools`) com 353 testes que correm num computador: guarda as ferramentas com a sua geometria e desgaste, armazena-as em JSON ou CSV e calcula avanços e velocidades de partida por material. Uma janela (`eh3d-tools-gui`, compilada com a funcionalidade `gui`) está escrita e a sua lógica está testada, mas não foi vista num ecrã; nada foi experimentado numa máquina e nada foi verificado com uma coleção de ficheiros reais.

---

> **Estado de segurança:** este programa não controla nenhuma máquina e não é um sistema de segurança. O que produz deve ser verificado por uma pessoa antes de se executar algo numa máquina; nada disto correu em hardware real.


## 📋 Num relance

| | |
|---|---|
| Versão | `0.2.1` |
| Maturidade | Estrutura inicial |
| Testes | 353 |
| Tecnologias | Rust |
| Em hardware real | Não experimentado: nada disto correu numa máquina |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura](#-estrutura-do-repositório) · [Relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Núcleo | 🟡 | guarda as ferramentas com a sua geometria e desgaste, armazena-as em JSON ou CSV e calcula avanços e velocidades de partida por material; testado num computador com entradas normais e danificadas, não com uma coleção de ficheiros reais. |
| Linha de comandos | 🟡 | `eh3d-tools` executa as mesmas funções da biblioteca e imprime o resultado; cada erro volta como mensagem e código de saída diferente de zero. |
| Testes | 🟡 | 353 testes passam (`cargo test` + `cargo test --features common-machining`), com casos normais, casos-limite e entradas danificadas, e um turno simulado de trabalhos (relatórios que não são números, ferramentas que já não existem, gravações que falham, um ficheiro do armazém cortado a meio) com a sua recuperação. |
| Segurança | 🟡 | Rust seguro e simples (`forbid(unsafe_code)`): nada entra em pânico com os ficheiros recebidos e um valor mau é um erro com o seu motivo; sem revisão independente. |
| Janela | 🟠 | Escrita (egui, `--features gui`, programa `eh3d-tools-gui`): uma tabela das ferramentas que se adicionam, alteram e removem com as verificações da linha de comandos, filtros e pesquisa, importação e exportação de CSV com os erros da biblioteca e uma calculadora de avanços e velocidades que mostra as suas fórmulas e condições; a sua lógica está testada, mas ainda não foi vista num ecrã. |
| Hardware real | 🔴 | Não experimentado: nada disto foi executado numa máquina. |
| Documentação | 🟡 | README em oito idiomas, o registo de alterações e as duas imagens desenhadas a partir de `docs/`. |

## 🎯 Visão geral

* **O armazém** (`src/model.rs`): brocas, fresas, fresas em V, gravadores, lasers e bicos com diâmetro, lâminas, comprimento, ângulo de ponta e haste; cada valor é verificado e um nome repetido é recusado; cada ferramenta recebe o seu número. Um contador de desgaste ou um número de arestas que não seja inteiro é recusado com o nome do campo, nos ficheiros e na linha de comandos.
* **O desgaste** (`src/model.rs`): horas, metros e furos somam-se após cada trabalho; com um limite de horas ou furos, uma ferramenta está boa, para trocar em breve (a partir de 90 %) ou para trocar, e `wear` lista as piores primeiro.
* **Armazenamento e avanços e velocidades** (`src/store.rs`, `src/csv.rs`, `src/calc.rs`): o armazém como documento JSON ou tabela CSV para uma folha de cálculo, lido com cuidado e com a linha indicada em cada erro; velocidade de corte e avanço por dente para FR4, alumínio, acrílico, madeira e latão, limitados pelo fuso.
* **A janela** (`src/window.rs`, `src/gui.rs`; `--features gui`, programa `eh3d-tools-gui`): uma tabela das ferramentas com um formulário para as adicionar, alterar e remover com as mesmas verificações da linha de comandos (o número de uma ferramenta removida não volta a ser dado), filtros e pesquisa, a utilização de uma ferramenta somada aos seus contadores, importação e exportação de CSV com os erros da biblioteca e uma calculadora que mostra a fórmula e as condições de cada número; os números com que trabalha (velocidades de corte, avanços por dente, fatores) estão em `tools.cfg` e podem ser alterados na janela. O estado, as ações, as definições e as palavras são código simples com testes; o desenho é fino. Escrita, ainda não vista num ecrã.

## 🧩 Papel no EH3D

EH3D-TOOL-MANAGER é um programa da EH3D Fabrication Suite. Funciona como biblioteca, como linha de comandos e, compilado com a funcionalidade `gui`, como janela (`eh3d-tools-gui`) com o aspeto que os outros programas da suíte partilham. Lê e escreve ficheiros simples, por isso pode ser usado sozinho ou entre os outros programas.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-TOOL-MANAGER: quem o usa, o que contém e de que depende" width="100%">
</p>


Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🖼️ Capturas de ecrã

<p align="center">
  <img src="images/screens/tool-manager-01-tools.png" alt="O separador Ferramentas com o armazém de exemplo" width="100%">
</p>

<p align="center"><em>O separador Ferramentas com o armazém de exemplo: nove ferramentas com o seu tipo, medida, horas, furos e desgaste, e o formulário para adicionar uma nova.</em></p>

<p align="center">
  <img src="images/screens/tool-manager-02-calc.png" alt="O separador Avanços e velocidades com uma broca do armazém de exemplo" width="100%">
</p>

<p align="center"><em>O separador Avanços e velocidades aberto com `--tab calc`: a velocidade, o avanço, a penetração e a profundidade de passagem para uma broca de 0,8 mm em FR4, com a fórmula de cada número e a nota de que o fuso limita a velocidade.</em></p>

## ✨ Funcionalidades

* **Biblioteca e linha de comandos:** cada comando de `eh3d-tools` é uma função da biblioteca, por isso outro programa da suíte pode chamá-la sem lançar um processo.
* **Testes com entradas danificadas:** os testes também dão ficheiros vazios, lixo, números enormes e ficheiros cortados, e nenhum pode entrar em pânico.
* **Sem adivinhar:** um valor sem sentido é um erro que diz qual e porquê, nunca um resultado que apenas parece certo.
* **Limite de tamanho e escrita atómica dos ficheiros:** o ficheiro de ferramentas e a tabela CSV só são lidos se não forem maiores do que `max_file_mib` de `tools.cfg` (16 MiB por predefinição, de 1 a 1024), na linha de comandos e na janela; um ficheiro maior é recusado com o código `file_too_large` e o seu nome, um que não se consegue ler com `file_unreadable` e um que não é texto com `file_not_text`, e não se carrega nada. O ficheiro de ferramentas e a tabela CSV são escritos num ficheiro temporário junto ao verdadeiro e renomeados por cima, de modo que um corte ou um disco cheio deixam o ficheiro anterior inteiro (`file_unwritable` e o temporário é removido se falhar); a exportação CSV continua a nunca substituir um ficheiro sem a pessoa o dizer.
* **Uma alteração de cada vez:** um comando que altera um inventário e a gravação da janela mantêm um bloqueio desde antes de ler o ficheiro até o terem escrito, para que dois programas no mesmo inventário não percam nenhuma alteração; outro espera até `lock_wait_s` de `tools.cfg` (5 segundos por omissão, de 0 a 60) e depois é recusado com o código `file_locked`. O sistema liberta o bloqueio seja como for que o programa termine, pelo que não fica nenhum para trás (o ficheiro vazio `FILE.json.lock` permanece junto do inventário). A janela recusa, com `file_changed`, gravar por cima de um inventário que outro programa alterou depois de lido.
* **Sem código unsafe:** `#![forbid(unsafe_code)]` na biblioteca e no programa.
* **Um armazém que aguenta:** o número de uma ferramenta retirada nunca volta a ser dado (o armazém guarda `next_id`), um id que não é um número inteiro diz-se como tal, o CSV recusa texto depois de umas aspas de fecho, um texto que começa como uma fórmula (`=`, `+`, `-`, `@`) escreve-se como texto para que a folha de cálculo não o execute, o material tem um limite, `--holes` é um número inteiro, uma opção desconhecida é um erro e `calc` diz que o resultado de uma fresa em V ou de um gravador é só um ponto de partida.
* **A largura do corte de uma fresa em V:** `eh3d-tools vbit --depth MM [--angle GRAUS] [--flat MM]` calcula `2 x profundidade x tan(ângulo / 2) + ponta plana` (uma fresa de 60 graus a 0,5 mm dá 0,5774 mm mais a ponta plana de 0,1 mm = 0,6774 mm); o ângulo vai de 10 a 170 graus, a profundidade de 0 a 100 mm e a ponta plana de 0 a 5 mm, e o que não for indicado é o valor de `tools.cfg`. `calc --depth MM` usa essa largura como o diâmetro com que uma fresa em V ou um gravador trabalha nos avanços e velocidades, e a calculadora da janela tem um campo para a profundidade, mostra a largura do corte e a fórmula com os seus números; sem profundidade os números são os de sempre.
* **Repor a ficha anterior:** `eh3d-tools restore FICHEIRO.json` substitui o ficheiro por `FICHEIRO.json.bak` (a ficha que a última gravação guardou) depois de verificar que a cópia se lê, mantém o ficheiro substituído como `FICHEIRO.json.damaged` e avisa que o que foi gravado depois dessa cópia não está nela; a janela tem um botão "Restaurar cópia" para o mesmo. Nada é reposto por si só. A cópia anterior a essa fica como `FICHEIRO.json.bak.1`, e se a cópia não puder ser escrita nada é guardado.
* **Listar, uma ferramenta por inteiro, substituir, retirar e as somas:** `eh3d-tools list FICHEIRO.json [--kind TIPO] [--worn] [--sort id|name|wear]` mostra só um tipo ou só as ferramentas gastas, por número, por nome ou as mais gastas primeiro (e diz `no tool matches` quando nenhuma serve); `show FICHEIRO.json ID` imprime todos os valores de uma ferramenta e o que falta até cada limite; `replace FICHEIRO.json ID` coloca uma ferramenta nova no lugar de uma gasta (os contadores voltam a zero, o resto fica e o armazém anterior é guardado como `.bak`); `remove FICHEIRO.json ID` retira uma ferramenta (o seu número não volta a ser dado); `stats FICHEIRO.json` soma por tipo as ferramentas, horas, metros, furos e ferramentas a substituir. Cada uma é uma função da biblioteca (`Crib::select`, `Tool::remaining`, `Crib::replace_tool`, `Crib::summary`).
* **Folhas de máscara, uma verificação do armazém e um perfil de corte:** `add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]` guarda uma folha junto das ferramentas (o seu material, a sua espessura, quanto cada abertura é reduzida de cada lado, o kerf do feixe e o rácio de aspeto e o rácio de área mínimos de uma abertura, 0 para sem limite); `list-sheets`, `remove-sheet`, `export-sheets-csv` e `import-sheets-csv` tratam delas. A tabela das ferramentas mantém as suas colunas e não leva folhas, pelo que um programa que a lê lê-a como antes; as folhas têm uma tabela própria cujo `kind` é sempre `sheet`, e um armazém com folhas é escrito no formato 2, que um programa que só conhece o formato 1 recusa em vez de perder as folhas. `check FILE.json [--needs TABLE.csv]` verifica que cada ferramenta (por nome e diâmetro) e cada folha (por nome e espessura) de que um trabalho precisa, escrito como uma tabela com as colunas `name,kind,size_mm`, está no armazém e que o armazém é coerente consigo mesmo, e termina com o código de saída 1 quando não é superado ou um ficheiro não se consegue ler, e com 2 para um erro no que foi pedido. `max_csv_rows` e `check_tolerance_mm` de `tools.cfg` limitam as tabelas e os tamanhos, e uma linha errada é indicada pelo seu número. `profile FILE.json ID MATERIAL_ID`, numa compilação com `--features common-machining`, lê o ponto de partida de uma ferramenta num material a partir da base de dados de maquinação do EH3D-COMMON e diz primeiro que os valores não foram experimentados numa máquina. Uma tabela de necessidades sem nenhuma linha não pode passar: `check` escreve `CHECK=INCONCLUSIVE` e termina com 1; `inconclusive_exit_zero = yes` em `tools.cfg` termina-o com 0, e a saída continua a dizê-lo.
* A janela tem uma página para o perfil 2D da ferramenta selecionada (escrito como pontos de raio e altura, ou a forma do seu tipo, desenhado à medida que se escreve), outra para as folhas de estêncil e outra para a verificação do armazém; o comando `outline FILE.json ID` mostra, escreve (`--points`, `--default`) ou retira (`--clear`) o mesmo perfil. Um perfil é um desenho que alguém escreveu ou a forma de um tipo de ferramenta, não uma medida da ferramenta, e ninguém viu estas páginas num ecrã.
* **Tabelas de outros programas e vida de uma ferramenta:** `export-tools` e `import-tools` escrevem e leem a tabela de ferramentas do LinuxCNC (`linuxcnc`), a lista de ferramentas de um ficheiro de furação Excellon (`excellon`) e `phoenix-cnc-tools.txt` (`phoenix`); a importação acrescenta ferramentas e nunca substitui nenhuma, o que o ficheiro não diz fica anotado como presumido e nada é marcado como verificado. `catalog-export` e `catalog-import` partilham ferramentas com o catálogo comum da suite (`eh3d-tools` do EH3D-COMMON), que começa vazio. Uma ferramenta pode ter um limite de horas, furos e metros e o seu próprio aviso (50 a 99 % de um limite, 90 de origem), com `add` ou `limits`, e `replace --note` guarda o que diziam os contadores. Os motivos de uma linha deixada de fora e `help exchange` e `help life` existem nas oito línguas. Verificado apenas com testes: nenhuma tabela foi carregada no LinuxCNC nem numa furadora.
* **O perfil 2D de uma ferramenta** (`src/outline.rs`): o meio contorno da ponta de corte, da ponta para cima, é guardado no armazém sob a chave `profile_2d` da ferramenta (uma lista de pares `[radius_mm, z_mm]`) e um programa que não o conhece mantém-no como estava. `default_for` dá a forma que se diz ter um tipo de ferramenta (uma broca com a ponta de 118 graus, uma fresa plana, uma fresa em V com o seu ângulo); um perfil que não encaixa na ferramenta, que desce ou que tem mais de 64 pontos é recusado. É a forma do tipo e não uma medida da ferramenta.

## 🔒 Segurança e proteção

| Ameaça | Defesa |
|---|---|
| Um ficheiro danificado, cortado ou vazio | sem pânico: os testes cortam uma entrada válida em cada posição e dão lixo |
| Um número sem sentido (negativo, não finito, absurdamente grande) | recusado com um erro que nomeia o valor; nada é arredondado para algo plausível |
| Uso inseguro de memória | Rust seguro e simples com `forbid(unsafe_code)` |

**O que não é defendido:** um resultado produzido sem erros não é um resultado verificado. Nada aqui conhece os limites de uma máquina e o programa não teve revisão independente. Comunique uma vulnerabilidade em privado (ver [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

A biblioteca é `eh3d_tool_manager` (`use eh3d_tool_manager::...`); a linha de comandos é `eh3d-tools`. Os comandos são estes; cada um imprime o resultado na saída padrão e comunica um erro na saída de erros com um código de saída diferente de zero. Nada passa pela rede, a não ser que se peça o modo servidor (ver Configuração).

```text
eh3d-tools init FILE.json
eh3d-tools add FILE.json NAME KIND DIAMETER_MM [--flutes N] [--angle DEG] [--max-hours H] [--max-holes N] [--max-meters M] [--warn PERCENT]
eh3d-tools list FILE.json [--kind KIND] [--worn] [--sort id|name|wear]
eh3d-tools show FILE.json ID
eh3d-tools use FILE.json ID [--hours H] [--meters M] [--holes N]
eh3d-tools replace FILE.json ID [--note TEXT]
eh3d-tools remove FILE.json ID
eh3d-tools wear FILE.json
eh3d-tools stats FILE.json
eh3d-tools export-csv FILE.json
eh3d-tools import-csv FILE.json TABLE.csv
eh3d-tools limits FILE.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn PERCENT]
eh3d-tools export-tools FILE.json FORMAT [--units mm|in] [--out NEWFILE]
eh3d-tools import-tools FILE.json FORMAT TABLE [--kind KIND] [--angle DEG] [--units mm|in]
eh3d-tools catalog-export FILE.json CATALOG.json
eh3d-tools catalog-import FILE.json CATALOG.json
eh3d-tools help exchange|life
eh3d-tools add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]
eh3d-tools list-sheets FILE.json
eh3d-tools remove-sheet FILE.json ID
eh3d-tools export-sheets-csv FILE.json
eh3d-tools import-sheets-csv FILE.json TABLE.csv
eh3d-tools check FILE.json [--needs TABLE.csv]
eh3d-tools outline FILE.json ID [--points "R Z;R Z;..." | --default | --clear]
eh3d-tools profile FILE.json ID MATERIAL_ID        (a build with --features common-machining; profile --materials lists them)
eh3d-tools restore FILE.json
eh3d-tools calc KIND DIAMETER_MM MATERIAL MAX_RPM [--flutes N] [--angle DEG] [--depth MM]
eh3d-tools vbit --depth MM [--angle DEG] [--flat MM]
eh3d-tools push FILE.json [--name NAME]
eh3d-tools pull FILE.json [--name NAME] [--force]
eh3d-tools history [--name NAME]
eh3d-tools server [status]
KIND: drill, end-mill, v-bit, engraver, laser, nozzle.  MATERIAL: fr4, aluminium, acrylic, wood, brass.
```

## ⚙️ Configuração

O ficheiro de configuração é `tools.cfg`, na pasta do programa (a variável `EH3D_TOOLS_DIR`, ou `%APPDATA%\eh3d-tools` no Windows, ou `~/.config/eh3d-tools` nos outros sistemas), lido pela janela e pelo comando `calc`: o idioma e o tamanho da janela, o ficheiro do armazém, a velocidade do fuso com que a calculadora arranca e cada número com que se calculam os avanços e velocidades (a velocidade de corte e o avanço por dente de cada material, os fatores da penetração e da profundidade de passagem, e `v_bit_angle_deg` e `v_bit_flat_mm`, o ângulo (de 10 a 170 graus, 60 por omissão) e a largura da ponta plana (de 0 a 5 mm, 0,1 por omissão) com que se calcula uma fresa em V) são linhas `chave = valor`, com os limites verificados e uma linha má nomeada no erro. `tools.cfg.example` lista cada chave com o valor por omissão. Para além disso, o que a pessoa escolhe é dado como argumentos da linha de comandos (ver Interfaces) e cada valor por omissão está escrito na ajuda do comando (`eh3d-tools help`). Os limites de um valor são constantes com nome no código, cobertas por testes.

**Modo servidor.** `push` guarda a tabela de ferramentas no servidor EH3D como uma nova revisão de um projeto (`tool-crib` por omissão; `--name` escolhe outro), `pull` lê de volta a última revisão para um ficheiro (um ficheiro diferente é mantido sem `--force`, e a sua cópia antiga fica como `.bak`) e `history` lista as revisões, de modo que a tabela de ferramentas seja a mesma em todos os computadores da oficina. A ligação é o cliente único da suite (`eh3d-serverclient` do EH3D-COMMON) e as suas chaves ficam no ficheiro de definições: `server_address` (`host:port`; vazio significa desligado), `server_token` (só de escrita, nunca é mostrado), `server_machine`, `server_timeout_s` (1 a 120, 15 por omissão), `server_retries` (0 a 5, 2 por omissão), `server_mdns` (`off` por omissão) e `server_max_answer_mib` (1 a 256, 8 por omissão). As recusas do servidor são explicadas pelo seu código no idioma do sistema. `eh3d-tools server status` mostra as definições (o token como `***`) e o que o servidor responde. Não se envia nada sem endereço e o trabalho local nunca depende do servidor.

## 🚀 Início rápido

Precisa de uma cadeia de ferramentas Rust estável (1.95 ou mais recente).

```bash
cargo build --release
cargo test
cargo run --release -- calc drill 0.8 fr4 24000
# a janela (precisa da funcionalidade gui)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-tools-gui
cargo run --release --features gui --bin eh3d-tools-gui -- --shot screen.png --open examples/crib.json   # a picture of the window
```

Para tirar uma captura da janela sem a abrir à mão, execute-o com `--shot FICHEIRO.png` (também `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--tab tools|calc|profile|sheets|check`, `--open FILE`, `--replace`): abre-se com esse tamanho, guarda o PNG, não guarda definições e fecha-se sozinho (código de saída 0 se o ficheiro foi escrito, 1 se não, 2 se os argumentos estiverem errados).

## 🧪 Testes

O conjunto tem 353 testes (`cargo test` + `cargo test --features common-machining`, executados em Windows e Linux no CI). Verificam os casos normais, os casos-limite e as entradas danificadas: ficheiros vazios, lixo e ficheiros cortados nunca provocam pânico. O CI executa ainda `cargo fmt --check`, `cargo clippy` (também com `--features gui`) com avisos como erros e `python -I tools/ci_validate.py`.

## 🏗️ Compilação e publicação

A versão está em `Cargo.toml` e em `eh3d.project.json`; cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilam o programa, `test.bat` / `test.sh` executam os testes e `run.bat` / `run.sh` executam-no com um exemplo. As versões são publicadas no GitHub.

### Transferências

Cada versão traz o programa de linha de comandos e a janela para Windows (64 e 32 bits), Linux (64 bits) e macOS (Apple silicon e Intel), como `<nome>-<versão>-<sistema>.zip` (Windows) ou `.tar.gz` com os dois programas, a licença, o readme, o ícone e `tools.cfg.example`. Os ficheiros são construídos pelo GitHub Actions listados com o seu SHA-256 em `eh3d-release.json` e assinados com a chave da EH3D (o ficheiro `.sig` ao lado de cada um). Para verificar uma transferência, compare o seu hash com o ficheiro `.sha256` ao lado (`sha256sum -c`). Cada versão tem também um ficheiro `SHA256SUMS` com o SHA-256 de todos os seus ficheiros (`sha256sum -c --ignore-missing SHA256SUMS`); as versões publicadas antes de este ficheiro ser acrescentado não o têm.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-TOOL-MANAGER" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-TOOL-MANAGER/
├── src/
│   ├── browse.rs                                a lista de ficheiros da janela que escolhe um ficheiro
│   ├── calc.rs                                  uma parte da lógica
│   ├── check.rs                                 a verificação: as ferramentas e as folhas de um trabalho estão no armazém
│   ├── cli_args.rs                              os argumentos da linha de comandos, lidos com rigor
│   ├── csv.rs                                   uma parte da lógica
│   ├── exchange.rs                              as tabelas de outros programas e o catálogo comum da suite
│   ├── files.rs                                 ficheiros lidos com limite de tamanho, escritos por um temporário
│   ├── gui.rs                                   a janela (egui, com a funcionalidade gui): desenha o estado e transmite o que a pessoa faz
│   ├── gui_main.rs                              a janela como programa à parte, sem consola no Windows
│   ├── lang.rs                                  as palavras da janela nos oito idiomas
│   ├── lib.rs                                   a biblioteca: o que cada comando usa
│   ├── main.rs                                  a linha de comandos
│   ├── model.rs                                 uma parte da lógica
│   ├── outline.rs                               o perfil 2D de uma ferramenta: o seu meio contorno, guardado no armazém
│   ├── pages.rs                                 as páginas do perfil, das folhas e da verificação, sem ecrã
│   ├── profile.rs                               o perfil de corte de uma ferramenta num material (feature common-machining)
│   ├── server.rs                                o modo servidor: o resultado do programa guardado no servidor EH3D como artefacto
│   ├── settings.rs                              as definições de tools.cfg: idioma, tamanho da janela, ficheiro do armazém e os números do cálculo
│   ├── sheet.rs                                 uma folha de máscara: espessura, redução, kerf e rácios
│   ├── shot.rs                                  o modo de captura da janela (--shot): os seus argumentos, lidos e verificados sem ecrã
│   ├── store.rs                                 uma parte da lógica
│   ├── sync.rs                                  o armazém de ferramentas no servidor EH3D: uma revisão do projeto por cada envio
│   └── window.rs                                o estado da janela sem ecrã: o armazém, o formulário, os filtros e a calculadora
├── tests/
│   ├── crib.rs                                  testes da biblioteca e da linha de comandos
│   ├── files.rs                                 testes do limite de tamanho e da escrita atómica dos ficheiros
│   ├── pages.rs                                 testes dessas páginas e do comando outline
│   ├── shot_sample.rs                           testes da caixa de ferramentas de exemplo e da janela de uma captura
│   ├── vbit.rs                                  testes da largura do corte de uma fresa em V: o comando, a profundidade em calc e as definições
│   ├── check.rs                                 testes da verificação, dos seus códigos de saída e dos comandos de folhas
│   ├── fuzz.rs                                  um fuzz com semente fixa dos leitores de tabelas e armazém
│   ├── outline.rs                               testes do perfil 2D: guardado, lido, recusado e hostil
│   ├── profile.rs                               testes do perfil de corte (feature common-machining)
│   ├── sheets.rs                                testes das folhas: modelo, JSON, tabela e limites de leitura
│   ├── cam_tables.rs                            testes das colunas que outros programas leem das duas tabelas
│   ├── exchange.rs                              testes das tabelas de outros programas e do catálogo comum
│   ├── life.rs                                  testes dos limites, do aviso e das substituições
│   ├── reqs.rs                                  testes do registo de requisitos
│   ├── behaviour.rs                             testes da biblioteca no limite exato de cada regra: o corte, o desgaste, a verificação e as folhas
│   ├── more.rs                                  mais testes: os tipos, os limiares de desgaste e o uso registado
│   └── readme.rs                                testes que executam o que o README e os scripts run prometem
├── examples/
│   └── crib.json                                um exemplo para experimentar o programa
├── docs/
│   ├── architecture.json                        dados da imagem de Arquitetura
│   ├── NOT_YET.md                               boas ideias fora desta versão, com o porquê e o quando
│   ├── REQUIREMENTS.md                          o registo de requisitos: estado, evidência e teste de cada um
│   ├── SCOPE.md                                 para que serve, o que não fará e o que nunca decide
│   ├── STATUS.md                                o que existe, o que falta e o que continua em aberto
│   ├── THREAT_MODEL.md                          o modelo de ameaças: o que se protege e em que não se confia
│   ├── structure.json                           dados da imagem de Estrutura
│   └── THIRD_PARTY_NOTICES                      os avisos de terceiros: os crates com que o programa é compilado e as suas licenças
├── tools/                                       verificação da CI e do README e ferramentas de imagens
├── images/                                      banner e as imagens de Arquitetura e Estrutura do repositório
├── .github/                                     fluxos de CI e de publicação, modelos de issues e pull requests
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── Cargo.toml Cargo.lock                        o workspace e as suas dependências fixadas
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── CHANGELOG.md                                 o que mudou em cada versão
├── AGENTS.md                                    as regras para quem altera o repositório
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
└── tools.cfg.example                            todas as definições de tools.cfg com o valor predefinido
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* A janela está escrita e a sua lógica está testada, mas ainda não foi vista num ecrã.
* A janela tem um diálogo para escolher o ficheiro do armazém e a tabela CSV (`src/browse.rs`); a sua lógica é testada sem ecrã e ninguém o viu num ecrã.
* Não foi experimentado numa máquina nem com uma coleção de ficheiros reais e não teve revisão independente.
* O armazém é um ficheiro JSON, não uma base de dados; os avanços e velocidades são pontos de partida de valores típicos e não foram verificados numa máquina; os programas da suíte ainda não leem o armazém.

**A seguir**

* Fazer o DRILLPRO, o ROUTEPRO e os programas CAM lerem o armazém em vez das suas tabelas próprias, e acrescentar o perfil 2D de cada ferramenta.
* Ver a janela num ecrã de cada sistema e ajustar o que se encontrar.
* Experimentá-lo com ficheiros reais e com os outros programas da suíte.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): o contentor de projeto e os tipos partilhados da suíte
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): o programa de furação
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): o programa de fresagem de contorno
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): a fresagem de isolamento do cobre
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): a gravação e corte a laser
* [EH3D-PHOENIX-PNP](https://github.com/JuanenRac/EH3D-PHOENIX-PNP): a montagem pick and place
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): o centro que encontra e arranca os programas da suíte

## 📚 Documentação

* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Modelo de ameaças](docs/THREAT_MODEL.md): o que o programa protege, em que não confia e o que fica em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.
* [Dados de arquitetura e estrutura](docs/architecture.json): os dados a partir dos quais as duas imagens são desenhadas.
* [Avisos de terceiros](docs/THIRD_PARTY_NOTICES): os crates com que o programa é compilado, as suas licenças e os seus avisos de direitos de autor.

## 🤝 Contribuir e comunidade

* Antes de um pull request execute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tudo tem de passar. Veja [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` por `tools/make_architecture.py` e `tools/make_structure.py`.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatos: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
