<!-- =============================================================================
EH3D-TOOL-MANAGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-TOOL-MANAGER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-TOOL-MANAGER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D Fabrication Suite の工具庫：工具、摩耗、送りと回転数

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-FFB020.svg" alt="Maturity">
</p>

---

**正直さの確認 - 現在実際に動くもの：** Rust ライブラリとコマンドライン プログラム（`eh3d-tools`）で、コンピューター上で実行される 353 件のテストがあります：工具の形状と摩耗を管理し、JSON または CSV で保存し、材料別の初期送りと回転数を計算します。ウィンドウ（`eh3d-tools-gui`、`gui` 機能でビルド）は書かれ、そのロジックはテスト済みですが、画面での確認はしていません。機械では何も試しておらず、実際のファイルの集まりでも確認していません。

---

> **安全とセキュリティの状況：** このプログラムは機械を制御せず、安全システムでもありません。出力は、機械で何かを実行する前に人が確認する必要があります。ここにあるものは実機で動かしたことがありません。


## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.2.1` |
| 成熟度 | 足場 |
| テスト | 353 |
| 技術スタック | Rust |
| 実機での動作 | 未試験：ここにあるものは機械で動かしたことがありません |

**移動先：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [構成](#-リポジトリの構成) · [関連](#-関連プロジェクト)

## 🚦 プロジェクトの状況

各行はこのリポジトリの一部分で、信号は今日どこまで進んでいるかを示します。計画ではなく、リポジトリが示せるもの（テスト、ビルド、実行）に基づいて書かれています。

🟢 完了・検証済み · 🟡 動作する（既知の制限あり） · 🟠 一部のみ、または未検証 · 🔴 未実装または動作しない

| 領域 | 状態 | ここでの意味 |
|---|---|---|
| コア | 🟡 | 工具の形状と摩耗を管理し、JSON または CSV で保存し、材料別の初期送りと回転数を計算します。コンピューター上で通常入力と破損入力でテスト済み。実際のファイルの集まりでは未確認。 |
| コマンドライン | 🟡 | `eh3d-tools` はライブラリと同じ関数を実行して結果を表示します。エラーはメッセージと 0 以外の終了コードで返ります。 |
| テスト | 🟡 | 353 件のテストが通ります（`cargo test` + `cargo test --features common-machining`）。通常ケース、境界ケース、破損入力に加え、数値でない報告、存在しない工具、失敗する保存、途中で切れた工具庫ファイルを含む模擬シフトとその復旧を含みます。 |
| セキュリティ | 🟡 | 安全な Rust のみ（`forbid(unsafe_code)`）。受け取ったファイルでパニックせず、不正な値は理由付きのエラーになります。独立したレビューはありません。 |
| ウィンドウ | 🟠 | 作成済み（egui、`--features gui`、プログラム `eh3d-tools-gui`）：コマンドラインと同じ検証で工具を追加・変更・削除できる表、フィルターと検索、ライブラリのエラーを返す CSV の読み込みと書き出し、計算式と条件を示す送り・回転数の計算機。ロジックはテスト済みですが、まだ画面での確認はしていません。 |
| 実機 | 🔴 | 未試験：ここにあるものは機械で実行したことがありません。 |
| ドキュメント | 🟡 | 8 言語の README、変更履歴、`docs/` から描いた 2 枚の図。 |

## 🎯 概要

* **工具庫**（`src/model.rs`）：ドリル、エンドミル、V ビット、エングレーバー、レーザー、ノズルを直径・刃数・長さ・先端角・シャンクとともに管理し、各値を検査して重複名を拒否し、各工具に番号を付けます。摩耗カウンターや刃数が整数でない場合は、フィールド名付きで拒否されます（ファイルでもコマンドラインでも）。
* **摩耗**（`src/model.rs`）：ジョブごとに時間・距離・穴数を加算し、時間または穴数の上限を設定すると、良好・まもなく交換（90 % 以上）・交換に分かれ、`wear` は悪い順に一覧します。
* **保存と送り・回転数**（`src/store.rs`、`src/csv.rs`、`src/calc.rs`）：工具庫を JSON 文書または表計算用 CSV として入出力し、エラーごとに行を示します。FR4、アルミ、アクリル、木材、真鍮の切削速度と刃当たり送りを、スピンドルの上限内で計算します。
* **ウィンドウ**（`src/window.rs`、`src/gui.rs`；`--features gui`、プログラム `eh3d-tools-gui`）：工具の表と、コマンドラインと同じ検証で追加・変更・削除するフォーム（削除した工具の番号は再利用されません）、フィルターと検索、工具の使用量をカウンターに加算する機能、ライブラリのエラーを返す CSV の読み込みと書き出し、各数値の式と条件を示す計算機。計算に使う数値（切削速度、刃当たり送り、係数）は `tools.cfg` にあり、ウィンドウで変更できます。状態、操作、設定、文言はテスト付きの単純なコードで、描画は薄い層です。作成済みですが、まだ画面では確認していません。

## 🧩 EH3D での役割

EH3D-TOOL-MANAGER は EH3D Fabrication Suite のプログラムの一つです。ライブラリ、コマンドライン、そして `gui` 機能でビルドするとスイートの他のプログラムと共通の外観のウィンドウ（`eh3d-tools-gui`）として動作します。単純なファイルを読み書きするため、単独でも他のプログラムの間でも使えます。

## 🏛️ アーキテクチャ

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-TOOL-MANAGER のアーキテクチャ：誰が使い、何を持ち、何に依存するか" width="100%">
</p>


このリポジトリの各部分の関係：誰が使い、何を持ち、何に依存するか。図は `docs/architecture.json` から描かれ、コードと照合されます。

## 🖼️ スクリーンショット

<p align="center">
  <img src="images/screens/tool-manager-01-tools.png" alt="サンプルの工具庫を開いた「工具」タブ" width="100%">
</p>

<p align="center"><em>サンプルの工具庫を開いた「工具」タブ：9本の工具の種類、サイズ、時間、穴数、摩耗と、新しい工具を追加するフォームを表示します。</em></p>

<p align="center">
  <img src="images/screens/tool-manager-02-calc.png" alt="サンプルの工具庫のドリルを使った「送りと回転数」タブ" width="100%">
</p>

<p align="center"><em>`--tab calc` で開いた「送りと回転数」タブ：FR4 の 0.8 mm ドリルの回転数、送り、突っ込み、1 パスの深さを、各数値の式と、スピンドルが回転数を制限するという注記つきで表示します。</em></p>

## ✨ 機能

* **ライブラリとコマンドライン：** `eh3d-tools` の各コマンドはライブラリの関数なので、スイートの他のプログラムがプロセスを起動せずに呼び出せます。
* **破損入力のテスト：** 空のファイル、ゴミデータ、巨大な数値、途中で切れたファイルも与え、どれもパニックしてはいけません。
* **推測しない：** 意味のない値は、どの値かと理由を示すエラーになり、見かけだけ正しい結果にはなりません。
* **ファイルのサイズ上限とアトミックな書き込み：** 工具台帳と CSV 表は、コマンドラインでもウィンドウでも、`tools.cfg` の `max_file_mib`（既定は 16 MiB、1 から 1024）以下のときだけ読み込まれます。それより大きいファイルはコード `file_too_large` とファイル名で、読めないファイルは `file_unreadable` で、テキストでないファイルは `file_not_text` で拒否され、何も読み込まれません。台帳と CSV 表は実ファイルの隣の一時ファイルに書いてから上に名前を変更するため、中断やディスクの満杯でも古いファイルは無傷です（失敗時は `file_unwritable` で一時ファイルは削除）。CSV の書き出しは、本人が指示しない限りファイルを置き換えません。
* **変更は一度にひとつ：** 工具一覧を変更するコマンドとウィンドウの保存は、ファイルを読む前から書き終えるまでロックを保持するため、同じ一覧を使う 2 つのプログラムが互いの変更を失いません。ほかのプログラムは `tools.cfg` の `lock_wait_s`（既定は 5 秒、0 から 60）まで待ち、それでも空かなければコード `file_locked` で拒否されます。ロックはプログラムがどのように終了してもシステムが解放するので残りません（空のファイル `FILE.json.lock` は一覧の隣に残ります）。ウィンドウは、読み込み後に別のプログラムが変更した一覧への上書き保存を `file_changed` で拒否します。
* **unsafe コードなし：** ライブラリとプログラムに `#![forbid(unsafe_code)]`。
* **しっかりした工具庫：** 取り外した工具の番号は再び割り当てられず（工具庫が `next_id` を保持）、整数でない id はそのとおりに知らせ、CSV は閉じ引用符の後ろの文字を拒否し、数式のように始まる文字（`=`、`+`、`-`、`@`）は表計算ソフトが実行しないよう文字として書き出し、材質には上限があり、`--holes` は整数で、未知のオプションはエラーになり、`calc` は V ビットや彫刻刃の結果が出発点にすぎないことを示します。
* **Vビットの切削幅：** `eh3d-tools vbit --depth MM [--angle 度] [--flat MM]` は `2 x 深さ x tan(角度 / 2) + 先端の平らな幅` を計算します（60 度のビットで深さ 0.5 mm なら 0.5774 mm に先端の 0.1 mm を足して 0.6774 mm）。角度は 10〜170 度、深さは 0〜100 mm、先端の幅は 0〜5 mm で、指定しない値は `tools.cfg` の値になります。`calc --depth MM` はこの幅を、Vビットや彫刻刀が送りと回転数の計算で使う径にします。ウィンドウの計算機には深さの欄があり、切削幅と数値入りの式を表示します。深さがなければ数値はこれまでどおりです。
* **ひとつ前の控えを戻す：** `eh3d-tools restore FILE.json` は、バックアップが読めることを確かめたうえで、ファイルを `FILE.json.bak`（直近の保存が残した控え）に置き換え、置き換えたファイルは `FILE.json.damaged` として残し、そのバックアップの後に保存した内容は含まれないと警告します。ウィンドウにも同じことをする「バックアップを復元」ボタンがあります。自動で復元されることはありません。その一つ前のバックアップは `FILE.json.bak.1` として残り、バックアップを書き込めない場合は何も保存されません。
* **一覧、工具1本の全項目、交換、削除、合計：** `eh3d-tools list FILE.json [--kind 種類] [--worn] [--sort id|name|wear]` は、ある種類だけ、または摩耗した工具だけを、番号順、名前順、または摩耗の大きい順で表示します（該当がなければ `no tool matches` と表示）。`show FILE.json ID` は工具のすべての値と各上限までの残りを表示します。`replace FILE.json ID` は摩耗した工具の場所に新しい工具を置きます（カウンターはゼロに戻り、ほかは変わらず、直前のファイルは `.bak` として残ります）。`remove FILE.json ID` は工具を取り除きます（その番号は再び使われません）。`stats FILE.json` は種類ごとに工具数、時間、メートル、穴数、交換が必要な工具数を合計します。いずれもライブラリの関数です（`Crib::select`、`Tool::remaining`、`Crib::replace_tool`、`Crib::summary`）。
* **ステンシル用シート、保管庫のチェック、切削プロファイル：** `add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]` は工具と並べてシートを保存します（材料、厚さ、各開口を片側ごとにどれだけ小さくするか、ビームのカーフ、開口の最小アスペクト比と最小面積比。0 は制限なし）。`list-sheets`、`remove-sheet`、`export-sheets-csv`、`import-sheets-csv` で扱います。工具の表は列を変えず、シートを含まないので、これを読むプログラムは従来どおり読めます。シートには専用の表があり、その `kind` は常に `sheet` です。シートを持つ保管庫はフォーマット 2 で書かれ、フォーマット 1 しか知らないプログラムはシートを失わせる代わりに拒否します。`check FILE.json [--needs TABLE.csv]` は、ジョブが必要とする各工具（名前と直径）と各シート（名前と厚さ）が、`name,kind,size_mm` の列を持つ表として書かれ、保管庫にあること、そして保管庫自体が矛盾していないことを確認し、合格しなければ終了コード 1 で終わります（合格しない場合、またはファイルを読めない場合）。依頼内容の誤りは 2 で終わります。`tools.cfg` の `max_csv_rows` と `check_tolerance_mm` が表とサイズを制限し、誤った行は番号で示されます。`profile FILE.json ID MATERIAL_ID` は、`--features common-machining` でビルドした場合に、EH3D-COMMON の加工データベースから材料ごとの工具の出発点を読み、数値が機械で試されていないことを最初に伝えます。 行のない必要品の表は合格になりません。`check` は `CHECK=INCONCLUSIVE` を表示して 1 で終了します。`tools.cfg` の `inconclusive_exit_zero = yes` で 0 終了になりますが、出力にはその旨が表示されます。
* ウィンドウには、選択した工具の 2D プロファイル（半径と高さの点で入力するか種類の標準形状を使い、入力に合わせて描画）、ステンシル用シート、工具庫の確認の各ページがあります。コマンド `outline FILE.json ID` は同じプロファイルを表示し、書き込み（`--points`、`--default`）、削除（`--clear`）します。プロファイルは誰かが書いた図か工具の種類の形であって工具の実測値ではなく、これらのページを画面で確認した人はまだいません。
* **他のプログラムの表と工具寿命：** `export-tools` と `import-tools` は LinuxCNC の工具テーブル（`linuxcnc`）、Excellon ドリルファイルの工具一覧（`excellon`）、`phoenix-cnc-tools.txt`（`phoenix`）を読み書きします。読み込みは工具を追加するだけで置き換えず、ファイルにない値は仮定値として記録し、検証済みにはしません。`catalog-export` と `catalog-import` は、最初は空のスイート共通カタログ（EH3D-COMMON の `eh3d-tools`）と工具をやり取りします。工具には時間・穴数・距離の上限と固有の警告値（上限の 50〜99 %、既定 90）を `add` または `limits` で設定でき、`replace --note` はカウンターの値を残します。除外された行の理由と `help exchange`、`help life` は8言語です。テストのみで確認しており、LinuxCNC やボール盤に表を読み込ませたことはありません。
* **工具の 2D プロファイル**（`src/outline.rs`）：切削端の半分の輪郭を、先端から上へ、工具のキー `profile_2d`（`[radius_mm, z_mm]` の組のリスト）で保管庫に保持し、これを知らないプログラムもそのまま保ちます。`default_for` は工具の種類が持つとされる形（先端 118 度のドリル、平らなエンドミル、角度を持つ V ビット）を返し、工具に合わないプロファイル、下がるもの、64 点を超えるものは拒否されます。これは種類の形であり、工具の測定値ではありません。

## 🔒 セキュリティと安全

| 脅威 | 対策 |
|---|---|
| 破損・途中切れ・空のファイル | パニックなし：テストは有効な入力をあらゆる位置で切り、ゴミデータも与えます |
| 意味のない数値（負、無限、極端に大きい） | 値を示すエラーで拒否され、もっともらしい値に丸められることはありません |
| 安全でないメモリ使用 | `forbid(unsafe_code)` の安全な Rust のみ |

**防御していないこと：** エラーなく作られた結果は、検証された結果ではありません。ここには機械の限界を知るものはなく、プログラムは独立したレビューを受けていません。脆弱性は非公開で報告してください（[SECURITY.md](SECURITY.md) 参照）。

## 🔌 インターフェース

ライブラリは `eh3d_tool_manager`（`use eh3d_tool_manager::...`）、コマンドラインは `eh3d-tools` です。コマンドは次のとおりで、結果は標準出力に表示され、エラーは標準エラー出力に 0 以外の終了コードで報告されます。サーバーモードを指定しない限り、ネットワークは使いません（「設定」の項を参照）。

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

## ⚙️ 設定

設定ファイルはプログラムのフォルダ（環境変数 `EH3D_TOOLS_DIR`、Windows では `%APPDATA%\eh3d-tools`、それ以外では `~/.config/eh3d-tools`）にある `tools.cfg` で、ウィンドウと `calc` コマンドが読みます。ウィンドウの言語と大きさ、工具庫のファイル、計算機が使い始めるスピンドルの回転数、そして送りと回転数の計算に使うすべての数値（材料ごとの切削速度と刃当たり送り、突っ込みと 1 パスの深さの係数、そして Vビットの計算に使う角度 `v_bit_angle_deg`（10〜170 度、既定は 60）と先端の平らな部分の幅 `v_bit_flat_mm`（0〜5 mm、既定は 0.1））は `キー = 値` の行で、上限が検査され、不正な行はエラーで名前が示されます。`tools.cfg.example` にすべてのキーと既定値を載せています。それ以外は、選択は（インターフェースを参照）コマンドラインの引数で渡し、各既定値はコマンドのヘルプ（`eh3d-tools help`）に書かれています。値の上限はコード内の名前付き定数で、テストで確認されています。

**サーバーモード。** `push` は工具テーブルを EH3D サーバーのプロジェクトの新しいリビジョンとして保存し（既定は `tool-crib`、`--name` で別の名前を指定）、`pull` は最新のリビジョンをファイルに読み戻し（内容が異なるファイルは `--force` がなければそのまま残り、古いコピーは `.bak` として残ります）、`history` はリビジョンを一覧表示します。これで工房のどのコンピューターでも工具テーブルが同じになります。 接続はスイート共通のクライアント（EH3D-COMMON の `eh3d-serverclient`）で、設定ファイルのキーは次のとおりです: `server_address`（`host:port`、空ならオフ）、`server_token`（書き込み専用で表示されません）、`server_machine`、`server_timeout_s`（1〜120、既定 15）、`server_retries`（0〜5、既定 2）、`server_mdns`（既定 `off`）、`server_max_answer_mib`（1〜256、既定 8）。サーバーの拒否はコードに基づき、システムの言語で説明されます。`eh3d-tools server status` は設定（トークンは `***`）とサーバーの応答を表示します。アドレスがなければ何も送信されず、ローカルの作業がサーバーに依存することはありません。

## 🚀 クイックスタート

安定版の Rust ツールチェーン（1.95 以降）が必要です。

```bash
cargo build --release
cargo test
cargo run --release -- calc drill 0.8 fr4 24000
# ウィンドウ（gui 機能が必要）
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-tools-gui
cargo run --release --features gui --bin eh3d-tools-gui -- --shot screen.png --open examples/crib.json   # a picture of the window
```

手動で開かずにウィンドウの画像を撮るには、`--shot FILE.png` を付けて実行します（`--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--tab tools|calc|profile|sheets|check`, `--open FILE`, `--replace` も使えます）。指定のサイズで開き、PNG を保存し、設定は保持せず、自動で閉じます（終了コードは、ファイルを書き込めたら 0、書けなければ 1、引数が誤りなら 2）。

## 🧪 テスト

テストは 353 件あります（`cargo test` + `cargo test --features common-machining`、CI では Windows と Linux で実行）。通常ケース、境界ケース、破損入力を確認し、空のファイル、ゴミデータ、途中で切れたファイルでもパニックしません。CI は `cargo fmt --check`、警告をエラーにした `cargo clippy` （`--features gui` でも）、`python -I tools/ci_validate.py` も実行します。

## 🏗️ ビルドとリリース

バージョンは `Cargo.toml` と `eh3d.project.json` にあり、各バージョンは [CHANGELOG.md](CHANGELOG.md) に項目があります。`build.bat` / `build.sh` でビルド、`test.bat` / `test.sh` でテスト、`run.bat` / `run.sh` でサンプル実行します。リリースは GitHub で公開されます。

### ダウンロード

各リリースには、Windows（64 ビットと 32 ビット）、Linux（64 ビット）、macOS（Apple silicon と Intel）向けのコマンドライン プログラムとウィンドウが、`<名前>-<バージョン>-<システム>.zip`（Windows）または `.tar.gz` として含まれ、2 つのプログラム、ライセンス、readme、アイコン、`tools.cfg.example` が入っています。ファイルは GitHub Actions でビルドされ、SHA-256 とともに `eh3d-release.json` に記載され、EH3D の鍵で署名されています（各ファイルの隣の `.sig`）。ダウンロードを確認するには、隣の `.sha256` ファイルとハッシュを比較してください（`sha256sum -c`）。各バージョンには、そのすべてのファイルの SHA-256 を記載した `SHA256SUMS` ファイルもあります（`sha256sum -c --ignore-missing SHA256SUMS`）。このファイルが追加される前に公開されたバージョンにはありません。

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-TOOL-MANAGER のリポジトリ構成" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
EH3D-TOOL-MANAGER/
├── src/
│   ├── browse.rs                                ファイルを選ぶウィンドウのファイル一覧
│   ├── calc.rs                                  ロジックの一部
│   ├── check.rs                                 チェック：ジョブに必要な工具とシートが保管庫にあるか
│   ├── cli_args.rs                              コマンドライン引数（厳密に解釈）
│   ├── csv.rs                                   ロジックの一部
│   ├── exchange.rs                              他のプログラムの表とスイート共通カタログ
│   ├── files.rs                                 サイズ上限付きの読み込みと一時ファイル経由の書き込み
│   ├── gui.rs                                   ウィンドウ（egui、gui 機能）：状態を描き、操作を伝える
│   ├── gui_main.rs                              独立したウィンドウ用プログラム（Windows ではコンソールなし）
│   ├── lang.rs                                  ウィンドウの文言（8言語）
│   ├── lib.rs                                   ライブラリ：各コマンドが使うもの
│   ├── main.rs                                  コマンドライン
│   ├── model.rs                                 ロジックの一部
│   ├── outline.rs                               工具の 2D プロファイル：半分の輪郭を保管庫に保持
│   ├── pages.rs                                 プロファイル・シート・確認のページ（画面なし）
│   ├── profile.rs                               材料ごとの工具の切削プロファイル（common-machining 機能）
│   ├── server.rs                                サーバーモード：プログラムの結果を成果物として EH3D サーバーに保存する
│   ├── settings.rs                              tools.cfg の設定：言語、ウィンドウサイズ、工具庫ファイル、計算に使う数値
│   ├── sheet.rs                                 ステンシル用シート：厚さ、縮小、カーフ、比率
│   ├── shot.rs                                  ウィンドウの画像モード（--shot）：画面なしで読み取り・検証される引数
│   ├── store.rs                                 ロジックの一部
│   ├── sync.rs                                  EH3D サーバー上の工具庫：送信のたびにプロジェクトのリビジョンを作る
│   └── window.rs                                画面なしのウィンドウの状態：工具庫、フォーム、フィルター、計算機
├── tests/
│   ├── crib.rs                                  ライブラリとコマンドラインのテスト
│   ├── files.rs                                 サイズ上限とファイルのアトミックな書き込みのテスト
│   ├── pages.rs                                 それらのページと outline コマンドのテスト
│   ├── shot_sample.rs                           サンプルの工具一覧と画像用ウィンドウのテスト
│   ├── vbit.rs                                  Vビットの切削幅のテスト：コマンド、calc の深さ、設定
│   ├── check.rs                                 チェック、その終了コード、シートコマンドのテスト
│   ├── fuzz.rs                                  表と保管庫の読み取りの固定シードによるファズ
│   ├── outline.rs                               2D プロファイルのテスト：保持・読み戻し・拒否・悪意ある入力
│   ├── profile.rs                               切削プロファイルのテスト（common-machining 機能）
│   ├── sheets.rs                                シートのテスト：モデル、JSON、表、読み取り上限
│   ├── cam_tables.rs                            他のプログラムが2つの表から読む列のテスト
│   ├── exchange.rs                              他のプログラムの表と共通カタログのテスト
│   ├── life.rs                                  上限、警告、交換記録のテスト
│   ├── reqs.rs                                  要件一覧のテスト
│   ├── behaviour.rs                             各規則の境界でのライブラリのテスト：切削、摩耗、チェック、シート
│   ├── more.rs                                  追加のテスト：種類、摩耗のしきい値、記録される使用量
│   └── readme.rs                                README と run スクリプトが約束する内容を実行するテスト
├── examples/
│   └── crib.json                                試すためのサンプル
├── docs/
│   ├── architecture.json                        アーキテクチャ図のデータ
│   ├── NOT_YET.md                               このバージョンに含めない良いアイデアとその理由、再検討の時期
│   ├── REQUIREMENTS.md                          要件の一覧：それぞれの状態、証拠、テスト
│   ├── SCOPE.md                                 目的、行わないこと、決して判断しないこと
│   ├── STATUS.md                                存在するもの、足りないもの、未決のこと
│   ├── THREAT_MODEL.md                          脅威モデル：守るものと信頼しないもの
│   ├── structure.json                           構成図のデータ
│   └── THIRD_PARTY_NOTICES                      サードパーティの通知：プログラムのビルドに使うクレートとそのライセンス
├── tools/                                       CI と README のチェック、図のツール
├── images/                                      バナーとアーキテクチャ・リポジトリ構成の図
├── .github/                                     CI とリリースのワークフロー、Issue と PR のテンプレート
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度、ビルドコマンド
├── Cargo.toml Cargo.lock                        ワークスペースと固定された依存関係
├── rust-toolchain.toml                          固定されたRustツールチェーン
├── CHANGELOG.md                                 各バージョンの変更点
├── AGENTS.md                                    リポジトリを変更する人のための規則
├── SECURITY.md SUPPORT.md                       脆弱性の報告方法と問い合わせ先
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
└── tools.cfg.example                            tools.cfg のすべての設定と既定値
```

</details>

## 🗺️ ロードマップと既知の制限

**現時点で分かっている制限**

* ウィンドウは書かれロジックはテスト済みですが、まだ画面での確認はしていません。
* ウィンドウには工具庫ファイルと CSV 表を選ぶダイアログがあります（`src/browse.rs`）。ロジックは画面なしでテストされており、画面で確認した人はいません。
* 機械でも実際のファイルの集まりでも試しておらず、独立したレビューも受けていません。
* 工具庫は JSON ファイルでデータベースではなく、送りと回転数は一般的な値から取った出発点で機械では確認しておらず、スイートのプログラムはまだ工具庫を読みません。

**次のステップ**

* DRILLPRO、ROUTEPRO、CAM プログラムが独自の工具表ではなく工具庫を読むようにし、各工具の 2D プロファイルを追加する。
* 各システムの画面でウィンドウを確認し、見つかった点を調整する。
* 実際のファイルとスイートの他のプログラムで試す。

## 🌍 言語

README とテキストは、英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で提供されています。

## 🔗 関連プロジェクト

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): プロジェクト コンテナーとスイート共通の型
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): 穴あけプログラム
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): 輪郭ミリング プログラム
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): 銅箔の絶縁ミリング
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): レーザー彫刻と切断
* [EH3D-PHOENIX-PNP](https://github.com/JuanenRac/EH3D-PHOENIX-PNP): ピック＆プレース実装
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): スイートのプログラムを見つけて起動するハブ

## 📚 ドキュメント

* [変更履歴](CHANGELOG.md)
* [スコープ](docs/SCOPE.md)： このプログラムの目的、行わないこと、決して判断しないこと。
* [要件](docs/REQUIREMENTS.md)： 機能の一覧、それぞれの状態、それを示すテスト。
* [状況](docs/STATUS.md)： 存在するもの、足りないもの、まだ未決のこと。
* [脅威モデル](docs/THREAT_MODEL.md)： プログラムが守るもの、信頼しないもの、未解決の点。
* [まだ対象外](docs/NOT_YET.md)： このバージョンに含めなかった良いアイデア。
* [リポジトリ変更の規則](AGENTS.md)： リポジトリを変更する人のための規則。
* [アーキテクチャと構成のデータ](docs/architecture.json)：2 枚の図を描くためのデータ。
* [サードパーティの通知](docs/THIRD_PARTY_NOTICES)：プログラムのビルドに使うクレート、そのライセンスと著作権表示。

## 🤝 コントリビュートとコミュニティ

* プルリクエストの前に `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`python -I tools/ci_validate.py` を実行し、すべて通してください。[CONTRIBUTING.md](CONTRIBUTING.md) と[行動規範](CODE_OF_CONDUCT.md)を参照。
* README は 8 言語あります。文章の変更は 8 ファイルすべてで行い、2 枚の図は `tools/make_architecture.py` と `tools/make_structure.py` が `docs/architecture.json` と `docs/structure.json` から描きます。
* 脆弱性は非公開で報告してください：[SECURITY.md](SECURITY.md)。質問・提案・報告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照。スイートのハードウェア設計には CERN OHL-S を使います。
