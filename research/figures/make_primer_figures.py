"""解説用の図を draw.io で開ける SVG として書き出す。

使い方: python make_primer_figures.py <出力ディレクトリ>

同じ指定から SVG と mxfile の両方を組み立てる。片方だけを手で直すと、
draw.io で開いた図と画面に出る図が食い違う。1つの指定から両方を出す。

出力は `<名前>.drawio.svg` である。SVG の `content` 属性に mxfile を埋める。
draw.io はこの属性を読んで編集できる状態で開く。

描き方の規約は `skills/figures/SKILL.md` にある。要点は3つである。
線と文字は `currentColor` とし、明暗の切り替えに追従させる。矢印には言葉を置く。
説明の文は図の中に入れず、キャプションへ置く。
"""

import html
import pathlib
import sys

LANG = "ja"
FONT_JA = "'Hiragino Sans','Noto Sans JP','Yu Gothic',sans-serif"
FONT_EN = "'Inter','Helvetica Neue',Arial,sans-serif"


def font():
    return FONT_JA if LANG == "ja" else FONT_EN


# 図の中の文字列。日本語の文字列から英語を引く。
# 幾何は2つの言語で共有するため、英語は箱に収まる長さに保つ。
EN = {
    "入力と2種類の出力": "Input and two kinds of output",
    "1ファイル": "one file",
    "1回だけ実行": "run once",
    "修正する箇所": "Where to edit",
    "docs/a.md:12:8 この語を置き換える": "docs/a.md:12:8 replace this word",
    "書き直しの方針": "How to revise",
    "箇条書きを地の文に戻す": "turn lists back into prose",
    "読む": "reads",
    "行と列を持つ": "line + col",
    "文書全体": "whole doc",
    "位置を持つ指摘は最大20件に切る": "Findings with a position are capped at 20",
    "指標は数値ではなく指示文へ変換する": "Metrics become instructions, not numbers",
    "形態素への分割と語種": "Splitting into morphemes, and word origin",
    "設定を読み、検査する": "設定を読み、検査する",
    "入力。語の間に空白が無い": "Input. No space between words",
    "形態素解析": "tokenize",
    "漢語の割合（漢語率）は、色を付けた自立語の数から求める": "The kango ratio counts the coloured content words",
    "読点と助詞は自立語ではないため、母数に入らない": "Particles and commas are not content words, so they are left out",
    "連用中止を切る": "Cutting the conjunctive form",
    "連用形で2つの節をつなぐ": "two clauses joined by the form",
    "設定を読む。検査する": "設定を読む。検査する",
    "句点で切る": "cut",
    "設定を読んだ後に検査する": "設定を読んだ後に検査する",
    "関係を示す語を置く": "a relation word restores it",
    "関係が消える": "relation lost",
    "切ると2文の関係が本文から消える。条件なら": "Cutting drops the relation between the two sentences.",
    "「場合は」、目的なら「ために」を置き直す。": "Put it back: 場合は for a condition, ために for a purpose.",
    "この種類の語を関係を示す語と呼ぶ。": "Words of this kind are called relation words.",
    "規則の採否の判定": "Deciding whether a rule ships",
    "規則の候補": "A candidate rule",
    "直感または文献": "a hunch or a paper",
    "人間のコーパス": "Human corpus",
    "693文書に当てる": "693 documents",
    "[rejected] へ記録": "Recorded in [rejected]",
    "再導入を禁じる": "never proposed again",
    "閾値を較正して採用": "Calibrated and shipped",
    "型ごとに調整する": "tuned per doctype",
    "測る": "measure",
    "発火率 85%": "fires on 85%",
    "発火率 17%": "fires on 17%",
    "人間の文書で発火する規則は、": "A rule that fires on human writing",
    "AI を見分ける規則ではなく、": "does not tell AI apart.",
    "書き手を妨げる規則である。": "It gets in the writer's way.",
    "閾値の位置": "Where the threshold sits",
    "人間の文書": "Human writing",
    "閾値 0.60": "threshold 0.60",
    "この間に置く": "put it here",
    "AI の文書": "AI writing",
    "上端": "upper end",
    "下端": "lower end",
    "例は語彙の多様度（MATTR）である。2つの範囲が重なる指標は、": "The example is lexical diversity (MATTR). Where the two ranges overlap,",
    "閾値をどこに置いても人間の文書を不合格にする。だから採らない。": "no threshold spares human writing, so the metric is not adopted.",
    "計測の対象の分離": "Separating what each check reads",
    "見出しのブロック": "Heading blocks",
    "地の文のブロック": "Prose blocks",
    "箇条書きのブロック": "List blocks",
    "見出しの規則。体言止め": "Heading rules. Noun-phrase endings",
    "語彙の指標。漢語率": "Vocabulary metrics. Kango ratio",
    "文構造の指標。連用中止": "Sentence metrics. Conjunctive form",
    "見出し": "headings",
    "地の文": "prose",
    "箇条書き": "lists",
    "文構造の指標は地の文だけを読む。箇条書きを除外すると、": "Sentence metrics read prose alone. Dropping the lists would remove",
    "箇条書きが主体の文書では本文の8割以上が母数から消える。": "over 80% of the body in a document written mostly as lists.",
    "三層を通る段落": "One paragraph through three layers",
    "任意。読ませる": "optional. read it",
    "初稿": "First draft",
    "書き手が書く": "by the writer",
    "推奨。問う": "advised. asks",
    "必須。判定": "required. gate",
    "語と文の選択": "Choice of words",
    "指示で動く": "instructions move",
    "地の文と箇条書きの比率": "Prose-to-list ratio",
    "指示ごとに別の方向へ動く": "each instruction moves it elsewhere",
    "指針を渡す": "hand over",
    "書いた直後": "on write",
    "意図を確認": "ask intent",
    "動かせる": "movable",
    "動かせない": "not movable",
    "構造の指標は指示では管理できない。だから hooks と check が要る。": "Structure cannot be managed by instructions, which is why hooks and check exist.",
    "文書の作成の流れ": "How a document gets written",
    "節と問いと意図": "sections + intent",
    "人の承認": "Approval",
    "構成を固める": "settled",
    "守る制約": "constraints",
    "執筆と hook": "Writing and hooks",
    "直後に問う": "asks on write",
    "1回だけ": "once only",
    "修正": "Revision",
    "1回でまとめる": "all in one pass",
    "出す": "emits",
    "承認の後": "approved",
    "渡す": "hands over",
    "書き終えたら": "when written",
    "一覧で返る": "one list",
    "check と修正を繰り返さない。": "Do not loop between check and revision.",
    "2回目は確認のためだけに使う。": "The second run is for confirmation only.",
    "指示で動くものと動かないもの": "What instructions move, and what they do not",
    "執筆前の指示": "Instruction",
    "3組の語を渡す": "three word pairs",
    "記録 → ログ": "記録 → ログ",
    "14件から1件へ": "14 occurrences down to 1",
    "関係を示す語": "Relation words",
    "8.5% から 10.5% へ": "8.5% up to 10.5%",
    "漢語率": "Kango ratio",
    "0.5135 から 0.5000": "0.5135 to 0.5000",
    "一文の字数": "Characters per sentence",
    "27字のまま": "still 27",
    "動く": "moves",
    "動かない": "does not move",
    "同じ原因": "same cause",
    "動かない2つは、従属節を含む": "The two that do not move come from",
    "複文を作れないことに由来する。": "no subordinate clauses are built.",
    "辞書への依存の境界": "Where the dictionary dependency stops",
    "規則と指標": "Rules and metrics",
    "20以上のモジュール": "20 or more modules",
    "Morphology トレイト": "Morphology trait",
    "境界はここ": "the boundary is here",
    "辞書を同梱": "bundles a dictionary",
    "辞書なしのビルド": "Build without a dictionary",
    "本体を検証できる": "the core can still be tested",
    "この型だけ": "trait only",
    "差し替え可": "swappable",
    "既定の形": "the default",
    "素性の順序が変わると、": "If the feature order changes,",
    "語種の判定が静かに壊れる。": "word origin breaks in silence.",
    "設定": "設定",
    "漢": "kango",
    "を": "を",
    "読み": "読み",
    "和": "wago",
    "検査": "検査",
    "する": "する",
}


