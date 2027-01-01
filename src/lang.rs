// =============================================================================
// EH3D-TOOL-MANAGER - src/lang.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The words of the window in the eight languages of the repository (English, Spanish, German, French, Italian, Japanese, Chinese and Portuguese of Portugal).
//! Every sentence is one entry of the list below with its eight texts in that order, so a sentence cannot be added without all of them (the compiler counts them) and the
//! list of all sentences is made from the same entries (the tests walk it).

pub use eh3d_i18n::{fill, Lang};

/// Makes the list of sentences, the list of all of them and the texts from one table.
macro_rules! messages {
    ($($name:ident => [$($text:expr),+ $(,)?]),+ $(,)?) => {
        /// Every word and sentence of the window.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Msg {
            $($name),+
        }

        impl Msg {
            /// Every sentence, once.
            pub const ALL: &[Msg] = &[$(Msg::$name),+];

            /// The words in the order English, Spanish, German, French, Italian, Japanese, Chinese, Portuguese.
            fn words(self) -> [&'static str; 8] {
                match self {
                    $(Msg::$name => [$($text),+]),+
                }
            }
        }
    };
}

messages! {
    FMaxMeters => ["Metre limit (0 = none)", "Límite de metros (0 = ninguno)", "Meterlimit (0 = keines)", "Limite de mètres (0 = aucune)", "Limite di metri (0 = nessuno)", "距離の上限 (0 = なし)", "米数上限 (0 = 无)", "Limite de metros (0 = nenhum)"],
    FWarnPercent => ["Warn at % of a limit (0 = 90)", "Avisar al % de un límite (0 = 90)", "Warnen bei % eines Limits (0 = 90)", "Avertir à % d'une limite (0 = 90)", "Avvisa al % di un limite (0 = 90)", "上限の何 % で警告 (0 = 90)", "达到上限的百分之几时提醒 (0 = 90)", "Avisar a % de um limite (0 = 90)"],
    ExLineSkipped => ["line {0}: left out: {1}", "línea {0}: se deja fuera: {1}", "Zeile {0}: ausgelassen: {1}", "ligne {0} : laissée de côté : {1}", "riga {0}: esclusa: {1}", "{0} 行目: 除外しました: {1}", "第 {0} 行：已略过：{1}", "linha {0}: deixada de fora: {1}"],
    ExBadLine => ["it is not a line of this format", "no es una línea de este formato", "keine Zeile dieses Formats", "ce n'est pas une ligne de ce format", "non è una riga di questo formato", "この形式の行ではありません", "不是该格式的行", "não é uma linha deste formato"],
    ExNoNumber => ["the tool number is missing or not a whole number above 0", "falta el número de herramienta o no es un entero mayor que 0", "die Werkzeugnummer fehlt oder ist keine ganze Zahl über 0", "le numéro d'outil manque ou n'est pas un entier supérieur à 0", "il numero dell'utensile manca o non è un intero maggiore di 0", "工具番号がないか、1 以上の整数ではありません", "缺少刀具号，或刀具号不是大于 0 的整数", "falta o número da ferramenta ou não é um inteiro maior que 0"],
    ExNoDiameter => ["the diameter is missing or not above 0", "falta el diámetro o no es mayor que 0", "der Durchmesser fehlt oder ist nicht größer als 0", "le diamètre manque ou n'est pas supérieur à 0", "il diametro manca o non è maggiore di 0", "直径がないか、0 より大きくありません", "缺少直径，或直径不大于 0", "falta o diâmetro ou não é maior que 0"],
    ExInvalid => ["the values are refused ({0})", "se rechazan los valores ({0})", "die Werte werden abgelehnt ({0})", "les valeurs sont refusées ({0})", "i valori sono rifiutati ({0})", "値が受け付けられません ({0})", "数值被拒绝（{0}）", "os valores são recusados ({0})"],
    ExSameTool => ["the crib has this tool already", "el almacén ya tiene esta herramienta", "der Bestand hat dieses Werkzeug schon", "l'outillage contient déjà cet outil", "il magazzino ha già questo utensile", "この工具はすでに工具庫にあります", "刀具库中已有这把刀具", "o armazém já tem esta ferramenta"],
    ExNameTaken => ["another tool has the name '{0}'", "otra herramienta se llama ya '{0}'", "ein anderes Werkzeug heißt schon '{0}'", "un autre outil s'appelle déjà « {0} »", "un altro utensile si chiama già '{0}'", "別の工具が「{0}」という名前です", "另一把刀具已使用名称“{0}”", "outra ferramenta já tem o nome '{0}'"],
    ExTooMany => ["the format holds no more tools", "el formato no admite más herramientas", "das Format fasst keine weiteren Werkzeuge", "le format ne peut pas contenir plus d'outils", "il formato non contiene altri utensili", "この形式にはこれ以上の工具を入れられません", "该格式无法容纳更多刀具", "o formato não admite mais ferramentas"],
    ExNoUnits => ["the file does not say its units: give --units mm or --units in", "el archivo no dice sus unidades: indique --units mm o --units in", "die Datei nennt keine Einheiten: --units mm oder --units in angeben", "le fichier n'indique pas ses unités : donnez --units mm ou --units in", "il file non indica le unità: specificare --units mm o --units in", "ファイルに単位がありません。--units mm または --units in を指定してください", "文件未说明单位：请给出 --units mm 或 --units in", "o ficheiro não indica as unidades: indique --units mm ou --units in"],
    ExNeedsKind => ["this format does not say the kind of a tool: give --kind", "este formato no dice el tipo de herramienta: indique --kind", "dieses Format nennt die Werkzeugart nicht: --kind angeben", "ce format n'indique pas le type d'outil : donnez --kind", "questo formato non indica il tipo di utensile: specificare --kind", "この形式には工具の種類がありません。--kind を指定してください", "该格式未说明刀具类型：请给出 --kind", "este formato não indica o tipo de ferramenta: indique --kind"],
    ExNeedsAngle => ["a V-bit or an engraver needs --angle", "una fresa en V o un grabador necesita --angle", "ein V-Fräser oder Gravierstichel braucht --angle", "une fraise en V ou un burin demande --angle", "una fresa a V o un incisore richiede --angle", "Vビットと彫刻刀には --angle が必要です", "V 形刀或雕刻刀需要 --angle", "uma fresa em V ou um gravador precisa de --angle"],
    ExUnitsConflict => ["--units says another unit than the header of the file", "--units dice una unidad distinta de la cabecera del archivo", "--units nennt eine andere Einheit als der Kopf der Datei", "--units indique une autre unité que l'en-tête du fichier", "--units indica un'unità diversa dall'intestazione del file", "--units の単位がファイルのヘッダーと違います", "--units 给出的单位与文件头不一致", "--units indica uma unidade diferente da do cabeçalho do ficheiro"],
    ExFileTooBig => ["the file is larger than the format allows", "el archivo es mayor de lo que admite el formato", "die Datei ist größer, als das Format erlaubt", "le fichier est plus grand que ne le permet le format", "il file è più grande di quanto il formato consenta", "ファイルがこの形式の上限を超えています", "文件超过该格式允许的大小", "o ficheiro é maior do que o formato permite"],
    ExImported => ["{0} tools added, {1} left out", "{0} herramientas añadidas, {1} fuera", "{0} Werkzeuge hinzugefügt, {1} ausgelassen", "{0} outils ajoutés, {1} laissés de côté", "{0} utensili aggiunti, {1} esclusi", "{0} 本を追加、{1} 件を除外", "已添加 {0} 把刀具，略过 {1} 项", "{0} ferramentas adicionadas, {1} deixadas de fora"],
    ExRenumbered => ["tool {0} of the file is tool {1} here (the number was in use)", "la herramienta {0} del archivo es aquí la {1} (el número ya se había usado)", "Werkzeug {0} der Datei ist hier Werkzeug {1} (die Nummer war vergeben)", "l'outil {0} du fichier est ici l'outil {1} (le numéro était pris)", "l'utensile {0} del file qui è il {1} (il numero era già usato)", "ファイルの工具 {0} はここでは {1} です（番号が使用済み）", "文件中的刀具 {0} 在此为 {1}（编号已被使用）", "a ferramenta {0} do ficheiro é aqui a {1} (o número já fora usado)"],
    ExAssumed => ["The file does not give every figure: flutes and shank of the new tools are the defaults of this program, so check them. Nothing is marked verified.", "El archivo no da todas las cifras: los labios y el mango de las herramientas nuevas son los valores por defecto del programa; compruébelos. Nada queda marcado como verificado.", "Die Datei nennt nicht alle Werte: Schneiden und Schaft der neuen Werkzeuge sind Vorgaben des Programms; bitte prüfen. Nichts gilt als geprüft.", "Le fichier ne donne pas toutes les valeurs : dents et queue des nouveaux outils sont les valeurs par défaut du programme ; vérifiez-les. Rien n'est marqué comme vérifié.", "Il file non dà tutti i valori: taglienti e codolo dei nuovi utensili sono i predefiniti del programma; controllarli. Nulla è segnato come verificato.", "ファイルにはすべての値がありません。新しい工具の刃数とシャンク径はこのプログラムの既定値なので確認してください。検証済みにはなりません。", "文件未给出全部数值：新刀具的刃数和刀柄直径是本程序的默认值，请核对。任何数据都不会标记为已验证。", "O ficheiro não dá todos os valores: os dentes e a haste das ferramentas novas são os valores predefinidos do programa; verifique-os. Nada fica marcado como verificado."],
    ExExportDropped => ["This format does not carry: {0}", "Este formato no lleva: {0}", "Dieses Format enthält nicht: {0}", "Ce format ne transporte pas : {0}", "Questo formato non contiene: {0}", "この形式には含まれません: {0}", "此格式不包含：{0}", "Este formato não leva: {0}"],
    ExExportLeftOut => ["{0} tools are not of a kind or size this format holds and were left out", "{0} herramientas no son de un tipo o tamaño que admita este formato y se han dejado fuera", "{0} Werkzeuge haben eine Art oder Größe, die das Format nicht fasst, und wurden ausgelassen", "{0} outils ne sont pas d'un type ou d'une taille que ce format accepte et ont été laissés de côté", "{0} utensili non sono di un tipo o una misura ammessi dal formato e sono stati esclusi", "{0} 本はこの形式に入らない種類または大きさのため除外しました", "有 {0} 把刀具的类型或尺寸不适用于该格式，已略过", "{0} ferramentas não são de um tipo ou tamanho que o formato admita e ficaram de fora"],
    HelpExchange => ["Exchange of tool tables:\n  export-tools FILE.json FORMAT [--units mm|in] [--out NEWFILE]\n  import-tools FILE.json FORMAT TABLE [--kind KIND] [--angle DEG] [--units mm|in]\n  catalog-export FILE.json CATALOG.json\n  catalog-import FILE.json CATALOG.json\nFORMAT: linuxcnc (tool table), excellon (tool list of a drill file), phoenix (phoenix-cnc-tools.txt). An import adds tools and never replaces one. The common catalog starts empty.", "Intercambio de tablas de herramientas:\n  export-tools ARCHIVO.json FORMATO [--units mm|in] [--out FICHERO_NUEVO]\n  import-tools ARCHIVO.json FORMATO TABLA [--kind TIPO] [--angle GRADOS] [--units mm|in]\n  catalog-export ARCHIVO.json CATALOGO.json\n  catalog-import ARCHIVO.json CATALOGO.json\nFORMATO: linuxcnc (tabla de herramientas), excellon (lista de herramientas de un archivo de taladrado), phoenix (phoenix-cnc-tools.txt). Importar añade herramientas y nunca sustituye ninguna. El catálogo común empieza vacío.", "Austausch von Werkzeugtabellen:\n  export-tools DATEI.json FORMAT [--units mm|in] [--out NEUE_DATEI]\n  import-tools DATEI.json FORMAT TABELLE [--kind ART] [--angle GRAD] [--units mm|in]\n  catalog-export DATEI.json KATALOG.json\n  catalog-import DATEI.json KATALOG.json\nFORMAT: linuxcnc (Werkzeugtabelle), excellon (Werkzeugliste einer Bohrdatei), phoenix (phoenix-cnc-tools.txt). Ein Import fügt Werkzeuge hinzu und ersetzt keines. Der gemeinsame Katalog ist anfangs leer.", "Échange de tables d'outils :\n  export-tools FICHIER.json FORMAT [--units mm|in] [--out NOUVEAU_FICHIER]\n  import-tools FICHIER.json FORMAT TABLE [--kind TYPE] [--angle DEGRES] [--units mm|in]\n  catalog-export FICHIER.json CATALOGUE.json\n  catalog-import FICHIER.json CATALOGUE.json\nFORMAT : linuxcnc (table d'outils), excellon (liste d'outils d'un fichier de perçage), phoenix (phoenix-cnc-tools.txt). Un import ajoute des outils et n'en remplace aucun. Le catalogue commun est vide au départ.", "Scambio di tabelle utensili:\n  export-tools FILE.json FORMATO [--units mm|in] [--out NUOVO_FILE]\n  import-tools FILE.json FORMATO TABELLA [--kind TIPO] [--angle GRADI] [--units mm|in]\n  catalog-export FILE.json CATALOGO.json\n  catalog-import FILE.json CATALOGO.json\nFORMATO: linuxcnc (tabella utensili), excellon (elenco utensili di un file di foratura), phoenix (phoenix-cnc-tools.txt). L'importazione aggiunge utensili e non ne sostituisce nessuno. Il catalogo comune parte vuoto.", "工具テーブルの受け渡し:\n  export-tools FILE.json FORMAT [--units mm|in] [--out 新しいファイル]\n  import-tools FILE.json FORMAT TABLE [--kind 種類] [--angle 角度] [--units mm|in]\n  catalog-export FILE.json CATALOG.json\n  catalog-import FILE.json CATALOG.json\nFORMAT: linuxcnc（工具テーブル）、excellon（ドリルファイルの工具一覧）、phoenix（phoenix-cnc-tools.txt）。読み込みは工具を追加するだけで置き換えません。共通カタログは最初は空です。", "刀具表交换：\n  export-tools FILE.json FORMAT [--units mm|in] [--out 新文件]\n  import-tools FILE.json FORMAT TABLE [--kind 类型] [--angle 角度] [--units mm|in]\n  catalog-export FILE.json CATALOG.json\n  catalog-import FILE.json CATALOG.json\nFORMAT：linuxcnc（刀具表）、excellon（钻孔文件的刀具清单）、phoenix（phoenix-cnc-tools.txt）。导入只添加刀具，绝不替换。公共目录起初为空。", "Troca de tabelas de ferramentas:\n  export-tools FICHEIRO.json FORMATO [--units mm|in] [--out FICHEIRO_NOVO]\n  import-tools FICHEIRO.json FORMATO TABELA [--kind TIPO] [--angle GRAUS] [--units mm|in]\n  catalog-export FICHEIRO.json CATALOGO.json\n  catalog-import FICHEIRO.json CATALOGO.json\nFORMATO: linuxcnc (tabela de ferramentas), excellon (lista de ferramentas de um ficheiro de furação), phoenix (phoenix-cnc-tools.txt). A importação acrescenta ferramentas e nunca substitui nenhuma. O catálogo comum começa vazio."],
    HelpLife => ["Tool life:\n  add ... [--max-hours H] [--max-meters M] [--max-holes N] [--warn PERCENT]\n  limits FILE.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn PERCENT]\n  use FILE.json ID [--hours H] [--meters M] [--holes N]\n  replace FILE.json ID [--note TEXT]\n  wear FILE.json\n0 is no limit. The warning is 50 to 99 percent of a limit (0 is 90). No limit is filled in by the program: they are yours.", "Vida de las herramientas:\n  add ... [--max-hours H] [--max-meters M] [--max-holes N] [--warn PORCENTAJE]\n  limits ARCHIVO.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn PORCENTAJE]\n  use ARCHIVO.json ID [--hours H] [--meters M] [--holes N]\n  replace ARCHIVO.json ID [--note TEXTO]\n  wear ARCHIVO.json\n0 es sin límite. El aviso va del 50 al 99 por ciento de un límite (0 es 90). El programa no rellena ningún límite: son suyos.", "Standzeit der Werkzeuge:\n  add ... [--max-hours H] [--max-meters M] [--max-holes N] [--warn PROZENT]\n  limits DATEI.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn PROZENT]\n  use DATEI.json ID [--hours H] [--meters M] [--holes N]\n  replace DATEI.json ID [--note TEXT]\n  wear DATEI.json\n0 bedeutet kein Limit. Die Warnung liegt bei 50 bis 99 Prozent eines Limits (0 ist 90). Das Programm trägt kein Limit ein: sie sind Ihre.", "Durée de vie des outils :\n  add ... [--max-hours H] [--max-meters M] [--max-holes N] [--warn POURCENT]\n  limits FICHIER.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn POURCENT]\n  use FICHIER.json ID [--hours H] [--meters M] [--holes N]\n  replace FICHIER.json ID [--note TEXTE]\n  wear FICHIER.json\n0 signifie aucune limite. L'avertissement va de 50 à 99 pour cent d'une limite (0 vaut 90). Le programme ne remplit aucune limite : ce sont les vôtres.", "Durata degli utensili:\n  add ... [--max-hours H] [--max-meters M] [--max-holes N] [--warn PERCENTO]\n  limits FILE.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn PERCENTO]\n  use FILE.json ID [--hours H] [--meters M] [--holes N]\n  replace FILE.json ID [--note TESTO]\n  wear FILE.json\n0 significa nessun limite. L'avviso va dal 50 al 99 per cento di un limite (0 vale 90). Il programma non compila nessun limite: sono vostri.", "工具寿命:\n  add ... [--max-hours H] [--max-meters M] [--max-holes N] [--warn 割合]\n  limits FILE.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn 割合]\n  use FILE.json ID [--hours H] [--meters M] [--holes N]\n  replace FILE.json ID [--note 文章]\n  wear FILE.json\n0 は上限なしです。警告は上限の 50〜99 % で指定します（0 は 90）。上限はプログラムが入力することはなく、利用者が決めます。", "刀具寿命：\n  add ... [--max-hours H] [--max-meters M] [--max-holes N] [--warn 百分比]\n  limits FILE.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn 百分比]\n  use FILE.json ID [--hours H] [--meters M] [--holes N]\n  replace FILE.json ID [--note 文字]\n  wear FILE.json\n0 表示无上限。提醒值为上限的 50 到 99%（0 即 90）。程序不会填写任何上限：由您决定。", "Vida das ferramentas:\n  add ... [--max-hours H] [--max-meters M] [--max-holes N] [--warn PERCENTAGEM]\n  limits FICHEIRO.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn PERCENTAGEM]\n  use FICHEIRO.json ID [--hours H] [--meters M] [--holes N]\n  replace FICHEIRO.json ID [--note TEXTO]\n  wear FICHEIRO.json\n0 é sem limite. O aviso vai de 50 a 99 por cento de um limite (0 é 90). O programa não preenche nenhum limite: são seus."],
    TabTools => ["Tools", "Herramientas", "Werkzeuge", "Outils", "Utensili", "工具", "刀具", "Ferramentas"],
    TabCalc => ["Feeds and speeds", "Avances y velocidades", "Vorschübe und Drehzahlen", "Avances et vitesses", "Avanzamenti e velocità", "送りと回転数", "进给与转速", "Avanços e velocidades"],
    TabProfile => ["Profile", "Perfil", "Profil", "Profil", "Profilo", "プロファイル", "轮廓", "Perfil"],
    TabSheets => ["Sheets", "Láminas", "Folien", "Feuilles", "Lamine", "シート", "片材", "Folhas"],
    TabCheck => ["Check", "Comprobación", "Prüfung", "Vérification", "Verifica", "確認", "检查", "Verificação"],
    ProfileHint => ["One point on each line: radius and height in mm, from the tip up", "Un punto en cada línea: radio y altura en mm, desde la punta hacia arriba", "Ein Punkt je Zeile: Radius und Höhe in mm, von der Spitze aufwärts", "Un point par ligne : rayon et hauteur en mm, de la pointe vers le haut", "Un punto per riga: raggio e altezza in mm, dalla punta in su", "1 行に 1 点: 半径と高さ (mm)、先端から上へ", "每行一个点：半径和高度（mm），从刀尖向上", "Um ponto por linha: raio e altura em mm, da ponta para cima"],
    ProfileSelect => ["Choose a tool in the page of tools", "Elige una herramienta en la página de herramientas", "Wählen Sie ein Werkzeug auf der Werkzeugseite", "Choisissez un outil dans la page des outils", "Scegli un utensile nella pagina degli utensili", "工具ページで工具を選んでください", "请在刀具页面选择一把刀具", "Escolha uma ferramenta na página das ferramentas"],
    ProfileDefault => ["Shape of its kind", "Forma de su tipo", "Form seiner Art", "Forme de son type", "Forma del suo tipo", "種類の標準形状", "按类型生成形状", "Forma do seu tipo"],
    ProfileKeep => ["Keep in the tool", "Guardar en la herramienta", "Im Werkzeug speichern", "Garder dans l'outil", "Salva nell'utensile", "工具に保存", "保存到刀具", "Guardar na ferramenta"],
    ProfileClear => ["Take the profile out", "Quitar el perfil", "Profil entfernen", "Retirer le profil", "Togli il profilo", "プロファイルを削除", "删除轮廓", "Retirar o perfil"],
    StatusProfileKept => ["Profile kept in tool {0}", "Perfil guardado en la herramienta {0}", "Profil im Werkzeug {0} gespeichert", "Profil gardé dans l'outil {0}", "Profilo salvato nell'utensile {0}", "工具 {0} にプロファイルを保存しました", "轮廓已保存到刀具 {0}", "Perfil guardado na ferramenta {0}"],
    StatusProfileCleared => ["Profile taken out of tool {0}", "Perfil quitado de la herramienta {0}", "Profil aus Werkzeug {0} entfernt", "Profil retiré de l'outil {0}", "Profilo tolto dall'utensile {0}", "工具 {0} のプロファイルを削除しました", "已删除刀具 {0} 的轮廓", "Perfil retirado da ferramenta {0}"],
    StatusSheetAdded => ["Sheet {0} added with number {1}", "Lámina {0} añadida con el número {1}", "Folie {0} mit Nummer {1} hinzugefügt", "Feuille {0} ajoutée avec le numéro {1}", "Lamina {0} aggiunta con il numero {1}", "シート {0} を番号 {1} で追加しました", "已添加片材 {0}，编号 {1}", "Folha {0} adicionada com o número {1}"],
    StatusSheetRemoved => ["Sheet {0} (number {1}) removed", "Lámina {0} (número {1}) quitada", "Folie {0} (Nummer {1}) entfernt", "Feuille {0} (numéro {1}) retirée", "Lamina {0} (numero {1}) rimossa", "シート {0}（番号 {1}）を削除しました", "已删除片材 {0}（编号 {1}）", "Folha {0} (número {1}) removida"],
    SheetThickness => ["Thickness (mm)", "Espesor (mm)", "Dicke (mm)", "Épaisseur (mm)", "Spessore (mm)", "厚さ (mm)", "厚度 (mm)", "Espessura (mm)"],
    SheetReduction => ["Reduction on each side (mm)", "Reducción por lado (mm)", "Verkleinerung je Seite (mm)", "Réduction par côté (mm)", "Riduzione per lato (mm)", "各辺の縮小 (mm)", "每边缩小 (mm)", "Redução por lado (mm)"],
    SheetKerf => ["Kerf of the beam (mm, 0: from a laser tool)", "Ancho de corte del haz (mm, 0: de un láser)", "Schnittfuge des Strahls (mm, 0: vom Laser)", "Saignée du faisceau (mm, 0 : d'un laser)", "Solco del fascio (mm, 0: da un laser)", "ビームの切り幅 (mm、0: レーザー工具)", "光束切缝 (mm，0 取自激光刀具)", "Largura de corte do feixe (mm, 0: de um laser)"],
    SheetAspect => ["Least aspect ratio (0: none)", "Relación de aspecto mínima (0: ninguna)", "Kleinstes Seitenverhältnis (0: keins)", "Rapport d'aspect minimal (0 : aucun)", "Rapporto d'aspetto minimo (0: nessuno)", "最小アスペクト比 (0: なし)", "最小宽厚比 (0：无)", "Relação de aspeto mínima (0: nenhuma)"],
    SheetArea => ["Least area ratio (0: none)", "Relación de área mínima (0: ninguna)", "Kleinstes Flächenverhältnis (0: keins)", "Rapport de surface minimal (0 : aucun)", "Rapporto di area minimo (0: nessuno)", "最小面積比 (0: なし)", "最小面积比 (0：无)", "Relação de área mínima (0: nenhuma)"],
    SheetAdd => ["Add sheet", "Añadir lámina", "Folie hinzufügen", "Ajouter la feuille", "Aggiungi lamina", "シートを追加", "添加片材", "Adicionar folha"],
    NoSheets => ["The crib has no sheet", "El almacén no tiene láminas", "Das Lager hat keine Folie", "L'outillage n'a aucune feuille", "Il magazzino non ha lamine", "シートはありません", "没有片材", "O armazém não tem folhas"],
    CheckNeeds => ["Table of needs (CSV, blank: the crib only)", "Tabla de necesidades (CSV, vacío: solo el almacén)", "Bedarfstabelle (CSV, leer: nur das Lager)", "Table des besoins (CSV, vide : l'outillage seul)", "Tabella dei fabbisogni (CSV, vuoto: solo il magazzino)", "必要品の表 (CSV、空欄: 工具庫のみ)", "需求表 (CSV，留空仅检查刀具库)", "Tabela de necessidades (CSV, vazio: só o armazém)"],
    CheckRun => ["Check the crib", "Comprobar el almacén", "Lager prüfen", "Vérifier l'outillage", "Verifica il magazzino", "工具庫を確認", "检查刀具库", "Verificar o armazém"],
    CheckPass => ["The check passed", "Comprobación superada", "Prüfung bestanden", "Vérification réussie", "Verifica superata", "確認に合格しました", "检查通过", "Verificação aprovada"],
    CheckFail => ["The check did not pass", "Comprobación no superada", "Prüfung nicht bestanden", "Vérification non réussie", "Verifica non superata", "確認に不合格です", "检查未通过", "Verificação não aprovada"],
    Language => ["Language", "Idioma", "Sprache", "Langue", "Lingua", "言語", "语言", "Idioma"],
    CribFile => ["Crib file (JSON)", "Archivo del almacén (JSON)", "Werkzeugdatei (JSON)", "Fichier de l'outillage (JSON)", "File del magazzino utensili (JSON)", "工具庫ファイル (JSON)", "刀具库文件 (JSON)", "Ficheiro do armazém (JSON)"],
    CsvFile => ["CSV table", "Tabla CSV", "CSV-Tabelle", "Tableau CSV", "Tabella CSV", "CSV表", "CSV 表格", "Tabela CSV"],
    Open => ["Open", "Abrir", "Öffnen", "Ouvrir", "Apri", "開く", "打开", "Abrir"],
    Save => ["Save", "Guardar", "Speichern", "Enregistrer", "Salva", "保存", "保存", "Guardar"],
    RestoreBackup => ["Restore backup", "Restaurar copia", "Sicherung wiederherstellen", "Restaurer la copie", "Ripristina copia", "バックアップから復元", "恢复备份", "Restaurar cópia"],
    NewCrib => ["New crib", "Nuevo almacén", "Neuer Bestand", "Nouvel outillage", "Nuovo magazzino", "新規工具庫", "新建刀具库", "Novo armazém"],
    ImportCsv => ["Import CSV", "Importar CSV", "CSV importieren", "Importer le CSV", "Importa CSV", "CSVを読み込む", "导入 CSV", "Importar CSV"],
    ExportCsv => ["Export CSV", "Exportar CSV", "CSV exportieren", "Exporter en CSV", "Esporta CSV", "CSVに書き出す", "导出 CSV", "Exportar CSV"],
    Overwrite => ["Replace the file if it exists", "Reemplazar el archivo si existe", "Datei ersetzen, falls vorhanden", "Remplacer le fichier s'il existe", "Sostituisci il file se esiste", "ファイルが存在する場合は置き換える", "文件已存在时替换", "Substituir o ficheiro se existir"],
    Unsaved => ["Unsaved changes", "Cambios sin guardar", "Nicht gespeicherte Änderungen", "Modifications non enregistrées", "Modifiche non salvate", "未保存の変更", "有未保存的更改", "Alterações por guardar"],
    AskUnsaved => ["There are changes that are not saved.", "Hay cambios sin guardar.", "Es gibt nicht gespeicherte Änderungen.", "Des modifications ne sont pas enregistrées.", "Ci sono modifiche non salvate.", "保存されていない変更があります。", "有尚未保存的更改。", "Há alterações por guardar."],
    AskDiscard => ["Discard the changes", "Descartar los cambios", "Änderungen verwerfen", "Abandonner les modifications", "Scarta le modifiche", "変更を破棄", "放弃更改", "Descartar as alterações"],
    AskContinue => ["Continue", "Continuar", "Fortfahren", "Continuer", "Continua", "続行", "继续", "Continuar"],
    AskRemove => ["Remove tool {0}: {1}?", "¿Quitar la herramienta {0}: {1}?", "Werkzeug {0} entfernen: {1}?", "Supprimer l'outil {0} : {1} ?", "Rimuovere l'utensile {0}: {1}?", "工具 {0}（{1}）を削除しますか？", "删除刀具 {0}：{1}？", "Remover a ferramenta {0}: {1}?"],
    AskReplace => ["{0} is another file that already exists. Replace it with the crib on screen?", "{0} es otro archivo que ya existe. ¿Sustituirlo por el almacén de la pantalla?", "{0} ist eine andere, bereits vorhandene Datei. Durch den angezeigten Bestand ersetzen?", "{0} est un autre fichier qui existe déjà. Le remplacer par le magasin affiché ?", "{0} è un altro file già esistente. Sostituirlo con il magazzino sullo schermo?", "{0} は既に存在する別のファイルです。画面の工具庫で置き換えますか？", "{0} 是另一个已存在的文件。要用屏幕上的刀库替换它吗？", "{0} é outro ficheiro que já existe. Substituí-lo pelo armazém do ecrã?"],
    AskImportLoses => ["The import would lose the limit of metres, the warning, the history or the profile of {0}. Import anyway?", "La importación perdería el límite de metros, el aviso, el historial o el perfil de {0}. ¿Importar de todos modos?", "Beim Import gingen Metergrenze, Warnung, Verlauf oder Profil von {0} verloren. Trotzdem importieren?", "L'importation ferait perdre la limite en mètres, l'alerte, l'historique ou le profil de {0}. Importer quand même ?", "L'importazione perderebbe il limite in metri, l'avviso, la cronologia o il profilo di {0}. Importare comunque?", "インポートすると {0} のメートル上限、警告、履歴、またはプロファイルが失われます。それでもインポートしますか？", "导入会丢失 {0} 的米数上限、警告、历史或轮廓。仍要导入吗？", "A importação perderia o limite de metros, o aviso, o histórico ou o perfil de {0}. Importar mesmo assim?"],
    AssumedFields => ["Not typed by anyone, check: {0}", "Nadie los escribió, compruébalos: {0}", "Von niemandem eingegeben, bitte prüfen: {0}", "Saisis par personne, à vérifier : {0}", "Non inseriti da nessuno, controllare: {0}", "誰も入力していない値です。確認してください: {0}", "无人填写，请核对：{0}", "Ninguém os escreveu, verifique: {0}"],
    Search => ["Search", "Buscar", "Suchen", "Rechercher", "Cerca", "検索", "搜索", "Pesquisar"],
    KindLabel => ["Kind", "Tipo", "Art", "Type", "Tipo", "種類", "类型", "Tipo"],
    AllKinds => ["All kinds", "Todos los tipos", "Alle Arten", "Tous les types", "Tutti i tipi", "すべての種類", "所有类型", "Todos os tipos"],
    WearLabel => ["Wear", "Desgaste", "Verschleiß", "Usure", "Usura", "摩耗", "磨损", "Desgaste"],
    WearAll => ["All", "Todas", "Alle", "Toutes", "Tutte", "すべて", "全部", "Todas"],
    WearWorn => ["Worn or about to be", "Gastadas o a punto de estarlo", "Verschlissen oder bald", "Usées ou presque", "Usurate o quasi", "摩耗済みまたは間近", "已磨损或即将磨损", "Gastas ou quase"],
    WearReplaceOnly => ["To replace", "Para cambiar", "Zu ersetzen", "À remplacer", "Da sostituire", "交換が必要", "需要更换", "A substituir"],
    SortBy => ["Sort by", "Ordenar por", "Sortieren nach", "Trier par", "Ordina per", "並べ替え", "排序依据", "Ordenar por"],
    Descending => ["Descending", "Descendente", "Absteigend", "Décroissant", "Decrescente", "降順", "降序", "Decrescente"],
    Showing => ["{0} of {1} tools", "{0} de {1} herramientas", "{0} von {1} Werkzeugen", "{0} outils sur {1}", "{0} utensili su {1}", "{1} 本中 {0} 本", "共 {1} 把中的 {0} 把", "{0} de {1} ferramentas"],
    ColId => ["No.", "N.º", "Nr.", "N°", "N.", "番号", "编号", "N.º"],
    ColName => ["Name", "Nombre", "Name", "Nom", "Nome", "名前", "名称", "Nome"],
    ColDiameter => ["Diameter (mm)", "Diámetro (mm)", "Durchmesser (mm)", "Diamètre (mm)", "Diametro (mm)", "直径 (mm)", "直径 (mm)", "Diâmetro (mm)"],
    ColFlutes => ["Flutes", "Labios", "Schneiden", "Dents", "Taglienti", "刃数", "刃数", "Dentes"],
    ColAngle => ["Angle (°)", "Ángulo (°)", "Winkel (°)", "Angle (°)", "Angolo (°)", "角度 (°)", "角度 (°)", "Ângulo (°)"],
    ColHours => ["Hours", "Horas", "Stunden", "Heures", "Ore", "時間", "小时", "Horas"],
    ColHoles => ["Holes", "Agujeros", "Bohrungen", "Trous", "Fori", "穴数", "孔数", "Furos"],
    FTipAngle => ["Tip angle (°)", "Ángulo de la punta (°)", "Spitzenwinkel (°)", "Angle de la pointe (°)", "Angolo della punta (°)", "先端角 (°)", "刀尖角度 (°)", "Ângulo da ponta (°)"],
    FLength => ["Length (mm)", "Longitud (mm)", "Länge (mm)", "Longueur (mm)", "Lunghezza (mm)", "長さ (mm)", "长度 (mm)", "Comprimento (mm)"],
    FShank => ["Shank (mm)", "Mango (mm)", "Schaft (mm)", "Queue (mm)", "Codolo (mm)", "シャンク径 (mm)", "刀柄 (mm)", "Haste (mm)"],
    FMaterial => ["Tool material", "Material de la herramienta", "Werkzeugmaterial", "Matière de l'outil", "Materiale dell'utensile", "工具の材質", "刀具材料", "Material da ferramenta"],
    FMeters => ["Metres", "Metros", "Meter", "Mètres", "Metri", "メートル", "米数", "Metros"],
    FMaxHours => ["Hour limit (0 = none)", "Límite de horas (0 = ninguno)", "Stundenlimit (0 = keines)", "Limite d'heures (0 = aucune)", "Limite di ore (0 = nessuno)", "時間の上限 (0 = なし)", "小时上限 (0 = 无)", "Limite de horas (0 = nenhum)"],
    FMaxHoles => ["Hole limit (0 = none)", "Límite de agujeros (0 = ninguno)", "Bohrungslimit (0 = keines)", "Limite de trous (0 = aucune)", "Limite di fori (0 = nessuno)", "穴数の上限 (0 = なし)", "孔数上限 (0 = 无)", "Limite de furos (0 = nenhum)"],
    FormNew => ["New tool", "Herramienta nueva", "Neues Werkzeug", "Nouvel outil", "Nuovo utensile", "新しい工具", "新建刀具", "Nova ferramenta"],
    FormEdit => ["Editing tool {0}", "Editando la herramienta {0}", "Werkzeug {0} bearbeiten", "Modification de l'outil {0}", "Modifica dell'utensile {0}", "工具 {0} を編集中", "正在编辑刀具 {0}", "A editar a ferramenta {0}"],
    AddTool => ["Add tool", "Añadir herramienta", "Werkzeug hinzufügen", "Ajouter l'outil", "Aggiungi utensile", "工具を追加", "添加刀具", "Adicionar ferramenta"],
    SaveChanges => ["Apply changes", "Aplicar cambios", "Änderungen übernehmen", "Appliquer les modifications", "Applica le modifiche", "変更を適用", "应用更改", "Aplicar alterações"],
    ClearForm => ["Clear the form", "Vaciar el formulario", "Formular leeren", "Vider le formulaire", "Svuota il modulo", "フォームをクリア", "清空表单", "Limpar o formulário"],
    Edit => ["Edit", "Editar", "Bearbeiten", "Modifier", "Modifica", "編集", "编辑", "Editar"],
    Remove => ["Remove", "Quitar", "Entfernen", "Retirer", "Rimuovi", "削除", "移除", "Remover"],
    NoTools => ["The crib has no tools yet", "El almacén aún no tiene herramientas", "Der Bestand enthält noch keine Werkzeuge", "L'outillage ne contient pas encore d'outils", "Il magazzino non ha ancora utensili", "工具庫にはまだ工具がありません", "刀具库中还没有刀具", "O armazém ainda não tem ferramentas"],
    NoMatch => ["No tool matches the filters", "Ninguna herramienta cumple los filtros", "Kein Werkzeug entspricht den Filtern", "Aucun outil ne correspond aux filtres", "Nessun utensile corrisponde ai filtri", "フィルターに一致する工具はありません", "没有符合筛选条件的刀具", "Nenhuma ferramenta corresponde aos filtros"],
    UseTitle => ["Record the use of tool {0}", "Registrar el uso de la herramienta {0}", "Einsatz von Werkzeug {0} erfassen", "Enregistrer l'utilisation de l'outil {0}", "Registra l'uso dell'utensile {0}", "工具 {0} の使用を記録", "记录刀具 {0} 的使用", "Registar a utilização da ferramenta {0}"],
    AddUse => ["Add to the counters", "Sumar a los contadores", "Zu den Zählern addieren", "Ajouter aux compteurs", "Aggiungi ai contatori", "カウンターに加算", "累加到计数器", "Somar aos contadores"],
    WearGood => ["good ({0} %)", "bien ({0} %)", "gut ({0} %)", "bon ({0} %)", "buono ({0} %)", "良好 ({0} %)", "良好（{0} %）", "bom ({0} %)"],
    WearSoonText => ["replace soon ({0} %)", "cambiar pronto ({0} %)", "bald ersetzen ({0} %)", "à remplacer bientôt ({0} %)", "sostituire presto ({0} %)", "まもなく交換 ({0} %)", "即将更换（{0} %）", "substituir em breve ({0} %)"],
    WearReplaceText => ["REPLACE", "CAMBIAR", "ERSETZEN", "REMPLACER", "SOSTITUIRE", "交換", "更换", "SUBSTITUIR"],
    CalcIntro => ["Starting points to try on a scrap board, not a promise. The numbers come from tools.cfg; change them here to try other values.", "Puntos de partida para probar en una placa de desecho, no una garantía. Los números vienen de tools.cfg; cámbielos aquí para probar otros valores.", "Startwerte zum Ausprobieren auf Restmaterial, kein Versprechen. Die Zahlen stammen aus tools.cfg; hier lassen sie sich zum Testen ändern.", "Points de départ à essayer sur une chute, pas une promesse. Les valeurs viennent de tools.cfg ; modifiez-les ici pour en essayer d'autres.", "Punti di partenza da provare su uno scarto, non una promessa. I numeri vengono da tools.cfg; modificali qui per provarne altri.", "スクラップ板で試すための出発点であり、保証ではありません。数値は tools.cfg から読み込まれ、ここで変更して試せます。", "这些只是在废板上试切的起点，并非保证。数值来自 tools.cfg，可在此修改后试用。", "Pontos de partida para experimentar numa placa de sucata, não uma garantia. Os números vêm de tools.cfg; altere-os aqui para experimentar outros."],
    FromCrib => ["Take the values of a tool of the crib", "Tomar los valores de una herramienta del almacén", "Werte eines Werkzeugs aus dem Bestand übernehmen", "Prendre les valeurs d'un outil de l'outillage", "Prendi i valori di un utensile del magazzino", "工具庫の工具から値を取得", "取用刀具库中某把刀具的值", "Usar os valores de uma ferramenta do armazém"],
    WorkMaterial => ["Material to cut", "Material a cortar", "Zu bearbeitendes Material", "Matière à usiner", "Materiale da lavorare", "加工する材料", "被加工材料", "Material a cortar"],
    MaxRpm => ["Spindle, at most (rpm)", "Husillo, como máximo (rpm)", "Spindel, höchstens (U/min)", "Broche, au plus (tr/min)", "Mandrino, al massimo (giri/min)", "スピンドル最大 (rpm)", "主轴最高转速 (rpm)", "Fuso, no máximo (rpm)"],
    Result => ["Result", "Resultado", "Ergebnis", "Résultat", "Risultato", "結果", "结果", "Resultado"],
    ResRpm => ["Speed", "Velocidad", "Drehzahl", "Vitesse", "Velocità", "回転数", "转速", "Velocidade"],
    ResFeed => ["Feed", "Avance", "Vorschub", "Avance", "Avanzamento", "送り", "进给", "Avanço"],
    ResPlunge => ["Plunge", "Penetración", "Eintauchen", "Plongée", "Affondamento", "突っ込み", "下刀", "Penetração"],
    ResPass => ["Depth of a pass", "Profundidad de pasada", "Zustelltiefe", "Profondeur de passe", "Profondità di passata", "1パスの深さ", "单次切深", "Profundidade de passagem"],
    SpindleLimits => ["The spindle limits the speed", "El husillo limita la velocidad", "Die Spindel begrenzt die Drehzahl", "La broche limite la vitesse", "Il mandrino limita la velocità", "スピンドルが回転数を制限しています", "主轴限制了转速", "O fuso limita a velocidade"],
    PointNote => ["Only a starting point: what a V-bit or an engraver cuts with depends on the depth, try it on a scrap board", "Solo un punto de partida: con qué corta una fresa en V o un grabador depende de la profundidad, pruébelo en una placa de desecho", "Nur ein Startwert: womit ein V-Fräser oder Gravierstichel schneidet, hängt von der Tiefe ab; auf Restmaterial testen", "Seulement un point de départ : ce avec quoi une fraise en V ou un burin coupe dépend de la profondeur, essayez sur une chute", "Solo un punto di partenza: con che cosa taglia una fresa a V o un incisore dipende dalla profondità, provalo su uno scarto", "あくまで出発点です。Vビットや彫刻刀が切削する径は深さによって変わるため、スクラップ板で試してください", "仅为起点：V 形刀或雕刻刀的切削直径取决于切深，请先在废板上试切", "Apenas um ponto de partida: o que uma fresa em V ou um gravador corta depende da profundidade, experimente numa placa de sucata"],
    Parameters => ["Parameters of the calculation", "Parámetros del cálculo", "Parameter der Berechnung", "Paramètres du calcul", "Parametri del calcolo", "計算のパラメータ", "计算参数", "Parâmetros do cálculo"],
    ResetParams => ["Back to the values of tools.cfg", "Volver a los valores de tools.cfg", "Zurück zu den Werten aus tools.cfg", "Revenir aux valeurs de tools.cfg", "Torna ai valori di tools.cfg", "tools.cfg の値に戻す", "恢复为 tools.cfg 的值", "Voltar aos valores de tools.cfg"],
    ParSurface => ["Surface speed (m/min)", "Velocidad de corte (m/min)", "Schnittgeschwindigkeit (m/min)", "Vitesse de coupe (m/min)", "Velocità di taglio (m/min)", "切削速度 (m/min)", "切削速度 (m/min)", "Velocidade de corte (m/min)"],
    ParChip => ["Chip load (fraction of the diameter, per tooth)", "Avance por diente (fracción del diámetro)", "Zahnvorschub (Anteil des Durchmessers)", "Avance par dent (fraction du diamètre)", "Avanzamento per dente (frazione del diametro)", "1刃あたりの送り（直径の割合）", "每齿进给（直径的比例）", "Avanço por dente (fração do diâmetro)"],
    ParWorkingMin => ["V-bit and engraver: smallest working diameter (mm)", "Fresa en V y grabador: diámetro de trabajo mínimo (mm)", "V-Fräser und Gravierstichel: kleinster Arbeitsdurchmesser (mm)", "Fraise en V et burin : plus petit diamètre de travail (mm)", "Fresa a V e incisore: diametro di lavoro minimo (mm)", "Vビット・彫刻刀：最小作業径 (mm)", "V 形刀和雕刻刀：最小工作直径 (mm)", "Fresa em V e gravador: menor diâmetro de trabalho (mm)"],
    ParWorkingMax => ["V-bit and engraver: largest working diameter (mm)", "Fresa en V y grabador: diámetro de trabajo máximo (mm)", "V-Fräser und Gravierstichel: größter Arbeitsdurchmesser (mm)", "Fraise en V et burin : plus grand diamètre de travail (mm)", "Fresa a V e incisore: diametro di lavoro massimo (mm)", "Vビット・彫刻刀：最大作業径 (mm)", "V 形刀和雕刻刀：最大工作直径 (mm)", "Fresa em V e gravador: maior diâmetro de trabalho (mm)"],
    ParMinWorking => ["Smallest diameter the chip load is multiplied by (mm)", "Diámetro mínimo por el que se multiplica el avance por diente (mm)", "Kleinster Durchmesser, mit dem der Zahnvorschub multipliziert wird (mm)", "Plus petit diamètre par lequel l'avance par dent est multipliée (mm)", "Diametro minimo per cui si moltiplica l'avanzamento per dente (mm)", "1刃あたりの送りに掛ける最小径 (mm)", "每齿进给所乘的最小直径 (mm)", "Menor diâmetro pelo qual se multiplica o avanço por dente (mm)"],
    ParDrillPlunge => ["Drill plunge factor", "Factor de penetración de la broca", "Eintauchfaktor des Bohrers", "Facteur de plongée du foret", "Fattore di affondamento della punta", "ドリルの突っ込み係数", "钻头下刀系数", "Fator de penetração da broca"],
    ParPlungeRatio => ["Plunge as a fraction of the feed", "Penetración como fracción del avance", "Eintauchen als Anteil des Vorschubs", "Plongée en fraction de l'avance", "Affondamento come frazione dell'avanzamento", "突っ込みを送りの割合で指定", "下刀占进给的比例", "Penetração como fração do avanço"],
    ParPassFraction => ["Depth of a pass (fraction of the diameter)", "Profundidad de pasada (fracción del diámetro)", "Zustelltiefe (Anteil des Durchmessers)", "Profondeur de passe (fraction du diamètre)", "Profondità di passata (frazione del diametro)", "1パスの深さ（直径の割合）", "单次切深（直径的比例）", "Profundidade de passagem (fração do diâmetro)"],
    ParMaxPass => ["Deepest pass (mm)", "Pasada más profunda (mm)", "Tiefste Zustellung (mm)", "Passe la plus profonde (mm)", "Passata più profonda (mm)", "最大の1パス深さ (mm)", "最大单次切深 (mm)", "Passagem mais profunda (mm)"],
    ParVAngle => ["V-bit: angle when none is given (°)", "Fresa en V: ángulo si no se da ninguno (°)", "V-Fräser: Winkel, wenn keiner angegeben ist (°)", "Fraise en V : angle si aucun n'est donné (°)", "Fresa a V: angolo se non ne è indicato uno (°)", "Vビット：角度の指定がないときの角度 (°)", "V 形刀：未给出角度时使用的角度 (°)", "Fresa em V: ângulo se nenhum for indicado (°)"],
    ParVFlat => ["V-bit: width of the flat tip (mm)", "Fresa en V: ancho de la punta plana (mm)", "V-Fräser: Breite der flachen Spitze (mm)", "Fraise en V : largeur du méplat de la pointe (mm)", "Fresa a V: larghezza della punta piatta (mm)", "Vビット：先端の平らな部分の幅 (mm)", "V 形刀：平头刀尖宽度 (mm)", "Fresa em V: largura da ponta plana (mm)"],
    CutDepth => ["Cut depth, V-bit or engraver (mm, optional)", "Profundidad de corte, fresa en V o grabador (mm, opcional)", "Schnitttiefe, V-Fräser oder Gravierstichel (mm, optional)", "Profondeur de coupe, fraise en V ou burin (mm, facultatif)", "Profondità di taglio, fresa a V o incisore (mm, facoltativo)", "切削深さ、Vビットまたは彫刻刀 (mm、省略可)", "切削深度，V 形刀或雕刻刀 (mm，可选)", "Profundidade de corte, fresa em V ou gravador (mm, opcional)"],
    ResVWidth => ["Width of the cut at that depth", "Ancho del corte a esa profundidad", "Schnittbreite in dieser Tiefe", "Largeur de coupe à cette profondeur", "Larghezza del taglio a quella profondità", "その深さでの切削幅", "该深度下的切削宽度", "Largura do corte a essa profundidade"],
    FormVWidth => ["width of the cut = 2 × depth × tan(angle / 2) + flat = 2 × {0} × tan({1}° / 2) + {2} = {3} mm; the diameter used is {4} mm (at most that of the tool)", "ancho del corte = 2 × profundidad × tan(ángulo / 2) + punta plana = 2 × {0} × tan({1}° / 2) + {2} = {3} mm; el diámetro que se usa es {4} mm (como máximo el de la herramienta)", "Schnittbreite = 2 × Tiefe × tan(Winkel / 2) + Spitzenfläche = 2 × {0} × tan({1}° / 2) + {2} = {3} mm; verwendet wird der Durchmesser {4} mm (höchstens der des Werkzeugs)", "largeur de coupe = 2 × profondeur × tan(angle / 2) + méplat = 2 × {0} × tan({1}° / 2) + {2} = {3} mm ; le diamètre utilisé est {4} mm (au plus celui de l'outil)", "larghezza del taglio = 2 × profondità × tan(angolo / 2) + punta piatta = 2 × {0} × tan({1}° / 2) + {2} = {3} mm; il diametro usato è {4} mm (al massimo quello dell'utensile)", "切削幅 = 2 × 深さ × tan(角度 / 2) + 先端の平らな幅 = 2 × {0} × tan({1}° / 2) + {2} = {3} mm。使用する径は {4} mm（最大で工具の径）", "切削宽度 = 2 × 深度 × tan(角度 / 2) + 平头宽度 = 2 × {0} × tan({1}° / 2) + {2} = {3} mm；使用的直径为 {4} mm（最大不超过刀具直径）", "largura do corte = 2 × profundidade × tan(ângulo / 2) + ponta plana = 2 × {0} × tan({1}° / 2) + {2} = {3} mm; o diâmetro usado é {4} mm (no máximo o da ferramenta)"],
    Formulas => ["Formulas and conditions", "Fórmulas y condiciones", "Formeln und Bedingungen", "Formules et conditions", "Formule e condizioni", "計算式と条件", "公式与条件", "Fórmulas e condições"],
    FormPoint => ["A V-bit or an engraver works at the diameter of its point: the diameter {0} mm is kept between {1} and {2} mm, so {3} mm is used", "Una fresa en V o un grabador trabaja con el diámetro de su punta: el diámetro {0} mm se mantiene entre {1} y {2} mm, así que se usa {3} mm", "Ein V-Fräser oder Gravierstichel arbeitet mit dem Durchmesser seiner Spitze: der Durchmesser {0} mm wird auf {1} bis {2} mm begrenzt, verwendet wird {3} mm", "Une fraise en V ou un burin travaille au diamètre de sa pointe : le diamètre {0} mm est maintenu entre {1} et {2} mm, on utilise donc {3} mm", "Una fresa a V o un incisore lavora con il diametro della punta: il diametro {0} mm viene tenuto tra {1} e {2} mm, quindi si usa {3} mm", "Vビットや彫刻刀は先端の径で切削します。径 {0} mm を {1}〜{2} mm の範囲に収め、{3} mm を使います", "V 形刀和雕刻刀按刀尖直径工作：直径 {0} mm 被限制在 {1} 至 {2} mm 之间，因此使用 {3} mm", "Uma fresa em V ou um gravador trabalha com o diâmetro da ponta: o diâmetro {0} mm é mantido entre {1} e {2} mm, por isso usa-se {3} mm"],
    FormRpm => ["speed = surface speed × 1000 / (π × diameter) = {0} × 1000 / (π × {1}) = {2} rpm", "velocidad = velocidad de corte × 1000 / (π × diámetro) = {0} × 1000 / (π × {1}) = {2} rpm", "Drehzahl = Schnittgeschwindigkeit × 1000 / (π × Durchmesser) = {0} × 1000 / (π × {1}) = {2} U/min", "vitesse = vitesse de coupe × 1000 / (π × diamètre) = {0} × 1000 / (π × {1}) = {2} tr/min", "velocità = velocità di taglio × 1000 / (π × diametro) = {0} × 1000 / (π × {1}) = {2} giri/min", "回転数 = 切削速度 × 1000 / (π × 直径) = {0} × 1000 / (π × {1}) = {2} rpm", "转速 = 切削速度 × 1000 / (π × 直径) = {0} × 1000 / (π × {1}) = {2} rpm", "velocidade = velocidade de corte × 1000 / (π × diâmetro) = {0} × 1000 / (π × {1}) = {2} rpm"],
    CondSpindleLimit => ["The spindle turns at most {0} rpm and the material asks for {1} rpm: the speed is lowered to {0} rpm and the feed goes down with it", "El husillo gira como máximo a {0} rpm y el material pide {1} rpm: se baja la velocidad a {0} rpm y el avance baja con ella", "Die Spindel dreht höchstens mit {0} U/min, das Material verlangt {1} U/min: die Drehzahl wird auf {0} U/min gesenkt, und der Vorschub sinkt mit", "La broche tourne à {0} tr/min au plus et la matière demande {1} tr/min : la vitesse est abaissée à {0} tr/min et l'avance baisse avec elle", "Il mandrino gira al massimo a {0} giri/min e il materiale chiede {1} giri/min: la velocità scende a {0} giri/min e l'avanzamento scende con essa", "スピンドルは最大 {0} rpm、材料は {1} rpm を要求します。回転数を {0} rpm に下げ、送りも一緒に下がります", "主轴最高 {0} rpm，而材料需要 {1} rpm：转速降至 {0} rpm，进给随之降低", "O fuso roda no máximo a {0} rpm e o material pede {1} rpm: a velocidade desce para {0} rpm e o avanço desce com ela"],
    CondSpindleFree => ["The spindle can turn that fast ({0} rpm at most): the speed of the material, {1} rpm, is used", "El husillo puede girar tan rápido (máximo {0} rpm): se usa la velocidad del material, {1} rpm", "Die Spindel schafft diese Drehzahl (höchstens {0} U/min): die Drehzahl des Materials, {1} U/min, wird verwendet", "La broche peut tourner aussi vite ({0} tr/min au plus) : on utilise la vitesse de la matière, {1} tr/min", "Il mandrino può girare così veloce ({0} giri/min al massimo): si usa la velocità del materiale, {1} giri/min", "スピンドルはその回転数まで出せます（最大 {0} rpm）。材料の回転数 {1} rpm を使います", "主轴可以达到该转速（最高 {0} rpm）：采用材料的转速 {1} rpm", "O fuso consegue rodar tão depressa (no máximo {0} rpm): usa-se a velocidade do material, {1} rpm"],
    FormFeed => ["feed = speed × flutes × chip fraction × diameter = {0} × {1} × {2} × {3} = {4} mm/min", "avance = velocidad × labios × fracción de viruta × diámetro = {0} × {1} × {2} × {3} = {4} mm/min", "Vorschub = Drehzahl × Schneiden × Spanungsanteil × Durchmesser = {0} × {1} × {2} × {3} = {4} mm/min", "avance = vitesse × dents × fraction de copeau × diamètre = {0} × {1} × {2} × {3} = {4} mm/min", "avanzamento = velocità × taglienti × frazione di truciolo × diametro = {0} × {1} × {2} × {3} = {4} mm/min", "送り = 回転数 × 刃数 × 切りくず比 × 直径 = {0} × {1} × {2} × {3} = {4} mm/min", "进给 = 转速 × 刃数 × 切屑比 × 直径 = {0} × {1} × {2} × {3} = {4} mm/min", "avanço = velocidade × dentes × fração de apara × diâmetro = {0} × {1} × {2} × {3} = {4} mm/min"],
    FormPlungeDrill => ["plunge = speed × {0} × diameter = {1} × {0} × {2} = {3} mm/min", "penetración = velocidad × {0} × diámetro = {1} × {0} × {2} = {3} mm/min", "Eintauchen = Drehzahl × {0} × Durchmesser = {1} × {0} × {2} = {3} mm/min", "plongée = vitesse × {0} × diamètre = {1} × {0} × {2} = {3} mm/min", "affondamento = velocità × {0} × diametro = {1} × {0} × {2} = {3} mm/min", "突っ込み = 回転数 × {0} × 直径 = {1} × {0} × {2} = {3} mm/min", "下刀 = 转速 × {0} × 直径 = {1} × {0} × {2} = {3} mm/min", "penetração = velocidade × {0} × diâmetro = {1} × {0} × {2} = {3} mm/min"],
    FormPlunge => ["plunge = feed × {0} = {1} × {0} = {2} mm/min", "penetración = avance × {0} = {1} × {0} = {2} mm/min", "Eintauchen = Vorschub × {0} = {1} × {0} = {2} mm/min", "plongée = avance × {0} = {1} × {0} = {2} mm/min", "affondamento = avanzamento × {0} = {1} × {0} = {2} mm/min", "突っ込み = 送り × {0} = {1} × {0} = {2} mm/min", "下刀 = 进给 × {0} = {1} × {0} = {2} mm/min", "penetração = avanço × {0} = {1} × {0} = {2} mm/min"],
    FormPass => ["depth of a pass = diameter × {0}, at most {1} mm = {2} mm", "profundidad de pasada = diámetro × {0}, como máximo {1} mm = {2} mm", "Zustelltiefe = Durchmesser × {0}, höchstens {1} mm = {2} mm", "profondeur de passe = diamètre × {0}, au plus {1} mm = {2} mm", "profondità di passata = diametro × {0}, al massimo {1} mm = {2} mm", "1パスの深さ = 直径 × {0}、最大 {1} mm = {2} mm", "单次切深 = 直径 × {0}，最大 {1} mm = {2} mm", "profundidade de passagem = diâmetro × {0}, no máximo {1} mm = {2} mm"],
    CondDrillPass => ["A drill goes through in one pass: there is no depth of a pass", "Una broca atraviesa de una vez: no hay profundidad de pasada", "Ein Bohrer geht in einem Zug durch: es gibt keine Zustelltiefe", "Un foret traverse en une seule passe : pas de profondeur de passe", "Una punta passa da parte a parte in una sola passata: non c'è profondità di passata", "ドリルは1回で貫通するため、1パスの深さはありません", "钻头一次钻透，因此没有单次切深", "Uma broca atravessa de uma só vez: não há profundidade de passagem"],
    KindDrill => ["Drill", "Broca", "Bohrer", "Foret", "Punta", "ドリル", "钻头", "Broca"],
    KindEndMill => ["End mill", "Fresa", "Schaftfräser", "Fraise", "Fresa", "エンドミル", "立铣刀", "Fresa"],
    KindVBit => ["V-bit", "Fresa en V", "V-Fräser", "Fraise en V", "Fresa a V", "Vビット", "V 形刀", "Fresa em V"],
    KindEngraver => ["Engraver", "Grabador", "Gravierstichel", "Burin", "Incisore", "彫刻刀", "雕刻刀", "Gravador"],
    KindLaser => ["Laser", "Láser", "Laser", "Laser", "Laser", "レーザー", "激光", "Laser"],
    KindNozzle => ["Nozzle", "Boquilla", "Düse", "Buse", "Ugello", "ノズル", "喷嘴", "Bico"],
    MatFr4 => ["FR4", "FR4", "FR4", "FR4", "FR4", "FR4", "FR4", "FR4"],
    MatAluminium => ["Aluminium", "Aluminio", "Aluminium", "Aluminium", "Alluminio", "アルミニウム", "铝", "Alumínio"],
    MatAcrylic => ["Acrylic", "Acrílico", "Acryl", "Acrylique", "Acrilico", "アクリル", "亚克力", "Acrílico"],
    MatWood => ["Wood", "Madera", "Holz", "Bois", "Legno", "木材", "木材", "Madeira"],
    MatBrass => ["Brass", "Latón", "Messing", "Laiton", "Ottone", "真鍮", "黄铜", "Latão"],
    Ready => ["Ready", "Listo", "Bereit", "Prêt", "Pronto", "準備完了", "就绪", "Pronto"],
    StatusOpened => ["Opened {0}: {1} tools", "Abierto {0}: {1} herramientas", "{0} geöffnet: {1} Werkzeuge", "{0} ouvert : {1} outils", "Aperto {0}: {1} utensili", "{0} を開きました：工具 {1} 本", "已打开 {0}：{1} 把刀具", "Aberto {0}: {1} ferramentas"],
    StatusSaved => ["Saved {0}: {1} tools", "Guardado {0}: {1} herramientas", "{0} gespeichert: {1} Werkzeuge", "{0} enregistré : {1} outils", "Salvato {0}: {1} utensili", "{0} を保存しました：工具 {1} 本", "已保存 {0}：{1} 把刀具", "Guardado {0}: {1} ferramentas"],
    StatusSavedBackup => ["Saved {0}: {1} tools (the previous file is kept as {0}.bak)", "Guardado {0}: {1} herramientas (el archivo anterior queda como {0}.bak)", "{0} gespeichert: {1} Werkzeuge (die vorherige Datei bleibt als {0}.bak erhalten)", "{0} enregistré : {1} outils (le fichier précédent est conservé sous {0}.bak)", "Salvato {0}: {1} utensili (il file precedente resta come {0}.bak)", "{0} を保存しました：工具 {1} 本（以前のファイルは {0}.bak として残してあります）", "已保存 {0}：{1} 把刀具（原文件保留为 {0}.bak）", "Guardado {0}: {1} ferramentas (o ficheiro anterior fica como {0}.bak)"],
    StatusRestored => ["Restored {0} from its backup: {1} tools; whatever was saved after that backup is not in it (the file that was there is kept as {0}.damaged)", "{0} restaurado desde su copia: {1} herramientas; lo guardado después de esa copia no está en él (el archivo que había queda como {0}.damaged)", "{0} aus der Sicherung wiederhergestellt: {1} Werkzeuge; was nach dieser Sicherung gespeichert wurde, fehlt darin (die vorherige Datei bleibt als {0}.damaged erhalten)", "{0} restauré depuis sa copie : {1} outils ; ce qui a été enregistré après cette copie n'y figure pas (le fichier précédent est conservé sous {0}.damaged)", "{0} ripristinato dalla copia: {1} utensili; quanto salvato dopo quella copia non c'è (il file precedente resta come {0}.damaged)", "{0} をバックアップから復元しました：工具 {1} 本。バックアップ後に保存した内容は含まれません（元のファイルは {0}.damaged として残してあります）", "已从备份恢复 {0}：{1} 把刀具；备份之后保存的内容不在其中（原文件保留为 {0}.damaged）", "{0} restaurado a partir da cópia: {1} ferramentas; o que foi guardado depois dessa cópia não está nele (o ficheiro anterior fica como {0}.damaged)"],
    StatusNewCrib => ["A new empty crib: write the file name and save", "Almacén nuevo y vacío: escriba el nombre del archivo y guarde", "Neuer leerer Bestand: Dateinamen eintragen und speichern", "Nouvel outillage vide : écrivez le nom du fichier et enregistrez", "Nuovo magazzino vuoto: scrivi il nome del file e salva", "空の新しい工具庫です。ファイル名を入力して保存してください", "已新建空刀具库：请输入文件名并保存", "Armazém novo e vazio: escreva o nome do ficheiro e guarde"],
    StatusAdded => ["Tool {1} added: {0}", "Herramienta {1} añadida: {0}", "Werkzeug {1} hinzugefügt: {0}", "Outil {1} ajouté : {0}", "Utensile {1} aggiunto: {0}", "工具 {1} を追加しました：{0}", "已添加刀具 {1}：{0}", "Ferramenta {1} adicionada: {0}"],
    StatusUpdated => ["Tool {1} changed: {0}", "Herramienta {1} modificada: {0}", "Werkzeug {1} geändert: {0}", "Outil {1} modifié : {0}", "Utensile {1} modificato: {0}", "工具 {1} を変更しました：{0}", "已修改刀具 {1}：{0}", "Ferramenta {1} alterada: {0}"],
    StatusRemoved => ["Tool {1} removed: {0}", "Herramienta {1} quitada: {0}", "Werkzeug {1} entfernt: {0}", "Outil {1} retiré : {0}", "Utensile {1} rimosso: {0}", "工具 {1} を削除しました：{0}", "已移除刀具 {1}：{0}", "Ferramenta {1} removida: {0}"],
    StatusUsed => ["Tool {0}: {1}", "Herramienta {0}: {1}", "Werkzeug {0}: {1}", "Outil {0} : {1}", "Utensile {0}: {1}", "工具 {0}：{1}", "刀具 {0}：{1}", "Ferramenta {0}: {1}"],
    StatusImported => ["Imported {0}: {1} tools (not saved yet)", "Importado {0}: {1} herramientas (aún sin guardar)", "{0} importiert: {1} Werkzeuge (noch nicht gespeichert)", "{0} importé : {1} outils (pas encore enregistré)", "Importato {0}: {1} utensili (non ancora salvato)", "{0} を読み込みました：工具 {1} 本（未保存）", "已导入 {0}：{1} 把刀具（尚未保存）", "Importado {0}: {1} ferramentas (ainda por guardar)"],
    StatusExported => ["Exported {0}: {1} tools", "Exportado {0}: {1} herramientas", "{0} exportiert: {1} Werkzeuge", "{0} exporté : {1} outils", "Esportato {0}: {1} utensili", "{0} に書き出しました：工具 {1} 本", "已导出 {0}：{1} 把刀具", "Exportado {0}: {1} ferramentas"],
    VerdictInconclusive => ["Inconclusive: the table of needs has no row, so this is not a pass", "No concluyente: la tabla de necesidades no tiene ninguna fila, así que esto no es un aprobado", "Nicht schlüssig: die Bedarfstabelle hat keine Zeile, daher ist die Prüfung nicht bestanden", "Non concluant : le tableau des besoins n'a aucune ligne, ce n'est donc pas une réussite", "Non conclusivo: la tabella dei fabbisogni non ha righe, quindi la verifica non è superata", "判定できません：必要品の表に行がないため、合格ではありません", "无法定论：需求表没有任何行，因此不能算通过", "Inconclusivo: a tabela de necessidades não tem nenhuma linha, por isso isto não é uma aprovação"],
    StatusFailed => ["Error: {0}", "Error: {0}", "Fehler: {0}", "Erreur : {0}", "Errore: {0}", "エラー：{0}", "错误：{0}", "Erro: {0}"],
    StatusBadSettings => ["The settings file is not valid, the defaults are used: {0}", "El archivo de ajustes no es válido, se usan los valores por defecto: {0}", "Die Einstellungsdatei ist ungültig, die Standardwerte werden verwendet: {0}", "Le fichier de réglages n'est pas valide, les valeurs par défaut sont utilisées : {0}", "Il file delle impostazioni non è valido, si usano i valori predefiniti: {0}", "設定ファイルが無効なため、既定値を使用します：{0}", "设置文件无效，使用默认值：{0}", "O ficheiro de definições não é válido, usam-se os valores predefinidos: {0}"],
    StatusNeedFile => ["Write the name of the file", "Escriba el nombre del archivo", "Geben Sie den Dateinamen ein", "Écrivez le nom du fichier", "Scrivi il nome del file", "ファイル名を入力してください", "请输入文件名", "Escreva o nome do ficheiro"],
    StatusNoSelection => ["Choose a tool first", "Elija primero una herramienta", "Wählen Sie zuerst ein Werkzeug", "Choisissez d'abord un outil", "Scegli prima un utensile", "先に工具を選んでください", "请先选择一把刀具", "Escolha primeiro uma ferramenta"],
    StatusExists => ["{0}: already exists; nothing was overwritten (tick the box to replace it)", "{0}: ya existe; no se ha sobrescrito nada (marque la casilla para reemplazarlo)", "{0}: existiert bereits; nichts wurde überschrieben (Kästchen zum Ersetzen anhaken)", "{0} : existe déjà ; rien n'a été écrasé (cochez la case pour le remplacer)", "{0}: esiste già; non è stato sovrascritto nulla (spunta la casella per sostituirlo)", "{0}：すでに存在します。何も上書きしていません（置き換えるにはチェックを入れてください）", "{0}：已存在，未覆盖任何内容（勾选复选框可替换）", "{0}: já existe; nada foi substituído (marque a caixa para o substituir)"],
    Browse => ["Browse...", "Examinar...", "Durchsuchen...", "Parcourir...", "Sfoglia...", "参照...", "浏览...", "Procurar..."],
    OpenCribTitle => ["Open a crib file", "Abrir un archivo del almacén", "Werkzeugdatei öffnen", "Ouvrir un fichier d'outillage", "Apri un file del magazzino utensili", "工具庫ファイルを開く", "打开刀具库文件", "Abrir um ficheiro do armazém"],
    OpenCsvTitle => ["Choose a CSV table", "Elegir una tabla CSV", "CSV-Tabelle wählen", "Choisir un tableau CSV", "Scegli una tabella CSV", "CSV 表を選ぶ", "选择 CSV 表格", "Escolher uma tabela CSV"],
    Up => ["Up", "Subir", "Hoch", "Dossier parent", "Su", "上へ", "上一级", "Subir"],
    AllFiles => ["All files", "Todos los archivos", "Alle Dateien", "Tous les fichiers", "Tutti i file", "すべてのファイル", "所有文件", "Todos os ficheiros"],
    EmptyFolder => ["No files of this kind here", "No hay archivos de este tipo aquí", "Hier gibt es keine Dateien dieser Art", "Aucun fichier de ce type ici", "Nessun file di questo tipo qui", "この種類のファイルはありません", "此处没有这类文件", "Não há ficheiros deste tipo aqui"],
    Cancel => ["Cancel", "Cancelar", "Abbrechen", "Annuler", "Annulla", "キャンセル", "取消", "Cancelar"],
}