def t(text):
    """図に出す文字列を今の言語へ直す。"""
    if LANG == "ja":
        return text
    return EN.get(text, text)

# 意味を持つ要素にだけ色を使う。明地と暗地の両方で読める中間の色を選ぶ。
ACCENT = "#6366f1"
STOP = "#dc2626"
LINE = 18  # 行送り
FILL_OPACITY = "0.06"


def text_width(text, size):
    """文字列の描画幅の見積り。全角は字送り1.0、半角は0.56で数える。

    重なりの検査に使う。実測ではなく見積りであるため、余白を広く取る。
    """
    wide = sum(1 for c in text if ord(c) > 0x2E80)
    narrow = len(text) - wide
    return size * (wide + narrow * 0.56)


def overlaps(a, b, margin=0):
    ax, ay, aw, ah = a
    bx, by, bw, bh = b
    return (
        ax < bx + bw + margin
        and bx < ax + aw + margin
        and ay < by + bh + margin
        and by < ay + ah + margin
    )


class Figure:
    """箱と矢印と小さな注記からなる1枚の図。"""

    def __init__(self, name, width, height, title):
        title = t(title)
        self.name = name
        self.width = width
        self.height = height
        self.title = title
        self.nodes = []
        self.edges = []
        self.notes = []

    def box(self, nid, x, y, w, h, lines, tone="plain"):
        lines = [t(l) for l in lines]
        self.nodes.append((nid, x, y, w, h, lines, tone))

    def edge(self, src, dst, label="", dashed=False, tone="plain", side=None):
        label = t(label)
        self.edges.append((src, dst, label, dashed, tone, side))

    def note(self, x, y, text, anchor="start", size=12):
        text = t(text)
        """図の中の短い注記。説明の文はキャプションへ置く。"""
        self.notes.append((x, y, text, anchor, size))

    def _node(self, nid):
        for n in self.nodes:
            if n[0] == nid:
                return n
        raise KeyError(nid)

    def _ends(self, src, dst, side):
        _, sx, sy, sw, sh, *_ = self._node(src)
        _, dx, dy, dw, dh, *_ = self._node(dst)
        scx, scy, dcx, dcy = sx + sw / 2, sy + sh / 2, dx + dw / 2, dy + dh / 2
        vertical = side == "v" or (side is None and abs(dcy - scy) >= abs(dcx - scx))
        if vertical:
            if dcy > scy:
                return (scx, sy + sh), (dcx, dy)
            return (scx, sy), (dcx, dy + dh)
        if dcx > scx:
            return (sx + sw, scy), (dx, dcy)
        return (sx, scy), (dx + dw, dcy)

    def _stroke(self, tone):
        return {"plain": "currentColor", "accent": ACCENT, "stop": STOP}[tone]

    def _label_at(self, x1, y1, x2, y2):
        """矢印の文字の位置。線の上には置かない。

        線と文字が重なると、どちらも読めなくなる。横向きの矢印では線の上側へ、
        縦向きの矢印では線の右側へ逃がす。
        """
        mx, my = (x1 + x2) / 2, (y1 + y2) / 2
        if abs(x2 - x1) >= abs(y2 - y1):
            return mx, my - 7, "middle"
        return mx + 9, my + 4, "start"

    def _label_box(self, x1, y1, x2, y2, label):
        lx, ly, anchor = self._label_at(x1, y1, x2, y2)
        w = text_width(label, 12)
        x = lx - w / 2 if anchor == "middle" else lx
        return (x, ly - 12, w, 16)

    def validate(self):
        """重なりと溢れを検査する。見ずに作るため、幾何を機械で確かめる。"""
        bad = []
        for nid, x, y, w, h, lines, _ in self.nodes:
            for i, line in enumerate(lines):
                need = text_width(line, 13 if i == 0 else 12) + 16
                if need > w:
                    bad.append(f"{self.name}: 箱 {nid} から文字が溢れる（{line}）")
            if (len(lines) - 1) * LINE + 22 > h:
                bad.append(f"{self.name}: 箱 {nid} の高さが行数に足りない")
        rects = [(n[1], n[2], n[3], n[4]) for n in self.nodes]
        for i, a in enumerate(rects):
            for b in rects[i + 1 :]:
                if overlaps(a, b):
                    bad.append(f"{self.name}: 箱が重なる {a} {b}")
        labels = []
        for src, dst, label, _d, _t, side in self.edges:
            if not label:
                continue
            (x1, y1), (x2, y2) = self._ends(src, dst, side)
            labels.append((label, self._label_box(x1, y1, x2, y2, label)))
        for label, box in labels:
            for nid, bx, by, bw, bh, *_ in self.nodes:
                if overlaps(box, (bx, by, bw, bh)):
                    bad.append(f"{self.name}: 矢印の文字 {label} が箱 {nid} に重なる")
        for i, (la, ba) in enumerate(labels):
            for lb, bb in labels[i + 1 :]:
                if overlaps(ba, bb):
                    bad.append(f"{self.name}: 矢印の文字が重なる {la} {lb}")
        for x, y, text, anchor, size in self.notes:
            w = text_width(text, size)
            nx = x - w / 2 if anchor == "middle" else x
            box = (nx, y - size, w, size + 4)
            if nx + w > self.width or y > self.height:
                bad.append(f"{self.name}: 注記が枠の外へ出る（{text}）")
            for nid, bx, by, bw, bh, *_ in self.nodes:
                if overlaps(box, (bx, by, bw, bh)):
                    bad.append(f"{self.name}: 注記 {text} が箱 {nid} に重なる")
        return bad

    def svg(self):
        # XML 宣言を書かない。図は HTML の本文へ直に展開するため、宣言が
        # 本文の途中へ現れる。SVG の仕様では宣言は必須ではなく、draw.io も
        # 宣言の無いファイルを開ける。
        out = [
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.width}" '
            f'height="{self.height}" viewBox="0 0 {self.width} {self.height}" '
            f'role="img" aria-label="{html.escape(self.title)}" '
            f'font-family="{font()}" '
            f'content="{html.escape(self.mxfile(), quote=True)}">',
            f"<title>{html.escape(self.title)}</title>",
            "<defs>",
            '<marker id="h" markerWidth="9" markerHeight="7" refX="8" refY="3.5" '
            'orient="auto"><path d="M0,0 L9,3.5 L0,7 z" fill="currentColor"/></marker>',
            f'<marker id="ha" markerWidth="9" markerHeight="7" refX="8" refY="3.5" '
            f'orient="auto"><path d="M0,0 L9,3.5 L0,7 z" fill="{ACCENT}"/></marker>',
            f'<marker id="hs" markerWidth="9" markerHeight="7" refX="8" refY="3.5" '
            f'orient="auto"><path d="M0,0 L9,3.5 L0,7 z" fill="{STOP}"/></marker>',
            "</defs>",
        ]
        marker = {"plain": "h", "accent": "ha", "stop": "hs"}
        for src, dst, label, dashed, tone, side in self.edges:
            (x1, y1), (x2, y2) = self._ends(src, dst, side)
            dash = ' stroke-dasharray="5 4"' if dashed else ""
            out.append(
                f'<line x1="{x1:.0f}" y1="{y1:.0f}" x2="{x2:.0f}" y2="{y2:.0f}" '
                f'stroke="{self._stroke(tone)}" stroke-width="1.5" '
                f'marker-end="url(#{marker[tone]})"{dash}/>'
            )
            if label:
                lx, ly, anchor = self._label_at(x1, y1, x2, y2)
                out.append(
                    f'<text x="{lx:.0f}" y="{ly:.0f}" text-anchor="{anchor}" '
                    f'font-size="12" fill="{self._stroke(tone)}">{html.escape(label)}</text>'
                )
        for nid, x, y, w, h, lines, tone in self.nodes:
            stroke = self._stroke(tone)
            out.append(
                f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" '
                f'fill="currentColor" fill-opacity="{FILL_OPACITY}" '
                f'stroke="{stroke}" stroke-width="1.5"/>'
            )
            top = y + h / 2 - (len(lines) - 1) * LINE / 2 + 4
            for i, line in enumerate(lines):
                size = 13 if i == 0 else 12
                opacity = "1" if i == 0 else "0.75"
                out.append(
                    f'<text x="{x + w / 2}" y="{top + i * LINE:.0f}" '
                    f'text-anchor="middle" font-size="{size}" fill="{stroke}" '
                    f'fill-opacity="{opacity}">{html.escape(line)}</text>'
                )
        for x, y, text, anchor, size in self.notes:
            out.append(
                f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-size="{size}" '
                f'fill="currentColor" fill-opacity="0.75">{html.escape(text)}</text>'
            )
        out.append("</svg>")
        return "\n".join(out)

    def mxfile(self):
        cells = ['<mxCell id="0"/>', '<mxCell id="1" parent="0"/>']
        for nid, x, y, w, h, lines, tone in self.nodes:
            stroke = self._stroke(tone).replace("currentColor", "#334155")
            label = html.escape("\n".join(lines)).replace("\n", "&#10;")
            style = (
                f"rounded=1;whiteSpace=wrap;html=1;fillColor=none;strokeColor={stroke};"
                "fontSize=12;align=center;verticalAlign=middle"
            )
            cells.append(
                f'<mxCell id="{nid}" value="{label}" style="{style}" vertex="1" '
                f'parent="1"><mxGeometry x="{x}" y="{y}" width="{w}" height="{h}" '
                'as="geometry"/></mxCell>'
            )
        for i, (src, dst, label, dashed, tone, _side) in enumerate(self.edges):
            stroke = self._stroke(tone).replace("currentColor", "#334155")
            style = f"edgeStyle=orthogonalEdgeStyle;rounded=1;html=1;strokeColor={stroke}"
            if dashed:
                style += ";dashed=1"
            cells.append(
                f'<mxCell id="e{i}" value="{html.escape(label)}" style="{style}" '
                f'edge="1" parent="1" source="{src}" target="{dst}">'
                '<mxGeometry relative="1" as="geometry"/></mxCell>'
            )
        for i, (x, y, text, _a, _s) in enumerate(self.notes):
            cells.append(
                f'<mxCell id="n{i}" value="{html.escape(text)}" style="text;html=1;'
                'align=left;verticalAlign=middle;fontSize=11" vertex="1" parent="1">'
                f'<mxGeometry x="{x}" y="{y - 10}" width="320" height="20" '
                'as="geometry"/></mxCell>'
            )
        return (
            '<mxfile host="suikou"><diagram name="'
            + html.escape(self.title)
            + '"><mxGraphModel dx="900" dy="600" grid="0" page="0"><root>'
            + "".join(cells)
            + "</root></mxGraphModel></diagram></mxfile>"
        )