impl Msg {
    /// The text in a language.
    pub fn tr(self, lang: Lang) -> &'static str {
        self.words()[lang.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sentence_has_a_text_in_each_of_the_eight_languages() {
        for m in Msg::ALL {
            for l in Lang::ALL {
                assert!(!m.tr(l).trim().is_empty(), "{m:?} in {}", l.code());
            }
        }
    }

    #[test]
    fn the_list_of_sentences_has_no_repeats() {
        for (i, a) in Msg::ALL.iter().enumerate() {
            assert!(!Msg::ALL[i + 1..].contains(a), "{a:?} is listed twice");
        }
    }

    #[test]
    fn a_template_has_the_same_places_in_every_language() {
        for m in Msg::ALL {
            let places = |l: Lang| {
                (0..6)
                    .map(|k| m.tr(l).matches(&format!("{{{k}}}")).count())
                    .collect::<Vec<usize>>()
            };
            for l in Lang::ALL {
                assert_eq!(places(l), places(Lang::En), "{m:?} in {}", l.code());
            }
        }
    }

    #[test]
    fn the_places_that_are_filled_are_all_the_places_there_are() {
        for m in Msg::ALL {
            for l in Lang::ALL {
                let text = fill(m.tr(l), &["a", "b", "c", "d", "e", "f"]);
                assert!(
                    !text.contains('{') && !text.contains('}'),
                    "{m:?} in {}",
                    l.code()
                );
            }
        }
    }

    #[test]
    fn the_order_of_the_languages_matches_the_lists() {
        for (k, l) in Lang::ALL.into_iter().enumerate() {
            assert_eq!(l.index(), k);
        }
        assert_eq!(Msg::Save.tr(Lang::Es), "Guardar");
        assert_eq!(Msg::Open.tr(Lang::De), "Öffnen");
        assert_eq!(Msg::Save.tr(Lang::Pt), "Guardar");
        assert_eq!(Msg::TabTools.tr(Lang::En), "Tools");
    }

    #[test]
    fn the_portuguese_is_not_the_brazilian() {
        let pt = |m: Msg| m.tr(Lang::Pt);
        assert!(pt(Msg::CribFile).contains("Ficheiro"));
        assert!(pt(Msg::StatusSaved).contains("Guardado"));
        assert!(!pt(Msg::StatusSaved).contains("Salvo"));
        assert!(!pt(Msg::CribFile).contains("Arquivo"));
    }

    #[test]
    fn a_language_is_found_from_the_code_of_the_system() {
        assert_eq!(Lang::from_code("es_ES.UTF-8"), Some(Lang::Es));
        assert_eq!(Lang::from_code("PT-pt"), Some(Lang::Pt));
        assert_eq!(Lang::from_code("ja"), Some(Lang::Ja));
        assert_eq!(Lang::from_code("xx"), None);
        assert_eq!(Lang::from_code(""), None);
    }

    #[test]
    fn the_places_of_a_template_are_filled() {
        assert_eq!(fill("{1} and {0}", &["a", "b"]), "b and a");
        assert_eq!(fill("none", &["a"]), "none");
    }
}