def fig_io():
    """入力と2種類の出力。位置を持つ指摘と、文書全体の指示文。"""
    f = Figure("io", 760, 250, "入力と2種類の出力")
    f.box("md", 20, 95, 130, 58, ["Markdown", "1ファイル"])
    f.box("parse", 200, 95, 140, 58, ["suikou check", "1回だけ実行"])
    f.box("local", 420, 25, 330, 58, ["修正する箇所", "docs/a.md:12:8 この語を置き換える"])
    f.box("doc", 420, 165, 330, 58, ["書き直しの方針", "箇条書きを地の文に戻す"])
    f.edge("md", "parse", "読む")
    f.edge("parse", "local", "行と列を持つ", side="h")
    f.edge("parse", "doc", "文書全体", side="h")
    f.note(20, 190, "位置を持つ指摘は最大20件に切る")
    f.note(20, 210, "指標は数値ではなく指示文へ変換する")
    return f


def fig_tokenize():
    """分かち書きが無い文を形態素へ割り、語種を添える。"""
    f = Figure("tokenize", 760, 250, "形態素への分割と語種")
    f.box("src", 10, 25, 740, 46, ["設定を読み、検査する", "入力。語の間に空白が無い"])
    cells = [("設定", "漢"), ("を", "—"), ("読み", "和"), ("検査", "漢"), ("する", "和")]
    x = 20
    for i, (surface, goshu) in enumerate(cells):
        w = 90 if len(surface) > 1 else 60
        tone = "accent" if goshu == "漢" else "plain"
        f.box(f"t{i}", x, 120, w, 46, [surface, goshu], tone)
        x += w + 14
    f.edge("src", "t0", "形態素解析", side="v")
    f.note(20, 200, "漢語の割合（漢語率）は、色を付けた自立語の数から求める")
    f.note(20, 220, "読点と助詞は自立語ではないため、母数に入らない")
    return f


def fig_renyo():
    """連用中止を切る前と後。"""
    f = Figure("renyo", 760, 230, "連用中止を切る")
    f.box("before", 20, 25, 320, 58, ["設定を読み、検査する", "連用形で2つの節をつなぐ"])
    f.box("after", 440, 25, 310, 58, ["設定を読む。検査する", "句点で切る"])
    f.box("mark", 440, 140, 310, 58, ["設定を読んだ後に検査する", "関係を示す語を置く"], "accent")
    f.edge("before", "after", "句点で切る", side="h")
    f.edge("after", "mark", "関係が消える", side="v", tone="accent")
    f.note(20, 150, "切ると2文の関係が本文から消える。条件なら")
    f.note(20, 170, "「場合は」、目的なら「ために」を置き直す。")
    f.note(20, 190, "この種類の語を関係を示す語と呼ぶ。")
    return f


def fig_rule_gate():
    """規則の採否。人間のコーパスでの発火率が門になる。"""
    f = Figure("rule-gate", 760, 280, "規則の採否の判定")
    f.box("idea", 20, 110, 150, 58, ["規則の候補", "直感または文献"])
    f.box("measure", 260, 110, 170, 58, ["人間のコーパス", "693文書に当てる"])
    f.box("reject", 510, 25, 240, 58, ["[rejected] へ記録", "再導入を禁じる"], "stop")
    f.box("ship", 510, 195, 240, 58, ["閾値を較正して採用", "型ごとに調整する"], "accent")
    f.edge("idea", "measure", "測る", side="h")
    f.edge("measure", "reject", "発火率 85%", side="h", tone="stop")
    f.edge("measure", "ship", "発火率 17%", side="h", tone="accent")
    f.note(20, 210, "人間の文書で発火する規則は、")
    f.note(20, 230, "AI を見分ける規則ではなく、")
    f.note(20, 250, "書き手を妨げる規則である。")
    return f


def fig_threshold():
    """人間の範囲と AI の範囲の間に閾値を置く。"""
    f = Figure("threshold", 760, 210, "閾値の位置")
    f.box("hum", 20, 55, 230, 58, ["人間の文書", "0.569 – 0.581"])
    f.box("th", 330, 55, 120, 58, ["閾値 0.60", "この間に置く"], "accent")
    f.box("ai", 520, 55, 230, 58, ["AI の文書", "0.629 – 0.665"], "stop")
    f.edge("hum", "th", "上端", side="h")
    f.edge("ai", "th", "下端", side="h", tone="stop")
    f.note(20, 160, "例は語彙の多様度（MATTR）である。2つの範囲が重なる指標は、")
    f.note(20, 180, "閾値をどこに置いても人間の文書を不合格にする。だから採らない。")
    return f


def fig_targets():
    """判定ごとに読む範囲を変える。"""
    f = Figure("targets", 760, 310, "計測の対象の分離")
    f.box("head", 20, 25, 160, 46, ["見出しのブロック"])
    f.box("prose", 20, 115, 160, 46, ["地の文のブロック"])
    f.box("item", 20, 205, 160, 46, ["箇条書きのブロック"])
    f.box("hrule", 430, 25, 320, 46, ["見出しの規則。体言止め"])
    f.box("vocab", 430, 115, 320, 46, ["語彙の指標。漢語率"])
    f.box("struct", 430, 205, 320, 46, ["文構造の指標。連用中止"])
    f.edge("head", "hrule", "見出し", side="h")
    f.edge("prose", "vocab", "地の文", side="h")
    f.edge("item", "vocab", "箇条書き", side="h")
    f.edge("prose", "struct", "", side="h", tone="accent")
    f.note(20, 272, "文構造の指標は地の文だけを読む。箇条書きを除外すると、")
    f.note(20, 290, "箇条書きが主体の文書では本文の8割以上が母数から消える。")
    return f


def fig_layers():
    """1つの段落が3層をどこで直されるか。"""
    f = Figure("layers", 760, 300, "三層を通る段落")
    f.box("skill", 10, 25, 140, 62, ["SKILL.md", "任意。読ませる"])
    f.box("draft", 235, 25, 120, 62, ["初稿", "書き手が書く"])
    f.box("hook", 440, 25, 120, 62, ["hooks", "推奨。問う"])
    f.box("check", 630, 25, 120, 62, ["check", "必須。判定"])
    f.box("word", 170, 180, 150, 62, ["語と文の選択", "指示で動く"], "accent")
    f.box("struct", 430, 180, 320, 62, ["地の文と箇条書きの比率", "指示ごとに別の方向へ動く"], "stop")
    f.edge("skill", "draft", "指針を渡す", side="h")
    f.edge("draft", "hook", "書いた直後", side="h")
    f.edge("hook", "check", "意図を確認", side="h")
    f.edge("skill", "word", "動かせる", side="h", tone="accent")
    f.edge("skill", "struct", "動かせない", side="h", tone="stop", dashed=True)
    f.note(10, 285, "構造の指標は指示では管理できない。だから hooks と check が要る。")
    return f


def fig_flow():
    """構成を固めてから書き、検査は1回で終える。"""
    f = Figure("flow", 760, 290, "文書の作成の流れ")
    f.box("plot", 10, 25, 140, 58, ["plot", "節と問いと意図"])
    f.box("ok", 230, 25, 110, 58, ["人の承認", "構成を固める"], "accent")
    f.box("brief", 420, 25, 110, 58, ["brief", "守る制約"])
    f.box("write", 610, 25, 140, 58, ["執筆と hook", "直後に問う"])
    f.box("check", 420, 170, 110, 58, ["check", "1回だけ"])
    f.box("fix", 610, 170, 140, 58, ["修正", "1回でまとめる"])
    f.edge("plot", "ok", "出す", side="h")
    f.edge("ok", "brief", "承認の後", side="h")
    f.edge("brief", "write", "渡す", side="h")
    f.edge("write", "check", "書き終えたら", side="v")
    f.edge("check", "fix", "一覧で返る", side="h")
    f.note(10, 195, "check と修正を繰り返さない。")
    f.note(10, 215, "2回目は確認のためだけに使う。")
    return f


def fig_moved():
    """指示で動いた指標と動かない指標。"""
    f = Figure("moved", 760, 280, "指示で動くものと動かないもの")
    f.box("inst", 10, 100, 150, 62, ["執筆前の指示", "3組の語を渡す"])
    f.box("word", 260, 25, 200, 58, ["記録 → ログ", "14件から1件へ"], "accent")
    f.box("rel", 260, 110, 200, 58, ["関係を示す語", "8.5% から 10.5% へ"], "accent")
    f.box("kango", 260, 195, 200, 58, ["漢語率", "0.5135 から 0.5000"], "stop")
    f.box("sent", 550, 195, 200, 58, ["一文の字数", "27字のまま"], "stop")
    f.edge("inst", "word", "動く", side="h", tone="accent")
    f.edge("inst", "rel", "動く", side="h", tone="accent")
    f.edge("inst", "kango", "動かない", side="h", tone="stop", dashed=True)
    f.edge("kango", "sent", "同じ原因", side="h", tone="stop", dashed=True)
    f.note(520, 120, "動かない2つは、従属節を含む")
    f.note(520, 140, "複文を作れないことに由来する。")
    return f


def fig_boundary():
    """辞書への依存を1モジュールへ閉じる。"""
    f = Figure("boundary", 760, 240, "辞書への依存の境界")
    f.box("rules", 10, 25, 180, 58, ["規則と指標", "20以上のモジュール"])
    f.box("trait", 270, 25, 210, 58, ["Morphology トレイト", "境界はここ"], "accent")
    f.box("lindera", 570, 25, 180, 58, ["lindera", "辞書を同梱"])
    f.box("trial", 270, 150, 210, 58, ["辞書なしのビルド", "本体を検証できる"], "accent")
    f.edge("rules", "trait", "この型だけ", side="h")
    f.edge("trait", "lindera", "差し替え可", side="h")
    f.edge("trait", "trial", "既定の形", side="v", tone="accent")
    f.note(500, 165, "素性の順序が変わると、")
    f.note(500, 185, "語種の判定が静かに壊れる。")
    return f


def write(fig, out_dir):
    path = pathlib.Path(out_dir) / f"{fig.name}.drawio.svg"
    path.write_text(fig.svg() + "\n", encoding="utf-8")
    return path


def main():
    global LANG
    out = sys.argv[1] if len(sys.argv) > 1 else "."
    for lang in ("ja", "en"):
        LANG = lang
        # 日本語は指定された場所へ、英語はその下の en へ置く。
        target = out if lang == "ja" else str(pathlib.Path(out) / "en")
        build_all(target)


def build_all(out):
    pathlib.Path(out).mkdir(parents=True, exist_ok=True)
    builders = (
        fig_io,
        fig_tokenize,
        fig_renyo,
        fig_rule_gate,
        fig_threshold,
        fig_targets,
        fig_layers,
        fig_flow,
        fig_moved,
        fig_boundary,
    )
    figures = [build() for build in builders]
    bad = [msg for fig in figures for msg in fig.validate()]
    if bad:
        for msg in bad:
            print(msg)
        raise SystemExit(f"{LANG}: 幾何の検査で {len(bad)} 件の問題がある")
    for fig in figures:
        print(write(fig, out))


if __name__ == "__main__":
    main()
